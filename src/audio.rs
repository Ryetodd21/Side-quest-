// Audio prosedural: sintesis SFX + ambient loop, tanpa aset file.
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
pub(crate) const SND_CUE: usize = 13; // penanda audio parry (slime)
pub(crate) const SND_CUE_BRUTE: usize = 14; // penanda sama, nada lebih rendah (brute)
pub(crate) const SND_CUE_VAR: usize = 15; // 15-18: varian pitch denting slime
pub(crate) const SND_CUE_BRUTE_VAR: usize = 19; // 19-22: varian pitch denting brute
pub(crate) const SND_CONTACT: usize = 23; // peringatan bahaya kontak (lembut, rendah)
pub(crate) const SND_BLOCK: usize = 24; // hantaman guard: thud logam rendah
pub(crate) const SND_GUARD_BREAK: usize = 25; // guard pecah: retak + nada jatuh kasar
pub(crate) const SND_DASH: usize = 26; // whoosh dodge: desis naik, bukan denting/thud
pub(crate) const SND_THUNDER: usize = 27; // petir skill sihir: retak + gemuruh rendah
pub(crate) const SAMPLE_RATE: u32 = 22050;
pub(crate) fn wav_bytes(samples: &[i16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    let data_len = (samples.len() * 2) as u32;
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &v in samples { out.extend_from_slice(&v.to_le_bytes()); }
    out
}
pub(crate) fn tone(dur: f32, f0: f32, f1: f32, vol: f32, square: bool) -> Vec<i16> {
    let n = (dur * SAMPLE_RATE as f32) as usize;
    let mut phase = 0.0f32;
    (0..n).map(|i| {
        let t = i as f32 / n.max(1) as f32;
        let f = f0 + (f1 - f0) * t;
        phase += f / SAMPLE_RATE as f32;
        let env = (t * 40.0).min(1.0) * (-t * 3.5).exp();
        let w = if square { if phase.fract() < 0.5 { 0.6 } else { -0.6 } }
            else { (phase * std::f32::consts::TAU).sin() };
        (w * env * vol * 32767.0) as i16
    }).collect()
}
pub(crate) fn noise_sfx(dur: f32, vol: f32, smooth: f32, rise: bool) -> Vec<i16> {
    let n = (dur * SAMPLE_RATE as f32) as usize;
    let mut seed = 0x12345678u32;
    let mut lp = 0.0f32;
    (0..n).map(|i| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = (seed >> 9) as f32 / 4194304.0 - 1.0; // 23-bit -> [-1, 1)
        lp += (white - lp) * smooth;
        let t = i as f32 / n.max(1) as f32;
        let env = if rise { t * (1.0 - t) * 4.0 } else { (-t * 4.0).exp() };
        (lp * env * vol * 32767.0) as i16
    }).collect()
}
pub(crate) fn melody(notes: &[(f32, f32)], vol: f32) -> Vec<i16> {
    let mut out = Vec::new();
    for &(f, d) in notes { out.extend(tone(d, f, f, vol, false)); }
    out
}
pub(crate) fn ambient_loop() -> Vec<i16> {
    // 8 dtk pad lembut Am-F-C-G + petikan pentatonik; volume rendah, loop.
    // Fase tiap suara pad diintegrasikan dan frekuensinya digeser halus
    // (crossfade nada) saat akor berganti, fase petikan mulai dari nol
    // tiap langkah: tidak ada lompatan sampel = tidak ada klik di batas
    // akor/langkah/loop (dulu sin(t*f) berganti f seketika -> klik).
    let dur = 8.0f32;
    let n = (dur * SAMPLE_RATE as f32) as usize;
    let chords = [[220.0f32, 261.63, 329.63], [174.61, 220.0, 261.63],
                  [261.63, 329.63, 392.0], [196.0, 246.94, 293.66]];
    let pluck = [440.0f32, 523.25, 587.33, 659.25, 587.33, 523.25, 440.0, 392.0,
                 440.0, 523.25, 659.25, 783.99, 659.25, 587.33, 523.25, 440.0];
    let mut phase = [0.0f32; 3];
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let seg = (t / 2.0) as usize % 4;
        let prev = chords[(seg + 3) % 4];
        let chord = chords[seg];
        // geser frekuensi prev -> chord selama 0,35 dtk awal segmen
        let blend = ((t - seg as f32 * 2.0) / 0.35).clamp(0.0, 1.0);
        let blend = blend * blend * (3.0 - 2.0 * blend); // smoothstep
        let mut v = 0.0f32;
        for k in 0..3 {
            let f = prev[k] + (chord[k] - prev[k]) * blend;
            phase[k] += f / SAMPLE_RATE as f32;
            v += (phase[k] * std::f32::consts::TAU).sin() * 0.10
                * (0.75 + 0.25 * (t * 0.8).sin());
        }
        let step = (t * 2.0) as usize % 16;
        let lt = t - step as f32 * 0.5; // waktu lokal langkah: fase dari nol
        v += (lt * pluck[step] * std::f32::consts::TAU).sin()
            * 0.16 * (lt / 0.004).min(1.0) * (-lt * 5.0).exp();
        let fade = (t / 0.05).min(1.0).min((dur - t) / 0.05).min(1.0);
        out.push((v * fade * 32767.0) as i16);
    }
    out
}
pub(crate) fn sfx_bytes(i: usize) -> Vec<u8> {
    let samples = match i {
        SND_SWING => noise_sfx(0.14, 0.5, 0.35, true),
        SND_HIT => tone(0.09, 220.0, 90.0, 0.7, true),
        SND_DEATH => melody(&[(392.0, 0.09), (330.0, 0.09), (262.0, 0.16)], 0.55),
        SND_COOK => melody(&[(523.25, 0.11), (659.25, 0.11), (783.99, 0.2)], 0.5),
        SND_BLIP => tone(0.05, 880.0, 990.0, 0.3, false),
        SND_CAST => noise_sfx(0.22, 0.4, 0.2, true),
        SND_SPLASH => noise_sfx(0.3, 0.65, 0.08, false),
        SND_CATCH => melody(&[(659.25, 0.09), (783.99, 0.09), (1046.5, 0.22)], 0.55),
        SND_VOLLEY => tone(0.12, 1200.0, 500.0, 0.4, false),
        SND_HURT => tone(0.16, 160.0, 80.0, 0.7, true),
        // dentang parry: nada logam tinggi + desis noise, khas dan terbaca
        SND_PARRY => {
            let mut a = tone(0.22, 2093.0, 1568.0, 0.55, true);
            for (i, v) in noise_sfx(0.10, 0.35, 0.6, false).iter().enumerate() {
                a[i] = (a[i] as i32 + *v as i32).clamp(-32767, 32767) as i16;
            }
            a
        }
        SND_SKILL => melody(&[(523.25, 0.07), (783.99, 0.07), (1046.5, 0.18)], 0.55),
        // peringatan kontak: ketuk rendah lembut, jelas beda timbre dari
        // denting parry (bukan logam tinggi) supaya tidak pernah tertukar:
        // denting = parry sekarang, ketuk ini = bahaya dekat, menjauh.
        // block tameng: thud logam rendah + desis teredam. Jelas beda dari
        // denting penanda parry (nada tinggi jernih) dan dentang parry
        // berhasil, supaya telinga tidak pernah tertukar.
        SND_BLOCK => {
            let mut a = tone(0.16, 196.0, 98.0, 0.65, true);
            for (j, v) in noise_sfx(0.10, 0.30, 0.12, false).iter().enumerate() {
                a[j] = (a[j] as i32 + *v as i32).clamp(-32767, 32767) as i16;
            }
            a
        }
        // guard break: retakan noise + nada kotak jatuh -- jelas beda dari
        // thud block (rendah pendek) dan denting penanda (tinggi jernih)
        SND_GUARD_BREAK => {
            let mut a = tone(0.32, 340.0, 85.0, 0.6, true);
            for (j, v) in noise_sfx(0.18, 0.45, 0.45, false).iter().enumerate() {
                a[j] = (a[j] as i32 + *v as i32).clamp(-32767, 32767) as i16;
            }
            a
        }
        // dash: whoosh noise band sempit naik-turun + sapuan nada lembut;
        // jelas beda dari denting cue (logam jernih) dan thud block (rendah)
        SND_DASH => {
            let mut a = noise_sfx(0.22, 0.62, 0.42, true);
            for (j, v) in tone(0.20, 520.0, 980.0, 0.16, false).iter().enumerate() {
                a[j] = (a[j] as i32 + *v as i32).clamp(-32767, 32767) as i16;
            }
            a
        }
        // petir: retakan noise terang sesaat + gemuruh nada rendah panjang;
        // beda dari denting cue (logam jernih berkelanjutan) dan thud block
        SND_THUNDER => {
            let mut a = tone(0.55, 110.0, 45.0, 0.75, true);
            for (j, v) in noise_sfx(0.30, 0.55, 0.85, true).iter().enumerate() {
                a[j] = (a[j] as i32 + *v as i32).clamp(-32767, 32767) as i16;
            }
            a
        }
        SND_CONTACT => {
            let mut a = tone(0.16, 466.0, 349.0, 0.38, false);
            for (j, v) in noise_sfx(0.12, 0.16, 0.08, false).iter().enumerate() {
                a[j] = (a[j] as i32 + *v as i32).clamp(-32767, 32767) as i16;
            }
            a
        }
        // denting penanda parry: nada logam jernih + harmonik + transient
        // noise singkat, menembus ambient pelan tanpa kasar. Pitch divariasi
        // kecil +-3% per bunyi (varian pra-sintesis); brute lebih rendah
        // tapi ritmenya sama persis.
        _ if cue_freq(i).is_some() => {
            let f = cue_freq(i).unwrap();
            let mut a = tone(0.18, f, f, 0.5, false);
            for (j, v) in tone(0.18, f * 1.68, f * 1.68, 0.22, false).iter().enumerate() {
                a[j] = (a[j] as i32 + *v as i32).clamp(-32767, 32767) as i16;
            }
            for (j, v) in noise_sfx(0.03, 0.25, 0.7, false).iter().enumerate() {
                a[j] = (a[j] as i32 + *v as i32).clamp(-32767, 32767) as i16;
            }
            a
        }
        _ => ambient_loop(),
    };
    wav_bytes(&samples)
}
pub(crate) async fn load_sfx() -> Vec<Option<Sound>> {
    let mut out = Vec::new();
    for i in 0..=SND_THUNDER {
        out.push(load_sound_from_bytes(&sfx_bytes(i)).await.ok());
    }
    out
}
pub(crate) fn play_sfx(sounds: &[Option<Sound>], i: usize, vol: f32) {
    if let Some(Some(snd)) = sounds.get(i) {
        // variasi volume kecil anti repetisi (audio-design)
        let v = vol * rand::gen_range(0.9, 1.0);
        play_sound(snd, PlaySoundParams { looped: false, volume: v });
    }
}
