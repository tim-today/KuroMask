<p align="center">
  <img src="assets/icons/app_icon.png" alt="KuroMask Logo" width="128" height="128" />
</p>

<h1 align="center">KuroMask</h1>

<p align="center">
  <strong>跨平台多指纹、多 Profile 防关联浏览器工作台</strong><br />
  Rust 原生桌面应用 · 纯本地优先 · 零云端依赖 · 零 MITM 原生 TLS · 一键快速切换
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md"><strong>简体中文</strong></a> ·
  <a href="README.ja-JP.md">日本語</a>
</p>

---

## 界面预览与视觉图标

<p align="center">
  <img src="assets/images/gui-preview.png" alt="KuroMask 桌面工作台预览" width="100%" />
</p>

| 应用图标 (`512×512` / `.ico` / `.icns`) | 系统托盘 / 菜单栏图标 (`44×44`) |
| :---: | :---: |
| <img src="assets/icons/app_icon.png" width="72" alt="应用图标" /> | <img src="assets/icons/tray_icon.png" width="44" alt="托盘图标" /> |

---

## 核心特性

- **原生桌面应用交付（macOS `.app` / Windows `.exe` / Linux）+ 系统托盘**
  - 采用 Linear / Arc 风格黑曜石极简桌面界面（Rust `eframe` / `egui`），配备 **KPI 仪表摘要条**、**左侧快速切换导航**、**运行态实时停靠栏**以及**原生系统托盘/菜单栏图标**（快速唤起窗口、停止全部环境、优雅退出）。
  - macOS 打包为双击直启的 `KuroMask.app` / `.dmg`，Windows 打包为无黑框终端的原生 GUI `KuroMask.exe`。
  - 默认启动为 **English (`en-US`)**，右上角一键实时切换 **简体中文 (`zh-CN`)** 与 **日本語 (`ja-JP`)**，自动加载宿主机系统 CJK 字体。
- **全维度指纹可视化呈现与 6 标签页精细编辑**
  - 环境卡片直接呈现系统版本、CPU/内存/触控点、屏幕分辨率/可用区/初始窗口/DPR、浏览器默认语言/`navigator.languages`、IANA 时区、WebGL 显卡、Canvas/Audio/Fonts 摘要，并支持一键**展开完整指纹明细**。
  - 新建与编辑环境共用 **6 标签页完整编辑器**（基础与代理 / 系统·UA·Client Hints / 硬件与分辨率 / 图形·音频·字体 / 语言·时区·地理·WebRTC / 完整 JSON），支持随时通过 `preset_pool`、`BrowserForge`、`fpgen` 生成并带出全部属性自由微调。
- **真实指纹双引擎 + `R01`~`R16` 一致性自检守卫**
  - 内置真实设备采集预设池，并支持通过子进程或本地回环 HTTP API 对接 **`BrowserForge` / `fpgen`**。
  - 每个环境绑定全局唯一的确定性 `fingerprint_seed`，克隆自动重算 Seed 并隔离独立 `--user-data-dir`。
  - 创建、修改与启动前自动执行 16 条防关联一致性与常见度强校验，明显矛盾组合直接阻断启动。
- **零 MITM 本地透明认证代理桥 & 出口 IP / 时区预检**
  - 内置 Tokio 异步透明转发桥（仅绑定 `127.0.0.1:<port>`），支持带账密认证的 **HTTP / HTTPS / SOCKS5（RFC 1928/1929）** 与远端 DNS（`ATYP=0x03`）。
  - **严禁 TLS MITM**：完整保留 Chromium 原生 BoringSSL TLS（JA3/JA4）与 HTTP/2 帧指纹。
  - 启动前探测出口 IP 归属地，强对齐 IANA 时区（Windows 通过 `--timezone` ICU 补丁接管）、`Accept-Language`、`navigator.languages`、Geolocation 与 WebRTC 出口 IP。
- **内置翻译扩展 & 纯净手工默认策略**
  - 开箱内置轻量 Manifest V3 翻译扩展（按 Profile 差异化配置与防探测）。
  - **L2 页面自动化默认关闭**（严禁挂载 `--remote-debugging-port` 或任何自动化标志）；仅显式开启时按需调用 **`Patchright` / `nodriver` / `Zendriver`**。
- **100% 本地存储、备份与回环 REST API**
  - 支持防 Zip-Slip 的 ZIP 备份导入导出、**Cookie-Editor JSON ↔ Netscape `cookies.txt`** 双向导入导出，并在后台暴露仅监听 `127.0.0.1:17980` 的 L1 REST API。

---

## 下载安装

每次发布新版本标签（`v*`）时，GitHub Actions 会自动编译构建多平台安装包并上传至 **[Releases](https://github.com/tim-today/KuroMask/releases)**：

- **macOS (Apple Silicon `arm64`)**：`KuroMask-<ver>-macos-arm64.dmg` / `.zip`（内置 `KuroMask.app`）
- **macOS (Intel `x64`)**：`KuroMask-<ver>-macos-x64.dmg` / `.zip`（内置 `KuroMask.app`）
- **Windows 10/11 (`x64`)**：`KuroMask-<ver>-windows-x64.zip`（内置原生 GUI `KuroMask.exe`）
- **Linux (`x64`)**：`KuroMask-<ver>-linux-x64.tar.gz`

---

## 从源码构建

```bash
# 运行全量测试
cargo test

# 编译 Release 版本
cargo build --release

# macOS 本地打包为双击可启动的 KuroMask.app 与 DMG
./scripts/package_macos_app.sh target/release/kuromask v1.0.0 dist 1

# 可选：无头模式仅运行本地 L1 API
./target/release/kuromask --headless
```

更多技术细节请参阅 [docs/step1-architecture.md](docs/step1-architecture.md) 与 [chromium-patches/README.md](chromium-patches/README.md)。
