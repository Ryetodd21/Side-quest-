// Anak warga (age=1): bermain alun-alun/pasar, tidak pernah
// menyerang (kabur saat diejek/diserang; eksekusi di main).
use crate::*;
pub(crate) const AGE: u8 = 1;
pub(crate) const SCALE: f32 = 0.678; // ~122 cm dari geometri 180 cm
// (radius sadar, jarak aman, kecepatan menjauh) saat ada hostile
pub(crate) const REACT: (f32, f32, f32) = (340.0, 300.0, 86.0);
pub(crate) fn activity(phase: Phase, pick: usize) -> Activity {
    use Activity::*;
    match phase {
        Phase::Night | Phase::Midday => Home,
        Phase::Dawn => Market,
        _ => if pick % 2 == 0 { Plaza } else { Market },
    }
}
