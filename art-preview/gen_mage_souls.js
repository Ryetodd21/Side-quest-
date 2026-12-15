// Preview Mage Souls Muse N One (Codixel): catalyst cast
// anticipation/channel/release per elemen, heal berlutut,
// switch berputar, Rolling Cast + catalyst dua tangan.
// Palet datar hue-shift, cluster tegas, tanpa gradien.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 960, H = 360;
const ink = [22, 20, 38], cream = [255, 243, 214];
const gold = [255, 196, 84], teal = [28, 128, 132];
const navy = [52, 56, 96], skin = [242, 196, 150];
const wood = [150, 100, 60], grass = [74, 140, 74];
const dark = [46, 96, 52], white = [245, 248, 255];
const b = new P.Buf(W, H);
b.rect(0, 0, W, H, grass);
b.rect(0, 292, W, H, dark);
b.rect(0, 0, W, 36, ink);
P.text(b, 12, 11, "MAGE SOULS - CATALYST CAST", gold, 2);
P.text(b, 620, 11, "FP/STAMINA - 1T/2T - ROLLING", cream, 1);

// figur voxel sederhana: kaki strafe, jubah, kepala,
// catalyst dari tangan kanan ke orb elemen di (ox,oy)
function mage(x, opt) {
  const { orb, ox, oy, kneel, two, lean } = opt;
  const hipY = kneel ? 240 : 214;
  const chest = [x + lean, kneel ? 198 : 166];
  const head = [x + lean, kneel ? 174 : 142];
  // kaki strafe tebal; heal: lutut belakang menapak
  for (const o of [-4, -2, 0, 2, 4]) {
    if (kneel) {
      b.line(x + o, hipY, x + 30 + o, 256, navy);
      b.line(x + 30 + o, 256, x + 32 + o, 288, navy);
      b.line(x + o, hipY, x - 10 + o, 284, navy);
      b.line(x - 10 + o, 284, x - 38 + o, 288, navy);
    } else {
      b.line(x + o, hipY, x + 32 + o, 288, navy);
      b.line(x + o, hipY, x - 32 + o, 254, navy);
      b.line(x - 32 + o, 254, x - 42 + o, 288, navy);
    }
  }
  // jubah: dada berisi + rok melebar ke pinggul
  b.rect(chest[0] - 17, chest[1], chest[0] + 17, hipY, teal);
  for (let r = 0; r < 22; r++)
    b.rect(x - 17 - r * 0.55, hipY - 22 + r,
           x + 17 + r * 0.55, hipY - 21 + r, teal);
  b.rect(x - 18, hipY - 12, x + 18, hipY - 4, gold);
  b.rect(chest[0] - 17, chest[1], chest[0] - 11, hipY,
         [20, 96, 104]);
  b.blob(head[0], head[1], 14, skin);
  b.rect(head[0] - 14, head[1] - 15, head[0] + 14,
         head[1] - 4, ink);
  b.rect(head[0] - 14, head[1] - 8, head[0] + 14,
         head[1] - 4, gold);
  const handR = kneel ? [x + 14, 150] : [x + 32, chest[1] + 20];
  const handL = kneel ? [x - 14, 150]
                : two ? [x + 16, chest[1] + 34]
                      : [x - 36, chest[1] + 8];
  for (const o of [-3, -1, 1, 3]) {
    b.line(chest[0] + 10 + o, chest[1] + 8, handR[0] + o,
           handR[1], teal);
    b.line(chest[0] - 10 + o, chest[1] + 8, handL[0] + o,
           handL[1], teal);
    b.blob(handR[0], handR[1], 5, skin);
    b.blob(handL[0], handL[1], 5, skin);
    b.line(handR[0] + o, handR[1] + 46, ox + o, oy, wood);
    if (two || kneel)
      b.line(handL[0] + o, handL[1] + 24, ox + o, oy, wood);
  }
  b.blob(ox, oy, 13, orb);
  b.blob(ox - 3, oy - 3, 6, white);
  for (let k = 0; k < 3; k++) {
    const a = k * 2.1 + 0.6;
    b.blob(ox + Math.cos(a) * 24, oy + Math.sin(a) * 15,
           4, orb);
  }
  return [ox, oy];
}

function panel(i, label, sub) {
  const x = i * 120 + 60;
  b.rect(i * 120 + 6, 44, i * 120 + 114, 62, ink);
  P.text(b, i * 120 + 12, 49, label, gold, 1);
  P.text(b, i * 120 + 10, 308, sub, cream, 1);
  return x;
}

// Api: condong depan, lidah naik
let x = panel(0, "API", "CONDONG+NAIK");
let o = mage(x, { orb: [255, 115, 46], ox: x + 44, oy: 96,
                  lean: 10 });
for (let k = 0; k < 6; k++)
  b.blob(o[0] + (k % 3 - 1) * 10, o[1] - 22 - k * 9,
         6 - k * 0.6, k < 3 ? [255, 150, 60] : gold);
// Air: twist, cincin ombak keluar
x = panel(1, "AIR", "TWIST+CINCIN");
o = mage(x, { orb: [77, 166, 255], ox: x + 52, oy: 120,
              lean: -6 });
for (let k = 0; k < 10; k++) {
  const a = k * Math.PI / 5;
  b.blob(o[0] + Math.cos(a) * 34, o[1] + Math.sin(a) * 20,
         4, [140, 205, 255]);
}
// Petir: tegak, orb lurus ke target, zigzag
x = panel(2, "PETIR", "TEGAK+ZIGZAG");
o = mage(x, { orb: [217, 230, 255], ox: x + 56, oy: 128,
              lean: 0 });
let px = o[0], py = o[1];
for (let k = 1; k <= 4; k++) {
  const nx = o[0] + k * 12, ny = o[1] + (k % 2 ? -14 : 10);
  b.line(px, py, nx, ny, white); b.line(px, py + 2, nx, ny + 2,
                                        gold);
  px = nx; py = ny;
}
// Tanah: jongkok rendah, bongkah naik dari tanah
x = panel(3, "TANAH", "JONGKOK+BONGKAH");
o = mage(x, { orb: [184, 133, 77], ox: x + 42, oy: 196,
              lean: 6 });
for (let k = 0; k < 7; k++)
  b.rect(o[0] - 34 + k * 11, 272 - (k % 3) * 16,
         o[0] - 26 + k * 11, 288, [140, 104, 64]);
// Cahaya: tegak terbuka, salib emas
x = panel(4, "CAHAYA", "TERBUKA+SALIB");
o = mage(x, { orb: [255, 224, 115], ox: x + 36, oy: 84,
              lean: -4 });
b.rect(o[0] - 3, o[1] - 34, o[0] + 3, o[1] + 34, gold);
b.rect(o[0] - 30, o[1] - 3, o[0] + 30, o[1] + 3, gold);
// Heal miracle: berlutut, catalyst di atas kepala
x = panel(5, "HEAL", "BERLUTUT+ANGKAT");
o = mage(x, { orb: [115, 255, 153], ox: x + 6, oy: 92,
              kneel: true, two: true, lean: 0 });
for (let k = 0; k < 8; k++)
  b.blob(x - 36 + k * 10, 250 - (k % 4) * 22, 4,
         [150, 255, 180]);
// Switch: catalyst berputar, cincin orbit elemen baru
x = panel(6, "SWITCH", "PUTAR+ORBIT");
o = mage(x, { orb: [184, 133, 77], ox: x - 40, oy: 104,
              lean: 0 });
for (let k = 0; k < 12; k++) {
  const a = k * Math.PI / 6;
  b.blob(x + Math.cos(a) * 46, 168 + Math.sin(a) * 26, 4,
         k % 2 ? gold : [184, 133, 77]);
}
// Rolling Cast + 2T: dash ghost + grip dua tangan
x = panel(7, "ROLL+2T", "CEPAT+KUAT LAMBAT");
for (let g = 1; g <= 2; g++) {
  b.blob(x - 34 - g * 22, 150 + g * 10, 11, [110, 175, 185]);
  b.rect(x - 46 - g * 22, 162 + g * 10, x - 22 - g * 22,
         238 + g * 10, [110, 175, 185]);
}
o = mage(x, { orb: [255, 115, 46], ox: x + 44, oy: 92,
              two: true, lean: 12 });
for (let k = 0; k < 6; k++)
  b.line(x - 58, 210 + k * 12, x - 18, 210 + k * 12, cream);

P.text(b, 12, 334,
       "ANCANG 0-32 - CHANNEL - RELEASE - PULIH - CANCEL 82",
       gold, 1);
P.save(b, __dirname + "/mage-souls.png");
console.log("mage-souls.png");
