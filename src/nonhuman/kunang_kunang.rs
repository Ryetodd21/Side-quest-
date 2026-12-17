// Kunang-kunang berdenyut senja-malam (FX, tanpa state).
// Posisi partikel bersama serbuk sari dihitung pemanggil;
// cabang siang (serbuk sari) bukan hewan, tetap di render_alam.
use crate::*;
pub(crate) fn render_glow(b: &mut B, ph: f32, px: f32, py: f32, pz: f32) {
    let glow = 0.55 + 0.45 * (ph * 3.2).sin().abs();
    let sz = 0.15 + glow * 0.09;
    b.cross(px, py - sz * 0.5, pz, sz, sz, TX_EMBER,
            Color::new(1.95 * glow, 2.25 * glow, 0.85, 0.78 + 0.2 * glow));
}
