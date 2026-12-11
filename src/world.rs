// Dunia: biome, tile solid, garis tembak, lubang galian, memancing.
use crate::*;

pub(crate) struct Particle { pub(crate) pos: Vec2, pub(crate) vel: Vec2, pub(crate) life: f32, pub(crate) color: Color }

// biome berganti ke timur tiap 70 tile: 0 rumput, 1 hutan, 2 gurun, 3 salju, 4 gunung kuil
pub(crate) fn biome(tx: i32) -> usize { tx.div_euclid(70).rem_euclid(5) as usize }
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
pub(crate) fn in_village(tx: i32, ty: i32) -> bool { (-6..=24).contains(&tx) && (-8..=10).contains(&ty) }
pub(crate) fn is_path(tx: i32, ty: i32) -> bool {
    in_village(tx, ty) && (ty == 0 && (-4..=22).contains(&tx) || tx == 5 && (-2..=8).contains(&ty)
        || tx == 12 && (-2..=4).contains(&ty))
}
pub(crate) const HOUSES: [(i32, i32); 3] = [(1, -3), (8, -3), (14, -3)]; // tile kiri-atas, ukuran 3x2
pub(crate) const NPCS: [(i32, i32); 3] = [(4, -1), (11, -1), (17, -1)];
pub(crate) fn is_water(tx: i32, ty: i32) -> bool {
    let (dx, dy) = (tx - 20, ty - 5);
    dx * dx + dy * dy * 2 <= 9 && in_village(tx, ty)
}
pub(crate) fn is_tree(tx: i32, ty: i32) -> bool {
    if in_village(tx, ty) { return [(6, -5), (17, -5), (-2, 3), (22, -2)].contains(&(tx, ty)); }
    if is_path(tx, ty) || is_water(tx, ty) { return false; }
    hash2(tx, ty) % 100 < match biome(tx) { 1 => 16, 4 => 9, _ => 6 }
}
pub(crate) fn solid(tx: i32, ty: i32) -> bool {
    if is_water(tx, ty) || is_tree(tx, ty) || NPCS.contains(&(tx, ty)) { return true; }
    // pagar desa (sama persis dengan syarat gambarnya)
    if (ty == -1 || ty == 3) && (-2..=19).contains(&tx) && !is_path(tx, ty)
        && hash2(tx, ty) % 3 != 0 { return true; }
    if (tx, ty) == (12, 2) { return true; } // sumur
    HOUSES.iter().any(|&(hx, hy)| (hx..hx + 3).contains(&tx) && (hy..hy + 2).contains(&ty))
}
// yang menghalangi proyektil/serangan: rumah dan pohon saja. Air, pagar,
// sumur, dan warga tidak menghentikan panah/orb yang melayang di atasnya
// (dulu proyektil mati kena tile air kolam: menembak menyeberang mustahil).
pub(crate) fn proj_solid(tx: i32, ty: i32) -> bool {
    is_tree(tx, ty)
        || HOUSES.iter().any(|&(hx, hy)| (hx..hx + 3).contains(&tx) && (hy..hy + 2).contains(&ty))
}
// garis tembak/serang tertutup rumah/pohon? (sampel tiap 16 unit)
pub(crate) fn shot_blocked(from: Vec2, to: Vec2) -> bool {
    let steps = ((to - from).length() / 16.0).ceil() as i32;
    (1..steps).any(|i| {
        let p = from + (to - from) * (i as f32 / steps as f32);
        proj_solid((p.x / T).floor() as i32, (p.y / T).floor() as i32)
    })
}
// tabrakan kotak kaki karakter (20x12) dengan tile padat
pub(crate) fn blocked(pos: Vec2) -> bool {
    let (x0, x1) = (pos.x - 10.0, pos.x + 9.0);
    let (y0, y1) = (pos.y - 12.0, pos.y - 1.0);
    for ty in (y0 / T).floor() as i32..=(y1 / T).floor() as i32 {
        for tx in (x0 / T).floor() as i32..=(x1 / T).floor() as i32 {
            if solid(tx, ty) { return true; }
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
            da.partial_cmp(&db).unwrap()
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
