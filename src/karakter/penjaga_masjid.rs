// Peran warga: penjaga masjid (indeks peran di registry mod.rs).
use crate::*;
pub(crate) const ROLE_IDX: usize = 3;
pub(crate) const ROLE: &str = "penjaga masjid";
pub(crate) const LINES: &[&str] = &[
    "Masjid kami kecil, tapi pintunya tidak pernah dikunci untuk musafir.",
    "Istirahatlah sebentar. Perjalanan jauh butuh hati yang tenang.",
    "Membersihkan halaman masjid juga belajar: rapi di luar, rapi di dalam.",
    "Lentera dinyalakan bukan untuk dirinya, tapi untuk yang lewat.",
];
// palet (top, bottom, accent) Tilabataila + Tomini
pub(crate) const PALETTE: ([f32; 3], [f32; 3], [f32; 3]) =
    ([0.96, 0.94, 0.89], [0.18, 0.48, 0.32], [0.92, 0.74, 0.28]);
pub(crate) fn hat(_female: bool) -> u8 { 1 }
pub(crate) const WORK: Activity = Activity::Mosque;
pub(crate) const DEFEND_PROVOKE: u8 = 1; // membela desa lebih cepat
