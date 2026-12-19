// Atlas tekstur PIXEL ART (prioritas user: "Game pixel art
// sekali lagi" -- identitas pixel art di atas realisme voxel).
// Aturan pixel art yang dikunci di sini (skill
// create-game-assets: palet terbatas, cluster disengaja, bentuk
// bersih terbaca di zoom HP, nearest-neighbor, tanpa gradien
// halus/speckle acak yang terbaca AI slop):
// - Atlas per Grafis: sel 16x16 (Rendah) atau 32x32
//   (Sedang/Tinggi). Pola digambar di grid logis 16x16,
//   lapisan detail 32x32 per sel, cluster 2-5 px fisik.
// - Palet ramp terbatas per bahan (hijau 6, tanah 5, air 4,
//   batu 4, kayu 4, genting 4, krem 3 + aksen): tiap sel <= 16
//   warna (dites), total <= 220, seam tileable wrap (dites).
//   Warna dipilih dari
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

pub(crate) const CELL: usize = 32; // sel maksimum: pola logis 16x16 + detail 32
pub(crate) const ATLAS_COLS: usize = 8;
pub(crate) const ATLAS_ROWS: usize = 11;
pub(crate) const ATLAS_W: usize = CELL * ATLAS_COLS; // 256
pub(crate) const ATLAS_H: usize = CELL * ATLAS_ROWS; // 352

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
// sel remake Codixel (karakter/senjata/efek): wajah slime, bilah
// hamon, permata orb, emblem tameng, anyaman jerami, celemek,
// janggut, trim emas -- warna dari ramp yang sudah ada
pub(crate) const TX_SLIME: usize = 48;
pub(crate) const TX_BLADE: usize = 49;
pub(crate) const TX_GEM: usize = 50;
pub(crate) const TX_SHIELD: usize = 51;
pub(crate) const TX_STRAW: usize = 52;
pub(crate) const TX_APRON: usize = 53;
pub(crate) const TX_BEARD: usize = 54;
pub(crate) const TX_GOLDTRIM: usize = 55;
pub(crate) const TX_FACE_F: usize = 56;      // wajah perempuan
pub(crate) const TX_FACE_OLD: usize = 57;    // wajah tua
pub(crate) const TX_HAIR_DARK: usize = 58;   // helai rambut gelap
pub(crate) const TX_HAIR_BROWN: usize = 59;  // helai rambut cokelat
pub(crate) const TX_CLOTH_BACK: usize = 60;  // punggung baju + simpul
pub(crate) const TX_SKIRT: usize = 61;       // lipatan hakama/rok
pub(crate) const TX_SLIME_FACE: usize = 62;  // wajah slime authored
pub(crate) const TX_SKIN: usize = 63;        // kulit berplane
// sel environment Codixel: api/daun/asap alpha + spanduk pasar,
// jemuran, tanah aus depan pintu, paving batu desa
pub(crate) const TX_FLAME: usize = 64;
pub(crate) const TX_LEAF: usize = 65;
pub(crate) const TX_SMOKE: usize = 66;
pub(crate) const TX_BANNER: usize = 67;
pub(crate) const TX_LAUNDRY: usize = 68;
pub(crate) const TX_WORN: usize = 69;
pub(crate) const TX_STONEPATH: usize = 70;
pub(crate) const TX_EMBER: usize = 71;
// sel remake bangunan+gunung Codixel: dinding papan, jendela
// berdaun, jendela lengkung masjid, ventilasi gable, tebing
// vegetasi, scree kaki gunung, puncak terang, papan nama
pub(crate) const TX_WALL_PLANK: usize = 72;
pub(crate) const TX_WINDOW_SHUTTER: usize = 73;
pub(crate) const TX_WINDOW_ARCH: usize = 74;
pub(crate) const TX_GABLE: usize = 75;
pub(crate) const TX_CLIFF_VEG: usize = 76;
pub(crate) const TX_SCREE: usize = 77;
pub(crate) const TX_PEAK: usize = 78;
pub(crate) const TX_SIGN: usize = 79;
// sel kano Danau Limboto Codixel: lambung hijau aus berplank
pub(crate) const TX_BOAT_HULL: usize = 80;
pub(crate) const TX_SAIL: usize = 81;
// sel audit tekstur lain: badan hewan/monster dulu memakai
// dinding putih/kayu ditint (detail bahan hilang); basis
// krem terang supaya tint warna spesies tetap bekerja
pub(crate) const TX_FUR: usize = 82;     // helai bulu hewan
pub(crate) const TX_FEATHER: usize = 83; // sisik bulu unggas
pub(crate) const TX_SCALE: usize = 84;   // sisik ular/kepiting
// sel karakter khas Gorontalo (slot bebas 8x11, 0% VRAM tambahan):
// sulam Karawo, anyaman rotan Upia Karanji, tenun Sarung Lipa/Alumbu
pub(crate) const TX_KARAWO: usize = 85;  // motif sulam Karawo (basis netral)
pub(crate) const TX_UPPIA: usize = 86;   // anyaman peci Upia Karanji + trim emas
pub(crate) const TX_SARUNG: usize = 87;  // tenun kotak Lipa/Alumbu (basis netral)
pub(crate) const TX_CELLS: usize = 88;

// sel ber-alpha (sprite bidang silang); sisanya opak penuh
pub(crate) fn cell_has_alpha(cell: usize) -> bool {
    matches!(cell, TX_BAMBOO_LEAF | TX_BUSH | TX_TUFT | TX_LEAF_LIGHT
             | TX_FLOWER | TX_CROP | TX_FLAME | TX_LEAF | TX_SMOKE | TX_EMBER
             | TX_AWNING)
}

// ---- ramp palet terbatas hue-shifted Codixel (satu-satunya sumber warna atlas) ----
// hijau: bayangan hutan sejuk -> zaitun -> pucuk sage hangat (tanpa acid-lime)
const GRN: [[u8; 3]; 6] = [
    [27, 45, 41], [41, 75, 58], [53, 108, 63],
    [77, 138, 68], [120, 162, 88], [160, 175, 121],
];
// tanah/pasir: umber gelap sejuk -> ochre hangat
const EARTH: [[u8; 3]; 5] = [
    [58, 36, 34], [101, 68, 55], [147, 110, 72],
    [175, 156, 108], [194, 191, 153],
];
// air: nila dalam -> biru tenang -> toska cerah
const WATER: [[u8; 3]; 4] = [
    [36, 41, 76], [55, 94, 142], [91, 167, 191],
    [158, 209, 206],
];
// batu: abu nila sejuk -> abu hangat terkena cahaya
const ROCK: [[u8; 3]; 4] = [
    [50, 50, 62], [80, 84, 104], [111, 125, 144],
    [153, 167, 173],
];
// kayu: umber gelap -> sawo hangat
const WOOD: [[u8; 3]; 4] = [
    [49, 29, 27], [92, 59, 44], [132, 102, 64], [164, 149, 91],
];
// genting terakota teredam
const ROOF: [[u8; 3]; 4] = [
    [91, 42, 52], [134, 59, 53], [173, 103, 69], [187, 156, 108],
];
// krem dinding hangat
const CREAM: [[u8; 3]; 3] = [
    [210, 190, 177], [228, 218, 200], [240, 239, 229],
];
const INK: [u8; 3] = [38, 32, 40];
const GOLD: [u8; 3] = [232, 182, 76];
const RED: [u8; 3] = [201, 58, 58];
const SKIN: [u8; 3] = [242, 183, 138];
const SKIN_SH: [u8; 3] = [214, 145, 104];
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


// ---- peta piksel authored karakter v2 (16x16 logis) ----
// Wajah/baju/rambut digambar sebagai peta eksplisit, bukan
// rumus prosedural: bidang nilai, mata berlash+kilau, blush
// strip, kerah silang, lipatan. <=8 warna per sel (dites).
fn char_map(cell: usize, x: usize, y: usize) -> Option<[u8;3]> {
    let rows: &[&str] = match cell {
        // wajah Muse remake: alis tegas, mata iris+kilau,
        // hidung bayangan, rahang menyempit, shading sisi
        TX_FACE => &[
            "ssssssssssssssss","sSSSSSSSSSSSSSSs","SSSSSSSSSSSSSSSs",
            "SSKKKKSSSSKKKKSS","SSKWWKSSSSKWWKSS","SSKEeKSSSSKEeKSS",
            "SSKEeKSSSSKEeKSS","SSKKKKSSSSKKKKSS","SSSSSSsSSSSSSSSs",
            "sXSSSSSsSSSSSSXs","sXSSSSMMMMSSSSXs","SSSSSSSSSSSSSSSs",
            "sSSSSSSSSSSSSSSs","ssSSSSSSSSSSSSss","sssSSSSSSSSSSsss",
            "ssssssssssssssss"],
        // wajah Hana remake: alis melengkung lembut, mata
        // besar iris violet+kilau+lash, hidung bayangan,
        // bibir kecil, dagu runcing, shading sisi, blush
        TX_FACE_F => &[
            "ssssssssssssssss","sSSSSSSSSSSSSSSs","SSSSSSSSSSSSSSSs",
            "SSKKKSSSSSSKKKSS","SKWWWKSSSSKWWwKS","SSKVeKSSSSKeVKSS",
            "SSKVeKSSSSKeVKSS","SSKKKKSSSSKKKKSS","SSSSSSsSSSSSSSSs",
            "XXSSSSSsSSSSSSXX","XXSSSSMMMMSSSSXX","SSSSSSSSSSSSSSSs",
            "sSSSSSSSSSSSSSSs","ssSSSSSSSSSSSSss","sssSSSSSSSSSSsss",
            "ssssssssssssssss"],
        TX_FACE_OLD => &[
            "ssssssssssssssss","sSSssSSSSSSssSSs","SSwwSSSSSSSSwwSS",
            "SSKKKSSSSSSKKKSS","SSKWWKSSSSKWWKSS","SSKEeKSSSSKEeKSS",
            "SSKKKKSSSSKKKKSS","SSSSSSssSSSSSSSS","sSSSSSSSSSSSSSSs",
            "ssSSSSMMMMSSSSss","sssSSSSSSSSSSsss","ssssssssssssssss",
            "ssssssssssssssss","ssssssssssssssss","ssssssssssssssss",
            "ssssssssssssssss"],
        // kerah Takowa/Karawo + panel sulam vertikal + pending emas
        TX_CLOTH => &[
            "WWWWWWwwWWWWWWWW","WWWWWwwwwWWWWWWW","WWWWwwWWwwWWWWWW",
            "WWWwwWWWWwwWWWWW","WWWWWWwwWWWWWWWW","WWWWWWwwWWWWWWWW",
            "WWWWWwWWwWWWWWWW","WWWWWWwwWWWWWWWW","WWWWWWwwWWWWWWWW",
            "WWWWWwWWwWWWWWWW","WWWWWWwwWWWWWWWW","wwwwwwwwwwwwwwww",
            "GGGGGGGGGGGGGGGG","GGGGGGwwGGGGGGGG","wwwwwwwwwwwwwwww",
            "WWWWWWWWWWWWWWWW"],
        TX_CLOTH_BACK => &[
            "WWWWWWWWWWWWWWWW","WWWWWWwwWWWWWWWW","WWWWWwWWwWWWWWWW",
            "WWWWWWwwWWWWWWWW","WWWWWWWWWWWWWWWW","WWWWWwWWwWWWWWWW",
            "WWWWWWwwWWWWWWWW","WWWWWWWWWWWWWWWW","WWWWWwWWwWWWWWWW",
            "WWWWWWWWWWWWWWWW","WWWWWWWWWWWWWWWW","wwwwwwwwwwwwwwww",
            "GGGGGwwwwGGGGGGG","GGGGwwwwwwGGGGGG","GGGwwGGGGwwGGGGG",
            "WWWWWWWWWWWWWWWW"],
        // lipatan Alumbu vertikal + border tenun emas di kelim bawah
        TX_SKIRT => &[
            "WWwWWwWWwWWwWWwW","WWwWWwWWwWWwWWwW","WWwWWwWWwWWwWWwW",
            "WWwWWwWWwWWwWWwW","WWwWWwWWwWWwWWwW","WWwWWwWWwWWwWWwW",
            "WWwWWwWWwWWwWWwW","WWwWWwWWwWWwWWwW","WWwWWwWWwWWwWWwW",
            "WWwWWwWWwWWwWWwW","WWwWWwWWwWWwWWwW","WWwWWwWWwWWwWWwW",
            "WWwWWwWWwWWwWWwW","GGGGGGGGGGGGGGGG","GGwGGwGGwGGwGGwG",
            "wwwwwwwwwwwwwwww"],
        TX_HAIR_DARK => &[
            "HHhHHhHHHHHHhHHH","HHhHHhHHHHHHhHHH","HHhHHhHHHHHHhHHH",
            "HHhHHhHHHHHHhHHH","HHhHHhHHHHHHhHHH","HHhHHhHHHHHHhHHH",
            "HHhHHhHHHHHHhHHH","HHhHHhHHHHHHhHHH","HHhHHhHHHHHHhHHH",
            "HHhHHhHHHHHHhHHH","HHhHHhHHHHHHhHHH","HHhHHhHHHHHHhHHH",
            "HHHHHHHHHHHHHHHH","HHHHHHHHHHHHHHHH","HHHHHHHHHHHHHHHH",
            "HHHHHHHHHHHHHHHH"],
        TX_HAIR_BROWN => &[
            "BBbBBbBBBBBBbBBB","BBbBBbBBBBBBbBBB","BBbBBbBBBBBBbBBB",
            "BBbBBbBBBBBBbBBB","BBbBBbBBBBBBbBBB","BBbBBbBBBBBBbBBB",
            "BBbBBbBBBBBBbBBB","BBbBBbBBBBBBbBBB","BBbBBbBBBBBBbBBB",
            "BBbBBbBBBBBBbBBB","BBbBBbBBBBBBbBBB","BBbBBbBBBBBBbBBB",
            "BBBBBBBBBBBBBBBB","BBBBBBBBBBBBBBBB","BBBBBBBBBBBBBBBB",
            "BBBBBBBBBBBBBBBB"],
        TX_SLIME_FACE => &[
            "WWWWWWWWWWWWWWWW","WWWWWWWWWWWWWWWW","WWWWWWWWWWWWWWWW",
            "WWWWWWWWWWWWWWWW","WWKKKWWWWWWKKKWW","WWKWKKWWWWKWKKWW",
            "WWKKKKWWWWKKKKWW","WWKKKKWWWWKKKKWW","WWKKKKWWWWKKKKWW",
            "WWWWWWWWWWWWWWWW","XXWWWWWWWWWWWWXX","WWWWWKKKKKKWWWWW",
            "WWWWWWWWWWWWWWWW","WWWWWWWWWWWWWWWW","WWWWWWWWWWWWWWWW",
            "WWWWWWWWWWWWWWWW"],
        TX_SKIN => &[
            "SSSSSSSSSSSSSSss","SSSSSSSSSSSSSSss","SSSSSSSSSSSSSSss",
            "SSSSSSSSSSSSSSss","SSSSSSSSSSSSSSss","SSSSSSSSSSSSSSss",
            "SSSSSSSSSSSSSSss","SSSSSSSSSSSSSSss","SSSSSSSSSSSSSSss",
            "SSSSSSSSSSSSSSss","SSSSSSSSSSSSSSss","SSSSSSSSSSSSSSss",
            "SSSSSSSSSSSSSSss","SSSSSSSSSSSSSSss","ssssssssssssssss",
            "ssssssssssssssss"],
        _ => return None,
    };
    let ch = *rows.get(y).and_then(|r| r.as_bytes().get(x))?;
    Some(match ch {
        b'S' => SKIN, b's' => SKIN_SH, b'd' => [178,120,84],
        b'K' => INK, b'W' => CREAM[2], b'w' => CREAM[0],
        b'E' => [43,79,158], b'e' => [20,31,61],
        b'V' => [158,61,122],
        b'X' => BLUSH, b'M' => [168,74,68],
        b'G' => GOLD, b'g' => [168,124,42],
        b'H' => [46,42,74], b'h' => [98,104,168],
        b'B' => [90,52,40], b'b' => [160,106,78],
        _ => SKIN,
    })
}

// ---- peta piksel authored environment (Codixel) ----
// Tanah/dinding/atap/air/daun digambar sebagai peta 16x16
// eksplisit (preview art-preview/environment.png, diiterasi:
// inti api, cluster rumput, sela sawah), BUKAN hash speckle.
// Ramp hue-shift: bayangan ke biru, terang ke kuning; dither
// hanya strip pertemuan (sela sawah, buih, tepi kanopi).
// Karakter peta lokal per pola; warna dari ramp yang sama.
fn env_map(cell: usize, x: usize, y: usize) -> Option<Option<[u8; 3]>> {
    // pola bersama, palet per sel di bawah
    // rumput padang: rumpun helai 3-tinggi (ujung y terang,
    // badan L, pangkal G gelap) + bercak tanah aus e jarang;
    // cluster besar terbaca TPS, bukan speckle
    const GRASS_P: [&str; 16] = [
        "....GG..........",
        "..y.GGGG....y...",
        ".yLy.GG....yLy..",
        ".LLL.......LLL..",
        "GLLG...........G",
        "..........e...GG",
        "...y...........G",
        "..yLy....GG.....",
        "..LLL...GGGG....",
        ".GLLG....GG.....",
        ".............y..",
        ".e..........yLy.",
        "....GG......LLL.",
        "...GGGG....GLLG.",
        "....GG..........",
        "..y............."];
    // rumput gelap/kampus: helai lebih rapat + lumut dither
    const GRASS_DARK_P: [&str; 16] = [
        "..y......dd.....",
        ".yLy....dddd..y.",
        ".LLL.....dd..yLy",
        ".GGG..........LL",
        "......y......GGG",
        ".....yLy........",
        ".....LLL...dd...",
        "....GLLG..dddd..",
        "..dd.......dd...",
        ".dddd....y......",
        "..dd....yLy.....",
        "........LLL..dd.",
        ".y.....GLLG.dddd",
        "yLy.............",
        "LLL....dd.......",
        "GGG...dddd....y."];
    // lantai hutan: serasah cokelat e/E + pakis L + bayangan G
    const FOREST_P: [&str; 16] = [
        "GG..ee....GG....",
        "G..eEEe..y......",
        "...eEEe.yLy..ee.",
        "..ee....LLL.eEEe",
        ".....GG.GGG..ee.",
        ".y...GG.....GG..",
        "yLy......ee.....",
        "LLL...eEEe..y...",
        "GGG....ee..yLy..",
        "....ee......LLL.",
        "..eEEe...GG.GGG.",
        "...ee...GG......",
        ".GG......y...ee.",
        "GG......yLy.eEEe",
        "....ee..LLL..ee.",
        "..eEEe..GGG....."];
    // tanah: gumpalan berfaset (highlight s kiri-atas,
    // badan E, bayangan k kanan-bawah) + kerikil + retak
    const DIRT_P: [&str; 16] = [
        "................",
        "..ss.......ss...",
        ".sEEk.....sEEk..",
        ".EEkk......kk...",
        "....k...........",
        "..........ss....",
        ".ss......sEEk...",
        "sEEk.....EEkk...",
        ".kk.......k.....",
        "......ss........",
        ".....sEEk...ss..",
        ".....EEkk..sEEk.",
        ".......k...EEkk.",
        ".ss.............",
        "sEEk....ss......",
        ".kk....sEEk....."];
    // tanah aus desa: padat terang, bekas injak gelap,
    // rumput menyelinap di tepi cluster
    const WORN_P: [&str; 16] = [
        "....kk......kk..",
        "..kkkk....kkkk..",
        "....kk......kk..",
        ".y..............",
        "yLy....kk.......",
        "LLL..kkkk...y...",
        ".....kk....yLy..",
        "..........LLL...",
        "...kk...........",
        ".kkkk....kk.....",
        "...kk..kkkk.....",
        "........kk..y...",
        ".y...........yLy",
        "yLy...kk....LLL.",
        "LLL.kkkk........",
        ".....kk........."];
    // sawah: baris rumpun (ujung y, badan L, pangkal G)
    // + sela air/tanah gw dither strip pertemuan saja
    const FIELD_P: [&str; 16] = [
        "y.y.y.y.y.y.y.y.",
        "LLLLLLLLLLLLLLLL",
        "GGGGGGGGGGGGGGGG",
        "gwgwgwgwgwgwgwgw",
        ".y.y.y.y.y.y.y.y",
        "LLLLLLLLLLLLLLLL",
        "GGGGGGGGGGGGGGGG",
        "wgwgwgwgwgwgwgwg",
        "y.y.y.y.y.y.y.y.",
        "LLLLLLLLLLLLLLLL",
        "GGGGGGGGGGGGGGGG",
        "gwgwgwgwgwgwgwgw",
        ".y.y.y.y.y.y.y.y",
        "LLLLLLLLLLLLLLLL",
        "GGGGGGGGGGGGGGGG",
        "wgwgwgwgwgwgwgwg"];
    const ROOF_P: [&str; 16] = [
        "aaaaaaaaaaaaaaaa","atttatttatttattt","atttatttatttattt",
        "mmmmmmmmmmmmmmmm","aattaattaattaatt","aattaattaattaatt",
        "mmmmmmmmmmmmmmmm","atttatttatttattt","atttatttatttattt",
        "mmmmmmmmmmmmmmmm","aattaattaattaatt","aattaattaattaatt",
        "mmmmmmmmmmmmmmmm","atttatttatttattt","atttatttatttattt",
        "mmmmmmmmmmmmmmmm"];
    const CANOPY_P: [&str; 16] = [
        "....LLLL..LL....","..LLllllLLLLLL..",".LLLLLLLLLLLLLL.",
        ".LL..LLLL..LLLL.","LLLLLLLLLLLLLLLL","LLLddLLLLLLddLLL",
        "LLLLLLLLLLLLLLLL",".LLLLLLLLLLLLLL.",".LLddLLLLLLddLL.",
        "..LLLLLLLLLLLL..","...LLLLLLLLLL...","....dddddddd....",
        ".....dddddd.....","................","................",
        "................"];
    let (rows, pal): (&[&str; 16], fn(u8, usize) -> Option<[u8; 3]>) =
        match cell {
        TX_GRASS => (&GRASS_P, |ch, _| Some(match ch {
            b'y' => GRN[5], b'L' => GRN[4], b'G' => GRN[2],
            b'e' => EARTH[2], _ => GRN[3],
        })),
        TX_GRASS_DARK => (&GRASS_DARK_P, |ch, _| Some(match ch {
            b'y' => GRN[4], b'L' => GRN[3], b'G' => GRN[1],
            b'd' => GRN[0], _ => GRN[2],
        })),
        TX_FOREST => (&FOREST_P, |ch, _| Some(match ch {
            b'y' => GRN[3], b'L' => GRN[2], b'G' => GRN[0],
            b'E' => EARTH[1], b'e' => EARTH[2], _ => GRN[1],
        })),
        TX_DIRT => (&DIRT_P, |ch, _| Some(match ch {
            b's' => EARTH[4], b'E' => EARTH[2], b'k' => EARTH[0],
            _ => EARTH[3],
        })),
        TX_WORN => (&WORN_P, |ch, _| Some(match ch {
            b'k' => EARTH[1], b'y' => GRN[4], b'L' => GRN[3],
            _ => EARTH[3],
        })),
        TX_FIELD_GREEN | TX_FIELD_GOLD => (&FIELD_P, |ch, cell| {
            let gold = cell == TX_FIELD_GOLD;
            Some(match ch {
                b'y' => if gold { [250, 232, 150] } else { GRN[5] },
                b'L' => if gold { [240, 214, 110] } else { GRN[4] },
                b'G' => if gold { [190, 150, 58] } else { GRN[2] },
                b'w' => if gold { EARTH[3] } else { GRN[2] },
                _ => if gold { [217, 178, 72] } else { GRN[3] },
            })
        }),
        TX_ASPHALT => (&[
            "..h....r....h...",
            ".hhh..rrr..hhh..",
            "..h....r....h...",
            "......kkkk......",
            ".r........k..r..",
            "rrr..h....kk....",
            ".r..hhh.........",
            ".....h....r.....",
            "..kk......rrr...",
            ".kkk..h....r....",
            "......hhh.......",
            ".h.....h...kk...",
            "hhh.........kkk.",
            ".h...r..........",
            "....rrr....h....",
            ".....r....hhh..."], |ch, _| Some(match ch {
                b'h' => ROCK[3], b'r' => ROCK[2], b'k' => ROCK[0],
                _ => ROCK[1],
            })),
        TX_PLAZA => (&[
            "qqqqqqqqqqqqqqqq",
            "qcccppqcccppqccc",
            "qcCCppqcCCppqcCC",
            "qpppppqpppppqppp",
            "qqqqqqqqqqqqqqqq",
            "qppcccpqppcccpqp",
            "qpCCccqpCCccqpCC",
            "qpppppqpppppqppp",
            "qqqqqqqqqqqqqqqq",
            "qcccppqcccppqccc",
            "qcCCppqcCCppqcCC",
            "qpppppqpppppqppp",
            "qqqqqqqqqqqqqqqq",
            "qppcccpqppcccpqp",
            "qpCCccqpCCccqpCC",
            "qpppppqpppppqppp"], |ch, _| Some(match ch {
                b'q' => CREAM[0], b'c' => CREAM[2],
                b'C' => CREAM[1], _ => EARTH[4],
            })),
        TX_STONEPATH => (&[
            "qqqqqqqqqqqqqqqq",
            "qccccccqccccccqq",
            "qcCCCCcqCCCCccqq",
            "qcCCCCcqCCCCccqq",
            "qppppppqppppppqq",
            "qqqqqqqqqqqqqqqq",
            "qqccccccqccccccq",
            "qqcCCCCcqCCCCccq",
            "qqcCCCCcqCCCCccq",
            "qqppppppqppppppq",
            "qqqqqqqqqqqqqqqq",
            "qccccccqccccccqq",
            "qcCCCCcqCCCCccqq",
            "qcCCCCcqCCCCccqq",
            "qppppppqppppppqq",
            "qqqqqqqqqqqqqqqq"], |ch, _| Some(match ch {
                b'q' => ROCK[1], b'c' => ROCK[3],
                b'C' => ROCK[2], _ => ROCK[0],
            })),
        TX_WATER => (&[
            "..ffff....WW..dd",
            ".ff..ff..WWWW...",
            "dd........WW..ff",
            "....WW..........",
            "...WWWW..ffff...",
            "....WW..ff..ff.d",
            ".dd.............",
            "..ffff.....WW...",
            ".ff..ff...WWWW..",
            "....dd.....WW...",
            ".....WW.........",
            "....WWWW..ffff..",
            "..dd.WW..ff..ff.",
            "................",
            "..WW....dd..ffff",
            ".WWWW......ff..f"], |ch, _| Some(match ch {
                b'f' => WATER[3], b'W' => WATER[2], b'd' => WATER[0],
                _ => WATER[1],
            })),
        TX_SAND => (&[
            "....ssss....ssss",
            "..ss....ss......",
            ".s........s..E..",
            "......ssss......",
            "....ss....ss....",
            "..s........s....",
            "......y.........",
            ".ssss....ssss...",
            "....ss......ss..",
            "..s....E.....s..",
            "......ssss......",
            "....ss....ss....",
            ".s........s.....",
            "......ssss..y...",
            "....ss......ss..",
            "..s..........s.."], |ch, _| Some(match ch {
                b's' => [238, 214, 170], b'E' => EARTH[3],
                b'y' => GRN[3], _ => EARTH[4],
            })),
        TX_ROCK => (&[
            "...hhh....hhh...",
            "..hHHHR..hHHHR..",
            "..HHRRR..HHRRR..",
            "...RRR....RRR...",
            ".hhh....hhh.....",
            "hHHHR..hHHHR..hh",
            "HHRRR..HHRRR..hH",
            ".RRR....RRR...HH",
            "....hhh....hhh..",
            "...hHHHR..hHHHR.",
            "...HHRRR..HHRRR.",
            "....RRR....RRR..",
            ".hhh.....hhh....",
            "hHHHR...hHHHR...",
            "HHRRR...HHRRR...",
            ".RRR.....RRR...."], |ch, _| Some(match ch {
                b'h' => ROCK[3], b'H' => ROCK[2], b'R' => ROCK[1],
                _ => ROCK[2],
            })),
        TX_CLIFF => (&[
            "hhhhhhhhhhhhhhhh",
            "..R...yy...R....",
            "....R.yLLy......",
            "kkkkkkkkkkkkkkkk",
            "hhhhhhhhhhhhhhhh",
            "......R....yy...",
            ".R........yLLy..",
            "kkkkkkkkkkkkkkkk",
            "hhhhhhhhhhhhhhhh",
            "..yy...R........",
            ".yLLy......R....",
            "kkkkkkkkkkkkkkkk",
            "hhhhhhhhhhhhhhhh",
            "....R.....yy....",
            ".R.......yLLy...",
            "kkkkkkkkkkkkkkkk"], |ch, _| Some(match ch {
                b'h' => ROCK[3], b'R' => ROCK[1], b'k' => ROCK[0],
                b'y' => GRN[3], b'L' => GRN[1], _ => ROCK[2],
            })),
        TX_FALLS => (&[
            "f.W.f.W.f.W.f.W.","f.f.W.f.W.f.W.f.","W.f.W.f.W.f.W.f.",
            "f.W.f.W.f.W.f.W.","f.f.p.f.W.f.p.f.","W.f.W.f.W.f.W.f.",
            "f.W.f.W.f.W.f.W.","f.f.W.f.p.f.W.f.","W.f.W.f.W.f.W.f.",
            "f.W.f.W.f.W.f.W.","f.p.W.f.W.f.p.f.","W.f.W.f.W.f.W.f.",
            "f.W.f.W.f.W.f.W.","f.f.W.f.W.f.W.f.","W.f.p.f.W.f.p.f.",
            "f.W.f.W.f.W.f.W."], |ch, _| Some(match ch {
                b'f' => WATER[3], b'W' => WATER[2], b'p' => CREAM[2],
                _ => WATER[1],
            })),
        TX_WALL_CREAM | TX_WALL_WHITE | TX_WALL_MOSQUE
        | TX_WALL_BLUE | TX_WALL_GREEN | TX_WALL_CAMPUS => (&[
            "q......q......q.",
            "q......q......q.",
            "q..q...q.......q",
            "q......q....q..q",
            "qqqqqqqqqqqqqqqq",
            "q......q......q.",
            "q......q..q....q",
            "q...q..q.......q",
            "q......q......q.",
            "qqqqqqqqqqqqqqqq",
            "q......q......q.",
            "q..q...q.......q",
            "q......q....q..q",
            "q......q.......q",
            "qqqqqqqqqqqqqqqq",
            "qqqqqqqqqqqqqqqq"], |ch, cell| {
                let (base, worn) = match cell {
                    TX_WALL_CREAM => (CREAM[1], CREAM[0]),
                    TX_WALL_BLUE => ([196, 219, 240], [168, 200, 228]),
                    TX_WALL_GREEN => ([199, 232, 199], [168, 216, 172]),
                    TX_WALL_CAMPUS => (CREAM[1], CREAM[0]),
                    _ => (CREAM[2], CREAM[1]),
                };
                Some(if ch == b'q' { worn } else { base })
            }),
        TX_WALL_BRICK => (&[
            "ttttttttqTTTTTTT","ttttttttqTTTTTTT","qqqqqqqqqqqqqqqq",
            "TTTqTTTTTTTTqTTT","TTTqTTTTTTTTqTTT","qqqqqqqqqqqqqqqq",
            "ttttttttqTTTTTTT","ttttttttqTTTTTTT","qqqqqqqqqqqqqqqq",
            "TTTqTTTTTTTTqTTT","TTTqTTTTTTTTqTTT","qqqqqqqqqqqqqqqq",
            "ttttttttqTTTTTTT","ttttttttqTTTTTTT","qqqqqqqqqqqqqqqq",
            "TTTqTTTTTTTTqTTT"], |ch, _| Some(match ch {
                b't' => ROOF[2], b'T' => ROOF[1], _ => CREAM[0],
            })),
        TX_ROOF_RED | TX_ROOF_BLUE | TX_ROOF_TEAL | TX_ROOF_BROWN =>
            (&ROOF_P, |ch, cell| {
                let ramp: [[u8; 3]; 4] = match cell {
                    TX_ROOF_BLUE => [[52, 74, 112], [72, 100, 146],
                                     [96, 128, 176], [128, 160, 200]],
                    TX_ROOF_TEAL => [[28, 96, 88], [40, 128, 116],
                                     [58, 158, 142], [92, 190, 168]],
                    TX_ROOF_BROWN => [[84, 56, 34], [110, 76, 46],
                                      [138, 98, 60], [168, 128, 84]],
                    _ => ROOF,
                };
                Some(match ch {
                    b'a' => ramp[3], b't' => ramp[2], _ => ramp[0],
                })
            }),
        TX_ROOF_CORRUGATED => (&[
            "R..hR..hR..hR..h","R..hR..hR..hR..h","R..hR..hR..hR..h",
            "R..hR..hR..hR..h","R..hR..hR..hR..h","R..hR..hR..hR..h",
            "R..hR..hR..hR..h","R..hR..hR..hR..h","R..hR..hR..hR..h",
            "R..hR..hR..hR..h","R..hR..hR..hR..h","R..hR..hR..hR..h",
            "R..hR..hR..hR..h","R..hR..hR..hR..h","R..hR..hR..hR..h",
            "R..hR..hR..hR..h"], |ch, _| Some(match ch {
                b'R' => ROCK[1], b'h' => ROCK[3], _ => ROCK[2],
            })),
        TX_THATCH => (&[
            "..e..e..e..e..e.","..e..e..e..e..e.",".eee.ee.eee.ee..",
            "..e..e..e..e..e.","..e..e..e..e..e.","BBBBBBBBBBBBBBBB",
            "..e..e..e..e..e.",".eee.ee.eee.ee..","..e..e..e..e..e.",
            "..e..e..e..e..e.","..e..e..e..e..e.","BBBBBBBBBBBBBBBB",
            "..e..e..e..e..e.",".eee.ee.eee.ee..","..e..e..e..e..e.",
            "..e..e..e..e..e."], |ch, _| Some(match ch {
                b'B' => EARTH[0], b'e' => EARTH[3], _ => EARTH[2],
            })),
        TX_WOOD | TX_TEAK_BARK => (&[
            "OooouOooouOooouO","OooouOooouOooouO","OououOooouOooouO",
            "OooouOououOooouO","OooouOooouOououO","OooouOooouOooouO",
            "OououOooouOooouO","OooouOooouOooouO","OooouOooouOououO",
            "OooouOououOooouO","OooouOooouOooouO","OououOooouOooouO",
            "OooouOooouOooouO","OooouOooouOououO","OooouOououOooouO",
            "OooouOooouOooouO"], |ch, cell| Some(match ch {
                b'O' => WOOD[0],
                b'u' => WOOD[3],
                _ => if cell == TX_TEAK_BARK { WOOD[1] } else { WOOD[2] },
            })),
        TX_STONE => (&[
            "hhhhhhhkhhhhhhhk",
            "h......k......k.",
            "h..R...k...R..k.",
            "kkkkkkkkkkkkkkkk",
            "kkhhhhhhhkhhhhhh",
            "k.h.....k.h.....",
            "k....R..k....R..",
            "kkkkkkkkkkkkkkkk",
            "hhhhhhhkhhhhhhhk",
            "h......k......k.",
            "h...R..k..R...k.",
            "kkkkkkkkkkkkkkkk",
            "kkhhhhhhhkhhhhhh",
            "k.h.....k.h.....",
            "k.....Rk.....R..",
            "kkkkkkkkkkkkkkkk"], |ch, _| Some(match ch {
                b'k' => ROCK[0], b'h' => ROCK[3], b'R' => ROCK[1],
                _ => ROCK[2],
            })),
        TX_DOOR => (&[
            "nnnnnnnnnnnnnnnn","noooOooooOoooonn","noooOooooOoooonn",
            "noooOooooOoooonn","nOOOOOOOOOOOOOnn","noooOooooOoooonn",
            "noooOooooOooOznn","noooOooooOooOznn","noooOooooOoooonn",
            "noooOooooOoooonn","noooOooooOoooonn","nOOOOOOOOOOOOOnn",
            "noooOooooOoooonn","noooOooooOoooonn","noooOooooOoooonn",
            "nnnnnnnnnnnnnnnn"], |ch, _| Some(match ch {
                b'n' => WOOD[0], b'O' => WOOD[1], b'z' => GOLD,
                _ => WOOD[2],
            })),
        TX_WINDOW => (&[
            "OOOOOOOOOOOOOOOO","OOOOOOOOOOOOOOOO","OOjjjjjOOjjjjjOO",
            "OOjjjjjOOjjjjjOO","OOjjjjjOOjjjjjOO","OOSSSSSOOSSSSSOO",
            "OOSSSSSOOSSSSSOO","OOSSSsSOOSSSSSOO","OOSSSSSOOSsSSSOO",
            "OOSSSSSOOSSSSSOO","OOSSSSSOOSSSSSOO","OOSSSSSOOSSSSSOO",
            "OOSSSSSOOSSSSSOO","OOSSSSSOOSSSSSOO","OOOOOOOOOOOOOOOO",
            "OOOOOOOOOOOOOOOO"], |ch, _| Some(match ch {
                b'O' => WOOD[1], b'j' => CREAM[2], b's' => [214, 232, 245],
                _ => [96, 140, 190],
            })),
        TX_DOME => (&[
            "..h...h...h...h.",
            ".hhh..hhh..hhh..",
            "..h...h...h...h.",
            "..h...h...h...h.",
            "dddddddddddddddd",
            "..h...h...h...h.",
            ".hhh..hhh..hhh..",
            "..h...h...h...h.",
            "..h...h...h...h.",
            "dddddddddddddddd",
            "..h...h...h...h.",
            ".hhh..hhh..hhh..",
            "..h...h...h...h.",
            "..h...h...h...h.",
            "dddddddddddddddd",
            "dddddddddddddddd"], |ch, _| Some(match ch {
                b'h' => [84, 196, 160], b'd' => [26, 104, 84],
                _ => [41, 160, 124],
            })),
        TX_AWNING | TX_BANNER => (&[
            "jjjpppjjjpppjjjp",
            "jJjpppjjjpppjjjp",
            "jjjpppjjjpppjjjp",
            "jjjpPpjjjpppjjjp",
            "jjjpppjjjpppjjjp",
            "jJjpppjjjpppjjjp",
            "jjjpppjjjpppjjjp",
            "jjjpPpjjjpppjjjp",
            "jjjpppjjjpppjjjp",
            "jJjpppjjjpppjjjp",
            "jjjpppjjjpppjjjp",
            "jjjpPpjjjpppjjjp",
            "jjjpppjjjpppjjjp",
            ".jj.ppp.jj.ppp.j",
            "..j..p...j..p...",
            "................"], |ch, cell| Some(match (ch, cell) {
                (b'.', TX_BANNER) => GOLD,
                (b'.', _) => return None,
                (b'j', TX_BANNER) => [38, 140, 133],
                (b'p', TX_BANNER) => GOLD,
                (b'j', _) => RED, _ => CREAM[2],
            })),
        TX_BAMBOO => (&[
            "..l...d...l...d.","..l...d...l...d.","..l...d...l...d.",
            "..l...d...l...d.","GGGGGGGGGGGGGGGG","..l...d...l...d.",
            "..l...d...l...d.","..l...d...l...d.","..l...d...l...d.",
            "GGGGGGGGGGGGGGGG","..l...d...l...d.","..l...d...l...d.",
            "..l...d...l...d.","..l...d...l...d.","GGGGGGGGGGGGGGGG",
            "..l...d...l...d."], |ch, _| Some(match ch {
                b'l' => [196, 232, 138], b'd' => [99, 160, 74],
                b'G' => [74, 122, 52], _ => [140, 205, 96],
            })),
        TX_TEAK_LEAF | TX_PINE_LEAF | TX_MANGO_LEAF | TX_LEAF_LIGHT =>
            (&CANOPY_P, |ch, cell| {
                let (dark, base, light) = match cell {
                    TX_TEAK_LEAF => (GRN[1], GRN[2], GRN[3]),
                    TX_PINE_LEAF => (GRN[0], GRN[1], GRN[2]),
                    TX_MANGO_LEAF => (GRN[1], GRN[3], GRN[4]),
                    _ => (GRN[2], GRN[4], GRN[5]),
                };
                // '.' = lubang siluet CANOPY_P; hanya LEAF_LIGHT
                // sel alpha (cross anakan + kanopi trembesi),
                // kanopi kubus lain tetap opak penuh
                if ch == b'.' && cell == TX_LEAF_LIGHT {
                    return None;
                }
                Some(match ch {
                    b'l' => GRN[5], b'd' => dark,
                    b'L' => light, _ => base,
                })
            }),
        TX_BAMBOO_LEAF => (&[
            "..L....L....L...",".LLL..LLL..LLL..","LL.LLLL.LLLL.LL.",
            ".LL..LL..LL..LL.","..L...L...L...L.","....L....L....L.",
            "...LLL..LLL..LLL","..LL.LLLL.LLLL.L","...L..LL..LL..L.",
            ".....L....L.....","..L....L....L...",".LLL..LLL..LLL..",
            "LL.LLLL.LLLL.LL.",".LL..LL..LL..LL.","................",
            "................"], |ch, _| {
                if ch == b'.' { None } else { Some(GRN[3]) }
            }),
        TX_BUSH => (&[
            "................",".....LLLL.......","...LLLLLLLL.....",
            "..LLLLLLLLLL....",".LLLLjLLLLLLL...",".LLLLLLLLLLLL...",
            "LLLLLLLLLLLLLL..","LLLLLLjLLLLLLL..","LLLLLLLLLLLLLL..",
            ".dddddddddddd...","..dddddddddd....","................",
            "................","................","................",
            "................"], |ch, _| match ch {
                b'.' => None, b'j' => Some(RED), b'd' => Some(GRN[1]),
                _ => Some(GRN[2]),
            }),
        // helai tipis berongga, akar sampai baris bawah:
        // cluster terbaca, bukan massa gelap silang
        TX_TUFT => (&[
            "................",
            "..y.....y.......",
            ".yL....yL....y..",
            ".L.....L....yL..",
            "GL....GL....L...",
            ".L.....L...GL...",
            ".L.....L....L...",
            "GL....GL...GL...",
            ".L.....L....L...",
            ".L.....L....L...",
            "GL....GL...GL...",
            ".L.....L....L...",
            ".L.....L....L...",
            "GL....GL...GL...",
            "GG....GG...GG...",
            "GG....GG...GG..."], |ch, _| match ch {
                b'.' => None, b'y' => Some(GRN[5]),
                b'L' => Some(GRN[4]), _ => Some(GRN[3]),
            }),
        TX_FLOWER => (&[
            "................","................",".....PPPP.......",
            "....PPPPPP......","....PPzzPP......","....PPzzPP......",
            ".....PPPP.......",".......G........",".......G........",
            "......GG........",".......G........",".......G..P.....",
            ".......G.PPP....",".......G..P.....","................",
            "................"], |ch, _| match ch {
                b'.' => None, b'P' => Some([232, 224, 200]),
                b'z' => Some(GOLD), _ => Some(GRN[1]),
            }),
        TX_CROP => (&[
            "................",
            "...y....y....y..",
            "..yyy..yyy..yyy.",
            ".yLyLy.yLyLy.yLy",
            "..LLL..LLL..LLL.",
            "...G....G....G..",
            "..GG...GG...GG..",
            "...G....G....G..",
            "..GG...GG...GG..",
            "...G....G....G..",
            "..GG...GG...GG..",
            "...G....G....G..",
            "...G....G....G..",
            "..GGG..GGG..GGG.",
            "................",
            "................"], |ch, _| match ch {
                b'.' => None, b'y' => Some([250, 232, 150]),
                b'L' => Some(GRN[4]), _ => Some(GRN[2]),
            }),
        TX_FLAME => (&[
            ".......F........","......FyF...F...",
            "......FyF..FyF..",".....FyyF..FyF..",
            "....FFyyFF.FyyF.","....FyyyyFFyyF..",
            "...FFyYYyyFyyF..","...FyYYYYyyyyF..",
            "..FFyYYYYYYyFF..","..FyYYYYYYYYyF..",
            "..FyYYYYYYYYyF..",".FFyYYxYYYYYyFF.",
            ".FyyYxYxYYYYyyF.","..FyyyyyyyyyyF..",
            "..xFFxxxxxxFFx..","...xxxxxxxxxx..."], |ch, _| match ch {
                b'.' => None, b'F' => Some([232, 110, 40]),
                b'y' => Some([250, 180, 60]), b'Y' => Some([255, 240, 180]),
                _ => Some([168, 60, 30]),
            }),
        TX_LEAF => (&[
            "................","....lL..........","...lLLL....lL...",
            "..LLlLLL..llLL..","..LLLLLL..lLLL..",
            "...LLGG....GG...","..l........P....",
            ".llL......PPP...","..lG.......P....",
            "......lLL.......",".....llLLL..lL..",
            ".....LLLLL.llLL.","......GGG...GG..",
            "....P...........","...PPP..........",
            "....P..........."], |ch, _| match ch {
                b'.' => None, b'L' => Some(GRN[4]), b'l' => Some(GRN[5]),
                b'P' => Some([240, 190, 90]), _ => Some(GRN[2]),
            }),
        TX_SMOKE => (&[
            "......CCCC......","....CCrrrrCC....",
            "...CCrr..rrrd...","..Crrrr..rrrrd..",
            "..Crrrddddrrrd..","...Crrddddddd...",
            ".....CCrrrr.....","...CCrrrrrrdd...",
            "..Crrrr..rrrrd..","..Crrdddddddd...",
            "...dd..ddddd....",".....CCrrrdd....",
            "....Crrrrdd.....",".....ddddd......",
            "................","................"], |ch, _| match ch {
                b'.' => None, b'C' => Some(CREAM[1]),
                b'r' => Some(ROCK[3]), _ => Some(ROCK[2]),
            }),
        TX_LAUNDRY => (&[
            "nnnnnnnnnnnnnnnn",".jjj..ppp..bbb..",".jjj..ppp..bbb..",
            ".jjj..ppp..bbb..",".jjj..ppp..bbb..",".jjj..ppp..bbb..",
            "................",".ppp..zzz..jjj..",".ppp..zzz..jjj..",
            ".ppp..zzz..jjj..",".ppp..zzz..jjj..","................",
            "................","................","................",
            "................"], |ch, _| Some(match ch {
                b'n' => WOOD[0], b'j' => RED, b'b' => [64, 102, 173],
                b'z' => GOLD, _ => CREAM[2],
            })),
        TX_EMBER => (&[
            ".......y........",".......y........",
            "..F....y.....F..",".......y........",
            "......yYy.......",".....yYYYyy.....",
            "....yYYYYYy.....","yyyyYYYYYYYyyyy.",
            "....yYYYYYy.....",".....yyYYYy.....",
            "......yYy.......",".......y........",
            "..F....y....F...",".......y........",
            ".......y........","................"], |ch, _| match ch {
                b'.' => None, b'Y' => Some([255, 240, 180]),
                b'y' => Some([250, 180, 60]), _ => Some([232, 110, 40]),
            }),

        TX_WALL_PLANK => (&[
            "OOOOOOOOOOOOOOOO","oOooOoooOoooOooo","oooooooooooooooo",
            "kkkkkkkkkkkkkkkk","oOooOoooOoooOooo","oooooooooooooooo",
            "kkkkkkkkkkkkkkkk","oOooOoooOoooOooo","oooooooooooooooo",
            "kkkkkkkkkkkkkkkk","oOooOoooOoooOooo","oooooooooooooooo",
            "kkkkkkkkkkkkkkkk","oOooOoooOoooOooo","oooooooooooooooo",
            "kkkkkkkkkkkkkkkk"], |ch, _| Some(match ch {
                b'O' => WOOD[3], b'k' => WOOD[0], _ => WOOD[2],
            })),
        TX_WINDOW_SHUTTER => (&[
            "ttOOOjjjjjjOOOtt","ttOOjjjjjjjjOOtt","ttOOjSSSSSSjOOtt",
            "ttOOjSSsSSSjOOtt","ttOOjSSSSSSjOOtt","ttOOjjjjjjjjOOtt",
            "ttOOjSSSSSSjOOtt","ttOOjSSSSsSjOOtt","ttOOjSSSSSSjOOtt",
            "ttOOjjjjjjjjOOtt","ttOOjSSSSSSjOOtt","ttOOjSSSSSSjOOtt",
            "ttOOjjjjjjjjOOtt","ttOOOOOOOOOOOttt","qqqqqqqqqqqqqqqq",
            "................"], |ch, _| Some(match ch {
                b't' => [41, 160, 124], b'O' => WOOD[0],
                b'j' => CREAM[2], b's' => [214, 232, 245],
                b'q' => ROCK[2], _ => [96, 140, 190],
            })),
        TX_WINDOW_ARCH => (&[
            ".....OOOOOO.....","...OOjjjjjjOO...","..OjSSSSSSSSjO..",
            "..OjSSsSSSSSjO..",".OOjSSSSSSSSjOO.",".OjSSSSSSSSSSjO.",
            ".OjSSSSjjSSSSjO.",".OjSSSSjjSSSSjO.",".OjSSSSjjSSSSjO.",
            ".OjSSSSjjSSSSjO.",".OjSSSSjjSSSSjO.",".OjSSSSjjSSSSjO.",
            ".OjSSSSjjSSSSjO.",".OOjjjjjjjjjjOO.","qqqqqqqqqqqqqqqq",
            "................"], |ch, _| Some(match ch {
                b'O' => [41, 160, 124], b'j' => CREAM[2],
                b's' => [214, 232, 245], b'q' => ROCK[2],
                b'.' => CREAM[2], _ => [96, 140, 190],
            })),
        TX_GABLE => (&[
            ".......nn.......","......nOOOn......",".....nOjjjOn.....",
            "....nOjSSjOn....","...nOjSSSSjOn...","..nOjSSSSSSjOn..",
            ".nOjSSSSSSSSjOn.","nOjSSSSSSSSSSjOn","OjSSSSSSSSSSSSjO",
            "jjjjjjjjjjjjjjjj","................","................",
            "................","................","................",
            "................"], |ch, _| Some(match ch {
                b'n' => WOOD[0], b'O' => WOOD[1], b'j' => CREAM[1],
                b'S' => [96, 140, 190], _ => CREAM[1],
            })),
        TX_CLIFF_VEG => (&[
            "yLLy..yLLy..yLLy",
            "LLLLLLLLLLLLLLLL",
            ".ddLLddLLddLLdd.",
            "hhhhhhhhhhhhhhhh",
            "..R...yy...R....",
            "kkkkkkkkkkkkkkkk",
            ".yLLy....yLLy...",
            "LLLLLL..LLLLLL..",
            ".ddLL....ddLL...",
            "hhhhhhhhhhhhhhhh",
            "......R....yy...",
            "kkkkkkkkkkkkkkkk",
            "yLLy..yLLy..yLLy",
            "LLLLLLLLLLLLLLLL",
            ".ddLLddLLddLLdd.",
            "hhhhhhhhhhhhhhhh"], |ch, _| Some(match ch {
                b'y' => GRN[4], b'L' => GRN[2], b'd' => GRN[0],
                b'h' => ROCK[3], b'R' => ROCK[1], b'k' => ROCK[0],
                _ => ROCK[2],
            })),
        TX_SCREE => (&[
            "...hhh....hhh...",
            "..hHHHR..hHHHR..",
            "...RRR....RRR...",
            ".E......E.......",
            "....hhh....hhh..",
            "...hHHHR..hHHHR.",
            "....RRR....RRR..",
            "..E......E......",
            "...hhh....hhh...",
            "..hHHHR..hHHHR..",
            "...RRR....RRR...",
            ".E......E.......",
            "....hhh....hhh..",
            "...hHHHR..hHHHR.",
            "....RRR....RRR..",
            "..E......E......"], |ch, _| Some(match ch {
                b'h' => ROCK[3], b'H' => ROCK[2], b'R' => ROCK[0],
                b'E' => EARTH[2], _ => ROCK[1],
            })),
        TX_PEAK => (&[
            "hhhhhhhhhhhhhhhh",
            "h..hh....hh...h.",
            "....R......R....",
            "kkkkkkkkkkkkkkkk",
            "hhhhhhhhhhhhhhhh",
            "......R....hh...",
            ".R...........R..",
            "kkkkkkkkkkkkkkkk",
            "hhhhhhhhhhhhhhhh",
            "..hh...R........",
            "....R......hh...",
            "kkkkkkkkkkkkkkkk",
            "hhhhhhhhhhhhhhhh",
            "....R......R....",
            ".R....hh........",
            "kkkkkkkkkkkkkkkk"], |ch, _| Some(match ch {
                b'h' => CREAM[2], b'R' => ROCK[1], b'k' => ROCK[0],
                _ => ROCK[2],
            })),
        TX_SIGN => (&[
            "nnnnnnnnnnnnnnnn","nOOOOOOOOOOOOOOn","nOjjjjjjjjjjjjOn",
            "nOjGGGGGGGGGGjOn","nOjjjjjjjjjjjjOn","nOjGGGGGGGGjOjOn",
            "nOjjjjjjjjjjjjOn","nOOOOOOOOOOOOOOn","nnnnnnnnnnnnnnnn",
            "................","................","................",
            "................","................","................",
            "................"], |ch, _| Some(match ch {
                b'n' => WOOD[0], b'O' => WOOD[2], b'G' => GOLD,
                _ => CREAM[2],
            })),
        TX_BOAT_HULL => (&[
            "jjjjjjjjjjjjjjjj","gggggggggggggggg","GGgGGGGGgGGGGGgG",
            "gggggwwggggggggg","kkkkkkkkkkkkkkkk","GGGGgGGGGGGgGGGG",
            "ggggggggggggwggg","kkkkkkkkkkkkkkkk","gGGGGGgGGGGGgGGG",
            "gggggggggggggggg","kkkkkkkkkkkkkkkk","GGgGGGGGGgGGGGgG",
            "ggggwwgggggggggg","dddddddddddddddd","dddddddddddddddd",
            "kkkkkkkkkkkkkkkk"], |ch, _| Some(match ch {
                b'j' => [122, 96, 58], b'G' => [74, 168, 74],
                b'w' => [150, 128, 84], b'd' => [34, 84, 44],
                b'k' => [24, 62, 34],
                _ => [52, 138, 58],
            })),
        TX_SAIL => (&[
            "jjjjjjjjjjjjjjjj","jjjjqjjjjqjjjjjj","jjjjqjjjjqjjjjjj",
            "jjjjqjjjjqjjjjjj","qqqqqqqqqqqqqqqq","jjjjqjjjPPqjjjjj",
            "jjjjqjjjPPqjjjjj","jjjjqjjjjqjjjjjj","rrrrrrrrrrrrrrrr",
            "RRRRRRRRRRRRRRRR","jjjjqjjjjqjjjjjj","jjjjqjjjjqjjjjjj",
            "jjjjqjjjjqjjjjjj","qqqqqqqqqqqqqqqq","jjjjqjjjjqjjjjjj",
            "tttttttttttttttt"], |ch, _| Some(match ch {
                b'q' => CREAM[0], b'P' => CREAM[1], b'r' => RED,
                b'R' => ROOF[1], b't' => [40, 128, 116],
                _ => CREAM[2],
            })),
        _ => return None,
    };
    let ch = *rows.get(y).and_then(|r| r.as_bytes().get(x))?;
    Some(pal(ch, cell))
}

// satu piksel logis (x,y 0..16) pola sel. Semua pola berulang
// (tileable) kecuali door/window/face/cloth yang fasad.
// Dither = checker dua warna ramp pada zona transisi.
fn cell_pixel(cell: usize, x: usize, y: usize) -> [u8; 4] {
    let h = cl_hash(cell, x, y);
    let dith = (x + y) % 2 == 0;
    if let Some(c) = char_map(cell, x, y) { return rgba(c); }
    if let Some(p) = env_map(cell, x, y) {
        return p.map(rgba).unwrap_or(CLEAR);
    }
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
            else if h % 13 == 0 { ROOF[0] } else { ROOF[1] }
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
        TX_ACCENT_BLUE | TX_ACCENT_TEAL | TX_ACCENT_MAROON => {
            let (base, dark, light) = match cell {
                TX_ACCENT_BLUE => ([64,102,173],[52,84,148],[110,150,215]),
                TX_ACCENT_TEAL => ([38,140,133],[28,112,104],[84,190,180]),
                _ => ([140,51,64],[112,38,52],[190,90,105]),
            };
            if y % 8 == 7 { dark }
            else if (x + y) % 8 == 0 { light }
            else if h % 17 == 0 { dark } else { base }
        }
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
        // slime: gel band datar + highlight cluster kiri-atas +
        // bintik gelap bawah (di-tint warna slime/brute)
        TX_SLIME => {
            if y < 3 { [235, 245, 235] }
            else if (2..6).contains(&x) && (3..6).contains(&y) { CREAM[2] }
            else if y > 12 { [150, 175, 150] }
            else if h % 13 == 0 { [190, 215, 190] }
            else { [215, 235, 215] }
        }
        // bilah katana/pedang: punggung gelap + fuller cekung + hamon berombak + sisi tajam
        TX_BLADE => {
            if y == 0 { ROCK[0] }
            else if y < 3 { ROCK[1] }
            else if y == 3 { ROCK[3] }
            else if y == 9 + (x % 4 < 2) as usize { [168, 200, 235] }
            else if y > 13 { CREAM[2] } else { [222, 230, 242] }
        }
        // permata orb: faset ungu ramp + kilau kecil (Codixel:
        // terang kecil di sumber, bukan blob putih)
        TX_GEM => {
            if (3..6).contains(&x) && (3..6).contains(&y) { CREAM[2] }
            else if x < 8 && y < 8 { [196, 158, 245] }
            else if x >= 8 && y < 8 { [150, 102, 225] }
            else if x < 8 { [118, 74, 196] } else { [88, 50, 158] }
        }
        // emblem tameng: biru + salib emas + tepi gelap
        TX_SHIELD => {
            if x == 0 || x == 15 || y == 0 || y == 15 { [52, 74, 112] }
            else if (7..9).contains(&x) || (7..9).contains(&y) { GOLD }
            else if h % 13 == 0 { [52, 84, 148] } else { [64, 102, 173] }
        }
        // anyaman jerami topi: silang horizontal/vertikal ramp
        TX_STRAW => {
            if (x / 2 + y / 2) % 2 == 0 { EARTH[4] }
            else if y % 4 == 3 { EARTH[2] } else { [232, 205, 150] }
        }
        // celemek pedagang: putih + garis aksen + saku
        TX_APRON => {
            if y < 2 || y == 13 { RED }
            else if (5..11).contains(&x) && (9..13).contains(&y) {
                if x == 5 || x == 10 || y == 9 { CREAM[0] } else { CREAM[1] }
            }
            else if h % 17 == 0 { CREAM[0] } else { CREAM[2] }
        }
        // janggut: helai vertikal abu ramp + ujung runcing dither
        TX_BEARD => {
            if x % 3 == 0 { ROCK[1] }
            else if y > 12 && dith { ROCK[2] }
            else if h % 13 == 0 { CREAM[2] } else { ROCK[3] }
        }
        // trim emas: garis + stud berkala (bingkai/aksen)
        TX_GOLDTRIM => {
            if y < 2 || y > 13 { [168, 124, 42] }
            else if x % 5 == 2 && (6..10).contains(&y) { [255, 226, 150] }
            else { GOLD }
        }
        // bulu: helai vertikal miring cluster + ujung terang
        TX_FUR => {
            if (x + (y / 4) * 2) % 4 == 0 && y % 4 < 3 { ROCK[3] }
            else if (x + (y / 4) * 2) % 4 == 2 && y % 4 == 3
                { [255, 252, 244] }
            else { CREAM[2] }
        }
        // bulu unggas: scallop baris bergeser + garis bayangan
        TX_FEATHER => {
            let row = y / 4;
            let xx = x + (row % 2) * 2;
            if y % 4 == 3 && xx % 4 < 3 { ROCK[3] }
            else if xx % 4 == 0 && y % 4 < 3 { CREAM[0] }
            else { CREAM[2] }
        }
        // sisik: busur baris bergeser, tepi bawah gelap
        TX_SCALE => {
            let row = y / 3;
            let xx = x + (row % 2) * 2;
            if y % 3 == 2 && xx % 4 != 3 { ROCK[3] }
            else if xx % 4 == 3 { CREAM[0] }
            else if y % 3 == 0 && xx % 4 == 1 { [255, 252, 244] }
            else { CREAM[2] }
        }
        // sulam Karawo Gorontalo: kerawang belah ketupat tileable (basis terang untuk tint)
        TX_KARAWO => {
            let dx = (x % 8) as i32 - 4;
            let dy = (y % 8) as i32 - 4;
            let manh = dx.abs() + dy.abs();
            if manh <= 1 { CREAM[2] }
            else if (manh - 3).abs() <= 0 { ROCK[3] }
            else if x % 8 == 0 || y % 8 == 0 { CREAM[0] }
            else { CREAM[1] }
        }
        // anyaman Upia Karanji: silang rotan madu + lis emas bawah (memakai ramp EARTH/WOOD/GOLD)
        TX_UPPIA => {
            let u = (x + y) % 4;
            let v = (x + 16 - y) % 4;
            if y == 14 { GOLD }
            else if y == 15 { WOOD[1] }
            else if u == 0 || v == 0 { WOOD[0] }
            else if u == 1 && v == 2 { EARTH[4] }
            else if (x + y) % 2 == 0 { EARTH[3] }
            else { EARTH[2] }
        }
        // tenun Sarung Lipa/Alumbu: kotak-kotak + benang terang (basis netral untuk tint)
        TX_SARUNG => {
            if x % 8 == 0 || y % 8 == 0 { CREAM[2] }
            else if x % 8 == 4 || y % 8 == 4 { ROCK[3] }
            else if ((x / 4) + (y / 4)) % 2 == 0 { CREAM[0] }
            else { CREAM[1] }
        }
        _ => GRN[3],
    };
    rgba(c)
}


// ---- SATU GAYA Codixel + DETAIL 32 ----
// Struktur authored 16x16 tetap, lapisan detail grid
// 32x32 per sel: rim/shade
// pertemuan warna + guratan bahan per kategori (helai
// vertikal, gelombang horizontal, serat kayu, anyaman kain,
// faset diagonal, butiran cluster). Kontras detail rendah
// satu langkah hue-shift (terang hangat, gelap dingin),
// cluster 2-5 px, bukan speckle/gradien AI. Palet per sel
// <=16, total <=220 (dites). Grade global menyatukan semua.
fn grade(c: [u8;3]) -> [u8;3] {
    let lum = (c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32) / 10;
    let mix = |v: u8, t: u8, p: u32| ((v as u32 * (100 - p) + t as u32 * p) / 100) as u8;
    if lum > 170 { [mix(c[0],255,10), mix(c[1],244,10), mix(c[2],214,10)] }
    else if lum < 80 { [mix(c[0],38,12), mix(c[1],44,12), mix(c[2],74,12)] }
    else { c }
}
// satu langkah detail: +1 terang hangat, -1 gelap dingin
fn detail_step(c: [u8;3], dir: i32) -> [u8;3] {
    let f = |v: u8, t: u8| ((v as i32 * 88 + t as i32 * 12) / 100) as u8;
    if dir > 0 { [f(c[0],255), f(c[1],244), f(c[2],214)] }
    else { [f(c[0],38), f(c[1],44), f(c[2],74)] }
}
// guratan bahan: Some(+1/-1), periode pembagi 16 (seam mulus);
// koordinat pola 2x dari piksel 32 (fase ganjil, serat tercapai)
fn detail_dir(cell: usize, lx: usize, ly: usize) -> Option<i32> {
    let h = cl_hash(cell ^ 0xde7a, lx / 4, ly / 4);
    match cell {
        // helai/serat vertikal: rumput, sawah, tanaman, rambut, rumbia
        TX_GRASS | TX_GRASS_DARK | TX_FOREST | TX_FIELD_GREEN
        | TX_FIELD_GOLD | TX_TUFT | TX_CROP | TX_BUSH | TX_FLOWER
        | TX_BAMBOO_LEAF | TX_THATCH | TX_HAIR_DARK | TX_HAIR_BROWN
        | TX_BEARD | TX_FUR => {
            let col = (lx + ((ly / 8) % 2) * 2) % 8;
            if col == 0 && ly % 8 < 5 { Some(1) }
            else if col == 4 && ly % 8 >= 3 { Some(-1) }
            else { None }
        }
        // kayu/kulit/papan/perahu/bambu: serat panjang beralur
        TX_BAMBOO | TX_TEAK_BARK | TX_WOOD | TX_WALL_PLANK
        | TX_DOOR | TX_SIGN | TX_BOAT_HULL => {
            let col = (lx + ((ly / 16) % 2) * 2) % 8;
            if col == 1 && ly % 16 < 10 { Some(1) }
            else if col == 5 && ly % 16 >= 4 { Some(-1) }
            else { None }
        }
        // air & air terjun: kilau kaustik bergelombang periodik
        TX_WATER | TX_FALLS => {
            if ly % 8 == 0 && (lx + (ly / 8) * 4) % 16 < 6 { Some(1) }
            else if ly % 8 == 4 && (lx + (ly / 8) * 6) % 16 < 5 { Some(-1) }
            else { None }
        }
        // atap, kubah, layar, tenda, spanduk, tebing, sisik
        TX_ROOF_RED | TX_ROOF_BLUE | TX_ROOF_TEAL | TX_ROOF_BROWN
        | TX_ROOF_CORRUGATED | TX_DOME | TX_AWNING | TX_BANNER
        | TX_LAUNDRY | TX_SAIL | TX_CLIFF | TX_CLIFF_VEG | TX_PEAK
        | TX_FEATHER | TX_SCALE => {
            if ly % 8 == 0 && (lx + (ly / 8) * 3) % 16 < 8 { Some(1) }
            else if ly % 8 == 4 && (lx + (ly / 8) * 5) % 16 < 7 { Some(-1) }
            else { None }
        }
        // anyaman kain/Karawo/Sarung/Uppia: benang silang 2px
        TX_CLOTH | TX_CLOTH_BACK | TX_SKIRT | TX_SKIN | TX_APRON
        | TX_STRAW | TX_ACCENT_BLUE | TX_ACCENT_TEAL
        | TX_ACCENT_MAROON | TX_KARAWO | TX_UPPIA | TX_SARUNG => {
            if (lx / 2 + ly / 2) % 4 == 0 { Some(-1) }
            else if (lx / 2 + ly / 2) % 4 == 2 && h % 2 == 0 { Some(1) }
            else { None }
        }
        // logam, bilah, permata, tameng, trim emas: faset spekular ganda
        TX_BLADE | TX_GEM | TX_SHIELD | TX_GOLDTRIM | TX_SLIME => {
            let d = (lx + 16 - ly % 16) % 16;
            if d == 0 || d == 1 { Some(1) }
            else if d == 8 { Some(-1) }
            else { None }
        }
        // daun kanopi: scallop urat & puncak klaster cahaya
        TX_TEAK_LEAF | TX_PINE_LEAF | TX_MANGO_LEAF | TX_LEAF_LIGHT
        | TX_LEAF => {
            if (lx + ly) % 8 == 0 && (lx / 4 + ly / 4) % 2 == 0 { Some(1) }
            else if (lx / 4 + ly / 4) % 4 == 3 && lx % 4 == 3 { Some(-1) }
            else { None }
        }
        // api/asap/bara: dither bergeser ringan
        TX_FLAME | TX_SMOKE | TX_EMBER => {
            if (lx + ly) % 6 == 0 { Some(1) } else { None }
        }
        // batu, tebing, paving plaza, bata: pahat mikro & guratan cluster
        _ => {
            let g = cl_hash(cell ^ 0x9a17, lx / 2, ly / 2);
            if g % 11 == 0 { Some(1) }
            else if g % 13 == 0 { Some(-1) }
            else if (lx % 8 == 0 || ly % 8 == 0) && h % 3 == 0 { Some(-1) }
            else { None }
        }
    }
}
// piksel per resolusi Grafis: Rendah 16 authored apa
// adanya, Sedang/Tinggi 32 detail (Tinggi hanya menaikkan
// pengaturan grafis lain, tekstur sama Sedang). Detail
// dari aturan bahan yang sama (bukan upscale blur):
// rim + guratan diskalakan, nearest.
pub(crate) fn tex_res(grafis: u8) -> usize {
    if grafis == 0 { 16 } else { 32 }
}
fn cell_pixel_res(cell: usize, lx: usize, ly: usize,
                  res: usize) -> [u8;4] {
    let scale = (res / 16).max(1);
    let (bx, by) = (lx / scale, ly / scale);
    let base = cell_pixel(cell, bx, by);
    if base[3] == 0 { return base; }
    let c = [base[0], base[1], base[2]];
    // wajah authored: pertahankan persis (keterbacaan mata)
    if matches!(cell, TX_FACE | TX_FACE_F | TX_FACE_OLD | TX_SLIME_FACE) {
        return rgba(grade(c));
    }
    // wrap modulo 16: rim/shade menyeberang seam tile
    let nb = |dx: i32, dy: i32| -> [u8;4] {
        cell_pixel(cell, (bx as i32 + dx).rem_euclid(16) as usize,
                   (by as i32 + dy).rem_euclid(16) as usize)
    };
    if scale == 1 { return rgba(grade(c)); }
    let (sx, sy) = (lx % scale, ly % scale);
    let lum = |n: [u8;4]| n[0] as i32 * 3 + n[1] as i32 * 6 + n[2] as i32;
    // rim kiri-atas / shade kanan-bawah berpola checker di pertemuan warna:
    // 1 px detail crisp, selective outline dari palet sel sendiri (0 warna baru)
    if (sx == 0 || sy == 0) && (lx + ly) % 2 == 0 {
        let nx = if sx == 0 { nb(-1, 0) } else { nb(0, -1) };
        let n = if sx == 0 && sy == 0 {
            if lum(nb(-1, 0)) > lum(nb(0, -1)) { nb(-1, 0) } else { nb(0, -1) }
        } else { nx };
        if n[3] == 255 && lum(n) > lum(base) + 260 {
            return rgba(grade([n[0], n[1], n[2]]));
        }
    }
    if (sx == scale - 1 || sy == scale - 1) && (lx + ly) % 2 == 0 {
        let nx = if sx == scale - 1 { nb(1, 0) } else { nb(0, 1) };
        let n = if sx == scale - 1 && sy == scale - 1 {
            if lum(nb(1, 0)) < lum(nb(0, 1)) { nb(1, 0) } else { nb(0, 1) }
        } else { nx };
        if n[3] == 255 && lum(n) < lum(base) - 260 {
            return rgba(grade([n[0], n[1], n[2]]));
        }
    }
    // fase ganjil koordinat pola: serat kayu col ganjil tercapai
    if let Some(dir) = detail_dir(cell, lx * 2 + 1, ly * 2 + 1) {
        // satu arah per warna dasar (gelap di bidang terang,
        // terang di bidang gelap): palet tetap terbatas
        let dir = if lum(base) > 1100 { -dir.abs() } else { dir.abs() };
        return rgba(grade(detail_step(c, dir)));
    }
    rgba(grade(c))
}

// byte RGBA atlas utuh: fungsi murni, dites tanpa GPU.
pub(crate) fn build_atlas_bytes() -> Vec<u8> {
    build_atlas_bytes_res(CELL)
}
pub(crate) fn build_atlas_bytes_res(res: usize) -> Vec<u8> {
    let (aw, ah) = (ATLAS_COLS * res, ATLAS_ROWS * res);
    let mut bytes = vec![0u8; aw * ah * 4];
    for cell in 0..TX_CELLS {
        let (cx, cy) = ((cell % ATLAS_COLS) * res,
                        (cell / ATLAS_COLS) * res);
        for y in 0..res {
            for x in 0..res {
                let p = cell_pixel_res(cell, x, y, res);
                let i = ((cy + y) * aw + cx + x) * 4;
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
    grafis: u8,
}

impl TexAtlas {
    // tekstur bersama mesh chunk/entitas (satu atlas untuk
    // semua draw call dunia, bukan satu draw call total)
    pub(crate) fn texture(&self) -> Texture2D { self.tex.clone() }
    pub(crate) fn new_grafis(grafis: u8) -> TexAtlas {
        let res = tex_res(grafis);
        let bytes = build_atlas_bytes_res(res);
        let tex = Texture2D::from_rgba8(
            (ATLAS_COLS * res) as u16,
            (ATLAS_ROWS * res) as u16, &bytes);
        tex.set_filter(FilterMode::Nearest); // piksel tajam, tanpa blur
        TexAtlas { tex, grafis }
    }
    // ganti Grafis: atlas dibangun ulang langsung (tanpa
    // restart); handle lama bebas saat clone terakhir lepas
    pub(crate) fn reload(&mut self, grafis: u8) -> bool {
        // Sedang<->Tinggi tekstur sama 32: tanpa rebuild atlas
        if tex_res(grafis) == tex_res(self.grafis) {
            self.grafis = grafis;
            return false;
        }
        *self = TexAtlas::new_grafis(grafis);
        true
    }
}
