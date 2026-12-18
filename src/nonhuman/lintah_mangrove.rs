// Lintah Mangrove: definisi, otak, kelemahan, render, suara.
// Dipisah dari grind/combat/combat_mage/render3d/audio
// (behavior-preserving; angka lama persis).
use crate::*;
pub(crate) const MON_LEECH: u8 = 6;
pub(crate) const SPEC: MonsterSpec = MonsterSpec {
    name: "Lintah Mangrove", hp: 6, dmg: 1, xp: 10, chase: 0.8, windup: 0.40, lunge: 0.95, ranged: false, scale: 0.75, heavy: false };
// (predict, strafe, kite, retreat_hp, pack) otak per spesies
pub(crate) const BRAIN: (f32, f32, f32, f32, bool) = (0.10, 0.15, 0.0, 0.0, false);
// (lemah, tahan) elemen mage: Api0 Air1 Petir2 Tanah3 Cahaya4
pub(crate) const WEAKNESS: (u8, u8) = (0, 1);
pub(crate) const VOICE_FAM: i32 = 4;
pub(crate) const WINDUP_RANGE: f32 = WINDUP_R;
pub(crate) const PACK: usize = 1;
pub(crate) const CONTACT_R: f32 = 30.0;
pub(crate) const FLYING: bool = false;

pub(crate) const CONTACT_HEAL: i32 = 1; // menempel: pulih saat kontak

pub(crate) fn render(d: &MonsterDraw, b: &mut B) {
    let eye = Color::new(0.08, 0.08, 0.12, 1.0);
    // segmen rendah bergelombang; ular hijau, lintah ungu
    let (c, c2) = (Color::new(0.48, 0.26, 0.55, 1.0),
         Color::new(0.72, 0.40, 0.62, 1.0));
    for k in 0..5 {
        let lz = 0.55 - k as f32 * 0.28;
        let sway = (d.time * 6.0 + k as f32 * 1.2).sin()
            * 0.10;
        let wdt = 0.42 - k as f32 * 0.045;
        d.bx(b, sway, 0.20, lz, wdt, 0.36, 0.30,
           TX_SLIME,
           d.body_c(if k % 2 == 0 { c } else { c2 }));
    }
    d.bx(b, 0.0, 0.42, 0.78, 0.40, 0.34, 0.36,
       TX_SLIME, d.body_c(c));
    for sgn in [-1.0f32, 1.0] {
        d.bx(b, sgn * 0.12, 0.50, 0.97, 0.09, 0.09,
           0.05, TX_ROCK,
           eye);
    }
        { // mulut lintah
        d.bx(b, 0.0, 0.36, 0.98, 0.24, 0.16, 0.06,
           TX_WALL_WHITE, Color::new(1.6, 0.4, 0.5, 1.0));
    }}
