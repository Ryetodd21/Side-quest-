// Model cahaya eksplisit adaptasi konsep Bevy (bevy_light/
// bevy_pbr, commit 79896718, lisensi MIT OR Apache-2.0):
// DirectionalLight + cascaded shadow map, AmbientLight
// hemisphere, PointLight/SpotLight dengan atenuasi fisik
// (range falloff halus x 1/d^2), bias depth/normal, dan
// exposure EV100. Bukan dependency Bevy dan bukan ECS:
// tekniknya diterjemahkan ke renderer wgpu sendiri supaya
// gameplay/save/pixel nearest-neighbor tidak berubah.
// Angka bias default mengikuti Bevy directional
// (depth 0.02 m, normal 1.8 x texel); intensitas relatif
// (bukan lux/lumen literal) karena palet pixel game ini
// sudah dituning di rentang 0..1.

pub(crate) const MAX_POINT_LIGHTS: usize = 4;
pub(crate) const MAX_CASCADES: usize = 4;
/// Overlap antar-cascade untuk blend tepi (Bevy default 0.2).
pub(crate) const CASCADE_OVERLAP: f32 = 0.2;
pub(crate) const SHADOW_DEPTH_BIAS: f32 = 0.02;
pub(crate) const SHADOW_NORMAL_BIAS: f32 = 1.8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DirectionalLight {
    /// Arah KE cahaya (matahari/bulan), ternormalisasi.
    pub(crate) direction_to_light: [f32; 3],
    pub(crate) color: [f32; 3],
    /// Pengali illuminance relatif; warna sudah memuatnya di
    /// pemanggil lama, field ini untuk dokumentasi/uji.
    pub(crate) illuminance: f32,
    pub(crate) shadow_enabled: bool,
    pub(crate) shadow_strength: f32,
    pub(crate) shadow_depth_bias: f32,
    pub(crate) shadow_normal_bias: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct AmbientLight {
    pub(crate) sky_color: [f32; 3],
    pub(crate) ground_color: [f32; 3],
    pub(crate) brightness: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PointLight {
    pub(crate) position: [f32; 3],
    pub(crate) color: [f32; 3],
    /// Intensitas relatif; shader membaginya dengan d^2
    /// (atenuasi fisik Bevy), jadi pemanggil menskalakan
    /// dengan range^2/2 supaya nilai di setengah range
    /// kira-kira sama dengan intensitas yang ditulis.
    pub(crate) intensity: f32,
    pub(crate) range: f32,
    pub(crate) radius: f32,
    // Point shadow cube kecil hanya preset Tinggi di
    // renderer; preset lain mengabaikannya demi FPS.
    pub(crate) shadow_enabled: bool,
}
impl PointLight {
    pub(crate) const OFF: PointLight = PointLight {
        position: [0.0; 3], color: [0.0; 3], intensity: 0.0,
        range: 0.0, radius: 0.0, shadow_enabled: false };
    pub(crate) fn new(position: [f32; 3], color: [f32; 3],
                      strength: f32, range: f32) -> PointLight {
        let range = if range.is_finite() { range.max(0.0) } else { 0.0 };
        PointLight { position, color,
            intensity: strength.max(0.0) * range * range / 2.0,
            range, radius: range * 0.5, shadow_enabled: range > 0.1 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SpotLight {
    pub(crate) position: [f32; 3],
    /// Arah sorot (dari lampu ke target), ternormalisasi.
    pub(crate) direction: [f32; 3],
    pub(crate) color: [f32; 3],
    pub(crate) intensity: f32,
    pub(crate) range: f32,
    pub(crate) inner_angle: f32,
    pub(crate) outer_angle: f32,
    pub(crate) shadow_enabled: bool,
}
impl SpotLight {
    pub(crate) const OFF: SpotLight = SpotLight {
        position: [0.0; 3], direction: [0.0, -1.0, 0.0],
        color: [0.0; 3], intensity: 0.0, range: 0.0,
        inner_angle: 0.0, outer_angle: 0.0,
        shadow_enabled: false };
    pub(crate) fn new(position: [f32; 3], direction: [f32; 3],
                      color: [f32; 3], strength: f32, range: f32,
                      inner_angle: f32, outer_angle: f32)
        -> SpotLight {
        let range = if range.is_finite() { range.max(0.0) } else { 0.0 };
        let outer = if outer_angle.is_finite() {
            outer_angle.clamp(0.01, 1.5) } else { 0.74 };
        let inner_angle = if inner_angle.is_finite() {
            inner_angle } else { 0.0 };
        let clean = |v: [f32; 3]| v.map(
            |x| if x.is_finite() { x } else { 0.0 });
        let (position, direction, color) =
            (clean(position), clean(direction), clean(color));
        SpotLight { position, direction, color,
            intensity: strength.max(0.0) * range * range / 2.0,
            range, inner_angle: inner_angle.clamp(0.0, outer),
            outer_angle: outer, shadow_enabled: range > 0.1 }
    }
}

/// Satu rig cahaya per material 3D (luar ruangan / interior).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LightRig {
    pub(crate) directional: DirectionalLight,
    pub(crate) ambient: AmbientLight,
    pub(crate) points: [PointLight; MAX_POINT_LIGHTS],
    pub(crate) spot: SpotLight,
    /// Exposure relatif hasil EV100 (1.0 = siang acuan);
    /// shader memakai tonemapping ACES ringan dicampur
    /// supaya palet pixel tidak bergeser jauh.
    pub(crate) exposure: f32,
}

/// Bounds far tiap cascade: spasi eksponensial dari bound
/// pertama ke radius maksimum (pola CascadeShadowConfig
/// Bevy). Nilai rusak di-clamp aman; cascade di atas jumlah
/// aktif mengulang bound terakhir.
pub(crate) fn cascade_bounds(count: usize, max_radius: f32)
    -> [f32; MAX_CASCADES] {
    let count = count.clamp(1, MAX_CASCADES);
    let max_r = if max_radius.is_finite() {
        max_radius.clamp(4.0, 120.0) } else { 38.0 };
    let first = (max_r * 0.22).clamp(5.0, 12.0).min(max_r);
    let mut out = [max_r; MAX_CASCADES];
    if count == 1 { out[0] = max_r; return out; }
    for i in 0..count {
        let k = i as f32 / (count - 1) as f32;
        out[i] = first * (max_r / first).powf(k);
    }
    out[count - 1] = max_r;
    out
}

/// Atenuasi jarak Bevy: falloff range halus dikali 1/d^2.
/// Diuji di batas: 0 di range, menurun monoton, tidak
/// meledak di d=0 (clamp penyebut seperti shader).
pub(crate) fn distance_attenuation(dist: f32, range: f32) -> f32 {
    if !(range > 0.0) || !dist.is_finite() { return 0.0; }
    // Linear mulus cermin shader: 1 di sumber, 0 di range.
    let lin = (1.0 - dist.max(0.0) / range).clamp(0.0, 1.0);
    lin * lin * (3.0 - 2.0 * lin)
}

/// Faktor kerucut spot: 1 di dalam inner, 0 di luar outer,
/// smoothstep di antaranya (cos sudut).
pub(crate) fn spot_factor(cos_angle: f32, inner: f32,
                           outer: f32) -> f32 {
    let (ci, co) = (inner.cos(), outer.cos());
    if ci <= co { return if cos_angle >= co { 1.0 } else { 0.0 }; }
    let k = ((cos_angle - co) / (ci - co)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Exposure relatif dari EV100 (Bevy: exp2(-ev100)/1.2,
/// di sini dinormalisasi ke EV100 siang 15 = 1.0 supaya
/// palet lama tetap acuan; malam EV lebih rendah menaikkan
/// exposure terbatas, di-clamp agar tidak mencuci pixel).
pub(crate) fn exposure_from_ev100(ev100: f32) -> f32 {
    if !ev100.is_finite() { return 1.0; }
    (2.0f32).powf(15.0 - ev100).clamp(0.55, 1.30)
}

/// Kekuatan emissive jendela: 0 di siang (ambient terang),
/// naik tajam saat ambient gelap, lantai dari faktor malam
/// eksplisit supaya interior ikut menyala malam hari.
/// Cermin rumus shader WGSL flag 6.
pub(crate) fn emissive_strength(amb_lum: f32, night: f32) -> f32 {
    let a = if amb_lum.is_finite() { amb_lum } else { 1.0 };
    let n = if night.is_finite() { night.clamp(0.0, 1.0) }
            else { 0.0 };
    ((0.35 - a) * 3.0).clamp(0.0, 0.9).max(n * 0.8)
}

/// Inti pijar emissive (flag 6) sebelum tonemap: masker
/// luminans memisahkan kaca terang dari kusen gelap, lalu
/// warna hangat HDR ditambahkan (bukan tekstur biru siang
/// dikali): kaca 16px biru (lum ~0,53) dan 32px hangat
/// (lum ~0,85) sama-sama jadi inti >1 malam hari, kusen
/// (lum ~0,25) tidak ikut menyala. Cermin rumus WGSL.
pub(crate) fn emissive_core(tex_rgb: [f32; 3], strength: f32)
    -> [f32; 3] {
    let lum = tex_rgb[0] * 0.299 + tex_rgb[1] * 0.587
        + tex_rgb[2] * 0.114;
    let k = ((lum - 0.28) / 0.34).clamp(0.0, 1.0);
    let mask = k * k * (3.0 - 2.0 * k);
    let s = if strength.is_finite() {
        strength.clamp(0.0, 1.2) } else { 0.0 } * mask * 1.70;
    [1.45 * s, 0.88 * s, 0.40 * s]
}

// ---- Halo pijar billboard (pengganti bloom fullscreen) ----
// Angka pilihan agent: cap halo terdekat + skala radius/
// intensitas per kategori Cahaya x Grafis. Rendah/Rendah
// = 15 halo kecil redup (HP bukti FPS33 tidak membayar
// bloom), Tinggi/Tinggi = 64. Satu halo = 1 quad additive
// (4 vertex/2 tri), tanpa pass/target tambahan.
pub(crate) fn halo_preset(cahaya: u8, grafis: u8)
    -> (usize, f32, f32) {
    let (cap, r, i) = match cahaya.min(2) {
        0 => (20usize, 0.72f32, 0.62f32),
        2 => (56, 1.08, 1.0),
        _ => (36, 0.90, 0.85),
    };
    let (gc, gr, gi) = match grafis.min(2) {
        0 => (0.75f32, 0.85f32, 0.85f32),
        2 => (1.15, 1.10, 1.05),
        _ => (1.0, 1.0, 1.0),
    };
    (((cap as f32 * gc).round() as usize).max(1),
     r * gr, i * gi)
}
/// Kekuatan halo dari faktor malam: mati siang (tidak
/// washout), naik halus senja/fajar, penuh malam. Api
/// yang memang menyala siang (obor/api unggun) memakai
/// lantai sendiri di pemanggil, bukan di sini.
pub(crate) fn halo_night_k(night: f32) -> f32 {
    if !night.is_finite() { return 0.0; }
    let k = ((night - 0.03) * 1.7).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
/// Flicker api/lentera deterministik dari fase posisi +
/// waktu: amplitudo kecil (+-11%), tidak pernah padam/
/// meledak, dua sumber beda fase tidak berkedip serempak.
pub(crate) fn halo_flicker(phase: f32, t: f32) -> f32 {
    if !phase.is_finite() || !t.is_finite() { return 1.0; }
    1.0 + 0.07 * (t * 9.0 + phase).sin()
        + 0.04 * (t * 23.0 + phase * 1.7).sin()
}
