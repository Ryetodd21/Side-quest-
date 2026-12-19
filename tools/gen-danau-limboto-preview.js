// Preview Codixel upgrade perahu + Danau Limboto dari
// referensi foto user: kano hijau ujung melengkung, eceng
// gondok berkelompok, tiang keramba, gubuk panggung,
// perahu tambat variasi warna, refleksi air tenang.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 320, H = 180;
const b = new P.Buf(W, H);
const rng = P.rng(20261219);
// langit band datar + awan tipis
for (let y = 0; y < 80; y++) {
  const c = y < 28 ? [86, 156, 214] : y < 56
    ? [120, 190, 232] : [172, 220, 242];
  for (let x = 0; x < W; x++) b.pset(x, y, c);
}
// gunung jauh hazy
for (let x = 0; x < W; x++) {
  const mh = 52 + Math.round(14 * Math.sin(x / 47) +
                             8 * Math.sin(x / 19 + 2));
  for (let y = mh; y < 80; y++)
    b.pset(x, y, y < mh + 3 ? [110, 150, 175] : [88, 128, 158]);
}
// air danau: band biru + kilau horizontal jarang
for (let y = 80; y < H; y++) {
  const c = y < 105 ? [72, 140, 195] : y < 140
    ? [52, 118, 180] : [38, 96, 160];
  for (let x = 0; x < W; x++) b.pset(x, y, c);
}
for (let i = 0; i < 260; i++) {
  const x = Math.floor(rng() * W), y = 84 + Math.floor(rng() * 92);
  const len = 3 + Math.floor(rng() * 9);
  for (let k = 0; k < len; k++)
    b.pset(x + k, y, [150, 205, 235]);
}
// tiang keramba/jermal latar: baris tiang bambu rapat
for (let x = 6; x < 190; x += 5) {
  const top = 66 + Math.floor(rng() * 8);
  b.line(x, top, x + (rng() < 0.5 ? 0 : 1), 88,
         [196, 178, 140]);
}
b.line(4, 76, 192, 74, [170, 150, 110]);
// gubuk panggung kanan
(function hut(x, y) {
  for (const dx of [-16, -6, 6, 16])
    b.line(x + dx, y + 34, x + dx + (dx < 0 ? -3 : 3), y + 58,
           [150, 124, 84]);
  b.rect(x - 20, y + 30, (x - 20)+(40), (y + 30)+(4), [122, 92, 58]);
  b.rect(x - 15, y + 8, (x - 15)+(30), (y + 8)+(23), [168, 132, 88]);
  b.rect(x - 4, y + 14, (x - 4)+(8), (y + 14)+(17), [92, 66, 42]);
  b.poly([[x - 21, y + 9], [x, y - 8], [x + 21, y + 9]],
         [140, 104, 60]);
  b.poly([[x - 15, y + 3], [x, y - 8], [x + 15, y + 3]],
         [168, 128, 76]);
  // refleksi gubuk
  for (let i = 0; i < 26; i++)
    b.pset(x - 18 + Math.floor(rng() * 36),
           y + 60 + Math.floor(rng() * 12), [96, 110, 105]);
})(272, 58);
// eceng gondok berkelompok (daun hijau + bunga ungu)
function eceng(cx, cy, r) {
  for (let i = 0; i < r * 7; i++) {
    const a = rng() * Math.PI * 2, d = Math.sqrt(rng()) * r;
    const x = Math.round(cx + Math.cos(a) * d * 1.7);
    const y = Math.round(cy + Math.sin(a) * d * 0.42);
    const g = [[46, 128, 52], [62, 152, 62], [84, 176, 76]]
      [Math.floor(rng() * 3)];
    b.rect(x, y, (x)+(3), (y)+(2), g);
    if (rng() < 0.05) b.pset(x + 1, y - 1, [178, 150, 220]);
  }
}
eceng(52, 118, 17); eceng(150, 100, 12); eceng(238, 128, 15);
eceng(96, 152, 20); eceng(292, 158, 14); eceng(196, 92, 9);
// perahu tambat kecil variasi warna
function miniCanoe(x, y, col) {
  for (let i = -16; i <= 16; i++) {
    const f = i / 16, sheer = Math.round(4 * f * f);
    b.rect(x + i, y - sheer, (x + i)+(1), (y - sheer)+(4), col);
  }
  b.line(x - 16, y - 4, x + 16, y - 4, [122, 96, 58]);
}
miniCanoe(228, 104, [62, 150, 66]);
miniCanoe(66, 96, [70, 110, 190]);
miniCanoe(120, 88, [190, 90, 70]);
// kano utama hijau: lambung panjang, ujung melengkung naik,
// plank aus, nelayan + dayung, refleksi di air
(function canoe(x, y) {
  // refleksi
  for (let i = -62; i <= 62; i++) {
    const f = i / 62, hgt = Math.round(10 * (1 - f * f) + 3);
    for (let k = 0; k < hgt; k++)
      if ((i + k) % 3 !== 0)
        b.pset(x + i, y + 15 + k, [34, 104, 78]);
  }
  for (let i = -64; i <= 64; i++) {
    const f = i / 64;
    const sheer = Math.round(11 * Math.pow(Math.abs(f), 2.6) +
                             (f > 0.75 ? (f - 0.75) * 18 : 0));
    const depth = Math.round(13 * (1 - f * f * 0.55));
    for (let k = 0; k < depth; k++) {
      const worn = rng() < 0.06;
      const c = k === 0 ? [122, 96, 58]
        : worn ? [150, 128, 84]
        : k > depth - 4 ? [34, 96, 46]
        : (k % 4 === 3 ? [30, 84, 40] : [56, 148, 62]);
      b.pset(x + i, y - sheer + k, c);
    }
  }
  b.rect(x - 40, y - 3, (x - 40)+(80), (y - 3)+(3), [40, 110, 50]); // interior
  b.rect(x - 26, y - 5, (x - 26)+(12), (y - 5)+(3), [150, 112, 70]); // bangku
  b.rect(x + 22, y - 5, (x + 22)+(12), (y - 5)+(3), [150, 112, 70]);
  // nelayan duduk buritan: baju kuning, caping
  b.rect(x + 40, y - 20, (x + 40)+(11), (y - 20)+(15), [232, 204, 92]);
  b.rect(x + 43, y - 27, (x + 43)+(6), (y - 27)+(7), [150, 104, 72]);
  b.poly([[x + 36, y - 26], [x + 46, y - 33], [x + 56, y - 26]],
         [196, 158, 92]);
  b.line(x + 42, y - 12, x + 58, y + 6, [122, 92, 58]); // dayung
  b.rect(x + 56, y + 4, (x + 56)+(4), (y + 4)+(7), [150, 112, 70]);
  // wake busa
  for (let i = 0; i < 22; i++)
    b.pset(x - 66 - i, y + 12 + (i % 3), [190, 225, 240]);
})(150, 128);
P.save(b.scaled(3),
       "art-preview/danau-limboto-perahu-preview.png");
console.log("preview ok");
