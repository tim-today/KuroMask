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
  <a href="https://github.com/tim-today/KuroMask/actions/workflows/ci.yml"><img src="https://github.com/tim-today/KuroMask/actions/workflows/ci.yml/badge.svg" alt="CI Status" /></a>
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

- **多环境强隔离与标签页自动恢复**：每个 Profile 拥有独立的 `--user-data-dir`、确定性指纹 Seed、Cookies 与本地存储；关闭浏览器自动记住打开的标签页，下次启动无缝恢复上次页面。
- **全维度深度指纹仿真与一键内核安装**：内置 Profile 专属 MV3 指纹引擎，同步改写 HTTP `User-Agent` / `Sec-CH-UA*` / `Accept-Language` 请求头与 `MAIN` world JS（`NavigatorUAData`、硬件、屏幕/DPR、WebGL/WebGPU、确定性 Canvas/Audio/TextMetrics 微扰、字体、时区/DST、地理位置、WebRTC），并支持**同步 `iframe` 与 `Worker` 线程穿透**；设置内置一键下载安装 **Chrome for Testing 134**（国内高速镜像）。
- **零 MITM 多协议代理桥（HTTP / HTTPS / SOCKS5 / SSH）**：内置本地透明转发桥，原生支持带账密 **HTTP / HTTPS / SOCKS5** 与纯 Rust **SSH 隧道代理**（支持密码及 OpenSSH/PEM 私钥，零外部 `ssh` 依赖、远端 DNS），全程不做 TLS 拦截解密，完整保留 Chromium 原生 TLS 与 HTTP/2 指纹。
- **出口 IP、时区与语言对齐**：一键预检出口 IP（含 SSH 隧道出口）并自动对齐时区、地理坐标与 WebRTC 公网 IP；跨平台同步浏览器界面与网页默认语言（如 `en-US`、`ja-JP`、`zh-CN`）。
- **多选批量操作与跨机完整迁移**：支持多选环境一键**批量配置网络代理**及**批量打包导出跨机迁移 Bundle ZIP**（完整保留指纹配置、代理、Cookies、登录态与已保存标签页，另一台电脑导入即可继续使用）；内置翻译扩展与按需开启的本地自动化（`Patchright` / `nodriver` / `Zendriver`，默认关闭）。
- **极简双侧可收起多语言桌面应用**：支持 macOS、Windows、Linux 原生运行，左侧默认极简图标栏、右侧按需展开指纹检视器，界面支持 **English**、**简体中文**、**日本語** 实时切换。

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

## 多平台测试通过率与实机仿真验证

| 平台 | 自动化测试通过率 (CI) | 自动打包产物 | 仿真与安全性实测项 |
| :--- | :---: | :---: | :--- |
| **macOS** (`arm64` / `x64`) | **8 / 8 (100%)** | `.dmg` + `.zip` (`KuroMask.app`) | HTTP `Sec-CH-UA*`（12 项请求头）· `NavigatorUAData` · WebGL/Canvas/Audio · 同步 `iframe` · `Worker` 穿透 · 零全局属性泄露 |
| **Windows** (`x64`) | **8 / 8 (100%)** | `.zip` (`KuroMask.exe`) | `windows-latest` MSVC 全量编译与测试通过（纯 `ring` 密码库，零外部依赖） |
| **Linux** (`x64`) | **8 / 8 (100%)** | `.tar.gz` (`kuromask`) | `ubuntu-latest` WebKitGTK 全量编译与测试通过 |

> 每个新建或克隆环境均自动从 **18 个真实 Chrome Stable 构建版本（131~134）** 中随机分配差异化版本号、Chromium 官方 GREASE Brand 排列顺序、真实系统小版本与全局唯一 `fingerprint_seed`，避免多环境版本雷同关联。

---

## 下载安装

前往 **[Releases](https://github.com/tim-today/KuroMask/releases)** 下载对应平台的桌面安装包：

| 平台 | 架构 | 安装包 |
| :--- | :--- | :--- |
| **macOS** | Apple Silicon (`arm64`) | `KuroMask-<ver>-macos-arm64.dmg` / `.zip` |
| **macOS** | Intel (`x86_64`) | `KuroMask-<ver>-macos-x64.dmg` / `.zip` |
| **Windows** | `x86_64` | `KuroMask-<ver>-windows-x64.zip` |
| **Linux** | `x86_64` | `KuroMask-<ver>-linux-x64.tar.gz` |

> **运行依赖**：推荐使用 Chromium / Chrome for Testing 内核（可在应用「设置」中一键高速下载安装，解锁完整深度指纹仿真）。  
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
./scripts/package_macos_app.sh target/release/kuromask v1.1.1 dist 1

# 可选：无头模式运行本地 API 与 Web 界面（127.0.0.1:17980）
./target/release/kuromask --headless
```

---

## 开源协议

[MIT](LICENSE)
