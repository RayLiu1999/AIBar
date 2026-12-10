<div align="center">

<img src="docs/assets/icon.svg" width="96" height="96" alt="AIBar Icon" />

# AIBar

**An AI subscription usage dashboard for the Windows system tray and macOS menu bar**

Check how much of your Claude, Codex, Antigravity and other quotas is left, when they reset, and whether your current pace will last — without opening a browser or a CLI.

<p>
  <a href="README.md">繁體中文</a> · <strong>English</strong>
</p>

<p>
  <a href="https://github.com/RayLiu1999/AIBar/actions/workflows/ci.yml"><img src="https://github.com/RayLiu1999/AIBar/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/RayLiu1999/AIBar/releases/latest"><img src="https://img.shields.io/github/v/release/RayLiu1999/AIBar?color=4CB5C1" alt="Latest Release" /></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS-26303B" alt="Platform: Windows & macOS" />
  <a href="LICENSE"><img src="https://img.shields.io/github/license/RayLiu1999/AIBar?color=7BC88A" alt="MIT License" /></a>
</p>

<p>
  <a href="#highlights">Highlights</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#supported-services">Supported Services</a> ·
  <a href="#installation">Installation</a> ·
  <a href="#data-and-privacy">Privacy</a>
</p>

<br />

<img src="docs/assets/overview.png" width="820" alt="AIBar side-by-side overview in dark mode" />

</div>

---

## Highlights

- **At-a-glance tray indicator**: Shows the remaining percentage of your focused service right in the tray or menu bar, with a service-colored border. Turns yellow below 30% and red below 10%; hover for a summary of every service.
- **Pace marker & runout forecast**: Every progress bar marks where your usage should be by elapsed time, telling you whether you are on track ("18% under pace · lasts until reset") or when you will run out.
- **Zero-password, read-only credentials**: Reuses credentials already signed in via your local CLIs, read-only and never refreshing tokens behind your back. OpenRouter API keys are encrypted with Windows DPAPI or stored in the macOS Keychain.
- **Tiny native footprint**: Built with Rust + Slint. Single ~8 MB executable on Windows with no runtime to install, ~30 MB of memory while hidden, and 0% idle CPU.
- **Adaptive layout & native polish**: Switch between compact list and side-by-side multi-column overview, automatic system dark/light theme, 80% & 95% threshold notifications, and SHA256-verified one-click in-app updates.

> Inspired by [CodexBar](https://github.com/steipete/CodexBar) for macOS, deliberately focused in scope with native Windows and macOS support. UI text is currently in Traditional Chinese.

---

## Screenshots

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/assets/detail.png" alt="Single provider detail view" />
      <br />
      <sub><strong>Provider Detail</strong>: absolute reset times, banked resets breakdown, credential source, and quick link to the official usage page</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/assets/overview-light.png" alt="Light theme list mode" />
      <br />
      <sub><strong>Light Theme & List Mode</strong>: automatically follows your system appearance with a compact vertical layout</sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="docs/assets/settings.png" width="660" alt="Settings and provider management" />
      <br />
      <sub><strong>Settings & Provider Management</strong>: reorder or toggle providers, manage multiple named OpenRouter API keys, notifications, and updates</sub>
    </td>
  </tr>
</table>

---

## Supported Services

| Service | Quotas shown | Data source |
| --- | --- | --- |
| **Claude** (subscription) | 5-hour, weekly (including per-model), banked resets and their expiry | Claude Code credentials `~/.claude/.credentials.json` (Keychain on macOS) |
| **Codex** (subscription) | 5-hour, weekly, banked resets and their expiry | Codex CLI credentials `~/.codex/auth.json` |
| **Antigravity** | 5-hour and weekly per model group | Running Antigravity app (local language server, no internet access); signed-in `agy` CLI when the app is closed |
| **Command Code** | 5-hour, weekly, monthly, and spend this period | Command Code CLI credentials `~/.commandcode/auth.json` |
| **OpenRouter** | Spend and spending limit per key, account credit balance; multiple named keys | API keys pasted in Settings (encrypted with DPAPI on Windows, Keychain on macOS) |

> Any service whose CLI you have logged in to is enabled automatically on first launch. When a token expires, AIBar does **not** refresh it itself (which could log your CLI out); it simply prompts you to run the CLI once in a terminal.

---

## Installation

### Windows (Windows 10 / 11 x64)

1. Download `AIBar-<version>-windows-x64.exe` (or the zip with README and LICENSE) from [GitHub Releases](https://github.com/RayLiu1999/AIBar/releases/latest). Verify downloads with the attached `SHA256SUMS.txt`.
2. Move it to a permanent folder (e.g. `%LOCALAPPDATA%\Programs\AIBar\`) and run it. No runtime required.
3. On first launch, Windows SmartScreen may show "Windows protected your PC" because the binary is unsigned; click **More info → Run anyway**.
4. Enable **Start with Windows** in Settings to keep it running. Future updates can be installed directly from the in-app **Update** button.

> Tip: The tray icon may start hidden under the taskbar `^` overflow; drag it onto the taskbar to keep it always visible.

<details>
<summary>Build from source (Windows)</summary>

1. Install [Rust](https://rustup.rs/) (stable, target `x86_64-pc-windows-msvc`).
2. Install Visual Studio Build Tools (or Visual Studio) with **Desktop development with C++** (includes the Windows SDK).
3. Build:

   ```powershell
   git clone https://github.com/RayLiu1999/AIBar.git
   cd AIBar
   cargo build --release
   ```

4. The built binary is at `target\release\aibar.exe`; continue with steps 2–4 above.

</details>

### macOS (macOS 13+, Apple Silicon)

1. Download `AIBar-<version>-macos-arm64.zip` (ad-hoc signed) from [GitHub Releases](https://github.com/RayLiu1999/AIBar/releases/latest).
2. Unzip and move `AIBar.app` to `~/Applications` or `/Applications`. Running from `AIBar.app` enables start at login, notifications, and one-click in-app updates.

**macOS details:**
- The menu bar displays the remaining percentage next to the icon; click to open the borderless panel, and click outside, press `Esc`, or click the icon again to dismiss.
- Claude's credentials are read (never modified) from Keychain via the system `security` tool. If you deny the Keychain prompt, AIBar will not nag again until you click **Refresh now**.
- Antigravity is supported through the `agy` CLI.

<details>
<summary>Build from source (macOS)</summary>

Requires [Rust](https://rustup.rs/), Xcode Command Line Tools, and [just](https://just.systems/):

```sh
git clone https://github.com/RayLiu1999/AIBar.git
cd AIBar
just install-macos   # bundles and installs to ~/Applications
```

If you have a signing identity, set `AIBAR_SIGN_IDENTITY` (e.g. `"Apple Development"`) so macOS recognizes rebuilt versions as the same app; otherwise the bundle is ad-hoc signed.

</details>

---

## Usage

| Feature | Details |
| --- | --- |
| **Tray / Menu Bar Icon** | Shows the remaining percentage of the tightest quota for the *focused service* (first enabled service on Overview, or the selected provider tab). Below 30% turns yellow, below 10% turns red, stale data turns gray, and errors add a yellow dot. |
| **Window Controls** | Left-click the tray icon to toggle the main window (movable and resizable with saved position; `X` or `Esc` hides back to tray). Right-click for Refresh now, Settings, About, and Quit. |
| **Overview Layout** | Toggle between **List** (stacked vertically) and **Side by side** (widens the window to show all services at once) at the top right of the Overview tab. |
| **Notifications** | Sends a system notification when any quota passes 80% and 95% used, once each until it resets. |
| **Auto-Update** | Checks GitHub Releases on startup and daily in the background. When a new version is available, a banner appears at the top (or check manually under **Settings → About**); clicking **Update** verifies SHA256 and restarts into the new version. |

> **Refresh rate**: Every 10 minutes in the background; opening the window refreshes data older than 5 minutes, plus manual refresh anytime. Because Claude's usage endpoint is rate-limited per account (including CodexBar or Claude Code's `/usage`), polling more frequently is discouraged.

---

## Data and Privacy

- **Read-only credentials**: AIBar only reads existing CLI credentials and never modifies them; tokens stay in memory only.
- **Zero telemetry**: No analytics or crash reporting. Network requests go solely to each provider's official domain and GitHub Releases (update checks); Antigravity communicates over `127.0.0.1` only.
- **Local data directory**: `%APPDATA%\AiBar\` on Windows and `~/Library/Application Support/AIBar/` on macOS (OpenRouter API keys live in Keychain on macOS, with no `secrets.bin`).

<details>
<summary>Files written locally</summary>

| File | Contents |
| --- | --- |
| `config.json` | Enabled services and order, display mode, window position, and other preferences |
| `snapshots.json` | Last usage snapshot per service (no tokens or emails; accounts stored as a hash) |
| `secrets.bin` | OpenRouter API keys encrypted with Windows DPAPI (readable only by the same Windows user) |
| `notified.json` | Already-sent notifications to avoid duplicates |
| `aibar.log` | Diagnostic log (status codes and timings only; never tokens or response bodies), rotated at 1 MB |

</details>

---

## Troubleshooting

| Problem | What to do |
| --- | --- |
| **Claude shows "rate limited"** | The endpoint is rate-limited per account; AIBar retries automatically at the shown time. If CodexBar or another tool runs elsewhere, increase its refresh interval |
| **"Token expired"** | Run the matching CLI once in a terminal (`claude`, `codex`); the next refresh recovers automatically |
| **Antigravity shows "not running"** | Open the Antigravity app, or install and sign in to the `agy` CLI; this is informational, not an error |
| **No notifications** | Run `aibar.exe --notify-test` to send a test notification and ensure AIBar is allowed in system notification settings |
| **Numbers differ from the official page** | Run `aibar.exe --probe claude` (or another service ID) to inspect the endpoint response structure with string values masked |

---

## Development

- **Stack**: Rust + [Slint](https://slint.dev/) (UI & system tray), `ureq` (HTTP), `windows` crate (Win32 & WinRT), `objc2` (AppKit). Platform APIs live under `src/platform/`, and each provider's endpoint logic lives in `src/providers/<service>.rs`.
- **Docs**: Spec [`docs/spec.md`](docs/spec.md) · Glossary [`CONTEXT.md`](CONTEXT.md) · Architecture Decisions [`docs/adr/`](docs/adr/) (in Traditional Chinese).
- **Checks**: Run `just check` locally (`cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, and `cargo test --locked`).
- **Releasing**: Bump `version` in `Cargo.toml`, commit, and push a matching tag (e.g. `git tag -a v0.2.0 -m "v0.2.0"` and `git push origin v0.2.0`); the Release workflow builds and attaches binaries, zips, and checksums.

---

## Disclaimer & License

Except for OpenRouter, AIBar relies on **unofficial** usage endpoints that may change at any time or not be officially supported. Use it for personal purposes at a low polling rate. This project is not affiliated with Anthropic, OpenAI, Google, Command Code, or OpenRouter.

Released under the [MIT License](LICENSE). The UI uses Slint under its Royalty-free license; the About page in Settings displays the required Slint attribution.
