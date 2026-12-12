// Renderer 3D Fase 3 (Opsi A, arahan user: "seperti Minecraft
// tapi versi RPG yang lebih banyak pixel"): dunia voxel/blocky
// asli dari grid PCG yang sama, tekstur atlas pixel Fase 2
// (nearest, texel chunky), karakter voxel 3D kotak pixel. Logika game tetap 2D di bidang tanah; modul ini hanya
// menggambar. Kamera miring top-down ~55 derajat tanpa orbit
// (camera-systems: smoothing eksponensial sudah di player.cam,
// look-ahead + clamp di update; di sini fokus dibaca apa adanya).
// Chunk 32x32 m dibangun sekali lalu di-cache (performance:
// budget frame, ukur, bottleneck terbesar = draw call/fill-rate;
// satu atlas + fog + chunk radius 1 = 9 draw call dunia).
use crate::*;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, CullFace, Equation};
use std::collections::HashMap;

pub(crate) const CHUNK: i32 = 32; // meter per sisi chunk
const FOG_NEAR: f32 = 34.0;
const FOG_FAR: f32 = 74.0;
// Kapasitas batch macroquad (Conf di main.rs memakai konstanta
// ini): default macroquad 10000 vertex / 5000 indeks MEMOTONG
// mesh chunk (~6700 vertex / ~10000 indeks) di tengah jalan --
// separuh selatan tiap chunk tidak digambar dan langit terlihat
// sebagai pita biru melintang (bug screenshot seed 91888241).
// Batas vertex < 65536 supaya offset indeks u16 batch gabungan
// tidak wrap; indeks cukup untuk rasio quad 6 indeks/4 vertex.
pub(crate) const BATCH_VERT_CAP: usize = 60_000;
pub(crate) const BATCH_INDEX_CAP: usize = 100_000;
pub(crate) const CAM_H: f32 = 21.0;
pub(crate) const CAM_BACK: f32 = 14.5;
pub(crate) const CAM_FOVY: f32 = 48.0;
// jangkauan tanah terlihat dari fokus (meter): (setengah lebar
// sudut atas, utara, selatan) untuk aspect layar tertentu.
// Murni, dites: cakupan chunk radius 1 (min 32 m segala arah)
// harus menutup utara/selatan, skirt tanah menutup sudut
// timur/barat dan horizon sampai melewati fog far.
#[cfg(test)]
pub(crate) fn view_ground_extent(aspect: f32) -> (f32, f32, f32) {
    let pitch = (CAM_H / CAM_BACK).atan(); // sudut turun kamera
    let half = (CAM_FOVY / 2.0).to_radians();
    let north = CAM_H / (pitch - half).tan() - CAM_BACK;
    let south = CAM_BACK - CAM_H / (pitch + half).tan();
    // sudut atas: ray menyamping sejauh tanah utara
    let dist = (CAM_H * CAM_H
        + (north + CAM_BACK) * (north + CAM_BACK)).sqrt();
    let half_x = dist * half.tan() * aspect;
    (half_x, north, south)
}
pub(crate) const SKIRT_R: f32 = 96.0; // radius skirt tanah anti-langit
const SKY: Color = Color::new(0.55, 0.76, 0.94, 1.0);

// ---- builder mesh murni (tanpa GPU: bisa dites) ----
// Vertex macroquad: posisi meter (x timur, y atas, z selatan =
// tile y), uv sel atlas, warna = arsiran sisi/bayangan palsu.
#[derive(Default)]
pub(crate) struct MeshData {
    pub(crate) vertices: Vec<Vertex>,
    pub(crate) indices: Vec<u16>,
}

struct B {
    v: Vec<Vertex>,
    i: Vec<u16>,
}

impl B {
    fn new() -> B { B { v: Vec::new(), i: Vec::new() } }
    fn clear(&mut self) { self.v.clear(); self.i.clear(); }
    // quad 4 sudut urutan melingkar; uv sel atlas (flip = cermin
    // horizontal untuk hadap kiri billboard)
    fn quad(&mut self, p: [Vec3; 4], cell: usize, tint: Color) {
        self.quad_uv(p, cell_uv(cell), tint);
    }
    fn quad_uv(&mut self, p: [Vec3; 4], uv: (f32, f32, f32, f32),
               tint: Color) {
        let base = self.v.len() as u16;
        let uvs = [(uv.0, uv.3), (uv.2, uv.3), (uv.2, uv.1), (uv.0, uv.1)];
        for k in 0..4 {
            self.v.push(Vertex::new2(p[k], vec2(uvs[k].0, uvs[k].1), tint));
        }
        self.i.extend_from_slice(&[base, base + 1, base + 2,
                                   base, base + 2, base + 3]);
    }
    fn tri(&mut self, p: [Vec3; 3], cell: usize, tint: Color) {
        let base = self.v.len() as u16;
        let uv = cell_uv(cell);
        let uvs = [(uv.0, uv.3), (uv.2, uv.3), ((uv.0 + uv.2) * 0.5, uv.1)];
        for k in 0..3 {
            self.v.push(Vertex::new2(p[k], vec2(uvs[k].0, uvs[k].1), tint));
        }
        self.i.extend_from_slice(&[base, base + 1, base + 2]);
    }
    // kotak voxel: sel per sisi (atas, selatan, utara, timur,
    // barat, bawah) + arsiran cahaya kiri-atas konsisten ART.md
    fn bx(&mut self, x0: f32, y0: f32, z0: f32, x1: f32, y1: f32,
          z1: f32, cells: [usize; 6], tint: Color) {
        self.bx_faces(x0, y0, z0, x1, y1, z1, cells, tint,
                      [true; 5]);
    }
    // arsiran arah tetap (AO pixel): atas terang, selatan hangat,
    // utara/timur/barat makin gelap -- cahaya kiri-atas ART.md.
    // faces = [atas, selatan, utara, timur, barat]; bawah tidak
    // pernah digambar (kamera miring, hemat vertex).
    #[allow(clippy::too_many_arguments)]
    fn bx_faces(&mut self, x0: f32, y0: f32, z0: f32, x1: f32,
                y1: f32, z1: f32, cells: [usize; 6], tint: Color,
                faces: [bool; 5]) {
        let sh = |f: f32| Color::new(tint.r * f, tint.g * f,
                                      tint.b * f, tint.a);
        if faces[0] { // atas
            self.quad([vec3(x0, y1, z1), vec3(x1, y1, z1),
                       vec3(x1, y1, z0), vec3(x0, y1, z0)],
                      cells[0], sh(1.0));
        }
        if faces[1] { // selatan (menghadap kamera)
            self.quad([vec3(x0, y0, z1), vec3(x1, y0, z1),
                       vec3(x1, y1, z1), vec3(x0, y1, z1)],
                      cells[1], sh(0.94));
        }
        if faces[2] { // utara
            self.quad([vec3(x1, y0, z0), vec3(x0, y0, z0),
                       vec3(x0, y1, z0), vec3(x1, y1, z0)],
                      cells[2], sh(0.62));
        }
        if faces[3] { // timur
            self.quad([vec3(x1, y0, z1), vec3(x1, y0, z0),
                       vec3(x1, y1, z0), vec3(x1, y1, z1)],
                      cells[3], sh(0.78));
        }
        if faces[4] { // barat
            self.quad([vec3(x0, y0, z0), vec3(x0, y0, z1),
                       vec3(x0, y1, z1), vec3(x0, y1, z0)],
                      cells[4], sh(0.70));
        }
        let _ = cells[5];
    }
    // sprite pixel bidang silang (foliage alpha): 2 quad tegak
    // menyilang, jauh lebih murah dari kubus dan terbaca pixel
    // art dari kamera miring (semak/rumpun/bunga/daun bambu).
    fn cross(&mut self, cx: f32, y0: f32, cz: f32, w: f32,
             h: f32, cell: usize, tint: Color) {
        debug_assert!(cell_has_alpha(cell), "cross = sel alpha");
        let hw = w / 2.0;
        self.quad([vec3(cx - hw, y0, cz), vec3(cx + hw, y0, cz),
                   vec3(cx + hw, y0 + h, cz), vec3(cx - hw, y0 + h, cz)],
                  cell, tint);
        self.quad([vec3(cx, y0, cz - hw), vec3(cx, y0, cz + hw),
                   vec3(cx, y0 + h, cz + hw), vec3(cx, y0 + h, cz - hw)],
                  cell, shade(tint, 0.86));
    }
    // bayangan kontak tanah (AO pixel): quad gelap di kaki
    // pohon/bangunan, mengikat objek ke tanah tanpa shadow map
    fn contact(&mut self, cx: f32, cz: f32, rx: f32, rz: f32) {
        self.quad([vec3(cx - rx, 0.012, cz + rz),
                   vec3(cx + rx, 0.012, cz + rz),
                   vec3(cx + rx, 0.012, cz - rz),
                   vec3(cx - rx, 0.012, cz - rz)],
                  TX_GRASS_DARK, Color::new(0.34, 0.46, 0.34, 1.0));
    }
    // kotak satu sel semua sisi
    fn cube(&mut self, x0: f32, y0: f32, z0: f32, x1: f32, y1: f32,
            z1: f32, cell: usize, tint: Color) {
        self.bx(x0, y0, z0, x1, y1, z1, [cell; 6], tint);
    }
    // bidang atas datar satu tile (tanah)
    fn top(&mut self, tx: i32, ty: i32, y: f32, cell: usize, tint: Color) {
        let (x, z) = (tx as f32, ty as f32);
        self.quad([vec3(x, y, z + 1.0), vec3(x + 1.0, y, z + 1.0),
                   vec3(x + 1.0, y, z), vec3(x, y, z)], cell, tint);
    }
}

fn shade(c: Color, f: f32) -> Color {
    Color::new(c.r * f, c.g * f, c.b * f, c.a)
}

// sel + tint tanah per biome, cermin persis renderer 2D supaya
// palet tidak berubah saat toggle (create-game-assets: satu
// keluarga aset, satu palet)
fn ground_cell(biome: usize, tx: i32, ty: i32) -> (usize, Color) {
    // petak 4x4 m bergantian dua sel rumput + tint petak halus:
    // permukaan besar tidak terbaca ubin berulang (anti-tiling
    // pixel art), tetap satu keluarga palet hijau
    let checker = ((tx >> 2) + (ty >> 2)) % 2 == 0;
    let patch = [0.96f32, 1.0, 1.04, 0.99]
        [(hash2(tx.div_euclid(8), ty.div_euclid(8)) % 4) as usize];
    let tint = |c: Color| shade(c, patch);
    match biome {
        1 => (if checker { TX_FOREST } else { TX_GRASS_DARK },
              tint(WHITE)),
        2 => (TX_GRASS, tint(Color::new(1.15, 1.05, 0.62, 1.0))),
        3 => (TX_GRASS, tint(Color::new(1.18, 1.22, 1.26, 1.0))),
        4 => (TX_GRASS_DARK, tint(Color::new(0.92, 1.0, 0.94, 1.0))),
        _ => (if checker { TX_GRASS } else { TX_GRASS_DARK },
              tint(WHITE)),
    }
}
// strip transisi tepi tile (dither pixel): rumput menempel
// jalan/air/sawah mendapat lis tanah/pasir tipis di sisi itu,
// batas permukaan tidak keras seperti potongan kertas
fn edge_strips(b: &mut B, w: &PcgWorld, tx: i32, ty: i32) {
    let (x, z) = (tx as f32, ty as f32);
    for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
        let n = w.tile(tx + dx, ty + dy);
        let cell = match n {
            TK_WATER => TX_SAND,
            TK_PATH | TK_ROAD => TX_DIRT,
            TK_FIELD => TX_DIRT,
            _ => continue,
        };
        let (x0, z0, x1, z1) = match (dx, dy) {
            (0, -1) => (x, z, x + 1.0, z + 0.2),
            (0, 1) => (x, z + 0.8, x + 1.0, z + 1.0),
            (-1, 0) => (x, z, x + 0.2, z + 1.0),
            _ => (x + 0.8, z, x + 1.0, z + 1.0),
        };
        b.quad([vec3(x0, 0.008, z0), vec3(x1, 0.008, z0),
                vec3(x1, 0.008, z1), vec3(x0, 0.008, z1)],
               cell, shade(WHITE, 0.96));
    }
}
// tinggi gunung voxel: biome + massa tetangga batu (punggung
// gunung menjulang, singkapan tunggal rendah). Murni/dites.
pub(crate) fn rock_height(w: &PcgWorld, tx: i32, ty: i32) -> f32 {
    let biome = w.biome_at(tx, ty);
    let mass = [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1),
                (1, 1), (-1, 1), (1, -1)].iter()
        .filter(|&&(dx, dy)| w.tile(tx + dx, ty + dy) == TK_ROCK)
        .count() as f32;
    let base = match biome { 3 => 3.4, 4 => 2.2, _ => 1.1 };
    base + mass * 0.55 + (hash2(tx, ty) % 3) as f32 * 0.4
}

// ---- spesies pohon (aset alam bervariasi, aturan geografi):
// bambu dekat air, jati tegakan hutan, pinus dataran tinggi,
// mangga pekarangan desa, beringin langka, trembesi payung,
// kelapa dataran rendah. Deterministik hash koordinat + sel
// kasar 24 m untuk tegakan (jati/bambu mengelompok, bukan acak
// per pohon). Murni: dites jumlah + aturan penempatan.
pub(crate) const SP_GENERIC: u8 = 0;
pub(crate) const SP_BAMBOO: u8 = 1;
pub(crate) const SP_TEAK: u8 = 2;
pub(crate) const SP_PINE: u8 = 3;
pub(crate) const SP_MANGO: u8 = 4;
pub(crate) const SP_BANYAN: u8 = 5;
pub(crate) const SP_RAIN: u8 = 6;
pub(crate) const SP_COCONUT: u8 = 7;

pub(crate) fn tree_species(w: &PcgWorld, tx: i32, ty: i32) -> u8 {
    let biome = w.biome_at(tx, ty);
    let h = hash2(tx, ty);
    // tegakan: hash sel kasar menentukan kawasan spesies
    let stand = hash2(tx.div_euclid(24), ty.div_euclid(24)) % 100;
    // dekat air (radius 6 m): bambu rumpun tepi sungai/danau
    let near_water = (-6..=6).any(|dy| (-6..=6).any(|dx| {
        w.tile(tx + dx, ty + dy) == TK_WATER
    }));
    if near_water && biome != 3 && (stand < 55 || h % 3 == 0) {
        return SP_BAMBOO;
    }
    match biome {
        3 => SP_PINE, // puncak berkabut: pinus tinggi
        4 => if h % 4 == 0 { SP_PINE } else { SP_GENERIC },
        1 => { // hutan: tegakan jati + trembesi + beringin langka
            if stand < 38 { SP_TEAK }
            else if h % 23 == 0 { SP_BANYAN }
            else if h % 5 == 0 { SP_RAIN }
            else { SP_GENERIC }
        }
        2 => if h % 3 == 0 { SP_MANGO } else { SP_GENERIC },
        _ => {
            // dataran rendah/desa: mangga pekarangan, kelapa,
            // trembesi peneduh jalan, beringin langka
            if h % 29 == 0 { SP_BANYAN }
            else if h % 4 == 0 { SP_MANGO }
            else if h % 5 == 1 { SP_COCONUT }
            else if h % 7 == 0 { SP_RAIN }
            else { SP_GENERIC }
        }
    }
}

// pohon voxel pixel per spesies: siluet beda jelas dari kamera
// miring (bambu rumpun tinggi, jati batang lurus menjulang,
// pinus bertingkat, mangga bulat lebar, beringin akar gantung,
// trembesi payung datar, kelapa pelepah). Tinggi 5-11 m:
// pohon lebih tinggi dari rumah (permintaan user), orang 1,7 m.
fn tree(b: &mut B, w: &PcgWorld, tx: i32, ty: i32) {
    let h = hash2(tx, ty);
    let biome = w.biome_at(tx, ty);
    let (cx, cz) = (tx as f32 + 0.5, ty as f32 + 0.5);
    let v = (h % 5) as f32 * 0.22; // variasi tinggi deterministik
    b.contact(cx, cz, 1.15, 0.85);
    match tree_species(w, tx, ty) {
        SP_BAMBOO => {
            // rumpun 5 batang beruas menjulang 7-9 m + daun
            // bidang silang alpha di pucuk tiap batang
            for k in 0..5 {
                let a = k as f32 * 1.256 + (h % 7) as f32 * 0.2;
                let (ox, oz) = (a.cos() * 0.34, a.sin() * 0.34);
                let bh = 6.6 + v + (k % 3) as f32 * 0.8;
                b.cube(cx + ox - 0.09, 0.0, cz + oz - 0.09,
                       cx + ox + 0.09, bh, cz + oz + 0.09,
                       TX_BAMBOO, WHITE);
                b.cross(cx + ox, bh - 1.7, cz + oz, 1.9, 1.9,
                        TX_BAMBOO_LEAF, WHITE);
            }
        }
        SP_TEAK => {
            // jati: batang lurus tinggi beralur, kanopi lebar
            // bertingkat di pucuk (8-10 m)
            let th = 5.6 + v * 1.6;
            b.cube(cx - 0.24, 0.0, cz - 0.24, cx + 0.24, th,
                   cz + 0.24, TX_TEAK_BARK, WHITE);
            b.cube(cx - 1.55, th, cz - 1.55, cx + 1.55, th + 1.5,
                   cz + 1.55, TX_TEAK_LEAF, WHITE);
            b.cube(cx - 1.05, th + 1.5, cz - 1.05, cx + 1.05,
                   th + 2.7, cz + 1.05, TX_TEAK_LEAF,
                   shade(WHITE, 1.10));
            b.cube(cx - 0.5, th + 2.7, cz - 0.5, cx + 0.5,
                   th + 3.5, cz + 0.5, TX_TEAK_LEAF,
                   shade(WHITE, 1.20));
        }
        SP_PINE => {
            // pinus dataran tinggi: batang + 4 tingkat kerucut
            let th = 2.6 + v;
            b.cube(cx - 0.18, 0.0, cz - 0.18, cx + 0.18, th + 1.2,
                   cz + 0.18, TX_TEAK_BARK, WHITE);
            for i in 0..4 {
                let f = i as f32;
                let wdt = 1.45 - f * 0.32;
                let y = th + f * 1.25;
                b.cube(cx - wdt, y, cz - wdt, cx + wdt, y + 1.15,
                       cz + wdt, TX_PINE_LEAF,
                       shade(WHITE, 0.92 + f * 0.09));
            }
        }
        SP_MANGO => {
            // mangga pekarangan: batang pendek bercabang, kanopi
            // bulat lebar rendah + buah cluster oranye
            b.cube(cx - 0.26, 0.0, cz - 0.26, cx + 0.26, 2.2,
                   cz + 0.26, TX_WOOD, WHITE);
            b.cube(cx - 1.7, 2.0, cz - 1.7, cx + 1.7, 3.6,
                   cz + 1.7, TX_MANGO_LEAF, WHITE);
            b.cube(cx - 1.15, 3.6, cz - 1.15, cx + 1.15, 4.7,
                   cz + 1.15, TX_MANGO_LEAF, shade(WHITE, 1.12));
            for k in 0..4 {
                let a = k as f32 * 1.7 + (h % 5) as f32;
                cube_at(b, vec3(cx + a.cos() * 1.55, 2.35,
                                cz + a.sin() * 1.55),
                        0.24, TX_FIELD_GOLD,
                        Color::new(1.5, 0.95, 0.4, 1.0));
            }
        }
        SP_BANYAN => {
            // beringin: batang besar, kanopi sangat lebar, akar
            // gantung tipis ke tanah (landmark desa/hutan)
            b.cube(cx - 0.42, 0.0, cz - 0.42, cx + 0.42, 3.4,
                   cz + 0.42, TX_TEAK_BARK, WHITE);
            b.cube(cx - 2.3, 3.2, cz - 2.3, cx + 2.3, 4.9,
                   cz + 2.3, TX_TEAK_LEAF, shade(WHITE, 0.94));
            b.cube(cx - 1.5, 4.9, cz - 1.5, cx + 1.5, 6.0,
                   cz + 1.5, TX_TEAK_LEAF, shade(WHITE, 1.08));
            for k in 0..6 {
                let a = k as f32 * 1.047 + 0.4;
                let (ox, oz) = (a.cos() * 1.9, a.sin() * 1.9);
                b.cube(cx + ox - 0.07, 0.0, cz + oz - 0.07,
                       cx + ox + 0.07, 3.3, cz + oz + 0.07,
                       TX_WOOD, shade(WHITE, 0.8));
            }
        }
        SP_RAIN => {
            // trembesi: batang bercabang payung datar lebar
            b.cube(cx - 0.28, 0.0, cz - 0.28, cx + 0.28, 3.6,
                   cz + 0.28, TX_WOOD, WHITE);
            b.cube(cx - 2.2, 3.6, cz - 2.2, cx + 2.2, 4.5,
                   cz + 2.2, TX_LEAF_LIGHT, WHITE);
            b.cube(cx - 1.4, 4.5, cz - 1.4, cx + 1.4, 5.2,
                   cz + 1.4, TX_LEAF_LIGHT, shade(WHITE, 1.12));
        }
        SP_COCONUT => {
            // kelapa Gorontalo: batang tinggi miring semu +
            // pelepah menyilang + buah
            b.cube(cx - 0.17, 0.0, cz - 0.17, cx + 0.17, 5.6 + v,
                   cz + 0.17, TX_WOOD,
                   Color::new(0.9, 0.8, 0.68, 1.0));
            let top = 5.6 + v;
            for (dx, dz) in [(1.0f32, 0.0f32), (-1.0, 0.0),
                             (0.0, 1.0), (0.0, -1.0),
                             (0.7, 0.7), (-0.7, -0.7)] {
                b.cube(cx + dx * 1.05 - 0.85, top + 0.25,
                       cz + dz * 1.05 - 0.24,
                       cx + dx * 1.05 + 0.85, top + 0.55,
                       cz + dz * 1.05 + 0.24,
                       TX_FOREST, shade(WHITE, 1.15));
            }
            b.cube(cx - 0.42, top + 0.4, cz - 0.42, cx + 0.42,
                   top + 1.05, cz + 0.42, TX_FOREST,
                   shade(WHITE, 1.2));
            for k in 0..3 {
                cube_at(b, vec3(cx + (k as f32 - 1.0) * 0.3,
                                top + 0.05, cz + 0.25),
                        0.22, TX_WOOD,
                        Color::new(0.55, 0.75, 0.35, 1.0));
            }
        }
        _ => {
            // pohon umum: batang + kanopi bertingkat lebih
            // tinggi dari sebelumnya (5,5-7 m)
            let leaf = match biome {
                1 => TX_TEAK_LEAF, 4 => TX_PINE_LEAF,
                _ => TX_MANGO_LEAF,
            };
            let th = 2.7 + v * 1.2;
            b.cube(cx - 0.21, 0.0, cz - 0.21, cx + 0.21, th + 0.7,
                   cz + 0.21, TX_WOOD, WHITE);
            let w1 = 1.3 + (h / 3 % 3) as f32 * 0.18;
            b.cube(cx - w1, th, cz - w1, cx + w1, th + 1.5,
                   cz + w1, leaf, WHITE);
            b.cube(cx - w1 * 0.7, th + 1.5, cz - w1 * 0.7,
                   cx + w1 * 0.7, th + 2.6, cz + w1 * 0.7,
                   leaf, shade(WHITE, 1.12));
            b.cube(cx - 0.45, th + 2.6, cz - 0.45, cx + 0.45,
                   th + 3.4, cz + 0.45, leaf, shade(WHITE, 1.24));
        }
    }
}

// gedung voxel dari data tinggi Fase 2: dinding kotak per meter
// (tekstur berulang per blok seperti Minecraft), fondasi batu,
// pintu/jendela di muka selatan, atap prisma/kubah bertingkat/
// slab kampus, tenda warung. is_shop dari daftar warung cache.
fn building(b: &mut B, bd: &Building, is_shop: bool) {
    let (x0, z0) = (bd.x as f32, bd.y as f32);
    let (x1, z1) = (x0 + bd.w as f32, z0 + bd.h as f32);
    let v = bd.variant as usize;
    let gudang = bd.kind == TK_HOUSE && v >= 10;
    let wall = match bd.kind {
        TK_LANDMARK => TX_WALL_MOSQUE,
        TK_CAMPUS => TX_WALL_CAMPUS,
        _ if gudang => TX_WOOD,
        _ => [TX_WALL_CREAM, TX_WALL_WHITE, TX_WALL_BLUE,
              TX_WALL_GREEN, TX_WALL_BRICK][v % 5],
    };
    let roof_cell = match bd.kind {
        TK_LANDMARK => TX_DOME,
        TK_CAMPUS => [TX_ACCENT_BLUE, TX_ACCENT_TEAL,
                      TX_ACCENT_MAROON][v % 3],
        _ if gudang => TX_ROOF_CORRUGATED,
        _ if v % 8 == 7 => TX_THATCH, // rumah rumbia
        _ => [TX_ROOF_RED, TX_ROOF_BLUE, TX_ROOF_TEAL,
              TX_ROOF_BROWN][v % 4],
    };
    let wh = bd.wall_h;
    // fondasi batu menonjol 0,08 m
    b.cube(x0 - 0.08, 0.0, z0 - 0.08, x1 + 0.08, 0.38, z1 + 0.08,
           TX_STONE, WHITE);
    // dinding: kotak utuh, tekstur direntangkan per sisi; segmen
    // per meter hanya muka selatan (yang dibaca pemain) supaya
    // pola bata/panel berulang seperti blok Minecraft
    b.bx_faces(x0, 0.0, z0, x1, wh, z1,
               [wall, wall, wall, wall, wall, wall], WHITE,
               [true, false, true, true, true]);
    for c in 0..bd.w {
        let sx = x0 + c as f32;
        b.quad([vec3(sx, 0.38, z1 + 0.01), vec3(sx + 1.0, 0.38, z1 + 0.01),
                vec3(sx + 1.0, wh, z1 + 0.01), vec3(sx, wh, z1 + 0.01)],
               wall, shade(WHITE, 0.94));
    }
    // lis trim bawah atap + bayangan kontak halaman
    if bd.kind == TK_HOUSE && !gudang {
        b.quad([vec3(x0 - 0.04, wh - 0.24, z1 + 0.04),
                vec3(x1 + 0.04, wh - 0.24, z1 + 0.04),
                vec3(x1 + 0.04, wh, z1 + 0.04),
                vec3(x0 - 0.04, wh, z1 + 0.04)],
               TX_WOOD, shade(WHITE, 0.94));
        b.contact((x0 + x1) / 2.0, z1 + 0.55,
                  bd.w as f32 / 2.0 + 0.4, 0.75);
        // teras berpilar sebagian rumah: atap miring kecil di
        // atas pintu + dua pilar kayu (siluet rumah desa)
        if hash2(bd.x, bd.y) % 3 != 0 {
            let dcx0 = x0 + bd.w as f32 / 2.0;
            b.quad([vec3(dcx0 - 1.35, 2.28, z1 + 1.0),
                    vec3(dcx0 + 1.35, 2.28, z1 + 1.0),
                    vec3(dcx0 + 1.35, 2.72, z1),
                    vec3(dcx0 - 1.35, 2.72, z1)],
                   roof_cell, shade(WHITE, 0.96));
            for px in [dcx0 - 1.22, dcx0 + 1.08] {
                b.cube(px, 0.0, z1 + 0.82, px + 0.14, 2.3,
                       z1 + 0.96, TX_WOOD, WHITE);
            }
        }
    }
    // pintu selatan tengah (tile pintu = tengah footprint)
    let dcx = x0 + bd.w as f32 / 2.0;
    if gudang {
        b.quad([vec3(dcx - 0.8, 0.0, z1 + 0.03), vec3(dcx + 0.8, 0.0, z1 + 0.03),
                vec3(dcx + 0.8, 2.05, z1 + 0.03), vec3(dcx - 0.8, 2.05, z1 + 0.03)],
               TX_WOOD, Color::new(0.82, 0.78, 0.72, 1.0));
    } else {
        b.quad([vec3(dcx - 0.47, 0.0, z1 + 0.03), vec3(dcx + 0.47, 0.0, z1 + 0.03),
                vec3(dcx + 0.47, 2.0, z1 + 0.03), vec3(dcx - 0.47, 2.0, z1 + 0.03)],
               TX_DOOR, WHITE);
        // undakan batu
        b.cube(dcx - 0.7, 0.0, z1, dcx + 0.7, 0.14, z1 + 0.45,
               TX_STONE, WHITE);
    }
    // jendela muka selatan tiap ~2 m, dua baris gedung dua lantai
    if !gudang {
        let rows: &[f32] = if wh > 5.0 { &[0.78, 0.38] } else { &[0.66] };
        let cols = ((bd.w as f32 / 2.0).round() as i32).max(2);
        for &rf in rows {
            for c in 0..cols {
                let wx = x0 + 0.55 + c as f32 * (bd.w as f32 - 1.1)
                    / (cols - 1).max(1) as f32;
                if rf < 0.5 && (wx - dcx).abs() < 0.95 { continue; }
                let wy = wh * rf;
                b.quad([vec3(wx - 0.44, wy - 0.55, z1 + 0.025),
                        vec3(wx + 0.44, wy - 0.55, z1 + 0.025),
                        vec3(wx + 0.44, wy + 0.55, z1 + 0.025),
                        vec3(wx - 0.44, wy + 0.55, z1 + 0.025)],
                       TX_WINDOW, WHITE);
            }
        }
    }
    // prop halaman depan rumah: gerobak/peti/papan/lampu/pagar
    // deterministik dari koordinat (visual saja, tanpa tabrakan
    // baru: diletakkan di tepi footprint, pintu tetap bebas)
    if bd.kind == TK_HOUSE && !gudang {
        let h = hash2(bd.x * 3 + 7, bd.y * 5 + 11);
        match h % 4 {
            0 => { // gerobak kayu + roda + muatan
                let (gx, gz) = (x0 - 0.4, z1 + 0.55);
                b.cube(gx, 0.42, gz, gx + 1.5, 0.78, gz + 0.85,
                       TX_WOOD, Color::new(0.85, 0.66, 0.45, 1.0));
                for wx in [gx + 0.18, gx + 1.14] {
                    b.cube(wx, 0.0, gz + 0.28, wx + 0.18, 0.42,
                           gz + 0.58, TX_WOOD,
                           Color::new(0.4, 0.3, 0.22, 1.0));
                }
                b.cube(gx + 0.25, 0.78, gz + 0.15, gx + 0.85, 1.12,
                       gz + 0.7, TX_FIELD_GOLD, WHITE);
                b.cube(gx + 0.9, 0.78, gz + 0.15, gx + 1.35, 1.05,
                       gz + 0.7, TX_FIELD_GREEN, WHITE);
            }
            1 => { // peti + karung di samping pintu
                b.cube(x1 - 0.75, 0.0, z1 + 0.12, x1 - 0.1, 0.65,
                       z1 + 0.77, TX_WOOD, WHITE);
                b.cube(x1 - 0.62, 0.65, z1 + 0.2, x1 - 0.2, 1.05,
                       z1 + 0.65, TX_SAND, WHITE);
            }
            2 => { // papan tanda kayu
                let (sx, sz) = (x0 + 0.3, z1 + 0.45);
                b.cube(sx, 0.0, sz, sx + 0.12, 1.25, sz + 0.12,
                       TX_WOOD, WHITE);
                b.cube(sx - 0.42, 0.92, sz - 0.04, sx + 0.54, 1.42,
                       sz + 0.16, TX_WOOD,
                       Color::new(1.05, 0.85, 0.6, 1.0));
            }
            _ => lamp(b, x1 - 0.35, z1 + 0.4),
        }
        // pagar halaman pendek di muka rumah (celah di pintu)
        if h % 3 == 0 {
            let mut fx = x0;
            while fx < x1 - 0.5 {
                if (fx + 0.5 - dcx).abs() > 0.95 {
                    b.cube(fx, 0.0, z1 + 1.15, fx + 0.14, 0.72,
                           z1 + 1.29, TX_WOOD, WHITE);
                    b.cube(fx, 0.48, z1 + 1.18, fx + 1.0, 0.60,
                           z1 + 1.26, TX_WOOD, shade(WHITE, 0.9));
                }
                fx += 1.0;
            }
        }
    }
    // warung: tenda miring garis merah-putih + peti dagangan
    if is_shop {
        b.quad([vec3(dcx - 1.6, 2.15, z1 + 1.05), vec3(dcx + 1.6, 2.15, z1 + 1.05),
                vec3(dcx + 1.6, 2.62, z1), vec3(dcx - 1.6, 2.62, z1)],
               TX_AWNING, WHITE);
        for (ox, oz) in [(1.15, 0.55), (1.15, 1.25), (-1.75, 0.55)] {
            b.cube(dcx + ox, 0.0, z1 + oz, dcx + ox + 0.62, 0.62,
                   z1 + oz + 0.62, TX_WOOD, WHITE);
        }
    }
    match bd.kind {
        TK_LANDMARK => {
            // atap slab + drum + kubah voxel bertingkat + sabit
            b.cube(x0 - 0.25, wh, z0 - 0.25, x1 + 0.25, wh + 0.32,
                   z1 + 0.25, TX_WALL_MOSQUE, WHITE);
            let dome = [WHITE, Color::new(0.55, 1.15, 1.05, 1.0),
                        Color::new(0.45, 0.75, 1.30, 1.0)][v % 3];
            let (cx, cz) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
            let r = (bd.w.min(bd.h) as f32) * 0.30;
            let mut y = wh + 0.32;
            for (i, f) in [1.0f32, 0.78, 0.54, 0.30].iter().enumerate() {
                let rr = r * f;
                let hh = bd.roof_h * [0.30, 0.28, 0.24, 0.18][i];
                b.cube(cx - rr, y, cz - rr, cx + rr, y + hh, cz + rr,
                       TX_DOME, dome);
                y += hh;
            }
            b.cube(cx - 0.09, y, cz - 0.09, cx + 0.09, y + 0.75,
                   cz + 0.09, TX_ACCENT_MAROON,
                   Color::new(1.6, 1.25, 0.35, 1.0)); // finial emas
            // menara sisi varian (kiri/kanan seperti 2D)
            let mx = if v % 2 == 0 { x1 - 0.95 } else { x0 + 0.05 };
            let mh = wh + 3.7;
            b.cube(mx, 0.0, z1 - 0.95, mx + 0.9, mh, z1 - 0.05,
                   TX_WALL_MOSQUE, WHITE);
            for i in 0..3 {
                let f = i as f32;
                b.cube(mx - 0.18 + f * 0.18, mh + f * 0.42,
                       z1 - 1.13 + f * 0.18, mx + 1.08 - f * 0.18,
                       mh + (f + 1.0) * 0.42, z1 + 0.13 - f * 0.18,
                       TX_DOME, dome);
            }
        }
        TK_CAMPUS => {
            // slab atap aksen + band aksen + kolom teras + papan nama
            b.cube(x0 - 0.3, wh, z0 - 0.3, x1 + 0.3, wh + bd.roof_h,
                   z1 + 0.3, roof_cell, WHITE);
            b.quad([vec3(x0, wh - 0.5, z1 + 0.02), vec3(x1, wh - 0.5, z1 + 0.02),
                    vec3(x1, wh, z1 + 0.02), vec3(x0, wh, z1 + 0.02)],
                   roof_cell, shade(WHITE, 0.94));
            let ncols = ((bd.w as f32 / 3.0).round() as i32).max(3);
            for c in 0..=ncols {
                let cxp = x0 + 0.4 + c as f32 * (bd.w as f32 - 0.8)
                    / ncols as f32;
                b.cube(cxp - 0.16, 0.0, z1 + 0.55, cxp + 0.16, wh - 0.5,
                       z1 + 0.87, TX_WALL_WHITE, WHITE);
            }
            b.quad([vec3(dcx - 1.5, wh + 0.02, z1 + 0.32),
                    vec3(dcx + 1.5, wh + 0.02, z1 + 0.32),
                    vec3(dcx + 1.5, wh + bd.roof_h - 0.04, z1 + 0.32),
                    vec3(dcx - 1.5, wh + bd.roof_h - 0.04, z1 + 0.32)],
                   TX_WALL_WHITE, WHITE);
        }
        _ => {
            let shape = if gudang { 0 } else { v / 4 };
            if shape == 2 {
                // atap datar: slab + parapet tipis
                b.cube(x0 - 0.22, wh, z0 - 0.22, x1 + 0.22, wh + 0.30,
                       z1 + 0.22, roof_cell, WHITE);
            } else {
                // prisma pelana/perisai: dua bidang miring + segitiga
                // ujung; perisai bubungan dipendekkan (inset)
                let ov = 0.38;
                let inset = if shape == 1 { bd.w as f32 * 0.20 } else { 0.0 };
                let peak = wh + bd.roof_h;
                let cz = (z0 + z1) / 2.0;
                let (rx0, rx1) = (x0 + inset, x1 - inset);
                // bidang selatan + utara
                b.quad([vec3(x0 - ov, wh, z1 + ov), vec3(x1 + ov, wh, z1 + ov),
                        vec3(rx1, peak, cz), vec3(rx0, peak, cz)],
                       roof_cell, shade(WHITE, 0.96));
                b.quad([vec3(x1 + ov, wh, z0 - ov), vec3(x0 - ov, wh, z0 - ov),
                        vec3(rx0, peak, cz), vec3(rx1, peak, cz)],
                       roof_cell, shade(WHITE, 0.70));
                // ujung barat + timur (segitiga pelana / trapesium perisai)
                if shape == 1 {
                    b.quad([vec3(x0 - ov, wh, z1 + ov), vec3(rx0, peak, cz),
                            vec3(rx0, peak, cz), vec3(x0 - ov, wh, z0 - ov)],
                           roof_cell, shade(WHITE, 0.78));
                    b.quad([vec3(x1 + ov, wh, z0 - ov), vec3(rx1, peak, cz),
                            vec3(rx1, peak, cz), vec3(x1 + ov, wh, z1 + ov)],
                           roof_cell, shade(WHITE, 0.84));
                } else {
                    b.tri([vec3(x0 - ov, wh, z1 + ov), vec3(x0 - ov, wh, z0 - ov),
                           vec3(x0 - ov, peak, cz)], wall, shade(WHITE, 0.80));
                    b.tri([vec3(x1 + ov, wh, z0 - ov), vec3(x1 + ov, wh, z1 + ov),
                           vec3(x1 + ov, peak, cz)], wall, shade(WHITE, 0.86));
                }
                // bubungan
                b.cube(rx0 - 0.1, peak - 0.06, cz - 0.16, rx1 + 0.1,
                       peak + 0.12, cz + 0.16, roof_cell, shade(WHITE, 0.82));
            }
        }
    }
}


// lampu jalan voxel: tiang + kepala bercahaya (prop visual)
fn lamp(b: &mut B, x: f32, z: f32) {
    b.cube(x, 0.0, z, x + 0.14, 2.6, z + 0.14, TX_WOOD,
           Color::new(0.45, 0.36, 0.30, 1.0));
    b.cube(x - 0.16, 2.6, z - 0.16, x + 0.30, 3.0, z + 0.30,
           TX_WINDOW, Color::new(1.9, 1.6, 0.85, 1.0));
    b.cube(x - 0.24, 3.0, z - 0.24, x + 0.38, 3.16, z + 0.38,
           TX_ROOF_BROWN, WHITE);
}
// prop gang desa: lampu/papan arah/sumur kecil jarang di tepi tile
fn prop_path(b: &mut B, tx: i32, ty: i32) {
    let h = hash2(tx * 7 + 3, ty * 11 + 5);
    let (x, z) = (tx as f32, ty as f32);
    match h % 43 {
        0 => lamp(b, x + 0.08, z + 0.08),
        1 => { // papan arah persimpangan
            b.cube(x + 0.44, 0.0, z + 0.44, x + 0.56, 1.5, z + 0.56,
                   TX_WOOD, WHITE);
            b.cube(x + 0.05, 1.12, z + 0.42, x + 0.95, 1.48, z + 0.58,
                   TX_WOOD, Color::new(1.05, 0.85, 0.6, 1.0));
            b.cube(x + 0.2, 0.72, z + 0.42, x + 0.8, 1.02, z + 0.58,
                   TX_WOOD, Color::new(0.9, 0.72, 0.5, 1.0));
        }
        2 => { // sumur kecil tepi gang
            b.cube(x + 0.18, 0.0, z + 0.18, x + 0.82, 0.55, z + 0.82,
                   TX_STONE, WHITE);
            b.cube(x + 0.3, 0.55, z + 0.3, x + 0.7, 0.6, z + 0.7,
                   TX_WATER, Color::new(0.62, 0.88, 1.28, 1.0));
        }
        _ => {}
    }
}
// prop plaza/pasar: lapak tenda + peti (pasar terasa aktif walau
// warga sedang di tempat lain), lampu plaza
fn prop_plaza(b: &mut B, tx: i32, ty: i32) {
    let h = hash2(tx * 13 + 1, ty * 17 + 9);
    let (x, z) = (tx as f32, ty as f32);
    match h % 31 {
        0 => { // lapak pasar: meja + tenda garis + dagangan warna
            b.cube(x - 0.5, 0.0, z + 0.15, x + 1.5, 0.8, z + 0.95,
                   TX_WOOD, Color::new(0.85, 0.66, 0.45, 1.0));
            for px in [x - 0.45, x + 1.32] {
                b.cube(px, 0.0, z + 0.2, px + 0.12, 2.15, z + 0.32,
                       TX_WOOD, WHITE);
            }
            b.quad([vec3(x - 0.7, 2.02, z + 1.15),
                    vec3(x + 1.7, 2.02, z + 1.15),
                    vec3(x + 1.7, 2.42, z - 0.05),
                    vec3(x - 0.7, 2.42, z - 0.05)], TX_AWNING, WHITE);
            for k in 0..3 {
                let gc = [Color::new(1.6, 0.8, 0.45, 1.0),
                          Color::new(0.8, 1.35, 0.6, 1.0),
                          Color::new(1.7, 1.45, 0.6, 1.0)][k];
                cube_at(b, vec3(x - 0.1 + k as f32 * 0.55, 0.98, z + 0.55),
                        0.36, TX_WALL_WHITE, gc);
            }
        }
        1 => lamp(b, x + 0.43, z + 0.43),
        2 => { // peti + bangku plaza
            b.cube(x + 0.15, 0.0, z + 0.3, x + 0.8, 0.62, z + 0.95,
                   TX_WOOD, WHITE);
            b.cube(x - 0.6, 0.32, z + 0.42, x + 0.1, 0.48, z + 0.72,
                   TX_WOOD, Color::new(0.9, 0.72, 0.5, 1.0));
        }
        _ => {}
    }
}

// ---- karakter voxel 3D (pengganti billboard 2D: user "karakter
// bug 2d"). Minecraft-style: kepala/badan/lengan/kaki kotak pixel,
// ayunan jalan, pose serang/skill/block/dash/kerja, senjata voxel
// di tangan (weapon3d). Tinggi orang 1,7 m, kepala besar terbaca
// dari kamera miring (create-game-assets: siluet dulu, detail
// wajah mata/pita/topknot sebagai penanda identitas).
#[derive(Clone, Copy)]
pub(crate) struct PersonStyle {
    pub(crate) skin: Color, pub(crate) hair: Color,
    pub(crate) top: Color, pub(crate) bottom: Color,
    pub(crate) accent: Color, pub(crate) skirt: bool,
    pub(crate) hat: u8, // 0 rambut, 1 peci, 2 topi cap, 3 kerudung, 4 topknot, 5 pita miko
    pub(crate) long_hair: bool,
}
fn col(c: [f32; 3]) -> Color { Color::new(c[0], c[1], c[2], 1.0) }
pub(crate) fn hero_style(hero: usize, outfit: usize) -> PersonStyle {
    let o = OUTFITS[hero.min(1)][outfit.min(OUTFIT_COUNT - 1)];
    PersonStyle {
        skin: Color::new(0.96, 0.76, 0.60, 1.0),
        hair: if hero == 0 { Color::new(0.16, 0.12, 0.20, 1.0) }
              else { Color::new(0.35, 0.16, 0.12, 1.0) },
        top: col(o.top), bottom: col(o.bottom), accent: col(o.accent),
        skirt: hero == 1, hat: if hero == 0 { 4 } else { 5 },
        long_hair: hero == 1,
    }
}
// pakaian warga varian peran/desa: petani hijau-cokelat topi cap,
// nelayan biru, guru kemeja, penjaga masjid putih peci, mahasiswa
// almamater, pedagang celemek; varian menggeser palet + kerudung.
pub(crate) fn npc_style(variant: usize, role: usize) -> PersonStyle {
    npc_style_v(variant, role, 0)
}
// identitas pakaian NPC: peran menentukan keluarga warna, varian
// orang menggeser terang + rok/kerudung, desa asal memberi corak
// warna khas (rotasi kanal) -- orang yang sama di interior, escort,
// dan luar ruangan selalu berpakaian sama; desa berbeda terbaca.
pub(crate) fn npc_style_v(variant: usize, role: usize, node: usize)
    -> PersonStyle {
    let palettes: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
        ([0.35, 0.55, 0.30], [0.45, 0.35, 0.22], [0.85, 0.65, 0.30]),
        ([0.25, 0.45, 0.75], [0.20, 0.28, 0.50], [0.95, 0.80, 0.40]),
        ([0.85, 0.82, 0.75], [0.30, 0.30, 0.38], [0.60, 0.25, 0.30]),
        ([0.95, 0.94, 0.90], [0.35, 0.45, 0.40], [0.20, 0.55, 0.45]),
        ([0.20, 0.35, 0.70], [0.25, 0.28, 0.45], [0.95, 0.85, 0.45]),
        ([0.75, 0.45, 0.25], [0.40, 0.30, 0.22], [0.90, 0.85, 0.70]),
    ];
    let (top, bottom, accent) = palettes[role % 6];
    let shift = [1.0f32, 0.82, 1.18, 0.92, 1.08, 0.75][variant % 6];
    // corak desa: campur kanal warna khas desa ke baju/aksen
    let village = [[0.20f32, 0.45, 0.90], [0.85, 0.45, 0.20],
                   [0.25, 0.70, 0.40], [0.75, 0.30, 0.65],
                   [0.90, 0.75, 0.25], [0.30, 0.65, 0.75],
                   [0.80, 0.30, 0.30], [0.45, 0.55, 0.25]][node % 8];
    let mix = |c: [f32; 3], k: f32| [
        c[0] * (1.0 - k) + village[0] * k,
        c[1] * (1.0 - k) + village[1] * k,
        c[2] * (1.0 - k) + village[2] * k];
    let tint = |c: [f32; 3]| Color::new(c[0] * shift, c[1] * shift,
                                         c[2] * shift, 1.0);
    let (top, accent) = (mix(top, 0.30), mix(accent, 0.45));
    PersonStyle {
        skin: Color::new(0.92, 0.70, 0.54, 1.0),
        hair: Color::new(0.14, 0.11, 0.10, 1.0),
        top: tint(top), bottom: tint(bottom), accent: tint(accent),
        skirt: variant % 3 == 1,
        hat: match role % 6 {
            3 => 1, 0 => 2, _ if variant % 3 == 1 => 3, _ => 0,
        },
        long_hair: variant % 3 == 1,
    }
}
#[derive(Clone, Copy)]
pub(crate) struct PersonPose {
    pub(crate) walk: f32, pub(crate) moving: bool,
    pub(crate) atk: f32, pub(crate) skill: f32,
    pub(crate) guard: bool, pub(crate) dash: bool,
    pub(crate) hurt: f32, pub(crate) work: u8,
    pub(crate) time: f32, pub(crate) talk: bool,
    pub(crate) bow_draw: f32,
}
impl Default for PersonPose {
    fn default() -> Self {
        PersonPose { walk: 0.0, moving: false, atk: -1.0, skill: -1.0,
                     guard: false, dash: false, hurt: 0.0, work: 0,
                     time: 0.0, talk: false, bow_draw: 0.0 }
    }
}
// kotak 8 sudut (atas 4, bawah 4) untuk anggota badan miring
fn box8(b: &mut B, top: [Vec3; 4], bot: [Vec3; 4],
        cell: usize, tint: Color) {
    let sh = |f: f32| shade(tint, f);
    b.quad([top[0], top[1], top[2], top[3]], cell, sh(1.0));
    for i in 0..4 {
        let j = (i + 1) % 4;
        let f = [0.94, 0.80, 0.66, 0.74][i];
        b.quad([bot[i], bot[j], top[j], top[i]], cell, sh(f));
    }
}
// kotak berorientasi hadap: c = pusat bawah, hs/hf setengah lebar
// samping/depan, y0..y1 tinggi
#[allow(clippy::too_many_arguments)]
fn obox(b: &mut B, c: Vec3, side: Vec2, fwd: Vec2, hs: f32,
        hf: f32, y0: f32, y1: f32, cell: usize, tint: Color) {
    let corner = |ss: f32, ff: f32, y: f32| vec3(
        c.x + side.x * ss + fwd.x * ff, y,
        c.z + side.y * ss + fwd.y * ff);
    box8(b,
         [corner(-hs, hf, y1), corner(hs, hf, y1),
          corner(hs, -hf, y1), corner(-hs, -hf, y1)],
         [corner(-hs, hf, y0), corner(hs, hf, y0),
          corner(hs, -hf, y0), corner(-hs, -hf, y0)],
         cell, tint);
}
// anggota badan dari sendi ke ujung (ayunan = ujung bergeser
// depan/belakang), tebal kotak pixel
#[allow(clippy::too_many_arguments)]
fn limb(b: &mut B, joint: Vec3, side: Vec2, fwd: Vec2, ang: f32,
        len: f32, thick: f32, cell: usize, tint: Color) -> Vec3 {
    let end = joint + vec3(fwd.x * ang.sin() * len,
                           -ang.cos() * len,
                           fwd.y * ang.sin() * len);
    let h = thick / 2.0;
    let corner = |c: Vec3, ss: f32, ff: f32| vec3(
        c.x + side.x * ss + fwd.x * ff, c.y,
        c.z + side.y * ss + fwd.y * ff);
    box8(b,
         [corner(joint, -h, h), corner(joint, h, h),
          corner(joint, h, -h), corner(joint, -h, -h)],
         [corner(end, -h, h), corner(end, h, h),
          corner(end, h, -h), corner(end, -h, -h)],
         cell, tint);
    end
}
// gambar satu orang voxel; pos unit game (kaki), dir hadap,
// scale 1 = 1,7 m. alpha <1 untuk afterimage dash/kedip kebal.
#[allow(clippy::too_many_arguments)]
fn voxel_person(bt: &mut B, pos: Vec2, dir: Vec2,
                           style: PersonStyle, pose: PersonPose,
                           scale: f32, alpha: f32) {
    let d = dir.normalize_or_zero();
    let d = if d == Vec2::ZERO { vec2(0.0, 1.0) } else { d };
    let side = vec2(-d.y, d.x);
    let (x, z) = (pos.x / T, pos.y / T);
    let s = scale;
    let a = |c: Color| Color::new(c.r, c.g, c.b, alpha);
    // bayangan blob
    bt.quad([vec3(x - 0.36 * s, 0.03, z + 0.26 * s),
             vec3(x + 0.36 * s, 0.03, z + 0.26 * s),
             vec3(x + 0.36 * s, 0.03, z - 0.26 * s),
             vec3(x - 0.36 * s, 0.03, z - 0.26 * s)],
            TX_GRASS_DARK, Color::new(0.16, 0.30, 0.16, alpha));
    let bob = if pose.moving {
        (pose.walk * 2.0).sin().abs() * 0.055
    } else { (pose.time * 2.4).sin() * 0.018 + 0.018 };
    let lean = if pose.dash { 0.55 } else if pose.hurt > 0.2 { -0.3 }
               else if pose.moving { 0.12 } else { 0.0 };
    let base = vec3(x + d.x * lean * 0.18 * s, bob * s,
                    z + d.y * lean * 0.18 * s);
    let swing = if pose.moving { (pose.walk).sin() * 0.62 }
                else { (pose.time * 1.8).sin() * 0.05 };
    // kaki (rok menutupi pangkal kaki untuk miko/warga perempuan)
    for (sgn, ph) in [(-1.0f32, swing), (1.0, -swing)] {
        let hip = base + vec3(side.x * sgn * 0.13 * s, 0.82 * s - bob * s,
                              side.y * sgn * 0.13 * s);
        let foot = limb(bt, hip, side, d, ph + lean * 0.4,
                        0.80 * s, 0.19 * s, TX_WALL_WHITE,
                        a(style.bottom));
        // sepatu
        obox(bt, foot + vec3(d.x * 0.05 * s, 0.0, d.y * 0.05 * s),
             side, d, 0.11 * s, 0.16 * s, 0.0, 0.10 * s,
             TX_WOOD, a(Color::new(0.30, 0.20, 0.16, 1.0)));
    }
    if style.skirt {
        // rok trapesium: lebar di bawah, sempit di pinggang
        let corner = |ss: f32, ff: f32, y: f32| vec3(
            base.x + side.x * ss + d.x * ff, y,
            base.z + side.y * ss + d.y * ff);
        box8(bt,
             [corner(-0.24 * s, 0.17 * s, 1.02 * s + bob * s),
              corner(0.24 * s, 0.17 * s, 1.02 * s + bob * s),
              corner(0.24 * s, -0.17 * s, 1.02 * s + bob * s),
              corner(-0.24 * s, -0.17 * s, 1.02 * s + bob * s)],
             [corner(-0.38 * s, 0.30 * s, 0.38 * s + bob * s),
              corner(0.38 * s, 0.30 * s, 0.38 * s + bob * s),
              corner(0.38 * s, -0.30 * s, 0.38 * s + bob * s),
              corner(-0.38 * s, -0.30 * s, 0.38 * s + bob * s)],
             TX_WALL_WHITE, a(style.bottom));
    }
    // badan + sabuk aksen; muka depan pola kerah pixel (TX_CLOTH
    // di-tint warna pakaian: kerah V + lipatan terbaca)
    obox(bt, base, side, d, 0.27 * s, 0.17 * s,
         0.80 * s + bob * s, 1.34 * s + bob * s,
         TX_WALL_WHITE, a(style.top));
    {
        let f = |ss: f32, y: f32| vec3(
            base.x + side.x * ss + d.x * 0.185 * s, y,
            base.z + side.y * ss + d.y * 0.185 * s);
        bt.quad([f(-0.27 * s, 0.80 * s + bob * s),
                 f(0.27 * s, 0.80 * s + bob * s),
                 f(0.27 * s, 1.34 * s + bob * s),
                 f(-0.27 * s, 1.34 * s + bob * s)],
                TX_CLOTH, a(style.top));
    }
    obox(bt, base, side, d, 0.29 * s, 0.19 * s,
         0.96 * s + bob * s, 1.08 * s + bob * s,
         TX_WALL_WHITE, a(style.accent));
    // lengan: kiri ayun lawan kaki; kanan pose aksi/kerja
    let work_ang = match pose.work {
        1 => -0.9 + (pose.time * 3.2).sin() * 0.75, // mencangkul
        2 => -1.15,                                 // memegang pancing
        3 => -0.7 + (pose.time * 4.0).sin() * 0.35, // gestur dagang
        4 => -0.85,                                 // memegang buku
        5 => -0.8 + (pose.time * 2.6).sin() * 0.55, // menyapu
        6 => -0.55,                                 // tangan di depan
        7 => -0.35,                                 // kesal
        9 => -2.6 + (pose.time * 6.0).sin() * 0.4,  // melambai
        _ => swing,
    };
    let arm_r = if pose.atk >= 0.0 {
        -2.3 + pose.atk * 3.1 // ayunan serang dari atas ke depan
    } else if pose.skill >= 0.0 {
        -2.9 + pose.skill * 1.2
    } else if pose.guard {
        -1.35
    } else if pose.bow_draw > 0.0 {
        -1.5
    } else if pose.dash {
        0.85
    } else if pose.talk {
        -0.75 + (pose.time * 4.4).sin() * 0.4
    } else { work_ang };
    let arm_l = if pose.guard || pose.bow_draw > 0.0 { -1.35 }
                else if pose.work == 4 || pose.work == 6 { -0.8 }
                else if pose.work == 7 { -0.35 }
                else { -swing };
    for (sgn, ang) in [(-1.0f32, arm_l), (1.0, arm_r)] {
        let sh = base + vec3(side.x * sgn * 0.34 * s,
                             1.30 * s - bob * s,
                             side.y * sgn * 0.34 * s);
        let hand = limb(bt, sh, side, d, ang, 0.62 * s, 0.17 * s,
                        TX_WALL_WHITE, a(style.top));
        cube_at(bt, hand, 0.16 * s, TX_WALL_WHITE, a(style.skin));
    }
    // alat kerja di tangan kanan (cangkul/pancing/buku/sapu)
    if matches!(pose.work, 1 | 2 | 4 | 5) && pose.atk < 0.0 {
        let hand = base + vec3(side.x * 0.34 * s + d.x * 0.42 * s,
                               0.95 * s + bob * s,
                               side.y * 0.34 * s + d.y * 0.42 * s);
        match pose.work {
            4 => obox(bt, hand, side, d, 0.20 * s, 0.05 * s,
                      hand.y - 0.14 * s, hand.y + 0.16 * s,
                      TX_WALL_WHITE, a(style.accent)),
            2 => beam_cubes(bt, hand,
                            hand + vec3(d.x * 1.15 * s, 0.55 * s,
                                        d.y * 1.15 * s),
                            0.045 * s, TX_WOOD,
                            a(Color::new(0.55, 0.40, 0.26, 1.0))),
            _ => beam_cubes(bt, hand + vec3(0.0, 0.35 * s, 0.0),
                            hand + vec3(d.x * 0.55 * s, -0.85 * s,
                                        d.y * 0.55 * s),
                            0.06 * s, TX_WOOD,
                            a(Color::new(0.60, 0.45, 0.30, 1.0))),
        }
    }
    // kepala + wajah + rambut/topi identitas
    let head_c = base + vec3(d.x * lean * 0.12 * s, 0.0,
                             d.y * lean * 0.12 * s);
    obox(bt, head_c, side, d, 0.23 * s, 0.21 * s,
         1.34 * s + bob * s, 1.74 * s + bob * s,
         TX_WALL_WHITE, a(style.skin));
    // wajah pixel utuh di muka depan (mata/alis/blush/mulut
    // cluster TX_FACE): identitas anime terbaca di zoom HP,
    // menggantikan kubus mata polos
    {
        let f = |ss: f32, y: f32| vec3(
            head_c.x + side.x * ss + d.x * 0.225 * s, y,
            head_c.z + side.y * ss + d.y * 0.225 * s);
        bt.quad([f(-0.23 * s, 1.34 * s + bob * s),
                 f(0.23 * s, 1.34 * s + bob * s),
                 f(0.23 * s, 1.74 * s + bob * s),
                 f(-0.23 * s, 1.74 * s + bob * s)],
                TX_FACE, a(WHITE));
    }
    // rambut atas + belakang
    obox(bt, head_c, side, d, 0.25 * s, 0.23 * s,
         1.64 * s + bob * s, 1.80 * s + bob * s,
         TX_WALL_WHITE, a(style.hair));
    let back = head_c - vec3(d.x * 0.16 * s, 0.0, d.y * 0.16 * s);
    obox(bt, back, side, d, 0.24 * s, 0.09 * s,
         if style.long_hair { 0.95 * s } else { 1.38 * s } + bob * s,
         1.72 * s + bob * s, TX_WALL_WHITE, a(style.hair));
    match style.hat {
        1 => obox(bt, head_c, side, d, 0.24 * s, 0.22 * s,
                  1.72 * s + bob * s, 1.88 * s + bob * s,
                  TX_WALL_WHITE, a(Color::new(0.12, 0.12, 0.16, 1.0))),
        2 => { // topi cap petani + lidah depan
            obox(bt, head_c, side, d, 0.26 * s, 0.24 * s,
                 1.70 * s + bob * s, 1.84 * s + bob * s,
                 TX_WALL_WHITE, a(style.accent));
            let brim = head_c + vec3(d.x * 0.30 * s, 0.0, d.y * 0.30 * s);
            obox(bt, brim, side, d, 0.20 * s, 0.14 * s,
                 1.66 * s + bob * s, 1.72 * s + bob * s,
                 TX_WALL_WHITE, a(style.accent));
        }
        3 => { // kerudung: selubung kepala + bahu warna aksen
            obox(bt, head_c, side, d, 0.27 * s, 0.25 * s,
                 1.30 * s + bob * s, 1.84 * s + bob * s,
                 TX_WALL_WHITE, a(style.accent));
            // wajah tetap terlihat: bidang kulit muka depan
            let face = head_c + vec3(d.x * 0.24 * s, 0.0, d.y * 0.24 * s);
            obox(bt, face, side, d, 0.17 * s, 0.04 * s,
                 1.40 * s + bob * s, 1.68 * s + bob * s,
                 TX_WALL_WHITE, a(style.skin));
            for sgn in [-1.0f32, 1.0] {
                let eye = head_c + vec3(
                    side.x * sgn * 0.09 * s + d.x * 0.29 * s,
                    1.57 * s + bob * s,
                    side.y * sgn * 0.09 * s + d.y * 0.29 * s);
                cube_at(bt, eye, 0.05 * s, TX_ROCK,
                        a(Color::new(0.08, 0.07, 0.10, 1.0)));
            }
        }
        4 => cube_at(bt, head_c + vec3(0.0, 1.83 * s, 0.0),
                     0.13 * s, TX_WALL_WHITE, a(style.hair)), // topknot samurai
        5 => { // pita miko merah besar
            for sgn in [-1.0f32, 1.0] {
                let bow = head_c + vec3(side.x * sgn * 0.20 * s,
                                        1.82 * s,
                                        side.y * sgn * 0.20 * s);
                cube_at(bt, bow, 0.17 * s, TX_WALL_WHITE,
                        a(Color::new(0.85, 0.20, 0.28, 1.0)));
            }
        }
        _ => {}
    }
}
// mesh orang voxel murni untuk tes (tanpa GPU)
#[cfg(test)]
pub(crate) fn person_mesh() -> MeshData {
    let mut b = B::new();
    voxel_person(&mut b, vec2(0.0, 0.0), vec2(0.0, 1.0),
                 hero_style(0, 0),
                 PersonPose { time: 1.0, ..Default::default() },
                 1.0, 1.0);
    MeshData { vertices: b.v, indices: b.i }
}

// bangun mesh satu chunk dari grid PCG (murni: dites tanpa GPU).
// edits = lubang galian; shops = warung (tenda). Bangunan dibangun
// chunk pemilik tile asal supaya tidak dobel; radius gambar 1
// chunk menutup bangunan lebar yang menyeberang batas chunk.
pub(crate) fn build_chunk(w: &PcgWorld, edits: &HashSet<(i32, i32)>,
                          shops: &[Building], cx: i32, cy: i32) -> MeshData {
    let mut b = B::new();
    let (ox, oy) = (cx * CHUNK, cy * CHUNK);
    for ty in oy..oy + CHUNK {
        for tx in ox..ox + CHUNK {
            let kind = w.tile(tx, ty);
            let biome = w.biome_at(tx, ty);
            let (gcell, gtint) = ground_cell(biome, tx, ty);
            let dug = edits.contains(&(tx, ty));
            match kind {
                TK_WATER => {
                    b.top(tx, ty, -0.28, TX_WATER,
                          Color::new(0.62, 0.88, 1.28, 1.0));
                    // kilau air voxel jarang: permukaan terbaca air,
                    // bukan bidang biru datar seperti langit
                    if hash2(tx, ty) % 13 == 0 {
                        let (x, z) = (tx as f32 + 0.25, ty as f32 + 0.4);
                        b.cube(x, -0.24, z, x + 0.5, -0.18, z + 0.14,
                               TX_WALL_WHITE,
                               Color::new(1.5, 1.8, 2.1, 1.0));
                    }
                    // tepi pasir + dinding tanah di sisi darat
                    for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                        if w.tile(tx + dx, ty + dy) != TK_WATER {
                            let (x, z) = (tx as f32, ty as f32);
                            let p = match (dx, dy) {
                                (0, -1) => [vec3(x, -0.28, z), vec3(x + 1.0, -0.28, z),
                                            vec3(x + 1.0, 0.0, z), vec3(x, 0.0, z)],
                                (0, 1) => [vec3(x + 1.0, -0.28, z + 1.0), vec3(x, -0.28, z + 1.0),
                                           vec3(x, 0.0, z + 1.0), vec3(x + 1.0, 0.0, z + 1.0)],
                                (-1, 0) => [vec3(x, -0.28, z + 1.0), vec3(x, -0.28, z),
                                            vec3(x, 0.0, z), vec3(x, 0.0, z + 1.0)],
                                _ => [vec3(x + 1.0, -0.28, z), vec3(x + 1.0, -0.28, z + 1.0),
                                      vec3(x + 1.0, 0.0, z + 1.0), vec3(x + 1.0, 0.0, z)],
                            };
                            b.quad(p, TX_SAND, shade(WHITE, 0.88));
                        }
                    }
                }
                TK_ROAD => {
                    // jalan di atas air tetangga dua sisi = jembatan
                    // dek kayu terangkat (level-design: penyeberangan
                    // terbaca dari kamera miring)
                    let bridge = (w.tile(tx, ty - 1) == TK_WATER
                        && w.tile(tx, ty + 1) == TK_WATER)
                        || (w.tile(tx - 1, ty) == TK_WATER
                            && w.tile(tx + 1, ty) == TK_WATER);
                    if bridge {
                        b.cube(tx as f32, -0.05, ty as f32,
                               tx as f32 + 1.0, 0.16, ty as f32 + 1.0,
                               TX_WOOD, WHITE);
                    } else {
                        b.top(tx, ty, 0.02, TX_ASPHALT, WHITE);
                        // lampu jalan tepi aspal (prop visual saja)
                        if hash2(tx, ty) % 47 == 0 {
                            lamp(&mut b, tx as f32 + 0.15, ty as f32 + 0.15);
                        }
                    }
                }
                TK_PATH => {
                    b.top(tx, ty, 0.015, TX_DIRT, WHITE);
                    prop_path(&mut b, tx, ty);
                }
                TK_PLAZA => {
                    b.top(tx, ty, 0.02, TX_PLAZA,
                        if ((tx >> 2) + (ty >> 2)) % 2 == 0 { WHITE }
                        else { shade(WHITE, 0.92) });
                    prop_plaza(&mut b, tx, ty);
                }
                TK_FIELD => {
                    let gold = hash2(tx, ty) % 3 == 0;
                    b.top(tx, ty, 0.04,
                          if gold { TX_FIELD_GOLD } else { TX_FIELD_GREEN },
                          WHITE);
                    // rumpun padi sprite silang: sawah hidup,
                    // 8 vertex menggantikan kubus 20
                    let h = hash2(tx, ty);
                    if h % 3 != 0 {
                        b.cross(tx as f32 + 0.5, 0.04,
                                ty as f32 + 0.5, 0.85, 0.62,
                                TX_CROP,
                                if gold { shade(WHITE, 1.1) }
                                else { WHITE });
                    }
                }
                TK_ROCK => {
                    // gunung voxel pixel: blok tebing berstrata,
                    // tinggi dari massa punggungan (rock_height),
                    // sisi menempel batu sama/lebih tinggi di-cull
                    let hgt = rock_height(w, tx, ty);
                    let side = |dx: i32, dy: i32| {
                        w.tile(tx + dx, ty + dy) != TK_ROCK
                            || rock_height(w, tx + dx, ty + dy)
                                < hgt - 0.01
                    };
                    let mist = if biome == 3 {
                        Color::new(1.14, 1.18, 1.24, 1.0)
                    } else { WHITE };
                    b.bx_faces(tx as f32, -0.2, ty as f32,
                               tx as f32 + 1.0, hgt, ty as f32 + 1.0,
                               [TX_ROCK, TX_CLIFF, TX_CLIFF,
                                TX_CLIFF, TX_CLIFF, TX_CLIFF],
                               mist,
                               [true, side(0, 1), side(0, -1),
                                side(1, 0), side(-1, 0)]);
                    // air terjun: muka selatan tebing berbatasan
                    // air -> kolom garis air + buih di kaki
                    if w.tile(tx, ty + 1) == TK_WATER && hgt > 1.6 {
                        let (x, z) = (tx as f32, ty as f32 + 1.0);
                        b.quad([vec3(x + 0.14, -0.2, z + 0.03),
                                vec3(x + 0.86, -0.2, z + 0.03),
                                vec3(x + 0.86, hgt - 0.25, z + 0.03),
                                vec3(x + 0.14, hgt - 0.25, z + 0.03)],
                               TX_FALLS, WHITE);
                        b.cube(x + 0.1, -0.26, z + 0.05, x + 0.9,
                               -0.1, z + 0.55, TX_WALL_WHITE,
                               Color::new(1.35, 1.55, 1.7, 1.0));
                    }
                    // pinus/rumput di bahu gunung rendah jarang
                    if hgt < 2.4 && hash2(tx, ty) % 6 == 0 {
                        b.cross(tx as f32 + 0.5, hgt,
                                ty as f32 + 0.5, 0.8, 0.7,
                                TX_TUFT, WHITE);
                    }
                }
                TK_TREE => {
                    b.top(tx, ty, 0.0, gcell, gtint);
                    tree(&mut b, w, tx, ty);
                }
                TK_FENCE => {
                    b.top(tx, ty, 0.0, gcell, gtint);
                    let (x, z) = (tx as f32, ty as f32);
                    b.cube(x + 0.42, 0.0, z + 0.42, x + 0.58, 0.85,
                           z + 0.58, TX_WOOD, WHITE);
                    b.cube(x, 0.55, z + 0.44, x + 1.0, 0.68, z + 0.56,
                           TX_WOOD, shade(WHITE, 0.9));
                    b.cube(x, 0.25, z + 0.44, x + 1.0, 0.36, z + 0.56,
                           TX_WOOD, shade(WHITE, 0.85));
                }
                TK_WELL => {
                    b.top(tx, ty, 0.0, TX_PLAZA, WHITE);
                    let (x, z) = (tx as f32, ty as f32);
                    b.cube(x + 0.12, 0.0, z + 0.12, x + 0.88, 0.62,
                           z + 0.88, TX_STONE, WHITE);
                    b.cube(x + 0.24, 0.62, z + 0.24, x + 0.76, 0.68,
                           z + 0.76, TX_WATER, WHITE);
                    b.cube(x + 0.08, 0.0, z + 0.42, x + 0.2, 1.7,
                           z + 0.58, TX_WOOD, WHITE);
                    b.cube(x + 0.8, 0.0, z + 0.42, x + 0.92, 1.7,
                           z + 0.58, TX_WOOD, WHITE);
                    b.cube(x - 0.05, 1.7, z + 0.2, x + 1.05, 1.88,
                           z + 0.8, TX_ROOF_BROWN, WHITE);
                }
                TK_HOUSE | TK_LANDMARK | TK_CAMPUS => {
                    // tertutup fondasi/dinding bangunan: quad
                    // tanah di sini tidak pernah terlihat
                }
                _ => {
                    if dug {
                        b.top(tx, ty, -0.34, TX_DIRT,
                              Color::new(0.45, 0.36, 0.28, 1.0));
                    } else {
                        b.top(tx, ty, 0.0, gcell, gtint);
                        edge_strips(&mut b, w, tx, ty);
                        // scatter pixel padat bervariasi (sprite
                        // silang 8 vertex): rumpun, semak, bunga,
                        // batu kecil -- padang tidak hampa
                        let h = hash2(tx, ty);
                        let (cx, cz) = (tx as f32 + 0.5
                            + ((h >> 8) % 5) as f32 * 0.09 - 0.18,
                            ty as f32 + 0.5
                            + ((h >> 12) % 5) as f32 * 0.09 - 0.18);
                        match h % 23 {
                            0..=4 => b.cross(cx, 0.0, cz, 0.8, 0.55,
                                             TX_TUFT, WHITE),
                            5 => b.cross(cx, 0.0, cz, 1.05, 0.8,
                                         TX_BUSH, WHITE),
                            6 => b.cross(cx, 0.0, cz, 0.55, 0.6,
                                         TX_FLOWER, WHITE),
                            7 => b.cube(cx - 0.22, 0.0, cz - 0.2,
                                        cx + 0.24, 0.34, cz + 0.22,
                                        TX_ROCK, WHITE),
                            8 if biome == 1 => b.cross(
                                cx, 0.0, cz, 1.3, 1.1,
                                TX_BAMBOO_LEAF, shade(WHITE, 0.92)),
                            _ => {}
                        }
                    }
                }
            }
        }
    }
    for bd in &w.buildings {
        if bd.x.div_euclid(CHUNK) == cx && bd.y.div_euclid(CHUNK) == cy {
            building(&mut b, bd, shops.contains(bd));
        }
    }
    MeshData { vertices: b.v, indices: b.i }
}

// ---- cache chunk + material fog ----
pub(crate) struct Render3d {
    chunks: HashMap<(i32, i32), (u64, Mesh)>,
    // buffer entitas dipakai ulang antar-frame (performance:
    // alokasi Vec builder per frame = GC-spike versi Rust;
    // kapasitas tumbuh sekali lalu stabil)
    scratch_bt: B,
    // mesh ruangan interior di-cache per bangunan: ruangan
    // statis selama di dalam, bangun ulang tiap frame mubazir
    room: Option<((u64, i32, i32, i32, i32, u8, bool), Mesh)>,
    seed: u64,
    material: Option<Material>,
    pub(crate) last_chunks: usize,
    pub(crate) last_verts: usize,
    pub(crate) build_ms: f32,
}

impl Render3d {
    pub(crate) fn new() -> Render3d {
        Render3d { chunks: HashMap::new(), scratch_bt: B::new(), room: None, seed: u64::MAX,
                   material: None, last_chunks: 0, last_verts: 0,
                   build_ms: 0.0 }
    }
    fn material(&mut self) -> Option<Material> {
        if self.material.is_none() {
            // fog linear + alpha-test billboard; gagal compile =
            // None dan renderer jatuh ke pipeline bawaan tanpa fog
            // (tidak boleh crash startup seperti layar hitam lama)
            let shader = ShaderSource::Glsl {
                vertex: VERT, fragment: FRAG,
            };
            let params = MaterialParams {
                pipeline_params: PipelineParams {
                    cull_face: CullFace::Nothing,
                    depth_test: Comparison::LessOrEqual,
                    depth_write: true,
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::OneMinusValue(
                            BlendValue::SourceAlpha))),
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("cam_pos", UniformType::Float3),
                    UniformDesc::new("fog_color", UniformType::Float3),
                    UniformDesc::new("fog_range", UniformType::Float2),
                ],
                textures: vec![],
            };
            self.material = load_material(shader, params).ok();
        }
        self.material.clone()
    }
}

// PENTING: atribut color0 macroquad adalah Byte4 TIDAK
// ternormalisasi (0..255); shader bawaan macroquad membaginya
// dengan 255. Tanpa pembagian itu semua geometri 3D jadi putih
// di HP (bug screenshot 2026-12-12). Fog dihitung per-vertex:
// varying vec3 posisi dunia di mediump Mali kehilangan presisi
// di koordinat ~500 m, faktor fog skalar aman diinterpolasi.
pub(crate) const VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying vec2 uv;
varying vec4 col;
varying float fog_f;
uniform mat4 Model;
uniform mat4 Projection;
uniform vec3 cam_pos;
uniform vec2 fog_range;
void main() {
    uv = texcoord;
    col = color0 / 255.0;
    vec4 wp = Model * vec4(position, 1.0);
    float d = distance(wp.xyz, cam_pos);
    fog_f = clamp((d - fog_range.x) / (fog_range.y - fog_range.x),
                  0.0, 1.0);
    gl_Position = Projection * wp;
}
"#;

pub(crate) const FRAG: &str = r#"#version 100
precision mediump float;
varying vec2 uv;
varying vec4 col;
varying float fog_f;
uniform sampler2D Texture;
uniform vec3 fog_color;
void main() {
    vec4 c = texture2D(Texture, uv) * col;
    if (c.a < 0.45) discard;
    gl_FragColor = vec4(mix(c.rgb, fog_color, fog_f * fog_f), c.a);
}
"#;

// sidik jari lubang galian di chunk: rebuild hanya chunk yang
// berubah saat menggali (edits <= 512, murah dihitung per frame)
fn edits_fp(edits: &HashSet<(i32, i32)>, cx: i32, cy: i32) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &(tx, ty) in edits {
        if tx.div_euclid(CHUNK) == cx && ty.div_euclid(CHUNK) == cy {
            h ^= ((tx as i64) << 32 | (ty as u32) as i64) as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

// ---- Fase 4: efek tempur + senjata voxel (game-feel: feedback
// berlapis di event yang sama, timing simulasi tidak berubah;
// create-game-assets: kubus pixel satu atlas, siluet terbaca dari
// kamera miring). Semua efek digabung ke mesh entitas yang sama,
// jadi draw call dunia tetap 11 (9 chunk + kubus + billboard).
fn rot2(d: Vec2, a: f32) -> Vec2 {
    let (s, c) = (a.sin(), a.cos());
    vec2(d.x * c - d.y * s, d.x * s + d.y * c)
}
fn cube_at(b: &mut B, c: Vec3, s: f32, cell: usize, tint: Color) {
    b.cube(c.x - s / 2.0, c.y - s / 2.0, c.z - s / 2.0,
           c.x + s / 2.0, c.y + s / 2.0, c.z + s / 2.0, cell, tint);
}
// garis voxel: kubus kecil sepanjang segmen (gaya Minecraft,
// terbaca dari segala sudut kamera miring tanpa billboard strip)
fn beam_cubes(b: &mut B, p0: Vec3, p1: Vec3, thick: f32,
              cell: usize, tint: Color) {
    let d = p1 - p0;
    let n = ((d.length() / (thick * 0.85)).ceil() as i32).clamp(1, 72);
    for i in 0..=n {
        cube_at(b, p0 + d * (i as f32 / n as f32), thick, cell, tint);
    }
}
// busur kubus di bidang tanah setinggi y (slash/block/cue/ring)
fn arc_cubes(b: &mut B, center: Vec2, y: f32, radius: f32,
             base_ang: f32, half: f32, thick: f32, cell: usize,
             tint: Color, segs: i32) {
    let c = vec2(center.x / T, center.y / T);
    for i in 0..=segs {
        let a = base_ang - half + 2.0 * half * i as f32 / segs as f32;
        cube_at(b, vec3(c.x + a.cos() * radius, y, c.y + a.sin() * radius),
                thick, cell, tint);
    }
}
fn ring_cubes(b: &mut B, center: Vec2, y: f32, radius: f32,
              thick: f32, cell: usize, tint: Color) {
    arc_cubes(b, center, y, radius, 0.0, std::f32::consts::PI,
              thick, cell, tint, 28);
}
// tanda "!" voxel di atas kepala (alert/cue parry/penghuni)
fn bang_cubes(b: &mut B, x: f32, z: f32, base_y: f32, s: f32, tint: Color) {
    b.cube(x - 0.09 * s, base_y + 0.27 * s, z - 0.09 * s,
           x + 0.09 * s, base_y + 0.87 * s, z + 0.09 * s,
           TX_ACCENT_MAROON, tint);
    b.cube(x - 0.09 * s, base_y, z - 0.09 * s,
           x + 0.09 * s, base_y + 0.18 * s, z + 0.09 * s,
           TX_ACCENT_MAROON, tint);
}

// senjata terlihat di tangan orang voxel: katana 0,85 m, tombak
// 1,9 m, busur + anak panah saat menarik, tongkat + orb sihir.
// atk/skill = progres 0..1 atau -1 (pose sama seperti draw_hero
// 2D); bow_draw = lama menarik tali (detik, penuh 0,55).
#[allow(clippy::too_many_arguments)]
fn weapon3d(bt: &mut B, pos: Vec2, dir: Vec2, weapon: usize,
            atk: f32, skill: f32, guard: bool, bow_draw: f32,
            time: f32) {
    let d = dir.normalize_or_zero();
    let d = if d == Vec2::ZERO { vec2(0.0, 1.0) } else { d };
    let side = vec2(-d.y, d.x);
    let hand = vec3(pos.x / T + side.x * 0.34 + d.x * 0.16, 1.02,
                    pos.y / T + side.y * 0.34 + d.y * 0.16);
    let steel = Color::new(1.35, 1.42, 1.55, 1.0);
    let dark = Color::new(0.35, 0.24, 0.30, 1.0);
    match weapon {
        0 => { // katana: ayunan busur / spin skill / guard tegak
            let ang = if skill >= 0.0 {
                -skill * std::f32::consts::TAU
            } else if atk >= 0.0 {
                -1.55 + 3.1 * atk
            } else if guard { -0.45 }
            else { 0.55 + (time * 2.4).sin() * 0.05 };
            let bd = rot2(d, ang);
            let lift = if atk >= 0.0 || skill >= 0.0 { 0.10 } else { -0.30 };
            let tip = hand + vec3(bd.x * 0.85, lift, bd.y * 0.85);
            beam_cubes(bt, hand - vec3(bd.x * 0.17, 0.0, bd.y * 0.17),
                       hand, 0.09, TX_WOOD, dark);
            cube_at(bt, hand, 0.15, TX_ACCENT_MAROON,
                    Color::new(1.5, 1.15, 0.45, 1.0)); // tsuba emas
            beam_cubes(bt, hand, tip, 0.085, TX_WALL_WHITE, steel);
        }
        1 => { // tombak: poros panjang, tusukan memanjang ke depan
            let ext = if skill >= 0.0 { 1.1 }
                else if atk >= 0.0 { (atk * std::f32::consts::PI).sin() * 1.5 }
                else { 0.0 };
            let back = hand - vec3(d.x * (0.78 - ext * 0.25), 0.18,
                                   d.y * (0.78 - ext * 0.25));
            let tip = hand + vec3(d.x * (1.12 + ext), 0.10, d.y * (1.12 + ext));
            beam_cubes(bt, back, tip, 0.085, TX_WOOD,
                       Color::new(0.95, 0.72, 0.48, 1.0));
            cube_at(bt, tip, 0.16, TX_WALL_WHITE, steel);
            cube_at(bt, tip + vec3(d.x * 0.14, 0.01, d.y * 0.14),
                    0.10, TX_WALL_WHITE, steel);
        }
        2 => { // busur vertikal + tali + anak panah saat menarik
            let pull = (bow_draw / 0.55).clamp(0.0, 1.0) * 0.34;
            let c = hand + vec3(d.x * 0.30, 0.05, d.y * 0.30);
            let mut prev: Option<Vec3> = None;
            let mut ends = [Vec3::ZERO; 2];
            for i in 0..=8 {
                let a = -1.22 + 2.44 * i as f32 / 8.0;
                let p = c + vec3(d.x * a.cos() * 0.24,
                                 a.sin() * 0.58, d.y * a.cos() * 0.24);
                if i == 0 { ends[0] = p; }
                if i == 8 { ends[1] = p; }
                if let Some(q) = prev {
                    beam_cubes(bt, q, p, 0.075, TX_WOOD,
                               Color::new(0.80, 0.55, 0.32, 1.0));
                }
                prev = Some(p);
            }
            let nock = c - vec3(d.x * (0.10 + pull), 0.0, d.y * (0.10 + pull));
            beam_cubes(bt, ends[0], nock, 0.035, TX_WALL_WHITE, WHITE);
            beam_cubes(bt, nock, ends[1], 0.035, TX_WALL_WHITE, WHITE);
            if bow_draw > 0.0 || atk >= 0.0 {
                let tip = c + vec3(d.x * 0.78, 0.0, d.y * 0.78);
                beam_cubes(bt, nock, tip, 0.05, TX_WOOD,
                           Color::new(1.1, 0.85, 0.55, 1.0));
                cube_at(bt, tip, 0.11, TX_WALL_WHITE, steel);
                cube_at(bt, nock, 0.13, TX_ACCENT_MAROON,
                        Color::new(1.6, 0.45, 0.45, 1.0)); // bulu panah
            }
        }
        _ => { // tongkat + orb sihir berdenyut di ujung
            let top = hand + vec3(d.x * 0.10, 0.68, d.y * 0.10);
            beam_cubes(bt, hand - vec3(0.0, 0.72, 0.0), top, 0.085,
                       TX_WOOD, Color::new(0.75, 0.52, 0.34, 1.0));
            let pulse = 1.0 + (time * 5.0).sin() * 0.14
                + if skill >= 0.0 { 0.55 } else if atk >= 0.0 { 0.30 } else { 0.0 };
            cube_at(bt, top + vec3(0.0, 0.16, 0.0), 0.27 * pulse,
                    TX_ACCENT_MAROON, Color::new(1.45, 0.75, 2.1, 1.0));
            cube_at(bt, top + vec3(0.0, 0.16, 0.0), 0.14 * pulse,
                    TX_WALL_WHITE, Color::new(1.8, 1.6, 2.2, 1.0));
            if skill >= 0.0 { // cincin orb saat petir dipanggil
                ring_cubes(bt, pos, 1.85, 0.55, 0.08, TX_ACCENT_TEAL,
                           Color::new(1.2, 1.7, 2.2, 1.0));
            }
        }
    }
}

// mesh senjata murni untuk tes (tanpa GPU)
#[cfg(test)]
pub(crate) fn weapon_mesh(weapon: usize) -> MeshData {
    let mut b = B::new();
    weapon3d(&mut b, vec2(0.0, 0.0), vec2(1.0, 0.0), weapon,
             0.5, -1.0, false, 0.55, 0.0);
    MeshData { vertices: b.v, indices: b.i }
}
// mesh busur slash murni untuk tes
#[cfg(test)]
pub(crate) fn slash_mesh() -> MeshData {
    let mut b = B::new();
    arc_cubes(&mut b, vec2(0.0, 0.0), 1.0, 2.0, 0.0, 1.3, 0.16,
              TX_ACCENT_TEAL, WHITE, 14);
    MeshData { vertices: b.v, indices: b.i }
}

// proyeksi titik dunia -> layar untuk label (game-ui-ux: label
// nama/Q/callout tetap teks 2D tajam di atas render 3D)
pub(crate) fn project_point(cam: Vec3, target: Vec3, p: Vec3,
                            w: f32, h: f32) -> Option<Vec2> {
    let fwd = (target - cam).normalize_or_zero();
    let right = fwd.cross(vec3(0.0, 1.0, 0.0)).normalize_or_zero();
    let up = right.cross(fwd);
    let d = p - cam;
    let z = d.dot(fwd);
    if z < 0.5 { return None; }
    let tan = (48.0_f32.to_radians() / 2.0).tan();
    let nx = d.dot(right) / (z * tan * (w / h.max(1.0)));
    let ny = d.dot(up) / (z * tan);
    if !(-1.15..=1.15).contains(&nx) || !(-1.15..=1.15).contains(&ny) {
        return None;
    }
    Some(vec2((nx * 0.5 + 0.5) * w, (0.5 - ny * 0.5) * h))
}
fn label_at(cam: Vec3, target: Vec3, p: Vec3, text: &str,
            size: f32, fg: Color, bg: Color) {
    let Some(s) = project_point(cam, target, p,
                                screen_width(), screen_height())
    else { return };
    let tw = measure_text(text, None, size as u16, 1.0).width;
    draw_rectangle(s.x - tw / 2.0 - 7.0, s.y - size * 0.95,
                   tw + 14.0, size * 1.28, bg);
    draw_text(text, s.x - tw / 2.0, s.y, size, fg);
}

// mesh interior voxel murni (Fase 5): lantai kayu, dinding utara
// penuh berjendela, sisi setengah, selatan rendah cutaway supaya
// kamera miring melihat ke dalam (level-design: tidak ada
// soft-lock visual), perabot rak buku, meja warung, keset keluar.
pub(crate) fn interior_mesh(interior: &Interior, shop: bool) -> MeshData {
    let mut b = B::new();
    let (w, h) = (interior.w, interior.h);
    let wall = match interior.building.kind {
        TK_LANDMARK => TX_WALL_MOSQUE,
        TK_CAMPUS => TX_WALL_CAMPUS,
        _ => TX_WALL_CREAM,
    };
    for ty in 0..h {
        for tx in 0..w {
            let (x, z) = (tx as f32, ty as f32);
            match interior.tile(tx, ty) {
                IN_WALL => {
                    let hh = if ty == 0 { 2.6 }
                        else if ty == h - 1 { 0.85 } else { 1.7 };
                    b.cube(x, 0.0, z, x + 1.0, hh, z + 1.0, wall, WHITE);
                    if ty == 0 && tx % 3 == 1 { // jendela dinding utara
                        b.quad([vec3(x + 0.22, 1.25, z + 1.02),
                                vec3(x + 0.78, 1.25, z + 1.02),
                                vec3(x + 0.78, 2.15, z + 1.02),
                                vec3(x + 0.22, 2.15, z + 1.02)],
                               TX_WINDOW, WHITE);
                    }
                }
                IN_PROP => {
                    b.top(tx, ty, 0.0, TX_WOOD, shade(WHITE, 1.12));
                    b.cube(x + 0.08, 0.0, z + 0.08, x + 0.92, 1.55,
                           z + 0.92, TX_WOOD,
                           Color::new(0.72, 0.52, 0.34, 1.0));
                    for k in 0..3 { // punggung buku warna-warni
                        let bc = [Color::new(1.5, 0.5, 0.45, 1.0),
                                  Color::new(0.45, 0.75, 1.5, 1.0),
                                  Color::new(0.5, 1.2, 0.6, 1.0)][k];
                        b.cube(x + 0.16 + k as f32 * 0.24, 0.35,
                               z + 0.86, x + 0.34 + k as f32 * 0.24,
                               1.35, z + 0.97, TX_WALL_WHITE, bc);
                    }
                }
                IN_MAT => {
                    b.top(tx, ty, 0.03, TX_ACCENT_MAROON,
                          Color::new(1.25, 0.45, 0.48, 1.0));
                }
                _ => {
                    let tint = if (tx + ty) % 2 == 0 { WHITE }
                        else { shade(WHITE, 0.90) };
                    b.top(tx, ty, 0.0, TX_WOOD, tint);
                }
            }
        }
    }
    // karpet tengah + tiang pintu selatan di kolom keset
    let (cx, cz) = (w as f32 / 2.0, h as f32 / 2.0);
    b.quad([vec3(cx - w as f32 * 0.22, 0.02, cz + h as f32 * 0.20),
            vec3(cx + w as f32 * 0.22, 0.02, cz + h as f32 * 0.20),
            vec3(cx + w as f32 * 0.22, 0.02, cz - h as f32 * 0.20),
            vec3(cx - w as f32 * 0.22, 0.02, cz - h as f32 * 0.20)],
           TX_ACCENT_BLUE, Color::new(0.75, 0.9, 1.35, 0.85));
    let mat = interior.mat_tile();
    for sgn in [-1.0f32, 1.0] {
        let px = mat.0 as f32 + 0.5 + sgn * 0.55;
        b.cube(px - 0.09, 0.0, h as f32 - 0.12, px + 0.09, 2.05,
               h as f32 + 0.06, TX_WOOD, WHITE);
    }
    b.cube(mat.0 as f32 - 0.15, 2.05, h as f32 - 0.12,
           mat.0 as f32 + 1.15, 2.22, h as f32 + 0.06, TX_WOOD, WHITE);
    if !shop { // lemari pakaian: gantungan baju warna-warni
        let (rx, rz) = (1.6, 1.55);
        b.cube(rx - 0.85, 0.0, rz - 0.35, rx + 0.85, 2.05, rz + 0.35,
               TX_WOOD, Color::new(0.72, 0.52, 0.34, 1.0));
        for k in 0..4 {
            let gc = [Color::new(0.25, 0.40, 0.90, 1.0),
                      Color::new(0.90, 0.30, 0.35, 1.0),
                      Color::new(0.35, 0.75, 0.45, 1.0),
                      Color::new(0.95, 0.80, 0.40, 1.0)][k];
            b.cube(rx - 0.68 + k as f32 * 0.38, 0.75, rz + 0.36,
                   rx - 0.38 + k as f32 * 0.38, 1.75, rz + 0.46,
                   TX_WALL_WHITE, gc);
        }
    }
    if shop { // meja dagangan + barang di depan pedagang
        let (rx, rz) = (cx, 3.0);
        b.cube(rx - 1.7, 0.0, rz + 0.25, rx + 1.7, 0.85, rz + 0.95,
               TX_WOOD, Color::new(0.78, 0.58, 0.38, 1.0));
        for k in 0..4 {
            let gc = [Color::new(1.6, 0.8, 0.45, 1.0),
                      Color::new(0.8, 1.35, 0.6, 1.0),
                      Color::new(1.7, 1.45, 0.6, 1.0),
                      Color::new(0.95, 1.25, 1.6, 1.0)][k];
            cube_at(&mut b, vec3(rx - 1.2 + k as f32 * 0.8, 1.02, rz + 0.6),
                    0.34, TX_WALL_WHITE, gc);
        }
    }
    MeshData { vertices: b.v, indices: b.i }
}

// gambar dunia 3D + entitas dasar; HUD/dialog digambar pemanggil
// sesudahnya sebagai overlay 2D (tidak berubah)
pub(crate) fn draw_world_3d(g: &mut Game, fr: &Frame) {
    let leader = g.player.leader;
    let focus_u = g.player.cam + vec2(fr.view_w, VIEW_H) / 2.0;
    let focus = vec3((focus_u.x / T).clamp(-WORLD_HALF as f32, WORLD_HALF as f32),
                     0.0,
                     (focus_u.y / T).clamp(-WORLD_HALF as f32, WORLD_HALF as f32));
    let shake = g.combat.trauma * g.combat.trauma * 0.4;
    let shx = shake * (fr.time * 47.0).sin();
    let shy = shake * (fr.time * 53.0).cos();
    // kamera miring ~55 derajat: tinggi 21 m, mundur 14,5 m selatan
    let cam_pos = focus + vec3(shx, CAM_H + shy, CAM_BACK);
    clear_background(SKY);
    let cam_target = focus + vec3(0.0, 0.6, 0.0);
    set_camera(&Camera3D {
        position: cam_pos,
        target: cam_target,
        up: vec3(0.0, 1.0, 0.0),
        fovy: CAM_FOVY.to_radians(),
        z_near: 0.5,
        z_far: 160.0,
        ..Default::default()
    });
    let mat = g.settings.render3d.material();
    if let Some(m) = &mat {
        m.set_uniform("cam_pos", [cam_pos.x, cam_pos.y, cam_pos.z]);
        m.set_uniform("fog_color", [SKY.r, SKY.g, SKY.b]);
        m.set_uniform("fog_range", [FOG_NEAR, FOG_FAR]);
        gl_use_material(m);
    }
    // chunk radius 1 di sekitar fokus (96 m span, fog menutup tepi)
    if g.settings.render3d.seed != g.world.seed {
        g.settings.render3d.chunks.clear();
        g.settings.render3d.seed = g.world.seed;
    }
    let (fcx, fcy) = ((focus.x as i32).div_euclid(CHUNK),
                      (focus.z as i32).div_euclid(CHUNK));
    let tex = g.settings.tex.texture();
    // skirt tanah di bawah chunk: menutup sudut pandang timur/
    // barat + horizon sampai melewati fog, langit tidak pernah
    // terlihat sebagai pita di tanah. Grid 12 m supaya fog
    // per-vertex berinterpolasi halus; snap ke grid anti-renang.
    let mut bt = std::mem::replace(&mut g.settings.render3d.scratch_bt, B::new());
    bt.clear();
    {
        let (gcell, gtint) = ground_cell(
            biome(focus.x as i32, focus.z as i32),
            focus.x as i32, focus.z as i32);
        let ox = ((focus.x - SKIRT_R) / 12.0).floor() * 12.0;
        let oz = ((focus.z - SKIRT_R) / 12.0).floor() * 12.0;
        for iz in 0..16 {
            for ix in 0..16 {
                let (x, z) = (ox + ix as f32 * 12.0, oz + iz as f32 * 12.0);
                bt.quad([vec3(x, -0.08, z + 12.0),
                         vec3(x + 12.0, -0.08, z + 12.0),
                         vec3(x + 12.0, -0.08, z),
                         vec3(x, -0.08, z)], gcell, shade(gtint, 0.92));
            }
        }
    }
    let (mut n_chunks, mut n_verts) = (0usize, 0usize);
    for cy in fcy - 1..=fcy + 1 {
        for cx in fcx - 1..=fcx + 1 {
            let fp = edits_fp(&g.world.edits, cx, cy);
            let stale = g.settings.render3d.chunks.get(&(cx, cy))
                .map_or(true, |(f, _)| *f != fp);
            if stale {
                let t0 = get_time();
                let data = with_world(|w| build_chunk(
                    w, &g.world.edits, &g.world.shops, cx, cy));
                g.settings.render3d.build_ms =
                    ((get_time() - t0) * 1000.0) as f32;
                let mesh = Mesh { vertices: data.vertices,
                                  indices: data.indices,
                                  texture: Some(tex.clone()) };
                g.settings.render3d.chunks.insert((cx, cy), (fp, mesh));
            }
            if let Some((_, mesh)) = g.settings.render3d.chunks.get(&(cx, cy)) {
                n_chunks += 1;
                n_verts += mesh.vertices.len();
                draw_mesh(mesh);
            }
        }
    }
    // buang chunk jauh supaya cache tidak tumbuh tanpa batas
    g.settings.render3d.chunks.retain(|&(cx, cy), _|
        (cx - fcx).abs() <= 2 && (cy - fcy).abs() <= 2);
    g.settings.render3d.last_chunks = n_chunks;
    g.settings.render3d.last_verts = n_verts;

    // ---- entitas voxel: orang 3D + slime + proyektil ----
    // NPC hub bernama (Kakek Gen/Ibu Sari/Pak Bimo): voxel dengan
    // pose kerja khas + gestur bicara saat dialog
    for (i, &(nx, ny)) in NPCS.iter().enumerate() {
        let pos = vec2(nx as f32 * T + 16.0, (ny + 1) as f32 * T);
        if (pos - g.player.hero_pos[leader]).length() > 70.0 * T { continue; }
        let talk = g.progress.state == State::Talk
            && g.progress.talk_text.is_empty()
            && g.progress.talk_npc == i;
        let (role, work) = [(2usize, 4u8), (1, 2), (0, 1)][i];
        voxel_person(&mut bt, pos, vec2(0.0, 1.0),
                     npc_style(i + 1, role),
                     PersonPose { time: fr.time + i as f32 * 1.7,
                                  talk, work: if talk { 0 } else { work },
                                  ..Default::default() },
                     0.96, 1.0);
    }
    // warga aktif luar ruangan (jadwal pasar/masjid/sawah/kampus)
    for v in &g.world.villagers {
        if (v.pos - g.player.hero_pos[leader]).length() > 70.0 * T {
            continue;
        }
        voxel_person(&mut bt, v.pos, v.dir,
                     npc_style_v(v.variant, v.role, v.node),
                     PersonPose { walk: v.walk, moving: v.moving,
                                  work: v.work, time: fr.time,
                                  talk: v.talk, ..Default::default() },
                     0.96, 1.0);
        if v.mood <= -2 { // penanda kesal/kabur terbaca
            bang_cubes(&mut bt, v.pos.x / T, v.pos.y / T, 2.0, 0.8,
                       Color::new(2.0, 0.55, 0.45, 1.0));
        }
    }
    // escort voxel mengikuti pemain
    if let Some(e) = g.world.escort {
        voxel_person(&mut bt, e.pos, e.dir,
                     npc_style_v(e.sprite, e.role, e.node),
                     PersonPose { walk: e.walk,
                                  moving: e.vel.length() > 8.0,
                                  time: fr.time, ..Default::default() },
                     0.96, 1.0);
    }
    // afterimage dash: siluet voxel tembus (alpha 0,55 di atas
    // ambang alpha-test shader fog)
    for &(gpos, gkind, _gw, _gf, gdir, age) in g.guard.dash_ghosts.iter() {
        let fade = (1.0 - age / 0.24).clamp(0.0, 1.0);
        voxel_person(&mut bt, gpos, gdir,
                     hero_style(gkind, g.progress.outfit_sel[gkind]),
                     PersonPose { moving: true, dash: true,
                                  walk: fr.time * 9.0, time: fr.time,
                                  ..Default::default() },
                     0.7 + 0.3 * fade, 0.55);
    }
    if g.companion.dash_t > 0.0 { // afterimage dash pendamping
        let f = 1 - leader;
        let back = g.player.hero_pos[f]
            - g.companion.dash_dir * 26.0;
        voxel_person(&mut bt, back, g.player.hero_dir[f],
                     hero_style(f, g.progress.outfit_sel[f]),
                     PersonPose { moving: true, dash: true,
                                  walk: fr.time * 9.0, time: fr.time,
                                  ..Default::default() },
                     0.92, 0.55);
    }
    // dua hero: pose sama seperti draw_hero 2D (dash > skill >
    // ancang/tebas > guard > hurt > jalan > idle), senjata voxel
    // terlihat di tangan, bob jalan/napas sebagai offset vertikal
    for f in 0..2 {
        if f != leader && g.progress.state == State::Title { continue; }
        let dir = g.player.hero_dir[f];
        let is_leader = f == leader;
        let weapon = if is_leader { g.progress.weapon }
            else if f == 0 { 2 } else { 3 };
        let atk = if is_leader {
            if g.combat.slash > 0.0 {
                (1.0 - g.combat.slash / g.combat.slash_dur).clamp(0.0, 1.0)
            } else { -1.0 }
        } else if g.companion.comp_atk > 0.0 {
            (1.0 - g.companion.comp_atk / 0.16).clamp(0.0, 1.0)
        } else { -1.0 };
        let skill = if is_leader && g.guard.skill_t > 0.0 {
            (1.0 - g.guard.skill_t / 0.20).clamp(0.0, 1.0)
        } else { -1.0 };
        let dashing = if is_leader { g.guard.dash_t > 0.0 }
            else { g.companion.dash_t > 0.0 };
        let guard = is_leader && g.progress.state == State::Play
            && (g.guard.parry_t > 0.0 || g.guard.blocking);
        let hurt_e = (g.player.hurt[f]
            * hurt_curve(g.player.hurt_t[f])).y.clamp(0.0, 1.4);
        let reel = if is_leader && g.progress.state == State::Play {
            (g.guard.guard_break_t / GUARD_BREAK_T).clamp(0.0, 1.0)
        } else { 0.0 };
        let moving = g.player.anim_speed[f] > 0.22;
        // kedip kebal: alpha 0,55 (di atas discard 0,45 shader)
        // supaya tetap terlihat tembus, bukan hilang-timbul
        let alpha = if is_leader && g.progress.state == State::Play
            && g.progress.invuln > 0.0 && g.guard.counter_t <= 0.0
            && (fr.time * 4.0) as i32 % 2 == 1 { 0.55 } else { 1.0 };
        voxel_person(&mut bt, g.player.hero_pos[f], dir,
                     hero_style(f, g.progress.outfit_sel[f]),
                     PersonPose {
                         walk: g.player.hero_walk[f], moving,
                         atk, skill, guard, dash: dashing,
                         hurt: hurt_e.max(reel), work: 0,
                         time: fr.time, talk: false,
                         bow_draw: if is_leader { g.guard.bow_draw_t }
                                   else { 0.0 },
                     }, 1.0, alpha);
        weapon3d(&mut bt, g.player.hero_pos[f], dir, weapon, atk,
                 skill, guard,
                 if is_leader { g.guard.bow_draw_t } else { 0.0 },
                 fr.time);
    }
    // slime kubus voxel Minecraft: squash per state, mata selatan,
    // tanduk brute, kilat kena/slow/ancang-ancang sebagai tint
    let w = &g.entities.world;
    let slimes: Vec<(Vec2, SlimeState, Vec2, bool, f32, f32, f32)> =
        join2(&w.ai, &w.pos).map(|(e, ai, p)| {
            (p.0, ai.state, w.vel.get_or_default(e).0,
             w.brute.get_or_default(e).0,
             w.feedback.get_or_default(e).flash,
             w.feedback.get_or_default(e).slow_t,
             w.feedback.get_or_default(e).cue_mark_t)
        }).collect();
    for (pos, state, vel, brute, flash, slow_t, cue_mark_t) in slimes {
        let sc = if brute { 1.45 } else { 1.0 };
        let sq = match state {
            SlimeState::Alert => 0.30,
            SlimeState::Windup => 0.38,
            SlimeState::Lunge => -0.22,
            SlimeState::Recover => 0.22,
            _ if vel.length() < 25.0 => 0.16,
            _ => -0.10,
        };
        let size = 0.92 * sc * (1.0 + sq * 0.5);
        let hgt = 0.82 * sc * (1.0 - sq);
        let tint = if flash > 0.0 { Color::new(2.2, 2.2, 2.2, 1.0) }
            else if slow_t > 0.0 { Color::new(0.8, 1.25, 1.6, 1.0) }
            else if state == SlimeState::Windup
                && (fr.time * 10.0) as i32 % 2 == 0 {
                Color::new(1.7, 0.95, 0.55, 1.0)
            } else if brute { Color::new(1.15, 0.62, 1.25, 1.0) }
            else { Color::new(0.75, 1.45, 0.62, 1.0) };
        let (x, z) = (pos.x / T, pos.y / T);
        // bayangan blob
        bt.quad([vec3(x - size * 0.55, 0.03, z + size * 0.4),
                vec3(x + size * 0.55, 0.03, z + size * 0.4),
                vec3(x + size * 0.55, 0.03, z - size * 0.4),
                vec3(x - size * 0.55, 0.03, z - size * 0.4)],
               TX_GRASS_DARK, Color::new(0.16, 0.30, 0.16, 1.0));
        bt.cube(x - size / 2.0, 0.0, z - size / 2.0,
               x + size / 2.0, hgt, z + size / 2.0, TX_GRASS, tint);
        // mata + mulut muka selatan
        for sgn in [-1.0f32, 1.0] {
            bt.cube(x + sgn * size * 0.22 - 0.07, hgt * 0.52,
                   z + size / 2.0, x + sgn * size * 0.22 + 0.07,
                   hgt * 0.52 + 0.16, z + size / 2.0 + 0.03,
                   TX_ROCK, Color::new(0.05, 0.08, 0.05, 1.0));
        }
        if brute {
            for sgn in [-1.0f32, 1.0] {
                bt.cube(x + sgn * size * 0.34 - 0.09, hgt,
                       z - 0.09, x + sgn * size * 0.34 + 0.09,
                       hgt + 0.42, z + 0.09, TX_WALL_WHITE,
                       Color::new(1.5, 1.4, 1.15, 1.0));
            }
        }
        if state == SlimeState::Alert {
            bang_cubes(&mut bt, x, z, hgt + 0.28, 1.0,
                       Color::new(1.9, 1.5, 0.3, 1.0));
        }
        if state == SlimeState::Windup {
            // telegraph ancang-ancang: cincin oranye berdenyut di
            // tanah + busur arah ke pemain (bahasa sama seperti 2D)
            let pulse = 1.0 + (fr.time * 10.0).sin() * 0.12;
            ring_cubes(&mut bt, pos, 0.10, 1.05 * sc * pulse, 0.13,
                       TX_ACCENT_MAROON,
                       Color::new(2.0, 1.05, 0.35, 1.0));
            let to_p = (g.player.hero_pos[leader] - pos)
                .normalize_or_zero();
            arc_cubes(&mut bt, pos, 0.16, 1.45 * sc,
                      to_p.y.atan2(to_p.x), 0.55, 0.15,
                      TX_ACCENT_MAROON,
                      Color::new(2.2, 1.25, 0.4, 1.0), 8);
        }
        if cue_mark_t > 0.0 {
            // cue parry sinkron denting: cincin emas menyusut +
            // "!" besar; f sama persis dengan renderer 2D
            let f = 1.0 - (cue_mark_t / PARRY_CUE_LEAD).clamp(0.0, 1.0);
            let rad = (64.0 - 30.0 * f) * sc / T;
            ring_cubes(&mut bt, pos, 0.95, rad, 0.15,
                       TX_ACCENT_MAROON,
                       Color::new(2.1, 1.75, 0.65, 1.0));
            ring_cubes(&mut bt, pos, 0.95, rad * 0.78, 0.09,
                       TX_WALL_WHITE, Color::new(2.0, 2.0, 2.0, 1.0));
            bang_cubes(&mut bt, x, z, hgt + 0.55, 1.35 - 0.35 * f,
                       Color::new(2.1, 1.95, 1.55, 1.0));
        }
        if slow_t > 0.0 { // bintang slow biru di atas kepala
            cube_at(&mut bt, vec3(x, hgt + 0.42, z), 0.20,
                    TX_ACCENT_TEAL, Color::new(0.9, 1.7, 2.2, 1.0));
        }
    }
    // proyektil: kubus kecil bercahaya (panah cokelat, orb ungu,
    // pendamping emas) di ketinggian dada
    let shots: Vec<(Vec2, Vec2, bool, bool, u8)> =
        join3(&w.shot, &w.pos, &w.vel)
            .map(|(_, s, p, v)| (p.0, v.0, s.magic, s.ally, s.power))
            .collect();
    for (pos, vel, magic, ally, power) in shots {
        let (x, z) = (pos.x / T, pos.y / T);
        let d = vel.normalize_or_zero();
        if magic { // orb sihir: inti ungu + halo + jejak bintang
            cube_at(&mut bt, vec3(x, 1.16, z), 0.34,
                    TX_ACCENT_MAROON, Color::new(1.5, 0.8, 2.0, 1.0));
            cube_at(&mut bt, vec3(x, 1.16, z), 0.18,
                    TX_WALL_WHITE, Color::new(2.0, 1.8, 2.2, 1.0));
            beam_cubes(&mut bt, vec3(x - d.x * 0.85, 1.16, z - d.y * 0.85),
                       vec3(x, 1.16, z), 0.10, TX_ACCENT_TEAL,
                       Color::new(1.1, 0.8, 1.9, 0.85));
        } else { // panah: poros + mata baja + jejak (volley emas)
            let tint = if ally {
                Color::new(2.0, 1.6, 0.5, 1.0)
            } else { Color::new(1.3, 1.05, 0.8, 1.0) };
            let len = if power > 0 { 0.95 } else { 0.62 };
            beam_cubes(&mut bt,
                       vec3(x - d.x * len, 1.16, z - d.y * len),
                       vec3(x, 1.16, z), 0.075, TX_WOOD, tint);
            cube_at(&mut bt, vec3(x + d.x * 0.10, 1.16, z + d.y * 0.10),
                    0.13, TX_WALL_WHITE, Color::new(1.7, 1.8, 1.95, 1.0));
            if ally { // jejak volley pendamping terbaca emas
                beam_cubes(&mut bt,
                           vec3(x - d.x * 1.5, 1.16, z - d.y * 1.5),
                           vec3(x - d.x * len, 1.16, z - d.y * len),
                           0.06, TX_ACCENT_MAROON,
                           Color::new(2.0, 1.6, 0.5, 0.8));
            }
        }
    }
    // ---- Fase 4: efek tempur voxel (slash/tombak/panah/sihir/
    // parry/block/dash/partikel/cincin/petir), timing dari state
    // yang sama dengan 2D: slash, skill_t, bow_draw_t, parry_t,
    // blocking, dash_ghosts, partikel + cincin ECS ----
    {
        let lpos = g.player.hero_pos[leader];
        let ldir = g.player.hero_dir[leader];
        let base_ang = ldir.y.atan2(ldir.x);
        if g.combat.slash > 0.0 && g.progress.weapon <= 1 {
            let a = (g.combat.slash / g.combat.slash_dur).min(1.0);
            let glow = if g.guard.counter_swing {
                Color::new(2.0, 1.6, 0.55, 1.0)
            } else { Color::new(0.85, 1.7, 2.1, 1.0) };
            if g.progress.weapon == 1 {
                // garis tusuk tombak sepanjang hitbox SPEAR_REACH
                let p = 1.0 - a;
                let (amt, env) = swing_curve(p);
                let ext = SPEAR_REACH / T
                    * (0.35 + 0.65 * ((amt + 0.22) / 1.34).clamp(0.0, 1.0));
                if env > 0.05 {
                    let from = vec3(lpos.x / T + ldir.x * 0.7, 1.05,
                                    lpos.y / T + ldir.y * 0.7);
                    let to = vec3(lpos.x / T + ldir.x * ext, 1.05,
                                  lpos.y / T + ldir.y * ext);
                    beam_cubes(&mut bt, from, to, 0.20, TX_ACCENT_TEAL, glow);
                    beam_cubes(&mut bt, from, to, 0.10, TX_WALL_WHITE,
                               Color::new(2.0, 2.0, 2.0, 1.0));
                }
            } else {
                // busur slash mengikuti langkah combo + ghost arc
                let (rad, sweep, sign) = match g.guard.swing_step {
                    1 => (66.0, 2.6, -1.0),
                    2 => (78.0, 3.2, 1.0),
                    _ => (62.0, 2.6, 1.0),
                };
                for ghost in (0..3).rev() {
                    let gp = (1.0 - a - ghost as f32 * 0.14).max(0.0);
                    let (gamt, genv) = swing_curve(gp);
                    if genv <= 0.05 { continue; }
                    let ga = 1.0 - ((gamt + 0.22) / 1.34).clamp(0.0, 1.0);
                    let mid = base_ang + sign * (-sweep / 2.0
                        + (1.0 - ga) * sweep + sweep / 8.0);
                    let fade = genv * (1.0 - ghost as f32 * 0.32);
                    arc_cubes(&mut bt, lpos, 1.05, rad / T, mid,
                              sweep / 8.0, 0.17, TX_ACCENT_TEAL,
                              Color::new(glow.r * fade, glow.g * fade,
                                         glow.b * fade, 1.0), 10);
                    arc_cubes(&mut bt, lpos, 1.05, rad / T * 0.92, mid,
                              sweep / 10.0, 0.09, TX_WALL_WHITE,
                              Color::new(2.0 * fade, 2.0 * fade,
                                         2.0 * fade, 1.0), 8);
                }
            }
        }
        if g.guard.bow_draw_t > 0.0 {
            // garis bidik tarikan panah: makin penuh makin jauh/terang
            let f = (g.guard.bow_draw_t / 0.55).clamp(0.0, 1.0);
            let from = vec3(lpos.x / T + ldir.x * 0.8, 1.10,
                            lpos.y / T + ldir.y * 0.8);
            let to = vec3(lpos.x / T + ldir.x * (2.5 + 4.5 * f), 1.10,
                          lpos.y / T + ldir.y * (2.5 + 4.5 * f));
            beam_cubes(&mut bt, from, to, 0.055, TX_WALL_WHITE,
                       Color::new(1.6, 1.7, 1.4 + f, 0.85));
            ring_cubes(&mut bt, lpos + ldir * (80.0 + 140.0 * f),
                       0.35, 0.30, 0.07, TX_ACCENT_MAROON,
                       Color::new(2.0, 1.7, 0.6, 1.0));
        }
        if g.progress.state == State::Play
            && (g.guard.parry_t > 0.0 || g.guard.blocking) {
            // busur guard selebar kerucut depan; bubble sihir untuk
            // mage/Hana, tameng kotak untuk Muse + pedang
            let (half, rad, col) = if g.guard.blocking {
                (1.75, 46.0 / T, Color::new(1.9, 1.55, 0.75, 1.0))
            } else {
                (1.0, 40.0 / T, Color::new(1.1, 1.85, 2.2, 1.0))
            };
            arc_cubes(&mut bt, lpos, 1.02, rad, base_ang, half,
                      0.13, TX_ACCENT_TEAL, col, 16);
            arc_cubes(&mut bt, lpos, 0.45, rad * 0.94, base_ang,
                      half, 0.09, TX_ACCENT_TEAL,
                      Color::new(col.r * 0.75, col.g * 0.75,
                                 col.b * 0.75, 1.0), 14);
            if g.progress.weapon == 3 || leader == 1 {
                for (yy, rr) in [(0.35, 0.80), (1.55, 0.80)] {
                    ring_cubes(&mut bt, lpos, yy, rr, 0.08,
                               TX_ACCENT_TEAL,
                               Color::new(1.0, 1.6, 2.1, 0.85));
                }
            }
            if leader == 0 && g.progress.weapon == 0 && g.guard.blocking {
                let c = vec3(lpos.x / T + ldir.x * 0.62, 1.0,
                             lpos.y / T + ldir.y * 0.62);
                let side = vec2(-ldir.y, ldir.x);
                bt.quad([vec3(c.x - side.x * 0.42, 0.35, c.z - side.y * 0.42),
                         vec3(c.x + side.x * 0.42, 0.35, c.z + side.y * 0.42),
                         vec3(c.x + side.x * 0.42, 1.55, c.z + side.y * 0.42),
                         vec3(c.x - side.x * 0.42, 1.55, c.z - side.y * 0.42)],
                        TX_WALL_BLUE, Color::new(1.15, 1.25, 1.6, 1.0));
                cube_at(&mut bt, c, 0.20, TX_ACCENT_MAROON,
                        Color::new(1.7, 1.35, 0.5, 1.0));
            }
        }
        if g.progress.state == State::Play && g.guard.guard_break_t > 0.0 {
            for i in 0..3 { // bintang pusing guard break
                let a = fr.time * 7.0 + i as f32 * std::f32::consts::TAU / 3.0;
                cube_at(&mut bt,
                        vec3(lpos.x / T + a.cos() * 0.62, 2.05,
                             lpos.y / T + a.sin() * 0.62),
                        0.17, TX_ACCENT_MAROON,
                        Color::new(2.1, 1.75, 0.6, 1.0));
            }
        }
        // cincin ECS (parry emas / skill pedang / petir): radius
        // dan umur sama seperti 2D, kubus di tanah + inti putih
        let rings: Vec<(Vec2, f32, Color)> =
            join3(&w.age, &w.pos, &w.tint)
                .map(|(_, a, p, t)| (p.0, a.0, t.0)).collect();
        for (pos, age, tint) in &rings {
            let f = (age / 0.38).clamp(0.0, 1.0);
            let rad = (18.0 + f * 105.0) / T;
            let col = Color::new(tint.r * 1.9, tint.g * 1.9,
                                 tint.b * 1.9, 1.0);
            ring_cubes(&mut bt, *pos, 0.24, rad,
                       0.15 * (1.0 - f) + 0.05, TX_ACCENT_TEAL, col);
            ring_cubes(&mut bt, *pos, 0.30, rad * 0.72, 0.08,
                       TX_WALL_WHITE,
                       Color::new(1.9, 1.9, 1.9, 1.0));
        }
        // partikel ECS: kubus kecil, tinggi dari kecepatan vertikal
        // 2D; baut petir (vel tepat (0,60), tint biru muda) direka
        // ulang vertikal dari cincin sambarannya
        let bolt_ring = rings.iter()
            .find(|(_, _, t)| (t.r - 0.75).abs() < 0.01
                && (t.g - 0.85).abs() < 0.01)
            .map(|(p, _, _)| *p);
        let parts: Vec<(Vec2, Vec2, f32, Color)> = w.life.iter()
            .filter(|(e, _)| w.tint.contains(*e))
            .map(|(e, l)| (w.pos_of(e), w.vel.get_or_default(e).0,
                           l.0, w.tint.get_or_default(e).0))
            .collect();
        for (pos, vel, life, tint) in parts {
            let is_bolt = vel == vec2(0.0, 60.0)
                && (tint.r - 0.85).abs() < 0.01;
            let (x, z, y) = if is_bolt {
                if let Some(rp) = bolt_ring {
                    (pos.x / T, rp.y / T,
                     ((rp.y - pos.y) / T).clamp(0.1, 6.0))
                } else { (pos.x / T, pos.y / T, 1.2) }
            } else {
                let y = (1.0 + (-vel.y).max(0.0) / 300.0
                    - vel.y.max(0.0) / 650.0).clamp(0.15, 2.3);
                (pos.x / T, pos.y / T, y)
            };
            let size = if is_bolt { 0.20 }
                else { 0.10 + life.clamp(0.0, 0.5) * 0.14 };
            cube_at(&mut bt, vec3(x, y, z), size, TX_WALL_WHITE,
                    Color::new(tint.r * 1.8, tint.g * 1.8,
                               tint.b * 1.8, 1.0));
        }
        if g.progress.fish_state != FishState::Idle
            && g.progress.state == State::Play {
            // pelampung + tali pancing voxel
            let hand = vec3(lpos.x / T + ldir.x * 0.4, 1.25,
                            lpos.y / T + ldir.y * 0.4);
            let bob = vec3(g.progress.bobber.x / T, 0.12,
                           g.progress.bobber.y / T);
            beam_cubes(&mut bt, hand, bob, 0.035, TX_WALL_WHITE, WHITE);
            cube_at(&mut bt, bob + vec3(0.0, 0.08, 0.0), 0.20,
                    TX_ACCENT_MAROON, Color::new(2.0, 0.55, 0.5, 1.0));
            ring_cubes(&mut bt, g.progress.bobber, 0.06,
                       0.45 + (fr.time * 2.4).fract() * 0.5, 0.05,
                       TX_WATER, Color::new(1.4, 1.8, 2.1, 1.0));
        }
    }
    // satu mesh entitas atlas tekstur (orang voxel + efek +
    // skirt): macroquad menggabungkan batch se-texture sampai
    // kapasitas Conf, depth test menentukan urutan gambar
    g.settings.render3d.last_verts += bt.v.len();
    if !bt.v.is_empty() {
        let mesh = Mesh { vertices: std::mem::take(&mut bt.v),
                          indices: std::mem::take(&mut bt.i),
                          texture: Some(tex.clone()) };
        draw_mesh(&mesh);
        bt.v = mesh.vertices; bt.i = mesh.indices;
    }
    g.settings.render3d.scratch_bt = bt;
    if mat.is_some() { gl_use_default_material(); }
    set_default_camera();
    // ---- label terproyeksi (overlay 2D di atas 3D): nama NPC,
    // TOKO, Q quest/escort, callout pendamping, COUNTER, kilat
    // parry. game-ui-ux: teks tajam, latar kontras, tidak menutup
    // tombol (HUD digambar sesudahnya oleh pemanggil) ----
    {
        let ls = (17.0 * fr.s).max(13.0);
        let dark_bg = Color::new(0.10, 0.09, 0.16, 0.78);
        for (i, &(nx, ny)) in NPCS.iter().enumerate() {
            let pos = vec2(nx as f32 * T + 16.0, (ny + 1) as f32 * T);
            if (pos - g.player.hero_pos[leader]).length() < 15.0 * T {
                label_at(cam_pos, cam_target,
                         vec3(pos.x / T, 2.05, pos.y / T),
                         NPC_NAMES[i], ls, WHITE, dark_bg);
                if fr.near_npc == Some(i) {
                    label_at(cam_pos, cam_target,
                             vec3(pos.x / T, 2.55, pos.y / T),
                             "!", ls * 1.5,
                             Color::new(1.0, 0.85, 0.35, 1.0), dark_bg);
                }
            }
        }
        for shop in &g.world.shops {
            let c = vec2((shop.x as f32 + shop.w as f32 / 2.0) * T,
                         (shop.y + shop.h) as f32 * T);
            if (c - g.player.hero_pos[leader]).length() < 42.0 * T {
                label_at(cam_pos, cam_target,
                         vec3(c.x / T, shop.wall_h + shop.roof_h + 0.9,
                              c.y / T),
                         "TOKO", ls, Color::new(1.0, 0.85, 0.45, 1.0),
                         dark_bg);
            }
        }
        // label lokasi aktif bernama saat dekat (pasar/masjid/
        // kolam/sawah/plaza): pemain tahu tempat ini hidup
        for poi in &g.world.pois {
            let c = vec2(poi.tile.0 as f32 * T + 16.0,
                         poi.tile.1 as f32 * T + 16.0);
            if (c - g.player.hero_pos[leader]).length() < 30.0 * T {
                label_at(cam_pos, cam_target,
                         vec3(c.x / T, 3.1, c.y / T),
                         &poi.name, ls,
                         Color::new(1.0, 0.95, 0.75, 1.0),
                         Color::new(0.16, 0.28, 0.14, 0.82));
            }
        }
        // nama warga aktif saat dekat + penanda bisa disapa
        for (vi, v) in g.world.villagers.iter().enumerate() {
            if (v.pos - g.player.hero_pos[leader]).length() < 14.0 * T {
                label_at(cam_pos, cam_target,
                         vec3(v.pos.x / T, 2.12, v.pos.y / T),
                         RESIDENT_NAMES[v.name], ls, WHITE, dark_bg);
                if fr.near_villager == Some(vi) {
                    label_at(cam_pos, cam_target,
                             vec3(v.pos.x / T, 2.62, v.pos.y / T),
                             "!", ls * 1.5,
                             Color::new(1.0, 0.85, 0.35, 1.0), dark_bg);
                }
            }
        }
        if let Some(q) = g.progress.quest {
            let qt = if matches!(q.kind, QUEST_VISIT | QUEST_ESCORT) {
                q.target
            } else { q.giver };
            let ready = quest_ready_at_giver(&q, g.progress.bahan,
                                             g.progress.ikan);
            let bob = (fr.time * 4.0).sin() * 0.18;
            label_at(cam_pos, cam_target,
                     vec3(qt.0 as f32 + 0.5, 3.4 + bob, qt.1 as f32 + 0.5),
                     "Q", ls * 1.35, WHITE,
                     if ready { Color::new(0.85, 0.62, 0.12, 0.92) }
                     else { Color::new(0.38, 0.22, 0.62, 0.92) });
        }
        if let Some(e) = g.world.escort {
            label_at(cam_pos, cam_target,
                     vec3(e.pos.x / T, 2.15, e.pos.y / T),
                     &format!("Q {}", RESIDENT_NAMES[e.name]), ls,
                     WHITE, Color::new(0.30, 0.18, 0.55, 0.88));
        }
        if g.companion.callout_t > 0.0
            && g.progress.state == State::Play {
            let f = 1 - leader;
            label_at(cam_pos, cam_target,
                     vec3(g.player.hero_pos[f].x / T, 2.35,
                          g.player.hero_pos[f].y / T),
                     &g.companion.callout, ls,
                     Color::new(0.16, 0.14, 0.20, 1.0),
                     Color::new(1.0, 0.98, 0.92, 0.94));
        }
        if g.progress.state == State::Play && g.guard.counter_t > 0.0 {
            let pulse = 1.0 + (fr.time * 10.0).sin() * 0.12;
            label_at(cam_pos, cam_target,
                     vec3(g.player.hero_pos[leader].x / T, 2.45,
                          g.player.hero_pos[leader].y / T),
                     "COUNTER!", ls * 1.3 * pulse,
                     Color::new(1.0, 0.82, 0.30, 1.0), dark_bg);
        }
        if g.progress.fish_state == FishState::Bite
            && g.progress.state == State::Play {
            label_at(cam_pos, cam_target,
                     vec3(g.progress.bobber.x / T, 0.85,
                          g.progress.bobber.y / T),
                     "!", ls * 1.7, Color::new(1.0, 0.85, 0.25, 1.0),
                     dark_bg);
        }
        if g.guard.parry_fx_t > 0.0 { // kilat parry (waktu nyata)
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
                Color::new(1.0, 0.95, 0.80,
                           0.20 * (g.guard.parry_fx_t / 0.30)));
        }
    }
}


// interior 3D Fase 5: ruangan voxel cutaway (dinding selatan
// rendah), penghuni/pedagang voxel, hero + senjata, label
// nama + "!" + Keluar terproyeksi. Aturan masuk/keluar/save sama
// persis; escort menunggu di luar (tidak digambar di sini).
// Mengembalikan nama ruangan untuk HUD pemanggil.
pub(crate) fn draw_interior_3d(g: &mut Game, fr: &Frame) -> &'static str {
    let Some(interior) = g.world.interior.clone() else { return "" };
    let resident = g.world.resident;
    let shop = resident.map_or(false, |r| r.shop);
    let leader = g.player.leader;
    let focus = vec3((g.player.hero_pos[leader].x / T)
                         .clamp(1.0, interior.w as f32 - 1.0),
                     0.0,
                     (g.player.hero_pos[leader].y / T)
                         .clamp(1.0, interior.h as f32 - 1.0));
    let cam_pos = focus + vec3(0.0, 8.6, 7.4);
    let cam_target = focus + vec3(0.0, 0.5, 0.0);
    clear_background(Color::new(0.10, 0.08, 0.14, 1.0));
    set_camera(&Camera3D {
        position: cam_pos,
        target: cam_target,
        up: vec3(0.0, 1.0, 0.0),
        fovy: 48.0_f32.to_radians(),
        z_near: 0.5,
        z_far: 80.0,
        ..Default::default()
    });
    let mat = g.settings.render3d.material();
    if let Some(m) = &mat {
        m.set_uniform("cam_pos", [cam_pos.x, cam_pos.y, cam_pos.z]);
        m.set_uniform("fog_color", [0.10, 0.08, 0.14]);
        m.set_uniform("fog_range", [60.0, 120.0]); // tanpa fog di dalam
        gl_use_material(m);
    }
    let tex = g.settings.tex.texture();
    let bd = interior.building;
    let room_key = (g.world.seed, bd.x, bd.y, bd.w, bd.h, bd.kind, shop);
    if g.settings.render3d.room.as_ref().map_or(true, |(k, _)| *k != room_key) {
        let data = interior_mesh(&interior, shop);
        g.settings.render3d.room = Some((room_key, Mesh {
            vertices: data.vertices, indices: data.indices,
            texture: Some(tex.clone()) }));
    }
    g.settings.render3d.last_chunks = 1;
    if let Some((_, room)) = &g.settings.render3d.room {
        g.settings.render3d.last_verts = room.vertices.len();
        draw_mesh(room);
    }
    let mut bt = std::mem::replace(&mut g.settings.render3d.scratch_bt, B::new());
    bt.clear();
    if let Some(r) = resident {
        let pos = vec2(interior.w as f32 * T / 2.0, 3.0 * T - 4.0);
        let talk = g.progress.state == State::Talk || g.settings.shop_open;
        voxel_person(&mut bt, pos, vec2(0.0, 1.0),
                     npc_style_v(r.sprite, r.role, r.node),
                     PersonPose { time: fr.time, talk,
                                  work: if r.shop { 3 } else { 6 },
                                  ..Default::default() },
                     0.96, 1.0);
    }
    for f in [1 - leader, leader] {
        let dir = g.player.hero_dir[f];
        let weapon = if f == leader { g.progress.weapon }
            else if f == 0 { 2 } else { 3 };
        let moving = g.player.anim_speed[f] > 0.22;
        voxel_person(&mut bt, g.player.hero_pos[f], dir,
                     hero_style(f, g.progress.outfit_sel[f]),
                     PersonPose { walk: g.player.hero_walk[f], moving,
                                  time: fr.time, ..Default::default() },
                     1.0, 1.0);
        weapon3d(&mut bt, g.player.hero_pos[f], dir, weapon,
                 -1.0, -1.0, false, 0.0, fr.time);
    }
    if !bt.v.is_empty() {
        let mesh = Mesh { vertices: std::mem::take(&mut bt.v),
                          indices: std::mem::take(&mut bt.i),
                          texture: Some(tex) };
        draw_mesh(&mesh);
        bt.v = mesh.vertices; bt.i = mesh.indices;
    }
    g.settings.render3d.scratch_bt = bt;
    if mat.is_some() { gl_use_default_material(); }
    set_default_camera();
    let ls = (17.0 * fr.s).max(13.0);
    let dark_bg = Color::new(0.10, 0.09, 0.16, 0.78);
    if let Some(r) = resident {
        let pos = vec2(interior.w as f32 * T / 2.0, 3.0 * T - 4.0);
        label_at(cam_pos, cam_target,
                 vec3(pos.x / T, 2.05, pos.y / T),
                 RESIDENT_NAMES[r.name], ls, WHITE, dark_bg);
        if g.progress.state == State::Play && fr.near_resident.is_some() {
            label_at(cam_pos, cam_target,
                     vec3(pos.x / T, 2.55, pos.y / T), "!",
                     ls * 1.5, Color::new(1.0, 0.85, 0.35, 1.0), dark_bg);
        }
    }
    let mat_tile = interior.mat_tile();
    label_at(cam_pos, cam_target,
             vec3(mat_tile.0 as f32 + 0.5, 2.5, mat_tile.1 as f32 + 0.5),
             "Keluar", ls, Color::new(1.0, 0.90, 0.70, 1.0), dark_bg);
    match (interior.building.kind, resident) {
        (_, Some(r)) if r.shop => "Warung Desa",
        (TK_CAMPUS, _) => "Gedung Kampus",
        (TK_LANDMARK, _) => "Masjid",
        _ => "Rumah Warga",
    }
}
