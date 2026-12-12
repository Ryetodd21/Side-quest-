#!/usr/bin/env python3
"""Karakter v2 Muse N One: siluet diauthor per karakter di grid
48x72, bidang nilai + ramp hue-shift, outline selektif.
Bukan template recolor: proporsi/pose/properti beda per orang."""
from PIL import Image, ImageDraw

W,H=48,72
def C(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))+(255,)
INK=C("#241d2e"); SKIN=C("#f6c79b"); SKIN2=C("#e0a075"); SKIN3=C("#c97e56")
WHITE=C("#fff6e8"); CREAM=C("#e3d3ba"); GOLD=C("#f0b84e"); GOLD2=C("#c9862e")
RED=C("#d93a42"); RED2=C("#96222e"); BLUSH=C("#efa08e"); MOUTH=C("#a84a44")
EYE=C("#2b4f9e"); EYE2=C("#141f3d"); BROWN=C("#7a5233"); DBROWN=C("#4a3226")

def canvas(): return Image.new("RGBA",(W,H),(0,0,0,0))
def poly(d,pts,fill,outline=INK): d.polygon(pts,fill=fill,outline=outline)
def line(d,pts,fill,w=1): d.line(pts,fill=fill,width=w)
def px(d,x,y,c): d.point((x,y),fill=c)
def rect(d,x0,y0,x1,y1,c): d.rectangle([x0,y0,x1,y1],fill=c)

def face(d,cx=24,top=17,female=False,old=False,skin=SKIN,skin2=SKIN2):
    # wajah bertaper: dahi lebar -> dagu sempit
    poly(d,[(cx-9,top),(cx+9,top),(cx+8,top+9),(cx+5,top+14),
            (cx+2,top+16),(cx-2,top+16),(cx-5,top+14),(cx-8,top+9)],skin)
    # bidang bayangan kanan + rahang
    poly(d,[(cx+5,top+2),(cx+9,top),(cx+8,top+9),(cx+5,top+14),
            (cx+2,top+16),(cx+4,top+10)],skin2,outline=None)
    # mata tinggi: lash, iris gradasi, kilau ganda
    for s in (-1,1):
        ex=cx+s*5
        rect(d,ex-2,top+6,ex+2,top+6,INK)
        rect(d,ex-2,top+7,ex+1,top+10,EYE)
        rect(d,ex-1,top+9,ex+1,top+10,EYE2)
        px(d,ex-1,top+7,WHITE); px(d,ex+1,top+10,WHITE)
        if female: px(d,ex+s*3,top+6,INK); px(d,ex+s*3,top+7,INK)
        # alis
        line(d,[(ex-2,top+4),(ex+2,top+4 if not old else top+5)],
             C("#8a8f9c") if old else DBROWN)
    px(d,cx,top+11,skin3:=SKIN3)
    # mulut + blush strip
    line(d,[(cx-2,top+13),(cx+1,top+13)],MOUTH)
    for s in (-1,1):
        for i in range(3): px(d,cx+s*(7+i%2),top+11+i//2,BLUSH)

def neck_collar(d,cx=24,y=33,inner=WHITE):
    rect(d,cx-3,y,cx+3,y+3,SKIN2)
    poly(d,[(cx-4,y+2),(cx+4,y+2),(cx,y+8)],inner)

def muse(outfit=0):
    im=canvas(); d=ImageDraw.Draw(im)
    tops=[(C("#4163c2"),C("#2c448c"),C("#1f3268")),
          (C("#c2453d"),C("#96222e"),C("#6e1620")),
          (C("#4d9a5f"),C("#35734a"),C("#245236")),
          (C("#3a3f52"),C("#262a3a"),C("#171a26"))]
    bots=[(C("#39466e"),C("#252f4c")),(C("#5a3a3a"),C("#3d2626")),
          (C("#5d5232"),C("#403a22")),(C("#23232e"),C("#14141c"))]
    A,a,b=tops[outfit]; P,p=bots[outfit]
    HAIR=C("#2e2a4a"); HAIRL=C("#6268a8"); HAIRD=C("#1d1a33")
    # ekor hachimaki kanan mengalir
    poly(d,[(36,13),(44,10),(42,15),(45,17),(37,18)],RED)
    poly(d,[(36,16),(42,17),(40,21),(36,19)],RED2)
    # rambut belakang + spike asimetris
    poly(d,[(24,1),(27,6),(33,3),(34,9),(40,7),(39,14),(42,18),
            (37,20),(36,30),(33,26),(33,16),(15,16),(15,26),
            (12,30),(11,20),(6,18),(9,13),(7,7),(13,9),(14,3),
            (19,7),(21,2)],HAIR)
    # helai highlight kiri + bayangan kanan
    poly(d,[(13,9),(17,6),(15,14),(11,18),(9,13)],HAIRL,outline=None)
    poly(d,[(34,9),(39,14),(37,20),(34,16)],HAIRD,outline=None)
    for x,y in [(15,10),(16,12),(14,14),(18,8)]: px(d,x,y,HAIRL)
    # topknot
    poly(d,[(22,4),(26,0),(28,4),(26,7),(22,7)],HAIRD)
    line(d,[(23,2),(25,5)],HAIRL)
    # hachimaki
    poly(d,[(11,13),(37,13),(37,17),(11,17)],RED)
    rect(d,11,16,37,17,RED2); px(d,24,15,WHITE); px(d,13,14,C("#f28a8a"))
    face(d,top=17)
    # fringe bergerigi di dahi
    for x0,x1,y in [(14,19,19),(20,24,18),(25,29,19),(30,34,18)]:
        poly(d,[(x0,17),(x1,17),((x0+x1)//2,y)],HAIR,outline=None)
    # gi: bahu miring -> pinggang, lengan lebar menyambung
    poly(d,[(14,35),(34,35),(36,50),(33,54),(15,54),(12,50)],A)  # torso
    poly(d,[(26,35),(34,35),(36,50),(33,54),(26,54)],a,outline=None)
    poly(d,[(14,35),(10,38),(5,48),(6,55),(13,55),(15,46)],A)   # lengan kiri
    poly(d,[(34,35),(38,38),(43,48),(42,55),(35,55),(33,46)],a) # lengan kanan
    poly(d,[(6,52),(13,52),(13,55),(6,55)],b,outline=None)      # manset
    poly(d,[(35,52),(42,52),(42,55),(35,55)],b,outline=None)
    rect(d,8,56,11,59,SKIN); rect(d,37,56,40,59,SKIN)           # tangan
    neck_collar(d,y=33)
    line(d,[(19,36),(26,46)],b); line(d,[(29,36),(24,44)],b)    # kerah silang
    line(d,[(17,42),(16,52)],a); line(d,[(31,42),(32,52)],b)    # lipatan
    # obi + katana di pinggang kiri
    rect(d,14,52,34,56,RED); rect(d,14,55,34,56,RED2)
    rect(d,22,52,26,56,GOLD); px(d,23,53,WHITE)
    poly(d,[(15,53),(2,59),(1,62),(14,58)],DBROWN)
    line(d,[(13,55),(3,60)],GOLD2)              # sarung
    rect(d,12,52,16,55,BROWN); px(d,13,53,GOLD)                 # gagang
    # hakama lipat berplane + belahan kaki
    poly(d,[(15,57),(33,57),(37,70),(26,70),(24,62),(22,70),(11,70)],P)
    for x in (17,21,27,31): line(d,[(x,58),(x-1,69)],p)
    poly(d,[(26,57),(33,57),(37,70),(26,70)],p,outline=None)
    line(d,[(12,69),(36,69)],p)
    # tabi + sandal
    poly(d,[(13,70),(21,70),(22,72),(12,72)],WHITE)
    poly(d,[(27,70),(35,70),(36,72),(26,72)],WHITE)
    rect(d,12,71,22,71,BROWN); rect(d,26,71,36,71,BROWN)
    return im

def hana(outfit=0):
    im=canvas(); d=ImageDraw.Draw(im)
    hak=[(RED,RED2),(C("#e58aa5"),C("#c25f82")),(C("#5b8fd6"),C("#3d68a8")),
         (C("#8a5fc0"),C("#64428f"))]
    R,r=hak[outfit]
    HAIR=C("#5a3428"); HAIRL=C("#a06a4e"); HAIRD=C("#3d221a")
    # rambut panjang belakang bergelombang
    poly(d,[(24,6),(34,8),(39,15),(38,28),(40,42),(36,52),(33,44),
            (34,30),(14,30),(15,44),(12,52),(8,42),(10,28),(9,15),
            (14,8)],HAIR)
    poly(d,[(32,10),(38,18),(37,34),(35,46),(33,34),(33,16)],HAIRD,outline=None)
    for x in (12,14,34,36):
        for y in range(18,46,4): px(d,x+(y//4)%2,y,HAIRL)
    # pita besar berlipat
    for s in (-1,1):
        cx=24+s*11
        poly(d,[(cx,9),(cx+s*8,2),(cx+s*10,8),(cx+s*5,14),(cx,13)],RED)
        poly(d,[(cx+s*2,8),(cx+s*6,5),(cx+s*6,10)],C("#f28a8a"),outline=None)
    rect(d,22,7,26,11,GOLD); px(d,22,8,WHITE)
    face(d,top=17,female=True)
    # fringe rata bergerigi halus + jambang panjang
    poly(d,[(14,17),(34,17),(32,20),(28,18),(24,20),(20,18),(16,20)],HAIR,outline=None)
    poly(d,[(13,18),(16,18),(15,34),(12,36)],HAIR)
    poly(d,[(35,18),(32,18),(33,34),(36,36)],HAIR)
    # haori putih, lengan lebar menggantung (miko)
    poly(d,[(15,35),(33,35),(35,50),(33,54),(15,54),(13,50)],WHITE)
    poly(d,[(27,35),(33,35),(35,50),(33,54),(27,54)],CREAM,outline=None)
    poly(d,[(15,35),(10,39),(6,52),(7,58),(14,58),(15,46)],WHITE)
    poly(d,[(33,35),(38,39),(42,52),(41,58),(34,58),(33,46)],CREAM)
    rect(d,7,55,14,58,RED); rect(d,34,55,41,58,RED2)
    rect(d,9,59,12,61,SKIN); rect(d,36,59,39,61,SKIN)
    neck_collar(d,y=33,inner=RED)
    line(d,[(19,36),(26,46)],RED); line(d,[(29,36),(23,44)],RED2)
    line(d,[(18,44),(17,52)],CREAM); line(d,[(30,44),(31,52)],CREAM)
    rect(d,14,52,34,56,R); rect(d,14,55,34,56,r); rect(d,22,52,26,56,GOLD)
    # hakama pleats
    poly(d,[(15,57),(33,57),(37,70),(26,70),(24,63),(22,70),(11,70)],R)
    for x in (17,21,27,31): line(d,[(x,58),(x-1,69)],r)
    poly(d,[(27,57),(33,57),(37,70),(27,70)],r,outline=None)
    poly(d,[(13,70),(21,70),(22,72),(12,72)],WHITE)
    poly(d,[(27,70),(35,70),(36,72),(26,72)],WHITE)
    return im

def npc(kind):
    # siluet beda per orang: Gen bungkuk+janggut+tongkat,
    # Sari hijab+keranjang, Bimo lebar+topi, peran lain variasi
    im=canvas(); d=ImageDraw.Draw(im)
    conf={
     "gen":  dict(top=C("#6a9a7d"),bot=C("#5d5232"),hat="none",beard=True,cane=True,stoop=3,skin=C("#e8b088")),
     "sari": dict(top=C("#8a6fc0"),bot=C("#64428f"),hat="hijab",basket=True,skirt=True),
     "bimo": dict(top=C("#6fae3f"),bot=C("#7a6238"),hat="straw",wide=3),
     "petani":dict(top=C("#7db35a"),bot=C("#8a6a42"),hat="straw"),
     "nelayan":dict(top=C("#4d9ec9"),bot=C("#2c5a7d"),hat="cap"),
     "guru": dict(top=C("#e8e0d0"),bot=C("#4a4f66"),hat="none",book=True),
     "masjid":dict(top=C("#f2efe4"),bot=C("#3d7d66"),hat="peci"),
     "mahasiswa":dict(top=C("#4163c2"),bot=C("#39466e"),hat="none",bag=True),
     "pedagang":dict(top=C("#c97a3d"),bot=C("#6e4a30"),hat="none",apron=True),
     "escort":dict(top=C("#9a6fc9"),bot=C("#4a3a6e"),hat="cap"),
    }[kind]
    top,bot=conf["top"],conf["bot"]; st=conf.get("stoop",0); wd=conf.get("wide",0)
    HAIR=C("#3a2a22")
    if conf["hat"]=="hijab":
        poly(d,[(24,7),(34,11),(36,24),(34,40),(14,40),(12,24),(14,11)],C("#2fb3a6"))
        poly(d,[(28,9),(35,16),(34,38),(28,38)],C("#1f857c"),outline=None)
    skins={"gen":C("#e8b088"),"sari":C("#f0bc92"),"bimo":C("#d99a68"),
     "petani":C("#c98a5a"),"nelayan":C("#b87a4e"),"guru":C("#f6c79b"),
     "masjid":C("#e8b088"),"mahasiswa":C("#f0bc92"),
     "pedagang":C("#d99a68"),"escort":C("#e8b088")}
    face(d,top=16+st,old=conf.get("beard",False),
         female=kind in("sari",),skin=skins.get(kind,SKIN))
    if conf["hat"]=="none" and not conf.get("beard"):
        if kind=="guru": # sanggul + rambut belah tengah
            poly(d,[(14,17),(34,17),(33,10),(24,7),(15,10)],C("#4a3428"))
            rect(d,21,4,27,8,C("#4a3428")); line(d,[(24,8),(24,15)],C("#2e2018"))
        elif kind=="pedagang": # rambut keriting pendek
            for x in range(14,34,4): poly(d,[(x,14),(x+4,14),(x+2,8)],HAIR)
            rect(d,14,13,34,16,HAIR)
        elif kind=="mahasiswa": # poni miring
            poly(d,[(14,17),(34,15),(33,9),(20,8),(15,12)],HAIR)
            poly(d,[(14,17),(24,16),(18,19)],HAIR,outline=None)
        else:
            poly(d,[(14,16+st),(34,16+st),(33,11+st),(27,8+st),(20,9+st),(15,12+st)],HAIR)
    if conf.get("beard"):
        poly(d,[(16,29),(32,29),(31,40),(26,46),(22,46),(17,40)],C("#c9ccd4"))
        for x in (19,22,26,29): line(d,[(x,32),(x-1,42)],C("#9aa0ac"))
        poly(d,[(14,16),(34,16),(32,10),(24,8),(16,11)],C("#c9ccd4"))
    if conf["hat"]=="straw":
        poly(d,[(6,16),(42,16),(38,19),(10,19)],C("#e8c87a"))
        poly(d,[(16,16),(18,10),(30,10),(32,16)],C("#d9b45e"))
        rect(d,16,14,32,16,RED2)
    if conf["hat"]=="cap":
        poly(d,[(14,16),(34,16),(32,10),(16,10)],GOLD)
        poly(d,[(20,16),(34,16),(38,19),(22,19)],GOLD2)
    if conf["hat"]=="peci":
        rect(d,15,9,33,16,C("#22222e")); rect(d,15,14,33,16,GOLD2)
    # badan
    y0=34+st
    poly(d,[(15-wd,y0),(33+wd,y0),(35+wd,52),(33,56),(15,56),(13-wd,52)],top)
    poly(d,[(15-wd,y0),(10-wd,y0+4),(7-wd,50),(8-wd,56),(14,56),(15,45)],top)
    poly(d,[(33+wd,y0),(38+wd,y0+4),(41+wd,50),(40+wd,56),(34,56),(33,45)],top)
    rect(d,9-wd,57,12-wd,60,SKIN); rect(d,36+wd,57,39+wd,60,SKIN)
    neck_collar(d,y=y0-2)
    line(d,[(20,y0+2),(25,y0+10)],INK)
    if kind=="petani":
        for y in (42,47,52): line(d,[(14,y),(34,y)],C("#4d7d3a"))
    if kind=="nelayan":
        for y in (42,48): line(d,[(14,y),(34,y)],WHITE)
    if kind=="guru":
        poly(d,[(15,35),(21,35),(20,56),(15,56)],C("#7a4a5a"),outline=None)
        poly(d,[(33,35),(27,35),(28,56),(33,56)],C("#7a4a5a"),outline=None)
    if kind=="mahasiswa":
        px(d,18,42,GOLD); rect(d,17,41,19,43,GOLD)
    rect(d,14,53,34,57,DBROWN); rect(d,22,53,26,57,GOLD)
    if conf.get("apron"):
        poly(d,[(18,42),(30,42),(31,58),(17,58)],WHITE)
        rect(d,20,50,28,56,CREAM); rect(d,18,42,30,44,RED)
    if conf.get("skirt"):
        poly(d,[(15,57),(33,57),(38,70),(26,70),(24,63),(22,70),(10,70)],bot)
        for x in (17,21,27,31): line(d,[(x,58),(x-1,69)],INK)
    else:
        poly(d,[(15,57),(23,57),(22,70),(14,70)],bot)
        poly(d,[(25,57),(33,57),(34,70),(26,70)],bot)
    poly(d,[(12,70),(21,70),(22,72),(11,72)],DBROWN)
    poly(d,[(27,70),(36,70),(37,72),(26,72)],DBROWN)
    if conf.get("cane"): line(d,[(40,44),(42,71)],BROWN,2); px(d,40,43,GOLD)
    if conf.get("basket"):
        poly(d,[(2,54),(13,54),(11,64),(4,64)],C("#c99a5a"))
        for x in (4,7,10): px(d,x,52,C("#6fae3f")); px(d,x+1,53,C("#e58a3d"))
    if conf.get("book"): rect(d,30,46,39,55,RED); rect(d,31,47,38,54,WHITE)
    if conf.get("bag"): poly(d,[(36,42),(44,46),(43,56),(35,54)],BROWN)
    return im

def slime(brute=False):
    im=canvas(); d=ImageDraw.Draw(im)
    base=C("#e58ac9") if brute else C("#7dd87d")
    dark=C("#a84a8f") if brute else C("#3f9e57")
    lite=C("#ffd7ee") if brute else C("#c9f2c0")
    if brute:
        poly(d,[(11,27),(7,14),(17,22)],WHITE); poly(d,[(37,27),(41,14),(31,22)],WHITE)
    poly(d,[(24,22),(35,25),(42,36),(42,54),(35,64),(13,64),(6,54),(6,36),(13,25)],base)
    poly(d,[(24,22),(35,25),(42,36),(42,42),(30,37),(16,38),(6,42),(6,36),(13,25)],lite,outline=None)
    poly(d,[(6,50),(42,50),(42,52),(36,62),(12,62),(6,52)],dark,outline=None)
    for s in (-1,1):
        ex=24+s*8; rect(d,ex-2,40,ex+2,46,EYE2); px(d,ex-1,41,WHITE); px(d,ex+s*5,48,BLUSH)
        if brute: line(d,[(ex-3,37),(ex+3,39)],INK,2)
    line(d,[(20,52),(28,52)],INK,2)
    for x,y in [(14,30),(18,27),(30,28)]: px(d,x,y,WHITE)
    return im

def back(hero):
    im=muse(0) if hero==0 else hana(0); d=ImageDraw.Draw(im)
    if hero==0:
        poly(d,[(13,17),(35,17),(34,33),(28,30),(24,33),(20,30),(14,33)],C("#2e2a4a"))
        for x in (17,21,27,31): line(d,[(x,19),(x-1,30)],C("#6268a8"))
        poly(d,[(18,38),(30,38),(28,50),(20,50)],C("#2c448c"),outline=None)
        poly(d,[(20,52),(28,52),(30,60),(24,57),(18,60)],RED) # simpul obi belakang
    else:
        poly(d,[(12,16),(36,16),(38,44),(34,54),(30,44),(24,52),(18,44),(14,54),(10,44)],C("#5a3428"))
        for x in (16,20,28,32): line(d,[(x,20),(x-1,46)],C("#a06a4e"))
        poly(d,[(20,52),(28,52),(30,60),(24,57),(18,60)],RED)
    return im

CHARS=[("MUSE-BELAKANG",back(0)),("HANA-BELAKANG",back(1)),("MUSE",muse(0)),("MUSE-MERAH",muse(1)),("MUSE-HIJAU",muse(2)),
 ("MUSE-HITAM",muse(3)),("HANA",hana(0)),("HANA-SAKURA",hana(1)),
 ("HANA-LANGIT",hana(2)),("HANA-UNGU",hana(3)),
 ("Kakek-Gen",npc("gen")),("Ibu-Sari",npc("sari")),("Pak-Bimo",npc("bimo")),
 ("petani",npc("petani")),("nelayan",npc("nelayan")),("guru",npc("guru")),
 ("masjid",npc("masjid")),("mahasiswa",npc("mahasiswa")),
 ("pedagang",npc("pedagang")),("escort",npc("escort")),
 ("slime",slime()),("brute",slime(True))]

if __name__=="__main__":
    import sys
    scale=6; cols=5; rows=(len(CHARS)+cols-1)//cols
    sheet=Image.new("RGBA",(cols*W*scale,rows*(H*scale+14)),(24,24,32,255))
    sd=ImageDraw.Draw(sheet)
    for i,(name,im) in enumerate(CHARS):
        x=(i%cols)*W*scale; y=(i//cols)*(H*scale+14)
        sd.text((x+4,y+2),name.upper(),fill=(255,255,255,255))
        sheet.alpha_composite(im.resize((W*scale,H*scale),Image.NEAREST),(x,y+14))
    sheet.save("karakter-v2.png")
    print("saved karakter-v2.png",sheet.size)
