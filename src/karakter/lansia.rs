// Lansia warga (age=2): duduk masjid/plaza pagi-petang.
use crate::*;
pub(crate) const AGE: u8 = 2;
pub(crate) const SCALE: f32 = 0.94; // ~169 cm, tetap rentang dewasa
pub(crate) const REACT: (f32, f32, f32) = (300.0, 240.0, 58.0);
// rambut abu, wajah tua, Upia Karanji bila pria (hat 0)
pub(crate) fn apply_style(st: &mut PersonStyle) {
    st.face = 2;
    st.hair = Color::new(0.78, 0.80, 0.84, 1.0);
    if st.hat == 0 { st.hat = 7; }
}
pub(crate) fn activity(phase: Phase, pick: usize) -> Activity {
    use Activity::*;
    match phase {
        Phase::Night | Phase::Midday => Home,
        Phase::Dawn => Mosque,
        _ => if pick % 2 == 0 { Plaza } else { Mosque },
    }
}
