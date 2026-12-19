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
    pub agile: f32,      // 0 biasa .. 1 miko lincah (Hana)
}
impl Default for RigInput {
    fn default() -> Self {
        RigInput { walk: 0.0, speed: 0.0, move_dot: 1.0,
                   move_side: 0.0, time: 0.0, moving: false,
                   air: 0.0, land: 0.0, turn: 0.0, accel: 0.0,
                   combat: 0.0, hurt: 0.0, dead: 0.0, seated: 0.0,
                   quality: 1, armor: 0.0, agile: 0.0 }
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
    pub ribbon_sway: [f32; 2], // ekor pita merah Hana (m samping)
    pub sleeve_sway: [f32; 2], // ujung lengan kimono tertinggal (m)
    pub hakama_sway: f32,   // ayun ujung hakama/rok (m samping)
    pub hakama_lift: f32,   // ujung hakama terangkat (m)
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
    let agile = cl(i.agile, 0.0, 1.0);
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
    let bob = -(0.028 + 0.020 * armor - 0.008 * agile) * gait
            * (2.0 * ph).cos().abs()
        + 0.010 * agile * gait * (2.0 * ph).sin().abs()
        + (0.012 + 0.008 * armor)
            * (tm * (1.7 + 0.6 * agile)).sin() * (1.0 - gait);
    let crouch = 0.10 * land + 0.07 * (1.0 - 0.30 * agile) * combat
        + 0.34 * seated + 0.55 * dead
        + (0.025 * armor - 0.015 * agile) * (1.0 - seated);
    let lean = (0.10 + 0.05 * armor + 0.04 * agile) * gait * dot
        + (0.14 + 0.10 * armor + 0.06 * agile)
            * cl(i.accel, -1.0, 1.0)
        + 0.16 * combat - 0.30 * hurt + 0.85 * dead
        - 0.10 * seated;
    // counter-rotation: pelvis vs dada berlawanan fase gait,
    // kepala menstabilkan pandangan (neck melawan chest).
    let pelvis_yaw = (0.16 + 0.04 * agile) * gait * s1 * dot
        + 0.10 * combat;
    let chest_yaw = -(0.20 + 0.05 * agile) * gait * s1 * dot
        - 0.22 * combat
        + 0.28 * side * gait;
    let head_yaw = -(0.55 + 0.25 * armor + 0.15 * agile) * chest_yaw
        + 0.10 * (tm * 0.37).sin() * (1.0 - gait)
            * (1.0 - combat);
    let leg = |sgn: f32| {
        let p = ph + if sgn > 0.0 { 0.0 } else { std::f32::consts::PI };
        let swing = p.sin() * (0.30 + 0.55 * speed) * gait * dot
            + 0.55 * air * sgn - 1.35 * seated + 0.25 * dead;
        // lutut menekuk saat kaki ayun (fase naik) + udara +
        // mendarat + duduk; kaki tumpu hampir lurus.
        let lift = (-p.cos()).max(0.0);
        let knee = 0.12 + (0.95 - 0.18 * armor + 0.25 * agile)
            * lift * gait + 0.85 * air
            + 0.55 * land + 1.45 * seated + 0.30 * combat;
        let ankle = -(0.35 + 0.15 * armor + 0.10 * agile)
                * p.sin() * gait * dot
            + (0.45 + 0.15 * agile) * lift * gait
            - 0.30 * air + 0.55 * seated;
        (swing, knee, ankle)
    };
    let (hl, kl, al) = leg(-1.0);
    let (hr, kr, ar) = leg(1.0);
    let arm_amp = (0.35 + 0.65 * speed) * gait;
    RigPose {
        pelvis_y: bob - crouch,
        pelvis_roll: (0.07 + 0.035 * armor - 0.015 * agile)
            * gait * c1 + 0.10 * cl(i.turn, -1.0, 1.0)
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
            (0.030 + 0.012 * agile) * arm_amp
                * (ph - 0.35 * armor + 0.30 * agile).sin()
                + 0.02 * combat,
            -(0.030 + 0.012 * agile) * arm_amp
                * (ph - 0.35 * armor + 0.30 * agile).sin()
                + 0.02 * combat],
        elbow_bend: [
            0.35 + 0.12 * armor - 0.08 * agile
                + (0.45 + 0.15 * agile) * arm_amp * (-s1).max(0.0)
                + 0.30 * combat,
            0.35 + 0.12 * armor - 0.08 * agile
                + (0.45 + 0.15 * agile) * arm_amp * s1.max(0.0)
                + 0.30 * combat],
        wrist_bend: [
            0.18 * (ph + 0.7).sin() * gait + 0.25 * combat,
            0.18 * (ph + std::f32::consts::PI + 0.7).sin() * gait
                + 0.25 * combat],
        hip_swing: [hl, hr],
        knee_bend: [kl, kr],
        ankle_pitch: [al, ar],
        stride,
        weight_shift: (0.045 + 0.025 * armor - 0.015 * agile)
            * gait * c1 + (0.05 + 0.02 * agile) * side * gait
            + 0.03 * cl(i.turn, -1.0, 1.0),
        breath: 0.5 + 0.5 * (tm * 1.7).sin(),
        cloth: (0.10 + 0.05 * agile)
                * (ph - 0.9 - 0.5 * armor - 0.4 * agile).sin() * gait
            + 0.05 * (tm * 2.3).sin() * (1.0 - gait)
            - (0.22 + 0.12 * armor + 0.06 * agile)
                * cl(i.accel, -1.0, 1.0),
        hair: (0.08 + 0.05 * agile) * (ph - 1.3 - 0.3 * agile).sin()
                * gait
            + 0.04 * (tm * 1.9 + 1.0).sin() * (1.0 - gait)
            - (0.18 + 0.08 * agile) * cl(i.accel, -1.0, 1.0),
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
        // Hana: pita/lengan/hakama tertinggal fase lebih jauh
        // dari badan (kain ringan), terangkat saat lari/udara.
        ribbon_sway: [
            agile * (0.07 * (ph - 1.7).sin() * gait
                + 0.05 * side * gait
                + 0.04 * cl(i.turn, -1.0, 1.0)
                - 0.06 * cl(i.accel, -1.0, 1.0)
                + 0.02 * (tm * 2.6).sin() * (1.0 - gait)),
            agile * (-0.07 * (ph - 1.7).sin() * gait
                + 0.05 * side * gait
                + 0.04 * cl(i.turn, -1.0, 1.0)
                - 0.06 * cl(i.accel, -1.0, 1.0)
                + 0.02 * (tm * 2.6 + 0.8).sin() * (1.0 - gait))],
        sleeve_sway: [
            agile * (0.05 * (ph - 1.4).sin() * gait
                - 0.05 * cl(i.accel, -1.0, 1.0)
                + 0.08 * air + 0.03 * land),
            agile * (-0.05 * (ph - 1.4).sin() * gait
                - 0.05 * cl(i.accel, -1.0, 1.0)
                + 0.08 * air + 0.03 * land)],
        hakama_sway: agile * (0.06 * (ph - 1.1).sin() * gait
            + 0.07 * side * gait + 0.05 * cl(i.turn, -1.0, 1.0)
            + 0.02 * (tm * 2.2).sin() * (1.0 - gait)),
        hakama_lift: agile * (0.08 * gait * dot.max(0.0)
            + 0.14 * air + 0.05 * land),
        detail: i.quality > 0,
    }
}

/// Ekspresi wajah hero (Muse/Hana): 0 idle, 1 combat (alis turun,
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
        ribbon_sway: m2(a.ribbon_sway, b.ribbon_sway),
        sleeve_sway: m2(a.sleeve_sway, b.sleeve_sway),
        hakama_sway: m(a.hakama_sway, b.hakama_sway),
        hakama_lift: m(a.hakama_lift, b.hakama_lift),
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


// ---- Skeleton sendi manusia (remake Muse) ----
// Hierarki nyata: pelvis->spine_bawah->spine_atas->chest->
// clavicle->shoulder->elbow->wrist->finger, neck->head,
// hip->knee->ankle->toe. FK torso, IK dua tulang lengan/kaki,
// batas sendi manusia, badan mengikuti arc senjata.
pub(crate) const J_PELVIS: usize = 0;
pub(crate) const J_SPINE_LO: usize = 1;
pub(crate) const J_SPINE_HI: usize = 2;
pub(crate) const J_CHEST: usize = 3;
pub(crate) const J_NECK: usize = 4;
pub(crate) const J_HEAD: usize = 5;
// per sisi s=0 kiri,1 kanan: clav,sh,el,wr,finger,hip,knee,ank,toe
pub(crate) fn j_side(s: usize, k: usize) -> usize { 6 + s * 9 + k }
pub(crate) const JOINTS: usize = 24;
// batas sudut sendi manusia (rad): elbow/knee hanya menekuk
// satu arah, spine/chest yaw terbatas, ankle/toe terbatas.
pub(crate) const LIMITS: [(f32, f32); 8] = [
    (-0.7, 0.7),   // pelvis yaw/pitch
    (-0.55, 0.55), // spine yaw
    (-0.45, 0.85), // chest pitch
    (-1.2, 1.2),   // neck/head yaw
    (0.08, 2.55),  // elbow
    (-1.1, 1.1),   // wrist
    (0.03, 2.35),  // knee
    (-0.75, 0.75), // ankle/toe
];
fn lim(v: f32, k: usize) -> f32 { cl(v, LIMITS[k].0, LIMITS[k].1) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WeaponMotion {
    pub body_yaw: f32,    // putaran badan penuh (spin)
    pub pelvis_yaw: f32, pub chest_yaw: f32,
    pub chest_pitch: f32, pub pelvis_pitch: f32,
    pub head_yaw: f32,    // counter agar pandangan stabil
    pub crouch: f32, pub foot_pivot: f32, // tumit/jari pivot
}
/// Badan mengikuti senjata: H torso twist mengikuti sweep,
/// V torso mundur saat ancang lalu membungkuk saat slam,
/// spin badan berputar 360 (bukan hanya bilah).
/// kind: 0 horizontal, 1 vertikal, 2 spin, 3 lain.
pub(crate) fn weapon_motion(weapon: i8, atk: f32, kind: u8,
                            sign: f32, guard: bool) -> WeaponMotion {
    let z = WeaponMotion { body_yaw: 0.0, pelvis_yaw: 0.0,
        chest_yaw: 0.0, chest_pitch: 0.0, pelvis_pitch: 0.0,
        head_yaw: 0.0, crouch: 0.0, foot_pivot: 0.0 };
    if weapon < 0 || atk < 0.0 {
        return if guard { WeaponMotion { chest_yaw: -0.35,
            pelvis_yaw: -0.15, chest_pitch: 0.18,
            head_yaw: 0.20, crouch: 0.05, ..z } } else { z };
    }
    let a = cl(atk, 0.0, 1.0);
    let sg = if sign < 0.0 { -1.0 } else { 1.0 };
    // fase ancang-aksi-pulih sama timing combo lama
    let sweep = sm((a - 0.18) / 0.55);
    match (weapon, kind) {
        (0, 2) => { // spin: karakter yang memutar 360
            let p = sm((a - 0.10) / 0.72);
            WeaponMotion { body_yaw: sg * std::f32::consts::TAU * p,
                pelvis_yaw: sg * 0.25 * (p * std::f32::consts::PI).sin(),
                chest_yaw: sg * 0.35 * (p * std::f32::consts::PI).sin(),
                chest_pitch: 0.22 * (p * std::f32::consts::PI).sin(),
                head_yaw: -sg * 0.30 * (p * std::f32::consts::PI).sin(),
                crouch: 0.08 * (p * std::f32::consts::PI).sin(),
                foot_pivot: (p * std::f32::consts::TAU).sin(),
                ..z }
        }
        (0, 1) => { // vertikal: tangan atas->bawah, torso ikut
            let (pitch, crouch) = if a < 0.34 {
                (-0.38 * sm(a / 0.34), -0.03 * sm(a / 0.34))
            } else if a < 0.64 {
                let k = sm((a - 0.34) / 0.30);
                (-0.38 + 1.05 * k, -0.03 + 0.16 * k)
            } else {
                let k = sm((a - 0.64) / 0.36);
                (0.67 - 0.52 * k, 0.13 - 0.13 * k)
            };
            WeaponMotion { chest_pitch: pitch,
                pelvis_pitch: pitch * 0.45, crouch,
                chest_yaw: 0.12, pelvis_yaw: 0.05,
                head_yaw: -0.06, foot_pivot: pitch * 0.5, ..z }
        }
        (0, _) => { // horizontal: twist pelvis->chest berurutan
            let tw = sg * (-0.95 + 1.90 * sweep);
            WeaponMotion { chest_yaw: tw, pelvis_yaw: tw * 0.48,
                chest_pitch: 0.16 + 0.10 * sweep,
                head_yaw: -tw * 0.42, crouch: 0.06,
                foot_pivot: tw * 0.35, ..z }
        }
        (1, _) => WeaponMotion { chest_yaw: -0.5 + sweep,
            pelvis_yaw: -0.25 + 0.5 * sweep, chest_pitch: 0.25,
            head_yaw: 0.2 - 0.4 * sweep, crouch: 0.07, ..z },
        (2, _) => WeaponMotion { chest_yaw: -0.55,
            pelvis_yaw: -0.2, head_yaw: 0.35, crouch: 0.04, ..z },
        _ => WeaponMotion { chest_pitch: -0.15 + 0.4 * sweep,
            chest_yaw: 0.3 * (sweep - 0.5), crouch: 0.03, ..z },
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Skeleton {
    pub joints: [[f32; 3]; JOINTS], // (lat, fwd, up) lokal
    pub angles: [f32; 8],           // ter-clamp LIMITS
    pub grip_err: f32,              // m, 0 = tangan persis grip
}
type V3 = [f32; 3];
fn vadd(a: V3, b: V3) -> V3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
fn vsub(a: V3, b: V3) -> V3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn vmul(a: V3, k: f32) -> V3 { [a[0]*k, a[1]*k, a[2]*k] }
fn vdot(a: V3, b: V3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
fn vlen(a: V3) -> f32 { vdot(a, a).sqrt() }
fn vnorm(a: V3) -> V3 { let l = vlen(a).max(1e-5); vmul(a, 1.0/l) }
/// IK dua tulang analitik: sendi tengah + sudut tekuk.
fn ik2(root: V3, target: V3, l1: f32, l2: f32, pole: V3)
       -> (V3, f32, f32) {
    let d = vsub(target, root);
    let raw = vlen(d).max(1e-5);
    let dist = raw.min((l1 + l2) * 0.995);
    let dir = vmul(d, 1.0 / raw);
    let a = ((l1*l1 - l2*l2 + dist*dist) / (2.0*dist))
        .clamp(-l1, l1);
    let h = (l1*l1 - a*a).max(0.0).sqrt();
    let bend = vnorm(vsub(pole, vmul(dir, vdot(pole, dir))));
    let mid = vadd(vadd(root, vmul(dir, a)), vmul(bend, h));
    // sudut tekuk dari hukum cosinus
    let cosang = ((l1*l1 + l2*l2 - dist*dist)
                  / (2.0*l1*l2)).clamp(-1.0, 1.0);
    (mid, std::f32::consts::PI - cosang.acos(), raw - dist)
}
/// FK torso + IK lengan ke grip + IK kaki gait.
/// grips: (kanan, kiri) lokal (lat,fwd,up) hand_anchors.
pub(crate) fn solve_skeleton(pose: RigPose, m: WeaponMotion,
                             grips: (V3, V3)) -> Skeleton {
    let mut j = [[0.0f32; 3]; JOINTS];
    let py = lim(m.pelvis_yaw + pose.pelvis_yaw, 0);
    let pp = lim(m.pelvis_pitch, 0);
    let cy = lim(m.chest_yaw + pose.chest_yaw, 1);
    let cp = lim(m.chest_pitch + pose.chest_pitch, 2);
    // rantai torso: tiap segmen pitch/yaw bertahap (bebas,
    // tidak satu kotak kaku)
    let seg = |from: V3, len: f32, yaw: f32, pitch: f32| -> V3 {
        vadd(from, [len * yaw.sin() * 0.6,
                    len * pitch.sin(),
                    len * pitch.cos() * yaw.cos().abs().max(0.7)])
    };
    j[J_PELVIS] = [pose.weight_shift, 0.0, 0.92 + pose.pelvis_y
                   - m.crouch];
    j[J_SPINE_LO] = seg(j[J_PELVIS], 0.15, py * 0.5, pp + cp * 0.25);
    j[J_SPINE_HI] = seg(j[J_SPINE_LO], 0.15,
                        (py + cy) * 0.5, pp + cp * 0.55);
    j[J_CHEST] = seg(j[J_SPINE_HI], 0.16, cy, cp * 0.85);
    let hy = lim(m.head_yaw + pose.head_yaw, 3);
    j[J_NECK] = seg(j[J_CHEST], 0.11, cy * 0.4 + hy * 0.4,
                    cp * 0.4 + pose.neck_pitch);
    j[J_HEAD] = seg(j[J_NECK], 0.17, hy, pose.head_pitch);
    let mut grip_err = 0.0f32;
    let mut elbow_a = 0.0f32;
    let mut knee_a = 0.0f32;
    for s in 0..2 {
        let sgn = if s == 0 { -1.0 } else { 1.0 };
        // clavicle berputar ikut chest, shoulder lift rig
        let clav = vadd(j[J_CHEST],
            [sgn * 0.16 * cy.cos(), -sgn * 0.16 * cy.sin(),
             0.10 + pose.shoulder_lift[s] * 0.5]);
        let sh = vadd(clav,
            [sgn * 0.18 * cy.cos(), -sgn * 0.18 * cy.sin(),
             pose.shoulder_lift[s] * 0.5]);
        j[j_side(s, 0)] = clav;
        j[j_side(s, 1)] = sh;
        let grip = if s == 1 { grips.0 } else { grips.1 };
        // pole siku: keluar-belakang-bawah (manusia)
        let (elb, ea, err) = ik2(sh, grip, 0.34, 0.36,
                                 [sgn, -0.55, -0.85]);
        grip_err = grip_err.max(err);
        elbow_a = elbow_a.max(ea);
        j[j_side(s, 2)] = elb;
        // wrist sebelum grip, finger melengkung menggenggam
        let fore = vnorm(vsub(grip, elb));
        j[j_side(s, 3)] = vsub(grip, vmul(fore, 0.09));
        j[j_side(s, 4)] = vadd(grip, [sgn * 0.03, 0.02, -0.045]);
        // kaki: hip dari pelvis yaw, foot target gait/stance,
        // knee pole ke depan, toe pivot tumit-jari
        let hip = vadd(j[J_PELVIS],
            [sgn * 0.17 * py.cos(), -sgn * 0.17 * py.sin(), -0.06]);
        let fwd = pose.hip_swing[s].sin() * (0.22 + pose.stride * 0.4)
            + m.foot_pivot * sgn * 0.05;
        let lift = pose.knee_bend[s].clamp(0.0, 1.6) * 0.10;
        let foot = [sgn * 0.19, fwd, lift.max(0.02)];
        let (knee, ka, _) = ik2(hip, foot, 0.44, 0.44,
                                [0.0, 1.0, 0.15]);
        knee_a = knee_a.max(ka);
        j[j_side(s, 5)] = hip;
        j[j_side(s, 6)] = knee;
        j[j_side(s, 7)] = foot;
        j[j_side(s, 8)] = [foot[0],
            foot[1] + 0.15 * pose.ankle_pitch[s].cos(),
            (foot[2] + 0.15 * pose.ankle_pitch[s].sin()
             + m.foot_pivot * 0.03).max(0.01)];
    }
    Skeleton { joints: j, grip_err,
        angles: [py, cy, cp, hy, lim(elbow_a, 4),
                 lim(pose.wrist_bend[1], 5), lim(knee_a, 6),
                 lim(pose.ankle_pitch[1], 7)] }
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
        let mut j = inp(); j.agile = 1.0;
        let a = solve_rig(j);
        j.walk += 0.01; j.time += 0.01;
        j.speed += 0.01; j.accel += 0.01;
        let b = solve_rig(j);
        for (x, y) in [(a.pelvis_y, b.pelvis_y),
                       (a.chest_yaw, b.chest_yaw),
                       (a.head_yaw, b.head_yaw),
                       (a.hip_swing[0], b.hip_swing[0]),
                       (a.knee_bend[1], b.knee_bend[1]),
                       (a.ribbon_sway[0], b.ribbon_sway[0]),
                       (a.sleeve_sway[1], b.sleeve_sway[1]),
                       (a.hakama_sway, b.hakama_sway),
                       (a.hakama_lift, b.hakama_lift),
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
    fn rig_hana_lincah_kontras_zirah() {
        let kain = solve_rig(inp());
        let baja = solve_rig(RigInput { armor: 1.0, ..inp() });
        let hana = solve_rig(RigInput { agile: 1.0, ..inp() });
        // ringan: pelvis lebih tinggi dari zirah, lutut ayun
        // lebih tinggi, twist lebih besar, kepala stabil
        assert!(hana.pelvis_y > baja.pelvis_y);
        assert!(hana.knee_bend[0] > kain.knee_bend[0]);
        assert!(hana.chest_yaw.abs() > kain.chest_yaw.abs());
        assert!((hana.chest_yaw + hana.head_yaw).abs()
                < (kain.chest_yaw + kain.head_yaw).abs());
        // secondary pita/lengan/hakama hidup, zirah mati
        assert!(hana.ribbon_sway[0].abs() > 0.0);
        assert!(hana.sleeve_sway[0].abs() > 0.0);
        assert!(hana.hakama_lift > 0.0);
        assert_eq!(hana.pauldron_lag, [0.0, 0.0]);
        assert_eq!(baja.ribbon_sway, [0.0, 0.0]);
        assert_eq!(kain.hakama_sway, 0.0);
        // stride anti-skating sama untuk semua
        assert_eq!(hana.stride, kain.stride);
        // udara: hakama/pita terangkat lebih jauh
        let air = solve_rig(RigInput { agile: 1.0, air: 1.0,
                                       ..inp() });
        assert!(air.hakama_lift > hana.hakama_lift);
        assert!(air.sleeve_sway[0] > hana.sleeve_sway[0]);
    }
    #[test]
    fn rig_input_rusak_aman() {
        let p = solve_rig(RigInput { walk: f32::NAN, speed: f32::INFINITY,
                                     move_dot: f32::NAN,
                                     agile: f32::NAN, turn: f32::NAN,
                                     time: f32::NAN, ..inp() });
        assert!(p.pelvis_y.is_finite() && p.stride.is_finite());
        assert!(p.ribbon_sway[0].is_finite()
                && p.hakama_sway.is_finite());
    }

    #[test]
    fn skeleton_vertikal_tangan_atas_ke_bawah() {
        // grip vertikal ancang (atas) -> slam (bawah): y turun,
        // torso pitch ikut membungkuk
        let pose = solve_rig(RigInput { armor: 1.0, combat: 1.0,
                                        ..inp() });
        let up = weapon_motion(0, 0.30, 1, 1.0, false);
        let down = weapon_motion(0, 0.62, 1, 1.0, false);
        assert!(up.chest_pitch < -0.2 && down.chest_pitch > 0.4);
        let sk_up = solve_skeleton(pose, up,
            ([0.05, 0.20, 1.60], [-0.05, 0.12, 1.55]));
        let sk_dn = solve_skeleton(pose, down,
            ([0.06, 0.62, 0.78], [-0.04, 0.52, 0.82]));
        assert!(sk_up.joints[j_side(1, 3)][2]
                > sk_dn.joints[j_side(1, 3)][2] + 0.5);
        assert!(sk_up.grip_err < 0.05 && sk_dn.grip_err < 0.05);
    }
    #[test]
    fn skeleton_spin_badan_memutar() {
        let a = weapon_motion(0, 0.12, 2, 1.0, false);
        let b = weapon_motion(0, 0.50, 2, 1.0, false);
        let c = weapon_motion(0, 0.95, 2, 1.0, false);
        assert!(b.body_yaw > 2.5, "badan memutar {}", b.body_yaw);
        assert!(c.body_yaw > 5.5 && a.body_yaw < 0.5);
        // horizontal: twist dada mengikuti sweep dua arah
        let h0 = weapon_motion(0, 0.05, 0, 1.0, false);
        let h1 = weapon_motion(0, 0.85, 0, 1.0, false);
        assert!(h0.chest_yaw < -0.7 && h1.chest_yaw > 0.7);
        assert!(h1.pelvis_yaw.abs() < h1.chest_yaw.abs());
        assert!(h1.head_yaw * h1.chest_yaw < 0.0);
    }
    #[test]
    fn skeleton_sendi_dalam_batas_grip_kecil() {
        for (weapon, kind, atk) in [(0, 0, 0.5), (0, 1, 0.5),
                                    (0, 2, 0.5), (1, 3, 0.5),
                                    (2, 3, 0.0), (3, 3, 0.5)] {
            let pose = solve_rig(RigInput { armor: 1.0,
                combat: 1.0, ..inp() });
            let m = weapon_motion(weapon, atk, kind, 1.0, false);
            let sk = solve_skeleton(pose, m,
                ([0.24, 0.42, 1.05], [0.08, 0.34, 1.00]));
            for (i, ang) in sk.angles.iter().enumerate() {
                assert!(*ang >= LIMITS[i].0 - 1e-4
                        && *ang <= LIMITS[i].1 + 1e-4,
                        "sendi {i} sudut {ang}");
            }
            assert!(sk.grip_err < 0.05, "grip err {}", sk.grip_err);
            // hierarki: chest di atas pelvis, head di atas chest,
            // toe di depan ankle, finger dekat grip
            assert!(sk.joints[J_CHEST][2] > sk.joints[J_PELVIS][2]);
            assert!(sk.joints[J_HEAD][2] > sk.joints[J_CHEST][2]);
            assert!(sk.joints[j_side(1, 8)][1]
                    > sk.joints[j_side(1, 7)][1]);
        }
        // kaki tidak skating: stride sama seperti rig lama
        let p = solve_rig(RigInput { armor: 1.0, ..inp() });
        assert!(p.stride > 0.2);
    }
}
