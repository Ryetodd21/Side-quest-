// Preview Codixel Fase 5 koridor timur: jalan Limboto ->
// Kayubulan -> Pentadio Barat, plaza + Balai + warung awning,
// dermaga Pentadio + perahu kano di danau, warga latar.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 320, H = 180, b = new P.Buf(W, H), rng = P.rng(20261219);
for (let y = 0; y < 64; y++) for (let x = 0; x < W; x++)
  b.pset(x, y, y < 28 ? [92, 164, 220] : [150, 205, 238]);
for (let x = 0; x < W; x++) { // bukit jauh + danau timur
  const mh = 42 + Math.round(9 * Math.sin(x / 60 + 1));
  for (let y = mh; y < 62; y++) b.pset(x, y, [104, 148, 168]);
  for (let y = 62; y < 84; y++) b.pset(x, y, [64, 132, 188]);
}
for (let i = 0; i < 90; i++) { // eceng gondok berkelompok
  const x = Math.floor(rng() * W), y = 64 + Math.floor(rng() * 18);
  b.rect(x, y, x + 3, y + 2, [70, 160, 90]);
}
b.rect(0, 84, W, H, [112, 168, 92]); // tanah koridor
// jalan timur diagonal Limboto -> Kayubulan -> Pentadio
b.poly([[0, 168], [110, 108], [196, 96], [320, 128],
        [320, 146], [200, 112], [116, 124], [0, 186]],
       [74, 74, 82]);
for (let i = 0; i < 12; i++) {
  const x = 14 + i * 26, y = 158 - Math.round(i * 3.4);
  b.rect(x, y, x + 8, y + 2, [238, 226, 170]);
}
// plaza Pentadio depan + garis ubin
b.rect(196, 138, 320, 180, [196, 188, 168]);
for (let x = 196; x < 320; x += 16)
  b.line(x, 138, x - 6, 180, [172, 164, 146]);
function house(x, y, w, h, wall, roof, shop) {
  b.rect(x, y, x + w, y + h, wall);
  b.poly([[x - 3, y], [x + w / 2, y - 13], [x + w + 3, y]], roof);
  b.rect(x + w / 2 - 4, y + h - 17, x + w / 2 + 4, y + h, [92, 62, 40]);
  for (const wx of [x + 5, x + w - 13]) {
    b.rect(wx, y + 9, wx + 8, y + 19, [70, 110, 140]);
    b.rect(wx, y + 9, wx + 8, y + 11, [220, 235, 245]);
  }
  if (shop) { // awning warung terpilih
    for (let i = 0; i < w; i += 6)
      b.rect(x + i, y + h - 25, x + i + 3, y + h - 19,
             (i / 6) % 2 ? [52, 140, 110] : [244, 238, 220]);
    b.rect(x + 4, y + h - 8, x + 12, y + h, [150, 112, 70]);
    b.rect(x + w - 12, y + h - 8, x + w - 4, y + h, [120, 92, 58]);
  }
}
// Kayubulan kiri, Pentadio kanan
house(18, 92, 46, 36, [238, 226, 200], [168, 84, 58], true);
house(74, 84, 40, 32, [232, 238, 214], [96, 128, 82], false);
house(238, 92, 52, 40, [220, 232, 238], [84, 110, 150], true);
house(186, 100, 38, 30, [244, 214, 170], [150, 70, 54], false);
// Balai Pentadio Barat: kolom + atap joglo sederhana
b.rect(122, 66, 176, 98, [238, 230, 212]);
b.poly([[116, 66], [149, 48], [182, 66]], [122, 84, 62]);
b.poly([[132, 58], [149, 44], [166, 58]], [96, 64, 46]);
for (let x = 128; x < 172; x += 10)
  b.rect(x, 72, x + 5, 98, [250, 248, 240]);
// masjid node: kubah + menara
b.rect(34, 52, 78, 84, [240, 244, 238]);
b.poly([[30, 52], [56, 32], [82, 52]], [52, 150, 132]);
b.rect(54, 22, 57, 34, [212, 178, 92]);
b.rect(84, 34, 91, 84, [236, 240, 234]);
b.poly([[82, 34], [87, 22], [93, 34]], [52, 150, 132]);
// dermaga Pentadio: pier kayu ke danau + perahu kano hijau
b.rect(252, 80, 320, 85, [140, 104, 66]);
for (let x = 254; x < 320; x += 10) b.rect(x, 80, x + 2, 85, [110, 80, 48]);
for (const x of [258, 282, 306]) b.rect(x, 85, x + 3, 94, [96, 70, 42]);
b.poly([[214, 88], [246, 88], [240, 95], [220, 95]], [46, 128, 84]);
b.rect(228, 82, 232, 88, [168, 120, 84]); // nelayan di perahu
b.rect(227, 78, 233, 82, [196, 64, 52]);
// pohon pekarangan
for (const [x, y] of [[8, 118], [126, 116], [300, 116], [168, 128]]) {
  b.rect(x + 3, y, x + 6, y + 14, [96, 70, 42]);
  b.blob(x + 4, y - 4, 11, [58, 138, 74]);
  b.blob(x, y, 8, [70, 156, 84]);
}
// warga bernama + latar di plaza/jalan (skala manusia)
const cols = [[196,64,52],[52,96,170],[70,150,92],
              [232,180,70],[140,84,170],[240,240,240]];
for (let i = 0; i < 30; i++) {
  const x = 10 + Math.floor(rng() * 300);
  const y = 140 + Math.floor(rng() * 32);
  const c = cols[i % cols.length];
  b.rect(x, y, x + 4, y + 8, c);
  b.rect(x + 1, y - 4, x + 3, y, [168, 120, 84]);
  b.rect(x, y + 8, x + 2, y + 13, [54, 54, 70]);
  b.rect(x + 2, y + 8, x + 4, y + 13, [54, 54, 70]);
}
P.save(b.scaled(3),
  "art-preview/fase5-kayubulan-pentadio-preview.png");
console.log("preview ok");
