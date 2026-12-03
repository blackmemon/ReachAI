#!/usr/bin/env python3
"""Side by side image: reference (left) and app (right), same state. Usage: python scripts/pair.py NAME MODE WIDTH OUT.png [crop]
crop=content crops away the sidebar and top bar on desktop (x>=260,y>=64) and limits the height to 840."""
import sys, os
from PIL import Image
S = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "design-referrence", "shots")
name, mode, w, out = sys.argv[1:5]; crop = len(sys.argv) > 5
r = Image.open(os.path.join(S, f"ref-{name}-{mode}-{820 if w == '768' else w}.png")).convert("RGB")
a = Image.open(os.path.join(S, f"app-{name}-{mode}-{w}.png")).convert("RGB")
def cut(im):
    if not crop: return im.crop((0, 0, im.width, min(im.height, 900)))
    return im.crop((260, 64, im.width, min(im.height, 904)))
r, a = cut(r), cut(a)
H = max(r.height, a.height)
sh = Image.new("RGB", (r.width + a.width + 10, H), (255, 0, 255))
sh.paste(r, (0, 0)); sh.paste(a, (r.width + 10, 0))
scale = 1800 / sh.width if sh.width > 1800 else 1
if scale < 1: sh = sh.resize((int(sh.width * scale), int(sh.height * scale)))
sh.save(out)
