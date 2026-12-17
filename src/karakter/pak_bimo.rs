// NPC hub bernama: Pak Bimo (topi nipa lebar pita Tilabataila + tunik hijau + sarung).
use crate::*;
pub(crate) const NAME: &str = "Pak Bimo";
pub(crate) const LINES: &[&str] = &[
    "Pak Bimo: Monster ancang-ancang oranye mau menyerang. Dengarkan dentingnya, lalu Parry!",
    "Pak Bimo: Tiap biome monsternya beda: babi di jati, ular di bambu, golem di gunung.",
    "Pak Bimo: Panah ditahan menarik tali, jeda 1 detik tiap panah. Api membakar dan menembus!",
];
pub(crate) const WORK_POSE: u8 = 1;
pub(crate) fn style() -> PersonStyle {
    let mut st = npc_style(3, 0);
    st.hat = 6;
    st.top = Color::new(0.22, 0.54, 0.32, 1.0);
    st.bottom = Color::new(0.32, 0.22, 0.18, 1.0);
    st.accent = Color::new(0.84, 0.24, 0.28, 1.0);
    st
}
