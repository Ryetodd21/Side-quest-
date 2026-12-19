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

// Monster (definisi/spawn/drop): src/nonhuman/<spesies>.rs
// + registry src/nonhuman/mod.rs.
// level zona dari jarak hub + tier biome + elevasi
pub(crate) fn zone_level(dist_m: f32, biome: usize, height_m: f32) -> i32 {
    let tier = match biome {
        3 => 5,        // puncak
        4 => 3,        // gunung
        6 => 2,        // pinus dataran tinggi
        1 | 5 | 8 | 13 => 1,
        _ => 0,
    };
    (1 + (dist_m / 160.0).sqrt() as i32 + tier
        + (height_m / 6.0).max(0.0) as i32).clamp(1, 15)
}
// Zonasi monster koridor Fase 6 (angka pilihan agent):
// pita level per zona sepanjang koridor Saleh Kadir,
// selatan dekat Pentadio lebih ringan, utara Telaga lebih
// berat; base dari zone_level tetap dipakai di dalam pita.
pub(crate) fn fase6_zone_level(zone: u8, base: i32) -> i32 {
    match zone {
        0 => base.clamp(3, 5),
        1 => base.clamp(5, 7),
        _ => base.clamp(6, 8),
    }
}

// ---- loot titik minat (gamedev-rpg: cache kecil sekali ambil,
// rarity 60/25/10/5, tanpa inti supaya upgrade tetap grinding,
// tanpa ikan; nilai jual maks 44 koin + 5 bahan x2 = 54 koin,
// sekali per save per titik = tidak ada arbitrase/farm ulang) ----
pub(crate) fn poi_has_loot(kind: u8) -> bool {
    matches!(kind, IP_BUNGA | IP_KUIL | IP_KEMAH | IP_PONGGO | IP_SLIME_KINGDOM)
}
// offset peti dari tengah titik minat (meter), satu sumber untuk
// render chunk dan jangkauan konteks: hindari prop utama titik itu
pub(crate) fn poi_chest_offset(kind: u8) -> (f32, f32) {
    match kind {
        IP_KEMAH => (2.1, 0.9),  // timur api unggun, jauh dari tenda
        IP_KUIL => (1.6, 1.3),   // tenggara lentera, di plaza puncak
        IP_PONGGO => (2.4, 1.4), // tenggara alun-alun desa Ponggo
        IP_SLIME_KINGDOM => (5.0, -5.0), // samping tahta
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
    if kind == IP_SLIME_KINGDOM { return Some((80, 6)); }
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
