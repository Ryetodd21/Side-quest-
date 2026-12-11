// Aturan tempur murni (tanpa gambar/input): FSM musuh, gerakan,
// parry/block/stamina/combo, penanda cue, skill, auto-aim, target pendamping.
use crate::*;

// AI musuh (gamedev-game-ai): FSM kecil + hysteresis radius supaya tidak
// flicker di batas, telegraph sebelum menyerang, reaksi tidak instan.
#[derive(PartialEq, Clone, Copy, Debug)]
pub(crate) enum SlimeState { Wander, Alert, Chase, Windup, Lunge, Recover }
pub(crate) const AGGRO_R: f32 = 440.0; // radius slime menyadari pemain
pub(crate) const LEASH_R: f32 = 760.0; // lepas aggro (hysteresis, jauh di atas AGGRO_R)
pub(crate) const WINDUP_R: f32 = 135.0; // mulai ancang-ancang menerjang
pub(crate) fn windup_time(brute: bool) -> f32 { if brute { 0.55 } else { 0.38 } }
pub(crate) fn slime_transition(state: SlimeState, state_t: f32, dist: f32, atk_ready: bool, windup_t: f32) -> SlimeState {
    use SlimeState::*;
    match state {
        Wander if dist < AGGRO_R => Alert,
        Alert if dist > LEASH_R => Wander,
        Alert if state_t >= 0.35 => Chase, // jeda reaksi: pemain sempat bersiap
        Chase if dist > LEASH_R => Wander,
        Chase if dist < WINDUP_R && atk_ready => Windup,
        Windup if state_t >= windup_t => Lunge,
        Lunge if state_t >= 0.42 => Recover,
        Recover if state_t >= 0.55 => Chase,
        s => s,
    }
}

pub(crate) struct Slime {
    pub(crate) pos: Vec2, pub(crate) vel: Vec2, pub(crate) hp: i32, pub(crate) max_hp: i32, pub(crate) flash: f32, pub(crate) hop: f32,
    pub(crate) state: SlimeState, pub(crate) state_t: f32, pub(crate) home: Vec2, pub(crate) flank: f32,
    pub(crate) atk_cd: f32, pub(crate) lunge_target: Vec2, pub(crate) brute: bool, pub(crate) cue_done: bool,
    pub(crate) cue_mark_t: f32, pub(crate) warn_cd: f32,
}
pub(crate) fn new_slime(pos: Vec2, max_hp: i32, flank: f32, brute: bool) -> Slime {
    Slime { pos, vel: vec2(0.0, 0.0), hp: max_hp, max_hp, flash: 0.0, hop: 0.5,
        state: SlimeState::Wander, state_t: 0.0, home: pos, flank,
        atk_cd: 0.6, lunge_target: pos, brute, cue_done: false,
        cue_mark_t: 0.0, warn_cd: 0.0 }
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
// power: 0 biasa, 1 tembakan skill, 2 counter hasil parry (jejak + hit-stop)
pub(crate) struct Proj { pub(crate) pos: Vec2, pub(crate) vel: Vec2, pub(crate) dmg: i32, pub(crate) magic: bool, pub(crate) life: f32, pub(crate) ally: bool, pub(crate) power: u8 }
// ---- gerakan karakter (game-feel + physics-tuning): akselerasi dan
// deselerasi beda laju, belok balik arah dibantu rem ekstra supaya responsif
// tanpa rasa es. Input analog: target kecepatan sebanding magnitudo joystick.
pub(crate) const MOVE_SPEED: f32 = 215.0;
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
pub(crate) fn parry_catches(state: SlimeState, parry_t: f32, dist: f32, invuln: f32) -> bool {
    // hanya terjangan yang benar-benar mendarat: tanpa syarat state, tekan
    // Parry di dekat slime santai pun memicu counter gratis (farm exploit)
    state == SlimeState::Lunge && parry_t > 0.0 && invuln <= 0.0 && dist < 40.0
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
// penanda audio parry ala Clair Obscur: denting berbunyi tepat
// PARRY_CUE_LEAD detik sebelum terjangan mendarat (jarak < 40), untuk
// slime maupun brute -- satu ritme yang dihafal telinga: dengar denting,
// langsung tekan Parry. Lead 0,32 = jendela 0,22 + ruang reaksi 0,10,
// jadi tekan 0,10-0,32 dtk setelah bunyi tetap tertangkis.
pub(crate) const PARRY_CUE_LEAD: f32 = 0.32;
// cue yang terlambat karena throttle antar-musuh tidak boleh berbunyi
// sesudah serangan mendarat/melewati pemain: ritme yang diajarkan rusak.
// Di bawah lantai ini cue dilewati saja (terlalu mepet untuk ditekan).
pub(crate) fn parry_cue_due(eta: f32) -> bool { (0.10..=PARRY_CUE_LEAD).contains(&eta) }
pub(crate) fn lunge_speed(brute: bool, chapter: usize) -> f32 {
    if brute { 300.0 } else { (330.0 + chapter as f32 * 18.0).min(460.0) }
}
// ETA terjangan mendarat dari fisika lunge yang sebenarnya: kecepatan
// meluruh exp(-1,1t), jadi jarak tempuh = speed/1,1 * (1 - exp(-1,1t)).
// speed = kecepatan awal saat Windup, kecepatan saat ini saat Lunge.
pub(crate) fn parry_cue_eta(state: SlimeState, state_t: f32, dist: f32, brute: bool,
                 speed: f32) -> Option<f32> {
    let travel = (dist - 40.0).max(0.0);
    let ratio = 1.1 * travel / speed.max(1.0);
    if ratio >= 1.0 { return None; } // terjangan kehabisan tenaga sebelum kena
    let flight = -(1.0 - ratio).ln() / 1.1;
    match state {
        SlimeState::Windup => Some((windup_time(brute) - state_t).max(0.0) + flight),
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
pub(crate) fn cue_sound_index(brute: bool, step: usize) -> usize {
    let step = step.min(4);
    match (brute, step) {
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
        && closing > 45.0 && (dist - 30.0) / closing <= 0.45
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
pub(crate) fn companion_stance_target(slimes: &[Slime], from: Vec2,
                                       range: f32) -> Option<usize> {
    slimes.iter().enumerate()
        .map(|(i, sl)| (i, (sl.pos - from).length()))
        .filter(|&(i, d)| d <= range && companion_engaged(slimes[i].state))
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .map(|(i, _)| i)
}
pub(crate) fn companion_target(slimes: &[Slime], from: Vec2, range: f32,
                    engaged_only: bool) -> Option<usize> {
    slimes.iter().enumerate()
        .map(|(i, sl)| (i, (sl.pos - from).length()))
        .filter(|&(i, d)| d <= range
            && (!engaged_only || companion_engaged(slimes[i].state))
            && !shot_blocked(from, slimes[i].pos - vec2(0.0, 10.0)))
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .map(|(i, _)| i)
}
// auto-aim senjata jarak jauh (panah + sihir, serangan biasa maupun skill):
// arah dikunci ke musuh terdekat dalam jangkauan + kerucut hadap yang
// terlihat (tidak tertutup rumah/pohon) HANYA saat dilepas, dengan lead
// gerakan target; sesudah itu proyektil terbang lurus, tanpa homing.
// Tidak ada target layak -> tembak ke arah hadap seperti biasa.
pub(crate) fn auto_aim_direction(slimes: &[Slime], from: Vec2, facing: Vec2, speed: f32,
                      range: f32, min_dot: f32) -> Vec2 {
    let mut best: Option<(f32, Vec2)> = None;
    for sl in slimes {
        let center = sl.pos - vec2(0.0, 10.0);
        let to = center - from;
        let dist = to.length();
        if dist < 1.0 || dist > range { continue; }
        if (to / dist).dot(facing) < min_dot { continue; } // di luar kerucut
        if shot_blocked(from, center) { continue; } // tertutup rumah/pohon
        if best.map_or(true, |(d, _)| dist < d) {
            best = Some((dist, aim_direction(from, center, sl.vel, speed)));
        }
    }
    match best {
        Some((_, dir)) if dir != vec2(0.0, 0.0) => dir,
        _ => facing,
    }
}
