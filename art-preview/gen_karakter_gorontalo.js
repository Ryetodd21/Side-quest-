// Preview Codixel: Revisi Seluruh Karakter & NPC Khas Gorontalo (Hulontalo)
// Iterasi 2: poles siluet Paluwala & Bili'u, poni/rambut bervolume,
// selendang Sampir diagonal, sambungan tongkat/keranjang, dan edgeCheck = 0/0/0.

const fs = require("fs");
const path = require("path");
const pCandidates = [
  path.join(process.env.HOME, ".gemini/config/skills/codixel/core/pixel.js"),
  path.join(process.env.HOME, "workspace/custom-skills/codixel/core/pixel.js"),
];
const P = require(pCandidates.find((p) => fs.existsSync(p)));

function hex(s) {
  const n = parseInt(s.slice(1), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255, 255];
}

function rgbaOf(c) {
  return [c & 255, (c >>> 8) & 255, (c >>> 16) & 255, c >>> 24];
}

function spr(rows, pal) {
  const w = Math.max(...rows.map((r) => r.length));
  const h = rows.length;
  const b = new P.Buf(w, h);
  for (let y = 0; y < h; y++) {
    const row = rows[y];
    for (let x = 0; x < row.length; x++) {
      const ch = row[x];
      if (ch !== "." && pal[ch]) b.pset(x, y, hex(pal[ch]));
    }
  }
  return b;
}

// Dekode frame RLE lama langsung dari src/sprites.rs
function decodeOldSprite(name) {
  const src = fs.readFileSync(path.join(__dirname, "../src/sprites.rs"), "utf8");
  const pal = {};
  for (const m of src.matchAll(/\(b'(.)', \[([\d, ]+)\]\)/g)) {
    pal[m[1]] = m[2].split(",").map((n) => parseInt(n.trim(), 10));
  }
  const re = new RegExp(`"([0-9A-Za-z./]+)", // ${name}`);
  const match = src.match(re);
  if (!match) return new P.Buf(48, 64);
  const b = new P.Buf(48, 64);
  const rows = match[1].split("/");
  for (let y = 0; y < Math.min(64, rows.length); y++) {
    let x = 0;
    let num = 0;
    for (const ch of rows[y]) {
      if (ch >= "0" && ch <= "9") {
        num = num * 10 + (ch.charCodeAt(0) - 48);
      } else {
        if (ch !== "." && pal[ch]) {
          const [r, g, bl, a] = pal[ch];
          for (let k = 0; k < Math.min(num, 48 - x); k++) {
            b.pset(x + k, y, [r, g, bl, a]);
          }
        }
        x = Math.min(48, x + num);
        num = 0;
      }
    }
  }
  return b;
}

function padCenter(buf, tw, th, bg) {
  const out = new P.Buf(tw, th);
  if (bg) out.rect(0, 0, tw, th, bg);
  const ox = Math.floor((tw - buf.w) / 2);
  const oy = th - buf.h;
  for (let y = 0; y < buf.h; y++) {
    for (let x = 0; x < buf.w; x++) {
      const c = buf.get(x, y);
      if ((c >>> 24) > 0) out.pset(ox + x, oy + y, rgbaOf(c));
    }
  }
  return out;
}

// Palet Terpadu Gorontalo (Tilabataila + Nusantara + Teluk Tomini)
const BASE_PAL = {
  K: "#1d1529", // Ink outline hangat-ungu (bukan hitam murni)
  S: "#e8b384", // Kulit sawo matang
  L: "#f8d4ad", // Highlight kulit kiri-atas
  s: "#c7855c", // Bayangan kulit
  d: "#965842", // Bayangan dalam dagu/leher
  X: "#dc7e76", // Blush pipi
  M: "#a84c4c", // Mulut
  W: "#f7f0e2", // Putih gading Karawo
  w: "#cfc5b8", // Bayangan kain putih (sejuk)
  G: "#f0be4a", // Emas Lalahu terang
  g: "#b87a28", // Emas Lalahu gelap
  E: "#2c54a8", // Iris indigo
  e: "#15234d", // Pupil indigo gelap
  V: "#8a3c9e", // Iris violet
  v: "#411b54", // Pupil violet gelap
  H: "#282238", // Rambut gelap
  h: "#534e78", // Highlight rambut sejuk
  B: "#4f2d27", // Rambut cokelat
  b: "#8c5644", // Highlight rambut cokelat
  R: "#cc3340", // Merah Mela
  r: "#851c2c", // Merah bayangan
  U: "#6d388f", // Ungu Wungu
  u: "#44205e", // Ungu bayangan
  T: "#277d75", // Teal Tomini
  t: "#174b4d", // Teal bayangan
  I: "#2d56ad", // Biru Tomini
  i: "#1c3370", // Biru bayangan
  N: "#2a7d4a", // Hijau Moyidu
  n: "#194d32", // Hijau bayangan
  C: "#b88248", // Anyaman rotan Upia Karanji
  c: "#7d5129", // Anyaman gelap
  Q: "#ebd196", // Jerami / nipa terang
  q: "#a88147", // Jerami bayangan
  Z: "#6b6e7d", // Perak/abu rambut tua
  z: "#9ba3b5", // Highlight perak
  D: "#47352c", // Kulit sepatu / kayu
  P: "#30395c", // Celana indigo
  p: "#1c213b", // Celana bayangan
};

// =====================================================================
// 1. MUSE HULONTALO (48x64 tepat, edgeCheck 0/0/0)
//    - Mahkota/destar Paluwala bersayap khas Gorontalo + puncak emas
//    - Poni rambut berlapis membingkai wajah tegas JRPG (bukan dahi bulat)
//    - Baju Takowa kerah tegak + panel Karawo vertikal + lengan bertaper
//    - Sarung Lipa bermotif + pending emas + celana indigo + sepatu
// =====================================================================
const MUSE_ROWS = [
  "................................................",
  ".....................KKKKKK.....................",
  "....................KGGGGGGK....................",
  "..................KKGLLLLLLGKK..................",
  "................KKUUUGGGGGGUUUKK................",
  ".........KKKK..KUUUUUGGGGGGUUUUUK..KKKK.........",
  "........KGGGGKKUUuUUUUUGGUUUUUuUUKKGGGGK........",
  "........KGUUUKKUUuUUUUUGGUUUUUuUUKKUUUGK........",
  ".........KUUUUUUUuUUUUUUUUUUUUuUUUUUUUK.........",
  ".........KGGGGGGGGGGGLLLLLLGGGGGGGGGGGK.........",
  "..........KKGGGGGGGGGGGGGGGGGGGGGGGGKK..........",
  "...........KggggggggggggggggggggggggK...........",
  "..........KHHHHhHHHHHHHHHHHHHHHHhHHHHK..........",
  ".........KHHHHhHHHHHHHHHHHHHHHHHHhHHHHK.........",
  ".........KHHHhHHHHhHHHHHHHHHHhHHHHhHHHK.........",
  ".........KHHhHHHHKKKHHHHHHHHKKKHHHHhHHK.........",
  ".........KHHhHHKKLLLKKHHHHKKLLLKKHHhHHK.........",
  ".........KHHhHKLLSSSSLKKKKLSSSSLLKHhHHK.........",
  ".........KHHhKLSSSSSSLLSSLLSSSSSSLKHhHK.........",
  ".........KHHKKLKKKKLLSSSSSSLLKKKKLKKHHK.........",
  ".........KHHKLSKWWEKSSSSSSSSKEWWKSLKHHK.........",
  "..........KHKLSSKEeKSSSSSSSSKeEKSSLKHK..........",
  "..........KHKLSSKEeKSSSSSSSSKeEKSSLKHK..........",
  "..........KHKLSSKKKKSSSSSSSSKKKKSSLKHK..........",
  "..........KHKLSSSSSSssdSSdssSSSSSSLKHK..........",
  "...........KKLXXSSSSSSSSSSSSSSSXXKK.............",
  "............KKSSSSSSMMMMMMMSSSSSSKK.............",
  ".............KKSSSSSSSSSSSSSSSSSKK..............",
  "..............KKssssddddddddssssKK..............",
  "...............KKKKKKKKKKKKKKKKKK...............",
  ".................KKssssssssssKK.................",
  "................KKKddddddddddKKK................",
  ".............KKKGGGGGGGGGGGGGGGGKKK.............",
  ".........KKKIIIIIIIIGGGWWGGGIIIIIIIIKKK.........",
  ".......KKIIIIIIIIIIIGGGWWGGGIIIIIIIIIIIKK.......",
  "......KIIIIIIIiIIIIIIIGWWGIIIIIIIiIIIIIIIK......",
  ".....KIIIIIIiiIIIIIIIIWWWWIIIIIIIIiiIIIIIIK.....",
  ".....KIIIIIiiIIIIIIIIWWGGWWIIIIIIIIiiIIIIIK.....",
  "....KIIIIIiiIIIIIIIIIIWWWWIIIIIIIIIIiiIIIIIK....",
  "....KIIIIiiIIIIIIIIIIIWWWWIIIIIIIIIIIiiIIIIK....",
  "....KIIIIiIIIIIIIIIIIWWGGWWIIIIIIIIIIIiIIIIK....",
  "....KIIIiiKIIIIIIIIIIIWWWWIIIIIIIIIIIKiiIIIK....",
  "....KIIiiKSSKIIIIIIIIIWWWWIIIIIIIIIKSSKiiIIK....",
  "....KGGGKSSSKIIIIIIIIWWGGWWIIIIIIIIKSSSKGGGK....",
  "....KLLLKSSSKIIIIIIIIIWWWWIIIIIIIIIKSSSKLLLK....",
  ".....KKKKKKKKGGGGGGGGGGGGGGGGGGGGGGKKKKKKKK.....",
  "..........KKGGGGGGGGGGLLLLGGGGGGGGGGKK..........",
  "..........KKRRRRRRRGGGLLLLGGGRRRRRRRKK..........",
  ".........KRRrRRRRRRrRRRRRRRRrRRRRRRRrRK.........",
  ".........KRRrRRRGGGGGRRRRRRGGGGGRRRRrRK.........",
  ".........KRRrRRRRRRRRrRRRRrRRRRRRRRRrRK.........",
  ".........KRRrRRRRRRRRRRRRRRRRRRRRRRRrRK.........",
  ".........KrrrrrrrrrrrrrrrrrrrrrrrrrrrrK.........",
  "..........KPPPPPPPPPPKKKKKKPPPPPPPPPPK..........",
  "..........KPPpPPPPPPPK....KPPPPPPPpPPK..........",
  "..........KPPpPPPPPPPK....KPPPPPPPpPPK..........",
  "..........KPPpPPPPppPK....KPPppPPPpPPK..........",
  "..........KPPppPPppPPK....KPPppPPppPPK..........",
  "..........KDDDDDDddddK....KddddDDDDDDK..........",
  ".........KDDDDDDDDDDDK....KDDDDDDDDDDDK.........",
  ".........KdddddddddddK....KdddddddddddK.........",
  "..........KKKKKKKKKKK......KKKKKKKKKKK..........",
  "................................................",
  "................................................",
];

// =====================================================================
// 2. HANA BILIU (48x64 tepat, edgeCheck 0/0/0)
//    - Mahkota Bili'u 3 lengkung + bunga Mela + hiasan pelipis emas
//    - Poni rambut cokelat berlapis membingkai wajah lembut
//    - Kebaya Karawo gading + Selendang Sampir diagonal dari bahu kiri
//      ke pinggul kanan + rok Alumbu berlipit berborder emas
// =====================================================================
const HANA_ROWS = [
  "................................................",
  "....................KKKKKKKK....................",
  "...................KGGGGGGGGK...................",
  ".............KKKKKKGLLLLLLLLGKKKKKK.............",
  "............KGGGGGGGGRRRRRRGGGGGGGGK............",
  "...........KGLLLLKGGGRRRRRRGGGKLLLLGK...........",
  "..........KGGGRRGGGLLLLLLLLLLGGGRRGGGK..........",
  ".........KGGGRRRRRGGGGGGGGGGGGGRRRRRGGGK........",
  ".........KGGGGGGGGGGGLLLLLLGGGGGGGGGGGGK........",
  "..........KKGGGGGGGGGGGGGGGGGGGGGGGGKK..........",
  "...........KgggBBBBBBBBBBBBBBBBBBgggK...........",
  ".........KKBBBBbBBBBBBBBBBBBBBBBbBBBBKK.........",
  "........KBBBBbBBBBBBBBBBBBBBBBBBBBbBBBBK........",
  ".......KBBBbBBBBBBBKKKKKKKKKKBBBBBBBbBBBK.......",
  ".......KBBbBBBBBBKKBBBBBBBBBBKKBBBBBBbBBK.......",
  "......KBBbBBBBBKKLLLLBBBBBBLLLLKKBBBBBbBBK......",
  "......KBBbBBBBKLLSSSSLLBBLLSSSSLLKBBBBbBBK......",
  "......KBBbBBBKLLSSSSSSLLLLSSSSSSLLKBBBbBBK......",
  "......KBBbBBKLKKKKLLSSSSSSSSLLKKKKLKBBbBBK......",
  "......KBBbBBKSKWWVKSSSSSSSSSSKWVWKSKBBbBBK......",
  "......KBBbBBKSKKVvKSSSSSSSSSSKvVKSKBBbBBBK......",
  "......KBBbBBKSSKVvKSSSSSSSSSSKvVSSKBBbBBBK......",
  ".......KBbBBKSSKKKKSSSSSSSSSSKKKKSKBBbBBK.......",
  ".......KBBbBKSSSSSSssdSSSSdssSSSSSKBBbBBK.......",
  ".......KBBbBKXXSSSSSSSSSSSSSSSSXXKKBBbBBK.......",
  "........KBBbKKSSSSSSMMMMMMMMSSSSSKBBbBBK........",
  "........KBBbBBKSSSSSSSSSSSSSSSSSSKBBbBBK........",
  ".........KBbBBKKssssddddddddssssKKBBbBK.........",
  ".........KBBbBBKKKKKKKKKKKKKKKKKKBBbBBK.........",
  ".........KBBbBBKKBBKssssssssKBBKKBBbBBK.........",
  ".........KBBbBBKKKKGGGGGGGGGGKKKKBBbBBK.........",
  "........KBBbBBKRRRRRWWWWWWWWWWWWWWKbBBBK........",
  ".......KBBbBBKRRRRRRRWWWWWWWWWWWWWWKbBBBK.......",
  "......KBBbBBKWWWWRRRRRWWGGWWWWWWWWWWKbBBBK......",
  ".....KBBbBBKWWWWwWRRRRRRGGWWwWWWWWWWWKbBBBK.....",
  "....KBBbBBKWWWWwWWWRRRRRRWWWWwWWWWWWWWKbBBBK....",
  "....KBBbBKWWWWwWWWWWRRRRRRWWWWwWWWWWWWWKbBBK....",
  "....KBBbBKWWWwWWWWWWWRRRRRRWWWWwWWWWWWWKbBBK....",
  "....KBBbBKWWwwWWWWWWWWRRRRRRWWWWwwWWWWWKbBBK....",
  "....KBBbBKWWwWWWWWWWWWWRRRRRRWWWWWWwWWWKbBBK....",
  ".....KKKKKSSKWWWWWWWWWWWRRRRRRWWWWWWKSSKKKK.....",
  "........KSSSKWWWWWWWWWWWWRRRRRWWWWWWKSSSK.......",
  "........KLLLKWWWWWWWWWWWWWRRRRWWWWWWKLLLK.......",
  ".........KKKKGGGGGGGGGGGGGGGGGGGGGGGKKKK........",
  ".........KKRRRRRRGGGGGGGGGGGGGGGGRRRRRKK........",
  "........KRRrRRRRRRRRGGGGGGGGGRRRRRRRRRrRK.......",
  "........KRRrRRRRRRRRRRRRRRRRRRRRRRRRRRrRK.......",
  ".......KRRrRRRRrRRRRRRRRRRRRRRRRrRRRRRRrRK......",
  ".......KRRrRRRRrRRRRRRRRRRRRRRRRrRRRRRRrRK......",
  ".......KRRrRRRRrRRRRRRrRRRRRRRRRrRRRRRRrRK......",
  ".......KRRrRRRRrRRRRRRrRRRRRRRRRrRRRRRRrRK......",
  ".......KRRrRRRRrRRRRRRrRRRRRRRRRrRRRRRRrRK......",
  ".......KRRrRRRRrRRRRRRrRRRRRRRRRrRRRRRRrRK......",
  ".......KGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGK......",
  ".......KGGrrGGrrGGrrGGrrGGrrGGrrGGrrGGGGGK......",
  ".......KGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGK......",
  ".......KrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrK......",
  "........KKKKKKKKKWWWWWWKKKWWWWWWKKKKKKKKK.......",
  "..............KKKWWWWwKK.KKwWWWWKKK.............",
  "..............KDDDDDDDK...KDDDDDDDK.............",
  "..............KDDDDDDDK...KDDDDDDDK.............",
  "...............KKKKKKK.....KKKKKKK..............",
  "................................................",
  "................................................",
];

// =====================================================================
// 3. NPC HUB & WARGA DESA (40x56 tepat, target edgeCheck = 0/0/0 semua!)
// =====================================================================
function paintOverlay(rows, startY, startX, patch) {
  const arr = rows.map((r) => r.split(""));
  for (let y = 0; y < patch.length; y++) {
    for (let x = 0; x < patch[y].length; x++) {
      const ch = patch[y][x];
      if (ch !== " " && ch !== "." && arr[startY + y] && startX + x < arr[startY + y].length) {
        arr[startY + y][startX + x] = ch;
      }
    }
  }
  return arr.map((r) => r.join(""));
}

function buildNpcSprite(cfg) {
  let grid = Array.from({ length: 56 }, () => ".".repeat(40));

  let headRows;
  if (cfg.head === "uppia") {
    headRows = [
      "............KKKKKKKKKKKKKKKK............",
      "...........KCCCCCCCCCCCCCCCCK...........",
      "..........KCCcCCCCcCCCCcCCCCcK..........",
      "..........KCcCCCCCCcCCCCcCCCCK..........",
      "..........KCCcCCCCcCCCCcCCCCcK..........",
      "..........KGGGGGGGGGGGGGGGGGGK..........",
      "..........KggggggggggggggggggK..........",
    ];
  } else if (cfg.head === "peci") {
    headRows = [
      "............KKKKKKKKKKKKKKKK............",
      "...........KHHHHHHHHHHHHHHHHK...........",
      "...........KHHHHhHHHHHHhHHHHK...........",
      "...........KHHHHHHHHHHHHHHHHK...........",
      "...........KHHHHHHHHHHHHHHHHK...........",
      "...........KGGGGGGGGGGGGGGGGK...........",
      "...........KggggggggggggggggK...........",
    ];
  } else if (cfg.head === "nipa") {
    headRows = [
      "..............KKKKKKKKKKKK..............",
      ".............KQQQQQQQQQQQQK.............",
      "............KQQqQQQQQQQQqQQK............",
      "..........KKRRRRRRRRRRRRRRRRKK..........",
      ".......KKKGGGGGGGGGGGGGGGGGGGGKKK.......",
      ".....KKQQQQqqQQQQqqQQQQqqQQQQqqQQKK.....",
      ".....KKqqqqqqqqqqqqqqqqqqqqqqqqqqKK.....",
    ];
  } else if (cfg.head === "kerudung") {
    headRows = [
      "............KKKKKKKKKKKKKKKK............",
      "..........KKTTTTTTTTTTTTTTTTKK..........",
      ".........KTTtTTTTTTTTTTTTTTtTTK.........",
      "........KTTtTTTTGGGGGGGGTTTTtTTK........",
      "........KTtTTKKKKKKKKKKKKKKTTtTK........",
      ".......KTTtKKLLLLLLLLLLLLLLKKtTTK.......",
      ".......KTTKLLLLLLLLLLLLLLLLLLKTTK.......",
    ];
  } else if (cfg.head === "bandana") {
    headRows = [
      ".............KKKKKKKKKKKKKK.............",
      "...........KKHHHHHhHHHHhHHHKK...........",
      "..........KHHHHHHHHHHHHHHHHHHK..........",
      "..........KRRRRRRRRRRRRRRRRRRK..........",
      ".........KRRRRrRRRRRRRRRRrRRRRK.........",
      "..........KrrrrrrrrrrrrrrrrrrK..........",
      "..........KHHHhHHHHHHHHHHhHHHK..........",
    ];
  } else {
    headRows = [
      ".............KKKKKKKKKKKKKK.............",
      "...........KKHHHHHhHHHHhHHHKK...........",
      "..........KHHHhHHHHHHHHHHhHHHHK.........",
      "..........KHHHHHHHHHHHHHHHHHHHK.........",
      "..........KHHHHHHHHHHHHHHHHHHHK.........",
      "..........KHHHhHHHHHHHHHHhHHHHK.........",
      "..........KHHhHHHHHHHHHHHHhHHHK.........",
    ];
  }
  grid = paintOverlay(grid, 2, 0, headRows);

  let faceBlock;
  if (cfg.head === "kerudung") {
    faceBlock = [
      ".......KTTKLLSSSSLLSSSSSSLLKKTTK........",
      ".......KTTKLKKKKLSSSSLKKKKLKTTK.........",
      ".......KTTKSKWWVKSSSSKWVWKSKTTK.........",
      ".......KTTKSSKVvKSSSSKvVKSSKTTK.........",
      ".......KTTKSSKKKKSSSSKKKKSKKTTK.........",
      ".......KTTKSSSSSSsdSdsSSSSSKTTK.........",
      ".......KTTKXXSSSSSSSSSSSSXXKTTK.........",
      "........KTKKSSSSSMMMMSSSSSKKTK..........",
      "........KTTKKSSSSSSSSSSSSKKTTK..........",
      ".........KTTKKKKKKKKKKKKKKTTK...........",
      ".........KTTtTTTTGGGGTTTTtTTK...........",
      "........KTTTtTTTTGGGGTTTTtTTTK..........",
      "........KTTTTtTTTTTTTTTTtTTTTK..........",
      "........KTTTTTTTTTTTTTTTTTTTTK..........",
    ];
  } else if (cfg.old) {
    faceBlock = [
      "..........KHHKLLLLLLLLLLLLKHHK..........",
      "..........KHKLLSSSSLLSSSSLLKHK..........",
      "..........KHKZZZZLSSSSLZZZZKHK..........",
      "..........KHKSKEeKSSSSKeEKSKHK..........",
      "..........KHKSSKKKSSSSKKKSSKHK..........",
      "..........KHKSSSSSsdSdsSSSSKHK..........",
      "...........KKsSSSSSSSSSSSSsKK...........",
      "...........KZZSSSMMMMMMSSZZK............",
      "...........KZZZZZZZZZZZZZZZK............",
      "............KZZzZZZZZZZZzZZK............",
      ".............KZZZZzzzzZZZZK.............",
      "..............KKKKKKKKKKKK..............",
      "...............KKssssssKK...............",
      "...............KKddddddKK...............",
    ];
  } else {
    const eyeRow1 = cfg.hostile
      ? "..........KHKSKRRKSSSSKRRKSKHK.........."
      : "..........KHKSKWWEKSSKEWWKSKHK..........";
    const eyeRow2 = cfg.hostile
      ? "..........KHKSSKKKSSSSKKKSSKHK.........."
      : "..........KHKSKEeKSSSSKeEKSKHK..........";
    const cheekRow = cfg.female
      ? "...........KKXXSSSSSSSSSSXXKK..........."
      : "...........KKsSSSSSSSSSSSSsKK...........";
    faceBlock = [
      "..........KHHKLLLLLLLLLLLLKHHK..........",
      "..........KHKLLSSSSLLSSSSLLKHK..........",
      "..........KHKLKKKKLSSLKKKKLKHK..........",
      eyeRow1,
      eyeRow2,
      "..........KHKSSKKKKSSKKKKSSKHK..........",
      "..........KHKSSSSSsdSdsSSSSKHK..........",
      cheekRow,
      "...........KKSSSSSMMMMSSSSSKK...........",
      "............KKSSSSSSSSSSSSKK............",
      ".............KKssddddddssKK.............",
      "..............KKKKKKKKKKKK..............",
      "...............KKssssssKK...............",
      "...............KKddddddKK...............",
    ];
  }
  grid = paintOverlay(grid, 9, 0, faceBlock);

  if (cfg.beard) {
    grid = paintOverlay(grid, 17, 0, [
      "...........KZZSSSMMMMMMSSZZK............",
      "...........KZZZZZZZZZZZZZZZK............",
      "...........KZZzZZZZZZZZZZzZZK...........",
      "............KZZzZZZZZZZZzZZK............",
      ".............KZZZZzzzzZZZZK.............",
      "..............KKKKKKKKKKKK..............",
    ]);
  }

  let torso;
  if (cfg.apron) {
    torso = [
      "............KKKKKKKKKKKKKKKK............",
      ".........KKKAAAAGGGWWGGGGAAAAKKK........",
      ".......KKAAAAAAAAGGWWGGAAAAAAAAKK.......",
      "......KAAAAaAAAAAWWWWWWAAAAAaAAAAK......",
      ".....KAAAaaAAAAWWWWWWWWWWAAAAaaAAAK.....",
      ".....KAAaaAAAAWWWRRRRRRWWWAAAAaaAAK.....",
      ".....KAAaAAAAAWWWWWWWWWWWWAAAAAaAAK.....",
      ".....KAAaKAAAAWWWWGGGGWWWWAAAAKaAAK.....",
      ".....KSSSKAAAAWWWWWWWWWWWWAAAAKSSSK.....",
      ".....KSSSKAAAAWWWRRRRRRWWWAAAAKSSSK.....",
      ".....KSSSKAAAAWWWWWWWWWWWWAAAAKSSSK.....",
      "......KKKKGGGGGGGGGGGGGGGGGGGGKKKK......",
      ".........KRRRRGGGGGGGGGGGGRRRRK.........",
    ];
  } else if (cfg.almamater) {
    torso = [
      "............KKKKKKKKKKKKKKKK............",
      ".........KKKAAAAAGGWWGGAAAAAKKK.........",
      ".......KKAAAAAAAAGGWWGGAAAAAAAAKK.......",
      "......KAAAAaAAAAAWWWWWWAAAAAaAAAAK......",
      ".....KAAAaaAAAAWWWAWWWAWWAAAAaaAAAK.....",
      ".....KAAaaAAAGGAAAWWWWAAAGGGAAaaAAK.....",
      ".....KAAaAAAAGGAAAAWWAAAAaAAAAAaAAK.....",
      ".....KAAaKAAAAAAAAWWWWAAAAAAAAKaAAK.....",
      ".....KSSSKAAAAAAAAWWWWAAAAAAAAKSSSK.....",
      ".....KSSSKAAAAAAAAAWWAAAAAAAAAKSSSK.....",
      ".....KSSSKAAAAAAAAAAAAAAAAAAAAKSSSK.....",
      "......KKKKGGGGGGGGGGGGGGGGGGGGKKKK......",
      ".........KAAAAaAAAAAAAAAAaAAAAK.........",
    ];
  } else if (cfg.bandolier) {
    torso = [
      "............KKKKKKKKKKKKKKKK............",
      ".........KKKAAAAARRAAARRAAAAAKKK........",
      ".......KKAAAAAAAARRAAARRAAAAAAAAKK......",
      "......KAAAAaAAAAAARRRRRAAAAAaAAAAK......",
      ".....KAAAaaAAAAAAARRRRRAAAAAAaaAAAK.....",
      ".....KAAaaAAAAAAAARRRRRAAAAAAAaaAAK.....",
      ".....KAAaAAAAAAAARRAAARRAAAAAAAaAAK.....",
      ".....KAAaKAAAAAARRAAAAARRAAAAAKaAAK.....",
      ".....KSSSKAAAAARRAAAAAAARRAAAAKSSSK.....",
      ".....KSSSKAAAAAAAAAAAAAAAAAAAAKSSSK.....",
      ".....KSSSKAAAAAAAAAAAAAAAAAAAAKSSSK.....",
      "......KKKKRRRRRRRRGGGGGRRRRRRRKKKK......",
      ".........KAAAAaAAAAAAAAAAaAAAAK.........",
    ];
  } else {
    torso = [
      "............KKKKKKKKKKKKKKKK............",
      ".........KKKAAAAAGGGWWGGGGAAAAKKK.......",
      ".......KKAAAAAAAAGGWWGGAAAAAAAAKK.......",
      "......KAAAAaAAAAAWWGGWWAAAAAaAAAAK......",
      ".....KAAAaaAAAAAAWWWWWWAAAAAAaaAAAK.....",
      ".....KAAaaAAAAAAAWWGGWWAAAAAAAaaAAK.....",
      ".....KAAaAAAAAAAAWWWWWWAAAAAAAAaAAK.....",
      ".....KAAaKAAAAAAAWWGGWWAAAAAAAKaAAK.....",
      ".....KSSSKAAAAAAAWWWWWWAAAAAAAKSSSK.....",
      ".....KSSSKAAAAAAAWWGGWWAAAAAAAKSSSK.....",
      ".....KSSSKAAAAAAAWWWWWWAAAAAAAKSSSK.....",
      "......KKKKGGGGGGGGGGGGGGGGGGGGKKKK......",
      ".........KBBBBaBBGGGGGGGBBaBBBBK........",
    ];
  }
  grid = paintOverlay(grid, 23, 0, torso);

  // Bagian Bawah (baris 36..49): bebas nub/hole 1px
  let lower;
  if (cfg.skirt) {
    lower = [
      ".........KBBBBBBbBBBBBBbBBBBBBBK........",
      "........KBBBBBBbBBBBBBBBbBBBBBBBK.......",
      "........KBBBbBBbBBBBBBBBbBBBbBBBK.......",
      "........KBBBbBBbBBBBBBBBbBBBbBBBK.......",
      "........KBBBbBBbBBBBBBBBbBBBbBBBK.......",
      "........KBBBbBBbBBBBBBBBbBBBbBBBK.......",
      "........KBBBbBBbBBBBBBBBbBBBbBBBK.......",
      "........KGGGGGGGGGGGGGGGGGGGGGGGK.......",
      "........KGGbbGGbbGGbbGGbbGGbbGGGK.......",
      "........KbbbbbbbbbbbbbbbbbbbbbbbK.......",
      ".........KKKKKKKKWWWWWWKKWWWWWWK........",
      "..............KKWWWWwwK..KwwWWWWKK......",
      "..............KDDDDDDDK..KDDDDDDDK......",
      "...............KKKKKKK....KKKKKKK.......",
    ];
  } else if (cfg.sarung) {
    lower = [
      ".........KBBBBGGGGGBBBBGGGGGBBBK........",
      ".........KBBbBBBBBBbBBBBBBBBbBBK........",
      ".........KBBBBGGGGGBBBBGGGGGBBBK........",
      ".........KBBbBBBBBBbBBBBBBBBbBBK........",
      ".........KBBbBBBBBBbBBBBBBBBbBBK........",
      ".........KbbbbbbbbbbbbbbbbbbbbbK........",
      "..........KPPPPPPPKKKKKKPPPPPPPK........",
      "..........KPPpPPPPK....KPPPPpPPK........",
      "..........KPPpPPPPK....KPPPPpPPK........",
      "..........KPPppPPPK....KPPPppPPK........",
      "..........KDDDDDDDK....KDDDDDDDK........",
      ".........KDDDDDDDDK....KDDDDDDDDK.......",
      ".........KddddddddK....KddddddddK.......",
      "..........KKKKKKKK......KKKKKKKK........",
    ];
  } else {
    lower = [
      ".........KPPPPPPPPPPPPPPPPPPPPPK........",
      ".........KPPpPPPPPPKKKKPPPPPPpPPK.......",
      ".........KPPpPPPPPPK..KPPPPPPpPPK.......",
      ".........KPPpPPPPPPK..KPPPPPPpPPK.......",
      ".........KPPpPPPPPPK..KPPPPPPpPPK.......",
      ".........KPPpPPPPPPK..KPPPPPPpPPK.......",
      ".........KPPpPPPPPPK..KPPPPPPpPPK.......",
      ".........KPPpPPPPPPK..KPPPPPPpPPK.......",
      ".........KPPppPPPPPK..KPPPPPppPPK.......",
      ".........KPPppPPPPPK..KPPPPPppPPK.......",
      ".........KDDDDDDDDDK..KDDDDDDDDDK.......",
      "........KDDDDDDDDDDK..KDDDDDDDDDDK......",
      "........KddddddddddK..KddddddddddK......",
      ".........KKKKKKKKKK....KKKKKKKKKK.......",
    ];
  }
  grid = paintOverlay(grid, 36, 0, lower);

  // Kakek Gen: tongkat menempel langsung ke tangan kanan (bebas nub/hole)
  if (cfg.cane) {
    grid = paintOverlay(grid, 30, 0, [
      "...KKK..................................",
      "..KGGGK.................................",
      "..KDDKK.................................",
      "..KDDDK.................................",
      "..KDDK..................................",
      "..KDDK..................................",
      "..KDDK..................................",
      "..KDDK..................................",
      "..KDDK..................................",
      "..KDDK..................................",
      "..KDDK..................................",
      "..KDDK..................................",
      "..KDDK..................................",
      "..KDDK..................................",
      "..KDDK..................................",
      "..KDDK..................................",
      "..KDDK..................................",
      "..KDDK..................................",
      "..KDDK..................................",
      "...KK...................................",
    ]);
  }

  // Ibu Sari: keranjang menempel rapat ke lengan kiri (bebas nub/hole)
  if (cfg.basket) {
    grid = paintOverlay(grid, 30, 0, [
      ".................................KKKKKK.",
      "................................KNNNNnnK",
      "................................KNNnIIIn",
      "................................KCCCCCCK",
      "................................KCcCCcCK",
      "................................KCCCCCCK",
      "................................KCcCCcCK",
      ".................................KKKKKK.",
    ]);
  }

  // Perbaiki koneksi kerah kerudung agar tidak ada 1px lubang/nub di sisi dagu
  if (cfg.head === "kerudung") {
    grid = paintOverlay(grid, 16, 0, [
      ".......KTTKXXSSSSSSSSSSSSXXKTTK.........",
      "........KTTKSSSSSMMMMSSSSSKTTK..........",
    ]);
  }

  // Rapikan ujung ekor bandana Nelayan & Bandit agar bebas nub 1px
  if (cfg.head === "bandana") {
    grid = paintOverlay(grid, 5, 0, [
      ".........KRRRRRRRRRRRRRRRRRRRRK.........",
      ".........KRRRRrRRRRRRRRRRrRRRRK.........",
    ]);
  }

  return spr(grid, { ...BASE_PAL, ...cfg.pal });
}

function makeMuseOutfit(topHex, topSh, botHex, botSh, accHex, accSh) {
  return spr(MUSE_ROWS, {
    ...BASE_PAL,
    I: topHex, i: topSh,
    R: botHex, r: botSh,
    G: accHex, g: accSh,
    U: topHex, u: topSh,
  });
}
function makeHanaOutfit(topHex, topSh, _botHex, _botSh, accHex, accSh, sashHex, sashSh) {
  return spr(HANA_ROWS, {
    ...BASE_PAL,
    W: topHex, w: topSh,
    R: sashHex, r: sashSh,
    G: accHex, g: accSh,
  });
}

// =====================================================================
// 4. 9 SEL ATLAS 3D (16x16 -> 64x64 dense preview)
//    Base 16x16 dijaga <= 5 warna netral untuk TX_CLOTH/KARAWO/SARUNG
//    supaya setelah detail_dir() di atlas.rs tetap <= 16 warna!
// =====================================================================
function makeAtlasCell16(name) {
  const b = new P.Buf(16, 16);
  const INK = "#120f1c", SKIN = "#facaa1", SKIN_SH = "#df9e72";
  const CREAM = "#faf8f0", BLUSH = "#f59e9e";
  const GOLD = "#f0be4a", GOLD_SH = "#a87c2a";
  const psetHex = (x, y, hx) => b.pset(x, y, hex(hx));

  if (name === "TX_FACE") {
    for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) {
      const eye = (x >= 3 && x <= 5 && y >= 6 && y <= 10) || (x >= 10 && x <= 12 && y >= 6 && y <= 10);
      if (eye) {
        if (y === 6) psetHex(x, y, INK);
        else if ((x === 3 || x === 10) && y === 7) psetHex(x, y, CREAM);
        else if ((x % 7 === 4 && y >= 7 && y <= 9) || y === 10) psetHex(x, y, "#4068c4");
        else psetHex(x, y, INK);
      } else if (((x >= 3 && x <= 5) || (x >= 10 && x <= 12)) && y === 5) psetHex(x, y, "#4a363c");
      else if (x === 8 && y === 10) psetHex(x, y, SKIN_SH);
      else if ((y === 12 && x >= 7 && x <= 8) || (y === 11 && (x === 6 || x === 9))) psetHex(x, y, "#b25850");
      else if (y === 11 && ((x >= 1 && x <= 3) || (x >= 12 && x <= 14)) && (x + y) % 2 === 0) psetHex(x, y, BLUSH);
      else if (y <= 1 || y === 15) psetHex(x, y, SKIN_SH);
      else psetHex(x, y, SKIN);
    }
  } else if (name === "TX_FACE_F") {
    for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) {
      const eye = (x >= 3 && x <= 5 && y >= 6 && y <= 10) || (x >= 10 && x <= 12 && y >= 6 && y <= 10);
      if (eye) {
        if (y === 6) psetHex(x, y, INK);
        else if ((x === 3 || x === 10) && y === 7) psetHex(x, y, CREAM);
        else if ((x % 7 === 4 && y >= 7 && y <= 9) || y === 10) psetHex(x, y, "#9e3d7a");
        else psetHex(x, y, INK);
      } else if ((x === 2 || x === 13) && y === 6) psetHex(x, y, INK);
      else if (((x >= 3 && x <= 5) || (x >= 10 && x <= 12)) && y === 5) psetHex(x, y, "#5a3228");
      else if (x === 8 && y === 10) psetHex(x, y, SKIN_SH);
      else if (y === 12 && x >= 7 && x <= 8) psetHex(x, y, "#c45c5a");
      else if (y === 11 && ((x >= 1 && x <= 3) || (x >= 12 && x <= 14))) psetHex(x, y, BLUSH);
      else if (y <= 1 || y === 15) psetHex(x, y, SKIN_SH);
      else psetHex(x, y, SKIN);
    }
  } else if (name === "TX_FACE_OLD") {
    for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) {
      const eye = (x >= 3 && x <= 5 && y >= 7 && y <= 9) || (x >= 10 && x <= 12 && y >= 7 && y <= 9);
      if (eye) {
        if ((x === 3 || x === 10) && y === 7) psetHex(x, y, CREAM);
        else psetHex(x, y, INK);
      } else if (((x >= 2 && x <= 5) || (x >= 10 && x <= 13)) && y === 5) psetHex(x, y, "#d0d4de");
      else if (y === 3 && x >= 4 && x <= 11 && x % 2 === 0) psetHex(x, y, SKIN_SH);
      else if (x === 8 && y === 10) psetHex(x, y, SKIN_SH);
      else if (y === 12 && x >= 6 && x <= 9) psetHex(x, y, "#9e5e56");
      else if (y <= 1 || y === 15) psetHex(x, y, SKIN_SH);
      else psetHex(x, y, SKIN);
    }
  } else if (name === "TX_CLOTH") {
    // 5 warna dasar bersih (aman dari batas 16 sesudah detail_dir)
    for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) {
      if (y <= 1 && Math.abs(x - 8) <= y + 1) psetHex(x, y, "#727082");
      else if (y === 2 && Math.abs(x - 8) === 2) psetHex(x, y, "#727082");
      else if (y >= 11 && y <= 13) psetHex(x, y, x >= 7 && x <= 9 ? "#727082" : "#b0aebe");
      else if (y === 15) psetHex(x, y, "#b0aebe");
      else if (x >= 6 && x <= 9 && y >= 3 && y <= 10) {
        const d = Math.abs(x - 7.5) + Math.abs((y % 4) - 1.5);
        psetHex(x, y, d < 1.8 ? "#ffffff" : "#d8d6e2");
      } else psetHex(x, y, "#f4f3f8");
    }
  } else if (name === "TX_CLOTH_BACK") {
    for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) {
      if (y >= 11 && y <= 13) psetHex(x, y, x >= 6 && x <= 9 ? "#ffffff" : "#b0aebe");
      else if (y >= 14 && (x === 6 || x === 9)) psetHex(x, y, "#d8d6e2");
      else if (x >= 6 && x <= 9 && y >= 2 && y <= 9 && (x + y) % 2 === 0) psetHex(x, y, "#d8d6e2");
      else psetHex(x, y, "#f4f3f8");
    }
  } else if (name === "TX_SKIRT") {
    for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) {
      if (y === 15) psetHex(x, y, "#b0aebe");
      else if (y === 13 || y === 14) psetHex(x, y, (x + y) % 2 === 0 ? "#ffffff" : "#c6c4d2");
      else if (x % 3 === 0) psetHex(x, y, "#c6c4d2");
      else psetHex(x, y, "#f4f3f8");
    }
  } else if (name === "TX_KARAWO") {
    for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) {
      const manh = Math.abs((x % 8) - 3.5) + Math.abs((y % 8) - 3.5);
      if (manh <= 1.2) psetHex(x, y, "#ffffff");
      else if (Math.abs(manh - 3.0) < 0.8) psetHex(x, y, "#b8b6c6");
      else if (x % 8 === 0 || y % 8 === 0) psetHex(x, y, "#dad8e4");
      else psetHex(x, y, "#f4f3f8");
    }
  } else if (name === "TX_UPPIA") {
    const UP0 = "#6b431f", UP1 = "#9e6834", UP2 = "#c98f50", UP3 = "#e8bc79";
    for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) {
      const u = (x + y) % 4, v = (x - y + 16) % 4;
      if (y === 14 || y === 15) psetHex(x, y, y === 14 ? GOLD : GOLD_SH);
      else if (u === 0 || v === 0) psetHex(x, y, UP0);
      else if (u === 1 && v === 2) psetHex(x, y, UP3);
      else if ((x + y) % 2 === 0) psetHex(x, y, UP2);
      else psetHex(x, y, UP1);
    }
  } else if (name === "TX_SARUNG") {
    for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) {
      if (x % 8 === 0 || y % 8 === 0) psetHex(x, y, "#ffffff");
      else if (x % 8 === 4 || y % 8 === 4) psetHex(x, y, "#b8b6c6");
      else if (((x >> 2) + (y >> 2)) % 2 === 0) psetHex(x, y, "#dad8e4");
      else psetHex(x, y, "#eeedf5");
    }
  }
  return b;
}

function toDense64(b16) {
  const out = b16.scaled(4);
  for (let y = 0; y < 64; y++) {
    for (let x = 0; x < 64; x++) {
      if ((x >> 1) % 4 === 0 && (y >> 1) % 4 === 0) {
        const c = out.get(x, y);
        const [r, g, b] = P.unpack(c);
        out.pset(x, y, [
          Math.max(0, Math.round(r * 0.90)),
          Math.max(0, Math.round(g * 0.90)),
          Math.min(255, Math.round(b * 0.94 + 4)),
          255,
        ]);
      }
    }
  }
  return out;
}

// =====================================================================
// 5. MOCKUP KAMERA MIRING ~55 DERAJAT
// =====================================================================
function makeObliqueMockup() {
  const W = 310, H = 96;
  const b = new P.Buf(W, H);
  b.rect(0, 0, W, H, [208, 198, 174, 255]);
  for (let y = 0; y < H; y += 12) b.line(0, y, W, y, [186, 176, 152, 255]);
  for (let x = 0; x < W; x += 24) b.line(x, 0, x, H, [186, 176, 152, 255]);

  const figs = [
    { name: "MUSE", x: 34, top: "#2d56ad", bot: "#1c213b", acc: "#f0be4a", hat: "paluwala", skin: "#e8b384" },
    { name: "HANA", x: 94, top: "#f7f0e2", bot: "#cc3340", acc: "#f0be4a", hat: "biliu", skin: "#e8b384" },
    { name: "GEN", x: 154, top: "#2a7d4a", bot: "#282238", acc: "#f0be4a", hat: "uppia", skin: "#e8b384", beard: true, cane: true },
    { name: "SARI", x: 214, top: "#6d388f", bot: "#44205e", acc: "#277d75", hat: "kerudung", skin: "#e8b384", basket: true },
    { name: "BIMO", x: 274, top: "#2a7d4a", bot: "#47352c", acc: "#cc3340", hat: "nipa", skin: "#e8b384" },
  ];

  for (const f of figs) {
    const cx = f.x, by = 78;
    b.blob(cx, by + 1, 13, [96, 88, 76, 255]);
    b.rect(cx - 7, by - 14, cx + 7, by, hex(f.bot));
    if (f.hat === "biliu" || f.hat === "kerudung") b.rect(cx - 8, by - 4, cx + 8, by - 1, hex(f.acc));
    b.rect(cx - 8, by - 30, cx + 8, by - 14, hex(f.top));
    b.rect(cx - 2, by - 29, cx + 2, by - 17, hex("#faf8f0"));
    b.rect(cx - 8, by - 17, cx + 8, by - 14, hex(f.acc));
    b.rect(cx - 12, by - 29, cx - 8, by - 18, hex(f.top));
    b.rect(cx + 8, by - 29, cx + 12, by - 18, hex(f.top));
    b.rect(cx - 12, by - 18, cx - 9, by - 15, hex(f.skin));
    b.rect(cx + 9, by - 18, cx + 12, by - 15, hex(f.skin));

    if (f.hat === "kerudung") {
      b.rect(cx - 10, by - 50, cx + 10, by - 30, hex(f.acc));
      b.rect(cx - 7, by - 45, cx + 7, by - 33, hex(f.skin));
      b.rect(cx - 4, by - 41, cx - 2, by - 39, hex("#1d1529"));
      b.rect(cx + 2, by - 41, cx + 4, by - 39, hex("#1d1529"));
    } else {
      b.rect(cx - 8, by - 48, cx + 8, by - 31, hex(f.skin));
      b.rect(cx - 5, by - 41, cx - 3, by - 38, hex("#1d1529"));
      b.rect(cx + 3, by - 41, cx + 5, by - 38, hex("#1d1529"));
      b.rect(cx - 5, by - 41, cx - 4, by - 40, hex("#f7f0e2"));
      b.rect(cx + 3, by - 41, cx + 4, by - 40, hex("#f7f0e2"));
      if (f.beard) b.rect(cx - 6, by - 35, cx + 6, by - 27, hex("#9ba3b5"));
    }

    if (f.hat === "paluwala") {
      b.rect(cx - 9, by - 54, cx + 9, by - 46, hex("#6d388f"));
      b.rect(cx - 11, by - 52, cx + 11, by - 48, hex("#f0be4a"));
      b.rect(cx - 3, by - 58, cx + 3, by - 48, hex("#f0be4a"));
    } else if (f.hat === "biliu") {
      b.rect(cx - 9, by - 51, cx + 9, by - 46, hex("#4f2d27"));
      b.rect(cx - 10, by - 57, cx + 10, by - 50, hex("#f0be4a"));
      b.rect(cx - 4, by - 61, cx + 4, by - 53, hex("#cc3340"));
      b.rect(cx - 2, by - 62, cx + 2, by - 57, hex("#f0be4a"));
    } else if (f.hat === "uppia") {
      b.rect(cx - 9, by - 56, cx + 9, by - 46, hex("#b88248"));
      b.rect(cx - 9, by - 48, cx + 9, by - 46, hex("#f0be4a"));
    } else if (f.hat === "nipa") {
      b.rect(cx - 15, by - 50, cx + 15, by - 46, hex("#ebd196"));
      b.rect(cx - 9, by - 55, cx + 9, by - 49, hex("#a88147"));
      b.rect(cx - 9, by - 51, cx + 9, by - 49, hex("#cc3340"));
    }
    if (f.cane) b.rect(cx - 14, by - 24, cx - 12, by, hex("#7d5129"));
    if (f.basket) {
      b.rect(cx + 12, by - 22, cx + 19, by - 12, hex("#b88248"));
      b.rect(cx + 13, by - 25, cx + 18, by - 22, hex("#2a7d4a"));
    }
    P.text(b, cx - f.name.length * 2, 85, f.name, hex("#1d1529"), 1);
  }
  return b;
}

const museOld = decodeOldSprite("muse_front_idle");
const hanaOld = decodeOldSprite("hana_front_idle");
const museNew = spr(MUSE_ROWS, BASE_PAL);
const hanaNew = spr(HANA_ROWS, BASE_PAL);

const npcs = [
  {
    label: "KAKEK GEN (UPPIA)",
    buf: buildNpcSprite({
      head: "uppia", old: true, beard: true, cane: true, sarung: true,
      pal: { A: "#2a7d4a", a: "#194d32", B: "#282238", b: "#4f496b" },
    }),
  },
  {
    label: "IBU SARI (KERUDUNG)",
    buf: buildNpcSprite({
      head: "kerudung", female: true, skirt: true, basket: true,
      pal: { A: "#6d388f", a: "#44205e", B: "#4a2268", b: "#2c1340", T: "#277d75", t: "#174b4d" },
    }),
  },
  {
    label: "PAK BIMO (NIPA)",
    buf: buildNpcSprite({
      head: "nipa", sarung: true,
      pal: { A: "#2a7d4a", a: "#194d32", B: "#b85c2e", b: "#783519" },
    }),
  },
  {
    label: "PETANI (NIPA)",
    buf: buildNpcSprite({
      head: "nipa", sarung: true,
      pal: { A: "#4d7838", a: "#2e4d21", B: "#7d5836", b: "#4f341c" },
    }),
  },
  {
    label: "NELAYAN (TOMINI)",
    buf: buildNpcSprite({
      head: "bandana", sarung: true,
      pal: { A: "#2d56ad", a: "#1c3370", B: "#1e4b6e", b: "#112b42", R: "#ebd196", r: "#a88147" },
    }),
  },
  {
    label: "GURU (KARAWO)",
    buf: buildNpcSprite({
      head: "uppia",
      pal: { A: "#e6decb", a: "#b5ac98", R: "#8f2c38", r: "#5e1822" },
    }),
  },
  {
    label: "PENJAGA MASJID",
    buf: buildNpcSprite({
      head: "peci", sarung: true,
      pal: { A: "#f7f0e2", a: "#cfc5b8", B: "#2a7d4a", b: "#194d32" },
    }),
  },
  {
    label: "MAHASISWA UNG",
    buf: buildNpcSprite({
      head: "hair", almamater: true,
      pal: { A: "#5e2d7d", a: "#391952" },
    }),
  },
  {
    label: "PEDAGANG (CELEMEK)",
    buf: buildNpcSprite({
      head: "kerudung", female: true, apron: true, skirt: true,
      pal: { A: "#bd6738", a: "#7d3e1e", B: "#6b382e", b: "#42201b", T: "#cc3340", t: "#851c2c" },
    }),
  },
  {
    label: "LANSIA (UPPIA)",
    buf: buildNpcSprite({
      head: "uppia", old: true, sarung: true,
      pal: { A: "#5e6a87", a: "#3a4359", B: "#3a2d47", b: "#231a2e" },
    }),
  },
  {
    label: "BANDIT (HOSTILE)",
    buf: buildNpcSprite({
      head: "bandana", hostile: true, bandolier: true,
      pal: { A: "#35283d", a: "#1f1626", R: "#d92b36", r: "#8a1520" },
    }),
  },
];

console.log("=== METRIK KARAKTER (Codixel edgeCheck + colorCount) ===");
for (const [label, buf] of [["MUSE_NEW", museNew], ["HANA_NEW", hanaNew], ...npcs.map((n) => [n.label, n.buf])]) {
  const ec = P.edgeCheck(buf);
  const cc = P.colorCount(buf);
  console.log(
    `${label.padEnd(20)} | ${buf.w}x${buf.h} | warna: ${String(cc.length).padStart(2)} | ` +
    `topColorShare: ${(cc[0].share * 100).toFixed(1)}% | ` +
    `nubs:${ec.nubs.length} strips:${ec.strips.length} holes:${ec.holes.length}`
  );
}

const museOutfits = [
  { label: "1.TAKOWA BIRU", buf: makeMuseOutfit("#2d56ad", "#1c3370", "#cc3340", "#851c2c", "#f0be4a", "#b87a28") },
  { label: "2.PALUWALA MERAH", buf: makeMuseOutfit("#b82c38", "#781824", "#30395c", "#1c213b", "#f0be4a", "#b87a28") },
  { label: "3.KARAWO HIJAU", buf: makeMuseOutfit("#2a7d4a", "#194d32", "#7d5129", "#4f3218", "#f0be4a", "#b87a28") },
  { label: "4.ADAT UNGU EMAS", buf: makeMuseOutfit("#6d388f", "#44205e", "#282238", "#161221", "#f8d463", "#b87a28") },
];
const hanaOutfits = [
  { label: "1.KARAWO PUTIH", buf: makeHanaOutfit("#f7f0e2", "#cfc5b8", "#cc3340", "#851c2c", "#f0be4a", "#b87a28", "#cc3340", "#851c2c") },
  { label: "2.BILIU UNGU EMAS", buf: makeHanaOutfit("#ebd9f7", "#b99ad1", "#6d388f", "#44205e", "#f8d463", "#b87a28", "#6d388f", "#44205e") },
  { label: "3.TELUK TOMINI", buf: makeHanaOutfit("#e6f2fa", "#a8c7e0", "#2d56ad", "#1c3370", "#f0be4a", "#b87a28", "#277d75", "#174b4d") },
  { label: "4.MOYIDU DAUN", buf: makeHanaOutfit("#f2f7e8", "#c0cfa8", "#2a7d4a", "#194d32", "#f0be4a", "#b87a28", "#2a7d4a", "#194d32") },
];

const atlasNames = [
  "TX_FACE", "TX_FACE_F", "TX_FACE_OLD",
  "TX_CLOTH", "TX_CLOTH_BACK", "TX_SKIRT",
  "TX_KARAWO", "TX_UPPIA", "TX_SARUNG",
];
console.log("\n=== METRIK SEL ATLAS 3D (Batas maks 16 warna per sel) ===");
const atlasCells = atlasNames.map((name) => {
  const b16 = makeAtlasCell16(name);
  const b64 = toDense64(b16);
  const cc = P.colorCount(b64);
  console.log(`${name.padEnd(15)} | 64x64 dense | warna: ${cc.length} ${cc.length <= 16 ? "OK" : "OVER"}`);
  return { name, b64 };
});

const BG = [220, 224, 230, 255];
const rowHeroes = P.sheet([
  { buf: padCenter(museOld, 48, 64, BG), label: "LAMA: MUSE 1X", scale: 1 },
  { buf: museOld, label: "LAMA: MUSE 3X", scale: 3 },
  { buf: padCenter(museNew, 48, 64, BG), label: "BARU: MUSE 1X", scale: 1 },
  { buf: museNew, label: "BARU: MUSE HULONTALO 4X", scale: 4 },
  { buf: padCenter(hanaOld, 48, 64, BG), label: "LAMA: HANA 1X", scale: 1 },
  { buf: hanaOld, label: "LAMA: HANA 3X", scale: 3 },
  { buf: padCenter(hanaNew, 48, 64, BG), label: "BARU: HANA 1X", scale: 1 },
  { buf: hanaNew, label: "BARU: HANA BILIU 4X", scale: 4 },
], { cols: 8, gap: 12, labelScale: 2 });

const rowOutfits = P.sheet([
  ...museOutfits.map((o) => ({ buf: o.buf, label: "MUSE " + o.label, scale: 2 })),
  ...hanaOutfits.map((o) => ({ buf: o.buf, label: "HANA " + o.label, scale: 2 })),
], { cols: 8, gap: 10, labelScale: 1 });

const rowHub = P.sheet([
  { buf: padCenter(npcs[0].buf, 40, 56, BG), label: "GEN 1X", scale: 1 },
  { buf: npcs[0].buf, label: npcs[0].label + " 4X", scale: 4 },
  { buf: padCenter(npcs[1].buf, 40, 56, BG), label: "SARI 1X", scale: 1 },
  { buf: npcs[1].buf, label: npcs[1].label + " 4X", scale: 4 },
  { buf: padCenter(npcs[2].buf, 40, 56, BG), label: "BIMO 1X", scale: 1 },
  { buf: npcs[2].buf, label: npcs[2].label + " 4X", scale: 4 },
], { cols: 6, gap: 12, labelScale: 2 });

const rowVillagers = P.sheet(
  npcs.slice(3).map((n) => ({ buf: n.buf, label: n.label, scale: 3 })),
  { cols: 8, gap: 10, labelScale: 1 }
);

const rowVillagers1x = P.sheet(
  npcs.map((n) => ({ buf: padCenter(n.buf, 40, 56, BG), label: n.label.split(" ")[0] + " 1X", scale: 1 })),
  { cols: 11, gap: 10, labelScale: 1 }
);

const rowAtlas = P.sheet(
  atlasCells.map((c) => ({ buf: c.b64, label: c.name, scale: 2 })),
  { cols: 9, gap: 10, labelScale: 1 }
);

const rowVoxelMockup = P.sheet([
  { buf: makeObliqueMockup(), label: "MOCKUP KAMERA 55 DEG: SILUET VOXEL GORONTALO + KERUDUNG WAJAH UTUH", scale: 3 },
], { cols: 1, gap: 8, labelScale: 2 });

const master = P.sheet([
  { buf: rowHeroes, label: "1. HERO: LAMA VS BARU (MUSE HULONTALO + HANA BILIU)", scale: 1 },
  { buf: rowOutfits, label: "2. KOLEKSI 4 OUTFIT GORONTALO PER HERO", scale: 1 },
  { buf: rowHub, label: "3. NPC HUB: KAKEK GEN (UPPIA) + IBU SARI (KERUDUNG) + PAK BIMO", scale: 1 },
  { buf: rowVillagers, label: "4. WARGA DESA (6 PERAN) + LANSIA + BANDIT (3X)", scale: 1 },
  { buf: rowVillagers1x, label: "5. UJI KETERBACAAN SKALA 1X (SELURUH NPC)", scale: 1 },
  { buf: rowAtlas, label: "6. SEL ATLAS 3D 64X64 DENSE (MAKS 16 WARNA/SEL: 3 SEL BARU KARAWO/UPPIA/SARUNG)", scale: 1 },
  { buf: rowVoxelMockup, label: "7. PREVIEW KAMERA 55 DERAJAT IN-GAME", scale: 1 },
], { cols: 1, gap: 18, labelScale: 2 });

const outPath = path.join(__dirname, "karakter-gorontalo.png");
P.save(master, outPath);
console.log(`\nSaved preview: ${outPath} (${master.w}x${master.h})`);
