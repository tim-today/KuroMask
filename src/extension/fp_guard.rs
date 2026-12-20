use crate::config::ProfileConfig;
use anyhow::Result;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// 为单个 Profile 动态生成专属 MV3 深度指纹仿真扩展（零外部依赖、零 web_accessible_resources）。
/// 同时通过 declarativeNetRequest 改写 HTTP Client Hints / UA / Accept-Language 请求头，
/// 并在 MAIN world document_start + all_frames + Worker 线程内注入全维度确定性指纹引擎。
pub fn prepare_fp_guard_extension(data_dir: &Path, cfg: &ProfileConfig) -> Result<PathBuf> {
    let dir = data_dir
        .join("profiles")
        .join(&cfg.profile_id)
        .join("extensions")
        .join("fp-guard");
    fs::create_dir_all(&dir)?;

    fs::write(dir.join("manifest.json"), FP_GUARD_MANIFEST)?;
    fs::write(dir.join("header_rules.json"), build_header_rules_json(cfg)?)?;
    fs::write(dir.join("fp_config.js"), build_fp_config_js(cfg)?)?;
    fs::write(dir.join("fp_inject.js"), FP_INJECT_JS)?;
    fs::write(dir.join("session_saver.js"), SESSION_SAVER_JS)?;

    Ok(dir)
}

const FP_GUARD_MANIFEST: &str = r#"{
  "manifest_version": 3,
  "name": "KuroMask Fingerprint Runtime",
  "version": "1.0.0",
  "description": "Local per-profile fingerprint consistency runtime",
  "permissions": ["declarativeNetRequest", "declarativeNetRequestWithHostAccess", "tabs", "storage"],
  "host_permissions": ["<all_urls>"],
  "background": {
    "service_worker": "session_saver.js"
  },
  "declarative_net_request": {
    "rule_resources": [
      {
        "id": "km_headers",
        "enabled": true,
        "path": "header_rules.json"
      }
    ]
  },
  "content_scripts": [
    {
      "matches": ["<all_urls>"],
      "js": ["fp_config.js", "fp_inject.js"],
      "run_at": "document_start",
      "all_frames": true,
      "match_about_blank": true,
      "match_origin_as_fallback": true,
      "world": "MAIN"
    }
  ]
}
"#;

fn format_brands_header(brands: &[crate::config::BrandVersion]) -> String {
    brands
        .iter()
        .map(|b| format!("\"{}\";v=\"{}\"", b.brand.replace('"', "\\\""), b.version.replace('"', "\\\"")))
        .collect::<Vec<_>>()
        .join(", ")
}

fn build_header_rules_json(cfg: &ProfileConfig) -> Result<String> {
    let os = &cfg.os_and_ua;
    let ch = &os.client_hints;
    let lt = &cfg.network_and_proxy.locale_and_timezone;

    let mut request_headers: Vec<Value> = Vec::new();
    let mut set_hdr = |name: &str, val: String| {
        if !val.is_empty() {
            request_headers.push(json!({
                "header": name,
                "operation": "set",
                "value": val
            }));
        }
    };

    set_hdr("user-agent", os.user_agent.clone());
    if !lt.accept_language.trim().is_empty() {
        set_hdr("accept-language", lt.accept_language.trim().to_string());
    }
    if !ch.brands.is_empty() {
        set_hdr("sec-ch-ua", format_brands_header(&ch.brands));
    }
    if !ch.full_version_list.is_empty() {
        set_hdr(
            "sec-ch-ua-full-version-list",
            format_brands_header(&ch.full_version_list),
        );
    }
    set_hdr("sec-ch-ua-mobile", if ch.mobile { "?1" } else { "?0" }.to_string());
    if !ch.platform.trim().is_empty() {
        set_hdr("sec-ch-ua-platform", format!("\"{}\"", ch.platform.trim()));
    }
    if !ch.platform_version.trim().is_empty() {
        set_hdr(
            "sec-ch-ua-platform-version",
            format!("\"{}\"", ch.platform_version.trim()),
        );
    }
    if !ch.architecture.trim().is_empty() {
        set_hdr("sec-ch-ua-arch", format!("\"{}\"", ch.architecture.trim()));
    }
    if !ch.bitness.trim().is_empty() {
        set_hdr("sec-ch-ua-bitness", format!("\"{}\"", ch.bitness.trim()));
    }
    if !os.browser_version.trim().is_empty() {
        set_hdr(
            "sec-ch-ua-full-version",
            format!("\"{}\"", os.browser_version.trim()),
        );
    }
    set_hdr("sec-ch-ua-model", format!("\"{}\"", ch.model.trim()));
    set_hdr("sec-ch-ua-wow64", "?0".to_string());

    let rules = json!([
        {
            "id": 1,
            "priority": 1,
            "action": {
                "type": "modifyHeaders",
                "requestHeaders": request_headers
            },
            "condition": {
                "resourceTypes": [
                    "main_frame",
                    "sub_frame",
                    "stylesheet",
                    "script",
                    "image",
                    "font",
                    "object",
                    "xmlhttprequest",
                    "ping",
                    "media",
                    "websocket",
                    "other"
                ]
            }
        }
    ]);
    Ok(serde_json::to_string_pretty(&rules)?)
}

fn build_fp_config_js(cfg: &ProfileConfig) -> Result<String> {
    let os = &cfg.os_and_ua;
    let ch = &os.client_hints;
    let hw = &cfg.hardware;
    let sc = &cfg.screen;
    let cv = &cfg.graphics.canvas;
    let gl = &cfg.graphics.webgl;
    let gpu = &cfg.graphics.webgpu;
    let au = &cfg.audio;
    let ft = &cfg.fonts;
    let lt = &cfg.network_and_proxy.locale_and_timezone;
    let geo = &cfg.network_and_proxy.geolocation;
    let rtc = &cfg.network_and_proxy.webrtc;

    let payload = json!({
        "seed": cfg.fingerprint_seed,
        "farblingScope": cfg.farbling_scope,
        "targetOs": os.target_os,
        "userAgent": os.user_agent,
        "browserVersion": os.browser_version,
        "navigatorPlatform": os.navigator_platform,
        "clientHints": {
            "brands": ch.brands,
            "fullVersionList": ch.full_version_list,
            "mobile": ch.mobile,
            "model": ch.model,
            "platform": ch.platform,
            "platformVersion": ch.platform_version,
            "architecture": ch.architecture,
            "bitness": ch.bitness,
            "uaFullVersion": os.browser_version,
            "wow64": false
        },
        "hardware": {
            "concurrency": hw.hardware_concurrency,
            "deviceMemory": hw.device_memory,
            "maxTouchPoints": hw.max_touch_points
        },
        "screen": {
            "width": sc.width,
            "height": sc.height,
            "availWidth": sc.avail_width,
            "availHeight": sc.avail_height,
            "availLeft": sc.avail_left,
            "availTop": sc.avail_top,
            "colorDepth": sc.color_depth,
            "pixelDepth": sc.pixel_depth,
            "dpr": sc.device_scale_factor
        },
        "canvas": {
            "mode": cv.mode,
            "lsbAmplitude": cv.lsb_noise_amplitude,
            "syncWorkers": cv.sync_workers,
            "syncIframes": cv.sync_iframes
        },
        "webgl": {
            "vendor": gl.unmasked_vendor,
            "renderer": gl.unmasked_renderer,
            "maxTextureSize": gl.max_texture_size.unwrap_or(16384),
            "readPixelsFarbling": gl.read_pixels_farbling,
            "extensions": gl.extensions
        },
        "webgpu": {
            "enabled": gpu.enabled,
            "vendor": gpu.vendor,
            "architecture": gpu.architecture,
            "limitsProfile": gpu.limits_profile
        },
        "audio": {
            "mode": au.mode,
            "sampleRate": au.sample_rate,
            "channelCount": au.channel_count,
            "noiseEpsilon": au.noise_epsilon
        },
        "fonts": {
            "pack": ft.target_os_font_pack,
            "allowed": ft.allowed_fonts,
            "cjk": ft.host_cjk_fallback_policy.preserved_cjk_fonts,
            "jitter": ft.text_metrics_subpixel_jitter
        },
        "locale": {
            "intlLocale": lt.intl_locale,
            "languages": lt.languages,
            "timezone": lt.timezone
        },
        "geolocation": {
            "mode": geo.mode,
            "latitude": geo.latitude,
            "longitude": geo.longitude,
            "accuracy": geo.accuracy
        },
        "webrtc": {
            "policy": rtc.policy,
            "replaceIce": rtc.replace_ice_candidate_ip,
            "spoofedPublicIp": rtc.spoofed_public_ip,
            "spoofedLocalIp": rtc.spoofed_local_ip
        }
    });

    Ok(format!(
        "Object.defineProperty(globalThis, '__KM_FP_CFG__', {{ value: {}, configurable: true, writable: false, enumerable: false }});\n",
        serde_json::to_string(&payload)?
    ))
}

const FP_INJECT_JS: &str = r#"(function () {
  "use strict";
  const CFG = globalThis.__KM_FP_CFG__;
  if (!CFG) return;
  try { delete globalThis.__KM_FP_CFG__; } catch (_) {}

  // 使用闭包内 WeakSet 追踪已注入窗口，不在 window 上留下任何自有属性（对 getOwnPropertyNames / Symbols 完全隐形）
  const APPLIED_REALMS = new WeakSet();

  // 核心引擎工厂：同时复用于主窗口、同步 iframe 与 Worker / SharedWorker 线程
  function kmApplyFingerprintEngine(G, C, originHost, realms) {
    if (!G) return;
    if (realms) {
      if (realms.has(G)) return;
      realms.add(G);
    }

    // 1. 原生函数伪装（Function.prototype.toString 精确返回 [native code]）
    const nativeMap = new WeakMap();
    const origToString = G.Function.prototype.toString;
    const maskedToString = function toString() {
      if (nativeMap.has(this)) return nativeMap.get(this);
      return origToString.call(this);
    };
    nativeMap.set(maskedToString, "function toString() { [native code] }");
    try {
      Object.defineProperty(G.Function.prototype, "toString", {
        value: maskedToString, writable: true, configurable: true, enumerable: false
      });
    } catch (_) {}

    function maskFn(fn, name) {
      const label = name || fn.name || "";
      nativeMap.set(fn, "function " + label + "() { [native code] }");
      try { Object.defineProperty(fn, "name", { value: label, configurable: true }); } catch (_) {}
      return fn;
    }

    function defGetter(obj, prop, getter) {
      if (!obj) return;
      const fn = maskFn(getter, "get " + prop);
      try {
        Object.defineProperty(obj, prop, {
          get: fn, set: undefined, enumerable: true, configurable: true
        });
      } catch (_) {}
    }

    // 2. 确定性 Seed + eTLD+1 PRNG (xmur3 + mulberry32)
    function extractSiteKey(host) {
      if (!host) return "local";
      const h = String(host).toLowerCase().replace(/:\d+$/, "");
      const parts = h.split(".");
      if (parts.length >= 2) return parts.slice(-2).join(".");
      return h;
    }
    const siteKey = C.farblingScope === "seed_only" ? "global" : extractSiteKey(originHost || (G.location && G.location.hostname) || "local");

    function xmur3(str) {
      let h = 1779033703 ^ str.length;
      for (let i = 0; i < str.length; i++) {
        h = Math.imul(h ^ str.charCodeAt(i), 3432918353);
        h = (h << 13) | (h >>> 19);
      }
      return function () {
        h = Math.imul(h ^ (h >>> 16), 2246822507);
        h = Math.imul(h ^ (h >>> 13), 3266489909);
        return (h ^= h >>> 16) >>> 0;
      };
    }

    function makeRng(salt) {
      const s = xmur3(String(C.seed || "0000") + "|" + siteKey + "|" + salt)();
      let a = s >>> 0;
      return function () {
        a |= 0; a = (a + 0x6D2B79F5) | 0;
        let t = Math.imul(a ^ (a >>> 15), 1 | a);
        t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
        return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
      };
    }

    // 3. Navigator & Client Hints (NavigatorUAData)
    const navProto = G.Navigator ? G.Navigator.prototype : (G.WorkerNavigator ? G.WorkerNavigator.prototype : null);
    if (navProto) {
      const langs = Array.isArray(C.locale && C.locale.languages) && C.locale.languages.length
        ? Object.freeze(C.locale.languages.slice())
        : Object.freeze([C.locale && C.locale.intlLocale ? C.locale.intlLocale : "en-US"]);
      const primaryLang = langs[0];

      if (C.userAgent) {
        defGetter(navProto, "userAgent", function () { return C.userAgent; });
        const appVer = C.userAgent.startsWith("Mozilla/") ? C.userAgent.slice(8) : C.userAgent;
        defGetter(navProto, "appVersion", function () { return appVer; });
      }
      if (C.navigatorPlatform) {
        defGetter(navProto, "platform", function () { return C.navigatorPlatform; });
      }
      defGetter(navProto, "language", function () { return primaryLang; });
      defGetter(navProto, "languages", function () { return langs; });
      defGetter(navProto, "webdriver", function () { return false; });
      if (C.hardware) {
        if (C.hardware.concurrency > 0) {
          defGetter(navProto, "hardwareConcurrency", function () { return C.hardware.concurrency; });
        }
        if (C.hardware.deviceMemory > 0) {
          defGetter(navProto, "deviceMemory", function () { return C.hardware.deviceMemory; });
        }
        if (typeof C.hardware.maxTouchPoints === "number") {
          defGetter(navProto, "maxTouchPoints", function () { return C.hardware.maxTouchPoints; });
        }
      }

      // 构造逼真的 NavigatorUAData 实例（保留原生原型链）
      if (C.clientHints) {
        const ch = C.clientHints;
        const uaDataProto = G.NavigatorUAData ? G.NavigatorUAData.prototype : Object.prototype;
        const fakeUAData = Object.create(uaDataProto);
        const brandsFrozen = Object.freeze((ch.brands || []).map(function (b) {
          return Object.freeze({ brand: String(b.brand), version: String(b.version) });
        }));
        const fullListFrozen = Object.freeze((ch.fullVersionList || []).map(function (b) {
          return Object.freeze({ brand: String(b.brand), version: String(b.version) });
        }));

        defGetter(fakeUAData, "brands", function () { return brandsFrozen; });
        defGetter(fakeUAData, "mobile", function () { return !!ch.mobile; });
        defGetter(fakeUAData, "platform", function () { return String(ch.platform || ""); });

        const getHEV = maskFn(function getHighEntropyValues(hints) {
          const out = {
            brands: brandsFrozen.map(function (b) { return { brand: b.brand, version: b.version }; }),
            mobile: !!ch.mobile,
            platform: String(ch.platform || "")
          };
          const list = Array.isArray(hints) ? hints : [];
          for (let i = 0; i < list.length; i++) {
            const k = list[i];
            if (k === "architecture") out.architecture = String(ch.architecture || "");
            else if (k === "bitness") out.bitness = String(ch.bitness || "");
            else if (k === "brands") out.brands = brandsFrozen.map(function (b) { return { brand: b.brand, version: b.version }; });
            else if (k === "fullVersionList") out.fullVersionList = fullListFrozen.map(function (b) { return { brand: b.brand, version: b.version }; });
            else if (k === "mobile") out.mobile = !!ch.mobile;
            else if (k === "model") out.model = String(ch.model || "");
            else if (k === "platform") out.platform = String(ch.platform || "");
            else if (k === "platformVersion") out.platformVersion = String(ch.platformVersion || "");
            else if (k === "uaFullVersion") out.uaFullVersion = String(ch.uaFullVersion || C.browserVersion || "");
            else if (k === "wow64") out.wow64 = !!ch.wow64;
            else if (k === "formFactors") out.formFactors = ["Desktop"];
          }
          return Promise.resolve(out);
        }, "getHighEntropyValues");

        const toJsonFn = maskFn(function toJSON() {
          return {
            brands: brandsFrozen.map(function (b) { return { brand: b.brand, version: b.version }; }),
            mobile: !!ch.mobile,
            platform: String(ch.platform || "")
          };
        }, "toJSON");

        try {
          Object.defineProperty(fakeUAData, "getHighEntropyValues", { value: getHEV, enumerable: true, configurable: true, writable: true });
          Object.defineProperty(fakeUAData, "toJSON", { value: toJsonFn, enumerable: true, configurable: true, writable: true });
        } catch (_) {}

        defGetter(navProto, "userAgentData", function () { return fakeUAData; });
      }
    }

    // 4. Screen & Display
    if (C.screen && G.Screen && G.Screen.prototype) {
      const sp = G.Screen.prototype;
      const sc = C.screen;
      defGetter(sp, "width", function () { return sc.width; });
      defGetter(sp, "height", function () { return sc.height; });
      defGetter(sp, "availWidth", function () { return sc.availWidth; });
      defGetter(sp, "availHeight", function () { return sc.availHeight; });
      defGetter(sp, "availLeft", function () { return sc.availLeft; });
      defGetter(sp, "availTop", function () { return sc.availTop; });
      defGetter(sp, "colorDepth", function () { return sc.colorDepth; });
      defGetter(sp, "pixelDepth", function () { return sc.pixelDepth || sc.colorDepth; });
      if (sc.dpr > 0) {
        defGetter(G, "devicePixelRatio", function () { return sc.dpr; });
      }
    }

    // 5. Canvas 2D + OffscreenCanvas 确定性 LSB 微扰
    if (C.canvas && C.canvas.mode === "farbling") {
      const amp = Math.max(1, Math.min(4, Number(C.canvas.lsbAmplitude) || 1));
      function farblePixels(data, w, h, salt) {
        if (!data || data.length < 16) return;
        const rng = makeRng("canvas|" + salt + "|" + w + "x" + h);
        const totalPx = data.length >>> 2;
        const spots = Math.min(24, Math.max(4, Math.floor(totalPx / 256)));
        for (let i = 0; i < spots; i++) {
          const pxIdx = Math.floor(rng() * totalPx);
          const off = pxIdx * 4;
          if (data[off + 3] === 0) continue; // 跳过全透明像素避免露馅
          const ch = Math.floor(rng() * 3);
          const delta = rng() < 0.5 ? -amp : amp;
          const v = data[off + ch] + delta;
          data[off + ch] = v < 0 ? 0 : (v > 255 ? 255 : v);
        }
      }

      if (G.CanvasRenderingContext2D && G.CanvasRenderingContext2D.prototype) {
        const ctxProto = G.CanvasRenderingContext2D.prototype;
        const origGetImageData = ctxProto.getImageData;
        if (origGetImageData) {
          ctxProto.getImageData = maskFn(function getImageData(sx, sy, sw, sh, settings) {
            const img = origGetImageData.apply(this, arguments);
            try { farblePixels(img.data, img.width, img.height, "2d"); } catch (_) {}
            return img;
          }, "getImageData");
        }
      }

      if (G.HTMLCanvasElement && G.HTMLCanvasElement.prototype) {
        const cvProto = G.HTMLCanvasElement.prototype;
        const origToDataURL = cvProto.toDataURL;
        const origToBlob = cvProto.toBlob;

        function cloneFarbledCanvas(src) {
          const w = src.width, h = src.height;
          if (!w || !h || w > 4096 || h > 4096) return null;
          const c2 = G.document && G.document.createElement("canvas");
          if (!c2) return null;
          c2.width = w; c2.height = h;
          const ctx = c2.getContext("2d");
          if (!ctx) return null;
          ctx.drawImage(src, 0, 0);
          const origGet = G.CanvasRenderingContext2D.prototype.getImageData;
          // 直接通过原 CanvasRenderingContext2D.getImageData 读取并覆写一次
          const idata = ctx.getImageData(0, 0, w, h);
          ctx.putImageData(idata, 0, 0);
          return c2;
        }

        if (origToDataURL) {
          cvProto.toDataURL = maskFn(function toDataURL() {
            try {
              const cloned = cloneFarbledCanvas(this);
              if (cloned) return origToDataURL.apply(cloned, arguments);
            } catch (_) {}
            return origToDataURL.apply(this, arguments);
          }, "toDataURL");
        }
        if (origToBlob) {
          cvProto.toBlob = maskFn(function toBlob() {
            try {
              const cloned = cloneFarbledCanvas(this);
              if (cloned) return origToBlob.apply(cloned, arguments);
            } catch (_) {}
            return origToBlob.apply(this, arguments);
          }, "toBlob");
        }
      }

      if (G.OffscreenCanvasRenderingContext2D && G.OffscreenCanvasRenderingContext2D.prototype) {
        const ocProto = G.OffscreenCanvasRenderingContext2D.prototype;
        const origOcGet = ocProto.getImageData;
        if (origOcGet) {
          ocProto.getImageData = maskFn(function getImageData() {
            const img = origOcGet.apply(this, arguments);
            try { farblePixels(img.data, img.width, img.height, "offscreen2d"); } catch (_) {}
            return img;
          }, "getImageData");
        }
      }
      if (G.OffscreenCanvas && G.OffscreenCanvas.prototype && G.OffscreenCanvas.prototype.convertToBlob) {
        const origConvert = G.OffscreenCanvas.prototype.convertToBlob;
        G.OffscreenCanvas.prototype.convertToBlob = maskFn(function convertToBlob() {
          try {
            const ctx = this.getContext && this.getContext("2d");
            if (ctx && this.width > 0 && this.height > 0 && this.width <= 4096 && this.height <= 4096) {
              const copy = new G.OffscreenCanvas(this.width, this.height);
              const cctx = copy.getContext("2d");
              cctx.drawImage(this, 0, 0);
              const idata = cctx.getImageData(0, 0, this.width, this.height);
              cctx.putImageData(idata, 0, 0);
              return origConvert.apply(copy, arguments);
            }
          } catch (_) {}
          return origConvert.apply(this, arguments);
        }, "convertToBlob");
      }
    }

    // 6. WebGL1 & WebGL2 GPU 完整仿真
    if (C.webgl) {
      const patchWebGL = function (proto) {
        if (!proto) return;
        const origGetParam = proto.getParameter;
        if (origGetParam) {
          proto.getParameter = maskFn(function getParameter(pname) {
            if (pname === 37445 && C.webgl.vendor) return C.webgl.vendor;
            if (pname === 37446 && C.webgl.renderer) return C.webgl.renderer;
            if (pname === 3379 && C.webgl.maxTextureSize) return C.webgl.maxTextureSize;
            return origGetParam.apply(this, arguments);
          }, "getParameter");
        }
        const origReadPixels = proto.readPixels;
        if (origReadPixels && C.webgl.readPixelsFarbling) {
          proto.readPixels = maskFn(function readPixels(x, y, w, h, fmt, typ, pixels) {
            const res = origReadPixels.apply(this, arguments);
            try {
              if (pixels && pixels.length >= 16 && (pixels instanceof G.Uint8Array || pixels instanceof G.Uint8ClampedArray)) {
                const rng = makeRng("webgl|" + w + "x" + h);
                const count = Math.min(16, Math.max(4, pixels.length >>> 8));
                for (let i = 0; i < count; i++) {
                  const idx = Math.floor(rng() * (pixels.length >>> 2)) * 4;
                  if (pixels[idx + 3] === 0) continue;
                  const ch = Math.floor(rng() * 3);
                  const d = rng() < 0.5 ? -1 : 1;
                  const nv = pixels[idx + ch] + d;
                  pixels[idx + ch] = nv < 0 ? 0 : (nv > 255 ? 255 : nv);
                }
              }
            } catch (_) {}
            return res;
          }, "readPixels");
        }
      };
      patchWebGL(G.WebGLRenderingContext && G.WebGLRenderingContext.prototype);
      patchWebGL(G.WebGL2RenderingContext && G.WebGL2RenderingContext.prototype);
    }

    // 7. WebGPU 适配器对齐
    if (C.webgpu && G.GPU && G.GPU.prototype && G.GPU.prototype.requestAdapter) {
      const origReqAdapter = G.GPU.prototype.requestAdapter;
      G.GPU.prototype.requestAdapter = maskFn(async function requestAdapter() {
        if (!C.webgpu.enabled) return null;
        const adapter = await origReqAdapter.apply(this, arguments);
        if (!adapter) return adapter;
        try {
          const fakeInfo = Object.freeze({
            vendor: C.webgpu.vendor || "",
            architecture: C.webgpu.architecture || "",
            device: "",
            description: (C.webgl && C.webgl.renderer) || ""
          });
          defGetter(adapter, "info", function () { return fakeInfo; });
          if (typeof adapter.requestAdapterInfo === "function") {
            adapter.requestAdapterInfo = maskFn(function requestAdapterInfo() {
              return Promise.resolve(fakeInfo);
            }, "requestAdapterInfo");
          }
        } catch (_) {}
        return adapter;
      }, "requestAdapter");
    }

    // 8. AudioContext / AudioBuffer 确定性微扰（同一 buffer 幂等）
    if (C.audio && C.audio.mode === "farbling") {
      const eps = Number(C.audio.noiseEpsilon) || 1e-5;
      const patchedBufs = new WeakSet();
      if (G.AudioBuffer && G.AudioBuffer.prototype && G.AudioBuffer.prototype.getChannelData) {
        const origGetCh = G.AudioBuffer.prototype.getChannelData;
        G.AudioBuffer.prototype.getChannelData = maskFn(function getChannelData(channel) {
          const arr = origGetCh.apply(this, arguments);
          try {
            if (arr && arr.length > 0 && !patchedBufs.has(arr)) {
              patchedBufs.add(arr);
              const rng = makeRng("audio|" + channel + "|" + arr.length);
              const step = Math.max(1, Math.floor(arr.length / 64));
              for (let i = 0; i < arr.length; i += step) {
                arr[i] += (rng() - 0.5) * 2 * eps;
              }
            }
          } catch (_) {}
          return arr;
        }, "getChannelData");
      }
      if (G.AnalyserNode && G.AnalyserNode.prototype && G.AnalyserNode.prototype.getFloatFrequencyData) {
        const origFreq = G.AnalyserNode.prototype.getFloatFrequencyData;
        G.AnalyserNode.prototype.getFloatFrequencyData = maskFn(function getFloatFrequencyData(arr) {
          const r = origFreq.apply(this, arguments);
          try {
            if (arr && arr.length > 0) {
              const rng = makeRng("analyser|" + arr.length);
              for (let i = 0; i < arr.length; i += 8) {
                if (Number.isFinite(arr[i])) arr[i] += (rng() - 0.5) * 2 * eps;
              }
            }
          } catch (_) {}
          return r;
        }, "getFloatFrequencyData");
      }
    }

    // 9. Fonts & TextMetrics & DOMRect 亚像素确定性微扰
    if (C.fonts) {
      const jitter = Number(C.fonts.jitter) || 0;
      if (jitter > 0 && G.CanvasRenderingContext2D && G.CanvasRenderingContext2D.prototype && G.CanvasRenderingContext2D.prototype.measureText) {
        const origMeasure = G.CanvasRenderingContext2D.prototype.measureText;
        const rngCache = new Map();
        G.CanvasRenderingContext2D.prototype.measureText = maskFn(function measureText(text) {
          const m = origMeasure.apply(this, arguments);
          try {
            const key = String(this.font || "") + "|" + String(text || "").slice(0, 64);
            let delta = rngCache.get(key);
            if (delta === undefined) {
              delta = (makeRng("tm|" + key)() - 0.5) * 2 * jitter;
              if (rngCache.size > 512) rngCache.clear();
              rngCache.set(key, delta);
            }
            const origW = m.width;
            Object.defineProperty(m, "width", { get: maskFn(function () { return origW + delta; }, "get width"), configurable: true });
          } catch (_) {}
          return m;
        }, "measureText");
      }

      if (G.document && G.document.fonts && typeof G.document.fonts.check === "function") {
        const allowSet = new Set();
        (C.fonts.allowed || []).concat(C.fonts.cjk || []).forEach(function (f) {
          allowSet.add(String(f).trim().toLowerCase());
        });
        const crossOsBlocked = C.targetOs === "windows"
          ? ["san francisco", "sf pro", "sf pro text", "sf pro display", "sf mono", "helvetica neue", "menlo", "monaco", "apple color emoji", "avenir", "lucida grande"]
          : C.targetOs === "macos"
          ? ["segoe ui", "consolas", "cambria", "calibri", "microsoft yahei", "simsun", "simhei", "malgun gothic", "meiryo", "yu gothic"]
          : [];
        const origCheck = G.document.fonts.check.bind(G.document.fonts);
        G.document.fonts.check = maskFn(function check(fontSpec) {
          const low = String(fontSpec || "").toLowerCase();
          for (let i = 0; i < crossOsBlocked.length; i++) {
            const blk = crossOsBlocked[i];
            if (low.includes(blk) && !allowSet.has(blk)) return false;
          }
          return origCheck.apply(null, arguments);
        }, "check");
      }
    }

    // 10. Timezone (Intl.DateTimeFormat + Date.prototype.getTimezoneOffset DST 精准对齐)
    if (C.locale && C.locale.timezone) {
      const targetTz = C.locale.timezone;
      const targetLoc = (C.locale.intlLocale || "en-US");
      const OrigDTF = G.Intl && G.Intl.DateTimeFormat;
      if (OrigDTF) {
        const calcOffsetMinutes = function (date) {
          try {
            const d = date instanceof G.Date ? date : new G.Date(date);
            if (isNaN(d.getTime())) return 0;
            const dtf = new OrigDTF("en-US", {
              timeZone: targetTz,
              year: "numeric", month: "2-digit", day: "2-digit",
              hour: "2-digit", minute: "2-digit", second: "2-digit",
              hourCycle: "h23"
            });
            const parts = {};
            dtf.formatToParts(d).forEach(function (p) { parts[p.type] = p.value; });
            const asUtc = G.Date.UTC(
              Number(parts.year), Number(parts.month) - 1, Number(parts.day),
              Number(parts.hour), Number(parts.minute), Number(parts.second)
            );
            return Math.round((d.getTime() - asUtc) / 60000);
          } catch (_) {
            return 0;
          }
        };

        const PatchedDTF = maskFn(function DateTimeFormat(locales, options) {
          const opts = options ? Object.assign({}, options) : {};
          if (!opts.timeZone) opts.timeZone = targetTz;
          const loc = locales !== undefined ? locales : targetLoc;
          return new OrigDTF(loc, opts);
        }, "DateTimeFormat");
        PatchedDTF.prototype = OrigDTF.prototype;
        PatchedDTF.supportedLocalesOf = OrigDTF.supportedLocalesOf;
        try { G.Intl.DateTimeFormat = PatchedDTF; } catch (_) {}

        if (G.Date && G.Date.prototype) {
          G.Date.prototype.getTimezoneOffset = maskFn(function getTimezoneOffset() {
            return calcOffsetMinutes(this);
          }, "getTimezoneOffset");
        }
      }
    }

    // 11. Geolocation 接管
    if (C.geolocation && G.navigator && G.navigator.geolocation) {
      const geo = C.geolocation;
      const makePos = function () {
        const coords = {
          latitude: Number(geo.latitude) || 0,
          longitude: Number(geo.longitude) || 0,
          accuracy: Number(geo.accuracy) || 50,
          altitude: null,
          altitudeAccuracy: null,
          heading: null,
          speed: null
        };
        return { coords: coords, timestamp: Date.now() };
      };
      const geoProto = Object.getPrototypeOf(G.navigator.geolocation);
      if (geoProto) {
        geoProto.getCurrentPosition = maskFn(function getCurrentPosition(ok, err) {
          if (geo.mode === "block") {
            if (typeof err === "function") setTimeout(function () { err({ code: 1, message: "User denied Geolocation" }); }, 10);
            return;
          }
          if (typeof ok === "function") setTimeout(function () { ok(makePos()); }, 10);
        }, "getCurrentPosition");
        geoProto.watchPosition = maskFn(function watchPosition(ok, err) {
          if (geo.mode === "block") {
            if (typeof err === "function") setTimeout(function () { err({ code: 1, message: "User denied Geolocation" }); }, 10);
            return 1;
          }
          if (typeof ok === "function") setTimeout(function () { ok(makePos()); }, 10);
          return 1;
        }, "watchPosition");
      }
    }

    // 12. WebRTC ICE Candidate 出口 IP 替换/防私网泄露
    if (C.webrtc && C.webrtc.replaceIce && C.webrtc.spoofedPublicIp && G.RTCPeerConnection) {
      const pubIp = String(C.webrtc.spoofedPublicIp).trim();
      const origDesc = Object.getOwnPropertyDescriptor(G.RTCPeerConnection.prototype, "localDescription");
      const sanitizeSdp = function (sdp) {
        if (!sdp) return sdp;
        return sdp.replace(/\b(?:10\.\d{1,3}\.\d{1,3}\.\d{1,3}|192\.168\.\d{1,3}\.\d{1,3}|172\.(?:1[6-9]|2\d|3[01])\.\d{1,3}\.\d{1,3})\b/g, pubIp);
      };
      if (origDesc && origDesc.get) {
        defGetter(G.RTCPeerConnection.prototype, "localDescription", function () {
          const d = origDesc.get.call(this);
          if (!d || !d.sdp) return d;
          return { type: d.type, sdp: sanitizeSdp(d.sdp) };
        });
      }
    }

    // 13. 极深层：同步 iframe contentWindow / contentDocument 即时补丁穿透
    if (C.canvas && C.canvas.syncIframes && G.HTMLIFrameElement && G.HTMLIFrameElement.prototype) {
      const cwDesc = Object.getOwnPropertyDescriptor(G.HTMLIFrameElement.prototype, "contentWindow");
      if (cwDesc && cwDesc.get) {
        defGetter(G.HTMLIFrameElement.prototype, "contentWindow", function () {
          const w = cwDesc.get.call(this);
          try { if (w && (!realms || !realms.has(w))) kmApplyFingerprintEngine(w, C, originHost, realms); } catch (_) {}
          return w;
        });
      }
      const cdDesc = Object.getOwnPropertyDescriptor(G.HTMLIFrameElement.prototype, "contentDocument");
      if (cdDesc && cdDesc.get) {
        defGetter(G.HTMLIFrameElement.prototype, "contentDocument", function () {
          const d = cdDesc.get.call(this);
          try { if (d && d.defaultView && (!realms || !realms.has(d.defaultView))) kmApplyFingerprintEngine(d.defaultView, C, originHost, realms); } catch (_) {}
          return d;
        });
      }
    }

    // 14. 极深层：DedicatedWorker 线程穿透同步（杜绝主线程与 Worker 指纹不一致穿帮）
    if (C.canvas && C.canvas.syncWorkers && typeof G.Worker === "function" && G.Blob && G.URL && G.URL.createObjectURL) {
      const OrigWorker = G.Worker;
      const engineSrc = kmApplyFingerprintEngine.toString();
      const cfgJson = JSON.stringify(C);
      const hostJson = JSON.stringify(originHost || (G.location && G.location.hostname) || "local");

      const WrappedWorker = maskFn(function Worker(scriptURL, options) {
        try {
          const isMod = options && options.type === "module";
          const absUrl = new G.URL(String(scriptURL), G.location.href).href;
          const preamble = "(" + engineSrc + ")(self, " + cfgJson + ", " + hostJson + ", null);\n";
          const loader = isMod
            ? preamble + "await import(" + JSON.stringify(absUrl) + ");\n"
            : preamble + "importScripts(" + JSON.stringify(absUrl) + ");\n";
          const blob = new G.Blob([loader], { type: "application/javascript" });
          const blobUrl = G.URL.createObjectURL(blob);
          return new OrigWorker(blobUrl, options);
        } catch (_) {
          return new OrigWorker(scriptURL, options);
        }
      }, "Worker");
      WrappedWorker.prototype = OrigWorker.prototype;
      try {
        Object.defineProperty(G, "Worker", { value: WrappedWorker, writable: true, configurable: true, enumerable: false });
      } catch (_) {}
    }
  }

  kmApplyFingerprintEngine(globalThis, CFG, (globalThis.location && globalThis.location.hostname) || "", APPLIED_REALMS);
})();
"#;

const SESSION_SAVER_JS: &str = r#"(function () {
  "use strict";
  const STORAGE_KEY = "km_last_open_tabs_v1";
  const SESSION_BOOT_KEY = "km_session_restored_once";
  let saveTimer = null;
  let restoring = false;

  function isRestorableUrl(u) {
    if (!u || typeof u !== "string") return false;
    return u.startsWith("http://") || u.startsWith("https://");
  }

  async function snapshotOpenTabs() {
    if (restoring) return;
    try {
      const tabs = await chrome.tabs.query({});
      const urls = [];
      for (const tab of tabs) {
        const u = tab.url || tab.pendingUrl || "";
        if (isRestorableUrl(u)) {
          urls.push(u);
        }
      }
      // 仅在存在有效网页标签时覆写快照；避免 macOS 点红叉关窗或退出销毁阶段清空上次记录
      if (urls.length > 0) {
        await chrome.storage.local.set({ [STORAGE_KEY]: urls });
      }
    } catch (_) {}
  }

  function scheduleSnapshot() {
    if (restoring) return;
    if (saveTimer) clearTimeout(saveTimer);
    saveTimer = setTimeout(snapshotOpenTabs, 450);
  }

  async function restoreTabsIfEmpty() {
    try {
      const sess = await chrome.storage.session.get(SESSION_BOOT_KEY);
      if (sess && sess[SESSION_BOOT_KEY]) return;
      await chrome.storage.session.set({ [SESSION_BOOT_KEY]: true });
    } catch (_) {}

    // 先等待 Chromium 原生 --restore-last-session 完成（若已恢复则绝不重复打开）
    await new Promise((r) => setTimeout(r, 650));

    try {
      const currentTabs = await chrome.tabs.query({});
      const hasRealTab = currentTabs.some((t) => isRestorableUrl(t.url || t.pendingUrl || ""));
      if (hasRealTab) {
        scheduleSnapshot();
        return;
      }

      const stored = await chrome.storage.local.get(STORAGE_KEY);
      const saved = Array.isArray(stored[STORAGE_KEY])
        ? stored[STORAGE_KEY].filter(isRestorableUrl)
        : [];
      if (saved.length === 0) return;

      restoring = true;
      const blankTab = currentTabs.find((t) => {
        const u = t.url || t.pendingUrl || "";
        return !u || u === "chrome://newtab/" || u === "about:blank";
      });

      if (blankTab && typeof blankTab.id === "number") {
        await chrome.tabs.update(blankTab.id, { url: saved[0], active: true });
      } else {
        await chrome.tabs.create({ url: saved[0], active: true });
      }
      for (let i = 1; i < saved.length; i++) {
        await chrome.tabs.create({ url: saved[i], active: false });
      }
    } catch (_) {
    } finally {
      setTimeout(() => { restoring = false; }, 1200);
    }
  }

  chrome.runtime.onStartup.addListener(restoreTabsIfEmpty);
  chrome.runtime.onInstalled.addListener(restoreTabsIfEmpty);
  // Service Worker 首次冷启动兜底（兼容 --load-extension 每次启动按新会话加载）
  restoreTabsIfEmpty();

  chrome.tabs.onUpdated.addListener((_id, changeInfo) => {
    if (changeInfo.url || changeInfo.status === "complete") {
      scheduleSnapshot();
    }
  });
  chrome.tabs.onCreated.addListener(scheduleSnapshot);
  chrome.tabs.onMoved.addListener(scheduleSnapshot);
  chrome.tabs.onRemoved.addListener(scheduleSnapshot);
})();
"#;
