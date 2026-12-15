// Preview kamera zoom + leveling (Codixel): hero ukuran
// terbatas 9..21,7 m, kurva XP naik tiap level.
const P=require(process.env.HOME+"/workspace/custom-skills/codixel/core/pixel.js");
const W=264,H=96,un=a=>a.map(c=>P.unpack(c));
const sky=un(P.hueRamp(4,{hue:210,sat:.5,light:[.35,.65]}));
const gnd=un(P.hueRamp(4,{hue:125,sat:.5,light:[.16,.42]}));
const ink=[18,16,30],skin=[250,205,160],gi=[42,62,140],giD=[24,34,84],red=[205,42,52],gold=[240,200,80],pur=[150,90,230];
function hero(b,cx,feet,s){b.rect(cx-3*s,feet-9*s,cx+3*s,feet,giD);b.rect(cx-4*s,feet-16*s,cx+4*s,feet-8*s,gi);b.rect(cx-4*s,feet-10*s,cx+4*s,feet-8*s,red);b.rect(cx-3*s,feet-22*s,cx+3*s,feet-16*s,skin);b.rect(cx-3*s,feet-22*s,cx+3*s,feet-20*s,ink);}
const b=new P.Buf(W,H);
for(let i=0;i<4;i++)b.rect(0,i*16,W,(i+1)*16,[...sky].reverse()[i]);
b.rect(0,64,W,H,gnd[1]);b.rect(0,64,W,67,gnd[3]);
hero(b,40,92,1);hero(b,92,92,1); // ukuran sama: tak raksasa/mungil
b.line(20,30,112,30,gold);b.line(20,26,20,34,gold);b.line(112,26,112,34,gold);
// tangga XP naik: batang makin tinggi tiap level
for(let i=0;i<8;i++){const x=140+i*14,h=8+i*i;b.rect(x,92-h,x+10,92,pur);b.rect(x,92-h,x+10,95-h,gold);}
P.save(P.sheet([{buf:b,label:"KAMERA 9-21M HERO TERBATAS | XP NAIK TIAP LEVEL LV6 209"}],{cols:1,scale:3,gap:6}),__dirname+"/kamera-zoom-leveling.png");
console.log("kamera-zoom-leveling.png");
