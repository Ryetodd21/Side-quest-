// Preview layout HUD Codixel: mock aspek HP 20:9, 4:3, kidal.
// Grid tombol 3 kolom berjarak tetap, hierarki panel/chip jelas,
// flat band + outline selektif, label terbaca (game-ui-ux).
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const NAVY=[16,28,78], NAVY2=[24,44,112], GOLD=[235,190,92],
  WHITE=[245,248,255], GREEN=[90,220,110], CYAN=[110,220,245],
  RED=[245,105,95], PURPLE=[195,150,255], PINK=[240,150,215],
  SKY=[140,215,255], BROWN=[215,160,95], GRASS=[95,175,85],
  GRASS2=[75,150,70], DIRT=[170,130,85], ROAD=[85,90,100];
function rect(b,x,y,w,h,c){for(let j=0;j<h;j++)for(let i=0;i<w;i++)
  b.pset(x+i,y+j,c);}
function frame(b,x,y,w,h,c){rect(b,x,y,w,2,c);rect(b,x,y+h-2,w,2,c);
  rect(b,x,y,2,h,c);rect(b,x+w-2,y,2,h,c);}
function circ(b,cx,cy,r,fill,ring){
  for(let y=-r;y<=r;y++)for(let x=-r;x<=r;x++){
    const d=Math.sqrt(x*x+y*y);
    if(d<=r) b.pset(cx+x,cy+y, d>r-3?ring:fill);}}
function label(b,x,y,t,c){P.text(b,x,y,t,c,1);}
function mock(W,mirror){
  const H=480,b=new P.Buf(W,H);
  // latar desa sederhana: rumput band, jalan, rumah siluet
  rect(b,0,0,W,H,GRASS);
  for(let y=0;y<H;y+=48)for(let x=0;x<W;x+=48)
    if(((x+y)/48)%2)rect(b,x,y,48,48,GRASS2);
  rect(b,W/2-40,0,80,H,ROAD); rect(b,W/2-2,0,4,H,WHITE);
  rect(b,W/2-230,120,120,90,DIRT); rect(b,W/2-240,100,140,28,[150,70,55]);
  rect(b,W/2+130,150,110,84,DIRT); rect(b,W/2+120,132,130,26,[90,110,140]);
  const mx=x=>mirror?W-x:x;
  // panel HP kiri (kidal kanan), margin 12 sejajar grid
  const hx=mirror?W-342:12;
  rect(b,hx,12,330,92,NAVY); frame(b,hx,12,330,92,WHITE);
  rect(b,hx,12,330,5,NAVY2);
  label(b,hx+16,24,"HANA SI MIKO",WHITE);
  label(b,hx+238,24,"HP 10/10",GOLD);
  for(let i=0;i<10;i++){rect(b,hx+34+i*17,48,14,11,GREEN);
    rect(b,hx+34+i*17,63,14,8,CYAN);}
  label(b,hx+16,82,"PANAH BAHAN 6 IKAN 0 KOIN 0",WHITE);
  // Karakter di bawah panel HP, sejajar margin
  const kx=mirror?W-50:50;
  circ(b,kx,148,38,NAVY,PINK); label(b,kx-24,142,"KARAK",WHITE);
  label(b,kx-18,154,"TER",WHITE);
  // pojok Peta + Pengaturan (label muat penuh)
  const px=mirror?12:W-240;
  rect(b,px,12,88,42,NAVY); frame(b,px,12,88,42,WHITE);
  label(b,px+18,28,"PETA",WHITE);
  rect(b,px+96,12,132,42,NAVY); frame(b,px+96,12,132,42,WHITE);
  label(b,px+112,28,"PENGATURAN",WHITE);
  // satu chip jam/reputasi + objektif quest di bawahnya
  const cw=210,cx=mirror?12:W-12-cw;
  rect(b,cx,62,cw,22,NAVY); rect(b,cx,62,4,22,GREEN);
  label(b,cx+10,68,"17:19 PETANG WARGA BIASA",WHITE);
  const qw=330,qx=mirror?12:W-12-qw;
  rect(b,qx,110,qw,34,NAVY); frame(b,qx,110,qw,34,GOLD);
  label(b,qx+14,122,"Q KEMBALI KE PEMBERI QUEST",GOLD);
  // joystick
  const jx=mirror?W-100:100;
  circ(b,jx,380,66,[30,45,90],WHITE);
  circ(b,jx,380,32,[60,95,180],CYAN);
  // grid tombol aksi 3 kolom: jarak tetap 124 x 108
  const cols=[72,196,320],rows=[68,176,284];
  const btns=[
    ["SERANG",0,0,50,RED],["SKILL",1,0,40,PURPLE],
    ["PANCING",2,0,38,BROWN],["PARRY",0,1,40,CYAN],
    ["TAS",1,1,38,GOLD],["DASH",2,1,36,SKY],
    ["BANTU",0,2,36,GREEN]];
  for(const[t,c,r,rad,col]of btns){
    const x=mirror?cols[c]:W-cols[c],y=H-rows[r];
    circ(b,x,y,rad,NAVY,col);
    label(b,x-t.length*3,y-3,t,WHITE);}
  return b;
}
const sheet=P.sheet([
  {buf:mock(1067,false),label:"20-9 NORMAL"},
  {buf:mock(640,false),label:"4-3 NORMAL"},
  {buf:mock(1067,true),label:"20-9 KIDAL"},
],{cols:1,scale:1,gap:14});
P.save(sheet,__dirname+"/layout.png");
console.log("layout.png",sheet.w,sheet.h);
