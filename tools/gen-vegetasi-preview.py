#!/usr/bin/env python3
"""Diagram vegetasi murah Muse N One: cross-card dekat,
card tunggal + collapse tanaman jauh, wind berakar,
impostor pohon, shadow hanya dekat. Skala nyata pohon."""
from PIL import Image, ImageDraw, ImageFont
import math, os, random
W, H = 1280, 760
img = Image.new("RGB", (W, H), (16, 26, 22)); d = ImageDraw.Draw(img, "RGBA")
try:
    F = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 30)
    f = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 19)
    fs = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 16)
except OSError:
    F = f = fs = ImageFont.load_default()
d.text((36, 24), "VEGETASI MURAH — Muse N One", font=F, fill=(232, 200, 120))
d.text((36, 64), "Dekat sedikit = patokan; jauh turun, bukan dekat ditambah",
       font=f, fill=(190, 215, 200))
random.seed(7)
# ground bands by distance
for i, (y0, y1, lab) in enumerate([(150, 330, "JAUH 28-52m: card tunggal, tanaman collapse per hash"),
                                   (330, 520, "MENENGAH 14-28m: bidang edge-on collapse"),
                                   (520, 700, "DEKAT <=14m: cross-quad penuh + bend akar tetap")]):
    d.rectangle([36, y0, 900, y1], fill=[(24, 44, 34), (30, 58, 40), (38, 76, 46)][i])
    d.text((48, y0 + 8), lab, font=fs, fill=(220, 240, 220))
    n = [90, 55, 30][i]; keep = [0.25, 0.5, 1.0][i]
    for _ in range(n):
        x = random.uniform(60, 880); y = random.uniform(y0 + 45, y1 - 12)
        s = [7, 11, 17][i]; alive = random.random() < keep
        col = (110, 220, 130) if alive else (90, 110, 100, 90)
        for a in (-0.5, 0, 0.5):
            d.line([x, y, x + math.sin(a) * s, y - s], fill=col, width=2)
        if i == 2:  # cross second plane
            d.line([x - s * .6, y - s * .2, x + s * .6, y - s * .2], fill=(80, 180, 110), width=2)
# wind root inset
bx, by = 930, 150
d.rectangle([bx, by, bx + 314, by + 250], fill=(22, 36, 30), outline=(232, 200, 120), width=2)
d.text((bx + 14, by + 10), "WIND BERAKAR", font=fs, fill=(232, 200, 120))
for k in range(7):
    x = bx + 45 + k * 38; base = by + 215
    bend = 26 * math.sin(k)
    pts = [(x + bend * (t / 10) ** 2, base - t * 13) for t in range(11)]
    d.line(pts, fill=(120, 230, 140), width=3)
    d.ellipse([x - 3, base - 3, x + 3, base + 3], fill=(240, 220, 150))
d.text((bx + 14, by + 222), "akar diam, ujung goyang (kuadrat)", font=fs, fill=(200, 230, 210))
# tree scale / impostor inset
by = 430
d.rectangle([bx, by, bx + 314, by + 270], fill=(22, 36, 30), outline=(232, 200, 120), width=2)
d.text((bx + 14, by + 10), "POHON SKALA NYATA", font=fs, fill=(232, 200, 120))
# person 1.82m vs mango 7.5m vs teak 14m (same px/m)
ppm = 11.5; gy = by + 218
for x, hgt, lab, col in [(bx + 45, 1.82, "Muse\n1,82m", (240, 220, 150)),
                         (bx + 130, 7.5, "mangga\n7,5m", (110, 220, 130)),
                         (bx + 235, 14.0, "jati\n14m", (90, 190, 120))]:
    d.line([x, gy, x, gy - hgt * ppm * .55], fill=(150, 110, 80), width=5)
    r = hgt * ppm * .30
    d.ellipse([x - r, gy - hgt * ppm, x + r, gy - hgt * ppm * .45], fill=col)
    d.multiline_text((x - 28, gy + 4), lab, font=fs, fill=(220, 240, 220), align="center")
d.text((36, H - 40), "Alpha-test tanpa sorting - shadow scatter mati, pohon dekat saja - impostor cross-card jauh",
       font=f, fill=(200, 230, 210))
out = os.path.join(os.path.dirname(__file__), "..", "art-preview", "vegetasi-murah-preview.png")
img.save(out); print("saved", out)
