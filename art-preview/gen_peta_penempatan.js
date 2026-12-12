// Preview penempatan Codixel: peta overhead seed default sesudah
// perbaikan jalan/rumput/pohon. Sumber: dump tile PCG (PPM).
// Jalankan:
//   PCG_DUMP=1 cargo test --release --offline pcg_deterministik
//   node art-preview/gen_peta_penempatan.js
// Sheet + label dibuat dengan Codixel core/pixel.js (P.sheet).
const fs = require("fs");
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");

const ppm = fs.readFileSync("/tmp/pcg_map.ppm");
const head = ppm.toString("ascii", 0, 32);
const m = head.match(/^P6\s+(\d+)\s+(\d+)\s+255\s/);
if (!m) throw new Error("PPM tidak dikenal: " + head);
const W = +m[1], H = +m[2], off = m[0].length;
const map = new P.Buf(W, H);
for (let i = 0; i < W * H; i++) {
  map.pset(i % W, (i / W) | 0,
    [ppm[off + i * 3], ppm[off + i * 3 + 1], ppm[off + i * 3 + 2]]);
}
// crop koordinat tile (-500..500) -> piksel peta
function crop(x0, y0, x1, y1) {
  const b = new P.Buf(x1 - x0, y1 - y0);
  for (let y = y0; y < y1; y++)
    for (let x = x0; x < x1; x++)
      b.px[(y - y0) * b.w + (x - x0)] =
        map.px[(y + 500) * W + (x + 500)];
  return b;
}
const zooms = [
  ["peta-hub.png", "HUB KAMPUS", crop(-110, -80, 110, 80)],
  ["peta-desa.png", "DESA", crop(-430, -80, -180, 170)],
  ["peta-sawah.png", "SAWAH SELATAN", crop(-260, 180, 160, 500)],
  ["peta-hutan.png", "HUTAN TIMUR", crop(180, -260, 500, 160)],
];
for (const [file, , b] of zooms)
  P.save(P.resize(b, b.w * 3, b.h * 3, { alpha: 0.01 }),
         __dirname + "/" + file);
const sheet = P.sheet([
  { buf: map, label: "PETA PENUH SEED 20261212", scale: 1 },
  ...zooms.map(([, label, b]) => ({ buf: b, label, scale: 2 })),
], { cols: 2, gap: 10, labelScale: 3, bg: [22, 26, 22] });
P.save(sheet, __dirname + "/peta-penempatan.png");
console.log("peta-penempatan.png", sheet.w + "x" + sheet.h,
            "+ zoom:", zooms.map((z) => z[0]).join(", "));
