// Babi Hutan: gerombolan maks 6, seruduk bergelombang,
// drop daging mentah. Render voxel Codixel: palet terbatas,
// cluster bulu kasar, siluet moncong/taring terbaca.
use crate::*;
pub(crate) const MON_BOAR: u8 = 2;
pub(crate) const SPEC: MonsterSpec = MonsterSpec {
    name: "Babi Hutan", hp: 7, dmg: 2, xp: 12, chase: 1.00,
    windup: 0.65, lunge: 1.70, ranged: false, scale: 0.92,
    heavy: false };
// predict 0 = garis seruduk dikunci saat garuk tanah (adil),
// strafe ringan untuk mengitari, pack = flank gerombolan.
pub(crate) const BRAIN: (f32, f32, f32, f32, bool) =
    (0.0, 0.25, 0.0, 0.0, true);
pub(crate) const WEAKNESS: (u8, u8) = (0, 3);
pub(crate) const VOICE_FAM: i32 = 1;
pub(crate) const WINDUP_RANGE: f32 = 235.0;
pub(crate) const PACK: usize = 6; // cap keras satu gerombolan
pub(crate) const CONTACT_R: f32 = 32.0;
pub(crate) const FLYING: bool = false;
pub(crate) const CHARGE_TOKEN: usize = 2; // maks seruduk bersamaan
pub(crate) const CRASH_STUN: f32 = 1.35;

pub(crate) fn herd_size(roll: u32) -> usize {
    3 + (roll % 4) as usize // 3..=6, tidak pernah di atas PACK
}
pub(crate) fn young_count(size: usize) -> usize {
    if size >= 5 { 2 } else { 1 }
}
pub(crate) fn charge_available(active: usize) -> bool {
    active < CHARGE_TOKEN
}
// Tabrak pohon/batu/bangunan saat seruduk: kecepatan niat
// tinggi tapi perpindahan nyata hampir nol karena sumbu
// diblokir. Geseran kecil di tepi rintangan bukan stun.
pub(crate) fn crash_stun(speed: f32, intended: f32,
                          moved: f32, blocked_ahead: bool) -> bool {
    blocked_ahead && speed > 190.0 && intended > 1.0
        && moved < intended * 0.35
}
pub(crate) fn meat_drop(elite: bool) -> i32 {
    if elite { 2 } else { 1 }
}

pub(crate) fn render(d: &MonsterDraw, b: &mut B) {
    let young = d.generasi == 1;
    let big = d.generasi == 2;
    let dark = Color::new(0.16, 0.12, 0.10, 1.0);
    let eye = Color::new(0.05, 0.04, 0.06, 1.0);
    let c = if young { Color::new(0.62, 0.42, 0.27, 1.0) }
        else { Color::new(0.42, 0.29, 0.20, 1.0) };
    let belly = Color::new(0.68, 0.50, 0.36, 1.0);
    let snout = Color::new(0.78, 0.50, 0.45, 1.0);
    let stripe = Color::new(0.92, 0.78, 0.58, 1.0);
    let windup = d.state == SlimeState::Windup;
    let lunge = d.state == SlimeState::Lunge;
    let stunned = d.state == SlimeState::Recover && d.state_t < 0.0;
    let run = d.vel_len > 25.0;
    let ph = d.time * if lunge { 17.0 } else { 12.0 } + d.x * 2.0;
    let bob = if run { ph.sin().abs() * if lunge { 0.10 } else { 0.06 } }
        else { 0.0 };
    let crouch = if windup { -0.10 } else if lunge { -0.05 } else { 0.0 };
    let head_y = 0.70 + bob + crouch + if windup { -0.16 }
        else if lunge { -0.10 } else { 0.0 };
    let head_z = if windup { 0.66 } else if lunge { 0.70 } else { 0.60 };
    let shake = if stunned { (d.time * 18.0).sin() * 0.05 } else { 0.0 };

    // kaki galop: pasangan depan/belakang berlawanan, ruas
    // atas-bawah-kuku; saat windup kaki depan menggaruk tanah.
    for (lx, lz, front) in [(-0.24, 0.34, true), (0.24, 0.34, true),
                            (-0.24, -0.36, false), (0.24, -0.36, false)] {
        let pair = if front { 1.0 } else { -1.0 };
        let swing = if run { (ph + if front { 0.0 } else { 2.4 }).sin()
            * if lunge { 0.22 } else { 0.14 } * pair } else { 0.0 };
        let lift = if run { (ph + if front { 0.0 } else { 2.4 }).cos()
            .max(0.0) * 0.10 } else { 0.0 };
        let scrape = if windup && front {
            ((d.time * 13.0 + if lx < 0.0 { 0.0 } else { 3.1 }).sin())
                * 0.16
        } else { 0.0 };
        d.bx(b, lx, 0.34 + lift, lz + swing * 0.45 + scrape * 0.4,
             0.19, 0.38, 0.21, TX_FUR, d.body_c(c));
        d.bx(b, lx, 0.13 + lift, lz + swing + scrape,
             0.15, 0.28, 0.16, TX_FUR, d.body_c(belly));
        d.bx(b, lx, 0.035 + lift, lz + swing + scrape + 0.05,
             0.17, 0.07, 0.22, TX_ROCK, d.body_c(dark));
        if windup && front {
            // debu garukan di belakang kuku depan
            for k in 0..3 {
                let back = 0.16 + k as f32 * 0.15
                    + ((d.time * 9.0 + k as f32).fract()) * 0.10;
                d.bx(b, lx + (k as f32 - 1.0) * 0.08,
                     0.06 + k as f32 * 0.05, lz - back,
                     0.13, 0.09, 0.13, TX_SAND,
                     Color::new(0.82, 0.68, 0.48, 0.82));
            }
        }
    }
    // badan besar bahu, perut, pantat; anak lebih ramping.
    let bw = if young { 0.58 } else if big { 0.78 } else { 0.70 };
    d.bx(b, 0.0, 0.62 + bob + crouch, -0.04, bw, 0.58, 1.02,
         TX_FUR, d.body_c(c));
    d.bx(b, 0.0, 0.43 + bob + crouch, -0.02, bw - 0.10, 0.24, 0.90,
         TX_FUR, d.body_c(belly));
    d.bx(b, 0.0, 0.72 + bob + crouch, 0.34, bw - 0.04, 0.46, 0.42,
         TX_FUR, d.body_c(c)); // bahu seruduk
    if young {
        for lz in [-0.34, -0.08, 0.18] {
            d.bx(b, 0.0, 0.68 + bob, lz, bw + 0.03, 0.42, 0.10,
                 TX_FUR, d.body_c(stripe));
        }
    } else {
        // cluster bulu kasar sisi badan, bukan speckle acak
        for (lx, ly, lz) in [(-0.37, 0.72, 0.22), (0.37, 0.66, -0.05),
                             (-0.37, 0.58, -0.34), (0.37, 0.78, 0.34)] {
            d.bx(b, lx * if big { 1.08 } else { 1.0 }, ly + bob, lz,
                 0.08, 0.24, 0.30, TX_FUR, d.body_c(dark));
        }
    }
    // surai/duri punggung bertingkat, lebih tinggi di bahu
    for (lz, h) in [(0.42, 0.34), (0.22, 0.30), (0.02, 0.25),
                    (-0.20, 0.20), (-0.40, 0.15)] {
        let hh = if young { h * 0.45 } else { h };
        d.bx(b, 0.0, 0.94 + bob + crouch + hh * 0.35, lz,
             0.16, hh, 0.16, TX_FUR, d.body_c(dark));
        for sgn in [-1.0f32, 1.0] {
            d.bx(b, sgn * 0.15, 0.90 + bob + crouch, lz,
                 0.10, hh * 0.62, 0.12, TX_FUR, d.body_c(dark));
        }
    }
    // kepala wedge + pipi berbulu + rahang
    d.bx(b, shake, head_y, head_z, if young { 0.50 } else { 0.56 },
         0.50, 0.48, TX_FUR, d.body_c(c));
    for sgn in [-1.0f32, 1.0] {
        d.bx(b, sgn * 0.30 + shake, head_y - 0.08, head_z - 0.05,
             0.14, 0.34, 0.34, TX_FUR, d.body_c(dark));
        // telinga: tegak santai, rebah saat seruduk
        d.bx(b, sgn * 0.20 + shake,
             head_y + if lunge { 0.20 } else { 0.34 },
             head_z - if lunge { 0.20 } else { 0.10 },
             0.16, if young { 0.28 } else { 0.24 }, 0.10,
             TX_FUR, d.body_c(c));
        d.bx(b, sgn * 0.20 + shake, head_y + 0.32, head_z - 0.04,
             0.09, 0.14, 0.05, TX_FUR, d.body_c(snout));
        // mata + alis marah saat windup/lunge
        d.bx(b, sgn * 0.18 + shake, head_y + 0.08, head_z + 0.26,
             0.10, 0.10, 0.05, TX_ROCK, eye);
        if windup || lunge {
            d.bx(b, sgn * 0.18 + shake, head_y + 0.19, head_z + 0.26,
                 0.18, 0.06, 0.05, TX_FUR, d.body_c(dark));
        }
        if !young {
            // taring melengkung dua ruas ke atas
            d.bx(b, sgn * 0.24 + shake, head_y - 0.24, head_z + 0.28,
                 0.09, 0.20, 0.09, TX_WALL_WHITE,
                 Color::new(1.75, 1.62, 1.35, 1.0));
            d.bx(b, sgn * 0.27 + shake, head_y - 0.08, head_z + 0.24,
                 0.07, 0.16, 0.07, TX_WALL_WHITE,
                 Color::new(1.85, 1.72, 1.42, 1.0));
        }
    }
    // moncong cakram + lubang hidung + mulut
    d.bx(b, shake, head_y - 0.10, head_z + 0.34, 0.38, 0.30, 0.24,
         TX_FUR, d.body_c(snout));
    for sgn in [-1.0f32, 1.0] {
        d.bx(b, sgn * 0.10 + shake, head_y - 0.08, head_z + 0.47,
             0.09, 0.11, 0.04, TX_ROCK, eye);
    }
    d.bx(b, shake, head_y - 0.28, head_z + 0.30, 0.34, 0.10, 0.20,
         TX_FUR, d.body_c(belly));
    // ekor keriting tiga ruas, naik saat lunge
    let tail_y = 0.78 + bob + if lunge { 0.14 } else { 0.0 };
    d.bx(b, 0.0, tail_y, -0.62, 0.10, 0.10, 0.28,
         TX_FUR, d.body_c(dark));
    d.bx(b, 0.08, tail_y + 0.12, -0.78, 0.09, 0.20, 0.09,
         TX_FUR, d.body_c(dark));
    d.bx(b, -0.02, tail_y + 0.24, -0.72, 0.14, 0.12, 0.14,
         TX_FUR, d.body_c(dark));
    if stunned {
        for k in 0..3 {
            let a = d.time * 5.0 + k as f32 * 2.1;
            d.bx(b, a.cos() * 0.34, 1.28 + bob, 0.45 + a.sin() * 0.24,
                 0.12, 0.12, 0.12, TX_WALL_WHITE,
                 Color::new(2.1, 1.75, 0.55, 1.0));
        }
    }
}
pub(crate) fn voice() -> (Buf, f32, f32) {
    let mut b = buf(0.7);
    syllable(&mut b, 0.0, 0.30, 95.0, 70.0, 0.9, 0.0,
             420.0, 900.0, 1.0);
    syllable(&mut b, 0.32, 0.26, 105.0, 65.0, 0.8, 0.1,
             380.0, 820.0, 1.0);
    noise(&mut b, 0.0, 0.55, 0.25, 0.0, 0.08, 0.04, 0.3, 2,
          0xb0a2);
    (b, 0.82, 0.12)
}
