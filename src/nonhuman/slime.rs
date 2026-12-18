// Slime: definisi, otak, kelemahan, render, suara.
// Dipisah dari grind/combat/combat_mage/render3d/audio
// (behavior-preserving; angka lama persis).
use crate::*;
pub(crate) const MON_SLIME: u8 = 0;
pub(crate) const SPEC: MonsterSpec = MonsterSpec {
    name: "Slime", hp: 6, dmg: 1, xp: 8, chase: 1.0, windup: 0.65, lunge: 1.0, ranged: false, scale: 1.0, heavy: false };
// (predict, strafe, kite, retreat_hp, pack) otak per spesies
pub(crate) const BRAIN: (f32, f32, f32, f32, bool) = (0.0, 0.10, 0.0, 0.0, false);
// (lemah, tahan) elemen mage: Api0 Air1 Petir2 Tanah3 Cahaya4
pub(crate) const WEAKNESS: (u8, u8) = (0, 1);
pub(crate) const VOICE_FAM: i32 = 0;
pub(crate) const WINDUP_RANGE: f32 = 320.0;
pub(crate) const PACK: usize = 1;
pub(crate) const CONTACT_R: f32 = 30.0;
pub(crate) const FLYING: bool = false;

pub(crate) fn render_gel(d: &MonsterDraw, b: &mut B, king: bool) {
    // Codixel revisi: kubah gel 5 lapis stepped, kulit alpha
    // di atas inti opak, rim kiri-atas, gelembung authored.
    // Squash volume-preserving mengikuti fase state, bukan snap.
    let phase = (d.state_t * 3.0).clamp(0.0, 1.0);
    let breathe = (d.time * 4.2 + d.x * 0.7).sin() * 0.035;
    let squash = match d.state {
        SlimeState::Windup => 0.10 + phase * 0.18,
        SlimeState::Lunge => -0.20 + phase * 0.08,
        SlimeState::Recover => {
            (-d.state_t * 5.0).exp() * (d.state_t * 18.0).sin() * 0.16
        }
        SlimeState::Alert => 0.14 + breathe,
        _ => breathe,
    };
    let w = d.size * (1.0 + squash);
    let h = d.hgt * (1.0 - squash * 0.72);
    let base = if d.rage {
        Color::new(1.05, 0.48, 0.42, 1.0)
    } else if king {
        Color::new(0.62, 1.02, 1.34, 1.0)
    } else if d.generasi > 0 {
        Color::new(0.98, 1.62, 0.72, 1.0)
    } else {
        Color::new(0.66, 1.48, 0.58, 1.0)
    };
    let alpha = |mut c: Color, a: f32| { c.a = a; c };
    let body = d.body_c(base);
    let dark = d.body_c(Color::new(base.r * 0.38, base.g * 0.48,
                                   base.b * 0.72, 1.0));
    let mid = d.body_c(Color::new(base.r * 0.78, base.g * 0.88,
                                  base.b * 0.92, 1.0));
    let lite = d.body_c(Color::new(base.r * 1.18 + 0.30,
                                   base.g * 1.12 + 0.30,
                                   base.b * 0.82 + 0.08, 1.0));
    // inti opak dulu: terlihat menembus kulit transparan.
    let core = if d.rage {
        Color::new(2.45, 0.38, 0.24, 1.0)
    } else if king {
        Color::new(2.05, 1.48, 0.42, 1.0)
    } else {
        Color::new(1.62, 1.92, 0.72, 1.0)
    };
    d.bx(b, 0.0, 0.36, 0.02, 0.30, 0.34, 0.30, TX_EMBER, core);
    d.bx(b, 0.0, 0.38, 0.18, 0.16, 0.18, 0.10, TX_EMBER,
         Color::new(core.r * 1.15, core.g * 1.15, core.b, 1.0));
    // 5 lapis kubah: alas lebar -> mahkota sempit, alpha naik
    // ke atas agar inti/wajah tetap terbaca.
    for (i, (ww, y0, y1, col, a)) in [
        (0.60, 0.00, 0.20, dark, 0.82),
        (0.56, 0.14, 0.42, mid, 0.78),
        (0.50, 0.34, 0.64, body, 0.74),
        (0.41, 0.56, 0.84, body, 0.70),
        (0.30, 0.76, 1.00, lite, 0.66),
    ].into_iter().enumerate() {
        let _ = i;
        b.cube(d.x - w * ww, d.y0 + h * y0, d.z - w * ww * 0.90,
               d.x + w * ww, d.y0 + h * y1, d.z + w * ww * 0.90,
               TX_SLIME, alpha(col, a));
    }
    // rim highlight kiri-atas + kilau titik (cluster, bukan gradien)
    d.bx(b, -0.30, 0.78, 0.30, 0.20, 0.09, 0.06,
         TX_WALL_WHITE, alpha(lite, 0.92));
    d.bx(b, -0.20, 0.88, 0.24, 0.10, 0.07, 0.05,
         TX_WALL_WHITE, Color::new(2.0, 2.1, 1.8, 0.95));
    // gelembung dalam gel, posisi authored tetap per ukuran
    for (lx, y, lz, s) in [(-0.28, 0.30, 0.34, 0.09),
                           (0.30, 0.46, 0.32, 0.07),
                           (0.18, 0.66, 0.28, 0.06),
                           (-0.14, 0.58, 0.36, 0.05)] {
        d.bx(b, lx, y, lz, s, s, 0.04, TX_WALL_WHITE,
             alpha(lite, 0.90));
    }
    // retakan pecah: garis tengah membesar selama telegraph
    if d.split_t > 0.0 {
        let p = 1.0 - (d.split_t / SLIME_SPLIT_TELEGRAPH).clamp(0.0, 1.0);
        for k in 0..4 {
            let y = 0.78 - k as f32 * 0.17;
            let off = if k % 2 == 0 { -0.035 } else { 0.035 } * p;
            d.bx(b, off, y, 0.47, 0.035 + p * 0.05, 0.16, 0.04,
                 TX_WALL_WHITE, Color::new(2.1, 2.0, 1.5, 0.95));
        }
    }
    // wajah: mata besar, highlight, pipi, mulut; alis miring
    // saat windup/rage (dua segmen membentuk V marah).
    let eye = Color::new(0.06, 0.09, 0.12, 1.0);
    let angry = d.rage || d.state == SlimeState::Windup;
    for sgn in [-1.0f32, 1.0] {
        d.bx(b, sgn * 0.21, 0.56, 0.47, 0.13, 0.20, 0.05,
             TX_WALL_WHITE, eye);
        d.bx(b, sgn * 0.175, 0.66, 0.505, 0.05, 0.06, 0.03,
             TX_WALL_WHITE, Color::new(2.0, 2.1, 1.9, 1.0));
        d.bx(b, sgn * 0.36, 0.43, 0.44, 0.11, 0.06, 0.04,
             TX_WALL_WHITE,
             Color::new(1.45, 0.72, 0.72, 0.82));
        if angry {
            d.bx(b, sgn * 0.28, 0.78, 0.48, 0.16, 0.055, 0.04,
                 TX_ROCK, eye);
            d.bx(b, sgn * 0.13, 0.735, 0.49, 0.14, 0.055, 0.04,
                 TX_ROCK, eye);
        }
    }
    if angry {
        d.bx(b, 0.0, 0.36, 0.50, 0.24, 0.09, 0.04, TX_ROCK, eye);
        d.bx(b, 0.0, 0.335, 0.515, 0.12, 0.035, 0.03,
             TX_WALL_WHITE, Color::new(1.9, 1.9, 1.8, 1.0));
    } else {
        d.bx(b, -0.07, 0.39, 0.50, 0.09, 0.045, 0.04, TX_ROCK, eye);
        d.bx(b, 0.07, 0.39, 0.50, 0.09, 0.045, 0.04, TX_ROCK, eye);
        d.bx(b, 0.0, 0.355, 0.50, 0.09, 0.045, 0.04, TX_ROCK, eye);
    }
    if king {
        // mahkota 5 titik + permata, lebih besar dari revisi lama
        let gold = Color::new(2.15, 1.62, 0.40, 1.0);
        let gold_d = Color::new(1.45, 0.98, 0.28, 1.0);
        d.bx(b, 0.0, 0.98, 0.0, 0.72, 0.15, 0.50, TX_GOLDTRIM, gold_d);
        d.bx(b, 0.0, 1.04, 0.10, 0.66, 0.08, 0.42, TX_GOLDTRIM, gold);
        for (lx, hh) in [(-0.30, 0.26), (-0.15, 0.38), (0.0, 0.48),
                         (0.15, 0.38), (0.30, 0.26)] {
            d.bx(b, lx, 1.08 + hh * 0.5, 0.0, 0.13, hh, 0.18,
                 TX_GOLDTRIM, gold);
            d.bx(b, lx, 1.10 + hh, 0.0, 0.07, 0.07, 0.07,
                 TX_EMBER, Color::new(2.0, 1.75, 0.55, 1.0));
        }
        for (lx, col) in [(-0.22, Color::new(0.45, 1.5, 2.0, 1.0)),
                          (0.0, Color::new(2.0, 0.35, 0.62, 1.0)),
                          (0.22, Color::new(0.55, 2.0, 0.85, 1.0))] {
            d.bx(b, lx, 1.00, 0.27, 0.11, 0.11, 0.05, TX_GEM, col);
        }
    }
    if d.rage {
        // retak bara + api orbit; badan sudah merah dari base
        for k in 0..6 {
            let a = d.time * 6.0 + k as f32 * 1.05;
            d.bx(b, a.cos() * 0.48, 0.72 + (a * 2.0).sin().abs() * 0.28,
                 a.sin() * 0.42, 0.11, 0.20, 0.11, TX_EMBER,
                 Color::new(2.35, 0.52, 0.22, 0.95));
        }
        for (lx, y) in [(-0.34, 0.30), (0.36, 0.52), (-0.20, 0.68)] {
            d.bx(b, lx, y, 0.46, 0.05, 0.18, 0.04, TX_EMBER,
                 Color::new(2.4, 0.75, 0.30, 0.95));
        }
    }
}
pub(crate) fn render(d: &MonsterDraw, b: &mut B) {
    render_gel(d, b, false);
}
pub(crate) fn voice() -> (Buf, f32, f32) {
    let mut b = buf(0.7);
    osc(&mut b, 0.0, 0.28, 420.0, 180.0, 0.6, 0.0,
        &[(1.0, 1.0), (2.4, 0.3)], 6.0);
    noise(&mut b, 0.0, 0.3, 0.45, 0.1, 0.28, 0.06, 0.3, 0,
          0x5117);
    osc(&mut b, 0.30, 0.22, 520.0, 240.0, 0.45, -0.1,
        &[(1.0, 1.0), (2.4, 0.3)], 7.0);
    (b, 0.82, 0.12)
}
