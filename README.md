<p align="center">
  <img src="assets/icons/app_icon.png" alt="KuroMask Logo" width="128" height="128" />
</p>

<h1 align="center">KuroMask</h1>

<p align="center">
  <strong>Cross-Platform Multi-Fingerprint, Multi-Profile Anti-Association Browser Studio</strong><br />
  Built with Rust Native Desktop GUI · Local-First · Zero Cloud Dependency · Zero-MITM Native TLS · Instant Workspace Switching
</p>

<p align="center">
  <a href="README.md"><strong>English</strong></a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ja-JP.md">日本語</a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-1.85%2B-orange?logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Platform-macOS%20(arm64%2Fx64)%20%7C%20Windows%20(x64)%20%7C%20Linux-6366f1" alt="Platforms" />
  <img src="https://img.shields.io/badge/UI-Native%20Desktop%20GUI%20%2B%20System%20Tray-22d3ee" alt="Desktop GUI" />
  <img src="https://img.shields.io/badge/i18n-EN%20%7C%20%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87%20%7C%20%E6%97%A5%E6%9C%AC%E8%AA%9E-10b981" alt="i18n" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-blue" alt="MIT License" /></a>
</p>

---

## Visual Overview

<p align="center">
  <img src="assets/images/gui-preview.png" alt="KuroMask Desktop Studio Preview" width="100%" />
</p>

| App Icon (`512×512` / `.ico` / `.icns`) | System Tray / Menu Bar Icon (`44×44`) |
| :---: | :---: |
| <img src="assets/icons/app_icon.png" width="72" alt="App Icon" /> | <img src="assets/icons/tray_icon.png" width="44" alt="Tray Icon" /> |

---

## Why KuroMask?

**KuroMask** is a local-first, privacy-respecting **multi-profile, multi-fingerprint browser workspace manager** engineered in **Rust** as a native desktop application (`KuroMask.app` on macOS, `KuroMask.exe` on Windows, native binary on Linux).

It is purpose-built for **strict browser isolation, high-fidelity anti-association fingerprinting, and effortless one-click workspace switching** — without uploading a single byte of your profiles, cookies, credentials, or proxies to any cloud service.

### Key Highlights

- **Native Cross-Platform Desktop Studio UI & System Tray (`tao` + `wry` + `tray-icon`)**
  - **3-Column Master-Detail Stitch Studio Workspace** rendered inside a lightweight native OS WebView (`WKWebView` on macOS, `WebView2` on Windows, `WebKitGTK` on Linux) with **100% offline embedded assets** (zero external CDNs).
  - Features a **4-card KPI telemetry strip**, **Quick-Switch & Groups navigation rail**, live **Running Sessions dock**, scannable profile cards, a dedicated **`392px` Profile & Fingerprint Inspector** (`Fingerprint` / `Network` / `Tools` tabs + pinned `Audit` / `IP Preflight` / `Delete` footer), and **native OS system tray / menu bar** (`Show KuroMask`, `Stop All Profiles`, `Quit`).
  - Launches directly as a real desktop app (`KuroMask.app` on macOS, zero-console `KuroMask.exe` on Windows, ~7.7 MB single binary).
  - **Built-in Multi-Language UI**: defaults to **English (`en-US`)**, with instant live switching to **简体中文 (`zh-CN`)** and **日本語 (`ja-JP`)**.
- **Full-Spectrum Fingerprint Transparency, Inspector & 6-Tab Visual Editor**
  - Clicking any profile card immediately loads its full fingerprint vector in the right-hand **Profile Inspector** (Runtime, Screen/Avail/Window/DPR, WebGL GPU, Client Hints, deterministic Seed/Scope, User-Agent, WebGPU/Canvas/Audio, Fonts & Host CJK, Accept-Language/Geo/WebRTC, Proxy Route & Verified Exit IP).
  - Unified **6-Tab Fingerprint Editor** (`General & Proxy`, `OS & UA`, `Hardware & Screen`, `Graphics / Audio / Fonts`, `Locale / Geo / WebRTC`, `Raw JSON`) lets you generate from any engine, regenerate deterministic seeds, and fine-tune every single field before creating or saving.
  - **Reliable Browser Locale Launch**: synchronizes `-AppleLanguages` + `LANG`/`LC_ALL` on macOS and `<user-data-dir>/Default/Preferences` (`intl.accept_languages` / `intl.selected_languages`) across platforms so setting `ja-JP`, `en-US`, or `zh-CN` launches Chromium in the exact target language.
  - **Built-in Setup & API Guides**: Settings includes native OS file pickers, Chromium auto-detection, and official Chromium download links (`Chrome for Testing`, `Chromium`, `Ungoogled Chromium`); L2 Automation panels include `Patchright`, `nodriver`, `Zendriver`, and `CDP` references alongside loopback REST API examples.
- **Pluggable Real-Traffic Fingerprint Engine + `R01`~`R16` Consistency Audit**
  - **Preset Pool**: real collected desktop device presets (macOS Apple Silicon / Windows 10/11 NVIDIA & Intel).
  - **Probabilistic Joint Generators**: pluggable subprocess & local loopback HTTP adapter for **`BrowserForge`** and **`fpgen`**.
  - **Deterministic Seed**: every profile binds an immutable `fingerprint_seed` (`seed_only` or `seed_plus_etld1`); cloning automatically regenerates the seed and isolates `--user-data-dir`.
  - **16-Rule Consistency Guard (`R01`~`R16`)**: validates OS/UA/Client Hints/GPU/Screen/CJK/Proxy/Timezone/WebRTC/Commonness and blocks contradictory launches automatically.
- **Zero-MITM Local Transparent Authenticated Proxy Bridge & Exit IP Preflight**
  - Built-in Tokio async transparent TCP forwarder (`127.0.0.1:<ephemeral_port>`) handles authenticated **HTTP / HTTPS / SOCKS5 (RFC 1928/1929)** and remote DNS (`ATYP=0x03`) so Chromium works seamlessly with credentialed proxies.
  - **Strictly forbids TLS MITM** — preserves 100% native BoringSSL TLS (JA3/JA4) and HTTP/2 frame fingerprints.
  - Pre-launch exit IP probe aligns IANA timezone (with Windows `--timezone` ICU takeover), `Accept-Language`, `navigator.languages`, Geolocation, and WebRTC public IP.
- **Built-in Translator Extension & Pure Manual Isolation by Default**
  - Ships with a lightweight, zero-probe Manifest V3 translation extension mounted by default with per-profile override settings.
  - **L2 Page Automation is OFF by default (`automation.enabled = false`)**: guarantees zero `--remote-debugging-port` or automation flags for maximum fingerprint purity. When explicitly enabled, supports on-demand **`Patchright` / `nodriver` / `Zendriver`** over `127.0.0.1`.
- **100% Local Storage, Backups & Loopback REST API**
  - Standard OS app data paths (`~/Library/Application Support/KuroMask` on macOS, `%AppData%\KuroMask` on Windows, `~/.local/share/KuroMask` on Linux).
  - Safe ZIP backup export/import (Zip-Slip protected), **Cookie-Editor JSON ↔ Netscape `cookies.txt`** bidirectional import/export, plus an embedded `127.0.0.1:17980` L1 REST API.

---

## System Architecture

```mermaid
flowchart TB
    subgraph Desktop["KuroMask Native Desktop App (Rust · tao/wry WebView + System Tray)"]
        GUI["Stitch 3-Column Studio UI (100% Offline)\nEnglish / 简体中文 / 日本語\nMaster-Detail Inspector & 6-Tab Fingerprint Editor"]
        Tray["Native OS System Tray\nShow / Stop All / Quit"]
        API["Background L1 REST API\n(127.0.0.1:17980 Loopback Only)"]
    end

    subgraph Core["Rust Control Plane Core"]
        Store["Local Profile Store\nIsolated user_data / Clone / ZIP / Cookies"]
        FP["Fingerprint Provider Registry\nPreset Pool + BrowserForge / fpgen"]
        Audit["Consistency & Commonness Validator\n(Rules R01 ~ R16)"]
        Bridge["Zero-MITM Transparent Auth Proxy Bridge\n(127.0.0.1:ephemeral -> SOCKS5/HTTP/HTTPS)"]
        Preflight["Exit IP / Geo / Timezone Preflight"]
        Ext["Built-in Translator Extension Manager"]
        Platform["PlatformAdapter\nmacOS ProcessGroup | Windows Win32 JobObject | Linux\nAuto Chromium Discovery & Lock Cleanup"]
    end

    subgraph L2["L2 On-Demand Automation (Default OFF)"]
        Auto["Patchright / nodriver / Zendriver\n(Only when automation.enabled = true)"]
    end

    subgraph Chromium["Chromium Data Plane (Isolated --user-data-dir)"]
        Flags["--fingerprint-config / --timezone / --proxy-server\n(Zero debugging flags in Pure Manual mode)"]
        TLS["Native BoringSSL TLS (JA3/JA4) & HTTP/2"]
        Patches["Chromium C++ Patch Spec\nClientHints | Canvas+Worker Sync | WebGL/WebGPU\nAudio | Fonts+Host CJK | ICU TZ | WebRTC ICE | Ext Stealth"]
    end

    GUI & Tray & API --> Store & FP & Audit & Platform
    Preflight --> Bridge
    Platform -->|"Pure Manual Mode"| Flags
    Platform -->|"Explicit L2 Mode"| Auto -.->|"127.0.0.1 CDP"| Flags
    Ext --> Flags
    Flags --> TLS & Patches
    TLS -->|"Raw TCP Tunnel (Zero MITM)"| Bridge --> Upstream(("Upstream Proxy / Web"))
```

---

## Download & Installation

Pre-built native desktop releases are automatically built and published on every version tag via GitHub Actions on the **[Releases](https://github.com/tim-today/KuroMask/releases)** page:

| Platform | Architecture | Package | Launch Experience |
| :--- | :--- | :--- | :--- |
| **macOS** | Apple Silicon (`arm64`) | `KuroMask-<ver>-macos-arm64.dmg` / `.zip` | Drag `KuroMask.app` to Applications & double-click |
| **macOS** | Intel (`x86_64`) | `KuroMask-<ver>-macos-x64.dmg` / `.zip` | Drag `KuroMask.app` to Applications & double-click |
| **Windows 10/11** | `x86_64` | `KuroMask-<ver>-windows-x64.zip` | Double-click `KuroMask.exe` (native GUI, no console window) |
| **Linux** | `x86_64` | `KuroMask-<ver>-linux-x64.tar.gz` | Run `./kuromask` or install `kuromask.desktop` |

> **macOS Gatekeeper Note**: For unsigned open-source builds, if macOS warns on first launch, run `xattr -cr /Applications/KuroMask.app` once.

---

## Building from Source

### Prerequisites
- **Rust** `1.90+` (`cargo` & `rustc`)
- **Linux only**: `sudo apt-get install -y libgtk-3-dev libwebkit2gtk-4.1-dev libsoup-3.0-dev libayatana-appindicator3-dev libxdo-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev`
- **Optional Python extras** (only if using live `BrowserForge`, `Patchright`, `nodriver`, or `Zendriver`):
  ```bash
  pip install -r providers/python/requirements.txt
  ```

### Build & Run
```bash
# Run full unit & integration test suite
cargo test

# Build optimized release binary
cargo build --release

# Launch native desktop GUI (default)
./target/release/kuromask

# Or package a clickable macOS KuroMask.app + DMG locally
./scripts/package_macos_app.sh target/release/kuromask v1.1.0 dist 1

# Optional: run headless L1 loopback API + embedded Studio Web UI
./target/release/kuromask --headless
```

---

## Anti-Association Consistency Audit Matrix (`R01`~`R16`)

Every profile is checked before creation, update, and launch. Any **`BLOCK`** violation prevents accidental fingerprint leaks:

| Rule | Dimension | Core Invariant | Level |
| :--- | :--- | :--- | :--- |
| `R01` | OS / UA / Platform | `target_os`, `user_agent`, `navigator.platform`, and `Sec-CH-UA-Platform` must match | `BLOCK` |
| `R02` | Client Hints Version | `brands` / `full_version_list` major version must match `Chrome/<major>` in UA; `mobile = false` | `BLOCK` |
| `R03` | CPU Arch & GPU Stack | No Direct3D on macOS; no Apple Metal on Windows; macOS ARM64 pairs with Apple GPU | `BLOCK` |
| `R04` | WebGL ↔ WebGPU | Enabled WebGPU vendor & limits backend must match WebGL renderer family | `BLOCK` |
| `R05` | Hardware Bounds | `device_memory ∈ {0.25,0.5,1,2,4,8}`; macOS desktop `max_touch_points = 0` | `BLOCK` |
| `R06` | Screen & Window | `avail_left + avail_width <= width`, `avail_top + avail_height <= height`, `initial_window <= avail` | `BLOCK` |
| `R07` | Scale Factor | Warns on atypical Windows DPR values (`1.25`/`1.5`/`1.75`) under macOS | `WARN` |
| `R08` | Seed & Worker Sync | `fingerprint_seed` globally unique; Canvas farbling requires `sync_workers` & `sync_iframes` | `BLOCK` |
| `R09` | Fonts & Host CJK | Font pack matches target OS while preserving real host CJK fallback fonts to prevent mojibake | `BLOCK` |
| `R10` | Proxy & Zero-MITM | `tls_mitm_forbidden = true`; enabled proxy requires `remote_dns = true` & local auth bridge | `BLOCK` |
| `R11` | Exit IP ↔ Timezone | Exit IP country must remain plausible against configured IANA timezone | `BLOCK` |
| `R12` | Windows ICU Timezone | Windows hosts require `--timezone` / ICU takeover rather than `TZ` env var alone | `BLOCK` |
| `R13` | WebRTC Leak Guard | Proxy mode enforces `disable_non_proxied_udp` / `proxy_only` and aligns ICE public IP | `BLOCK` |
| `R14` | Manual Mode Purity | `automation.enabled = false` strictly forbids `--remote-debugging-*` and `--enable-automation` | `BLOCK` |
| `R15` | Extension Anti-Probe | Mounted extensions require blocking `chrome-extension://` web probes | `BLOCK`/`WARN` |
| `R16` | Commonness Score | Blocks ultra-rare combinations (`< 0.15`), warns below `0.35` | `BLOCK`/`WARN` |

---

## L1 Local Loopback REST API (`127.0.0.1:17980`)

Even while running the desktop GUI, KuroMask exposes a loopback-only REST API (non-loopback binds are rejected at startup):

| Method & Path | Description |
| :--- | :--- |
| `GET /api/v1/health` | Host OS/arch, detected Chromium path, CJK fallback fonts, running count |
| `GET /api/v1/presets` | List built-in & custom real device presets |
| `GET /api/v1/fingerprint/providers` | List available providers (`preset_pool`, `browserforge`, `fpgen`) |
| `POST /api/v1/fingerprint/generate` | Generate & validate a fingerprint preview |
| `GET / POST /api/v1/profiles` | List/filter profiles or create a new isolated profile |
| `GET / PUT / DELETE /api/v1/profiles/{id}` | Read, update (with audit), or delete a profile |
| `POST /api/v1/profiles/{id}/clone` | Clone with regenerated `fingerprint_seed` & isolated `user_data` |
| `POST /api/v1/profiles/{id}/validate` | Execute `R01`~`R16` consistency audit |
| `POST /api/v1/profiles/{id}/preflight` | Probe exit IP via proxy bridge & align timezone/locale/geo/WebRTC |
| `POST /api/v1/profiles/{id}/start` / `stop` | Launch or gracefully terminate process group & proxy bridge |
| `GET /api/v1/profiles/{id}/export` & `POST /api/v1/profiles/import` | ZIP backup export & Zip-Slip safe import |
| `GET / POST /api/v1/profiles/{id}/cookies?format=json\|netscape` | Bidirectional Cookie-Editor JSON & Netscape cookies import/export |
| `POST /api/v1/profiles/{id}/automation/run` | On-demand L2 runner (`403` when `automation.enabled = false`) |

---

## Documentation & Specs

- **Architecture & Rule Matrix**: [docs/step1-architecture.md](docs/step1-architecture.md)
- **Profile Config JSON Schema (Draft 2020-12)**: [schemas/profile_config.schema.json](schemas/profile_config.schema.json) · [Example JSON](schemas/profile_config.example.json)
- **Chromium C++ Kernel Patch Specifications**: [chromium-patches/README.md](chromium-patches/README.md)
  - [01. `--fingerprint-config` & Shared Memory Farbling PRNG](chromium-patches/specs/01_fingerprint_config_switch.md)
  - [02. Cross-Platform `--timezone` ICU Override](chromium-patches/specs/02_timezone_icu_override.md)
  - [03. Blink/V8 Farbling, Worker Sync & Host CJK Preservation](chromium-patches/specs/03_blink_v8_farbling.md)
  - [04. Zero-MITM Net, WebRTC ICE Replacement & Extension Stealth](chromium-patches/specs/04_net_webrtc_ext_stealth.md)

---

## License

Released under the [MIT License](LICENSE).
