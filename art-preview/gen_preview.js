// Preview Codixel Muse N One: karakter/senjata/efek/HUD.
// Aturan Codixel: ramp hue-shift (gelap ke sejuk, terang ke
// hangat), band datar + dither hanya strip pertemuan, selective
// outline dari ramp sendiri, rim light kiri-atas, cleanup piksel
// tunggal, siluet terbaca 1x. Karakter kecil dari kode (skill
// bagian 6: kecil sederhana terbaca, bukan detail imajinasi).
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const OUT = __dirname;

// ramp 5 langkah per hue: [paling gelap .. paling terang]
const R = (hue, sat = 0.62, light = 0.52) =>
  P.hueRamp(5, { hue, sat, shift: 55,
                 light: [Math.max(0.08, light - 0.30),
                         Math.min(0.95, light + 0.30)] });
const SKIN = R(26, 0.62, 0.62);
const INK = P.rgb(34, 28, 44);
const WHITE = P.rgb(250, 248, 240);
const GOLD = R(45, 0.85, 0.55);
const STEEL = R(220, 0.18, 0.72);

// ---- karakter chibi 40x52, jangkar kaki bawah-tengah ----
function person(o) {
  const b = new P.Buf(44, 54);
  const top = R(o.topHue, o.topSat ?? 0.62, o.topLight ?? 0.5);
  const bot = R(o.botHue, o.botSat ?? 0.5, o.botLight ?? 0.42);
  const acc = R(o.accHue, 0.8, 0.55);
  const hair = R(o.hairHue ?? 260, o.hairSat ?? 0.35, o.hairLight ?? 0.22);
  const cx = 22;
  // kaki / rok hakama
  if (o.skirt) {
    b.poly([[cx - 6, 30], [cx + 6, 30], [cx + 11, 50], [cx - 11, 50]], bot[2]);
    b.poly([[cx - 6, 30], [cx - 1, 30], [cx - 4, 50], [cx - 11, 50]], bot[3]);
    for (const dx of [-7, -3, 1, 5]) b.line(cx + dx, 34, cx + dx + 2, 49, bot[1]);
    b.rect(cx - 11, 48, cx + 11, 50, bot[0]); // lis bawah
  } else {
    for (const s of [-1, 1]) {
      b.rect(cx + s * 7 - 3, 34, cx + s * 7 + 3, 50, bot[2]);
      b.rect(cx + s * 7 - 3, 34, cx + s * 7 - 1, 50, bot[3]);
      b.rect(cx + s * 7 - 4, 49, cx + s * 7 + 4, 52, INK); // sepatu
    }
  }
  // badan: trapesium kimono/kemeja, sisi kiri terang (cahaya LT)
  b.poly([[cx - 9, 18], [cx + 9, 18], [cx + 7, 36], [cx - 7, 36]], top[2]);
  b.poly([[cx - 9, 18], [cx - 2, 18], [cx - 3, 36], [cx - 7, 36]], top[3]);
  b.poly([[cx + 5, 18], [cx + 9, 18], [cx + 7, 36], [cx + 4, 36]], top[1]);
  // kerah V + lis
  b.poly([[cx - 5, 18], [cx, 26], [cx - 1, 18]], WHITE);
  b.poly([[cx + 5, 18], [cx, 26], [cx + 1, 18]], acc[2]);
  b.line(cx - 5, 18, cx, 26, acc[1]); b.line(cx + 5, 18, cx, 26, acc[0]);
  // sabuk obi + simpul
  b.rect(cx - 8, 31, cx + 8, 35, acc[2]);
  b.rect(cx - 8, 31, cx + 8, 32, acc[3]);
  b.rect(cx - 2, 30, cx + 3, 36, acc[1]);
  if (o.apron) { b.rect(cx - 6, 24, cx + 6, 42, WHITE);
    b.rect(cx - 6, 24, cx + 6, 26, acc[2]); }
  // lengan: bahu lebar, lengan bawah kulit
  for (const s of [-1, 1]) {
    b.poly([[cx + s * 8, 19], [cx + s * 13, 22], [cx + s * 12, 33],
            [cx + s * 8, 31]], s < 0 ? top[3] : top[1]);
    b.rect(cx + s * 12 - 2, 32, cx + s * 12 + 2, 37, SKIN[2]);
  }
  // kepala besar chibi
  b.rect(cx - 8, 4, cx + 8, 19, SKIN[3]);
  b.rect(cx - 8, 4, cx - 5, 19, SKIN[4]);       // terang kiri
  b.rect(cx + 6, 4, cx + 8, 19, SKIN[2]);       // bayangan kanan
  b.rect(cx - 8, 17, cx + 8, 19, SKIN[2]);      // rahang
  // rambut: poni berlapis + sisi
  b.rect(cx - 9, 1, cx + 9, 7, hair[2]);
  b.rect(cx - 9, 1, cx + 9, 3, hair[3]);
  for (const dx of [-7, -3, 1, 5]) b.poly(
    [[cx + dx, 6], [cx + dx + 3, 6], [cx + dx + 1, 10]], hair[2]);
  b.rect(cx - 10, 4, cx - 8, o.longHair ? 30 : 15, hair[2]);
  b.rect(cx + 8, 4, cx + 10, o.longHair ? 30 : 15, hair[1]);
  if (o.longHair) b.rect(cx - 10, 28, cx + 10, 31, hair[1]);
  // wajah: mata besar iris + kilau, alis, blush dither, mulut
  for (const s of [-1, 1]) {
    b.rect(cx + s * 5 - 2, 11, cx + s * 5 + 2, 16, INK);
    b.rect(cx + s * 5 - 1, 12, cx + s * 5 + 1, 15, R(o.eyeHue ?? 230, 0.7, 0.45)[2]);
    b.pset(cx + s * 5 - 1, 11, WHITE); b.pset(cx + s * 5, 11, WHITE);
    b.line(cx + s * 7, 9, cx + s * 3, 9, hair[0]); // alis
    for (let i = 0; i < 3; i++)
      if ((i % 2) === 0) b.pset(cx + s * 7 - i * s, 16, P.rgb(242, 150, 138));
  }
  b.pset(cx, 15, SKIN[1]);
  b.line(cx - 2, 17, cx + 2, 17, P.rgb(178, 92, 84));
  // identitas kepala
  if (o.hat === "topknot") {
    b.rect(cx - 2, -3, cx + 3, 3, hair[1]); b.rect(cx - 3, -4, cx + 4, -1, hair[2]);
    b.rect(cx - 9, 5, cx + 9, 8, R(0, 0.8, 0.5)[2]); // hachimaki
    b.rect(cx - 9, 5, cx + 9, 6, R(0, 0.8, 0.5)[3]);
    b.pset(cx, 6, WHITE);
    b.line(cx + 9, 7, cx + 14, 13, R(0, 0.8, 0.5)[1]); // ekor
    b.line(cx + 9, 8, cx + 13, 15, R(0, 0.8, 0.5)[0]);
  } else if (o.hat === "bow") {
    for (const s of [-1, 1]) {
      b.poly([[cx, 3], [cx + s * 10, -1 + 1], [cx + s * 11, 7]], R(348, 0.8, 0.52)[2]);
      b.poly([[cx, 3], [cx + s * 10, 0], [cx + s * 6, 4]], R(348, 0.8, 0.52)[3]);
      b.line(cx + s * 8, 6, cx + s * 11, 14, R(348, 0.8, 0.52)[1]);
    }
    b.rect(cx - 2, 1, cx + 3, 6, R(348, 0.8, 0.45)[1]);
  } else if (o.hat === "peci") {
    b.rect(cx - 8, 0, cx + 8, 6, R(240, 0.25, 0.16)[2]);
    b.rect(cx - 8, 0, cx + 8, 2, R(240, 0.25, 0.16)[3]);
    b.rect(cx - 8, 5, cx + 8, 6, GOLD[2]);
  } else if (o.hat === "straw") {
    b.poly([[cx - 15, 7], [cx + 15, 7], [cx + 7, 1], [cx - 7, 1]], R(45, 0.65, 0.6)[2]);
    b.line(cx - 15, 7, cx + 15, 7, R(45, 0.65, 0.6)[0]);
    b.rect(cx - 7, 4, cx + 7, 6, acc[1]);
  } else if (o.hat === "cap") {
    b.rect(cx - 8, 1, cx + 8, 6, acc[2]);
    b.rect(cx - 4, 6, cx + 12, 8, acc[1]); // lidah
  } else if (o.hat === "hijab") {
    b.rect(cx - 10, 0, cx + 10, 8, acc[2]);
    b.rect(cx - 11, 6, cx - 8, 26, acc[2]);
    b.rect(cx + 8, 6, cx + 11, 26, acc[1]);
    b.rect(cx - 11, 24, cx + 11, 27, acc[1]);
    b.rect(cx - 8, 0, cx - 5, 8, acc[3]);
  } else if (o.hat === "sanggul") {
    b.blob(cx, 1, 4, hair[2]);
    b.pset(cx + 4, 0, GOLD[3]);
  }
  if (o.beard) {
    b.poly([[cx - 7, 14], [cx + 7, 14], [cx + 3, 30], [cx - 3, 30]],
           R(230, 0.12, 0.78)[2]);
    b.line(cx, 18, cx, 28, R(230, 0.12, 0.78)[1]);
  }
  if (o.basket) {
    b.poly([[cx + 11, 34], [cx + 20, 34], [cx + 18, 44], [cx + 13, 44]],
           R(35, 0.6, 0.5)[2]);
    for (let i = 0; i < 3; i++) b.line(cx + 12, 37 + i * 3, cx + 19, 37 + i * 3,
                                        R(35, 0.6, 0.5)[0]);
    b.blob(cx + 15, 33, 3, R(110, 0.6, 0.5)[3]);
  }
  if (o.staff) b.line(cx + 14, 8, cx + 16, 50, R(30, 0.55, 0.4)[1]);
  // rim light lalu selective outline dari ramp baju sendiri
  const rim = P.rimLight(b, top);
  return P.selout(rim, top[3], top[0]);
}

function slime(brute) {
  const b = new P.Buf(44, 36);
  const g = brute ? R(300, 0.6, 0.5) : R(125, 0.75, 0.52);
  // badan kubah band datar: terang atas-kiri, gelap bawah
  for (let y = 6; y < 32; y++) {
    const t = (y - 6) / 26;
    const half = Math.round(19 * Math.sqrt(1 - Math.pow(t - 0.55, 2) * 1.15));
    const col = P.band(1 - t, 5, 0, y, 0.18);
    b.rect(22 - half, y, 22 + half, y + 1, g[col]);
  }
  b.blob(14, 12, 4, g[4]); b.pset(12, 10, WHITE); b.pset(13, 10, WHITE);
  for (const s of [-1, 1]) {
    b.rect(22 + s * 8 - 2, 18, 22 + s * 8 + 2, 24, INK);
    b.pset(22 + s * 8 - 1, 19, WHITE);
    if (brute) b.poly([[22 + s * 15, 10], [22 + s * 19, 0], [22 + s * 11, 8]],
                      R(45, 0.4, 0.8)[3]);
  }
  b.line(19, 27, 25, 27, g[0]);
  return P.selout(P.rimLight(b, g), g[3], g[0]);
}

const chars = [
  ["Muse", person({ topHue: 228, botHue: 235, botLight: 0.3, accHue: 0,
                     hat: "topknot", eyeHue: 230 })],
  ["Hana", person({ topHue: 350, topSat: 0.12, topLight: 0.92, botHue: 350,
                    accHue: 350, hat: "bow", skirt: true, longHair: true,
                    hairHue: 15, hairSat: 0.55, hairLight: 0.3, eyeHue: 350 })],
  ["Muse-Merah", person({ topHue: 0, botHue: 350, botLight: 0.3, accHue: 45,
                          hat: "topknot" })],
  ["Hana-Sakura", person({ topHue: 335, topSat: 0.55, topLight: 0.8,
                           botHue: 335, accHue: 350, hat: "bow", skirt: true,
                           longHair: true, hairHue: 15, hairSat: 0.55,
                           hairLight: 0.3 })],
  ["Kakek-Gen", person({ topHue: 160, topSat: 0.35, botHue: 35, accHue: 45,
                         beard: true, staff: true, hairLight: 0.7, hairSat: 0.1 })],
  ["Ibu-Sari", person({ topHue: 280, botHue: 280, accHue: 170, hat: "hijab",
                        skirt: true, basket: true })],
  ["Pak-Bimo", person({ topHue: 95, botHue: 35, accHue: 25, hat: "straw" })],
  ["Petani", person({ topHue: 110, botHue: 35, accHue: 40, hat: "cap" })],
  ["Nelayan", person({ topHue: 205, botHue: 225, accHue: 45, hat: "cap" })],
  ["Guru", person({ topHue: 40, topSat: 0.25, topLight: 0.82, botHue: 240,
                    botLight: 0.32, accHue: 350 })],
  ["Masjid", person({ topHue: 150, topSat: 0.15, topLight: 0.92, botHue: 160,
                      accHue: 160, hat: "peci" })],
  ["Mahasiswa", person({ topHue: 222, botHue: 230, botLight: 0.35, accHue: 45 })],
  ["Pedagang", person({ topHue: 25, botHue: 35, accHue: 350, apron: true })],
  ["Warga", person({ topHue: 190, botHue: 260, accHue: 300, hat: "hijab",
                     skirt: true })],
  ["Escort", person({ topHue: 265, botHue: 240, accHue: 45, hat: "cap" })],
  ["Slime", slime(false)],
  ["Brute", slime(true)],
];
for (const [name, buf] of chars) {
  const cc = P.colorCount(buf);
  const ec = P.edgeCheck(buf);
  console.log(name, buf.w + "x" + buf.h, "warna", cc.length,
              "teratas", (cc[0][1] * 100).toFixed(0) + "%",
              "edge", JSON.stringify(
                { n: ec.nubs.length, s: ec.strips.length, h: ec.holes.length }));
}
P.save(P.sheet(chars.map(([label, buf]) => ({ buf, label })),
               { cols: 6, scale: 4 }), OUT + "/karakter.png");

// ---- senjata ikon 48x48 diagonal ----
function weapon(kind) {
  const b = new P.Buf(48, 48);
  const wood = R(30, 0.55, 0.42), red = R(0, 0.8, 0.5);
  if (kind === 0) { // katana melengkung + hamon + tsuba
    for (let i = 0; i < 30; i++) {
      const x = 12 + i, y = 36 - i - Math.round(Math.sin(i / 30 * 1.4) * 4);
      b.rect(x, y - 1, x + 2, y + 1, STEEL[2]);
      b.pset(x, y - 2, WHITE);
      if (i % 4 === 0) b.pset(x, y, STEEL[1]); // hamon
    }
    b.blob(11, 37, 4, GOLD[2]); b.blob(11, 37, 2, GOLD[3]);
    for (let i = 0; i < 9; i++) {
      b.rect(10 - i, 38 + i, 13 - i, 40 + i, INK);
      if (i % 2 === 0) b.pset(11 - i, 39 + i, red[3]); // lilitan
    }
  } else if (kind === 1) { // tombak daun + rumbai
    b.line(6, 42, 34, 14, wood[2]); b.line(7, 42, 35, 14, wood[1]);
    b.poly([[32, 16], [46, 2], [38, 20]], STEEL[3]);
    b.line(34, 15, 44, 4, WHITE);
    for (let i = 0; i < 4; i++) b.line(30, 18, 27 + i * 2, 25, red[i % 2 + 1]);
    b.blob(30, 18, 2, red[2]);
  } else if (kind === 2) { // busur recurve + panah
    let prev = null;
    for (let i = 0; i <= 16; i++) {
      const a = -1.25 + i * 2.5 / 16;
      const p = [20 + Math.cos(a) * 13, 24 + Math.sin(a) * 21];
      if (prev) { b.line(prev[0], prev[1], p[0], p[1], wood[2]);
                  b.line(prev[0] + 1, prev[1], p[0] + 1, p[1], wood[3]); }
      prev = p;
    }
    b.line(23, 4, 14, 24, WHITE); b.line(14, 24, 23, 44, WHITE);
    b.line(14, 24, 42, 24, wood[3]);
    b.poly([[40, 21], [47, 24], [40, 27]], STEEL[3]);
    b.poly([[14, 24], [9, 20], [11, 24]], red[2]);
    b.poly([[14, 24], [9, 28], [11, 24]], red[1]);
    b.rect(19, 21, 23, 27, red[1]); // grip
  } else { // tongkat + orb faset + lonceng + streamer
    b.line(16, 44, 30, 12, wood[2]); b.line(17, 44, 31, 12, wood[1]);
    const orb = R(275, 0.75, 0.55);
    b.blob(32, 10, 6, orb[2]); b.blob(30, 8, 3, orb[3]);
    b.pset(28, 6, WHITE); b.pset(29, 6, WHITE);
    b.ring(32, 10, 8.5, 1.6, GOLD[2]);
    b.blob(24, 18, 3, GOLD[3]); b.blob(38, 18, 3, GOLD[3]);
    b.poly([[28, 16], [32, 16], [36, 30], [33, 30]], WHITE);
    b.poly([[28, 16], [25, 16], [20, 29], [23, 29]], WHITE);
    b.line(30, 17, 35, 29, red[2]);
  }
  return P.selout(P.rimLight(b, STEEL), STEEL[3], STEEL[0]);
}
const weapons = ["Katana", "Tombak", "Busur", "Tongkat"].map(
  (label, i) => ({ buf: weapon(i), label }));
P.save(P.sheet(weapons, { cols: 4, scale: 5 }), OUT + "/senjata.png");

// ---- efek: frame strip per efek ----
function fx(kind) {
  const frames = [];
  for (let f = 0; f < 4; f++) {
    const b = new P.Buf(56, 44), t = f / 3;
    if (kind === 0) { // slash busur + inti putih + spark
      const cols = [R(200, 0.8, 0.6), R(45, 0.9, 0.6)][0];
      for (let i = 0; i <= 14; i++) {
        const a = -2.2 + (i / 14) * 2.6 * (0.35 + 0.65 * t);
        const x = 14 + Math.cos(a) * 26, y = 24 + Math.sin(a) * 18;
        b.blob(x, y, 3.4 - i * 0.12, cols[2]);
        b.blob(x, y, 1.6, WHITE);
      }
      for (let i = 0; i < 5; i++) b.pset(38 + i * 3, 8 + i * 2, GOLD[3]);
    } else if (kind === 1) { // petir bercabang + cincin
      const cols = R(215, 0.85, 0.65);
      let x = 28;
      for (let y = 2; y < 36; y += 4) {
        const nx = x + ((y * 7) % 9) - 4;
        b.line(x, y, nx, y + 4, cols[3]); b.line(x + 1, y, nx + 1, y + 4, WHITE);
        if (y === 14) b.line(nx, y, nx + 12, y + 8, cols[2]);
        if (y === 22) b.line(nx, y, nx - 11, y + 7, cols[2]);
        x = nx;
      }
      b.ring(28, 38, 6 + t * 14, 2, cols[2], 1, 0.35);
    } else if (kind === 2) { // orb + jejak bintang
      const cols = R(275, 0.8, 0.58);
      const x = 12 + t * 32;
      for (let i = 1; i <= 4; i++) b.blob(x - i * 6, 22 + (i % 2) * 4 - 2,
                                           4 - i * 0.7, cols[1]);
      b.blob(x, 22, 7, cols[2]); b.blob(x - 2, 19, 3.5, cols[4]);
      b.pset(x - 3, 18, WHITE);
      for (const [dx, dy] of [[-10, -10], [8, -8], [4, 11]])
        b.pset(x + dx, 22 + dy, GOLD[3]);
    } else if (kind === 3) { // parry cincin menyusut + !
      const r = 20 - t * 11;
      b.ring(28, 24, r, 3, GOLD[2], 1, 0.8);
      b.ring(28, 24, r * 0.75, 1.6, WHITE, 1, 0.8);
      b.rect(26, 4, 30, 16, GOLD[3]); b.rect(26, 19, 30, 23, GOLD[3]);
    } else if (kind === 4) { // block busur pelat
      const cols = R(45, 0.75, 0.55);
      for (let i = 0; i < 7; i++) {
        const a = -1.1 + i * 2.2 / 6;
        const x = 16 + Math.cos(a) * 22, y = 22 + Math.sin(a) * 17;
        b.rect(x - 3, y - 5, x + 3, y + 5, i % 2 ? cols[2] : cols[3]);
      }
    } else { // dash afterimage + garis kecepatan
      for (let i = 0; i < 3; i++) {
        const x = 10 + i * 12 + t * 8;
        b.rect(x, 14, x + 7, 34, R(205, 0.8, 0.6)[1 + i]);
        b.rect(x + 1, 8, x + 6, 14, SKIN[2]);
      }
      for (let i = 0; i < 4; i++) b.line(2, 12 + i * 7, 16 + t * 10, 12 + i * 7, WHITE);
    }
    frames.push({ buf: b, label: "f" + f });
  }
  return frames;
}
const fxNames = ["Slash", "Petir", "Orb", "Parry", "Block", "Dash"];
const fxItems = [];
fxNames.forEach((n, k) => fx(k).forEach((fr, i) =>
  fxItems.push({ buf: fr.buf, label: i === 0 ? n : "" })));
P.save(P.sheet(fxItems, { cols: 4, scale: 3 }), OUT + "/efek.png");

// ---- HUD/tombol mock 480x270 (skala logis game) ----
function hudMock() {
  const b = new P.Buf(480, 270);
  b.clear(R(110, 0.55, 0.45)[2]); // padang
  for (let i = 0; i < 60; i++) b.pset((i * 37) % 480, (i * 53) % 270,
                                      R(110, 0.55, 0.45)[3]);
  const panel = (x, y, w, h) => {
    b.rect(x, y, x + w, y + h, P.rgb(16, 22, 58));
    b.rect(x, y, x + w, y + 3, P.rgb(38, 58, 128));
    for (const [cx2, cy2] of [[x, y], [x + w - 4, y], [x, y + h - 4],
                              [x + w - 4, y + h - 4]])
      b.rect(cx2, cy2, cx2 + 4, cy2 + 4, GOLD[2]);
    // bingkai pixel ganda
    for (let i = 0; i < w; i++) { b.pset(x + i, y, WHITE); b.pset(x + i, y + h - 1, WHITE); }
    for (let i = 0; i < h; i++) { b.pset(x, y + i, WHITE); b.pset(x + w - 1, y + i, WHITE); }
  };
  panel(6, 6, 178, 52);
  P.text(b, 14, 12, "MUSE", WHITE, 1);
  P.text(b, 118, 12, "HP 8/10", GOLD[3], 1);
  // bar HP bersegmen + hati
  b.rect(14, 26, 16, 32, R(0, 0.85, 0.55)[2]);
  for (let i = 0; i < 10; i++)
    b.rect(20 + i * 11, 26, 29 + i * 11, 32,
           i < 8 ? R(125, 0.8, 0.5)[3] : P.rgb(24, 28, 48));
  for (let i = 0; i < 10; i++)
    b.rect(20 + i * 11, 36, 29 + i * 11, 40,
           i < 7 ? R(195, 0.85, 0.6)[3] : P.rgb(24, 28, 48));
  P.text(b, 14, 46, "KATANA BAHAN 3 IKAN 1 KOIN 42", WHITE, 1);
  // pojok kanan atas: Peta satu ketuk + Pengaturan roda gigi
  // (bab/Kidal/FPS/Tombol/Suara di panel Pengaturan)
  b.rect(352, 6, 402, 27, P.rgb(16, 26, 66));
  P.text(b, 360, 13, "PETA", WHITE, 1);
  b.rect(408, 6, 474, 27, P.rgb(16, 26, 66));
  b.blob(420, 16, 6, GOLD[2]);
  P.text(b, 430, 13, "ATUR", WHITE, 1);
  // switch karakter di bawah panel HP kiri
  b.blob(33, 87, 24, P.rgb(18, 28, 70));
  b.ring(33, 87, 22, 3, R(325, 0.8, 0.6)[3]);
  P.text(b, 33 - P.textWidth("KARAKTER", 1) / 2, 96, "KARAKTER", WHITE, 1);
  // joystick kiri + tombol kanan berikon
  b.ring(62, 208, 40, 3, WHITE, 0.8);
  b.blob(62, 208, 17, R(228, 0.7, 0.5)[2]);
  b.pset(56, 200, WHITE);
  // tanpa GALI (muncul hanya bila pacul/sekop terpasang);
  // TAS menggantikan SENJATA (ganti senjata dari Tas)
  const btns = [["SERANG", 424, 216, 31, 0],
                ["PARRY", 292, 216, 24, 195], ["SKILL", 292, 158, 24, 275],
                ["DASH", 292, 102, 24, 205],
                ["TAS", 424, 152, 24, 45], ["BANTU", 424, 96, 24, 130]];
  for (const [label, x, y, r, hue] of btns) {
    b.blob(x, y, r, P.rgb(18, 28, 70));
    b.ring(x, y, r - 2, 3, R(hue, 0.8, 0.6)[3]);
    b.ring(x, y, r - 7, 1.4, R(hue, 0.8, 0.6)[1], 0.7);
    P.text(b, x - P.textWidth(label, 1) / 2, y + r - 13, label, WHITE, 1);
  }
  return b;
}
P.save(P.sheet([{ buf: hudMock(), label: "HUD+TOMBOL" }],
               { cols: 1, scale: 2 }), OUT + "/hud.png");
console.log("preview selesai");
