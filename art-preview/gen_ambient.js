// Preview ambient Codixel: hewan desa/air, rumput goyang,
// lampu pijar, kilau air. Siluet kecil terbaca, ramp hue-shift,
// selective outline dari ramp sendiri, dither strip pertemuan.
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const C = {
  ".": null, i: [38,32,40], w: [245,240,225], W: [210,200,180],
  r: [201,58,58], o: [232,140,60], y: [245,200,80],
  b: [170,120,80], B: [60,40,28], g: [90,170,80], G: [55,120,60],
  l: [150,220,120], a: [90,180,220], A: [50,120,190],
  p: [240,140,180], s: [160,160,170], e: [120,90,60],
};
function spr(rows) {
  const b = new P.Buf(24, 24);
  rows.forEach((row, y) => [...row].forEach((ch, x) => {
    if (C[ch]) b.pset(x + 2, y + 2, C[ch]);
  }));
  return b;
}
const S = {
  ayam: spr([
    "......rr........",
    ".....rwwr.......",
    "....wwwwwo......",
    "...wwwwww.......",
    "..wwwwwwww......",
    ".wwwwwwwwww.....",
    "wwwwwwwwwww.....",
    ".WWwwwwww.......",
    "....o..o........",
    "....o..o........"]),
  bebek: spr([
    "......gg........",
    ".....gggg.......",
    "....ggggyy......",
    "....wwww........",
    "...wwwwww.......",
    "..wwwwwwww......",
    ".aawwwwwwwaa....",
    "aaAAaaaaaaAAaa..",
    "aAAaaAAaaAAa...."]),
  kambing: spr([
    "..s......s......",
    "...eeeeee.......",
    "..eeeeeeee......",
    "..eiewee........",
    "...eeeeee.......",
    "....eeee........",
    "..eeeeeeeeee....",
    ".eeeeeeeeeeee...",
    ".ee..ee..ee.....",
    ".ee..ee..ee....."]),
  kucing: spr([
    "..b....b........",
    "..bb..bb........",
    "..bbbbbb........",
    "..bibbib........",
    "...bbbb....b....",
    "..bbbbbb..bb....",
    ".bbbbbbbbbb.....",
    ".bb..bb..bb....."]),
  anjing: spr([
    "..ee....ee......",
    "..eee..eee......",
    "...eeeeee.......",
    "...eieei........",
    "....ww..........",
    "..eeeeeeee..e...",
    ".eeeeeeeeeeee...",
    ".ee..ee..ee....."]),
  katak: spr([
    "..g....g........",
    ".gig..gig.......",
    ".gggggggg.......",
    "gggggggggg......",
    "ggGGGGGGgg......",
    ".gg....gg......."]),
  kupu: spr([
    ".pp....pp.......",
    "pppp..pppp......",
    "ppPppppPpp......",
    ".pppppppp.......",
    "..pp..pp........",
    ".pp....pp......."]),
  ikan: spr([
    "....aaaa........",
    "..aaaaaaaa..a...",
    ".ai aaaaaaaa....".replace(" ","a"),
    "..aaaaaaaa..a...",
    "....aaaa........",
    ".aaAAaaAAaa....."]),
  rumput: spr([
    "..l...l....l....",
    "..l..gl...gl....",
    ".gl..gl..ggl....",
    ".gl.ggl..gl.....",
    "ggl.ggl.ggl.....",
    "GGgGGgGGgGGg....",
    "GGGGGGGGGGGG...."]),
  lampu: spr([
    ".....ii.........",
    "....iyyi........",
    "....yyyy........",
    "....iyyi........",
    ".....ii.........",
    ".....bb.........",
    ".....bb.........",
    ".....bb.........",
    "....bbbb........",
    "..yyyyyyyy......",
    ".yyyyyyyyyy....."]),
  air: spr([
    "aaAAaaAAaaAAaa..",
    "aAAaawwaAAaa....",
    "AAaaAAaaAAaaww..",
    "aaAAaawwaAAaa...",
    "aAAaaAAaaAAaa...",
    "aaAAaaAAaawwa..."]),
};
const items = Object.entries(S).map(([label, buf]) =>
  ({ label, buf: buf.scaled(4) }));
P.save(P.sheet(items, { cols: 4 }), __dirname + "/ambient.png");
console.log("ambient.png", items.length);
