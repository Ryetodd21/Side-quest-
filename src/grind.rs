// Sistem grinding (gamedev-rpg): XP/level, monster per biome,
// drop, upgrade senjata. Murni, tanpa gambar/input (save di
// save.rs). Pacing target: monster normal mati 2-4 hit senjata
// setara level, pemain tahan 5-8 hit normal, elite ~10-15 hit,
// boss 25-45 hit. Balance 2026-12-12: kurva XP diperlambat
// (total ~720 kill ke Lv30, ~1,6-2,4 jam), HP pemain tumbuh
// lebih cepat, damage monster zona tinggi naik, elite HP x4,
// boss golem + Ponggo (kuyang Gorontalo) di pita boss.
use crate::*;

// ---- level pemain ----
pub(crate) const LEVEL_MAX: i32 = 30;
// XP ke level berikut NAIK tiap level (kuadratik: selisih
// antar level ikut membesar): Lv1 24, Lv6 209, Lv15 830,
// Lv29 2932; total ke Lv30 32.770 (pacing dites).
pub(crate) fn xp_to_next(level: i32) -> i32 {
    if level >= LEVEL_MAX { return i32::MAX / 2; }
    let l = (level - 1).max(0);
    24 + l * 22 + l * l * 3
}
// tambah XP, naik level berantai; kembalikan (level, xp sisa, naik?)
pub(crate) fn gain_xp(level: i32, xp: i32, gain: i32) -> (i32, i32, bool) {
    let (mut level, mut xp) = (level.clamp(1, LEVEL_MAX), xp.max(0) + gain.max(0));
    let mut up = false;
    while level < LEVEL_MAX && xp >= xp_to_next(level) {
        xp -= xp_to_next(level);
        level += 1;
        up = true;
    }
    if level >= LEVEL_MAX { xp = 0; }
    (level, xp, up)
}
pub(crate) fn max_hp(level: i32) -> i32 {
    let l = level.clamp(1, LEVEL_MAX) - 1;
    10 + l / 2 + l / 5 // 10 -> 29 di Lv30 (tahan 5-8 hit zona)
}
// bonus damage dari level saja (upgrade senjata terpisah)
pub(crate) fn level_damage_bonus(level: i32) -> i32 {
    (level.clamp(1, LEVEL_MAX) - 1) / 6 // 0 -> +4 di Lv25+
}

// ---- upgrade senjata di warung (pandai besi warung) ----
pub(crate) const UPGRADE_MAX: i32 = 3; // +1 damage per tingkat
// biaya tingkat berikut: (koin, inti monster); None = sudah maks
pub(crate) fn upgrade_cost(tier: i32) -> Option<(i32, i32)> {
    match tier {
        0 => Some((25, 1)),
        1 => Some((60, 2)),
        2 => Some((120, 4)),
        _ => None,
    }
}
pub(crate) fn upgrade_buy(koin: i32, inti: i32, tier: i32)
    -> Result<(i32, i32, i32), &'static str> {
    let Some((harga, perlu)) = upgrade_cost(tier) else {
        return Err("Senjata ini sudah tingkat tertinggi (+3).");
    };
    if inti < perlu {
        return Err("Inti monster kurang. Kalahkan elite/boss atau monster zona tinggi.");
    }
    if koin < harga { return Err("Koinmu tidak cukup untuk upgrade."); }
    Ok((koin - harga, inti - perlu, tier + 1))
}

// ---- monster ----
pub(crate) const MON_SLIME: u8 = 0;
pub(crate) const MON_BRUTE: u8 = 1;
pub(crate) const MON_BOAR: u8 = 2;
pub(crate) const MON_SNAKE: u8 = 3;
pub(crate) const MON_GOLEM: u8 = 4;
pub(crate) const MON_CRAB: u8 = 5;
pub(crate) const MON_LEECH: u8 = 6;
pub(crate) const MON_HYENA: u8 = 7;
pub(crate) const MON_WOLF: u8 = 8;
pub(crate) const MON_BAT: u8 = 9;
pub(crate) const MON_JELLY: u8 = 10;
pub(crate) const MON_BOSS: u8 = 11; // golem puncak (boss)
pub(crate) const MON_PONGGO: u8 = 12; // kuyang Gorontalo (boss malam)
pub(crate) const MONSTER_COUNT: usize = 13;

#[derive(Clone, Copy)]
pub(crate) struct MonsterSpec {
    pub(crate) name: &'static str,
    pub(crate) hp: i32,       // HP dasar Lv1 zona
    pub(crate) dmg: i32,      // damage kontak/lunge dasar
    pub(crate) xp: i32,       // XP dasar
    pub(crate) chase: f32,    // pengali kecepatan kejar slime
    pub(crate) windup: f32,   // detik ancang-ancang (telegraph)
    pub(crate) lunge: f32,    // pengali kecepatan terjangan
    pub(crate) ranged: bool,  // ludah proyektil, bukan terjangan
    pub(crate) scale: f32,    // skala voxel
    pub(crate) heavy: bool,   // knockback kecil + drain block besar
}
pub(crate) const MONSTERS: [MonsterSpec; MONSTER_COUNT] = [
    MonsterSpec { name: "Slime", hp: 6, dmg: 1, xp: 8, chase: 1.0,
        windup: 0.38, lunge: 1.0, ranged: false, scale: 1.0, heavy: false },
    MonsterSpec { name: "Slime Brute", hp: 14, dmg: 2, xp: 18, chase: 0.72,
        windup: 0.55, lunge: 0.85, ranged: false, scale: 1.45, heavy: true },
    MonsterSpec { name: "Babi Hutan", hp: 7, dmg: 2, xp: 12, chase: 1.05,
        windup: 0.50, lunge: 1.55, ranged: false, scale: 1.15, heavy: false },
    MonsterSpec { name: "Ular Bambu", hp: 5, dmg: 1, xp: 11, chase: 0.85,
        windup: 0.45, lunge: 1.0, ranged: true, scale: 0.95, heavy: false },
    MonsterSpec { name: "Golem Batu", hp: 18, dmg: 2, xp: 22, chase: 0.55,
        windup: 0.70, lunge: 0.70, ranged: false, scale: 1.6, heavy: true },
    MonsterSpec { name: "Kepiting Raksasa", hp: 8, dmg: 1, xp: 10, chase: 0.9,
        windup: 0.32, lunge: 1.15, ranged: false, scale: 1.1, heavy: false },
    MonsterSpec { name: "Lintah Mangrove", hp: 6, dmg: 1, xp: 10, chase: 0.8,
        windup: 0.40, lunge: 0.95, ranged: false, scale: 0.9, heavy: false },
    MonsterSpec { name: "Hyena", hp: 7, dmg: 1, xp: 11, chase: 1.25,
        windup: 0.30, lunge: 1.25, ranged: false, scale: 1.0, heavy: false },
    MonsterSpec { name: "Serigala Pinus", hp: 7, dmg: 2, xp: 13, chase: 1.35,
        windup: 0.32, lunge: 1.35, ranged: false, scale: 1.05, heavy: false },
    MonsterSpec { name: "Kelelawar Gua", hp: 4, dmg: 1, xp: 9, chase: 1.2,
        windup: 0.28, lunge: 1.3, ranged: false, scale: 0.85, heavy: false },
    MonsterSpec { name: "Ubur Pesisir", hp: 6, dmg: 1, xp: 11, chase: 0.7,
        windup: 0.50, lunge: 1.0, ranged: true, scale: 1.0, heavy: false },
    MonsterSpec { name: "Golem Puncak", hp: 85, dmg: 3, xp: 160, chase: 0.6,
        windup: 0.80, lunge: 0.8, ranged: false, scale: 2.3, heavy: true },
    MonsterSpec { name: "Ponggo", hp: 120, dmg: 3, xp: 260, chase: 1.12,
        windup: 0.55, lunge: 1.6, ranged: false, scale: 1.5, heavy: false },
];
pub(crate) fn monster_spec(kind: u8) -> MonsterSpec {
    MONSTERS[(kind as usize).min(MONSTER_COUNT - 1)]
}
// HP/XP/damage diskala level zona; elite = HP x4, XP x4, dmg +1.
pub(crate) fn monster_hp(kind: u8, lvl: i32, elite: bool) -> i32 {
    let s = monster_spec(kind);
    // normal +1 HP per 2 level zona (tetap 2-4 hit setara level),
    // berat lebih tebal, boss paling tebal
    let bonus = if matches!(kind, MON_BOSS | MON_PONGGO) { (lvl.max(1) - 1) * 3 }
        else if s.heavy { (lvl.max(1) - 1) * 2 }
        else { (lvl.max(1) - 1) / 2 };
    let hp = s.hp + bonus;
    if elite { hp * 4 } else { hp }
}
pub(crate) fn monster_xp(kind: u8, lvl: i32, elite: bool) -> i32 {
    let xp = monster_spec(kind).xp + (lvl.max(1) - 1) * 2;
    if elite { xp * 4 } else { xp }
}
pub(crate) fn monster_dmg(kind: u8, lvl: i32, elite: bool) -> i32 {
    // zona tinggi benar-benar lebih sakit: +1 per 6 level zona
    monster_spec(kind).dmg + (lvl.max(1) - 1) / 6 + elite as i32
}
// drop deterministik dari roll 0..100: (koin, bahan, inti).
// Bahan selalu 1 (masak/ekonomi lama), koin sering, inti langka:
// normal 4%, elite pasti 1, golem 3, Ponggo 5. Tanpa arbitrase:
// inti tidak bisa dibeli/dijual, hanya untuk upgrade.
pub(crate) fn monster_drop(kind: u8, lvl: i32, elite: bool, roll: u32)
    -> (i32, i32, i32) {
    let koin = 1 + (roll % 4) as i32 + lvl.max(1) / 3
        + if elite { 15 } else { 0 }
        + if kind == MON_BOSS { 60 } else { 0 }
        + if kind == MON_PONGGO { 90 } else { 0 };
    let inti = if kind == MON_PONGGO { 5 }
        else if kind == MON_BOSS { 3 }
        else if elite { 1 }
        else if roll % 100 < 4 { 1 } else { 0 };
    (koin, 1, inti)
}
// level zona dari jarak hub + tier biome + elevasi: dekat kampus
// Lv1-2 aman untuk awal, jauh/gunung/puncak makin berat.
pub(crate) fn zone_level(dist_m: f32, biome: usize, height_m: f32) -> i32 {
    let tier = match biome {
        3 => 5,        // puncak
        4 => 3,        // gunung
        6 => 2,        // pinus dataran tinggi
        1 | 5 | 8 | 13 => 1,
        _ => 0,
    };
    (1 + (dist_m / 160.0) as i32 + tier
        + (height_m / 6.0).max(0.0) as i32).clamp(1, 15)
}
// monster khas biome; roll memilih varian kedua sesekali.
// Desa/kampus tetap slime (spawn dijauhkan dari permukiman di main).
pub(crate) fn monster_for_biome(biome: usize, roll: u32) -> u8 {
    match biome {
        1 => if roll % 4 == 0 { MON_BAT } else { MON_BOAR },   // jati
        3 => if roll % 3 == 0 { MON_BAT } else { MON_GOLEM },  // puncak
        4 => if roll % 4 == 0 { MON_BRUTE } else { MON_GOLEM },// gunung
        5 => MON_SNAKE,                                        // bambu
        6 => MON_WOLF,                                         // pinus
        8 => MON_HYENA,                                        // savana
        9 | 10 => if roll % 3 == 0 { MON_JELLY } else { MON_LEECH },
        11 => if roll % 3 == 0 { MON_JELLY } else { MON_CRAB },// pesisir
        13 => MON_LEECH,                                       // mangrove
        2 => if roll % 3 == 0 { MON_CRAB } else { MON_SLIME }, // sawah
        _ => if roll % 6 == 0 { MON_BRUTE } else { MON_SLIME },
    }
}
// elite: 1 dari 14 spawn zona Lv3+ (bukan boss); respawn biasa
// lewat timer spawn yang sama, jadi farming elite tetap berisiko.
pub(crate) fn elite_roll(roll: u32, lvl: i32) -> bool {
    lvl >= 3 && roll % 14 == 0
}

// ---- loot titik minat (gamedev-rpg: cache kecil sekali ambil,
// rarity 60/25/10/5, tanpa inti supaya upgrade tetap grinding,
// tanpa ikan; nilai jual maks 44 koin + 5 bahan x2 = 54 koin,
// sekali per save per titik = tidak ada arbitrase/farm ulang) ----
pub(crate) fn poi_has_loot(kind: u8) -> bool {
    matches!(kind, IP_BUNGA | IP_KUIL | IP_KEMAH | IP_PONGGO)
}
// offset peti dari tengah titik minat (meter), satu sumber untuk
// render chunk dan jangkauan konteks: hindari prop utama titik itu
pub(crate) fn poi_chest_offset(kind: u8) -> (f32, f32) {
    match kind {
        IP_KEMAH => (2.1, 0.9),  // timur api unggun, jauh dari tenda
        IP_KUIL => (1.6, 1.3),   // tenggara lentera, di plaza puncak
        IP_PONGGO => (2.4, 1.4), // tenggara alun-alun desa Ponggo
        _ => (0.0, 0.0),         // tengah clearing bunga
    }
}
// isi cache deterministik dari seed+posisi+jenis: (koin, bahan).
// None untuk titik tanpa cache (batu/rumpun/kolam).
pub(crate) fn poi_loot(seed: u64, x: i32, y: i32, kind: u8)
    -> Option<(i32, i32)> {
    if !poi_has_loot(kind) { return None; }
    // hadiah desa Ponggo: bagus tapi sekali per desa per save
    // (60 koin + 5 bahan + 2 inti di main.rs; total dua desa
    // 4 inti, di bawah biaya upgrade penuh 7 inti/senjata)
    if kind == IP_PONGGO { return Some((60, 5)); }
    let mut h = seed ^ ((x as i64 as u64) << 32) ^ (y as u32 as u64)
        ^ (kind as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    let (roll, var) = ((h % 100) as i32, ((h >> 8) % 64) as i32);
    let (mut koin, mut bahan) = if roll < 60 {
        (5 + var % 6, 1)          // biasa: 5-10 koin
    } else if roll < 85 {
        (11 + var % 8, 2)         // bagus: 11-18
    } else if roll < 95 {
        (19 + var % 10, 3)        // langka: 19-28
    } else {
        (29 + var % 12, 4)        // epik: 29-40
    };
    if kind == IP_KUIL { koin += 4; }        // sesaji kuil
    if kind == IP_KEMAH { bahan += 1; }      // bekal kemah
    Some((koin.min(44), bahan.min(5)))
}

// keputusan klaim cache (murni, dites batasnya): None = jangan
// konsumsi peti (sudah diambil, atau koin tidak muat utuh di
// kantong: peti sekali ambil tidak boleh terpotong cap).
// Some((koin, bahan)) = beri utuh persis isi poi_loot.
pub(crate) fn poi_claim(koin_now: i32, claimed: bool,
                        loot: Option<(i32, i32)>)
    -> Option<(i32, i32)> {
    if claimed { return None; }
    let (koin, bahan) = loot?;
    if koin_now.checked_add(koin).map_or(true, |s| s > KOIN_MAKS) {
        return None;
    }
    Some((koin, bahan))
}

// sisa XP ke level berikut untuk HUD (0 di Lv maks)
pub(crate) fn xp_remaining(level: i32, xp: i32) -> i32 {
    if level >= LEVEL_MAX { 0 }
    else { (xp_to_next(level) - xp.max(0)).max(0) }
}
// total XP kumulatif mencapai level (monoton naik)
#[cfg(test)]
pub(crate) fn xp_total_to(level: i32) -> i32 {
    (1..level.clamp(1, LEVEL_MAX)).map(xp_to_next).sum()
}
