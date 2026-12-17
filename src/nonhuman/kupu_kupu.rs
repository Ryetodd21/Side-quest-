// Kupu-kupu di atas rumput/bunga siang (FX, tanpa state).
use crate::*;
pub(crate) fn render_day(b: &mut B, t: f32, tx: i32, ty: i32, h: u32,
        rain_amt: f32) -> usize {
    let bs = (1.0 - rain_amt * 4.0).clamp(0.0, 1.0);
    let ph = t * 0.9 + h as f32;
    let (bx2, bz2) = (tx as f32 + 0.5 + ph.sin() * 1.8,
                      ty as f32 + 0.5 + (ph * 0.8).cos() * 1.4);
    let flap = (t * 16.0 + h as f32).sin().abs();
    for side in [-1.0f32, 1.0] {
        b.quad([vec3(bx2, 0.85, bz2),
                vec3(bx2 + side * 0.2 * bs, 0.85 + flap * 0.16 * bs, bz2 + 0.08 * bs),
                vec3(bx2 + side * 0.2 * bs, 0.85 + flap * 0.16 * bs, bz2 - 0.14 * bs),
                vec3(bx2, 0.85, bz2 - 0.06 * bs)],
               TX_BANNER, Color::new(1.9, 1.2, 1.7, 1.0));
    }
    2
}
