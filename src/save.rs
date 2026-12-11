// Simpan progres: serialisasi, parse defensif, tulis atomik + .bak.
use crate::*;

// ---- simpan progres (gamedev-save-systems): data polos berversi, tulis
// atomik tmp+rename dengan .bak, muat defensif (korup/versi baru -> segar).
// quad-storage tidak dipakai: di native ia menulis "local.data" relatif CWD
// yang di Android tidak bisa ditulis. std::fs ke internal storage aplikasi
// (paket rust.pixel dari manifest APK) bisa; desktop memakai folder kerja.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct SaveData {
    pub(crate) chapter: usize, pub(crate) kills: i32, pub(crate) hp: i32, pub(crate) bahan: i32, pub(crate) ikan: i32,
    pub(crate) weapon: usize, pub(crate) leader: usize, pub(crate) mirror: bool, pub(crate) btn_scale: f32, pub(crate) pos: Vec2,
}
pub(crate) fn save_serialize(d: &SaveData) -> String {
    format!("version=1\nchapter={}\nkills={}\nhp={}\nbahan={}\nikan={}\nweapon={}\nleader={}\nmirror={}\nbtn={}\nx={}\ny={}\n",
        d.chapter, d.kills, d.hp, d.bahan, d.ikan, d.weapon, d.leader,
        d.mirror as i32, (d.btn_scale * 100.0).round() as i32,
        d.pos.x.round() as i32, d.pos.y.round() as i32)
}
pub(crate) fn save_parse(text: &str) -> Option<SaveData> {
    let get = |k: &str| -> Option<i64> {
        text.lines().filter_map(|l| l.split_once('='))
            .find(|(key, _)| *key == k).and_then(|(_, v)| v.trim().parse().ok())
    };
    if get("version")? != 1 { return None; } // versi asing: tolak, jangan setengah muat
    let chapter = get("chapter")?;
    if !(0..CHAPTERS.len() as i64).contains(&chapter) { return None; }
    let btn = get("btn").unwrap_or(100);
    let btn_scale = [0.85f32, 1.0, 1.18].into_iter()
        .min_by_key(|b| ((b * 100.0) as i64 - btn).abs()).unwrap();
    Some(SaveData {
        chapter: chapter as usize,
        kills: get("kills").unwrap_or(0).clamp(0, 9999) as i32,
        hp: get("hp").unwrap_or(10).clamp(1, 10) as i32,
        bahan: get("bahan").unwrap_or(0).clamp(0, 9999) as i32,
        ikan: get("ikan").unwrap_or(0).clamp(0, 9999) as i32,
        weapon: get("weapon").unwrap_or(0).clamp(0, 3) as usize,
        leader: get("leader").unwrap_or(0).clamp(0, 1) as usize,
        mirror: get("mirror").unwrap_or(0) != 0,
        btn_scale,
        // posisi liar (save rusak/tamper) di-clamp: tanpa ini pemain bisa
        // terlempar jutaan unit dari desa dan praktis tidak bisa pulang
        pos: vec2(get("x").unwrap_or(160).clamp(-2_000_000, 2_000_000) as f32,
                  get("y").unwrap_or(64).clamp(-2_000_000, 2_000_000) as f32),
    })
}
pub(crate) fn save_write(path: &std::path::Path, d: &SaveData) -> bool {
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, save_serialize(d)).is_err() { return false; }
    if path.exists() { let _ = std::fs::rename(path, path.with_extension("bak")); }
    std::fs::rename(&tmp, path).is_ok()
}
pub(crate) fn save_read(path: &std::path::Path) -> Option<SaveData> {
    for p in [path.to_path_buf(), path.with_extension("bak")] {
        if let Ok(text) = std::fs::read_to_string(&p) {
            if let Some(d) = save_parse(&text) { return Some(d); }
        }
    }
    None
}
pub(crate) fn save_path() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "android")]
    let dirs = ["/data/data/rust.pixel/files", "/data/user/0/rust.pixel/files"];
    #[cfg(not(target_os = "android"))]
    let dirs = ["."];
    dirs.iter().find_map(|d| {
        std::fs::create_dir_all(d).ok()
            .map(|_| std::path::Path::new(d).join("muse_n_one_save.txt"))
    })
}
