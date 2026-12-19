# 03. Blink / V8 指纹拦截点、Worker 穿透同步与跨平台 CJK 字体防乱码

## 1. OS 栈与 Client Hints 全链路对齐

### 1.1 User-Agent 与 `Sec-CH-UA*`（HTTP 头 + JS `navigator.userAgentData` 同源）
- **核心拦截文件**：
  - `components/embedder_support/user_agent_utils.cc`
    - `GetUserAgent()` -> 返回 `os_and_ua.user_agent`。
    - `GetUserAgentMetadata()` -> 完整填充 `blink::UserAgentMetadata`：
      - `brand_version_list` <- `client_hints.brands`
      - `brand_full_version_list` <- `client_hints.full_version_list`
      - `full_version` <- `os_and_ua.browser_version`
      - `platform` <- `client_hints.platform`
      - `platform_version` <- `client_hints.platform_version`
      - `architecture` <- `client_hints.architecture`
      - `model` <- `client_hints.model`
      - `mobile` <- `false`
      - `bitness` <- `client_hints.bitness`
      - `wow64` <- `client_hints.wow64`
      - `form_factors` <- `client_hints.form_factors`
  - **架构收益**：Chromium 的 HTTP Client Hints 注入（`content/browser/client_hints/client_hints.cc`）与 Blink JS `NavigatorUAData`（`third_party/blink/renderer/core/frame/navigator_ua_data.cc`）均统一消费 `UserAgentMetadata`，一处拦截即可保证 HTTP 与 JS 高熵值 100% 一致，且自动穿透到 Worker 的 `WorkerNavigator.userAgentData`。

### 1.2 Navigator & Screen 硬件几何栈
- `third_party/blink/renderer/core/frame/navigator_id.cc` -> `NavigatorID::platform()` 返回 `os_and_ua.navigator_platform`（`MacIntel` / `Win32`）。
- `third_party/blink/renderer/core/frame/navigator_concurrent_hardware.cc` -> `hardwareConcurrency()` 返回 `hardware.hardware_concurrency`。
- `third_party/blink/renderer/core/frame/navigator_device_memory.cc` -> `deviceMemory()` 返回 `hardware.device_memory`（受 W3C 规范上限 8 约束）。
- `third_party/blink/renderer/core/frame/navigator.cc` -> `maxTouchPoints()` 返回 `hardware.max_touch_points`（macOS 为 `0`）。
- `third_party/blink/renderer/core/frame/screen.cc` -> 覆写 `width`、`height`、`availWidth`、`availHeight`、`availLeft`、`availTop`、`colorDepth`、`pixelDepth`；同时在 `third_party/blink/renderer/core/frame/local_dom_window.cc` 保持 `devicePixelRatio` 与 `screen.device_scale_factor` 对齐，且保证 `outerWidth <= availWidth`、`outerHeight <= availHeight`。

---

## 2. Canvas / OffscreenCanvas 与 Worker / ServiceWorker / iframe 穿透同步

### 2.1 统一 `top_level_site`（eTLD+1）穿透机制
为了杜绝风控脚本在 `DedicatedWorker`、`SharedWorker`、`ServiceWorker` 或跨源 `iframe` 中绘制离屏 Canvas 并与主线程哈希比对发现不一致：

1. **主文档 & iframe**：
   - 在 `third_party/blink/renderer/core/execution_context/execution_context.h` 新增虚方法 `String GetKuroMaskFarblingDomain() const`。
   - `LocalDOMWindow::GetKuroMaskFarblingDomain()` 取 `GetFrame()->Top()->GetSecurityContext()->GetSecurityOrigin()`（或 `StorageKey().top_level_site()`）计算 eTLD+1，确保同页面内所有同源/跨源 `iframe` 与顶层文档拿到同一个 `domain_key`。
2. **DedicatedWorker / SharedWorker / ServiceWorker**：
   - 修改 `third_party/blink/renderer/core/workers/global_scope_creation_params.h`，在创建 Worker 时由宿主 `ExecutionContext` 传入 `top_level_farbling_domain`（从 `StorageKey.top_level_site()` 提取 eTLD+1）。
   - `WorkerOrWorkletGlobalScope::GetKuroMaskFarblingDomain()` 直接返回该字段。
   - **结果**：同一顶层站点下的主线程、`iframe`、`DedicatedWorker`、`SharedWorker`、`ServiceWorker` 派生出的 `surface_key` 比特级完全一致。

### 2.2 像素 LSB 微扰拦截点
- **统一读回拦截（推荐，覆盖 `toDataURL` / `toBlob` / `getImageData` / `OffscreenCanvas.convertToBlob`）**：
  - `third_party/blink/renderer/modules/canvas/canvas2d/base_rendering_context_2d.cc` -> `getImageDataInternal()`
  - `third_party/blink/renderer/core/html/canvas/html_canvas_element.cc` -> `ToDataURLInternal()`、`toBlob()`
  - `third_party/blink/renderer/core/offscreencanvas/offscreen_canvas.cc` -> `convertToBlob()`
- **微扰规则**：
  - 仅对**非全透明像素（`alpha > 0`）**且**非纯背景单色块**按确定性像素掩码挑选约 1%~3% 坐标（由 `SplitMix64(surface_key ^ coord)` 决定），对 `R/G/B` 通道施加 `±lsb_noise_amplitude`（默认 `±1`）饱和加减（`clamp(0, 255)`）。
  - 肉眼完全不可察觉，不破坏验证码/图表可读性，且对相同输入图像永远产出完全相同的哈希。

---

## 3. WebGL / WebGPU 伪造与生态一致

### 3.1 WebGL
- **修改文件**：`third_party/blink/renderer/modules/webgl/webgl_rendering_context_base.cc`
- **拦截方法**：
  - `getParameter(ScriptState*, GLenum pname)`：
    - `UNMASKED_VENDOR_WEBGL (0x9245)` -> `graphics.webgl.unmasked_vendor`
    - `UNMASKED_RENDERER_WEBGL (0x9246)` -> `graphics.webgl.unmasked_renderer`
    - `VERSION (0x1F02)` -> `graphics.webgl.version`
    - `SHADING_LANGUAGE_VERSION (0x8B8C)` -> `graphics.webgl.shading_language_version`
    - `MAX_TEXTURE_SIZE (0x0D33)` 及 `parameter_overrides` 映射表
  - `getSupportedExtensions()` & `getExtension(const String& name)`：仅放行 `graphics.webgl.extensions` 白名单内的扩展，避免暴露宿主机特有驱动扩展。
  - `readPixels(...)`：当 `read_pixels_farbling == true` 时，使用 `surface_tag = "webgl_readpixels"` 执行与 Canvas2D 相同的确定性 LSB 微扰（并支持 `OffscreenCanvas` WebGL Worker 同步）。

### 3.2 WebGPU
- **修改文件**：
  - `third_party/blink/renderer/modules/webgpu/gpu_adapter_info.cc` -> 覆写 `vendor()`、`architecture()`、`device()`、`description()`。
  - `third_party/blink/renderer/modules/webgpu/gpu.cc` -> 当 `graphics.webgpu.enabled == false` 时 `requestAdapter()` 返回 `nullptr`；启用时按 `limits_profile`（`apple_metal` / `d3d12_desktop` / `vulkan_linux`）裁剪异常硬件上限。

---

## 4. AudioContext 确定性浮点微扰

- **修改文件**：
  - `third_party/blink/renderer/modules/webaudio/audio_buffer.cc` -> `copyFromChannel()`、`getChannelData()`
  - `third_party/blink/renderer/modules/webaudio/offline_audio_context.cc` -> 离线渲染完成回调 `FireCompletionEvent()` 前对输出 `AudioBuffer` 施加确定性微扰（覆盖主流 `OfflineAudioContext` 音频指纹采集链路）。
  - `third_party/blink/renderer/modules/webaudio/analyser_handler.cc` -> `GetFloatFrequencyData()`、`GetFloatTimeDomainData()`
- **微扰公式**：
  - `delta = ((double)(SplitMix64(audio_key ^ ((ch << 32) | idx)) & 0xFFFF) / 32767.5 - 1.0) * noise_epsilon`（典型 `noise_epsilon = 1e-6`），对同一 `AudioBuffer` 标记 `kuromask_farbled_ = true` 防止重复叠加微扰。

---

## 5. Fonts 白名单、TextMetrics 微扰与跨平台 CJK 防乱码

### 5.1 字体可见性控制 + 宿主机实存 CJK 回退保护
- **修改文件**：
  - `third_party/blink/renderer/platform/fonts/font_cache.cc` -> `GetFontPlatformData()`
  - `third_party/blink/renderer/platform/fonts/mac/font_cache_mac.mm` -> `CreateFontPlatformData()` / `FallbackFontForCharacter()`
  - `third_party/blink/renderer/platform/fonts/win/font_cache_skia_win.cc` -> `CreateFontPlatformData()` / `FallbackFontForCharacter()`
  - `third_party/blink/renderer/modules/font_access/font_manager.cc` -> `queryLocalFonts()`（Local Font Access API 同步受白名单约束）
- **核心防乱码策略**：
  1. 维护两张集合：
     - `AllowedSet` = `fonts.allowed_fonts`（目标 OS 的拉丁/系统字体白名单）
     - `HostCJKSet` = `fonts.host_cjk_fallback_policy.preserved_cjk_fonts`（macOS 宿主机为 `PingFang SC`, `Hiragino Sans GB`；Windows 宿主机为 `Microsoft YaHei`, `SimSun`）
  2. **显式按名称枚举/请求字体**（如网页 CSS `font-family: "Consolas"` 探测宿主机字体）：仅当字体名属于 `AllowedSet ∪ HostCJKSet` 或 CSS 通用族（`sans-serif`/`serif`/`monospace`/`system-ui`）时才返回对应 `FontPlatformData`，否则回退到目标 OS 默认字体。
  3. **字符级 Fallback（CJK 渲染路径）**：当 `FallbackFontForCharacter(UChar32 c)` 遇到 CJK 统一表意文字（`U+4E00..U+9FFF`, `U+3400..U+4DBF`, `U+3000..U+303F`, `U+FF00..U+FFEF`）时，**强制优先按序尝试 `HostCJKSet` 中的宿主机实存字体**，绝不因目标 OS 伪装（如 macOS 伪装 Windows 11 或反之）而把中文渲染成豆腐块空白。

### 5.2 `measureText()` 与 `getBoundingClientRect()` 亚像素微扰
- **修改文件**：
  - `third_party/blink/renderer/modules/canvas/canvas2d/canvas_rendering_context_2d.cc` & `base_rendering_context_2d.cc` -> `measureText()`
  - `third_party/blink/renderer/core/dom/element.cc` -> `getBoundingClientRect()`、`getClientRects()`
- **微扰规则**：
  - 基于 `(surface_key("text_metrics"), font_family_hash, text_hash)` 计算确定性微小缩放因子 `1.0 + jitter`（`|jitter| <= text_metrics_subpixel_jitter`，默认 ≤ `0.005`），对 `TextMetrics.width` / `actualBoundingBox*` 及 `DOMRect` 宽高施加亚像素微扰，既能打散基于字体宽度的跨账号聚类，又不会破坏页面排版与按钮点击坐标。
