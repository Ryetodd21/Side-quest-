// Backend audio: bank PCM ter-decode (WAV sintesis + OGG
// Vorbis rekaman asli) + mixer voice bersama. Linux cpal
// (ALSA); Android FFI Rust AAudio/OpenSL ES tanpa cpal/Oboe/
// C++ runtime (audio_android.rs). API play/stop/volume
// dipertahankan supaya bus/mute/ducking main.rs tidak berubah.
use std::io::Cursor;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone)]
pub(crate) struct Sound {
    id: u64,
    rate: u32,
    samples: Arc<Vec<[f32; 2]>>, // stereo
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct PlaySoundParams {
    pub(crate) looped: bool,
    pub(crate) volume: f32,
}
static NEXT_SOUND: AtomicU64 = AtomicU64::new(1);

pub(crate) fn load_sound_from_bytes(bytes: &[u8]) -> Result<Sound, String> {
    let (rate, samples) = if bytes.starts_with(b"OggS") {
        decode_ogg(bytes)?
    } else {
        decode_wav(bytes)?
    };
    if samples.is_empty() || rate == 0 {
        return Err("suara kosong".into());
    }
    Ok(Sound { id: NEXT_SOUND.fetch_add(1, Ordering::Relaxed),
               rate, samples: Arc::new(samples) })
}
fn decode_ogg(bytes: &[u8]) -> Result<(u32, Vec<[f32; 2]>), String> {
    let mut rdr = lewton::inside_ogg::OggStreamReader::new(
        Cursor::new(bytes.to_vec())).map_err(|e| e.to_string())?;
    let rate = rdr.ident_hdr.audio_sample_rate;
    let channels = rdr.ident_hdr.audio_channels.max(1) as usize;
    let mut out = Vec::new();
    while let Some(pck) = rdr.read_dec_packet_itl()
        .map_err(|e| e.to_string())? {
        for frame in pck.chunks(channels) {
            let l = frame[0] as f32 / 32768.0;
            let r = if channels > 1 && frame.len() > 1 {
                frame[1] as f32 / 32768.0
            } else { l };
            out.push([l, r]);
        }
    }
    Ok((rate, out))
}
fn decode_wav(bytes: &[u8]) -> Result<(u32, Vec<[f32; 2]>), String> {
    // WAV PCM16 stereo hasil wav_bytes() audio.rs (fmt + data).
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("bukan WAV/OGG".into());
    }
    let u16le = |i: usize| u16::from_le_bytes([bytes[i], bytes[i + 1]]);
    let u32le = |i: usize| u32::from_le_bytes(
        [bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
    let (mut channels, mut rate, mut bits) = (2u16, 44100u32, 16u16);
    let mut pos = 12usize;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32le(pos + 4) as usize;
        let body = pos + 8;
        if id == b"fmt " && size >= 16 && body + 16 <= bytes.len() {
            channels = u16le(body + 2).max(1);
            rate = u32le(body + 4);
            bits = u16le(body + 14);
        } else if id == b"data" {
            if bits != 16 { return Err(format!("WAV {bits} bit")); }
            let end = (body + size).min(bytes.len());
            let frame = 2 * channels as usize;
            let mut out = Vec::with_capacity((end - body) / frame.max(1));
            let mut i = body;
            while i + frame <= end {
                let l = i16::from_le_bytes([bytes[i], bytes[i + 1]]) as f32 / 32768.0;
                let r = if channels > 1 {
                    i16::from_le_bytes([bytes[i + 2], bytes[i + 3]]) as f32 / 32768.0
                } else { l };
                out.push([l, r]);
                i += frame;
            }
            return Ok((rate, out));
        }
        pos = body + size + (size % 2);
    }
    Err("WAV tanpa data".into())
}

struct Voice {
    sound_id: u64,
    rate: u32,
    samples: Arc<Vec<[f32; 2]>>,
    pos: f64, // posisi frame sumber (resample linear)
    volume: f32,
    looped: bool,
}
#[derive(Default)]
struct Mixer { voices: Vec<Voice> }
impl Mixer {
    fn play(&mut self, snd: &Sound, params: PlaySoundParams) {
        if params.looped {
            // loop yang sama dimulai ulang dari awal (stem
            // tempur sample-aligned dengan tema dasar).
            self.voices.retain(|v| !(v.looped && v.sound_id == snd.id));
        }
        // cap voice: buang one-shot tertua, jangan loop musik.
        while self.voices.len() >= 64 {
            match self.voices.iter().position(|v| !v.looped) {
                Some(i) => { self.voices.remove(i); }
                None => break,
            }
        }
        self.voices.push(Voice {
            sound_id: snd.id, rate: snd.rate,
            samples: snd.samples.clone(), pos: 0.0,
            volume: params.volume.clamp(0.0, 1.0),
            looped: params.looped });
    }
    fn stop(&mut self, snd: &Sound) {
        self.voices.retain(|v| v.sound_id != snd.id);
    }
    fn set_volume(&mut self, snd: &Sound, volume: f32) {
        for v in &mut self.voices {
            if v.sound_id == snd.id {
                v.volume = volume.clamp(0.0, 1.0);
            }
        }
    }
    fn render(&mut self, out: &mut [f32], channels: usize, rate: u32) {
        out.fill(0.0);
        if channels == 0 || rate == 0 { return; }
        let frames = out.len() / channels;
        for v in &mut self.voices {
            if v.volume <= 0.0 {
                // loop senyap tetap maju supaya crossfade masuk
                // di posisi yang benar; one-shot senyap dibuang
                // di retain bawah lewat pos melewati akhir.
                v.pos += frames as f64 * v.rate as f64 / rate as f64;
                if v.looped && !v.samples.is_empty() {
                    v.pos %= v.samples.len() as f64;
                }
                continue;
            }
            let step = v.rate as f64 / rate as f64;
            for f in 0..frames {
                if v.pos >= v.samples.len() as f64 {
                    if v.looped {
                        v.pos %= v.samples.len() as f64;
                    } else { break; }
                }
                let i = v.pos as usize;
                let frac = (v.pos - i as f64) as f32;
                let a = v.samples[i];
                let b = if i + 1 < v.samples.len() {
                    v.samples[i + 1]
                } else if v.looped { v.samples[0] } else { a };
                let l = (a[0] + (b[0] - a[0]) * frac) * v.volume;
                let r = (a[1] + (b[1] - a[1]) * frac) * v.volume;
                let base = f * channels;
                if channels == 1 {
                    out[base] += (l + r) * 0.5;
                } else {
                    out[base] += l;
                    out[base + 1] += r;
                    for c in 2..channels {
                        out[base + c] += (l + r) * 0.5;
                    }
                }
                v.pos += step;
            }
        }
        self.voices.retain(|v| v.looped || v.pos < v.samples.len() as f64);
        // soft-clip tanh: headroom tanpa distorsi keras.
        for s in out.iter_mut() { *s = s.tanh(); }
    }
}
fn mixer() -> &'static Arc<Mutex<Mixer>> {
    static MIXER: OnceLock<Arc<Mutex<Mixer>>> = OnceLock::new();
    MIXER.get_or_init(|| Arc::new(Mutex::new(Mixer::default())))
}
pub(crate) fn play_sound(snd: &Sound, params: PlaySoundParams) {
    if let Ok(mut m) = mixer().lock() { m.play(snd, params); }
}
pub(crate) fn stop_sound(snd: &Sound) {
    if let Ok(mut m) = mixer().lock() { m.stop(snd); }
}
pub(crate) fn set_sound_volume(snd: &Sound, volume: f32) {
    if let Ok(mut m) = mixer().lock() { m.set_volume(snd, volume); }
}
// Device tidak ada = Err, game tetap jalan senyap; host
// mencoba lagi berkala/resume. Callback hanya try_lock mixer
// + render, tanpa alokasi.
pub(crate) static AUDIO_ERROR: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
// Activity dibuat ulang dalam proses sama: loop lama id beda
// tidak boleh bertumpuk dengan Game baru.
pub(crate) fn clear_voices() {
    if let Ok(mut m) = mixer().lock() { m.voices.clear(); }
}
#[cfg(target_os = "android")]
#[path = "audio_android.rs"]
mod android;
#[cfg(target_os = "android")]
pub(crate) use android::{start_audio, AudioStream};
#[cfg(not(target_os = "android"))]
pub(crate) type AudioStream = cpal::Stream;
#[cfg(not(target_os = "android"))]
pub(crate) fn start_audio() -> Result<cpal::Stream, String> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let host = cpal::default_host();
    let device = host.default_output_device()
        .ok_or("tidak ada device output audio")?;
    let supported = device.default_output_config()
        .map_err(|e| e.to_string())?;
    let config = supported.config();
    let (channels, rate) = (config.channels as usize, config.sample_rate.0);
    let err = |e: cpal::StreamError| {
        AUDIO_ERROR.store(true, std::sync::atomic::Ordering::Relaxed);
        eprintln!("audio: {e}");
    };
    let mixer = mixer().clone();
    let stream = match supported.sample_format() {
        cpal::SampleFormat::F32 => {
            let m = mixer.clone();
            device.build_output_stream(&config, move |data: &mut [f32], _| {
                match m.try_lock() {
                    Ok(mut mx) => mx.render(data, channels, rate),
                    Err(_) => data.fill(0.0),
                }
            }, err, None)
        }
        cpal::SampleFormat::I16 => {
            let m = mixer.clone();
            let mut scratch: Vec<f32> = Vec::new();
            device.build_output_stream(&config, move |data: &mut [i16], _| {
                scratch.resize(data.len(), 0.0);
                match m.try_lock() {
                    Ok(mut mx) => mx.render(&mut scratch, channels, rate),
                    Err(_) => scratch.fill(0.0),
                }
                for (o, s) in data.iter_mut().zip(&scratch) {
                    *o = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
                }
            }, err, None)
        }
        cpal::SampleFormat::U16 => {
            let m = mixer.clone();
            let mut scratch: Vec<f32> = Vec::new();
            device.build_output_stream(&config, move |data: &mut [u16], _| {
                scratch.resize(data.len(), 0.0);
                match m.try_lock() {
                    Ok(mut mx) => mx.render(&mut scratch, channels, rate),
                    Err(_) => scratch.fill(0.0),
                }
                for (o, s) in data.iter_mut().zip(&scratch) {
                    *o = ((s.clamp(-1.0, 1.0) * 0.5 + 0.5) * 65535.0) as u16;
                }
            }, err, None)
        }
        other => return Err(format!("format sampel audio {other:?}")),
    }.map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok(stream)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wav(rate: u32, frames: &[[i16; 2]]) -> Vec<u8> {
        let data_len = (frames.len() * 4) as u32;
        let mut b = Vec::new();
        b.extend_from_slice(b"RIFF");
        b.extend_from_slice(&(36 + data_len).to_le_bytes());
        b.extend_from_slice(b"WAVEfmt ");
        b.extend_from_slice(&16u32.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes()); // PCM
        b.extend_from_slice(&2u16.to_le_bytes());
        b.extend_from_slice(&rate.to_le_bytes());
        b.extend_from_slice(&(rate * 4).to_le_bytes());
        b.extend_from_slice(&4u16.to_le_bytes());
        b.extend_from_slice(&16u16.to_le_bytes());
        b.extend_from_slice(b"data");
        b.extend_from_slice(&data_len.to_le_bytes());
        for f in frames {
            b.extend_from_slice(&f[0].to_le_bytes());
            b.extend_from_slice(&f[1].to_le_bytes());
        }
        b
    }
    #[test]
    fn wav_decode_dan_mixer_loop() {
        let snd = load_sound_from_bytes(&wav(22050,
            &[[16384, -16384], [16384, -16384]])).unwrap();
        let mut m = Mixer::default();
        m.play(&snd, PlaySoundParams { looped: true, volume: 1.0 });
        let mut out = [0.0f32; 8];
        m.render(&mut out, 2, 44100);
        assert!(out[0] > 0.3 && out[1] < -0.3, "{out:?}");
        m.set_volume(&snd, 0.0);
        m.render(&mut out, 2, 44100);
        assert!(out.iter().all(|s| *s == 0.0));
        m.stop(&snd);
        assert!(m.voices.is_empty());
        assert!(load_sound_from_bytes(b"rusak").is_err());
    }
}
