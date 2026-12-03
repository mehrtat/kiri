// window: 1000x640
// Settings → MCP is three tabs: Clients (connect an agent in one click), Tools (a switch per tool) and
// Connection (the HTTP server's switches, port and token). Each sends what the host needs and shows what it answers.
const R = [];
const t = (name, fn) => { try { fn(); R.push("PASS " + name); } catch (e) { R.push("FAIL " + name + ": " + e.message); } };
const eq = (a, b, m) => { if (JSON.stringify(a) !== JSON.stringify(b)) throw new Error(m + ": got " + JSON.stringify(a) + " want " + JSON.stringify(b)); };
const click = (el) => el.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true }));
const q = (s) => [...document.querySelectorAll("#content " + s)];
const tools = [
  { name: "containers_list", writes: false, destructive: false, enabled: true },
  { name: "container_stop", writes: true, destructive: false, enabled: true },
  { name: "container_rm", writes: true, destructive: true, enabled: false },
];
kiri.on({ type: "prefs", prefs: { tab: "mcp" } });
prefs.tab = "mcp"; show("settings");
kiri.on({ type: "mcp", enabled: true, read_only: true, port: 8765, network: false, running: true, url: "http://127.0.0.1:8765/mcp", token: "tok", error: null, tools });
kiri.on({ type: "mcpclients", clients: [
  { id: "claude-code", name: "Claude Code", installed: true, connected: false },
  { id: "cursor", name: "Cursor", installed: true, connected: true },
  { id: "codex", name: "Codex", installed: false, connected: false },
] });

t("it opens on Clients: three tabs, the first marked", () => {
  eq(q("[data-mcptab]").map((b) => b.dataset.mcptab), ["clients", "tools", "connection"], "tabs");
  eq(q("[data-mcptab]").map((b) => b.getAttribute("aria-current")), ["true", "false", "false"], "current");
});
t("each agent has a row: Connect when it isn't, Disconnect when it is, nothing to click when it isn't installed", () => {
  const b = Object.fromEntries(q("[data-mcpclient]").map((e) => [e.dataset.mcpclient, e]));
  eq([b["claude-code"].dataset.on, b["claude-code"].disabled], ["1", false], "claude-code");
  eq([b.cursor.dataset.on, b.cursor.disabled], ["0", false], "cursor");
  eq(b.codex.disabled, true, "codex");
});
t("Connect asks the host to connect that agent", () => {
  sent.length = 0;
  click(q('[data-mcpclient="claude-code"]')[0]);
  eq(sent.filter((s) => s.type === "mcpconnect").map((s) => s.value), [{ id: "claude-code", on: true }], "sent");
  eq(q("[data-mcpclient]").every((b) => b.disabled), true, "the buttons wait for the answer");
});
t("the host's answer redraws the rows, and an error is shown", () => {
  kiri.on({ type: "mcpclients", id: "claude-code", error: "claude is not on the PATH", clients: [
    { id: "claude-code", name: "Claude Code", installed: true, connected: false },
    { id: "cursor", name: "Cursor", installed: true, connected: true },
    { id: "codex", name: "Codex", installed: false, connected: false },
  ] });
  eq(q("[data-mcpclient]").some((b) => b.disabled && b.dataset.mcpclient !== "codex"), false, "buttons are back");
  eq(!!q('[role="alert"]').find((e) => /not on the PATH/.test(e.textContent)), true, "the error");
});
t("the Tools tab has a switch per tool, set as the host says", () => {
  click(q('[data-mcptab="tools"]')[0]);
  eq(q("[data-mcptool]").map((c) => [c.dataset.mcptool, c.checked]), [["containers_list", true], ["container_stop", true], ["container_rm", false]], "switches");
});
t("turning a tool off tells the host which one", () => {
  sent.length = 0;
  const c = q('[data-mcptool="container_stop"]')[0];
  c.checked = false; c.dispatchEvent(new Event("change", { bubbles: true }));
  eq(sent.filter((s) => s.type === "setmcp").map((s) => s.value), [{ tool: "container_stop", on: false }], "sent");
});
t("the Connection tab keeps the port, the other-computers switch and the token", () => {
  click(q('[data-mcptab="connection"]')[0]);
  eq(!!document.getElementById("mcp-port"), true, "port");
  eq(q("[data-mcpset]").map((c) => c.dataset.mcpset).sort(), ["enabled", "network", "read_only"], "switches");
  eq(q("[data-mcpshow]").length, 1, "token");
});
t("showing the token leaves the words beside it their width: the token has its own row", () => {
  click(q('[data-mcptab="connection"]')[0]);
  const row = () => q("[data-mcpshow]")[0].closest(".pref");
  kiri.on({ type: "mcp", enabled: true, read_only: true, port: 8765, network: false, running: true, url: "http://127.0.0.1:8765/mcp", token: "a".repeat(64), error: null, tools });
  const before = row().querySelector(".d").getBoundingClientRect().width;
  click(q("[data-mcpshow]")[0]);
  const tokenRow = row(), val = tokenRow.querySelector(".tokenval"), after = tokenRow.querySelector(".d").getBoundingClientRect().width;
  eq(val.textContent, "a".repeat(64), "the token is shown");
  if (after < before * 0.9) throw new Error(`the description shrank from ${before} to ${after}`);
  if (val.getBoundingClientRect().bottom <= tokenRow.querySelector(".d").getBoundingClientRect().bottom - 1) throw new Error("the token is not on its own row");
  if (val.scrollWidth > val.clientWidth + 1) throw new Error("the token overflows its row");
  click(q("[data-mcpshow]")[0]);
});
t("back on Clients, the list is asked for again", () => {
  sent.length = 0;
  click(q('[data-mcptab="clients"]')[0]);
  eq(sent.some((s) => s.type === "mcpclients"), true, "asked");
});
report(R);
