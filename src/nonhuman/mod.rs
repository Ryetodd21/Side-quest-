// Karakter non-human: satu file per spesies di folder ini.
// mod.rs hanya registry tipis + tipe/konteks bersama + tabel
// penempatan/spawn; definisi/tabel otak/render/suara tiap
// spesies ada di file spesiesnya (eksekusi AI bersama tetap
// di main/combat). Behavior-preserving dari grind/combat/
// combat_mage/render3d/render_alam/audio (angka lama persis).
use crate::*;

pub(crate) mod slime;
pub(crate) mod slime_brute;
pub(crate) mod babi_hutan;
pub(crate) mod ular_bambu;
pub(crate) mod golem_batu;
pub(crate) mod kepiting_raksasa;
pub(crate) mod lintah_mangrove;
pub(crate) mod hyena;
pub(crate) mod serigala_pinus;
pub(crate) mod kelelawar_gua;
pub(crate) mod ubur_pesisir;
pub(crate) mod golem_puncak;
pub(crate) mod ponggo;
pub(crate) mod ayam;
pub(crate) mod bebek;
pub(crate) mod kambing;
pub(crate) mod kucing;
pub(crate) mod anjing;
pub(crate) mod katak;
pub(crate) mod burung;
pub(crate) mod camar;
pub(crate) mod kepiting_pantai;
pub(crate) mod ikan;
pub(crate) mod capung;
pub(crate) mod kupu_kupu;
pub(crate) mod kunang_kunang;

pub(crate) use slime::MON_SLIME;
pub(crate) use slime_brute::MON_BRUTE;
pub(crate) use babi_hutan::MON_BOAR;
pub(crate) use ular_bambu::MON_SNAKE;
pub(crate) use golem_batu::MON_GOLEM;
pub(crate) use kepiting_raksasa::MON_CRAB;
pub(crate) use lintah_mangrove::MON_LEECH;
pub(crate) use hyena::MON_HYENA;
pub(crate) use serigala_pinus::MON_WOLF;
pub(crate) use kelelawar_gua::MON_BAT;
pub(crate) use ubur_pesisir::MON_JELLY;
pub(crate) use golem_puncak::MON_BOSS;
pub(crate) use ponggo::MON_PONGGO;
pub(crate) use ayam::AN_CHICKEN;
pub(crate) use bebek::AN_DUCK;
pub(crate) use kambing::AN_GOAT;
pub(crate) use kucing::AN_CAT;
pub(crate) use anjing::AN_DOG;
pub(crate) use katak::AN_FROG;

pub(crate) const MONSTER_COUNT: usize = 13;
#[derive(Clone, Copy)]
pub(crate) struct MonsterSpec {
    pub(crate) name: &'static str,
    pub(crate) hp: i32,
    pub(crate) dmg: i32,
    pub(crate) xp: i32,
    pub(crate) chase: f32,
    pub(crate) windup: f32,
    pub(crate) lunge: f32,
    pub(crate) ranged: bool,
    pub(crate) scale: f32,
    pub(crate) heavy: bool,
}
pub(crate) const MONSTERS: [MonsterSpec; MONSTER_COUNT] = [
    slime::SPEC, slime_brute::SPEC, babi_hutan::SPEC,
    ular_bambu::SPEC, golem_batu::SPEC, kepiting_raksasa::SPEC,
    lintah_mangrove::SPEC, hyena::SPEC, serigala_pinus::SPEC,
    kelelawar_gua::SPEC, ubur_pesisir::SPEC, golem_puncak::SPEC,
    ponggo::SPEC,
];
pub(crate) fn monster_spec(kind: u8) -> MonsterSpec {
    MONSTERS[(kind as usize).min(MONSTER_COUNT - 1)]
}
pub(crate) fn monster_hp(kind: u8, lvl: i32, elite: bool) -> i32 {
    // Raja Slime (indeks Brute lama): HP tepat 2x Slime
    // biasa setara level; elite tetap pengali elite umum.
    if kind == MON_BRUTE {
        let hp = monster_hp(MON_SLIME, lvl, false) * 2;
        return if elite { hp * 4 } else { hp };
    }
    let s = monster_spec(kind);
    let bonus = if matches!(kind, MON_BOSS | MON_PONGGO) {
        (lvl.max(1) - 1) * 3
    } else if s.heavy { (lvl.max(1) - 1) * 2 }
    else { (lvl.max(1) - 1) / 2 };
    let hp = s.hp + bonus;
    if elite { hp * 4 } else { hp }
}
pub(crate) fn monster_xp(kind: u8, lvl: i32, elite: bool) -> i32 {
    let xp = monster_spec(kind).xp + (lvl.max(1) - 1) * 2;
    if elite { xp * 4 } else { xp }
}
pub(crate) fn monster_dmg(kind: u8, lvl: i32, elite: bool) -> i32 {
    monster_spec(kind).dmg + (lvl.max(1) - 1) / 6 + elite as i32
}
pub(crate) fn slime_family(kind: u8) -> bool {
    matches!(kind, MON_SLIME | MON_BRUTE)
}
pub(crate) const SLIME_GROUP_CAP: usize = 4;
pub(crate) const SLIME_SPAWN_CAP: usize = 2;
pub(crate) fn slime_jump_time(kind: u8) -> f32 {
    if kind == MON_BRUTE { 0.82 } else { 0.72 }
}
pub(crate) fn slime_jump_height(kind: u8, state_t: f32) -> f32 {
    let p = (state_t / slime_jump_time(kind)).clamp(0.0, 1.0);
    4.0 * p * (1.0 - p) * if kind == MON_BRUTE { 2.6 } else { 2.1 }
}
pub(crate) fn slime_jump_speed(kind: u8, dist: f32) -> f32 {
    // mendarat tepat di cincin telegraph, termasuk jarak dekat
    (dist.max(0.0) / slime_jump_time(kind)).clamp(90.0, 520.0)
}
pub(crate) const SLIME_SPLIT_TELEGRAPH: f32 = 0.45;
pub(crate) fn slime_landing_r(kind: u8) -> f32 {
    if kind == MON_BRUTE { 82.0 } else { 62.0 }
}
pub(crate) fn slime_split_ready(kind: u8, generasi: u8, split_done: bool,
        hp: i32, max_hp: i32, family_count: usize) -> bool {
    slime_family(kind) && generasi == 0 && !split_done && hp > 0
        && family_count < SLIME_GROUP_CAP
        && hp * 100 <= max_hp.max(1)
            * if kind == MON_BRUTE { 30 } else { 50 }
}
pub(crate) fn slime_child_hp(hp: i32, max_hp: i32) -> i32 {
    ((hp.max(1) + 1) / 2).max(2).min(max_hp.max(2))
}
pub(crate) fn raja_rage_ready(kind: u8, hp: i32, max_hp: i32) -> bool {
    kind == MON_BRUTE && hp > 0 && hp * 2 <= max_hp.max(1)
}
pub(crate) fn slime_damage(kind: u8, lvl: i32, elite: bool,
        generasi: u8, rage: bool) -> i32 {
    let base = monster_dmg(kind, lvl, elite);
    if generasi == 1 { return 1; } // anak slime/babi
    if kind == MON_BRUTE && rage {
        // x1,5 dibulatkan ke atas: 2->3, 3->5.
        (base * 3 + 1) / 2
    } else { base }
}
// drop deterministik: (koin, bahan, inti, daging mentah).
// Babi hutan memberi daging, bukan bahan generik, supaya
// gerombolan tidak menggandakan dua mata uang sekaligus.
pub(crate) fn monster_drop(kind: u8, lvl: i32, elite: bool,
        roll: u32) -> (i32, i32, i32, i32) {
    let koin = 1 + (roll % 4) as i32 + lvl.max(1) / 3
        + if elite { 15 } else { 0 }
        + if kind == MON_BOSS { 60 } else { 0 }
        + if kind == MON_PONGGO { 90 } else { 0 };
    let inti = if kind == MON_PONGGO { 5 }
        else if kind == MON_BOSS { 3 }
        else if elite { 1 }
        else if roll % 100 < 4 { 1 } else { 0 };
    if kind == MON_BOAR {
        (koin, 0, inti, babi_hutan::meat_drop(elite))
    } else { (koin, 1, inti, 0) }
}
// monster khas biome; roll memilih varian kedua sesekali
pub(crate) fn monster_for_biome(biome: usize, roll: u32) -> u8 {
    match biome {
        1 => if roll % 4 == 0 { MON_BAT } else { MON_BOAR },
        3 => if roll % 3 == 0 { MON_BAT } else { MON_GOLEM },
        4 => if roll % 4 == 0 { MON_BRUTE } else { MON_GOLEM },
        5 => MON_SNAKE,
        6 => MON_WOLF,
        8 => MON_HYENA,
        9 | 10 => if roll % 3 == 0 { MON_JELLY } else { MON_LEECH },
        11 => if roll % 3 == 0 { MON_JELLY } else { MON_CRAB },
        13 => MON_LEECH,
        2 => if roll % 3 == 0 { MON_CRAB } else { MON_SLIME },
        _ => if roll % 6 == 0 { MON_BRUTE } else { MON_SLIME },
    }
}
pub(crate) fn elite_roll(roll: u32, lvl: i32) -> bool {
    lvl >= 3 && roll % 14 == 0
}
pub(crate) fn monster_pack(kind: u8) -> usize {
    match kind {
        MON_SLIME => slime::PACK,
        MON_BRUTE => slime_brute::PACK,
        MON_BOAR => babi_hutan::PACK,
        MON_SNAKE => ular_bambu::PACK,
        MON_GOLEM => golem_batu::PACK,
        MON_CRAB => kepiting_raksasa::PACK,
        MON_LEECH => lintah_mangrove::PACK,
        MON_HYENA => hyena::PACK,
        MON_WOLF => serigala_pinus::PACK,
        MON_BAT => kelelawar_gua::PACK,
        MON_JELLY => ubur_pesisir::PACK,
        MON_BOSS => golem_puncak::PACK,
        MON_PONGGO => ponggo::PACK,
        _ => 1,
    }
}
pub(crate) fn monster_contact_r(kind: u8) -> f32 {
    match kind {
        MON_SLIME => slime::CONTACT_R,
        MON_BRUTE => slime_brute::CONTACT_R,
        MON_BOAR => babi_hutan::CONTACT_R,
        MON_SNAKE => ular_bambu::CONTACT_R,
        MON_GOLEM => golem_batu::CONTACT_R,
        MON_CRAB => kepiting_raksasa::CONTACT_R,
        MON_LEECH => lintah_mangrove::CONTACT_R,
        MON_HYENA => hyena::CONTACT_R,
        MON_WOLF => serigala_pinus::CONTACT_R,
        MON_BAT => kelelawar_gua::CONTACT_R,
        MON_JELLY => ubur_pesisir::CONTACT_R,
        MON_BOSS => golem_puncak::CONTACT_R,
        MON_PONGGO => ponggo::CONTACT_R,
        _ => 30.0,
    }
}
pub(crate) fn monster_flying(kind: u8) -> bool {
    match kind {
        MON_SLIME => slime::FLYING,
        MON_BRUTE => slime_brute::FLYING,
        MON_BOAR => babi_hutan::FLYING,
        MON_SNAKE => ular_bambu::FLYING,
        MON_GOLEM => golem_batu::FLYING,
        MON_CRAB => kepiting_raksasa::FLYING,
        MON_LEECH => lintah_mangrove::FLYING,
        MON_HYENA => hyena::FLYING,
        MON_WOLF => serigala_pinus::FLYING,
        MON_BAT => kelelawar_gua::FLYING,
        MON_JELLY => ubur_pesisir::FLYING,
        MON_BOSS => golem_puncak::FLYING,
        MON_PONGGO => ponggo::FLYING,
        _ => false,
    }
}
pub(crate) fn windup_range(kind: u8) -> f32 {
    match kind {
        MON_SLIME => slime::WINDUP_RANGE,
        MON_BRUTE => slime_brute::WINDUP_RANGE,
        MON_BOAR => babi_hutan::WINDUP_RANGE,
        MON_SNAKE => ular_bambu::WINDUP_RANGE,
        MON_GOLEM => golem_batu::WINDUP_RANGE,
        MON_CRAB => kepiting_raksasa::WINDUP_RANGE,
        MON_LEECH => lintah_mangrove::WINDUP_RANGE,
        MON_HYENA => hyena::WINDUP_RANGE,
        MON_WOLF => serigala_pinus::WINDUP_RANGE,
        MON_BAT => kelelawar_gua::WINDUP_RANGE,
        MON_JELLY => ubur_pesisir::WINDUP_RANGE,
        MON_BOSS => golem_puncak::WINDUP_RANGE,
        MON_PONGGO => ponggo::WINDUP_RANGE,
        _ => WINDUP_R,
    }
}
// otak per spesies (BRAIN di file spesies) diskala tier level
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MonsterBrain {
    pub(crate) predict: f32,
    pub(crate) strafe: f32,
    pub(crate) kite: f32,
    pub(crate) retreat_hp: f32,
    pub(crate) search: f32,
    pub(crate) react: f32,
    pub(crate) recover: f32,
    pub(crate) pack: bool,
}
pub(crate) fn monster_brain(kind: u8, lvl: i32, elite: bool)
    -> MonsterBrain {
    let tier = (((lvl.max(1) - 1) / 5) + elite as i32).clamp(0, 3);
    let (predict, strafe, kite, retreat_hp, pack) = match kind {
        MON_BRUTE => slime_brute::BRAIN,
        MON_BOAR => babi_hutan::BRAIN,
        MON_SNAKE => ular_bambu::BRAIN,
        MON_GOLEM => golem_batu::BRAIN,
        MON_CRAB => kepiting_raksasa::BRAIN,
        MON_LEECH => lintah_mangrove::BRAIN,
        MON_HYENA => hyena::BRAIN,
        MON_WOLF => serigala_pinus::BRAIN,
        MON_BAT => kelelawar_gua::BRAIN,
        MON_JELLY => ubur_pesisir::BRAIN,
        MON_BOSS => golem_puncak::BRAIN,
        MON_PONGGO => ponggo::BRAIN,
        _ => slime::BRAIN,
    };
    let smart = [0.35f32, 0.65, 1.0, 1.25][tier as usize];
    MonsterBrain {
        predict: predict * smart,
        strafe: strafe * (0.6 + 0.2 * tier as f32),
        kite,
        retreat_hp: if tier >= 1 { retreat_hp } else { 0.0 },
        search: 1.8 + 0.5 * tier as f32,
        react: (0.48 - 0.08 * tier as f32
            - if pack { 0.04 } else { 0.0 }).max(0.20),
        recover: 1.0 - 0.07 * tier as f32,
        pack,
    }
}
// kelemahan elemen mage per spesies (WEAKNESS di file spesies)
pub(crate) fn mage_weakness(kind: u8) -> (u8, u8) {
    match kind {
        MON_BRUTE => slime_brute::WEAKNESS,
        MON_BOAR => babi_hutan::WEAKNESS,
        MON_SNAKE => ular_bambu::WEAKNESS,
        MON_GOLEM => golem_batu::WEAKNESS,
        MON_BOSS => golem_puncak::WEAKNESS,
        MON_CRAB => kepiting_raksasa::WEAKNESS,
        MON_LEECH => lintah_mangrove::WEAKNESS,
        MON_HYENA => hyena::WEAKNESS,
        MON_WOLF => serigala_pinus::WEAKNESS,
        MON_BAT => kelelawar_gua::WEAKNESS,
        MON_JELLY => ubur_pesisir::WEAKNESS,
        MON_PONGGO => ponggo::WEAKNESS,
        _ => slime::WEAKNESS,
    }
}
// keluarga suara monster (VOICE_FAM di file spesies)
pub(crate) fn mon_voice_index(kind: u8) -> usize {
    let fam = match kind {
        MON_BOAR => babi_hutan::VOICE_FAM,
        MON_HYENA => hyena::VOICE_FAM,
        MON_WOLF => serigala_pinus::VOICE_FAM,
        MON_SNAKE => ular_bambu::VOICE_FAM,
        MON_GOLEM => golem_batu::VOICE_FAM,
        MON_BOSS => golem_puncak::VOICE_FAM,
        MON_CRAB => kepiting_raksasa::VOICE_FAM,
        MON_LEECH => lintah_mangrove::VOICE_FAM,
        MON_JELLY => ubur_pesisir::VOICE_FAM,
        MON_BAT => kelelawar_gua::VOICE_FAM,
        MON_BRUTE => slime_brute::VOICE_FAM,
        MON_PONGGO => ponggo::VOICE_FAM,
        _ => slime::VOICE_FAM,
    };
    if fam < 0 { SND_PONGGO_SHRIEK } else { SND_MON_VOICE + fam as usize }
}
pub(crate) fn monster_voice(fam: usize) -> (Buf, f32, f32) {
    match fam {
        1 => babi_hutan::voice(),
        2 => ular_bambu::voice(),
        3 => golem_batu::voice(),
        4 => kepiting_raksasa::voice(),
        5 => kelelawar_gua::voice(),
        _ => slime::voice(),
    }
}
pub(crate) fn ponggo_shriek() -> (Buf, f32, f32) { ponggo::voice() }
pub(crate) fn animal_voice(kind: usize) -> (Buf, f32, f32) {
    match kind {
        0 => ayam::voice(), 1 => bebek::voice(),
        2 => kambing::voice(), 3 => kucing::voice(),
        4 => anjing::voice(), 5 => katak::voice(),
        6 => burung::voice(), _ => camar::voice(),
    }
}
pub(crate) fn animal_audible(kind: usize, phase: Phase) -> bool {
    match kind {
        0 => ayam::audible(phase), 1 => bebek::audible(phase),
        2 => kambing::audible(phase), 3 => kucing::audible(phase),
        4 => anjing::audible(phase), 5 => katak::audible(phase),
        6 => burung::audible(phase), _ => camar::audible(phase),
    }
}
// konteks gambar monster bersama: posisi/skala/tint/state;
// geometri tiap spesies di file spesiesnya
pub(crate) struct MonsterDraw {
    pub(crate) kind: u8,
    pub(crate) elite: bool,
    pub(crate) state: SlimeState,
    pub(crate) hp: i32,
    pub(crate) max_hp: i32,
    pub(crate) vel_len: f32,
    pub(crate) time: f32,
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) size: f32,
    pub(crate) hgt: f32,
    pub(crate) sc: f32,
    pub(crate) r: Vec2,
    pub(crate) f: Vec2,
    pub(crate) tint: Color,
    pub(crate) y0: f32,
    pub(crate) generasi: u8,
    pub(crate) rage: bool,
    pub(crate) split_t: f32,
    pub(crate) state_t: f32,
    pub(crate) flash: f32,
    pub(crate) slow_t: f32,
}
impl MonsterDraw {
    pub(crate) fn bx(&self, b: &mut B, lx: f32, y: f32, lz: f32,
            sx: f32, sy: f32, sz: f32, cell: usize, c: Color) {
        let at = vec3(
            self.x + (self.r.x * lx + self.f.x * lz) * self.sc,
            self.y0 + y * self.sc,
            self.z + (self.r.y * lx + self.f.y * lz) * self.sc);
        mbox(b, at, vec3(sx * self.sc, sy * self.sc, sz * self.sc),
             cell, c);
    }
    pub(crate) fn body_c(&self, c: Color) -> Color {
        if self.flash > 0.0 || self.slow_t > 0.0
            || (self.state == SlimeState::Windup
                && (self.time * 10.0) as i32 % 2 == 0) { self.tint }
        else if self.elite { Color::new(c.r * 1.5 + 0.35,
            c.g * 1.25 + 0.22, c.b * 0.55, 1.0) } else { c }
    }
}
pub(crate) fn render_monster(d: &MonsterDraw, b: &mut B) {
    match d.kind {
        MON_SLIME => slime::render(d, b),
        MON_BRUTE => slime_brute::render(d, b),
        MON_BOAR => babi_hutan::render(d, b),
        MON_SNAKE => ular_bambu::render(d, b),
        MON_GOLEM => golem_batu::render(d, b),
        MON_CRAB => kepiting_raksasa::render(d, b),
        MON_LEECH => lintah_mangrove::render(d, b),
        MON_HYENA => hyena::render(d, b),
        MON_WOLF => serigala_pinus::render(d, b),
        MON_BAT => kelelawar_gua::render(d, b),
        MON_JELLY => ubur_pesisir::render(d, b),
        MON_BOSS => golem_puncak::render(d, b),
        MON_PONGGO => ponggo::render(d, b),
        _ => {}
    }
}
// konteks gambar hewan ambient bersama
pub(crate) struct AnimalDraw {
    pub(crate) time: f32,
    pub(crate) hash: u32,
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) dir: f32,
    pub(crate) sc: f32,
    pub(crate) bob: f32,
    pub(crate) peck: f32,
}
impl AnimalDraw {
    pub(crate) fn bx(&self, b: &mut B, dx: f32, y0: f32, dz: f32,
            w: f32, hh: f32, dpt: f32, cell: usize, tint: Color) {
        b.cube(self.x + (dx * self.dir - w / 2.0) * self.sc,
               y0 * self.sc,
               self.z + (dz - dpt / 2.0) * self.sc,
               self.x + (dx * self.dir + w / 2.0) * self.sc,
               (y0 + hh) * self.sc,
               self.z + (dz + dpt / 2.0) * self.sc, cell, tint);
    }
    pub(crate) fn eye(&self, b: &mut B, dx: f32, y0: f32, dz: f32) {
        self.bx(b, dx, y0, dz, 0.07, 0.07, 0.03, TX_WALL_WHITE,
                Color::new(0.10, 0.08, 0.12, 1.0));
    }
}
// hewan ambient deterministik: anchor hash tile, wander
// melingkar, kabur dari pemain/dash (setup bersama lama)
pub(crate) fn animal(b: &mut B, kind: u8, x: f32, z: f32, t: f32,
        h: u32, flee: (f32, f32), fade: f32) {
    let (wx, wz) = wander_off(t, h, 1.6);
    let (x, z) = (x + wx + flee.0, z + wz + flee.1);
    let (nx, _) = wander_off(t + 0.15, h, 1.6);
    let dir = if flee.0.abs() > 0.05 { flee.0.signum() }
        else if (nx - wx).abs() > 0.01 { (nx - wx).signum() }
        else { 1.0 };
    // skala nyata per spesies (geometri dasar ~1 m):
    // ayam/bebek 0,45, kambing 0,95, kucing 0,48,
    // anjing 0,72, katak 0,35. Fade hanya LOD.
    let base = match kind {
        AN_CHICKEN | AN_DUCK => 0.45,
        AN_GOAT => 0.95,
        AN_CAT => 0.48,
        AN_DOG => 0.72,
        _ => 0.35,
    };
    let sc = base * fade.max(0.05);
    let shw = match kind {
        AN_CHICKEN => ayam::SHADOW_W,
        AN_DUCK => bebek::SHADOW_W,
        AN_GOAT => kambing::SHADOW_W,
        AN_CAT => kucing::SHADOW_W,
        AN_DOG => anjing::SHADOW_W,
        _ => katak::SHADOW_W,
    } * sc;
    b.shadow_dir(x, z, shw, shw * 0.72, shw * 0.85, shw * 0.55, 0.70);
    let d = AnimalDraw {
        time: t, hash: h, x, z, dir, sc,
        bob: (t * 6.0 + h as f32).sin().abs() * 0.03,
        peck: ((t * 2.4 + h as f32).sin() > 0.55) as i32 as f32,
    };
    match kind {
        AN_CHICKEN => ayam::render(&d, b),
        AN_DUCK => bebek::render(&d, b),
        AN_GOAT => kambing::render(&d, b),
        AN_CAT => kucing::render(&d, b),
        AN_DOG => anjing::render(&d, b),
        _ => katak::render(&d, b),
    }
}
// penempatan hewan dari tile+hash (tabel bersama lama)
pub(crate) fn animal_at(tile: u8, h: u32) -> Option<u8> {
    match tile {
        TK_GRASS if h % 211 == 0 => Some(AN_CHICKEN),
        TK_FIELD if h % 257 == 0 => Some(AN_GOAT),
        TK_GRASS if h % 389 == 0 => Some(AN_GOAT),
        TK_WATER if h % 173 == 0 => Some(AN_DUCK),
        TK_WATER if h % 149 == 7 => Some(AN_FROG),
        TK_PATH | TK_PLAZA if h % 307 == 0 => Some(AN_CAT),
        TK_PATH | TK_PLAZA if h % 401 == 3 => Some(AN_DOG),
        _ => None,
    }
}
pub(crate) fn animal_at_kind(tile: u8, h: u32, kind: Option<u8>)
    -> Option<u8> {
    let Some(k) = kind else { return animal_at(tile, h) };
    if h % 89 == 0 {
        let pick = match (k, tile) {
            (VK_NELAYAN, TK_WATER) => Some(AN_DUCK),
            (VK_NELAYAN, TK_GRASS) => Some(AN_CHICKEN),
            (VK_PETANI, TK_FIELD | TK_GRASS) => Some(AN_GOAT),
            (VK_PETANI, TK_PATH | TK_PLAZA) => Some(AN_CHICKEN),
            (VK_HUTAN, TK_GRASS) => Some(AN_CHICKEN),
            (VK_HUTAN, TK_PATH | TK_PLAZA) => Some(AN_CAT),
            (VK_GUNUNG, TK_GRASS | TK_FIELD) => Some(AN_GOAT),
            (VK_GUNUNG, TK_PATH | TK_PLAZA) => Some(AN_DOG),
            (VK_PASAR, TK_PATH | TK_PLAZA) => Some(AN_CAT),
            (VK_PASAR, TK_GRASS) => Some(AN_CHICKEN),
            (VK_KAMPUS, TK_PATH | TK_PLAZA) => Some(AN_CAT),
            (VK_KAMPUS, TK_GRASS) => Some(AN_DOG),
            _ => None,
        };
        if pick.is_some() { return pick; }
    }
    animal_at(tile, h)
}
pub(crate) fn animal_at_biome(tile: u8, h: u32, kind: Option<u8>,
        biome: u8) -> Option<u8> {
    if kind.is_some() { return animal_at_kind(tile, h, kind); }
    match (biome, tile) {
        (BI_SAVANA | BI_GUNUNG | BI_PINUS, TK_GRASS)
            if h % 173 == 0 => Some(AN_GOAT),
        (BI_SUNGAI | BI_DANAU | BI_MANGROVE, TK_GRASS)
            if h % 197 == 0 => Some(AN_DUCK),
        (BI_SUNGAI | BI_DANAU, TK_WATER) if h % 131 == 0 =>
            Some(AN_FROG),
        (BI_BUNGA | BI_PADANG, TK_GRASS) if h % 229 == 0 =>
            Some(AN_CHICKEN),
        (BI_PESISIR, TK_GRASS) if h % 257 == 0 => Some(AN_DUCK),
        _ => animal_at(tile, h),
    }
}
