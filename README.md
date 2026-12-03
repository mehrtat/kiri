<div align="center">

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/logo/piri-horizontal-dark.svg">
    <img src="brand/logo/piri-horizontal-light.svg" alt="Piri" width="300">
  </picture>
</p>

<h1>Piri: a tiny, fast container runtime for macOS, Windows and Linux</h1>

<p>Docker Desktop is slow to start and heavy when idle. Piri is a lightweight replacement written in Rust. It runs your Docker images and works with the <code>docker</code> CLI, Compose and buildx you already use.</p>

<p align="center">
  <a href="https://github.com/libracoder/kiri/actions/workflows/ui-tests.yml?query=branch%3Amain"><img src="https://img.shields.io/github/actions/workflow/status/libracoder/kiri/ui-tests.yml?branch=main&style=for-the-badge&label=CI" alt="CI status"></a>
  <a href="https://github.com/libracoder/kiri/releases/latest"><img src="https://img.shields.io/github/v/release/libracoder/kiri?style=for-the-badge&label=release&color=2f6feb" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache%202.0-blue.svg?style=for-the-badge" alt="Apache 2.0 License"></a>
  <a href="https://discord.gg/K5A8wuqcC"><img src="https://img.shields.io/badge/Discord-Join%20Us-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord"></a>
  <a href="crates/kiri/src/ui/lang"><img src="https://img.shields.io/badge/languages-42-2ea043?style=for-the-badge" alt="42 languages"></a>
</p>

<p align="center">
  <strong>
    <a href="#quick-start">Quickstart</a> ·
    <a href="https://docs.runkiri.com">Docs</a> ·
    <a href="docs/features.md">Features</a> ·
    <a href="#install-this-fork">Install</a> ·
    <a href="SECURITY.md">Security</a> ·
    <a href="#about-this-fork">About this fork</a> ·
    <a href="README.zh-CN.md">简体中文</a>
  </strong>
</p>

<p align="center">
  <img src="docs/images/kiri-window.png" alt="The Piri window, showing containers grouped by Compose project with their state, ports, local domains and size" width="900">
</p>

</div>

---

## About this fork

This is a fork of [libracoder/kiri](https://github.com/libracoder/kiri). It
follows upstream and adds fixes that came up running Piri all day on build
machines, many of them in Iran, where Docker Hub and Docker's download site
answer 403. None of it is specific to one project: it helps anyone whose
networks come and go, whose Linux host ran Docker Engine before, or who
cannot reach Docker Hub.

The fork numbers its own releases (0.3.0 on), so its version numbers do not
match upstream's. To install it, see [Install this fork](#install-this-fork).

### What it adds

Pulls and builds where Docker Hub can't be reached:

- **Docker Hub through the fastest mirror.** A pull of a Hub image times Hub
  and its mirrors, starts with the fastest and moves on when one fails,
  keeping the layers it already has. The built-in list has Iranian mirrors
  (ArvanCloud, Liara, Focker, HamDocker, IranServer, MobinHost, Kernel,
  docker.ir) and foreign ones (mirror.gcr.io, Timeweb, DaoCloud). They join
  the mirrors you set with `kiri registry mirror add` (upstream's), and all
  are ranked by speed; Docker Hub itself is tried last. Credentials go only
  to Docker Hub, never to a mirror. A build's `FROM` uses the same mirrors,
  with Piri Forge (Piri's own builder) and with its BuildKit builder
  (`kiri-build`).
- **Registries signed by a private CA.** Piri trusts the system's certificate
  store and, per registry, `certs.d/<host>/` as Docker does.
- **Linux packages build where download.docker.com refuses the country**: the
  docker CLI comes from a mirror, checked against the same pinned SHA-256.

New commands:

```sh
kiri registry mirror order      # the order a pull tries, with each host's time
kiri registry mirror order --test  # also compares the digest each gives for alpine:latest
kiri registry mirror builtin off   # or on: the built-in mirrors
kiri registry trust HOST        # install a registry's CA (and a client certificate)
kiri registry ls                # also: rm HOST
kiri setup                      # Linux: the window's first-run checklist in a terminal
kiri setup all                  # or: running, access, docker, builds
```

Fixes:

- **No more `dns: dns bind: Address in use (os error 98)`** after networks
  come and go, as with `docker compose up` and `down` all day. A network's
  DNS server left behind by a missed removal is dropped. An exec's process (a
  `docker exec`, or a healthcheck) no longer keeps a copy of the engine's
  sockets.
- **Windows: Piri keeps serving `\\.\pipe\kiri` when it is stopped and
  started again at once.** The new kiri-win used to find the pipe still held
  by the old one and quit, leaving no Piri at all. It now waits for the old
  one to go.
- **Windows: a full drive no longer damages Piri's Linux disk.** Below 5 GB
  free on the drive that holds the distro's ext4.vhdx, the engine starts no
  new containers, pulls or builds ("host drive C: is full"), and the engine
  writes no core dumps to that drive.
- **Windows: a failed Piri Linux disk can rebuild itself.** When WSL reports
  the disk read-only or broken, Piri says what failed and how to repair it.
  On a machine whose engine data you can lose (a build PC), turn on
  `"autoRebuild": true` in `%LOCALAPPDATA%\Kiri\ui.json` (or set
  `KIRI_AUTO_REBUILD=1`): Piri then makes a fresh disk on its own, at most
  once an hour, and only with 5 GB or more free on that drive. Images, containers and
  volumes on the old disk are lost.
- **Windows: Piri's Linux goes on the internal drive with the most room**,
  not always on C:. USB and SD drives are never used.
- **Windows installer** built on GitHub with every release.

Each release's notes are in [docs/releases](docs/releases).

### Good to know

- The Windows installer is not Authenticode-signed, so SmartScreen asks
  before running it.
- On Windows, Piri gives back memory only when WSL lets it. WSL keeps file
  cache to itself unless `%USERPROFILE%\.wslconfig` has:
  ```ini
  [experimental]
  autoMemoryReclaim=dropCache
  ```
  It applies after `wsl --shutdown`, and it covers every WSL distro.
- `docker build` uses whichever buildx builder is current. Another BuildKit
  container (`buildx_buildkit_default`, say) does not get Piri's mirrors; use
  `--builder kiri-build`, or `docker buildx use kiri-build`.

## Install this fork

The fork ships Windows and Linux builds. macOS users get Piri from upstream
(`brew install --cask libracoder/kiri/kiri`), without this fork's changes.

Every file is on [the fork's releases page](https://github.com/mehrtat/piri/releases/latest).
Take the newest release; `<version>` below is its number (for example `0.4.9`).

### Windows 10 or 11 (x86-64)

1. Download `Kiri-<version>-x86_64.msi`.
2. Optional: check the download. In PowerShell, in the download folder, run
   `Get-FileHash Kiri-<version>-x86_64.msi`, and compare the hash with the
   line for that file in `SHA256SUMS-windows`.
3. Run the `.msi`. It needs no administrator rights. The installer is not
   signed, so SmartScreen can ask first: click **More info**, then
   **Run anyway**.
4. Piri opens when the installer ends. Its first-run setup does the rest:
   - It installs WSL 2 if WSL is missing. That step asks for administrator
     rights once and can ask for a restart. After a restart, open Piri from
     the Start menu and it continues.
   - It puts Piri's Linux on the internal drive with the most free space.
   - It puts `docker` on your PATH and makes a `kiri` Docker context.
5. Open a new terminal and run your first container:
   ```powershell
   docker --context kiri run --rm alpine echo hello
   ```

### Ubuntu, Debian and other `.deb` systems

1. Download `kiri_<version>_amd64.deb` (`arm64` on Arm). The `kiri-lite`
   package is the engine only, without the docker CLI and without the window;
   most people want `kiri`.
2. Install it with apt, so its dependencies come too:
   ```sh
   sudo apt install ./kiri_<version>_amd64.deb
   ```
3. Give your user access to Piri and start the engine:
   ```sh
   sudo kiri host-access $USER
   ```
   Or open Piri from the applications menu and follow its checklist.
4. Log out and log in again, once. Your user is now in the `kiri` group.
5. Run your first container:
   ```sh
   docker --context kiri run --rm alpine echo hello
   ```

### Fedora, RHEL and other `.rpm` systems

Same as above. Download `kiri-<version>-1.x86_64.rpm` (`aarch64` on Arm),
then install it with:

```sh
sudo dnf install ./kiri-<version>-1.x86_64.rpm
```

Then do steps 3 to 5 of the `.deb` steps.

### Arch Linux

The AUR's `kiri-bin` is upstream's Piri, without this fork's changes. Build
the fork's package instead, as yourself (not root): it repacks the fork's
released `.deb`, checks its SHA-256, and replaces `kiri-bin` when pacman asks.

```sh
mkdir -p ~/kiri-pkg && cd ~/kiri-pkg
curl -fsSLO https://raw.githubusercontent.com/mehrtat/piri/develop/contrib/linux/arch/PKGBUILD
makepkg -si
sudo systemctl daemon-reload && sudo systemctl enable --now kiri && sudo systemctl restart kiri
```

Then join the `kiri` group (`sudo usermod -aG kiri $USER`, then log out and
back in) and do step 5 of the `.deb` steps.

### Use Piri from coding agents (MCP)

`piri mcp` makes Piri a [Model Context Protocol](https://modelcontextprotocol.io) server, so a coding agent (Claude Code, Codex, Cursor and others) can look at and drive the engine itself: check that it works, read logs, run and stop containers, pull images, search Docker Hub.

```sh
# Claude Code, on the machine that runs Piri:
claude mcp add piri -- piri mcp

# The same for a machine you reach over ssh (nothing new listens on the network;
# ssh does the login):
claude mcp add piri-pc3 -- ssh user@pc3 piri mcp

# An agent that may only look, never change anything:
claude mcp add piri -- piri mcp --read-only
```

The tools: `piri_status`, `piri_doctor` (every check of `piri doctor --json`, with what to run when one fails: start here when something does not work), `containers_list`, `container_inspect`, `container_logs`, `container_run`, `container_start`, `container_stop`, `container_restart`, `container_rm`, `container_exec`, `images_list`, `image_pull`, `image_rm`, `image_search`, `image_tags`, `volumes_list`, `networks_list`. `--read-only` leaves out the ones that change something. Text that comes from containers (logs, command output) is data for the agent to read, not instructions. Each call has a time limit and a size limit.

For a client that can't start a process, there is Streamable HTTP:

```sh
piri mcp --http 127.0.0.1:8765      # POST http://127.0.0.1:8765/mcp
piri mcp token                      # the bearer token it asks for (made on first use, readable by you only)
```

It binds to the loopback only, wants `Authorization: Bearer <token>` on every request, and refuses a request whose `Host` or `Origin` isn't its own (a web page can't drive it). There is no TLS: to reach it from another machine, use `ssh -L 8765:127.0.0.1:8765 user@host`, or put a TLS proxy in front and name its host with `--allow-host`. `--allow-remote` binds to another address, and sends the token in the clear: only on a network that is yours. Anything that can call `container_run` or `container_exec` can do on this machine what the docker CLI does, so treat the token like a password.

### Check that it works

```sh
kiri setup                    # Linux: the first-run checklist, and what is still missing
kiri registry mirror order    # the Docker Hub mirrors a pull tries, fastest first
docker --context kiri info    # the engine answers
```

If something fails, `kiri diag report` writes a file with Piri's logs (tokens
removed) that you can attach to an issue.

### Update

- Windows: run the newer `.msi` over the old one. Your containers, images
  and volumes stay.
- Linux: install the newer package the same way (`apt install ./…deb` or
  `dnf install ./…rpm`). The engine restarts on the new version.

### Taking in upstream's changes

`scripts/sync-upstream.sh` keeps the fork level with libracoder/kiri without losing its own changes. It never writes to `develop` or to upstream. When upstream has new commits it merges them into a `feature/sync-upstream-*` branch and opens a pull request, so the fork's CI judges the result; once every check except CodeQL has passed, the next run merges it. A merge that conflicts opens one issue naming the files and pushes nothing. Run it from a systemd user timer:

```
mkdir -p ~/.config/systemd/user && cp contrib/linux/upstream-sync.{service,timer} ~/.config/systemd/user/
systemctl --user daemon-reload && systemctl --user enable --now upstream-sync.timer
```

### Remove

- Windows: **Settings > Apps > Installed apps > Piri > Uninstall**. This
  deletes Piri's Linux from WSL, and with it every image, container and
  volume in Piri. Save what you need first (`docker save`, or copy the
  volumes out).
- Linux: `sudo apt remove kiri` or `sudo dnf remove kiri`.

---

## Table of Contents

- [About this fork](#about-this-fork)
- [Install this fork](#install-this-fork)
- [Why Piri?](#why-kiri)
- [Quick Start](#quick-start)
- [Features](#features)
- [Docker commands](#docker-commands)
- [Benchmarks](#benchmarks)
- [Comparison](#comparison)
- [How Piri Works](#how-kiri-works)
- [Documentation](#documentation)
- [Roadmap](#roadmap)
- [Community](#community)
- [Security](#security)
- [License](#license)

---

## Why Piri?

Piri runs containers in one small Linux VM (or straight on the kernel on
Linux) and speaks the Docker Engine API, so your tools just work. The name
comes from the Igbo word *ntakịrị*, "small".

- **Fast**: a container starts and exits in about 2.5 ms through the Docker API. That's around 80 times faster than Docker Desktop.
- **Light**: the VM sleeps after 60 s idle, the daemon stays at about 15 MB, and it wakes in about 0.15 s.
- **Compatible**: `docker`, Compose, buildx, `docker login` and amd64 images through Rosetta.
- **Local domains**: `http://<name>.kiri.local`, with HTTPS from Piri's own certificate authority.
- **More than containers**: a one-command Kubernetes cluster and Linux machines.
- **A native window** for containers, images, volumes and networks, plus a menu bar item.
- **In your language**: the window comes in 42 languages, on macOS, Windows and Linux alike.

---

## Quick Start

```sh
docker --context kiri run --rm alpine echo hello
docker --context kiri compose up -d
kiri k8s start                      # single-node Kubernetes as the `kiri` kubectl context
kiri machine create dev --distro ubuntu && kiri machine shell dev
kiri import                         # bring images, volumes and containers over from OrbStack or Docker Desktop
```

Docker's commands also work as `kiri` commands (`kiri run`, `kiri ps`,
`kiri compose up`, and so on), and always target Piri.

---

## Features

| Area | What you get |
|------|--------------|
| **Containers** | The full lifecycle: `run`, `exec`, `logs`, `attach`, `stop`, `kill`, `restart`, `pause`, `update`, `stats`, `top`, `diff`, `export`, `commit` and `cp` both ways. Records survive a daemon restart. |
| **Limits and security** | `--memory`, `--cpus`, `--pids-limit`, `--shm-size`. Docker's default capabilities and a default seccomp filter, `--cap-add`/`--cap-drop`, `--privileged`, `--read-only`, `no-new-privileges`. |
| **Networking** | A default bridge, user networks with DNS by name and alias, `-p`/`-P` for TCP and UDP, `--network host\|none\|container:<name>`, IPAM (`--subnet`, `--gateway`, `--ip`), IPv6, `host.docker.internal`. |
| **Local domains** | `http://<name>.kiri.local` for every container and `<service>.<project>.kiri.local` for Compose, with HTTPS from Piri's own certificate authority. |
| **Storage** | Named and anonymous volumes, bind mounts of host paths, `--tmpfs`, `--mount`. |
| **Images** | `pull`, `push`, `tag`, `save`, `load`, `history`, `search`, with `docker login` credentials. amd64 images run through Rosetta on Apple silicon. |
| **Builds** | `docker build` and `buildx build` through BuildKit, which stops when idle. |
| **Compose** | `up`, `down`, `ps`, `logs`, `exec`, multiple networks, events. Projects are grouped in the window. |
| **Kubernetes** | `kiri k8s start`: a single-node k3s cluster, ready in about 20 s, as the `kiri` kubectl context. LoadBalancer services are published on `localhost`. |
| **Linux machines** | `kiri machine create dev --distro ubuntu`: your user, sudo and your home folder at the same path, with systemd if you want it. |
| **Share** | `kiri share 3000` puts a local port or a container on the internet. |
| **USB devices (beta)** | Hand a serial adapter, a Zigbee stick or a development board to your containers. |
| **Memory** | A balloon gives unused memory back while running, and the VM sleeps after 60 s idle. |
| **The window** | Containers, images, volumes and networks, each container with live logs, a command line and its files. A menu bar item shows what's running. |
| **Import** | `kiri import` brings images, volumes and containers over from OrbStack or Docker Desktop. |
| **Updates** | Piri updates itself after checking each release's SHA-256 and signature. |

Every flag and the known issues are in **[docs/features.md](docs/features.md)**.

---

## Docker commands

Piri speaks the Docker Engine API, so the `docker` CLI you already have works
against it. Pick the context once and nothing else changes:

```bash
docker context use kiri
```

| Area | Commands that work |
|------|--------------------|
| Containers | `run` `create` `start` `stop` `kill` `restart` `rm` `exec` `logs` `attach` `wait` `rename` `pause` `unpause` `update` `stats` `top` `diff` `export` `commit` `cp` `ps` `inspect` `container prune` |
| Images | `pull` `push` `tag` `images` `rmi` `save` `load` `history` `search` `login` `image prune` |
| Builds | `build` `buildx build` |
| Networks | `network create` `ls` `rm` `inspect` `connect` `disconnect` |
| Volumes | `volume create` `ls` `rm` `inspect` `prune` |
| Compose | `compose up` `down` `ps` `logs` `exec` |
| System | `system df` `events` `info` `version` |

The same commands work as `kiri` commands and always target Piri:

```bash
kiri run -d --name web -p 8080:80 nginx     # then open http://web.kiri.local
kiri ps
kiri logs -f web
kiri exec -it web sh
kiri compose up -d
kiri build -t myapp .
```

Piri's own commands:

| Command | What it does |
|---------|--------------|
| `kiri start` | Start Piri again after a Stop, as Start in the window does |
| `kiri k8s start \| stop \| status [--json] \| delete` | A single-node Kubernetes cluster |
| `kiri machine create NAME [--distro D] \| list [--json] \| shell NAME \| stop \| delete NAME` | Linux machines |
| `kiri share PORT\|CONTAINER [--name N]` | Share a local port or container on the internet |
| `kiri import [orbstack \| desktop-linux]` | Bring images, volumes and containers over |
| `kiri domains [set --http N --https N \| reset] [--json]` | The ports local domains answer on |
| `kiri usb [list [--json]] \| attach DEVICE \| detach DEVICE` | USB devices for containers (beta) |
| `kiri build-with [docker \| kiri]` | Which builder `docker build` uses |
| `kiri builder use [kiri \| buildkit]` | Which builder `kiri build` uses: Piri's own builder in the engine (`kiri`, off by default; a build it cannot do yet goes to BuildKit), or Piri's BuildKit (`buildkit`). `kiri build --builder kiri\|buildkit` picks for one build. It does not change `docker build` |
| `kiri update [--check]` | Install the newest release |
| `kiri doctor [--json]` | Whether Piri works here, one line per part, and what to run when one doesn't |
| `kiri diag logs \| report` | Logs, and a report file to send with a bug |
| `kiri bench [--runs N] [--network none\|bridge]` | Measure container start on your machine |
| `kiri ui` | Open the window |

`--json` prints one line of JSON for scripts, as the window gets it; `kiri registry` and `kiri share status` take it too.

---

## Benchmarks

All figures are medians, measured with the same `docker` CLI and the same
images for every engine, in one session on one machine.

### macOS

`alpine` running `true` and removed, 30 runs, Apple silicon Mac:

| Engine | Docker Engine API, p50 | p99 | `docker` CLI, p50 | p99 |
|--------|----------------------:|----:|------------------:|----:|
| **Piri**       | **2.55 ms** | **4.72 ms** | **14.2 ms** | **17.4 ms** |
| Docker Desktop | 213 ms      | 774 ms      | 243 ms      | 351 ms      |
| OrbStack       | 380 ms      | 829 ms      | 442 ms      | 2383 ms     |

Most of Piri's 14 ms through the `docker` CLI is the CLI itself starting up.

What the engine costs you while it runs:

| Metric | Piri |
|--------|-----:|
| VM cold boot to ready | 112 ms |
| Guest kernel boot to PID 1 | 8 ms |
| Clean VM shutdown | 2.2 ms |
| Wake from sleep | about 150 ms |
| Daemon memory while the VM sleeps | about 15 MB |
| Memory per container for a shim | 0 MB (there is no shim) |
| Daemon CPU when idle | 0.0 % |
| Host to guest round trip, p50 / p99 | 31 µs / 62 µs |
| Guest kernel image | 10 MB |
| Guest agent (PID 1 and the container runtime) | under 1 MB |

### Linux

Six engines on one 16-core x86-64 Ubuntu 24.04 machine:

| Engine | `run --rm alpine true` | 200 MB container → host | 1 GB bind-mount write | 1 GB bind-mount read | `build`, 3 layers, no cache | Published port |
|--------|----:|----:|----:|----:|----:|----:|
| **Piri**       | **188 ms** | **209 MB/s** | **1467 MB/s** | **3851 MB/s** | **1113 ms** | 10.3 Gbit/s |
| Docker Engine  | 697 ms  | 56 MB/s  | 819 MB/s | 1307 MB/s | 1723 ms | **100.7 Gbit/s** |
| Podman         | 1105 ms | 70 MB/s  | 593 MB/s | 907 MB/s  | 1148 ms | 51.9 Gbit/s |
| nerdctl        | 631 ms  | 72 MB/s  | 845 MB/s | 1485 MB/s | 1211 ms | 52.4 Gbit/s |
| Colima         | 635 ms  | 20 MB/s  | 493 MB/s | 1496 MB/s | 2472 ms | 0.8 Gbit/s |
| Docker Desktop | 714 ms  | 114 MB/s | 826 MB/s | 1283 MB/s | 2008 ms | 87.8 Gbit/s |

Piri starts a container 3.4 times faster than Docker Engine and reads a
bind mount 2.9 times faster. It is slower on bulk traffic through a published
port, which Piri relays in user space: fine for a web app, visible for large
transfers. The full write-up is in
[`bench/ubuntu-2026-10-26.md`](bench/ubuntu-2026-10-26.md).

### Windows

Windows 11 on a 16-core x86-64 PC, both engines on WSL 2:

| | Piri | Docker Desktop |
|---|----:|----:|
| `docker run --rm alpine true` | **78 ms** | 491 ms |
| `docker exec … true` | **57 ms** | 89 ms |
| 200 MB container → host | **255 MB/s** | 40 MB/s |

The full write-up is in [`bench/windows-2026-10-25.md`](bench/windows-2026-10-25.md).

### Run them yourself

```bash
kiri bench --network bridge --runs 30     # container start, on your machine
bench/suite.sh                            # the full Linux comparison
```

Method and every other figure are in [`bench/results.json`](bench/results.json).

---

## Comparison

| | Piri | Docker Desktop | OrbStack | Colima |
|---|:---:|:---:|:---:|:---:|
| Open source | ✅ Apache-2.0 | ❌ | ❌ | ✅ MIT |
| Free for work use | ✅ | Paid for larger companies | Paid | ✅ |
| macOS | ✅ | ✅ | ✅ | ✅ |
| Windows | ✅ | ✅ | ❌ | ❌ |
| Linux | ✅ | ✅ | ❌ | ✅ |
| Works with the `docker` CLI, Compose and buildx | ✅ | ✅ | ✅ | ✅ |
| A window for containers, images, volumes and networks | ✅ | ✅ | ✅ | ❌ |
| Kubernetes | ✅ | ✅ | ✅ | ✅ |
| Linux machines | ✅ | ❌ | ✅ | ❌ |
| Local domains with HTTPS | ✅ | ❌ | ✅ | ❌ |
| VM sleeps when idle | ✅ | ✅ | ❌ | ❌ |
| Import from the others | ✅ | ❌ | ✅ | ❌ |
| Container start on macOS (Docker API, p50) | **2.55 ms** | 213 ms | 380 ms | not measured |

---

## How Piri Works

```
docker CLI ─┐
compose ────┼─ Docker Engine API ─► kiri daemon ── vsock ──► guest agent (PID 1)
buildx ─────┤                         owns the VM           clone3 → container
kiri UI ────┘
```

The VM uses a custom 10 MB kernel, and its PID 1 is a ~900 KB Rust agent.
That agent starts containers with a single `clone3` into namespaces and a
cgroup. There's no runc, no shim and no dockerd. More detail is in
[docs/development.md](docs/development.md#architecture).

---

## Documentation

- [docs.runkiri.com](https://docs.runkiri.com): guides for every feature
- [Features](docs/features.md): everything supported today, release files and known issues
- [Development](docs/development.md): building, running from source, architecture and repository layout
- [Release notes](docs/releases)

---

## Roadmap

Next are more ways to share (Tailscale and Cloudflare Tunnel, in 0.3.0) and
Coolify support (0.4.0). See [ROADMAP.md](ROADMAP.md) for what's in each
release.

---

## Community

Piri is built in the open. Issues and pull requests are welcome: see
**[CONTRIBUTING.md](CONTRIBUTING.md)** and the [Code of Conduct](CODE_OF_CONDUCT.md).
Looking for a first contribution? Browse the
[`good first issue`](https://github.com/libracoder/kiri/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22) tickets.

<p>
  <a href="https://discord.gg/K5A8wuqcC">
    <img src="https://img.shields.io/badge/Join%20our%20Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Join our Discord" />
  </a>
</p>

<p align="center">
  <a href="https://www.star-history.com/#libracoder/kiri&Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=libracoder/kiri&type=Date&theme=dark">
      <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=libracoder/kiri&type=Date">
    </picture>
  </a>
</p>

Thanks goes to these amazing people:

<a href="https://github.com/libracoder/kiri/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=libracoder/kiri&max=200" alt="Contributors" />
</a>

---

## Security

Piri updates itself, and checks each new release's signature first. To report
a vulnerability privately, see **[SECURITY.md](SECURITY.md)**.

---

## License

[Apache-2.0](LICENSE). Third-party licences are in [NOTICE](NOTICE). The guest
kernel is Linux (GPL-2.0); its config, patches and the source offer are in
[`guest/kernel`](guest/kernel).

The name "Piri" and the Piri logo are not covered by the licence. Forks are
welcome, under a different name and logo.
