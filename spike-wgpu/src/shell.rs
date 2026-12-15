//! Logika murni shell wgpu/winit (fase 3 §13 ARCHITECTURE):
//! input bernama, save subset kompatibel format game utama,
//! mixer audio bus, glyph HUD, streaming chunk. Tanpa GPU/
//! window/device: semua dites unit. Gameplay sistem (combat,
//! NPC, quest, PCG dunia) BELUM migrasi — shell hanya membuktikan
//! rumah baru untuk window/input/HUD/audio/save di crate terpisah.
use std::collections::{HashMap, HashSet};

// ---------- input bernama ----------
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Btn { Attack, Dash, Skill, Mute, Save }
/// Alias fisik keyboard: W dan ArrowUp adalah dua tombol
/// berbeda untuk aksi yang sama. Melepas satu alias tidak
/// boleh membatalkan alias lain yang masih ditahan.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyAlias {
    UpW, UpArrow, DownS, DownArrow, LeftA, LeftArrow,
    RightD, RightArrow, ShiftLeft, ShiftRight,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Held { keys: u16 }
impl Held {
    pub fn set(&mut self, alias: KeyAlias, pressed: bool) {
        let bit = 1u16 << (alias as u16);
        if pressed { self.keys |= bit; } else { self.keys &= !bit; }
    }
    fn any(&self, a: KeyAlias, b: KeyAlias) -> bool {
        self.keys & ((1u16 << (a as u16)) | (1u16 << (b as u16))) != 0
    }
    pub fn sprint(&self) -> bool {
        self.any(KeyAlias::ShiftLeft, KeyAlias::ShiftRight)
    }
    /// Vektor gerak lokal kamera (x kanan, y maju), diagonal
    /// dinormalisasi supaya tidak lebih cepat.
    pub fn axis(&self) -> (f32, f32) {
        let x = self.any(KeyAlias::RightD, KeyAlias::RightArrow)
            as i32 as f32
            - self.any(KeyAlias::LeftA, KeyAlias::LeftArrow)
                as i32 as f32;
        let y = self.any(KeyAlias::UpW, KeyAlias::UpArrow)
            as i32 as f32
            - self.any(KeyAlias::DownS, KeyAlias::DownArrow)
                as i32 as f32;
        let l = (x * x + y * y).sqrt();
        if l > 1.0 { (x / l, y / l) } else { (x, y) }
    }
}
/// Sprint hanya dari Shift atau dorongan analog penuh
/// (joystick/stik > 0,92). Keyboard selalu bermagnitudo 1,
/// jadi magnitudo gabungan tidak boleh memicu sprint sendiri.
pub fn sprint_requested(shift: bool, touch: (f32, f32),
                        pad: (f32, f32)) -> bool {
    let full = |(x, y): (f32, f32)| {
        x.is_finite() && y.is_finite()
            && (x * x + y * y).sqrt() > 0.92
    };
    shift || full(touch) || full(pad)
}
/// Deadzone radial + rescale (sama input.rs game utama).
pub fn deadzone(x: f32, y: f32, dead: f32) -> (f32, f32) {
    if !(0.0..1.0).contains(&dead) || !x.is_finite() || !y.is_finite() {
        return (0.0, 0.0);
    }
    let mag = (x * x + y * y).sqrt();
    if mag <= dead { return (0.0, 0.0); }
    let s = ((mag - dead) / (1.0 - dead)).min(1.0) / mag;
    (x * s, y * s)
}

// Tata letak sentuh dalam koordinat ternormalisasi layar
// (x 0..1 kiri->kanan, y 0..1 atas->bawah). Satu sumber untuk
// hit-test DAN gambar HUD, jadi tombol yang terlihat = yang
// bisa ditekan. Radius dalam satuan y; x dikoreksi aspek.
pub const JOY_CENTER: (f32, f32) = (0.13, 0.74);
pub const JOY_RADIUS: f32 = 0.125;
pub fn button_layout() -> [(Btn, f32, f32, f32, &'static str); 5] {
    // (tombol, cx, cy, r, label) — kanan bawah + simpan kanan atas
    [(Btn::Attack, 0.90, 0.72, 0.075, "ATK"),
     (Btn::Dash, 0.80, 0.85, 0.062, "DSH"),
     (Btn::Skill, 0.80, 0.61, 0.062, "SKL"),
     (Btn::Mute, 0.69, 0.85, 0.050, "MUT"),
     (Btn::Save, 0.915, 0.10, 0.062, "SAVE")]
}
/// Aspek efektif HUD: layar sempit (portrait) di-clamp ke 1
/// supaya lingkaran tombol/joystick + teks tetap di dalam
/// layar; ultrawide ekstrem di-clamp ke 4. Gambar dan
/// hit-test WAJIB memakai nilai yang sama ini.
pub fn hud_aspect(aspect: f32) -> f32 {
    if aspect.is_finite() { aspect.clamp(1.0, 4.0) }
    else { 16.0 / 9.0 }
}
fn dist_norm(x: f32, y: f32, cx: f32, cy: f32, aspect: f32) -> f32 {
    let dx = (x - cx) * hud_aspect(aspect);
    let dy = y - cy;
    (dx * dx + dy * dy).sqrt()
}
pub fn button_at(x: f32, y: f32, aspect: f32) -> Option<Btn> {
    // Urutan gambar = urutan layout; yang digambar terakhir
    // paling atas, jadi hit-test berjalan terbalik (overlap
    // di aspek sempit mengenai tombol yang terlihat di atas).
    button_layout().iter().rev()
        .find(|(_, cx, cy, r, _)| dist_norm(x, y, *cx, *cy, aspect) <= *r)
        .map(|b| b.0)
}
pub fn in_joystick(x: f32, y: f32, aspect: f32) -> bool {
    // zona tangkap lebih besar dari gambar supaya jempol tidak
    // harus presisi; asal joystick tetap di pusat gambar
    dist_norm(x, y, JOY_CENTER.0, JOY_CENTER.1, aspect) <= JOY_RADIUS * 1.5
}
/// Gerbang rebuild HUD: teks status maks 10 Hz, perubahan
/// visual sentuh/aspek langsung, kunci sama tidak rebuild.
/// Kunci dihitung pemanggil (hash baris / keadaan sentuh).
#[derive(Default)]
pub struct HudGate {
    text_key: u64,
    visual_key: u64,
    built_ms: Option<u64>,
}
impl HudGate {
    pub fn decide(&mut self, now_ms: u64, text_key: u64,
                  visual_key: u64, force: bool) -> bool {
        let due = self.built_ms
            .map_or(true, |t| now_ms.saturating_sub(t) >= 100);
        let rebuild = force || self.built_ms.is_none()
            || visual_key != self.visual_key
            || (due && text_key != self.text_key);
        if rebuild {
            self.text_key = text_key;
            self.visual_key = visual_key;
            self.built_ms = Some(now_ms);
        }
        rebuild
    }
}

/// Keadaan sentuh multi-touch: satu jari joystick, jari lain
/// tombol/orbit bersamaan (HashMap per id sentuh winit).
#[derive(Default)]
pub struct TouchPad {
    joy_id: Option<u64>,
    joy_pos: (f32, f32),
    buttons: HashMap<u64, Btn>,
    orbit: HashMap<u64, (f32, f32)>,
}
impl TouchPad {
    /// Fase sentuh: 0 mulai, 1 gerak, 2 selesai/batal.
    /// Mengembalikan (tombol baru ditekan, delta orbit ternormalisasi).
    pub fn on_touch(&mut self, id: u64, phase: u8, x: f32, y: f32,
                    aspect: f32) -> (Option<Btn>, (f32, f32)) {
        match phase {
            0 => {
                if self.joy_id.is_none() && in_joystick(x, y, aspect) {
                    self.joy_id = Some(id);
                    self.joy_pos = (x, y);
                    (None, (0.0, 0.0))
                } else if let Some(b) = button_at(x, y, aspect) {
                    self.buttons.insert(id, b);
                    (Some(b), (0.0, 0.0))
                } else {
                    self.orbit.insert(id, (x, y));
                    (None, (0.0, 0.0))
                }
            }
            1 => {
                if self.joy_id == Some(id) {
                    self.joy_pos = (x, y);
                    (None, (0.0, 0.0))
                } else if let Some(prev) = self.orbit.insert(id, (x, y)) {
                    (None, (x - prev.0, y - prev.1))
                } else { (None, (0.0, 0.0)) }
            }
            _ => {
                if self.joy_id == Some(id) { self.joy_id = None; }
                self.buttons.remove(&id);
                self.orbit.remove(&id);
                (None, (0.0, 0.0))
            }
        }
    }
    /// Vektor gerak joystick (x kanan, y maju), deadzone 0,18.
    pub fn move_axis(&self, aspect: f32) -> (f32, f32) {
        if self.joy_id.is_none() { return (0.0, 0.0); }
        let dx = (self.joy_pos.0 - JOY_CENTER.0)
            * hud_aspect(aspect) / JOY_RADIUS;
        let dy = (JOY_CENTER.1 - self.joy_pos.1) / JOY_RADIUS;
        deadzone(dx, dy, 0.18)
    }
    pub fn joy_knob(&self, aspect: f32) -> Option<(f32, f32)> {
        if self.joy_id.is_none() { return None; }
        let (mx, my) = self.move_axis(aspect);
        Some((JOY_CENTER.0 + mx * JOY_RADIUS / hud_aspect(aspect),
              JOY_CENTER.1 - my * JOY_RADIUS))
    }
    pub fn button_down(&self, b: Btn) -> bool {
        self.buttons.values().any(|&x| x == b)
    }
    pub fn clear(&mut self) { *self = TouchPad::default(); }
}

// ---------- gamepad ----------
// joydev Linux (tata letak Xbox sama input.rs game utama):
// tombol 0 A 1 B 2 X 3 Y 4 LB 5 RB 6 Back 7 Start 9 L3 10 R3,
// virtual 16 LT 17 RT; sumbu 0 LX 1 LY 2 LT 3 RX 4 RY 5 RT
// 6 DpadX 7 DpadY.
#[derive(Clone, Copy, Default, Debug)]
pub struct Pad {
    pub axes: [f32; 8],
    pub buttons: u32,
    pub connected: bool,
}
impl Pad {
    /// Satu event joydev 8 byte. true bila diterapkan.
    #[cfg(any(target_os = "linux", test))]
    pub fn apply_event(&mut self, ev: [u8; 8]) -> bool {
        let value = i16::from_le_bytes([ev[4], ev[5]]);
        let (kind, num) = (ev[6] & 0x7f, ev[7] as usize);
        match kind {
            1 if num < 11 && num != 8 => {
                if value != 0 { self.buttons |= 1u32 << num; }
                else { self.buttons &= !(1u32 << num); }
                true
            }
            2 if num < 8 => {
                self.axes[num] = (value as f32 / 32767.0).clamp(-1.0, 1.0);
                for (ax, bit) in [(2usize, 16u8), (5, 17)] {
                    let was = self.buttons & (1u32 << bit) != 0;
                    let on = if was { self.axes[ax] >= 0.40 }
                             else { self.axes[ax] > 0.55 };
                    if on { self.buttons |= 1u32 << bit; }
                    else { self.buttons &= !(1u32 << bit); }
                }
                // dpad virtual 11..14 dari sumbu 6/7
                self.buttons &= !(0b1111 << 11);
                if self.axes[7] < -0.5 { self.buttons |= 1 << 11; }
                if self.axes[6] > 0.5 { self.buttons |= 1 << 12; }
                if self.axes[6] < -0.5 { self.buttons |= 1 << 13; }
                if self.axes[7] > 0.5 { self.buttons |= 1 << 14; }
                true
            }
            _ => false,
        }
    }
    pub fn down(&self, b: u8) -> bool {
        self.connected && self.buttons & (1u32 << b) != 0
    }
    /// Gerak stik kiri + dpad (x kanan, y maju).
    pub fn move_axis(&self) -> (f32, f32) {
        if !self.connected { return (0.0, 0.0); }
        let (mut x, mut y) = deadzone(self.axes[0], -self.axes[1], 0.18);
        if self.down(11) { y += 1.0; }
        if self.down(14) { y -= 1.0; }
        if self.down(13) { x -= 1.0; }
        if self.down(12) { x += 1.0; }
        let l = (x * x + y * y).sqrt();
        if l > 1.0 { (x / l, y / l) } else { (x, y) }
    }
    /// Orbit stik kanan (x yaw, y pitch), deadzone sama.
    pub fn orbit_axis(&self) -> (f32, f32) {
        if !self.connected { return (0.0, 0.0); }
        deadzone(self.axes[3], self.axes[4], 0.18)
    }
}
/// Tombol pad -> aksi shell (None = bukan aksi shell).
pub fn pad_button_action(bit: u8) -> Option<Btn> {
    Some(match bit {
        2 => Btn::Attack, // X
        1 => Btn::Dash,   // B
        5 => Btn::Skill,  // RB
        6 => Btn::Mute,   // Back
        7 => Btn::Save,   // Start
        _ => return None,
    })
}
/// Android: winit meneruskan tombol gamepad sebagai
/// PhysicalKey::Unidentified(NativeKeyCode::Android(AKEYCODE_*)).
/// Sumbu analog Android tidak diekspos winit 0.30 (dinyatakan
/// di README/ARCH, bukan diklaim jalan).
pub fn android_pad_action(native_code: u32) -> Option<Btn> {
    Some(match native_code {
        99 => Btn::Attack,  // BUTTON_X
        97 => Btn::Dash,    // BUTTON_B
        103 => Btn::Skill,  // BUTTON_R1
        109 => Btn::Mute,   // BUTTON_SELECT
        108 => Btn::Save,   // BUTTON_START
        _ => return None,
    })
}

// ---------- kamera TPS shell (sebagian paritas) ----------
// Shell tanpa Pengaturan/ganti bahu/Orbit: TPS Kanan saja.
// Angka rig soulslike sama game utama (agent): jarak 6,0 m,
// pitch -20..55 bawaan 12 derajat, FOV 58, fokus 1,5 m,
// bahu kanan halus 0,45 m, pull-in lantai 0,55 m. BEDA
// jujur: roda zoom 3,5..8,5 m hanya shell (utama tetap
// kecuali framing lock-on), lock-on shell hanya matematika
// framing (tanpa musuh/marker/tombol),
// pull-in shell hanya tanah/pohon placeholder, bukan
// bangunan/prop/interior utama.
pub const TPS_DIST: f32 = 6.0;
pub const TPS_PITCH_DEFAULT: f32 = 0.2094;
pub const TPS_PITCH_MIN: f32 = -0.3491;
pub const TPS_PITCH_MAX: f32 = 0.9599;
pub const TPS_FOVY: f32 = 58.0;
pub const TPS_FOCUS_H: f32 = 1.5;
pub const TPS_SHOULDER: f32 = 0.45;
pub fn tps_clamp_pitch(pitch: f32) -> f32 {
    if pitch.is_finite() {
        pitch.clamp(TPS_PITCH_MIN, TPS_PITCH_MAX)
    } else { TPS_PITCH_DEFAULT }
}
/// Pivot TPS dunia: hero + fokus dada + bahu kanan kamera.
pub fn tps_pivot(pos: (f32, f32), ground: f32, yaw: f32)
    -> [f32; 3] {
    let (sy, cy) = yaw.sin_cos();
    // kanan kamera di tanah: (cos yaw, -sin yaw) x/z
    [pos.0 + cy * TPS_SHOULDER, ground + TPS_FOCUS_H,
     pos.1 - sy * TPS_SHOULDER]
}
/// Framing lock-on soulslike sama game utama (yaw/pitch/
/// jarak dari pisah meter, boss lebih lebar). Shell belum
/// punya musuh/marker/tombol lock: ini paritas matematika
/// saja, belum dipakai render (jujur, bukan lock-on penuh).
#[allow(dead_code)]
pub fn lock_framing(player: (f32, f32), enemy: (f32, f32),
                    boss: bool) -> (f32, f32, f32) {
    let rel = (enemy.0 - player.0, enemy.1 - player.1);
    let sep_m = (rel.0 * rel.0 + rel.1 * rel.1).sqrt()
        .clamp(0.0, 30.0);
    let yaw = (-rel.0).atan2(-rel.1);
    let pitch = (0.30 - sep_m * 0.012
        + if boss { 0.05 } else { 0.0 }).clamp(0.10, 0.34);
    let dist = (5.6 + sep_m * 0.16
        + if boss { 1.3 } else { 0.0 })
        .clamp(if boss { 7.0 } else { 5.8 },
               if boss { 9.4 } else { 8.2 });
    (yaw, pitch, dist)
}
/// Seret kamera tanda sama game utama (cam_drag_mode):
/// seret kanan yaw naik, seret atas (dy negatif) pitch
/// naik. dx/dy sudah diskala pemanggil (px/normalisasi/
/// stik), pitch di-clamp TPS.
pub fn tps_drag(yaw: f32, pitch: f32, dx: f32, dy: f32)
    -> (f32, f32) {
    let yaw = if yaw.is_finite() && dx.is_finite() {
        yaw + dx
    } else { 0.0 };
    (yaw, tps_clamp_pitch(pitch - dy))
}
/// Mata kamera TPS shell: pivot + offset yaw/pitch/dist,
/// dipotong pull-in ke sebelum tanah/pohon penghalang
/// (sampel 0,2 m langkah 0,4, margin 0,45, lantai
/// 0,55 m sama utama) dan di-clamp eye >= tanah di
/// bawah mata + 0,35. top_at(x,z) = puncak penghalang
/// (tanah/kanopi pohon) di titik itu.
pub fn tps_eye(center: [f32; 3], yaw: f32, pitch: f32,
               dist: f32,
               top_at: impl Fn(f32, f32) -> f32)
    -> [f32; 3] {
    let pitch = tps_clamp_pitch(pitch);
    let dist = if dist.is_finite() {
        dist.clamp(0.55, 9.5)
    } else { TPS_DIST };
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let dir = [sy * cp, sp, cy * cp];
    let at = |d: f32| [center[0] + dir[0] * d,
                       center[1] + dir[1] * d,
                       center[2] + dir[2] * d];
    let mut use_dist = dist;
    let mut d = 0.2f32;
    loop {
        let dd = d.min(dist);
        let p = at(dd);
        if p[1] < top_at(p[0], p[2]) + 0.45 {
            use_dist = (dd - 0.45).clamp(0.55, dist);
            break;
        }
        if d >= dist { break; }
        d += 0.4;
    }
    let mut eye = at(use_dist);
    let ground = top_at(eye[0], eye[2]);
    if eye[1] < ground + 0.35 {
        eye[1] = ground + 0.35;
    }
    eye
}
/// Cull frustum chunk shell (16 m): AABB chunk y 0..12
/// diuji 4 bidang frustum + belakang kamera dari mata
/// TPS; margin 6 m sama chunk_visible utama. Tanpa fog
/// shader di shell, jadi tidak ada fog cull (jujur:
/// chunk jauh dalam frustum tetap digambar).
pub fn chunk_visible(id: (i32, i32), eye: [f32; 3],
                     yaw: f32, pitch: f32,
                     aspect: f32) -> bool {
    let pitch = tps_clamp_pitch(pitch);
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    // arah pandang = -offset kamera
    let fwd = [-sy * cp, -sp, -cy * cp];
    let right = [cy, 0.0, -sy];
    let up = [right[1] * fwd[2] - right[2] * fwd[1],
              right[2] * fwd[0] - right[0] * fwd[2],
              right[0] * fwd[1] - right[1] * fwd[0]];
    let half_v = (TPS_FOVY / 2.0).to_radians();
    let aspect = if aspect.is_finite() {
        aspect.clamp(0.1, 4.0)
    } else { 16.0 / 9.0 };
    let half_h = (half_v.tan() * aspect).atan();
    let (sv, cv) = half_v.sin_cos();
    let (sh, ch) = half_h.sin_cos();
    let plane = |a: [f32; 3], ka: f32, kb: f32| {
        [a[0] * ka - fwd[0] * kb,
         a[1] * ka - fwd[1] * kb,
         a[2] * ka - fwd[2] * kb]
    };
    let planes = [plane(right, ch, sh),
                  plane(right, -ch, sh),
                  plane(up, cv, sv),
                  plane(up, -cv, sv)];
    let (x0, z0) = ((id.0 * 16) as f32, (id.1 * 16) as f32);
    let mut corners = [[0.0f32; 3]; 8];
    let mut i = 0;
    for y in [0.0f32, 12.0] {
        for z in [z0 - 2.0, z0 + 18.0] {
            for x in [x0 - 2.0, x0 + 18.0] {
                corners[i] = [x - eye[0], y - eye[1],
                              z - eye[2]];
                i += 1;
            }
        }
    }
    let dot = |a: [f32; 3], b: [f32; 3]|
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    for n in planes {
        if corners.iter().all(|c| dot(*c, n) > 6.0) {
            return false;
        }
    }
    if corners.iter().all(|c| dot(*c, fwd) < -6.0) {
        return false;
    }
    true
}
/// Segmen crosshair ranged ternormalisasi (pusat 0,5/0,5);
/// belum digambar shell (belum ada bidik ranged):
/// (x0,y0,x1,y1) kiri/kanan/atas/bawah, celah + lengan.
#[allow(dead_code)]
pub fn crosshair_segments() -> [(f32, f32, f32, f32); 4] {
    let (c, gap, arm) = (0.5f32, 0.014f32, 0.030f32);
    [(c - gap - arm, c, c - gap, c),
     (c + gap, c, c + gap + arm, c),
     (c, c - gap - arm, c, c - gap),
     (c, c + gap, c, c + gap + arm)]
}

// ---------- pemain shell ----------
pub const WALK_MPS: f32 = 6.0;   // pilihan agent
pub const SPRINT_MPS: f32 = 9.5; // pilihan agent
pub const WORLD_LIMIT_M: f32 = 500.0; // WORLD_HALF utama: ±500 tile/meter
#[derive(Clone, Copy, Debug)]
pub struct Player {
    pub pos: (f32, f32), // meter dunia (x timur, z selatan)
    pub vel: (f32, f32),
    pub facing: f32,     // yaw hadap (rad, 0 = utara/-z)
    pub dash_t: f32,
    pub flash_t: f32,    // umpan balik serang/skill (visual saja)
}
impl Player {
    pub fn new(pos: (f32, f32)) -> Self {
        Player { pos, vel: (0.0, 0.0), facing: 0.0,
                 dash_t: 0.0, flash_t: 0.0 }
    }
    /// Langkah gerak relatif yaw kamera. move_local: x kanan,
    /// y maju. Mengembalikan true bila bergerak (untuk SFX langkah).
    pub fn step(&mut self, dt: f32, move_local: (f32, f32),
                cam_yaw: f32, sprint: bool) -> bool {
        let dt = dt.clamp(0.0, 0.1);
        self.dash_t = (self.dash_t - dt).max(0.0);
        self.flash_t = (self.flash_t - dt).max(0.0);
        // maju kamera di tanah: (-sin yaw, -cos yaw); kanan tegak lurus
        let (sy, cy) = cam_yaw.sin_cos();
        let fwd = (-sy, -cy);
        let right = (cy, -sy);
        let mag = (move_local.0 * move_local.0
                   + move_local.1 * move_local.1).sqrt().min(1.0);
        // Sprint diputuskan pemanggil (Shift/analog penuh);
        // magnitudo keyboard 1 tidak sprint sendiri.
        let speed = if self.dash_t > 0.0 { 16.0 }
                    else if sprint { SPRINT_MPS }
                    else { WALK_MPS };
        let mut dir = (right.0 * move_local.0 + fwd.0 * move_local.1,
                   right.1 * move_local.0 + fwd.1 * move_local.1);
        let mut mag = mag;
        if self.dash_t > 0.0 {
            // Dash selalu magnitudo penuh: input kecil hanya
            // memilih arah, bukan memperlambat luncuran.
            if mag < 0.05 {
                dir = (-self.facing.sin(), -self.facing.cos());
            }
            mag = 1.0;
        }
        let dl = (dir.0 * dir.0 + dir.1 * dir.1).sqrt();
        if dl > 0.001 {
            let s = speed * mag / dl;
            self.vel = (dir.0 * s, dir.1 * s);
            self.facing = (-dir.0).atan2(-dir.1);
        } else {
            self.vel = (0.0, 0.0);
        }
        self.pos.0 = (self.pos.0 + self.vel.0 * dt)
            .clamp(-WORLD_LIMIT_M, WORLD_LIMIT_M);
        self.pos.1 = (self.pos.1 + self.vel.1 * dt)
            .clamp(-WORLD_LIMIT_M, WORLD_LIMIT_M);
        dl > 0.001
    }
    pub fn chunk(&self, chunk_m: i32) -> (i32, i32) {
        ((self.pos.0 / chunk_m as f32).floor() as i32,
         (self.pos.1 / chunk_m as f32).floor() as i32)
    }
}

// ---------- streaming chunk ----------
pub fn desired_chunks(focus: (i32, i32), radius: i32)
    -> HashSet<(i32, i32)> {
    let radius = radius.max(0);
    let mut s = HashSet::new();
    for y in focus.1 - radius..=focus.1 + radius {
        for x in focus.0 - radius..=focus.0 + radius {
            s.insert((x, y));
        }
    }
    s
}
/// Rencana streaming dengan hysteresis satu cincin:
/// (antre baru, buang resident, buang antrean). Chunk yang
/// diinginkan = radius; resident dipertahankan sampai
/// radius+1 supaya bolak-balik di batas chunk tidak
/// generate/upload ulang kolom yang sama. Antrean di luar
/// radius dibuang segera (belum jadi buffer GPU).
/// Resident maks (2*radius+3)^2, yang digambar tetap radius.
pub fn stream_plan(resident: &HashSet<(i32, i32)>,
                   queued: &HashSet<(i32, i32)>,
                   focus: (i32, i32), radius: i32)
    -> (Vec<(i32, i32)>, Vec<(i32, i32)>, Vec<(i32, i32)>) {
    let desired = desired_chunks(focus, radius);
    let keep = desired_chunks(focus, radius.max(0) + 1);
    let mut enqueue: Vec<_> = desired.iter()
        .filter(|id| !resident.contains(id) && !queued.contains(id))
        .copied().collect();
    let mut drop_resident: Vec<_> =
        resident.difference(&keep).copied().collect();
    let mut drop_queued: Vec<_> =
        queued.difference(&desired).copied().collect();
    enqueue.sort(); drop_resident.sort(); drop_queued.sort();
    (enqueue, drop_resident, drop_queued)
}

// ---------- save subset kompatibel ----------
// Format sama save.rs game utama: key=value berversi. Shell
// hanya memiliki seed/level/xp/koin/pos/vol/muted; baris lain
// dipertahankan apa adanya supaya save utama tidak kehilangan
// progres (quest, senjata, dll) sesudah shell menulis.
// pos save = unit dunia (T=32 per meter), pos shell = meter.
pub const SAVE_VERSION: i64 = 1;
pub const UNIT_PER_METER: f32 = 32.0;
#[derive(Clone, Debug, PartialEq)]
pub struct ShellSave {
    pub seed: u64,
    pub level: i32,
    pub xp: i32,
    pub coins: i32, // kunci save: koin
    pub pos_m: (f32, f32),
    pub vol: [f32; 4], // master/musik/efek/warga
    pub muted: bool,
    pub other_lines: Vec<String>, // baris bukan milik shell, utuh
}
impl Default for ShellSave {
    fn default() -> Self {
        ShellSave { seed: 20261212, level: 1, xp: 0, coins: 0,
                    pos_m: (0.0, 0.0), vol: [1.0; 4], muted: false,
                    other_lines: Vec::new() }
    }
}
const OWNED: [&str; 8] = ["version", "seed", "level", "xp",
                          "koin", "pos", "vol", "muted"];
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SaveParseError { Corrupt, Newer }
/// Parse defensif: None = korup / versi lebih baru / bukan save
/// kita (tanpa version/seed/level). Pemanggil TIDAK boleh
/// menimpa file yang parse-nya None.
#[cfg(test)]
pub fn save_parse(text: &str) -> Option<ShellSave> {
    save_parse_classified(text).ok()
}
fn save_parse_classified(text: &str)
    -> Result<ShellSave, SaveParseError> {
    let mut d = ShellSave::default();
    let (mut hv, mut hs, mut hl) = (false, false, false);
    for line in text.lines().take(96) {
        let Some((k, v)) = line.split_once('=') else {
            if !line.trim().is_empty() {
                d.other_lines.push(line.to_string());
            }
            continue;
        };
        let (k, v) = (k.trim(), v.trim());
        let i = |s: &str| s.parse::<i64>().ok();
        let f = |s: &str| s.parse::<f32>().ok().filter(|n| n.is_finite());
        match k {
            "version" => {
                let ver = i(v).ok_or(SaveParseError::Corrupt)?;
                if ver > SAVE_VERSION {
                    return Err(SaveParseError::Newer);
                }
                if ver < 1 { return Err(SaveParseError::Corrupt); }
                hv = true;
            }
            "seed" => {
                d.seed = v.parse::<u64>()
                    .map_err(|_| SaveParseError::Corrupt)?;
                hs = true;
            }
            "level" => {
                d.level = i(v).ok_or(SaveParseError::Corrupt)?
                    .clamp(1, 30) as i32;
                hl = true;
            }
            "xp" => d.xp = i(v).unwrap_or(0).clamp(0, 100_000) as i32,
            "koin" => d.coins = i(v).unwrap_or(0).clamp(0, 9999) as i32,
            "pos" => {
                let mut it = v.split(',');
                if let (Some(x), Some(y)) =
                    (it.next().and_then(f), it.next().and_then(f)) {
                    let lim = WORLD_LIMIT_M * UNIT_PER_METER;
                    d.pos_m = (x.clamp(-lim, lim) / UNIT_PER_METER,
                               y.clamp(-lim, lim) / UNIT_PER_METER);
                }
            }
            "vol" => {
                for (j, part) in v.split(',').take(4).enumerate() {
                    d.vol[j] = f(part).unwrap_or(1.0).clamp(0.0, 1.0);
                }
            }
            "muted" => d.muted = i(v).unwrap_or(0) != 0,
            _ => d.other_lines.push(line.to_string()),
        }
    }
    if hv && hs && hl { Ok(d) } else { Err(SaveParseError::Corrupt) }
}
pub fn save_serialize(d: &ShellSave) -> String {
    let mut out = format!(
        "version={}\nseed={}\nlevel={}\nxp={}\nkoin={}\n\
         pos={:.1},{:.1}\nvol={}\nmuted={}\n",
        SAVE_VERSION, d.seed, d.level, d.xp, d.coins,
        d.pos_m.0 * UNIT_PER_METER, d.pos_m.1 * UNIT_PER_METER,
        d.vol.iter().map(|n| format!("{:.3}", n.clamp(0.0, 1.0)))
            .collect::<Vec<_>>().join(","),
        d.muted as i32);
    for line in &d.other_lines {
        // jangan pernah menggandakan kunci milik shell dari
        // baris asing (parse sudah memisahkannya; ini pagar)
        let key = line.split('=').next().unwrap_or("").trim();
        if !OWNED.contains(&key) {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}
#[derive(Clone, Debug, PartialEq)]
pub struct LoadedSave {
    pub data: ShellSave,
    pub from_backup: bool,
}
enum SaveFileState {
    Missing,
    Valid(ShellSave),
    Newer,
    Corrupt(String),
}
fn read_save_file(path: &std::path::Path) -> SaveFileState {
    use std::io::Read;
    match std::fs::File::open(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound =>
            SaveFileState::Missing,
        Err(e) => SaveFileState::Corrupt(
            format!("save tidak terbaca: {e}")),
        Ok(fh) => {
            let mut buf = Vec::new();
            if let Err(e) = fh.take(64 * 1024).read_to_end(&mut buf) {
                return SaveFileState::Corrupt(
                    format!("save tidak terbaca: {e}"));
            }
            match save_parse_classified(
                &String::from_utf8_lossy(&buf)) {
                Ok(d) => SaveFileState::Valid(d),
                Err(SaveParseError::Newer) => SaveFileState::Newer,
                Err(SaveParseError::Corrupt) =>
                    SaveFileState::Corrupt("save korup".into()),
            }
        }
    }
}
/// Baca save utama, jatuh ke .bak bila utama hilang/korup
/// (sama save.rs game utama). Pengecualian: utama versi
/// lebih baru TIDAK jatuh ke .bak lama — memuat lalu menulis
/// .bak akan menimpa save baru dengan data lama.
/// Ok(None) = utama dan .bak sama-sama tidak ada.
pub fn save_load(path: &std::path::Path)
    -> Result<Option<LoadedSave>, String> {
    match read_save_file(path) {
        SaveFileState::Valid(data) =>
            Ok(Some(LoadedSave { data, from_backup: false })),
        SaveFileState::Newer => Err(
            "save versi lebih baru: tidak ditimpa".into()),
        SaveFileState::Missing | SaveFileState::Corrupt(_) => {
            let primary_missing = !path.exists();
            match read_save_file(&path.with_extension("bak")) {
                SaveFileState::Valid(data) =>
                    Ok(Some(LoadedSave { data, from_backup: true })),
                SaveFileState::Newer => Err(
                    "save cadangan versi lebih baru: \
                     tidak ditimpa".into()),
                SaveFileState::Missing if primary_missing => Ok(None),
                SaveFileState::Missing => Err(
                    "save korup: tidak ditimpa".into()),
                SaveFileState::Corrupt(e) => Err(format!(
                    "{e} (utama dan cadangan): tidak ditimpa")),
            }
        }
    }
}
/// Gabung tulis shell ke save segar di disk: baris asing
/// selalu dari file segar; field milik shell yang tidak
/// diubah shell sejak baseline (muat/simpan terakhir) juga
/// dari file segar, jadi progres game utama yang berubah
/// di tengah sesi shell tidak tertimpa data basi. Field
/// yang diubah kedua pihak: penulis terakhir menang
/// (tidak ada lock antar-proses; dinyatakan di README).
pub fn save_merge(fresh: &ShellSave, current: &ShellSave,
                  baseline: &ShellSave) -> ShellSave {
    let mut out = fresh.clone();
    if current.seed != baseline.seed { out.seed = current.seed; }
    if current.level != baseline.level { out.level = current.level; }
    if current.xp != baseline.xp { out.xp = current.xp; }
    if current.coins != baseline.coins { out.coins = current.coins; }
    if current.pos_m != baseline.pos_m { out.pos_m = current.pos_m; }
    if current.vol != baseline.vol { out.vol = current.vol; }
    if current.muted != baseline.muted { out.muted = current.muted; }
    out
}
/// Tulis atomik tmp unik -> .bak -> rename. Membaca ulang
/// file segar dan menggabung (save_merge) tepat sebelum
/// menulis. allow_create=false (save bersama Linux): file
/// yang belum ada TIDAK dibuat shell — game utama yang
/// membuat save pertama (seed/modal-nya sendiri); .bak
/// valid tetap boleh memulihkan utama yang hilang/korup.
/// Mengembalikan save hasil gabung untuk baseline berikut.
pub fn save_store(path: &std::path::Path, current: &ShellSave,
                  baseline: &ShellSave, allow_create: bool)
    -> Result<ShellSave, String> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};
    let primary_valid =
        matches!(read_save_file(path), SaveFileState::Valid(_));
    let bak_newer = matches!(
        read_save_file(&path.with_extension("bak")),
        SaveFileState::Newer);
    let merged = match save_load(path)? {
        Some(loaded) => save_merge(&loaded.data, current, baseline),
        None if allow_create => current.clone(),
        None => return Err(
            "save bersama belum ada: shell tidak membuat \
             save pertama".into()),
    };
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir)
                .map_err(|e| e.to_string())?;
        }
    }
    // Tmp unik per proses+panggilan (create_new): dua
    // penulis bersamaan tidak saling menimpa tmp yang sama,
    // dan tmp sisa proses lain tidak disentuh.
    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
    let mut tmp = None;
    for _ in 0..100 {
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let cand = path.with_extension(format!(
            "tmp-{}-{seq}", std::process::id()));
        match std::fs::OpenOptions::new()
            .write(true).create_new(true).open(&cand) {
            Ok(fh) => { tmp = Some((cand, fh)); break; }
            Err(e) if e.kind()
                == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    let (tmp, mut fh) = tmp.ok_or("tmp save tidak bisa dibuat")?;
    let write = fh.write_all(save_serialize(&merged).as_bytes())
        .and_then(|()| fh.sync_all());
    drop(fh);
    if let Err(e) = write {
        let _ = std::fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    // .bak hanya dari utama yang valid, dan tidak menimpa
    // .bak versi lebih baru. Utama korup/hilang + .bak
    // valid: .bak dipertahankan apa adanya.
    if primary_valid && !bak_newer {
        let _ = std::fs::copy(path, path.with_extension("bak"));
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    if let Some(dir) = path.parent() {
        if let Ok(dh) = std::fs::File::open(dir) {
            let _ = dh.sync_all();
        }
    }
    Ok(merged)
}
/// Path save Linux: XDG sama persis game utama (file sama,
/// format sama). Android: internal data path paket shell
/// (sandbox beda dari game utama — format kompatibel, file
/// tidak berbagi; dinyatakan jujur di README).
pub fn save_path_linux(xdg: Option<String>, home: Option<String>)
    -> Option<std::path::PathBuf> {
    if let Some(x) = xdg.filter(|x| !x.is_empty()) {
        return Some(std::path::Path::new(&x)
            .join("muse-n-one/muse_n_one_save.txt"));
    }
    home.filter(|h| !h.is_empty()).map(|h|
        std::path::Path::new(&h)
            .join(".local/share/muse-n-one/muse_n_one_save.txt"))
}

// ---------- audio: bus + sintesis ----------
// Bus sama game utama: 0 master, 1 musik, 2 efek, 3 warga.
// Semua suara lewat render() ini; tidak ada jalur bypass mute.
pub const BUS_MASTER: usize = 0;
pub const BUS_MUSIC: usize = 1;
pub const BUS_SFX: usize = 2;
#[allow(dead_code)] // paritas bus game utama; shell belum punya suara warga
pub const BUS_VOICE: usize = 3;
/// Slider 0..1 -> gain kuadrat (sama audio.rs game utama).
pub fn bus_gain(slider: f32) -> f32 {
    if !slider.is_finite() { return 0.0; }
    let s = slider.clamp(0.0, 1.0);
    s * s
}
/// Langkah slider volume: clamp 0..1 + bulat 10% (sama
/// audio.rs game utama).
pub fn vol_step(cur: f32, delta: f32) -> f32 {
    let cur = if cur.is_finite() { cur } else { 0.0 };
    ((cur + delta).clamp(0.0, 1.0) * 10.0).round() / 10.0
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx { Attack, Dash, Skill, Step, Ui }
struct Voice { bus: usize, t: f32, dur: f32, f0: f32, f1: f32,
               gain: f32, phase: f32 }
pub struct Mixer {
    pub vol: [f32; 4],
    pub muted: bool,
    voices: Vec<Voice>,
    music_t: f32,
    music_phase: f32,
    music_bass_phase: f32,
}
// tangga pelog-ish (rasio frekuensi, pilihan agent) di atas 196 Hz
const PELOG: [f32; 7] = [1.0, 1.125, 1.335, 1.5, 1.68, 1.875, 2.0];
const MUSIC_SEQ: [usize; 16] = [0, 2, 4, 3, 2, 4, 5, 4,
                                3, 2, 1, 2, 0, 1, 2, 0];
impl Mixer {
    pub fn new(vol: [f32; 4], muted: bool) -> Self {
        Mixer { vol, muted, voices: Vec::new(), music_t: 0.0,
                music_phase: 0.0, music_bass_phase: 0.0 }
    }
    pub fn level(&self, bus: usize) -> f32 {
        if self.muted { return 0.0; }
        let master = bus_gain(self.vol[BUS_MASTER]);
        // Bus master sendiri tidak dikalikan master dua kali.
        if bus == BUS_MASTER { master }
        else { master * bus_gain(self.vol[bus.min(3)]) }
    }
    pub fn trigger(&mut self, sfx: Sfx) {
        let (dur, f0, f1, gain) = match sfx {
            Sfx::Attack => (0.16, 880.0, 220.0, 0.35),
            Sfx::Dash => (0.22, 300.0, 900.0, 0.25),
            Sfx::Skill => (0.45, 523.0, 1046.0, 0.30),
            Sfx::Step => (0.07, 140.0, 90.0, 0.12),
            Sfx::Ui => (0.09, 660.0, 660.0, 0.20),
        };
        if self.voices.len() < 16 {
            self.voices.push(Voice { bus: BUS_SFX, t: 0.0, dur,
                                     f0, f1, gain, phase: 0.0 });
        }
    }
    /// Render interleaved f32. Musik nada sintesis pelan selalu
    /// jalan lewat bus musik; SFX lewat bus efek; master+mute
    /// di atas semuanya. Satu-satunya jalur keluar.
    pub fn render(&mut self, out: &mut [f32], channels: usize,
                  sample_rate: u32) {
        let ch = channels.max(1);
        let sr = sample_rate.max(1) as f32;
        let music_gain = self.level(BUS_MUSIC) * 0.10;
        let levels = [self.level(0), self.level(1),
                      self.level(2), self.level(3)];
        for frame in out.chunks_mut(ch) {
            // musik: nada berganti tiap 0,42 dtk + bass separuh
            let step = (self.music_t / 0.42) as usize;
            let note = PELOG[MUSIC_SEQ[step % MUSIC_SEQ.len()]];
            let freq = 196.0 * note;
            self.music_phase = (self.music_phase
                + freq / sr).fract();
            self.music_bass_phase = (self.music_bass_phase
                + freq * 0.5 / sr).fract();
            let env = 1.0 - (self.music_t / 0.42).fract() * 0.55;
            let mut s = ((self.music_phase * std::f32::consts::TAU).sin()
                + 0.35 * (self.music_phase * 2.0
                          * std::f32::consts::TAU).sin()
                + 0.5 * (self.music_bass_phase
                         * std::f32::consts::TAU).sin())
                * env * music_gain;
            self.music_t += 1.0 / sr;
            // SFX
            let mut i = 0;
            while i < self.voices.len() {
                let v = &mut self.voices[i];
                v.t += 1.0 / sr;
                if v.t >= v.dur { self.voices.remove(i); continue; }
                let k = v.t / v.dur;
                let f = v.f0 + (v.f1 - v.f0) * k;
                v.phase = (v.phase + f / sr).fract();
                let env = (1.0 - k) * (1.0 - k);
                s += (v.phase * std::f32::consts::TAU).sin()
                    * env * v.gain * levels[v.bus.min(3)];
                i += 1;
            }
            let s = s.clamp(-1.0, 1.0);
            for c in frame.iter_mut() { *c = s; }
        }
    }
}

// ---------- glyph HUD 3x5 alfanumerik penuh ----------
pub fn glyph(c: char) -> [&'static str; 5] {
    match c.to_ascii_uppercase() {
        'A' => ["010","101","111","101","101"],
        'B' => ["110","101","110","101","110"],
        'C' => ["011","100","100","100","011"],
        'D' => ["110","101","101","101","110"],
        'E' => ["111","100","110","100","111"],
        'F' => ["111","100","110","100","100"],
        'G' => ["011","100","101","101","011"],
        'H' => ["101","101","111","101","101"],
        'I' => ["111","010","010","010","111"],
        'J' => ["001","001","001","101","010"],
        'K' => ["101","110","100","110","101"],
        'L' => ["100","100","100","100","111"],
        'M' => ["101","111","111","101","101"],
        'N' => ["101","111","111","111","101"],
        'O' => ["010","101","101","101","010"],
        'P' => ["110","101","110","100","100"],
        'Q' => ["010","101","101","110","011"],
        'R' => ["110","101","110","101","101"],
        'S' => ["011","100","010","001","110"],
        'T' => ["111","010","010","010","010"],
        'U' => ["101","101","101","101","111"],
        'V' => ["101","101","101","101","010"],
        'W' => ["101","101","111","111","101"],
        'X' => ["101","101","010","101","101"],
        'Y' => ["101","101","010","010","010"],
        'Z' => ["111","001","010","100","111"],
        '0' => ["111","101","101","101","111"],
        '1' => ["010","110","010","010","111"],
        '2' => ["110","001","010","100","111"],
        '3' => ["110","001","010","001","110"],
        '4' => ["101","101","111","001","001"],
        '5' => ["111","100","110","001","110"],
        '6' => ["011","100","111","101","111"],
        '7' => ["111","001","010","010","010"],
        '8' => ["111","101","111","101","111"],
        '9' => ["111","101","111","001","110"],
        '.' => ["000","000","000","000","010"],
        ',' => ["000","000","000","010","100"],
        ':' => ["000","010","000","010","000"],
        '-' => ["000","000","111","000","000"],
        '+' => ["000","010","111","010","000"],
        '/' => ["001","001","010","100","100"],
        '%' => ["101","001","010","100","101"],
        '!' => ["010","010","010","000","010"],
        '?' => ["110","001","010","000","010"],
        '(' => ["001","010","010","010","001"],
        ')' => ["100","010","010","010","100"],
        '<' => ["001","010","100","010","001"],
        '>' => ["100","010","001","010","100"],
        '=' => ["000","111","000","111","000"],
        '_' => ["000","000","000","000","111"],
        _ => ["000"; 5],
    }
}
/// Lebar teks dalam satuan sel glyph (3 px + 1 spasi per char).
pub fn text_cells(text: &str) -> usize {
    text.chars().count() * 4
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn input_gerak_dan_deadzone() {
        let mut h = Held::default();
        h.set(KeyAlias::UpW, true);
        h.set(KeyAlias::RightD, true);
        let (x, y) = h.axis();
        assert!((x - 0.707).abs() < 0.01 && (y - 0.707).abs() < 0.01);
        assert_eq!(deadzone(0.1, 0.0, 0.18), (0.0, 0.0));
        let (x, _) = deadzone(1.0, 0.0, 0.18);
        assert!((x - 1.0).abs() < 1e-6);
        assert_eq!(deadzone(f32::NAN, 0.0, 0.18), (0.0, 0.0));
        // batas deadzone persis = nol, sedikit di atas = kecil
        assert_eq!(deadzone(0.18, 0.0, 0.18), (0.0, 0.0));
        assert!(deadzone(0.19, 0.0, 0.18).0 > 0.0);
    }
    #[test]
    fn alias_keyboard_dan_sprint_analog() {
        // W+panah atas ditahan, W dilepas: tetap maju.
        let mut h = Held::default();
        h.set(KeyAlias::UpW, true);
        h.set(KeyAlias::UpArrow, true);
        h.set(KeyAlias::UpW, false);
        assert_eq!(h.axis(), (0.0, 1.0));
        h.set(KeyAlias::UpArrow, false);
        assert_eq!(h.axis(), (0.0, 0.0));
        // Shift kiri+kanan: lepas satu tetap sprint.
        h.set(KeyAlias::ShiftLeft, true);
        h.set(KeyAlias::ShiftRight, true);
        h.set(KeyAlias::ShiftLeft, false);
        assert!(h.sprint());
        h.set(KeyAlias::ShiftRight, false);
        assert!(!h.sprint());
        // Keyboard magnitudo 1 tanpa Shift bukan sprint;
        // analog tepat 0,92 belum, di atasnya sprint.
        assert!(!sprint_requested(false, (0.0, 0.0), (0.0, 0.0)));
        assert!(!sprint_requested(false, (0.92, 0.0), (0.0, 0.0)));
        assert!(sprint_requested(false, (0.921, 0.0), (0.0, 0.0)));
        assert!(sprint_requested(false, (0.0, 0.0), (0.0, -1.0)));
        assert!(sprint_requested(true, (0.0, 0.0), (0.0, 0.0)));
        assert!(!sprint_requested(false, (f32::NAN, 0.0), (0.0, 0.0)));
    }
    #[test]
    fn hud_aspek_sempit_dan_hit_paling_atas() {
        assert_eq!(hud_aspect(0.5), 1.0);
        assert_eq!(hud_aspect(0.99), 1.0);
        assert_eq!(hud_aspect(1.0), 1.0);
        assert_eq!(hud_aspect(16.0 / 9.0), 16.0 / 9.0);
        assert_eq!(hud_aspect(8.0), 4.0);
        assert_eq!(hud_aspect(f32::NAN), 16.0 / 9.0);
        // Semua lingkaran di dalam layar pada aspek sempit.
        for aspect in [0.4, 0.5, 1.0, 16.0 / 9.0, 4.0] {
            let eff = hud_aspect(aspect);
            for (_, cx, cy, r, _) in button_layout() {
                assert!(cx - r / eff >= 0.0 && cx + r / eff <= 1.0,
                        "tombol keluar x aspek {aspect}");
                assert!(cy - r >= 0.0 && cy + r <= 1.0);
            }
            assert!(JOY_CENTER.0 - JOY_RADIUS / eff >= 0.0);
            assert!(JOY_CENTER.1 + JOY_RADIUS <= 1.0);
            for (b, cx, cy, _, _) in button_layout() {
                assert_eq!(button_at(cx, cy, aspect), Some(b));
            }
        }
        // Overlap Dash/Mute: Mute digambar sesudah Dash,
        // jadi Mute yang kena, juga di aspek sempit.
        assert_eq!(button_at(0.739, 0.85, 1.0), Some(Btn::Mute));
        assert_eq!(button_at(0.739, 0.85, 0.5), Some(Btn::Mute));
        // Gerbang HUD: teks 10 Hz, visual langsung, sama diam.
        let mut g = HudGate::default();
        assert!(g.decide(0, 1, 1, false));
        assert!(!g.decide(50, 1, 1, false));
        assert!(!g.decide(99, 2, 1, false), "teks <100ms ditahan");
        assert!(g.decide(100, 2, 1, false), "teks 100ms rebuild");
        assert!(!g.decide(500, 2, 1, false), "kunci sama cache");
        assert!(g.decide(510, 2, 2, false), "sentuh langsung");
        assert!(g.decide(520, 3, 2, true), "force langsung");
    }
    #[test]
    fn sentuh_multi_joystick_dan_tombol_bersamaan() {
        let mut pad = TouchPad::default();
        let aspect = 16.0 / 9.0;
        // jari 1 joystick, jari 2 tombol ATK, jari 3 orbit
        assert_eq!(pad.on_touch(1, 0, JOY_CENTER.0, JOY_CENTER.1, aspect).0, None);
        assert_eq!(pad.on_touch(2, 0, 0.90, 0.72, aspect).0, Some(Btn::Attack));
        pad.on_touch(3, 0, 0.5, 0.4, aspect);
        pad.on_touch(1, 1, JOY_CENTER.0 + 0.08, JOY_CENTER.1 - 0.08, aspect);
        let (mx, my) = pad.move_axis(aspect);
        assert!(mx > 0.3 && my > 0.3, "gerak {mx},{my}");
        assert!(pad.button_down(Btn::Attack));
        let (_, d) = pad.on_touch(3, 1, 0.55, 0.42, aspect);
        assert!((d.0 - 0.05).abs() < 1e-6);
        // lepas tombol tidak mengganggu joystick
        pad.on_touch(2, 2, 0.90, 0.72, aspect);
        assert!(!pad.button_down(Btn::Attack));
        assert!(pad.move_axis(aspect).0 > 0.3);
        pad.on_touch(1, 2, 0.2, 0.6, aspect);
        assert_eq!(pad.move_axis(aspect), (0.0, 0.0));
        // semua tombol layout bisa ditekan di pusatnya
        for (b, cx, cy, _, _) in button_layout() {
            assert_eq!(button_at(cx, cy, aspect), Some(b));
        }
    }
    #[test]
    fn gamepad_joydev_dan_android() {
        let mut pad = Pad { connected: true, ..Default::default() };
        let ev = |value: i16, kind: u8, num: u8| {
            let b = value.to_le_bytes();
            [0, 0, 0, 0, b[0], b[1], kind, num]
        };
        assert!(pad.apply_event(ev(32767, 2, 0))); // LX penuh
        assert!(pad.move_axis().0 > 0.9);
        assert!(pad.apply_event(ev(1, 1, 2))); // X
        assert!(pad.down(2));
        assert_eq!(pad_button_action(2), Some(Btn::Attack));
        assert!(pad.apply_event(ev(-32767, 2, 7))); // dpad atas
        assert!(pad.down(11) && pad.move_axis().1 > 0.5);
        assert!(!pad.apply_event(ev(1, 1, 8))); // Guide diabaikan
        assert_eq!(android_pad_action(99), Some(Btn::Attack));
        assert_eq!(android_pad_action(108), Some(Btn::Save));
        assert_eq!(android_pad_action(96), None); // BUTTON_A bebas
    }
    #[test]
    fn pemain_gerak_relativ_kamera_dan_clamp() {
        let mut p = Player::new((0.0, 0.0));
        // yaw 0: maju = -z (utara)
        assert!(p.step(0.1, (0.0, 1.0), 0.0, false));
        assert!(p.pos.1 < -0.5 && p.pos.0.abs() < 0.01);
        // yaw pi: maju = +z
        let mut p2 = Player::new((0.0, 0.0));
        p2.step(0.1, (0.0, 1.0), std::f32::consts::PI, false);
        assert!(p2.pos.1 > 0.0);
        // Keyboard penuh tanpa sprint = jalan 6 m/dtk,
        // bukan sprint 9,5.
        let mut pk = Player::new((0.0, 0.0));
        pk.step(0.1, (0.0, 1.0), 0.0, false);
        assert!((pk.pos.1 + WALK_MPS * 0.1).abs() < 1e-5);
        // Dash input kecil tetap magnitudo penuh 16 m/dtk;
        // dash diam searah hadap juga penuh.
        let mut pd = Player::new((0.0, 0.0));
        pd.dash_t = 0.22;
        pd.step(0.1, (0.1, 0.0), 0.0, false);
        assert!((pd.pos.0 - 1.6).abs() < 1e-5, "dash {}", pd.pos.0);
        let mut pd2 = Player::new((0.0, 0.0));
        pd2.dash_t = 0.22;
        pd2.step(0.1, (0.0, 0.0), 0.0, false);
        assert!((pd2.pos.1 + 1.6).abs() < 1e-5);
        // Batas dunia 500: 499,9 bisa lewat sampai tepat
        // 500, tidak lebih; dt raksasa dibatasi.
        assert_eq!(WORLD_LIMIT_M, 500.0);
        let mut p3 = Player::new((499.9, 0.0));
        p3.step(10.0, (1.0, 0.0), 0.0, true);
        assert_eq!(p3.pos.0, 500.0);
        let mut p4 = Player::new((-499.9, 0.0));
        p4.step(0.1, (-1.0, 0.0), 0.0, true);
        assert_eq!(p4.pos.0, -500.0);
        assert_eq!(Player::new((17.0, -1.0)).chunk(16), (1, -1));
    }
    #[test]
    fn streaming_hysteresis_tidak_thrash() {
        let resident = desired_chunks((0, 0), 3);
        assert_eq!(resident.len(), 49);
        // Geser satu chunk: antre kolom baru, resident lama
        // di cincin hysteresis TIDAK dibuang.
        let (enq, drop_r, drop_q) =
            stream_plan(&resident, &HashSet::new(), (1, 0), 3);
        assert_eq!(enq.len(), 7);
        assert!(enq.iter().all(|c| c.0 == 4));
        assert!(drop_r.is_empty(), "hysteresis buang {drop_r:?}");
        assert!(drop_q.is_empty());
        // Bolak-balik: sesudah kolom 4 resident, kembali ke
        // fokus 0 tidak antre/buang apa pun.
        let mut both = resident.clone();
        both.extend(enq.iter().copied());
        let (e2, d2, q2) =
            stream_plan(&both, &HashSet::new(), (0, 0), 3);
        assert!(e2.is_empty() && d2.is_empty() && q2.is_empty());
        // Geser dua chunk dari awal: kolom -3 keluar cincin
        // (jarak 5 > 4) baru dibuang.
        let (e3, d3, _) =
            stream_plan(&resident, &HashSet::new(), (2, 0), 3);
        assert_eq!(e3.len(), 14);
        assert_eq!(d3.len(), 7);
        assert!(d3.iter().all(|c| c.0 == -3));
        // Antrean di luar radius dibuang segera walau masih
        // di cincin keep; antrean di dalam tidak diantre ulang.
        let queued: HashSet<_> = [(4, 0), (3, 0)].into_iter().collect();
        let (e4, _, q4) = stream_plan(&HashSet::new(), &queued,
                                      (0, 0), 3);
        assert_eq!(q4, vec![(4, 0)]);
        assert!(!e4.contains(&(3, 0)) && e4.len() == 48);
    }
    #[test]
    fn save_roundtrip_dan_baris_asing_utuh() {
        let text = "version=1\nseed=42\nlevel=7\nxp=120\nhp=30\n\
                    koin=555\nweapon=2\npos=320.0,-640.0\n\
                    quest=1,2,3,4,5,6,7,8,9,10\nvol=0.5,1.000,0.250,1.000\n\
                    muted=1\nkeys=W,S,A,D\n";
        let d = save_parse(text).unwrap();
        assert_eq!((d.seed, d.level, d.xp, d.coins), (42, 7, 120, 555));
        assert_eq!(d.pos_m, (10.0, -20.0)); // unit -> meter
        assert!(d.muted && (d.vol[0] - 0.5).abs() < 1e-6);
        let mut d2 = d.clone();
        d2.pos_m = (11.0, -20.0);
        d2.coins = 600;
        let out = save_serialize(&d2);
        // baris game utama utuh, kunci shell terbarui sekali saja
        assert!(out.contains("quest=1,2,3,4,5,6,7,8,9,10"));
        assert!(out.contains("weapon=2") && out.contains("hp=30"));
        assert!(out.contains("keys=W,S,A,D"));
        assert_eq!(out.matches("koin=").count(), 1);
        assert!(out.contains("koin=600"));
        assert!(out.contains("pos=352.0,-640.0"));
        let d3 = save_parse(&out).unwrap();
        assert_eq!(d3.pos_m, (11.0, -20.0));
        assert_eq!(d3.other_lines.len(), d.other_lines.len());
        // Batas pos save: tepat 500 m lolos, di atas di-clamp.
        let edge = save_parse(
            "version=1\nseed=1\nlevel=1\npos=16000,-16032\n")
            .unwrap();
        assert_eq!(edge.pos_m, (500.0, -500.0));
    }
    #[test]
    fn save_merge_bak_dan_no_create() {
        assert!(save_parse("version=2\nseed=1\nlevel=1\n").is_none());
        assert!(save_parse("seed=1\nlevel=1\n").is_none());
        assert!(save_parse("version=1\nseed=abc\nlevel=1\n").is_none());
        assert!(save_parse("sampah").is_none());
        let dir = std::env::temp_dir()
            .join(format!("shell-save-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("muse_n_one_save.txt");
        let bak = path.with_extension("bak");
        let base = ShellSave::default();
        // Save bersama belum ada: shell tidak membuat file.
        assert_eq!(save_load(&path).unwrap(), None);
        assert!(save_store(&path, &base, &base, false).is_err());
        assert!(!path.exists(), "shell membuat save bersama");
        // Save sendiri (Android) boleh dibuat.
        let made = save_store(&path, &base, &base, true).unwrap();
        assert_eq!(made, base);
        assert!(!save_load(&path).unwrap().unwrap().from_backup);
        // Game utama mengubah progres di tengah sesi: baris
        // asing + field yang tidak diubah shell dari file
        // segar; pos yang diubah shell menang.
        std::fs::write(&path,
            "version=1\nseed=42\nlevel=9\nxp=77\nkoin=888\n\
             pos=320,320\nvol=0.5,1,1,1\nmuted=1\n\
             quest=1,2,3\nweapon=3\n").unwrap();
        let mut current = base.clone();
        current.pos_m = (12.0, -3.0);
        // Tmp sisa penulis lain tidak disentuh/ditimpa.
        let stale_tmp = path.with_extension("tmp");
        std::fs::write(&stale_tmp, "milik proses lain").unwrap();
        let merged = save_store(&path, &current, &base, false)
            .unwrap();
        assert_eq!((merged.seed, merged.level, merged.xp,
                    merged.coins), (42, 9, 77, 888));
        assert_eq!(merged.pos_m, (12.0, -3.0));
        assert_eq!(merged.vol[0], 0.5);
        assert!(merged.muted);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("quest=1,2,3"));
        assert!(text.contains("weapon=3"));
        assert_eq!(std::fs::read_to_string(&stale_tmp).unwrap(),
                   "milik proses lain");
        // Tidak ada tmp unik tertinggal sesudah rename.
        assert!(std::fs::read_dir(&dir).unwrap()
            .all(|e| !e.unwrap().file_name()
                .to_string_lossy().contains(".tmp-")));
        // Field diubah kedua pihak: shell (penulis terakhir)
        // menang; baseline baru = hasil gabung.
        std::fs::write(&path,
            "version=1\nseed=42\nlevel=9\nxp=77\nkoin=888\n\
             pos=320,320\nvol=0.5,1,1,1\nmuted=0\nquest=9\n")
            .unwrap();
        let mut current2 = merged.clone();
        current2.vol[0] = 0.2;
        let merged2 = save_store(&path, &current2, &merged, false)
            .unwrap();
        assert_eq!(merged2.vol[0], 0.2);
        assert!(std::fs::read_to_string(&path).unwrap()
            .contains("quest=9"));
        // Utama korup + .bak valid: muat .bak, simpan
        // memulihkan utama, .bak utuh.
        let bak_text = "version=1\nseed=7\nlevel=3\nkoin=10\n\
                        quest=5\n";
        std::fs::write(&bak, bak_text).unwrap();
        std::fs::write(&path, "sampah korup").unwrap();
        let loaded = save_load(&path).unwrap().unwrap();
        assert!(loaded.from_backup);
        assert_eq!(loaded.data.seed, 7);
        let mut cur3 = loaded.data.clone();
        cur3.pos_m = (1.0, 2.0);
        save_store(&path, &cur3, &loaded.data, false).unwrap();
        assert_eq!(save_load(&path).unwrap().unwrap().data.seed, 7);
        assert_eq!(std::fs::read_to_string(&bak).unwrap(), bak_text);
        // Utama hilang + .bak valid: sama, walau no-create
        // (memulihkan, bukan membuat save pertama).
        std::fs::remove_file(&path).unwrap();
        assert!(save_load(&path).unwrap().unwrap().from_backup);
        save_store(&path, &cur3, &loaded.data, false).unwrap();
        assert!(path.exists());
        // Utama versi baru + .bak lama: ditolak dua-duanya,
        // tidak jatuh ke .bak, file utuh.
        std::fs::write(&path, "version=99\nseed=1\nlevel=1\n")
            .unwrap();
        assert!(save_load(&path).is_err());
        assert!(save_store(&path, &base, &base, true).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(),
                   "version=99\nseed=1\nlevel=1\n");
        assert_eq!(std::fs::read_to_string(&bak).unwrap(), bak_text);
        // Utama + .bak korup: ditolak, tidak ditimpa.
        std::fs::write(&path, "korup").unwrap();
        std::fs::write(&bak, "korup juga").unwrap();
        assert!(save_load(&path).is_err());
        assert!(save_store(&path, &base, &base, true).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "korup");
        let _ = std::fs::remove_dir_all(&dir);
        // path XDG sama game utama
        assert_eq!(save_path_linux(Some("/x".into()), None).unwrap(),
            std::path::Path::new("/x/muse-n-one/muse_n_one_save.txt"));
        assert!(save_path_linux(Some("".into()),
            Some("/h".into())).unwrap()
            .ends_with(".local/share/muse-n-one/muse_n_one_save.txt"));
    }
    #[test]
    fn audio_bus_gain_mute_tanpa_bypass() {
        assert_eq!(bus_gain(0.0), 0.0);
        assert_eq!(bus_gain(1.0), 1.0);
        assert!((bus_gain(0.5) - 0.25).abs() < 1e-6);
        assert_eq!(bus_gain(f32::NAN), 0.0);
        assert_eq!(vol_step(1.0, 0.1), 1.0);
        assert_eq!(vol_step(0.0, -0.1), 0.0);
        assert!((vol_step(0.5, -0.1) - 0.4).abs() < 1e-6);
        // Level master tidak dikuadratkan dua kali; bus lain
        // = master x bus; mute membungkam level master juga.
        let m = Mixer::new([0.5, 0.5, 1.0, 1.0], false);
        assert_eq!(m.level(BUS_MASTER), 0.25);
        assert_eq!(m.level(BUS_MUSIC), 0.0625);
        assert_eq!(m.level(BUS_SFX), 0.25);
        assert_eq!(Mixer::new([1.0; 4], true).level(BUS_MASTER), 0.0);
        let peak = |m: &mut Mixer| {
            let mut buf = vec![0.0f32; 48000];
            m.render(&mut buf, 2, 48000);
            buf.iter().fold(0.0f32, |a, b| a.max(b.abs()))
        };
        // musik terdengar saat bus terbuka
        let mut m = Mixer::new([1.0; 4], false);
        assert!(peak(&mut m) > 0.01);
        // mute = senyap total walau SFX ditembak
        let mut m = Mixer::new([1.0; 4], true);
        m.trigger(Sfx::Attack);
        assert_eq!(peak(&mut m), 0.0);
        // master 0 = senyap; musik 0 tapi SFX tetap lewat busnya
        let mut m = Mixer::new([0.0, 1.0, 1.0, 1.0], false);
        m.trigger(Sfx::Skill);
        assert_eq!(peak(&mut m), 0.0);
        let mut m = Mixer::new([1.0, 0.0, 1.0, 1.0], false);
        assert_eq!(peak(&mut m), 0.0, "musik bus 0 harus senyap");
        m.trigger(Sfx::Attack);
        assert!(peak(&mut m) > 0.01, "SFX bus efek tetap bunyi");
        // efek 0: SFX senyap, musik tetap
        let mut m = Mixer::new([1.0, 1.0, 0.0, 1.0], false);
        m.trigger(Sfx::Attack);
        let p = peak(&mut m);
        assert!(p > 0.01 && p < 0.2, "hanya musik pelan: {p}");
    }
    #[test]
    fn glyph_alfanumerik_lengkap() {
        for c in 'A'..='Z' {
            assert!(glyph(c).iter().any(|r| r.contains('1')),
                    "glyph {c} kosong");
        }
        for c in '0'..='9' {
            assert!(glyph(c).iter().any(|r| r.contains('1')));
        }
        // huruf beda = pola beda (sampel pasangan mirip)
        assert_ne!(glyph('O'), glyph('Q'));
        assert_ne!(glyph('I'), glyph('T'));
        assert_ne!(glyph('5'), glyph('6'));
        assert_eq!(glyph('a'), glyph('A')); // case-insensitive
        assert_eq!(text_cells("FPS 60"), 24);
    }

    #[test]
    fn tps_paritas_game_utama() {
        // angka sama game utama, pitch clamp TPS, pivot bahu
        // kanan, crosshair simetris di pusat
        assert_eq!(TPS_DIST, 6.0);
        assert_eq!(TPS_FOVY, 58.0);
        assert_eq!(TPS_SHOULDER, 0.45);
        assert_eq!(tps_clamp_pitch(9.0), TPS_PITCH_MAX);
        assert_eq!(tps_clamp_pitch(-9.0), TPS_PITCH_MIN);
        assert_eq!(tps_clamp_pitch(f32::NAN), TPS_PITCH_DEFAULT);
        assert_eq!(tps_pivot((10.0, 20.0), 3.0, 0.0),
                   [10.45, 4.5, 20.0]);
        let seg = crosshair_segments();
        assert_eq!(seg.len(), 4);
        for (x0, y0, x1, y1) in seg {
            assert!((0.0..=1.0).contains(&x0)
                    && (0.0..=1.0).contains(&x1)
                    && (0.0..=1.0).contains(&y0)
                    && (0.0..=1.0).contains(&y1));
        }
        assert!(seg[0].2 < 0.5 && seg[1].0 > 0.5
                && seg[2].3 < 0.5 && seg[3].1 > 0.5);
    }

    #[test]
    fn tps_review_drag_eye_cull_lock_framing() {
        // tanda seret sama game utama: kanan yaw naik,
        // atas (dy negatif) pitch naik, bawah pitch turun
        let (y, p) = tps_drag(0.0, TPS_PITCH_DEFAULT,
                              0.1, -0.1);
        assert!(y > 0.0 && p > TPS_PITCH_DEFAULT);
        let (y, p) = tps_drag(0.0, TPS_PITCH_DEFAULT,
                              -0.1, 0.1);
        assert!(y < 0.0 && p < TPS_PITCH_DEFAULT);
        // mata: tanah datar 0, pitch bawaan jarak penuh;
        // tebing di belakang memotong pull-in; mata tidak
        // pernah di bawah tanah+0,35
        let eye = tps_eye([0.0, 1.5, 0.0], 0.0,
                          TPS_PITCH_DEFAULT, TPS_DIST,
                          |_, _| 0.0);
        assert!(eye[2] > 5.0 && eye[1] > 1.5, "{eye:?}");
        let eye = tps_eye([0.0, 1.5, 0.0], 0.0, 0.0,
                          TPS_DIST,
                          |_, z| if z > 0.9 { 3.0 } else { 0.0 });
        assert!(eye[2] < 0.9 && eye[2] >= 0.55,
            "pull-in sebelum tebing 0,9m: {eye:?}");
        let eye = tps_eye([0.0, 1.5, 0.0], 0.0,
                          TPS_PITCH_MIN, TPS_DIST,
                          |_, _| 2.0);
        assert!(eye[1] >= 2.35, "clamp tanah+0,35 {eye:?}");
        // cull frustum chunk: depan terlihat, belakang/
        // samping jauh tidak, chunk mata terlihat
        let eye = [8.0, 3.0, 8.0];
        assert!(chunk_visible((0, -2), eye, 0.0,
                              TPS_PITCH_DEFAULT, 16.0 / 9.0));
        assert!(!chunk_visible((0, 3), eye, 0.0,
                               TPS_PITCH_DEFAULT, 16.0 / 9.0));
        assert!(!chunk_visible((5, -2), eye, 0.0,
                               TPS_PITCH_DEFAULT, 16.0 / 9.0));
        assert!(chunk_visible((0, 0), eye, 0.0,
                              TPS_PITCH_DEFAULT, 16.0 / 9.0));
        // framing lock soulslike: boss lebih jauh
        let (_, _, d) = lock_framing((0.0, 0.0),
                                     (0.0, -10.0), false);
        let (_, _, bd) = lock_framing((0.0, 0.0),
                                      (0.0, -10.0), true);
        assert!(bd > d && bd <= 9.4);
    }
}
