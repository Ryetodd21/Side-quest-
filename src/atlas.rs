// Atlas tekstur prosedural Fase 2 (siap mesh 3D Fase 3): satu
// tekstur 256x128, sel 32x32 px, pola pixel deterministik per sel
// (tanpa aset eksternal, tanpa RNG runtime). Dipakai renderer 2D
// sekarang untuk tanah/jalan/dinding; Fase 3 memakai atlas yang
// sama apa adanya sebagai tekstur mesh chunk (UV per sel di
// cell_uv, inset setengah texel supaya tidak bleeding antar sel).
// Cahaya kiri-atas konsisten dengan sprite/bangunan (ART.md):
// pola tidak mengunci arah cahaya keras, arsiran sisi tetap di
// kode gambar/mesh supaya tekstur bisa berulang (tileable).
use crate::*;

pub(crate) const CELL: usize = 32;
pub(crate) const ATLAS_COLS: usize = 8;
pub(crate) const ATLAS_ROWS: usize = 4;
pub(crate) const ATLAS_W: usize = CELL * ATLAS_COLS; // 256
pub(crate) const ATLAS_H: usize = CELL * ATLAS_ROWS; // 128

// indeks sel atlas
pub(crate) const TX_GRASS: usize = 0;
pub(crate) const TX_GRASS_DARK: usize = 1;
pub(crate) const TX_FOREST: usize = 2;
pub(crate) const TX_FIELD_GREEN: usize = 3;
pub(crate) const TX_FIELD_GOLD: usize = 4;
pub(crate) const TX_ASPHALT: usize = 5;
pub(crate) const TX_DIRT: usize = 6;
pub(crate) const TX_PLAZA: usize = 7;
pub(crate) const TX_WATER: usize = 8;
pub(crate) const TX_SAND: usize = 9;
pub(crate) const TX_ROCK: usize = 10;
pub(crate) const TX_WALL_CREAM: usize = 11;
pub(crate) const TX_WALL_WHITE: usize = 12;
pub(crate) const TX_WALL_BLUE: usize = 13;
pub(crate) const TX_WALL_GREEN: usize = 14;
pub(crate) const TX_WALL_BRICK: usize = 15;
pub(crate) const TX_WALL_MOSQUE: usize = 16;
pub(crate) const TX_WALL_CAMPUS: usize = 17;
pub(crate) const TX_ROOF_RED: usize = 18;
pub(crate) const TX_ROOF_BLUE: usize = 19;
pub(crate) const TX_ROOF_TEAL: usize = 20;
pub(crate) const TX_ROOF_BROWN: usize = 21;
pub(crate) const TX_ROOF_CORRUGATED: usize = 22;
pub(crate) const TX_WOOD: usize = 23;
pub(crate) const TX_STONE: usize = 24;
pub(crate) const TX_DOOR: usize = 25;
pub(crate) const TX_WINDOW: usize = 26;
pub(crate) const TX_DOME: usize = 27;
pub(crate) const TX_ACCENT_BLUE: usize = 28;
pub(crate) const TX_ACCENT_TEAL: usize = 29;
pub(crate) const TX_ACCENT_MAROON: usize = 30;
pub(crate) const TX_AWNING: usize = 31;
pub(crate) const TX_CELLS: usize = 32;

// warna dasar tiap sel: satu sumber kebenaran palet tanah/bangunan
// (kode gambar memakai ini untuk atap/aksen prosedural supaya
// menyatu dengan teksturnya).
pub(crate) const CELL_BASE: [[u8; 3]; TX_CELLS] = [
    [82, 184, 74],   // grass
    [74, 172, 68],   // grass dark
    [36, 133, 56],   // forest floor
    [140, 199, 77],  // field green
    [217, 199, 89],  // field gold
    [82, 84, 97],    // asphalt
    [201, 166, 115], // dirt
    [199, 189, 173], // plaza
    [56, 133, 217],  // water
    [222, 199, 140], // sand
    [133, 133, 148], // rock
    [240, 224, 189], // wall cream
    [245, 242, 235], // wall white
    [196, 219, 240], // wall blue
    [199, 232, 199], // wall green
    [184, 110, 84],  // wall brick
    [245, 240, 224], // wall mosque
    [235, 230, 214], // wall campus
    [184, 71, 51],   // roof red
    [77, 107, 158],  // roof blue
    [51, 140, 128],  // roof teal
    [122, 82, 51],   // roof brown
    [158, 163, 168], // roof corrugated (gudang)
    [140, 94, 56],   // wood
    [140, 140, 148], // stone
    [115, 71, 36],   // door
    [255, 209, 97],  // window lit
    [41, 140, 107],  // dome
    [64, 102, 173],  // accent blue
    [38, 140, 133],  // accent teal
    [140, 51, 64],   // accent maroon
    [217, 71, 64],   // awning red
];

fn shade(c: [u8; 3], f: f32) -> [u8; 4] {
    [(c[0] as f32 * f).min(255.0) as u8,
     (c[1] as f32 * f).min(255.0) as u8,
     (c[2] as f32 * f).min(255.0) as u8, 255]
}

// hash piksel deterministik (bukan RNG runtime): pola sama di
// semua build/platform, seperti sprite pixel-data.
fn px_hash(cell: usize, x: usize, y: usize) -> u32 {
    let mut h = (cell as u32).wrapping_mul(2654435761)
        ^ (x as u32).wrapping_mul(40503)
        ^ (y as u32).wrapping_mul(65599);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1e995);
    h ^ (h >> 15)
}

// satu piksel pola sel: dasar + struktur (baris genting, bata,
// papan, paving, gelombang) + speckle. Semua pola berulang
// (tileable) kecuali door/window yang memang fasad satu-satu.
fn cell_pixel(cell: usize, x: usize, y: usize) -> [u8; 4] {
    let base = CELL_BASE[cell];
    let h = px_hash(cell, x, y);
    let speck = match h % 16 {
        0 => 0.88, 1 => 1.10, 2 => 0.95, 3 => 1.05, _ => 1.0,
    };
    let f = match cell {
        // rumput: helai vertikal pendek berkelompok
        TX_GRASS | TX_GRASS_DARK | TX_FOREST => {
            if (x + (y / 4) * 7) % 9 == 0 && y % 4 < 3 { 1.18 }
            else if h % 23 == 0 { 0.82 } else { speck }
        }
        // sawah/ladang: baris tanam horizontal
        TX_FIELD_GREEN | TX_FIELD_GOLD => {
            if y % 6 == 5 { 0.82 } else if y % 6 == 0 { 1.10 } else { speck }
        }
        TX_ASPHALT => if h % 29 == 0 { 0.72 } else { speck },
        TX_DIRT => if h % 11 == 0 { 0.80 } else if h % 13 == 0 { 1.14 } else { speck },
        // paving plaza: nat tiap 16 px
        TX_PLAZA => if x % 16 == 0 || y % 16 == 0 { 0.78 } else { speck },
        // air: gelombang putus-putus bergeser per baris
        TX_WATER => {
            if y % 8 == 3 && (x + (y / 8) * 11) % 18 < 9 { 1.28 }
            else if y % 8 == 7 { 0.90 } else { speck }
        }
        TX_SAND => if h % 9 == 0 { 0.90 } else { speck },
        // batu: faset miring
        TX_ROCK => if (x + y) % 13 == 0 { 0.78 }
            else if (x + y) % 13 == 6 { 1.12 } else { speck },
        // plester dinding: noise halus saja (berulang mulus)
        TX_WALL_CREAM | TX_WALL_WHITE | TX_WALL_BLUE | TX_WALL_GREEN
        | TX_WALL_MOSQUE => {
            if h % 31 == 0 { 0.94 } else { 1.0 + (speck - 1.0) * 0.4 }
        }
        // dinding kampus: seam panel vertikal tiap 16 px
        TX_WALL_CAMPUS => if x % 16 == 0 { 0.86 } else { 1.0 + (speck - 1.0) * 0.4 },
        // bata: baris bata offset + nat
        TX_WALL_BRICK => {
            if y % 6 == 5 || (x + (y / 6) * 8) % 16 == 0 { 0.72 } else { speck }
        }
        // genting: baris genting + tik vertikal offset
        TX_ROOF_RED | TX_ROOF_BLUE | TX_ROOF_TEAL | TX_ROOF_BROWN => {
            if y % 6 == 5 { 0.70 }
            else if (x + (y / 6) * 4) % 8 == 0 { 0.86 }
            else if y % 6 == 0 { 1.12 } else { speck }
        }
        // seng gelombang gudang: garis vertikal rapat
        TX_ROOF_CORRUGATED => match x % 4 { 0 => 0.78, 2 => 1.14, _ => speck },
        // kayu: papan vertikal + serat
        TX_WOOD => if x % 8 == 0 { 0.72 }
            else if h % 17 == 0 { 0.88 } else { speck },
        // fondasi batu: blok offset
        TX_STONE => {
            if y % 8 == 7 || (x + (y / 8) * 10) % 20 == 0 { 0.74 } else { speck }
        }
        TX_DOOR => {
            if x < 2 || x >= 30 || y < 2 { return shade([77, 46, 23], 1.0); }
            if x % 9 == 0 { 0.76 }
            else if (24..27).contains(&x) && (15..18).contains(&y) {
                return shade([217, 173, 77], 1.0); // gagang kuningan
            } else { speck }
        }
        TX_WINDOW => {
            if x < 3 || x >= 29 || y < 3 || y >= 29 || x == 15 || x == 16 {
                return shade([97, 61, 33], 1.0); // kusen kayu
            }
            if y < 10 { return shade([235, 115, 102], 1.0); } // tirai
            if (x + y) % 17 == 0 { 1.18 } else { speck }
        }
        // kubah: rusuk vertikal melengkung semu
        TX_DOME => if x % 8 == 0 { 0.80 } else if x % 8 == 4 { 1.12 } else { speck },
        TX_ACCENT_BLUE | TX_ACCENT_TEAL | TX_ACCENT_MAROON => speck,
        // tenda warung: garis merah-putih
        TX_AWNING => if (x / 6) % 2 == 0 { speck } else { return shade([245, 242, 235], speck); },
        _ => speck,
    };
    shade(base, f)
}

// byte RGBA atlas utuh: fungsi murni, dites tanpa GPU.
pub(crate) fn build_atlas_bytes() -> Vec<u8> {
    let mut bytes = vec![0u8; ATLAS_W * ATLAS_H * 4];
    for cell in 0..TX_CELLS {
        let (cx, cy) = ((cell % ATLAS_COLS) * CELL, (cell / ATLAS_COLS) * CELL);
        for y in 0..CELL {
            for x in 0..CELL {
                let i = ((cy + y) * ATLAS_W + cx + x) * 4;
                bytes[i..i + 4].copy_from_slice(&cell_pixel(cell, x, y));
            }
        }
    }
    bytes
}

// UV sel untuk mesh Fase 3: inset setengah texel anti-bleeding.
pub(crate) fn cell_uv(cell: usize) -> (f32, f32, f32, f32) {
    let (cx, cy) = ((cell % ATLAS_COLS) as f32, (cell / ATLAS_COLS) as f32);
    let (hw, hh) = (0.5 / ATLAS_W as f32, 0.5 / ATLAS_H as f32);
    (cx / ATLAS_COLS as f32 + hw, cy / ATLAS_ROWS as f32 + hh,
     (cx + 1.0) / ATLAS_COLS as f32 - hw,
     (cy + 1.0) / ATLAS_ROWS as f32 - hh)
}

pub(crate) struct TexAtlas {
    tex: Texture2D,
}

impl TexAtlas {
    // tekstur untuk mesh chunk Fase 3 (satu atlas, satu draw call)
    pub(crate) fn texture(&self) -> Texture2D { self.tex.clone() }
    pub(crate) fn new() -> TexAtlas {
        let bytes = build_atlas_bytes();
        let tex = Texture2D::from_rgba8(ATLAS_W as u16, ATLAS_H as u16, &bytes);
        tex.set_filter(FilterMode::Nearest); // piksel tajam, tanpa blur
        TexAtlas { tex }
    }
}
