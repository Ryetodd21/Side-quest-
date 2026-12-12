// Preview perahu v2 Codixel: jukung cadik ganda pesisir
// Gorontalo. Ramp hue-shift (gelap ke biru, terang ke kuning),
// selective outline dari ramp sendiri, rim light kiri-atas,
// dither hanya strip pertemuan band/busa. Siluet dulu:
// haluan melengkung naik, lambung dalam, layar lateen miring.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");

// ramp hue-shift per bahan (P.hueRamp: dark->cool, light->warm)
const TEAL = P.hueRamp(6, { hue: 178, shift: 46, sat: 0.62, light: [0.14, 0.62] });
const WOOD = P.hueRamp(6, { hue: 30, shift: 40, sat: 0.55, light: [0.16, 0.66] });
const SAIL = P.hueRamp(6, { hue: 42, shift: 34, sat: 0.34, light: [0.52, 0.94] });
const SEA = P.hueRamp(6, { hue: 205, shift: 42, sat: 0.66, light: [0.16, 0.66] });
const RED = P.hueRamp(5, { hue: 6, shift: 36, sat: 0.68, light: [0.2, 0.68] });
const BAM = P.hueRamp(5, { hue: 46, shift: 38, sat: 0.5, light: [0.3, 0.78] });
const SKY = P.hueRamp(5, { hue: 205, shift: 30, sat: 0.42, light: [0.55, 0.92] });
const INK = [34, 38, 52], FOAM = [238, 250, 252], GOLD = [242, 196, 84];
const SKIN = [238, 184, 138], HAIR = [42, 36, 48];
const R = (b, x, y, w, h, c) => b.rect(x, y, x + w, y + h, c);
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));

// karakter kecil duduk: kepala, rambut, badan berplane, kaki
function person(b, x, y, top, topD, skirt) {
  R(b, x, y - 15, 8, 8, SKIN);                 // wajah
  R(b, x, y - 15, 8, 3, HAIR);                 // rambut atas
  R(b, x, y - 12, 2, 5, HAIR);                 // rambut samping
  b.pset(x + 5, y - 10, INK); b.pset(x + 2, y - 10, INK); // mata
  b.pset(x + 3, y - 7, [190, 110, 95]);        // mulut
  R(b, x - 1, y - 7, 10, 7, top);              // badan
  R(b, x - 1, y - 7, 3, 7, topD);              // plane bayangan
  R(b, x + 7, y - 6, 3, 5, topD);              // lengan
  if (skirt) { R(b, x - 2, y - 1, 12, 3, topD); }
  else { R(b, x, y, 4, 3, topD); R(b, x + 5, y, 4, 3, topD); }
}

// lambung samping: x..x+118, y = garis air. Haluan kanan naik.
function hullSide(b, x, y) {
  const L = 118;
  for (let i = 0; i < L; i++) {
    const t = i / (L - 1);                     // 0 buritan, 1 haluan
    // garis sheer: naik di kedua ujung, haluan lebih tinggi
    const sheer = y - 13 - Math.round(9 * Math.pow(Math.abs(t - 0.46) * 2, 2.4))
      - (t > 0.9 ? Math.round((t - 0.9) * 60) : 0);
    // kedalaman: dalam di tengah, runcing di ujung
    const depth = Math.round(15 * Math.sin(Math.PI * clamp(t, 0.02, 0.98)) ** 0.62);
    for (let j = 0; j < depth; j++) {
      const v = j / Math.max(1, depth - 1);    // 0 bibir, 1 lunas
      let c;
      if (j === 0) c = SAIL[4];                // lis krem bibir
      else if (j === 1) c = RED[3];            // garis cat merah
      else if (v > 0.78) c = RED[1];           // bawah garis air merah tua
      else {
        // plank: band horizontal + sambungan vertikal jarang
        const band = Math.floor((j - 2) / 3);
        c = TEAL[clamp(4 - band, 1, 4)];
        if ((i + band * 17) % 29 === 0) c = TEAL[1]; // sambungan papan
        if (j % 3 === 1) c = TEAL[clamp(3 - band, 1, 3)]; // garis plank
      }
      if (t > 0.965 && j < 4) c = GOLD;        // ujung haluan emas
      b.pset(x + i, sheer + j, c);
    }
    // rim light di bibir sisi terang
    if (i % 3 === 0) b.pset(x + i, sheer - 1, TEAL[5]);
  }
  // geladak + bangku + papan nama buritan
  R(b, x + 14, y - 15, 86, 3, WOOD[3]);
  for (let i = 0; i < 86; i += 7) R(b, x + 14 + i, y - 15, 1, 3, WOOD[2]);
  R(b, x + 24, y - 19, 16, 4, WOOD[4]); R(b, x + 24, y - 19, 16, 1, WOOD[2]);
  R(b, x + 72, y - 19, 16, 4, WOOD[4]); R(b, x + 72, y - 19, 16, 1, WOOD[2]);
  R(b, x + 3, y - 24, 15, 6, TEAL[2]);         // papan nama
  R(b, x + 3, y - 24, 15, 1, GOLD);
  for (let i = 0; i < 4; i++) R(b, x + 5 + i * 3, y - 21, 2, 2, SAIL[5]);
}

function boatSide(b, x, y, sailUp) {
  // cadik belakang (jauh, lebih gelap, di belakang lambung)
  b.line(x + 30, y - 14, x + 18, y + 3, WOOD[1]);
  b.line(x + 88, y - 14, x + 76, y + 3, WOOD[1]);
  for (let i = 0; i < 44; i++) {
    const t = i / 43, taper = Math.round(2.4 * Math.sin(Math.PI * t));
    R(b, x + 8 + i, y + 2 - taper, 1, 2 + taper, BAM[2]);
  }
  // layar lateen: tiang miring + boom diagonal + kain berjahitan
  const mx = x + 62, my = y - 16;              // kaki tiang
  const tx = x + 52, ty = y - 80;              // puncak tiang
  if (sailUp) {
    // layar lateen: yard diagonal dari haluan rendah ke puncak
    // buritan, kain segitiga asimetris, leech melengkung keluar
    const ax = x + 96, ay = y - 30;            // ujung yard bawah (haluan)
    const bx = x + 40, by = y - 84;            // puncak yard
    const cx2 = x + 34, cy2 = y - 22;          // sudut bawah buritan
    for (let j = 0; j < 62; j++) {
      const t = j / 61;                        // 0 bawah, 1 atas
      const yy = Math.round(cy2 + (by - cy2) * t);
      // tepi kiri: garis buritan miring; tepi kanan: leech curve
      const left = Math.round(cx2 + (bx - cx2) * t);
      const right = Math.round(ax + (bx - ax) * Math.pow(t, 0.72)
        + Math.sin(t * Math.PI) * 7);          // belly keluar
      if (right <= left) continue;
      for (let i = left; i <= right; i++) {
        const u = (i - left) / (right - left);
        let idx = u < 0.16 ? 2 : u < 0.52 ? 5 : u < 0.8 ? 4 : 3;
        if ((j + Math.round(u * 14)) % 10 === 9) idx = Math.max(1, idx - 1);
        let c = SAIL[idx];
        if (j >= 12 && j < 17) c = RED[Math.max(1, idx - 1)]; // pita merah
        if (j > 40 && j < 47 && u > 0.5 && u < 0.64) c = (j===41||j===46||u<0.52||u>0.62) ? SAIL[2] : SAIL[3]; // tambalan berjahit
        if (j < 3) c = TEAL[2];
        b.pset(i, yy, c);
      }
    }
    b.line(ax, ay, bx, by, WOOD[1]);           // yard
    b.line(ax, ay + 1, bx, by + 1, WOOD[3]);
    b.line(cx2, cy2, ax, ay, WOOD[2]);         // boom bawah
  }
  b.line(mx, my, tx, ty, WOOD[1]);             // tiang
  b.line(mx + 1, my, tx + 1, ty, WOOD[3]);
  // bendera segitiga berkibar
  for (let i = 0; i < 13; i++) {
    const h = Math.max(1, 6 - Math.round(i * 0.45));
    R(b, tx + 1 + i, ty + Math.round(Math.sin(i * 0.7) * 1.4), 1, h,
      i < 4 ? RED[3] : RED[2]);
  }
  // tali-temali
  b.line(tx, ty + 2, x + 112, y - 24, INK);
  for (let i = 0; i < 24; i += 2)
    b.pset(Math.round(tx + (x + 8 - tx) * i / 24),
           Math.round(ty + 2 + (y - 22 - ty) * i / 24), INK);
  hullSide(b, x, y);
  // cadik depan: palang melengkung + pelampung bambu beruas
  for (const px of [x + 30, x + 88]) {
    b.line(px, y - 15, px - 10, y + 5, WOOD[2]);
    b.line(px + 1, y - 15, px - 9, y + 5, WOOD[4]);
    // ikatan tali di ujung palang
    R(b, px - 12, y + 2, 4, 3, RED[2]);
  }
  for (let i = 0; i < 46; i++) {
    const t = i / 45, taper = Math.round(2 * Math.sin(Math.PI * t) ** 0.8);
    const fx = x + 10 + i;
    R(b, fx, y + 7 - taper, 1, 2 + taper, BAM[2]);
    R(b, fx, y + 8 + taper, 1, 1, BAM[1]);     // bayangan bawah pelampung
    if (i % 8 === 4) R(b, fx, y + 7 - taper, 1, 3 + taper, BAM[1]); // ruas
    if (i % 8 === 5) b.pset(fx, y + 6 - taper, BAM[4]);             // rim
  }
  // lentera haluan + keranjang ikan + gulungan tali + dayung
  b.line(x + 104, y - 20, x + 104, y - 30, WOOD[1]);
  R(b, x + 100, y - 37, 9, 8, INK); R(b, x + 101, y - 36, 7, 6, GOLD);
  b.pset(x + 103, y - 34, FOAM); R(b, x + 99, y - 38, 11, 2, RED[2]);
  R(b, x + 44, y - 21, 13, 6, BAM[2]);
  for (let i = 0; i < 13; i += 3) R(b, x + 44 + i, y - 21, 1, 6, BAM[1]);
  R(b, x + 46, y - 23, 4, 2, SEA[4]); R(b, x + 51, y - 23, 4, 2, SEA[3]);
  for (let r = 4; r > 0; r--)                  // gulungan tali
    for (let a = 0; a < 16; a++) {
      const th = a / 16 * Math.PI * 2;
      b.pset(x + 96 + Math.round(Math.cos(th) * r),
             y - 17 + Math.round(Math.sin(th) * r * 0.5), BAM[2]);
    }
  b.line(x + 66, y - 18, x + 84, y - 4, WOOD[3]); // dayung
  R(b, x + 82, y - 7, 6, 4, WOOD[4]);
}

// tampak atas: haluan ke (dx,dy), cadik ganda, layar dari atas
function boatTop(b, cx, cy, dx, dy) {
  const px = -dy, py = dx;
  const put = (along, side, c) =>
    b.pset(cx + dx * along + px * side, cy + dy * along + py * side, c);
  // pelampung cadik dua sisi (di bawah lambung secara visual)
  for (const s of [-1, 1]) {
    for (let i = -17; i <= 17; i++) {
      const t = Math.abs(i) / 17;
      const w = t > 0.82 ? 1 : 2;
      for (let j = 0; j < w; j++)
        put(i, s * (13 + j), (i % 8 === 0) ? BAM[1] : BAM[2]);
      if (t <= 0.82) put(i, s * 12, BAM[3]);   // rim dalam
    }
    // palang cadik + ikatan
    for (const off of [-11, 11]) {
      for (let j = 4; j <= 13; j++) put(off, s * j, WOOD[3]);
      put(off, s * 13, RED[2]); put(off, s * 5, RED[2]);
    }
  }
  // lambung: runcing haluan, buritan sedikit rata, plank + lis
  for (let i = -24; i <= 26; i++) {
    const t = (i + 24) / 50;
    const hw = Math.max(1, Math.round(7.6 * Math.sin(Math.PI * clamp(t, 0.03, 0.97)) ** 0.55));
    for (let j = -hw; j <= hw; j++) {
      let c;
      if (Math.abs(j) === hw) c = i > 20 ? GOLD : TEAL[2];       // lis
      else if (Math.abs(j) >= hw - 2) c = Math.abs(j) === hw - 1 ? RED[3] : TEAL[3];
      else if (Math.abs(j) <= 1) c = WOOD[3];                    // geladak tengah
      else c = (j % 2 === 0) ? WOOD[4] : WOOD[3];                // plank geladak
      if (i === -8 || i === 10) c = WOOD[2];                     // bangku
      put(i, j, c);
    }
  }
  // layar dari atas: garis kain miring + tiang + bendera
  for (let i = -18; i <= 16; i++) {
    const sway = Math.round(Math.sin((i + 18) / 34 * Math.PI) * 4) - 2;
    put(i, sway - 1, TEAL[1]);                 // bayangan layar di geladak
    put(i, sway, SAIL[5]); put(i, sway + 1, SAIL[3]);
    if (i % 8 === 0) put(i, sway, RED[3]);
  }
  put(4, 0, WOOD[1]); put(4, 1, WOOD[1]); put(5, 0, WOOD[1]);
  put(25, 0, GOLD);                            // lentera haluan
  put(-20, 0, BAM[2]); put(-19, 1, SEA[4]);    // keranjang ikan
}

function seaScene(b, w, h, horizon) {
  for (let y = 0; y < horizon; y++) {
    const t = y / horizon;
    R(b, 0, y, w, 1, SKY[clamp(4 - Math.floor(t * 3), 1, 4)]);
  }
  for (let y = horizon; y < h; y++) {
    const t = (y - horizon) / (h - horizon);
    R(b, 0, y, w, 1, SEA[clamp(4 - Math.floor(t * 3), 1, 4)]);
  }
  for (let x = 0; x < w; x += 2) b.pset(x, horizon, SEA[5]);
  for (let x = 1; x < w; x += 2) b.pset(x, horizon - 1, SKY[2]);
  // kilau gelombang: cluster pendek, bukan garis seragam
  const rng = P.rng(7);
  for (let i = 0; i < 90; i++) {
    const x = Math.floor(rng() * (w - 10));
    const y = horizon + 3 + Math.floor(rng() * (h - horizon - 6));
    const len = 3 + Math.floor(rng() * 6);
    R(b, x, y, len, 1, rng() > 0.75 ? FOAM : SEA[5]);
  }
}

const scenes = {};
{ // samping di air: layar naik, dua karakter, wake
  const b = new P.Buf(176, 116);
  seaScene(b, 176, 116, 52);
  // pulau + kelapa latar (haze: kontras rendah)
  R(b, 2, 48, 34, 5, [226, 205, 160]);
  b.line(16, 48, 21, 30, WOOD[2]);
  for (let i = 0; i < 6; i++)
    b.line(21, 30, 21 + (i - 2.5) * 7, 25 + Math.abs(i - 2.5) * 2.4,
      [92, 168, 104]);
  // wake V + busa lambung
  for (let i = 0; i < 30; i++) {
    if (i % 2 === 0) {
      R(b, 34 - i, 84 + Math.round(i * 0.42), 3, 1, FOAM);
      R(b, 34 - i, 80 - Math.round(i * 0.16), 2, 1, SEA[5]);
    }
  }
  boatSide(b, 30, 82, true);
  person(b, 62, 66, [52, 96, 178], [36, 66, 128], false);
  person(b, 104, 66, [226, 120, 150], [178, 84, 116], true);
  for (let x = 34; x < 146; x += 4)            // buih garis air
    if ((x / 4) % 2 === 0) R(b, x, 84, 3, 1, FOAM);
  scenes["samping: jukung layar"] = b;
}
{ // atas 4 arah di zoom game + wake
  const b = new P.Buf(176, 116);
  for (let y = 0; y < 116; y++) R(b, 0, y, 176, 1, SEA[y < 58 ? 3 : 2]);
  const rng = P.rng(11);
  for (let i = 0; i < 70; i++)
    R(b, Math.floor(rng() * 168), Math.floor(rng() * 112),
      3 + Math.floor(rng() * 5), 1, SEA[5]);
  boatTop(b, 44, 30, 1, 0); boatTop(b, 132, 30, 0, 1);
  boatTop(b, 44, 86, -1, 0); boatTop(b, 132, 86, 0, -1);
  scenes["atas: 4 arah"] = b;
}
{ // mock zoom game: perahu besar di dermaga, skala karakter pas
  const b = new P.Buf(176, 116);
  seaScene(b, 176, 116, 34);
  // dermaga: dek papan perspektif + tiang pancang + tali tambat
  for (let i = 0; i < 7; i++) R(b, 0, 58 + i * 8, 44 - i * 2, 6, i % 2 ? WOOD[3] : WOOD[4]);
  R(b, 0, 56, 46, 3, WOOD[2]);
  for (const px of [6, 34]) { R(b, px, 60, 5, 44, WOOD[1]); R(b, px, 60, 2, 44, WOOD[3]); }
  b.line(38, 62, 58, 74, INK);                 // tali tambat
  // wake busa menyebar di buritan
  for (let i = 0; i < 26; i += 2) {
    R(b, 52 - i, 92 + Math.round(i * 0.34), 3, 1, FOAM);
    R(b, 52 - i, 86 - Math.round(i * 0.1), 2, 1, SEA[5]);
  }
  boatSide(b, 40, 92, true);
  person(b, 72, 76, [52, 96, 178], [36, 66, 128], false);
  person(b, 114, 76, [226, 120, 150], [178, 84, 116], true);
  for (let x = 44; x < 156; x += 4)
    if ((x / 4) % 2 === 0) R(b, x, 94, 3, 1, FOAM);
  for (let j = -15; j <= 15; j++) for (let i = -15; i <= 15; i++)
    if (i * i + j * j <= 225) b.pset(156 + i, 26 + j, [38, 52, 86]);
  for (let j = -15; j <= 15; j++) for (let i = -15; i <= 15; i++)
    if (i * i + j * j > 196 && i * i + j * j <= 225)
      b.pset(156 + i, 26 + j, GOLD);
  P.text(b, 144, 23, "TURUN", FOAM, 1);
  P.text(b, 6, 6, "ZOOM GAME: NAIK PERAHU", INK, 1);
  scenes["zoom game + dermaga"] = b;
}
const items = Object.entries(scenes).map(([label, buf]) => ({ label, buf: buf.scaled(3) }));
P.save(P.sheet(items, { cols: 3 }), __dirname + "/perahu-v2.png");
console.log("perahu-v2.png", items.length);
