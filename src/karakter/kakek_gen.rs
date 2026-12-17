// NPC hub bernama: Kakek Gen (Upia Karanji + janggut perak + koko Moyidu + tongkat).
use crate::*;
pub(crate) const NAME: &str = "Kakek Gen";
pub(crate) const LINES: &[&str] = &[
    "Kakek Gen: Monster dekat kampus Lv1-2. Makin jauh dan makin tinggi, level zona naik.",
    "Kakek Gen: Elite emas sesekali muncul di zona Lv3+. Intinya untuk upgrade senjata di warung.",
    "Kakek Gen: Di puncak ada Golem Puncak. Datang sesudah level dan upgrade cukup.",
];
pub(crate) const WORK_POSE: u8 = 4;
pub(crate) fn style() -> PersonStyle {
    let mut st = npc_style(1, 2);
    st.beard = true; st.skirt = true; // sarung (basis lama)
    st.hat = 7; st.face = 2;
    st.long_hair = false;
    st.hair = Color::new(0.78, 0.80, 0.84, 1.0);
    st.top = Color::new(0.18, 0.52, 0.32, 1.0);
    st.bottom = Color::new(0.18, 0.16, 0.26, 1.0);
    st.accent = Color::new(0.94, 0.74, 0.28, 1.0);
    st
}
