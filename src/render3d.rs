// Renderer 3D Fase 3 (Opsi A, arahan user: "seperti Minecraft
// tapi versi RPG yang lebih banyak pixel"): dunia voxel/blocky
// asli dari grid PCG yang sama, tekstur atlas pixel Fase 2
// (nearest, texel chunky), karakter billboard pixel dari atlas
// sprite. Logika game tetap 2D di bidang tanah; modul ini hanya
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
        let sh = |f: f32| Color::new(tint.r * f, tint.g * f,
                                      tint.b * f, tint.a);
        // atas
        self.quad([vec3(x0, y1, z1), vec3(x1, y1, z1),
                   vec3(x1, y1, z0), vec3(x0, y1, z0)], cells[0], sh(1.0));
        // selatan (menghadap kamera)
        self.quad([vec3(x0, y0, z1), vec3(x1, y0, z1),
                   vec3(x1, y1, z1), vec3(x0, y1, z1)], cells[1], sh(0.94));
        // utara
        self.quad([vec3(x1, y0, z0), vec3(x0, y0, z0),
                   vec3(x0, y1, z0), vec3(x1, y1, z0)], cells[2], sh(0.66));
        // timur
        self.quad([vec3(x1, y0, z1), vec3(x1, y0, z0),
                   vec3(x1, y1, z0), vec3(x1, y1, z1)], cells[3], sh(0.80));
        // barat
        self.quad([vec3(x0, y0, z0), vec3(x0, y0, z1),
                   vec3(x0, y1, z1), vec3(x0, y1, z0)], cells[4], sh(0.74));
        // bawah tidak digambar: tidak pernah terlihat dari kamera
        // miring, hemat 1/6 vertex kotak (performance budget)
        let _ = cells[5];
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
    let checker = ((tx >> 2) + (ty >> 2)) % 2 == 0;
    match biome {
        1 => (TX_FOREST, WHITE),
        2 => (TX_GRASS, Color::new(1.15, 1.05, 0.62, 1.0)),
        3 => (TX_GRASS, Color::new(1.25, 1.28, 1.30, 1.0)),
        4 => (TX_GRASS_DARK, Color::new(0.92, 1.0, 0.94, 1.0)),
        _ => (if checker { TX_GRASS } else { TX_GRASS_DARK }, WHITE),
    }
}

// pohon voxel Minecraft: batang kotak + kanopi kotak bertingkat;
// kelapa tropis (hash) batang tinggi + pelepah kotak menyilang.
// Deterministik dari koordinat, sama di semua seed/build.
fn tree(b: &mut B, tx: i32, ty: i32, biome: usize) {
    let h = hash2(tx, ty);
    let (cx, cz) = (tx as f32 + 0.5, ty as f32 + 0.5);
    let leaf = match biome {
        1 => Color::new(0.55, 0.95, 0.55, 1.0),
        3 => Color::new(0.85, 1.0, 0.90, 1.0),
        4 => Color::new(0.70, 0.95, 0.70, 1.0),
        _ => WHITE,
    };
    if h % 5 == 0 && biome != 3 && biome != 4 {
        // kelapa dataran rendah Gorontalo
        b.cube(cx - 0.16, 0.0, cz - 0.16, cx + 0.16, 4.2, cz + 0.16,
               TX_WOOD, Color::new(0.85, 0.75, 0.65, 1.0));
        for (dx, dz) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            b.cube(cx + dx * 0.9 - 0.75, 4.35, cz + dz * 0.9 - 0.22,
                   cx + dx * 0.9 + 0.75, 4.62, cz + dz * 0.9 + 0.22,
                   TX_FOREST, shade(leaf, 1.15));
        }
        b.cube(cx - 0.4, 4.5, cz - 0.4, cx + 0.4, 5.1, cz + 0.4,
               TX_FOREST, shade(leaf, 1.25));
        return;
    }
    let th = 1.9 + (h % 3) as f32 * 0.35; // tinggi batang
    b.cube(cx - 0.19, 0.0, cz - 0.19, cx + 0.19, th + 0.6, cz + 0.19,
           TX_WOOD, WHITE);
    let w1 = 1.15 + (h / 3 % 3) as f32 * 0.16;
    b.cube(cx - w1, th, cz - w1, cx + w1, th + 1.25, cz + w1,
           TX_FOREST, leaf);
    b.cube(cx - w1 * 0.68, th + 1.25, cz - w1 * 0.68,
           cx + w1 * 0.68, th + 2.2, cz + w1 * 0.68,
           TX_FOREST, shade(leaf, 1.12));
    b.cube(cx - 0.42, th + 2.2, cz - 0.42, cx + 0.42, th + 2.95,
           cz + 0.42, TX_FOREST, shade(leaf, 1.24));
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
    b.bx(x0, 0.0, z0, x1, wh, z1,
         [wall, wall, wall, wall, wall, wall], WHITE);
    for c in 0..bd.w {
        let sx = x0 + c as f32;
        b.quad([vec3(sx, 0.38, z1 + 0.01), vec3(sx + 1.0, 0.38, z1 + 0.01),
                vec3(sx + 1.0, wh, z1 + 0.01), vec3(sx, wh, z1 + 0.01)],
               wall, shade(WHITE, 0.94));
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
                    b.top(tx, ty, -0.28, TX_WATER, WHITE);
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
                    }
                }
                TK_PATH => b.top(tx, ty, 0.015, TX_DIRT, WHITE),
                TK_PLAZA => b.top(tx, ty, 0.02, TX_PLAZA,
                    if ((tx >> 2) + (ty >> 2)) % 2 == 0 { WHITE }
                    else { shade(WHITE, 0.92) }),
                TK_FIELD => {
                    let gold = hash2(tx, ty) % 3 == 0;
                    b.top(tx, ty, 0.04,
                          if gold { TX_FIELD_GOLD } else { TX_FIELD_GREEN },
                          WHITE);
                }
                TK_ROCK => {
                    // bukit voxel: blok batu bertingkat dari hash
                    let hgt = 0.9 + (hash2(tx, ty) % 3) as f32 * 0.75
                        + if biome == 3 { 0.8 } else { 0.0 };
                    b.cube(tx as f32, -0.2, ty as f32, tx as f32 + 1.0,
                           hgt, ty as f32 + 1.0, TX_ROCK,
                           if biome == 3 { Color::new(1.15, 1.18, 1.22, 1.0) }
                           else { WHITE });
                }
                TK_TREE => {
                    b.top(tx, ty, 0.0, gcell, gtint);
                    tree(&mut b, tx, ty, biome);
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
                    b.top(tx, ty, 0.0, TX_DIRT, shade(WHITE, 0.92));
                }
                _ => {
                    if dug {
                        b.top(tx, ty, -0.34, TX_DIRT,
                              Color::new(0.45, 0.36, 0.28, 1.0));
                    } else {
                        b.top(tx, ty, 0.0, gcell, gtint);
                        // bunga/rumput voxel jarang (pixel RPG):
                        // kubus kecil deterministik, bukan partikel
                        let h = hash2(tx, ty);
                        if h % 29 == 0 {
                            let (x, z) = (tx as f32 + 0.3 + (h % 5) as f32 * 0.1,
                                          ty as f32 + 0.35);
                            b.cube(x, 0.0, z, x + 0.09, 0.3, z + 0.09,
                                   TX_FOREST, WHITE);
                            b.cube(x - 0.07, 0.3, z - 0.07, x + 0.16,
                                   0.48, z + 0.16, TX_ACCENT_MAROON,
                                   Color::new(1.7, 0.75, 0.95, 1.0));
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
    scratch_b: B,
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
        Render3d { chunks: HashMap::new(), scratch_b: B::new(),
                   scratch_bt: B::new(), room: None, seed: u64::MAX,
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

// billboard vertikal menghadap kamera (yaw saja): sprite pixel
// tetap tegak seperti kertas RPG, kaki di tanah y=0
fn billboard(b: &mut B, bt: &mut B, pos: Vec2, w: f32, h: f32,
             uv: (f32, f32, f32, f32), tint: Color, flip: bool) {
    billboard_y(b, bt, pos, 0.0, w, h, uv, tint, flip);
}
#[allow(clippy::too_many_arguments)]
fn billboard_y(b: &mut B, bt: &mut B, pos: Vec2, y0: f32, w: f32, h: f32,
             uv: (f32, f32, f32, f32), tint: Color, flip: bool) {
    let (x, z) = (pos.x / T, pos.y / T);
    // bayangan blob voxel: bidang gelap datar di kaki
    bt.quad([vec3(x - w * 0.42, 0.03, z + w * 0.30),
            vec3(x + w * 0.42, 0.03, z + w * 0.30),
            vec3(x + w * 0.42, 0.03, z - w * 0.30),
            vec3(x - w * 0.42, 0.03, z - w * 0.30)],
           TX_GRASS_DARK, Color::new(0.16, 0.30, 0.16, 1.0));
    let uv = if flip { (uv.2, uv.1, uv.0, uv.3) } else { uv };
    b.quad_uv([vec3(x - w / 2.0, y0, z), vec3(x + w / 2.0, y0, z),
               vec3(x + w / 2.0, y0 + h, z), vec3(x - w / 2.0, y0 + h, z)],
              uv, tint);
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

// senjata terlihat di tangan billboard: katana 0,85 m, tombak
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
    let cam_pos = focus + vec3(shx, 21.0 + shy, 14.5);
    clear_background(SKY);
    let cam_target = focus + vec3(0.0, 0.6, 0.0);
    set_camera(&Camera3D {
        position: cam_pos,
        target: cam_target,
        up: vec3(0.0, 1.0, 0.0),
        fovy: 48.0_f32.to_radians(),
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

    // ---- entitas: billboard pixel + slime voxel + proyektil ----
    let mut b = std::mem::replace(&mut g.settings.render3d.scratch_b, B::new());
    let mut bt = std::mem::replace(&mut g.settings.render3d.scratch_bt, B::new());
    b.clear(); bt.clear();
    // NPC hub
    for (i, &(nx, ny)) in NPCS.iter().enumerate() {
        let pos = vec2(nx as f32 * T + 16.0, (ny + 1) as f32 * T);
        if (pos - g.player.hero_pos[leader]).length() > 70.0 * T { continue; }
        let frame = if g.progress.state == State::Talk
            && g.progress.talk_text.is_empty()
            && g.progress.talk_npc == i {
            npc_frame(i, if (fr.time * 2.2) as i32 % 2 == 0 { 2 } else { 3 })
        } else if npc_blink(fr.time, i) < 0.5 {
            npc_frame(i, 1)
        } else { npc_frame(i, 0) };
        billboard(&mut b, &mut bt, pos, 1.2, 1.6,
                  g.settings.sprites.frame_uv(frame), WHITE, false);
    }
    // escort
    if let Some(e) = g.world.escort {
        billboard(&mut b, &mut bt, e.pos, 1.2, 1.6,
                  g.settings.sprites.frame_uv(npc_frame(e.sprite, 0)),
                  WHITE, e.dir.x < 0.0);
    }
    // afterimage dash pemimpin (siluet billboard berwarna,
    // alpha 0,55 di atas ambang alpha-test shader fog)
    for &(gpos, gkind, _gw, _gf, gdir, age) in g.guard.dash_ghosts.iter() {
        let fade = (1.0 - age / 0.24).clamp(0.0, 1.0);
        let tint = if gkind == 0 {
            Color::new(0.55, 0.80, 1.60, 0.55)
        } else { Color::new(1.60, 0.70, 1.05, 0.55) };
        billboard(&mut b, &mut bt, gpos, 1.28 * (0.7 + 0.3 * fade),
                  1.7, g.settings.sprites.frame_uv(
                      hero_frame(gkind, gdir.y < -0.35, POSE_DASH)),
                  tint, gdir.x < 0.0);
    }
    if g.companion.dash_t > 0.0 { // afterimage dash pendamping
        let f = 1 - leader;
        let back = g.player.hero_pos[f]
            - g.companion.dash_dir * 26.0;
        billboard(&mut b, &mut bt, back, 1.1, 1.55,
                  g.settings.sprites.frame_uv(hero_frame(
                      f, g.player.hero_dir[f].y < -0.35, POSE_DASH)),
                  Color::new(0.9, 0.9, 1.5, 0.55),
                  g.player.hero_dir[f].x < 0.0);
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
        let pose = if dashing { POSE_DASH }
            else if skill >= 0.0 { POSE_SKILL }
            else if atk >= 0.0 {
                if atk < 0.35 { POSE_WINDUP } else { POSE_STRIKE }
            }
            else if guard { POSE_GUARD }
            else if hurt_e > 0.22 || reel > 0.18 { POSE_HURT }
            else if moving {
                if (g.player.hero_walk[f] / std::f32::consts::PI).floor()
                    as i32 % 2 == 0 { POSE_WALK0 } else { POSE_WALK1 }
            } else { POSE_IDLE };
        let frame = hero_frame(f, dir.y < -0.35, pose);
        // kedip kebal: alpha 0,55 (di atas discard 0,45 shader)
        // supaya tetap terlihat tembus, bukan hilang-timbul
        let tint = if is_leader && g.progress.state == State::Play
            && g.progress.invuln > 0.0 && g.guard.counter_t <= 0.0
            && (fr.time * 4.0) as i32 % 2 == 1 {
            Color::new(1.3, 1.3, 1.3, 0.55)
        } else { WHITE };
        let bob = if moving {
            (g.player.hero_walk[f] * 2.0).sin().abs() * 0.055
        } else { (fr.time * 2.4).sin() * 0.018 + 0.018 };
        billboard_y(&mut b, &mut bt, g.player.hero_pos[f], bob,
                    1.28, 1.7, g.settings.sprites.frame_uv(frame),
                    tint, dir.x < 0.0);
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
    // billboard atlas sprite, kubus entitas atlas tekstur: dua
    // mesh, dua draw call (depth test yang menentukan urutan)
    if !bt.v.is_empty() {
        let mesh = Mesh { vertices: std::mem::take(&mut bt.v),
                          indices: std::mem::take(&mut bt.i),
                          texture: Some(tex.clone()) };
        draw_mesh(&mesh);
        bt.v = mesh.vertices; bt.i = mesh.indices;
    }
    if !b.v.is_empty() {
        let mesh = Mesh { vertices: std::mem::take(&mut b.v),
                          indices: std::mem::take(&mut b.i),
                          texture: Some(g.settings.sprites.texture()) };
        draw_mesh(&mesh);
        b.v = mesh.vertices; b.i = mesh.indices;
    }
    g.settings.render3d.scratch_b = b;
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
// rendah), penghuni/pedagang billboard, hero + senjata, label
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
    let mut b = std::mem::replace(&mut g.settings.render3d.scratch_b, B::new());
    let mut bt = std::mem::replace(&mut g.settings.render3d.scratch_bt, B::new());
    b.clear(); bt.clear();
    if let Some(r) = resident {
        let pos = vec2(interior.w as f32 * T / 2.0, 3.0 * T - 4.0);
        let talk = g.progress.state == State::Talk || g.settings.shop_open;
        let frame = if talk {
            npc_frame(r.sprite, if (fr.time * 2.2) as i32 % 2 == 0 { 2 } else { 3 })
        } else if npc_blink(fr.time, r.sprite) < 0.5 {
            npc_frame(r.sprite, 1)
        } else { npc_frame(r.sprite, 0) };
        billboard(&mut b, &mut bt, pos, 1.2, 1.6,
                  g.settings.sprites.frame_uv(frame), WHITE, false);
    }
    for f in [1 - leader, leader] {
        let dir = g.player.hero_dir[f];
        let weapon = if f == leader { g.progress.weapon }
            else if f == 0 { 2 } else { 3 };
        let moving = g.player.anim_speed[f] > 0.22;
        let pose = if moving {
            if (g.player.hero_walk[f] / std::f32::consts::PI).floor()
                as i32 % 2 == 0 { POSE_WALK0 } else { POSE_WALK1 }
        } else { POSE_IDLE };
        let bob = if moving {
            (g.player.hero_walk[f] * 2.0).sin().abs() * 0.055
        } else { (fr.time * 2.4).sin() * 0.018 + 0.018 };
        billboard_y(&mut b, &mut bt, g.player.hero_pos[f], bob,
                    1.28, 1.7,
                    g.settings.sprites.frame_uv(
                        hero_frame(f, dir.y < -0.35, pose)),
                    WHITE, dir.x < 0.0);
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
    if !b.v.is_empty() {
        let mesh = Mesh { vertices: std::mem::take(&mut b.v),
                          indices: std::mem::take(&mut b.i),
                          texture: Some(g.settings.sprites.texture()) };
        draw_mesh(&mesh);
        b.v = mesh.vertices; b.i = mesh.indices;
    }
    g.settings.render3d.scratch_b = b;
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
