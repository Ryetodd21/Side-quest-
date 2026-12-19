#!/usr/bin/env python3
"""Preview skeleton Muse: H twist, V atas->bawah, spin badan.
Skematik dari angka rig.rs weapon_motion, bukan render in-game."""
from PIL import Image, ImageDraw
import math
W,H=960,420
img=Image.new("RGB",(W,H),(18,20,32)); d=ImageDraw.Draw(img)
def person(cx,cy,chest_yaw,pitch,body_yaw,hand,label):
    # kaki pivot, pelvis, spine 2 segmen, chest, neck, head
    hip=(cx,cy-90); chest=(cx+chest_yaw*40,cy-170+pitch*30)
    spine=((hip[0]+chest[0])/2+chest_yaw*15,(hip[1]+chest[1])/2)
    head=(chest[0]-chest_yaw*18,cy-215+pitch*18)
    for sgn in(-1,1):
        foot=(cx+sgn*34+math.sin(body_yaw)*sgn*20,cy)
        knee=((hip[0]+foot[0])/2+14,(hip[1]+foot[1])/2)
        d.line([hip,knee,foot],fill=(150,160,185),width=9)
        d.line([foot,(foot[0]+16,foot[1])],fill=(90,95,115),width=6) # toe
    d.line([hip,spine,chest],fill=(190,198,220),width=13)
    d.line([chest,head],fill=(220,190,160),width=8)
    d.ellipse([head[0]-20,head[1]-24,head[0]+20,head[1]+20],fill=(232,200,170),outline=(120,130,160),width=3)
    for sgn in(-1,1): # clavicle-shoulder-elbow-wrist-finger
        sh=(chest[0]+sgn*42,chest[1]+6)
        hd=(cx+hand[0]+sgn*10,cy+hand[1])
        el=((sh[0]+hd[0])/2+sgn*26,(sh[1]+hd[1])/2+22)
        d.line([chest,sh,el,hd],fill=(170,180,205),width=8)
        d.ellipse([hd[0]-7,hd[1]-7,hd[0]+7,hd[1]+7],fill=(240,210,120))
    tip=(cx+hand[0]+math.sin(body_yaw+chest_yaw)*95,cy+hand[1]-70+abs(pitch)*40)
    d.line([(cx+hand[0],cy+hand[1]),tip],fill=(225,232,245),width=7)
    d.text((cx-70,cy+22),label,fill=(235,238,250))
person(160,330,-0.9,0.15,0,(-55,-120),"H ancang twist")
person(380,330,0.9,0.25,0,(60,-110),"H aksi twist")
person(600,330,0.1,-0.38,0,(5,-265),"V tangan atas")
person(760,330,0.1,0.67,0,(15,-95),"V slam bawah")
person(880,330,0.3,0.2,3.1,(0,-130),"spin badan")
d.text((24,18),"Rig sendi Muse - pelvis/spine/chest/clavicle/elbow/wrist/finger/hip/knee/ankle/toe",fill=(255,220,140))
img.save("art-preview/rig-sendi-muse-preview.png")
print("ok")
