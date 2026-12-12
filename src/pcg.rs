// Dunia PCG 500x500 tile (1 tile = 10 m, 5x5 km) meniru pola
// referensi Kampus 4 UNG (map-reference/analisis-pola.md): jalan
// spine timur-barat melengkung lewat hub kampus, jalan utara-selatan
// di barat, timur-barat di utara, grid permukiman miring ~15 derajat,
// 12-17 node desa menumpuk barat/barat laut, timur hampir kosong
// (zona tempur), sungai + irigasi lurus selatan, masjid per klaster.
// Peta hanya referensi pola; geometri dibangkitkan dari seed.
// Deterministik (gamedev-procedural-gen): PRNG SplitMix64 milik
// sendiri, child-seed per sistem, generate ke grid data polos,
// validasi flood-fill dari spawn, sweep 200 seed di tes.
use std::cell::RefCell;
use std::rc::Rc;

pub(crate) const WORLD_TILES: i32 = 500; // 5 km / 10 m
pub(crate) const WORLD_HALF: i32 = WORLD_TILES / 2; // tile -250..250
pub(crate) const DEFAULT_SEED: u64 = 20261212;

// jenis tile (byte grid)
pub(crate) const TK_GRASS: u8 = 0;
pub(crate) const TK_PATH: u8 = 1; // jalan desa/gang tanah
pub(crate) const TK_ROAD: u8 = 2; // jalan utama aspal
pub(crate) const TK_WATER: u8 = 3;
pub(crate) const TK_TREE: u8 = 4;
pub(crate) const TK_HOUSE: u8 = 5;
pub(crate) const TK_LANDMARK: u8 = 6; // masjid klaster
pub(crate) const TK_CAMPUS: u8 = 7;
pub(crate) const TK_FIELD: u8 = 8; // sawah/ladang
pub(crate) const TK_ROCK: u8 = 9; // bukit batu + perbatasan dunia
pub(crate) const TK_FENCE: u8 = 10;
pub(crate) const TK_WELL: u8 = 11;
pub(crate) const TK_PLAZA: u8 = 12; // pelataran kampus

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Building {
    pub(crate) x: i32, pub(crate) y: i32, // tile kiri-atas
    pub(crate) w: i32, pub(crate) h: i32,
    pub(crate) kind: u8, // TK_HOUSE / TK_LANDMARK / TK_CAMPUS
    pub(crate) variant: u8,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PcgStats {
    pub(crate) road_tiles: usize, pub(crate) path_tiles: usize,
    pub(crate) houses: usize, pub(crate) nodes: usize,
    pub(crate) landmarks: usize, pub(crate) trees: usize,
    pub(crate) water_tiles: usize, pub(crate) field_tiles: usize,
}

pub(crate) struct PcgWorld {
    #[allow(dead_code)] // identitas dunia (debug/tes); save menyimpan salinannya
    pub(crate) seed: u64,
    tiles: Vec<u8>,
    biome: Vec<u8>,
    pub(crate) buildings: Vec<Building>,
    pub(crate) doors: std::collections::HashSet<(i32, i32)>,
    pub(crate) nodes: Vec<(i32, i32, i32)>, // x, y, radius node desa
    pub(crate) stats: PcgStats,
    pub(crate) reachable_ok: bool,
    // bitset flood-fill terakhir dari spawn (~31 KB): tile tujuan
    // fast travel/quest/spawn slime wajib terhubung jalan kaki ke
    // spawn, bukan cuma bisa diinjak (kantong tertutup rumah/pohon
    // membuat pemain tiba di tempat yang tidak bisa ditinggalkan)
    reachable: Vec<u64>,
}

// PRNG yang urutannya kita miliki (skill procedural-gen pola 2):
// seed yang sama -> dunia yang sama di semua versi/platform.
pub(crate) struct SplitMix64 { state: u64 }
impl SplitMix64 {
    pub(crate) fn new(seed: u64) -> Self { Self { state: seed } }
    pub(crate) fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub(crate) fn below(&mut self, n: u64) -> u64 {
        if n == 0 { return 0; }
        let limit = u64::MAX - (u64::MAX % n + 1) % n;
        loop {
            let x = self.next_u64();
            if x <= limit { return x % n; }
        }
    }
    pub(crate) fn range_i32(&mut self, lo: i32, hi: i32) -> i32 {
        lo + self.below((hi - lo).max(1) as u64) as i32
    }
    pub(crate) fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub(crate) fn chance(&mut self, p: f32) -> bool { self.f32() < p }
    fn child(&mut self) -> SplitMix64 { SplitMix64::new(self.next_u64()) }
}

fn idx(tx: i32, ty: i32) -> Option<usize> {
    let (gx, gy) = (tx + WORLD_HALF, ty + WORLD_HALF);
    if (0..WORLD_TILES).contains(&gx) && (0..WORLD_TILES).contains(&gy) {
        Some((gy * WORLD_TILES + gx) as usize)
    } else { None }
}

impl PcgWorld {
    pub(crate) fn tile(&self, tx: i32, ty: i32) -> u8 {
        // luar dunia = batu perbatasan: solid, tidak bisa keluar peta
        idx(tx, ty).map_or(TK_ROCK, |i| self.tiles[i])
    }
    pub(crate) fn is_reachable(&self, tx: i32, ty: i32) -> bool {
        idx(tx, ty).map_or(false, |i| {
            self.reachable.get(i / 64)
                .map_or(false, |bits| bits >> (i % 64) & 1 == 1)
        })
    }
    pub(crate) fn biome_at(&self, tx: i32, ty: i32) -> usize {
        idx(tx, ty).map_or(4, |i| self.biome[i] as usize)
    }
    fn set(&mut self, tx: i32, ty: i32, kind: u8) {
        if let Some(i) = idx(tx, ty) { self.tiles[i] = kind; }
    }
    // hash grid untuk tes determinisme
    #[cfg(test)]
    pub(crate) fn grid_hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64 ^ self.seed;
        for &b in self.tiles.iter().chain(self.biome.iter()) {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        h
    }
}

// value-noise kasar: sampel lattice tiap 4 tile, bilinear per tile.
// Field elevasi & kelembapan seed terpisah (tidak berkorelasi).
fn noise_field(rng: &mut SplitMix64, cell: i32) -> Vec<f32> {
    let n = (WORLD_TILES / cell + 2) as usize;
    let mut lat = vec![0.0f32; n * n];
    for v in lat.iter_mut() { *v = rng.f32(); }
    // prahitung interpolasi per kolom/baris: loop tile tinggal campur
    let axis = |g: i32| {
        let f = g as f32 / cell as f32;
        let i0 = f.floor() as usize;
        let t = f - i0 as f32;
        (i0.min(n - 2), t * t * (3.0 - 2.0 * t))
    };
    let cols: Vec<(usize, f32)> = (0..WORLD_TILES).map(axis).collect();
    let rows: Vec<(usize, f32)> = (0..WORLD_TILES).map(axis).collect();
    let mut out = vec![0.0f32; (WORLD_TILES * WORLD_TILES) as usize];
    for (gy, &(y0, sy)) in rows.iter().enumerate() {
        let (r0, r1) = (y0 * n, (y0 + 1) * n);
        let base = gy * WORLD_TILES as usize;
        for (gx, &(x0, sx)) in cols.iter().enumerate() {
            let top = lat[r0 + x0] * (1.0 - sx) + lat[r0 + x0 + 1] * sx;
            let bot = lat[r1 + x0] * (1.0 - sx) + lat[r1 + x0 + 1] * sx;
            out[base + gx] = top * (1.0 - sy) + bot * sy;
        }
    }
    out
}

const TILT: f32 = 0.2618; // grid permukiman miring ~15 derajat

// stempel cakram jalan; jalan menimpa air = jembatan, menimpa pohon/
// ladang/batu; tidak menimpa bangunan (rumah digenerate sesudah jalan,
// hub kampus distempel terakhir).
fn stamp(w: &mut PcgWorld, cx: f32, cy: f32, r: f32, kind: u8) {
    let (x0, x1) = ((cx - r).floor() as i32, (cx + r).ceil() as i32);
    let (y0, y1) = ((cy - r).floor() as i32, (cy + r).ceil() as i32);
    for ty in y0..=y1 {
        for tx in x0..=x1 {
            let (dx, dy) = (tx as f32 - cx, ty as f32 - cy);
            if dx * dx + dy * dy <= r * r + 0.5 {
                let cur = w.tile(tx, ty);
                if cur != TK_HOUSE && cur != TK_LANDMARK && cur != TK_CAMPUS {
                    w.set(tx, ty, kind);
                }
            }
        }
    }
}

// random-walk terarah: heading dibelokkan halus + bias sudut grid
// miring 15 derajat, mengejar target; dipakai jalan utama & desa.
fn walk_road(w: &mut PcgWorld, rng: &mut SplitMix64, from: (f32, f32),
             to: (f32, f32), width: f32, kind: u8, wobble: f32) {
    let (mut x, mut y) = from;
    let mut heading = (to.1 - from.1).atan2(to.0 - from.0);
    // batas langkah menurut jarak (~2x garis lurus): walker yang
    // mengorbit target tidak menstempel spiral jalan tanpa henti
    let dist0 = ((to.0 - from.0).powi(2) + (to.1 - from.1).powi(2)).sqrt();
    let max_steps = (dist0 / 1.4 * 2.0) as usize + 60;
    for _ in 0..max_steps {
        stamp(w, x, y, width, kind);
        let (dx, dy) = (to.0 - x, to.1 - y);
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < 3.0 { break; }
        let want = dy.atan2(dx);
        // bias ke arah grid miring terdekat (kelipatan 45 + 15 derajat)
        let step = std::f32::consts::FRAC_PI_4;
        let snapped = ((want - TILT) / step).round() * step + TILT;
        // dekat target bias grid dilepas bertahap ke arah target
        // asli: snap murni di dekat target membuat heading berbalik
        // dan walker mengelilingi target sambil menstempel spiral
        let near = (1.0 - dist / 48.0).clamp(0.0, 1.0);
        let mut diff = want - snapped;
        while diff > std::f32::consts::PI { diff -= std::f32::consts::TAU; }
        while diff < -std::f32::consts::PI { diff += std::f32::consts::TAU; }
        let desired = snapped + diff * near;
        let mut diff = desired - heading;
        while diff > std::f32::consts::PI { diff -= std::f32::consts::TAU; }
        while diff < -std::f32::consts::PI { diff += std::f32::consts::TAU; }
        heading += diff.clamp(-0.10, 0.10)
            + (rng.f32() - 0.5) * wobble * (1.0 - near * 0.7);
        x += heading.cos() * 1.4;
        y += heading.sin() * 1.4;
        x = x.clamp(-246.0, 246.0);
        y = y.clamp(-246.0, 246.0);
    }
    stamp(w, to.0, to.1, width, kind);
}

pub(crate) fn generate(seed: u64) -> PcgWorld {
    let mut root = SplitMix64::new(seed);
    let mut rng_field = root.child();
    let mut rng_road = root.child();
    let mut rng_node = root.child();
    let mut rng_house = root.child();
    let mut rng_tree = root.child();

    let n = (WORLD_TILES * WORLD_TILES) as usize;
    let mut w = PcgWorld {
        seed, tiles: vec![TK_GRASS; n], biome: vec![0; n],
        buildings: Vec::new(), doors: Default::default(), nodes: Vec::new(),
        stats: PcgStats::default(), reachable_ok: false,
        reachable: vec![0; n.div_ceil(64)],
    };

    // ---- field biome: elevasi naik ke timur (bukit/hutan inferensi),
    // kelembapan menentukan hutan; selatan ladang. Palet 5 biome lama:
    // 0 rumput, 1 hutan, 2 kering/ladang, 3 puncak berkabut, 4 gunung.
    let elev_n = noise_field(&mut rng_field, 28);
    let moist_n = noise_field(&mut rng_field, 36);
    let field_n = noise_field(&mut rng_field, 20);
    for gy in 0..WORLD_TILES {
        for gx in 0..WORLD_TILES {
            let i = (gy * WORLD_TILES + gx) as usize;
            let (tx, ty) = (gx - WORLD_HALF, gy - WORLD_HALF);
            let east = (gx as f32 / WORLD_TILES as f32).powf(1.6);
            let d2 = tx * tx + ty * ty;
            let hub_flat = if d2 > 8100 { 1.0 }
                else { ((d2 as f32).sqrt() / 90.0).clamp(0.25, 1.0) };
            let elev = (elev_n[i] * 0.52 + east * 0.46)
                * hub_flat;
            let moist = moist_n[i] + if ty > 60 { 0.08 } else { 0.0 };
            w.biome[i] = if elev > 0.92 { 3 }
                else if elev > 0.74 { 4 }
                else if moist > 0.60 && elev > 0.30 { 1 }
                else if ty > 90 && field_n[i] > 0.42 { 2 }
                else { 0 };
            if ty > 70 && field_n[i] > 0.46 && elev < 0.7 {
                w.tiles[i] = TK_FIELD; // sawah/ladang selatan
            }
            if elev > 0.97 && moist_n[i] > 0.35 {
                w.tiles[i] = TK_ROCK; // singkapan batu bukit timur
            }
        }
    }

    // ---- sungai random-walk utara->selatan di barat-tengah hub,
    // lebar 2-3 tile; jalan yang menyeberang jadi jembatan.
    {
        let base_x = rng_road.range_i32(-95, -55) as f32;
        let mut x = base_x;
        let mut heading = std::f32::consts::FRAC_PI_2;
        let mut y = -248.0f32;
        while y < 248.0 {
            stamp(&mut w, x, y, 1.3, TK_WATER);
            // berkelok: tarik halus ke garis tengah bergelombang
            let target_x = base_x + (y * 0.018).sin() * 30.0;
            heading += (rng_road.f32() - 0.5) * 0.22 + (target_x - x) * 0.0016;
            heading = heading.clamp(0.85, 2.3);
            x += heading.cos() * 1.6;
            y += heading.sin().abs() * 1.6 + 0.4;
            x = x.clamp(-180.0, 30.0);
        }
        // anak sungai dari bukit timur menuju sungai utama (dua segmen)
        walk_road(&mut w, &mut rng_road, (235.0, -130.0), (70.0, -95.0), 0.7, TK_WATER, 0.16);
        walk_road(&mut w, &mut rng_road, (70.0, -95.0), (base_x - 55.0, -20.0), 0.7, TK_WATER, 0.16);
    }
    // irigasi lurus di zona ladang selatan (saluran referensi 11 km)
    for k in 0..7 {
        let ty = 105 + k * 21 + rng_road.range_i32(-4, 5);
        for tx in -240..150 {
            if w.tile(tx, ty) == TK_FIELD {
                w.set(tx, ty, TK_WATER);
            }
        }
    }
    for k in 0..5 {
        let tx = -190 + k * 55 + rng_road.range_i32(-6, 7);
        for ty in 95..245 {
            if w.tile(tx, ty) == TK_FIELD {
                w.set(tx, ty, TK_WATER);
            }
        }
    }

    // ---- node desa: 14 titik, bias barat/barat laut, timur laut
    // kosong; 2 node tenggara renggang (kuadran TS referensi).
    let mut attempts = 0;
    while w.nodes.len() < 14 && attempts < 4000 {
        attempts += 1;
        let se = w.nodes.len() >= 12;
        let (x, y) = if se {
            (rng_node.range_i32(50, 165), rng_node.range_i32(45, 185))
        } else {
            // bias barat: x condong negatif, y condong utara
            let x = -235 + (rng_node.f32().powf(1.35) * 300.0) as i32;
            let y = -235 + (rng_node.f32().powf(1.2) * 400.0) as i32;
            (x, y)
        };
        if x > 45 && y < -35 { continue; } // timur laut kosong
        if x * x + y * y < 85 * 85 { continue; } // kampus lahan terbuka
        if w.nodes.iter().any(|&(nx, ny, _)| (nx - x).pow(2) + (ny - y).pow(2) < 52 * 52) {
            continue;
        }
        let r = rng_node.range_i32(17, 33);
        w.nodes.push((x, y, r));
    }

    // ---- jalan utama (referensi: spine Habibie T-B lewat kampus,
    // Kasmat Lahay U-S barat, Zainal Umar Sidiki T-B utara)
    let spine_y = 10.0;
    let (sy_w, sy_e) = (rng_road.range_i32(-14, 15) as f32,
                        rng_road.range_i32(-20, 21) as f32);
    walk_road(&mut w, &mut rng_road, (-248.0, spine_y + sy_w),
        (0.0, spine_y), 1.6, TK_ROAD, 0.05);
    walk_road(&mut w, &mut rng_road, (0.0, spine_y),
        (248.0, spine_y + sy_e), 1.6, TK_ROAD, 0.05);
    let west_x = -150.0 + rng_road.range_i32(-25, 26) as f32;
    walk_road(&mut w, &mut rng_road, (west_x, -248.0), (west_x + 8.0, spine_y), 1.4, TK_ROAD, 0.05);
    walk_road(&mut w, &mut rng_road, (west_x + 8.0, spine_y), (west_x - 6.0, 248.0), 1.4, TK_ROAD, 0.05);
    let north_y = -155.0 + rng_road.range_i32(-25, 26) as f32;
    walk_road(&mut w, &mut rng_road, (-248.0, north_y), (west_x, north_y + 6.0), 1.4, TK_ROAD, 0.05);
    let ny_e = rng_road.range_i32(-16, 17) as f32;
    walk_road(&mut w, &mut rng_road, (west_x, north_y + 6.0),
        (215.0, north_y + ny_e), 1.4, TK_ROAD, 0.05);

    // jalan desa: node -> titik terdekat di spine/jalan barat/utara
    // (aproksimasi garis), lebar 1-2 tile.
    let nodes = w.nodes.clone();
    for &(nx, ny, _) in &nodes {
        let cands = [(nx as f32, spine_y), (west_x, ny as f32), (nx as f32, north_y)];
        let target = cands.iter().copied()
            .min_by_key(|&(cx, cy)| ((cx - nx as f32).powi(2) + (cy - ny as f32).powi(2)) as i32)
            .unwrap_or((0.0, spine_y));
        walk_road(&mut w, &mut rng_road, (nx as f32, ny as f32), target, 1.0, TK_PATH, 0.09);
    }

    // gang internal node: grid miring 15 derajat, spasi ~7 tile
    let (cos_t, sin_t) = (TILT.cos(), TILT.sin());
    for &(nx, ny, r) in &nodes {
        for ty in ny - r..=ny + r {
            for tx in nx - r..=nx + r {
                let (dx, dy) = ((tx - nx) as f32, (ty - ny) as f32);
                if dx * dx + dy * dy > (r as f32).powi(2) { continue; }
                let u = dx * cos_t + dy * sin_t;
                let v = -dx * sin_t + dy * cos_t;
                if u.rem_euclid(7.0) < 1.0 || v.rem_euclid(14.0) < 1.0 {
                    let cur = w.tile(tx, ty);
                    if cur == TK_GRASS || cur == TK_FIELD {
                        w.set(tx, ty, TK_PATH);
                    }
                }
            }
        }
    }

    // ---- landmark masjid per klaster besar + rumah-rumah.
    // Footprint median referensi 165 m2 ~ 1,3 tile: mayoritas 1x1,
    // sebagian 2x1/1x2/2x2, jarang 3x2. Densitas jatuh dari pusat
    // node; rumah menempel gang/jalan seperti permukiman nyata.
    for &(nx, ny, r) in &nodes {
        if r >= 23 {
            // pusat node bisa di sungai/jalan utama/batu: coba offset
            // di sekitar pusat sebelum menyerah, landmark tidak boleh
            // berdiri di air atau memutus jalan utama (place_building
            // menolak tile itu untuk landmark) dan tidak boleh hilang
            // diam-diam di batu bukit
            let mut placed: Option<(i32, i32)> = None;
            for (ox, oy) in [(0, 0), (-4, 0), (4, 0), (0, -4), (0, 4),
                             (-4, -4), (4, -4), (-4, 4), (4, 4),
                             (-7, 0), (7, 0), (0, -7), (0, 7),
                             (-7, -7), (7, 7)] {
                if place_building(&mut w, nx - 1 + ox, ny - 1 + oy,
                                  3, 3, TK_LANDMARK, 0, true) {
                    placed = Some((nx + ox, ny + oy));
                    break;
                }
            }
            if let Some((cx, cy)) = placed {
                for dy in -3i32..=3 {
                    for dx in -3i32..=3 {
                        if dx.abs() == 3i32 || dy.abs() == 3i32 {
                            let cur = w.tile(cx + dx, cy + dy);
                            if cur == TK_GRASS || cur == TK_FIELD {
                                w.set(cx + dx, cy + dy, TK_PATH);
                            }
                        }
                    }
                }
            }
        }
        let tries = (r * r * 17 / 20) as usize;
        for _ in 0..tries {
            let a = rng_house.f32() * std::f32::consts::TAU;
            let d = (rng_house.f32().powf(0.65)) * r as f32;
            let (hx, hy) = (nx + (a.cos() * d) as i32, ny + (a.sin() * d) as i32);
            let falloff = 1.0 - d / (r as f32 + 6.0);
            if !rng_house.chance(0.25 + falloff * 0.75) { continue; }
            let (bw, bh) = match rng_house.below(100) {
                0..=54 => (1, 1),
                55..=74 => (2, 1),
                75..=89 => (1, 2),
                90..=96 => (2, 2),
                _ => (3, 2),
            };
            // bonus menempel jalan/gang; jauh dari jalan jarang lolos
            let near_road = (-2..=2).any(|dy| (-2..=2).any(|dx| {
                matches!(w.tile(hx + dx, hy + dy), TK_PATH | TK_ROAD)
            }));
            if !near_road && !rng_house.chance(0.18) { continue; }
            let variant = rng_house.below(3) as u8;
            place_building(&mut w, hx, hy, bw, bh, TK_HOUSE, variant, false);
        }
    }
    // rumah renggang sepanjang spine di luar node (permukiman tepi jalan)
    for _ in 0..260 {
        let hx = rng_house.range_i32(-240, 120);
        let hy = spine_y as i32 + rng_house.range_i32(-9, 10);
        if hx * hx + hy * hy < 70 * 70 { continue; }
        if (-2..=2).any(|dy| matches!(w.tile(hx, hy + dy), TK_ROAD)) {
            let variant = rng_house.below(3) as u8;
            place_building(&mut w, hx, hy, 1, 1, TK_HOUSE, variant, false);
        }
    }

    // ---- pohon: hash koordinat + seed membaca densitas field biome
    // (hutan rapat, gunung sedang, rumput jarang, ladang hampir tidak)
    for ty in -WORLD_HALF..WORLD_HALF {
        for tx in -WORLD_HALF..WORLD_HALF {
            let i = ((ty + WORLD_HALF) * WORLD_TILES + tx + WORLD_HALF) as usize;
            if w.tiles[i] != TK_GRASS { continue; }
            if tx * tx + ty * ty < 55 * 55 { continue; } // lahan kampus terbuka
            let density = match w.biome[i] {
                1 => 17, 4 => 9, 3 => 4, 2 => 2, _ => 5,
            };
            let mut h = seed ^ ((tx as u64) << 32) ^ (ty as u32 as u64);
            h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            let h = (h ^ (h >> 27)) % 100;
            if h < density { w.tiles[i] = TK_TREE; }
        }
    }
    let _ = &mut rng_tree; // child-seed pohon: hash per tile di atas

    // ---- hub kampus buatan tangan di atas grid PCG (landmark cerita):
    // pelataran, 3 gedung utama (bekas rumah desa, koordinat sama
    // supaya NPC/spawn/kolam tetap), gedung tambahan, kolam pancing
    // tenggara, sumur, pagar dengan celah jalan.
    stamp_hub(&mut w);

    // perbatasan dunia: cincin batu 2 tile
    for t in -WORLD_HALF..WORLD_HALF {
        for k in 0..2 {
            w.set(t, -WORLD_HALF + k, TK_ROCK);
            w.set(t, WORLD_HALF - 1 - k, TK_ROCK);
            w.set(-WORLD_HALF + k, t, TK_ROCK);
            w.set(WORLD_HALF - 1 - k, t, TK_ROCK);
        }
    }

    // ---- validasi flood-fill dari spawn; node tak terjangkau
    // diperbaiki dengan mengukir jalan desa ke spine (repair, skill
    // procedural-gen: validate -> repair, bukan reject). Tile keluar
    // bangunan juga wajib terjangkau: klaster rumah bisa tertutup
    // sungai/pohon/rumah lain walau pusat nodenya terjangkau, dan
    // pemain yang fast-travel masuk kantong itu keluar ke tempat
    // yang tidak bisa ditinggalkan jalan kaki.
    for iter in 0..4 {
        let seen = flood(&w, crate::SPAWN_TILE);
        let bad: Vec<(i32, i32, i32)> = nodes.iter().copied()
            .filter(|&(nx, ny, _)| !ring_reachable(&w, &seen, nx, ny))
            .collect();
        let bad_exits: Vec<Building> = w.buildings.iter().copied()
            .filter(|b| {
                let (ex, ey) = make_interior(seed, *b, &w).exit_outside;
                !idx(ex, ey).map_or(false, |i| seen[i])
            })
            .collect();
        // pintu wajib bisa dimasuki: tile selatan pintu (satu-satunya
        // jalan masuk bangunan lebar) harus bisa diinjak + terjangkau
        // spawn; kalau tidak, masjid/warung/penghuni/quest bangunan
        // itu tidak bisa diakses selamanya di seed ini
        let bad_doors: Vec<Building> = w.buildings.iter().copied()
            .filter(|b| !door_enterable(&w, &seen, b))
            .collect();
        if bad.is_empty() && bad_exits.is_empty() && bad_doors.is_empty() {
            w.reachable_ok = true; break;
        }
        for (nx, ny, nr) in bad {
            if iter < 2 {
                // seed + target bervariasi per iterasi: seed sama
                // menggambar rute persis sama dan tidak mengubah apa
                // pun bila strip bangunan menghalangi
                let mut rng_fix = SplitMix64::new(
                    seed ^ (nx as u64) << 16 ^ ny as u32 as u64
                    ^ (iter as u64) << 40);
                let target = if iter == 0 {
                    (nx as f32, spine_y)
                } else { (west_x, ny as f32) };
                walk_road(&mut w, &mut rng_fix, (nx as f32, ny as f32),
                    target, 1.2, TK_PATH, 0.03);
            } else {
                // jalan terakhir: ukir gang Dijkstra dari tile bebas
                // terdekat pusat node ke tile terjangkau (menembus
                // pohon/air, rumah tetangga roboh) -- konektivitas
                // node tidak bergantung keberuntungan random-walk
                let start = (-nr..=nr).flat_map(|dy| (-nr..=nr)
                    .map(move |dx| (nx + dx, ny + dy)))
                    .filter(|&(tx, ty)| walkable(&w, tx, ty))
                    .min_by_key(|&(tx, ty)| (tx - nx).pow(2)
                        + (ty - ny).pow(2))
                    .unwrap_or((nx, ny));
                carve_to_seen(&mut w, &seen, start, None);
            }
        }
        for b in bad_exits {
            if !w.buildings.contains(&b) { continue; }
            let exit = make_interior(seed, b, &w).exit_outside;
            carve_to_seen(&mut w, &seen, exit, Some(&b));
        }
        for b in bad_doors {
            if !w.buildings.contains(&b) { continue; }
            let (sx, sy) = door_south(&b);
            // rumah tetangga menutup tile selatan pintu: robohkan
            // utuh (footprint jadi rumput, bukan tile rumah sisa)
            if w.tile(sx, sy) == TK_HOUSE {
                if let Some(hb) = w.buildings.iter().copied().find(|h| {
                    h.kind == TK_HOUSE && *h != b
                        && (h.x..h.x + h.w).contains(&sx)
                        && (h.y..h.y + h.h).contains(&sy)
                }) {
                    demolish(&mut w, &hb);
                }
            }
            // landmark/kampus tidak pernah dirobohkan; bila tile
            // selatan pintu itu landmark/kampus, reachable_ok akhir
            // akan false dan sweep menangkapnya (tidak terjadi di
            // penempatan sekarang: node berjauhan, hub bersih)
            if matches!(w.tile(sx, sy), TK_LANDMARK | TK_CAMPUS) {
                continue;
            }
            carve_to_seen(&mut w, &seen, (sx, sy), Some(&b));
        }
    }
    // flood terakhir: verdict reachable_ok + bitset untuk query
    // tujuan fast travel/quest/spawn selama permainan
    {
        let seen = flood(&w, crate::SPAWN_TILE);
        w.reachable_ok = nodes.iter()
            .all(|&(nx, ny, _)| ring_reachable(&w, &seen, nx, ny))
            && w.buildings.iter().all(|b| {
                let (ex, ey) = make_interior(seed, *b, &w).exit_outside;
                idx(ex, ey).map_or(false, |i| seen[i])
                    && door_enterable(&w, &seen, b)
            });
        for (i, &v) in seen.iter().enumerate() {
            if v { w.reachable[i / 64] |= 1u64 << (i % 64); }
        }
    }

    w.doors = w.buildings.iter().map(door_tile).collect();
    // statistik dunia contoh
    for &t in &w.tiles {
        match t {
            TK_ROAD => w.stats.road_tiles += 1,
            TK_PATH => w.stats.path_tiles += 1,
            TK_TREE => w.stats.trees += 1,
            TK_WATER => w.stats.water_tiles += 1,
            TK_FIELD => w.stats.field_tiles += 1,
            _ => {}
        }
    }
    w.stats.houses = w.buildings.iter().filter(|b| b.kind == TK_HOUSE).count();
    w.stats.landmarks = w.buildings.iter().filter(|b| b.kind == TK_LANDMARK).count();
    w.stats.nodes = w.nodes.len();
    w
}

fn place_building(w: &mut PcgWorld, x: i32, y: i32, bw: i32, bh: i32,
                  kind: u8, variant: u8, force: bool) -> bool {
    // footprint tidak boleh menyentuh cincin batu perbatasan (2 tile):
    // cincin distempel sesudah bangunan dan akan menimpa tile-nya,
    // menyisakan bangunan terdaftar dengan tile batu (invariant
    // tile<->bangunan di sweep) dan pintu yang tidak bisa dimasuki
    if x < -WORLD_HALF + 2 || y < -WORLD_HALF + 2
        || x + bw > WORLD_HALF - 2 || y + bh > WORLD_HALF - 2 {
        return false;
    }
    for ty in y..y + bh {
        for tx in x..x + bw {
            let cur = w.tile(tx, ty);
            let ok = if force {
                !matches!(cur, TK_HOUSE | TK_LANDMARK | TK_CAMPUS | TK_ROCK)
                    // landmark paksa tetap tidak di air/jalan utama
                    && !(kind == TK_LANDMARK
                         && matches!(cur, TK_WATER | TK_ROAD))
            } else {
                matches!(cur, TK_GRASS | TK_FIELD)
            };
            if !ok { return false; }
        }
    }
    // pintu tidak boleh menghadap landmark/kampus (tidak bisa
    // dirobohkan saat repair), dan footprint tidak boleh menutup
    // tile selatan pintu landmark/kampus/bangunan lain bila yang
    // ditempatkan landmark/kampus; rumah-vs-rumah ditangani repair
    // validasi (robohkan tetangga). Tanpa ini rumah yang menempel
    // utara masjid pintunya masuk tile masjid = tidak bisa dimasuki.
    if matches!(w.tile(x + bw / 2, y + bh), TK_LANDMARK | TK_CAMPUS) {
        return false;
    }
    if w.buildings.iter().any(|b| {
        (b.kind != TK_HOUSE || kind != TK_HOUSE) && {
            let (sx, sy) = door_south(b);
            (x..x + bw).contains(&sx) && (y..y + bh).contains(&sy)
        }
    }) {
        return false;
    }
    // jangan menempel rapat bangunan lain di semua sisi (gang napas)
    if !force && (y - 1..=y + bh).any(|ty| (x - 1..=x + bw).any(|tx| {
        matches!(w.tile(tx, ty), TK_HOUSE | TK_LANDMARK)
    })) && bw * bh > 1 {
        return false;
    }
    for ty in y..y + bh {
        for tx in x..x + bw { w.set(tx, ty, kind); }
    }
    w.buildings.push(Building { x, y, w: bw, h: bh, kind, variant });
    true
}

fn stamp_hub(w: &mut PcgWorld) {
    // bersihkan lahan kampus, pelataran + jalan setapak silang
    for ty in -13..=15 {
        for tx in -12..=30 {
            w.set(tx, ty, TK_GRASS);
            if let Some(i) = idx(tx, ty) { w.biome[i] = 0; }
        }
    }
    for ty in -2..=8 {
        for tx in -4..=24 {
            if ty == 0 || tx == 5 || tx == 12 || ty == 8 {
                w.set(tx, ty, TK_PLAZA);
            }
        }
    }
    // spine jalan utama lewat tepi selatan kampus
    for ty in 9..=11 {
        for tx in -30..=40 { w.set(tx, ty, TK_ROAD); }
    }
    for ty in 8..=11 { w.set(5, ty, TK_PLAZA); } // gerbang kampus
    // gedung kampus: 3 utama koordinat rumah desa lama + tambahan
    for (i, &(hx, hy)) in crate::HOUSES.iter().enumerate() {
        place_building(w, hx, hy, 3, 2, TK_CAMPUS, i as u8, true);
    }
    place_building(w, -9, -9, 6, 3, TK_CAMPUS, 1, true);
    place_building(w, 20, -9, 6, 3, TK_CAMPUS, 2, true);
    place_building(w, -9, 3, 4, 3, TK_CAMPUS, 0, true);
    place_building(w, 24, -3, 4, 3, TK_LANDMARK, 0, true); // masjid kampus
    // kolam pancing tenggara hub (Ibu Sari: "kolam di tenggara")
    for ty in 2..=10 {
        for tx in 15..=27 {
            let (dx, dy) = ((tx - 21) as f32 / 5.5, (ty - 6) as f32 / 3.4);
            if dx * dx + dy * dy <= 1.0 { w.set(tx, ty, TK_WATER); }
        }
    }
    // pohon hias kampus + sumur + pagar celah jalan (koordinat lama)
    for &(tx, ty) in &[(6, -5), (17, -5), (-2, 3), (22, -2), (-6, -6), (28, 7)] {
        if w.tile(tx, ty) == TK_GRASS { w.set(tx, ty, TK_TREE); }
    }
    w.set(12, 2, TK_WELL);
    for &fy in &[-1i32, 3] {
        for tx in -2..=19 {
            if w.tile(tx, fy) == TK_GRASS
                && crate::hash2(tx, fy) % 3 != 0
                && !crate::NPCS.contains(&(tx, fy)) {
                w.set(tx, fy, TK_FENCE);
            }
        }
    }
    // NPC tile bebas padat lewat solid(); pastikan tanahnya plaza
    for &(nx, ny) in crate::NPCS.iter() { w.set(nx, ny, TK_PLAZA); }
    w.set(crate::SPAWN_TILE.0, crate::SPAWN_TILE.1, TK_PLAZA);
    w.set(crate::SPAWN_TILE.0 - 1, crate::SPAWN_TILE.1, TK_PLAZA);
}

fn walkable(w: &PcgWorld, tx: i32, ty: i32) -> bool {
    !matches!(w.tile(tx, ty),
        TK_WATER | TK_TREE | TK_HOUSE | TK_LANDMARK | TK_CAMPUS
        | TK_ROCK | TK_FENCE | TK_WELL)
        && !crate::NPCS.contains(&(tx, ty))
}

fn flood(w: &PcgWorld, from: (i32, i32)) -> Vec<bool> {
    let walk: Vec<bool> = w.tiles.iter().map(|&t| !matches!(t,
        TK_WATER | TK_TREE | TK_HOUSE | TK_LANDMARK | TK_CAMPUS
        | TK_ROCK | TK_FENCE | TK_WELL)).collect();
    let mut seen = vec![false; walk.len()];
    let mut stack = vec![from];
    if let Some(i) = idx(from.0, from.1) { seen[i] = true; }
    while let Some((x, y)) = stack.pop() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if let Some(i) = idx(nx, ny) {
                if !seen[i] && walk[i] && !crate::NPCS.contains(&(nx, ny)) {
                    seen[i] = true;
                    stack.push((nx, ny));
                }
            }
        }
    }
    seen
}

fn ring_reachable(w: &PcgWorld, seen: &[bool], nx: i32, ny: i32) -> bool {
    (-4..=4).any(|dy| (-4..=4).any(|dx| {
        let (x, y) = (nx + dx, ny + dy);
        walkable(w, x, y) && idx(x, y).map_or(false, |i| seen[i])
    }))
}

fn door_south(b: &Building) -> (i32, i32) {
    (door_tile(b).0, b.y + b.h) // tile tepat di selatan pintu
}
fn door_enterable(w: &PcgWorld, seen: &[bool], b: &Building) -> bool {
    let (x, y) = door_south(b);
    walkable(w, x, y) && idx(x, y).map_or(false, |i| seen[i])
}
// robohkan rumah utuh: footprint jadi rumput + hapus dari daftar
// (toko/penghuni/quest diturunkan dari daftar sesudah generate)
fn demolish(w: &mut PcgWorld, b: &Building) {
    for ty in b.y..b.y + b.h {
        for tx in b.x..b.x + b.w {
            if w.tile(tx, ty) == TK_HOUSE { w.set(tx, ty, TK_GRASS); }
        }
    }
    w.buildings.retain(|x| x != b);
}

// ukir gang dari tile keluar yang terkantong ke tile terjangkau
// terdekat: Dijkstra menembus tile non-bangunan (pohon/air/pagar/
// batu jadi gang/jembatan). Kantong yang terkepung cincin rumah
// tidak bisa ditembus BFS biasa, jadi menembus rumah tetangga
// berbiaya tinggi dan rumah yang tertembus dirobohkan dari daftar
// bangunan (toko/penghuni/quest diturunkan dari daftar sesudah
// generate, jadi tidak ada referensi basi). Bangunan sendiri dan
// landmark/kampus tidak pernah ditembus.
fn carve_to_seen(w: &mut PcgWorld, seen: &[bool], from: (i32, i32),
                 own: Option<&Building>) {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let n = (WORLD_TILES * WORLD_TILES) as usize;
    let mut parent = vec![-1i32; n];
    let mut cost = vec![i32::MAX; n];
    let mut heap = BinaryHeap::new();
    let Some(start) = idx(from.0, from.1) else { return };
    parent[start] = start as i32;
    cost[start] = 0;
    heap.push(Reverse((0i32, start)));
    let mut goal: Option<usize> = None;
    while let Some(Reverse((c, i))) = heap.pop() {
        if c != cost[i] { continue; }
        if seen[i] { goal = Some(i); break; }
        let (x, y) = (i as i32 % WORLD_TILES - WORLD_HALF,
                      i as i32 / WORLD_TILES - WORLD_HALF);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            let Some(ni) = idx(nx, ny) else { continue };
            if own.map_or(false, |o| (o.x..o.x + o.w).contains(&nx)
                && (o.y..o.y + o.h).contains(&ny)) { continue; }
            let step = match w.tile(nx, ny) {
                TK_LANDMARK | TK_CAMPUS => continue,
                TK_HOUSE => 100, // robohkan rumah tetangga: jalan terakhir
                _ if crate::NPCS.contains(&(nx, ny)) => continue,
                _ => 1,
            };
            if c + step < cost[ni] {
                cost[ni] = c + step;
                parent[ni] = i as i32;
                heap.push(Reverse((cost[ni], ni)));
            }
        }
    }
    let Some(mut cur) = goal else { return };
    let mut route = Vec::new();
    loop {
        route.push(cur);
        if cur == start { break; }
        cur = parent[cur] as usize;
    }
    for &i in &route {
        let (tx, ty) = (i as i32 % WORLD_TILES - WORLD_HALF,
                        i as i32 / WORLD_TILES - WORLD_HALF);
        let own_tile = own.map_or(false, |o|
            (o.x..o.x + o.w).contains(&tx)
            && (o.y..o.y + o.h).contains(&ty));
        if !own_tile && !matches!(w.tile(tx, ty),
            TK_ROAD | TK_PATH | TK_PLAZA | TK_LANDMARK | TK_CAMPUS) {
            w.set(tx, ty, TK_PATH);
        }
    }
    // rumah yang tile-nya tertembus gang dirobohkan UTUH: seluruh
    // footprint dibersihkan (rute jadi gang, sisanya rumput), bukan
    // hanya tile rute -- sisa footprint yang tertinggal menggambar
    // rumput tapi tetap menghalangi gerak/proyektil (dinding tak
    // terlihat). Invariant tile<->bangunan dibuktikan sweep.
    let route_tiles: std::collections::HashSet<(i32, i32)> = route.iter()
        .map(|&i| (i as i32 % WORLD_TILES - WORLD_HALF,
                   i as i32 / WORLD_TILES - WORLD_HALF)).collect();
    let demolished: Vec<Building> = w.buildings.iter().copied()
        .filter(|b| b.kind == TK_HOUSE && (b.y..b.y + b.h).any(|ty|
            (b.x..b.x + b.w).any(|tx| route_tiles.contains(&(tx, ty)))))
        .collect();
    for b in &demolished {
        for ty in b.y..b.y + b.h {
            for tx in b.x..b.x + b.w {
                if w.tile(tx, ty) == TK_HOUSE
                    && !route_tiles.contains(&(tx, ty)) {
                    w.set(tx, ty, TK_GRASS);
                }
            }
        }
    }
    w.buildings.retain(|b| !demolished.contains(b));
}

// ---- akses global per-thread: query tile lama (solid/is_water/...)
// membaca grid ini tanpa mengoper referensi ke semua call site.
// Thread-local: tes paralel tiap thread punya dunianya sendiri.
thread_local! {
    static WORLD: RefCell<Option<Rc<PcgWorld>>> = const { RefCell::new(None) };
}

// generate + fallback: reachable_ok false tidak boleh diabaikan
// diam-diam saat game jalan (desa tak terjangkau tanpa tanda);
// coba seed turunan deterministik sampai valid. Sweep 200 seed
// membuktikan jalur ini tidak terpakai di seed yang dites.
fn generate_ok(seed: u64) -> PcgWorld {
    let mut w = generate(seed);
    let mut tries = 0;
    while !w.reachable_ok && tries < 8 {
        tries += 1;
        w = generate(seed ^ 0x9E37_79B9_7F4A_7C15u64.wrapping_mul(tries));
    }
    w
}

pub(crate) fn pcg_init(seed: u64) {
    WORLD.with(|w| *w.borrow_mut() = Some(Rc::new(generate_ok(seed))));
}

pub(crate) fn with_world<R>(f: impl FnOnce(&PcgWorld) -> R) -> R {
    WORLD.with(|cell| {
        if cell.borrow().is_none() {
            *cell.borrow_mut() = Some(Rc::new(generate_ok(DEFAULT_SEED)));
        }
        let rc = cell.borrow().as_ref().map(Rc::clone);
        match rc {
            Some(world) => f(&world),
            None => f(&generate_ok(DEFAULT_SEED)), // tidak tercapai
        }
    })
}

pub(crate) fn tile_at(tx: i32, ty: i32) -> u8 {
    // di dalam bangunan: query tile membaca ruangan interior
    // (dinding/perabot solid, lantai/keset bebas, luar ruangan batu)
    // supaya gerak/tabrak/proyektil lama bekerja tanpa cabang baru
    let inside = INTERIOR.with(|c| c.borrow().as_ref().map(|i| i.tile(tx, ty)));
    if let Some(t) = inside {
        return match t {
            IN_WALL | IN_PROP => TK_HOUSE,
            _ => TK_PLAZA,
        };
    }
    with_world(|w| w.tile(tx, ty))
}
pub(crate) fn is_door_tile(tx: i32, ty: i32) -> bool {
    with_world(|w| w.doors.contains(&(tx, ty)))
}
thread_local! {
    static INTERIOR: RefCell<Option<Rc<Interior>>> = const { RefCell::new(None) };
}
pub(crate) fn set_interior(i: Option<Interior>) {
    INTERIOR.with(|c| *c.borrow_mut() = i.map(Rc::new));
}

// ---- seed UI (murni, dites): seed pemain 1..=999999999 (0 dicadangkan
// save lama), stepper membungkus, ketik digit maks 9, acak 8 digit
// supaya gampang dibagikan (procedural-gen: seed bisa dibagikan).
pub(crate) const SEED_MAX: u64 = 999_999_999;
pub(crate) fn seed_step(seed: u64, delta: i64) -> u64 {
    let cur = seed.clamp(1, SEED_MAX) as i64 - 1;
    (cur + delta).rem_euclid(SEED_MAX as i64) as u64 + 1
}
pub(crate) fn seed_type(seed: u64, c: char) -> u64 {
    match c {
        '0'..='9' if seed < 100_000_000 =>
            (seed * 10 + (c as u64 - '0' as u64)).max(1),
        '\u{8}' => (seed / 10).max(1), // backspace
        _ => seed.clamp(1, SEED_MAX),
    }
}
pub(crate) fn seed_from_time(nanos: u64) -> u64 {
    let mut rng = SplitMix64::new(nanos ^ 0x4d75_7365_4e4f_6e65);
    10_000_000 + rng.below(90_000_000)
}

// ---- discovery + fast travel (murni): bit0 hub, bit i+1 node i.
// Node ditemukan saat pemain masuk radius node (+margin gang).
pub(crate) fn visited_mark(visited: u32, nodes: &[(i32, i32, i32)],
                           pos_tile: (i32, i32)) -> (u32, Option<usize>) {
    let mut out = visited | 1;
    let mut found = None;
    for (i, &(nx, ny, r)) in nodes.iter().enumerate().take(31) {
        let (dx, dy) = (pos_tile.0 - nx, pos_tile.1 - ny);
        if dx * dx + dy * dy <= (r + 6) * (r + 6) && out & (1u32 << (i + 1)) == 0 {
            out |= 1u32 << (i + 1);
            found = Some(i);
        }
    }
    (out, found)
}
// gerbang keadaan saja: tujuan belum ditemukan kini boleh, tapi
// berbayar (travel_cost); visited menentukan gratis atau tidak.
pub(crate) fn can_fast_travel(_visited: u32, dest: usize, in_combat: bool,
                              in_dialog: bool, inside: bool) -> bool {
    !in_combat && !in_dialog && !inside && dest < 32
}
// ongkos perjalanan cepat (rpg pacing): daerah dijelajahi gratis,
// di luar itu 15 koin + 1 koin per 20 tile jarak. Awal game koin 0
// dan quest antar membayar 12, jadi lompat ke puncak berkabut
// (~250 tile = 28 koin) butuh beberapa quest/jualan dulu; akhir
// game ongkosnya receh dibanding penghasilan quest 14-26.
pub(crate) fn travel_cost(from: (i32, i32), to: (i32, i32),
                          explored_dest: bool) -> i32 {
    // tujuan = posisi sekarang tidak pernah berbayar, walau pemain
    // berdiri di daerah yang belum "dijelajahi" menurut jangkar
    if explored_dest || from == to { return 0; }
    let dx = (to.0 - from.0) as f32;
    let dy = (to.1 - from.1) as f32;
    15 + ((dx * dx + dy * dy).sqrt() / 20.0).ceil() as i32
}
// tile tiba fast travel: hub = pelataran spawn; node = tile jalan/
// tanah terjangkau terdekat dari pusat node (cincin membesar).
pub(crate) fn arrival_tile(w: &PcgWorld, dest: usize) -> (i32, i32) {
    if dest == 0 { return crate::SPAWN_TILE; }
    let Some(&(nx, ny, _)) = w.nodes.get(dest - 1) else {
        return crate::SPAWN_TILE;
    };
    for r in 0..40i32 {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r { continue; }
                let (x, y) = (nx + dx, ny + dy);
                // wajib terhubung jalan kaki ke spawn, bukan cuma
                // bisa diinjak (kantong tertutup rumah/pohon)
                if walkable(w, x, y) && w.is_reachable(x, y) {
                    return (x, y);
                }
            }
        }
    }
    crate::SPAWN_TILE
}

// ---- interior bangunan (murni): satu ruangan diskala footprint,
// pintu di sisi selatan, keset keluar di dinding bawah. Perabot
// menempel dinding (deterministik dari seed+koordinat bangunan)
// supaya jalur keset->tengah selalu bebas (level-design: tidak ada
// soft-lock; flood-fill di tes membuktikan).
pub(crate) const IN_FLOOR: u8 = 0;
pub(crate) const IN_WALL: u8 = 1;
pub(crate) const IN_PROP: u8 = 2;
pub(crate) const IN_MAT: u8 = 3;
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Interior {
    pub(crate) building: Building,
    pub(crate) w: i32, pub(crate) h: i32,
    pub(crate) tiles: Vec<u8>,
    pub(crate) door: (i32, i32),      // tile pintu di dunia luar
    pub(crate) exit_outside: (i32, i32), // tile tiba sesudah keluar
}
impl Interior {
    pub(crate) fn tile(&self, tx: i32, ty: i32) -> u8 {
        if (0..self.w).contains(&tx) && (0..self.h).contains(&ty) {
            self.tiles[(ty * self.w + tx) as usize]
        } else { IN_WALL }
    }
    pub(crate) fn mat_tile(&self) -> (i32, i32) { (self.w / 2, self.h - 2) }
}
pub(crate) fn door_tile(b: &Building) -> (i32, i32) {
    (b.x + b.w / 2, b.y + b.h - 1) // tengah sisi selatan bangunan
}
pub(crate) fn make_interior(seed: u64, b: Building, w: &PcgWorld) -> Interior {
    let iw = (b.w * 3).clamp(6, 14);
    let ih = (b.h * 3).clamp(5, 10);
    let mut tiles = vec![IN_FLOOR; (iw * ih) as usize];
    for ty in 0..ih {
        for tx in 0..iw {
            if tx == 0 || ty == 0 || tx == iw - 1 || ty == ih - 1 {
                tiles[(ty * iw + tx) as usize] = IN_WALL;
            }
        }
    }
    // perabot dinding: hash deterministik, hanya baris/kolom dalam
    // yang menempel dinding; keset + kolom tengah bawah dikosongkan
    let mut rng = SplitMix64::new(seed ^ ((b.x as u64) << 32) ^ (b.y as u32 as u64)
        ^ ((b.kind as u64) << 8));
    for tx in 1..iw - 1 {
        if rng.chance(0.55) { tiles[(iw + tx) as usize] = IN_PROP; }
    }
    for ty in 2..ih - 2 {
        if rng.chance(0.35) { tiles[(ty * iw + 1) as usize] = IN_PROP; }
        if rng.chance(0.35) { tiles[(ty * iw + iw - 2) as usize] = IN_PROP; }
    }
    let mat = (iw / 2, ih - 2);
    tiles[(mat.1 * iw + mat.0) as usize] = IN_MAT;
    tiles[((ih - 1) * iw + mat.0) as usize] = IN_MAT; // ambang pintu
    // tile keluar: selatan pintu bila terjangkau, else keliling
    // bangunan urutan selatan->timur->barat->utara (deterministik).
    // Tile mati yang terkepung bangunan di 4 sisi ditolak: pemain
    // keluar ke kantong 1 tile yang hanya bisa ditinggalkan lewat
    // pintu lagi atau fast travel. Kantong lebih besar diukir gang
    // oleh validasi generate (carve_to_seen).
    let door = door_tile(&b);
    let exit_ok = |x: i32, y: i32| walkable(w, x, y)
        && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter()
            .any(|&(dx, dy)| walkable(w, x + dx, y + dy));
    let mut exit = (door.0, b.y + b.h);
    if !exit_ok(exit.0, exit.1) {
        'outer: for r in 1..8 {
            for ty in b.y - r..=b.y + b.h - 1 + r {
                for tx in b.x - r..=b.x + b.w - 1 + r {
                    if exit_ok(tx, ty) {
                        exit = (tx, ty);
                        break 'outer;
                    }
                }
            }
        }
    }
    Interior { building: b, w: iw, h: ih, tiles, door, exit_outside: exit }
}

// ---- raster minimap (murni): downsample 2 tile/piksel, prioritas
// bangunan > jalan > air > gang > sawah > pohon > biome. Lapisan
// statis di-cache jadi tekstur di main; marker digambar per frame.
pub(crate) fn minimap_rgba(w: &PcgWorld) -> (u16, u16, Vec<u8>) {
    let n = (WORLD_TILES / 2) as u16;
    let mut px = vec![0u8; n as usize * n as usize * 4];
    let prio = |t: u8| match t {
        TK_HOUSE | TK_LANDMARK | TK_CAMPUS => 7,
        TK_ROAD => 6, TK_WATER => 5, TK_PATH | TK_PLAZA => 4,
        TK_FIELD => 3, TK_TREE => 2, TK_ROCK => 1, _ => 0,
    };
    for gy in 0..n as i32 {
        for gx in 0..n as i32 {
            let mut best = (0u8, TK_GRASS, 0usize);
            for dy in 0..2 {
                for dx in 0..2 {
                    let (tx, ty) = (gx * 2 + dx - WORLD_HALF, gy * 2 + dy - WORLD_HALF);
                    let t = w.tile(tx, ty);
                    if prio(t) >= best.0 { best = (prio(t), t, w.biome_at(tx, ty)); }
                }
            }
            let c: [u8; 3] = match best.1 {
                TK_HOUSE => [196, 120, 70],
                TK_LANDMARK => [90, 200, 170],
                TK_CAMPUS => [240, 220, 150],
                TK_ROAD => [70, 70, 80],
                TK_WATER => [50, 110, 200],
                TK_PATH => [190, 160, 110],
                TK_PLAZA => [205, 198, 180],
                TK_FIELD => [150, 195, 80],
                TK_TREE => [35, 110, 45],
                TK_ROCK => [130, 130, 140],
                _ => match best.2 {
                    1 => [70, 140, 70], 2 => [215, 195, 120],
                    3 => [235, 240, 248], 4 => [150, 150, 160],
                    _ => [95, 175, 85],
                },
            };
            let i = ((gy * n as i32 + gx) * 4) as usize;
            px[i..i + 3].copy_from_slice(&c);
            px[i + 3] = 255;
        }
    }
    (n, n, px)
}
pub(crate) fn interior_active() -> bool {
    INTERIOR.with(|c| c.borrow().is_some())
}

// ---- penghuni + toko interior (murni, deterministik seed+koordinat
// bangunan: rumah yang sama selalu penghuni yang sama, tanpa data
// tambahan di grid/save). Toko: satu rumah per klaster besar
// (radius node >= 23, ambang yang sama dengan masjid landmark) =
// rumah terdekat ke pusat node; ditandai papan TOKO di dunia +
// marker di minimap desa yang sudah ditemukan.
pub(crate) fn shop_buildings(w: &PcgWorld) -> Vec<Building> {
    let mut out = Vec::new();
    for &(nx, ny, r) in &w.nodes {
        if r < 23 { continue; }
        let best = w.buildings.iter().copied()
            .filter(|b| b.kind == TK_HOUSE)
            .filter(|b| (b.x - nx).pow(2) + (b.y - ny).pow(2) <= (r + 4).pow(2))
            .min_by_key(|b| (b.x - nx).pow(2) + (b.y - ny).pow(2));
        if let Some(b) = best {
            if !out.contains(&b) { out.push(b); }
        }
    }
    out
}
pub(crate) fn is_shop(shops: &[Building], b: &Building) -> bool {
    shops.contains(b)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Resident {
    pub(crate) name: usize,   // indeks RESIDENT_NAMES
    pub(crate) role: usize,   // indeks RESIDENT_ROLES (5 = pedagang)
    pub(crate) sprite: usize, // varian sprite NPC 0..3 yang sudah ada
    pub(crate) pick: usize,   // offset pool dialog peran
    pub(crate) shop: bool,
    pub(crate) place: u8,     // konteks tempat (PLACE_* di content.rs)
}
fn building_hash(seed: u64, b: &Building) -> u64 {
    let mut h = seed ^ ((b.x as u64) << 32) ^ (b.y as u32 as u64)
        ^ ((b.kind as u64) << 8) ^ 0x7265_7369_6465_6e74;
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^ (h >> 27)
}
// penghuni bangunan: toko selalu ada pedagangnya; rumah desa ~60%
// berpenghuni, gedung kampus ~50%, masjid ~40% penjaga. Ada/tidak,
// nama, sprite, dan offset dialog dari hash bangunan yang sama
// seperti sebelumnya (rumah yang sama = orang yang sama); PERAN
// kini dari geografi node: dekat sungai = nelayan, dekat sawah/
// ladang selatan = petani, dekat kampus = mahasiswa/guru, masjid
// = penjaga, warung = pedagang. Peran rumah seed lama bisa berubah
// dari hash lama -- orangnya tetap, pekerjaannya mengikuti tempat.
pub(crate) fn resident_for(seed: u64, shops: &[Building],
                           w: &PcgWorld, b: &Building) -> Option<Resident> {
    let h = building_hash(seed, b);
    let shop = b.kind == TK_HOUSE && is_shop(shops, b);
    let (cx, cy) = (b.x + b.w / 2, b.y + b.h / 2);
    let (chance, role, place) = if shop {
        (100, 5, crate::PLACE_SHOP)
    } else {
        match b.kind {
            TK_CAMPUS => (50, if h % 4 == 0 { 2 } else { 4 },
                          crate::PLACE_CAMPUS),
            TK_LANDMARK => (40, 3, crate::PLACE_MOSQUE),
            _ => {
                // geografi sekitar rumah: air vs sawah dalam radius
                // 18 tile (180 m), jarak ke hub kampus
                let (mut water, mut field) = (0i32, 0i32);
                for ty in cy - 18..=cy + 18 {
                    for tx in cx - 18..=cx + 18 {
                        match w.tile(tx, ty) {
                            TK_WATER => water += 1,
                            TK_FIELD => field += 1,
                            _ => {}
                        }
                    }
                }
                let hub_d2 = (cx - crate::SPAWN_TILE.0).pow(2)
                    + (cy - crate::SPAWN_TILE.1).pow(2);
                if hub_d2 <= 55 * 55 {
                    (60, if h % 3 == 0 { 2 } else { 4 },
                     crate::PLACE_CAMPUS)
                } else if water >= 8 && water * 2 >= field {
                    (60, 1, crate::PLACE_RIVER)
                } else if field >= 25 || cy > 70 {
                    (60, 0, crate::PLACE_FIELDS)
                } else if water >= 2 && h % 3 == 0 {
                    (60, 1, crate::PLACE_RIVER)
                } else {
                    (60, if h % 4 == 0 { 2 } else { 0 },
                     crate::PLACE_GENERIC)
                }
            }
        }
    };
    if (h % 100) as i32 >= chance { return None; }
    Some(Resident {
        name: (h >> 8) as usize % crate::RESIDENT_NAMES.len(),
        role,
        sprite: (h >> 24) as usize % 3,
        pick: (h >> 32) as usize,
        shop,
        place,
    })
}

// ---- quest sampingan penghuni (murni, deterministik seed+bangunan:
// rumah yang sama selalu menawarkan quest yang sama). Jenis bias
// peran: nelayan minta ikan/antar ke sungai-kampus, petani minta
// bahan/usir slime, guru/mahasiswa kunjungan/antar ke kampus,
// penjaga masjid kunjungan. Tujuan visit/escort = hub kampus atau
// node desa lain terdekat yang cukup jauh; tile tiba di-snap ke
// tanah terjangkau (arrival_tile untuk node, spawn untuk hub).
pub(crate) fn quest_offer(seed: u64, w: &PcgWorld, b: &Building,
                           r: &Resident) -> crate::SideQuest {
    let h = building_hash(seed ^ 0x7175_6573_7400_0001, b);
    let kinds: &[u8] = match r.role {
        1 => &[crate::QUEST_IKAN, crate::QUEST_ESCORT, crate::QUEST_SLAY],
        0 => &[crate::QUEST_BAHAN, crate::QUEST_SLAY, crate::QUEST_ESCORT],
        3 => &[crate::QUEST_VISIT, crate::QUEST_BAHAN, crate::QUEST_SLAY],
        _ => &[crate::QUEST_VISIT, crate::QUEST_ESCORT, crate::QUEST_BAHAN],
    };
    let kind = kinds[(h >> 20) as usize % kinds.len()];
    let (need, reward_koin, reward_bahan) = match kind {
        crate::QUEST_BAHAN => (3, 12, 0),
        crate::QUEST_IKAN => (2, 12, 0),
        crate::QUEST_SLAY => (3, 20, 2),
        crate::QUEST_VISIT => (1, 14, 0),
        _ => (1, 26, 2), // escort: waktu + risiko perjalanan
    };
    let giver = (b.x, b.y);
    let target = if matches!(kind, crate::QUEST_VISIT | crate::QUEST_ESCORT) {
        // kandidat: hub + node desa; pilih deterministik di antara
        // yang 60..=260 tile jauhnya (tidak trivial, tidak menyeberang
        // seluruh dunia), fallback hub
        let mut cands: Vec<(i32, i32)> = Vec::new();
        let hub_d2 = (crate::SPAWN_TILE.0 - b.x).pow(2)
            + (crate::SPAWN_TILE.1 - b.y).pow(2);
        if (60 * 60..=260 * 260).contains(&hub_d2) {
            cands.push(crate::SPAWN_TILE);
        }
        for (i, &(nx, ny, _)) in w.nodes.iter().enumerate() {
            let d2 = (nx - b.x).pow(2) + (ny - b.y).pow(2);
            if (60 * 60..=260 * 260).contains(&d2) {
                cands.push(arrival_tile(w, i + 1));
            }
        }
        if cands.is_empty() { crate::SPAWN_TILE }
        else { cands[(h >> 28) as usize % cands.len()] }
    } else { giver };
    crate::SideQuest {
        kind, stage: crate::QUEST_ACTIVE, giver, target,
        need, progress: 0, reward_koin, reward_bahan,
    }
}

// ---- fast travel titik bebas di minimap (murni): ketuk titik ->
// snap ke tile bisa-didarati terdekat dalam radius kecil (jalan/
// gang/pelataran didahulukan), ditolak hanya bila air/bangunan/
// pohon/batu. Seluruh peta boleh dituju; daerah dijelajahi
// (lingkaran hub + node ditemukan, jangkar tetap) gratis, di luar
// itu berbayar menurut jarak (travel_cost) supaya puncak berkabut
// tidak bisa dilompati di menit pertama tanpa penghasilan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum FreeTravelErr { Blocked }
pub(crate) const EXPLORE_HUB_R: i32 = 95; // tile dari spawn kampus
pub(crate) fn explored(visited: u32, nodes: &[(i32, i32, i32)],
                       tx: i32, ty: i32) -> bool {
    let (dx, dy) = (tx - crate::SPAWN_TILE.0, ty - crate::SPAWN_TILE.1);
    if dx * dx + dy * dy <= EXPLORE_HUB_R * EXPLORE_HUB_R { return true; }
    nodes.iter().enumerate().take(31).any(|(i, &(nx, ny, r))| {
        visited & (1u32 << (i + 1)) != 0
            && (tx - nx).pow(2) + (ty - ny).pow(2) <= (r + 24).pow(2)
    })
}
pub(crate) fn free_travel_dest(w: &PcgWorld, visited: u32,
                               tx: i32, ty: i32)
    -> Result<(i32, i32), FreeTravelErr> {
    // snap: cincin membesar maks 6 tile; dalam cincin yang sama
    // jalan/gang/pelataran menang atas tanah biasa
    let mut best: Option<(i32, i32, i32)> = None; // x, y, skor
    for r in 0..=6i32 {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r { continue; }
                let (x, y) = (tx + dx, ty + dy);
                if !walkable(w, x, y) || !w.is_reachable(x, y) {
                    continue;
                }
                let score = match w.tile(x, y) {
                    TK_ROAD | TK_PATH | TK_PLAZA => 0,
                    _ => 1,
                };
                if best.map_or(true, |(_, _, bs)| score < bs) {
                    best = Some((x, y, score));
                }
            }
        }
        if best.is_some() { break; }
    }
    let Some((x, y, _)) = best else {
        return Err(FreeTravelErr::Blocked);
    };
    let _ = visited; // discovery kini menentukan ongkos, bukan izin
    Ok((x, y))
}

// ---- keypad seed layar sentuh (murni): buffer digit maks 9,
// nol di depan dibuang, kosong/nol = batal (seed tidak berubah).
pub(crate) fn keypad_press(buf: &str, key: char) -> String {
    match key {
        '0'..='9' => {
            let digits: String = buf.chars().filter(|c| c.is_ascii_digit()).collect();
            if digits.len() >= 9 { return digits; }
            let mut out = digits;
            out.push(key);
            let trimmed = out.trim_start_matches('0');
            if trimmed.is_empty() { "0".into() } else { trimmed.into() }
        }
        'C' => String::new(),
        '\u{8}' => {
            let mut out: String = buf.chars().filter(|c| c.is_ascii_digit()).collect();
            out.pop();
            out
        }
        _ => buf.into(),
    }
}
pub(crate) fn keypad_seed(buf: &str) -> Option<u64> {
    let digits: String = buf.chars().filter(|c| c.is_ascii_digit())
        .take(9).collect();
    match digits.parse::<u64>() {
        Ok(v) if (1..=SEED_MAX).contains(&v) => Some(v),
        _ => None, // kosong / 0 = batal, seed lama dipertahankan
    }
}
