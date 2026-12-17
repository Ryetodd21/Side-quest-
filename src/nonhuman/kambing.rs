// Kambing: definisi, render/animasi, suara ambient.
// Dipisah dari render_alam/audio (behavior-preserving).
use crate::*;
pub(crate) const AN_GOAT: u8 = 2;
pub(crate) const SHADOW_W: f32 = 0.55;
pub(crate) fn audible(phase: Phase) -> bool { phase != Phase::Night }
pub(crate) fn render(d: &AnimalDraw, b: &mut B) {
    let graze = ((d.time * 0.5 + d.hash as f32).sin() > 0.2) as i32
        as f32;
    d.bx(b, 0.0, 0.42, 0.0, 0.85, 0.5, 0.42, TX_FUR,
       Color::new(1.25, 1.05, 0.85, 1.0));
    d.bx(b, 0.55, 0.72 - graze * 0.42, 0.0, 0.3, 0.3, 0.26,
       TX_FUR, Color::new(1.35, 1.15, 0.9, 1.0));
    d.bx(b, 0.48, 1.02 - graze * 0.42, 0.14, 0.08, 0.3, 0.08,
       TX_STONE, WHITE);
    d.bx(b, 0.48, 1.02 - graze * 0.42, -0.14, 0.08, 0.3,
       0.08, TX_STONE, WHITE);
    d.eye(b, 0.62, 0.86 - graze * 0.42, 0.14);
    d.eye(b, 0.62, 0.86 - graze * 0.42, -0.14);
    d.bx(b, -0.5, 0.78, 0.0, 0.1, 0.3, 0.1, TX_FUR,
       shade(WHITE, 0.9)); // ekor kambing naik
    for (lx, lz) in [(-0.32, 0.14), (-0.32, -0.14),
                     (0.32, 0.14), (0.32, -0.14)] {
        d.bx(b, lx, 0.0, lz, 0.11, 0.42, 0.11, TX_FUR,
           shade(WHITE, 0.85));
    }}
pub(crate) fn voice() -> (Buf, f32, f32) {
    let mut b = buf(0.85);
    // dari 5 segmen pendek tumpang tindih (vibrato
    // syllable saja terbaca nada manusia bergetar)
    for k in 0..5 {
        let st = k as f32 * 0.11;
        syllable(&mut b, st, 0.20,
                 540.0 - k as f32 * 22.0,
                 500.0 - k as f32 * 22.0,
                 if k % 2 == 0 { 0.74 } else { 0.48 },
                 0.0, 1020.0, 2250.0, 1.0);
    }
    syllable(&mut b, 0.05, 0.55, 1080.0, 880.0, 0.18, 0.08,
             1500.0, 3000.0, 1.0);
    (b, 0.78, 0.10)
}
