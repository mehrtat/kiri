//! Settings → MCP → Clients: pointing the coding agents on this computer at Piri in one click.
//!
//! What gets written is a stdio entry, `piri mcp --settings`, never the HTTP address and its token:
//! the agent starts Piri's MCP server itself, so nothing has to stay running, no port is opened and
//! no secret lands in another program's files. `--settings` makes that server follow Settings → MCP
//! (Read-only, the tools turned off), so the switches there apply to every connected agent.
//!
//! Two kinds of client:
//! - those with a JSON file of servers (Claude Desktop, Cursor, Windsurf, VS Code, Gemini CLI): the
//!   file is read, only the `piri` key is added or removed, and the result replaces the file by a
//!   rename; the first original is kept next to it as `<file>.piri-backup`. A file that is not plain
//!   JSON (VS Code allows comments) or whose shape is not the expected one is left untouched;
//! - those with a command line of their own (Claude Code, Codex): that command is run, because their
//!   files are rewritten by the running agent and a second writer would race it. Their files are only read, to say
//!   whether Piri is there.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

/// The server's name in every client's list.
const NAME: &str = "piri";
const COMMAND: &str = "piri";
const ARGS: [&str; 2] = ["mcp", "--settings"];

enum How {
    /// A JSON file keeping a map of servers under `key`; VS Code's entries also say `"type": "stdio"`.
    Json { path: Option<PathBuf>, key: &'static str, typed: bool },
    /// The agent's own command: `bin`, then these words with the server's arguments after `add`.
    Cli { bin: &'static str, config: Option<PathBuf>, toml: bool },
}

struct Client {
    id: &'static str,
    name: &'static str,
    how: How,
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).filter(|h| !h.is_empty()).map(PathBuf::from)
}

/// Where desktop programs keep their settings: `~/Library/Application Support`, `%APPDATA%`, `$XDG_CONFIG_HOME`.
fn app_config() -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        home().map(|h| h.join("Library/Application Support"))
    } else if cfg!(windows) {
        std::env::var_os("APPDATA").filter(|h| !h.is_empty()).map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME").filter(|h| !h.is_empty()).map(PathBuf::from).or_else(|| home().map(|h| h.join(".config")))
    }
}

fn clients() -> Vec<Client> {
    let h = home();
    let under = |dir: Option<PathBuf>, rest: &str| dir.map(|d| d.join(rest));
    vec![
        Client { id: "claude-code", name: "Claude Code", how: How::Cli { bin: "claude", config: under(h.clone(), ".claude.json"), toml: false } },
        Client {
            id: "codex",
            name: "Codex",
            how: How::Cli {
                bin: "codex",
                config: std::env::var_os("CODEX_HOME").filter(|v| !v.is_empty()).map(|d| PathBuf::from(d).join("config.toml")).or_else(|| under(h.clone(), ".codex/config.toml")),
                toml: true,
            },
        },
        Client { id: "claude-desktop", name: "Claude Desktop", how: How::Json { path: under(app_config(), "Claude/claude_desktop_config.json"), key: "mcpServers", typed: false } },
        Client { id: "cursor", name: "Cursor", how: How::Json { path: under(h.clone(), ".cursor/mcp.json"), key: "mcpServers", typed: false } },
        Client { id: "vscode", name: "VS Code", how: How::Json { path: under(app_config(), "Code/User/mcp.json"), key: "servers", typed: true } },
        Client { id: "windsurf", name: "Windsurf", how: How::Json { path: under(h.clone(), ".codeium/windsurf/mcp_config.json"), key: "mcpServers", typed: false } },
        Client { id: "gemini", name: "Gemini CLI", how: How::Json { path: under(h, ".gemini/settings.json"), key: "mcpServers", typed: false } },
    ]
}

fn on_path(bin: &str) -> bool {
    let exts: &[&str] = if cfg!(windows) { &["", ".exe", ".cmd", ".bat"] } else { &[""] };
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| exts.iter().any(|e| d.join(format!("{bin}{e}")).is_file())))
}

fn entry(typed: bool) -> Value {
    let mut e = json!({"command": COMMAND, "args": ARGS});
    if typed {
        e["type"] = json!("stdio");
    }
    e
}

/// A client's file as JSON: none yet is an empty object; anything that is not an object is refused, and so is
/// a file that is not plain JSON, which is left for a person to edit.
fn read_json(path: &Path) -> Result<Value, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(json!({})),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    if text.trim().is_empty() {
        return Ok(json!({}));
    }
    match serde_json::from_str::<Value>(&text) {
        Ok(v) if v.is_object() => Ok(v),
        Ok(_) => Err(format!("{} does not hold a JSON object, so it was left alone", path.display())),
        Err(_) => Err(format!("{} is not plain JSON (comments?), so it was left alone: add Piri to it by hand", path.display())),
    }
}

/// One connect or disconnect at a time: two writers of the same file, or two runs of an agent's own command, would race.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
static TEMP: AtomicUsize = AtomicUsize::new(0);

/// The file a path stands for: a link (a dotfiles manager's) is followed, so what is written is the file it points to and
/// the link stays; one that points nowhere is not replaced by a plain file.
fn resolve(path: &Path) -> Result<PathBuf, String> {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => std::fs::canonicalize(path).map_err(|_| format!("{} is a link to a file that is not there, so it was left alone", path.display())),
        _ => Ok(path.to_owned()),
    }
}

fn write_json(path: &Path, doc: &Value) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let sibling = |suffix: &str| {
        let mut n = path.file_name().unwrap_or_default().to_owned();
        n.push(suffix);
        path.with_file_name(n)
    };
    let backup = sibling(".piri-backup");
    if path.exists() && !backup.exists() {
        std::fs::copy(path, &backup)?;
    }
    let tmp = sibling(&format!(".piri-tmp-{}-{}", std::process::id(), TEMP.fetch_add(1, Ordering::Relaxed)));
    let mut text = serde_json::to_vec_pretty(doc).map_err(io::Error::other)?;
    text.push(b'\n');
    let meta = std::fs::metadata(path).ok();
    let result = (|| {
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        // The new file has the old one's mode from its first byte: a 0600 file with other servers' tokens is never open to others.
        #[cfg(unix)]
        {
            use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
            opts.mode(meta.as_ref().map_or(0o600, |m| m.permissions().mode() & 0o777));
        }
        let mut f = opts.open(&tmp)?;
        f.write_all(&text)?;
        if let Some(m) = &meta {
            let _ = f.set_permissions(m.permissions());
        }
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

fn has_entry(doc: &Value, key: &str) -> bool {
    doc[key].get(NAME).is_some()
}

/// Whether the file at `path` lists Piri under `key`; an unreadable or odd file says no.
fn json_connected(path: &Path, key: &str) -> bool {
    read_json(path).is_ok_and(|d| has_entry(&d, key))
}

/// Adds (`on`) or removes Piri in the file at `path`. Whether the file changed: connecting twice, or
/// disconnecting what is not there, writes nothing.
fn json_set(path: &Path, key: &str, typed: bool, on: bool) -> Result<bool, String> {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let resolved = resolve(path)?;
    let path = resolved.as_path();
    let mut doc = read_json(path)?;
    let obj = doc.as_object_mut().ok_or("not a JSON object")?;
    if on {
        let want = entry(typed);
        let servers = obj.entry(key).or_insert_with(|| json!({}));
        let servers = servers.as_object_mut().ok_or_else(|| format!("\"{key}\" in {} is not a JSON object, so the file was left alone", path.display()))?;
        if servers.get(NAME) == Some(&want) {
            return Ok(false);
        }
        servers.insert(NAME.to_owned(), want);
    } else {
        let Some(servers) = obj.get_mut(key).and_then(Value::as_object_mut) else { return Ok(false) };
        if servers.remove(NAME).is_none() {
            return Ok(false);
        }
    }
    write_json(path, &doc).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(true)
}

/// Whether Claude Code's or Codex's own file lists Piri (read only: their command line writes it).
fn cli_connected(config: &Path, toml: bool) -> bool {
    let Ok(text) = std::fs::read_to_string(config) else { return false };
    if toml {
        return text.lines().any(|l| matches!(l.trim(), "[mcp_servers.piri]" | "[mcp_servers.\"piri\"]"));
    }
    serde_json::from_str::<Value>(&text).is_ok_and(|d| has_entry(&d, "mcpServers"))
}

/// The words after the agent's own name that add or remove Piri.
fn cli_args(id: &str, on: bool) -> Vec<&'static str> {
    match (id, on) {
        ("claude-code", true) => vec!["mcp", "add", "-s", "user", NAME, "--", COMMAND, ARGS[0], ARGS[1]],
        ("claude-code", false) => vec!["mcp", "remove", "-s", "user", NAME],
        (_, true) => vec!["mcp", "add", NAME, "--", COMMAND, ARGS[0], ARGS[1]],
        (_, false) => vec!["mcp", "remove", NAME],
    }
}

fn run_cli(bin: &str, args: &[&str]) -> Result<(), String> {
    let out = Command::new(bin).args(args).stdin(Stdio::null()).output().map_err(|e| format!("could not run {bin}: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(if out.stderr.is_empty() { &out.stdout } else { &out.stderr });
    Err(text.lines().find(|l| !l.trim().is_empty()).unwrap_or("the command failed").trim().to_owned())
}

/// Every client: `{id, name, installed, connected}`.
pub fn list() -> Vec<Value> {
    clients()
        .iter()
        .map(|c| {
            let (installed, connected) = match &c.how {
                How::Json { path, key, .. } => (
                    path.as_deref().is_some_and(|p| p.exists() || p.parent().is_some_and(Path::is_dir)),
                    path.as_deref().is_some_and(|p| json_connected(p, key)),
                ),
                How::Cli { bin, config, toml } => (on_path(bin), config.as_deref().is_some_and(|p| cli_connected(p, *toml))),
            };
            json!({"id": c.id, "name": c.name, "installed": installed, "connected": connected})
        })
        .collect()
}

/// Connects (`on`) or disconnects the client `id`. The message is for the window.
pub fn set(id: &str, on: bool) -> Result<(), String> {
    let all = clients();
    let c = all.iter().find(|c| c.id == id).ok_or_else(|| format!("no client called {id}"))?;
    match &c.how {
        How::Json { path, key, typed } => {
            let path = path.as_deref().ok_or("no home folder to find its settings in")?;
            json_set(path, key, *typed, on).map(drop)
        }
        How::Cli { bin, .. } => {
            let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
            if !on_path(bin) {
                return Err(format!("{} is not installed: {bin} is not on the PATH", c.name));
            }
            run_cli(bin, &cli_args(c.id, on))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kiri-mcp-clients-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn doc(p: &Path) -> Value {
        serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
    }

    #[test]
    fn connecting_keeps_the_other_servers_and_settings() {
        let dir = scratch("merge");
        let f = dir.join("mcp.json");
        std::fs::write(&f, r#"{"theme": "dark", "mcpServers": {"github": {"command": "gh-mcp"}}}"#).unwrap();
        assert_eq!(json_set(&f, "mcpServers", false, true), Ok(true));
        let d = doc(&f);
        assert_eq!(d["theme"], "dark");
        assert_eq!(d["mcpServers"]["github"], json!({"command": "gh-mcp"}));
        assert_eq!(d["mcpServers"]["piri"], json!({"command": "piri", "args": ["mcp", "--settings"]}));
        assert!(json_connected(&f, "mcpServers"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn connecting_twice_changes_nothing() {
        let dir = scratch("twice");
        let f = dir.join("deep/er/mcp.json");
        assert_eq!(json_set(&f, "mcpServers", false, true), Ok(true), "a missing file and its folders are made");
        let first = std::fs::read(&f).unwrap();
        assert_eq!(json_set(&f, "mcpServers", false, true), Ok(false));
        assert_eq!(std::fs::read(&f).unwrap(), first);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn disconnecting_removes_only_piri() {
        let dir = scratch("off");
        let f = dir.join("mcp.json");
        std::fs::write(&f, r#"{"mcpServers": {"github": {"command": "gh-mcp"}, "piri": {"command": "old"}}}"#).unwrap();
        assert_eq!(json_set(&f, "mcpServers", false, false), Ok(true));
        assert_eq!(doc(&f)["mcpServers"], json!({"github": {"command": "gh-mcp"}}));
        assert_eq!(json_set(&f, "mcpServers", false, false), Ok(false), "nothing left to remove");
        assert!(!json_connected(&f, "mcpServers"));
        // A file that is not there is not made just to remove from it.
        let none = dir.join("none.json");
        assert_eq!(json_set(&none, "mcpServers", false, false), Ok(false));
        assert!(!none.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_entry_that_differs_is_replaced_and_vscode_entries_say_stdio() {
        let dir = scratch("typed");
        let f = dir.join("mcp.json");
        std::fs::write(&f, r#"{"servers": {"piri": {"command": "old"}}}"#).unwrap();
        assert_eq!(json_set(&f, "servers", true, true), Ok(true));
        assert_eq!(doc(&f)["servers"]["piri"], json!({"type": "stdio", "command": "piri", "args": ["mcp", "--settings"]}));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_is_not_plain_json_or_the_wrong_shape_is_left_alone() {
        let dir = scratch("refuse");
        let f = dir.join("mcp.json");
        for bad in ["{\n  // a comment\n  \"servers\": {}\n}", "[1, 2]", "{\"mcpServers\": [1]}", "not json"] {
            std::fs::write(&f, bad).unwrap();
            assert!(json_set(&f, "mcpServers", false, true).is_err(), "{bad}");
            assert_eq!(std::fs::read_to_string(&f).unwrap(), bad, "{bad} must not be touched");
        }
        assert!(!dir.join("mcp.json.piri-backup").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_first_original_is_kept_as_a_backup_and_no_temp_file_stays() {
        let dir = scratch("backup");
        let f = dir.join("mcp.json");
        let original = r#"{"mcpServers": {"github": {"command": "gh-mcp"}}}"#;
        std::fs::write(&f, original).unwrap();
        json_set(&f, "mcpServers", false, true).unwrap();
        json_set(&f, "mcpServers", false, false).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("mcp.json.piri-backup")).unwrap(), original, "the backup is the first original, not the latest");
        let names: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        assert!(names.iter().all(|n| !n.contains("piri-tmp")), "{names:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_config_is_written_through_and_a_dangling_link_is_left_alone() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let dir = scratch("link");
        let real = dir.join("dotfiles-settings.json");
        std::fs::write(&real, r#"{"keep": 1}"#).unwrap();
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o600)).unwrap();
        let link = dir.join("settings.json");
        symlink(&real, &link).unwrap();
        assert_eq!(json_set(&link, "mcpServers", false, true), Ok(true));
        assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "the link stays a link");
        assert_eq!(doc(&real)["keep"], 1);
        assert!(has_entry(&doc(&real), "mcpServers"));
        assert_eq!(std::fs::metadata(&real).unwrap().permissions().mode() & 0o777, 0o600, "the mode is kept");
        let dangling = dir.join("gone.json");
        symlink(dir.join("nowhere.json"), &dangling).unwrap();
        assert!(json_set(&dangling, "mcpServers", false, true).is_err());
        assert!(std::fs::symlink_metadata(&dangling).unwrap().file_type().is_symlink());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_agents_own_commands_add_and_remove_piri() {
        assert_eq!(cli_args("claude-code", true).join(" "), "mcp add -s user piri -- piri mcp --settings");
        assert_eq!(cli_args("claude-code", false).join(" "), "mcp remove -s user piri");
        assert_eq!(cli_args("codex", true).join(" "), "mcp add piri -- piri mcp --settings");
        assert_eq!(cli_args("codex", false).join(" "), "mcp remove piri");
    }

    #[test]
    fn the_agents_files_say_whether_piri_is_there() {
        let dir = scratch("cli");
        let json = dir.join(".claude.json");
        std::fs::write(&json, r#"{"mcpServers": {"piri": {}}, "projects": {}}"#).unwrap();
        assert!(cli_connected(&json, false));
        std::fs::write(&json, r#"{"mcpServers": {"other": {}}}"#).unwrap();
        assert!(!cli_connected(&json, false));
        let toml = dir.join("config.toml");
        std::fs::write(&toml, "model = \"x\"\n\n[mcp_servers.piri]\ncommand = \"piri\"\n").unwrap();
        assert!(cli_connected(&toml, true));
        std::fs::write(&toml, "[mcp_servers.piri-other]\ncommand = \"x\"\n").unwrap();
        assert!(!cli_connected(&toml, true));
        assert!(!cli_connected(&dir.join("missing"), true));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn every_client_has_a_name_an_id_and_an_unknown_one_is_refused() {
        let all = list();
        assert_eq!(all.len(), 7);
        for c in &all {
            assert!(c["id"].is_string() && c["name"].is_string() && c["installed"].is_boolean() && c["connected"].is_boolean(), "{c}");
        }
        assert!(set("nope", true).unwrap_err().contains("nope"));
    }
}
