// Preview biome Codixel: peta skematik + contoh tanah/flora tiap biome.
// Satu gaya: ramp hue-shift, band datar, dither hanya strip pertemuan.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const rng = P.rng(20261212);
// biome: nama, hue tanah, sat, light, aksen flora
const B = [
  ["PADANG", 105, .52, .42, [240, 200, 80]],
  ["HUTAN JATI", 120, .48, .30, [70, 140, 70]],
  ["SAWAH", 95, .55, .45, [240, 210, 90]],
  ["PUNCAK", 230, .18, .72, [255, 255, 255]],
  ["GUNUNG", 250, .16, .42, [120, 170, 110]],
  ["BAMBU", 130, .55, .38, [150, 220, 120]],
  ["PINUS", 150, .45, .30, [60, 130, 90]],
  ["BUNGA", 100, .58, .46, [245, 120, 180]],
  ["SAVANA", 48, .55, .48, [220, 170, 70]],
  ["TEPI SUNGAI", 100, .45, .40, [90, 190, 220]],
  ["TEPI DANAU", 95, .42, .42, [80, 170, 230]],
  ["PESISIR", 45, .45, .62, [250, 230, 180]],
  ["LAUT", 205, .65, .42, [180, 230, 255]],
  ["MANGROVE", 140, .45, .32, [70, 160, 110]],
  ["DESA", 90, .40, .44, [220, 140, 80]],
  ["KAMPUS", 100, .38, .46, [240, 220, 150]],
];
const R=(b,x,y,w,h,c)=>b.rect(Math.round(x),Math.round(y),Math.round(x+w),Math.round(y+h),c);
function tile(bi, w = 64, h = 48) {
  const [name, hue, sat, light, acc] = B[bi];
  const ramp = P.hueRamp(6, { hue, sat, light: [light-.24, light+.24], shift: 55 });
  const b = new P.Buf(w, h);
  // tanah: band nilai dari fbm halus, dither strip pertemuan saja
  b.field((x, y) => 0.25 + 0.55 * P.fbm(x * .045, y * .045, 3, bi * 7 + 1),
          ramp);
  const dark = ramp[1], mid = ramp[3], lite = ramp[5];
  if (bi === 12) { // laut: band kedalaman + buih strip
    for (let y = 0; y < h; y++) R(b,0, y, w, 1,
      P.band(y / h, 6, 0, y, 1) >= 0 ? ramp[Math.min(5, y * 6 / h | 0)] : mid);
    for (let x = 0; x < w; x += 7) R(b,x, 5 + (x % 3), 4, 1, [235, 250, 255]);
  } else if (bi === 11) { // pesisir: pasir + garis buih
    R(b,0, h - 12, w, 12, P.hueRamp(4, { hue: 205, sat: .6, light: [.45-.2, .45+.2] })[2]);
    for (let x = 0; x < w; x += 6) R(b,x, h - 13, 4, 1, [250, 250, 240]);
  }
  // flora/prop khas per biome, siluet terbaca di 1x
  const tree = (x, base, th, cols, pine) => {
    R(b,x - 1, base - th * .45, 3, th * .45, [105, 72, 45]);
    if (pine) for (let i = 0; i < 3; i++)
      b.poly([[x - 9 + i * 3, base - th * .35 - i * th * .2],
              [x + 9 - i * 3, base - th * .35 - i * th * .2],
              [x, base - th * .62 - i * th * .2]], cols[i % cols.length]);
    else { const r = th * .30;
           R(b,x - r, base - th * .78, r * 2, r * 1.15, cols[3]);
           R(b,x - r * .72, base - th * .95, r * 1.44, r * .8, cols[4]);
           R(b,x - r, base - th * .66, r * .8, r * .5, cols[2]); }
  };
  const grass = (n, col) => { for (let i = 0; i < n; i++) {
    const x = rng() * w | 0, y = 14 + rng() * (h - 16) | 0;
    b.line(x, y, x + (rng() * 3 | 0) - 1, y - 4, col); } };
  if (bi === 1 || bi === 5 || bi === 13) { tree(16, 44, 38, ramp); tree(44, 46, 32, ramp); }
  if (bi === 6 || bi === 4 || bi === 3) { tree(18, 45, 40, ramp, true); tree(46, 46, 30, ramp, true); }
  if (bi === 5 || bi === 13) for (let x = 6; x < w; x += 9) {
    R(b,x, 12, 2, 34, [120, 190, 110]); R(b,x, 20, 2, 1, dark); R(b,x, 30, 2, 1, dark); }
  if (bi === 7) for (let i = 0; i < 46; i++)
    b.pset(rng() * w | 0, 10 + rng() * (h - 12) | 0,
           [[245,120,180],[250,220,90],[240,240,255],[200,130,240]][i % 4]);
  if (bi === 2) for (let y = 16; y < h; y += 8) R(b,0, y, w, 1, lite);
  if (bi === 8) { tree(48, 44, 26, P.hueRamp(5, { hue: 70, sat: .45, light: [.4-.2, .4+.2] })); grass(60, acc); }
  if (bi === 9 || bi === 10) { R(b,0, h - 14, w, 14,
      P.hueRamp(5, { hue: 205, sat: .6, light: [.45-.2, .45+.2] })[2]);
    for (let x = 4; x < w; x += 12) R(b,x, h - 9, 6, 1, [220, 245, 255]); }
  if (bi === 14 || bi === 15) { // rumah/gedung mini + lampu
    R(b,14, 24, 24, 18, [232, 205, 165]); R(b,14, 24, 24, 2, [150,105,65]); b.poly([[10,24],[42,24],[26,12]], [190,80,60]);
    R(b,22, 32, 7, 10, [120, 80, 50]); R(b,46, 18, 2, 24, [90,70,50]);
    R(b,44, 13, 7, 7, [250,220,140]); R(b,45, 14, 5, 5, [255,240,180]); }
  grass(bi === 3 || bi === 12 ? 0 : 30, mid);
  return b;
}
// peta skematik: field elevasi/kelembapan -> biome, laut selatan
function map(w = 192, h = 192) {
  const b = new P.Buf(w, h);
  const cols = B.map(([n, hue, sat, light]) =>
    P.hueRamp(5, { hue, sat, light: [light-.22, light+.22], shift: 50 })[2]);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const elev = Math.pow(x / w, 1.6) * .75 + P.fbm(x * .02, y * .02, 3, 3) * .35;
    const moist = P.fbm(x * .016 + 9, y * .016, 3, 8);
    const temp = P.fbm(x * .013 + 4, y * .013 + 7, 3, 5);
    let bi = 0;
    if (y > h * .8 + Math.sin(x * .05) * 4) bi = 12;
    else if (y > h * .76 + Math.sin(x * .05) * 4) bi = moist > .55 ? 13 : 11;
    else if (elev > .92) bi = 3; else if (elev > .78) bi = 4;
    else if (elev > .62) bi = 6;
    else if (moist > .62) bi = 5; else if (moist > .54) bi = 1;
    else if (temp > .66 && moist < .42) bi = 8;
    else if (P.fbm(x * .03 + 2, y * .03, 2, 11) > .68) bi = 7;
    else if (y > h * .58 && moist > .4) bi = 2;
    b.pset(x, y, cols[bi]);
  }
  // sungai + danau + desa/kampus sebagai titik minat
  for (let y = 0; y < h * .8; y++) R(b,38 + Math.sin(y * .05) * 5, y, 3, 1, cols[12]);
  for(let dy=-11;dy<=11;dy++)for(let dx=-15;dx<=15;dx++)if(dx*dx/225+dy*dy/121<1)b.pset(158+dx,118+dy,cols[12]);
  for (let i = 0; i < 15; i++) {
    const x = 20 + rng() * 130 | 0, y = 16 + rng() * 120 | 0;
    R(b,x-3, y-3, 7, 7, [220,140,80]); R(b,x-4, y-5, 9, 3, [180,80,55]); }
  R(b,90, 86, 13, 11, [240,220,150]); R(b,88, 83, 17, 4, [90,120,200]);
  return b;
}
const items = [{ buf: map(), label: "PETA BIOME", scale: 2 },
  ...B.map((b, i) => ({ buf: tile(i), label: b[0], scale: 3 }))];
P.save(P.sheet(items, { cols: 4, gap: 10 }),
       __dirname + "/biome.png");
console.log("biome.png", B.length, "biome");
