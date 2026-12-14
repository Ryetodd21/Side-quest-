// Preview rebinding + gamepad Muse N One (Codixel pixel.js):
// panel Kontrol dua kolom (baris datar, bingkai emas, satu
// baris capture oranye) + gamepad Xbox pixel + keycap WASD.
// Palet game: panel biru FF, emas, rumput hue-shift.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const W = 384, H = 216;
const un = a => a.map(c => P.unpack(c));
const sky = un(P.hueRamp(4, { hue: 232, sat: 0.42, light: [0.10, 0.30] }));
const gnd = un(P.hueRamp(4, { hue: 125, sat: 0.45, light: [0.16, 0.40] }));
const ink = [18, 16, 30], gold = [232, 182, 76];
const panel = [15, 26, 87], panelTop = [36, 61, 148];
const row = [26, 77, 140], cap = [140, 82, 20], white = [245, 248, 255];
const padBody = [38, 40, 58], padDark = [22, 23, 36];
const btn = { A: [90, 190, 90], B: [220, 70, 60], X: [70, 130, 230],
              Y: [240, 200, 70] };

const b = new P.Buf(W, H);
P.sky(b, { y0: 0, y1: 190, cols: [...sky].reverse() });
b.rect(0, 190, W, H, gnd[1]); b.rect(0, 190, W, 193, gnd[3]);
for (let x = 0; x < W; x += 4) b.rect(x, 188, x + 2, 190, gnd[2]);

// panel Kontrol kiri
b.rect(14, 14, 238, 186, panel);
b.rect(14, 14, 238, 19, panelTop);
b.rect(14, 14, 238, 16, white); b.rect(14, 184, 238, 186, white);
b.rect(14, 14, 16, 186, white); b.rect(236, 14, 238, 186, white);
for (const [cx, cy] of [[14, 14], [231, 14], [14, 179], [231, 179]])
  b.rect(cx, cy, cx + 7, cy + 7, gold);
P.text(b, 26, 24, "KONTROL", white, 2);
P.text(b, 26, 40, "BENTROK : TUKAR - ESC BATAL", gold, 1);
const left = [["ATAS", "W"], ["BAWAH", "S"], ["KIRI", "A"],
  ["KANAN", "D"], ["SPRINT", "SHIFT"], ["SERANG", "F"],
  ["SKILL", "R"], ["SKILL 2", "T"], ["HEAL", "H"],
  ["LOMPAT", "SPACE"], ["PARRY", "L"]];
const right = [["DASH", "I"], ["KONTEKS", "G"], ["BANTU", "E"],
  ["KARAKTER", "C"], ["TAS", "B"], ["PETA", "M"],
  ["ATUR", "P"], ["SUARA", "V"], ["PAKAIAN", "O"],
  ["KAMERA", "HOME"]];
for (const [col, rows] of [left, right].entries()) {
  rows.forEach(([name, key], i) => {
    const x = 24 + col * 108, y = 52 + i * 11;
    const capturing = col === 0 && i === 5; // Serang ditangkap
    b.rect(x, y, x + 100, y + 9, capturing ? cap : row);
    b.rect(x, y, x + 100, y + 1, gold);
    P.text(b, x + 4, y + 2, name, white, 1);
    P.text(b, x + 62, y + 2, capturing ? "..." : key, gold, 1);
    if (capturing) { // bingkai pilihan putih
      b.rect(x - 2, y - 2, x + 102, y - 1, white);
      b.rect(x - 2, y + 10, x + 102, y + 11, white);
    }
  });
}
P.text(b, 24, 176, "RESET BAWAAN", [255, 170, 150], 1);

// gamepad kanan: badan, grip, stik, dpad, ABXY, LB/RB
const gx = 252, gy = 58;
b.rect(gx + 8, gy - 12, gx + 34, gy - 4, padDark); // LB
b.rect(gx + 82, gy - 12, gx + 108, gy - 4, padDark); // RB
P.text(b, gx + 14, gy - 20, "LB", white, 1);
P.text(b, gx + 88, gy - 20, "RB", white, 1);
b.blob(gx + 58, gy + 26, 34, padBody);
b.rect(gx + 16, gy + 2, gx + 100, gy + 50, padBody);
b.poly([[gx + 18, gy + 44], [gx + 34, gy + 44], [gx + 26, gy + 74],
        [gx + 10, gy + 70]], padBody); // grip kiri
b.poly([[gx + 82, gy + 44], [gx + 98, gy + 44], [gx + 106, gy + 70],
        [gx + 90, gy + 74]], padBody); // grip kanan
b.rect(gx + 16, gy + 2, gx + 100, gy + 6, [70, 74, 100]); // rim
function stick(cx, cy, dx, dy) {
  b.blob(cx, cy, 11, padDark);
  b.blob(cx + dx, cy + dy, 8, [90, 94, 120]);
  b.blob(cx + dx - 2, cy + dy - 2, 3, [150, 156, 185]);
}
stick(gx + 36, gy + 22, 3, -3); // stik kiri gerak
stick(gx + 66, gy + 40, -3, 2); // stik kanan kamera
b.rect(gx + 30, gy + 38, gx + 38, gy + 54, padDark); // dpad
b.rect(gx + 24, gy + 44, gx + 44, gy + 50, padDark);
for (const [ch, dx, dy] of [["Y", 88, 10], ["X", 76, 22],
                            ["B", 100, 22], ["A", 88, 34]]) {
  b.blob(gx + dx, gy + dy, 7, btn[ch]);
  P.text(b, gx + dx - 2, gy + dy - 3, ch, ink, 1);
}
P.text(b, gx + 22, gy + 82, "STIK KIRI GERAK", white, 1);
P.text(b, gx + 16, gy + 92, "STIK KANAN KAMERA", white, 1);
P.text(b, gx + 10, gy + 102, "X SERANG - A LOMPAT", gold, 1);
P.text(b, gx + 10, gy + 112, "B DASH - Y KONTEKS", gold, 1);
// keycap WASD kecil di bawah gamepad
for (const [ch, dx, dy] of [["W", 52, 122], ["A", 36, 136],
                            ["S", 52, 136], ["D", 68, 136]]) {
  b.rect(gx + dx, gy + dy, gx + dx + 13, gy + dy + 12, white);
  b.rect(gx + dx, gy + dy + 10, gx + dx + 13, gy + dy + 12,
         [170, 178, 200]);
  P.text(b, gx + dx + 4, gy + dy + 3, ch, ink, 1);
}
P.save(b.scaled(3), __dirname + "/rebinding-gamepad.png");
console.log("rebinding-gamepad.png", W * 3, H * 3);
