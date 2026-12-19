#!/usr/bin/env python3
"""Diagram preview culling lengkap Muse N One (top-down).
Frustum kamera, occlusion gunung/bangunan, small-object,
backface. Output art-preview/culling-preview.png."""
from PIL import Image, ImageDraw, ImageFont
import math, os

W, H = 1280, 760
img = Image.new("RGB", (W, H), (18, 22, 30))
d = ImageDraw.Draw(img, "RGBA")
try:
    F = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 30)
    f = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 19)
    fs = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 16)
except OSError:
    F = f = fs = ImageFont.load_default()

d.text((36, 24), "CULLING LENGKAP — Muse N One", font=F, fill=(232, 200, 120))
d.text((36, 64), "Yang tidak terlihat tidak dikirim ke GPU (main + shadow pass)",
       font=f, fill=(190, 200, 215))

cam = (240, 400)
# frustum cone
ang = math.radians(36)
pts = [cam]
for a in (-ang, ang):
    pts.append((cam[0] + 900 * math.cos(a), cam[1] + 900 * math.sin(a)))
d.polygon(pts, fill=(90, 160, 255, 46), outline=(120, 190, 255, 200), width=3)
d.text((560, 150), "FRUSTUM", font=f, fill=(140, 200, 255))
d.text((560, 176), "di luar kerucut = tidak digambar", font=fs, fill=(160, 180, 205))

# mountain occluder + hidden chunk behind
d.polygon([(700, 470), (790, 330), (880, 470)], fill=(96, 84, 70),
          outline=(200, 180, 140), width=3)
d.text((742, 486), "GUNUNG", font=fs, fill=(220, 200, 160))
d.rectangle([960, 360, 1060, 440], outline=(255, 110, 110), width=3)
for i in range(-2, 6):
    d.line([960 + i * 20, 440, 960 + i * 20 + 60, 360], fill=(255, 110, 110, 140), width=2)
d.text((946, 448), "chunk teroklusi", font=fs, fill=(255, 140, 140))
d.text((946, 470), "cast-only shadow", font=fs, fill=(255, 140, 140))
# sight lines blocked
d.line([cam, (790, 360)], fill=(255, 220, 130, 160), width=2)
d.line([(790, 360), (1010, 400)], fill=(255, 110, 110, 120), width=2)

# building occluder top
d.rectangle([620, 210, 700, 290], fill=(120, 90, 60), outline=(230, 190, 130), width=3)
d.text((612, 296), "BANGUNAN", font=fs, fill=(230, 200, 150))
d.rectangle([820, 215, 900, 275], outline=(255, 110, 110), width=3)
d.text((806, 282), "di baliknya: skip", font=fs, fill=(255, 140, 140))

# visible objects inside frustum
for (x, y, r, c) in [(430, 330, 16, (110, 220, 140)), (520, 470, 20, (110, 220, 140)),
                     (640, 400, 14, (110, 220, 140)), (480, 250, 12, (110, 220, 140))]:
    d.ellipse([x - r, y - r, x + r, y + r], fill=c, outline=(230, 255, 235), width=2)
d.text((400, 520), "terlihat: digambar", font=fs, fill=(140, 235, 165))

# outside frustum
for (x, y) in [(300, 120), (380, 640), (150, 620), (120, 180)]:
    d.ellipse([x - 13, y - 13, x + 13, y + 13], outline=(255, 110, 110), width=3)
    d.line([x - 9, y - 9, x + 9, y + 9], fill=(255, 110, 110), width=3)
d.text((90, 660), "di luar frustum: skip", font=fs, fill=(255, 140, 140))

# small object far
d.ellipse([1080, 240, 1086, 246], fill=(255, 200, 90))
d.text((1010, 256), "SMALL-OBJECT <2px: skip", font=fs, fill=(255, 210, 120))

# camera + player
d.ellipse([cam[0] - 14, cam[1] - 14, cam[0] + 14, cam[1] + 14],
          fill=(240, 220, 150), outline=(60, 50, 30), width=3)
d.text((cam[0] - 40, cam[1] + 22), "KAMERA", font=fs, fill=(240, 225, 170))

# backface inset
bx, by = 36, 96
d.rectangle([bx, by, bx + 300, by + 150], fill=(24, 30, 42), outline=(232, 200, 120), width=2)
d.text((bx + 14, by + 10), "BACKFACE (entitas dinamis)", font=fs, fill=(232, 200, 120))
# cube front/back faces
d.rectangle([bx + 40, by + 55, bx + 110, by + 125], fill=(110, 220, 140), outline=(230, 255, 235), width=2)
d.rectangle([bx + 150, by + 55, bx + 220, by + 125], outline=(255, 110, 110), width=3)
d.line([bx + 150, by + 55, bx + 220, by + 125], fill=(255, 110, 110), width=3)
d.line([bx + 220, by + 55, bx + 150, by + 125], fill=(255, 110, 110), width=3)
d.text((bx + 34, by + 130), "depan", font=fs, fill=(140, 235, 165))
d.text((bx + 146, by + 130), "belakang skip", font=fs, fill=(255, 140, 140))

d.text((36, H - 44),
       "Adegan grid sama (host): instance 1271 -> 721, tri 12710 -> 3605 (frustum+small+backface)",
       font=f, fill=(200, 215, 235))
out = os.path.join(os.path.dirname(__file__), "..", "art-preview", "culling-preview.png")
img.save(out)
print("saved", out)
