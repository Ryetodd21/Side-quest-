// Slime: definisi, otak, kelemahan, render, suara.
// Dipisah dari grind/combat/combat_mage/render3d/audio
// (behavior-preserving; angka lama persis).
use crate::*;
pub(crate) const MON_SLIME: u8 = 0;
pub(crate) const SPEC: MonsterSpec = MonsterSpec {
    name: "Slime", hp: 6, dmg: 1, xp: 8, chase: 1.0, windup: 0.38, lunge: 1.0, ranged: false, scale: 1.0, heavy: false };
// (predict, strafe, kite, retreat_hp, pack) otak per spesies
pub(crate) const BRAIN: (f32, f32, f32, f32, bool) = (0.0, 0.10, 0.0, 0.0, false);
// (lemah, tahan) elemen mage: Api0 Air1 Petir2 Tanah3 Cahaya4
pub(crate) const WEAKNESS: (u8, u8) = (0, 1);
pub(crate) const VOICE_FAM: i32 = 0;
pub(crate) const WINDUP_RANGE: f32 = WINDUP_R;
pub(crate) const PACK: usize = 1;
pub(crate) const CONTACT_R: f32 = 30.0;
pub(crate) const FLYING: bool = false;

pub(crate) fn render(d: &MonsterDraw, b: &mut B) {
    let c = Color::new(0.75, 1.45, 0.62, 1.0);
    b.cube(d.x - d.size / 2.0, 0.0, d.z - d.size / 2.0,
           d.x + d.size / 2.0, d.hgt, d.z + d.size / 2.0,
           TX_SLIME, d.body_c(c));
    b.quad([vec3(d.x - d.size/2.0, 0.0, d.z + d.size/2.0 + 0.01),
             vec3(d.x + d.size/2.0, 0.0, d.z + d.size/2.0 + 0.01),
             vec3(d.x + d.size/2.0, d.hgt, d.z + d.size/2.0 + 0.01),
             vec3(d.x - d.size/2.0, d.hgt, d.z + d.size/2.0 + 0.01)],
            TX_SLIME_FACE, d.body_c(c));
}
pub(crate) fn voice() -> (Buf, f32, f32) {
    let mut b = buf(0.7);
    osc(&mut b, 0.0, 0.28, 420.0, 180.0, 0.6, 0.0,
        &[(1.0, 1.0), (2.4, 0.3)], 6.0);
    noise(&mut b, 0.0, 0.3, 0.45, 0.1, 0.28, 0.06, 0.3, 0,
          0x5117);
    osc(&mut b, 0.30, 0.22, 520.0, 240.0, 0.45, -0.1,
        &[(1.0, 1.0), (2.4, 0.3)], 7.0);
    (b, 0.82, 0.12)
}
