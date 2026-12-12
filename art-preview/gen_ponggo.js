// Preview Codixel boss Ponggo (kuyang Gorontalo): kepala terbang
// berambut panjang + untaian usus bergelombang (stilisasi pita,
// horor pixel terbaca, tidak gore berlebihan). Ramp hue-shift:
// kulit pucat dingin, bayangan ungu, mata amber menyala, usus
// merah muda -> merah tua. Selective outline dari ramp sendiri,
// rim kiri-atas. Tanpa referensi user: siluet kecil-sederhana.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");

const SKIN = P.hueRamp(6, { hue: 28, sat: 0.32, light: [0.42, 0.88] });
const HAIR = P.hueRamp(5, { hue: 265, sat: 0.35, light: [0.05, 0.34] });
const GUT = P.hueRamp(6, { hue: 348, sat: 0.62, light: [0.20, 0.68] });
const EYE = [255, 176, 48];
const DARK = [26, 20, 40];

function ellipse(b, cx, cy, rx, ry, col) {
  for (let y = -ry; y <= ry; y++)
    for (let x = -rx; x <= rx; x++)
      if ((x * x) / (rx * rx) + (y * y) / (ry * ry) <= 1)
        b.pset(cx + x, cy + y, col);
}

// pose: 0 melayang hadap depan, 1 menukik (swoop), 2 jeritan,
// 3 enrage (mata merah, usus menyebar)
function ponggo(pose) {
  const b = new P.Buf(52, 64);
  const cx = 26, cy = pose === 1 ? 20 : 22;
  const tilt = pose === 1 ? 4 : 0;
  // untaian usus: 4-5 pita tebal fase berbeda + lilitan kecil,
  // bukan kisi teratur
  const strands = pose === 3 ? 5 : 4;
  const phase = [0.0, 2.4, 4.1, 1.2, 5.3];
  for (let sIdx = 0; sIdx < strands; sIdx++) {
    const off = (sIdx - (strands - 1) / 2) * 5.6;
    const len = 24 + ((sIdx * 11 + pose * 3) % 10);
    for (let t = 0; t < len; t++) {
      const sway = Math.sin(t * 0.16 + phase[sIdx]) * 2.6
        + (pose === 1 ? -t * 0.38 : 0)
        + (pose === 3 ? off * t * 0.045 : 0);
      const x = Math.round(cx + off + sway);
      const y = cy + 11 + t;
      const col = GUT[Math.min(3, 1 + ((t / 9) | 0))];
      b.pset(x - 1, y, GUT[0]); b.pset(x, y, col);
      b.pset(x + 1, y, col); b.pset(x + 2, y, GUT[3]);
      if (t % 9 === 4) { // lilitan: cincin kecil menyamping
        b.pset(x + 3, y, col); b.pset(x + 3, y + 1, GUT[0]);
        b.pset(x + 2, y + 2, col);
      }
    }
  }
  // rambut panjang: massa gelap dua sisi + atas kepala
  ellipse(b, cx + tilt, cy - 2, 14, 15, HAIR[2]);
  for (let y = 0; y < 26; y++) {
    const wob = Math.round(Math.sin(y * 0.4) * 1.5);
    for (const sgn of [-1, 1]) {
      const x0 = cx + tilt + sgn * (11 + wob);
      for (let k = 0; k < 4; k++)
        b.pset(x0 + sgn * k, cy + y, HAIR[y > 18 ? 1 : 2]);
      b.pset(x0 - sgn, cy + y, HAIR[3]); // rim dalam
    }
  }
  // wajah pucat
  ellipse(b, cx + tilt, cy, 9, 12, SKIN[4]);
  for (let y = 6; y <= 12; y++) { // dagu meruncing
    const half = Math.max(2, 9 - (y - 5));
    for (let x = -half; x <= half; x++)
      if (!b.get(cx + tilt + x, cy + y)) b.pset(cx + tilt + x, cy + y, SKIN[4]);
  }
  ellipse(b, cx + tilt - 3, cy - 4, 6, 7, SKIN[5]); // cahaya kiri-atas
  ellipse(b, cx + tilt + 6, cy + 4, 5, 8, SKIN[3]); // bayangan kanan
  // poni belah tengah
  for (let x = -10; x <= 10; x++) {
    const depth = 8 - Math.abs(x) * 0.45;
    for (let y = 0; y < depth; y++)
      b.pset(cx + tilt + x, cy - 12 + y, HAIR[2]);
  }
  b.pset(cx + tilt, cy - 12, SKIN[4]); b.pset(cx + tilt, cy - 11, SKIN[4]);
  // mata menyala (enrage merah, jeritan membelalak)
  const eyeCol = pose === 3 ? [255, 64, 48] : EYE;
  for (const sgn of [-1, 1]) {
    const ex = cx + tilt + sgn * 5, ey = cy - 1;
    ellipse(b, ex, ey, 2, pose === 2 ? 4 : 3, DARK); // soket almond
    for (let dy = -2; dy <= 2; dy++)
      for (let dx = -1; dx <= 1; dx++) b.pset(ex + dx, ey + dy, eyeCol);
    b.pset(ex, ey, DARK); // pupil
    b.pset(ex - 1, ey - 2, [255, 244, 210]);
    for (let k = 0; k < 5; k++) // alis miring
      b.pset(cx + tilt + sgn * (3 + k), cy - 6 + (pose === 0 ? 0 : k >> 1), HAIR[0]);
  }
  // hidung + mulut
  b.pset(cx + tilt, cy + 3, SKIN[2]); b.pset(cx + tilt, cy + 4, SKIN[2]);
  if (pose === 2) { // jeritan: mulut terbuka lebar
    ellipse(b, cx + tilt, cy + 8, 4, 5, [90, 18, 30]);
    ellipse(b, cx + tilt, cy + 10, 3, 2, GUT[3]);
    for (let k = 0; k < 5; k++) b.pset(cx + tilt - 2 + k, cy + 4, [245, 240, 225]);
  } else if (pose === 3) { // geram bergigi
    for (let x = -4; x <= 4; x++) b.pset(cx + tilt + x, cy + 8, [90, 18, 30]);
    for (let x = -4; x <= 4; x += 2) b.pset(cx + tilt + x, cy + 9, [245, 240, 225]);
  } else {
    for (let x = -3; x <= 3; x++) b.pset(cx + tilt + x, cy + 8, GUT[4]);
  }
  // anting emas kecil (identitas, bukan gore)
  b.pset(cx + tilt - 11, cy + 6, [245, 200, 80]);
  b.pset(cx + tilt - 11, cy + 7, [245, 200, 80]);
  // leher terpotong stilisasi: pita merah di bawah dagu
  for (let x = -5; x <= 5; x++) {
    b.pset(cx + tilt + x, cy + 12, GUT[3]);
    b.pset(cx + tilt + x, cy + 13, GUT[4]);
  }
  return P.selout(P.rimLight(b, SKIN), HAIR[3], HAIR[0]);
}

// skala: siluet hero 1,7 m di samping Ponggo melayang
function scaleScene() {
  const b = new P.Buf(64, 64);
  for (let y = 52; y < 64; y++)
    for (let x = 0; x < 64; x++)
      b.pset(x, y, y === 52 ? [70, 130, 70] : [44, 92, 52]);
  // bulan + bintang
  ellipse(b, 54, 10, 6, 6, [245, 238, 205]);
  ellipse(b, 51, 8, 5, 5, [24, 28, 58]);
  for (const [x, y] of [[6, 8], [16, 5], [30, 12], [44, 20], [10, 24]])
    b.pset(x, y, [230, 235, 255]);
  for (let y = 0; y < 52; y++)
    for (let x = 0; x < 64; x++)
      if (!b.get(x, y)) b.pset(x, y, [24, 28, 58]);
  const p = P.resize(ponggo(0), 36);
  b.sprite(p, 26, 4);
  // hero samurai siluet sederhana
  const hx = 10;
  ellipse(b, hx, 34, 4, 4, [232, 190, 150]);
  for (let y = 38; y < 48; y++)
    for (let x = hx - 4; x <= hx + 4; x++) b.pset(x, y, [52, 84, 160]);
  for (let y = 48; y < 54; y++) {
    for (let x = hx - 4; x <= hx - 1; x++) b.pset(x, y, [40, 44, 70]);
    for (let x = hx + 1; x <= hx + 4; x++) b.pset(x, y, [40, 44, 70]);
  }
  for (let k = 0; k < 12; k++) b.pset(hx + 5 + k, 40 - k, [210, 220, 235]);
  return b;
}

const sheet = P.sheet([
  { buf: ponggo(0), label: "PONGGO MELAYANG" },
  { buf: ponggo(1), label: "MENUKIK" },
  { buf: ponggo(2), label: "JERITAN" },
  { buf: ponggo(3), label: "ENRAGE" },
  { buf: scaleScene(), label: "SKALA MALAM" },
], { cols: 3, scale: 5 });
P.save(sheet, __dirname + "/ponggo.png");
console.log("ponggo.png", sheet.w, sheet.h);
