use crate::config::ProfileConfig;
use anyhow::Result;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// 为单个 Profile 动态生成专属 MV3 深度指纹仿真扩展（零外部依赖、零 web_accessible_resources）。
/// - HTTP 层：通过 declarativeNetRequest 条件匹配仅在浏览器自身携带对应 Client Hints 时按需改写（绝不向冷请求或 CORS 预检盲目注入高熵头）。
/// - JS 层：基于原生函数 `Proxy` 透明拦截（保持 `'prototype' in fn === false`、原生 `.name`/`.length`、保留真实 C++ `NavigatorUAData` 实例且跳过已由 C++ 原生对齐的属性），兼容 Google Trusted Types CSP。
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
  "version": "1.1.0",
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
        .map(|b| {
            format!(
                "\"{}\";v=\"{}\"",
                b.brand.replace('"', "\\\""),
                b.version.replace('"', "\\\"")
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

const ALL_RESOURCE_TYPES: &[&str] = &[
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
    "other",
];

fn build_header_rules_json(cfg: &ProfileConfig) -> Result<String> {
    let os = &cfg.os_and_ua;
    let ch = &os.client_hints;
    let lt = &cfg.network_and_proxy.locale_and_timezone;

    // 仅覆写真实 Chrome 每次导航都会原生发送的 5 个标准/低熵请求头；
    // 绝不向未协商 Accept-CH 的冷请求或 CORS 预检盲目追加 7 个高熵 sec-ch-ua-* 尾随头，
    // 避免触发 Google BotGuard 请求头顺序/未协商高熵头异常检测或破坏严格 CORS 预检。
    // 高熵 Client Hints 由 JS 层 NavigatorUAData.prototype.getHighEntropyValues 精确提供。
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

    set_hdr("user-agent", os.user_agent.trim().to_string());
    if !lt.accept_language.trim().is_empty() {
        set_hdr("accept-language", lt.accept_language.trim().to_string());
    }
    if !ch.brands.is_empty() {
        set_hdr("sec-ch-ua", format_brands_header(&ch.brands));
    }
    set_hdr("sec-ch-ua-mobile", if ch.mobile { "?1" } else { "?0" }.to_string());
    if !ch.platform.trim().is_empty() {
        set_hdr("sec-ch-ua-platform", format!("\"{}\"", ch.platform.trim()));
    }

    let rules = json!([
        {
            "id": 1,
            "priority": 1,
            "action": {
                "type": "modifyHeaders",
                "requestHeaders": request_headers
            },
            "condition": {
                "resourceTypes": ALL_RESOURCE_TYPES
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

  // 使用闭包内 WeakSet 追踪已注入窗口，不在 window 上留下任何自有属性
  const APPLIED_REALMS = new WeakSet();

  function kmApplyFingerprintEngine(G, C, originHost, realms) {
    if (!G) return;
    if (realms) {
      if (realms.has(G)) return;
      realms.add(G);
    }

    // 1. 零痕迹 Proxy 原生函数包装器：
    // 直接代理原始 C++ 函数，完美保留 'prototype' in fn === false、原生 .name/.length 与非构造语义；
    // Function.prototype.toString 也用 Proxy 包装，使 toString.call(proxy) 返回原始 C++ 函数的 [native code]。
    const proxyToOrig = new WeakMap();
    const origToString = G.Function.prototype.toString;
    const toStringProxy = new G.Proxy(origToString, {
      apply(target, thisArg, args) {
        const mapped = proxyToOrig.get(thisArg);
        if (mapped) return Reflect.apply(target, mapped, args);
        return Reflect.apply(target, thisArg, args);
      }
    });
    proxyToOrig.set(toStringProxy, origToString);
    try {
      Object.defineProperty(G.Function.prototype, "toString", {
        value: toStringProxy, writable: true, configurable: true, enumerable: false
      });
    } catch (_) {}

    function wrapNativeFn(origFn, applyTrap) {
      if (typeof origFn !== "function") return origFn;
      const p = new G.Proxy(origFn, { apply: applyTrap });
      proxyToOrig.set(p, origFn);
      return p;
    }

    function wrapGetter(proto, prop, computeVal) {
      if (!proto) return;
      const desc = Object.getOwnPropertyDescriptor(proto, prop);
      if (!desc || typeof desc.get !== "function") return;
      const wrappedGet = wrapNativeFn(desc.get, function (target, thisArg, args) {
        return computeVal(target, thisArg, args);
      });
      try {
        Object.defineProperty(proto, prop, {
          get: wrappedGet,
          set: desc.set,
          enumerable: desc.enumerable,
          configurable: desc.configurable
        });
      } catch (_) {}
    }

    function wrapMethod(proto, prop, handler) {
      if (!proto) return;
      const desc = Object.getOwnPropertyDescriptor(proto, prop);
      if (!desc || typeof desc.value !== "function") return;
      const wrapped = wrapNativeFn(desc.value, handler);
      try {
        Object.defineProperty(proto, prop, {
          value: wrapped,
          writable: desc.writable,
          enumerable: desc.enumerable,
          configurable: desc.configurable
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
    const siteKey = C.farblingScope === "seed_only"
      ? "global"
      : extractSiteKey(originHost || (G.location && G.location.hostname) || "local");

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

    // 3. Navigator & Client Hints（按需最小化补丁：C++ 原生值已一致则完全不触碰原型）
    const navProto = G.Navigator ? G.Navigator.prototype : (G.WorkerNavigator ? G.WorkerNavigator.prototype : null);
    const navInst = G.navigator || null;
    if (navProto) {
      const langs = Array.isArray(C.locale && C.locale.languages) && C.locale.languages.length
        ? Object.freeze(C.locale.languages.slice())
        : Object.freeze([C.locale && C.locale.intlLocale ? C.locale.intlLocale : "en-US"]);
      const primaryLang = langs[0];

      if (C.userAgent && (!navInst || navInst.userAgent !== C.userAgent)) {
        wrapGetter(navProto, "userAgent", function () { return C.userAgent; });
        const appVer = C.userAgent.startsWith("Mozilla/") ? C.userAgent.slice(8) : C.userAgent;
        wrapGetter(navProto, "appVersion", function () { return appVer; });
      }
      if (C.navigatorPlatform && (!navInst || navInst.platform !== C.navigatorPlatform)) {
        wrapGetter(navProto, "platform", function () { return C.navigatorPlatform; });
      }
      if (!navInst || navInst.language !== primaryLang) {
        wrapGetter(navProto, "language", function () { return primaryLang; });
      }
      if (!navInst || !Array.isArray(navInst.languages) || navInst.languages.join(",") !== langs.join(",")) {
        wrapGetter(navProto, "languages", function () { return langs; });
      }
      // 仅当原生 webdriver 不为 false 时才干预；纯净手工模式下原生已是 false，绝不多余覆盖
      if (navInst && navInst.webdriver !== false) {
        wrapGetter(navProto, "webdriver", function () { return false; });
      }
      if (C.hardware) {
        if (C.hardware.concurrency > 0 && (!navInst || navInst.hardwareConcurrency !== C.hardware.concurrency)) {
          wrapGetter(navProto, "hardwareConcurrency", function () { return C.hardware.concurrency; });
        }
        if (C.hardware.deviceMemory > 0 && (!navInst || navInst.deviceMemory !== C.hardware.deviceMemory)) {
          wrapGetter(navProto, "deviceMemory", function () { return C.hardware.deviceMemory; });
        }
        if (typeof C.hardware.maxTouchPoints === "number" && (!navInst || navInst.maxTouchPoints !== C.hardware.maxTouchPoints)) {
          wrapGetter(navProto, "maxTouchPoints", function () { return C.hardware.maxTouchPoints; });
        }
      }

      // 保留真实 C++ navigator.userAgentData 宿主对象（Object.getOwnPropertyNames 为 [] 且通过全部 C++ Brand Check），
      // 仅通过 Proxy 在 NavigatorUAData.prototype 上改写返回数据
      if (C.clientHints && G.NavigatorUAData && G.NavigatorUAData.prototype) {
        const ch = C.clientHints;
        const uaProto = G.NavigatorUAData.prototype;
        const brandsCopy = function () {
          return (ch.brands || []).map(function (b) {
            return { brand: String(b.brand), version: String(b.version) };
          });
        };
        const fullListCopy = function () {
          return (ch.fullVersionList || []).map(function (b) {
            return { brand: String(b.brand), version: String(b.version) };
          });
        };

        wrapGetter(uaProto, "brands", function (target, thisArg, args) {
          Reflect.apply(target, thisArg, args); // 保留原生 Illegal invocation 品牌校验
          return brandsCopy();
        });
        wrapGetter(uaProto, "mobile", function (target, thisArg, args) {
          Reflect.apply(target, thisArg, args);
          return !!ch.mobile;
        });
        wrapGetter(uaProto, "platform", function (target, thisArg, args) {
          Reflect.apply(target, thisArg, args);
          return String(ch.platform || "");
        });
        wrapMethod(uaProto, "getHighEntropyValues", function (target, thisArg, args) {
          // 调用原生方法校验接收者与参数合法性，再返回对齐后的高熵对象
          return Reflect.apply(target, thisArg, args).then(function (origOut) {
            const out = Object.assign({}, origOut, {
              brands: brandsCopy(),
              mobile: !!ch.mobile,
              platform: String(ch.platform || "")
            });
            const list = Array.isArray(args[0]) ? args[0] : [];
            for (let i = 0; i < list.length; i++) {
              const k = list[i];
              if (k === "architecture") out.architecture = String(ch.architecture || "");
              else if (k === "bitness") out.bitness = String(ch.bitness || "");
              else if (k === "brands") out.brands = brandsCopy();
              else if (k === "fullVersionList") out.fullVersionList = fullListCopy();
              else if (k === "mobile") out.mobile = !!ch.mobile;
              else if (k === "model") out.model = String(ch.model || "");
              else if (k === "platform") out.platform = String(ch.platform || "");
              else if (k === "platformVersion") out.platformVersion = String(ch.platformVersion || "");
              else if (k === "uaFullVersion") out.uaFullVersion = String(ch.uaFullVersion || C.browserVersion || "");
              else if (k === "wow64") out.wow64 = !!ch.wow64;
              else if (k === "formFactors") out.formFactors = ["Desktop"];
            }
            return out;
          });
        });
        wrapMethod(uaProto, "toJSON", function (target, thisArg, args) {
          Reflect.apply(target, thisArg, args);
          return {
            brands: brandsCopy(),
            mobile: !!ch.mobile,
            platform: String(ch.platform || "")
          };
        });
      }
    }

    // 4. Screen & Display（与原生一致时不触碰）
    if (C.screen && G.Screen && G.Screen.prototype) {
      const sp = G.Screen.prototype;
      const sc = C.screen;
      const cur = G.screen || {};
      if (sc.width && cur.width !== sc.width) wrapGetter(sp, "width", function () { return sc.width; });
      if (sc.height && cur.height !== sc.height) wrapGetter(sp, "height", function () { return sc.height; });
      if (sc.availWidth && cur.availWidth !== sc.availWidth) wrapGetter(sp, "availWidth", function () { return sc.availWidth; });
      if (sc.availHeight && cur.availHeight !== sc.availHeight) wrapGetter(sp, "availHeight", function () { return sc.availHeight; });
      if (typeof sc.availLeft === "number" && cur.availLeft !== sc.availLeft) wrapGetter(sp, "availLeft", function () { return sc.availLeft; });
      if (typeof sc.availTop === "number" && cur.availTop !== sc.availTop) wrapGetter(sp, "availTop", function () { return sc.availTop; });
      if (sc.colorDepth && cur.colorDepth !== sc.colorDepth) wrapGetter(sp, "colorDepth", function () { return sc.colorDepth; });
      if ((sc.pixelDepth || sc.colorDepth) && cur.pixelDepth !== (sc.pixelDepth || sc.colorDepth)) {
        wrapGetter(sp, "pixelDepth", function () { return sc.pixelDepth || sc.colorDepth; });
      }
      if (sc.dpr > 0 && G.devicePixelRatio !== sc.dpr) {
        try {
          Object.defineProperty(G, "devicePixelRatio", {
            value: sc.dpr, writable: true, configurable: true, enumerable: true
          });
        } catch (_) {}
      }
    }

    // 5. Canvas 2D + OffscreenCanvas 边缘感知幂等微扰（纯色块/平坦区域 0 改动，防止 PixelScan 纯色噪声检测）
    if (C.canvas && C.canvas.mode === "farbling") {
      const seedInt = xmur3(String(C.seed || "0000") + "|" + siteKey + "|edge")();
      function farblePixels(data, w, h, salt) {
        if (!data || w < 3 || h < 3 || data.length < w * h * 4) return;
        const saltH = xmur3(String(salt))();
        const maxEdits = 24;
        let edits = 0;
        // 仅扫描内部非边界像素，且仅在上下左右 4 邻域存在明显抗锯齿梯度（>=12）时做基于坐标的幂等 LSB 对齐
        const stepY = Math.max(1, Math.floor(h / 48));
        const stepX = Math.max(1, Math.floor(w / 48));
        for (let y = 1; y < h - 1 && edits < maxEdits; y += stepY) {
          for (let x = 1; x < w - 1 && edits < maxEdits; x += stepX) {
            const off = (y * w + x) * 4;
            const a = data[off + 3];
            if (a === 0 || a === 255 && data[off] === 0 && data[off + 1] === 0 && data[off + 2] === 0) continue;
            const r = data[off], g = data[off + 1], b = data[off + 2];
            const l = off - 4, ri = off + 4, u = off - w * 4, d = off + w * 4;
            const diff =
              Math.abs(r - data[l]) + Math.abs(g - data[l + 1]) + Math.abs(b - data[l + 2]) +
              Math.abs(r - data[ri]) + Math.abs(g - data[ri + 1]) + Math.abs(b - data[ri + 2]) +
              Math.abs(r - data[u]) + Math.abs(g - data[u + 1]) + Math.abs(b - data[u + 2]) +
              Math.abs(r - data[d]) + Math.abs(g - data[d + 1]) + Math.abs(b - data[d + 2]);
            // 纯色或平坦区域 diff === 0，绝不修改
            if (diff < 24) continue;
            const hval = Math.imul((x * 73856093) ^ (y * 19349663) ^ seedInt ^ saltH, 2654435761) >>> 0;
            if ((hval & 3) !== 0) continue;
            const ch = (hval >>> 2) % 3;
            const targetBit = (hval >>> 4) & 1;
            const cur = data[off + ch];
            // 幂等 LSB 设定：同一坐标无论读取多少次结果 100% 相同
            if ((cur & 1) !== targetBit) {
              data[off + ch] = targetBit ? Math.min(255, cur | 1) : Math.max(0, cur & 254);
            }
            edits++;
          }
        }
      }

      if (G.CanvasRenderingContext2D && G.CanvasRenderingContext2D.prototype) {
        wrapMethod(G.CanvasRenderingContext2D.prototype, "getImageData", function (target, thisArg, args) {
          const img = Reflect.apply(target, thisArg, args);
          try { farblePixels(img.data, img.width, img.height, "2d"); } catch (_) {}
          return img;
        });
      }

      if (G.HTMLCanvasElement && G.HTMLCanvasElement.prototype) {
        function cloneFarbledCanvas(src) {
          const w = src.width, h = src.height;
          if (!w || !h || w > 4096 || h > 4096) return null;
          const c2 = G.document && G.document.createElement("canvas");
          if (!c2) return null;
          c2.width = w; c2.height = h;
          const ctx = c2.getContext("2d");
          if (!ctx) return null;
          ctx.drawImage(src, 0, 0);
          const idata = ctx.getImageData(0, 0, w, h);
          ctx.putImageData(idata, 0, 0);
          return c2;
        }

        wrapMethod(G.HTMLCanvasElement.prototype, "toDataURL", function (target, thisArg, args) {
          try {
            const cloned = cloneFarbledCanvas(thisArg);
            if (cloned) return Reflect.apply(target, cloned, args);
          } catch (_) {}
          return Reflect.apply(target, thisArg, args);
        });
        wrapMethod(G.HTMLCanvasElement.prototype, "toBlob", function (target, thisArg, args) {
          try {
            const cloned = cloneFarbledCanvas(thisArg);
            if (cloned) return Reflect.apply(target, cloned, args);
          } catch (_) {}
          return Reflect.apply(target, thisArg, args);
        });
      }

      if (G.OffscreenCanvasRenderingContext2D && G.OffscreenCanvasRenderingContext2D.prototype) {
        wrapMethod(G.OffscreenCanvasRenderingContext2D.prototype, "getImageData", function (target, thisArg, args) {
          const img = Reflect.apply(target, thisArg, args);
          try { farblePixels(img.data, img.width, img.height, "offscreen2d"); } catch (_) {}
          return img;
        });
      }
      if (G.OffscreenCanvas && G.OffscreenCanvas.prototype) {
        wrapMethod(G.OffscreenCanvas.prototype, "convertToBlob", function (target, thisArg, args) {
          try {
            const ctx = thisArg.getContext && thisArg.getContext("2d");
            if (ctx && thisArg.width > 0 && thisArg.height > 0 && thisArg.width <= 4096 && thisArg.height <= 4096) {
              const copy = new G.OffscreenCanvas(thisArg.width, thisArg.height);
              const cctx = copy.getContext("2d");
              cctx.drawImage(thisArg, 0, 0);
              const idata = cctx.getImageData(0, 0, thisArg.width, thisArg.height);
              cctx.putImageData(idata, 0, 0);
              return Reflect.apply(target, copy, args);
            }
          } catch (_) {}
          return Reflect.apply(target, thisArg, args);
        });
      }
    }

    // 6. WebGL1 & WebGL2 GPU 完整仿真（Proxy 包装）
    if (C.webgl) {
      const patchWebGL = function (proto) {
        if (!proto) return;
        wrapMethod(proto, "getParameter", function (target, thisArg, args) {
          const pname = args[0];
          if (pname === 37445 && C.webgl.vendor) return C.webgl.vendor;
          if (pname === 37446 && C.webgl.renderer) return C.webgl.renderer;
          if (pname === 3379 && C.webgl.maxTextureSize) return C.webgl.maxTextureSize;
          return Reflect.apply(target, thisArg, args);
        });
        if (C.webgl.readPixelsFarbling) {
          wrapMethod(proto, "readPixels", function (target, thisArg, args) {
            const res = Reflect.apply(target, thisArg, args);
            try {
              const w = args[2], h = args[3], pixels = args[6];
              if (pixels && w >= 3 && h >= 3 && pixels.length >= w * h * 4 && (pixels instanceof G.Uint8Array || pixels instanceof G.Uint8ClampedArray)) {
                const glSeed = xmur3(String(C.seed || "0000") + "|" + siteKey + "|webgl")();
                let edits = 0;
                const stepY = Math.max(1, Math.floor(h / 32));
                const stepX = Math.max(1, Math.floor(w / 32));
                for (let y = 1; y < h - 1 && edits < 16; y += stepY) {
                  for (let x = 1; x < w - 1 && edits < 16; x += stepX) {
                    const idx = (y * w + x) * 4;
                    if (pixels[idx + 3] === 0) continue;
                    const l = idx - 4, ri = idx + 4;
                    const diff = Math.abs(pixels[idx] - pixels[l]) + Math.abs(pixels[idx] - pixels[ri])
                      + Math.abs(pixels[idx + 1] - pixels[l + 1]) + Math.abs(pixels[idx + 1] - pixels[ri + 1]);
                    if (diff < 12) continue;
                    const hv = Math.imul((x * 73856093) ^ (y * 19349663) ^ glSeed, 2654435761) >>> 0;
                    const ch = hv % 3;
                    const bit = (hv >>> 2) & 1;
                    if ((pixels[idx + ch] & 1) !== bit) {
                      pixels[idx + ch] = bit ? (pixels[idx + ch] | 1) : (pixels[idx + ch] & 254);
                    }
                    edits++;
                  }
                }
              }
            } catch (_) {}
            return res;
          });
        }
      };
      patchWebGL(G.WebGLRenderingContext && G.WebGLRenderingContext.prototype);
      patchWebGL(G.WebGL2RenderingContext && G.WebGL2RenderingContext.prototype);
    }

    // 7. WebGPU 适配器对齐（保留原生 GPUAdapterInfo 原型）
    if (C.webgpu && G.GPU && G.GPU.prototype) {
      wrapMethod(G.GPU.prototype, "requestAdapter", function (target, thisArg, args) {
        if (!C.webgpu.enabled) return Promise.resolve(null);
        return Reflect.apply(target, thisArg, args).then(function (adapter) {
          if (!adapter) return adapter;
          try {
            if (G.GPUAdapterInfo && G.GPUAdapterInfo.prototype) {
              const infoProto = G.GPUAdapterInfo.prototype;
              wrapGetter(infoProto, "vendor", function () { return C.webgpu.vendor || ""; });
              wrapGetter(infoProto, "architecture", function () { return C.webgpu.architecture || ""; });
              wrapGetter(infoProto, "description", function () { return (C.webgl && C.webgl.renderer) || ""; });
            }
          } catch (_) {}
          return adapter;
        });
      });
    }

    // 8. AudioContext / AudioBuffer 确定性微扰（跳过静音与恒定波峰，防止 PixelScan 音频噪声检测）
    if (C.audio && C.audio.mode === "farbling") {
      const eps = Math.min(1e-6, Number(C.audio.noiseEpsilon) || 1e-6);
      const patchedBufs = new WeakSet();
      if (G.AudioBuffer && G.AudioBuffer.prototype) {
        wrapMethod(G.AudioBuffer.prototype, "getChannelData", function (target, thisArg, args) {
          const arr = Reflect.apply(target, thisArg, args);
          try {
            if (arr && arr.length > 2 && !patchedBufs.has(arr)) {
              patchedBufs.add(arr);
              const rng = makeRng("audio|" + args[0] + "|" + arr.length);
              const step = Math.max(1, Math.floor(arr.length / 64));
              for (let i = 1; i < arr.length - 1; i += step) {
                const v = arr[i];
                // 静音或恒定平台样本绝对不动，仅微调真实变化波形点
                if (Math.abs(v) < 1e-6 || (v === arr[i - 1] && v === arr[i + 1])) continue;
                arr[i] = v + (rng() - 0.5) * 2 * eps;
              }
            }
          } catch (_) {}
          return arr;
        });
      }
      if (G.AnalyserNode && G.AnalyserNode.prototype) {
        wrapMethod(G.AnalyserNode.prototype, "getFloatFrequencyData", function (target, thisArg, args) {
          const r = Reflect.apply(target, thisArg, args);
          try {
            const arr = args[0];
            if (arr && arr.length > 2) {
              const rng = makeRng("analyser|" + arr.length);
              for (let i = 1; i < arr.length - 1; i += 8) {
                if (Number.isFinite(arr[i]) && arr[i] !== arr[i - 1]) arr[i] += (rng() - 0.5) * 2 * eps;
              }
            }
          } catch (_) {}
          return r;
        });
      }
    }

    // 9. Fonts 跨系统隔离（不再注入非 1/64 像素步进的 measureText 浮点抖动，避免被 PixelScan 一行 JS 识破）
    if (C.fonts) {
      if (G.FontFaceSet && G.FontFaceSet.prototype) {
        const allowSet = new Set();
        (C.fonts.allowed || []).concat(C.fonts.cjk || []).forEach(function (f) {
          allowSet.add(String(f).trim().toLowerCase());
        });
        const crossOsBlocked = C.targetOs === "windows"
          ? ["san francisco", "sf pro", "sf pro text", "sf pro display", "sf mono", "helvetica neue", "menlo", "monaco", "apple color emoji", "avenir", "lucida grande"]
          : C.targetOs === "macos"
          ? ["segoe ui", "consolas", "cambria", "calibri", "microsoft yahei", "simsun", "simhei", "malgun gothic", "meiryo", "yu gothic"]
          : [];
        if (crossOsBlocked.length > 0) {
          wrapMethod(G.FontFaceSet.prototype, "check", function (target, thisArg, args) {
            const low = String(args[0] || "").toLowerCase();
            for (let i = 0; i < crossOsBlocked.length; i++) {
              const blk = crossOsBlocked[i];
              if (low.includes(blk) && !allowSet.has(blk)) return false;
            }
            return Reflect.apply(target, thisArg, args);
          });
        }
      }
    }

    // 10. Timezone（若原生 TZ / --timezone 已完全匹配，绝不多余替换 Intl.DateTimeFormat）
    if (C.locale && C.locale.timezone && G.Intl && G.Intl.DateTimeFormat) {
      const targetTz = C.locale.timezone;
      let nativeTz = "";
      try { nativeTz = new G.Intl.DateTimeFormat().resolvedOptions().timeZone || ""; } catch (_) {}
      if (nativeTz !== targetTz) {
        const targetLoc = C.locale.intlLocale || "en-US";
        const OrigDTF = G.Intl.DateTimeFormat;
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

        const DtfProxy = new G.Proxy(OrigDTF, {
          apply(target, thisArg, args) {
            const opts = args[1] ? Object.assign({}, args[1]) : {};
            if (!opts.timeZone) opts.timeZone = targetTz;
            const loc = args[0] !== undefined ? args[0] : targetLoc;
            return Reflect.apply(target, thisArg, [loc, opts]);
          },
          construct(target, args, newTarget) {
            const opts = args[1] ? Object.assign({}, args[1]) : {};
            if (!opts.timeZone) opts.timeZone = targetTz;
            const loc = args[0] !== undefined ? args[0] : targetLoc;
            return Reflect.construct(target, [loc, opts], newTarget);
          }
        });
        proxyToOrig.set(DtfProxy, OrigDTF);
        try { G.Intl.DateTimeFormat = DtfProxy; } catch (_) {}

        if (G.Date && G.Date.prototype) {
          wrapMethod(G.Date.prototype, "getTimezoneOffset", function (_target, thisArg) {
            return calcOffsetMinutes(thisArg);
          });
        }
      }
    }

    // 11. Geolocation 接管（Proxy 包装）
    if (C.geolocation && G.Geolocation && G.Geolocation.prototype) {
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
      wrapMethod(G.Geolocation.prototype, "getCurrentPosition", function (_target, _thisArg, args) {
        const ok = args[0], err = args[1];
        if (geo.mode === "block") {
          if (typeof err === "function") setTimeout(function () { err({ code: 1, message: "User denied Geolocation" }); }, 10);
          return;
        }
        if (typeof ok === "function") setTimeout(function () { ok(makePos()); }, 10);
      });
      wrapMethod(G.Geolocation.prototype, "watchPosition", function (_target, _thisArg, args) {
        const ok = args[0], err = args[1];
        if (geo.mode === "block") {
          if (typeof err === "function") setTimeout(function () { err({ code: 1, message: "User denied Geolocation" }); }, 10);
          return 1;
        }
        if (typeof ok === "function") setTimeout(function () { ok(makePos()); }, 10);
        return 1;
      });
    }

    // 12. WebRTC ICE Candidate 出口 IP 替换（保留真实 RTCSessionDescription 实例）
    if (C.webrtc && C.webrtc.replaceIce && C.webrtc.spoofedPublicIp && G.RTCPeerConnection && G.RTCPeerConnection.prototype) {
      const pubIp = String(C.webrtc.spoofedPublicIp).trim();
      const privRe = /\b(?:10\.\d{1,3}\.\d{1,3}\.\d{1,3}|192\.168\.\d{1,3}\.\d{1,3}|172\.(?:1[6-9]|2\d|3[01])\.\d{1,3}\.\d{1,3})\b/g;
      wrapGetter(G.RTCPeerConnection.prototype, "localDescription", function (target, thisArg, args) {
        const d = Reflect.apply(target, thisArg, args);
        if (!d || !d.sdp || !privRe.test(d.sdp)) return d;
        privRe.lastIndex = 0;
        const cleanSdp = d.sdp.replace(privRe, pubIp);
        if (typeof G.RTCSessionDescription === "function") {
          return new G.RTCSessionDescription({ type: d.type, sdp: cleanSdp });
        }
        return d;
      });
    }

    // 13. 同步 iframe contentWindow / contentDocument 穿透（Proxy 包装）
    if (C.canvas && C.canvas.syncIframes && G.HTMLIFrameElement && G.HTMLIFrameElement.prototype) {
      wrapGetter(G.HTMLIFrameElement.prototype, "contentWindow", function (target, thisArg, args) {
        const w = Reflect.apply(target, thisArg, args);
        try { if (w && (!realms || !realms.has(w))) kmApplyFingerprintEngine(w, C, originHost, realms); } catch (_) {}
        return w;
      });
      wrapGetter(G.HTMLIFrameElement.prototype, "contentDocument", function (target, thisArg, args) {
        const d = Reflect.apply(target, thisArg, args);
        try { if (d && d.defaultView && (!realms || !realms.has(d.defaultView))) kmApplyFingerprintEngine(d.defaultView, C, originHost, realms); } catch (_) {}
        return d;
      });
    }

    // 14. DedicatedWorker 线程穿透（Proxy 包装 + 完全兼容 Google Trusted Types CSP）
    if (C.canvas && C.canvas.syncWorkers && typeof G.Worker === "function" && G.Blob && G.URL && G.URL.createObjectURL) {
      const OrigWorker = G.Worker;
      const engineSrc = kmApplyFingerprintEngine.toString();
      const cfgJson = JSON.stringify(C);
      const hostJson = JSON.stringify(originHost || (G.location && G.location.hostname) || "local");

      const WorkerProxy = new G.Proxy(OrigWorker, {
        construct(target, args, newTarget) {
          const scriptURL = args[0];
          const options = args[1];
          // 若页面启用了 Trusted Types（如 accounts.google.com 传入 TrustedScriptURL 对象）或传入 blob: URL，
          // 绝不篡改为新 blob: URL 以免触发严格 CSP 拦截导致 BotGuard 判异常
          if (typeof scriptURL !== "string" || scriptURL.startsWith("blob:")) {
            return Reflect.construct(target, args, newTarget);
          }
          try {
            const isMod = options && options.type === "module";
            const absUrl = new G.URL(scriptURL, G.location.href).href;
            const preamble = "(" + engineSrc + ")(self, " + cfgJson + ", " + hostJson + ", null);\n";
            const loader = isMod
              ? preamble + "await import(" + JSON.stringify(absUrl) + ");\n"
              : preamble + "importScripts(" + JSON.stringify(absUrl) + ");\n";
            const blob = new G.Blob([loader], { type: "application/javascript" });
            const blobUrl = G.URL.createObjectURL(blob);
            return Reflect.construct(target, [blobUrl, options], newTarget);
          } catch (_) {
            return Reflect.construct(target, args, newTarget);
          }
        }
      });
      proxyToOrig.set(WorkerProxy, OrigWorker);
      try {
        Object.defineProperty(G, "Worker", { value: WorkerProxy, writable: true, configurable: true, enumerable: false });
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
