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
    "help": (None, 815, []),
    "research": (None, 564, []), "research-competitors": (None, 564, [(406, 178)]), "research-data": (None, 564, [(520, 178)]),
}
with sync_playwright() as p:
    b = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
    for (w, h) in sizes:
        narrow = w <= 1000
        for mode in ("dark", "light"):
            ctx = b.new_context(viewport={"width": w, "height": h})
            if mode == "light": ctx.add_init_script("localStorage.setItem('theme','light')")   # the app reads this key at start
            assert ctx.request.post("http://127.0.0.1:8080/api/auth/login", data={"email": EMAIL, "password": PW}).ok
            page = ctx.new_page()
            for name, (ytop, ybot, clicks) in STATES.items():
                if only and name not in only: continue
                narrow_ct = narrow and clicks and name.startswith("contracts-") and name != "contracts-list"
                page.goto("http://127.0.0.1:8080/app/"); page.wait_for_timeout(3500)
                if narrow: page.mouse.click(38, 31); page.wait_for_timeout(500)
                if ybot:
                    page.mouse.move(130, 500); page.mouse.wheel(0, 3000); page.wait_for_timeout(300)
                    page.mouse.click(130, ybot - (900 - h if narrow else 0))
                else:
                    page.mouse.click(130, ytop)
                page.wait_for_timeout(2200)
                if narrow_ct:
                    # measured by hand: the first row, then the tab strip (390 px: scroll the page 400 px first, the strip scrolls sideways)
                    idx = ["contracts-detail", "contracts-milestones", "contracts-diary", "contracts-payments", "contracts-feedback", "contracts-activity"].index(name)
                    if w == 390:
                        page.mouse.move(200, 500); page.mouse.wheel(0, 400); page.wait_for_timeout(600)
                        page.mouse.click(80, 567); page.wait_for_timeout(2000)
                        ty, xs = 349, [59, 148, 242, 333, 245, 330]
                        if idx >= 4: page.mouse.move(200, ty); page.mouse.wheel(400, 0); page.wait_for_timeout(500)
                    else:
                        page.mouse.click(95, 631); page.wait_for_timeout(2000)
                        ty, xs = 545, [59, 148, 242, 333, 420, 501]
                    if idx: page.mouse.click(xs[idx], ty); page.wait_for_timeout(1500)
                else:
                    for (x, y) in clicks:
                        if narrow and name.startswith("research-"): x, y = (146 if name == "research-competitors" else 262), 177   # tab positions on a narrow screen
                        page.mouse.click(x, y); page.wait_for_timeout(1500)
                page.screenshot(path=os.path.join(S, f"app-{name}-{mode}-{w}.png"))
            ctx.close()
    b.close()
