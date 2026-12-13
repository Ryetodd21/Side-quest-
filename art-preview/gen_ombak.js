// Preview ombak Muse N One (Codixel pixel.js): sungai arus
// ke kanan, laut crest menuju pantai, danau riak lembut.
// Band datar hue-shift, dither strip pertemuan, foam putih.
const P = require(process.env.HOME + "/workspace/custom-skills/codixel/core/pixel.js");
const un = a => a.map(c => P.unpack(c));
const sea = un(P.hueRamp(5, { hue: 212, sat: 0.62, light: [0.20, 0.58] }));
const riv = un(P.hueRamp(5, { hue: 198, sat: 0.58, light: [0.24, 0.60] }));
const foam = [240, 250, 252], sand = [238, 214, 150], grass = [86, 168, 74];
const W = 200, H = 120;
function river(t) {
  const b = new P.Buf(W, H);
  b.rect(0, 0, W, H, grass);
  b.rect(0, 34, W, 88, riv[1]); b.rect(0, 34, W, 40, riv[2]);
  b.rect(0, 82, W, 88, riv[0]);
  for (let k = 0; k < 5; k++) { // chevron crest hanyut ke kanan
    const x = ((k * 44 + t * 26) % (W + 30)) - 15;
    for (let s = -1; s <= 1; s += 2)
      b.line(x, 61, x - 12, 61 + s * 16, foam);
    b.line(x - 4, 61, x - 14, 61 - 11, riv[4]);
    b.line(x - 4, 61, x - 14, 61 + 11, riv[4]);
  }
  for (let x = 0; x < W; x += 6) { // buih tepi
    const w = 2 + Math.sin(t * 3 + x * 0.3) * 1.5;
    b.rect(x, 34, x + 4, 34 + w, foam); b.rect(x + 3, 88 - w, x + 7, 88, foam);
  }
  return b;
}
function seaScene(t, night) {
  const b = new P.Buf(W, H);
  const pal = night ? sea.map(c => [c[0] * 0.45, c[1] * 0.5, c[2] * 0.75]) : sea;
  b.rect(0, 0, W, 26, sand); b.rect(0, 20, W, 27, foam);
  for (let y = 26; y < H; y++)
    b.rect(0, y, W, y + 1, pal[Math.min(4, ((y - 26) / 22) | 0) === 0 ? 3 : 4 - Math.min(3, ((y - 26) / 24) | 0)]);
  for (let k = 0; k < 4; k++) { // crest band menuju pantai (ke atas)
    const y = H - ((k * 26 + t * 15) % 100);
    const a = 0.35 + 0.65 * (1 - (y - 26) / 94); // dangkal lebih kuat
    for (let x = 0; x < W; x += 4) {
      const yy = y + Math.sin(x * 0.08 + k * 2) * 2;
      if (((x / 4 + k) % 3) !== 0)
        b.rect(x, yy, x + 4, yy + 2 + a * 2,
          night ? [190, 205, 240] : foam);
    }
  }
  if (night) for (let i = 0; i < 40; i++) // kilau bulan
    b.rect((i * 53 + ((t * 9) | 0)) % W, 30 + (i * 37) % 84, ((i * 53 + ((t * 9) | 0)) % W) + 3, 31 + (i * 37) % 84, [220, 228, 255]);
  return b;
}
function lake(t) {
  const b = new P.Buf(W, H);
  b.rect(0, 0, W, H, grass); b.blob(100, 60, 52, riv[2]); b.blob(100, 60, 46, riv[1]);
  for (let k = 0; k < 3; k++) {
    const r = 8 + ((t * 7 + k * 15) % 42);
    b.ring(100, 60, r, 2, riv[4], 0.8, 0.55);
  }
  return b;
}
const items = [];
for (const t of [0, 1.2, 2.4]) items.push({ buf: river(t), label: "SUNGAI " + t });
for (const t of [0, 1.2, 2.4]) items.push({ buf: seaScene(t, false), label: "LAUT " + t });
items.push({ buf: seaScene(1.2, true), label: "LAUT MALAM" });
for (const t of [0, 2]) items.push({ buf: lake(t), label: "DANAU " + t });
P.save(P.sheet(items, { cols: 3, scale: 2 }), __dirname + "/ombak.png");
console.log("ombak.png");
