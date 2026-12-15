// Preview tombak Souls Muse N One (Codixel): coil ->
// thrust -> retract, shield-poke, Partizan dua tangan,
// koridor sempit. Palet terbatas, cluster pixel, band datar.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 960, H = 520;
const un = a => a.map(c => P.unpack(c));
const grass = un(P.hueRamp(4, { hue: 112, sat: 0.55, light: [0.22, 0.50] }));
const ink = [22, 20, 38], cream = [255, 243, 214];
const gold = [255, 196, 84], steel = [225, 232, 240];
const teal = [28, 128, 132], navy = [52, 56, 96];
const maroon = [146, 44, 52], skin = [242, 196, 150];
const cyan = [140, 220, 255], wood = [150, 100, 60];
const dust = [196, 170, 120], leaf = [96, 190, 92];
const shield = [108, 76, 158];

function panel(b, x, y, label) {
  b.rect(x, y, x + 300, y + 190, grass[1]);
  b.rect(x, y + 152, x + 300, y + 190, grass[2]);
  b.rect(x, y, x + 300, y + 16, ink);
  P.text(b, x + 6, y + 5, label, gold, 1);
  for (let i = 0; i < 48; i++) {
    const gx = x + 8 + (i * 53) % 284, gy = y + 148 + (i * 29) % 36;
    b.line(gx, gy, gx + 2, gy - 6, i % 3 ? leaf : grass[3]);
  }
}
function spear(b, back, tip) {
  b.line(back[0], back[1], tip[0], tip[1], wood);
  b.line(back[0], back[1] - 2, tip[0], tip[1] - 2, wood);
  b.blob(tip[0], tip[1], 7, steel);
  b.blob(tip[0] + 8, tip[1], 3, cream);
  b.blob(tip[0] - 14, tip[1] + 6, 4, maroon);
  b.blob(tip[0] - 14, tip[1] - 6, 3, gold);
}
function shieldDraw(b, x, y) {
  b.poly([[x - 13, y - 27], [x + 13, y - 27],
          [x + 10, y + 24], [x, y + 34], [x - 10, y + 24]], shield);
  b.rect(x - 13, y - 27, x + 13, y - 21, gold);
  b.blob(x, y, 6, gold);
  b.blob(x, y - 14, 4, maroon);
}
function hero(b, x, y, pose) {
  // pose: coil thrust retract poke partizan
  const crouch = pose === "coil" ? 8 : 4;
  const lean = pose === "thrust" || pose === "partizan" ? 10
    : pose === "coil" ? -6 : 2;
  b.rect(x - 24, y + 2, x + 34, y + 5, grass[0]);
  // kaki: depan lunge panjang saat thrust, belakang menekuk coil
  const front = pose === "thrust" ? 42 : 24;
  const back = pose === "coil" ? -30 : -22;
  b.line(x, y - 36 + crouch, x + front, y, navy);
  b.line(x - 2, y - 36 + crouch, x + back, y, navy);
  b.line(x + front, y, x + front + 12, y, ink);
  b.line(x + back, y, x + back + 10, y, ink);
  // badan rendah menyamping
  b.poly([[x - 12, y - 34 + crouch], [x + 12, y - 34 + crouch],
          [x + 14 + lean, y - 64 + crouch],
          [x - 8 + lean, y - 64 + crouch]], teal);
  b.rect(x - 12, y - 42 + crouch, x + 13, y - 35 + crouch, maroon);
  b.blob(x + 4 + lean, y - 78 + crouch, 11, skin);
  b.blob(x - 2 + lean, y - 86 + crouch, 8, ink);
  b.rect(x - 10 + lean, y - 82 + crouch, x - 5 + lean, y - 64 + crouch, ink);
  const sy = y - 62 + crouch;
  if (pose === "partizan") {
    // dua tangan pivot: kiri depan, poros menyapu lebar
    spear(b, [x - 58, sy + 34], [x + 118, sy - 26]);
    b.line(x + 8, sy + 6, x + 44, sy - 12, teal);
    b.line(x - 6, sy + 6, x - 10, sy + 17, teal);
    b.blob(x + 44, sy - 12, 5, skin);
    b.blob(x - 10, sy + 17, 5, skin);
    shieldDraw(b, x - 24, sy + 4); // di punggung
    for (let i = 0; i < 16; i++) {
      const a = -0.8 + i * 0.10;
      b.blob(x + 30 + Math.cos(a) * 104, sy + Math.sin(a) * 58, 3, cyan);
    }
    return;
  }
  if (pose === "poke") {
    // tameng terkunci depan dada, kanan menusuk di samping
    shieldDraw(b, x + 30, sy + 10);
    spear(b, [x - 52, sy - 22], [x + 104, sy - 22]);
    b.line(x + 8, sy + 4, x + 18, sy - 22, teal);
    b.blob(x + 18, sy - 22, 5, skin);
    b.blob(x + 24, sy + 4, 5, skin);
    return;
  }
  const ext = pose === "coil" ? -34 : pose === "thrust" ? 52 : 8;
  spear(b, [x - 72 + ext, sy], [x + 92 + ext, sy]);
  b.line(x + 8 + lean, sy + 4, x + 16 + ext, sy, teal);
  b.blob(x + 16 + ext, sy, 5, skin);
  shieldDraw(b, x + 26, sy + 10);
  if (pose === "coil")
    for (let i = 0; i < 12; i++)
      b.blob(x + 70 - i * 6, sy - 26 + (i % 4) * 12, 3, cyan);
  if (pose === "thrust")
    for (let i = 0; i < 7; i++)
      b.line(x + 60 + i * 14, sy - 12 + (i % 3) * 10,
             x + 86 + i * 14, sy - 12 + (i % 3) * 10, cyan);
  if (pose === "retract")
    for (let i = 0; i < 8; i++)
      b.blob(x + 92 - i * 9, sy + 18 - (i % 3) * 7, 3, dust);
}
const b = new P.Buf(W, H);
b.rect(0, 0, W, H, ink);
P.text(b, 16, 14, "TOMBAK SOULS - COIL THRUST RETRACT", gold, 2);
panel(b, 16, 44, "1 COIL 0-0,38 TARIK + PUTAR PINGGUL");
hero(b, 140, 210, "coil");
panel(b, 332, 44, "2 THRUST 0,38-0,58 LUNGE PANJANG");
hero(b, 450, 210, "thrust");
panel(b, 648, 44, "3 RETRACT WHIFF = KAKU +0,16 DTK");
hero(b, 770, 210, "retract");
panel(b, 16, 250, "4 SHIELD-POKE TAMENG TERKUNCI");
hero(b, 140, 416, "poke");
P.text(b, 28, 424, "REACH X0,68 STAMINA X1,45 DMG -1", cyan, 1);
panel(b, 332, 250, "5 DUA TANGAN PARTIZAN SWEEP");
hero(b, 450, 416, "partizan");
P.text(b, 344, 424, "DMG +1 CEPAT X0,88 BLOCK RAPUH", cyan, 1);
// koridor sempit: garis lurus tidak bounce dinding samping
panel(b, 648, 250, "6 KORIDOR SEMPIT GARIS LURUS");
b.rect(664, 282, 716, 424, navy);
b.rect(884, 282, 936, 424, navy);
for (let y = 292; y < 420; y += 22) {
  b.rect(664, y, 716, y + 3, ink);
  b.rect(884, y, 936, y + 3, ink);
}
hero(b, 770, 416, "thrust");
P.text(b, 660, 424, "DINDING SAMPING TIDAK BOUNCE", cyan, 1);
P.save(b, __dirname + "/tombak-souls.png");
console.log("tombak-souls.png");
