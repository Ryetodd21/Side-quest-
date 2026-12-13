// Preview panah Muse N One (Codixel pixel.js): 9 langkah combo
// (basis Lv1 + unlock tiap 5 level, jeda 1 dtk), skill Api 6 dtk
// (2x + burn + penetrasi), Rage jeda 0,6 dtk. Bahasa sama dengan
// game: busur melentur, tali, anak panah jejak warna tier, api
// oranye berinti kuning. Ramp hue-shift, band datar, dither hanya
// strip pertemuan langit/tanah.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 150, H = 104;
const un = a => a.map(c => P.unpack(c));
const night = un(P.hueRamp(4, { hue: 232, sat: 0.42, light: [0.10, 0.30] }));
const ground = un(P.hueRamp(4, { hue: 125, sat: 0.45, light: [0.16, 0.40] }));
const ink = [18, 16, 30], skin = [250, 205, 160];
const gi = [42, 62, 140], giD = [28, 40, 96], red = [205, 42, 52];
const steel = [232, 238, 250], wood = [150, 104, 62], woodD = [104, 68, 38];
const fire = [255, 120, 40], fireY = [255, 220, 90];
// label, warna tier, jumlah panah, sebar (rad), api?
const STEPS = [
  ["LV1 PEMBUKA 1P", [140, 230, 255], 1, 0, 0],
  ["LV1 BALIK CEPAT", [255, 190, 120], 1, 0, 0],
  ["LV1 PENUTUP +1", [255, 235, 220], 1, 0, 0],
  ["LV5 KEMBAR 2P", [115, 242, 140], 2, 0.10, 0],
  ["LV10 SEGITIGA 3P", [220, 245, 120], 3, 0.16, 0],
  ["LV15 HUJAN TEMBUS", [90, 230, 210], 3, 0.13, 0],
  ["LV20 BINTANG +2", [191, 166, 255], 1, 0, 0],
  ["LV25 GELOMBANG 4P", [89, 191, 255], 4, 0.20, 0],
  ["LV30 MAHKOTA 5P", [255, 180, 70], 5, 0.24, 0],
  ["API 6DTK 2X BURN", fire, 1, 0, 1],
  ["RAGE JEDA 0.6", [255, 90, 60], 3, 0.12, 1],
];
function backdrop(b) {
  P.sky(b, { y0: 0, y1: 82, cols: [...night].reverse() });
  b.rect(0, 82, W, H, ground[1]); b.rect(0, 82, W, 85, ground[3]);
  for (let x = 0; x < W; x += 4) b.rect(x, 80, x + 2, 82, ground[2]);
  for (let x = 3; x < W; x += 9)
    b.rect(x, 88 + (x % 3) * 4, x + 4, 90 + (x % 3) * 4, ground[2]);
}
function hero(b, cx, feet, rage) {
  const hx = cx + 3;
  b.poly([[cx - 13, feet], [cx + 3, feet], [hx + 5, feet - 24],
          [hx - 7, feet - 24]], giD);
  b.poly([[cx + 2, feet], [cx + 16, feet], [hx + 7, feet - 24],
          [hx - 1, feet - 24]], gi);
  b.rect(hx - 8, feet - 42, hx + 8, feet - 22, gi);
  b.rect(hx - 8, feet - 42, hx - 3, feet - 22, giD);
  b.rect(hx + 6, feet - 42, hx + 8, feet - 22,
         P.mix(gi, [255, 255, 255], 0.35));
  b.rect(hx - 8, feet - 27, hx + 8, feet - 23, red);
  b.blob(hx, feet - 50, 8, skin);
  b.rect(hx - 8, feet - 58, hx + 8, feet - 52, ink);
  b.rect(hx - 8, feet - 54, hx + 8, feet - 51, red);
  b.rect(hx - 15, feet - 54, hx - 8, feet - 51, red);
  b.rect(hx + 3, feet - 49, hx + 5, feet - 47,
         rage ? [255, 70, 40] : ink);
  return [hx + 14, feet - 36]; // tangan busur
}
function arrow(b, x, y, ang, len, col, flame) {
  const dx = Math.cos(ang), dy = Math.sin(ang);
  for (let i = 0; i <= 12; i++) { // jejak tier
    const f = i / 12;
    b.blob(x + dx * len * f, y + dy * len * f,
           1.2 + f * 2.2, P.mix(col, night[0], 0.45 * (1 - f)));
  }
  b.line(x, y, x + dx * len, y + dy * len, wood);
  b.line(x - dy, y + dx, x + dx * len - dy, y + dy * len + dx,
         P.mix(wood, [255, 255, 255], 0.3));
  const tx = x + dx * len, ty = y + dy * len;
  b.poly([[tx, ty - 3], [tx, ty + 3], [tx + dx * 10, ty + dy * 10]], steel);
  b.poly([[x, y], [x - dx * 7 - dy * 4, y - dy * 7 + dx * 4],
          [x - dx * 4, y - dy * 4]], red);
  b.poly([[x, y], [x - dx * 7 + dy * 4, y - dy * 7 - dx * 4],
          [x - dx * 4, y - dy * 4]], red);
  if (flame) for (let i = 0; i < 9; i++) { // lidah api di poros
    const f = i / 9;
    b.blob(x + dx * len * f, y + dy * len * f - 3 - (i % 3) * 2,
           3.4 - f * 1.6, i % 2 ? fire : fireY);
  }
}
function panel(label, col, n, spread, flame) {
  const b = new P.Buf(W, H);
  backdrop(b);
  const rage = label.startsWith("RAGE");
  const [hx, hy] = hero(b, 34, 96, rage);
  // busur melentur + tali ditarik
  let prev = null, top = null, bot = null;
  for (let i = 0; i <= 12; i++) {
    const a = -1.15 + i * (2.3 / 12);
    const pt = [hx + Math.cos(a) * 7 - Math.abs(Math.sin(a)) * 4,
                hy + Math.sin(a) * 26];
    if (i === 0) bot = pt;
    if (i === 12) top = pt;
    if (prev) {
      b.line(prev[0], prev[1] + 1, pt[0], pt[1] + 1, woodD);
      b.line(prev[0], prev[1], pt[0], pt[1], wood);
      b.line(prev[0], prev[1] - 1, pt[0], pt[1] - 1,
             P.mix(wood, [255, 255, 255], 0.35));
    }
    prev = pt;
  }
  b.line(top[0], top[1], hx - 13, hy, [240, 240, 240]);
  b.line(bot[0], bot[1], hx - 13, hy, [240, 240, 240]);
  b.rect(hx + 3, hy - 5, hx + 8, hy + 5, red); // grip
  for (let i = 0; i < n; i++) {
    const off = n === 1 ? 0 : (i / (n - 1) - 0.5) * 2 * spread;
    arrow(b, hx - 10, hy, off - 0.03, 74 - Math.abs(off) * 40,
          flame ? fire : col, flame);
  }
  if (flame) { // target terbakar: slime + api
    b.blob(128, 84, 11, [110, 220, 90]);
    b.blob(124, 80, 2, ink); b.blob(132, 80, 2, ink);
    for (let i = 0; i < 7; i++)
      b.blob(120 + i * 3, 72 - (i % 3) * 5, 3.6, i % 2 ? fire : fireY);
  }
  return { buf: b, label };
}
const items = STEPS.map(s => panel(...s));
P.save(P.sheet(items, { cols: 3, scale: 2 }), __dirname + "/panah.png");
console.log("panah.png", items.length, "panel");
