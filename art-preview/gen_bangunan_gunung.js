// Preview Codixel: fasad bangunan + profil gunung.
// Aturan: ramp hue-shift, band datar, dither hanya strip
// pertemuan, selective outline dari ramp sendiri, siluet dulu.
const P = require(process.env.HOME + "/workspace/custom-skills/codixel/core/pixel.js");
const C = (h,s,l)=>P.hsl(h,s,l);
// ramp bahan (hue-shift: gelap ke biru, terang ke kuning)
const plaster=[C(38,.32,.62),C(42,.38,.76),C(46,.42,.86),C(50,.45,.93)];
const plank=[C(24,.45,.22),C(28,.5,.32),C(32,.52,.42),C(36,.5,.54)];
const brick=[C(8,.5,.3),C(12,.55,.4),C(16,.58,.5),C(20,.6,.62)];
const tile=[C(6,.55,.26),C(10,.6,.36),C(14,.62,.47),C(18,.65,.6)];
const tileB=[C(216,.4,.3),C(212,.42,.42),C(208,.45,.55),C(44,.5,.72)];
const thatch=[C(30,.45,.26),C(34,.5,.38),C(38,.52,.5),C(42,.55,.64)];
const wood=[C(22,.45,.2),C(26,.48,.3),C(30,.5,.4),C(34,.5,.52)];
const stone=[C(230,.08,.3),C(228,.08,.42),C(226,.08,.55),C(44,.12,.72)];
const glass=[C(212,.38,.26),C(208,.4,.42),C(202,.42,.6),C(48,.8,.74)];
const teal=[C(168,.55,.24),C(164,.58,.36),C(160,.6,.48),C(150,.6,.64)];
const leaf=[C(130,.45,.2),C(122,.5,.3),C(114,.52,.42),C(80,.55,.58)];
const rock=[C(235,.1,.24),C(232,.1,.36),C(228,.1,.5),C(40,.14,.68)];
const INK=C(250,.18,.14), GOLD=C(42,.8,.55), RED=C(2,.65,.45), CREAM=C(46,.5,.92);

function buf(w,h,sky){const b=new P.Buf(w,h);for(let y=0;y<h;y++)for(let x=0;x<w;x++)b.pset(x,y,sky);return b;}
function R(b,x,y,w,h,c){b.rect(x,y,x+w-1,y+h-1,c);}
function ground(b,y){R(b,0,y,b.w,b.h-y,leaf[1]);R(b,0,y,b.w,2,leaf[2]);
  for(let x=2;x<b.w;x+=7){b.pset(x,y+3,leaf[3]);b.pset(x+1,y+4,leaf[0]);}}
// atap pelana fasad: segitiga berbaris genting + bubungan + lis
function gable(b,cx,topY,halfW,baseY,ramp,gableWall){
  for(let y=topY;y<=baseY;y++){
    const t=(y-topY)/(baseY-topY), hw=Math.round(halfW*t);
    const row=Math.floor((y-topY)/3)%2;
    for(let x=cx-hw;x<=cx+hw;x++){
      const edge=(x===cx-hw||x===cx+hw);
      let c=ramp[2]; if((x-cx)%8===0)c=ramp[1];
      if(y%3===2)c=ramp[0]; if(edge)c=ramp[0];
      if(x<cx-hw+3)c=ramp[2];
      b.pset(x,y,c);
    }
  }
  // segitiga dinding bawah atap (gable end) di tengah
  for(let y=topY+8;y<=baseY;y++){
    const t=(y-topY-8)/Math.max(1,baseY-topY-8), hw=Math.round((halfW-9)*t);
    for(let x=cx-hw;x<=cx+hw;x++)b.pset(x,y,gableWall);
  }
  R(b,cx-2,topY-2,5,3,ramp[0]); // bubungan
  R(b,cx-halfW-2,baseY+1,halfW*2+5,2,wood[0]); // lis eave bayangan
}
function window_(b,x,y,w,h,shutter){
  R(b,x-1,y-1,w+2,h+2,wood[0]);
  R(b,x,y,w,h,glass[1]);
  R(b,x,y,w,3,CREAM);R(b,x,y+3,w,1,glass[2]); b.pset(x+1,y+3,glass[3]); b.pset(x+2,y+4,glass[3]);
  R(b,x+Math.floor(w/2),y,1,h,wood[0]); R(b,x,y+Math.floor(h/2),w,1,wood[0]);
  if(shutter){R(b,x-4,y-1,3,h+2,shutter);R(b,x+w+1,y-1,3,h+2,shutter);
    for(let i=0;i<h;i+=3){b.pset(x-3,y+i,wood[0]);b.pset(x+w+2,y+i,wood[0]);}}
  R(b,x-2,y+h+1,w+4,2,stone[2]); // ambang
}
function door(b,x,y,w,h,c){
  R(b,x-1,y-2,w+2,h+2,wood[0]); R(b,x,y,w,h,c);
  for(let i=3;i<h;i+=6)R(b,x,y+i,w,1,wood[0]);
  R(b,x+Math.floor(w/2),y,1,h,wood[1]);
  b.pset(x+w-3,y+Math.floor(h/2),GOLD);b.pset(x+w-3,y+Math.floor(h/2)+1,GOLD);
}
function foundation(b,x,y,w){R(b,x-2,y,w+4,5,stone[1]);
  for(let i=0;i<w;i+=8){R(b,x+i,y,1,5,stone[0]);b.pset(x+i+3,y+1,stone[3]);}
  R(b,x-2,y,w+4,1,stone[2]);}

function houseA(){ // plester krem, teras berpilar, genting merah
  const b=buf(104,80,C(205,.55,.82)); ground(b,70);
  R(b,22,34,60,36,plaster[2]); R(b,22,34,5,36,plaster[3]); R(b,74,34,8,36,plaster[1]);
  R(b,22,34,60,3,plaster[3]);
  gable(b,52,8,36,34,tile,plaster[1]);
  R(b,49,22,6,7,wood[0]);R(b,50,23,4,5,glass[2]); // ventilasi gable
  foundation(b,22,66,60);
  // teras: atap miring + pilar + lantai kayu
  for(let i=0;i<7;i++)R(b,34-i,40+i,36+i*2,1,i%3===2?tile[0]:tile[1]);
  R(b,32,47,40,2,wood[0]);
  for(const px of[35,66]){R(b,px,49,3,19,wood[1]);R(b,px,49,1,19,wood[3]);}
  R(b,32,68,40,3,wood[2]);
  door(b,47,50,11,18,wood[2]);
  window_(b,26,42,9,12,teal[1]); window_(b,70,42,9,12,teal[1]);
  R(b,44,71,17,2,stone[2]);R(b,42,73,21,2,stone[1]); // undakan
  return b;
}
function houseB(){ // papan kayu panggung, rumbia, tangga
  const b=buf(104,80,C(205,.55,.82)); ground(b,72);
  for(const px of[26,44,62,76]){R(b,px,58,4,15,wood[0]);}
  R(b,20,32,64,27,plank[2]);
  for(let y=36;y<59;y+=4)R(b,20,y,64,1,plank[0]);
  R(b,20,32,6,27,plank[3]);R(b,76,32,8,27,plank[1]);
  gable(b,52,6,38,32,thatch,plank[1]);
  foundation(b,20,59,64);
  door(b,46,40,11,19,wood[1]);
  window_(b,27,40,9,11,null); window_(b,68,40,9,11,null);
  for(let i=0;i<5;i++)R(b,44-i*2,61+i*3,17,2,wood[2]); // tangga
  R(b,84,50,3,10,wood[1]);R(b,82,46,7,5,RED); // jemuran kecil
  return b;
}
function houseC(){ // bata, atap perisai biru, cerobong
  const b=buf(104,80,C(205,.55,.82)); ground(b,70);
  R(b,24,36,56,34,brick[2]);
  for(let y=39;y<70;y+=4){R(b,24,y,56,1,CREAM);
    for(let x=24+((y/4)%2)*6;x<80;x+=12)R(b,x,y-3,1,3,CREAM);}
  R(b,24,36,5,34,brick[3]);R(b,73,36,7,34,brick[1]);
  // perisai: trapesium berbaris
  for(let y=14;y<=36;y++){const t=(y-14)/22,hw=Math.round(16+22*t);
    for(let x=52-hw;x<=52+hw;x++){let c=tileB[2]; if((x-52)%8===0)c=tileB[1];
      if(y%3===2)c=tileB[0]; if(x<52-hw+4)c=tileB[2]; b.pset(x,y,c);}}
  R(b,36,11,33,4,tileB[0]);R(b,14,37,76,2,wood[0]);
  R(b,70,4,7,12,brick[1]);R(b,69,3,9,3,stone[1]); // cerobong
  foundation(b,24,66,56);
  door(b,47,50,11,20,teal[1]);
  window_(b,29,44,9,12,wood[2]);window_(b,66,44,9,12,wood[2]);
  return b;
}
function warung(){
  const b=buf(104,80,C(205,.55,.82)); ground(b,70);
  R(b,26,38,52,32,plank[2]);for(let y=42;y<70;y+=4)R(b,26,y,52,1,plank[0]);
  gable(b,52,16,32,38,tile,plank[1]);
  // tenda garis + papan nama
  for(let i=0;i<8;i++)for(let x=22;x<82;x++)
    b.pset(x,42+i,Math.floor((x-22)/6)%2?CREAM:RED);
  R(b,22,50,60,2,wood[0]);
  R(b,38,32,28,7,wood[2]);R(b,40,34,24,2,GOLD);R(b,44,37,16,1,wood[0]);
  // meja dagangan + peti + stoples
  R(b,30,60,44,3,wood[1]);R(b,32,63,3,8,wood[0]);R(b,69,63,3,8,wood[0]);
  for(let i=0;i<5;i++){R(b,33+i*8,53,6,7,[RED,GOLD,teal[2],leaf[2],brick[3]][i]);
    R(b,34+i*8,51,4,2,wood[0]);}
  door(b,78,48,9,22,wood[1]);
  R(b,14,62,9,9,wood[2]);R(b,14,62,9,2,wood[0]);
  return b;
}
function mosque(){
  const b=buf(120,92,C(205,.55,.82)); ground(b,82);
  R(b,24,48,58,34,CREAM);R(b,24,48,6,34,C(46,.5,.96));R(b,74,48,8,34,plaster[1]);
  R(b,20,44,66,5,teal[1]);R(b,20,44,66,2,teal[2]);
  // drum + kubah bertingkat rusuk + finial sabit
  R(b,38,36,30,9,CREAM);for(let x=41;x<68;x+=6)R(b,x,38,3,6,glass[1]);
  for(let y=0;y<26;y++){const t=y/25,hw=Math.round(19*Math.sin(Math.acos(Math.min(1,t*1.15))));
    for(let x=53-hw;x<=53+hw;x++){let c=teal[1+((Math.floor((x-53)/5))%2)];
      if(x<53-hw+4)c=teal[3]; if(x>53+hw-5)c=teal[0]; b.pset(x,36-y,c);}}
  R(b,52,4,2,7,GOLD);
  for(let a=0;a<12;a++){const t=a/11*Math.PI*1.5;
    b.pset(53+Math.round(Math.cos(t)*4),4+Math.round(Math.sin(t)*4)-2,GOLD);}
  // jendela lengkung
  for(const wx of[30,46,64]){R(b,wx,58,9,16,wood[0]);
    R(b,wx+1,60,7,13,glass[1]);R(b,wx+2,56,5,5,glass[2]);
    R(b,wx+4,58,1,15,wood[0]);}
  door(b,49,64,9,18,teal[1]);
  foundation(b,24,78,58);
  // menara
  R(b,90,30,13,52,CREAM);R(b,90,30,3,52,C(46,.5,.96));
  R(b,87,52,19,4,teal[1]);R(b,94,38,5,9,glass[1]);
  for(let y=0;y<16;y++){const hw=Math.round(9*(1-y/16));
    for(let x=96-hw;x<=96+hw;x++)b.pset(x,30-y,x<96-hw+3?teal[3]:teal[1]);}
  R(b,95,10,2,6,GOLD);
  return b;
}
function campus(){
  const b=buf(120,84,C(205,.55,.82)); ground(b,74);
  R(b,16,30,88,44,plaster[2]);R(b,16,30,7,44,plaster[3]);R(b,95,30,9,44,plaster[1]);
  R(b,12,24,96,7,tileB[1]);R(b,12,24,96,2,tileB[2]); // slab aksen
  R(b,42,14,36,10,CREAM);R(b,45,17,30,2,tileB[1]);R(b,50,20,20,2,stone[1]); // papan nama
  for(let r=0;r<2;r++)for(let i=0;i<6;i++)window_(b,24+i*14,36+r*20,8,11,null);
  // teras kolom
  R(b,20,58,80,3,stone[2]);
  for(let i=0;i<7;i++){const x=22+i*12;R(b,x,61,4,13,CREAM);R(b,x,61,1,13,C(46,.5,.96));}
  door(b,55,60,11,14,glass[0]);
  foundation(b,16,70,88);
  return b;
}
function shed(){
  const b=buf(88,72,C(205,.55,.82)); ground(b,64);
  R(b,20,34,48,30,plank[1]);
  for(let x=24;x<68;x+=6)R(b,x,34,1,30,plank[0]);
  for(let y=16;y<=34;y++){const hw=Math.round(10+17*(y-16)/18);
    for(let x=44-hw;x<=44+hw;x++){let c=stone[1+((x%4===0)?1:0)];
      if(y%4===3)c=stone[0]; b.pset(x,y,c);}} // seng landai
  R(b,34,13,21,4,stone[0]);
  // pintu geser X-brace
  R(b,34,42,20,22,wood[2]);R(b,34,42,20,2,wood[0]);R(b,34,62,20,2,wood[0]);
  for(let i=0;i<18;i++){b.pset(35+i,43+i,wood[0]);b.pset(52-i,43+i,wood[0]);}
  foundation(b,20,60,48);
  return b;
}
// profil gunung: punggungan puncak/pelana, strata, band vegetasi,
// scree, tebing retak, air terjun ke danau
function mountain(){
  const b=buf(220,120,C(205,.5,.84));
  R(b,0,0,220,26,C(208,.5,.78));
  for(const[cx,cy]of[[30,12],[150,8],[195,18]])
    for(let y=0;y<7;y++)for(let x=-16;x<17;x++)
      if(x*x/256+y*y/12<1)b.pset(cx+x,cy+y,y>4?C(210,.25,.88):CREAM);
  const peaks=[[0,84],[34,52],[58,30],[86,56],[112,44],[140,18],[168,48],[196,36],[220,62]];
  const ridge=x=>{
    for(let i=0;i<peaks.length-1;i++){const[x0,y0]=peaks[i],[x1,y1]=peaks[i+1];
      if(x>=x0&&x<=x1){const t=(x-x0)/(x1-x0);
        return Math.round(y0+(y1-y0)*(t*t*(3-2*t)) + Math.sin(x*.4)*1.2);}}
    return 84;};
  // blob vegetasi deterministik (cluster, bukan garis diagonal)
  const blob=(x,y,s)=>{const gx=Math.floor(x/s),gy=Math.floor(y/s);
    let h=(gx*374761393+gy*668265263)^0x5bf03635;h=(h^(h>>13))*1274126177;
    return ((h^(h>>16))>>>0)%100;};
  for(let x=0;x<220;x++){
    const top=ridge(x), slope=ridge(Math.min(219,x+3))-ridge(Math.max(0,x-3));
    for(let y=top;y<108;y++){
      const d=y-top; let c;
      const vegLine=34+blob(x,0,26)*0.35; // batas hutan tak rata
      if(d<2)c=rock[3];
      else if(y<vegLine){ // batu tinggi: faset ikut kemiringan
        c=slope<-2?rock[2]:slope>2?rock[0]:rock[1];
        if(d%9===8)c=rock[0];                    // strata mengikuti kontur
        if(blob(x,y,4)<8)c=rock[3];             // bidang terang cluster
      } else if(y<vegLine+16){ // band campur batu+semak
        c=blob(x,y,4)<46?leaf[0]:rock[1];
        if(d%11===10)c=rock[0];
      } else { // hutan lereng: cluster kanopi 6px, terang di pucuk blob
        const v=blob(x,y,4);
        c=v<30?leaf[0]:v<72?leaf[1]:leaf[2];
        if(y>92)c=leaf[2];
      }
      if(y>96&&blob(x,y,5)<10)c=rock[2]; // scree kaki cluster jarang
      b.pset(x,y,c);
    }
  }
  for(let i=0;i<40;i++){const x=6+((i*53)%208),y=ridge(x)+16+((i*31)%30);
    if(y>100)continue;
    R(b,x,y,1,3,wood[0]);
    for(let r=0;r<3;r++)R(b,x-2+r,y-4+r*2,5-r*2,2,leaf[0]);}
  // air terjun sempit bergaris vertikal dari pelana
  for(let y=50;y<104;y++)for(let x=137;x<143;x++)
    b.pset(x,y,(x%2)?C(198,.6,.7):C(192,.65,.82));
  R(b,133,102,14,3,CREAM);
  R(b,0,106,220,14,C(202,.6,.55));R(b,0,106,220,2,C(195,.65,.75));
  for(let x=8;x<220;x+=17)R(b,x,110+(x%5),7,1,C(190,.7,.85));
  return b;
}
const items=[
 {buf:houseA(),label:"RUMAH PLASTER TERAS"},{buf:houseB(),label:"RUMAH PAPAN PANGUNG"},
 {buf:houseC(),label:"RUMAH BATA PERISAI"},{buf:warung(),label:"WARUNG"},
 {buf:mosque(),label:"MASJID"},{buf:campus(),label:"KAMPUS"},
 {buf:shed(),label:"GUDANG"},{buf:mountain(),label:"GUNUNG PROFIL"}];
P.save(P.sheet(items,{cols:4,scale:3,gap:10}),__dirname+"/bangunan-gunung.png");
console.log("ok");
