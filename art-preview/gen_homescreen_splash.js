// Preview homescreen mengikuti splash (Codixel pixel.js):
// frame final splash | homescreen (scene sama + menu) |
// homescreen + strip crash. Satu scene, komposisi identik.
const P = require(process.env.HOME + "/workspace/custom-skills/codixel/core/pixel.js");
const W = 320, H = 180;
const navy = [10, 16, 46], gold = [232, 181, 76];
const cream = [255, 243, 214], white = [255, 255, 255];
const un = a => a.map(c => P.unpack(c));
const sky = un(P.hueRamp(5, { hue: 222, sat: 0.62, light: [0.30, 0.72] }));
const mtn = un(P.hueRamp(4, { hue: 228, sat: 0.42, light: [0.24, 0.55] }));
const grass = un(P.hueRamp(4, { hue: 112, sat: 0.55, light: [0.22, 0.52] }));
const sea = un(P.hueRamp(4, { hue: 198, sat: 0.66, light: [0.24, 0.58] }));
const rng = P.rng(20261213);
const stars = Array.from({ length: 90 }, () => [rng() * W, rng() * 110, rng()]);

// Scene final splash persis (t=2,6): langit fajar, bintang sisa,
// matahari kanan, gunung salju, desa, laut busa, logo, hero,
// Ponggo. Homescreen memakai scene ini apa adanya.
function scene(t) {
  const b = new P.Buf(W, H);
  for (let y = 0; y < H; y++) {
    const f = y / H;
    b.rect(0, y, W, y + 1, sky[Math.min(4, (f * 5) | 0)]);
  }
  for (const [x, y, r] of stars) if (r > 0.9)
    b.rect(x | 0, y | 0, (x | 0) + 2, (y | 0) + 1, cream);
  b.blob(284, 62, 13, [255, 217, 130]);
  b.blob(284, 62, 9, [255, 232, 160]);
  for (const [cx, hgt, ci] of [[52, 52, 1], [160, 64, 0], [272, 46, 2]]) {
    const base = 146, top = base - hgt;
    b.poly([[cx - hgt * 1.25, base], [cx + hgt * 1.25, base], [cx, top]], mtn[ci]);
    b.poly([[cx - 13, top + hgt * 0.30], [cx + 13, top + hgt * 0.30], [cx, top]], white);
  }
  b.rect(0, 146, W, H, sea[1]);
  for (let x = -16; x < W; x += 16) {
    const fx = x + ((t * 14) % 16);
    b.rect(fx, 152, fx + 7, 154, sea[3]);
  }
  b.rect(0, 138, W, 148, grass[1]); b.rect(0, 138, W, 141, grass[3]);
  for (const [hx, roof] of [[34, [176, 62, 48]], [262, [44, 122, 96]]]) {
    b.rect(hx, 110, hx + 34, 140, [244, 228, 196]);
    b.poly([[hx - 4, 110], [hx + 38, 110], [hx + 17, 94]], roof);
    b.rect(hx + 13, 124, hx + 21, 140, [96, 58, 36]);
    b.rect(hx + 4, 116, hx + 10, 124, [255, 214, 110]);
  }
  const word = "MUSE N ONE", lw = 21, x0 = 160 - word.length * lw / 2;
  for (let i = 0; i < word.length; i++) {
    if (word[i] === " ") continue;
    P.text(b, x0 + i * lw + 2, 38, word[i], [18, 28, 84], 3);
    P.text(b, x0 + i * lw, 36, word[i], i % 2 ? cream : white, 3);
  }
  b.rect(68, 64, 252, 67, gold);
  const sub = "GRINDING MONSTER PIXEL";
  P.text(b, 160 - sub.length * 3.5, 74, sub, [255, 235, 160], 1);
  for (const [hx, col] of [[138, [52, 92, 190]], [172, [196, 52, 62]]]) {
    b.rect(hx - 3, 110, hx + 15, 140, col);
    b.rect(hx - 6, 114, hx - 3, 132, col);
    b.rect(hx + 15, 114, hx + 18, 132, col);
    b.rect(hx + 2, 101, hx + 10, 110, [244, 198, 160]);
    b.rect(hx + 1, 98, hx + 11, 102, [30, 26, 40]);
  }
  b.blob(30, 30, 13, [26, 20, 44]);
  for (let i = 0; i < 5; i++)
    b.rect(24 + i * 3, 38 + Math.sin(t * 6 + i) * 2, 26 + i * 3, 52, [150, 44, 52]);
  b.rect(25, 28, 28, 31, [255, 176, 64]);
  b.rect(33, 28, 36, 31, [255, 176, 64]);
  return b;
}

function btn(b, x, y, w, h, label, primary) {
  b.rect(x + 1, y + 2, x + w + 1, y + h + 2, [5, 8, 26]);
  b.rect(x, y, x + w, y + h, primary ? [36, 117, 66] : [18, 33, 107]);
  b.rect(x, y, x + w, y + 3, primary ? [71, 173, 97] : [41, 71, 158]);
  b.rect(x, y, x + w, y + 1, [255, 235, 140]);
  b.rect(x, y + h - 1, x + w, y + h, [255, 235, 140]);
  b.rect(x, y, x + 1, y + h, [255, 235, 140]);
  b.rect(x + w - 1, y, x + w, y + h, [255, 235, 140]);
  P.text(b, x + w / 2 - label.length * 3.5, y + h / 2 - 4, label, white, 1);
}

// Homescreen: scene sama, panel menu translusen di bawah logo,
// catatan save di dalam panel, badge versi kanan bawah.
function homescreen(t, crash) {
  const b = scene(t);
  const px = 40, py = 83, pw = 240, ph = 74; // skala game s=0,375: pw=min(640s,w-32s)
  const panel = [10, 18, 66];
  for (let y = py; y < py + ph; y++)
    for (let x = px; x < px + pw; x++) {
      const c = b.get(x, y);
      if (c) b.pset(x, y, P.mix(P.unpack(c), panel, 0.58));
    }
  b.rect(px, py, px + pw, py + 1, white);
  b.rect(px, py + ph - 1, px + pw, py + ph, white);
  b.rect(px, py, px + 1, py + ph, white);
  b.rect(px + pw - 1, py, px + pw, py + ph, white);
  btn(b, px + 6, py + 5, 21, 20, "-", false);
  btn(b, px + pw - 27, py + 5, 21, 20, "+", false);
  btn(b, px + pw * 0.62, py + 5, 56, 20, "ACAK", false);
  P.text(b, px + 48, py + 9, "SEED 20261213", [255, 245, 191], 1);
  P.text(b, px + 44, py + 19, "KETUK KEYPAD", [209, 230, 255], 1);
  btn(b, px + 6, py + 31, 113, 22, "LANJUT", true);
  btn(b, px + 121, py + 31, 113, 22, "MULAI BARU", false);
  P.text(b, px + 52, py + 60, "SAVE LV8 SEED 20261213", [255, 245, 191], 1);
  b.rect(W - 42, H - 15, W - 8, H - 4, panel);
  P.text(b, W - 38, H - 12, "V0.5.0", [209, 230, 255], 1);
  if (crash) {
    b.rect(0, H - 20, W, H, [115, 13, 13]);
    P.text(b, 6, H - 17, "CRASH TERAKHIR - KETUK UNTUK HAPUS", white, 1);
    P.text(b, 6, H - 9, "PANICKED AT SRC/MAIN.RS", [255, 230, 230], 1);
  }
  return b;
}

const splash = scene(2.6);
P.text(splash, 118, 166, "KETUK LEWATI", cream, 1);
const sheet = P.sheet([
  { buf: splash, label: "SPLASH FINAL 2.6S" },
  { buf: homescreen(2.6, false), label: "HOMESCREEN" },
  { buf: homescreen(3.4, true), label: "HOMESCREEN + CRASH" },
], { cols: 3, scale: 2 });
P.save(sheet, __dirname + "/homescreen-splash.png");
console.log("homescreen-splash.png", sheet.w, sheet.h);
