// Ubur Pesisir: definisi, otak, kelemahan, render, suara.
// Dipisah dari grind/combat/combat_mage/render3d/audio
// (behavior-preserving; angka lama persis).
use crate::*;
pub(crate) const MON_JELLY: u8 = 10;
pub(crate) const SPEC: MonsterSpec = MonsterSpec {
    name: "Ubur Pesisir", hp: 6, dmg: 1, xp: 11, chase: 0.7, windup: 0.50, lunge: 1.0, ranged: true, scale: 1.0, heavy: false };
// (predict, strafe, kite, retreat_hp, pack) otak per spesies
pub(crate) const BRAIN: (f32, f32, f32, f32, bool) = (0.25, 0.35, 205.0, 0.25, false);
// (lemah, tahan) elemen mage: Api0 Air1 Petir2 Tanah3 Cahaya4
pub(crate) const WEAKNESS: (u8, u8) = (2, 1);
pub(crate) const VOICE_FAM: i32 = 4;
pub(crate) const WINDUP_RANGE: f32 = 230.0;
pub(crate) const PACK: usize = 1;
pub(crate) const CONTACT_R: f32 = 30.0;
pub(crate) const FLYING: bool = false;

pub(crate) fn render(d: &MonsterDraw, b: &mut B) {
    let eye = Color::new(0.08, 0.08, 0.12, 1.0);
    // kubah tembus cahaya + tentakel bergoyang
    let hover = 0.72 + (d.time * 4.0 + d.x).sin() * 0.10;
    let c = Color::new(0.55, 0.80, 1.15, 0.82);
    d.bx(b, 0.0, hover, 0.0, 0.72, 0.55, 0.72,
       TX_SLIME, d.body_c(c));
    d.bx(b, 0.0, hover + 0.34, 0.0, 0.50, 0.24, 0.50,
       TX_WALL_WHITE,
       d.body_c(Color::new(0.75, 0.92, 1.25, 0.85)));
    for k in 0..5 {
        let lx = -0.28 + k as f32 * 0.14;
        let sway = (d.time * 5.0 + k as f32).sin() * 0.08;
        d.bx(b, lx + sway, hover - 0.48, 0.0,
           0.09, 0.55, 0.09, TX_WALL_WHITE,
           d.body_c(Color::new(0.65, 0.85, 1.2, 0.8)));
    }
    for sgn in [-1.0f32, 1.0] {
        d.bx(b, sgn * 0.14, hover + 0.05, 0.38,
           0.09, 0.12, 0.05, TX_ROCK, eye);
    }}
