// Raja Slime (indeks Brute lama, save kompatibel): definisi, otak, kelemahan, render, suara.
// Dipisah dari grind/combat/combat_mage/render3d/audio
// (behavior-preserving; angka lama persis).
use crate::*;
pub(crate) const MON_BRUTE: u8 = 1;
pub(crate) const SPEC: MonsterSpec = MonsterSpec {
    name: "Raja Slime", hp: 12, dmg: 2, xp: 18, chase: 0.72, windup: 0.80, lunge: 0.85, ranged: false, scale: 1.45, heavy: true };
// (predict, strafe, kite, retreat_hp, pack) otak per spesies
pub(crate) const BRAIN: (f32, f32, f32, f32, bool) = (0.05, 0.05, 0.0, 0.0, false);
// (lemah, tahan) elemen mage: Api0 Air1 Petir2 Tanah3 Cahaya4
pub(crate) const WEAKNESS: (u8, u8) = (2, 3);
pub(crate) const VOICE_FAM: i32 = 0;
pub(crate) const WINDUP_RANGE: f32 = 360.0;
pub(crate) const PACK: usize = 1;
pub(crate) const CONTACT_R: f32 = 30.0;
pub(crate) const FLYING: bool = false;

pub(crate) fn render(d: &MonsterDraw, b: &mut B) {
    crate::nonhuman::slime::render_gel(d, b, true);
}
