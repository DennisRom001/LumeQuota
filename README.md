<div align="center">

<img src="assets/icons/app/256x256.png" alt="LumeQuota" width="112" />

# LumeQuota

**A light, native AI usage monitor that lives in a floating pill and your system tray.**

**English** · [Español](README.es.md)

[![License: MIT](https://img.shields.io/badge/license-MIT-2e9e6b.svg)](LICENSE)
[![Free, always](https://img.shields.io/badge/free-always-2e9e6b.svg)](#free-always)
[![Platforms: Windows · macOS · Linux](https://img.shields.io/badge/platforms-Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-2e9e6b.svg)](#status)
[![CI](https://github.com/DennisRom001/LumeQuota/actions/workflows/ci.yml/badge.svg)](https://github.com/DennisRom001/LumeQuota/actions/workflows/ci.yml)
[![Built with Rust and iced](https://img.shields.io/badge/built%20with-Rust%20%2B%20iced-2e9e6b.svg)](https://iced.rs)

</div>

<p align="center"><img src="docs/demo.gif" alt="LumeQuota: opening the panel from the pill with the Claude and ChatGPT limits, viewing Claude's detail, stretching the window to two columns and switching to the light theme" width="720" /></p>

---

A ring around each provider shows how much of its 5-hour window you have used. Click the pill to see your limits and when they reset, and click a provider to see its detail, with Claude Code's estimated cost by day, model, project and session. The limits come from the Claude Code or Codex you already have installed, using your own session: LumeQuota never sees your credentials. It is a single native program written from scratch in Rust with [iced](https://iced.rs), with no Chromium, WebView2 or Node.js inside.

The interface is currently in Spanish. The demo uses made-up data.

## Status

| Provider | What it shows today |
|---|---|
| **Claude** | 5-hour and weekly limits, automatic, with [Claude Code](https://code.claude.com/docs/en/setup) installed. Tokens and estimated cost from its local logs |
| **Cursor** | A manual estimate from the percentage you copy from your Cursor dashboard |
| **ChatGPT / Codex** | 5-hour and weekly limits, automatic, with [Codex](https://developers.openai.com/codex/cli) installed. No cost yet |
| **Gemini** | Not available yet |

| System | Tested |
|---|---|
| **Windows** (x64) | Automated interface tests on Windows Server 2025; also opened on Windows 11 |
| **Linux** (x86-64, X11, Ubuntu 22.04 or newer) | Automated interface tests on Debian 12; installers tested on Ubuntu 22.04. Wayland goes through XWayland and is untested |
| **macOS 11+** (universal) | Automated tests on an Intel Mac: it installs, starts and passes the unit tests. Nobody has used it there yet, and it has not been run on Apple silicon |

## Free, always

**LumeQuota is and will always be 100 % free, with no paid services.** This is a project rule and applies to every change:

- No paid versions, subscriptions, ads or locked features.
- No paid services to build or distribute it: no commercial Windows or macOS certificates and no paid APIs.
- It never asks you to buy anything in order to use it.

That is why the installers carry no commercial certificate: it is a decision, not an oversight. [Installation](#installation) explains what you will see the first time.

## Memory

| | Memory |
|---|---|
| Panel closed | **about 20 MB** |
| Panel open | **about 22 MB** |
| Provider detail, stretched to 736x600 | **about 26 MB** |
| Idle CPU | **0 %** |
| Child processes | **0** |

Working set measured on Windows Server 2025 in GitHub Actions; it will vary on other computers. Method, Linux figures and known limits are in [docs/resultados.md](docs/resultados.md) (in Spanish).

## Features

- **Floating pill** with a ring around each icon that fills with your use of the 5-hour window: green, amber from 80 % and red from 95 %. Without that figure it stays faint. Drag it anywhere: it snaps to the edges and remembers its place.
- **Limits** as percentages, with a bar and the time they reset. The main view shows no money.
- **Cost**, inside each provider's detail: for today, 7 days and 30 days, with a daily chart.
- **Models:** tokens in and out, and each model's share of the spending.
- **Cache:** hit rate, estimated savings and a slider to simulate other rates.
- **Projects and sessions** with their cost, tokens and last activity.
- **Compare** how spending is split between providers.
- **Cursor estimate:** how far into the billing cycle you are and where you will end at the current pace.
- **Resizable panel** that switches to two columns when there is room.
- **Light, dark and system themes**, and a system tray menu.

## Where the limits come from

- **Claude:** LumeQuota opens your Claude Code in the background, asks it for your usage and closes it. It sends no messages to any model and uses none of your quota.
- **ChatGPT / Codex:** it does the same with `codex app-server`, the interface OpenAI offers for integrating it into other programs.
- It asks at startup, every 5 minutes and when you click **Actualizar** (Refresh). If a percentage is unknown, it says so; it never makes one up.
- **Conectar** (Connect) signs you in through the official program. Claude's opens in its own window, and that is where you paste the code if the browser gives you one. [Anthropic does not allow](https://code.claude.com/docs/en/legal-and-compliance) other apps to offer that sign-in or keep the credential, so LumeQuota does neither.
- Claude Code does not document this usage query, so one of its updates could change it.

## Where Claude's cost comes from

- LumeQuota reads `~/.claude/projects`, or `projects` inside `CLAUDE_CONFIG_DIR` if you set it. It reads when the app starts, when you open the panel and when you click **Actualizar** (Refresh), and after the first time only what is new.
- Repeated entries are counted once, and subagents count towards their session.
- The cost is an **estimate** at [Anthropic's public API prices](https://platform.claude.com/docs/en/about-claude/pricing), **not your bill**. If you have a subscription, it is what the same usage would have cost through the API.
- A model with no known price adds its tokens and is marked **sin precio** (no price).
- The limits do not come from those logs: see the section above.
- Only Claude Code usage on this computer is counted, not claude.ai or other devices.

## How it works

- The pill and the panel are two windows of the same process. [iced](https://iced.rs) draws them with the CPU, without opening a GPU context.
- Reading logs and checking for updates happen in the background, so the interface never waits for them. With nothing to do, the app sleeps.
- Only the bundled typefaces are loaded, not the ones installed on your system.
- The tray icon uses each system's own mechanism: the notification area on Windows, the menu bar on macOS and D-Bus on Linux.

## Installation

Download the [latest version](https://github.com/DennisRom001/LumeQuota/releases/latest). If you have 1.6.1 or older, uninstall it first: it is a different app with the same name.

| System | File |
|---|---|
| **Windows 10/11** (x64) | `LumeQuota_x.y.z_x64-setup.exe` or `LumeQuota_x.y.z_x64_en-US.msi` |
| **macOS 11+** (Apple silicon and Intel) | `LumeQuota_x.y.z_universal.dmg` |
| **Linux** (x86-64, Ubuntu 22.04 or newer) | `LumeQuota_x.y.z_amd64.AppImage` or `.deb` |

LumeQuota has no commercial code-signing certificate, so that the project stays [completely free](#free-always). That is why Windows and macOS warn you the first time.

**Windows.** If SmartScreen appears, choose **More info → Run anyway**. If **Smart App Control** is turned on, Windows can block the app with no way to allow it.

**macOS.** Drag LumeQuota to Applications and try to open it once. Then go to **System Settings → Privacy & Security** and click **Open Anyway**, or run once:

```bash
xattr -dr com.apple.quarantine /Applications/LumeQuota.app
```

**Linux.** Run the AppImage:

```bash
chmod +x LumeQuota_*_amd64.AppImage && ./LumeQuota_*_amd64.AppImage
```

or install the package:

```bash
sudo apt install ./LumeQuota_*_amd64.deb
```

Every release includes `SHA256SUMS.txt` to check your download. On Windows, compare it with `Get-FileHash <file>`; on Linux, run `sha256sum -c SHA256SUMS.txt --ignore-missing`.

## Updates

LumeQuota checks GitHub Releases when it opens and tells you if there is a newer stable version. It does not announce pre-releases, and it downloads nothing until you click **Actualizar ahora** (Update now) in **Ajustes** (Settings). Then it:

1. Downloads the installer for your system and shows the progress.
2. Checks its signature with the project's public key, which is built into the app (`firma/lumequota.key.pub`). If it is not valid, it is neither installed nor saved.
3. Closes, installs the new version and opens again. With the `.msi`, Windows shows its own wizard and asks for administrator permission.

It works with the `.exe`, the `.msi`, the AppImage and the macOS app inside Applications, from 2.0.1 onwards. With the `.deb` or a loose copy, or if something prevents the installation, it opens the download page. That signature is not a Windows certificate.

## Usage

| Action | Result |
|---|---|
| Click the pill | Open or close the panel |
| Drag the pill | Move it |
| Click a provider | See its detail |
| Icons in the panel header | Compare · projects · settings |
| Drag an edge or corner of the panel | Resize it |
| Tray icon menu | Show or hide the panel and the pill, or quit |

`lumequota --ejemplo` opens the app with made-up data and does not read your logs.

## Privacy

- **Local only.** No account, no telemetry and no server.
- From the logs it takes tokens, model, date, folder and session title. It does not keep or show the text of your conversations.
- **It never touches your credentials.** Claude Code and Codex keep them on your computer; LumeQuota does not read, copy or ask for them.
- LumeQuota itself only connects to GitHub Releases, to check for updates and, if you ask, download them. You can turn the check off in **Ajustes** (Settings). Claude Code and Codex ask Anthropic and OpenAI for your limits on their own.
- Cursor: no session access, scraping or hidden endpoints.

## Build from source

You need stable [Rust](https://rustup.rs/), 1.92 or newer. On Linux you also need the OpenSSL development files.

```bash
git clone https://github.com/DennisRom001/LumeQuota.git
cd LumeQuota
cargo run --release
```

| Command | What it does |
|---|---|
| `cargo run --release -- --ejemplo` | Opens the app with made-up data |
| `cargo test` | Runs the tests |
| `cargo clippy --all-targets` | Checks the code |
| `scripts/dk.sh <command>` | Runs a command in the Docker development image (`docker build -t lumequota-dev scripts`) |
| `scripts/empaquetar.sh` | Builds this system's installers in `target/packager/` (needs `cargo install cargo-packager --version 0.11.8 --locked` and a release build) |
| `scripts/verificar.sh` | Formatting, tests, clippy for all three systems and licenses, in Docker |

To release a version, set the number in `Cargo.toml`, write `RELEASE_NOTES.md` and push a matching tag such as `v2.0.0`. GitHub Actions builds, tests, signs and publishes it; tags with `-alpha`, `-beta` or `-rc` come out as pre-releases.

| Path | Contents |
|---|---|
| `src/cuotas.rs` | Limits and sign-in through Claude Code and Codex |
| `src/actualizaciones.rs`, `src/instalador.rs` | Finding, downloading, verifying and installing new versions |
| `src/registros.rs`, `src/precios.rs` | Claude Code log reader and public prices |
| `src/datos.rs`, `src/modelo.rs`, `src/estimacion.rs` | Spending, providers and the Cursor cycle |
| `src/app.rs` | Windows, tray and preferences |
| `src/pildora.rs`, `src/panel.rs` and the other views | Interface |
| `src/plataforma/`, `src/bandeja.rs` | Code specific to each system |

## License

[MIT](LICENSE) © 2026 DennisRom001. [Inter](https://rsms.me/inter/) and [JetBrains Mono](https://www.jetbrains.com/lp/mono/) typefaces (OFL 1.1; their texts are in `assets/fonts/`).

LumeQuota is an independent project. It is not affiliated with, sponsored or endorsed by Anthropic (Claude), OpenAI (ChatGPT/Codex), Google (Gemini) or Anysphere (Cursor). All trademarks belong to their respective owners.
