// Peran warga: pedagang (indeks peran di registry mod.rs).
use crate::*;
pub(crate) const ROLE_IDX: usize = 5;
pub(crate) const ROLE: &str = "pedagang";
pub(crate) const LINES: &[&str] = &[
    "Warungku kecil, tapi tetangga tidak pernah pulang dengan tangan kosong.",
    "Harga jujur membuat pelanggan kembali. Untung sedikit, berkah banyak.",
    "Bahan dan ikan surplusmu kubeli. Koinnya pakai untuk bekal perjalanan.",
    "Dagangan habis bukan masalah, yang masalah kalau kepercayaan habis.",
];
// palet (top, bottom, accent) Tilabataila + Tomini
pub(crate) const PALETTE: ([f32; 3], [f32; 3], [f32; 3]) =
    ([0.76, 0.42, 0.24], [0.42, 0.26, 0.2], [0.85, 0.24, 0.28]);
pub(crate) fn hat(female: bool) -> u8 { if female { 3 } else { 0 } }
pub(crate) const WORK: Activity = Activity::Shop;
