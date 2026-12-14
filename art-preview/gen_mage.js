// Preview mage Muse N One (Codixel pixel.js): 5 elemen orb
// (Api burn, Air slow+dorong, Petir rantai, Tanah root+stamina,
// Cahaya heal+bersih takut), skill AoE per elemen (Meteor cd10,
// Ombak cd9, Petir cd8, Gempa cd11, Nova cd12), combo Lv30
// Mahkota 5 orb, Heal 30% cd45 + ganti elemen cd10. Tanpa Rage.
// Bahasa sama game: tongkat orb warna elemen, bentuk orb beda
// per elemen, ramp hue-shift, band datar, dither strip tanah.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 150, H = 104;
const un = a => a.map(c => P.unpack(c));
const night = un(P.hueRamp(4, { hue: 232, sat: 0.42, light: [0.10, 0.30] }));
const ground = un(P.hueRamp(4, { hue: 125, sat: 0.45, light: [0.16, 0.40] }));
const ink = [18, 16, 30], skin = [250, 205, 160];
const gi = [42, 62, 140], giD = [28, 40, 96], red = [205, 42, 52];
const wood = [150, 104, 62], woodD = [104, 68, 38];
const gold = [240, 200, 90], white = [245, 248, 255];
// nama, warna elemen, label orb, label skill
const ELEM = [
  ["API", [255, 115, 46], "API BURN 3.2D", "METEOR CD10"],
  ["AIR", [77, 166, 255], "AIR KEC35% DORONG", "OMBAK CD9"],
  ["PETIR", [217, 230, 255], "PETIR RANTAI KEC55%", "PETIR CD8"],
  ["TANAH", [184, 133, 77], "TANAH ROOT KEC45%", "GEMPA CD11"],
  ["CAHAYA", [255, 224, 115], "CAHAYA HEAL+TAKUT", "NOVA CD12"],
];
function backdrop(b) {
  P.sky(b, { y0: 0, y1: 82, cols: [...night].reverse() });
  b.rect(0, 82, W, H, ground[1]); b.rect(0, 82, W, 85, ground[3]);
  for (let x = 0; x < W; x += 4) b.rect(x, 80, x + 2, 82, ground[2]);
  for (let x = 3; x < W; x += 9)
    b.rect(x, 88 + (x % 3) * 4, x + 4, 90 + (x % 3) * 4, ground[2]);
}
function hero(b, cx, feet, col) {
  const hx = cx + 3;
  b.poly([[cx - 13, feet], [cx + 3, feet], [hx + 5, feet - 24],
          [hx - 7, feet - 24]], giD);
  b.poly([[cx + 2, feet], [cx + 16, feet], [hx + 7, feet - 24],
          [hx - 1, feet - 24]], gi);
  b.rect(hx - 8, feet - 42, hx + 8, feet - 22, gi);
  b.rect(hx - 8, feet - 42, hx - 3, feet - 22, giD);
  b.rect(hx + 6, feet - 42, hx + 8, feet - 22,
         P.mix(gi, white, 0.35));
  b.rect(hx - 8, feet - 27, hx + 8, feet - 23, red);
  b.blob(hx, feet - 50, 8, skin);
  b.rect(hx - 8, feet - 58, hx + 8, feet - 52, ink);
  b.rect(hx - 8, feet - 54, hx + 8, feet - 51, red);
  b.rect(hx - 15, feet - 54, hx - 8, feet - 51, red);
  b.rect(hx + 3, feet - 49, hx + 5, feet - 47, ink);
  // tongkat miring + orb elemen di ujung + satelit orbit
  const tx = hx + 20, ty = feet - 58;
  b.line(hx + 10, feet - 12, tx, ty, woodD);
  b.line(hx + 11, feet - 12, tx + 1, ty, wood);
  orb(b, tx, ty - 5, 7, col, -1);
  for (let k = 0; k < 3; k++) {
    const a = k * 2.1 + 0.6;
    b.blob(tx + Math.cos(a) * 13, ty - 5 + Math.sin(a) * 7, 2.4, col);
  }
  // aura cincin kaki warna elemen
  for (let k = 0; k < 14; k++) {
    const a = k * Math.PI * 2 / 14;
    b.blob(cx + Math.cos(a) * 24, feet + 2 + Math.sin(a) * 4, 2, col);
  }
  return [tx, ty - 5];
}
// orb bentuk per elemen: 0 lidah, 1 cincin, 2 zigzag, 3 batu,
// 4 salib; -1 polos (ujung tongkat)
function orb(b, x, y, r, col, kind) {
  const dark = P.mix(col, ink, kind === 2 ? 0.15 : 0.45),
    lite = P.mix(col, white, 0.55);
  if (kind === 3) { // kubus batu rendah
    b.rect(x - r, y - r * 0.6, x + r, y + r * 0.8, dark);
    b.rect(x - r, y - r * 0.6, x + r * 0.3, y + r * 0.1, col);
    b.rect(x - r * 0.5, y - r, x + r * 0.5, y - r * 0.4, lite);
    return;
  }
  b.blob(x, y, r, dark);
  b.blob(x - r * 0.2, y - r * 0.2, r * 0.78, col);
  b.blob(x - r * 0.35, y - r * 0.4, r * 0.34, white);
  if (kind === 0) { // lidah api naik
    b.poly([[x - r * 0.5, y - r * 0.6], [x + r * 0.5, y - r * 0.6],
            [x, y - r * 2.1]], col);
    b.poly([[x - r * 0.25, y - r * 0.8], [x + r * 0.25, y - r * 0.8],
            [x, y - r * 1.6]], gold);
  } else if (kind === 1) { // cincin gelombang samping
    b.blob(x - r * 1.5, y, r * 0.42, col);
    b.blob(x + r * 1.5, y, r * 0.42, col);
    b.blob(x - r * 1.5, y - 2, r * 0.2, white);
    b.blob(x + r * 1.5, y - 2, r * 0.2, white);
  } else if (kind === 2) { // zigzag belakang
    let px = x - r, py = y;
    for (let k = 1; k <= 3; k++) {
      const nx = x - r - k * r * 0.8, ny = y + (k % 2 ? -r * 0.7 : r * 0.7);
      b.line(px, py, nx, ny, col); b.line(px, py - 1, nx, ny - 1, white);
      px = nx; py = ny;
    }
  } else if (kind === 4) { // salib emas
    b.rect(x - 1.5, y - r * 1.9, x + 1.5, y - r * 0.7, gold);
    b.rect(x - 1.5, y + r * 0.7, x + 1.5, y + r * 1.9, gold);
    b.rect(x - r * 1.9, y - 1.5, x - r * 0.7, y + 1.5, gold);
    b.rect(x + r * 0.7, y - 1.5, x + r * 1.9, y + 1.5, gold);
  }
}
function slime(b, x, y, col) {
  b.blob(x, y, 11, col);
  b.blob(x - 4, y - 4, 2, ink); b.blob(x + 4, y - 4, 2, ink);
  b.blob(x - 5, y - 7, 3, P.mix(col, white, 0.4));
}
function orbPanel(e, i) {
  const b = new P.Buf(W, H);
  backdrop(b);
  const [tx, ty] = hero(b, 32, 96, e[1]);
  // kipas 3 orb elemen ke slime (anti-shotgun: 1 kena/target)
  for (let k = -1; k <= 1; k++) {
    const ox = 92 + Math.abs(k) * 8, oy = 44 + k * 17;
    for (let t = 0; t <= 6; t++) {
      const f = t / 6;
      b.blob(tx + (ox - tx) * f, ty + (oy - ty) * f, 1.4 + f * 1.6,
             P.mix(e[1], night[0], 0.5 * (1 - f)));
    }
    orb(b, ox, oy, k === 0 ? 8 : 6.5, e[1], i);
  }
  slime(b, 130, 84, [110, 220, 90]);
  if (i === 0) for (let k = 0; k < 6; k++) // burn di slime
    b.blob(122 + k * 3, 72 - (k % 3) * 5, 3.4, k % 2 ? e[1] : gold);
  if (i === 3) for (let k = 0; k < 6; k++) { // akar root kaki
    const a = k * Math.PI / 3;
    b.blob(130 + Math.cos(a) * 13, 93 + Math.sin(a) * 3, 3, wood);
  }
  if (i === 2) { // rantai ke slime kedua
    slime(b, 112, 90, [90, 200, 160]);
    let px = 130, py = 76;
    for (let k = 1; k <= 3; k++) {
      const nx = 130 - k * 6, ny = 76 + (k % 2 ? -5 : 5);
      b.line(px, py, nx, ny, white); px = nx; py = ny;
    }
  }
  return { buf: b, label: e[2] };
}
function skillPanel(e, i) {
  const b = new P.Buf(W, H);
  backdrop(b);
  // Api/Petir menyambar klaster jauh; Air/Tanah/Cahaya
  // berpusat di hero persis game (hero di tengah panel)
  const targeted = i === 0 || i === 2;
  hero(b, targeted ? 32 : 75, 96, e[1]);
  const cx = targeted ? 108 : 75, cy = targeted ? 66 : 72, rr = 34;
  // lingkaran AoE = radius hitbox
  for (let k = 0; k < 28; k++) {
    const a = k * Math.PI * 2 / 28;
    b.blob(cx + Math.cos(a) * rr, cy + Math.sin(a) * rr * 0.55, 2.2, e[1]);
  }
  slime(b, cx - 12, cy + 8, [110, 220, 90]);
  slime(b, cx + 14, cy + 12, [90, 200, 160]);
  if (i === 0) { // meteor miring
    for (let k = 0; k < 8; k++) {
      const f = k / 8;
      b.blob(cx + 34 * (1 - f), cy - 52 * (1 - f), 3 + f * 4,
             k % 2 ? e[1] : gold);
    }
  } else if (i === 1) { // ombak cincin keluar
    for (let k = 0; k < 20; k++) {
      const a = k * Math.PI * 2 / 20;
      b.blob(cx + Math.cos(a) * rr * 0.6,
             cy + Math.sin(a) * rr * 0.33 - 6, 3, e[1]);
    }
  } else if (i === 2) { // baut petir
    let px = cx, py = cy - 56;
    for (let k = 1; k <= 6; k++) {
      const nx = cx + (k === 6 ? 0 : k % 2 ? 9 : -9);
      const ny = cy - 56 + k * 10;
      b.line(px, py, nx, ny, e[1]); b.line(px + 1, py, nx + 1, ny, white);
      px = nx; py = ny;
    }
  } else if (i === 3) { // batu gempa naik
    for (let k = 0; k < 10; k++) {
      const a = k * 2.4, r2 = rr * (0.3 + 0.07 * (k % 8));
      b.rect(cx + Math.cos(a) * r2 - 3, cy + Math.sin(a) * r2 * 0.5 - 14,
             cx + Math.cos(a) * r2 + 3, cy + Math.sin(a) * r2 * 0.5,
             k % 2 ? e[1] : wood);
    }
  } else { // nova salib + heal
    b.rect(cx - 2, cy - 34, cx + 2, cy + 22, gold);
    b.rect(cx - 30, cy - 8, cx + 30, cy - 4, gold);
    b.blob(cx, cy - 6, 7, white);
  }
  return { buf: b, label: e[3] };
}
function comboPanel() {
  const b = new P.Buf(W, H);
  backdrop(b);
  const [tx, ty] = hero(b, 30, 96, ELEM[2][1]);
  for (let k = -2; k <= 2; k++) { // Mahkota 5 orb tembus+burst
    // semua orb elemen aktif yang sama (Petir), bukan pelangi
    const ox = 96 + Math.abs(k) * 7, oy = 46 + k * 15;
    orb(b, ox, oy, k === 0 ? 8.5 : 6.5, ELEM[2][1], 2);
    for (let t = 0; t <= 5; t++) {
      const f = t / 5;
      b.blob(tx + (ox - tx) * f, ty + (oy - ty) * f, 1.3 + f,
             P.mix(ELEM[2][1], night[0], 0.55 * (1 - f)));
    }
  }
  slime(b, 134, 86, [110, 220, 90]);
  return { buf: b, label: "LV30 MAHKOTA 5 ORB" };
}
function healPanel() {
  const b = new P.Buf(W, H);
  backdrop(b);
  hero(b, 44, 96, ELEM[4][1]);
  // salib heal hijau + cincin
  const green = [90, 240, 130];
  b.rect(100, 26, 112, 62, green);
  b.rect(88, 38, 124, 50, green);
  b.rect(103, 29, 109, 59, white);
  b.rect(91, 41, 121, 47, white);
  for (let k = 0; k < 5; k++) // 5 titik ganti elemen
    b.blob(84 + k * 14, 80, 5, ELEM[k][1]);
  return { buf: b, label: "HEAL 30% CD45 ELEMEN CD10" };
}
const items = [
  ...ELEM.map((e, i) => orbPanel(e, i)),
  ...ELEM.map((e, i) => skillPanel(e, i)),
  comboPanel(), healPanel(),
];
P.save(P.sheet(items, { cols: 3, scale: 2 }), __dirname + "/mage.png");
console.log("mage.png", items.length, "panel");
