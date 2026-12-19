// Rig karakter prosedural satu sumber: pose sendi murni dari
// state gerak/combat. voxel_person menggambar segmen mengikuti
// titik sendi ini; tangan/grip tetap hand_anchors (sumber sama
// dengan senjata), kaki IK di render3d memakai stride dari sini
// agar langkah tidak skating. Semua fungsi murni + kontinu:
// perubahan input kecil -> pose berubah kecil (anti pop).

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RigInput {
    pub walk: f32,       // fase gait (radian, dari jarak tempuh)
    pub speed: f32,      // 0 diam .. 1 sprint (analog)
    pub move_dot: f32,   // 1 maju, 0 strafe, -1 backpedal
    pub move_side: f32,  // -1 strafe kiri .. 1 kanan
    pub time: f32,
    pub moving: bool,
    pub air: f32,        // 0 tanah .. 1 udara penuh
    pub land: f32,       // settle mendarat 0..1
    pub turn: f32,       // lean belokan -1..1
    pub accel: f32,      // -1 rem .. 1 akselerasi
    pub combat: f32,     // 0 santai .. 1 stance tempur penuh
    pub hurt: f32,       // 0..1 flinch
    pub dead: f32,       // 0 hidup .. 1 tumbang penuh
    pub seated: f32,     // 0 berdiri .. 1 duduk perahu
    pub quality: u8,     // 0 Rendah (LOD) 1 Sedang 2 Tinggi
    pub armor: f32,      // 0 kain .. 1 zirah berat (Muse)
}
impl Default for RigInput {
    fn default() -> Self {
        RigInput { walk: 0.0, speed: 0.0, move_dot: 1.0,
                   move_side: 0.0, time: 0.0, moving: false,
                   air: 0.0, land: 0.0, turn: 0.0, accel: 0.0,
                   combat: 0.0, hurt: 0.0, dead: 0.0, seated: 0.0,
                   quality: 1, armor: 0.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RigPose {
    pub pelvis_y: f32,      // offset vertikal pelvis (m)
    pub pelvis_roll: f32,   // miring samping pelvis (rad)
    pub pelvis_yaw: f32,
    pub spine_pitch: f32,   // segmen spine bawah
    pub spine_yaw: f32,
    pub chest_pitch: f32,   // segmen dada
    pub chest_yaw: f32,
    pub chest_roll: f32,
    pub neck_pitch: f32,
    pub neck_yaw: f32,
    pub head_pitch: f32,
    pub head_yaw: f32,
    pub shoulder_lift: [f32; 2], // [kiri, kanan] m
    pub elbow_bend: [f32; 2],    // tambahan tekuk siku rad
    pub wrist_bend: [f32; 2],    // tekuk pergelangan rad
    pub hip_swing: [f32; 2],     // ayun paha rad
    pub knee_bend: [f32; 2],     // tekuk lutut rad (>=0)
    pub ankle_pitch: [f32; 2],   // pitch kaki rad
    pub stride: f32,        // panjang langkah m (anti skating)
    pub weight_shift: f32,  // geser berat samping m
    pub breath: f32,        // napas idle 0..1
    pub cloth: f32,         // secondary kain/obi/rok
    pub hair: f32,          // secondary rambut
    pub detail: bool,       // LOD: segmen secondary digambar
    pub pauldron_lag: [f32; 2], // secondary pelat bahu (m, tertinggal fase)
    pub tabard_sway: f32,   // ayun ujung tabard (m samping)
    pub tabard_lift: f32,   // ujung tabard terangkat ke belakang (m)
}

fn cl(v: f32, lo: f32, hi: f32) -> f32 {
    if v.is_finite() { v.clamp(lo, hi) } else { 0.0 }
}
fn sm(v: f32) -> f32 { let t = cl(v, 0.0, 1.0); t * t * (3.0 - 2.0 * t) }

pub(crate) fn solve_rig(i: RigInput) -> RigPose {
    let speed = cl(i.speed, 0.0, 1.0);
    let dot = cl(i.move_dot, -1.0, 1.0);
    let side = cl(i.move_side, -1.0, 1.0);
    let air = cl(i.air, 0.0, 1.0);
    let land = cl(i.land, 0.0, 1.0);
    let dead = sm(i.dead);
    let seated = sm(i.seated);
    let combat = cl(i.combat, 0.0, 1.0);
    let armor = cl(i.armor, 0.0, 1.0);
    let hurt = cl(i.hurt, 0.0, 1.0);
    let tm = if i.time.is_finite() { i.time } else { 0.0 };
    let gait = if i.moving { sm(speed) } else { 0.0 };
    let ph = if i.walk.is_finite() { i.walk } else { 0.0 };
    let (s1, c1) = (ph.sin(), ph.cos());
    // stride ikut kecepatan analog: kaki menapak sejauh badan
    // bergerak per setengah siklus -> tidak skating.
    let stride = (0.34 + 0.52 * speed) * gait * dot.abs().max(0.30);
    // zirah: bob lebih dalam (massa), napas idle lebih terasa
    // di dada, stance dasar sedikit jongkok, lean start/stop
    // dari accel + kecepatan (massa tertinggal saat mulai jalan)
    let bob = -(0.028 + 0.020 * armor) * gait * (2.0 * ph).cos().abs()
        + (0.012 + 0.008 * armor) * (tm * 1.7).sin() * (1.0 - gait);
    let crouch = 0.10 * land + 0.07 * combat + 0.34 * seated
        + 0.55 * dead + 0.025 * armor * (1.0 - seated);
    let lean = (0.10 + 0.05 * armor) * gait * dot
        + (0.14 + 0.10 * armor) * cl(i.accel, -1.0, 1.0)
        + 0.16 * combat - 0.30 * hurt + 0.85 * dead
        - 0.10 * seated;
    // counter-rotation: pelvis vs dada berlawanan fase gait,
    // kepala menstabilkan pandangan (neck melawan chest).
    let pelvis_yaw = 0.16 * gait * s1 * dot + 0.10 * combat;
    let chest_yaw = -0.20 * gait * s1 * dot - 0.22 * combat
        + 0.28 * side * gait;
    let head_yaw = -(0.55 + 0.25 * armor) * chest_yaw
        + 0.10 * (tm * 0.37).sin() * (1.0 - gait)
            * (1.0 - combat);
    let leg = |sgn: f32| {
        let p = ph + if sgn > 0.0 { 0.0 } else { std::f32::consts::PI };
        let swing = p.sin() * (0.30 + 0.55 * speed) * gait * dot
            + 0.55 * air * sgn - 1.35 * seated + 0.25 * dead;
        // lutut menekuk saat kaki ayun (fase naik) + udara +
        // mendarat + duduk; kaki tumpu hampir lurus.
        let lift = (-p.cos()).max(0.0);
        let knee = 0.12 + (0.95 - 0.18 * armor) * lift * gait + 0.85 * air
            + 0.55 * land + 1.45 * seated + 0.30 * combat;
        let ankle = -(0.35 + 0.15 * armor) * p.sin() * gait * dot
            + 0.45 * lift * gait - 0.30 * air + 0.55 * seated;
        (swing, knee, ankle)
    };
    let (hl, kl, al) = leg(-1.0);
    let (hr, kr, ar) = leg(1.0);
    let arm_amp = (0.35 + 0.65 * speed) * gait;
    RigPose {
        pelvis_y: bob - crouch,
        pelvis_roll: (0.07 + 0.035 * armor) * gait * c1 + 0.10 * cl(i.turn, -1.0, 1.0)
            + 0.18 * side * gait,
        pelvis_yaw,
        spine_pitch: lean * 0.45,
        spine_yaw: pelvis_yaw * 0.5,
        chest_pitch: lean * 0.55 + 0.03 * (tm * 1.7).sin()
            * (1.0 - gait),
        chest_yaw,
        chest_roll: -0.06 * gait * c1 - 0.08 * cl(i.turn, -1.0, 1.0),
        neck_pitch: -lean * 0.35 + 0.22 * hurt,
        neck_yaw: head_yaw * 0.45,
        head_pitch: -lean * 0.25 + 0.30 * hurt + 0.35 * dead
            + 0.05 * (tm * 0.53).sin() * (1.0 - gait),
        head_yaw,
        shoulder_lift: [
            0.030 * arm_amp * (ph - 0.35 * armor).sin() + 0.02 * combat,
            -0.030 * arm_amp * (ph - 0.35 * armor).sin() + 0.02 * combat],
        elbow_bend: [
            0.35 + 0.12 * armor + 0.45 * arm_amp * (-s1).max(0.0) + 0.30 * combat,
            0.35 + 0.12 * armor + 0.45 * arm_amp * s1.max(0.0) + 0.30 * combat],
        wrist_bend: [
            0.18 * (ph + 0.7).sin() * gait + 0.25 * combat,
            0.18 * (ph + std::f32::consts::PI + 0.7).sin() * gait
                + 0.25 * combat],
        hip_swing: [hl, hr],
        knee_bend: [kl, kr],
        ankle_pitch: [al, ar],
        stride,
        weight_shift: (0.045 + 0.025 * armor) * gait * c1 + 0.05 * side * gait
            + 0.03 * cl(i.turn, -1.0, 1.0),
        breath: 0.5 + 0.5 * (tm * 1.7).sin(),
        cloth: 0.10 * (ph - 0.9 - 0.5 * armor).sin() * gait
            + 0.05 * (tm * 2.3).sin() * (1.0 - gait)
            - (0.22 + 0.12 * armor) * cl(i.accel, -1.0, 1.0),
        hair: 0.08 * (ph - 1.3).sin() * gait
            + 0.04 * (tm * 1.9 + 1.0).sin() * (1.0 - gait)
            - 0.18 * cl(i.accel, -1.0, 1.0),
        pauldron_lag: [
            armor * (0.018 * (ph - 1.1).sin() * gait
                     + 0.010 * (tm * 1.7).sin() * (1.0 - gait)),
            armor * (-0.018 * (ph - 1.1).sin() * gait
                     + 0.010 * (tm * 1.7).sin() * (1.0 - gait))],
        tabard_sway: armor * (0.05 * (ph - 1.2).sin() * gait
            + 0.06 * side * gait + 0.04 * cl(i.turn, -1.0, 1.0)
            + 0.015 * (tm * 2.0).sin() * (1.0 - gait)),
        tabard_lift: armor * (0.10 * gait * dot.max(0.0)
            + 0.16 * air + 0.06 * land),
        detail: i.quality > 0,
    }
}

/// Ekspresi wajah Muse: 0 idle, 1 combat (alis turun,
/// rahang kencang), 2 hurt/guard-break (mata menyipit,
/// mulut terbuka). Hurt menang atas combat.
pub(crate) fn face_expr(hurt: f32, broken: f32, combat: bool) -> u8 {
    if hurt > 0.25 || broken > 0.05 { 2 }
    else if combat { 1 } else { 0 }
}

/// Blend dua pose (upper/lower atau antar state) tanpa pop.
pub(crate) fn blend_rig(a: RigPose, b: RigPose, t: f32) -> RigPose {
    let t = sm(t);
    let m = |x: f32, y: f32| x + (y - x) * t;
    let m2 = |x: [f32; 2], y: [f32; 2]| [m(x[0], y[0]), m(x[1], y[1])];
    RigPose {
        pelvis_y: m(a.pelvis_y, b.pelvis_y),
        pelvis_roll: m(a.pelvis_roll, b.pelvis_roll),
        pelvis_yaw: m(a.pelvis_yaw, b.pelvis_yaw),
        spine_pitch: m(a.spine_pitch, b.spine_pitch),
        spine_yaw: m(a.spine_yaw, b.spine_yaw),
        chest_pitch: m(a.chest_pitch, b.chest_pitch),
        chest_yaw: m(a.chest_yaw, b.chest_yaw),
        chest_roll: m(a.chest_roll, b.chest_roll),
        neck_pitch: m(a.neck_pitch, b.neck_pitch),
        neck_yaw: m(a.neck_yaw, b.neck_yaw),
        head_pitch: m(a.head_pitch, b.head_pitch),
        head_yaw: m(a.head_yaw, b.head_yaw),
        shoulder_lift: m2(a.shoulder_lift, b.shoulder_lift),
        elbow_bend: m2(a.elbow_bend, b.elbow_bend),
        wrist_bend: m2(a.wrist_bend, b.wrist_bend),
        hip_swing: m2(a.hip_swing, b.hip_swing),
        knee_bend: m2(a.knee_bend, b.knee_bend),
        ankle_pitch: m2(a.ankle_pitch, b.ankle_pitch),
        stride: m(a.stride, b.stride),
        weight_shift: m(a.weight_shift, b.weight_shift),
        breath: m(a.breath, b.breath),
        cloth: m(a.cloth, b.cloth),
        hair: m(a.hair, b.hair),
        pauldron_lag: m2(a.pauldron_lag, b.pauldron_lag),
        tabard_sway: m(a.tabard_sway, b.tabard_sway),
        tabard_lift: m(a.tabard_lift, b.tabard_lift),
        detail: if t < 0.5 { a.detail } else { b.detail },
    }
}

/// Titik pergelangan di antara siku dan tangan grip: lengan
/// bawah dua segmen (siku->pergelangan->tangan), tangan tetap
/// persis di grip senjata.
pub(crate) fn wrist_point(elbow: (f32, f32, f32),
                          hand: (f32, f32, f32),
                          bend: f32) -> (f32, f32, f32) {
    let t = 0.72;
    let lift = bend.clamp(-1.0, 1.0) * 0.045;
    (elbow.0 + (hand.0 - elbow.0) * t,
     elbow.1 + (hand.1 - elbow.1) * t + lift,
     elbow.2 + (hand.2 - elbow.2) * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn inp() -> RigInput {
        RigInput { walk: 1.0, speed: 0.6, moving: true,
                   time: 2.0, ..Default::default() }
    }
    #[test]
    fn rig_kontinu_tanpa_pop() {
        // input berubah kecil -> semua sendi berubah kecil
        let a = solve_rig(inp());
        let mut j = inp(); j.walk += 0.01; j.time += 0.01;
        j.speed += 0.01; j.accel += 0.01;
        let b = solve_rig(j);
        for (x, y) in [(a.pelvis_y, b.pelvis_y),
                       (a.chest_yaw, b.chest_yaw),
                       (a.head_yaw, b.head_yaw),
                       (a.hip_swing[0], b.hip_swing[0]),
                       (a.knee_bend[1], b.knee_bend[1]),
                       (a.stride, b.stride)] {
            assert!((x - y).abs() < 0.05, "{x} -> {y}");
        }
    }
    #[test]
    fn rig_gait_stride_ikut_kecepatan() {
        let slow = solve_rig(RigInput { speed: 0.2, ..inp() });
        let fast = solve_rig(RigInput { speed: 1.0, ..inp() });
        assert!(fast.stride > slow.stride + 0.2);
        assert!(fast.hip_swing[0].abs() >= slow.hip_swing[0].abs());
        // diam: stride nol, napas jalan
        let idle = solve_rig(RigInput { moving: false, speed: 0.0,
                                        ..inp() });
        assert_eq!(idle.stride, 0.0);
        assert!(idle.breath > 0.0 && idle.breath < 1.0);
    }
    #[test]
    fn rig_counter_rotation_dan_kepala_stabil() {
        let p = solve_rig(inp());
        assert!(p.pelvis_yaw * p.chest_yaw <= 0.0,
                "pelvis {} dada {}", p.pelvis_yaw, p.chest_yaw);
        assert!(p.head_yaw.abs() < p.chest_yaw.abs() + 0.11);
    }
    #[test]
    fn rig_duduk_tumbang_udara() {
        let sit = solve_rig(RigInput { seated: 1.0, moving: false,
                                       ..inp() });
        assert!(sit.knee_bend[0] > 1.2 && sit.pelvis_y < -0.25);
        let dead = solve_rig(RigInput { dead: 1.0, moving: false,
                                        ..inp() });
        assert!(dead.pelvis_y < -0.45 && dead.spine_pitch > 0.3);
        let air = solve_rig(RigInput { air: 1.0, ..inp() });
        assert!(air.knee_bend[0] > solve_rig(inp()).knee_bend[0]);
    }
    #[test]
    fn rig_blend_dan_wrist() {
        let a = solve_rig(inp());
        let b = solve_rig(RigInput { combat: 1.0, ..inp() });
        assert_eq!(blend_rig(a, b, 0.0).chest_yaw, a.chest_yaw);
        assert_eq!(blend_rig(a, b, 1.0).chest_yaw, b.chest_yaw);
        let mid = blend_rig(a, b, 0.5).chest_yaw;
        assert!(mid > a.chest_yaw.min(b.chest_yaw)
                && mid < a.chest_yaw.max(b.chest_yaw));
        // pergelangan di antara siku dan grip, grip tidak pindah
        let w = wrist_point((0.0, 1.0, 0.0), (0.5, 1.2, 0.0), 0.5);
        assert!(w.0 > 0.0 && w.0 < 0.5 && w.1 > 1.0);
        // LOD Rendah: detail mati
        assert!(!solve_rig(RigInput { quality: 0, ..inp() }).detail);
    }
    #[test]
    fn rig_zirah_berat_dan_ekspresi() {
        let kain = solve_rig(inp());
        let baja = solve_rig(RigInput { armor: 1.0, ..inp() });
        // massa: bob/roll/weight-shift lebih besar, kepala
        // lebih stabil, secondary pauldron/tabard hidup
        assert!(baja.pelvis_y < kain.pelvis_y);
        assert!(baja.weight_shift.abs() > kain.weight_shift.abs());
        assert!((baja.chest_yaw + baja.head_yaw).abs()
                < (kain.chest_yaw + kain.head_yaw).abs());
        assert!(baja.pauldron_lag[0].abs() > 0.0);
        assert!(baja.tabard_lift > 0.0);
        assert_eq!(kain.pauldron_lag, [0.0, 0.0]);
        // stride anti-skating tidak berubah oleh zirah
        assert_eq!(baja.stride, kain.stride);
        assert_eq!(face_expr(0.0, 0.0, false), 0);
        assert_eq!(face_expr(0.0, 0.0, true), 1);
        assert_eq!(face_expr(0.9, 0.0, true), 2);
        assert_eq!(face_expr(0.0, 0.5, false), 2);
    }
    #[test]
    fn rig_input_rusak_aman() {
        let p = solve_rig(RigInput { walk: f32::NAN, speed: f32::INFINITY,
                                     move_dot: f32::NAN, ..inp() });
        assert!(p.pelvis_y.is_finite() && p.stride.is_finite());
    }
}
