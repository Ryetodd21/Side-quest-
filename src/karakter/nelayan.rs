// Peran warga: nelayan (indeks peran di registry mod.rs).
use crate::*;
pub(crate) const ROLE_IDX: usize = 1;
pub(crate) const ROLE: &str = "nelayan";
pub(crate) const LINES: &[&str] = &[
    "Sungai mengajarkan menunggu. Ikan datang pada yang tidak ribut.",
    "Dua ikan cukup untuk makan berdua. Lebih dari itu, bagikan.",
    "Arus deras jangan dilawan, ikuti sampai tenang lalu menyeberang.",
    "Kolam kampus ikannya ramah, sungai lebih jujur soal kesabaran.",
];
// palet (top, bottom, accent) Tilabataila + Tomini
pub(crate) const PALETTE: ([f32; 3], [f32; 3], [f32; 3]) =
    ([0.18, 0.44, 0.76], [0.14, 0.26, 0.48], [0.94, 0.8, 0.44]);
pub(crate) fn hat(_female: bool) -> u8 { 2 }
pub(crate) const WORK: Activity = Activity::Pond;
