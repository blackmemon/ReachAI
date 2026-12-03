#!/usr/bin/env python3
"""Browser checks for input behaviour (clipboard, Tab, Show/Hide). Canvas app: results are read from screenshots
and from the system clipboard. Usage: python scripts/test_input.py STEP OUT.png  (see the steps below)"""
import sys, os, re
def demo_login():
    md = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "design-map.md")
    m = re.search(r"demo user \(local only\): `([^`]+)` / `([^`]+)`", open(md, encoding="utf-8").read())
    return m.group(1), m.group(2)
from playwright.sync_api import sync_playwright

BASE = os.environ.get("BASE", "http://127.0.0.1:8080")

def run(steps, out, path="/", viewport=(1440, 900), login=False, grant=True):
    with sync_playwright() as p:
        b = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
        ctx = b.new_context(viewport={"width": viewport[0], "height": viewport[1]})
        if grant:
            ctx.grant_permissions(["clipboard-read", "clipboard-write"], origin=BASE)
        if login:
            e, pw = demo_login()
            assert ctx.request.post(BASE + "/api/auth/login", data={"email": e, "password": pw}).ok
        page = ctx.new_page()
        logs = []
        page.on("console", lambda m: logs.append(m.text) if m.type in ("error", "warning") else None)
        page.goto(BASE + path); page.wait_for_timeout(5000)
        res = steps(page)
        page.screenshot(path=out)
        for l in logs[:5]: print("console:", l[:200])
        b.close()
        return res
