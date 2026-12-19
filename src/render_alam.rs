// Lapisan alam, hewan ambient, dan FX lingkungan
// (dipisah dari render3d.rs 2026-12-17,
// behavior-preserving): langit/matahari/bulan, streak/
// glow/api/asap, hewan deterministik, nature_fx.
use crate::*;

// ---- lapisan alam & desa hidup (Codixel environment) ----
// Efek deterministik dari hash tile + waktu: tanpa state
// partikel tersimpan, tanpa alokasi per frame, cap keras
// ENV_PARTICLE_CAP. Skala jarak: hanya radius pandang kamera.
// Api/air/angin/tanah/listrik/daun jatuh/asap/kunang/burung.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) const ENV_PARTICLE_CAP: usize = 420;
pub(crate) const ENV_RADIUS: i32 = 30; // meter dari fokus

// embusan angin 0..1 murni (seam dites): dua sinus tak
// seirama, gust sesekali, tidak pernah negatif/lebih 1
pub(crate) fn wind_gust(t: f32) -> f32 {
    (0.45 + 0.30 * (t * 0.35).sin() + 0.25 * (t * 0.13 + 1.7).sin())
        .clamp(0.0, 1.0)
}
// fase gerak air 0..1 murni dari waktu + offset tile
pub(crate) fn water_phase(t: f32, tx: i32, ty: i32) -> f32 {
    (t * 0.22 + (hash2(tx, ty) % 97) as f32 / 97.0).fract()
}
// ombak laut murni: posisi crest di dalam baris tile 0..1,
// bergerak ke utara menuju pantai (ty mengecil), panjang
// gelombang 6 m; kekuatan dari kedalaman: dangkal pecah
// kuat, dalam hanya band lembut
// alas FX permukaan air: y_off tile air = water_y + alas
// ini, literal lift quad permukaan (-0,14..-0,10) mendarat
// di atas permukaan chunk (water_y), bukan di bawahnya
// kalah depth. Seam murni: vertex Y = water_fx_y(water_y,
// lift) dites > water_y untuk semua lift permukaan.
pub(crate) const WATER_FX_BASE: f32 = 0.15;
pub(crate) fn water_fx_y(water_y: f32, lift: f32) -> f32 {
    water_y + WATER_FX_BASE + lift
}
pub(crate) fn sea_crest(t: f32, ty: i32, depth: i32) -> (f32, f32) {
    let off = 1.0 - (t * 0.18 + ty as f32 / 6.0).rem_euclid(1.0);
    let strength = if depth < 8 { 1.0 }
        else if depth > 40 { 0.35 }
        else { 1.0 - (depth - 8) as f32 / 32.0 * 0.65 };
    (off, strength)
}
// ombak sungai murni: posisi chevron crest di tile 0..1,
// hanyut ke hilir +x searah garis arus lama, gelombang 4 m
pub(crate) fn river_crest(t: f32, tx: i32) -> f32 {
    (t * 0.30 + tx as f32 / 4.0).rem_euclid(1.0)
}
// posisi daun jatuh murni: siklus turun dari kanopi, drift
// angin + goyang; k 0..1 = progres siklus
pub(crate) fn leaf_fall(k: f32, seed: u32, gust: f32, top: f32) -> (f32, f32, f32) {
    let ph = (seed % 628) as f32 / 100.0;
    let x = gust * k * 3.2 + (k * 9.0 + ph).sin() * 0.45;
    let z = (k * 7.0 + ph * 1.3).cos() * 0.4;
    let y = 0.15 + (top - 0.15) * (1.0 - k);
    (x, y, z)
}
// langit per jam dunia hue-shifted (zenit ke horizon 6 pita + helper warna tunggal)
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn sky_of_hour(hour: f32) -> Color {
    let day = SKY;
    let night = Color::new(0.04, 0.05, 0.12, 1.0);
    let dusk = Color::new(0.86, 0.44, 0.34, 1.0);
    let mix = |a: Color, b: Color, k: f32| Color::new(
        a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k,
        a.b + (b.b - a.b) * k, 1.0);
    if (7.0..17.0).contains(&hour) { day }
    else if (17.0..19.0).contains(&hour) {
        mix(day, dusk, (hour - 17.0) / 2.0)
    } else if (19.0..20.5).contains(&hour) {
        mix(dusk, night, (hour - 19.0) / 1.5)
    } else if (4.5..6.0).contains(&hour) {
        mix(night, dusk, (hour - 4.5) / 1.5)
    } else if (6.0..7.0).contains(&hour) {
        mix(dusk, day, hour - 6.0)
    } else { night }
}

// Pencahayaan directional realistis murni dari jam+cuaca:
// arah KE matahari (pagi timur rendah = bayangan panjang ke
// barat, siang tinggi = pendek, sore barat = panjang ke
// timur), malam diganti bulan biru lemah. Mendung/hujan
// (wi) memudarkan cahaya langsung + kekuatan shadow dan
// menaikkan ambient abu. Semua angka pilihan agent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SunLight {
    pub(crate) dir: [f32; 3],
    pub(crate) color: [f32; 3],
    pub(crate) ambient_sky: [f32; 3],
    pub(crate) ambient_ground: [f32; 3],
    pub(crate) shadow_strength: f32,
}
pub(crate) fn sun_light(hour: f32, weather_i: f32) -> SunLight {
    let h = if hour.is_finite() { hour.rem_euclid(24.0) } else { 12.0 };
    let wi = if weather_i.is_finite() {
        weather_i.clamp(0.0, 1.0) } else { 0.0 };
    let nf = night_factor(h);
    let mix3 = |a: [f32; 3], b: [f32; 3], k: f32| [
        a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k];
    // ambient hemisphere: siang langit biru/tanah hangat,
    // malam biru gelap; cuaca mengabukan + menaikkan lantai.
    let mut amb_sky = mix3([0.30, 0.34, 0.38],
                           [0.085, 0.11, 0.19], nf);
    let mut amb_gnd = mix3([0.28, 0.25, 0.20],
                           [0.045, 0.055, 0.085], nf);
    let grey = [0.42, 0.45, 0.50];
    amb_sky = mix3(amb_sky, grey, wi * 0.55 * (1.0 - nf));
    amb_gnd = mix3(amb_gnd, [0.34, 0.34, 0.34],
                   wi * 0.45 * (1.0 - nf));
    let sun = {
        let sp = ((h - 5.0) / 14.2).clamp(0.0, 1.0);
        let elev = (sp * std::f32::consts::PI).sin();
        let dir = vec3((sp * std::f32::consts::PI).cos() * 0.92,
                        0.14 + elev * 0.95, -0.34)
            .normalize_or_zero();
        // fajar/senja hangat oranye, siang putih netral
        let warm = 1.0 - elev;
        let base = [0.78, 0.76 - warm * 0.22, 0.72 - warm * 0.38];
        let inten = (0.25 + elev * 0.85)
            * (1.0 - wi * 0.88) * (1.0 - nf * 0.55);
        SunLight { dir: [dir.x, dir.y, dir.z],
            color: [base[0] * inten, base[1] * inten,
                    base[2] * inten],
            ambient_sky: amb_sky, ambient_ground: amb_gnd,
            shadow_strength: (0.92 * (0.35 + elev * 0.65)
                * (1.0 - wi) * (1.0 - wi)
                * (1.0 - nf * 0.7)).clamp(0.0, 0.95) }
    };
    let moon = {
        // bulan: lintasan malam 19.30..04.30, cahaya biru
        // lemah, shadow tipis tetap terbaca arahnya.
        let mp = if h >= 19.2 { (h - 19.2) / 9.6 }
                 else { (h + 4.8) / 9.6 };
        let mp = mp.clamp(0.0, 1.0);
        let dir = vec3((mp * std::f32::consts::PI).cos() * 0.72,
                        0.42 + (mp * std::f32::consts::PI).sin()
                            * 0.55, -0.30)
            .normalize_or_zero();
        let inten = 0.32 * (1.0 - wi * 0.9)
            * (mp * std::f32::consts::PI).sin().clamp(0.0, 1.0);
        SunLight { dir: [dir.x, dir.y, dir.z],
            color: [0.55 * inten, 0.68 * inten, 1.0 * inten],
            ambient_sky: amb_sky, ambient_ground: amb_gnd,
            shadow_strength: 0.55 * (1.0 - wi) * (1.0 - wi)
                * (mp * std::f32::consts::PI).sin().clamp(0.0, 1.0) }
    };
    // blend kontinu senja/fajar: tidak ada teleport arah
    // cahaya saat cabang matahari<->bulan berganti
    let d = vec3(sun.dir[0] + (moon.dir[0] - sun.dir[0]) * nf,
                 sun.dir[1] + (moon.dir[1] - sun.dir[1]) * nf,
                 sun.dir[2] + (moon.dir[2] - sun.dir[2]) * nf)
        .normalize_or_zero();
    SunLight { dir: [d.x, d.y, d.z],
        color: mix3(sun.color, moon.color, nf),
        ambient_sky: amb_sky, ambient_ground: amb_gnd,
        shadow_strength: sun.shadow_strength
            + (moon.shadow_strength - sun.shadow_strength) * nf }
}
/// 6 pita warna langit (zenit `[0]` -> horizon `[5]`) per jam dunia & intensitas cuaca.
pub(crate) fn sky_palette_bands(hour: f32, weather_i: f32) -> [Color; 6] {
    let h = if hour.is_finite() { hour.rem_euclid(24.0) } else { 12.0 };
    let wi = if weather_i.is_finite() { weather_i.clamp(0.0, 1.0) } else { 0.0 };
    let c = |r: f32, g: f32, b: f32| Color::new(r, g, b, 1.0);
    let dawn: [Color; 6] = [
        c(0.16, 0.19, 0.32), c(0.27, 0.26, 0.42), c(0.42, 0.34, 0.48),
        c(0.65, 0.42, 0.50), c(0.86, 0.53, 0.46), c(0.89, 0.68, 0.52),
    ];
    let day: [Color; 6] = [
        c(0.15, 0.32, 0.56), c(0.20, 0.42, 0.66), c(0.29, 0.54, 0.76),
        SKY, c(0.57, 0.78, 0.89), c(0.77, 0.88, 0.91),
    ];
    let dusk: [Color; 6] = [
        c(0.13, 0.11, 0.23), c(0.25, 0.16, 0.31), c(0.41, 0.22, 0.35),
        c(0.60, 0.28, 0.36), c(0.81, 0.38, 0.33), c(0.92, 0.58, 0.38),
    ];
    let night: [Color; 6] = [
        c(0.035, 0.047, 0.10), c(0.05, 0.07, 0.14), c(0.07, 0.10, 0.19),
        c(0.095, 0.13, 0.24), c(0.125, 0.18, 0.30), c(0.17, 0.24, 0.38),
    ];
    let mix_b = |a: [Color; 6], b: [Color; 6], k: f32| -> [Color; 6] {
        let k = smooth01(k);
        std::array::from_fn(|i| Color::new(
            a[i].r + (b[i].r - a[i].r) * k,
            a[i].g + (b[i].g - a[i].g) * k,
            a[i].b + (b[i].b - a[i].b) * k, 1.0,
        ))
    };
    let mut out = if (7.0..17.0).contains(&h) {
        day
    } else if (17.0..19.0).contains(&h) {
        mix_b(day, dusk, (h - 17.0) / 2.0)
    } else if (19.0..20.5).contains(&h) {
        mix_b(dusk, night, (h - 19.0) / 1.5)
    } else if (4.5..6.0).contains(&h) {
        mix_b(night, dawn, (h - 4.5) / 1.5)
    } else if (6.0..7.0).contains(&h) {
        mix_b(dawn, day, h - 6.0)
    } else {
        night
    };
    let storm = c(0.36, 0.42, 0.52);
    let gk = wi * 0.62;
    if gk > 0.001 {
        for band in &mut out {
            band.r += (storm.r - band.r) * gk;
            band.g += (storm.g - band.g) * gk;
            band.b += (storm.b - band.b) * gk;
        }
    }
    out
}

/// Vektor bayangan matahari dunia `(dx, dz, strength)` per jam `0..24`.
pub(crate) fn sun_shadow_offset(hour: f32) -> (f32, f32, f32) {
    if !hour.is_finite() { return (0.45, 0.25, 0.62); }
    let h = hour.rem_euclid(24.0);
    if !(5.5..=19.0).contains(&h) {
        return (0.25, 0.20, 0.28);
    }
    let u = (h - 12.0) / 7.0; // pagi < 0 (bayangan ke barat), sore > 0 (ke timur)
    (u * 0.85, 0.22 + (1.0 - u.abs()) * 0.12, 0.72 - u.abs() * 0.16)
}
// faktor malam 0..1 murni dari jam: senja 17.30-19.30 naik,
// malam penuh 19.30-04.30, fajar 04.30-07.00 turun (smoothstep
// supaya transisi tidak patah per jam)
pub(crate) fn night_factor(hour: f32) -> f32 {
    let smooth = |k: f32| { let k = k.clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k) };
    if (7.0..17.5).contains(&hour) { 0.0 }
    else if (17.5..19.5).contains(&hour) {
        smooth((hour - 17.5) / 2.0)
    } else if (4.5..7.0).contains(&hour) {
        1.0 - smooth((hour - 4.5) / 2.5)
    } else { 1.0 }
}
// gelap overlay malam 0..0.30: sejak lighting realistis,
// ambient malam + cahaya bulan sudah menggelapkan dunia di
// shader; overlay tinggal lapisan biru tipis supaya tidak
// dobel-gelap. Pool cahaya + label/HUD tetap terbaca.
pub(crate) fn night_alpha(hour: f32) -> f32 {
    night_factor(hour) * 0.30
}

// intensitas berkas sinar matahari (pagi & golden hour sore, padam malam/badai)
pub(crate) fn cinematic_godray_alpha(hour: f32, weather_i: f32) -> f32 {
    if !hour.is_finite() || !weather_i.is_finite() { return 0.0; }
    let h = hour.rem_euclid(24.0);
    if !(5.3..=19.2).contains(&h) { return 0.0; }
    let morn = (1.0 - ((h - 7.4) / 2.1).abs()).clamp(0.0, 1.0);
    let eve = (1.0 - ((h - 17.5) / 1.9).abs()).clamp(0.0, 1.0);
    let noon = if (8.5..=16.5).contains(&h) { 0.03 } else { 0.0 };
    let base = (morn * 0.14).max(eve * 0.16).max(noon);
    let clear_k = (1.0 - weather_i.clamp(0.0, 1.0) * 1.15).max(0.0);
    (base * clear_k).clamp(0.0, 0.17)
}
// suhu warna partikel bertahap: inti putih-emas panas -> warna hidup -> bara hangat
pub(crate) fn particle_heat_color(base: Color, life: f32, fx: u8) -> Color {
    let l = if life.is_finite() { life.max(0.0) } else { 0.0 };
    let t = (l / 0.45).clamp(0.0, 1.0);
    let a = base.a.clamp(0.52, 1.0);
    if t > 0.70 {
        let k = (t - 0.70) / 0.30;
        let core = if fx == FX_BOLT {
            Color::new(1.85, 2.15, 2.45, a)
        } else {
            Color::new(2.35, 2.15, 1.55, a)
        };
        Color::new(
            (base.r * 1.65) + (core.r - base.r * 1.65) * k,
            (base.g * 1.65) + (core.g - base.g * 1.65) * k,
            (base.b * 1.65) + (core.b - base.b * 1.65) * k,
            a,
        )
    } else if t >= 0.25 {
        Color::new(base.r * 1.65, base.g * 1.65, base.b * 1.65, a)
    } else {
        let cool = 0.78 + (t / 0.25) * 0.87;
        let warm_r = (base.r * cool * 1.15).max(0.55);
        Color::new(warm_r, base.g * cool * 0.85, base.b * cool * 0.75, a)
    }
}
// panjang streak sejajar kecepatan (meter) untuk percik/tebasan/petir
pub(crate) fn particle_streak_len(vel: Vec2, life: f32, fx: u8) -> f32 {
    if !vel.is_finite() || !life.is_finite() { return 0.0; }
    let spd = vel.length();
    let l = (life / 0.35).clamp(0.20, 1.0);
    let k = match fx {
        FX_IMPACT => 0.0036,
        FX_SPARK => 0.0030,
        FX_TRAIL => 0.0042,
        FX_BOLT | FX_METEOR => 0.0032,
        _ => 0.0,
    };
    (spd * k * (0.45 + 0.55 * l)).clamp(0.0, 1.35)
}
// bilah streak silang 2-quad ringan (8 vertex) tajam dari segala sudut kamera
pub(crate) fn streak_beam(b: &mut B, p0: Vec3, p1: Vec3, w0: f32, w1: f32,
               cell: usize, tint: Color) {
    let dir = p1 - p0;
    if dir.length_squared() < 1e-6 { return; }
    let s1 = if dir.x.abs() + dir.z.abs() < 0.02 {
        vec3(1.0, 0.0, 0.0)
    } else {
        let h = vec2(-dir.z, dir.x).normalize_or_zero();
        vec3(h.x, 0.0, h.y)
    };
    let s2 = dir.normalize().cross(s1).normalize_or_zero();
    for s in [s1, s2] {
        b.quad([p0 - s * w0, p0 + s * w0, p1 + s * w1, p1 - s * w1],
               cell, tint);
    }
}
pub(crate) fn glow_quad(b: &mut B, cx: f32, y: f32, cz: f32, r: f32,
             tint: Color) {
    // Pool cahaya radial linear: alpha turun mulus ke tepi,
    // tanpa silang/petak tekstur ember (bug screenshot).
    b.radial_disc(cx, y, cz, r, r, tint);
}
// api unggun/lentera: dua lapis silang api (luar oranye + inti putih-emas) +
// bara bintang melingkar naik + pijar tanah hangat
pub(crate) fn flame_fx(b: &mut B, x: f32, y: f32, z: f32, s: f32, t: f32,
            seed: u32, night: f32, wind: f32, n: &mut usize,
            cap: usize) {
    // flicker halus terbatas (halo_flicker +-11%),
    // fase deterministik dari seed posisi sumber
    let flick = halo_flicker((seed % 628) as f32 / 100.0, t);
    b.cross(x, y, z, 0.68 * s * flick, 0.92 * s * flick, TX_FLAME,
            Color::new(2.25, 1.55, 0.95, 1.0));
    b.cross(x, y + 0.04 * s, z, 0.36 * s * flick, 0.56 * s * flick,
            TX_FLAME, Color::new(2.55, 2.30, 1.65, 0.95));
    // pool tanah tetap gradasi radial linear; alpha
    // diturunkan karena tint HDR kini benar-benar >1
    // sampai shader (dulu ter-clamp u8 di vertex)
    glow_quad(b, x, y + 0.03, z, 1.25 * s,
              Color::new(1.55, 0.95, 0.38, 0.20 + night * 0.34));
    for k in 0..3 {
        if *n >= cap { return; }
        let cyc = (t * (0.38 + k as f32 * 0.12)
                   + (seed % 50) as f32 / 50.0 + k as f32 * 0.37)
            .fract();
        let ex = x + (cyc * 7.5 + k as f32 * 2.1).sin() * 0.22 * s
            + wind * cyc * 0.55;
        let ez = z + (cyc * 6.0 + k as f32 * 1.4).cos() * 0.14 * s;
        let es = (0.14 - cyc * 0.07).max(0.06) * s.max(0.6);
        let col = Color::new(2.45 - cyc * 0.4, 2.05 - cyc * 0.95,
                             0.95 - cyc * 0.65, 1.0 - cyc * 0.35);
        b.cross(ex, y + 0.45 * s + cyc * 1.45 * s - es * 0.5, ez,
                es, es, TX_EMBER, col);
        *n += 1;
    }
}
// ---- Halo pijar billboard additive (flag 9) ----
// Pengganti bloom fullscreen: 1 quad additive per sumber
// terdekat (cap halo_preset per Cahaya x Grafis), depth-
// test nyala/depth-write mati di renderer. Kandidat
// dikumpulkan array tetap tanpa alokasi, yang jauh
// dibuang sebelum emit (cap terdekat, bukan urutan scan).
#[derive(Clone, Copy)]
pub(crate) struct HaloSrc {
    pub(crate) pos: Vec3,
    pub(crate) radius: f32,
    pub(crate) col: [f32; 3],
    pub(crate) k: f32, // kekuatan 0..1 (malam/api siang)
    pub(crate) phase: f32, // <0 = stabil (jendela)
    pub(crate) d2: f32,
}
impl HaloSrc {
    pub(crate) const EMPTY: HaloSrc = HaloSrc {
        pos: Vec3::ZERO, radius: 0.0, col: [0.0; 3],
        k: 0.0, phase: -1.0, d2: f32::MAX };
}
pub(crate) const HALO_CAND_CAP: usize = 256;
pub(crate) fn halo_push(arr: &mut [HaloSrc], n: &mut usize,
                        focus: Vec3, mut src: HaloSrc) {
    if src.k <= 0.003 || !(src.radius > 0.01) { return; }
    src.d2 = (src.pos.x - focus.x).powi(2)
        + (src.pos.z - focus.z).powi(2);
    if *n < arr.len() {
        arr[*n] = src;
        *n += 1;
        return;
    }
    // penuh: ganti kandidat terjauh bila ini lebih dekat
    let (mut far, mut far_d2) = (usize::MAX, -1.0f32);
    for (i, h) in arr.iter().enumerate() {
        if h.d2 > far_d2 { far = i; far_d2 = h.d2; }
    }
    if src.d2 < far_d2 { arr[far] = src; }
}
/// Sumbu billboard kamera (right, up) dari yaw/pitch TPS.
pub(crate) fn halo_axes(yaw: f32, pitch: f32) -> (Vec3, Vec3) {
    let r2 = cam_right2(yaw);
    let right = vec3(r2.x, 0.0, r2.y);
    let fwd = -cam_offset(yaw, pitch, 1.0).normalize_or_zero();
    let up = right.cross(fwd).normalize_or_zero();
    (right, if up.length_squared() < 0.5 {
        Vec3::Y } else { up })
}
/// Emit halo terdekat ke builder additive `hb`; return
/// jumlah teremit (bukti biaya host: x4 vertex/x2 tri).
pub(crate) fn halo_emit(hb: &mut B, arr: &mut [HaloSrc],
                        cap: usize, r_scale: f32, i_scale: f32,
                        right: Vec3, up: Vec3, t: f32) -> usize {
    arr.sort_by(|a, b| a.d2.total_cmp(&b.d2));
    let mut emitted = 0usize;
    for h in arr.iter().take(cap) {
        let flick = if h.phase >= 0.0 {
            halo_flicker(h.phase, t) } else { 1.0 };
        let i = i_scale * flick;
        hb.halo(h.pos, h.radius * r_scale, right, up,
                Color::new(h.col[0] * i, h.col[1] * i,
                           h.col[2] * i, h.k));
        emitted += 1;
    }
    emitted
}
pub(crate) const HALO_WARM: [f32; 3] = [1.30, 0.78, 0.34];
pub(crate) const HALO_WINDOW: [f32; 3] = [1.12, 0.68, 0.30];

// asap cerobong/dapur: kepulan 3-nada bergulung membesar lalu menyusut halus
pub(crate) fn smoke_fx(b: &mut B, x: f32, y: f32, z: f32, t: f32,
            seed: u32, wind: f32, n: &mut usize, cap: usize) {
    for k in 0..3 {
        if *n >= cap { return; }
        let cyc = (t * 0.16 + (seed % 40) as f32 / 40.0
                   + k as f32 / 3.0).fract();
        let sx = x + wind * cyc * 2.3
            + (cyc * 5.0 + k as f32).sin() * 0.22;
        let sz = z + (cyc * 3.8 + k as f32).cos() * 0.12;
        let env = if cyc > 0.72 { ((1.0 - cyc) / 0.28).clamp(0.15, 1.0) }
                  else { 1.0 };
        let w = (0.42 + cyc * 1.15) * (0.45 + 0.55 * env);
        b.cross(sx, y + cyc * 2.7, sz, w, w * 0.82, TX_SMOKE,
                Color::new(1.04, 1.04, 1.10, 0.50 + 0.28 * (1.0 - cyc)));
        *n += 1;
    }
}


// Hewan ambient: src/nonhuman/<hewan>.rs + registry
// nonhuman/mod.rs (penempatan animal_at* di sana).

// warna spanduk/gerbang per identitas desa (Codixel: satu
// aksen terbaca per desa, keluarga palet sama)
pub(crate) fn village_color(kind: u8) -> Color {
    match kind {
        VK_NELAYAN => Color::new(0.25, 0.55, 1.25, 1.0),
        VK_PETANI => Color::new(0.45, 1.05, 0.45, 1.0),
        VK_HUTAN => Color::new(0.20, 0.75, 0.45, 1.0),
        VK_GUNUNG => Color::new(0.75, 0.75, 0.95, 1.0),
        VK_PASAR => Color::new(1.35, 0.45, 0.35, 1.0),
        _ => Color::new(0.35, 0.50, 1.30, 1.0),
    }
}
pub(crate) fn wander_off(t: f32, h: u32, r: f32) -> (f32, f32) {
    let ph = (h % 628) as f32 / 100.0;
    let a = t * 0.21 + ph;
    let rr = r * (0.55 + 0.45 * (t * 0.13 + ph * 2.0).sin());
    (a.cos() * rr, a.sin() * rr)
}
// perahu tambat ambient: lambung+cadik membentang +-1,15 m dari
// pusat tile, jadi 3x3 tile di sekitarnya harus air semua;
// tanpa ini lambung menembus dermaga/pulau di tile sebelah
pub(crate) fn ambient_boat_clear(w: &PcgWorld, tx: i32, ty: i32)
    -> bool {
    (-1..=1).all(|dy| (-1..=1).all(|dx|
        w.tile(tx + dx, ty + dy) == TK_WATER))
}
pub(crate) fn nature_fx(b: &mut B, hb: &mut B, g: &Game, fr: &Frame, focus: Vec3) {
    let t = fr.time;
    let hour = clock_hour(g.world.clock);
    let night = night_factor(hour);
    let gust = wind_gust(t);
    // cuaca terhaluskan main.rs: angin efektif + porsi hujan
    // menggerakkan kanopi/rumput/ombak/cipratan di bawah
    let wi = g.settings.weather_i;
    let wind = weather_wind(wi, gust);
    let rain_amt = rain_amount(wi);
    // kategori terpisah: cap lingkungan dari Partikel,
    // cap hewan dari Grafis (Sedang = 420/64 lama)
    let env_cap = partikel_env_cap(g.settings.gfx.partikel);
    let animal_cap = grafis_preset(g.settings.gfx.grafis).1;
    // halo pijar: kandidat sumber cahaya frame ini,
    // di-emit terdekat sesudah pindai (cap Cahaya x Grafis)
    let mut halos = [HaloSrc::EMPTY; HALO_CAND_CAP];
    let mut n_halo = 0usize;
    let night_k = halo_night_k(night);
    let mut n = 0usize; // partikel bersama vs env_cap
    // sub-cap sendiri, TIDAK makan n: cipratan SPLASH_CAP +
    // overlay kanopi CANOPY_OVERLAY_CAP; total pindai ini
    // terbatas env_cap + 140 + 180 (+animal_cap hewan di
    // atas, +overshoot per tile yang sudah ada di n)
    let mut n_splash = 0usize;
    let mut n_canopy = 0usize;
    // Rumput: kepadatan/penempatan sama semua preset
    // (acuan Rendah, perintah user) + cap interaksi tetap.
    let mut n_grass = 0usize;
    const GRASS_CAP: usize = 56;
    // Aktor yang membengkokkan rumput: 2 hero + warga +
    // monster dekat fokus (tanpa alokasi: array tetap).
    let mut actors = [(0.0f32, 0.0f32); 24];
    let mut n_actors = 0usize;
    for f in 0..2 {
        let hp = g.player.hero_pos[f];
        actors[n_actors] = (hp.x / T, hp.y / T); n_actors += 1;
    }
    for v in g.world.villagers.iter() {
        if n_actors >= 16 { break; }
        let (vx, vz) = (v.pos.x / T, v.pos.y / T);
        if (vx - focus.x).abs() < 18.0 && (vz - focus.z).abs() < 18.0 {
            actors[n_actors] = (vx, vz); n_actors += 1;
        }
    }
    for (_, pos) in g.entities.world.pos.iter() {
        if n_actors >= 24 { break; }
        let (mx, mz) = (pos.0.x / T, pos.0.y / T);
        if (mx - focus.x).abs() < 18.0 && (mz - focus.z).abs() < 18.0 {
            actors[n_actors] = (mx, mz); n_actors += 1;
        }
    }
    let (fx, fz) = (focus.x as i32, focus.z as i32);
    // pre-cull tile efek/hewan di belakang kamera (perf +
    // cap tidak habis untuk yang tidak terlihat)
    // cull tile murah: dot maju/kanan sekali per tile,
    // bukan trigonometri cam_on_screen per tile (3721 tile
    // x2 pindai = biaya submit). Margin lebar anti pop:
    // belakang 10 m + samping frustum kasar aspect nyata.
    let (cam_fwd, cam_right) = (cam_forward2(g.player.cam_yaw_s),
                                cam_right2(g.player.cam_yaw_s));
    let tan_h = (cam_fovy_kick(g) / 2.0).to_radians().tan()
        * fr.aspect.max(0.5);
    let tile_vis = |tx: i32, ty: i32| {
        let rel = vec2(tx as f32 + 0.5 - focus.x,
                       ty as f32 + 0.5 - focus.z);
        let fwd = rel.dot(cam_fwd);
        fwd > -14.0
            && rel.dot(cam_right).abs() < 18.0 + fwd.max(0.0) * tan_h
    };
    let lp0 = g.player.hero_pos[g.player.leader];
    let (plx, plz) = (lp0.x / T, lp0.y / T);
    let flee_r = if g.guard.dash_t > 0.0 { 4.0 } else { 2.2 };
    let flee = |x: f32, z: f32| -> (f32, f32) {
        let (dx, dz) = (x - plx, z - plz);
        let d = (dx * dx + dz * dz).sqrt();
        if d < flee_r && d > 0.01 {
            let k = (flee_r - d) * 0.9;
            (dx / d * k, dz / d * k)
        } else { (0.0, 0.0) }
    };
    // ---- pindai tile sekitar: daun jatuh, air bergerak,
    // buih tepi, air terjun, asap rumah, jemuran, sumur ----
    let shops = &g.world.shops;
    // ---- HEWAN DULU, cap sendiri: dulu hewan berbagi cap
    // partikel 420 dengan daun/air/rumput dalam pindai
    // utara->selatan, jadi saat cap penuh hewan di tile akhir
    // hilang mendadak (terasa "hilang saat mendekat"). Kini
    // hewan digambar pertama, cap 64 hewan, fade skala halus
    // 26-30 m (animal_fade), konsisten di dalam radius.
    with_world(|w| {
        let kinds: Vec<u8> = (0..w.nodes.len())
            .map(|i| village_kind(w, i, shops)).collect();
        let mut na = 0usize;
        for ty in fz - ENV_RADIUS..=fz + ENV_RADIUS {
            for tx in fx - ENV_RADIUS..=fx + ENV_RADIUS {
                if na >= animal_cap { return; }
                let d2 = (tx - fx).pow(2) + (ty - fz).pow(2);
                if d2 > ENV_RADIUS * ENV_RADIUS
                    || !tile_vis(tx, ty) { continue; }
                let tile = w.tile(tx, ty);
                if !matches!(tile, TK_WATER | TK_PLAZA | TK_ROAD
                             | TK_PATH | TK_GRASS | TK_FIELD) {
                    continue;
                }
                let h = hash2(tx, ty);
                // saringan murah dulu: node_at memindai 14 node,
                // hanya tile yang mungkin berhewan yang membayar
                let biome = w.biome_at(tx, ty) as u8;
                if h % 89 != 0
                    && animal_at_biome(tile, h, None, biome).is_none() {
                    continue;
                }
                if let Some(kind) = animal_at_biome(tile, h,
                    node_at(w, tx, ty).map(|i| kinds[i]), biome) {
                    let dist = ((tx - fx) as f32).hypot(
                        (ty - fz) as f32);
                    let fade = animal_fade(dist);
                    if fade <= 0.02 { continue; }
                    b.y_off = w.surf_y(tx, ty);
                    animal(b, kind, tx as f32 + 0.5,
                           ty as f32 + 0.5, t, h,
                           flee(tx as f32, ty as f32), fade);
                    na += 1;
                }
            }
        }
    });
    with_world(|w| {
        for ty in fz - ENV_RADIUS..=fz + ENV_RADIUS {
            for tx in fx - ENV_RADIUS..=fx + ENV_RADIUS {
                // berhenti hanya bila cap bersama DAN kedua
                // sub-cap penuh (kering = cipratan selesai):
                // cap bersama penuh di utara tidak lagi
                // mematikan cipratan/kanopi di selatan
                if n >= env_cap
                    && (rain_amt <= 0.0
                        || n_splash >= SPLASH_CAP)
                    && n_canopy >= CANOPY_OVERLAY_CAP {
                    return;
                }
                let d2 = (tx - fx).pow(2) + (ty - fz).pow(2);
                if d2 > ENV_RADIUS * ENV_RADIUS
                    || !tile_vis(tx, ty) { continue; }
                let h = hash2(tx, ty);
                // efek tile relatif elevasi/permukaan airnya;
                // air: alas WATER_FX_BASE di atas water_y
                // supaya lift permukaan negatif tetap di atas
                // permukaan chunk (dulu -0,28: cipratan/crest
                // tenggelam kalah depth)
                b.y_off = if w.tile(tx, ty) == TK_WATER {
                    water_fx_y(w.water_y(tx, ty), 0.0)
                } else { w.height_at(tx, ty) };
                // cipratan hujan di tanah + riak cincin di air:
                // cincin persegi pipih membesar lalu menyusut
                // di akhir siklus, fase hash+jam; gerbang
                // hash+radius splash_gate (dites: lolos di
                // bawah sub-cap, cap tidak habis di utara);
                // sub-cap sendiri, tidak makan cap bersama
                // (4 quad, bukan ring kubus 29 yang mahal)
                if n_splash < SPLASH_CAP
                    && matches!(w.tile(tx, ty), TK_GRASS | TK_FIELD
                        | TK_PATH | TK_ROAD | TK_PLAZA | TK_WATER)
                    && splash_gate(h, rain_amt, d2) {
                    let ph = (t * 1.9 + (h % 61) as f32 / 61.0)
                        .fract();
                    let water = w.tile(tx, ty) == TK_WATER;
                    let r = (0.07 + ph * if water { 0.34 }
                             else { 0.22 }) * (0.7 + rain_amt * 0.5)
                        * splash_ring_scale(ph)
                        // tier baru >0,6 tumbuh, tidak pop
                        * splash_tier_scale(h, rain_amt)
                        // onset hujan tumbuh dari titik
                        * splash_onset_scale(rain_amt);
                    let (cx, cz) = (tx as f32 + 0.5
                        + ((h >> 8) % 40) as f32 / 100.0 - 0.2,
                        ty as f32 + 0.5
                        + ((h >> 16) % 40) as f32 / 100.0 - 0.2);
                    let y = if water { -0.10 } else { 0.06 };
                    // lantai alpha di atas discard shader 0,45
                    let a = splash_alpha(ph, rain_amt);
                    let tint = Color::new(1.45, 1.75, 2.05, a);
                    let th = 0.035;
                    for (x0, z0, x1, z1) in [
                        (cx - r, cz - r, cx + r, cz - r + th),
                        (cx - r, cz + r - th, cx + r, cz + r),
                        (cx - r, cz - r, cx - r + th, cz + r),
                        (cx + r - th, cz - r, cx + r, cz + r)] {
                        b.quad([vec3(x0, y, z1), vec3(x1, y, z1),
                                vec3(x1, y, z0), vec3(x0, y, z0)],
                               TX_WATER, tint);
                    }
                    n_splash += 1;
                }
                // kehidupan laut: perahu bergoyang, camar
                // melingkar, kepiting pantai (cap partikel sama)
                if n < env_cap
                    && crate::pcg::is_sea(w.seed, tx, ty)
                    && w.tile(tx, ty) == TK_WATER {
                    b.y_off = 0.0; // laut permukaan 0
                    let depth = w.water_dist(tx, ty);
                    if depth < 46 && h % 173 == 0
                        && ambient_boat_clear(w, tx, ty) {
                        let bob = (t * 1.7 + h as f32).sin() * 0.07
                            * (1.0 + rain_amt * 2.2);
                        let (x, z) = (tx as f32 + 0.5, ty as f32 + 0.5);
                        // perahu tambat ambient = desain v2 mini:
                        // lambung teal, cadik bambu, layar lateen
                        b.cube(x - 1.15, -0.30 + bob, z - 0.40,
                               x + 1.15, 0.14 + bob, z + 0.40,
                               TX_BOAT_HULL, shade(WHITE, 1.15));
                        b.cube(x - 0.95, -0.18 + bob, z - 0.95,
                               x + 0.95, -0.04 + bob, z - 0.82,
                               TX_BAMBOO, shade(WHITE, 1.2));
                        b.cube(x - 0.95, -0.18 + bob, z + 0.82,
                               x + 0.95, -0.04 + bob, z + 0.95,
                               TX_BAMBOO, shade(WHITE, 1.2));
                        b.cube(x - 0.06, 0.10 + bob, z - 0.06,
                               x + 0.06, 1.65 + bob, z + 0.06,
                               TX_WOOD, shade(WHITE, 0.8));
                        for r in 0..5 {
                            let wdt = 0.95 - r as f32 * 0.17;
                            b.cube(x - wdt, 0.42 + r as f32 * 0.24 + bob,
                                   z - 0.035,
                                   x + 0.30, 0.64 + r as f32 * 0.24 + bob,
                                   z + 0.035, TX_SAIL, shade(WHITE, 1.15));
                        }
                        n += 1;
                    }
                    if depth >= 18 && h % 211 == 0 {
                        // pelampung penanda jalur/spot ikan:
                        // merah-putih bergoyang, terlihat jauh
                        let bob = (t * 2.1 + h as f32).sin() * 0.09
                            * (1.0 + rain_amt * 2.0);
                        let (x, z) = (tx as f32 + 0.5, ty as f32 + 0.5);
                        b.cube(x - 0.30, -0.12 + bob, z - 0.30,
                               x + 0.30, 0.28 + bob, z + 0.30,
                               TX_WALL_WHITE,
                               Color::new(1.9, 0.55, 0.45, 1.0));
                        b.cube(x - 0.30, 0.28 + bob, z - 0.30,
                               x + 0.30, 0.46 + bob, z + 0.30,
                               TX_WALL_WHITE, WHITE);
                        b.cube(x - 0.05, 0.46 + bob, z - 0.05,
                               x + 0.05, 0.95 + bob, z + 0.05,
                               TX_WOOD, shade(WHITE, 0.7));
                        n += 1;
                    }
                    if h % 389 == 0 {
                        camar::render_sea(b, t, tx, ty, h);
                        n += 1;
                    }
                } else if n < env_cap
                    && (0..=4).contains(
                        &(crate::pcg::sea_coast_y(w.seed, tx) - ty))
                    && w.tile(tx, ty) == TK_GRASS && h % 61 == 0 {
                    kepiting_pantai::render_shore(b, t, tx, ty, h);
                    n += 1;
                }
                // perahu/pelampung/camar laut di atas memakai
                // y_off=0 absolut (permukaan laut); kembalikan
                // alas tile sebelum match supaya crest/chevron/
                // buih laut tidak ikut turun ke bawah permukaan
                b.y_off = if w.tile(tx, ty) == TK_WATER {
                    water_fx_y(w.water_y(tx, ty), 0.0)
                } else { w.height_at(tx, ty) };
                // selain pohon (kanopi sub-cap sendiri),
                // cabang tile di bawah makan cap bersama:
                // lewati bila n penuh, pindai tetap lanjut
                if n >= env_cap
                    && w.tile(tx, ty) != TK_TREE {
                    continue;
                }
                match w.tile(tx, ty) {
                    TK_TREE => {
                        // spesies sekali untuk kanopi+daun jatuh
                        // (tree_species memindai 13x13 tile air);
                        // hanya bila salah satu benar-benar digambar
                        let canopy_on = h % 3 == 0
                            && n_canopy < CANOPY_OVERLAY_CAP;
                        let leaf_on = h % 5 == 0
                            && n < env_cap;
                        if !canopy_on && !leaf_on { continue; }
                        let sp = tree_species(w, shops, tx, ty);
                        // goyang kanopi: daun overlay di puncak
                        // kanopi voxel statis bergeser ikut
                        // angin/cuaca (canopy_sway terbatas
                        // +-0,24 m, chunk tidak dibangun ulang)
                        if canopy_on {
                            let tint0 = match sp {
                                SP_BAMBOO => Color::new(1.1, 1.45, 0.8, 0.9),
                                SP_PINE => Color::new(0.55, 1.0, 0.65, 0.9),
                                _ => Color::new(0.9, 1.35, 0.7, 0.9),
                            };
                            b.cross(tx as f32 + 0.5
                                    + canopy_sway(t, h, wind),
                                    canopy_y(sp, h),
                                    ty as f32 + 0.5,
                                    1.5, 1.1, TX_LEAF, tint0);
                            n_canopy += 1;
                        }
                        // 1 dari 5 pohon menjatuhkan daun:
                        // warna spesies, drift angin cuaca
                        // (cap bersama, beda dari kanopi)
                        if !leaf_on { continue; }
                        let tint = match sp {
                            SP_BAMBOO => Color::new(1.15, 1.5, 0.8, 1.0),
                            SP_TEAK => Color::new(1.7, 1.25, 0.55, 1.0),
                            SP_PINE => Color::new(0.6, 1.05, 0.7, 1.0),
                            SP_MANGO => Color::new(1.0, 1.45, 0.7, 1.0),
                            _ => Color::new(0.95, 1.4, 0.75, 1.0),
                        };
                        let cyc = (t * 0.11
                                   + (h % 89) as f32 / 89.0).fract();
                        let (lx, ly, lz) = leaf_fall(cyc, h, wind,
                            canopy_y(sp, h));
                        b.cross(tx as f32 + 0.5 + lx, ly,
                                ty as f32 + 0.5 + lz,
                                0.34, 0.34, TX_LEAF, tint);
                        n += 1;
                        // bambu bergoyang: daun ekstra saat gust
                        if sp == SP_BAMBOO && wind > 0.55 && h % 2 == 0 {
                            let bs = ((wind - 0.55) * 4.0)
                                .clamp(0.0, 1.0) * 0.3;
                            let c2 = (t * 0.17 + 0.4).fract();
                            let (lx, ly, lz) = leaf_fall(c2, h ^ 7, wind,
                                canopy_y(sp, h) + 1.5);
                            b.cross(tx as f32 + 0.5 + lx, ly,
                                    ty as f32 + 0.5 + lz,
                                    bs, bs, TX_LEAF, tint);
                            n += 1;
                        }
                    }
                    TK_WATER => {
                        // ombak permukaan (bukan partikel: tidak
                        // makan cap 420, gerbang hash membatasi
                        // quad): laut crest band menuju pantai,
                        // sungai chevron hanyut ke hilir, danau
                        // strip riak lambat. Deterministik hash+
                        // waktu, tanpa flicker platform.
                        let biome = w.biome_at(tx, ty) as u8;
                        if crate::pcg::is_sea(w.seed, tx, ty) {
                            if h % 2 == 0 {
                                let depth = w.water_dist(tx, ty);
                                let (off, strength) =
                                    sea_crest(t, ty, depth);
                                // crest patah-patah: segmen 2 tile
                                // nyala 1 tile jeda, ikut kolom
                                if tx.rem_euclid(3) < 2 {
                                    let cz = ty as f32 + off;
                                    let lift = -0.13 + strength * 0.06;
                                    // malam: kilau bulan perak-biru
                                    let storm_a = 1.0
                                        + rain_amt * 0.45;
                                    let tint = if night > 0.4 {
                                        Color::new(1.5, 1.7, 2.2,
                                            (0.40 + strength * 0.35)
                                            * storm_a)
                                    } else {
                                        Color::new(1.7, 2.0, 2.1,
                                            (0.42 + strength * 0.35)
                                            * storm_a)
                                    };
                                    b.quad([vec3(tx as f32, lift, cz),
                                            vec3(tx as f32 + 1.0, lift, cz),
                                            vec3(tx as f32 + 1.0, lift,
                                                 cz + 0.16 + strength * 0.10),
                                            vec3(tx as f32, lift,
                                                 cz + 0.16 + strength * 0.10)],
                                           TX_WALL_WHITE, tint);
                                }
                                // shore break: buih ekstra dangkal
                                if depth < 3 && h % 3 == 0 {
                                    let fz = ty as f32 + off * 0.5;
                                    b.quad([vec3(tx as f32, -0.11, fz),
                                            vec3(tx as f32 + 1.0, -0.11, fz),
                                            vec3(tx as f32 + 1.0, -0.11,
                                                 fz + 0.30),
                                            vec3(tx as f32, -0.11,
                                                 fz + 0.30)],
                                           TX_WALL_WHITE,
                                           Color::new(1.8, 2.0, 2.1, 0.55));
                                }
                            }
                        } else if biome == crate::pcg::BI_SUNGAI {
                            // chevron crest hanyut ke hilir +x
                            if h % 3 == 0 {
                                let cx = tx as f32 + river_crest(t, tx);
                                let cz = ty as f32 + 0.5;
                                for side in [-1.0f32, 1.0] {
                                    b.quad([
                                        vec3(cx, -0.13, cz),
                                        vec3(cx - 0.38, -0.13,
                                             cz + side * 0.34),
                                        vec3(cx - 0.48, -0.13,
                                             cz + side * 0.34),
                                        vec3(cx - 0.10, -0.13, cz)],
                                        TX_WALL_WHITE,
                                        Color::new(1.6, 1.95, 2.05, 0.70));
                                }
                                n += 1;
                            }
                            // buih tepi utara sungai (selatan
                            // sudah di bawah): arus menabrak bank
                            if natural_land(w.tile(tx, ty - 1)) {
                                let foam = ((t * 1.9 + tx as f32).sin()
                                    - 0.2).clamp(0.0, 0.8) / 0.8;
                                if foam > 0.02 {
                                    b.quad([vec3(tx as f32, -0.13,
                                                 ty as f32),
                                            vec3(tx as f32 + 1.0, -0.13,
                                                 ty as f32),
                                            vec3(tx as f32 + 1.0, -0.13,
                                                 ty as f32 + 0.16 * foam),
                                            vec3(tx as f32, -0.13,
                                                 ty as f32 + 0.16 * foam)],
                                           TX_WALL_WHITE,
                                           Color::new(1.6, 1.9, 2.0, 0.75));
                                }
                            }
                        } else if h % 7 == 0 {
                            // danau/kolam: strip riak lambat
                            let off = (t * 0.07
                                + (h % 41) as f32 / 41.0).fract();
                            let cz = ty as f32 + off;
                            b.quad([vec3(tx as f32 + 0.15, -0.14, cz),
                                    vec3(tx as f32 + 0.85, -0.14, cz),
                                    vec3(tx as f32 + 0.85, -0.14,
                                         cz + 0.10),
                                    vec3(tx as f32 + 0.15, -0.14,
                                         cz + 0.10)],
                                   TX_WATER,
                                   Color::new(1.5, 1.95, 2.2, 0.55));
                        }
                        // garis arus bergerak searah +x (sungai)
                        // + riak kolam; buih di tepi darat
                        if h % 3 == 0 {
                            let ph = water_phase(t, tx, ty);
                            let sx = tx as f32 + ph;
                            b.quad([vec3(sx, -0.13, ty as f32 + 0.72),
                                    vec3(sx + 0.55, -0.13, ty as f32 + 0.72),
                                    vec3(sx + 0.55, -0.13, ty as f32 + 0.5),
                                    vec3(sx, -0.13, ty as f32 + 0.5)],
                                   TX_WATER,
                                   Color::new(1.5, 2.0, 2.3, 0.85));
                            n += 1;
                        }
                        // buih tepi: lebar tumbuh/menyusut ikut
                        // sinus, bukan muncul-hilang berkedip di
                        // ambang (platform berubah-ubah)
                        let foam = ((t * 1.6 + tx as f32).sin() - 0.25)
                            .clamp(0.0, 0.75) / 0.75;
                        if natural_land(w.tile(tx, ty + 1))
                            && foam > 0.02 {
                            let fz = ty as f32 + 1.0 - 0.18 * foam;
                            b.quad([vec3(tx as f32, -0.14, ty as f32 + 1.0),
                                    vec3(tx as f32 + 1.0, -0.14, ty as f32 + 1.0),
                                    vec3(tx as f32 + 1.0, -0.14, fz),
                                    vec3(tx as f32, -0.14, fz)],
                                   TX_WALL_WHITE,
                                   Color::new(1.6, 1.9, 2.0, 0.8));
                            n += 1;
                        }
                        // kilau matahari bergerak di permukaan
                        if h % 5 == 1 {
                            let ph = water_phase(t * 1.7, tx, ty);
                            let sx = tx as f32 + ph * 0.7;
                            b.quad([vec3(sx, -0.12, ty as f32 + 0.35),
                                    vec3(sx + 0.3, -0.12, ty as f32 + 0.35),
                                    vec3(sx + 0.3, -0.12, ty as f32 + 0.22),
                                    vec3(sx, -0.12, ty as f32 + 0.22)],
                                   TX_WALL_WHITE,
                                   Color::new(2.0, 2.2, 2.3, 0.75));
                            n += 1;
                        }
                        // ikan melompat: nonhuman/ikan.rs
                        if h % 89 == 0 {
                            n += ikan::render_jump(b, t, tx, ty, h);
                        }
                        // capung: nonhuman/capung.rs
                        if h % 113 == 0 {
                            n += capung::render_hover(b, t, tx, ty, h);
                        }
                        // riak cincin kolam sesekali
                        if h % 61 == 0 {
                            let ph = (t * 0.4 + (h % 31) as f32 / 31.0)
                                .fract();
                            ring_cubes(b, vec2((tx as f32 + 0.5) * T,
                                               (ty as f32 + 0.5) * T),
                                       -0.13, 0.25 + ph * 1.1, 0.045,
                                       TX_WATER,
                                       Color::new(1.4, 1.9, 2.2,
                                                  1.0 - ph));
                            n += 8;
                        }
                    }
                    TK_ROCK => {
                        b.y_off = 0.0; // rh = ketinggian absolut
                        // air terjun: garis jatuh + buih kaki
                        let rh = rock_height(w, tx, ty);
                        if rh > 1.6 && w.tile(tx, ty + 1) == TK_WATER {
                            let ph = (t * 0.9 + tx as f32 * 0.37).fract();
                            let wy = w.water_y(tx, ty + 1);
                            let y0 = wy + (rh - wy) * (1.0 - ph);
                            b.quad([vec3(tx as f32 + 0.15, y0, ty as f32 + 1.02),
                                    vec3(tx as f32 + 0.85, y0, ty as f32 + 1.02),
                                    vec3(tx as f32 + 0.85, y0 + 0.7, ty as f32 + 1.02),
                                    vec3(tx as f32 + 0.15, y0 + 0.7, ty as f32 + 1.02)],
                                   TX_FALLS,
                                   Color::new(1.5, 1.9, 2.2, 0.9));
                            for k in 0..2 {
                                let cyc = (t * 1.3 + k as f32 * 0.5).fract();
                                let fx2 = tx as f32 + 0.25 + k as f32 * 0.5
                                    + (t * 3.0 + k as f32 * 2.0).sin() * 0.10;
                                let msz = 0.42 + cyc * 0.34;
                                b.cross(fx2, wy + 0.02 + cyc * 0.38,
                                        ty as f32 + 1.24 + cyc * 0.18,
                                        msz, msz * 0.8, TX_SMOKE,
                                        Color::new(1.45, 1.85, 2.15,
                                                   0.82 - cyc * 0.28));
                                b.cross(fx2, wy + 0.10 + cyc * 0.22,
                                        ty as f32 + 1.20, 0.18, 0.18, TX_EMBER,
                                        Color::new(1.5, 2.0, 2.4, 0.92));
                            }
                            n += 3;
                        }
                        // kerikil runtuh sesekali di tebing
                        if rh > 4.0 && h % 47 == 0 {
                            let cyc = (t * 0.5 + (h % 23) as f32 / 23.0)
                                .fract();
                            cube_at(b, vec3(tx as f32 + 0.5,
                                            rh * (1.0 - cyc) + 0.1,
                                            ty as f32 + 1.1),
                                    0.09, TX_ROCK,
                                    Color::new(1.0, 0.95, 0.9, 1.0));
                            n += 1;
                        }
                    }
                    TK_HOUSE => {
                        // FX fasad hanya tile tepi selatan rumah:
                        // per-tile footprint lama menggandakan
                        // asap/jemuran/jendela di dalam bangunan
                        let south_edge =
                            w.tile(tx, ty + 1) != TK_HOUSE;
                        if south_edge && night > 0.08 && h % 3 == 0 {
                            glow_quad(b, tx as f32 + 0.5, 0.04,
                                      ty as f32 + 1.3, 1.7,
                                      Color::new(1.55, 0.95, 0.38,
                                                 0.10 + night * 0.36));
                            // halo jendela dari data bangunan
                            // di bawah (posisi jendela nyata),
                            // bukan tile ini (anti dobel)
                            b.quad([vec3(tx as f32 + 0.28, 1.05, ty as f32 + 1.03),
                                    vec3(tx as f32 + 0.72, 1.05, ty as f32 + 1.03),
                                    vec3(tx as f32 + 0.72, 1.6, ty as f32 + 1.03),
                                    vec3(tx as f32 + 0.28, 1.6, ty as f32 + 1.03)],
                                   TX_EMBER,
                                   Color::new(2.3, 1.6, 0.7, 0.95));
                            n += 2;
                        }
                        // asap dapur 1 dari 6 rumah + jemuran
                        // di dinding selatan 1 dari 4
                        if south_edge && h % 6 == 0
                            && tx.rem_euclid(7) == 0 {
                            smoke_fx(b, tx as f32 + 0.5, 4.6,
                                     ty as f32 + 0.5, t, h, wind,
                                     &mut n, env_cap);
                        }
                        if south_edge && h % 4 == 1 {
                            let sway = (t * 2.2 + tx as f32).sin()
                                * 0.08 * (0.4 + wind);
                            b.quad([vec3(tx as f32 + 0.1, 1.55, ty as f32 + 1.04),
                                    vec3(tx as f32 + 0.9, 1.55, ty as f32 + 1.04),
                                    vec3(tx as f32 + 0.9 + sway, 2.15, ty as f32 + 1.04),
                                    vec3(tx as f32 + 0.1 + sway, 2.15, ty as f32 + 1.04)],
                                   TX_LAUNDRY, WHITE);
                            n += 1;
                        }
                    }
                    TK_WELL => {
                        // ember sumur naik-turun pelan
                        let bob = (t * 0.8 + tx as f32).sin() * 0.12;
                        cube_at(b, vec3(tx as f32 + 0.5, 0.95 + bob,
                                        ty as f32 + 0.5),
                                0.26, TX_WOOD,
                                Color::new(1.1, 0.9, 0.7, 1.0));
                        n += 1;
                    }
                    TK_PLAZA | TK_ROAD | TK_PATH => {
                        // lampu jalan: pijar + api tepat di tiang
                        // lamp_pos yang sama dengan prop chunk
                        if let Some((lx, lz)) = lamp_pos(w, tx, ty) {
                            glow_quad(b, lx + 0.07, 0.05,
                                      lz + 0.07,
                                      1.6 + night * 2.3,
                                      Color::new(1.55, 0.98, 0.40,
                                          0.07 + night * 0.38));
                            n += 1;
                            halo_push(&mut halos, &mut n_halo,
                                focus, HaloSrc {
                                pos: vec3(lx + 0.07,
                                    b.y_off + 4.80, lz + 0.07),
                                radius: 1.25, col: HALO_WARM,
                                k: night_k,
                                phase: (h % 628) as f32 / 100.0,
                                d2: 0.0 });
                            if night > 0.08 {
                                flame_fx(b, lx + 0.07,
                                         4.55, lz + 0.07,
                                         0.55, t, h, night, wind,
                                         &mut n, env_cap);
                            }
                        }
                    }
                    TK_GRASS | TK_FIELD => {
                        // Rumput membengkok di tempat: akar
                        // tetap di tile, ujung menekuk menjauh
                        // aktor terdekat + spring osilasi,
                        // kembali tegak saat aktor menjauh.
                        // Cap sama semua preset (Rendah).
                        if h % 4 == 0 && n_grass < GRASS_CAP
                            && (tx - fx).abs() < 14
                            && (ty - fz).abs() < 14 {
                            n_grass += 1;
                            let (gx, gz) = (tx as f32 + 0.5,
                                            ty as f32 + 0.5);
                            let sway = wind * 0.16
                                + (t * 2.6 + tx as f32 * 0.7
                                   + ty as f32).sin()
                                  * 0.05 * (0.5 + wind);
                            let (mut bx2, mut bz2) = (sway, 0.0);
                            let mut best = 1.45f32;
                            for &(ax, az) in &actors[..n_actors] {
                                let (dx, dz) = (gx - ax, gz - az);
                                let d2a = dx * dx + dz * dz;
                                if d2a < best * best && d2a > 0.0004 {
                                    let d = d2a.sqrt();
                                    best = d;
                                    let k = (1.0 - d / 1.45)
                                        * (0.42 + 0.10
                                            * (t * 9.0 - d * 5.0).sin());
                                    bx2 = sway + dx / d * k;
                                    bz2 = dz / d * k;
                                }
                            }
                            // kecil + terang: cluster pixel
                            // terbaca, bukan blob silang
                            // raksasa foreground; akar tetap
                            b.cross_bend(gx, 0.0, gz,
                                    0.48, 0.32, TX_TUFT,
                                    Color::new(1.12, 1.32, 0.92, 1.0),
                                    (bx2 * 0.55, bz2 * 0.55));
                            n += 1;
                        }
                        // bunga mengangguk angin
                        if h % 13 == 0 {
                            let bob = (t * 3.1 + h as f32).sin() * 0.06
                                * (0.4 + wind);
                            b.flag = 8.0; b.scatter_a = plant_hash(h);
                            b.cross_bend(tx as f32 + 0.5, 0.0,
                                    ty as f32 + 0.5, 0.5, 0.55,
                                    TX_FLOWER, WHITE, (bob, 0.0));
                            b.flag = 1.0;
                            n += 1;
                        }
                        // kupu-kupu: nonhuman/kupu_kupu.rs
                        if night < 0.3 && rain_amt < 0.25 && h % 67 == 0 {
                            n += kupu_kupu::render_day(b, t, tx, ty, h, rain_amt);
                        }
                        // serbuk sari bercahaya siang / kunang berdenyut senja-malam
                        if h % 29 == 0 {
                            let ph = t * 0.7 + (h % 41) as f32;
                            let px = tx as f32 + 0.5 + ph.sin() * 0.85
                                + wind * 0.6;
                            let pz = ty as f32 + 0.5 + (ph * 0.6).cos() * 0.45;
                            let py = 0.65 + (ph * 1.7).cos().abs() * 0.95;
                            if night > 0.25 {
                                kunang_kunang::render_glow(b, ph, px, py, pz);
                            } else {
                                let sz = 0.14 * (1.0 - rain_amt * 0.75);
                                if sz > 0.03 {
                                    b.cross(px, py - sz * 0.5, pz, sz, sz,
                                            TX_EMBER,
                                            Color::new(2.05, 1.85, 1.15, 0.70));
                                }
                            }
                            n += 1;
                        }
                        // aliran daun saat angin cuaca kuat;
                        // ukuran tumbuh dari ambang gerbang
                        // (fase cyc tidak berubah = tak teleport)
                        if wind > 0.68 && h % 37 == 0 {
                            let cyc = (t * 0.45 + (h % 17) as f32 / 17.0)
                                .fract();
                            let ls = 0.3 * ((wind - 0.68) / 0.22)
                                .clamp(0.0, 1.0)
                                * (cyc.min(1.0 - cyc) / 0.15)
                                    .clamp(0.0, 1.0);
                            b.cross(tx as f32 + cyc * 6.0,
                                    0.35 + cyc * 0.8,
                                    ty as f32 + 0.5 + (cyc * 6.0).sin() * 0.3,
                                    ls, ls, TX_LEAF,
                                    Color::new(1.1, 1.5, 0.8, 0.9));
                            n += 1;
                        }
                    }
                    _ => {}
                }
            }
        }
    });
    // pool cahaya pemain + pendamping + lentera perahu: malam
    // gelap tapi lingkaran main terbaca (level-design: cahaya
    // memandu, bukan dinding gelap); denyut halus ikut waktu
    if night > 0.03 {
        b.y_off = 0.0;
        let pulse = 1.0 + (t * 2.3).sin() * 0.05;
        for f in 0..2 {
            let hp = g.player.hero_pos[f];
            let r = if f == g.player.leader {
                if g.progress.tool_equipped == 3 { 6.5 } else { 3.4 }
            } else { 2.5 };
            glow_quad(b, hp.x / T, ground_y(hp) + 0.06, hp.y / T,
                      r * pulse * (0.55 + night * 0.45),
                      Color::new(1.55, 1.05, 0.50, night * 0.30));
            // lentera pendamping (point light-nya ada):
            // halo kecil di badan pendamping malam hari
            if f != g.player.leader {
                halo_push(&mut halos, &mut n_halo, focus,
                    HaloSrc { pos: vec3(hp.x / T,
                        ground_y(hp) + 1.25, hp.y / T),
                        radius: 0.70, col: HALO_WARM,
                        k: night_k * 0.8, phase: 1.7,
                        d2: 0.0 });
            }
        }
        if g.world.boat.aboard {
            let bp = g.world.boat.pos;
            glow_quad(b, bp.x / T, 0.10, bp.y / T, 4.2 * pulse,
                      Color::new(1.55, 1.05, 0.45, night * 0.34));
            let bd2 = g.world.boat.dir.normalize_or_zero();
            halo_push(&mut halos, &mut n_halo, focus,
                HaloSrc { pos: vec3(bp.x / T + bd2.x * 1.62,
                    1.18, bp.y / T + bd2.y * 1.62),
                    radius: 0.85, col: HALO_WARM,
                    k: night_k, phase: 2.9, d2: 0.0 });
        }
    }
    // obor di tangan pemimpin: api kecil selalu terlihat
    // saat terpasang (siang pun), pool besar di atas malam
    if g.progress.tool_equipped == 3 {
        let hp = g.player.hero_pos[g.player.leader];
        let dir = g.player.hero_dir[g.player.leader];
        b.y_off = 0.0;
        flame_fx(b, hp.x / T + dir.x * 0.35,
                 ground_y(hp) + 1.05, hp.y / T + dir.y * 0.35,
                 0.55, t, 77, night.max(0.35), wind,
                 &mut n, env_cap);
        halo_push(&mut halos, &mut n_halo, focus, HaloSrc {
            pos: vec3(hp.x / T + dir.x * 0.35,
                      ground_y(hp) + 1.30,
                      hp.y / T + dir.y * 0.35),
            radius: 0.85, col: HALO_WARM,
            k: night_k.max(0.45), phase: 0.77, d2: 0.0 });
    }
    // ---- POI desa/kota: api unggun pasar/pelataran,
    // spanduk berkibar, asap warung, air mancur pelataran ----
    for poi in &g.world.pois {
        b.y_off = ground_y_tile(poi.tile.0, poi.tile.1);
        let (px, py) = (poi.tile.0 as f32 + 0.5, poi.tile.1 as f32 + 0.5);
        let d2 = (px - focus.x).powi(2) + (py - focus.z).powi(2);
        if d2 > 42.0 * 42.0 || n >= env_cap { continue; }
        match poi.kind {
            POI_MARKET | POI_PLAZA => {
                // api unggun: kayu silang + api + bara
                b.cube(px - 0.45, 0.0, py - 0.12, px + 0.45, 0.18,
                       py + 0.12, TX_WOOD, Color::new(0.7, 0.55, 0.4, 1.0));
                b.cube(px - 0.12, 0.0, py - 0.45, px + 0.12, 0.18,
                       py + 0.45, TX_WOOD, Color::new(0.6, 0.48, 0.36, 1.0));
                flame_fx(b, px, 0.15, py, 1.0, t,
                         hash2(poi.tile.0, poi.tile.1), night,
                         wind, &mut n, env_cap);
                halo_push(&mut halos, &mut n_halo, focus,
                    HaloSrc { pos: vec3(px, b.y_off + 0.62, py),
                        radius: 1.45, col: HALO_WARM,
                        k: night_k.max(0.35),
                        phase: (hash2(poi.tile.0, poi.tile.1)
                            % 628) as f32 / 100.0, d2: 0.0 });
                // spanduk pasar di dua tiang, berkibar angin
                for side in [-1.0f32, 1.0] {
                    let bx = px + side * MARKET_BANNER_OFF;
                    let bz = py + MARKET_BANNER_Z;
                    b.cube(bx - 0.05, 0.0, bz - 0.05, bx + 0.05,
                           MARKET_BANNER_TOP, bz + 0.05,
                           TX_WOOD, WHITE);
                    let wave = (t * 3.4 + side).sin() * 0.16
                        * (0.35 + wind);
                    b.quad([vec3(bx, MARKET_BANNER_BAND.0, bz),
                            vec3(bx + side * MARKET_BANNER_LEN,
                                 MARKET_BANNER_BAND.0 + wave, bz),
                            vec3(bx + side * MARKET_BANNER_LEN,
                                 MARKET_BANNER_BAND.1 + wave, bz),
                            vec3(bx, MARKET_BANNER_BAND.1, bz)],
                           TX_BANNER, WHITE);
                    n += 1;
                }
            }
            POI_SHOP => {
                // asap dapur warung + api tungku kecil
                smoke_fx(b, px, 3.4, py, t,
                         hash2(poi.tile.0, poi.tile.1), wind,
                         &mut n, env_cap);
                flame_fx(b, px + 0.9, 0.35, py + 0.9, 0.6, t,
                         hash2(poi.tile.1, poi.tile.0), night,
                         wind, &mut n, env_cap);
                halo_push(&mut halos, &mut n_halo, focus,
                    HaloSrc { pos: vec3(px + 0.9,
                        b.y_off + 0.68, py + 0.9),
                        radius: 0.85, col: HALO_WARM,
                        k: night_k.max(0.30), phase: 3.1,
                        d2: 0.0 });
            }
            POI_MOSQUE => {
                // lentera halaman masjid malam
                if night > 0.15 {
                    for side in [-1.0f32, 1.0] {
                        flame_fx(b, px + side * 2.2, 1.7, py + 1.6,
                                 0.7, t, hash2(poi.tile.0, side as i32),
                                 night, wind, &mut n, env_cap);
                        halo_push(&mut halos, &mut n_halo,
                            focus, HaloSrc {
                            pos: vec3(px + side * 2.2,
                                b.y_off + 2.02, py + 1.6),
                            radius: 1.0, col: HALO_WARM,
                            k: night_k,
                            phase: if side < 0.0 { 1.3 }
                                   else { 4.1 },
                            d2: 0.0 });
                    }
                }
            }
            _ => {}
        }
    }
    // air mancur pelataran kampus (POI plaza hub): pancuran
    // piksel + riak, hanya bila tile plaza (tidak blokir jalan:
    // visual di titik POI, logika gerak tidak berubah)
    if let Some(poi) = g.world.pois.iter()
        .find(|p| p.kind == POI_PLAZA && p.node == 0) {
        b.y_off = ground_y_tile(poi.tile.0, poi.tile.1);
        let (px, py) = (poi.tile.0 as f32 + 3.5, poi.tile.1 as f32 + 0.5);
        if (px - focus.x).abs() < 42.0 && (py - focus.z).abs() < 42.0
            && n < env_cap {
            b.cube(px - 1.5, 0.0, py - 1.5, px + 1.5, 0.55, py + 1.5,
                   TX_STONE, WHITE);
            b.quad([vec3(px - 1.3, 0.57, py + 1.3),
                    vec3(px + 1.3, 0.57, py + 1.3),
                    vec3(px + 1.3, 0.57, py - 1.3),
                    vec3(px - 1.3, 0.57, py - 1.3)], TX_WATER,
                   Color::new(1.2, 1.7, 2.1, 1.0));
            for k in 0..6 {
                let cyc = (t * 0.85 + k as f32 / 6.0).fract();
                let a = k as f32 * 1.047;
                let r = cyc * 0.9;
                cube_at(b, vec3(px + a.cos() * r,
                                0.6 + (cyc * 3.14).sin() * 1.0,
                                py + a.sin() * r),
                        0.07, TX_WATER,
                        Color::new(1.5, 2.0, 2.4, 0.95));
                n += 1;
            }
            let ph = (t * 0.5).fract();
            ring_cubes(b, vec2(px * T, py * T), 0.5, 0.3 + ph * 0.4,
                       0.04, TX_WATER,
                       Color::new(1.4, 1.9, 2.2, 1.0 - ph));
            n += 8;
        }
    }
    // ---- tanah: debu lari/dash di tanah & rumput, retak
    // tanah hantaman brute, percik listrik parry ----
    let leader = g.player.leader;
    let lp = g.player.hero_pos[leader];
    b.y_off = ground_y(lp);
    let speed = g.player.vel.length();
    if (speed > 70.0 || g.guard.dash_t > 0.0)
        && n < env_cap {
        let tile = with_world(|w| w.tile((lp.x / T) as i32,
                                         (lp.y / T) as i32));
        if matches!(tile, TK_PATH | TK_GRASS | TK_FIELD) {
            for k in 0..4 {
                let cyc = (t * 2.6 + k as f32 * 0.25).fract();
                let back = g.player.hero_dir[leader] * -1.0;
                let pw = (0.24 + cyc * 0.34) * (1.0 - cyc * 0.45);
                b.cross(lp.x / T + back.x * cyc * 0.95
                            + (k as f32 - 1.5) * 0.14,
                        0.06 + cyc * 0.32,
                        lp.y / T + back.y * cyc * 0.95,
                        pw, pw * 0.75, TX_SMOKE,
                        Color::new(1.22, 1.05, 0.85,
                                   0.55 + 0.30 * (1.0 - cyc)));
                n += 1;
            }
        }
    }
    // retak tanah + kepulan debu: monster berat baru mendarat
    let w = &g.entities.world;
    for (e, ai, p) in join2(&w.ai, &w.pos) {
        if n >= env_cap { break; }
        if monster_spec(w.monster.get_or_default(e).kind).heavy
            && ai.state == SlimeState::Recover {
            b.y_off = ground_y(p.0);
            let (ex, ez) = (p.0.x / T, p.0.y / T);
            for k in 0..6 {
                let a = k as f32 * 1.047 + 0.4;
                streak_beam(b, vec3(ex, 0.05, ez),
                            vec3(ex + a.cos() * 1.5, 0.05,
                                 ez + a.sin() * 1.5),
                            0.075, 0.025, TX_WORN,
                            Color::new(0.55, 0.45, 0.35, 1.0));
                n += 1;
            }
            for k in 0..4 {
                let cyc = (t * 1.8 + k as f32 * 0.25).fract();
                let dw = (0.28 + cyc * 0.36) * (1.0 - cyc * 0.4);
                b.cross(ex + (k as f32 - 1.5) * 0.42,
                        0.12 + cyc * 0.45, ez + 0.3,
                        dw, dw * 0.8, TX_SMOKE,
                        Color::new(1.15, 0.98, 0.78,
                                   0.55 + 0.30 * (1.0 - cyc)));
                n += 1;
            }
        }
    }
    // listrik parry sukses: busur kilat zig-zag + bintang percik mengorbit
    b.y_off = ground_y(lp);
    if g.guard.parry_fx_t > 0.0 && n < env_cap {
        let cx = lp.x / T;
        let cz = lp.y / T;
        for k in 0..5 {
            let a = t * 17.0 + k as f32 * 1.256;
            let r = 0.58 + (k % 2) as f32 * 0.32;
            let p1 = vec3(cx + a.cos() * r,
                          1.15 + (a * 2.0).sin() * 0.35,
                          cz + a.sin() * r);
            let mid = vec3(cx + (a + 0.25).cos() * r * 0.55,
                           1.12 + (a * 1.3).cos() * 0.18,
                           cz + (a + 0.25).sin() * r * 0.55);
            streak_beam(b, vec3(cx, 1.05, cz), mid, 0.035, 0.028,
                        TX_BLADE, Color::new(1.45, 2.0, 2.55, 1.0));
            streak_beam(b, mid, p1, 0.028, 0.014,
                        TX_BLADE, Color::new(1.9, 2.35, 2.65, 1.0));
            b.cross(p1.x, p1.y - 0.11, p1.z, 0.22, 0.22, TX_EMBER,
                    Color::new(2.0, 2.35, 2.6, 1.0));
            n += 1;
        }
    }
    // burung melintas: nonhuman/burung.rs
    b.y_off = focus.y;
    if n < env_cap { n += burung::render_flock(b, t, focus); }
    // ---- halo jendela/lentera bangunan + titik minat:
    // posisi sama persis building()/chunk (jendela selatan/
    // utara/samping, lentera teras/pintu/halaman, api kemah,
    // lentera kuil/Ponggo, mercusuar), kandidat saja;
    // cap terdekat diputuskan halo_emit di bawah.
    if night_k > 0.003 {
        with_world(|w| {
            for bd in &w.buildings_near(focus.x as i32,focus.z as i32,96) {
                let (x0, z0) = (bd.x as f32, bd.y as f32);
                let (x1, z1) = (x0 + bd.w as f32,
                                z0 + bd.h as f32);
                let (bcx, bcz) = ((x0 + x1) / 2.0,
                                  (z0 + z1) / 2.0);
                if (bcx - focus.x).abs() > 40.0
                    || (bcz - focus.z).abs() > 40.0 {
                    continue;
                }
                let gy = w.height_at(bd.x + bd.w / 2,
                                     bd.y + bd.h / 2);
                let gudang = bd.kind == TK_HOUSE
                    && bd.variant >= 10;
                if !gudang {
                    let wh = bd.wall_h;
                    let rows: &[f32] = if wh > 5.0 {
                        &[0.78, 0.38] } else { &[0.66] };
                    let cols = ((bd.w as f32 / 2.0).round()
                        as i32).max(2);
                    for &rf in rows {
                        for c in 0..cols {
                            let wx = x0 + 0.55 + c as f32
                                * (bd.w as f32 - 1.1)
                                / (cols - 1).max(1) as f32;
                            if (wx - bcx).abs() < 1.45 {
                                // koridor pintu: selatan
                                // kosong, utara tetap ada
                                halo_push(&mut halos,
                                    &mut n_halo, focus,
                                    HaloSrc { pos: vec3(wx,
                                        gy + wh * rf,
                                        z0 - 0.10),
                                        radius: 0.95,
                                        col: HALO_WINDOW,
                                        k: night_k,
                                        phase: -1.0, d2: 0.0 });
                                continue;
                            }
                            for zz in [z1 + 0.10, z0 - 0.10] {
                                halo_push(&mut halos,
                                    &mut n_halo, focus,
                                    HaloSrc { pos: vec3(wx,
                                        gy + wh * rf, zz),
                                        radius: 0.95,
                                        col: HALO_WINDOW,
                                        k: night_k,
                                        phase: -1.0, d2: 0.0 });
                            }
                        }
                    }
                    if bd.kind == TK_HOUSE {
                        // jendela samping timur/barat
                        for sx in [x1 + 0.10, x0 - 0.10] {
                            halo_push(&mut halos,
                                &mut n_halo, focus, HaloSrc {
                                pos: vec3(sx,
                                    gy + wh * 0.42 + 0.52, bcz),
                                radius: 0.85,
                                col: HALO_WINDOW, k: night_k,
                                phase: -1.0, d2: 0.0 });
                        }
                        // lentera teras + samping pintu
                        if house_porch_half(bd).is_some() {
                            halo_push(&mut halos,
                                &mut n_halo, focus, HaloSrc {
                                pos: vec3(bcx, gy + 2.18,
                                          z1 + 0.92),
                                radius: 0.95, col: HALO_WARM,
                                k: night_k, phase: 0.9,
                                d2: 0.0 });
                        }
                        halo_push(&mut halos, &mut n_halo,
                            focus, HaloSrc {
                            pos: vec3(bcx + 1.16, gy + 1.87,
                                      z1 + 0.20),
                            radius: 0.80, col: HALO_WARM,
                            k: night_k, phase: 2.2, d2: 0.0 });
                        // lampu halaman (prop h%4==3 sama
                        // building(): lamp di x1-0,35,z1+0,4)
                        if hash2(bd.x * 3 + 7, bd.y * 5 + 11)
                            % 4 == 3 {
                            halo_push(&mut halos,
                                &mut n_halo, focus, HaloSrc {
                                pos: vec3(x1 - 0.28,
                                    gy + 2.80, z1 + 0.47),
                                radius: 1.15, col: HALO_WARM,
                                k: night_k, phase: 5.0,
                                d2: 0.0 });
                        }
                    }
                }
            }
            for &(ix, iy, kind) in &w.interest {
                let (x, z) = (ix as f32 + 0.5,
                              iy as f32 + 0.5);
                if (x - focus.x).abs() > 42.0
                    || (z - focus.z).abs() > 42.0 {
                    continue;
                }
                let gy = w.height_at(ix, iy);
                match kind {
                    IP_KEMAH => halo_push(&mut halos,
                        &mut n_halo, focus, HaloSrc {
                        pos: vec3(x, gy + 0.55, z + 0.72),
                        radius: 1.05, col: HALO_WARM,
                        k: night_k.max(0.35), phase: 1.1,
                        d2: 0.0 }),
                    IP_KUIL => halo_push(&mut halos,
                        &mut n_halo, focus, HaloSrc {
                        pos: vec3(x, gy + 0.90, z + 1.02),
                        radius: 0.95, col: HALO_WARM,
                        k: night_k, phase: 2.6, d2: 0.0 }),
                    IP_PONGGO => {
                        for dx in [-1.6f32, 1.6] {
                            halo_push(&mut halos,
                                &mut n_halo, focus, HaloSrc {
                                pos: vec3(x + dx, gy + 0.90,
                                          z + 1.02),
                                radius: 0.95,
                                col: [0.85, 0.45, 1.25],
                                k: night_k, phase: 3.8,
                                d2: 0.0 });
                        }
                    }
                    _ => {}
                }
            }
            let (lx, lz) = lighthouse_pos(w);
            halo_push(&mut halos, &mut n_halo, focus,
                HaloSrc { pos: vec3(lx as f32, 8.15,
                    lz as f32), radius: 1.60,
                    col: HALO_WARM, k: night_k,
                    phase: -1.0, d2: 0.0 });
        });
    }
    // emit halo terdekat saja (cap per Cahaya x Grafis);
    // builder terpisah -> draw additive sesudah entitas,
    // sebelum overlay malam/label/HUD (HUD tidak ikut glow)
    {
        let (cap, r_scale, i_scale) = halo_preset(
            g.settings.gfx.cahaya, g.settings.gfx.grafis);
        let (_, pitch, _) = cam_effective(
            g.player.cam_yaw_s, g.player.cam_pitch_s, false);
        let (right, up) = halo_axes(g.player.cam_yaw_s, pitch);
        halo_emit(hb, &mut halos[..n_halo], cap, r_scale,
                  i_scale, right, up, t);
    }
    b.y_off = 0.0;
    debug_assert!(n <= env_cap + 16
        && n_splash <= SPLASH_CAP
        && n_canopy <= CANOPY_OVERLAY_CAP);
}

// perahu nelayan pemain v2 (Codixel art-preview/perahu-v2.png,
// 3 ronde iterasi): jukung cadik ganda -- lambung teal dicat
// berplank + lis krem + garis merah, haluan melengkung naik
// berujung emas, layar lateen krem berjahitan + pita merah +
// tambalan, cadik bambu beruas berikatan merah, papan nama
// buritan, lentera haluan, keranjang ikan, gulungan tali,
// dayung. Bob + miring cadik + pitch kecepatan; busa V +
// busa haluan. Digambar sebelum hero supaya hero duduk di atas.
