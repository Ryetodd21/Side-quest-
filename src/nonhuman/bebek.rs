// Bebek: definisi, render/animasi, suara ambient.
// Dipisah dari render_alam/audio (behavior-preserving).
use crate::*;
pub(crate) const AN_DUCK: u8 = 1;
pub(crate) const SHADOW_W: f32 = 0.34;
pub(crate) fn audible(phase: Phase) -> bool { phase != Phase::Night }
pub(crate) fn render(d: &AnimalDraw, b: &mut B) {
    d.bx(b, 0.0, -0.05 + d.bob, 0.0, 0.5, 0.3, 0.36,
       TX_FEATHER, WHITE);
    d.bx(b, 0.3, 0.22, 0.0, 0.22, 0.24, 0.22,
       TX_GRASS_DARK, Color::new(0.7, 1.5, 0.8, 1.0));
    d.bx(b, 0.47, 0.28, 0.0, 0.16, 0.08, 0.16,
       TX_FIELD_GOLD, Color::new(1.6, 1.15, 0.4, 1.0));
    d.eye(b, 0.36, 0.38, 0.12);
    d.eye(b, 0.36, 0.38, -0.12);
    d.bx(b, -0.3, 0.18, 0.0, 0.16, 0.14, 0.2,
       TX_FEATHER, shade(WHITE, 0.92)); // ekor
}
pub(crate) fn voice() -> (Buf, f32, f32) {
    let mut b = buf(0.85);
    // rough penuh) dua hentakan menurun, jeda jelas
    syllable(&mut b, 0.0, 0.17, 360.0, 250.0, 0.78, -0.1,
             820.0, 1650.0, 1.0);
    syllable(&mut b, 0.24, 0.20, 330.0, 215.0, 0.72, 0.12,
             780.0, 1550.0, 1.0);
    noise(&mut b, 0.0, 0.42, 0.14, 0.0, 0.2, 0.08, 0.5, 2,
          0xd00c);
    (b, 0.78, 0.10)
}
