// Animasi HUD/UI smooth (bukan pixel): easing delta-time
// murni + state kecil. Preset Rendah mengurangi amplitudo,
// bukan menghilangkan umpan balik penting.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct UiAnim {
    pub(crate) panel: [f32; 8], // Tas Pengaturan Peta Toko Sosial Bantuan
    pub(crate) hp_show: f32,
    pub(crate) hp_ghost: f32,
    pub(crate) st_show: f32,
    pub(crate) xp_show: f32,
    pub(crate) hp_flash: f32,
    pub(crate) level_seen: i32,
    pub(crate) level_burst: f32,
    pub(crate) banner_key: u64,
    pub(crate) banner_t: f32,
    pub(crate) dialog_key: u64,
    pub(crate) dialog_chars: f32,
    pub(crate) joy_knob: (f32, f32),
    pub(crate) btn_press: [f32; 12],
    pub(crate) ready_seen: [bool; 12],
    pub(crate) ready_pulse: [f32; 12],
    pub(crate) init: bool,
}
pub(crate) fn clamp01(v: f32) -> f32 {
    if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 }
}
pub(crate) fn ease_out_cubic(t: f32) -> f32 {
    let t = clamp01(t); 1.0 - (1.0 - t).powi(3)
}
pub(crate) fn ease_out_back(t: f32) -> f32 {
    let t = clamp01(t) - 1.0;
    1.0 + 2.2 * t * t * t + 1.2 * t * t
}
pub(crate) fn approach(cur: f32, target: f32, dt: f32, rate: f32) -> f32 {
    if !cur.is_finite() { return target; }
    let k = 1.0 - (-rate.max(0.0) * dt.clamp(0.0, 0.1)).exp();
    cur + (target - cur) * k
}
pub(crate) fn anim_scale(quality: u8) -> f32 {
    match quality { 0 => 0.45, 1 => 0.8, _ => 1.0 }
}
impl UiAnim {
    pub(crate) fn tick_panel(&mut self, i: usize, open: bool,
                             dt: f32) -> f32 {
        let target = if open { 1.0 } else { 0.0 };
        let step = dt.clamp(0.0, 0.1) / 0.22;
        self.panel[i] = if target > self.panel[i] {
            (self.panel[i] + step).min(1.0)
        } else { (self.panel[i] - step).max(0.0) };
        ease_out_cubic(self.panel[i])
    }
    pub(crate) fn tick_bars(&mut self, hp: f32, st: f32,
                            xp: f32, level: i32, dt: f32) {
        if !self.init {
            self.hp_show = hp; self.hp_ghost = hp;
            self.st_show = st; self.xp_show = xp;
            self.level_seen = level; self.init = true;
        }
        if hp < self.hp_show - 0.001 { self.hp_flash = 1.0; }
        self.hp_show = approach(self.hp_show, hp, dt, 14.0);
        // ghost damage tertinggal lalu menyusul (damage flash)
        self.hp_ghost = approach(self.hp_ghost, hp, dt,
                                 if hp < self.hp_ghost { 2.2 } else { 14.0 });
        self.st_show = approach(self.st_show, st, dt, 16.0);
        self.xp_show = approach(self.xp_show, xp, dt, 7.0);
        self.hp_flash = (self.hp_flash - dt * 2.4).max(0.0);
        if level > self.level_seen { self.level_burst = 1.0; }
        self.level_seen = level;
        self.level_burst = (self.level_burst - dt * 0.8).max(0.0);
    }
    pub(crate) fn banner(&mut self, text: &str, dt: f32) -> f32 {
        let mut key = 1469598103934665603u64;
        for b in text.bytes() {
            key ^= b as u64;
            key = key.wrapping_mul(1099511628211);
        }
        if key != self.banner_key {
            self.banner_key = key; self.banner_t = 0.0;
        }
        self.banner_t += dt.clamp(0.0, 0.1);
        ease_out_back((self.banner_t / 0.28).min(1.0))
    }
    pub(crate) fn dialog(&mut self, text: &str, dt: f32) -> usize {
        let mut key = 1099511628211u64;
        for b in text.bytes() {
            key ^= b as u64;
            key = key.wrapping_mul(1469598103934665603);
        }
        if key != self.dialog_key {
            self.dialog_key = key; self.dialog_chars = 0.0;
        }
        self.dialog_chars += dt.clamp(0.0, 0.1) * 55.0;
        (self.dialog_chars as usize).min(text.chars().count())
    }
    pub(crate) fn button(&mut self, i: usize, held: bool,
                         ready: bool, dt: f32) -> (f32, f32) {
        self.btn_press[i] = approach(self.btn_press[i],
            if held { 1.0 } else { 0.0 }, dt, 22.0);
        if ready && !self.ready_seen[i] {
            self.ready_pulse[i] = 1.0;
        }
        self.ready_seen[i] = ready;
        self.ready_pulse[i] =
            (self.ready_pulse[i] - dt * 2.0).max(0.0);
        (self.btn_press[i], self.ready_pulse[i])
    }
}
// Angka damage melayang: antrean thread-local kecil dari
// hit_enemy (fungsi bebas), digambar label 3D smooth.
pub(crate) struct DmgNum { pub(crate) pos: (f32, f32),
    pub(crate) val: i32, pub(crate) age: f32 }
thread_local! {
    static DMG: std::cell::RefCell<Vec<DmgNum>> =
        const { std::cell::RefCell::new(Vec::new()) };
}
pub(crate) fn push_dmg(x: f32, y: f32, val: i32) {
    if val <= 0 { return; }
    DMG.with(|d| {
        let mut d = d.borrow_mut();
        // gabung hit beruntun ke target sama (anti-spam combo)
        if let Some(last) = d.iter_mut().rev().find(|n|
            n.age < 0.15 && (n.pos.0 - x).abs() < 20.0
                && (n.pos.1 - y).abs() < 20.0) {
            last.val += val; last.age = 0.0; return;
        }
        if d.len() >= 40 { d.remove(0); }
        d.push(DmgNum { pos: (x, y), val, age: 0.0 });
    });
}
pub(crate) fn tick_dmg(dt: f32, cap: usize) -> Vec<(f32, f32, i32, f32)> {
    DMG.with(|d| {
        let mut d = d.borrow_mut();
        for n in d.iter_mut() { n.age += dt.clamp(0.0, 0.1); }
        d.retain(|n| n.age < 0.75);
        while d.len() > cap { d.remove(0); }
        d.iter().map(|n| (n.pos.0, n.pos.1, n.val, n.age)).collect()
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn easing_dan_tween_aman_dt_besar() {
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert!(ease_out_back(0.8) > 1.0);
        let mut a = UiAnim::default();
        assert!(a.tick_panel(0, true, 10.0) <= 1.0);
        a.tick_bars(0.5, 0.5, 0.5, 2, 0.016);
        assert_eq!(a.level_burst, 0.0); // init bukan level-up
        a.tick_bars(0.4, 0.5, 0.5, 3, 0.016);
        assert!(a.hp_flash > 0.9 && a.level_burst > 0.9);
        assert_eq!(anim_scale(0), 0.45);
    }
}
