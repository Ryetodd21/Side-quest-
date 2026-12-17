// Ayam: definisi, render/animasi, suara ambient.
// Dipisah dari render_alam/audio (behavior-preserving).
use crate::*;
pub(crate) const AN_CHICKEN: u8 = 0;
pub(crate) const SHADOW_W: f32 = 0.34;
pub(crate) fn audible(phase: Phase) -> bool { phase != Phase::Night }
pub(crate) fn render(d: &AnimalDraw, b: &mut B) {
    d.bx(b, 0.0, 0.16 + d.bob, 0.0, 0.42, 0.34, 0.34,
       TX_FEATHER, WHITE);
    d.bx(b, 0.26, 0.42 - d.peck * 0.18, 0.0, 0.2, 0.2, 0.2,
       TX_FEATHER, WHITE);
    d.bx(b, 0.4, 0.46 - d.peck * 0.18, 0.0, 0.14, 0.08, 0.1,
       TX_FIELD_GOLD, Color::new(1.6, 1.1, 0.4, 1.0));
    d.bx(b, 0.26, 0.62 - d.peck * 0.18, 0.0, 0.16, 0.1, 0.12,
       TX_ROOF_RED, WHITE);
    d.bx(b, -0.26, 0.4, 0.0, 0.18, 0.26, 0.1,
       TX_FEATHER, shade(WHITE, 0.9));
    d.eye(b, 0.30, 0.52 - d.peck * 0.18, 0.11);
    d.eye(b, 0.30, 0.52 - d.peck * 0.18, -0.11);
    for lx in [-0.1f32, 0.12] { // kaki oranye melangkah
        d.bx(b, lx + (d.time * 6.0 + d.hash as f32).sin() * 0.05,
           0.0, 0.08, 0.05, 0.16, 0.05, TX_FIELD_GOLD,
           Color::new(1.6, 1.0, 0.35, 1.0));
    }}
pub(crate) fn voice() -> (Buf, f32, f32) {
    let mut b = buf(0.85);
    // forman menyempit) + cluck pendek; satu sapuan
    // lama terbaca sirene kecil, bukan ayam
    syllable(&mut b, 0.0, 0.14, 580.0, 860.0, 0.55, -0.1,
             1500.0, 2900.0, 0.7);
    syllable(&mut b, 0.15, 0.16, 900.0, 940.0, 0.62, 0.0,
             1350.0, 2650.0, 0.8);
    syllable(&mut b, 0.32, 0.24, 880.0, 480.0, 0.58, 0.1,
             1150.0, 2300.0, 0.85);
    for st in [0.62f32, 0.73] {
        osc(&mut b, st, 0.06, 980.0, 680.0, 0.32, 0.0,
            &[(1.0, 1.0), (2.6, 0.4)], 10.0);
    }
    (b, 0.78, 0.10)
}
