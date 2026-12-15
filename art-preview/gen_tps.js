// Preview TPS soulslike Muse N One (Codixel pixel.js):
// over-shoulder kanan 6,0 m FOV 58, hero kiri + musuh
// seframe, marker lock-on belah ketupat emas di target,
// tanpa crosshair melee (crosshair hanya bidik ranged).
// Palet terbatas hue-shift, band datar, tanpa gradien/speckle.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 320, H = 180;
const un = a => a.map(c => P.unpack(c));
const sky = P.hueRamp(5, { hue: 205, sat: 0.48, light: [0.52, 0.85] });
const grass = un(P.hueRamp(4, { hue: 112, sat: 0.55, light: [0.24, 0.52] }));
const leaf = un(P.hueRamp(5, { hue: 118, sat: 0.58, light: [0.18, 0.55] }));
const cream = [255, 243, 214], gold = [255, 196, 84];
const maroon = [146, 44, 52], ink = [24, 22, 38];
const teal = [28, 128, 132], tealD = [18, 88, 96];
const skin = [242, 196, 150], white = [240, 244, 255];

function house(b, x, y, s) {
  b.rect(x, y - 26 * s, x + 44 * s, y, cream);
  b.poly([[x - 5 * s, y - 26 * s], [x + 49 * s, y - 26 * s],
          [x + 22 * s, y - 44 * s]], maroon);
  b.rect(x + 17 * s, y - 16 * s, x + 27 * s, y, [96, 64, 40]);
  b.rect(x + 5 * s, y - 20 * s, x + 13 * s, y - 12 * s, gold);
  b.rect(x + 31 * s, y - 20 * s, x + 39 * s, y - 12 * s, gold);
}
function tree(b, x, y, s) {
  b.rect(x - 2 * s, y - 20 * s, x + 2 * s, y, [96, 64, 40]);
  b.blob(x, y - 32 * s, 16 * s, leaf[1]);
  b.blob(x - 10 * s, y - 24 * s, 10 * s, leaf[2]);
  b.blob(x + 10 * s, y - 24 * s, 10 * s, leaf[2]);
  b.blob(x - 4 * s, y - 38 * s, 8 * s, leaf[3]);
}
// hero dari belakang-bahu: sanggul, gi, obi, hakama, katana
function heroBack(b, x, y) {
  b.rect(x - 30, y + 52, x + 30, y + 58, [30, 60, 34]); // bayangan
  b.poly([[x - 24, y + 54], [x + 24, y + 54], [x + 14, y + 8],
          [x - 14, y + 8]], [52, 56, 96]); // hakama
  b.rect(x - 3, y + 14, x + 3, y + 54, [38, 42, 76]); // lipatan
  b.poly([[x - 22, y + 10], [x + 22, y + 10], [x + 17, y - 26],
          [x - 17, y - 26]], teal); // punggung gi
  b.poly([[x - 22, y + 10], [x - 8, y + 10], [x - 10, y - 26],
          [x - 17, y - 26]], tealD); // sisi bayang
  b.rect(x - 20, y + 2, x + 20, y + 10, maroon); // obi
  b.rect(x - 6, y + 3, x + 6, y + 9, gold); // simpul obi
  // lengan kanan katana siap ke musuh terkunci
  b.poly([[x + 16, y - 22], [x + 38, y - 34], [x + 44, y - 26],
          [x + 20, y - 10]], teal);
  b.blob(x + 42, y - 30, 6, skin);
  b.line(x + 42, y - 30, x + 64, y - 48, [225, 232, 240]);
  b.line(x + 42, y - 27, x + 64, y - 45, [160, 175, 195]);
  b.rect(x + 38, y - 34, x + 44, y - 28, gold); // tsuba
  // lengan kiri turun
  b.poly([[x - 18, y - 22], [x - 32, y + 8], [x - 22, y + 12],
          [x - 12, y - 12]], tealD);
  b.blob(x - 27, y + 12, 6, skin);
  // kepala belakang: rambut + sanggul, telinga kulit
  b.blob(x - 13, y - 36, 5, skin);
  b.blob(x + 13, y - 36, 5, skin);
  b.blob(x, y - 38, 15, ink);
  b.blob(x - 5, y - 44, 8, [44, 40, 64]); // kilau rambut
  b.blob(x, y - 56, 7, ink); // sanggul
  b.rect(x - 2, y - 64, x + 2, y - 58, gold); // tusuk sanggul
}
function slime(b, x, y) {
  b.rect(x - 16, y + 12, x + 16, y + 15, [30, 60, 34]);
  b.blob(x, y, 16, [72, 180, 92]);
  b.blob(x - 5, y - 6, 8, [120, 220, 130]);
  b.blob(x - 6, y - 1, 3, ink);
  b.blob(x + 6, y - 1, 3, ink);
  b.rect(x - 4, y + 6, x + 4, y + 8, ink);
}
function lockMarker(b, cx, cy) {
  // belah ketupat emas + titik tengah (sama render3d.rs)
  const pts = [[cx, cy - 10], [cx + 7, cy], [cx, cy + 10],
               [cx - 7, cy]];
  for (let i = 0; i < 4; i++) {
    const a = pts[i], c = pts[(i + 1) % 4];
    b.line(a[0], a[1] + 1, c[0], c[1] + 1, ink);
    b.line(a[0], a[1], c[0], c[1], gold);
  }
  b.blob(cx, cy, 2, gold);
}
const b = new P.Buf(W, H);
P.sky(b, { y0: 0, y1: 96, cols: [...sky].reverse() });
b.blob(282, 26, 12, [255, 232, 150]); // matahari
b.poly([[186, 96], [320, 96], [268, 34]], [104, 124, 150]);
b.poly([[252, 54], [284, 54], [268, 34]], white); // puncak gunung
// tanah berband + jalan perspektif ke crosshair
b.rect(0, 96, W, H, grass[1]);
b.rect(0, 96, W, 100, grass[3]);
b.rect(0, 126, W, 130, grass[2]);
b.rect(0, 156, W, 161, grass[0]);
b.poly([[118, 180], [238, 180], [178, 96], [152, 96]],
       [196, 168, 110]);
b.poly([[172, 180], [186, 180], [168, 96], [162, 96]],
       [172, 142, 88]);
house(b, 226, 122, 1);
tree(b, 52, 124, 1.1);
tree(b, 292, 138, 0.9);
tree(b, 196, 108, 0.55);
slime(b, 196, 88); // musuh seframe kanan hero (framing lock)
heroBack(b, 92, 118); // TPS kanan: hero kiri layar
lockMarker(b, 196, 62); // di atas target
// bar HP merah + stamina hijau ala soulslike
b.rect(8, 28, 118, 34, ink); b.rect(10, 30, 92, 32, maroon);
b.rect(8, 37, 98, 42, ink); b.rect(10, 39, 76, 40, [72, 180, 92]);
// chip HUD + label mode
b.rect(8, 8, 150, 24, ink);
P.text(b, 14, 13, "TPS KANAN 6.0M FOV58", gold, 1);
b.rect(196, 158, 312, 174, ink);
P.text(b, 202, 163, "Z LOCK-ON  X BAHU", cream, 1);
P.save(b.scaled(3), __dirname + "/tps.png");
console.log("tps.png ditulis");
