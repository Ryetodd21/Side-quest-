#!/usr/bin/env python3
"""Preview skematik tekstur per Grafis 16/32/64 (bukan render
wgpu; atlas asli dihasilkan build_atlas_bytes_res)."""
from PIL import Image, ImageDraw

W, H = 1280, 560
im = Image.new("RGB", (W, H), (24, 32, 44))
d = ImageDraw.Draw(im)


def tile(res, seed):
    # motif dinding/atap/rumput: detail bertambah per resolusi
    t = Image.new("RGB", (res, res))
    px = t.load()
    for y in range(res):
        for x in range(res):
            if y < res // 3:
                c = (173, 84, 62) if (x // max(1, res // 8)
                                       + y // max(1, res // 16)) % 2 \
                    else (150, 66, 50)
            elif y < 2 * res // 3:
                c = (228, 218, 200)
                if res >= 32 and (x + y) % (res // 8) == 0:
                    c = (205, 192, 168)
                if res >= 64 and (x * 7 + y * 13 + seed) % 29 == 0:
                    c = (240, 232, 214)
            else:
                c = (86, 160, 76) if (x + seed) % 3 else (66, 132, 60)
                if res >= 32 and (x * 3 + y) % 11 == 0:
                    c = (120, 196, 96)
            px[x, y] = c
    return t.resize((320, 320), Image.NEAREST)


for i, (res, name, mem) in enumerate([
        (16, "RENDAH 16x16", "atlas 90 KB"),
        (32, "SEDANG 32x32", "atlas 360 KB"),
        (64, "TINGGI 64x64", "atlas 1,44 MB")]):
    x = 40 + i * 420
    im.paste(tile(res, i), (x, 90))
    d.text((x, 55), name, fill=(240, 244, 255))
    d.text((x, 425), mem + " - nearest, detail asli",
           fill=(190, 205, 225))
d.rectangle([0, H - 34, W, H], fill=(10, 14, 30))
d.text((12, H - 23),
       "Preview skematik tekstur per Grafis publik (bukan render "
       "wgpu) - HUD smooth tidak ikut turun",
       fill=(240, 244, 255))
im.save("art-preview/tekstur-resolusi-preview.png")
print("preview ok")
