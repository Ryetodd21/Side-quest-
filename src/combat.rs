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
// combo pedang hack-and-slash ala Dead Cells: basis 3 tebasan
// (2/2/3, spek user), tiap 5 level membuka SATU langkah baru
// dengan animasi/bentuk/warna/suara sendiri (Lv5..30 = langkah
// 3..8, total 9). Langkah terakhir tier aktif = finisher
// (knockback/hit-stop/trauma terbesar). Damage per langkah naik
// pelan dan cooldown ikut naik, jadi DPS rantai penuh hanya naik
// ~1/3 dari basis: monster normal setara level tetap mati 2-4
// hit di semua tier (bonus level/upgrade yang menutup HP zona),
// boss tetap puluhan hit. Jeda lama / ganti senjata = reset.
pub(crate) const COMBO_WINDOW: f32 = 0.55;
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
    ComboStep { name: "Tebasan Pembuka", unlock: 1, dmg: 2, cd: 0.27,
        reach: 62.0, sweep: 2.6, sign: 1.0, shape: 0,
        col: (0.55, 0.90, 1.0), step_in: 85.0, slash_dur: 0.15, snd_vol: 0.70 },
    ComboStep { name: "Tebasan Balik", unlock: 1, dmg: 2, cd: 0.25,
        reach: 66.0, sweep: 2.6, sign: -1.0, shape: 1,
        col: (0.65, 0.95, 0.85), step_in: 95.0, slash_dur: 0.15, snd_vol: 0.72 },
    ComboStep { name: "Tebasan Penutup", unlock: 1, dmg: 3, cd: 0.44,
        reach: 78.0, sweep: 3.2, sign: 1.0, shape: 0,
        col: (0.85, 0.92, 1.0), step_in: 135.0, slash_dur: 0.20, snd_vol: 0.90 },
    ComboStep { name: "Tebasan Bayu", unlock: 5, dmg: 3, cd: 0.30,
        reach: 84.0, sweep: 3.6, sign: -1.0, shape: 2,
        col: (0.45, 0.95, 0.55), step_in: 110.0, slash_dur: 0.17, snd_vol: 0.80 },
    ComboStep { name: "Silang Cahaya", unlock: 10, dmg: 3, cd: 0.28,
        reach: 88.0, sweep: 2.9, sign: 1.0, shape: 3,
        col: (1.0, 0.95, 0.55), step_in: 105.0, slash_dur: 0.16, snd_vol: 0.84 },
    ComboStep { name: "Putaran Daun", unlock: 15, dmg: 4, cd: 0.38,
        reach: 92.0, sweep: 6.28, sign: 1.0, shape: 4,
        col: (0.35, 0.90, 0.45), step_in: 80.0, slash_dur: 0.22, snd_vol: 0.88 },
    ComboStep { name: "Jatuh Bintang", unlock: 20, dmg: 4, cd: 0.34,
        reach: 96.0, sweep: 1.7, sign: 1.0, shape: 5,
        col: (0.75, 0.65, 1.0), step_in: 150.0, slash_dur: 0.19, snd_vol: 0.92 },
    ComboStep { name: "Gelombang Danau", unlock: 25, dmg: 4, cd: 0.32,
        reach: 100.0, sweep: 3.9, sign: -1.0, shape: 6,
        col: (0.35, 0.75, 1.0), step_in: 120.0, slash_dur: 0.18, snd_vol: 0.90 },
    ComboStep { name: "Mahkota Fajar", unlock: 30, dmg: 5, cd: 0.48,
        reach: 108.0, sweep: 4.4, sign: 1.0, shape: 7,
        col: (1.0, 0.72, 0.30), step_in: 165.0, slash_dur: 0.24, snd_vol: 1.0 },
];
// tier combo dari level: 0 basis .. 6 (Lv30). Di bawah 5 tetap 0.
pub(crate) fn combo_tier(level: i32) -> u8 {
    ((level.clamp(1, 30) / 5) as u8).min(6)
}
// jumlah langkah terbuka di level ini: 3 + tier
pub(crate) fn combo_steps(level: i32) -> u8 { 3 + combo_tier(level) }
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
// label chip HUD ringkas (muat panel sempit): nama pendek =
// kata terakhir nama langkah ("Bayu", "Fajar")
#[cfg(test)]
pub(crate) fn combo_chip_label(level: i32) -> String {
    weapon_combo_chip_label(0, level)
}
// label chip combo per senjata (0 pedang, 1 tombak): jumlah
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
pub(crate) const SWORD_SKILLS: [(&str, &str); 2] = [
    ("Tameng", "damage fisik -50%"),
    ("Anti-Sihir", "damage sihir -60%"),
];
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
// label detik timer: sisa > 0 selalu tampil minimal 1
pub(crate) fn timer_label(t: f32) -> i32 {
    if t > 0.0 { (t.ceil() as i32).max(1) } else { 0 }
}
// timer buff/cooldown pedang: jalan terus apa pun senjata aktif
pub(crate) fn sword_timer_step(t: f32, dt: f32) -> f32 {
    (t - dt.max(0.0)).max(0.0)
}
// ---- hierarki senjata (spek user): tombak LEBIH SAKIT per
// tusukan dari pedang (basis 3/3/4 vs 2/2/3, finisher Lv30 6
// vs 5), tapi siklus combo jauh lebih lambat (basis 1,68 dtk
// vs 0,96; Lv30 4,84 vs 3,06) dan garis tusuk sempit: DPS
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
pub(crate) const SPEAR_COMBO_WINDOW: f32 = 0.85;
pub(crate) const SPEAR_COMBO: [ComboStep; 9] = [
    ComboStep { name: "Tusuk Pembuka", unlock: 1, dmg: 3, cd: 0.52,
        reach: 150.0, sweep: 26.0, sign: 1.0, shape: 0,
        col: (0.55, 0.90, 1.0), step_in: 55.0, slash_dur: 0.26, snd_vol: 0.72 },
    ComboStep { name: "Tusuk Balik", unlock: 1, dmg: 3, cd: 0.48,
        reach: 154.0, sweep: 28.0, sign: -1.0, shape: 1,
        col: (1.0, 0.75, 0.47), step_in: 60.0, slash_dur: 0.24, snd_vol: 0.74 },
    ComboStep { name: "Tusuk Penutup", unlock: 1, dmg: 4, cd: 0.68,
        reach: 162.0, sweep: 30.0, sign: 1.0, shape: 2,
        col: (1.0, 0.92, 0.86), step_in: 85.0, slash_dur: 0.32, snd_vol: 0.90 },
    ComboStep { name: "Angin Timur", unlock: 5, dmg: 4, cd: 0.46,
        reach: 168.0, sweep: 30.0, sign: -1.0, shape: 3,
        col: (0.45, 0.95, 0.55), step_in: 75.0, slash_dur: 0.22, snd_vol: 0.82 },
    ComboStep { name: "Silang Bambu", unlock: 10, dmg: 4, cd: 0.44,
        reach: 166.0, sweep: 38.0, sign: 1.0, shape: 4,
        col: (0.86, 0.96, 0.47), step_in: 70.0, slash_dur: 0.22, snd_vol: 0.84 },
    ComboStep { name: "Putaran Lontar", unlock: 15, dmg: 5, cd: 0.58,
        reach: 132.0, sweep: 6.28, sign: 1.0, shape: 5,
        col: (0.35, 0.90, 0.82), step_in: 40.0, slash_dur: 0.30, snd_vol: 0.88 },
    ComboStep { name: "Jatuh Langit", unlock: 20, dmg: 5, cd: 0.52,
        reach: 178.0, sweep: 28.0, sign: -1.0, shape: 6,
        col: (0.75, 0.65, 1.0), step_in: 95.0, slash_dur: 0.28, snd_vol: 0.92 },
    ComboStep { name: "Arus Danau", unlock: 25, dmg: 5, cd: 0.50,
        reach: 172.0, sweep: 44.0, sign: 1.0, shape: 7,
        col: (0.35, 0.75, 1.0), step_in: 80.0, slash_dur: 0.26, snd_vol: 0.90 },
    ComboStep { name: "Naga Petir", unlock: 30, dmg: 6, cd: 0.72,
        reach: 190.0, sweep: 34.0, sign: 1.0, shape: 8,
        col: (1.0, 0.59, 0.27), step_in: 110.0, slash_dur: 0.34, snd_vol: 1.0 },
];
pub(crate) fn spear_step_data(step: u8) -> ComboStep {
    SPEAR_COMBO[(step.min(COMBO_STEPS_MAX - 1)) as usize]
}
// kena tusukan langkah ini: garis sempit ke depan (sepanjang
// 0..reach, tegak lurus < lebar tabel); Putaran Lontar =
// lingkaran penuh; menempel di pusat selalu kena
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
// gerbang Terjang (murni, dites): seperti skill lain PLUS
// cooldown dash biasa harus siap, jadi dash biasa tidak bisa
// dirantai Terjang (double i-frame) dan sebaliknya
#[allow(clippy::too_many_arguments)]
pub(crate) fn spear_terjang_ready(weapon: usize, buf: f32, cd: f32,
        dash_cd: f32, blocking: bool, recover: f32, dash_t: f32,
        guard_break_t: f32, aboard: bool, airborne: bool) -> bool {
    weapon == 1 && buf > 0.0 && cd <= 0.0 && dash_cd <= 0.0
        && !blocking && recover <= 0.0 && dash_t <= 0.0
        && guard_break_t <= 0.0 && !aboard && !airborne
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
pub(crate) const BOW_DRAW_FULL: f32 = 0.55;
pub(crate) const BOW_GAP: f32 = 1.0;
pub(crate) const BOW_AIM_RANGE: f32 = 620.0;
pub(crate) const BOW_AIM_DOT: f32 = -0.5;
pub(crate) const BOW_RAGE_GAP: f32 = 0.6;
pub(crate) const BOW_COMBO_WINDOW: f32 = 2.4; // > jeda+tarik penuh
pub(crate) const BOW_FIRE_TIME: f32 = 6.0;
pub(crate) const BOW_FIRE_CD: f32 = 18.0;
pub(crate) const BURN_TIME: f32 = 3.2;
pub(crate) const BURN_TICK: f32 = 0.8;
pub(crate) const BURN_DAMAGE: i32 = 1;
pub(crate) fn bow_gap(rage_t: f32) -> f32 {
    if rage_t > 0.0 { BOW_RAGE_GAP } else { BOW_GAP }
}
pub(crate) fn bow_damage(draw_t: f32) -> i32 { if draw_t >= 0.35 { 2 } else { 1 } }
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
    BowStepData { name: "Panah Pembuka", unlock: 1, arrows: 1,
        spread: 0.0, dmg_bonus: 0, pierce: 0, speed_mult: 1.0,
        col: (0.55, 0.90, 1.0), shape: 0, snd_vol: 0.70 },
    BowStepData { name: "Panah Balik", unlock: 1, arrows: 1,
        spread: 0.0, dmg_bonus: 0, pierce: 0, speed_mult: 1.18,
        col: (1.0, 0.75, 0.47), shape: 1, snd_vol: 0.74 },
    BowStepData { name: "Panah Penutup", unlock: 1, arrows: 1,
        spread: 0.0, dmg_bonus: 1, pierce: 0, speed_mult: 1.05,
        col: (1.0, 0.92, 0.86), shape: 2, snd_vol: 0.88 },
    BowStepData { name: "Kembar Bayu", unlock: 5, arrows: 2,
        spread: 0.20, dmg_bonus: 0, pierce: 0, speed_mult: 1.0,
        col: (0.45, 0.95, 0.55), shape: 3, snd_vol: 0.82 },
    BowStepData { name: "Segitiga Cahaya", unlock: 10, arrows: 3,
        spread: 0.32, dmg_bonus: 0, pierce: 0, speed_mult: 1.0,
        col: (0.86, 0.96, 0.47), shape: 4, snd_vol: 0.86 },
    BowStepData { name: "Hujan Daun", unlock: 15, arrows: 3,
        spread: 0.26, dmg_bonus: 0, pierce: 1, speed_mult: 1.08,
        col: (0.35, 0.90, 0.82), shape: 5, snd_vol: 0.90 },
    BowStepData { name: "Bintang Jatuh", unlock: 20, arrows: 1,
        spread: 0.0, dmg_bonus: 2, pierce: -1, speed_mult: 1.25,
        col: (0.75, 0.65, 1.0), shape: 6, snd_vol: 0.94 },
    BowStepData { name: "Gelombang Danau", unlock: 25, arrows: 4,
        spread: 0.40, dmg_bonus: 0, pierce: 1, speed_mult: 1.05,
        col: (0.35, 0.75, 1.0), shape: 7, snd_vol: 0.92 },
    BowStepData { name: "Mahkota Fajar", unlock: 30, arrows: 5,
        spread: 0.48, dmg_bonus: 1, pierce: -1, speed_mult: 1.12,
        col: (1.0, 0.72, 0.30), shape: 8, snd_vol: 1.0 },
];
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
pub(crate) fn bow_arrow_damage(step: u8, i: u8, draw_t: f32,
                               bonus: i32, fire: bool) -> i32 {
    let base = bow_damage(draw_t);
    if i == bow_main_arrow(step) {
        // bonus level/upgrade/counter hanya pada tarikan
        // cukup (>=0,35): tap tetap lemah di level tinggi,
        // menarik tali adalah identitas DPS panah
        let bonus = if draw_t >= 0.35 { bonus } else { 0 };
        let total = base + bow_step_data(step).dmg_bonus + bonus;
        if fire { total * 2 } else { total }
    } else { base }
}
// penetrasi efektif: Api = tembus semua; langkah combo sesuai
// tabel. -1 tak terbatas, selain itu musuh tambahan maksimum
pub(crate) fn bow_pierce(step: u8, fire: bool) -> i32 {
    if fire { -1 } else { bow_step_data(step).pierce }
}
// burn DoT murni: akumulasi waktu, tick tiap BURN_TICK selama
// burn_t hidup; refresh mengambil yang lebih lama
pub(crate) fn burn_refresh(cur: f32) -> f32 { cur.max(BURN_TIME) }
pub(crate) fn burn_step(burn_t: f32, acc: f32, dt: f32)
    -> (f32, f32, i32) {
    if burn_t <= 0.0 { return (0.0, 0.0, 0); }
    if dt <= 0.0 { return (burn_t, acc, 0); } // pause membekukan
    let lived = dt.min(burn_t);
    let total = acc + lived;
    let ticks = (total / BURN_TICK).floor() as i32;
    ((burn_t - dt).max(0.0), total - ticks as f32 * BURN_TICK,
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
pub(crate) fn bow_draw_step(draw_t: f32, atk_held: bool, can_draw: bool,
                            atk_buf: bool, cancel: bool, dt: f32) -> BowStep {
    if cancel { BowStep::Idle } // cancel tidak pernah menembak, termasuk tap ter-buffer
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
// cooldown skill senjata lain; pedang memakai SWORD_SKILL_CD
// per skill (Tameng/Anti-Sihir), indeks 0 di sini tidak dipakai
pub(crate) fn skill_cooldown(weapon: usize) -> f32 {
    [SWORD_SKILL_CD, SPEAR_DASH_CD, BOW_FIRE_CD, 8.0][weapon]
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

// gerbang Rage per senjata: hanya tombak (1) dan panah (2)
pub(crate) fn rage_weapon_ok(weapon: usize) -> bool {
    weapon == 1 || weapon == 2
}
// keputusan cap anti-dobel penetrasi: indeks tulis berikut
// atau None bila cap 32 tercapai (panah berhenti)
pub(crate) fn pierce_cap_index(hits_done: usize) -> Option<usize> {
    if hits_done < 32 { Some(hits_done) } else { None }
}
