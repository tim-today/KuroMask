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
  <img src="https://img.shields.io/badge/Platform-macOS%20%7C%20Windows%20%7C%20Linux%20%7C%20Android-38bdf8" alt="Platforms" />
  <img src="https://img.shields.io/badge/i18n-EN%20%7C%20%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87%20%7C%20%E6%97%A5%E6%9C%AC%E8%AA%9E-10b981" alt="i18n" />
  <a href="AGENTS.md"><img src="https://img.shields.io/badge/AI%20Agents-AGENTS.md-8b5cf6" alt="AI Agent Guide" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Non--Commercial-f59e0b" alt="PolyForm Noncommercial 1.0.0" /></a>
</p>

<p align="center">
  <img src="assets/images/gui-preview.png" alt="KuroMask Studio Preview" width="100%" />
</p>

---

## Features

- **Isolated Multi-Profile Workspaces & Session Persistence**: Each profile runs in its own isolated `--user-data-dir` with an independent deterministic fingerprint seed, cookies, and storage. Automatically remembers open browser tabs on close and restores them seamlessly on next launch.
- **Multi-Version C++ Fingerprint Kernel Library (`fingerprint-chromium`, Default)**: Built-in **Kernel Library** inside Settings lets you install and manage **multiple Chromium major versions side by side** (e.g., `152` / `150` / `148` / `144` / `142` / `139`, plus custom local builds) with a live download progress bar (percent, MB, speed, ETA, mirror source). Bind each profile to a specific real engine version — or enable **auto-rotation** across installed versions — so profiles naturally differ in **Chromium major version, BoringSSL TLS/JA4, HTTP/2 frames, V8/WebAPI features, GREASE, Canvas/WebGL/Audio, and real hardware pairing** with **zero `--load-extension`**, **zero JS hooks**, and **zero Version Lie**. Includes forward-only downgrade protection to keep Chromium profile databases intact. Also supports **Official Google Chrome** (no fingerprint diff; isolates Cookie / Storage / IP only).
- **Zero-MITM Proxy Bridge & Live Test**: Built-in local loopback proxy bridge supports authenticated **HTTPS (TLS) / HTTP / SOCKS5** and **SSH tunnels** with remote DNS and a one-click inline **Test** button — preserving Chromium's native BoringSSL TLS & HTTP/2 fingerprints without MITM.
- **Native SSH Tunnel & One-Click Remote Proxy Wizard**: Pure-Rust SSH2 tunnel (password / PAM / OpenSSH & PEM keys, zero external `ssh` binary) plus a built-in **3-step SSH Remote Proxy Wizard** that detects existing proxies on the server for one-click reuse (preventing duplicates), scans verified free TCP ports, deploys **HTTPS (`http+tls`) or SOCKS5** proxies via GOST v3 (with `systemd` and Python fallback for SOCKS5 only), and supports one-click uninstall with firewall cleanup.
- **Mandatory Pre-Launch Exit IP, Timezone & Geolocation Alignment**: Every launch automatically runs exit IP preflight first and waits for the live result to align timezone, geolocation, WebRTC IP, and locale before opening the browser — eliminating stale timezone/location mismatches.
- **Batch Operations & Cross-Machine Portability**: Multi-select profiles for one-click **batch proxy configuration**, **batch delete** (safely stops running instances first), and **multi-profile bundle ZIP export/import** (migrating full configs, cookies, login states, and saved tab sessions to another machine). Also supports Cookie-Editor JSON / Netscape `cookies.txt`, built-in translation extension, and optional local-only automation (`Patchright` / `nodriver` / `Zendriver`, disabled by default).
- **Clean Collapsible Multi-Language Desktop App, Mobile Responsive UI & Android Support**: Native desktop app for macOS, Windows, and Linux with compact high-density profile list, collapsible icon rail & on-demand fingerprint inspector, plus **Android APK** support (`libkuromask.so` JNI control plane + isolated WebView containers + `VpnService` traffic routing) and mobile-adapted responsive layout. Includes **About** panel, automatic **GitHub Release update detection**, and live UI switching between **English**, **简体中文**, and **日本語**.

---

## Multi-Version C++ Fingerprint Kernel Library

Avoid single-version homogeneity without triggering Version Lies by running multiple real C++-patched Chromium engines side by side:

| Capability | How It Works | Why It Matters |
| :--- | :--- | :--- |
| **Local / Online / Custom Kernel Tabs** | Switch seamlessly between **Local Installed**, **Online Catalog** (live GitHub Releases list with file size, arch compatibility, and one-click download + live progress bar), and **Add Local File** (auto-detects version from binary / `Info.plist`) | Zero guesswork finding available builds; genuine cross-major differentiation across TLS/JA4, HTTP/2, V8 features, and Client Hints |
| **Per-Profile Binding & Auto-Rotation** | Bind each profile to a specific installed kernel version or select **Auto-Rotate** on creation to balance profiles evenly across installed engines | Prevents all accounts from sharing one identical Chromium major build |
| **Realistic Hardware Pairing & Downgrade Guard** | Automatically pairs Apple Silicon GPU models with authentic core counts & stable OS versions; blocks downgrading an existing profile's Chromium major version | Eliminates PixelScan `Masking detected` mismatches and protects profile Cookie/WebData SQLite databases |

---

## SSH Tunnel & One-Click Remote Proxy Wizard

Turn any Linux VPS into an isolated browser exit node with zero manual server setup:

| Mode / Capability | How It Works | Best For |
| :--- | :--- | :--- |
| **Native SSH Tunnel (`ssh`)** | Pure-Rust `russh` (`ring`) direct-tcpip multiplexing over SSH2 (password, keyboard-interactive, or OpenSSH/PEM private key, remote DNS, zero external CLI) | Instant zero-footprint exit routing through any SSH host |
| **Existing Proxy Detection & Reuse** | Scans the SSH server for existing KuroMask proxies (auto-extracting credentials) and third-party daemons (`squid`, `3proxy`, `tinyproxy`, `danted`, `microsocks`, `gost`, `glider`), blocking accidental duplicate deployments | Reusing an already-configured VPS across multiple profiles |
| **3-Step One-Click Deploy Wizard** | Auto-scans **5 verified free TCP ports** on the VPS, installs **GOST v3** (Python 3 fallback for SOCKS5 only) with 20-char random auth + `systemd` + firewall rules, verifies exit IP, and auto-fills the form | Deploying a **TLS-encrypted HTTPS (`http+tls`)** or SOCKS5 proxy without SSH TCP-over-TCP bottlenecks |
| **One-Click Uninstall & Rollback** | Stops & removes individual port services or cleans all KuroMask proxies, binaries, and `ufw`/`firewalld`/`iptables` rules in one click | Clean teardown and port reclamation |

The wizard defaults to **HTTPS (GOST `http+tls`)**. Reuse an active HTTPS proxy or keep the existing HTTP service and deploy HTTPS on a separate port. If GOST is unavailable, HTTPS deployment stops. After checking the exit IP, apply the result, save the profile and restart any running browser.

Verify the SSH host key through a trusted channel and enroll it in `~/.ssh/known_hosts` before connecting. HTTPS proxies use public CA and hostname/IP validation by default. For self-signed GOST proxies, the wizard reads the leaf certificate SHA-256 over verified SSH. Inspect and save the proxy again when upgrading an old profile or after a certificate change.

The Network panel distinguishes saved settings, launch details and exit checks. Its optional Google test uses the running local bridge. Legacy browser directories must have a single owner.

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

## Third-Party Fingerprint & Anti-Bot Benchmarks

Verified live with KuroMask's default **C++ Fingerprint Kernel (`fingerprint-chromium`)** across 6 industry-recognized fingerprint, consistency, and anti-bot evaluation platforms:

<p align="center">
  <img src="https://img.shields.io/badge/Pixelscan-Consistent%20%7C%20No%20Masking-10b981?style=for-the-badge" alt="Pixelscan Consistent" />
  <img src="https://img.shields.io/badge/BrowserScan-100%25%20Authenticity-10b981?style=for-the-badge" alt="BrowserScan 100%" />
  <img src="https://img.shields.io/badge/BrowserCheak-100%20%2F%20100-10b981?style=for-the-badge" alt="BrowserCheak 100/100" />
  <img src="https://img.shields.io/badge/BrowserInsight-No%20Masking%20Detected-10b981?style=for-the-badge" alt="BrowserInsight Safe" />
  <img src="https://img.shields.io/badge/Cloudflare%20Turnstile-Silent%20PASS-f97316?style=for-the-badge" alt="Cloudflare Turnstile PASS" />
  <img src="https://img.shields.io/badge/FingerprintJS%20v3%2B-Per--Profile%20Isolated-6960fc?style=for-the-badge" alt="FingerprintJS Isolated" />
</p>

| Platform | What It Evaluates | Live Test Result |
| :--- | :--- | :--- |
| <img src="assets/icons/benchmarks/pixelscan.svg" width="20" height="20" align="absmiddle" /> **[Pixelscan](https://pixelscan.net)** | Multi-layer fingerprint masking, Canvas/WebGL/Audio/Font anomalies, proxy & automation heuristics | ![PASS](https://img.shields.io/badge/Consistent-No%20Masking%20Detected-10b981) · No proxy · No bot behavior |
| <img src="assets/icons/benchmarks/browserscan.svg" width="20" height="20" align="absmiddle" /> **[BrowserScan](https://www.browserscan.net)** | Deep cross-verification of WebGL Report, Canvas, `Intl` API, `Accept-Language`, Timezone & Bot signals | ![100%](https://img.shields.io/badge/Authenticity-100%25-10b981) · Bot Detection: No |
| <img src="assets/icons/benchmarks/browsercheak.svg" width="20" height="20" align="absmiddle" /> **[BrowserCheak](https://browsercheak.com)** | 100-point fingerprint consistency audit, WebRTC leak check, proxy/VPN & automation detection | ![100/100](https://img.shields.io/badge/Score-100%20%2F%20100-10b981) · No consistency issues · WebRTC leak: No |
| <img src="assets/icons/benchmarks/browserinsight.svg" width="20" height="20" align="absmiddle" /> **[BrowserInsight](https://browserinsight.com)** | Canvas, WebGL & font masking diagnostics, proxy safety & bot check scoring | ![PASS](https://img.shields.io/badge/Fingerprint-No%20Masking%20Detected-10b981) · Bot: Normal · Proxy: Safe |
| <img src="assets/icons/benchmarks/cloudflare.svg" width="20" height="20" align="absmiddle" /> **[Cloudflare Turnstile](https://ippure.com)** | Real-world anti-bot challenge risk assessment (Non-Interactive & Managed modes) | ![PASS](https://img.shields.io/badge/Turnstile-Silent%20PASS-10b981) · Non-Interactive `1216 ms` · Managed `755 ms` (zero-click) |
| <img src="assets/icons/benchmarks/ippure.svg" width="20" height="20" align="absmiddle" /> **[IPPure · FingerprintJS v3+](https://ippure.com)** | Commercial FingerprintJS v3+ visitor ID uniqueness & deterministic seed stability across profiles | ![ISOLATED](https://img.shields.io/badge/FingerprintJS%20v3%2B-Independent%20Hash-6960fc) · Unique & stable per profile |

---

## Platform Verification & Test Pass Rates

| Platform | Automated CI Suite | Release Packaging | Live Fingerprint & Stealth Audit |
| :--- | :---: | :---: | :--- |
| **macOS** (`arm64` / `x64`) | **18 / 18 (100%)** | `.dmg` + `.zip` (`KuroMask.app`) | Native C++ Kernel · 0 `--load-extension` · 0 JS Hooks · Full `Intl`/WebGL/Canvas/Audio alignment |
| **Windows** (`x64`) | **18 / 18 (100%)** | `.zip` (`KuroMask.exe`) | Verified via `windows-latest` MSVC CI & Release pipeline (pure `ring`, zero NASM) |
| **Linux** (`x64`) | **18 / 18 (100%)** | `.tar.gz` (`kuromask`) | Verified via `ubuntu-latest` WebKitGTK CI & Release pipeline |
| **Android** (`arm64-v8a` / `x64`) | **Auto APK CI** | `.apk` (`KuroMask-<ver>-android-universal.apk`) | Rust JNI Control Plane + Isolated WebView + `VpnService` + Mobile Responsive UI |

> **Engine Modes**: With the recommended **C++ Fingerprint Kernel (`fingerprint-chromium`)**, KuroMask maps each profile's unique deterministic `fingerprint_seed`, target OS/version, CPU/RAM, timezone, and locale directly to native C++ CLI switches (`--fingerprint`, `--fingerprint-platform`, `--fingerprint-brand=Chrome`, `--fingerprint-hardware-concurrency`, `--fingerprint-device-memory`, `--disable-non-proxied-udp`) without injecting any extension or JS wrapper — eliminating prototype/stack-trace detection and keeping native TLS/HTTP2 fingerprints intact.

---

## AI Agent Integration

KuroMask exposes a loopback-only **L1 REST API** (`http://127.0.0.1:17980`) in both GUI and `--headless` daemon modes, allowing AI agents (Claude Code, Codex, Cursor, Antigravity, OpenClaw, MCP servers, and Python/Node workflows) to create isolated profiles, rotate C++ fingerprint kernels, verify proxies, and attach directly over on-demand local CDP (`Patchright` / `nodriver` / `Zendriver`):

- **[AGENTS.md](AGENTS.md)** — Compact machine-readable operating guide for autonomous AI agents (discovery, 5-step lifecycle, API cheat sheet, and mandatory anti-association guardrails).
- **[docs/AI_AGENT_GUIDE.md](docs/AI_AGENT_GUIDE.md)** — Full REST API reference, copy-paste `curl` + Python (`Patchright` / `nodriver`) CDP examples, MCP tool-wrapper patterns, and error handling matrix.

```bash
# 1. Start headless control plane (or reuse running KuroMask desktop app)
./kuromask --headless --listen 127.0.0.1:17980

# 2. Create an automation-enabled profile with auto-rotated C++ fingerprint kernel
curl -s -X POST http://127.0.0.1:17980/api/v1/profiles -H 'Content-Type: application/json' \
  -d '{"name":"agent-01","kernel_version":"auto","automation_enabled":true,"automation_engine":"patchright"}'

# 3. Launch (runs exit-IP preflight automatically) and read local cdp_endpoint
curl -s -X POST http://127.0.0.1:17980/api/v1/profiles/<profile_id>/start -H 'Content-Type: application/json' -d '{}'
```

---

## Download

Pre-built desktop packages are available on the **[Releases](https://github.com/tim-today/KuroMask/releases)** page:

| Platform | Architecture | Package |
| :--- | :--- | :--- |
| **macOS** | Apple Silicon (`arm64`) | `KuroMask-<ver>-macos-arm64.dmg` / `.zip` |
| **macOS** | Intel (`x86_64`) | `KuroMask-<ver>-macos-x64.dmg` / `.zip` |
| **Windows** | `x86_64` | `KuroMask-<ver>-windows-x64.zip` |
| **Linux** | `x86_64` | `KuroMask-<ver>-linux-x64.tar.gz` |
| **Android** | `arm64-v8a` / `x86_64` | `KuroMask-<ver>-android-universal.apk` |

> **Requirements**: Uses the **C++ Fingerprint Kernel (`fingerprint-chromium`)** by default (one-click download with live progress bar inside **Settings**).  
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
./scripts/package_macos_app.sh target/release/kuromask v1.3.3 dist 1

# Optional: run headless local API + Web UI on 127.0.0.1:17980
./target/release/kuromask --headless
```

---

## License

[PolyForm Noncommercial License 1.0.0](LICENSE) — Free for personal learning, research, and non-commercial use. **Commercial use (including resale, repackaging, paid SaaS/hosting, or commercial business deployment) is strictly prohibited** without a separate commercial license from the author.

### Native browser modes

By default, new profiles use the **C++ Fingerprint Kernel** for true multi-profile anti-association. You can also choose **Official Google Chrome** on the General tab when creating a profile: it uses an isolated profile data directory and retains proxy / WebRTC settings with **no fingerprint difference** (isolates Cookie, Storage, and IP only, loading no KuroMask extensions). The choice is fixed at creation. A missing browser stops launch.
