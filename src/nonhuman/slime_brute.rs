// Slime Brute: definisi, otak, kelemahan, render, suara.
// Dipisah dari grind/combat/combat_mage/render3d/audio
// (behavior-preserving; angka lama persis).
use crate::*;
pub(crate) const MON_BRUTE: u8 = 1;
pub(crate) const SPEC: MonsterSpec = MonsterSpec {
    name: "Slime Brute", hp: 14, dmg: 2, xp: 18, chase: 0.72, windup: 0.55, lunge: 0.85, ranged: false, scale: 1.45, heavy: true };
// (predict, strafe, kite, retreat_hp, pack) otak per spesies
pub(crate) const BRAIN: (f32, f32, f32, f32, bool) = (0.05, 0.05, 0.0, 0.0, false);
// (lemah, tahan) elemen mage: Api0 Air1 Petir2 Tanah3 Cahaya4
pub(crate) const WEAKNESS: (u8, u8) = (2, 3);
pub(crate) const VOICE_FAM: i32 = 0;
pub(crate) const WINDUP_RANGE: f32 = WINDUP_R;
pub(crate) const PACK: usize = 1;
pub(crate) const CONTACT_R: f32 = 30.0;
pub(crate) const FLYING: bool = false;

pub(crate) fn render(d: &MonsterDraw, b: &mut B) {
    let dark = Color::new(0.14, 0.12, 0.16, 1.0);
    let c = Color::new(1.15, 0.62, 1.25, 1.0);
    b.cube(d.x - d.size / 2.0, 0.0, d.z - d.size / 2.0,
           d.x + d.size / 2.0, d.hgt, d.z + d.size / 2.0,
           TX_SLIME, d.body_c(c));
    b.quad([vec3(d.x - d.size/2.0, 0.0, d.z + d.size/2.0 + 0.01),
             vec3(d.x + d.size/2.0, 0.0, d.z + d.size/2.0 + 0.01),
             vec3(d.x + d.size/2.0, d.hgt, d.z + d.size/2.0 + 0.01),
             vec3(d.x - d.size/2.0, d.hgt, d.z + d.size/2.0 + 0.01)],
            TX_SLIME_FACE, d.body_c(c));
        for sgn in [-1.0f32, 1.0] {
            d.bx(b, sgn * 0.34, 0.92, 0.0, 0.20, 0.28,
               0.20, TX_WALL_WHITE,
               Color::new(1.55, 1.45, 1.18, 1.0));
            d.bx(b, sgn * 0.44, 1.20, 0.0, 0.14, 0.30,
               0.14, TX_WALL_WHITE,
               Color::new(1.75, 1.65, 1.35, 1.0));
            d.bx(b, sgn * 0.22, 0.62, 0.48, 0.22, 0.07,
               0.05, TX_ROCK, dark);
        }
}
