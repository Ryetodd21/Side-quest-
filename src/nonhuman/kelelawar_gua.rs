// Kelelawar Gua: definisi, otak, kelemahan, render, suara.
// Dipisah dari grind/combat/combat_mage/render3d/audio
// (behavior-preserving; angka lama persis).
use crate::*;
pub(crate) const MON_BAT: u8 = 9;
pub(crate) const SPEC: MonsterSpec = MonsterSpec {
    name: "Kelelawar Gua", hp: 4, dmg: 1, xp: 9, chase: 1.2, windup: 0.28, lunge: 1.3, ranged: false, scale: 0.55, heavy: false };
// (predict, strafe, kite, retreat_hp, pack) otak per spesies
pub(crate) const BRAIN: (f32, f32, f32, f32, bool) = (0.20, 1.15, 0.0, 0.30, false);
// (lemah, tahan) elemen mage: Api0 Air1 Petir2 Tanah3 Cahaya4
pub(crate) const WEAKNESS: (u8, u8) = (4, 3);
pub(crate) const VOICE_FAM: i32 = 5;
pub(crate) const WINDUP_RANGE: f32 = WINDUP_R;
pub(crate) const PACK: usize = 1;
pub(crate) const CONTACT_R: f32 = 30.0;
pub(crate) const FLYING: bool = true;

pub(crate) fn render(d: &MonsterDraw, b: &mut B) {
    // terbang: badan + sayap mengepak, melayang
    let hover = 1.15 + (d.time * 7.0 + d.x).sin() * 0.14;
    let flap = (d.time * 16.0 + d.x * 2.0).sin() * 0.34;
    let c = Color::new(0.38, 0.30, 0.52, 1.0);
    let wing = Color::new(0.52, 0.40, 0.72, 1.0);
    for sgn in [-1.0f32, 1.0] {
        d.bx(b, sgn * 0.48, hover + flap, -0.05,
           0.62, 0.08, 0.42, TX_FUR, d.body_c(wing));
        d.bx(b, sgn * 0.85, hover + flap * 1.5, -0.12,
           0.34, 0.07, 0.30, TX_FUR, d.body_c(wing));
        d.bx(b, sgn * 0.14, hover + 0.34, 0.05,
           0.12, 0.28, 0.08, TX_FUR, d.body_c(c));
        d.bx(b, sgn * 0.11, hover + 0.08, 0.26,
           0.09, 0.09, 0.05, TX_WALL_WHITE,
           Color::new(1.9, 0.4, 0.4, 1.0));
    }
    d.bx(b, 0.0, hover, 0.0, 0.44, 0.50, 0.52,
       TX_FUR, d.body_c(c));
    d.bx(b, 0.0, hover - 0.12, 0.28, 0.26, 0.20, 0.14,
       TX_FUR, d.body_c(Color::new(0.85, 0.65, 0.70, 1.0)));}
pub(crate) fn voice() -> (Buf, f32, f32) {
    let mut b = buf(0.7);
    osc(&mut b, 0.0, 0.16, 3400.0, 2100.0, 0.4, -0.2,
        &[(1.0, 1.0), (2.0, 0.2)], 4.0);
    osc(&mut b, 0.20, 0.20, 3600.0, 1900.0, 0.45, 0.2,
        &[(1.0, 1.0), (2.0, 0.2)], 4.0);
    (b, 0.82, 0.12)
}
