// Audio HD: 39 suara rekaman asli berlisensi bebas ter-embed
// (base64 di sfx_data.rs, kredit SOUNDS.md) + sintesis di kode
// untuk musik tema RPG/cue/warga/masjid/monster. Mesin: osilator harmonik, noise
// terfilter (lowpass/highpass sweep), partial logam inharmonik,
// suara vokal forman (suku kata), reverb ruang kecil (comb+allpass),
// soft-clip + normalisasi puncak -1 dB (audio-design: headroom,
// loudness konsisten, variasi anti-repetisi, ducking ambient,
// bus master/musik/efek/suara dengan slider kuadrat).
// Pan stereo dibakar ke sampel (API macroquad tidak punya pan):
// suara warga dibuat 3 posisi pan x 2 varian nada per jenis.
// Rate: efek dasar 44,1 kHz (transien + partial logam tinggi);
// varian tertunda (pitch/combo/skill/langkah baru), hewan,
// monster, lapisan ambient, dan suara warga 22,05 kHz --
// partial logam di atas 0,45x rate dibuang (anti-alias, metal());
// tema musik 12 kHz (isi <5,5 kHz).
// memori + waktu generasi tanpa kehilangan yang terdengar.
// Karakter bunyi ditargetkan ke referensi MyInstants terpilih
// (SOUNDS.md): file situs TIDAK di-embed (lisensi personal
// nonkomersial, unggahan user) -- semua suara sintesis orisinal
// di kode yang meniru timbre/ritme/envelope referensinya.
// Suara tertunda (sfx_deferred) digenerasi sesudah frame
// pertama (startup tidak menunggu semuanya); yang belum siap
// memakai pitch_fallback bila ada, bukan senyap.
use crate::*;

pub(crate) const SND_SWING: usize = 0;
pub(crate) const SND_HIT: usize = 1;
pub(crate) const SND_DEATH: usize = 2;
pub(crate) const SND_COOK: usize = 3;
pub(crate) const SND_BLIP: usize = 4;
pub(crate) const SND_CAST: usize = 5;
pub(crate) const SND_SPLASH: usize = 6;
pub(crate) const SND_CATCH: usize = 7;
pub(crate) const SND_VOLLEY: usize = 8;
pub(crate) const SND_HURT: usize = 9;
pub(crate) const SND_LEVELUP: usize = 10; // jingle naik level (dulu pad ambient)
pub(crate) const SND_PARRY: usize = 11;
pub(crate) const SND_SKILL: usize = 12;
pub(crate) const SND_CUE: usize = 13;
pub(crate) const SND_CUE_BRUTE: usize = 14;
pub(crate) const SND_CUE_VAR: usize = 15; // 15-18 varian pitch slime
pub(crate) const SND_CUE_BRUTE_VAR: usize = 19; // 19-22 brute
pub(crate) const SND_CONTACT: usize = 23;
pub(crate) const SND_BLOCK: usize = 24;
pub(crate) const SND_GUARD_BREAK: usize = 25;
pub(crate) const SND_DASH: usize = 26;
pub(crate) const SND_THUNDER: usize = 27;
pub(crate) const SND_STEP_GRASS: usize = 28;
pub(crate) const SND_STEP_DIRT: usize = 29;
pub(crate) const SND_STEP_ASPHALT: usize = 30;
pub(crate) const SND_STEP_WOOD: usize = 31;
pub(crate) const SND_STEP_WATER: usize = 32;
pub(crate) const SND_BOW_DRAW: usize = 33;
pub(crate) const SND_BOW_RELEASE: usize = 34;
pub(crate) const SND_SPEAR: usize = 35;
pub(crate) const SND_ORB: usize = 36;
pub(crate) const SND_COIN: usize = 37;
pub(crate) const SND_QUEST: usize = 38;
pub(crate) const SND_EAT: usize = 39;
pub(crate) const SND_FISH_CAST: usize = 40;
pub(crate) const SND_FISH_BITE: usize = 41;
// suara warga: 6 jenis x 2 varian nada x 3 pan (kiri/tengah/kanan)
pub(crate) const SND_VOICE: usize = 42;
pub(crate) const VOICE_GREET: usize = 0;
pub(crate) const VOICE_ASK: usize = 1;
pub(crate) const VOICE_HELP: usize = 2;
pub(crate) const VOICE_ANNOYED: usize = 3;
pub(crate) const VOICE_FLEE: usize = 4;
pub(crate) const VOICE_CHATTER: usize = 5;
// lapisan ambient tempat/waktu (rekaman asli loop 8,5 dtk;
// masjid sintesis 6 dtk; fallback sintesis 6 dtk, volume
// diatur main.rs)
pub(crate) const SND_AMB_DAY: usize = 78;
pub(crate) const SND_AMB_WATER: usize = 79;
pub(crate) const SND_AMB_MARKET: usize = 80;
pub(crate) const SND_AMB_MOSQUE: usize = 81;
pub(crate) const SND_AMB_NIGHT: usize = 82;
// lapisan alam aset baru: rumpun bambu, hutan jati, angin
// gunung, air terjun (rekaman loop 8,5 dtk, fallback
// sintesis 4 dtk, digenerasi tertunda)
pub(crate) const SND_AMB_BAMBOO: usize = 83;
pub(crate) const SND_AMB_FOREST: usize = 84;
pub(crate) const SND_AMB_MOUNTAIN: usize = 85;
pub(crate) const SND_AMB_FALLS: usize = 86;
// tema musik RPG terkomposisi (loop 4 bar, sequencer di bawah):
// judul/desa/ladang/hutan-malam/pesisir/tempur/boss, crossfade
// per state/biome/waktu oleh main.rs (audio-design: musik adaptif
// segmen horizontal, bukan satu loop pad untuk semua keadaan)
pub(crate) const SND_MUS_TITLE: usize = 87;
pub(crate) const SND_MUS_VILLAGE: usize = 88;
#[allow(dead_code)] // indeks terdokumentasi, diakses via rentang tema
pub(crate) const SND_MUS_FIELD: usize = 89;
#[allow(dead_code)] // indeks terdokumentasi, diakses via rentang tema
pub(crate) const SND_MUS_FOREST: usize = 90;
#[allow(dead_code)] // indeks terdokumentasi, diakses via rentang tema
pub(crate) const SND_MUS_COAST: usize = 91;
#[allow(dead_code)] // indeks terdokumentasi, diakses via rentang tema
pub(crate) const SND_MUS_BATTLE: usize = 92;
pub(crate) const SND_MUS_BOSS: usize = 93;
pub(crate) const MUS_THEMES: usize = 7; // SND_MUS_TITLE..=SND_MUS_BOSS
pub(crate) const SND_JINGLE_WIN: usize = 94; // fanfare boss tumbang
pub(crate) const SND_PONGGO_SHRIEK: usize = 95; // jeritan kuyang
// suara monster per keluarga (Alert/aggro, spasial): slime basah,
// buas geram, ular desis, golem gemuruh, air klik, kelelawar
pub(crate) const SND_MON_VOICE: usize = 96; // 96..=101
pub(crate) const MON_VOICES: usize = 6;
// suara hewan ambient sintesis: ayam/bebek/kambing/kucing/
// anjing/katak/burung/camar (urutan AN_* render3d + burung/camar)
pub(crate) const SND_ANIMAL: usize = 102; // 102..=109
pub(crate) const ANIMAL_VOICES: usize = 8;
// stem intensitas tempur vertikal: loop sama panjang/BPM tema
// tempur, dimulai sinkron, volume dari intensitas (audio-design)
pub(crate) const SND_BATTLE_STEM: usize = 110;
// varian pitch pra-generate (+/-6%) untuk SFX kunci: API
// macroquad tanpa pitch per-play, jadi take dipilih acak
pub(crate) const SND_PITCH_VAR: usize = 111; // 8 suara x 2
pub(crate) const PITCH_BASES: [usize; 8] = [
    SND_SWING, SND_HIT, SND_BLIP, SND_STEP_GRASS, SND_STEP_DIRT,
    SND_STEP_ASPHALT, SND_STEP_WOOD, SND_STEP_WATER];
// varian echo ruang (interior/masjid/puncak): reverb + tap
// pantulan dibakar ke sampel, bukan efek per-ruang realtime.
// Echo per take pitch (dasar di SND_ECHO, -6%/+6% di
// SND_ECHO_PITCH): echo satu take saja membatalkan anti-repeat
// langkah kayu interior (selalu take echo yang sama).
pub(crate) const SND_ECHO: usize = 127; // hit/blip/langkah kayu
pub(crate) const ECHO_BASES: [usize; 3] =
    [SND_HIT, SND_BLIP, SND_STEP_WOOD];
// lapisan hujan sintesis orisinal (noise terfilter + tetes,
// bukan rekaman): indeks sesudah echo supaya indeks lama
// tidak bergeser; loop diatur main.rs seperti ambient
pub(crate) const SND_AMB_RAIN: usize = 130;
// varian pitch elemen mage dari suara yang SUDAH ada (orb +
// thunder digeser -6%/+6%, pola PITCH_BASES): 131 orb rendah,
// 132 orb tinggi, 133 thunder rendah, 134 thunder tinggi,
// 135 cast tinggi +12% khusus Nova Cahaya (Heal tetap cast
// dasar: pitch beda jelas, bukan cuma volume). Indeks lama
// tidak bergeser; digenerasi tertunda seperti varian pitch
// lain, belum siap = suara dasar (pitch_fallback).
pub(crate) const SND_ELEM_PITCH: usize = 131; // 2 suara x 2 + nova
pub(crate) const SND_CAST_NOVA: usize = SND_ELEM_PITCH + 4;
// varian timbre combo per senjata x langkah (audit immersive
// 2026-12-13: sebelumnya langkah combo hanya beda volume dari
// satu suara yang sama). 4 senjata x 9 langkah, pitch ladder
// naik per langkah + lapisan metal/thump per band (lihat
// combo_variant); indeks lama tidak bergeser, semua tertunda,
// belum siap = suara dasar senjata (pitch_fallback). Mage:
// varian ini lapisan langkah di bawah orb elemen (identitas
// elemen tetap primer), senjata fisik: suara primer combo.
pub(crate) const SND_COMBO_VAR: usize = 136; // 4 x 9 = 136..=171
pub(crate) const COMBO_VAR_WEAPONS: usize = 4;
pub(crate) const COMBO_VAR_STEPS: usize = 9;
// suara skill fisik per senjata (sebelumnya SND_SKILL generik
// yang sama untuk Tameng/Anti-Sihir/Rage/Api/Terjang):
// 0 Tameng, 1 Anti-Sihir, 2 Terjang, 3 Rage tombak,
// 4 Api panah, 5 Rage panah. Mage tetap per elemen di atas.
pub(crate) const SND_SKILL_VAR: usize = 172; // 172..=177
pub(crate) const SKILL_VAR_COUNT: usize = 6;
pub(crate) const SKILL_TAMENG: usize = 0;
pub(crate) const SKILL_ANTI_SIHIR: usize = 1;
pub(crate) const SKILL_TERJANG: usize = 2;
pub(crate) const SKILL_RAGE_SPEAR: usize = 3;
pub(crate) const SKILL_API_BOW: usize = 4;
pub(crate) const SKILL_RAGE_BOW: usize = 5;
// langkah permukaan yang sebelumnya salah bunyi: batu/gunung
// jatuh ke rumput, sawah jatuh ke air. Batu = kerikil crunch,
// lumpur sawah = squelch rendah; + varian pitch +/-6% keduanya
// (PITCH_BASES lama penuh sampai echo, jadi indeks tempel).
pub(crate) const SND_STEP_ROCK: usize = 178;
pub(crate) const SND_STEP_MUD: usize = 179;
pub(crate) const SND_STEP_PITCH: usize = 180; // batu/lumpur x 2
// echo take pitch -6%/+6% untuk 3 ECHO_BASES (hit/blip/kayu):
// indeks tempel sesudah langkah, dasar echo tetap 127..=129
pub(crate) const SND_ECHO_PITCH: usize = 184; // 3 dasar x 2
pub(crate) const SND_COUNT: usize = 190;
pub(crate) const AMB_LAYERS: usize = 9; // SND_AMB_DAY..=SND_AMB_FALLS
pub(crate) const SAMPLE_RATE: u32 = 44100;
pub(crate) const AMBIENT_RATE: u32 = 22050;
// tema/jingle di 12 kHz: isinya <5,5 kHz (melodi/bass/drum
// sintesis, partial metalofon tertinggi ~3,2 kHz), 7 loop 4-bar
// tetap ramping memori; macroquad resample saat mix
pub(crate) const MUSIC_RATE: u32 = 12000;

// bus volume (audio-design: slider menggerakkan bus, bukan klip;
// ducking ambient terpisah dari slider musik pemain)
pub(crate) const BUS_MASTER: usize = 0;
pub(crate) const BUS_MUSIC: usize = 1;
pub(crate) const BUS_SFX: usize = 2;
pub(crate) const BUS_VOICE: usize = 3;
// slider 0..1 -> gain kuadrat: perubahan terdengar merata di
// seluruh travel; linear menumpuk perubahan di seperlima bawah.
// 0 = senyap sejati (mute bus), 1 = level bawaan persis.
pub(crate) fn bus_gain(slider: f32) -> f32 {
    // NaN/inf dari save/slider basi = senyap, bukan NaN ke mixer
    if !slider.is_finite() { return 0.0; }
    let s = slider.clamp(0.0, 1.0);
    s * s
}
// langkah slider panel suara: clamp 0..1 + bulat 10%.
// Hasil == nilai lama (ketuk + di 100% / - di 0%) berarti
// tidak berubah: pemanggil tidak autosave/probe.
pub(crate) fn vol_step(cur: f32, delta: f32) -> f32 {
    let cur = if cur.is_finite() { cur } else { 0.0 };
    ((cur + delta).clamp(0.0, 1.0) * 10.0).round() / 10.0
}
// umpan balik panel per bus: suara wakil bus itu sendiri
// (musik = jingle bus musik, bukan tema loop; master =
// blip UI) supaya level yang didengar = slider yang diubah.
pub(crate) fn sound_probe(bus: usize) -> (usize, f32) {
    [(SND_BLIP, 0.8), (SND_LEVELUP, 0.45),
     (SND_SWING, 0.8), (SND_VOICE + 1, 0.8)][bus.min(3)]
}
// bus pemilik suara: warga -> suara, musik+lapisan -> musik,
// sisanya efek (termasuk UI). Tidak ada suara yang lolos bus.
pub(crate) fn sfx_bus(i: usize) -> usize {
    if (SND_VOICE..SND_AMB_DAY).contains(&i) { BUS_VOICE }
    else if i == SND_LEVELUP || i == SND_JINGLE_WIN
        || i == SND_BATTLE_STEM || i == SND_AMB_RAIN
        // hewan BUKAN musik: suara dunia spasial -> bus efek,
        // supaya slider musik tidak membungkam ayam/katak dan
        // slider efek mengendalikan semua suara dunia (audit
        // immersive: sebelumnya hewan di bus musik = mismatch)
        || (SND_MUS_TITLE..=SND_MUS_BOSS).contains(&i)
        || (SND_AMB_DAY..=SND_AMB_FALLS).contains(&i) {
        BUS_MUSIC
    } else { BUS_SFX }
}
// rate sintesis per suara (lihat header): musik/ambient/warga
// separuh rate, efek tetap penuh.
pub(crate) fn sound_rate(i: usize) -> u32 {
    if i == SND_BATTLE_STEM { 10000 } // drum/bass/metal <4 kHz
    else if i == SND_LEVELUP || i == SND_JINGLE_WIN
        || (SND_MUS_TITLE..=SND_MUS_BOSS).contains(&i) { MUSIC_RATE }
    // hewan 22,05 kHz (bukan 12 kHz tema): forman sampai
    // ~3,4 kHz + harmoniknya butuh ruang di atas 6 kHz
    // supaya kokok/embik tidak tumpul seperti dari radio
    else if (SND_MON_VOICE..SND_MON_VOICE + MON_VOICES).contains(&i)
        || (SND_ANIMAL..SND_ANIMAL + ANIMAL_VOICES).contains(&i)
        || i >= SND_PITCH_VAR {
        AMBIENT_RATE // isi <7 kHz, separuh memori
    } else if sfx_bus(i) == BUS_SFX { SAMPLE_RATE }
    else { AMBIENT_RATE }
}
// suara yang digenerasi tertunda sesudah frame pertama (tema
// judul/jingle/jeritan/lapisan siang/efek dasar siap sebelum
// judul tampil). Urutan: lapisan ambient + hujan (hujan bisa
// turun sejak awal, jangan menunggu ekor antrean), lalu blok
// combo/skill/langkah/echo-pitch 136..=189 (suara tempur/
// langkah paling sering terdengar -- sebelum 36 suara warga
// yang jarang), echo dasar 127..=129 tepat sesudah echo-pitch
// (pasangan take-nya), lalu pitch elemen mage 131..=135 (orb/
// skill mage langsung beda elemen), lalu warga/tema/monster
// dan ekor hewan/stem/varian pitch 102..=126 (terpisah dari
// echo/hujan di atas, tanpa duplikat).
pub(crate) fn sfx_deferred() -> Vec<usize> {
    let mut v: Vec<usize> = (SND_AMB_WATER..=SND_AMB_FALLS).collect();
    v.push(SND_AMB_RAIN);
    v.extend(SND_COMBO_VAR..SND_COUNT);
    v.extend(SND_ECHO..SND_AMB_RAIN);
    v.extend(SND_ELEM_PITCH..SND_COMBO_VAR);
    v.extend(SND_VOICE..SND_AMB_DAY);
    v.extend(SND_MUS_VILLAGE..=SND_MUS_BOSS);
    v.extend(SND_MON_VOICE..SND_MON_VOICE + MON_VOICES);
    v.extend(SND_ANIMAL..SND_ECHO);
    v
}

// rate sintesis aktif thread ini; primitif di bawah membacanya
// supaya satu jalur kode melayani 44,1k dan 22,05k. with_rate
// selalu memulihkan rate lama (tes berjalan paralel per thread).
thread_local! {
    static RATE: std::cell::Cell<u32> =
        const { std::cell::Cell::new(SAMPLE_RATE) };
}
fn rate() -> u32 { RATE.with(|r| r.get()) }
fn rate_f() -> f32 { rate() as f32 }
pub(crate) fn with_rate<T>(r: u32, f: impl FnOnce() -> T) -> T {
    RATE.with(|cell| {
        let old = cell.replace(r);
        let out = f();
        cell.set(old);
        out
    })
}
// koefisien lowpass per-sampel diskalakan ke rate aktif supaya
// frekuensi cutoff (Hz) sama di 22,05k dan 44,1k.
fn lp_coef(c: f32) -> f32 {
    1.0 - (1.0 - c.clamp(0.0, 1.0)).powf(44100.0 / rate_f())
}

type Buf = Vec<[f32; 2]>;
fn buf(dur: f32) -> Buf { vec![[0.0, 0.0]; (dur * rate_f()) as usize] }
fn pan_gains(pan: f32) -> (f32, f32) {
    // equal-power pan
    let a = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
    (a.cos(), a.sin())
}
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 9) as f32 / 4194304.0 - 1.0
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * (self.next() * 0.5 + 0.5)
    }
}
// osilator harmonik dengan sapuan frekuensi + envelope serang/luruh
#[allow(clippy::too_many_arguments)]
fn osc(b: &mut Buf, start: f32, dur: f32, f0: f32, f1: f32, vol: f32,
       pan: f32, harm: &[(f32, f32)], decay: f32) {
    let (gl, gr) = pan_gains(pan);
    let s0 = (start * rate_f()) as usize;
    let n = (dur * rate_f()) as usize;
    let mut phase = 0.0f32;
    for i in 0..n {
        let Some(slot) = b.get_mut(s0 + i) else { break };
        let t = i as f32 / n.max(1) as f32;
        let f = f0 + (f1 - f0) * t;
        phase += f / rate_f();
        let env = (t * 60.0).min(1.0) * (-t * decay).exp()
            * (1.0 - t * t * 0.25);
        let mut v = 0.0f32;
        for &(m, a) in harm {
            v += (phase * m * std::f32::consts::TAU).sin() * a;
        }
        slot[0] += v * env * vol * gl;
        slot[1] += v * env * vol * gr;
    }
}
// noise stereo terfilter: lp0->lp1 sweep lowpass, hp = porsi highpass
// (white - lowpass), env: 0 luruh, 1 naik-turun (whoosh), 2 tahan
#[allow(clippy::too_many_arguments)]
fn noise(b: &mut Buf, start: f32, dur: f32, vol: f32, pan: f32,
         lp0: f32, lp1: f32, hp: f32, env_kind: u8, seed: u32) {
    let (gl, gr) = pan_gains(pan);
    let s0 = (start * rate_f()) as usize;
    let n = (dur * rate_f()) as usize;
    let (mut rl, mut rr) = (Rng(seed), Rng(seed ^ 0x9e37_79b9));
    let (mut ll, mut lr) = (0.0f32, 0.0f32);
    for i in 0..n {
        let Some(slot) = b.get_mut(s0 + i) else { break };
        let t = i as f32 / n.max(1) as f32;
        let c = lp_coef(lp0 + (lp1 - lp0) * t);
        let (wl, wr) = (rl.next(), rr.next());
        ll += (wl - ll) * c;
        lr += (wr - lr) * c;
        let env = match env_kind {
            1 => (t * std::f32::consts::PI).sin().powf(1.4),
            2 => (t * 30.0).min(1.0) * ((1.0 - t) * 30.0).min(1.0),
            _ => (t * 80.0).min(1.0) * (-t * 4.5).exp(),
        };
        slot[0] += (ll + (wl - ll) * hp) * env * vol * gl;
        slot[1] += (lr + (wr - lr) * hp) * env * vol * gr;
    }
}
// partial logam aman di rate aktif: di atas 0,45x rate
// (Nyquist x 0,9) partial alias jadi nada palsu, terutama
// varian 22,05 kHz + tema 12 kHz -- buang, bukan lipat.
pub(crate) fn metal_partial_ok(f: f32, m: f32) -> bool {
    f * m <= rate_f() * 0.45
}
// logam: partial inharmonik, tiap partial luruh beda kecepatan
fn metal(b: &mut Buf, start: f32, f: f32, vol: f32, pan: f32, dur: f32) {
    for (m, a, d) in [(1.0, 1.0, 6.0), (1.68, 0.55, 9.0),
                      (2.74, 0.32, 13.0), (4.07, 0.16, 19.0),
                      (5.43, 0.07, 26.0)] {
        if !metal_partial_ok(f, m) { continue; }
        osc(b, start, dur, f * m, f * m * 0.998, vol * a, pan,
            &[(1.0, 1.0)], d);
    }
    noise(b, start, 0.025, vol * 0.35, pan, 0.85, 0.6, 0.7, 0, 0x51ab);
}
// dentum badan: sine jatuh + klik noise rendah (hit/block/langkah)
fn thump(b: &mut Buf, start: f32, f0: f32, f1: f32, vol: f32,
         pan: f32, dur: f32) {
    osc(b, start, dur, f0, f1, vol, pan,
        &[(1.0, 1.0), (2.0, 0.35), (3.0, 0.12)], 7.0);
    noise(b, start, dur * 0.5, vol * 0.4, pan, 0.10, 0.05, 0.0, 0, 0x77c3);
}
// satu suku kata vokal forman: sumber harmonik f0 disaring forman
// F1/F2 (gaussian di domain harmonik) + napas; bunyi seperti suara
// manusia bergumam, bukan kata -- sapaan warga tanpa aset rekaman.
#[allow(clippy::too_many_arguments)]
fn syllable(b: &mut Buf, start: f32, dur: f32, f0a: f32, f0b: f32,
            vol: f32, pan: f32, f1: f32, f2: f32, rough: f32) {
    let (gl, gr) = pan_gains(pan);
    let s0 = (start * rate_f()) as usize;
    let n = (dur * rate_f()) as usize;
    let mut phase = 0.0f32;
    let mut rng = Rng(0xbeef ^ (start * 1000.0) as u32);
    let mut lp = 0.0f32;
    // amplitudo forman per harmonik sekali hitung (f0 sapuan kecil)
    let f0m = (f0a + f0b) * 0.5;
    let mut amps = [0.0f32; 12];
    for (k, a) in amps.iter_mut().enumerate() {
        let fk = f0m * (k + 1) as f32;
        if fk <= 5200.0 {
            *a = ((-( (fk - f1) / 260.0).powi(2)).exp()
                + 0.65 * (-((fk - f2) / 420.0).powi(2)).exp()
                + 0.16) / (k + 1) as f32;
        }
    }
    for i in 0..n {
        let Some(slot) = b.get_mut(s0 + i) else { break };
        let t = i as f32 / n.max(1) as f32;
        let f0 = f0a + (f0b - f0a) * t;
        phase += f0 / rate_f();
        let env = (t * 14.0).min(1.0) * ((1.0 - t) * 7.0).min(1.0);
        let mut v = 0.0f32;
        for (k, &a) in amps.iter().enumerate() {
            if a > 0.0 {
                v += (phase * (k + 1) as f32
                      * std::f32::consts::TAU).sin() * a;
            }
        }
        let w = rng.next();
        lp += (w - lp) * lp_coef(0.25);
        v = v * 0.55 + lp * (0.05 + rough * 0.22);
        // vibrato halus + jitter kasar saat kesal
        let vib = 1.0 + 0.012 * (t * 34.0).sin()
            + rough * 0.05 * (t * 91.0).sin();
        slot[0] += v * env * vol * vib * gl;
        slot[1] += v * env * vol * vib * gr;
    }
}
// sapaan warga: 2-3 suku kata, kontur nada per jenis emosi
fn voice(kind: usize, variant: usize, pan: f32) -> Buf {
    let base = [118.0f32, 196.0][variant % 2]; // suara rendah/tinggi
    let (dur, syl): (f32, &[(f32, f32, f32, f32, f32)]) = match kind {
        // (mulai, dur, f0 awal x, f0 akhir x, forman1)
        VOICE_GREET => (0.62, &[(0.0, 0.20, 1.0, 1.14, 620.0),
                                (0.21, 0.34, 1.16, 0.98, 540.0)]),
        VOICE_ASK => (0.70, &[(0.0, 0.18, 0.98, 1.05, 560.0),
                              (0.19, 0.20, 1.04, 1.10, 660.0),
                              (0.40, 0.26, 1.10, 1.30, 600.0)]),
        VOICE_HELP => (0.78, &[(0.0, 0.22, 1.05, 1.18, 700.0),
                               (0.23, 0.22, 1.16, 1.10, 620.0),
                               (0.46, 0.28, 1.08, 0.94, 520.0)]),
        VOICE_ANNOYED => (0.55, &[(0.0, 0.20, 1.12, 0.92, 480.0),
                                  (0.21, 0.28, 0.98, 0.80, 430.0)]),
        VOICE_FLEE => (0.72, &[(0.0, 0.16, 1.35, 1.55, 760.0),
                               (0.17, 0.16, 1.45, 1.60, 720.0),
                               (0.34, 0.30, 1.50, 1.15, 640.0)]),
        _ => (0.85, &[(0.0, 0.16, 0.95, 1.02, 520.0),
                      (0.17, 0.15, 1.03, 0.97, 600.0),
                      (0.33, 0.17, 0.98, 1.06, 540.0),
                      (0.51, 0.26, 1.02, 0.92, 500.0)]),
    };
    let rough = match kind {
        VOICE_ANNOYED => 0.8, VOICE_FLEE => 0.45,
        VOICE_CHATTER => 0.15, _ => 0.0,
    };
    let vol = if kind == VOICE_CHATTER { 0.34 } else { 0.62 };
    let mut b = buf(dur);
    for &(st, d, xa, xb, f1) in syl {
        syllable(&mut b, st, d, base * xa, base * xb, vol, pan,
                 f1, f1 * 2.6, rough);
    }
    b
}
// reverb ruang kecil: 4 comb + 2 allpass per kanal (Schroeder)
fn reverb(b: &mut Buf, amount: f32) {
    if amount < 0.05 { return; }
    let ds = |d: usize| ((d as f32 * rate_f() / 44100.0) as usize).max(1);
    for ch in 0..2 {
        let dry: Vec<f32> = b.iter().map(|s| s[ch]).collect();
        let mut wet = vec![0.0f32; dry.len()];
        for (delay, fb) in [(ds(1557), 0.72f32), (ds(1617), 0.70),
                            (ds(1491), 0.68), (ds(1422), 0.66)] {
            let mut line = vec![0.0f32; delay];
            let mut idx = 0usize;
            let mut lp = 0.0f32;
            for i in 0..dry.len() {
                let y = line[idx];
                lp += (y - lp) * lp_coef(0.32); // dinding menyerap treble
                line[idx] = dry[i] * 0.24 + lp * fb;
                wet[i] += y * 0.25;
                idx = (idx + 1) % delay;
            }
        }
        for delay in [ds(225), ds(556)] {
            let mut line = vec![0.0f32; delay];
            let mut idx = 0usize;
            for i in 0..wet.len() {
                let y = line[idx];
                let x = wet[i];
                line[idx] = x + y * 0.5;
                wet[i] = y - x * 0.5;
                idx = (idx + 1) % delay;
            }
        }
        for i in 0..b.len() { b[i][ch] += wet[i] * amount; }
    }
}
// master: reverb -> soft-clip -> normalisasi puncak -> fade tepi
// (tanpa klik, tanpa clipping; puncak -1 dB = 0,89)
fn master(mut b: Buf, peak: f32, rev: f32) -> Vec<i16> {
    // lebar stereo Haas: kanal kanan tertunda 0,3 ms tercampur,
    // suara tengah pun terasa beruang, bukan mono ganda
    let (d1, d2) = (((14.0 * rate_f() / 44100.0) as usize).max(1),
                    ((7.0 * rate_f() / 44100.0) as usize).max(1));
    for i in (d1..b.len()).rev() {
        b[i][1] = b[i][1] * 0.82 + b[i - d1][1] * 0.30;
        b[i][0] = b[i][0] * 0.96 + b[i - d2][0] * 0.10;
    }
    reverb(&mut b, rev);
    let mut mx = 0.0f32;
    for s in b.iter_mut() {
        for v in s.iter_mut() {
            *v = (*v).clamp(-3.0, 3.0);
            *v = *v / (1.0 + v.abs() * 0.55); // soft knee
            mx = mx.max(v.abs());
        }
    }
    let g = if mx > 0.001 { peak / mx } else { 0.0 };
    let n = b.len();
    let fade = (0.004 * rate_f()) as usize;
    let mut out = Vec::with_capacity(n * 2);
    for (i, s) in b.iter().enumerate() {
        let f = ((i as f32 / fade.max(1) as f32).min(1.0)
            * ((n - i) as f32 / fade.max(1) as f32).min(1.0))
            .clamp(0.0, 1.0);
        for v in s {
            out.push((v * g * f * 32767.0).clamp(-32767.0, 32767.0) as i16);
        }
    }
    out
}
pub(crate) fn wav_bytes(samples: &[i16], rate: u32) -> Vec<u8> {
    // stereo interleaved 16-bit PCM
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    let data_len = (samples.len() * 2) as u32;
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes()); // stereo
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 4).to_le_bytes());
    out.extend_from_slice(&4u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &v in samples { out.extend_from_slice(&v.to_le_bytes()); }
    out
}
// loop mulus: buat lebih panjang, lipat ekor ke kepala (crossfade)
fn loop_wrap(mut b: Buf, keep: f32) -> Buf {
    let n = (keep * rate_f()) as usize;
    if b.len() <= n { return b; }
    let tail = b.split_off(n);
    for (i, s) in tail.iter().enumerate() {
        let f = 1.0 - i as f32 / tail.len().max(1) as f32;
        if let Some(h) = b.get_mut(i) {
            h[0] += s[0] * f;
            h[1] += s[1] * f;
        }
    }
    b
}
fn bird(b: &mut Buf, start: f32, f: f32, pan: f32, vol: f32, seed: u32) {
    let mut rng = Rng(seed);
    let chirps = 2 + (rng.next() * 0.5 + 0.5) as usize * 2;
    let mut t = start;
    for _ in 0..chirps {
        let d = rng.range(0.06, 0.13);
        // cap 3,4 kHz: sapuan naik + harmonik 2x tetap di bawah
        // Nyquist 11 kHz rate ambient (tanpa alias terdengar)
        let fa = (f * rng.range(0.92, 1.08)).min(3400.0);
        osc(b, t, d, fa, fa * rng.range(1.15, 1.45), vol, pan,
            &[(1.0, 1.0), (2.0, 0.25)], 2.2);
        t += d + rng.range(0.05, 0.14);
    }
}
// ---- musik RPG terkomposisi (sequencer sintesis orisinal) ----
// Audit lama: satu loop pad Am-F-C-G 8 dtk untuk judul/desa/
// tempur/boss = terbaca AI-slop. Kini 7 tema 4-bar berstruktur:
// progresi akor per bar, melodi pentatonik (nuansa pelog:
// metalofon + kendang sintesis, BUKAN rekaman gamelan), bass,
// arpeggio, drum per intensitas. Semua sintesis di kode --
// tidak ada klaim rekaman; aset rekaman tetap 39 CC0/CC-BY lama.
pub(crate) const MUS_TITLE: usize = 0;
pub(crate) const MUS_VILLAGE: usize = 1;
pub(crate) const MUS_FIELD: usize = 2;
pub(crate) const MUS_FOREST: usize = 3;
pub(crate) const MUS_COAST: usize = 4;
pub(crate) const MUS_BATTLE: usize = 5;
pub(crate) const MUS_BOSS: usize = 6;
// volume target per tema (mix: musik di depan ambient, di bawah
// SFX tempur; ducking overlay 0,45x halus di main.rs)
pub(crate) fn theme_vol(kind: usize) -> f32 {
    [0.55f32, 0.48, 0.42, 0.38, 0.45, 0.58, 0.60][kind.min(6)]
}
// pilih tema dari state: judul > boss > tempur > perahu >
// interior/desa > pesisir > hutan > malam > ladang
pub(crate) fn music_theme(title: bool, boss: bool, battle: bool,
                          aboard: bool, biome: u8, night: bool,
                          interior: bool) -> usize {
    if title { MUS_TITLE }
    else if boss { MUS_BOSS }
    else if battle { MUS_BATTLE }
    else if aboard { MUS_COAST }
    else if interior || matches!(biome, BI_DESA | BI_KAMPUS) {
        MUS_VILLAGE
    } else if matches!(biome, BI_PESISIR | BI_LAUT | BI_MANGROVE) {
        MUS_COAST
    } else if matches!(biome, BI_JATI | BI_BAMBU | BI_PINUS) || night {
        MUS_FOREST
    } else { MUS_FIELD }
}
// keluarga suara monster dari jenis (grind.rs MON_*)
pub(crate) fn mon_voice_index(kind: u8) -> usize {
    let fam = match kind {
        MON_PONGGO => return SND_PONGGO_SHRIEK,
        MON_BOAR | MON_HYENA | MON_WOLF => 1, // buas geram
        MON_SNAKE => 2,                       // desis
        MON_GOLEM | MON_BOSS => 3,            // gemuruh batu
        MON_CRAB | MON_LEECH | MON_JELLY => 4, // klik basah
        MON_BAT => 5,                         // pekik
        _ => 0,                               // slime/brute basah
    };
    SND_MON_VOICE + fam
}
// intensitas tempur 0..1 untuk stem vertikal: jumlah musuh
// terlibat + HP rendah + boss; dihaluskan+hysteresis di main
pub(crate) fn battle_intensity(engaged: usize, hp_frac: f32,
                               boss: bool) -> f32 {
    let base = (engaged as f32 / 5.0).min(1.0) * 0.72
        + (1.0 - hp_frac.clamp(0.0, 1.0)) * 0.28;
    if boss { base.max(0.82) } else { base }
}
// take pitch berikutnya tanpa pengulangan langsung, tak bias:
// last 0..2 (0 = dasar, 1 = -6%, 2 = +6%) + roll 0..2 memilih
// rata di antara dua take lain (cara lama roll 0..3 lalu geser
// membuat take sesudah last berpeluang 2/3); last >= 3 = belum
// pernah main, roll 0..3 memilih rata ketiganya.
pub(crate) fn pitch_pick(last: usize, roll: usize) -> usize {
    if last >= 3 { return roll % 3; }
    let r = roll % 2;
    if r < last { r } else { r + 1 }
}
// slot ingatan anti-repeat per suara dasar: 8 PITCH_BASES +
// langkah batu/lumpur = 10 slot, supaya langkah/hit/UI yang
// bergantian tidak saling menghapus ingatan take terakhir.
pub(crate) fn pitch_base_slot(base: usize) -> Option<usize> {
    if let Some(k) = PITCH_BASES.iter().position(|&b| b == base) {
        return Some(k);
    }
    match base {
        SND_STEP_ROCK => Some(8),
        SND_STEP_MUD => Some(9),
        _ => None,
    }
}
pub(crate) fn pitch_variant_index(base: usize, pick: usize)
    -> Option<usize> {
    if pick == 0 { return None; }
    if let Some(k) = PITCH_BASES.iter().position(|&b| b == base) {
        return Some(SND_PITCH_VAR + k * 2 + (pick - 1));
    }
    // langkah batu/lumpur: varian pitch indeks tempel
    match base {
        SND_STEP_ROCK => Some(SND_STEP_PITCH + (pick - 1)),
        SND_STEP_MUD => Some(SND_STEP_PITCH + 2 + (pick - 1)),
        _ => None,
    }
}
// dasar senjata varian combo (fallback + sumber sintesis)
pub(crate) fn combo_base(weapon: usize) -> usize {
    [SND_SWING, SND_SPEAR, SND_BOW_RELEASE, SND_ORB]
        [weapon.min(3)]
}
// indeks varian timbre combo: senjata 0..3 x langkah 0..8,
// clamp liar (langkah dari save/state basi tidak mengindeks
// keluar rentang)
pub(crate) fn combo_sound(weapon: usize, step: u8) -> usize {
    SND_COMBO_VAR + weapon.min(COMBO_VAR_WEAPONS - 1)
        * COMBO_VAR_STEPS
        + (step as usize).min(COMBO_VAR_STEPS - 1)
}
// faktor pitch ladder per senjata: naik monoton per langkah
// (combo terbaca menanjak), tombak paling rendah/berat,
// panah paling ringan; finisher langkah 8 tertinggi semua
pub(crate) fn combo_pitch(weapon: usize, step: u8) -> f32 {
    let (lo, inc) = [(0.92f32, 0.030f32), (0.88, 0.028),
                     (0.94, 0.025), (0.90, 0.030)]
        [weapon.min(3)];
    lo + inc * (step as usize).min(COMBO_VAR_STEPS - 1) as f32
}
// indeks suara skill fisik per jenis SKILL_* (clamp)
pub(crate) fn skill_sound(kind: usize) -> usize {
    SND_SKILL_VAR + kind.min(SKILL_VAR_COUNT - 1)
}
// permukaan langkah dari tile: interior kayu; jalan/plaza
// aspal, gang tanah, sawah lumpur, air percik, batu kerikil,
// sisanya rumput (pohon/pagar tidak terinjak: fallback aman)
pub(crate) fn step_sound(tile: u8, interior: bool) -> usize {
    if interior { return SND_STEP_WOOD; }
    match tile {
        TK_ROAD | TK_PLAZA => SND_STEP_ASPHALT,
        TK_PATH => SND_STEP_DIRT,
        TK_FIELD => SND_STEP_MUD,
        TK_WATER => SND_STEP_WATER,
        TK_ROCK => SND_STEP_ROCK,
        _ => SND_STEP_GRASS,
    }
}
// ducking musik+ambient+hujan saat dialog/toko/peta/bantuan/
// overlay lain: 0,45x (-6,9 dB, audio-design: terdengar tapi
// tidak memompa), terpisah dari slider musik pemain
pub(crate) fn duck_gain(overlay: bool) -> f32 {
    if overlay { 0.45 } else { 1.0 }
}
// langkah ducking per frame menuju target (eksponensial
// ~6/dtk, halus ~0,5 dtk, tanpa lompatan volume seketika dan
// tanpa overshoot); dt NaN/negatif = diam di tempat.
pub(crate) fn duck_step(cur: f32, target: f32, dt: f32) -> f32 {
    if !cur.is_finite() { return target; }
    if !dt.is_finite() || dt <= 0.0 { return cur; }
    cur + (target - cur) * (1.0 - (-dt * 6.0).exp())
}
// suara dasar pengganti varian yang belum tergenerasi
// tertunda (combo/skill/elemen/langkah batu-lumpur): suara
// dasar terdekat yang siap di startup, bukan senyap. Batu ->
// rumput, lumpur -> air (bunyi lama permukaan itu).
pub(crate) fn pitch_fallback(i: usize) -> Option<usize> {
    if (SND_COMBO_VAR..SND_SKILL_VAR).contains(&i) {
        // varian combo belum tergenerasi: suara dasar senjata
        Some(combo_base((i - SND_COMBO_VAR) / COMBO_VAR_STEPS))
    } else if (SND_SKILL_VAR..SND_STEP_ROCK).contains(&i) {
        Some([SND_BLOCK, SND_SKILL, SND_SPEAR, SND_SKILL,
              SND_SKILL, SND_BOW_RELEASE][i - SND_SKILL_VAR])
    } else if i == SND_STEP_ROCK || i == SND_STEP_PITCH
        || i == SND_STEP_PITCH + 1 {
        Some(SND_STEP_GRASS)
    } else if i == SND_STEP_MUD || i == SND_STEP_PITCH + 2
        || i == SND_STEP_PITCH + 3 {
        Some(SND_STEP_WATER)
    } else if i == SND_CAST_NOVA { Some(SND_CAST) }
    else if (SND_ECHO_PITCH..SND_COUNT).contains(&i) {
        // echo take pitch belum siap: suara dasarnya
        Some(ECHO_BASES[(i - SND_ECHO_PITCH) / 2])
    } else if (SND_ELEM_PITCH..SND_ELEM_PITCH + 4).contains(&i) {
        Some(if i < SND_ELEM_PITCH + 2 { SND_ORB }
             else { SND_THUNDER })
    } else { None }
}
// suara orb per elemen: (indeks, pengali volume) -- pitch +
// volume beda tiap elemen dari suara orb yang sama, tanpa
// suara baru. Api rendah, Air dasar lembut, Petir tinggi,
// Tanah rendah paling keras, Cahaya tinggi paling lembut.
pub(crate) fn element_orb_sound(element: u8) -> (usize, f32) {
    match element.min(4) {
        0 => (SND_ELEM_PITCH, 1.00),     // Api: orb -6%
        1 => (SND_ORB, 0.90),            // Air: orb dasar
        2 => (SND_ELEM_PITCH + 1, 0.95), // Petir: orb +6%
        3 => (SND_ELEM_PITCH, 1.08),     // Tanah: orb -6% keras
        _ => (SND_ELEM_PITCH + 1, 0.85), // Cahaya: orb +6% lembut
    }
}
// suara skill per elemen: (indeks, volume) dari suara lama --
// thunder rendah Api/Tanah (volume beda), splash Air, thunder
// tinggi Petir paling keras, cast Cahaya. Sumber beda untuk
// Air/Cahaya DISENGAJA (identitas elemen: ombak = percik air,
// nova = shimmer, bukan thunder digeser pitch); Api/Tanah/
// Petir satu sumber thunder pitch -6%/+6%. Lapisan generik
// SND_SKILL tidak lagi ditumpuk di atas suara elemen mage
// supaya identitas elemen itu tidak tertutup generik.
// (lapisan denting generik SND_SKILL lama dihapus audit
// immersive: timbre langkah/skill kini varian per senjata,
// mage murni suara elemen + lapisan langkah combo pelan)
pub(crate) fn element_skill_sound(element: u8) -> (usize, f32) {
    match element.min(4) {
        0 => (SND_ELEM_PITCH + 2, 0.70), // Meteor: thunder -6%
        1 => (SND_SPLASH, 0.75),         // Ombak: percik air
        2 => (SND_ELEM_PITCH + 3, 1.00), // Petir: thunder +6%
        3 => (SND_ELEM_PITCH + 2, 0.55), // Gempa: thunder -6% pelan
        _ => (SND_CAST_NOVA, 0.80),      // Nova: cast +12%
    }
}
// Heal mage: cast dasar (pitch di bawah Nova +12% di atas,
// supaya dua cast Cahaya/Heal terbaca beda tanpa melihat HUD)
pub(crate) fn mage_heal_sound() -> (usize, f32) {
    (SND_CAST, 0.90)
}
// stamina guard Tanah masuk: denting guard pelan (identitas
// stamina/block), bukan senyap dan bukan suara hit orb lagi
pub(crate) fn tanah_stamina_sound() -> (usize, f32) {
    (SND_BLOCK, 0.65)
}
// varian echo hanya di ruang bergema: interior (termasuk aula
// masjid TK_LANDMARK) atau biome puncak/gunung terbuka.
// Per take pitch anti-repeat (0 dasar, 1 -6%, 2 +6%): echo
// tidak lagi memaksa satu take yang sama di interior.
pub(crate) fn echo_take_index(base: usize, pick: usize,
                              interior: bool, biome: u8)
    -> Option<usize> {
    if !interior && !matches!(biome, BI_PUNCAK | BI_GUNUNG) {
        return None;
    }
    let k = ECHO_BASES.iter().position(|&b| b == base)?;
    match pick {
        0 => Some(SND_ECHO + k),
        1 | 2 => Some(SND_ECHO_PITCH + k * 2 + (pick - 1)),
        _ => None,
    }
}
// hewan terdengar menurut fase: katak petang+malam, sisanya
// bukan malam (petang masih bunyi); indeks SND_ANIMAL+k
pub(crate) fn animal_audible(kind: usize, phase: Phase) -> bool {
    if kind == 5 { // 5 = katak
        matches!(phase, Phase::Evening | Phase::Night)
    } else { phase != Phase::Night }
}
// anti-repeat hewan: buang jenis terakhir HANYA bila ada jenis
// lain; kandidat banyak tapi satu spesies (mis. 5 ayam) tidak
// boleh dibuang semua jadi senyap satu cooldown penuh.
pub(crate) fn animal_anti_repeat<T>(cand: &mut Vec<(usize, T)>,
                                    last: i32) {
    if cand.iter().any(|(k, _)| *k as i32 != last) {
        cand.retain(|(k, _)| *k as i32 != last);
    }
}
fn scale_freq(root: f32, scale: &[f32; 5], deg: i32) -> f32 {
    let oct = deg.div_euclid(5);
    let semi = scale[deg.rem_euclid(5) as usize] + 12.0 * oct as f32;
    root * (semi / 12.0).exp2()
}
// satu tema: (bpm, root, skala, akor/bar, melodi, lead, drum, arp)
// melodi: (langkah-16, derajat skala, panjang langkah)
#[allow(clippy::type_complexity)]
fn theme_spec(kind: usize) -> (f32, f32, [f32; 5],
    [(f32, bool); 4], &'static [(u8, i32, u8)], u8, u8, bool) {
    const MAJ: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];
    const MIN: [f32; 5] = [0.0, 3.0, 5.0, 7.0, 10.0];
    const PHR: [f32; 5] = [0.0, 1.0, 3.0, 7.0, 8.0]; // boss tegang
    match kind {
        MUS_TITLE => (72.0, 293.66, MAJ,
            [(0.0, false), (9.0, true), (5.0, false), (7.0, false)],
            &[(0, 4, 8), (8, 3, 4), (12, 2, 4), (16, 1, 8),
              (24, 2, 4), (28, 3, 4), (32, 4, 8), (40, 5, 4),
              (44, 4, 4), (48, 3, 8), (56, 2, 8)], 2, 0, false),
        MUS_VILLAGE => (96.0, 196.0, MAJ,
            [(0.0, false), (5.0, false), (7.0, false), (9.0, true)],
            &[(0, 2, 4), (4, 3, 4), (8, 4, 4), (12, 3, 4),
              (16, 2, 4), (20, 1, 4), (24, 2, 8), (32, 3, 4),
              (36, 4, 4), (40, 5, 4), (44, 4, 4), (48, 3, 4),
              (52, 2, 4), (56, 1, 4), (60, 0, 4)], 0, 1, true),
        MUS_FIELD => (88.0, 293.66, MAJ,
            [(0.0, false), (5.0, false), (9.0, true), (7.0, false)],
            &[(0, 4, 12), (16, 3, 8), (24, 2, 8), (32, 1, 12),
              (48, 2, 8), (56, 3, 8)], 1, 1, true),
        MUS_FOREST => (66.0, 220.0, MIN,
            [(0.0, true), (-4.0, false), (3.0, false), (-2.0, false)],
            &[(0, 2, 12), (16, 1, 8), (28, 0, 4), (32, 3, 12),
              (48, 2, 8), (60, 1, 4)], 1, 0, false),
        MUS_COAST => (92.0, 174.61, MAJ,
            [(0.0, false), (7.0, false), (9.0, true), (5.0, false)],
            &[(0, 2, 6), (8, 3, 6), (16, 4, 8), (24, 3, 8),
              (32, 2, 6), (40, 1, 6), (48, 2, 8), (56, 0, 8)],
            0, 1, true),
        MUS_BATTLE => (132.0, 146.83, MIN,
            [(0.0, true), (0.0, true), (8.0, false), (10.0, false)],
            &[(0, 0, 3), (4, 0, 3), (8, 2, 3), (12, 1, 3),
              (16, 0, 3), (20, 0, 3), (24, 3, 3), (28, 2, 3),
              (32, 0, 3), (36, 0, 3), (40, 2, 3), (44, 3, 3),
              (48, 4, 6), (56, 3, 3), (60, 2, 3)], 2, 2, false),
        _ => (140.0, 146.83, PHR, // MUS_BOSS
            [(0.0, true), (1.0, false), (0.0, true), (8.0, false)],
            &[(0, 4, 6), (8, 3, 6), (16, 4, 4), (20, 2, 4),
              (24, 1, 8), (32, 4, 6), (40, 5, 6), (48, 3, 4),
              (52, 2, 4), (56, 0, 8)], 2, 2, false),
    }
}
pub(crate) fn theme_loop(kind: usize) -> Vec<i16> {
    let (bpm, root, scale, chords, melody, lead, drum, arp) =
        theme_spec(kind);
    let beat = 60.0 / bpm;
    let step = beat / 4.0; // langkah-16
    let bar = beat * 4.0;
    let total = bar * 4.0;
    let mut b = buf(total + 0.8); // ekor dilipat loop_wrap
    // gong pembuka judul/boss (metalofon rendah sintesis)
    if matches!(kind, MUS_TITLE | MUS_BOSS) {
        metal(&mut b, 0.0, root * 0.5, 0.30, 0.0, 2.2);
    }
    for (bi, &(off, minor)) in chords.iter().enumerate() {
        let t0 = bi as f32 * bar;
        let cr = root * (off / 12.0).exp2();
        let third = if minor { 3.0 } else { 4.0 };
        // pad akor: root+third+fifth detune tipis, pan menyebar
        for (k, semi) in [0.0f32, third, 7.0].iter().enumerate() {
            let f = cr * (semi / 12.0).exp2();
            osc(&mut b, t0, bar * 1.08, f, f,
                0.065, -0.4 + k as f32 * 0.4,
                &[(1.0, 1.0), (2.0, 0.25)], 0.5);
        }
        // bass: drum2 = 8th mendorong, drum1 = ketuk 1+3,
        // drum0 = nada panjang awal bar
        let bass_steps: &[u8] = match drum {
            2 => &[0, 2, 4, 6, 8, 10, 12, 14],
            1 => &[0, 8],
            _ => &[0],
        };
        for &st in bass_steps {
            let fifth = drum == 2 && st % 8 == 6;
            let f = cr * 0.5 * if fifth { 1.5 } else { 1.0 };
            osc(&mut b, t0 + st as f32 * step, step * 3.2, f, f,
                0.30, 0.0, &[(1.0, 1.0), (2.0, 0.30)], 3.0);
        }
        // arpeggio akor 8th (desa/ladang/pesisir): pola naik-turun
        if arp {
            let tones = [0.0f32, third, 7.0, 12.0, 7.0, third];
            for st in (0..16).step_by(2) {
                let semi = tones[(st / 2 + bi) % tones.len()];
                let f = cr * 2.0 * (semi / 12.0).exp2();
                osc(&mut b, t0 + st as f32 * step, step * 2.6, f, f,
                    0.07, if st % 4 == 0 { -0.35 } else { 0.35 },
                    &[(1.0, 1.0), (2.0, 0.35)], 5.0);
            }
        }
        // drum: kendang sintesis (thump+slap) / dorongan tempur
        if drum >= 1 {
            for st in [0u8, 8] {
                thump(&mut b, t0 + st as f32 * step, 150.0, 65.0,
                    if drum == 2 { 0.55 } else { 0.30 }, 0.0, 0.16);
            }
            for st in [4u8, 12] { // slap kendang di ketuk 2+4
                noise(&mut b, t0 + st as f32 * step, 0.09, 0.30,
                      0.1, 0.25, 0.08, 0.45, 0, 0x6b1d + st as u32);
                thump(&mut b, t0 + st as f32 * step, 230.0, 140.0,
                      0.22, 0.1, 0.09);
            }
        }
        if drum == 2 {
            for st in [6u8, 14] { // sinkopasi kick tempur
                thump(&mut b, t0 + st as f32 * step, 140.0, 60.0,
                      0.45, 0.0, 0.14);
            }
            for st in (0..16).step_by(2) { // shaker 8th
                noise(&mut b, t0 + st as f32 * step, 0.05, 0.10,
                      if st % 4 == 0 { -0.3 } else { 0.3 },
                      0.7, 0.5, 0.9, 0, 0x51e7 + st as u32);
            }
        }
    }
    // melodi lead per instrumen: 0 petik, 1 suling, 2 metalofon
    for &(st, deg, len) in melody {
        let f = scale_freq(root * 2.0, &scale, deg);
        let t0 = st as f32 * step;
        let dur = len as f32 * step;
        match lead {
            1 => { // suling: nada + napas noise band + vibrato
                osc(&mut b, t0, dur * 1.15, f, f * 1.004, 0.24, 0.0,
                    &[(1.0, 1.0), (2.0, 0.18), (3.0, 0.05)], 1.1);
                noise(&mut b, t0, dur, 0.045, 0.05, 0.35, 0.25,
                      0.8, 2, 0x5011 + st as u32);
            }
            2 => { // metalofon: bilah + oktaf detune + ketuk kayu
                metal(&mut b, t0, f, 0.20, 0.0, dur * 1.6);
                metal(&mut b, t0 + 0.004, f * 2.003, 0.06, 0.12,
                      dur * 0.9);
                noise(&mut b, t0, 0.03, 0.10, 0.0, 0.5, 0.3, 0.6,
                      0, 0x6e7a + st as u32);
            }
            _ => { // petik: senar + badan kayu + pick noise
                osc(&mut b, t0, dur * 1.3, f, f, 0.26, 0.0,
                    &[(1.0, 1.0), (2.0, 0.40), (3.0, 0.15)], 4.2);
                thump(&mut b, t0, 180.0, 110.0, 0.08, 0.0, 0.09);
                noise(&mut b, t0, 0.025, 0.08, -0.1, 0.6, 0.4, 0.7,
                      0, 0x91c4 + st as u32);
            }
        }
    }
    master(loop_wrap(b, total), 0.50, 0.22)
}
// stem intensitas tempur: timeline persis tema tempur (132 bpm
// 4 bar), lapisan tambahan saja -- kick 16th, bass ostinato,
// shaker rapat, metal offbeat, pad tegang minor-2. Volume
// mengikuti battle_intensity; puncak rendah supaya jumlah
// dengan tema dasar tidak clipping (0,50x0,58 + 0,42x0,5 < -1dB)
pub(crate) fn battle_stem_loop() -> Vec<i16> {
    let beat = 60.0 / 132.0;
    let step = beat / 4.0;
    let total = beat * 16.0;
    let mut b = buf(total + 0.8);
    for bar_i in 0..4 {
        let t0 = bar_i as f32 * beat * 4.0;
        let root = if bar_i < 2 { 146.83f32 }
            else if bar_i == 2 { 174.61 } else { 196.0 };
        // pad tegang: root + minor-2 detune, sangat pelan
        osc(&mut b, t0, beat * 4.1, root * 2.0, root * 2.0,
            0.035, -0.3, &[(1.0, 1.0), (2.0, 0.2)], 0.5);
        osc(&mut b, t0, beat * 4.1, root * 2.0 * 1.059,
            root * 2.0 * 1.059, 0.028, 0.3,
            &[(1.0, 1.0), (2.0, 0.2)], 0.5);
        for st in 0..16u8 {
            let t = t0 + st as f32 * step;
            if st % 4 == 2 { // kick offbeat mendorong
                thump(&mut b, t, 145.0, 58.0, 0.42, 0.0, 0.13);
            }
            // bass ostinato 16th root/root/fifth
            let f = root * 0.5
                * if st % 8 == 6 { 1.5 } else { 1.0 };
            osc(&mut b, t, step * 1.7, f, f, 0.16, 0.0,
                &[(1.0, 1.0), (2.0, 0.35)], 5.0);
            // shaker 16th aksen ganjil
            noise(&mut b, t, 0.04,
                  if st % 2 == 1 { 0.11 } else { 0.05 },
                  if st % 4 < 2 { -0.35 } else { 0.35 },
                  0.75, 0.55, 0.9, 0, 0x57e3 + st as u32);
            if st == 14 { // metal penanda akhir bar
                metal(&mut b, t, root * 4.0, 0.10, 0.2, 0.5);
            }
        }
    }
    master(loop_wrap(b, total), 0.42, 0.18)
}
// suara hewan ambient sintesis (tidak ada rekaman per-hewan
// CC0/CC-BY yang terverifikasi cocok; koleksi OGA campur
// lisensi termasuk CC-BY-SA -- dinyatakan jujur di SOUNDS.md)
fn animal_voice(kind: usize) -> (Buf, f32, f32) {
    let mut b = buf(0.85);
    match kind {
        0 => { // ayam: kokok 3 segmen (naik-tahan-jatuh
            // forman menyempit) + cluck pendek; satu sapuan
            // lama terbaca sirene kecil, bukan ayam
            syllable(&mut b, 0.0, 0.14, 580.0, 860.0, 0.55, -0.1,
                     1500.0, 2900.0, 0.7);
            syllable(&mut b, 0.15, 0.16, 900.0, 940.0, 0.62, 0.0,
                     1350.0, 2650.0, 0.8);
            syllable(&mut b, 0.32, 0.24, 880.0, 480.0, 0.58, 0.1,
                     1150.0, 2300.0, 0.85);
            for st in [0.62f32, 0.73] {
                osc(&mut b, st, 0.06, 980.0, 680.0, 0.32, 0.0,
                    &[(1.0, 1.0), (2.6, 0.4)], 10.0);
            }
        }
        1 => { // bebek: quack nasal (forman rendah rapat +
            // rough penuh) dua hentakan menurun, jeda jelas
            syllable(&mut b, 0.0, 0.17, 360.0, 250.0, 0.78, -0.1,
                     820.0, 1650.0, 1.0);
            syllable(&mut b, 0.24, 0.20, 330.0, 215.0, 0.72, 0.12,
                     780.0, 1550.0, 1.0);
            noise(&mut b, 0.0, 0.42, 0.14, 0.0, 0.2, 0.08, 0.5, 2,
                  0xd00c);
        }
        2 => { // kambing: embik bergetar -- tremolo amplitudo
            // dari 5 segmen pendek tumpang tindih (vibrato
            // syllable saja terbaca nada manusia bergetar)
            for k in 0..5 {
                let st = k as f32 * 0.11;
                syllable(&mut b, st, 0.20,
                         540.0 - k as f32 * 22.0,
                         500.0 - k as f32 * 22.0,
                         if k % 2 == 0 { 0.74 } else { 0.48 },
                         0.0, 1020.0, 2250.0, 1.0);
            }
            syllable(&mut b, 0.05, 0.55, 1080.0, 880.0, 0.18, 0.08,
                     1500.0, 3000.0, 1.0);
        }
        3 => { // kucing: meong "me-ong" forman membuka lalu
            // menutup (F1 naik = mulut membuka), rough rendah
            syllable(&mut b, 0.0, 0.22, 480.0, 640.0, 0.50, -0.08,
                     780.0, 2100.0, 0.15);
            syllable(&mut b, 0.20, 0.28, 660.0, 720.0, 0.58, 0.0,
                     1250.0, 2500.0, 0.2);
            syllable(&mut b, 0.46, 0.30, 680.0, 420.0, 0.44, 0.05,
                     900.0, 2050.0, 0.2);
        }
        4 => { // anjing: gonggong dua hentakan pendek +
            // dentum dada; segmen panjang lama terbaca geram
            syllable(&mut b, 0.0, 0.13, 300.0, 185.0, 0.88, -0.1,
                     720.0, 1500.0, 0.9);
            thump(&mut b, 0.0, 150.0, 85.0, 0.35, 0.0, 0.10);
            syllable(&mut b, 0.22, 0.16, 320.0, 175.0, 0.82, 0.12,
                     700.0, 1450.0, 0.9);
            thump(&mut b, 0.22, 145.0, 80.0, 0.32, 0.05, 0.10);
            noise(&mut b, 0.0, 0.38, 0.16, 0.0, 0.12, 0.05, 0.4,
                  2, 0xd06);
        }
        5 => { // katak: croak denyut kantung suara -- tiap
            // croak 4 pulsa amplitudo cepat di f0 rendah
            for st in [0.0f32, 0.32, 0.60] {
                for j in 0..4 {
                    osc(&mut b, st + j as f32 * 0.045, 0.07,
                        205.0, 155.0,
                        if j % 2 == 0 { 0.68 } else { 0.42 },
                        0.0, &[(1.0, 1.0), (2.0, 0.55),
                               (3.0, 0.3)], 6.0);
                }
                noise(&mut b, st, 0.18, 0.16, 0.1, 0.08, 0.04, 0.3,
                      0, 0xf206 + (st * 100.0) as u32);
            }
        }
        6 => { // burung: kicau dua frasa (primitif bird lama)
            bird(&mut b, 0.02, 2900.0, -0.35, 0.42, 701);
            bird(&mut b, 0.45, 3400.0, 0.4, 0.36, 709);
        }
        _ => { // camar: jerit menurun panjang
            syllable(&mut b, 0.0, 0.55, 1250.0, 720.0, 0.55, -0.15,
                     1800.0, 3400.0, 0.75);
            syllable(&mut b, 0.42, 0.38, 1050.0, 680.0, 0.42, 0.2,
                     1650.0, 3200.0, 0.7);
            noise(&mut b, 0.0, 0.7, 0.14, 0.0, 0.3, 0.12, 0.6, 1,
                  0x6011);
        }
    }
    (b, 0.78, 0.10) // puncak hewan < -1 dB, hadir di bus SFX
}
// resample linear = pitch shift pra-generate (durasi berbanding
// terbalik); dipakai varian +/-6% dari buffer sintesis dasar
fn pitch_shift(b: &Buf, factor: f32) -> Buf {
    let n = ((b.len() as f32 / factor) as usize).max(1);
    (0..n).map(|i| {
        let x = i as f32 * factor;
        let j = (x as usize).min(b.len().saturating_sub(1));
        let k = (j + 1).min(b.len().saturating_sub(1));
        let f = x - j as f32;
        [b[j][0] * (1.0 - f) + b[k][0] * f,
         b[j][1] * (1.0 - f) + b[k][1] * f]
    }).collect()
}
// echo ruang dibakar: dua tap pantulan kanal silang + ekor
// (master menambah reverb Schroeder besar di sfx_bytes)
fn echo_tail(b: &Buf) -> Buf {
    let tail = (0.55 * rate_f()) as usize;
    let mut out = vec![[0.0f32; 2]; b.len() + tail];
    for (i, s) in b.iter().enumerate() { out[i] = *s; }
    for (delay, gain) in [(0.17f32, 0.38f32), (0.34, 0.22),
                          (0.50, 0.12)] {
        let d = (delay * rate_f()) as usize;
        for (i, s) in b.iter().enumerate() {
            if let Some(o) = out.get_mut(i + d) {
                o[0] += s[1] * gain; // pantulan menyilang kanal
                o[1] += s[0] * gain;
            }
        }
    }
    out
}
// jingle RPG: naik level (arpeggio pentatonik naik + kilau) dan
// kemenangan boss (fanfare akor + gong), bus musik
fn jingle(win: bool) -> Vec<i16> {
    let scale = [0.0f32, 2.0, 4.0, 7.0, 9.0];
    let root = 293.66f32;
    let notes: &[(u8, i32, u8)] = if win {
        &[(0, 2, 4), (4, 3, 4), (8, 4, 4), (12, 5, 12),
          (24, 4, 4), (28, 5, 16)]
    } else {
        &[(0, 0, 3), (3, 1, 3), (6, 2, 3), (9, 3, 3),
          (12, 4, 10)]
    };
    let step = if win { 0.11 } else { 0.09 };
    let mut b = buf(notes.iter().map(|n| (n.0 + n.2) as f32)
        .fold(0.0f32, f32::max) * step + 0.5);
    if win { metal(&mut b, 0.0, root * 0.5, 0.32, 0.0, 1.8); }
    for &(st, deg, len) in notes {
        let f = scale_freq(root * 2.0, &scale, deg);
        metal(&mut b, st as f32 * step, f, 0.24, 0.0,
              len as f32 * step * 1.8);
        osc(&mut b, st as f32 * step, len as f32 * step * 1.4,
            f * 0.5, f * 0.5, 0.16, 0.0,
            &[(1.0, 1.0), (2.0, 0.3)], 3.0);
    }
    master(b, 0.62, 0.28)
}
// jeritan Ponggo: forman meluncur turun + partial disonan +
// napas noise; horor terbaca, bukan thunder/orb pinjaman
fn ponggo_shriek() -> (Buf, f32, f32) {
    let mut b = buf(1.15);
    syllable(&mut b, 0.0, 0.95, 880.0, 320.0, 0.85, 0.0,
             1150.0, 2600.0, 0.85);
    syllable(&mut b, 0.06, 0.85, 1320.0, 470.0, 0.45, 0.15,
             1500.0, 3100.0, 0.9);
    metal(&mut b, 0.0, 1244.0, 0.20, -0.2, 0.9);
    metal(&mut b, 0.03, 1318.0, 0.16, 0.25, 0.8);
    noise(&mut b, 0.0, 0.8, 0.30, 0.0, 0.35, 0.08, 0.7, 1, 0x90a6);
    (b, 0.89, 0.35)
}
// suara monster per keluarga (sintesis; tidak ada rekaman
// monster berlisensi bebas yang cocok -- dinyatakan jujur)
fn monster_voice(fam: usize) -> (Buf, f32, f32) {
    let mut b = buf(0.7);
    match fam {
        1 => { // buas: geram rendah kasar dua hentakan
            syllable(&mut b, 0.0, 0.30, 95.0, 70.0, 0.9, 0.0,
                     420.0, 900.0, 1.0);
            syllable(&mut b, 0.32, 0.26, 105.0, 65.0, 0.8, 0.1,
                     380.0, 820.0, 1.0);
            noise(&mut b, 0.0, 0.55, 0.25, 0.0, 0.08, 0.04, 0.3, 2,
                  0xb0a2);
        }
        2 => { // ular: desis panjang berdenyut
            for st in [0.0f32, 0.22, 0.44] {
                noise(&mut b, st, 0.20, 0.55, 0.0, 0.75, 0.6, 0.95,
                      1, 0x51a3 + (st * 100.0) as u32);
            }
        }
        3 => { // golem: gemuruh batu + retak
            thump(&mut b, 0.0, 90.0, 38.0, 0.95, 0.0, 0.55);
            noise(&mut b, 0.05, 0.5, 0.5, 0.0, 0.05, 0.015, 0.1, 0,
                  0x901e);
            metal(&mut b, 0.12, 392.0, 0.14, 0.2, 0.4);
        }
        4 => { // air: klik basah beruntun
            for (st, f) in [(0.0f32, 950.0f32), (0.14, 780.0),
                            (0.30, 1100.0)] {
                osc(&mut b, st, 0.12, f, f * 0.45, 0.55, 0.0,
                    &[(1.0, 1.0), (2.7, 0.35)], 10.0);
            }
            noise(&mut b, 0.0, 0.4, 0.3, 0.0, 0.2, 0.05, 0.4, 0,
                  0xc4ab);
        }
        5 => { // kelelawar: pekik tinggi dua kali
            osc(&mut b, 0.0, 0.16, 3400.0, 2100.0, 0.4, -0.2,
                &[(1.0, 1.0), (2.0, 0.2)], 4.0);
            osc(&mut b, 0.20, 0.20, 3600.0, 1900.0, 0.45, 0.2,
                &[(1.0, 1.0), (2.0, 0.2)], 4.0);
        }
        _ => { // slime: squelch basah membal
            osc(&mut b, 0.0, 0.28, 420.0, 180.0, 0.6, 0.0,
                &[(1.0, 1.0), (2.4, 0.3)], 6.0);
            noise(&mut b, 0.0, 0.3, 0.45, 0.1, 0.28, 0.06, 0.3, 0,
                  0x5117);
            osc(&mut b, 0.30, 0.22, 520.0, 240.0, 0.45, -0.1,
                &[(1.0, 1.0), (2.4, 0.3)], 7.0);
        }
    }
    (b, 0.82, 0.12)
}
fn amb_layer(i: usize) -> Vec<i16> {
    // fallback sintesis: alam baru loop 4 dtk, lama 6 dtk,
    // hujan 5,2 dtk (buffer di bawah dilipat ekor 0,8 dtk
    // loop_wrap); rekaman asli 78-80/82-86 loop 8,5 dtk
    // menimpa fallback ini lewat load_bytes
    let dur = if i == SND_AMB_RAIN { 6.0 }
              else if i >= SND_AMB_BAMBOO { 4.8 } else { 6.8 };
    let mut b = buf(dur);
    let mut rng = Rng(0xa11ce ^ i as u32 * 7919);
    match i {
        SND_AMB_DAY => { // angin + daun + burung pagi/siang
            noise(&mut b, 0.0, 6.8, 0.16, -0.3, 0.012, 0.02, 0.10, 2, 11);
            noise(&mut b, 0.0, 6.8, 0.13, 0.35, 0.02, 0.010, 0.14, 2, 23);
            for k in 0..10 {
                bird(&mut b, rng.range(0.2, 5.6), rng.range(2200.0, 4200.0),
                     rng.range(-0.8, 0.8), 0.16, 100 + k);
            }
        }
        SND_AMB_WATER => { // sungai/kolam: desis air + tetes
            noise(&mut b, 0.0, 6.8, 0.40, -0.25, 0.045, 0.030, 0.26, 2, 31);
            noise(&mut b, 0.0, 6.8, 0.36, 0.3, 0.030, 0.048, 0.30, 2, 47);
            noise(&mut b, 0.0, 6.8, 0.18, 0.0, 0.10, 0.14, 0.35, 2, 53);
            for k in 0..10 {
                let f = rng.range(900.0, 1900.0);
                osc(&mut b, rng.range(0.1, 6.2), 0.14, f, f * 0.55, 0.10,
                    rng.range(-0.7, 0.7), &[(1.0, 1.0), (2.7, 0.3)], 9.0);
                let _ = k;
            }
        }
        SND_AMB_MARKET => { // gumam keramaian + langkah + denting jauh
            for k in 0..40 {
                let st = rng.range(0.0, 5.9);
                let base = rng.range(105.0, 235.0);
                syllable(&mut b, st, rng.range(0.12, 0.28), base,
                         base * rng.range(0.92, 1.12), 0.16,
                         rng.range(-0.85, 0.85), rng.range(460.0, 720.0),
                         1500.0, 0.1);
                let _ = k;
            }
            noise(&mut b, 0.0, 6.8, 0.05, 0.0, 0.03, 0.02, 0.2, 2, 59);
            metal(&mut b, 2.3, 2637.0, 0.05, 0.6, 0.5);
            metal(&mut b, 4.9, 2093.0, 0.04, -0.55, 0.5);
        }
        SND_AMB_MOSQUE => { // tenang: angin lembut, air wudu, burung jauh
            noise(&mut b, 0.0, 6.8, 0.08, -0.2, 0.010, 0.014, 0.06, 2, 67);
            noise(&mut b, 0.0, 6.8, 0.14, 0.45, 0.06, 0.045, 0.25, 2, 71);
            osc(&mut b, 0.0, 6.8, 196.0, 196.0, 0.045, -0.3,
                &[(1.0, 1.0), (2.0, 0.3)], 0.08);
            osc(&mut b, 0.0, 6.8, 294.0, 294.0, 0.035, 0.3,
                &[(1.0, 1.0), (2.0, 0.25)], 0.08);
            bird(&mut b, 1.4, 3100.0, -0.6, 0.07, 201);
            bird(&mut b, 4.6, 2700.0, 0.65, 0.06, 207);
        }
        SND_AMB_BAMBOO => { // daun bambu berdesir + ketuk ruas
            noise(&mut b, 0.0, dur, 0.20, -0.35, 0.10, 0.16, 0.30, 2, 211);
            noise(&mut b, 0.0, dur, 0.16, 0.4, 0.16, 0.09, 0.26, 2, 223);
            for k in 0..7 {
                // ketukan batang bambu: partial berongga pendek
                let f = rng.range(620.0, 980.0);
                osc(&mut b, rng.range(0.1, 4.2), 0.16, f, f * 0.94,
                    0.13, rng.range(-0.8, 0.8),
                    &[(1.0, 1.0), (2.76, 0.4), (5.4, 0.15)], 14.0);
                let _ = k;
            }
        }
        SND_AMB_FOREST => { // hutan jati: angin kanopi + burung
            noise(&mut b, 0.0, dur, 0.15, -0.3, 0.014, 0.022, 0.12, 2, 227);
            noise(&mut b, 0.0, dur, 0.12, 0.35, 0.02, 0.012, 0.16, 2, 229);
            for k in 0..6 {
                bird(&mut b, rng.range(0.1, 3.8),
                     rng.range(2100.0, 3600.0),
                     rng.range(-0.85, 0.85), 0.15, 300 + k);
            }
            // ranting patah sesekali
            noise(&mut b, 2.6, 0.07, 0.22, 0.55, 0.4, 0.1, 0.3, 0, 233);
        }
        SND_AMB_MOUNTAIN => { // angin gunung: desau rendah bergelombang
            noise(&mut b, 0.0, dur, 0.30, -0.25, 0.006, 0.010, 0.05, 2, 239);
            noise(&mut b, 0.0, dur, 0.24, 0.3, 0.009, 0.006, 0.07, 2, 241);
            bird(&mut b, 1.2, 2600.0, -0.6, 0.06, 401);
            bird(&mut b, 3.4, 2900.0, 0.65, 0.05, 409);
        }
        SND_AMB_FALLS => { // air terjun: deru air jatuh + gemuruh
            noise(&mut b, 0.0, dur, 0.55, -0.2, 0.05, 0.04, 0.42, 2, 251);
            noise(&mut b, 0.0, dur, 0.48, 0.25, 0.035, 0.06, 0.46, 2, 257);
            noise(&mut b, 0.0, dur, 0.30, 0.0, 0.008, 0.012, 0.10, 2, 263);
        }
        SND_AMB_NIGHT => { // malam: jangkrik stereo + angin rendah + burung hantu
            noise(&mut b, 0.0, 6.8, 0.07, 0.0, 0.008, 0.012, 0.04, 2, 83);
            for k in 0..3 {
                let pan = [-0.75f32, 0.15, 0.8][k];
                let f = [4300.0f32, 4800.0, 3950.0][k];
                let mut t = k as f32 * 0.37;
                while t < 6.4 {
                    for j in 0..6 {
                        osc(&mut b, t + j as f32 * 0.055, 0.04, f, f,
                            0.055, pan, &[(1.0, 1.0)], 3.0);
                    }
                    t += rng.range(0.55, 1.15);
                }
            }
            osc(&mut b, 3.1, 0.42, 392.0, 370.0, 0.10, -0.5,
                &[(1.0, 1.0), (2.0, 0.18)], 2.6);
            osc(&mut b, 3.75, 0.55, 370.0, 349.0, 0.09, -0.5,
                &[(1.0, 1.0), (2.0, 0.18)], 2.4);
        }
        SND_AMB_RAIN => { // hujan sintesis: desis lebar +
            // derai tetes acak stereo; badai = volume naik di
            // main.rs, bukan aset kedua. Puncak master 0,50
            // sama lapisan lain (dites <= -1 dB semua suara).
            noise(&mut b, 0.0, dur, 0.42, -0.25, 0.06, 0.09,
                  0.55, 2, 271);
            noise(&mut b, 0.0, dur, 0.38, 0.3, 0.09, 0.055,
                  0.50, 2, 277);
            noise(&mut b, 0.0, dur, 0.16, 0.0, 0.012, 0.018,
                  0.08, 2, 281); // gemuruh rendah jauh
            for k in 0..90 {
                // tetes: klik noise pendek pan acak
                noise(&mut b, rng.range(0.0, dur - 0.2), 0.05,
                      rng.range(0.05, 0.16),
                      rng.range(-0.9, 0.9), 0.55, 0.2, 0.85,
                      0, 300 + k);
            }
        }
        _ => {} // bukan lapisan: senyap (tidak dipanggil)
    }
    master(loop_wrap(b, dur - 0.8), 0.50, 0.0)
}
fn melody_st(notes: &[(f32, f32)], vol: f32, pan: f32) -> Buf {
    let total: f32 = notes.iter().map(|n| n.1).sum::<f32>() + 0.25;
    let mut b = buf(total);
    let mut t = 0.0f32;
    for &(f, d) in notes {
        osc(&mut b, t, d + 0.22, f, f, vol, pan,
            &[(1.0, 1.0), (2.0, 0.42), (3.0, 0.16), (4.0, 0.05)], 4.2);
        t += d;
    }
    b
}
pub(crate) fn sfx_samples(i: usize) -> (Buf, f32, f32) {
    // (buffer, puncak target, reverb)
    if (SND_VOICE..SND_AMB_DAY).contains(&i) {
        let k = i - SND_VOICE;
        let (kind, variant, pan_i) = (k / 6, (k % 6) / 3, k % 3);
        let pan = [-0.72f32, 0.0, 0.72][pan_i];
        return (voice(kind, variant, pan), 0.72, 0.0);
    }
    match i {
        // tebasan katana: whoosh band naik + siulan bilah tipis
        SND_SWING => {
            let mut b = buf(0.24);
            noise(&mut b, 0.0, 0.20, 0.85, 0.15, 0.03, 0.65, 0.9, 1, 101);
            osc(&mut b, 0.02, 0.16, 3200.0, 1100.0, 0.12, 0.2,
                &[(1.0, 1.0), (2.76, 0.35)], 3.0);
            metal(&mut b, 0.05, 4186.0, 0.10, 0.25, 0.18);
            (b, 0.78, 0.08)
        }
        // tusukan tombak: whoosh sempit cepat + hentakan poros kayu
        SND_SPEAR => {
            let mut b = buf(0.30);
            noise(&mut b, 0.0, 0.24, 0.75, -0.1, 0.02, 0.45, 0.85, 1, 103);
            osc(&mut b, 0.03, 0.18, 2600.0, 1500.0, 0.07, -0.05,
                &[(1.0, 1.0)], 3.5);
            thump(&mut b, 0.16, 180.0, 90.0, 0.35, 0.0, 0.12);
            (b, 0.78, 0.08)
        }
        // kena: thud daging/slime + squelch basah + klik
        SND_HIT => {
            let mut b = buf(0.22);
            thump(&mut b, 0.0, 240.0, 70.0, 0.95, 0.0, 0.16);
            noise(&mut b, 0.0, 0.12, 0.55, 0.1, 0.30, 0.06, 0.25, 0, 107);
            osc(&mut b, 0.01, 0.10, 620.0, 240.0, 0.22, 0.0,
                &[(1.0, 1.0), (2.4, 0.3)], 8.0);
            (b, 0.88, 0.06)
        }
        SND_DEATH => (melody_st(&[(392.0, 0.11), (330.0, 0.11),
                                   (262.0, 0.24)], 0.6, 0.0), 0.72, 0.22),
        // masak: desis wajan + denting sendok + nada selesai
        SND_COOK => {
            let mut b = melody_st(&[(523.25, 0.12), (659.25, 0.12),
                                     (783.99, 0.26)], 0.5, 0.0);
            noise(&mut b, 0.0, 0.42, 0.20, -0.3, 0.5, 0.35, 0.8, 2, 109);
            metal(&mut b, 0.05, 3136.0, 0.10, 0.4, 0.3);
            (b, 0.72, 0.15)
        }
        // makan: kunyah lembut 2x + teguk
        SND_EAT => {
            let mut b = buf(0.65);
            for st in [0.0f32, 0.24] {
                noise(&mut b, st, 0.16, 0.5, 0.0, 0.16, 0.05, 0.15, 0,
                      113 + st as u32);
                thump(&mut b, st + 0.03, 150.0, 90.0, 0.3, 0.0, 0.10);
            }
            osc(&mut b, 0.46, 0.16, 520.0, 300.0, 0.22, 0.0,
                &[(1.0, 1.0), (2.0, 0.3)], 5.0);
            (b, 0.62, 0.05)
        }
        // UI: ketuk kayu/marimba pendek, tidak menusuk
        SND_BLIP => {
            let mut b = buf(0.16);
            osc(&mut b, 0.0, 0.14, 880.0, 880.0, 0.55, 0.0,
                &[(1.0, 1.0), (3.9, 0.28), (9.2, 0.06)], 11.0);
            (b, 0.55, 0.10)
        }
        // sihir umum: sapuan shimmer naik
        SND_CAST => {
            let mut b = buf(0.42);
            noise(&mut b, 0.0, 0.36, 0.4, 0.0, 0.04, 0.5, 0.85, 1, 127);
            for (st, f) in [(0.0f32, 1046.5f32), (0.08, 1318.5),
                            (0.16, 1568.0)] {
                osc(&mut b, st, 0.24, f, f * 1.12, 0.20,
                    (st - 0.08) * 3.0, &[(1.0, 1.0), (2.0, 0.3)], 4.0);
            }
            (b, 0.68, 0.30)
        }
        // orb mage: dengung berdenyut + ekor shimmer
        SND_ORB => {
            let mut b = buf(0.5);
            osc(&mut b, 0.0, 0.44, 330.0, 494.0, 0.5, 0.0,
                &[(1.0, 1.0), (2.0, 0.45), (3.0, 0.2), (4.02, 0.12)], 3.2);
            noise(&mut b, 0.0, 0.4, 0.22, 0.2, 0.05, 0.4, 0.8, 1, 131);
            (b, 0.70, 0.32)
        }
        // percik air realistis: tetes + desis
        SND_SPLASH => {
            let mut b = buf(0.55);
            noise(&mut b, 0.0, 0.45, 0.8, 0.0, 0.22, 0.05, 0.45, 0, 137);
            let mut rng = Rng(139);
            for _ in 0..11 {
                let f = rng.range(700.0, 2200.0);
                osc(&mut b, rng.range(0.02, 0.30), 0.12, f, f * 0.5,
                    0.14, rng.range(-0.6, 0.6),
                    &[(1.0, 1.0), (2.7, 0.3)], 10.0);
            }
            (b, 0.80, 0.12)
        }
        SND_CATCH => {
            let mut b = melody_st(&[(659.25, 0.10), (783.99, 0.10),
                                     (1046.5, 0.28)], 0.55, 0.0);
            noise(&mut b, 0.0, 0.3, 0.3, 0.2, 0.2, 0.06, 0.4, 0, 149);
            (b, 0.74, 0.18)
        }
        // lempar kail: whoosh tali + plop pelampung
        SND_FISH_CAST => {
            let mut b = buf(0.6);
            noise(&mut b, 0.0, 0.34, 0.5, 0.25, 0.03, 0.45, 0.85, 1, 151);
            osc(&mut b, 0.38, 0.18, 720.0, 320.0, 0.4, 0.3,
                &[(1.0, 1.0), (2.5, 0.25)], 8.0);
            noise(&mut b, 0.38, 0.2, 0.35, 0.3, 0.2, 0.05, 0.4, 0, 157);
            (b, 0.72, 0.12)
        }
        // gigitan ikan: plop + riak + denting penanda lembut
        SND_FISH_BITE => {
            let mut b = buf(0.5);
            osc(&mut b, 0.0, 0.16, 880.0, 380.0, 0.55, 0.0,
                &[(1.0, 1.0), (2.6, 0.3)], 8.0);
            noise(&mut b, 0.0, 0.34, 0.55, 0.0, 0.24, 0.05, 0.45, 0, 163);
            metal(&mut b, 0.05, 2093.0, 0.16, 0.0, 0.35);
            (b, 0.78, 0.12)
        }
        // volley pendamping: desis anak panah cepat saja,
        // tanpa siulan nada (keluarga bunyi panah yang sama)
        SND_VOLLEY => {
            let mut b = buf(0.26);
            noise(&mut b, 0.0, 0.20, 0.6, 0.3, 0.05, 0.5, 0.85,
                  1, 167);
            noise(&mut b, 0.05, 0.16, 0.35, -0.3, 0.05, 0.45,
                  0.85, 1, 169);
            (b, 0.72, 0.08)
        }
        // tarik busur: derit kayu + gesek tali saja, TANPA
        // dengung nada (dulu osilator 140-235 Hz berharmonik
        // terdengar seperti dengungan synth aneh)
        SND_BOW_DRAW => {
            let mut b = buf(0.62);
            noise(&mut b, 0.0, 0.55, 0.26, -0.15, 0.05, 0.13,
                  0.30, 2, 173);
            for st in [0.10f32, 0.26, 0.40, 0.50] {
                noise(&mut b, st, 0.06, 0.20, -0.2, 0.25, 0.08,
                      0.35, 0, 179 + (st * 100.0) as u32);
            }
            (b, 0.52, 0.05)
        }
        // lepas panah: snap tali pendek + thock kayu + desis
        // anak panah menjauh; tanpa siulan nada tinggi dan
        // tanpa denting logam (bukan pedang)
        SND_BOW_RELEASE => {
            let mut b = buf(0.38);
            noise(&mut b, 0.0, 0.05, 0.85, 0.0, 0.55, 0.65,
                  0.80, 0, 181);
            noise(&mut b, 0.015, 0.30, 0.55, 0.30, 0.05, 0.45,
                  0.85, 1, 183);
            (b, 0.80, 0.08)
        }
        // terluka: dentum + napas tersentak (bukan nada kotak)
        SND_HURT => {
            let mut b = buf(0.34);
            thump(&mut b, 0.0, 170.0, 75.0, 0.9, 0.0, 0.2);
            noise(&mut b, 0.02, 0.22, 0.4, 0.0, 0.08, 0.3, 0.5, 1, 191);
            syllable(&mut b, 0.0, 0.20, 210.0, 150.0, 0.4, 0.0,
                     620.0, 1600.0, 0.5);
            (b, 0.85, 0.08)
        }
        SND_PONGGO_SHRIEK => ponggo_shriek(),
        _ if (SND_MON_VOICE..SND_MON_VOICE + MON_VOICES)
            .contains(&i) => monster_voice(i - SND_MON_VOICE),
        // parry berhasil: dentang baja kaya partial + kilat
        SND_PARRY => {
            let mut b = buf(0.65);
            metal(&mut b, 0.0, 2093.0, 0.75, 0.0, 0.6);
            metal(&mut b, 0.012, 2637.0, 0.38, 0.15, 0.45);
            noise(&mut b, 0.0, 0.05, 0.5, 0.0, 0.8, 0.5, 0.85, 0, 271);
            thump(&mut b, 0.0, 320.0, 160.0, 0.3, 0.0, 0.12);
            (b, 0.89, 0.20)
        }
        SND_SKILL => (melody_st(&[(523.25, 0.08), (783.99, 0.08),
                                   (1046.5, 0.30)], 0.55, 0.0), 0.76, 0.28),
        // peringatan kontak: ketuk kayu rendah, beda dari denting
        SND_CONTACT => {
            let mut b = buf(0.24);
            osc(&mut b, 0.0, 0.2, 466.0, 349.0, 0.5, 0.0,
                &[(1.0, 1.0), (3.9, 0.3)], 10.0);
            noise(&mut b, 0.0, 0.08, 0.2, 0.0, 0.12, 0.05, 0.1, 0, 193);
            (b, 0.62, 0.08)
        }
        // block: hantaman perisai/bilah teredam, logam rendah
        SND_BLOCK => {
            let mut b = buf(0.34);
            thump(&mut b, 0.0, 196.0, 82.0, 0.95, 0.0, 0.22);
            metal(&mut b, 0.0, 740.0, 0.38, 0.0, 0.28);
            noise(&mut b, 0.0, 0.14, 0.4, 0.0, 0.14, 0.05, 0.15, 0, 197);
            (b, 0.88, 0.10)
        }
        // guard break: retak baja + pecahan jatuh
        SND_GUARD_BREAK => {
            let mut b = buf(0.62);
            noise(&mut b, 0.0, 0.2, 0.85, 0.0, 0.6, 0.2, 0.75, 0, 199);
            metal(&mut b, 0.0, 1180.0, 0.5, -0.2, 0.5);
            metal(&mut b, 0.09, 880.0, 0.38, 0.3, 0.45);
            osc(&mut b, 0.0, 0.45, 340.0, 85.0, 0.5, 0.0,
                &[(1.0, 1.0), (2.0, 0.3)], 5.0);
            (b, 0.89, 0.18)
        }
        // dash: whoosh udara lebar stereo
        SND_DASH => {
            let mut b = buf(0.36);
            noise(&mut b, 0.0, 0.32, 0.9, -0.35, 0.02, 0.4, 0.8, 1, 211);
            noise(&mut b, 0.03, 0.30, 0.7, 0.4, 0.03, 0.5, 0.85, 1, 223);
            (b, 0.80, 0.06)
        }
        // petir: retakan awal + gemuruh bergulung stereo
        SND_THUNDER => {
            let mut b = buf(1.6);
            noise(&mut b, 0.0, 0.14, 0.95, 0.0, 0.9, 0.35, 0.92, 0, 227);
            noise(&mut b, 0.04, 1.45, 0.85, -0.3, 0.05, 0.010, 0.05, 0, 229);
            noise(&mut b, 0.22, 1.3, 0.7, 0.35, 0.04, 0.008, 0.04, 0, 233);
            noise(&mut b, 0.55, 0.9, 0.45, 0.0, 0.02, 0.006, 0.03, 0, 239);
            osc(&mut b, 0.0, 0.9, 110.0, 42.0, 0.65, 0.0,
                &[(1.0, 1.0), (2.0, 0.3)], 2.6);
            (b, 0.89, 0.30)
        }
        // koin: denting dua nada logam kecil
        SND_COIN => {
            let mut b = buf(0.42);
            metal(&mut b, 0.0, 2637.0, 0.5, -0.15, 0.35);
            metal(&mut b, 0.06, 3520.0, 0.46, 0.2, 0.38);
            metal(&mut b, 0.13, 4699.0, 0.20, 0.3, 0.3);
            (b, 0.68, 0.16)
        }
        // quest selesai: fanfare marimba + koin
        SND_QUEST => {
            let mut b = melody_st(&[(523.25, 0.11), (659.25, 0.11),
                                     (783.99, 0.11), (1046.5, 0.34)],
                                  0.58, 0.0);
            metal(&mut b, 0.34, 2637.0, 0.22, 0.25, 0.4);
            (b, 0.78, 0.26)
        }
        // langkah per permukaan
        SND_STEP_GRASS => {
            let mut b = buf(0.18);
            noise(&mut b, 0.0, 0.15, 0.55, 0.0, 0.10, 0.04, 0.35, 0, 239);
            thump(&mut b, 0.0, 110.0, 70.0, 0.22, 0.0, 0.09);
            (b, 0.45, 0.03)
        }
        SND_STEP_DIRT => {
            let mut b = buf(0.18);
            noise(&mut b, 0.0, 0.14, 0.65, 0.0, 0.16, 0.05, 0.3, 0, 241);
            thump(&mut b, 0.0, 130.0, 75.0, 0.35, 0.0, 0.10);
            (b, 0.50, 0.03)
        }
        SND_STEP_ASPHALT => {
            let mut b = buf(0.16);
            noise(&mut b, 0.0, 0.10, 0.5, 0.0, 0.35, 0.12, 0.55, 0, 251);
            thump(&mut b, 0.0, 170.0, 95.0, 0.4, 0.0, 0.09);
            (b, 0.52, 0.05)
        }
        SND_STEP_WOOD => {
            let mut b = buf(0.24);
            osc(&mut b, 0.0, 0.2, 220.0, 165.0, 0.55, 0.0,
                &[(1.0, 1.0), (2.76, 0.35), (5.4, 0.12)], 12.0);
            noise(&mut b, 0.0, 0.06, 0.3, 0.0, 0.25, 0.1, 0.3, 0, 257);
            (b, 0.55, 0.10)
        }
        SND_STEP_WATER => {
            let mut b = buf(0.30);
            noise(&mut b, 0.0, 0.26, 0.6, 0.0, 0.2, 0.05, 0.45, 0, 263);
            osc(&mut b, 0.02, 0.14, 640.0, 330.0, 0.25, 0.1,
                &[(1.0, 1.0), (2.6, 0.3)], 9.0);
            (b, 0.55, 0.08)
        }
        // langkah batu/kerikil gunung: crunch butiran kasar
        // (noise highpass beruntun) + ketuk batu rendah;
        // sebelumnya permukaan ini bunyi rumput
        SND_STEP_ROCK => {
            let mut b = buf(0.22);
            noise(&mut b, 0.0, 0.16, 0.62, 0.0, 0.42, 0.14, 0.75,
                  0, 269);
            noise(&mut b, 0.05, 0.10, 0.4, 0.15, 0.55, 0.2, 0.8,
                  0, 271);
            thump(&mut b, 0.0, 190.0, 105.0, 0.38, 0.0, 0.10);
            osc(&mut b, 0.02, 0.08, 1450.0, 980.0, 0.10, -0.1,
                &[(1.0, 1.0), (2.76, 0.3)], 13.0);
            (b, 0.54, 0.07)
        }
        // langkah lumpur sawah: squelch basah rendah + hisap
        // lepas (sapuan naik pelan), beda dari percik air
        SND_STEP_MUD => {
            let mut b = buf(0.32);
            noise(&mut b, 0.0, 0.24, 0.58, 0.0, 0.09, 0.03, 0.22,
                  0, 277);
            osc(&mut b, 0.0, 0.18, 300.0, 140.0, 0.42, 0.0,
                &[(1.0, 1.0), (2.4, 0.3)], 7.0);
            osc(&mut b, 0.16, 0.14, 260.0, 520.0, 0.20, 0.1,
                &[(1.0, 1.0), (2.6, 0.25)], 8.0);
            (b, 0.54, 0.05)
        }
        // denting penanda parry: logam jernih, ritme/pitch tetap
        _ if cue_freq(i).is_some() => {
            let f = cue_freq(i).unwrap_or(1568.0);
            let mut b = buf(0.42);
            metal(&mut b, 0.0, f, 0.72, 0.0, 0.4);
            (b, 0.82, 0.14)
        }
        // indeks tak dikenal: senyap pendek, bukan ambient
        _ => (vec![[0.0, 0.0]; 64], 0.4, 0.0),
    }
}
// varian timbre combo: buffer sintesis dasar senjata digeser
// pitch ladder langkah + lapisan identitas band: langkah >=3
// denting metal naik per langkah (menggantikan lapisan
// SND_SKILL generik lama), >=6 dentum badan, 8 finisher
// metal+dentum terbesar. Puncak sama dasar (<= -1 dB).
fn combo_variant(weapon: usize, step: u8) -> (Buf, f32, f32) {
    let (base, peak, rev) = sfx_samples(combo_base(weapon));
    let mut b = pitch_shift(&base, combo_pitch(weapon, step));
    let metal_f = [2093.0f32, 1568.0, 2637.0, 1760.0]
        [weapon.min(3)] * (1.0 + step as f32 * 0.05);
    // panah: langkah naik = desis kipas makin lebar saja;
    // denting logam/dentum di lepas panah terdengar aneh
    // (user) -- lapisan itu hanya senjata logam/sihir
    if weapon == 2 {
        if step >= 3 {
            noise(&mut b, 0.03, 0.26, 0.10 + 0.02 * step as f32,
                  -0.35, 0.05, 0.40, 0.85, 1, 0xb0a0 + step as u32);
        }
        if step >= 6 {
            noise(&mut b, 0.06, 0.24, 0.16, 0.40, 0.05, 0.38,
                  0.85, 1, 0xb0b0 + step as u32);
        }
        return (b, peak, rev);
    }
    if step >= 3 {
        metal(&mut b, 0.01, metal_f,
              0.10 + 0.018 * step as f32, 0.15, 0.35);
    }
    if step >= 6 {
        thump(&mut b, 0.0, 170.0, 80.0,
              0.22 + 0.03 * (step - 6) as f32, 0.0, 0.16);
    }
    if step >= 8 {
        metal(&mut b, 0.03, metal_f * 1.5, 0.16, -0.2, 0.45);
    }
    (b, peak, rev)
}
// suara skill fisik per senjata: dasar lama digeser pitch +
// lapisan identitas (Tameng logam rendah, Anti-Sihir shimmer
// tinggi, Terjang dentum poros, Rage geram rendah, Api desis
// bara, Rage panah twang rendah) -- bukan satu SND_SKILL
// generik untuk semua buff lagi.
fn skill_variant(kind: usize) -> (Buf, f32, f32) {
    let (base_i, f) = [(SND_BLOCK, 0.92f32), (SND_SKILL, 1.12),
                       (SND_SPEAR, 0.90), (SND_SKILL, 0.88),
                       (SND_SKILL, 1.06),
                       (SND_BOW_RELEASE, 0.90)]
        [kind.min(SKILL_VAR_COUNT - 1)];
    let (base, peak, rev) = sfx_samples(base_i);
    let mut b = pitch_shift(&base, f);
    match kind.min(SKILL_VAR_COUNT - 1) {
        SKILL_TAMENG => metal(&mut b, 0.0, 659.0, 0.30, 0.0, 0.5),
        SKILL_ANTI_SIHIR => {
            metal(&mut b, 0.02, 3136.0, 0.20, 0.2, 0.5);
            noise(&mut b, 0.0, 0.35, 0.16, -0.1, 0.3, 0.6, 0.85,
                  1, 0xaa11);
        }
        SKILL_TERJANG => {
            thump(&mut b, 0.02, 160.0, 70.0, 0.45, 0.0, 0.18);
            noise(&mut b, 0.0, 0.28, 0.45, 0.2, 0.03, 0.45, 0.85,
                  1, 0x7e12);
        }
        SKILL_RAGE_SPEAR => {
            thump(&mut b, 0.0, 130.0, 60.0, 0.55, 0.0, 0.30);
            syllable(&mut b, 0.0, 0.35, 150.0, 105.0, 0.45, 0.0,
                     560.0, 1400.0, 0.9);
        }
        SKILL_API_BOW => {
            noise(&mut b, 0.0, 0.45, 0.34, 0.1, 0.35, 0.55, 0.9,
                  2, 0xf17e);
            osc(&mut b, 0.0, 0.4, 220.0, 330.0, 0.22, 0.0,
                &[(1.0, 1.0), (2.0, 0.4)], 3.0);
        }
        _ => { // Rage panah: snap tali tegang + desis cepat
            noise(&mut b, 0.0, 0.06, 0.55, 0.0, 0.50, 0.60,
                  0.80, 0, 0x9a6e);
            noise(&mut b, 0.02, 0.30, 0.38, 0.25, 0.05, 0.45,
                  0.85, 1, 0x9a6f);
        }
    }
    (b, peak.max(0.72), rev)
}
pub(crate) fn sfx_bytes(i: usize) -> Vec<u8> {
    let samples = with_rate(sound_rate(i), || {
        if i == SND_BATTLE_STEM {
            battle_stem_loop()
        } else if (SND_ANIMAL..SND_ANIMAL + ANIMAL_VOICES)
            .contains(&i) {
            let (b, peak, rev) = animal_voice(i - SND_ANIMAL);
            master(b, peak, rev)
        } else if (SND_PITCH_VAR..SND_ECHO).contains(&i) {
            let k = i - SND_PITCH_VAR;
            let (b, peak, rev) = sfx_samples(PITCH_BASES[k / 2]);
            let f = if k % 2 == 0 { 0.94 } else { 1.06 };
            master(pitch_shift(&b, f), peak, rev)
        } else if (SND_COMBO_VAR..SND_SKILL_VAR).contains(&i) {
            let k = i - SND_COMBO_VAR;
            let (b, peak, rev) = combo_variant(
                k / COMBO_VAR_STEPS, (k % COMBO_VAR_STEPS) as u8);
            master(b, peak, rev)
        } else if (SND_SKILL_VAR..SND_STEP_ROCK).contains(&i) {
            let (b, peak, rev) = skill_variant(i - SND_SKILL_VAR);
            master(b, peak, rev)
        } else if (SND_STEP_PITCH..SND_ECHO_PITCH).contains(&i) {
            let k = i - SND_STEP_PITCH;
            let (b, peak, rev) = sfx_samples(
                if k < 2 { SND_STEP_ROCK } else { SND_STEP_MUD });
            master(pitch_shift(&b, if k % 2 == 0 { 0.94 }
                                   else { 1.06 }), peak, rev)
        } else if (SND_ECHO_PITCH..SND_COUNT).contains(&i) {
            // echo per take: pitch digeser dulu, lalu ekor echo
            let k = i - SND_ECHO_PITCH;
            let (b, peak, _) = sfx_samples(ECHO_BASES[k / 2]);
            let f = if k % 2 == 0 { 0.94 } else { 1.06 };
            master(echo_tail(&pitch_shift(&b, f)), peak, 0.70)
        } else if (SND_ELEM_PITCH..SND_COMBO_VAR).contains(&i) {
            // varian pitch elemen: orb/thunder lama digeser
            // -6%/+6%, cast Nova +12% (di atas Heal dasar)
            let k = i - SND_ELEM_PITCH;
            let (base, f) = match k {
                0 => (SND_ORB, 0.94),
                1 => (SND_ORB, 1.06),
                2 => (SND_THUNDER, 0.94),
                3 => (SND_THUNDER, 1.06),
                _ => (SND_CAST, 1.12),
            };
            let (b, peak, rev) = sfx_samples(base);
            master(pitch_shift(&b, f), peak, rev)
        } else if (SND_ECHO..SND_ECHO + ECHO_BASES.len())
            .contains(&i) {
            let (b, peak, _) = sfx_samples(ECHO_BASES[i - SND_ECHO]);
            master(echo_tail(&b), peak, 0.70)
        } else if (SND_MUS_TITLE..=SND_MUS_BOSS).contains(&i) {
            theme_loop(i - SND_MUS_TITLE)
        } else if i == SND_LEVELUP {
            jingle(false)
        } else if i == SND_JINGLE_WIN {
            jingle(true)
        } else if (SND_AMB_DAY..=SND_AMB_FALLS).contains(&i)
            || i == SND_AMB_RAIN {
            amb_layer(i)
        } else {
            let (b, peak, rev) = sfx_samples(i);
            master(b, peak, rev)
        }
    });
    wav_bytes(&samples, sound_rate(i))
}
// Suara rekaman asli berlisensi bebas (CC0/CC-BY, kredit di
// SOUNDS.md) ter-embed OGG Vorbis sebagai base64 teks di
// sfx_data.rs (repo snapshot teks menolak biner; regenerasi
// via tools/gen-sfx-data.py). Indeks tanpa rekaman asli
// (musik, cue parry pitch presisi, suara warga forman,
// masjid) tetap sintesis sfx_bytes sebagai fallback.
fn b64_decode(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut nbits) = (0u32, 0u32);
    for &c in s.as_bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue, // padding '=' dan whitespace
        } as u32;
        acc = (acc << 6) | v;
        nbits += 6;
        if nbits >= 8 {
            nbits -= 8;
            out.push((acc >> nbits) as u8);
        }
    }
    out
}
pub(crate) fn real_sfx(i: usize) -> Option<Vec<u8>> {
    crate::sfx_data::SFX_B64.iter()
        .find(|(idx, _, _)| *idx == i)
        .map(|(_, _, b64)| b64_decode(b64))
}
// byte yang benar-benar dimuat: rekaman asli bila ada,
// selain itu WAV sintesis (termasuk indeks tak dikenal senyap)
pub(crate) fn load_bytes(i: usize) -> Vec<u8> {
    real_sfx(i).unwrap_or_else(|| sfx_bytes(i))
}
// startup: hanya suara esensial (tema judul, jingle, jeritan,
// lapisan siang, efek dasar); sisanya sfx_deferred()
// digenerasi per frame sesudah judul tampil, slot-nya None
// sampai siap (play_sfx aman + pitch_fallback).
pub(crate) async fn load_sfx() -> Vec<Option<Sound>> {
    let deferred = sfx_deferred();
    let mut out = Vec::with_capacity(SND_COUNT);
    for i in 0..SND_COUNT {
        if deferred.contains(&i) {
            out.push(None);
        } else {
            out.push(load_sound_from_bytes(&load_bytes(i)).await.ok());
        }
    }
    out
}
pub(crate) async fn load_one_sfx(i: usize) -> Option<Sound> {
    load_sound_from_bytes(&load_bytes(i)).await.ok()
}
thread_local! {
    // take terakhir per suara dasar (pitch_base_slot); 9 =
    // belum pernah main. Satu slot bersama membuat anti-repeat
    // hilang tiap suara bergantian (langkah->hit->langkah).
    static LAST_PITCH: std::cell::Cell<[usize; 10]> =
        const { std::cell::Cell::new([9; 10]) };
}
pub(crate) fn play_sfx(sounds: &[Option<Sound>], i: usize, vol: f32,
                       interior: bool, biome: u8) {
    // varian pitch pra-generate untuk SFX kunci bila sudah
    // tergenerasi tertunda; belum siap = dasar rekaman/sintesis
    // (batu/lumpur belum siap jatuh ke pitch_fallback di bawah).
    // Echo dipilih SESUDAH pick take (echo per take), supaya
    // interior tidak membatalkan anti-repeat langkah kayu/hit/
    // blip; echo take belum siap = take biasa, bukan senyap.
    let ready = |v: usize| sounds.get(v)
        .map_or(false, |s| s.is_some());
    let i = if let Some(slot) = pitch_base_slot(i) {
        let pick = LAST_PITCH.with(|c| {
            let mut last = c.get();
            // roll tak bias: 2 pilihan selain take terakhir,
            // 3 pilihan bila belum pernah main (pitch_pick)
            let roll = if last[slot] >= 3 {
                rand::gen_range(0usize, 3)
            } else { rand::gen_range(0usize, 2) };
            let p = pitch_pick(last[slot], roll);
            last[slot] = p;
            c.set(last);
            p
        });
        let take = match pitch_variant_index(i, pick) {
            Some(v) if ready(v) => v,
            _ => i,
        };
        match echo_take_index(i, pick, interior, biome) {
            Some(v) if ready(v) => v,
            _ => take,
        }
    } else { i };
    // varian belum tergenerasi: suara dasar penggantinya
    let i = if sounds.get(i).map_or(true, |s| s.is_none()) {
        pitch_fallback(i).unwrap_or(i)
    } else { i };
    if let Some(Some(snd)) = sounds.get(i) {
        // variasi volume kecil anti repetisi (audio-design)
        let v = (vol * rand::gen_range(0.88, 1.0)).clamp(0.0, 1.0);
        play_sound(snd, PlaySoundParams { looped: false, volume: v });
    }
}
// suara dunia: redaman jarak (rel = posisi sumber - pemain, unit)
pub(crate) fn spatial_vol(vol: f32, rel: Vec2) -> f32 {
    // redaman jarak: 1/(1+0,18*d_m) (5 m = 0,53, 10 m = 0,36,
    // 18 m = 0,24) + fade halus 24..40 m ke senyap sejati:
    // kurva lama 0,16 tanpa batas membuat hewan/monster
    // 40 m+ tetap terdengar 0,14x dari mana pun (tidak ada
    // rasa jauh). NaN/inf dari posisi basi = senyap, bukan NaN
    // volume ke mixer.
    let d = rel.length() / 32.0; // meter (32 unit = 1 m)
    if !d.is_finite() || !vol.is_finite() { return 0.0; }
    let fade = (1.0 - (d - 24.0) / 16.0).clamp(0.0, 1.0);
    (vol / (1.0 + d * 0.18) * fade).clamp(0.0, 1.0)
}
pub(crate) fn play_sfx_at(sounds: &[Option<Sound>], i: usize,
                           vol: f32, rel: Vec2) {
    // suara dunia spasial tanpa echo ruang (sumber di luar)
    play_sfx(sounds, i, spatial_vol(vol, rel), false, 0);
}
// suara warga dengan pan kiri/tengah/kanan dari arah relatif
pub(crate) fn play_voice(sounds: &[Option<Sound>], kind: usize,
                          variant: usize, vol: f32, rel: Vec2) {
    let pan_i = if rel.x < -70.0 { 0 } else if rel.x > 70.0 { 2 } else { 1 };
    let i = SND_VOICE + kind.min(5) * 6 + (variant % 2) * 3 + pan_i;
    play_sfx_at(sounds, i, vol, rel);
}
