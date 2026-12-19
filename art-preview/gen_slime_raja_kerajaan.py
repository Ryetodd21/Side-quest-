#!/usr/bin/env python3
"""Preview Codixel: Slime, anak pecah, Raja Slime Rage,
lompatan tinggi, dan peta Kerajaan Slime (skematik pixel)."""
from PIL import Image, ImageDraw, ImageFont
import math, os

W, H = 1280, 760
img = Image.new("RGB", (W, H), (18, 22, 28))
d = ImageDraw.Draw(img)
try:
    F = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 22)
    f = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 18)
except Exception:
    F = f = ImageFont.load_default()

def panel(x, y, w, h, title):
    d.rectangle([x, y, x+w, y+h], fill=(30, 38, 46), outline=(196, 154, 74), width=3)
    d.text((x+16, y+12), title, font=F, fill=(245, 226, 170))

def slime(cx, cy, s, body, dark, lite, king=False, rage=False, squash=0.0):
    w = s*(1+squash); h = s*(1-squash*0.7)
    d.ellipse([cx-w, cy+h*0.55, cx+w, cy+h*0.82], fill=dark)
    d.ellipse([cx-w*0.88, cy-h*0.55, cx+w*0.88, cy+h*0.72], fill=body)
    d.ellipse([cx-w*0.58, cy-h*0.92, cx+w*0.58, cy+h*0.18], fill=lite)
    d.ellipse([cx-w*0.48, cy-h*0.78, cx-w*0.12, cy-h*0.42], fill=(235,255,190))
    core = (255,70,45) if rage else (255,205,80) if king else (205,255,120)
    d.ellipse([cx-s*0.18, cy+s*0.05, cx+s*0.18, cy+s*0.42], fill=core)
    for sgn in (-1, 1):
        ex = cx+sgn*s*0.34
        d.ellipse([ex-s*0.09, cy-s*0.28, ex+s*0.09, cy+s*0.02], fill=(12,18,22))
        d.rectangle([ex-s*0.03, cy-s*0.24, ex+s*0.02, cy-s*0.16], fill=(255,255,240))
        if rage:
            d.line([ex-s*0.16, cy-s*0.42, ex+s*0.14, cy-s*0.30], fill=(20,10,10), width=7)
    d.arc([cx-s*0.22, cy+s*0.02, cx+s*0.22, cy+s*0.34], 15, 165, fill=(20,40,25), width=5)
    if king:
        gold=(245,190,65)
        d.rectangle([cx-s*0.55, cy-h*1.02, cx+s*0.55, cy-h*0.86], fill=gold)
        for dx,hh in ((-0.42,0.34),(0,0.5),(0.42,0.34)):
            x=cx+dx*s
            d.polygon([(x-s*0.14,cy-h*0.98),(x,cy-h*(0.98+hh)),(x+s*0.14,cy-h*0.98)], fill=gold)
        d.ellipse([cx-10,cy-h*1.0,cx+10,cy-h*0.82], fill=(255,70,110))
    if rage:
        for k in range(6):
            a=k*1.05
            x=cx+math.cos(a)*s*1.05; y=cy-s*0.75+math.sin(a*2)*18
            d.polygon([(x,y-18),(x+12,y+10),(x-12,y+10)], fill=(255,105,45))

panel(24,24,390,330,"SLIME — gel squash-stretch")
slime(150,205,92,(86,205,92),(38,120,62),(150,240,120),squash=0.12)
slime(315,225,52,(130,235,105),(55,150,70),(190,255,150))
d.text((48,312),"inti + gelembung + wajah hadap",font=f,fill=(220,235,220))

panel(438,24,390,330,"PECAH SEKALI -> 2 ANAK")
slime(535,170,68,(86,205,92),(38,120,62),(150,240,120),squash=0.25)
d.text((615,145),"=>",font=F,fill=(255,220,120))
slime(715,205,46,(130,235,105),(55,150,70),(190,255,150))
slime(790,245,46,(130,235,105),(55,150,70),(190,255,150))
d.text((462,312),"anak gen-1 tidak pecah lagi • cap 4",font=f,fill=(220,235,220))

panel(852,24,404,330,"RAJA SLIME — RAGE x1,5")
slime(1055,215,105,(92,190,215),(45,105,150),(150,235,225),king=True,rage=True)
d.rectangle([900,306,1210,322],fill=(70,20,20))
d.rectangle([900,306,1055,322],fill=(220,45,45))
d.text((900,282),"HP 2x Slime • Rage HP <= 50%",font=f,fill=(255,220,190))

panel(24,378,600,358,"LOMPATAN TINGGI MENGEJAR")
for x in range(60,590,28):
    d.rectangle([x,650,x+24,668],fill=(74,128,72))
pts=[]
for i in range(41):
    t=i/40; x=90+t*430; y=640-4*t*(1-t)*190; pts.append((x,y))
d.line(pts,fill=(255,220,120),width=4)
slime(90,610,48,(86,205,92),(38,120,62),(150,240,120),squash=0.3)
slime(305,455,52,(86,205,92),(38,120,62),(150,240,120),squash=-0.15)
d.ellipse([455,625,590,680],outline=(255,70,50),width=6)
d.ellipse([500,640,545,665],outline=(255,180,80),width=4)
d.text((48,690),"telegraph cincin target • parabola • AoE kecil • parry/block",font=f,fill=(220,235,220))

panel(648,378,608,358,"KERAJAAN SLIME — peta wilayah")
# top-down: plaza, palace north, pools, fence, gate, road
x0,y0=700,455
d.rectangle([x0,y0,x0+500,y0+220],fill=(150,145,125))
d.rectangle([x0,y0,x0+500,y0+52],fill=(80,185,205))      # istana gel
for dx in (25,440):
    d.rectangle([x0+dx,y0-24,x0+dx+55,y0+55],fill=(105,225,180))
d.rectangle([x0+222,y0+8,x0+278,y0+42],fill=(245,190,65)) # tahta
d.ellipse([x0+55,y0+105,x0+180,y0+175],fill=(70,220,130))  # kolam
d.ellipse([x0+320,y0+105,x0+445,y0+175],fill=(70,220,130))
d.rectangle([x0,y0,x0+500,y0+220],outline=(105,72,40),width=8)
d.rectangle([x0+225,y0+205,x0+275,y0+285],fill=(190,160,110)) # gerbang+jalan
d.rectangle([x0+355,y0+72,x0+390,y0+102],fill=(150,95,45),outline=(245,190,65),width=4) # peti
slime(x0+250,y0+105,34,(92,190,215),(45,105,150),(150,235,225),king=True)
slime(x0+120,y0+205,24,(86,205,92),(38,120,62),(150,240,120))
slime(x0+380,y0+205,24,(86,205,92),(38,120,62),(150,240,120))
d.text((672,690),"istana/tahta gel • 2 kolam • gerbang • jalan • peti 80 koin",font=f,fill=(220,235,220))

out=os.path.join(os.path.dirname(__file__),"slime-raja-kerajaan-preview.png")
img.save(out)
print(out)
