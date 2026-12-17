// Penghuni escort quest: kecepatan ikut pemain (di atas sprint
// supaya bisa mengejar, melambat proporsional di pemanggil).
pub(crate) const ESCORT_SPEED: f32 = 144.0; // 4,5 m/dtk mengejar
pub(crate) const ESCORT_CROWDED_SPEED: f32 = 128.0; // 4 m/dtk mundur dikeroyok
pub(crate) const ESCORT_TIMEOUT: f32 = 300.0; // detik; habis = pulang, quest tetap
