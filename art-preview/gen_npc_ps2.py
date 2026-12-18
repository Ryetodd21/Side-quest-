from PIL import Image, ImageDraw
W,H=1200,675; im=Image.new('RGB',(W,H),(24,28,36)); d=ImageDraw.Draw(im)
d.text((40,30),"NPC PS2 - Balai Dermaga anti-tumpuk",fill=(240,220,170))
# before pile
d.text((40,80),"SEBELUM: target 1-4 m, label semua",fill=(255,160,140))
for i in range(10):
    x,y=180+(i%3)*28,300+(i//3)*24
    d.rectangle([x,y,x+22,y+44],fill=(90,120,180))
    d.rectangle([x-30,y-28,x+70,y-6],fill=(20,18,30)); d.text((x-26,y-24),f"Bu {i}",fill=(255,255,255))
# after slots
d.text((620,80),"SESUDAH: slot 2,2-8,8 m, label maks 6 <=12 m",fill=(170,255,190))
import math
for i in range(12):
    a=(100+i*37)*2.399963; r=(2.2+(i%7)*1.1)*26
    x,y=900+math.cos(a)*r,360+math.sin(a)*r*0.62
    d.rectangle([x,y,x+22,y+44],fill=(90,180,120))
    if i<6:
        d.rectangle([x-26,y-28,x+56,y-6],fill=(20,18,30)); d.text((x-22,y-24),f"Bu {i}",fill=(255,255,255))
d.text((40,610),"Sim LOD Near<=40 tiap frame, Mid<=64 /4, Far<=95 /8, >95 dorman | cap aktif 24 | spatial hash sel 2 m | separasi 1,38 m",fill=(220,225,235))
d.text((40,635),"Hostile/fokus tidak diturunkan. Skala nyata dipertahankan (Muse 182 cm).",fill=(220,225,235))
im.save('art-preview/npc-ps2-preview.png'); print('preview ok')
