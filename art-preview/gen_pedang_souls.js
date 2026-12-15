// Preview Codixel: Upgrade Pedang & Tameng Ala Dark Souls (Tier 0..3 + VFX + Skill)
// - Tier 0..3: Baja Tempa -> Ksatria -> Ksatria Gelap -> Raja Abu (Cinder)
// - Kite Shield berlapis besi-indigo & boss emas + rune aktif Tameng
// - Slash Ribbon 3 lapis (Cinder Finisher, Abyssal 2-Tangan, Riposte Flash)
// - 3 Skill VFX: Tameng/Perseverance, Tusuk/Piercing Fang, Anti-Sihir/Darkmoon Vow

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

function drawTierSwordAndShield(tier, label) {
  const W = 56, H = 72;
  const b = new P.Buf(W, H);
  b.rect(0, 0, W, H, [20, 18, 28, 255]);

  // Warna tier Dark Souls
  const bladeEdge = tier === 3 ? "#fff2c6" : tier === 2 ? "#e8ecff" : "#dce6f5";
  const bladeCore = tier === 3 ? "#c96f32" : tier === 2 ? "#6f639e" : tier === 1 ? "#8aa2c8" : "#6c7a91";
  const fullerCol = tier === 3 ? "#4a1b14" : tier === 2 ? "#251d3d" : "#2d3548";
  const guardCol = tier >= 2 ? "#f0be4a" : "#9ba3b5";
  const guardShade = tier >= 2 ? "#8c5620" : "#4b5263";
  const runeCol = tier === 3 ? "#ff8c2e" : tier === 2 ? "#b66eff" : "#5ee0ff";

  // Pedang di kiri (x=18)
  const sx = 18;
  // Bilah lebar bertaper + fuller gelap + tepi tajam
  b.rect(sx - 2, 10, sx + 3, 48, hex(bladeCore));
  b.rect(sx - 3, 14, sx - 2, 48, hex(bladeEdge));
  b.rect(sx + 2, 14, sx + 3, 48, hex(bladeEdge));
  b.rect(sx, 18, sx + 1, 47, hex(fullerCol));
  // Puncak lancip
  b.rect(sx - 1, 7, sx + 2, 11, hex(bladeEdge));
  b.pset(sx, 5, hex(bladeEdge));
  b.pset(sx, 6, hex(bladeEdge));

  // Crossguard bersayap (lebih sangar tiap tier)
  const wing = 5 + tier;
  b.rect(sx - wing, 48, sx + wing + 1, 51, hex(guardCol));
  b.rect(sx - wing, 50, sx + wing + 1, 52, hex(guardShade));
  // Tanduk miring atas untuk Tier 2+
  if (tier >= 2) {
    b.line(sx - wing, 48, sx - wing - 3, 44, hex(guardCol));
    b.line(sx + wing, 48, sx + wing + 3, 44, hex(guardCol));
  }
  // Gagang & pommel berduri
  b.rect(sx - 1, 52, sx + 2, 61, hex("#4f2326"));
  b.rect(sx - 2, 61, sx + 3, 64, hex(guardCol));
  b.pset(sx, 65, hex(guardCol));

  // Permata / Rune sepanjang fuller + api Cinder di Tier 3
  for (let k = 0; k < tier; k++) {
    const ry = 42 - k * 8;
    b.rect(sx - 1, ry, sx + 2, ry + 3, hex(runeCol));
    b.pset(sx, ry + 1, hex("#ffffff"));
  }
  if (tier === 3) {
    // Lidah api Cinder tipis di sepanjang bilah
    for (let y = 12; y < 44; y += 6) {
      b.pset(sx - 4, y, hex("#ff6a26"));
      b.pset(sx + 4, y - 2, hex("#ffaa38"));
      b.pset(sx - 5, y - 1, hex("#ffd670"));
    }
  }

  // Kite Shield di kanan (x=40)
  const kx = 40;
  b.poly([[kx - 9, 28], [kx + 9, 28], [kx + 8, 44], [kx, 54], [kx - 8, 44]], hex("#2e2645"));
  b.poly([[kx - 7, 30], [kx + 7, 30], [kx + 6, 43], [kx, 51], [kx - 6, 43]], hex("#46386b"));
  // Rim logam/emas + salib pelindung + boss tengah
  b.line(kx - 9, 28, kx + 9, 28, hex(guardCol));
  b.line(kx - 9, 28, kx - 8, 44, hex(guardCol));
  b.line(kx + 9, 28, kx + 8, 44, hex(guardCol));
  b.line(kx - 8, 44, kx, 54, hex(guardShade));
  b.line(kx + 8, 44, kx, 54, hex(guardShade));
  b.rect(kx - 1, 31, kx + 2, 48, hex(guardCol));
  b.rect(kx - 6, 37, kx + 7, 39, hex(guardCol));
  b.rect(kx - 2, 36, kx + 3, 41, hex(tier >= 1 ? runeCol : "#f0be4a"));

  P.text(b, 4, 67, label, hex("#e8e4f0"), 1);
  return b;
}

function drawVfxCard(title, kind) {
  const W = 112, H = 72;
  const b = new P.Buf(W, H);
  b.rect(0, 0, W, H, [18, 16, 26, 255]);
  const cx = 56, cy = 40;
  if (kind === "cinder") {
    // Busur 3 lapis Cinder Finisher + percikan bara
    for (let a = -1.6; a <= 1.6; a += 0.04) {
      const r0 = 32, r1 = 27, r2 = 22;
      b.pset(Math.round(cx + Math.cos(a) * r0), Math.round(cy + Math.sin(a) * r0 * 0.65), hex("#fff4cc"));
      b.pset(Math.round(cx + Math.cos(a) * r1), Math.round(cy + Math.sin(a) * r1 * 0.65), hex("#ff7b29"));
      b.pset(Math.round(cx + Math.cos(a) * r2), Math.round(cy + Math.sin(a) * r2 * 0.65), hex("#9e221b"));
    }
    for (let i = 0; i < 12; i++) {
      const a = -1.3 + i * 0.24;
      b.pset(Math.round(cx + Math.cos(a) * 37), Math.round(cy + Math.sin(a) * 24 - (i % 3) * 3), hex("#ffd166"));
    }
  } else if (kind === "thrust") {
    // Tusuk Penembus (Piercing Fang): koridor lance + cincin kejut spiral
    b.line(22, cy, 94, cy, hex("#ffffff"));
    b.line(22, cy - 1, 90, cy - 1, hex("#75e6ff"));
    b.line(22, cy + 1, 90, cy + 1, hex("#75e6ff"));
    b.line(26, cy - 5, 76, cy - 1, hex("#3c78d8"));
    b.line(26, cy + 5, 76, cy + 1, hex("#3c78d8"));
    b.ring(84, cy, 8, 2, hex("#a8f2ff"));
  } else if (kind === "perseverance") {
    // Skill 1: Tameng / Perseverance (cincin rune + shockwave tolak)
    b.ring(cx, cy + 4, 23, 2, hex("#5ee0ff"));
    b.ring(cx, cy + 4, 17, 2, hex("#f0be4a"));
    b.ring(cx, cy + 4, 11, 2, hex("#ffffff"));
    for (let i = 0; i < 8; i++) {
      const a = i * Math.PI / 4;
      b.rect(Math.round(cx + Math.cos(a) * 20) - 1, Math.round(cy + 4 + Math.sin(a) * 20) - 1,
             Math.round(cx + Math.cos(a) * 20) + 2, Math.round(cy + 4 + Math.sin(a) * 20) + 2, hex("#ffe48f"));
    }
  } else {
    // Skill 2: Anti-Sihir / Darkmoon Vow (pusaran ungu-perak + pecah proyektil)
    b.ring(cx, cy + 4, 24, 2, hex("#9c5ee8"));
    b.ring(cx, cy + 4, 16, 2, hex("#e6d4ff"));
    for (let i = 0; i < 10; i++) {
      const a = i * Math.PI / 5;
      b.line(Math.round(cx + Math.cos(a) * 14), Math.round(cy + 4 + Math.sin(a) * 14),
             Math.round(cx + Math.cos(a + 0.3) * 28), Math.round(cy + 4 + Math.sin(a + 0.3) * 20), hex("#c99cff"));
    }
  }
  P.text(b, 4, 5, title, hex("#f0be4a"), 1);
  return b;
}

const rowTiers = P.sheet([
  { buf: drawTierSwordAndShield(0, "T0 BAJA"), label: "TIER 0", scale: 3 },
  { buf: drawTierSwordAndShield(1, "T1 KSATRIA"), label: "TIER 1", scale: 3 },
  { buf: drawTierSwordAndShield(2, "T2 GELAP"), label: "TIER 2", scale: 3 },
  { buf: drawTierSwordAndShield(3, "T3 CINDER"), label: "TIER 3", scale: 3 },
], { cols: 4, gap: 12, labelScale: 2 });

const rowVfx = P.sheet([
  { buf: drawVfxCard("CINDER FINISHER", "cinder"), label: "TEBASAN + 2T", scale: 2 },
  { buf: drawVfxCard("PIERCING FANG", "thrust"), label: "TUSUK KORIDOR", scale: 2 },
  { buf: drawVfxCard("PERSEVERANCE", "perseverance"), label: "SKILL 1 TAMENG", scale: 2 },
  { buf: drawVfxCard("DARKMOON VOW", "vow"), label: "SKILL 2 ANTI-SIHIR", scale: 2 },
], { cols: 2, gap: 12, labelScale: 2 });

const sheet = P.sheet([
  { buf: rowTiers, label: "PEDANG + KITE SHIELD DARK SOULS (TIER 0..3)", scale: 1 },
  { buf: rowVfx, label: "EFEK TEBASAN + TUSUK + SKILL RUNE", scale: 1 },
], { cols: 1, gap: 16, labelScale: 2 });

const outPath = path.join(__dirname, "pedang-darksouls.png");
P.save(sheet, outPath);
console.log("Saved preview:", outPath, sheet.w + "x" + sheet.h);
