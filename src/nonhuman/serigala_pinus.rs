// Serigala Pinus: definisi, otak, kelemahan, render, suara.
// Dipisah dari grind/combat/combat_mage/render3d/audio
// (behavior-preserving; angka lama persis).
use crate::*;
pub(crate) const MON_WOLF: u8 = 8;
pub(crate) const SPEC: MonsterSpec = MonsterSpec {
    name: "Serigala Pinus", hp: 7, dmg: 2, xp: 13, chase: 1.35, windup: 0.32, lunge: 1.35, ranged: false, scale: 1.05, heavy: false };
// (predict, strafe, kite, retreat_hp, pack) otak per spesies
pub(crate) const BRAIN: (f32, f32, f32, f32, bool) = (0.45, 0.85, 0.0, 0.25, true);
// (lemah, tahan) elemen mage: Api0 Air1 Petir2 Tanah3 Cahaya4
pub(crate) const WEAKNESS: (u8, u8) = (0, 3);
pub(crate) const VOICE_FAM: i32 = 1;
pub(crate) const WINDUP_RANGE: f32 = WINDUP_R;
pub(crate) const PACK: usize = 1;
pub(crate) const CONTACT_R: f32 = 30.0;
pub(crate) const FLYING: bool = false;

pub(crate) fn render(d: &MonsterDraw, b: &mut B) {
    let eye = Color::new(0.08, 0.08, 0.12, 1.0);
    let bob = if d.vel_len > 25.0 {
        (d.time * 11.0 + d.x * 3.0).sin().abs() * 0.07 } else { 0.0 };
    // berkaki empat: badan, kepala, moncong, telinga, ekor
    let (c, belly, snout) = (Color::new(0.45, 0.50, 0.62, 1.0),
            Color::new(0.78, 0.82, 0.90, 1.0),
            Color::new(0.30, 0.32, 0.42, 1.0));
    let leg_swing = if d.vel_len > 25.0 {
        (d.time * 13.0 + d.x * 2.0).sin() * 0.10
    } else { 0.0 };
    for (lx, lz, ph) in [(-0.22, 0.30, 1.0), (0.22, 0.30, -1.0),
                         (-0.22, -0.32, -1.0), (0.22, -0.32, 1.0)] {
        d.bx(b, lx, 0.20, lz + leg_swing * ph,
           0.16, 0.42, 0.16, TX_FUR, d.body_c(belly));
    }
    d.bx(b, 0.0, 0.58 + bob, -0.02, 0.62, 0.52, 0.95,
       TX_FUR, d.body_c(c));
    d.bx(b, 0.0, 0.40 + bob, -0.02, 0.54, 0.20, 0.85,
       TX_FUR, d.body_c(belly));
    d.bx(b, 0.0, 0.72 + bob, 0.58, 0.46, 0.44, 0.42,
       TX_FUR, d.body_c(c));
    d.bx(b, 0.0, 0.62 + bob, 0.86, 0.30, 0.26, 0.24,
       TX_FUR, d.body_c(snout));
    for sgn in [-1.0f32, 1.0] {
        d.bx(b, sgn * 0.16, 1.02 + bob, 0.50,
           0.14, 0.22, 0.10, TX_FUR, d.body_c(c));
        d.bx(b, sgn * 0.14, 0.78 + bob, 0.80,
           0.09, 0.09, 0.05, TX_ROCK, eye);
    }
    d.bx(b, 0.0, 0.78 + bob, -0.58, 0.12, 0.12, 0.34,
       TX_FUR, d.body_c(belly));}
