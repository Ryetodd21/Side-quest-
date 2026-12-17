// Golem Batu: definisi, otak, kelemahan, render, suara.
// Dipisah dari grind/combat/combat_mage/render3d/audio
// (behavior-preserving; angka lama persis).
use crate::*;
pub(crate) const MON_GOLEM: u8 = 4;
pub(crate) const SPEC: MonsterSpec = MonsterSpec {
    name: "Golem Batu", hp: 18, dmg: 2, xp: 22, chase: 0.55, windup: 0.70, lunge: 0.70, ranged: false, scale: 1.6, heavy: true };
// (predict, strafe, kite, retreat_hp, pack) otak per spesies
pub(crate) const BRAIN: (f32, f32, f32, f32, bool) = (0.0, 0.0, 0.0, 0.0, false);
// (lemah, tahan) elemen mage: Api0 Air1 Petir2 Tanah3 Cahaya4
pub(crate) const WEAKNESS: (u8, u8) = (1, 3);
pub(crate) const VOICE_FAM: i32 = 3;
pub(crate) const WINDUP_RANGE: f32 = WINDUP_R;
pub(crate) const PACK: usize = 1;
pub(crate) const CONTACT_R: f32 = 46.0;
pub(crate) const FLYING: bool = false;

pub(crate) fn render(d: &MonsterDraw, b: &mut B) {
    let bob = if d.vel_len > 25.0 {
        (d.time * 11.0 + d.x * 3.0).sin().abs() * 0.07 } else { 0.0 };
    // batu besar: kaki, torso, lengan, kepala, lumut,
    // mata menyala; boss skala dari spec
    let rock = Color::new(0.52, 0.54, 0.58, 1.0);
    let rock_d = Color::new(0.36, 0.38, 0.44, 1.0);
    let moss = Color::new(0.35, 0.65, 0.32, 1.0);
    for sgn in [-1.0f32, 1.0] {
        d.bx(b, sgn * 0.26, 0.24, 0.0, 0.34, 0.48,
           0.40, TX_ROCK, d.body_c(rock_d));
        let swing = if d.vel_len > 25.0 {
            (d.time * 5.0).sin() * 0.12 * sgn
        } else { 0.0 };
        d.bx(b, sgn * 0.68, 0.78 + swing, 0.0,
           0.30, 0.85, 0.34, TX_ROCK, d.body_c(rock));
        d.bx(b, sgn * 0.68, 0.32 + swing, 0.05,
           0.38, 0.30, 0.42, TX_ROCK, d.body_c(rock_d));
    }
    d.bx(b, 0.0, 0.92 + bob, 0.0, 0.95, 0.85, 0.70,
       TX_ROCK, d.body_c(rock));
    d.bx(b, 0.0, 1.38 + bob, 0.0, 1.05, 0.22, 0.78,
       TX_ROCK, d.body_c(moss));
    d.bx(b, 0.0, 1.62 + bob, 0.05, 0.52, 0.44, 0.50,
       TX_ROCK, d.body_c(rock_d));
    for sgn in [-1.0f32, 1.0] {
        d.bx(b, sgn * 0.14, 1.66 + bob, 0.32,
           0.10, 0.10, 0.05, TX_WALL_WHITE,
           Color::new(2.0, 1.2, 0.35, 1.0));
    }
    d.bx(b, 0.0, 1.10 + bob, 0.37, 0.30, 0.30, 0.06,
       TX_WALL_WHITE, Color::new(1.9, 1.1, 0.35, 1.0));}
pub(crate) fn voice() -> (Buf, f32, f32) {
    let mut b = buf(0.7);
    thump(&mut b, 0.0, 90.0, 38.0, 0.95, 0.0, 0.55);
    noise(&mut b, 0.05, 0.5, 0.5, 0.0, 0.05, 0.015, 0.1, 0,
          0x901e);
    metal(&mut b, 0.12, 392.0, 0.14, 0.2, 0.4);
    (b, 0.82, 0.12)
}
