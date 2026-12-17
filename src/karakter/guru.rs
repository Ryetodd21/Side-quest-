// Peran warga: guru (indeks peran di registry mod.rs).
use crate::*;
pub(crate) const ROLE_IDX: usize = 2;
pub(crate) const ROLE: &str = "guru";
pub(crate) const LINES: &[&str] = &[
    "Anak-anak desa belajar membaca di serambi rumahku tiap sore.",
    "Ilmu yang dibagikan tidak berkurang, malah bertambah di kepala sendiri.",
    "Bertanya itu bukan tanda bodoh, itu tanda mulai pintar.",
    "Kampus Hikari jauh, tapi semangat belajarnya sampai ke desa kami.",
];
// palet (top, bottom, accent) Tilabataila + Tomini
pub(crate) const PALETTE: ([f32; 3], [f32; 3], [f32; 3]) =
    ([0.9, 0.86, 0.78], [0.24, 0.26, 0.38], [0.72, 0.22, 0.28]);
pub(crate) fn hat(female: bool) -> u8 { if female { 3 } else { 7 } }
pub(crate) const WORK: Activity = Activity::Campus;
