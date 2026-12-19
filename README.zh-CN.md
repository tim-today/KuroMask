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
  - 基于 Rust 原生桌面 WebView（`tao` + `wry`）与 **100% 离线内嵌 Stitch 三栏 Master-Detail 暗黑工作台**（零外部 CDN，国内离线秒开），内置 **4 格 KPI 仪表条**、**左侧快速切换与运行态会话栏**、可扫描环境卡片列表、右侧 **`392px` 环境指纹检视器**（`指纹向量` / `网络路由` / `诊断工具`）以及**原生系统托盘/菜单栏图标**。
  - macOS 打包为双击直启的 `KuroMask.app` / `.dmg`（单二进制约 7.7MB），Windows 打包为无黑框终端的原生 GUI `KuroMask.exe`。
  - 默认启动为 **English (`en-US`)**，右上角一键实时切换 **简体中文 (`zh-CN`)** 与 **日本語 (`ja-JP`)**。
- **全维度指纹检视器、6 标签页精细编辑与多语言真实生效**
  - 点击任意环境卡片即可在右侧检视器实时查看完整指纹向量（运行时、屏幕/可用区/初始窗口/DPR、GPU 渲染器、Client Hints、确定性 Seed、User-Agent、WebGPU/Canvas/Audio、字体与宿主机 CJK、Accept-Language/Geo/WebRTC 与出口代理路由）。
  - 新建与编辑环境共用 **6 标签页完整编辑器**（基础与代理 / 系统与 UA / 硬件与屏幕 / 图形·音频·字体 / 语言·地理·WebRTC / 原始 JSON），支持随时通过 `preset_pool`、`BrowserForge`、`fpgen` 生成并带出全部属性自由微调。
  - **浏览器默认语言精准生效**：启动前同步写入 Chromium `Preferences` 语言配置并在 macOS 注入 `-AppleLanguages`，确保设置 `ja-JP` / `en-US` / `zh-CN` 后浏览器界面与网页语言严格对齐。
  - **开箱内置指引**：设置面板支持原生文件浏览、自动探测 Chromium 并附官方文档与下载链接；L2 自动化面板内置 `Patchright` / `nodriver` / `Zendriver` / `CDP` 参考文档与本地 API 调用示例。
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
./scripts/package_macos_app.sh target/release/kuromask v1.1.0 dist 1

# 可选：无头模式运行本地 L1 API 与内嵌 Studio Web UI
./target/release/kuromask --headless
```

更多技术细节请参阅 [docs/step1-architecture.md](docs/step1-architecture.md) 与 [chromium-patches/README.md](chromium-patches/README.md)。
