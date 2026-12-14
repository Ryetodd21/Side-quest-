// Preview AI monster per karakter/level + desa Ponggo
// (Codixel pixel.js): serigala prediksi, ular kite, hyena
// hit-and-run, dua desa bertanda ungu + peti hadiah.
// Ramp hue-shift, band datar, dither hanya strip pertemuan.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 240, H = 150;
const un = a => a.map(c => P.unpack(c));
const grass = un(P.hueRamp(4, { hue: 112, sat: 0.5,
  light: [0.26, 0.52] }));
const night = un(P.hueRamp(4, { hue: 258, sat: 0.45,
  light: [0.16, 0.42] }));
const ink = [38, 34, 58], gold = [255, 196, 84];
const red = [232, 72, 60], purple = [168, 92, 232];
const cream = [255, 243, 214], skin = [238, 190, 150];
const blue = [64, 96, 200];

function ground(b, dark) {
  b.rect(0, 0, W, H, dark ? night[1] : grass[1]);
  b.rect(0, 0, W, 20, dark ? night[0] : grass[3]);
  for (let x = 0; x < W; x += 16)
    b.rect(x, 126, x + 8, 130, dark ? night[2] : grass[2]);
}
function hero(b, x, y) {
  b.rect(x - 3, y - 20, x + 3, y - 14, skin);
  b.rect(x - 3, y - 22, x + 3, y - 19, ink);
  b.rect(x - 4, y - 14, x + 4, y - 3, blue);
  b.rect(x - 4, y - 3, x - 1, y + 6, ink);
  b.rect(x + 1, y - 3, x + 4, y + 6, ink);
  b.line(x + 4, y - 12, x + 14, y - 20, cream); // katana
}
function beast(b, x, y, col, ear) {
  b.blob(x, y - 6, 12, col);
  b.blob(x - 4, y - 11, 5, P.mix(col, cream, 0.35));
  if (ear) { b.poly([[x - 8, y - 14], [x - 4, y - 24],
    [x - 1, y - 14]], col);
    b.poly([[x + 2, y - 14], [x + 6, y - 24],
    [x + 9, y - 14]], col); }
  b.rect(x - 5, y - 9, x - 2, y - 6, ink);
  b.rect(x + 3, y - 9, x + 6, y - 6, ink);
}
function arrow(b, x0, y0, x1, y1, col) {
  b.line(x0, y0, x1, y1, col);
  const dx = Math.sign(x1 - x0) || 1;
  b.line(x1, y1, x1 - dx * 6, y1 - 3, col);
  b.line(x1, y1, x1 - dx * 6, y1 + 3, col);
}
function label(b, t) { P.text(b, 8, 6, t, cream, 1); }

// 1 serigala prediksi: target di depan arah lari hero
const p1 = new P.Buf(W, H); ground(p1, false);
hero(p1, 150, 92); arrow(p1, 158, 96, 196, 96, gold);
beast(p1, 60, 92, [120, 128, 150], true);
arrow(p1, 76, 84, 188, 84, red);
b_ring(p1, 196, 92);
function b_ring(b, x, y) {
  for (let a = 0; a < 24; a++) {
    const t = a / 24 * Math.PI * 2;
    b.rect(x + Math.cos(t) * 10 - 1, y - 8 + Math.sin(t) * 10 - 1,
      x + Math.cos(t) * 10 + 1, y - 8 + Math.sin(t) * 10 + 1, red);
  }
}
label(p1, "SERIGALA PREDIKSI");
// 2 ular kite menjaga jarak
const p2 = new P.Buf(W, H); ground(p2, false);
hero(p2, 70, 92);
beast(p2, 176, 92, [72, 168, 92], false);
arrow(p2, 158, 84, 84, 84, purple); // ludah
arrow(p2, 190, 108, 216, 108, gold); // mundur jaga jarak
label(p2, "ULAR KITE");
// 3 hyena hit-and-run HP rendah
const p3 = new P.Buf(W, H); ground(p3, false);
hero(p3, 160, 92);
beast(p3, 84, 80, [196, 152, 92], true);
beast(p3, 60, 112, [176, 132, 80], true);
arrow(p3, 66, 72, 34, 56, gold);
p3.rect(52, 44, 92, 48, ink); p3.rect(52, 44, 64, 48, red);
label(p3, "HYENA MUNDUR HP RENDAH");
// 4 desa Ponggo malam: lentera ungu + peti emas
const p4 = new P.Buf(W, H); ground(p4, true);
for (let i = 0; i < 26; i++)
  p4.pset((i * 37) % W, (i * 13) % 44, cream);
p4.blob(206, 30, 11, cream); // bulan
p4.blob(214, 26, 10, night[0]);
// kepala Ponggo + usus merah
p4.blob(52, 52, 15, [232, 214, 196]);
p4.rect(34, 34, 70, 52, ink);
p4.rect(44, 50, 48, 54, gold); p4.rect(56, 50, 60, 54, gold);
for (let k = 0; k < 4; k++)
  p4.line(44 + k * 6, 66, 40 + k * 8, 96, red);
// peti hadiah + lentera ungu
for (const x of [128, 196]) {
  p4.rect(x - 4, 96, x + 4, 118, [120, 118, 128]);
  p4.blob(x, 90, 8, purple);
}
p4.rect(142, 100, 182, 122, [128, 84, 44]);
p4.rect(142, 92, 182, 102, [156, 104, 56]);
p4.rect(158, 92, 166, 122, gold);
label(p4, "DESA PONGGO + PETI HADIAH");

const sheet = P.sheet([
  { buf: p1, label: "PREDIKSI" }, { buf: p2, label: "KITE" },
  { buf: p3, label: "HIT AND RUN" },
  { buf: p4, label: "PONGGO 2 DESA" },
], { cols: 2, scale: 2 });
P.save(sheet, __dirname + "/ai-monster-ponggo.png");
console.log("saved ai-monster-ponggo.png");
