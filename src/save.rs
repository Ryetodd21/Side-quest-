// Simpan progres: serialisasi, parse defensif, tulis atomik + .bak.
use crate::*;

// ---- simpan progres (gamedev-save-systems): data polos berversi, tulis
// atomik tmp+rename dengan .bak, muat defensif (korup/versi baru -> segar).
// quad-storage tidak dipakai: di native ia menulis "local.data" relatif CWD
// yang di Android tidak bisa ditulis. std::fs ke internal storage aplikasi
// (paket rust.pixel dari manifest APK) bisa; desktop memakai folder kerja.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct SaveData {
    pub(crate) chapter: usize, pub(crate) kills: i32, pub(crate) hp: i32, pub(crate) bahan: i32, pub(crate) ikan: i32,
    pub(crate) koin: i32, // mata uang toko; save lama tanpa koin = 0
    pub(crate) weapon: usize, pub(crate) leader: usize, pub(crate) mirror: bool, pub(crate) btn_scale: f32, pub(crate) pos: Vec2,
    pub(crate) seed: u64, // seed dunia PCG; 0 = save lama pra-PCG (migrasi: respawn hub)
    pub(crate) visited: u32, // bit0 hub, bit i+1 node desa i (fast travel)
    // quest sampingan aktif (kind 0 = tidak ada); state machine +
    // counter objektif tersimpan (rpg), save lama default kosong
    pub(crate) quest: Option<SideQuest>,
    // stok warung per urutan shop_buildings: "nasi,bakar,bahan,ikan;..."
    // kosong = stok awal deterministik; timer restock detik tersisa
    pub(crate) stock: String,
    pub(crate) restock_t: i32,
    // cooldown quest per rumah pemberi: daftar (tile bangunan,
    // detik tersisa); format lama satu entri "detik,x,y" tetap
    // terbaca sebagai daftar satu rumah (migrasi aman)
    pub(crate) quest_cds: Vec<((i32, i32), i32)>,
    // cerita bab tertunda: -1 = selesai/tidak ada, >=0 = baris cerita
    // bab ini yang belum selesai dibaca (tutup aplikasi di tengah
    // cerita -> Lanjut masuk cerita lagi, bukan hilang selamanya).
    // Save lama tanpa field ini default -1 = langsung main.
    pub(crate) story: i32,
    // meter per tile saat save ditulis; 0 = save lama skala 10 m
    // (posisi/koordinat quest tidak berlaku di dunia 1 m, migrasi
    // di main.rs: respawn hub, quest dipetakan ke bangunan terdekat)
    pub(crate) scale: i32,
    // pakaian hero: terpilih + mask kepemilikan per hero
    // (Muse, Hana); save lama default bawaan saja
    pub(crate) outfit_sel: [usize; 2],
    pub(crate) outfit_owned: [u8; 2],
    // reputasi per desa (hub + node), jam dunia detik;
    // save lama default netral + 07.00
    pub(crate) rep: Vec<i32>,
    pub(crate) clock: i32,
    // ingatan sosial per warga aktif sejajar urutan make_villagers:
    // (mood, greet_day, help_day); anti-farm harian + mood tidak
    // boleh reset hanya karena aplikasi ditutup/dibuka lagi.
    pub(crate) social: Vec<(i32, i32, i32)>,
    // volume bus persen: [master, musik, efek, suara, mute 0/1];
    // save lama default 100 semua + tidak mute (= level bawaan)
    pub(crate) vol: [i32; 5],
    // alat gali: [mask kepemilikan, terpasang 0/1/2];
    // save lama default tanpa alat (tombol Gali tersembunyi)
    pub(crate) tool: [i32; 2],
    // perahu desa: [x, y, naik 0/1, dirx*100, diry*100];
    // save lama default 0 = tambatan dermaga, tidak naik
    pub(crate) boat: [i32; 5],
}
pub(crate) fn save_serialize(d: &SaveData) -> String {
    let q = d.quest.unwrap_or(SideQuest {
        kind: 0, stage: 0, giver: (0, 0), target: (0, 0),
        need: 0, progress: 0, reward_koin: 0, reward_bahan: 0 });
    let qcd = d.quest_cds.iter()
        .map(|((x, y), t)| format!("{t},{x},{y}"))
        .collect::<Vec<_>>().join(";");
    let rep = d.rep.iter().map(|v| v.to_string())
        .collect::<Vec<_>>().join(",");
    let social = social_encode(&d.social);
    format!("version=1\nchapter={}\nkills={}\nhp={}\nbahan={}\nikan={}\nkoin={}\nweapon={}\nleader={}\nmirror={}\nbtn={}\nx={}\ny={}\nseed={}\nvisited={}\nquest={},{},{},{},{},{},{},{},{},{}\nstock={}\nrestock={}\nqcd={}\nstory={}\nscale={}\noutfit={},{},{},{}\nrep={}\nclock={}\nsocial={}\nvol={},{},{},{},{}\ntool={},{}\nboat={},{},{},{},{}\n",
        d.chapter, d.kills, d.hp, d.bahan, d.ikan, d.koin, d.weapon, d.leader,
        d.mirror as i32, (d.btn_scale * 100.0).round() as i32,
        d.pos.x.round() as i32, d.pos.y.round() as i32, d.seed, d.visited,
        q.kind, q.stage, q.giver.0, q.giver.1, q.target.0, q.target.1,
        q.need, q.progress, q.reward_koin, q.reward_bahan,
        d.stock, d.restock_t, qcd, d.story, d.scale,
        d.outfit_sel[0], d.outfit_sel[1],
        d.outfit_owned[0], d.outfit_owned[1], rep, d.clock, social,
        d.vol[0], d.vol[1], d.vol[2], d.vol[3], d.vol[4],
        d.tool[0], d.tool[1],
        d.boat[0], d.boat[1], d.boat[2], d.boat[3], d.boat[4])
}
pub(crate) fn save_parse(text: &str) -> Option<SaveData> {
    let get = |k: &str| -> Option<i64> {
        text.lines().filter_map(|l| l.split_once('='))
            .find(|(key, _)| *key == k).and_then(|(_, v)| v.trim().parse().ok())
    };
    if get("version")? != 1 { return None; } // versi asing: tolak, jangan setengah muat
    let chapter = get("chapter")?;
    if !(0..CHAPTERS.len() as i64).contains(&chapter) { return None; }
    let quest_cds = parse_qcd(text);
    let btn = get("btn").unwrap_or(100);
    let btn_scale = [0.85f32, 1.0, 1.18].into_iter()
        .min_by_key(|b| ((b * 100.0) as i64 - btn).abs()).unwrap_or(1.0);
    Some(SaveData {
        chapter: chapter as usize,
        kills: get("kills").unwrap_or(0).clamp(0, 9999) as i32,
        hp: get("hp").unwrap_or(10).clamp(1, 10) as i32,
        bahan: get("bahan").unwrap_or(0).clamp(0, 9999) as i32,
        ikan: get("ikan").unwrap_or(0).clamp(0, 9999) as i32,
        koin: get("koin").unwrap_or(0).clamp(0, 9999) as i32,
        weapon: get("weapon").unwrap_or(0).clamp(0, 3) as usize,
        leader: get("leader").unwrap_or(0).clamp(0, 1) as usize,
        mirror: get("mirror").unwrap_or(0) != 0,
        btn_scale,
        // posisi liar (save rusak/tamper) di-clamp: tanpa ini pemain bisa
        // terlempar jutaan unit dari desa dan praktis tidak bisa pulang
        pos: vec2(get("x").unwrap_or(160).clamp(-2_000_000, 2_000_000) as f32,
                  get("y").unwrap_or(64).clamp(-2_000_000, 2_000_000) as f32),
        // seed hilang/rusak = 0 (save lama): progres tetap, posisi
        // tidak dipercaya di dunia PCG baru -> respawn hub kampus
        seed: text.lines().filter_map(|l| l.split_once('='))
            .find(|(key, _)| *key == "seed")
            .and_then(|(_, v)| v.trim().parse::<u64>().ok()).unwrap_or(0),
        // save lama tanpa visited: hub saja yang terbuka fast travel
        visited: get("visited").filter(|&v| v >= 0).map(|v| v as u32).unwrap_or(1) | 1,
        quest: parse_quest(text),
        stock: text.lines().filter_map(|l| l.split_once('='))
            .find(|(key, _)| *key == "stock")
            .map(|(_, v)| v.trim().chars()
                .filter(|c| c.is_ascii_digit() || *c == ',' || *c == ';')
                .take(512).collect())
            .unwrap_or_default(),
        restock_t: get("restock").unwrap_or(180).clamp(0, 180) as i32,
        quest_cds,
        story: get("story").unwrap_or(-1).clamp(-1, 99) as i32,
        scale: get("scale").unwrap_or(0).clamp(0, 99) as i32,
        outfit_sel: parse_outfit(text).0,
        outfit_owned: parse_outfit(text).1,
        rep: parse_rep(text),
        clock: get("clock").unwrap_or(CLOCK_START as i64)
            .clamp(0, 10_000_000) as i32,
        social: parse_social(text),
        vol: parse_vol(text),
        tool: parse_tool(text),
        boat: parse_boat(text),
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
// Linux/desktop: XDG_DATA_HOME atau ~/.local/share, subfolder
// muse-n-one; "." hanya cadangan terakhir (mis. HOME tidak ada).
// Android tetap folder privat aplikasi seperti sebelumnya.
#[cfg_attr(target_os = "android", allow(dead_code))]
pub(crate) fn xdg_save_dir(xdg: Option<&str>, home: Option<&str>)
    -> Option<std::path::PathBuf> {
    if let Some(x) = xdg.filter(|s| !s.is_empty()) {
        return Some(std::path::Path::new(x).join("muse-n-one"));
    }
    home.filter(|s| !s.is_empty()).map(|h|
        std::path::Path::new(h).join(".local/share/muse-n-one"))
}
fn save_dirs() -> Vec<std::path::PathBuf> {
    #[cfg(target_os = "android")]
    { vec!["/data/data/rust.pixel/files".into(),
           "/data/user/0/rust.pixel/files".into()] }
    #[cfg(not(target_os = "android"))]
    {
        let mut dirs = Vec::new();
        if let Some(d) = xdg_save_dir(
            std::env::var("XDG_DATA_HOME").ok().as_deref(),
            std::env::var("HOME").ok().as_deref()) {
            dirs.push(d);
        }
        dirs.push(".".into());
        dirs
    }
}
// semua kandidat lokasi save, urutan prioritas; muat mencoba
// semuanya (save bisa saja tertulis di folder cadangan), simpan
// mencoba satu-satu sampai ada yang benar-benar berhasil ditulis
// -- folder yang berhasil DIBUAT belum tentu berhasil DITULIS
// (storage penuh/read-only), dan kegagalan simpan tidak boleh diam.
pub(crate) fn save_candidates() -> Vec<std::path::PathBuf> {
    save_dirs().iter()
        .map(|d| d.join("muse_n_one_save.txt"))
        .collect()
}
pub(crate) fn save_path() -> Option<std::path::PathBuf> {
    save_dirs().iter().find_map(|d| {
        std::fs::create_dir_all(d).ok()
            .map(|_| d.join("muse_n_one_save.txt"))
    })
}
// tulis ke kandidat pertama yang berhasil; false = semua gagal
// (pemanggil wajib memberi tahu pemain, bukan diam saja).
pub(crate) fn save_try_paths(paths: &[std::path::PathBuf],
                             d: &SaveData) -> bool {
    paths.iter().any(|p| {
        if let Some(dir) = p.parent() {
            if !dir.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(dir);
            }
        }
        save_write(p, d)
    })
}

// ---- log panic: crash berikutnya harus bisa didiagnosis dari HP.
// Hook menulis pesan+lokasi panic ke folder yang sama dengan save,
// lalu meneruskan ke hook lama (log console miniquad/macroquad).
// Semua error tulis diabaikan: hook tidak boleh ikut panic.
pub(crate) fn panic_log_path() -> Option<std::path::PathBuf> {
    save_path().map(|p| p.with_file_name("muse_n_one_panic.txt"))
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
        if let Some(p) = panic_log_path() {
            panic_log_write(&p, &format!("{}", info));
        }
        prev(info);
    }));
}

// quest tersimpan defensif: format rusak/asing = tidak ada quest,
// progres lain tidak ikut hilang. Nilai di-clamp ke rentang dunia.
fn parse_quest(text: &str) -> Option<SideQuest> {
    let raw = text.lines().filter_map(|l| l.split_once('='))
        .find(|(key, _)| *key == "quest").map(|(_, v)| v.trim())?;
    let nums: Vec<i64> = raw.split(',')
        .map(|v| v.trim().parse::<i64>().unwrap_or(-9999)).collect();
    if nums.len() != 10 { return None; }
    let kind = nums[0];
    if !(1..=5).contains(&kind) { return None; }
    let coord = |v: i64| v.clamp(-1000, 999) as i32;
    let need = nums[6].clamp(1, 99) as i32;
    let progress = nums[7].clamp(0, 99) as i32;
    Some(SideQuest {
        kind: kind as u8,
        // counter slime sudah penuh tapi stage masih aktif (save
        // lama/tamper): normalisasi READY, jangan paksa bunuh lagi
        stage: if nums[1] == 2
            || (kind == QUEST_SLAY as i64 && progress >= need) {
            QUEST_READY } else { QUEST_ACTIVE },
        giver: (coord(nums[2]), coord(nums[3])),
        target: (coord(nums[4]), coord(nums[5])),
        need,
        progress,
        reward_koin: nums[8].clamp(0, 999) as i32,
        reward_bahan: nums[9].clamp(0, 99) as i32,
    })
}
// cooldown quest tersimpan defensif: daftar "detik,x,y;detik,x,y"
// (format lama satu entri tanpa ';' terbaca sama); rusak/hilang =
// kosong (boleh lagi). Duplikat rumah: sisa terlama yang menang;
// daftar dibatasi QUEST_CD_MAX entri.
fn parse_qcd(text: &str) -> Vec<((i32, i32), i32)> {
    let Some(raw) = text.lines().filter_map(|l| l.split_once('='))
        .find(|(key, _)| *key == "qcd").map(|(_, v)| v.trim()) else {
        return Vec::new();
    };
    let mut out: Vec<((i32, i32), i32)> = Vec::new();
    for entry in raw.split(';') {
        let nums: Vec<i64> = entry.split(',')
            .map(|v| v.trim().parse::<i64>().unwrap_or(0)).collect();
        if nums.len() != 3 { continue; }
        let secs = nums[0].clamp(0, QUEST_COOLDOWN as i64) as i32;
        if secs <= 0 { continue; }
        let giver = (nums[1].clamp(-1000, 999) as i32,
                     nums[2].clamp(-1000, 999) as i32);
        if let Some((_, t)) = out.iter_mut().find(|(g, _)| *g == giver) {
            *t = (*t).max(secs);
        } else if out.len() < QUEST_CD_MAX {
            out.push((giver, secs));
        }
    }
    out
}
// stok tersimpan -> daftar per warung; entri rusak/kurang diganti
// stok awal warung itu (main.rs menyelaraskan panjangnya).
pub(crate) fn parse_stock(text: &str) -> Vec<ShopStock> {
    text.split(';').filter(|e| !e.is_empty()).take(64).map(|e| {
        let n: Vec<i32> = e.split(',')
            .map(|v| v.trim().parse::<i32>().unwrap_or(0)
                .clamp(0, STOCK_CAP)).collect();
        ShopStock {
            nasi: n.first().copied().unwrap_or(0),
            ikan_bakar: n.get(1).copied().unwrap_or(0),
            bahan: n.get(2).copied().unwrap_or(0),
            ikan: n.get(3).copied().unwrap_or(0),
        }
    }).collect()
}
pub(crate) fn stock_encode(stocks: &[ShopStock]) -> String {
    stocks.iter().map(|s| format!("{},{},{},{}",
        s.nasi, s.ikan_bakar, s.bahan, s.ikan))
        .collect::<Vec<_>>().join(";")
}

// pakaian tersimpan defensif: "sel_muse,sel_hana,mask_muse,mask_hana";
// rusak/hilang = bawaan dimiliki+terpilih. Terpilih yang belum
// dimiliki (tamper) diturunkan ke bawaan, mask selalu memuat bit 0.
fn parse_outfit(text: &str) -> ([usize; 2], [u8; 2]) {
    let raw = text.lines().filter_map(|l| l.split_once('='))
        .find(|(key, _)| *key == "outfit").map(|(_, v)| v.trim());
    let nums: Vec<i64> = raw.map_or(Vec::new(), |r| r.split(',')
        .map(|v| v.trim().parse::<i64>().unwrap_or(0)).collect());
    let mut sel = [0usize; 2];
    let mut owned = [1u8; 2];
    for i in 0..2 {
        owned[i] = (nums.get(2 + i).copied().unwrap_or(1)
            .clamp(0, 15) as u8) | 1;
        let s = nums.get(i).copied().unwrap_or(0)
            .clamp(0, OUTFIT_COUNT as i64 - 1) as usize;
        sel[i] = if outfit_owned(owned[i], s) { s } else { 0 };
    }
    (sel, owned)
}
// reputasi tersimpan defensif: daftar i32 dibatasi 32 desa,
// tiap nilai di-clamp rentang reputasi; rusak = netral.
fn parse_rep(text: &str) -> Vec<i32> {
    let Some(raw) = text.lines().filter_map(|l| l.split_once('='))
        .find(|(key, _)| *key == "rep").map(|(_, v)| v.trim()) else {
        return Vec::new();
    };
    raw.split(',').filter(|e| !e.is_empty()).take(32)
        .map(|v| v.trim().parse::<i32>().unwrap_or(0)
             .clamp(REP_MIN, REP_MAX)).collect()
}

// ingatan sosial warga: "mood,greet_day,help_day;..." sejajar
// urutan villagers deterministik seed yang sama. Parse defensif:
// mood di-clamp -3..3, hari di-clamp -1..100000, maks 128 warga;
// entri rusak = netral/belum pernah (bukan crash, bukan farm
// tak terbatas karena rep tetap tersimpan terpisah).
pub(crate) fn social_encode(social: &[(i32, i32, i32)]) -> String {
    social.iter().map(|&(m, g, h)| format!("{m},{g},{h}"))
        .collect::<Vec<_>>().join(";")
}
pub(crate) fn parse_social(text: &str) -> Vec<(i32, i32, i32)> {
    let Some(raw) = text.lines().filter_map(|l| l.split_once('='))
        .find(|(key, _)| *key == "social").map(|(_, v)| v.trim()) else {
        return Vec::new();
    };
    raw.split(';').filter(|e| !e.is_empty()).take(128).map(|e| {
        let n: Vec<i64> = e.split(',')
            .map(|v| v.trim().parse::<i64>().unwrap_or(0)).collect();
        (n.first().copied().unwrap_or(0).clamp(-3, 3) as i32,
         n.get(1).copied().unwrap_or(-1).clamp(-1, 100_000) as i32,
         n.get(2).copied().unwrap_or(-1).clamp(-1, 100_000) as i32)
    }).collect()
}

// volume tersimpan defensif: "master,musik,efek,suara,mute"
// persen 0..100, mute 0/1; rusak/hilang per posisi = 100/0
// (level bawaan), nilai liar di-clamp bukan ditolak.
pub(crate) fn parse_vol(text: &str) -> [i32; 5] {
    let raw = text.lines().filter_map(|l| l.split_once('='))
        .find(|(key, _)| *key == "vol").map(|(_, v)| v.trim());
    let nums: Vec<i64> = raw.map_or(Vec::new(), |r| r.split(',')
        .map(|v| v.trim().parse::<i64>().unwrap_or(-1)).collect());
    let mut out = [100, 100, 100, 100, 0];
    for i in 0..4 {
        if let Some(&v) = nums.get(i) {
            if v >= 0 { out[i] = v.clamp(0, 100) as i32; }
        }
    }
    if nums.get(4).copied().unwrap_or(0) != 0 { out[4] = 1; }
    out
}

// alat gali tersimpan defensif: "mask,terpasang"; rusak/hilang
// = tanpa alat, terpasang yang belum dimiliki diturunkan ke 0.
pub(crate) fn parse_tool(text: &str) -> [i32; 2] {
    let raw = text.lines().filter_map(|l| l.split_once('='))
        .find(|(key, _)| *key == "tool").map(|(_, v)| v.trim());
    let nums: Vec<i64> = raw.map_or(Vec::new(), |r| r.split(',')
        .map(|v| v.trim().parse::<i64>().unwrap_or(0)).collect());
    let mask = nums.first().copied().unwrap_or(0).clamp(0, 3) as i32;
    let eq = nums.get(1).copied().unwrap_or(0).clamp(0, 2) as i32;
    let eq = if eq > 0 && tool_owned(mask as u8, eq as usize) {
        eq } else { 0 };
    [mask, eq]
}

// perahu tersimpan defensif: posisi di-clamp dunia, naik 0/1,
// arah -100..100; rusak/hilang = nol (tambatan dermaga).
pub(crate) fn parse_boat(text: &str) -> [i32; 5] {
    let raw = text.lines().filter_map(|l| l.split_once('='))
        .find(|(key, _)| *key == "boat").map(|(_, v)| v.trim());
    let nums: Vec<i64> = raw.map_or(Vec::new(), |r| r.split(',')
        .map(|v| v.trim().parse::<i64>().unwrap_or(0)).collect());
    let g = |i: usize, lo: i64, hi: i64| nums.get(i).copied()
        .unwrap_or(0).clamp(lo, hi) as i32;
    [g(0, -16000, 16000), g(1, -16000, 16000),
     if g(2, 0, 1) != 0 { 1 } else { 0 },
     g(3, -100, 100), g(4, -100, 100)]
}
