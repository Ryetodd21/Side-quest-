// Preview fix kamera hutan/gunung (Codixel): kiri bug lantai
// 0,55 m kamera di dalam hero, kanan lantai 3,4 m + pitch
// terangkat + lift di atas kanopi/tebing, hero terbaca.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 176, H = 96;
const un = a => a.map(c => P.unpack(c));
const sky = un(P.hueRamp(4, { hue: 210, sat: 0.5, light: [0.35, 0.65] }));
const gnd = un(P.hueRamp(4, { hue: 125, sat: 0.5, light: [0.16, 0.42] }));
const leaf = un(P.hueRamp(4, { hue: 140, sat: 0.55, light: [0.12, 0.38] }));
const rock = un(P.hueRamp(4, { hue: 260, sat: 0.25, light: [0.10, 0.35] }));
const ink = [18,16,30], skin=[250,205,160], gi=[42,62,140],
  giD=[24,34,84], red=[205,42,52], wood=[120,80,48];
function hero(b,cx,feet,s){
  b.rect(cx-3*s,feet-9*s,cx+3*s,feet,giD);
  b.rect(cx-4*s,feet-16*s,cx+4*s,feet-8*s,gi);
  b.rect(cx-4*s,feet-10*s,cx+4*s,feet-8*s,red);
  b.rect(cx-3*s,feet-22*s,cx+3*s,feet-16*s,skin);
  b.rect(cx-3*s,feet-22*s,cx+3*s,feet-20*s,ink);
  b.rect(cx+1*s,feet-18*s,cx+2*s,feet-17*s,ink);
}
function tree(b,cx,feet,s){
  b.rect(cx-1*s,feet-14*s,cx+1*s,feet,wood);
  b.rect(cx-8*s,feet-30*s,cx+8*s,feet-13*s,leaf[1]);
  b.rect(cx-6*s,feet-34*s,cx+6*s,feet-29*s,leaf[2]);
  b.rect(cx-8*s,feet-16*s,cx+8*s,feet-13*s,leaf[0]);
}
const b = new P.Buf(W,H);
P.sky(b,{y0:0,y1:70,cols:[...sky].reverse()});
b.rect(0,70,W,H,gnd[1]); b.rect(0,70,W,73,gnd[3]);
// kiri: bug -- slab navy hero menelan layar
b.rect(8,10,38,96,giD); b.rect(46,10,76,96,giD);
b.rect(8,10,38,16,gi); b.rect(46,10,76,16,gi);
hero(b,42,96,1);
// kanan: sesudah -- kamera terangkat di atas tebing/pohon
b.rect(96,58,128,96,rock[1]); b.rect(96,58,128,62,rock[3]);
tree(b,164,84,1); tree(b,104,80,1);
hero(b,138,84,1);
b.line(118,18,134,58,red); b.rect(115,14,121,20,red); // kamera
b.rect(86,0,88,H,ink);
P.save(P.sheet([{buf:b,label:"BUG 0.55M | FIX 3.4M+LIFT"}],{cols:1,scale:4,gap:6}), __dirname + "/kamera-hutan-gunung.png");
console.log("kamera-hutan-gunung.png");
