#!/usr/bin/env python3
# Preview skematik greatsword dua tangan (bukan render in-game):
# model bilah besar, pose horizontal/vertikal/berputar,
# angin tipis saat ayun, darah+besi hanya saat kena.
import math
from PIL import Image, ImageDraw
img=Image.new('RGB',(1200,560),(24,26,38)); d=ImageDraw.Draw(img)
STEEL=(205,218,232); EDGE=(245,248,252); DARK=(52,50,66); GOLD=(217,170,80)
RED=(170,40,45); SKIN=(242,183,138); ARMOR=(150,160,178); WIND=(200,225,245)
def hero(cx,feet,label):
    d.text((cx-70,feet+16),label,fill=(240,235,220))
    d.rectangle([cx-16,feet-150,cx+16,feet-118],fill=SKIN,outline=DARK) # wajah
    d.arc([cx-20,feet-158,cx+20,feet-112],180,360,fill=ARMOR,width=8) # helm terbuka
    d.polygon([(cx-24,feet-118),(cx+24,feet-118),(cx+18,feet-58),(cx-18,feet-58)],fill=ARMOR,outline=DARK)
    d.polygon([(cx-10,feet-116),(cx+10,feet-116),(cx+13,feet-40),(cx-13,feet-40)],fill=(40,90,160)) # tabard Karawo
    for sgn in (-1,1):
        d.line([cx+sgn*12,feet-58,cx+sgn*16,feet],fill=DARK,width=11)
    d.ellipse([cx-38,feet-126,cx-14,feet-102],fill=ARMOR,outline=DARK) # pauldrons
    d.ellipse([cx+14,feet-126,cx+38,feet-102],fill=ARMOR,outline=DARK)
def sword(hx,hy,ang,length=150):
    dx,dy=math.cos(ang),-math.sin(ang); px,py=-dy,dx
    d.line([hx-dx*34,hy-dy*34,hx,hy],fill=(110,35,40),width=9) # gagang panjang
    d.ellipse([hx-dx*40-7,hy-dy*40-7,hx-dx*40+7,hy-dy*40+7],fill=GOLD,outline=DARK)
    d.line([hx+px*26,hy+py*26,hx-px*26,hy-py*26],fill=DARK,width=7) # crossguard
    tip=(hx+dx*length,hy+dy*length)
    d.polygon([(hx+px*9,hy+py*9),(hx-px*9,hy-py*9),
               (tip[0]-px*4,tip[1]-py*4),(tip[0]+px*4,tip[1]+py*4)],fill=STEEL,outline=DARK)
    d.line([hx+dx*10,hy+dy*10,tip[0]-dx*14,tip[1]-dy*14],fill=DARK,width=3) # fuller
    d.line([hx+px*7,hy+py*7,tip[0],tip[1]],fill=EDGE,width=2)
    return tip
def arms(cx,feet,hx,hy):
    for sx in (cx-26,cx+26):
        d.line([sx,feet-112,(sx+hx)//2,feet-84],fill=ARMOR,width=12)
        d.line([(sx+hx)//2,feet-84,hx,hy],fill=ARMOR,width=10)
    d.ellipse([hx-8,hy-8,hx+8,hy+8],fill=SKIN,outline=DARK)
    d.ellipse([hx-20,hy+2,hx-5,hy+17],fill=SKIN,outline=DARK) # tangan kiri grip
# model
d.text((30,24),"MODEL: bilah 1,58 m, gagang panjang, tanpa tameng",fill=(240,235,220))
sword(70,150,0.12,300)
# horizontal
hero(210,470,"HORIZONTAL Sapuan Kanan"); arms(210,470,258,392); sword(258,392,0.05)
for i in range(5): d.arc([90,300,360,470],-30+i*4,35+i*4,fill=WIND,width=2)
# vertikal
hero(520,470,"VERTIKAL Tebasan Vertikal"); arms(520,470,548,330); sword(548,330,1.35)
for i in range(4): d.line([585+i*10,190,600+i*10,330],fill=WIND,width=2)
# berputar
hero(830,470,"BERPUTAR Putaran Baja"); arms(830,470,880,388); sword(880,388,-0.5)
d.ellipse([720,300,950,470],outline=WIND,width=2); d.ellipse([740,315,930,455],outline=WIND,width=1)
# kena
d.text((990,300),"HANYA SAAT KENA:",fill=(240,235,220))
for i in range(14):
    a=i*0.45; r=26+(i%4)*13
    d.line([1060,390,1060+math.cos(a)*r,390+math.sin(a)*r],fill=RED,width=4)
for i in range(9):
    a=i*0.7+0.3; r=48+(i%3)*16
    d.line([1060,390,1060+math.cos(a)*r,390+math.sin(a)*r],fill=(255,160,60),width=3)
d.text((975,470),"darah + percikan besi",fill=(240,200,190))
d.text((30,520),"Ayunan: hanya angin tipis + suara berat rekaman CC0 | Hitstop kena 45 ms, finisher 70 ms | Guard/parry bilah",fill=(200,210,225))
img.save('art-preview/greatsword-dua-tangan-preview.png')
print('preview ok')
