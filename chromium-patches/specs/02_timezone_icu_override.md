# 02. Windows / macOS 通用 `--timezone` ICU 强制接管与区域地理对齐

## 1. 为什么 Windows 下 `TZ` 环境变量会失效？

在 macOS / Linux 下，glibc/libSystem 及 ICU 在未指定覆盖时通常会读取 `TZ=<IANA>`；但在 **Windows** 下：
1. `services/device/time_zone_monitor/time_zone_monitor_win.cc` 直接监听系统 `WM_TIMECHANGE` 并调用 Win32 `GetDynamicTimeZoneInformation()`，再通过 `icu::TimeZone::getIDForWindowsID()` 转换后广播给所有 Renderer。
2. `third_party/icu` 在 Windows 上默认通过 Win32 API 探测宿主机时区，**忽略 `TZ` 环境变量**。

因此必须同时在 **Device Service 时区监控层** 与 **Blink / V8 ICU 层** 执行硬接管，使 macOS、Windows、Linux 行为 100% 一致。

---

## 2. C++ 补丁拦截点清单

### 2.1 阻断宿主机时区监控广播（Browser / Device Service）
- **修改文件**：
  - `services/device/time_zone_monitor/time_zone_monitor.cc`
  - `services/device/time_zone_monitor/time_zone_monitor_win.cc`
  - `services/device/time_zone_monitor/time_zone_monitor_mac.mm`
- **改动逻辑**：
  1. 在 `TimeZoneMonitor::TimeZoneMonitor()` 构造时读取 `--timezone`（优先于 `runtime_fingerprint.json` 中的 `locale_and_timezone.timezone`，两者由 Rust 控制面保持一致）。
  2. 若指定了有效 IANA 时区 `override_tz`：
     - 将 `current_timezone_id_` 锁定为 `override_tz`。
     - 在 `AddClient()` 时立即向新连接的 Renderer 推送 `override_tz`。
     - 在 `NotifyClients()` 及 Windows `OnWndProc(WM_TIMECHANGE)` / macOS `NSSystemTimeZoneDidChangeNotification` 回调中直接早退，**严禁宿主机切换时区或休眠唤醒后覆盖伪装时区**。

### 2.2 Blink `TimeZoneController` 与 ICU 全局默认时区锁死
- **修改文件**：
  - `third_party/blink/renderer/core/timezone/timezone_controller.h`
  - `third_party/blink/renderer/core/timezone/timezone_controller.cc`
- **改动逻辑**：
  1. 在 `TimeZoneController::Init()` 中检测 `kuromask::FingerprintConfigStore::GetTimezone()`（或 `--timezone`）：
     ```cpp
     std::string tz = kuromask::FingerprintConfigStore::GetEffectiveTimezone();
     if (!tz.empty()) {
       std::unique_ptr<icu::TimeZone> zone(
           icu::TimeZone::createTimeZone(icu::UnicodeString::fromUTF8(tz)));
       if (zone && *zone != icu::TimeZone::getUnknown()) {
         icu::TimeZone::adoptDefault(zone.release());
         host_time_zone_id_ = String::FromUTF8(tz);
         kuromask_tz_locked_ = true;
       }
     }
     ```
  2. 在 `TimeZoneController::OnTimeZoneChange(const String& time_zone_id)` 中，若 `kuromask_tz_locked_ == true` 则直接 `return;`，防止任何外部 IPC 刷新覆盖。
  3. 同步触发 `v8::Isolate::GetCurrent()->DateTimeConfigurationChangeNotification(v8::Isolate::TimeZoneDetection::kSkip)`，确保 `Date.prototype.getTimezoneOffset()`、`Date.prototype.toString()` 与 `Intl.DateTimeFormat().resolvedOptions().timeZone` 在首个脚本执行前已全部生效。

### 2.3 Worker / ServiceWorker 线程 V8 Isolate 时区同步
- **修改文件**：
  - `third_party/blink/renderer/core/workers/worker_thread.cc` -> `WorkerThread::InitializeOnWorkerThread()`
- **改动逻辑**：
  - Worker 线程持有独立的 `v8::Isolate`，虽然进程级 `icu::TimeZone::adoptDefault()` 共享，但 V8 内部会缓存 Isolate 级时区偏移。
  - 在 `WorkerThread::InitializeOnWorkerThread()` 创建完 `v8::Isolate` 后，若 `kuromask_tz_locked_` 为真，主动调用一次 `GetIsolate()->DateTimeConfigurationChangeNotification()`，彻底消除主线程与 Worker 时区漂移。

---

## 3. 语言（`Accept-Language` / `navigator.languages` / `Intl`）对齐

- **HTTP 层**：`chrome/browser/net/profile_network_context_service.cc` -> `ComputeAcceptLanguageFromPref()`
  - 当 `locale_and_timezone.accept_language` 非空时直接返回配置值，保证全链路 HTTP 请求头与出口 IP 归属地一致。
- **JS 层**：`third_party/blink/renderer/core/frame/navigator_language.cc` -> `NavigatorLanguage::languages()`
  - 优先返回 `locale_and_timezone.languages` 列表（`navigator.language` 自动取首项）。
- **ICU Locale**：`base/i18n/rtl.cc` & `chrome/app/chrome_main_delegate.cc`
  - 配合 Rust 启动器传入的 `--lang=<intl_locale>` 同步初始化 ICU 默认 Locale，确保 `Intl.NumberFormat`、`Intl.DateTimeFormat` 默认格式与目标地区一致。

---

## 4. Geolocation 强对齐

- **修改文件**：`services/device/geolocation/location_arbitrator.cc` -> `StartProvider()`
- **改动逻辑**：
  - 读取 `network_and_proxy.geolocation`：
    - `mode == "block"`：不启动系统定位提供器，直接返回 `PERMISSION_DENIED`。
    - `mode == "auto_from_ip"` 或 `"custom"`：直接构造 `device::mojom::Geoposition`（填入 `latitude`、`longitude`、`accuracy`，并叠加基于 `fingerprint_seed` 的微小静态抖动 ±0.0002°，约 20 米，避免多个同城账号坐标完全重合），跳过 macOS CoreLocation / Windows Location API 调用。
