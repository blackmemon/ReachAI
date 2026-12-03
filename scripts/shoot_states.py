#!/usr/bin/env python3
"""App screenshots of the Batch 3 states (to compare with scripts/shoot_ref_set.py): shots/app-<name>-<dark|light>-<w>.png
Usage: python scripts/shoot_states.py [W H] [name ...]   (default 1440x900, 768x1024 and 390x844 when no size is given)"""
import sys, os, re
from playwright.sync_api import sync_playwright
HERE = os.path.dirname(os.path.abspath(__file__)); S = os.path.join(HERE, "..", "docs", "design-referrence", "shots")
md = open(os.path.join(HERE, "..", "docs", "design-map.md"), encoding="utf-8").read()
EMAIL, PW = re.search(r"demo user \(local only\): `([^`]+)` / `([^`]+)`", md).groups()
args = sys.argv[1:]
sizes = [(int(args[0]), int(args[1]))] if len(args) >= 2 and args[0].isdigit() else [(1440, 900), (768, 1024), (390, 844)]
only = args[2:] if len(args) >= 2 and args[0].isdigit() else args
# name: (sidebar y at top, or None, sidebar y when scrolled to bottom, clicks after opening at 1440)
STATES = {
    "contracts-list": (709, None, []),
    "contracts-detail": (709, None, [(357, 538)]),
    "contracts-milestones": (709, None, [(357, 538), (408, 320)]),
    "contracts-diary": (709, None, [(357, 538), (502, 320)]),
    "contracts-payments": (709, None, [(357, 538), (592, 320)]),
    "contracts-feedback": (709, None, [(357, 538), (680, 320)]),
    "contracts-activity": (709, None, [(357, 538), (761, 320)]),
    "campaigns": (None, 632, []), "schedule": (None, 670, []), "reports": (None, 739, []),
    "research": (None, 564, []), "research-competitors": (None, 564, [(406, 178)]), "research-data": (None, 564, [(520, 178)]),
}
with sync_playwright() as p:
    b = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
    for (w, h) in sizes:
        narrow = w <= 1000
        for mode in ("dark", "light"):
            ctx = b.new_context(viewport={"width": w, "height": h})
            assert ctx.request.post("http://127.0.0.1:8080/api/auth/login", data={"email": EMAIL, "password": PW}).ok
            page = ctx.new_page()
            for name, (ytop, ybot, clicks) in STATES.items():
                if only and name not in only: continue
                if narrow and clicks and name.startswith("contracts-") and name != "contracts-list":
                    continue   # row positions differ on a narrow screen: not captured
                page.goto("http://127.0.0.1:8080/app/"); page.wait_for_timeout(3500)
                if mode == "light":
                    page.mouse.click(1306 if not narrow else w - 84, 31) if not narrow else None; page.wait_for_timeout(400)
                if narrow: page.mouse.click(38, 31); page.wait_for_timeout(500)
                if ybot:
                    page.mouse.move(130, 500); page.mouse.wheel(0, 3000); page.wait_for_timeout(300)
                    page.mouse.click(130, ybot - (900 - h if narrow else 0))
                else:
                    page.mouse.click(130, ytop)
                page.wait_for_timeout(2200)
                for (x, y) in clicks:
                    page.mouse.click(x, y); page.wait_for_timeout(1500)
                page.screenshot(path=os.path.join(S, f"app-{name}-{mode}-{w}.png"))
            ctx.close()
    b.close()
