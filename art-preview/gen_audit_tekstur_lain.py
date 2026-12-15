#!/usr/bin/env python3
"""Preview audit tekstur lain: sel bulu/bulu-unggas/sisik baru,
ikon Lock/Tusuk/Anti-2T, penanda peta pixel. Pola sel meniru
formula src/atlas.rs (grid logis 16, basis krem + tint)."""
from PIL import Image, ImageDraw

CREAM = [(232, 220, 192), (245, 237, 216), (255, 248, 234)]
ROCK3 = (184, 188, 196)
WHITE = (255, 252, 244)

def fur(x, y):
    if (x + (y // 4) * 2) % 4 == 0 and y % 4 < 3: return ROCK3
    if (x + (y // 4) * 2) % 4 == 2 and y % 4 == 3: return WHITE
    return CREAM[2]

def feather(x, y):
    xx = x + ((y // 4) % 2) * 2
    if y % 4 == 3 and xx % 4 < 3: return ROCK3
    if xx % 4 == 0 and y % 4 < 3: return CREAM[0]
    return CREAM[2]

def scale(x, y):
    xx = x + ((y // 3) % 2) * 2
    if y % 3 == 2 and xx % 4 != 3: return ROCK3
    if xx % 4 == 3: return CREAM[0]
    if y % 3 == 0 and xx % 4 == 1: return WHITE
    return CREAM[2]

img = Image.new("RGB", (960, 540), (16, 22, 52))
d = ImageDraw.Draw(img)
d.text((24, 16), "AUDIT TEKSTUR LAIN - sel baru + ikon + penanda peta",
       fill=(255, 240, 200))
cells = [("TX_FUR bulu", fur, (150, 105, 70)),
         ("TX_FEATHER unggas", feather, (255, 255, 255)),
         ("TX_SCALE sisik", scale, (90, 170, 90))]
for i, (name, fn, tint) in enumerate(cells):
    ox = 24 + i * 320
    for rep, t in enumerate([(255, 255, 255), tint]):
        for y in range(16):
            for x in range(16):
                c = fn(x, y)
                c = tuple(min(255, c[k] * t[k] // 255) for k in range(3))
                px, py = ox + rep * 150, 60
                d.rectangle([px + x * 9, py + y * 9,
                             px + x * 9 + 8, py + y * 9 + 8], fill=c)
    d.text((ox, 215), name + " (basis | tint)", fill=(220, 230, 255))

# ikon baru: reticle lock, tusuk, anti/2T (rect cluster)
def icon_box(ox, oy, label):
    d.ellipse([ox, oy, ox + 110, oy + 110], fill=(20, 34, 90),
              outline=(240, 200, 90), width=4)
    d.text((ox + 8, oy + 118), label, fill=(220, 230, 255))
    return ox + 55, oy + 55

cx, cy = icon_box(60, 280, "20 Lock reticle")
for dx, dy in [(-38, -38), (18, -38), (-38, 18), (18, 18)]:
    d.rectangle([cx + dx, cy + dy, cx + dx + 20, cy + dy + 9],
                fill=(242, 199, 97))
    d.rectangle([cx + dx + (0 if dx < 0 else 11), cy + dy,
                 cx + dx + (9 if dx < 0 else 20), cy + dy + 20],
                fill=(242, 199, 97))
d.rectangle([cx - 8, cy - 8, cx + 8, cy + 8], fill=(255, 255, 255))

cx, cy = icon_box(280, 280, "21 Tusuk pedang")
d.rectangle([cx - 40, cy - 24, cx - 12, cy - 15], fill=(255, 255, 255))
d.rectangle([cx - 40, cy + 15, cx - 12, cy + 24], fill=(255, 255, 255))
d.rectangle([cx - 34, cy - 6, cx + 14, cy + 6], fill=(255, 255, 255))
d.polygon([(cx + 14, cy - 14), (cx + 14, cy + 14), (cx + 40, cy)],
          fill=(242, 199, 97))
d.rectangle([cx - 44, cy - 14, cx - 34, cy + 14], fill=(242, 199, 97))

cx, cy = icon_box(500, 280, "22 Anti/2T")
d.rectangle([cx - 8, cy - 38, cx + 8, cy + 20], fill=(184, 133, 82))
d.rectangle([cx - 24, cy - 18, cx + 24, cy - 2], fill=(255, 255, 255))
d.rectangle([cx - 24, cy + 2, cx + 24, cy + 18], fill=(242, 199, 97))
d.rectangle([cx + 16, cy - 40, cx + 40, cy - 16], fill=(158, 102, 250))
for i in range(3):
    d.rectangle([cx + 14 + i * 10, cy - 12 - i * 10,
                 cx + 24 + i * 10, cy - 2 - i * 10], fill=(255, 255, 255))

# penanda peta belah ketupat + cincin sudut
def marker(cx, cy, r, col):
    for rr, c in [(r, (13, 13, 31)), (r * 0.72, col)]:
        for i in range(4):
            f = i / 4
            hw = rr * (0.28 + f * 0.72)
            d.rectangle([cx - hw, cy - rr + f * rr,
                         cx + hw, cy - rr + (f + 0.25) * rr], fill=c)
            d.rectangle([cx - hw, cy + rr - (f + 0.25) * rr,
                         cx + hw, cy + rr - f * rr], fill=c)
    d.rectangle([cx - 4, cy - 10, cx + 4, cy - 2], fill=(255, 255, 255))

d.text((730, 280), "Penanda peta pixel", fill=(220, 230, 255))
marker(770, 350, 26, (232, 181, 76))
marker(840, 350, 24, (89, 242, 115))
marker(905, 350, 24, (158, 64, 217))
for dx, dy in [(-1, -1), (1, -1), (-1, 1), (1, 1)]:
    d.rectangle([905 + dx * 38 - (0 if dx < 0 else 21), 350 + dy * 38 - (0 if dy < 0 else 8),
                 905 + dx * 38 + (21 if dx < 0 else 0), 350 + dy * 38 + (8 if dy < 0 else 0)],
                fill=(255, 115, 102))
d.text((730, 420), "Kampus / desa / Ponggo+ring", fill=(180, 200, 240))
img.save("art-preview/audit-tekstur-lain.png")
print("ok")
