#!/usr/bin/env python3
"""
KuroMask L2 自动化引擎封装：Patchright
安装（国内镜像）：
  pip install -i https://pypi.tuna.tsinghua.edu.cn/simple patchright
"""

import asyncio
import sys
from common import STEALTH_PROBE_JS, emit_json, parse_runner_args


async def run():
    args = parse_runner_args("patchright")
    try:
        from patchright.async_api import async_playwright  # type: ignore
    except ImportError:
        sys.stderr.write(
            "patchright 未安装，请执行: pip install -i https://pypi.tuna.tsinghua.edu.cn/simple patchright\n"
        )
        sys.exit(2)

    async with async_playwright() as p:
        browser = await p.chromium.connect_over_cdp(args.cdp_url)
        context = browser.contexts[0] if browser.contexts else await browser.new_context()
        page = context.pages[0] if context.pages else await context.new_page()

        if args.url and args.url != "about:blank":
            await page.goto(args.url, wait_until="domcontentloaded", timeout=25000)

        if args.action == "probe_stealth":
            probe = await page.evaluate(STEALTH_PROBE_JS)
            emit_json({"engine": "patchright", "profile_id": args.profile_id, "probe": probe})
        else:
            emit_json({
                "engine": "patchright",
                "profile_id": args.profile_id,
                "url": page.url,
                "title": await page.title(),
            })


if __name__ == "__main__":
    asyncio.run(run())
