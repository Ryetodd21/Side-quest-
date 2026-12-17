// Ikan melompat: busur + cipratan (FX air, tanpa state).
use crate::*;
pub(crate) fn render_jump(b: &mut B, t: f32, tx: i32, ty: i32, h: u32) -> usize {
    let cyc = (t * 0.32 + (h % 53) as f32 / 53.0).fract();
    if cyc < 0.3 {
        let k = cyc / 0.3;
        cube_at(b, vec3(tx as f32 + 0.2 + k * 0.6,
                        -0.1 + (k * 3.14).sin() * 0.55,
                        ty as f32 + 0.5),
                0.16, TX_WATER, Color::new(1.3, 1.8, 2.2, 1.0));
        1
    } else { 0 }
}
