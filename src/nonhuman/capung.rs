// Capung melayang di atas air (FX, tanpa state).
use crate::*;
pub(crate) fn render_hover(b: &mut B, t: f32, tx: i32, ty: i32, h: u32) -> usize {
    let ph = t * 1.3 + h as f32;
    let (dx, dz) = (tx as f32 + 0.5 + ph.sin() * 1.4,
                    ty as f32 + 0.5 + (ph * 0.7).cos() * 1.1);
    cube_at(b, vec3(dx, 0.75 + (ph * 3.0).sin() * 0.12, dz),
            0.09, TX_GEM, Color::new(0.8, 1.9, 2.2, 1.0));
    let flap = (t * 28.0).sin().abs() * 0.16;
    b.quad([vec3(dx - 0.22, 0.82 + flap, dz),
            vec3(dx + 0.22, 0.82 + flap, dz),
            vec3(dx + 0.22, 0.82, dz + 0.1),
            vec3(dx - 0.22, 0.82, dz + 0.1)],
           TX_WALL_WHITE, Color::new(1.8, 2.0, 2.2, 0.55));
    2
}
