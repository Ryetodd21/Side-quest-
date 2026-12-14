// Preview platform + jalan Codixel (2026-12-13): sebelum/sesudah
// pesisir-air, daratan tinggi lereng/tebing, hierarki lebar jalan.
// Panel jalan berskala 8 px = 1 m (orang 5x14 px = 0,6x1,7 m,
// rumah 64 px = 8 m, lebar = median transek tes). Panel
// pesisir/tinggi skematik, bukan skala meter. Palet = ramp atlas
// game (GRN/EARTH/WATER/ROCK) + tint pcg::elev_band.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const rng = P.rng(20261213);
const GRN = [[30,92,46],[46,125,59],[63,158,77],[99,194,94],[147,217,119],[196,232,138]];
const EARTH = [[90,61,36],[122,86,54],[156,116,72],[193,154,99],[224,196,143]];
const WATER = [[29,95,158],[47,134,201],[87,182,230],[168,226,245]];
const ROCK = [[74,77,87],[107,111,122],[141,146,158],[184,188,196]];
const CREAM = [245,237,216], INK = [38,32,40];
const mul = (c, t) => c.map((v, i) => Math.min(255, Math.round(v * t[i])));
const BAND = [[1.08,1.04,0.84],[1,1,1],[0.86,1,0.96],[0.80,0.92,1.06],[0.90,1.02,1.20]];
const W = 760, H = 574, b = new P.Buf(W, H);
const R = (x, y, w, h, c) => b.rect(x, y, x + w, y + h, c);
R(0, 0, W, H, [24, 28, 38]);
// cluster tekstur: petak 3x2 berkelompok, bukan speckle per px
function cluster(x, y, w, h, cols, n) {
  for (let i = 0; i < n; i++) {
    const cx = x + (rng() * (w - 4)) | 0, cy = y + (rng() * (h - 3)) | 0;
    R(cx, cy, 5, 3, cols[(rng() * cols.length) | 0]);
  }
}
function label(x, y, s, c = CREAM) { P.text(b, x, y, s, c, 1); }
function panel(x, y, w, h, title) {
  R(x - 2, y - 2, w + 4, h + 4, [58, 64, 82]);
  label(x, y - 14, title);
}
// ---- A/B pesisir: rumput - pasir - air (penampang miring) ----
function shore(x, y, after) {
  const w = 364, h = 150;
  panel(x, y, w, h, after ? "SESUDAH: PESISIR + AIR" : "SEBELUM: PESISIR + AIR");
  const grass = after ? mul(GRN[3], BAND[0]) : GRN[3];
  R(x, y, w, 62, grass);
  cluster(x, y, w, 62, [mul(GRN[2], after ? BAND[0] : [1,1,1]),
    mul(GRN[4], after ? BAND[0] : [1,1,1])], 44);
  // jalan tanah melintasi rumput ke pantai
  R(x + 250, y, after ? 24 : 30, 78, EARTH[3]);
  if (after) { // bahu rumput + jejak aus tengah lebih gelap
    R(x + 250, y, 3, 78, grass); R(x + 271, y, 3, 78, grass);
    R(x + 259, y, 6, 78, EARTH[2]);
  }
  R(x, y + 62, w, after ? 16 : 8, EARTH[4]); // pasir
  cluster(x, y + 62, w, after ? 16 : 8, [EARTH[3]], 22);
  if (after) { // buih garis pantai: strip putus berkelompok
    R(x, y + 78, w, 3, [235, 250, 255]);
    // 4 pita jarak-darat sama game: <6, 6-19, 20-54, >=55 m
    R(x, y + 81, w, 14, WATER[3]);            // dangkal toska
    R(x, y + 95, w, 16, WATER[2]);
    R(x, y + 111, w, 18, WATER[1]);
    R(x, y + 129, w, 21, WATER[0]);           // dalam
    cluster(x, y + 84, w, 60, [WATER[3], WATER[2]], 46);
    // buih putus-putus digambar SESUDAH air (di atas pita
    // dangkal), bukan sebelum pita yang menimpanya habis
    for (let i = 0; i < w; i += 22) R(x + i, y + 82, 12, 3, [235, 250, 255]);
  } else {
    R(x, y + 70, w, 80, WATER[1]);            // satu biru rata
    cluster(x, y + 74, w, 70, [WATER[2]], 30);
  }
  label(x + 8, y + 8, after ? "RENDAH HANGAT" : "RUMPUT SAMA", INK);
  label(x + 8, y + h - 16, after ? "4 PITA DANGKAL KE DALAM" : "AIR RATA", CREAM);
}
shore(8, 24, false); shore(388, 24, true);
// ---- C/D daratan tinggi: teras band + lereng vs tebing ----
function highland(x, y, after) {
  const w = 364, h = 150;
  panel(x, y, w, h, after ? "SESUDAH: TINGGI LERENG TEBING" : "SEBELUM: TINGGI LERENG TEBING");
  R(x, y, w, 46, [140, 194, 240]); R(x, y + 46, w, 30, [168, 214, 246]); // langit band
  // 5 teras naik ke kanan, badan gunung terisi strata tanah/batu
  const tops = after
    ? [mul(GRN[4], BAND[0]), GRN[3], mul(GRN[3], BAND[2]),
       mul(GRN[2], BAND[3]), mul(ROCK[3], BAND[4])] // puncak TX_PEAK
    : [GRN[3], GRN[3], GRN[3], GRN[3], GRN[3]];
  for (let i = 0; i < 5; i++) {
    const tx = x + i * 62, th = 30 + i * 22, ty = y + h - th;
    R(tx, ty + 8, 62, th - 8, i > 1 ? ROCK[1] : EARTH[1]);
    cluster(tx, ty + 12, 62, th - 14, [ROCK[0], ROCK[2]], 10);
    R(tx, ty, 62, 8, tops[i]);
    cluster(tx, ty, 62, 8, [mul(after && i === 4 ? ROCK[2] : GRN[2],
      after ? BAND[i] : [1,1,1])], 8);
    if (i < 4) { // muka naik ke teras berikut di tepi kanan
      const face = after
        ? (i === 2 ? mul(ROCK[2], [1.06, 0.99, 0.86])       // lereng scree hangat
                   : mul(ROCK[1], [0.80, 0.80, 0.80]))      // tebing strata gelap
        : ROCK[2];                                            // semua sama
      // muka lebar 26 px (dulu 12: lereng/tebing nyaris tak
      // terbaca); lereng bertangga diagonal scree, tebing
      // tegak strata + bibir pucat selebar muka
      if (after && i === 2) {
        for (let s2 = 0; s2 < 4; s2++)
          R(tx + 36 + s2 * 7, ty - 6 - s2 * 6, 26 - s2 * 7, 6, face);
        cluster(tx + 38, ty - 20, 22, 18, [EARTH[3], ROCK[3]], 8);
      } else if (after) {
        R(tx + 36, ty - 22, 26, 22, face);
        R(tx + 36, ty - 22, 26, 3, ROCK[3]); // bibir pucat
      } else {
        R(tx + 50, ty - 22, 12, 22, face); // sebelum: muka sempit
      }
    }
  }
  // pinus siluet berdiri di teras 3 dan 4
  for (const [px, py] of [[x + 210, y + h - 122], [x + 292, y + h - 144]]) {
    R(px + 4, py + 16, 3, 10, EARTH[1]);
    for (let i = 0; i < 3; i++) R(px + i * 2, py + i * 6, 12 - i * 4, 7, GRN[1]);
  }
  label(x + 8, y + 8, after ? "BAND HANGAT KE SEJUK PUCAT" : "SEMUA HIJAU SAMA", INK);
  label(x + 118, y + h - 14, after ? "LERENG TERANG" : "LERENG = TEBING", CREAM);
  if (after) label(x + 248, y + h - 14, "TEBING GELAP + BIBIR", CREAM);
}
highland(8, 208, false); highland(388, 208, true);
// ---- E hierarki jalan berskala (8 px = 1 m, lebar median) ----
const ey = 392;
panel(8, ey, 744, 168, "SESUDAH: HIERARKI JALAN 8PX=1M (MEDIAN TRANSEK)");
R(8, ey, 744, 168, mul(GRN[3], BAND[1]));
cluster(8, ey, 744, 168, [GRN[2], GRN[4]], 130);
function person(x, y) { // 5x14 px = 0,6x1,7 m pada 8 px/m
  R(x + 1, y, 3, 3, [242, 183, 138]); R(x + 1, y, 3, 1, INK);
  R(x, y + 3, 5, 4, CREAM); R(x, y + 7, 5, 1, [232, 182, 76]);
  R(x, y + 8, 5, 6, [43, 79, 158]);
  b.line(x + 5, y + 5, x + 10, y + 10, ROCK[3]);
}
const rows = [ // lebar px = median m x 8
  ["SPINE ASPAL 4.1M", 33, ROCK[1], "edge"],
  ["SEKUNDER ASPAL 3.2M", 26, ROCK[1], "edge"],
  ["KONEKTOR TANAH 2.5M", 20, EARTH[3], "worn"],
  ["UTAMA DESA 2.5M", 20, EARTH[3], "worn"],
  ["GANG 1.7M", 14, EARTH[3], "worn"],
];
rows.forEach(([name, wd, c, kind], i) => {
  const ry = ey + 10 + i * 30;
  R(190, ry, 380, wd, c);
  if (kind === "edge") {
    // speckle dulu, marka di atas: garis tepi 0,10 m = 1 px,
    // dash tengah 2 m nyala 2 m mati, lebar 0,12 m = 1 px
    cluster(190, ry + 2, 380, wd - 4, [ROCK[0], ROCK[2]], 26);
    R(190, ry, 380, 1, CREAM); R(190, ry + wd - 1, 380, 1, CREAM);
    for (let mx = 190; mx < 570; mx += 32)
      R(mx, ry + (wd / 2 | 0), 16, 1, [250, 240, 200]);
  } else {
    // strip aus tengah 0,44 m = 4 px di atas speckle
    cluster(190, ry, 380, wd, [EARTH[2], EARTH[4]], 16);
    R(190, ry + (wd / 2 | 0) - 2, 380, 4, EARTH[2]);
  }
  label(16, ry + wd / 2 - 4, name, INK);
  person(590, ry + wd - 14);
});
// rumah 8 m pembanding di kanan: badan 64 px, dinding 3,5 m,
// atap 1,75 m, pintu 1x2,25 m pada 8 px/m
R(640, ey + 78, 64, 28, CREAM); R(636, ey + 64, 72, 14, [168, 67, 47]);
R(668, ey + 88, 8, 18, EARTH[1]);
label(648, ey + 112, "RUMAH 8M", INK);
label(16, ey + 152, "SEBELUM: SPINE 3.1 = KONEKTOR 3.0 - GANG 2.0 = UTAMA DESA 2.1", INK);
P.save(b.scaled(2), __dirname + "/platform-jalan.png");
console.log("platform-jalan.png", W * 2, "x", H * 2);
