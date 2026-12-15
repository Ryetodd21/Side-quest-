#!/usr/bin/env python3
"""Preview UI friendly: mock Tas/Pengaturan/Peta meniru layout
src/draw.rs (kartu berkategori, badge, legenda). Ilustratif,
bukan render in-game. Codixel: band datar, sudut emas."""
from PIL import Image, ImageDraw, ImageFont

F = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
F2 = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
def font(p, n): return ImageFont.truetype(p, n)
BG = (14, 20, 48); PANEL = (16, 26, 88); BAND = (36, 61, 148)
CARD = (23, 56, 128); ACTIVE = (28, 102, 61); DIM = (26, 36, 77)
DANGER = (107, 36, 41); GOLD = (232, 181, 77); WHITE = (255, 255, 255)
MUTED = (217, 230, 255); GREEN = (41, 140, 77); GREY = (56, 71, 112)

img = Image.new("RGB", (1600, 900), BG)
d = ImageDraw.Draw(img)

def panel(x, y, w, h, title):
    d.rectangle([x+6, y+8, x+w+6, y+h+8], fill=(5, 8, 26))
    d.rectangle([x, y, x+w, y+h], fill=PANEL)
    d.rectangle([x, y, x+w, y+10], fill=BAND)
    d.rectangle([x, y, x+w, y+h], outline=WHITE, width=4)
    for cx, cy in [(x, y), (x+w-14, y), (x, y+h-14), (x+w-14, y+h-14)]:
        d.rectangle([cx, cy, cx+14, cy+14], fill=GOLD)
    d.text((x+28, y+22), title, font=font(F, 34), fill=WHITE)
    d.rectangle([x+w-150, y+18, x+w-24, y+66], fill=(107, 41, 46),
                outline=(255, 191, 166), width=3)
    d.text((x+w-128, y+28), "Tutup X", font=font(F, 22), fill=WHITE)

def badge(xr, cy, text, kind=0):
    f = font(F, 19); tw = d.textlength(text, font=f); w = tw + 24
    fill, fg = [(GOLD, (41, 26, 5)), (GREEN, WHITE),
                (GREY, MUTED), ((158, 51, 51), WHITE)][kind]
    d.rectangle([xr-w, cy-16, xr, cy+16], fill=fill,
                outline=(255, 255, 255), width=2)
    d.text((xr-w+12, cy-12), text, font=f, fill=fg)
    return w

def card(x, y, w, h, title, desc, badge_text, kind, state=0):
    fill = [CARD, ACTIVE, DIM, DANGER][state]
    d.rectangle([x, y, x+w, y+h], fill=fill,
                outline=GOLD if state == 0 else WHITE, width=3)
    d.rectangle([x, y, x+w, y+7], fill=BAND if state == 0 else fill)
    d.rectangle([x, y, x+10, y+h], fill=GOLD)
    bw = badge(x+w-14, y+26, badge_text, kind)
    ts = 25
    while d.textlength(title, font=font(F, ts)) > w-bw-48 and ts > 15:
        ts -= 1
    d.text((x+22, y+12), title, font=font(F, ts), fill=WHITE)
    d.text((x+22, y+h-34), desc, font=font(F2, 19), fill=MUTED)

def section(x, y, text):
    d.rectangle([x, y-16, x+13, y-3], fill=GOLD)
    d.text((x+22, y-20), text, font=font(F, 22), fill=(255, 235, 166))

# --- Tas (kiri) ---
panel(30, 30, 760, 840, "Tas")
d.text((150, 40), "Hana Lv2 - ketuk kartu untuk memakai",
       font=font(F2, 21), fill=MUTED)
rx = 58
for t in ["Bahan 1", "Ikan 0", "Koin 106", "Inti 1"]:
    tw = d.textlength(t, font=font(F, 20)) + 30
    d.rectangle([rx, 96, rx+tw, 140], fill=(20, 41, 102),
                outline=GOLD, width=2)
    d.text((rx+15, 105), t, font=font(F, 20), fill=(255, 245, 204))
    rx += tw + 16
section(58, 182, "Senjata")
card(58, 196, 344, 104, "Pedang", "Combo 3 - Lv5 Bayu", "Dipakai", 1, 1)
card(418, 196, 344, 104, "Tombak", "Combo 3 - Lv5 Timur", "Ketuk pakai", 2)
card(58, 316, 344, 104, "Panah", "Combo 3 - Lv5 Bayu", "Ketuk pakai", 2)
card(418, 316, 344, 104, "Sihir", "Combo 3 | Elemen Api", "Ketuk pakai", 2)
section(58, 462, "Alat")
tools = [("Tanpa alat", "Dipakai", 1), ("Pacul", "25 koin di warung", 2),
         ("Sekop", "40 koin di warung", 2), ("Obor", "30 koin di warung", 2)]
for i, (n, sub, st) in enumerate(tools):
    x = 58 + i * 178
    d.rectangle([x, 476, x+166, 596], fill=ACTIVE if st == 1 else DIM,
                outline=WHITE if st == 1 else GREY, width=3)
    d.text((x+83-d.textlength(n, font=font(F, 21))/2, 516), n,
           font=font(F, 21), fill=WHITE)
    d.text((x+83-d.textlength(sub, font=font(F2, 16))/2, 552), sub,
           font=font(F2, 16), fill=(255, 217, 140) if st == 2 else MUTED)
section(58, 638, "Pakaian")
card(58, 652, 704, 88, "Hana memakai Miko Putih Merah",
     "Ketuk untuk ganti pakaian yang sudah dimiliki", "Ketuk ganti", 0)
d.text((58, 776), "Pedang: ketuk Serang beruntun untuk combo.",
       font=font(F2, 21), fill=(255, 245, 191))

# --- Pengaturan (kanan atas) ---
panel(820, 30, 750, 520, "Pengaturan")
d.text((848, 92), "Lv9 | Koin 383 | HP 14/15 | 11 kartu dua kolom",
       font=font(F2, 20), fill=(255, 235, 140))
section(848, 150, "Kontrol & kamera")
section(1218, 150, "Tampilan, suara & data")
left = [("Mode kidal", "Joystick di kanan", "Mati", 2, 0),
        ("Ukuran tombol", "Kecil/Sedang/Besar", "Sedang", 0, 0),
        ("Kecepatan kamera", "Saat kamera diseret", "Sedang", 0, 0)]
right = [("Kualitas gambar", "Rendah lebih ringan", "Tinggi", 0, 0),
         ("Info FPS", "Angka performa di layar", "Nyala", 1, 1),
         ("Suara", "Volume dan mute", "Buka >", 0, 0)]
for i, c in enumerate(left):
    card(848, 164+i*92, 354, 82, *c)
for i, c in enumerate(right):
    card(1218, 164+i*92, 324, 82, *c)
card(848, 452, 694, 72, "Hapus data simpan",
     "Progres hilang permanen, hati-hati", "Hapus", 3, 3)

# --- Peta (kanan bawah) ---
panel(820, 570, 750, 300, "Peta")
d.text((960, 584), "Kamu di Savana (zona Lv3) | Koin 383",
       font=font(F2, 20), fill=MUTED)
# mini map abstrak pixel
for gy in range(8):
    for gx in range(24):
        col = [(86, 160, 74), (120, 190, 84), (196, 164, 92),
               (52, 110, 190)][(gx*7+gy*3) % 4 if gy < 6 else 3]
        d.rectangle([848+gx*29, 640+gy*17, 848+gx*29+27, 640+gy*17+15],
                    fill=col)
lx = 848
for label, col in [("Kamu", WHITE), ("Desa", (89, 242, 115)),
                   ("Toko", (255, 184, 51)), ("Perahu", (242, 217, 166)),
                   ("Ponggo", (217, 153, 255)), ("Tugas", (255, 204, 64))]:
    d.polygon([(lx+10, 792), (lx+20, 804), (lx+10, 816), (lx, 804)],
              fill=col, outline=(10, 10, 30))
    d.text((lx+26, 792), label, font=font(F2, 20), fill=WHITE)
    lx += 34 + d.textlength(label, font=font(F2, 20)) + 22
d.text((848, 830), "Ketuk desa atau titik mana pun untuk perjalanan cepat.",
       font=font(F2, 21), fill=(255, 245, 191))

import os
img.save(os.path.join(os.path.dirname(os.path.abspath(__file__)),
                      "ui-friendly.png"))
print("ok")
