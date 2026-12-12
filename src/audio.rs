// Audio HD: 39 suara rekaman asli berlisensi bebas ter-embed
// (base64 di sfx_data.rs, kredit SOUNDS.md) + sintesis di kode
// untuk musik/cue/warga/masjid. Mesin: osilator harmonik, noise
// terfilter (lowpass/highpass sweep), partial logam inharmonik,
// suara vokal forman (suku kata), reverb ruang kecil (comb+allpass),
// soft-clip + normalisasi puncak -1 dB (audio-design: headroom,
// loudness konsisten, variasi anti-repetisi, ducking ambient,
// bus master/musik/efek/suara dengan slider kuadrat).
// Pan stereo dibakar ke sampel (API macroquad tidak punya pan):
// suara warga dibuat 3 posisi pan x 2 varian nada per jenis.
// Rate: efek/tempur 44,1 kHz (transien + partial logam tinggi);
// musik, lapisan ambient, dan suara warga 22,05 kHz -- isinya di
// bawah ~6 kHz (pad, angin, air, forman <=5,2 kHz) jadi separuh
// memori + waktu generasi tanpa kehilangan yang terdengar.
// Karakter bunyi ditargetkan ke referensi MyInstants terpilih
// (SOUNDS.md): file situs TIDAK di-embed (lisensi personal
// nonkomersial, unggahan user) -- semua suara sintesis orisinal
// di kode yang meniru timbre/ritme/envelope referensinya.
// Suara warga + lapisan ambient non-siang digenerasi tertunda
// sesudah frame pertama (startup tidak menunggu semuanya).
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
pub(crate) const SND_AMBIENT: usize = 10;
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
// lapisan ambient tempat/waktu (loop 8 dtk, volume diatur main.rs)
pub(crate) const SND_AMB_DAY: usize = 78;
pub(crate) const SND_AMB_WATER: usize = 79;
pub(crate) const SND_AMB_MARKET: usize = 80;
pub(crate) const SND_AMB_MOSQUE: usize = 81;
pub(crate) const SND_AMB_NIGHT: usize = 82;
// lapisan alam aset baru: rumpun bambu, hutan jati, angin
// gunung, air terjun (loop 4 dtk, digenerasi tertunda)
pub(crate) const SND_AMB_BAMBOO: usize = 83;
pub(crate) const SND_AMB_FOREST: usize = 84;
pub(crate) const SND_AMB_MOUNTAIN: usize = 85;
pub(crate) const SND_AMB_FALLS: usize = 86;
pub(crate) const SND_COUNT: usize = 87;
pub(crate) const AMB_LAYERS: usize = 9; // SND_AMB_DAY..=SND_AMB_FALLS
pub(crate) const SAMPLE_RATE: u32 = 44100;
pub(crate) const AMBIENT_RATE: u32 = 22050;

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
    let s = slider.clamp(0.0, 1.0);
    s * s
}
// bus pemilik suara: warga -> suara, musik+lapisan -> musik,
// sisanya efek (termasuk UI). Tidak ada suara yang lolos bus.
pub(crate) fn sfx_bus(i: usize) -> usize {
    if (SND_VOICE..SND_AMB_DAY).contains(&i) { BUS_VOICE }
    else if i == SND_AMBIENT || (SND_AMB_DAY..=SND_AMB_FALLS).contains(&i) {
        BUS_MUSIC
    } else { BUS_SFX }
}
// rate sintesis per suara (lihat header): musik/ambient/warga
// separuh rate, efek tetap penuh.
pub(crate) fn sound_rate(i: usize) -> u32 {
    if sfx_bus(i) == BUS_SFX { SAMPLE_RATE } else { AMBIENT_RATE }
}
// suara yang digenerasi tertunda sesudah frame pertama: 36 suara
// warga + lapisan ambient selain siang (musik + siang + semua
// efek siap sebelum judul tampil). Urutan: lapisan dulu supaya
// ambient tempat lengkap lebih cepat, lalu warga.
pub(crate) fn sfx_deferred() -> Vec<usize> {
    let mut v: Vec<usize> = (SND_AMB_WATER..=SND_AMB_FALLS).collect();
    v.extend(SND_VOICE..SND_AMB_DAY);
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
fn with_rate<T>(r: u32, f: impl FnOnce() -> T) -> T {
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
// logam: partial inharmonik, tiap partial luruh beda kecepatan
fn metal(b: &mut Buf, start: f32, f: f32, vol: f32, pan: f32, dur: f32) {
    for (m, a, d) in [(1.0, 1.0, 6.0), (1.68, 0.55, 9.0),
                      (2.74, 0.32, 13.0), (4.07, 0.16, 19.0),
                      (5.43, 0.07, 26.0)] {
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
// pad musik ambient: akor Am-F-C-G stereo detune + petikan + ruang
pub(crate) fn ambient_loop() -> Vec<i16> {
    let mut b = buf(8.8);
    let chords = [[220.0f32, 261.63, 329.63], [174.61, 220.0, 261.63],
                  [261.63, 329.63, 392.0], [196.0, 246.94, 293.66]];
    let pluck = [440.0f32, 523.25, 587.33, 659.25, 587.33, 523.25,
                 440.0, 392.0, 440.0, 523.25, 659.25, 783.99,
                 659.25, 587.33, 523.25, 440.0];
    for seg in 0..5 {
        let chord = chords[seg % 4];
        for (k, &f) in chord.iter().enumerate() {
            // dua osilator detune +-4 sen, pan menyebar = lebar stereo
            osc(&mut b, seg as f32 * 2.0, 2.3, f * 0.9977, f * 0.9977,
                0.10, -0.45 + k as f32 * 0.45,
                &[(1.0, 1.0), (2.0, 0.32), (3.0, 0.10)], 0.55);
            osc(&mut b, seg as f32 * 2.0, 2.3, f * 1.0023, f * 1.0023,
                0.10, 0.45 - k as f32 * 0.45,
                &[(1.0, 1.0), (2.0, 0.32), (3.0, 0.10)], 0.55);
        }
    }
    for (i, &f) in pluck.iter().enumerate() {
        osc(&mut b, i as f32 * 0.5, 0.55, f, f, 0.15,
            ((i % 5) as f32 - 2.0) * 0.28,
            &[(1.0, 1.0), (2.0, 0.45), (3.0, 0.18), (4.0, 0.06)], 5.5);
    }
    master(loop_wrap(b, 8.0), 0.42, 0.35)
}
fn amb_layer(i: usize) -> Vec<i16> {
    // lapisan alam baru loop 4 dtk (memori startup dijaga);
    // lapisan lama 6 dtk seperti sebelumnya
    let dur = if i >= SND_AMB_BAMBOO { 4.8 } else { 6.8 };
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
        // volley pendamping: siulan anak panah cepat
        SND_VOLLEY => {
            let mut b = buf(0.26);
            noise(&mut b, 0.0, 0.20, 0.6, 0.3, 0.05, 0.6, 0.9, 1, 167);
            osc(&mut b, 0.0, 0.18, 1900.0, 1100.0, 0.14, 0.3,
                &[(1.0, 1.0)], 3.5);
            (b, 0.72, 0.08)
        }
        // tarik busur: kayu berderit + tali menegang naik
        SND_BOW_DRAW => {
            let mut b = buf(0.62);
            noise(&mut b, 0.0, 0.55, 0.30, -0.15, 0.06, 0.16, 0.35, 2, 173);
            osc(&mut b, 0.0, 0.58, 140.0, 235.0, 0.20, -0.1,
                &[(1.0, 1.0), (2.0, 0.4), (3.0, 0.15)], 0.7);
            for st in [0.12f32, 0.30, 0.45] {
                noise(&mut b, st, 0.05, 0.22, -0.2, 0.3, 0.1, 0.4, 0,
                      179 + (st * 100.0) as u32);
            }
            (b, 0.58, 0.06)
        }
        // lepas panah: twang tali + whoosh anak panah
        SND_BOW_RELEASE => {
            let mut b = buf(0.42);
            osc(&mut b, 0.0, 0.30, 196.0, 185.0, 0.55, 0.0,
                &[(1.0, 1.0), (2.0, 0.5), (3.0, 0.28), (4.0, 0.14)], 9.0);
            noise(&mut b, 0.02, 0.32, 0.65, 0.25, 0.04, 0.6, 0.9, 1, 181);
            osc(&mut b, 0.04, 0.30, 2100.0, 1250.0, 0.10, 0.3,
                &[(1.0, 1.0)], 2.8);
            (b, 0.82, 0.10)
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
        SND_AMBIENT => {
            // ditangani ambient_loop; di sini senyap pendek aman
            (buf(0.05), 0.4, 0.0)
        }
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
pub(crate) fn sfx_bytes(i: usize) -> Vec<u8> {
    let samples = with_rate(sound_rate(i), || {
        if i == SND_AMBIENT {
            ambient_loop()
        } else if (SND_AMB_DAY..=SND_AMB_FALLS).contains(&i) {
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
// startup: hanya suara esensial (musik, lapisan siang, semua
// efek); sisanya sfx_deferred() digenerasi per frame sesudah
// judul tampil, slot-nya None sampai siap (play_sfx aman).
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
pub(crate) fn play_sfx(sounds: &[Option<Sound>], i: usize, vol: f32) {
    if let Some(Some(snd)) = sounds.get(i) {
        // variasi volume kecil anti repetisi (audio-design)
        let v = (vol * rand::gen_range(0.92, 1.0)).clamp(0.0, 1.0);
        play_sound(snd, PlaySoundParams { looped: false, volume: v });
    }
}
// suara dunia: redaman jarak (rel = posisi sumber - pemain, unit)
pub(crate) fn spatial_vol(vol: f32, rel: Vec2) -> f32 {
    let d = rel.length() / 32.0; // meter
    vol / (1.0 + d * 0.16)
}
pub(crate) fn play_sfx_at(sounds: &[Option<Sound>], i: usize,
                           vol: f32, rel: Vec2) {
    play_sfx(sounds, i, spatial_vol(vol, rel));
}
// suara warga dengan pan kiri/tengah/kanan dari arah relatif
pub(crate) fn play_voice(sounds: &[Option<Sound>], kind: usize,
                          variant: usize, vol: f32, rel: Vec2) {
    let pan_i = if rel.x < -70.0 { 0 } else if rel.x > 70.0 { 2 } else { 1 };
    let i = SND_VOICE + kind.min(5) * 6 + (variant % 2) * 3 + pan_i;
    play_sfx_at(sounds, i, vol, rel);
}
