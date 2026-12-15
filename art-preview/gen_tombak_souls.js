// Preview Codixel: Upgrade Tombak Dragonslayer Dark Souls (Tier 0..3 + VFX + Skill)
// - Tier 0..3: Tombak Besi -> Partizan -> Kesatria Gelap -> Naga Petir (Dragonslayer)
// - Kite Shield pelindung 1-Tangan per tier
// - 4 VFX/Skill: Dragonspike (Tusuk+Partizan), Terjang Charge, Rage Warcry, Naga Petir Finisher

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

function drawTierSpearAndShield(tier, label) {
  const W = 58, H = 74;
  const b = new P.Buf(W, H);
  b.rect(0, 0, W, H, [20, 18, 28, 255]);

  const headEdge = tier === 3 ? "#fff3c8" : tier === 2 ? "#e8ecff" : "#dce6f5";
  const headCore = tier === 3 ? "#e09a3c" : tier === 2 ? "#7368a4" : tier === 1 ? "#8ea8d0" : "#707f96";
  const shaftCol = tier >= 2 ? "#3b324a" : "#7c5434";
  const trimCol = tier >= 2 ? "#f0be4a" : "#9ba3b5";
  const trimShade = tier >= 2 ? "#8c5620" : "#4b5263";
  const runeCol = tier === 3 ? "#ffae38" : tier === 2 ? "#ff6838" : "#5ee0ff";

  // Poros tombak Dragonslayer (x=18, panjang penuh vertical 5..64)
  const sx = 18;
  b.rect(sx - 1, 18, sx + 2, 62, hex(shaftCol));
  // Butt-spike penyeimbang bawah + cincin logam
  b.rect(sx - 2, 57, sx + 3, 60, hex(trimCol));
  if (tier >= 2) {
    b.rect(sx - 1, 61, sx + 2, 64, hex(headEdge));
    b.pset(sx, 65, hex(headEdge));
  }

  // Mata tombak daun/berlian lebar
  b.poly([[sx, 4], [sx + 4, 15], [sx, 20], [sx - 4, 15]], hex(headCore));
  b.line(sx, 4, sx + 3, 15, hex(headEdge));
  b.line(sx, 4, sx - 3, 15, hex(headEdge));
  b.rect(sx, 7, sx + 1, 18, hex("#ffffff"));

  // Cross-lugs / sayap Naga Petir di pangkal mata (y=19..22)
  const wing = 4 + tier * 2;
  b.rect(sx - wing, 19, sx + wing + 1, 22, hex(trimCol));
  b.rect(sx - wing, 21, sx + wing + 1, 22, hex(trimShade));
  if (tier >= 2) {
    // Sayap berkait Dragonslayer melengkung ke atas
    b.line(sx - wing, 19, sx - wing - 3, 13, hex(trimCol));
    b.line(sx + wing, 19, sx + wing + 3, 13, hex(trimCol));
    b.pset(sx - wing - 3, 12, hex("#fff3c8"));
    b.pset(sx + wing + 3, 12, hex("#fff3c8"));
  }

  // Rumbai crimson perang di bawah crossguard
  b.line(sx - 2, 22, sx - 4, 29, hex("#d9363e"));
  b.line(sx - 1, 22, sx - 2, 31, hex("#ff595e"));
  b.line(sx + 2, 22, sx + 4, 29, hex("#d9363e"));

  // Cincin emas + rune permata sepanjang poros per tier
  for (let k = 0; k < tier; k++) {
    const gy = 33 + k * 8;
    b.rect(sx - 2, gy, sx + 3, gy + 2, hex("#f0be4a"));
    b.rect(sx - 1, gy + 3, sx + 2, gy + 5, hex(runeCol));
    b.pset(sx, gy + 4, hex("#ffffff"));
  }

  // Nyala petir/bara Naga di sekitar mata tombak untuk Tier 2..3
  if (tier >= 2) {
    b.pset(sx - 5, 11, hex(runeCol));
    b.pset(sx + 5, 9, hex(runeCol));
    if (tier >= 3) {
      b.pset(sx - 6, 7, hex("#ffe48f"));
      b.pset(sx + 6, 13, hex("#ffe48f"));
      b.pset(sx, 2, hex("#ffe48f"));
    }
  }

  // Kite Shield di kanan (x=42)
  const kx = 42;
  b.poly([[kx - 9, 30], [kx + 9, 30], [kx + 8, 46], [kx, 56], [kx - 8, 46]], hex("#2e2645"));
  b.poly([[kx - 7, 32], [kx + 7, 32], [kx + 6, 45], [kx, 53], [kx - 6, 45]], hex("#46386b"));
  b.line(kx - 9, 30, kx + 9, 30, hex(trimCol));
  b.line(kx - 9, 30, kx - 8, 46, hex(trimCol));
  b.line(kx + 9, 30, kx + 8, 46, hex(trimCol));
  b.line(kx - 8, 46, kx, 56, hex(trimShade));
  b.line(kx + 8, 46, kx, 56, hex(trimShade));
  b.rect(kx - 1, 33, kx + 2, 50, hex(trimCol));
  b.rect(kx - 6, 39, kx + 7, 41, hex(trimCol));
  b.rect(kx - 2, 38, kx + 3, 43, hex(tier >= 1 ? runeCol : "#f0be4a"));

  P.text(b, 3, 68, label, hex("#e8e4f0"), 1);
  return b;
}

function drawVfxCard(title, kind) {
  const W = 114, H = 72;
  const b = new P.Buf(W, H);
  b.rect(0, 0, W, H, [18, 16, 26, 255]);
  const cx = 57, cy = 41;
  if (kind === "dragonspike") {
    // Tusuk lurus + cincin kejut sonik + busur Partizan crimson-emas
    b.line(18, cy, 96, cy, hex("#ffffff"));
    b.line(18, cy - 1, 90, cy - 1, hex("#ff9642"));
    b.line(18, cy + 1, 90, cy + 1, hex("#ff9642"));
    b.ring(84, cy, 9, 2, hex("#ffd166"));
    for (let a = -1.2; a <= 1.2; a += 0.05) {
      b.pset(Math.round(44 + Math.cos(a) * 34), Math.round(cy + Math.sin(a) * 20), hex("#d9363e"));
    }
  } else if (kind === "terjang") {
    // Skill 1: Terjang Dragonslayer Charge (dua cincin lintasan + tombak maju)
    b.ring(36, cy, 12, 2, hex("#f0be4a"));
    b.ring(74, cy, 14, 2, hex("#ff6838"));
    b.line(22, cy, 96, cy, hex("#ffffff"));
    b.line(28, cy - 4, 88, cy - 2, hex("#ff9642"));
    b.line(28, cy + 4, 88, cy + 2, hex("#ff9642"));
    b.rect(92, cy - 2, 98, cy + 3, hex("#ffe48f"));
  } else if (kind === "rage") {
    // Skill 2: Rage Warcry (raungan gelombang merah-emas + 8 bara orbit)
    b.ring(cx, cy + 2, 23, 2, hex("#ff5938"));
    b.ring(cx, cy + 2, 16, 2, hex("#f0be4a"));
    b.ring(cx, cy + 2, 9, 2, hex("#ffffff"));
    for (let i = 0; i < 8; i++) {
      const a = i * Math.PI / 4;
      b.rect(Math.round(cx + Math.cos(a) * 20) - 1, Math.round(cy + 2 + Math.sin(a) * 20) - 1,
             Math.round(cx + Math.cos(a) * 20) + 2, Math.round(cy + 2 + Math.sin(a) * 20) + 2, hex("#ffe48f"));
    }
  } else {
    // Finisher Naga Petir: tanduk naga emas kembar + ledakan petir
    b.line(24, cy, 92, cy, hex("#fff3c8"));
    b.line(70, cy, 90, cy - 16, hex("#f0be4a"));
    b.line(70, cy, 90, cy + 16, hex("#f0be4a"));
    b.ring(84, cy, 12, 2, hex("#ffae38"));
    b.ring(84, cy, 7, 2, hex("#ffffff"));
  }
  P.text(b, 4, 5, title, hex("#f0be4a"), 1);
  return b;
}

const rowTiers = P.sheet([
  { buf: drawTierSpearAndShield(0, "T0 BESI"), label: "TIER 0", scale: 3 },
  { buf: drawTierSpearAndShield(1, "T1 PARTIZAN"), label: "TIER 1", scale: 3 },
  { buf: drawTierSpearAndShield(2, "T2 KESATRIA"), label: "TIER 2", scale: 3 },
  { buf: drawTierSpearAndShield(3, "T3 NAGA"), label: "TIER 3", scale: 3 },
], { cols: 4, gap: 12, labelScale: 2 });

const rowVfx = P.sheet([
  { buf: drawVfxCard("DRAGONSPIKE", "dragonspike"), label: "TUSUK + PARTIZAN", scale: 2 },
  { buf: drawVfxCard("TERJANG CHARGE", "terjang"), label: "SKILL 1 TERJANG", scale: 2 },
  { buf: drawVfxCard("RAGE WARCRY", "rage"), label: "SKILL 2 RAGE", scale: 2 },
  { buf: drawVfxCard("NAGA PETIR", "nagapetir"), label: "FINISHER + RIPOSTE", scale: 2 },
], { cols: 2, gap: 12, labelScale: 2 });

const sheet = P.sheet([
  { buf: rowTiers, label: "TOMBAK DRAGONSLAYER + SHIELD (TIER 0..3)", scale: 1 },
  { buf: rowVfx, label: "EFEK TUSUK + TERJANG + RAGE WARCRY", scale: 1 },
], { cols: 1, gap: 16, labelScale: 2 });

const outPath = path.join(__dirname, "tombak-darksouls.png");
P.save(sheet, outPath);
console.log("Saved preview:", outPath, sheet.w + "x" + sheet.h);
