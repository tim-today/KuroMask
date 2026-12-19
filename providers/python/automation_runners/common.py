#!/usr/bin/env python3
"""
KuroMask L2 自动化引擎公共协议模块。
所有 runner 仅连接到 KuroMask 显式开启 automation.enabled=true 后暴露的 127.0.0.1 CDP 端口。
"""

import argparse
import json
import sys

STEALTH_PROBE_JS = r"""
(() => {
  const glCanvas = document.createElement('canvas');
  const gl = glCanvas.getContext('webgl') || glCanvas.getContext('experimental-webgl');
  let webglVendor = null;
  let webglRenderer = null;
  if (gl) {
    const ext = gl.getExtension('WEBGL_debug_renderer_info');
    if (ext) {
      webglVendor = gl.getParameter(ext.UNMASKED_VENDOR_WEBGL);
      webglRenderer = gl.getParameter(ext.UNMASKED_RENDERER_WEBGL);
    }
  }
  return {
    href: location.href,
    title: document.title,
    webdriver: navigator.webdriver,
    userAgent: navigator.userAgent,
    platform: navigator.platform,
    languages: navigator.languages,
    hardwareConcurrency: navigator.hardwareConcurrency,
    deviceMemory: navigator.deviceMemory,
    timezone: Intl.DateTimeFormat().resolvedOptions().timeZone,
    screen: {
      width: screen.width,
      height: screen.height,
      availWidth: screen.availWidth,
      availHeight: screen.availHeight,
      devicePixelRatio: window.devicePixelRatio
    },
    webgl: { vendor: webglVendor, renderer: webglRenderer }
  };
})()
"""


def parse_runner_args(engine_name: str):
    parser = argparse.ArgumentParser(description=f"KuroMask {engine_name} runner")
    parser.add_argument("--profile-id", required=True)
    parser.add_argument("--cdp-host", default="127.0.0.1")
    parser.add_argument("--cdp-port", type=int, required=True)
    parser.add_argument("--cdp-url", required=True)
    parser.add_argument("--action", default="probe_stealth", choices=["probe_stealth", "open_url"])
    parser.add_argument("--url", default="about:blank")
    return parser.parse_args()


def emit_json(payload: dict):
    sys.stdout.write(json.dumps(payload, ensure_ascii=False))
    sys.stdout.flush()
