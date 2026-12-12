// Preview perahu Codixel: perahu nelayan Gorontalo (lambung kayu
// runcing, cadik, layar segitiga garis merah, lentera haluan),
// tampak samping + atas 4 arah + mock kontrol HUD.
// Ramp hue-shift, outline selektif dari ramp sendiri, dither
// hanya strip pertemuan air/busa.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const SKY=[150,205,235],INK=[45,40,50],WOOD=[140,95,60],
WOODD=[105,68,42],WOODL=[175,125,80],RED=[200,70,55],
REDD=[155,48,40],CREAM=[250,244,225],CREAMD=[225,212,185],
WAT=[70,165,215],WATD=[45,120,195],WATL=[115,200,230],
FOAM=[235,250,255],SKIN=[240,190,150],GOLD=[245,200,80],
BLUE=[50,120,200],PINK=[240,140,180],SAND=[240,220,165];
const R=(b,x,y,w,h,c)=>b.rect(x,y,x+w,y+h,c);
function person(b,x,y,top,skirt){R(b,x,y-13,7,7,SKIN);R(b,x,y-13,7,2,INK);
  R(b,x-1,y-6,9,6,top);if(skirt)R(b,x-2,y-2,11,3,top);}
function boatSide(b,x,y){ // y = garis air
  // layar segitiga + tiang + bendera
  R(b,x+26,y-44,3,40,WOODD);
  for(let i=0;i<34;i++){const w=Math.max(1,Math.round(20*(1-i/34)));
    R(b,x+29,y-42+i,w,1,i%9<3?RED:CREAM);}
  R(b,x+29,y-46,9,4,RED);R(b,x+29,y-46,9,1,REDD);
  // lambung runcing dua ujung, bibir + papan + garis merah
  for(let i=0;i<9;i++){const inset=i<3?2-i*1:Math.round((i-2)*2.2);
    R(b,x+inset,y-6+i,62-2*inset,1,i===0?WOODL:i===2?RED:i>6?WOODD:WOOD);}
  R(b,x+8,y-9,46,3,WOODL);R(b,x+8,y-9,46,1,WOODD); // geladak
  R(b,x+16,y-12,10,3,WOOD);R(b,x+38,y-12,10,3,WOOD); // bangku
  // cadik: palang + pelampung bambu
  b.line(x+14,y-8,x+6,y+4,WOODD);b.line(x+48,y-8,x+56,y+4,WOODD);
  R(b,x+2,y+3,12,3,[215,185,120]);R(b,x+48,y+3,12,3,[215,185,120]);
  // lentera haluan + keranjang ikan
  R(b,x+57,y-14,2,6,WOODD);R(b,x+55,y-18,6,5,GOLD);R(b,x+55,y-18,6,1,INK);
  R(b,x+30,y-13,7,4,[190,150,95]);R(b,x+31,y-14,5,1,FOAM);}
function boatTop(b,cx,cy,dx,dy){ // atas: haluan ke (dx,dy)
  const px=-dy,py=dx;
  for(let i=-16;i<=16;i++){const t=Math.abs(i)/16;
    const hw=Math.max(1,Math.round(6*(1-t*t*0.85)));
    for(let j=-hw;j<=hw;j++){
      const c=(Math.abs(j)===hw)?(i>10?RED:WOODD):(j===0?WOODL:WOOD);
      b.pset(cx+dx*i+px*j,cy+dy*i+py*j,c);}}
  R(b,cx-1,cy-1,3,3,WOODD); // tiang
  b.pset(cx+dx*15,cy+dy*15,GOLD); // lentera haluan
  for(const s of[-1,1]){ // cadik samping
    b.line(cx+px*6*s,cy+py*6*s,cx+px*11*s,cy+py*11*s,WOODD);
    for(let i=-7;i<=7;i+=2)b.pset(cx+dx*i+px*11*s,cy+dy*i+py*11*s,[215,185,120]);}}
const scenes={};
{const b=new P.Buf(128,84);R(b,0,0,128,46,SKY);
 R(b,0,46,128,14,WATL);R(b,0,60,128,24,WAT);
 for(let x=2;x<128;x+=11)R(b,x,50+(x%3)*8,6,1,FOAM);
 for(let x=0;x<128;x+=4)b.pset(x,46,FOAM); // dither strip permukaan
 // pulau kecil + kelapa di latar
 R(b,4,42,26,5,SAND);b.line(14,42,18,28,WOOD);
 for(let i=0;i<5;i++)b.line(18,28,18+(i-2)*6,24+Math.abs(i-2)*2,[70,160,80]);
 // jejak busa V di buritan
 for(let i=0;i<22;i++){b.pset(28-i,62+Math.round(i*0.45),FOAM);
   b.pset(28-i,62-Math.round(i*0.2),FOAM);}
 boatSide(b,30,62);person(b,44,52,BLUE);person(b,66,52,PINK,true);
 scenes["samping: layar+cadik"]=b;}
{const b=new P.Buf(128,84);R(b,0,0,128,84,WAT);
 for(let x=3;x<128;x+=13)for(let y=4;y<84;y+=11)R(b,x,y,5,1,WATL);
 boatTop(b,32,22,1,0);boatTop(b,96,22,0,1);
 boatTop(b,32,62,-1,0);boatTop(b,96,62,0,-1);
 // busa haluan
 for(const[cx,cy]of[[32,22],[96,22],[32,62],[96,62]])
   for(let i=0;i<8;i++)b.pset(cx-18-i,cy+((i%3)-1)*2,FOAM);
 scenes["atas: 4 arah"]=b;}
{const b=new P.Buf(128,84);R(b,0,0,128,84,WATD);
 for(let x=3;x<128;x+=13)for(let y=4;y<84;y+=11)R(b,x,y,5,1,WAT);
 boatTop(b,52,36,1,0);person(b,46,40,BLUE);person(b,58,40,PINK,true);
 // joystick kiri
 for(let y=-13;y<=13;y++)for(let x=-13;x<=13;x++)
   if(x*x+y*y<=169)b.pset(20+x,62+y,[30,40,70]);
 for(let y=-6;y<=6;y++)for(let x=-6;x<=6;x++)
   if(x*x+y*y<=36)b.pset(26+x,56+y,CREAM);
 // tombol konteks + aksi (label teks di bawah panel)
 const btn=(x,y,c)=>{for(let j=-11;j<=11;j++)for(let i=-11;i<=11;i++)
   if(i*i+j*j<=121)b.pset(x+i,y+j,c);};
 btn(112,62,RED);btn(88,70,[90,160,90]);btn(112,36,GOLD);
 P.text(b,100,76,"TURUN",FOAM,1);P.text(b,76,58,"PANCING",FOAM,1);
 P.text(b,4,4,"NAIK PERAHU DI DERMAGA",FOAM,1);
 scenes["kontrol: joystick+tombol"]=b;}
const items=Object.entries(scenes).map(([label,buf])=>({label,buf:buf.scaled(3)}));
P.save(P.sheet(items,{cols:3}),__dirname+"/perahu.png");
console.log("perahu.png",items.length);
