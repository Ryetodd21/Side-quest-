// Preview diagram perilaku AI NPC Muse N One (Codixel
// pixel.js): warga separasi/yield/lambai, berteduh badai
// luar ruangan, bandit strafe+mundur, pendamping utility,
// monster flank/token/cari posisi terakhir. Ramp hue-shift,
// band datar, tanpa gradien halus.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 240, H = 150;
const un = a => a.map(c => P.unpack(c));
const grass = un(P.hueRamp(4, { hue: 112, sat: 0.5,
  light: [0.26, 0.52] }));
const dirt = un(P.hueRamp(4, { hue: 36, sat: 0.45,
  light: [0.30, 0.58] }));
const roof = un(P.hueRamp(4, { hue: 8, sat: 0.55,
  light: [0.28, 0.55] }));
const wall = [244, 228, 196], cream = [255, 243, 214];
const ink = [38, 34, 58], gold = [255, 196, 84];
const red = [232, 72, 60], teal = [52, 178, 168];
const blue = [84, 132, 224], pink = [232, 132, 168];
const skin = [238, 190, 150];

function ground(b, storm) {
  b.rect(0, 0, W, H, storm ? [86, 104, 92] : grass[1]);
  b.rect(0, 0, W, 18, storm ? [62, 76, 104] : grass[3]);
  for (let x = 0; x < W; x += 16)
    b.rect(x, 122, x + 8, 126, storm ? [70, 88, 80] : grass[2]);
  b.rect(0, 104, W, 122, dirt[1]); // jalan/plaza tanah
  b.rect(0, 104, W, 107, dirt[3]);
}
function house(b, x, y) {
  b.rect(x, y + 22, x + 62, y + 58, wall);
  b.poly([[x - 6, y + 24], [x + 68, y + 24], [x + 31, y]],
    roof[1]);
  b.rect(x + 24, y + 36, x + 38, y + 58, [96, 58, 36]);
  b.rect(x + 6, y + 32, x + 16, y + 42, gold);
  b.rect(x + 46, y + 32, x + 56, y + 42, gold);
  // emperan/awning titik berteduh di luar pintu
  b.rect(x + 14, y + 58, x + 50, y + 63, roof[2]);
}
function person(b, x, y, top, s = 1, wave = false) {
  const u = s;
  b.rect(x - 3 * u, y - 18 * u, x + 3 * u, y - 12 * u, skin);
  b.rect(x - 3 * u, y - 20 * u, x + 3 * u, y - 17 * u, ink);
  b.rect(x - 4 * u, y - 12 * u, x + 4 * u, y - 2 * u, top);
  b.rect(x - 4 * u, y - 2 * u, x - 1 * u, y + 6 * u, ink);
  b.rect(x + 1 * u, y - 2 * u, x + 4 * u, y + 6 * u, ink);
  if (wave) b.line(x + 4 * u, y - 11 * u, x + 9 * u,
    y - 18 * u, skin);
}
function monster(b, x, y, col, bang) {
  b.blob(x, y - 6, 11, col);
  b.blob(x - 3, y - 10, 5, P.mix(col, cream, 0.35));
  b.rect(x - 5, y - 9, x - 2, y - 6, ink);
  b.rect(x + 3, y - 9, x + 6, y - 6, ink);
  if (bang) { b.rect(x - 1, y - 30, x + 2, y - 21, red);
              b.rect(x - 1, y - 19, x + 2, y - 16, red); }
}
function arrow(b, x0, y0, x1, y1, col) {
  b.line(x0, y0, x1, y1, col);
  const dx = Math.sign(x1 - x0) || 1;
  b.line(x1, y1, x1 - 6 * dx, y1 - 3, col);
  b.line(x1, y1, x1 - 6 * dx, y1 + 3, col);
}
function ring(b, x, y, r, col) {
  for (let a = 0; a < 48; a += 2) {
    const t = a / 48 * Math.PI * 2;
    b.rect(x + Math.cos(t) * r - 1, y + Math.sin(t) * r * 0.45,
      x + Math.cos(t) * r + 2, y + Math.sin(t) * r * 0.45 + 2,
      col);
  }
}
function label(b, x, y, s, col = cream) {
  P.text(b, x, y, s, col, 1);
}

function warga() {
  const b = new P.Buf(W, H); ground(b, false);
  house(b, 150, 18);
  // plaza: warga berjarak (lingkaran separasi), tidak menumpuk
  const pts = [[42, 82], [78, 70], [112, 86], [70, 112]];
  for (const [x, y] of pts) ring(b, x, y, 17, teal);
  person(b, 42, 82, blue); person(b, 78, 70, pink);
  person(b, 112, 86, teal); person(b, 70, 112, gold, 0.8);
  // pemain menghalangi jalur: warga jeda lalu menyamping
  person(b, 150, 104, red);
  person(b, 122, 104, blue);
  arrow(b, 132, 96, 146, 96, ink);
  arrow(b, 126, 112, 144, 122, teal);
  label(b, 118, 84, "JEDA");
  // melambai hanya menghadap pemain
  person(b, 196, 104, pink, 1, true);
  label(b, 176, 84, "SAP A".replace(" ", ""));
  label(b, 8, 8, "SEPARASI + YIELD");
  return b;
}
function berteduh() {
  const b = new P.Buf(W, H); ground(b, true);
  house(b, 26, 26); house(b, 150, 26);
  // hujan badai miring + kilat
  const rng = P.rng(7);
  for (let i = 0; i < 130; i++) {
    const x = rng() * W, y = rng() * 120;
    b.line(x, y, x + 7, y + 13, [196, 214, 240]);
  }
  b.poly([[212, 4], [198, 34], [208, 34], [194, 58],
    [216, 30], [206, 30]], [255, 246, 190]);
  // warga di emperan/plaza edge LUAR ruangan, tetap bisa disapa
  person(b, 52, 96, blue); person(b, 70, 98, pink);
  person(b, 178, 96, teal); person(b, 196, 98, gold, 0.8);
  ring(b, 61, 96, 24, gold); ring(b, 187, 96, 24, gold);
  arrow(b, 112, 116, 136, 116, gold);
  label(b, 92, 130, "BADAI SELESAI - JADWAL");
  label(b, 8, 8, "BERTEDUH LUAR");
  return b;
}
function bandit() {
  const b = new P.Buf(W, H); ground(b, false);
  ring(b, 120, 82, 62, red); // pita strafe jarak menengah
  person(b, 120, 82, blue); // pemain
  person(b, 66, 70, ink); person(b, 176, 66, ink);
  person(b, 120, 122, ink);
  arrow(b, 58, 52, 82, 44, red);
  arrow(b, 184, 48, 162, 42, red);
  arrow(b, 104, 132, 136, 132, red);
  // HP rendah: mundur miring lalu melawan lagi
  arrow(b, 196, 112, 224, 96, gold);
  arrow(b, 224, 124, 198, 122, gold);
  label(b, 150, 136, "MUNDUR-LAWAN");
  label(b, 8, 8, "BANDIT STRAFE SLOT");
  return b;
}
function pendamping() {
  const b = new P.Buf(W, H); ground(b, false);
  house(b, 8, 14);
  person(b, 92, 96, blue);       // pemimpin
  person(b, 58, 116, pink);      // pendamping di pita aman
  monster(b, 178, 72, red, true);   // ancang: prioritas
  monster(b, 150, 118, teal, false); // HP rendah
  b.rect(140, 132, 162, 135, ink);
  b.rect(140, 132, 146, 135, red); // bar HP rendah
  // garis pandang pendamping -> target ancang
  for (let i = 0; i < 12; i++)
    b.rect(66 + i * 9, 108 - i * 3, 70 + i * 9, 110 - i * 3,
      gold);
  // garis terjangan ke pemimpin: pendamping tidak di garisnya
  b.line(172, 80, 98, 92, red);
  b.line(78, 84, 90, 96, red); b.line(90, 84, 78, 96, red);
  ring(b, 58, 116, 20, teal);
  label(b, 8, 8, "UTILITY + LOS + PITA");
  return b;
}
function monsterPanel() {
  const b = new P.Buf(W, H); ground(b, false);
  house(b, 158, 12);
  person(b, 96, 86, blue); // pemain
  // slot flank keliling, hanya 2 ancang bersamaan (token)
  monster(b, 52, 62, teal, true);
  monster(b, 140, 58, pink, true);
  monster(b, 58, 116, gold, false);
  monster(b, 138, 118, blue, false);
  ring(b, 96, 86, 58, ink);
  // satu monster mencari posisi terakhir di balik rumah
  monster(b, 214, 108, [150, 110, 200], false);
  label(b, 198, 76, "CARI", gold);
  arrow(b, 204, 96, 184, 96, gold);
  label(b, 150, 136, "CARI POSISI TERAKHIR");
  label(b, 8, 8, "FLANK SLOT + TOKEN 2");
  return b;
}

const panels = [
  { buf: warga(), label: "WARGA" },
  { buf: berteduh(), label: "BERTEDUH BADAI" },
  { buf: bandit(), label: "BANDIT" },
  { buf: pendamping(), label: "PENDAMPING" },
  { buf: monsterPanel(), label: "MONSTER" },
];
P.save(P.sheet(panels, { cols: 2, scale: 2 }),
  __dirname + "/ai-npc.png");
console.log("ai-npc.png ditulis");
