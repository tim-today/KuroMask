# KuroMask v1.0 架构设计文档（Step 1）

## 1. 整体架构图

```mermaid
flowchart TB
    subgraph LocalUI["Rust 原生桌面 GUI（eframe / egui，多语言实时切换）"]
        UI["Native Desktop GUI (zh-CN / en-US / ja-JP)\n快速切换停靠栏 / 分组导航 / 弹窗表单"]
        Client["本地脚本 / L1 REST 调用方"]
    end

    subgraph ControlPlane["KuroMask Rust 控制面（单二进制，后台 L1 API 仅监听 127.0.0.1）"]
        API["Axum L1 REST API (127.0.0.1:17980)"]
        ProfileMgr["Profile 生命周期管理器\nCRUD / 分组 / 克隆重建Seed / ZIP备份 / Cookies导入导出"]
        Validator["防关联一致性与常见度校验引擎\n(Consistency & Commonness Validator)"]

        subgraph FPProvider["Fingerprint Provider（指纹适配层）"]
            PresetPool["Preset Pool\n真实设备 JSON 语料库"]
            ProbGen["概率分布生成器适配\n(BrowserForge / fpgen 子进程/本地API)"]
            SeedMgr["Deterministic Seed 分配器"]
        end

        subgraph NetLayer["网络与代理桥接层（禁止 MITM）"]
            Preflight["出口 IP / Geo / 时区预检器"]
            ProxyBridge["本地透明认证转发桥\n(127.0.0.1:<ephemeral_port>)\nHTTP/HTTPS/SOCKS5 账密鉴权"]
        end

        ExtMgr["内置翻译扩展管理器\n默认挂载 / 按Profile差异化配置"]
        ProcMgr["进程与会话管理器\nPID追踪 / 进程组清理 / 锁文件清理"]

        subgraph PlatformLayer["PlatformAdapter 跨平台抽象层 (Rust cfg target_os)"]
            MacAdapter["darwin (x86_64 / arm64)\n~/Library/Application Support/KuroMask\n.app探测 / ProcessGroup / TZ+CJK字体"]
            WinAdapter["windows (x86_64)\n%AppData%\\KuroMask\nchrome.exe探测 / JobObject / ICU时区+CJK字体"]
            LinuxAdapter["linux (可扩展)\n~/.local/share/KuroMask"]
        end
    end

    subgraph L2Auto["L2 页面自动化层（默认关闭 automation.enabled=false）"]
        AutoRouter["按需引擎调度器\n仅在显式开启时分配 127.0.0.1 CDP 端口"]
        Patchright["Patchright 封装"]
        Nodriver["nodriver 封装"]
        Zendriver["Zendriver 封装"]
    end

    subgraph DataPlane["Chromium 数据面（每个 Profile 独立 --user-data-dir）"]
        Flags["启动参数协议\n--user-data-dir / --proxy-server=127.0.0.1:port\n--fingerprint-config=<json> / --timezone=<IANA>\n(默认绝不挂载 --remote-debugging-port)"]
        NativeTLS["原生 BoringSSL TLS (JA3/JA4) & H2 帧"]
        PatchCore["Chromium C++ 补丁层\nOS/ClientHints | Canvas/Worker同步\nWebGL/WebGPU | Audio | Fonts+宿主机CJK回退\nICU时区接管 | WebRTC ICE替换 | 扩展防探测"]
        BuiltinExt["内置翻译扩展 (默认挂载)"]
    end

    subgraph LocalStorage["纯本地存储（无云端依赖）"]
        MetaDB["SQLite / JSON 元数据 & profile_config.json"]
        UserData["profiles/<id>/user_data/\nCookies / LocalStorage / IndexedDB / Passwords"]
        ExtBundles["extensions/builtin-translate/"]
    end

    UI --> API
    Client --> API
    API --> ProfileMgr
    ProfileMgr --> FPProvider
    FPProvider --> PresetPool
    FPProvider --> ProbGen
    FPProvider --> SeedMgr
    ProfileMgr --> Validator
    ProfileMgr --> MetaDB

    API --> ProcMgr
    ProcMgr --> Validator
    ProcMgr --> Preflight
    Preflight --> ProxyBridge
    ProcMgr --> ExtMgr
    ProcMgr --> PlatformLayer
    ExtMgr --> ExtBundles

    ProcMgr -->|"automation.enabled=false\n纯净手工模式直接拉起"| Flags
    ProcMgr -->|"automation.enabled=true\n按需调度"| AutoRouter
    AutoRouter --> Patchright
    AutoRouter --> Nodriver
    AutoRouter --> Zendriver
    Patchright -.->|"127.0.0.1 CDP"| Flags
    Nodriver -.->|"127.0.0.1 CDP"| Flags
    Zendriver -.->|"127.0.0.1 CDP"| Flags

    Flags --> PatchCore
    Flags --> NativeTLS
    Flags --> BuiltinExt
    Flags --> UserData
    NativeTLS -->|"透明TCP/CONNECT/SOCKS5\n无TLS解密"| ProxyBridge
    ProxyBridge -->|"带账密认证上游代理\n远端DNS解析"| Internet(("上游代理 / 目标站点"))
```

### 核心边界说明
- **零 MITM 原则**：`ProxyBridge` 只做传输层透明转发与代理握手鉴权，绝不解包 TLS，完整保留 Chromium 原生 BoringSSL 的 TLS（JA3/JA4）与 HTTP/2 指纹。
- **纯净手工优先**：`automation.enabled == false` 时，Rust 控制面直接通过 `PlatformAdapter` 拉起 Chromium，严禁附带 `--remote-debugging-port`、`--enable-automation` 或任何 CDP 调试标记。
- **跨平台时区兜底**：macOS/Linux 同时传递 `TZ=<IANA>` 与 `--timezone=<IANA>`；Windows 下依赖 `--timezone=<IANA>` 由 Chromium ICU 补丁层强制接管。
- **跨平台中文不乱码**：`PlatformAdapter` 在启动前校验宿主机真实 OS 并强制保留宿主机实存 CJK 字体（macOS: `PingFang SC`, `Hiragino Sans GB`；Windows: `Microsoft YaHei`, `SimSun`）。

---

## 2. 完整项目目录结构

```text
KuroMask/
├── Cargo.toml                              # Rust 单二进制桌面 GUI 与异步运行时配置
├── README.md                               # 项目介绍与快速启动说明
├── src/
│   ├── main.rs                             # 入口：启动后台 127.0.0.1 L1 REST API 与原生桌面 GUI（支持 --headless）
│   ├── lib.rs                              # 库根导出
│   ├── i18n/mod.rs                         # 多语言字典（zh-CN / en-US / ja-JP 实时切换）
│   ├── config/                             # profile_config.json Serde 模型 & app_config.json（含回环强校验）
│   ├── platform/                           # PlatformAdapter（darwin / windows JobObject / linux + 锁清理）
│   ├── storage/                            # 本地 Profile CRUD、克隆重算 Seed、ZIP 备份导入导出、Cookies 互转
│   ├── fingerprint/                        # Preset Pool、BrowserForge/fpgen 外部适配、R01~R16 一致性校验器
│   ├── proxy/                              # Tokio 零 MITM 透明认证代理桥（SOCKS5/HTTP/HTTPS）与出口 IP 预检
│   ├── extension/                          # 内置轻量翻译扩展嵌入解包与按 Profile 差异化挂载
│   ├── runtime/                            # Chromium 启动参数拼装（R14 纯净断言）与进程组/代理桥生命周期
│   ├── automation/                         # L2 按需自动化调度器（Patchright / nodriver / Zendriver）
│   ├── api/                                # Axum L1 本地回环 REST API（仅 127.0.0.1）
│   └── gui/                                # eframe/egui 原生桌面 GUI（快速切换侧边栏、多语言切换、全功能弹窗）
├── tests/core_tests.rs                     # 单元与集成测试（i18n/校验/存储/代理桥/L1 API）
├── providers/python/                       # BrowserForge / fpgen Worker 及三大自动化引擎封装脚本
├── chromium-patches/                       # Chromium C++ 内核补丁改造清单（01~04）
├── schemas/
│   ├── profile_config.schema.json          # profile_config.json JSON Schema (Draft 2020-12)
│   └── profile_config.example.json         # 完整示例配置
├── docs/step1-architecture.md              # 架构设计文档与一致性校验矩阵
└── 修改记录.md
```

---

## 3. `profile_config.json` Schema 与示例

- Schema 文件：[profile_config.schema.json](file:///Users/tim/Workspace/AI/KuroMask/schemas/profile_config.schema.json)
- 示例文件：[profile_config.example.json](file:///Users/tim/Workspace/AI/KuroMask/schemas/profile_config.example.json)

---

## 4. 防关联一致性校验规则矩阵

启动前与创建/更新 Profile 时，`Validator` 按以下矩阵执行强校验。任何命中 **`BLOCK`** 级别的规则均默认直接拦截启动，防止高风险特征暴露导致账号关联或风控封禁。

| 规则 ID | 校验维度 | 校验逻辑 / 不变量约束 | 级别 | 典型拦截案例 | 处理/修复建议 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `R01` | OS 与 UA / Platform 对齐 | `target_os=macos` 必须配 `Macintosh` UA、`MacIntel` platform、`Sec-CH-UA-Platform="macOS"`；`windows` 配 `Windows NT`、`Win32`、`"Windows"`；`linux` 配 `Linux`、`Linux x86_64/aarch64`、`"Linux"` | `BLOCK` | `target_os=macos` 但 `navigator_platform=Win32` | 从同 OS 预设重新生成 OS/UA 组 |
| `R02` | Client Hints 与 UA 版本对齐 | `brands` 与 `full_version_list` 中的 Chromium 主版本号必须等于 `user_agent` 中的 `Chrome/<major>` 及 `browser_version` 主版本；`mobile` 必须为 `false`（桌面环境） | `BLOCK` | UA 为 Chrome/131，但 `Sec-CH-UA` 为 124 | 同步 `browser_version` 到 UA 与 Client Hints |
| `R03` | CPU 架构与 OS/GPU 对齐 | `arch=arm` + `target_os=macos` 仅允许 Apple Metal/Apple Silicon GPU；`target_os=windows` 禁止出现 `Apple M*` / `Metal` 渲染器；`target_os=macos` 严禁出现 `Direct3D11` / `Direct3D9` / `D3D12` / `Windows` 驱动特征 | `BLOCK` | macOS 环境配置 `ANGLE (NVIDIA, Direct3D11...)` | 按目标 OS 匹配对应的 WebGL/WebGPU 驱动栈 |
| `R04` | WebGL 与 WebGPU 生态对齐 | 若启用 WebGPU，其 `vendor` / `architecture` / `limits_profile` 必须与 `webgl.unmasked_vendor` / `unmasked_renderer` 属于同一 GPU 厂商与图形后端（Apple Metal / D3D12 / Vulkan） | `BLOCK` | WebGL 为 Intel UHD，WebGPU 为 `apple/metal-3` | 统一 WebGL 与 WebGPU 的 GPU 档案 |
| `R05` | 硬件参数规范性与合理性 | `device_memory` 必须属于 W3C 规范集合 `{0.25, 0.5, 1, 2, 4, 8}`；`hardware_concurrency` 在 `{2..32}` 合理桌面核心数内；`macos` 下 `max_touch_points` 必须为 `0` | `BLOCK` | `device_memory=16`（违反规范）或 macOS `max_touch_points=5` | 修正为规范上限 8 及桌面真实触控点 0 |
| `R06` | 屏幕与窗口几何约束 | `avail_width <= width`、`avail_height <= height`、`avail_left + avail_width <= width`、`avail_top + avail_height <= height`；且 `initial_window_width <= avail_width`、`initial_window_height <= avail_height` | `BLOCK` | 窗口 1920x1080 大于 `avail_height=1040` | 自动将初始窗口收缩至 `avail` 区域以内 |
| `R07` | 屏幕 DPR 与 OS 常见度 | `target_os=macos` 常见 `device_scale_factor` 为 `2`（Retina）或 `1`（外接屏），出现 `1.25/1.75` 属于 Windows 典型缩放，标警告 | `WARN` | macOS 环境 `device_scale_factor=1.25` | macOS 建议设为 `2` 或 `1` |
| `R08` | 确定性 Seed 唯一性与 Worker 同步 | `fingerprint_seed` 必须为 16~64 位 Hex 且在本地所有 Profile 中唯一；当 `canvas.mode=farbling` 时，`sync_workers` 与 `sync_iframes` 必须为 `true` | `BLOCK` | 克隆 Profile 复用原 `seed`；或主线程微扰但 Worker 未同步 | 克隆强制重算 `seed`；强制开启 Worker/iframe 同步 |
| `R09` | 字体集与宿主机 CJK 防乱码 | `target_os_font_pack` 必须匹配 `target_os`；同时 `host_cjk_fallback_policy.enabled` 必须为 `true`，且 `preserved_cjk_fonts` 必须与**当前宿主机实际 OS**一致（macOS 含 `PingFang SC`/`Hiragino Sans GB`，Windows 含 `Microsoft YaHei`/`SimSun`） | `BLOCK` | Windows 宿主机伪装 macOS 时未保留 `Microsoft YaHei`/`SimSun` | 启动前由 `PlatformAdapter` 自动注入宿主机 CJK 回退列表 |
| `R10` | 代理连通性与零 MITM 约束 | `proxy.tls_mitm_forbidden` 恒为 `true`；若 `proxy.enabled=true`，必须配置合法 `host:port`，开启 `remote_dns=true`，带账密时强制开启 `local_bridge_enabled=true`；启动前连通性探测失败直接阻断 | `BLOCK` | 代理宕机或 SOCKS5 带账密未走本地透明桥 | 检查上游代理可用性并由 Rust 本地桥接鉴权 |
| `R11` | 出口 IP 与时区/语言/地理强绑定 | 当 `ip_preflight.enabled=true` 时，代理出口 IP 归属国家/地区对应的 IANA 时区必须与 `locale_and_timezone.timezone` 一致，Geolocation 坐标距出口 IP 归属地偏差不得超过合理阈值（如 >500km），`Accept-Language` 主语言需与目标地区一致 | `BLOCK` | 美国洛杉矶出口 IP 却配置 `Asia/Shanghai` 与 `zh-CN` | 开启 `auto_align_with_exit_ip=true` 自动对齐或在预检阶段修正 |
| `R12` | 跨平台时区强制接管 | 在 Windows 宿主机运行且配置了目标时区时，`timezone_enforcement` 必须包含 ICU 补丁标志（`env_and_icu_flag` 或 `icu_flag_only`），禁止仅依赖 `TZ` 环境变量 | `BLOCK` | Windows 宿主机仅设置 `TZ` 导致 `Intl/Date` 仍泄漏东八区 | 强制传递 `--timezone=<IANA>` 给 Chromium ICU 补丁 |
| `R13` | WebRTC 与 DNS 防泄漏 | 当 `proxy.enabled=true` 时，`webrtc.policy` 不得放行非代理 UDP（须为 `disable_non_proxied_udp` 或 `proxy_only`）；若 `replace_ice_candidate_ip=true`，`spoofed_public_ip` 必须与最新出口 IP 一致 | `BLOCK` | 代理开启但 WebRTC 暴露真实宿主机公网/内网 IP | 锁定 `disable_non_proxied_udp` 并同步出口 IP 到 ICE 替换字段 |
| `R14` | 自动化纯净度隔离 | 当 `automation.enabled=false` 时，最终启动命令严禁包含 `--remote-debugging-port`、`--enable-automation`、`--remote-debugging-pipe`；当 `enabled=true` 时，仅允许绑定 `127.0.0.1` 且引擎在 `patchright/nodriver/zendriver` 内 | `BLOCK` | 纯手工模式误带 `--remote-debugging-port` | 启动器二次断言过滤所有调试/自动化 Flag |
| `R15` | 扩展挂载与防探测 | 当任意扩展（含内置翻译扩展）启用时，必须开启 `suppress_dev_mode_banner=true` 与 `block_web_extension_resource_probe=true`；跨账号检测若所有 Profile 附加扩展完全一致则给出风险提示 | `WARN` / `BLOCK` | 未屏蔽 `chrome-extension://<id>/` 导致目标站指纹识别扩展 | 开启防探测字段并按 Profile 差异化扩展配置 |
| `R16` | 真实语料常见度阈值 | 校验 `fingerprint_source.commonness_score`：`< 0.15` 直接阻断（极端罕见拼凑组合），`0.15 ~ 0.35` 发出警告 | `BLOCK` (<0.15) / `WARN` (<0.35) | 低配 2 核 CPU + 4K 30bit 屏 + 顶级 GPU 拼凑 | 改用 Preset Pool 真机预设或 BrowserForge 联合分布重新生成 |
