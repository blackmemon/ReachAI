#!/usr/bin/env python3
"""Headless Playwright: sign in as the demo user and screenshot the app (canvas app, so navigation is by click).
Usage: python scripts/shoot_app.py OUT.png [W H] [x,y ...]   clicks the given points in order, then saves OUT.png
Env: SHOT_DARK=1 for dark mode is not automated; toggle with the top-bar button by clicking."""
import sys, json
from playwright.sync_api import sync_playwright
import os, re
def demo_login():
    """Demo login comes from docs/design-map.md (line starting 'demo user (local only):') or DEMO_EMAIL / DEMO_PASSWORD."""
    if os.environ.get("DEMO_PASSWORD"):
        return os.environ.get("DEMO_EMAIL", "demo@example.com"), os.environ["DEMO_PASSWORD"]
    md = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "design-map.md")
    m = re.search(r"demo user \(local only\): `([^`]+)` / `([^`]+)`", open(md, encoding="utf-8").read())
    if not m:
        raise SystemExit("demo login not found in docs/design-map.md")
    return m.group(1), m.group(2)

out = sys.argv[1]
w, h = (int(sys.argv[2]), int(sys.argv[3])) if len(sys.argv) > 3 and sys.argv[2].isdigit() else (1440, 900)
rest = sys.argv[4:] if len(sys.argv) > 3 and sys.argv[2].isdigit() else sys.argv[2:]
with sync_playwright() as p:
    b = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
    ctx = b.new_context(viewport={"width": w, "height": h})
    page = ctx.new_page()
    r = ctx.request.post("http://127.0.0.1:8080/api/auth/login", data=dict(zip(("email", "password"), demo_login())))
    assert r.ok, r.text()
    page.goto("http://127.0.0.1:8080/app/")
    page.wait_for_timeout(5000)
    for pt in rest:
        if pt.startswith("wait"):
            page.wait_for_timeout(int(pt[4:] or 800)); continue
        if pt.startswith("scroll:"):
            page.mouse.move(130, 500); page.mouse.wheel(0, int(pt[7:])); page.wait_for_timeout(500); continue
        if pt.startswith("type:"):
            page.keyboard.type(pt[5:]); continue
        x, y = map(float, pt.split(","))
        page.mouse.click(x, y)
        page.wait_for_timeout(900)
    page.screenshot(path=out)
    b.close()
