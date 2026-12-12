// Atlas tekstur PIXEL ART (prioritas user: "Game pixel art
// sekali lagi" -- identitas pixel art di atas realisme voxel).
// Aturan pixel art yang dikunci di sini (skill
// create-game-assets: palet terbatas, cluster disengaja, bentuk
// bersih terbaca di zoom HP, nearest-neighbor, tanpa gradien
// halus/speckle acak yang terbaca AI slop):
// - Satu tekstur 256x192, 48 sel 32x32 px. Pola digambar di
//   grid logis 16x16 lalu tiap piksel logis = cluster 2x2 px
//   fisik: texel chunky konsisten di semua permukaan.
// - Palet ramp terbatas per bahan (hijau 6, tanah 5, air 4,
//   batu 4, kayu 4, genting 4, krem 3 + aksen): tiap sel <= 7
//   warna, total atlas <= 90 warna (dites). Warna dipilih dari
//   ramp, bukan shade() kontinu -- tidak ada gradien.
// - Variasi permukaan = cluster bentuk (helai rumput, baris
//   genting, ruas bambu, gelombang air) + dither checker 2
//   warna untuk transisi, bukan noise per-piksel.
// - Sel foliage (daun bambu/semak/rumpun/bunga/tanaman) punya
//   alpha: digambar sebagai bidang silang (cross-quad) sprite
//   pixel, di-discard shader fog di bawah alpha 0,45.
// - Cahaya kiri-atas konsisten; arsiran sisi voxel di kode
//   mesh (render3d) memakai faktor tetap per arah muka.
use crate::*;

pub(crate) const CELL: usize = 32;
pub(crate) const ATLAS_COLS: usize = 8;
pub(crate) const ATLAS_ROWS: usize = 6;
pub(crate) const ATLAS_W: usize = CELL * ATLAS_COLS; // 256
pub(crate) const ATLAS_H: usize = CELL * ATLAS_ROWS; // 192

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
// sel baru pass pixel-art/alam (bambu, jati, gunung, air)
pub(crate) const TX_BAMBOO: usize = 32;      // batang bambu beruas
pub(crate) const TX_BAMBOO_LEAF: usize = 33; // daun bambu (alpha)
pub(crate) const TX_TEAK_BARK: usize = 34;   // kulit jati beralur
pub(crate) const TX_TEAK_LEAF: usize = 35;   // kanopi jati lebar
pub(crate) const TX_PINE_LEAF: usize = 36;   // pinus dataran tinggi
pub(crate) const TX_MANGO_LEAF: usize = 37;  // mangga pekarangan
pub(crate) const TX_CLIFF: usize = 38;       // tebing gunung berstrata
pub(crate) const TX_FALLS: usize = 39;       // air terjun bergaris
pub(crate) const TX_THATCH: usize = 40;      // atap rumbia/ijuk
pub(crate) const TX_BUSH: usize = 41;        // semak (alpha)
pub(crate) const TX_TUFT: usize = 42;        // rumpun rumput (alpha)
pub(crate) const TX_FLOWER: usize = 43;      // bunga liar (alpha)
pub(crate) const TX_CROP: usize = 44;        // tanaman sawah (alpha)
pub(crate) const TX_FACE: usize = 45;        // wajah pixel karakter
pub(crate) const TX_CLOTH: usize = 46;       // pola kerah/sabuk baju
pub(crate) const TX_LEAF_LIGHT: usize = 47;  // trembesi/pohon hujan
pub(crate) const TX_CELLS: usize = 48;

// sel ber-alpha (sprite bidang silang); sisanya opak penuh
pub(crate) fn cell_has_alpha(cell: usize) -> bool {
    matches!(cell, TX_BAMBOO_LEAF | TX_BUSH | TX_TUFT
             | TX_FLOWER | TX_CROP)
}

// ---- ramp palet terbatas (satu-satunya sumber warna atlas) ----
// hijau: bayangan hutan -> pucuk terang
const GRN: [[u8; 3]; 6] = [
    [30, 92, 46], [46, 125, 59], [63, 158, 77],
    [99, 194, 94], [147, 217, 119], [196, 232, 138],
];
// tanah/pasir
const EARTH: [[u8; 3]; 5] = [
    [90, 61, 36], [122, 86, 54], [156, 116, 72],
    [193, 154, 99], [224, 196, 143],
];
// air
const WATER: [[u8; 3]; 4] = [
    [29, 95, 158], [47, 134, 201], [87, 182, 230],
    [168, 226, 245],
];
// batu
const ROCK: [[u8; 3]; 4] = [
    [74, 77, 87], [107, 111, 122], [141, 146, 158],
    [184, 188, 196],
];
// kayu
const WOOD: [[u8; 3]; 4] = [
    [78, 52, 33], [111, 74, 44], [143, 98, 56], [176, 131, 80],
];
// genting merah
const ROOF: [[u8; 3]; 4] = [
    [126, 47, 34], [168, 67, 47], [198, 90, 58], [224, 122, 78],
];
// krem dinding
const CREAM: [[u8; 3]; 3] = [
    [232, 220, 192], [245, 237, 216], [255, 248, 234],
];
const INK: [u8; 3] = [38, 32, 40];
const GOLD: [u8; 3] = [232, 182, 76];
const RED: [u8; 3] = [201, 58, 58];
const SKIN: [u8; 3] = [245, 194, 154];
const SKIN_SH: [u8; 3] = [222, 158, 116];
const BLUSH: [u8; 3] = [240, 140, 130];

fn rgba(c: [u8; 3]) -> [u8; 4] { [c[0], c[1], c[2], 255] }
const CLEAR: [u8; 4] = [0, 0, 0, 0];

// hash cluster deterministik (grid logis 16x16, bukan per px)
fn cl_hash(cell: usize, x: usize, y: usize) -> u32 {
    let mut h = (cell as u32).wrapping_mul(2654435761)
        ^ (x as u32).wrapping_mul(40503)
        ^ (y as u32).wrapping_mul(65599);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1e995);
    h ^ (h >> 15)
}

// satu piksel logis (x,y 0..16) pola sel. Semua pola berulang
// (tileable) kecuali door/window/face/cloth yang fasad.
// Dither = checker dua warna ramp pada zona transisi.
fn cell_pixel(cell: usize, x: usize, y: usize) -> [u8; 4] {
    let h = cl_hash(cell, x, y);
    let dith = (x + y) % 2 == 0;
    let c: [u8; 3] = match cell {
        // rumput: dasar ramp + cluster helai terang berkelompok
        // 2-3 piksel logis + bercak dither gelap jarang
        TX_GRASS | TX_GRASS_DARK | TX_FOREST => {
            let (base, dark, light) = match cell {
                TX_GRASS => (GRN[3], GRN[2], GRN[4]),
                TX_GRASS_DARK => (GRN[2], GRN[1], GRN[3]),
                _ => (GRN[1], GRN[0], GRN[2]),
            };
            // helai: kolom pendek miring, pola berulang 8
            if (x + (y / 3) * 3) % 8 == 0 && y % 3 < 2 { light }
            else if (x * 5 + y * 3) % 29 == 0 { if dith { dark } else { base } }
            else if h % 23 == 0 { dark }
            else { base }
        }
        // sawah: baris tanam tegas + air dither di sela baris
        TX_FIELD_GREEN => {
            if y % 4 == 3 { if dith { WATER[2] } else { GRN[2] } }
            else if y % 4 == 0 { GRN[4] }
            else if (x + y) % 5 == 0 { GRN[5] } else { GRN[3] }
        }
        TX_FIELD_GOLD => {
            if y % 4 == 3 { EARTH[2] }
            else if y % 4 == 0 { [240, 214, 110] }
            else if (x + y) % 5 == 0 { [232, 196, 84] }
            else { [217, 178, 72] }
        }
        // aspal: abu ramp + kerikil cluster + retak garis pendek
        TX_ASPHALT => {
            if h % 19 == 0 { ROCK[1] }
            else if h % 23 == 0 { ROCK[3] }
            else if y == 5 && (3..8).contains(&x)
                || y == 11 && (9..14).contains(&x) { ROCK[0] }
            else { ROCK[1] }
        }
        // tanah jalan: cokelat ramp + batu kecil + bekas roda
        TX_DIRT => {
            if h % 13 == 0 { EARTH[1] }
            else if h % 17 == 0 { EARTH[4] }
            else if x == 3 || x == 12 { EARTH[2] }
            else { EARTH[3] }
        }
        // plaza: paving blok 4x4 logis + nat gelap + dither aus
        TX_PLAZA => {
            if x % 4 == 0 || y % 4 == 0 { ROCK[1] }
            else if ((x / 4) + (y / 4)) % 2 == 0 { CREAM[0] }
            else if h % 11 == 0 { EARTH[4] } else { CREAM[1] }
        }
        // air: gelombang cluster putus-putus dua baris + kilau
        TX_WATER => {
            if y % 4 == 1 && (x + (y / 4) * 5) % 9 < 4 { WATER[3] }
            else if y % 4 == 3 && (x + (y / 4) * 3) % 11 < 3 { WATER[2] }
            else if h % 21 == 0 { WATER[0] }
            else { WATER[1] }
        }
        TX_SAND => {
            if h % 9 == 0 { EARTH[3] }
            else if h % 15 == 0 { CREAM[2] } else { EARTH[4] }
        }
        // batu bukit: faset cluster diagonal ramp
        TX_ROCK => {
            // blok faset 3x3 cluster, bukan garis diagonal rata
            let blk = cl_hash(cell, x / 3, y / 3) % 5;
            if blk == 0 { ROCK[1] }
            else if blk == 1 && x % 3 == 0 { ROCK[3] }
            else if h % 17 == 0 { ROCK[0] } else { ROCK[2] }
        }
        // tebing gunung: strata horizontal + retak vertikal +
        // lumut dither di kaki strata
        TX_CLIFF => {
            if y % 5 == 4 { ROCK[0] }
            else if x % 6 == 0 && y % 5 < 3 { ROCK[1] }
            else if y % 5 == 0 { ROCK[3] }
            else if y % 5 == 3 && h % 4 == 0 { GRN[1] }
            else { ROCK[2] }
        }
        // air terjun: garis vertikal air + buih putih cluster
        TX_FALLS => {
            if x % 4 == 0 { WATER[3] }
            else if x % 4 == 2 && y % 3 == 0 { CREAM[2] }
            else if x % 2 == 0 { WATER[2] } else { WATER[1] }
        }
        // dinding plester: krem rata + cluster aus sangat jarang
        // (pixel art: bidang bersih, bukan noise)
        TX_WALL_CREAM => if h % 31 == 0 { CREAM[0] } else { CREAM[1] },
        TX_WALL_WHITE | TX_WALL_MOSQUE => {
            if h % 31 == 0 { CREAM[1] } else { CREAM[2] }
        }
        TX_WALL_BLUE => {
            if h % 29 == 0 { [168, 200, 228] } else { [196, 219, 240] }
        }
        TX_WALL_GREEN => {
            if h % 29 == 0 { [168, 216, 172] } else { [199, 232, 199] }
        }
        TX_WALL_CAMPUS => {
            if x % 8 == 0 { CREAM[0] } else { CREAM[1] }
        }
        // bata: baris bata offset tegas + nat krem
        TX_WALL_BRICK => {
            if y % 3 == 2 || (x + (y / 3) * 4) % 8 == 0 { CREAM[0] }
            else if h % 7 == 0 { ROOF[0] } else { ROOF[1] }
        }
        // genting: baris genting ramp + tik vertikal offset;
        // warna per jenis atap, pola sama (satu keluarga)
        TX_ROOF_RED | TX_ROOF_BLUE | TX_ROOF_TEAL | TX_ROOF_BROWN => {
            let ramp: [[u8; 3]; 4] = match cell {
                TX_ROOF_BLUE => [[52, 74, 112], [72, 100, 146],
                                 [96, 128, 176], [128, 160, 200]],
                TX_ROOF_TEAL => [[28, 96, 88], [40, 128, 116],
                                 [58, 158, 142], [92, 190, 168]],
                TX_ROOF_BROWN => [[84, 56, 34], [110, 76, 46],
                                  [138, 98, 60], [168, 128, 84]],
                _ => ROOF,
            };
            if y % 3 == 2 { ramp[0] }
            else if (x + (y / 3) * 2) % 4 == 0 { ramp[1] }
            else if y % 3 == 0 { ramp[3] } else { ramp[2] }
        }
        // seng gelombang: garis vertikal rapat ramp batu
        TX_ROOF_CORRUGATED => match x % 4 {
            0 => ROCK[1], 2 => ROCK[3], _ => ROCK[2],
        },
        // rumbia: helai vertikal cokelat ramp + ujung gelap
        TX_THATCH => {
            if y % 6 == 5 { EARTH[0] }
            else if x % 3 == 0 { EARTH[1] }
            else if h % 6 == 0 { EARTH[3] } else { EARTH[2] }
        }
        // kayu papan: papan vertikal + serat cluster
        TX_WOOD => {
            if x % 4 == 0 { WOOD[0] }
            else if h % 11 == 0 { WOOD[1] }
            else if x % 4 == 2 { WOOD[3] } else { WOOD[2] }
        }
        // fondasi batu: blok offset + nat
        TX_STONE => {
            if y % 4 == 3 || (x + (y / 4) * 5) % 10 == 0 { ROCK[0] }
            else if h % 9 == 0 { ROCK[3] } else { ROCK[2] }
        }
        TX_DOOR => {
            if x < 1 || x >= 15 || y < 1 { WOOD[0] }
            else if x % 5 == 0 { WOOD[1] }
            else if (12..14).contains(&x) && (7..9).contains(&y) { GOLD }
            else if y == 4 || y == 11 { WOOD[1] } // palang pintu
            else { WOOD[2] }
        }
        TX_WINDOW => {
            if x < 2 || x >= 14 || y < 2 || y >= 14 || x == 7 || x == 8 {
                WOOD[1] // kusen
            } else if y < 5 { RED } // tirai
            else if (x + y) % 9 == 0 { [255, 236, 170] }
            else { [255, 209, 97] } // kaca menyala
        }
        // kubah: rusuk vertikal ramp teal
        TX_DOME => {
            if x % 4 == 0 { [26, 104, 84] }
            else if x % 4 == 2 { [84, 196, 160] }
            else { [41, 160, 124] }
        }
        TX_ACCENT_BLUE => if h % 13 == 0 { [52, 84, 148] } else { [64, 102, 173] },
        TX_ACCENT_TEAL => if h % 13 == 0 { [28, 112, 104] } else { [38, 140, 133] },
        TX_ACCENT_MAROON => if h % 13 == 0 { [112, 38, 52] } else { [140, 51, 64] },
        // tenda warung: garis merah-putih tegas
        TX_AWNING => if (x / 3) % 2 == 0 { RED } else { CREAM[2] },
        // batang bambu: ruas horizontal + highlight kolom +
        // buku ruas gelap (siluet bambu terbaca dari jauh)
        TX_BAMBOO => {
            if y % 5 == 4 { [74, 122, 52] }       // buku ruas
            else if x % 8 == 2 { [196, 232, 138] } // highlight
            else if x % 8 == 6 { [99, 160, 74] }   // bayangan
            else { [140, 205, 96] }
        }
        // daun bambu (alpha): pelepah miring tipis menjuntai
        TX_BAMBOO_LEAF => {
            let frond = (x + y * 2) % 6 < 3 || (x * 2 + y) % 8 < 3;
            if !frond || y > 13 && x % 3 == 0 { return CLEAR; }
            if h % 5 == 0 { GRN[4] } else if h % 3 == 0 { GRN[2] }
            else { GRN[3] }
        }
        // kulit jati: alur vertikal dalam + retak cluster
        TX_TEAK_BARK => {
            if x % 5 == 0 { WOOD[0] }
            else if x % 5 == 3 { WOOD[3] }
            else if h % 9 == 0 { EARTH[0] } else { WOOD[1] }
        }
        // kanopi: cluster daun ramp per spesies; tepi bawah
        // dither gelap (AO pixel), atas terang
        TX_TEAK_LEAF | TX_PINE_LEAF | TX_MANGO_LEAF | TX_LEAF_LIGHT => {
            let (dark, base, light) = match cell {
                TX_TEAK_LEAF => (GRN[1], GRN[2], GRN[3]),
                TX_PINE_LEAF => (GRN[0], GRN[1], GRN[2]),
                TX_MANGO_LEAF => (GRN[1], GRN[3], GRN[4]),
                _ => (GRN[2], GRN[4], GRN[5]),
            };
            if y > 12 && dith { dark }
            else if (x / 2 + y / 2) % 3 == 0 { light }
            else if h % 6 == 0 { dark }
            else { base }
        }
        // semak (alpha): gumpalan cluster membulat + beri aksen
        TX_BUSH => {
            let (dx, dy) = (x as i32 - 8, y as i32 - 10);
            if dx * dx + dy * dy * 2 > 52 { return CLEAR; }
            if h % 23 == 0 { RED }
            else if y < 7 && h % 3 == 0 { GRN[4] }
            else if y > 12 { GRN[1] } else { GRN[2] }
        }
        // rumpun rumput (alpha): helai segitiga menjulang
        TX_TUFT => {
            let blade = [2usize, 5, 8, 11, 14].iter().any(|&bx| {
                let lean = (15 - y) / 5;
                x == bx + lean.min(2) && y > 5
                    || x == bx && y > 9
            });
            if !blade { return CLEAR; }
            if y < 9 { GRN[4] } else { GRN[2] }
        }
        // bunga liar (alpha): tangkai + kelopak cluster + inti
        TX_FLOWER => {
            if (7..9).contains(&x) && y > 7 { GRN[1] }
            else if (5..11).contains(&x) && (2..8).contains(&y) {
                if (7..9).contains(&x) && (4..6).contains(&y) { GOLD }
                else if (x == 5 || x == 10 || y == 2 || y == 7)
                    && h % 2 == 0 { return CLEAR; }
                else { [240, 120, 170] }
            } else if x == 6 && y == 10 || x == 9 && y == 12 { GRN[2] }
            else { return CLEAR; }
        }
        // tanaman sawah (alpha): rumpun padi tegak berbulir
        TX_CROP => {
            let stalk = [3usize, 7, 11].iter().any(|&bx| {
                x == bx && y > 4 || x == bx + 1 && y > 8
            });
            if !stalk { return CLEAR; }
            if y < 7 { [240, 214, 110] } else { GRN[3] }
        }
        // wajah pixel: mata besar anime, alis, hidung titik,
        // mulut kecil, blush cluster -- terbaca di zoom HP
        TX_FACE => {
            let eye = (3..6).contains(&x) && (6..10).contains(&y)
                || (10..13).contains(&x) && (6..10).contains(&y);
            if eye {
                if x % 7 == 3 && y == 6 { CREAM[2] } // kilau mata
                else { INK }
            } else if (3..6).contains(&x) && y == 5
                || (10..13).contains(&x) && y == 5 { INK } // alis
            else if x == 8 && y == 10 { SKIN_SH } // hidung
            else if (7..9).contains(&x) && y == 12 { [180, 90, 80] }
            else if (1..4).contains(&x) && y == 11
                || (12..15).contains(&x) && y == 11 { BLUSH }
            else if y == 0 { SKIN_SH } // garis rambut atas
            else { SKIN }
        }
        // pola baju (multiply tint warna pakaian): kerah V,
        // sabuk, lipatan -- abu terang supaya tint terbaca
        TX_CLOTH => {
            if y == 0 || y == 1 && (x as i32 - 8).abs() < 3 { [120, 120, 130] }
            else if y == 11 || y == 12 { [150, 150, 160] } // sabuk
            else if x % 6 == 0 { [205, 205, 212] } // lipatan
            else { [245, 245, 248] }
        }
        _ => GRN[3],
    };
    rgba(c)
}

// byte RGBA atlas utuh: fungsi murni, dites tanpa GPU.
pub(crate) fn build_atlas_bytes() -> Vec<u8> {
    let mut bytes = vec![0u8; ATLAS_W * ATLAS_H * 4];
    for cell in 0..TX_CELLS {
        let (cx, cy) = ((cell % ATLAS_COLS) * CELL, (cell / ATLAS_COLS) * CELL);
        for y in 0..CELL {
            for x in 0..CELL {
                // cluster 2x2: piksel fisik membaca piksel logis
                let p = cell_pixel(cell, x / 2, y / 2);
                let i = ((cy + y) * ATLAS_W + cx + x) * 4;
                bytes[i..i + 4].copy_from_slice(&p);
            }
        }
    }
    bytes
}

// UV sel untuk mesh: inset setengah texel anti-bleeding.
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
    // tekstur untuk mesh chunk (satu atlas, satu draw call)
    pub(crate) fn texture(&self) -> Texture2D { self.tex.clone() }
    pub(crate) fn new() -> TexAtlas {
        let bytes = build_atlas_bytes();
        let tex = Texture2D::from_rgba8(ATLAS_W as u16, ATLAS_H as u16, &bytes);
        tex.set_filter(FilterMode::Nearest); // piksel tajam, tanpa blur
        TexAtlas { tex }
    }
}
