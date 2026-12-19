# 04. 网络层零 MITM、WebRTC ICE 替换与内置扩展防探测

## 1. TLS / HTTP/2 原生保留原则（禁止 MITM）

- **不修改** `third_party/boringssl/`、`net/socket/ssl_client_socket_impl.cc` 与 `net/spdy/spdy_session.cc` 的核心握手与帧序列，确保 JA3 / JA4、ALPN、GREASE、TLS 扩展顺序与 HTTP/2 `SETTINGS` 帧与同版本官方 Chromium 保持 100% 原生一致。
- 账密代理鉴权完全由 Rust 控制面的本地透明 TCP 转发桥（`127.0.0.1:<port>`）完成，Chromium 仅连接无密本地 SOCKS5 桥并携带 `--host-resolver-rules="MAP * ~NOTFOUND , EXCLUDE 127.0.0.1"`，保证 **0 本地 DNS 泄漏**。

---

## 2. WebRTC 防泄漏与 ICE Candidate 出口 IP 替换

Rust 控制面已默认附加 `--force-webrtc-ip-handling-policy=disable_non_proxied_udp`，阻止非代理 UDP 直连；为进一步防止开启 WebRTC 音视频/探测时暴露 mDNS 或空候选异常，在 C++ 层预留以下协议拦截点：

### 2.1 强制锁定 WebRTC IP 处理策略
- **修改文件**：`chrome/browser/renderer_preferences_util.cc` -> `UpdateFromSystemSettings()`
- **改动逻辑**：若 `network_and_proxy.webrtc.policy` 为 `disable_non_proxied_udp` 或 `proxy_only`，锁定 `prefs->webrtc_ip_handling_policy`，防止扩展或配置同步回退为 `default`。

### 2.2 ICE Candidate 出口 IP 替换（对应 `replace_ice_candidate_ip` / `spoofed_public_ip`）
- **修改文件**：
  - `third_party/blink/renderer/modules/peerconnection/rtc_peer_connection.cc` -> `DidGenerateICECandidate()`
  - `third_party/blink/renderer/modules/peerconnection/rtc_session_description.cc` -> `sdp()`（同步替换 `localDescription.sdp` 中的 `a=candidate:` 与 `c=IN IP4`）
- **改动逻辑**：
  1. 当 `webrtc.replace_ice_candidate_ip == true` 且 `webrtc.spoofed_public_ip` 非空时：
     - 解析 ICE Candidate 字符串：
       - 若为 `typ srflx`（反射公网候选）或 `typ relay`：将其地址字段及 `raddr` 替换为 `spoofed_public_ip`（由 Rust 控制面预检写入的代理出口 IP）。
       - 若为 `typ host` 且包含宿主机真实局域网 IP：替换为 `spoofed_local_ip`（如 `192.168.1.x`）或合规 `.local` mDNS 占位，绝不外泄真实网卡地址。
  2. 同步在 `localDescription.sdp` 中应用同一替换函数，确保通过 `onicecandidate` 事件与通过 `pc.localDescription.sdp` 解析得到的 IP 完全一致。

---

## 3. 内置翻译扩展防探测（Developer Banner 抑制 + `chrome-extension://` 探测屏蔽）

### 3.1 抑制 `--load-extension` 开发者模式警告横幅
- **修改文件**：
  - `chrome/browser/extensions/dev_mode_bubble_delegate.cc` -> `DevModeBubbleDelegate::ShouldIncludeExtension()`
  - `chrome/browser/ui/extensions/extension_message_bubble_factory.cc` -> `ExtensionMessageBubbleFactory::GetController()`
- **改动逻辑**：
  - 读取 `extension_preset.anti_detection.suppress_dev_mode_banner`；当为 `true` 时，对 `DevModeBubbleDelegate` 直接返回 `false`，彻底屏蔽每次启动弹出「禁用以开发者模式运行的扩展程序」提示框，同时保持正常扩展运行环境。

### 3.2 屏蔽普通网页探测 `chrome-extension://<id>/...` 资源路径
主流反欺诈脚本通过向已知扩展 ID 发起 `fetch("chrome-extension://<id>/...")`、`<img src="chrome-extension://...">` 或 `<iframe>` 探测，利用**错误码差异或响应耗时差**识别用户安装了哪些扩展。

- **修改文件**：
  1. `extensions/browser/url_request_util.cc` -> `AllowCrossRendererResourceLoad()`
  2. `extensions/common/manifest_handlers/web_accessible_resources_info.cc` -> `WebAccessibleResourcesInfo::IsResourceWebAccessible()`
  3. `extensions/browser/extension_protocols.cc` -> `ExtensionURLLoader::Start()`
  4. `third_party/blink/renderer/core/timing/performance.cc` -> `AddResourceTiming()`
- **改动逻辑**：
  1. 当 `extension_preset.anti_detection.block_web_extension_resource_probe == true` 时：
     - 检查请求发起方 `request_initiator`：
       - 若发起方自身为 `chrome-extension://`（扩展内部调用）或命中 `probe_block_allowlist_origins`，正常放行。
       - 若发起方为普通 `http://` / `https://` 网页：在 `AllowCrossRendererResourceLoad()` 与 `ExtensionURLLoader::Start()` 最早期统一拒绝，**无论目标 `<id>` 是否实际已安装**，一律返回相同的 `net::ERR_BLOCKED_BY_CLIENT`（并保持恒定极短返回路径，消除已安装 vs 未安装的时间侧信道）。
  2. 在 `Performance::AddResourceTiming()` 中过滤 `chrome-extension://` 协议条目，防止网页通过 `performance.getEntriesByType('resource')` 侧信道感知扩展内容脚本注入的资源加载。
  3. 配合 `KuroMask` 内置翻译扩展（`src/extension/builtin_translate/manifest.json`）本身不声明 `web_accessible_resources`，实现“扩展零暴露面 + 内核统一拦截”的双重防护。

---

## 4. 纯手工隔离模式的自动化痕迹彻底隔离

- **修改文件**：
  - `third_party/blink/renderer/core/frame/navigator.cc` -> `Navigator::webdriver()`
  - `content/browser/devtools/devtools_http_handler.cc`
- **改动逻辑**：
  1. `automation.enabled == false` 时：
     - Rust 启动器严禁传入 `--remote-debugging-port` / `--enable-automation`（`R14` 断言）。
     - 内核层二次兜底：`Navigator::webdriver()` 恒返回 `false`，且拒绝任何非显式开启的 DevTools HTTP 调试端口绑定。
  2. `automation.enabled == true` 时：
     - 仅允许绑定 `127.0.0.1:<cdp_port>`，由用户选定的 `Patchright` / `nodriver` / `Zendriver` 接管，同时保留完整的 `FingerprintConfig` 指纹与代理桥隔离。
