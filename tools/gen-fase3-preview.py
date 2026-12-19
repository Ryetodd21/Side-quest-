#!/usr/bin/env python3
"""Preview Fase 3 Danau Limboto: kelas bake OSM (air/jalan)
+ kanal navigasi + dermaga awal/selatan + rute quest.
Palet terbatas Codixel, nearest, tanpa gradien."""
import base64, math, re
from PIL import Image, ImageDraw
src = open('src/map1_data.rs').read()
seg = src.split('MAP1_CLASS_B64')[1].split(');')[0]
data = base64.b64decode(''.join(re.findall(r'"([A-Za-z0-9+/=]+)"', seg)))
def varint(d, i):
    v = s = 0
    while True:
        b = d[i]; i += 1; v |= (b & 127) << s
        if b < 128: return v, i
        s += 7
out = bytearray(); i = 0
while i < len(data):
    tok, i = varint(data, i)
    if tok % 2 == 0:
        ln = tok // 2; out += data[i:i+ln]; i += ln
    else:
        ln = tok // 2 + 4; off, i = varint(data, i)
        for _ in range(ln): out.append(out[-off])
grid = bytearray(6000*4500); pos = i = 0
while i < len(out):
    run, i = varint(out, i); c = out[i]; i += 1
    grid[pos:pos+run] = bytes([c])*run; pos += run
def cls(x, y): return grid[((y+4326)//2)*6000 + ((x+6894)//2)]
# jendela: dermaga awal (0,0) s/d dermaga selatan (660,2500)
X0, Y0, X1, Y1, S = -900, -300, 1100, 2750, 4
img = Image.new('RGB', ((X1-X0)//S, (Y1-Y0)//S), (86, 140, 74))
px = img.load()
COL = {0:(86,140,74), 1:(70,70,78), 2:(96,96,104), 3:(150,124,88), 4:(38,110,160)}
for j in range(img.height):
    for i in range(img.width):
        px[i, j] = COL[cls(X0+i*S, Y0+j*S)]
d = ImageDraw.Draw(img)
def P(x, y): return ((x-X0)//S, (y-Y0)//S)
d.rectangle([P(-2,0),P(8,175)],fill=(150,124,88))
d.rectangle([P(560,2498),P(692,2502)],fill=(150,124,88))
# kanal navigasi (authored) + rute quest
d.line([P(10,185), P(200,400), P(320,620)], fill=(80,200,230), width=3)
d.line([P(320,620), P(400,1500), P(540,2500)], fill=(255,210,80), width=2)
for (x, y, label) in [(0,0,'DERMAGA AWAL'), (660,2500,'DERMAGA SELATAN')]:
    a, b = P(x, y)
    d.rectangle([a-4, b-4, a+4, b+4], fill=(255,210,80), outline=(40,30,10))
    d.text((a+8, b-6), label, fill=(255,255,255))
d.text((8, 8), 'FASE 3 DANAU LIMBOTO - rute quest perahu', fill=(255,255,255))
img = img.resize((img.width*2, img.height*2), Image.NEAREST)
img.save('art-preview/fase3-danau-limboto-preview.png')
print(img.size)
