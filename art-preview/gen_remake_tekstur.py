#!/usr/bin/env python3
# Preview remake SEMUA tekstur atlas (82 sel) + zoom detail.
# Regenerasi: cargo test --release preview_atlas_pixel -- --ignored
#             python3 art-preview/gen_remake_tekstur.py
from PIL import Image, ImageDraw

atlas = Image.open("/tmp/atlas-preview.ppm").convert("RGB")
CELL = 64
names = ["RUMPUT","RUMPUT GELAP","HUTAN","SAWAH","SAWAH EMAS",
"ASPAL","TANAH","PLAZA","AIR","PASIR","BATU","DINDING","PUTIH",
"BIRU","HIJAU","BATA","MASJID","KAMPUS","GENTING","GENT BIRU",
"GENT TEAL","GENT COKLAT","SENG","KAYU","FONDASI","PINTU",
"JENDELA","KUBAH","AKSEN BIRU","AKSEN TEAL","AKSEN MARUN",
"TENDA","BAMBU","DAUN BAMBU","KULIT JATI","DAUN JATI","PINUS",
"MANGGA","TEBING","AIR TERJUN","RUMBIA","SEMAK","RUMPUN",
"BUNGA","TANAMAN","WAJAH","BAJU","TREMBESI","SLIME","BILAH",
"PERMATA","TAMENG","JERAMI","CELEMEK","JANGGUT","TRIM EMAS",
"WAJAH P","WAJAH TUA","RAMBUT","RAMBUT C","PUNGGUNG","ROK",
"WAJAH SLIME","KULIT","API","DAUN","ASAP","BANNER","JEMURAN",
"TANAH AUS","JALAN BATU","BARA","PAPAN","JENDELA DAUN",
"JENDELA LENGKUNG","GABLE","TEBING HIJAU","SCREE","PUNCAK",
"PAPAN NAMA","LAMBUNG","LAYAR"]
W, H = 1280, 1560
img = Image.new("RGB", (W, H), (16, 22, 48))
d = ImageDraw.Draw(img)
d.text((24, 14), "REMAKE SEMUA TEKSTUR ATLAS 82 SEL DETAIL 64",
       fill=(255, 196, 84))
for cell, label in enumerate(names):
    cx, cy = (cell % 8) * CELL, (cell // 8) * CELL
    tile = atlas.crop((cx, cy, cx + CELL, cy + CELL))
    px = tile.load()
    for y in range(CELL):
        for x in range(CELL):
            if px[x, y] == (255, 0, 255):
                px[x, y] = (30, 92, 46)
    x = 24 + (cell % 8) * 156
    y = 44 + (cell // 8) * 124
    img.paste(tile.resize((128, 96), Image.NEAREST), (x, y))
    d.rectangle([x, y, x + 127, y + 95], outline=(90, 100, 160))
    d.text((x, y + 100), label, fill=(255, 243, 214))
# zoom 4x contoh detail: rumput, tanah, dinding bata, daun
y0 = 44 + 11 * 124
d.text((24, y0), "ZOOM 3X DETAIL", fill=(255, 196, 84))
for i, cell in enumerate([0, 6, 15, 35, 49, 8]):
    cx, cy = (cell % 8) * CELL, (cell // 8) * CELL
    tile = atlas.crop((cx, cy, cx + CELL, cy + CELL))
    x = 24 + i * 208
    img.paste(tile.resize((192, 128), Image.NEAREST), (x, y0 + 24))
    d.text((x, y0 + 156), names[cell], fill=(255, 243, 214))
img.save(__file__.rsplit("/", 1)[0] + "/remake-tekstur.png")
print("remake-tekstur.png")
