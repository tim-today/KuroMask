#!/usr/bin/env python3
"""
KuroMask L2 自动化引擎封装：Zendriver
安装（国内镜像）：
  pip install -i https://pypi.tuna.tsinghua.edu.cn/simple zendriver
"""

import asyncio
import sys
from common import STEALTH_PROBE_JS, emit_json, parse_runner_args


async def run():
    args = parse_runner_args("zendriver")
    try:
        import zendriver as zd  # type: ignore
    except ImportError:
        sys.stderr.write(
            "zendriver 未安装，请执行: pip install -i https://pypi.tuna.tsinghua.edu.cn/simple zendriver\n"
        )
        sys.exit(2)

    # 附着到 KuroMask 已启动的 127.0.0.1 CDP 实例
    browser = await zd.start(host=args.cdp_host, port=args.cdp_port)
    tab = await browser.get(args.url or "about:blank")
    await tab.sleep(0.5)

    if args.action == "probe_stealth":
        probe = await tab.evaluate(STEALTH_PROBE_JS)
        emit_json({"engine": "zendriver", "profile_id": args.profile_id, "probe": probe})
    else:
        title = await tab.evaluate("document.title")
        href = await tab.evaluate("location.href")
        emit_json({
            "engine": "zendriver",
            "profile_id": args.profile_id,
            "url": href,
            "title": title,
        })


if __name__ == "__main__":
    asyncio.run(run())
