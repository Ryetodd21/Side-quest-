// Camar: definisi, render FX, suara ambient.
// Dipisah dari render_alam/audio (behavior-preserving).
use crate::*;
pub(crate) fn audible(phase: Phase) -> bool { phase != Phase::Night }
pub(crate) fn render_sea(b: &mut B, t: f32, tx: i32, ty: i32, h: u32) {
    // camar melingkar di atas laut
    let a = t * 0.35 + h as f32;
    let (x, z) = (tx as f32 + a.cos() * 4.0,
                  ty as f32 + a.sin() * 4.0);
    let flap = (t * 7.0 + h as f32).sin() * 0.16;
    b.cube(x - 0.45, 4.6 + flap, z - 0.15,
           x + 0.45, 4.7 + flap, z + 0.15,
           TX_WALL_WHITE, WHITE);
}
pub(crate) fn voice() -> (Buf, f32, f32) {
    let mut b = buf(0.85);
    syllable(&mut b, 0.0, 0.55, 1250.0, 720.0, 0.55, -0.15,
             1800.0, 3400.0, 0.75);
    syllable(&mut b, 0.42, 0.38, 1050.0, 680.0, 0.42, 0.2,
             1650.0, 3200.0, 0.7);
    noise(&mut b, 0.0, 0.7, 0.14, 0.0, 0.3, 0.12, 0.6, 1,
          0x6011);
    (b, 0.78, 0.10)
}
