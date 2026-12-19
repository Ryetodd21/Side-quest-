#!/usr/bin/env python3
"""Preview skala nyata Fase 1: elevasi samping, 1 grid = 1 m."""
from PIL import Image, ImageDraw, ImageFont

W, H, S, GY = 1600, 900, 44, 720
img = Image.new("RGB", (W, H), (18, 24, 34))
d = ImageDraw.Draw(img)
try:
    font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 24)
    small = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 19)
except OSError:
    font = small = ImageFont.load_default()

# grid 1 m
for x in range(0, W, S):
    d.line([(x, 70), (x, GY)], fill=(35, 48, 62))
for y in range(GY, 60, -S):
    d.line([(0, y), (W, y)], fill=(35, 48, 62))
d.rectangle([0, GY, W, H], fill=(42, 74, 48))
# jalan utama 7 m di foreground
d.rectangle([0, GY + 52, W, GY + 52 + 7 * 9], fill=(52, 55, 62))
for x in range(20, W, 110):
    d.rectangle([x, GY + 80, x + 52, GY + 86], fill=(235, 225, 180))
d.text((24, GY + 112), "Jalan utama 7 m  |  sekunder 5 m  |  lokal 3 m  |  gang 2 m",
       fill=(240, 230, 190), font=small)
d.text((24, 18), "SKALA NYATA FASE 1 — grid 1 m", fill=(245, 220, 150), font=font)

def person(x, h_m, col, label):
    h = h_m * S
    d.rectangle([x, GY - h, x + 18, GY - h + 24], fill=(238, 198, 160))
    d.rectangle([x - 4, GY - h + 24, x + 22, GY - h * 0.42], fill=col)
    d.rectangle([x, GY - h * 0.42, x + 8, GY], fill=(35, 38, 52))
    d.rectangle([x + 11, GY - h * 0.42, x + 19, GY], fill=(35, 38, 52))
    d.text((x - 18, GY + 8), label, fill=(255, 255, 255), font=small)

# rumah 8 m, dinding 3,0 m, total atap 5,0 m, pintu 0,90x2,10
hx = 400
d.rectangle([hx, GY - 3 * S, hx + 8 * S, GY], fill=(238, 226, 196))
d.polygon([(hx - 18, GY - 3 * S), (hx + 8 * S + 18, GY - 3 * S),
           (hx + 4 * S, GY - 5 * S)], fill=(150, 62, 48))
d.rectangle([hx + 3.55 * S, GY - 2.10 * S, hx + 4.45 * S, GY], fill=(105, 66, 38))
for wx in (hx + 0.8 * S, hx + 6.3 * S):
    d.rectangle([wx, GY - 2.10 * S, wx + 0.9 * S, GY - 0.9 * S],
                fill=(120, 190, 215), outline=(90, 60, 35), width=4)
d.text((hx + 90, GY - 5 * S - 34), "Rumah 8x7 m, total ±5,0 m", fill=(255,255,255), font=small)
d.text((hx + 20, GY + 8), "Pintu 0,90x2,10 | Jendela sill 0,90",
       fill=(255,255,255), font=small)
# pagar parcel 1,10 m
for x in range(340, 800, 44):
    d.rectangle([x, GY - 1.1 * S, x + 8, GY], fill=(130, 92, 55))
d.rectangle([340, GY - 0.85 * S, 800, GY - 0.72 * S], fill=(130, 92, 55))

def tree(x, h_m, canopy_m, trunk_h, col, label):
    d.rectangle([x - 12, GY - trunk_h * S, x + 12, GY], fill=(92, 62, 40))
    cw, ch = canopy_m * S, (h_m - trunk_h) * S
    d.ellipse([x - cw / 2, GY - h_m * S, x + cw / 2, GY - h_m * S + ch], fill=col)
    d.text((x - 70, GY + 8), label, fill=(255,255,255), font=small)

tree(1010, 7.5, 8.4, 3.4, (58, 132, 66), "Mangga 7,5/8,4 m")
tree(1360, 11.0, 12.0, 5.5, (42, 108, 58), "Beringin 11/12 m")
# lampu jalan 5,16 m
d.rectangle([845, GY - 5.16 * S, 853, GY], fill=(70, 70, 78))
d.ellipse([827, GY - 5.16 * S, 871, GY - 4.72 * S], fill=(255, 214, 120))
d.text((790, GY + 8), "Lampu 5,16 m", fill=(255,255,255), font=small)

person(55, 1.65, (80, 140, 200), "165")
person(130, 1.82, (70, 90, 130), "Muse 182")
person(220, 1.68, (190, 70, 90), "Hana 168")
person(305, 1.90, (90, 160, 110), "190")
img.save("art-preview/skala-nyata-preview.png")
print("art-preview/skala-nyata-preview.png")
