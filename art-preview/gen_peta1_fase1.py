from PIL import Image, ImageDraw
W,H=960,720
im=Image.new('RGB',(W,H),(95,175,85)); d=ImageDraw.Draw(im)
def m(x,y): return ((x+6894)/12000*W,(y+4326)/9000*H)
# hills north/west/east
d.rectangle([0,0,W,m(0,-2200)[1]],fill=(105,145,95))
d.rectangle([0,0,m(-4200,0)[0],H],fill=(90,140,90))
d.rectangle([m(3300,0)[0],0,W,H],fill=(100,150,95))
# lake
pts=[]
for x in range(-3750,1480,100):
    y=90+650*((x+200)/2600)**2; pts.append(m(x,y))
pts += [m(1480,4674),m(-3750,4674)]
d.polygon(pts,fill=(45,120,205))
roads=[((-6894,-900),(-2626,-1072)),((-2626,-1072),(-2295,-648)),((-2295,-648),(-700,-260)),((-700,-260),(1002,-181)),((1002,-181),(2200,420)),((2200,420),(3240,1252)),((3240,1252),(5106,2100)),((-2626,-1072),(-3600,-4326)),((-900,-1900),(1750,-1550)),((1750,-1550),(3600,-2400)),((0,10),(1002,-181))]
for a,b in roads: d.line([m(*a),m(*b)],fill=(65,65,75),width=5)
nodes=[(-2626,-1072,'Limboto'),(-2295,-648,'Kayubulan'),(1002,-181,'Pentadio Barat'),(3240,1252,'Telaga Biru'),(0,10,'Dermaga (spawn)')]
for x,y,n in nodes:
    px,py=m(x,y); d.ellipse([px-7,py-7,px+7,py+7],fill=(240,200,80),outline=(0,0,0)); d.text((px+10,py-6),n,fill=(255,255,255),stroke_width=2,stroke_fill=(0,0,0))
d.text((18,16),'Peta 1:1 Fase 1 - Telaga Biru-Danau Limboto 12x9 km',fill=(255,255,255),stroke_width=2,stroke_fill=(0,0,0))
d.text((18,H-28),'(c) OpenStreetMap contributors - skematik, bukan screenshot in-game',fill=(255,255,255),stroke_width=2,stroke_fill=(0,0,0))
im.save('art-preview/peta1-fase1-preview.png')
