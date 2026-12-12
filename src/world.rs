// Dunia: tile/biome dari grid PCG 1000x1000 (pcg.rs, 1 tile = 1 m skala 1:2,
// pola referensi Kampus 4 UNG), garis tembak, galian, memancing.
use crate::*;

// biome dari field noise PCG: 0 rumput, 1 hutan, 2 ladang kering,
// 3 puncak berkabut, 4 gunung kuil (palet lama dipertahankan)
pub(crate) fn biome(tx: i32, ty: i32) -> usize {
    if crate::pcg::interior_active() { return 0; }
    with_world(|w| w.biome_at(tx, ty))
}
pub(crate) fn hash(tx: i32) -> u32 { (tx as i64).wrapping_mul(2654435761) as u32 ^ (tx as u32).wrapping_mul(40503) }
pub(crate) fn hash2(a: i32, b: i32) -> u32 { hash(a.wrapping_mul(31) ^ b.wrapping_mul(101)) }
// hub kampus buatan tangan di tengah grid PCG (bekas Desa Hikari)
pub(crate) fn in_hub(tx: i32, ty: i32) -> bool { (-80..=85).contains(&tx) && (-65..=55).contains(&ty) }
pub(crate) const SPAWN_TILE: (i32, i32) = (0, 10); // pelataran kampus
pub(crate) const HOUSES: [(i32, i32); 3] = [(-63, -35), (-11, -35), (42, -35)]; // gedung utama 21x12 m
pub(crate) const NPCS: [(i32, i32); 3] = [(-35, -18), (0, -18), (35, -18)];
// posisi kaki pemimpin di tile spawn (tengah tile, dekat tepi selatan)
pub(crate) fn spawn_pos() -> Vec2 {
    vec2(SPAWN_TILE.0 as f32 * T + 16.0, (SPAWN_TILE.1 + 1) as f32 * T - 2.0)
}
pub(crate) fn is_path(tx: i32, ty: i32) -> bool {
    matches!(tile_at(tx, ty), TK_PATH | TK_ROAD | TK_PLAZA)
}
pub(crate) fn is_water(tx: i32, ty: i32) -> bool { tile_at(tx, ty) == TK_WATER }
pub(crate) fn solid(tx: i32, ty: i32) -> bool { solid_for(tx, ty, false) }
// tile pintu hanya bebas untuk pemimpin yang mau masuk interior:
// untuk slime/pendamping/escort pintu tetap dinding, kalau tidak
// rumah jadi koridor utara-selatan yang bisa ditembus makhluk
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
    for dy in [10.0, 5.0, 0.0, -5.0] {
        let p = hero - vec2(0.0, dy);
        if !proj_solid((p.x / T).floor() as i32, (p.y / T).floor() as i32) {
            return p;
        }
    }
    hero - vec2(0.0, 10.0)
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
// boleh menembus rumah saat itu)
pub(crate) fn blocked(pos: Vec2) -> bool { blocked_for(pos, false) }
pub(crate) fn blocked_leader(pos: Vec2, allow_door: bool) -> bool {
    blocked_for(pos, allow_door)
}
// saat melompat cukup tinggi (z>0,4 m) pagar + sumur rendah
// dilewati; air/pohon/rumah/batu tetap solid (tidak bisa
// mendarat di air/atap = tidak ada soft-lock)
pub(crate) fn blocked_jump(pos: Vec2, allow_door: bool,
        high: bool) -> bool {
    if !high { return blocked_for(pos, allow_door); }
    let (x0, x1) = (pos.x - 10.0, pos.x + 9.0);
    let (y0, y1) = (pos.y - 12.0, pos.y - 1.0);
    for ty in (y0 / T).floor() as i32..=(y1 / T).floor() as i32 {
        for tx in (x0 / T).floor() as i32..=(x1 / T).floor() as i32 {
            if matches!(tile_at(tx, ty), TK_FENCE | TK_WELL) {
                continue;
            }
            let hit = if allow_door { solid_leader(tx, ty) }
                else { solid(tx, ty) };
            if hit { return true; }
        }
    }
    false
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

// ---- perahu nelayan desa (gratis dipakai, bukan milik pribadi:
// tidak ada beli/sewa, jadi tidak ada arbitrase ekonomi; posisi
// + status naik tersimpan supaya tutup aplikasi di tengah laut
// aman). Lambung hanya boleh di tile air: lima titik sampel
// (haluan, buritan, dua cadik, tengah) semua harus TK_WATER,
// gerak per sumbu supaya meluncur di pantai/dermaga/batu dan
// tidak pernah terdampar soft-lock (physics-tuning: substep
// segmen, kecepatan maks 5 m/dtk = lebih cepat dari sprint
// 3,5 tapi belok lambat berasa perahu).
#[derive(Clone, Copy)]
pub(crate) struct Boat {
    pub(crate) pos: Vec2, pub(crate) vel: Vec2,
    pub(crate) dir: Vec2, pub(crate) aboard: bool,
    pub(crate) creak_t: f32, // timer bunyi kayu berkala
}
pub(crate) const BOAT_MAX_SPEED: f32 = 160.0; // 5 m/dtk
pub(crate) const BOAT_BOARD_R: f32 = 124.0;
// tambatan awal: sisi timur ujung dermaga, haluan ke laut
pub(crate) fn boat_spawn(seed: u64) -> Boat {
    let px = crate::pcg::pier_x(seed);
    let cy = crate::pcg::sea_coast_y(seed, px);
    Boat { pos: vec2((px + 5) as f32 * T + 16.0,
                     (cy + 29) as f32 * T + 16.0),
           vel: Vec2::ZERO, dir: vec2(0.0, 1.0),
           aboard: false, creak_t: 0.0 }
}
pub(crate) fn boat_water_ok(pos: Vec2, dir: Vec2) -> bool {
    let side = vec2(-dir.y, dir.x);
    [Vec2::ZERO, dir * 42.0, dir * -42.0,
     side * 27.0, side * -27.0].iter().all(|&o| {
        let p = pos + o;
        is_water((p.x / T).floor() as i32,
                 (p.y / T).floor() as i32)
    })
}
// satu langkah berlayar murni: input joystick -1..1, akselerasi
// eksponensial + drag air, tabrakan per sumbu (meluncur).
pub(crate) fn boat_step(b: &mut Boat, input: Vec2, dt: f32) {
    let want = if input.length() > 0.12 {
        input.normalize() * BOAT_MAX_SPEED
            * input.length().min(1.0)
    } else { Vec2::ZERO };
    let rate = if want == Vec2::ZERO { 1.1 } else { 1.7 };
    b.vel += (want - b.vel) * (1.0 - (-dt * rate).exp());
    if b.vel.length() > 24.0 {
        b.dir = turn_capped(b.dir, b.vel.normalize(), 1.5, dt);
    }
    // putaran haluan sendiri bisa menyapu cadik ke darat di
    // tempat sempit: kalau arah baru tidak muat, tahan arah lama
    // (perahu tetap bisa mundur/keluar, tidak terkunci)
    let steps = ((b.vel.length() * dt / 14.0).ceil() as i32)
        .clamp(1, 8);
    for _ in 0..steps {
        let d = b.vel * dt / steps as f32;
        let nx = vec2(b.pos.x + d.x, b.pos.y);
        if boat_water_ok(nx, b.dir) { b.pos = nx; }
        else { b.vel.x *= 0.25; }
        let ny = vec2(b.pos.x, b.pos.y + d.y);
        if boat_water_ok(ny, b.dir) { b.pos = ny; }
        else { b.vel.y *= 0.25; }
    }
    if !boat_water_ok(b.pos, b.dir) {
        // arah hadap hasil belok menyentuh darat: luruskan ke
        // arah gerak/tegak terdekat yang muat, posisi tidak diubah
        for cand in [b.vel.normalize_or_zero(), vec2(0.0, 1.0),
                     vec2(0.0, -1.0), vec2(1.0, 0.0),
                     vec2(-1.0, 0.0)] {
            if cand != Vec2::ZERO && boat_water_ok(b.pos, cand) {
                b.dir = cand;
                break;
            }
        }
    }
}
// titik turun terdekat: pusat tile darat yang bisa diinjak
// dalam jangkauan lompat dari perahu (dermaga/pantai/pulau).
// None di tengah laut = tombol konteks jadi Pancing.
pub(crate) fn boat_landing(pos: Vec2) -> Option<Vec2> {
    let (cx, cy) = ((pos.x / T).floor() as i32,
                    (pos.y / T).floor() as i32);
    let mut best: Option<Vec2> = None;
    for ty in cy - 4..=cy + 4 {
        for tx in cx - 4..=cx + 4 {
            if is_water(tx, ty) { continue; }
            let c = vec2(tx as f32 * T + 16.0,
                         (ty + 1) as f32 * T - 2.0);
            if (c - pos).length() > 138.0 || blocked(c) { continue; }
            if best.map_or(true, |b| (c - pos).length()
                           < (b - pos).length()) {
                best = Some(c);
            }
        }
    }
    best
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
