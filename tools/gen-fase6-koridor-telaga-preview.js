// Preview Codixel Fase 6 koridor Jl. Kyai Hj. Saleh Kadir
// + Telaga (fix review: grading mengikuti terrain, sawah
// teras bertingkat, talud taper): jalan diagonal, sawah
// teras sisi jalan dengan pematang, plaza + Balai + masjid,
// warung awning, warga latar, monster zonasi di sawah jauh
// (bukan di jalan/plaza aman).
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 320, H = 180, b = new P.Buf(W, H), rng = P.rng(20261219);
for (let y = 0; y < 58; y++) for (let x = 0; x < W; x++)
  b.pset(x, y, y < 26 ? [92, 164, 220] : [150, 205, 238]);
for (let x = 0; x < W; x++) { // bukit latar utara
  const mh = 38 + Math.round(8 * Math.sin(x / 55 + 2));
  for (let y = mh; y < 58; y++) b.pset(x, y, [104, 148, 168]);
}
b.rect(0, 58, W, H, [112, 168, 92]); // tanah koridor
// sawah petak sisi jalan: blok hijau berselang + pematang
for (let gy = 0; gy < 5; gy++) for (let gx = 0; gx < 8; gx++) {
  if ((gx + gy) % 2) continue;
  const x = gx * 42, y = 66 + gy * 24;
  // teras bertingkat: undakan 3 strip mengikuti terrain
  for (let st = 0; st < 3; st++)
    b.rect(x, y + st * 7, x + 40, y + st * 7 + 6,
      [86 + st * 22, 172 + st * 10, 96 + st * 8]);
  for (let i = 0; i < 26; i++) // rumpun padi jarang (patokan dekat)
    b.rect(x + 3 + Math.floor(rng() * 34),
           y + 3 + Math.floor(rng() * 16), x + 5, y + 5,
           [64, 148, 78]);
}
// jalan utama diagonal Pentadio (kiri bawah) -> Telaga (kanan atas)
b.poly([[0, 180], [70, 128], [150, 96], [320, 70],
        [320, 88], [156, 112], [80, 144], [24, 180]],
       [74, 74, 82]);
for (let i = 0; i < 11; i++) {
  const x = 22 + i * 27, y = 158 - Math.round(i * 7.4);
  b.rect(x, y, x + 9, y + 2, [238, 226, 170]);
}
// plaza Telaga depan kanan + garis ubin
b.rect(216, 118, 320, 180, [196, 188, 168]);
for (let x = 216; x < 320; x += 16)
  b.line(x, 118, x - 6, 180, [172, 164, 146]);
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
// permukiman Telaga: warung + rumah non-POI tertutup
house(238, 78, 52, 40, [220, 232, 238], [84, 110, 150], true);
house(178, 88, 40, 32, [244, 214, 170], [150, 70, 54], false);
house(24, 96, 42, 34, [238, 226, 200], [168, 84, 58], true);
// Balai Telaga: kolom + atap joglo sederhana
b.rect(118, 58, 172, 90, [238, 230, 212]);
b.poly([[112, 58], [145, 40], [178, 58]], [122, 84, 62]);
b.poly([[128, 50], [145, 36], [162, 50]], [96, 64, 46]);
for (let x = 124; x < 168; x += 10)
  b.rect(x, 64, x + 5, 90, [250, 248, 240]);
// masjid node: kubah + menara
b.rect(52, 46, 96, 78, [240, 244, 238]);
b.poly([[48, 46], [74, 26], [100, 46]], [52, 150, 132]);
b.rect(72, 16, 75, 28, [212, 178, 92]);
b.rect(100, 28, 107, 78, [236, 240, 234]);
b.poly([[98, 28], [103, 16], [109, 28]], [52, 150, 132]);
// pohon pekarangan
for (const [x, y] of [[8, 122], [196, 112], [306, 104], [150, 118]]) {
  b.rect(x + 3, y, x + 6, y + 14, [96, 70, 42]);
  b.blob(x + 4, y - 4, 11, [58, 138, 74]);
  b.blob(x, y, 8, [70, 156, 84]);
}
// monster zonasi di sawah jauh kiri (bukan jalan/plaza)
b.blob(152, 152, 9, [86, 190, 120]); // slime sawah
b.rect(148, 146, 151, 149, [30, 60, 40]);
b.rect(155, 146, 158, 149, [30, 60, 40]);
b.rect(96, 140, 112, 148, [128, 96, 72]); // babi hutan koridor
b.rect(110, 142, 116, 147, [150, 116, 88]);
b.rect(98, 148, 101, 154, [96, 70, 50]);
b.rect(107, 148, 110, 154, [96, 70, 50]);
// warga bernama + latar di plaza (skala manusia)
const cols = [[196,64,52],[52,96,170],[70,150,92],
              [232,180,70],[140,84,170],[240,240,240]];
for (let i = 0; i < 30; i++) {
  const x = 222 + Math.floor(rng() * 88);
  const y = 126 + Math.floor(rng() * 38);
  const c = cols[i % cols.length];
  b.rect(x, y, x + 4, y + 8, c);
  b.rect(x + 1, y - 4, x + 3, y, [168, 120, 84]);
  b.rect(x, y + 8, x + 2, y + 13, [54, 54, 70]);
  b.rect(x + 2, y + 8, x + 4, y + 13, [54, 54, 70]);
}
P.save(b.scaled(3),
  "art-preview/fase6-koridor-telaga-preview.png");
console.log("preview ok");
