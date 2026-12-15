// Preview HUD kompak referensi Mobile Legends + lock segala
// arah + hit hadap karakter (Codixel, palet terbatas).
const P=require(process.env.HOME+"/workspace/custom-skills/codixel/core/pixel.js");
const b=new P.Buf(640,360);
const ink=[18,24,52],panel=[24,34,78],gold=[255,196,84],cream=[255,243,214],grass=[62,140,70],grassD=[42,104,54],red=[220,70,70],cyan=[90,210,230],purple=[150,110,230];
b.rect(0,0,639,359,grass);
for(let y=0;y<360;y+=24)for(let x=0;x<640;x+=24)if((x+y)%48===0)b.rect(x,y,x+23,y+23,grassD);
b.rect(0,190,639,230,[70,74,96]); // jalan
// panel HP kompak kiri atas
b.rect(14,8,272,86,panel);b.rect(14,8,272,12,gold);
P.text(b,24,18,"MUSE LV8  HP 10/14",cream,1);
for(let i=0;i<10;i++)b.rect(24+i*13,34,34+i*13,42,i<7?[80,220,100]:ink);
for(let i=0;i<10;i++)b.rect(24+i*13,46,34+i*13,52,cyan);
P.text(b,24,60,"PEDANG KOIN 283 INTI 2",cream,1);
b.rect(24,74,260,79,ink);b.rect(24,74,180,79,purple);
// pojok kanan kecil
b.rect(470,8,532,40,panel);P.text(b,482,20,"PETA",cream,1);
b.rect(538,8,626,40,panel);P.text(b,548,20,"ATURAN",cream,1);
b.blob(452,24,16,panel);b.blob(452,64,18,panel);P.text(b,448,58,"U",gold,1);
// joystick kecil + cluster skill ML kanan bawah
b.blob(92,272,52,[30,40,80]);b.blob(92,272,27,[60,90,200]);
const btn=(x,y,r,c,lb)=>{b.blob(x,y,r,[24,30,64]);b.blob(x,y,r-3,c);P.text(b,x-lb.length*3,y-3,lb,cream,1);};
btn(564,298,40,red,"ATK");btn(468,298,31,purple,"TUSUK");btn(372,298,30,cyan,"KONTEKS");
btn(564,214,31,cyan,"PARRY");btn(468,214,28,gold,"LOCK");btn(372,214,28,cyan,"DASH");
btn(564,140,28,cyan,"BANTU");btn(468,140,28,cyan,"LOMPAT");btn(372,140,28,purple,"ANTI");
// hero hadap kiri (bukan kamera), musuh belakang ke-lock emas
b.rect(300,210,322,250,[40,90,180]);b.blob(311,200,14,[242,196,150]);b.line(300,225,262,210,cream);b.line(300,225,268,244,purple);
b.rect(190,205,212,248,red);b.blob(201,196,13,[242,196,150]);
b.blob(201,176,7,gold);b.line(201,183,201,196,gold);
P.text(b,150,150,"LOCK BELAKANG OK",gold,1);
P.text(b,238,268,"HIT IKUT HADAP KARAKTER",cream,1);
P.save(b.scaled(2),__dirname+"/hud-ml.png");console.log("hud-ml.png");
