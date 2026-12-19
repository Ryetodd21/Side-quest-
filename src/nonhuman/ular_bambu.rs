// Ular Bambu: definisi, otak, kelemahan, render, suara.
// Dipisah dari grind/combat/combat_mage/render3d/audio
// (behavior-preserving; angka lama persis).
use crate::*;
pub(crate) const MON_SNAKE: u8 = 3;
pub(crate) const SPEC: MonsterSpec = MonsterSpec {
    name: "Ular Bambu", hp: 5, dmg: 1, xp: 11, chase: 0.85, windup: 0.45, lunge: 1.0, ranged: true, scale: 0.75, heavy: false };
// (predict, strafe, kite, retreat_hp, pack) otak per spesies
pub(crate) const BRAIN: (f32, f32, f32, f32, bool) = (0.35, 0.55, 215.0, 0.30, false);
// (lemah, tahan) elemen mage: Api0 Air1 Petir2 Tanah3 Cahaya4
pub(crate) const WEAKNESS: (u8, u8) = (0, 2);
pub(crate) const VOICE_FAM: i32 = 2;
pub(crate) const WINDUP_RANGE: f32 = 230.0;
pub(crate) const PACK: usize = 1;
pub(crate) const CONTACT_R: f32 = 30.0;
pub(crate) const FLYING: bool = false;

pub(crate) fn render(d: &MonsterDraw, b: &mut B) {
    // segmen rendah bergelombang; ular hijau, lintah ungu
    let (c, c2) = (Color::new(0.30, 0.72, 0.30, 1.0),
         Color::new(0.75, 0.85, 0.35, 1.0));
    for k in 0..5 {
        let lz = 0.55 - k as f32 * 0.28;
        let sway = (d.time * 6.0 + k as f32 * 1.2).sin()
            * 0.10;
        let wdt = 0.42 - k as f32 * 0.045;
        d.bx(b, sway, 0.20, lz, wdt, 0.36, 0.30,
           TX_SCALE,
           d.body_c(if k % 2 == 0 { c } else { c2 }));
    }
    d.bx(b, 0.0, 0.42, 0.78, 0.40, 0.34, 0.36,
       TX_SCALE, d.body_c(c));
    for sgn in [-1.0f32, 1.0] {
        d.bx(b, sgn * 0.12, 0.50, 0.97, 0.09, 0.09,
           0.05, TX_ROCK,
           Color::new(1.8, 1.5, 0.3, 1.0));
    }
    { // lidah bercabang merah
        d.bx(b, 0.0, 0.36, 1.08, 0.07, 0.05, 0.26,
           TX_WALL_WHITE, Color::new(1.9, 0.35, 0.4, 1.0));
    }}
pub(crate) fn voice() -> (Buf, f32, f32) {
    let mut b = buf(0.7);
    for st in [0.0f32, 0.22, 0.44] {
        noise(&mut b, st, 0.20, 0.55, 0.0, 0.75, 0.6, 0.95,
              1, 0x51a3 + (st * 100.0) as u32);
    }
    (b, 0.82, 0.12)
}
