use crate::config::ProfileConfig;
use regex::Regex;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Severity {
    Block,
    Warn,
}

#[derive(Debug, Clone, Serialize)]
pub struct ValidationIssue {
    pub rule_id: String,
    pub severity: Severity,
    pub field: String,
    pub message: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub suggestion: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ValidationReport {
    pub valid: bool,
    pub blocked: bool,
    pub issues: Vec<ValidationIssue>,
}

#[derive(Debug, Default)]
pub struct ValidationContext<'a> {
    pub host_os: &'a str,
    pub host_cjk_fonts: &'a [String],
    pub existing_seeds: Option<&'a HashMap<String, String>>,
    pub launch_args: &'a [String],
}

fn hex_seed_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[0-9a-fA-F]{16,64}$").unwrap())
}

fn chrome_major_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"Chrome/(\d+)\.").unwrap())
}

/// 执行 R01~R16 全部防关联一致性与常见度强校验规则。
pub fn validate(cfg: &ProfileConfig, vctx: &ValidationContext<'_>) -> ValidationReport {
    let mut report = ValidationReport {
        valid: true,
        blocked: false,
        issues: Vec::new(),
    };
    let mut add = |rule: &str, sev: Severity, field: &str, msg: String, suggestion: &str| {
        report.issues.push(ValidationIssue {
            rule_id: rule.to_string(),
            severity: sev,
            field: field.to_string(),
            message: msg,
            suggestion: suggestion.to_string(),
        });
        if sev == Severity::Block {
            report.blocked = true;
            report.valid = false;
        }
    };

    // R01: OS / UA / Platform / Sec-CH-UA-Platform 对齐
    let target_os = cfg.os_and_ua.target_os.to_ascii_lowercase();
    let ua = &cfg.os_and_ua.user_agent;
    let nav_plat = &cfg.os_and_ua.navigator_platform;
    let ch_plat = &cfg.os_and_ua.client_hints.platform;
    match target_os.as_str() {
        "macos" => {
            if !ua.contains("Macintosh") || nav_plat != "MacIntel" || ch_plat != "macOS" {
                add(
                    "R01",
                    Severity::Block,
                    "os_and_ua",
                    format!("target_os=macos conflicts with platform({nav_plat}) / CH({ch_plat})"),
                    "Use Macintosh UA, MacIntel, and Sec-CH-UA-Platform=macOS",
                );
            }
        }
        "windows" => {
            if !ua.contains("Windows NT") || nav_plat != "Win32" || ch_plat != "Windows" {
                add(
                    "R01",
                    Severity::Block,
                    "os_and_ua",
                    format!("target_os=windows conflicts with platform({nav_plat}) / CH({ch_plat})"),
                    "Use Windows NT UA, Win32, and Sec-CH-UA-Platform=Windows",
                );
            }
        }
        "linux" => {
            if !ua.contains("Linux") || !nav_plat.starts_with("Linux") || ch_plat != "Linux" {
                add(
                    "R01",
                    Severity::Block,
                    "os_and_ua",
                    format!("target_os=linux conflicts with platform({nav_plat}) / CH({ch_plat})"),
                    "Use Linux UA, Linux x86_64/aarch64, and Sec-CH-UA-Platform=Linux",
                );
            }
        }
        _ => add(
            "R01",
            Severity::Block,
            "os_and_ua.target_os",
            format!("Unsupported target_os: {}", cfg.os_and_ua.target_os),
            "Set target_os to macos / windows / linux",
        ),
    }

    // R02: Client Hints 与 UA 版本对齐
    if cfg.os_and_ua.client_hints.mobile {
        add(
            "R02",
            Severity::Block,
            "os_and_ua.client_hints.mobile",
            "Desktop isolated profile must have client_hints.mobile=false".to_string(),
            "Set mobile=false",
        );
    }
    if let Some(caps) = chrome_major_re().captures(ua) {
        let ua_major = &caps[1];
        let bv_major = cfg
            .os_and_ua
            .browser_version
            .split('.')
            .next()
            .unwrap_or("");
        if bv_major != ua_major {
            add(
                "R02",
                Severity::Block,
                "os_and_ua.browser_version",
                format!("browser_version major({bv_major}) != UA Chrome/{ua_major}"),
                "Align browser_version with User-Agent major version",
            );
        }
        let brand_ok = cfg
            .os_and_ua
            .client_hints
            .brands
            .iter()
            .any(|b| b.brand.contains("Chrom") && b.version == ua_major);
        if !brand_ok {
            add(
                "R02",
                Severity::Block,
                "os_and_ua.client_hints.brands",
                format!("Client Hints brands missing matching Chromium major {ua_major}"),
                "Sync client_hints.brands and full_version_list with UA",
            );
        }
    } else {
        add(
            "R02",
            Severity::Block,
            "os_and_ua.user_agent",
            "User-Agent missing standard Chrome/<major> token".to_string(),
            "Use a standard desktop Chrome User-Agent",
        );
    }
    if cfg.os_and_ua.arch != cfg.os_and_ua.client_hints.architecture
        || cfg.os_and_ua.bitness != cfg.os_and_ua.client_hints.bitness
    {
        add(
            "R02",
            Severity::Block,
            "os_and_ua.client_hints",
            "os_and_ua arch/bitness does not match client_hints".to_string(),
            "Keep architecture and bitness identical",
        );
    }

    // R03: CPU 架构与 OS / WebGL 生态对齐
    let renderer_l = cfg.graphics.webgl.unmasked_renderer.to_ascii_lowercase();
    let vendor_l = cfg.graphics.webgl.unmasked_vendor.to_ascii_lowercase();
    if target_os == "macos" {
        if renderer_l.contains("direct3d") || renderer_l.contains("d3d11") || renderer_l.contains("d3d9") {
            add(
                "R03",
                Severity::Block,
                "graphics.webgl.unmasked_renderer",
                "macOS profile must never expose Direct3D/Windows GPU renderer".to_string(),
                "Switch to ANGLE Metal Renderer",
            );
        }
        if cfg.os_and_ua.arch == "arm" && !renderer_l.contains("apple") && !vendor_l.contains("apple") {
            add(
                "R03",
                Severity::Block,
                "graphics.webgl",
                "macOS ARM64 profile requires Apple Silicon Metal WebGL renderer".to_string(),
                "Use Apple M1/M2/M3 Metal renderer or switch arch to x86",
            );
        }
    }
    if target_os == "windows"
        && (renderer_l.contains("apple m") || renderer_l.contains("metal renderer") || vendor_l.contains("apple"))
    {
        add(
            "R03",
            Severity::Block,
            "graphics.webgl.unmasked_renderer",
            "Windows profile must never expose Apple Silicon / Metal renderer".to_string(),
            "Use NVIDIA / AMD / Intel Direct3D11 renderer",
        );
    }

    // R04: WebGL 与 WebGPU 生态对齐
    if cfg.graphics.webgpu.enabled {
        let gpu_v = cfg.graphics.webgpu.vendor.to_ascii_lowercase();
        if !gpu_v.is_empty() && !vendor_l.contains(&gpu_v) && !renderer_l.contains(&gpu_v) {
            add(
                "R04",
                Severity::Block,
                "graphics.webgpu.vendor",
                format!(
                    "WebGPU vendor({}) conflicts with WebGL({} / {})",
                    cfg.graphics.webgpu.vendor,
                    cfg.graphics.webgl.unmasked_vendor,
                    cfg.graphics.webgl.unmasked_renderer
                ),
                "Align WebGPU vendor and backend with WebGL",
            );
        }
        if target_os == "macos" && cfg.graphics.webgpu.limits_profile == "d3d12_desktop" {
            add("R04", Severity::Block, "graphics.webgpu.limits_profile", "macOS cannot use d3d12_desktop".to_string(), "Use apple_metal");
        }
        if target_os == "windows" && cfg.graphics.webgpu.limits_profile == "apple_metal" {
            add("R04", Severity::Block, "graphics.webgpu.limits_profile", "Windows cannot use apple_metal".to_string(), "Use d3d12_desktop");
        }
    }

    // R05: 硬件参数规范性
    const VALID_MEM: &[f64] = &[0.25, 0.5, 1.0, 2.0, 4.0, 8.0];
    if !VALID_MEM.iter().any(|&v| (v - cfg.hardware.device_memory).abs() < 1e-9) {
        add(
            "R05",
            Severity::Block,
            "hardware.device_memory",
            format!("device_memory={} violates W3C spec set {{0.25,0.5,1,2,4,8}}", cfg.hardware.device_memory),
            "Set device_memory to 4 or 8",
        );
    }
    if cfg.hardware.hardware_concurrency < 2 || cfg.hardware.hardware_concurrency > 32 {
        add(
            "R05",
            Severity::Block,
            "hardware.hardware_concurrency",
            format!("hardware_concurrency={} outside plausible desktop range [2,32]", cfg.hardware.hardware_concurrency),
            "Set between 4 and 16",
        );
    }
    if target_os == "macos" && cfg.hardware.max_touch_points != 0 {
        add("R05", Severity::Block, "hardware.max_touch_points", "macOS desktop max_touch_points must be 0".to_string(), "Set to 0");
    }

    // R06 & R07: 屏幕与窗口几何约束
    let sc = &cfg.screen;
    if sc.avail_width > sc.width
        || sc.avail_height > sc.height
        || sc.avail_left.saturating_add(sc.avail_width) > sc.width
        || sc.avail_top.saturating_add(sc.avail_height) > sc.height
    {
        add(
            "R06",
            Severity::Block,
            "screen",
            "screen avail dimensions or offsets exceed physical screen bounds".to_string(),
            "Ensure avail_left+avail_width<=width and avail_top+avail_height<=height",
        );
    }
    if sc.initial_window_width > sc.avail_width || sc.initial_window_height > sc.avail_height {
        add(
            "R06",
            Severity::Block,
            "screen.initial_window",
            format!(
                "initial window ({}x{}) exceeds avail area ({}x{})",
                sc.initial_window_width, sc.initial_window_height, sc.avail_width, sc.avail_height
            ),
            "Shrink initial window within avail_width x avail_height",
        );
    }
    if target_os == "macos"
        && ((sc.device_scale_factor - 1.25).abs() < 1e-6
            || (sc.device_scale_factor - 1.5).abs() < 1e-6
            || (sc.device_scale_factor - 1.75).abs() < 1e-6)
    {
        add(
            "R07",
            Severity::Warn,
            "screen.device_scale_factor",
            format!("macOS scale factor {} is atypical (Windows-like)", sc.device_scale_factor),
            "Prefer 2 (Retina) or 1 on macOS",
        );
    }

    // R08: 确定性 Seed 唯一性与 Worker/iframe 同步
    if !hex_seed_re().is_match(&cfg.fingerprint_seed) {
        add("R08", Severity::Block, "fingerprint_seed", "fingerprint_seed must be 16~64 hex chars".to_string(), "Regenerate seed");
    } else if let Some(seeds) = vctx.existing_seeds {
        if let Some(other) = seeds.get(&cfg.fingerprint_seed.to_ascii_lowercase()) {
            if other != &cfg.profile_id {
                add(
                    "R08",
                    Severity::Block,
                    "fingerprint_seed",
                    format!("fingerprint_seed duplicates existing profile {other}"),
                    "Regenerate unique fingerprint_seed",
                );
            }
        }
    }
    if cfg.graphics.canvas.mode == "farbling"
        && (!cfg.graphics.canvas.sync_workers || !cfg.graphics.canvas.sync_iframes)
    {
        add(
            "R08",
            Severity::Block,
            "graphics.canvas",
            "Canvas farbling requires sync_workers=true and sync_iframes=true".to_string(),
            "Enable both sync_workers and sync_iframes",
        );
    }

    // R09: 字体集与宿主机 CJK 防乱码策略
    let pack = cfg.fonts.target_os_font_pack.to_ascii_lowercase();
    if target_os == "macos" && !pack.starts_with("macos") {
        add("R09", Severity::Block, "fonts.target_os_font_pack", "macOS profile must use macos font pack".to_string(), "Set macos_sonoma / macos_sequoia");
    }
    if target_os == "windows" && !pack.starts_with("windows") {
        add("R09", Severity::Block, "fonts.target_os_font_pack", "Windows profile must use windows font pack".to_string(), "Set windows_10 / windows_11");
    }
    if !cfg.fonts.host_cjk_fallback_policy.enabled {
        add(
            "R09",
            Severity::Block,
            "fonts.host_cjk_fallback_policy.enabled",
            "Host CJK fallback policy must remain enabled to prevent CJK mojibake".to_string(),
            "Set enabled=true",
        );
    } else if !vctx.host_cjk_fonts.is_empty() {
        for req in vctx.host_cjk_fonts {
            if !cfg
                .fonts
                .host_cjk_fallback_policy
                .preserved_cjk_fonts
                .iter()
                .any(|f| f.eq_ignore_ascii_case(req))
            {
                add(
                    "R09",
                    Severity::Block,
                    "fonts.host_cjk_fallback_policy.preserved_cjk_fonts",
                    format!("Host ({}) missing required CJK fallback font {:?}", vctx.host_os, req),
                    "Preserve host OS CJK fallback fonts",
                );
                break;
            }
        }
    }

    // R10: 代理与零 MITM 约束
    let px = &cfg.network_and_proxy.proxy;
    if !px.tls_mitm_forbidden {
        add("R10", Severity::Block, "network_and_proxy.proxy.tls_mitm_forbidden", "TLS MITM is strictly forbidden".to_string(), "Set tls_mitm_forbidden=true");
    }
    if px.enabled {
        if px.host.trim().is_empty() || px.port == 0 {
            add("R10", Severity::Block, "network_and_proxy.proxy", "Proxy enabled but host/port is empty".to_string(), "Provide valid proxy host and port");
        }
        if !px.remote_dns {
            add("R10", Severity::Block, "network_and_proxy.proxy.remote_dns", "Proxy mode requires remote_dns=true".to_string(), "Enable remote_dns");
        }
        if (!px.username.is_empty() || !px.password.is_empty()) && !px.local_bridge_enabled {
            add("R10", Severity::Block, "network_and_proxy.proxy.local_bridge_enabled", "Authenticated proxy requires local_bridge_enabled=true".to_string(), "Enable local bridge");
        }
        if px.protocol.eq_ignore_ascii_case("ssh") {
            if !px.local_bridge_enabled {
                add("R10", Severity::Block, "network_and_proxy.proxy.local_bridge_enabled", "SSH proxy tunnel requires local_bridge_enabled=true".to_string(), "Enable local bridge");
            }
            if px.username.trim().is_empty() {
                add("R10", Severity::Block, "network_and_proxy.proxy.username", "SSH proxy requires a valid SSH username".to_string(), "Provide SSH username");
            }
        }
    }

    // R11: 出口 IP 与时区对齐
    let tz = cfg.network_and_proxy.locale_and_timezone.timezone.trim();
    if tz.is_empty() || !tz.contains('/') {
        add("R11", Severity::Block, "network_and_proxy.locale_and_timezone.timezone", format!("Invalid IANA timezone {:?}", tz), "Use e.g. America/Los_Angeles");
    }
    let cc = &cfg.network_and_proxy.ip_preflight.last_country_code;
    if !cc.is_empty()
        && !cfg.network_and_proxy.locale_and_timezone.auto_align_with_exit_ip
        && cfg.network_and_proxy.ip_preflight.block_on_mismatch
        && !tz_plausible_for_country(cc, tz)
    {
        add(
            "R11",
            Severity::Block,
            "network_and_proxy.locale_and_timezone.timezone",
            format!("Exit IP country ({cc}) conflicts with timezone ({tz})"),
            "Enable auto_align_with_exit_ip or align timezone to exit IP",
        );
    }

    // R12: Windows 跨平台时区 ICU 强制接管
    if vctx.host_os == "windows" {
        let enf = cfg.network_and_proxy.locale_and_timezone.timezone_enforcement.as_str();
        if enf != "env_and_icu_flag" && enf != "icu_flag_only" {
            add("R12", Severity::Block, "network_and_proxy.locale_and_timezone.timezone_enforcement", "Windows requires --timezone / ICU override".to_string(), "Set env_and_icu_flag");
        }
    }

    // R13: WebRTC 防泄漏
    if px.enabled {
        let pol = cfg.network_and_proxy.webrtc.policy.as_str();
        if pol != "disable_non_proxied_udp" && pol != "proxy_only" {
            add("R13", Severity::Block, "network_and_proxy.webrtc.policy", "Proxy mode requires disable_non_proxied_udp or proxy_only".to_string(), "Set disable_non_proxied_udp");
        }
        if cfg.network_and_proxy.webrtc.replace_ice_candidate_ip
            && !cfg.network_and_proxy.ip_preflight.last_exit_ip.is_empty()
            && !cfg.network_and_proxy.webrtc.spoofed_public_ip.is_empty()
            && cfg.network_and_proxy.webrtc.spoofed_public_ip != cfg.network_and_proxy.ip_preflight.last_exit_ip
        {
            add(
                "R13",
                Severity::Block,
                "network_and_proxy.webrtc.spoofed_public_ip",
                "WebRTC spoofed_public_ip does not match latest exit IP".to_string(),
                "Sync spoofed_public_ip via preflight",
            );
        }
    }

    // R14: 自动化纯净隔离
    if !cfg.automation.enabled {
        for arg in vctx.launch_args {
            let l = arg.to_ascii_lowercase();
            if l.starts_with("--remote-debugging-port")
                || l.starts_with("--remote-debugging-pipe")
                || l.starts_with("--enable-automation")
            {
                add(
                    "R14",
                    Severity::Block,
                    "automation.enabled",
                    format!("Manual mode forbids debugging/automation flag: {arg}"),
                    "Remove debugging flags",
                );
            }
        }
    } else {
        if cfg.automation.cdp_bind_host != "127.0.0.1" {
            add("R14", Severity::Block, "automation.cdp_bind_host", "CDP host must be 127.0.0.1".to_string(), "Set 127.0.0.1");
        }
        if !matches!(cfg.automation.engine.as_str(), "patchright" | "nodriver" | "zendriver") {
            add("R14", Severity::Block, "automation.engine", format!("Unsupported automation engine {:?}", cfg.automation.engine), "Choose patchright / nodriver / zendriver");
        }
    }

    // R15: 扩展防探测
    let has_ext = cfg.extension_preset.builtin_translate.enabled
        || cfg.extension_preset.extra_extensions.iter().any(|e| e.enabled);
    if has_ext {
        if !cfg.extension_preset.anti_detection.block_web_extension_resource_probe {
            add("R15", Severity::Block, "extension_preset.anti_detection.block_web_extension_resource_probe", "Mounted extensions require blocking chrome-extension:// web probes".to_string(), "Set true");
        }
        if !cfg.extension_preset.anti_detection.suppress_dev_mode_banner {
            add("R15", Severity::Warn, "extension_preset.anti_detection.suppress_dev_mode_banner", "Recommend suppressing developer mode extension banner".to_string(), "Set true");
        }
    }

    // R16: 语料常见度阈值
    let score = cfg.fingerprint_source.commonness_score;
    if score < 0.15 {
        add("R16", Severity::Block, "fingerprint_source.commonness_score", format!("Commonness score too low ({score:.2} < 0.15)"), "Use Preset Pool or BrowserForge");
    } else if score < 0.35 {
        add("R16", Severity::Warn, "fingerprint_source.commonness_score", format!("Commonness score is relatively low ({score:.2} < 0.35)"), "Prefer real device presets >= 0.70");
    }

    report
}

fn tz_plausible_for_country(country_code: &str, tz: &str) -> bool {
    match country_code.trim().to_ascii_uppercase().as_str() {
        "US" | "CA" => tz.starts_with("America/") || tz == "Pacific/Honolulu",
        "GB" | "UK" | "DE" | "FR" | "NL" | "ES" | "IT" | "PL" | "SE" | "CH" => tz.starts_with("Europe/"),
        "JP" => tz == "Asia/Tokyo",
        "KR" => tz == "Asia/Seoul",
        "SG" => tz == "Asia/Singapore",
        "HK" => tz == "Asia/Hong_Kong",
        "TW" => tz == "Asia/Taipei",
        "CN" => tz == "Asia/Shanghai" || tz == "Asia/Urumqi",
        "AU" => tz.starts_with("Australia/"),
        "BR" => tz.starts_with("America/"),
        _ => true,
    }
}
