#!/usr/bin/env python3
"""Capture reference states in dark and light for one desktop (1440), tablet (820) and mobile (390) frame.
Usage: python scripts/shoot_ref_set.py NAME "click text" "N:click text" ...   -> shots/ref-NAME-<mode>-<w>.png
The reference serves three boards (Desktop 1440, Tablet 820, Mobile 390) as frames; modes are switched with the top-bar theme button."""
import sys
from playwright.sync_api import sync_playwright
S = "E:/Personal Project/ReachAI/docs/design-referrence/shots/"
name, steps = sys.argv[1], sys.argv[2:]
with sync_playwright() as p:
    b = p.chromium.launch(); pg = b.new_page(viewport={"width": 1700, "height": 1400})
    pg.goto("http://127.0.0.1:8099/ReachAI.html"); pg.wait_for_timeout(6000)
    for fi, w in ((1, 1440), (2, 820), (3, 390)):
        f = pg.frames[fi]
        for mode in ("dark", "light"):
            if mode == "light":
                # the theme button is the first icon button right of the search box
                btn = f.locator("button[aria-label*='heme' i], button[title*='heme' i]")
                if btn.count(): btn.first.click()
                else:
                    box = f.locator("body").bounding_box(); pg.mouse.click(box["x"] + w - 90, box["y"] + 32)
                f.wait_for_timeout(600)
            for st in steps:
                n = 0
                if ":" in st and st.split(":", 1)[0].isdigit(): n, st = int(st.split(":", 1)[0]), st.split(":", 1)[1]
                if w in (820, 390) and st in ("Contracts", "Research", "Schedule", "Reports", "All Campaigns", "Settings", "Help", "Companies", "People", "Tasks"):
                    f.locator("body").evaluate("e => e.scrollIntoView()"); box = f.locator("body").bounding_box(); pg.mouse.click(box["x"] + 25, box["y"] + 32); f.wait_for_timeout(500)   # phone: open the menu
                try:
                    f.get_by_text(st, exact=True).nth(n).click(timeout=4000)
                except Exception as e:
                    print("click failed:", st, w, str(e)[:60]); break
                f.wait_for_timeout(700)
            if w == 390:
                f.wait_for_timeout(300)
            f.locator("body").screenshot(path=S + f"ref-{name}-{mode}-{w}.png")
            if mode == "light":
                (btn.first.click() if btn.count() else None); f.wait_for_timeout(300)
    b.close()
