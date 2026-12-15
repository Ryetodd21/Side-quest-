// Preview Fase 3 job system chunk (Codixel): hero di main
// thread tengah, dua worker kiri/kanan bangun tile chunk,
// panah emas hasil MeshData masuk budget upload main.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 264, H = 96;
const un = a => a.map(c => P.unpack(c));
const sky = un(P.hueRamp(4, { hue: 210, sat: 0.5, light: [0.35, 0.65] }));
const gnd = un(P.hueRamp(4, { hue: 125, sat: 0.5, light: [0.16, 0.42] }));
const leaf = un(P.hueRamp(4, { hue: 140, sat: 0.55, light: [0.12, 0.38] }));
const ink = [18,16,30], skin=[250,205,160], gi=[42,62,140],
  giD=[24,34,84], red=[205,42,52], wood=[120,80,48],
  gold=[240,200,80], stone=[150,155,170];
function hero(b,cx,feet,body){
  b.rect(cx-3,feet-9,cx+3,feet,giD);
  b.rect(cx-4,feet-16,cx+4,feet-8,body);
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
for (let i=0;i<4;i++) b.rect(0,i*16,W,(i+1)*16,[...sky].reverse()[i]);
b.rect(0,64,W,H,gnd[1]); b.rect(0,64,W,67,gnd[3]);
// grid chunk 7x7 di tanah, tengah = fokus main thread
for (let i=0;i<=7;i++){
  const gx = 62 + i*20;
  b.line(gx,68,gx,94,gnd[0]);
}
b.line(62,68,202,68,gnd[0]); b.line(62,94,202,94,gnd[0]);
b.rect(122,74,142,88,gold); // chunk fokus ter-upload
tree(b,32,84); tree(b,232,84); tree(b,92,76); tree(b,182,76);
// dua worker bawa balok chunk, panah emas ke tengah
for (const [wx,dir] of [[52,1],[212,-1]]) {
  hero(b,wx,92,stone);
  b.rect(wx-5,58,wx+5,68,leaf[2]);
  b.rect(wx-5,58,wx+5,61,gnd[3]);
  for (let i=0;i<4;i++) {
    const ax = wx + dir*(14+i*12);
    b.rect(ax,62,ax+dir*7,65,gold);
    b.rect(ax+dir*7,60,ax+dir*10,67,gold);
  }
}
hero(b,132,92,gi);
P.save(P.sheet([{buf:b,
  label:"FASE3 JOB CHUNK | WORKER W2 ANDROID W4 LINUX | UPLOAD 4MS"}],
  {cols:1,scale:3,gap:6}), __dirname + "/fase3-job.png");
console.log("fase3-job.png");
