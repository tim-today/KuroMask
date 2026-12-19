# 01. `--fingerprint-config` 解析、沙箱安全分发与确定性 Farbling 引擎

## 1. 新增命令行开关

### 修改文件
- `content/public/common/content_switches.h`
- `content/public/common/content_switches.cc`

### 改动说明
新增以下开关常量（与 Rust 控制面 `src/runtime/launcher.rs` 严格对应）：

```cpp
// content/public/common/content_switches.cc
const char kFingerprintConfig[] = "fingerprint-config";
const char kKuroMaskTimezone[]  = "timezone";
// 内部只读共享内存传递句柄，仅由 Browser 进程注入子进程
const char kKuroMaskShmHandle[] = "kuromask-fp-shm";
```

---

## 2. Browser 进程解析与跨进程只读共享内存分发

### 新增组件目录
- `components/kuromask/common/fingerprint_config.h`
- `components/kuromask/common/fingerprint_config.cc`
- `components/kuromask/common/farbling_prng.h`
- `components/kuromask/common/farbling_prng.cc`
- `components/kuromask/common/BUILD.gn`

### 启动解析时机
- **拦截点**：`chrome/browser/chrome_browser_main.cc` -> `ChromeBrowserMainParts::PreEarlyInitialization()`
- **逻辑**：
  1. 读取 `base::CommandLine::ForCurrentProcess()->GetSwitchValuePath(switches::kFingerprintConfig)`。
  2. 使用 `base::ReadFileToStringWithMaxSize(path, 4 * 1024 * 1024)` + `base::JSONReader::Read()` 解析 `runtime_fingerprint.json`。
  3. 校验 `schema_version == "1.0.0"` 与 `fingerprint_seed` 非空；构造不可变单例 `kuromask::FingerprintConfigStore::GetInstance()`。
  4. 将原始规范化 JSON 写入 `base::ReadOnlySharedMemoryRegion`（只读内存映射，防止任何渲染进程篡改），并通过 `base::shared_memory::AddToLaunchParameters()` 传给所有子进程。

### 子进程接收与反序列化
- **Browser 派发点**：`chrome/browser/chrome_content_browser_client.cc` -> `AppendExtraCommandLineSwitches(base::CommandLine* command_line, int child_process_id)`
  - 对 `switches::kRendererProcess`、`switches::kUtilityProcess`（含 Network Service）、`switches::kGpuProcess` 附加只读共享内存句柄参数与 `--timezone`。
  - **注意**：严禁将原始文件路径暴露到子进程命令行（防止沙箱读取失败及 `/proc/cmdline` 泄露路径）。
- **子进程初始化点**：
  - `content/renderer/render_thread_impl.cc` -> `RenderThreadImpl::Init()`
  - `content/utility/utility_main.cc` -> `UtilityMain()`
  - `content/gpu/gpu_main.cc` -> `GpuMain()`
  - 从共享内存句柄映射并初始化本进程 `kuromask::FingerprintConfigStore::InitFromSharedMemory()`。

---

## 3. 确定性微扰引擎（Deterministic Farbling PRNG）

为保证**同环境同站点多次访问指纹 100% 稳定、跨账号完全隔离、且主线程与 Worker/iframe 哈希完全一致**，禁止使用 `base::RandUint64()` 或时间戳。

### 核心派生算法（`components/kuromask/common/farbling_prng.cc`）

```cpp
// DomainKey 计算规则：
// - farbling_scope == "seed_only"       => domain_key = ""
// - farbling_scope == "seed_plus_etld1" => domain_key = GetDomainAndRegistry(top_level_origin)
//
// SurfaceTag 示例: "canvas2d", "webgl_readpixels", "audio_pcm", "text_metrics"
uint64_t DeriveSurfaceKey(std::string_view seed_hex,
                          std::string_view domain_key,
                          std::string_view surface_tag) {
  // 使用 BoringSSL HMAC-SHA256(key = seed_hex, msg = domain_key + "|" + surface_tag)
  uint8_t digest[32];
  unsigned int out_len = 0;
  std::string msg = base::StrCat({domain_key, "|", surface_tag});
  HMAC(EVP_sha256(),
       seed_hex.data(), seed_hex.size(),
       reinterpret_cast<const uint8_t*>(msg.data()), msg.size(),
       digest, &out_len);
  uint64_t key = 0;
  memcpy(&key, digest, sizeof(key));
  return key;
}

// 像素/采样点级确定性哈希（无状态，与调用顺序无关，彻底消除并发/重绘顺序抖动）
inline uint64_t SplitMix64(uint64_t x) {
  x += 0x9e3779b97f4a7c15ULL;
  x = (x ^ (x >> 30)) * 0xbf58476d1ce4e5b9ULL;
  x = (x ^ (x >> 27)) * 0x94d049bb133111ebULL;
  return x ^ (x >> 31);
}
```

> [!TIP]
> **无状态像素索引哈希的优势**：对像素 `(x, y)` 或音频采样点 `sample_idx` 直接计算 `SplitMix64(surface_key ^ ((uint64_t(y) << 32) | x))`，即使网站以不同顺序调用 `getImageData`、分块裁剪画布或并发启动多个 Worker，微扰结果依然严格确定且互不干扰。
