// Aturan tempur murni (tanpa gambar/input): FSM musuh, gerakan,
// parry/block/stamina/combo, penanda cue, skill, auto-aim, target pendamping.
use crate::*;

// AI musuh (gamedev-game-ai): FSM kecil + hysteresis radius supaya tidak
// flicker di batas, telegraph sebelum menyerang, reaksi tidak instan.
#[derive(PartialEq, Clone, Copy, Debug)]
pub(crate) enum SlimeState { Wander, Alert, Chase, Windup, Lunge, Recover }
pub(crate) const AGGRO_R: f32 = 440.0; // radius slime menyadari pemain
pub(crate) const LEASH_R: f32 = 760.0; // lepas aggro (hysteresis, jauh di atas AGGRO_R)
pub(crate) const WINDUP_R: f32 = 96.0; // 3 m: mulai ancang-ancang menerjang
pub(crate) fn windup_time(kind: u8) -> f32 { monster_spec(kind).windup }
// Otak per karakter monster (game-ai: perceive->decide->steer;
// rpg: level zona menaikkan kecerdasan, bukan cuma HP/damage).
// tier 0..3 dari level zona (elite +1): prediksi gerak pemain,
// strafe/kite, mundur saat HP rendah, ingatan pencarian, dan
// jeda reaksi membaik per tier; windup TIDAK dipendekkan supaya
// telegraph + denting parry tetap adil di semua level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MonsterBrain {
    pub(crate) predict: f32, // detik lead target terjangan
    pub(crate) strafe: f32,  // kekuatan gerak menyamping saat kejar
    pub(crate) kite: f32,    // jarak jaga (0 = melee nempel)
    pub(crate) retreat_hp: f32, // fraksi HP mulai hit-and-run (0 = tidak)
    pub(crate) search: f32,  // ingatan posisi terakhir terlihat
    pub(crate) react: f32,   // jeda Alert->Chase
    pub(crate) recover: f32, // pengali atk_cd sesudah serangan
    pub(crate) pack: bool,   // koordinasi kawanan (flank lebar)
}
pub(crate) fn monster_brain(kind: u8, lvl: i32, elite: bool)
    -> MonsterBrain {
    let tier = (((lvl.max(1) - 1) / 5) + elite as i32).clamp(0, 3);
    let (predict, strafe, kite, retreat_hp, pack) = match kind {
        MON_BRUTE => (0.05, 0.05, 0.0, 0.0, false),
        MON_BOAR => (0.30, 0.0, 0.0, 0.0, false),
        MON_SNAKE => (0.35, 0.55, 215.0, 0.30, false),
        MON_GOLEM => (0.0, 0.0, 0.0, 0.0, false),
        MON_CRAB => (0.15, 1.0, 0.0, 0.20, false),
        MON_LEECH => (0.10, 0.15, 0.0, 0.0, false),
        MON_HYENA => (0.30, 0.70, 0.0, 0.35, true),
        MON_WOLF => (0.45, 0.85, 0.0, 0.25, true),
        MON_BAT => (0.20, 1.15, 0.0, 0.30, false),
        MON_JELLY => (0.25, 0.35, 205.0, 0.25, false),
        MON_BOSS => (0.10, 0.05, 0.0, 0.0, false),
        MON_PONGGO => (0.50, 0.80, 0.0, 0.0, false),
        _ => (0.0, 0.10, 0.0, 0.0, false), // slime
    };
    let smart = [0.35f32, 0.65, 1.0, 1.25][tier as usize];
    MonsterBrain {
        predict: predict * smart,
        strafe: strafe * (0.6 + 0.2 * tier as f32),
        kite,
        // mundur hanya monster licik level menengah+: zona awal
        // tetap lurus supaya pemain belajar ritme dasar dulu
        retreat_hp: if tier >= 1 { retreat_hp } else { 0.0 },
        search: 1.8 + 0.5 * tier as f32,
        react: (0.48 - 0.08 * tier as f32
            - if pack { 0.04 } else { 0.0 }).max(0.20),
        recover: 1.0 - 0.07 * tier as f32,
        pack,
    }
}
// arah kejar otak monster (murni, dites): kite menjaga jarak,
// HP rendah + licik = mundur menjauh sampai jarak aman lalu
// kembali (hit-and-run), strafe menyamping berosilasi per
// indeks supaya kawanan tidak bergerak serempak.
// kembalikan (arah, menghindar?) -- menghindar = retreat/kite,
// pemanggil melewatkan campuran flank kawanan saat itu.
// Retreat hanya selama atk_cd berjalan (baru menyerang):
// tanpa gerbang ini monster berosilasi di batas jarak dan
// tidak pernah kembali menyerang pemain yang diam.
pub(crate) fn monster_chase_dir(brain: MonsterBrain, pos: Vec2,
        target: Vec2, dist: f32, hp_frac: f32, idx: usize,
        phase: f32, atk_ready: bool) -> (Vec2, bool) {
    let to = (target - pos).normalize_or_zero();
    if to == Vec2::ZERO { return (to, false); }
    let side = vec2(-to.y, to.x)
        * if idx % 2 == 0 { 1.0 } else { -1.0 };
    if brain.retreat_hp > 0.0 && hp_frac <= brain.retreat_hp
        && dist < 280.0 && !atk_ready {
        return ((-to + side * brain.strafe * 0.6)
            .normalize_or_zero(), true);
    }
    if brain.kite > 0.0 && dist < brain.kite {
        return ((-to + side * brain.strafe).normalize_or_zero(), true);
    }
    ((to + side * brain.strafe * (phase + idx as f32 * 1.7).sin() * 0.55)
        .normalize_or_zero(), false)
}
// jarak mulai ancang: ranged meludah dari jauh, babi charge dari
// jarak menengah, sisanya terjangan dekat
pub(crate) fn windup_range(kind: u8) -> f32 {
    let sp = monster_spec(kind);
    if sp.ranged { 230.0 } else if kind == MON_BOAR { 170.0 }
    else if kind == MON_PONGGO { 200.0 } // menukik dari jauh
    else if kind == MON_BOSS { 130.0 } else { WINDUP_R }
}
pub(crate) fn slime_transition(state: SlimeState, state_t: f32, dist: f32, atk_ready: bool, windup_t: f32, windup_r: f32, react_t: f32) -> SlimeState {
    use SlimeState::*;
    match state {
        Wander if dist < AGGRO_R => Alert,
        Alert if dist > LEASH_R => Wander,
        Alert if state_t >= react_t => Chase, // jeda reaksi per otak/level
        Chase if dist > LEASH_R => Wander,
        Chase if dist < windup_r && atk_ready => Windup,
        Windup if state_t >= windup_t => Lunge,
        Lunge if state_t >= 0.42 => Recover,
        Recover if state_t >= 0.55 => Chase,
        s => s,
    }
}

// steering avoidance (gamedev-game-ai): probe ke depan, belok ke arah bebas
// terdekat; cukup untuk rumah/pohon di dunia tak terbatas tanpa A*.
pub(crate) fn steer_avoid(pos: Vec2, dir: Vec2) -> Vec2 {
    if dir == vec2(0.0, 0.0) { return dir; }
    for ang in [0.0f32, 0.7, -0.7, 1.4, -1.4] {
        let (c, sn) = (ang.cos(), ang.sin());
        let rot = vec2(dir.x * c - dir.y * sn, dir.x * sn + dir.y * c);
        if !blocked(pos + rot * 52.0) { return rot; }
    }
    dir
}
// ---- gerakan karakter (game-feel + physics-tuning): akselerasi dan
// deselerasi beda laju, belok balik arah dibantu rem ekstra supaya responsif
// tanpa rasa es. Input analog: target kecepatan sebanding magnitudo joystick.
// spek user Fase 1: lari 2 m/dtk, sprint 3,5 m/dtk (1 tile = 1 m = 32 unit)
pub(crate) const MOVE_SPEED: f32 = 64.0; // 2 m/dtk
pub(crate) const SPRINT_SPEED: f32 = 112.0; // 3,5 m/dtk
pub(crate) const SPRINT_RIM: f32 = 0.9; // joystick mentok tepi = sprint
// cap kecepatan dari magnitudo input: analog proporsional sampai lari
// penuh di tepi sprint, lalu ramp halus 2 -> 3,5 m/dtk di 10%
// terakhir joystick (ramp 2 -> 3,5 m/dtk, tidak ada lompatan). Shift = sprint
// proporsional. Block/tarik panah/guard break (can_sprint false)
// menahan cap di lari; skala lambatnya diterapkan pemanggil sesudah ini.
pub(crate) fn move_speed_cap(mag: f32, sprint_key: bool, can_sprint: bool) -> f32 {
    let mag = mag.clamp(0.0, 1.0);
    if can_sprint && sprint_key {
        SPRINT_SPEED * mag
    } else if can_sprint && mag > SPRINT_RIM {
        MOVE_SPEED + (SPRINT_SPEED - MOVE_SPEED) * (mag - SPRINT_RIM) / (1.0 - SPRINT_RIM)
    } else {
        MOVE_SPEED * (mag / SPRINT_RIM).min(1.0)
    }
}
// input diskala supaya move_velocity (target = input * MOVE_SPEED)
// menghasilkan cap di atas; arah dipertahankan persis
pub(crate) fn scaled_move_input(input: Vec2, sprint_key: bool, can_sprint: bool) -> Vec2 {
    let mag = input.length();
    if mag < 0.001 { return vec2(0.0, 0.0); }
    input / mag * (move_speed_cap(mag, sprint_key, can_sprint) / MOVE_SPEED)
}
// fase langkah: panjang langkah membesar dengan kecepatan
// (0,63 m jalan santai -> 1 m sprint), jadi frekuensi langkah
// terbaca manusiawi di kedua kecepatan, bukan meluncur
pub(crate) fn walk_phase_rate(speed: f32) -> f32 {
    let speed = speed.clamp(0.0, 128.0);
    let step = 20.0 + 12.0 * (speed / SPRINT_SPEED).clamp(0.0, 1.0);
    speed * std::f32::consts::PI / step
}
// kecepatan ikut pendamping/escort: di atas sprint pemain supaya
// bisa mengejar, proporsional melambat saat dekat target (pemanggil)
pub(crate) const COMP_FOLLOW_SPEED: f32 = 128.0; // 4 m/dtk
pub(crate) const COMP_CATCHUP_SPEED: f32 = 160.0; // 5 m/dtk saat jauh
pub(crate) const ESCORT_SPEED: f32 = 144.0; // 4,5 m/dtk mengejar
pub(crate) const ESCORT_CROWDED_SPEED: f32 = 128.0; // 4 m/dtk mundur dikeroyok
// kecepatan musuh diskala ke pemain 2/3,5 m/dtk: chase rata-rata
// antar-hop = puncak * 0,5 (meluruh exp(-3,2t), hop 0,5 dtk).
// Zona Lv1 rata-rata ~1 m/dtk (lari biasa bisa lepas), zona tinggi
// ~1,9 m/dtk (harus sprint untuk lepas, sprint tetap menang);
// pengali per jenis monster dari tabel grind.
pub(crate) fn slime_wander_speed() -> f32 { 42.0 } // puncak hop 1,3 m/dtk
pub(crate) fn monster_chase_speed(kind: u8, lvl: i32) -> f32 {
    (64.0 + (lvl.max(1) - 1) as f32 * 6.0).min(124.0)
        * monster_spec(kind).chase
}
pub(crate) fn move_velocity(vel: Vec2, input: Vec2, dt: f32) -> Vec2 {
    let target = input * MOVE_SPEED;
    let rate = if input == vec2(0.0, 0.0) {
        9.0 // lepas joystick: meluncur berhenti ~0,25 dtk, tidak kaku
    } else if vel.dot(target) < 0.0 {
        17.0 // balik arah: rem + belok cepat
    } else {
        11.0 // akselerasi dari diam / belok landai
    };
    let v = vel + (target - vel) * (1.0 - (-dt * rate).exp());
    if input == vec2(0.0, 0.0) && v.length() < 5.0 { vec2(0.0, 0.0) } else { v }
}
// dash/roll Souls (retune role pedang, angka agent): lebih
// pendek dari dash lama (0,22 dtk/620/~148 unit -> 0,18/460/
// ~90 unit integral), cooldown ikut pendek 0,85, i-frame inti
// 0,14, dan kini berbiaya stamina 16 (boleh saat stamina >0,
// terkuras clamp 0) -- roll bukan jalan keluar gratis lagi.
pub(crate) const DASH_TIME: f32 = 0.18;
pub(crate) const DASH_IFRAMES: f32 = 0.14;
pub(crate) const DASH_COOLDOWN: f32 = 0.85;
pub(crate) const DASH_STAMINA: f32 = 16.0;
pub(crate) const DASH_BUFFER: f32 = 0.15;
pub(crate) fn dash_direction(input: Vec2, facing: Vec2) -> Vec2 {
    if input.length() > 0.15 {
        input.normalize()
    } else if facing.length_squared() > 0.001 {
        facing.normalize()
    } else {
        vec2(0.0, 1.0)
    }
}
pub(crate) fn dash_ready(dash_cd: f32, dash_t: f32, blocking: bool,
                         guard_break_t: f32) -> bool {
    dash_cd <= 0.0 && dash_t <= 0.0 && !blocking && guard_break_t <= 0.0
}
// dash membatalkan recovery melee (pedang/tombak) saja: jeda
// anti-spam panah dan cooldown orb mage tidak boleh dipotong,
// kalau tidak dash jadi jalan pintas spam tembakan.
pub(crate) fn dash_cancel_cooldown(weapon: usize, cooldown: f32) -> f32 {
    if weapon <= 1 { cooldown.min(DASH_TIME) } else { cooldown }
}
// antrean dash: tekan Dash saat cooldown masih jalan tidak boleh
// hilang (buffer lama 0,15 dtk kedaluwarsa jauh sebelum cooldown
// 1,20 dtk siap = dash beruntun terasa freeze/mati di HP).
// Buffer ditahan sampai cooldown siap (cap cooldown penuh),
// jadi 3x tekan beruntun = dash berantai begitu siap.
pub(crate) fn dash_queue(dash_cd: f32) -> f32 {
    DASH_BUFFER.max(dash_cd).min(DASH_COOLDOWN)
}
pub(crate) fn dash_invulnerable(dash_t: f32) -> bool {
    dash_t > DASH_TIME - DASH_IFRAMES && dash_t <= DASH_TIME
}
pub(crate) fn dash_speed(dash_t: f32) -> f32 {
    let p = (1.0 - dash_t / DASH_TIME).clamp(0.0, 1.0);
    460.0 * (0.78 + 0.48 * (p * std::f32::consts::PI).sin())
}
// gerak dash per sumbu dengan substep: musuh boleh ditembus saat i-frame,
// rumah/pohon/air/pagar tetap menghentikan; substep mencegah tunneling
// di FPS rendah. Posisi awal yang sudah terhalang boleh keluar seperti gerak biasa.
// allow_door hanya dash pemimpin saat masuk bangunan diizinkan;
// dash pendamping pintu tetap dinding seperti gerak biasanya
pub(crate) fn dash_step(pos: Vec2, dir: Vec2, dash_t: f32, dt: f32,
                        allow_door: bool) -> Vec2 {
    let delta = dir * dash_speed(dash_t) * dt;
    let steps = (delta.length() / 8.0).ceil().max(1.0) as i32;
    let mut was_blocked = blocked_leader(pos, allow_door);
    let mut p = pos;
    for _ in 0..steps {
        // bebas dari tile awal = tabrakan berlaku lagi; dash
        // keluar pagar tidak menembus rumah di belakangnya
        if was_blocked && !blocked_leader(p, allow_door) {
            was_blocked = false;
        }
        let old = p;
        p.x += delta.x / steps as f32;
        if !was_blocked && blocked_leader(p, allow_door) { p.x = old.x; }
        p.y += delta.y / steps as f32;
        if !was_blocked && blocked_leader(p, allow_door) { p.y = old.y; }
    }
    p
}
// dash pendamping: mengejar pemimpin yang dash menjauh/ketinggalan, atau
// mundur saat dikeroyok (>=2 musuh dekat, target = belakang pemain).
// Ambang jauh di atas jarak ikut normal (42) dan stance tempur (~110 dari
// pemimpin, tapi dekat targetnya) = hysteresis anti-flicker; cooldown
// lebih lama dari pemain supaya tidak spam dan tidak mencuri ritme dash
// pemain. Murni gerak: tanpa i-frame/hadiah apa pun untuk pemain, arah
// ke target gerak saat ini dan tabrakan dunia tetap lewat dash_step.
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
// hadap berputar halus ke arah gerak (tidak snap), tetap cepat untuk bidik
pub(crate) fn turn_toward(dir: Vec2, want: Vec2, dt: f32) -> Vec2 {
    if want == vec2(0.0, 0.0) { return dir; }
    let rate = if dir.dot(want) < -0.5 { 30.0 } else { 16.0 };
    let d = dir + (want - dir) * (1.0 - (-dt * rate).exp());
    // balik arah persis 180 derajat pada dt tertentu membuat d ~ nol;
    // hadap nol itu berbahaya (block_covers jadi menahan segala arah)
    if d.length_squared() < 1e-6 { want.normalize_or_zero() } else { d.normalize() }
}
// ---- parry ala Clair Obscur: Expedition 33: jendela singkat, berhasil =
// damage batal + musuh stagger + serangan berikutnya jadi counter berbonus.
// Meleset kena recovery, jadi spam tombol dihukum.
pub(crate) const PARRY_WINDOW: f32 = 0.22;
// startup parry (angka agent): 0,06 dtk ancang sebelum jendela
// aktif -- tekan terlalu mepet = kena, whiff tetap recovery
// penuh 0,55 dari tekan. parry_t dihitung mundur dari
// STARTUP+WINDOW; aktif hanya saat parry_t <= WINDOW.
pub(crate) const PARRY_STARTUP: f32 = 0.06;
pub(crate) const PARRY_RECOVERY: f32 = 0.55; // total dari tekan sampai bisa parry lagi
pub(crate) const COUNTER_WINDOW: f32 = 1.6;
// parry per frame gerak musuh: hanya terjangan yang benar-benar
// mendarat (tanpa syarat was_lunge, tekan Parry di dekat slime
// santai pun memicu counter gratis = farm exploit). State diambil
// SEBELUM transisi frame
// ini dan jarak diukur sepanjang segmen gerak (old -> pos), bukan
// titik akhir. Di HP FPS rendah satu frame terjangan melompat dari
// jarak 45 ke 22 dan state sudah Recover sebelum cek titik akhir,
// jadi tekanan parry yang timing-nya benar tetap kena damage penuh
// (input-systems: tekanan yang benar tidak boleh hilang oleh frame
// kasar; jendela 0,22 dtk + denting 0,32 dtk tidak berubah).
// jendela parry AKTIF saja (startup 0,06 belum aktif):
// satu definisi untuk monster + pukulan NPC/bandit
pub(crate) fn parry_active(parry_t: f32) -> bool {
    parry_t > 0.0 && parry_t <= PARRY_WINDOW
}
pub(crate) fn parry_catches_frame(was_lunge: bool, parry_t: f32,
                                  from: Vec2, to: Vec2, player: Vec2,
                                  invuln: f32) -> bool {
    was_lunge && parry_active(parry_t)
        && invuln <= 0.0
        && segment_circle_t(from, to, player, 40.0).is_some()
}
// parry berhasil kini langsung melukai penyerang; bonus counter
// diturunkan +2 -> +1 supaya total burst (parry+counter) tidak
// mengtrivialkan slime/brute dan pacing 2-4 hit tetap terjaga
pub(crate) const PARRY_DAMAGE: i32 = 2;
pub(crate) fn counter_damage(base: i32) -> i32 { base + 1 }
// block ala Dead Cells untuk SEMUA karakter/senjata: TAHAN tombol Parry
// = guard naik (damage jadi chip 1, knockback kecil, gerak lambat, tidak
// bisa menyerang); KETUK tepat waktu tetap parry seperti semula. Visual
// guard mengikuti senjata: Muse+pedang tameng, tombak gagang melintang,
// busur terangkat, sihir/Hana gelembung cahaya. Dua pembatas supaya
// block+parry tidak membuat pemain kebal: stamina dan arah hadap.
pub(crate) fn blocked_damage(raw: i32) -> i32 { raw.min(1) } // chip damage
pub(crate) const BLOCK_RECOVERY: f32 = 0.20; // lepas guard: jeda sebelum bisa aksi
// stamina (rpg: angka dari target rasa): 100 penuh, hantaman ter-block
// menguras 25 (slime) / 50 (brute) = tahan 4 hantaman slime atau 2 brute
// sebelum guard break. Menahan guard TIDAK menguras (yang dihukum menyerap
// hantaman, bukan menahan tombol); parry ketuk gratis stamina (skill timing
// dihargai, tidak pernah gagal diam-diam). Regen 40/dtk setelah jeda 0,8
// dtk sejak kurasan terakhir dan hanya saat tidak block.
pub(crate) const STAMINA_MAX: f32 = 100.0;
pub(crate) const STAMINA_REGEN: f32 = 40.0;
pub(crate) const STAMINA_DELAY: f32 = 0.8;
pub(crate) const GUARD_BREAK_T: f32 = 1.4; // stagger rentan (angka agent, dulu 0,9)
// regen saat guard naik: drastis lebih lambat, bukan nol
// (8/dtk lawan 40 bebas, sesudah jeda yang sama) -- menahan
// tameng selamanya tetap kalah stamina, tapi mundur pelan
// sambil guard memberi napas kecil. Gerak guard 0,45x.
pub(crate) const GUARD_REGEN: f32 = 8.0;
pub(crate) const GUARD_MOVE_SCALE: f32 = 0.45;
// stability: tameng satu tangan 25/50; dua tangan tanpa tameng
// (bilah saja) drain x1,5 = 37,5/75, guard jauh lebih rapuh.
#[cfg(test)]
pub(crate) fn block_drain(brute: bool) -> f32 { block_drain2(brute, false) }
pub(crate) fn block_drain2(brute: bool, twohand: bool) -> f32 {
    (if brute { 50.0 } else { 25.0 }) * if twohand { 1.5 } else { 1.0 }
}
// block stun: (kunci aksi dtk, knockback unit/dtk) diskala
// brute + stability; dua tangan terpental + terkunci lebih lama.
pub(crate) fn block_stun(brute: bool, twohand: bool) -> (f32, f32) {
    let (lock, knock) = if brute { (0.30, 240.0) } else { (0.18, 150.0) };
    if twohand { (lock * 1.5, knock * 1.4) } else { (lock, knock) }
}
// hantaman ter-block: stamina baru + guard pecah? Hantaman pemecah tetap
// ter-block (chip), sesudahnya guard jatuh dan pemain stagger.
#[cfg(test)]
pub(crate) fn stamina_block_hit(stamina: f32, brute: bool) -> (f32, bool) {
    stamina_block_hit2(stamina, brute, false)
}
pub(crate) fn stamina_block_hit2(stamina: f32, brute: bool,
                                 twohand: bool) -> (f32, bool) {
    let left = stamina - block_drain2(brute, twohand);
    if left <= 0.0 { (0.0, true) } else { (left, false) }
}
// SATU hasil hantaman ter-block untuk monster/proyektil/
// pukulan NPC: drain + stun + knockback stability yang sama,
// dua tangan selalu lebih rapuh di semua sumber.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BlockHit {
    pub(crate) stamina: f32,
    pub(crate) broken: bool,
    pub(crate) stun: f32,
    pub(crate) knock: f32,
}
pub(crate) fn blocked_hit(stamina: f32, brute: bool,
                          twohand: bool) -> BlockHit {
    let (left, broken) = stamina_block_hit2(stamina, brute, twohand);
    let (stun, knock) = block_stun(brute, twohand);
    BlockHit { stamina: left, broken, stun, knock }
}
// biaya stamina ayunan pedang per langkah (angka agent):
// 13+langkah, finisher +6, dua tangan x1,35. Boleh ayun
// selama stamina >0; terkuras clamp 0 dan menyentuh 0 =
// exhausted: recovery ayunan itu x1,45 (hukuman Souls).
pub(crate) fn sword_stamina_cost(step: u8, finisher: bool,
                                 twohand: bool) -> f32 {
    let base = 13.0 + step.min(8) as f32
        + if finisher { 6.0 } else { 0.0 };
    base * if twohand { 1.35 } else { 1.0 }
}
pub(crate) const THRUST_STAMINA: f32 = 18.0;
pub(crate) const EXHAUSTED_RECOVERY_MULT: f32 = 1.45;
// kuras stamina aksi: (sisa clamp 0, menyentuh 0 persis)
pub(crate) fn stamina_spend(stamina: f32, cost: f32) -> (f32, bool) {
    let left = stamina - cost.max(0.0);
    if left <= 0.0 { (0.0, stamina > 0.0) } else { (left, false) }
}
pub(crate) fn stamina_step(stamina: f32, dt: f32, since_drain: f32, blocking: bool,
                broken: bool) -> f32 {
    if broken {
        // selama stagger stamina terisi penuh lagi: hukuman selesai,
        // pemain kembali dengan guard utuh, bukan lingkaran pecah
        (stamina + STAMINA_MAX / GUARD_BREAK_T * dt).min(STAMINA_MAX)
    } else if since_drain >= STAMINA_DELAY {
        let rate = if blocking { GUARD_REGEN } else { STAMINA_REGEN };
        (stamina + rate * dt).min(STAMINA_MAX)
    } else {
        stamina
    }
}
// block BERARAH: hanya serangan dari kerucut depan yang tertahan
// (dot > -0,17 = +-100 derajat, longgar untuk jempol: samping-bahu masih
// tertahan, belakang persis lolos full damage). Parry sengaja TIDAK
// berarah: parry itu skill timing mengikuti denting, block itu posisi --
// dua identitas berbeda. Saat block, joystick memutar hadap perlahan.
pub(crate) fn block_covers(facing: Vec2, to_attacker: Vec2) -> bool {
    facing.normalize_or_zero().dot(to_attacker.normalize_or_zero()) > -0.17
}
// putar hadap dengan cap laju sudut (block: berputar menghadapi ancaman,
// tidak snap seperti gerak biasa)
pub(crate) fn turn_capped(dir: Vec2, want: Vec2, max_rad_s: f32, dt: f32) -> Vec2 {
    if want == vec2(0.0, 0.0) { return dir; }
    if dir == vec2(0.0, 0.0) { return want.normalize_or_zero(); }
    let (a, b) = (dir.y.atan2(dir.x), want.y.atan2(want.x));
    let mut d = b - a;
    while d > std::f32::consts::PI { d -= std::f32::consts::TAU; }
    while d < -std::f32::consts::PI { d += std::f32::consts::TAU; }
    let na = a + d.clamp(-max_rad_s * dt, max_rad_s * dt);
    vec2(na.cos(), na.sin())
}
// combo pedang Souls (retune user 2026-12-15, angka agent):
// basis 3 tebasan 3/3/5, cooldown 0,48/0,44/0,72 dan
// slash 0,42/0,40/0,58 -- komitmen ancang/aksi/pulih;
// damage naik sebanding jeda supaya DPS ~lama (6,7 vs 7,3),
// finisher Lv30 7/0,78. Tombak ikut retune konsistensi
// hierarki (4/4/6, lebih lambat, DPS combo di bawah). tiap 5 level membuka SATU langkah baru
// dengan animasi/bentuk/warna/suara sendiri (Lv5..30 = langkah
// 3..8, total 9). Langkah terakhir tier aktif = finisher
// (knockback/hit-stop/trauma terbesar). Damage per langkah naik
// pelan dan cooldown ikut naik, jadi DPS rantai penuh hanya naik
// ~1/3 dari basis: monster normal setara level tetap mati 2-4
// hit di semua tier (bonus level/upgrade yang menutup HP zona),
// boss tetap puluhan hit. Jeda lama / ganti senjata = reset.
pub(crate) const COMBO_WINDOW: f32 = 1.05; // Souls: jendela ikut komitmen panjang
pub(crate) const COMBO_STEPS_MAX: u8 = 9;
// bentuk busur slash per langkah (render3d): 0 busur, 1 busur
// balik, 2 busur lebar rendah, 3 silang X, 4 putaran penuh,
// 5 jatuhan vertikal, 6 gelombang rendah, 7 mahkota besar
#[derive(Clone, Copy)]
pub(crate) struct ComboStep {
    pub(crate) name: &'static str, // nama langkah (Indonesia)
    pub(crate) unlock: i32,        // level pembuka (1 = basis)
    pub(crate) dmg: i32,
    pub(crate) cd: f32,            // cooldown sesudah langkah ini
    pub(crate) reach: f32,
    pub(crate) sweep: f32,         // lebar busur (rad)
    pub(crate) sign: f32,          // arah ayun (+1/-1)
    pub(crate) shape: u8,
    pub(crate) col: (f32, f32, f32), // warna jejak tier
    pub(crate) step_in: f32,       // langkah badan ke depan
    pub(crate) slash_dur: f32,     // lama pose ayun
    pub(crate) snd_vol: f32,       // volume ayun (pitch lewat varian)
}
pub(crate) const COMBO: [ComboStep; 9] = [
    ComboStep { name: "Tebasan Naik", unlock: 1, dmg: 3, cd: 0.48,
        reach: 64.0, sweep: 2.6, sign: 1.0, shape: 0,
        col: (0.72, 0.78, 0.86), step_in: 85.0, slash_dur: 0.44, snd_vol: 0.70 },
    ComboStep { name: "Silang Diagonal", unlock: 1, dmg: 3, cd: 0.44,
        reach: 68.0, sweep: 2.6, sign: -1.0, shape: 1,
        col: (0.76, 0.74, 0.68), step_in: 95.0, slash_dur: 0.42, snd_vol: 0.74 },
    ComboStep { name: "Sapuan Pinggang", unlock: 1, dmg: 4, cd: 0.52,
        reach: 78.0, sweep: 3.4, sign: 1.0, shape: 2,
        col: (0.64, 0.72, 0.78), step_in: 110.0, slash_dur: 0.48, snd_vol: 0.82 },
    ComboStep { name: "Hantaman Puncak", unlock: 1, dmg: 5, cd: 0.72,
        reach: 84.0, sweep: 2.0, sign: 1.0, shape: 5,
        col: (0.86, 0.84, 0.78), step_in: 145.0, slash_dur: 0.60, snd_vol: 0.92 },
    ComboStep { name: "Silang Cahaya", unlock: 5, dmg: 4, cd: 0.52,
        reach: 88.0, sweep: 2.9, sign: 1.0, shape: 3,
        col: (0.86, 0.80, 0.64), step_in: 105.0, slash_dur: 0.44, snd_vol: 0.84 },
    ComboStep { name: "Putaran Daun", unlock: 10, dmg: 5, cd: 0.64,
        reach: 92.0, sweep: 6.28, sign: 1.0, shape: 4,
        col: (0.68, 0.74, 0.76), step_in: 80.0, slash_dur: 0.56, snd_vol: 0.88 },
    ComboStep { name: "Jatuh Bintang", unlock: 15, dmg: 5, cd: 0.58,
        reach: 96.0, sweep: 1.8, sign: 1.0, shape: 6,
        col: (0.62, 0.70, 0.82), step_in: 120.0, slash_dur: 0.48, snd_vol: 0.90 },
    ComboStep { name: "Sayap Fajar", unlock: 20, dmg: 6, cd: 0.56,
        reach: 100.0, sweep: 4.1, sign: 1.0, shape: 7,
        col: (0.82, 0.76, 0.66), step_in: 150.0, slash_dur: 0.52, snd_vol: 0.94 },
    ComboStep { name: "Mahkota Fajar", unlock: 25, dmg: 7, cd: 0.78,
        reach: 108.0, sweep: 4.4, sign: 1.0, shape: 0,
        col: (0.88, 0.74, 0.54), step_in: 165.0, slash_dur: 0.64, snd_vol: 1.0 },
];
// tier combo dari level: 0 basis .. 5 (Lv25+ = 9 langkah penuh).
pub(crate) fn combo_tier(level: i32) -> u8 {
    ((level.clamp(1, 30) / 5) as u8).min(5)
}
// jumlah langkah terbuka di level ini: 4-hit DS3/ER sejak Lv1 + 1 tiap 5 level
pub(crate) fn combo_steps(level: i32) -> u8 { (4 + combo_tier(level)).min(COMBO_STEPS_MAX) }
pub(crate) fn combo_step_data(step: u8) -> ComboStep {
    COMBO[(step.min(COMBO_STEPS_MAX - 1)) as usize]
}
pub(crate) fn combo_step_for(next: u8, combo_t: f32, level: i32) -> u8 {
    if combo_t > 0.0 { next.min(combo_steps(level) - 1) } else { 0 }
}
pub(crate) fn combo_damage(step: u8) -> i32 { combo_step_data(step).dmg }
pub(crate) fn combo_cooldown(step: u8) -> f32 { combo_step_data(step).cd }
pub(crate) fn combo_reach(step: u8) -> f32 { combo_step_data(step).reach }
// finisher = langkah terakhir yang terbuka di level ini
pub(crate) fn combo_is_finisher(step: u8, level: i32) -> bool {
    step >= combo_steps(level) - 1
}
// ambang dot hitbox dari lebar sweep tabel: busur visual dan
// hitbox satu sumber. Putaran Daun sweep 2pi = AoE penuh
// (dot > -1), Jatuh Bintang sweep 1,7 = sempit (dot > 0,66),
// basis 2,6 = dot > 0,27 (setara ambang lama 0,25).
pub(crate) fn combo_hit_dot(step: u8) -> f32 {
    let sweep = combo_step_data(step).sweep;
    // sweep penuh: ambang di bawah -1 supaya dot -1 persis
    // (musuh tepat di belakang) tetap kena
    if sweep >= 6.28 { -2.0 }
    else { (sweep / 2.0).cos() }
}
// kena tebasan combo: dalam reach + dalam busur sweep;
// menempel di pusat selalu kena (arah tak terdefinisi)
pub(crate) fn combo_hits(step: u8, dir: Vec2, to: Vec2) -> bool {
    let dist = to.length();
    dist < combo_reach(step)
        && (dist < 30.0
            || to.normalize_or_zero().dot(dir) > combo_hit_dot(step))
}
// ---- role pedang Souls: dua tangan + tusuk koridor ----
// transisi ganti pegangan (angka agent): 0,28 dtk terkunci
// aksi (tameng ke punggung / kembali ke tangan), damage
// +25% bulat (3->4, 5->6, 7->9), sweep ayunan x1,18 lebih
// lebar overhead, biaya stamina x1,35 (sword_stamina_cost),
// block tanpa stability tameng (block_drain2/block_stun).
pub(crate) const TWOHAND_TRANSITION: f32 = 0.28;
pub(crate) fn twohand_damage(base: i32) -> i32 {
    if base <= 0 { base } else { ((base * 5 + 2) / 4).max(base + 1) }
}
pub(crate) fn twohand_sweep(sweep: f32) -> f32 {
    (sweep * 1.18).min(std::f32::consts::TAU)
}
pub(crate) fn combo_hits2(step: u8, dir: Vec2, to: Vec2,
                          twohand: bool) -> bool {
    if !twohand { return combo_hits(step, dir, to); }
    let dist = to.length();
    let sweep = twohand_sweep(combo_step_data(step).sweep);
    let dot = if sweep >= 6.28 { -2.0 } else { (sweep / 2.0).cos() };
    dist < combo_reach(step)
        && (dist < 30.0 || to.normalize_or_zero().dot(dir) > dot)
}
// tusuk (Skill2/T pedang): koridor sempit panjang lawan busur
// lebar ayunan biasa -- reach 112, setengah lebar 16 unit,
// damage 4 (dua tangan 5), cooldown 0,62, pose 0,46 dtk,
// stamina 18 (x1,35 dua tangan). Tidak memajukan/memutus
// langkah combo: alat menyela di antara tebasan.
pub(crate) const THRUST_REACH: f32 = 112.0;
pub(crate) const THRUST_HALF_W: f32 = 16.0;
pub(crate) const THRUST_CD: f32 = 0.62;
pub(crate) const THRUST_DUR: f32 = 0.46;
pub(crate) fn thrust_damage(twohand: bool) -> i32 {
    if twohand { twohand_damage(4) } else { 4 }
}
// damage tusuk mendarat 60% pose (puncak ekstensi 62%):
// bilah + hitbox sinkron, bukan ancang 42%
pub(crate) const THRUST_HIT_FRAC: f32 = 0.60;
pub(crate) fn thrust_hits_variant(dir: Vec2, to: Vec2,
                                 v: u8) -> bool {
    let m = variant_mods(v);
    let d = dir.normalize_or_zero();
    let along = to.dot(d);
    let side = to.dot(vec2(-d.y, d.x)).abs();
    (0.0..=THRUST_REACH * m.reach).contains(&along)
        && side <= THRUST_HALF_W * m.sweep
}
pub(crate) fn thrust_hits(dir: Vec2, to: Vec2) -> bool {
    let d = dir.normalize_or_zero();
    if d == Vec2::ZERO { return false; }
    let along = to.dot(d);
    let perp = (to - d * along).length();
    // koridor murni: tanpa lingkaran samping/belakang dekat;
    // sudut koridor dibatasi lingkaran reach (ujung membulat)
    (0.0..=THRUST_REACH).contains(&along)
        && perp <= THRUST_HALF_W
        && to.length() <= THRUST_REACH
}
// cancel recovery pendek: sesudah 62% pose ayun, sisa
// recovery boleh dibatalkan ke shield/roll (sebelumnya
// komitmen penuh ancang+aksi). slash = sisa pose.
pub(crate) const RECOVERY_CANCEL_FRAC: f32 = 0.62;
pub(crate) fn recovery_cancel_ready(slash: f32, slash_dur: f32)
    -> bool {
    slash <= 0.0 || (slash_dur > 0.0
        && 1.0 - slash / slash_dur >= RECOVERY_CANCEL_FRAC)
}
// ---- tabel kunci komitmen bersama (satu sumber) ----
// melee pedang/tombak: ancang+aksi terkunci penuh, recovery
// sesudah 62% boleh cancel ke guard/roll. Parry whiff
// (startup+jendela aktif tanpa kena) mengunci aksi sampai
// jendela lewat; parry sukses parry_t=0 jadi counter bebas.
// Block-stun/guard-break/transisi dua tangan mengunci aksi
// yang sama di semua situs (parry/lompat/buff/Tas/ganti
// karakter), bukan daftar ad-hoc per tombol.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CommitLocks {
    pub(crate) melee: bool, // ancang/aksi melee (<62% pose)
    pub(crate) parry_whiff: bool,
    pub(crate) stun: bool, // block-stun / guard-break / transisi
}
impl CommitLocks {
    pub(crate) fn any(self) -> bool {
        self.melee || self.parry_whiff || self.stun
    }
    // guard hanya naik sesudah 62% recovery (cancel) atau
    // tanpa melee; tidak pernah di ancang/aksi
    pub(crate) fn block(self) -> bool { self.melee || self.stun }
    pub(crate) fn jump(self) -> bool { self.any() }
    pub(crate) fn parry(self) -> bool { self.melee || self.stun }
    pub(crate) fn buff(self) -> bool { self.any() }
    pub(crate) fn bag(self) -> bool { self.any() }
    pub(crate) fn char_switch(self) -> bool {
        self.melee || self.stun
    }
    pub(crate) fn attack(self) -> bool { self.any() }
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn commit_locks(weapon: usize, slash: f32,
        slash_dur: f32, parry_t: f32, block_stun_t: f32,
        guard_break_t: f32, twohand_t: f32) -> CommitLocks {
    CommitLocks {
        melee: weapon <= 1 && slash > 0.0
            && !recovery_cancel_ready(slash, slash_dur),
        parry_whiff: parry_t > 0.0,
        stun: block_stun_t > 0.0 || guard_break_t > 0.0
            || twohand_t > 0.0,
    }
}
// label chip HUD ringkas (muat panel sempit): nama pendek =
// kata terakhir nama langkah ("Bayu", "Fajar")
#[cfg(test)]
pub(crate) fn combo_chip_label(level: i32) -> String {
    weapon_combo_chip_label(0, level)
}
// label chip combo per senjata (0 pedang, 1 tombak,
// 2 panah, 3 sihir): jumlah
// langkah + unlock berikut; tabel dari sumber yang sama
// dengan hitbox/animasi senjata itu
pub(crate) fn weapon_combo_chip_label(weapon: usize, level: i32)
    -> String {
    let steps = combo_steps(level);
    let (name, unlock): (&str, i32) = match weapon {
        1 => { let st = SPEAR_COMBO[steps.min(COMBO_STEPS_MAX - 1)
                 as usize]; (st.name, st.unlock) }
        2 => { let st = BOW_COMBO[steps.min(COMBO_STEPS_MAX - 1)
                 as usize]; (st.name, st.unlock) }
        3 => { let st = MAGE_COMBO[steps.min(COMBO_STEPS_MAX - 1)
                 as usize]; (st.name, st.unlock) }
        _ => { let st = COMBO[steps.min(COMBO_STEPS_MAX - 1)
                 as usize]; (st.name, st.unlock) }
    };
    // langkah berikut = indeks steps (belum maks), maks = terakhir
    let (name, unlock) = if steps >= COMBO_STEPS_MAX {
        (name, unlock)
    } else {
        match weapon {
            1 => (SPEAR_COMBO[steps as usize].name,
                  SPEAR_COMBO[steps as usize].unlock),
            2 => (BOW_COMBO[steps as usize].name,
                  BOW_COMBO[steps as usize].unlock),
            3 => (MAGE_COMBO[steps as usize].name,
                  MAGE_COMBO[steps as usize].unlock),
            _ => (COMBO[steps as usize].name,
                  COMBO[steps as usize].unlock),
        }
    };
    let short = name.rsplit(' ').next().unwrap_or(name);
    if steps >= COMBO_STEPS_MAX {
        format!("Combo {} maks {}", steps, short)
    } else {
        format!("Combo {} - Lv{} {}", steps, unlock, short)
    }
}

// ---- animasi pedang+tameng ala Souls (prinsip user):
// anticipation/action/recovery dalam slash_dur/cooldown
// retune Souls (damage mendarat awal fase action),
// hanya kurva pose: ancang lambat terbaca (bahu/pinggul
// berputar, lutut menekuk), eksekusi cepat, pemulihan
// berkomitmen menyeimbangkan badan ke stance tameng.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SoulsPose {
    pub(crate) sweep: f32,   // progres busur ter-remap 0..1
    pub(crate) crouch: f32,  // turun pusat gravitasi (m)
    pub(crate) twist: f32,   // putar pinggul/bahu (rad, tanda ayun)
    pub(crate) step: f32,    // langkah kaki depan root-motion (m)
    pub(crate) shield_back: f32, // tameng counter-balance ke belakang (m)
    pub(crate) lean: f32,    // condong badan depan(+)/belakang(-)
    pub(crate) twohand: f32, // blend pegangan dua tangan 0..1
    pub(crate) thrust: f32,  // progres tusuk koridor 0..1 (-1 mati)
    pub(crate) broken: f32,  // guard break: tameng terlempar 0..1
}
pub(crate) fn smooth01(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x)
}
// atk 0..1 pose ayun. Fase: 0..0,35 anticipation (busur baru
// 12% -- telegraph), 0,35..0,65 action (12%->92% cepat),
// 0,65..1 recovery (92%->100% + overshoot settle).
pub(crate) fn souls_sword_pose(atk: f32, sign: f32) -> SoulsPose {
    if !atk.is_finite() || atk < 0.0 {
        // stance siaga: kuda-kuda rendah, tameng depan,
        // pedang sedikit belakang (asimetris)
        return SoulsPose { sweep: 0.0, crouch: 0.07,
            twist: -0.10 * sign, step: 0.0, shield_back: 0.0,
            lean: 0.04, twohand: 0.0, thrust: -1.0, broken: 0.0 };
    }
    let a = atk.clamp(0.0, 1.0);
    let sweep = if a < 0.35 {
        0.12 * smooth01(a / 0.35)
    } else if a < 0.65 {
        0.12 + 0.80 * smooth01((a - 0.35) / 0.30)
    } else {
        0.92 + 0.08 * smooth01((a - 0.65) / 0.35)
    };
    // ancang: crouch+twist memuncak akhir anticipation;
    // action: twist berbalik + langkah depan menjejak;
    // recovery: semua meluruh ke stance, tidak snap idle
    let anc = smooth01(a / 0.35) * (1.0 - smooth01((a - 0.35) / 0.30));
    let act = smooth01((a - 0.35) / 0.30)
        * (1.0 - smooth01((a - 0.65) / 0.35));
    let rec = smooth01((a - 0.65) / 0.35);
    SoulsPose {
        sweep,
        // ujung a=0 dan a=1 persis stance idle (tanpa pop)
        crouch: 0.07 + 0.09 * anc + 0.04 * act,
        twist: sign * (-0.10 - 0.32 * anc + 0.48 * act),
        step: 0.34 * smooth01((a - 0.30) / 0.35) * (1.0 - rec),
        shield_back: 0.42 * act,
        lean: 0.04 - 0.10 * anc + 0.22 * act,
        twohand: 0.0, thrust: -1.0, broken: 0.0,
    }
}

/// Pose combo 4-hit DS3 Greatsword (cleave -> cross-cut -> waist sweep -> heavy slam + heave).
pub(crate) fn souls_sword_combo_pose(atk: f32, step: u8) -> SoulsPose {
    let st = combo_step_data(step);
    if !atk.is_finite() || atk < 0.0 {
        return souls_sword_pose(-1.0, st.sign);
    }
    let a = atk.clamp(0.0, 1.0);
    let mut p = souls_sword_pose(a, st.sign);
    let env = smooth01(a / 0.16) * (1.0 - smooth01((a - 0.84) / 0.16));
    match step % 4 {
        0 => {
            p.crouch += if a < 0.25 { 0.08 } else { 0.04 } * env;
            p.step += 0.08 * env;
            p.lean += 0.06 * env;
        }
        1 => {
            p.twist *= 1.0 + 0.18 * env;
            p.crouch += 0.04 * env;
        }
        2 => {
            p.step += 0.10 * env;
            p.twist *= 1.0 + 0.32 * env;
            p.crouch += 0.10 * env;
        }
        _ => {
            if a < 0.34 {
                p.crouch = (p.crouch - 0.06 * env).max(0.0);
                p.lean -= 0.10 * env;
            } else if a < 0.68 {
                p.crouch += 0.16 * env;
                p.step += 0.22 * env;
                p.lean += 0.20 * env;
            } else {
                p.crouch += 0.06 * env;
                p.lean -= 0.04 * env;
            }
        }
    }
    p
}
// pose tusuk: ancang tarik bilah ke pinggang, lunge lurus
// sempit, pulih menarik kembali; dua tangan = kedua tangan
// di gagang, badan lebih condong + twist kecil.
pub(crate) fn souls_thrust_pose(atk: f32, twohand: f32) -> SoulsPose {
    let a = if atk.is_finite() { atk.clamp(0.0, 1.0) } else { 0.0 };
    let ext = if a < 0.35 { -0.35 * smooth01(a / 0.35) }
        else if a < 0.62 { -0.35 + 1.35 * smooth01((a - 0.35) / 0.27) }
        else { 1.0 - smooth01((a - 0.62) / 0.38) };
    // sweep tusuk bertanda: negatif = ancang tarik mundur
    SoulsPose { sweep: ext,
        crouch: 0.09 + 0.05 * (1.0 - ext.abs().min(1.0)),
        twist: -0.22 + 0.30 * ext.max(0.0),
        step: 0.42 * ext.max(0.0), shield_back: 0.30 * ext.max(0.0),
        lean: 0.02 + 0.30 * ext.max(0.0) - 0.08 * (-ext).max(0.0),
        twohand: twohand.clamp(0.0, 1.0), thrust: a, broken: 0.0 }
}
// pose guard break (frac = sisa/GUARD_BREAK_T): awal tameng
// terlempar terbuka + badan terpental belakang, akhir
// merangkak bangkit ke stance -- bukan diam kaku 1,4 dtk.
pub(crate) fn souls_guard_break_pose(frac: f32) -> SoulsPose {
    let f = if frac.is_finite() { frac.clamp(0.0, 1.0) } else { 0.0 };
    let open = smooth01((1.0 - f) / 0.18) * smooth01(f / 0.30);
    SoulsPose { sweep: 0.0, crouch: 0.07 + 0.17 * open,
        twist: 0.45 * open, step: -0.18 * open,
        shield_back: 0.85 * open, lean: 0.04 - 0.42 * open,
        twohand: 0.0, thrust: -1.0, broken: open }
}
// amplop pose tusuk: 0 di ujung (idle), 1 di tengah --
// tangan/bilah/badan blend masuk-keluar tanpa pop
pub(crate) fn thrust_envelope(atk: f32) -> f32 {
    if !atk.is_finite() { return 0.0; }
    let a = atk.clamp(0.0, 1.0);
    smooth01(a / 0.18) * (1.0 - smooth01((a - 0.82) / 0.18))
}
// blend dua pose Souls per field (t 0=a, 1=b)
pub(crate) fn souls_pose_blend(a: SoulsPose, b: SoulsPose,
                               t: f32) -> SoulsPose {
    let t = if t.is_finite() { t.clamp(0.0, 1.0) } else { 0.0 };
    let l = |x: f32, y: f32| x + (y - x) * t;
    SoulsPose { sweep: l(a.sweep, b.sweep),
        crouch: l(a.crouch, b.crouch), twist: l(a.twist, b.twist),
        step: l(a.step, b.step),
        shield_back: l(a.shield_back, b.shield_back),
        lean: l(a.lean, b.lean), twohand: l(a.twohand, b.twohand),
        thrust: if t <= 0.0 { a.thrust } else { b.thrust },
        broken: l(a.broken, b.broken) }
}
// stance block: lebih rendah dari idle, tameng depan penuh
pub(crate) fn souls_guard_pose() -> SoulsPose {
    SoulsPose { sweep: 0.0, crouch: 0.13, twist: -0.16,
        step: 0.10, shield_back: -0.06, lean: 0.10,
        twohand: 0.0, thrust: -1.0, broken: 0.0 }
}
// pose tombak Souls: sweep = ekstensi poros bertanda
// (-coil .. +thrust .. 0 retract), twist pinggul coil,
// step lunge kaki depan, shield_back negatif = tameng
// terkunci depan (shield-poke badan atas saja).
pub(crate) fn souls_spear_pose(atk: f32, step: u8,
                               twohand: f32, poke: bool)
    -> SoulsPose {
    let two = if twohand.is_finite() {
        twohand.clamp(0.0, 1.0) } else { 0.0 };
    if !atk.is_finite() || atk < 0.0 {
        // stance rendah menyamping: profil target kecil,
        // kaki depan siap spacing/backpedal
        return SoulsPose { sweep: 0.0, crouch: 0.11,
            twist: -0.34, step: 0.18, shield_back: -0.04,
            lean: 0.06, twohand: two, thrust: -1.0,
            broken: 0.0 };
    }
    let a = atk.clamp(0.0, 1.0);
    let partizan = two > 0.5 && spear_partizan(
        step, SPEAR_MODE_TWOHAND);
    let max_ext = if poke { 0.58 }
        else if partizan { 0.72 } else { 1.0 };
    let coil = if poke { -0.22 } else { -0.42 };
    let ext = if a < SPEAR_COIL_END {
        coil * smooth01(a / SPEAR_COIL_END)
    } else if a < SPEAR_THRUST_END {
        coil + (max_ext - coil)
            * smooth01((a - SPEAR_COIL_END)
                       / (SPEAR_THRUST_END - SPEAR_COIL_END))
    } else {
        // retract: awal tertahan (kaku) lalu pulih ke guard
        let r = (a - SPEAR_THRUST_END)
            / (1.0 - SPEAR_THRUST_END);
        max_ext * (1.0 - smooth01((r - 0.18) / 0.82))
    };
    let coil_k = smooth01(a / SPEAR_COIL_END)
        * (1.0 - smooth01((a - SPEAR_COIL_END)
                          / (SPEAR_THRUST_END - SPEAR_COIL_END)));
    let thrust_k = (ext / max_ext).clamp(0.0, 1.0);
    let sign = spear_step_data(step).sign;
    SoulsPose {
        sweep: ext,
        crouch: if poke { 0.15 - 0.03 * smooth01(
                (a - SPEAR_THRUST_END) / (1.0 - SPEAR_THRUST_END)) }
            else { 0.11 + 0.08 * coil_k + 0.03 * thrust_k },
        twist: if poke { -0.42 + 0.10 * thrust_k
                + 0.08 * smooth01((a - SPEAR_THRUST_END)
                                  / (1.0 - SPEAR_THRUST_END)) }
            else if partizan {
                // envelope coil masuk / retract pulih ke idle
                let env = smooth01(a / SPEAR_COIL_END)
                    * (1.0 - smooth01((a - SPEAR_THRUST_END)
                                      / (1.0 - SPEAR_THRUST_END)));
                let sweep_twist = sign * (-0.30 + 0.85
                    * smooth01((a - SPEAR_COIL_END) / 0.30));
                -0.34 + (sweep_twist + 0.34) * env
            } else { -0.34 - 0.30 * coil_k + 0.52 * thrust_k },
        step: if poke { 0.10 + 0.08 * smooth01(
                (a - SPEAR_THRUST_END) / (1.0 - SPEAR_THRUST_END)) }
            else { 0.18 - 0.08 * coil_k + 0.38 * thrust_k },
        shield_back: if poke { -0.08 } else { 0.0 },
        lean: if poke { 0.10 + 0.06 * thrust_k }
            else { 0.06 - 0.10 * coil_k + 0.24 * thrust_k },
        twohand: two, thrust: a, broken: 0.0,
    }
}
/// Elevasi poros tombak per langkah combo DS3 Partizan (poke / rising / 2H sweep / charge).
pub(crate) fn souls_spear_combo_lift(step: u8, atk: f32, ext: f32) -> f32 {
    if !atk.is_finite() || atk < 0.0 || !ext.is_finite() {
        return 0.02;
    }
    let a = atk.clamp(0.0, 1.0);
    match step % 4 {
        0 => 0.02,
        1 => -0.14 + 0.68 * ext.max(0.0),
        2 => 0.10 - 0.18 * smooth01(a),
        _ => if a < 0.34 { -0.18 * smooth01(a / 0.34) }
             else { -0.06 + 0.08 * ext.max(0.0) },
    }
}

pub(crate) fn souls_spear_guard_pose(twohand: f32) -> SoulsPose {
    let two = if twohand.is_finite() {
        twohand.clamp(0.0, 1.0) } else { 0.0 };
    SoulsPose { sweep: 0.0, crouch: 0.15, twist: -0.42,
        step: 0.14, shield_back: -0.08, lean: 0.10,
        twohand: two, thrust: -1.0, broken: 0.0 }
}
// partikel tombak: coil gather ke poros, thrust streak
// garis sempit, Partizan busur lebar, impact/wall spark.
// Rencana murni deterministik, cap preset sama pedang.
pub(crate) const SPEAR_FX_COIL: u8 = 0;
pub(crate) const SPEAR_FX_THRUST: u8 = 1;
pub(crate) const SPEAR_FX_IMPACT: u8 = 2;
pub(crate) const SPEAR_FX_WALL: u8 = 3;
#[allow(clippy::too_many_arguments)]
pub(crate) fn spear_fx_plan(phase: u8, center: Vec2, dir: Vec2,
        step: u8, mode: u8, quality: u8, coil_dur: f32)
    -> Vec<SwordFxParticle> {
    if phase > SPEAR_FX_WALL { return Vec::new(); }
    let step = step.min(COMBO_STEPS_MAX - 1);
    let st = spear_step_data(step);
    let dir = if dir.length_squared() > 0.001 {
        dir.normalize() } else { vec2(0.0, 1.0) };
    let side = vec2(-dir.y, dir.x);
    let base = if mode == SPEAR_MODE_POKE {
        (0.72, 0.88, 1.0)
    } else if mode == SPEAR_MODE_TWOHAND {
        (st.col.0 * 0.45 + 0.55, st.col.1 * 0.45 + 0.38,
         st.col.2 * 0.35 + 0.16)
    } else { st.col };
    let mut out = Vec::with_capacity(48);
    let push = |out: &mut Vec<SwordFxParticle>, pos, vel,
                    life, alpha, fx| out.push(SwordFxParticle {
        pos, vel, life, color: (base.0, base.1, base.2, alpha),
        fx });
    match phase {
        SPEAR_FX_COIL => {
            let n = sword_fx_count(13, quality);
            let dur = if coil_dur.is_finite() {
                coil_dur.clamp(0.08, 0.45) } else { 0.24 };
            let grip = center + dir * 34.0;
            for i in 0..n {
                let f = i as f32 / n as f32;
                let lane = (f - 0.5) * 64.0;
                let pos = center + dir * (86.0 - f * 28.0)
                    + side * lane + vec2(0.0, 10.0);
                push(&mut out, pos, (grip - pos) * (0.92 / dur)
                     + vec2(0.0, -22.0), dur, 0.55, FX_GATHER);
            }
        }
        SPEAR_FX_THRUST if spear_partizan(step, mode) => {
            let n = sword_fx_count(24, quality);
            for i in 0..n {
                let f = i as f32 / (n - 1).max(1) as f32;
                let a = dir.y.atan2(dir.x)
                    + st.sign * (f - 0.5) * 2.2;
                let radial = vec2(a.cos(), a.sin());
                let tangent = vec2(-radial.y, radial.x) * st.sign;
                push(&mut out,
                     center + radial * spear_reach(step, mode) * 0.78,
                     tangent * 230.0 + radial * 40.0
                         + vec2(0.0, -24.0),
                     0.30, 0.66, FX_TRAIL);
            }
            let sn = sword_fx_count(6, quality);
            for i in 0..sn {
                let f = i as f32 / (sn - 1).max(1) as f32;
                let a = dir.y.atan2(dir.x) + st.sign * (f - 0.5) * 2.2;
                let radial = vec2(a.cos(), a.sin());
                out.push(SwordFxParticle {
                    pos: center + radial * spear_reach(step, mode) * 0.72,
                    vel: radial * 90.0 + vec2(0.0, -130.0),
                    life: 0.44, color: (1.0, 0.62, 0.22, 0.84), fx: FX_SPARK,
                });
            }
        }
        SPEAR_FX_THRUST => {
            let reach = spear_reach(step, mode);
            let n = sword_fx_count(18, quality);
            for i in 0..n {
                let f = i as f32 / (n - 1).max(1) as f32;
                let lane = if i % 3 == 0 { 0.0 }
                    else if i % 3 == 1 { 8.0 } else { -8.0 };
                push(&mut out,
                     center + dir * (24.0 + f * (reach - 24.0))
                         + side * lane * f,
                     dir * (150.0 + f * 90.0)
                         + side * lane * 2.0 + vec2(0.0, -16.0),
                     0.20, if lane == 0.0 { 0.72 } else { 0.42 },
                     FX_TRAIL);
            }
            for i in 0..sword_fx_count(7, quality) {
                let sgn = if i % 2 == 0 { 1.0 } else { -1.0 };
                push(&mut out, center + dir * 42.0 + side * sgn * 12.0,
                     dir * 170.0 + side * sgn * 70.0
                         + vec2(0.0, -44.0),
                     0.30, 0.52, FX_SPARK);
            }
            let ring_n = sword_fx_count(8, quality);
            for i in 0..ring_n {
                let a = i as f32 * std::f32::consts::TAU / ring_n as f32;
                let r = vec2(a.cos(), a.sin());
                out.push(SwordFxParticle {
                    pos: center + dir * (reach * 0.82) + r * 9.0,
                    vel: r * 140.0 + dir * 55.0 + vec2(0.0, -28.0),
                    life: 0.28, color: (1.0, 0.78, 0.34, 0.80), fx: FX_SPARK,
                });
            }
        }
        SPEAR_FX_WALL => {
            for i in 0..sword_fx_count(14, quality) {
                let f = i as f32 / 13.0 - 0.5;
                push(&mut out, center + side * f * 18.0,
                     -dir * (90.0 + (i % 4) as f32 * 28.0)
                         + side * f * 190.0 + vec2(0.0, -96.0),
                     0.34, 0.85, FX_SPARK);
            }
        }
        _ => {
            let n = sword_fx_count(18, quality);
            for i in 0..n {
                let f = i as f32 / n as f32;
                let a = f * std::f32::consts::TAU
                    + (i % 5) as f32 * 0.13;
                let radial = vec2(a.cos(), a.sin());
                push(&mut out, center + radial * 7.0,
                     radial * (95.0 + (i % 6) as f32 * 17.0)
                         + dir * 55.0 + vec2(0.0, -102.0),
                     0.36, 0.68, FX_IMPACT);
            }
            let sn = sword_fx_count(6, quality);
            for i in 0..sn {
                let f = (i as f32 / (sn - 1).max(1) as f32 - 0.5) * 0.9;
                let spray = dir * 180.0 + side * f * 120.0 + vec2(0.0, -65.0);
                out.push(SwordFxParticle {
                    pos: center + dir * 8.0,
                    vel: spray,
                    life: 0.38, color: (1.0, 0.64, 0.24, 0.86), fx: FX_SPARK,
                });
            }
        }
    }
    out
}

/// Rencana partikel FX skill tombak Dragonslayer:
/// 0 = Terjang (Charge), 1 = Rage Warcry, 2 = Naga Petir / Counter Riposte Burst.
pub(crate) fn spear_skill_fx_plan(skill_idx: usize, center: Vec2, dir: Vec2,
                                  quality: u8) -> Vec<SwordFxParticle> {
    if !center.is_finite() || skill_idx > 2 { return Vec::new(); }
    let dir = if dir.is_finite() && dir.length_squared() > 0.001 {
        dir.normalize()
    } else { vec2(0.0, 1.0) };
    let side = vec2(-dir.y, dir.x);
    let mut out = Vec::with_capacity(36);
    match skill_idx {
        0 => {
            let n = sword_fx_count(14, quality);
            for i in 0..n {
                let f = i as f32 / (n - 1).max(1) as f32;
                let lane = if i % 3 == 0 { 0.0 }
                    else if i % 3 == 1 { 12.0 } else { -12.0 };
                let col = if lane == 0.0 { (1.0, 0.86, 0.42, 0.86) }
                    else { (1.0, 0.46, 0.24, 0.72) };
                out.push(SwordFxParticle {
                    pos: center + dir * (16.0 + f * 68.0) + side * lane,
                    vel: dir * (220.0 + f * 80.0) + vec2(0.0, -24.0),
                    life: 0.28, color: col, fx: FX_TRAIL,
                });
            }
            for i in 0..sword_fx_count(8, quality) {
                let sgn = if i % 2 == 0 { 1.0 } else { -1.0 };
                out.push(SwordFxParticle {
                    pos: center + dir * 32.0 + side * sgn * 16.0,
                    vel: dir * 185.0 + side * sgn * 115.0 + vec2(0.0, -52.0),
                    life: 0.36, color: (1.0, 0.72, 0.28, 0.85), fx: FX_SPARK,
                });
            }
            let dn = sword_fx_count(6, quality);
            for i in 0..dn {
                let f = (i as f32 / (dn - 1).max(1) as f32 - 0.5) * 34.0;
                out.push(SwordFxParticle {
                    pos: center + side * f + vec2(0.0, 12.0),
                    vel: -dir * 85.0 + side * f * 2.2 + vec2(0.0, -32.0),
                    life: 0.42, color: (0.85, 0.65, 0.45, 0.48), fx: FX_LEAF_DUST,
                });
            }
        }
        1 => {
            let n = sword_fx_count(16, quality);
            for i in 0..n {
                let a = i as f32 * std::f32::consts::TAU / n as f32;
                let r = vec2(a.cos(), a.sin());
                let col = if i % 2 == 0 { (1.0, 0.40, 0.22, 0.88) }
                    else { (1.0, 0.80, 0.34, 0.84) };
                out.push(SwordFxParticle {
                    pos: center + r * 18.0,
                    vel: r * 225.0 + vec2(0.0, -64.0),
                    life: 0.46, color: col, fx: FX_SPARK,
                });
            }
            let mn = sword_fx_count(8, quality);
            for i in 0..mn {
                let a = i as f32 * std::f32::consts::TAU / mn as f32 + 0.25;
                let r = vec2(a.cos(), a.sin());
                out.push(SwordFxParticle {
                    pos: center + r * 12.0,
                    vel: r * 95.0 + vec2(0.0, -145.0),
                    life: 0.48, color: (1.0, 0.68, 0.28, 0.78), fx: FX_IMPACT,
                });
            }
            for i in 0..mn {
                let a = i as f32 * std::f32::consts::TAU / mn as f32;
                let r = vec2(a.cos(), a.sin());
                out.push(SwordFxParticle {
                    pos: center + r * 16.0 + vec2(0.0, 12.0),
                    vel: r * 180.0 + vec2(0.0, -34.0),
                    life: 0.46, color: (0.90, 0.68, 0.44, 0.50), fx: FX_LEAF_DUST,
                });
            }
        }
        _ => {
            let n = sword_fx_count(16, quality);
            for i in 0..n {
                let a = i as f32 * std::f32::consts::TAU / n as f32;
                let r = vec2(a.cos(), a.sin());
                out.push(SwordFxParticle {
                    pos: center + r * 9.0,
                    vel: r * 195.0 + dir * 45.0 + vec2(0.0, -125.0),
                    life: 0.42, color: (1.0, 0.86, 0.34, 0.90), fx: FX_IMPACT,
                });
            }
            let sn = sword_fx_count(8, quality);
            for i in 0..sn {
                let a = i as f32 * std::f32::consts::TAU / sn as f32 + 0.2;
                let r = vec2(a.cos(), a.sin());
                out.push(SwordFxParticle {
                    pos: center + r * 10.0,
                    vel: r * 150.0 + vec2(0.0, -165.0),
                    life: 0.48, color: (1.0, 0.46, 0.16, 0.90), fx: FX_SPARK,
                });
            }
        }
    }
    out
}
// hitstop 2-5 frame @60fps: block biasa 2, block brute 3,
// pedang kena 3, finisher/counter 5. (Parry 0,14 lama =
// slow-mo tier besar, di luar tabel ini.)
pub(crate) fn souls_hitstop(kind: u8, brute: bool) -> f32 {
    match kind {
        0 => if brute { 3.0 / 60.0 } else { 2.0 / 60.0 }, // block
        1 => 3.0 / 60.0, // pedang kena
        _ => 5.0 / 60.0, // finisher/counter
    }
}
// ---- partikel pedang cinematic (game-feel + Codixel) ----
// Tiga fase mengikuti pose Souls: anticipation gather masuk ke
// bilah, action trail busur + spark/angin/daun/debu, impact
// burst radial. Rencana murni deterministik (tanpa RNG state):
// caller main.rs spawn ke ECS dengan cap preset. Alpha trail
// dibatasi dan radius busur di luar pusat target supaya lock-on
// TPS tidak tertutup efek.
pub(crate) const FX_GATHER: u8 = 3;
pub(crate) const FX_TRAIL: u8 = 4;
pub(crate) const FX_SPARK: u8 = 5;
pub(crate) const FX_LEAF_DUST: u8 = 6;
pub(crate) const FX_IMPACT: u8 = 7;
pub(crate) const SWORD_FX_ANTICIPATION: u8 = 0;
pub(crate) const SWORD_FX_ACTION: u8 = 1;
pub(crate) const SWORD_FX_IMPACT: u8 = 2;
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SwordFxParticle {
    pub(crate) pos: Vec2,
    pub(crate) vel: Vec2,
    pub(crate) life: f32,
    pub(crate) color: (f32, f32, f32, f32),
    pub(crate) fx: u8,
}
// cap partikel ECS visual per preset (angka agent): Rendah
// menjaga HP lemah, Tinggi memberi ruang finisher penuh.
pub(crate) fn sword_fx_cap(quality: u8) -> usize {
    match quality.min(2) { 0 => 72, 2 => 180, _ => 120 }
}
pub(crate) fn sword_fx_budget(existing: usize, quality: u8,
                              requested: usize) -> usize {
    requested.min(sword_fx_cap(quality).saturating_sub(existing))
}
// indeks stride merata: cap memotong rencana tanpa membuang
// separuh busur / satu jenis partikel (awal+akhir tetap ada).
pub(crate) fn sword_fx_stride(len: usize, budget: usize)
    -> Vec<usize> {
    if len == 0 || budget == 0 { return Vec::new(); }
    if budget >= len { return (0..len).collect(); }
    (0..budget).map(|i| i * len / budget).collect()
}
fn sword_fx_count(base: usize, quality: u8) -> usize {
    let scale = match quality.min(2) { 0 => 0.45, 2 => 1.0, _ => 0.75 };
    ((base as f32 * scale).ceil() as usize).max(2)
}
// micro trauma impact: normal terasa, finisher/dua tangan/
// counter lebih besar tetapi tetap di bawah hurt/boss.
pub(crate) fn sword_impact_trauma(finisher: bool, twohand: bool,
                                  thrust: bool, counter: bool) -> f32 {
    let mut t: f32 = if thrust { 0.10 } else { 0.08 };
    if twohand { t += 0.05; }
    if finisher { t += 0.10; }
    if counter { t += 0.07; }
    t.min(0.30)
}
// FOV kick sesaat (derajat): amplop sin naik-turun 0,22 dtk,
// tidak snap dan selalu kembali tepat 0.
pub(crate) const SWORD_FOV_KICK_T: f32 = 0.22;
pub(crate) fn sword_fov_offset(remaining: f32, degrees: f32) -> f32 {
    if !remaining.is_finite() || !degrees.is_finite()
        || remaining <= 0.0 { return 0.0; }
    let k = 1.0 - (remaining / SWORD_FOV_KICK_T).clamp(0.0, 1.0);
    degrees.clamp(0.0, 3.0) * (k * std::f32::consts::PI).sin()
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn sword_fx_plan(phase: u8, center: Vec2, dir: Vec2,
        step: u8, finisher: bool, twohand: bool, thrust: bool,
        quality: u8, anticipation_dur: f32)
    -> Vec<SwordFxParticle> {
    if phase > SWORD_FX_IMPACT { return Vec::new(); }
    let step = step.min(COMBO_STEPS_MAX - 1);
    let st = combo_step_data(step);
    let dir = if dir.length_squared() > 0.001 {
        dir.normalize() } else { vec2(0.0, 1.0) };
    let side = vec2(-dir.y, dir.x);
    // warna combo Souls: finisher membara emas-bara Cinder, dua tangan
    // aksen abyssal-emas, tusuk kilau gletser-biru.
    let base = if thrust { (0.68, 0.94, 1.0) }
        else if finisher {
            (st.col.0 * 0.25 + 0.98, st.col.1 * 0.38 + 0.44,
             st.col.2 * 0.20 + 0.08)
        } else if twohand {
            (st.col.0 * 0.55 + 0.45, st.col.1 * 0.48 + 0.38,
             st.col.2 * 0.50 + 0.28)
        } else { st.col };
    let mut out = Vec::with_capacity(64);
    let push = |out: &mut Vec<SwordFxParticle>, pos, vel, life,
                alpha, fx| out.push(SwordFxParticle {
        pos, vel, life, color: (base.0, base.1, base.2, alpha), fx });
    match phase {
        SWORD_FX_ANTICIPATION => {
            // gather: cincin luar menyempit ke titik bilah depan,
            // bukan ke wajah/target; daun/debu kaki ikut tersedot.
            let n = sword_fx_count(if finisher || twohand { 18 }
                                   else { 13 }, quality);
            let blade = center + dir * if thrust { 70.0 }
                else { st.reach * 0.42 };
            for i in 0..n {
                let f = i as f32 / n as f32;
                let sweep = if thrust { 0.55 }
                    else { st.sweep.min(3.4) };
                let a = dir.y.atan2(dir.x) + st.sign
                    * (f - 0.5) * sweep;
                let reach = if thrust { 112.0 } else { st.reach };
                let r = reach * (0.62 + 0.28 * ((i * 37 % 10)
                    as f32 / 9.0));
                let pos = center + vec2(a.cos(), a.sin()) * r;
                let dur = if anticipation_dur.is_finite() {
                    anticipation_dur.clamp(0.08, 0.40)
                } else { 0.20 };
                push(&mut out, pos, (blade - pos) * (0.96 / dur)
                     + vec2(0.0, -26.0), dur, 0.62, FX_GATHER);
            }
            let m = sword_fx_count(7, quality);
            for i in 0..m {
                let f = if m > 1 { i as f32 / (m - 1) as f32 }
                        else { 0.5 };
                let pos = center + side * (f - 0.5) * 54.0
                    + dir * (8.0 + f * 18.0) + vec2(0.0, 12.0);
                push(&mut out, pos, -side * (f - 0.5) * 55.0
                     + dir * 24.0 + vec2(0.0, -34.0),
                     0.30, 0.42, FX_LEAF_DUST);
            }
        }
        SWORD_FX_ACTION if thrust => {
            // tusuk: garis inti sempit + dua sayap angin V,
            // koridor tengah tidak dipenuhi kubus besar.
            let n = sword_fx_count(if twohand { 20 } else { 16 },
                                   quality);
            for i in 0..n {
                let f = i as f32 / (n - 1).max(1) as f32;
                let lane = if i % 3 == 0 { 0.0 }
                    else if i % 3 == 1 { 7.0 } else { -7.0 };
                let pos = center + dir * (20.0 + f * 58.0)
                    + side * lane * f;
                push(&mut out, pos, dir * (105.0 + f * 45.0)
                     + side * lane * 2.2 + vec2(0.0, -18.0),
                     0.18, if lane == 0.0 { 0.72 } else { 0.42 },
                     FX_TRAIL);
            }
            for i in 0..sword_fx_count(6, quality) {
                let sgn = if i % 2 == 0 { 1.0 } else { -1.0 };
                push(&mut out, center + dir * 34.0 + side * sgn * 10.0,
                     dir * 120.0 + side * sgn * 85.0
                     + vec2(0.0, -42.0), 0.30, 0.55, FX_SPARK);
            }
            let ring_n = sword_fx_count(8, quality);
            for i in 0..ring_n {
                let a = i as f32 * std::f32::consts::TAU / ring_n as f32;
                let r = vec2(a.cos(), a.sin());
                push(&mut out, center + dir * 86.0 + r * 9.0,
                     r * 135.0 + dir * 40.0 + vec2(0.0, -24.0),
                     0.26, 0.78, FX_SPARK);
            }
        }
        SWORD_FX_ACTION => {
            // trail busur dua lapis (dua tangan/finisher): titik
            // mengikuti sweep/sign tabel, vel tangensial arah ayun.
            let layers = if twohand || finisher { 2 } else { 1 };
            let n = sword_fx_count(18 + step as usize * 2
                + if finisher { 8 } else { 0 }, quality);
            for layer in 0..layers {
                for i in 0..n {
                    let f = i as f32 / (n - 1).max(1) as f32;
                    let a = dir.y.atan2(dir.x) + st.sign
                        * (f - 0.5) * st.sweep;
                    let radial = vec2(a.cos(), a.sin());
                    let tangent = vec2(-radial.y, radial.x) * st.sign;
                    let r = st.reach * (0.66 + 0.26 * f
                        - layer as f32 * 0.13);
                    push(&mut out, center + radial * r,
                         tangent * (190.0 + f * 130.0)
                         + radial * 34.0 + vec2(0.0, -22.0),
                         0.30 - layer as f32 * 0.05,
                         if layer == 0 { 0.72 } else { 0.42 },
                         FX_TRAIL);
                }
            }
            for i in 0..sword_fx_count(8, quality) {
                let f = i as f32 / 7.0;
                let a = dir.y.atan2(dir.x) + st.sign
                    * (f - 0.5) * st.sweep;
                let radial = vec2(a.cos(), a.sin());
                push(&mut out, center + radial * st.reach * 0.82,
                     radial * 105.0 + vec2(0.0, -88.0),
                     0.34, 0.82, FX_SPARK);
            }
            // angin menyapu daun/debu di tanah sepanjang busur.
            for i in 0..sword_fx_count(10, quality) {
                let f = i as f32 / 9.0;
                let a = dir.y.atan2(dir.x) + st.sign
                    * (f - 0.5) * st.sweep.min(3.6);
                let radial = vec2(a.cos(), a.sin());
                let tangent = vec2(-radial.y, radial.x) * st.sign;
                push(&mut out, center + radial * st.reach * 0.58
                     + vec2(0.0, 13.0),
                     tangent * 125.0 + radial * 28.0
                     + vec2(0.0, -46.0), 0.42, 0.40, FX_LEAF_DUST);
            }
            if finisher || twohand {
                let en = sword_fx_count(6, quality);
                for i in 0..en {
                    let f = i as f32 / (en - 1).max(1) as f32;
                    let a = dir.y.atan2(dir.x) + st.sign
                        * (f - 0.5) * st.sweep;
                    let radial = vec2(a.cos(), a.sin());
                    let ec = if finisher { (1.0, 0.58, 0.18, 0.85) }
                        else { (base.0, base.1, base.2, 0.78) };
                    out.push(SwordFxParticle {
                        pos: center + radial * st.reach * 0.74,
                        vel: radial * 55.0 + vec2(0.0, -135.0),
                        life: 0.48, color: ec, fx: FX_SPARK,
                    });
                }
            }
        }
        _ => { // impact di titik kena
            let n = sword_fx_count(if finisher { 24 }
                else if twohand || thrust { 18 } else { 14 }, quality);
            for i in 0..n {
                let f = i as f32 / n as f32;
                let a = f * std::f32::consts::TAU
                    + (i % 5) as f32 * 0.11;
                let radial = vec2(a.cos(), a.sin());
                let speed = 95.0 + (i * 29 % 7) as f32 * 18.0;
                push(&mut out, center + radial * 7.0,
                     radial * speed + dir * 42.0
                     + vec2(0.0, -105.0), 0.36, 0.68, FX_IMPACT);
            }
            for i in 0..sword_fx_count(8, quality) {
                let f = i as f32 / 7.0;
                let pos = center + side * (f - 0.5) * 46.0
                    + vec2(0.0, 13.0);
                push(&mut out, pos, side * (f - 0.5) * 120.0
                     + dir * 36.0 + vec2(0.0, -38.0),
                     0.44, 0.42, FX_LEAF_DUST);
            }
            if finisher || twohand {
                let sn = sword_fx_count(if finisher { 8 } else { 5 }, quality);
                for i in 0..sn {
                    let a = i as f32 * std::f32::consts::TAU / sn as f32;
                    let radial = vec2(a.cos(), a.sin());
                    out.push(SwordFxParticle {
                        pos: center + radial * 9.0,
                        vel: radial * 145.0 + vec2(0.0, -145.0),
                        life: 0.45,
                        color: if finisher { (1.0, 0.56, 0.18, 0.86) }
                            else { (base.0, base.1, base.2, 0.78) },
                        fx: FX_SPARK,
                    });
                }
            }
        }
    }
    out
}

/// Rencana partikel FX skill pedang Souls:
/// 0 = Tameng (Perseverance), 1 = Anti-Sihir (Darkmoon Vow), 2 = Parry Riposte Burst.
pub(crate) fn sword_skill_fx_plan(skill_idx: usize, center: Vec2, quality: u8)
    -> Vec<SwordFxParticle> {
    if !center.is_finite() || skill_idx > 2 { return Vec::new(); }
    let mut out = Vec::with_capacity(32);
    let n = sword_fx_count(16, quality);
    let m = sword_fx_count(8, quality);
    match skill_idx {
        0 => {
            for i in 0..n {
                let a = i as f32 * std::f32::consts::TAU / n as f32;
                let r = vec2(a.cos(), a.sin());
                let col = if i % 2 == 0 { (0.42, 0.92, 1.0, 0.86) }
                    else { (1.0, 0.80, 0.34, 0.82) };
                out.push(SwordFxParticle {
                    pos: center + r * 18.0,
                    vel: r * 210.0 + vec2(0.0, -52.0),
                    life: 0.42, color: col, fx: FX_SPARK,
                });
            }
            for i in 0..m {
                let a = i as f32 * std::f32::consts::TAU / m as f32;
                let r = vec2(a.cos(), a.sin());
                out.push(SwordFxParticle {
                    pos: center + r * 14.0 + vec2(0.0, 12.0),
                    vel: r * 165.0 + vec2(0.0, -34.0),
                    life: 0.46, color: (0.76, 0.90, 0.95, 0.48), fx: FX_LEAF_DUST,
                });
            }
        }
        1 => {
            for i in 0..n {
                let a = i as f32 * std::f32::consts::TAU / n as f32;
                let r = vec2(a.cos(), a.sin());
                let tang = vec2(-r.y, r.x);
                out.push(SwordFxParticle {
                    pos: center + r * 20.0,
                    vel: tang * 145.0 + r * 95.0 + vec2(0.0, -68.0),
                    life: 0.48, color: (0.76, 0.56, 1.0, 0.84), fx: FX_SPARK,
                });
            }
            for i in 0..m {
                let a = i as f32 * std::f32::consts::TAU / m as f32 + 0.3;
                let r = vec2(a.cos(), a.sin());
                out.push(SwordFxParticle {
                    pos: center + r * 12.0,
                    vel: r * 70.0 + vec2(0.0, -135.0),
                    life: 0.50, color: (0.88, 0.78, 1.0, 0.72), fx: FX_IMPACT,
                });
            }
        }
        _ => {
            for i in 0..n {
                let a = i as f32 * std::f32::consts::TAU / n as f32;
                let r = vec2(a.cos(), a.sin());
                out.push(SwordFxParticle {
                    pos: center + r * 8.0,
                    vel: r * 185.0 + vec2(0.0, -125.0),
                    life: 0.42, color: (1.0, 0.78, 0.25, 0.88), fx: FX_IMPACT,
                });
            }
            for i in 0..m {
                let a = i as f32 * std::f32::consts::TAU / m as f32 + 0.2;
                let r = vec2(a.cos(), a.sin());
                out.push(SwordFxParticle {
                    pos: center + r * 10.0,
                    vel: r * 140.0 + vec2(0.0, -160.0),
                    life: 0.48, color: (1.0, 0.45, 0.14, 0.90), fx: FX_SPARK,
                });
            }
        }
    }
    out
}


// ---- varian arah semua senjata (cinematic variatif) ----
// Input relatif hadap karakter/lock memilih moveset: maju
// lunge, mundur spacing, strafe busur samping, roll quick,
// udara jatuh. Damage tidak berubah (hierarki DPS utuh);
// yang beda reach/sweep/step/cooldown/stamina/FX/pose.
pub(crate) const VAR_NEUTRAL: u8 = 0;
pub(crate) const VAR_FORWARD: u8 = 1;
pub(crate) const VAR_BACK: u8 = 2;
pub(crate) const VAR_LEFT: u8 = 3;
pub(crate) const VAR_RIGHT: u8 = 4;
pub(crate) const VAR_ROLL: u8 = 5;
pub(crate) const VAR_AIR: u8 = 6;
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct VariantMods {
    pub(crate) reach: f32, pub(crate) sweep: f32,
    pub(crate) step: f32, pub(crate) side_step: f32,
    pub(crate) cd: f32, pub(crate) stamina: f32,
    pub(crate) speed: f32, pub(crate) trauma: f32,
    pub(crate) fov: f32,
}
pub(crate) fn directional_variant(input: Vec2, facing: Vec2,
        rolling: bool, airborne: bool) -> u8 {
    if rolling { return VAR_ROLL; }
    if airborne { return VAR_AIR; }
    if !input.x.is_finite() || !input.y.is_finite()
        || input.length() < 0.35 { return VAR_NEUTRAL; }
    let f = facing.normalize_or_zero();
    if f == Vec2::ZERO { return VAR_NEUTRAL; }
    let i = input.normalize();
    let dot = i.dot(f);
    if dot > 0.55 { VAR_FORWARD }
    else if dot < -0.55 { VAR_BACK }
    else if i.dot(vec2(-f.y, f.x)) < 0.0 { VAR_LEFT }
    else { VAR_RIGHT }
}
pub(crate) fn variant_mods(v: u8) -> VariantMods {
    match v {
        VAR_FORWARD => VariantMods { reach: 1.15, sweep: 0.92,
            step: 1.45, side_step: 0.0, cd: 1.05,
            stamina: 2.0, speed: 1.08, trauma: 0.04, fov: 0.5 },
        VAR_BACK => VariantMods { reach: 0.90, sweep: 1.10,
            step: -0.85, side_step: 0.0, cd: 0.92,
            stamina: 1.0, speed: 0.96, trauma: 0.0, fov: 0.2 },
        VAR_LEFT => VariantMods { reach: 1.0, sweep: 1.22,
            step: 0.35, side_step: -1.0, cd: 0.97,
            stamina: 1.0, speed: 1.0, trauma: 0.02, fov: 0.3 },
        VAR_RIGHT => VariantMods { reach: 1.0, sweep: 1.22,
            step: 0.35, side_step: 1.0, cd: 0.97,
            stamina: 1.0, speed: 1.0, trauma: 0.02, fov: 0.3 },
        VAR_ROLL => VariantMods { reach: 0.95, sweep: 1.08,
            step: 0.70, side_step: 0.0, cd: 0.85,
            stamina: 4.0, speed: 1.05, trauma: 0.03, fov: 0.6 },
        VAR_AIR => VariantMods { reach: 1.05, sweep: 1.15,
            step: 0.55, side_step: 0.0, cd: 1.08,
            stamina: 3.0, speed: 1.0, trauma: 0.06, fov: 0.8 },
        _ => VariantMods { reach: 1.0, sweep: 1.0, step: 1.0,
            side_step: 0.0, cd: 1.0, stamina: 0.0,
            speed: 1.0, trauma: 0.0, fov: 0.0 },
    }
}
pub(crate) fn variant_name(weapon: usize, v: u8) -> &'static str {
    match (weapon.min(3), v) {
        (_, VAR_NEUTRAL) => "Netral",
        (0, VAR_FORWARD) => "Lunge Bayu", (0, VAR_BACK) => "Tebasan Mundur",
        (0, VAR_LEFT) => "Bulan Kiri", (0, VAR_RIGHT) => "Bulan Kanan",
        (0, VAR_ROLL) => "Rolling Slash", (0, VAR_AIR) => "Jatuh Langit",
        (1, VAR_FORWARD) => "Tusuk Maju", (1, VAR_BACK) => "Tusuk Jarak",
        (1, VAR_LEFT) => "Sapu Kiri", (1, VAR_RIGHT) => "Sapu Kanan",
        (1, VAR_ROLL) => "Rolling Thrust", (1, VAR_AIR) => "Tusuk Jatuh",
        (2, VAR_FORWARD) => "Panah Maju", (2, VAR_BACK) => "Panah Mundur",
        (2, VAR_LEFT) => "Panah Strafe Kiri",
        (2, VAR_RIGHT) => "Panah Strafe Kanan",
        (2, VAR_ROLL) => "Rolling Shot", (2, VAR_AIR) => "Panah Udara",
        (3, VAR_FORWARD) => "Cast Maju", (3, VAR_BACK) => "Cast Mundur",
        (3, VAR_LEFT) => "Cast Strafe Kiri",
        (3, VAR_RIGHT) => "Cast Strafe Kanan",
        (3, VAR_ROLL) => "Rolling Cast", (3, VAR_AIR) => "Cast Udara",
        _ => "Netral",
    }
}
pub(crate) fn variant_hint(_v: u8) -> &'static str {
    "Gerak + Serang = gaya beda"
}
// hitbox varian pedang: reach/sweep dari modifier yang sama
// dengan FX/step, bukan angka visual terpisah.
pub(crate) fn combo_hits_variant(step: u8, dir: Vec2, to: Vec2,
        twohand: bool, v: u8) -> bool {
    let m = variant_mods(v);
    let st = combo_step_data(step);
    let sweep = (st.sweep * m.sweep
        * if twohand { 1.18 } else { 1.0 })
        .min(std::f32::consts::TAU);
    let dot = if sweep >= 6.28 { -2.0 } else { (sweep / 2.0).cos() };
    let dist = to.length();
    dist < st.reach * m.reach
        && (dist < 30.0 || to.normalize_or_zero().dot(dir) > dot)
}
pub(crate) fn spear_hits_variant(step: u8, mode: u8, from: Vec2,
        dir: Vec2, target: Vec2, v: u8) -> bool {
    let m = variant_mods(v);
    let st = spear_step_data(step);
    let to = target - from;
    if to.length() < 30.0 { return true; }
    let reach = spear_reach(step, mode) * m.reach;
    if st.shape == 5 && mode != SPEAR_MODE_POKE {
        return to.length() < reach;
    }
    let along = to.dot(dir);
    (0.0..=reach).contains(&along)
        && (to - dir * along).length()
            < spear_sweep_width(step, mode) * m.sweep
}
// FX cinematic varian semua senjata: bentuk mengikuti arah
// (streak maju, crescent mundur, arc strafe, spiral roll,
// hujan spark udara), cap preset sama pedang, alpha aman TPS.
pub(crate) fn variant_fx_plan(weapon: usize, v: u8, center: Vec2,
        dir: Vec2, quality: u8) -> Vec<SwordFxParticle> {
    if v == VAR_NEUTRAL { return Vec::new(); }
    let dir = if dir.length_squared() > 0.001 {
        dir.normalize() } else { vec2(0.0, 1.0) };
    let side = vec2(-dir.y, dir.x);
    let base = match weapon.min(3) {
        0 => (0.65, 0.90, 1.0), 1 => (1.0, 0.72, 0.38),
        2 => (0.55, 0.95, 0.75), _ => (0.78, 0.62, 1.0),
    };
    let n = sword_fx_count(22, quality);
    let mut out = Vec::with_capacity(n + 8);
    for i in 0..n {
        let f = i as f32 / (n - 1).max(1) as f32;
        let (pos, vel, fx) = match v {
            VAR_FORWARD => (center + dir * (24.0 + f * 92.0)
                + side * ((i % 5) as f32 - 2.0) * 7.0 * f,
                dir * (210.0 + f * 120.0) + vec2(0.0, -24.0),
                FX_TRAIL),
            VAR_BACK => {
                let a = dir.y.atan2(dir.x) + std::f32::consts::PI
                    + (f - 0.5) * 2.2;
                let r = vec2(a.cos(), a.sin());
                (center + r * 58.0, r * 120.0 + vec2(0.0, -36.0),
                 FX_TRAIL)
            }
            VAR_LEFT | VAR_RIGHT => {
                let sgn = if v == VAR_LEFT { -1.0 } else { 1.0 };
                let a = dir.y.atan2(dir.x)
                    + sgn * (0.25 + f * 1.65);
                let r = vec2(a.cos(), a.sin());
                (center + r * (52.0 + f * 34.0),
                 vec2(-r.y, r.x) * sgn * 220.0
                     + vec2(0.0, -28.0), FX_TRAIL)
            }
            VAR_ROLL => {
                let a = f * std::f32::consts::TAU * 1.5;
                let r = vec2(a.cos(), a.sin());
                (center + r * (30.0 + f * 42.0),
                 vec2(-r.y, r.x) * 240.0 + dir * 70.0
                     + vec2(0.0, -30.0), FX_SPARK)
            }
            _ => (center + dir * (18.0 + f * 76.0)
                + side * ((i % 7) as f32 - 3.0) * 13.0
                + vec2(0.0, -46.0 - f * 30.0),
                dir * 90.0 + vec2(0.0, 150.0), FX_SPARK),
        };
        out.push(SwordFxParticle { pos, vel, life: 0.34,
            color: (base.0, base.1, base.2,
                    if i % 3 == 0 { 0.72 } else { 0.46 }), fx });
    }
    for i in 0..sword_fx_count(8, quality) {
        let f = i as f32 / 7.0;
        out.push(SwordFxParticle {
            pos: center + side * (f - 0.5) * 64.0
                + vec2(0.0, 13.0),
            vel: side * (f - 0.5) * 130.0
                - dir * if v == VAR_BACK { 70.0 } else { -35.0 }
                + vec2(0.0, -44.0),
            life: 0.42, color: (base.0, base.1, base.2, 0.38),
            fx: FX_LEAF_DUST });
    }
    out
}
// visual tier upgrade senjata sementara diratakan ke basis Dark Souls (progres upgrade stat tetap).
pub(crate) fn weapon_tier_glow(_tier: i32) -> f32 {
    1.0
}
pub(crate) fn weapon_tier_gems(_tier: i32) -> usize {
    0
}

// recoil block: bahu/punggung melengkung menyerap + kaki
// geser mundur; brute dua kali lipat, meluruh halus.
pub(crate) fn souls_recoil(hurt_t: f32, brute: bool) -> f32 {
    if !hurt_t.is_finite() || hurt_t <= 0.0 { return 0.0; }
    (hurt_t / 0.22).clamp(0.0, 1.0) * if brute { 1.0 } else { 0.55 }
}
// IK kaki dua segmen: lutut di depan garis pinggul->kaki,
// kaki menapak target (lereng/tangga). Kembali titik lutut;
// panjang paha+betis dijaga, target jauh di-clamp jangkauan.
pub(crate) fn knee_ik(hip: (f32, f32), foot: (f32, f32),
                       thigh: f32, shin: f32) -> (f32, f32) {
    let (dx, dy) = (foot.0 - hip.0, foot.1 - hip.1);
    let raw = (dx * dx + dy * dy).sqrt().max(0.001);
    let dist = raw.min((thigh + shin) * 0.999);
    let a = ((thigh * thigh - shin * shin + dist * dist)
        / (2.0 * dist)).clamp(-thigh, thigh);
    let h = (thigh * thigh - a * a).max(0.0).sqrt();
    let (ux, uy) = (dx / raw, dy / raw);
    // lutut ke depan (+x lokal = arah hadap bidang sagital)
    let (px, py) = (-uy, ux);
    let s = if px >= 0.0 { 1.0 } else { -1.0 };
    (hip.0 + ux * a + px * h * s, hip.1 + uy * a + py * h * s)
}

// target lean belokan dari laju sudut (rad/dtk), bukan
// delta per frame: hasil sama di FPS berapa pun untuk
// kecepatan belok yang sama. Jenuh di ~3 rad/dtk.
pub(crate) fn turn_lean_target(prev: Vec2, dir: Vec2,
                               dt: f32) -> f32 {
    if !dt.is_finite() || dt <= 0.0 { return 0.0; }
    let cross = (prev.x * dir.y - prev.y * dir.x)
        .clamp(-1.0, 1.0);
    (cross.asin() / dt / 3.0).clamp(-1.0, 1.0)
}
// ---- lokomosi prosedural out-of-box (animasi gerakan) ----
// Satu kurva murni untuk pemimpin + pendamping (+ NPC jalan):
// pinggul berayun/yaw, dada counter-yaw, kepala menstabilkan,
// lean ikut arah gerak vs hadap (maju/strafe/backpedal) +
// belokan, napas idle, antisipasi lompat + settle mendarat,
// ayun kain/rambut sekunder tertinggal fase. Semua sin/cos
// terbatas + kontinu: tidak ada pop antar frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LocoPose {
    pub(crate) bob: f32,       // naik-turun pusat massa (m)
    pub(crate) sway: f32,      // geser pinggul menyamping (m)
    pub(crate) hip_yaw: f32,   // putar pinggul (rad)
    pub(crate) chest_yaw: f32, // counter-rotation dada
    pub(crate) head_yaw: f32,  // kepala menstabilkan pandangan
    pub(crate) lean: f32,      // condong depan(+)/belakang(-)
    pub(crate) lean_side: f32, // condong menyamping (strafe/belok)
    pub(crate) crouch: f32,    // jongkok antisipasi/settle (m)
    pub(crate) arm_amp: f32,   // amplitudo ayun lengan bebas
    pub(crate) elbow: f32,     // tekuk siku dasar (rad-ish 0..1)
    pub(crate) cloth: f32,     // ayun kain/obi tertinggal fase
    pub(crate) hair: f32,      // ayun rambut/pita tertinggal fase
    pub(crate) foot_lift: f32, // angkat kaki fase ayun (m)
}
// walk fase langkah, speed 0..1, dot/side gerak vs hadap,
// air 0..1 (naik = antisipasi, turun = siap mendarat),
// land 0..1 settle, turn -1..1 laju belok bertanda.
#[allow(clippy::too_many_arguments)]
pub(crate) fn loco_pose(walk: f32, speed: f32, dot: f32,
                        side: f32, time: f32, moving: bool,
                        air: f32, land: f32, turn: f32)
    -> LocoPose {
    let sp = if speed.is_finite() { speed.clamp(0.0, 1.0) } else { 0.0 };
    let dot = if dot.is_finite() { dot.clamp(-1.0, 1.0) } else { 1.0 };
    let side = if side.is_finite() { side.clamp(-1.0, 1.0) } else { 0.0 };
    let air = if air.is_finite() { air.clamp(0.0, 1.0) } else { 0.0 };
    let land = if land.is_finite() { land.clamp(0.0, 1.0) } else { 0.0 };
    let turn = if turn.is_finite() { turn.clamp(-1.0, 1.0) } else { 0.0 };
    let w = if walk.is_finite() { walk } else { 0.0 };
    let t = if time.is_finite() { time } else { 0.0 };
    // amplitudo memudar ikut kecepatan (smooth), bukan
    // lompat 0 -> 0,35 saat moving menyala di kecepatan rendah
    let amp = smooth01(sp);
    // bob dua kali per siklus langkah; idle = napas pelan
    let bob = if moving {
        (w * 2.0).sin().abs() * 0.055 * amp - 0.02 * amp
    } else { (t * 2.4).sin() * 0.018 + 0.018 };
    // settle mendarat: crouch memuncak lalu meluruh (land
    // 1->0), antisipasi udara: badan memanjang naik
    let settle = (land * std::f32::consts::PI).sin() * 0.13;
    LocoPose {
        bob: bob - settle * 0.6 + air * 0.03,
        sway: w.sin() * 0.045 * amp + side * 0.03 * amp,
        hip_yaw: w.sin() * 0.16 * amp * dot,
        chest_yaw: -w.sin() * 0.13 * amp * dot
            + side * 0.10 * amp,
        head_yaw: w.sin() * 0.05 * amp * dot - side * 0.06 * amp,
        lean: (0.14 * sp * dot + air * 0.18) * if moving || air > 0.0 { 1.0 } else { 0.0 }
            + settle * 0.8,
        lean_side: side * 0.16 * amp + turn * 0.22,
        crouch: settle + if moving { 0.02 * amp } else { 0.0 },
        arm_amp: amp,
        elbow: 0.35 + 0.35 * sp + air * 0.3,
        // sekunder tertinggal ~0,6 rad fase dari pinggul
        cloth: (w - 0.6).sin() * 0.10 * amp
            + (t * 1.7).sin() * 0.02 + turn * 0.12,
        hair: (w - 0.9).sin() * 0.08 * amp
            + (t * 2.1).sin() * 0.015 - turn * 0.10,
        foot_lift: 0.10 * amp,
    }
}
// angkat kaki per fase: hanya kaki ayun yang terangkat,
// kaki tumpu tetap menapak (footwork, bukan melayang dua kaki)
pub(crate) fn foot_lift_at(walk: f32, sgn: f32, amp: f32) -> f32 {
    let ph = if sgn > 0.0 { walk } else { walk + std::f32::consts::PI };
    // jendela ayun = setengah siklus saat kaki bergerak maju
    (ph.cos().max(0.0)).powf(1.5) * amp.max(0.0)
}

// ---- dua skill pedang (spek user): Tameng + Anti-Sihir.
// Keduanya buff pemain saja (pendamping tidak punya HP sendiri,
// NPC tidak ikut): aktif 10 dtk, cooldown 25 dtk sejak cast
// (bukan sejak buff habis), independen satu sama lain. Hanya
// bisa cast saat pedang terpasang; timer buff + cooldown TETAP
// jalan saat ganti senjata/karakter. Tidak disimpan di save
// (level tersimpan, jadi tier combo selalu pulih; buff sesaat).
pub(crate) const SWORD_BUFF_TIME: f32 = 10.0;
pub(crate) const SWORD_SKILL_CD: f32 = 25.0;
pub(crate) const SHIELD_PCT: i32 = 50; // Tameng: -50% damage fisik
pub(crate) const RESIST_PCT: i32 = 60; // Anti-Sihir: -60% damage sihir
pub(crate) const PERSEVERANCE_RADIUS: f32 = 96.0;
pub(crate) const VOW_CLEAR_RADIUS: f32 = 116.0;
pub(crate) const SWORD_SKILLS: [(&str, &str); 2] = [
    ("Tameng", "fisik -50% + kejut tolak"),
    ("Anti-Sihir", "sihir -60% + bilah +1 & hapus proyektil"),
];

/// Bonus damage bilah pedang saat buff Anti-Sihir (Darkmoon Vow) aktif.
pub(crate) fn sword_enchant_bonus(weapon: usize, resist_t: f32) -> i32 {
    if weapon == 0 && resist_t.is_finite() && resist_t > 0.0 { 1 } else { 0 }
}

/// Cek jarak dua titik masih dalam radius aman terhadap NaN/Inf.
pub(crate) fn within_radius(caster: Vec2, target: Vec2, radius: f32) -> bool {
    caster.is_finite() && target.is_finite() && radius.is_finite() && radius >= 0.0
        && (target - caster).length_squared() <= radius * radius
}

/// Cek apakah proyektil musuh (`power == 3`) menjadi target dispel Anti-Sihir
/// agar panah pemain (`1/2/4/5/6`), orb mage (`7`), dan tembakan pendamping (`0`) aman.
pub(crate) fn sword_vow_targets_shot(power: u8) -> bool {
    power == 3
}

/// Cek apakah proyektil berada di dalam radius dispel Anti-Sihir (Darkmoon Vow).
pub(crate) fn sword_vow_clears_proj(caster: Vec2, proj_pos: Vec2) -> bool {
    within_radius(caster, proj_pos, VOW_CLEAR_RADIUS)
}

/// Palet material bilah Knight's Greatsword (tier visual sementara diratakan ke basis Dark Souls).
pub(crate) fn sword_blade_palette(_tier: i32, shield_t: f32, resist_t: f32)
    -> ((f32, f32, f32), (f32, f32, f32), bool) {
    if resist_t.is_finite() && resist_t > 0.0 {
        return ((1.08, 1.02, 1.38), (0.92, 0.72, 1.95), true);
    }
    if shield_t.is_finite() && shield_t > 0.0 {
        return ((1.24, 1.28, 1.38), (0.78, 1.55, 1.95), false);
    }
    ((1.06, 1.12, 1.24), (1.02, 0.88, 0.56), false)
}
// jenis damage masuk ke pemain. Sihir = ludah racun monster
// ranged + cambuk energi Ponggo (proyektil power 3) + jeritan
// Ponggo (slow takut, bukan HP). Fisik = kontak/terjangan
// monster, pukulan NPC/bandit. Petir/orb sihir pemain bukan
// damage masuk. Parry/dash/i-frame membatalkan damage sebelum
// buff dihitung; block chip 1 tidak bisa diturunkan buff lagi
// (lantai chip 1 untuk semua hit > 0, buff tidak membuat kebal).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum DmgKind { Fisik, Sihir }
pub(crate) fn buffed_damage(raw: i32, kind: DmgKind,
        shield_t: f32, resist_t: f32, blocking: bool) -> i32 {
    if raw <= 0 { return 0; }
    if blocking { return blocked_damage(raw); } // chip 1, buff tak menumpuk
    let pct = match kind {
        DmgKind::Fisik if shield_t > 0.0 => SHIELD_PCT,
        DmgKind::Sihir if resist_t > 0.0 => RESIST_PCT,
        _ => 0,
    };
    if pct == 0 { return raw; }
    // bulat setengah ke atas, lantai chip 1
    ((raw * (100 - pct) + 50) / 100).max(1)
}
// jeritan Ponggo: Anti-Sihir memotong slow takut 60%; block
// (0,8 dtk) dan Anti-Sihir menumpuk multiplikatif.
pub(crate) fn fear_duration(blocking: bool, resist_t: f32) -> f32 {
    let base = if blocking { 0.8 } else { 2.2 };
    if resist_t > 0.0 { base * (100 - RESIST_PCT) as f32 / 100.0 }
    else { base }
}
// gerbang cast buff pedang (murni, dites): hanya pedang,
// buffer hidup, cooldown siap, bukan block/dash/guard-break/
// perahu. Ganti senjata/karakter/dash/perahu/interior mereset
// kedua buffer supaya tekanan lama tidak menyala belakangan.
#[allow(clippy::too_many_arguments)]
pub(crate) fn buff_cast_ready(weapon: usize, expected: usize,
        buf: f32, cd: f32, blocking: bool, recover: f32,
        dash_t: f32, guard_break_t: f32, aboard: bool) -> bool {
    weapon == expected && buf > 0.0 && cd <= 0.0 && !blocking
        && recover <= 0.0 && dash_t <= 0.0
        && guard_break_t <= 0.0 && !aboard
}
pub(crate) fn sword_cast_ready(weapon: usize, buf: f32, cd: f32,
        blocking: bool, recover: f32, dash_t: f32,
        guard_break_t: f32, aboard: bool) -> bool {
    buff_cast_ready(weapon, 0, buf, cd, blocking, recover,
                    dash_t, guard_break_t, aboard)
}
pub(crate) fn reset_skill_buffers(a: &mut f32, b: &mut f32) {
    *a = 0.0; *b = 0.0;
}
// ganti senjata/karakter membatalkan jendela counter parry:
// bonus counter tidak boleh menyeberang ke senjata/karakter
// lain (parry dengan pedang, counter gratis dengan mage).
pub(crate) fn switch_counter_reset(counter_t: &mut f32,
        counter_swing: &mut bool) {
    *counter_t = 0.0; *counter_swing = false;
}
// label detik timer: sisa > 0 selalu tampil minimal 1
pub(crate) fn timer_label(t: f32) -> i32 {
    if t > 0.0 { (t.ceil() as i32).max(1) } else { 0 }
}
// timer buff/cooldown pedang: jalan terus apa pun senjata aktif
pub(crate) fn sword_timer_step(t: f32, dt: f32) -> f32 {
    (t - dt.max(0.0)).max(0.0)
}
// ---- hierarki senjata: tombak LEBIH SAKIT per tusukan
// dari pedang (basis 4/4/6 vs 3/3/5, finisher Lv30 8 vs 7),
// tapi siklus combo lebih lambat (basis 2,48 vs 1,64 dtk) dan garis tusuk sempit: DPS
// berkelanjutan COMBO SAJA pedang di atas; rotasi penuh
// tombak (Rage 10/25 + Terjang AoE 5/6 dtk) mengejar/melewati
// karena skill pedang defensif -- identitas tombak ofensif,
// pedang aman. Tombak menang jangkauan garis (150-190 vs
// 62-108; Putaran AoE 132). Panah full-draw 2,
// sihir 1 + slow di bawah keduanya. Pacing rpg: monster normal
// setara level mati 2-4 hit tombak di semua tier (dites).
// Combo tombak memakai ComboStep yang sama: sweep = lebar
// setengah garis tusuk (unit tegak lurus); Putaran Lontar
// (shape 5) = AoE lingkaran penuh radius reach.
// Bentuk: 0 lurus, 1 balik diagonal, 2 penutup berat,
// 3 angin ganda, 4 silang X, 5 putaran, 6 jatuhan langit,
// 7 arus rendah lebar, 8 naga.
pub(crate) const SPEAR_COMBO_WINDOW: f32 = 1.35;
pub(crate) const SPEAR_COMBO: [ComboStep; 9] = [
    ComboStep { name: "Tusuk Lurus", unlock: 1, dmg: 4, cd: 0.78,
        reach: 150.0, sweep: 26.0, sign: 1.0, shape: 0,
        col: (0.72, 0.78, 0.86), step_in: 55.0, slash_dur: 0.66, snd_vol: 0.72 },
    ComboStep { name: "Tusuk Menanjak", unlock: 1, dmg: 4, cd: 0.72,
        reach: 156.0, sweep: 28.0, sign: -1.0, shape: 1,
        col: (0.82, 0.74, 0.60), step_in: 65.0, slash_dur: 0.60, snd_vol: 0.76 },
    ComboStep { name: "Sapuan Partizan", unlock: 1, dmg: 5, cd: 0.80,
        reach: 162.0, sweep: 44.0, sign: 1.0, shape: 4,
        col: (0.80, 0.78, 0.62), step_in: 75.0, slash_dur: 0.64, snd_vol: 0.84 },
    ComboStep { name: "Terjang Penembus", unlock: 1, dmg: 6, cd: 1.00,
        reach: 174.0, sweep: 30.0, sign: 1.0, shape: 6,
        col: (0.86, 0.84, 0.78), step_in: 115.0, slash_dur: 0.86, snd_vol: 0.92 },
    ComboStep { name: "Silang Bambu", unlock: 5, dmg: 5, cd: 0.76,
        reach: 168.0, sweep: 38.0, sign: -1.0, shape: 3,
        col: (0.66, 0.76, 0.74), step_in: 75.0, slash_dur: 0.58, snd_vol: 0.82 },
    ComboStep { name: "Putaran Lontar", unlock: 10, dmg: 6, cd: 0.86,
        reach: 132.0, sweep: 6.28, sign: 1.0, shape: 5,
        col: (0.66, 0.76, 0.80), step_in: 40.0, slash_dur: 0.74, snd_vol: 0.88 },
    ComboStep { name: "Tusuk Penutup", unlock: 15, dmg: 6, cd: 0.78,
        reach: 176.0, sweep: 28.0, sign: -1.0, shape: 2,
        col: (0.78, 0.74, 0.84), step_in: 95.0, slash_dur: 0.66, snd_vol: 0.90 },
    ComboStep { name: "Arus Danau", unlock: 20, dmg: 7, cd: 0.76,
        reach: 172.0, sweep: 44.0, sign: 1.0, shape: 7,
        col: (0.64, 0.72, 0.82), step_in: 80.0, slash_dur: 0.64, snd_vol: 0.90 },
    ComboStep { name: "Naga Petir", unlock: 25, dmg: 8, cd: 1.05,
        reach: 190.0, sweep: 34.0, sign: 1.0, shape: 8,
        col: (0.88, 0.72, 0.52), step_in: 110.0, slash_dur: 0.93, snd_vol: 1.0 },
];
pub(crate) fn spear_step_data(step: u8) -> ComboStep {
    SPEAR_COMBO[(step.min(COMBO_STEPS_MAX - 1)) as usize]
}
// kena tusukan langkah ini: garis sempit ke depan (sepanjang
// 0..reach, tegak lurus < lebar tabel); Putaran Lontar =
// lingkaran penuh; menempel di pusat selalu kena
#[cfg(test)]
pub(crate) fn spear_hits(step: u8, from: Vec2, dir: Vec2,
                         target: Vec2) -> bool {
    let st = spear_step_data(step);
    let to = target - from;
    if to.length() < 30.0 { return true; }
    if st.shape == 5 { return to.length() < st.reach; }
    let along = to.dot(dir);
    (0.0..=st.reach).contains(&along)
        && (to - dir * along).length() < st.sweep
}
// ---- tombak Souls (angka agent, mudah diubah): Coil
// 0..0,38 tarik poros + pinggul berputar + lutut belakang
// menekuk, Thrust 0,38..0,58 ekstensi cepat + lunge kaki
// depan (damage mendarat 0,38), Retract 0,58..1 tarik ke
// guard. Whiff = retract kaku lebih lama (cooldown +0,16
// normal / +0,08 shield-poke / +0,12 dua tangan; ujung
// menghantam dinding +0,08 lagi). Shield-poke: guard tetap
// naik, hanya bahu/lengan kanan menusuk di samping tameng,
// reach x0,68, damage -1, stamina x1,45, siklus x0,82.
// Dua tangan: tangan kiri pivot depan, damage +1, reach
// +10, siklus x0,88, stamina x1,20; langkah sapu 4/5/7
// jadi Partizan sweep lebar. Satu tangan grip tengah poros
// seimbang di ketiak + tameng fisik tangan kiri.
pub(crate) const SPEAR_MODE_NORMAL: u8 = 0;
pub(crate) const SPEAR_MODE_POKE: u8 = 1;
pub(crate) const SPEAR_MODE_TWOHAND: u8 = 2;
pub(crate) const SPEAR_COIL_END: f32 = 0.38;
pub(crate) const SPEAR_THRUST_END: f32 = 0.58;
pub(crate) const SPEAR_HIT_FRAC: f32 = 0.50; // tengah thrust, ujung menyentuh
pub(crate) fn spear_mode(blocking: bool, twohand: bool) -> u8 {
    if blocking && !twohand { SPEAR_MODE_POKE }
    else if twohand { SPEAR_MODE_TWOHAND }
    else { SPEAR_MODE_NORMAL }
}
pub(crate) fn spear_partizan(step: u8, mode: u8) -> bool {
    mode == SPEAR_MODE_TWOHAND
        && matches!(spear_step_data(step).shape, 3 | 4 | 5 | 7)
}
pub(crate) fn spear_stamina_cost(step: u8, finisher: bool,
                                  mode: u8) -> f32 {
    let base = 15.0 + step.min(8) as f32
        + if finisher { 5.0 } else { 0.0 };
    base * match mode { SPEAR_MODE_POKE => 1.45,
        SPEAR_MODE_TWOHAND => 1.20, _ => 1.0 }
}
pub(crate) fn spear_cooldown(step: u8, rage_t: f32,
                              mode: u8) -> f32 {
    rage_cooldown(spear_step_data(step).cd, rage_t)
        * match mode { SPEAR_MODE_POKE => 0.82,
            SPEAR_MODE_TWOHAND => 0.88, _ => 1.0 }
}
pub(crate) fn spear_slash_dur(step: u8, mode: u8) -> f32 {
    spear_step_data(step).slash_dur
        * match mode { SPEAR_MODE_POKE => 0.78,
            SPEAR_MODE_TWOHAND => 0.90, _ => 1.0 }
}
pub(crate) fn spear_damage(step: u8, mode: u8) -> i32 {
    match mode {
        SPEAR_MODE_POKE => (spear_step_data(step).dmg - 1).max(1),
        SPEAR_MODE_TWOHAND => spear_step_data(step).dmg + 1,
        _ => spear_step_data(step).dmg,
    }
}
pub(crate) fn spear_reach(step: u8, mode: u8) -> f32 {
    let st = spear_step_data(step);
    match mode {
        SPEAR_MODE_POKE => st.reach * 0.68,
        SPEAR_MODE_TWOHAND => st.reach
            + if st.shape == 5 { 16.0 } else { 10.0 },
        _ => st.reach,
    }
}
pub(crate) fn spear_sweep_width(step: u8, mode: u8) -> f32 {
    let st = spear_step_data(step);
    match mode {
        SPEAR_MODE_POKE => st.sweep * 0.80,
        SPEAR_MODE_TWOHAND if spear_partizan(step, mode) =>
            if st.shape == 5 { st.sweep } else { st.sweep * 1.45 },
        SPEAR_MODE_TWOHAND => st.sweep + 4.0,
        _ => st.sweep,
    }
}
pub(crate) fn spear_hits_mode(step: u8, mode: u8, from: Vec2,
                               dir: Vec2, target: Vec2) -> bool {
    let st = spear_step_data(step);
    let to = target - from;
    if to.length() < 30.0 { return true; }
    // Putaran penuh hanya normal/dua tangan; shield-poke
    // tameng terkunci jadi tetap koridor lurus sempit.
    if st.shape == 5 && mode != SPEAR_MODE_POKE {
        return to.length() < spear_reach(step, mode);
    }
    let along = to.dot(dir);
    (0.0..=spear_reach(step, mode)).contains(&along)
        && (to - dir * along).length()
            < spear_sweep_width(step, mode)
}
pub(crate) fn spear_step_in(step: u8, mode: u8) -> f32 {
    match mode {
        SPEAR_MODE_POKE => 18.0, // badan tidak melangkah penuh
        SPEAR_MODE_TWOHAND => spear_step_data(step).step_in * 1.15,
        _ => spear_step_data(step).step_in,
    }
}
pub(crate) fn spear_whiff_penalty(mode: u8, wall: bool) -> f32 {
    (match mode { SPEAR_MODE_POKE => 0.08,
        SPEAR_MODE_TWOHAND => 0.12, _ => 0.16 })
        + if wall { 0.08 } else { 0.0 }
}
// ujung menghantam dinding hanya bila garis tengah poros
// terhalang sebelum reach DAN tidak ada target kena lebih
// dulu: koridor sempit (dinding di samping) tidak bounce.
pub(crate) fn spear_wall_bounce(wall_t: Option<f32>,
                                 hit_any: bool) -> bool {
    !hit_any && wall_t.map_or(false, |t| t.is_finite()
        && t > 0.0 && t < 1.0)
}
// spacing: guard tombak satu tangan mundur stabil lebih
// cepat dari guard biasa (0,66 backpedal / 0,58 arah lain
// lawan 0,45); dua tangan tanpa tameng tetap 0,45.
pub(crate) fn spear_guard_move_scale(weapon: usize,
        blocking: bool, twohand: bool, move_dot: f32) -> f32 {
    if !blocking { return 1.0; }
    if weapon == 1 && !twohand {
        if move_dot.is_finite() && move_dot < -0.35 { 0.66 }
        else { 0.58 }
    } else { GUARD_MOVE_SCALE }
}
// ---- skill tombak (spek user): Terjang = dash berdamage
// cooldown 6 dtk; Rage buff 10 dtk cooldown 25 dtk sejak cast.
// Terjang memakai state dash biasa persis (0,22 dtk, i-frame
// 0,18 dtk pertama, 0,04 dtk terakhir rentan, tabrakan dunia
// dash_step, cooldown dash biasa ikut jalan) ditambah kapsul
// damage di sepanjang jalur gerak + ujung tombak di depan.
// Rage: +1 damage semua serangan tombak (combo + Terjang,
// menumpuk dengan bonus level/upgrade/counter parry),
// cooldown serangan x0,85, gerak +12%. Hanya serangan tombak
// yang diuntungkan; timer tetap jalan saat ganti senjata/
// karakter/perahu, hilang saat tumbang (cooldown tetap),
// tidak disimpan di save (level tersimpan = tier pulih).
pub(crate) const SPEAR_DASH_CD: f32 = 6.0;
pub(crate) const SPEAR_DASH_DAMAGE: i32 = 5;
pub(crate) const SPEAR_DASH_RADIUS: f32 = 42.0; // kapsul jalur badan
pub(crate) const SPEAR_DASH_TIP: f32 = 84.0; // ujung tombak di depan
pub(crate) const SPEAR_DASH_TIP_RADIUS: f32 = 30.0;
pub(crate) const RAGE_TIME: f32 = 10.0;
pub(crate) const RAGE_CD: f32 = 25.0;
pub(crate) const RAGE_DAMAGE_BONUS: i32 = 1;
pub(crate) const RAGE_CD_FACTOR: f32 = 0.85;
pub(crate) const RAGE_MOVE_FACTOR: f32 = 1.12;
pub(crate) const SPEAR_RAGE_ROAR_RADIUS: f32 = 104.0;

/// Palet material mata tombak Cross-Winged Partizan (tier visual sementara diratakan ke basis).
pub(crate) fn spear_tip_palette(_tier: i32, rage_t: f32)
    -> ((f32, f32, f32), (f32, f32, f32), bool) {
    if rage_t.is_finite() && rage_t > 0.0 {
        return ((1.38, 1.02, 0.74), (2.05, 0.82, 0.34), true);
    }
    ((1.08, 1.14, 1.26), (1.04, 0.90, 0.58), false)
}

/// Micro trauma dampak tombak Souls (capped <= 0.30 seperti pedang).
pub(crate) fn spear_impact_trauma(finisher: bool, twohand: bool,
                                   rage: bool, counter: bool) -> f32 {
    let mut t: f32 = 0.09;
    if twohand { t += 0.05; }
    if finisher { t += 0.09; }
    if rage { t += 0.04; }
    if counter { t += 0.06; }
    t.min(0.30)
}
// gerbang Terjang (murni, dites): seperti skill lain PLUS
// cooldown dash biasa harus siap, jadi dash biasa tidak bisa
// dirantai Terjang (double i-frame) dan sebaliknya
#[allow(clippy::too_many_arguments)]
pub(crate) fn spear_terjang_ready(weapon: usize, buf: f32, cd: f32,
        dash_cd: f32, blocking: bool, recover: f32, dash_t: f32,
        guard_break_t: f32, aboard: bool, airborne: bool,
        stamina: f32) -> bool {
    weapon == 1 && buf > 0.0 && cd <= 0.0 && dash_cd <= 0.0
        && !blocking && recover <= 0.0 && dash_t <= 0.0
        && guard_break_t <= 0.0 && !aboard && !airborne
        && stamina > 0.0 // Terjang = dash: biaya stamina sama
}
pub(crate) fn rage_damage_bonus(rage_t: f32) -> i32 {
    if rage_t > 0.0 { RAGE_DAMAGE_BONUS } else { 0 }
}
pub(crate) fn rage_cooldown(cd: f32, rage_t: f32) -> f32 {
    if rage_t > 0.0 { cd * RAGE_CD_FACTOR } else { cd }
}
// jarak titik ke segmen (kapsul Terjang): hitbox = jalur yang
// benar-benar dilalui frame ini, bukan lingkaran di posisi akhir
pub(crate) fn segment_distance(a: Vec2, b: Vec2, p: Vec2) -> f32 {
    let ab = b - a;
    let t = if ab.length_squared() < 0.001 { 0.0 }
        else { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) };
    (p - (a + ab * t)).length()
}
// kena Terjang frame ini: kapsul jalur badan (old->new, radius
// 42) ATAU kapsul ujung tombak (garis 30..84 di depan badan
// yang menyapu old->new, radius 30). Visual garis tombak +
// ghost dash menggambar persis dua kapsul ini.
pub(crate) fn spear_dash_hits(old: Vec2, new: Vec2, dir: Vec2,
                              target: Vec2) -> bool {
    segment_distance(old, new, target) <= SPEAR_DASH_RADIUS
        || segment_distance(old + dir * 30.0,
                            new + dir * SPEAR_DASH_TIP,
                            target) <= SPEAR_DASH_TIP_RADIUS
}
// panah (spek user): TAHAN Serang menarik tali, lepas menembak;
// tap = 1, tarikan >= 0,35 dtk = 2. TIDAK BISA SPAM: jeda
// pemulihan 1,0 dtk sesudah lepas sebelum tarikan berikut boleh
// mulai (Rage: 0,6 dtk); waktu tarik di luar jeda itu. Combo
// 9 langkah seperti pedang/tombak: basis 3 + unlock Lv5..30,
// tiap langkah animasi/efek sendiri (jumlah panah, sebar,
// bonus damage panah utama, penetrasi). Panah samping damage
// dasar tanpa bonus langkah/level (kerumunan, bukan boss);
// panah utama = dasar + bonus langkah + bonus level/upgrade.
// DPS rantai penuh dibatasi jeda 1 dtk: Lv30 kipas 5 panah
// hanya semua kena kerumunan rapat, target tunggal kebanyakan
// kena 1-2 panah. Skill Api (tombol Skill): buff 6 dtk,
// cooldown 18 dtk sejak cast; selama aktif panah utama damage
// 2x totalnya, semua panah membakar (burn 1 dmg/0,8 dtk
// selama 3,2 dtk, refresh tanpa stack) dan menembus lurus
// musuh di belakangnya (penetrasi tak terbatas, dinding tetap
// menghalangi). Rage (tombol skill kedua): jeda 0,6 dtk
// selama 10 dtk, cooldown 25 dtk sejak cast. Timer Api/Rage
// jalan terus saat ganti senjata, hilang saat tumbang
// (cooldown tetap), tidak disimpan di save.
#[allow(dead_code)] // alias Shortbow untuk tes/DPS
pub(crate) const BOW_DRAW_FULL: f32 = 0.55;
#[allow(dead_code)] // alias Shortbow untuk tes/DPS
pub(crate) const BOW_GAP: f32 = 1.0;
pub(crate) const BOW_AIM_RANGE: f32 = 620.0;
pub(crate) const BOW_AIM_DOT: f32 = 0.35;
pub(crate) const BOW_RAGE_GAP: f32 = 0.6;
pub(crate) const BOW_COMBO_WINDOW: f32 = 2.4; // > jeda+tarik penuh
pub(crate) const BOW_FIRE_TIME: f32 = 6.0;
pub(crate) const BOW_FIRE_CD: f32 = 18.0;
// Rolling Shot (DS3, angka agent): tekan Serang saat dash/
// roll atau <=0,45 dtk sesudahnya, tarikan langsung mulai
// di 0,35 dtk (tier damage 2, pose setengah tarik) tanpa
// wind-up panjang. Anti-spam TIDAK dipotong: jeda 1,0/0,6
// harus sudah siap sebelum trigger dan tetap penuh sesudah
// lepas; biaya ekstra stamina 8 di atas dash 16.
pub(crate) const ROLLING_SHOT_WINDOW: f32 = 0.45;
#[allow(dead_code)] // alias Shortbow untuk tes/DPS
pub(crate) const ROLLING_SHOT_SEED: f32 = 0.35;
#[allow(dead_code)] // alias Shortbow untuk tes/DPS
pub(crate) const ROLLING_SHOT_STAMINA: f32 = 8.0;
// trigger murni: jendela hidup, buffer tekan segar, jeda
// siap, stamina >0, tidak block/guard-break/perahu/gate;
// locked = kunci can_draw selain dash (parry/block-recover/
// block-stun/twohand) supaya parry whiff tidak bisa
// di-cancel jadi tembakan instan.
#[allow(clippy::too_many_arguments)]
pub(crate) fn rolling_shot_ready(window_t: f32, atk_buf: bool,
        gap_t: f32, stamina: f32, blocking: bool,
        guard_break_t: f32, aboard: bool, atk_gate: bool,
        locked: bool) -> bool {
    window_t > 0.0 && atk_buf && gap_t <= 0.0
        && stamina > 0.0 && !blocking
        && guard_break_t <= 0.0 && !aboard && !atk_gate
        && !locked
}
// kurva rig tarikan: ease-out fraksi tarik, ujung persis
// 0/1; tangan nock + tali + poros panah membaca kurva yang
// sama (hand_anchors) jadi tidak meleset satu sama lain.
#[allow(dead_code)] // wrapper Shortbow tes/DPS
pub(crate) fn bow_pull_curve(draw_t: f32) -> f32 {
    bow_pull_curve_c(draw_t, 0)
}
// Nock Draw ease-out kubik: cepat masuk pose, melambat
// mendekati penuh (hold breathing di renderer); ujung 0/1.
pub(crate) fn bow_pull_curve_c(draw_t: f32, class: u8) -> f32 {
    let f = (draw_t / bow_class_data(class).draw_full)
        .clamp(0.0, 1.0);
    1.0 - (1.0 - f).powi(3)
}
// Kelas busur (angka agent): Short = spek lama persis,
// Long tarik/jeda lebih panjang damage+1, Great paling
// lambat/berat damage+2 tembus+1 lean belakang. Ganti
// kelas Y / ketuk dua kali Anti saat panah terpasang.
#[derive(Clone, Copy)]
pub(crate) struct BowClassData {
    pub(crate) name: &'static str,
    pub(crate) draw_full: f32, pub(crate) gap: f32,
    pub(crate) rage_gap: f32, pub(crate) seed: f32,
    pub(crate) dmg_bonus: i32, pub(crate) speed_mult: f32,
    pub(crate) pierce_bonus: i32, pub(crate) move_scale: f32,
    pub(crate) roll_stamina: f32, pub(crate) limb_len: f32,
    pub(crate) lean: f32, // condong belakang saat full draw
}
pub(crate) const BOW_CLASSES: [BowClassData; 3] = [
    BowClassData { name: "Shortbow", draw_full: 0.55,
        gap: 1.0, rage_gap: 0.6, seed: 0.35, dmg_bonus: 0,
        speed_mult: 1.0, pierce_bonus: 0, move_scale: 0.45,
        roll_stamina: 8.0, limb_len: 0.58, lean: 0.0 },
    BowClassData { name: "Longbow", draw_full: 0.75,
        gap: 1.15, rage_gap: 0.75, seed: 0.45, dmg_bonus: 1,
        speed_mult: 1.15, pierce_bonus: 0, move_scale: 0.35,
        roll_stamina: 10.0, limb_len: 0.72, lean: 0.08 },
    BowClassData { name: "Greatbow", draw_full: 1.0,
        gap: 1.4, rage_gap: 0.95, seed: 0.55, dmg_bonus: 2,
        speed_mult: 1.3, pierce_bonus: 1, move_scale: 0.22,
        roll_stamina: 14.0, limb_len: 0.92, lean: 0.18 },
];
pub(crate) fn bow_class_data(class: u8) -> BowClassData {
    BOW_CLASSES[(class.min(2)) as usize]
}
pub(crate) fn bow_class_clamp(class: u8) -> u8 { class.min(2) }
pub(crate) fn bow_gap_c(rage_t: f32, class: u8) -> f32 {
    let c = bow_class_data(class);
    if rage_t > 0.0 { c.rage_gap } else { c.gap }
}
pub(crate) fn bow_damage_c(draw_t: f32, class: u8) -> i32 {
    if draw_t >= bow_class_data(class).seed { 2 } else { 1 }
}
pub(crate) fn bow_speed_c(draw_t: f32, class: u8) -> f32 {
    let c = bow_class_data(class);
    (420.0 + 420.0 * (draw_t / c.draw_full).clamp(0.0, 1.0))
        * c.speed_mult
}
pub(crate) const BURN_TIME: f32 = 3.2;
pub(crate) const BURN_TICK: f32 = 0.8;
pub(crate) const BURN_DAMAGE: i32 = 1;
#[allow(dead_code)] // wrapper Shortbow tes/DPS
pub(crate) fn bow_gap(rage_t: f32) -> f32 {
    if rage_t > 0.0 { BOW_RAGE_GAP } else { BOW_GAP }
}
#[allow(dead_code)] // wrapper Shortbow tes/DPS
pub(crate) fn bow_damage(draw_t: f32) -> i32 { if draw_t >= 0.35 { 2 } else { 1 } }
#[allow(dead_code)] // wrapper Shortbow tes/DPS
pub(crate) fn bow_speed(draw_t: f32) -> f32 {
    420.0 + 420.0 * (draw_t / BOW_DRAW_FULL).clamp(0.0, 1.0)
}
#[derive(Clone, Copy)]
pub(crate) struct BowStepData {
    pub(crate) name: &'static str, pub(crate) unlock: i32,
    pub(crate) arrows: u8, pub(crate) spread: f32, // rad total kipas
    pub(crate) dmg_bonus: i32, // panah utama saja
    pub(crate) pierce: i32, // musuh tambahan ditembus; -1 = semua
    pub(crate) speed_mult: f32, pub(crate) col: (f32, f32, f32),
    pub(crate) shape: u8, pub(crate) snd_vol: f32,
}
pub(crate) const BOW_COMBO: [BowStepData; 9] = [
    BowStepData { name: "Tarik Tegak", unlock: 1, arrows: 1,
        spread: 0.0, dmg_bonus: 0, pierce: 0, speed_mult: 1.0,
        col: (0.74, 0.80, 0.84), shape: 0, snd_vol: 0.70 },
    BowStepData { name: "Jongkok Kilat", unlock: 1, arrows: 1,
        spread: 0.0, dmg_bonus: 0, pierce: 0, speed_mult: 1.22,
        col: (0.82, 0.74, 0.60), shape: 1, snd_vol: 0.74 },
    BowStepData { name: "Tarik Kuat", unlock: 1, arrows: 1,
        spread: 0.0, dmg_bonus: 1, pierce: 0, speed_mult: 1.08,
        col: (0.86, 0.82, 0.76), shape: 2, snd_vol: 0.88 },
    BowStepData { name: "Kipas Tiga Panah", unlock: 1, arrows: 3,
        spread: 0.30, dmg_bonus: 0, pierce: 0, speed_mult: 1.02,
        col: (0.82, 0.78, 0.62), shape: 4, snd_vol: 0.86 },
    BowStepData { name: "Kembar Bayu", unlock: 5, arrows: 2,
        spread: 0.20, dmg_bonus: 0, pierce: 0, speed_mult: 1.0,
        col: (0.68, 0.76, 0.72), shape: 3, snd_vol: 0.82 },
    BowStepData { name: "Hujan Daun", unlock: 10, arrows: 3,
        spread: 0.26, dmg_bonus: 0, pierce: 1, speed_mult: 1.08,
        col: (0.66, 0.76, 0.80), shape: 5, snd_vol: 0.90 },
    BowStepData { name: "Bintang Jatuh", unlock: 15, arrows: 1,
        spread: 0.0, dmg_bonus: 2, pierce: -1, speed_mult: 1.25,
        col: (0.78, 0.74, 0.84), shape: 6, snd_vol: 0.94 },
    BowStepData { name: "Gelombang Danau", unlock: 20, arrows: 4,
        spread: 0.40, dmg_bonus: 0, pierce: 1, speed_mult: 1.05,
        col: (0.64, 0.72, 0.82), shape: 7, snd_vol: 0.92 },
    BowStepData { name: "Mahkota Fajar", unlock: 25, arrows: 5,
        spread: 0.48, dmg_bonus: 1, pierce: -1, speed_mult: 1.12,
        col: (0.88, 0.74, 0.54), shape: 8, snd_vol: 1.0 },
];

/// Pose combo 4-hit Elden Ring Black Bow (upright -> crouch quick-shot -> braced power -> 3-fan).
pub(crate) fn souls_bow_combo_pose(step: u8, bow_draw: f32, atk: f32,
                                     bow_class: u8) -> SoulsPose {
    let mut out = SoulsPose {
        sweep: 0.0, crouch: 0.0, twist: 0.0, step: 0.0,
        shield_back: 0.0, lean: 0.0, twohand: 0.0, thrust: -1.0,
        broken: 0.0,
    };
    let env = if bow_draw.is_finite() && bow_draw > 0.0 {
        bow_pull_curve_c(bow_draw, bow_class)
    } else if atk.is_finite() && atk >= 0.0 {
        1.0 - smooth01(atk.clamp(0.0, 1.0))
    } else {
        return out;
    };
    let (c, t, st, ln) = match step % 4 {
        0 => (0.05, -0.14, 0.10, -0.06),
        1 => (0.36, -0.10, 0.24, 0.12),
        2 => (0.10, -0.22, 0.18, -0.22),
        _ => (0.14, -0.18, 0.24, -0.08),
    };
    out.sweep = env;
    out.crouch = c * env;
    out.twist = t * env;
    out.step = st * env;
    out.lean = ln * env;
    out
}
pub(crate) fn bow_step_data(step: u8) -> BowStepData {
    BOW_COMBO[(step.min(COMBO_STEPS_MAX - 1)) as usize]
}
// sudut tiap panah kipas: panah utama (indeks arrows/2)
// SELALU tepat di arah bidik (sudut 0) supaya langkah genap
// tidak meleset total dari target tunggal jarak jauh;
// panah lain menyebar di kedua sisinya
pub(crate) fn bow_arrow_angle(step: u8, i: u8) -> f32 {
    let st = bow_step_data(step);
    if st.arrows <= 1 { 0.0 }
    else { (i as f32 - bow_main_arrow(step) as f32)
        * st.spread / (st.arrows - 1) as f32 }
}
pub(crate) fn bow_main_arrow(step: u8) -> u8 {
    bow_step_data(step).arrows / 2
}
// damage satu panah: utama dapat bonus langkah+level, samping
// dasar saja; Api menggandakan panah utama (2x bawaan+bonus)
#[allow(dead_code)] // wrapper Shortbow tes/DPS
pub(crate) fn bow_arrow_damage(step: u8, i: u8, draw_t: f32,
                               bonus: i32, fire: bool) -> i32 {
    bow_arrow_damage_c(step, i, draw_t, bonus, fire, 0)
}
pub(crate) fn bow_arrow_damage_c(step: u8, i: u8, draw_t: f32,
        bonus: i32, fire: bool, class: u8) -> i32 {
    let base = bow_damage_c(draw_t, class);
    if i == bow_main_arrow(step) {
        // bonus level/upgrade/counter hanya pada tarikan
        // cukup (>=0,35): tap tetap lemah di level tinggi,
        // menarik tali adalah identitas DPS panah
        let bonus = if draw_t >= bow_class_data(class).seed {
            bonus + bow_class_data(class).dmg_bonus
        } else { 0 };
        let total = base + bow_step_data(step).dmg_bonus + bonus;
        if fire { total * 2 } else { total }
    } else { base }
}
// penetrasi efektif: Api = tembus semua; langkah combo sesuai
// tabel. -1 tak terbatas, selain itu musuh tambahan maksimum
#[allow(dead_code)] // wrapper Shortbow tes/DPS
pub(crate) fn bow_pierce(step: u8, fire: bool) -> i32 {
    bow_pierce_c(step, fire, 0)
}
pub(crate) fn bow_pierce_c(step: u8, fire: bool, class: u8)
        -> i32 {
    let pierce = bow_step_data(step).pierce;
    if fire || pierce < 0 { -1 }
    else { pierce + bow_class_data(class).pierce_bonus }
}
// burn DoT murni per SUMBER terpisah: burn panah Api
// (1/0,8 dtk selama 3,2 dtk, field burn_*) dan bara mage Api
// (1/3,6 dtk selama 4,8 dtk, field ember_*) hidup berdampingan
// dengan timer/akumulator sendiri. Refresh satu sumber TIDAK
// memperpanjang atau mempercepat sumber lain (dulu satu timer
// gabungan: bara memperpanjang tick cepat panah, panah
// mempercepat bara). Refresh sumber yang sama: durasi terlama
// menang, akumulator dipertahankan (tidak reset, tidak stack).
pub(crate) const MAGE_BURN_TIME: f32 = 4.8;
pub(crate) const MAGE_BURN_TICK: f32 = 3.6;
// durasi bara sesudah skala tahan/tier: lantai satu tick penuh.
// Tahan (x0,5) tier 0 dulu 2,4 dtk < tick 3,6 = bara tidak
// pernah tick sekali pun; kini tepat 3,6 (1 tick, lebih lambat
// dari netral yang tick di 3,6 dari durasi 4,8 + refresh lebih
// longgar). Tier tinggi tetap lebih lama (netral x1,75 = 8,4 =
// 2 tick, tahan 4,2 = 1 tick).
pub(crate) fn ember_duration(scale: f32, tier_mult: f32) -> f32 {
    (MAGE_BURN_TIME * scale.max(0.0) * tier_mult.max(0.0))
        .max(MAGE_BURN_TICK)
}
pub(crate) fn burn_apply(cur_t: f32, cur_acc: f32,
        dur: f32) -> (f32, f32) {
    if cur_t <= 0.0 { (dur.max(0.0), 0.0) }
    else { (cur_t.max(dur), cur_acc) }
}
pub(crate) fn burn_step(burn_t: f32, acc: f32, dt: f32, tick: f32)
    -> (f32, f32, i32) {
    if burn_t <= 0.0 { return (0.0, 0.0, 0); }
    if dt <= 0.0 { return (burn_t, acc, 0); } // pause membekukan
    let tick = if tick > 0.0 { tick } else { BURN_TICK };
    let lived = dt.min(burn_t);
    let total = acc + lived;
    // epsilon: tick tepat di kedaluwarsa tidak hilang float
    let ticks = ((total + 0.0001) / tick).floor() as i32;
    ((burn_t - dt).max(0.0), total - ticks as f32 * tick,
     ticks * BURN_DAMAGE)
}
// semua musuh kena segmen proyektil terurut fraksi masuk,
// untuk penetrasi: yang di balik dinding (pusat melewati
// wall_t) dan yang sudah kena proyektil ini dilewati
pub(crate) fn proj_all_enemies(from: Vec2, to: Vec2,
        centers: impl Iterator<Item = (usize, Vec2)>,
        wall_t: Option<f32>) -> Vec<(usize, f32)> {
    let d = to - from;
    let a = d.length_squared();
    let mut hits: Vec<(usize, f32)> = centers.filter_map(|(i, c)| {
        if let Some(w) = wall_t {
            let tc = if a > 0.0 { (c - from).dot(d) / a } else { 0.0 };
            if tc > w { return None; }
        }
        segment_circle_t(from, to, c, PROJ_HIT_R).map(|t| (i, t))
    }).collect();
    hits.sort_by(|x, y| x.1.partial_cmp(&y.1)
        .unwrap_or(std::cmp::Ordering::Equal));
    hits
}
// mesin state tarikan panah (murni, bisa dites): cancel (block/guard
// break; dash/switch/skill/dialog/kalah membersihkan draw_t di main)
// TIDAK PERNAH menembak. Lepas tali menembak dengan draw_t terkumpul;
// tap ter-buffer (tekan+lepas sebelum frame sempat menarik) menembak
// draw_t 0. can_draw sudah termasuk cooldown/block/dash/atk_gate:
// tombol Serang yang ditahan melewati cancel tidak memulai tarikan
// baru sampai dilepas dan ditekan lagi (atk_gate di main).
#[derive(PartialEq, Debug)]
pub(crate) enum BowStep { Idle, Drawing(f32), Fire(f32) }
#[allow(dead_code)] // wrapper Shortbow tes/DPS
pub(crate) fn bow_draw_step(draw_t: f32, atk_held: bool, can_draw: bool,
                            atk_buf: bool, cancel: bool, dt: f32) -> BowStep {
    bow_draw_step_c(draw_t, atk_held, can_draw, atk_buf,
                    cancel, dt, 0)
}
pub(crate) fn bow_draw_step_c(draw_t: f32, atk_held: bool,
        can_draw: bool, atk_buf: bool, cancel: bool, dt: f32,
        class: u8) -> BowStep {
    if cancel { BowStep::Idle } // cancel tidak pernah menembak, termasuk tap ter-buffer
    else if draw_t > 0.0 && atk_held {
        BowStep::Drawing((draw_t + dt)
            .min(bow_class_data(class).draw_full))
    } else if draw_t > 0.0 || (can_draw && atk_buf && !atk_held) {
        BowStep::Fire(draw_t)
    } else if can_draw && atk_held { BowStep::Drawing(0.001) }
    else { BowStep::Idle }
}
// ---- sihir / mage (spek user): TANPA Rage. Lima elemen,
// tiap elemen kelebihan sendiri; ganti elemen cooldown 10 dtk;
// heal cooldown 45 dtk; combo 9 langkah + skill elemen yang
// tumbuh tiap 5 level (varian skill Lv5/10/15/20/25/30).
// DPS combo target tunggal mage DI BAWAH panah full-draw di
// semua Lv1-30 (dites, TERMASUK bara Api + bonus kelemahan
// fraksional + satu orb samping per langkah multi-orb):
// cd orb 1,40-1,85 dtk dan bonus level/upgrade orb utama
// 3/4 (counter tetap penuh), ditukar utilitas elemen. Orb
// dasar damage 1 (di bawah panah full-draw 2):
//   Api    bara 1 dmg/3,6 dtk selama 4,8 dtk (refresh)
//   Air    kecepatan 35% selama 3,5 dtk + dorongan besar
//   Petir  kecepatan 55% 1,2 dtk + stagger windup + rantai 1 dmg
//          ke musuh lain terdekat dalam 110 unit
//   Tanah  root 1,0 dtk (diam total, orb utama/skill saja,
//          diminishing 1/0,5/0,25 + imun 2 dtk sesudah root,
//          boss/Ponggo root x0,4) + kecepatan 45% 2,0 dtk;
//          orb utama kena = stamina guard +20 (perisai kecil)
//   Cahaya orb utama kena = bersih fear + heal 1 HP
//          (cooldown internal 4 dtk, tidak spam heal)
// Combo bersama semua elemen (elemen mengubah efek+warna):
// basis 3 orb tunggal, Lv5 2 orb, Lv10 3, Lv15 3+tembus 1,
// Lv20 tunggal +2 tembus semua + burst AoE 64, Lv25 4+tembus
// 1, Lv30 5 +1 tembus semua + burst 80. Orb samping damage
// dasar 1 saja; utama 1+bonus langkah+bonus level/upgrade/
// counter. Satu target sekali per volley (anti-shotgun,
// volley_hit yang sama dengan kipas panah).
pub(crate) const MAGE_DAMAGE: i32 = 1;
pub(crate) const SLOW_FACTOR: f32 = 0.55;
pub(crate) fn slow_step(cur: f32, dt: f32) -> f32 { (cur - dt).max(0.0) }
// faktor slow per sumber (Air lebih kuat dari slow lama);
// pow <= 0 = slow lama 0,55 (orb pendamping/petir lama)
pub(crate) fn slow_factor_pow(slow_t: f32, pow: f32) -> f32 {
    if slow_t <= 0.0 { 1.0 }
    else if pow > 0.0 { pow.clamp(0.05, 1.0) } else { SLOW_FACTOR }
}
// slow per kekuatan: 3 slot (sisa detik, faktor) untuk 3 pow
// elemen (Air 0,35 / Tanah 0,45 / Petir+lama 0,55), timer
// masing-masing kedaluwarsa SENDIRI. Dulu satu pasang
// (durasi terlama, faktor terkuat): Air singkat 0,35/0,5 dtk
// di atas Petir 0,55/1,2 dtk membuat 0,35 hidup 1,2 dtk, dan
// Tanah 0,45/2 dtk + Air resist 0,35/1,75 dtk membuat 0,35
// hidup 2 dtk. Kini yang terkuat berhenti tepat waktunya,
// lalu kekuatan berikut yang masih sisa mengambil alih.
pub(crate) type SlowSlots = [(f32, f32); 3];
pub(crate) const SLOW_NONE: SlowSlots = [(0.0, 0.0); 3];
pub(crate) fn slow_apply(slots: SlowSlots, dur: f32,
        pow: f32) -> SlowSlots {
    if dur <= 0.0 { return slots; }
    let pow = slow_factor_pow(dur, pow);
    let mut out = slots;
    // pow sama = refresh slot itu (durasi terlama menang)
    if let Some(slot) = out.iter_mut()
        .find(|(t, p)| *t > 0.0
            && (slow_factor_pow(*t, *p) - pow).abs() < 0.001) {
        slot.0 = slot.0.max(dur); slot.1 = pow;
        return out;
    }
    if let Some(slot) = out.iter_mut().find(|(t, _)| *t <= 0.0) {
        *slot = (dur, pow);
        return out;
    }
    // 3 pow lain aktif (tidak terjadi dari tabel elemen):
    // yang lebih kuat menggusur slot terlemah, yang lebih
    // lemah dari semua slot aktif diabaikan
    if let Some(slot) = out.iter_mut()
        .max_by(|a, b| slow_factor_pow(a.0, a.1)
            .partial_cmp(&slow_factor_pow(b.0, b.1))
            .unwrap_or(std::cmp::Ordering::Equal)) {
        if pow < slow_factor_pow(slot.0, slot.1) {
            *slot = (dur, pow);
        }
    }
    out
}
pub(crate) fn slow_tick(slots: SlowSlots, dt: f32) -> SlowSlots {
    slots.map(|(t, p)| (slow_step(t, dt), p))
}
// faktor efektif kini: pow terkecil yang masih aktif
pub(crate) fn slow_factor(slots: SlowSlots) -> f32 {
    slots.iter().filter(|(t, _)| *t > 0.0)
        .map(|(t, p)| slow_factor_pow(*t, *p))
        .fold(1.0f32, f32::min)
}
// sisa slow terlama (tint/bintang slow render)
pub(crate) fn slow_remaining(slots: SlowSlots) -> f32 {
    slots.iter().map(|(t, _)| *t).fold(0.0f32, f32::max)
}
// ETA waktu-nyata dari ETA waktu-musuh saat slow/root,
// sepotong-sepotong per kedaluwarsa slot: root = faktor 0
// selama root_t detik nyata (timer slot ikut berjalan selama
// root), lalu tiap selang sampai slot berikutnya habis faktor
// = pow terkuat yang masih aktif di selang itu, sesudah semua
// habis kecepatan penuh. Membagi ETA dengan faktor begitu saja
// melebihkan ETA bila slow/root habis sebelum terjangan
// mendarat -> denting parry terlambat dari ritme 0,32 dtk.
pub(crate) fn slow_eta(eta_enemy: f32, slots: SlowSlots,
                       root_t: f32) -> f32 {
    let root = root_t.max(0.0);
    let mut left: Vec<(f32, f32)> = slots.iter()
        .map(|(t, p)| ((t - root).max(0.0),
                       slow_factor_pow(*t, *p)))
        .filter(|(t, _)| *t > 0.0).collect();
    left.sort_by(|a, b| a.0.partial_cmp(&b.0)
        .unwrap_or(std::cmp::Ordering::Equal));
    let (mut real, mut enemy, mut prev) = (root, eta_enemy, 0.0f32);
    for (expiry, _) in &left {
        let span = expiry - prev;
        if span <= 0.0 { continue; }
        let factor = left.iter().filter(|(t, _)| *t > prev)
            .map(|(_, p)| *p).fold(1.0f32, f32::min);
        let covered = span * factor;
        if enemy <= covered { return real + enemy / factor; }
        enemy -= covered; real += span; prev = *expiry;
    }
    real + enemy
}
// kecepatan mendekat kontak yang sebenarnya: vel musuh diskala
// faktor efektif (root 0, Air 0,35, Tanah 0,45), tanpa ini
// peringatan kontak berbunyi terlalu dini untuk musuh ter-slow.
pub(crate) fn closing_speed(vel: Vec2, slots: SlowSlots,
        root_t: f32, player_vel: Vec2, to_player_dir: Vec2) -> f32 {
    let factor = if root_t > 0.0 { 0.0 } else { slow_factor(slots) };
    (vel * factor - player_vel).dot(to_player_dir)
}
// separasi antar monster: yang ter-root TIDAK digeser sama
// sekali, pasangannya menanggung seluruh dorongan; dua-duanya
// root = tidak ada yang bergerak; tanpa root bagi dua seperti
// semula. Kembalikan perpindahan (i, j).
pub(crate) fn separation_push(pi: Vec2, pj: Vec2, root_i: bool,
                              root_j: bool) -> (Vec2, Vec2) {
    let d = pj - pi;
    let dist = d.length();
    if dist <= 0.1 || dist >= 30.0 || (root_i && root_j) {
        return (Vec2::ZERO, Vec2::ZERO);
    }
    let push = d / dist * (30.0 - dist);
    match (root_i, root_j) {
        (true, false) => (Vec2::ZERO, push),
        (false, true) => (-push, Vec2::ZERO),
        _ => (-push / 2.0, push / 2.0),
    }
}
// klaim volley kipas: orb samping mage hanya mengklaim
// volley_fx (seperti burst/rantai), BUKAN volley_hit, supaya
// orb samping yang tiba duluan tidak mencuri target orb utama;
// orb utama + semua panah mengklaim volley_hit. Target terblokir
// bila volley_hit sama, atau (samping mage saja) volley_fx sama.
pub(crate) fn volley_claim_is_fx(main: bool, is_mage: bool) -> bool {
    is_mage && !main
}
pub(crate) fn volley_blocked(volley_hit: u32, volley_fx: u32,
        volley: u32, main: bool, is_mage: bool) -> bool {
    volley != 0 && (volley_hit == volley
        || (volley_claim_is_fx(main, is_mage)
            && volley_fx == volley))
}
// target burst/rantai: hidup, tidak di balik dinding, dan belum
// kena langsung maupun burst/rantai volley yang sama
pub(crate) fn mage_fx_eligible(volley_hit: u32, volley_fx: u32,
        volley: u32, blocked: bool, alive: bool) -> bool {
    alive && !blocked && (volley == 0
        || (volley_hit != volley && volley_fx != volley))
}
// elemen: 0 Api 1 Air 2 Petir 3 Tanah 4 Cahaya (siklus tombol
// Elemen/T). Warna + bentuk orb per elemen (render3d/preview):
// Api lidah naik, Air cincin gelombang, Petir zigzag, Tanah
// kubus batu rendah, Cahaya salib emas.
pub(crate) const ELEMENT_COUNT: u8 = 5;
pub(crate) const ELEMENTS: [(&str, &str, (f32, f32, f32)); 5] = [
    ("Api", "bara 1/3,6 dtk 4,8 dtk", (1.0, 0.45, 0.18)),
    ("Air", "kecepatan 35% 3,5 dtk + dorong", (0.30, 0.65, 1.0)),
    ("Petir", "rantai + stagger + kecepatan 55%", (0.85, 0.90, 1.0)),
    ("Tanah", "root 1 dtk + kecepatan 45% + stamina", (0.72, 0.52, 0.30)),
    ("Cahaya", "heal kena + bersih takut", (1.0, 0.88, 0.45)),
];
pub(crate) fn element_clamp(e: u8) -> u8 { e.min(ELEMENT_COUNT - 1) }
pub(crate) fn element_next(e: u8) -> u8 {
    (element_clamp(e) + 1) % ELEMENT_COUNT
}
// ganti elemen: buffer Skill + Elemen dibersihkan, elemen maju
// satu siklus. Buffer Skill lama tidak menyalakan elemen baru.
pub(crate) fn mage_element_switch(element: u8) -> (f32, f32, u8) {
    (0.0, 0.0, element_next(element))
}
pub(crate) fn element_name(e: u8) -> &'static str {
    ELEMENTS[element_clamp(e) as usize].0
}
pub(crate) fn element_col(e: u8) -> (f32, f32, f32) {
    ELEMENTS[element_clamp(e) as usize].2
}
// Shot.element: 0 = bukan orb mage, 1..=5 = elemen+1
pub(crate) fn shot_element(v: u8) -> Option<u8> {
    if (1..=ELEMENT_COUNT).contains(&v) { Some(v - 1) } else { None }
}
pub(crate) const ELEMENT_SWITCH_CD: f32 = 10.0; // spek user
pub(crate) const MAGE_HEAL_CD: f32 = 45.0; // spek user
// komitmen cast mage (skill/ganti elemen/heal): orb berikutnya
// ditahan 0,20 dtk, sama seperti pose skill_t-nya -- eksplisit
// di cooldown serangan, bukan hanya gerbang skill_t yang bisa
// dibersihkan transisi senjata/interior.
pub(crate) const MAGE_CAST_ATTACK_CD: f32 = 0.20;
pub(crate) const CAHAYA_HEAL_CD: f32 = 4.0; // heal-per-kena Cahaya
pub(crate) const MAGE_CHAIN_RANGE: f32 = 110.0;
pub(crate) const MAGE_CHAIN_DAMAGE: i32 = 1;
pub(crate) const TANAH_STAMINA: f32 = 20.0;
// heal tombol Heal/H: 30% HP maks (bulat ke atas), minimal 4;
// pendamping tidak punya HP sendiri jadi tidak ikut ter-heal.
// HP penuh = cast ditolak (cooldown tidak terbakar).
pub(crate) fn mage_heal_amount(max_hp: i32) -> i32 {
    ((max_hp.max(1) * 3 + 9) / 10).max(4)
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn mage_switch_ready(weapon: usize, buf: f32, cd: f32,
        blocking: bool, recover: f32, dash_t: f32,
        guard_break_t: f32, aboard: bool, fishing: bool,
        airborne: bool) -> bool {
    !fishing && !airborne
        && buff_cast_ready(weapon, 3, buf, cd, blocking, recover,
                    dash_t, guard_break_t, aboard)
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn mage_heal_ready(weapon: usize, buf: f32, cd: f32,
        hp: i32, max_hp: i32, blocking: bool, recover: f32,
        dash_t: f32, guard_break_t: f32, aboard: bool,
        fishing: bool, airborne: bool) -> bool {
    hp < max_hp && !fishing && !airborne
        && buff_cast_ready(weapon, 3, buf, cd, blocking,
        recover, dash_t, guard_break_t, aboard)
}
// release cast yang sudah dibayar FP (skill/heal/switch):
// efek keluar tanpa gerbang ulang -- blocking/dash/udara/
// mancing/HP-penuh yang muncul selama cast tidak boleh
// menahan buffer sampai bocor jadi cast kedua (FP dobel).
// Cukup senjata mage + buffer release + cooldown siap
// (cooldown sudah dicek saat cast mulai). Tekan Heal saat
// HP penuh SEBELUM cast tetap ditolak mage_heal_ready;
// HP keburu penuh selama cast = heal +0, fear bersih,
// cooldown terbakar (pemanggil, popup jujur).
pub(crate) fn mage_release_execute_ready(weapon: usize,
        buf: f32, cd: f32) -> bool {
    weapon == 3 && buf > 0.0 && cd <= 0.0
}
// heal aktual yang benar-benar masuk (popup/chip jujur saat
// HP hampir penuh): min(amount, ruang HP), tidak negatif
pub(crate) fn mage_heal_actual(hp: i32, max_hp: i32,
                               amount: i32) -> i32 {
    amount.min((max_hp - hp).max(0)).max(0)
}
// label chip cast mage jujur: perahu/mancing/udara = cast
// ditolak gerbang yang sama, jadi "—" bukan "siap" walau
// cooldown sudah habis
pub(crate) fn mage_chip_status(short: &str, cd: f32, aboard: bool,
        fishing: bool, airborne: bool, stamina: f32) -> String {
    if aboard || fishing || airborne || stamina <= 0.0 {
        format!("{short} —")
    }
    else if cd > 0.0 { format!("{short} cd {}d", timer_label(cd)) }
    else { format!("{short} siap") }
}
pub(crate) fn mage_heal_chip_label(cd: f32, aboard: bool,
        fishing: bool, airborne: bool, hp: i32,
        max_hp: i32, stamina: f32) -> String {
    if aboard || fishing || airborne || hp >= max_hp
        || stamina <= 0.0 {
        "Heal 30% (min 4) —".to_string()
    } else if cd > 0.0 {
        format!("Heal 30% (min 4) cd {}d", timer_label(cd))
    } else { "Heal 30% (min 4) siap".to_string() }
}
// tombol sentuh mage (6 skill elemen, 9 ganti elemen, 10
// Heal) yang cast-nya ditolak gerbang yang sama dengan chip:
// perahu/mancing/udara untuk ketiganya, HP penuh khusus Heal.
// Cakram tombol digelapkan + "—" (bukan tampak siap) walau
// cooldown sudah habis; senjata lain tidak ikut (gerbang
// mancing/udara/HP-penuh khusus mage).
#[allow(clippy::too_many_arguments)]
pub(crate) fn mage_touch_cast_blocked(btn: usize, weapon: usize,
        aboard: bool, fishing: bool, airborne: bool,
        hp: i32, max_hp: i32, stamina: f32) -> bool {
    weapon == 3 && ((matches!(btn, 6 | 9 | 10)
        && (aboard || fishing || airborne || stamina <= 0.0
            || (btn == 10 && hp >= max_hp)))
        // Serang mage = cast orb: FP 0 ikut digelapkan
        || (btn == 2 && stamina <= 0.0))
}
// label FP HUD: ceil supaya FP fraksional >0 (cast masih
// boleh) tidak tampil 0; tepat 0 tetap 0, nilai tak valid 0
pub(crate) fn mage_fp_label(stamina: f32) -> i32 {
    if stamina.is_finite() && stamina > 0.0 {
        stamina.ceil() as i32
    } else { 0 }
}
// stamina Tanah yang benar-benar masuk (popup jujur saat
// stamina hampir/penuh): min(+20, ruang stamina), tidak negatif
pub(crate) fn tanah_stamina_gain(stamina: f32) -> f32 {
    TANAH_STAMINA.min((STAMINA_MAX - stamina).max(0.0)).max(0.0)
}
// angka popup stamina Tanah: floor gain aktual, bukan round
// (gain 19,6 bukan "+20", gain 0,6 bukan "+1"); di bawah 1
// tidak ada popup/suara, stamina fraksionalnya tetap masuk
pub(crate) fn tanah_stamina_popup(gain: f32) -> Option<i32> {
    let n = gain.floor() as i32;
    (n >= 1).then_some(n)
}
// chip Rage saat mage terpasang: Rage hanya menguntungkan
// tombak/panah, mage tanpa Rage -- timer tetap ditampilkan
// (berguna bila ganti senjata sebelum habis) tapi dilabeli
// senjata lain supaya tidak dikira buff mage aktif
pub(crate) fn mage_rage_chip(rage_t: f32) -> Option<String> {
    (rage_t > 0.0).then(|| format!(
        "Rage (senjata lain) {}d", timer_label(rage_t)))
}
// efek orb per elemen: (durasi slow, faktor kecepatan, root)
pub(crate) fn mage_slow(element: u8) -> (f32, f32, f32) {
    match element_clamp(element) {
        1 => (3.5, 0.35, 0.0),  // Air: paling kuat + lama
        2 => (1.2, 0.55, 0.0),  // Petir: singkat, stagger-nya inti
        3 => (2.0, 0.45, 1.0),  // Tanah: root lalu slow
        _ => (0.0, 1.0, 0.0),   // Api burn, Cahaya heal
    }
}
// knockback orb per elemen (biasa, brute): Air mendorong jauh,
// Tanah hampir tidak (musuh ditahan di tempat oleh root)
pub(crate) fn mage_knockback(element: u8) -> (f32, f32) {
    match element_clamp(element) {
        1 => (280.0, 95.0),
        3 => (55.0, 18.0),
        _ => (120.0, 25.0),
    }
}
// jendela combo > cd orb terlama (2,08) + ruang tekan berikut
pub(crate) const MAGE_COMBO_WINDOW: f32 = 2.55;
#[derive(Clone, Copy)]
pub(crate) struct MageStepData {
    pub(crate) name: &'static str, pub(crate) unlock: i32,
    pub(crate) orbs: u8, pub(crate) spread: f32, // rad total kipas
    pub(crate) dmg_bonus: i32, // orb utama saja
    pub(crate) pierce: i32, // musuh tambahan ditembus; -1 = semua
    pub(crate) burst: f32, // radius AoE orb utama kena; 0 = tidak
    pub(crate) cd: f32, pub(crate) speed_mult: f32,
    pub(crate) snd_vol: f32,
}
pub(crate) const MAGE_COMBO: [MageStepData; 9] = [
    MageStepData { name: "Glintstone Pebble", unlock: 1, orbs: 1,
        spread: 0.0, dmg_bonus: 0, pierce: 0, burst: 0.0,
        cd: 1.45, speed_mult: 1.0, snd_vol: 0.55 },
    MageStepData { name: "Slicer Turun", unlock: 1, orbs: 1,
        spread: 0.0, dmg_bonus: 0, pierce: 0, burst: 0.0,
        cd: 1.40, speed_mult: 1.22, snd_vol: 0.58 },
    MageStepData { name: "Slicer Naik", unlock: 1, orbs: 1,
        spread: 0.0, dmg_bonus: 1, pierce: 0, burst: 0.0,
        cd: 1.65, speed_mult: 1.08, snd_vol: 0.72 },
    MageStepData { name: "Carian Piercer", unlock: 1, orbs: 3,
        spread: 0.26, dmg_bonus: 0, pierce: 0, burst: 0.0,
        cd: 2.08, speed_mult: 1.05, snd_vol: 0.76 },
    MageStepData { name: "Kembar Elemen", unlock: 5, orbs: 2,
        spread: 0.20, dmg_bonus: 0, pierce: 0, burst: 0.0,
        cd: 2.05, speed_mult: 1.0, snd_vol: 0.66 },
    MageStepData { name: "Hujan Mantra", unlock: 10, orbs: 3,
        spread: 0.26, dmg_bonus: 0, pierce: 1, burst: 0.0,
        cd: 1.65, speed_mult: 1.08, snd_vol: 0.74 },
    MageStepData { name: "Bintang Mantra", unlock: 15, orbs: 1,
        spread: 0.0, dmg_bonus: 2, pierce: -1, burst: 64.0,
        cd: 1.70, speed_mult: 1.25, snd_vol: 0.80 },
    MageStepData { name: "Gelombang Mantra", unlock: 20, orbs: 4,
        spread: 0.40, dmg_bonus: 0, pierce: 1, burst: 0.0,
        cd: 1.65, speed_mult: 1.05, snd_vol: 0.78 },
    MageStepData { name: "Mahkota Mantra", unlock: 25, orbs: 5,
        spread: 0.48, dmg_bonus: 1, pierce: -1, burst: 80.0,
        cd: 1.75, speed_mult: 1.12, snd_vol: 0.88 },
];
pub(crate) fn mage_step_data(step: u8) -> MageStepData {
    MAGE_COMBO[(step.min(COMBO_STEPS_MAX - 1)) as usize]
}
pub(crate) fn mage_main_orb(step: u8) -> u8 {
    mage_step_data(step).orbs / 2
}
// sudut orb kipas: utama selalu tepat di arah bidik (pola panah)
pub(crate) fn mage_orb_angle(step: u8, i: u8) -> f32 {
    let st = mage_step_data(step);
    if st.orbs <= 1 { 0.0 }
    else { (i as f32 - mage_main_orb(step) as f32)
        * st.spread / (st.orbs - 1) as f32 }
}
// damage orb: utama 1+bonus langkah+3/4 bonus level/upgrade
// (counter ditambah pemanggil, tetap penuh); samping dasar 1
// saja (kerumunan, bukan boss). Cd lambat + bara/lemah kecil
// menjaga DPS mage di bawah panah (dites Lv1/30 di bawah).
pub(crate) fn mage_orb_damage(step: u8, i: u8, bonus: i32) -> i32 {
    if i == mage_main_orb(step) {
        MAGE_DAMAGE + mage_step_data(step).dmg_bonus
            + bonus.max(0) * 3 / 4
    } else { MAGE_DAMAGE }
}
// kenaikan damage orb utama dari satu tingkat upgrade mage:
// bonus total (level+upgrade) masuk orb utama 3/4 (floor),
// jadi +1 upgrade tidak selalu +1 orb (bonus 0->1: orb +0,
// skill elemen tetap +1 penuh). Teks warung wajib menyebut
// angka ini, bukan "+1 damage" generik.
pub(crate) fn mage_upgrade_orb_gain(bonus_before: i32) -> i32 {
    let b = bonus_before.max(0);
    (b + 1) * 3 / 4 - b * 3 / 4
}
// DPS combo target tunggal mage kasus TERBAIK (elemen Api vs
// monster lemah Api): orb utama + bonus kelemahan fraksional
// per kena + satu orb samping (1+lemah) per langkah multi-orb
// (samping mengklaim volley_fx, utama tetap kena) + bara Api
// berkelanjutan 1/MAGE_BURN_TICK. Panah = damage utama
// full-draw / siklus (jeda 1,0 + tarik penuh 0,55 = 1,55 dtk).
#[cfg(test)]
pub(crate) fn mage_combo_dps(level: i32, bonus: i32,
        twohand: bool) -> f32 {
    let steps = combo_steps(level);
    let (mut dmg, mut cd) = (0.0f32, 0.0f32);
    for step in 0..steps {
        dmg += mage_orb_damage(step, mage_main_orb(step), bonus)
            as f32 + MAGE_WEAK_PER_HIT;
        if mage_step_data(step).orbs > 1 {
            dmg += MAGE_DAMAGE as f32 + MAGE_WEAK_PER_HIT;
        }
        // 2T cooldown x1,15 menurunkan DPS combo; rolling
        // tidak mengubah cooldown (DPS berkelanjutan sama)
        cd += mage_orb_cd(step, twohand, false);
    }
    dmg / cd + BURN_DAMAGE as f32 / MAGE_BURN_TICK
}
#[cfg(test)]
pub(crate) fn bow_combo_dps(level: i32, bonus: i32) -> f32 {
    let steps = combo_steps(level);
    let dmg: i32 = (0..steps).map(|step| bow_arrow_damage(
        step, bow_main_arrow(step), BOW_DRAW_FULL, bonus,
        false)).sum();
    dmg as f32 / (steps as f32 * (BOW_GAP + BOW_DRAW_FULL))
}
// DPS rotasi penuh target tunggal kasus TERBAIK mage: combo
// (mage_combo_dps, termasuk bara Api) + skill elemen terbaik
// diamortisasi cooldown-nya (damage + bonus + lemah fraksional;
// elemen non-Api kehilangan bara combo). Skill memutus combo di
// pemanggil, jadi ini taksiran ATAS mage -- hierarki yang lolos
// di sini aman. Ganti elemen (cd 10) untuk skill lain tidak
// mengalahkan mengulang elemen terbaik (Petir cd 8 tanpa ganti).
#[cfg(test)]
pub(crate) fn mage_full_rotation_dps(level: i32, bonus: i32,
        twohand: bool) -> f32 {
    let combo = mage_combo_dps(level, bonus, twohand);
    (0..ELEMENT_COUNT).map(|e| {
        let sk = mage_skill(e, level);
        combo - if e == 0 { 0.0 } else { BURN_DAMAGE as f32 / MAGE_BURN_TICK }
            + (mage_skill_damage(sk.dmg, bonus, twohand) as f32
               + MAGE_WEAK_PER_HIT) / sk.cd
    }).fold(0.0f32, f32::max)
}
// DPS rotasi penuh panah + Api (cd 18): combo full-draw +
// penggandaan panah utama selama buff 6 dtk (tembakan tiap
// 1,55 dtk: 4 tembakan Api per siklus) + burn Api (refresh tiap
// tembakan, ekor 3,2 dtk sesudah tembakan Api terakhir, tick
// 0,8). Tanpa Rage: Api saja sesuai pembanding hierarki.
#[cfg(test)]
pub(crate) fn bow_api_full_rotation_dps(level: i32, bonus: i32) -> f32 {
    let cycle = BOW_GAP + BOW_DRAW_FULL;
    let steps = combo_steps(level);
    let main_avg: f32 = (0..steps).map(|step| bow_arrow_damage(
        step, bow_main_arrow(step), BOW_DRAW_FULL, bonus,
        false) as f32).sum::<f32>() / steps as f32;
    let fire_shots = (BOW_FIRE_TIME / cycle).floor() + 1.0;
    let burn_dmg = (((fire_shots - 1.0) * cycle + BURN_TIME)
        / BURN_TICK).floor() * BURN_DAMAGE as f32;
    bow_combo_dps(level, bonus)
        + (fire_shots * main_avg + burn_dmg) / BOW_FIRE_CD
}
// skill elemen (tombol Skill/R/U): AoE radius = hitbox visual.
// Api/Petir menyambar klaster terpadat (pola petir lama), Air/
// Tanah/Cahaya berpusat di pemain (gelombang/gempa/nova).
// Varian baru TIAP 5 level (tier 0..6 = Lv1/5/10/15/20/25/30):
// nama berubah tiap tier, radius 96+8/tier (96..144), damage
// 3+tier/2 (3,3,4,4,5,5,6 +bonus), heal nova 2+tier/2, efek
// elemen x(1+0,125 tier). Cooldown PER ELEMEN (array di
// pemanggil, ganti elemen tidak berbagi cd): Api 10, Air 9,
// Petir 8 (lama), Tanah 11, Cahaya 12 dtk.
#[derive(Clone, Copy)]
pub(crate) struct MageSkill {
    pub(crate) name: &'static str, pub(crate) short: &'static str,
    pub(crate) cd: f32, pub(crate) radius: f32,
    pub(crate) dmg: i32, pub(crate) heal: i32,
    pub(crate) tier: u8, pub(crate) targeted: bool,
}
pub(crate) fn mage_skill_tier(level: i32) -> u8 {
    (level.max(1) / 5).min(6) as u8
}
pub(crate) fn mage_skill_mult(tier: u8) -> f32 {
    1.0 + 0.125 * tier.min(6) as f32
}
pub(crate) fn mage_skill(element: u8, level: i32) -> MageSkill {
    let e = element_clamp(element) as usize;
    let tier = mage_skill_tier(level);
    const NAMES: [[&str; 7]; 5] = [
        ["Meteor Api", "Meteor Membara", "Meteor Besar",
         "Meteor Ganda", "Hujan Meteor", "Hujan Membara",
         "Mahkota Meteor"],
        ["Ombak Air", "Ombak Deras", "Ombak Besar",
         "Ombak Ganda", "Tsunami Kecil", "Tsunami Besar",
         "Mahkota Ombak"],
        ["Petir", "Petir Menyambar", "Petir Besar",
         "Petir Ganda", "Badai Petir", "Badai Menggelegar",
         "Mahkota Petir"],
        ["Gempa Tanah", "Gempa Bergetar", "Gempa Besar",
         "Gempa Ganda", "Gempa Runtuh", "Gempa Dahsyat",
         "Mahkota Gempa"],
        ["Nova Cahaya", "Nova Terang", "Nova Besar",
         "Nova Ganda", "Nova Fajar", "Nova Mentari",
         "Mahkota Nova"],
    ];
    const SHORT: [&str; 5] = ["Meteor", "Ombak", "Petir", "Gempa", "Nova"];
    const CDS: [f32; 5] = [10.0, 9.0, 8.0, 11.0, 12.0];
    MageSkill {
        name: NAMES[e][tier as usize], short: SHORT[e],
        cd: CDS[e], radius: LIGHTNING_RADIUS + 8.0 * tier as f32,
        dmg: LIGHTNING_DAMAGE + (tier / 2) as i32,
        heal: if e == 4 { 2 + (tier / 2) as i32 } else { 0 },
        tier, targeted: e == 0 || e == 2,
    }
}

// ---- mage Souls: catalyst cast berkomitmen (angka agent) ----
// FP = pool stamina yang sama (bukan pool baru): orb 10+
// langkah, skill 24, heal 20, ganti elemen 6; dua tangan
// x1,30, rolling cast +6. Boleh cast selama FP/stamina >0;
// menyentuh 0 = exhausted (cast +25% lama, cooldown orb
// x1,45 seperti recovery pedang). Fase: anticipation
// 0..0,32 angkat catalyst, channel 0,32..release kumpul
// elemen, release = efek keluar (orb/skill/heal/elemen
// baru), recovery sampai 1; cancel ke guard/roll/lompat/
// Tas/panel/konteks hanya sesudah 82% (sebelumnya komitmen
// penuh: konteks/pintu/dialog/peta/pengaturan/mancing
// ditolak, transisi/teleport membersihkan cast). Orb
// berikut tetap menunggu cooldown orb-nya (cancel tidak
// memotong anti-spam).
pub(crate) const MAGE_CAST_ORB: u8 = 0;
pub(crate) const MAGE_CAST_SKILL: u8 = 1;
pub(crate) const MAGE_CAST_HEAL: u8 = 2;
pub(crate) const MAGE_CAST_SWITCH: u8 = 3;
pub(crate) const MAGE_CAST_NONE: u8 = 255;
pub(crate) const MAGE_CAST_ANTICIPATION_END: f32 = 0.32;
pub(crate) const MAGE_CAST_CANCEL_FRAC: f32 = 0.82;
pub(crate) const MAGE_ROLL_WINDOW: f32 = 0.45;
pub(crate) const MAGE_ROLL_FP: f32 = 6.0;
pub(crate) const MAGE_TWOHAND_CD_MULT: f32 = 1.15;
pub(crate) const MAGE_TWOHAND_EFFECT_MULT: f32 = 1.25;
pub(crate) fn mage_cast_release_frac(kind: u8) -> f32 {
    match kind { MAGE_CAST_SKILL => 0.62,
        MAGE_CAST_HEAL => 0.66,
        MAGE_CAST_SWITCH => 0.55, _ => 0.58 }
}
// durasi cast 1T: orb naik per langkah, skill/heal paling
// berkomitmen, switch paling singkat. 2T x1,22 (switch
// x0,85: dua tangan menyelaraskan elemen lebih cepat);
// rolling x0,55 (cooldown TIDAK ikut pendek, lihat
// mage_orb_cd); exhausted x1,25.
pub(crate) fn mage_cast_duration(kind: u8, step: u8,
        twohand: bool, rolling: bool, exhausted: bool) -> f32 {
    let base = match kind {
        MAGE_CAST_SKILL => 0.78, MAGE_CAST_HEAL => 0.92,
        MAGE_CAST_SWITCH => 0.46,
        _ => 0.52 + step.min(8) as f32 * 0.02,
    };
    base * if twohand {
            if kind == MAGE_CAST_SWITCH { 0.85 } else { 1.22 }
        } else { 1.0 }
        * if rolling { 0.55 } else { 1.0 }
        * if exhausted { 1.25 } else { 1.0 }
}
pub(crate) fn mage_fp_cost(kind: u8, step: u8,
        twohand: bool, rolling: bool) -> f32 {
    let base = match kind {
        MAGE_CAST_SKILL => 24.0, MAGE_CAST_HEAL => 20.0,
        MAGE_CAST_SWITCH => 6.0,
        _ => 10.0 + step.min(8) as f32,
    };
    base * if twohand { 1.30 } else { 1.0 }
        + if rolling { MAGE_ROLL_FP } else { 0.0 }
}
pub(crate) fn mage_cast_progress(remaining: f32, dur: f32)
    -> f32 {
    if !remaining.is_finite() || !dur.is_finite() || dur <= 0.0 {
        return 1.0;
    }
    (1.0 - remaining / dur).clamp(0.0, 1.0)
}
// fase: 0 anticipation, 1 channel, 2 recovery (release di
// batas 1->2); nilai tak valid = recovery selesai
pub(crate) fn mage_cast_phase(p: f32, kind: u8) -> u8 {
    if !p.is_finite() || p >= mage_cast_release_frac(kind) { 2 }
    else if p < MAGE_CAST_ANTICIPATION_END { 0 } else { 1 }
}
pub(crate) fn mage_cast_cancel_ready(p: f32) -> bool {
    !p.is_finite() || p >= MAGE_CAST_CANCEL_FRAC
}
// gerak selama cast (upper/lower: kaki strafe pelan, badan
// atas tetap bidik): heal berlutut hampir diam, switch
// paling mobile, 2T lebih berat, recovery lebih bebas.
pub(crate) fn mage_cast_move_scale(kind: u8, p: f32,
        twohand: bool) -> f32 {
    let p = if p.is_finite() { p.clamp(0.0, 1.0) } else { 1.0 };
    let base = match (kind, mage_cast_phase(p, kind)) {
        (MAGE_CAST_HEAL, 0 | 1) => 0.12,
        (MAGE_CAST_SWITCH, 0 | 1) => 0.45,
        (_, 0 | 1) => 0.32,
        (MAGE_CAST_HEAL, _) => 0.40,
        _ => 0.55,
    };
    base * if twohand { 0.85 } else { 1.0 }
}
// cooldown orb: 2T x1,15 lebih lambat (tukar efek/skill
// lebih kuat), exhausted x1,45; rolling TIDAK memotong.
pub(crate) fn mage_orb_cd(step: u8, twohand: bool,
        exhausted: bool) -> f32 {
    mage_step_data(step).cd
        * if twohand { MAGE_TWOHAND_CD_MULT } else { 1.0 }
        * if exhausted { EXHAUSTED_RECOVERY_MULT } else { 1.0 }
}
// dua tangan catalyst: skill +1 damage, efek elemen
// x1,25, burst orb +16 radius, heal +2 HP; orb utama
// TIDAK +damage (DPS combo tetap di bawah panah, dites).
pub(crate) fn mage_skill_damage(dmg: i32, bonus: i32,
        twohand: bool) -> i32 {
    dmg + bonus + if twohand { 1 } else { 0 }
}
pub(crate) fn mage_burst_radius(burst: f32, twohand: bool)
    -> f32 {
    if burst > 0.0 && twohand { burst + 16.0 } else { burst }
}
pub(crate) fn mage_heal_amount_two(max_hp: i32,
        twohand: bool) -> i32 {
    mage_heal_amount(max_hp) + if twohand { 2 } else { 0 }
}
pub(crate) fn mage_effect_mult(twohand: bool) -> f32 {
    if twohand { MAGE_TWOHAND_EFFECT_MULT } else { 1.0 }
}
// multiplier efek satu kena sebelum dua tangan: resist
// monster (0,5/1) x tier skill (1 orb). Dua tangan x1,25
// diterapkan TEPAT SEKALI di mage_effect_durations untuk
// burn+slow+root semua situs (orb/skill/burst/rantai,
// monster/NPC) -- jangan kalikan lagi di pemanggil/apply.
pub(crate) fn mage_effect_total(resist_scale: f32,
        tier_mult: f32) -> f32 {
    resist_scale.max(0.0) * tier_mult.max(0.0)
}
// durasi efek satu kena (bara, slow, root): total di atas
// lalu dua tangan x1,25 sekali. Bara: lantai satu tick
// ember_duration diterapkan SEBELUM x1,25 supaya bara
// tertahan dua tangan tetap persis 1,25x (3,6 -> 4,5),
// bukan tertelan lantai. Faktor kecepatan slow tak diskala.
pub(crate) fn mage_effect_durations(element: u8, mult: f32,
        twohand: bool) -> (f32, f32, f32) {
    let (slow, _, root) = mage_slow(element);
    let two = mage_effect_mult(twohand);
    let burn = if element_clamp(element) == 0 {
        ember_duration(mult, 1.0) * two
    } else { 0.0 };
    let k = mult.max(0.0) * two;
    (burn, slow * k, root * k)
}
// aksi pembatal/panel/konteks boleh jalan: tidak cast, atau
// cast sudah >=82% (aksi itu membatalkan recovery cast).
// Sebelum 82% konteks/pintu/dialog/peta/pengaturan/Tas/
// lompat ditolak -- cast tidak bocor menyeberang konteks.
pub(crate) fn mage_cast_action_allowed(kind: u8, p: f32)
    -> bool {
    kind == MAGE_CAST_NONE || mage_cast_cancel_ready(p)
}
// Rolling Cast: tekan Serang saat dash/roll atau <=0,45
// dtk sesudahnya = cast orb cepat (durasi x0,55). Cooldown
// orb harus sudah siap sebelum trigger dan tetap penuh
// sesudahnya (anti-spam tidak dipotong, pola Rolling Shot).
#[allow(clippy::too_many_arguments)]
pub(crate) fn rolling_cast_ready(window_t: f32, atk_buf: bool,
        cooldown: f32, stamina: f32, blocking: bool,
        guard_break_t: f32, aboard: bool, atk_gate: bool,
        locked: bool) -> bool {
    rolling_shot_ready(window_t, atk_buf, cooldown, stamina,
        blocking, guard_break_t, aboard, atk_gate, locked)
}
// pose badan cast per elemen+kind: Api condong depan
// agresif, Air twist mengalir, Petir tegak kaku, Tanah
// jongkok rendah, Cahaya tegak terbuka; heal berlutut
// (crouch dalam + broken=kneel), switch catalyst berputar.
pub(crate) fn souls_mage_pose(p: f32, kind: u8, element: u8,
        twohand: f32) -> SoulsPose {
    let two = if twohand.is_finite() {
        twohand.clamp(0.0, 1.0) } else { 0.0 };
    if !p.is_finite() || p < 0.0 {
        // stance catalyst siaga: sedikit rendah, orb di
        // samping depan, tangan kiri gestur terbuka
        return SoulsPose { sweep: 0.0, crouch: 0.05,
            twist: -0.14, step: 0.06, shield_back: 0.0,
            lean: 0.03, twohand: two, thrust: -1.0,
            broken: 0.0 };
    }
    let p = p.clamp(0.0, 1.0);
    let rel = mage_cast_release_frac(kind);
    // charge 0->1 selama anticipation+channel, lepas di
    // release lalu meluruh ke stance di recovery
    let charge = if p < rel {
        smooth01(p / rel)
    } else { 1.0 - smooth01((p - rel) / (1.0 - rel)) };
    let (twist_e, crouch_e, lean_e) = match element_clamp(element) {
        0 => (-0.30, 0.04, 0.20),  // Api: condong menyerang
        1 => (0.42, 0.02, 0.02),   // Air: twist mengalir
        2 => (-0.08, -0.02, -0.06), // Petir: tegak kaku
        3 => (-0.18, 0.14, 0.10),  // Tanah: jongkok rendah
        _ => (0.10, -0.03, -0.10), // Cahaya: tegak terbuka
    };
    let kneel = if kind == MAGE_CAST_HEAL {
        smooth01(p / 0.40)
            * (1.0 - smooth01((p - 0.78) / 0.22))
    } else { 0.0 };
    SoulsPose {
        sweep: charge,
        crouch: 0.05 + crouch_e * charge + 0.30 * kneel,
        twist: -0.14 + twist_e * charge
            + if kind == MAGE_CAST_SWITCH {
                0.55 * (p * std::f32::consts::TAU).sin()
                    * charge
              } else { 0.0 },
        step: 0.06 + 0.16 * charge - 0.10 * kneel,
        shield_back: -0.30 * charge, // kiri gestur ke depan
        lean: 0.03 + lean_e * charge - 0.16 * kneel,
        twohand: two, thrust: p, broken: kneel,
    }
}
// titik tangan cast (samping, depan, tinggi m): kanan
// catalyst, kiri gestur; 2T kiri ikut memegang catalyst.
// Beda per elemen: Api angkat tinggi depan, Air menyapu
// samping, Petir lurus ke target, Tanah rendah ke tanah,
// Cahaya dua tangan terbuka ke atas; heal berlutut angkat
// catalyst di atas kepala (miracle), switch berputar.
pub(crate) fn mage_cast_hands(p: f32, kind: u8, element: u8,
        twohand: f32) -> ((f32, f32, f32), (f32, f32, f32)) {
    let two = if twohand.is_finite() {
        twohand.clamp(0.0, 1.0) } else { 0.0 };
    let sp = souls_mage_pose(p, kind, element, two);
    let charge = sp.sweep;
    let idle_r = (0.36, 0.26, 1.02);
    let idle_l = (-0.30, 0.30, 1.02);
    if !p.is_finite() || p < 0.0 {
        let l = (idle_l.0 + (0.24 - idle_l.0) * two,
                 idle_l.1 + (0.20 - idle_l.1) * two,
                 idle_l.2 + (0.94 - idle_l.2) * two);
        return (idle_r, l);
    }
    let p = p.clamp(0.0, 1.0);
    let (mut r, mut l) = match kind {
        MAGE_CAST_HEAL => {
            // berlutut: catalyst diangkat dua tangan di
            // atas kepala saat release, turun di recovery
            let lift = smooth01(p / 0.66)
                * (1.0 - smooth01((p - 0.80) / 0.20));
            ((0.16, 0.18, 1.10 + 0.62 * lift - 0.30 * sp.broken),
             (-0.16, 0.18, 1.10 + 0.62 * lift - 0.30 * sp.broken))
        }
        MAGE_CAST_SWITCH => {
            // catalyst berputar mengelilingi badan, tangan
            // kiri membuka elemen baru di release
            let a = p * std::f32::consts::TAU;
            ((0.30 * a.cos(), 0.30 + 0.22 * a.sin(),
              1.28 + 0.18 * charge),
             (-0.34, 0.38, 1.08 + 0.30 * charge))
        }
        _ => {
            let (rx, rf, rh, lx, lf, lh) =
                match element_clamp(element) {
                0 => (0.30, 0.44, 1.52, -0.22, 0.30, 1.00),
                1 => (0.52, 0.20, 1.24, -0.48, 0.34, 1.30),
                2 => (0.14, 0.62, 1.34, -0.28, 0.18, 1.18),
                3 => (0.34, 0.36, 0.78, -0.30, 0.42, 0.72),
                _ => (0.24, 0.34, 1.62, -0.24, 0.34, 1.62),
            };
            let k = if kind == MAGE_CAST_SKILL {
                (charge * 1.15).min(1.0) } else { charge };
            ((idle_r.0 + (rx - idle_r.0) * k,
              idle_r.1 + (rf - idle_r.1) * k,
              idle_r.2 + (rh - idle_r.2) * k),
             (idle_l.0 + (lx - idle_l.0) * k,
              idle_l.1 + (lf - idle_l.1) * k,
              idle_l.2 + (lh - idle_l.2) * k))
        }
    };
    if two > 0.0 && kind != MAGE_CAST_HEAL {
        // kiri pindah ke catalyst dekat kanan (grip sama)
        let grip = (r.0 - 0.13, r.1 - 0.08, r.2 - 0.10);
        l = (l.0 + (grip.0 - l.0) * two,
             l.1 + (grip.1 - l.1) * two,
             l.2 + (grip.2 - l.2) * two);
        r.2 += 0.05 * two;
    }
    // ujung cast = stance idle persis (tanpa pop): heal/
    // switch tidak memakai charge untuk posisi tangan, jadi
    // blend keseluruhan pose ke idle dengan envelope yang
    // 0 di p=0 dan p=1, 1 di tengah cast
    let env = if kind == MAGE_CAST_HEAL {
        smooth01(p / 0.30)
            * (1.0 - smooth01((p - 0.80) / 0.20))
    } else { charge };
    let idle_l2 = (idle_l.0 + (0.24 - idle_l.0) * two,
                   idle_l.1 + (0.20 - idle_l.1) * two,
                   idle_l.2 + (0.94 - idle_l.2) * two);
    let blend = |a: (f32, f32, f32), b: (f32, f32, f32)| {
        (b.0 + (a.0 - b.0) * env, b.1 + (a.1 - b.1) * env,
         b.2 + (a.2 - b.2) * env)
    };
    (blend(r, idle_r), blend(l, idle_l2))
}

/// Fase bilah spektral Carian Slicer (H2 tebas turun, H3 tebas balik naik) untuk Catalyst mage.
pub(crate) fn mage_slicer_phase(atk: f32, mage_cast: f32, combo: u8)
    -> (bool, f32, f32) {
    let p = if mage_cast.is_finite() && mage_cast >= 0.0 {
        mage_cast.clamp(0.0, 1.0)
    } else if atk.is_finite() && atk >= 0.0 {
        atk.clamp(0.0, 1.0)
    } else {
        return (false, 0.0, 0.0);
    };
    if !matches!(combo % 4, 1 | 2) || p <= 0.08 || p >= 0.92 {
        return (false, 0.0, 0.0);
    }
    let k = smooth01((p - 0.08) / 0.84);
    let ang = if combo % 4 == 1 {
        -1.25 + (0.85 - (-1.25)) * k
    } else {
        0.85 + (-1.15 - 0.85) * k
    };
    let alpha = (smooth01((p - 0.08) / 0.18)
        * (1.0 - smooth01((p - 0.72) / 0.20))).clamp(0.0, 1.0);
    (true, ang, alpha)
}
// partikel cast cinematic per elemen (Codixel): gather
// menyempit ke catalyst, release pola elemen (Api lidah
// naik, Air cincin keluar, Petir zigzag, Tanah bongkah
// rendah, Cahaya salib), heal mote naik, switch cincin
// orbit. Rencana murni, cap preset sama pedang.
pub(crate) const MAGE_FX_GATHER: u8 = 0;
pub(crate) const MAGE_FX_RELEASE: u8 = 1;
#[allow(clippy::too_many_arguments)]
pub(crate) fn mage_fx_plan(phase: u8, center: Vec2, dir: Vec2,
        element: u8, kind: u8, twohand: bool, quality: u8,
        gather_dur: f32) -> Vec<SwordFxParticle> {
    if phase > MAGE_FX_RELEASE { return Vec::new(); }
    let dir = if dir.length_squared() > 0.001 {
        dir.normalize() } else { vec2(0.0, 1.0) };
    let side = vec2(-dir.y, dir.x);
    let base = if kind == MAGE_CAST_HEAL {
        (0.45, 1.0, 0.60)
    } else { element_col(element) };
    let base = if twohand {
        (base.0 * 0.65 + 0.35, base.1 * 0.65 + 0.35,
         base.2 * 0.65 + 0.35)
    } else { base };
    let mut out = Vec::with_capacity(48);
    let push = |out: &mut Vec<SwordFxParticle>, pos, vel,
                    life, alpha, fx| out.push(SwordFxParticle {
        pos, vel, life, color: (base.0, base.1, base.2, alpha),
        fx });
    if phase == MAGE_FX_GATHER {
        let n = sword_fx_count(
            if kind == MAGE_CAST_ORB { 13 } else { 18 }, quality);
        let dur = if gather_dur.is_finite() {
            gather_dur.clamp(0.08, 0.70) } else { 0.30 };
        let catalyst = center + dir * 30.0 + vec2(0.0, -18.0);
        for i in 0..n {
            let f = i as f32 / n as f32;
            let a = f * std::f32::consts::TAU
                + (i % 5) as f32 * 0.17;
            let r = 62.0 + (i * 37 % 10) as f32 * 3.0;
            let pos = center + vec2(a.cos(), a.sin() * 0.55) * r
                + vec2(0.0, 10.0);
            // pola elemen saat gather: Api naik, Tanah
            // rendah, Petir menyentak menyamping
            let lift = match element_clamp(element) {
                0 => -55.0, 3 => 18.0, 2 => -20.0, _ => -34.0 };
            push(&mut out, pos, (catalyst - pos) * (0.94 / dur)
                 + vec2(0.0, lift), dur, 0.60, FX_GATHER);
        }
        return out;
    }
    // release
    match kind {
        MAGE_CAST_HEAL => {
            let n = sword_fx_count(20, quality);
            for i in 0..n {
                let f = i as f32 / n as f32;
                let a = f * std::f32::consts::TAU;
                push(&mut out,
                     center + vec2(a.cos() * 34.0, 14.0),
                     vec2(a.cos() * 26.0, -135.0
                          - (i % 4) as f32 * 18.0),
                     0.55, 0.70, FX_IMPACT);
            }
        }
        MAGE_CAST_SWITCH => {
            let n = sword_fx_count(22, quality);
            for i in 0..n {
                let f = i as f32 / n as f32;
                let a = f * std::f32::consts::TAU;
                let radial = vec2(a.cos(), a.sin() * 0.55);
                let tangent = vec2(-radial.y, radial.x);
                push(&mut out, center + radial * 44.0,
                     tangent * 190.0 + vec2(0.0, -46.0),
                     0.42, 0.72, FX_TRAIL);
            }
        }
        _ => {
            let n = sword_fx_count(
                if kind == MAGE_CAST_SKILL { 26 } else { 18 },
                quality);
            for i in 0..n {
                let f = if n > 1 { i as f32 / (n - 1) as f32 }
                        else { 0.5 };
                let lane = (f - 0.5) * 2.0;
                let (pos, vel, life, fx) =
                    match element_clamp(element) {
                    0 => (center + dir * 30.0 + side * lane * 16.0,
                          dir * (120.0 + f * 80.0)
                              + vec2(0.0, -150.0 - f * 60.0),
                          0.42, FX_SPARK), // lidah api naik
                    1 => { let a = f * std::f32::consts::TAU;
                           let radial = vec2(a.cos(),
                                             a.sin() * 0.6);
                           (center + radial * 26.0,
                            radial * 210.0 + vec2(0.0, -30.0),
                            0.40, FX_TRAIL) } // cincin ombak
                    2 => { let jag = if i % 2 == 0 { 26.0 }
                                       else { -26.0 };
                           (center + dir * (26.0 + f * 90.0)
                                + side * jag * f,
                            dir * 320.0 + side * -jag * 3.0
                                + vec2(0.0, -70.0),
                            0.26, FX_SPARK) } // zigzag petir
                    3 => (center + dir * 24.0 + side * lane * 38.0
                              + vec2(0.0, 14.0),
                          dir * 70.0 + side * lane * 55.0
                              + vec2(0.0, -105.0),
                          0.50, FX_LEAF_DUST), // bongkah tanah
                    _ => { // salib cahaya: lengan tegak+melintang
                           let arm = if i % 2 == 0 {
                               vec2(0.0, lane * 52.0)
                           } else { side * lane * 52.0 };
                           (center + dir * 30.0 + arm,
                            dir * 150.0 + vec2(0.0, -80.0),
                            0.45, FX_IMPACT) }
                };
                push(&mut out, pos, vel, life, 0.72, fx);
            }
        }
    }
    out
}
// kena AoE skill/burst: dalam radius (batas termasuk) dan
// tidak di balik dinding (predikat shot_blocked pemanggil)
pub(crate) fn mage_aoe_hits(center: Vec2, radius: f32, pos: Vec2,
                            blocked: bool) -> bool {
    !blocked && (pos - center).length() <= radius
}
// root Tanah anti-lock: hanya orb utama/skill yang boleh root
// (pemanggil menyaring samping/burst/rantai). Root beruntun
// dalam jendela 6 dtk diminishing x1/x0,5/x0,25, sesudah root
// ada imun 2 dtk (immune_t dihitung sejak cast = root+2),
// boss/Ponggo root x0,4. Kembalikan (durasi root, immune_t
// baru, chain baru, chain_t baru); root 0 = ditolak imun.
pub(crate) fn mage_root_apply(dur: f32, boss: bool,
        immune_t: f32, chain: u8, chain_t: f32)
    -> (f32, f32, u8, f32) {
    if dur <= 0.0 || immune_t > 0.0 {
        return (0.0, immune_t, chain, chain_t);
    }
    let chain = if chain_t > 0.0 { chain } else { 0 };
    let factor = [1.0f32, 0.5, 0.25][chain.min(2) as usize]
        * if boss { 0.4 } else { 1.0 };
    let root = dur * factor;
    (root, root + 2.0, chain.saturating_add(1), 6.0)
}
pub(crate) fn mage_is_boss(kind: u8) -> bool {
    kind == MON_BOSS || kind == MON_PONGGO
}
// target rantai Petir: musuh lain terdekat dari yang kena,
// dalam MAGE_CHAIN_RANGE, disaring eligible SEBELUM terdekat
// dipilih (mayat/di balik dinding/sudah kena volley tidak
// boleh dipilih lalu membatalkan rantai); None bila sendirian
pub(crate) fn mage_chain_target(positions: &[Vec2], source: usize,
                                eligible: &[bool])
    -> Option<usize> {
    let from = *positions.get(source)?;
    positions.iter().enumerate()
        .filter(|&(i, p)| i != source
            && eligible.get(i).copied().unwrap_or(false)
            && (*p - from).length() <= MAGE_CHAIN_RANGE)
        .min_by(|a, b| (*a.1 - from).length()
            .partial_cmp(&(*b.1 - from).length())
            .unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, _)| i)
}
// kelemahan monster: tiap jenis lemah satu elemen (bonus
// FRAKSIONAL +0,25/kena lewat akumulator per monster, +1
// damage tiap 4 kena elemen lemah) dan tahan satu elemen lain
// (damage -1 lantai 1, durasi efek separuh). +1 penuh per kena
// membuat DPS mage+burn melewati panah di Lv1 maupun Lv30.
// Tabel ringan, ditampilkan popup Lemah/Tahan.
pub(crate) const MAGE_WEAK_PER_HIT: f32 = 0.25;
pub(crate) fn mage_weakness(kind: u8) -> (u8, u8) {
    // (lemah, tahan): Api0 Air1 Petir2 Tanah3 Cahaya4
    match kind {
        MON_BRUTE => (2, 3),   // slime brute: petir pecah, tanah tahan
        MON_BOAR => (0, 3),    // babi: api takut, tanah biasa
        MON_SNAKE => (0, 2),   // ular bambu: api, tahan petir
        MON_GOLEM | MON_BOSS => (1, 3), // batu: air erosi, tanah tahan
        MON_CRAB => (2, 1),    // kepiting basah: petir, tahan air
        MON_LEECH => (0, 1),   // lintah mangrove: api keringkan
        MON_HYENA => (3, 2),   // hyena cepat: root tanah
        MON_WOLF => (0, 3),    // serigala pinus: api
        MON_BAT => (4, 3),     // kelelawar gua: cahaya
        MON_JELLY => (2, 1),   // ubur basah: petir, tahan air
        MON_PONGGO => (4, 0),  // kuyang malam: cahaya, tahan api
        _ => (0, 1),           // slime: api, tahan air
    }
}
// relasi elemen vs monster: 1 lemah, -1 tahan, 0 netral
pub(crate) fn mage_relation(kind: u8, element: u8) -> i32 {
    let (weak, resist) = mage_weakness(kind);
    if element_clamp(element) == weak { 1 }
    else if element_clamp(element) == resist { -1 } else { 0 }
}
// damage elemen + akumulator kelemahan baru: lemah menambah
// 0,25, mencapai 1,0 = +1 damage dan akumulator berkurang 1;
// tahan -1 lantai 1 (akumulator tidak berubah); netral tetap
pub(crate) fn mage_element_damage(base: i32, kind: u8,
        element: u8, weak_acc: f32) -> (i32, f32) {
    match mage_relation(kind, element) {
        1 => {
            let acc = weak_acc.max(0.0) + MAGE_WEAK_PER_HIT;
            if acc >= 1.0 { (base + 1, acc - 1.0) }
            else { (base, acc) }
        }
        -1 => ((base - 1).max(1), weak_acc.max(0.0)),
        _ => (base, weak_acc.max(0.0)),
    }
}
// skala durasi efek: tahan = separuh, selain itu penuh
pub(crate) fn mage_effect_scale(kind: u8, element: u8) -> f32 {
    if mage_relation(kind, element) < 0 { 0.5 } else { 1.0 }
}
// skill petir lama: radius 3 blok (tile T=32 -> 96 unit) di
// klaster musuh terpadat dalam jangkauan; tidak ada musuh =
// di pemain. Kini kasus khusus skill Petir tier 0.
pub(crate) const LIGHTNING_RADIUS: f32 = 96.0;
pub(crate) const LIGHTNING_DAMAGE: i32 = 3;
// blocked = predikat garis sambaran yang sama dengan cek damage di
// main (shot_blocked): musuh di balik rumah yang tidak akan kena
// damage tidak boleh ikut dihitung memilih klaster.
pub(crate) const CLUSTER_CANDIDATE_LIMIT: usize = 24;
pub(crate) fn lightning_target_r(positions: &[Vec2], from: Vec2,
        range: f32, radius: f32,
        blocked: impl Fn(Vec2, Vec2) -> bool) -> Vec2 {
    // kandidat pusat diurut terdekat dulu, dibatasi 24 yang terlihat:
    // klaster jauh di luar batas tidak mengalahkan yang dekat, dan
    // hitungan O(n^2) tidak meledak di kerumunan besar. Anggota
    // klaster tetap dihitung dari semua posisi dalam radius.
    let mut cand: Vec<(f32, Vec2)> = positions.iter()
        .map(|&p| ((p - from).length(), p))
        .filter(|&(dist, _)| dist <= range).collect();
    cand.sort_by(|a, b| a.0.partial_cmp(&b.0)
        .unwrap_or(std::cmp::Ordering::Equal));
    let mut best: Option<(usize, f32, Vec2)> = None;
    let mut checked = 0usize;
    for (dist, p) in cand {
        if checked >= CLUSTER_CANDIDATE_LIMIT { break; }
        if blocked(from, p - vec2(0.0, 10.0)) { continue; }
        checked += 1;
        let hits = positions.iter()
            .filter(|&&q| (q - p).length() <= radius
                && !blocked(p, q - vec2(0.0, 10.0))).count();
        if best.map_or(true, |(h, d, _)| hits > h || (hits == h && dist < d)) {
            best = Some((hits, dist, p));
        }
    }
    best.map_or(from, |(_, _, p)| p)
}
#[cfg(test)]
pub(crate) fn lightning_target(positions: &[Vec2], from: Vec2, range: f32,
                               blocked: impl Fn(Vec2, Vec2) -> bool) -> Vec2 {
    lightning_target_r(positions, from, range, LIGHTNING_RADIUS, blocked)
}
// penanda audio parry ala Clair Obscur: denting berbunyi tepat
// PARRY_CUE_LEAD detik sebelum terjangan mendarat (jarak < 40), untuk
// monster apa pun -- satu ritme yang dihafal telinga: dengar denting,
// langsung tekan Parry. Lead 0,32 = jendela 0,22 + ruang reaksi 0,10,
// jadi tekan 0,10-0,32 dtk setelah bunyi tetap tertangkis.
pub(crate) const PARRY_CUE_LEAD: f32 = 0.32;
// cue yang terlambat karena throttle antar-musuh tidak boleh berbunyi
// sesudah serangan mendarat/melewati pemain: ritme yang diajarkan rusak.
// Di bawah lantai ini cue dilewati saja (terlalu mepet untuk ditekan).
pub(crate) fn parry_cue_due(eta: f32) -> bool { (0.10..=PARRY_CUE_LEAD).contains(&eta) }
pub(crate) fn monster_lunge_speed(kind: u8, lvl: i32) -> f32 {
    // ledakan serangan, bukan kecepatan jalan: dari jarak ancang
    // harus mendarat dalam durasi Lunge 0,42 dtk dan denting parry
    // 0,32 dtk tetap terpicu untuk terjangan dekat.
    (220.0 + (lvl.max(1) - 1) as f32 * 7.0).min(300.0)
        * monster_spec(kind).lunge
}
// ETA terjangan mendarat dari fisika lunge yang sebenarnya: kecepatan
// meluruh exp(-1,1t), jadi jarak tempuh = speed/1,1 * (1 - exp(-1,1t)).
// speed = kecepatan awal saat Windup, kecepatan saat ini saat Lunge.
pub(crate) fn parry_cue_eta(state: SlimeState, state_t: f32, dist: f32, kind: u8,
                 speed: f32) -> Option<f32> {
    let travel = (dist - 40.0).max(0.0);
    let ratio = 1.1 * travel / speed.max(1.0);
    if ratio >= 1.0 { return None; } // terjangan kehabisan tenaga sebelum kena
    let flight = -(1.0 - ratio).ln() / 1.1;
    match state {
        SlimeState::Windup => Some((windup_time(kind) - state_t).max(0.0) + flight),
        SlimeState::Lunge => Some(flight),
        _ => None,
    }
}
// cue hanya untuk terjangan yang benar-benar mengarah ke pemain: kalau
// pemain sudah menghindar jauh dari titik target, jangan bunyikan penanda
pub(crate) fn lunge_will_near(pos: Vec2, target: Vec2, player: Vec2) -> bool {
    let d = target - pos;
    let end = target + d.normalize_or_zero() * 40.0; // overshoot terjangan
    let seg = end - pos;
    let t = if seg.length_squared() < 1.0 { 0.0 }
        else { ((player - pos).dot(seg) / seg.length_squared()).clamp(0.0, 1.0) };
    (player - (pos + seg * t)).length() < 55.0
}
// variasi pitch denting kecil (audio-design: SFX berulang divariasi
// pitch/volume supaya tidak terasa mesin): 5 langkah +-3% (sekitar
// setengah semitone), cukup organik tapi penanda tetap langsung dikenali
// dan jarak nada slime/brute tetap jauh. Langkah 2 = pitch dasar.
pub(crate) fn cue_pitch_factor(step: usize) -> f32 {
    1.0 + (step.min(4) as f32 - 2.0) * 0.015
}
pub(crate) fn cue_sound_index(heavy: bool, step: usize) -> usize {
    let step = step.min(4);
    match (heavy, step) {
        (false, 2) => SND_CUE,
        (true, 2) => SND_CUE_BRUTE,
        (false, s) => SND_CUE_VAR + if s < 2 { s } else { s - 1 },
        (true, s) => SND_CUE_BRUTE_VAR + if s < 2 { s } else { s - 1 },
    }
}
// frekuensi denting per indeks suara (dasar + varian pitch), None = bukan cue
pub(crate) fn cue_freq(i: usize) -> Option<f32> {
    let (base, step) = match i {
        SND_CUE => (1568.0, 2),
        SND_CUE_BRUTE => (1046.5, 2),
        SND_CUE_VAR..=18 => (1568.0, if i - SND_CUE_VAR < 2 { i - SND_CUE_VAR } else { i - SND_CUE_VAR + 1 }),
        SND_CUE_BRUTE_VAR..=22 => (1046.5, if i - SND_CUE_BRUTE_VAR < 2 { i - SND_CUE_BRUTE_VAR } else { i - SND_CUE_BRUTE_VAR + 1 }),
        _ => return None,
    };
    Some(base * cue_pitch_factor(step))
}
// peringatan bahaya kontak (musuh aggro mendekat tanpa menerjang):
// bunyi hanya kalau damage kontak memang akan terjadi sebentar lagi --
// state Chase, pemain tidak kebal, jarak mendekat cukup cepat sampai
// kontak (<30) dalam ~0,45 dtk. Bukan penanda parry: artinya menjauh.
pub(crate) fn contact_cue_due(state: SlimeState, dist: f32, closing: f32, invuln: f32) -> bool {
    state == SlimeState::Chase && invuln <= 0.0 && dist > 34.0 && dist < 115.0
        && closing > 24.0 && (dist - 30.0) / closing <= 0.45
}
// ---- skill senjata: satu per senjata, cooldown sendiri-sendiri supaya
// ganti senjata bukan jalan pintas. Panah: auto-aim HANYA saat dilepas
// (arah dikunci + lead target), sesudah itu terbang lurus, tanpa homing.
// cooldown skill senjata lain; pedang memakai SWORD_SKILL_CD
// per skill (Tameng/Anti-Sihir), mage per elemen mage_skill
// (bukan di sini), indeks 0 tidak dipakai
pub(crate) fn skill_cooldown(weapon: usize) -> f32 {
    [SWORD_SKILL_CD, SPEAR_DASH_CD, BOW_FIRE_CD][weapon.min(2)]
}
// buffer input Skill (gamedev-input-systems, pola sama dengan atk_buf):
// tekan sesaat sebelum lepas block tidak hilang -- skill menyala begitu
// guard + recovery selesai. Jendela 0,35 dtk menutup recovery block
// 0,20 dtk, tapi menahan block lama tidak menyimpan skill basi.
pub(crate) const SKILL_BUFFER: f32 = 0.35;
pub(crate) fn skill_buffer_step(buf: f32, dt: f32, pressed: bool) -> f32 {
    if pressed { SKILL_BUFFER } else { (buf - dt).max(0.0) }
}
pub(crate) fn aim_direction(from: Vec2, target: Vec2, target_vel: Vec2, speed: f32) -> Vec2 {
    let dist = (target - from).length();
    let lead = target + target_vel * (dist / speed) * 0.8;
    (lead - from).normalize_or_zero()
}
// pendamping ala Atreus tidak memulai pertarungan: tembakan bantuan
// otomatis + stance hanya ke musuh yang sudah terlibat (bukan
// Wander yang santai). Volley tombol Bantu adalah perintah
// eksplisit pemain, jadi tetap boleh menarget musuh terlihat
// apa pun state-nya (utility di bawah yang memilih).
pub(crate) fn companion_engaged(state: SlimeState) -> bool {
    state != SlimeState::Wander
}
// posisi dukung pendamping hanya relatif musuh yang sudah terlibat:
// slime Wander yang santai di dekat pemain tidak membuat pendamping
// mengambil stance tempur/menghadapnya -- tanpa musuh terlibat ia
// mengikuti pemain seperti eksplorasi biasa (ala Atreus di luar tempur).
// input = query join Position+Ai (pos, state) urut spawn; hasil =
// indeks iterasi itu, pemanggil memetakannya ke Entity lewat storage Ai
// auto-aim senjata jarak jauh (panah + sihir, serangan biasa maupun skill):
// arah dikunci ke musuh terdekat dalam jangkauan + kerucut hadap yang
// terlihat (tidak tertutup rumah/pohon) HANYA saat dilepas, dengan lead
// gerakan target; sesudah itu proyektil terbang lurus, tanpa homing.
// Tidak ada target layak -> tembak ke arah hadap seperti biasa.
// input = query join Position+Velocity+Feedback (pos, vel,
// faktor kecepatan efektif aim_speed_factor) urut spawn; lead
// memakai kecepatan efektif: root 0, Air 0,35, Tanah 0,45,
// Petir/slow lama 0,55. Tanpa itu orb over-lead dan meleset
// dari musuh yang baru ia slow/root sendiri.
// hit proyektil terawal di segmen frame (physics-tuning CCD +
// game-feel: feedback kena di titik dampak, bukan di ujung segmen):
// fraksi segmen saat proyektil masuk radius musuh. Mulai di dalam
// radius = 0. None bila segmen tidak menyentuh lingkaran.
pub(crate) const PROJ_HIT_R: f32 = 22.0;
pub(crate) fn segment_circle_t(from: Vec2, to: Vec2, center: Vec2,
                               r: f32) -> Option<f32> {
    if !from.is_finite() || !to.is_finite() || !center.is_finite() {
        return None;
    }
    let oc = from - center;
    let c = oc.length_squared() - r * r;
    if c <= 0.0 { return Some(0.0); } // mulai di dalam radius musuh
    let d = to - from;
    let a = d.length_squared();
    if a <= 0.0 { return None; }
    let b = 2.0 * oc.dot(d);
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 { return None; }
    let t = (-b - disc.sqrt()) / (2.0 * a);
    if (0.0..=1.0).contains(&t) { Some(t) } else { None }
}
// musuh yang pertama kena di segmen, hanya bila pusatnya tidak di
// balik dinding (wall_t dari proj_wall_t; seri = musuh menang, dia
// menempel di muka dinding). Radius hit 22 bisa menjorok melewati
// muka dinding dari musuh yang menempel di sisi jauh: masuk radius
// sebelum dinding saja tidak cukup, proyeksi pusat di segmen juga
// harus tidak melewati dinding, kalau tidak musuh kena menembus
// rumah. Input (indeks storage Ai, pusat) supaya pemanggil bisa
// menyaring mayat (hp<=0 frame ini) tanpa menggeser indeks.
// faktor kecepatan efektif untuk lead: root diam total,
// slow memakai pow terkuat yang masih aktif (slot terpisah)
pub(crate) fn aim_speed_factor(slots: SlowSlots,
                               root_t: f32) -> f32 {
    if root_t > 0.0 { 0.0 } else { slow_factor(slots) }
}
// kandidat target dunia luar: di interior koordinat pemain lokal,
// monster/NPC global tidak boleh ikut auto-aim/preview/pendamping
// walau posisinya kebetulan berimpit angka. Interior = iterator kosong.
pub(crate) fn outdoor_candidates<T>(interior: bool,
        it: impl Iterator<Item = T>) -> impl Iterator<Item = T> {
    it.filter(move |_| !interior)
}
// NPC hostile untuk pusat klaster Api/Petir: state tempur 4..=7,
// atau bandit yang belum kabur/kesal (state <=1); warga damai
// (jalan/kerja/kabur/kesal) tidak pernah jadi pusat sambaran.
pub(crate) fn npc_cluster_hostile(state: u8, bandit: bool) -> bool {
    matches!(state, 4..=7) || (bandit && state <= 1)
}
// ganti fase jadwal ditunda selama NPC tempur (4..=7) / kabur (2):
// fase lama dipertahankan, sesudah tempur selesai fase baru diterapkan
// frame berikut -- tempur tidak ter-reset/teleport oleh jadwal.
pub(crate) fn npc_schedule_due(state: u8) -> bool {
    state != 2 && !matches!(state, 4..=7)
}
// pose skill menang atas ayunan slash: cast skill/buff menyalakan
// skill_t bersamaan slash, tanpa prioritas ini pose skill tak terlihat.
// Kembalikan (atk, skill) progres 0..1 atau -1.
pub(crate) fn skill_pose_priority(slash: f32, slash_dur: f32,
        skill_t: f32) -> (f32, f32) {
    if skill_t > 0.0 {
        (-1.0, (1.0 - skill_t / 0.20).clamp(0.0, 1.0))
    } else if slash > 0.0 && slash_dur > 0.0 {
        ((1.0 - slash / slash_dur).clamp(0.0, 1.0), -1.0)
    } else { (-1.0, -1.0) }
}
// kilat tepi instan skill Api/Air: damage AoE masuk frame cast,
// jadi tepi hitbox harus menyala frame yang sama (meteor/ombak
// visual menyusul), bukan menunggu cincin mengembang 0,38 dtk.
pub(crate) fn mage_edge_flash(element: u8) -> bool {
    element_clamp(element) <= 1
}
// gerbang serangan: skill mage yang cast frame ini menyalakan
// skill_t + cooldown serangan, jadi orb TIDAK ikut keluar frame
// yang sama (dulu skill+orb bersamaan = damage ganda gratis).
// Senjata lain tidak digerbang skill_t (buff pedang/tombak
// memang tidak memutus ayunan berikutnya).
pub(crate) fn attack_gate_open(weapon: usize, cooldown: f32,
        skill_t: f32) -> bool {
    cooldown <= 0.0 && (weapon != 3 || skill_t <= 0.0)
}
// preview kipas orb hanya saat idle DAN benar-benar bisa cast:
// cooldown serangan habis, tidak pose skill/serang, tidak
// block/pulih/dash/guard-break/perahu, dan tidak di balik
// dialog/overlay/judul (hidden: state bukan Play atau panel
// peta/toko/sosial/pengaturan/tas/suara/bantuan terbuka --
// cast ditolak pause lembut, kipas menjanjikan orb bohong).
#[allow(clippy::too_many_arguments)]
pub(crate) fn mage_preview_visible(weapon: usize, atk: f32,
        skill: f32, cooldown: f32, skill_t: f32, blocking: bool,
        recover: f32, dash_t: f32, guard_break_t: f32,
        aboard: bool, hidden: bool) -> bool {
    weapon == 3 && atk < 0.0 && skill < 0.0 && !aboard && !hidden
        && attack_gate_open(weapon, cooldown, skill_t)
        && !blocking && recover <= 0.0 && dash_t <= 0.0
        && guard_break_t <= 0.0
}
// banner naik level: bandingkan tier SEBELUM vs SESUDAH, bukan
// lvl % 5 -- lompat multi-level (mis. Lv4->11) menyeberang tier
// combo + skill mage tanpa mendarat tepat di kelipatan 5, dan
// unlock-nya tetap harus diumumkan. Multi-tier disebut jumlah
// combo barunya, nama yang ditampilkan tier tertinggi.
// Tanpa tier baru, mage tidak diklaim "damage +N" penuh: bonus
// level masuk orb utama 3/4 dari bonus total (level+upgrade,
// bisa +0) dan skill elemen penuh, jadi keduanya disebut
// apa adanya; bonus tidak berubah = "tetap", bukan +N lama.
pub(crate) fn level_up_banner(old_level: i32, new_level: i32,
        weapon: usize, element: u8, upgrade: i32) -> String {
    let crossed = combo_tier(new_level)
        .saturating_sub(combo_tier(old_level));
    if crossed == 0 {
        if weapon == 3 {
            let up = upgrade.max(0);
            let orb_gain = (level_damage_bonus(new_level) + up)
                * 3 / 4
                - (level_damage_bonus(old_level) + up) * 3 / 4;
            let skill_gain = level_damage_bonus(new_level)
                - level_damage_bonus(old_level);
            return if skill_gain > 0 {
                format!("LEVEL UP! Lv{} - HP maks {} - orb \
                         utama +{}, skill +{} (orb 3/4 bonus)",
                    new_level, max_hp(new_level),
                    orb_gain, skill_gain)
            } else {
                format!("LEVEL UP! Lv{} - HP maks {} - bonus \
                         orb/skill tetap (orb 3/4 bonus)",
                    new_level, max_hp(new_level))
            };
        }
        return format!("LEVEL UP! Lv{} - HP maks {} - damage +{}",
            new_level, max_hp(new_level),
            level_damage_bonus(new_level));
    }
    let idx = (combo_steps(new_level) - 1) as usize;
    let name = match weapon {
        0 => COMBO[idx].name,
        1 => SPEAR_COMBO[idx].name,
        2 => BOW_COMBO[idx].name,
        _ => MAGE_COMBO[idx].name,
    };
    let combo = if crossed > 1 {
        format!("{} Combo baru, terakhir {}", crossed, name)
    } else { format!("Combo baru: {}", name) };
    if weapon == 3
        && mage_skill_tier(new_level) > mage_skill_tier(old_level) {
        format!("LEVEL UP! Lv{} - {} + Skill {}!",
            new_level, combo,
            mage_skill(element, new_level).name)
    } else {
        format!("LEVEL UP! Lv{} - {} ({} langkah)!",
            new_level, combo, combo_steps(new_level))
    }
}
// antrean banner berprioritas: level-up (2) > quest/boss (1)
// > biasa (0). Dulu satu slot: quest selesai frame yang sama
// menimpa banner level-up (dan sebaliknya), salah satu hilang
// tanpa pernah terbaca. Kini yang lebih penting menyela dan
// yang tersela (bila penting) masuk antrean; yang setara/lebih
// rendah menunggu di antrean (maks 4, duplikat teks sama tidak
// dobel, yang terlemah/tertua dibuang saat penuh). Banner biasa
// di belakang yang penting hanya satu slot: yang terbaru
// menggantikan yang antre, jadi feedback basi tidak tampil
// berurutan sesudah banner penting habis.
pub(crate) const BANNER_NORMAL: u8 = 0;
pub(crate) const BANNER_IMPORTANT: u8 = 1; // quest/boss
pub(crate) const BANNER_LEVELUP: u8 = 2;
pub(crate) const BANNER_QUEUE_MAX: usize = 4;
pub(crate) fn banner_push(banner: &mut String, timer: &mut f32,
        prio: &mut u8,
        queue: &mut VecDeque<(String, f32, u8)>,
        text: String, dur: f32, new_prio: u8) {
    if *timer <= 0.0 {
        *banner = text; *timer = dur; *prio = new_prio;
        return;
    }
    if new_prio > *prio
        || (new_prio == BANNER_NORMAL && *prio == BANNER_NORMAL) {
        // sela: banner penting yang sedang tampil tidak hilang;
        // banner biasa menggantikan banner biasa (feedback
        // terbaru menang, tidak antre basi)
        if *prio > BANNER_NORMAL && new_prio > *prio {
            banner_enqueue(queue,
                (std::mem::take(banner), *timer, *prio));
        }
        *banner = text; *timer = dur; *prio = new_prio;
    } else if text != *banner {
        banner_enqueue(queue, (text, dur, new_prio));
    }
}
fn banner_enqueue(queue: &mut VecDeque<(String, f32, u8)>,
                  item: (String, f32, u8)) {
    // biasa terbaru menggantikan biasa yang antre (satu slot);
    // antrean penting/level-up tidak disentuh
    if item.2 == BANNER_NORMAL {
        queue.retain(|(_, _, p)| *p != BANNER_NORMAL);
    }
    if queue.iter().any(|(t, _, _)| *t == item.0) { return; }
    // urut prioritas turun, FIFO di prioritas yang sama
    let at = queue.iter().position(|(_, _, p)| *p < item.2)
        .unwrap_or(queue.len());
    queue.insert(at, item);
    while queue.len() > BANNER_QUEUE_MAX {
        // buang prioritas terendah paling belakang (tertua di
        // prioritas itu); banner penting tidak dibuang demi biasa
        let drop_at = queue.iter().enumerate()
            .min_by_key(|(_, (_, _, p))| *p)
            .map(|(i, _)| i).unwrap_or(0);
        queue.remove(drop_at);
    }
}
// timer banner jalan; habis = banner antrean berikutnya tampil
pub(crate) fn banner_tick(banner: &mut String, timer: &mut f32,
        prio: &mut u8,
        queue: &mut VecDeque<(String, f32, u8)>, dt: f32) {
    *timer = (*timer - dt).max(0.0);
    if *timer <= 0.0 {
        if let Some((text, dur, p)) = queue.pop_front() {
            *banner = text; *timer = dur; *prio = p;
        } else { *prio = BANNER_NORMAL; }
    }
}
// penanda visual partikel eksplisit (ecs::Tint.fx): baut petir
// dan meteor digambar vertikal di anchor targetnya, bukan
// ditebak dari vel/tint cincin (tebakan lama tidak pernah cocok
// -> bolt/meteor jadi jejak di tanah). Kembalikan (x, z, y)
// meter: z = anchor (tanah target), y = tinggi dari selisih
// map-y partikel ke anchor. Partikel biasa: z = map-y, y dari
// kecepatan vertikal seperti semula.
pub(crate) const FX_NONE: u8 = 0;
pub(crate) const FX_BOLT: u8 = 1;
pub(crate) const FX_METEOR: u8 = 2;
pub(crate) fn fx_particle_xyz(fx: u8, pos: Vec2, anchor: Vec2,
        vel: Vec2, tile: f32) -> (f32, f32, f32) {
    if fx == FX_BOLT || fx == FX_METEOR {
        (pos.x / tile, anchor.y / tile,
         ((anchor.y - pos.y) / tile).clamp(0.1, 6.0))
    } else if (FX_GATHER..=FX_IMPACT).contains(&fx) {
        // tinggi tetap per jenis: vel.y bidang peta tidak boleh
        // membuat busur naik/tenggelam ikut arah kompas.
        let y = match fx {
            FX_GATHER => 1.20, FX_TRAIL => 1.10,
            FX_SPARK => 1.25, FX_LEAF_DUST => 0.25,
            _ => 1.10,
        };
        (pos.x / tile, pos.y / tile, y)
    } else {
        (pos.x / tile, pos.y / tile,
         (1.0 + (-vel.y).max(0.0) / 300.0
             - vel.y.max(0.0) / 650.0).clamp(0.15, 2.3))
    }
}
// partikel meteor i dari n: mulai miring di atas target,
// kecepatan dihitung supaya MENDARAT tepat di anchor target
// saat umurnya habis (gravitasi partikel dikompensasi, pola
// mage_air_wave_vel), umur berjenjang jadi ekor meteor
// menyusul mendarat satu-satu. Dulu vel tetap (-160,260) umur
// 0,34 untuk semua: partikel tertinggi masih ~47 unit di atas
// tanah saat hilang di udara, dan x-nya tidak sampai anchor.
pub(crate) fn meteor_particle(target: Vec2, i: usize, n: usize)
    -> (Vec2, Vec2, f32) {
    let f = i as f32 / n.max(1) as f32;
    let pos = target + vec2(90.0 * (1.0 - f), -150.0 * (1.0 - f));
    let life = 0.34 - 0.18 * f;
    let vel = (target - pos) / life
        - vec2(0.0, PARTICLE_GRAVITY * life / 2.0);
    (pos, vel, life)
}
// pudar meteor dekat tanah (y meter dari fx_particle_xyz):
// penuh di >=0,5 m, menyusut+meredup ke 0,15 di tanah --
// mendarat terbaca sebagai menyentuh tanah, bukan hilang
// mendadak di udara / kubus penuh menembus lantai.
pub(crate) fn meteor_fade(y_m: f32) -> f32 {
    (y_m / 0.5).clamp(0.15, 1.0)
}
pub(crate) fn mage_edge_flash_point(center: Vec2, radius: f32,
        i: usize, n: usize) -> Vec2 {
    let a = i as f32 * std::f32::consts::TAU / n.max(1) as f32;
    center + vec2(a.cos(), a.sin()) * radius
}
// gravitasi partikel ECS (ecs::particle_system): satu sumber
// supaya kompensasi visual di bawah tidak basi diam-diam
pub(crate) const PARTICLE_GRAVITY: f32 = 260.0;
// kecepatan partikel ombak Air: mulai 0,55R, berhenti tepat di
// radius hitbox R sesudah 0,38 dtk. Komponen vertikal awal
// mengompensasi gravitasi partikel (1/2 g t^2) supaya ujung
// ombak tidak melorot melewati AoE di sisi selatan / kurang di
// utara; tanpa ini visual != hitbox.
pub(crate) fn mage_air_wave_vel(dir: Vec2, radius: f32) -> Vec2 {
    dir * (radius * 0.45 / 0.38)
        - vec2(0.0, PARTICLE_GRAVITY * 0.38 / 2.0)
}
// stagger Petir ke NPC: was_windup ditangkap SEBELUM hurt_npc
// (hurt menimpa state ancang 6 -> kejar 5, jadi cek state
// sesudah hurt tidak pernah stagger). NPC yang menyerah/kabur
// (state 2 sesudah hurt) tidak ditarik balik ke tempur.
// dorongan Air ke NPC (orb + skill Ombak): NPC ter-root Tanah
// tidak digeser sama sekali, pola hurt_npc/separasi monster.
// Skill Ombak dulu mendorong pos langsung tanpa cek root.
pub(crate) fn npc_air_push_allowed(root_t: f32) -> bool {
    root_t <= 0.0
}
pub(crate) fn npc_petir_stagger(was_windup: bool, state: u8,
                                timer: f32) -> (u8, f32) {
    if was_windup && state != 2 {
        (7, timer.max(0.75))
    } else { (state, timer) }
}
// tujuan jadwal NPC: bandit TIDAK ikut jadwal desa -- selalu
// kembali ke titik sergapan (ambush) tempat ia spawn, bukan
// pasar/masjid/rumah warga. Warga biasa ke tujuan aktivitasnya.
pub(crate) fn npc_schedule_target(bandit: bool, ambush: Vec2,
                                  village: Vec2) -> Vec2 {
    if bandit { ambush } else { village }
}
// reset jadwal NPC jauh: >95 tile dari pemain, NPC
// kabur/kesal/tempur tidak disimulasikan (LOD) -- tanpa reset
// ia membeku di state itu selamanya (kesal state 3 timernya
// tidak pernah jalan di LOD jauh) dan fase jadwalnya basi.
// Tepat 95 tile masih disimulasikan normal, batas eksklusif.
pub(crate) const NPC_FAR_RESET_DIST: f32 = 95.0 * 32.0;
pub(crate) fn npc_far_combat_reset(state: u8, dist: f32) -> bool {
    dist > NPC_FAR_RESET_DIST
        && matches!(state, 2..=7)
}
// hasil satu NPC kena serangan pemain (untuk ringkasan AoE):
// reputasi yang BENAR-BENAR turun (fresh + bukan bandit,
// terpotong lantai -20 di pemanggil), bukan klaim generik.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct NpcHitOutcome {
    pub(crate) bandit: bool,
    pub(crate) surrendered: bool,
    pub(crate) rep_loss: i32,
}
// ringkasan feedback NPC satu cast AoE (skill elemen /
// burst+rantai orb): berapa warga/bandit kena, berapa
// menyerah, total reputasi turun. Satu banner + satu suara
// per cast, bukan banner+suara per NPC (spam antrean/suara
// tumpang) dan bukan diam soal reputasi burst/rantai.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct NpcHitSummary {
    pub(crate) villagers: i32,
    pub(crate) bandits: i32,
    pub(crate) surrendered: i32,
    pub(crate) rep_loss: i32,
}
impl NpcHitSummary {
    pub(crate) fn add(&mut self, o: NpcHitOutcome) {
        if o.bandit { self.bandits += 1; }
        else { self.villagers += 1; }
        if o.surrendered { self.surrendered += 1; }
        self.rep_loss += o.rep_loss.max(0);
    }
    pub(crate) fn any(&self) -> bool {
        self.villagers + self.bandits > 0
    }
    // teks banner ringkasan; None = tidak ada NPC kena.
    // Reputasi hanya disebut bila benar-benar turun.
    pub(crate) fn banner(&self) -> Option<String> {
        if !self.any() { return None; }
        let mut parts: Vec<String> = Vec::new();
        if self.villagers > 0 {
            parts.push(format!("{} warga kena", self.villagers));
        }
        if self.bandits > 0 {
            parts.push(format!("{} bandit kena", self.bandits));
        }
        if self.surrendered > 0 {
            parts.push(format!("{} menyerah/kabur",
                               self.surrendered));
        }
        if self.rep_loss > 0 {
            parts.push(format!("reputasi desa -{}",
                               self.rep_loss));
        }
        Some(format!("{}!", parts.join(", ")))
    }
}
// ringkasan NPC kipas orb SATU frame: orb utama+samping (dan
// burst/rantai orb utama) yang kena warga/bandit dalam frame
// yang sama digabung jadi satu banner + total reputasi turun.
// Dulu hanya kena pertama yang diumumkan (hit_snd_done), kena
// berikutnya -- termasuk reputasinya -- diam. NPC yang sama
// kena dua orb frame itu (samping lalu utama) dihitung sekali;
// reputasi tetap dijumlah apa adanya (kena kedua biasanya 0
// karena flash), menyerah dihitung sekali walau baru kena kedua.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct NpcFanSummary {
    summary: NpcHitSummary,
    seen: Vec<usize>,
    surrendered_seen: Vec<usize>,
}
impl NpcFanSummary {
    pub(crate) fn add(&mut self, idx: usize, o: NpcHitOutcome) {
        if self.seen.contains(&idx) {
            self.summary.rep_loss += o.rep_loss.max(0);
            if o.surrendered
                && !self.surrendered_seen.contains(&idx) {
                self.surrendered_seen.push(idx);
                self.summary.surrendered += 1;
            }
            return;
        }
        self.seen.push(idx);
        if o.surrendered { self.surrendered_seen.push(idx); }
        self.summary.add(o);
    }
    pub(crate) fn banner(&self) -> Option<String> {
        self.summary.banner()
    }
}
// satu pintu aim: kerucut hadap KARAKTER di semua mode
// (revisi user: hit bukan menghadap kamera); bahu/
// crosshair tidak lagi menggeser arah proyektil.
pub(crate) fn aim_direction_mode(
        mode: u8,
        slimes: impl Iterator<Item = (Vec2, Vec2, f32)>,
        from: Vec2, facing: Vec2, speed: f32,
        range: f32, orbit_dot: f32,
        shoulder_off: Vec2) -> Vec2 {
    let _ = (mode, shoulder_off);
    auto_aim_direction(slimes, from, facing, speed,
                       range, orbit_dot)
}
// kandidat klaster skill mage targeted TPS: hanya yang
// di kerucut crosshair dot >= TPS_AIM_DOT dari asal
// sinar hero+bahu (skill tidak menyambar klaster di
// belakang/samping yang tidak dibidik).
pub(crate) fn tps_cluster_filter(positions: &[Vec2],
                                 from: Vec2, facing: Vec2,
                                 shoulder_off: Vec2)
    -> Vec<Vec2> {
    let f = facing.normalize_or_zero();
    if f == Vec2::ZERO { return Vec::new(); }
    let ray = from + shoulder_off;
    positions.iter().copied().filter(|&p| {
        let to = p - vec2(0.0, 10.0) - ray;
        let d = to.length();
        d >= 1.0 && (to / d).dot(f) >= TPS_AIM_DOT
    }).collect()
}
pub(crate) fn auto_aim_direction(slimes: impl Iterator<Item = (Vec2, Vec2, f32)>,
                      from: Vec2, facing: Vec2, speed: f32,
                      range: f32, min_dot: f32) -> Vec2 {
    let mut best: Option<(f32, Vec2)> = None;
    for (pos, vel, factor) in slimes {
        let center = pos - vec2(0.0, 10.0);
        let to = center - from;
        let dist = to.length();
        if dist < 1.0 || dist > range { continue; }
        if (to / dist).dot(facing) < min_dot { continue; } // di luar kerucut
        // yang tidak lebih dekat dari best tidak mungkin menang:
        // lewati raycast dindingnya (seri = yang pertama tetap menang)
        if best.map_or(false, |(d, _)| dist >= d) { continue; }
        if shot_blocked(from, center) { continue; } // tertutup rumah/pohon
        best = Some((dist, aim_direction(from, center,
            vel * factor, speed)));
    }
    match best {
        Some((_, dir)) if dir != vec2(0.0, 0.0) => dir,
        _ => facing,
    }
}

// radius cincin efek visual: mengembang 18 -> radius target
// tepat di akhir umur 0,38 dtk, tidak pernah melewati radius
// hitbox AoE (skill/burst) yang dibawanya
pub(crate) fn ring_radius(age: f32, radius: f32) -> f32 {
    let f = (age / 0.38).clamp(0.0, 1.0);
    (18.0 + f * (radius - 18.0)).min(radius)
}
// ---- lompat (gamedev-game-feel/input): busur parabola murni,
// tinggi ~0,89 m, udara ~0,74 dtk: cukup melewati pagar/sumur
// rendah, tidak cukup menembus rumah/air. Buffer 0,12 dtk di
// pemanggil supaya ketuk sesaat sebelum mendarat tetap lompat.
pub(crate) const JUMP_V: f32 = 4.8; // m/dtk
pub(crate) const JUMP_G: f32 = 13.0; // m/dtk^2
pub(crate) fn jump_step(z: f32, v: f32, dt: f32) -> (f32, f32, bool) {
    if z <= 0.0 && v <= 0.0 { return (0.0, 0.0, false); }
    let v = v - JUMP_G * dt;
    let z = z + v * dt;
    if z <= 0.0 { (0.0, 0.0, true) } else { (z, v, false) }
}
pub(crate) fn jump_can(grounded: bool, blocking: bool,
        guard_break: bool, aboard: bool, dialog: bool,
        dashing: bool) -> bool {
    grounded && !blocking && !guard_break && !aboard && !dialog
        && !dashing
}
// ---- NPC bisa menyerang (gamedev-game-ai FSM): state warga
// 4 peringatan -> 5 kejar -> 6 ancang (telegraph) -> 7 pulih;
// HP rendah = kabur (2). Anak tidak pernah menyerang; penjaga
// masjid (role 3) membela desa lebih cepat. Damage NPC 1
// (bandit 2 sesekali di pemanggil): pemain 10 HP tahan lama,
// block chip tetap 1, parry membalas 2 seperti ke slime.
pub(crate) fn npc_should_defend(provoke: u8, rep: i32, role: usize,
        age: u8) -> bool {
    age != 1 && (provoke >= 2 || rep <= -12
        || (role == 3 && provoke >= 1))
}
// jeda aggro sesudah kejar stuck menyerah: NPC tenang di
// state 0 tapi pemain masih di jarak/LOS pemicu yang sama,
// tanpa jeda peringatan langsung terpicu lagi dan loop
// stuck berulang. Dipukul (hurt_npc) tetap langsung kejar:
// jeda hanya menggerbangi pemicu peringatan jarak ini.
pub(crate) const NPC_AGGRO_CD: f32 = 12.0;
// pemicu peringatan (state 4): bandit <270, warga membela
// diri <170, LOS bebas, aggro_cd habis. Batas jarak
// eksklusif, tepat cd 0 = boleh memperingatkan lagi.
pub(crate) fn npc_warning_trigger(bandit: bool, dist: f32,
        should_defend: bool, los_clear: bool,
        aggro_cd: f32) -> bool {
    aggro_cd <= 0.0 && los_clear
        && ((bandit && dist < 270.0)
            || (!bandit && dist < 170.0 && should_defend))
}
// anti-stuck warga berbasis PROGRES ke tujuan (game-ai: gagal
// bila <0,5 unit progres dalam jendela waktu), bukan berbasis
// gerak: meluncur di dinding rumah tetap bergerak tapi tidak
// pernah tiba, deteksi lama (diam 6 dtk) tidak pernah menyerah.
// Progres = jarak terbaik membaik >=16 unit (setengah tile);
// tanpa progres 8 dtk (cukup untuk memutari rumah 7-10 m pada
// 1,25 m/dtk) = menyerah. Kembalikan (best, stuck, menyerah).
pub(crate) fn stuck_step(best: f32, stuck: f32, dist: f32,
        dt: f32) -> (f32, f32, bool) {
    // overlay dt=0: ingatan anti-stuck membeku utuh
    if !dt.is_finite() || dt <= 0.0 {
        return (best, stuck, false);
    }
    if dist < best - 16.0 {
        (dist, 0.0, false)
    } else {
        let stuck = stuck + dt;
        (best, stuck, stuck > 8.0)
    }
}
// masuk kejar (5) dari state lain mana pun (peringatan 4,
// ancang terhalang 6, pulih 7, kena pukul langsung): ingatan
// anti-stuck jadwal lama tidak boleh ikut -- best_dist kecil
// basi membuat progres kejar tidak pernah tercatat dan NPC
// menyerah seketika; stuck_t basi sebaliknya. Tetap di 5
// (termasuk kena pukul saat sudah kejar) = ingatan utuh,
// progres/no-progress terakumulasi apa adanya.
pub(crate) fn npc_stuck_entry(prev: u8, next: u8, best: f32,
        stuck: f32) -> (f32, f32) {
    if next == 5 && prev != 5 {
        (f32::INFINITY, 0.0)
    } else {
        (best, stuck)
    }
}
// kesabaran kejar (state 5) saat garis pandang terhalang:
// timer state 5 = sisa kesabaran ini, bukan timer ancang.
// LOS kembali = penuh lagi; habis terhalang = menyerah (0),
// bukan mengejar menembus dinding selamanya.
pub(crate) const NPC_LOS_PATIENCE: f32 = 4.0;
pub(crate) fn npc_combat_step(state: u8, timer: f32, dt: f32,
        dist: f32, hp: i32, max_hp: i32,
        los_blocked: bool) -> (u8, f32, bool) {
    // overlay dt=0 membeku; dinding memutus ancang/pukulan:
    // terhalang = tetap kejar (5) selama kesabaran LOS masih
    // ada, tidak ancang/menyerang menembus rumah/pohon
    // (los_blocked dari shot_blocked)
    if !dt.is_finite() || dt <= 0.0 {
        return (state, timer, false);
    }
    if hp * 4 <= max_hp { return (2, 3.2, false); } // kalah: kabur
    let t = timer - dt;
    match state {
        4 if t <= 0.0 => (5, NPC_LOS_PATIENCE, false),
        5 if dist > 420.0 => (0, 0.0, false), // pemain pergi: tenang
        5 if dist <= 48.0 && !los_blocked => (6, 0.45, false),
        5 if los_blocked && t <= 0.0 => (0, 0.0, false),
        5 if los_blocked => (5, t, false),
        5 => (5, NPC_LOS_PATIENCE, false), // LOS kembali: reset
        6 if los_blocked => (5, NPC_LOS_PATIENCE, false),
        6 if t <= 0.0 => (7, 0.75, dist <= 62.0),
        7 if t <= 0.0 => (5, NPC_LOS_PATIENCE, false),
        _ => (state, t.max(0.0), false),
    }
}
// transisi tick DoT burn/bara ke NPC (state, timer,
// retreat_pending): damai (0/1) kabur; bandit yang sedang
// mundur (state 2 + retreat_pending) kena tick = menyerah
// seperti pukulan langsung (pending dibersihkan, tidak
// sembuh+melawan lagi di akhir mundur). State 2 menyerah/
// 3 kesal/4-7 tempur tidak di-retrigger tick berikutnya.
pub(crate) fn npc_dot_transition(state: u8, timer: f32,
        bandit: bool, retreat_pending: bool) -> (u8, f32, bool) {
    if state <= 1 || (bandit && retreat_pending && state == 2) {
        (2, 3.2, false)
    } else {
        (state, timer, false)
    }
}
// hewan ambient: terlihat penuh sampai 26 m, menyusut halus
// 26-30 m (bukan hilang mendadak saat mendekat/menjauh).
pub(crate) fn animal_fade(dist_m: f32) -> f32 {
    ((30.0 - dist_m) / 4.0).clamp(0.0, 1.0)
}

// gerbang Rage per senjata: hanya tombak (1) dan panah (2)
pub(crate) fn rage_weapon_ok(weapon: usize) -> bool {
    weapon == 1 || weapon == 2
}
// keputusan cap anti-dobel penetrasi: indeks tulis berikut
// atau None bila cap 32 tercapai (panah berhenti)
pub(crate) fn pierce_cap_index(hits_done: usize) -> Option<usize> {
    if hits_done < 32 { Some(hits_done) } else { None }
}

// ---- upgrade AI NPC (game-ai + utility): helper murni,
// deterministik, cap tetangga/kandidat di pemanggil. FSM
// lama tetap: warga 0 jalan 1 kerja 2 kabur 3 kesal
// 4 peringatan 5 kejar 6 ancang 7 pulih; berteduh/reaksi
// sosial hanya menimpa gerak state 0/1, bukan state baru,
// supaya sapa/quest/toko tetap terjangkau di luar ruangan.
pub(crate) const NPC_SEP_R: f32 = 44.0;
// separasi warga: dorongan posisi per frame menjauhi tetangga
// <44 unit (plaza/kerja tidak menumpuk), maks 24 tetangga
// dekat yang dihitung; berimpit persis dipecah sudut indeks
// deterministik, bukan RNG. Hasil dibatasi 38 unit/dtk dan
// dt di-cap 0,45 dtk = cap sim_acc_dt: cap lama 0,05 membuat
// warga Far (langkah tiap 8 frame, vdt 0,133) hanya terdorong
// ~14 unit/dtk vs Near 38 -- push/dtk kini sama di semua
// tingkat (dites); langkah besar dipecah npc_move_step di
// pemanggil supaya tidak menembus dinding.
pub(crate) fn npc_separation(pos: Vec2, idx: usize,
        others: &[(usize, Vec2)], dt: f32) -> Vec2 {
    if !pos.is_finite() || !dt.is_finite() || dt <= 0.0 {
        return Vec2::ZERO;
    }
    let mut push = Vec2::ZERO;
    let mut near = 0usize;
    for &(j, p) in others {
        if j == idx || !p.is_finite() { continue; }
        let d = pos - p;
        let dist = d.length();
        if dist >= NPC_SEP_R { continue; }
        near += 1;
        if near > 24 { break; }
        let dir = if dist > 0.1 { d / dist } else {
            let a = (idx.wrapping_mul(31)
                .wrapping_add(j.wrapping_mul(17)) % 360) as f32
                * 0.01745;
            vec2(a.cos(), a.sin())
        };
        push += dir * (NPC_SEP_R - dist) / NPC_SEP_R;
    }
    let len = push.length();
    if len > 1.0 { push /= len; }
    push * 38.0 * dt.min(0.45)
}
// jumlah substep gerak warga: tiap substep <=8 unit (seperempat
// tile), jadi langkah kabur/separasi vdt besar (86*0,45=38,7
// unit > tile 32) tidak melompati dinding satu tile -- tabrakan
// dicek per substep per sumbu, bukan hanya titik akhir.
pub(crate) fn npc_move_substeps(delta_len: f32) -> i32 {
    if !delta_len.is_finite() || delta_len <= 0.0 { return 1; }
    (delta_len / 8.0).ceil().max(1.0) as i32
}
// gerak warga per sumbu dengan substep di atas (meluncur di
// dinding seperti gerak lama; posisi awal terhalang tetap
// terhalang seperti dulu, bukan jalur keluar dash).
pub(crate) fn npc_move_step(pos: Vec2, delta: Vec2) -> Vec2 {
    if !pos.is_finite() || !delta.is_finite() { return pos; }
    let steps = npc_move_substeps(delta.length());
    let mut p = pos;
    for _ in 0..steps {
        let old = p;
        p.x += delta.x / steps as f32;
        if blocked(p) { p.x = old.x; }
        p.y += delta.y / steps as f32;
        if blocked(p) { p.y = old.y; }
    }
    p
}
// pemain menghalangi jalur jalan warga: di depan (<54 unit,
// dot >0,55) dan tujuan masih di balik pemain. Tujuan yang
// memang dekat pemain bukan halangan (warga boleh tiba).
pub(crate) fn npc_player_blocking(pos: Vec2, dir: Vec2,
        target: Vec2, player: Vec2) -> bool {
    let to_p = player - pos;
    let dist = to_p.length();
    dist > 0.1 && dist < 54.0
        && dir.normalize_or_zero().dot(to_p / dist) > 0.55
        && (target - pos).length() > dist + 12.0
}
// yield warga: mode 0 jalan, 1 jeda 0,45 dtk, 2 menyamping
// 0,70 dtk; timer negatif = fase menyamping. Pemain pergi
// kapan pun = langsung jalan lagi (tidak ada kunci gerak).
pub(crate) fn npc_yield_step(yield_t: f32, blocking: bool,
        dt: f32) -> (f32, u8) {
    // overlay dt=0: fase jeda/menyamping membeku, bukan reset
    if !dt.is_finite() || dt <= 0.0 {
        let mode = if yield_t > 0.0 { 1 }
                   else if yield_t < 0.0 { 2 } else { 0 };
        return (yield_t, mode);
    }
    if !blocking { return (0.0, 0); }
    if yield_t == 0.0 { return (0.45, 1); }
    if yield_t > 0.0 {
        let t = yield_t - dt;
        if t > 0.0 { (t, 1) } else { (-0.70, 2) }
    } else {
        let t = yield_t + dt;
        if t < 0.0 { (t, 2) } else { (0.45, 1) }
    }
}
// melambai hanya bila benar-benar menghadap pemain dekat:
// dot hadap ke pemain >0,5 dan jarak <=240 unit.
pub(crate) fn npc_wave_allowed(dir: Vec2, to_player: Vec2)
    -> bool {
    let dist = to_player.length();
    dist > 0.1 && dist <= 240.0
        && dir.normalize_or_zero()
            .dot(to_player / dist) > 0.5
}
// reaksi sosial ke NPC hostile yang bertarung: anak sadar
// lebih jauh + kabur lebih jauh, lansia di tengah, dewasa
// menonton dari jarak aman. (radius sadar, jarak aman,
// kecepatan menjauh)
pub(crate) fn npc_react_profile(age: u8) -> (f32, f32, f32) {
    match age {
        1 => (340.0, 300.0, 86.0), // anak
        2 => (300.0, 240.0, 58.0), // lansia
        _ => (260.0, 190.0, 58.0), // dewasa menonton
    }
}
pub(crate) fn npc_hostile_near(pos: Vec2, hostiles: &[Vec2],
        age: u8) -> Option<(Vec2, f32, f32)> {
    let (radius, safe, speed) = npc_react_profile(age);
    hostiles.iter().copied()
        .filter(|p| p.is_finite())
        .map(|p| (p, (p - pos).length()))
        .filter(|&(_, d)| d < radius)
        .min_by(|a, b| a.1.partial_cmp(&b.1)
            .unwrap_or(std::cmp::Ordering::Equal))
        .map(|(p, _)| (p, safe, speed))
}
// berteduh badai dengan hysteresis pita cuaca: masuk di
// badai (>=0,88), keluar sesudah turun <0,80 (hujan biasa
// tidak memicu, batas tidak flicker). NaN = tidak berteduh.
pub(crate) fn storm_shelter_active(active: bool,
        intensity: f32) -> bool {
    intensity.is_finite()
        && if active { intensity >= 0.80 }
           else { intensity >= WX_BAND_STORM }
}
// batas waktu jalan berteduh dari jarak: sesudah ini warga
// menyerah + lanjut jadwal (anti soft-lock), jeda coba lagi
// di pemanggil. 6..24 dtk pada kecepatan jalan 40 unit/dtk.
pub(crate) fn shelter_timeout(dist: f32) -> f32 {
    if dist.is_finite() {
        (6.0 + dist / 32.0).clamp(6.0, 24.0)
    } else { 6.0 }
}
// titik berteduh luar ruangan dari data node yang ada:
// kandidat (node, posisi, kind POI) plaza/pasar/masjid/
// warung + pintu rumah sendiri; pedagang (role 5) ke warung/
// pasar desanya supaya tetap terjangkau, lain ke terdekat.
// Sebar deterministik sudut emas per pick anti-menumpuk;
// pemanggil menolak titik terhalang (fallback titik dasar).
pub(crate) fn npc_shelter_point(pos: Vec2, home: Vec2,
        candidates: &[(usize, Vec2, u8)], node: usize,
        role: usize, pick: usize) -> Vec2 {
    let mut base = home;
    let mut best = (home - pos).length();
    if role == 5 {
        // warung dulu, lalu pasar, walau rumah lebih dekat
        for want in [POI_SHOP, POI_MARKET] {
            if let Some(&(_, p, _)) = candidates.iter()
                .filter(|&&(n, p, k)| n == node && k == want
                    && p.is_finite())
                .min_by(|a, b| (a.1 - pos).length()
                    .partial_cmp(&(b.1 - pos).length())
                    .unwrap_or(std::cmp::Ordering::Equal)) {
                base = p; best = -1.0; break;
            }
        }
    }
    if best >= 0.0 {
        for &(n, p, _) in candidates {
            if n != node || !p.is_finite() { continue; }
            let d = (p - pos).length();
            if d < best { best = d; base = p; }
        }
    }
    let a = pick as f32 * 2.399_963;
    let r = 24.0 + (pick % 4) as f32 * 16.0;
    base + vec2(a.cos(), a.sin()) * r
}
// slot sudut bandit/monster per indeks: kawanan tidak
// menumpuk di sudut yang sama (deterministik, tanpa RNG).
pub(crate) fn bandit_slot_angle(idx: usize) -> f32 {
    [-0.85, -0.42, 0.0, 0.42, 0.85, -1.25, 1.25][idx % 7]
}
pub(crate) fn flank_slot_angle(idx: usize) -> f32 {
    [-1.0, -0.55, -0.18, 0.18, 0.55, 1.0, -1.45, 1.45][idx % 8]
}
fn rot(v: Vec2, a: f32) -> Vec2 {
    let (c, s) = (a.cos(), a.sin());
    vec2(v.x * c - v.y * s, v.x * s + v.y * c)
}
// taktik bandit state kejar: jauh = mendekat lewat slot
// sudutnya, jarak menengah = mengelilingi/strafe menjaga
// pita ~125 unit (HP <=50%: pita 145 + fase mendekat lebih
// singkat), fase mendekat berkala + jarak <92 = masuk ke
// ancang lama. Telegraph/damage tidak berubah di sini.
pub(crate) fn bandit_move(pos: Vec2, player: Vec2, idx: usize,
        hp: i32, max_hp: i32, phase_t: f32) -> (Vec2, f32) {
    let to_p = player - pos;
    let dist = to_p.length();
    if dist < 0.1 || !dist.is_finite() {
        return (vec2(0.0, 1.0), 0.0);
    }
    let toward = to_p / dist;
    let low = hp * 2 <= max_hp.max(1);
    let band = if low { 145.0 } else { 125.0 };
    let (cycle, close_len) = if low { (4.5, 0.8) }
                             else { (4.0, 1.4) };
    let phase = if phase_t.is_finite() {
        phase_t.rem_euclid(cycle) } else { 0.0 };
    let closing = phase >= cycle - close_len;
    if dist > band + 45.0 {
        (rot(toward, bandit_slot_angle(idx) * 0.55), 76.0)
    } else if dist < 92.0 || closing {
        (rot(toward, bandit_slot_angle(idx) * 0.35), 76.0)
    } else {
        let sign = if idx % 2 == 0 { 1.0 } else { -1.0 };
        let tangent = vec2(-toward.y, toward.x) * sign;
        let radial = -toward
            * ((band - dist) / 60.0).clamp(-0.65, 0.65);
        ((tangent + radial).normalize_or_zero(), 62.0)
    }
}
// mundur bandit HP rendah: menjauh miring slotnya, bukan
// garis lurus yang gampang dikejar; pemanggil yang
// memutuskan mundur sekali lalu melawan lagi / menyerah.
pub(crate) fn bandit_retreat_dir(pos: Vec2, player: Vec2,
        idx: usize) -> Vec2 {
    let away = (pos - player).normalize_or_zero();
    let away = if away == Vec2::ZERO { vec2(1.0, 0.0) }
               else { away };
    rot(away, if idx % 2 == 0 { 0.4 } else { -0.4 })
}
// akhir mundur bandit: pemain dekat (<420) = sembuh ke
// separuh HP lalu peringatan -> kejar lagi (tanpa ini HP
// <=1/4 langsung memicu kabur lagi, re-engage mati);
// retreat_used TIDAK direset pemanggil di cabang dekat,
// jadi kena sampai <=1/4 lagi = menyerah. Pemain pergi
// (>=420) = pulang HP penuh. (state, timer, hp)
pub(crate) fn bandit_retreat_end(hp: i32, max_hp: i32,
        dist: f32) -> (u8, f32, i32) {
    if dist < 420.0 {
        (4, 0.6, hp.max(max_hp / 2))
    } else { (0, 0.0, max_hp) }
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
// pendamping sudah di pita tembak aman: tahan posisi
// (anti-jitter mengejar titik dukung tiap frame).
// offset belakang pendamping TPS terhalus (hysteresis
// yaw/bahu): target berbalik 76 unit saat ganti bahu /
// yaw berputar, offset nyata menyusul eksponensial
// rate 2,5 lewat nol, bukan target pendamping melompat
// seketika menyeberangi garis kamera-crosshair.
// ---------- lock-on soulslike (angka agent) ----------
// Acquire maks 25 m SEGALA arah (revisi user: lock kadang
// tidak ngelock karena musuh di samping/belakang kamera
// ditolak belahan depan); skor sudut dulu lalu jarak
// (boss bonus kecil), pemanggil menyaring LOS. Lepas
// >30 m, LOS tertutup >4 dtk, atau target mati.
pub(crate) const LOCK_ACQUIRE_R: f32 = 800.0; // 25 m
pub(crate) const LOCK_RELEASE_R: f32 = 960.0; // 30 m
pub(crate) const LOCK_LOS_TIMEOUT: f32 = 4.0;
pub(crate) fn lock_acquire<T: Copy>(
    cands: impl Iterator<Item = (T, Vec2, bool)>,
    from: Vec2, facing: Vec2) -> Option<T> {
    let facing = facing.normalize_or_zero();
    if facing == Vec2::ZERO { return None; }
    let mut best: Option<(T, f32)> = None;
    for (id, pos, boss) in cands {
        let rel = pos - from;
        let dist = rel.length();
        if !(1.0..=LOCK_ACQUIRE_R).contains(&dist) { continue; }
        let dot = rel / dist;
        let dot = dot.dot(facing);
        // segala arah boleh; depan tetap menang skor,
        // belakang hanya bila itu satu-satunya kandidat
        let score = dot * 0.8 - dist / LOCK_ACQUIRE_R * 0.55
            + if boss { 0.08 } else { 0.0 };
        if best.map_or(true, |(_, b)| score > b) {
            best = Some((id, score));
        }
    }
    best.map(|(id, _)| id)
}
// Ganti target flick/seret: kandidat sudut bertanda
// terdekat dari arah target kini ke sisi flick (+1 kanan
// layar relatif arah kini, -1 kiri), maks 25 m.
pub(crate) fn lock_switch<T: Copy + PartialEq>(
    cands: impl Iterator<Item = (T, Vec2, bool)>,
    from: Vec2, current: T, current_pos: Vec2,
    side: f32) -> Option<T> {
    let cur = (current_pos - from).normalize_or_zero();
    if cur == Vec2::ZERO || side == 0.0 { return None; }
    let mut best: Option<(T, f32)> = None;
    for (id, pos, _) in cands {
        if id == current { continue; }
        let rel = pos - from;
        let dist = rel.length();
        if !(1.0..=LOCK_ACQUIRE_R).contains(&dist) { continue; }
        let dir = rel / dist;
        // sudut bertanda: cross cur x dir (y selatan)
        let cross = cur.x * dir.y - cur.y * dir.x;
        let ang = cross.atan2(cur.dot(dir));
        // hadap utara, musuh timur (kanan layar): cross
        // positif; side +1 = flick kanan
        if ang * side <= 0.05 || ang.abs() > 2.6 { continue; }
        let score = ang.abs() + dist / LOCK_ACQUIRE_R * 0.1;
        if best.map_or(true, |(_, b)| score < b) {
            best = Some((id, score));
        }
    }
    best.map(|(id, _)| id)
}
pub(crate) fn lock_should_release(dist: f32, los_t: f32,
                                  alive: bool) -> bool {
    !alive || !dist.is_finite() || dist > LOCK_RELEASE_R
        || los_t > LOCK_LOS_TIMEOUT
}
// Framing lock: yaw menghadap musuh (pemain+musuh seframe),
// pitch/jarak adaptif jarak pisah; boss lebih lebar/jauh.
pub(crate) fn lock_framing(player: Vec2, enemy: Vec2,
                           boss: bool) -> (f32, f32, f32) {
    let rel = enemy - player;
    let sep_m = (rel.length() / T).clamp(0.0, 30.0);
    let yaw = (-rel.x).atan2(-rel.y);
    let pitch = (0.30 - sep_m * 0.012
        + if boss { 0.05 } else { 0.0 })
        .clamp(0.10, 0.34);
    let dist = (5.6 + sep_m * 0.16
        + if boss { 1.3 } else { 0.0 })
        .clamp(if boss { 7.0 } else { 5.8 },
               if boss { 9.4 } else { 8.2 });
    (yaw, pitch, dist)
}
// Hadap strafe lock: badan ke musuh, gerak bebas relatif
// kamera (dash tetap arah input, bukan ke musuh).
pub(crate) fn lock_facing(player: Vec2, enemy: Vec2,
                          fallback: Vec2) -> Vec2 {
    let d = (enemy - player).normalize_or_zero();
    if d == Vec2::ZERO { fallback } else { d }
}
// Arah hit revisi user: hadap KARAKTER (atau target
// lock), tidak pernah yaw kamera. Kamera boleh orbit
// bebas; ayunan/proyektil mengikuti badan.
pub(crate) fn attack_dir(hero_dir: Vec2, from: Vec2,
                         lock_pos: Option<Vec2>) -> Vec2 {
    match lock_pos {
        Some(lp) => lock_facing(from, lp, hero_dir),
        None => hero_dir.normalize_or_zero(),
    }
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
// persepsi monster tidak mahatahu: terlihat hanya dalam
// radius aggro + garis pandang bebas rumah/pohon.
pub(crate) fn monster_seen(dist: f32, los_blocked: bool)
    -> bool {
    dist.is_finite() && dist < AGGRO_R && !los_blocked
}
// cari posisi terakhir terlihat: terlihat = ingatan penuh
// 2,6 dtk; hilang = hitung mundur, tiba di titik ingatan
// memangkas sisa ke 0,8 dtk (menengok sebentar), habis =
// menyerah ke Wander. Kembalikan (sisa, menyerah).
pub(crate) fn monster_search_step(search_t: f32, dt: f32,
        dist_to_last: f32, seen: bool) -> (f32, bool) {
    // overlay dt=0 membeku: terlihat pun tidak me-refresh
    // ingatan, sisa 0 pun tidak menyerah di tengah overlay
    if !dt.is_finite() || dt <= 0.0 {
        return (search_t.max(0.0), false);
    }
    if seen { return (2.6, false); }
    let mut t = search_t.max(0.0);
    if dist_to_last.is_finite() && dist_to_last < 34.0 {
        t = t.min(0.8);
    }
    t -= dt;
    (t.max(0.0), t <= 0.0)
}
// token serangan kawanan: maks 1 ancang sendirian, maks 2
// bersamaan dalam kawanan (adil: telegraph tidak menumpuk).
pub(crate) fn attack_token_available(windup_count: usize,
        pack: usize) -> bool {
    windup_count < if pack <= 1 { 1 } else { 2 }
}
// titik flank monster: slot sudut dari arah radialnya +
// radius bergeser per indeks, kawanan menyebar di keliling.
// Radius minimal windup_range-20: ranged/charge yang token
// ancangnya ditolak tetap mengelilingi di pita ancangnya,
// bukan masuk flank melee/kontak.
pub(crate) fn flank_point(player: Vec2, pos: Vec2,
        angle: f32, idx: usize, windup_r: f32) -> Vec2 {
    let radial = (pos - player).normalize_or_zero();
    let radial = if radial == Vec2::ZERO { vec2(1.0, 0.0) }
                 else { radial };
    let slot = 44.0 + (idx % 3) as f32 * 15.0;
    player + rot(radial, angle)
        * slot.max(windup_r - 20.0)
}
