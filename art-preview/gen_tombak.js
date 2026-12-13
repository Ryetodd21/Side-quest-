// Preview tombak Muse N One (Codixel pixel.js): 9 langkah
// combo tusuk (basis Lv1 + unlock tiap 5 level) + skill
// Terjang (dash berdamage) + Rage. Satu bahasa dengan render
// game: garis tusuk tebal warna tier + inti putih, bentuk khas
// per langkah (silang X, putaran, jatuhan, arus rendah, naga),
// aura api Rage. Ramp hue-shift, band datar, dither hanya di
// strip pertemuan langit/tanah.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 150, H = 104;
const un = a => a.map(c => P.unpack(c));
const night = un(P.hueRamp(4, { hue: 232, sat: 0.42, light: [0.10, 0.30] }));
const ground = un(P.hueRamp(4, { hue: 125, sat: 0.45, light: [0.16, 0.40] }));
const ink = [18, 16, 30], skin = [250, 205, 160];
const gi = [42, 62, 140], giD = [28, 40, 96], red = [205, 42, 52];
const steel = [232, 238, 250], gold = [232, 182, 76];
const wood = [150, 104, 62], woodD = [104, 68, 38];
// label, warna tier, bentuk, sudut tusuk (rad, + = turun)
const STEPS = [
  ["LV1 PEMBUKA 3DMG", [140, 230, 255], 0, 0.0],
  ["LV1 BALIK 3DMG", [255, 190, 120], 1, -0.34],
  ["LV1 PENUTUP 4DMG", [255, 235, 220], 2, 0.10],
  ["LV5 ANGIN 4DMG", [115, 242, 140], 3, -0.08],
  ["LV10 BAMBU 4DMG", [220, 245, 120], 4, 0.0],
  ["LV15 LONTAR 5DMG", [90, 230, 210], 5, 0.0],
  ["LV20 LANGIT 5DMG", [191, 166, 255], 6, 0.42],
  ["LV25 ARUS 5DMG", [89, 191, 255], 7, 0.30],
  ["LV30 NAGA 6DMG", [255, 150, 70], 8, -0.05],
];
function backdrop(b) {
  P.sky(b, { y0: 0, y1: 82, cols: [...night].reverse() });
  b.rect(0, 82, W, H, ground[1]); b.rect(0, 82, W, 85, ground[3]);
  // dither hanya strip pertemuan langit/tanah
  for (let x = 0; x < W; x += 4) b.rect(x, 80, x + 2, 82, ground[2]);
  for (let x = 3; x < W; x += 9)
    b.rect(x, 88 + (x % 3) * 4, x + 4, 90 + (x % 3) * 4, ground[2]);
}
function hero(b, cx, feet, lean, rage) {
  // samurai cluster sama dengan preview pedang: hakama, gi,
  // kepala + hachimaki; lean = condong badan ke depan
  const hx = cx + lean;
  b.poly([[cx - 13, feet], [cx + 3, feet], [hx + 5, feet - 24],
          [hx - 7, feet - 24]], giD); // kaki belakang
  b.poly([[cx + 2, feet], [cx + 16, feet], [hx + 7, feet - 24],
          [hx - 1, feet - 24]], gi); // kaki depan
  b.rect(hx - 8, feet - 42, hx + 8, feet - 22, gi);
  b.rect(hx - 8, feet - 42, hx - 3, feet - 22, giD);
  b.rect(hx + 6, feet - 42, hx + 8, feet - 22,
         P.mix(gi, [255, 255, 255], 0.35)); // rim light sisi depan
  b.rect(hx - 8, feet - 27, hx + 8, feet - 23, red); // obi
  b.blob(hx, feet - 50, 8, skin);
  b.rect(hx - 8, feet - 58, hx + 8, feet - 52, ink); // rambut
  b.rect(hx - 8, feet - 54, hx + 8, feet - 51, red); // hachimaki
  b.rect(hx - 15, feet - 54, hx - 8, feet - 51, red); // ekor ikat
  b.rect(hx + 3, feet - 49, hx + 5, feet - 47,
         rage ? [255, 70, 40] : ink); // mata (merah saat Rage)
  return [hx + 10, feet - 34]; // titik tangan depan
}
function spear(b, hx, hy, ang, len, col, thick) {
  // poros kayu + mata daun baja + rumbai merah + garis tier
  const dx = Math.cos(ang), dy = Math.sin(ang);
  const bx = hx - dx * 30, by = hy - dy * 30;
  const tx = hx + dx * len, ty = hy + dy * len;
  for (let i = 0; i <= 16; i++) { // jejak tier di belakang mata
    const f = i / 16;
    b.blob(bx + (tx - bx) * f, by + (ty - by) * f - 3,
           thick * (0.4 + f * 0.8),
           P.mix(col, night[0], 0.35 * (1 - f)));
  }
  // poros tebal 3 garis: bayangan bawah, kayu, rim atas
  b.line(bx + dy * 2, by - dx * 2, tx + dy * 2, ty - dx * 2, woodD);
  b.line(bx, by, tx, ty, wood);
  b.line(bx - dy * 2, by + dx * 2, tx - dy * 2, ty + dx * 2,
         P.mix(wood, [255, 255, 255], 0.35));
  for (let i = 0; i <= 6; i++) { // mata daun meruncing + inti putih
    const f = i / 6;
    b.blob(tx + dx * 16 * f, ty + dy * 16 * f, 5.0 - f * 3.6, steel);
    b.blob(tx + dx * 14 * f, ty + dy * 14 * f - 2, 1.6,
           [255, 255, 255]);
  }
  b.blob(tx - dx * 4, ty - dy * 4, 3.4, gold); // cincin emas
  for (let k = -1; k <= 1; k++) // rumbai merah pangkal mata
    b.line(tx - dx * 5, ty - dy * 5,
           tx - dx * 16 - dy * 5 * k, ty - dy * 16 + dx * 5 * k + 7,
           red);
  b.blob(hx, hy, 3.6, skin); // tangan menggenggam
  return [tx + dx * 16, ty + dy * 16];
}
function thrustLine(b, x0, y0, x1, y1, col, thick) {
  for (let i = 0; i <= 24; i++) {
    const f = i / 24;
    b.blob(x0 + (x1 - x0) * f, y0 + (y1 - y0) * f,
           thick * (0.45 + f * 0.75),
           P.mix(col, [255, 255, 255], f * 0.4));
  }
  for (let i = 14; i <= 24; i++) { // inti putih ujung tusuk
    const f = i / 24;
    b.blob(x0 + (x1 - x0) * f, y0 + (y1 - y0) * f,
           thick * 0.42, [255, 255, 255]);
  }
}
function panel(step) {
  const [label, col, shape, ang] = STEPS[step];
  const b = new P.Buf(W, H);
  backdrop(b);
  const cx = 44, feet = 92;
  const lean = shape === 2 || shape === 8 ? 7 : shape === 5 ? 0 : 4;
  // efek khas di belakang badan dulu
  if (shape === 5) { // Putaran Lontar: cincin penuh
    for (let i = 0; i <= 44; i++) {
      const a = i / 44 * Math.PI * 2;
      b.blob(cx + Math.cos(a) * 40, feet - 36 + Math.sin(a) * 30,
             3.6, P.mix(col, [255, 255, 255], (i % 11) / 22));
    }
  }
  if (shape === 7) { // Arus Danau: gelombang rendah tanah
    for (let i = 0; i <= 30; i++) {
      const x = 18 + i * 4;
      b.blob(x, feet - 4 - Math.sin(i / 30 * Math.PI) * 9, 3.4, col);
      b.blob(x, feet - 1 - Math.sin(i / 30 * Math.PI) * 5, 2.2,
             [255, 255, 255]);
    }
  }
  const [hx, hy] = hero(b, cx, feet, lean, false);
  const len = shape === 8 ? 54 : 52 + step * 2.4;
  if (shape === 1) // Tusuk Balik: ghost diagonal berlawanan
    thrustLine(b, hx - 6, hy + 22, hx + len, hy - 20,
               P.mix(col, night[0], 0.45), 3.0);
  if (shape === 3) // Angin Timur: dua garis angin sejajar
    for (const off of [-13, 13])
      thrustLine(b, hx - 16, hy + off, hx + len + 16, hy + off - 4,
                 P.mix(col, night[0], 0.25), 2.6);
  if (shape === 4) { // Silang Bambu: X dua garis tusuk
    thrustLine(b, hx - 4, hy - 24, hx + len + 8, hy + 20, col, 3.2);
    thrustLine(b, hx - 4, hy + 24, hx + len + 8, hy - 20,
               P.mix(col, [255, 255, 255], 0.3), 3.2);
  }
  const tipX = hx + Math.cos(ang) * (len + 16);
  const tipY = hy + Math.sin(ang) * (len + 16);
  thrustLine(b, hx + 8, hy + Math.sin(ang) * 8, tipX, tipY, col,
             shape === 2 || shape === 8 ? 3.4 : 2.5);
  const [tx, ty] = spear(b, hx, hy, ang, len, col, 2.6);
  if (shape === 2) // Penutup berat: tick kejut di ujung
    for (const a of [-0.9, -0.45, 0, 0.45, 0.9])
      b.line(tx, ty, tx + Math.cos(a) * 13, ty + Math.sin(a) * 13,
             gold);
  if (shape === 6) { // Jatuh Langit: balok vertikal di ujung
    for (let y = 6; y < feet - 4; y += 5)
      b.blob(tx, y, 3.8, P.mix(col, [255, 255, 255], y / 120));
    for (let i = 0; i <= 16; i++) {
      const a = i / 16 * Math.PI;
      b.blob(tx + Math.cos(a) * 20, feet - 2 - Math.sin(a) * 7,
             2.8, col);
    }
  }
  if (shape === 8) { // Naga Petir: kepala naga di ujung tusuk
    for (const off of [-11, 11])
      thrustLine(b, hx - 10, hy + off, tx - 6, ty + off * 0.4,
                 P.mix(col, red, 0.35), 2.8);
    b.blob(tx + 2, ty, 9.0, col);
    b.poly([[tx + 6, ty - 5], [tx + 20, ty + 1], [tx + 6, ty + 7]],
           P.mix(col, gold, 0.5)); // moncong meruncing
    b.rect(tx + 12, ty + 3, tx + 15, ty + 6, [255, 255, 255]); // taring
    b.line(tx, ty - 6, tx - 9, ty - 15, gold); // tanduk
    b.line(tx + 3, ty - 7, tx - 3, ty - 16, gold);
    b.rect(tx + 5, ty - 4, tx + 8, ty - 1, ink); // mata naga
    for (let k = 0; k < 4; k++) // surai api
      b.blob(tx - 4 - k * 6, ty - 8 - (k % 2) * 5, 3.6 - k * 0.5,
             k % 2 ? gold : red);
  }
  // partikel ujung tusuk
  const rng = P.rng(900 + step);
  for (let i = 0; i < 10; i++)
    b.rect(tx - rng() * 34, ty - 14 + rng() * 28, 3, 3,
           i % 3 ? col : gold);
  return { buf: b, label };
}
function skillPanel(kind) {
  const b = new P.Buf(W, H);
  backdrop(b);
  const feet = 92;
  if (kind === 0) { // Terjang: dash berdamage, ghost + kapsul
    const col = [120, 220, 255];
    for (let g = 2; g >= 1; g--) { // ghost tertinggal
      const gx = 30 + g * 16;
      b.rect(gx - 8, feet - 42, gx + 8, feet - 22,
             P.mix(gi, night[0], 0.35 + g * 0.2));
      b.blob(gx, feet - 50, 8, P.mix(gi, night[0], 0.25 + g * 0.2));
      b.rect(gx - 8, feet - 54, gx + 8, feet - 51,
             P.mix(red, night[0], 0.4 + g * 0.2));
    }
    thrustLine(b, 16, feet - 34, 128, feet - 34,
               P.mix(col, night[0], 0.3), 3.6); // kapsul jalur
    const [hx, hy] = hero(b, 62, feet, 9, false);
    thrustLine(b, hx + 8, hy, hx + 70, hy, col, 3.2);
    spear(b, hx, hy, 0, 54, col, 2.8);
    for (let i = 0; i < 4; i++) // garis kecepatan
      b.line(8, feet - 52 + i * 12, 34 - i * 4, feet - 52 + i * 12,
             [255, 255, 255]);
    return { buf: b, label: "TERJANG CD6 5DMG" };
  }
  // Rage: aura api merah-oranye, mata menyala, tombak terangkat
  const cx = 52;
  const flame = [[190, 40, 30], [235, 90, 35], [255, 165, 60],
                 [255, 225, 140]];
  const rng = P.rng(4242);
  for (let i = 0; i < 14; i++) { // lidah api: kolom meruncing
    const side = i % 2 ? 1 : -1;
    const x = cx + side * (22 + rng() * 13);
    const base = feet - 2 - rng() * 14, hgt = 30 + rng() * 34;
    for (let k = 0; k <= 8; k++) {
      const f = k / 8, sway = Math.sin(f * 5 + i) * 3 * f;
      b.blob(x + sway, base - hgt * f, 6.5 * (1 - f * 0.75),
             flame[k < 3 ? 0 : k < 6 ? 1 : 2]);
      if (k > 2) b.blob(x + sway, base - hgt * f,
                        3.2 * (1 - f * 0.7), flame[3]);
    }
  }
  for (let i = 0; i <= 30; i++) { // cincin tanah api
    const a = i / 30 * Math.PI * 2;
    b.blob(cx + Math.cos(a) * 36, feet - 2 + Math.sin(a) * 7,
           3.0, flame[i % 4]);
  }
  const [hx, hy] = hero(b, cx, feet, 3, true);
  spear(b, hx, hy - 6, -0.55, 50, flame[2], 3.8);
  // ikon api besar kanan
  const ix = 118, iy = 44;
  for (let k = 0; k <= 8; k++) {
    const f = k / 8;
    b.blob(ix + Math.sin(f * 4) * 3 * f, iy + 20 - 42 * f,
           12 * (1 - f * 0.78), flame[k < 3 ? 0 : k < 6 ? 1 : 2]);
    if (k > 2) b.blob(ix + Math.sin(f * 4) * 3 * f,
                      iy + 20 - 42 * f, 6 * (1 - f * 0.75), flame[3]);
  }
  return { buf: b, label: "RAGE 10DTK CD25" };
}
const items = STEPS.map((_, i) => panel(i));
items.push(skillPanel(0), skillPanel(1));
P.save(P.sheet(items, { cols: 3, scale: 2 }), __dirname + "/tombak.png");
console.log("tombak.png ditulis");
