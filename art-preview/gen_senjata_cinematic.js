// Preview senjata cinematic variatif + model tier (Codixel):
// 4 senjata x varian arah, permata/ukiran/glow tier +0..+3.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 960, H = 420;
const ink=[22,20,38],cream=[255,243,214],gold=[255,196,84];
const grass=[74,140,74],dark=[46,96,52],steel=[205,220,240];
const wood=[150,100,60],red=[205,70,70],cyan=[120,225,255];
const green=[110,235,170],violet=[190,150,255],skin=[242,196,150];
const navy=[52,56,96];
const b=new P.Buf(W,H);
b.rect(0,0,W,H,grass); b.rect(0,356,W,H,dark); b.rect(0,0,W,38,ink);
P.text(b,12,11,"SENJATA CINEMATIC VARIATIF",gold,2);
P.text(b,650,11,"ARAH+SERANG - TIER +0..+3",cream,1);
function hero(x,y,lean,col){
  for(const o of[-3,0,3]){
    b.line(x+o,y+54,x-24+o,y+104,navy);
    b.line(x+o,y+54,x+28+o,y+88,navy);
    b.line(x+28+o,y+88,x+34+o,y+104,navy);
  }
  b.rect(x-16+lean,y,x+16+lean,y+56,col);
  b.rect(x-18,y+44,x+18,y+52,gold);
  for(const o of[-3,0,3]){
    b.line(x+12+lean+o,y+12,x+34+o,y+34,col);
    b.line(x-12+lean+o,y+12,x-30+o,y+38,col);
  }
  b.blob(x+34,y+36,6,skin); b.blob(x-30,y+40,6,skin);
  b.blob(x+lean,y-18,14,skin);
  b.rect(x-14+lean,y-33,x+14+lean,y-20,ink);
  b.rect(x-14+lean,y-25,x+14+lean,y-20,red);
}
function gems(x,y,n,col){
  for(let k=0;k<n;k++) b.blob(x+k*16,y,5,col);
}
function panel(i,label,sub){
  const x=i*240+120;
  b.rect(i*240+8,46,i*240+232,66,ink);
  P.text(b,i*240+16,52,label,gold,1);
  P.text(b,i*240+14,378,sub,cream,1);
  return x;
}
function trail(x,y,col,mode){
  for(let k=0;k<16;k++){
    const f=k/15; let px,py;
    if(mode===0){px=x+34+f*72;py=y-38+f*58;}
    else if(mode===1){px=x+30+f*86;py=y+6;}
    else if(mode===2){px=x+38+f*70;py=y-16-f*22;}
    else{const a=f*4.6;px=x+48+Math.cos(a)*34;py=y-8+Math.sin(a)*34;}
    b.blob(px,py,5-f*2,col);
  }
}
// Pedang: lunge + arc + permata bilah
let x=panel(0,"PEDANG","LUNGE - BULAN - ROLL - UDARA");
hero(x-36,190,10,navy); trail(x-10,190,cyan,0);
for(const o of[-3,0,3]) b.line(x-4+o,214,x+72+o,158,steel);
b.blob(x+76,154,7,cyan); gems(x+18,196,3,cyan);
b.rect(x-66,196,x-42,252,[90,70,150]); b.blob(x-54,224,7,gold);
// Tombak: thrust panjang + rumbai + permata pangkal
x=panel(1,"TOMBAK","MAJU - JARAK - SAPU - ROLL");
hero(x-52,190,6,[90,60,110]); trail(x-20,196,[255,180,90],1);
for(const o of[-3,0,3]) b.line(x-70+o,228,x+92+o,196,wood);
b.blob(x+98,194,9,steel); b.blob(x+112,192,5,cream);
for(let k=0;k<3;k++) b.line(x+72,204,x+58+k*10,238,red);
gems(x+34,188,3,red);
// Panah: greatbow lean, tali/nock, streak
x=panel(2,"PANAH","STRAFE - ROLLING - GREATBOW");
hero(x-42,190,-12,[40,110,90]); trail(x,176,green,2);
for(let k=0;k<=12;k++){const a=-1.25+k*2.5/12;
  b.blob(x+34+Math.cos(a)*22,196+Math.sin(a)*86,5,wood);}
b.line(x+40,112,x-8,196,cream); b.line(x-8,196,x+40,280,cream);
for(const o of[-3,0,3]) b.line(x-8+o,196,x+88+o,188,wood);
b.blob(x+94,188,6,steel); gems(x+18,250,3,green);
// Mage: catalyst orb elemen + spiral cast
x=panel(3,"MAGE","CAST ARAH - ROLLING - 2T");
hero(x-42,190,8,[28,128,132]); trail(x-4,178,violet,3);
for(const o of[-3,0,3]) b.line(x-8+o,272,x+48+o,142,wood);
b.blob(x+54,132,17,violet); b.blob(x+48,124,7,cream);
for(let k=0;k<3;k++){const a=k*2.1;
  b.blob(x+54+Math.cos(a)*30,132+Math.sin(a)*18,5,violet);}
gems(x+2,224,3,violet);
// strip tier bawah
for(let t=0;t<4;t++){
  const x=80+t*220;
  P.text(b,x-28,326,"TIER +"+t,cream,1);
  gems(x-16,344,t,[120,225,255]);
  b.blob(x+52,344,6+t*2,[255,220,130]);
}
P.save(b,__dirname+"/senjata-cinematic.png");
console.log("senjata-cinematic.png");
