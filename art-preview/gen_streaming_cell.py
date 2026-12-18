#!/usr/bin/env python3
"""Diagram ring world streaming/cell 256 m."""
from PIL import Image, ImageDraw, ImageFont

W, H = 1100, 760
im = Image.new("RGB", (W, H), (12, 18, 28))
d = ImageDraw.Draw(im)
try:
    F = ImageFont.truetype(
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 30)
    f = ImageFont.truetype(
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 21)
except OSError:
    F = f = ImageFont.load_default()
d.text((40, 28), "World Streaming / Cell 256 m", font=F,
       fill=(240, 210, 130))
d.text((40, 72),
       "Aktif 3x3 siap  |  Prefetch 5x5 async  |  "
       "Retain 7x7 hysteresis  |  Budget 36 cell = 11,25 MiB",
       font=f, fill=(220, 230, 240))
cell, ox, oy = 72, 250, 150
for y in range(7):
    for x in range(7):
        r = max(abs(x - 3), abs(y - 3))
        col = {0: (245, 190, 70), 1: (70, 180, 110),
               2: (60, 120, 200), 3: (55, 65, 85)}[r]
        d.rectangle([ox + x * cell, oy + y * cell,
                     ox + (x + 1) * cell - 4,
                     oy + (y + 1) * cell - 4],
                    fill=col, outline=(10, 14, 20), width=2)
d.ellipse([ox + 3 * cell + 18, oy + 3 * cell + 18,
           ox + 4 * cell - 22, oy + 4 * cell - 22],
          fill=(255, 255, 255))
d.text((ox + 3 * cell + 28, oy + 3 * cell + 26), "M",
       font=f, fill=(20, 20, 20))
d.line([ox + 7 * cell + 20, oy + 3 * cell + 36,
        ox + 7 * cell + 150, oy + 3 * cell + 36],
       fill=(245, 190, 70), width=8)
d.polygon([(ox + 7 * cell + 150, oy + 3 * cell + 18),
           (ox + 7 * cell + 190, oy + 3 * cell + 36),
           (ox + 7 * cell + 150, oy + 3 * cell + 54)],
          fill=(245, 190, 70))
d.text((40, 690),
       "Prioritas: jarak + arah kamera + kecepatan  •  "
       "2 job/frame, maks 4 inflight  •  fast travel preload",
       font=f, fill=(220, 230, 240))
im.save("art-preview/streaming-cell-ring-preview.png")
