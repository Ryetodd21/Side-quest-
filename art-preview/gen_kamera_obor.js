// Preview kamera elevasi + obor malam (Codixel): kiri lereng
// tangga kamera halus, tengah malam tanpa obor fog pendek,
// kanan obor menyala pandangan jauh + pool cahaya besar.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 264, H = 96;
const ink=[16,18,36], skin=[250,205,160], gi=[42,62,140],
  giD=[24,34,84], red=[205,42,52], wood=[120,80,48],
  gold=[240,200,80], flame=[255,170,60], flame2=[255,230,150];
const night=[22,26,58], night2=[34,42,84], gnd=[38,66,52],
  gnd2=[58,96,66], stone=[110,118,140], stoneD=[72,80,104];
function hero(b,cx,feet,torch){
  b.rect(cx-3,feet-9,cx+3,feet,giD);
  b.rect(cx-4,feet-16,cx+4,feet-8,gi);
  b.rect(cx-4,feet-10,cx+4,feet-8,red);
  b.rect(cx-3,feet-22,cx+3,feet-16,skin);
  b.rect(cx-3,feet-22,cx+3,feet-20,ink);
  if(torch){ b.rect(cx+5,feet-14,cx+6,feet-6,wood);
    b.rect(cx+4,feet-19,cx+7,feet-13,flame);
    b.rect(cx+5,feet-17,cx+6,feet-14,flame2); }
}
function tree(b,cx,feet,c){
  b.rect(cx-1,feet-10,cx+1,feet,wood);
  b.rect(cx-6,feet-22,cx+6,feet-9,c);
  b.rect(cx-4,feet-26,cx+4,feet-21,c);
}
const b=new P.Buf(W,H);
b.rect(0,0,W,H,night); b.rect(0,34,W,64,night2);
for(let i=0;i<70;i++){ const x=(i*37)%W,y=(i*23)%34;
  b.pset(x,y,[220,228,255]); }
// panel kiri: undakan gunung + garis kamera halus emas
for(let i=0;i<5;i++){ const x=4+i*16,y=82-i*9;
  b.rect(x,y,x+17,H,i%2?stone:stoneD); b.rect(x,y,x+17,y+2,gnd2); }
hero(b,44,64,false);
for(let x=6;x<84;x+=3){ const y=40-(x-6)*0.22;
  b.rect(x,y,x+2,y+2,gold); }
b.rect(84,0,86,H,ink);
// tengah: malam tanpa obor, fog menelan pohon jauh
b.rect(86,64,174,H,gnd);
tree(b,160,70,night2); tree(b,142,74,night2); tree(b,122,78,gnd2);
b.rect(128,40,174,64,[70,80,120]);
hero(b,104,86,false);
b.rect(174,0,176,H,ink);
// kanan: obor, pool cahaya + pohon jauh terbaca
b.rect(176,64,W,H,gnd);
b.blob(206,84,34,[150,110,50]); b.blob(206,84,22,[190,140,60]);
tree(b,252,70,gnd2); tree(b,236,74,gnd2); tree(b,222,78,gnd2);
hero(b,202,86,true);
P.save(b.scaled(4), __dirname + "/kamera-obor.png");
console.log("kamera-obor.png");
