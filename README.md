<p align="center">
  <img src="assets/icons/app_icon.png" alt="KuroMask" width="88" height="88" />
</p>

<h1 align="center">KuroMask</h1>

<p align="center">
  <strong>Local-First Multi-Fingerprint, Multi-Profile Browser Studio</strong><br />
  Strict profile isolation · Zero-MITM native TLS · Instant workspace switching
</p>

<p align="center">
  <a href="README.md"><strong>English</strong></a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ja-JP.md">日本語</a>
</p>

<p align="center">
  <a href="https://github.com/tim-today/KuroMask/actions/workflows/ci.yml"><img src="https://github.com/tim-today/KuroMask/actions/workflows/ci.yml/badge.svg" alt="CI Status" /></a>
  <a href="https://github.com/tim-today/KuroMask/releases"><img src="https://img.shields.io/github/v/release/tim-today/KuroMask?color=6960fc&label=Release" alt="Release" /></a>
  <img src="https://img.shields.io/badge/Platform-macOS%20%7C%20Windows%20%7C%20Linux-38bdf8" alt="Platforms" />
  <img src="https://img.shields.io/badge/i18n-EN%20%7C%20%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87%20%7C%20%E6%97%A5%E6%9C%AC%E8%AA%9E-10b981" alt="i18n" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-918fa1" alt="MIT License" /></a>
</p>

<p align="center">
  <img src="assets/images/gui-preview.png" alt="KuroMask Studio Preview" width="100%" />
</p>

---

## Features

- **Isolated Multi-Profile Workspaces & Session Persistence**: Each profile runs in its own isolated `--user-data-dir` with an independent deterministic fingerprint seed, cookies, and storage. Automatically remembers open browser tabs on close and restores them seamlessly on next launch.
- **Deep Fingerprint Runtime & One-Click Chromium Setup**: Built-in per-profile MV3 fingerprint engine synchronizes HTTP `User-Agent` / `Sec-CH-UA*` / `Accept-Language` headers with `MAIN`-world JS (`NavigatorUAData`, hardware, screen/DPR, WebGL/WebGPU, deterministic Canvas/Audio/TextMetrics farbling, fonts, timezone/DST, geolocation, WebRTC) plus **synchronous `iframe` and `Worker` thread penetration**. Includes one-click **Chrome for Testing 134** installation right inside Settings.
- **Zero-MITM Proxy Bridge (HTTP / HTTPS / SOCKS5 / SSH)**: Built-in local proxy bridge supports authenticated **HTTP / HTTPS / SOCKS5** and native **SSH tunnels** (password or OpenSSH/PEM private key, zero external `ssh` binary) with remote DNS — preserving Chromium's native BoringSSL TLS & HTTP/2 fingerprints without MITM.
- **Exit IP, Timezone & Locale Alignment**: One-click exit IP preflight automatically aligns timezone, geolocation, and WebRTC IP; synchronizes browser UI and web language (`en-US`, `ja-JP`, `zh-CN`, etc.) across platforms.
- **Batch Operations & Cross-Machine Portability**: Multi-select profiles for one-click **batch proxy configuration** and **multi-profile bundle ZIP export/import** (migrating full configs, cookies, login states, and saved tab sessions to another machine). Also supports Cookie-Editor JSON / Netscape `cookies.txt`, built-in translation extension, and optional local-only automation (`Patchright` / `nodriver` / `Zendriver`, disabled by default).
- **Clean Collapsible Multi-Language Desktop App**: Native desktop app for macOS, Windows, and Linux with collapsible icon rail & on-demand fingerprint inspector, plus live UI switching between **English**, **简体中文**, and **日本語**.

---

## Anti-Association Consistency Audit (`R01`~`R16`)

Every profile is automatically validated on creation, edit, and launch. Any **`BLOCK`** violation prevents mismatched or leaky sessions from starting:

| Rule | Dimension | Core Invariant | Level |
| :--- | :--- | :--- | :--- |
| `R01` | OS / UA / Platform | `target_os`, `user_agent`, `navigator.platform`, and `Sec-CH-UA-Platform` must match | `BLOCK` |
| `R02` | Client Hints Version | `brands` / `full_version_list` major version matches `Chrome/<major>` in UA; `mobile = false` | `BLOCK` |
| `R03` | CPU Arch & GPU Stack | No Direct3D on macOS; no Apple Metal on Windows; macOS ARM64 pairs with Apple GPU | `BLOCK` |
| `R04` | WebGL ↔ WebGPU | Enabled WebGPU vendor & limits backend align with the WebGL renderer family | `BLOCK` |
| `R05` | Hardware Bounds | `device_memory ∈ {0.25,0.5,1,2,4,8}`; macOS desktop `max_touch_points = 0` | `BLOCK` |
| `R06` | Screen & Window | `avail_left + avail_width <= width`, `avail_top + avail_height <= height`, `initial_window <= avail` | `BLOCK` |
| `R07` | Scale Factor | Flags atypical Windows DPR values (`1.25`/`1.5`/`1.75`) under macOS | `WARN` |
| `R08` | Seed & Worker Sync | `fingerprint_seed` globally unique; Canvas farbling requires `sync_workers` & `sync_iframes` | `BLOCK` |
| `R09` | Fonts & Host CJK | Font pack matches target OS while preserving real host CJK fallback fonts to avoid mojibake | `BLOCK` |
| `R10` | Proxy & Zero-MITM | `tls_mitm_forbidden = true`; enabled proxy enforces `remote_dns = true` & local auth bridge | `BLOCK` |
| `R11` | Exit IP ↔ Timezone | Exit IP country remains consistent with the configured IANA timezone | `BLOCK` |
| `R12` | Windows ICU Timezone | Windows hosts require `--timezone` ICU takeover rather than `TZ` env var alone | `BLOCK` |
| `R13` | WebRTC Leak Guard | Proxy mode enforces `disable_non_proxied_udp` / `proxy_only` and aligns ICE public IP | `BLOCK` |
| `R14` | Manual Mode Purity | `automation.enabled = false` strictly forbids `--remote-debugging-*` and `--enable-automation` | `BLOCK` |
| `R15` | Extension Anti-Probe | Mounted extensions block `chrome-extension://` web probing | `BLOCK`/`WARN` |
| `R16` | Commonness Score | Blocks ultra-rare combinations (`< 0.15`), warns below `0.35` | `BLOCK`/`WARN` |

---

## Platform Verification & Test Pass Rates

| Platform | Automated CI Suite | Release Packaging | Live Fingerprint & Stealth Audit |
| :--- | :---: | :---: | :--- |
| **macOS** (`arm64` / `x64`) | **8 / 8 (100%)** | `.dmg` + `.zip` (`KuroMask.app`) | HTTP `Sec-CH-UA*` (12 headers) · `NavigatorUAData` · WebGL/Canvas/Audio · Sync `iframe` · `Worker` · 0 Global Leaks |
| **Windows** (`x64`) | **8 / 8 (100%)** | `.zip` (`KuroMask.exe`) | Verified via `windows-latest` MSVC CI & Release pipeline (pure `ring`, zero NASM) |
| **Linux** (`x64`) | **8 / 8 (100%)** | `.tar.gz` (`kuromask`) | Verified via `ubuntu-latest` WebKitGTK CI & Release pipeline |

> Each newly generated or cloned profile automatically diversifies across **18 authentic Chrome Stable builds (131–134)** with official Chromium GREASE brand permutations, distinct OS patch versions, and unique deterministic `fingerprint_seed` values.

---

## Download

Pre-built desktop packages are available on the **[Releases](https://github.com/tim-today/KuroMask/releases)** page:

| Platform | Architecture | Package |
| :--- | :--- | :--- |
| **macOS** | Apple Silicon (`arm64`) | `KuroMask-<ver>-macos-arm64.dmg` / `.zip` |
| **macOS** | Intel (`x86_64`) | `KuroMask-<ver>-macos-x64.dmg` / `.zip` |
| **Windows** | `x86_64` | `KuroMask-<ver>-windows-x64.zip` |
| **Linux** | `x86_64` | `KuroMask-<ver>-linux-x64.tar.gz` |

> **Requirements**: A Chromium / Chrome for Testing binary (can be installed with one click inside **Settings** for full deep fingerprint support).  
> **macOS Note**: For unsigned open-source builds, run `xattr -cr /Applications/KuroMask.app` once if Gatekeeper prompts on first launch.

---

## Build from Source

Requires **Rust 1.90+** (on Linux, also install `libgtk-3-dev libwebkit2gtk-4.1-dev libsoup-3.0-dev libayatana-appindicator3-dev`).

```bash
# Run tests
cargo test

# Build and run release desktop app
cargo build --release
./target/release/kuromask

# Optional: package macOS KuroMask.app + DMG
./scripts/package_macos_app.sh target/release/kuromask v1.1.1 dist 1

# Optional: run headless local API + Web UI on 127.0.0.1:17980
./target/release/kuromask --headless
```

---

## License

[MIT](LICENSE)
