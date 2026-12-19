// Skala nyata dunia: 1 tile = 1 m. Geometri orang voxel
// dibuat dengan puncak rambut 1,80 m pada scale 1; semua
// tinggi orang dinyatakan dalam meter lalu dikonversi di sini.
pub(crate) const PERSON_GEOMETRY_H: f32 = 1.80;
pub(crate) const MUSE_H: f32 = 1.82; // patokan user
pub(crate) const HANA_H: f32 = 1.68; // pilihan agent, dewasa
pub(crate) const ADULT_H_MIN: f32 = 1.65; // patokan user
pub(crate) const ADULT_H_MAX: f32 = 1.90; // patokan user
pub(crate) const CHILD_H_MIN: f32 = 1.10;
pub(crate) const CHILD_H_MAX: f32 = 1.34;
pub(crate) const ELDER_H_MIN: f32 = 1.65;
pub(crate) const ELDER_H_MAX: f32 = 1.74;

pub(crate) fn person_scale(height_m: f32) -> f32 {
    if height_m.is_finite() {
        (height_m / PERSON_GEOMETRY_H).clamp(0.45, 1.10)
    } else {
        ADULT_H_MIN / PERSON_GEOMETRY_H
    }
}
pub(crate) fn hero_height(hero: usize) -> f32 {
    if hero == 0 { MUSE_H } else { HANA_H }
}
pub(crate) fn hero_scale(hero: usize) -> f32 {
    person_scale(hero_height(hero))
}
fn height_in_range(seed: u32, lo: f32, hi: f32) -> f32 {
    // SplitMix finalizer: variasi deterministik tanpa RNG global.
    let mut h = (seed as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    let k = ((h ^ (h >> 31)) % 1001) as f32 / 1000.0;
    lo + (hi - lo) * k
}
pub(crate) fn adult_height(seed: u32) -> f32 {
    height_in_range(seed, ADULT_H_MIN, ADULT_H_MAX)
}
pub(crate) fn child_height(seed: u32) -> f32 {
    height_in_range(seed ^ 0x51AB, CHILD_H_MIN, CHILD_H_MAX)
}
pub(crate) fn elder_height(seed: u32) -> f32 {
    height_in_range(seed ^ 0xA53C, ELDER_H_MIN, ELDER_H_MAX)
}

// Dimensi bersama yang dites terhadap patokan manusia.
pub(crate) const DOOR_W: f32 = 0.90;
pub(crate) const DOOR_H: f32 = 2.10;
pub(crate) const WINDOW_W: f32 = 0.90;
pub(crate) const WINDOW_H: f32 = 1.20;
pub(crate) const WINDOW_SILL: f32 = 0.90;
pub(crate) const ROAD_MAIN_W: f32 = 7.0;
pub(crate) const ROAD_SECONDARY_W: f32 = 5.0;
pub(crate) const ROAD_LOCAL_W: f32 = 3.0;
pub(crate) const ALLEY_W: f32 = 2.0;
pub(crate) const PARCEL_W: i32 = 16;
pub(crate) const PARCEL_D: i32 = 22;
pub(crate) const GREAT_SWORD_BLADE: f32 = 1.38;
pub(crate) const GREAT_SWORD_GRIP: f32 = 0.34;
pub(crate) const SPEAR_TOTAL: f32 = 2.45;
