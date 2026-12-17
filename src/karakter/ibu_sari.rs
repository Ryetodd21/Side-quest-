// NPC hub bernama: Ibu Sari (kerudung Karawo teal + kebaya Wungu + keranjang anyaman).
use crate::*;
pub(crate) const NAME: &str = "Ibu Sari";
pub(crate) const LINES: &[&str] = &[
    "Ibu Sari: Kolam di tenggara kampus ikannya banyak, Nak. Ikan untuk masak dan jual.",
    "Ibu Sari: Dekati air, tekan Pancing, tunggu tanda seru, lalu tarik!",
    "Ibu Sari: Bahan monster dimasak otomatis saat HP kurang. Jaga bekalmu.",
];
pub(crate) const WORK_POSE: u8 = 2;
pub(crate) fn style() -> PersonStyle {
    let mut st = npc_style(2, 1);
    st.hat = 3; st.skirt = true; st.basket = true; st.face = 1;
    st.long_hair = false;
    st.top = Color::new(0.45, 0.24, 0.60, 1.0);
    st.bottom = Color::new(0.32, 0.16, 0.45, 1.0);
    st.accent = Color::new(0.18, 0.54, 0.50, 1.0);
    st
}
