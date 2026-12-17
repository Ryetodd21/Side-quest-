// Bandit/pencuri alam liar: taktik murni slot/retreat.
// Spawn/eksekusi FSM bersama warga tetap di main/combat.
use crate::*;
pub(crate) const WARN_DIST: f32 = 270.0; // pemicu peringatan
// gelap + aksen merah, terbaca hostile
pub(crate) fn apply_style(st: &mut PersonStyle) {
    st.top = Color::new(0.22, 0.16, 0.26, 1.0);
    st.bottom = Color::new(0.16, 0.14, 0.18, 1.0);
    st.accent = Color::new(0.85, 0.20, 0.22, 1.0);
    st.hat = 2;
}
// slot sudut bandit/monster per indeks: kawanan tidak
// menumpuk di sudut yang sama (deterministik, tanpa RNG).
pub(crate) fn bandit_slot_angle(idx: usize) -> f32 {
    [-0.85, -0.42, 0.0, 0.42, 0.85, -1.25, 1.25][idx % 7]
}

// taktik bandit state kejar: jauh = mendekat lewat slot
// sudutnya, jarak menengah = mengelilingi/strafe menjaga
// pita ~125 unit (HP <=50%: pita 145 + fase mendekat lebih
// singkat), fase mendekat berkala + jarak <92 = masuk ke
// ancang lama. Telegraph/damage tidak berubah di sini.
pub(crate) fn bandit_move(pos: Vec2, player: Vec2, idx: usize,
        hp: i32, max_hp: i32, phase_t: f32) -> (Vec2, f32) {
    let to_p = player - pos;
    let dist = to_p.length();
    if dist < 0.1 || !dist.is_finite() {
        return (vec2(0.0, 1.0), 0.0);
    }
    let toward = to_p / dist;
    let low = hp * 2 <= max_hp.max(1);
    let band = if low { 145.0 } else { 125.0 };
    let (cycle, close_len) = if low { (4.5, 0.8) }
                             else { (4.0, 1.4) };
    let phase = if phase_t.is_finite() {
        phase_t.rem_euclid(cycle) } else { 0.0 };
    let closing = phase >= cycle - close_len;
    if dist > band + 45.0 {
        (rot(toward, bandit_slot_angle(idx) * 0.55), 76.0)
    } else if dist < 92.0 || closing {
        (rot(toward, bandit_slot_angle(idx) * 0.35), 76.0)
    } else {
        let sign = if idx % 2 == 0 { 1.0 } else { -1.0 };
        let tangent = vec2(-toward.y, toward.x) * sign;
        let radial = -toward
            * ((band - dist) / 60.0).clamp(-0.65, 0.65);
        ((tangent + radial).normalize_or_zero(), 62.0)
    }
}

// mundur bandit HP rendah: menjauh miring slotnya, bukan
// garis lurus yang gampang dikejar; pemanggil yang
// memutuskan mundur sekali lalu melawan lagi / menyerah.
pub(crate) fn bandit_retreat_dir(pos: Vec2, player: Vec2,
        idx: usize) -> Vec2 {
    let away = (pos - player).normalize_or_zero();
    let away = if away == Vec2::ZERO { vec2(1.0, 0.0) }
               else { away };
    rot(away, if idx % 2 == 0 { 0.4 } else { -0.4 })
}

// akhir mundur bandit: pemain dekat (<420) = sembuh ke
// separuh HP lalu peringatan -> kejar lagi (tanpa ini HP
// <=1/4 langsung memicu kabur lagi, re-engage mati);
// retreat_used TIDAK direset pemanggil di cabang dekat,
// jadi kena sampai <=1/4 lagi = menyerah. Pemain pergi
// (>=420) = pulang HP penuh. (state, timer, hp)
pub(crate) fn bandit_retreat_end(hp: i32, max_hp: i32,
        dist: f32) -> (u8, f32, i32) {
    if dist < 420.0 {
        (4, 0.6, hp.max(max_hp / 2))
    } else { (0, 0.0, max_hp) }
}
