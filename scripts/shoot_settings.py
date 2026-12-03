#!/usr/bin/env python3
"""App screenshots of every Settings tab, dark and light, at 1440, 768 and 390: shots/app-settings-<tab>-<mode>-<w>.png (compare with shoot_ref_set.py settings-*)."""
import os, re, sys
from playwright.sync_api import sync_playwright
HERE = os.path.dirname(os.path.abspath(__file__)); S = os.path.join(HERE, "..", "docs", "design-referrence", "shots")
md = open(os.path.join(HERE, "..", "docs", "design-map.md"), encoding="utf-8").read()
EMAIL, PW = re.search(r"demo user \(local only\): `([^`]+)` / `([^`]+)`", md).groups()
TABS = ["company_details", "users", "ai_assistant", "ai_usage", "roles", "permissions", "profile", "notifications", "data_grid", "help___support", "integrations"]
YS = [174, 208, 242, 277, 311, 345, 379, 413, 447, 481, 515]
W390 = [118, 60, 86, 70, 55, 82, 60, 86, 76, 102, 86]; E390 = []; x = 15
for w in W390: E390.append((x, x + w)); x += w + 4
sizes = [(1440, 900), (768, 1024), (390, 844)]
only = [int(a) for a in sys.argv[1:]]
with sync_playwright() as p:
    b = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
    for (w, h) in sizes:
        for mode in ("dark", "light"):
            ctx = b.new_context(viewport={"width": w, "height": h})
            if mode == "light": ctx.add_init_script("localStorage.setItem('theme','light')")
            assert ctx.request.post("http://127.0.0.1:8080/api/auth/login", data={"email": EMAIL, "password": PW}).ok
            pg = ctx.new_page(); m = pg.mouse
            def open_settings():
                pg.goto("http://127.0.0.1:8080/app/"); pg.wait_for_timeout(3500)
                if w < 1000: m.click(38, 31); pg.wait_for_timeout(500)
                m.move(130, 500); m.wheel(0, 3000); pg.wait_for_timeout(300)
                m.click(130, 777 + (h - 900)); pg.wait_for_timeout(1800)
            open_settings()
            for i, t in enumerate(TABS):
                if only and i not in only: continue
                if w == 390:
                    if i: open_settings()
                    cx = (E390[i][0] + E390[i][1]) / 2; sc = min(max(0, cx - 195), 561)  # 561 = how far the strip can scroll
                    if sc: m.move(200, 175); m.wheel(sc, 0); pg.wait_for_timeout(500)
                    m.click(cx - sc, 175)
                else:
                    m.click(380 if w == 1440 else 100, YS[i])
                pg.wait_for_timeout(1500)
                pg.screenshot(path=os.path.join(S, f"app-settings-{t}-{mode}-{w}.png"))
            ctx.close()
    b.close()
