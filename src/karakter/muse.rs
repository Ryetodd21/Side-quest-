// Muse Hulontalo: ksatria berzirah baja (Souls orisinal) +
// tabard Karawo/sarung Gorontalo, leader 0. Wajah tetap terbuka.
use crate::*;
pub(crate) const NAME: &str = "Muse Hulontalo";
pub(crate) const OUTFITS: [Outfit; OUTFIT_COUNT] = [
    Outfit { name: "Zirah Takowa Biru", top: [0.18, 0.34, 0.68],
             bottom: [0.80, 0.20, 0.25], accent: [0.94, 0.75, 0.29] },
    Outfit { name: "Zirah Paluwala Merah", top: [0.72, 0.17, 0.22],
             bottom: [0.19, 0.22, 0.36], accent: [0.94, 0.75, 0.29] },
    Outfit { name: "Zirah Karawo Hijau", top: [0.16, 0.49, 0.29],
             bottom: [0.49, 0.32, 0.16], accent: [0.94, 0.75, 0.29] },
    Outfit { name: "Zirah Adat Ungu Emas", top: [0.43, 0.22, 0.56],
             bottom: [0.16, 0.13, 0.22], accent: [0.97, 0.83, 0.39] },
];
pub(crate) fn style(outfit: usize) -> PersonStyle {
    let o = OUTFITS[outfit.min(OUTFIT_COUNT - 1)];
    PersonStyle {
        skin: Color::new(0.92, 0.70, 0.52, 1.0),
        hair: Color::new(0.16, 0.13, 0.22, 1.0),
        top: col(o.top), bottom: col(o.bottom), accent: col(o.accent),
        skirt: false, hat: 8, // helm zirah + crest Paluwala
        long_hair: false, beard: false, apron: false,
        face: 0, basket: false, armor: true,
    }
}
