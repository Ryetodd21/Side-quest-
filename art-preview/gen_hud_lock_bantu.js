// Preview HUD Lock/Bantu: sebelum (remake PR48)
// vs sesudah (Lock di atas Parry, Dash baris atas,
// Bantu kecil bawah tengah antar UI).
// Codixel: palet terbatas, cluster tegas, tanpa gradien.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const b = new P.Buf(1280, 480);
const ink=[16,22,48],panel=[24,34,78],gold=[255,196,84],
cream=[255,243,214],grass=[62,140,70],grassD=[42,104,54],
road=[70,74,96],red=[220,70,70],cyan=[90,210,230],
purple=[150,110,230],green=[90,220,120],blue=[60,90,200];
function scene(x0,label){
  b.rect(x0,0,x0+639,479,grass);
  for(let y=0;y<480;y+=32)for(let x=x0;x<x0+640;x+=32)
    if(((x-x0)+y)%64===0)b.rect(x,y,Math.min(x+31,x0+639),y+31,grassD);
  b.rect(x0,250,x0+639,300,road);
  // hero tengah: view pemain harus tetap luas
  b.rect(x0+246,238,x0+274,292,blue);
  b.blob(x0+260,226,17,[242,196,150]);
  b.line(x0+274,252,x0+306,232,cream);
  P.text(b,x0+16,456,label,gold,2);
}
const btn=(x,y,r,c,lb)=>{
  b.blob(x,y,r,ink); b.blob(x,y,Math.max(2,r-3),panel);
  b.blob(x,y-Math.round(r*0.32),Math.max(2,Math.round(r*0.22)),c);
  if(lb)P.text(b,x-lb.length*3,y+Math.round(r*0.28),lb,cream,1);
};
// SEBELUM: panel 258x78, grid menjulang, joystick r52
scene(0,"SEBELUM PR48");
b.rect(28,8,246,72,panel);b.rect(28,8,246,11,gold);
P.text(b,40,20,"MUSE LV8 HP 10/14",cream,1);
for(let i=0;i<10;i++){b.rect(40+i*13,38,50+i*13,46,i<7?green:ink);
  b.rect(40+i*13,50,50+i*13,56,cyan);}
P.text(b,40,66,"PEDANG KOIN 283 INTI 2",cream,1);
b.rect(448,8,512,40,panel);P.text(b,458,20,"PETA",cream,1);
b.rect(518,8,612,40,panel);P.text(b,528,20,"ATURAN",cream,1);
b.blob(76,404,44,ink);b.blob(76,404,22,blue);
btn(578,418,34,red,"ATK");btn(502,418,26,purple,"SKILL");
btn(432,418,24,cyan,"DASH");btn(366,418,17,green,"");
P.text(b,351,423,"BANTU",green,1);
btn(578,342,26,cyan,"PARRY");btn(502,342,26,green,"LOMPAT");
btn(432,342,23,gold,"LOCK");btn(366,342,23,purple,"ANTI");
btn(366,266,24,cyan,"KONTEKS");
// SESUDAH: panel 218x64, busur dua baris safe-edge,
// Serang r34 mentok tepi, Bantu r17 baris bawah,
// Lompat diagonal, joystick r44
scene(640,"SESUDAH LOCK BANTU");
b.rect(668,8,886,72,panel);b.rect(668,8,886,11,gold);
P.text(b,678,18,"MUSE LV8 HP 10/14",cream,1);
for(let i=0;i<10;i++){b.rect(678+i*11,34,687+i*11,41,i<7?green:ink);
  b.rect(678+i*11,44,687+i*11,49,cyan);}
P.text(b,678,56,"PEDANG KOIN 283",cream,1);
b.rect(1106,8,1162,36,panel);P.text(b,1114,18,"PETA",cream,1);
b.rect(1168,8,1252,36,panel);P.text(b,1174,18,"PENGATURAN",cream,1);
btn(1086,22,14,gold,"");
btn(692,100,23,[240,150,200],"");
btn(692,154,21,green,"");
b.blob(716,404,44,ink);b.blob(716,404,22,blue);
// busur: kanan safe-edge x=1252, bawah y=452 (persis Rust)
btn(1218,418,34,red,"ATK");btn(1142,418,26,purple,"SKILL");
btn(960,435,17,green,"");
P.text(b,945,440,"BANTU",green,1);
btn(1218,342,26,cyan,"PARRY");btn(1142,342,26,green,"LOMPAT");
btn(1072,342,24,cyan,"DASH");btn(1006,342,23,purple,"ANTI");
btn(1218,266,23,gold,"LOCK");btn(1006,266,24,cyan,"KONTEKS");
P.text(b,700,210,"VIEW LEBIH LUAS",gold,1);
P.save(b,__dirname+"/hud-lock-bantu.png");
console.log("hud-lock-bantu.png");
