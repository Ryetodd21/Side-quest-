// Cuaca hujan/badai per biome (permintaan user, item dilewati
// environment sebelumnya): jadwal deterministik murni dari
// seed + jam dunia, tanpa state tersimpan/save. Satu slot =
// 180 dtk main (seperempat hari 720 dtk); level slot dipilih
// hash(seed, slot) melawan ambang yang digeser bobot biome
// (pesisir/mangrove/hutan lebih sering hujan, savana/puncak
// jarang). Intensitas 0..1 bertransisi smoothstep 30 dtk di
// awal slot; main.rs menghaluskan lagi (tau ~8 dtk) supaya
// menyeberang batas biome tidak melompat. Pita intensitas:
// <0,18 cerah, <0,55 berawan, <0,88 hujan, >=0,88 badai --
// badai hanya tercapai dekat level slot 1,0 (badai), hujan
// slot 0,75 tidak pernah naik jadi badai.
use crate::*;

// level target per keadaan slot
pub(crate) const WX_CLEAR: f32 = 0.0;
pub(crate) const WX_CLOUDY: f32 = 0.35;
pub(crate) const WX_RAIN: f32 = 0.75;
pub(crate) const WX_STORM: f32 = 1.0;
pub(crate) const WX_SLOT_SECS: f32 = 180.0;
pub(crate) const WX_TRANS_SECS: f32 = 30.0;
// pita label dari intensitas terhaluskan
pub(crate) const WX_BAND_CLOUDY: f32 = 0.18;
pub(crate) const WX_BAND_RAIN: f32 = 0.55;
pub(crate) const WX_BAND_STORM: f32 = 0.88;
// cap partikel hujan layar (performance: satu pass garis 2D,
// di bawah cap environment 420 yang berbagi mesh 3D)
pub(crate) const RAIN_STREAK_CAP: usize = 240;
pub(crate) const DIG_DUST_COUNT: usize = 14;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Weather { Cerah, Berawan, Hujan, Badai }
impl Weather {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Weather::Cerah => "cerah", Weather::Berawan => "berawan",
            Weather::Hujan => "hujan", Weather::Badai => "badai",
        }
    }
}
pub(crate) fn weather_of(intensity: f32) -> Weather {
    let i = if intensity.is_finite() { intensity } else { 0.0 };
    if i >= WX_BAND_STORM { Weather::Badai }
    else if i >= WX_BAND_RAIN { Weather::Hujan }
    else if i >= WX_BAND_CLOUDY { Weather::Berawan }
    else { Weather::Cerah }
}
// bobot hujan biome: >1 basah (mangrove/pesisir/laut/tepi
// air/bambu/jati), <1 kering (savana/puncak/gunung).
// Biome tak dikenal (indeks basi) = netral 1,0, bukan panic.
pub(crate) fn biome_rain_weight(biome: usize) -> f32 {
    match u8::try_from(biome).unwrap_or(255) {
        BI_MANGROVE => 1.6,
        BI_PESISIR | BI_LAUT => 1.45,
        BI_SUNGAI | BI_DANAU | BI_BAMBU => 1.35,
        BI_JATI | BI_SAWAH => 1.2,
        BI_PINUS => 0.9,
        BI_GUNUNG => 0.6,
        BI_PUNCAK => 0.5,
        BI_SAVANA => 0.4,
        _ => 1.0, // padang/bunga/desa/kampus + tak dikenal
    }
}
// level slot dari roll 0..1 + bobot: peluang dasar badai 6%,
// hujan 18% (keduanya x bobot), berawan 26% tetap, sisanya
// cerah. Aturan batas: roll tepat di ambang masuk pita
// berikutnya yang lebih ringan (roll < ambang = pita berat).
pub(crate) fn slot_level(roll: f32, weight: f32) -> f32 {
    let w = if weight.is_finite() { weight.clamp(0.0, 2.0) }
            else { 1.0 };
    let r = if roll.is_finite() { roll.clamp(0.0, 1.0) }
            else { 1.0 };
    let t_storm = 0.06 * w;
    let t_rain = t_storm + 0.18 * w;
    let t_cloud = t_rain + 0.26;
    if r < t_storm { WX_STORM }
    else if r < t_rain { WX_RAIN }
    else if r < t_cloud { WX_CLOUDY }
    else { WX_CLEAR }
}
// roll deterministik slot: hash seed+slot (slot negatif dari
// jam save aneh tetap stabil, bukan panic/UB)
fn slot_roll(seed: u64, slot: i64) -> f32 {
    let mut h = seed ^ (slot as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    h ^= h >> 29;
    h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^= h >> 32;
    (h % 100_000) as f32 / 100_000.0
}
pub(crate) fn weather_slot_level(seed: u64, slot: i64,
                                 biome: usize) -> f32 {
    slot_level(slot_roll(seed, slot), biome_rain_weight(biome))
}
// target intensitas murni seed+jam+biome: interpolasi
// smoothstep level slot lalu -> slot ini selama 30 dtk awal
// slot, sesudahnya level slot penuh. Jam tak hingga/NaN dari
// save rusak = cerah (aman, bukan NaN menyebar ke render).
pub(crate) fn weather_target(seed: u64, clock: f32,
                             biome: usize) -> f32 {
    if !clock.is_finite() { return WX_CLEAR; }
    let slot = (clock / WX_SLOT_SECS).floor() as i64;
    let into = clock - slot as f32 * WX_SLOT_SECS;
    let cur = weather_slot_level(seed, slot, biome);
    if into >= WX_TRANS_SECS { return cur; }
    let prev = weather_slot_level(seed, slot - 1, biome);
    let k = (into / WX_TRANS_SECS).clamp(0.0, 1.0);
    let s = k * k * (3.0 - 2.0 * k);
    prev + (cur - prev) * s
}
// penghalusan intensitas antar-frame (batas biome + keluar
// interior): eksponensial tau 8 dtk, bebas frame-rate;
// dt <= 0 / tak hingga = tidak bergerak (bukan lompat).
pub(crate) fn weather_smooth(cur: f32, target: f32, dt: f32) -> f32 {
    if !cur.is_finite() { return target.clamp(0.0, 1.0); }
    if !dt.is_finite() || dt <= 0.0 || !target.is_finite() {
        return cur.clamp(0.0, 1.0);
    }
    let k = 1.0 - (-dt / 8.0).exp();
    (cur + (target.clamp(0.0, 1.0) - cur) * k).clamp(0.0, 1.0)
}
// porsi hujan terlihat 0..1: mulai di pita hujan, penuh di
// badai; berawan = langit kelabu saja tanpa tetes.
pub(crate) fn rain_amount(intensity: f32) -> f32 {
    if !intensity.is_finite() { return 0.0; }
    ((intensity - WX_BAND_RAIN) / (1.0 - WX_BAND_RAIN))
        .clamp(0.0, 1.0)
}
// angin efektif 0..1: gust dasar + dorongan cuaca; badai
// selalu berangin kuat walau gust sedang rendah.
pub(crate) fn weather_wind(intensity: f32, gust: f32) -> f32 {
    let i = if intensity.is_finite() {
        intensity.clamp(0.0, 1.0) } else { 0.0 };
    let g = if gust.is_finite() { gust.clamp(0.0, 1.0) }
            else { 0.0 };
    (g * (0.45 + 0.55 * i) + i * i * 0.45).clamp(0.0, 1.0)
}
// jumlah garis hujan layar: 0 di bawah pita hujan, naik ke
// cap di badai penuh; tidak pernah melewati cap.
pub(crate) fn rain_streak_count(intensity: f32) -> usize {
    (rain_amount(intensity) * RAIN_STREAK_CAP as f32).round()
        as usize
}
// cipratan hujan tanah/air: sub-cap + radius dari fokus.
// Gerbang hash+radius murni: radius 20 m memusatkan cipratan
// di layar (di luar itu cincin 0,2 m tak terbaca) dan jumlah
// lolos gerbang di cakram penuh tetap di bawah sub-cap,
// jadi cap tidak habis di baris utara pindai. hash2 selalu
// genap (bit0 mati): geser 1 bit dulu, gerbang lama
// h % 6 == 1 tidak pernah menyala saat hujan biasa.
pub(crate) const SPLASH_CAP: usize = 140;
pub(crate) const SPLASH_RADIUS2: i32 = 20 * 20;
pub(crate) fn splash_gate(h: u32, rain_amt: f32, d2: i32)
                          -> bool {
    rain_amt.is_finite() && rain_amt > 0.0
        && d2 <= SPLASH_RADIUS2
        && (h >> 1) % 36 < (if rain_amt > 0.6 { 3 } else { 2 })
}
// alpha cincin cipratan: lantai 0,55 di atas discard shader
// fog (c.a < 0,45) sepanjang siklus -- fade lama (maks 0,85,
// hujan ringan < 0,45) membuat sebagian/bahkan seluruh
// siklus tak terlihat. Memudar diganti menyusut di akhir
// siklus (splash_ring_scale), bukan alpha tembus discard.
// skala tier cipratan baru di atas rain_amt 0,6
// ((h>>1)%36==2): tumbuh dari 0 di 0,6 ke penuh di 0,75
// supaya menyeberang ambang tidak pop ukuran penuh;
// tier lama selalu 1 (tidak ikut menyusut).
pub(crate) fn splash_tier_scale(h: u32, rain_amt: f32) -> f32 {
    if (h >> 1) % 36 != 2 { return 1.0; }
    if !rain_amt.is_finite() { return 0.0; }
    ((rain_amt - 0.6) / 0.15).clamp(0.0, 1.0)
}
// skala onset cipratan: radius tumbuh dari 0 saat hujan
// baru mulai (rain_amt 0) ke penuh di 0,15, supaya cincin
// pertama tidak pop ukuran hampir penuh di ambang gerbang
pub(crate) fn splash_onset_scale(rain_amt: f32) -> f32 {
    if !rain_amt.is_finite() { return 0.0; }
    (rain_amt / 0.15).clamp(0.0, 1.0)
}
pub(crate) fn splash_alpha(ph: f32, rain_amt: f32) -> f32 {
    let ph = if ph.is_finite() { ph.clamp(0.0, 1.0) }
             else { 0.0 };
    let r = if rain_amt.is_finite() {
        rain_amt.clamp(0.0, 1.0) } else { 0.0 };
    0.55 + (1.0 - ph) * (0.10 + 0.25 * r)
}
// skala cincin cipratan: penuh sampai 75% siklus, menyusut
// ke 0,35 di akhir supaya reset fase (alpha lantai tetap
// terlihat) tidak meloncat dari cincin lebar ke titik.
pub(crate) fn splash_ring_scale(ph: f32) -> f32 {
    let ph = if ph.is_finite() { ph.clamp(0.0, 1.0) }
             else { 0.0 };
    if ph < 0.75 { 1.0 }
    else { 1.0 - (ph - 0.75) / 0.25 * 0.65 }
}
// cap overlay kanopi sendiri (bukan cap partikel bersama):
// radius pindai 30 m, 1 dari 3 pohon; 180 menutup hutan
// terpadat (densitas pohon maks ~19% tile) tanpa tak-batas.
pub(crate) const CANOPY_OVERLAY_CAP: usize = 180;
// goyang kanopi (meter, sumbu x): amplitudo ikut angin,
// fase per pohon dari hash; terbatas +-0,24 m supaya kanopi
// voxel statis + daun overlay tidak lepas dari batangnya.
pub(crate) fn canopy_sway(t: f32, seed: u32, wind: f32) -> f32 {
    if !t.is_finite() || !wind.is_finite() { return 0.0; }
    let w = wind.clamp(0.0, 1.0);
    let ph = (seed % 628) as f32 / 100.0;
    let amp = 0.03 + 0.21 * w;
    (amp * (0.72 * (t * 1.15 + ph).sin()
            + 0.28 * (t * 2.6 + ph * 1.7).sin()))
        .clamp(-0.24, 0.24)
}
// petir badai: jendela petir 7 dtk, hanya sebagian jendela
// menyambar (hash seed+jendela), kilat dobel meluruh dalam
// 0,45 dtk. Di luar badai (intensitas < pita badai) selalu 0
// -- petir tidak pernah muncul saat hujan biasa/cerah.
pub(crate) const LIGHTNING_WINDOW: f32 = 7.0;
pub(crate) fn lightning_id(clock: f32) -> i64 {
    if !clock.is_finite() { return i64::MIN; }
    (clock / LIGHTNING_WINDOW).floor() as i64
}
fn lightning_roll(seed: u64, id: i64) -> f32 {
    slot_roll(seed ^ 0x1eaf_5eed, id)
}
pub(crate) fn lightning_strikes(seed: u64, clock: f32,
                                intensity: f32) -> bool {
    intensity.is_finite() && intensity >= WX_BAND_STORM
        && clock.is_finite()
        && lightning_roll(seed, lightning_id(clock)) < 0.55
}
pub(crate) fn lightning_flash(seed: u64, clock: f32,
                              intensity: f32) -> f32 {
    if !lightning_strikes(seed, clock, intensity) { return 0.0; }
    let id = lightning_id(clock);
    // sambaran mulai di offset deterministik dalam jendela
    let start = lightning_roll(seed ^ 0x51ab, id)
        * (LIGHTNING_WINDOW - 1.0);
    let dt = clock - id as f32 * LIGHTNING_WINDOW - start;
    if !(0.0..0.45).contains(&dt) { return 0.0; }
    // dobel-kedip: puncak awal, redup, puncak kedua lebih kecil
    let a = (-dt * 14.0).exp();
    let b = if dt > 0.16 {
        0.65 * (-(dt - 0.16) * 16.0).exp() } else { 0.0 };
    (a + b).clamp(0.0, 1.0)
}
// cuaca hanya maju saat jam dunia maju: Play dengan dt>0
// (overlay pause dt=0, dialog/judul jam beku). Di luar itu
// penghalusan/guntur/kilat ditahan, bukan membeku menyala
// di nilai clock yang sama atau menyeberang pita badai
// selama pause.
pub(crate) fn weather_advances(play: bool, dt: f32) -> bool {
    play && dt.is_finite() && dt > 0.0
}
// jeda guntur sesudah kilat 0,4..1,6 dtk deterministik
pub(crate) fn thunder_delay(seed: u64, id: i64) -> f32 {
    0.4 + lightning_roll(seed ^ 0x77c3, id) * 1.2
}
// volume lapisan hujan: naik dari pita hujan, interior
// teredam 0,35x (berteduh: sayup lewat atap), ducking dan
// bus diterapkan pemanggil seperti lapisan ambient lain.
pub(crate) fn rain_gain(intensity: f32, interior: bool) -> f32 {
    let g = rain_amount(intensity) * 0.52;
    if interior { g * 0.35 } else { g }
}
// semburan debu gali murni per indeks partikel: radial di
// bidang tanah dari titik galian, tanah cokelat-krem
// bergantian, umur 0,38..0,59 dtk. vel.y partikel ECS
// adalah kecepatan bidang utara-selatan SEKALIGUS proksi
// tinggi render, dan gravitasi ECS (+260 unit/dtk^2 ke
// vel.y) menariknya ke selatan: vy awal dikurangi
// 130*life (setengah gravitasi x umur) supaya perpindahan
// bersih selama umur persis radial (sin*spd*life), bukan
// semua debu hanyut utara >1 tile seperti vy -80..-134
// lama. spd*life maks 46*0,59 < 32: tetap dalam 1 tile.
pub(crate) fn dig_dust(i: usize) -> (Vec2, f32, Color) {
    let k = i as f32;
    let ang = k / DIG_DUST_COUNT as f32 * std::f32::consts::TAU
        + (i % 3) as f32 * 0.35;
    let spd = 22.0 + (i % 5) as f32 * 6.0; // 22..46 unit/dtk
    let life = 0.38 + (i % 4) as f32 * 0.07;
    let vel = vec2(ang.cos() * spd,
                   ang.sin() * spd - 130.0 * life);
    let color = if i % 3 == 0 {
        Color::new(0.78, 0.64, 0.44, 1.0) // debu krem kering
    } else if i % 3 == 1 {
        Color::new(0.55, 0.38, 0.22, 1.0) // tanah cokelat
    } else {
        Color::new(0.42, 0.30, 0.19, 1.0) // tanah gelap basah
    };
    (vel, life, color)
}
