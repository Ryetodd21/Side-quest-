// Preview interior lantai dua Muse N One (Codixel pixel.js):
// bangunan besar kampus/masjid 20-28 m berlantai dua, tangga
// barat-laut 2x3, lantai atas multi-area perpustakaan/kantor/
// ruang selatan + penghuni atas, label Naik/Turun, save tetap
// posisi luar pintu. Bahasa sama game: voxel cutaway selatan
// rendah, lantai kayu hangat, rak buku, ramp hue-shift.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 168, H = 112;
const un = a => a.map(c => P.unpack(c));
const sky = un(P.hueRamp(4, { hue: 232, sat: 0.42, light: [0.10, 0.30] }));
const wood = un(P.hueRamp(5, { hue: 32, sat: 0.48, light: [0.18, 0.55] }));
const wall = un(P.hueRamp(4, { hue: 45, sat: 0.30, light: [0.35, 0.72] }));
const ink = [24, 20, 34], skin = [250, 205, 160];
const gold = [240, 200, 90], white = [245, 248, 255];
const teal = [52, 168, 158], maroon = [150, 48, 58];
const blue = [62, 96, 190], green = [70, 160, 90];

function person(b, cx, feet, cloth, hair) {
  b.rect(cx - 4, feet - 14, cx + 4, feet, cloth);
  b.rect(cx - 4, feet - 14, cx - 1, feet, P.mix(cloth, ink, 0.35));
  b.blob(cx, feet - 19, 4.5, skin);
  b.rect(cx - 5, feet - 24, cx + 5, feet - 19, hair);
  b.rect(cx + 1, feet - 19, cx + 3, feet - 17, ink);
}
function shelf(b, x, y, w, h) {
  b.rect(x, y, x + w, y + h, wood[1]);
  b.rect(x, y, x + w, y + 2, wood[3]);
  const cols = [maroon, blue, green, gold, teal];
  for (let r = 0; r < 3; r++)
    for (let i = 0; i < w / 4 - 1; i++)
      b.rect(x + 2 + i * 4, y + 4 + r * (h / 3),
             x + 5 + i * 4, y + 4 + r * (h / 3) + h / 3 - 3,
             cols[(i + r) % cols.length]);
}
function desk(b, x, y) {
  b.rect(x, y, x + 26, y + 4, wood[3]);
  b.rect(x + 2, y + 4, x + 5, y + 14, wood[1]);
  b.rect(x + 21, y + 4, x + 24, y + 14, wood[1]);
  b.rect(x + 6, y - 6, x + 15, y, white);
  b.rect(x + 18, y - 8, x + 22, y, gold);
}
const b = new P.Buf(W, H);
P.sky(b, { y0: 0, y1: 100, cols: [...sky].reverse() });
for (let i = 0; i < 40; i++)
  b.pset((i * 37) % W, (i * 23) % 26, white);
// badan bangunan cutaway: dinding utara, dua lantai
b.rect(14, 18, 154, 100, wall[2]);
b.rect(14, 18, 154, 24, wall[3]);
b.rect(14, 18, 20, 100, wall[1]);
b.rect(148, 18, 154, 100, wall[1]);
// jendela utara dua baris
for (const wy of [28, 66])
  for (let i = 0; i < 5; i++) {
    const x = 30 + i * 24;
    b.rect(x, wy, x + 12, wy + 14, [140, 205, 240]);
    b.rect(x, wy, x + 12, wy + 3, white);
    b.rect(x + 5, wy, x + 7, wy + 14, wall[1]);
  }
// pelat lantai dua + lantai bawah kayu checker hangat
for (let x = 20; x < 148; x += 8) {
  b.rect(x, 56, x + 8, 62, (x / 8) % 2 ? wood[3] : wood[2]);
  b.rect(x, 94, x + 8, 100, (x / 8) % 2 ? wood[2] : wood[1]);
}
b.rect(14, 56, 154, 58, wood[0]);
// tangga barat-laut: undakan naik ke kiri-atas, tepi emas
for (let k = 0; k < 7; k++) {
  const x = 24 + k * 6;
  b.rect(x, 58 + k * 5, x + 7, 94, wood[1 + (k % 2)]);
  b.rect(x, 56 + k * 5, x + 7, 59 + k * 5, k === 0 ? gold : wood[4]);
}
// railing tangga
b.line(24, 48, 66, 84, wood[0]); b.line(24, 47, 66, 83, wood[3]);
for (let k = 0; k < 5; k++)
  b.rect(27 + k * 9, 52 + k * 8, 29 + k * 9, 62 + k * 8, wood[0]);
// partisi lantai atas + celah pintu
b.rect(92, 24, 96, 44, wall[1]);
b.rect(92, 50, 96, 56, wall[1]);
// perabot atas: perpustakaan barat, kantor timur
shelf(b, 70, 30, 20, 26);
desk(b, 112, 42);
b.rect(134, 34, 146, 56, wood[1]); // lemari arsip
for (let r = 0; r < 3; r++)
  b.rect(137, 38 + r * 7, 143, 41 + r * 7, gold);
// perabot bawah: meja aula + karpet + keset keluar
desk(b, 84, 80);
b.rect(104, 90, 138, 96, blue);
b.rect(108, 91, 134, 95, P.mix(blue, white, 0.25));
b.rect(76, 92, 90, 100, maroon);
b.rect(78, 93, 88, 96, gold);
// orang: penghuni atas di kantor, hero di tangga, penghuni bawah
person(b, 124, 56, teal, ink);
person(b, 45, 74, blue, ink);
person(b, 112, 94, maroon, [70, 44, 30]);
// label
P.text(b, 100, 8, "LANTAI 2", gold, 1);
P.text(b, 24, 104, "TANGGA NAIK", gold, 1);
P.text(b, 112, 104, "KELUAR", white, 1);
P.save(b.scaled(4), __dirname + "/interior-lantai-dua.png");
console.log("interior-lantai-dua.png", W * 4, H * 4,
            "colors", P.colorCount(b).length);
