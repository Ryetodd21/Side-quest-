// Preview role pedang Souls + lokomosi prosedural Muse N One
// (Codixel pixel.js): siklus jalan bersendi (siku/lutut,
// counter-yaw dada-pinggul, kain/rambut sekunder), strafe/
// backpedal lock-on, roll pendek, lompat/mendarat, ayun lebar
// 1T, tusuk koridor sempit, dua tangan tameng punggung,
// guard crouch, guard break tameng terlempar.
// Palet terbatas hue-shift, band datar, tanpa gradien/speckle.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 640, H = 360;
const un = a => a.map(c => P.unpack(c));
const grass = un(P.hueRamp(4, { hue: 112, sat: 0.55, light: [0.24, 0.52] }));
const cream = [255, 243, 214], gold = [255, 196, 84];
const maroon = [146, 44, 52], ink = [24, 22, 38];
const teal = [28, 128, 132], tealD = [18, 88, 96];
const skin = [242, 196, 150], steel = [225, 232, 240];
const navy = [52, 56, 96], purple = [96, 72, 160];

// figur samping bersendi: hip/chest/head counter, siku+lutut
// menekuk, ekor obi + rambut tertinggal fase (cloth/hair).
function hero(b, x, y, o) {
  const ph = o.ph || 0, amp = o.amp ?? 1;
  const bob = Math.abs(Math.sin(ph * 2)) * -3 * amp + (o.crouch || 0);
  const hip = [x, y - 34 + bob];
  const chest = [x + (o.lean || 0) + (o.side || 0) * 5
                 + Math.sin(ph) * -2 * amp,
                 y - 58 + bob];
  const head = [chest[0] + (o.lean || 0) * 0.4, y - 74 + bob];
  b.rect(x - 20, y + 2, x + 20, y + 5, grass[0]); // bayangan
  // kaki dua segmen: paha -> lutut depan -> betis -> kaki
  for (const s of [1, -1]) {
    const sw = Math.sin(ph + (s > 0 ? 0 : Math.PI)) * 16 * amp
      * (o.dot ?? 1);
    const lift = Math.max(0, Math.cos(ph + (s > 0 ? 0 : Math.PI)))
      * 6 * amp;
    // strafe dot=0: ayun depan nol, kaki melebar menyamping
    const foot = [x + sw + (o.foot || 0) * s
                  + s * (o.side || 0) * 7, y - lift];
    const knee = [(hip[0] + foot[0]) / 2 + 7, (hip[1] + foot[1]) / 2];
    const col = s > 0 ? navy : [38, 42, 76];
    b.line(hip[0], hip[1], knee[0], knee[1], col);
    b.line(hip[0] + 2, hip[1], knee[0] + 2, knee[1], col);
    b.line(knee[0], knee[1], foot[0], foot[1], col);
    b.line(knee[0] + 2, knee[1], foot[0] + 2, foot[1], col);
    b.blob(knee[0], knee[1], 3, col);
    b.rect(foot[0] - 2, foot[1] - 3, foot[0] + 7, foot[1], maroon);
  }
  // ekor obi sekunder tertinggal fase
  const cloth = Math.sin(ph - 0.6) * 6 * amp - (o.lean || 0);
  b.line(hip[0] - 6, hip[1] - 8, hip[0] - 14 + cloth, hip[1] + 12, maroon);
  b.line(hip[0] - 2, hip[1] - 8, hip[0] - 8 + cloth, hip[1] + 14, gold);
  // torso dua segmen pinggul -> dada
  b.poly([[hip[0] - 10, hip[1] + 4], [hip[0] + 10, hip[1] + 4],
          [chest[0] + 11, chest[1]], [chest[0] - 11, chest[1]]], teal);
  b.poly([[hip[0] - 10, hip[1] + 4], [hip[0] - 2, hip[1] + 4],
          [chest[0] - 4, chest[1]], [chest[0] - 11, chest[1]]], tealD);
  b.rect(hip[0] - 11, hip[1] - 10, hip[0] + 11, hip[1] - 3, maroon);
  // tameng punggung dua tangan
  if (o.two) {
    b.poly([[chest[0] - 20, chest[1] - 4], [chest[0] - 8, chest[1] - 8],
            [chest[0] - 8, chest[1] + 26], [chest[0] - 20, chest[1] + 22]],
           purple);
    b.blob(chest[0] - 14, chest[1] + 9, 4, gold);
  }
  // lengan bersendi ke titik tangan yang diberikan
  const arm = (hand, col, sgn) => {
    const sh = [chest[0] + sgn * 4, chest[1] + 4];
    const elb = [(sh[0] + hand[0]) / 2 + sgn * 3,
                 (sh[1] + hand[1]) / 2 + 9];
    b.line(sh[0], sh[1], elb[0], elb[1], col);
    b.line(sh[0] + 2, sh[1], elb[0] + 2, elb[1], col);
    b.blob(elb[0], elb[1], 3, col);
    b.line(elb[0], elb[1], hand[0], hand[1], col);
    b.blob(hand[0], hand[1], 4, skin);
    return hand;
  };
  const swingArm = Math.sin(ph) * 12 * amp * (o.dot ?? 1);
  const rHand = o.r || [chest[0] + 16 - swingArm, chest[1] + 24];
  const lHand = o.l || [chest[0] - 14 + swingArm, chest[1] + 24];
  arm(lHand, tealD, -1);
  arm(rHand, teal, 1);
  // pedang dari tangan kanan
  if (o.blade) {
    const [bx, by] = o.blade;
    b.line(rHand[0], rHand[1], bx, by, steel);
    b.line(rHand[0], rHand[1] + 2, bx, by + 2, [160, 175, 195]);
    b.rect(rHand[0] - 3, rHand[1] - 3, rHand[0] + 3, rHand[1] + 3, gold);
  }
  // tameng tangan kiri / terlempar guard break
  if (o.shield) {
    const [sx, sy] = o.shield;
    b.poly([[sx - 5, sy - 18], [sx + 7, sy - 14], [sx + 7, sy + 16],
            [sx - 5, sy + 20]], purple);
    b.blob(sx + 1, sy, 4, gold);
  }
  // kepala + sanggul + rambut sekunder
  const hair = Math.sin(ph - 0.9) * 4 * amp;
  b.blob(head[0], head[1], 11, skin);
  b.blob(head[0] - 4, head[1] - 7, 8, ink); // rambut atas-belakang
  b.rect(head[0] - 11, head[1] - 4, head[0] - 6, head[1] + 8, ink);
  b.blob(head[0] - 8 + hair, head[1] - 14, 6, ink);
  b.rect(head[0] - 9 + hair, head[1] - 20, head[0] - 6 + hair,
         head[1] - 14, gold);
  b.blob(head[0] + 6, head[1] + 1, 2, ink); // mata
  return { hip, chest, head, rHand, lHand };
}
function panel(b, x, y, w, h, label) {
  b.rect(x, y, x + w, y + h, grass[1]);
  b.rect(x, y + h - 26, x + w, y + h, grass[2]);
  b.rect(x, y, x + w, y + 16, ink);
  P.text(b, x + 6, y + 5, label, gold, 1);
}
const b = new P.Buf(W, H);
b.rect(0, 0, W, H, ink);
P.text(b, 12, 8, "ROLE PEDANG SOULS + LOKOMOSI PROSEDURAL", cream, 1);
// baris 1: siklus jalan 4 fase + strafe/backpedal
const labels1 = ["JALAN 1", "JALAN 2", "JALAN 3", "JALAN 4",
                 "STRAFE LOCK", "BACKPEDAL"];
labels1.forEach((lb, i) => {
  const x = 8 + i * 105, y = 26;
  panel(b, x, y, 100, 118, lb);
  hero(b, x + 50, y + 104, {
    ph: i * Math.PI / 2, amp: 1,
    dot: i === 4 ? 0 : i === 5 ? -1 : 1,
    side: i === 4 ? 1 : 0, lean: i === 5 ? -6 : i === 4 ? 0 : 5,
    blade: [x + 22, y + 44], shield: [x + 72, y + 70],
    r: [x + 40, y + 64], l: [x + 68, y + 70],
  });
});
// baris 2: roll, lompat, mendarat, ayun lebar, tusuk, dua tangan
const row2 = [
  ["ROLL PENDEK", { crouch: 12, lean: 16, amp: 0.4, ph: 1,
    blade: [86, 196], r: [62, 196], l: [30, 188] }],
  ["LOMPAT", { crouch: -8, lean: 8, amp: 0.5, ph: 2,
    blade: [190, 168], r: [168, 182], l: [140, 176] }],
  ["MENDARAT", { crouch: 14, lean: 10, amp: 0.2, ph: 0,
    blade: [292, 200], r: [270, 200], l: [242, 204] }],
  ["AYUN 1T LEBAR", { crouch: 6, lean: 10, amp: 0.3, ph: 0,
    blade: [408, 176], r: [382, 190], l: [338, 202],
    shield: [332, 202] }],
  ["TUSUK KORIDOR", { crouch: 6, lean: 14, amp: 0.3, ph: 0,
    blade: [522, 192], r: [478, 192], l: [438, 204],
    shield: [432, 204] }],
  ["DUA TANGAN 2T", { crouch: 6, lean: 10, amp: 0.3, ph: 0, two: 1,
    blade: [612, 168], r: [578, 186], l: [566, 194] }],
];
row2.forEach(([lb, o], i) => {
  const x = 8 + i * 105, y = 150;
  // koordinat tangan/blade di atas absolut per panel
  panel(b, x, y, 100, 118, lb);
  hero(b, x + 50, y + 104, o);
  if (i === 4) { // garis koridor sempit tusuk
    b.line(x + 58, y + 36, x + 98, y + 36, gold);
    b.line(x + 58, y + 48, x + 98, y + 48, gold);
  }
  if (i === 3) { // busur lebar ayun
    for (let k = 0; k <= 8; k++) {
      const a = -0.9 + k * 0.22;
      b.blob(x + 50 + Math.cos(a) * 42, y + 58 + Math.sin(a) * 34,
             3, steel);
    }
  }
});
// baris 3: guard crouch, parry startup, guard break, stamina
const row3 = [
  ["GUARD", { crouch: 12, lean: 8, amp: 0.15, ph: 0,
    blade: [36, 306], r: [52, 320], l: [76, 316],
    shield: [82, 316] }],
  ["PARRY", { crouch: 8, lean: 4, amp: 0.15, ph: 0,
    blade: [196, 298], r: [172, 314], l: [182, 312],
    shield: [188, 312] }],
  ["G.BREAK", { crouch: 16, lean: -14, amp: 0.1, ph: 0,
    blade: [292, 330], r: [272, 324], l: [226, 318],
    shield: [218, 326] }],
];
row3.forEach(([lb, o], i) => {
  const x = 8 + i * 105, y = 274;
  panel(b, x, y, 100, 80, lb);
  hero(b, x + 50, y + 78, { ...o, crouch: (o.crouch || 0) + 10 });
});
// panel stamina/HUD chip
panel(b, 323, 274, 309, 80, "STAMINA + CHIP 1T/2T");
b.rect(335, 300, 475, 308, ink); b.rect(337, 302, 440, 306, maroon);
b.rect(335, 314, 455, 320, ink); b.rect(337, 316, 410, 318, [72, 180, 92]);
b.rect(410, 316, 440, 318, [255, 110, 90]); // kilat terkuras
P.text(b, 485, 300, "HP", cream, 1);
P.text(b, 485, 313, "ST FLASH", gold, 1);
b.rect(335, 328, 620, 346, ink);
P.text(b, 342, 334, "2T COMBO 3 - TUSUK T - Y PEGANGAN", cream, 1);
P.save(b.scaled(2), __dirname + "/role-pedang.png");
console.log("role-pedang.png ditulis");
