// Preview kamera orbit Muse N One (Codixel pixel.js):
// yaw 0/90/180 + pull-in oklusi, palet game (langit biru,
// rumput hue-shift, dinding krem, atap marun, aksen emas).
// Band datar, dither hanya strip pertemuan langit/tanah.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 320, H = 180;
const un = a => a.map(c => P.unpack(c));
const sky = P.hueRamp(5, { hue: 205, sat: 0.48, light: [0.52, 0.85] });
const grass = un(P.hueRamp(4, { hue: 112, sat: 0.55, light: [0.24, 0.52] }));
const leaf = un(P.hueRamp(5, { hue: 118, sat: 0.58, light: [0.18, 0.55] }));
const cream = [255, 243, 214], gold = [255, 196, 84];
const maroon = [146, 44, 52], ink = [24, 22, 38];
const teal = [28, 128, 132], skin = [242, 196, 150];

function hero(b, x, y) { // samurai kecil: sanggul, hakama, katana
  b.rect(x - 9, y + 16, x + 9, y + 18, [30, 60, 34]); // bayangan
  b.poly([[x - 7, y + 16], [x + 7, y + 16], [x + 4, y + 2],
          [x - 4, y + 2]], [52, 56, 96]); // hakama
  b.rect(x - 6, y - 8, x + 6, y + 3, teal); // gi
  b.rect(x - 6, y - 1, x + 6, y + 1, maroon); // obi
  b.rect(x - 4, y - 16, x + 4, y - 8, skin); // wajah
  b.rect(x - 5, y - 18, x + 5, y - 14, ink); // rambut
  b.rect(x - 2, y - 22, x + 2, y - 18, ink); // sanggul
  b.line(x + 6, y - 4, x + 20, y - 14, [225, 232, 240]); // katana
  b.line(x + 6, y - 3, x + 20, y - 13, [180, 192, 205]);
  b.rect(x + 4, y - 6, x + 8, y - 2, gold); // tsuba
}
function house(b, x, y, s) {
  b.rect(x, y - 26 * s, x + 44 * s, y, cream);
  b.poly([[x - 5 * s, y - 26 * s], [x + 49 * s, y - 26 * s],
          [x + 22 * s, y - 44 * s]], maroon);
  b.rect(x + 17 * s, y - 16 * s, x + 27 * s, y, [96, 64, 40]);
  b.rect(x + 5 * s, y - 20 * s, x + 13 * s, y - 12 * s, gold);
  b.rect(x + 31 * s, y - 20 * s, x + 39 * s, y - 12 * s, gold);
}
function tree(b, x, y, s) {
  b.rect(x - 2 * s, y - 18 * s, x + 2 * s, y, [96, 64, 40]);
  b.blob(x, y - 30 * s, 15 * s, leaf[1]);
  b.blob(x - 9 * s, y - 22 * s, 10 * s, leaf[2]);
  b.blob(x + 9 * s, y - 22 * s, 10 * s, leaf[2]);
  b.blob(x - 4 * s, y - 36 * s, 8 * s, leaf[3]);
}
function compass(b, yawDeg) { // jarum merah = utara layar
  const cx = 288, cy = 34, a = yawDeg * Math.PI / 180;
  const nx = Math.sin(a), ny = -Math.cos(a);
  b.blob(cx, cy, 17, [16, 28, 72]);
  b.ring(cx, cy, 17, 2, [240, 244, 255]);
  b.poly([[cx + nx * 13, cy + ny * 13],
          [cx - ny * 4, cy + nx * 4],
          [cx + ny * 4, cy - nx * 4]], [235, 70, 60]);
  b.poly([[cx - nx * 10, cy - ny * 10],
          [cx - ny * 3, cy + nx * 3],
          [cx + ny * 3, cy - nx * 3]], [240, 244, 255]);
  b.blob(cx, cy, 3, gold);
  // label U di dalam lingkaran: 0,80 radius (COMPASS_U_R
  // game), bukan di luar menimpa tombol Tas di atasnya
  const ux = cx + nx * 17 * 0.80 - 3, uy = cy + ny * 17 * 0.80 - 3;
  P.text(b, ux + 1, uy + 1, "U", ink, 1); // bayangan di atas jarum
  P.text(b, ux, uy, "U", gold, 1);
}
function scene(yawDeg) {
  const b = new P.Buf(W, H);
  P.sky(b, { y0: 0, y1: 104, cols: [...sky].reverse() });
  b.blob(46, 30, 13, [255, 232, 150]);
  // gunung jauh: posisi bergeser ikut yaw (parallax arah)
  const mx = 160 - Math.sin(yawDeg * Math.PI / 180) * 90;
  b.poly([[mx - 70, 104], [mx + 70, 104], [mx, 34]],
         [104, 124, 150]);
  b.poly([[mx - 16, 58], [mx + 16, 58], [mx, 34]],
         [240, 246, 252]);
  // tanah berband + jalan menuju horizon
  b.rect(0, 104, W, H, grass[1]);
  b.rect(0, 104, W, 108, grass[3]);
  b.rect(0, 138, W, 142, grass[2]);
  b.poly([[146, 180], [174, 180], [164, 104], [156, 104]],
         [196, 168, 110]);
  // rumah/pohon bertukar sisi ikut yaw: dunia tetap,
  // kamera yang berputar mengelilingi hero di tengah
  const a = yawDeg * Math.PI / 180;
  house(b, 138 + Math.sin(a + 2.2) * 105, 132, 1);
  tree(b, 182 - Math.sin(a + 2.2) * 105, 140, 1);
  tree(b, 70 + Math.cos(a) * 30, 118, 0.7);
  hero(b, 160, 140);
  compass(b, yawDeg);
  // petunjuk seret: panah lengkung di bawah kompas
  b.ring(288, 78, 12, 2, gold, 0.55, 0.55);
  b.poly([[300, 72], [306, 80], [294, 80]], gold);
  return b;
}
function pullIn() {
  const b = scene(0);
  // rumah besar di belakang kamera (selatan hero): kamera
  // ditarik masuk dari 21,7 m ke lantai min 0,55 m
  // (CAM_MIN_DIST, di atas z_near 0,5), tidak menembus
  house(b, 238, 180, 1.7);
  tree(b, 66, 176, 1.5);
  // garis spring-arm hero -> kamera (di depan rumah, tidak
  // menembus) + titik kamera
  for (let i = 0; i < 8; i++) {
    const x = 168 + i * 6, y = 130 + i * 3;
    b.rect(x, y, x + 4, y + 2, gold);
  }
  b.blob(222, 156, 8, ink);
  b.blob(222, 156, 5, [120, 200, 240]);
  b.rect(176, 100, 304, 112, ink);
  P.text(b, 182, 103, "PULL-IN 21.7-0.55M", gold, 1);
  P.text(b, 18, 160, "MIN 0.55M", cream, 1);
  return b;
}
const items = [
  { buf: scene(0), label: "YAW 0 LIHAT UTARA" },
  { buf: scene(90), label: "YAW 90 LIHAT BARAT" },
  { buf: scene(180), label: "YAW 180 LIHAT SELATAN" },
  { buf: pullIn(), label: "OKLUSI PULL-IN" },
];
P.save(P.sheet(items, { cols: 2, scale: 2 }),
  __dirname + "/orbit-kamera.png");
console.log("orbit-kamera.png ditulis");
