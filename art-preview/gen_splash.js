// Preview splash Muse N One (Codixel pixel.js): 6 frame sheet.
// Satu gaya dengan game: band datar hue-shift, outline selektif,
// dither hanya strip pertemuan, cluster pixel bersih.
const P = require(process.env.HOME + "/workspace/custom-skills/codixel/core/pixel.js");
const W = 320, H = 180;
const navy = [10, 16, 46], navy2 = [16, 28, 74], gold = [232, 181, 76];
const cream = [255, 243, 214], white = [255, 255, 255];
const un=a=>a.map(c=>P.unpack(c));
const sky = un(P.hueRamp(5, { hue: 222, sat: 0.62, light: [0.30, 0.72] }));
const mtn = un(P.hueRamp(4, { hue: 228, sat: 0.42, light: [0.24, 0.55] }));
const grass = un(P.hueRamp(4, { hue: 112, sat: 0.55, light: [0.22, 0.52] }));
const sea = un(P.hueRamp(4, { hue: 198, sat: 0.66, light: [0.24, 0.58] }));
const rng = P.rng(20261213);
const stars = Array.from({ length: 90 }, () => [rng() * W, rng() * 110, rng()]);
function ease(x) { x = Math.max(0, Math.min(1, x)); return 1 - Math.pow(1 - x, 3); }
function frame(t) {
  const b = new P.Buf(W, H);
  const dawn = ease((t - 0.35) / 0.9);           // fajar naik
  for (let y = 0; y < H; y++) {
    const f = y / H;
    const dark = P.mix(navy, navy2, f);
    const lit = sky[Math.min(4, (f * 5) | 0)];
    const c = P.mix(dark, lit, dawn);
    b.rect(0, y, W, y + 1, c);
  }
  // bintang pixel memudar saat fajar
  for (const [x, y, r] of stars) if (r > dawn * 0.9)
    b.rect(x | 0, y | 0, (x | 0) + (r > 0.85 ? 2 : 1), (y | 0) + 1, cream);
  // matahari terbit kanan
  const sunY = 124 - dawn * 62;
  b.blob(284, sunY, 13, [255, 217, 130]);
  b.blob(284, sunY, 9, [255, 232, 160]);
  // gunung berlapis + salju
  const rise = ease((t - 0.3) / 0.8);
  for (const [cx, hgt, ci] of [[52, 52, 1], [160, 64, 0], [272, 46, 2]]) {
    const base = 146, top = base - hgt * rise;
    b.poly([[cx - hgt * 1.25, base], [cx + hgt * 1.25, base], [cx, top]], mtn[ci]);
    b.poly([[cx - 13, top + hgt * 0.30], [cx + 13, top + hgt * 0.30], [cx, top]], white);
  }
  // laut bawah + busa, tanah desa
  b.rect(0, 146, W, H, sea[1]);
  for (let x = 0; x < W; x += 16) b.rect(x + ((t * 14) % 16), 152, x + ((t * 14) % 16) + 7, 154, sea[3]);
  b.rect(0, 138, W, 148, grass[1]); b.rect(0, 138, W, 141, grass[3]);
  // rumah desa muncul bertahap
  const hv = ease((t - 0.55) / 0.6);
  for (const [hx, roof] of [[34, [176, 62, 48]], [262, [44, 122, 96]]]) {
    const hh = 30 * hv; if (hh < 3) continue;
    b.rect(hx, 140 - hh, hx + 34, 140, [244, 228, 196]);
    b.poly([[hx - 4, 140 - hh], [hx + 38, 140 - hh], [hx + 17, 140 - hh - 16]], roof);
    b.rect(hx + 13, 140 - hh * 0.55, hx + 21, 140, [96, 58, 36]);
    b.rect(hx + 4, 140 - hh * 0.8, hx + 10, 140 - hh * 0.55, [255, 214, 110]);
  }
  // partikel pixel berkumpul ke tengah (0-0.9 dtk)
  const conv = ease(t / 0.9);
  for (let i = 0; i < 70; i++) {
    const a = i * 2.39996, r0 = 30 + (i * 37) % 130;
    const sx = 160 + Math.cos(a) * r0 * 1.7, sy = 74 + Math.sin(a) * r0 * 0.62;
    const tx = 160 + Math.cos(a) * 26, ty = 66 + Math.sin(a) * 10;
    const x = sx + (tx - sx) * conv, y = sy + (ty - sy) * conv;
    if (t < 1.15) b.rect(x | 0, y | 0, (x | 0) + 2, (y | 0) + 2,
      i % 3 ? gold : cream);
  }
  // tebasan samurai diagonal (0.9-1.25)
  if (t > 0.9 && t < 1.35) {
    const p = (t - 0.9) / 0.45, x0 = 60 + p * 200;
    for (let i = 0; i < 46; i++)
      b.rect(x0 - i * 1.6, 34 + i * 1.15, x0 - i * 1.6 + 3, 36 + i * 1.15,
        i < 8 ? white : gold);
  }
  // logo per huruf pop (1.05-1.85)
  const word = "MUSE N ONE";
  const lw = 21, x0 = 160 - word.length * lw / 2;
  for (let i = 0; i < word.length; i++) {
    const p = ease((t - 1.05 - i * 0.055) / 0.28);
    if (p <= 0 || word[i] === " ") continue;
    const drop = (1 - p) * -16;
    P.text(b, x0 + i * lw + 2, 36 + drop + 2, word[i], [18, 28, 84], 3);
    P.text(b, x0 + i * lw, 36 + drop, word[i], i % 2 ? cream : white, 3);
  }
  const bar = ease((t - 1.55) / 0.4);
  if (bar > 0) b.rect(160 - 92 * bar, 64, 160 + 92 * bar, 67, gold);
  if (t > 1.75) { // subjudul + hero pop sederhana
    const sub = "GRINDING MONSTER PIXEL";
    P.text(b, 160 - sub.length * 3.5, 74, sub, [255, 235, 160], 1);
    for (const [hx, col] of [[138, [52, 92, 190]], [172, [196, 52, 62]]]) {
      const pop = ease((t - 1.8) / 0.3), hh = 30 * pop;
      b.rect(hx - 3, 140 - hh, hx + 15, 140, col); b.rect(hx - 6, 140 - hh + 4, hx - 3, 140 - 8, col); b.rect(hx + 15, 140 - hh + 4, hx + 18, 140 - 8, col);
      b.rect(hx + 2, 140 - hh - 9 * pop, hx + 10, 140 - hh, [244, 198, 160]);
      b.rect(hx + 1, 140 - hh - 12 * pop, hx + 11, 140 - hh - 8 * pop, [30, 26, 40]);
    }
  }
  // siluet Ponggo tease pojok kiri atas (2.0+)
  if (t > 2.0) {
    const a = Math.min(1, (t - 2.0) / 0.4);
    b.blob(30, 30, 13, P.mix(sky[2], [26, 20, 44], a));
    for (let i = 0; i < 5; i++)
      b.rect(24 + i * 3, 38 + Math.sin(t * 6 + i) * 2, 26 + i * 3, 52, [150, 44, 52]);
    b.rect(25, 28, 28, 31, [255, 176, 64]); b.rect(33, 28, 36, 31, [255, 176, 64]);
  }
  if (t > 1.9) P.text(b, 118, 166, "KETUK LEWATI", cream, 1);
  return b;
}
const times = [0.15, 0.7, 1.1, 1.5, 2.05, 2.55];
const sheet = P.sheet(times.map(t => ({ buf: frame(t), label: t.toFixed(2) + "s" })),
  { cols: 3, scale: 2 });
P.save(sheet, __dirname + "/splash.png");
console.log("splash.png", sheet.w, sheet.h);
