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

- **Isolated Multi-Profile Workspaces**: Each profile runs in its own isolated `--user-data-dir` with an independent deterministic fingerprint seed, cookies, and storage — switch or run multiple workspaces side by side.
- **Full-Spectrum Fingerprint Inspector & Editor**: Inspect and customize OS, User-Agent, Client Hints, CPU/RAM, screen resolution & DPR, WebGL/WebGPU, Canvas, Audio, fonts, locale, timezone, geolocation, and WebRTC. Supports built-in real device presets as well as pluggable `BrowserForge` / `fpgen` generators with automatic consistency validation.
- **Zero-MITM Authenticated Proxy Bridge**: Built-in local proxy bridge supports authenticated **HTTP / HTTPS / SOCKS5** (with remote DNS) without intercepting or decrypting TLS — preserving Chromium's native BoringSSL TLS & HTTP/2 fingerprints.
- **Exit IP, Timezone & Locale Alignment**: One-click exit IP preflight automatically aligns timezone, geolocation, and WebRTC IP; synchronizes browser UI and web language (`en-US`, `ja-JP`, `zh-CN`, etc.) across platforms.
- **100% Local-First & Portable**: All profiles, credentials, and cookies stay strictly on your machine. Includes ZIP profile backup/restore, Cookie-Editor JSON / Netscape `cookies.txt` import & export, built-in translation extension, and optional local-only automation (`Patchright` / `nodriver` / `Zendriver`, disabled by default).
- **Multi-Language Desktop App**: Native desktop app for macOS, Windows, and Linux with live UI switching between **English**, **简体中文**, and **日本語**.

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

## Download

Pre-built desktop packages are available on the **[Releases](https://github.com/tim-today/KuroMask/releases)** page:

| Platform | Architecture | Package |
| :--- | :--- | :--- |
| **macOS** | Apple Silicon (`arm64`) | `KuroMask-<ver>-macos-arm64.dmg` / `.zip` |
| **macOS** | Intel (`x86_64`) | `KuroMask-<ver>-macos-x64.dmg` / `.zip` |
| **Windows** | `x86_64` | `KuroMask-<ver>-windows-x64.zip` |
| **Linux** | `x86_64` | `KuroMask-<ver>-linux-x64.tar.gz` |

> **Requirements**: A local Chromium or Google Chrome installation (configurable in **Settings**).  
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
./scripts/package_macos_app.sh target/release/kuromask v1.0.0 dist 1

# Optional: run headless local API + Web UI on 127.0.0.1:17980
./target/release/kuromask --headless
```

---

## License

[MIT](LICENSE)
