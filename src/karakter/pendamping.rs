// Pendamping (hero tidak aktif, ala Atreus): AI murni target/posisi/dash.
// Eksekusi tembak/gerak bersama tetap di main/combat.
use crate::*;
// kecepatan ikut: di atas sprint pemain supaya bisa mengejar,
// proporsional melambat saat dekat target (pemanggil)
pub(crate) const COMP_FOLLOW_SPEED: f32 = 128.0; // 4 m/dtk
pub(crate) const COMP_CATCHUP_SPEED: f32 = 160.0; // 5 m/dtk saat jauh
pub(crate) const COMP_DASH_COOLDOWN: f32 = 1.60;
pub(crate) fn companion_dash_dir(gap: f32, to_target: Vec2, crowded: usize,
                                 player_dashing_away: bool,
                                 dash_cd: f32, dash_t: f32) -> Option<Vec2> {
    if dash_cd > 0.0 || dash_t > 0.0 { return None; }
    let dist = to_target.length();
    let evade = crowded >= 2 && dist > 70.0;
    let catch_up = gap > 150.0 && dist > 110.0;
    let follow_dash = player_dashing_away && gap > 105.0 && dist > 90.0;
    if evade || catch_up || follow_dash {
        Some(to_target / dist) // dist > 70 di semua jalur: tidak pernah nol
    } else { None }
}

// steering rintangan dash pendamping (gamedev-game-ai): probe avoidance
// yang sama dengan slime + belok terhalus cap sudut, supaya pendamping
// mengalir mengelilingi rumah/pohon ke target dash-nya, bukan menggerus
// dinding sepanjang dash. Dash pemain sengaja tidak di-steer: pemain
// mengendalikan garisnya sendiri. Dekat target arah dipertahankan
// (anti overshoot berbalik/berputar); tabrakan dunia tetap dash_step.
pub(crate) fn companion_dash_steer(pos: Vec2, dir: Vec2, to_target: Vec2,
                                   dt: f32) -> Vec2 {
    let dist = to_target.length();
    if dist < 36.0 { return dir; }
    let want = to_target / dist;
    // kandidat belok rapat di sekitar arah target; sah hanya kalau
    // probe dekat DAN jauh bebas (probe tunggal lolos sudut pagar lalu
    // menggerus dinding). Dari yang sah pilih yang paling searah
    // target, seri dipecah probe terdekat ke target (sisi celah).
    let mut best: Option<(f32, Vec2)> = None;
    for ang in [0.0f32, 0.45, -0.45, 0.9, -0.9, 1.35, -1.35, 1.8, -1.8] {
        let (c, sn) = (ang.cos(), ang.sin());
        let rot = vec2(want.x * c - want.y * sn, want.x * sn + want.y * c);
        if blocked(pos + rot * 28.0) || blocked(pos + rot * 56.0) { continue; }
        let score = rot.dot(want) - (pos + rot * 56.0 - (pos + to_target)).length() * 0.001;
        if best.map_or(true, |(b, _)| score > b) { best = Some((score, rot)); }
    }
    let want = best.map_or(want, |(_, rot)| rot);
    turn_capped(dir, want, 9.0, dt)
}

// pendamping ala Atreus tidak memulai pertarungan: tembakan bantuan
// otomatis + stance hanya ke musuh yang sudah terlibat (bukan
// Wander yang santai). Volley tombol Bantu adalah perintah
// eksplisit pemain, jadi tetap boleh menarget musuh terlihat
// apa pun state-nya (utility di bawah yang memilih).
pub(crate) fn companion_engaged(state: SlimeState) -> bool {
    state != SlimeState::Wander
}

// utility target pendamping (utility-ai): dekat + ancang/
// terjangan + HP rendah; bonus inertia target kini hanya
// untuk kandidat hidup dalam jangkauan (anti-thrash, tidak
// menghidupkan target yang sudah veto jarak/HP).
pub(crate) fn companion_utility(dist: f32, range: f32,
        state: SlimeState, hp: i32, max_hp: i32,
        current: bool) -> f32 {
    if hp <= 0 || !dist.is_finite() || !range.is_finite()
        || range <= 0.0 || dist > range {
        return 0.0;
    }
    let near = (1.0 - dist / range).clamp(0.0, 1.0);
    let threat = match state {
        SlimeState::Windup => 0.45,
        SlimeState::Lunge => 0.32,
        SlimeState::Chase => 0.12,
        SlimeState::Alert => 0.06,
        SlimeState::Recover => 0.03,
        SlimeState::Wander => 0.0,
    };
    let low = (1.0 - hp as f32 / max_hp.max(1) as f32)
        .clamp(0.0, 1.0) * 0.35;
    near * 0.75 + threat + low
        + if current { 0.12 } else { 0.0 }
}

// pilih target pendamping dari kandidat (id, pos, state,
// hp, max_hp): terlihat (garis tembak bebas), terlibat saja
// bila diminta, skor utility tertinggi; seri = indeks awal.
pub(crate) fn companion_pick(
        candidates: &[(u64, Vec2, SlimeState, i32, i32)],
        from: Vec2, range: f32, engaged_only: bool,
        current_id: u64, check_los: bool) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, &(id, pos, state, hp, max_hp)) in
            candidates.iter().enumerate() {
        if engaged_only && !companion_engaged(state) {
            continue;
        }
        let dist = (pos - from).length();
        let score = companion_utility(dist, range, state,
            hp, max_hp, id == current_id);
        if score <= 0.0
            || (check_los
                && shot_blocked(from, pos - vec2(0.0, 10.0))) {
            continue;
        }
        if best.map_or(true, |(_, b)| score > b) {
            best = Some((i, score));
        }
    }
    best.map(|(i, _)| i)
}

// titik dukung pendamping: pita ~185 unit dari musuh di sisi
// pemimpin + geser samping, tidak lebih 205 dari pemimpin
// (tetap dalam jangkauan tembak + tidak ketinggalan).
pub(crate) fn companion_stance_point(leader: Vec2,
        enemy: Vec2, side: f32) -> Vec2 {
    let away = (leader - enemy).normalize_or_zero();
    let away = if away == Vec2::ZERO { vec2(1.0, 0.0) }
               else { away };
    let perp = vec2(-away.y, away.x)
        * if side < 0.0 { -1.0 } else { 1.0 };
    let point = enemy + away * 185.0 + perp * 70.0;
    let to = point - leader;
    if to.length() > 205.0 {
        leader + to.normalize_or_zero() * 205.0
    } else { point }
}

// pendamping tidak berdiri di garis terjangan musuh MANA
// PUN, bukan hanya target terpilih. Kandidat = titik asal,
// geser tegak lurus +-84 per garis, dan pasangan dua garis
// (garis sejajar yang menjepit tidak bisa dihindari geser
// tunggal berurutan: menghindari garis kedua mengembalikan
// titik ke garis pertama). Pilih kandidat terdekat yang
// >=58 unit dari SEMUA segmen; tidak ada yang lolos =
// kandidat dengan jarak minimum terbesar (paling aman
// yang tersedia). Sisi pilihan (sisi titik/side) menang
// pada seri jarak geser. lines = (musuh, target terjangan).
// Kandidat terhalang dinding/air dilewati (sisi lawan masih
// bisa dipilih, bukan seluruh dodge batal di pemanggil);
// titik asal selalu sah sebagai cadangan walau terhalang.
pub(crate) fn companion_avoid_lunges(point: Vec2,
        lines: &[(Vec2, Vec2)], side: f32) -> Vec2 {
    if !point.is_finite() { return point; }
    let valid: Vec<(Vec2, Vec2)> = lines.iter().copied()
        .filter(|&(e, t)| e.is_finite() && t.is_finite()
            && (t - e).length() >= 1.0).collect();
    // (tegak lurus, tanda pilihan) per garis sah
    let perps: Vec<(Vec2, f32)> = valid.iter()
        .map(|&(enemy, target)| {
            let dir = (target - enemy).normalize_or_zero();
            let cross = dir.x * (point.y - enemy.y)
                - dir.y * (point.x - enemy.x);
            let sign = if cross > 1.0 { 1.0 }
                       else if cross < -1.0 { -1.0 }
                       else if side < 0.0 { -1.0 } else { 1.0 };
            (vec2(-dir.y, dir.x), sign)
        }).collect();
    if perps.is_empty() { return point; }
    let mut cands = vec![point];
    // tunggal: semua sisi pilihan dulu, baru sisi lawan
    for flip in [1.0, -1.0] {
        for &(perp, sign) in &perps {
            cands.push(point + perp * sign * flip * 84.0);
        }
    }
    // pasangan: urut kombinasi tanda pilihan->lawan
    for (fa, fb) in [(1.0, 1.0), (1.0, -1.0),
                     (-1.0, 1.0), (-1.0, -1.0)] {
        for i in 0..perps.len() {
            for j in i + 1..perps.len() {
                cands.push(point
                    + perps[i].0 * perps[i].1 * fa * 84.0
                    + perps[j].0 * perps[j].1 * fb * 84.0);
            }
        }
    }
    let min_dist = |p: Vec2| valid.iter()
        .map(|&(e, t)| segment_distance(e, t, p))
        .fold(f32::INFINITY, f32::min);
    // seri jarak geser: jangan menyeberang garis yang
    // dilanggar titik asal berlawanan sisi pilihannya
    let penalty = |p: Vec2| valid.iter().zip(&perps)
        .filter(|&(&(e, t), &(perp, sign))| {
            segment_distance(e, t, point) < 58.0
                && (p - point).dot(perp) * sign < -0.001
        }).count();
    // (titik, jarak geser, penalti) lolos semua garis
    let mut safe: Option<(Vec2, f32, usize)> = None;
    // (titik, jarak minimum, jarak geser, penalti) cadangan
    let mut best: Option<(Vec2, f32, f32, usize)> = None;
    for p in cands {
        if p != point && blocked(p) { continue; }
        let moved = (p - point).length();
        let d = min_dist(p);
        let pen = penalty(p);
        if d >= 58.0 && safe.map_or(true, |(_, m, bp)| {
            moved < m || (moved == m && pen < bp)
        }) {
            safe = Some((p, moved, pen));
        }
        if best.map_or(true, |(_, bd, bm, bp)| {
            d > bd || (d == bd && (moved < bm
                || (moved == bm && pen < bp)))
        }) {
            best = Some((p, d, moved, pen));
        }
    }
    safe.map_or_else(
        || best.map_or(point, |(p, _, _, _)| p),
        |(p, _, _)| p)
}

pub(crate) fn companion_behind_step(cur: Vec2,
                                    target: Vec2,
                                    dt: f32) -> Vec2 {
    if !cur.is_finite() { return target; }
    if !target.is_finite() || !dt.is_finite() || dt <= 0.0 {
        return cur;
    }
    cur + (target - cur)
        * (1.0 - (-dt * 2.5).exp())
}

// kandidat titik stance pendamping berurutan: sisi
// pilihan + offset bahu berlawanan, sisi pilihan polos,
// cermin + offset, cermin polos. Pemanggil memilih
// pertama yang tidak terhalang + garis tembak bebas;
// semua terhalang = fallback belakang pemimpin.
pub(crate) fn companion_stance_candidates(
        leader: Vec2, enemy: Vec2, side: f32,
        behind_off: Vec2) -> [Vec2; 4] {
    let p1 = companion_stance_point(leader, enemy, side);
    let p2 = companion_stance_point(leader, enemy, -side);
    [p1 + behind_off, p1, p2 + behind_off, p2]
}

pub(crate) fn companion_in_band(comp: Vec2, enemy: Vec2,
        leader: Vec2) -> bool {
    let d = (comp - enemy).length();
    (145.0..=265.0).contains(&d)
        && (comp - leader).length() <= 270.0
}

// ---- remake AI Hana/pendamping: FSM eksplisit + utility ancaman ----
// Mode: 0 Santai 1 Ikut 2 Dukung 3 Mundur 4 Kejar. Hysteresis:
// Mundur bertahan min 0,4 dtk, Dukung min 0,3 dtk (anti flicker).
pub(crate) fn companion_mode(prev: u8, t_in: f32, enemy: bool,
        crowded: usize, gap: f32, leader_moving: bool) -> u8 {
    if crowded >= 2 || (prev == 3 && t_in < 0.4 && crowded >= 1) {
        return 3;
    }
    if enemy || (prev == 2 && t_in < 0.3) { return 2; }
    if gap > 150.0 { return 4; }
    if leader_moving || gap > 70.0 { return 1; }
    0
}

// kandidat utility v2: ancaman ke PEMAIN ikut dinilai, bukan
// hanya jarak ke pendamping. windup_at_leader = ancang/terjangan
// diarahkan ke pemimpin; locked = target lock pemain;
// penting = elite/boss. Angka bonus pilihan agent.
#[derive(Clone, Copy)]
pub(crate) struct CompCand {
    pub(crate) id: u64, pub(crate) pos: Vec2,
    pub(crate) state: SlimeState, pub(crate) hp: i32,
    pub(crate) max_hp: i32, pub(crate) dist_leader: f32,
    pub(crate) windup_at_leader: bool, pub(crate) locked: bool,
    pub(crate) penting: bool,
}
pub(crate) fn companion_utility2(c: &CompCand, dist: f32,
        range: f32, current: bool) -> f32 {
    let base = companion_utility(dist, range, c.state,
        c.hp, c.max_hp, current);
    if base <= 0.0 { return 0.0; }
    // musuh dekat pemimpin lebih mendesak daripada dekat Hana
    let ancaman = (1.0 - c.dist_leader / 320.0).clamp(0.0, 1.0)
        * match c.state {
            SlimeState::Windup | SlimeState::Lunge => 0.55,
            SlimeState::Chase => 0.30,
            _ => 0.08,
        };
    base + ancaman
        + if c.windup_at_leader { 0.35 } else { 0.0 }
        + if c.locked { 0.18 } else { 0.0 }
        + if c.penting { 0.10 } else { 0.0 }
}
pub(crate) fn companion_pick2(cands: &[CompCand], from: Vec2,
        range: f32, engaged_only: bool, current_id: u64,
        check_los: bool) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, c) in cands.iter().enumerate() {
        if engaged_only && !companion_engaged(c.state) { continue; }
        let score = companion_utility2(c, (c.pos - from).length(),
            range, c.id == current_id);
        if score <= 0.0 || (check_los
            && shot_blocked(from, c.pos - vec2(0.0, 10.0))) {
            continue;
        }
        if best.map_or(true, |(_, b)| score > b) {
            best = Some((i, score));
        }
    }
    best.map(|(i, _)| i)
}

// jangan berdiri di garis lock pemimpin->musuh (menghalangi
// kamera/crosshair): geser tegak lurus ke sisi pilihan.
pub(crate) fn companion_clear_lock(point: Vec2, leader: Vec2,
        enemy: Vec2, side: f32) -> Vec2 {
    if segment_distance(leader, enemy, point) >= 46.0 {
        return point;
    }
    let dir = (enemy - leader).normalize_or_zero();
    if dir == Vec2::ZERO { return point; }
    let perp = vec2(-dir.y, dir.x)
        * if side < 0.0 { -1.0 } else { 1.0 };
    point + perp * 58.0
}

// catch-up: 0 normal, 1 boost lari, 2 teleport aman.
// Teleport hanya jauh sekali atau di luar pandangan kamera,
// tidak pop-in di depan mata pemain.
pub(crate) fn companion_catchup(gap: f32, in_view: bool) -> u8 {
    if gap > 520.0 || (gap > 340.0 && !in_view) { 2 }
    else if gap > 150.0 { 1 } else { 0 }
}

// seruan kontekstual anti-spam: prioritas belakang > keroyok.
// cd = jeda sebelum seruan berikutnya boleh bunyi.
pub(crate) fn companion_callout(behind_windup: bool,
        crowded: usize, cd: f32) -> Option<(&'static str, f32)> {
    if cd > 0.0 { return None; }
    if behind_windup {
        Some(("Di belakangmu, awas!", 6.0))
    } else if crowded >= 2 {
        Some(("Aku dikeroyok, mundur dulu!", 8.0))
    } else { None }
}
