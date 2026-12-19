#!/usr/bin/env python3
# Preview skematik animasi+wajah Hana miko lincah (bukan
# render in-game): gait 4 fase, idle, tembak pendamping,
# hurt + wajah idle/combat/hurt dari TX_FACE_F atlas.rs.
import math, re
from PIL import Image, ImageDraw
src = open('src/atlas.rs').read()
m = re.search(r'TX_FACE_F => &\[(.*?)\],', src, re.S)
rows = re.findall(r'"([A-Za-z]{16})"', m.group(1))
PAL = {'S':(242,183,138),'s':(214,145,104),'K':(38,32,40),
 'W':(240,239,229),'w':(210,190,177),'V':(158,61,122),
 'e':(20,31,61),'X':(240,140,130),'M':(168,74,68)}
img = Image.new('RGB',(1200,520),(24,26,38)); d=ImageDraw.Draw(img)
TOP,BOT,RED,GOLD,INK,SKIN=(247,240,227),(204,51,64),(217,46,61),(240,191,74),(38,32,40),PAL['S']
def hana(cx,feet,phase,label,shoot=False,hurt=False,idle=False):
    bob = -abs(math.sin(phase*2))*8 if not idle else math.sin(phase)*2
    hip,sh,head = feet-80+bob,feet-130+bob,feet-160+bob
    for sgn in (-1,1):
        sw = math.sin(phase+(0 if sgn>0 else math.pi))*30
        lift = max(0,math.cos(phase+(0 if sgn>0 else math.pi)))*16
        knee=(cx+sgn*13+sw*.5,feet-42+bob*.5); foot=(cx+sgn*13+sw,feet-lift)
        d.line([cx+sgn*11,hip,*knee],fill=(150,40,50),width=12)
        d.line([*knee,*foot],fill=BOT,width=10)
    sway=math.sin(phase-1.1)*9  # hakama tertinggal fase
    d.polygon([(cx-20,hip+4),(cx+20,hip+4),(cx+30+sway,feet-30),(cx-30+sway,feet-30)],fill=BOT,outline=INK)
    d.line([cx-30+sway,feet-30,cx+30+sway,feet-30],fill=GOLD,width=4)
    d.polygon([(cx-22,hip+8),(cx+22,hip+8),(cx+18,sh),(cx-18,sh)],fill=TOP,outline=INK)
    d.line([cx-16,sh+4,cx+16,hip+2],fill=RED,width=5)  # selendang
    for sgn in (-1,1):
        lag=math.sin(phase-1.4)*(6 if sgn>0 else -6)
        px,py=cx+sgn*24,sh+6
        hx,hy=(cx+46,sh+18) if (shoot and sgn>0) else (cx+sgn*36,feet-72+bob+lag)
        d.line([px,py,hx,hy],fill=TOP,width=13)
        d.polygon([(hx-11,hy-4),(hx+11,hy-4),(hx+8+lag,hy+18),(hx-8+lag,hy+18)],fill=TOP,outline=RED)  # lengan kimono
        d.ellipse([hx-5,hy-5,hx+5,hy+5],fill=SKIN)
    if shoot: d.ellipse([cx+52,sh+10,cx+68,sh+26],fill=(255,210,90))
    d.rectangle([cx-16,head,cx+16,head+34],fill=SKIN,outline=INK)
    d.pieslice([cx-19,head-14,cx+19,head+18],180,360,fill=(79,46,38),outline=INK)
    for sgn in (-1,1):  # ekor pita merah tertinggal
        rw=math.sin(phase-1.7)*(8 if sgn>0 else -8)
        d.polygon([(cx+sgn*14,head-8),(cx+sgn*24,head-4),(cx+sgn*26+rw,head+34),(cx+sgn*16+rw,head+30)],fill=RED,outline=INK)
        d.ellipse([cx+sgn*14-5,head-13,cx+sgn*14+5,head-3],fill=GOLD)
    if hurt:
        d.line([cx-11,head+16,cx-4,head+16],fill=INK,width=3)
        d.line([cx+4,head+16,cx+11,head+16],fill=INK,width=3)
        d.ellipse([cx-4,head+24,cx+4,head+32],fill=(115,41,36))
    else:
        d.line([cx-12,head+12,cx-4,head+11],fill=INK,width=2)
        d.line([cx+12,head+12,cx+4,head+11],fill=INK,width=2)
        for sgn in (-1,1):
            d.ellipse([cx+sgn*8-4,head+14,cx+sgn*8+4,head+23],fill=(107,41,122))
            d.ellipse([cx+sgn*8-1,head+15,cx+sgn*8+2,head+18],fill=(255,255,255))
        d.line([cx-3,head+28,cx+3,head+28],fill=(168,74,68),width=3)
    d.text((cx-28,feet+14),label,fill=(220,225,240))
for i,ph in enumerate([0,1.57,3.14,4.71]):
    hana(110+i*170,400,ph,f"gait {i+1}")
hana(790,400,0.6,"idle",idle=True)
hana(960,400,1.2,"Bantu",shoot=True)
hana(1120,400,0.4,"hurt",hurt=True)
# wajah atlas + ekspresi
for k,(lab,expr) in enumerate([("idle",0),("combat",1),("hurt",2)]):
    x0,y0=60+k*150,18
    for y,row in enumerate(rows):
        for x,ch in enumerate(row):
            d.rectangle([x0+x*7,y0+y*7,x0+x*7+6,y0+y*7+6],fill=PAL.get(ch,SKIN))
    if expr==1:
        d.line([x0+18,y0+40,x0+42,y0+46],fill=INK,width=4)
        d.line([x0+94,y0+40,x0+70,y0+46],fill=INK,width=4)
    if expr==2:
        d.line([x0+20,y0+52,x0+42,y0+52],fill=INK,width=4)
        d.line([x0+70,y0+52,x0+92,y0+52],fill=INK,width=4)
        d.ellipse([x0+48,y0+76,x0+64,y0+94],fill=(115,41,36))
    d.text((x0+30,y0+118),lab,fill=(220,225,240))
d.text((560,40),"Hana miko lincah: gait ringan, pita/lengan/hakama secondary",fill=(220,225,240))
img.save('art-preview/animasi-wajah-hana-preview.png')
print('preview ok')
