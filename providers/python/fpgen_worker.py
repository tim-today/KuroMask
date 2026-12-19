#!/usr/bin/env python3
"""
KuroMask fpgen Fingerprint Provider Worker.
- 优先调用本机 `fpgen` CLI（通过环境变量 KUROMASK_FPGEN_BIN 指定或 PATH 中探测）并标准化为 KuroMask Schema。
- 若本机未安装 fpgen 且传入 `--allow-joint-fallback`，则回退至内置联合概率分布采样器。
"""

import argparse
import json
import os
import shutil
import subprocess
import sys

from browserforge_worker import build_joint_fallback


def generate_via_fpgen_cli(target_os: str) -> dict:
    fpgen_bin = os.environ.get("KUROMASK_FPGEN_BIN") or shutil.which("fpgen")
    if not fpgen_bin:
        raise FileNotFoundError("fpgen binary not found")

    cmd = [fpgen_bin, "--json"]
    if target_os:
        cmd.extend(["--os", target_os])
    proc = subprocess.run(cmd, capture_output=True, text=True, timeout=10, check=True)
    raw = json.loads(proc.stdout)

    # 将 fpgen 原始字段映射到 KuroMask 标准载荷，缺失项使用同 OS 一致默认补齐
    base = build_joint_fallback(target_os or raw.get("os", ""), provider_name="fpgen")
    base["generator_version"] = raw.get("version", "fpgen-cli")
    if "user_agent" in raw:
        base["os_and_ua"]["user_agent"] = raw["user_agent"]
    if "hardware_concurrency" in raw:
        base["hardware"]["hardware_concurrency"] = int(raw["hardware_concurrency"])
    if "webgl_vendor" in raw and "webgl_renderer" in raw:
        base["graphics"]["webgl"]["unmasked_vendor"] = raw["webgl_vendor"]
        base["graphics"]["webgl"]["unmasked_renderer"] = raw["webgl_renderer"]
    return base


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--allow-joint-fallback", action="store_true")
    args = parser.parse_args()

    raw_in = sys.stdin.read().strip()
    req = json.loads(raw_in) if raw_in else {}
    target_os = (req.get("target_os") or "").lower().strip()

    try:
        out = generate_via_fpgen_cli(target_os)
    except (FileNotFoundError, subprocess.SubprocessError, ValueError):
        if not args.allow_joint_fallback:
            sys.stderr.write("fpgen 未安装或不可执行，请设置 KUROMASK_FPGEN_BIN 或开启本地 HTTP API\n")
            sys.exit(2)
        out = build_joint_fallback(target_os, provider_name="fpgen")

    sys.stdout.write(json.dumps(out, ensure_ascii=False))


if __name__ == "__main__":
    main()
