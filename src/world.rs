// Dunia: tile/biome dari grid PCG 500x500 (pcg.rs, 1 tile = 10 m,
// pola referensi Kampus 4 UNG), garis tembak, galian, memancing.
use crate::*;

// biome dari field noise PCG: 0 rumput, 1 hutan, 2 ladang kering,
// 3 puncak berkabut, 4 gunung kuil (palet lama dipertahankan)
pub(crate) fn biome(tx: i32, ty: i32) -> usize {
    if crate::pcg::interior_active() { return 0; }
    with_world(|w| w.biome_at(tx, ty))
}
pub(crate) fn biome_colors(b: usize) -> (Color, Color, Color) {
    match b {
        0 => (Color::new(0.32, 0.72, 0.29, 1.0), Color::new(0.26, 0.63, 0.24, 1.0),
              Color::new(0.42, 0.82, 0.36, 1.0)),
        1 => (Color::new(0.17, 0.52, 0.25, 1.0), Color::new(0.13, 0.44, 0.20, 1.0),
              Color::new(0.24, 0.64, 0.30, 1.0)),
        2 => (Color::new(0.94, 0.80, 0.50, 1.0), Color::new(0.89, 0.72, 0.41, 1.0),
              Color::new(0.98, 0.87, 0.60, 1.0)),
        3 => (Color::new(0.94, 0.97, 1.0, 1.0), Color::new(0.84, 0.90, 0.98, 1.0),
              Color::new(1.0, 1.0, 1.0, 1.0)),
        _ => (Color::new(0.62, 0.60, 0.68, 1.0), Color::new(0.52, 0.50, 0.60, 1.0),
              Color::new(0.55, 0.72, 0.45, 1.0)), // batu gunung + lumut
    }
}
pub(crate) fn hash(tx: i32) -> u32 { (tx as i64).wrapping_mul(2654435761) as u32 ^ (tx as u32).wrapping_mul(40503) }
pub(crate) fn hash2(a: i32, b: i32) -> u32 { hash(a.wrapping_mul(31) ^ b.wrapping_mul(101)) }
// hub kampus buatan tangan di tengah grid PCG (bekas Desa Hikari)
pub(crate) fn in_hub(tx: i32, ty: i32) -> bool { (-12..=30).contains(&tx) && (-13..=15).contains(&ty) }
pub(crate) const SPAWN_TILE: (i32, i32) = (5, 2); // pelataran kampus
pub(crate) const HOUSES: [(i32, i32); 3] = [(1, -3), (8, -3), (14, -3)]; // gedung utama kampus 3x2
pub(crate) const NPCS: [(i32, i32); 3] = [(4, -1), (11, -1), (17, -1)];
pub(crate) fn is_path(tx: i32, ty: i32) -> bool {
    matches!(tile_at(tx, ty), TK_PATH | TK_ROAD | TK_PLAZA)
}
pub(crate) fn is_water(tx: i32, ty: i32) -> bool { tile_at(tx, ty) == TK_WATER }
pub(crate) fn is_tree(tx: i32, ty: i32) -> bool { tile_at(tx, ty) == TK_TREE }
pub(crate) fn solid(tx: i32, ty: i32) -> bool { solid_for(tx, ty, false) }
// tile pintu hanya bebas untuk pemimpin yang mau masuk interior:
// untuk slime/pendamping/escort pintu tetap dinding, kalau tidak
// rumah 1x1 jadi koridor utara-selatan yang bisa ditembus makhluk
// lain dan rumah tidak bisa diandalkan sebagai perlindungan.
pub(crate) fn solid_leader(tx: i32, ty: i32) -> bool {
    solid_for(tx, ty, true)
}
fn solid_for(tx: i32, ty: i32, leader: bool) -> bool {
    if leader && is_door_tile(tx, ty)
        && !crate::pcg::interior_active() { return false; }
    NPCS.contains(&(tx, ty)) || matches!(tile_at(tx, ty),
        TK_WATER | TK_TREE | TK_HOUSE | TK_LANDMARK | TK_CAMPUS
        | TK_ROCK | TK_FENCE | TK_WELL)
}
// yang menghalangi proyektil/serangan: bangunan, pohon, batu bukit.
// Air, pagar, sumur, warga tidak menghentikan panah/orb melayang.
pub(crate) fn proj_solid(tx: i32, ty: i32) -> bool {
    matches!(tile_at(tx, ty),
        TK_TREE | TK_HOUSE | TK_LANDMARK | TK_CAMPUS | TK_ROCK)
}
pub(crate) fn proj_origin(hero: Vec2) -> Vec2 {
    for dy in [14.0, 7.0, 0.0, -7.0] {
        let p = hero - vec2(0.0, dy);
        if !proj_solid((p.x / T).floor() as i32, (p.y / T).floor() as i32) {
            return p;
        }
    }
    hero - vec2(0.0, 14.0)
}
// garis tembak/serang tertutup rumah/pohon? Memakai cast yang sama
// dengan resolusi hit proyektil (proj_wall_t): sampel titik tiap 16
// unit bisa melewatkan segmen yang hanya menyerempet sudut pohon,
// auto-aim mengunci target yang proyektilnya pasti mati di sudut itu.
// Titik target persis di muka dinding (t=1) masih terlihat.
pub(crate) fn shot_blocked(from: Vec2, to: Vec2) -> bool {
    from != to && proj_wall_t(from, to).map_or(false, |t| t < 1.0)
}
// CCD ray-cast (gamedev-physics-tuning: benda cepat memakai cast,
// bukan cek titik akhir): fraksi segmen 0..1 saat proyektil pertama
// menyentuh tile rumah/pohon, untuk urutan hit terawal melawan musuh
// di segmen frame yang sama (FPS rendah: segmen panjang bisa melewati
// musuh DAN dinding di belakangnya; yang lebih dekat yang menang).
// Segmen-AABB slab per tile solid di kotak pembatas segmen; dt
// di-clamp 0,05 jadi segmen maks ~42 unit, tile yang dicek segelintir.
pub(crate) fn proj_wall_t(from: Vec2, to: Vec2) -> Option<f32> {
    if !from.is_finite() || !to.is_finite() { return None; }
    let d = to - from;
    let (tx0, tx1) = ((from.x.min(to.x) / T).floor() as i32,
                      (from.x.max(to.x) / T).floor() as i32);
    let (ty0, ty1) = ((from.y.min(to.y) / T).floor() as i32,
                      (from.y.max(to.y) / T).floor() as i32);
    let mut best: Option<f32> = None;
    for ty in ty0..=ty1 {
        for tx in tx0..=tx1 {
            if !proj_solid(tx, ty) { continue; }
            // lahir di dalam tile ini (dada hero menempel rumah):
            // tile asal tidak membunuh proyektil yang menembak keluar;
            // tile solid berikutnya yang dimasuki tetap menghalangi.
            let (lx, ly) = (tx as f32 * T, ty as f32 * T);
            if from.x >= lx && from.x < lx + T
                && from.y >= ly && from.y < ly + T { continue; }
            let (mut tmin, mut tmax) = (0.0f32, 1.0f32);
            let mut hit = true;
            for (o, dd, lo) in [(from.x, d.x, lx), (from.y, d.y, ly)] {
                if dd.abs() < f32::EPSILON {
                    // tepi bawah/kanan milik tile sebelah (floor):
                    // meluncur persis di tepi itu bukan menembus tile ini
                    if o < lo || o >= lo + T { hit = false; }
                } else {
                    let (mut a, mut b) = ((lo - o) / dd, (lo + T - o) / dd);
                    if a > b { std::mem::swap(&mut a, &mut b); }
                    tmin = tmin.max(a);
                    tmax = tmax.min(b);
                }
            }
            // tmax<=0: dinding hanya tersentuh di titik awal dan
            // proyektil bergerak menjauh, bukan masuk dinding
            if hit && tmin <= tmax && tmax > 0.0 {
                best = Some(best.map_or(tmin, |b| b.min(tmin)));
            }
        }
    }
    best
}
// tabrakan kotak kaki karakter (20x12) dengan tile padat;
// blocked = makhluk lain (pintu solid), blocked_leader = pemimpin
// (pintu bebas diinjak untuk masuk, hanya saat allow_door: masuk
// terkunci selama guard break/jeda keluar, pemimpin pun tidak
// boleh menembus rumah 1x1 saat itu)
pub(crate) fn blocked(pos: Vec2) -> bool { blocked_for(pos, false) }
pub(crate) fn blocked_leader(pos: Vec2, allow_door: bool) -> bool {
    blocked_for(pos, allow_door)
}
fn blocked_for(pos: Vec2, leader_door: bool) -> bool {
    let (x0, x1) = (pos.x - 10.0, pos.x + 9.0);
    let (y0, y1) = (pos.y - 12.0, pos.y - 1.0);
    for ty in (y0 / T).floor() as i32..=(y1 / T).floor() as i32 {
        for tx in (x0 / T).floor() as i32..=(x1 / T).floor() as i32 {
            let hit = if leader_door { solid_leader(tx, ty) }
                else { solid(tx, ty) };
            if hit { return true; }
        }
    }
    false
}

// hit-stop (gamedev-game-feel tier medium): pukulan kena membekukan simulasi
// sesaat; timer pulih memakai waktu nyata, buffer/cooldown ikut membeku
// (waktu game) jadi input tidak hilang. Trigger memakai max: pukulan tumpang
// tindih tidak mengunci game karena cooldown senjata >= 0.32 dtk.
pub(crate) fn hit_stop_step(stop: &mut f32, raw_dt: f32) -> f32 {
    if *stop > 0.0 {
        *stop = (*stop - raw_dt).max(0.0);
        raw_dt * 0.05
    } else {
        raw_dt
    }
}
pub(crate) const DIG_CAP: usize = 512;
// lubang galian dibatasi: saat penuh, yang terjauh dari pemain dihapus
// supaya sesi sangat panjang tidak menumbuhkan set tanpa batas.
pub(crate) fn dig_insert(edits: &mut HashSet<(i32, i32)>, tile: (i32, i32), player: Vec2) {
    if edits.len() >= DIG_CAP && !edits.contains(&tile) {
        if let Some(&far) = edits.iter().max_by(|a, b| {
            let da = (a.0 as f32 * T - player.x).powi(2) + (a.1 as f32 * T - player.y).powi(2);
            let db = (b.0 as f32 * T - player.x).powi(2) + (b.1 as f32 * T - player.y).powi(2);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        }) {
            edits.remove(&far);
        }
    }
    edits.insert(tile);
}

// ---- memancing: lempar -> tunggu -> tanda seru (jendela tarik) -> dapat
#[derive(PartialEq, Clone, Copy, Debug)]
pub(crate) enum FishState { Idle, Wait, Bite }
// kembalikan (state, timer, kejadian): "", "bite", "catch", "escape", "scare"
pub(crate) fn fish_step(state: FishState, t: f32, dt: f32, pressed: bool)
    -> (FishState, f32, &'static str) {
    match state {
        FishState::Idle => (state, t, ""),
        FishState::Wait => {
            if pressed { (FishState::Idle, 0.0, "scare") }
            else if t - dt <= 0.0 { (FishState::Bite, 0.9, "bite") }
            else { (state, t - dt, "") }
        }
        FishState::Bite => {
            if pressed { (FishState::Idle, 0.0, "catch") }
            else if t - dt <= 0.0 { (FishState::Idle, 0.0, "escape") }
            else { (state, t - dt, "") }
        }
    }
}

// ---- suara prosedural (gamedev-audio-design): WAV disintesis di kode,
// tanpa aset; variasi volume kecil; gagal init audio tidak mengganggu game.
