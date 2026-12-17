from PIL import Image, ImageDraw
W,H=960,540
img=Image.new('RGB',(W,H),(24,28,44)); d=ImageDraw.Draw(img)
INK=(18,15,28); ST=(153,168,194); STD=(92,102,128); STL=(214,224,240); GOLD=(240,191,74)
SKIN=(235,178,133); HAIR=(41,33,56)
tabs=[(46,87,173),(184,43,56),(41,125,74),(110,56,143)]
def knight(cx,feet,s,tab,back=False):
    def r(x,y,w,h,c): d.rectangle([cx+x*s,feet-(y+h)*s,cx+(x+w)*s,feet-y*s],fill=c,outline=INK)
    # greaves+sabaton
    for sg in(-1,1):
        r(sg*7-4,0,8,4,STD); r(sg*7-4,4,8,16,ST); r(sg*7-1,4,2,16,STL); r(sg*7-5,20,10,6,STL)
        r(sg*7-5,26,10,14,(128,51,64) if not back else tab)  # sarung
    r(-16,38,32,7,STD); r(-15,45,30,6,ST)  # faulds
    r(-15,51,30,26,ST); r(-15,51,6,26,STL); r(9,51,6,26,STD)  # cuirass
    r(-5,34,10,43,tab); r(-1,34,2,43,GOLD)  # tabard
    for sg in(-1,1):  # pauldrons+gauntlet
        d.ellipse([cx+(sg*20-10)*s,feet-84*s,cx+(sg*20+10)*s,feet-62*s],fill=ST,outline=INK,width=2)
        d.ellipse([cx+(sg*22-8)*s,feet-70*s,cx+(sg*22+8)*s,feet-54*s],fill=STD,outline=INK,width=2)
        r(sg*23-4,34,8,20,STD); r(sg*23-4,28,8,7,ST)
    # head/helm
    if back: r(-9,78,18,22,HAIR)
    else:
        r(-9,78,18,22,SKIN); r(-6,90,3,4,INK); r(3,90,3,4,INK); r(-3,82,6,2,(196,96,92))
    r(-11,96,22,10,ST); r(-8,104,16,5,STL); r(-11,94,22,4,STD)  # dome+visor
    if not back: r(-1,84,2,12,ST)  # nasal
    for sg in(-1,1): r(sg*11-2,82,4,14,STD)  # cheek guard
    r(-2,108,4,9,GOLD)  # crest Paluwala
knight(170,470,3.6,tabs[0]); knight(430,470,3.6,tabs[0],back=True)
for i,t in enumerate(tabs): knight(620+i*85,470,1.7,t)
d.text((90,492),"MUSE ZIRAH DEPAN",fill=(240,240,230))
d.text((360,492),"BELAKANG",fill=(240,240,230))
d.text((590,492),"4 TABARD OUTFIT",fill=(240,240,230))
img.save('/home/hatch/workspace/your_files/pixel/art-preview/muse-zirah-preview.png')
print('saved')
