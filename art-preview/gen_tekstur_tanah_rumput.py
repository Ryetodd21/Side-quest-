#!/usr/bin/env python3
# Preview tekstur tanah/rumput + Anti di atas Dash.
# Regenerasi atlas asli dulu:
#   cargo test --release preview_atlas_pixel -- --ignored
#   python3 art-preview/gen_tekstur_tanah_rumput.py
# Sel atlas digambar berulang 2x2 (cek seam) nearest-neighbor.
from PIL import Image, ImageDraw

atlas = Image.open("/tmp/atlas-preview.ppm").convert("RGB")
CELL = 64
cells = [
    (0, "RUMPUT"), (1, "RUMPUT GELAP"), (2, "LANTAI HUTAN"),
    (3, "SAWAH HIJAU"), (4, "SAWAH EMAS"), (6, "TANAH"),
    (69, "TANAH AUS"), (5, "ASPAL"), (7, "PLAZA"),
    (70, "JALAN BATU"), (9, "PASIR"), (10, "BATU"),
    (38, "TEBING"), (76, "TEBING HIJAU"), (77, "SCREE"),
    (78, "PUNCAK"), (42, "RUMPUN"), (44, "TANAMAN"),
]
W, H = 1280, 790
img = Image.new("RGB", (W, H), (16, 22, 48))
d = ImageDraw.Draw(img)
d.text((24, 14), "TEKSTUR TANAH + RUMPUT (2x2, cek seam)",
       fill=(255, 196, 84))
for i, (cell, label) in enumerate(cells):
    cx, cy = (cell % 8) * CELL, (cell // 8) * CELL
    tile = atlas.crop((cx, cy, cx + CELL, cy + CELL))
    # alpha magenta -> hijau gelap supaya rumpun terbaca
    px = tile.load()
    for y in range(CELL):
        for x in range(CELL):
            if px[x, y] == (255, 0, 255):
                px[x, y] = (30, 92, 46)
    big = Image.new("RGB", (128, 128))
    for yy in range(2):
        for xx in range(2):
            big.paste(tile, (xx * 64, yy * 64))
    x = 24 + (i % 6) * 208
    y = 44 + (i // 6) * 168
    img.paste(big, (x, y))
    d.rectangle([x, y, x + 127, y + 127], outline=(255, 196, 84))
    d.text((x, y + 134), label, fill=(255, 243, 214))
# strip HUD: Anti persis di atas Dash, Lock di atas Parry
y0 = 578
d.rectangle([0, y0, W, H], fill=(42, 104, 54))
d.text((24, y0 + 16), "HUD: ANTI DI ATAS DASH", fill=(255, 196, 84))
def btn(x, y, r, label, color):
    d.ellipse([x-r, y-r, x+r, y+r], fill=(24, 34, 78),
              outline=color, width=4)
    d.text((x - len(label) * 3, y - 6), label,
           fill=(255, 243, 214))
# koordinat button_layout skala 1,0: Serang pusat
# (1218, y0+142), kolom 0/76/146/212, baris 76
btn(1218, y0 + 142, 34, "ATK", (220, 70, 70))
btn(1218, y0 + 66, 26, "PARRY", (90, 210, 230))
btn(1218, y0 - 10, 23, "LOCK", (255, 196, 84))
btn(1142, y0 + 142, 26, "SKILL", (150, 110, 230))
btn(1142, y0 + 66, 26, "LOMPAT", (90, 220, 120))
btn(1072, y0 + 66, 24, "DASH", (90, 210, 230))
btn(1072, y0 - 10, 21, "ANTI", (150, 110, 230))
btn(1006, y0 + 66, 23, "TUSUK", (150, 110, 230))
btn(640, y0 + 159, 17, "BANTU", (90, 220, 120))
img.save(__file__.rsplit("/", 1)[0] + "/tekstur-tanah-rumput.png")
print("tekstur-tanah-rumput.png")
