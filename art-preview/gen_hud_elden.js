// Preview HUD/UI/homescreen ala Souls (orisinal) — Codixel:
// ornamen belah ketupat emas cluster pixel, palet terbatas.
const P = require(process.env.HOME + "/workspace/custom-skills/codixel/core/pixel.js");
const GOLD=[199,163,92,255], GOLDHI=[242,209,133,255], INK=[13,12,11,255],
  PANEL=[26,23,20,255], RED=[158,26,31,255], GREEN=[77,158,71,255],
  BONE=[242,230,199,255], DIM=[120,112,98,255];
const R=(b,x,y,w,h,c)=>b.rect(x,y,x+w,y+h,c);
function panel(b,x,y,w,h){R(b,x,y,w,h,PANEL);
  for(let i=0;i<w;i++){b.pset(x+i,y,GOLD);b.pset(x+i,y+h-1,GOLD);}
  for(let j=0;j<h;j++){b.pset(x,y+j,GOLD);b.pset(x+w-1,y+j,GOLD);}
  for(const[cx,cy]of[[x,y],[x+w-1,y],[x,y+h-1],[x+w-1,y+h-1]])
    for(const[dx,dy,c]of[[0,-2,GOLDHI],[-2,0,GOLD],[2,0,GOLD],[0,2,GOLD],[0,0,GOLDHI]])
      R(b,cx+dx-1,cy+dy-1,2,2,c);}
function bar(b,x,y,w,frac,c){R(b,x,y,w,4,INK);R(b,x,y,Math.round(w*frac),4,c);
  for(let i=0;i<w;i++){b.pset(x+i,y-1,GOLD);b.pset(x+i,y+4,GOLD);}}
// HUD
const hud=new P.Buf(480,270); R(hud,0,0,480,270,[38,44,52,255]);
R(hud,0,190,480,80,[52,58,48,255]);
panel(hud,14,12,190,52);
P.text(hud,22,18,"MUSE LV12",BONE,1);
bar(hud,22,32,120,0.72,RED); bar(hud,22,42,96,0.55,GREEN);
R(hud,22,50,16,12,INK); hud.line(25,59,33,51,BONE); // equipment kotak
P.text(hud,44,52,"GREATSWORD  KOIN 130",DIM,1);
// kompas minimal
for(let a=0;a<64;a++){const t=a/64*6.283;hud.pset(448+Math.round(Math.cos(t)*13),28+Math.round(Math.sin(t)*13),GOLD);}
hud.line(448,28,448,17,RED); P.text(hud,445,10,"U",GOLDHI,1);
// boss bar bawah
P.text(hud,216,224,"PONGGO",BONE,1); bar(hud,130,238,220,0.46,RED);
// tombol sentuh gelap cincin emas
for(const[cx,cy]of[[430,215],[392,232],[448,178]]){
  for(let a=0;a<48;a++){const t=a/48*6.283;hud.pset(cx+Math.round(Math.cos(t)*17),cy+Math.round(Math.sin(t)*17),GOLD);}
  R(hud,cx-3,cy-3,6,6,DIM);}
// UI panel
const ui=new P.Buf(480,270); R(ui,0,0,480,270,[16,16,18,255]);
panel(ui,60,30,360,210); P.text(ui,78,44,"TAS",GOLDHI,2);
for(let r=0;r<3;r++)for(let c=0;c<2;c++){const x=78+c*176,y=76+r*48;
  panel(ui,x,y,164,40); if(r===0&&c===0)R(hud,0,0,1,1,INK);
  P.text(ui,x+10,y+10,r===1?"TERKUNCI":"PEDANG",r===1?DIM:BONE,1);
  P.text(ui,x+10,y+24,r===1?"BELUM BISA DIPAKAI":"DIPAKAI",GOLD,1);}
// Homescreen
const home=new P.Buf(480,270);
for(let y=0;y<270;y++)R(home,0,y,480,1,y<150?[24,28,44,255]:[58,48,36,255]);
R(home,0,205,480,65,[30,34,28,255]);
P.text(home,118,52,"MUSE N ONE",BONE,4);
R(home,150,104,180,2,GOLD);
panel(home,150,126,180,104);
P.text(home,196,140,"LANJUT",GOLDHI,2);
P.text(home,182,168,"MULAI BARU",BONE,1);
P.text(home,196,190,"SEED 42",DIM,1);
P.text(home,196,210,"V0.6.50",DIM,1);
const sheet=P.sheet([{buf:hud,label:"HUD"},{buf:ui,label:"UI TAS"},{buf:home,label:"HOMESCREEN"}],{cols:1,scale:2});
P.save(sheet, process.env.HOME+"/workspace/your_files/pixel/art-preview/hud-elden-preview.png");
console.log("ok");
