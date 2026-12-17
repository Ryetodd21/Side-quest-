// Aturan mage murni (dipisah dari combat.rs 2026-12-17,
// behavior-preserving): lima elemen, catalyst cast,
// orb/skill sihir. Angka spek user tidak berubah.
use crate::*;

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
