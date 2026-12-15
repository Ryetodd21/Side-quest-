// Preview partikel pedang cinematic Muse N One (Codixel):
// anticipation gather -> action trail -> impact burst, plus
// finisher emas, dua tangan busur ganda, tusuk koridor.
// Palet terbatas hue-shift, band datar, cluster pixel.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 720, H = 400;
const un = a => a.map(c => P.unpack(c));
const grass = un(P.hueRamp(4, { hue: 112, sat: 0.55, light: [0.22, 0.50] }));
const ink = [22, 20, 38], cream = [255, 243, 214];
const gold = [255, 196, 84], steel = [225, 232, 240];
const teal = [28, 128, 132], navy = [52, 56, 96];
const maroon = [146, 44, 52], skin = [242, 196, 150];
const cyan = [140, 220, 255], mint = [165, 242, 205];
const leaf = [96, 190, 92], dust = [196, 170, 120];
const purple = [150, 120, 230], orange = [255, 150, 70];

function panel(b, x, y, label) {
  b.rect(x, y, x + 228, y + 172, grass[1]);
  b.rect(x, y + 138, x + 228, y + 172, grass[2]);
  b.rect(x, y, x + 228, y + 16, ink);
  P.text(b, x + 6, y + 5, label, gold, 1);
  // rumput cluster deterministik
  for (let i = 0; i < 42; i++) {
    const gx = x + 8 + (i * 53) % 212, gy = y + 132 + (i * 29) % 34;
    b.line(gx, gy, gx + 2, gy - 6, i % 3 ? leaf : grass[3]);
  }
}
function hero(b, x, y, blade, two) {
  b.rect(x - 18, y + 2, x + 20, y + 5, grass[0]);
  b.line(x, y - 34, x - 12, y, navy); b.line(x + 2, y - 34, x + 14, y, navy);
  b.line(x, y - 34, x - 10, y, navy); b.line(x + 2, y - 34, x + 16, y, navy);
  b.poly([[x - 10, y - 30], [x + 10, y - 30], [x + 12, y - 58], [x - 8, y - 58]], teal);
  b.rect(x - 10, y - 38, x + 11, y - 31, maroon);
  b.blob(x + 2, y - 70, 11, skin); b.blob(x - 3, y - 77, 8, ink);
  b.rect(x - 10, y - 74, x - 5, y - 58, ink);
  const hand = [x + 18, y - 48];
  b.line(x + 6, y - 54, hand[0], hand[1], teal);
  if (two) b.line(x - 6, y - 54, hand[0] - 4, hand[1] + 3, teal);
  else { // tameng counter-balance
    b.poly([[x - 24, y - 62], [x - 13, y - 58], [x - 13, y - 34], [x - 24, y - 30]], purple);
    b.blob(x - 18, y - 46, 4, gold);
  }
  b.line(hand[0], hand[1], blade[0], blade[1], steel);
  b.line(hand[0], hand[1] + 2, blade[0], blade[1] + 2, [155, 170, 195]);
  b.blob(hand[0], hand[1], 4, skin);
}
function arc(b, cx, cy, r, a0, a1, col, n, size) {
  for (let i = 0; i < n; i++) {
    const f = i / (n - 1), a = a0 + (a1 - a0) * f;
    const x = cx + Math.cos(a) * r, y = cy + Math.sin(a) * r * 0.72;
    const tx = -Math.sin(a), ty = Math.cos(a) * 0.72;
    for (let k = 0; k < 3; k++)
      b.blob(x - tx * k * 7, y - ty * k * 7, size - k, col);
  }
}
function sparks(b, cx, cy, col, n, r) {
  for (let i = 0; i < n; i++) {
    const a = i / n * Math.PI * 2 + (i % 5) * 0.11;
    const x = cx + Math.cos(a) * r, y = cy + Math.sin(a) * r * 0.8;
    b.line(cx, cy, x, y, col); b.blob(x, y, 3, cream);
  }
}
function leaves(b, cx, cy, n) {
  for (let i = 0; i < n; i++) {
    const x = cx - 70 + i * 15, y = cy + Math.sin(i * 1.7) * 10;
    b.rect(x, y, x + 5, y + 3, i % 2 ? leaf : dust);
    b.line(x, y + 5, x + 9, y + 1, dust);
  }
}
const b = new P.Buf(W, H);
b.rect(0, 0, W, H, ink);
P.text(b, 12, 8, "PARTIKEL PEDANG CINEMATIC - ANTICIPATION ACTION IMPACT", cream, 1);
const panels = [
  ["1 ANTICIPATION GATHER", (x, y) => {
    hero(b, x + 82, y + 132, [x + 42, y + 58]);
    for (let i = 0; i < 18; i++) {
      const a = -2.4 + i * 0.24, r = 78 - (i % 4) * 7;
      const px = x + 96 + Math.cos(a) * r, py = y + 82 + Math.sin(a) * r * 0.62;
      b.line(px, py, x + 104, y + 72, cyan); b.blob(px, py, 3, mint);
    }
    leaves(b, x + 112, y + 140, 9);
  }],
  ["2 ACTION TRAIL BUSUR", (x, y) => {
    hero(b, x + 82, y + 132, [x + 178, y + 54]);
    arc(b, x + 96, y + 86, 82, -1.25, 0.75, cyan, 15, 4);
    arc(b, x + 96, y + 86, 66, -1.1, 0.65, mint, 12, 3);
    sparks(b, x + 170, y + 66, gold, 7, 24);
    leaves(b, x + 116, y + 142, 10);
  }],
  ["3 IMPACT BURST", (x, y) => {
    hero(b, x + 70, y + 132, [x + 150, y + 76]);
    b.blob(x + 168, y + 104, 17, maroon); b.blob(x + 168, y + 88, 11, purple);
    sparks(b, x + 162, y + 82, orange, 14, 42);
    sparks(b, x + 162, y + 82, cream, 8, 24);
    leaves(b, x + 150, y + 144, 9);
  }],
  ["4 FINISHER EMAS", (x, y) => {
    hero(b, x + 82, y + 132, [x + 186, y + 42]);
    arc(b, x + 96, y + 86, 90, -1.45, 0.9, gold, 17, 5);
    arc(b, x + 96, y + 86, 72, -1.3, 0.8, orange, 14, 3);
    sparks(b, x + 184, y + 58, cream, 10, 30);
    leaves(b, x + 116, y + 144, 11);
  }],
  ["5 DUA TANGAN 2T", (x, y) => {
    hero(b, x + 82, y + 132, [x + 184, y + 62], true);
    arc(b, x + 96, y + 86, 88, -1.3, 0.85, steel, 16, 4);
    arc(b, x + 96, y + 86, 68, -1.2, 0.75, cyan, 14, 3);
    leaves(b, x + 116, y + 144, 10);
  }],
  ["6 TUSUK KORIDOR", (x, y) => {
    hero(b, x + 62, y + 132, [x + 204, y + 78]);
    for (let i = 0; i < 16; i++) {
      const px = x + 92 + i * 7, lane = i % 3 === 0 ? 0 : i % 3 === 1 ? 8 : -8;
      b.line(px, y + 82 + lane, px + 16, y + 82 + lane * 1.4,
             lane === 0 ? cream : cyan);
      b.blob(px, y + 82 + lane, 3, cyan);
    }
    sparks(b, x + 204, y + 80, gold, 8, 22);
  }],
];
panels.forEach(([label, draw], i) => {
  const x = 8 + (i % 3) * 238, y = 26 + Math.floor(i / 3) * 184;
  panel(b, x, y, label); draw(x, y);
});
P.save(b, __dirname + "/partikel-pedang-cinematic.png");
console.log("partikel-pedang-cinematic.png", W, H);
