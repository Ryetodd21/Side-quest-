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
// jarak mulai ancang: ranged meludah dari jauh, babi charge dari
// jarak menengah, sisanya terjangan dekat
pub(crate) fn windup_range(kind: u8) -> f32 {
    let sp = monster_spec(kind);
    if sp.ranged { 230.0 } else if kind == MON_BOAR { 170.0 }
    else if kind == MON_PONGGO { 200.0 } // menukik dari jauh
    else if kind == MON_BOSS { 130.0 } else { WINDUP_R }
}
pub(crate) fn slime_transition(state: SlimeState, state_t: f32, dist: f32, atk_ready: bool, windup_t: f32, windup_r: f32) -> SlimeState {
    use SlimeState::*;
    match state {
        Wander if dist < AGGRO_R => Alert,
        Alert if dist > LEASH_R => Wander,
        Alert if state_t >= 0.35 => Chase, // jeda reaksi: pemain sempat bersiap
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
// dash/dodge (Dead Cells + Expedition 33): ledakan gerak singkat dengan
// i-frame di inti dash; cooldown saja, stamina tetap identitas block
// supaya dodge selalu jadi jalan keluar aman tanpa hadiah counter.
pub(crate) const DASH_TIME: f32 = 0.22;
pub(crate) const DASH_IFRAMES: f32 = 0.18;
pub(crate) const DASH_COOLDOWN: f32 = 1.20;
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
    620.0 * (0.78 + 0.48 * (p * std::f32::consts::PI).sin())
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
pub(crate) fn parry_catches_frame(was_lunge: bool, parry_t: f32,
                                  from: Vec2, to: Vec2, player: Vec2,
                                  invuln: f32) -> bool {
    was_lunge && parry_t > 0.0 && invuln <= 0.0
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
pub(crate) const GUARD_BREAK_T: f32 = 0.9; // stagger rentan setelah guard pecah
pub(crate) fn block_drain(brute: bool) -> f32 { if brute { 50.0 } else { 25.0 } }
// hantaman ter-block: stamina baru + guard pecah? Hantaman pemecah tetap
// ter-block (chip), sesudahnya guard jatuh dan pemain stagger.
pub(crate) fn stamina_block_hit(stamina: f32, brute: bool) -> (f32, bool) {
    let left = stamina - block_drain(brute);
    if left <= 0.0 { (0.0, true) } else { (left, false) }
}
pub(crate) fn stamina_step(stamina: f32, dt: f32, since_drain: f32, blocking: bool,
                broken: bool) -> f32 {
    if broken {
        // selama stagger stamina terisi penuh lagi: hukuman selesai,
        // pemain kembali dengan guard utuh, bukan lingkaran pecah
        (stamina + STAMINA_MAX / GUARD_BREAK_T * dt).min(STAMINA_MAX)
    } else if !blocking && since_drain >= STAMINA_DELAY {
        (stamina + STAMINA_REGEN * dt).min(STAMINA_MAX)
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
// combo pedang hack-and-slash ala Dead Cells: 3 tebasan berantai,
// dua pertama cepat (chaining berirama), finisher lebih berat + jeda
// pemulihan lebih lama. Jeda terlalu lama / ganti senjata = reset.
pub(crate) const COMBO_WINDOW: f32 = 0.55;
pub(crate) fn combo_step_for(next: u8, combo_t: f32) -> u8 {
    if combo_t > 0.0 { next.min(2) } else { 0 }
}
pub(crate) fn combo_damage(step: u8) -> i32 { [2, 2, 3][step.min(2) as usize] }
pub(crate) fn combo_cooldown(step: u8) -> f32 { [0.27, 0.25, 0.44][step.min(2) as usize] }
pub(crate) fn combo_reach(step: u8) -> f32 { [62.0, 66.0, 78.0][step.min(2) as usize] }
// ---- hierarki senjata (spek user): Pedang = Tombak > Panah > Sihir.
// Pedang combo 2/2/3 (finisher setara tombak), tombak tusuk jauh
// damage 3 tapi lambat, panah full-draw 2, sihir 1 + slow. Pacing
// rpg: monster normal mati 2-4 hit pedang setara level, berat tanky.
pub(crate) const SPEAR_DAMAGE: i32 = 3;
pub(crate) const SPEAR_REACH: f32 = 150.0; // jauh di atas reach pedang 62-78
pub(crate) const SPEAR_COOLDOWN: f32 = 0.62; // lambat: komitmen menusuk
// tusukan tombak: garis sempit ke depan, BUKAN ayunan busur. Kena kalau
// target di sepanjang garis (0..reach) dan jarak tegak lurus < 26;
// musuh menempel di pusat pemain selalu kena (arah tak terdefinisi).
pub(crate) fn spear_thrust_hits(from: Vec2, dir: Vec2, target: Vec2) -> bool {
    let to = target - from;
    if to.length() < 30.0 { return true; }
    let along = to.dot(dir);
    if !(0.0..=SPEAR_REACH).contains(&along) { return false; }
    (to - dir * along).length() < 26.0
}
// panah: TAHAN Serang menarik tali dulu, lepas menembak. Tap = lemah,
// tarikan >= 0,35 dtk = damage penuh tier panah; kecepatan ikut tarikan.
pub(crate) const BOW_DRAW_FULL: f32 = 0.55;
pub(crate) const BOW_COOLDOWN: f32 = 0.30; // jeda sesudah lepas, di luar waktu tarik
pub(crate) fn bow_damage(draw_t: f32) -> i32 { if draw_t >= 0.35 { 2 } else { 1 } }
pub(crate) fn bow_speed(draw_t: f32) -> f32 {
    420.0 + 420.0 * (draw_t / BOW_DRAW_FULL).clamp(0.0, 1.0)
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
pub(crate) fn bow_draw_step(draw_t: f32, atk_held: bool, can_draw: bool,
                            atk_buf: bool, cancel: bool, dt: f32) -> BowStep {
    if cancel && draw_t > 0.0 { BowStep::Idle }
    else if draw_t > 0.0 && atk_held {
        BowStep::Drawing((draw_t + dt).min(BOW_DRAW_FULL))
    } else if draw_t > 0.0 || (can_draw && atk_buf && !atk_held) {
        BowStep::Fire(draw_t)
    } else if can_draw && atk_held { BowStep::Drawing(0.001) }
    else { BowStep::Idle }
}
// sihir: damage di bawah panah, ditukar efek slow -- gerak + FSM +
// terjangan musuh melambat ke 55% selama 2,5 dtk, refresh tanpa stack.
pub(crate) const MAGE_DAMAGE: i32 = 1;
pub(crate) const SLOW_TIME: f32 = 2.5;
pub(crate) const SLOW_FACTOR: f32 = 0.55;
pub(crate) fn slow_refresh(cur: f32) -> f32 { cur.max(SLOW_TIME) }
pub(crate) fn slow_step(cur: f32, dt: f32) -> f32 { (cur - dt).max(0.0) }
pub(crate) fn slow_factor(slow_t: f32) -> f32 {
    if slow_t > 0.0 { SLOW_FACTOR } else { 1.0 }
}
// ETA waktu-nyata dari ETA waktu-musuh saat slow: musuh bergerak
// SLOW_FACTOR selama slow_t detik nyata (= slow_t*SLOW_FACTOR detik
// musuh), sesudah slow habis kecepatan penuh lagi. Membagi ETA dengan
// SLOW_FACTOR begitu saja melebihkan ETA bila slow habis sebelum
// terjangan mendarat -> denting parry terlambat dari ritme 0,32 dtk.
pub(crate) fn slow_eta(eta_enemy: f32, slow_t: f32) -> f32 {
    if slow_t <= 0.0 { return eta_enemy; }
    let slowed = slow_t * SLOW_FACTOR; // detik musuh yang tertutup slow
    if eta_enemy <= slowed { eta_enemy / SLOW_FACTOR }
    else { slow_t + (eta_enemy - slowed) }
}
// kecepatan mendekat kontak yang sebenarnya: vel musuh diskala slow
// (posisi maju vel*sdt), tanpa ini peringatan kontak berbunyi terlalu
// dini untuk musuh yang sedang di-slow.
pub(crate) fn closing_speed(vel: Vec2, slow_t: f32, player_vel: Vec2,
                            to_player_dir: Vec2) -> f32 {
    (vel * slow_factor(slow_t) - player_vel).dot(to_player_dir)
}
// skill sihir: petir menyambar area radius 3 blok (tile T=32 -> 96 unit)
// di klaster musuh terpadat dalam jangkauan; tidak ada musuh = di pemain.
pub(crate) const LIGHTNING_RADIUS: f32 = 96.0;
pub(crate) const LIGHTNING_DAMAGE: i32 = 3;
// blocked = predikat garis sambaran yang sama dengan cek damage di
// main (shot_blocked): musuh di balik rumah yang tidak akan kena
// damage tidak boleh ikut dihitung memilih klaster.
pub(crate) fn lightning_target(positions: &[Vec2], from: Vec2, range: f32,
                               blocked: impl Fn(Vec2, Vec2) -> bool) -> Vec2 {
    let mut best: Option<(usize, f32, Vec2)> = None; // jumlah kena, jarak, titik
    for &p in positions {
        let dist = (p - from).length();
        if dist > range { continue; }
        // klaster di balik rumah tidak dihitung: petir tidak
        // menembus dinding dari caster ke titik sambaran
        if blocked(from, p - vec2(0.0, 10.0)) { continue; }
        let hits = positions.iter()
            .filter(|&&q| (q - p).length() <= LIGHTNING_RADIUS
                && !blocked(p, q - vec2(0.0, 10.0))).count();
        if best.map_or(true, |(h, d, _)| hits > h || (hits == h && dist < d)) {
            best = Some((hits, dist, p));
        }
    }
    best.map_or(from, |(_, _, p)| p)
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
pub(crate) fn skill_cooldown(weapon: usize) -> f32 { [6.0, 7.0, 5.0, 8.0][weapon] }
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
// otomatis hanya ke musuh yang sudah terlibat (bukan Wander yang santai).
// Volley tombol Bantu adalah perintah eksplisit pemain, jadi tetap boleh
// menarget musuh terlihat terdekat apa pun state-nya.
pub(crate) fn companion_engaged(state: SlimeState) -> bool {
    state != SlimeState::Wander
}
// posisi dukung pendamping hanya relatif musuh yang sudah terlibat:
// slime Wander yang santai di dekat pemain tidak membuat pendamping
// mengambil stance tempur/menghadapnya -- tanpa musuh terlibat ia
// mengikuti pemain seperti eksplorasi biasa (ala Atreus di luar tempur).
// input = query join Position+Ai (pos, state) urut spawn; hasil =
// indeks iterasi itu, pemanggil memetakannya ke Entity lewat storage Ai
pub(crate) fn companion_stance_target(slimes: impl Iterator<Item = (Vec2, SlimeState)>,
                                       from: Vec2, range: f32) -> Option<usize> {
    slimes.enumerate()
        .map(|(i, (pos, state))| (i, (pos - from).length(), state))
        .filter(|&(_, d, state)| d <= range && companion_engaged(state))
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, _, _)| i)
}
pub(crate) fn companion_target(slimes: impl Iterator<Item = (Vec2, SlimeState)>,
                    from: Vec2, range: f32, engaged_only: bool) -> Option<usize> {
    slimes.enumerate()
        .map(|(i, (pos, state))| (i, pos, (pos - from).length(), state))
        .filter(|&(_, pos, d, state)| d <= range
            && (!engaged_only || companion_engaged(state))
            && !shot_blocked(from, pos - vec2(0.0, 10.0)))
        .min_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, _, _, _)| i)
}
// auto-aim senjata jarak jauh (panah + sihir, serangan biasa maupun skill):
// arah dikunci ke musuh terdekat dalam jangkauan + kerucut hadap yang
// terlihat (tidak tertutup rumah/pohon) HANYA saat dilepas, dengan lead
// gerakan target; sesudah itu proyektil terbang lurus, tanpa homing.
// Tidak ada target layak -> tembak ke arah hadap seperti biasa.
// input = query join Position+Velocity+Feedback (pos, vel, slow_t)
// urut spawn; lead memakai kecepatan efektif musuh ter-slow
// (vel*SLOW_FACTOR): tanpa itu orb sihir over-lead dan meleset dari
// musuh yang baru saja ia slow sendiri, rantai refresh putus.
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
pub(crate) fn proj_earliest_enemy(from: Vec2, to: Vec2,
        centers: impl Iterator<Item = (usize, Vec2)>,
        wall_t: Option<f32>) -> Option<(usize, f32)> {
    let d = to - from;
    let a = d.length_squared();
    let mut best: Option<(usize, f32)> = None;
    for (i, center) in centers {
        if let Some(w) = wall_t {
            let t_center = if a > 0.0 {
                (center - from).dot(d) / a
            } else { 0.0 };
            if t_center > w { continue; } // pusat di balik dinding
        }
        if let Some(t) = segment_circle_t(from, to, center, PROJ_HIT_R) {
            if best.map_or(true, |(_, bt)| t < bt) { best = Some((i, t)); }
        }
    }
    best
}
pub(crate) fn auto_aim_direction(slimes: impl Iterator<Item = (Vec2, Vec2, f32)>,
                      from: Vec2, facing: Vec2, speed: f32,
                      range: f32, min_dot: f32) -> Vec2 {
    let mut best: Option<(f32, Vec2)> = None;
    for (pos, vel, slow_t) in slimes {
        let center = pos - vec2(0.0, 10.0);
        let to = center - from;
        let dist = to.length();
        if dist < 1.0 || dist > range { continue; }
        if (to / dist).dot(facing) < min_dot { continue; } // di luar kerucut
        if shot_blocked(from, center) { continue; } // tertutup rumah/pohon
        if best.map_or(true, |(d, _)| dist < d) {
            best = Some((dist, aim_direction(from, center,
                vel * slow_factor(slow_t), speed)));
        }
    }
    match best {
        Some((_, dir)) if dir != vec2(0.0, 0.0) => dir,
        _ => facing,
    }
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
        guard_break: bool, aboard: bool, dialog: bool) -> bool {
    grounded && !blocking && !guard_break && !aboard && !dialog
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
// anti-stuck warga berbasis PROGRES ke tujuan (game-ai: gagal
// bila <0,5 unit progres dalam jendela waktu), bukan berbasis
// gerak: meluncur di dinding rumah tetap bergerak tapi tidak
// pernah tiba, deteksi lama (diam 6 dtk) tidak pernah menyerah.
// Progres = jarak terbaik membaik >=16 unit (setengah tile);
// tanpa progres 8 dtk (cukup untuk memutari rumah 7-10 m pada
// 1,25 m/dtk) = menyerah. Kembalikan (best, stuck, menyerah).
pub(crate) fn stuck_step(best: f32, stuck: f32, dist: f32,
        dt: f32) -> (f32, f32, bool) {
    if dist < best - 16.0 {
        (dist, 0.0, false)
    } else {
        let stuck = stuck + dt;
        (best, stuck, stuck > 8.0)
    }
}
pub(crate) fn npc_combat_step(state: u8, timer: f32, dt: f32,
        dist: f32, hp: i32, max_hp: i32) -> (u8, f32, bool) {
    if hp * 4 <= max_hp { return (2, 3.2, false); } // kalah: kabur
    let t = timer - dt;
    match state {
        4 if t <= 0.0 => (5, 0.0, false),
        5 if dist > 420.0 => (0, 0.0, false), // pemain pergi: tenang
        5 if dist <= 48.0 => (6, 0.45, false),
        6 if t <= 0.0 => (7, 0.75, dist <= 62.0),
        7 if t <= 0.0 => (5, 0.0, false),
        _ => (state, t.max(0.0), false),
    }
}
// hewan ambient: terlihat penuh sampai 26 m, menyusut halus
// 26-30 m (bukan hilang mendadak saat mendekat/menjauh).
pub(crate) fn animal_fade(dist_m: f32) -> f32 {
    ((30.0 - dist_m) / 4.0).clamp(0.0, 1.0)
}
