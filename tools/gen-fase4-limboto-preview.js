// Preview Codixel Fase 4 Limboto kota tepi danau: jalan kota
// footprint bangunan, Masjid Agung + Balai Kota, warung/toko
// awning, plaza pasar, warga latar, danau di kejauhan.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 320, H = 180, b = new P.Buf(W, H), rng = P.rng(20261219);
for (let y = 0; y < 70; y++) for (let x = 0; x < W; x++)
  b.pset(x, y, y < 30 ? [92, 164, 220] : [150, 205, 238]);
for (let x = 0; x < W; x++) { // danau + bukit jauh
  const mh = 46 + Math.round(10 * Math.sin(x / 55));
  for (let y = mh; y < 66; y++) b.pset(x, y, [104, 148, 168]);
  for (let y = 66; y < 76; y++) b.pset(x, y, [64, 132, 188]);
}
b.rect(0, 76, W, H, [112, 168, 92]); // tanah kota
b.poly([[70, 180], [150, 92], [176, 92], [250, 180]], [74, 74, 82]); // jalan
for (let i = 0; i < 9; i++) b.rect(158 - i * 2, 96 + i * 10, 162 - i * 2, 100 + i * 10, [238, 226, 170]);
b.rect(0, 132, 320, 180, [196, 188, 168]); // plaza pasar depan
for (let x = 0; x < W; x += 16) b.line(x, 132, x - 8, 180, [172, 164, 146]);
function house(x, y, w, h, wall, roof, shop) {
  b.rect(x, y, x + w, y + h, wall);
  b.poly([[x - 3, y], [x + w / 2, y - 14], [x + w + 3, y]], roof);
  b.rect(x + w / 2 - 4, y + h - 18, x + w / 2 + 4, y + h, [92, 62, 40]);
  for (const wx of [x + 6, x + w - 14]) {
    b.rect(wx, y + 10, wx + 8, y + 20, [70, 110, 140]);
    b.rect(wx, y + 10, wx + 8, y + 12, [220, 235, 245]);
  }
  if (shop) { // awning warung/toko terpilih
    for (let i = 0; i < w; i += 6)
      b.rect(x + i, y + h - 26, x + i + 3, y + h - 20,
             (i / 6) % 2 ? [196, 64, 52] : [244, 238, 220]);
    b.rect(x + 4, y + h - 8, x + 12, y + h, [150, 112, 70]);
    b.rect(x + w - 12, y + h - 8, x + w - 4, y + h, [120, 92, 58]);
  }
}
house(8, 96, 52, 42, [238, 226, 200], [168, 84, 58], true);
house(252, 92, 58, 46, [220, 232, 238], [84, 110, 150], true);
house(196, 104, 44, 34, [244, 214, 170], [150, 70, 54], false);
house(66, 108, 40, 30, [232, 238, 214], [96, 128, 82], false);
// Masjid Agung: kubah + menara
b.rect(112, 58, 168, 96, [240, 244, 238]);
b.poly([[108, 58], [140, 34], [172, 58]], [52, 150, 132]);
b.rect(138, 24, 142, 36, [212, 178, 92]);
b.rect(176, 30, 184, 96, [236, 240, 234]);
b.poly([[173, 30], [180, 16], [187, 30]], [52, 150, 132]);
for (const wx of [120, 134, 150]) b.rect(wx, 70, wx + 7, 88, [70, 120, 140]);
// Balai Kota
b.rect(206, 62, 258, 94, [238, 230, 212]);
b.poly([[202, 62], [232, 46], [262, 62]], [122, 84, 62]);
for (let x = 212; x < 254; x += 10) b.rect(x, 70, x + 5, 92, [250, 248, 240]);
// warga latar + bernama di plaza/jalan (skala manusia)
const cols = [[196,64,52],[52,96,170],[70,150,92],[232,180,70],[140,84,170],[240,240,240]];
for (let i = 0; i < 26; i++) {
  const x = 12 + Math.floor(rng() * 296), y = 138 + Math.floor(rng() * 34);
  const c = cols[i % cols.length];
  b.rect(x, y, x + 4, y + 8, c); b.rect(x + 1, y - 4, x + 3, y, [168, 120, 84]);
  b.rect(x, y + 8, x + 2, y + 13, [54, 54, 70]); b.rect(x + 2, y + 8, x + 4, y + 13, [54, 54, 70]);
}
P.save(b.scaled(3), "art-preview/fase4-limboto-kota-preview.png");
console.log("preview ok");
