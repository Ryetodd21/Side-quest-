// Preview Codixel pass gerakan: pose lompat hero, ancang NPC
// menyerang, bandit, hewan diperjelas + bayangan. Ramp
// hue-shift, selective outline, siluet dulu (ART.md).
const P = require(process.env.HOME +
  "/workspace/custom-skills/codixel/core/pixel.js");
const C = {
  ".": null, i: [38,32,52], k: [240,196,150], h: [30,28,44],
  b: [52,96,190], B: [34,58,130], r: [201,58,58], R: [140,36,44],
  w: [245,240,225], W: [205,195,175], o: [232,140,60],
  y: [245,200,80], g: [90,170,80], G: [52,110,60],
  d: [70,52,80], D: [42,32,54], n: [170,120,80], s: [120,160,90],
};
function spr(rows) {
  const b = new P.Buf(28, 28);
  rows.forEach((row, y) => [...row].forEach((ch, x) => {
    if (C[ch]) b.pset(x + 2, y + 2, C[ch]);
  }));
  return b;
}
const S = {
  "hero lari": spr([
    ".....hhhh.......",
    "....hkkkkh......",
    "....kkikk.......",
    "...bbbbbb.......",
    "..kbbbbbbk......",
    ".k.bbrrbb..k....",
    "....bbbb........",
    "...BB..BB.......",
    "..BB....BB......",
    ".BB......BB.....",
    "ii........ii...."]),
  "hero lompat": spr([
    ".k...hhhh...k...",
    "..k.hkkkkh.k....",
    "...k.kkikk......",
    "....bbbbbb......",
    "....bbrrbb......",
    "....bbbbbb......",
    "...BB....BB.....",
    "..BB......BB....",
    "..ii......ii....",
    "................",
    "...GGGGGGGG....."]),
  "npc ancang": spr([
    ".....gggg.......",
    "....gkkkkg..k...",
    "....kkikk..k....",
    "...gggggg.k.....",
    "..kggwwggk......",
    "..ggggggg.......",
    "...nn..nn.......",
    "..nn....nn......",
    "..ii....ii......",
    "....r...........",
    "....r..........."]),
  "bandit": spr([
    ".....DDDD.......",
    "....DkkkkD......",
    "....kkikk.......",
    "...dddddd.......",
    "..kddrrddk..k...",
    "..ddddddd..k....",
    "...DD..DD.......",
    "..DD....DD......",
    "..ii....ii......"]),
  "ayam jelas": spr([
    "......rr........",
    ".....rwwr.......",
    "....wwiwwwo.....",
    "...wwwwww.......",
    "..wwwwwwww......",
    ".wwwwwwwwww.....",
    "wwwwwwwwwww.....",
    ".WWwwwwww.......",
    "....o..o........",
    "....o..o........",
    "..GGGGGGGG......"]),
  "kambing": spr([
    "...........ww...",
    "..........wkkw..",
    "..........kkik..",
    "..wwwwwwwwkk....",
    ".wwwwwwwwww.....",
    ".Wwwwwwwww......",
    "..n..n..n..n....",
    "..n..n..n..n....",
    ".GGGGGGGGGGG...."]),
  "kucing": spr([
    "..........n.n...",
    ".........nnnnn..",
    ".........nikin..",
    "..nnnnnnnnnn....",
    ".nnnnnnnnnn.....",
    ".n..n..n..n.....",
    ".GGGGGGGGGG....."]),
  "katak lompat": spr([
    "....s..s........",
    "...swiswis......",
    "...ssssss.......",
    "..ssssssss......",
    ".ss.ssss.ss.....",
    "................",
    "..GGGGGGGG......"]),
};
const items = Object.entries(S).map(([label, buf]) =>
  ({ label, buf: buf.scaled(4) }));
P.save(P.sheet(items, { cols: 4 }), __dirname + "/gerakan.png");
console.log("gerakan.png", items.length);
