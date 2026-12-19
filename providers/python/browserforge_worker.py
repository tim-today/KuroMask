#!/usr/bin/env python3
"""
KuroMask BrowserForge Fingerprint Provider Worker.
- 优先调用已安装的 `browserforge.fingerprints.FingerprintGenerator` 按真实流量联合概率分布生成。
- 若本机尚未安装 browserforge 且传入 `--allow-joint-fallback`，则使用基于真实桌面流量联合分布的采样器回退，
  保证 OS / Client Hints / GPU / Screen / Hardware / Fonts 严格自洽。

依赖安装建议（国内镜像）:
  pip install -i https://pypi.tuna.tsinghua.edu.cn/simple browserforge
"""

import argparse
import json
import random
import re
import sys


JOINT_PROFILES = {
    "macos": [
        {
            "weight": 0.45,
            "commonness": 0.91,
            "os_version": "14.6.1",
            "arch": "arm",
            "browser_version": "131.0.6778.140",
            "cores": [8, 10, 12],
            "mem": 8,
            "screen": (1440, 900, 847, 25, 30, 2),
            "webgl_vendor": "Google Inc. (Apple)",
            "webgl_renderer": "ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified Version)",
            "webgpu_vendor": "apple",
            "webgpu_arch": "metal-3",
            "font_pack": "macos_sonoma",
        },
        {
            "weight": 0.35,
            "commonness": 0.87,
            "os_version": "15.1.0",
            "arch": "arm",
            "browser_version": "131.0.6778.140",
            "cores": [8, 10, 14],
            "mem": 8,
            "screen": (1512, 982, 916, 38, 30, 2),
            "webgl_vendor": "Google Inc. (Apple)",
            "webgl_renderer": "ANGLE (Apple, ANGLE Metal Renderer: Apple M3 Pro, Unspecified Version)",
            "webgpu_vendor": "apple",
            "webgpu_arch": "metal-3",
            "font_pack": "macos_sequoia",
        },
        {
            "weight": 0.20,
            "commonness": 0.74,
            "os_version": "14.5.0",
            "arch": "x86",
            "browser_version": "131.0.6778.140",
            "cores": [8, 12, 16],
            "mem": 8,
            "screen": (1680, 1050, 995, 25, 24, 2),
            "webgl_vendor": "Google Inc. (AMD)",
            "webgl_renderer": "ANGLE (AMD, ANGLE Metal Renderer: AMD Radeon Pro 5500M, Unspecified Version)",
            "webgpu_vendor": "amd",
            "webgpu_arch": "metal-2",
            "font_pack": "macos_sonoma",
        },
    ],
    "windows": [
        {
            "weight": 0.45,
            "commonness": 0.93,
            "os_version": "15.0.0",
            "arch": "x86",
            "browser_version": "131.0.6778.140",
            "cores": [8, 12, 16],
            "mem": 8,
            "screen": (1920, 1080, 1032, 0, 24, 1),
            "webgl_vendor": "Google Inc. (NVIDIA)",
            "webgl_renderer": "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 (0x00002504) Direct3D11 vs_5_0 ps_5_0, D3D11)",
            "webgpu_vendor": "nvidia",
            "webgpu_arch": "ampere",
            "font_pack": "windows_11",
        },
        {
            "weight": 0.35,
            "commonness": 0.89,
            "os_version": "10.0.0",
            "arch": "x86",
            "browser_version": "131.0.6778.140",
            "cores": [4, 6, 8],
            "mem": 8,
            "screen": (1920, 1080, 1040, 0, 24, 1.25),
            "webgl_vendor": "Google Inc. (Intel)",
            "webgl_renderer": "ANGLE (Intel, Intel(R) UHD Graphics 630 (0x00003E92) Direct3D11 vs_5_0 ps_5_0, D3D11)",
            "webgpu_vendor": "intel",
            "webgpu_arch": "gen-9",
            "font_pack": "windows_10",
        },
        {
            "weight": 0.20,
            "commonness": 0.82,
            "os_version": "15.0.0",
            "arch": "x86",
            "browser_version": "131.0.6778.140",
            "cores": [12, 16],
            "mem": 8,
            "screen": (2560, 1440, 1392, 0, 24, 1.25),
            "webgl_vendor": "Google Inc. (AMD)",
            "webgl_renderer": "ANGLE (AMD, AMD Radeon RX 6700 XT (0x000073DF) Direct3D11 vs_5_0 ps_5_0, D3D11)",
            "webgpu_vendor": "amd",
            "webgpu_arch": "rdna-2",
            "font_pack": "windows_11",
        },
    ],
}

STD_WEBGL_EXTENSIONS = [
    "ANGLE_instanced_arrays",
    "EXT_blend_minmax",
    "EXT_color_buffer_half_float",
    "EXT_float_blend",
    "EXT_frag_depth",
    "EXT_shader_texture_lod",
    "EXT_texture_compression_bptc",
    "EXT_texture_compression_rgtc",
    "EXT_texture_filter_anisotropic",
    "OES_element_index_uint",
    "OES_standard_derivatives",
    "OES_texture_float",
    "OES_texture_float_linear",
    "OES_vertex_array_object",
    "WEBGL_color_buffer_float",
    "WEBGL_compressed_texture_s3tc",
    "WEBGL_debug_renderer_info",
    "WEBGL_depth_texture",
    "WEBGL_lose_context",
]

MAC_FONTS = [
    "SF Pro Text", "SF Pro Display", "Helvetica Neue", "Helvetica", "Arial",
    "Times New Roman", "Courier New", "Menlo", "Monaco", "Georgia", "Verdana", "Apple Color Emoji",
]
WIN_FONTS = [
    "Segoe UI", "Arial", "Calibri", "Cambria", "Consolas", "Courier New",
    "Georgia", "Tahoma", "Times New Roman", "Trebuchet MS", "Verdana", "Segoe UI Emoji",
]


def build_from_browserforge(target_os: str) -> dict:
    from browserforge.fingerprints import FingerprintGenerator  # type: ignore

    os_map = {"macos": "macos", "windows": "windows", "linux": "linux"}
    bf_os = os_map.get(target_os, random.choice(["macos", "windows"]))
    gen = FingerprintGenerator(browser="chrome", os=bf_os, device="desktop")
    fp = gen.generate()

    ua = fp.navigator.userAgent
    m = re.search(r"Chrome/(\d+)\.(\d+)\.(\d+)\.(\d+)", ua)
    major = m.group(1) if m else "131"
    full_ver = f"{major}.0.6778.140" if not m else m.group(0).split("/", 1)[1]
    if full_ver.endswith(".0.0.0"):
        full_ver = f"{major}.0.6778.140"

    is_mac = bf_os == "macos"
    nav_plat = "MacIntel" if is_mac else "Win32"
    ch_plat = "macOS" if is_mac else "Windows"
    plat_ver = "14.6.1" if is_mac else "15.0.0"

    scr = fp.screen
    w = max(1280, int(getattr(scr, "width", 1920) or 1920))
    h = max(720, int(getattr(scr, "height", 1080) or 1080))
    aleft = 0
    atop = 25 if is_mac else 0
    aw = min(w - aleft, max(1024, int(getattr(scr, "availWidth", w) or w)))
    ah = min(h - atop, max(640, int(getattr(scr, "availHeight", h - 48) or (h - 48))))
    win_w = min(aw, max(800, aw - 120))
    win_h = min(ah, max(600, ah - 60))

    vendor = getattr(fp.videoCard, "vendor", None) or ("Google Inc. (Apple)" if is_mac else "Google Inc. (NVIDIA)")
    renderer = getattr(fp.videoCard, "renderer", None) or (
        "ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified Version)"
        if is_mac
        else "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 (0x00002504) Direct3D11 vs_5_0 ps_5_0, D3D11)"
    )
    rl = renderer.lower()
    # 剔除 SwiftShader 软渲染器（强无头/自动化特征）及跨 OS 驱动污染
    if "swiftshader" in rl or "llvmpipe" in rl or "mesa" in rl:
        if is_mac:
            vendor = "Google Inc. (Apple)"
            renderer = "ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified Version)"
        else:
            vendor = "Google Inc. (NVIDIA)"
            renderer = "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 (0x00002504) Direct3D11 vs_5_0 ps_5_0, D3D11)"
        rl = renderer.lower()

    if is_mac and ("direct3d" in rl or "d3d11" in rl or "d3d9" in rl or "nvidia" in rl):
        vendor = "Google Inc. (Apple)"
        renderer = "ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified Version)"
        rl = renderer.lower()
    if not is_mac and ("apple" in rl or "metal" in rl):
        vendor = "Google Inc. (NVIDIA)"
        renderer = "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 (0x00002504) Direct3D11 vs_5_0 ps_5_0, D3D11)"
        rl = renderer.lower()

    # 按最终 WebGL 渲染器反向对齐 CPU 架构与 WebGPU 厂商，确保 R03/R04 100% 自洽
    if is_mac:
        if "apple" in rl or "apple" in vendor.lower():
            arch = "arm"
            webgpu_vendor, webgpu_arch = "apple", "metal-3"
        elif "amd" in rl or "radeon" in rl:
            arch = "x86"
            webgpu_vendor, webgpu_arch = "amd", "metal-2"
        else:
            arch = "x86"
            webgpu_vendor, webgpu_arch = "intel", "metal-2"
    else:
        arch = "x86"
        if "nvidia" in rl or "geforce" in rl:
            webgpu_vendor, webgpu_arch = "nvidia", "ampere"
        elif "amd" in rl or "radeon" in rl:
            webgpu_vendor, webgpu_arch = "amd", "rdna-2"
        elif "intel" in rl:
            webgpu_vendor, webgpu_arch = "intel", "gen-9"
        else:
            vendor = "Google Inc. (Intel)"
            renderer = "ANGLE (Intel, Intel(R) UHD Graphics 630 (0x00003E92) Direct3D11 vs_5_0 ps_5_0, D3D11)"
            webgpu_vendor, webgpu_arch = "intel", "gen-9"

    cores = int(getattr(fp.navigator, "hardwareConcurrency", 8) or 8)
    cores = min(32, max(4, cores))
    mem = float(getattr(fp.navigator, "deviceMemory", 8) or 8)
    if mem not in (0.25, 0.5, 1, 2, 4, 8):
        mem = 8

    return assemble_payload(
        provider="browserforge",
        gen_version="browserforge-live",
        commonness=0.85,
        target_os=bf_os,
        os_version=plat_ver,
        arch=arch,
        browser_version=full_ver,
        major=major,
        ua=ua,
        nav_plat=nav_plat,
        ch_plat=ch_plat,
        cores=cores,
        mem=mem,
        screen=(w, h, aw, ah, aleft, atop, 30 if is_mac else 24, 2 if is_mac else 1, win_w, win_h),
        webgl_vendor=vendor,
        webgl_renderer=renderer,
        webgpu_vendor=webgpu_vendor,
        webgpu_arch=webgpu_arch,
        font_pack="macos_sonoma" if is_mac else "windows_11",
    )


def build_joint_fallback(target_os: str, provider_name: str = "browserforge") -> dict:
    chosen_os = target_os if target_os in JOINT_PROFILES else random.choice(["macos", "windows"])
    pool = JOINT_PROFILES[chosen_os]
    weights = [p["weight"] for p in pool]
    item = random.choices(pool, weights=weights, k=1)[0]

    w, h, ah, atop, cdepth, dpr = item["screen"]
    win_w = min(w, random.choice([1280, 1366, max(1024, w - 120)]))
    win_h = min(ah, random.choice([780, 820, max(640, ah - 40)]))
    major = item["browser_version"].split(".")[0]
    is_mac = chosen_os == "macos"
    ua = (
        f"Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{major}.0.0.0 Safari/537.36"
        if is_mac
        else f"Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{major}.0.0.0 Safari/537.36"
    )

    return assemble_payload(
        provider=provider_name,
        gen_version=f"{provider_name}-joint-fallback-v1.0",
        commonness=item["commonness"],
        target_os=chosen_os,
        os_version=item["os_version"],
        arch=item["arch"],
        browser_version=item["browser_version"],
        major=major,
        ua=ua,
        nav_plat="MacIntel" if is_mac else "Win32",
        ch_plat="macOS" if is_mac else "Windows",
        cores=random.choice(item["cores"]),
        mem=item["mem"],
        screen=(w, h, w, ah, 0, atop, cdepth, dpr, win_w, win_h),
        webgl_vendor=item["webgl_vendor"],
        webgl_renderer=item["webgl_renderer"],
        webgpu_vendor=item["webgpu_vendor"],
        webgpu_arch=item["webgpu_arch"],
        font_pack=item["font_pack"],
    )


def assemble_payload(
    provider, gen_version, commonness, target_os, os_version, arch, browser_version, major,
    ua, nav_plat, ch_plat, cores, mem, screen, webgl_vendor, webgl_renderer,
    webgpu_vendor, webgpu_arch, font_pack
) -> dict:
    w, h, aw, ah, aleft, atop, cdepth, dpr, win_w, win_h = screen
    is_mac = target_os == "macos"
    return {
        "provider": provider,
        "generator_version": gen_version,
        "commonness_score": commonness,
        "os_and_ua": {
            "target_os": target_os,
            "os_version": os_version,
            "arch": arch,
            "bitness": "64",
            "browser_version": browser_version,
            "user_agent": ua,
            "navigator_platform": nav_plat,
            "client_hints": {
                "brands": [
                    {"brand": "Google Chrome", "version": major},
                    {"brand": "Chromium", "version": major},
                    {"brand": "Not_A Brand", "version": "24"},
                ],
                "full_version_list": [
                    {"brand": "Google Chrome", "version": browser_version},
                    {"brand": "Chromium", "version": browser_version},
                    {"brand": "Not_A Brand", "version": "24.0.0.0"},
                ],
                "mobile": False,
                "model": "",
                "platform": ch_plat,
                "platform_version": os_version,
                "architecture": arch,
                "bitness": "64",
                "wow64": False,
                "form_factors": ["Desktop"],
            },
        },
        "hardware": {
            "hardware_concurrency": cores,
            "device_memory": mem,
            "max_touch_points": 0,
        },
        "screen": {
            "width": w,
            "height": h,
            "avail_width": aw,
            "avail_height": ah,
            "avail_left": aleft,
            "avail_top": atop,
            "color_depth": cdepth,
            "pixel_depth": cdepth,
            "device_scale_factor": dpr,
            "initial_window_width": win_w,
            "initial_window_height": win_h,
        },
        "graphics": {
            "canvas": {
                "mode": "farbling",
                "lsb_noise_amplitude": 1,
                "sync_workers": True,
                "sync_iframes": True,
                "apis": ["toDataURL", "toBlob", "getImageData", "offscreenCanvas"],
            },
            "webgl": {
                "mode": "spoof",
                "unmasked_vendor": webgl_vendor,
                "unmasked_renderer": webgl_renderer,
                "version": "WebGL 1.0 (OpenGL ES 2.0 Chromium)",
                "shading_language_version": "WebGL GLSL ES 1.0 (OpenGL ES GLSL ES 1.0 Chromium)",
                "extensions": STD_WEBGL_EXTENSIONS,
                "max_texture_size": 16384,
                "read_pixels_farbling": True,
            },
            "webgpu": {
                "enabled": True,
                "vendor": webgpu_vendor,
                "architecture": webgpu_arch,
                "device": "",
                "description": "",
                "limits_profile": "apple_metal" if is_mac else "d3d12_desktop",
            },
        },
        "audio": {
            "mode": "farbling",
            "sample_rate": 48000,
            "channel_count": 2,
            "noise_epsilon": 1e-6,
        },
        "fonts": {
            "mode": "os_allowlist_farbling",
            "target_os_font_pack": font_pack,
            "allowed_fonts": MAC_FONTS if is_mac else WIN_FONTS,
            "text_metrics_subpixel_jitter": 0.005 if is_mac else 0.004,
        },
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--allow-joint-fallback", action="store_true")
    args = parser.parse_args()

    raw_in = sys.stdin.read().strip()
    req = json.loads(raw_in) if raw_in else {}
    target_os = (req.get("target_os") or "").lower().strip()

    try:
        out = build_from_browserforge(target_os)
    except ImportError:
        if not args.allow_joint_fallback:
            sys.stderr.write(
                "browserforge 未安装，请执行: pip install -i https://pypi.tuna.tsinghua.edu.cn/simple browserforge\n"
            )
            sys.exit(2)
        out = build_joint_fallback(target_os, provider_name="browserforge")

    sys.stdout.write(json.dumps(out, ensure_ascii=False))


if __name__ == "__main__":
    main()
