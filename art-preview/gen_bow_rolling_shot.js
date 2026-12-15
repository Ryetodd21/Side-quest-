// Preview Rolling Shot panah Muse N One (Codixel):
// roll -> half-draw quick-draw -> lepas, plus rig tali/
// panah/tangan. Palet terbatas, cluster pixel, band datar.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 720, H = 400;
const un = a => a.map(c => P.unpack(c));
const grass = un(P.hueRamp(4, { hue: 112, sat: 0.55, light: [0.22, 0.50] }));
const ink = [22, 20, 38], cream = [255, 243, 214];
const gold = [255, 196, 84], steel = [225, 232, 240];
const teal = [28, 128, 132], navy = [52, 56, 96];
const maroon = [146, 44, 52], skin = [242, 196, 150];
const cyan = [140, 220, 255], wood = [150, 100, 60];
const dust = [196, 170, 120], leaf = [96, 190, 92];

function panel(b, x, y, label) {
  b.rect(x, y, x + 228, y + 172, grass[1]);
  b.rect(x, y + 138, x + 228, y + 172, grass[2]);
  b.rect(x, y, x + 228, y + 16, ink);
  P.text(b, x + 6, y + 5, label, gold, 1);
  for (let i = 0; i < 42; i++) {
    const gx = x + 8 + (i * 53) % 212, gy = y + 132 + (i * 29) % 34;
    b.line(gx, gy, gx + 2, gy - 6, i % 3 ? leaf : grass[3]);
  }
}
// busur + tali + panah: grip, nock=tangan kanan, poros
// panah satu garis lewat grip (rig sama dengan game)
function bow(b, grip, nock, tip) {
  const top = [grip[0] - 14, grip[1] - 52];
  const bot = [grip[0] - 14, grip[1] + 52];
  for (let i = 0; i <= 8; i++) {
    const f = i / 8, a = -1.22 + 2.44 * f;
    const px = grip[0] - 14 + Math.cos(a) * 14;
    const py = grip[1] + Math.sin(a) * 52;
    if (i) b.line(prev[0], prev[1], px, py, wood);
    var prev = [px, py];
  }
  b.blob(top[0] + 6, top[1], 3, gold);
  b.blob(bot[0] + 6, bot[1], 3, gold);
  b.line(top[0] + 6, top[1], nock[0], nock[1], cream);
  b.line(nock[0], nock[1], bot[0] + 6, bot[1], cream);
  if (tip) {
    b.line(nock[0], nock[1], tip[0], tip[1], wood);
    b.blob(tip[0], tip[1], 3, steel);
    b.blob(nock[0], nock[1] - 5, 3, maroon);
    b.blob(nock[0], nock[1] + 5, 3, cream);
  }
  b.blob(grip[0], grip[1], 4, maroon);
}
function hero(b, x, y, roll, draw) {
  b.rect(x - 18, y + 2, x + 20, y + 5, grass[0]);
  if (roll) { // tuck gulingan, busur tertinggal belakang
    b.blob(x, y - 26, 20, teal);
    b.blob(x + 14, y - 40, 10, skin);
    b.blob(x + 10, y - 47, 8, ink);
    b.line(x - 8, y - 14, x - 24, y - 2, navy);
    b.line(x + 6, y - 12, x + 20, y - 4, navy);
    bow(b, [x - 34, y - 34], [x - 40, y - 34], null);
    for (let i = 0; i < 12; i++)
      b.blob(x - 30 - i * 7, y - 6 - (i % 4) * 5, 3, dust);
    return;
  }
  b.line(x, y - 34, x - 12, y, navy);
  b.line(x + 2, y - 34, x + 16, y, navy);
  b.poly([[x - 10, y - 30], [x + 10, y - 30],
          [x + 12, y - 58], [x - 8, y - 58]], teal);
  b.rect(x - 10, y - 38, x + 11, y - 31, maroon);
  b.blob(x + 2, y - 70, 11, skin);
  b.blob(x - 3, y - 77, 8, ink);
  b.rect(x - 10, y - 74, x - 5, y - 58, ink);
  const grip = [x + 34, y - 62];
  // half-draw: nock di pipi, kurva rig yang sama
  const nock = draw ? [x + 8, y - 62] : [x + 22, y - 40];
  b.line(x + 6, y - 56, grip[0], grip[1], teal);
  b.line(x - 6, y - 56, nock[0], nock[1], teal);
  bow(b, grip, nock, draw ? [grip[0] + 52, grip[1]] : null);
  b.blob(grip[0], grip[1], 4, skin);
  b.blob(nock[0], nock[1], 4, skin);
}
const b = new P.Buf(W, H);
b.rect(0, 0, W, H, ink);
P.text(b, 16, 14, "ROLLING SHOT PANAH - DS3 QUICK-DRAW", gold, 2);
panel(b, 16, 44, "1 ROLL + SERANG");
hero(b, 140, 190, true, false);
panel(b, 256, 44, "2 HALF-DRAW 0,35 DTK");
hero(b, 350, 190, false, true);
for (let i = 0; i < 14; i++) { // partikel busur cinematic
  const a = -0.7 + i * 0.11;
  b.blob(384 + Math.cos(a) * 58, 128 + Math.sin(a) * 44, 3, cyan);
}
panel(b, 496, 44, "3 LEPAS / TAHAN PENUH");
hero(b, 580, 190, false, false);
for (let i = 0; i < 5; i++)
  b.line(640 + i * 12, 128 - i * 3, 676 + i * 12, 128 - i * 3, cyan);
b.blob(700, 116, 4, steel);
// rig closeup bawah: tali-nock-tangan-poros segaris
b.rect(16, 236, 704, 384, navy);
P.text(b, 28, 248, "RIG: TALI = NOCK = TANGAN KANAN, POROS LEWAT GRIP KIRI", gold, 1);
bow(b, [330, 322], [238, 322], [520, 322]);
b.blob(330, 322, 7, skin); b.blob(238, 322, 7, skin);
P.text(b, 300, 356, "GRIP", cream, 1);
P.text(b, 206, 356, "NOCK", cream, 1);
P.text(b, 500, 356, "UJUNG", cream, 1);
P.text(b, 28, 368, "JEDA ANTI-SPAM 1,0 DTK TETAP - STAMINA DASH 16 + ROLLING 8", cyan, 1);
P.save(b, __dirname + "/bow-rolling-shot.png");
console.log("bow-rolling-shot.png");
