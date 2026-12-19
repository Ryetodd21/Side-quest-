#!/usr/bin/env python3
"""Preview skematik Codixel Babi Hutan: gerombolan maks 6,
garuk tanah + garis seruduk, tabrak stun, daging mentah."""
from PIL import Image, ImageDraw, ImageFont
W,H=1280,760
img=Image.new('RGB',(W,H),(18,22,28)); d=ImageDraw.Draw(img)
F=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',22)
f=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',18)
def panel(x,y,w,h,t):
 d.rectangle([x,y,x+w,y+h],fill=(30,38,46),outline=(196,154,74),width=3)
 d.text((x+16,y+12),t,font=F,fill=(245,226,170))
def boar(cx,cy,s,young=False,windup=False,stun=False):
 body=(158,107,69) if young else (107,74,51); dark=(41,31,26); belly=(173,128,92); snout=(199,128,115)
 # legs gallop / scrape
 for dx,ph in [(-.34,1),(-.18,-1),(.28,-1),(.42,1)]:
  x=cx+dx*s; off=(ph*.10*s if not windup else (-.14*s if dx>0 else 0))
  d.rectangle([x-.06*s,cy+.22*s,x+.06*s,cy+.58*s],fill=body)
  d.rectangle([x-.05*s+off,cy+.52*s,x+.05*s+off,cy+.82*s],fill=belly)
  d.rectangle([x-.07*s+off,cy+.80*s,x+.08*s+off,cy+.88*s],fill=dark)
 if windup:
  for k in range(7): d.rectangle([cx+(.18+k*.07)*s,cy+(.78-k*.035)*s,cx+(.28+k*.07)*s,cy+(.86-k*.035)*s],fill=(209,173,122))
 # body/shoulder/belly
 d.rectangle([cx-.58*s,cy-.28*s,cx+.42*s,cy+.34*s],fill=body)
 d.rectangle([cx+.18*s,cy-.40*s,cx+.58*s,cy+.30*s],fill=body)
 d.rectangle([cx-.48*s,cy+.16*s,cx+.38*s,cy+.42*s],fill=belly)
 if young:
  for dx in (-.38,-.12,.14): d.rectangle([cx+dx*s,cy-.26*s,cx+(dx+.10)*s,cy+.34*s],fill=(235,199,148))
 else:
  for dx in (-.42,-.12,.18): d.rectangle([cx+dx*s,cy-.18*s,cx+(dx+.16)*s,cy+.18*s],fill=dark)
 # bristles
 for dx,h in [(-.48,.18),(-.28,.24),(-.05,.30),(.18,.38),(.38,.44)]:
  hh=h*(.45 if young else 1); d.polygon([(cx+dx*s,cy-.30*s),(cx+(dx+.09)*s,cy-(.30+hh)*s),(cx+(dx+.18)*s,cy-.30*s)],fill=dark)
 # tail curl
 d.line([(cx-.58*s,cy-.18*s),(cx-.78*s,cy-.34*s),(cx-.68*s,cy-.52*s)],fill=dark,width=max(3,int(.07*s)))
 # head wedge, cheek, ear, eye
 hy=cy+(.12*s if windup else -.02*s)
 d.rectangle([cx+.48*s,hy-.34*s,cx+.92*s,hy+.28*s],fill=body)
 d.rectangle([cx+.48*s,hy-.20*s,cx+.66*s,hy+.30*s],fill=dark)
 d.polygon([(cx+.54*s,hy-.32*s),(cx+.62*s,hy-.62*s),(cx+.76*s,hy-.34*s)],fill=body)
 d.rectangle([cx+.76*s,hy-.18*s,cx+.86*s,hy-.06*s],fill=(13,10,15))
 if windup: d.line([(cx+.70*s,hy-.28*s),(cx+.90*s,hy-.20*s)],fill=dark,width=5)
 # snout/nostril/jaw/tusk
 d.rectangle([cx+.88*s,hy-.10*s,cx+1.12*s,hy+.24*s],fill=snout)
 d.rectangle([cx+1.02*s,hy-.02*s,cx+1.10*s,hy+.10*s],fill=dark)
 d.rectangle([cx+.78*s,hy+.24*s,cx+1.02*s,hy+.36*s],fill=belly)
 if not young:
  d.polygon([(cx+.88*s,hy+.28*s),(cx+.98*s,hy-.08*s),(cx+1.02*s,hy+.28*s)],fill=(245,232,205))
 if stun:
  for dx in (-.2,.15,.5): d.text((cx+dx*s,cy-.85*s),'*',font=F,fill=(255,214,90))
panel(24,24,610,340,'GEROMBOLAN 3-6 • ANAK BERGARIS')
boar(205,190,120); boar(430,205,105); boar(300,285,62,young=True); boar(520,290,55,young=True)
d.text((48,322),'dewasa + anak • variasi ukuran • bulu kasar',font=f,fill=(220,235,220))
panel(658,24,598,340,'GARUK TANAH -> GARIS SERUDUK')
for x in range(690,1220,42): d.rectangle([x,292,x+34,300],fill=(255,120,60))
boar(835,190,125,windup=True)
d.polygon([(1180,250),(1225,292),(1180,334)],outline=(255,190,80),width=5)
d.text((682,322),'maks 2 bersamaan • sisanya mengitari',font=f,fill=(220,235,220))
panel(24,388,610,348,'TABRAK POHON/BATU = STUN')
d.rectangle([500,455,545,690],fill=(92,64,42)); d.ellipse([430,400,620,540],fill=(55,125,65))
boar(300,555,125,stun=True)
d.text((48,692),'seruduk terkunci • stun 1,35 dtk • terbuka dihajar',font=f,fill=(220,235,220))
panel(658,388,598,348,'DROP DAGING MENTAH')
# meat pixel cluster
d.polygon([(820,520),(960,455),(1080,540),(1010,665),(860,650)],fill=(178,55,62))
d.polygon([(875,535),(965,495),(1030,555),(975,625),(890,610)],fill=(222,105,105))
d.rectangle([930,545,990,590],fill=(245,225,200))
d.text((700,692),'1/elite 2 • masak 2=+5 HP • jual 4 koin • Tas+save',font=f,fill=(220,235,220))
out='art-preview/babi-hutan-preview.png'; img.save(out); print(out)
