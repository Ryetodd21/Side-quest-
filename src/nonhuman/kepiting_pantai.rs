// Kepiting pantai kecil menyamping di tepi laut (FX ambient).
use crate::*;
pub(crate) fn render_shore(b: &mut B, t: f32, tx: i32, ty: i32, h: u32) {
    let sc = (t * 0.8 + h as f32).sin() * 0.5;
    let (x, z) = (tx as f32 + 0.5 + sc, ty as f32 + 0.5);
    b.cube(x - 0.17, 0.02, z - 0.13, x + 0.17, 0.17, z + 0.13,
           TX_WALL_WHITE, Color::new(1.7, 0.62, 0.4, 1.0));
}
