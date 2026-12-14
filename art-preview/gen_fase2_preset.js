// Preview Fase 2 preset kualitas (Codixel): tiga panel
// Rendah/Sedang/Tinggi -- grid chunk 5x5/7x7/9x9, fog makin
// jauh, partikel/hewan makin banyak. Sedang = perilaku lama.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 264, H = 96;
const un = a => a.map(c => P.unpack(c));
const sky = un(P.hueRamp(4, { hue: 210, sat: 0.5, light: [0.35, 0.65] }));
const gnd = un(P.hueRamp(4, { hue: 125, sat: 0.5, light: [0.16, 0.42] }));
const leaf = un(P.hueRamp(4, { hue: 140, sat: 0.55, light: [0.12, 0.38] }));
const ink = [18,16,30], skin=[250,205,160], gi=[42,62,140],
  giD=[24,34,84], red=[205,42,52], wood=[120,80,48],
  gold=[240,200,80], fogC=[170,195,225];
function hero(b,cx,feet){
  b.rect(cx-3,feet-9,cx+3,feet,giD);
  b.rect(cx-4,feet-16,cx+4,feet-8,gi);
  b.rect(cx-4,feet-10,cx+4,feet-8,red);
  b.rect(cx-3,feet-22,cx+3,feet-16,skin);
  b.rect(cx-3,feet-22,cx+3,feet-20,ink);
}
function tree(b,cx,feet){
  b.rect(cx-1,feet-12,cx+1,feet,wood);
  b.rect(cx-6,feet-24,cx+6,feet-11,leaf[1]);
  b.rect(cx-4,feet-28,cx+4,feet-23,leaf[2]);
}
const b = new P.Buf(W,H);
const panels = [
  {x:0,  r:2, fog:34, n:5,  label:"RENDAH 5X5"},
  {x:88, r:3, fog:52, n:11, label:"SEDANG 7X7"},
  {x:176,r:4, fog:72, n:19, label:"TINGGI 9X9"},
];
for (const p of panels) {
  for (let i=0;i<4;i++)
    b.rect(p.x,i*16,p.x+88,(i+1)*16,[...sky].reverse()[i]);
  b.rect(p.x,64,p.x+88,H,gnd[1]); b.rect(p.x,64,p.x+88,67,gnd[3]);
  // pita fog: makin jauh preset makin tinggi
  b.rect(p.x,64-p.fog/2,p.x+88,66-p.fog/2,fogC);
  // grid chunk di tanah
  const cell = 80/(p.r*2+1);
  for (let i=0;i<=p.r*2+1;i++){
    const gx = Math.round(p.x+4+i*cell);
    b.line(gx,70,gx,94,gnd[0]);
  }
  b.line(p.x+4,70,p.x+84,70,gnd[0]); b.line(p.x+4,94,p.x+84,94,gnd[0]);
  // pohon + partikel emas sesuai cap
  tree(b,p.x+16,78); tree(b,p.x+72,80);
  if (p.r>=3) tree(b,p.x+58,72);
  if (p.r>=4) tree(b,p.x+30,70);
  for (let i=0;i<p.n;i++){
    const px=p.x+6+((i*37)%76), py=30+((i*23)%36);
    b.rect(px,py,px+2,py+2,gold);
  }
  hero(b,p.x+44,90);
  if (p.x>0) b.rect(p.x-1,0,p.x+1,H,ink);
}
P.save(P.sheet([{buf:b,label:"RENDAH 5X5 FOG52 | SEDANG 7X7 FOG68 | TINGGI 9X9 FOG84"}],
  {cols:1,scale:3,gap:6}), __dirname + "/fase2-preset.png");
console.log("fase2-preset.png");
