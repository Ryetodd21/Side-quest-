from PIL import Image, ImageDraw
W,H=1200,675; im=Image.new('RGB',(W,H),(16,24,32)); d=ImageDraw.Draw(im)
# horizon bands
for i,(y,c) in enumerate([(430,(70,120,70)),(360,(60,105,75)),(290,(80,110,90)),(210,(110,130,130)),(120,(140,160,175))]):
    d.rectangle([0,y,W,H],fill=c)
# lake
d.polygon([(0,500),(500,470),(900,520),(1200,500),(1200,675),(0,675)],fill=(50,110,160))
# hlod hills + impostor trees + merged houses
for x in range(40,1200,90):
    d.polygon([(x,300),(x+35,210),(x+70,300)],fill=(45,90,60))
for x in range(700,1150,70):
    d.rectangle([x,330,x+44,375],fill=(220,210,190)); d.polygon([(x-4,330),(x+22,305),(x+48,330)],fill=(130,70,50))
# lod1 houses, lod0 house+tree detailed
for x in range(80,520,110):
    d.rectangle([x,400,x+70,470],fill=(235,225,200)); d.polygon([(x-6,400),(x+35,360),(x+76,400)],fill=(160,70,50))
d.rectangle([880,430,1030,560],fill=(245,238,215)); d.polygon([(860,430),(955,350),(1050,430)],fill=(175,75,50))
d.rectangle([930,480,980,560],fill=(90,60,40))
d.rectangle([180,470,205,600],fill=(90,60,40)); d.ellipse([90,330,300,510],fill=(50,130,70))
# muse 182cm scale bar
d.rectangle([620,470,645,600],fill=(60,70,110)); d.ellipse([615,430,650,475],fill=(240,200,170))
d.line([600,430,600,600],fill=(255,220,80),width=4); d.text((560,405),"Muse 182 cm",fill=(255,220,80))
for txt,x,y in [("HLOD sector 256 m\n1 draw, tanpa shadow",760,180),("LOD1 sederhana",120,300),("LOD0 detail dekat",850,600),("LOD+HLOD tier jarak (Sedang: 44 m / 120 m / horizon 440 m)",40,30)]:
    d.multiline_text((x,y),txt,fill=(255,255,255))
im.save('art-preview/lod-hlod-preview.png'); print('ok')
