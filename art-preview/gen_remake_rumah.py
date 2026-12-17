#!/usr/bin/env python3
"""Preview skematik remake rumah (bukan render wgpu): enam
identitas desa siang + malam + interior, palet Codixel publik.
Jalankan: python3 art-preview/gen_remake_rumah.py"""
from PIL import Image, ImageDraw

W, H = 1280, 1120
im = Image.new("RGB", (W, H), (135, 190, 225))
d = ImageDraw.Draw(im)
# (nama, dinding, atap, aksen)
VILLAGES = [
    ("NELAYAN", (196, 219, 240), (40, 128, 116), (64, 140, 255)),
    ("PETANI", (228, 218, 200), (173, 103, 69), (115, 200, 115)),
    ("HUTAN", (199, 232, 199), (110, 76, 46), (51, 191, 115)),
    ("GUNUNG", (228, 218, 200), (72, 100, 146), (191, 191, 242)),
    ("PASAR", (240, 239, 229), (173, 103, 69), (255, 115, 89)),
    ("KAMPUS", (196, 219, 240), (40, 128, 116), (89, 128, 255)),
]
WOOD = (92, 59, 44)
STONE = (111, 125, 144)
CREAM = (240, 239, 229)
GLOW = (255, 214, 120)


def house(x, y, s, wall, roof, accent, night=False):
    # pondasi dua undak + dinding + rangka
    d.rectangle([x - 6*s, y + 92*s, x + 126*s, y + 104*s], fill=STONE)
    d.rectangle([x, y + 34*s, x + 120*s, y + 96*s], fill=wall)
    for fx in range(0, 121, 30):
        d.rectangle([x + fx*s, y + 34*s, x + (fx+5)*s, y + 96*s], fill=WOOD)
    d.rectangle([x, y + 62*s, x + 120*s, y + 67*s], fill=WOOD)
    # atap pelana + bubungan + cerobong
    d.polygon([(x - 10*s, y + 36*s), (x + 60*s, y - 6*s),
               (x + 130*s, y + 36*s)], fill=roof)
    d.rectangle([x + 52*s, y - 10*s, x + 68*s, y - 2*s], fill=roof)
    d.rectangle([x + 94*s, y - 2*s, x + 106*s, y + 22*s], fill=(173, 103, 69))
    # pintu berbingkai aksen + lentera
    d.rectangle([x + 48*s, y + 58*s, x + 72*s, y + 96*s], fill=WOOD)
    d.rectangle([x + 45*s, y + 55*s, x + 75*s, y + 60*s], fill=accent)
    d.rectangle([x + 78*s, y + 62*s, x + 86*s, y + 72*s],
                fill=GLOW if night else (150, 160, 170))
    # jendela berbingkai + kotak bunga
    for wx in (14, 88):
        d.rectangle([x + wx*s, y + 44*s, x + (wx+18)*s, y + 62*s], fill=WOOD)
        d.rectangle([x + (wx+3)*s, y + 47*s, x + (wx+15)*s, y + 59*s],
                    fill=GLOW if night else (96, 140, 190))
        d.rectangle([x + wx*s, y + 62*s, x + (wx+18)*s, y + 67*s], fill=accent)
    # teras + dek
    d.polygon([(x + 34*s, y + 52*s), (x + 86*s, y + 52*s),
               (x + 92*s, y + 62*s), (x + 28*s, y + 62*s)], fill=roof)
    d.rectangle([x + 30*s, y + 96*s, x + 90*s, y + 102*s], fill=(132, 102, 64))


d.rectangle([0, 545, W, 560], fill=(77, 138, 68))
for i, (name, wall, roof, accent) in enumerate(VILLAGES):
    x = 30 + (i % 3) * 420
    y = 55 + (i // 3) * 245
    house(x, y, 2.6, wall, roof, accent)
    d.text((x + 130, y - 38), name, fill=(20, 30, 40))
# malam
d.rectangle([0, 560, 640, H], fill=(18, 24, 54))
d.rectangle([0, 940, 640, H], fill=(30, 60, 44))
house(150, 650, 2.6, (196, 219, 240), (28, 96, 88), (64, 140, 255), night=True)
d.text((250, 575), "MALAM - lentera + jendela emissive", fill=CREAM)
# interior
d.rectangle([640, 560, W, H], fill=(228, 218, 200))
d.rectangle([640, 940, W, H], fill=(132, 102, 64))
d.rectangle([640, 880, W, 940], fill=(164, 149, 91))  # wainscot papan
d.rectangle([660, 600, 1260, 616], fill=WOOD)          # balok
d.rectangle([880, 650, 1040, 760], fill=(201, 58, 58))  # Karawo
d.rectangle([900, 680, 1020, 730], fill=(232, 182, 76))
for lx in (690, 1180):
    d.rectangle([lx, 650, lx + 26, 686], fill=GLOW)
d.rectangle([700, 790, 820, 940], fill=WOOD)           # rak
d.rectangle([1080, 820, 1230, 940], fill=(173, 103, 69))  # ranjang
d.text((880, 575), "INTERIOR", fill=(20, 30, 40))
d.rectangle([0, H - 30, W, H], fill=(10, 14, 30))
d.text((12, H - 21),
       "Preview skematik remake rumah publik (bukan render wgpu) - "
       "6 identitas desa, pondasi/rangka/teras/lentera/interior",
       fill=(240, 244, 255))
im.save("art-preview/remake-rumah-preview.png")
print("preview ok")
