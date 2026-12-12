// Preview desa hidup Codixel: 6 identitas desa dari geografi
// (nelayan/petani/hutan/gunung/pasar/kampus). Siluet terbaca,
// ramp hue-shift, dither strip pertemuan, outline selektif.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const SKY=[150,205,235],GR=[105,185,90],GRD=[70,140,70],DIRT=[175,140,95],
WALL=[245,235,210],ROOF=[185,80,60],WOOD=[140,95,60],INK=[45,40,50],
WAT=[80,165,220],WATD=[50,120,195],LEAF=[70,160,80],LEAFD=[45,115,60],
SKIN=[240,190,150],GOLD=[245,200,80],STONE=[155,155,165];
const R=(b,x,y,w,h,c)=>b.rect(x,y,x+w,y+h,c);
function panel(accent, ground){const b=new P.Buf(96,72);
  R(b,0,0,96,44,SKY);R(b,0,44,96,28,ground||GR);
  for(let x=0;x<96;x+=4)b.pset(x,44,GRD); // dither strip tanah
  // gerbang desa: dua tiang + spanduk warna identitas
  R(b,4,18,3,30,WOOD);R(b,24,18,3,30,WOOD);
  R(b,4,16,23,6,accent);R(b,4,21,23,1,INK);
  for(let x=6;x<26;x+=4)R(b,x,22,2,3,accent);
  return b;}
function house(b,x,y,roof){R(b,x,y,26,18,WALL);R(b,x,y,26,2,WOOD);
  for(let i=0;i<8;i++)R(b,x-2+i,y-8+i,30-2*i,1,roof);
  R(b,x+10,y+8,6,10,WOOD);R(b,x+3,y+5,5,5,[120,180,220]);
  R(b,x+18,y+5,5,5,[120,180,220]);}
function person(b,x,y,top,skirt,small){const h=small?13:18;
  R(b,x,y-h,7,7,SKIN);R(b,x,y-h,7,2,INK);
  R(b,x-1,y-h+7,9,h-11,top);
  if(skirt)R(b,x-2,y-6,11,6,top);
  else{R(b,x,y-4,3,4,[70,80,110]);R(b,x+4,y-4,3,4,[70,80,110]);}}
function tree(b,x,y,kind){R(b,x+4,y-16,3,16,WOOD);
  if(kind==="bambu"){for(let i=-1;i<2;i++){R(b,x+4+i*5,y-34,2,34,[90,175,90]);
    R(b,x+1+i*5,y-34,8,7,LEAF);}}
  else if(kind==="pinus"){for(let i=0;i<3;i++)
    R(b,x-i*2,y-30+i*7,12+i*4,7,LEAFD);}
  else if(kind==="kelapa"){b.line(x+5,y-16,x+9,y-30,WOOD);
    for(let i=0;i<5;i++)b.line(x+9,y-30,x+9+(i-2)*6,y-34+Math.abs(i-2)*2,LEAF);}
  else{R(b,x-4,y-30,20,15,LEAF);R(b,x-1,y-34,14,6,LEAF);
    R(b,x-4,y-18,20,3,LEAFD);
    if(kind==="mangga")for(let i=0;i<5;i++)b.pset(x+i*4,y-22+(i%2)*5,[245,150,60]);}}
function chicken(b,x,y){R(b,x,y-5,8,5,[250,248,240]);R(b,x+7,y-8,4,4,[250,248,240]);
  b.pset(x+11,y-7,[245,160,60]);R(b,x+8,y-10,2,2,[215,70,70]);}
function goat(b,x,y){R(b,x,y-9,14,7,[225,205,180]);R(b,x+13,y-13,5,6,[225,205,180]);
  b.pset(x+15,y-15,STONE);R(b,x+1,y-3,2,3,WOOD);R(b,x+11,y-3,2,3,WOOD);}
function lamp(b,x,y){R(b,x,y-18,2,18,WOOD);R(b,x-2,y-22,6,5,GOLD);
  R(b,x-4,y-2,10,2,[250,220,130]);}
const scenes={};
{const b=panel([50,140,220]);R(b,0,56,96,16,WAT);
 for(let x=2;x<96;x+=9)R(b,x,60+(x%3)*4,5,1,[200,235,255]);
 house(b,34,30,ROOF);tree(b,76,52,"kelapa");tree(b,64,54,"bambu");
 person(b,44,56,[50,120,200],false);person(b,54,58,[240,140,180],true,true);
 R(b,30,50,16,3,WOOD);R(b,32,53,2,6,WOOD);R(b,42,53,2,6,WOOD); // dermaga
 R(b,70,58,10,4,[250,248,240]);R(b,78,54,4,4,[250,248,240]); // bebek
 lamp(b,28,52);scenes["nelayan"]=b;}
{const b=panel([90,180,80]);for(let i=0;i<4;i++)R(b,0,50+i*6,96,3,i%2?[150,205,95]:[235,205,110]);
 house(b,36,28,ROOF);tree(b,78,50,"mangga");tree(b,64,52,"mangga");
 person(b,46,58,[90,170,80],false);person(b,56,60,[245,200,80],true);
 goat(b,14,64);chicken(b,66,66);chicken(b,74,68);lamp(b,30,52);
 scenes["petani"]=b;}
{const b=panel([45,130,70],[80,150,80]);house(b,38,30,[120,85,55]);
 tree(b,62,54,"bambu");tree(b,76,52,"pohon");tree(b,84,56,"bambu");
 person(b,48,58,[70,140,90],false);person(b,58,56,[180,120,70],false);
 R(b,14,52,12,4,WOOD);R(b,16,56,8,6,[200,170,120]); // tumpukan kayu
 chicken(b,30,66);lamp(b,32,54);scenes["hutan-jati"]=b;}
{const b=panel([150,150,170],[120,165,95]);
 for(let i=0;i<26;i++)R(b,44+i,44-i,52-i,1,i>19?[240,245,250]:[140,145,160]);
 house(b,34,32,[110,110,130]);tree(b,74,54,"pinus");tree(b,84,56,"pinus");
 person(b,44,58,[150,90,160],true);person(b,54,60,[90,110,170],false,true);
 goat(b,14,66);lamp(b,28,54);scenes["gunung"]=b;}
{const b=panel([225,90,70],[215,195,150]);house(b,30,26,ROOF);
 R(b,58,34,30,4,[225,90,70]);R(b,60,38,2,14,WOOD);R(b,84,38,2,14,WOOD);
 R(b,58,46,30,6,WOOD);for(let i=0;i<4;i++)R(b,60+i*7,42,5,4,[245,170,70]);
 person(b,44,58,[225,120,60],false);person(b,64,60,[80,160,190],true);
 person(b,76,58,[245,200,80],false,true);chicken(b,16,66);lamp(b,26,54);
 scenes["pasar"]=b;}
{const b=panel([60,90,200],[190,205,170]);R(b,32,18,34,26,WALL);
 R(b,30,14,38,5,[60,90,200]);for(let i=0;i<4;i++)R(b,36+i*8,24,5,7,[120,180,220]);
 R(b,46,34,7,10,WOOD);tree(b,76,52,"pohon");tree(b,64,54,"mangga");
 person(b,44,60,[60,90,200],false);person(b,54,60,[245,240,225],true);
 person(b,38,62,[240,140,180],true,true);lamp(b,28,54);scenes["kampus"]=b;}
const items=Object.entries(scenes).map(([label,buf])=>({label,buf:buf.scaled(3)}));
P.save(P.sheet(items,{cols:3}),__dirname+"/desa-hidup.png");
console.log("desa-hidup.png",items.length);
// pesisir selatan: laut 20%, pantai, dermaga, perahu, mercusuar
{const b=new P.Buf(192,96);R(b,0,0,192,52,SKY);R(b,0,52,192,10,[240,220,165]);
 R(b,0,62,192,12,[110,200,225]);R(b,0,74,192,10,[70,165,215]);R(b,0,84,192,12,[45,120,195]);
 for(let x=2;x<192;x+=11)R(b,x,60+(x%3)*7,6,1,[235,250,255]);
 house(b,18,30,ROOF);house(b,52,32,[70,130,180]);tree(b,88,56,"kelapa");tree(b,100,58,"kelapa");
 R(b,118,58,44,4,WOOD);for(let x=122;x<160;x+=9)R(b,x,62,3,10,WOOD); // dermaga
 R(b,126,68,20,5,[190,90,60]);R(b,130,64,3,5,WOOD);R(b,133,64,9,4,[250,248,240]); // perahu
 R(b,164,22,10,36,[250,248,240]);R(b,164,30,10,7,[215,70,70]);R(b,164,44,10,7,[215,70,70]);
 R(b,162,17,14,6,INK);R(b,167,19,4,3,GOLD); // mercusuar
 person(b,124,60,[50,120,200],false);person(b,70,58,[240,140,180],true);
 chicken(b,40,60);lamp(b,112,58);
 P.save(b.scaled(3),__dirname+"/pesisir-selatan.png");console.log("pesisir-selatan.png");}
