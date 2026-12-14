// Folder data aplikasi bersama: log panic + save progres
// (save.rs). Android folder privat paket, Linux XDG.
pub(crate) fn data_dir() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "android")]
    { Some("/data/data/rust.pixel/files".into()) }
    #[cfg(not(target_os = "android"))]
    {
        if let Ok(x) = std::env::var("XDG_DATA_HOME") {
            if !x.is_empty() {
                return Some(std::path::Path::new(&x).join("muse-n-one"));
            }
        }
        std::env::var("HOME").ok().filter(|h| !h.is_empty()).map(|h|
            std::path::Path::new(&h).join(".local/share/muse-n-one"))
    }
}
// ---- log panic: crash berikutnya harus bisa didiagnosis dari HP.
// Hook menulis pesan+lokasi panic ke folder data aplikasi,
// lalu meneruskan ke hook lama (log console miniquad/macroquad).
// Semua error tulis diabaikan: hook tidak boleh ikut panic.
pub(crate) fn panic_log_path() -> Option<std::path::PathBuf> {
    data_dir().and_then(|d| {
        std::fs::create_dir_all(&d).ok()
            .map(|_| d.join("muse_n_one_panic.txt"))
    })
}
pub(crate) fn panic_log_write(path: &std::path::Path, msg: &str) {
    let _ = std::fs::write(path, msg);
}
// Baca log crash terakhir TANPA menghapus: strip merah di layar
// judul tampil tiap boot sampai user menghapusnya sendiri (ketuk
// strip), jadi info crash tidak hilang kalau screenshot terlewat.
// None bila tidak ada/kosong.
pub(crate) fn panic_log_read(path: &std::path::Path) -> Option<String> {
    // baca terbatas + lossy: file raksasa tidak dimuat utuh ke memori,
    // dan byte rusak (tulis terputus saat crash) tidak membuat seluruh
    // log tidak terbaca -- info crash tetap tampil sebisanya
    use std::io::Read as _;
    let mut buf = Vec::new();
    std::fs::File::open(path).ok()?
        .take(4096).read_to_end(&mut buf).ok()?;
    let text = String::from_utf8_lossy(&buf);
    let one_line: String = text.trim().chars()
        .map(|c| if c == '\n' || c == '\r' { '|' } else { c })
        .take(160).collect();
    if one_line.is_empty() { None } else { Some(one_line) }
}
// hapus log crash atas perintah user (ketuk strip di layar judul);
// error diabaikan: file yang tidak bisa dihapus hanya tampil lagi.
pub(crate) fn panic_log_clear(path: &std::path::Path) {
    let _ = std::fs::remove_file(path);
}
pub(crate) fn install_panic_hook() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        // panic worker chunk Fase 3 tertangkap catch_unwind
        // dan game jalan terus: bukan crash, jangan tulis
        // log/strip merah palsu di layar judul
        let worker = std::thread::current().name()
            .map_or(false, |n| n.starts_with("chunk-job-"));
        if !worker {
            if let Some(p) = panic_log_path() {
                panic_log_write(&p, &format!("{}", info));
            }
        }
        prev(info);
    }));
}

