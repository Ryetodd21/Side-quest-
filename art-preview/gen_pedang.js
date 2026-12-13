// Preview pedang Muse N One (Codixel pixel.js): 9 langkah
// combo (basis Lv1 + unlock tiap 5 level) + 2 skill buff.
// Satu bahasa dengan render game: busur slash tebal warna tier
// + inti putih + partikel, bentuk khas per langkah (silang X,
// putaran, jatuhan, gelombang rendah, mahkota), ikon Tameng /
// Anti-Sihir + cincin aura. Ramp hue-shift, band datar.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 150, H = 104;
const un = a => a.map(c => P.unpack(c));
const night = un(P.hueRamp(4, { hue: 232, sat: 0.42, light: [0.10, 0.30] }));
const ground = un(P.hueRamp(4, { hue: 125, sat: 0.45, light: [0.16, 0.40] }));
const ink = [18, 16, 30], skin = [250, 205, 160];
const gi = [42, 62, 140], giD = [28, 40, 96], red = [205, 42, 52];
const steel = [232, 238, 250], gold = [232, 182, 76];
const STEPS = [
  ["LV1 PEMBUKA", [140, 230, 255], 0, 1],
  ["LV1 BALIK", [166, 242, 217], 1, -1],
  ["LV1 PENUTUP", [217, 235, 255], 0, 1],
  ["LV5 BAYU", [115, 242, 140], 2, -1],
  ["LV10 SILANG", [255, 242, 140], 3, 1],
  ["LV15 PUTARAN", [89, 230, 115], 4, 1],
  ["LV20 BINTANG", [191, 166, 255], 5, 1],
  ["LV25 DANAU", [89, 191, 255], 6, -1],
  ["LV30 FAJAR", [255, 184, 76], 7, 1],
];
function hero(b, cx, feet, flip) {
  // samurai cluster: hakama, gi, kepala+hachimaki, katana
  b.poly([[cx - 11, feet], [cx + 11, feet], [cx + 6, feet - 24],
          [cx - 6, feet - 24]], giD);
  b.rect(cx - 8, feet - 42, cx + 8, feet - 22, gi);
  b.rect(cx - 8, feet - 42, cx - 3, feet - 22, giD);
  b.rect(cx - 8, feet - 27, cx + 8, feet - 23, red); // obi
  b.blob(cx, feet - 50, 8, skin);
  b.rect(cx - 8, feet - 58, cx + 8, feet - 52, ink); // rambut
  b.rect(cx - 8, feet - 54, cx + 8, feet - 51, red); // hachimaki
  b.rect(cx + flip * 8, feet - 54, cx + flip * 15, feet - 51, red);
  b.rect(cx + flip * 3, feet - 49, cx + flip * 5, feet - 47, ink);
  const hx = cx + flip * 12, hy = feet - 34;
  b.line(cx + flip * 6, feet - 38, hx, hy, skin);
  return [hx, hy];
}
function arc(b, cx, cy, r, a0, a1, col, thick) {
  for (let i = 0; i <= 42; i++) {
    const a = a0 + (a1 - a0) * i / 42;
    const fade = i / 42;
    const c = P.mix(col, [255, 255, 255], fade * 0.45);
    b.blob(cx + Math.cos(a) * r, cy + Math.sin(a) * r,
           thick * (0.55 + fade * 0.6), c);
  }
  for (let i = 24; i <= 42; i++) { // inti putih ujung ayun
    const a = a0 + (a1 - a0) * i / 42;
    b.blob(cx + Math.cos(a) * (r - 3), cy + Math.sin(a) * (r - 3),
           thick * 0.42, [255, 255, 255]);
  }
}
function panel(step) {
  const [label, col, shape, sign] = STEPS[step];
  const b = new P.Buf(W, H);
  P.sky(b, { y0: 0, y1: 82, cols: [...night].reverse() });
  b.rect(0, 82, W, H, ground[1]); b.rect(0, 82, W, 85, ground[3]);
  for (let x = 3; x < W; x += 9) b.rect(x, 88 + (x % 3) * 4, x + 4, 90 + (x % 3) * 4, ground[2]);
  const cx = 52, feet = 92, cy = feet - 36;
  const r = 34 + step * 2.2;
  // ghost arc tertinggal (lebih gelap, lebih kecil)
  arc(b, cx, cy, r - 9, sign * -1.9, sign * 0.4,
      P.mix(col, night[0], 0.55), 3.2);
  if (shape === 4) { // putaran penuh
    arc(b, cx, cy, r, -3.1, 3.1, col, 4.4);
  } else if (shape === 5) { // jatuhan vertikal
    arc(b, cx, cy - 8, r, -1.5, 0.5, col, 4.4);
    for (let y = 8; y < 78; y += 5)
      b.blob(cx + r - 2, y, 3.6, P.mix(col, [255, 255, 255], y / 110));
  } else if (shape === 6) { // gelombang rendah
    arc(b, cx, feet - 8, r + 6, -2.6, -0.4, col, 4.2);
    arc(b, cx, feet - 4, r - 4, -2.4, -0.6,
        P.mix(col, [255, 255, 255], 0.3), 2.6);
  } else {
    arc(b, cx, cy, r, sign * -2.0, sign * 0.75, col, 4.4);
    if (shape === 3) // silang X
      arc(b, cx, cy - 14, r - 5, 2.4, 4.6,
          P.mix(col, [255, 255, 255], 0.25), 3.4);
    if (shape === 7) { // mahkota: cincin tanah + kepala
      arc(b, cx, feet - 2, r + 8, -3.0, -0.1, gold, 3.0);
      arc(b, cx, feet - 66, 13, -3.1, 3.1, gold, 2.6);
    }
    if (shape === 2) // bayu: garis angin
      for (let i = 0; i < 4; i++)
        b.line(78, 26 + i * 13, 128 - i * 8, 22 + i * 13,
               P.mix(col, night[0], 0.25));
  }
  const [hx, hy] = hero(b, cx, feet, 1);
  const tipA = sign * 0.75;
  for (let i = 0; i <= 10; i++) { // bilah tebal terbaca di ujung ayun
    const f = i / 10;
    b.blob(hx + Math.cos(tipA) * 34 * f,
           hy + Math.sin(tipA) * 34 * f, 2.6 - f * 1.2, steel);
    b.blob(hx + Math.cos(tipA) * 34 * f,
           hy + Math.sin(tipA) * 34 * f - 2, 1.3,
           [255, 255, 255]);
  }
  b.blob(hx, hy, 3.4, gold);
  b.line(hx, hy, hx - Math.cos(tipA) * 9, hy - Math.sin(tipA) * 9, ink);
  // partikel ujung tebasan
  const rng = P.rng(700 + step);
  for (let i = 0; i < 12; i++) {
    const a = sign * (0.2 + rng() * 0.8);
    b.rect(cx + Math.cos(a) * (r + rng() * 14),
           cy + Math.sin(a) * (r + rng() * 10), 3, 3,
           i % 3 ? col : gold);
  }
  return { buf: b, label };
}
function skillPanel(kind) {
  const b = new P.Buf(W, H);
  P.sky(b, { y0: 0, y1: 82, cols: [...night].reverse() });
  b.rect(0, 82, W, H, ground[1]); b.rect(0, 82, W, 85, ground[3]);
  const cx = 52, feet = 92;
  const col = kind === 0 ? [140, 217, 255] : [191, 140, 255];
  // cincin aura buff
  arc(b, cx, feet - 26, 30, -3.1, 3.1, col, 3.4);
  arc(b, cx, feet - 58, 20, -3.1, 3.1,
      P.mix(col, [255, 255, 255], 0.3), 2.6);
  hero(b, cx, feet, 1);
  // ikon besar kanan: tameng / orb dicoret
  const ix = 112, iy = 42;
  if (kind === 0) {
    b.poly([[ix - 20, iy - 26], [ix + 20, iy - 26], [ix + 20, iy + 6],
            [ix, iy + 28], [ix - 20, iy + 6]], [120, 170, 235]);
    b.poly([[ix - 20, iy - 26], [ix, iy - 26], [ix, iy + 28],
            [ix - 20, iy + 6]], [84, 128, 196]);
    b.rect(ix - 4, iy - 22, ix + 4, iy + 18, gold);
    b.rect(ix - 15, iy - 10, ix + 15, iy - 2, gold);
  } else {
    b.blob(ix, iy, 24, [158, 102, 250]);
    b.blob(ix - 8, iy - 9, 8, [230, 214, 255]);
    b.blob(ix + 9, iy + 10, 6, [110, 66, 190]);
    for (let i = 0; i < 9; i++)
      b.blob(ix - 26 + i * 6.5, iy + 26 - i * 6.5, 4.4,
             [255, 255, 255]);
  }
  return { buf: b, label: kind === 0 ? "TAMENG -50P FISIK" : "ANTI-SIHIR -60P" };
}
const items = STEPS.map((_, i) => panel(i));
items.push(skillPanel(0), skillPanel(1));
P.save(P.sheet(items, { cols: 3, scale: 2 }), __dirname + "/pedang.png");
console.log("pedang.png ditulis");
