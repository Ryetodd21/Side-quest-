// Preview cuaca Muse N One (Codixel pixel.js): adegan tepi
// air yang sama dalam cerah / berawan / hujan / badai.
// Ramp hue-shift kelabu-biru untuk langit basah, band datar,
// dither hanya strip pertemuan. Menunjukkan: garis hujan
// miring ikut angin, cipratan tanah + riak air, tanah basah
// gelap, kanopi bergoyang (offset membesar per cuaca),
// perahu bob/miring badai, kilat petir + flash langit.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 320, H = 180;
const un = a => a.map(c => P.unpack(c));
const skyClear = P.hueRamp(5, { hue: 205, sat: 0.48, light: [0.50, 0.84] });
const skyCloud = P.hueRamp(5, { hue: 215, sat: 0.24, light: [0.42, 0.70] });
const skyRain  = P.hueRamp(5, { hue: 222, sat: 0.28, light: [0.32, 0.58] });
const skyStorm = P.hueRamp(5, { hue: 232, sat: 0.34, light: [0.22, 0.46] });
const grass = un(P.hueRamp(4, { hue: 112, sat: 0.55, light: [0.24, 0.52] }));
const leaf  = P.hueRamp(6, { hue: 118, sat: 0.58, light: [0.16, 0.58] });
const leafU = un(leaf);
const water = un(P.hueRamp(4, { hue: 200, sat: 0.55, light: [0.28, 0.58] }));
const cream = [255, 243, 214], gold = [255, 196, 84];
const rng = P.rng(20261214);
const drops = Array.from({ length: 260 }, () =>
  [rng() * (W + 60) - 30, rng() * H, rng()]);
const splashes = Array.from({ length: 70 }, () =>
  [rng() * W, 140 + rng() * 36, rng()]);

function scene(mode) { // 0 cerah 1 berawan 2 hujan 3 badai
  const b = new P.Buf(W, H);
  const sky = [skyClear, skyCloud, skyRain, skyStorm][mode];
  P.sky(b, { y0: 0, y1: 136, cols: [...sky].reverse() });
  if (mode === 0) { b.blob(278, 32, 14, [255, 232, 150]);
                    b.blob(278, 32, 10, [255, 244, 190]); }
  // awan: gumpal datar bawah, makin gelap+rendah per cuaca
  const cloudN = [2, 5, 7, 8][mode];
  const cloudC = [[250, 252, 255], [196, 205, 220],
                  [150, 162, 185], [104, 112, 140]][mode];
  const cloudD = P.mix(cloudC, [40, 46, 72], 0.35);
  for (let i = 0; i < cloudN; i++) {
    const cx = 26 + i * 42 + (i % 3) * 7, cy = 22 + (i % 2) * 13
      + mode * 4;
    b.blob(cx, cy, 17, cloudC); b.blob(cx + 15, cy + 3, 13, cloudC);
    b.blob(cx - 15, cy + 4, 12, cloudC);
    b.rect(cx - 24, cy + 6, cx + 26, cy + 11, cloudD); // alas datar
  }
  if (mode === 3) { // flash petir: langit terang sesaat + bolt
    b.rect(210, 0, W, 64, P.mix(P.unpack(sky[2]),
      [235, 240, 255], 0.5));
    const bolt = [[258, 30], [244, 66], [256, 66], [238, 108],
                  [252, 72], [242, 72]];
    b.poly(bolt, [255, 246, 190]);
    b.poly(bolt.map(([x, y]) => [x + 3, y]), [255, 214, 110]);
  }
  // tanah + air di kanan; basah = gelap kebiruan
  const wet = [0, 0.12, 0.45, 0.65][mode];
  const gnd = grass.map(c => P.mix(c, [38, 52, 58], wet));
  b.rect(0, 136, W, H, gnd[1]); b.rect(0, 136, W, 140, gnd[3]);
  for (let x = 0; x < W; x += 4) if ((x / 4) % 2)
    b.rect(x, 140, x + 2, 142, gnd[2]);
  const wat = water.map(c => P.mix(c, [30, 44, 66], wet * 0.8));
  b.rect(196, 146, W, H, wat[1]); b.rect(196, 146, W, 150, wat[3]);
  // riak cincin air + cipratan tanah saat hujan/badai
  if (mode >= 2) for (const [x, y, r] of splashes) {
    const inWater = x > 198 && y > 148;
    const rr = 1.5 + r * (inWater ? 3.5 : 2);
    const c = inWater ? [150, 190, 225] : [140, 165, 150];
    b.rect(x - rr, y, x + rr, y + 1, c);
    b.rect(x - rr, y - 1, x - rr + 1, y + 2, c);
    b.rect(x + rr - 1, y - 1, x + rr, y + 2, c);
  }
  // rumah kecil kiri (berteduh di dalam saat hujan)
  const wall = P.mix([244, 228, 196], [120, 128, 150], wet * 0.7);
  b.rect(18, 104, 78, 140, wall);
  b.poly([[12, 104], [84, 104], [48, 78]],
         P.mix([176, 62, 48], [70, 60, 80], wet * 0.6));
  b.rect(42, 120, 54, 140, [96, 58, 36]);
  b.rect(24, 112, 34, 124, mode >= 2 ? gold : [120, 170, 210]);
  b.rect(62, 112, 72, 124, mode >= 2 ? gold : [120, 170, 210]);
  // pohon: kanopi bergeser ikut angin cuaca (sway preview)
  const sway = [1, 3, 7, 13][mode];
  P.branchTree(b, { x: 128, base: 142, trunk: 34, width: 5,
    depth: 4, spread: 0.6, up: 0.2, clumpR: [10, 16], cols: leaf,
    bark: P.hueRamp(4, { hue: 28, sat: 0.5, light: [0.14, 0.42] }),
    seed: 7, lean: sway / 90 });
  P.branchTree(b, { x: 172, base: 144, trunk: 26, width: 4,
    depth: 4, spread: 0.55, up: 0.25, clumpR: [8, 13], cols: leaf,
    bark: P.hueRamp(4, { hue: 28, sat: 0.5, light: [0.14, 0.42] }),
    seed: 19, lean: sway / 90 });
  // daun beterbangan saat badai
  if (mode === 3) for (let i = 0; i < 16; i++) {
    const x = 120 + rng() * 110, y = 84 + rng() * 48;
    b.rect(x, y, x + 3, y + 2, leafU[4]);
  }
  // perahu cadik di air: bob + miring membesar saat badai
  const bob = [0, 1, 3, 6][mode], tilt = [0, 1, 2, 5][mode];
  const bx = 248, by = 156 + bob;
  b.poly([[bx - 34, by], [bx + 38, by - tilt], [bx + 26, by + 9],
          [bx - 24, by + 10]], [28, 128, 132]);
  b.rect(bx - 34, by - 3, bx + 38, by - tilt, cream);
  b.rect(bx - 2, by - 34, bx + 1, by, [96, 64, 40]); // tiang
  b.poly([[bx + 2, by - 33], [bx + 2, by - 4], [bx + 27, by - 6 - tilt]],
         cream); // layar lateen
  b.rect(bx - 30, by + 13, bx + 30, by + 15, [196, 168, 110]); // cadik
  if (mode === 3) for (let i = 0; i < 7; i++) { // ombak pecah
    const x = 202 + i * 17, y = 150 + (i % 3) * 9;
    b.rect(x, y, x + 11, y + 2, [225, 240, 250]);
  }
  // garis hujan miring: slant + jumlah naik per cuaca
  if (mode >= 2) {
    const slant = mode === 3 ? 9 : 4, len = mode === 3 ? 15 : 11;
    const n = mode === 3 ? 260 : 150;
    const c = mode === 3 ? [205, 222, 245] : [180, 202, 232];
    for (let i = 0; i < n; i++) {
      const [x, y] = drops[i];
      b.line(x, y, x + slant, y + len, c);
    }
  }
  return b;
}
const labels = ["CERAH", "BERAWAN", "HUJAN", "BADAI"];
P.save(P.sheet(labels.map((label, i) =>
  ({ buf: scene(i), label })), { cols: 2, scale: 2 }),
  __dirname + "/cuaca.png");
console.log("cuaca.png ditulis");
