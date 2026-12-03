#!/usr/bin/env python3
"""Screenshot a state of the reference artifact (Desktop board, 1440 wide).
Usage: python scripts/shoot_ref.py OUT.png [LIGHT] "text to click" "text to click" ...
Serves nothing itself: run `python -m http.server 8099` in docs/design-referrence first.
A step "N:text" clicks the Nth match (0 based). A step "wait" waits 1 s. A step "dump" prints the visible text."""
import sys
from playwright.sync_api import sync_playwright
out, steps = sys.argv[1], sys.argv[2:]
with sync_playwright() as p:
    b = p.chromium.launch(); pg = b.new_page(viewport={"width": 1600, "height": 1300})
    pg.goto("http://127.0.0.1:8099/ReachAI.html"); pg.wait_for_timeout(6000)
    f = pg.frames[1]
    for st in steps:
        if st == "wait": f.wait_for_timeout(1000); continue
        if st == "dump": print(f.locator("body").inner_text().replace("\n", " | ")[:3000]); continue
        n = 0
        if ":" in st and st.split(":", 1)[0].isdigit(): n, st = int(st.split(":", 1)[0]), st.split(":", 1)[1]
        f.get_by_text(st, exact=True).nth(n).click(); f.wait_for_timeout(900)
    f.locator("body").screenshot(path=out)
    b.close()
