// Ponggo: definisi, otak, kelemahan, render, suara.
// Dipisah dari grind/combat/combat_mage/render3d/audio
// (behavior-preserving; angka lama persis).
use crate::*;
pub(crate) const MON_PONGGO: u8 = 12;
pub(crate) const SPEC: MonsterSpec = MonsterSpec {
    name: "Ponggo", hp: 120, dmg: 3, xp: 260, chase: 1.12, windup: 0.55, lunge: 1.6, ranged: false, scale: 1.5, heavy: false };
// (predict, strafe, kite, retreat_hp, pack) otak per spesies
pub(crate) const BRAIN: (f32, f32, f32, f32, bool) = (0.50, 0.80, 0.0, 0.0, false);
// (lemah, tahan) elemen mage: Api0 Air1 Petir2 Tanah3 Cahaya4
pub(crate) const WEAKNESS: (u8, u8) = (4, 0);
pub(crate) const VOICE_FAM: i32 = -1;
pub(crate) const WINDUP_RANGE: f32 = 200.0;
pub(crate) const PACK: usize = 1;
pub(crate) const CONTACT_R: f32 = 40.0;
pub(crate) const FLYING: bool = true;

// kemampuan boss: siklus jeritan -> cambuk -> panggil kelelawar;
// enrage HP<30% mempercepat siklus (angka lama persis)
pub(crate) const ABILITY_CD: f32 = 6.5;
pub(crate) const ABILITY_CD_ENRAGE: f32 = 4.5;
pub(crate) const ARENA_R: f32 = 30.0; // meter dari titik bangkit
pub(crate) const SUMMON_MAX: usize = 2; // kelelawar hidup maks

pub(crate) fn render(d: &MonsterDraw, b: &mut B) {
    // kuyang Gorontalo (preview ponggo.png): kepala
    // pucat melayang, rambut hitam panjang dua sisi,
    // mata amber (merah saat enrage), untaian usus
    // pita merah bergelombang di bawah leher
    let hover = 1.55 + (d.time * 3.2 + d.x).sin() * 0.12;
    let enrage = d.hp * 10 <= d.max_hp * 3;
    let skin = Color::new(1.55, 1.38, 1.18, 1.0);
    let skin_d = Color::new(1.15, 0.95, 0.82, 1.0);
    let hair = Color::new(0.30, 0.22, 0.48, 1.0);
    let hair_d = Color::new(0.18, 0.13, 0.32, 1.0);
    let gut = Color::new(1.35, 0.38, 0.42, 1.0);
    let gut_d = Color::new(0.85, 0.22, 0.32, 1.0);
    // untaian usus: 4 pita segmen bergelombang
    for k in 0..4 {
        let lx0 = -0.30 + k as f32 * 0.20;
        for seg in 0..6 {
            let sway = (d.time * 4.5 + k as f32 * 1.7
                + seg as f32 * 0.8).sin() * 0.09
                * (1.0 + seg as f32 * 0.25);
            d.bx(b, lx0 + sway,
               hover - 0.55 - seg as f32 * 0.20,
               -0.05 - seg as f32 * 0.03,
               0.13, 0.22, 0.13, TX_WALL_WHITE,
               d.body_c(if seg % 2 == 0 { gut }
                      else { gut_d }));
        }
    }
    // rambut belakang + sisi panjang bergelombang
    d.bx(b, 0.0, hover + 0.05, -0.22, 0.78, 1.05,
       0.30, TX_WALL_WHITE, d.body_c(hair_d));
    for sgn in [-1.0f32, 1.0] {
        for seg in 0..4 {
            let sway = (d.time * 3.8 + seg as f32)
                .sin() * 0.05;
            d.bx(b, sgn * 0.42 + sway,
               hover - 0.10 - seg as f32 * 0.30, 0.02,
               0.24, 0.34, 0.44, TX_WALL_WHITE,
               d.body_c(if seg % 2 == 0 { hair }
                      else { hair_d }));
        }
    }
    // kepala pucat berlapis (dagu meruncing)
    d.bx(b, 0.0, hover + 0.18, 0.05, 0.62, 0.72,
       0.58, TX_WALL_WHITE, d.body_c(skin));
    d.bx(b, 0.0, hover - 0.28, 0.08, 0.44, 0.28,
       0.48, TX_WALL_WHITE, d.body_c(skin_d));
    // poni belah tengah
    d.bx(b, 0.0, hover + 0.52, 0.16, 0.66, 0.24,
       0.46, TX_WALL_WHITE, d.body_c(hair));
    // mata menyala + mulut
    for sgn in [-1.0f32, 1.0] {
        d.bx(b, sgn * 0.17, hover + 0.22, 0.36,
           0.13, 0.20, 0.06, TX_WALL_WHITE,
           if enrage { Color::new(2.2, 0.35, 0.30, 1.0) }
           else { Color::new(2.2, 1.45, 0.40, 1.0) });
    }
    d.bx(b, 0.0, hover - 0.18, 0.34,
       if d.state == SlimeState::Windup { 0.30 }
       else { 0.20 },
       if d.state == SlimeState::Windup { 0.26 }
       else { 0.07 },
       0.06, TX_WALL_WHITE,
       Color::new(0.75, 0.18, 0.28, 1.0));
    // anting emas + pita leher merah
    d.bx(b, -0.48, hover - 0.05, 0.10, 0.08, 0.16,
       0.08, TX_GOLDTRIM,
       Color::new(2.0, 1.6, 0.5, 1.0));
    d.bx(b, 0.0, hover - 0.46, 0.05, 0.40, 0.12,
       0.40, TX_WALL_WHITE, d.body_c(gut_d));
}
pub(crate) fn voice() -> (Buf, f32, f32) {
    let mut b = buf(1.15);
    syllable(&mut b, 0.0, 0.95, 880.0, 320.0, 0.85, 0.0,
             1150.0, 2600.0, 0.85);
    syllable(&mut b, 0.06, 0.85, 1320.0, 470.0, 0.45, 0.15,
             1500.0, 3100.0, 0.9);
    metal(&mut b, 0.0, 1244.0, 0.20, -0.2, 0.9);
    metal(&mut b, 0.03, 1318.0, 0.16, 0.25, 0.8);
    noise(&mut b, 0.0, 0.8, 0.30, 0.0, 0.35, 0.08, 0.7, 1, 0x90a6);
    (b, 0.89, 0.35)
}
