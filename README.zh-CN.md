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
  <img src="https://img.shields.io/badge/Platform-macOS%20%7C%20Windows%20%7C%20Linux%20%7C%20Android-38bdf8" alt="Platforms" />
  <img src="https://img.shields.io/badge/i18n-EN%20%7C%20%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87%20%7C%20%E6%97%A5%E6%9C%AC%E8%AA%9E-10b981" alt="i18n" />
  <a href="AGENTS.md"><img src="https://img.shields.io/badge/AI%20Agents-AGENTS.md-8b5cf6" alt="AI Agent 调用指引" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-%E7%A6%81%E6%AD%A2%E5%95%86%E7%94%A8-f59e0b" alt="PolyForm Noncommercial 1.0.0" /></a>
</p>

<p align="center">
  <img src="assets/images/gui-preview.png" alt="KuroMask 桌面工作台预览" width="100%" />
</p>

---

## 核心特性

- **多环境强隔离与标签页自动恢复**：每个 Profile 拥有独立的 `--user-data-dir`、确定性指纹 Seed、Cookies 与本地存储；关闭浏览器自动记住打开的标签页，下次启动无缝恢复上次页面。
- **多版本 C++ 指纹内核版本库（`fingerprint-chromium` · 默认首选）**：设置页内置**多版本内核管理库**，支持一键下载并共存多个真实 Chromium 大版本内核（如 `152` / `150` / `148` / `144` / `142` / `139`，并支持登记自定义本地版本），全程附带实时下载进度条（百分比、已下载大小、实时网速、ETA 与镜像源）。新建环境可指定具体内核版本或开启**自动轮换分配**，让不同环境在 **Chromium 主版本、BoringSSL TLS/JA4、HTTP/2 帧、V8/WebAPI 特性、GREASE、Canvas/WebGL/Audio 与真实硬件配对** 上全维度天然差异化，**零 `--load-extension`、零 JS Hook、零 Version Lie**，并内置防降级保护避免损坏已存 Cookie 数据库；同时保留 **官方 Google Chrome** 模式（**无指纹差异，仅隔离 Cookie / 存储 / IP**）。
- **零 MITM 多协议代理桥与实时连通测试**：内置本地透明转发桥，原生支持带账密 **HTTPS (TLS) / HTTP / SOCKS5** 与 **SSH 隧道**，支持远端 DNS 与表单内一键 **测试**，全程不做 TLS 拦截解密，完整保留 Chromium 原生 TLS 与 HTTP/2 指纹。
- **内置纯 Rust SSH 隧道与一键远端代理向导**：内置 `russh` SSH2 隧道（支持密码 / PAM / OpenSSH 与 PEM 私钥，零外部 `ssh` 依赖），并配备 **3 步 SSH 远端代理向导**——自动检测服务器已有代理并一键复用（防重复创建）、自动探测远端空闲端口、一键部署 **HTTPS (`http+tls`) 或 SOCKS5** 代理（GOST v3 + 仅 SOCKS5 支持 Python 兜底 + `systemd` 守护），并支持单端口/全量一键卸载与防火墙规则回收。
- **启动前强制自动预检出口 IP、时区与地理位置**：每次启动环境自动先运行出口 IP 预检，拿到实时结果并对齐时区、经纬度、WebRTC IP 与语言后再拉起浏览器，彻底避免残留旧时区/旧位置引发的指纹不一致。
- **多选批量操作与跨机完整迁移**：支持多选环境一键**批量配置网络代理**、**批量删除**（先自动停止运行中实例再清理）及**批量打包导出跨机迁移 Bundle ZIP**（完整保留指纹配置、代理、Cookies、登录态与已保存标签页，另一台电脑导入即可继续使用）；内置翻译扩展与按需开启的本地自动化（`Patchright` / `nodriver` / `Zendriver`，默认关闭）。
- **紧凑高密度双侧可收起多语言桌面端 & Android 手机版支持**：支持 macOS、Windows、Linux 原生运行，紧凑高密度环境列表一屏展示更多环境，左侧默认极简图标栏、右侧按需展开指纹检视器；新增 **Android APK**（Rust JNI 控制面 + 独立存储隔离容器 + `VpnService` 流量接管）与手机端响应式界面适配；内置 **关于（About）** 窗口与左上角自动更新检测，支持 **English**、**简体中文**、**日本語** 实时切换。

---

## 多版本 C++ 指纹内核版本库（跨大版本真防关联）

无需冒 `Version Lie` 风险伪造版本号，直接在一台电脑共存多个真实 C++ 指纹内核大版本并按环境独立绑定：

| 核心能力 | 实现机制 | 防关联价值 |
| :--- | :--- | :--- |
| **本地 / 网络清单 / 自定义三栏管理** | 内置「**本地已安装**」「**网络版本清单**（实时拉取 GitHub Releases 展示包大小、发布日期、架构兼容性，点击即可带进度条下载到本地）」与「**添加本地内核**（选文件自动识别版本号）」三大视图 | 无需手工查版本号即可一目了然选择下载；不同环境的大版本、TLS/JA4、HTTP/2 与 JS 特性 100% 真实差异化 |
| **环境级版本绑定与自动轮换** | 新建环境可指定具体已安装版本，或选择「自动轮换已安装版本」自动按负载均衡分配到不同大版本内核 | 打破所有环境共享同一浏览器大版本的同质化特征 |
| **真实硬件强配对与防降级保护** | 按每环境 Seed 成套绑定真实 Apple Silicon 芯片/核数/稳定系统版本；已有浏览数据的环境仅允许升级内核，拦截降级操作 | 彻底消除 PixelScan 硬件错配导致的 `Masking detected`，并防止 Chromium Cookie 数据库降级损坏 |

---

## SSH 隧道与一键远端代理向导

无需手工登录服务器配环境，只需一台任意 Linux SSH 主机即可秒变强隔离出口节点：

| 模式 / 能力 | 实现机制 | 适用场景 |
| :--- | :--- | :--- |
| **原生 SSH 隧道（`ssh`）** | 纯 Rust `russh`（`ring`）SSH2 `direct-tcpip` 隧道，支持密码、PAM 与 OpenSSH/PEM 私钥、远端 DNS 解析，零外部命令行依赖 | 零服务器改动，填入 SSH 信息即刻出口隔离 |
| **已有代理检测与一键复用** | 自动扫描服务器上已部署的 KuroMask 代理（自动提取账密复用）及其他常见代理（`squid`、`3proxy`、`tinyproxy`、`danted`、`microsocks`、`gost`、`glider`），并默认拦截重复部署 | 同一台服务器多环境复用，避免重复起多个代理 |
| **3 步一键部署远端代理向导** | 自动探测 **5 个确认未被占用的空闲 TCP 端口**，一键部署带 20 位强随机账密的 **GOST v3**（仅 SOCKS5 可回退至 Python 3）+ `systemd` 常驻 + 防火墙放行 + 出口校验并自动回填表单 | 推荐部署 **TLS 加密 HTTPS (`http+tls`)**，也可选择 SOCKS5 代理，每次仅部署一种协议 |
| **一键卸载与回滚清理** | 支持按单端口卸载或一键全量卸载，自动停服、删除 unit 与远端二进制并回收 `ufw`/`firewalld`/`iptables` 端口规则 | 干净释放服务器端口与配置，不留残留 |

向导默认部署 **HTTPS（GOST `http+tls`）**。已有 HTTPS 时可直接复用。若只有 HTTP，点击「保留原服务，另建 HTTPS 代理」，确认空闲端口后开始部署。GOST 不可用时部署会停止，不会切换为明文 HTTP。验证出口后回填并保存，重启正在运行的环境。

首次 SSH 连接前，请通过服务器控制台核对主机密钥，并将已确认的密钥加入 `~/.ssh/known_hosts`。未知或变化的密钥会阻止认证。HTTPS 代理默认验证证书链与主机名或 IP。对自签名 GOST，向导通过已验证的 SSH 读取证书 SHA-256，回填并保存即可。升级旧配置或证书变化后，重新检测并核对指纹。请勿从未验证的公网连接复制指纹。

网络面板分别展示已保存配置、启动时的代理和数据目录、出口检测结果。运行中的本地代理可按需测试 Google，显示 HTTPS 状态码与耗时。历史数据目录只允许原环境独占。若两份数据发生冲突，请先停止浏览器并分别备份，避免直接合并。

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

## 权威第三方指纹与反风控测评结果

基于 KuroMask 默认 **C++ 指纹内核（`fingerprint-chromium`）**，在 6 大主流权威指纹检测与人机风控平台上完成实机验证：

<p align="center">
  <img src="https://img.shields.io/badge/Pixelscan-Consistent%20%7C%20No%20Masking-10b981?style=for-the-badge" alt="Pixelscan Consistent" />
  <img src="https://img.shields.io/badge/BrowserScan-100%25%20真实度-10b981?style=for-the-badge" alt="BrowserScan 100%" />
  <img src="https://img.shields.io/badge/BrowserCheak-100%20%2F%20100-10b981?style=for-the-badge" alt="BrowserCheak 100/100" />
  <img src="https://img.shields.io/badge/BrowserInsight-No%20Masking-10b981?style=for-the-badge" alt="BrowserInsight Safe" />
  <img src="https://img.shields.io/badge/Cloudflare%20Turnstile-无感通过%20PASS-f97316?style=for-the-badge" alt="Cloudflare Turnstile PASS" />
  <img src="https://img.shields.io/badge/FingerprintJS%20v3%2B-独立稳定指纹-6960fc?style=for-the-badge" alt="FingerprintJS Isolated" />
</p>

| 测评平台 | 核心检测维度 | 实测通过结果 |
| :--- | :--- | :--- |
| <img src="assets/icons/benchmarks/pixelscan.svg" width="20" height="20" align="absmiddle" /> **[Pixelscan](https://pixelscan.net)** | 多层指纹伪装检测、Canvas / WebGL / Audio / 字体一致性、代理与自动化特征分析 | ![PASS](https://img.shields.io/badge/Consistent-No%20Masking%20Detected-10b981) · 无代理特征 · 无自动化痕迹 |
| <img src="assets/icons/benchmarks/browserscan.svg" width="20" height="20" align="absmiddle" /> **[BrowserScan](https://www.browserscan.net)** | 深度交叉校验 WebGL 报告、Canvas、`Intl` 语言接口、请求头、时区与机器人风控 | ![100%](https://img.shields.io/badge/Authenticity-100%25-10b981) · 机器人检测：否 |
| <img src="assets/icons/benchmarks/browsercheak.svg" width="20" height="20" align="absmiddle" /> **[BrowserCheak](https://browsercheak.com)** | 百分制综合指纹一致性评分、WebRTC 泄漏检测、代理/VPN 与自动化信号审计 | ![100/100](https://img.shields.io/badge/Score-100%20%2F%20100-10b981) · 无一致性异常 · WebRTC 无泄漏 |
| <img src="assets/icons/benchmarks/browserinsight.svg" width="20" height="20" align="absmiddle" /> **[BrowserInsight](https://browserinsight.com)** | 浏览器身份、Canvas / WebGL / 字体伪装痕迹排查、代理安全性与 Bot 评估 | ![PASS](https://img.shields.io/badge/Fingerprint-No%20Masking%20Detected-10b981) · Bot：Normal · Proxy：Safe |
| <img src="assets/icons/benchmarks/cloudflare.svg" width="20" height="20" align="absmiddle" /> **[Cloudflare Turnstile](https://ippure.com)** | 真实 Cloudflare 人机校验风控测试（非交互模式 Non-Interactive & 托管模式 Managed） | ![PASS](https://img.shields.io/badge/Turnstile-智能无感通过%20PASS-10b981) · 非交互 `1216 ms` · 托管 `755 ms`（零点击） |
| <img src="assets/icons/benchmarks/ippure.svg" width="20" height="20" align="absmiddle" /> **[IPPure · FingerprintJS v3+](https://ippure.com)** | 商业级 FingerprintJS v3+ 跨环境访客 ID 差异化与确定性 Seed 稳定性验证 | ![ISOLATED](https://img.shields.io/badge/FingerprintJS%20v3%2B-多环境独立哈希-6960fc) · 单环境稳定、跨环境互异 |

---

## 多平台测试通过率与实机仿真验证

| 平台 | 自动化测试通过率 (CI) | 自动打包产物 | 仿真与安全性实测项 |
| :--- | :---: | :---: | :--- |
| **macOS** (`arm64` / `x64`) | **18 / 18 (100%)** | `.dmg` + `.zip` (`KuroMask.app`) | 原生 C++ 指纹内核 · 零 `--load-extension` · 零 JS Hook · `Intl`/WebGL/Canvas/Audio 全维度一致 |
| **Windows** (`x64`) | **18 / 18 (100%)** | `.zip` (`KuroMask.exe`) | `windows-latest` MSVC 全量编译与测试通过（纯 `ring` 密码库，零外部依赖） |
| **Linux** (`x64`) | **18 / 18 (100%)** | `.tar.gz` (`kuromask`) | `ubuntu-latest` WebKitGTK 全量编译与测试通过 |
| **Android** (`arm64-v8a` / `x64`) | **自动 APK 构建** | `.apk` (`KuroMask-<ver>-android-universal.apk`) | Rust JNI 控制面 + 独立 WebView 容器 + `VpnService` + 手机端响应式 UI |

> **内核防关联机制**：在推荐的 **C++ 指纹内核（`fingerprint-chromium`）** 模式下，KuroMask 将每个环境全局唯一的确定性 `fingerprint_seed`、目标系统/版本、CPU 核心、内存、时区与语言直接映射为 C++ 原生启动参数（`--fingerprint`、`--fingerprint-platform`、`--fingerprint-brand=Chrome`、`--fingerprint-hardware-concurrency`、`--fingerprint-device-memory`、`--disable-non-proxied-udp`），全程不加载任何注入扩展、不改写 JS 原型链，彻底杜绝 Google 登录拦截、原型探测与 `Version Lie` 风险。

---

## AI Agent 调用指引

KuroMask 在桌面 GUI 与 `--headless` 无头守护模式下均提供完全一致的本地回环 **L1 REST API**（`http://127.0.0.1:17980`），方便 **Claude Code、Codex、Cursor、Antigravity、OpenClaw、MCP Server** 及各类自定义 AI Agent 自动创建多指纹隔离环境、轮换多版本 C++ 指纹内核、检测代理并通过按需本地 CDP（`Patchright` / `nodriver` / `Zendriver`）接管浏览器：

- **[AGENTS.md](AGENTS.md)** — 面向 AI Agent 自动读取的精炼操作规范（服务探测、5 步标准生命周期、API 速查表与防关联红线约束）。
- **[docs/AI_AGENT_GUIDE.md](docs/AI_AGENT_GUIDE.md)** — 完整 REST API 字段参考、可直接运行的 `curl` 与 Python（`Patchright` / `nodriver`）CDP 挂载示例、MCP 工具封装建议及错误码排错矩阵。

```bash
# 1. 启动无头控制面（若桌面应用已在运行可直接复用 127.0.0.1:17980）
./kuromask --headless --listen 127.0.0.1:17980

# 2. 创建开启本地自动化且自动轮换 C++ 指纹内核的独立环境
curl -s -X POST http://127.0.0.1:17980/api/v1/profiles -H 'Content-Type: application/json' \
  -d '{"name":"agent-01","kernel_version":"auto","automation_enabled":true,"automation_engine":"patchright"}'

# 3. 启动环境（自动先跑出口 IP 预检对齐时区/地理/语言）并获取本地 cdp_endpoint
curl -s -X POST http://127.0.0.1:17980/api/v1/profiles/<profile_id>/start -H 'Content-Type: application/json' -d '{}'
```

---

## 下载安装

前往 **[Releases](https://github.com/tim-today/KuroMask/releases)** 下载对应平台的桌面安装包：

| 平台 | 架构 | 安装包 |
| :--- | :--- | :--- |
| **macOS** | Apple Silicon (`arm64`) | `KuroMask-<ver>-macos-arm64.dmg` / `.zip` |
| **macOS** | Intel (`x86_64`) | `KuroMask-<ver>-macos-x64.dmg` / `.zip` |
| **Windows** | `x86_64` | `KuroMask-<ver>-windows-x64.zip` |
| **Linux** | `x86_64` | `KuroMask-<ver>-linux-x64.tar.gz` |
| **Android** | `arm64-v8a` / `x86_64` | `KuroMask-<ver>-android-universal.apk` |

> **运行依赖**：默认首选 **C++ 指纹内核（`fingerprint-chromium`）**（可在应用「设置」中一键高速下载安装并实时查看进度条）。  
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
./scripts/package_macos_app.sh target/release/kuromask v1.3.3 dist 1

# 可选：无头模式运行本地 API 与 Web 界面（127.0.0.1:17980）
./target/release/kuromask --headless
```

---

## 许可协议

[PolyForm Noncommercial License 1.0.0](LICENSE)（禁止商用协议）—— 本项目仅供个人学习、研究、测试及非商业用途免费使用，**严禁任何形式的商业用途**（包括但不限于商业运营、打包转售、收费 SaaS/云托管或企业盈利性业务使用）。如需商业授权，请联系作者获取书面许可。

### 原生浏览器模式

新建环境默认首选 **C++ 指纹内核** 实现多环境独立指纹防关联；也可在通用页选择 **官方 Google Chrome**（**无指纹差异，仅隔离 Cookie / 存储 / IP**，沿用浏览器默认 UA、语言、时区及显示设置，不加载项目扩展，保留独立数据目录与代理/WebRTC 策略）。模式创建后固定；指定浏览器缺失时启动会报错。
