// Preview revisi world + bangunan besar (Codixel pixel.js).
// Satu gaya: ramp hue-shift, band datar, dither strip pertemuan,
// cahaya kiri-atas, siluet terbaca di skala game.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const C = (h, s, l) => P.col(P.hsl(h, s, l));
const sky = [C(205, .58, .78), C(200, .52, .86), C(48, .55, .92)];
const grass = P.hueRamp(6, { hue: 112, sat: .52, light: [.20, .58], shift: 55 });
const rock = P.hueRamp(6, { hue: 238, sat: .14, light: [.18, .68], shift: 48 });
const water = P.hueRamp(6, { hue: 205, sat: .62, light: [.24, .70], shift: 45 });
const sand = P.hueRamp(5, { hue: 43, sat: .48, light: [.38, .78], shift: 40 });
const wood = P.hueRamp(5, { hue: 28, sat: .50, light: [.18, .55], shift: 45 });
const plaster = P.hueRamp(5, { hue: 42, sat: .36, light: [.42, .90], shift: 42 });
const roof = P.hueRamp(5, { hue: 10, sat: .58, light: [.22, .58], shift: 45 });
const teal = P.hueRamp(5, { hue: 166, sat: .56, light: [.20, .62], shift: 45 });
const gold = C(42, .82, .56), ink = C(252, .20, .16), cream = C(47, .52, .93);
function R(b, x, y, w, h, c) {
  b.rect(Math.round(x), Math.round(y), Math.round(x + w),
         Math.round(y + h), c);
}
function skyBuf(w, h) {
  const b = new P.Buf(w, h);
  for (let y = 0; y < h; y++) {
    const t = y / h;
    R(b, 0, y, w, 1, t < .45 ? sky[0] : t < .75 ? sky[1] : sky[2]);
  }
  // awan band datar, terang kiri-atas
  for (const [x, y, ww] of [[18, 14, 42], [150, 10, 56], [286, 18, 44]]) {
    R(b, x, y, ww, 7, cream); R(b, x + 8, y - 5, ww - 18, 6, cream);
    R(b, x + 4, y + 7, ww - 10, 3, C(210, .35, .78));
  }
  return b;
}
function pine(b, x, base, h, dark) {
  R(b, x - 1, base - h * .28, 3, h * .28, wood[1]);
  for (let i = 0; i < 3; i++) {
    const ww = h * (.42 - i * .09), yy = base - h * (.25 + i * .22);
    b.poly([[x - ww, yy], [x + ww, yy], [x, yy - h * .34]],
           dark ? grass[1] : grass[2]);
    b.line(x - ww + 2, yy - 2, x - 2, yy - h * .30, grass[4]);
  }
}
function person(b, x, base, s, top) {
  R(b, x - 2 * s, base - 7 * s, 4 * s, 4 * s, C(28, .55, .68)); // kepala
  R(b, x - 2 * s, base - 8 * s, 5 * s, 2 * s, ink); // rambut/topknot
  R(b, x - 3 * s, base - 3 * s, 6 * s, 4 * s, top); // badan
  R(b, x - 3 * s, base + s, 2 * s, 4 * s, ink);
  R(b, x + s, base + s, 2 * s, 4 * s, ink);
  R(b, x + 3 * s, base - 3 * s, s, 4 * s, C(28, .55, .68));
}
// Profil elevasi: laut-pantai-lembah-sawah-bukit-gunung switchback.
function profile() {
  const b = skyBuf(384, 216);
  const H = x => {
    if (x < 54) return 150 + x * .18;              // dasar laut naik
    if (x < 82) return 160 - (x - 54) * .55;       // pantai
    if (x < 132) return 145 - Math.sin((x - 82) / 50 * Math.PI) * 10; // lembah
    if (x < 190) return 145 - Math.floor((x - 132) / 15) * 7; // teras sawah
    if (x < 252) return 117 - (x - 190) * .55;     // bukit
    return 83 - Math.pow((x - 252) / 132, 1.35) * 48; // gunung
  };
  for (let x = 0; x < 384; x++) {
    const y = Math.round(H(x));
    for (let yy = y; yy < 216; yy++) {
      let c;
      if (x < 58) c = yy < 158 ? water[Math.min(5, 2 + (yy - y) / 18 | 0)] : sand[2];
      else if (x < 86) c = yy < y + 7 ? sand[3] : sand[1];
      else if (x >= 132 && x < 190) c = yy < y + 6 ? ((x / 15 | 0) % 2 ? C(92, .55, .48) : C(48, .62, .55)) : wood[2];
      else if (y < 58) c = yy < y + 8 ? cream : rock[yy < y + 26 ? 3 : 2];
      else if (x > 238) c = yy < y + 7 ? grass[2] : rock[2 + (Math.floor((yy-y)/14)%3)];
      else c = yy < y + 8 ? grass[3] : yy < y + 24 ? wood[2] : rock[2];
      b.pset(x, yy, c);
    }
    // rim terang tepi tanah + dither strip pertemuan
    if (x >= 58) { b.pset(x, y, grass[5]); if ((x + y) % 2) b.pset(x, y + 2, grass[4]); }
  }
  // permukaan laut + buih pantai
  R(b, 0, 156, 62, 4, water[4]);
  for (let x = 48; x < 78; x += 6) R(b, x, 157 + (x % 3), 5, 2, cream);
  // sungai lembah
  for (let x = 94; x < 132; x++) R(b, x, H(x) - 3, 2, 4, water[3]);
  // jalur switchback gunung: zigzag tanah terang + tiang lentera
  const pts = [[238, 91], [286, 82], [258, 68], [314, 57], [286, 43], [344, 32], [366, 24]];
  for (let i = 0; i + 1 < pts.length; i++)
    for (let t = 0; t <= 1; t += .012) {
      const x = pts[i][0] + (pts[i + 1][0] - pts[i][0]) * t;
      const y = pts[i][1] + (pts[i + 1][1] - pts[i][1]) * t;
      R(b, x - 2, y - 1, 5, 3, sand[3]); R(b, x - 2, y + 2, 5, 1, wood[1]);
    }
  for (const [x, y] of pts.slice(1, -1)) {
    R(b, x, y - 10, 2, 10, wood[1]); R(b, x - 2, y - 14, 6, 5, gold);
  }
  // kuil puncak + bendera
  R(b, 356, 8, 18, 12, rock[3]); R(b, 352, 4, 26, 5, roof[2]);
  R(b, 364, -2, 2, 8, wood[1]); b.poly([[366, -2], [378, 1], [366, 4]], C(2, .68, .48));
  person(b, 330, 38, 1, C(222, .62, .42));
  person(b, 270, 70, 1, C(350, .55, .52));
  for (const [x, h] of [[205, 34], [226, 42], [300, 30], [338, 24]])
    pine(b, x, H(x) + 2, h, x > 280);
  // rumah desa besar di lembah (skala orang)
  R(b, 96, 112, 34, 22, plaster[3]); b.poly([[92, 112], [134, 112], [113, 96]], roof[2]);
  R(b, 109, 120, 8, 14, wood[2]); R(b, 99, 117, 7, 8, C(208, .42, .48));
  R(b, 121, 117, 7, 8, C(208, .42, .48)); person(b, 140, 132, 1, teal[2]);
  return b;
}
// Tebing + air terjun + danau + ngarai.
function cliff() {
  const b = skyBuf(256, 192);
  // plateau kiri, muka tebing strata, danau bawah
  for (let x = 0; x < 150; x++) {
    const top = x < 118 ? 48 + Math.sin(x * .05) * 3 : 48 + (x - 118) * 2.4;
    for (let y = Math.round(top); y < 150; y++) {
      const band = Math.floor((y - top) / 13) % 3;
      b.pset(x, y, y < top + 7 ? grass[3] : rock[2 + band]);
    }
    b.pset(x, Math.round(top), grass[5]);
  }
  for (let x = 150; x < 256; x++) {
    const top = 126 - Math.max(0, x - 218) * .8;
    for (let y = Math.round(top); y < 192; y++)
      b.pset(x, y, y < top + 6 ? grass[2] : rock[2]);
  }
  R(b, 118, 146, 112, 30, water[2]); R(b, 118, 146, 112, 5, water[4]);
  for (let x = 126; x < 224; x += 11) R(b, x, 154 + x % 7, 7, 2, water[5]);
  // air terjun dari plateau ke danau
  for (let y = 52; y < 150; y++) {
    const wob = Math.sin(y * .16) * 2;
    R(b, 126 + wob, y, 17, 2, y % 9 < 2 ? water[5] : water[3]);
    R(b, 129 + wob, y, 3, 2, cream);
  }
  for (let i = 0; i < 26; i++) {
    const x = 118 + (i * 37) % 38, y = 142 + (i * 13) % 18;
    R(b, x, y, 4, 2, cream);
  }
  for (const [x, base, h] of [[34, 52, 42], [72, 50, 34], [238, 104, 38]])
    pine(b, x, base, h, false);
  // jalur tebing berundak + orang
  const pts = [[150, 126], [176, 112], [158, 94], [190, 78], [176, 58], [132, 50]];
  for (let i = 0; i + 1 < pts.length; i++)
    b.line(pts[i][0], pts[i][1], pts[i + 1][0], pts[i + 1][1], sand[3]);
  person(b, 184, 82, 1, C(222, .62, .42));
  return b;
}
// Framing kamera: lama tinggi top-down vs baru rendah horizon.
function framing(oldCam) {
  const b = skyBuf(256, 160);
  const horizon = oldCam ? 18 : 58;
  // gunung jauh + desa tengah + hero depan: skala relatif kamera
  b.poly([[0, horizon + 42], [70, horizon - 8], [142, horizon + 42]], rock[3]);
  b.poly([[52, horizon + 8], [70, horizon - 8], [88, horizon + 8]], cream);
  b.poly([[118, horizon + 46], [190, horizon + 2], [256, horizon + 46]], grass[1]);
  R(b, 0, horizon + 40, 256, 160 - horizon - 40, grass[2]);
  for (let y = horizon + 48; y < 160; y += 14)
    R(b, 0, y, 256, 2, grass[3]);
  const hs = oldCam ? .55 : 1.0; // ukuran rumah relatif layar
  const hx = oldCam ? 96 : 78, hy = oldCam ? 58 : 92;
  R(b, hx, hy, 64 * hs, 38 * hs, plaster[3]);
  b.poly([[hx - 6 * hs, hy], [hx + 70 * hs, hy], [hx + 32 * hs, hy - 28 * hs]], roof[2]);
  R(b, hx + 27 * hs, hy + 16 * hs, 11 * hs, 22 * hs, wood[2]);
  R(b, hx + 8 * hs, hy + 12 * hs, 11 * hs, 12 * hs, C(208, .42, .48));
  R(b, hx + 46 * hs, hy + 12 * hs, 11 * hs, 12 * hs, C(208, .42, .48));
  pine(b, oldCam ? 58 : 42, oldCam ? 92 : 132, oldCam ? 38 : 58, false);
  pine(b, oldCam ? 190 : 216, oldCam ? 96 : 136, oldCam ? 34 : 54, true);
  person(b, 128, oldCam ? 118 : 142, oldCam ? 1 : 2, C(222, .62, .42));
  person(b, oldCam ? 142 : 148, oldCam ? 118 : 142, oldCam ? 1 : 2, C(350, .55, .52));
  if (oldCam) { // grid tanah mendominasi = rasa top-down
    for (let x = 0; x < 256; x += 24) R(b, x, horizon + 42, 1, 100, grass[1]);
  }
  return b;
}
// Peta kontur skematik: ridge, lembah, plateau, canyon, summit trail.
function contour() {
  const b = new P.Buf(224, 224);
  const elev = (x, y) => {
    const east = Math.pow(x / 224, 1.5) * .72;
    const ridge = Math.pow(1 - Math.abs(P.fbm(x * .018, y * .018, 3, 7) * 2 - 1), 2) * .34;
    const canyon = Math.exp(-Math.pow((y - (70 + Math.sin(x * .035) * 22)) / 9, 2)) * .30;
    return east + ridge - canyon + P.fbm(x * .03 + 5, y * .03, 2, 3) * .12;
  };
  for (let y = 0; y < 224; y++) for (let x = 0; x < 224; x++) {
    if (y > 190 + Math.sin(x * .05) * 5) { b.pset(x, y, water[2]); continue; }
    const e = elev(x, y), band = Math.floor(e * 9);
    const c = e > .88 ? cream : e > .72 ? rock[3] : e > .56 ? grass[1]
      : e > .40 ? grass[2] : e > .26 ? grass[3] : sand[2];
    b.pset(x, y, Math.abs(e * 9 - band) < .07 ? ink : c); // garis kontur
  }
  // sungai canyon + jalur summit zigzag + desa
  for (let x = 0; x < 224; x++) R(b, x, 70 + Math.sin(x * .035) * 22, 3, 2, water[4]);
  const pts = [[92, 150], [132, 132], [112, 112], [154, 96], [136, 76], [178, 58], [202, 42]];
  for (let i = 0; i + 1 < pts.length; i++)
    b.line(pts[i][0], pts[i][1], pts[i + 1][0], pts[i + 1][1], cream);
  R(b, 198, 36, 9, 9, gold); R(b, 201, 32, 3, 5, roof[2]);
  for (const [x, y] of [[42, 132], [70, 158], [34, 96]]) {
    R(b, x, y, 13, 10, plaster[3]); b.poly([[x - 2, y], [x + 15, y], [x + 6, y - 7]], roof[2]);
  }
  return b;
}
P.save(P.sheet([
  { buf: profile(), label: "PROFIL ELEVASI + SWITCHBACK", scale: 2 },
  { buf: cliff(), label: "TEBING + AIR TERJUN + DANAU", scale: 2 },
  { buf: framing(true), label: "KAMERA LAMA 55 DERAJAT", scale: 2 },
  { buf: framing(false), label: "KAMERA BARU 39 DERAJAT", scale: 2 },
  { buf: contour(), label: "KONTUR RIDGE CANYON SUMMIT", scale: 2 },
], { cols: 2, gap: 12 }), __dirname + "/world-revisi.png");

// ---- Bangunan besar: eksterior skala + interior multi-area ----
function bigHouse() {
  const b = skyBuf(320, 200);
  R(b, 0, 168, 320, 32, grass[2]); R(b, 0, 168, 320, 4, grass[4]);
  // rumah 9x7 m, dinding 3,2 m: fasad lebar, teras penuh
  R(b, 62, 92, 196, 76, plaster[3]); R(b, 62, 92, 18, 76, plaster[4]);
  R(b, 232, 92, 26, 76, plaster[2]);
  b.poly([[48, 94], [272, 94], [160, 34]], roof[2]);
  for (let y = 42; y < 94; y += 8) {
    const hw = (y - 34) / 60 * 112;
    R(b, 160 - hw, y, hw * 2, 2, roof[1]);
  }
  R(b, 154, 28, 12, 8, roof[0]);
  R(b, 58, 160, 204, 10, rock[3]); // fondasi
  // teras atap + pilar
  b.poly([[78, 122], [242, 122], [232, 108], [88, 108]], roof[3]);
  for (const x of [86, 126, 190, 228]) R(b, x, 122, 6, 46, wood[2]);
  R(b, 78, 166, 164, 5, wood[3]);
  // pintu ganda + jendela besar berdaun
  R(b, 146, 126, 28, 42, wood[2]); R(b, 159, 126, 2, 42, wood[0]);
  b.pset(155, 148, gold); b.pset(165, 148, gold);
  for (const x of [78, 106, 196, 224]) {
    R(b, x, 112, 20, 28, C(208, .42, .48)); R(b, x, 112, 20, 5, cream);
    R(b, x + 9, 112, 2, 28, wood[0]); R(b, x - 6, 112, 5, 28, teal[2]);
    R(b, x + 21, 112, 5, 28, teal[2]);
  }
  person(b, 160, 164, 2, C(222, .62, .42));
  person(b, 282, 164, 2, C(350, .55, .52));
  pine(b, 30, 172, 72, false); pine(b, 300, 174, 58, true);
  return b;
}
function bigMosqueCampus() {
  const b = skyBuf(320, 200);
  R(b, 0, 170, 320, 30, grass[2]);
  // masjid 20x14
  R(b, 24, 104, 150, 66, cream); R(b, 24, 104, 14, 66, plaster[4]);
  R(b, 18, 96, 162, 10, teal[2]);
  R(b, 62, 78, 74, 20, cream);
  for (let y = 0; y < 48; y++) {
    const hw = 42 * Math.sin(Math.acos(Math.min(1, y / 48 * 1.12)));
    R(b, 99 - hw, 78 - y, hw * 2, 2, y % 10 < 3 ? teal[3] : teal[2]);
  }
  R(b, 97, 16, 4, 16, gold);
  for (const x of [42, 76, 124]) {
    R(b, x, 120, 18, 34, C(208, .42, .50));
    b.poly([[x, 120], [x + 18, 120], [x + 9, 108]], C(208, .42, .58));
  }
  R(b, 90, 132, 18, 38, teal[2]);
  // menara
  R(b, 184, 62, 20, 108, cream); R(b, 178, 92, 32, 8, teal[2]);
  b.poly([[180, 62], [208, 62], [194, 28]], teal[2]); R(b, 192, 18, 4, 12, gold);
  // kampus landmark kanan belakang
  R(b, 222, 92, 88, 78, plaster[3]); R(b, 216, 82, 100, 12, C(216, .45, .42));
  for (let r = 0; r < 2; r++) for (let c = 0; c < 4; c++)
    R(b, 232 + c * 20, 104 + r * 28, 13, 18, C(208, .42, .52));
  for (const x of [226, 252, 278, 304]) R(b, x, 116, 5, 54, cream);
  person(b, 99, 166, 2, C(222, .62, .42));
  person(b, 266, 166, 2, C(350, .55, .52));
  return b;
}
function interiorPlan() {
  const b = new P.Buf(320, 220);
  R(b, 0, 0, 320, 220, C(36, .30, .30));
  // denah rumah 10x8: dinding, partisi, zona furnitur, sirkulasi
  R(b, 28, 24, 264, 168, C(32, .42, .62)); // lantai kayu
  for (let x = 28; x < 292; x += 16) R(b, x, 24, 2, 168, wood[2]);
  R(b, 28, 24, 264, 10, plaster[3]); R(b, 28, 182, 264, 10, plaster[3]);
  R(b, 28, 24, 10, 168, plaster[3]); R(b, 282, 24, 10, 168, plaster[3]);
  // partisi kamar/dapur dengan celah pintu lebar
  R(b, 176, 24, 8, 66, plaster[2]); R(b, 176, 116, 8, 76, plaster[2]);
  R(b, 184, 104, 108, 8, plaster[2]);
  // ruang keluarga: karpet, sofa, meja
  R(b, 62, 104, 82, 54, C(222, .48, .46)); R(b, 70, 112, 66, 38, C(222, .42, .58));
  R(b, 52, 96, 102, 16, teal[2]); R(b, 88, 126, 34, 18, wood[3]);
  // dapur: counter L + tungku + meja makan
  R(b, 196, 38, 82, 18, wood[2]); R(b, 196, 38, 18, 52, wood[2]);
  R(b, 238, 40, 24, 14, ink); R(b, 244, 43, 5, 5, C(14, .75, .52));
  R(b, 252, 43, 5, 5, C(14, .75, .52));
  R(b, 218, 72, 48, 24, wood[3]);
  for (const [x, y] of [[212, 76], [268, 76], [228, 98], [252, 98]])
    R(b, x, y, 12, 12, teal[2]);
  // kamar: kasur, lemari, meja belajar
  R(b, 202, 126, 62, 42, cream); R(b, 202, 126, 62, 12, C(350, .45, .62));
  R(b, 206, 130, 22, 10, cream); R(b, 196, 172, 54, 14, wood[2]);
  R(b, 262, 126, 18, 44, wood[2]);
  // rak buku + tanaman + keset pintu selatan
  R(b, 44, 38, 72, 14, wood[2]);
  for (let i = 0; i < 8; i++) R(b, 48 + i * 8, 41, 5, 9,
    [C(2, .6, .5), C(222, .55, .5), teal[3], gold][i % 4]);
  R(b, 140, 178, 40, 12, C(350, .55, .48));
  person(b, 104, 146, 1, C(222, .62, .42));
  person(b, 238, 84, 1, C(350, .55, .52));
  return b;
}
function interiorCut() {
  const b = skyBuf(320, 200);
  R(b, 0, 176, 320, 24, grass[2]);
  // cutaway: dinding utara tinggi, samping setengah, selatan rendah
  R(b, 36, 176, 248, 8, wood[3]); // lantai
  for (let x = 36; x < 284; x += 18) R(b, x, 176, 2, 8, wood[1]);
  R(b, 36, 58, 248, 118, plaster[3]); // dinding belakang
  R(b, 36, 58, 248, 10, plaster[4]);
  for (const x of [62, 128, 214]) {
    R(b, x, 78, 34, 48, C(208, .42, .52)); R(b, x, 78, 34, 7, cream);
    R(b, x + 16, 78, 3, 48, wood[0]);
  }
  // partisi + zona: rak, dapur, kamar terlihat sekaligus
  R(b, 176, 92, 8, 84, plaster[2]);
  R(b, 48, 132, 66, 44, wood[2]);
  for (let i = 0; i < 6; i++) R(b, 54 + i * 10, 140, 6, 26,
    [C(2, .6, .5), C(222, .55, .5), teal[3], gold][i % 4]);
  R(b, 122, 148, 46, 28, teal[2]); R(b, 116, 140, 58, 12, teal[3]);
  R(b, 196, 140, 72, 18, wood[2]); R(b, 214, 124, 34, 16, ink);
  R(b, 220, 128, 6, 6, C(14, .75, .52)); R(b, 234, 128, 6, 6, C(14, .75, .52));
  R(b, 202, 160, 66, 16, cream); R(b, 202, 160, 66, 6, C(350, .45, .62));
  // dinding selatan rendah + tiang pintu
  R(b, 36, 158, 104, 18, plaster[2]); R(b, 180, 158, 104, 18, plaster[2]);
  R(b, 140, 132, 6, 44, wood[2]); R(b, 174, 132, 6, 44, wood[2]);
  R(b, 136, 126, 48, 7, wood[2]);
  person(b, 160, 168, 2, C(222, .62, .42));
  person(b, 238, 168, 2, C(350, .55, .52));
  return b;
}
P.save(P.sheet([
  { buf: bigHouse(), label: "RUMAH BESAR 9X7 SKALA ORANG", scale: 2 },
  { buf: bigMosqueCampus(), label: "MASJID 20X14 + KAMPUS", scale: 2 },
  { buf: interiorPlan(), label: "DENAH INTERIOR MULTI-AREA", scale: 2 },
  { buf: interiorCut(), label: "CUTAWAY INTERIOR LUAS", scale: 2 },
], { cols: 2, gap: 12 }), __dirname + "/bangunan-besar.png");
console.log("world-revisi.png + bangunan-besar.png");
