// Renderer 3D (Opsi A, arahan user: "seperti Minecraft tapi
// versi RPG yang lebih banyak pixel"): dunia voxel/blocky dari
// grid PCG + heightfield elevasi nyata, tekstur atlas pixel
// (nearest, texel chunky), karakter voxel 3D kotak pixel.
// Logika game 2D di bidang tanah + slope; modul ini menggambar.
// Kamera orbit bebas (yaw 360, pitch terbatas) rendah ~39 derajat:
// dulu 55 derajat terasa terlalu tinggi/top-down)
// (camera-systems: smoothing eksponensial sudah di player.cam,
// look-ahead + clamp di update; di sini fokus dibaca apa adanya).
// Chunk 32x32 m dibangun sekali lalu di-cache (performance:
// budget frame, ukur, bottleneck terbesar = draw call/fill-rate;
// satu atlas + fog + cache/build chunk 7x7, gambarnya
// di-cull frustum/fog (chunk_visible) tiap frame).
use crate::*;
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, SyncSender, TryRecvError};
use std::sync::Arc;

pub(crate) const CHUNK: i32 = 32; // meter per sisi chunk
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) const FOG_NEAR: f32 = 30.0;
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) const FOG_FAR: f32 = 68.0;
// Kapasitas batch builder mesh: cap lama 10000 vertex /
// 5000 indeks MEMOTONG
// mesh chunk (~6700 vertex / ~10000 indeks) di tengah jalan --
// separuh selatan tiap chunk tidak digambar dan langit terlihat
// sebagai pita biru melintang (bug screenshot seed 91888241).
// Batas vertex < 65536 supaya offset indeks u16 batch gabungan
// tidak wrap; indeks cukup untuk rasio quad 6 indeks/4 vertex.
pub(crate) const BATCH_VERT_CAP: usize = 60_000;
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) const BATCH_INDEX_CAP: usize = 100_000;
// kamera sebelum: H21/BACK14,5/FOV48 = pitch 55,4 derajat,
// jarak 25,5 m. Sesudah: H13,8/BACK16,8/FOV43 = pitch 39,4
// derajat, jarak 21,7 m: karakter/bangunan ~1,25x lebih besar
// di layar, horizon/langit + siluet gunung terlihat.
// tinggi/mundur kamera lama = acuan pitch/jarak bawaan orbit
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) const CAM_H: f32 = 13.8;
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) const CAM_BACK: f32 = 16.8;
pub(crate) const CAM_FOVY: f32 = 43.0;
// Orbit kamera (camera-systems: yaw/pitch di pivot, spring-arm
// pull-in, smoothing eksponensial bebas frame-rate). Yaw 0 =
// kamera di selatan fokus menatap utara (tampilan lama persis:
// pitch atan(13,8/16,8)=39,4 derajat, jarak 21,74 m).
// Pilihan agent: pitch luar 22..62 derajat (di bawah 22 tanah
// horizon menelan layar, di atas 62 jadi top-down), interior
// yaw +-70 derajat + pitch 30..58 + jarak 10,93 m (kamera lama
// vec3(0,7,8,4)) supaya cutaway ruangan tetap terbaca.
pub(crate) const CAM_DIST: f32 = 21.7412;
pub(crate) const CAM_PITCH_DEFAULT: f32 = 0.6877; // 39,4 derajat
pub(crate) const CAM_PITCH_MIN: f32 = 0.3840; // 22 derajat
pub(crate) const CAM_PITCH_MAX: f32 = 1.0821; // 62 derajat
pub(crate) const CAM_INT_DIST: f32 = 10.9343;
pub(crate) const CAM_INT_YAW_MAX: f32 = 1.2217; // 70 derajat
pub(crate) const CAM_INT_PITCH_MIN: f32 = 0.5236; // 30 derajat
pub(crate) const CAM_INT_PITCH_MAX: f32 = 1.0123; // 58 derajat
// lantai pull-in luar 9,0 m (screenshot 2026-12-15: 3,4 m
// hero memenuhi layar; ayunan zoom 3,4<->21,7 m). Di 9 m
// hero ~25% tinggi layar, di jarak penuh ~11%: pita ukuran
// hero terbatas. Penghalang lebih dekat diatasi pitch
// terangkat + lift terbatas, bukan mendekat lagi.
pub(crate) const CAM_Z_NEAR: f32 = 0.5;
pub(crate) const CAM_MIN_DIST: f32 = 9.0;
pub(crate) const CAM_INT_MIN_DIST: f32 = 0.55;
// TPS soulslike bawaan (angka agent): mode 0 kanan, 1 kiri,
// 2 Orbit Lama (fallback persis perilaku lama). Di belakang
// karakter, jarak 6,0 m luar / 3,2 m interior, FOV 58,
// pitch -20..55 bawaan 12 derajat, fokus dada 1,5 m, bahu
// halus 0,45 m, orbit bebas + lock-on, pull-in min 0,55 m
// luar+interior (lantai di atas z_near 0,5: penghalang
// 0,9 m memotong kamera ke 0,55, bukan berhenti 1,1 m di
// dalam penghalang; hero memudar saat sedekat itu).
pub(crate) const CAM_MODE_TPS_R: u8 = 0;
pub(crate) const CAM_MODE_TPS_L: u8 = 1;
pub(crate) const CAM_MODE_ORBIT: u8 = 2;
pub(crate) const TPS_DIST: f32 = 6.0;
pub(crate) const TPS_INT_DIST: f32 = 3.2;
pub(crate) const TPS_MIN_DIST: f32 = 0.55;
pub(crate) const TPS_INT_MIN_DIST: f32 = 0.55;
pub(crate) const TPS_FOVY: f32 = 58.0;
pub(crate) const TPS_PITCH_DEFAULT: f32 = 0.2094; // 12 derajat
pub(crate) const TPS_PITCH_MIN: f32 = -0.3491; // -20 derajat
pub(crate) const TPS_PITCH_MAX: f32 = 0.9599; // 55 derajat
pub(crate) const TPS_FOCUS_H: f32 = 1.5;
pub(crate) const TPS_SHOULDER: f32 = 0.45;
// kerucut assist auto-aim TPS dari crosshair: dot >= 0,5
// (60 derajat), bukan kerucut lebar orbit -0,5 (pilihan agent)
pub(crate) const TPS_AIM_DOT: f32 = 0.5;
pub(crate) fn cam_mode_clamp(mode: u8) -> u8 { mode.min(2) }
pub(crate) fn cam_mode_next(mode: u8) -> u8 {
    (cam_mode_clamp(mode) + 1) % 3
}
pub(crate) fn cam_mode_name(mode: u8) -> &'static str {
    match cam_mode_clamp(mode) {
        CAM_MODE_TPS_R => "TPS Kanan",
        CAM_MODE_TPS_L => "TPS Kiri",
        _ => "Orbit Lama",
    }
}
pub(crate) fn cam_is_tps(mode: u8) -> bool {
    cam_mode_clamp(mode) != CAM_MODE_ORBIT
}
// tanda bahu: kanan = kamera di kanan hero (hero kiri layar)
pub(crate) fn cam_shoulder_sign(mode: u8) -> f32 {
    match cam_mode_clamp(mode) {
        CAM_MODE_TPS_R => 1.0,
        CAM_MODE_TPS_L => -1.0,
        _ => 0.0,
    }
}
pub(crate) fn cam_pitch_default(mode: u8) -> f32 {
    if cam_is_tps(mode) { TPS_PITCH_DEFAULT }
    else { CAM_PITCH_DEFAULT }
}
pub(crate) fn cam_fovy(mode: u8) -> f32 {
    if cam_is_tps(mode) { TPS_FOVY } else { CAM_FOVY }
}
// FOV frame ini + kick pedang cinematic (maks 3 derajat,
// kembali 0): label/cull/kamera memakai nilai yang sama.
pub(crate) fn cam_fovy_kick(g: &Game) -> f32 {
    cam_fovy(g.settings.cam_mode) + sword_fov_offset(
        g.combat.fov_kick_t, g.combat.fov_kick_deg)
}
pub(crate) fn cam_focus_h(mode: u8, interior: bool) -> f32 {
    if cam_is_tps(mode) { TPS_FOCUS_H }
    else if interior { 0.5 } else { 0.7 }
}
pub(crate) fn cam_min_dist(mode: u8, interior: bool) -> f32 {
    if cam_is_tps(mode) {
        if interior { TPS_INT_MIN_DIST } else { TPS_MIN_DIST }
    } else if interior { CAM_INT_MIN_DIST } else { CAM_MIN_DIST }
}
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn cam_aim_dot(mode: u8, orbit_dot: f32) -> f32 {
    if cam_is_tps(mode) { TPS_AIM_DOT } else { orbit_dot }
}
// ganti bahu: TPS kanan<->kiri; dari Orbit masuk TPS Kanan
pub(crate) fn cam_shoulder_swap(mode: u8) -> u8 {
    match cam_mode_clamp(mode) {
        CAM_MODE_TPS_R => CAM_MODE_TPS_L,
        _ => CAM_MODE_TPS_R,
    }
}
// offset bahu dunia: menyusut ikut pull-in (min 35%) supaya
// hero tidak terdorong keluar frame saat kamera mendekat
pub(crate) fn cam_shoulder_vec(yaw: f32, mode: u8,
                               dist: f32, desired: f32) -> Vec3 {
    let sign = cam_shoulder_sign(mode);
    if sign == 0.0 { return Vec3::ZERO; }
    let scale = if desired > 0.0 && dist.is_finite() {
        (dist / desired).clamp(0.35, 1.0)
    } else { 1.0 };
    let r = cam_right2(yaw);
    vec3(r.x, 0.0, r.y) * (sign * TPS_SHOULDER * scale)
}
// segmen crosshair layar: (kiri,kanan,atas,bawah) dari pusat,
// celah gap, panjang arm; murni untuk HUD + tes geometri
pub(crate) fn crosshair_segments(cx: f32, cy: f32,
                                 gap: f32, arm: f32)
    -> [(Vec2, Vec2); 4] {
    [(vec2(cx - gap - arm, cy), vec2(cx - gap, cy)),
     (vec2(cx + gap, cy), vec2(cx + gap + arm, cy)),
     (vec2(cx, cy - gap - arm), vec2(cx, cy - gap)),
     (vec2(cx, cy + gap), vec2(cx, cy + gap + arm))]
}
// offset bahu bidang tanah (unit game) untuk sinar
// crosshair: asal sinar = hero + offset ini, arah =
// cam_forward2. Satu sumber aim TPS (combat.rs).
pub(crate) fn cam_shoulder_off2(yaw: f32, mode: u8) -> Vec2 {
    cam_right2(yaw) * (cam_shoulder_sign(mode)
        * TPS_SHOULDER * T)
}
// hero memudar saat pull-in sangat dekat (penghalang
// menekan kamera ke lantai 0,55 m): alpha 0,55 di
// <=0,7 m (di atas discard shader 0,45, tetap terbaca
// tembus), pulih penuh >=1,6 m, bukan memenuhi layar.
pub(crate) fn hero_close_alpha(dist: f32, mode: u8) -> f32 {
    if !cam_is_tps(mode) || !dist.is_finite() { return 1.0; }
    0.55 + 0.45 * ((dist - 0.7) / 0.9).clamp(0.0, 1.0)
}
// crosshair hanya TPS di darat: di perahu tidak ada
// serangan (aboard), crosshair hanya mengotori layar.
pub(crate) fn crosshair_visible(mode: u8, aboard: bool)
    -> bool {
    cam_is_tps(mode) && !aboard
}
// soulslike: crosshair hanya bidik ranged (panah ditarik /
// mage membidik), melee/spear pakai marker lock-on saja
pub(crate) fn crosshair_ranged(mode: u8, aboard: bool,
                               weapon: usize,
                               aiming: bool) -> bool {
    crosshair_visible(mode, aboard)
        && aiming && weapon >= 2
}
// tempur TPS: badan menghadap crosshair (cam forward)
// shake kamera maks (trauma 1): offset lateral/vertikal
// masing-masing <= nilai ini sesudah pull-in, jadi margin
// vertikal sinar wajib di atasnya (0,35 lama: shake turun
// 0,4 menembus pita atas penghalang 0,05 m)
pub(crate) const CAM_SHAKE_MAX: f32 = 0.4;
pub(crate) const CAM_RAY_MARGIN: f32 = 0.45;
// sensitivitas seret: radian per unit logis layar (px/skala);
// seret 400 unit = ~103 derajat pada sensitivitas 1,0
pub(crate) const CAM_DRAG_RAD: f32 = 0.0045;
pub(crate) fn cam_wrap_yaw(yaw: f32) -> f32 {
    if !yaw.is_finite() { return 0.0; }
    let y = yaw.rem_euclid(std::f32::consts::TAU);
    if y > std::f32::consts::PI { y - std::f32::consts::TAU }
    else { y }
}
pub(crate) fn cam_clamp_pitch(pitch: f32, interior: bool) -> f32 {
    let p = if pitch.is_finite() { pitch }
            else { CAM_PITCH_DEFAULT };
    if interior {
        p.clamp(CAM_INT_PITCH_MIN, CAM_INT_PITCH_MAX)
    } else {
        p.clamp(CAM_PITCH_MIN, CAM_PITCH_MAX)
    }
}
// (yaw, pitch, jarak) efektif: interior membatasi orbit,
// luar ruangan yaw bebas 360 derajat
pub(crate) fn cam_effective(yaw: f32, pitch: f32, interior: bool)
    -> (f32, f32, f32) {
    let yaw = cam_wrap_yaw(yaw);
    if interior {
        (yaw.clamp(-CAM_INT_YAW_MAX, CAM_INT_YAW_MAX),
         cam_clamp_pitch(pitch, true), CAM_INT_DIST)
    } else {
        (yaw, cam_clamp_pitch(pitch, false), CAM_DIST)
    }
}
pub(crate) fn cam_clamp_pitch_mode(pitch: f32, interior: bool,
                                   mode: u8) -> f32 {
    if cam_is_tps(mode) {
        let p = if pitch.is_finite() { pitch }
                else { TPS_PITCH_DEFAULT };
        p.clamp(TPS_PITCH_MIN, TPS_PITCH_MAX)
    } else {
        cam_clamp_pitch(pitch, interior)
    }
}
// TPS: yaw bebas 360 juga interior (ruangan dibaca dari
// belakang bahu, bukan cutaway); Orbit: cam_effective lama
pub(crate) fn cam_effective_mode(yaw: f32, pitch: f32,
                                 interior: bool, mode: u8)
    -> (f32, f32, f32) {
    if cam_is_tps(mode) {
        (cam_wrap_yaw(yaw),
         cam_clamp_pitch_mode(pitch, interior, mode),
         if interior { TPS_INT_DIST } else { TPS_DIST })
    } else {
        cam_effective(yaw, pitch, interior)
    }
}
// arah pandang + kanan kamera di bidang tanah (unit dunia:
// x timur, y selatan). Yaw 0: pandang utara, kanan timur.
pub(crate) fn cam_forward2(yaw: f32) -> Vec2 {
    vec2(-yaw.sin(), -yaw.cos())
}
pub(crate) fn cam_right2(yaw: f32) -> Vec2 {
    vec2(yaw.cos(), -yaw.sin())
}
// input layar (x kanan, y bawah) -> arah dunia relatif kamera:
// W/joystick atas selalu menjauhi kamera di yaw berapa pun
// vektor dunia relatif -> ruang kamera (x kanan layar,
// y belakang): pan suara warga ikut yaw orbit, bukan timur
// dunia; rotasi menjaga panjang (redaman jarak sama)
pub(crate) fn cam_rel(rel: Vec2, yaw: f32) -> Vec2 {
    vec2(rel.dot(cam_right2(yaw)), -rel.dot(cam_forward2(yaw)))
}
pub(crate) fn cam_move_input(input: Vec2, yaw: f32) -> Vec2 {
    cam_right2(yaw) * input.x - cam_forward2(yaw) * input.y
}
// offset kamera dari fokus (meter, y atas, z selatan)
pub(crate) fn cam_offset(yaw: f32, pitch: f32, dist: f32) -> Vec3 {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    vec3(sy * cp * dist, sp * dist, cy * cp * dist)
}
// seret layar -> target yaw/pitch baru. Seret kanan memutar
// dunia mengikuti jari (yaw naik), seret atas menaikkan pitch
// (kamera naik); balik-Y membalik pitch saja. Delta dalam
// unit logis layar, sensitivitas sudah di-clamp pemanggil.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn cam_drag(yaw: f32, pitch: f32, d: Vec2,
                       sens: f32, invert_y: bool, interior: bool)
    -> (f32, f32) {
    cam_drag_mode(yaw, pitch, d, sens, invert_y, interior,
                  CAM_MODE_ORBIT)
}
pub(crate) fn cam_drag_mode(yaw: f32, pitch: f32, d: Vec2,
                            sens: f32, invert_y: bool,
                            interior: bool, mode: u8)
    -> (f32, f32) {
    let k = CAM_DRAG_RAD * cam_sens_clamp(sens);
    let dy = if invert_y { d.y } else { -d.y };
    let pitch = cam_clamp_pitch_mode(pitch + dy * k, interior,
                                     mode);
    if interior && !cam_is_tps(mode) {
        // clamp sebelum wrap: seret raksasa satu frame tidak
        // boleh memutar yaw melewati batas lalu mendarat di
        // dalam rentang dari sisi lain
        ((yaw + d.x * k).clamp(-CAM_INT_YAW_MAX,
                               CAM_INT_YAW_MAX), pitch)
    } else {
        (cam_wrap_yaw(yaw + d.x * k), pitch)
    }
}
pub(crate) fn cam_sens_clamp(sens: f32) -> f32 {
    if sens.is_finite() { sens.clamp(0.3, 2.0) } else { 1.0 }
}
// smoothing eksponensial bebas frame-rate (camera-systems)
pub(crate) fn cam_smooth(cur: f32, target: f32, dt: f32,
                         rate: f32) -> f32 {
    cur + (target - cur) * (1.0 - (-dt.max(0.0) * rate).exp())
}
// yaw terhalus lewat busur terpendek (wrap +-180 tidak berputar
// jauh); hasil dibungkus ke -PI..PI
pub(crate) fn cam_smooth_yaw(cur: f32, target: f32, dt: f32,
                             rate: f32) -> f32 {
    cam_wrap_yaw(cur + cam_wrap_yaw(target - cur)
        * (1.0 - (-dt.max(0.0) * rate).exp()))
}
// spring-arm: jarak pakai = penghalang pertama dikurangi
// margin, tidak lebih dekat dari min, tidak melewati desired
pub(crate) fn cam_pull_in(desired: f32, min: f32,
                          first_hit: Option<f32>) -> f32 {
    match first_hit {
        Some(h) if h.is_finite() =>
            (h - CAM_RAY_MARGIN).clamp(min.min(desired), desired),
        _ => desired,
    }
}
// langkah jarak spring-arm terhalus dua arah: masuk cepat
// rate 10 (lift/pitch menjaga penghalang selama transisi),
// keluar rate 2,2 pulih ke jarak bawaan tanpa ayunan zoom
// snap. NaN = want (teleport/snap fokus).
pub(crate) fn cam_dist_step(cur: f32, want: f32, dt: f32) -> f32 {
    if !want.is_finite() { return if cur.is_finite() { cur } else { CAM_DIST }; }
    if !cur.is_finite() { return want; }
    let rate = if want < cur { 10.0 } else { 2.2 };
    cam_smooth(cur, want, if dt.is_finite() { dt } else { 0.0 }, rate)
}
// interior: snap masuk (dinding), lambat keluar (perilaku lama)
pub(crate) fn cam_dist_step_int(cur: f32, want: f32, dt: f32) -> f32 {
    if !want.is_finite() || !cur.is_finite() { return want; }
    if want < cur { want } else { cam_smooth(cur, want, dt, 3.5) }
}
// fraksi tinggi layar hero (tinggi ~1,8 m) pada jarak dist:
// pita desain 0,10..0,28 di semua yaw/pitch/elevasi.
#[cfg(test)]
pub(crate) fn cam_hero_screen_frac(dist: f32) -> f32 {
    cam_hero_screen_frac_mode(dist, CAM_MODE_ORBIT)
}
#[cfg(test)]
pub(crate) fn cam_hero_screen_frac_mode(dist: f32, mode: u8)
    -> f32 {
    1.8 / (2.0 * dist.max(0.1)
        * (cam_fovy(mode).to_radians() / 2.0).tan())
}
// penghalang menekan spring-arm: pitch terangkat smoothstep
// want 13 m -> lantai 9 m ke >=50 derajat (bukan 55: hero
// tidak jadi mungil top-down) melewati pohon/tebing.
pub(crate) fn cam_blocked_pitch(pitch: f32, want: f32) -> f32 {
    if !want.is_finite() { return pitch; }
    let t = ((13.0 - want) / (13.0 - CAM_MIN_DIST))
        .clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    pitch + (pitch.max(0.87) - pitch) * t
}
// kamera akhir di dalam/di bawah penghalang (lantai
// jarak menahan pull-in): angkat ke atas puncak+0,5
// (margin > shake 0,4), sama pola interior_cam_lift.
pub(crate) fn outdoor_cam_lift(cam_pos: Vec3, top: f32,
                               band: Option<(f32, f32)>)
    -> Vec3 {
    let mut y = cam_pos.y;
    if y < top + CAM_RAY_MARGIN { y = top + 0.5; }
    if let Some((lo, hi)) = band {
        if y > lo - CAM_RAY_MARGIN && y < hi + CAM_RAY_MARGIN {
            y = hi + 0.5;
        }
    }
    vec3(cam_pos.x, y, cam_pos.z)
}
// lift naik snap (aman), turun terhalus; NaN = snap
pub(crate) fn cam_lift_step(cur: f32, want: f32, dt: f32)
    -> f32 {
    if !cur.is_finite() || want >= cur { want }
    else { cam_smooth(cur, want, dt, 2.2) }
}
pub(crate) fn bilinear(h00: f32, h10: f32, h01: f32,
                       h11: f32, fx: f32, fy: f32) -> f32 {
    let (fx, fy) = (fx.clamp(0.0, 1.0), fy.clamp(0.0, 1.0));
    (h00 * (1.0 - fx) + h10 * fx) * (1.0 - fy)
        + (h01 * (1.0 - fx) + h11 * fx) * fy
}
// elevasi fokus kamera: eksponensial rate 5 + cap kecepatan
// vertikal 2,2 m/dtk (naik tangga/lereng tidak snap, turun
// tidak terjun); NaN/jauh >6 m = snap (teleport)
pub(crate) fn cam_y_step(cur: f32, target: f32, dt: f32) -> f32 {
    if !target.is_finite() {
        return if cur.is_finite() { cur } else { 0.0 };
    }
    if !cur.is_finite() || (target - cur).abs() > 1.8 {
        return target;
    }
    let d = (target - cur)
        * (1.0 - (-dt.max(0.0) * 5.0).exp());
    cur + d.clamp(-2.2 * dt.max(0.0), 2.2 * dt.max(0.0))
}
// fog malam: tanpa obor jauh lebih pendek (pilihan agent:
// -22 m far), obor terpasang hampir memulihkan (-4 m);
// badai tetap memendekkan. Murni, dites batas preset.
pub(crate) fn night_fog_range(fog_near: f32, fog_far: f32,
                              nf: f32, wi: f32, torch: bool)
    -> (f32, f32) {
    let (nf, wi) = (nf.clamp(0.0, 1.0), wi.clamp(0.0, 1.0));
    let far = ((fog_far - nf * 22.0 - wi * 20.0).max(28.0)
        + if torch { nf * 18.0 } else { 0.0 }).min(fog_far);
    let near = (fog_near - nf * if torch { 1.0 } else { 8.0 }
        - wi * 4.0).min(far - 4.0).max(4.0);
    (near, far)
}
// jari orbit cadangan: jari kedua yang mulai di zona orbit
// saat jari pertama aktif dipromosikan begitu jari pertama
// lepas, orbit_last = posisi terakhir jari kedua (tanpa
// lompatan yaw). Murni: (aktif, cadangan) sesudah pelepasan.
pub(crate) fn orbit_release(active: Option<(u64, Vec2)>,
                            spare: Option<(u64, Vec2)>,
                            ended: u64)
    -> (Option<(u64, Vec2)>, Option<(u64, Vec2)>) {
    if active.map_or(false, |(id, _)| id == ended) {
        (spare, None) // promosi cadangan apa adanya
    } else if spare.map_or(false, |(id, _)| id == ended) {
        (active, None)
    } else {
        (active, spare)
    }
}
// lebar pandang 3D efektif (unit logis) dari aspect layar
// NYATA: HUD view_w di-clamp min 640 oleh skala (s =
// min(h/480, w/640)), jadi di jendela sempit aspect < 4:3
// view_w HUD 640 melebihkan FOV horizontal 3D yang
// sebenarnya (Camera3D aspect = w/h layar penuh).
// cam_on_screen/chunk cull/bintang wajib pakai aspect ini,
// bukan view_w/VIEW_H.
pub(crate) fn cam_view_w(aspect: f32) -> f32 {
    VIEW_H * if aspect.is_finite() {
        aspect.clamp(0.1, 4.0)
    } else { 16.0 / 9.0 }
}
// posisi x layar benda langit berbearing dunia (0 utara,
// +timur searah jarum jam): relatif yaw kamera, None bila di
// belakang/samping di luar FOV horizontal (+margin). Yaw 0
// bearing 0 = tengah; yaw naik (kamera ke timur menatap
// barat) benda utara bergeser kanan, yaw 180 hilang.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn sky_screen_x(bearing: f32, yaw: f32, sw: f32,
                           aspect: f32) -> Option<f32> {
    sky_screen_x_mode(bearing, yaw, sw, aspect, CAM_MODE_ORBIT)
}
pub(crate) fn sky_screen_x_mode(bearing: f32, yaw: f32,
                                sw: f32, aspect: f32, mode: u8)
    -> Option<f32> {
    sky_screen_x_fov(bearing, yaw, sw, aspect, cam_fovy(mode))
}
pub(crate) fn sky_screen_x_fov(bearing: f32, yaw: f32,
                               sw: f32, aspect: f32, fovy: f32)
    -> Option<f32> {
    let rel = cam_wrap_yaw(bearing + yaw);
    let half_h = ((fovy / 2.0).to_radians().tan()
        * aspect.max(0.1)).atan();
    if rel.abs() > half_h + 0.05 { return None; }
    Some(sw / 2.0 + rel.tan() / half_h.tan() * sw / 2.0)
}
// arah utara dunia di layar kompas (x kanan, y bawah):
// yaw 0 utara ke atas, yaw 90 (kamera timur) utara ke kanan
pub(crate) fn cam_north_screen(yaw: f32) -> Vec2 {
    vec2(yaw.sin(), -yaw.cos())
}
// titik dunia terlihat kamera orbit? Pendekatan bidang tanah
// longgar untuk cue/callout (bukan frustum persis): relatif
// fokus render (player.cam + view/2, BUKAN posisi pemimpin:
// fokus terhalus/look-ahead bisa bergeser dari pemimpin),
// kanan/pandang dari yaw kamera. Semua batas
// menyusut ikut pitch+jarak spring-arm: pitch 62 derajat
// tepi atas layar memotong tanah ~416 unit di depan pemimpin
// (musuh aggro 440 sudah di luar layar), pull-in 10 m batas
// samping ~284/tepi bawah ~-108 unit (samping 300 dan
// belakang -150 sudah di luar layar). Batas lama
// (520/samping view_w/2+80/belakang -160) tetap jadi cap:
// jarak penuh perilaku tidak berubah. Tanpa ini cue parry
// berbunyi/callout diam untuk musuh yang tidak terlihat.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn cam_on_screen(pos: Vec2, focus: Vec2, yaw: f32,
                            pitch: f32, dist: f32,
                            view_w: f32) -> bool {
    cam_on_screen_mode(pos, focus, yaw, pitch, dist, view_w,
                       CAM_MODE_ORBIT)
}
pub(crate) fn cam_on_screen_mode(pos: Vec2, focus: Vec2,
                                 yaw: f32, pitch: f32,
                                 dist: f32, view_w: f32,
                                 mode: u8) -> bool {
    cam_on_screen_fov(pos, focus, yaw, pitch, dist, view_w,
                      mode, cam_fovy(mode))
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn cam_on_screen_fov(pos: Vec2, focus: Vec2,
                                yaw: f32, pitch: f32,
                                dist: f32, view_w: f32,
                                mode: u8, fovy: f32) -> bool {
    let rel = pos - focus;
    let right = rel.dot(cam_right2(yaw));
    let fwd = rel.dot(cam_forward2(yaw));
    let pitch = cam_clamp_pitch_mode(pitch, false, mode);
    let desired = cam_effective_mode(yaw, pitch, false, mode).2;
    let dist = if dist.is_finite() {
        dist.clamp(cam_min_dist(mode, false), desired)
    } else { desired };
    let focus_h = cam_focus_h(mode, false);
    // sudut turun ke target fokus+0,7, tepi atas/bawah =
    // sudut itu -/+ setengah FOVY; tanah di tepi sejauh
    // h/tan(tepi) dari kamera, dikurangi mundur kamera.
    // Tepi atas di atas horizon (pitch rendah): batas lama.
    let (h, back) = (pitch.sin() * dist, pitch.cos() * dist);
    let dep = ((h - focus_h) / back).atan();
    let half = (fovy / 2.0).to_radians();
    let top = dep - half;
    let fwd_max = if top > 0.01 {
        ((h / top.tan() - back) * T).min(520.0)
    } else { 520.0 };
    // pitch TPS rendah: dep+half <= 0 = tepi bawah layar
    // di/atas horizon, tanah belakang terlihat sampai cap
    // lama -160. Tanpa ini tan negatif membalik fwd_min
    // jadi raksasa positif dan musuh di depan pun hilang
    // dari cue/callout (pitch -20/-15/-14 derajat).
    let fwd_min = if dep + half <= 0.0 { -160.0 } else {
        ((h / (dep + half).tan() - back) * T).max(-160.0)
    };
    // samping: setengah lebar frustum di titik tanah itu =
    // tan(FOV horizontal/2) * komponen maju vektor
    // kamera->titik sepanjang arah pandang (pitch masuk
    // lewat back/L, jarak lewat dist; titik di depan lebih
    // lebar, di belakang lebih sempit) + margin cue 60,
    // di-cap batas lama supaya jarak penuh tidak berubah.
    let l = (back * back + (h - focus_h) * (h - focus_h)).sqrt();
    let fwd_comp = (dist * dist - focus_h * h
        + back * (fwd / T)) / l;
    let tan_h = half.tan() * (view_w / VIEW_H);
    let side_max = (tan_h * fwd_comp * T + 60.0)
        .min(view_w / 2.0 + 80.0);
    right.abs() < side_max && fwd > fwd_min && fwd < fwd_max
}
// pre-cull entitas gambar (perf): pusat entitas di luar
// cam_on_screen_mode tidak digambar (voxel_person/monster
// mahal), kecuali sangat dekat fokus (<128 unit: badan
// besar/tepi layar tidak pop). Margin samping 60 +
// belakang -160 cam_on_screen_mode menutup ukuran entitas.
#[cfg_attr(not(test), allow(dead_code))]
#[allow(clippy::too_many_arguments)]
pub(crate) fn entity_on_screen(pos: Vec2, focus: Vec2,
                               yaw: f32, pitch: f32,
                               dist: f32, view_w: f32,
                               mode: u8) -> bool {
    entity_on_screen_fov(pos, focus, yaw, pitch, dist, view_w,
                         mode, cam_fovy(mode))
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn entity_on_screen_fov(pos: Vec2, focus: Vec2,
                                   yaw: f32, pitch: f32,
                                   dist: f32, view_w: f32,
                                   mode: u8, fovy: f32) -> bool {
    (pos - focus).length() < 128.0
        || cam_on_screen_fov(pos, focus, yaw, pitch, dist,
                             view_w, mode, fovy)
}
// tinggi pohon per spesies (meter di atas tanah tile-nya):
// SATU sumber dengan geometri tree() di bawah -- dulu
// aproksimasi rata 7,0 m meremehkan jati 9,1-10,5 m, bambu
// 8,4-9,3 m, pinus 7,5-8,4 m sehingga kamera menembus
// kanopi pohon tinggi. h = hash2 tile, v variasi tree().
/// Faktor skala variasi ukuran pohon (4 kelas: Anakan ~0.68 .. Raksasa ~1.34); `h <= 4` tetap 1.0x.
pub(crate) fn tree_size_scale(h: u32) -> f32 {
    match (h >> 4) % 8 {
        0 => 1.00,
        1 => 0.68,
        2 => 0.82,
        3 => 0.94,
        4 => 1.06,
        5 => 1.16,
        6 => 1.26,
        _ => 1.34,
    }
}

/// Faktor skala variasi ukuran pohon per spesies (4 kelas: Anakan ~0.68 .. Raksasa ~1.34).
pub(crate) fn tree_scale_sp(sp: u8, h: u32) -> f32 {
    let sc = tree_size_scale(h);
    match sp {
        SP_BANYAN => sc.max(1.0),
        SP_TEAK if h % 5 == 4 => sc.max(1.0),
        _ => sc,
    }
}

pub(crate) fn tree_top(sp: u8, h: u32) -> f32 {
    let v = (h % 5) as f32 * 0.22;
    let base = match sp {
        SP_BAMBOO => 8.4 + v,       // batang tertinggi + daun
        SP_TEAK => 9.1 + v * 1.6,   // th 5,6+1,6v + kanopi 3,5
        SP_PINE => 7.5 + v,         // th 2,6+v + tingkat 4,9
        SP_MANGO => 4.7,
        SP_BANYAN => 6.0,
        SP_RAIN => 5.2,
        SP_COCONUT => 6.65 + v,     // mahkota top+1,05
        _ => 6.1 + v * 1.2,         // umum th 2,7+1,2v + 3,4
    };
    base * tree_scale_sp(sp, h)
}
pub(crate) const CANOPY_R_BAMBOO: f32 = 1.3;
pub(crate) const CANOPY_R_TEAK: f32 = 1.55;
pub(crate) const CANOPY_R_PINE: f32 = 1.45;
pub(crate) const CANOPY_R_MANGO: f32 = 1.7;
pub(crate) const CANOPY_R_BANYAN: f32 = 2.3;
pub(crate) const CANOPY_R_RAIN: f32 = 2.2;
pub(crate) const CANOPY_R_COCONUT: f32 = 1.9;
pub(crate) const CANOPY_R_MAX: f32 = 2.48;
pub(crate) fn tree_canopy_r(sp: u8, h: u32) -> f32 {
    let base = match sp {
        SP_BAMBOO => CANOPY_R_BAMBOO, SP_TEAK => CANOPY_R_TEAK,
        SP_PINE => CANOPY_R_PINE, SP_MANGO => CANOPY_R_MANGO,
        SP_BANYAN => CANOPY_R_BANYAN, SP_RAIN => CANOPY_R_RAIN,
        SP_COCONUT => CANOPY_R_COCONUT,
        _ => 1.3 + (h / 3 % 3) as f32 * 0.18,
    };
    let scaled = base * (0.72 + 0.28 * tree_scale_sp(sp, h));
    match sp {
        SP_TEAK => scaled.clamp(1.42, 1.58),
        SP_BANYAN => scaled.clamp(2.05, 2.38),
        _ => scaled.min(CANOPY_R_MAX),
    }
}
// geometri bangunan bersama mesh building() + penghalang
// kamera: overhang atap/slab, cerobong, teras/tenda selatan,
// kolom kampus, kubah/menara masjid. Satu sumber supaya
// kamera tidak menembus bagian yang menjorok keluar tile.
// prop tinggi luar bangunan: puncak bersama mesh chunk +
// penghalang kamera (dulu kamera menembus semuanya)
pub(crate) const LIGHTHOUSE_TOP: f32 = 8.95;
pub(crate) const GATE_TOP: f32 = 3.62;
pub(crate) const RUMPUN_TOP: f32 = 4.3;
pub(crate) const LAMP_TOP: f32 = 3.16;
pub(crate) const STALL_TOP: f32 = 2.42; // bubungan tenda lapak
// prop rendah: puncak bersama mesh + obstacle kamera --
// papan arah gang, rak jemur desa, batu kuil/formasi,
// tenda kemah (dulu kamera menembus semuanya)
pub(crate) const SIGN_TOP: f32 = 1.5;
pub(crate) const DRYING_RACK_TOP: f32 = 1.38;
pub(crate) const SHRINE_STONE_TOP: f32 = 2.1;
pub(crate) const ROCK_FORM_TOP: f32 = 1.5;
pub(crate) const CAMP_TENT_TOP: f32 = 1.5;
// batu titik minat (dx, dz, tinggi) relatif pusat:
// SATU sumber mesh chunk + obstacle, bukan salinan angka
pub(crate) const SHRINE_STONES: [(f32, f32, f32); 3] =
    [(-2.0, -2.0, 1.7), (2.0, -2.0, 1.4),
     (0.0, -3.0, SHRINE_STONE_TOP)];
pub(crate) const ROCK_FORM: [(f32, f32, f32); 3] =
    [(0.0, 0.0, ROCK_FORM_TOP), (2.0, 1.0, 0.9),
     (-2.0, 1.0, 1.1)];
// spanduk identitas desa (village_prop): tiang 2,6, kain
// melayang 1,7..2,5 -- konstanta + predikat/posisi SATU
// sumber mesh chunk + obstacle kamera (prop_top)
pub(crate) const VILLAGE_BANNER_TOP: f32 = 2.6;
pub(crate) const VILLAGE_BANNER_BAND: (f32, f32) = (1.7, 2.5);
// spanduk pasar/alun-alun (FX POI di draw_world_3d): dua
// tiang 3,1 di px+-2,6, kain melayang 2,15..2,95 menjorok
// keluar 1,5 di z poi-2,15 -- satu sumber FX + obstacle
pub(crate) const MARKET_BANNER_TOP: f32 = 3.1;
pub(crate) const MARKET_BANNER_BAND: (f32, f32) = (2.15, 2.95);
pub(crate) const MARKET_BANNER_OFF: f32 = 2.6;
pub(crate) const MARKET_BANNER_LEN: f32 = 1.5;
pub(crate) const MARKET_BANNER_Z: f32 = -2.15;
// tiang+layar perahu (boat3d): puncak tiang/yard + tepi
// bawah layar -- satu sumber mesh + obstacle kamera
pub(crate) const BOAT_MAST_TOP: f32 = 3.05;
pub(crate) const BOAT_YARD_TOP: f32 = 3.30;
pub(crate) const BOAT_SAIL_BOT: f32 = 0.78;
// alas spanduk desa di tile (x, z, ujung kain bx) atau
// None: hash dicek dulu (murah) sebelum node_at memindai
// node -- hasil sama dengan urutan village_prop lama,
// tapi uji titik sinar 3x3 tidak memindai node tiap tile
pub(crate) fn village_banner_base(w: &PcgWorld, tx: i32,
                                  ty: i32)
    -> Option<(f32, f32, f32)> {
    if hash2(tx * 19 + 7, ty * 23 + 3) % 47 != 0 {
        return None;
    }
    let kind = w.tile(tx, ty);
    if kind != TK_PATH && kind != TK_PLAZA { return None; }
    let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter().any(|&(dx, dy)| match kind {
            TK_PATH => !matches!(w.tile(tx + dx, ty + dy),
                                 TK_PATH | TK_PLAZA),
            _ => w.tile(tx + dx, ty + dy) != TK_PLAZA,
        });
    if !edge || node_at(w, tx, ty).is_none() { return None; }
    let (edx, edy) = edge_dir(w, tx, ty);
    let (x, z) = (tx as f32 + edx as f32 * 0.15,
                  ty as f32 + edy as f32 * 0.15);
    // kain menjorok ke sisi tepi, bukan selalu timur
    let bx = if edx < 0 { x - 0.35 } else { x + 1.35 };
    Some((x, z, bx))
}
// alas papan arah gang (prop_path h%43==1) atau None:
// predikat + posisi SATU sumber mesh + obstacle; hash
// dulu (murah), tepi = definisi pemanggil mesh chunk
pub(crate) fn path_sign_base(w: &PcgWorld, tx: i32, ty: i32)
    -> Option<(f32, f32)> {
    if hash2(tx * 7 + 3, ty * 11 + 5) % 43 != 1
        || w.tile(tx, ty) != TK_PATH {
        return None;
    }
    let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter().any(|&(dx, dy)|
            !matches!(w.tile(tx + dx, ty + dy),
                      TK_PATH | TK_PLAZA));
    if !edge { return None; }
    let (edx, edy) = edge_dir(w, tx, ty);
    Some((tx as f32 + edx as f32 * 0.18,
          ty as f32 + edy as f32 * 0.18))
}
// alas rak jemur desa (village_prop h%47==3) atau None:
// predikat + posisi SATU sumber mesh + obstacle, sama
// aturan tepi/node village_banner_base; hash dulu
pub(crate) fn village_drying_base(w: &PcgWorld, tx: i32,
                                  ty: i32)
    -> Option<(f32, f32)> {
    if hash2(tx * 19 + 7, ty * 23 + 3) % 47 != 3 {
        return None;
    }
    let kind = w.tile(tx, ty);
    if kind != TK_PATH && kind != TK_PLAZA { return None; }
    let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter().any(|&(dx, dy)| match kind {
            TK_PATH => !matches!(w.tile(tx + dx, ty + dy),
                                 TK_PATH | TK_PLAZA),
            _ => w.tile(tx + dx, ty + dy) != TK_PLAZA,
        });
    if !edge || node_at(w, tx, ty).is_none() { return None; }
    let (edx, edy) = edge_dir(w, tx, ty);
    Some((tx as f32 + edx as f32 * 0.15,
          ty as f32 + edy as f32 * 0.15))
}
// band tiang+layar perahu di titik sinar (meter absolut,
// permukaan air y~0 + bob dalam margin sinar): titik
// ditransformasi ke koordinat perahu (along haluan, side
// cadik) dari pos/dir yang sama dengan boat3d. Layar
// lateen: tepi atas mengikuti yard (along 1,55 y0,95 ke
// -0,55 y3,30) lalu tepi buritan miring turun; tiang
// miring along 0,42..0,02 setinggi BOAT_MAST_TOP;
// bendera puncak yard along -0,99..=-0,45 setinggi 3,44.
pub(crate) fn boat_sail_band(pos: Vec2, dir: Vec2,
                             px: f32, pz: f32)
    -> Option<(f32, f32)> {
    let d = dir.normalize_or_zero();
    let d = if d == Vec2::ZERO { vec2(0.0, 1.0) } else { d };
    let rel = vec2(px - pos.x / T, pz - pos.y / T);
    let along = rel.dot(d);
    let sd = rel.dot(vec2(-d.y, d.x));
    // belly layar <=0,16 + tebal/beam <=0,07 dari bidang tengah
    if sd.abs() > 0.24 || !(-1.35..=1.65).contains(&along) {
        return None;
    }
    let yard_y = BOAT_YARD_TOP
        - (along + 0.55) * (2.35 / 2.10);
    let sail_top = if along < -0.55 {
        // tepi buritan: back -1,28..-0,43 saat y 0,78..3,06
        BOAT_SAIL_BOT + (along + 1.28) * (2.28 / 0.85)
    } else if along <= 1.55 {
        yard_y
    } else { 0.95 };
    let mut hi = sail_top.max(BOAT_SAIL_BOT);
    if (-0.55..=1.55).contains(&along) {
        hi = hi.max(yard_y + 0.05); // beam yard
    }
    if (0.02..=0.42).contains(&along) {
        hi = hi.max(BOAT_MAST_TOP); // tiang miring
    }
    if (-0.99..=-0.45).contains(&along) {
        // bendera puncak yard: kubus teratas pusat y3,34
        // ukuran 0,20 = puncak 3,44, menjorok ke buritan
        // melewati ujung yard -0,55 (boat3d)
        hi = hi.max(3.44);
    }
    // bawah band = tepi bawah layar/lambung sheer ~0,65:
    // sinar di bawahnya lewat di bawah layar bebas
    Some((0.65, hi + 0.05))
}
// perahu penghalang kamera hanya saat pemain di darat:
// aboard fokus di perahu sendiri, sinar sejajar layar
// kena band sejak sampel pertama dan kamera tertarik ke
// lantai pull-in terus; di darat layar tetap penghalang
pub(crate) fn boat_cam_obstacle(aboard: bool, pos: Vec2,
                                dir: Vec2)
    -> Option<(Vec2, Vec2)> {
    if aboard { None } else { Some((pos, dir)) }
}
// fokus TPS aboard digeser ke buritan (1 m di belakang
// pemimpin): kamera tidak menempel layar/tiang di tengah
// perahu dan haluan+pendamping terbaca di depan.
pub(crate) fn boat_focus_u(aboard: bool, hero: Vec2,
                           boat_pos: Vec2, boat_dir: Vec2,
                           mode: u8) -> Vec2 {
    if aboard && cam_is_tps(mode) {
        boat_pos - boat_dir.normalize_or_zero() * T
    } else { hero }
}
// alpha layar perahu: aboard + segmen kamera->target
// menembus band layar/tiang = memudar 0,55 (di atas
// discard 0,45) supaya pandangan tidak tertutup kain;
// di darat layar selalu opak (penghalang kamera biasa).
pub(crate) fn boat_sail_alpha(aboard: bool, cam: Vec3,
                              target: Vec3, pos: Vec2,
                              dir: Vec2) -> f32 {
    if !aboard { return 1.0; }
    let seg = target - cam;
    let len = seg.length();
    if len < 0.01 { return 1.0; }
    let mut d = 0.2f32;
    loop {
        let dd = d.min(len);
        let p = cam + seg * (dd / len);
        if let Some((lo, hi)) =
            boat_sail_band(pos, dir, p.x, p.z) {
            if p.y > lo && p.y < hi { return 0.55; }
        }
        if d >= len { break; }
        d += 0.2;
    }
    1.0
}
// posisi mercusuar satu-satunya: mesh chunk + obstacle
pub(crate) fn lighthouse_pos(w: &PcgWorld) -> (i32, i32) {
    let px = crate::pcg::pier_x(w.seed);
    (px + 5, crate::pcg::sea_coast_y(w.seed, px) + 26)
}
// alas lapak pasar di tile plaza tepi (None = bukan lapak):
// predikat + posisi bersama prop_plaza mesh + obstacle,
// sama seperti lamp_pos untuk lampu
pub(crate) fn plaza_stall_base(w: &PcgWorld, tx: i32, ty: i32,
                               edge: bool) -> Option<(f32, f32)> {
    if !edge || w.tile(tx, ty) != TK_PLAZA
        || hash2(tx * 13 + 1, ty * 17 + 9) % 31 != 0 {
        return None;
    }
    let (edx, edy) = edge_dir(w, tx, ty);
    Some((tx as f32 + edx as f32 * 0.15,
          ty as f32 + edy as f32 * 0.15))
}
pub(crate) const HOUSE_ROOF_OV: f32 = 0.38;
pub(crate) const HOUSE_TOP: f32 = 6.0; // bubungan maks+lis
pub(crate) const CAMPUS_SLAB_OV: f32 = 0.3;
pub(crate) const CAMPUS_TOP: f32 = 8.4; // dinding utama+slab
pub(crate) const WELL_ROOF_TOP: f32 = 1.88;
pub(crate) const MOSQUE_SLAB_OV: f32 = 0.25;
pub(crate) const MOSQUE_SLAB_H: f32 = 0.32;
// tingkat kubah: (faktor radius, faktor tinggi roof_h)
pub(crate) const MOSQUE_DOME_TIERS: [(f32, f32); 4] =
    [(1.0, 0.30), (0.78, 0.28), (0.54, 0.24), (0.30, 0.18)];
pub(crate) const MOSQUE_FINIAL_R: f32 = 0.09;
pub(crate) const MOSQUE_FINIAL_H: f32 = 0.75;
pub(crate) const MOSQUE_TOWER_H: f32 = 3.7; // di atas wall_h
pub(crate) const MOSQUE_TOWER_CAP_H: f32 = 1.26; // 3x0,42
// kotak menara terlebar (balkon) relatif (mx, z1): tutup
// bertingkat masuk 0,04 dari kotak ini lalu menyusut 0,18
pub(crate) const MOSQUE_TOWER_BOX: (f32, f32, f32, f32) =
    (-0.22, 1.12, -1.17, 0.17); // x0, x1, z0, z1
// desain fasad rumah 0..4 (1 = cerobong bata)
pub(crate) fn house_design(b: &Building) -> u32 {
    (hash2(b.x * 7 + 3, b.y * 11 + 5) >> 8) % 4
}
// persegi cerobong (termasuk tutup batu) + tinggi puncaknya
// di atas alas; None bila rumah tanpa cerobong/gudang
pub(crate) fn house_chimney(b: &Building)
    -> Option<(f32, f32, f32, f32, f32)> {
    if b.kind != TK_HOUSE || b.variant >= 10
        || house_design(b) != 1 { return None; }
    let (x1, cz) = ((b.x + b.w) as f32,
                    b.y as f32 + b.h as f32 / 2.0);
    Some((x1 - 1.18, x1 - 0.42, cz - 0.38, cz + 0.38,
          b.wall_h + b.roof_h + 0.72))
}
// setengah lebar atap teras selatan rumah; None tanpa teras
pub(crate) fn house_porch_half(b: &Building) -> Option<f32> {
    if b.kind != TK_HOUSE || b.variant >= 10
        || hash2(b.x, b.y) % 3 == 0 { return None; }
    Some((b.w as f32 / 4.0).clamp(1.35, 2.3))
}
pub(crate) const HOUSE_PORCH_TOP: f32 = 2.90;
pub(crate) const HOUSE_PORCH_DEPTH: f32 = 1.15;
pub(crate) const SHOP_AWNING_TOP: f32 = 2.62;
pub(crate) const SHOP_AWNING_DEPTH: f32 = 1.05;
pub(crate) const SHOP_AWNING_HALF: f32 = 1.6;
// puncak atap rumah per bangunan (bukan rata HOUSE_TOP):
// varian 8-9 atap datar slab wall+0,30, lain pelana/
// perisai/gudang bubungan wall+roof + lis bubungan 0,12;
// di-cap HOUSE_TOP (maks gaya building_style). Rumah
// kecil/datar tidak lagi menarik kamera dari 6,0 m.
pub(crate) fn house_top(b: &Building) -> f32 {
    let t = if b.variant >= 10 || b.variant / 4 != 2 {
        b.wall_h + b.roof_h + 0.12
    } else { b.wall_h + 0.30 };
    t.min(HOUSE_TOP)
}
// puncak slab kampus per bangunan: wall+roof (gedung
// kecil 4,6+0,7=5,3, utama 7,6+0,7=8,3), cap CAMPUS_TOP
pub(crate) fn campus_top(b: &Building) -> f32 {
    (b.wall_h + b.roof_h).min(CAMPUS_TOP)
}
// papan tanda halaman rumah (prop halaman hash%4==2):
// predikat + alas SATU sumber mesh building() + obstacle;
// papan mesh y0,92..1,42 di (sx-0,42..sx+0,54,
// sz-0,04..sz+0,16), tiang di bawahnya
pub(crate) const HOUSE_YARD_SIGN_TOP: f32 = 1.42;
pub(crate) fn house_yard_sign(b: &Building)
    -> Option<(f32, f32)> {
    if b.kind != TK_HOUSE || b.variant >= 10
        || hash2(b.x * 3 + 7, b.y * 5 + 11) % 4 != 2 {
        return None;
    }
    Some((b.x as f32 + 0.3, (b.y + b.h) as f32 + 0.45))
}
// kolom teras kampus: jumlah + x kolom ke-c (mesh+obstacle)
pub(crate) fn campus_cols(b: &Building) -> i32 {
    ((b.w as f32 / 3.0).round() as i32).max(3)
}
pub(crate) fn campus_column_x(b: &Building, c: i32) -> f32 {
    b.x as f32 + 0.4 + c as f32 * (b.w as f32 - 0.8)
        / campus_cols(b) as f32
}
// x batang menara masjid (varian genap timur, ganjil barat)
pub(crate) fn mosque_tower_x(b: &Building) -> f32 {
    if b.variant % 2 == 0 { (b.x + b.w) as f32 - 0.95 }
    else { b.x as f32 + 0.05 }
}
// tinggi masjid di titik (meter di atas alas bangunan):
// SATU sumber dengan geometri building() TK_LANDMARK --
// slab atap wall_h+0,32 di semua tile, kubah bertingkat
// hanya di tengah footprint (+finial 0,75 di pusat persis),
// menara sudut selatan (varian genap timur, ganjil barat)
// wall_h+3,7 + tutup bertingkat 1,26 = wall_h+4,96 hanya
// di tapak menara/balkonnya. Rata 7,6 lama menembus menara
// (maks 9,76) dan menarik kamera jauh dari atap biasa.
fn mosque_top_extra(b: &Building, px: f32, pz: f32) -> f32 {
    let (x0, z0) = (b.x as f32, b.y as f32);
    let (x1, z1) = (x0 + b.w as f32, z0 + b.h as f32);
    let mut top = b.wall_h + MOSQUE_SLAB_H; // slab atap
    // kubah: tingkat kotak menyusut ke pusat, tinggi kumulatif
    let (cx, cz) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let r = b.w.min(b.h) as f32 * 0.30;
    let mut y = top;
    for (f, hf) in MOSQUE_DOME_TIERS {
        y += b.roof_h * hf;
        if (px - cx).abs() <= r * f && (pz - cz).abs() <= r * f {
            top = top.max(y);
        }
    }
    if (px - cx).abs() <= MOSQUE_FINIAL_R
        && (pz - cz).abs() <= MOSQUE_FINIAL_R {
        top = top.max(y + MOSQUE_FINIAL_H); // finial emas
    }
    // menara + balkon/tutup yang menjorok dari batangnya,
    // termasuk ke selatan footprint (z1+0,17)
    let mx = mosque_tower_x(b);
    let (bx0, bx1, bz0, bz1) = MOSQUE_TOWER_BOX;
    if (mx + bx0..=mx + bx1).contains(&px)
        && (z1 + bz0..=z1 + bz1).contains(&pz) {
        top = top.max(b.wall_h + MOSQUE_TOWER_H
                      + MOSQUE_TOWER_CAP_H);
    }
    top
}
// tinggi bangunan di titik (meter di atas alasnya), None
// bila titik di luar footprint yang diperluas overhang-nya:
// atap rumah menjorok 0,38, slab kampus 0,3, slab masjid
// 0,25 + kotak menara ke selatan, teras/tenda/kolom selatan,
// cerobong di perseginya sendiri (lebih tinggi dari atap).
// Dulu hanya tile titik yang diuji: kamera di tile sebelah
// menembus eave/menara/teras yang menjorok ke titiknya.
fn building_top_extra(b: &Building, is_shop: bool,
                      px: f32, pz: f32) -> Option<f32> {
    let (x0, z0) = (b.x as f32, b.y as f32);
    let (x1, z1) = (x0 + b.w as f32, z0 + b.h as f32);
    let in_rect = |rx0: f32, rx1: f32, rz0: f32, rz1: f32|
        (rx0..=rx1).contains(&px) && (rz0..=rz1).contains(&pz);
    let mut top: Option<f32> = None;
    let mut raise = |t: f32| top = Some(top.map_or(t, |o| o.max(t)));
    match b.kind {
        TK_LANDMARK => {
            let mx = mosque_tower_x(b);
            let (bx0, bx1, bz0, bz1) = MOSQUE_TOWER_BOX;
            if in_rect(x0 - MOSQUE_SLAB_OV, x1 + MOSQUE_SLAB_OV,
                       z0 - MOSQUE_SLAB_OV, z1 + MOSQUE_SLAB_OV)
                || in_rect(mx + bx0, mx + bx1, z1 + bz0, z1 + bz1) {
                raise(mosque_top_extra(b, px, pz));
            }
        }
        TK_HOUSE => {
            // overhang ikut bentuk: slab datar 0,22,
            // pelana/perisai 0,38 (mesh building())
            let ov = if b.variant < 10 && b.variant / 4 == 2 {
                0.22
            } else { HOUSE_ROOF_OV };
            if in_rect(x0 - ov, x1 + ov, z0 - ov, z1 + ov) {
                raise(house_top(b));
            }
            if let Some((sx, sz)) = house_yard_sign(b) {
                if in_rect(sx - 0.42, sx + 0.54,
                           sz - 0.04, sz + 0.16) {
                    raise(HOUSE_YARD_SIGN_TOP);
                }
            }
            if let Some((cx0, cx1, cz0, cz1, ct)) =
                house_chimney(b) {
                if in_rect(cx0, cx1, cz0, cz1) { raise(ct); }
            }
            let dcx = (x0 + x1) / 2.0;
            if let Some(pw) = house_porch_half(b) {
                if in_rect(dcx - pw, dcx + pw, z1,
                           z1 + HOUSE_PORCH_DEPTH) {
                    raise(HOUSE_PORCH_TOP);
                }
            }
            // lampu halaman depan (hash%4==3, sama building()):
            // kepala lampu menjorok selatan footprint
            if b.variant < 10
                && hash2(b.x * 3 + 7, b.y * 5 + 11) % 4 == 3
                && in_rect(x1 - 0.59, x1 + 0.03,
                           z1 + 0.16, z1 + 0.78) {
                raise(LAMP_TOP);
            }
            if is_shop
                && in_rect(dcx - SHOP_AWNING_HALF,
                           dcx + SHOP_AWNING_HALF, z1,
                           z1 + SHOP_AWNING_DEPTH) {
                raise(SHOP_AWNING_TOP);
            }
        }
        TK_CAMPUS => {
            if in_rect(x0 - CAMPUS_SLAB_OV, x1 + CAMPUS_SLAB_OV,
                       z0 - CAMPUS_SLAB_OV, z1 + CAMPUS_SLAB_OV) {
                raise(campus_top(b));
            }
            if (z1 + 0.55..=z1 + 0.87).contains(&pz) {
                for c in 0..=campus_cols(b) {
                    if (px - campus_column_x(b, c)).abs() <= 0.16 {
                        raise(b.wall_h - 0.5);
                        break;
                    }
                }
            }
        }
        _ => {}
    }
    top
}
// segmen a->b menyentuh persegi (x0,x1,z0,z1) diperluas
// pad? Slab method: prefilter bbox per sinar, uji titik
// persisnya tetap di prop_top/cam_obstacle_lists.
fn seg_rect(a: Vec2, b: Vec2, r: (f32, f32, f32, f32),
            pad: f32) -> bool {
    let d = b - a;
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for (o, dd, mn, mx) in [(a.x, d.x, r.0 - pad, r.1 + pad),
                             (a.y, d.y, r.2 - pad, r.3 + pad)] {
        if dd.abs() < 1e-6 {
            if o < mn || o > mx { return false; }
        } else {
            let (mut t0, mut t1) =
                ((mn - o) / dd, (mx - o) / dd);
            if t0 > t1 { std::mem::swap(&mut t0, &mut t1); }
            lo = lo.max(t0);
            hi = hi.min(t1);
            if lo > hi { return false; }
        }
    }
    true
}
// Prefilter SEKALI per sinar (bukan per titik sampel 3
// jalur x ~53 langkah): daftar kecil bangunan/gerbang/
// rumpun/spanduk pasar yang bbox-nya menyentuh segmen
// fokus->kamera (pad 1,2 = jalur samping sinar terlebar), plus
// posisi mercusuar sekali. arrival_tile/lighthouse_pos
// yang mahal tidak lagi dihitung per titik; uji titik
// sesudahnya hanya memindai daftar kecil ini. Tanpa
// struktur/index baru: tuple Vec apa adanya.
// Bangunan: (data, is_shop) supaya shops.contains tidak
// dipindai per titik. Gerbang/rumpun/pasar: (x, z, alas).
#[allow(clippy::type_complexity)]
pub(crate) fn cam_ray_lists(w: &PcgWorld, shops: &[Building],
                 pois: &[Poi], a: Vec2, b: Vec2)
    -> (Vec<(Building, bool)>, Vec<(f32, f32, f32)>,
        Vec<(f32, f32, f32, u8)>, Vec<(f32, f32, f32)>,
        Option<(i32, i32)>) {
    // footprint diperluas overhang/teras selatan 1,15
    let buildings = w.buildings.iter().copied()
        .filter(|bd| seg_rect(a, b,
            (bd.x as f32 - 0.4, (bd.x + bd.w) as f32 + 0.4,
             bd.y as f32 - 0.4, (bd.y + bd.h) as f32 + 1.2),
            1.2))
        .map(|bd| (bd, shops.contains(&bd)))
        .collect();
    // gerbang: node jauh dari segmen dilewati SEBELUM
    // arrival_tile (tile tiba <=30 dari pusat node)
    let mut gates = Vec::new();
    for (i, &(nx, ny, _)) in w.nodes.iter().enumerate() {
        if !seg_rect(a, b, (nx as f32 - 34.0, nx as f32 + 34.0,
                            ny as f32 - 34.0, ny as f32 + 34.0),
                     1.2) {
            continue;
        }
        let (ax, ay) = arrival_tile(w, i + 1);
        let (x, z) = (ax as f32, ay as f32);
        if seg_rect(a, b, (x - 1.72, x + 2.74, z + 0.3, z + 0.72),
                    1.2) {
            gates.push((x, z, w.height_at(ax, ay)));
        }
    }
    // titik minat berprop penghalang: rumpun + batu kuil/
    // formasi + tenda kemah; bbox per jenis menutup
    // geometri mesh-nya (kuil dz-3,3, kemah dz-2,2)
    let interest = w.interest.iter().copied()
        .filter(|&(_, _, kind)| matches!(kind,
            IP_RUMPUN | IP_KUIL | IP_BATU | IP_KEMAH))
        .filter(|&(ix, iy, kind)| {
            let (cx, cz) = (ix as f32 + 0.5, iy as f32 + 0.5);
            let r = match kind {
                IP_KUIL => (cx - 2.32, cx + 2.32,
                            cz - 3.3, cz + 1.32),
                IP_BATU => (cx - 2.45, cx + 2.45,
                            cz - 0.4, cz + 1.4),
                IP_KEMAH => (cx - 1.8, cx + 0.2,
                             cz - 2.4, cz - 2.0),
                _ => (cx - 1.7, cx + 1.7, cz - 1.7, cz + 1.7),
            };
            seg_rect(a, b, r, 1.2)
        })
        .map(|(ix, iy, kind)| (ix as f32 + 0.5,
                               iy as f32 + 0.5,
                               w.height_at(ix, iy), kind))
        .collect();
    // spanduk pasar/alun-alun dari daftar POI yang sama
    // dengan FX gambarnya (g.world.pois), bukan turunan ulang
    let market = pois.iter()
        .filter(|p| p.kind == POI_MARKET || p.kind == POI_PLAZA)
        .map(|p| (p.tile.0 as f32 + 0.5, p.tile.1 as f32 + 0.5,
                  w.height_at(p.tile.0, p.tile.1)))
        .filter(|&(px, py, _)| seg_rect(a, b,
            (px - MARKET_BANNER_OFF - MARKET_BANNER_LEN,
             px + MARKET_BANNER_OFF + MARKET_BANNER_LEN,
             py + MARKET_BANNER_Z - 0.05,
             py + MARKET_BANNER_Z + 0.05), 1.2))
        .collect();
    let (lx, lz) = lighthouse_pos(w);
    let lighthouse = seg_rect(a, b,
        (lx as f32 - 0.9, lx as f32 + 0.9,
         lz as f32 - 0.9, lz as f32 + 0.9), 1.2)
        .then_some((lx, lz));
    (buildings, gates, interest, market, lighthouse)
}
// gabung band melayang: beberapa band di titik sama
// (gerbang+spanduk desa/perahu) digabung min..maks,
// konservatif -- celah vertikal antar-band ikut menarik
// kamera, tidak pernah menembus salah satunya
fn band_merge(band: Option<(f32, f32)>, lo: f32, hi: f32)
    -> Option<(f32, f32)> {
    Some(match band {
        Some((a, b)) => (a.min(lo), b.max(hi)),
        None => (lo, hi),
    })
}
// tinggi prop tinggi di titik (meter absolut, 0 = tidak
// ada) dari daftar kecil hasil prefilter sinar +
// pindai tile lokal 3x3 (lampu/lapak/spanduk desa/papan/
// rak jemur): mercusuar/gerbang/titik minat/spanduk
// pasar+desa/lampu/lapak/papan/rak, posisi+puncak satu
// sumber dengan mesh/FX-nya (lighthouse_pos,
// arrival_tile, w.interest, pois, village_banner_base,
// lamp_pos, plaza_stall_base, path_sign_base,
// village_drying_base). Persegi tipis (<0,4 = langkah
// sampel sinar) diperlebar +-0,2 supaya tiang/kain
// sempit tidak jatuh di antara dua sampel.
#[allow(clippy::too_many_arguments)]
fn prop_top(w: &PcgWorld, gates: &[(f32, f32, f32)],
            interest: &[(f32, f32, f32, u8)],
            market: &[(f32, f32, f32)],
            lighthouse: Option<(i32, i32)>,
            boat: Option<(Vec2, Vec2)>, px: f32, pz: f32)
    -> (f32, Option<(f32, f32)>) {
    let mut top = 0.0f32;
    let mut band = None;
    // mercusuar: tutup +-0,65 setinggi penuh (mesh y_off=0,
    // absolut), alas batu +-0,9 hanya 0,3
    if let Some((lx, lz)) = lighthouse {
        let (dx, dz) = (px - lx as f32, pz - lz as f32);
        if dx.abs() <= 0.65 && dz.abs() <= 0.65 {
            top = top.max(LIGHTHOUSE_TOP);
        } else if dx.abs() <= 0.9 && dz.abs() <= 0.9 {
            top = top.max(0.3);
        }
    }
    // gerbang masuk desa: dua tiang+kap 3,62, spanduk
    // melayang 2,45..3,3 di antaranya (band, bukan top --
    // sinar di bawahnya lewat gerbang bebas)
    for &(x, z, base) in gates {
        let post = [x - 1.6, x + 2.4].iter().any(|&gx|
            (gx - 0.12..=gx + 0.34).contains(&px)
            && (z + 0.3..=z + 0.72).contains(&pz));
        if post { top = top.max(base + GATE_TOP); }
        // kain tipis z0,45..0,57 diperlebar +-0,2
        if (x - 1.38..=x + 2.4).contains(&px)
            && (z + 0.25..=z + 0.77).contains(&pz) {
            band = band_merge(band, base + 2.45, base + 3.3);
        }
    }
    // titik minat (prefilter per jenis): rumpun kanopi
    // atas +-1,15 penuh/bawah +-1,7 3,4; batu kuil 2,1 +
    // lentera 1,05; formasi batu 1,5; tenda kemah segitiga
    // 1,5 di bidang z-2,2 diperlebar +-0,2, tinggi ikut
    // lereng segitiganya (bukan rata di tepi rendah)
    for &(cx, cz, base, kind) in interest {
        let (dx, dz) = (px - cx, pz - cz);
        match kind {
            IP_KUIL => {
                for (sx, sz, hh) in SHRINE_STONES {
                    if (dx - sx).abs() <= 0.32
                        && (dz - sz).abs() <= 0.3 {
                        top = top.max(base + hh);
                    }
                }
                if dx.abs() <= 0.3
                    && (0.72..=1.32).contains(&dz) {
                    top = top.max(base + 1.05); // lentera
                }
            }
            IP_BATU => {
                for (sx, sz, hh) in ROCK_FORM {
                    if (dx - sx).abs() <= 0.45
                        && (dz - sz).abs() <= 0.4 {
                        top = top.max(base + hh);
                    }
                }
            }
            IP_KEMAH => {
                if (-1.8..=0.2).contains(&dx)
                    && (-2.4..=-2.0).contains(&dz) {
                    let hh = CAMP_TENT_TOP
                        * (1.0 - (dx + 0.8).abs()).max(0.0);
                    top = top.max(base + hh);
                }
            }
            _ => { // rumpun
                if dx.abs() <= 1.7 && dz.abs() <= 1.7 {
                    top = top.max(base + if dx.abs() <= 1.15
                        && dz.abs() <= 1.15 {
                        RUMPUN_TOP
                    } else { 3.4 });
                }
            }
        }
    }
    // spanduk pasar/alun-alun: tiang 3,1 di px+-2,6,
    // kain melayang menjorok keluar (band; kibaran FX
    // <=0,26 masuk margin sinar 0,45)
    for &(mx, my, base) in market {
        let z = my + MARKET_BANNER_Z;
        for side in [-1.0f32, 1.0] {
            let bx = mx + side * MARKET_BANNER_OFF;
            // tiang 0,1 + kain tipis diperlebar +-0,2
            if (bx - 0.25..=bx + 0.25).contains(&px)
                && (z - 0.25..=z + 0.25).contains(&pz) {
                top = top.max(base + MARKET_BANNER_TOP);
            }
            let (x0, x1) = (bx.min(bx + side * MARKET_BANNER_LEN),
                            bx.max(bx + side * MARKET_BANNER_LEN));
            if (x0..=x1).contains(&px)
                && (z - 0.26..=z + 0.26).contains(&pz) {
                band = band_merge(band,
                    base + MARKET_BANNER_BAND.0,
                    base + MARKET_BANNER_BAND.1);
            }
        }
    }
    // tiang+layar perahu dari pos/dir gambarnya
    if let Some((pos, dir)) = boat {
        if let Some((lo, hi)) = boat_sail_band(pos, dir, px, pz) {
            band = band_merge(band, lo, hi);
        }
    }
    // lampu/lapak/spanduk desa: kepala/tenda/kain menjorok
    // ke tile tetangga, jadi pindai 3x3 tile di sekitar
    // titik (predikat hash dulu, murah)
    let (tx, ty) = (px.floor() as i32, pz.floor() as i32);
    for ny in ty - 1..=ty + 1 {
        for nx in tx - 1..=tx + 1 {
            if let Some((lx, lz)) = lamp_pos(w, nx, ny) {
                if (lx - 0.24..=lx + 0.38).contains(&px)
                    && (lz - 0.24..=lz + 0.38).contains(&pz) {
                    top = top.max(w.height_at(nx, ny) + LAMP_TOP);
                }
            }
            let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter().any(|&(ddx, ddy)|
                    w.tile(nx + ddx, ny + ddy) != TK_PLAZA);
            if let Some((x, z)) =
                plaza_stall_base(w, nx, ny, edge) {
                // tenda miring 2,02..2,42: pakai bubungan
                // (konservatif <=0,4 di tepi selatan)
                if (x - 0.7..=x + 1.7).contains(&px)
                    && (z - 0.05..=z + 1.15).contains(&pz) {
                    top = top.max(w.height_at(nx, ny)
                                  + STALL_TOP);
                }
            }
            if let Some((x, z, bx)) =
                village_banner_base(w, nx, ny) {
                let base = w.height_at(nx, ny);
                // tiang 0,12 + kain tipis diperlebar +-0,2
                if (x + 0.24..=x + 0.76).contains(&px)
                    && (z + 0.24..=z + 0.76).contains(&pz) {
                    top = top.max(base + VILLAGE_BANNER_TOP);
                }
                let (x0, x1) = ((x + 0.56).min(bx),
                                (x + 0.56).max(bx));
                if (x0..=x1).contains(&px)
                    && (z + 0.24..=z + 0.76).contains(&pz) {
                    band = band_merge(band,
                        base + VILLAGE_BANNER_BAND.0,
                        base + VILLAGE_BANNER_BAND.1);
                }
            }
            // papan arah 1,5: papan x+0,05..0,95 tipis
            // z+0,42..0,58 diperlebar +-0,2 di z
            if let Some((x, z)) = path_sign_base(w, nx, ny) {
                if (x + 0.05..=x + 0.95).contains(&px)
                    && (z + 0.22..=z + 0.78).contains(&pz) {
                    top = top.max(w.height_at(nx, ny)
                                  + SIGN_TOP);
                }
            }
            // rak jemur 1,38: tiang/palang/kain x+0,08..0,92
            // tipis z+0,46..0,56 diperlebar +-0,2 di z
            if let Some((x, z)) =
                village_drying_base(w, nx, ny) {
                if (x + 0.08..=x + 0.92).contains(&px)
                    && (z + 0.26..=z + 0.76).contains(&pz) {
                    top = top.max(w.height_at(nx, ny)
                                  + DRYING_RACK_TOP);
                }
            }
        }
    }
    (top, band)
}
// tinggi penghalang kamera di titik sinar (meter absolut)
// dari daftar prefilter sinar: tanah/tebing heightfield,
// bangunan footprint diperluas (overhang/cerobong/menara/
// teras), sumur 1,88, prop_top, pohon tree_top termasuk
// kanopi kotak 5x5. cache tile pohon per sinar.
#[allow(clippy::too_many_arguments)]
fn cam_obstacle_lists(w: &PcgWorld,
                      buildings: &[(Building, bool)],
                      gates: &[(f32, f32, f32)],
                      interest: &[(f32, f32, f32, u8)],
                      market: &[(f32, f32, f32)],
                      lighthouse: Option<(i32, i32)>,
                      boat: Option<(Vec2, Vec2)>,
                      shops: &[Building], px: f32, pz: f32,
                      cache: &mut Vec<(i32, i32, f32, f32)>)
    -> (f32, Option<(f32, f32)>) {
    let (tx, ty) = (px.floor() as i32, pz.floor() as i32);
    let mut top = w.surf_y(tx, ty) + match w.tile(tx, ty) {
        TK_FENCE => 1.2,
        TK_WELL => WELL_ROOF_TOP + 0.02,
        _ => 0.0,
    };
    // tile bangunan/sumur tetangga: overhang menjorok ke
    // titik ini walau tile titik bukan bangunan; baris
    // ty-2 ikut karena teras (1,15) + tenda warung (1,05)
    // mencapai tile selatan KEDUA dari footprint
    let mut near_building = false;
    for ny in ty - 2..=ty + 1 {
        for nx in tx - 1..=tx + 1 {
            match w.tile(nx, ny) {
                TK_HOUSE | TK_LANDMARK | TK_CAMPUS =>
                    near_building = true,
                // atap sumur menjorok 0,05 ke tile sebelah
                TK_WELL if (nx as f32 - 0.05..=nx as f32 + 1.05)
                        .contains(&px)
                    && (ny as f32 + 0.2..=ny as f32 + 0.8)
                        .contains(&pz) =>
                    top = top.max(w.surf_y(nx, ny)
                                  + WELL_ROOF_TOP + 0.02),
                _ => {}
            }
        }
    }
    if near_building {
        // hanya bangunan daftar kecil yang footprint-nya
        // menyentuh area titik; alas = height_at pusatnya
        let mut any_data = false;
        for (b, is_shop) in buildings {
            if b.x >= tx + 2 || b.x + b.w <= tx - 1
                || b.y >= ty + 2 || b.y + b.h <= ty - 2 {
                continue;
            }
            any_data = true;
            if let Some(extra) =
                building_top_extra(b, *is_shop, px, pz) {
                top = top.max(w.height_at(b.x + b.w / 2,
                                          b.y + b.h / 2)
                              + extra);
            }
        }
        if !any_data {
            // tile bangunan tanpa data: tinggi rata tertinggi
            // per jenis di footprint tile diperluas overhang
            for ny in ty - 2..=ty + 1 {
                for nx in tx - 1..=tx + 1 {
                    let flat = match w.tile(nx, ny) {
                        TK_HOUSE => HOUSE_TOP,
                        TK_CAMPUS => CAMPUS_TOP,
                        // menara tertinggi wall maks 4,8+4,96
                        TK_LANDMARK => 9.8,
                        _ => continue,
                    };
                    if (nx as f32 - HOUSE_ROOF_OV
                        ..=nx as f32 + 1.0 + HOUSE_ROOF_OV)
                            .contains(&px)
                        && (ny as f32 - HOUSE_ROOF_OV
                            ..=ny as f32 + 1.0 + HOUSE_ROOF_OV)
                            .contains(&pz) {
                        top = top.max(w.surf_y(nx, ny) + flat);
                    }
                }
            }
        }
    }
    let (prop, band) = prop_top(w, gates, interest, market,
                                lighthouse, boat, px, pz);
    top = top.max(prop);
    for ny in ty - 2..=ty + 2 {
        for nx in tx - 2..=tx + 2 {
            if w.tile(nx, ny) != TK_TREE { continue; }
            let (dx, dz) = (px - (nx as f32 + 0.5),
                            pz - (ny as f32 + 0.5));
            // kanopi terlebar beringin 2,3: di luar itu
            // spesies tidak perlu dihitung sama sekali
            if dx.abs() > CANOPY_R_MAX || dz.abs() > CANOPY_R_MAX {
                continue;
            }
            // cache sebelum tree_species: spesies sekali per
            // tile pohon per sinar, bukan per titik sampel
            let (t, r) = match cache.iter()
                .find(|&&(cx, cy, _, _)| cx == nx && cy == ny) {
                Some(&(_, _, t, r)) => (t, r),
                None => {
                    let h = hash2(nx, ny);
                    let sp = tree_species(w, shops, nx, ny);
                    let t = w.surf_y(nx, ny) + tree_top(sp, h);
                    let r = tree_canopy_r(sp, h);
                    cache.push((nx, ny, t, r));
                    (t, r)
                }
            };
            // kanopi kotak tree(): sudut ikut, bukan lingkaran
            if dx.abs() <= r && dz.abs() <= r {
                top = top.max(t);
            }
        }
    }
    (top, band)
}
// uji satu titik (tes + pembanding brute-force prefilter):
// daftar dibangun untuk segmen titik itu sendiri, hasil
// sama dengan jalur sinar di titik yang sama
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn cam_obstacle_top(w: &PcgWorld,
                    shops: &[Building], pois: &[Poi],
                    boat: Option<(Vec2, Vec2)>,
                    px: f32, pz: f32,
                    cache: &mut Vec<(i32, i32, f32, f32)>)
    -> (f32, Option<(f32, f32)>) {
    let p = vec2(px, pz);
    let (buildings, gates, interest, market, lighthouse) =
        cam_ray_lists(w, shops, pois, p, p);
    cam_obstacle_lists(w, &buildings, &gates, &interest,
                       &market, lighthouse, boat, shops,
                       px, pz, cache)
}
// penghalang pertama sepanjang sinar fokus->kamera luar:
// sampel tiap 0,4 m mulai 0,2 m di 5 jalur (penghalang
// 0,9 m di belakang hero tertangkap, bukan terlewat
// karena sampel pertama lama 0,8 m + margin) (tengah
// +-0,6/+-1,2 m tegak lurus, menyempit ke fokus supaya
// pohon di samping hero tidak menarik kamera)
// supaya pohon sempit di tepi sinar tetap menarik kamera.
// focus = asal jalur kamera sungguhan (cam_pos = focus +
// offset), BUKAN target tatap focus+0,7: sinar dari target
// 0,7 m lebih tinggi melewatkan pita atas penghalang
// setinggi jalur kamera +-margin CAM_RAY_MARGIN 0,45
// (> shake maks 0,4: shake turun tidak menembus pita atas).
// Prefilter daftar kecil sekali per sinar (cam_ray_lists);
// boat pos/dir diteruskan supaya tiang/layar ikut menarik
// kamera. shortcut: aproksimasi tile, bukan mesh persis;
// naikkan ke raycast mesh bila pull-in terasa kasar di HP.
#[allow(clippy::too_many_arguments)]
pub(crate) fn cam_first_hit_outdoor(w: &PcgWorld, focus: Vec3,
                                    yaw: f32, pitch: f32,
                                    dist: f32,
                                    shops: &[Building],
                                    pois: &[Poi],
                                    boat: Option<(Vec2, Vec2)>)
    -> Option<f32> {
    let dir = cam_offset(yaw, pitch, 1.0);
    let side = vec3(yaw.cos(), 0.0, -yaw.sin());
    let end = focus + dir * dist;
    let (buildings, gates, interest, market, lighthouse) =
        cam_ray_lists(w, shops, pois,
                      vec2(focus.x, focus.z),
                      vec2(end.x, end.z));
    let mut cache: Vec<(i32, i32, f32, f32)> = Vec::new();
    if !dist.is_finite() || dist <= 0.0 { return None; }
    let mut d = 0.2f32;
    loop {
        // sampel akhir di-clamp ke dist: celah sesudah
        // sampel 0,4 terakhir (21,6..21,74 luar, 10,8..
        // 10,93 interior) tidak boleh melewatkan dinding
        // tepat di posisi kamera akhir
        let dd = d.min(dist);
        let taper = dd / dist;
        for off in [Vec3::ZERO, side * 0.6 * taper,
                    side * -0.6 * taper, side * 1.2 * taper,
                    side * -1.2 * taper] {
            let p = focus + dir * dd + off;
            let (top, band) = cam_obstacle_lists(
                w, &buildings, &gates, &interest, &market,
                lighthouse, boat, shops, p.x, p.z, &mut cache);
            // tanah datar setinggi fokus bukan penghalang:
            // sampel 0,2 m di atas tanah tidak boleh kena
            // margin tanahnya sendiri (Orbit fokus tanah);
            // puncak di atas fokus tetap kena margin shake
            if p.y < top
                || (top > focus.y + 0.05
                    && p.y < top + CAM_RAY_MARGIN)
                || band.map_or(false, |(lo, hi)|
                    p.y > lo - CAM_RAY_MARGIN
                    && p.y < hi + CAM_RAY_MARGIN) {
                return Some(dd);
            }
        }
        if d >= dist { break; }
        d += 0.4;
    }
    None
}
// tinggi interior bersama interior_mesh + penghalang kamera
pub(crate) const IN_WALL_NORTH_H: f32 = 2.6;
pub(crate) const IN_WALL_SOUTH_H: f32 = 0.85; // cutaway
pub(crate) const IN_WALL_SIDE_H: f32 = 1.7;
pub(crate) const IN_PROP_LOW_H: f32 = 0.85;
pub(crate) const IN_PROP_HIGH_H: f32 = 1.55;
pub(crate) const IN_WARDROBE_H: f32 = 2.05; // lemari pakaian
pub(crate) const IN_DOOR_POST_H: f32 = 2.05; // tiang pintu
pub(crate) const IN_DOOR_HEADER_H: f32 = 2.22; // ambang pintu
pub(crate) const IN_STAIR_TOP_H: f32 = 1.12; // tepi emas tangga
// penghalang interior: dinding/perabot per tile ruangan
// (focus asal jalur kamera, bukan target focus+0,5: sama
// seperti luar, pita atas partisi tidak boleh terlewat;
// tinggi sama interior_mesh: utara 2,6, selatan cutaway,
// sisi/partisi 1,7, perabot 0,85/1,55 aproksimasi 1,55,
// lemari 2,05 + tiang/ambang pintu 2,05/2,22 + tangga
// 1,12 dari konstanta bersama interior_mesh). shop =
// warung (tanpa lemari, sama syarat interior_mesh).
// Hanya tile DI DALAM ruangan yang diuji: tile luar ruangan
// bukan dinding (dulu tile() luar = IN_WALL dan ty di
// selatan ruangan jatuh ke cabang 1,7, jadi berdiri di
// keset menatap utara kamera tertarik masuk seolah ada
// dinding 1,7 m di luar selatan padahal cutaway terbuka).
// cam_pos akhir di dalam tile IN_WALL/IN_PROP ruangan di
// bawah tinggi tile itu diangkat ke tinggi+0,05 (selatan
// cutaway 0,85 -> 0,9 persis): pull-in lantai 0,55 bisa
// mendaratkan kamera DI DALAM dinding selatan (y~0,28),
// dinding barat/sisi/partisi 1,7, utara 2,6, atau perabot
// tinggi 1,55, bukan di luarnya. Lemari pakaian rumah
// lantai 0 non-warung (persegi wardrobe_pos +-0,45/+-0,35,
// syarat sama interior_mesh/cam_first_hit_interior) bukan
// tile: kamera akhir di dalam persegi itu di bawah 2,05
// diangkat ke 2,10. Tile di luar ruangan
// bukan dinding (kamera jarak penuh di selatan ruangan
// utuh); keset/lantai bukan penghalang, tidak diangkat.
pub(crate) fn interior_cam_lift(interior: &Interior,
                                cam_pos: Vec3,
                                shop: bool) -> Vec3 {
    let (tx, ty) = (cam_pos.x.floor() as i32,
                    cam_pos.z.floor() as i32);
    if !(0..interior.w).contains(&tx)
        || !(0..interior.h).contains(&ty) {
        return cam_pos;
    }
    let mut h = match interior.tile(tx, ty) {
        IN_WALL => if ty == 0 { IN_WALL_NORTH_H }
                   else if ty == interior.h - 1 {
                       IN_WALL_SOUTH_H
                   } else { IN_WALL_SIDE_H },
        IN_PROP => IN_PROP_HIGH_H,
        _ => 0.0,
    };
    if !shop && interior.floor == 0
        && interior.building.kind == TK_HOUSE {
        let (rx, rz) = interior.wardrobe_pos();
        if (rx - 0.45..=rx + 0.45).contains(&cam_pos.x)
            && (rz - 0.35..=rz + 0.35).contains(&cam_pos.z) {
            h = h.max(IN_WARDROBE_H);
        }
    }
    if cam_pos.y < h {
        // 0,85+0,05 float != 0,9 persis: selatan tetap 0,9
        let lift = if h == IN_WALL_SOUTH_H { 0.9 }
                   else { h + 0.05 };
        vec3(cam_pos.x, lift, cam_pos.z)
    } else { cam_pos }
}
pub(crate) fn cam_first_hit_interior(interior: &Interior,
                                     focus: Vec3, yaw: f32,
                                     pitch: f32, dist: f32,
                                     shop: bool)
    -> Option<f32> {
    let dir = cam_offset(yaw, pitch, 1.0);
    if !dist.is_finite() || dist <= 0.0 { return None; }
    let mut d = 0.2f32;
    loop {
        // sampel akhir di-clamp ke dist, sama seperti luar:
        // dinding di celah sesudah sampel 0,4 terakhir
        // (10,8..10,93) tetap tertangkap di kamera akhir
        let dd = d.min(dist);
        let p = focus + dir * dd;
        let (tx, ty) = (p.x.floor() as i32, p.z.floor() as i32);
        let inside = (0..interior.w).contains(&tx)
            && (0..interior.h).contains(&ty);
        let mut top = if !inside { 0.0 } else {
            match interior.tile(tx, ty) {
                // selatan cutaway 0,85: kamera memang di luar
                // menatap lewat di atasnya, tidak menarik
                // pull-in (margin saja yang menyentuhnya)
                IN_WALL => if ty == 0 { IN_WALL_NORTH_H }
                           else if ty == interior.h - 1 { 0.0 }
                           else { IN_WALL_SIDE_H },
                IN_PROP => IN_PROP_HIGH_H,
                // undakan tertinggi tile ini (rumus mesh);
                // tepi emas ty=2 mencapai IN_STAIR_TOP_H
                IN_STAIR => (0.30 + (4 - ty).max(0) as f32
                             * 0.30).max(if ty == 2 {
                                 IN_STAIR_TOP_H } else { 0.0 }),
                _ => 0.0,
            }
        };
        let mut band = None;
        if interior.floor == 0 {
            // tiang + ambang pintu selatan (di luar tile
            // ruangan sebagian: z h-0,12..h+0,06); ambang
            // melayang: band IN_DOOR_POST_H..HEADER, sinar
            // di bawahnya lewat pintu bebas (keset yaw 0).
            // Persegi tipis (tiang 0,18, z 0,18 < langkah
            // sampel 0,4) diperlebar +-0,2 kedua sumbu.
            let mat = interior.mat_tile();
            let hz = interior.h as f32;
            if (hz - 0.32..=hz + 0.26).contains(&p.z) {
                if (mat.0 as f32 - 0.15..=mat.0 as f32 + 1.15)
                        .contains(&p.x) {
                    band = Some((IN_DOOR_POST_H,
                                 IN_DOOR_HEADER_H));
                }
                for sgn in [-1.0f32, 1.0] {
                    let px = mat.0 as f32 + 0.5 + sgn * 0.55;
                    if (px - 0.29..=px + 0.29).contains(&p.x) {
                        top = top.max(IN_DOOR_POST_H);
                    }
                }
            }
            // lemari pakaian rumah (bukan warung)
            if !shop && interior.building.kind == TK_HOUSE {
                let (rx, rz) = interior.wardrobe_pos();
                if (rx - 0.45..=rx + 0.45).contains(&p.x)
                    && (rz - 0.35..=rz + 0.35).contains(&p.z) {
                    top = top.max(IN_WARDROBE_H);
                }
            }
        }
        if (top > 0.0 && p.y < top + CAM_RAY_MARGIN)
            || band.map_or(false, |(lo, hi)|
                p.y > lo - CAM_RAY_MARGIN
                && p.y < hi + CAM_RAY_MARGIN) {
            return Some(dd);
        }
        if d >= dist { break; }
        d += 0.4;
    }
    None
}
// jangkauan tanah terlihat dari fokus (meter): (setengah lebar
// sudut atas, utara, selatan) untuk aspect layar tertentu.
// Murni, dites: cakupan cache/build chunk 7x7 harus
// menutup utara/selatan ini, skirt tanah menutup sudut
// timur/barat dan horizon sampai melewati fog far.
#[cfg(test)]
pub(crate) fn view_ground_extent(aspect: f32) -> (f32, f32, f32) {
    let pitch = (CAM_H / CAM_BACK).atan(); // sudut turun kamera
    let half = (CAM_FOVY / 2.0).to_radians();
    let north = CAM_H / (pitch - half).tan() - CAM_BACK;
    let south = CAM_BACK - CAM_H / (pitch + half).tan();
    // sudut atas: ray menyamping sejauh tanah utara
    let dist = (CAM_H * CAM_H
        + (north + CAM_BACK) * (north + CAM_BACK)).sqrt();
    let half_x = dist * half.tan() * aspect;
    (half_x, north, south)
}
pub(crate) const SKIRT_R: f32 = 96.0; // radius skirt tanah anti-langit
const SKY: Color = Color::new(0.41, 0.66, 0.84, 1.0);

// ---- builder mesh murni (tanpa GPU: bisa dites) ----
// Vertex platform: posisi meter (x timur, y atas, z selatan =
// tile y), uv sel atlas, warna = arsiran sisi/bayangan palsu.
#[derive(Default)]
pub(crate) struct MeshData {
    pub(crate) vertices: Vec<Vertex>,
    pub(crate) indices: Vec<u16>,
    // quad yang dibuang cap batch: tes chunk wajib 0, cap tidak
    // boleh memotong mesh diam-diam (hanya dibaca tes)
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) dropped_quads: usize,
}
// Flag material per quad (normal.w ke GPU): 0 unlit/tidak
// cast (FX, glow, api), 1 lit+cast, 2 lit+cast+specular
// (logam/gem/slime), 3 lit tanpa cast, 4 lit+specular
// tanpa cast (air, kilau animasi), 5 lit+cast+go yang
// angin (daun/semak/bunga), 6 lit+cast+emissive malam
// (jendela/lampu). Teknik padanan orisinal terinspirasi
// kategori shader resource pack (waving foliage/emissive/
// fancier water); tidak ada aset/kode pack yang dipakai
// (lisensi pack tidak disertakan di ZIP). Tint
// transparan/HDR = efek, bukan permukaan.
pub(crate) fn material_flag(forced: f32, cell: usize,
                            tint: Color) -> f32 {
    if forced < 0.5 { return 0.0; }
    if tint.a < 0.99 || tint.r.max(tint.g).max(tint.b) > 1.45 {
        return 0.0;
    }
    let name = match cell {
        TX_FLAME => "flame", TX_EMBER => "ember",
        TX_WATER => "water", TX_FALLS => "falls",
        TX_BLADE => "blade", TX_GEM => "gem",
        TX_SHIELD => "shield", TX_GOLDTRIM => "goldtrim",
        TX_SLIME => "slime", TX_LEAF => "leaf",
        TX_LEAF_LIGHT => "leaf_light",
        TX_TEAK_LEAF => "teak_leaf", TX_PINE_LEAF => "pine_leaf",
        TX_MANGO_LEAF => "mango_leaf",
        TX_BAMBOO_LEAF => "bamboo_leaf", TX_BUSH => "bush",
        TX_FLOWER => "flower", TX_TUFT => "tuft",
        TX_CROP => "crop", TX_WINDOW => "window",
        TX_WINDOW_SHUTTER => "window_shutter",
        TX_WINDOW_ARCH => "window_arch",
        _ => return 1.0,
    };
    flag_for_name(name).unwrap_or(1.0)
}
struct B {
    v: Vec<Vertex>,
    i: Vec<u16>,
    // offset elevasi aktif: semua geometri relatif tanah tile/
    // entitas digeser setinggi heightfield tanpa menulis ulang
    // tiap literal y. Wajib direset pemakai sesudah objeknya.
    y_off: f32,
    // pengali alpha geometri berikut (fade hero pull-in
    // dekat + layar perahu oklusi); 1 = opak biasa.
    // Pemakai wajib mengembalikan ke 1 sesudah objeknya.
    alpha_mul: f32,
    dropped: usize,
    // flag material paksa untuk quad berikut (0 unlit/FX);
    // 1 = otomatis dari sel+tint di quad_uv/tri.
    flag: f32,
}

impl B {
    fn new() -> B { B { v: Vec::new(), i: Vec::new(), y_off: 0.0, alpha_mul: 1.0, dropped: 0, flag: 1.0 } }
    fn clear(&mut self) { self.v.clear(); self.i.clear(); self.y_off = 0.0; self.alpha_mul = 1.0; self.dropped = 0; self.flag = 1.0; }
    // quad 4 sudut urutan melingkar; uv sel atlas (flip = cermin
    // horizontal untuk hadap kiri billboard)
    fn quad(&mut self, p: [Vec3; 4], cell: usize, tint: Color) {
        self.quad_uv_cell(p, cell_uv(cell), tint, cell);
    }
    fn quad_uv(&mut self, p: [Vec3; 4], uv: (f32, f32, f32, f32),
               tint: Color) {
        self.quad_uv_cell(p, uv, tint, usize::MAX);
    }
    fn quad_uv_cell(&mut self, p: [Vec3; 4],
                    uv: (f32, f32, f32, f32), tint: Color,
                    cell: usize) {
        // cap batch 60k (< u16): lewati quad ekor daripada
        // batch lama memotong mesh di tengah
        if self.v.len() + 4 > BATCH_VERT_CAP {
            self.dropped += 1;
            return;
        }
        let tint = Color::new(tint.r, tint.g, tint.b,
                              tint.a * self.alpha_mul);
        let base = self.v.len() as u16;
        let uvs = [(uv.0, uv.3), (uv.2, uv.3), (uv.2, uv.1), (uv.0, uv.1)];
        let n = (p[1] - p[0]).cross(p[2] - p[1])
            .normalize_or_zero();
        let flag = material_flag(self.flag, cell, tint);
        for k in 0..4 {
            let q = vec3(p[k].x, p[k].y + self.y_off, p[k].z);
            let mut vtx = Vertex::new2(q, vec2(uvs[k].0, uvs[k].1), tint);
            vtx.normal = vec4(n.x, n.y, n.z, flag);
            self.v.push(vtx);
        }
        self.i.extend_from_slice(&[base, base + 1, base + 2,
                                   base, base + 2, base + 3]);
    }
    fn tri(&mut self, p: [Vec3; 3], cell: usize, tint: Color) {
        if self.v.len() + 3 > BATCH_VERT_CAP {
            self.dropped += 1;
            return;
        }
        let tint = Color::new(tint.r, tint.g, tint.b,
                              tint.a * self.alpha_mul);
        let base = self.v.len() as u16;
        let uv = cell_uv(cell);
        let uvs = [(uv.0, uv.3), (uv.2, uv.3), ((uv.0 + uv.2) * 0.5, uv.1)];
        let n = (p[1] - p[0]).cross(p[2] - p[1])
            .normalize_or_zero();
        let flag = material_flag(self.flag, cell, tint);
        for k in 0..3 {
            let q = vec3(p[k].x, p[k].y + self.y_off, p[k].z);
            let mut vtx = Vertex::new2(q, vec2(uvs[k].0, uvs[k].1), tint);
            vtx.normal = vec4(n.x, n.y, n.z, flag);
            self.v.push(vtx);
        }
        self.i.extend_from_slice(&[base, base + 1, base + 2]);
    }
    // kotak voxel: sel per sisi (atas, selatan, utara, timur,
    // barat, bawah) + arsiran cahaya kiri-atas konsisten ART.md
    fn bx(&mut self, x0: f32, y0: f32, z0: f32, x1: f32, y1: f32,
          z1: f32, cells: [usize; 6], tint: Color) {
        self.bx_faces(x0, y0, z0, x1, y1, z1, cells, tint,
                      [true; 5]);
    }
    // sisa AO pixel sangat tipis; arah cahaya utama sekarang
    // diffuse normal + shadow map sungguhan di shader, jadi
    // arsiran bakar lama (0,62..1,0) dikurangi agar tidak
    // dobel-gelap.
    // faces = [atas, selatan, utara, timur, barat]; bawah tidak
    // pernah digambar (kamera miring, hemat vertex).
    #[allow(clippy::too_many_arguments)]
    fn bx_faces(&mut self, x0: f32, y0: f32, z0: f32, x1: f32,
                y1: f32, z1: f32, cells: [usize; 6], tint: Color,
                faces: [bool; 5]) {
        let sh = |f: f32| Color::new(tint.r * f, tint.g * f,
                                      tint.b * f, tint.a);
        if faces[0] { // atas
            self.quad([vec3(x0, y1, z1), vec3(x1, y1, z1),
                       vec3(x1, y1, z0), vec3(x0, y1, z0)],
                      cells[0], sh(1.0));
        }
        if faces[1] { // selatan (menghadap kamera)
            self.quad([vec3(x0, y0, z1), vec3(x1, y0, z1),
                       vec3(x1, y1, z1), vec3(x0, y1, z1)],
                      cells[1], sh(0.97));
        }
        if faces[2] { // utara
            self.quad([vec3(x1, y0, z0), vec3(x0, y0, z0),
                       vec3(x0, y1, z0), vec3(x1, y1, z0)],
                      cells[2], sh(0.88));
        }
        if faces[3] { // timur
            self.quad([vec3(x1, y0, z1), vec3(x1, y0, z0),
                       vec3(x1, y1, z0), vec3(x1, y1, z1)],
                      cells[3], sh(0.93));
        }
        if faces[4] { // barat
            self.quad([vec3(x0, y0, z0), vec3(x0, y0, z1),
                       vec3(x0, y1, z1), vec3(x0, y1, z0)],
                      cells[4], sh(0.90));
        }
        let _ = cells[5];
    }
    // sprite pixel bidang silang (foliage alpha): 2 quad tegak
    // menyilang, jauh lebih murah dari kubus dan terbaca pixel
    // art dari kamera miring (semak/rumpun/bunga/daun bambu).
    fn cross(&mut self, cx: f32, y0: f32, cz: f32, w: f32,
             h: f32, cell: usize, tint: Color) {
        debug_assert!(cell_has_alpha(cell), "cross = sel alpha");
        let hw = w / 2.0;
        self.quad([vec3(cx - hw, y0, cz), vec3(cx + hw, y0, cz),
                   vec3(cx + hw, y0 + h, cz), vec3(cx - hw, y0 + h, cz)],
                  cell, tint);
        self.quad([vec3(cx, y0, cz - hw), vec3(cx, y0, cz + hw),
                   vec3(cx, y0 + h, cz + hw), vec3(cx, y0 + h, cz - hw)],
                  cell, shade(tint, 0.86));
    }
}
impl B {
    // Shadow palsu lama (quad gelap di tanah) DIHAPUS:
    // bayangan sekarang shadow map directional sungguhan
    // (wgpu_render). Fungsi dipertahankan sebagai no-op
    // supaya pemanggil lama tidak perlu diubah massal;
    // contact grounding tidak diperlukan karena shadow map
    // + ambient hemisphere sudah menambatkan kaki.
    fn shadow_dir(&mut self, _cx: f32, _cz: f32, _rx: f32,
                  _rz: f32, _dx: f32, _dz: f32,
                  _strength: f32) {}
    fn contact(&mut self, _cx: f32, _cz: f32, _rx: f32,
               _rz: f32) {}
    // kotak satu sel semua sisi
    fn cube(&mut self, x0: f32, y0: f32, z0: f32, x1: f32, y1: f32,
            z1: f32, cell: usize, tint: Color) {
        self.bx(x0, y0, z0, x1, y1, z1, [cell; 6], tint);
    }
    // bidang atas datar satu tile (tanah)
    fn top(&mut self, tx: i32, ty: i32, y: f32, cell: usize, tint: Color) {
        let (x, z) = (tx as f32, ty as f32);
        self.quad([vec3(x, y, z + 1.0), vec3(x + 1.0, y, z + 1.0),
                   vec3(x + 1.0, y, z), vec3(x, y, z)], cell, tint);
    }
}

fn shade(c: Color, f: f32) -> Color {
    Color::new(c.r * f, c.g * f, c.b * f, c.a)
}

// ---- bahasa platform (2026-12-13): tanah/air/daratan tinggi
// harus terbaca sekilas. Semua keputusan warna di fungsi murni
// ini, dibakar ke mesh chunk (tanpa alokasi per frame); minimap
// memakai band yang sama (pcg::minimap_rgba).
// Band hipsometrik per level elevasi (0,45 m/level): dataran
// rendah hangat terang -> tengah netral -> dataran tinggi sejuk
// -> gunung biru-abu pucat -> puncak hampir putih biru. Hue
// bergeser (Codixel), bukan sekadar terang-gelap: di bawah
// overlay malam 0,60 + tanah basah hujan, urutan nilai + suhu
// warna tetap membedakan band.
pub(crate) fn elev_band_tint(level: i32) -> Color {
    // tabel tunggal di pcg::elev_band (minimap membaca yang sama)
    let b = crate::pcg::elev_band(level);
    Color::new(b[0], b[1], b[2], 1.0)
}
// Kelas muka sisi per pasangan tile dari beda level ke tetangga:
// <=2 teras tanah, 3-5 lereng scree terang hangat, >5 tebing
// strata gelap + lis terang di bibir atas. Ini bahasa visual per
// pasangan tile, BUKAN persis aturan gerak: gerak memakai rentang
// level di bawah kotak kaki (world::slope_range, bisa 2x2 tile),
// jadi muka Slope di satu sisi masih bisa terblokir tile lain di
// bawah kaki, dan sebaliknya.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum FaceClass { Terrace, Slope, Cliff }
pub(crate) fn face_class(drop_levels: i32) -> FaceClass {
    if drop_levels <= WALK_STEP_LEVELS { FaceClass::Terrace }
    else if drop_levels <= JUMP_STEP_LEVELS { FaceClass::Slope }
    else { FaceClass::Cliff }
}
// Drop dalam level dari beda permukaan nyata: ceil, bukan round.
// Air darat permukaannya dasar+0,32, jadi level 6 ke air beda
// 5,29 level dan level 3 beda 2,29: round menggesernya turun
// kelas (tebing->lereng, lereng->teras). Epsilon menjaga drop
// darat persis bilangan bulat tidak naik karena galat f32.
pub(crate) fn drop_levels(h: f32, nh: f32) -> i32 {
    ((h - nh) / HEIGHT_STEP - 0.001).ceil() as i32
}
// Tint air: laut per jarak ke darat alami (water_dist PCG,
// dangkal terang toska -> dalam biru tua; pulau ikut dangkal di
// tepinya), air darat tepi terang vs tengah gelap. Pita <6,
// 6-19, 20-54, >=55; nilai turun monoton (batas dites).
pub(crate) fn water_tint(sea_depth: Option<i32>, edge: bool) -> Color {
    match sea_depth {
        Some(d) if d < 6 => Color::new(0.88, 1.14, 1.36, 1.0),
        Some(d) if d < 20 => Color::new(0.62, 0.95, 1.34, 1.0),
        Some(d) if d < 55 => Color::new(0.40, 0.72, 1.26, 1.0),
        Some(_) => Color::new(0.22, 0.46, 1.06, 1.0),
        None if edge => Color::new(0.70, 0.98, 1.30, 1.0),
        None => Color::new(0.42, 0.74, 1.24, 1.0),
    }
}
// Inset permukaan jalan tanah per sisi (barat, timur, utara,
// selatan): footprint tile lebih lebar dari permukaan visual,
// sisanya bahu tanah biome (rumput/pasir/savana). Lebar visual =
// footprint - 2*inset: footprint 3 -> inset 0,3 = 2,4 m
// (konektor/jalan utama desa), 2 -> 0,2 = 1,6 m (gang), 1 ->
// 0,1 = 0,8 m (jalur puncak/jepitan), 4 -> 0,3 = 3,4 m (blob
// persimpangan, bukan kelas jalan). Sisi yang menempel jalan
// lain tidak di-inset (persimpangan menyatu).
pub(crate) fn path_insets(w: &PcgWorld, tx: i32, ty: i32)
    -> (f32, f32, f32, f32) {
    let is_path = |x: i32, y: i32| matches!(w.tile(x, y),
        TK_PATH | TK_PLAZA | TK_ROAD);
    let run = |dx: i32, dy: i32| {
        let mut n = 1;
        for s in [1, -1] {
            for k in 1..=4 {
                if is_path(tx + dx * k * s, ty + dy * k * s) { n += 1; }
                else { break; }
            }
        }
        n
    };
    let inset = |width: i32| match width {
        1 => 0.1, 2 => 0.2, _ => 0.3,
    };
    let (wx, wy) = (inset(run(1, 0)), inset(run(0, 1)));
    (if is_path(tx - 1, ty) { 0.0 } else { wx },
     if is_path(tx + 1, ty) { 0.0 } else { wx },
     if is_path(tx, ty - 1) { 0.0 } else { wy },
     if is_path(tx, ty + 1) { 0.0 } else { wy })
}
// sel + tint tanah per biome, cermin persis renderer 2D supaya
// palet tidak berubah saat toggle (create-game-assets: satu
// keluarga aset, satu palet)
fn ground_cell(biome: usize, tx: i32, ty: i32, level: i32)
    -> (usize, Color) {
    // Codixel: petak besar 16 m berkelompok (bukan checkerboard
    // 4 m bergantian yang terbaca papan catur), tint 24 m halus.
    // Lantai hutan gelap vs padang terang beda jelas; transisi
    // biome dibantu strip tepi + scatter per biome.
    let patch = hash2(tx.div_euclid(16), ty.div_euclid(16)) % 100;
    let tintf = [0.97f32, 1.0, 1.03, 0.99]
        [(hash2(tx.div_euclid(24), ty.div_euclid(24)) % 4) as usize];
    let band = elev_band_tint(level);
    let tint = |c: Color| Color::new(c.r * tintf * band.r,
        c.g * tintf * band.g, c.b * tintf * band.b, 1.0);
    // palet tanah per biome (Codixel: satu keluarga hue-shift,
    // beda nilai/suhu): hutan gelap sejuk, savana hangat kering,
    // pesisir pasir, bunga terang, desa aus, kampus rapi.
    match biome as u8 {
        BI_JATI => (if patch < 72 { TX_FOREST } else { TX_GRASS_DARK },
              tint(Color::new(0.92, 0.96, 0.90, 1.0))),
        BI_BAMBU | BI_MANGROVE => (TX_FOREST,
              tint(Color::new(0.90, 0.98, 0.88, 1.0))),
        BI_PINUS => (if patch < 60 { TX_FOREST } else { TX_GRASS_DARK },
              tint(Color::new(0.88, 0.96, 0.94, 1.0))),
        BI_SAWAH => (if patch < 30 { TX_GRASS_DARK } else { TX_GRASS },
              tint(Color::new(1.02, 1.00, 0.90, 1.0))),
        BI_SAVANA => (if patch < 45 { TX_GRASS } else { TX_DIRT },
              tint(Color::new(1.08, 0.98, 0.78, 1.0))),
        BI_BUNGA => (TX_GRASS, tint(Color::new(1.02, 1.02, 0.94, 1.0))),
        BI_PUNCAK => (TX_GRASS, tint(Color::new(1.10, 1.14, 1.18, 1.0))),
        BI_GUNUNG => (if patch < 65 { TX_GRASS_DARK } else { TX_FOREST },
              tint(Color::new(0.92, 0.98, 0.94, 1.0))),
        BI_SUNGAI | BI_DANAU => (TX_GRASS_DARK,
              tint(Color::new(0.92, 1.00, 0.92, 1.0))),
        BI_PESISIR => (TX_SAND, tint(Color::new(1.02, 0.98, 0.90, 1.0))),
        BI_DESA => (if patch < 35 { TX_WORN } else { TX_GRASS },
              tint(Color::new(1.00, 0.98, 0.94, 1.0))),
        BI_KAMPUS => (if patch < 20 { TX_GRASS_DARK } else { TX_GRASS },
              tint(Color::new(0.96, 1.00, 0.96, 1.0))),
        _ => (if patch < 24 { TX_GRASS_DARK } else { TX_GRASS },
              tint(WHITE)),
    }
}
// strip transisi tepi tile (dither pixel): rumput menempel
// jalan/air/sawah mendapat lis tanah/pasir tipis di sisi itu,
// batas permukaan tidak keras seperti potongan kertas
fn edge_strips(b: &mut B, w: &PcgWorld, tx: i32, ty: i32) {
    let (x, z) = (tx as f32, ty as f32);
    for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
        let n = w.tile(tx + dx, ty + dy);
        // bahu jalan: aspal bahu tanah lebar, plaza lis aus,
        // sawah pematang, air pasir (hierarki terbaca di tepi)
        let (cell, wd) = match n {
            TK_WATER => (TX_SAND, 0.30),
            TK_ROAD => (TX_DIRT, 0.30),
            // gang: bahu rumput digambar di tile gang sendiri
            // (path_insets), lis aus di sini jadi garis ganda
            TK_PLAZA => (TX_WORN, 0.20),
            TK_FIELD => (TX_DIRT, 0.25),
            // batas biome: strip dither warna biome tetangga,
            // transisi bertahap bukan potongan keras/checkerboard
            _ if w.biome_at(tx + dx, ty + dy) != w.biome_at(tx, ty)
                && w.tile(tx, ty) == TK_GRASS => {
                let cell = match w.biome_at(tx + dx, ty + dy) as u8 {
                    BI_PESISIR | BI_SAVANA => TX_SAND,
                    BI_JATI | BI_BAMBU | BI_PINUS | BI_MANGROVE =>
                        TX_FOREST,
                    BI_DESA | BI_KAMPUS => TX_WORN,
                    _ => TX_GRASS_DARK,
                };
                (cell, 0.20)
            }
            _ => continue,
        };
        let (x0, z0, x1, z1) = match (dx, dy) {
            (0, -1) => (x, z, x + 1.0, z + wd),
            (0, 1) => (x, z + 1.0 - wd, x + 1.0, z + 1.0),
            (-1, 0) => (x, z, x + wd, z + 1.0),
            _ => (x + 1.0 - wd, z, x + 1.0, z + 1.0),
        };
        b.quad([vec3(x0, 0.008, z0), vec3(x1, 0.008, z0),
                vec3(x1, 0.008, z1), vec3(x0, 0.008, z1)],
               cell, shade(WHITE, 0.96));
    }
}
pub(crate) fn rock_height(w: &PcgWorld, tx: i32, ty: i32) -> f32 {
    // elevasi nyata heightfield PCG (dulu dekorasi terpisah:
    // gunung terlihat tinggi tapi dunia datar + tidak bisa
    // dinaiki). Kini permukaan batu = tanah yang diinjak.
    w.height_at(tx, ty)
}
// sel muka tebing menurut ketinggian absolut: puncak terang,
// strata, band vegetasi, scree kaki (preview profil Codixel)
pub(crate) fn cliff_cell(hgt: f32, edge: bool) -> usize {
    // tebing rendah tetap strata gelap TX_CLIFF, bukan scree
    // terang milik lereng lompat (Slope): kelas terbaca dari
    // tekstur juga, bukan hanya lis bibir
    if hgt > 11.0 { TX_PEAK }
    else if hgt > 7.0 { TX_CLIFF }
    else if hgt > 4.0 { TX_CLIFF_VEG }
    else if edge { TX_CLIFF } else { TX_CLIFF_VEG }
}

// ---- spesies pohon (aset alam bervariasi, aturan geografi):
// bambu dekat air, jati tegakan hutan, pinus dataran tinggi,
// mangga pekarangan desa, beringin langka, trembesi payung,
// kelapa dataran rendah. Deterministik hash koordinat + sel
// kasar 24 m untuk tegakan (jati/bambu mengelompok, bukan acak
// per pohon). Murni: dites jumlah + aturan penempatan.
pub(crate) const SP_GENERIC: u8 = 0;
pub(crate) const SP_BAMBOO: u8 = 1;
pub(crate) const SP_TEAK: u8 = 2;
pub(crate) const SP_PINE: u8 = 3;
pub(crate) const SP_MANGO: u8 = 4;
pub(crate) const SP_BANYAN: u8 = 5;
pub(crate) const SP_RAIN: u8 = 6;
pub(crate) const SP_COCONUT: u8 = 7;

pub(crate) fn tree_species(w: &PcgWorld, shops: &[Building],
                           tx: i32, ty: i32) -> u8 {
    let biome = w.biome_at(tx, ty);
    let h = hash2(tx, ty);
    let stand = hash2(tx.div_euclid(24), ty.div_euclid(24)) % 100;
    let near_water = (-6..=6).any(|dy| (-6..=6).any(|dx| {
        w.tile(tx + dx, ty + dy) == TK_WATER
    }));
    let in_node = w.nodes.iter().any(|&(nx, ny, r)| {
        (tx - nx).pow(2) + (ty - ny).pow(2) <= (r + 8) * (r + 8)
    });
    let near_road = (-4..=4).any(|dy| (-4..=4).any(|dx| {
        matches!(w.tile(tx + dx, ty + dy), TK_ROAD | TK_PATH | TK_PLAZA)
    }));
    // bambu hanya rumpun tepi air; kelapa sisa tepi air selatan
    if near_water && biome != BI_PUNCAK as usize && stand < 55 {
        return SP_BAMBOO;
    }
    if near_water && ty > 60 && h % 2 == 0 { return SP_COCONUT; }
    match biome as u8 {
        BI_PUNCAK | BI_PINUS => SP_PINE,
        BI_GUNUNG => if h % 2 == 0 { SP_PINE } else { SP_GENERIC },
        BI_BAMBU | BI_MANGROVE =>
            if near_water { SP_BAMBOO } else { SP_GENERIC },
        BI_PESISIR => SP_COCONUT,
        BI_SAVANA | BI_BUNGA => SP_RAIN, // payung trembesi
        BI_JATI => { // hutan: tegakan jati, trembesi, beringin langka
            if stand < 30 { SP_TEAK }
            else if h % 61 == 0 { SP_BANYAN }
            else if h % 10 == 0 { SP_RAIN }
            else { SP_GENERIC }
        }
        _ => {
            // pekarangan desa mengikuti identitas: nelayan
            // kelapa/bambu, petani mangga, hutan jati/bambu,
            // gunung pinus, pasar/kampus trembesi peneduh
            if in_node && h % 53 == 0 { SP_BANYAN }
            else if in_node {
                let kind = node_at(w, tx, ty)
                    .map(|i| village_kind(w, i, shops));
                match kind {
                    Some(VK_NELAYAN) if h % 3 == 0 => SP_COCONUT,
                    Some(VK_NELAYAN) if h % 3 == 1 && near_water => SP_BAMBOO,
                    Some(VK_HUTAN) if h % 3 == 0 => SP_RAIN,
                    Some(VK_HUTAN) if h % 3 == 1 && near_water => SP_BAMBOO,
                    Some(VK_GUNUNG) if h % 3 == 0 => SP_RAIN,
                    Some(VK_PASAR | VK_KAMPUS) if h % 3 == 0 =>
                        SP_RAIN,
                    _ if h % 4 < 3 => SP_MANGO,
                    _ if h % 8 == 0 => SP_RAIN,
                    _ => SP_GENERIC,
                }
            }
            else if near_road && h % 8 == 0 { SP_RAIN }
            else { SP_GENERIC }
        }
    }
}

// alas daun overlay goyang kanopi per spesies (murni, dites
// terhadap rentang kanopi tree()): harus di dalam rentang
// daun spesies itu -- alas tetap 4,8 lama melayang di atas
// mangga (kanopi 2,0-4,7) dan tenggelam di batang jati/
// bambu/kelapa. v = variasi tinggi yang sama dengan tree().
pub(crate) fn canopy_y(sp: u8, h: u32) -> f32 {
    let v = (h % 5) as f32 * 0.22;
    match sp {
        SP_BAMBOO => 5.4 + v,        // daun silang 4,9+v..8,4+v
        SP_TEAK => 6.2 + v * 1.6,    // kanopi th..th+3,5, th=5,6+1,6v
        SP_PINE => 4.4 + v,          // tingkat th..th+4,9, th=2,6+v
        SP_MANGO => 3.0,             // kanopi 2,0..4,7
        SP_BANYAN => 4.2,            // kanopi 3,2..6,0
        SP_RAIN => 4.0,              // payung 3,6..5,2
        SP_COCONUT => 5.85 + v,      // pelepah/mahkota 5,85+v..6,65+v
        _ => 3.6 + v * 1.2,          // umum th..th+3,4, th=2,7+1,2v
    }
}

// pohon voxel pixel per spesies: siluet beda jelas dari kamera
// miring (bambu rumpun tinggi, jati batang lurus menjulang,
// pinus bertingkat, mangga bulat lebar, beringin akar gantung,
// trembesi payung datar, kelapa pelepah). Tinggi 5-11 m:
// pohon lebih tinggi dari rumah (permintaan user), orang 1,7 m.
fn tree(b: &mut B, w: &PcgWorld, shops: &[Building],
        tx: i32, ty: i32) {
    let h = hash2(tx, ty);
    let biome = w.biome_at(tx, ty);
    let (cx, cz) = (tx as f32 + 0.5, ty as f32 + 0.5);
    let v = (h % 5) as f32 * 0.22;
    let sp = tree_species(w, shops, tx, ty);
    let sc = tree_scale_sp(sp, h);
    let r = tree_canopy_r(sp, h);
    let top_h = tree_top(sp, h);
    b.contact(cx, cz, (r * 0.82).max(0.85), (r * 0.62).max(0.65));
    match sp {
        SP_BAMBOO => {
            for k in 0..5 {
                let a = k as f32 * 1.256 + (h % 7) as f32 * 0.2;
                let (ox, oz) = (a.cos() * 0.34 * sc, a.sin() * 0.34 * sc);
                let bh = (6.6 + v + (k % 3) as f32 * 0.8) * sc;
                let hw = 0.09 * sc.max(0.8);
                b.cube(cx + ox - hw, 0.0, cz + oz - hw,
                       cx + ox + hw, bh, cz + oz + hw,
                       TX_BAMBOO, WHITE);
                b.cross(cx + ox, bh - 1.7 * sc, cz + oz,
                        ((r - 0.34 * sc).max(0.5)) * 2.0, 1.9 * sc,
                        TX_BAMBOO_LEAF, WHITE);
            }
        }
        SP_TEAK => {
            let th = top_h - 3.5 * sc;
            let hw = 0.24 * sc;
            b.cube(cx - hw, 0.0, cz - hw, cx + hw, th,
                   cz + hw, TX_TEAK_BARK, WHITE);
            b.cube(cx - r, th, cz - r, cx + r, th + 1.5 * sc,
                   cz + r, TX_TEAK_LEAF, WHITE);
            b.cube(cx - r * 0.68, th + 1.5 * sc, cz - r * 0.68,
                   cx + r * 0.68, th + 2.7 * sc, cz + r * 0.68,
                   TX_TEAK_LEAF, shade(WHITE, 1.08));
            b.cube(cx - 0.5 * sc, th + 2.7 * sc, cz - 0.5 * sc,
                   cx + 0.5 * sc, top_h, cz + 0.5 * sc, TX_TEAK_LEAF,
                   shade(WHITE, 1.16));
        }
        SP_PINE => {
            let th = top_h - 4.9 * sc;
            let hw = 0.18 * sc;
            b.cube(cx - hw, 0.0, cz - hw, cx + hw, th + 1.2 * sc,
                   cz + hw, TX_TEAK_BARK, WHITE);
            for i in 0..4 {
                let f = i as f32;
                let wdt = (r - f * 0.30 * sc).max(0.32);
                let y = th + f * 1.25 * sc;
                b.cube(cx - wdt, y, cz - wdt, cx + wdt, y + 1.15 * sc,
                       cz + wdt, TX_PINE_LEAF,
                       shade(WHITE, 0.92 + f * 0.08));
            }
        }
        SP_MANGO => {
            let hw = 0.26 * sc;
            b.cube(cx - hw, 0.0, cz - hw, cx + hw, 2.2 * sc,
                   cz + hw, TX_WOOD, WHITE);
            b.cube(cx - r, 2.0 * sc, cz - r, cx + r, 3.6 * sc,
                   cz + r, TX_MANGO_LEAF, WHITE);
            b.cube(cx - r * 0.68, 3.6 * sc, cz - r * 0.68,
                   cx + r * 0.68, top_h, cz + r * 0.68,
                   TX_MANGO_LEAF, shade(WHITE, 1.10));
            for k in 0..4 {
                let a = k as f32 * 1.7 + (h % 5) as f32;
                cube_at(b, vec3(cx + a.cos() * r * 0.88, 2.35 * sc,
                                cz + a.sin() * r * 0.88),
                        0.22 * sc, TX_FIELD_GOLD,
                        Color::new(1.35, 0.92, 0.48, 1.0));
            }
        }
        SP_BANYAN => {
            let hw = 0.42 * sc;
            b.cube(cx - hw, 0.0, cz - hw, cx + hw, 3.4 * sc,
                   cz + hw, TX_TEAK_BARK, WHITE);
            b.cube(cx - r, 3.2 * sc, cz - r, cx + r, 4.9 * sc,
                   cz + r, TX_TEAK_LEAF, shade(WHITE, 0.94));
            b.cube(cx - r * 0.65, 4.9 * sc, cz - r * 0.65,
                   cx + r * 0.65, top_h, cz + r * 0.65,
                   TX_TEAK_LEAF, shade(WHITE, 1.06));
            for k in 0..6 {
                let a = k as f32 * 1.047 + 0.4;
                let (ox, oz) = (a.cos() * r * 0.80, a.sin() * r * 0.80);
                b.cube(cx + ox - 0.07, 0.0, cz + oz - 0.07,
                       cx + ox + 0.07, 3.3 * sc, cz + oz + 0.07,
                       TX_WOOD, shade(WHITE, 0.82));
            }
        }
        SP_RAIN => {
            let hw = 0.28 * sc;
            b.cube(cx - hw, 0.0, cz - hw, cx + hw, 3.6 * sc,
                   cz + hw, TX_WOOD, WHITE);
            b.cube(cx - r, 3.6 * sc, cz - r, cx + r, 4.5 * sc,
                   cz + r, TX_LEAF_LIGHT, WHITE);
            b.cube(cx - r * 0.64, 4.5 * sc, cz - r * 0.64,
                   cx + r * 0.64, top_h, cz + r * 0.64,
                   TX_LEAF_LIGHT, shade(WHITE, 1.10));
        }
        SP_COCONUT => {
            let hw = 0.17 * sc;
            let top = top_h - 1.05 * sc;
            b.cube(cx - hw, 0.0, cz - hw, cx + hw, top,
                   cz + hw, TX_WOOD, Color::new(0.92, 0.84, 0.72, 1.0));
            for (dx, dz) in [(1.0f32, 0.0f32), (-1.0, 0.0),
                             (0.0, 1.0), (0.0, -1.0),
                             (0.7, 0.7), (-0.7, -0.7)] {
                let co = (r - 0.85 * sc).max(0.5);
                let fr = 0.85 * sc;
                b.cube(cx + dx * co - fr, top + 0.25 * sc,
                       cz + dz * co - 0.24 * sc,
                       cx + dx * co + fr, top + 0.55 * sc,
                       cz + dz * co + 0.24 * sc,
                       TX_FOREST, shade(WHITE, 1.12));
            }
            b.cube(cx - 0.42 * sc, top + 0.4 * sc, cz - 0.42 * sc,
                   cx + 0.42 * sc, top_h, cz + 0.42 * sc,
                   TX_FOREST, shade(WHITE, 1.16));
            for k in 0..3 {
                cube_at(b, vec3(cx + (k as f32 - 1.0) * 0.28 * sc,
                                top + 0.05 * sc, cz + 0.25 * sc),
                        0.21 * sc, TX_WOOD,
                        Color::new(0.62, 0.74, 0.42, 1.0));
            }
        }
        _ => {
            let leaf = match biome {
                1 => TX_TEAK_LEAF, 4 => TX_PINE_LEAF,
                _ => TX_MANGO_LEAF,
            };
            let th = top_h - 3.4 * sc;
            let hw = 0.21 * sc;
            b.cube(cx - hw, 0.0, cz - hw, cx + hw, th + 0.7 * sc,
                   cz + hw, TX_WOOD, WHITE);
            b.cube(cx - r, th, cz - r, cx + r, th + 1.5 * sc,
                   cz + r, leaf, WHITE);
            b.cube(cx - r * 0.7, th + 1.5 * sc, cz - r * 0.7,
                   cx + r * 0.7, th + 2.6 * sc, cz + r * 0.7,
                   leaf, shade(WHITE, 1.10));
            b.cube(cx - 0.45 * sc, th + 2.6 * sc, cz - 0.45 * sc,
                   cx + 0.45 * sc, top_h, cz + 0.45 * sc,
                   leaf, shade(WHITE, 1.18));
        }
    }
}

// gedung voxel dari data tinggi Fase 2: dinding kotak per meter
// (tekstur berulang per blok seperti Minecraft), fondasi batu,
// pintu/jendela di muka selatan, atap prisma/kubah bertingkat/
// slab kampus, tenda warung. is_shop dari daftar warung cache.
fn building(b: &mut B, bd: &Building, is_shop: bool) {
    let (x0, z0) = (bd.x as f32, bd.y as f32);
    let (x1, z1) = (x0 + bd.w as f32, z0 + bd.h as f32);
    let v = bd.variant as usize;
    let gudang = bd.kind == TK_HOUSE && v >= 10;
    // desain fasad Codixel: plester/bata/papan panggung adalah
    // desain beda (preview bangunan-gunung), bukan recolor kotak
    let design = house_design(bd);
    let plank = bd.kind == TK_HOUSE && !gudang && design == 3;
    let wall = match bd.kind {
        TK_LANDMARK => TX_WALL_MOSQUE,
        TK_CAMPUS => TX_WALL_CAMPUS,
        _ if gudang => TX_WOOD,
        _ if plank => TX_WALL_PLANK,
        _ => [TX_WALL_CREAM, TX_WALL_WHITE, TX_WALL_BLUE,
              TX_WALL_GREEN, TX_WALL_BRICK][v % 5],
    };
    let roof_cell = match bd.kind {
        TK_LANDMARK => TX_DOME,
        TK_CAMPUS => [TX_ACCENT_BLUE, TX_ACCENT_TEAL,
                      TX_ACCENT_MAROON][v % 3],
        _ if gudang => TX_ROOF_CORRUGATED,
        _ if v % 8 == 7 => TX_THATCH, // rumah rumbia
        _ => [TX_ROOF_RED, TX_ROOF_BLUE, TX_ROOF_TEAL,
              TX_ROOF_BROWN][v % 4],
    };
    let wh = bd.wall_h;
    // Bayangan bangunan terarah matahari + fondasi batu menonjol
    b.shadow_dir((x0 + x1) * 0.5, (z0 + z1) * 0.5,
                 (x1 - x0) * 0.52, (z1 - z0) * 0.52,
                 wh * 0.58, wh * 0.36, 0.76);
    b.cube(x0 - 0.08, -1.2, z0 - 0.08, x1 + 0.08, 0.38, z1 + 0.08,
           TX_STONE, WHITE);
    // dinding: kotak utuh, tekstur direntangkan per sisi; segmen
    // per meter hanya muka selatan (yang dibaca pemain) supaya
    // pola bata/panel berulang seperti blok Minecraft
    b.bx_faces(x0, 0.0, z0, x1, wh, z1,
               [wall, wall, wall, wall, wall, wall], WHITE,
               [true, false, true, true, true]);
    for c in 0..bd.w {
        let sx = x0 + c as f32;
        b.quad([vec3(sx, 0.38, z1 + 0.01), vec3(sx + 1.0, 0.38, z1 + 0.01),
                vec3(sx + 1.0, wh, z1 + 0.01), vec3(sx, wh, z1 + 0.01)],
               wall, shade(WHITE, 0.94));
        // muka utara sama per meter (kamera orbit menatap
        // selatan: dinding belakang tidak bidang polos)
        b.quad([vec3(sx + 1.0, 0.38, z0 - 0.01),
                vec3(sx, 0.38, z0 - 0.01),
                vec3(sx, wh, z0 - 0.01),
                vec3(sx + 1.0, wh, z0 - 0.01)],
               wall, shade(WHITE, 0.62));
    }
    // tiang sudut kayu + balok lis atas: rangka terbaca, dinding
    // tidak lagi bidang kotak polos (desain fasad Codixel)
    if bd.kind == TK_HOUSE && !gudang {
        for (px, pz) in [(x0, z1), (x1 - 0.18, z1),
                         (x0, z0), (x1 - 0.18, z0)] {
            b.cube(px, 0.0, pz, px + 0.18, wh, pz + 0.18,
                   TX_WOOD, shade(WHITE, 0.92));
        }
        b.cube(x0 - 0.05, wh - 0.22, z1 - 0.02, x1 + 0.05, wh,
               z1 + 0.10, TX_WOOD, shade(WHITE, 0.96));
        // jendela sisi timur/barat: dinding samping tidak kosong
        for (sx, flip) in [(x1 + 0.02, 1.0f32), (x0 - 0.02, -1.0)] {
            let czm = (z0 + z1) / 2.0;
            let p = [vec3(sx, wh * 0.42, czm - 0.45 * flip),
                     vec3(sx, wh * 0.42, czm + 0.45 * flip),
                     vec3(sx, wh * 0.42 + 1.05, czm + 0.45 * flip),
                     vec3(sx, wh * 0.42 + 1.05, czm - 0.45 * flip)];
            b.quad(p, TX_WINDOW_SHUTTER, shade(WHITE, 0.9));
        }
        // cerobong bata sebagian rumah + tutup batu
        if let Some((cx0, cx1, cz0, cz1, ct)) =
            house_chimney(bd) {
            // batang masuk 0,08/0,08 dari persegi tutupnya
            b.cube(cx0 + 0.08, wh, cz0 + 0.08, cx1 - 0.08,
                   ct - 0.17, cz1 - 0.08, TX_WALL_BRICK, WHITE);
            b.cube(cx0, ct - 0.17, cz0, cx1, ct, cz1,
                   TX_STONE, WHITE);
        }
    }
    // lis trim bawah atap + bayangan kontak halaman
    if bd.kind == TK_HOUSE && !gudang {
        b.quad([vec3(x0 - 0.04, wh - 0.24, z1 + 0.04),
                vec3(x1 + 0.04, wh - 0.24, z1 + 0.04),
                vec3(x1 + 0.04, wh, z1 + 0.04),
                vec3(x0 - 0.04, wh, z1 + 0.04)],
               TX_WOOD, shade(WHITE, 0.94));
        b.contact((x0 + x1) / 2.0, z1 + 0.55,
                  bd.w as f32 / 2.0 + 0.4, 0.75);
        // teras berpilar sebagian rumah: atap miring kecil di
        // atas pintu + dua pilar kayu (siluet rumah desa)
        if let Some(pw) = house_porch_half(bd) {
            let dcx0 = x0 + bd.w as f32 / 2.0;
            b.quad([vec3(dcx0 - pw, 2.42, z1 + HOUSE_PORCH_DEPTH),
                    vec3(dcx0 + pw, 2.42, z1 + HOUSE_PORCH_DEPTH),
                    vec3(dcx0 + pw, HOUSE_PORCH_TOP, z1),
                    vec3(dcx0 - pw, HOUSE_PORCH_TOP, z1)],
                   roof_cell, shade(WHITE, 0.96));
            for px in [dcx0 - pw + 0.13, dcx0 + pw - 0.27] {
                b.cube(px, 0.0, z1 + 0.95, px + 0.16, 2.45,
                       z1 + 1.11, TX_WOOD, WHITE);
            }
        }
    }
    // pintu selatan tengah (tile pintu = tengah footprint)
    let dcx = x0 + bd.w as f32 / 2.0;
    if gudang {
        b.quad([vec3(dcx - 0.8, 0.0, z1 + 0.03), vec3(dcx + 0.8, 0.0, z1 + 0.03),
                vec3(dcx + 0.8, 2.05, z1 + 0.03), vec3(dcx - 0.8, 2.05, z1 + 0.03)],
               TX_WOOD, Color::new(0.82, 0.78, 0.72, 1.0));
    } else {
        // pintu ganda lebar sebanding fasad besar
        b.quad([vec3(dcx - 0.78, 0.0, z1 + 0.03), vec3(dcx + 0.78, 0.0, z1 + 0.03),
                vec3(dcx + 0.78, 2.28, z1 + 0.03), vec3(dcx - 0.78, 2.28, z1 + 0.03)],
               TX_DOOR, WHITE);
        // undakan batu lebar
        b.cube(dcx - 1.05, 0.0, z1, dcx + 1.05, 0.16, z1 + 0.55,
               TX_STONE, WHITE);
    }
    // jendela muka selatan tiap ~2 m, dua baris gedung dua lantai
    if !gudang {
        let rows: &[f32] = if wh > 5.0 { &[0.78, 0.38] } else { &[0.66] };
        let cols = ((bd.w as f32 / 2.0).round() as i32).max(2);
        for &rf in rows {
            for c in 0..cols {
                let wx = x0 + 0.55 + c as f32 * (bd.w as f32 - 1.1)
                    / (cols - 1).max(1) as f32;
                if rf < 0.5 && (wx - dcx).abs() < 0.95 { continue; }
                let wy = wh * rf;
                let wcell = match bd.kind {
                    TK_LANDMARK => TX_WINDOW_ARCH,
                    TK_CAMPUS => TX_WINDOW,
                    _ => TX_WINDOW_SHUTTER,
                };
                b.quad([vec3(wx - 0.44, wy - 0.55, z1 + 0.025),
                        vec3(wx + 0.44, wy - 0.55, z1 + 0.025),
                        vec3(wx + 0.44, wy + 0.55, z1 + 0.025),
                        vec3(wx - 0.44, wy + 0.55, z1 + 0.025)],
                       wcell, WHITE);
                // jendela utara sejajar (orbit segala yaw)
                b.quad([vec3(wx + 0.44, wy - 0.55, z0 - 0.025),
                        vec3(wx - 0.44, wy - 0.55, z0 - 0.025),
                        vec3(wx - 0.44, wy + 0.55, z0 - 0.025),
                        vec3(wx + 0.44, wy + 0.55, z0 - 0.025)],
                       wcell, shade(WHITE, 0.8));
            }
        }
    }
    // prop halaman depan rumah: gerobak/peti/papan/lampu/pagar
    // deterministik dari koordinat (visual saja, tanpa tabrakan
    // baru: diletakkan di tepi footprint, pintu tetap bebas)
    if bd.kind == TK_HOUSE && !gudang {
        let h = hash2(bd.x * 3 + 7, bd.y * 5 + 11);
        match h % 4 {
            0 => { // gerobak kayu + roda + muatan
                let (gx, gz) = (x0 - 0.4, z1 + 0.55);
                b.cube(gx, 0.42, gz, gx + 1.5, 0.78, gz + 0.85,
                       TX_WOOD, Color::new(0.85, 0.66, 0.45, 1.0));
                for wx in [gx + 0.18, gx + 1.14] {
                    b.cube(wx, 0.0, gz + 0.28, wx + 0.18, 0.42,
                           gz + 0.58, TX_WOOD,
                           Color::new(0.4, 0.3, 0.22, 1.0));
                }
                b.cube(gx + 0.25, 0.78, gz + 0.15, gx + 0.85, 1.12,
                       gz + 0.7, TX_FIELD_GOLD, WHITE);
                b.cube(gx + 0.9, 0.78, gz + 0.15, gx + 1.35, 1.05,
                       gz + 0.7, TX_FIELD_GREEN, WHITE);
            }
            1 => { // peti + karung di samping pintu
                b.cube(x1 - 0.75, 0.0, z1 + 0.12, x1 - 0.1, 0.65,
                       z1 + 0.77, TX_WOOD, WHITE);
                b.cube(x1 - 0.62, 0.65, z1 + 0.2, x1 - 0.2, 1.05,
                       z1 + 0.65, TX_SAND, WHITE);
            }
            2 => if let Some((sx, sz)) = house_yard_sign(bd) {
                // papan tanda kayu (predikat/alas bersama
                // obstacle kamera: house_yard_sign)
                b.cube(sx, 0.0, sz, sx + 0.12, 1.25, sz + 0.12,
                       TX_WOOD, WHITE);
                b.cube(sx - 0.42, 0.92, sz - 0.04, sx + 0.54,
                       HOUSE_YARD_SIGN_TOP,
                       sz + 0.16, TX_WOOD,
                       Color::new(1.05, 0.85, 0.6, 1.0));
            }
            _ => lamp(b, x1 - 0.35, z1 + 0.4),
        }
        // pagar halaman pendek di muka rumah (celah di pintu)
        if h % 3 == 0 {
            let mut fx = x0;
            while fx < x1 - 0.5 {
                if (fx + 0.5 - dcx).abs() > 1.15 {
                    b.cube(fx, 0.0, z1 + 1.15, fx + 0.14, 0.72,
                           z1 + 1.29, TX_WOOD, WHITE);
                    b.cube(fx, 0.48, z1 + 1.18, fx + 1.0, 0.60,
                           z1 + 1.26, TX_WOOD, shade(WHITE, 0.9));
                }
                fx += 1.0;
            }
        }
    }
    // warung: tenda miring garis merah-putih + peti dagangan
    if is_shop {
        b.quad([vec3(dcx - SHOP_AWNING_HALF, 2.15, z1 + SHOP_AWNING_DEPTH),
                vec3(dcx + SHOP_AWNING_HALF, 2.15, z1 + SHOP_AWNING_DEPTH),
                vec3(dcx + SHOP_AWNING_HALF, SHOP_AWNING_TOP, z1),
                vec3(dcx - SHOP_AWNING_HALF, SHOP_AWNING_TOP, z1)],
               TX_AWNING, WHITE);
        // papan nama warung di atas tenda + tepi gerigi
        b.quad([vec3(dcx - 1.15, 2.66, z1 + 0.06),
                vec3(dcx + 1.15, 2.66, z1 + 0.06),
                vec3(dcx + 1.15, 3.24, z1 + 0.06),
                vec3(dcx - 1.15, 3.24, z1 + 0.06)],
               TX_SIGN, WHITE);
        for i in 0..8 {
            let sx = dcx - 1.6 + i as f32 * 0.4;
            b.tri([vec3(sx, 2.15, z1 + 1.05),
                   vec3(sx + 0.4, 2.15, z1 + 1.05),
                   vec3(sx + 0.2, 1.94, z1 + 1.05)],
                  TX_AWNING, WHITE);
        }
        for (ox, oz) in [(1.15, 0.55), (1.15, 1.25), (-1.75, 0.55)] {
            b.cube(dcx + ox, 0.0, z1 + oz, dcx + ox + 0.62, 0.62,
                   z1 + oz + 0.62, TX_WOOD, WHITE);
        }
    }
    match bd.kind {
        TK_LANDMARK => {
            // atap slab + drum + kubah voxel bertingkat + sabit
            b.cube(x0 - MOSQUE_SLAB_OV, wh, z0 - MOSQUE_SLAB_OV,
                   x1 + MOSQUE_SLAB_OV, wh + MOSQUE_SLAB_H,
                   z1 + MOSQUE_SLAB_OV, TX_WALL_MOSQUE, WHITE);
            let dome = [WHITE, Color::new(0.55, 1.15, 1.05, 1.0),
                        Color::new(0.45, 0.75, 1.30, 1.0)][v % 3];
            let (cx, cz) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
            let r = (bd.w.min(bd.h) as f32) * 0.30;
            let mut y = wh + MOSQUE_SLAB_H;
            for (f, hf) in MOSQUE_DOME_TIERS {
                let rr = r * f;
                let hh = bd.roof_h * hf;
                b.cube(cx - rr, y, cz - rr, cx + rr, y + hh, cz + rr,
                       TX_DOME, dome);
                y += hh;
            }
            b.cube(cx - MOSQUE_FINIAL_R, y, cz - MOSQUE_FINIAL_R,
                   cx + MOSQUE_FINIAL_R, y + MOSQUE_FINIAL_H,
                   cz + MOSQUE_FINIAL_R, TX_ACCENT_MAROON,
                   Color::new(1.6, 1.25, 0.35, 1.0)); // finial emas
            // menara sisi varian (kiri/kanan seperti 2D)
            let mx = mosque_tower_x(bd);
            let mh = wh + MOSQUE_TOWER_H;
            let (bx0, bx1, bz0, bz1) = MOSQUE_TOWER_BOX;
            b.cube(mx, 0.0, z1 - 0.95, mx + 0.9, mh, z1 - 0.05,
                   TX_WALL_MOSQUE, WHITE);
            // balkon menara + jendela lengkung menara
            b.cube(mx + bx0, mh - 1.15, z1 + bz0, mx + bx1,
                   mh - 0.92, z1 + bz1, TX_DOME, dome);
            b.quad([vec3(mx + 0.22, mh - 2.5, z1 - 0.03),
                    vec3(mx + 0.68, mh - 2.5, z1 - 0.03),
                    vec3(mx + 0.68, mh - 1.35, z1 - 0.03),
                    vec3(mx + 0.22, mh - 1.35, z1 - 0.03)],
                   TX_WINDOW_ARCH, WHITE);
            for i in 0..3 {
                // tutup masuk 0,04 dari kotak balkon, lalu
                // menyusut 0,18/tingkat; total MOSQUE_TOWER_CAP_H
                let f = i as f32;
                let step = MOSQUE_TOWER_CAP_H / 3.0;
                b.cube(mx + bx0 + 0.04 + f * 0.18, mh + f * step,
                       z1 + bz0 + 0.04 + f * 0.18,
                       mx + bx1 - 0.04 - f * 0.18,
                       mh + (f + 1.0) * step,
                       z1 + bz1 - 0.04 - f * 0.18,
                       TX_DOME, dome);
            }
        }
        TK_CAMPUS => {
            // slab atap aksen + band aksen + kolom teras + papan nama
            b.cube(x0 - CAMPUS_SLAB_OV, wh, z0 - CAMPUS_SLAB_OV,
                   x1 + CAMPUS_SLAB_OV, wh + bd.roof_h,
                   z1 + CAMPUS_SLAB_OV, roof_cell, WHITE);
            b.quad([vec3(x0, wh - 0.5, z1 + 0.02), vec3(x1, wh - 0.5, z1 + 0.02),
                    vec3(x1, wh, z1 + 0.02), vec3(x0, wh, z1 + 0.02)],
                   roof_cell, shade(WHITE, 0.94));
            for c in 0..=campus_cols(bd) {
                let cxp = campus_column_x(bd, c);
                b.cube(cxp - 0.16, 0.0, z1 + 0.55, cxp + 0.16, wh - 0.5,
                       z1 + 0.87, TX_WALL_WHITE, WHITE);
            }
            b.quad([vec3(dcx - 1.5, wh + 0.02, z1 + 0.32),
                    vec3(dcx + 1.5, wh + 0.02, z1 + 0.32),
                    vec3(dcx + 1.5, wh + bd.roof_h - 0.04, z1 + 0.32),
                    vec3(dcx - 1.5, wh + bd.roof_h - 0.04, z1 + 0.32)],
                   TX_SIGN, WHITE);
        }
        _ => {
            let shape = if gudang { 0 } else { v / 4 };
            if shape == 2 {
                // atap datar: slab + parapet tipis
                b.cube(x0 - 0.22, wh, z0 - 0.22, x1 + 0.22, wh + 0.30,
                       z1 + 0.22, roof_cell, WHITE);
            } else {
                // prisma pelana/perisai: dua bidang miring + segitiga
                // ujung; perisai bubungan dipendekkan (inset)
                let ov = HOUSE_ROOF_OV;
                let inset = if shape == 1 { bd.w as f32 * 0.20 } else { 0.0 };
                let peak = wh + bd.roof_h;
                let cz = (z0 + z1) / 2.0;
                let (rx0, rx1) = (x0 + inset, x1 - inset);
                // bidang selatan + utara
                b.quad([vec3(x0 - ov, wh, z1 + ov), vec3(x1 + ov, wh, z1 + ov),
                        vec3(rx1, peak, cz), vec3(rx0, peak, cz)],
                       roof_cell, shade(WHITE, 0.96));
                b.quad([vec3(x1 + ov, wh, z0 - ov), vec3(x0 - ov, wh, z0 - ov),
                        vec3(rx0, peak, cz), vec3(rx1, peak, cz)],
                       roof_cell, shade(WHITE, 0.70));
                // ujung barat + timur (segitiga pelana / trapesium perisai)
                if shape == 1 {
                    b.quad([vec3(x0 - ov, wh, z1 + ov), vec3(rx0, peak, cz),
                            vec3(rx0, peak, cz), vec3(x0 - ov, wh, z0 - ov)],
                           roof_cell, shade(WHITE, 0.78));
                    b.quad([vec3(x1 + ov, wh, z0 - ov), vec3(rx1, peak, cz),
                            vec3(rx1, peak, cz), vec3(x1 + ov, wh, z1 + ov)],
                           roof_cell, shade(WHITE, 0.84));
                } else {
                    b.tri([vec3(x0 - ov, wh, z1 + ov), vec3(x0 - ov, wh, z0 - ov),
                           vec3(x0 - ov, peak, cz)], wall, shade(WHITE, 0.80));
                    b.tri([vec3(x1 + ov, wh, z0 - ov), vec3(x1 + ov, wh, z1 + ov),
                           vec3(x1 + ov, peak, cz)], wall, shade(WHITE, 0.86));
                }
                // bubungan + fascia eave selatan (bayangan lis)
                b.cube(rx0 - 0.1, peak - 0.06, cz - 0.16, rx1 + 0.1,
                       peak + 0.12, cz + 0.16, roof_cell, shade(WHITE, 1.05));
                b.cube(x0 - ov, wh - 0.16, z1 + ov - 0.06,
                       x1 + ov, wh + 0.02, z1 + ov + 0.04,
                       TX_WOOD, shade(WHITE, 0.72));
                // ventilasi gable di segitiga ujung barat
                if shape == 0 {
                    let gx = x0 - ov - 0.02;
                    b.quad([vec3(gx, wh + 0.18, cz + 0.42),
                            vec3(gx, wh + 0.18, cz - 0.42),
                            vec3(gx, peak - 0.22, cz - 0.42),
                            vec3(gx, peak - 0.22, cz + 0.42)],
                           TX_GABLE, shade(WHITE, 0.92));
                }
            }
        }
    }
}


// lampu jalan voxel: tiang + kepala bercahaya (prop visual)
fn lamp(b: &mut B, x: f32, z: f32) {
    b.cube(x, 0.0, z, x + 0.14, 2.6, z + 0.14, TX_WOOD,
           Color::new(0.45, 0.36, 0.30, 1.0));
    b.cube(x - 0.16, 2.6, z - 0.16, x + 0.30, 3.0, z + 0.30,
           TX_WINDOW, Color::new(1.9, 1.6, 0.85, 1.0));
    b.cube(x - 0.24, 3.0, z - 0.24, x + 0.38, LAMP_TOP, z + 0.38,
           TX_ROOF_BROWN, WHITE);
}
// arah tepi tile rute: sisi pertama yang bukan rute sekelas
// (barat/timur/utara/selatan sebagai -1/0/1 per sumbu). Prop
// tepi digeser ke sisi ini, bukan selalu sudut barat-laut yang
// bisa jatuh di tengah jalur bila tepi sebenarnya di timur.
fn edge_dir(w: &PcgWorld, tx: i32, ty: i32) -> (i32, i32) {
    let kind = w.tile(tx, ty);
    let same = |x: i32, y: i32| match kind {
        TK_PATH => matches!(w.tile(x, y), TK_PATH | TK_PLAZA),
        TK_PLAZA => w.tile(x, y) == TK_PLAZA,
        TK_ROAD => w.tile(x, y) == TK_ROAD,
        _ => false,
    };
    (if !same(tx - 1, ty) { -1 }
     else if !same(tx + 1, ty) { 1 } else { 0 },
     if !same(tx, ty - 1) { -1 }
     else if !same(tx, ty + 1) { 1 } else { 0 })
}
// predikat lampu bersama chunk + FX malam: satu aturan
// penempatan, api/pijar tidak melayang tanpa tiang. Kembalikan
// offset tiang di tile, digeser ke sisi tepi (edge_dir). Tiga
// sumber: gang tepi, plaza tepi, aspal berirama 24 m.
pub(crate) fn lamp_at(w: &PcgWorld, tx: i32, ty: i32)
    -> Option<(f32, f32)> {
    let (dx, dy) = edge_dir(w, tx, ty);
    if dx == 0 && dy == 0 { return None; }
    // offset pusat 0,43 + geser 0,35 ke sisi tepi per sumbu
    let off = (0.43 + dx as f32 * 0.35, 0.43 + dy as f32 * 0.35);
    match w.tile(tx, ty) {
        TK_PATH => (hash2(tx * 7 + 3, ty * 11 + 5) % 43 == 0)
            .then_some(off),
        TK_PLAZA => (hash2(tx * 13 + 1, ty * 17 + 9) % 31 == 1)
            .then_some(off),
        // aspal satu sisi saja: dua sisi memberi pasangan
        // berjarak lebar jalan lalu celah panjang, bukan irama
        // 24 m. Sumbu dominan dari kontinuitas (seperti marka,
        // jendela 6 > lebar jalan supaya searah jalan menang
        // atas melintang): EW>=NS sisi utara fase tx, selain
        // itu sisi barat fase ty. Fase (tx+ty) lama nyaris
        // diam di spine diagonal NE (tx naik, ty turun):
        // lampu berpasangan lalu celah 48-65 m.
        TK_ROAD => {
            let north = dy < 0 && tx.rem_euclid(24) == 0;
            let west = dx < 0 && ty.rem_euclid(24) == 0;
            if !north && !west { return None; }
            let run = |ddx: i32, ddy: i32| {
                let mut n = 0;
                for sgn in [1, -1] {
                    for k in 1..=6 {
                        if w.tile(tx + ddx * k * sgn,
                                  ty + ddy * k * sgn) == TK_ROAD {
                            n += 1;
                        } else { break; }
                    }
                }
                n
            };
            (if run(1, 0) >= run(0, 1) { north } else { west })
                .then_some(off)
        }
        _ => None,
    }
}
// posisi tiang absolut satu-satunya: prop chunk (gang/plaza/
// aspal/dermaga/jembatan) dan pijar/api malam membaca ini,
// jadi tiang dan pijar tidak bisa bergeser sendiri-sendiri
pub(crate) fn lamp_pos(w: &PcgWorld, tx: i32, ty: i32)
    -> Option<(f32, f32)> {
    lamp_at(w, tx, ty).map(|(ox, oz)| (tx as f32 + ox, ty as f32 + oz))
}
// jembatan: run aspal tegak lurus arah jalan yang kedua ujungnya
// berakhir di air. Lebar jalan >=2 tidak pernah punya air di dua
// sisi satu tile, jadi deteksi dari ujung run, bukan tetangga
// langsung. Total run dibatasi 8: ruas memanjang di antara dua
// danau (run belasan tile) bukan dek jembatan.
pub(crate) fn bridge_at(w: &PcgWorld, tx: i32, ty: i32) -> bool {
    if w.tile(tx, ty) != TK_ROAD { return false; }
    let axis = |dx: i32, dy: i32| {
        let mut total = 1;
        for sgn in [1, -1] {
            let mut k = 1;
            while w.tile(tx + dx * k * sgn, ty + dy * k * sgn)
                == TK_ROAD {
                total += 1;
                k += 1;
                if total > 8 { return false; }
            }
            if w.tile(tx + dx * k * sgn, ty + dy * k * sgn)
                != TK_WATER { return false; }
        }
        true
    };
    axis(0, 1) || axis(1, 0)
}
// prop gang desa: lampu/papan arah/sumur hanya di tile tepi
// gang (level-design: tengah jalur tetap bersih dilewati,
// prop membingkai jalan, bukan menghalangi golden path)
fn prop_path(b: &mut B, w: &PcgWorld, tx: i32, ty: i32,
             edge: bool) {
    if !edge { return; }
    let h = hash2(tx * 7 + 3, ty * 11 + 5);
    let (edx, edy) = edge_dir(w, tx, ty);
    let (x, z) = (tx as f32 + edx as f32 * 0.18,
                  ty as f32 + edy as f32 * 0.18);
    match h % 43 {
        0 => if let Some((lx, lz)) = lamp_pos(w, tx, ty) {
            lamp(b, lx, lz);
        },
        1 => if let Some((x, z)) = path_sign_base(w, tx, ty) {
            // papan arah: predikat/posisi/puncak sama obstacle
            b.cube(x + 0.44, 0.0, z + 0.44, x + 0.56, SIGN_TOP,
                   z + 0.56, TX_WOOD, WHITE);
            b.cube(x + 0.05, 1.12, z + 0.42, x + 0.95, 1.48, z + 0.58,
                   TX_WOOD, Color::new(1.05, 0.85, 0.6, 1.0));
            b.cube(x + 0.2, 0.72, z + 0.42, x + 0.8, 1.02, z + 0.58,
                   TX_WOOD, Color::new(0.91, 0.71, 0.30, 1.0));
        }
        2 => { // sumur kecil tepi gang
            b.cube(x + 0.18, 0.0, z + 0.18, x + 0.82, 0.55, z + 0.82,
                   TX_STONE, WHITE);
            b.cube(x + 0.3, 0.55, z + 0.3, x + 0.7, 0.6, z + 0.7,
                   TX_WATER, Color::new(0.62, 0.88, 1.28, 1.0));
        }
        _ => {}
    }
}
// prop plaza/pasar: lapak tenda + peti (pasar terasa aktif walau
// warga sedang di tempat lain), lampu plaza
// prop identitas desa di tepi tile (visual, non-solid, tengah
// jalur/pintu tetap bersih): spanduk warna desa, kandang ayam,
// tumpukan kayu bakar, rak jemur hasil, petak bunga/pagar bambu
fn village_prop(b: &mut B, w: &PcgWorld, shops: &[Building],
                tx: i32, ty: i32) {
    let Some(i) = node_at(w, tx, ty) else { return };
    let kind = village_kind(w, i, shops);
    let h = hash2(tx * 19 + 7, ty * 23 + 3);
    let (edx, edy) = edge_dir(w, tx, ty);
    let (x, z) = (tx as f32 + edx as f32 * 0.15,
                  ty as f32 + edy as f32 * 0.15);
    let col = village_color(kind);
    match h % 47 {
        0 => { // tiang spanduk warna identitas desa:
            // predikat/posisi/tinggi sama obstacle kamera
            if let Some((x, z, bx)) =
                village_banner_base(w, tx, ty) {
                b.cube(x + 0.44, 0.0, z + 0.44, x + 0.56,
                       VILLAGE_BANNER_TOP, z + 0.56,
                       TX_WOOD, WHITE);
                b.quad([vec3(x + 0.56, VILLAGE_BANNER_BAND.0,
                             z + 0.5),
                        vec3(bx, VILLAGE_BANNER_BAND.0, z + 0.5),
                        vec3(bx, VILLAGE_BANNER_BAND.1, z + 0.5),
                        vec3(x + 0.56, VILLAGE_BANNER_BAND.1,
                             z + 0.5)], TX_BANNER, col);
            }
        }
        1 => { // kandang ayam kecil + atap
            b.cube(x + 0.1, 0.0, z + 0.15, x + 0.9, 0.55,
                   z + 0.85, TX_WOOD, shade(WHITE, 0.9));
            b.cube(x + 0.02, 0.55, z + 0.08, x + 0.98, 0.72,
                   z + 0.92, TX_THATCH, WHITE);
            b.cube(x + 0.38, 0.08, z + 0.82, x + 0.62, 0.42,
                   z + 0.87, TX_WOOD, shade(WHITE, 0.55));
        }
        2 => { // tumpukan kayu bakar berlapis
            for r in 0..3 {
                for c in 0..3 - r {
                    b.cube(x + 0.12 + c as f32 * 0.3,
                           r as f32 * 0.24, z + 0.3,
                           x + 0.36 + c as f32 * 0.3,
                           r as f32 * 0.24 + 0.22, z + 0.72,
                           TX_WOOD,
                           Color::new(0.75, 0.55, 0.38, 1.0));
                }
            }
        }
        3 => if let Some((x, z)) =
            village_drying_base(w, tx, ty) {
            // rak jemur: predikat/posisi/puncak sama obstacle;
            // isi ikan/padi/kain per identitas desa
            b.cube(x + 0.08, 0.0, z + 0.46, x + 0.18, 1.35,
                   z + 0.56, TX_BAMBOO, WHITE);
            b.cube(x + 0.82, 0.0, z + 0.46, x + 0.92, 1.35,
                   z + 0.56, TX_BAMBOO, WHITE);
            b.cube(x + 0.08, 1.28, z + 0.47, x + 0.92,
                   DRYING_RACK_TOP, z + 0.55, TX_BAMBOO, WHITE);
            let cell = match kind {
                VK_NELAYAN => TX_WATER,
                VK_PETANI => TX_FIELD_GOLD,
                _ => TX_LAUNDRY,
            };
            b.quad([vec3(x + 0.18, 0.72, z + 0.52),
                    vec3(x + 0.82, 0.72, z + 0.52),
                    vec3(x + 0.82, 1.28, z + 0.52),
                    vec3(x + 0.18, 1.28, z + 0.52)], cell, col);
        }
        4 => { // petak bunga + pagar bambu pendek
            b.cross(x + 0.3, 0.0, z + 0.5, 0.6, 0.6, TX_FLOWER, col);
            b.cross(x + 0.72, 0.0, z + 0.5, 0.55, 0.55,
                    TX_FLOWER, WHITE);
            for k in 0..4 {
                b.cube(x + 0.08 + k as f32 * 0.24, 0.0, z + 0.86,
                       x + 0.16 + k as f32 * 0.24, 0.62, z + 0.94,
                       TX_BAMBOO, WHITE);
            }
        }
        _ => {}
    }
}
fn prop_plaza(b: &mut B, w: &PcgWorld, tx: i32, ty: i32,
              edge: bool) {
    // lapak/lampu/peti hanya membingkai tepi plaza; tengah
    // alun-alun/pasar terbuka untuk gerak + label POI
    if !edge { return; }
    let h = hash2(tx * 13 + 1, ty * 17 + 9);
    let (edx, edy) = edge_dir(w, tx, ty);
    let (x, z) = (tx as f32 + edx as f32 * 0.15,
                  ty as f32 + edy as f32 * 0.15);
    match h % 31 {
        0 => if let Some((x, z)) =
            plaza_stall_base(w, tx, ty, edge) {
            // lapak pasar: meja + tenda garis + dagangan warna
            b.cube(x - 0.5, 0.0, z + 0.15, x + 1.5, 0.8, z + 0.95,
                   TX_WOOD, Color::new(0.85, 0.66, 0.45, 1.0));
            for px in [x - 0.45, x + 1.32] {
                b.cube(px, 0.0, z + 0.2, px + 0.12, 2.15, z + 0.32,
                       TX_WOOD, WHITE);
            }
            b.quad([vec3(x - 0.7, 2.02, z + 1.15),
                    vec3(x + 1.7, 2.02, z + 1.15),
                    vec3(x + 1.7, STALL_TOP, z - 0.05),
                    vec3(x - 0.7, STALL_TOP, z - 0.05)],
                   TX_AWNING, WHITE);
            for k in 0..3 {
                let gc = [Color::new(1.6, 0.8, 0.45, 1.0),
                          Color::new(0.8, 1.35, 0.6, 1.0),
                          Color::new(1.7, 1.45, 0.6, 1.0)][k];
                cube_at(b, vec3(x - 0.1 + k as f32 * 0.55, 0.98, z + 0.55),
                        0.36, TX_WALL_WHITE, gc);
            }
        }
        1 => if let Some((lx, lz)) = lamp_pos(w, tx, ty) {
            lamp(b, lx, lz);
        },
        2 => { // peti + bangku plaza
            b.cube(x + 0.15, 0.0, z + 0.3, x + 0.8, 0.62, z + 0.95,
                   TX_WOOD, WHITE);
            b.cube(x - 0.6, 0.32, z + 0.42, x + 0.1, 0.48, z + 0.72,
                   TX_WOOD, Color::new(0.91, 0.71, 0.30, 1.0));
        }
        _ => {}
    }
}

// ---- karakter voxel 3D (pengganti billboard 2D: user "karakter
// bug 2d"). Minecraft-style: kepala/badan/lengan/kaki kotak pixel,
// ayunan jalan, pose serang/skill/block/dash/kerja, senjata voxel
// di tangan (weapon3d). Tinggi orang 1,7 m, kepala besar terbaca
// dari kamera miring (create-game-assets: siluet dulu, detail
// wajah mata/pita/topknot sebagai penanda identitas).
#[derive(Clone, Copy)]
pub(crate) struct PersonStyle {
    pub(crate) skin: Color, pub(crate) hair: Color,
    pub(crate) top: Color, pub(crate) bottom: Color,
    pub(crate) accent: Color, pub(crate) skirt: bool,
    pub(crate) hat: u8, // 0 rambut, 1 peci, 2 bandana/destar, 3 kerudung Karawo, 4 Paluwala, 5 Bili'u, 6 nipa lebar, 7 Upia Karanji
    pub(crate) long_hair: bool,
    pub(crate) beard: bool, pub(crate) apron: bool,
    pub(crate) face: u8, // 0 pria, 1 perempuan, 2 tua
    pub(crate) basket: bool,
}
fn col(c: [f32; 3]) -> Color { Color::new(c[0], c[1], c[2], 1.0) }
pub(crate) fn hero_style(hero: usize, outfit: usize) -> PersonStyle {
    let o = OUTFITS[hero.min(1)][outfit.min(OUTFIT_COUNT - 1)];
    PersonStyle {
        skin: Color::new(0.92, 0.70, 0.52, 1.0),
        hair: if hero == 0 { Color::new(0.16, 0.13, 0.22, 1.0) }
              else { Color::new(0.31, 0.18, 0.15, 1.0) },
        top: col(o.top), bottom: col(o.bottom), accent: col(o.accent),
        skirt: hero == 1, hat: if hero == 0 { 4 } else { 5 },
        long_hair: hero == 1, beard: false, apron: false,
        face: if hero == 1 { 1 } else { 0 },
        basket: false,
    }
}
// pakaian warga varian peran/desa khas Gorontalo:
// 0 petani (nipa + hijau), 1 nelayan (destar + biru Tomini),
// 2 guru (Upia/kerudung + Karawo krem-marun), 3 penjaga masjid
// (peci + koko putih), 4 mahasiswa UNG (almamater wungu-emas),
// 5 pedagang (celemek Karawo); varian menggeser palet + kerudung.
pub(crate) fn npc_style(variant: usize, role: usize) -> PersonStyle {
    npc_style_v(variant, role, 0)
}
pub(crate) fn npc_style_v(variant: usize, role: usize, node: usize)
    -> PersonStyle {
    // palet Tilabataila + Tomini hue-shift Codixel
    let palettes: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
        ([0.30, 0.56, 0.26], [0.49, 0.35, 0.21], [0.92, 0.68, 0.28]),
        ([0.18, 0.44, 0.76], [0.14, 0.26, 0.48], [0.94, 0.80, 0.44]),
        ([0.90, 0.86, 0.78], [0.24, 0.26, 0.38], [0.72, 0.22, 0.28]),
        ([0.96, 0.94, 0.89], [0.18, 0.48, 0.32], [0.92, 0.74, 0.28]),
        ([0.42, 0.22, 0.62], [0.20, 0.24, 0.42], [0.96, 0.80, 0.34]),
        ([0.76, 0.42, 0.24], [0.42, 0.26, 0.20], [0.85, 0.24, 0.28]),
    ];
    let (top, bottom, accent) = palettes[role % 6];
    let shift = [1.0f32, 0.84, 1.15, 0.92, 1.08, 0.78][variant % 6];
    let village = [[0.20f32, 0.45, 0.90], [0.85, 0.45, 0.20],
                   [0.25, 0.70, 0.40], [0.65, 0.28, 0.70],
                   [0.90, 0.75, 0.25], [0.25, 0.65, 0.68],
                   [0.80, 0.26, 0.28], [0.45, 0.55, 0.25]][node % 8];
    let mix = |c: [f32; 3], k: f32| [
        c[0] * (1.0 - k) + village[0] * k,
        c[1] * (1.0 - k) + village[1] * k,
        c[2] * (1.0 - k) + village[2] * k];
    let tint = |c: [f32; 3]| Color::new(c[0] * shift, c[1] * shift,
                                         c[2] * shift, 1.0);
    let (top, accent) = (mix(top, 0.28), mix(accent, 0.42));
    let skin_t = [1.0f32, 0.90, 1.05, 0.95, 1.08, 0.86][variant % 6];
    let female = variant % 3 == 1;
    PersonStyle {
        skin: Color::new(0.92 * skin_t, 0.70 * skin_t,
                         0.52 * skin_t, 1.0),
        hair: Color::new(0.16, 0.13, 0.18, 1.0),
        top: tint(top), bottom: tint(bottom), accent: tint(accent),
        skirt: female,
        hat: match role % 6 {
            3 => 1,                        // penjaga masjid tetap peci
            0 => 6,                        // petani: topi nipa lebar
            1 => 2,                        // nelayan: destar/bandana
            2 => if female { 3 } else { 7 }, // guru: kerudung / Upia Karanji
            _ if female => 3,              // perempuan: kerudung Karawo
            _ => 0,
        },
        long_hair: female,
        beard: false, apron: role % 6 == 5, basket: false,
        face: if female { 1 } else { 0 },
    }
}
// NPC hub bernama khas Gorontalo:
// Kakek Gen: Upia Karanji + janggut perak + koko Moyidu + tongkat,
// Ibu Sari: kerudung Karawo teal + kebaya Wungu + keranjang anyaman,
// Pak Bimo: topi nipa lebar pita Tilabataila + tunik hijau + sarung.
pub(crate) fn hub_style(i: usize) -> PersonStyle {
    let mut st = npc_style(i + 1, [2usize, 1, 0][i % 3]);
    match i % 3 {
        0 => { st.beard = true; st.hat = 7; st.face = 2;
               st.long_hair = false;
               st.hair = Color::new(0.78, 0.80, 0.84, 1.0);
               st.top = Color::new(0.18, 0.52, 0.32, 1.0);
               st.bottom = Color::new(0.18, 0.16, 0.26, 1.0);
               st.accent = Color::new(0.94, 0.74, 0.28, 1.0); }
        1 => { st.hat = 3; st.skirt = true; st.basket = true; st.face = 1;
               st.long_hair = false;
               st.top = Color::new(0.45, 0.24, 0.60, 1.0);
               st.bottom = Color::new(0.32, 0.16, 0.45, 1.0);
               st.accent = Color::new(0.18, 0.54, 0.50, 1.0); }
        _ => { st.hat = 6;
               st.top = Color::new(0.22, 0.54, 0.32, 1.0);
               st.bottom = Color::new(0.32, 0.22, 0.18, 1.0);
               st.accent = Color::new(0.84, 0.24, 0.28, 1.0); }
    }
    st
}
#[derive(Clone, Copy)]
pub(crate) struct PersonPose {
    pub(crate) walk: f32, pub(crate) moving: bool,
    pub(crate) atk: f32, pub(crate) skill: f32,
    pub(crate) guard: bool, pub(crate) dash: bool,
    pub(crate) hurt: f32, pub(crate) work: u8,
    pub(crate) time: f32, pub(crate) talk: bool,
    pub(crate) bow_draw: f32, pub(crate) jump: f32, // tinggi m
    pub(crate) bow_class: u8, // 0 Short 1 Long 2 Great
    pub(crate) speed: f32, // 0..1 amplitudo ayunan jalan/lari
    pub(crate) ground_off: f32, // dek perahu di atas permukaan air
    pub(crate) weapon: i8, // -1 tanpa senjata, 0..3 hero
    pub(crate) combo: u8, // langkah combo pose senjata
    // gerak vs hadap: dot 1 maju, 0 strafe murni, -1
    // backpedal; side -1/1 strafe kiri/kanan (TPS tempur
    // badan=crosshair, gerak menyamping/mundur)
    pub(crate) move_dot: f32,
    pub(crate) move_side: f32,
    pub(crate) recoil: f32, // recoil block Souls 0..1
    pub(crate) guard_blend: f32, // 0..1 masuk stance block
    pub(crate) twohand: f32, // blend pegangan dua tangan 0..1
    pub(crate) thrust: bool, // slash = tusuk koridor pedang
    pub(crate) broken: f32,  // guard break 0..1 (tameng terlempar)
    pub(crate) dash_p: f32,  // progres roll/dash 0..1 (-1 mati)
    pub(crate) jump_v: f32,  // kecepatan vertikal lompat
    pub(crate) land: f32,    // settle mendarat 0..1
    pub(crate) turn: f32,    // lean belokan -1..1
    pub(crate) mage_cast: f32, // progres cast catalyst 0..1 (-1 mati)
    pub(crate) mage_kind: u8, // MAGE_CAST_* (255 mati)
    pub(crate) mage_element: u8, // elemen cast (255 pendamping)
    pub(crate) sun_sh: (f32, f32, f32), // shadow terarah (dx, dz, strength)
}
impl Default for PersonPose {
    fn default() -> Self {
        PersonPose { walk: 0.0, moving: false, atk: -1.0, skill: -1.0,
                     guard: false, dash: false, hurt: 0.0, work: 0,
                     time: 0.0, talk: false, bow_draw: 0.0, bow_class: 0,
                     jump: 0.0, speed: 0.5, ground_off: 0.0, weapon: -1,
                     combo: 0, move_dot: 1.0, move_side: 0.0, recoil: 0.0,
                     guard_blend: 1.0, twohand: 0.0, thrust: false,
                     broken: 0.0, dash_p: -1.0, jump_v: 0.0,
                     land: 0.0, turn: 0.0, mage_cast: -1.0,
                     mage_kind: 255, mage_element: 255,
                     sun_sh: (0.35, 0.20, 0.65) }
    }
}
// kotak 8 sudut (atas 4, bawah 4) untuk anggota badan miring
fn box8(b: &mut B, top: [Vec3; 4], bot: [Vec3; 4],
        cell: usize, tint: Color) {
    let sh = |f: f32| shade(tint, f);
    b.quad([top[0], top[1], top[2], top[3]], cell, sh(1.0));
    for i in 0..4 {
        let j = (i + 1) % 4;
        let f = [0.94, 0.80, 0.66, 0.74][i];
        b.quad([bot[i], bot[j], top[j], top[i]], cell, sh(f));
    }
}
// kotak berorientasi hadap: c = pusat bawah, hs/hf setengah lebar
// samping/depan, y0..y1 tinggi
#[allow(clippy::too_many_arguments)]
fn obox(b: &mut B, c: Vec3, side: Vec2, fwd: Vec2, hs: f32,
        hf: f32, y0: f32, y1: f32, cell: usize, tint: Color) {
    let corner = |ss: f32, ff: f32, y: f32| vec3(
        c.x + side.x * ss + fwd.x * ff, y,
        c.z + side.y * ss + fwd.y * ff);
    box8(b,
         [corner(-hs, hf, y1), corner(hs, hf, y1),
          corner(hs, -hf, y1), corner(-hs, -hf, y1)],
         [corner(-hs, hf, y0), corner(hs, hf, y0),
          corner(hs, -hf, y0), corner(-hs, -hf, y0)],
         cell, tint);
}
// lengan/kaki lurus sendi->ujung persis (tangan senjata tidak
// lagi ditebak dari sudut terpisah dari grip-nya)
fn limb_to(b: &mut B, joint: Vec3, end: Vec3, side: Vec2,
           fwd: Vec2, thick: f32, cell: usize, tint: Color) -> Vec3 {
    let h = thick / 2.0;
    let corner = |c: Vec3, ss: f32, ff: f32| vec3(
        c.x + side.x * ss + fwd.x * ff, c.y,
        c.z + side.y * ss + fwd.y * ff);
    box8(b,
         [corner(joint, -h, h), corner(joint, h, h),
          corner(joint, h, -h), corner(joint, -h, -h)],
         [corner(end, -h, h), corner(end, h, h),
          corner(end, h, -h), corner(end, -h, -h)],
         cell, tint);
    end
}

// siku dua segmen: titik siku dari bahu->tangan, menekuk
// ke bawah-belakang-luar (out = arah keluar sisi lengan),
// panjang lengan atas/bawah dijaga, jangkauan di-clamp.
pub(crate) fn elbow_point(sh: Vec3, hand: Vec3, out: Vec3)
    -> Vec3 {
    let (upper, fore) = (0.34f32, 0.32f32);
    let delta = hand - sh;
    let raw = delta.length().max(0.001);
    let dist = raw.min((upper + fore) * 0.995);
    let dir = delta / raw;
    let a = ((upper * upper - fore * fore + dist * dist)
        / (2.0 * dist)).clamp(-upper, upper);
    let h = (upper * upper - a * a).max(0.0).sqrt();
    // arah tekuk: komponen out tegak lurus garis bahu-tangan
    let bend = out - dir * out.dot(dir);
    let bend = if bend.length_squared() < 0.001 {
        vec3(0.0, -1.0, 0.0)
    } else { bend.normalize() };
    sh + dir * a + bend * h
}
// (dot, side) kecepatan vs hadap badan: maju 1, strafe
// murni (0, +-1), backpedal -1; diam = (1, 0) netral.
pub(crate) fn move_dot_side(vel: Vec2, facing: Vec2)
    -> (f32, f32) {
    let v = vel.normalize_or_zero();
    let f = facing.normalize_or_zero();
    if v == Vec2::ZERO || f == Vec2::ZERO {
        return (1.0, 0.0);
    }
    (v.dot(f).clamp(-1.0, 1.0),
     v.dot(vec2(-f.y, f.x)).clamp(-1.0, 1.0))
}
// ayunan kaki/tangan depan-belakang diskala dot gerak:
// strafe murni ayunan depan-belakang hilang (kaki
// shuffle menyamping di voxel_person), backpedal
// ayunan berbalik arah, bukan jalan maju di tempat mundur.
pub(crate) fn strafe_swing(walk: f32, speed: f32,
                           dot: f32) -> f32 {
    // amplitudo memudar ikut kecepatan, bukan pop di speed 0
    walk.sin() * 0.80 * smooth01(
        if speed.is_finite() { speed } else { 0.0 })
        * if dot.is_finite() { dot.clamp(-1.0, 1.0) }
          else { 1.0 }
}
// SATU sumber pose tangan hero: badan (voxel_person) dan
// senjata (weapon3d) membaca titik yang sama, jadi grip
// tidak pernah melayang lepas dari tangan. Koordinat lokal:
// (samping, depan, tinggi m) relatif kaki, hadap = +depan.
// Kembali (tangan kanan, tangan kiri).
#[allow(clippy::too_many_arguments)]
#[cfg_attr(not(test), allow(dead_code))] // wrapper tes; produksi _dot
pub(crate) fn hand_anchors(weapon: usize, atk: f32, skill: f32,
    guard: bool, bow_draw: f32, time: f32, jump: f32,
    walk: f32, moving: bool, dash: bool, combo: u8)
    -> ((f32, f32, f32), (f32, f32, f32)) {
    hand_anchors_dot(weapon, atk, skill, guard, bow_draw,
                     time, jump, walk, moving, dash, combo, 1.0)
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn hand_anchors_dot(weapon: usize, atk: f32,
    skill: f32, guard: bool, bow_draw: f32, time: f32,
    jump: f32, walk: f32, moving: bool, dash: bool,
    combo: u8, move_dot: f32)
    -> ((f32, f32, f32), (f32, f32, f32)) {
    hand_anchors_ex(weapon, atk, skill, guard, bow_draw, time,
                    jump, walk, moving, dash, combo, move_dot,
                    0.0, false, 0.0, 0)
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn hand_anchors_ex(weapon: usize, atk: f32,
    skill: f32, guard: bool, bow_draw: f32, time: f32,
    jump: f32, walk: f32, moving: bool, dash: bool,
    combo: u8, move_dot: f32, twohand: f32, thrust: bool,
    broken: f32, bow_class: u8)
    -> ((f32, f32, f32), (f32, f32, f32)) {
    let bob = if moving { (walk * 2.0).sin().abs() * 0.055 }
              else { (time * 2.4).sin() * 0.018 + 0.018 };
    // tangan bebas ikut dot: strafe ayunan menyusut,
    // backpedal berbalik (sama kaki strafe_swing)
    let swing = if moving {
        walk.sin() * 0.30
            * if move_dot.is_finite() {
                move_dot.clamp(-1.0, 1.0)
              } else { 1.0 }
    } else { (time * 1.8).sin() * 0.04 };
    let y = |h: f32| h + bob + jump;
    // tangan kiri bebas berayun lawan langkah
    let free_l = (-0.34, -swing, y(0.72));
    if dash {
        // senjata tertinggal di belakang badan saat dash
        return ((0.36, -0.30, y(0.92)), (-0.34, 0.28, y(0.95)));
    }
    match weapon {
        0 => { // pedang+tameng Souls: combo 4-hit DS3 + ancang/aksi/pulih
            let st = combo_step_data(combo);
            let two = twohand.clamp(0.0, 1.0);
            let sp = if broken > 0.0 {
                        souls_guard_break_pose(1.0 - broken)
                     } else if thrust && atk >= 0.0 {
                        souls_thrust_pose(atk, two)
                     } else if guard && atk < 0.0 {
                        souls_guard_pose()
                     } else { souls_sword_combo_pose(atk, combo) };
            let yc = |h: f32| y(h - sp.crouch);
            // pose siaga untuk blend masuk/keluar tanpa pop
            let idle_r = (0.38, 0.02 + swing * 0.25, y(0.91));
            let idle_l = (-0.28, 0.34 + swing * 0.15, y(0.97));
            let mix3 = |a: (f32, f32, f32), b: (f32, f32, f32),
                        t: f32| (a.0 + (b.0 - a.0) * t,
                                 a.1 + (b.1 - a.1) * t,
                                 a.2 + (b.2 - a.2) * t);
            if broken > 0.0 {
                // guard break: kedua lengan terlempar terbuka,
                // tameng jauh ke samping-belakang; blend oleh
                // faktor terbuka (0 di awal/akhir = siaga)
                let o = sp.broken;
                return (mix3(idle_r,
                             (0.38 + 0.30 * o, -0.28 * o, yc(0.78)), o),
                        mix3(idle_l,
                             (-0.34 - 0.42 * o, 0.30 - 0.55 * o,
                              yc(0.82)), o));
            }
            if thrust && atk >= 0.0 {
                // tusuk: ancang tarik ke pinggang (ext negatif),
                // lunge lurus koridor; amplop blend ke siaga
                // di kedua ujung pose
                let ext = sp.sweep;
                let r = (0.14 - 0.06 * two,
                         0.02 + 0.64 * ext,
                         yc(1.06));
                let l1 = (-0.34, -0.30 * ext, yc(0.92));
                let l2 = (r.0 - 0.10, r.1 - 0.16, r.2 - 0.04);
                let l = mix3(l1, l2, two);
                let env = thrust_envelope(atk);
                return (mix3(idle_r, r, env),
                        mix3(idle_l, l, env));
            }
            let r = if skill >= 0.0 {
                (0.30, 0.34, y(1.30 + skill * 0.25))
            } else if atk >= 0.0 {
                // DS3 4-hit: H1 cleave naik, H2 cross-cut turun, H3 waist sweep,
                // H4 overhead apex (0..0.34) -> heavy slam (0.34..0.64) -> heave bahu
                let c4 = combo % 4;
                let a = (st.sign * (-st.sweep / 2.0 + st.sweep * sp.sweep) * 0.55).clamp(-0.92, 0.92);
                let (lat, fwd, lift) = match c4 {
                    0 => (a.sin() * 0.52 + 0.12, a.cos() * 0.52 + sp.step * 0.35, -0.22 + 0.56 * sp.sweep),
                    1 => (a.sin() * 0.52 + 0.10, a.cos() * 0.52 + sp.step * 0.35, 0.44 - 0.58 * sp.sweep),
                    2 => (a.sin() * 0.48 + 0.14, a.cos() * 0.52 + sp.step * 0.34, -0.10),
                    _ => if atk < 0.34 {
                        let k = smooth01(atk / 0.34);
                        (0.14 * (1.0 - k), 0.12 + 0.10 * k, 0.54 * k)
                    } else if atk < 0.64 {
                        let k = smooth01((atk - 0.34) / 0.30);
                        (0.06, 0.22 + 0.44 * k, 0.54 - 0.88 * k)
                    } else {
                        let k = smooth01((atk - 0.64) / 0.36);
                        (0.06 + 0.32 * k, 0.66 - 0.64 * k, -0.34 + 0.36 * k)
                    }
                };
                (lat, fwd, yc(1.08 + lift))
            } else if guard { (0.24, 0.18, yc(1.02)) }
            else { (0.38, 0.02 + swing * 0.25, yc(0.98)) };
            // tameng: depan saat siaga/block, tertarik
            // belakang counter-balance saat pedang berayun
            let l = if guard { (-0.16, 0.50, yc(1.08)) }
                    else if skill >= 0.0 { (-0.28, 0.34, y(1.14)) }
                    else if atk >= 0.0 {
                        (-0.32, 0.40 - sp.shield_back, yc(1.04))
                    } else { (-0.28, 0.34 + swing * 0.15, yc(1.04)) };
            if two > 0.0 {
                // dua tangan: kiri pindah ke gagang dekat
                // kanan (tameng digambar di punggung weapon3d),
                // kanan lebih ke tengah + terangkat overhead
                let r2 = (r.0 * 0.55, r.1 + 0.06,
                          r.2 + 0.10 * two);
                let grip = (r2.0 - 0.12, r2.1 - 0.10, r2.2 - 0.05);
                let l = (l.0 + (grip.0 - l.0) * two,
                         l.1 + (grip.1 - l.1) * two,
                         l.2 + (grip.2 - l.2) * two);
                let r = (r.0 + (r2.0 - r.0) * two,
                         r.1 + (r2.1 - r.1) * two,
                         r.2 + (r2.2 - r.2) * two);
                return (r, l);
            }
            (r, l)
        }
        1 => { // tombak Souls: 1T grip tengah + tameng,
            // shield-poke kanan saja, 2T kiri pivot depan
            let two = twohand.clamp(0.0, 1.0);
            let poke = guard && atk >= 0.0 && two < 0.5;
            let sp = souls_spear_pose(atk, combo, two, poke);
            let ext = sp.sweep;
            let yc = |h: f32| y(h - sp.crouch);
            if broken > 0.0 {
                let o = souls_guard_break_pose(1.0 - broken).broken;
                return ((0.34 + 0.28 * o, -0.24 * o, yc(0.82)),
                        (-0.34 - 0.42 * o, 0.34 - 0.52 * o,
                         yc(0.86)));
            }
            // satu tangan: kanan di tengah poros dekat ketiak,
            // kiri tameng terkunci depan dada (poke tidak
            // bergerak); normal counter-balance kecil
            let r1 = if skill >= 0.0 {
                (0.24, 0.34, yc(1.18))
            } else if atk >= 0.0 {
                (0.26 - 0.10 * ext.max(0.0),
                 0.02 + if poke { 0.95 } else { 0.66 } * ext,
                 yc(1.06))
            } else { (0.28, -0.02 + swing * 0.10, yc(1.04)) };
            let l1 = if guard || poke {
                (-0.17, 0.50, yc(1.10)) // terkunci depan dada
            } else if atk >= 0.0 {
                (-0.30, 0.38 - 0.16 * ext.max(0.0), yc(1.06))
            } else { (-0.24, 0.40 + swing * 0.08, yc(1.06)) };
            // dua tangan: kiri pivot jauh di depan, kanan
            // pendorong belakang; Partizan memutar pasangan
            // tangan mengelilingi pusat badan
            let partizan = spear_partizan(combo, SPEAR_MODE_TWOHAND)
                || (combo % 4 == 2 && two > 0.25);
            let wide_sweep = partizan || (combo % 4 == 2);
            let ang = if wide_sweep && atk >= 0.0 {
                let env = smooth01(atk / SPEAR_COIL_END)
                    * (1.0 - smooth01((atk - SPEAR_THRUST_END)
                                      / (1.0 - SPEAR_THRUST_END)));
                let mag = if partizan { 1.12 } else { 0.85 };
                spear_step_data(combo).sign
                    * (-mag + 2.0 * mag * smooth01(
                        (atk - SPEAR_COIL_END) / 0.30)) * env
            } else { 0.0 };
            let rot = |q: (f32, f32, f32)| {
                let (sn, cs) = (ang.sin(), ang.cos());
                (q.0 * cs + q.1 * sn, -q.0 * sn + q.1 * cs, q.2)
            };
            let r2 = rot(if skill >= 0.0 {
                (0.18, 0.10, yc(1.14))
            } else if atk >= 0.0 {
                (0.16, -0.14 + 0.50 * ext, yc(1.04))
            } else { (0.20, -0.10 + swing * 0.08, yc(1.02)) });
            let l2 = rot(if skill >= 0.0 {
                (-0.02, 0.58, yc(1.18))
            } else if atk >= 0.0 {
                (-0.04, 0.40 + 0.42 * ext, yc(1.08))
            } else { (-0.02, 0.42 + swing * 0.05, yc(1.06)) });
            let mix = |a: (f32, f32, f32), b: (f32, f32, f32)| {
                (a.0 + (b.0 - a.0) * two,
                 a.1 + (b.1 - a.1) * two,
                 a.2 + (b.2 - a.2) * two)
            };
            (mix(r1, r2), mix(l1, l2))
        }
        2 => { // busur: kiri memegang grip, kanan di nock tali (+ crouch/power combo ER)
            let bsp = souls_bow_combo_pose(combo, bow_draw, atk, bow_class);
            let yb = |h: f32| y(h - bsp.crouch);
            if bow_draw > 0.0 {
                let bc = bow_class_data(bow_class);
                let curve = bow_pull_curve_c(bow_draw, bow_class);
                let pull = curve * (0.34 + bow_class as f32 * 0.04);
                let grip_f = 0.62 + bow_class as f32 * 0.015;
                let ramp = ((bow_draw - bc.draw_full) / 0.2)
                    .clamp(0.0, 1.0);
                let hold = (time * 1.7).sin() * 0.012 * ramp;
                let sway = (time * 1.3).sin() * 0.006 * ramp;
                ((-0.10 + 0.06 * curve + sway,
                  grip_f - 0.10 - pull, yb(1.30 + hold)),
                 (-0.10 - 0.03 * curve + sway, grip_f,
                  yb(1.30 + hold)))
            } else if atk >= 0.0 {
                let vib = (atk * 28.0).sin() * 0.02 * (1.0 - atk);
                let grip_f = 0.62 + bow_class as f32 * 0.015;
                let nock_f = grip_f - 0.44
                    - bow_class as f32 * 0.04;
                ((-0.04 + atk * 0.24,
                  nock_f - atk * 0.10 + vib
                      - (atk * std::f32::consts::PI).sin() * 0.05,
                  yb(1.30 - atk * 0.34)),
                 (-0.13 - atk * 0.15,
                  grip_f - atk * 0.30
                      + (atk * std::f32::consts::PI).sin() * 0.04,
                  yb(1.30 - atk * 0.24)))
            } else if guard {
                ((0.20, 0.42, yb(1.12)), (-0.22, 0.44, yb(1.12)))
            } else {
                ((0.34, -swing, y(0.74)),
                 (-0.36, 0.22 + swing * 0.3, y(0.92)))
            }
        }
        _ => { // mage: kanan tongkat terangkat, kiri gestur cast
            let swing_a = if atk >= 0.0 {
                (atk * std::f32::consts::PI).sin() } else { 0.35 };
            let lift = match combo {
                2 => -0.16, 4 => 0.38, 6 => 0.52, 8 => 0.66,
                3 => 0.22, 5 => 0.14, 7 => -0.06, _ => 0.0 };
            let r = if skill >= 0.0 {
                (0.30, 0.32, y(1.42))
            } else if guard { (0.18, 0.44, y(1.14)) }
            else { (0.36, 0.26, y(0.98 + lift * swing_a * 0.55)) };
            let l = if skill >= 0.0 || atk >= 0.0 {
                (-0.26, 0.42, y(1.16))
            } else if guard { (-0.16, 0.42, y(1.10)) }
            else { free_l };
            (r, l)
        }
    }
}
// tangan mage Souls: cast/2T dari mage_cast_hands
// (combat.rs, beda per elemen+kind), guard/idle lama
#[allow(clippy::too_many_arguments)]
pub(crate) fn hand_anchors_mage(atk: f32, skill: f32,
        guard: bool, time: f32, jump: f32, walk: f32,
        moving: bool, dash: bool, combo: u8, move_dot: f32,
        twohand: f32, broken: f32, mage_cast: f32,
        mage_kind: u8, mage_element: u8)
    -> ((f32, f32, f32), (f32, f32, f32)) {
    let (sl_on, sl_ang, sl_alpha) = mage_slicer_phase(atk, mage_cast, combo);
    let (mut r, mut l) = if !dash && broken <= 0.0
        && (mage_cast >= 0.0 || twohand > 0.0) {
        let bob = if moving {
            (walk * 2.0).sin().abs() * 0.055
        } else { (time * 2.4).sin() * 0.018 + 0.018 };
        let (r, l) = mage_cast_hands(mage_cast, mage_kind,
                                     mage_element, twohand);
        let y = |h: f32| h + bob + jump;
        ((r.0, r.1, y(r.2)), (l.0, l.1, y(l.2)))
    } else {
        hand_anchors_ex(3, atk, skill, guard, 0.0, time, jump,
                        walk, moving, dash, combo, move_dot,
                        twohand, false, broken, 0)
    };
    if !dash && broken <= 0.0 && sl_on {
        r.0 += sl_ang.sin() * 0.24 * sl_alpha;
        r.1 += 0.18 * sl_alpha;
        r.2 += -sl_ang * 0.18 * sl_alpha;
        l.1 = l.1.max(0.28);
    }
    (r, l)
}
// gambar satu orang voxel; pos unit game (kaki), dir hadap,
// scale 1 = 1,7 m. alpha <1 untuk afterimage dash/kedip kebal.
#[allow(clippy::too_many_arguments)]
fn voxel_person(bt: &mut B, pos: Vec2, dir: Vec2,
                           style: PersonStyle, pose: PersonPose,
                           scale: f32, alpha: f32) {
    // kaki di elevasi tanah tile (interior rata 0)
    bt.y_off = ground_y(pos) + pose.ground_off;
    let d = dir.normalize_or_zero();
    let d = if d == Vec2::ZERO { vec2(0.0, 1.0) } else { d };
    let side = vec2(-d.y, d.x);
    let (x, z) = (pos.x / T, pos.y / T);
    let s = scale;
    let a = |c: Color| Color::new(c.r, c.g, c.b, alpha);
    // Bayangan indigo-slate terarah matahari memanjang
    let shs = s * (1.0 - pose.jump.min(1.0) * 0.45);
    bt.shadow_dir(x, z, 0.40 * shs, 0.30 * shs,
                  pose.sun_sh.0 * 1.65 * shs, pose.sun_sh.1 * 1.45 * shs,
                  alpha * pose.sun_sh.2);
    // lokomosi prosedural: pinggul/dada/kepala/lean/kain
    let air = if pose.jump > 0.05 {
        (pose.jump_v.abs() / 6.0).clamp(0.0, 1.0)
    } else { 0.0 };
    let loco = loco_pose(pose.walk, pose.speed, pose.move_dot,
                         pose.move_side, pose.time, pose.moving,
                         air, (pose.land / 0.28).clamp(0.0, 1.0),
                         pose.turn);
    let bob = loco.bob;
    // Souls pedang+tameng: stance rendah/twist/langkah/
    // recoil hanya hero pedang; senjata lain pose lama
    let souls = if pose.weapon == 1 && !pose.dash {
        if pose.broken > 0.0 {
            let bp = souls_guard_break_pose(1.0 - pose.broken);
            souls_pose_blend(souls_spear_pose(-1.0, pose.combo,
                                              pose.twohand, false),
                             bp, bp.broken)
        } else if pose.guard && pose.atk < 0.0 {
            let g = souls_spear_guard_pose(pose.twohand);
            let i = souls_spear_pose(-1.0, pose.combo,
                                     pose.twohand, false);
            souls_pose_blend(i, g, pose.guard_blend)
        } else {
            souls_spear_pose(pose.atk, pose.combo, pose.twohand,
                             pose.guard && pose.atk >= 0.0
                                 && pose.twohand < 0.5)
        }
    } else if pose.weapon == 0 && !pose.dash {
        if pose.broken > 0.0 {
            let bp = souls_guard_break_pose(1.0 - pose.broken);
            souls_pose_blend(souls_sword_pose(-1.0, 1.0), bp,
                             bp.broken)
        } else if pose.thrust && pose.atk >= 0.0 {
            souls_pose_blend(souls_sword_pose(-1.0, 1.0),
                souls_thrust_pose(pose.atk, pose.twohand),
                thrust_envelope(pose.atk))
        } else if pose.guard && pose.atk < 0.0 {
            let g = souls_guard_pose();
            let i = souls_sword_pose(-1.0, 1.0);
            let t = pose.guard_blend.clamp(0.0, 1.0);
            SoulsPose { sweep: 0.0,
                crouch: i.crouch + (g.crouch - i.crouch) * t,
                twist: i.twist + (g.twist - i.twist) * t,
                step: g.step * t, shield_back: 0.0,
                lean: i.lean + (g.lean - i.lean) * t,
                twohand: pose.twohand, thrust: -1.0, broken: 0.0 }
        }
        else { let mut sp = souls_sword_combo_pose(pose.atk, pose.combo);
               sp.twohand = pose.twohand; sp }
    } else if pose.weapon == 2 && !pose.dash {
        souls_bow_combo_pose(pose.combo, pose.bow_draw, pose.atk,
                             pose.bow_class)
    } else if pose.weapon == 3 && !pose.dash
            && pose.mage_element <= 4 {
        if pose.broken > 0.0 {
            let bp = souls_guard_break_pose(1.0 - pose.broken);
            souls_pose_blend(souls_mage_pose(-1.0, 255,
                                             pose.mage_element,
                                             pose.twohand),
                             bp, bp.broken)
        } else {
            souls_mage_pose(pose.mage_cast, pose.mage_kind,
                            pose.mage_element, pose.twohand)
        }
    } else { SoulsPose { sweep: 0.0, crouch: 0.0, twist: 0.0,
                         step: 0.0, shield_back: 0.0, lean: 0.0,
                         twohand: 0.0, thrust: -1.0, broken: 0.0 } };
    // roll/dash: tuck memuncak tengah roll, bukan lean kaku
    let roll = if pose.dash_p >= 0.0 {
        (pose.dash_p.clamp(0.0, 1.0) * std::f32::consts::PI).sin()
    } else if pose.dash { 0.7 } else { 0.0 };
    let crouch = souls.crouch + loco.crouch
        + pose.recoil.clamp(0.0, 1.0) * 0.06 + roll * 0.16;
    let bob = bob - crouch;
    let lean = if pose.dash { 0.35 + roll * 0.45 }
               else if pose.hurt > 0.2 { -0.3 }
               else { loco.lean };
    let bow_curve = if pose.weapon == 2 && pose.bow_draw > 0.0 {
        bow_pull_curve_c(pose.bow_draw, pose.bow_class)
    } else { 0.0 };
    let lean = lean + souls.lean - pose.recoil.clamp(0.0, 1.0) * 0.38
        - bow_class_data(pose.bow_class).lean * bow_curve;
    // base ikut sway pinggul menyamping + lean_side belokan
    let base = vec3(x + (d.x * (lean * 0.18 + souls.step * 0.30)
                         + side.x * (loco.sway
                                     + loco.lean_side * 0.14)) * s,
                    (bob + pose.jump) * s,
                    z + (d.y * (lean * 0.18 + souls.step * 0.30)
                         + side.y * (loco.sway
                                     + loco.lean_side * 0.14)) * s);
    let swing = if pose.jump > 0.05 { 0.55 } // kaki menekuk di udara
                else if pose.moving {
                    strafe_swing(pose.walk, pose.speed,
                                 pose.move_dot)
                }
                else { (pose.time * 1.8).sin() * 0.05 };
    // kaki IK dua segmen: lutut menekuk ke depan, kaki
    // menapak tanah di titiknya sendiri (lereng/tangga:
    // ground_y_smooth per kaki, clamp undakan 0,45).
    // Stance Souls: kaki selebar bahu, depan melangkah
    // root-motion saat ayun, belakang menahan; recoil
    // block kaki geser mundur menyerap.
    for (sgn, ph) in [(-1.0f32, swing), (1.0, -swing)] {
        let shuffle = if pose.moving {
            pose.walk.sin() * 0.08
                * pose.move_side.clamp(-1.0, 1.0)
        } else { 0.0 };
        let stance = if pose.weapon == 0 { 0.19 }
            else if pose.weapon == 1 { 0.22 }
            else if pose.weapon == 2 && pose.bow_draw > 0.0 {
                0.13 + pose.bow_class as f32 * 0.04 * bow_curve
            } else if pose.weapon == 3
                    && pose.mage_cast >= 0.0 { 0.20
            } else { 0.13 };
        let hip = base + vec3(
            side.x * (sgn * stance + shuffle) * s
                + d.x * (souls.twist + loco.hip_yaw) * sgn * 0.10 * s,
            (0.82 + bob + pose.jump) * s,
            side.y * (sgn * stance + shuffle) * s
                + d.y * (souls.twist + loco.hip_yaw) * sgn * 0.10 * s);
        // target kaki lokal (depan, tinggi): ayun jalan +
        // langkah depan Souls (kaki kanan) / tahan belakang
        let step_f = if sgn > 0.0 { souls.step }
                     else { -souls.step * 0.55 };
        let recoil_back = -pose.recoil.clamp(0.0, 1.0) * 0.16;
        // stance archer: kaki depan (kiri) lurus maju,
        // kaki belakang menekuk menahan; Great paling lebar.
        // Upper/lower blending: kaki tetap stance saat
        // strafe, dada aim-offset di chest_off.
        let bow_stance = if pose.weapon == 2
            && pose.bow_draw > 0.0 {
            if sgn < 0.0 { 0.18 + pose.bow_class as f32 * 0.08 }
            else { -(0.14 + pose.bow_class as f32 * 0.08) }
        } else { 0.0 };
        let fwd_off = ph.sin() * 0.62 + lean * 0.10
            + step_f + recoil_back + bow_stance * bow_curve * (1.0 - pose.speed.clamp(0.0, 1.0) * 0.7)
            + if pose.dash { sgn * roll * 0.22 } else { 0.0 };
        let foot_local = vec2(
            pos.x + (side.x * (sgn * stance + shuffle)
                     + d.x * fwd_off) * T * s,
            pos.y + (side.y * (sgn * stance + shuffle)
                     + d.y * fwd_off) * T * s);
        let gy = (ground_y_smooth(foot_local)
                  - ground_y(pos)).clamp(-0.45, 0.45);
        let foot_y = if pose.jump > 0.05 {
            // udara: kaki depan menekuk, belakang menjulur
            (0.18 + pose.jump
             + if sgn > 0.0 { 0.14 } else { -0.05 }) * s
        } else if pose.dash {
            (gy + roll * 0.10) * s
        } else {
            // footwork: hanya kaki ayun terangkat
            (gy + foot_lift_at(pose.walk, sgn,
                               loco.foot_lift)
                 * pose.move_dot.abs().max(0.35)) * s
        }; // ground_off sudah di bt.y_off
        let foot = vec3(
            x + (side.x * (sgn * stance + shuffle)
                 + d.x * fwd_off) * s,
            foot_y,
            z + (side.y * (sgn * stance + shuffle)
                 + d.y * fwd_off) * s);
        // lutut IK bidang sagital (depan, tinggi)
        // clamp target kaki ke jangkauan paha+betis dari
        // pinggul nyata (lean/step/jump ikut): betis tidak
        // melar di turunan/tangga
        let hip_fwd = lean * 0.18 + souls.step * 0.30;
        let (mut ff, mut fy) = (fwd_off, foot.y / s);
        let (dx, dy) = (ff - hip_fwd, fy - hip.y / s);
        let dist = (dx * dx + dy * dy).sqrt();
        if dist > 0.87 {
            ff = hip_fwd + dx / dist * 0.87;
            fy = hip.y / s + dy / dist * 0.87;
        }
        let foot = vec3(x + (side.x * (sgn * stance + shuffle)
                              + d.x * ff) * s, fy * s,
                        z + (side.y * (sgn * stance + shuffle)
                             + d.y * ff) * s);
        let knee2 = knee_ik((hip_fwd, hip.y / s),
                            (ff, fy), 0.44, 0.44);
        let knee = vec3(
            x + (side.x * (sgn * stance + shuffle)
                 + d.x * knee2.0) * s,
            knee2.1 * s,
            z + (side.y * (sgn * stance + shuffle)
                 + d.y * knee2.0) * s);
        limb_to(bt, hip, knee, side, d, 0.20 * s,
                TX_WALL_WHITE, a(style.bottom));
        limb_to(bt, knee, foot, side, d, 0.17 * s,
                TX_WALL_WHITE, a(style.bottom));
        obox(bt, foot + vec3(d.x * 0.05 * s, 0.0, d.y * 0.05 * s),
             side, d, 0.11 * s, 0.16 * s, foot.y, foot.y + 0.10 * s,
             TX_WOOD, a(Color::new(0.30, 0.20, 0.16, 1.0)));
    }
    if style.skirt {
        // rok Alumbu trapesium + border tenun emas bawah
        let corner = |ss: f32, ff: f32, y: f32| vec3(
            base.x + side.x * ss + d.x * ff, y,
            base.z + side.y * ss + d.y * ff);
        box8(bt,
             [corner(-0.24 * s, 0.17 * s, 1.02 * s + (bob + pose.jump) * s),
              corner(0.24 * s, 0.17 * s, 1.02 * s + (bob + pose.jump) * s),
              corner(0.24 * s, -0.17 * s, 1.02 * s + (bob + pose.jump) * s),
              corner(-0.24 * s, -0.17 * s, 1.02 * s + (bob + pose.jump) * s)],
             [corner(-0.38 * s, 0.30 * s, 0.38 * s + (bob + pose.jump) * s),
              corner(0.38 * s, 0.30 * s, 0.38 * s + (bob + pose.jump) * s),
              corner(0.38 * s, -0.30 * s, 0.38 * s + (bob + pose.jump) * s),
              corner(-0.38 * s, -0.30 * s, 0.38 * s + (bob + pose.jump) * s)],
             TX_SKIRT, a(style.bottom));
        let hem = base + vec3(
            (side.x * loco.cloth - d.x * loco.cloth.abs()) * s,
            0.0,
            (side.y * loco.cloth - d.y * loco.cloth.abs()) * s);
        obox(bt, hem, side, d, 0.39 * s, 0.31 * s,
             0.38 * s + (bob + pose.jump) * s, 0.47 * s + (bob + pose.jump) * s,
             TX_SARUNG, a(style.accent));
    }
    obox(bt, base, side, d, 0.10 * s, 0.09 * s,
         1.30 * s + (bob + pose.jump) * s, 1.42 * s + (bob + pose.jump) * s,
         TX_SKIN, a(style.skin));
    let chest_off = loco.chest_yaw + souls.twist * 0.6
        + bow_curve * (0.35
            - pose.move_side.clamp(-1.0, 1.0) * 0.18);
    let chest = base + vec3(
        (side.x * loco.lean_side * 0.10
         + d.x * lean * 0.10) * s, 0.0,
        (side.y * loco.lean_side * 0.10
         + d.y * lean * 0.10) * s);
    {
        let c = |ss: f32, ff: f32, y: f32| vec3(
            base.x + side.x * ss + d.x * ff, y,
            base.z + side.y * ss + d.y * ff);
        let ct = |ss: f32, ff: f32, y: f32| vec3(
            chest.x + side.x * ss
                + d.x * (ff + chest_off * ss * 0.55), y,
            chest.z + side.y * ss
                + d.y * (ff + chest_off * ss * 0.55));
        // segmen bawah pinggul->pinggang: tenun Karawo Gorontalo
        box8(bt,
             [c(-0.26*s,0.16*s,1.10*s+(bob+pose.jump)*s), c(0.26*s,0.16*s,1.10*s+(bob+pose.jump)*s),
              c(0.26*s,-0.16*s,1.10*s+(bob+pose.jump)*s), c(-0.26*s,-0.16*s,1.10*s+(bob+pose.jump)*s)],
             [c(-0.23*s,0.15*s,0.80*s+(bob+pose.jump)*s), c(0.23*s,0.15*s,0.80*s+(bob+pose.jump)*s),
              c(0.23*s,-0.15*s,0.80*s+(bob+pose.jump)*s), c(-0.23*s,-0.15*s,0.80*s+(bob+pose.jump)*s)],
             TX_KARAWO, a(style.top));
        // segmen dada pinggang->bahu (counter-rotation)
        box8(bt,
             [ct(-0.30*s,0.18*s,1.36*s+(bob+pose.jump)*s), ct(0.30*s,0.18*s,1.36*s+(bob+pose.jump)*s),
              ct(0.30*s,-0.18*s,1.36*s+(bob+pose.jump)*s), ct(-0.30*s,-0.18*s,1.36*s+(bob+pose.jump)*s)],
             [ct(-0.26*s,0.16*s,1.08*s+(bob+pose.jump)*s), ct(0.26*s,0.16*s,1.08*s+(bob+pose.jump)*s),
              ct(0.26*s,-0.16*s,1.08*s+(bob+pose.jump)*s), ct(-0.26*s,-0.16*s,1.08*s+(bob+pose.jump)*s)],
             TX_KARAWO, a(style.top));
        // punggung baju authored + simpul sabuk belakang
        let bk = |ss: f32, y: f32| vec3(
            base.x + side.x * ss - d.x * 0.185 * s, y,
            base.z + side.y * ss - d.y * 0.185 * s);
        bt.quad([bk(0.27*s,0.80*s+(bob+pose.jump)*s), bk(-0.27*s,0.80*s+(bob+pose.jump)*s),
                 bk(-0.27*s,1.34*s+(bob+pose.jump)*s), bk(0.27*s,1.34*s+(bob+pose.jump)*s)],
                TX_CLOTH_BACK, a(style.top));
    }
    {
        let f = |ss: f32, y: f32| vec3(
            base.x + side.x * ss + d.x * 0.185 * s, y,
            base.z + side.y * ss + d.y * 0.185 * s);
        bt.quad([f(-0.27 * s, 0.80 * s + (bob + pose.jump) * s),
                 f(0.27 * s, 0.80 * s + (bob + pose.jump) * s),
                 f(0.27 * s, 1.34 * s + (bob + pose.jump) * s),
                 f(-0.27 * s, 1.34 * s + (bob + pose.jump) * s)],
                TX_CLOTH, a(style.top));
    }
    // sabuk tenun Lipa + pending emas Lalahu di pinggang
    obox(bt, base, side, d, 0.29 * s, 0.19 * s,
         0.96 * s + (bob + pose.jump) * s, 1.08 * s + (bob + pose.jump) * s,
         TX_SARUNG, a(style.accent));
    cube_at(bt, base + vec3(d.x * 0.22 * s, (1.02 + bob + pose.jump) * s,
                            d.y * 0.22 * s),
            0.15 * s, TX_GOLDTRIM, a(WHITE));
    if style.hat == 5 {
        // Selendang Sampir Hana: selempang tenun diagonal bahu kiri -> pinggul kanan
        let sh_l = chest + vec3(-side.x * 0.24 * s + d.x * 0.20 * s,
                                (1.33 + bob + pose.jump) * s,
                                -side.y * 0.24 * s + d.y * 0.20 * s);
        let hip_r = base + vec3(side.x * 0.24 * s + d.x * 0.20 * s,
                                (0.86 + bob + pose.jump) * s,
                                side.y * 0.24 * s + d.y * 0.20 * s);
        beam_cubes(bt, sh_l, hip_r, 0.085 * s, TX_SARUNG, a(style.bottom));
    }
    // ekor kain sabuk belakang: ayun kain sekunder
    for sgn in [-1.0f32, 1.0] {
        let root = base + vec3(
            (side.x * sgn * 0.10 - d.x * 0.20) * s,
            (1.02 + bob + pose.jump) * s,
            (side.y * sgn * 0.10 - d.y * 0.20) * s);
        let tip = root + vec3(
            (side.x * (sgn * 0.06 + loco.cloth)
             - d.x * (0.16 + roll * 0.20
                      + loco.arm_amp * 0.10)) * s,
            -0.34 * s,
            (side.y * (sgn * 0.06 + loco.cloth)
             - d.y * (0.16 + roll * 0.20
                      + loco.arm_amp * 0.10)) * s);
        beam_cubes(bt, root, tip, 0.07 * s, TX_SARUNG,
                   a(style.accent));
    }
    if style.apron { // celemek pedagang: bidang depan + saku
        let f = |ss: f32, y: f32| vec3(
            base.x + side.x * ss + d.x * 0.20 * s, y,
            base.z + side.y * ss + d.y * 0.20 * s);
        bt.quad([f(-0.21 * s, 0.62 * s + (bob + pose.jump) * s),
                 f(0.21 * s, 0.62 * s + (bob + pose.jump) * s),
                 f(0.21 * s, 1.24 * s + (bob + pose.jump) * s),
                 f(-0.21 * s, 1.24 * s + (bob + pose.jump) * s)],
                TX_APRON, a(WHITE));
    }
    // lengan: kiri ayun lawan kaki; kanan pose aksi/kerja
    let work_ang = match pose.work {
        1 => -0.9 + (pose.time * 3.2).sin() * 0.75, // mencangkul
        2 => -1.15,                                 // memegang pancing
        3 => -0.7 + (pose.time * 4.0).sin() * 0.35, // gestur dagang
        4 => -0.85,                                 // memegang buku
        5 => -0.8 + (pose.time * 2.6).sin() * 0.55, // menyapu
        6 => -0.55,                                 // tangan di depan
        7 => -0.35,                                 // kesal
        8 => -2.45 + (pose.time * 5.0).sin() * 0.25, // garuk kepala
        9 => -2.6 + (pose.time * 6.0).sin() * 0.4,  // melambai
        _ => swing,
    };
    let arm_r = if pose.atk >= 0.0 {
        -2.3 + pose.atk * 3.1 // ayunan serang dari atas ke depan
    } else if pose.skill >= 0.0 {
        -2.9 + pose.skill * 1.2
    } else if pose.guard {
        -1.35
    } else if pose.bow_draw > 0.0 {
        -1.5
    } else if pose.jump > 0.05 {
        -2.5 // lengan terangkat di udara
    } else if pose.dash {
        0.85
    } else if pose.talk {
        -0.75 + (pose.time * 4.4).sin() * 0.4
    } else { work_ang };
    let arm_l = if pose.jump > 0.05 && !pose.guard { -2.2 }
                else if pose.guard || pose.bow_draw > 0.0 { -1.35 }
                else if pose.work == 4 || pose.work == 6 { -0.8 }
                else if pose.work == 7 { -0.35 }
                else { -swing };
    // hero bersenjata: lengan digambar sendi->tangan persis
    // titik grip weapon3d (hand_anchors), bukan sudut bebas
    let anchors = if pose.weapon == 3 {
        Some(hand_anchors_mage(pose.atk, pose.skill,
             pose.guard, pose.time, pose.jump, pose.walk,
             pose.moving, pose.dash, pose.combo,
             pose.move_dot, pose.twohand, pose.broken,
             pose.mage_cast, pose.mage_kind,
             pose.mage_element))
    } else if pose.weapon >= 0 {
        Some(hand_anchors_ex(pose.weapon as usize, pose.atk,
             pose.skill, pose.guard, pose.bow_draw, pose.time,
             pose.jump, pose.walk, pose.moving, pose.dash,
             pose.combo, pose.move_dot, pose.twohand,
             pose.thrust, pose.broken, pose.bow_class))
    } else { None };
    for (sgn, ang) in [(-1.0f32, arm_l), (1.0, arm_r)] {
        let sh = chest + vec3(side.x * sgn * 0.34 * s
                                 + d.x * (souls.twist
                                          + loco.chest_yaw)
                                     * sgn * 0.22 * s,
                             (1.30 + bob + pose.jump) * s,
                             side.y * sgn * 0.34 * s
                                 + d.y * (souls.twist
                                          + loco.chest_yaw)
                                     * sgn * 0.22 * s);
        let hand = if let Some((hr, hl)) = anchors {
            let h = if sgn > 0.0 { hr } else { hl };
            // TANPA offset base (lean/bob/jump): h.2 sudah
            // memuat bob+jump, x/z dari kaki -- persis titik
            // grip weapon3d, tidak dobel saat lompat/dash
            let end = vec3(
                x + (side.x * h.0 + d.x * h.1) * s, h.2 * s,
                z + (side.y * h.0 + d.y * h.1) * s);
            // siku menekuk keluar-bawah-belakang: lengan
            // dua segmen, bukan tongkat lurus ke grip
            // archer: siku tarik segaris bahu-tali ke
            // belakang, siku grip turun mengunci; lain
            // keluar-bawah-belakang
            let out_archer = if pose.weapon == 2 && pose.bow_draw > 0.0 {
                if sgn > 0.0 {
                    vec3(side.x * 0.35 - d.x * 1.0, -0.08,
                         side.y * 0.35 - d.y * 1.0)
                } else {
                    vec3(-side.x * 0.15 - d.x * 0.25, -1.0,
                         -side.y * 0.15 - d.y * 0.25)
                }
            } else {
                vec3(side.x * sgn - d.x * 0.55, -0.85,
                     side.y * sgn - d.y * 0.55)
            };
            let out_base = vec3(side.x * sgn - d.x * 0.55,
                                -0.85,
                                side.y * sgn - d.y * 0.55);
            let out = out_base + (out_archer - out_base)
                * bow_curve;
            let elb = elbow_point(sh, end, out);
            limb_to(bt, sh, elb, side, d, 0.18 * s,
                    TX_KARAWO, a(style.top));
            limb_to(bt, elb, end, side, d, 0.15 * s,
                    TX_KARAWO, a(style.top))
        } else {
            // lengan bebas/kerja juga bersiku: ujung dari
            // sudut ayun, siku menekuk ikut amplitudo
            let end = sh + vec3(d.x * ang.sin() * 0.58 * s,
                                -ang.cos() * 0.58 * s,
                                d.y * ang.sin() * 0.58 * s);
            let out = vec3(side.x * sgn - d.x * 0.4, -0.9,
                           side.y * sgn - d.y * 0.4);
            let elb = elbow_point(sh, end, out);
            limb_to(bt, sh, elb, side, d, 0.18 * s,
                    TX_KARAWO, a(style.top));
            limb_to(bt, elb, end, side, d, 0.15 * s,
                    TX_KARAWO, a(style.top))
        };
        // manset emas di pergelangan + tangan kulit
        cube_at(bt, hand + vec3(0.0, 0.07 * s, 0.0), 0.19 * s,
                TX_GOLDTRIM, a(style.accent));
        cube_at(bt, hand, 0.16 * s, TX_WALL_WHITE, a(style.skin));
    }
    // alat kerja di tangan kanan (cangkul/pancing/buku/sapu)
    if matches!(pose.work, 1 | 2 | 4 | 5) && pose.atk < 0.0 {
        let hand = base + vec3(side.x * 0.34 * s + d.x * 0.42 * s,
                               0.95 * s,
                               side.y * 0.34 * s + d.y * 0.42 * s);
        match pose.work {
            4 => obox(bt, hand, side, d, 0.20 * s, 0.05 * s,
                      hand.y - 0.14 * s, hand.y + 0.16 * s,
                      TX_WALL_WHITE, a(style.accent)),
            2 => beam_cubes(bt, hand,
                            hand + vec3(d.x * 1.15 * s, 0.55 * s,
                                        d.y * 1.15 * s),
                            0.045 * s, TX_WOOD,
                            a(Color::new(0.55, 0.40, 0.26, 1.0))),
            _ => beam_cubes(bt, hand + vec3(0.0, 0.35 * s, 0.0),
                            hand + vec3(d.x * 0.55 * s, -0.85 * s,
                                        d.y * 0.55 * s),
                            0.06 * s, TX_WOOD,
                            a(Color::new(0.60, 0.45, 0.30, 1.0))),
        }
    }
    // kepala + wajah + rambut/topi identitas
    let head_c = chest + vec3(
        (d.x * lean * 0.12 + side.x * loco.head_yaw * 0.18) * s,
        0.0,
        (d.y * lean * 0.12 + side.y * loco.head_yaw * 0.18) * s);
    obox(bt, head_c, side, d, 0.23 * s, 0.21 * s,
         1.46 * s + (bob + pose.jump) * s, 1.74 * s + (bob + pose.jump) * s,
         TX_SKIN, a(style.skin));
    obox(bt, head_c, side, d, 0.18 * s, 0.18 * s,
         1.34 * s + (bob + pose.jump) * s, 1.48 * s + (bob + pose.jump) * s,
         TX_SKIN, a(style.skin));
    // wajah pixel utuh di muka depan (mata/alis/blush/mulut
    // cluster TX_FACE): identitas anime terbaca di zoom HP,
    // menggantikan kubus mata polos
    {
        let f = |ss: f32, y: f32| vec3(
            head_c.x + side.x * ss + d.x * 0.225 * s, y,
            head_c.z + side.y * ss + d.y * 0.225 * s);
        bt.quad([f(-0.23 * s, 1.34 * s + (bob + pose.jump) * s),
                 f(0.23 * s, 1.34 * s + (bob + pose.jump) * s),
                 f(0.23 * s, 1.74 * s + (bob + pose.jump) * s),
                 f(-0.23 * s, 1.74 * s + (bob + pose.jump) * s)],
                [TX_FACE, TX_FACE_F, TX_FACE_OLD]
                    [style.face.min(2) as usize], a(WHITE));
    }
    // rambut atas + belakang + jambang tipis (dilewati saat memakai kerudung Karawo hat==3)
    if style.hat != 3 {
        let hair_tex = if style.face == 1 { TX_HAIR_BROWN }
                       else { TX_HAIR_DARK };
        obox(bt, head_c, side, d, 0.25 * s, 0.23 * s,
             1.64 * s + (bob + pose.jump) * s, 1.80 * s + (bob + pose.jump) * s,
             hair_tex, a(WHITE));
        let back = head_c + vec3(
            (side.x * loco.hair - d.x * 0.16) * s, 0.0,
            (side.y * loco.hair - d.y * 0.16) * s);
        obox(bt, back, side, d, 0.24 * s, 0.09 * s,
             if style.long_hair { 0.95 * s } else { 1.38 * s } + (bob + pose.jump) * s,
             1.72 * s + (bob + pose.jump) * s, hair_tex, a(WHITE));
        for sgn in [-1.0f32, 1.0] {
            let lock = head_c + vec3(
                side.x * sgn * 0.24 * s + d.x * 0.14 * s, 0.0,
                side.y * sgn * 0.24 * s + d.y * 0.14 * s);
            obox(bt, lock, side, d, 0.045 * s, 0.07 * s,
                 (if style.long_hair { 1.05 } else { 1.30 }) * s
                     + (bob + pose.jump) * s,
                 1.70 * s + (bob + pose.jump) * s, TX_WALL_WHITE, a(style.hair));
        }
    }
    if style.beard { // janggut abu trapesium muka depan
        let f = |ss: f32, y: f32| vec3(
            head_c.x + side.x * ss + d.x * 0.24 * s, y,
            head_c.z + side.y * ss + d.y * 0.24 * s);
        bt.quad([f(-0.16 * s, 1.02 * s + (bob + pose.jump) * s),
                 f(0.16 * s, 1.02 * s + (bob + pose.jump) * s),
                 f(0.21 * s, 1.46 * s + (bob + pose.jump) * s),
                 f(-0.21 * s, 1.46 * s + (bob + pose.jump) * s)],
                TX_BEARD, a(WHITE));
    }
    if style.basket { // keranjang anyaman di sisi kiri + sayur
        let bk = base + vec3(-side.x * 0.46 * s, 0.0,
                             -side.y * 0.46 * s);
        obox(bt, bk, side, d, 0.17 * s, 0.15 * s,
             0.52 * s + (bob + pose.jump) * s, 0.86 * s + (bob + pose.jump) * s,
             TX_STRAW, a(Color::new(1.15, 0.95, 0.70, 1.0)));
        cube_at(bt, bk + vec3(0.0, 0.92 * s, 0.0),
                0.20 * s, TX_BUSH, a(WHITE));
    }
    match style.hat {
        1 => { // peci hitam + band emas bawah
            obox(bt, head_c, side, d, 0.24 * s, 0.22 * s,
                 1.70 * s + (bob + pose.jump) * s, 1.88 * s + (bob + pose.jump) * s,
                 TX_WALL_WHITE, a(Color::new(0.12, 0.12, 0.16, 1.0)));
            obox(bt, head_c, side, d, 0.245 * s, 0.225 * s,
                 1.70 * s + (bob + pose.jump) * s, 1.75 * s + (bob + pose.jump) * s,
                 TX_GOLDTRIM, a(WHITE));
        }
        2 => { // destar/ikat kepala (Nelayan & Bandit)
            obox(bt, head_c, side, d, 0.255 * s, 0.235 * s,
                 1.64 * s + (bob + pose.jump) * s, 1.78 * s + (bob + pose.jump) * s,
                 TX_SARUNG, a(style.accent));
            let knot = head_c - vec3(d.x * 0.24 * s, 0.0, d.y * 0.24 * s);
            cube_at(bt, knot + vec3(0.0, (1.68 + bob + pose.jump) * s, 0.0),
                    0.11 * s, TX_SARUNG, a(style.accent));
        }
        6 => { // topi anyaman nipa lebar + pita Tilabataila (bebas z-fighting)
            obox(bt, head_c, side, d, 0.42 * s, 0.40 * s,
                 1.68 * s + (bob + pose.jump) * s, 1.74 * s + (bob + pose.jump) * s,
                 TX_STRAW, a(WHITE));
            obox(bt, head_c, side, d, 0.265 * s, 0.245 * s,
                 1.74 * s + (bob + pose.jump) * s, 1.88 * s + (bob + pose.jump) * s,
                 TX_STRAW, a(Color::new(1.05, 1.0, 0.9, 1.0)));
            obox(bt, head_c, side, d, 0.275 * s, 0.255 * s,
                 1.74 * s + (bob + pose.jump) * s, 1.79 * s + (bob + pose.jump) * s,
                 TX_SARUNG, a(style.accent));
        }
        3 => { // kerudung berlis Karawo: membingkai TX_FACE_F tanpa menutup wajah!
            obox(bt, head_c, side, d, 0.265 * s, 0.215 * s,
                 1.68 * s + (bob + pose.jump) * s, 1.84 * s + (bob + pose.jump) * s,
                 TX_KARAWO, a(style.accent));
            let back_v = head_c - vec3(d.x * 0.14 * s, 0.0, d.y * 0.14 * s);
            obox(bt, back_v, side, d, 0.275 * s, 0.13 * s,
                 1.24 * s + (bob + pose.jump) * s, 1.82 * s + (bob + pose.jump) * s,
                 TX_KARAWO, a(style.accent));
            for sgn in [-1.0f32, 1.0] {
                let cheek = head_c + vec3(side.x * sgn * 0.24 * s + d.x * 0.06 * s,
                                          0.0, side.y * sgn * 0.24 * s + d.y * 0.06 * s);
                obox(bt, cheek, side, d, 0.055 * s, 0.14 * s,
                     1.32 * s + (bob + pose.jump) * s, 1.74 * s + (bob + pose.jump) * s,
                     TX_KARAWO, a(style.accent));
            }
            obox(bt, head_c, side, d, 0.25 * s, 0.20 * s,
                 1.25 * s + (bob + pose.jump) * s, 1.35 * s + (bob + pose.jump) * s,
                 TX_GOLDTRIM, a(style.accent));
        }
        4 => { // mahkota/ikat Paluwala Gorontalo: sayap lengkung + puncak emas
            let pal_col = Color::new(0.40, 0.22, 0.58, 1.0);
            obox(bt, head_c, side, d, 0.27 * s, 0.245 * s,
                 1.68 * s + (bob + pose.jump) * s, 1.82 * s + (bob + pose.jump) * s,
                 TX_SARUNG, a(pal_col));
            obox(bt, head_c, side, d, 0.28 * s, 0.255 * s,
                 1.68 * s + (bob + pose.jump) * s, 1.73 * s + (bob + pose.jump) * s,
                 TX_GOLDTRIM, a(WHITE));
            obox(bt, head_c, side, d, 0.08 * s, 0.07 * s,
                 1.81 * s + (bob + pose.jump) * s, 1.90 * s + (bob + pose.jump) * s,
                 TX_GOLDTRIM, a(WHITE));
            for sgn in [-1.0f32, 1.0] {
                cube_at(bt, head_c + vec3(side.x * sgn * 0.28 * s,
                                          (1.80 + bob + pose.jump) * s,
                                          side.y * sgn * 0.28 * s),
                        0.11 * s, TX_GOLDTRIM, a(WHITE));
            }
        }
        5 => { // mahkota Bili'u Gorontalo: tiga puncak emas + bunga Mela + hiasan pelipis
            obox(bt, head_c, side, d, 0.29 * s, 0.245 * s,
                 1.68 * s + (bob + pose.jump) * s, 1.83 * s + (bob + pose.jump) * s,
                 TX_GOLDTRIM, a(WHITE));
            obox(bt, head_c, side, d, 0.085 * s, 0.075 * s,
                 1.82 * s + (bob + pose.jump) * s, 1.91 * s + (bob + pose.jump) * s,
                 TX_GOLDTRIM, a(WHITE));
            cube_at(bt, head_c + vec3(d.x * 0.25 * s, (1.79 + bob + pose.jump) * s,
                                      d.y * 0.25 * s),
                    0.11 * s, TX_ACCENT_MAROON,
                    a(Color::new(1.4, 0.28, 0.34, 1.0)));
            for sgn in [-1.0f32, 1.0] {
                cube_at(bt, head_c + vec3(side.x * sgn * 0.27 * s,
                                          (1.83 + bob + pose.jump) * s,
                                          side.y * sgn * 0.27 * s),
                        0.12 * s, TX_ACCENT_MAROON,
                        a(Color::new(1.4, 0.28, 0.34, 1.0)));
                let drop = head_c + vec3(side.x * sgn * 0.28 * s, 0.0,
                                         side.y * sgn * 0.28 * s);
                obox(bt, drop, side, d, 0.04 * s, 0.04 * s,
                     1.42 * s + (bob + pose.jump) * s, 1.70 * s + (bob + pose.jump) * s,
                     TX_GOLDTRIM, a(WHITE));
            }
        }
        7 => { // Upia Karanji: peci anyaman rotan Gorontalo + lis emas bawah (bebas z-fighting)
            obox(bt, head_c, side, d, 0.265 * s, 0.245 * s,
                 1.69 * s + (bob + pose.jump) * s, 1.90 * s + (bob + pose.jump) * s,
                 TX_UPPIA, a(WHITE));
        }
        _ => {}
    }
    bt.y_off = 0.0;
}
// mesh orang voxel murni untuk tes (tanpa GPU)
#[cfg(test)]
pub(crate) fn person_mesh() -> MeshData {
    let mut b = B::new();
    voxel_person(&mut b, vec2(0.0, 0.0), vec2(0.0, 1.0),
                 hero_style(0, 0),
                 PersonPose { time: 1.0, ground_off: -ground_y(vec2(0.0, 0.0)),
                              ..Default::default() },
                 1.0, 1.0);
    MeshData { vertices: b.v, indices: b.i, dropped_quads: b.dropped }
}

// bangun mesh satu chunk dari grid PCG (murni: dites tanpa GPU).
// edits = lubang galian; shops = warung (tenda). Bangunan dibangun
// chunk pemilik tile asal supaya tidak dobel; cache/build
// 7x7 + AABB cull diperluas menutup bangunan lebar yang
// menyeberang batas chunk.
// muka tebing/teras/bank sungai: sisi tile ke tetangga yang
// permukaannya lebih rendah (hidden-face culling: hanya sisi
// yang terlihat). Sel strata menurut ketinggian, pasir di tepi
// air, tanah di teras kecil sawah/jalan.
// darat alami untuk buih pantai: rute/plaza/bangunan bukan
// pantai (buih di sisi dermaga/jembatan/plaza terbaca es/garis
// buatan), rumput/pohon/sawah/batu iya
fn natural_land(t: u8) -> bool {
    matches!(t, TK_GRASS | TK_TREE | TK_FIELD | TK_ROCK)
}
fn terrain_sides(b: &mut B, w: &PcgWorld, tx: i32, ty: i32) {
    let h = w.height_at(tx, ty);
    let (x, z) = (tx as f32, ty as f32);
    for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
        let (nx, ny) = (tx + dx, ty + dy);
        let nh = w.surf_y(nx, ny);
        if h - nh < 0.05 { continue; }
        let lo = nh - h; // relatif y_off = h
        let drop_lv = drop_levels(h, nh);
        let class = face_class(drop_lv);
        // lereng scree terang hangat juga ke air (bahasa sama
        // seperti ke darat, bukan tanah/pasir rata seperti
        // teras); tebing ke air tanah/pasir gelap + lis
        let cell = match class {
            FaceClass::Slope => TX_SCREE,
            _ if w.tile(nx, ny) == TK_WATER => {
                if w.biome_at(nx, ny) == BI_LAUT as usize { TX_SAND }
                else { TX_DIRT }
            }
            FaceClass::Terrace => TX_DIRT,
            FaceClass::Cliff => cliff_cell(h, true),
        };
        let dir = match (dx, dy) {
            (0, 1) => 0.94, (0, -1) => 0.62,
            (1, 0) => 0.78, _ => 0.70,
        };
        let tint = match class {
            FaceClass::Slope =>
                Color::new(1.06 * dir, 0.99 * dir, 0.86 * dir, 1.0),
            // tebing ke air tetap bahasa tebing: tint gelap sama
            // seperti tebing darat, bukan pasir terang rata
            FaceClass::Cliff => shade(WHITE, dir * 0.80),
            _ => shade(WHITE, dir),
        };
        let p = match (dx, dy) {
            (0, 1) => [vec3(x, lo, z + 1.0), vec3(x + 1.0, lo, z + 1.0),
                       vec3(x + 1.0, 0.0, z + 1.0), vec3(x, 0.0, z + 1.0)],
            (0, -1) => [vec3(x + 1.0, lo, z), vec3(x, lo, z),
                        vec3(x, 0.0, z), vec3(x + 1.0, 0.0, z)],
            (1, 0) => [vec3(x + 1.0, lo, z + 1.0), vec3(x + 1.0, lo, z),
                       vec3(x + 1.0, 0.0, z), vec3(x + 1.0, 0.0, z + 1.0)],
            _ => [vec3(x, lo, z), vec3(x, lo, z + 1.0),
                  vec3(x, 0.0, z + 1.0), vec3(x, 0.0, z)],
        };
        b.quad(p, cell, tint);
        // lis terang bibir tebing: garis pucat di tepi atas muka
        // >5 level saja (termasuk jatuh ke air), terbaca dari
        // jauh/malam sebagai batas jatuh; lereng/teras tanpa lis
        if class == FaceClass::Cliff {
            let (ox, oz) = (dx as f32 * 0.015, dy as f32 * 0.015);
            let lip = match (dx, dy) {
                (0, 1) => [vec3(x + ox, -0.14, z + 1.0 + oz),
                           vec3(x + 1.0 + ox, -0.14, z + 1.0 + oz),
                           vec3(x + 1.0 + ox, 0.0, z + 1.0 + oz),
                           vec3(x + ox, 0.0, z + 1.0 + oz)],
                (0, -1) => [vec3(x + 1.0 + ox, -0.14, z + oz),
                            vec3(x + ox, -0.14, z + oz),
                            vec3(x + ox, 0.0, z + oz),
                            vec3(x + 1.0 + ox, 0.0, z + oz)],
                (1, 0) => [vec3(x + 1.0 + ox, -0.14, z + 1.0 + oz),
                           vec3(x + 1.0 + ox, -0.14, z + oz),
                           vec3(x + 1.0 + ox, 0.0, z + oz),
                           vec3(x + 1.0 + ox, 0.0, z + 1.0 + oz)],
                _ => [vec3(x + ox, -0.14, z + oz),
                      vec3(x + ox, -0.14, z + 1.0 + oz),
                      vec3(x + ox, 0.0, z + 1.0 + oz),
                      vec3(x + ox, 0.0, z + oz)],
            };
            b.quad(lip, TX_PEAK, shade(WHITE, dir * 1.30));
        }
    }
}
// Urutan bangun chunk 7x7 menurut prioritas §5 (optim.rs):
// 3x3 dekat fokus dulu, lalu jarak dikurangi bonus arah
// pandang + lead kecepatan. Dipakai budget bangun 4 ms/frame
// supaya teleport/fast-travel (49 chunk basi sekaligus) tidak
// jadi satu hitch; chunk tepi menyusul, mesh lama tetap
// digambar. Sort 49 elemen per frame: terukur kecil vs bangun
// mesh; bila overlay perf bilang sebaliknya, cache urutannya.
/// Urutan bangun radius preset kualitas (Fase 2): prioritas
/// §5 yang sama, cincin mengikuti preset (2/3/4).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn chunk_build_order_radius(fcx: i32, fcy: i32,
    view: Vec2, vel_mps: Vec2, radius: i32) -> Vec<(i32, i32)> {
    chunk_priority_order_radius(fcx, fcy, (view.x, view.y),
        (vel_mps.x, vel_mps.y), CHUNK as f32, radius)
}
// chunk terlihat frustum kamera orbit? Uji 8 sudut AABB
// chunk diperluas +-14 x / +-8 z: bangunan terbesar 28x16
// digambar di chunk pusatnya, jadi badannya menjorok
// sampai 14/8 m keluar AABB chunk itu -- tanpa perluasan
// chunk ter-cull saat separuh kampus masih di layar.
// (y fokus-10..fokus+16: lereng + pohon/bangunan)
// terhadap 4 bidang sisi frustum pitch/yaw nyata + bidang
// jauh sesudah fog; margin 6 m di bidang sisi + fog supaya
// rotasi/pitch tidak pop-in di tepi. Pitch rendah (22)
// melihat jauh ke depan, pitch tinggi (62) memotong baris
// jauh di depan/belakang -- dulu cull hanya sudut tanah
// >110 derajat dari fokus, buta pitch. Cache/build tetap
// 7x7, yang di-cull hanya gambarnya.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn chunk_visible(cx: i32, cy: i32, cam_pos: Vec3,
                            focus_y: f32, yaw: f32, pitch: f32,
                            aspect: f32, fog_far: f32) -> bool {
    chunk_visible_fov(cx, cy, cam_pos, focus_y, yaw, pitch,
                      aspect, fog_far, CAM_FOVY)
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn chunk_visible_fov(cx: i32, cy: i32, cam_pos: Vec3,
                                focus_y: f32, yaw: f32,
                                pitch: f32, aspect: f32,
                                fog_far: f32, fovy: f32)
    -> bool {
    let fwd = -cam_offset(yaw, pitch, 1.0);
    let right = vec3(yaw.cos(), 0.0, -yaw.sin());
    let up = right.cross(fwd);
    let half_v = (fovy / 2.0).to_radians();
    let half_h = (half_v.tan() * aspect.max(0.1)).atan();
    let (sv, cv) = half_v.sin_cos();
    let (sh, ch) = half_h.sin_cos();
    // normal bidang keluar: kanan/kiri/atas/bawah
    let planes = [right * ch - fwd * sh,
                  -right * ch - fwd * sh,
                  up * cv - fwd * sv,
                  -up * cv - fwd * sv];
    let (x0, z0) = ((cx * CHUNK) as f32, (cy * CHUNK) as f32);
    let mut corners = [Vec3::ZERO; 8];
    let mut i = 0;
    for y in [focus_y - 10.0, focus_y + 16.0] {
        for z in [z0 - 8.0, z0 + CHUNK as f32 + 8.0] {
            for x in [x0 - 14.0, x0 + CHUNK as f32 + 14.0] {
                corners[i] = vec3(x, y, z) - cam_pos;
                i += 1;
            }
        }
    }
    for n in planes {
        if corners.iter().all(|c| c.dot(n) > 6.0) {
            return false;
        }
    }
    // belakang kamera: semua sudut di belakang bidang kamera.
    if corners.iter().all(|c| c.dot(fwd) < -6.0) { return false; }
    // Fog cull Euclidean seperti shader (distance cam_pos):
    // titik AABB terdekat ke kamera > fog_far nyata frame ini
    // +margin 6 = seluruh chunk 100% warna fog = langit/skirt
    // di belakangnya, menggambarnya hanya buang fill-rate.
    // Bukan dot fwd: chunk samping-depan cincin ke-3 dot-nya
    // kecil tapi jarak Euclidean-nya jauh melewati fog.
    let nearest = vec3(
        cam_pos.x.clamp(x0 - 14.0, x0 + CHUNK as f32 + 14.0),
        cam_pos.y.clamp(focus_y - 10.0, focus_y + 16.0),
        cam_pos.z.clamp(z0 - 8.0, z0 + CHUNK as f32 + 8.0));
    if (nearest - cam_pos).length() > fog_far + 6.0 {
        return false;
    }
    true
}
pub(crate) fn build_chunk(w: &PcgWorld, edits: &HashSet<(i32, i32)>,
                          shops: &[Building], loot: &[(i32, i32)],
                          cx: i32, cy: i32) -> MeshData {
    let mut b = B::new();
    let (ox, oy) = (cx * CHUNK, cy * CHUNK);
    for ty in oy..oy + CHUNK {
        for tx in ox..ox + CHUNK {
            let kind = w.tile(tx, ty);
            let biome = w.biome_at(tx, ty);
            let (gcell, gtint) = ground_cell(biome, tx, ty,
                w.height_level(tx, ty));
            let dug = edits.contains(&(tx, ty));
            // semua geometri tile relatif elevasi tanahnya
            let hgt = w.height_at(tx, ty);
            b.y_off = if kind == TK_WATER { w.water_y(tx, ty) }
                      else { hgt };
            match kind {
                TK_WATER => {
                    // pita kedalaman: laut dari garis pantai, air
                    // darat tepi vs tengah (water_tint); buih pucat
                    // di sisi yang menempel darat = garis pantai
                    // terbaca walau pasir/rumput mirip nilai
                    let sea = biome == BI_LAUT as usize;
                    let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter().any(|&(dx, dy)|
                            w.tile(tx + dx, ty + dy) != TK_WATER);
                    let wtint = water_tint(
                        sea.then(|| w.water_dist(tx, ty)), edge);
                    b.top(tx, ty, 0.0, TX_WATER, wtint);
                    let (x, z) = (tx as f32, ty as f32);
                    let fw = if sea { 0.24 } else { 0.16 };
                    for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                        // buih hanya di sisi darat alami, bukan
                        // dermaga/jembatan/plaza/bangunan
                        if !natural_land(w.tile(tx + dx, ty + dy)) {
                            continue;
                        }
                        let (x0, z0, x1, z1) = match (dx, dy) {
                            (0, -1) => (x, z, x + 1.0, z + fw),
                            (0, 1) => (x, z + 1.0 - fw, x + 1.0, z + 1.0),
                            (-1, 0) => (x, z, x + fw, z + 1.0),
                            _ => (x + 1.0 - fw, z, x + 1.0, z + 1.0),
                        };
                        b.quad([vec3(x0, 0.012, z0), vec3(x1, 0.012, z0),
                                vec3(x1, 0.012, z1), vec3(x0, 0.012, z1)],
                               TX_WALL_WHITE,
                               Color::new(1.22, 1.42, 1.52, 1.0));
                    }
                    // kilau air voxel jarang: permukaan terbaca air,
                    // bukan bidang biru datar seperti langit
                    if hash2(tx, ty) % 13 == 0 {
                        let (x, z) = (tx as f32 + 0.25, ty as f32 + 0.4);
                        b.cube(x, 0.04, z, x + 0.5, 0.10, z + 0.14,
                               TX_WALL_WHITE,
                               Color::new(1.5, 1.8, 2.1, 1.0));
                    }
                }
                TK_ROAD => {
                    // run aspal berakhir air dua sisi = jembatan
                    // dek kayu (bridge_at; lebar >=2 ikut terdeteksi)
                    if bridge_at(w, tx, ty) {
                        b.cube(tx as f32, -0.55, ty as f32,
                               tx as f32 + 1.0, 0.02, ty as f32 + 1.0,
                               TX_WOOD, WHITE);
                        // tiang di atas dek: pijar malam tidak
                        // melayang di atas air tanpa tiang
                        if let Some((lx, lz)) = lamp_pos(w, tx, ty) {
                            lamp(&mut b, lx, lz);
                        }
                    } else {
                        b.top(tx, ty, 0.02, TX_ASPHALT, WHITE);
                        // garis tepi pucat di sisi bukan-jalan:
                        // aspal terbaca di pasir/savana/puncak
                        // pucat, bukan hanya di rumput hijau
                        let (x, z) = (tx as f32, ty as f32);
                        for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                            let n = w.tile(tx + dx, ty + dy);
                            if matches!(n, TK_ROAD | TK_PATH | TK_PLAZA) {
                                continue;
                            }
                            let (x0, z0, x1, z1) = match (dx, dy) {
                                (0, -1) => (x, z, x + 1.0, z + 0.10),
                                (0, 1) => (x, z + 0.90, x + 1.0, z + 1.0),
                                (-1, 0) => (x, z, x + 0.10, z + 1.0),
                                _ => (x + 0.90, z, x + 1.0, z + 1.0),
                            };
                            b.quad([vec3(x0, 0.032, z0),
                                    vec3(x1, 0.032, z0),
                                    vec3(x1, 0.032, z1),
                                    vec3(x0, 0.032, z1)],
                                   TX_WALL_WHITE,
                                   Color::new(0.94, 0.92, 0.82, 1.0));
                        }
                        // marka tengah putus-putus 2 nyala 2 mati
                        // di garis tengah sejati (lebar 3: tile
                        // tengah; lebar 4: batas dua tile tengah).
                        // Lebar >=6 (blob persimpangan) tanpa marka:
                        // dn+ds<=4. Orientasi dari kontinuitas
                        // lebih panjang, jadi marka tidak menyilang
                        // di persimpangan/lurus. Dash diperpanjang
                        // ke tepi tile bila tetangga searah juga
                        // nyala (tanpa celah 0,16 m di batas tile).
                        let run = |dx: i32, dy: i32| {
                            let (mut neg, mut pos) = (0, 0);
                            for k in 1..=3 {
                                if w.tile(tx - dx * k, ty - dy * k)
                                    == TK_ROAD { neg = k; } else { break; }
                            }
                            for k in 1..=3 {
                                if w.tile(tx + dx * k, ty + dy * k)
                                    == TK_ROAD { pos = k; } else { break; }
                            }
                            (neg, pos)
                        };
                        let (dn, ds) = run(0, 1);
                        let (dw, de) = run(1, 0);
                        if w.tile(tx - 1, ty) == TK_ROAD
                            && w.tile(tx + 1, ty) == TK_ROAD
                            && (2..=4).contains(&(dn + ds))
                            && (dn == ds || dn + 1 == ds)
                            && dw + de > dn + ds
                            && tx.rem_euclid(4) < 2 {
                            let cz = ty as f32
                                + if dn == ds { 0.5 } else { 1.0 };
                            let x_lo = tx as f32
                                + if (tx - 1).rem_euclid(4) < 2 {
                                    0.0 } else { 0.08 };
                            let x_hi = tx as f32 + 1.0
                                - if (tx + 1).rem_euclid(4) < 2 {
                                    0.0 } else { 0.08 };
                            b.quad([vec3(x_lo, 0.035, cz + 0.06),
                                    vec3(x_hi, 0.035, cz + 0.06),
                                    vec3(x_hi, 0.035, cz - 0.06),
                                    vec3(x_lo, 0.035, cz - 0.06)],
                                   TX_WALL_WHITE,
                                   Color::new(1.35, 1.3, 1.1, 1.0));
                        }
                        if w.tile(tx, ty - 1) == TK_ROAD
                            && w.tile(tx, ty + 1) == TK_ROAD
                            && (2..=4).contains(&(dw + de))
                            && (dw == de || dw + 1 == de)
                            && dn + ds > dw + de
                            && ty.rem_euclid(4) < 2 {
                            let cx = tx as f32
                                + if dw == de { 0.5 } else { 1.0 };
                            let z_lo = ty as f32
                                + if (ty - 1).rem_euclid(4) < 2 {
                                    0.0 } else { 0.08 };
                            let z_hi = ty as f32 + 1.0
                                - if (ty + 1).rem_euclid(4) < 2 {
                                    0.0 } else { 0.08 };
                            b.quad([vec3(cx - 0.06, 0.035, z_hi),
                                    vec3(cx + 0.06, 0.035, z_hi),
                                    vec3(cx + 0.06, 0.035, z_lo),
                                    vec3(cx - 0.06, 0.035, z_lo)],
                                   TX_WALL_WHITE,
                                   Color::new(1.35, 1.3, 1.1, 1.0));
                        }
                        // lampu jalan berirama tetap tiap 24 m di
                        // tepi aspal (membingkai jalan, bukan acak)
                        if let Some((lx, lz)) = lamp_pos(w, tx, ty) {
                            lamp(&mut b, lx, lz);
                        }
                    }
                }
                TK_PATH => {
                    // dermaga di atas laut: dek kayu terangkat +
                    // tiang pancang, bukan tanah melayang di air
                    if crate::pcg::is_sea(w.seed, tx, ty) {
                        b.cube(tx as f32, -0.16, ty as f32,
                               tx as f32 + 1.0, 0.0, ty as f32 + 1.0,
                               TX_WOOD, WHITE);
                        if (tx + ty).rem_euclid(4) == 0 {
                            b.cube(tx as f32 + 0.4, -0.85, ty as f32 + 0.4,
                                   tx as f32 + 0.6, -0.16, ty as f32 + 0.6,
                                   TX_WOOD, shade(WHITE, 0.7));
                        }
                        // tiang lampu di dek dermaga: pijar malam
                        // lamp_pos yang sama, tidak melayang
                        if let Some((lx, lz)) = lamp_pos(w, tx, ty) {
                            lamp(&mut b, lx, lz);
                        }
                        terrain_sides(&mut b, w, tx, ty);
                        continue;
                    }
                    // jalur tanah: bahu biome di tepi tile +
                    // permukaan tanah inset (path_insets: lebar
                    // visual footprint-0,6/0,4 m) + jejak aus di tengah
                    // ruas. Di pasir/savana tanah digelapkan
                    // supaya tidak menyatu dengan bahu pasir.
                    b.top(tx, ty, 0.0, gcell, gtint);
                    let (iw, ie, in_, is_) = path_insets(w, tx, ty);
                    let (x0, x1) = (tx as f32 + iw, tx as f32 + 1.0 - ie);
                    let (z0, z1) = (ty as f32 + in_, ty as f32 + 1.0 - is_);
                    let dtint = if matches!(biome as u8,
                        BI_PESISIR | BI_SAVANA) {
                        Color::new(0.80, 0.70, 0.56, 1.0)
                    } else { WHITE };
                    b.quad([vec3(x0, 0.015, z1), vec3(x1, 0.015, z1),
                            vec3(x1, 0.015, z0), vec3(x0, 0.015, z0)],
                           TX_DIRT, dtint);
                    // jejak aus SATU strip di garis tengah sejati
                    // (logika baris-tengah marka aspal), bukan satu
                    // strip per baris tile: lebar 3 hanya baris
                    // tengah, lebar 2 di batas dua baris, lebar 1
                    // di tengah tile. Orientasi dari kontinuitas
                    // lebih panjang; blob/persimpangan seimbang
                    // atau lebar >=6 tanpa strip.
                    let run = |dx: i32, dy: i32| {
                        let (mut neg, mut pos) = (0, 0);
                        for k in 1..=4 {
                            if matches!(w.tile(tx - dx * k, ty - dy * k),
                                TK_PATH | TK_PLAZA) { neg = k; }
                            else { break; }
                        }
                        for k in 1..=4 {
                            if matches!(w.tile(tx + dx * k, ty + dy * k),
                                TK_PATH | TK_PLAZA) { pos = k; }
                            else { break; }
                        }
                        (neg, pos)
                    };
                    let (dn, ds) = run(0, 1);
                    let (dw, de) = run(1, 0);
                    if dw + de > dn + ds && dn + ds <= 4
                        && (dn == ds || dn + 1 == ds)
                        && matches!(w.tile(tx - 1, ty), TK_PATH | TK_PLAZA)
                        && matches!(w.tile(tx + 1, ty), TK_PATH | TK_PLAZA) {
                        let cz = ty as f32
                            + if dn == ds { 0.5 } else { 1.0 };
                        b.quad([vec3(x0, 0.025, cz + 0.22),
                                vec3(x1, 0.025, cz + 0.22),
                                vec3(x1, 0.025, cz - 0.22),
                                vec3(x0, 0.025, cz - 0.22)],
                               TX_WORN, dtint);
                    } else if dn + ds > dw + de && dw + de <= 4
                        && (dw == de || dw + 1 == de)
                        && matches!(w.tile(tx, ty - 1), TK_PATH | TK_PLAZA)
                        && matches!(w.tile(tx, ty + 1), TK_PATH | TK_PLAZA) {
                        let cx = tx as f32
                            + if dw == de { 0.5 } else { 1.0 };
                        b.quad([vec3(cx - 0.22, 0.025, z1),
                                vec3(cx + 0.22, 0.025, z1),
                                vec3(cx + 0.22, 0.025, z0),
                                vec3(cx - 0.22, 0.025, z0)],
                               TX_WORN, dtint);
                    }
                    let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter().any(|&(dx, dy)| !matches!(
                            w.tile(tx + dx, ty + dy),
                            TK_PATH | TK_PLAZA));
                    prop_path(&mut b, w, tx, ty, edge);
                    if edge { village_prop(&mut b, w, shops, tx, ty); }
                }
                TK_PLAZA => {
                    // pelataran kota/kampus: paving krem vs
                    // paving batu desa blok 4 m, aus di tengah
                    // keramaian (hash) -- pola disengaja
                    // paving krem dengan garis batu tiap 12 m +
                    // aus jarang: bukan checkerboard 4 m
                    let cell = if hash2(tx, ty) % 23 == 0 { TX_WORN }
                        else if tx.rem_euclid(12) == 0
                            || ty.rem_euclid(12) == 0 { TX_STONEPATH }
                        else { TX_PLAZA };
                    b.top(tx, ty, 0.02, cell, WHITE);
                    let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter().any(|&(dx, dy)|
                            w.tile(tx + dx, ty + dy) != TK_PLAZA);
                    prop_plaza(&mut b, w, tx, ty, edge);
                    if edge { village_prop(&mut b, w, shops, tx, ty); }
                }
                TK_FIELD => {
                    // warna per petak 30x22 m (satu petak satu
                    // umur padi), bukan hijau/emas acak per tile
                    let gold = hash2(tx.div_euclid(30) * 7,
                                     ty.div_euclid(22) * 11) % 100 < 38;
                    b.top(tx, ty, 0.04,
                          if gold { TX_FIELD_GOLD } else { TX_FIELD_GREEN },
                          WHITE);
                    // rumpun padi sprite silang: sawah hidup,
                    // 8 vertex menggantikan kubus 20
                    let h = hash2(tx, ty);
                    if h % 3 != 0 && ty.rem_euclid(2) == 0 {
                        b.cross(tx as f32 + 0.5, 0.04,
                                ty as f32 + 0.5, 0.85, 0.62,
                                TX_CROP,
                                if gold { shade(WHITE, 1.1) }
                                else { WHITE });
                    }
                }
                TK_ROCK => {
                    // permukaan batu = tanah heightfield yang
                    // bisa dinaiki; muka tebing digambar
                    // terrain_sides ke tetangga lebih rendah
                    let band = elev_band_tint(w.height_level(tx, ty));
                    let mist = if biome == 3 {
                        Color::new(1.14 * band.r, 1.18 * band.g,
                                   1.24 * band.b, 1.0)
                    } else { band };
                    let top = if hgt > 11.0 { TX_PEAK }
                        else if hgt > 5.0 { TX_ROCK }
                        else { TX_GRASS_DARK };
                    b.top(tx, ty, 0.0, top, mist);
                    // pinus siluet di bahu vegetasi (landmark)
                    if (4.0..8.0).contains(&hgt)
                        && hash2(tx, ty) % 11 == 0 {
                        let (cx, cz) = (tx as f32 + 0.5, ty as f32 + 0.5);
                        b.cube(cx - 0.09, 0.0, cz - 0.09, cx + 0.09,
                               0.8, cz + 0.09, TX_WOOD, WHITE);
                        for i in 0..3 {
                            let f = i as f32;
                            let wdt = 0.62 - f * 0.17;
                            b.cube(cx - wdt, 0.55 + f * 0.5,
                                   cz - wdt, cx + wdt,
                                   1.05 + f * 0.5, cz + wdt,
                                   TX_PINE_LEAF, mist);
                        }
                    }
                    // air terjun: muka selatan tebing berbatasan
                    // air lebih rendah -> kolom jatuh + buih kaki
                    if w.tile(tx, ty + 1) == TK_WATER
                        && hgt - w.water_y(tx, ty + 1) > 1.6 {
                        let wy = w.water_y(tx, ty + 1) - hgt;
                        let (x, z) = (tx as f32, ty as f32 + 1.0);
                        b.quad([vec3(x + 0.14, wy, z + 0.03),
                                vec3(x + 0.86, wy, z + 0.03),
                                vec3(x + 0.86, -0.25, z + 0.03),
                                vec3(x + 0.14, -0.25, z + 0.03)],
                               TX_FALLS, WHITE);
                        b.cube(x + 0.1, wy, z + 0.05, x + 0.9,
                               wy + 0.16, z + 0.55, TX_WALL_WHITE,
                               Color::new(1.35, 1.55, 1.7, 1.0));
                    }
                    if hgt < 5.0 && hash2(tx, ty) % 6 == 0 {
                        b.cross(tx as f32 + 0.5, 0.0,
                                ty as f32 + 0.5, 0.8, 0.7,
                                TX_TUFT, WHITE);
                    }
                }
                TK_TREE => {
                    b.top(tx, ty, 0.0, gcell, gtint);
                    tree(&mut b, w, shops, tx, ty);
                }
                TK_FENCE => {
                    b.top(tx, ty, 0.0, gcell, gtint);
                    let (x, z) = (tx as f32, ty as f32);
                    b.cube(x + 0.42, 0.0, z + 0.42, x + 0.58, 0.85,
                           z + 0.58, TX_WOOD, WHITE);
                    b.cube(x, 0.55, z + 0.44, x + 1.0, 0.68, z + 0.56,
                           TX_WOOD, shade(WHITE, 0.9));
                    b.cube(x, 0.25, z + 0.44, x + 1.0, 0.36, z + 0.56,
                           TX_WOOD, shade(WHITE, 0.85));
                }
                TK_WELL => {
                    b.top(tx, ty, 0.0, TX_PLAZA, WHITE);
                    let (x, z) = (tx as f32, ty as f32);
                    b.cube(x + 0.12, 0.0, z + 0.12, x + 0.88, 0.62,
                           z + 0.88, TX_STONE, WHITE);
                    b.cube(x + 0.24, 0.62, z + 0.24, x + 0.76, 0.68,
                           z + 0.76, TX_WATER, WHITE);
                    b.cube(x + 0.08, 0.0, z + 0.42, x + 0.2, 1.7,
                           z + 0.58, TX_WOOD, WHITE);
                    b.cube(x + 0.8, 0.0, z + 0.42, x + 0.92, 1.7,
                           z + 0.58, TX_WOOD, WHITE);
                    b.cube(x - 0.05, 1.7, z + 0.2, x + 1.05,
                           WELL_ROOF_TOP,
                           z + 0.8, TX_ROOF_BROWN, WHITE);
                }
                TK_HOUSE | TK_LANDMARK | TK_CAMPUS => {
                    // tertutup fondasi/dinding bangunan: quad
                    // tanah di sini tidak pernah terlihat
                }
                _ => {
                    if dug {
                        b.top(tx, ty, -0.34, TX_DIRT,
                              Color::new(0.45, 0.36, 0.28, 1.0));
                    } else {
                        // pantai pasir strip utara garis laut
                        let coast_d = crate::pcg::sea_coast_y(w.seed, tx) - ty;
                        if (0..=5).contains(&coast_d) {
                            b.top(tx, ty, 0.005, TX_SAND,
                                  Color::new(1.12, 1.05, 0.88, 1.0));
                        } else if w.tile(tx, ty - 1) == TK_HOUSE {
                            b.top(tx, ty, 0.012, TX_WORN, WHITE);
                        } else {
                            b.top(tx, ty, 0.0, gcell, gtint);
                        }
                        edge_strips(&mut b, w, tx, ty);
                        // scatter berkelompok per petak 10 m menurut
                        // biome (bunga padang, pakis lantai hutan,
                        // batu gunung), bahu jalan/bangunan bersih
                        let clear_edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                            .iter().any(|&(dx, dy)| matches!(
                                w.tile(tx + dx, ty + dy),
                                TK_ROAD | TK_PATH | TK_PLAZA | TK_WATER
                                | TK_FIELD | TK_HOUSE | TK_LANDMARK
                                | TK_CAMPUS));
                        if !clear_edge {
                            let patch = hash2(tx.div_euclid(10),
                                              ty.div_euclid(10)) % 100;
                            let h = hash2(tx, ty);
                            let (cx, cz) = (tx as f32 + 0.5
                                + ((h >> 8) % 5) as f32 * 0.09 - 0.18,
                                ty as f32 + 0.5
                                + ((h >> 12) % 5) as f32 * 0.09 - 0.18);
                            // 7 variasi tanaman & objek tanah organik per biome (tanpa neon AI slop)
                            let var_sc = 0.72 + ((h >> 16) % 5) as f32 * 0.14;
                            match biome as u8 {
                                BI_JATI | BI_BAMBU | BI_MANGROVE => {
                                    if h % 13 == 0 {
                                        // Anakan pohon baru tumbuh
                                        b.cube(cx - 0.05, 0.0, cz - 0.05,
                                               cx + 0.05, 0.65 * var_sc, cz + 0.05,
                                               TX_WOOD, WHITE);
                                        b.cross(cx, 0.48 * var_sc, cz,
                                                0.62 * var_sc, 0.55 * var_sc,
                                                TX_LEAF_LIGHT, shade(WHITE, 0.96));
                                    } else if h % 9 == 0 {
                                        // Semak beri
                                        b.cross(cx, 0.0, cz,
                                                1.02 * var_sc, 0.76 * var_sc,
                                                TX_BUSH, WHITE);
                                    } else if patch < 58 && h % 4 == 0 {
                                        // Pakis hutan melengkung
                                        b.cross(cx, 0.0, cz,
                                                1.22 * var_sc, 0.92 * var_sc,
                                                TX_BAMBOO_LEAF, shade(WHITE, 0.92));
                                    } else if h % 19 == 0 {
                                        // Batu lumut
                                        b.cube(cx - 0.24, 0.0, cz - 0.20,
                                               cx + 0.24, 0.28, cz + 0.22,
                                               TX_ROCK, WHITE);
                                        b.cube(cx - 0.20, 0.28, cz - 0.16,
                                               cx + 0.20, 0.34, cz + 0.18,
                                               TX_FOREST, shade(WHITE, 0.94));
                                    }
                                }
                                BI_PINUS | BI_GUNUNG | BI_PUNCAK => {
                                    if h % 11 == 0 {
                                        // Batu lumut pegunungan
                                        b.cube(cx - 0.24, 0.0, cz - 0.22,
                                               cx + 0.24, 0.34, cz + 0.22,
                                               TX_ROCK, WHITE);
                                        b.cube(cx - 0.18, 0.34, cz - 0.16,
                                               cx + 0.18, 0.40, cz + 0.16,
                                               TX_FOREST, WHITE);
                                    } else if h % 8 == 0 {
                                        // Semak pinus / anakan
                                        b.cross(cx, 0.0, cz,
                                                0.90 * var_sc, 0.70 * var_sc,
                                                TX_BUSH, shade(WHITE, 0.90));
                                    }
                                }
                                BI_SAVANA | BI_SAWAH if h % 6 == 0 => {
                                    let tint = if biome as u8 == BI_SAVANA {
                                        Color::new(1.06, 0.96, 0.68, 1.0)
                                    } else {
                                        Color::new(0.96, 1.02, 0.84, 1.0)
                                    };
                                    b.cross(cx, 0.0, cz,
                                            0.84 * var_sc, 0.60 * var_sc,
                                            TX_TUFT, tint);
                                }
                                BI_BUNGA if h % 3 == 0 => {
                                    let fcol = match (h >> 4) % 4 {
                                        0 => Color::new(1.08, 0.92, 0.54, 1.0), // buttercup
                                        1 => Color::new(0.84, 0.76, 1.04, 1.0), // dusty lavender
                                        2 => Color::new(1.06, 0.72, 0.68, 1.0), // coral lembut
                                        _ => Color::new(1.02, 1.00, 0.92, 1.0), // putih gading
                                    };
                                    b.cross(cx, 0.0, cz,
                                            0.58 * var_sc, 0.64 * var_sc,
                                            TX_FLOWER, fcol);
                                }
                                BI_SUNGAI | BI_DANAU if h % 5 == 0 => {
                                    // Alang-alang rawa/sungai tinggi
                                    b.cross(cx, 0.0, cz,
                                            0.88 * var_sc, 0.96 * var_sc,
                                            TX_BAMBOO_LEAF, Color::new(0.92, 1.02, 0.82, 1.0));
                                }
                                BI_PESISIR if h % 13 == 0 => {
                                    b.cube(cx - 0.18, 0.0, cz - 0.15,
                                           cx + 0.2, 0.22, cz + 0.18,
                                           TX_SAND, WHITE);
                                }
                                _ if patch < 28 && h % 5 == 0 => {
                                    let fcol = match (h >> 4) % 4 {
                                        0 => Color::new(1.06, 0.90, 0.56, 1.0),
                                        1 => Color::new(0.86, 0.78, 1.02, 1.0),
                                        2 => Color::new(1.04, 0.74, 0.70, 1.0),
                                        _ => WHITE,
                                    };
                                    b.cross(cx, 0.0, cz,
                                            0.54 * var_sc, 0.58 * var_sc,
                                            TX_FLOWER, fcol);
                                }
                                _ if patch >= 28 && h % 6 == 0 => {
                                    b.cross(cx, 0.0, cz,
                                            0.80 * var_sc, 0.56 * var_sc,
                                            TX_TUFT, WHITE);
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
            if kind != TK_WATER {
                terrain_sides(&mut b, w, tx, ty);
            }
        }
    }
    b.y_off = 0.0;
    for bd in &w.buildings {
        // chunk pusat: bangunan besar 28 m digambar di chunk
        // ini; AABB cull chunk diperluas +-14x/+-8z supaya
        // tetap tergambar saat tepinya yang terlihat
        if (bd.x + bd.w / 2).div_euclid(CHUNK) == cx
            && (bd.y + bd.h / 2).div_euclid(CHUNK) == cy {
            b.y_off = w.height_at(bd.x + bd.w / 2, bd.y + bd.h / 2);
            building(&mut b, bd, shops.contains(bd));
        }
    }
    b.y_off = 0.0;
    // gerbang masuk desa di tile tiba: dua tiang + spanduk
    // warna identitas (landmark level-design, tidak memblokir:
    // tiang di tepi tile, tengah jalan bebas)
    for i in 0..w.nodes.len() {
        let (ax, ay) = arrival_tile(w, i + 1);
        if ax.div_euclid(CHUNK) != cx || ay.div_euclid(CHUNK) != cy {
            continue;
        }
        let (x, z) = (ax as f32, ay as f32);
        b.y_off = w.height_at(ax, ay);
        let col = village_color(village_kind(w, i, shops));
        for px in [x - 1.6, x + 2.4] {
            b.cube(px, 0.0, z + 0.4, px + 0.22, 3.4, z + 0.62,
                   TX_WOOD, WHITE);
            b.cube(px - 0.12, 3.4, z + 0.3, px + 0.34, GATE_TOP,
                   z + 0.72, TX_THATCH, WHITE);
        }
        b.quad([vec3(x - 1.38, 2.45, z + 0.51),
                vec3(x + 2.4, 2.45, z + 0.51),
                vec3(x + 2.4, 3.3, z + 0.51),
                vec3(x - 1.38, 3.3, z + 0.51)], TX_BANNER, col);
    }
    // prop titik minat pengisi tempat sepi: terbaca dari kamera
    // miring (api kemah, batu kuil+ lentera, formasi batu,
    // clearing bunga, rumpun landmark, kolam) di chunk-nya saja
    for &(ix, iy, kind) in &w.interest {
        if ix.div_euclid(CHUNK) != cx || iy.div_euclid(CHUNK) != cy {
            continue;
        }
        let (x, z) = (ix as f32 + 0.5, iy as f32 + 0.5);
        b.y_off = w.height_at(ix, iy);
        match kind {
            IP_KEMAH => {
                // tenda segitiga + api unggun + kayu duduk
                b.quad([vec3(x - 1.8, 0.0, z - 2.2),
                        vec3(x + 0.2, 0.0, z - 2.2),
                        vec3(x - 0.8, CAMP_TENT_TOP, z - 2.2),
                        vec3(x - 0.8, CAMP_TENT_TOP, z - 2.2)], TX_BANNER,
                       Color::new(1.25, 0.75, 0.45, 1.0));
                b.cube(x - 0.45, 0.0, z + 0.6, x + 0.45, 0.18,
                       z + 0.85, TX_WOOD, WHITE);
                b.cube(x - 0.12, 0.0, z + 0.3, x + 0.12, 0.18,
                       z + 1.15, TX_WOOD, shade(WHITE, 0.85));
                b.cross(x, 0.15, z + 0.72, 0.55, 0.8, TX_FLAME,
                        Color::new(1.8, 1.1, 0.5, 1.0));
            }
            IP_KUIL => {
                // tiga batu tegak + lentera batu menyala
                for (dx, dz, hh) in SHRINE_STONES {
                    b.cube(x + dx - 0.32, 0.0, z + dz - 0.3,
                           x + dx + 0.32, hh, z + dz + 0.3,
                           TX_STONE, shade(WHITE, 0.92));
                }
                b.cube(x - 0.22, 0.0, z + 0.8, x + 0.22, 0.75,
                       z + 1.24, TX_STONE, WHITE);
                b.cube(x - 0.3, 0.75, z + 0.72, x + 0.3, 1.05,
                       z + 1.32, TX_EMBER,
                       Color::new(1.9, 1.35, 0.6, 1.0));
            }
            IP_BATU => {
                for (dx, dz, hh) in ROCK_FORM {
                    b.cube(x + dx - 0.45, 0.0, z + dz - 0.4,
                           x + dx + 0.45, hh, z + dz + 0.4,
                           TX_ROCK, WHITE);
                }
            }
            IP_BUNGA => {
                for k in 0..9 {
                    let a = k as f32 * 0.7;
                    b.cross(x + a.cos() * 2.2, 0.0, z + a.sin() * 2.2,
                            0.65, 0.7, TX_FLOWER, WHITE);
                }
            }
            IP_RUMPUN => {
                // pohon landmark tengah clearing (lebih besar)
                b.cube(x - 0.28, 0.0, z - 0.28, x + 0.28, 2.2,
                       z + 0.28, TX_WOOD, WHITE);
                b.cube(x - 1.7, 2.0, z - 1.7, x + 1.7, 3.4,
                       z + 1.7, TX_FOREST, WHITE);
                b.cube(x - 1.15, 3.3, z - 1.15, x + 1.15, RUMPUN_TOP,
                       z + 1.15, TX_GRASS_DARK,
                       Color::new(1.05, 1.1, 0.9, 1.0));
            }
            IP_PONGGO => {
                // penanda desa Ponggo: dua lentera batu ungu
                // mengapit peti hadiah (terbaca bahaya + reward)
                for dx in [-1.6f32, 1.6] {
                    b.cube(x + dx - 0.22, 0.0, z + 0.8,
                           x + dx + 0.22, 0.75, z + 1.24,
                           TX_STONE, shade(WHITE, 0.85));
                    b.cube(x + dx - 0.3, 0.75, z + 0.72,
                           x + dx + 0.3, 1.05, z + 1.32,
                           TX_EMBER,
                           Color::new(1.35, 0.55, 1.8, 1.0));
                }
            }
            _ => { // kolam: alang-alang tepi + batu duduk
                for k in 0..6 {
                    let a = k as f32 * 1.05;
                    b.cross(x + a.cos() * 3.4, 0.0, z + a.sin() * 3.4,
                            0.9, 1.0, TX_BAMBOO_LEAF, WHITE);
                }
                b.cube(x + 2.6, 0.0, z + 2.4, x + 3.4, 0.45,
                       z + 3.1, TX_STONE, WHITE);
            }
        }
        // peti cache loot sekali ambil (kemah/kuil/clearing):
        // tertutup = kayu + band emas + kunci menyala; sudah
        // diambil = tutup terbuka miring ke belakang, gelap,
        // tanpa kilau (terbaca selesai dari kamera miring)
        if poi_has_loot(kind) {
            let (ox, oz) = poi_chest_offset(kind);
            let (px, pz) = (x + ox, z + oz);
            // tinggi tile peti sendiri, bukan tengah titik:
            // plaza puncak/kemah miring bisa beda 0,45-0,9 m
            b.y_off = w.height_at(px.floor() as i32,
                                  pz.floor() as i32);
            let taken = loot.contains(&(ix, iy));
            let body = if taken { shade(WHITE, 0.62) } else { WHITE };
            b.cube(px - 0.55, 0.0, pz - 0.38, px + 0.55, 0.52,
                   pz + 0.38, TX_WOOD, body);
            if taken {
                b.cube(px - 0.55, 0.52, pz - 0.78, px + 0.55, 0.78,
                       pz - 0.38, TX_WOOD, shade(WHITE, 0.5));
                b.cube(px - 0.42, 0.52, pz - 0.3, px + 0.42, 0.6,
                       pz + 0.3, TX_ROCK, shade(WHITE, 0.35));
            } else {
                b.cube(px - 0.6, 0.52, pz - 0.43, px + 0.6, 0.82,
                       pz + 0.43, TX_WOOD,
                       Color::new(1.12, 0.92, 0.72, 1.0));
                b.cube(px - 0.12, 0.0, pz + 0.38, px + 0.12, 0.82,
                       pz + 0.46, TX_EMBER,
                       Color::new(1.7, 1.25, 0.45, 1.0));
            }
        }
    }
    b.y_off = 0.0;
    // mercusuar di samping ujung dermaga: menara putih garis
    // merah + lampu kuning (landmark pesisir, chunk-nya saja)
    {
        let (lx, lz) = lighthouse_pos(w);
        if lx.div_euclid(CHUNK) == cx && lz.div_euclid(CHUNK) == cy {
            let (x, z) = (lx as f32, lz as f32);
            b.cube(x - 0.9, -0.3, z - 0.9, x + 0.9, 0.3, z + 0.9,
                   TX_STONE, WHITE);
            for i in 0..5 {
                let y0 = 0.3 + i as f32 * 1.5;
                let wdt = 0.62 - i as f32 * 0.05;
                b.cube(x - wdt, y0, z - wdt, x + wdt, y0 + 1.5,
                       z + wdt, TX_WALL_WHITE,
                       if i % 2 == 1 {
                           Color::new(1.6, 0.45, 0.4, 1.0)
                       } else { WHITE });
            }
            b.cube(x - 0.45, 7.8, z - 0.45, x + 0.45, 8.5, z + 0.45,
                   TX_WALL_WHITE, Color::new(1.9, 1.6, 0.6, 1.0));
            b.cube(x - 0.65, 8.5, z - 0.65, x + 0.65,
                   LIGHTHOUSE_TOP, z + 0.65,
                   TX_ROOF_BROWN, shade(WHITE, 0.6));
        }
    }
    MeshData { vertices: b.v, indices: b.i, dropped_quads: b.dropped }
}

// ---- Fase 3: job system chunk ----
// Worker thread bangun MeshData murni (build_chunk), main
// thread aktivasi/upload berbudget. Kanal std mpsc, antrean
// TERBATAS: main hanya dispatch sampai cap in-flight urut
// prioritas optim.rs, jadi antrean tidak menumpuk hasil basi
// saat pemain berbalik arah/teleport. Hasil basi dibuang
// lewat generation (seed/transisi) + fingerprint (galian/
// loot berubah selagi job jalan). Worker panic tertangkap
// catch_unwind: chunk itu ditandai gagal untuk fp yang sama
// (tidak di-retry tiap frame, tidak crash game). Spawn
// gagal / kanal putus = jobs None, jatuh ke bangun sinkron
// lama persis. Worker hanya membaca Arc<PcgWorld> + snapshot
// edits/loot per chunk + Arc shops: tidak menyentuh save,
// state game, atau GPU, jadi tidak ada race save/transisi.
pub(crate) fn chunk_worker_count(cores: usize,
                                  android: bool) -> usize {
    // sisakan core main+audio; Android thermal: maks 2
    // (pilihan agent, gate HP yang memutuskan naik/turun)
    let cap = if android { 2 } else { 4 };
    cores.saturating_sub(1).clamp(1, cap)
}
fn chunk_workers() -> usize {
    chunk_worker_count(
        std::thread::available_parallelism()
            .map(|n| n.get()).unwrap_or(1),
        cfg!(target_os = "android"))
}
pub(crate) struct ChunkJob {
    pub(crate) generation: u64, pub(crate) cx: i32,
    pub(crate) cy: i32, pub(crate) fp: u64,
    pub(crate) world: Arc<PcgWorld>,
    pub(crate) shops: Arc<Vec<Building>>,
    pub(crate) edits: Vec<(i32, i32)>,
    pub(crate) loot: Vec<(i32, i32)>,
    #[cfg(test)]
    pub(crate) panic_test: bool,
}
pub(crate) struct ChunkDone {
    pub(crate) generation: u64, pub(crate) cx: i32,
    pub(crate) cy: i32, pub(crate) fp: u64,
    pub(crate) data: Option<MeshData>, // None = worker panic
}
pub(crate) struct ChunkJobs {
    pub(crate) tx: SyncSender<ChunkJob>,
    pub(crate) rx: Receiver<ChunkDone>,
    // (cx,cy) -> (gen, fp) job yang sedang jalan/antre
    pub(crate) inflight: HashMap<(i32, i32), (u64, u64)>,
    // fp yang worker-nya panic: jangan retry fp sama
    pub(crate) failed: HashMap<(i32, i32), u64>,
    pub(crate) pending: Vec<ChunkDone>, // selesai, menunggu budget upload
    pub(crate) generation: u64,
    // generation bersama: worker melewati job antre lama
    // sesudah transisi seed tanpa membangun mesh basi
    generation_shared: Arc<std::sync::atomic::AtomicU64>,
    pub(crate) workers: usize,
}
impl ChunkJobs {
    pub(crate) fn spawn(workers: usize) -> Option<ChunkJobs> {
        let (job_tx, job_rx) =
            std::sync::mpsc::sync_channel::<ChunkJob>(workers * 4);
        let (done_tx, done_rx) =
            std::sync::mpsc::channel::<ChunkDone>();
        // penerima job dibagi antar worker lewat Mutex:
        // std mpsc Receiver tidak Clone; lock hanya saat
        // mengambil job, bukan saat membangun mesh
        let job_rx = Arc::new(std::sync::Mutex::new(job_rx));
        let generation_shared =
            Arc::new(std::sync::atomic::AtomicU64::new(0));
        let mut spawned = 0usize;
        for i in 0..workers {
            let (rx, tx) = (Arc::clone(&job_rx), done_tx.clone());
            let gen_shared = Arc::clone(&generation_shared);
            let ok = std::thread::Builder::new()
                .name(format!("chunk-job-{i}"))
                .spawn(move || loop {
                    let job = {
                        let guard = match rx.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        guard.recv()
                    };
                    let Ok(job) = job else { return };
                    if job.generation != gen_shared.load(
                        std::sync::atomic::Ordering::Relaxed) {
                        continue; // antrean seed lama: lewati
                    }
                    let data = std::panic::catch_unwind(
                        std::panic::AssertUnwindSafe(|| {
                            #[cfg(test)]
                            if job.panic_test {
                                panic!("job tes panic");
                            }
                            let edits: HashSet<(i32, i32)> =
                                job.edits.iter().copied().collect();
                            build_chunk(&job.world, &edits,
                                        &job.shops, &job.loot,
                                        job.cx, job.cy)
                        })).ok();
                    if tx.send(ChunkDone {
                        generation: job.generation, cx: job.cx, cy: job.cy,
                        fp: job.fp, data,
                    }).is_err() { return; }
                }).is_ok();
            if ok { spawned += 1; }
        }
        if spawned == 0 { return None; }
        Some(ChunkJobs { tx: job_tx, rx: done_rx,
            inflight: HashMap::new(), failed: HashMap::new(),
            pending: Vec::new(), generation: 0,
            generation_shared, workers: spawned })
    }
    // cap in-flight: worker sibuk + antre pendek saja;
    // sisanya tetap di daftar ingin main thread yang
    // diurutkan ulang prioritasnya tiap frame
    pub(crate) fn inflight_cap(&self) -> usize { self.workers * 3 }
    pub(crate) fn inflight_len(&self) -> usize {
        self.inflight.len()
    }
    pub(crate) fn pending_len(&self) -> usize {
        self.pending.len()
    }
    // satu hasil worker: lepas inflight yang cocok persis,
    // panic generation sekarang -> failed (fp sama tidak
    // retry), sukses generation sekarang -> antre upload.
    // Hasil generation basi dibuang seluruhnya: panic lama
    // tidak boleh meracuni failed dunia baru (fp chunk
    // kosong sama di semua seed).
    pub(crate) fn on_done(&mut self, done: ChunkDone) {
        if self.inflight.get(&(done.cx, done.cy))
            == Some(&(done.generation, done.fp)) {
            self.inflight.remove(&(done.cx, done.cy));
        }
        if done.generation != self.generation { return; }
        if done.data.is_none() {
            self.failed.insert((done.cx, done.cy), done.fp);
        } else {
            self.pending.push(done);
        }
    }
    // generation baru (seed/transisi): hasil job lama basi
    pub(crate) fn bump_generation(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.generation_shared.store(self.generation,
            std::sync::atomic::Ordering::Relaxed);
        self.inflight.clear();
        self.failed.clear();
        self.pending.clear();
    }
}
// hasil job diterima hanya bila generation + fingerprint
// masih yang diminta sekarang dan cache belum punya fp itu
pub(crate) fn chunk_job_accept(generation: u64, fp: u64,
                               cur_gen: u64, cur_fp: u64,
                               cached_fp: Option<u64>) -> bool {
    generation == cur_gen && fp == cur_fp && cached_fp != Some(fp)
}

// ---- cache chunk + material fog ----
pub(crate) struct Render3d {
    chunks: HashMap<(i32, i32), (u64, Mesh)>,
    // buffer entitas dipakai ulang antar-frame (performance:
    // alokasi Vec builder per frame = GC-spike versi Rust;
    // kapasitas tumbuh sekali lalu stabil)
    scratch_bt: B,
    // buffer urutan/fingerprint chunk dipakai ulang (Fase 2:
    // radius preset tanpa alokasi Vec per frame)
    chunk_order: Vec<(i32, i32)>,
    chunk_fps_buf: Vec<u64>,
    // mesh ruangan interior di-cache per bangunan: ruangan
    // statis selama di dalam, bangun ulang tiap frame mubazir
    room: Option<((u64, i32, i32, i32, i32, u8, bool, u8), Mesh)>,
    seed: u64,
    material: Option<Material>,
    pub(crate) last_chunks: usize,
    pub(crate) last_verts: usize,
    pub(crate) build_ms: f32,
    // Fase 3: pool worker chunk (None = sinkron lama);
    // jobs_tried mencegah spawn diulang tiap frame bila gagal
    jobs: Option<ChunkJobs>,
    jobs_tried: bool,
    shops_arc: Option<(u64, Arc<Vec<Building>>)>,
    pub(crate) job_workers: usize,
    pub(crate) job_inflight: usize,
    pub(crate) job_pending: usize,
    pub(crate) cam_y: f32, // elevasi fokus terhalus
    pub(crate) cam_lift_y: f32, // lift penghalang terhalus turun
}

impl Render3d {
    pub(crate) fn new() -> Render3d {
        Render3d { chunks: HashMap::new(), scratch_bt: B::new(),
            chunk_order: Vec::new(), chunk_fps_buf: Vec::new(),
            room: None, seed: u64::MAX,
                   material: None, last_chunks: 0, last_verts: 0,
                   build_ms: 0.0, jobs: None, jobs_tried: false,
                   shops_arc: None, job_workers: 0,
                   job_inflight: 0, job_pending: 0,
                   cam_y: f32::NAN, cam_lift_y: f32::NAN }
    }
    fn material(&mut self) -> Option<Material> {
        // fog WGSL selalu ada di renderer wgpu; Material kini
        // hanya uniform cam_pos/fog_color/fog_range.
        if self.material.is_none() {
            self.material = Some(Material::default());
        }
        self.material.clone()
    }
}

// Shader WGSL renderer wgpu (wgpu_render.rs): warna vertex
// u8 dinormalisasi saat upload buffer, fog dihitung per-vertex
// dari cam_pos/fog_range, alpha < 0,45 dibuang (billboard).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) const WGSL_SHADER: &str = crate::wgpu_render::SHADER;

// sidik jari lubang galian di chunk: rebuild hanya chunk yang
// berubah saat menggali (edits <= 512, murah dihitung per frame)
fn tile_hash(tx: i32, ty: i32) -> u64 {
    let mut x = ((tx as i64) << 32 | (ty as u32) as i64) as u64;
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x
}
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn edits_fp(edits: &HashSet<(i32, i32)>, cx: i32, cy: i32) -> u64 {
    // komutatif (xor hash per galian): urutan iterasi HashSet
    // tidak deterministik dan berubah saat resize, jadi fp
    // lama bisa berubah tanpa galian berubah = chunk dibangun
    // ulang sia-sia (hitch, platform terasa berubah)
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &(tx, ty) in edits {
        if tx.div_euclid(CHUNK) == cx && ty.div_euclid(CHUNK) == cy {
            // wrapping_add komutatif seperti xor, tapi entri
            // duplikat tidak saling membatalkan
            h = h.wrapping_add(tile_hash(tx, ty));
        }
    }
    h
}

// sidik jari chunk: galian + peti loot terbuka di chunk itu.
// Loot slice unik (parser save dedup, klaim dijaga contains)
// jadi fingerprint komutatif tanpa HashSet per frame.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn chunk_fp(edits: &HashSet<(i32, i32)>,
                       loot: &[(i32, i32)], cx: i32, cy: i32) -> u64 {
    let mut h = edits_fp(edits, cx, cy);
    for &(tx, ty) in loot {
        if tx.div_euclid(CHUNK) == cx && ty.div_euclid(CHUNK) == cy {
            h = h.wrapping_add(tile_hash(tx, ty).rotate_left(17));
        }
    }
    h
}
// fingerprint 49 chunk 7x7 SEKALI jalan atas edits+loot
// (dulu chunk_fp per chunk memindai seluruh edits+loot
// 49x per frame + Vec hasil): nilai per chunk sama persis
// chunk_fp (dites), tanpa alokasi.
/// Fingerprint (2r+1)x(2r+1) chunk radius preset sekali
/// jalan; nilai per chunk sama persis chunk_fp (dites).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn chunk_fps_radius(edits: &HashSet<(i32, i32)>,
                        loot: &[(i32, i32)],
                        fcx: i32, fcy: i32, radius: i32)
    -> Vec<u64> {
    let mut fps = Vec::new();
    chunk_fps_into(edits, loot, fcx, fcy, radius, &mut fps);
    fps
}
/// Sama, ke buffer pemanggil yang dipakai ulang antar-frame.
pub(crate) fn chunk_fps_into(edits: &HashSet<(i32, i32)>,
                        loot: &[(i32, i32)],
                        fcx: i32, fcy: i32, radius: i32,
                        fps: &mut Vec<u64>) {
    let r = radius.clamp(1, 4);
    let w = (2 * r + 1) as usize;
    fps.clear();
    fps.resize(w * w, 0xcbf2_9ce4_8422_2325u64);
    let mut add = |tx: i32, ty: i32, hash: u64| {
        let (dx, dy) = (tx.div_euclid(CHUNK) - fcx + r,
                        ty.div_euclid(CHUNK) - fcy + r);
        if dx >= 0 && dy >= 0 && (dx as usize) < w
            && (dy as usize) < w {
            let i = dy as usize * w + dx as usize;
            fps[i] = fps[i].wrapping_add(hash);
        }
    };
    for &(tx, ty) in edits { add(tx, ty, tile_hash(tx, ty)); }
    for &(tx, ty) in loot {
        add(tx, ty, tile_hash(tx, ty).rotate_left(17));
    }
}

// ---- Fase 4: efek tempur + senjata voxel (game-feel: feedback
// berlapis di event yang sama, timing simulasi tidak berubah;
// create-game-assets: kubus pixel satu atlas, siluet terbaca dari
// kamera miring). Semua efek digabung ke mesh entitas yang sama,
// jadi efek tidak menambah draw call sendiri; chunk yang
// tergambar = hasil cull 7x7, bukan jumlah tetap.
fn rot2(d: Vec2, a: f32) -> Vec2 {
    let (s, c) = (a.sin(), a.cos());
    vec2(d.x * c - d.y * s, d.x * s + d.y * c)
}
fn cube_at(b: &mut B, c: Vec3, s: f32, cell: usize, tint: Color) {
    b.cube(c.x - s / 2.0, c.y - s / 2.0, c.z - s / 2.0,
           c.x + s / 2.0, c.y + s / 2.0, c.z + s / 2.0, cell, tint);
}
// garis voxel: kubus kecil sepanjang segmen (gaya Minecraft,
// terbaca dari segala sudut kamera miring tanpa billboard strip)
fn beam_cubes(b: &mut B, p0: Vec3, p1: Vec3, thick: f32,
              cell: usize, tint: Color) {
    let d = p1 - p0;
    let n = ((d.length() / (thick * 0.85)).ceil() as i32).clamp(1, 72);
    for i in 0..=n {
        cube_at(b, p0 + d * (i as f32 / n as f32), thick, cell, tint);
    }
}
// busur kubus di bidang tanah setinggi y (slash/block/cue/ring)
fn arc_cubes(b: &mut B, center: Vec2, y: f32, radius: f32,
             base_ang: f32, half: f32, thick: f32, cell: usize,
             tint: Color, segs: i32) {
    let c = vec2(center.x / T, center.y / T);
    for i in 0..=segs {
        let a = base_ang - half + 2.0 * half * i as f32 / segs as f32;
        cube_at(b, vec3(c.x + a.cos() * radius, y, c.y + a.sin() * radius),
                thick, cell, tint);
    }
}
fn ring_cubes(b: &mut B, center: Vec2, y: f32, radius: f32,
              thick: f32, cell: usize, tint: Color) {
    arc_cubes(b, center, y, radius, 0.0, std::f32::consts::PI,
              thick, cell, tint, 28);
}
/// Aura buff pedang Souls (Tameng cyan-emas + Anti-Sihir ungu-perak) untuk luar ruangan & interior.
fn draw_sword_buff_aura(bt: &mut B, lpos: Vec2, jump_z: f32, time: f32,
                        sword_buff_t: [f32; 2]) {
    if sword_buff_t[0] <= 0.0 && sword_buff_t[1] <= 0.0 { return; }
    let prev_y = bt.y_off;
    bt.y_off = ground_y(lpos);
    if sword_buff_t[0] > 0.0 {
        ring_cubes(bt, lpos, 0.85 + jump_z, 0.78, 0.09,
                   TX_SHIELD, Color::new(0.9, 1.6, 2.1, 0.95));
        ring_cubes(bt, lpos, 0.30 + jump_z, 0.92, 0.07,
                   TX_WALL_WHITE, Color::new(0.7, 1.4, 1.9, 0.9));
        for k in 0..4 {
            let a = time * 2.6 + k as f32 * std::f32::consts::FRAC_PI_2;
            cube_at(bt, vec3(lpos.x / T + a.cos() * 0.86, 0.95 + jump_z,
                             lpos.y / T + a.sin() * 0.86),
                    0.12, TX_GOLDTRIM, Color::new(1.2, 1.95, 2.35, 1.0));
        }
    }
    if sword_buff_t[1] > 0.0 {
        ring_cubes(bt, lpos, 1.92 + jump_z, 0.58, 0.09,
                   TX_GEM, Color::new(1.5, 1.0, 2.1, 0.95));
        ring_cubes(bt, lpos, 1.45 + jump_z, 0.72, 0.06,
                   TX_WALL_WHITE, Color::new(1.3, 0.9, 1.9, 0.85));
        for k in 0..4 {
            let a = -time * 3.1 + k as f32 * std::f32::consts::FRAC_PI_2;
            cube_at(bt, vec3(lpos.x / T + a.cos() * 0.68,
                             1.65 + (time * 4.0 + k as f32).sin() * 0.10 + jump_z,
                             lpos.y / T + a.sin() * 0.68),
                    0.11, TX_GEM, Color::new(1.45, 1.0, 2.25, 1.0));
        }
    }
    bt.y_off = prev_y;
}
/// Aura Rage tombak/panah Souls: cincin bara + 8 bara warcry mengorbit (konsisten luar ruangan & interior).
fn draw_rage_aura(bt: &mut B, lpos: Vec2, jump_z: f32, time: f32,
                  rage_t: f32, weapon: usize) {
    if rage_t <= 0.0 || (weapon != 1 && weapon != 2) { return; }
    let prev_y = bt.y_off;
    bt.y_off = ground_y(lpos);
    ring_cubes(bt, lpos, 0.22 + jump_z, 0.95, 0.12,
               TX_FLAME, Color::new(2.2, 0.78, 0.32, 0.95));
    ring_cubes(bt, lpos, 0.88 + jump_z, 0.80, 0.08,
               TX_GOLDTRIM, Color::new(2.2, 1.35, 0.45, 0.92));
    for i in 0..8 {
        let a = time * 3.4 + i as f32 * std::f32::consts::TAU / 8.0;
        let hgt = 0.48 + ((time * 7.0 + i as f32 * 1.7).sin() * 0.5 + 0.5) * 0.88 + jump_z;
        let cell = if i % 2 == 0 { TX_EMBER } else { TX_GOLDTRIM };
        let col = if i % 2 == 0 {
            Color::new(2.25, 0.72, 0.30, 1.0)
        } else { Color::new(2.25, 1.55, 0.48, 1.0) };
        cube_at(bt, vec3(lpos.x / T + a.cos() * 0.82, hgt,
                         lpos.y / T + a.sin() * 0.82), 0.15, cell, col);
    }
    bt.y_off = prev_y;
}
// tanda "!" voxel di atas kepala (alert/cue parry/penghuni)
// kotak voxel monster: pusat + ukuran (x,y,z), tekstur + tint
fn mbox(b: &mut B, c: Vec3, size: Vec3, cell: usize, tint: Color) {
    b.cube(c.x - size.x / 2.0, c.y - size.y / 2.0, c.z - size.z / 2.0,
           c.x + size.x / 2.0, c.y + size.y / 2.0, c.z + size.z / 2.0,
           cell, tint);
}
fn bang_cubes(b: &mut B, x: f32, z: f32, base_y: f32, s: f32, tint: Color) {
    b.cube(x - 0.09 * s, base_y + 0.27 * s, z - 0.09 * s,
           x + 0.09 * s, base_y + 0.87 * s, z + 0.09 * s,
           TX_WALL_WHITE, tint);
    b.cube(x - 0.09 * s, base_y, z - 0.09 * s,
           x + 0.09 * s, base_y + 0.18 * s, z + 0.09 * s,
           TX_WALL_WHITE, tint);
}

/// Tameng Dark Souls terpadu tanpa tier: Weathered Kite Shield (Pedang) / Iron Heater Buckler (Tombak 1T).
#[allow(clippy::too_many_arguments)]
fn draw_kite_shield(bt: &mut B, sc: Vec3, side: Vec2, d: Vec2,
                    buckler: bool, shield_buff: bool) {
    let w_sc = if buckler { 0.72 } else { 1.0 };
    let h_sc = if buckler { 0.68 } else { 1.0 };
    let shield_tint = if shield_buff {
        Color::new(0.84, 0.96, 1.24, 1.0)
    } else if buckler {
        Color::new(0.56, 0.58, 0.68, 1.0)
    } else {
        Color::new(0.68, 0.72, 0.84, 1.0)
    };
    for (off, dep) in [(-0.22f32, -0.04f32), (0.0, 0.04), (0.22, -0.04)] {
        let c = sc + vec3(side.x * off * w_sc + d.x * dep, 0.0,
                          side.y * off * w_sc + d.y * dep);
        obox(bt, c, side, d, 0.125 * w_sc, 0.036,
             c.y - 0.10 * h_sc, c.y + 0.36 * h_sc, TX_SHIELD, shield_tint);
    }
    obox(bt, sc + vec3(d.x * 0.01, 0.0, d.y * 0.01), side, d,
         0.22 * w_sc, 0.04, sc.y - 0.30 * h_sc, sc.y - 0.09 * h_sc,
         TX_SHIELD, shield_tint);
    obox(bt, sc, side, d, 0.11 * w_sc, 0.04,
         sc.y - 0.42 * h_sc, sc.y - 0.29 * h_sc, TX_SHIELD, shield_tint);
    let trim_tex = if buckler { TX_BLADE } else { TX_GOLDTRIM };
    let trim_col = if buckler {
        Color::new(0.82, 0.85, 0.92, 1.0)
    } else {
        Color::new(0.92, 0.82, 0.62, 1.0)
    };
    obox(bt, sc + vec3(d.x * 0.045, 0.0, d.y * 0.045), side, d,
         0.38 * w_sc, 0.035, sc.y + 0.31 * h_sc, sc.y + 0.38 * h_sc,
         trim_tex, trim_col);
    if !buckler {
        obox(bt, sc + vec3(d.x * 0.055, 0.0, d.y * 0.055), side, d,
             0.06, 0.035, sc.y - 0.36, sc.y + 0.33, trim_tex, trim_col);
        obox(bt, sc + vec3(d.x * 0.055, 0.0, d.y * 0.055), side, d,
             0.28, 0.035, sc.y + 0.03, sc.y + 0.11, trim_tex, trim_col);
    }
    cube_at(bt, sc + vec3(d.x * 0.08, 0.07 * h_sc, d.y * 0.08),
            0.15 * w_sc.max(0.85), TX_GOLDTRIM,
            Color::new(0.96, 0.84, 0.58, 1.0));
    if shield_buff {
        cube_at(bt, sc + vec3(d.x * 0.10, 0.07, d.y * 0.10),
                0.11, TX_GEM, Color::new(0.75, 1.45, 1.85, 1.0));
    }
}

// segmen bilah pipih bermata ganda berujung meruncing (20 vertex via box8)
#[allow(clippy::too_many_arguments)]
fn blade_seg(b: &mut B, p0: Vec3, p1: Vec3, flat: Vec3, up: Vec3,
             w0: f32, t0: f32, w1: f32, t1: f32, cell: usize, col: Color) {
    let f0 = flat * w0;
    let f1 = flat * w1;
    let u0 = up * t0;
    let u1 = up * t1;
    box8(b,
         [p1 - f1 + u1, p1 + f1 + u1, p1 + f1 - u1, p1 - f1 - u1],
         [p0 - f0 + u0, p0 + f0 + u0, p0 + f0 - u0, p0 - f0 - u0],
         cell, col);
}

// senjata terlihat di tangan orang voxel: Knight's Greatsword 1,36 m, tombak
// 1,9 m, busur + anak panah saat menarik, tongkat + orb sihir.
// atk/skill = progres 0..1 atau -1 (pose sama seperti draw_hero
// 2D); bow_draw = lama menarik tali (detik, penuh 0,55).
#[allow(clippy::too_many_arguments)]
fn weapon3d(bt: &mut B, pos: Vec2, dir: Vec2, weapon: usize,
            atk: f32, skill: f32, guard: bool, bow_draw: f32,
            time: f32, jump: f32, combo: u8, bow_fire: bool,
            element: u8, preview: bool, walk: f32, moving: bool,
            dash: bool, move_dot: f32, twohand: f32,
            thrust: bool, broken: f32, bow_class: u8,
            mage_cast: f32, mage_kind: u8, tier: i32,
            variant: u8, sword_buff: [f32; 2], rage_t: f32) {
    bt.y_off = ground_y(pos);
    let d = dir.normalize_or_zero();
    let d = if d == Vec2::ZERO { vec2(0.0, 1.0) } else { d };
    let side = vec2(-d.y, d.x);
    // grip = titik tangan yang sama dengan lengan badan
    let (hr, hl) = if weapon == 3 {
        hand_anchors_mage(atk, skill, guard, time, jump, walk,
            moving, dash, combo, move_dot, twohand, broken,
            mage_cast, mage_kind, element)
    } else {
        hand_anchors_ex(weapon, atk, skill, guard,
            bow_draw, time, jump, walk, moving, dash, combo,
            move_dot, twohand, thrust, broken, bow_class)
    };
    let to_world = |h: (f32, f32, f32)| vec3(
        pos.x / T + side.x * h.0 + d.x * h.1, h.2,
        pos.y / T + side.y * h.0 + d.y * h.1);
    let hand = to_world(hr);
    let hand_l = to_world(hl);
    let glow = weapon_tier_glow(tier);
    let _gems = weapon_tier_gems(tier);
    let steel = Color::new(1.10 * glow, 1.16 * glow,
                           1.28 * glow, 1.0);
    let dark = Color::new(0.32, 0.28, 0.36, 1.0);
    match weapon {
        0 => { // Knight's Greatsword + Weathered Kite Shield Dark Souls (tanpa tier visual)
            let st = combo_step_data(combo);
            let tw = twohand.clamp(0.0, 1.0);
            let swp = souls_sword_combo_pose(atk, combo);
            let (blade_rgb, rune_rgb, has_flame) =
                sword_blade_palette(tier, sword_buff[0], sword_buff[1]);
            let blade_col = Color::new(blade_rgb.0 * glow, blade_rgb.1 * glow,
                                       blade_rgb.2 * glow, 1.0);
            let idle_ang = 0.52 + (time * 2.4).sin() * 0.04
                + (0.20 - 0.52) * tw;
            let base_ang = if skill >= 0.0 {
                -0.45 + skill * 0.5
            } else if atk >= 0.0 && !thrust {
                let sweep = (st.sweep
                    + (twohand_sweep(st.sweep) - st.sweep) * tw)
                    * variant_mods(variant).sweep;
                st.sign * (-sweep / 2.0 + sweep * swp.sweep)
            } else if guard {
                -0.45 + 0.30 * tw
            } else { idle_ang };
            let ang = if broken > 0.0 {
                let o = souls_guard_break_pose(1.0 - broken).broken;
                base_ang + (1.15 - base_ang) * o
            } else if thrust && atk >= 0.0 {
                base_ang * (1.0 - thrust_envelope(atk))
            } else { base_ang };
            let bd = rot2(d, ang);
            let bside = vec2(-bd.y, bd.x);
            let lift = if thrust && atk >= 0.0 {
                -0.08 + 0.24 * thrust_envelope(atk)
            } else if broken > 0.0 {
                let o = souls_guard_break_pose(1.0 - broken).broken;
                -0.10 - 0.25 * o
            } else if skill >= 0.0 { 0.58 }
                else if atk >= 0.0 {
                    match combo % 4 {
                        0 => -0.56 + 1.20 * swp.sweep,
                        1 => 0.60 - 0.96 * swp.sweep,
                        2 => -0.08,
                        _ => if atk < 0.34 {
                            -0.04 + 1.22 * smooth01(atk / 0.34)
                        } else if atk < 0.64 {
                            1.18 - 1.96 * smooth01((atk - 0.34) / 0.30)
                        } else {
                            -0.78 + 1.04 * smooth01((atk - 0.64) / 0.36)
                        }
                    }
                } else { -0.04 + 0.52 * tw };
            let len = 1.36;
            let tip = hand + vec3(bd.x * len, lift, bd.y * len);
            let axis = (tip - hand).normalize_or_zero();
            let flat = vec3(bside.x, 0.0, bside.y).normalize_or_zero();
            let up = axis.cross(flat).normalize_or_zero();
            let edge_col = Color::new((blade_rgb.0 + 0.26) * glow,
                                      (blade_rgb.1 + 0.26) * glow,
                                      (blade_rgb.2 + 0.30) * glow, 1.0);
            let rune_col = Color::new(rune_rgb.0 * glow, rune_rgb.1 * glow,
                                      rune_rgb.2 * glow, 1.0);
            // Gagang dua-tangan kulit oxblood + Wheel Pommel kuningan tua
            let oxblood = Color::new(0.68, 0.24, 0.26, 1.0);
            let pom = hand - axis * 0.32;
            blade_seg(bt, pom, hand, flat, up, 0.036, 0.036, 0.038, 0.038,
                      TX_ACCENT_MAROON, oxblood);
            cube_at(bt, pom, 0.12, TX_SHIELD, dark);
            cube_at(bt, pom - axis * 0.04, 0.068, TX_GOLDTRIM,
                    Color::new(0.92, 0.80, 0.58, 1.0));
            // Ricasso & Swept Gothic Crossguard dengan finial brass antik
            cube_at(bt, hand, 0.16, TX_SHIELD, dark);
            for sgn in [-1.0f32, 1.0] {
                let q = hand + flat * (sgn * 0.19) + axis * 0.06;
                blade_seg(bt, hand, q, axis, up, 0.034, 0.034, 0.024, 0.024,
                          TX_SHIELD, dark);
                cube_at(bt, q, 0.072, TX_GOLDTRIM,
                        Color::new(0.92, 0.82, 0.60, 1.0));
            }
            // Bilah pipih Knight's Greatsword meruncing + fuller gelap tengah
            let p1 = hand + axis * (len * 0.38);
            let p2 = hand + axis * (len * 0.78);
            blade_seg(bt, hand, p1, flat, up, 0.094, 0.022, 0.086, 0.022,
                      TX_BLADE, blade_col);
            blade_seg(bt, p1, p2, flat, up, 0.086, 0.022, 0.068, 0.018,
                      TX_BLADE, edge_col);
            blade_seg(bt, p2, tip, flat, up, 0.068, 0.018, 0.008, 0.006,
                      TX_BLADE, edge_col);
            blade_seg(bt, hand + axis * 0.06, p2, flat, up,
                      0.028, 0.027, 0.020, 0.022, TX_SHIELD, dark);
            if has_flame {
                for k in 0..2 {
                    let f = 0.36 + k as f32 * 0.28;
                    let wisp = (time * 7.5 + k as f32 * 1.9).sin() * 0.04;
                    let fp = hand + axis * (len * f) + flat * wisp;
                    bt.cross(fp.x, fp.y - 0.06, fp.z, 0.22, 0.22,
                             if k % 2 == 0 { TX_FLAME } else { TX_EMBER },
                             rune_col);
                }
            }
            let back_c = vec3(pos.x / T - d.x * 0.30,
                              1.05 + jump,
                              pos.y / T - d.y * 0.30);
            let front_c = hand_l + vec3(d.x * 0.10, 0.02,
                                        d.y * 0.10);
            let sc = if broken > 0.0 {
                let o = souls_guard_break_pose(1.0 - broken).broken;
                front_c + vec3(-side.x * 0.30 * o, -0.18 * o,
                               -side.y * 0.30 * o)
            } else {
                front_c + (back_c - front_c) * tw
            };
            draw_kite_shield(bt, sc, side, d, false, sword_buff[0] > 0.0);
        }
        1 => { // Cross-Winged Partizan + Iron Heater Buckler Dark Souls (tanpa tier visual)
            let two = twohand.clamp(0.0, 1.0);
            let poke = guard && atk >= 0.0 && two < 0.5;
            let sp = souls_spear_pose(atk, combo, two, poke);
            let ext = if skill >= 0.0 { 0.85 } else { sp.sweep };
            let (blade_rgb, aura_rgb, has_storm) = spear_tip_palette(tier, rage_t);
            let blade_col = Color::new(blade_rgb.0 * glow, blade_rgb.1 * glow,
                                       blade_rgb.2 * glow, 1.0);
            let edge_col = Color::new((blade_rgb.0 + 0.24) * glow,
                                      (blade_rgb.1 + 0.24) * glow,
                                      (blade_rgb.2 + 0.28) * glow, 1.0);
            let aura_col = Color::new(aura_rgb.0 * glow, aura_rgb.1 * glow,
                                      aura_rgb.2 * glow, 1.0);
            let lift = souls_spear_combo_lift(combo, atk, ext);
            let shaft1 = vec3(d.x, lift, d.y).normalize();
            let shaft2 = (hand_l - hand).normalize_or_zero();
            let shaft2 = if shaft2 == Vec3::ZERO { shaft1 } else { shaft2 };
            let shaft = (shaft1 + (shaft2 - shaft1) * two).normalize_or_zero();
            let shaft = if shaft == Vec3::ZERO { shaft1 } else { shaft };
            let back = hand - shaft * 0.88;
            let tip_len = if poke { 0.82 + ext.max(0.0) * 0.54 }
                else if combo % 4 == 3 && atk >= 0.0 { 1.24 + ext.max(0.0) * 0.64 }
                else { 1.14 + ext.max(0.0) * 0.60 };
            let tip1 = hand + shaft * tip_len;
            let tip2 = hand_l + shaft * (0.72 + ext.max(0.0) * 0.54);
            let h3_sweep = if combo % 4 == 2 && atk >= 0.0 && two < 0.5 { 0.45 } else { two };
            let tip = tip1 + (tip2 - tip1) * h3_sweep;
            let sd = vec2(shaft.x, shaft.z).normalize_or_zero();
            let sd = if sd == Vec2::ZERO { vec2(0.0, 1.0) } else { sd };
            let s_side = vec2(-sd.y, sd.x);
            let shaft_col = Color::new(0.58, 0.44, 0.31, 1.0);
            beam_cubes(bt, back, tip, 0.082, TX_WOOD, shaft_col);
            // Langet besi gelap + cincin penahan dekat pangkal bilah + butt-spike
            let base_p = tip - shaft * 0.22;
            beam_cubes(bt, base_p - shaft * 0.34, base_p, 0.092, TX_SHIELD, dark);
            cube_at(bt, base_p - shaft * 0.17, 0.105, TX_SHIELD, dark);
            cube_at(bt, back, 0.115, TX_BLADE, edge_col);
            cube_at(bt, back - shaft * 0.12, 0.080, TX_SHIELD, dark);
            // Mata tombak Partizan bertulang tengah + ujung runcing
            cube_at(bt, tip, 0.195, TX_BLADE, blade_col);
            cube_at(bt, tip + shaft * 0.16, 0.135, TX_BLADE, edge_col);
            cube_at(bt, tip + shaft * 0.31, 0.082, TX_BLADE, steel);
            beam_cubes(bt, base_p, tip + shaft * 0.22, 0.052, TX_BLADE, edge_col);
            // Cross-lugs besi + ujung brass tua + pennant crimson
            cube_at(bt, base_p, 0.135, TX_SHIELD, dark);
            for sgn in [-1.0f32, 1.0] {
                cube_at(bt, base_p + vec3(s_side.x * sgn * 0.14, 0.015, s_side.y * sgn * 0.14)
                    + shaft * 0.04, 0.09, TX_SHIELD, dark);
                cube_at(bt, base_p + vec3(s_side.x * sgn * 0.20, 0.03, s_side.y * sgn * 0.20)
                    + shaft * 0.08, 0.068, TX_GOLDTRIM,
                    Color::new(0.90, 0.80, 0.60, 1.0));
            }
            for k in -1..=1 {
                beam_cubes(bt, base_p,
                           base_p + vec3(-sd.x * 0.18 - sd.y * 0.09 * k as f32,
                                         -0.26, -sd.y * 0.18 + sd.x * 0.09 * k as f32),
                           0.052, TX_ACCENT_MAROON, Color::new(0.86, 0.26, 0.28, 1.0));
            }
            if has_storm {
                for k in 0..2 {
                    let f = 0.08 + k as f32 * 0.14;
                    let wisp = (time * 8.0 + k as f32 * 2.1).sin() * 0.045;
                    let fp = tip + shaft * f + vec3(s_side.x * wisp, 0.07, s_side.y * wisp);
                    cube_at(bt, fp, 0.068,
                            if k % 2 == 0 { TX_FLAME } else { TX_EMBER }, aura_col);
                }
            }
            let back_c = vec3(pos.x / T - d.x * 0.30, 1.05 + jump,
                              pos.y / T - d.y * 0.30);
            let front_c = hand_l + vec3(d.x * 0.10, 0.02, d.y * 0.10);
            let sc = front_c + (back_c - front_c) * two;
            draw_kite_shield(bt, sc, side, d, true, false);
        }
        2 => { // Blackhorn Recurve Warbow + Broadhead War-Arrows (tanpa tier visual)
            let bc = bow_class_data(bow_class);
            let flex = if bow_draw > 0.0 {
                bow_pull_curve_c(bow_draw, bow_class)
            } else if atk >= 0.0 {
                (atk * 30.0).sin() * 0.18 * (1.0 - atk)
            } else { 0.0 };
            let c = hand_l - vec3(d.x * 0.24, 0.0, d.y * 0.24);
            let mut prev: Option<Vec3> = None;
            let mut ends = [Vec3::ZERO; 2];
            for i in 0..=8 {
                let a = -1.22 + 2.44 * i as f32 / 8.0;
                let bend = flex * 0.16 * a.sin().abs().powi(2);
                let p = c + vec3(d.x * (a.cos() * 0.24 - bend),
                                 a.sin() * bc.limb_len,
                                 d.y * (a.cos() * 0.24 - bend));
                if i == 0 { ends[0] = p; }
                if i == 8 { ends[1] = p; }
                if let Some(q) = prev {
                    beam_cubes(bt, q, p, 0.072, TX_WOOD,
                               Color::new(0.56, 0.40, 0.26, 1.0));
                }
                prev = Some(p);
            }
            // Ujung siyah tanduk/besi gelap + kerah brass + grip oxblood
            for e in ends {
                cube_at(bt, e + vec3(d.x * 0.10, 0.0, d.y * 0.10),
                        0.086, TX_SHIELD, dark);
                cube_at(bt, e + vec3(d.x * 0.04, 0.0, d.y * 0.04),
                        0.062, TX_GOLDTRIM, Color::new(0.88, 0.78, 0.58, 1.0));
            }
            cube_at(bt, c + vec3(d.x * 0.24, 0.0, d.y * 0.24), 0.12,
                    TX_ACCENT_MAROON, Color::new(0.76, 0.26, 0.28, 1.0));
            let rest = c - vec3(d.x * 0.10, 0.0, d.y * 0.10);
            let nock = if bow_draw > 0.0 { hand }
                else if atk >= 0.0 {
                    let k = (atk * 6.0).min(1.0);
                    let vib = (atk * 34.0).sin() * 0.03 * (1.0 - atk);
                    hand + (rest - hand) * k
                        + vec3(d.x * vib, 0.0, d.y * vib)
                } else { rest };
            let string_col = Color::new(0.84, 0.78, 0.68, 1.0);
            beam_cubes(bt, ends[0], nock, 0.035, TX_WALL_WHITE, string_col);
            beam_cubes(bt, nock, ends[1], 0.035, TX_WALL_WHITE, string_col);
            if bow_draw > 0.0 || (atk >= 0.0 && atk < 0.26) {
                let bst = bow_step_data(combo);
                let shaft = vec2(hand_l.x - hand.x,
                                 hand_l.z - hand.z)
                    .normalize_or_zero();
                let shaft = if shaft == Vec2::ZERO { d }
                            else { shaft };
                let base_ang = shaft.y.atan2(shaft.x);
                let release_f = if bow_draw > 0.0 { 0.0 } else { (atk / 0.26) * 0.45 };
                for i in 0..bst.arrows {
                    let a = base_ang + bow_arrow_angle(combo, i);
                    let ad = vec2(a.cos(), a.sin());
                    let nock_p = nock + vec3(ad.x * release_f, 0.0, ad.y * release_f);
                    let tip = hand_l + vec3(ad.x * (0.55 + release_f), 0.0,
                                            ad.y * (0.55 + release_f));
                    beam_cubes(bt, nock_p, tip, 0.048, TX_WOOD,
                               if bow_fire {
                                   Color::new(1.75, 0.78, 0.30, 1.0)
                               } else {
                                   Color::new(0.72, 0.54, 0.36, 1.0)
                               });
                    cube_at(bt, tip, 0.105, TX_BLADE,
                            if bow_pierce_c(combo, bow_fire, bow_class) != 0 {
                                Color::new(bst.col.0 * 1.4,
                                           bst.col.1 * 1.4,
                                           bst.col.2 * 1.4, 1.0)
                            } else { steel });
                    if bow_fire {
                        cube_at(bt, nock + vec3(ad.x * 0.35, 0.10,
                                                ad.y * 0.35),
                                0.11, TX_ACCENT_MAROON,
                                Color::new(1.85, 0.92, 0.35, 1.0));
                    }
                }
                cube_at(bt, nock + vec3(0.0, 0.08, 0.0), 0.095,
                        TX_ACCENT_MAROON, Color::new(0.86, 0.30, 0.32, 1.0));
                cube_at(bt, nock - vec3(0.0, 0.08, 0.0), 0.095,
                        TX_WALL_WHITE, string_col);
            }
        }
        _ => { // Carian Gothic Catalyst + Carian Slicer (tanpa tier/cincin/lonceng)
            let (side_tilt, lift, orb_scale) = match combo {
                0 => (0.0, 0.0, 1.0),
                1 => (-0.34, 0.10, 0.95),
                2 => (0.30, -0.14, 1.15),
                3 => (-0.18, 0.22, 1.0),
                4 => (0.0, 0.36, 1.08),
                5 => (0.42, 0.14, 1.0),
                6 => (0.0, 0.48, 1.24),
                7 => (-0.42, -0.06, 1.10),
                _ => (0.0, 0.56, 1.32),
            };
            let charge = if mage_cast >= 0.0 {
                souls_mage_pose(mage_cast, mage_kind,
                                element, twohand).sweep
            } else { 0.0 };
            let (sl_on, sl_ang, sl_alpha) = mage_slicer_phase(atk, mage_cast, combo);
            let swing = if mage_cast >= 0.0 { charge }
                else if atk >= 0.0 {
                    (atk * std::f32::consts::PI).sin()
                } else { 0.30 };
            let top = if mage_kind == MAGE_CAST_HEAL
                    && mage_cast >= 0.0 {
                (hand + hand_l) * 0.5 + vec3(0.0, 0.42, 0.0)
            } else if sl_on {
                hand + vec3(
                    d.x * 0.46 + side.x * sl_ang.sin() * 0.48,
                    0.34 - sl_ang * 0.42,
                    d.y * 0.46 + side.y * sl_ang.sin() * 0.48)
            } else {
                hand + vec3(
                    d.x * 0.10 + side.x * side_tilt * swing,
                    0.70 + lift * swing,
                    d.y * 0.10 + side.y * side_tilt * swing)
            };
            // Batang ironwood gelap + grip oxblood + kerah brass
            beam_cubes(bt, hand - vec3(0.0, 0.72, 0.0), top, 0.080,
                       TX_WOOD, Color::new(0.42, 0.30, 0.22, 1.0));
            cube_at(bt, hand, 0.10, TX_ACCENT_MAROON,
                    Color::new(0.72, 0.24, 0.26, 1.0));
            cube_at(bt, top - vec3(0.0, 0.12, 0.0), 0.11, TX_GOLDTRIM,
                    Color::new(0.88, 0.78, 0.58, 1.0));
            if twohand > 0.05 {
                beam_cubes(bt, hand_l, top, 0.072,
                           TX_WOOD, Color::new(0.46, 0.33, 0.24, 1.0));
            }
            // Mahkota Gothic besi ber-tanduk mengapit kristal Glintstone berfaset
            cube_at(bt, top, 0.135, TX_SHIELD, dark);
            for sgn in [-1.0f32, 1.0] {
                beam_cubes(bt,
                           top + vec3(side.x * sgn * 0.11, 0.02, side.y * sgn * 0.11),
                           top + vec3(side.x * sgn * 0.14 + d.x * 0.05, 0.24,
                                      side.y * sgn * 0.14 + d.y * 0.05),
                           0.056, TX_SHIELD, dark);
            }
            let pulse = 1.0 + (time * 4.5).sin() * 0.10
                + charge * 0.45
                + if skill >= 0.0 { 0.40 } else if atk >= 0.0 { 0.24 } else { 0.0 };
            let ec = if element <= 4 { element_col(element) }
                else { (0.48, 0.68, 0.90) };
            let ecol = Color::new(ec.0 * 1.35, ec.1 * 1.40,
                                  ec.2 * 1.50, 1.0);
            let gem_c = top + vec3(0.0, 0.17, 0.0);
            cube_at(bt, gem_c, 0.24 * pulse * orb_scale, TX_GEM, ecol);
            cube_at(bt, gem_c + vec3(-0.04, 0.06, 0.04), 0.095 * pulse,
                    TX_WALL_WHITE, Color::new(1.55, 1.75, 1.95, 1.0));
            if element <= 4 && preview {
                let mst = mage_step_data(combo);
                let base_ang = d.y.atan2(d.x);
                for i in 0..mst.orbs {
                    if mst.orbs > 1 && i == mage_main_orb(combo) {
                        continue;
                    }
                    let a = base_ang + mage_orb_angle(combo, i);
                    let ad = vec2(a.cos(), a.sin());
                    cube_at(bt, gem_c + vec3(ad.x * 0.54, 0.0,
                                             ad.y * 0.54),
                            0.14, TX_GEM, ecol);
                }
            }
            // Bilah spektral pipih Carian Slicer (H2 tebas turun / H3 tebas balik naik)
            if sl_on {
                let s_dir = (top - hand).normalize_or_zero();
                let s_dir = if s_dir == Vec3::ZERO { vec3(d.x, 0.0, d.y) } else { s_dir };
                let flat_s = vec3(-s_dir.z, 0.0, s_dir.x).normalize_or_zero();
                let up_s = s_dir.cross(flat_s).normalize_or_zero();
                let st_p = gem_c + s_dir * 0.14;
                let en_p = st_p + s_dir * (1.32 * sl_alpha.max(0.35));
                let sl_col = Color::new(ec.0 * 1.75, ec.1 * 1.85, ec.2 * 2.10, 1.0);
                blade_seg(bt, st_p, en_p, flat_s, up_s, 0.085, 0.025, 0.012, 0.008,
                          TX_GEM, sl_col);
                blade_seg(bt, st_p, en_p, up_s, flat_s, 0.045, 0.018, 0.008, 0.006,
                          TX_WALL_WHITE, Color::new(1.85, 2.05, 2.35, 1.0));
            } else if combo % 4 == 3 && (mage_cast >= 0.0 || atk >= 0.0) {
                // H4 focus 2H + 3 shard Carian Piercer + wrist flourish
                let pf = if mage_cast >= 0.0 { mage_cast } else { atk };
                let spin = if pf > 0.72 { (pf - 0.72) * 14.0 } else { 0.0 };
                let s_col = Color::new(ec.0 * 1.8, ec.1 * 1.9, ec.2 * 2.15, 1.0);
                for sh in -1..=1 {
                    let sh_ang = sh as f32 * 0.24 + spin * 0.2;
                    let sd3 = vec3(rot2(d, sh_ang).x, 0.06 * sh as f32,
                                   rot2(d, sh_ang).y).normalize();
                    let sf = vec3(-sd3.z, 0.0, sd3.x).normalize_or_zero();
                    let su = sd3.cross(sf).normalize_or_zero();
                    let p0 = gem_c + sd3 * 0.18 + sf * (sh as f32 * 0.12);
                    let p1 = p0 + sd3 * (0.58 + 0.30 * (1.0 - (pf - 0.5).abs() * 2.0).clamp(0.0, 1.0));
                    blade_seg(bt, p0, p1, sf, su, 0.045, 0.015, 0.006, 0.004,
                              TX_GEM, s_col);
                }
            }
            if skill >= 0.0 || (mage_cast >= 0.0
                    && mage_kind != MAGE_CAST_ORB) {
                let rr = 1.80 - charge * 0.80;
                ring_cubes(bt, pos, rr, 0.52, 0.065,
                           TX_GEM, ecol);
            }
        }
    }
    bt.y_off = 0.0;
}

// orb elemen: bentuk+warna per elemen, dipakai luar ruangan
// DAN interior supaya bentuk elemen tidak hilang di dalam
fn orb3d(bt: &mut B, pos: Vec2, vel: Vec2, elem_b: u8,
         main_orb: bool, time: f32) {
    let (x, z) = (pos.x / T, pos.y / T);
    let d = vel.normalize_or_zero();
    let el = shot_element(elem_b);
        let ec = match el {
            Some(e) => element_col(e),
            None => (0.75, 0.40, 1.0),
        };
        let ecol = Color::new(ec.0 * 1.9, ec.1 * 1.9,
                              ec.2 * 1.9, 1.0);
        let sz = if main_orb { 0.38 } else { 0.30 };
        cube_at(bt, vec3(x, 1.16, z), sz,
                TX_GEM, ecol);
        cube_at(bt, vec3(x, 1.16, z), 0.18,
                TX_WALL_WHITE, Color::new(2.0, 1.95, 2.0, 1.0));
        match el {
            Some(0) => { // Api: lidah naik
                cube_at(bt, vec3(x, 1.48, z), 0.20,
                        TX_WALL_WHITE,
                        Color::new(2.2, 1.0, 0.35, 1.0));
                cube_at(bt, vec3(x, 1.72, z), 0.12,
                        TX_GOLDTRIM,
                        Color::new(2.2, 1.7, 0.6, 1.0));
            }
            Some(1) => { // Air: cincin gelombang samping
                let sd = vec2(-d.y, d.x);
                for sgn in [-1.0f32, 1.0] {
                    cube_at(bt,
                            vec3(x + sd.x * 0.34 * sgn, 1.16,
                                 z + sd.y * 0.34 * sgn),
                            0.16, TX_ACCENT_TEAL, ecol);
                }
            }
            Some(2) => { // Petir: zigzag belakang
                for k in 1..4 {
                    let off = if k % 2 == 0 { 0.16 } else { -0.16 };
                    cube_at(bt,
                            vec3(x - d.x * 0.22 * k as f32
                                 - d.y * off, 1.16,
                                 z - d.y * 0.22 * k as f32
                                 + d.x * off),
                            0.13, TX_WALL_WHITE, ecol);
                }
            }
            Some(3) => { // Tanah: kubus batu rendah besar
                cube_at(bt, vec3(x, 0.92, z), 0.30,
                        TX_WOOD,
                        Color::new(1.25, 0.92, 0.55, 1.0));
            }
            Some(4) => { // Cahaya: salib emas
                cube_at(bt, vec3(x, 1.50, z), 0.14,
                        TX_GOLDTRIM, ecol);
                cube_at(bt, vec3(x, 0.84, z), 0.14,
                        TX_GOLDTRIM, ecol);
            }
            _ => {}
        }
        beam_cubes(bt, vec3(x - d.x * 0.85, 1.16, z - d.y * 0.85),
                   vec3(x, 1.16, z), 0.10, TX_WALL_WHITE,
                   Color::new(ec.0 * 1.5, ec.1 * 1.5,
                              ec.2 * 1.5, 0.85));
        for k in 0..3 { // sparkle emas mengorbit orb
            let oa = time * 9.0 + k as f32 * 2.1;
            cube_at(bt,
                    vec3(x + oa.cos() * 0.34,
                         1.16 + oa.sin() * 0.22,
                         z + oa.sin() * 0.34),
                    0.08, TX_GOLDTRIM, WHITE);
        }
}

// mesh senjata murni untuk tes (tanpa GPU)
#[cfg(test)]
pub(crate) fn weapon_mesh(weapon: usize) -> MeshData {
    weapon_mesh_tier(weapon, 3)
}
#[cfg(test)]
pub(crate) fn weapon_mesh_tier(weapon: usize, tier: i32)
    -> MeshData {
    let mut b = B::new();
    weapon3d(&mut b, vec2(0.0, 0.0), vec2(1.0, 0.0), weapon,
             0.5, -1.0, false, 0.55, 0.0, 0.0, 8, true, 2, false,
             0.0, false, false, 1.0, 0.0, false, 0.0, 0,
             -1.0, 255, tier, VAR_NEUTRAL, [0.0, 0.0], 0.0);
    let gy = ground_y(vec2(0.0, 0.0));
    for v in &mut b.v { v.position.y -= gy; }
    MeshData { vertices: b.v, indices: b.i, dropped_quads: b.dropped }
}
// mesh busur slash murni untuk tes
#[cfg(test)]
pub(crate) fn slash_mesh() -> MeshData {
    let mut b = B::new();
    arc_cubes(&mut b, vec2(0.0, 0.0), 1.0, 2.0, 0.0, 1.3, 0.16,
              TX_ACCENT_TEAL, WHITE, 14);
    MeshData { vertices: b.v, indices: b.i, dropped_quads: b.dropped }
}

// proyeksi titik dunia -> layar untuk label (game-ui-ux: label
// nama/Q/callout tetap teks 2D tajam di atas render 3D)
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn project_point(cam: Vec3, target: Vec3, p: Vec3,
                            w: f32, h: f32) -> Option<Vec2> {
    project_point_fov(cam, target, p, w, h, CAM_FOVY)
}
pub(crate) fn project_point_fov(cam: Vec3, target: Vec3,
                                p: Vec3, w: f32, h: f32,
                                fovy: f32) -> Option<Vec2> {
    let fwd = (target - cam).normalize_or_zero();
    let right = fwd.cross(vec3(0.0, 1.0, 0.0)).normalize_or_zero();
    let up = right.cross(fwd);
    let d = p - cam;
    let z = d.dot(fwd);
    if z < 0.5 { return None; }
    let tan = (fovy.to_radians() / 2.0).tan();
    let nx = d.dot(right) / (z * tan * (w / h.max(1.0)));
    let ny = d.dot(up) / (z * tan);
    if !(-1.15..=1.15).contains(&nx) || !(-1.15..=1.15).contains(&ny) {
        return None;
    }
    Some(vec2((nx * 0.5 + 0.5) * w, (0.5 - ny * 0.5) * h))
}
fn label_at(cam: Vec3, target: Vec3, fovy: f32, p: Vec3,
            text: &str, size: f32, fg: Color, bg: Color) {
    let Some(s) = project_point_fov(cam, target, p,
                                screen_width(), screen_height(),
                                fovy)
    else { return };
    let tw = measure_text(text, None, size as u16, 1.0).width;
    draw_rectangle(s.x - tw / 2.0 - 7.0, s.y - size * 0.95,
                   tw + 14.0, size * 1.28, bg);
    draw_text(text, s.x - tw / 2.0, s.y, size, fg);
}

// mesh interior voxel murni (Fase 5): lantai kayu, dinding utara
// penuh berjendela, sisi setengah, selatan rendah cutaway supaya
// kamera miring melihat ke dalam (level-design: tidak ada
// soft-lock visual), perabot rak buku, meja warung, keset keluar.
pub(crate) fn interior_mesh(interior: &Interior, shop: bool) -> MeshData {
    let mut b = B::new();
    let (w, h) = (interior.w, interior.h);
    let wall = match interior.building.kind {
        TK_LANDMARK => TX_WALL_MOSQUE,
        TK_CAMPUS => TX_WALL_CAMPUS,
        _ => TX_WALL_CREAM,
    };
    for ty in 0..h {
        for tx in 0..w {
            let (x, z) = (tx as f32, ty as f32);
            match interior.tile(tx, ty) {
                IN_WALL => {
                    let hh = if ty == 0 { IN_WALL_NORTH_H }
                        else if ty == h - 1 { IN_WALL_SOUTH_H }
                        else { IN_WALL_SIDE_H };
                    b.cube(x, 0.0, z, x + 1.0, hh, z + 1.0, wall, WHITE);
                    if ty == 0 && tx % 3 == 1 { // jendela dinding utara
                        b.quad([vec3(x + 0.22, 1.25, z + 1.02),
                                vec3(x + 0.78, 1.25, z + 1.02),
                                vec3(x + 0.78, 2.15, z + 1.02),
                                vec3(x + 0.22, 2.15, z + 1.02)],
                               TX_WINDOW, WHITE);
                    }
                }
                IN_PROP => {
                    b.top(tx, ty, 0.0, TX_WOOD, shade(WHITE, 1.12));
                    // zona: dapur timur-laut counter rendah,
                    // kamar timur-selatan ranjang rendah,
                    // counter warung rendah, sisanya rak tinggi
                    let px = w * 2 / 3;
                    let low = (shop && ty == 3)
                        || (interior.floor == 1 && ty >= h / 2)
                        || (tx > px && w >= 8 && h >= 7
                            && interior.floor == 0);
                    let ph = if low { IN_PROP_LOW_H }
                             else { IN_PROP_HIGH_H };
                    b.cube(x + 0.08, 0.0, z + 0.08, x + 0.92, ph,
                           z + 0.92, TX_WOOD,
                           Color::new(0.72, 0.52, 0.34, 1.0));
                    if low && tx > px && ty >= h / 2 {
                        // selimut ranjang kamar
                        b.cube(x + 0.12, ph, z + 0.12, x + 0.88,
                               ph + 0.16, z + 0.88, TX_ACCENT_MAROON,
                               Color::new(1.2, 0.55, 0.6, 1.0));
                    }
                    if low && tx > px && ty < h / 2 {
                        // tungku dapur menyala kecil
                        b.cube(x + 0.3, ph, z + 0.3, x + 0.7,
                               ph + 0.22, z + 0.7, TX_EMBER,
                               Color::new(1.8, 1.1, 0.5, 1.0));
                    }
                    for k in 0..3 { // punggung buku warna-warni
                        let bc = [Color::new(1.5, 0.5, 0.45, 1.0),
                                  Color::new(0.45, 0.75, 1.5, 1.0),
                                  Color::new(0.5, 1.2, 0.6, 1.0)][k];
                        if !low {
                            b.cube(x + 0.16 + k as f32 * 0.24, 0.35,
                                   z + 0.86, x + 0.34 + k as f32 * 0.24,
                                   1.35, z + 0.97, TX_WALL_WHITE, bc);
                        }
                    }
                }
                IN_MAT => {
                    b.top(tx, ty, 0.03, TX_ACCENT_MAROON,
                          Color::new(1.25, 0.45, 0.48, 1.0));
                }
                IN_STAIR => {
                    // anak tangga naik ke utara: 3 undakan per
                    // tile, makin tinggi makin terang (rim Codixel),
                    // tepi emas di undakan teratas terbaca arah
                    b.top(tx, ty, 0.0, TX_WOOD, shade(WHITE, 0.8));
                    for k in 0..3 {
                        let zz = z + k as f32 / 3.0;
                        // monoton naik ke utara 0,10..0,90,
                        // <=0,10 m dari ramp ground_y/stair_height
                        let hh = 0.10 + (4 - ty).max(0) as f32 * 0.30
                            + (2 - k) as f32 * 0.10;
                        b.cube(x + 0.06, 0.0, zz, x + 0.94, hh,
                               zz + 1.0 / 3.0, TX_WOOD,
                               Color::new(0.85 + hh * 0.35,
                                          0.62 + hh * 0.22,
                                          0.40, 1.0));
                    }
                    if ty == 2 {
                        b.cube(x + 0.06, 1.02, z, x + 0.94,
                               IN_STAIR_TOP_H,
                               z + 0.12, TX_ACCENT_MAROON,
                               Color::new(1.9, 1.45, 0.55, 1.0));
                    }
                }
                _ => {
                    // lantai dua tint lebih hangat: beda lantai
                    // terbaca tanpa label saja (ui-ux)
                    let tint = if interior.floor == 1 {
                        if (tx + ty) % 2 == 0 {
                            Color::new(1.12, 0.98, 0.82, 1.0)
                        } else { Color::new(0.98, 0.86, 0.72, 1.0) }
                    } else if (tx + ty) % 2 == 0 { WHITE }
                    else { shade(WHITE, 0.90) };
                    b.top(tx, ty, 0.0, TX_WOOD, tint);
                }
            }
        }
    }
    // karpet tengah + tiang pintu selatan di kolom keset
    let (cx, cz) = (w as f32 / 2.0, h as f32 / 2.0);
    let (rx, rz) = if w >= 8 && h >= 7 {
        (w as f32 / 3.0, h as f32 / 2.0) // karpet ruang tamu barat
    } else { (cx, cz) };
    if interior.floor == 0 { // karpet tidak menembus partisi atas
    b.quad([vec3(rx - w as f32 * 0.18, 0.02, rz + h as f32 * 0.20),
            vec3(rx + w as f32 * 0.18, 0.02, rz + h as f32 * 0.20),
            vec3(rx + w as f32 * 0.18, 0.02, rz - h as f32 * 0.20),
            vec3(rx - w as f32 * 0.18, 0.02, rz - h as f32 * 0.20)],
           TX_ACCENT_BLUE, Color::new(0.75, 0.9, 1.35, 0.85));
    }
    let mat = interior.mat_tile();
    if interior.floor == 0 { // tiang pintu hanya lantai bawah
    for sgn in [-1.0f32, 1.0] {
        let px = mat.0 as f32 + 0.5 + sgn * 0.55;
        b.cube(px - 0.09, 0.0, h as f32 - 0.12, px + 0.09,
               IN_DOOR_POST_H,
               h as f32 + 0.06, TX_WOOD, WHITE);
    }
    b.cube(mat.0 as f32 - 0.15, IN_DOOR_POST_H, h as f32 - 0.12,
           mat.0 as f32 + 1.15, IN_DOOR_HEADER_H, h as f32 + 0.06,
           TX_WOOD, WHITE);
    }
    if !shop && interior.floor == 0
        && interior.building.kind == TK_HOUSE { // lemari rumah saja
        let (rx, rz) = interior.wardrobe_pos();
        b.cube(rx - 0.45, 0.0, rz - 0.35, rx + 0.45,
               IN_WARDROBE_H, rz + 0.35,
               TX_WOOD, Color::new(0.72, 0.52, 0.34, 1.0));
        for k in 0..4 {
            let gc = [Color::new(0.25, 0.40, 0.90, 1.0),
                      Color::new(0.90, 0.30, 0.35, 1.0),
                      Color::new(0.35, 0.75, 0.45, 1.0),
                      Color::new(0.95, 0.80, 0.40, 1.0)][k];
            b.cube(rx - 0.36 + k as f32 * 0.20, 0.75, rz + 0.36,
                   rx - 0.20 + k as f32 * 0.20, 1.75, rz + 0.46,
                   TX_WALL_WHITE, gc);
        }
    }
    if shop { // barang di atas counter warung
        let (rx, rz) = (cx, 3.0);
        for k in 0..4 {
            let gc = [Color::new(1.6, 0.8, 0.45, 1.0),
                      Color::new(0.8, 1.35, 0.6, 1.0),
                      Color::new(1.7, 1.45, 0.6, 1.0),
                      Color::new(0.95, 1.25, 1.6, 1.0)][k];
            cube_at(&mut b, vec3(rx - 1.2 + k as f32 * 0.8, 1.02, rz + 0.5),
                    0.34, TX_WALL_WHITE, gc);
        }
    }
    MeshData { vertices: b.v, indices: b.i, dropped_quads: b.dropped }
}

// gambar dunia 3D + entitas dasar; HUD/dialog digambar pemanggil
// sesudahnya sebagai overlay 2D (tidak berubah)
// ---- lapisan alam & desa hidup (Codixel environment) ----
// Efek deterministik dari hash tile + waktu: tanpa state
// partikel tersimpan, tanpa alokasi per frame, cap keras
// ENV_PARTICLE_CAP. Skala jarak: hanya radius pandang kamera.
// Api/air/angin/tanah/listrik/daun jatuh/asap/kunang/burung.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) const ENV_PARTICLE_CAP: usize = 420;
const ENV_RADIUS: i32 = 30; // meter dari fokus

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
    let mut amb_sky = mix3([0.40, 0.45, 0.50],
                           [0.10, 0.13, 0.22], nf);
    let mut amb_gnd = mix3([0.32, 0.29, 0.23],
                           [0.06, 0.07, 0.10], nf);
    let grey = [0.42, 0.45, 0.50];
    amb_sky = mix3(amb_sky, grey, wi * 0.55 * (1.0 - nf));
    amb_gnd = mix3(amb_gnd, [0.34, 0.34, 0.34],
                   wi * 0.45 * (1.0 - nf));
    if (5.0..=19.2).contains(&h) {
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
    } else {
        // bulan: lintasan malam 19.30..04.30, cahaya biru
        // lemah, shadow tipis tetap terbaca arahnya.
        let mp = if h >= 19.5 { (h - 19.5) / 9.0 }
                 else { (h + 4.5) / 9.0 };
        let mp = mp.clamp(0.0, 1.0);
        let dir = vec3((mp * std::f32::consts::PI).cos() * 0.72,
                        0.42 + (mp * std::f32::consts::PI).sin()
                            * 0.55, -0.30)
            .normalize_or_zero();
        let inten = 0.20 * (1.0 - wi * 0.9);
        SunLight { dir: [dir.x, dir.y, dir.z],
            color: [0.55 * inten, 0.68 * inten, 1.0 * inten],
            ambient_sky: amb_sky, ambient_ground: amb_gnd,
            shadow_strength: 0.38 * (1.0 - wi) * (1.0 - wi) }
    }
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
fn streak_beam(b: &mut B, p0: Vec3, p1: Vec3, w0: f32, w1: f32,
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
fn glow_quad(b: &mut B, cx: f32, y: f32, cz: f32, r: f32,
             tint: Color) {
    b.quad([vec3(cx - r, y, cz + r), vec3(cx + r, y, cz + r),
            vec3(cx + r, y, cz - r), vec3(cx - r, y, cz - r)],
           TX_EMBER, tint);
}
// api unggun/lentera: dua lapis silang api (luar oranye + inti putih-emas) +
// bara bintang melingkar naik + pijar tanah hangat
fn flame_fx(b: &mut B, x: f32, y: f32, z: f32, s: f32, t: f32,
            seed: u32, night: f32, wind: f32, n: &mut usize,
            cap: usize) {
    let flick = 0.9 + 0.18 * (t * 11.0 + seed as f32).sin()
        + 0.08 * (t * 23.0).sin();
    b.cross(x, y, z, 0.68 * s * flick, 0.92 * s * flick, TX_FLAME,
            Color::new(2.25, 1.55, 0.95, 1.0));
    b.cross(x, y + 0.04 * s, z, 0.36 * s * flick, 0.56 * s * flick,
            TX_FLAME, Color::new(2.55, 2.30, 1.65, 0.95));
    glow_quad(b, x, y + 0.03, z, 1.25 * s,
              Color::new(2.15, 1.25, 0.42, 0.38 + night * 0.58));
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
// asap cerobong/dapur: kepulan 3-nada bergulung membesar lalu menyusut halus
fn smoke_fx(b: &mut B, x: f32, y: f32, z: f32, t: f32,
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


// ---- hewan ambient (Codixel preview art-preview/ambient.png) ----
// Deterministik hash tile + waktu: tanpa state, tanpa save,
// non-hostile, non-solid (tidak pernah soft-lock). Anchor per
// zona tile; posisi wander melingkar kecil di sekitar anchor,
// kabur menjauhi pemain/dash. Cap lewat ENV_PARTICLE_CAP.
pub(crate) const AN_CHICKEN: u8 = 0;
pub(crate) const AN_DUCK: u8 = 1;
pub(crate) const AN_GOAT: u8 = 2;
pub(crate) const AN_CAT: u8 = 3;
pub(crate) const AN_DOG: u8 = 4;
pub(crate) const AN_FROG: u8 = 5;
// jenis hewan dari tile+hash murni (seam dites): None = kosong.
// Ambang jarang supaya desa hidup tapi tidak jadi peternakan.
pub(crate) fn animal_at(tile: u8, h: u32) -> Option<u8> {
    match tile {
        TK_GRASS if h % 211 == 0 => Some(AN_CHICKEN),
        TK_FIELD if h % 257 == 0 => Some(AN_GOAT),
        TK_GRASS if h % 389 == 0 => Some(AN_GOAT),
        TK_WATER if h % 173 == 0 => Some(AN_DUCK),
        TK_WATER if h % 149 == 7 => Some(AN_FROG),
        TK_PATH | TK_PLAZA if h % 307 == 0 => Some(AN_CAT),
        TK_PATH | TK_PLAZA if h % 401 == 3 => Some(AN_DOG),
        _ => None,
    }
}
// offset wander murni terbatas radius r dari anchor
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
// hewan per identitas desa: di dalam desa lebih hidup dan
// jenisnya mengikuti mata pencaharian; luar desa animal_at
// lama. Ambang 1/89 tile cocok = desa terasa berhewan tapi
// cap partikel tetap aman (dites kepadatan radius pandang).
pub(crate) fn animal_at_kind(tile: u8, h: u32, kind: Option<u8>)
    -> Option<u8> {
    let Some(k) = kind else { return animal_at(tile, h) };
    if h % 89 == 0 {
        let pick = match (k, tile) {
            (VK_NELAYAN, TK_WATER) => Some(AN_DUCK),
            (VK_NELAYAN, TK_GRASS) => Some(AN_CHICKEN),
            (VK_PETANI, TK_FIELD | TK_GRASS) => Some(AN_GOAT),
            (VK_PETANI, TK_PATH | TK_PLAZA) => Some(AN_CHICKEN),
            (VK_HUTAN, TK_GRASS) => Some(AN_CHICKEN),
            (VK_HUTAN, TK_PATH | TK_PLAZA) => Some(AN_CAT),
            (VK_GUNUNG, TK_GRASS | TK_FIELD) => Some(AN_GOAT),
            (VK_GUNUNG, TK_PATH | TK_PLAZA) => Some(AN_DOG),
            (VK_PASAR, TK_PATH | TK_PLAZA) => Some(AN_CAT),
            (VK_PASAR, TK_GRASS) => Some(AN_CHICKEN),
            (VK_KAMPUS, TK_PATH | TK_PLAZA) => Some(AN_CAT),
            (VK_KAMPUS, TK_GRASS) => Some(AN_DOG),
            _ => None,
        };
        if pick.is_some() { return pick; }
    }
    animal_at(tile, h)
}
// fauna per biome di luar desa: kambing savana/gunung, bebek/
// katak tepi air, ayam padang/bunga; hutan/puncak sepi hewan
// ternak (burung/kupu dari nature_fx). animal_at lama utuh.
pub(crate) fn animal_at_biome(tile: u8, h: u32, kind: Option<u8>,
                              biome: u8) -> Option<u8> {
    if kind.is_some() { return animal_at_kind(tile, h, kind); }
    match (biome, tile) {
        (BI_SAVANA | BI_GUNUNG | BI_PINUS, TK_GRASS)
            if h % 173 == 0 => Some(AN_GOAT),
        (BI_SUNGAI | BI_DANAU | BI_MANGROVE, TK_GRASS)
            if h % 197 == 0 => Some(AN_DUCK),
        (BI_SUNGAI | BI_DANAU, TK_WATER) if h % 131 == 0 =>
            Some(AN_FROG),
        (BI_BUNGA | BI_PADANG, TK_GRASS) if h % 229 == 0 =>
            Some(AN_CHICKEN),
        (BI_PESISIR, TK_GRASS) if h % 257 == 0 => Some(AN_DUCK),
        _ => animal_at(tile, h),
    }
}
pub(crate) fn wander_off(t: f32, h: u32, r: f32) -> (f32, f32) {
    let ph = (h % 628) as f32 / 100.0;
    let a = t * 0.21 + ph;
    let rr = r * (0.55 + 0.45 * (t * 0.13 + ph * 2.0).sin());
    (a.cos() * rr, a.sin() * rr)
}
fn animal(b: &mut B, kind: u8, x: f32, z: f32, t: f32, h: u32,
          flee: (f32, f32), fade: f32) {
    let (wx, wz) = wander_off(t, h, 1.6);
    let (x, z) = (x + wx + flee.0, z + wz + flee.1);
    // hadap mengikuti arah jalan sebenarnya (turunan wander /
    // arah kabur), bukan flip sinus acak
    let (nx, _) = wander_off(t + 0.15, h, 1.6);
    let dir = if flee.0.abs() > 0.05 { flee.0.signum() }
        else if (nx - wx).abs() > 0.01 { (nx - wx).signum() }
        else { 1.0 };
    // lebih besar + jelas (Codixel: siluet + kontras), menyusut
    // halus di tepi radius (fade), bayangan blob di tanah
    let sc = 1.28 * fade.max(0.05);
    let shw = match kind { AN_GOAT => 0.55, AN_DOG => 0.42,
                           _ => 0.34 } * sc;
    b.shadow_dir(x, z, shw, shw * 0.72, shw * 0.85, shw * 0.55, 0.70);
    let peck = ((t * 2.4 + h as f32).sin() > 0.55) as i32 as f32;
    let bob = (t * 6.0 + h as f32).sin().abs() * 0.03;
    let bx = |b: &mut B, dx: f32, y0: f32, dz: f32, w: f32,
              hh: f32, d: f32, cell: usize, tint: Color| {
        b.cube(x + (dx * dir - w / 2.0) * sc, y0 * sc,
               z + (dz - d / 2.0) * sc,
               x + (dx * dir + w / 2.0) * sc, (y0 + hh) * sc,
               z + (dz + d / 2.0) * sc, cell, tint);
    };
    let eye = |b: &mut B, dx: f32, y0: f32, dz: f32| {
        bx(b, dx, y0, dz, 0.07, 0.07, 0.03, TX_WALL_WHITE,
           Color::new(0.10, 0.08, 0.12, 1.0));
    };
    match kind {
        AN_CHICKEN => {
            bx(b, 0.0, 0.16 + bob, 0.0, 0.42, 0.34, 0.34,
               TX_FEATHER, WHITE);
            bx(b, 0.26, 0.42 - peck * 0.18, 0.0, 0.2, 0.2, 0.2,
               TX_FEATHER, WHITE);
            bx(b, 0.4, 0.46 - peck * 0.18, 0.0, 0.14, 0.08, 0.1,
               TX_FIELD_GOLD, Color::new(1.6, 1.1, 0.4, 1.0));
            bx(b, 0.26, 0.62 - peck * 0.18, 0.0, 0.16, 0.1, 0.12,
               TX_ROOF_RED, WHITE);
            bx(b, -0.26, 0.4, 0.0, 0.18, 0.26, 0.1,
               TX_FEATHER, shade(WHITE, 0.9));
            eye(b, 0.30, 0.52 - peck * 0.18, 0.11);
            eye(b, 0.30, 0.52 - peck * 0.18, -0.11);
            for lx in [-0.1f32, 0.12] { // kaki oranye melangkah
                bx(b, lx + (t * 6.0 + h as f32).sin() * 0.05,
                   0.0, 0.08, 0.05, 0.16, 0.05, TX_FIELD_GOLD,
                   Color::new(1.6, 1.0, 0.35, 1.0));
            }
        }
        AN_DUCK => {
            bx(b, 0.0, -0.05 + bob, 0.0, 0.5, 0.3, 0.36,
               TX_FEATHER, WHITE);
            bx(b, 0.3, 0.22, 0.0, 0.22, 0.24, 0.22,
               TX_GRASS_DARK, Color::new(0.7, 1.5, 0.8, 1.0));
            bx(b, 0.47, 0.28, 0.0, 0.16, 0.08, 0.16,
               TX_FIELD_GOLD, Color::new(1.6, 1.15, 0.4, 1.0));
            eye(b, 0.36, 0.38, 0.12);
            eye(b, 0.36, 0.38, -0.12);
            bx(b, -0.3, 0.18, 0.0, 0.16, 0.14, 0.2,
               TX_FEATHER, shade(WHITE, 0.92)); // ekor
        }
        AN_GOAT => {
            let graze = ((t * 0.5 + h as f32).sin() > 0.2) as i32
                as f32;
            bx(b, 0.0, 0.42, 0.0, 0.85, 0.5, 0.42, TX_FUR,
               Color::new(1.25, 1.05, 0.85, 1.0));
            bx(b, 0.55, 0.72 - graze * 0.42, 0.0, 0.3, 0.3, 0.26,
               TX_FUR, Color::new(1.35, 1.15, 0.9, 1.0));
            bx(b, 0.48, 1.02 - graze * 0.42, 0.14, 0.08, 0.3, 0.08,
               TX_STONE, WHITE);
            bx(b, 0.48, 1.02 - graze * 0.42, -0.14, 0.08, 0.3,
               0.08, TX_STONE, WHITE);
            eye(b, 0.62, 0.86 - graze * 0.42, 0.14);
            eye(b, 0.62, 0.86 - graze * 0.42, -0.14);
            bx(b, -0.5, 0.78, 0.0, 0.1, 0.3, 0.1, TX_FUR,
               shade(WHITE, 0.9)); // ekor kambing naik
            for (lx, lz) in [(-0.32, 0.14), (-0.32, -0.14),
                             (0.32, 0.14), (0.32, -0.14)] {
                bx(b, lx, 0.0, lz, 0.11, 0.42, 0.11, TX_FUR,
                   shade(WHITE, 0.85));
            }
        }
        AN_CAT | AN_DOG => {
            let dog = kind == AN_DOG;
            let (bw, bh, leg) = if dog { (0.62, 0.34, 0.3) }
                else { (0.5, 0.26, 0.2) };
            let tint = if dog { Color::new(1.3, 1.0, 0.7, 1.0) }
                else { Color::new(1.45, 1.1, 0.8, 1.0) };
            bx(b, 0.0, leg + bob, 0.0, bw, bh, 0.3, TX_FUR, tint);
            bx(b, bw / 2.0 + 0.1, leg + bh - 0.05, 0.0, 0.26, 0.26,
               0.26, TX_FUR, tint);
            bx(b, bw / 2.0 + 0.06, leg + bh + 0.2, 0.09, 0.09, 0.16,
               0.09, TX_FUR, shade(tint, 0.9));
            bx(b, bw / 2.0 + 0.06, leg + bh + 0.2, -0.09, 0.09,
               0.16, 0.09, TX_FUR, shade(tint, 0.9));
            // ekor naik melengkung (kucing) / kibas (anjing)
            let wag = (t * 5.0 + h as f32).sin() * 0.1;
            bx(b, -bw / 2.0 - 0.08, leg + bh, wag, 0.09,
               if dog { 0.3 } else { 0.42 }, 0.09, TX_FUR,
               shade(tint, 0.95));
            eye(b, bw / 2.0 + 0.2, leg + bh + 0.08, 0.14);
            eye(b, bw / 2.0 + 0.2, leg + bh + 0.08, -0.14);
            bx(b, bw / 2.0 + 0.24, leg + bh - 0.08, 0.0, 0.1,
               0.09, 0.12, TX_WALL_WHITE,
               Color::new(0.25, 0.16, 0.14, 1.0)); // hidung
            let step = (t * 7.0 + h as f32).sin() * 0.05;
            for (lx, lz) in [(-bw / 3.0, 0.1), (-bw / 3.0, -0.1),
                             (bw / 3.0, 0.1), (bw / 3.0, -0.1)] {
                bx(b, lx + if lz > 0.0 { step } else { -step },
                   0.0, lz, 0.09, leg, 0.09, TX_FUR,
                   shade(tint, 0.85));
            }
        }
        _ => { // katak tepi air: jongkok + lompat kecil
            let hop = ((t * 0.9 + h as f32).sin() > 0.86) as i32
                as f32;
            bx(b, 0.0, hop * 0.22, 0.0, 0.34, 0.2, 0.3,
               TX_GRASS_DARK, Color::new(0.8, 1.6, 0.8, 1.0));
            bx(b, 0.1, 0.2 + hop * 0.22, 0.1, 0.1, 0.1, 0.1,
               TX_WALL_WHITE, WHITE);
            bx(b, 0.1, 0.2 + hop * 0.22, -0.1, 0.1, 0.1, 0.1,
               TX_WALL_WHITE, WHITE);
        }
    }
}

// perahu tambat ambient: lambung+cadik membentang +-1,15 m dari
// pusat tile, jadi 3x3 tile di sekitarnya harus air semua;
// tanpa ini lambung menembus dermaga/pulau di tile sebelah
pub(crate) fn ambient_boat_clear(w: &PcgWorld, tx: i32, ty: i32)
    -> bool {
    (-1..=1).all(|dy| (-1..=1).all(|dx|
        w.tile(tx + dx, ty + dy) == TK_WATER))
}
fn nature_fx(b: &mut B, g: &Game, fr: &Frame, focus: Vec3) {
    let t = fr.time;
    let hour = clock_hour(g.world.clock);
    let night = night_factor(hour);
    let gust = wind_gust(t);
    // cuaca terhaluskan main.rs: angin efektif + porsi hujan
    // menggerakkan kanopi/rumput/ombak/cipratan di bawah
    let wi = g.settings.weather_i;
    let wind = weather_wind(wi, gust);
    let rain_amt = rain_amount(wi);
    // cap preset kualitas Fase 2 (Sedang = 420/64 lama)
    let preset = quality_preset(g.settings.quality);
    let env_cap = preset.env_cap;
    let mut n = 0usize; // partikel bersama vs env_cap
    // sub-cap sendiri, TIDAK makan n: cipratan SPLASH_CAP +
    // overlay kanopi CANOPY_OVERLAY_CAP; total pindai ini
    // terbatas env_cap + 140 + 180 (+animal_cap hewan di
    // atas, +overshoot per tile yang sudah ada di n)
    let mut n_splash = 0usize;
    let mut n_canopy = 0usize;
    let (fx, fz) = (focus.x as i32, focus.z as i32);
    // pre-cull tile efek/hewan di belakang kamera (perf +
    // cap tidak habis untuk yang tidak terlihat)
    let tile_vis = |tx: i32, ty: i32| entity_on_screen_fov(
        vec2((tx as f32 + 0.5) * T, (ty as f32 + 0.5) * T),
        vec2(focus.x * T, focus.z * T),
        g.player.cam_yaw_s, g.player.cam_pitch_eff,
        g.player.cam_dist_s, cam_view_w(fr.aspect),
        g.settings.cam_mode, cam_fovy_kick(g));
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
                if na >= preset.animal_cap { return; }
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
                        let a = t * 0.35 + h as f32;
                        let (x, z) = (tx as f32 + a.cos() * 4.0,
                                      ty as f32 + a.sin() * 4.0);
                        let flap = (t * 7.0 + h as f32).sin() * 0.16;
                        b.cube(x - 0.45, 4.6 + flap, z - 0.15,
                               x + 0.45, 4.7 + flap, z + 0.15,
                               TX_WALL_WHITE, WHITE);
                        n += 1;
                    }
                } else if n < env_cap
                    && (0..=4).contains(
                        &(crate::pcg::sea_coast_y(w.seed, tx) - ty))
                    && w.tile(tx, ty) == TK_GRASS && h % 61 == 0 {
                    let sc = (t * 0.8 + h as f32).sin() * 0.5;
                    let (x, z) = (tx as f32 + 0.5 + sc, ty as f32 + 0.5);
                    b.cube(x - 0.17, 0.02, z - 0.13, x + 0.17, 0.17,
                           z + 0.13, TX_WALL_WHITE,
                           Color::new(1.7, 0.62, 0.4, 1.0));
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
                        // ikan melompat: busur + cipratan cincin
                        if h % 89 == 0 {
                            let cyc = (t * 0.32
                                       + (h % 53) as f32 / 53.0).fract();
                            if cyc < 0.3 {
                                let k = cyc / 0.3;
                                cube_at(b, vec3(tx as f32 + 0.2 + k * 0.6,
                                                -0.1 + (k * 3.14).sin() * 0.55,
                                                ty as f32 + 0.5),
                                        0.16, TX_WATER,
                                        Color::new(1.3, 1.8, 2.2, 1.0));
                                n += 1;
                            }
                        }
                        // capung melayang di atas air
                        if h % 113 == 0 {
                            let ph = t * 1.3 + h as f32;
                            let (dx, dz) = (tx as f32 + 0.5 + ph.sin() * 1.4,
                                            ty as f32 + 0.5 + (ph * 0.7).cos() * 1.1);
                            cube_at(b, vec3(dx, 0.75 + (ph * 3.0).sin() * 0.12, dz),
                                    0.09, TX_GEM,
                                    Color::new(0.8, 1.9, 2.2, 1.0));
                            let flap = (t * 28.0).sin().abs() * 0.16;
                            b.quad([vec3(dx - 0.22, 0.82 + flap, dz),
                                    vec3(dx + 0.22, 0.82 + flap, dz),
                                    vec3(dx + 0.22, 0.82, dz + 0.1),
                                    vec3(dx - 0.22, 0.82, dz + 0.1)],
                                   TX_WALL_WHITE,
                                   Color::new(1.8, 2.0, 2.2, 0.55));
                            n += 2;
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
                                      Color::new(2.1, 1.3, 0.45,
                                                 0.18 + night * 0.68));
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
                                      Color::new(2.1, 1.35, 0.5,
                                          0.12 + night * 0.72));
                            n += 1;
                            if night > 0.08 {
                                flame_fx(b, lx + 0.07,
                                         2.55, lz + 0.07,
                                         0.55, t, h, night, wind,
                                         &mut n, env_cap);
                            }
                        }
                    }
                    TK_GRASS | TK_FIELD => {
                        // rumput goyang angin: rumpun animasi
                        // condong gust, menyibak saat pemain lewat
                        if h % 4 == 0 {
                            let sway = wind * 0.30
                                + (t * 2.6 + tx as f32 * 0.7
                                   + ty as f32).sin()
                                  * 0.07 * (0.5 + wind);
                            let (mut ox, mut oz) = (sway, 0.0);
                            let (dx, dz) = (tx as f32 + 0.5 - plx,
                                            ty as f32 + 0.5 - plz);
                            let d2p = dx * dx + dz * dz;
                            if d2p < 1.7 && d2p > 0.01 {
                                let d = d2p.sqrt();
                                ox += dx / d * (1.3 - d) * 0.45;
                                oz += dz / d * (1.3 - d) * 0.45;
                            }
                            b.cross(tx as f32 + 0.5 + ox, 0.0,
                                    ty as f32 + 0.5 + oz,
                                    0.85, 0.62, TX_TUFT,
                                    Color::new(1.05, 1.25, 0.85, 1.0));
                            n += 1;
                        }
                        // bunga mengangguk angin
                        if h % 13 == 0 {
                            let bob = (t * 3.1 + h as f32).sin() * 0.06
                                * (0.4 + wind);
                            b.cross(tx as f32 + 0.5 + bob, 0.0,
                                    ty as f32 + 0.5, 0.5, 0.55,
                                    TX_FLOWER, WHITE);
                            n += 1;
                        }
                        // kupu-kupu di atas rumput/bunga siang
                        if night < 0.3 && rain_amt < 0.25 && h % 67 == 0 {
                            let bs = (1.0 - rain_amt * 4.0).clamp(0.0, 1.0);
                            let ph = t * 0.9 + h as f32;
                            let (bx2, bz2) = (tx as f32 + 0.5 + ph.sin() * 1.8,
                                              ty as f32 + 0.5 + (ph * 0.8).cos() * 1.4);
                            let flap = (t * 16.0 + h as f32).sin().abs();
                            for side in [-1.0f32, 1.0] {
                                b.quad([vec3(bx2, 0.85, bz2),
                                        vec3(bx2 + side * 0.2 * bs, 0.85 + flap * 0.16 * bs, bz2 + 0.08 * bs),
                                        vec3(bx2 + side * 0.2 * bs, 0.85 + flap * 0.16 * bs, bz2 - 0.14 * bs),
                                        vec3(bx2, 0.85, bz2 - 0.06 * bs)],
                                       TX_BANNER,
                                       Color::new(1.9, 1.2, 1.7, 1.0));
                            }
                            n += 2;
                        }
                        // serbuk sari bercahaya siang / kunang berdenyut senja-malam
                        if h % 29 == 0 {
                            let ph = t * 0.7 + (h % 41) as f32;
                            let px = tx as f32 + 0.5 + ph.sin() * 0.85
                                + wind * 0.6;
                            let pz = ty as f32 + 0.5 + (ph * 0.6).cos() * 0.45;
                            let py = 0.65 + (ph * 1.7).cos().abs() * 0.95;
                            if night > 0.25 {
                                let glow = 0.55 + 0.45 * (ph * 3.2).sin().abs();
                                let sz = 0.15 + glow * 0.09;
                                b.cross(px, py - sz * 0.5, pz, sz, sz,
                                        TX_EMBER,
                                        Color::new(1.95 * glow, 2.25 * glow,
                                                   0.85, 0.78 + 0.2 * glow));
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
                      Color::new(2.0, 1.45, 0.7, night * 0.52));
        }
        if g.world.boat.aboard {
            let bp = g.world.boat.pos;
            glow_quad(b, bp.x / T, 0.10, bp.y / T, 4.2 * pulse,
                      Color::new(2.1, 1.5, 0.65, night * 0.58));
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
            }
            POI_MOSQUE => {
                // lentera halaman masjid malam
                if night > 0.15 {
                    for side in [-1.0f32, 1.0] {
                        flame_fx(b, px + side * 2.2, 1.7, py + 1.6,
                                 0.7, t, hash2(poi.tile.0, side as i32),
                                 night, wind, &mut n, env_cap);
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
            b.cube(px - 0.8, 0.0, py - 0.8, px + 0.8, 0.45, py + 0.8,
                   TX_STONE, WHITE);
            b.quad([vec3(px - 0.65, 0.47, py + 0.65),
                    vec3(px + 0.65, 0.47, py + 0.65),
                    vec3(px + 0.65, 0.47, py - 0.65),
                    vec3(px - 0.65, 0.47, py - 0.65)], TX_WATER,
                   Color::new(1.2, 1.7, 2.1, 1.0));
            for k in 0..6 {
                let cyc = (t * 0.85 + k as f32 / 6.0).fract();
                let a = k as f32 * 1.047;
                let r = cyc * 0.55;
                cube_at(b, vec3(px + a.cos() * r,
                                0.5 + (cyc * 3.14).sin() * 0.85,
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
    // burung melintas sesekali: formasi V gelap di langit
    // tanah (bayangan gerak di atas dunia, siklus 47 dtk)
    b.y_off = focus.y;
    let bcyc = (t % 47.0) / 47.0;
    if bcyc < 0.22 && n < env_cap {
        let bx = focus.x - 34.0 + bcyc / 0.22 * 68.0;
        let bz = focus.z - 16.0 + bcyc * 18.0;
        for k in 0..5 {
            let off = (k as f32 - 2.0).abs();
            let flap = (t * 9.0 + k as f32).sin() * 0.16;
            b.tri([vec3(bx - off * 1.1 - 0.45, 9.5 + flap, bz + off * 0.9),
                   vec3(bx - off * 1.1 + 0.45, 9.5 + flap, bz + off * 0.9),
                   vec3(bx - off * 1.1, 9.5 + flap, bz + off * 0.9 + 0.4)],
                  TX_WALL_WHITE, Color::new(0.16, 0.18, 0.26, 0.9));
            n += 1;
        }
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
fn boat3d(b: &mut B, boat: &Boat, time: f32, wi: f32,
          sail_alpha: f32) {
    let d = boat.dir.normalize_or_zero();
    let d = if d == Vec2::ZERO { vec2(0.0, 1.0) } else { d };
    let side = vec2(-d.y, d.x);
    let (cx, cz) = (boat.pos.x / T, boat.pos.y / T);
    let spd = boat.vel.length();
    // bob sinkron ombak laut: fase sama sea_crest (gelombang
    // 6 m menuju pantai), perahu naik saat crest lewat
    // badai: hanya amplitudo bob/miring yang menguat ikut
    // porsi hujan; frekuensi dasar tetap (1,13 = sinkron
    // sea_crest 0,18 siklus/dtk, miring 1,3)
    let storm_k = rain_amount(wi);
    let bob = (time * 1.13 - cz * 1.047).sin()
        * 0.06 * (1.0 + storm_k * 2.4);
    let tilt = (time * 1.3).sin()
        * 0.045 * (1.0 + storm_k * 2.0)
        + (boat.vel.x * side.x + boat.vel.y * side.y) / 1100.0;
    let pitch = (spd / 160.0).min(1.0) * 0.10; // haluan naik melaju
    let at = |along: f32, sd: f32, y: f32| vec3(
        cx + d.x * along + side.x * sd,
        y + bob + tilt * sd + pitch * along,
        cz + d.y * along + side.y * sd);
    let white = Color::new(1.25, 1.22, 1.16, 1.0);
    let wood = Color::new(1.30, 0.95, 0.62, 1.0);
    let wood_d = Color::new(0.95, 0.66, 0.42, 1.0);
    let red = Color::new(1.85, 0.55, 0.42, 1.0);
    // lambung 13 segmen: sheer naik di ujung (haluan tertinggi),
    // lebar + kedalaman menyempit ke ujung, tekstur plank teal
    for i in -6i32..=6 {
        let f = i as f32 / 6.0; // -1 buritan .. 1 haluan
        let along = f * 1.85;
        let hw = 0.60 * (1.0 - f * f * 0.78).max(0.16);
        let sheer = 0.34 + 0.30 * f.abs().powf(2.6)
            + if f > 0.8 { (f - 0.8) * 0.9 } else { 0.0 };
        let keel = -0.34 + 0.30 * f * f;
        let c = at(along, 0.0, 0.0);
        obox(b, c, side, d, hw, 0.17, keel + bob + pitch * along,
             sheer + bob + pitch * along, TX_BOAT_HULL, white);
        // lis bibir krem mengikuti sheer
        obox(b, c, side, d, hw + 0.045, 0.17,
             sheer + bob + pitch * along,
             sheer + 0.09 + bob + pitch * along,
             TX_WALL_WHITE, Color::new(1.5, 1.42, 1.24, 1.0));
    }
    // ujung haluan emas + papan nama buritan beraksen
    cube_at(b, at(1.98, 0.0, 0.78), 0.20, TX_GOLDTRIM,
            Color::new(2.2, 1.8, 0.7, 1.0));
    let nb = at(-1.86, 0.0, 0.62);
    obox(b, nb, side, d, 0.42, 0.07, 0.44 + bob, 0.80 + bob,
         TX_BOAT_HULL, Color::new(0.75, 1.05, 1.0, 1.0));
    for k in -1..=1 {
        cube_at(b, at(-1.92, k as f32 * 0.24, 0.62), 0.13,
                TX_GOLDTRIM, Color::new(2.0, 1.7, 0.7, 1.0));
    }
    // geladak plank + dua bangku + lantai tengah
    let deck = at(0.0, 0.0, 0.0);
    obox(b, deck, side, d, 0.46, 1.45, 0.10 + bob, 0.22 + bob,
         TX_WOOD, Color::new(1.6, 1.18, 0.78, 1.0));
    for off in [-0.85f32, 0.95] {
        let c = at(off, 0.0, 0.0);
        obox(b, c, side, d, 0.50, 0.17, 0.22 + bob, 0.40 + bob,
             TX_WALL_PLANK, wood);
    }
    // cadik ganda: pelampung bambu beruas runcing + palang
    // melengkung + ikatan merah di kedua ujung palang
    for sgn in [-1.0f32, 1.0] {
        for i in -2i32..=2 {
            let f = i as f32 / 2.0;
            let c = at(f * 1.15, sgn * 1.18, 0.0);
            let r = 0.13 * (1.0 - f.abs() * 0.45);
            obox(b, c, side, d, r, 0.34,
                 -0.20 + bob + tilt * sgn * 1.18,
                 -0.20 + r * 2.0 + bob + tilt * sgn * 1.18,
                 TX_BAMBOO, Color::new(1.55, 1.35, 0.85, 1.0));
        }
        for off in [-0.85f32, 0.85] {
            let p0 = at(off, sgn * 0.42, 0.42);
            let pm = at(off, sgn * 0.82, 0.30);
            let p1 = at(off, sgn * 1.18, -0.02);
            beam_cubes(b, p0, pm, 0.10, TX_WOOD, wood);
            beam_cubes(b, pm, p1, 0.10, TX_WOOD, wood_d);
            cube_at(b, p1, 0.17, TX_AWNING, red); // ikatan
            cube_at(b, p0, 0.15, TX_AWNING, red);
        }
    }
    // tiang miring ke buritan + yard lateen diagonal
    let mast_base = at(0.42, 0.0, 0.22);
    let mast_top = at(0.02, 0.0, BOAT_MAST_TOP);
    beam_cubes(b, mast_base, mast_top, 0.13, TX_WOOD, wood_d);
    let yard_lo = at(1.55, 0.0, 0.95);   // ujung yard haluan rendah
    let yard_hi = at(-0.55, 0.0, BOAT_YARD_TOP);  // puncak yard buritan
    beam_cubes(b, yard_lo, yard_hi, 0.10, TX_WOOD, wood);
    // layar lateen: baris kain asimetris, belly ke samping,
    // tekstur jahitan/pita/tambalan dari TX_SAIL; alpha
    // oklusi aboard (boat_sail_alpha) hanya kain ini
    b.alpha_mul = sail_alpha;
    for row in 0..11 {
        let t = row as f32 / 10.0; // 0 bawah .. 1 atas
        let y = BOAT_SAIL_BOT + t * 2.28;
        // tepi buritan miring, tepi haluan melengkung (leech)
        let back = -1.28 + t * 0.85;
        let front = 1.42 - t.powf(0.72) * 1.95
            + (t * std::f32::consts::PI).sin() * 0.22;
        let len = (front - back).max(0.12);
        let belly = (t * std::f32::consts::PI).sin() * 0.16;
        let c = at((back + front) / 2.0, belly, 0.0);
        obox(b, c, side, d, 0.035, len / 2.0, y + bob,
             y + 0.21 + bob, TX_SAIL, white);
    }
    b.alpha_mul = 1.0;
    // bendera segitiga merah di puncak yard (berkibar)
    let wav = (time * 6.0).sin() // frekuensi dasar; badai amplitudo saja
        * 0.08 * (1.0 + storm_k);
    for i in 0..3 {
        cube_at(b, at(-0.55 - i as f32 * 0.17, wav * i as f32,
                      3.34 - i as f32 * 0.045),
                0.20 - i as f32 * 0.045, TX_AWNING, red);
    }
    // tali forestay haluan
    beam_cubes(b, mast_top, at(1.85, 0.0, 0.72), 0.045,
               TX_WOOD, Color::new(0.35, 0.32, 0.38, 1.0));
    // lentera haluan: tiang + sangkar + pijar emas + atap merah
    beam_cubes(b, at(1.62, 0.0, 0.45), at(1.62, 0.0, 1.05),
               0.08, TX_WOOD, wood_d);
    cube_at(b, at(1.62, 0.0, 1.18), 0.34, TX_GOLDTRIM,
            Color::new(2.4, 1.95, 0.75, 1.0));
    let cap = at(1.62, 0.0, 0.0);
    obox(b, cap, side, d, 0.26, 0.26, 1.36 + bob, 1.46 + bob,
         TX_ROOF_RED, red);
    // keranjang ikan + ikan perak + gulungan tali + dayung
    let basket = at(-1.25, 0.18, 0.0);
    obox(b, basket, side, d, 0.30, 0.30, 0.22 + bob, 0.52 + bob,
         TX_STRAW, Color::new(1.55, 1.25, 0.8, 1.0));
    cube_at(b, at(-1.30, 0.10, 0.58), 0.22, TX_BLADE,
            Color::new(1.7, 1.9, 2.1, 1.0));
    cube_at(b, at(-1.16, 0.28, 0.58), 0.18, TX_BLADE,
            Color::new(1.5, 1.75, 2.0, 1.0));
    for k in 0..8 {
        let a = k as f32 / 8.0 * std::f32::consts::TAU;
        cube_at(b, at(1.18 + a.cos() * 0.20, -0.28 + a.sin() * 0.20,
                      0.34), 0.11, TX_BAMBOO,
                Color::new(1.5, 1.3, 0.85, 1.0));
    }
    beam_cubes(b, at(0.55, -0.52, 0.42), at(1.25, -0.78, 0.05),
               0.09, TX_WOOD, wood);
    let blade = at(1.38, -0.82, 0.0);
    obox(b, blade, side, d, 0.16, 0.30, -0.10 + bob, 0.10 + bob,
         TX_WALL_PLANK, wood);
    // busa haluan + jejak V buritan saat melaju
    if spd > 30.0 {
        for sgn in [-1.0f32, 1.0] {
            cube_at(b, at(1.95, sgn * 0.34, -0.02), 0.30,
                    TX_WALL_WHITE, Color::new(1.9, 2.0, 2.1, 0.92));
        }
        let n = ((spd / 26.0) as i32).clamp(2, 7);
        for i in 1..=n {
            for sgn in [-1.0f32, 1.0] {
                let back = i as f32 * 0.58;
                cube_at(b, vec3(
                    cx - d.x * (2.0 + back)
                        + side.x * sgn * (0.38 + back * 0.40),
                    0.05,
                    cz - d.y * (2.0 + back)
                        + side.y * sgn * (0.38 + back * 0.40)),
                    0.34 - i as f32 * 0.028, TX_WALL_WHITE,
                    Color::new(1.9, 2.0, 2.1, 0.9));
            }
        }
    }
}
// cincin + partikel ECS (skill/switch/heal/parry/petir):
// streak silang berujung runcing, kilau bintang TX_EMBER, kepulan asap TX_SMOKE,
// serta gradasi suhu warna agar efek AAA HD-2D tetap tajam dan ringan di GPU.
fn draw_fx_rings_particles(bt: &mut B, w: &World) {
    let rings: Vec<(Vec2, f32, f32, Color)> =
        join3(&w.age, &w.pos, &w.tint)
            .map(|(_, a, p, t)| (p.0, a.t, a.radius, t.color))
            .collect();
    for (pos, age, radius, tint) in &rings {
        bt.y_off = ground_y(*pos);
        let f = (age / 0.38).clamp(0.0, 1.0);
        let rad = ring_radius(*age, *radius) / T;
        let thick = 0.11 * (1.0 - f).powi(2) + 0.025;
        let col = Color::new(tint.r * 2.05, tint.g * 2.05,
                             tint.b * 2.05, 1.0);
        ring_cubes(bt, *pos, 0.22, rad, thick, TX_WALL_WHITE, col);
        ring_cubes(bt, *pos, 0.34, rad * 0.74, (thick * 0.65).max(0.02),
                   TX_BLADE, Color::new(2.25, 2.15, 1.85, 0.92));
        let (cx, cz) = (pos.x / T, pos.y / T);
        let gs = (0.34 * (1.0 - f * 0.65)).max(0.10);
        for k in 0..4 {
            let a = f * 1.4 + k as f32 * std::f32::consts::FRAC_PI_2;
            bt.cross(cx + a.cos() * rad, 0.24 - gs * 0.5, cz + a.sin() * rad,
                     gs, gs, TX_EMBER, col);
        }
    }
    let parts: Vec<(Vec2, Vec2, f32, Tint)> = w.life.iter()
        .filter(|(e, _)| w.tint.contains(*e))
        .map(|(e, l)| (w.pos_of(e), w.vel.get_or_default(e).0,
                       l.0, w.tint.get_or_default(e)))
        .collect();
    for (pos, vel, life, tint) in parts {
        let is_bolt = tint.fx == FX_BOLT;
        let is_fx = is_bolt || tint.fx == FX_METEOR;
        bt.y_off = ground_y(if is_fx { tint.anchor } else { pos });
        let (x, z, y) = fx_particle_xyz(tint.fx, pos, tint.anchor, vel, T);
        let fade = if tint.fx == FX_METEOR { meteor_fade(y) } else { 1.0 };
        let head = vec3(x, y, z);
        let col = particle_heat_color(tint.color, life, tint.fx);
        let hdr = Color::new(col.r * fade, col.g * fade, col.b * fade,
                             (col.a * fade).clamp(0.48, 1.0));
        let slen = particle_streak_len(vel, life, tint.fx);
        let v3 = vec3(vel.x, -(vel.y * 0.25), vel.y).normalize_or_zero();
        let lscale = (life / 0.35).clamp(0.35, 1.0);
        match tint.fx {
            FX_SPARK | FX_IMPACT => {
                let tail = head - v3 * slen.max(0.18);
                let hw = if tint.fx == FX_IMPACT { 0.055 } else { 0.038 };
                streak_beam(bt, tail, head + v3 * 0.06, hw * 0.28, hw * lscale,
                            TX_BLADE, hdr);
                let gs = (if tint.fx == FX_IMPACT { 0.30 } else { 0.22 }) * lscale;
                bt.cross(x, y - gs * 0.5, z, gs, gs, TX_EMBER,
                         Color::new(hdr.r * 1.15, hdr.g * 1.15, hdr.b * 1.05, hdr.a));
                if tint.fx == FX_IMPACT && life > 0.12 {
                    let s = gs * 1.25;
                    bt.quad([vec3(x - s, y, z), vec3(x, y + s * 0.55, z),
                             vec3(x + s, y, z), vec3(x, y - s * 0.55, z)],
                            TX_BLADE, Color::new(2.35, 2.25, 1.85, 0.95));
                }
            }
            FX_TRAIL => {
                let back = v3 * slen.max(0.24);
                streak_beam(bt, head - back, head, 0.025, 0.085 * lscale,
                            TX_BLADE, hdr);
                streak_beam(bt, head - back * 1.85, head - back * 0.85,
                            0.015, 0.048 * lscale, TX_BLADE,
                            Color::new(hdr.r * 0.8, hdr.g * 0.8, hdr.b * 0.85, 0.65));
                let gs = 0.20 * lscale;
                bt.cross(x, y - gs * 0.5, z, gs, gs, TX_EMBER, hdr);
            }
            FX_GATHER => {
                let tail = head - v3 * 0.28;
                streak_beam(bt, tail, head, 0.016, 0.036, TX_BLADE, hdr);
                bt.cross(x, y - 0.09, z, 0.18, 0.18, TX_EMBER, hdr);
            }
            FX_LEAF_DUST => {
                let grow = (1.35 - lscale * 0.55) * fade;
                let ws = 0.28 * grow;
                bt.cross(x, y - ws * 0.4, z, ws, ws * 0.85, TX_SMOKE,
                         Color::new(tint.color.r * 1.25, tint.color.g * 1.25,
                                    tint.color.b * 1.25, 0.62 * fade));
                bt.cross(x + 0.10, y - 0.06, z - 0.06, 0.22, 0.22,
                         TX_LEAF, hdr);
            }
            FX_BOLT => {
                let seg_top = vec3(x, y + 0.45, z);
                streak_beam(bt, head, seg_top, 0.09, 0.055, TX_BLADE,
                            Color::new(1.75, 2.15, 2.60, 1.0));
                if (y * 2.0) as i32 % 3 == 0 {
                    let sgn = if (y * 2.0) as i32 % 2 == 0 { 1.0 } else { -1.0 };
                    let elbow = vec3(x + sgn * 0.34, y - 0.20, z);
                    let tip = vec3(x + sgn * 0.64, y - 0.44, z);
                    streak_beam(bt, head, elbow, 0.05, 0.03, TX_BLADE,
                                Color::new(1.6, 2.0, 2.45, 0.95));
                    streak_beam(bt, elbow, tip, 0.03, 0.012, TX_BLADE,
                                Color::new(1.35, 1.75, 2.3, 0.9));
                    bt.cross(tip.x, tip.y - 0.10, tip.z, 0.20, 0.20,
                             TX_EMBER, Color::new(1.9, 2.25, 2.55, 0.95));
                }
            }
            FX_METEOR => {
                cube_at(bt, head, 0.20 * fade, TX_ROCK,
                        Color::new(0.95 * fade, 0.55 * fade, 0.40 * fade, 1.0));
                let fs = 0.65 * fade;
                bt.cross(x, y - fs * 0.4, z, fs, fs * 1.2, TX_FLAME, hdr);
                bt.cross(x, y + 0.35 * fade, z, 0.52 * fade, 0.52 * fade,
                         TX_SMOKE, Color::new(1.1, 0.85, 0.75, 0.75 * fade));
                bt.cross(x + 0.14, y + 0.58 * fade, z, 0.26 * fade, 0.26 * fade,
                         TX_EMBER, Color::new(2.4, 1.85, 0.95, 0.9 * fade));
            }
            _ => {
                let ms = (0.18 + life.clamp(0.0, 0.5) * 0.22) * lscale;
                bt.cross(x, y - ms * 0.5, z, ms, ms, TX_EMBER, hdr);
            }
        }
    }
    bt.y_off = 0.0;
}

// preview kipas mage disembunyikan di balik dialog/overlay/
// judul: cast ditolak pause lembut di keadaan itu
fn mage_preview_hidden(g: &Game) -> bool {
    g.progress.state != State::Play || g.settings.map_open
        || g.settings.shop_open || g.settings.social_open.is_some()
        || g.settings.sound_open || g.settings.settings_open
        || g.settings.bag_open || g.settings.help_open
}
struct WorldCam {
    focus_u: Vec2,
    focus: Vec3,
    focus_h: f32,
    cam_yaw: f32,
    cam_pitch_eff: f32,
    cam_pos: Vec3,
    cam_target: Vec3,
    wi: f32,
    fog_far: f32,
    cr: i32,
    mat: Option<Material>,
}

pub(crate) fn draw_world_3d(g: &mut Game, fr: &Frame) {
    let wc = draw_world_sky(g, fr);
    let mut bt = std::mem::replace(&mut g.settings.render3d.scratch_bt, B::new());
    bt.clear();
    bt = draw_world_chunks(g, fr, &wc, bt);
    bt = draw_world_entities(g, fr, &wc, bt);
    draw_world_combat_vfx(g, fr, &wc, bt);
    draw_world_overlays(g, fr, &wc);
}

fn draw_world_sky(g: &mut Game, fr: &Frame) -> WorldCam {
    let leader = g.player.leader;
    let cam_mode = cam_mode_clamp(g.settings.cam_mode);
    let tps = cam_is_tps(cam_mode);
    // TPS fokus = pemimpin persis (aboard: digeser buritan
    // boat_focus_u); Orbit Lama fokus terhalus + look-ahead
    let focus_u = if tps {
        boat_focus_u(g.world.boat.aboard,
                     g.player.hero_pos[leader],
                     g.world.boat.pos, g.world.boat.dir,
                     cam_mode)
    } else { g.player.cam + vec2(fr.view_w, VIEW_H) / 2.0 };
    // fokus mengikuti elevasi tanah (terhalus eksponensial:
    // naik lereng kamera ikut naik, tidak melompat per tile)
    // target elevasi dari tanah pemimpin bilinear (bukan
    // tile fokus terkuantisasi yang tertinggal lalu melompat)
    let target_y = ground_y_smooth(g.player.hero_pos[leader]);
    g.settings.render3d.cam_y = cam_y_step(
        g.settings.render3d.cam_y, target_y, fr.raw_dt);
    let focus = vec3((focus_u.x / T).clamp(-WORLD_HALF as f32, WORLD_HALF as f32),
                     g.settings.render3d.cam_y,
                     (focus_u.y / T).clamp(-WORLD_HALF as f32, WORLD_HALF as f32));
    let shake = g.combat.trauma * g.combat.trauma
        * CAM_SHAKE_MAX;
    let shx = shake * (fr.time * 47.0).sin();
    let shy = shake * (fr.time * 53.0).cos();
    // TPS soulslike: pivot dada 1,5 m + bahu 0,45 m, pull-in
    // min 0,55 m tanpa lift top-down. Orbit Lama: persis lama
    // (fokus +0,7, lantai 9 m, blocked pitch + lift).
    let (cam_yaw, cam_pitch, cam_desired) = cam_effective_mode(
        g.player.cam_yaw_s, g.player.cam_pitch_s, false,
        cam_mode);
    // lock-on: jarak framing adaptif (boss lebih lebar),
    // pull-in penghalang tetap memotong sesudahnya
    let cam_desired = if tps {
        g.combat.lock_pos.map_or(cam_desired, |lp| {
            lock_framing(g.player.hero_pos[leader], lp,
                         g.combat.lock_boss).2
        })
    } else { cam_desired };
    let focus_h = cam_focus_h(cam_mode, false);
    let pivot_full = focus + vec3(0.0, focus_h, 0.0)
        + cam_shoulder_vec(cam_yaw, cam_mode,
                           cam_desired, cam_desired);
    // sinar pull-in dari asal jalur kamera sungguhan: TPS
    // pivot bahu, Orbit focus tanah (bukan tatap +0,7)
    let ray_origin = if tps { pivot_full } else { focus };
    let cam_want = cam_pull_in(cam_desired,
        cam_min_dist(cam_mode, false),
        with_world(|w| cam_first_hit_outdoor(w, ray_origin,
            cam_yaw, cam_pitch, cam_desired, &g.world.shops,
            &g.world.pois,
            boat_cam_obstacle(g.world.boat.aboard,
                g.world.boat.pos, g.world.boat.dir))));
    g.player.cam_dist_s = cam_dist_step(g.player.cam_dist_s,
        cam_want, fr.raw_dt)
        .clamp(cam_min_dist(cam_mode, false), cam_desired);
    let cam_pitch_eff = if tps { cam_pitch }
        else { cam_blocked_pitch(cam_pitch,
                                 g.player.cam_dist_s) };
    g.player.cam_pitch_eff = cam_pitch_eff;
    // pivot tatap ikut menyusut bahunya saat pull-in
    let cam_target = focus + vec3(0.0, focus_h, 0.0)
        + cam_shoulder_vec(cam_yaw, cam_mode,
                           g.player.cam_dist_s, cam_desired);
    let cam_pos0 = cam_target
        + cam_offset(cam_yaw, cam_pitch_eff,
                     g.player.cam_dist_s)
        + vec3(cam_yaw.cos() * shx, shy, -cam_yaw.sin() * shx)
        - if tps { Vec3::ZERO } else { vec3(0.0, 0.7, 0.0) };
    // TPS pitch -20 tidak boleh menembus tanah di belakang
    let cam_pos0 = if tps {
        vec3(cam_pos0.x, cam_pos0.y.max(focus.y + 0.35),
             cam_pos0.z)
    } else { cam_pos0 };
    // lantai jarak Orbit bisa mendaratkan kamera di dalam
    // pohon/tebing/bangunan: angkat di atas puncaknya. TPS
    // tidak lift (ayunan top-down): segmen di bawah memotong
    // jarak ke sebelum penghalang (lantai 0,55 m). Sampel
    // sinar mulai 0,2 m: penghalang sedekat 0,9 m tertangkap.
    // shortcut: aproksimasi tile sampel 0,4 m, bukan raycast
    // mesh persis; naikkan ke raycast mesh bila clip terasa
    // di HP.
    let cam_pos = if tps { cam_pos0 } else { with_world(|w| {
        let side = vec2(cam_yaw.cos(), -cam_yaw.sin());
        let c = vec2(cam_pos0.x, cam_pos0.z);
        let (buildings, gates, interest, market, lighthouse) =
            cam_ray_lists(w, &g.world.shops, &g.world.pois,
                          c - side * 1.2, c + side * 1.2);
        let boat = boat_cam_obstacle(g.world.boat.aboard,
            g.world.boat.pos, g.world.boat.dir);
        let mut cache: Vec<(i32, i32, f32, f32)> = Vec::new();
        let (mut top, mut band) = (0.0f32, None);
        for off in [0.0f32, 0.6, -0.6, 1.2, -1.2] {
            let q = c + side * off;
            let (t, bd) = cam_obstacle_lists(w, &buildings,
                &gates, &interest, &market, lighthouse, boat,
                &g.world.shops, q.x, q.y, &mut cache);
            top = top.max(t);
            if let Some((lo, hi)) = bd {
                band = band_merge(band, lo, hi);
            }
        }
        outdoor_cam_lift(cam_pos0, top, band)
    }) };
    let ly = &mut g.settings.render3d.cam_lift_y;
    *ly = cam_lift_step(*ly, cam_pos.y, fr.raw_dt);
    // cap lift hanya di atas posisi dasar (pitch user tinggi
    // tidak dipotong): lift maks fokus+14, dasar bebas
    let mut cam_pos = if tps { cam_pos } else { vec3(cam_pos.x,
        cam_pos0.y.max((*ly).max(cam_pos.y).min(focus.y + 14.0)),
        cam_pos.z) };
    // segmen pivot->kamera masih tertutup penghalang dekat:
    // Orbit angkat melewati puncak; TPS potong jarak ke
    // sebelum penghalang (min 0,55 m, di atas near 0,5)
    let seg = cam_pos - ray_origin;
    let seg_len = seg.length();
    if seg_len > 0.6 {
        let hit = with_world(|w| cam_first_hit_outdoor(w,
            ray_origin, cam_yaw, (seg.y / seg_len).asin(),
            seg_len, &g.world.shops, &g.world.pois,
            boat_cam_obstacle(g.world.boat.aboard,
                g.world.boat.pos, g.world.boat.dir)));
        if let Some(h) = hit {
            if h < seg_len - CAM_RAY_MARGIN {
                if tps {
                    let d = (h - CAM_RAY_MARGIN)
                        .clamp(0.55, seg_len);
                    cam_pos = ray_origin + seg * (d / seg_len);
                    cam_pos.y = cam_pos.y.max(focus.y + 0.35);
                } else {
                    let hp = focus + seg * (h / seg_len);
                    let top = with_world(|w| {
                        let mut cache = Vec::new();
                        cam_obstacle_top(w, &g.world.shops,
                            &g.world.pois,
                            boat_cam_obstacle(
                                g.world.boat.aboard,
                                g.world.boat.pos,
                                g.world.boat.dir),
                            hp.x, hp.z, &mut cache).0
                    });
                    let t = (h / seg_len).max(0.05);
                    let need = focus.y
                        + (top + 0.5 - focus.y) / t;
                    cam_pos.y = cam_pos.y
                        .max(need.min(focus.y + 20.0));
                }
            }
        }
    }
    let hour = clock_hour(g.world.clock);
    let nf = night_factor(hour);
    let wi = g.settings.weather_i;
    let bands = sky_palette_bands(hour, wi);
    let sky = bands[5];
    clear_background(bands[0]);
    let (sw, sh) = (screen_width(), screen_height());
    let aspect = fr.aspect;
    let fov_k = cam_fovy_kick(g);
    let sky_h = sh * 0.70;
    let band_h = sky_h / 6.0;
    for k in 0..6 {
        let y0 = k as f32 * band_h;
        draw_rectangle(0.0, y0, sw, band_h + 1.0, bands[k]);
        if k < 5 {
            let mid = Color::new(
                (bands[k].r + bands[k + 1].r) * 0.5,
                (bands[k].g + bands[k + 1].g) * 0.5,
                (bands[k].b + bands[k + 1].b) * 0.5, 1.0);
            draw_rectangle(0.0, y0 + band_h - 1.5, sw, 3.0, mid);
        }
    }
    // Matahari + korona lembut di langit siang/fajar/senja
    if (5.0..=19.2).contains(&hour) && wi < 0.85 {
        let sp = ((hour - 5.0) / 14.2).clamp(0.0, 1.0);
        let bearing = std::f32::consts::FRAC_PI_2 - sp * std::f32::consts::PI;
        if let Some(sx) = sky_screen_x_fov(bearing, cam_yaw, sw, aspect, fov_k) {
            let sy = sh * (0.36 - (sp * std::f32::consts::PI).sin() * 0.24);
            let sr = (sh * 0.032).max(10.0);
            let vis = (1.0 - wi).clamp(0.15, 1.0);
            draw_circle(sx, sy, sr * 1.9, Color::new(0.96, 0.86, 0.62, 0.22 * vis));
            draw_circle(sx, sy, sr, Color::new(0.99, 0.96, 0.82, 0.92 * vis));
        }
    }
    // Bintang & bulan sabit malam
    let nf_sky = nf * (1.0 - wi.clamp(0.0, 1.0) * 0.9);
    if nf_sky > 0.03 {
        for i in 0..480u32 {
            let h = hash2(i as i32 * 37, i as i32 * 91);
            if (h % 100) as f32 / 100.0 > nf_sky { continue; }
            let bearing = (h % 6283) as f32 / 1000.0;
            let Some(x) = sky_screen_x_fov(bearing, cam_yaw, sw, aspect, fov_k) else { continue };
            let y = ((h >> 10) % 499) as f32 / 499.0 * sh * 0.42;
            let tw = 0.55 + 0.45 * (fr.time * 1.7 + i as f32).sin();
            let sz = if h % 11 == 0 { 3.0 } else { 2.0 };
            draw_rectangle(x, y, sz, sz,
                Color::new(0.90, 0.92, 0.98, nf_sky * tw * 0.9));
        }
        let mp = if hour >= 19.5 { (hour - 19.5) / 9.0 }
                 else { (hour + 4.5) / 9.0 };
        let bearing = std::f32::consts::FRAC_PI_2
            - mp.clamp(0.0, 1.0) * std::f32::consts::PI;
        if let Some(mx) = sky_screen_x_fov(bearing, cam_yaw, sw, aspect, fov_k) {
            let my = sh * (0.20 - (mp * std::f32::consts::PI).sin() * 0.09);
            let mr = (sh * 0.045).max(14.0);
            draw_circle(mx, my, mr * 1.45, Color::new(0.24, 0.34, 0.56, nf_sky * 0.30));
            draw_circle(mx, my, mr, Color::new(0.91, 0.92, 0.85, nf_sky));
            draw_circle(mx + mr * 0.42, my - mr * 0.30, mr * 0.88,
                        Color::new(bands[1].r, bands[1].g, bands[1].b, nf_sky));
        }
    }
    // 2 lapis awan pixel Codixel berarak dunia (terang atas, datar dingin bawah)
    let c_lit = Color::new(
        (bands[4].r * 0.45 + 0.52) * (1.0 - nf * 0.58) * (1.0 - wi * 0.35),
        (bands[4].g * 0.45 + 0.50) * (1.0 - nf * 0.54) * (1.0 - wi * 0.32),
        (bands[4].b * 0.45 + 0.48) * (1.0 - nf * 0.44) * (1.0 - wi * 0.25),
        0.82);
    let c_shd = Color::new(c_lit.r * 0.66, c_lit.g * 0.70, c_lit.b * 0.82, 0.82);
    for layer in 0..2 {
        let n_clouds = if layer == 0 { 10 } else { 8 };
        let base_y = if layer == 0 { sh * 0.16 } else { sh * 0.27 };
        let speed = if layer == 0 { 0.006 } else { 0.011 };
        for i in 0..n_clouds {
            let hc = hash2(i * 53 + layer * 17, 101 + layer * 31);
            let bearing = ((hc % 6283) as f32 / 1000.0 + fr.time * speed)
                .rem_euclid(std::f32::consts::TAU);
            let Some(cx) = sky_screen_x_fov(bearing, cam_yaw, sw, aspect, fov_k) else { continue };
            let cw = ((34 + (hc % 28)) as f32 * (sh / 480.0).max(0.75)).round();
            let ch = ((10 + ((hc >> 6) % 8)) as f32 * (sh / 480.0).max(0.75)).round();
            let cy = base_y + ((hc >> 10) % 26) as f32;
            draw_rectangle(cx - cw * 0.5, cy, cw, ch, c_shd);
            draw_rectangle(cx - cw * 0.36, cy - ch * 0.55, cw * 0.72, ch * 0.65, c_lit);
            draw_rectangle(cx - cw * 0.22, cy - ch * 0.85, cw * 0.42, ch * 0.42, c_lit);
        }
    }
    set_camera(&Camera3D {
        position: cam_pos,
        target: cam_target,
        up: vec3(0.0, 1.0, 0.0),
        fovy: cam_fovy_kick(g).to_radians(),
        z_near: CAM_Z_NEAR,
        z_far: 160.0,
        ..Default::default()
    });
    let mat = g.settings.render3d.material();
    // fog_far NYATA frame ini untuk shader + cull chunk yang
    // sama: malam (nf) + badai (wi) memendekkan fog; material
    // gagal compile = tanpa fog, cull hanya sampai z_far 160
    // (chunk jauh tetap tergambar, bukan hilang kena cull fog
    // yang tidak ada)
    // preset kualitas Fase 2: fog + radius chunk dari preset
    // (Sedang = FOG_NEAR/FOG_FAR lama persis)
    let preset = quality_preset(g.settings.quality);
    let torch = g.progress.tool_equipped == 3;
    let (fog_near, fog_far) = if mat.is_some() {
        night_fog_range(preset.fog_near, preset.fog_far, nf, wi, torch)
    } else { (preset.fog_near, 160.0) };
    if let Some(m) = &mat {
        m.set_uniform("cam_pos", [cam_pos.x, cam_pos.y, cam_pos.z]);
        m.set_uniform("fog_color", [sky.r, sky.g, sky.b]);
        // fog malam lebih pendek: jarak jauh tenggelam gelap,
        // pop chunk tepi ikut tertutup fog
        m.set_uniform("fog_range", [fog_near, fog_far]);
        // Rig cahaya adaptasi Bevy: DirectionalLight
        // matahari/bulan + CSM preset, AmbientLight
        // hemisphere, PointLight obor pemimpin + lentera
        // pendamping, SpotLight sorot obor ke arah hadap.
        let sun = sun_light(hour, wi);
        m.set_uniform("shadow_center",
                      [focus.x, focus.y, focus.z]);
        m.set_uniform("time", [fr.time, nf]);
        m.set_uniform("shadow_params",
                      [sun.shadow_strength, preset.shadow_radius,
                       preset.shadow_res as f32,
                       preset.shadow_pcf as f32]);
        m.set_uniform("cascade_params",
                      [preset.shadow_cascades as f32,
                       CASCADE_OVERLAP, SHADOW_DEPTH_BIAS,
                       SHADOW_NORMAL_BIAS]);
        let leader = g.player.leader;
        let hp = g.player.hero_pos[leader];
        let hd = g.player.hero_dir[leader];
        let flick = 0.92 + 0.08 * (fr.time * 11.0).sin();
        let torch_k = if torch {
            (0.30 + nf * 0.95) * flick } else { 0.0 };
        let torch_pos = [hp.x / T + hd.x * 0.35,
                         ground_y(hp) + 1.25,
                         hp.y / T + hd.y * 0.35];
        let comp = g.player.hero_pos[1 - leader];
        let mut points = [PointLight::OFF; MAX_POINT_LIGHTS];
        if torch {
            points[0] = PointLight::new(
                torch_pos, [1.0, 0.62, 0.30], torch_k, 10.0);
        }
        if nf > 0.25 {
            points[1] = PointLight::new(
                [comp.x / T, ground_y(comp) + 1.2, comp.y / T],
                [1.0, 0.72, 0.42], 0.22 * nf, 7.0);
        }
        let spot = if torch {
            let sd = vec3(hd.x, -0.28, hd.y).normalize_or_zero();
            SpotLight::new(torch_pos, [sd.x, sd.y, sd.z],
                [1.0, 0.66, 0.34], torch_k * 0.35, 14.0,
                0.42, 0.74)
        } else { SpotLight::OFF };
        m.set_light_rig(LightRig {
            directional: DirectionalLight {
                direction_to_light: sun.dir, color: sun.color,
                illuminance: 1.0, shadow_enabled: true,
                shadow_strength: sun.shadow_strength,
                shadow_depth_bias: SHADOW_DEPTH_BIAS,
                shadow_normal_bias: SHADOW_NORMAL_BIAS },
            ambient: AmbientLight {
                sky_color: sun.ambient_sky,
                ground_color: sun.ambient_ground,
                brightness: 1.0 },
            points, spot,
            exposure: exposure_from_ev100(
                15.0 - wi * 2.5 * (1.0 - nf) - nf * 1.8),
        });
        gl_use_material(m);
    }
    WorldCam {
        focus_u, focus, focus_h, cam_yaw, cam_pitch_eff, cam_pos, cam_target,
        wi, fog_far, cr: preset.chunk_radius, mat,
    }
}

fn draw_world_chunks(g: &mut Game, fr: &Frame, wc: &WorldCam,
                     mut bt: B) -> B {
    let (focus, focus_h, cam_yaw, cam_pos, fog_far, cr) =
        (wc.focus, wc.focus_h, wc.cam_yaw, wc.cam_pos, wc.fog_far, wc.cr);
    // cache/build chunk radius preset di sekitar fokus;
    // gambarnya di-cull frustum/fog di bawah)
    if g.settings.render3d.seed != g.world.seed {
        g.settings.render3d.chunks.clear();
        g.settings.render3d.seed = g.world.seed;
        // transisi seed: hasil job dunia lama basi (gen naik),
        // shops Arc dunia lama dibuang
        if let Some(j) = &mut g.settings.render3d.jobs {
            j.bump_generation();
        }
        g.settings.render3d.shops_arc = None;
    }
    let (fcx, fcy) = ((focus.x as i32).div_euclid(CHUNK),
                      (focus.z as i32).div_euclid(CHUNK));
    let tex = g.settings.tex.texture();
    // skirt tanah di bawah chunk: menutup sudut pandang timur/
    // barat + horizon sampai melewati fog, langit tidak pernah
    // terlihat sebagai pita di tanah. Grid 12 m supaya fog
    // per-vertex berinterpolasi halus; snap ke grid anti-renang.
    {
        // sel/tint per quad dari posisi dunianya sendiri: dulu
        // dari biome fokus, jadi seluruh skirt horizon berganti
        // tekstur/warna mendadak saat fokus menyeberang biome
        // (platform berubah-ubah)
        let ox = ((focus.x - SKIRT_R) / 12.0).floor() * 12.0;
        let oz = ((focus.z - SKIRT_R) / 12.0).floor() * 12.0;
        // sudut skirt mengikuti elevasi permukaan: horizon
        // bukit/gunung siluet nyata, bukan bidang datar -0,08
        // tinggi sudut 17x17 sekali (dulu 4 query per quad =
        // 1024 with_world untuk 289 sudut unik)
        let sh: [f32; 17 * 17] = with_world(|w| {
            std::array::from_fn(|i| {
                let (x, z) = (ox + (i % 17) as f32 * 12.0,
                              oz + (i / 17) as f32 * 12.0);
                w.surf_y((x as i32)
                             .clamp(-WORLD_HALF, WORLD_HALF - 1),
                         (z as i32)
                             .clamp(-WORLD_HALF, WORLD_HALF - 1))
                    - 0.30
            })
        });
        for iz in 0..16 {
            for ix in 0..16 {
                let (x, z) = (ox + ix as f32 * 12.0, oz + iz as f32 * 12.0);
                let (a, b2, c, d2) = (sh[iz * 17 + ix],
                    sh[iz * 17 + ix + 1], sh[(iz + 1) * 17 + ix + 1],
                    sh[(iz + 1) * 17 + ix]);
                let (gcell, gtint) = ground_cell(
                    biome((x + 6.0) as i32, (z + 6.0) as i32),
                    (x + 6.0) as i32, (z + 6.0) as i32,
                    with_world(|w| w.height_level(
                        ((x + 6.0) as i32).clamp(-WORLD_HALF, WORLD_HALF - 1),
                        ((z + 6.0) as i32).clamp(-WORLD_HALF, WORLD_HALF - 1))));
                bt.quad([vec3(x, d2, z + 12.0),
                         vec3(x + 12.0, c, z + 12.0),
                         vec3(x + 12.0, b2, z),
                         vec3(x, a, z)],
                        gcell, shade(gtint, 0.92));
            }
        }
    }
    // skirt digambar SEBELUM chunk: dulu satu mesh dengan
    // entitas sesudah chunk, di jarak jauh presisi depth
    // membuat skirt di bawah tanah berkedip menembus permukaan
    // (z-fighting platform). Chunk lebih dekat menang depth.
    if !bt.v.is_empty() {
        let mesh = Mesh::new(std::mem::take(&mut bt.v),
                          std::mem::take(&mut bt.i),
                          Some(tex.clone()));
        draw_mesh_no_cast(&mesh); // skirt horizon tidak cast
        (bt.v, bt.i) = mesh.into_buffers();
        bt.clear();
    }
    let (mut n_chunks, mut n_verts) = (0usize, 0usize);
    let build_total_ms: f32;
    // fingerprint galian sekali per frame untuk semua chunk
    let mut fps = std::mem::take(
        &mut g.settings.render3d.chunk_fps_buf);
    chunk_fps_into(&g.world.edits, &g.progress.loot_claimed,
                   fcx, fcy, cr, &mut fps);
    let mut order = std::mem::take(
        &mut g.settings.render3d.chunk_order);
    chunk_priority_order_into(fcx, fcy,
        { let v = cam_forward2(cam_yaw); (v.x, v.y) },
        (g.player.vel.x / T, g.player.vel.y / T),
        CHUNK as f32, cr, &mut order);
    // Fase 3 job system: worker bangun MeshData, main
    // thread dispatch + upload dalam budget chunk 4 ms
    // yang sama (build_ms overlay = biaya MAIN thread
    // sekarang: dispatch+insert, bukan bangun mesh).
    // Pengecualian lama dipertahankan: chunk radius 1 yang
    // belum bermesh dibangun sinkron sekarang supaya dekat
    // fokus tidak berlubang sesudah teleport/dash; chunk
    // basi bermesh lama + cincin luar lewat worker urut
    // prioritas optim.rs. Spawn gagal/kanal putus = semua
    // sinkron seperti sebelum Fase 3.
    if !g.settings.render3d.jobs_tried {
        g.settings.render3d.jobs_tried = true;
        g.settings.render3d.jobs =
            ChunkJobs::spawn(chunk_workers());
    }
    // shops snapshot Arc sekali per seed untuk worker
    if g.settings.render3d.jobs.is_some()
        && g.settings.render3d.shops_arc.as_ref()
            .map_or(true, |(seed, _)| *seed != g.world.seed) {
        g.settings.render3d.shops_arc = Some((g.world.seed,
            Arc::new(g.world.shops.clone())));
    }
    // deadline sesudah spawn/clone shops sekali-jalan:
    // build_ms tidak lonjak merah frame pertama/ganti seed
    let build_deadline = get_time() + 0.004;
    let job_t0 = get_time();
    // 1) terima hasil worker -> antre upload; kanal putus
    // (semua worker mati) = matikan pool, sinkron lagi
    let mut pool_dead = false;
    if let Some(jobs) = &mut g.settings.render3d.jobs {
        loop {
            match jobs.rx.try_recv() {
                Ok(done) => jobs.on_done(done),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    pool_dead = true; break;
                }
            }
        }
    }
    if pool_dead {
        g.settings.render3d.jobs = None;
        g.settings.render3d.jobs_tried = true;
    }
    // 2) upload hasil pending urut prioritas frame ini,
    // dalam budget; item pertama selalu maju (progres),
    // basi (fp/gen berubah, di luar radius, cache sudah
    // fp sama) dibuang tanpa insert
    if g.settings.render3d.jobs.is_some() {
        let mut pending = std::mem::take(
            &mut g.settings.render3d.jobs.as_mut().unwrap().pending);
        let prio = |c: &(i32, i32)| order.iter()
            .position(|o| o == c).unwrap_or(usize::MAX);
        pending.sort_by_key(|d| prio(&(d.cx, d.cy)));
        let mut uploaded = 0usize;
        let mut rest = Vec::new();
        for done in pending {
            let in_radius = (done.cx - fcx).abs() <= cr
                && (done.cy - fcy).abs() <= cr;
            let cur_fp = in_radius.then(|| fps[
                ((done.cy - fcy + cr) * (2 * cr + 1)
                 + done.cx - fcx + cr) as usize]);
            let cached_fp = g.settings.render3d.chunks
                .get(&(done.cx, done.cy)).map(|(f, _)| *f);
            let generation = g.settings.render3d.jobs.as_ref()
                .map(|j| j.generation).unwrap_or(0);
            if !cur_fp.map_or(false, |cf| chunk_job_accept(
                    done.generation, done.fp, generation, cf, cached_fp)) {
                continue; // basi: buang
            }
            if uploaded > 0 && get_time() >= build_deadline {
                rest.push(done); continue;
            }
            if let Some(data) = done.data {
                let mesh = Mesh::new(data.vertices,
                    data.indices,
                    Some(tex.clone()));
                g.settings.render3d.chunks
                    .insert((done.cx, done.cy), (done.fp, mesh));
                uploaded += 1;
            }
        }
        if let Some(jobs) = &mut g.settings.render3d.jobs {
            jobs.pending = rest;
        }
    }
    // 3) dispatch/sinkron urut prioritas
    for &(cx, cy) in order.iter() {
        let fp = fps[((cy - fcy + cr) * (2 * cr + 1)
                      + cx - fcx + cr) as usize];
        let cached = g.settings.render3d.chunks.get(&(cx, cy));
        let stale = cached.map_or(true, |(f, _)| *f != fp);
        if !stale { continue; }
        // chunk yang worker-nya panic fp ini: jangan bangun
        // sinkron saat mendekat (panic sama crash main);
        // lubang dekat lebih baik dari crash
        let failed_fp = g.settings.render3d.jobs.as_ref()
            .map_or(false, |j| j.failed.get(&(cx, cy)) == Some(&fp));
        if failed_fp { continue; }
        let near_missing = cached.is_none()
            && (cx - fcx).abs() <= 1 && (cy - fcy).abs() <= 1;
        let has_pool = g.settings.render3d.jobs.is_some();
        if near_missing || !has_pool {
            // sinkron: near_missing selalu, tanpa pool ikut
            // budget lama (chunk pertama pun menghormatinya)
            if near_missing || get_time() < build_deadline {
                let data = with_world(|w| build_chunk(
                    w, &g.world.edits, &g.world.shops,
                    &g.progress.loot_claimed, cx, cy));
                let mesh = Mesh::new(data.vertices,
                                  data.indices,
                                  Some(tex.clone()));
                g.settings.render3d.chunks
                    .insert((cx, cy), (fp, mesh));
            }
            continue;
        }
        // lewat worker: cap in-flight + belum jalan/gagal
        let jobs = g.settings.render3d.jobs.as_mut().unwrap();
        if jobs.inflight.len() >= jobs.inflight_cap()
            || jobs.inflight.contains_key(&(cx, cy))
            || jobs.failed.get(&(cx, cy)) == Some(&fp)
            || get_time() >= build_deadline {
            continue;
        }
        // invariant: shops_arc diisi sebelum dispatch bila
        // pool ada; fallback kosong = mesh tanpa warung
        // ter-cache permanen, jadi gagal keras di sini
        let shops = Arc::clone(&g.settings.render3d.shops_arc
            .as_ref().expect("shops_arc sebelum dispatch").1);
        let job = ChunkJob {
            generation: jobs.generation, cx, cy, fp,
            world: world_arc(), shops,
            // snapshot hanya tile chunk ini: build_chunk
            // hanya membaca edits/loot di dalam chunk
            edits: g.world.edits.iter().copied()
                .filter(|&(tx, ty)| tx.div_euclid(CHUNK) == cx
                    && ty.div_euclid(CHUNK) == cy).collect(),
            loot: g.progress.loot_claimed.iter().copied()
                .filter(|&(tx, ty)| tx.div_euclid(CHUNK) == cx
                    && ty.div_euclid(CHUNK) == cy).collect(),
            #[cfg(test)]
            panic_test: false,
        };
        match jobs.tx.try_send(job) {
            Ok(()) => { jobs.inflight.insert((cx, cy),
                                             (jobs.generation, fp)); }
            Err(std::sync::mpsc::TrySendError::Full(_)) => {}
            Err(std::sync::mpsc::TrySendError::Disconnected(_)) => {
                pool_dead = true;
            }
        }
        if pool_dead { break; }
    }
    if pool_dead {
        g.settings.render3d.jobs = None;
    }
    // build_ms = biaya main thread dispatch+upload+sinkron
    // near_missing frame ini (subset render, budget 4 ms)
    build_total_ms = ((get_time() - job_t0) * 1000.0) as f32;
    let (jw, ji, jp) = g.settings.render3d.jobs.as_ref()
        .map(|j| (j.workers, j.inflight_len(), j.pending_len()))
        .unwrap_or((0, 0, 0));
    g.settings.render3d.job_workers = jw;
    g.settings.render3d.job_inflight = ji;
    g.settings.render3d.job_pending = jp;
    // gambar 7x7 simetris (orbit segala arah) dengan cull
    // frustum pitch/yaw + fog Euclidean nyata (chunk_visible,
    // margin 6 m): cincin ke-3 hanya tergambar bila titik
    // AABB terdekatnya masih di dalam fog_far+6/frustum
    // (mis. material gagal = fog_far 160), sisanya terpotong
    // fog -- bukan 49 draw call. Aspect layar NYATA
    // (fr.aspect), bukan view_w HUD yang di-clamp 640 di
    // jendela sempit. Cache/build 7x7 yang sama di atas.
    for cy in fcy - cr..=fcy + cr {
        for cx in fcx - cr..=fcx + cr {
            let visible = chunk_visible_fov(cx, cy, cam_pos,
                              focus.y, cam_yaw,
                              (cam_pos.y - (focus.y + focus_h))
                                  .atan2((cam_pos.x - focus.x)
                                      .hypot(cam_pos.z - focus.z)),
                              fr.aspect,
                              fog_far, cam_fovy_kick(g));
            if let Some((_, mesh)) = g.settings.render3d.chunks.get(&(cx, cy)) {
                if visible {
                    n_chunks += 1;
                    n_verts += mesh.vertices.len();
                    draw_mesh(mesh);
                } else {
                    // caster di belakang kamera tetap melempar
                    // shadow ke area terlihat (matahari rendah):
                    // chunk dalam radius cascade digambar
                    // cast-only, tidak ke pass utama.
                    let preset = quality_preset(g.settings.quality);
                    let ccx = (cx * CHUNK + CHUNK / 2) as f32;
                    let ccz = (cy * CHUNK + CHUNK / 2) as f32;
                    let d = (ccx - focus.x).hypot(ccz - focus.z);
                    if d < preset.shadow_radius + 24.0 {
                        draw_mesh_cast_only(mesh);
                    }
                }
            }
        }
    }
    // buang chunk jauh supaya cache tidak tumbuh tanpa batas
    g.settings.render3d.chunks.retain(|&(cx, cy), _|
        (cx - fcx).abs() <= cr && (cy - fcy).abs() <= cr);
    g.settings.render3d.chunk_order = order;
    g.settings.render3d.chunk_fps_buf = fps;
    g.settings.render3d.build_ms = build_total_ms;
    g.settings.render3d.last_chunks = n_chunks;
    g.settings.render3d.last_verts = n_verts;
    bt
}

fn draw_world_entities(g: &mut Game, fr: &Frame, wc: &WorldCam,
                       mut bt: B) -> B {
    let leader = g.player.leader;
    let cam_mode = cam_mode_clamp(g.settings.cam_mode);
    let (focus_u, cam_yaw, cam_pitch_eff, cam_pos, cam_target) =
        (wc.focus_u, wc.cam_yaw, wc.cam_pitch_eff, wc.cam_pos, wc.cam_target);

    // pre-cull entitas (perf): di luar layar kamera mode
    // ini tidak dibangun voxel-nya sama sekali
    let ent_vis = |pos: Vec2| entity_on_screen_fov(pos, focus_u,
        cam_yaw, cam_pitch_eff, g.player.cam_dist_s,
        cam_view_w(fr.aspect), cam_mode, cam_fovy_kick(g));
    // ---- entitas voxel: orang 3D + monster + proyektil ----
    // NPC hub bernama (Kakek Gen/Ibu Sari/Pak Bimo): voxel dengan
    // pose kerja khas + gestur bicara saat dialog
    for (i, &(nx, ny)) in NPCS.iter().enumerate() {
        let pos = vec2(nx as f32 * T + 16.0, (ny + 1) as f32 * T);
        if (pos - g.player.hero_pos[leader]).length() > 70.0 * T
            || !ent_vis(pos) { continue; }
        let talk = g.progress.state == State::Talk
            && g.progress.talk_text.is_empty()
            && g.progress.talk_npc == i;
        let work = [4u8, 2, 1][i];
        voxel_person(&mut bt, pos, vec2(0.0, 1.0),
                     hub_style(i),
                     PersonPose { time: fr.time + i as f32 * 1.7,
                                  talk, work: if talk { 0 } else { work },
                                  ..Default::default() },
                     0.96, 1.0);
    }
    // warga aktif luar ruangan (jadwal pasar/masjid/sawah/kampus)
    for v in &g.world.villagers {
        if (v.pos - g.player.hero_pos[leader]).length() > 70.0 * T
            || !ent_vis(v.pos) {
            continue;
        }
        let mut style = npc_style_v(v.variant, v.role, v.node);
        if v.age == 2 { // lansia: rambut abu, wajah tua, Upia Karanji bila pria
            style.face = 2;
            style.hair = Color::new(0.78, 0.80, 0.84, 1.0);
            if style.hat == 0 { style.hat = 7; }
        }
        if v.bandit { // bandit: gelap + aksen merah, terbaca hostile
            style.top = Color::new(0.22, 0.16, 0.26, 1.0);
            style.bottom = Color::new(0.16, 0.14, 0.18, 1.0);
            style.accent = Color::new(0.85, 0.20, 0.22, 1.0);
            style.hat = 2;
        }
        if v.flash > 0.0 { // kilat kena senjata
            style.top = Color::new(2.0, 2.0, 2.0, 1.0);
        } else if slow_remaining(v.slow) > 0.0 { // tint slow biru seperti monster
            style.top = Color::new(0.8, 1.25, 1.6, 1.0);
        }
        if v.root_t > 0.0 { // akar Tanah mencengkeram kaki NPC
            bt.y_off = ground_y(v.pos);
            for k in 0..5 {
                let a = k as f32 * std::f32::consts::TAU / 5.0;
                cube_at(&mut bt,
                    vec3(v.pos.x / T + a.cos() * 0.42, 0.22,
                         v.pos.y / T + a.sin() * 0.42),
                    0.18, TX_WOOD,
                    Color::new(1.15, 0.85, 0.50, 1.0));
            }
        }
        if slow_remaining(v.slow) > 0.0 { // bintang slow salib berputar di kepala
            bt.y_off = ground_y(v.pos);
            let sa = fr.time * 5.0;
            for k in 0..4 {
                let a = sa + k as f32 * std::f32::consts::FRAC_PI_2;
                cube_at(&mut bt,
                    vec3(v.pos.x / T + a.cos() * 0.22, 2.05,
                         v.pos.y / T + a.sin() * 0.22),
                    0.11, TX_WALL_WHITE,
                    Color::new(0.9, 1.7, 2.2, 1.0));
            }
            cube_at(&mut bt, vec3(v.pos.x / T, 2.05, v.pos.y / T),
                    0.14, TX_WALL_WHITE,
                    Color::new(1.8, 2.0, 2.2, 1.0));
        }
        if v.burn_t > 0.0 || v.ember_t > 0.0 { // burn/bara: lidah api
            bt.y_off = ground_y(v.pos);
            for k in 0..4 {
                let ph = fr.time * 9.0 + k as f32 * 1.7;
                cube_at(&mut bt,
                    vec3(v.pos.x / T + (k as f32 - 1.5) * 0.16,
                         1.15 + ph.sin().abs() * 0.22,
                         v.pos.y / T),
                    0.16, TX_WALL_WHITE,
                    if k % 2 == 0 {
                        Color::new(2.2, 1.05, 0.30, 1.0)
                    } else {
                        Color::new(2.3, 1.85, 0.60, 1.0)
                    });
            }
        }
        // gestur idle bergilir: garuk kepala / melambai / diam;
        // melambai (idle maupun sapaan work 9) hanya bila
        // menghadap pemain dekat, selain itu diam
        let wave_ok = npc_wave_allowed(v.dir,
            g.player.hero_pos[leader] - v.pos);
        let gesture = if !v.moving && v.state == 1 && v.work == 6 {
            match ((fr.time / 4.0) as usize + v.pick) % 3 {
                0 => 8, 1 if wave_ok => 9, _ => 6,
            }
        } else if v.work == 9 && !wave_ok { 6 }
        else { v.work };
        let vdir = if v.state == 1 && !v.moving {
            // idle: kepala/badan menoleh pelan melihat sekitar
            let a = (fr.time * 0.35 + v.pick as f32).sin() * 0.45;
            vec2(v.dir.x * a.cos() - v.dir.y * a.sin(),
                 v.dir.x * a.sin() + v.dir.y * a.cos())
        } else { v.dir };
        voxel_person(&mut bt, v.pos, vdir, style,
                     PersonPose { walk: v.walk, moving: v.moving,
                                  work: gesture, time: fr.time,
                                  talk: v.talk, jump: v.hop,
                                  speed: if v.state == 2 { 0.9 }
                                         else if v.state == 5 { 0.8 }
                                         else { 0.45 },
                                  atk: match v.state {
                                      6 => 0.15, // ancang terangkat
                                      7 => 0.85, // pukulan turun
                                      _ => -1.0,
                                  },
                                  ..Default::default() },
                     match v.age { 1 => 0.66, 2 => 0.90, _ => 0.96 },
                     1.0);
        bt.y_off = ground_y(v.pos);
        if v.state == 4 || v.state == 6 {
            // peringatan/ancang: tanda seru merah-oranye
            bang_cubes(&mut bt, v.pos.x / T, v.pos.y / T, 2.0, 1.0,
                       Color::new(2.0, 0.45, 0.25, 1.0));
        } else if v.mood <= -2 { // penanda kesal/kabur terbaca
            bang_cubes(&mut bt, v.pos.x / T, v.pos.y / T, 2.0, 0.8,
                       Color::new(2.0, 0.55, 0.45, 1.0));
        }
        bt.y_off = 0.0;
    }
    // escort voxel mengikuti pemain
    if let Some(e) = g.world.escort {
        if ent_vis(e.pos) {
        voxel_person(&mut bt, e.pos, e.dir,
                     npc_style_v(e.sprite, e.role, e.node),
                     PersonPose { walk: e.walk,
                                  moving: e.vel.length() > 8.0,
                                  time: fr.time, ..Default::default() },
                     0.96, 1.0);
        }
    }
    // afterimage dash: siluet voxel tembus (alpha 0,55 di atas
    // ambang alpha-test shader fog)
    for &(gpos, gkind, gdir, age) in g.guard.dash_ghosts.iter() {
        let fade = (1.0 - age / 0.24).clamp(0.0, 1.0);
        voxel_person(&mut bt, gpos, gdir,
                     hero_style(gkind, g.progress.outfit_sel[gkind]),
                     PersonPose { moving: true, dash: true,
                                  walk: fr.time * 9.0, time: fr.time,
                                  ..Default::default() },
                     0.7 + 0.3 * fade, 0.55);
    }
    if g.companion.dash_t > 0.0 { // afterimage dash pendamping
        let f = 1 - leader;
        let back = g.player.hero_pos[f]
            - g.companion.dash_dir * 26.0;
        voxel_person(&mut bt, back, g.player.hero_dir[f],
                     hero_style(f, g.progress.outfit_sel[f]),
                     PersonPose { moving: true, dash: true,
                                  walk: fr.time * 9.0, time: fr.time,
                                  ..Default::default() },
                     0.92, 0.55);
    }
    // perahu pemain (tertambat di dermaga terbaca sebagai
    // undangan naik; jauh = dilewati)
    if (g.world.boat.pos - g.player.hero_pos[leader]).length()
        < 75.0 * T {
        boat3d(&mut bt, &g.world.boat, fr.time,
               g.settings.weather_i,
               boat_sail_alpha(g.world.boat.aboard, cam_pos,
                   cam_target, g.world.boat.pos,
                   g.world.boat.dir));
    }
    // dua hero: pose sama seperti draw_hero 2D (dash > skill >
    // ancang/tebas > guard > hurt > jalan > idle), senjata voxel
    // terlihat di tangan, bob jalan/napas sebagai offset vertikal
    for f in 0..2 {
        if f != leader && g.progress.state == State::Title { continue; }
        let dir = g.player.hero_dir[f];
        let is_leader = f == leader;
        let weapon = if is_leader { g.progress.weapon }
            else if f == 0 { 2 } else { 3 };
        // pose skill menang atas slash bersamaan (cast menyalakan
        // keduanya frame yang sama, pose skill harus terlihat)
        let (atk, skill) = if is_leader {
            skill_pose_priority(g.combat.slash, g.combat.slash_dur,
                                g.guard.skill_t)
        } else if g.companion.comp_atk > 0.0 {
            ((1.0 - g.companion.comp_atk / 0.16).clamp(0.0, 1.0),
             -1.0)
        } else { (-1.0, -1.0) };
        let dashing = if is_leader { g.guard.dash_t > 0.0 }
            else { g.companion.dash_t > 0.0 };
        let guard = is_leader && g.progress.state == State::Play
            && (g.guard.parry_t > 0.0 || g.guard.blocking
                // snapshot shield-poke: pose tetap poke walau
                // Parry dilepas di tengah ayunan
                || (weapon == 1 && g.combat.slash > 0.0
                    && g.combat.melee_spear_mode
                        == SPEAR_MODE_POKE));
        let hurt_e = (g.player.hurt[f]
            * hurt_curve(g.player.hurt_t[f])).y.clamp(0.0, 1.4);
        let reel = if is_leader && g.progress.state == State::Play {
            (g.guard.guard_break_t / GUARD_BREAK_T).clamp(0.0, 1.0)
        } else { 0.0 };
        let moving = !g.world.boat.aboard
            && g.player.anim_speed[f] > 0.22;
        // kedip kebal: alpha 0,55 (di atas discard 0,45 shader)
        // supaya tetap terlihat tembus, bukan hilang-timbul
        let alpha = if is_leader && g.progress.state == State::Play
            && g.progress.invuln > 0.0 && g.guard.counter_t <= 0.0
            && (fr.time * 4.0) as i32 % 2 == 1 { 0.55 } else { 1.0 };
        // arah bidik dihitung SEBELUM badan: saat menarik
        // busur/preview mage badan menghadap arah senjata,
        // bukan arah jalan lama (tangan tidak terpilin)
        // busur+kepas terpasang menghadap arah auto-aim yang
        // sama dengan garis bidik/panah lepas saat menarik;
        // tongkat+kepas orb mage idle juga: preview kipas harus
        // menunjuk arah auto-aim cast berikutnya (parameter
        // persis cast orb di main), bukan sekadar arah hadap
        // preview kipas + arah auto-aim hanya idle bisa-cast
        let preview = is_leader && mage_preview_visible(
            weapon, atk, skill, g.combat.cooldown,
            g.guard.skill_t, g.guard.blocking,
            g.guard.block_recover, g.guard.dash_t,
            g.guard.guard_break_t, g.world.boat.aboard,
            mage_preview_hidden(g));
        let wdir = if preview {
            let step0 = combo_step_for(g.guard.combo_step,
                                       g.guard.combo_t,
                                       g.progress.level);
            aim_direction_mode(g.settings.cam_mode,
                outdoor_candidates(g.world.interior.is_some(),
                join3(&g.entities.world.ai, &g.entities.world.pos,
                      &g.entities.world.vel)
                    .filter(|(e, _, _, _)| g.entities.world
                        .health.get_or_default(*e).hp > 0)
                    .map(|(e, _, p, v)| { let fb = g.entities
                        .world.feedback.get_or_default(e);
                        (p.0, v.0, aim_speed_factor(fb.slow, fb.root_t)) })
                    .chain(g.world.villagers.iter()
                        .filter(|v| v.state >= 5)
                        .map(|v| (v.pos, v.dir * 60.0,
                            aim_speed_factor(v.slow,
                                             v.root_t))))),
                g.player.hero_pos[f] - vec2(0.0, 14.0), dir,
                380.0 * mage_step_data(step0).speed_mult,
                560.0, 0.35,
                cam_shoulder_off2(cam_yaw,
                                  g.settings.cam_mode))
        } else if is_leader && weapon == 2
            && g.guard.bow_draw_t > 0.0 {
            let step0 = combo_step_for(g.guard.combo_step,
                                       g.guard.combo_t,
                                       g.progress.level);
            aim_direction_mode(g.settings.cam_mode,
                outdoor_candidates(g.world.interior.is_some(),
                join3(&g.entities.world.ai, &g.entities.world.pos,
                      &g.entities.world.vel)
                    .filter(|(e, _, _, _)| g.entities.world
                        .health.get_or_default(*e).hp > 0)
                    .map(|(e, _, p, v)| { let fb = g.entities
                        .world.feedback.get_or_default(e);
                        (p.0, v.0, aim_speed_factor(fb.slow, fb.root_t)) })
                    .chain(g.world.villagers.iter()
                        .filter(|v| v.state >= 5)
                        .map(|v| (v.pos, v.dir * 60.0,
                            aim_speed_factor(v.slow,
                                             v.root_t))))),
                g.player.hero_pos[f] - vec2(0.0, 14.0), dir,
                bow_speed_c(g.guard.bow_draw_t, g.guard.bow_class)
                    * bow_step_data(step0).speed_mult,
                    BOW_AIM_RANGE, BOW_AIM_DOT,
                cam_shoulder_off2(cam_yaw,
                                  g.settings.cam_mode))
        } else { dir };
        let combo_step = if is_leader && ((weapon == 2
                && g.guard.bow_draw_t > 0.0) || preview) {
            combo_step_for(g.guard.combo_step, g.guard.combo_t,
                           g.progress.level)
        } else if is_leader { g.guard.swing_step } else { 0 };
        let wdir = if is_leader {
            attack_dir(wdir, g.player.hero_pos[f]
                - vec2(0.0, 14.0), g.combat.lock_pos)
        } else { wdir };
        let face_dir = if g.world.boat.aboard { dir } else { wdir };
        let (move_dot, move_side) = move_dot_side(
            if is_leader { g.player.vel }
            else { g.player.follower_vel }, face_dir);
        // pull-in dekat: badan+senjata memudar (hero_close_alpha)
        bt.alpha_mul = hero_close_alpha(g.player.cam_dist_s,
                                        cam_mode);
        voxel_person(&mut bt, g.player.hero_pos[f], face_dir,
                     hero_style(f, g.progress.outfit_sel[f]),
                     PersonPose {
                         walk: g.player.hero_walk[f], moving,
                         weapon: if g.world.boat.aboard { -1 }
                                 else { weapon as i8 },
                         combo: combo_step,
                         atk, skill, guard, dash: dashing,
                         hurt: hurt_e.max(reel), work: 0,
                         recoil: if is_leader && guard {
                             souls_recoil(g.player.hurt_t[f],
                                          g.guard.block_brute)
                         } else { 0.0 },
                         guard_blend: if is_leader {
                             (g.guard.block_held_t / 0.08)
                                 .clamp(0.0, 1.0)
                         } else { 1.0 },
                         time: fr.time, talk: false,
                         bow_draw: if is_leader { g.guard.bow_draw_t }
                                   else { 0.0 },
                         bow_class: if is_leader {
                             g.guard.bow_class } else { 0 },
                         jump: g.player.jump_z[f],
                         speed: g.player.anim_speed[f],
                         ground_off: if g.world.boat.aboard {
                             0.34 } else { 0.0 },
                         move_dot, move_side,
                         twohand: if is_leader && weapon != 2 {
                             g.guard.twohand_blend } else { 0.0 },
                         mage_cast: if is_leader && weapon == 3 {
                             g.mage_cast_progress() } else { -1.0 },
                         mage_kind: if is_leader && weapon == 3 {
                             g.guard.mage_cast_kind } else { 255 },
                         mage_element: if is_leader && weapon == 3 {
                             g.guard.mage_cast_element
                         } else { 255 },
                         thrust: is_leader && g.guard.thrust,
                         broken: if is_leader { reel } else { 0.0 },
                         dash_p: if dashing {
                             1.0 - (if is_leader {
                                 g.guard.dash_t
                             } else { g.companion.dash_t })
                                 / DASH_TIME
                         } else { -1.0 },
                         jump_v: g.player.jump_v[f],
                         land: g.player.land_t[f],
                         turn: g.player.turn_lean[f],
                         sun_sh: sun_shadow_offset(clock_hour(g.world.clock)),
                     }, if g.world.boat.aboard { 0.82 } else { 1.0 },
                     alpha);
        if !g.world.boat.aboard {
        weapon3d(&mut bt, g.player.hero_pos[f], wdir, weapon, atk,
                 skill, guard,
                 if is_leader { g.guard.bow_draw_t } else { 0.0 },
                 fr.time, g.player.jump_z[f], combo_step,
                 is_leader && g.guard.bow_fire_t > 0.0,
                 if is_leader && weapon == 3 {
                     g.guard.mage_element
                 } else { 255 }, preview,
                 g.player.hero_walk[f], moving, dashing,
                 move_dot,
                 if is_leader && weapon != 2 {
                     g.guard.twohand_blend } else { 0.0 },
                 is_leader && g.guard.thrust,
                 if is_leader { reel } else { 0.0 },
                 if is_leader { g.guard.bow_class } else { 0 },
                 if is_leader && weapon == 3 {
                     g.mage_cast_progress() } else { -1.0 },
                 if is_leader && weapon == 3 {
                     g.guard.mage_cast_kind } else { 255 },
                 g.progress.weapon_up[weapon.min(3)],
                 if is_leader { g.combat.melee_variant }
                 else { VAR_NEUTRAL },
                 if is_leader { g.guard.sword_buff_t }
                 else { [0.0, 0.0] },
                 if is_leader { g.guard.rage_t } else { 0.0 });
        }
        bt.alpha_mul = 1.0;
    }
    // monster voxel per jenis (Codixel art-preview/monster.png):
    // squash per state, kilat kena/slow/ancang sebagai tint,
    // elite emas lebih besar, boss golem raksasa
    let w = &g.entities.world;
    let monsters: Vec<(Vec2, SlimeState, Vec2, Monster, i32, i32,
                       f32, f32, f32, f32, f32)> =
        join2(&w.ai, &w.pos).map(|(e, ai, p)| {
            let hp = w.health.get_or_default(e);
            (p.0, ai.state, w.vel.get_or_default(e).0,
             w.monster.get_or_default(e), hp.hp, hp.max_hp,
             w.feedback.get_or_default(e).flash,
             slow_remaining(w.feedback.get_or_default(e).slow),
             w.feedback.get_or_default(e).cue_mark_t,
             w.feedback.get_or_default(e).burn_t
                .max(w.feedback.get_or_default(e).ember_t),
             w.feedback.get_or_default(e).root_t)
        }).collect();
    for (pos, state, vel, mon, hp, max_hp, flash, slow_t,
         cue_mark_t, burn_t, root_t) in monsters {
        if !ent_vis(pos) { continue; }
        bt.y_off = ground_y(pos);
        let spec = monster_spec(mon.kind);
        let sc = spec.scale * if mon.elite { 1.3 } else { 1.0 };
        let sq = match state {
            SlimeState::Alert => 0.30,
            SlimeState::Windup => 0.38,
            SlimeState::Lunge => -0.22,
            SlimeState::Recover => 0.22,
            _ if vel.length() < 25.0 => 0.16,
            _ => -0.10,
        };
        let size = 0.92 * sc * (1.0 + sq * 0.5);
        let hgt = 0.82 * sc * (1.0 - sq);
        let tint = if flash > 0.0 { Color::new(2.2, 2.2, 2.2, 1.0) }
            else if slow_t > 0.0 { Color::new(0.8, 1.25, 1.6, 1.0) }
            else if state == SlimeState::Windup
                && (fr.time * 10.0) as i32 % 2 == 0 {
                Color::new(1.7, 0.95, 0.55, 1.0)
            } else if mon.elite { Color::new(1.9, 1.45, 0.45, 1.0) }
            else { WHITE };
        let (x, z) = (pos.x / T, pos.y / T);
        // bayangan monster terarah cahaya matahari
        let m_sun = sun_shadow_offset(clock_hour(g.world.clock));
        bt.shadow_dir(x, z, size * 0.54, size * 0.42,
                      m_sun.0 * hgt * 0.95, m_sun.1 * hgt * 0.82, m_sun.2);
        // arah hadap: kecepatan, atau ke pemain saat ancang
        let face = if vel.length() > 8.0 { vel.normalize_or_zero() }
            else { (g.player.hero_pos[leader] - pos)
                .normalize_or_zero() };
        let f = if face.length() < 0.1 { vec2(0.0, 1.0) } else { face };
        let r = vec2(-f.y, f.x);
        let at = |lx: f32, y: f32, lz: f32| vec3(
            x + (r.x * lx + f.x * lz) * sc, y * sc,
            z + (r.y * lx + f.y * lz) * sc);
        let bx = |bt: &mut B, lx: f32, y: f32, lz: f32,
                  sx: f32, sy: f32, sz: f32, cell: usize, c: Color| {
            mbox(bt, at(lx, y, lz), vec3(sx * sc, sy * sc, sz * sc),
                 cell, c);
        };
        let body_c = |c: Color| if flash > 0.0 || slow_t > 0.0
            || (state == SlimeState::Windup
                && (fr.time * 10.0) as i32 % 2 == 0) { tint }
            else if mon.elite { Color::new(c.r * 1.5 + 0.35,
                c.g * 1.25 + 0.22, c.b * 0.55, 1.0) } else { c };
        let dark = Color::new(0.14, 0.12, 0.16, 1.0);
        let eye = Color::new(0.08, 0.08, 0.12, 1.0);
        let bob = if vel.length() > 25.0 {
            (fr.time * 11.0 + x * 3.0).sin().abs() * 0.07 } else { 0.0 };
        match mon.kind {
            MON_SLIME | MON_BRUTE => {
                let c = if mon.kind == MON_BRUTE {
                    Color::new(1.15, 0.62, 1.25, 1.0)
                } else { Color::new(0.75, 1.45, 0.62, 1.0) };
                bt.cube(x - size / 2.0, 0.0, z - size / 2.0,
                       x + size / 2.0, hgt, z + size / 2.0,
                       TX_SLIME, body_c(c));
                bt.quad([vec3(x - size/2.0, 0.0, z + size/2.0 + 0.01),
                         vec3(x + size/2.0, 0.0, z + size/2.0 + 0.01),
                         vec3(x + size/2.0, hgt, z + size/2.0 + 0.01),
                         vec3(x - size/2.0, hgt, z + size/2.0 + 0.01)],
                        TX_SLIME_FACE, body_c(c));
                if mon.kind == MON_BRUTE {
                    for sgn in [-1.0f32, 1.0] {
                        bx(&mut bt, sgn * 0.34, 0.92, 0.0, 0.20, 0.28,
                           0.20, TX_WALL_WHITE,
                           Color::new(1.55, 1.45, 1.18, 1.0));
                        bx(&mut bt, sgn * 0.44, 1.20, 0.0, 0.14, 0.30,
                           0.14, TX_WALL_WHITE,
                           Color::new(1.75, 1.65, 1.35, 1.0));
                        bx(&mut bt, sgn * 0.22, 0.62, 0.48, 0.22, 0.07,
                           0.05, TX_ROCK, dark);
                    }
                }
            }
            MON_BOAR | MON_HYENA | MON_WOLF => {
                // berkaki empat: badan, kepala, moncong, telinga, ekor
                let (c, belly, snout) = match mon.kind {
                    MON_BOAR => (Color::new(0.52, 0.36, 0.24, 1.0),
                        Color::new(0.72, 0.55, 0.40, 1.0),
                        Color::new(0.85, 0.62, 0.58, 1.0)),
                    MON_HYENA => (Color::new(0.78, 0.62, 0.38, 1.0),
                        Color::new(0.55, 0.42, 0.26, 1.0),
                        Color::new(0.40, 0.30, 0.20, 1.0)),
                    _ => (Color::new(0.45, 0.50, 0.62, 1.0),
                        Color::new(0.78, 0.82, 0.90, 1.0),
                        Color::new(0.30, 0.32, 0.42, 1.0)),
                };
                let leg_swing = if vel.length() > 25.0 {
                    (fr.time * 13.0 + x * 2.0).sin() * 0.10
                } else { 0.0 };
                for (lx, lz, ph) in [(-0.22, 0.30, 1.0), (0.22, 0.30, -1.0),
                                     (-0.22, -0.32, -1.0), (0.22, -0.32, 1.0)] {
                    bx(&mut bt, lx, 0.20, lz + leg_swing * ph,
                       0.16, 0.42, 0.16, TX_FUR, body_c(belly));
                }
                bx(&mut bt, 0.0, 0.58 + bob, -0.02, 0.62, 0.52, 0.95,
                   TX_FUR, body_c(c));
                bx(&mut bt, 0.0, 0.40 + bob, -0.02, 0.54, 0.20, 0.85,
                   TX_FUR, body_c(belly));
                if mon.kind == MON_HYENA { // totol + punggung miring
                    for (lx, lz) in [(-0.18, 0.1), (0.15, -0.2),
                                     (-0.1, -0.38)] {
                        bx(&mut bt, lx, 0.86 + bob, lz, 0.16, 0.06,
                           0.16, TX_FUR, body_c(belly));
                    }
                }
                if mon.kind == MON_BOAR { // surai kasar
                    bx(&mut bt, 0.0, 0.90 + bob, 0.05, 0.20, 0.18, 0.70,
                       TX_FUR, body_c(dark));
                }
                bx(&mut bt, 0.0, 0.72 + bob, 0.58, 0.46, 0.44, 0.42,
                   TX_FUR, body_c(c));
                bx(&mut bt, 0.0, 0.62 + bob, 0.86, 0.30, 0.26, 0.24,
                   TX_FUR, body_c(snout));
                for sgn in [-1.0f32, 1.0] {
                    bx(&mut bt, sgn * 0.16, 1.02 + bob, 0.50,
                       0.14, 0.22, 0.10, TX_FUR, body_c(c));
                    bx(&mut bt, sgn * 0.14, 0.78 + bob, 0.80,
                       0.09, 0.09, 0.05, TX_ROCK, eye);
                    if mon.kind == MON_BOAR { // taring putih
                        bx(&mut bt, sgn * 0.20, 0.50 + bob, 0.82,
                           0.08, 0.20, 0.08, TX_WALL_WHITE,
                           Color::new(1.7, 1.6, 1.35, 1.0));
                    }
                }
                bx(&mut bt, 0.0, 0.78 + bob, -0.58, 0.12, 0.12, 0.34,
                   TX_FUR, body_c(belly));
            }
            MON_SNAKE | MON_LEECH => {
                // segmen rendah bergelombang; ular hijau, lintah ungu
                let (c, c2) = if mon.kind == MON_SNAKE {
                    (Color::new(0.30, 0.72, 0.30, 1.0),
                     Color::new(0.75, 0.85, 0.35, 1.0))
                } else { (Color::new(0.48, 0.26, 0.55, 1.0),
                          Color::new(0.72, 0.40, 0.62, 1.0)) };
                for k in 0..5 {
                    let lz = 0.55 - k as f32 * 0.28;
                    let sway = (fr.time * 6.0 + k as f32 * 1.2).sin()
                        * 0.10;
                    let wdt = 0.42 - k as f32 * 0.045;
                    bx(&mut bt, sway, 0.20, lz, wdt, 0.36, 0.30,
                       if mon.kind == MON_SNAKE { TX_SCALE }
                       else { TX_SLIME },
                       body_c(if k % 2 == 0 { c } else { c2 }));
                }
                bx(&mut bt, 0.0, 0.42, 0.78, 0.40, 0.34, 0.36,
                   if mon.kind == MON_SNAKE { TX_SCALE }
                   else { TX_SLIME }, body_c(c));
                for sgn in [-1.0f32, 1.0] {
                    bx(&mut bt, sgn * 0.12, 0.50, 0.97, 0.09, 0.09,
                       0.05, TX_ROCK,
                       if mon.kind == MON_SNAKE {
                           Color::new(1.8, 1.5, 0.3, 1.0) } else { eye });
                }
                if mon.kind == MON_SNAKE { // lidah bercabang merah
                    bx(&mut bt, 0.0, 0.36, 1.08, 0.07, 0.05, 0.26,
                       TX_WALL_WHITE, Color::new(1.9, 0.35, 0.4, 1.0));
                } else { // mulut lintah
                    bx(&mut bt, 0.0, 0.36, 0.98, 0.24, 0.16, 0.06,
                       TX_WALL_WHITE, Color::new(1.6, 0.4, 0.5, 1.0));
                }
            }
            MON_GOLEM | MON_BOSS => {
                // batu besar: kaki, torso, lengan, kepala, lumut,
                // mata menyala; boss skala dari spec
                let rock = Color::new(0.52, 0.54, 0.58, 1.0);
                let rock_d = Color::new(0.36, 0.38, 0.44, 1.0);
                let moss = Color::new(0.35, 0.65, 0.32, 1.0);
                for sgn in [-1.0f32, 1.0] {
                    bx(&mut bt, sgn * 0.26, 0.24, 0.0, 0.34, 0.48,
                       0.40, TX_ROCK, body_c(rock_d));
                    let swing = if vel.length() > 25.0 {
                        (fr.time * 5.0).sin() * 0.12 * sgn
                    } else { 0.0 };
                    bx(&mut bt, sgn * 0.68, 0.78 + swing, 0.0,
                       0.30, 0.85, 0.34, TX_ROCK, body_c(rock));
                    bx(&mut bt, sgn * 0.68, 0.32 + swing, 0.05,
                       0.38, 0.30, 0.42, TX_ROCK, body_c(rock_d));
                }
                bx(&mut bt, 0.0, 0.92 + bob, 0.0, 0.95, 0.85, 0.70,
                   TX_ROCK, body_c(rock));
                bx(&mut bt, 0.0, 1.38 + bob, 0.0, 1.05, 0.22, 0.78,
                   TX_ROCK, body_c(moss));
                bx(&mut bt, 0.0, 1.62 + bob, 0.05, 0.52, 0.44, 0.50,
                   TX_ROCK, body_c(rock_d));
                for sgn in [-1.0f32, 1.0] {
                    bx(&mut bt, sgn * 0.14, 1.66 + bob, 0.32,
                       0.10, 0.10, 0.05, TX_WALL_WHITE,
                       Color::new(2.0, 1.2, 0.35, 1.0));
                }
                bx(&mut bt, 0.0, 1.10 + bob, 0.37, 0.30, 0.30, 0.06,
                   TX_WALL_WHITE, Color::new(1.9, 1.1, 0.35, 1.0));
            }
            MON_CRAB => {
                let c = Color::new(0.85, 0.38, 0.28, 1.0);
                let c2 = Color::new(0.98, 0.62, 0.42, 1.0);
                for sgn in [-1.0f32, 1.0] {
                    for k in 0..3 { // kaki samping
                        bx(&mut bt, sgn * 0.62, 0.14,
                           -0.30 + k as f32 * 0.30, 0.34, 0.12, 0.12,
                           TX_SCALE, body_c(c2));
                    }
                    // capit besar depan (pinch telegraph)
                    let raise = if state == SlimeState::Windup {
                        0.30 } else { 0.0 };
                    bx(&mut bt, sgn * 0.52, 0.42 + raise, 0.52,
                       0.36, 0.34, 0.40, TX_SCALE, body_c(c));
                    bx(&mut bt, sgn * 0.52, 0.62 + raise, 0.72,
                       0.16, 0.24, 0.24, TX_SCALE, body_c(c2));
                    // tangkai mata
                    bx(&mut bt, sgn * 0.16, 0.72, 0.30, 0.09, 0.34,
                       0.09, TX_SCALE, body_c(c2));
                    bx(&mut bt, sgn * 0.16, 0.94, 0.30, 0.14, 0.14,
                       0.14, TX_ROCK, eye);
                }
                bx(&mut bt, 0.0, 0.40 + bob, 0.0, 1.05, 0.48, 0.78,
                   TX_SCALE, body_c(c));
                bx(&mut bt, 0.0, 0.68 + bob, -0.05, 0.80, 0.14, 0.55,
                   TX_SCALE, body_c(c2));
            }
            MON_BAT => {
                // terbang: badan + sayap mengepak, melayang
                let hover = 1.15 + (fr.time * 7.0 + x).sin() * 0.14;
                let flap = (fr.time * 16.0 + x * 2.0).sin() * 0.34;
                let c = Color::new(0.38, 0.30, 0.52, 1.0);
                let wing = Color::new(0.52, 0.40, 0.72, 1.0);
                for sgn in [-1.0f32, 1.0] {
                    bx(&mut bt, sgn * 0.48, hover + flap, -0.05,
                       0.62, 0.08, 0.42, TX_FUR, body_c(wing));
                    bx(&mut bt, sgn * 0.85, hover + flap * 1.5, -0.12,
                       0.34, 0.07, 0.30, TX_FUR, body_c(wing));
                    bx(&mut bt, sgn * 0.14, hover + 0.34, 0.05,
                       0.12, 0.28, 0.08, TX_FUR, body_c(c));
                    bx(&mut bt, sgn * 0.11, hover + 0.08, 0.26,
                       0.09, 0.09, 0.05, TX_WALL_WHITE,
                       Color::new(1.9, 0.4, 0.4, 1.0));
                }
                bx(&mut bt, 0.0, hover, 0.0, 0.44, 0.50, 0.52,
                   TX_FUR, body_c(c));
                bx(&mut bt, 0.0, hover - 0.12, 0.28, 0.26, 0.20, 0.14,
                   TX_FUR, body_c(Color::new(0.85, 0.65, 0.70, 1.0)));
            }
            MON_JELLY => {
                // kubah tembus cahaya + tentakel bergoyang
                let hover = 0.72 + (fr.time * 4.0 + x).sin() * 0.10;
                let c = Color::new(0.55, 0.80, 1.15, 0.82);
                bx(&mut bt, 0.0, hover, 0.0, 0.72, 0.55, 0.72,
                   TX_SLIME, body_c(c));
                bx(&mut bt, 0.0, hover + 0.34, 0.0, 0.50, 0.24, 0.50,
                   TX_WALL_WHITE,
                   body_c(Color::new(0.75, 0.92, 1.25, 0.85)));
                for k in 0..5 {
                    let lx = -0.28 + k as f32 * 0.14;
                    let sway = (fr.time * 5.0 + k as f32).sin() * 0.08;
                    bx(&mut bt, lx + sway, hover - 0.48, 0.0,
                       0.09, 0.55, 0.09, TX_WALL_WHITE,
                       body_c(Color::new(0.65, 0.85, 1.2, 0.8)));
                }
                for sgn in [-1.0f32, 1.0] {
                    bx(&mut bt, sgn * 0.14, hover + 0.05, 0.38,
                       0.09, 0.12, 0.05, TX_ROCK, eye);
                }
            }
            MON_PONGGO => {
                // kuyang Gorontalo (preview ponggo.png): kepala
                // pucat melayang, rambut hitam panjang dua sisi,
                // mata amber (merah saat enrage), untaian usus
                // pita merah bergelombang di bawah leher
                let hover = 1.55 + (fr.time * 3.2 + x).sin() * 0.12;
                let enrage = hp * 10 <= max_hp * 3;
                let skin = Color::new(1.55, 1.38, 1.18, 1.0);
                let skin_d = Color::new(1.15, 0.95, 0.82, 1.0);
                let hair = Color::new(0.30, 0.22, 0.48, 1.0);
                let hair_d = Color::new(0.18, 0.13, 0.32, 1.0);
                let gut = Color::new(1.35, 0.38, 0.42, 1.0);
                let gut_d = Color::new(0.85, 0.22, 0.32, 1.0);
                // untaian usus: 4 pita segmen bergelombang
                for k in 0..4 {
                    let lx0 = -0.30 + k as f32 * 0.20;
                    for seg in 0..6 {
                        let sway = (fr.time * 4.5 + k as f32 * 1.7
                            + seg as f32 * 0.8).sin() * 0.09
                            * (1.0 + seg as f32 * 0.25);
                        bx(&mut bt, lx0 + sway,
                           hover - 0.55 - seg as f32 * 0.20,
                           -0.05 - seg as f32 * 0.03,
                           0.13, 0.22, 0.13, TX_WALL_WHITE,
                           body_c(if seg % 2 == 0 { gut }
                                  else { gut_d }));
                    }
                }
                // rambut belakang + sisi panjang bergelombang
                bx(&mut bt, 0.0, hover + 0.05, -0.22, 0.78, 1.05,
                   0.30, TX_WALL_WHITE, body_c(hair_d));
                for sgn in [-1.0f32, 1.0] {
                    for seg in 0..4 {
                        let sway = (fr.time * 3.8 + seg as f32)
                            .sin() * 0.05;
                        bx(&mut bt, sgn * 0.42 + sway,
                           hover - 0.10 - seg as f32 * 0.30, 0.02,
                           0.24, 0.34, 0.44, TX_WALL_WHITE,
                           body_c(if seg % 2 == 0 { hair }
                                  else { hair_d }));
                    }
                }
                // kepala pucat berlapis (dagu meruncing)
                bx(&mut bt, 0.0, hover + 0.18, 0.05, 0.62, 0.72,
                   0.58, TX_WALL_WHITE, body_c(skin));
                bx(&mut bt, 0.0, hover - 0.28, 0.08, 0.44, 0.28,
                   0.48, TX_WALL_WHITE, body_c(skin_d));
                // poni belah tengah
                bx(&mut bt, 0.0, hover + 0.52, 0.16, 0.66, 0.24,
                   0.46, TX_WALL_WHITE, body_c(hair));
                // mata menyala + mulut
                for sgn in [-1.0f32, 1.0] {
                    bx(&mut bt, sgn * 0.17, hover + 0.22, 0.36,
                       0.13, 0.20, 0.06, TX_WALL_WHITE,
                       if enrage { Color::new(2.2, 0.35, 0.30, 1.0) }
                       else { Color::new(2.2, 1.45, 0.40, 1.0) });
                }
                bx(&mut bt, 0.0, hover - 0.18, 0.34,
                   if state == SlimeState::Windup { 0.30 }
                   else { 0.20 },
                   if state == SlimeState::Windup { 0.26 }
                   else { 0.07 },
                   0.06, TX_WALL_WHITE,
                   Color::new(0.75, 0.18, 0.28, 1.0));
                // anting emas + pita leher merah
                bx(&mut bt, -0.48, hover - 0.05, 0.10, 0.08, 0.16,
                   0.08, TX_GOLDTRIM,
                   Color::new(2.0, 1.6, 0.5, 1.0));
                bx(&mut bt, 0.0, hover - 0.46, 0.05, 0.40, 0.12,
                   0.40, TX_WALL_WHITE, body_c(gut_d));
            }
            _ => {}
        }
        if mon.elite { // mahkota emas penanda elite
            for k in -1..=1 {
                bx(&mut bt, k as f32 * 0.22, hgt / sc + 0.34, 0.0,
                   0.14, 0.22, 0.14, TX_GOLDTRIM,
                   Color::new(2.0, 1.6, 0.5, 1.0));
            }
        }
        // bar HP di atas kepala bila terluka / elite / boss
        if hp < max_hp || mon.elite || matches!(mon.kind, MON_BOSS | MON_PONGGO) {
            let bw = 0.95 * sc;
            let by = if mon.kind == MON_PONGGO { 3.35 } else { hgt + 0.62 * sc };
            let frac = (hp as f32 / max_hp.max(1) as f32).clamp(0.0, 1.0);
            bt.quad([vec3(x - bw / 2.0, by, z + 0.30),
                     vec3(x + bw / 2.0, by, z + 0.30),
                     vec3(x + bw / 2.0, by + 0.13, z + 0.30),
                     vec3(x - bw / 2.0, by + 0.13, z + 0.30)],
                    TX_ROCK, Color::new(0.12, 0.12, 0.16, 1.0));
            bt.quad([vec3(x - bw / 2.0, by + 0.02, z + 0.31),
                     vec3(x - bw / 2.0 + bw * frac, by + 0.02, z + 0.31),
                     vec3(x - bw / 2.0 + bw * frac, by + 0.11, z + 0.31),
                     vec3(x - bw / 2.0, by + 0.11, z + 0.31)],
                    TX_WALL_WHITE,
                    if mon.elite || matches!(mon.kind, MON_BOSS | MON_PONGGO) {
                        Color::new(1.9, 1.45, 0.4, 1.0)
                    } else { Color::new(0.45, 1.5, 0.5, 1.0) });
        }
        if state == SlimeState::Alert {
            bang_cubes(&mut bt, x, z, hgt + 0.28, 1.0,
                       Color::new(1.9, 1.5, 0.3, 1.0));
        }
        if state == SlimeState::Windup {
            // telegraph ancang-ancang: cincin oranye berdenyut di
            // tanah + busur arah ke pemain (bahasa sama seperti 2D)
            let pulse = 1.0 + (fr.time * 10.0).sin() * 0.12;
            ring_cubes(&mut bt, pos, 0.10, 1.05 * sc * pulse, 0.13,
                       TX_WALL_WHITE,
                       Color::new(2.0, 1.05, 0.35, 1.0));
            let to_p = (g.player.hero_pos[leader] - pos)
                .normalize_or_zero();
            arc_cubes(&mut bt, pos, 0.16, 1.45 * sc,
                      to_p.y.atan2(to_p.x), 0.55, 0.15,
                      TX_WALL_WHITE,
                      Color::new(2.2, 1.25, 0.4, 1.0), 8);
        }
        if burn_t > 0.0 {
            // terbakar panah api: lidah api oranye/kuning
            // berdenyut di badan, terbaca di malam hari
            for k in 0..5 {
                let ph = fr.time * 9.0 + k as f32 * 1.7;
                cube_at(&mut bt,
                    vec3(x + (k as f32 - 2.0) * 0.16 * sc,
                         hgt * 0.75 + ph.sin().abs() * 0.22,
                         z + ((k * 37) % 3) as f32 * 0.12 - 0.12),
                    0.17, TX_WALL_WHITE,
                    if k % 2 == 0 {
                        Color::new(2.2, 1.05, 0.30, 1.0)
                    } else {
                        Color::new(2.3, 1.85, 0.60, 1.0)
                    });
            }
        }
        if cue_mark_t > 0.0 {
            // cue parry sinkron denting: cincin emas menyusut +
            // "!" besar; f sama persis dengan renderer 2D
            let f = 1.0 - (cue_mark_t / PARRY_CUE_LEAD).clamp(0.0, 1.0);
            let rad = (64.0 - 30.0 * f) * sc / T;
            ring_cubes(&mut bt, pos, 0.95, rad, 0.15,
                       TX_WALL_WHITE,
                       Color::new(2.1, 1.75, 0.65, 1.0));
            ring_cubes(&mut bt, pos, 0.95, rad * 0.78, 0.09,
                       TX_WALL_WHITE, Color::new(2.0, 2.0, 2.0, 1.0));
            bang_cubes(&mut bt, x, z, hgt + 0.55, 1.35 - 0.35 * f,
                       Color::new(2.1, 1.95, 1.55, 1.0));
            for k in 0..4 { // tick kardinal cincin cue
                let ta = k as f32 * std::f32::consts::FRAC_PI_2
                    + fr.time * 2.0;
                cube_at(&mut bt,
                        vec3(x + ta.cos() * rad * 1.18, 0.95,
                             z + ta.sin() * rad * 1.18),
                        0.13, TX_GOLDTRIM, WHITE);
            }
        }
        if root_t > 0.0 { // akar Tanah mencengkeram kaki
            for k in 0..6 {
                let a2 = k as f32 * std::f32::consts::TAU / 6.0;
                cube_at(&mut bt,
                        vec3(x + a2.cos() * size * 0.55, 0.16,
                             z + a2.sin() * size * 0.55),
                        0.20, TX_WOOD,
                        Color::new(1.15, 0.82, 0.48, 1.0));
            }
            ring_cubes(&mut bt, pos, 0.10, size * 0.62, 0.10,
                       TX_WOOD, Color::new(1.0, 0.72, 0.42, 1.0));
        }
        if slow_t > 0.0 { // bintang slow salib berputar
            let sa = fr.time * 5.0;
            for k in 0..4 {
                let a2 = sa + k as f32 * std::f32::consts::FRAC_PI_2;
                cube_at(&mut bt,
                        vec3(x + a2.cos() * 0.22, hgt + 0.42,
                             z + a2.sin() * 0.22),
                        0.11, TX_WALL_WHITE,
                        Color::new(0.9, 1.7, 2.2, 1.0));
            }
            cube_at(&mut bt, vec3(x, hgt + 0.42, z), 0.14,
                    TX_WALL_WHITE, Color::new(1.8, 2.0, 2.2, 1.0));
        }
    }
    // proyektil: kubus kecil bercahaya (panah cokelat, orb ungu,
    // pendamping emas) di ketinggian dada
    let shots: Vec<(Vec2, Vec2, bool, bool, u8, u8, bool)> =
        join3(&w.shot, &w.pos, &w.vel)
            .map(|(_, s, p, v)| (p.0, v.0, s.magic, s.ally, s.power,
                                 s.element, s.main))
            .collect();
    for (pos, vel, magic, ally, power, elem_b, main_orb) in shots {
        if !ent_vis(pos) { continue; }
        bt.y_off = ground_y(pos);
        let (x, z) = (pos.x / T, pos.y / T);
        let d = vel.normalize_or_zero();
        if magic { orb3d(&mut bt, pos, vel, elem_b, main_orb, fr.time);
        } else { // panah: poros + mata baja + jejak (volley emas)
            let tint = if ally {
                Color::new(2.0, 1.6, 0.5, 1.0)
            } else if power == 4 {
                Color::new(2.1, 1.0, 0.40, 1.0) // poros api
            } else { Color::new(1.3, 1.05, 0.8, 1.0) };
            let len = if power > 0 { 0.95 } else { 0.62 };
            beam_cubes(&mut bt,
                       vec3(x - d.x * len, 1.16, z - d.y * len),
                       vec3(x, 1.16, z), 0.075, TX_WOOD, tint);
            cube_at(&mut bt, vec3(x + d.x * 0.10, 1.16, z + d.y * 0.10),
                    0.13, TX_WALL_WHITE, Color::new(1.7, 1.8, 1.95, 1.0));
            if ally { // jejak volley pendamping terbaca emas
                beam_cubes(&mut bt,
                           vec3(x - d.x * 1.5, 1.16, z - d.y * 1.5),
                           vec3(x - d.x * len, 1.16, z - d.y * len),
                           0.06, TX_WALL_WHITE,
                           Color::new(2.0, 1.6, 0.5, 0.8));
            }
        }
    }
    bt
}

fn draw_world_combat_vfx(g: &mut Game, fr: &Frame, wc: &WorldCam,
                         mut bt: B) {
    let leader = g.player.leader;
    let (focus, cam_yaw) = (wc.focus, wc.cam_yaw);
    let tex = g.settings.tex.texture();
    // ---- Fase 4: efek tempur voxel (slash/tombak/panah/sihir/
    // parry/block/dash/partikel/cincin/petir), timing dari state
    // yang sama dengan 2D: slash, skill_t, bow_draw_t, parry_t,
    // blocking, dash_ghosts, partikel + cincin ECS ----
    {
        let lpos = g.player.hero_pos[leader];
        bt.y_off = ground_y(lpos);
        let ldir = g.player.hero_dir[leader];
        let base_ang = ldir.y.atan2(ldir.x);
        if g.combat.slash > 0.0 && g.progress.weapon <= 1 {
            let a = (g.combat.slash / g.combat.slash_dur).min(1.0);
            if g.progress.weapon == 1 {
                // garis tusuk per langkah combo: panjang = reach
                // hitbox tabel, warna tier (Rage = merah api),
                // bentuk khas silang/putaran/jatuhan/arus/naga.
                // Terjang: garis ujung tombak sepanjang kapsul.
                let st = spear_step_data(g.guard.swing_step);
                let glow = if g.guard.counter_swing {
                    Color::new(2.4, 1.85, 0.72, 1.0)
                } else if g.guard.rage_t > 0.0 {
                    Color::new(2.35, 0.82, 0.35, 1.0)
                } else if st.shape == 8 || st.shape == 2 {
                    Color::new(2.35, 1.45, 0.42, 1.0)
                } else {
                    Color::new(st.col.0 * 1.9, st.col.1 * 1.9,
                               st.col.2 * 1.9, 1.0)
                };
                let p = 1.0 - a;
                let (amt, env) = swing_curve(p);
                let reach = if g.guard.spear_dash {
                    SPEAR_DASH_TIP + SPEAR_DASH_TIP_RADIUS
                } else { spear_reach(g.guard.swing_step,
                                     g.combat.melee_spear_mode) };
                // Terjang: ujung kapsul penuh sejak frame cast
                let ext = if g.guard.spear_dash { reach / T }
                    else { reach / T
                        * (0.35 + 0.65
                           * ((amt + 0.22) / 1.34).clamp(0.0, 1.0)) };
                if env > 0.05 {
                    let y = 1.02 + souls_spear_combo_lift(
                        g.guard.swing_step, p,
                        ((amt + 0.22) / 1.34).clamp(0.0, 1.0)) * 0.65
                        + g.player.jump_z[leader];
                    let from = vec3(lpos.x / T + ldir.x * 0.7, y,
                                    lpos.y / T + ldir.y * 0.7);
                    let to = vec3(lpos.x / T + ldir.x * ext, y,
                                  lpos.y / T + ldir.y * ext);
                    let thick = 0.11 + (g.guard.swing_step as f32 * 0.012).min(0.08);
                    if spear_partizan(g.guard.swing_step, g.combat.melee_spear_mode)
                        && !g.guard.spear_dash {
                        // Partizan 2H sweep: pita sabit ash-steel melengkung sesuai hitbox sapu
                        arc_cubes(&mut bt, lpos, y, reach / T * 0.90,
                                  base_ang + (0.5 - p) * 1.45 * st.sign,
                                  0.78, 0.16, TX_WALL_WHITE, glow, 16);
                        arc_cubes(&mut bt, lpos, y + 0.07, reach / T * 0.82,
                                  base_ang + (0.5 - p) * 1.45 * st.sign,
                                  0.52, 0.08, TX_WALL_WHITE,
                                  Color::new(1.75, 1.82, 1.92, 1.0), 12);
                    } else if st.shape == 5 && !g.guard.spear_dash
                        && g.combat.melee_spear_mode != SPEAR_MODE_POKE {
                        ring_cubes(&mut bt, lpos, 1.0 + g.player.jump_z[leader],
                                   reach / T, 0.14, TX_WALL_WHITE, glow);
                    } else {
                        // Wind-wake ramping mengekor mata tombak
                        beam_cubes(&mut bt, from, to, thick,
                                   TX_WALL_WHITE, glow);
                        beam_cubes(&mut bt, from, to, thick * 0.48,
                                   TX_WALL_WHITE,
                                   Color::new(1.75, 1.82, 1.92, 1.0));
                        let tip_w = vec2(to.x * T, to.z * T);
                        ring_cubes(&mut bt, tip_w, y, 0.30 + p * 0.16,
                                   0.055, TX_GEM, glow);
                        if g.guard.spear_dash {
                            ring_cubes(&mut bt, vec2((from.x + to.x) * 0.5 * T,
                                                     (from.z + to.z) * 0.5 * T),
                                       y, 0.40, 0.07, TX_GOLDTRIM, glow);
                            for k in 0..4 {
                                let t = 0.2 + k as f32 * 0.22;
                                let sa = p * 9.0 + k as f32 * 1.57;
                                let sp = from + (to - from) * t + vec3(
                                    -ldir.y * sa.cos() * 0.24,
                                    sa.sin() * 0.24,
                                    ldir.x * sa.cos() * 0.24);
                                cube_at(&mut bt, sp, 0.08, TX_EMBER, glow);
                            }
                            let bh = SPEAR_DASH_RADIUS / T;
                            let back = ((1.0 - g.guard.dash_t
                                / DASH_TIME).clamp(0.0, 1.0) * 90.0
                                + SPEAR_DASH_RADIUS) / T;
                            for sgn in [-1.0f32, 1.0] {
                                let off = vec3(-ldir.y * sgn * bh,
                                               0.02,
                                               ldir.x * sgn * bh);
                                beam_cubes(&mut bt,
                                    vec3(lpos.x / T - ldir.x * back,
                                         0.30,
                                         lpos.y / T - ldir.y * back)
                                        + off,
                                    vec3(lpos.x / T + ldir.x * bh,
                                         0.30,
                                         lpos.y / T + ldir.y * bh)
                                        + off, 0.045, TX_WALL_WHITE,
                                    Color::new(glow.r, glow.g,
                                               glow.b, 0.55));
                            }
                        }
                        let half = if g.guard.spear_dash {
                            SPEAR_DASH_TIP_RADIUS
                        } else { spear_sweep_width(
                            g.guard.swing_step,
                            g.combat.melee_spear_mode) } / T;
                        for sgn in [-1.0f32, 1.0] {
                            let off = vec3(-ldir.y * sgn * half,
                                           0.08 * sgn,
                                           ldir.x * sgn * half);
                            beam_cubes(&mut bt, from + off,
                                       to + off, 0.04,
                                       TX_WALL_WHITE,
                                       Color::new(glow.r, glow.g,
                                                  glow.b, 0.78));
                        }
                    }
                    match st.shape {
                        3 if !g.guard.spear_dash => {
                            // Angin Timur: garis kembar sejajar
                            for sgn in [-1.0f32, 1.0] {
                                let off = vec3(-ldir.y * sgn * 0.55,
                                               0.22 * sgn,
                                               ldir.x * sgn * 0.55);
                                beam_cubes(&mut bt, from + off,
                                           to + off, 0.09,
                                           TX_WALL_WHITE, glow);
                            }
                        }
                        4 if !g.guard.spear_dash => {
                            // Silang Bambu: garis kedua membentuk X
                            let side = vec3(-ldir.y, 0.0, ldir.x);
                            beam_cubes(&mut bt,
                                from - side * 1.1
                                    + vec3(0.0, 0.55, 0.0),
                                to + side * 0.4
                                    - vec3(0.0, 0.55, 0.0),
                                0.12, TX_WALL_WHITE, glow);
                            beam_cubes(&mut bt,
                                from + side * 1.1
                                    - vec3(0.0, 0.55, 0.0),
                                to - side * 0.4
                                    + vec3(0.0, 0.55, 0.0),
                                0.12, TX_WALL_WHITE, glow);
                        }
                        6 if !g.guard.spear_dash => {
                            // Jatuh Langit: balok vertikal + cincin hantam tanah
                            beam_cubes(&mut bt,
                                vec3(to.x, 2.5, to.z),
                                vec3(to.x, 0.2, to.z),
                                0.15, TX_WALL_WHITE, glow);
                            ring_cubes(&mut bt,
                                lpos + ldir * ext * T, 0.18 + g.player.jump_z[leader],
                                0.90, 0.11, TX_EMBER, glow);
                        }
                        7 if !g.guard.spear_dash => {
                            // Arus Danau: busur gelombang tanah
                            // setengah sudut = atan(lebar/reach)
                            // supaya ujung busur = tepi hitbox
                            arc_cubes(&mut bt, lpos, 0.18,
                                      st.reach / T - 0.08, base_ang,
                                      0.26, 0.12, TX_WALL_WHITE,
                                      glow, 20);
                        }
                        8 if !g.guard.spear_dash => {
                            // Naga Petir: garis surai + kepala + cincin petir emas
                            for sgn in [-1.0f32, 1.0] {
                                let off = vec3(-ldir.y * sgn * 0.5,
                                               0.28,
                                               ldir.x * sgn * 0.5);
                                beam_cubes(&mut bt, from + off,
                                           to + off * 0.4, 0.10,
                                           TX_WALL_WHITE, glow);
                            }
                            cube_at(&mut bt, to, 0.42,
                                    TX_WALL_WHITE, glow);
                            cube_at(&mut bt,
                                    to + vec3(ldir.x * 0.3, 0.05,
                                              ldir.y * 0.3),
                                    0.26, TX_GOLDTRIM, WHITE);
                            ring_cubes(&mut bt, vec2(to.x * T, to.z * T), y,
                                       0.58, 0.10, TX_GOLDTRIM,
                                       Color::new(2.4, 1.7, 0.52, 1.0));
                        }
                        _ => {}
                    }
                }
            } else {
                // busur slash menonjol per langkah combo: warna
                // tier, 4 ghost arc, inti putih, bentuk khas
                // (silang/putaran/jatuhan/gelombang/mahkota)
                let st = combo_step_data(g.guard.swing_step);
                let glow = if g.guard.counter_swing {
                    Color::new(2.4, 1.85, 0.72, 1.0)
                } else if g.guard.sword_buff_t[1] > 0.0 {
                    Color::new(1.45, 1.05, 2.25, 1.0)
                } else if st.shape == 5 || st.shape == 7 {
                    Color::new(2.35, 1.25, 0.42, 1.0)
                } else {
                    Color::new(st.col.0 * 1.9, st.col.1 * 1.9,
                               st.col.2 * 1.9, 1.0)
                };
                let (rad, sweep, sign) = if g.guard.thrust {
                    (THRUST_REACH, 0.28, 1.0) // koridor sempit
                } else if g.guard.twohand {
                    (st.reach, twohand_sweep(st.sweep), st.sign)
                } else { (st.reach, st.sweep, st.sign) };
                let y_arc = match st.shape {
                    0 => 0.82 + 0.44 * (1.0 - a),
                    1 | 3 => 1.38 - 0.56 * (1.0 - a),
                    2 | 4 | 6 => 0.94,
                    _ => 1.62 - 1.18 * (1.0 - a),
                } + if st.shape == 6 { 0.0 }
                    else { g.player.jump_z[leader] };
                if g.guard.thrust {
                    // garis koridor tusuk + tepi sempit
                    let p = (1.0 - a).clamp(0.0, 1.0);
                    let ext = (0.25 + 0.75
                        * souls_thrust_pose(p, 0.0).sweep
                            .clamp(0.0, 1.0))
                        * THRUST_REACH / T;
                    let from = vec3(lpos.x / T + ldir.x * 0.5,
                                    1.08 + g.player.jump_z[leader],
                                    lpos.y / T + ldir.y * 0.5);
                    let to = vec3(lpos.x / T + ldir.x * ext,
                                  from.y,
                                  lpos.y / T + ldir.y * ext);
                    beam_cubes(&mut bt, from, to, 0.13,
                               TX_WALL_WHITE, glow);
                    beam_cubes(&mut bt, from, to, 0.06,
                               TX_WALL_WHITE,
                               Color::new(2.0, 2.0, 2.0, 1.0));
                    for sgn in [-1.0f32, 1.0] {
                        let off = vec3(-ldir.y * sgn
                                           * THRUST_HALF_W / T,
                                       0.0,
                                       ldir.x * sgn
                                           * THRUST_HALF_W / T);
                        beam_cubes(&mut bt, from + off, to + off,
                                   0.045, TX_WALL_WHITE,
                                   Color::new(glow.r * 0.6,
                                              glow.g * 0.6,
                                              glow.b * 0.6, 1.0));
                    }
                    // cincin kejut ujung tusuk Piercing Fang + ember spiral
                    let tip2 = vec2(to.x * T, to.z * T);
                    ring_cubes(&mut bt, tip2, from.y, 0.42 + p * 0.25,
                               0.085, TX_GEM,
                               Color::new(1.3, 2.0, 2.4, 0.95));
                    for k in 0..4 {
                        let t = 0.2 + k as f32 * 0.22;
                        let sa = p * 9.0 + k as f32 * 1.57;
                        let sp = from + (to - from) * t + vec3(
                            -ldir.y * sa.cos() * 0.22,
                            sa.sin() * 0.22,
                            ldir.x * sa.cos() * 0.22);
                        cube_at(&mut bt, sp, 0.085, TX_EMBER,
                                Color::new(1.2, 1.85, 2.35, 1.0));
                    }
                }
                for ghost in (0..4).rev() {
                    if g.guard.thrust { break; }
                    let gp = (1.0 - a - ghost as f32 * 0.13).max(0.0);
                    let gsw = souls_sword_combo_pose(gp, g.guard.swing_step).sweep;
                    let gamt = gsw * 1.34 - 0.22;
                    let genv = (gp * std::f32::consts::PI).sin()
                        .clamp(0.0, 1.0);
                    if genv <= 0.05 { continue; }
                    let ga = 1.0 - ((gamt + 0.22) / 1.34).clamp(0.0, 1.0);
                    let off = (sign * (-sweep / 2.0
                        + (1.0 - ga) * sweep + sweep / 8.0))
                        .clamp(-(sweep / 2.0 - sweep / 7.0),
                               sweep / 2.0 - sweep / 7.0);
                    let mid = base_ang + off;
                    let fade = genv * (1.0 - ghost as f32 * 0.26);
                    let thick = 0.16 + (g.guard.swing_step as f32 * 0.014).min(0.08);
                    arc_cubes(&mut bt, lpos, y_arc, rad / T - thick / 2.0, mid,
                              sweep / 7.0, thick, TX_WALL_WHITE,
                              Color::new(glow.r * 0.78 * fade, glow.g * 0.80 * fade,
                                         glow.b * 0.84 * fade, 1.0), 12);
                    arc_cubes(&mut bt, lpos, y_arc + 0.08,
                              rad / T * 0.90, mid,
                              sweep / 9.0, thick * 0.48, TX_WALL_WHITE,
                              Color::new(1.65 * fade, 1.72 * fade,
                                         1.82 * fade, 1.0), 10);
                    if g.guard.twohand || st.shape >= 5 {
                        arc_cubes(&mut bt, lpos, y_arc - 0.10,
                                  rad / T * 0.78, mid,
                                  sweep / 7.5, thick * 0.36, TX_EMBER,
                                  Color::new(glow.r * 0.55 * fade,
                                             glow.g * 0.45 * fade,
                                             glow.b * 0.35 * fade, 1.0), 8);
                    }
                    if st.shape == 3 && ghost == 0 {
                        arc_cubes(&mut bt, lpos, y_arc + 0.42,
                                  rad / T * 0.94,
                                  base_ang + (-sign * (-sweep / 2.0
                                      + (1.0 - ga) * sweep))
                                      .clamp(-(sweep / 2.0 - sweep / 8.0),
                                             sweep / 2.0 - sweep / 8.0),
                                  sweep / 8.0, thick * 0.72,
                                  TX_WALL_WHITE,
                                  Color::new(glow.r * 0.85, glow.g * 0.85, glow.b * 0.85, 1.0),
                                  10);
                    }
                    if ghost == 0 {
                        for k in 0..4 {
                            let sa = base_ang + (off + sweep / 8.0
                                + k as f32 * 0.16)
                                .clamp(-sweep / 2.0, sweep / 2.0);
                            cube_at(&mut bt,
                                    vec3(lpos.x / T
                                         + sa.cos() * rad / T * 0.94,
                                         y_arc + k as f32 * 0.11,
                                         lpos.y / T
                                         + sa.sin() * rad / T * 0.94),
                                    0.085, if k % 2 == 0 { TX_EMBER } else { TX_BLADE },
                                    Color::new(1.65, 1.45, 1.05, 1.0));
                        }
                    }
                }
                if 1.0 - a >= 0.35 { match st.shape {
                    4 => ring_cubes(&mut bt, lpos, 0.95, rad / T * 0.92,
                                    0.13, TX_WALL_WHITE, glow),
                    5 => { // garis jatuhan vertikal + retak tanah Souls
                        let p0 = vec3(lpos.x / T + ldir.x * (rad / T - 0.07),
                                      2.3, lpos.y / T + ldir.y * (rad / T - 0.07));
                        let p1 = vec3(p0.x, 0.25, p0.z);
                        beam_cubes(&mut bt, p0, p1, 0.14,
                                   TX_WALL_WHITE, glow);
                        ring_cubes(&mut bt, lpos + ldir * (rad - 4.0),
                                   0.18, 0.95, 0.11, TX_EMBER, glow);
                    }
                    6 => arc_cubes(&mut bt, lpos, 0.22, rad / T - 0.05,
                                   base_ang, sweep / 2.0, 0.10,
                                   TX_WALL_WHITE, glow, 20),
                    7 => { // mahkota: busur tanah = hitbox + cincin kepala
                        arc_cubes(&mut bt, lpos, 0.20, rad / T - 0.07,
                                  base_ang, sweep / 2.0, 0.14,
                                  TX_GOLDTRIM, glow, 24);
                        ring_cubes(&mut bt, lpos, 1.95, 0.55,
                                   0.09, TX_GOLDTRIM, glow);
                    }
                    _ => {}
                } }
            }
        }
        if g.guard.bow_draw_t > 0.0 {
            // garis bidik = arah auto-aim yang sama dengan saat
            // lepas (musuh terkunci), bukan sekadar arah hadap
            let step0 = combo_step_for(g.guard.combo_step,
                                       g.guard.combo_t,
                                       g.progress.level);
            let aim = aim_direction_mode(g.settings.cam_mode,
                outdoor_candidates(g.world.interior.is_some(),
                join3(&g.entities.world.ai, &g.entities.world.pos,
                      &g.entities.world.vel)
                    .filter(|(e, _, _, _)| g.entities.world
                        .health.get_or_default(*e).hp > 0)
                    .map(|(e, _, p, v)| { let fb = g.entities
                        .world.feedback.get_or_default(e);
                        (p.0, v.0, aim_speed_factor(fb.slow, fb.root_t)) })
                    .chain(g.world.villagers.iter()
                        .filter(|v| v.state >= 5)
                        .map(|v| (v.pos, v.dir * 60.0,
                            aim_speed_factor(v.slow,
                                             v.root_t))))),
                lpos - vec2(0.0, 14.0), ldir,
                bow_speed_c(g.guard.bow_draw_t, g.guard.bow_class)
                    * bow_step_data(step0).speed_mult,
                    BOW_AIM_RANGE, BOW_AIM_DOT,
                cam_shoulder_off2(cam_yaw,
                                  g.settings.cam_mode));
            let ldir = attack_dir(aim, lpos - vec2(0.0, 14.0),
                                  g.combat.lock_pos);
            let f = bow_pull_curve_c(g.guard.bow_draw_t, g.guard.bow_class);
            let ay = 1.10 + g.player.jump_z[leader];
            let from = vec3(lpos.x / T + ldir.x * 0.8, ay,
                            lpos.y / T + ldir.y * 0.8);
            let to = vec3(lpos.x / T + ldir.x * (2.5 + 4.5 * f), ay,
                          lpos.y / T + ldir.y * (2.5 + 4.5 * f));
            beam_cubes(&mut bt, from, to, 0.055, TX_WALL_WHITE,
                       Color::new(1.6, 1.7, 1.4 + f, 0.85));
            // garis kipas langkah berikut: sudut sama dengan
            // panah yang akan lepas (hitbox=visual)
            let step = combo_step_for(g.guard.combo_step,
                                      g.guard.combo_t,
                                      g.progress.level);
            let bst = bow_step_data(step);
            let base_ang = ldir.y.atan2(ldir.x);
            // warna ambang: redup <0,35, tier >=0,35, putih penuh
            let acol = if g.guard.bow_fire_t > 0.0 {
                Color::new(2.1, 1.0, 0.40, 0.9)
            } else if g.guard.bow_draw_t >= bow_class_data(g.guard.bow_class).draw_full {
                Color::new(2.0, 2.0, 2.0, 0.95)
            } else if g.guard.bow_draw_t >= bow_class_data(g.guard.bow_class).seed {
                Color::new(bst.col.0 * 1.8, bst.col.1 * 1.8,
                           bst.col.2 * 1.8, 0.9)
            } else {
                Color::new(bst.col.0 * 0.9, bst.col.1 * 0.9,
                           bst.col.2 * 0.9, 0.7)
            };
            for i in 0..bst.arrows {
                let a = base_ang + bow_arrow_angle(step, i);
                let ad = vec2(a.cos(), a.sin());
                // garis terpotong dinding seperti panah asli
                let len_u = (2.5 + 4.5 * f) * T;
                let from_u = lpos + ad * 25.0;
                let end_u = match proj_wall_t(from_u,
                                              lpos + ad * len_u) {
                    Some(wt) => from_u + ad * (len_u - 25.0) * wt,
                    None => lpos + ad * len_u,
                };
                beam_cubes(&mut bt,
                    vec3(from_u.x / T, ay, from_u.y / T),
                    vec3(end_u.x / T, ay, end_u.y / T),
                    0.04, TX_WALL_WHITE, acol);
            }
            if proj_wall_t(lpos, lpos + ldir * (80.0 + 140.0 * f))
                .is_none() {
                ring_cubes(&mut bt, lpos + ldir * (80.0 + 140.0 * f),
                           0.35, 0.30, 0.07, TX_WALL_WHITE,
                           Color::new(2.0, 1.7, 0.6, 1.0));
            }
        }
        if g.progress.state == State::Play
            && (g.guard.parry_t > 0.0 || g.guard.blocking) {
            // busur guard selebar kerucut depan; bubble sihir untuk
            // mage/Hana, tameng kotak untuk Muse + pedang
            let (half, rad, col) = if g.guard.blocking {
                (1.75, 46.0 / T, Color::new(1.9, 1.55, 0.75, 1.0))
            } else {
                (1.0, 40.0 / T, Color::new(1.1, 1.85, 2.2, 1.0))
            };
            arc_cubes(&mut bt, lpos, 1.02 + g.player.jump_z[leader], rad, base_ang, half,
                      0.16, TX_SHIELD, col, 16);
            arc_cubes(&mut bt, lpos, 1.34 + g.player.jump_z[leader], rad * 0.97, base_ang,
                      half * 0.92, 0.09, TX_GOLDTRIM,
                      Color::new(col.r, col.g, col.b, 1.0), 14);
            arc_cubes(&mut bt, lpos, 0.45 + g.player.jump_z[leader], rad * 0.94, base_ang,
                      half, 0.09, TX_WALL_WHITE,
                      Color::new(col.r * 0.75, col.g * 0.75,
                                 col.b * 0.75, 1.0), 14);
            if g.progress.weapon == 3 || leader == 1 {
                for (yy, rr) in [(0.35 + g.player.jump_z[leader], 0.80),
                             (1.55 + g.player.jump_z[leader], 0.80)] {
                    ring_cubes(&mut bt, lpos, yy, rr, 0.08,
                               TX_WALL_WHITE,
                               Color::new(1.0, 1.6, 2.1, 0.85));
                }
            }
            if leader == 0 && g.progress.weapon == 0 && g.guard.blocking {
                let c = vec3(lpos.x / T + ldir.x * 0.62,
                             1.0 + g.player.jump_z[leader],
                             lpos.y / T + ldir.y * 0.62);
                let side = vec2(-ldir.y, ldir.x);
                bt.quad([vec3(c.x - side.x * 0.42, 0.35, c.z - side.y * 0.42),
                         vec3(c.x + side.x * 0.42, 0.35, c.z + side.y * 0.42),
                         vec3(c.x + side.x * 0.42, 1.55, c.z + side.y * 0.42),
                         vec3(c.x - side.x * 0.42, 1.55, c.z - side.y * 0.42)],
                        TX_SHIELD, Color::new(1.15, 1.25, 1.6, 1.0));
                cube_at(&mut bt, c, 0.20, TX_ACCENT_MAROON,
                        Color::new(1.7, 1.35, 0.5, 1.0));
            }
        }
        // aura buff pedang: cincin + rune mengorbit (Tameng cyan-emas,
        // Anti-Sihir ungu-perak); tetap jalan walau senjata diganti
        if g.progress.state == State::Play {
            draw_sword_buff_aura(&mut bt, lpos, g.player.jump_z[leader],
                                 fr.time, g.guard.sword_buff_t);
            if g.guard.bow_fire_t > 0.0 {
                // aura Api: cincin oranye selama buff aktif
                ring_cubes(&mut bt, lpos, 0.18, 1.05, 0.10,
                           TX_WALL_WHITE,
                           Color::new(2.2, 1.05, 0.35, 0.9));
                ring_cubes(&mut bt, lpos, 0.95, 0.85, 0.07,
                           TX_WALL_WHITE,
                           Color::new(2.2, 1.45, 0.55, 0.85));
            }
            if g.progress.weapon == 3 {
                // aura elemen mage & sabit Carian Slicer (H2 / H3)
                let ec = element_col(g.guard.mage_element);
                let ecol = Color::new(ec.0 * 1.4, ec.1 * 1.45,
                                      ec.2 * 1.55, 0.90);
                ring_cubes(&mut bt, lpos, 0.14, 0.86, 0.065,
                           TX_GEM, ecol);
                let atk_p = if g.combat.slash > 0.0 && g.combat.slash_dur > 0.0 {
                    1.0 - (g.combat.slash / g.combat.slash_dur).min(1.0)
                } else { -1.0 };
                let (sl_on, sl_ang, sl_alpha) = mage_slicer_phase(
                    atk_p, g.mage_cast_progress(), g.guard.swing_step);
                if sl_on && sl_alpha > 0.05 {
                    let y_sl = 1.02 + (-sl_ang * 0.35) + g.player.jump_z[leader];
                    arc_cubes(&mut bt, lpos, y_sl, 1.45,
                              base_ang + sl_ang * 0.65, 0.85, 0.14,
                              TX_GEM, Color::new(ecol.r * sl_alpha,
                                                 ecol.g * sl_alpha,
                                                 ecol.b * sl_alpha, 1.0), 14);
                }
                if g.guard.mage_cast_kind != MAGE_CAST_NONE {
                    let ch = souls_mage_pose(
                        g.mage_cast_progress(),
                        g.guard.mage_cast_kind,
                        g.guard.mage_cast_element,
                        g.guard.twohand_blend).sweep;
                    ring_cubes(&mut bt, lpos, 0.52 + ch * 0.45,
                               1.32 - ch * 0.72, 0.06,
                               TX_GEM, ecol);
                }
                for k in 0..3 {
                    let a = fr.time * 2.4
                        + k as f32 * std::f32::consts::TAU / 3.0;
                    cube_at(&mut bt,
                            vec3(lpos.x / T + a.cos() * 0.86,
                                 0.55 + (a * 2.0).sin() * 0.15,
                                 lpos.y / T + a.sin() * 0.86),
                            0.085, TX_GEM, ecol);
                }
            }
            draw_rage_aura(&mut bt, lpos, g.player.jump_z[leader],
                           fr.time, g.guard.rage_t, g.progress.weapon);
        }
        if g.progress.state == State::Play && g.guard.guard_break_t > 0.0 {
            for i in 0..3 { // bintang pusing guard break
                let a = fr.time * 7.0 + i as f32 * std::f32::consts::TAU / 3.0;
                cube_at(&mut bt,
                        vec3(lpos.x / T + a.cos() * 0.62, 2.05,
                             lpos.y / T + a.sin() * 0.62),
                        0.17, TX_ACCENT_MAROON,
                        Color::new(2.1, 1.75, 0.6, 1.0));
            }
        }
        let w = &g.entities.world;
        draw_fx_rings_particles(&mut bt, w);
        if g.progress.fish_state != FishState::Idle
            && g.progress.state == State::Play {
            // pelampung + tali pancing voxel di permukaan air
            bt.y_off = 0.0;
            let hand = vec3(lpos.x / T + ldir.x * 0.4,
                            ground_y(lpos) + 1.25,
                            lpos.y / T + ldir.y * 0.4);
            let bob = vec3(g.progress.bobber.x / T,
                           water_y_tile(
                               (g.progress.bobber.x / T).floor() as i32,
                               (g.progress.bobber.y / T).floor() as i32)
                               + 0.12,
                           g.progress.bobber.y / T);
            beam_cubes(&mut bt, hand, bob, 0.035, TX_WALL_WHITE, WHITE);
            cube_at(&mut bt, bob + vec3(0.0, 0.08, 0.0), 0.20,
                    TX_ACCENT_MAROON, Color::new(2.0, 0.55, 0.5, 1.0));
            bt.y_off = bob.y - 0.12;
            ring_cubes(&mut bt, g.progress.bobber, 0.06,
                       0.45 + (fr.time * 2.4).fract() * 0.5, 0.05,
                       TX_WATER, Color::new(1.4, 1.8, 2.1, 1.0));
        }
    }
    bt.y_off = 0.0;
    // lapisan alam/desa hidup Codixel (api/air/angin/daun/dll)
    nature_fx(&mut bt, g, fr, focus);
    bt.y_off = 0.0;
    // satu mesh entitas atlas tekstur (orang voxel + efek +
    // skirt): renderer menggabungkan batch se-texture sampai
    // kapasitas Conf, depth test menentukan urutan gambar
    g.settings.render3d.last_verts += bt.v.len();
    if !bt.v.is_empty() {
        let mesh = Mesh::new(std::mem::take(&mut bt.v),
                          std::mem::take(&mut bt.i),
                          Some(tex.clone()));
        draw_mesh(&mesh);
        (bt.v, bt.i) = mesh.into_buffers();
    }
    g.settings.render3d.scratch_bt = bt;
    if wc.mat.is_some() { gl_use_default_material(); }
    set_default_camera();
}

fn draw_world_overlays(g: &mut Game, fr: &Frame, wc: &WorldCam) {
    let leader = g.player.leader;
    let (wi, cam_pos, cam_target) = (wc.wi, wc.cam_pos, wc.cam_target);
    let hour = clock_hour(g.world.clock);
    // berkas god-ray matahari pagi/senja + wash golden-hour tipis (sebelum label/HUD)
    let gra = cinematic_godray_alpha(hour, wi);
    if gra > 0.005 {
        let (sw, sh) = (screen_width(), screen_height());
        let sp = ((hour - 5.0) / 14.2).clamp(0.0, 1.0);
        let bearing = std::f32::consts::FRAC_PI_2 - sp * std::f32::consts::PI;
        if let Some(sx) = sky_screen_x_fov(
            bearing, wc.cam_yaw, sw, fr.aspect, cam_fovy_kick(g)) {
            let sy = sh * (0.36 - (sp * std::f32::consts::PI).sin() * 0.24);
            let warm = (1.0 - (sp - 0.5).abs() * 2.0).clamp(0.0, 1.0);
            let (rc, gc, bc) = (1.0, 0.78 + warm * 0.16, 0.44 + warm * 0.36);
            draw_rectangle(0.0, 0.0, sw, sh * 0.38,
                           Color::new(rc, gc, bc, (gra * 0.32).min(0.06)));
            for k in 0..5 {
                let pulse = 0.75 + 0.25 * (fr.time * 0.45 + k as f32 * 1.3).sin();
                let spread = (k as f32 - 2.0) * (sw * 0.15)
                    + (sx - sw * 0.5) * 0.25;
                let w_bot = sw * (0.065 + (k % 2) as f32 * 0.03);
                draw_triangle(
                    vec2(sx, sy),
                    vec2(sx + spread - w_bot, sh),
                    vec2(sx + spread + w_bot, sh),
                    Color::new(rc, gc, bc, gra * (0.28 + 0.05 * k as f32) * pulse),
                );
            }
        }
    }
    // tint malam koheren jam dunia (label/HUD sesudahnya tetap
    // terbaca; pijar lampu/api menembus gelap)
    let na = night_alpha(hour);
    if na > 0.01 {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
                       Color::new(0.03, 0.04, 0.14, na));
    }
    // tanah basah + garis hujan + kilat petir (2D sesudah
    // tint malam, sebelum label/HUD supaya teks tetap tajam).
    // Garis deterministik hash+jam: jatuh cepat, miring ikut
    // angin cuaca (badai paling miring), cap RAIN_STREAK_CAP.
    {
        let rain_amt = rain_amount(wi);
        if rain_amt > 0.0 {
            let (sw, sh) = (screen_width(), screen_height());
            draw_rectangle(0.0, 0.0, sw, sh,
                Color::new(0.10, 0.13, 0.20, rain_amt * 0.17));
            let wind = weather_wind(wi, wind_gust(fr.time));
            // miring hujan ikut yaw kamera: menatap selatan
            // angin layar berbalik, menatap timur/barat tegak
            let slant = (6.0 + wind * 30.0)
                * g.player.cam_yaw_s.cos(); // px per garis
            let len = 13.0 + rain_amt * 13.0;
            let speed = 810.0; // konstan: time*speed(wi) teleport
            for i in 0..rain_streak_count(wi) {
                let h = hash2(i as i32 * 131, i as i32 * 57);
                let x0 = (h % 997) as f32 / 997.0 * (sw + 80.0)
                    - 40.0;
                let fall = (fr.time * speed
                    + (h >> 10) as f32 % 613.0)
                    .rem_euclid(sh + 60.0) - 30.0;
                let a = (0.16 + rain_amt * 0.30
                    * (0.6 + (h % 40) as f32 / 100.0))
                    * splash_onset_scale(rain_amt);
                draw_line(x0, fall, x0 + slant, fall + len,
                          2.0, Color::new(0.72, 0.82, 0.95, a));
            }
        }
        // kilat hanya saat jam maju: pause/dialog/judul
        // clock beku = flash membeku menyala di layar
        let flash = if weather_advances(
            g.progress.state == State::Play, fr.dt) {
            lightning_flash(g.world.seed, g.world.clock, wi)
        } else { 0.0 };
        if flash > 0.01 {
            draw_rectangle(0.0, 0.0, screen_width(),
                screen_height(),
                Color::new(0.85, 0.90, 1.0, flash * 0.34));
        }
    }
    // ---- label terproyeksi (overlay 2D di atas 3D): nama NPC,
    // TOKO, Q quest/escort, callout pendamping, COUNTER, kilat
    // parry. game-ui-ux: teks tajam, latar kontras, tidak menutup
    // tombol (HUD digambar sesudahnya oleh pemanggil) ----
    {
        let ls = (17.0 * fr.s).max(13.0);
        let dark_bg = Color::new(0.10, 0.09, 0.16, 0.78);
        for (i, &(nx, ny)) in NPCS.iter().enumerate() {
            let pos = vec2(nx as f32 * T + 16.0, (ny + 1) as f32 * T);
            if (pos - g.player.hero_pos[leader]).length() < 15.0 * T {
                label_at(cam_pos, cam_target, cam_fovy_kick(g),
                         vec3(pos.x / T, ground_y(pos) + 2.05, pos.y / T),
                         NPC_NAMES[i], ls, WHITE, dark_bg);
                if fr.near_npc == Some(i) {
                    label_at(cam_pos, cam_target, cam_fovy_kick(g),
                             vec3(pos.x / T, ground_y(pos) + 2.55, pos.y / T),
                             "!", ls * 1.5,
                             Color::new(0.91, 0.71, 0.30, 1.0), dark_bg);
                }
            }
        }
        for shop in &g.world.shops {
            let c = vec2((shop.x as f32 + shop.w as f32 / 2.0) * T,
                         (shop.y + shop.h) as f32 * T);
            if (c - g.player.hero_pos[leader]).length() < 42.0 * T {
                label_at(cam_pos, cam_target, cam_fovy_kick(g),
                         vec3(c.x / T, ground_y_tile(shop.x, shop.y)
                              + shop.wall_h + shop.roof_h + 0.9,
                              c.y / T),
                         "TOKO", ls, Color::new(0.91, 0.71, 0.30, 1.0),
                         dark_bg);
            }
        }
        // label lokasi aktif bernama saat dekat (pasar/masjid/
        // kolam/sawah/plaza): pemain tahu tempat ini hidup
        for poi in &g.world.pois {
            let c = vec2(poi.tile.0 as f32 * T + 16.0,
                         poi.tile.1 as f32 * T + 16.0);
            if (c - g.player.hero_pos[leader]).length() < 30.0 * T {
                label_at(cam_pos, cam_target, cam_fovy_kick(g),
                         vec3(c.x / T, ground_y(c) + 3.1, c.y / T),
                         &poi.name, ls,
                         Color::new(1.0, 0.95, 0.75, 1.0),
                         Color::new(0.16, 0.28, 0.14, 0.82));
            }
        }
        // nama warga aktif saat dekat + penanda bisa disapa
        for (vi, v) in g.world.villagers.iter().enumerate() {
            if (v.pos - g.player.hero_pos[leader]).length() < 14.0 * T {
                label_at(cam_pos, cam_target, cam_fovy_kick(g),
                         vec3(v.pos.x / T, ground_y(v.pos) + 2.12, v.pos.y / T),
                         RESIDENT_NAMES[v.name % RESIDENT_NAMES.len()], ls, WHITE, dark_bg);
                if fr.near_villager == Some(vi) {
                    label_at(cam_pos, cam_target, cam_fovy_kick(g),
                             vec3(v.pos.x / T, ground_y(v.pos) + 2.62, v.pos.y / T),
                             "!", ls * 1.5,
                             Color::new(0.91, 0.71, 0.30, 1.0), dark_bg);
                }
            }
        }
        if let Some(q) = g.progress.quest {
            let qt = if matches!(q.kind, QUEST_VISIT | QUEST_ESCORT) {
                q.target
            } else { q.giver };
            let ready = quest_ready_at_giver(&q, g.progress.bahan,
                                             g.progress.ikan);
            let bob = (fr.time * 4.0).sin() * 0.18;
            label_at(cam_pos, cam_target, cam_fovy_kick(g),
                     vec3(qt.0 as f32 + 0.5, ground_y_tile(qt.0, qt.1) + 3.4 + bob, qt.1 as f32 + 0.5),
                     "Q", ls * 1.35, WHITE,
                     if ready { Color::new(0.85, 0.62, 0.12, 0.92) }
                     else { Color::new(0.38, 0.22, 0.62, 0.92) });
        }
        if let Some(e) = g.world.escort {
            label_at(cam_pos, cam_target, cam_fovy_kick(g),
                     vec3(e.pos.x / T, ground_y(e.pos) + 2.15, e.pos.y / T),
                     &format!("Q {}", RESIDENT_NAMES[e.name]), ls,
                     WHITE, Color::new(0.30, 0.18, 0.55, 0.88));
        }
        if g.companion.callout_t > 0.0
            && g.progress.state == State::Play {
            let f = 1 - leader;
            label_at(cam_pos, cam_target, cam_fovy_kick(g),
                     vec3(g.player.hero_pos[f].x / T, ground_y(g.player.hero_pos[f]) + 2.35,
                          g.player.hero_pos[f].y / T),
                     &g.companion.callout, ls,
                     Color::new(0.16, 0.14, 0.20, 1.0),
                     Color::new(1.0, 0.98, 0.92, 0.94));
        }
        if g.progress.state == State::Play && g.guard.counter_t > 0.0 {
            let pulse = 1.0 + (fr.time * 10.0).sin() * 0.12;
            label_at(cam_pos, cam_target, cam_fovy_kick(g),
                     vec3(g.player.hero_pos[leader].x / T, ground_y(g.player.hero_pos[leader]) + 2.45,
                          g.player.hero_pos[leader].y / T),
                     "COUNTER!", ls * 1.3 * pulse,
                     Color::new(0.91, 0.71, 0.30, 1.0), dark_bg);
        }
        if g.progress.fish_state == FishState::Bite
            && g.progress.state == State::Play {
            label_at(cam_pos, cam_target, cam_fovy_kick(g),
                     vec3(g.progress.bobber.x / T,
                          ground_y(g.progress.bobber) + 0.85,
                          g.progress.bobber.y / T),
                     "!", ls * 1.7, Color::new(0.91, 0.71, 0.30, 1.0),
                     dark_bg);
        }
        // marker lock-on soulslike: belah ketupat emas di
        // target (boss lebih besar), bukan crosshair melee
        if let Some(lp) = g.combat.lock_pos {
            let p = vec3(lp.x / T,
                         ground_y(lp) + if g.combat.lock_boss {
                             2.6 } else { 1.9 },
                         lp.y / T);
            if let Some(sp) = project_point_fov(
                    cam_pos, cam_target,
                    p, screen_width(), screen_height(),
                    cam_fovy_kick(g)) {
                let r = ls * if g.combat.lock_boss {
                    0.85 } else { 0.6 };
                let col = Color::new(1.0, 0.85, 0.35, 1.0);
                draw_line(sp.x, sp.y - r, sp.x + r * 0.7, sp.y,
                          3.0, col);
                draw_line(sp.x + r * 0.7, sp.y, sp.x, sp.y + r,
                          3.0, col);
                draw_line(sp.x, sp.y + r, sp.x - r * 0.7, sp.y,
                          3.0, col);
                draw_line(sp.x - r * 0.7, sp.y, sp.x, sp.y - r,
                          3.0, col);
                draw_circle(sp.x, sp.y, 3.0, col);
            }
        }
        if g.guard.parry_fx_t > 0.0 { // kilat parry (waktu nyata)
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
                Color::new(1.0, 0.95, 0.80,
                           0.20 * (g.guard.parry_fx_t / 0.30)));
        }
    }
}


// interior 3D Fase 5: ruangan voxel cutaway (dinding selatan
// rendah), penghuni/pedagang voxel, hero + senjata, label
// nama + "!" + Keluar terproyeksi. Aturan masuk/keluar/save sama
// persis; escort menunggu di luar (tidak digambar di sini).
// Mengembalikan nama ruangan untuk HUD pemanggil.
pub(crate) fn draw_interior_3d(g: &mut Game, fr: &Frame) -> &'static str {
    let Some(interior) = g.world.interior.clone() else { return "" };
    let resident = if interior.floor == 1 {
        g.world.resident_up
    } else { g.world.resident };
    let shop = resident.map_or(false, |r| r.shop);
    let leader = g.player.leader;
    // fokus ikut elevasi tangga terhalus: naik/turun tingkat
    // kamera ikut, hero tidak keluar frame/clip undakan
    g.settings.render3d.cam_y = cam_y_step(
        g.settings.render3d.cam_y,
        ground_y(g.player.hero_pos[leader]), fr.raw_dt);
    let focus = vec3((g.player.hero_pos[leader].x / T)
                         .clamp(1.0, interior.w as f32 - 1.0),
                     g.settings.render3d.cam_y,
                     (g.player.hero_pos[leader].y / T)
                         .clamp(1.0, interior.h as f32 - 1.0));
    // TPS interior: yaw bebas, jarak 3,2 m, pivot dada+bahu,
    // pull-in dinding/perabot min 0,55 m + lift dinding +
    // potong segmen akhir sama luar ruangan.
    // Orbit Lama interior: yaw +-70, pitch 30..58, 10,93 m.
    let cam_mode = cam_mode_clamp(g.settings.cam_mode);
    let tps = cam_is_tps(cam_mode);
    let (cam_yaw, cam_pitch, cam_desired) = cam_effective_mode(
        g.player.cam_yaw_s, g.player.cam_pitch_s, true,
        cam_mode);
    g.player.cam_pitch_eff = cam_pitch;
    let focus_h = cam_focus_h(cam_mode, true);
    let pivot_full = focus + vec3(0.0, focus_h, 0.0)
        + cam_shoulder_vec(cam_yaw, cam_mode,
                           cam_desired, cam_desired);
    let ray_origin = if tps { pivot_full } else { focus };
    let cam_want = cam_pull_in(cam_desired,
        cam_min_dist(cam_mode, true),
        cam_first_hit_interior(&interior, ray_origin, cam_yaw,
                               cam_pitch, cam_desired, shop));
    g.player.cam_dist_s = cam_dist_step_int(g.player.cam_dist_s,
        cam_want, fr.raw_dt)
        .clamp(cam_min_dist(cam_mode, true), cam_desired);
    let cam_target = focus + vec3(0.0, focus_h, 0.0)
        + cam_shoulder_vec(cam_yaw, cam_mode,
                           g.player.cam_dist_s, cam_desired);
    let cam_pos = interior_cam_lift(&interior, cam_target
        + cam_offset(cam_yaw, cam_pitch, g.player.cam_dist_s)
        - if tps { Vec3::ZERO } else { vec3(0.0, 0.5, 0.0) },
        shop);
    // TPS pitch rendah tidak menembus lantai ruangan
    let cam_pos = if tps {
        vec3(cam_pos.x, cam_pos.y.max(focus.y + 0.35),
             cam_pos.z)
    } else { cam_pos };
    // segmen pivot->kamera akhir (sesudah lift lantai)
    // masih menembus dinding/perabot dekat: potong ke
    // sebelum penghalang lantai 0,55 m, sama luar ruangan
    // (dulu interior hanya pull-in awal + lift, kamera
    // bisa berakhir di dalam partisi). Orbit Lama: lift
    // dinding lama dipertahankan apa adanya.
    let cam_pos = if tps {
        let seg = cam_pos - ray_origin;
        let seg_len = seg.length();
        if seg_len > 0.6 {
            let hit = cam_first_hit_interior(&interior,
                ray_origin, cam_yaw,
                (seg.y / seg_len).asin(), seg_len, shop);
            match hit {
                Some(h) if h < seg_len - CAM_RAY_MARGIN => {
                    let d = (h - CAM_RAY_MARGIN)
                        .clamp(0.55, seg_len);
                    let cut = ray_origin + seg * (d / seg_len);
                    vec3(cut.x, cut.y.max(focus.y + 0.35),
                         cut.z)
                }
                _ => cam_pos,
            }
        } else { cam_pos }
    } else { cam_pos };
    clear_background(Color::new(0.10, 0.08, 0.14, 1.0));
    set_camera(&Camera3D {
        position: cam_pos,
        target: cam_target,
        up: vec3(0.0, 1.0, 0.0),
        fovy: cam_fovy_kick(g).to_radians(),
        z_near: CAM_Z_NEAR,
        z_far: 80.0,
        ..Default::default()
    });
    let mat = g.settings.render3d.material();
    if let Some(m) = &mat {
        m.set_uniform("cam_pos", [cam_pos.x, cam_pos.y, cam_pos.z]);
        m.set_uniform("fog_color", [0.10, 0.08, 0.14]);
        m.set_uniform("fog_range", [60.0, 120.0]); // tanpa fog di dalam
        // interior: atap menahan matahari (shadow_strength 0,
        // tidak bocor), cahaya jendela lemah menurut jam +
        // ambient hangat ruangan + titik lampu/obor pemimpin.
        let hour_i = clock_hour(g.world.clock);
        let nf_i = night_factor(hour_i);
        let win = 0.38 * (1.0 - nf_i) + 0.05;
        m.set_uniform("shadow_center", [focus.x, focus.y, focus.z]);
        m.set_uniform("time", [fr.time, nf_i]);
        m.set_uniform("shadow_params", [0.0, 1.0, 512.0, 2.0]);
        m.set_uniform("cascade_params",
                      [1.0, CASCADE_OVERLAP, SHADOW_DEPTH_BIAS,
                       SHADOW_NORMAL_BIAS]);
        let leader_i = g.player.leader;
        let hp_i = g.player.hero_pos[leader_i];
        let hd_i = g.player.hero_dir[leader_i];
        let torch_i = g.progress.tool_equipped == 3;
        let flick_i = 0.92 + 0.08 * (fr.time * 11.0).sin();
        let pk = (if torch_i { 0.85 } else { 0.42 }) * flick_i;
        let lamp_pos = [hp_i.x / T, focus.y + 1.6, hp_i.y / T];
        let mut points_i = [PointLight::OFF; MAX_POINT_LIGHTS];
        points_i[0] = PointLight::new(
            lamp_pos, [1.0, 0.68, 0.38], pk, 13.0);
        let spot_i = if torch_i {
            let sd = vec3(hd_i.x, -0.22, hd_i.y)
                .normalize_or_zero();
            SpotLight::new(lamp_pos, [sd.x, sd.y, sd.z],
                [1.0, 0.70, 0.40], 0.30 * flick_i, 12.0,
                0.42, 0.74)
        } else { SpotLight::OFF };
        m.set_light_rig(LightRig {
            directional: DirectionalLight {
                direction_to_light: [-0.45, 0.82, -0.35],
                color: [win, win * 0.92,
                        win * (0.78 + nf_i * 0.3)],
                illuminance: 1.0, shadow_enabled: false,
                shadow_strength: 0.0,
                shadow_depth_bias: SHADOW_DEPTH_BIAS,
                shadow_normal_bias: SHADOW_NORMAL_BIAS },
            ambient: AmbientLight {
                sky_color: [0.54, 0.48, 0.40],
                ground_color: [0.38, 0.32, 0.26],
                brightness: 1.0 },
            points: points_i, spot: spot_i,
            exposure: exposure_from_ev100(14.8),
        });
        gl_use_material(m);
    }
    let tex = g.settings.tex.texture();
    let bd = interior.building;
    let room_key = (g.world.seed, bd.x, bd.y, bd.w, bd.h, bd.kind,
                    shop, interior.floor);
    if g.settings.render3d.room.as_ref().map_or(true, |(k, _)| *k != room_key) {
        let data = interior_mesh(&interior, shop);
        g.settings.render3d.room = Some((room_key, Mesh::new(
            data.vertices, data.indices,
            Some(tex.clone()))));
    }
    g.settings.render3d.last_chunks = 1;
    if let Some((_, room)) = &g.settings.render3d.room {
        g.settings.render3d.last_verts = room.vertices.len();
        draw_mesh(room);
    }
    let mut bt = std::mem::replace(&mut g.settings.render3d.scratch_bt, B::new());
    bt.clear();
    if let Some(r) = resident {
        let rt = if interior.floor == 1 {
            interior.upper_resident_tile()
        } else { interior.resident_tile(r.shop) };
        let pos = vec2(rt.0 as f32 * T + 16.0,
                       (rt.1 + 1) as f32 * T - 4.0);
        let talk = g.progress.state == State::Talk || g.settings.shop_open;
        voxel_person(&mut bt, pos, vec2(0.0, 1.0),
                     npc_style_v(r.sprite, r.role, r.node),
                     PersonPose { time: fr.time, talk,
                                  work: if r.shop { 3 } else { 6 },
                                  ..Default::default() },
                     0.96, 1.0);
    }
    for f in [1 - leader, leader] {
        let dir = g.player.hero_dir[f];
        let weapon = if f == leader { g.progress.weapon }
            else if f == 0 { 2 } else { 3 };
        let moving = g.player.anim_speed[f] > 0.22;
        // pose tempur pemimpin sama luar ruangan: combo/Terjang/
        // cast terbaca di interior (badan + senjata), skill menang
        let (atk, skill) = if f == leader {
            skill_pose_priority(g.combat.slash, g.combat.slash_dur,
                                g.guard.skill_t)
        } else if g.companion.comp_atk > 0.0 {
            ((1.0 - g.companion.comp_atk / 0.16).clamp(0.0, 1.0),
             -1.0)
        } else { (-1.0, -1.0) };
        let guard_i = f == leader
            && (g.guard.parry_t > 0.0 || g.guard.blocking
                || (weapon == 1 && g.combat.slash > 0.0
                    && g.combat.melee_spear_mode
                        == SPEAR_MODE_POKE));
        let dash_i = if f == leader { g.guard.dash_t > 0.0 }
                     else { g.companion.dash_t > 0.0 };
        let preview_i = f == leader && mage_preview_visible(
            weapon, atk, skill, g.combat.cooldown,
            g.guard.skill_t, g.guard.blocking,
            g.guard.block_recover, g.guard.dash_t,
            g.guard.guard_break_t, false,
            mage_preview_hidden(g));
        let combo_step = if f == leader && ((weapon == 2
                && g.guard.bow_draw_t > 0.0) || preview_i) {
            combo_step_for(g.guard.combo_step, g.guard.combo_t,
                           g.progress.level)
        } else if f == leader { g.guard.swing_step } else { 0 };
        bt.alpha_mul = hero_close_alpha(g.player.cam_dist_s,
                                        cam_mode);
        let (move_dot, move_side) = move_dot_side(
            if f == leader { g.player.vel }
            else { g.player.follower_vel }, dir);
        voxel_person(&mut bt, g.player.hero_pos[f], dir,
                     hero_style(f, g.progress.outfit_sel[f]),
                     PersonPose { walk: g.player.hero_walk[f], moving,
                                  weapon: weapon as i8,
                                  combo: combo_step,
                                  atk, skill, guard: guard_i,
                                  dash: dash_i,
                                  time: fr.time,
                                  bow_draw: if f == leader {
                                      g.guard.bow_draw_t
                                  } else { 0.0 },
                                  bow_class: if f == leader {
                                      g.guard.bow_class
                                  } else { 0 },
                                  jump: g.player.jump_z[f],
                                  speed: g.player.anim_speed[f],
                                  move_dot, move_side,
                                  recoil: if f == leader && guard_i {
                                      souls_recoil(
                                          g.player.hurt_t[f],
                                          g.guard.block_brute)
                                  } else { 0.0 },
                                  twohand: if f == leader
                                      && weapon != 2 {
                                      g.guard.twohand_blend
                                  } else { 0.0 },
                                  mage_cast: if f == leader
                                      && weapon == 3 {
                                      g.mage_cast_progress()
                                  } else { -1.0 },
                                  mage_kind: if f == leader
                                      && weapon == 3 {
                                      g.guard.mage_cast_kind
                                  } else { 255 },
                                  mage_element: if f == leader
                                      && weapon == 3 {
                                      g.guard.mage_cast_element
                                  } else { 255 },
                                  thrust: f == leader
                                      && g.guard.thrust,
                                  broken: if f == leader {
                                      (g.guard.guard_break_t
                                       / GUARD_BREAK_T)
                                          .clamp(0.0, 1.0)
                                  } else { 0.0 },
                                  dash_p: if dash_i {
                                      1.0 - (if f == leader {
                                          g.guard.dash_t
                                      } else {
                                          g.companion.dash_t })
                                          / DASH_TIME
                                  } else { -1.0 },
                                  jump_v: g.player.jump_v[f],
                                  land: g.player.land_t[f],
                                  turn: g.player.turn_lean[f],
                                  ..Default::default() },
                     1.0, 1.0);
        let preview = preview_i;
        weapon3d(&mut bt, g.player.hero_pos[f], dir, weapon,
                 atk, skill, guard_i,
                 if f == leader { g.guard.bow_draw_t } else { 0.0 },
                 fr.time, g.player.jump_z[f], combo_step,
                 f == leader && g.guard.bow_fire_t > 0.0,
                 if f == leader && weapon == 3 {
                     g.guard.mage_element
                 } else { 255 }, preview,
                 g.player.hero_walk[f], moving, dash_i,
                 move_dot,
                 if f == leader && weapon != 2 {
                     g.guard.twohand_blend } else { 0.0 },
                 f == leader && g.guard.thrust,
                 if f == leader {
                     (g.guard.guard_break_t / GUARD_BREAK_T)
                         .clamp(0.0, 1.0)
                 } else { 0.0 },
                 if f == leader { g.guard.bow_class } else { 0 },
                 if f == leader && weapon == 3 {
                     g.mage_cast_progress() } else { -1.0 },
                 if f == leader && weapon == 3 {
                     g.guard.mage_cast_kind } else { 255 },
                 g.progress.weapon_up[weapon.min(3)],
                 if f == leader { g.combat.melee_variant }
                 else { VAR_NEUTRAL },
                 if f == leader { g.guard.sword_buff_t }
                 else { [0.0, 0.0] },
                 if f == leader { g.guard.rage_t } else { 0.0 });
        bt.alpha_mul = 1.0;
        if f == leader && g.progress.tool_equipped == 3 {
            let hp = g.player.hero_pos[f];
            bt.y_off = 0.0;
            let mut tn = 0usize;
            flame_fx(&mut bt, hp.x / T + dir.x * 0.35,
                     ground_y(hp) + 1.05, hp.y / T + dir.y * 0.35,
                     0.55, fr.time, 77, 0.8, 0.0, &mut tn, 64);
            glow_quad(&mut bt, hp.x / T, ground_y(hp) + 0.06,
                      hp.y / T, 3.2, Color::new(2.0, 1.45, 0.7, 0.4));
        }
        if f == leader && g.guard.bow_fire_t > 0.0 {
            let lpos = g.player.hero_pos[f];
            ring_cubes(&mut bt, lpos, 0.18, 1.05, 0.10,
                       TX_WALL_WHITE,
                       Color::new(2.2, 1.05, 0.35, 0.9));
            ring_cubes(&mut bt, lpos, 0.95, 0.85, 0.07,
                       TX_WALL_WHITE,
                       Color::new(2.2, 1.45, 0.55, 0.85));
        }
        if f == leader && g.progress.weapon == 3 {
            let lpos = g.player.hero_pos[f];
            let ec = element_col(g.guard.mage_element);
            ring_cubes(&mut bt, lpos, 0.14, 0.92, 0.09, TX_GEM,
                       Color::new(ec.0 * 1.8, ec.1 * 1.8,
                                  ec.2 * 1.8, 0.95));
        }
        if f == leader {
            draw_rage_aura(&mut bt, g.player.hero_pos[f], g.player.jump_z[f],
                           fr.time, g.guard.rage_t, g.progress.weapon);
        }
        if f == leader && g.combat.slash > 0.0
            && g.progress.weapon == 0 {
            // busur slash pedang interior sama luar ruangan
            let st = combo_step_data(g.guard.swing_step);
            let lpos = g.player.hero_pos[f];
            arc_cubes(&mut bt, lpos,
                      1.05 + g.player.jump_z[f], st.reach / T,
                      dir.y.atan2(dir.x), st.sweep / 2.0, 0.16,
                      TX_WALL_WHITE,
                      Color::new(st.col.0 * 1.9, st.col.1 * 1.9,
                                 st.col.2 * 1.9, 1.0), 14);
        }
        if f == leader {
            draw_sword_buff_aura(&mut bt, g.player.hero_pos[f],
                                 g.player.jump_z[f], fr.time,
                                 g.guard.sword_buff_t);
        }
        if f == leader && g.combat.slash > 0.0
            && g.progress.weapon == 1 && !g.guard.spear_dash {
            // garis tusuk / cincin Putaran interior = reach
            // hitbox langkah ini, warna tier (Rage merah)
            let st = spear_step_data(g.guard.swing_step);
            let lpos = g.player.hero_pos[f];
            let glow = if g.guard.rage_t > 0.0 {
                Color::new(2.1, 0.85, 0.45, 1.0)
            } else {
                Color::new(st.col.0 * 1.9, st.col.1 * 1.9,
                           st.col.2 * 1.9, 1.0)
            };
            let reach_i = spear_reach(g.guard.swing_step,
                                      g.combat.melee_spear_mode);
            if st.shape == 5
                && g.combat.melee_spear_mode != SPEAR_MODE_POKE {
                ring_cubes(&mut bt, lpos, 1.0 + g.player.jump_z[f],
                           reach_i / T, 0.16,
                           TX_WALL_WHITE, glow);
            } else {
                beam_cubes(&mut bt,
                           vec3(lpos.x / T + dir.x * 0.7, 1.05 + g.player.jump_z[f],
                                lpos.y / T + dir.y * 0.7),
                           vec3(lpos.x / T + dir.x * reach_i / T,
                                1.05 + g.player.jump_z[f],
                                lpos.y / T + dir.y * reach_i / T),
                           0.16, TX_WALL_WHITE, glow);
            }
        }
        if f == leader && g.guard.spear_dash {
            // garis ujung Terjang interior sepanjang kapsul tip
            let lpos = g.player.hero_pos[f];
            let ext = (SPEAR_DASH_TIP + SPEAR_DASH_TIP_RADIUS) / T;
            beam_cubes(&mut bt,
                       vec3(lpos.x / T + dir.x * 0.7, 1.05 + g.player.jump_z[f],
                            lpos.y / T + dir.y * 0.7),
                       vec3(lpos.x / T + dir.x * ext, 1.05 + g.player.jump_z[f],
                            lpos.y / T + dir.y * ext),
                       0.16, TX_WALL_WHITE,
                       Color::new(2.1, 0.85, 0.45, 1.0));
        }
    }
    // afterimage dash interior sama luar ruangan
    for &(gpos, gkind, gdir, age)
        in g.guard.dash_ghosts.iter() {
        let fade = (1.0 - age / 0.24).clamp(0.0, 1.0);
        voxel_person(&mut bt, gpos, gdir,
                     hero_style(gkind,
                                g.progress.outfit_sel[gkind]),
                     PersonPose { moving: true, dash: true,
                                  walk: fr.time * 9.0,
                                  time: fr.time,
                                  ..Default::default() },
                     0.7 + 0.3 * fade, 0.55);
    }
    if g.companion.dash_t > 0.0 {
        let f = 1 - leader;
        let back = g.player.hero_pos[f]
            - g.companion.dash_dir * 26.0;
        voxel_person(&mut bt, back, g.player.hero_dir[f],
                     hero_style(f, g.progress.outfit_sel[f]),
                     PersonPose { moving: true, dash: true,
                                  walk: fr.time * 9.0,
                                  time: fr.time,
                                  ..Default::default() },
                     0.92, 0.55);
    }
    // garis bidik kipas + busur guard interior sama luar ruangan
    {
        let lpos = g.player.hero_pos[leader];
        let ldir = g.player.hero_dir[leader];
        bt.y_off = ground_y(lpos);
        if g.guard.bow_draw_t > 0.0 {
            let f = bow_pull_curve_c(g.guard.bow_draw_t, g.guard.bow_class);
            let step = combo_step_for(g.guard.combo_step,
                                      g.guard.combo_t,
                                      g.progress.level);
            let bst = bow_step_data(step);
            let base_ang = ldir.y.atan2(ldir.x);
            let acol = if g.guard.bow_fire_t > 0.0 {
                Color::new(2.1, 1.0, 0.40, 0.9)
            } else if g.guard.bow_draw_t >= bow_class_data(g.guard.bow_class).draw_full {
                Color::new(2.0, 2.0, 2.0, 0.95)
            } else if g.guard.bow_draw_t >= bow_class_data(g.guard.bow_class).seed {
                Color::new(bst.col.0 * 1.8, bst.col.1 * 1.8,
                           bst.col.2 * 1.8, 0.9)
            } else {
                Color::new(bst.col.0 * 0.9, bst.col.1 * 0.9,
                           bst.col.2 * 0.9, 0.7)
            };
            let ay = 1.10 + g.player.jump_z[leader];
            for i in 0..bst.arrows {
                let a = base_ang + bow_arrow_angle(step, i);
                let ad = vec2(a.cos(), a.sin());
                let len_u = (2.5 + 4.5 * f) * T;
                let from_u = lpos + ad * 25.0;
                let end_u = match proj_wall_t(from_u,
                                              lpos + ad * len_u) {
                    Some(wt) => from_u + ad * (len_u - 25.0) * wt,
                    None => lpos + ad * len_u,
                };
                beam_cubes(&mut bt,
                    vec3(from_u.x / T, ay, from_u.y / T),
                    vec3(end_u.x / T, ay, end_u.y / T),
                    0.04, TX_WALL_WHITE, acol);
            }
        }
        if g.guard.parry_t > 0.0 || g.guard.blocking {
            let (half, rad, col) = if g.guard.blocking {
                (1.75, 46.0 / T, Color::new(1.9, 1.55, 0.75, 1.0))
            } else {
                (1.0, 40.0 / T, Color::new(1.1, 1.85, 2.2, 1.0))
            };
            arc_cubes(&mut bt, lpos,
                      1.02 + g.player.jump_z[leader], rad,
                      ldir.y.atan2(ldir.x), half, 0.16,
                      TX_SHIELD, col, 16);
        }
        bt.y_off = 0.0;
    }
    // proyektil interior (panah/orb): kubus bercahaya sama
    // luar ruangan, supaya tembakan di dalam rumah terlihat
    {
        let w = &g.entities.world;
        let shots: Vec<(Vec2, Vec2, bool, u8, u8, bool)> =
            join3(&w.shot, &w.pos, &w.vel)
                .map(|(_, sh, p, v)| (p.0, v.0, sh.magic, sh.power,
                                      sh.element, sh.main))
                .collect();
        for (pos, vel, magic, power, elem_b, main_orb) in shots {
            bt.y_off = ground_y(pos);
            let (x, z) = (pos.x / T, pos.y / T);
            let d = vel.normalize_or_zero();
            if magic {
                // bentuk elemen sama persis luar ruangan
                orb3d(&mut bt, pos, vel, elem_b, main_orb, fr.time);
            } else {
                let tint = if power == 4 {
                    Color::new(2.1, 1.0, 0.40, 1.0)
                } else { Color::new(1.3, 1.05, 0.8, 1.0) };
                beam_cubes(&mut bt,
                    vec3(x - d.x * 0.8, 1.16, z - d.y * 0.8),
                    vec3(x, 1.16, z), 0.075, TX_WOOD, tint);
                cube_at(&mut bt,
                    vec3(x + d.x * 0.10, 1.16, z + d.y * 0.10),
                    0.13, TX_WALL_WHITE,
                    Color::new(1.7, 1.8, 1.95, 1.0));
            }
        }
        bt.y_off = 0.0;
    }
    // cincin/partikel skill/switch/heal interior (koordinat
    // lokal ruangan, sama seperti proyektil di atas)
    draw_fx_rings_particles(&mut bt, &g.entities.world);
    if !bt.v.is_empty() {
        let mesh = Mesh::new(std::mem::take(&mut bt.v),
                          std::mem::take(&mut bt.i),
                          Some(tex));
        draw_mesh(&mesh);
        (bt.v, bt.i) = mesh.into_buffers();
    }
    g.settings.render3d.scratch_bt = bt;
    if mat.is_some() { gl_use_default_material(); }
    set_default_camera();
    // tint malam koheren jam dunia (label/HUD sesudahnya tetap
    // terbaca; pijar lampu/api menembus gelap)
    // interior malam: hangat lampu ruangan, bukan gelap biru
    // luar ruangan penuh (penghuni/perabot tetap terbaca)
    let na = night_alpha(clock_hour(g.world.clock)) * 0.38;
    if na > 0.01 {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
                       Color::new(0.10, 0.06, 0.10, na));
    }
    let ls = (17.0 * fr.s).max(13.0);
    let dark_bg = Color::new(0.10, 0.09, 0.16, 0.78);
    if let Some(r) = resident {
        let rt = if interior.floor == 1 {
            interior.upper_resident_tile()
        } else { interior.resident_tile(r.shop) };
        let pos = vec2(rt.0 as f32 * T + 16.0,
                       (rt.1 + 1) as f32 * T - 4.0);
        label_at(cam_pos, cam_target, cam_fovy_kick(g),
                 vec3(pos.x / T, ground_y(pos) + 2.05, pos.y / T),
                 RESIDENT_NAMES[r.name], ls, WHITE, dark_bg);
        if g.progress.state == State::Play && fr.near_resident.is_some() {
            label_at(cam_pos, cam_target, cam_fovy_kick(g),
                     vec3(pos.x / T, ground_y(pos) + 2.55, pos.y / T), "!",
                     ls * 1.5, Color::new(0.91, 0.71, 0.30, 1.0), dark_bg);
        }
    }
    if interior.floor == 0 {
        let mat_tile = interior.mat_tile();
        label_at(cam_pos, cam_target, cam_fovy_kick(g),
                 vec3(mat_tile.0 as f32 + 0.5, 2.5,
                      mat_tile.1 as f32 + 0.5),
                 "Keluar", ls, Color::new(1.0, 0.90, 0.70, 1.0),
                 dark_bg);
    }
    if let Some(st) = interior.stair_tile() {
        label_at(cam_pos, cam_target, cam_fovy_kick(g),
                 vec3(st.0 as f32 + 1.0, 2.6, st.1 as f32 + 0.5),
                 if interior.floor == 1 { "Tangga Turun" }
                 else { "Tangga Naik" },
                 ls, Color::new(1.0, 0.85, 0.55, 1.0), dark_bg);
    }
    match (interior.building.kind, resident, interior.floor) {
        (_, Some(r), _) if r.shop => "Warung Desa",
        (TK_CAMPUS, _, 1) => "Gedung Kampus Lantai 2",
        (TK_CAMPUS, _, _) => "Gedung Kampus",
        (TK_LANDMARK, _, 1) => "Masjid Lantai 2",
        (TK_LANDMARK, _, _) => "Masjid",
        _ => "Rumah Warga",
    }
}
