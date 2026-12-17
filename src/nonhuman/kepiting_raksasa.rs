// Kepiting Raksasa: definisi, otak, kelemahan, render, suara.
// Dipisah dari grind/combat/combat_mage/render3d/audio
// (behavior-preserving; angka lama persis).
use crate::*;
pub(crate) const MON_CRAB: u8 = 5;
pub(crate) const SPEC: MonsterSpec = MonsterSpec {
    name: "Kepiting Raksasa", hp: 8, dmg: 1, xp: 10, chase: 0.9, windup: 0.32, lunge: 1.15, ranged: false, scale: 1.1, heavy: false };
// (predict, strafe, kite, retreat_hp, pack) otak per spesies
pub(crate) const BRAIN: (f32, f32, f32, f32, bool) = (0.15, 1.0, 0.0, 0.20, false);
// (lemah, tahan) elemen mage: Api0 Air1 Petir2 Tanah3 Cahaya4
pub(crate) const WEAKNESS: (u8, u8) = (2, 1);
pub(crate) const VOICE_FAM: i32 = 4;
pub(crate) const WINDUP_RANGE: f32 = WINDUP_R;
pub(crate) const PACK: usize = 1;
pub(crate) const CONTACT_R: f32 = 30.0;
pub(crate) const FLYING: bool = false;

pub(crate) fn render(d: &MonsterDraw, b: &mut B) {
    let eye = Color::new(0.08, 0.08, 0.12, 1.0);
    let bob = if d.vel_len > 25.0 {
        (d.time * 11.0 + d.x * 3.0).sin().abs() * 0.07 } else { 0.0 };
    let c = Color::new(0.85, 0.38, 0.28, 1.0);
    let c2 = Color::new(0.98, 0.62, 0.42, 1.0);
    for sgn in [-1.0f32, 1.0] {
        for k in 0..3 { // kaki samping
            d.bx(b, sgn * 0.62, 0.14,
               -0.30 + k as f32 * 0.30, 0.34, 0.12, 0.12,
               TX_SCALE, d.body_c(c2));
        }
        // capit besar depan (pinch telegraph)
        let raise = if d.state == SlimeState::Windup {
            0.30 } else { 0.0 };
        d.bx(b, sgn * 0.52, 0.42 + raise, 0.52,
           0.36, 0.34, 0.40, TX_SCALE, d.body_c(c));
        d.bx(b, sgn * 0.52, 0.62 + raise, 0.72,
           0.16, 0.24, 0.24, TX_SCALE, d.body_c(c2));
        // tangkai mata
        d.bx(b, sgn * 0.16, 0.72, 0.30, 0.09, 0.34,
           0.09, TX_SCALE, d.body_c(c2));
        d.bx(b, sgn * 0.16, 0.94, 0.30, 0.14, 0.14,
           0.14, TX_ROCK, eye);
    }
    d.bx(b, 0.0, 0.40 + bob, 0.0, 1.05, 0.48, 0.78,
       TX_SCALE, d.body_c(c));
    d.bx(b, 0.0, 0.68 + bob, -0.05, 0.80, 0.14, 0.55,
       TX_SCALE, d.body_c(c2));}
pub(crate) fn voice() -> (Buf, f32, f32) {
    let mut b = buf(0.7);
    for (st, f) in [(0.0f32, 950.0f32), (0.14, 780.0),
                    (0.30, 1100.0)] {
        osc(&mut b, st, 0.12, f, f * 0.45, 0.55, 0.0,
            &[(1.0, 1.0), (2.7, 0.35)], 10.0);
    }
    noise(&mut b, 0.0, 0.4, 0.3, 0.0, 0.2, 0.05, 0.4, 0,
          0xc4ab);
    (b, 0.82, 0.12)
}
