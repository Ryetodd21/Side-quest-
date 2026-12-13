// Preview selarasan animasi senjata-tangan (Codixel):
// 4 senjata x 3 frame (ancang/tengah/akhir). Tangan SELALU
// di grip senjata -- titik yang sama, seperti hand_anchors
// di render3d.rs. Ramp hue-shift, band datar.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 132, H = 96;
const un = a => a.map(c => P.unpack(c));
const sky = un(P.hueRamp(4, { hue: 232, sat: 0.42, light: [0.10, 0.30] }));
const gnd = un(P.hueRamp(4, { hue: 125, sat: 0.45, light: [0.16, 0.40] }));
const ink = [18, 16, 30], skin = [250, 205, 160];
const gi = [42, 62, 140], giD = [28, 40, 96], red = [205, 42, 52];
const steel = [232, 238, 250], gold = [232, 182, 76];
const wood = [150, 104, 62], orb = [255, 150, 70];
function backdrop(b) {
  P.sky(b, { y0: 0, y1: 76, cols: [...sky].reverse() });
  b.rect(0, 76, W, H, gnd[1]); b.rect(0, 76, W, 79, gnd[3]);
  for (let x = 0; x < W; x += 4) b.rect(x, 74, x + 2, 76, gnd[2]);
}
// hero samping menghadap kanan; hr/hl = titik tangan (grip)
function hero(b, hr, hl) {
  const cx = 44, feet = 78;
  b.rect(cx - 7, feet - 26, cx + 7, feet - 4, giD);      // hakama
  b.rect(cx - 8, feet - 46, cx + 8, feet - 24, gi);      // gi
  b.rect(cx - 8, feet - 28, cx + 8, feet - 24, red);     // obi
  b.rect(cx - 6, feet - 62, cx + 6, feet - 46, skin);    // kepala
  b.rect(cx - 6, feet - 62, cx + 6, feet - 57, ink);     // rambut
  b.rect(cx - 7, feet - 58, cx + 7, feet - 55, red);     // hachimaki
  b.rect(cx + 2, feet - 53, cx + 4, feet - 51, ink);     // mata
  const sh = [cx + 4, feet - 43], shL = [cx - 4, feet - 43];
  // lengan: bahu -> tangan persis di grip
  b.line(shL[0], shL[1], hl[0], hl[1], giD);
  b.line(shL[0], shL[1] + 2, hl[0], hl[1] + 2, giD);
  b.line(sh[0], sh[1], hr[0], hr[1], gi);
  b.line(sh[0], sh[1] + 2, hr[0], hr[1] + 2, gi);
  b.rect(hl[0] - 2, hl[1] - 2, hl[0] + 2, hl[1] + 2, skin);
  b.rect(hr[0] - 2, hr[1] - 2, hr[0] + 2, hr[1] + 2, skin);
}
function frame(weapon, phase) { // phase 0 ancang 1 tengah 2 akhir
  const b = new P.Buf(W, H); backdrop(b);
  const t = phase / 2;
  if (weapon === 0) { // pedang: tangan ikut busur tebas
    const a = -2.2 + t * 3.0;
    const hr = [44 + Math.cos(a) * 26 + 8, 44 + Math.sin(a) * 22];
    const tip = [hr[0] + Math.cos(a + 0.5) * 42,
                 hr[1] + Math.sin(a + 0.5) * 42];
    b.line(hr[0], hr[1], tip[0], tip[1], steel);
    b.line(hr[0], hr[1] + 1, tip[0], tip[1] + 1, steel);
    b.rect(hr[0] - 3, hr[1] - 3, hr[0] + 3, hr[1] + 3, gold);
    hero(b, hr, [36, 58]);
  } else if (weapon === 1) { // tombak: dua tangan di poros
    const ext = Math.sin(t * Math.PI) * 22;
    const hr = [52 + ext * 0.4, 46], hl = [hr[0] + 20, 44];
    b.line(hr[0] - 26, 50, hl[0] + 44, 40, wood);
    b.line(hr[0] - 26, 51, hl[0] + 44, 41, wood);
    b.rect(hl[0] + 42, 37, hl[0] + 50, 43, steel);
    hero(b, hr, hl);
  } else if (weapon === 2) { // busur: kiri grip, kanan nock
    const pull = t * 24;
    const hl = [84, 36], hr = [84 - 8 - pull, 36];
    for (let i = 0; i <= 8; i++) {
      const a = -1.22 + 2.44 * i / 8;
      b.rect(hl[0] + Math.cos(a) * 10 - 2, 36 + Math.sin(a) * 30 - 2,
             hl[0] + Math.cos(a) * 10 + 2, 36 + Math.sin(a) * 30 + 2, wood);
    }
    b.line(hl[0] + 3, 8, hr[0], hr[1], steel);
    b.line(hr[0], hr[1], hl[0] + 3, 64, steel);
    b.line(hr[0], hr[1], 122, 36, gold); // anak panah
    hero(b, hr, hl);
  } else { // mage: tongkat di tangan kanan terangkat
    const hr = [58, 52 - t * 18], top = [hr[0] + 6, hr[1] - 34];
    b.line(hr[0], hr[1] + 24, top[0], top[1], wood);
    b.line(hr[0] + 1, hr[1] + 24, top[0] + 1, top[1], wood);
    const r = 5 + t * 4;
    b.rect(top[0] - r, top[1] - r - 4, top[0] + r, top[1] + r - 4, orb);
    b.rect(top[0] - 2, top[1] - r - 2, top[0] + 2, top[1] - 2, steel);
    hero(b, hr, [64, 44 - t * 8]);
  }
  return b;
}
const names = ["PEDANG", "TOMBAK", "BUSUR", "MAGE"];
const items = [];
for (let w = 0; w < 4; w++)
  for (let ph = 0; ph < 3; ph++)
    items.push({ buf: frame(w, ph),
      label: names[w] + " " + ["ANCANG", "TENGAH", "AKHIR"][ph] });
P.save(P.sheet(items, { cols: 3, scale: 2, gap: 6 }),
       __dirname + "/selarasan.png");
console.log("selarasan.png");
