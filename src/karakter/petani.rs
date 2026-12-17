// Peran warga: petani (indeks peran di registry mod.rs).
use crate::*;
pub(crate) const ROLE_IDX: usize = 0;
pub(crate) const ROLE: &str = "petani";
pub(crate) const LINES: &[&str] = &[
    "Sawah tidak pernah berbohong: yang dirawat, itu yang dipanen.",
    "Slime menginjak pematang lagi. Untung ada kalian yang berkeliling.",
    "Air irigasi dibagi bergiliran. Hidup juga begitu, harus mau antre.",
    "Bibit yang baik pun butuh tanah yang sabar. Jangan tergesa menilai orang.",
];
// palet (top, bottom, accent) Tilabataila + Tomini
pub(crate) const PALETTE: ([f32; 3], [f32; 3], [f32; 3]) =
    ([0.3, 0.56, 0.26], [0.49, 0.35, 0.21], [0.92, 0.68, 0.28]);
pub(crate) fn hat(_female: bool) -> u8 { 6 }
pub(crate) const WORK: Activity = Activity::Fields;
