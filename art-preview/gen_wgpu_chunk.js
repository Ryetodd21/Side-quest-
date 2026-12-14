// Preview chunk renderer wgpu + optimasi (Codixel pixel.js):
// grid 7x7 chunk prioritas (emas 3x3 dekat, teal arah pandang
// utara, redup cincin jauh), pohon instanced, bar budget
// upload, cincin sim LOD warga. Palet game: rumput hue-shift,
// langit biru, aksen emas/marun. Dither hanya strip pertemuan.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 320, H = 180;
const un = a => a.map(c => P.unpack(c));
const sky = un(P.hueRamp(4, { hue: 205, sat: 0.48,
  light: [0.55, 0.85] }));
const grass = un(P.hueRamp(4, { hue: 112, sat: 0.55,
  light: [0.24, 0.52] }));
const leaf = un(P.hueRamp(4, { hue: 118, sat: 0.58,
  light: [0.18, 0.50] }));
const gold = [255, 196, 84], cream = [255, 243, 214];
const maroon = [146, 44, 52], ink = [24, 22, 38];
const teal = [28, 160, 170], dirt = [121, 85, 52];

function tree(b, x, y, s) {
  b.rect(x - s, y - 6 * s, x + s, y, dirt);
  b.blob(x, y - 11 * s, 6 * s, leaf[1]);
  b.blob(x - 4 * s, y - 8 * s, 4 * s, leaf[2]);
  b.blob(x + 3 * s, y - 13 * s, 3 * s, leaf[3]);
}
function hero(b, x, y) {
  b.rect(x - 5, y + 8, x + 5, y + 10, grass[0]);
  b.poly([[x - 4, y + 8], [x + 4, y + 8], [x + 2, y],
          [x - 2, y]], [52, 56, 96]);
  b.rect(x - 3, y - 6, x + 3, y + 1, [28, 128, 132]);
  b.rect(x - 2, y - 11, x + 2, y - 6, [242, 196, 150]);
  b.rect(x - 3, y - 13, x + 3, y - 10, ink);
  b.line(x + 3, y - 3, x + 11, y - 9, [225, 232, 240]);
}
function scene() {
  const b = new P.Buf(W, H);
  P.sky(b, { y0: 0, y1: 120, cols: [...sky].reverse() });
  b.rect(0, 120, W, H, [196, 232, 220]);
  // tanah isometrik 7x7 chunk: belah ketupat per chunk,
  // warna = prioritas upload (emas dekat, teal pandang utara)
  const cx = 112, cy = 26, tw = 34, th = 17;
  for (let gy = -3; gy <= 3; gy++)
    for (let gx = -3; gx <= 3; gx++) {
      const x = cx + (gx - gy) * tw / 2;
      const y = cy + (gx + gy + 6) * th / 2;
      const near = Math.abs(gx) <= 1 && Math.abs(gy) <= 1;
      const view = gy < 0 && Math.abs(gx) <= 1;
      const chk = (gx + gy) & 1;
      const top = near ? (chk ? gold : [240, 172, 64])
        : view ? (chk ? teal : [22, 132, 146])
        : grass[chk ? 3 : 2];
      b.poly([[x, y], [x + tw / 2, y + th / 2],
              [x, y + th], [x - tw / 2, y + th / 2]], top);
      b.poly([[x - tw / 2, y + th / 2], [x, y + th],
              [x, y + th + 5], [x - tw / 2, y + th / 2 + 5]],
             dirt);
      b.poly([[x + tw / 2, y + th / 2], [x, y + th],
              [x, y + th + 5], [x + tw / 2, y + th / 2 + 5]],
             [94, 64, 38]);
      // seam chunk: garis tepi belah ketupat
      b.line(x, y, x + tw / 2, y + th / 2, grass[0]);
      b.line(x + tw / 2, y + th / 2, x, y + th, grass[0]);
      b.line(x, y + th, x - tw / 2, y + th / 2, grass[0]);
      b.line(x - tw / 2, y + th / 2, x, y, grass[0]);
      if (((gx * 37 + gy * 91) % 5 + 5) % 5 === 0 && !near)
        tree(b, x + ((gx * 13) % 9) - 4, y + th / 2 + 3, 1);
    }
  hero(b, cx, cy + 6 * th / 2 + 2);
  // panah pandang utara + lead kecepatan timur
  b.line(cx, cy + 40, cx - 26, cy + 6, cream);
  b.poly([[cx - 26, cy + 2], [cx - 20, cy + 12],
          [cx - 32, cy + 12]], cream);
  b.line(cx + 8, cy + 52, cx + 44, cy + 66, maroon);
  b.poly([[cx + 48, cy + 68], [cx + 36, cy + 68],
          [cx + 42, cy + 58]], maroon);
  // panel kanan: budget upload + sim LOD
  b.rect(232, 14, 312, 166, ink);
  P.text(b, 240, 20, "WGPU CHUNK", gold, 1);
  P.text(b, 240, 32, "7X7 GRID", cream, 1);
  P.text(b, 240, 44, "49 DRAW", cream, 1);
  P.text(b, 240, 56, "+POHON INST", teal, 1);
  P.text(b, 240, 72, "UPLOAD/FRAME", gold, 1);
  for (let i = 0; i < 4; i++) {
    b.rect(240, 84 + i * 9, 304, 89 + i * 9, [52, 56, 96]);
    b.rect(240, 84 + i * 9, 240 + [64, 48, 32, 16][i],
           89 + i * 9, i === 0 ? gold : teal);
  }
  P.text(b, 240, 124, "SIM LOD", gold, 1);
  b.ring(258, 148, 14, 3, gold);
  b.ring(258, 148, 9, 3, teal);
  b.blob(258, 148, 4, cream);
  P.text(b, 278, 136, "NEAR 40", cream, 1);
  P.text(b, 278, 146, "MID 64", cream, 1);
  P.text(b, 278, 156, "FAR 95", cream, 1);
  b.rect(8, 158, 224, 172, ink);
  P.text(b, 14, 162, "EMAS 3X3 DEKAT DULU", gold, 1);
  return b;
}
P.save(P.sheet([{ buf: scene(),
  label: "CHUNK WGPU + PRIORITAS + SIM LOD" }],
  { cols: 1, scale: 2 }), __dirname + "/wgpu-chunk.png");
console.log("wgpu-chunk.png ditulis");
