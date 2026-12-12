// Preview environment Codixel: tile authored 16x16 (peta piksel
// eksplisit, ramp hue-shift, dither hanya strip pertemuan) +
// mock scene desa/sungai/pohon/efek. Peta yang sama diterjemahkan
// ke src/atlas.rs env_map() -- preview = kontrak visualnya.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");

// ramp hue-shift (gelap->terang): bayangan ke biru, terang ke kuning
const R = {
  grn: P.hueRamp(6, { hue: 125, sat: 0.62, light: [0.16, 0.60] }),
  earth: P.hueRamp(5, { hue: 26, sat: 0.52, light: [0.16, 0.60] }),
  water: P.hueRamp(4, { hue: 205, sat: 0.72, light: [0.20, 0.66] }),
  rock: P.hueRamp(4, { hue: 225, sat: 0.1, light: [0.20, 0.66] }),
  wood: P.hueRamp(4, { hue: 28, sat: 0.55, light: [0.14, 0.52] }),
  roof: P.hueRamp(4, { hue: 12, sat: 0.62, light: [0.18, 0.58] }),
  cream: P.hueRamp(3, { hue: 42, sat: 0.28, light: [0.76, 0.93] }),
  fire: P.hueRamp(5, { hue: 22, sat: 0.95, light: [0.20, 0.66] }),
};
const C = {
  ".": null,
  g: R.grn[3], G: R.grn[2], L: R.grn[4], l: R.grn[5], d: R.grn[1], D: R.grn[0],
  e: R.earth[3], E: R.earth[2], b: R.earth[1], B: R.earth[0], s: R.earth[4],
  w: R.water[1], W: R.water[2], f: R.water[3], v: R.water[0],
  r: R.rock[2], R: R.rock[1], h: R.rock[3], k: R.rock[0],
  o: R.wood[2], O: R.wood[1], u: R.wood[3], n: R.wood[0],
  t: R.roof[2], T: R.roof[1], a: R.roof[3], m: R.roof[0],
  c: R.cream[1], p: R.cream[2], q: R.cream[0],
  F: R.fire[3], y: R.fire[4], Y: [255, 240, 180], x: R.fire[1],
  i: [38, 32, 40], z: [232, 182, 76], j: [201, 58, 58],
  P: [240, 120, 170], S: [255, 209, 97],
};
function tile(rows) {
  const b = new P.Buf(16, 16);
  rows.forEach((row, y) => [...row].forEach((ch, x) => {
    if (C[ch]) b.pset(x, y, C[ch]);
  }));
  return b;
}
// --- peta authored (tileable, cluster deliberate, no speckle) ---
const MAPS = {
  rumput: [
    "gggggggggggggggg","ggLLggggggGGgggg","ggLLggggggGGgggg",
    "gggLgggggggggggg","ggggggggLLgggggg","gGGgggggLLgggggg",
    "gGGgggggggggGGgg","ggggggggggggGGgg","ggggLLgggggggggg",
    "gggLLLgggggLLggg","ggggLgggggLLLggg","gggggggggggLgggg",
    "ggGGgggggggggggg","ggGGgggggLLggggg","ggggggggLLLggggg",
    "gggggggggLgggggg"],
  tanah: [
    "eeeeEeeeeeeeeeee","eeEeeeeeeesseeee","eeeeeeeeEeeeeeee",
    "eEeeeeeeeeeeeeEe","eeeeesseeeeEeeee","eeeEeeeeeeeeeeee",
    "eeeeeeeeeeEeeEee","eeEeeeeeeeeeeeee","eeeeeeeeEeeeeese",
    "esseEeeeeeeeeeee","eeeeeeeeeeeeEeee","eeEeeeEeeeeeeeee",
    "eeeeeeeeesseeeee","eEeeeeeeeeeeeEee","eeeeEeeeeeeeeeee",
    "eeeeeeeEeeEeeeee"],
  aspal: [
    "RRRRRRRRRRRRRRRR","RRhRRRRRRRrRRRRR","RRRRRRrRRRRRRRRR",
    "RrRRRRRRRRRRhRRR","RRRRRRRRRRRRRRRR","RRRkkkkRRRRRRRRR",
    "RRRRRRRRRrRRRRRR","RRrRRRRRRRRRRRRR","RRRRRRhRRRRRRRrR",
    "RRRRRRRRRRRRRRRR","RRRRRRRRRRkkkRRR","RRhRRRRRRRRRRRRR",
    "RRRRRrRRRRRRRRRR","RRRRRRRRRRhRRRRR","RrRRRRRRRRRRRRRR",
    "RRRRRRRRrRRRRRRR"],
  plaza: [
    "qqqqqqqqqqqqqqqq","qcccpqcccpqcccpq","qcccpqcccpqcccpq",
    "qcccpqcccpqcccpq","qqqqqqqqqqqqqqqq","qpppcqpppcqpppcq",
    "qpppcqpppcqpppcq","qpppcqpppcqpppcq","qqqqqqqqqqqqqqqq",
    "qcccpqcccpqcccpq","qcccpqcccpqcccpq","qcccpqcccpqcccpq",
    "qqqqqqqqqqqqqqqq","qpppcqpppcqpppcq","qpppcqpppcqpppcq",
    "qpppcqpppcqpppcq"],
  sawah: [
    "LLLLLLLLLLLLLLLL","gLgLgLgLgLgLgLgL","gggggggggggggggg",
    "gwgwgwgwgwgwgwgw","LLLLLLLLLLLLLLLL","gLgLgLgLgLgLgLgL",
    "gggggggggggggggg","wgwgwgwgwgwgwgwg","LLLLLLLLLLLLLLLL",
    "gLgLgLgLgLgLgLgL","gggggggggggggggg","gwgwgwgwgwgwgwgw",
    "LLLLLLLLLLLLLLLL","gLgLgLgLgLgLgLgL","gggggggggggggggg",
    "wgwgwgwgwgwgwgwg"],
  pasir: [
    "ssssssssssssssss","ssessssssessssss","ssssssssssssssss",
    "ssssessssssssess","sessssssssssssss","ssssssesssssssss",
    "ssssssssssesssss","ssesssssssssssss","ssssssssesssssss",
    "sssssssssssssess","sessssesssssssss","ssssssssssssssss",
    "ssssessssssessss","ssssssssssssssss","ssessssssssessss",
    "ssssssssssssssss"],
  batu: [
    "rrrrhrrrrrrrrrrr","rrrhhhrrrrRrrrrr","rrrhrrrrrrRRRrrr",
    "rrrrrrrrrRRrrrrr","rRrrrrrrrrrrrrrr","RRRrrrrhrrrrrrrr",
    "RrrrrrhhhrrrrRrr","rrrrrrhrrrrrRRRr","rrrrrrrrrrrrRrrr",
    "rrhrrrrRrrrrrrrr","rhhhrrRRRrrrrrrr","rrhrrrRrrrrhrrrr",
    "rrrrrrrrrrrrhhhr","rRrrrrrrrrrrhrrr","RRRrrrrRrrrrrrrr",
    "RrrrrrRRRrrrrrrr"],
  tebing: [
    "hhhhhhhhhhhhhhhh","rrrrrrrrrrrrrrrr","rrRrrrrrrRrrrrrr",
    "rrrrRrrrrrrrrRrr","kkkkkkkkkkkkkkkk","hhhhhhhhhhhhhhhh",
    "rrrrrrRrrrrrrrrr","rRrrrrrrrrrRrrrr","rrrrRrrrrrrrrrrr",
    "kkkkkkkkkkkkkkkk","hhhhhhhhhhhhhhhh","rrrrRrrrrrrRrrrr",
    "rrrrrrrrRrrrrrrr","rrRrrrrrrrrrrRrr","kkkkkkkkkkkkkkkk",
    "rrrrrrrrrrrrrrrr"],
  air: [
    "wwwwwwwwwwwwwwww","wwffffwwwwwwwwww","wwwwwwwwwwffffww",
    "wwwwwwwwwwwwwwww","wwwwWWwwwwwwwwww","wwwwwwwwwwwwWWww",
    "wwffffwwwwwwwwww","wwwwwwwwwwwwwwww","wwwwwwwwwwffffww",
    "wwwwWWwwwwwwwwww","wwwwwwwwwwwwwwww","wwffffwwwwwwWWww",
    "wwwwwwwwwwwwwwww","wwwwwwwwffffwwww","wwwwWWwwwwwwwwww",
    "wwwwwwwwwwwwwwww"],
  dinding: [
    "cccccccccccccccc","cccccccccccccccc","ccqccccccccccccc",
    "cccccccccccccccc","ccccccccccccqccc","cccccccccccccccc",
    "cccccccccccccccc","cccccqcccccccccc","cccccccccccccccc",
    "cccccccccccccccc","ccccccccccqccccc","cccccccccccccccc",
    "cqcccccccccccccc","cccccccccccccccc","cccccccccccccccc",
    "qqqqqqqqqqqqqqqq"],
  bata: [
    "ttttttttqTTTTTTT","ttttttttqTTTTTTT","qqqqqqqqqqqqqqqq",
    "TTTqTTTTTTTTqTTT","TTTqTTTTTTTTqTTT","qqqqqqqqqqqqqqqq",
    "ttttttttqTTTTTTT","ttttttttqTTTTTTT","qqqqqqqqqqqqqqqq",
    "TTTqTTTTTTTTqTTT","TTTqTTTTTTTTqTTT","qqqqqqqqqqqqqqqq",
    "ttttttttqTTTTTTT","ttttttttqTTTTTTT","qqqqqqqqqqqqqqqq",
    "TTTqTTTTTTTTqTTT"],
  genting: [
    "aaaaaaaaaaaaaaaa","atttatttatttattt","atttatttatttattt",
    "mmmmmmmmmmmmmmmm","aatt aattaattaatt".replace(/ /g, "a"),
    "aattaattaattaatt","mmmmmmmmmmmmmmmm","atttatttatttattt",
    "atttatttatttattt","mmmmmmmmmmmmmmmm","aattaattaattaatt",
    "aattaattaattaatt","mmmmmmmmmmmmmmmm","atttatttatttattt",
    "atttatttatttattt","mmmmmmmmmmmmmmmm"],
  kayu: [
    "OooouOooouOooouO","OooouOooouOooouO","OououOooouOooouO",
    "OooouOououOooouO","OooouOooouOououO","OooouOooouOooouO",
    "OououOooouOooouO","OooouOooouOooouO","OooouOooouOououO",
    "OooouOououOooouO","OooouOooouOooouO","OououOooouOooouO",
    "OooouOooouOooouO","OooouOooouOououO","OooouOououOooouO",
    "OooouOooouOooouO"],
  api: [
    ".......FF.......","......FyyF......","......FyyFF.....",
    ".....FyyyyF.....",".....FyYYyFF....","....FFyYYyFF....",
    "....FyYYYYyF....","...FFyYYYYyFF...","...FyYYYYYYyF...",
    "..FFyYYYYYYyFF..","..FyYYYYYYYYyF..",".FFyYYYYYYYYyFF.",
    ".FyyYYYYYYYYyF..",".FFyyyyyyyyyyFF.","..FFxxxxxxxxFF..",
    "...xxxxxxxxxx..."],
  daun: [
    "................",".....LL.........","....LLLL...l....",
    "...LLlLLL..lll..","...LLLLLL..lLl..","....LLLL....l...",
    ".....GG.........","..l.............",".lll.....LL.....",
    ".lLl....LLLL....","..l....LLlLLL...",".......LLLL.....",
    "........GG......","................","....P...........",
    "...PPP.........."],
  spanduk: [
    "nnnnnnnnnnnnnnnn","jjjjjjjjjjjjjjjj","jjjjzzzzzzzzjjjj",
    "jjjjjzzzzzzjjjjj","jjjjjjzzzzjjjjjj","jjjjjjjzzjjjjjjj",
    "jjjjjjjjjjjjjjjj","jjjjjjjjjjjjjjjj","pppppppppppppppp",
    "ppppzzzzzzzzpppp","pppppzzzzzzppppp","ppppppzzzzpppppp",
    "pppppppzzppppppp","pppppppppppppppp","pppppppppppppppp",
    "nnnnnnnnnnnnnnnn"],
};
const tiles = Object.entries(MAPS).map(([label, rows]) =>
  ({ buf: tile(rows), label, scale: 6 }));
P.save(P.sheet(tiles, { cols: 4, gap: 8 }),
  __dirname + "/environment.png");

// mock scene: desa + sungai + pohon + api + daun jatuh (4 frame)
function scene(t) {
  const b = new P.Buf(320, 200);
  b.rect(0, 0, 320, 200, R.grn[3]);
  // langit band datar + awan
  P.sky(b, { y0: 0, y1: 70, cols: P.hueRamp(4, { hue: 205, sat: 0.42, light: [0.55, 0.85] }) });
  P.clouds(b, { base: 8, h: 34, seed: 7, amount: 0.5, t: 0, T: 8, cols: R.cream });
  // gunung jauh + tebing
  b.poly([[210, 78], [262, 18], [320, 78]], R.rock[1]);
  b.poly([[246, 40], [262, 18], [278, 40], [268, 34], [262, 42],
          [254, 34]], R.cream[2]);
  // tanah rumput band + petak sawah
  b.rect(0, 78, 320, 200, R.grn[3]);
  for (let i = 0; i < 320; i += 16)
    for (let j = 150; j < 200; j += 16)
      b.sprite(tile(MAPS.sawah), i, j);
  b.rect(0, 78, 320, 82, R.grn[4]);
  // jalan tanah melengkung ke rumah
  for (let x = 0; x < 320; x++) {
    const ry = 128 + Math.round(Math.sin(x / 40) * 5);
    b.rect(x, ry, x + 1, ry + 9, R.earth[3]); }
  // sungai bergerak: band air + garis aliran bergeser per frame
  b.rect(0, 104, 320, 124, R.water[1]);
  for (let x = 0; x < 320; x += 4) {
    const ph = (x + t * 6) % 36;
    if (ph < 12) { const wy = 108 + (x % 12 === 0 ? 6 : 0); b.rect(x, wy, x + 3, wy + 2, R.water[3]); }
    if ((x + t * 4) % 44 < 8) b.rect(x, 116, x + 3, 118, R.water[2]);
  }
  b.rect(0, 102, 320, 104, R.earth[4]); // tepi pasir + buih
  for (let x = 0; x < 320; x += 8)
    if ((x / 8 + t) % 2 === 0) b.rect(x, 104, x + 5, 105, R.cream[2]);
  // rumah: dinding krem authored + genting + jendela menyala
  for (let i = 0; i < 4; i++)
    for (let j = 0; j < 3; j++)
      b.sprite(tile(MAPS.dinding), 36 + i * 16, 62 + j * 16);
  b.poly([[28, 64], [68, 34], [108, 64]], R.roof[2]);
  for (let x = 34; x < 104; x += 8) { const gy = Math.round(58 - Math.abs(x - 68) / 3); b.rect(x, gy, x + 6, gy + 3, R.roof[3]); }
  b.rect(60, 82, 76, 110, R.wood[1]);            // pintu
  b.rect(42, 74, 54, 86, [255, 209, 97]);       // jendela
  b.rect(84, 74, 96, 86, [255, 209, 97]);
  // asap cerobong (band alpha naik + geser angin)
  for (let k = 0; k < 5; k++) {
    const yy = 30 - k * 7 - (t % 2), xx = 92 + k * 3 + t;
    b.blob(xx, yy, 4 + k, R.rock[3]);
  }
  // pohon jati + bambu
  P.branchTree(b, { x: 150, base: 128, trunk: 46, width: 5, depth: 4,
    spread: 0.55, up: 0.2, seed: 3, wind: 0, cols: R.grn, bark: R.wood });
  P.conifer(b, { x: 196, base: 104, h: 62, rx: 20, cols: R.grn, bark: R.wood });
  for (let k = 0; k < 5; k++) {
    const bx = 238 + k * 7, sway = Math.round(Math.sin(t + k) * 2);
    b.rect(bx, 52, bx + 3, 114, [140, 205, 96]);
    for (let y = 56; y < 112; y += 12) b.rect(bx, y, bx + 3, y + 2, [74, 122, 52]);
    b.blob(bx + 1 + sway, 48, 9, R.grn[3]);
  }
  // api unggun: log + api authored 2 frame + bara
  b.rect(122, 140, 144, 145, R.wood[1]);
  b.sprite(tile(MAPS.api), 125, 122 - (t % 2));
  for (let k = 0; k < 6; k++)
    b.pset(126 + ((k * 7 + t * 3) % 16), 134 - ((k * 5 + t * 4) % 14),
      R.fire[4]);
  // daun jatuh: helai berputar turun + drift angin
  for (let k = 0; k < 14; k++) {
    const lx = (k * 47 + t * 9) % 320;
    const ly = 60 + ((k * 29 + t * 11) % 110);
    b.rect(lx, ly, lx + 3, ly + 2, k % 3 ? R.grn[4] : [240, 190, 90]);
  }
  // kunang-kunang petang di semak
  for (let k = 0; k < 8; k++)
    if ((k + t) % 2 === 0)
      b.pset((k * 41 + 20) % 320, 96 + (k * 13) % 40, [255, 240, 160]);
  return b;
}
const frames = [0, 1, 2, 3].map(t =>
  ({ buf: scene(t), label: "frame " + t, scale: 2 }));
P.save(P.sheet(frames, { cols: 2, gap: 8 }),
  __dirname + "/environment-scene.png");
console.log("preview environment + scene tertulis");
