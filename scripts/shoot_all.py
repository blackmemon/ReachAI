#!/usr/bin/env python3
"""Screenshot every sidebar page of the app (demo user, 1440x900 by default) into docs/design-referrence/shots/app-<name>.png.
Usage: python scripts/shoot_all.py [W H] [name ...]"""
import sys, os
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

args = sys.argv[1:]
w, h = (int(args[0]), int(args[1])) if len(args) >= 2 and args[0].isdigit() else (1440, 900)
only = args[2:] if len(args) >= 2 and args[0].isdigit() else args
suffix = "" if w == 1440 else f"-{w}"
OUT = os.path.join(os.path.dirname(__file__), "..", "docs", "design-referrence", "shots")
# (name, y when sidebar scrolled to top, extra wheel)
PAGES = [("dashboard", 124, 0), ("tasks", 162, 0), ("people", 230, 0), ("companies", 268, 0), ("lists", 306, 0), ("enrichment", 344, 0),
         ("emails", 412, 0), ("templates", 450, 0), ("sequences", 488, 0), ("domains", 526, 0), ("calls", 564, 0),
         ("conversations", 633, 0), ("meetings", 671, 0), ("contracts", 709, 0), ("followups", 747, 0), ("research", 815, 0)]
# below the fold: scroll sidebar to the bottom, then y positions measured from the bottom screenshot
BOTTOM = [("campaigns", None), ("schedule", None), ("reports", None), ("settings", None), ("help", None)]
with sync_playwright() as p:
    b = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
    ctx = b.new_context(viewport={"width": w, "height": h})
    page = ctx.new_page()
    r = ctx.request.post("http://127.0.0.1:8080/api/auth/login", data=dict(zip(("email", "password"), demo_login())))
    assert r.ok
    page.goto("http://127.0.0.1:8080/app/")
    page.wait_for_timeout(5000)
    for name, y, _ in PAGES:
        if only and name not in only:
            continue
        page.mouse.move(130, 400); page.mouse.wheel(0, -3000); page.wait_for_timeout(300)
        page.mouse.click(130, y); page.wait_for_timeout(1800)
        page.screenshot(path=os.path.join(OUT, f"app-{name}{suffix}.png"))
    b.close()
