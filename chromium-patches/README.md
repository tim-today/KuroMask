# KuroMask Chromium C++ 内核补丁改造清单（Step 4）

本文档集合定义 **`KuroMask` 控制面**与**自编译 Chromium 数据面**之间的完整 C++ 补丁协议与源码拦截点，目标基线为 **Chromium M131+（支持 macOS `arm64`/`x86_64` 与 Windows 10/11 `x64`）**。

## 1. 补丁清单索引

| 序号 | 规格文档 | 覆盖核心能力 |
| :--- | :--- | :--- |
| `01` | [01_fingerprint_config_switch.md](file:///Users/tim/Workspace/AI/KuroMask/chromium-patches/specs/01_fingerprint_config_switch.md) | `--fingerprint-config` 启动参数解析、沙箱安全只读共享内存跨进程分发、确定性 Farbling PRNG 引擎 |
| `02` | [02_timezone_icu_override.md](file:///Users/tim/Workspace/AI/KuroMask/chromium-patches/specs/02_timezone_icu_override.md) | Windows / macOS / Linux 通用 `--timezone` ICU 强制接管（突破 Windows `TZ` 失效限制）、Worker 时区同步、Accept-Language & Geolocation 对齐 |
| `03` | [03_blink_v8_farbling.md](file:///Users/tim/Workspace/AI/KuroMask/chromium-patches/specs/03_blink_v8_farbling.md) | OS/Client Hints HTTP+JS 双栈对齐、Canvas/OffscreenCanvas + Worker/ServiceWorker/iframe 穿透同步、WebGL/WebGPU、AudioContext、Fonts + 宿主机 CJK 防乱码 |
| `04` | [04_net_webrtc_ext_stealth.md](file:///Users/tim/Workspace/AI/KuroMask/chromium-patches/specs/04_net_webrtc_ext_stealth.md) | 原生 BoringSSL 零干扰原则、WebRTC ICE Candidate 出口 IP 替换、抑制 `--load-extension` 开发者横幅、统一阻断 `chrome-extension://` 网页探测 |

---

## 2. 多进程架构与沙箱数据流

```mermaid
flowchart LR
    Rust["KuroMask Rust 控制面\n写入 runtime_fingerprint.json\n(已擦除上游代理账密)"] -->|"--fingerprint-config=<path>\n--timezone=<IANA>"| Browser["Chromium Browser 进程\n(非沙箱)\n解析 JSON -> kuromask::FingerprintConfig"]
    Browser -->|"base::ReadOnlySharedMemoryRegion\n+ Mojo 句柄传递"| Renderer["Renderer 主进程\n(Blink / V8 / Canvas / Audio / Fonts)"]
    Browser -->|"ReadOnlySharedMemory + IPC"| Net["Network Service 进程\n(Sec-CH-UA / Accept-Language / Ext Probe Block)"]
    Browser -->|"TimeZoneMonitor Override"| TZ["Device Service\n(屏蔽宿主机时区变更广播)"]
    Renderer -->|"GlobalScopeCreationParams\n透传 top_level_site (eTLD+1)"| Workers["DedicatedWorker /\nSharedWorker /\nServiceWorker"]
    Renderer -->|"同源/跨源 iframe 继承\ntop_level_site"| Iframe["Subframe / iframe"]
```

> [!IMPORTANT]
> **沙箱铁律**：Renderer、GPU 与 Network Service 运行在 macOS Seatbelt / Windows AppContainer 沙箱内，**不可直接 `open()` 读取用户目录中的 `runtime_fingerprint.json`**。必须由 Browser 进程启动早期完成 JSON 解析并序列化到 `base::ReadOnlySharedMemoryRegion`，再通过子进程启动参数/句柄继承或 Mojo 安全映射到各子进程。

---

## 3. 跨平台编译参考（`args.gn`）

### macOS (`arm64` / `x64`)
```gn
target_os = "mac"
target_cpu = "arm64" # Intel 机型改为 "x64"
is_debug = false
is_official_build = true
symbol_level = 0
enable_nacl = false
proprietary_codecs = true
ffmpeg_branding = "Chrome"
chrome_pgo_phase = 0
enable_kuromask_stealth = true
```

### Windows 10/11 (`x64`)
```gn
target_os = "win"
target_cpu = "x64"
is_debug = false
is_official_build = true
symbol_level = 0
enable_nacl = false
proprietary_codecs = true
ffmpeg_branding = "Chrome"
chrome_pgo_phase = 0
enable_kuromask_stealth = true
```

---

## 4. 补丁落地验收清单（回归检测项）

1. **OS / Client Hints 一致性**：HTTP 请求头 `Sec-CH-UA*` 与 `navigator.userAgentData.getHighEntropyValues(...)`、UA、`navigator.platform` 100% 一致。
2. **Canvas 跨执行上下文一致性**：主线程 `<canvas>`、同源 `iframe`、跨源 `iframe`、`DedicatedWorker`、`ServiceWorker` 对同一图形渲染的 `toDataURL`/`getImageData`/`OffscreenCanvas.convertToBlob` 哈希在同站点多次刷新下完全一致，跨 Profile 完全不同。
3. **Windows 时区强一致性**：Windows 宿主机设为 `UTC+8` 时，配置 `--timezone=America/Los_Angeles` 后，`Intl.DateTimeFormat().resolvedOptions().timeZone`、`new Date().getTimezoneOffset()` 及 Worker 内均稳定返回洛杉矶时区，且不受系统修改时区影响。
4. **中文防乱码**：macOS 宿主机伪装 Windows 11、Windows 宿主机伪装 macOS 14 访问中文站（如知乎/淘宝/微信网页版）无方块乱码，同时字体枚举不暴露非目标 OS 的西文字体。
5. **TLS / WebRTC / DNS**：JA3/JA4 与同版本官方 Chrome 完全一致；WebRTC 不泄漏宿主机公网/局域网 IP；DNS 查询 100% 走本地代理桥远端解析。
6. **扩展隐身**：挂载内置翻译扩展无开发者模式弹窗横幅；第三方网页执行 `fetch("chrome-extension://<id>/manifest.json")` 与探测不存在的随机 ID 返回完全一致的错误类型与耗时分布。
