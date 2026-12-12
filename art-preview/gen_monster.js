// Preview Codixel monster grinding: siluet dulu, ramp hue-shift,
// selective outline dari ramp sendiri, rim kiri-atas (ART.md).
// Tiap monster = keluarga warna biome-nya, terbaca di 1x.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const C = {
  ".": null, i: [34,28,48], w: [245,240,225], y: [245,200,80],
  g: [96,190,84], G: [48,120,62], l: [170,230,130],
  p: [178,96,210], P: [110,52,150],
  n: [150,104,66], N: [96,64,42], t: [196,150,96],
  s: [84,180,110], S: [40,110,74], r: [220,70,60],
  k: [150,156,168], K: [92,98,116], m: [110,190,120],
  o: [240,130,64], O: [180,78,44],
  d: [120,80,110], D: [74,48,78],
  e: [196,164,104], E: [140,108,64],
  u: [104,116,140], U: [62,72,96],
  v: [70,60,96], V: [42,36,66],
  j: [150,220,235], J: [84,160,205],
  a: [232,190,80], A: [170,120,40],
};
function spr(rows) {
  const b = new P.Buf(30, 26);
  rows.forEach((row, y) => [...row].forEach((ch, x) => {
    if (C[ch]) b.pset(x + 3, y + 4, C[ch]);
  }));
  return b;
}
const S = {
  "slime padang": spr([
    "......llll........",
    "....llggggll......",
    "...lggggggggl.....",
    "..gggggggggggg....",
    "..ggiiigggiiigg...",
    "..ggiiigggiiigg...",
    "..gggggiiiggggg...",
    ".GGggggggggggGG...",
    ".GGGGGGGGGGGGGG..."]),
  "brute bertanduk": spr([
    ".ww............ww.",
    ".www..........www.",
    "..ww..pppppp..ww..",
    "....ppPPPPPPpp....",
    "...pPPPPPPPPPPp...",
    "...PPiiPPPPiiPP...",
    "...PPPPrrrrPPPP...",
    "..PPPPPPPPPPPPPP..",
    "..PPPPPPPPPPPPPP.."]),
  "babi hutan jati": spr([
    "....nnnnnnnn......",
    "..nnttttttttnn....",
    ".nttttttttttttn.w.",
    ".ntiitttttttttnnw.",
    ".nttttttttttttNN..",
    "..nnnnnnnnnnnn....",
    "...N..N...N..N....",
    "...N..N...N..N...."]),
  "ular bambu": spr([
    "..........ssss....",
    ".........siissr...",
    ".........ssssssrr.",
    "..ss....sSSsss....",
    ".sSSs..sSSs.......",
    ".sSSssSSs.........",
    "..ssssss..........",
    "...SSSS..........."]),
  "golem gunung": spr([
    "...kkkkkkkk.......",
    "..kKKKKKKKKk..m...",
    "..KKyyKKyyKK.m....",
    "..KKKKKKKKKK......",
    ".kKKKKKKKKKKk.....",
    ".KK.KKKKKK.KK.....",
    ".KK.KKKKKK.KK.....",
    "....KK..KK........",
    "...KKK..KKK......."]),
  "kepiting pesisir": spr([
    ".oo..........oo...",
    "oOOo..i....i.oOOo.",
    ".oo...oooooo..oo..",
    "...oooooooooooo...",
    "..oOOooooooooOOo..",
    "..o.o.o.oo.o.o.o..",
    ".o...o......o...o."]),
  "lintah mangrove": spr([
    "....dddddd........",
    "..ddDDDDDDdd......",
    ".dDDddDDddDDd.....",
    ".dDddddddddDd..r..",
    "..ddDDDDDDdd......",
    "....dddddd........"]),
  "hyena savana": spr([
    "..............ee..",
    "....eeeeeeee.eEEe.",
    "..eeeeeeeeeeeEEiE.",
    "..eEeEeEeEeeeEEww.",
    "...eeeeeeeeee.....",
    "...E..E....E..E...",
    "...E..E....E..E..."]),
  "serigala pinus": spr([
    "..............uu..",
    ".............uUUu.",
    "....uuuuuuuuuUiuU.",
    "..uuuuuuuuuuUUww..",
    "..uUuUuuuuuu......",
    "...U..U...U..U....",
    "...U..U...U..U...."]),
  "kelelawar gua": spr([
    ".vv..........vv...",
    ".vvvv..vv..vvvv...",
    "..vvvvvvvvvvvv....",
    "...vvvviivvvv.....",
    "....vvvvvvvv......",
    ".....Vv..vV.......",
    "......rrrr........"]),
  "ubur pesisir": spr([
    "....jjjjjjjj......",
    "..jjJJJJJJJJjj....",
    ".jJJjjJJJJjjJJj...",
    ".jJiiJJJJJJiiJj...",
    "..jjjjjjjjjjjj....",
    "...j..j..j..j.....",
    "...J..J..J..J.....",
    "..j...j...j...j..."]),
  "elite emas": spr([
    ".aa............aa.",
    ".aaa..aaaaaa..aaa.",
    "..aa.aAAAAAAa.aa..",
    "....aAAAAAAAAa....",
    "...AAiiAAAAiiAA...",
    "...AAAArrrrAAAA...",
    "..AAAAAAAAAAAAAA..",
    "..AAAAAAAAAAAAAA.."]),
};
const items = Object.entries(S).map(([label, buf]) => ({ buf, label }));
P.save(P.sheet(items, { cols: 4, scale: 5, gap: 8 }),
  __dirname + "/monster.png");
console.log("monster.png", items.length, "monster");
