<p align="center">
  <img src="assets/icons/app_icon.png" alt="KuroMask" width="88" height="88" />
</p>

<h1 align="center">KuroMask</h1>

<p align="center">
  <strong>纯本地多指纹、多 Profile 防关联浏览器工作台</strong><br />
  强隔离独立环境 · 零 MITM 原生 TLS · 一键快速切换
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md"><strong>简体中文</strong></a> ·
  <a href="README.ja-JP.md">日本語</a>
</p>

<p align="center">
  <a href="https://github.com/tim-today/KuroMask/releases"><img src="https://img.shields.io/github/v/release/tim-today/KuroMask?color=6960fc&label=Release" alt="Release" /></a>
  <img src="https://img.shields.io/badge/Platform-macOS%20%7C%20Windows%20%7C%20Linux-38bdf8" alt="Platforms" />
  <img src="https://img.shields.io/badge/i18n-EN%20%7C%20%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87%20%7C%20%E6%97%A5%E6%9C%AC%E8%AA%9E-10b981" alt="i18n" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-918fa1" alt="MIT License" /></a>
</p>

<p align="center">
  <img src="assets/images/gui-preview.png" alt="KuroMask 桌面工作台预览" width="100%" />
</p>

---

## 核心特性

- **多环境强隔离**：每个 Profile 拥有独立的 `--user-data-dir`、确定性指纹 Seed、Cookies 与本地存储，支持多开并行与快速分组切换。
- **全维度指纹检视与编辑**：直观查看并自定义系统、UA、Client Hints、CPU/内存、分辨率与 DPR、WebGL/WebGPU、Canvas、Audio、字体、语言、时区、地理位置及 WebRTC；支持内置真机预设与 `BrowserForge` / `fpgen` 生成，并自动执行一致性校验。
- **零 MITM 认证代理桥**：内置本地代理转发桥，支持带账密认证的 **HTTP / HTTPS / SOCKS5**（含远端 DNS），全程不做 TLS 拦截解密，完整保留 Chromium 原生 TLS 与 HTTP/2 指纹。
- **出口 IP、时区与语言对齐**：一键预检出口 IP 并自动对齐时区、地理坐标与 WebRTC 公网 IP；跨平台同步浏览器界面与网页默认语言（如 `en-US`、`ja-JP`、`zh-CN`）。
- **100% 本地优先与便携备份**：所有配置、代理与 Cookies 仅保存在本地。支持 ZIP 环境备份导入导出、Cookie-Editor JSON / Netscape `cookies.txt` 互转、内置轻量翻译扩展，以及按需开启的本地自动化接口（`Patchright` / `nodriver` / `Zendriver`，默认关闭）。
- **跨平台多语言桌面应用**：支持 macOS、Windows、Linux 原生运行，界面支持 **English**、**简体中文**、**日本語** 实时切换。

---

## 防关联一致性自检矩阵（`R01`~`R16`）

每次创建、编辑与启动环境前均自动执行 16 项交叉校验，存在 **`BLOCK`** 级别冲突时自动阻断启动，防止指纹矛盾泄露：

| 规则 | 校验维度 | 核心约束 | 级别 |
| :--- | :--- | :--- | :--- |
| `R01` | 系统 / UA / 平台 | `target_os`、`user_agent`、`navigator.platform` 与 `Sec-CH-UA-Platform` 强一致 | `BLOCK` |
| `R02` | Client Hints 版本 | `brands` / `full_version_list` 主版本与 UA 中 `Chrome/<major>` 一致且 `mobile = false` | `BLOCK` |
| `R03` | CPU 架构与 GPU 栈 | 禁止 macOS 出现 Direct3D 或 Windows 出现 Apple Metal；macOS ARM64 匹配 Apple GPU | `BLOCK` |
| `R04` | WebGL ↔ WebGPU | 启用 WebGPU 时厂商与渲染后端与 WebGL 显卡家族保持一致 | `BLOCK` |
| `R05` | 硬件边界 | `device_memory ∈ {0.25,0.5,1,2,4,8}`；macOS 桌面端 `max_touch_points = 0` | `BLOCK` |
| `R06` | 屏幕与窗口几何 | `avail_left + avail_width <= width`、`avail_top + avail_height <= height`、`initial_window <= avail` | `BLOCK` |
| `R07` | 缩放倍率 DPR | macOS 下出现非典型 Windows 缩放比（`1.25`/`1.5`/`1.75`）时告警 | `WARN` |
| `R08` | Seed 唯一与 Worker 同步 | `fingerprint_seed` 全局唯一；Canvas 微扰要求开启 `sync_workers` 与 `sync_iframes` | `BLOCK` |
| `R09` | 字体与宿主机 CJK | 字体包匹配目标系统，同时保留宿主机真实 CJK 回退字体避免中文/日文乱码 | `BLOCK` |
| `R10` | 代理与零 MITM | 强制 `tls_mitm_forbidden = true`；启用代理时强制远端 DNS 与本地透明认证桥 | `BLOCK` |
| `R11` | 出口 IP ↔ 时区 | 预检出口 IP 归属国家与配置的 IANA 时区保持合理一致 | `BLOCK` |
| `R12` | Windows ICU 时区 | Windows 宿主机要求启用 `--timezone` ICU 接管，避免仅靠 `TZ` 环境变量失效 | `BLOCK` |
| `R13` | WebRTC 防泄露 | 代理模式下强制 `disable_non_proxied_udp` / `proxy_only` 并对齐 ICE 公网 IP | `BLOCK` |
| `R14` | 纯净手工模式守卫 | `automation.enabled = false` 时严禁携带 `--remote-debugging-*` 与 `--enable-automation` | `BLOCK` |
| `R15` | 扩展防探测 | 挂载扩展时开启 `chrome-extension://` 网页探测防护 | `BLOCK`/`WARN` |
| `R16` | 指纹常见度评分 | 极罕见组合（`< 0.15`）直接阻断，低于 `0.35` 给出风险提示 | `BLOCK`/`WARN` |

---

## 下载安装

前往 **[Releases](https://github.com/tim-today/KuroMask/releases)** 下载对应平台的桌面安装包：

| 平台 | 架构 | 安装包 |
| :--- | :--- | :--- |
| **macOS** | Apple Silicon (`arm64`) | `KuroMask-<ver>-macos-arm64.dmg` / `.zip` |
| **macOS** | Intel (`x86_64`) | `KuroMask-<ver>-macos-x64.dmg` / `.zip` |
| **Windows** | `x86_64` | `KuroMask-<ver>-windows-x64.zip` |
| **Linux** | `x86_64` | `KuroMask-<ver>-linux-x64.tar.gz` |

> **运行依赖**：需要本地安装 Chromium 或 Google Chrome（可在应用「设置」中自动探测或手动指定路径）。  
> **macOS 提示**：开源未签名包首次打开如提示安全拦截，执行一次 `xattr -cr /Applications/KuroMask.app` 即可。

---

## 从源码构建

需要 **Rust 1.90+**（Linux 需额外安装 `libgtk-3-dev libwebkit2gtk-4.1-dev libsoup-3.0-dev libayatana-appindicator3-dev`）。

```bash
# 运行测试
cargo test

# 编译并启动桌面应用
cargo build --release
./target/release/kuromask

# 可选：本地打包 macOS KuroMask.app 与 DMG
./scripts/package_macos_app.sh target/release/kuromask v1.0.0 dist 1

# 可选：无头模式运行本地 API 与 Web 界面（127.0.0.1:17980）
./target/release/kuromask --headless
```

---

## 开源协议

[MIT](LICENSE)
