// Karakter human: satu file per karakter/peran di folder ini.
// mod.rs hanya registry tipis + tipe bersama + dispatch
// gaya/dialog/jadwal; definisi/penampilan/dialog/AI tiap
// karakter ada di file-nya. Rig/combat/suara warga bersama
// tetap di rig.rs/combat.rs/audio.rs (eksekusi AI warga/
// pendamping/bandit bersama tetap di main.rs).
// Behavior-preserving (angka/dialog/save/atlas lama persis).
use crate::*;

pub(crate) mod muse;
pub(crate) mod hana;
pub(crate) mod pendamping;
pub(crate) mod kakek_gen;
pub(crate) mod ibu_sari;
pub(crate) mod pak_bimo;
pub(crate) mod petani;
pub(crate) mod nelayan;
pub(crate) mod guru;
pub(crate) mod penjaga_masjid;
pub(crate) mod mahasiswa;
pub(crate) mod pedagang;
pub(crate) mod bandit;
pub(crate) mod anak;
pub(crate) mod lansia;
pub(crate) mod escort;
pub(crate) mod warga;

pub(crate) use bandit::*;
pub(crate) use escort::*;
pub(crate) use pendamping::*;
pub(crate) use warga::*;

pub(crate) const HEROES: [&str; 2] = [muse::NAME, hana::NAME];
pub(crate) const NPC_NAMES: [&str; 3] =
    [kakek_gen::NAME, ibu_sari::NAME, pak_bimo::NAME];
// dialog warga hub: petunjuk grinding (tanpa cerita/bab)
pub(crate) fn npc_lines(npc: usize) -> &'static [&'static str] {
    match npc {
        0 => kakek_gen::LINES,
        1 => ibu_sari::LINES,
        _ => pak_bimo::LINES,
    }
}
// indeks peran tetap (save/pcg): 0 petani 1 nelayan 2 guru
// 3 penjaga masjid 4 mahasiswa 5 pedagang (warung)
pub(crate) const RESIDENT_ROLES: [&str; 6] = [
    petani::ROLE, nelayan::ROLE, guru::ROLE,
    penjaga_masjid::ROLE, mahasiswa::ROLE, pedagang::ROLE,
];
pub(crate) const ROLE_LINES: [&[&str]; 6] = [
    petani::LINES, nelayan::LINES, guru::LINES,
    penjaga_masjid::LINES, mahasiswa::LINES, pedagang::LINES,
];
pub(crate) const OUTFITS: [[Outfit; OUTFIT_COUNT]; 2] =
    [muse::OUTFITS, hana::OUTFITS];

// gaya voxel bersama (render3d yang menggambar kotak/rig-nya)
#[derive(Clone, Copy)]
pub(crate) struct PersonStyle {
    pub(crate) skin: Color, pub(crate) hair: Color,
    pub(crate) top: Color, pub(crate) bottom: Color,
    pub(crate) accent: Color, pub(crate) skirt: bool,
    pub(crate) hat: u8, // 0 rambut, 1 peci, 2 bandana/destar, 3 kerudung Karawo, 4 Paluwala, 5 Bili'u, 6 nipa lebar, 7 Upia Karanji
    pub(crate) long_hair: bool,
    pub(crate) beard: bool, pub(crate) apron: bool,
    pub(crate) face: u8, // 0 pria, 1 perempuan, 2 tua
    pub(crate) basket: bool,
    pub(crate) armor: bool, // zirah ksatria Muse (Souls orisinal)
}
pub(crate) fn col(c: [f32; 3]) -> Color { Color::new(c[0], c[1], c[2], 1.0) }
pub(crate) fn hero_style(hero: usize, outfit: usize) -> PersonStyle {
    if hero == 0 { muse::style(outfit) } else { hana::style(outfit) }
}
// pakaian warga varian peran/desa khas Gorontalo; palet/topi
// per peran ada di file peran, varian menggeser palet+kerudung.
pub(crate) fn npc_style(variant: usize, role: usize) -> PersonStyle {
    npc_style_v(variant, role, 0)
}
pub(crate) fn npc_style_v(variant: usize, role: usize, node: usize)
    -> PersonStyle {
    let (top, bottom, accent) = match role % 6 {
        0 => petani::PALETTE, 1 => nelayan::PALETTE,
        2 => guru::PALETTE, 3 => penjaga_masjid::PALETTE,
        4 => mahasiswa::PALETTE, _ => pedagang::PALETTE,
    };
    let shift = [1.0f32, 0.84, 1.15, 0.92, 1.08, 0.78][variant % 6];
    let village = [[0.20f32, 0.45, 0.90], [0.85, 0.45, 0.20],
                   [0.25, 0.70, 0.40], [0.65, 0.28, 0.70],
                   [0.90, 0.75, 0.25], [0.25, 0.65, 0.68],
                   [0.80, 0.26, 0.28], [0.45, 0.55, 0.25]][node % 8];
    let mix = |c: [f32; 3], k: f32| [
        c[0] * (1.0 - k) + village[0] * k,
        c[1] * (1.0 - k) + village[1] * k,
        c[2] * (1.0 - k) + village[2] * k];
    let tint = |c: [f32; 3]| Color::new(c[0] * shift, c[1] * shift,
                                         c[2] * shift, 1.0);
    let (top, accent) = (mix(top, 0.28), mix(accent, 0.42));
    let skin_t = [1.0f32, 0.90, 1.05, 0.95, 1.08, 0.86][variant % 6];
    let female = variant % 3 == 1;
    PersonStyle {
        skin: Color::new(0.92 * skin_t, 0.70 * skin_t,
                         0.52 * skin_t, 1.0),
        hair: Color::new(0.16, 0.13, 0.18, 1.0),
        top: tint(top), bottom: tint(bottom), accent: tint(accent),
        skirt: female,
        hat: match role % 6 {
            0 => petani::hat(female), 1 => nelayan::hat(female),
            2 => guru::hat(female),
            3 => penjaga_masjid::hat(female),
            4 => mahasiswa::hat(female), _ => pedagang::hat(female),
        },
        long_hair: female,
        beard: false, apron: role % 6 == 5, basket: false,
        face: if female { 1 } else { 0 }, armor: false,
    }
}
pub(crate) fn hub_style(i: usize) -> PersonStyle {
    match i % 3 {
        0 => kakek_gen::style(),
        1 => ibu_sari::style(),
        _ => pak_bimo::style(),
    }
}

// jadwal menurut umur: anak/lansia di file-nya, dewasa per peran
pub(crate) fn activity_age(role: usize, age: u8, phase: Phase,
                           pick: usize) -> Activity {
    match age {
        anak::AGE => anak::activity(phase, pick),
        lansia::AGE => lansia::activity(phase, pick),
        _ => activity_for(role, phase, pick),
    }
}
pub(crate) fn age_scale(age: u8) -> f32 {
    age_scale_seed(age, 0)
}
pub(crate) fn age_scale_seed(age: u8, seed: u32) -> f32 {
    // Dewasa selalu 165-190 cm; lansia tetap dewasa, anak
    // 110-134 cm. Seed stabil per warga, bukan acak per frame.
    person_scale(match age {
        anak::AGE => child_height(seed),
        lansia::AGE => elder_height(seed),
        _ => adult_height(seed),
    })
}
