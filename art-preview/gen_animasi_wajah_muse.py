#!/usr/bin/env python3
# Preview skematik animasi+wajah Muse berzirah (bukan render in-game):
# gait 4 fase, idle napas, guard, hurt + wajah idle/combat/hurt
# dari peta TX_FACE atlas.rs apa adanya.
import re
from PIL import Image, ImageDraw

src = open('src/atlas.rs').read()
m = re.search(r'TX_FACE => &\[(.*?)\],', src, re.S)
rows = re.findall(r'"([A-Za-z]{16})"', m.group(1))
PAL = {'S': (242,183,138), 's': (214,145,104), 'K': (38,32,40),
       'W': (240,239,229), 'E': (43,79,158), 'e': (20,31,61),
       'X': (240,140,130), 'M': (168,74,68)}
W, H = 1200, 520
img = Image.new('RGB', (W, H), (24, 26, 38))
d = ImageDraw.Draw(img)
STEEL, STEEL_D, GOLD, TAB = (153,168,194), (92,102,128), (240,191,74), (46,87,173)
SKIN, INK = PAL['S'], PAL['K']

def knight(cx, feet, phase, label, crouch=0, lean=0, guard=False, hurt=False):
    bob = -abs(__import__('math').sin(phase*2))*6 + crouch
    hip_y, sh_y, head_y = feet-78+bob, feet-128+bob, feet-158+bob
    lx = lean
    for sgn in (-1, 1):  # kaki gait lawan fase
        sw = __import__('math').sin(phase + (0 if sgn > 0 else 3.14159))*26
        knee = (cx+sgn*14+sw*0.5+lx*0.3, feet-40+bob*0.5)
        foot = (cx+sgn*14+sw, feet-max(0, __import__('math').cos(phase+(0 if sgn>0 else 3.14159)))*12)
        d.line([cx+sgn*12, hip_y, *knee], fill=STEEL_D, width=13)
        d.line([*knee, *foot], fill=STEEL, width=11)
        d.ellipse([knee[0]-7, knee[1]-7, knee[0]+7, knee[1]+7], fill=(210,222,240))
    # tabard berayun tertinggal fase
    sway = __import__('math').sin(phase-1.2)*7
    d.polygon([(cx-13+lx, sh_y+8), (cx+13+lx, sh_y+8),
               (cx+11+sway, feet-34), (cx-11+sway, feet-34)], fill=TAB)
    d.line([cx+lx, sh_y+8, cx+sway, feet-34], fill=GOLD, width=3)
    d.polygon([(cx-26+lx, hip_y+6), (cx+26+lx, hip_y+6),
               (cx+21+lx, sh_y), (cx-21+lx, sh_y)], fill=STEEL, outline=INK)
    for sgn in (-1, 1):  # pauldrons lag + lengan
        lag = __import__('math').sin(phase-1.1)*(4 if sgn > 0 else -4)
        px, py = cx+sgn*30+lx, sh_y+4+lag
        d.ellipse([px-17, py-13, px+17, py+13], fill=STEEL, outline=INK)
        d.ellipse([px-18, py+6, px+18, py+20], fill=STEEL_D, outline=INK)
        hx = cx+sgn*(34 if not guard else 16)+lx
        hy = feet-70+bob if not guard else feet-105+bob
        d.line([px, py+10, hx, hy], fill=STEEL_D, width=11)
    if guard:  # tameng depan
        d.polygon([(cx+8, sh_y+2), (cx+44, sh_y+10), (cx+38, feet-52),
                   (cx+14, feet-40)], fill=STEEL, outline=GOLD)
    # kepala + helm terbuka + wajah
    hx = cx+lx*1.2
    d.rectangle([hx-16, head_y, hx+16, head_y+34], fill=SKIN, outline=INK)
    d.pieslice([hx-19, head_y-16, hx+19, head_y+16], 180, 360, fill=STEEL, outline=INK)
    d.rectangle([hx-19, head_y+2, hx+19, head_y+8], fill=STEEL_D)
    d.polygon([(hx-3, head_y-22), (hx+3, head_y-22), (hx, head_y-8)], fill=GOLD)
    if hurt:
        d.line([hx-11, head_y+16, hx-4, head_y+16], fill=INK, width=3)
        d.line([hx+4, head_y+16, hx+11, head_y+16], fill=INK, width=3)
        d.ellipse([hx-4, head_y+25, hx+4, head_y+32], fill=(115,41,36))
    else:
        d.line([hx-12, head_y+13, hx-4, head_y+15], fill=INK, width=3)
        d.line([hx+12, head_y+13, hx+4, head_y+15], fill=INK, width=3)
        d.ellipse([hx-10, head_y+16, hx-5, head_y+21], fill=INK)
        d.ellipse([hx+5, head_y+16, hx+10, head_y+21], fill=INK)
        d.line([hx-5, head_y+28, hx+5, head_y+28], fill=(140,64,56), width=3)
    d.text((cx-34, feet+10), label, fill=(230, 230, 240))

import math
for i, ph in enumerate([0, math.pi/2, math.pi, 3*math.pi/2]):
    knight(110+i*170, 300, ph, f'gait {i+1}')
knight(790, 300, 0, 'idle napas')
knight(960, 300, 0.4, 'guard', crouch=10, lean=6, guard=True)
knight(1110, 300, 0, 'hurt', crouch=6, lean=-10, hurt=True)
# wajah TX_FACE zoom x9: idle / combat / hurt overlay
for k, lab in enumerate(['wajah idle', 'wajah combat', 'wajah hurt']):
    ox, oy, sc = 90+k*300, 360, 8
    for y, row in enumerate(rows):
        for x, ch in enumerate(row):
            d.rectangle([ox+x*sc, oy+y*sc, ox+x*sc+sc-1, oy+y*sc+sc-1],
                        fill=PAL.get(ch, SKIN))
    if k == 1:
        d.rectangle([ox+16, oy+24, ox+56, oy+31], fill=INK)
        d.rectangle([ox+72, oy+24, ox+112, oy+31], fill=INK)
    if k == 2:
        d.rectangle([ox+16, oy+44, ox+56, oy+51], fill=INK)
        d.rectangle([ox+72, oy+44, ox+112, oy+51], fill=INK)
        d.rectangle([ox+52, oy+88, ox+76, oy+108], fill=(115, 41, 36))
    d.text((ox, oy+132), lab, fill=(230, 230, 240))
img.save('art-preview/animasi-wajah-muse-preview.png')
print('ok', len(rows))
