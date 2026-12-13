// Preview malam Muse N One (Codixel pixel.js): desa yang sama
// siang / senja / malam gelap. Ramp hue-shift: bayangan malam
// biru-ungu sejuk, aksen cahaya hangat emas; band datar, dither
// hanya strip pertemuan langit/tanah, cluster pixel bersih.
const P = require(process.env.HOME + "/workspace/custom-skills/codixel/core/pixel.js");
const W = 320, H = 180;
const un = a => a.map(c => P.unpack(c));
const skyDay = un(P.hueRamp(5, { hue: 205, sat: 0.55, light: [0.42, 0.78] }));
const skyDusk = un(P.hueRamp(5, { hue: 24, sat: 0.72, light: [0.30, 0.66] }));
const skyNight = un(P.hueRamp(5, { hue: 238, sat: 0.62, light: [0.06, 0.26] }));
const grassDay = un(P.hueRamp(4, { hue: 112, sat: 0.55, light: [0.24, 0.52] }));
const grassNight = un(P.hueRamp(4, { hue: 232, sat: 0.45, light: [0.10, 0.28] }));
const cream = [255, 243, 214], gold = [255, 196, 84], warm = [255, 224, 150];
const rng = P.rng(20261213);
const stars = Array.from({ length: 130 }, () => [rng() * W, rng() * 96, rng()]);

function scene(mode) { // 0 siang, 1 senja, 2 malam
  const b = new P.Buf(W, H);
  const sky = [skyDay, skyDusk, skyNight][mode];
  for (let y = 0; y < 128; y++) b.rect(0, y, W, y + 1, sky[Math.min(4, (y / 128 * 5) | 0)]);
  if (mode === 2) { // bintang + bulan sabit pixel
    for (const [x, y, r] of stars) if (r > 0.25)
      b.rect(x | 0, y | 0, (x | 0) + (r > 0.88 ? 2 : 1), (y | 0) + 1, r > 0.7 ? cream : [170, 185, 230]);
    b.blob(272, 34, 15, [238, 240, 220]);
    b.blob(280, 29, 13, skyNight[1]);
    b.blob(266, 40, 3, [205, 210, 195]);
  }
  if (mode === 0) { b.blob(278, 34, 14, [255, 232, 150]); b.blob(278, 34, 10, [255, 244, 190]); }
  if (mode === 1) { b.blob(278, 112, 16, [255, 170, 90]); b.blob(278, 112, 11, [255, 205, 120]); }
  // gunung siluet: makin gelap ungu di malam
  const mtn = [[92, 116, 160], [110, 78, 110], [30, 34, 78]][mode];
  const snow = [[255, 255, 255], [255, 214, 180], [168, 182, 224]][mode];
  for (const [cx, hgt] of [[56, 62], [168, 76], [282, 54]]) {
    b.poly([[cx - hgt * 1.3, 140], [cx + hgt * 1.3, 140], [cx, 140 - hgt]], mtn);
    b.poly([[cx - 12, 140 - hgt * 0.72], [cx + 12, 140 - hgt * 0.72], [cx, 140 - hgt]], snow);
  }
  // tanah: band + strip dither pertemuan
  const gr = mode === 2 ? grassNight : grassDay;
  b.rect(0, 138, W, H, gr[1]); b.rect(0, 138, W, 142, gr[3]);
  for (let x = 0; x < W; x += 4) if ((x / 4) % 2) b.rect(x, 142, x + 2, 144, gr[2]);
  b.rect(0, 156, W, 164, mode === 2 ? [38, 36, 66] : [196, 168, 120]); // jalan
  // pool cahaya hangat di tanah (malam): elips berlapis alpha-band
  const pool = (cx, cy, r) => {
    if (mode !== 2) return;
    for (const [rr, c] of [[r, [74, 58, 52]], [r * 0.68, [112, 82, 52]], [r * 0.4, [158, 112, 58]]])
      for (let y = -rr * 0.32; y < rr * 0.32; y += 2) {
        const wdt = rr * Math.sqrt(Math.max(0, 1 - (y / (rr * 0.32)) ** 2));
        b.rect(cx - wdt, cy + y, cx + wdt, cy + y + 2, c);
      }
  };
  pool(66, 152, 40); pool(160, 160, 46); pool(254, 152, 40);
  // rumah: dinding krem siang, ungu gelap malam, jendela menyala
  for (const [hx, roof] of [[34, [176, 62, 48]], [222, [44, 122, 96]]]) {
    const wall = mode === 2 ? [92, 84, 118] : [244, 228, 196];
    const rf = mode === 2 ? P.mix(roof, [24, 22, 60], 0.55) : roof;
    b.rect(hx, 104, hx + 64, 146, wall);
    b.poly([[hx - 6, 104], [hx + 70, 104], [hx + 32, 76]], rf);
    b.rect(hx + 26, 120, hx + 38, 146, mode === 2 ? [44, 34, 58] : [96, 58, 36]);
    for (const wx of [hx + 8, hx + 44]) {
      b.rect(wx, 112, wx + 12, 126, mode === 0 ? [120, 170, 210] : gold);
      if (mode === 2) b.rect(wx + 2, 114, wx + 10, 124, warm);
      b.rect(wx + 5, 112, wx + 7, 126, mode === 2 ? [92, 84, 118] : [244, 228, 196]);
    }
  }
  // lampu jalan tengah + api unggun
  b.rect(158, 116, 161, 152, mode === 2 ? [30, 28, 52] : [90, 64, 40]);
  b.blob(160, 112, mode === 2 ? 9 : 5, mode === 0 ? [200, 210, 220] : gold);
  if (mode === 2) b.blob(160, 112, 4, warm);
  // pohon siluet + kunang malam
  for (const tx of [118, 202]) {
    b.rect(tx, 118, tx + 5, 148, mode === 2 ? [26, 24, 48] : [96, 64, 40]);
    b.blob(tx + 2, 104, 20, mode === 2 ? [26, 42, 66] : [64, 140, 72]);
    b.blob(tx - 8, 114, 13, mode === 2 ? [20, 34, 56] : [52, 122, 62]);
  }
  if (mode === 2) for (let i = 0; i < 26; i++) {
    const x = (i * 47) % W, y = 128 + (i * 29) % 40;
    b.rect(x, y, x + 2, y + 2, i % 3 ? [214, 240, 140] : gold);
  }
  // hero kecil + pool pemain, mata monster di gelap kanan
  b.rect(146, 146, 152, 158, mode === 2 ? [52, 66, 140] : [64, 92, 190]);
  b.rect(146, 140, 152, 146, [240, 200, 160]);
  b.rect(152, 144, 162, 146, [220, 228, 240]);
  if (mode === 2) { b.rect(296, 146, 299, 149, [255, 176, 64]); b.rect(304, 146, 307, 149, [255, 176, 64]); }
  return b;
}
const sheet = P.sheet([
  { buf: scene(0), label: "SIANG" },
  { buf: scene(1), label: "SENJA" },
  { buf: scene(2), label: "MALAM GELAP + POOL CAHAYA" },
], { cols: 1, scale: 2 });
P.save(sheet, __dirname + "/malam.png");
console.log("malam.png", sheet.w, sheet.h);
