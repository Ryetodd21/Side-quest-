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
pub(crate) fn in_hub(tx: i32, ty: i32) -> bool { (-88..=92).contains(&tx) && (-70..=58).contains(&ty) }
pub(crate) const SPAWN_TILE: (i32, i32) = (0, 10); // dermaga Danau Limboto
pub(crate) const HOUSES: [(i32, i32); 3] = [(-70, -38), (-14, -38), (42, -38)]; // gedung utama 28x16 m
pub(crate) const NPCS: [(i32, i32); 3] = [(-35, -18), (0, -18), (35, -18)];
// posisi kaki pemimpin di tile spawn (tengah tile, dekat tepi selatan)
pub(crate) fn spawn_pos() -> Vec2 {
    vec2(SPAWN_TILE.0 as f32 * T + 16.0, (SPAWN_TILE.1 + 1) as f32 * T - 2.0)
}
pub(crate) fn is_path(tx: i32, ty: i32) -> bool {
    matches!(tile_at(tx, ty), TK_PATH | TK_ROAD | TK_PLAZA)
}
// tile aman spawn monster: jalan/plaza/path + biome
// desa/kampus tidak pernah jadi titik spawn, termasuk
// tiap anggota pack (offset pack bisa menyeberang ke
// jalan walau pemimpinnya di tanah aman)
pub(crate) fn monster_spawn_safe(tile: u8, biome: usize) -> bool {
    !matches!(tile, TK_ROAD | TK_PLAZA | TK_PATH)
        && biome != BI_DESA as usize
        && biome != BI_KAMPUS as usize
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
    // batu bukan solid: lereng/puncak bisa dinaiki, tebing
    // curam diblokir aturan slope di blocked_for. Luar dunia
    // tetap dinding perbatasan.
    (!crate::pcg::interior_active()
        && if crate::pcg::world_is_big() {
            tx <= MAP1_X_MIN + 2 || tx >= MAP1_X_MAX - 2
            || ty <= MAP1_Y_MIN + 2 || ty >= MAP1_Y_MAX - 2
        } else {
            tx <= -WORLD_HALF + 2 || tx >= WORLD_HALF - 2
            || ty <= -WORLD_HALF + 2
        })
        || NPCS.contains(&(tx, ty)) || matches!(tile_at(tx, ty),
            TK_WATER | TK_TREE | TK_HOUSE | TK_LANDMARK | TK_CAMPUS
            | TK_FENCE | TK_WELL)
}
// tinggi tanah (m) di posisi entitas: interior rata 0, luar
// mengikuti heightfield tile. Save hanya menyimpan posisi;
// tinggi selalu diturunkan dari dunia seed yang sama.
pub(crate) fn ground_y(pos: Vec2) -> f32 {
    if crate::pcg::interior_active() {
        // di atas undakan tangga kaki ikut naik (tidak clip
        // sepinggang ke kubus tangga); lantai lain rata 0
        if crate::pcg::interior_tile_at(2, 3) != Some(IN_STAIR) {
            return 0.0;
        }
        // blend tepi tangga: keluar samping/utara undakan
        // teratas turun halus setengah tile, bukan snap 0,9 m
        let (x, y) = (pos.x / T, pos.y / T);
        let dx = (2.0 - x).max(x - 4.0).max(0.0);
        let dy = (2.0 - y).max(y - 5.0).max(0.0);
        let f = (1.0 - (dx * dx + dy * dy).sqrt() / 0.5)
            .clamp(0.0, 1.0);
        return stair_height(y) * f;
    }
    with_world(|w| w.surf_y((pos.x / T).floor() as i32,
                            (pos.y / T).floor() as i32))
}
// tinggi tanah bilinear antar pusat tile: target kamera
// tidak melompat per undakan 0,45 m gunung/tangga lereng
pub(crate) fn ground_y_smooth(pos: Vec2) -> f32 {
    if crate::pcg::interior_active() { return ground_y(pos); }
    let (x, y) = (pos.x / T - 0.5, pos.y / T - 0.5);
    let (tx, ty) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - tx as f32, y - ty as f32);
    let g = ground_y(pos);
    with_world(|w| {
        let h = |dx: i32, dy: i32| w.surf_y(tx + dx, ty + dy);
        crate::render3d::bilinear(h(0,0), h(1,0), h(0,1), h(1,1), fx, fy)
    }).clamp(g - 0.45, g + 0.45)
}
pub(crate) fn ground_y_tile(tx: i32, ty: i32) -> f32 {
    if crate::pcg::interior_active() { return 0.0; }
    with_world(|w| w.height_at(tx, ty))
}
// pulih perahu dari save (murni, dites): aboard hanya bila
// perahu masih di air DAN posisi pemain tersimpan di/dekat
// perahu -- posisi aboard memang di air, jadi syarat darat
// pos_ok lama selalu menolak save berlayar asli dan perahu
// hilang di tengah laut tanpa jalan pulang.
pub(crate) fn boat_restore(aboard: bool, boat_water: bool,
                           pos_dist: f32) -> bool {
    aboard && boat_water && pos_dist < T
}
pub(crate) fn water_y_tile(tx: i32, ty: i32) -> f32 {
    with_world(|w| w.water_y(tx, ty))
}
// yang menghalangi proyektil/serangan: bangunan, pohon, batu bukit.
// Air, pagar, sumur, warga tidak menghentikan panah/orb melayang.
pub(crate) fn proj_solid(tx: i32, ty: i32) -> bool {
    matches!(tile_at(tx, ty),
        TK_TREE | TK_HOUSE | TK_LANDMARK | TK_CAMPUS)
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
// DDA per tile yang dilalui segmen (bukan kotak pembatas:
// LOS diagonal 560 unit dulu mengecek ~324 tile, kini ~35).
pub(crate) fn proj_wall_t(from: Vec2, to: Vec2) -> Option<f32> {
    if !from.is_finite() || !to.is_finite() { return None; }
    let d = to - from;
    if d == Vec2::ZERO { return None; }
    // garis tembak mengikuti elevasi penembak->target (+1,1 m
    // dada): tebing yang menjulang di atas garis menghalangi,
    // tembakan menanjak ke puncak tidak diblokir lerengnya
    let y_from = ground_y(from) + 1.1;
    let y_to = ground_y(to) + 1.1;
    // tile ini menghalangi pada fraksi masuk t?
    let blocks = |tx: i32, ty: i32, t: f32| -> bool {
        let kind = tile_at(tx, ty);
        if matches!(kind, TK_WATER | TK_FENCE | TK_WELL) {
            return false;
        }
        let top = ground_y_tile(tx, ty) + match kind {
            TK_TREE => 5.0,
            TK_HOUSE | TK_LANDMARK | TK_CAMPUS => 4.5,
            _ => 0.0, // terrain/tebing itu sendiri
        };
        top > y_from + (y_to - y_from) * t + 0.35
    };
    // DDA Amanatides-Woo: kunjungi hanya tile yang benar-benar
    // dilalui segmen, urut fraksi masuk (kotak pembatas lama
    // mengecek O(dx*dy) tile untuk LOS diagonal panjang).
    // Tile asal dilewati: lahir di dalam tile pintu/dada menempel
    // rumah tidak membunuh proyektil yang menembak keluar; tile
    // solid berikutnya yang dimasuki tetap menghalangi.
    let (mut tx, mut ty) = ((from.x / T).floor() as i32,
                            (from.y / T).floor() as i32);
    let step_x = if d.x > 0.0 { 1 } else { -1 };
    let step_y = if d.y > 0.0 { 1 } else { -1 };
    // fraksi segmen ke batas tile berikutnya per sumbu
    let bound = |o: f32, dd: f32, tile: i32| -> f32 {
        if dd.abs() < f32::EPSILON { return f32::INFINITY; }
        let edge = if dd > 0.0 { (tile + 1) as f32 * T }
                   else { tile as f32 * T };
        (edge - o) / dd
    };
    let (mut t_max_x, mut t_max_y) =
        (bound(from.x, d.x, tx), bound(from.y, d.y, ty));
    let t_delta_x = if d.x.abs() < f32::EPSILON { f32::INFINITY }
                    else { (T / d.x).abs() };
    let t_delta_y = if d.y.abs() < f32::EPSILON { f32::INFINITY }
                    else { (T / d.y).abs() };
    loop {
        // seri persis di sudut: dua tile sisi hanya tersentuh di
        // satu titik; slab lama menghitungnya menembus, jadi
        // keduanya tetap dicek pada fraksi yang sama
        if (t_max_x - t_max_y).abs() < 1e-6
            && t_max_x <= 1.0 && t_max_x.is_finite() {
            let t = t_max_x;
            if blocks(tx + step_x, ty, t)
                || blocks(tx, ty + step_y, t) {
                return Some(t);
            }
            tx += step_x; ty += step_y;
            t_max_x += t_delta_x; t_max_y += t_delta_y;
            if blocks(tx, ty, t) { return Some(t); }
            continue;
        }
        let t = t_max_x.min(t_max_y);
        if t > 1.0 || !t.is_finite() { return None; }
        if t_max_x < t_max_y {
            tx += step_x; t_max_x += t_delta_x;
        } else {
            ty += step_y; t_max_y += t_delta_y;
        }
        if blocks(tx, ty, t) { return Some(t); }
    }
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
    // lompat membantu naik/turun tebing kecil <=5 level
    // (2,25 m); tebing lebih tinggi tetap dinding
    slope_range(pos) > crate::pcg::JUMP_STEP_LEVELS
}
// rentang level elevasi di bawah kotak kaki: >2 level (0,9 m)
// = tebing, tidak bisa jalan kaki naik maupun turun (jalur
// switchback/ramp authored selalu <=1 level per tile)
fn slope_range(pos: Vec2) -> i32 {
    if crate::pcg::interior_active() { return 0; }
    let (x0, x1) = (pos.x - 10.0, pos.x + 9.0);
    let (y0, y1) = (pos.y - 12.0, pos.y - 1.0);
    with_world(|w| {
        let (mut lo, mut hi) = (i32::MAX, i32::MIN);
        for ty in (y0 / T).floor() as i32..=(y1 / T).floor() as i32 {
            for tx in (x0 / T).floor() as i32..=(x1 / T).floor() as i32 {
                if matches!(w.tile(tx, ty), TK_WATER | TK_HOUSE
                    | TK_LANDMARK | TK_CAMPUS | TK_TREE
                    | TK_FENCE | TK_WELL) { continue; }
                let lv = w.height_level(tx, ty);
                lo = lo.min(lv); hi = hi.max(lv);
            }
        }
        if hi == i32::MIN { 0 } else { hi - lo }
    })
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
    slope_range(pos) > crate::pcg::WALK_STEP_LEVELS
}

// ---- perahu nelayan desa (gratis dipakai, bukan milik pribadi:
// tidak ada beli/sewa, jadi tidak ada arbitrase ekonomi; posisi
// + status naik tersimpan supaya tutup aplikasi di tengah laut
// aman). Lambung hanya boleh di tile air: lima titik sampel
// (haluan, buritan, dua sisi lambung, tengah) semua TK_WATER,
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
// beda tinggi darat-air maks naik/turun perahu: baris tengah
// plaza dermaga 1,35 m harus bisa, tebing 1,8 m tetap ditolak
pub(crate) const BOAT_STEP_MAX: f32 = 1.4;
// tambatan awal: sisi timur ujung dermaga, haluan ke laut
pub(crate) fn boat_spawn(seed: u64) -> Boat {
    if crate::pcg::world_is_big() {
        return Boat { pos: vec2(8.0*T+16.0,185.0*T+16.0), vel: Vec2::ZERO, dir: vec2(0.0,1.0), aboard:false, creak_t:0.0 };
    }
    let px = crate::pcg::pier_x(seed); let cy = crate::pcg::sea_coast_y(seed, px);
    Boat { pos: vec2((px+5) as f32*T+16.0,(cy+29) as f32*T+16.0),
           vel: Vec2::ZERO, dir: vec2(0.0, 1.0),
           aboard: false, creak_t: 0.0 }
}
pub(crate) fn boat_water_ok(pos: Vec2, dir: Vec2) -> bool {
    let side = vec2(-dir.y, dir.x);
    // kano mesh +-3,43x0,59 m: sampel ujung/sisi/sudut +
    // dekor padat danau (gubuk/perahu tambat/keramba)
    // menabrak, eceng gondok tembus
    [Vec2::ZERO, dir * 104.0, dir * -104.0,
     side * 19.0, side * -19.0,
     dir * 84.0 + side * 17.0, dir * 84.0 - side * 17.0,
     dir * -84.0 + side * 17.0, dir * -84.0 - side * 17.0]
    .iter().all(|&o| {
        let p = pos + o;
        let (tx, ty) = ((p.x / T).floor() as i32,
                        (p.y / T).floor() as i32);
        is_water(tx, ty) && matches!(
            crate::pcg::lake_decor(tx, ty),
            crate::pcg::LAKE_DECOR_NONE
            | crate::pcg::LAKE_DECOR_ECENG)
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
    let prev_dir = b.dir;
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
        for cand in [prev_dir, b.vel.normalize_or_zero(),
                     vec2(0.0, 1.0),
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
            if (c - pos).length() > BOAT_BOARD_R || blocked(c) { continue; }
            // turun hanya ke darat setinggi air (+1 m): bukan
            // teleport memanjat tebing pantai dari perahu
            if ground_y_tile(tx, ty) > ground_y(pos) + BOAT_STEP_MAX {
                continue;
            }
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
