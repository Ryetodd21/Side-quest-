// Hana Bili'u: hero miko, leader 1.
use crate::*;
pub(crate) const NAME: &str = "Hana Bili'u";
pub(crate) const OUTFITS: [Outfit; OUTFIT_COUNT] = [
    Outfit { name: "Karawo Putih Merah", top: [0.97, 0.94, 0.89],
             bottom: [0.80, 0.20, 0.25], accent: [0.94, 0.75, 0.29] },
    Outfit { name: "Bili'u Ungu Emas", top: [0.92, 0.85, 0.97],
             bottom: [0.43, 0.22, 0.56], accent: [0.97, 0.83, 0.39] },
    Outfit { name: "Teluk Tomini", top: [0.90, 0.95, 0.98],
             bottom: [0.18, 0.34, 0.68], accent: [0.15, 0.49, 0.46] },
    Outfit { name: "Moyidu Daun", top: [0.95, 0.97, 0.91],
             bottom: [0.16, 0.49, 0.29], accent: [0.94, 0.75, 0.29] },
];
pub(crate) fn style(outfit: usize) -> PersonStyle {
    let o = OUTFITS[outfit.min(OUTFIT_COUNT - 1)];
    PersonStyle {
        skin: Color::new(0.92, 0.70, 0.52, 1.0),
        hair: Color::new(0.31, 0.18, 0.15, 1.0),
        top: col(o.top), bottom: col(o.bottom), accent: col(o.accent),
        skirt: true, hat: 5, // Bili'u
        long_hair: true, beard: false, apron: false,
        face: 1, basket: false, armor: false,
    }
}
