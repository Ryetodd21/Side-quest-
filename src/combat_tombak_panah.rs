// Aturan tombak + panah murni (dipisah dari combat.rs
// 2026-12-17, behavior-preserving): hierarki damage,
// coil-thrust/terjang tombak, tarik/rolling shot panah.
use crate::*;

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
