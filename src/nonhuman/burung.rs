// Burung: definisi, render FX, suara ambient.
// Dipisah dari render_alam/audio (behavior-preserving).
use crate::*;
pub(crate) fn audible(phase: Phase) -> bool { phase != Phase::Night }
pub(crate) fn render_flock(b: &mut B, t: f32, focus: Vec3) -> usize {
    // formasi V gelap melintas (siklus 47 dtk)
    let mut n = 0;
    let bcyc = (t % 47.0) / 47.0;
    if bcyc < 0.22 {
        let bx = focus.x - 34.0 + bcyc / 0.22 * 68.0;
        let bz = focus.z - 16.0 + bcyc * 18.0;
        for k in 0..5 {
            let off = (k as f32 - 2.0).abs();
            let flap = (t * 9.0 + k as f32).sin() * 0.16;
            b.tri([vec3(bx - off * 1.1 - 0.45, 9.5 + flap, bz + off * 0.9),
                   vec3(bx - off * 1.1 + 0.45, 9.5 + flap, bz + off * 0.9),
                   vec3(bx - off * 1.1, 9.5 + flap, bz + off * 0.9 + 0.4)],
                  TX_WALL_WHITE, Color::new(0.16, 0.18, 0.26, 0.9));
            n += 1;
        }
    }
    n
}
pub(crate) fn voice() -> (Buf, f32, f32) {
    let mut b = buf(0.85);
    bird(&mut b, 0.02, 2900.0, -0.35, 0.42, 701);
    bird(&mut b, 0.45, 3400.0, 0.4, 0.36, 709);
    (b, 0.78, 0.10)
}
