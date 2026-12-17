// Anjing: definisi, render/animasi, suara ambient.
// Dipisah dari render_alam/audio (behavior-preserving).
use crate::*;
pub(crate) const AN_DOG: u8 = 4;
pub(crate) const SHADOW_W: f32 = 0.42;
pub(crate) fn audible(phase: Phase) -> bool { phase != Phase::Night }
pub(crate) fn render(d: &AnimalDraw, b: &mut B) {
    let (bw, bh, leg) = (0.62, 0.34, 0.3);
    let tint = Color::new(1.3, 1.0, 0.7, 1.0);
    d.bx(b, 0.0, leg + d.bob, 0.0, bw, bh, 0.3, TX_FUR, tint);
    d.bx(b, bw / 2.0 + 0.1, leg + bh - 0.05, 0.0, 0.26, 0.26,
       0.26, TX_FUR, tint);
    d.bx(b, bw / 2.0 + 0.06, leg + bh + 0.2, 0.09, 0.09, 0.16,
       0.09, TX_FUR, shade(tint, 0.9));
    d.bx(b, bw / 2.0 + 0.06, leg + bh + 0.2, -0.09, 0.09,
       0.16, 0.09, TX_FUR, shade(tint, 0.9));
    // ekor naik melengkung (kucing) / kibas (anjing)
    let wag = (d.time * 5.0 + d.hash as f32).sin() * 0.1;
    d.bx(b, -bw / 2.0 - 0.08, leg + bh, wag, 0.09,
       0.3, 0.09, TX_FUR,
       shade(tint, 0.95));
    d.eye(b, bw / 2.0 + 0.2, leg + bh + 0.08, 0.14);
    d.eye(b, bw / 2.0 + 0.2, leg + bh + 0.08, -0.14);
    d.bx(b, bw / 2.0 + 0.24, leg + bh - 0.08, 0.0, 0.1,
       0.09, 0.12, TX_WALL_WHITE,
       Color::new(0.25, 0.16, 0.14, 1.0)); // hidung
    let step = (d.time * 7.0 + d.hash as f32).sin() * 0.05;
    for (lx, lz) in [(-bw / 3.0, 0.1), (-bw / 3.0, -0.1),
                     (bw / 3.0, 0.1), (bw / 3.0, -0.1)] {
        d.bx(b, lx + if lz > 0.0 { step } else { -step },
           0.0, lz, 0.09, leg, 0.09, TX_FUR,
           shade(tint, 0.85));
    }}
pub(crate) fn voice() -> (Buf, f32, f32) {
    let mut b = buf(0.85);
    // dentum dada; segmen panjang lama terbaca geram
    syllable(&mut b, 0.0, 0.13, 300.0, 185.0, 0.88, -0.1,
             720.0, 1500.0, 0.9);
    thump(&mut b, 0.0, 150.0, 85.0, 0.35, 0.0, 0.10);
    syllable(&mut b, 0.22, 0.16, 320.0, 175.0, 0.82, 0.12,
             700.0, 1450.0, 0.9);
    thump(&mut b, 0.22, 145.0, 80.0, 0.32, 0.05, 0.10);
    noise(&mut b, 0.0, 0.38, 0.16, 0.0, 0.12, 0.05, 0.4,
          2, 0xd06);
    (b, 0.78, 0.10)
}
