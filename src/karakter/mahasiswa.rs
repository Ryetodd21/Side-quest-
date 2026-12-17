// Peran warga: mahasiswa (indeks peran di registry mod.rs).
use crate::*;
pub(crate) const ROLE_IDX: usize = 4;
pub(crate) const ROLE: &str = "mahasiswa";
pub(crate) const LINES: &[&str] = &[
    "Aku mahasiswa Kampus Hikari, pulang ke desa tiap akhir pekan.",
    "Tugas kuliah menumpuk, tapi membantu orang tua di ladang tetap nomor satu.",
    "Dulu aku takut merantau. Ternyata berani itu dilatih, bukan ditunggu.",
    "Kalau ke kampus, sampaikan salamku untuk Kakek Gen ya.",
];
// palet (top, bottom, accent) Tilabataila + Tomini
pub(crate) const PALETTE: ([f32; 3], [f32; 3], [f32; 3]) =
    ([0.42, 0.22, 0.62], [0.2, 0.24, 0.42], [0.96, 0.8, 0.34]);
pub(crate) fn hat(female: bool) -> u8 { if female { 3 } else { 0 } }
pub(crate) const WORK: Activity = Activity::Campus;
