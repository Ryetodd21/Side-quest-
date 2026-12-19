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
    // Codixel: cluster gel berlapis, ramp hijau->kuning di
    // highlight kiri-atas, inti terlihat, mata/mulut authored.
    let breathe = (d.time * 5.0 + d.x * 0.7).sin() * 0.025;
    let squash = match d.state {
        SlimeState::Windup => 0.16,
        SlimeState::Lunge => -0.10,
        SlimeState::Recover => 0.12,
        _ => breathe,
    };
    let w = d.size * (1.0 + squash);
    let h = d.hgt * (1.0 - squash * 0.7);
    let base = if king {
        Color::new(0.72, 1.05, 1.30, 1.0)
    } else if d.generasi > 0 {
        Color::new(0.92, 1.55, 0.72, 1.0)
    } else {
        Color::new(0.72, 1.42, 0.60, 1.0)
    };
    let body = d.body_c(base);
    let dark = d.body_c(Color::new(base.r * 0.45, base.g * 0.55,
                                   base.b * 0.75, 1.0));
    let lite = d.body_c(Color::new(base.r * 1.25 + 0.25,
                                   base.g * 1.18 + 0.28,
                                   base.b * 0.85, 1.0));
    // alas menyebar + badan + kubah: siluet gel, bukan kubus.
    b.cube(d.x - w * 0.56, d.y0, d.z - w * 0.50,
           d.x + w * 0.56, d.y0 + h * 0.34, d.z + w * 0.50,
           TX_SLIME, dark);
    b.cube(d.x - w * 0.48, d.y0 + h * 0.22, d.z - w * 0.43,
           d.x + w * 0.48, d.y0 + h * 0.78, d.z + w * 0.43,
           TX_SLIME, body);
    b.cube(d.x - w * 0.34, d.y0 + h * 0.68, d.z - w * 0.31,
           d.x + w * 0.34, d.y0 + h, d.z + w * 0.31,
           TX_SLIME, lite);
    // inti gel di dada + gelembung kecil.
    let core = if d.rage {
        Color::new(2.3, 0.42, 0.28, 1.0)
    } else if king {
        Color::new(1.9, 1.45, 0.45, 1.0)
    } else {
        Color::new(1.55, 1.85, 0.75, 1.0)
    };
    d.bx(b, 0.0, 0.34, 0.40, 0.24, 0.24, 0.08, TX_EMBER, core);
    d.bx(b, -0.24, 0.58, 0.36, 0.10, 0.10, 0.05, TX_WALL_WHITE, lite);
    d.bx(b, 0.27, 0.50, 0.37, 0.08, 0.08, 0.05, TX_WALL_WHITE, lite);
    // wajah mengikuti arah hadap (r/f), bukan selalu selatan.
    let eye = Color::new(0.08, 0.10, 0.12, 1.0);
    for sgn in [-1.0f32, 1.0] {
        d.bx(b, sgn * 0.20, 0.55, 0.46, 0.11, 0.17, 0.05,
             TX_WALL_WHITE, eye);
        d.bx(b, sgn * 0.17, 0.65, 0.49, 0.045, 0.045, 0.03,
             TX_WALL_WHITE, Color::new(1.8, 1.9, 1.7, 1.0));
        if d.rage || d.state == SlimeState::Windup {
            d.bx(b, sgn * 0.20, 0.76, 0.47, 0.20, 0.05, 0.04,
                 TX_ROCK, eye);
        }
    }
    d.bx(b, 0.0, 0.38, 0.48, if d.rage { 0.24 } else { 0.15 },
         0.05, 0.04, TX_ROCK, eye);
    if king {
        // mahkota emas Raja (pengganti tanduk Brute lama).
        let gold = Color::new(2.0, 1.55, 0.42, 1.0);
        d.bx(b, 0.0, 0.96, 0.0, 0.62, 0.12, 0.42, TX_GOLDTRIM, gold);
        for (lx, hh) in [(-0.25, 0.24), (0.0, 0.36), (0.25, 0.24)] {
            d.bx(b, lx, 1.06, 0.0, 0.13, hh, 0.16, TX_GOLDTRIM, gold);
        }
        d.bx(b, 0.0, 1.02, 0.24, 0.14, 0.14, 0.05, TX_EMBER,
             Color::new(1.8, 0.35, 0.55, 1.0));
    }
    if d.rage {
        for k in 0..4 {
            let a = d.time * 7.0 + k as f32 * 1.7;
            d.bx(b, a.cos() * 0.42, 0.82 + (a * 2.0).sin().abs() * 0.16,
                 a.sin() * 0.36, 0.11, 0.16, 0.11, TX_EMBER,
                 Color::new(2.2, 0.55, 0.25, 1.0));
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
