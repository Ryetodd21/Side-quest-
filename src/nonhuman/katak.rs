// Katak: definisi, render/animasi, suara ambient.
// Dipisah dari render_alam/audio (behavior-preserving).
use crate::*;
pub(crate) const AN_FROG: u8 = 5;
pub(crate) const SHADOW_W: f32 = 0.34;
pub(crate) fn audible(phase: Phase) -> bool { matches!(phase, Phase::Evening | Phase::Night) }
pub(crate) fn render(d: &AnimalDraw, b: &mut B) {
    let hop = ((d.time * 0.9 + d.hash as f32).sin() > 0.86) as i32
        as f32;
    d.bx(b, 0.0, hop * 0.22, 0.0, 0.34, 0.2, 0.3,
       TX_GRASS_DARK, Color::new(0.8, 1.6, 0.8, 1.0));
    d.bx(b, 0.1, 0.2 + hop * 0.22, 0.1, 0.1, 0.1, 0.1,
       TX_WALL_WHITE, WHITE);
    d.bx(b, 0.1, 0.2 + hop * 0.22, -0.1, 0.1, 0.1, 0.1,
       TX_WALL_WHITE, WHITE);
}
pub(crate) fn voice() -> (Buf, f32, f32) {
    let mut b = buf(0.85);
    // croak 4 pulsa amplitudo cepat di f0 rendah
    for st in [0.0f32, 0.32, 0.60] {
        for j in 0..4 {
            osc(&mut b, st + j as f32 * 0.045, 0.07,
                205.0, 155.0,
                if j % 2 == 0 { 0.68 } else { 0.42 },
                0.0, &[(1.0, 1.0), (2.0, 0.55),
                       (3.0, 0.3)], 6.0);
        }
        noise(&mut b, st, 0.18, 0.16, 0.1, 0.08, 0.04, 0.3,
              0, 0xf206 + (st * 100.0) as u32);
    }
    (b, 0.78, 0.10)
}
