// Save progres grinding (gamedev-save-systems): data polos
// key=value berversi, tulis atomik tmp -> .bak -> rename,
// muat defensif (versi lebih baru ditolak, .bak jadi cadangan).
// Cerita tetap tidak ada: yang disimpan hanya progres grinding
// + pengaturan. Tanpa dependensi baru (format teks sendiri).
use crate::*;

pub(crate) const SAVE_VERSION: i32 = 2;

#[derive(Clone, PartialEq, Debug)]
pub(crate) struct SaveData {
    pub(crate) seed: u64,
    pub(crate) level: i32,
    pub(crate) xp: i32,
    pub(crate) hp: i32,
    pub(crate) kills: i32,
    pub(crate) koin: i32,
    pub(crate) bahan: i32,
    pub(crate) ikan: i32,
    pub(crate) daging_mentah: i32, // save lama: 0
    pub(crate) inti: i32,
    pub(crate) weapon: usize,
    pub(crate) weapon_up: [i32; 4],
    pub(crate) mage_element: usize, // elemen mage 0..4 (save lama: Api)
    pub(crate) bow_class: usize, // kelas busur 0..2 (save lama: Short)
    // cooldown mage tersimpan (save lama: 0 = siap): relog
    // tidak boleh jadi jalan pintas heal/skill/ganti elemen
    pub(crate) mage_switch_cd: f32,
    pub(crate) mage_heal_cd: f32,
    pub(crate) mage_skill_cd: [f32; 5], // per elemen
    pub(crate) cahaya_heal_cd: f32, // heal-per-kena Cahaya (token ke-8 mage_cd)
    pub(crate) leader: usize,
    pub(crate) pos: (f32, f32),
    pub(crate) outfit_sel: [usize; 2],
    pub(crate) outfit_owned: [u8; 2],
    pub(crate) tool_owned: u8,
    pub(crate) tool_equipped: usize,
    pub(crate) rep: Vec<i32>,
    pub(crate) visited: u32,
    pub(crate) boat: (f32, f32, bool),
    pub(crate) boss_cd: f32,   // respawn Golem Puncak
    pub(crate) ponggo_cd: f32, // respawn Ponggo
    pub(crate) golem_kills: i32,
    pub(crate) ponggo_kills: i32,
    pub(crate) clock: f32,
    pub(crate) mirror: bool,
    pub(crate) btn_scale: f32,
    pub(crate) cam_sens: f32, // sensitivitas orbit (save lama: 1,0)
    pub(crate) cam_invert: bool, // balik Y orbit (save lama: mati)
    pub(crate) cam_mode: u8, // 0 TPS kanan 1 TPS kiri (2 lama -> 0)
    pub(crate) vol: [f32; 4],
    pub(crate) muted: bool,
    pub(crate) perf_on: bool,
    pub(crate) gfx: GfxSettings, // chunk/grafis/partikel/shadow/cahaya terpisah (save lama quality= dimigrasi)
    pub(crate) keys: Bindings, // rebind (save lama: bawaan)
    pub(crate) fase3: u8, // tahap quest pembuka Danau (0..4)
    pub(crate) fase4: u8, // tahap quest kota Limboto (0..4)
    pub(crate) fase5: u8, // tahap quest koridor timur (0..4)
    pub(crate) fase6: u8, // tahap quest koridor Saleh Kadir/Telaga (0..4)
    pub(crate) quest: Option<SideQuest>,
    pub(crate) quest_cds: Vec<((i32, i32), f32)>,
    pub(crate) social: Vec<(i32, i32)>, // greet/help day per warga
    pub(crate) loot: Vec<(i32, i32)>,
    pub(crate) world_mode: u8, pub(crate) map_data_version: u8,
}

impl Default for SaveData {
    fn default() -> SaveData {
        SaveData {
            seed: DEFAULT_SEED, level: 1, xp: 0, hp: max_hp(1),
            kills: 0, koin: 0, bahan: 0, ikan: 0, daging_mentah: 0, inti: 0,
            weapon: 0, weapon_up: [0; 4], mage_element: 0, bow_class: 0,
            mage_switch_cd: 0.0, mage_heal_cd: 0.0,
            mage_skill_cd: [0.0; 5], cahaya_heal_cd: 0.0, leader: 0,
            pos: (0.0, 0.0), outfit_sel: [0; 2],
            outfit_owned: [1; 2], tool_owned: 0, tool_equipped: 0,
            rep: Vec::new(), visited: 1, boat: (0.0, 0.0, false),
            boss_cd: 0.0, ponggo_cd: 0.0, golem_kills: 0,
            ponggo_kills: 0, clock: CLOCK_START, mirror: false,
            btn_scale: 1.0, cam_sens: 1.0, cam_invert: false,
            cam_mode: CAM_MODE_TPS_R,
            vol: [1.0; 4], muted: false,
            perf_on: false,
            gfx: GfxSettings::default_platform(!cfg!(target_os = "android")),
            keys: Bindings::default(),
            fase3: 0, fase4: 0, fase5: 0, fase6: 0, quest: None, quest_cds: Vec::new(),
            social: Vec::new(), loot: Vec::new(), world_mode: 1, map_data_version: 1,
        }
    }
}

fn csv_i32(v: &[i32]) -> String {
    v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",")
}
fn csv_f32(v: &[f32]) -> String {
    v.iter().map(|n| format!("{:.3}", n))
        .collect::<Vec<_>>().join(",")
}

pub(crate) fn save_serialize(d: &SaveData) -> String {
    let quest = d.quest.map_or(String::new(), |q| format!(
        "{},{},{},{},{},{},{},{},{},{}", q.kind, q.stage,
        q.giver.0, q.giver.1, q.target.0, q.target.1, q.need,
        q.progress, q.reward_koin, q.reward_bahan));
    let quest_cds = d.quest_cds.iter()
        .map(|((x, y), t)| format!("{x},{y},{t:.0}"))
        .collect::<Vec<_>>().join(";");
    let social = d.social.iter()
        .map(|(g, h)| format!("{g},{h}"))
        .collect::<Vec<_>>().join(";");
    let loot = d.loot.iter()
        .map(|(x, y)| format!("{x},{y}"))
        .collect::<Vec<_>>().join(";");
    format!(
        "version={}\nworld_mode={}\nmap_data_version={}\nseed={}\nlevel={}\nxp={}\nhp={}\nkills={}\n\
         koin={}\nbahan={}\nikan={}\ndaging_mentah={}\ninti={}\nweapon={}\n\
         weapon_up={}\nmage_element={}\nbow_class={}\nmage_cd={}\nleader={}\npos={:.1},{:.1}\n\
         outfit_sel={},{}\noutfit_owned={},{}\ntool_owned={}\n\
         tool_equipped={}\nrep={}\nvisited={}\n\
         boat={:.1},{:.1},{}\nboss_cd={:.1}\nponggo_cd={:.1}\n\
         golem_kills={}\nponggo_kills={}\nclock={:.1}\n\
         mirror={}\nbtn_scale={:.3}\ncam_sens={:.3}\ncam_invert={}\ncam_mode={}\nvol={}\nmuted={}\nperf={}\nquality={}\nchunk={}\ngrafis={}\npartikel={}\nshadow={}\ncahaya={}\n\
         quest={}\nfase3={}\nfase4={}\nfase5={}\nfase6={}\nquest_cds={}\nsocial={}\nloot={}\nkeys={}\n",
        SAVE_VERSION, d.world_mode, d.map_data_version, d.seed, d.level, d.xp, d.hp, d.kills,
        d.koin, d.bahan, d.ikan, d.daging_mentah, d.inti, d.weapon,
        csv_i32(&d.weapon_up), d.mage_element, d.bow_class.min(2),
        csv_f32(&[d.mage_switch_cd, d.mage_heal_cd,
                  d.mage_skill_cd[0], d.mage_skill_cd[1],
                  d.mage_skill_cd[2], d.mage_skill_cd[3],
                  d.mage_skill_cd[4], d.cahaya_heal_cd]),
        d.leader, d.pos.0, d.pos.1,
        d.outfit_sel[0], d.outfit_sel[1],
        d.outfit_owned[0], d.outfit_owned[1], d.tool_owned,
        d.tool_equipped, csv_i32(&d.rep), d.visited,
        d.boat.0, d.boat.1, d.boat.2 as i32, d.boss_cd,
        d.ponggo_cd, d.golem_kills, d.ponggo_kills, d.clock,
        d.mirror as i32, d.btn_scale, cam_sens_clamp(d.cam_sens),
        d.cam_invert as i32, cam_mode_clamp(d.cam_mode),
        csv_f32(&d.vol),
        d.muted as i32, d.perf_on as i32,
        // quality= tetap ditulis (= grafis) supaya build lama
        // membaca save baru dengan tingkat setara
        quality_clamp(d.gfx.grafis),
        quality_clamp(d.gfx.chunk), quality_clamp(d.gfx.grafis),
        quality_clamp(d.gfx.partikel), d.gfx.shadow.min(3),
        quality_clamp(d.gfx.cahaya),
        quest, d.fase3.min(4), d.fase4.min(4), d.fase5.min(4), d.fase6.min(4), quest_cds, social, loot,
        d.keys.serialize())
}

// parse defensif: field hilang = default, nilai di luar rentang
// di-clamp, versi lebih baru dari build ini ditolak (None),
// tanpa version/seed/level = bukan save kita (None).
pub(crate) fn save_parse(text: &str) -> Option<SaveData> {
    let mut d = SaveData::default();
    let (mut have_version, mut have_seed, mut have_level) =
        (false, false, false);
    let mut save_version = 1i64;
    // pengaturan grafis: kumpulkan dulu, terapkan sesudah
    // loop (urutan field di file tidak boleh menentukan
    // hasil). Field baru menang; yang hilang/rusak jatuh
    // ke migrasi quality= lama, bukan default platform.
    let mut legacy_quality: Option<u8> = None;
    let mut gfx_new: [Option<u8>; 5] = [None; 5];
    for line in text.lines().take(96) {
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        let i = |s: &str| s.parse::<i64>().ok();
        let f = |s: &str| s.parse::<f32>().ok()
            .filter(|n| n.is_finite());
        match k {
            "version" => {
                let ver = i(v)?;
                if ver > SAVE_VERSION as i64 || ver < 1 {
                    return None; // save build lebih baru: tolak
                }
                have_version = true; save_version = ver;
            }
            "world_mode" => d.world_mode = i(v).unwrap_or(1).clamp(0,1) as u8,
            "map_data_version" => d.map_data_version = i(v).unwrap_or(1).clamp(0,255) as u8,
            "seed" => { d.seed = v.parse::<u64>().ok()?; have_seed = true; }
            "level" => {
                d.level = i(v)?.clamp(1, LEVEL_MAX as i64) as i32;
                have_level = true;
            }
            "xp" => d.xp = i(v).unwrap_or(0).clamp(0, 100_000) as i32,
            "hp" => d.hp = i(v).unwrap_or(1).clamp(1, 999) as i32,
            "kills" => d.kills = i(v).unwrap_or(0).clamp(0, 1_000_000) as i32,
            "koin" => d.koin = i(v).unwrap_or(0).clamp(0, KOIN_MAKS as i64) as i32,
            "bahan" => d.bahan = i(v).unwrap_or(0).clamp(0, 1_000_000) as i32,
            "ikan" => d.ikan = i(v).unwrap_or(0).clamp(0, 1_000_000) as i32,
            "daging_mentah" => d.daging_mentah =
                i(v).unwrap_or(0).clamp(0, 1_000_000) as i32,
            "inti" => d.inti = i(v).unwrap_or(0).clamp(0, 1_000_000) as i32,
            "weapon" => d.weapon = weapon_allowed(i(v).unwrap_or(0).clamp(0, 3) as usize),
            "weapon_up" => {
                for (j, part) in v.split(',').take(4).enumerate() {
                    d.weapon_up[j] = part.parse::<i32>().unwrap_or(0)
                        .clamp(0, UPGRADE_MAX);
                }
            }
            "mage_element" => d.mage_element =
                i(v).unwrap_or(0).clamp(0, 4) as usize,
            "bow_class" => d.bow_class =
                i(v).unwrap_or(0).clamp(0, 2) as usize,
            // mage_cd=switch,heal,skill Api..Cahaya,cahaya_heal;
            // token ke-8 baru: save lama 7 token = cahaya siap
            // (0), build lama membaca save baru mengabaikan
            // token ke-8 (take(7) lama). Tiap nilai
            // di-clamp 0..cooldown penuhnya (save korup/edit
            // tidak bisa mengunci mage selamanya / negatif),
            // token rusak = 0 untuk posisi itu saja
            "mage_cd" => {
                let maxes = [ELEMENT_SWITCH_CD, MAGE_HEAL_CD,
                    mage_skill(0, 1).cd, mage_skill(1, 1).cd,
                    mage_skill(2, 1).cd, mage_skill(3, 1).cd,
                    mage_skill(4, 1).cd, CAHAYA_HEAL_CD];
                let mut vals = [0.0f32; 8];
                for (j, part) in v.split(',').take(8).enumerate() {
                    vals[j] = f(part).unwrap_or(0.0)
                        .clamp(0.0, maxes[j]);
                }
                d.mage_switch_cd = vals[0];
                d.mage_heal_cd = vals[1];
                d.mage_skill_cd = [vals[2], vals[3], vals[4],
                                   vals[5], vals[6]];
                d.cahaya_heal_cd = vals[7];
            }
            "leader" => d.leader = i(v).unwrap_or(0).clamp(0, 1) as usize,
            "pos" => {
                let mut it = v.split(',');
                if let (Some(x), Some(y)) =
                    (it.next().and_then(f), it.next().and_then(f)) {
                    d.pos = (x.clamp(MAP1_X_MIN as f32*T, MAP1_X_MAX as f32*T), y.clamp(MAP1_Y_MIN as f32*T, MAP1_Y_MAX as f32*T));
                }
            }
            "outfit_sel" => {
                let mut it = v.split(',');
                for j in 0..2 {
                    d.outfit_sel[j] = it.next()
                        .and_then(|s| s.parse::<usize>().ok())
                        .unwrap_or(0).min(3);
                }
            }
            "outfit_owned" => {
                let mut it = v.split(',');
                for j in 0..2 {
                    d.outfit_owned[j] = it.next()
                        .and_then(|s| s.parse::<u8>().ok())
                        .unwrap_or(1) | 1; // pakaian dasar selalu punya
                }
            }
            "tool_owned" => d.tool_owned =
                v.parse::<u8>().unwrap_or(0) & 0b111, // bit0 pacul bit1 sekop bit2 obor
            "tool_equipped" => d.tool_equipped =
                i(v).unwrap_or(0).clamp(0, 3) as usize,
            "rep" => {
                d.rep = if v.is_empty() { Vec::new() } else {
                    v.split(',').take(64)
                        .map(|s| s.parse::<i32>().unwrap_or(0)
                            .clamp(-20, 20)).collect()
                };
            }
            "fase3" => d.fase3 =
                v.parse::<u8>().unwrap_or(0).min(4),
            "fase4" => d.fase4 =
                v.parse::<u8>().unwrap_or(0).min(4),
            "fase5" => d.fase5 =
                v.parse::<u8>().unwrap_or(0).min(4),
            "fase6" => d.fase6 =
                v.parse::<u8>().unwrap_or(0).min(4),
            "visited" => d.visited =
                v.parse::<u32>().unwrap_or(1) | 1,
            "boat" => {
                let mut it = v.split(',');
                let (x, y, a) = (it.next().and_then(f),
                                 it.next().and_then(f),
                                 it.next().and_then(i));
                if let (Some(x), Some(y)) = (x, y) {
                    d.boat = (x.clamp(MAP1_X_MIN as f32*T, MAP1_X_MAX as f32*T), y.clamp(MAP1_Y_MIN as f32*T, MAP1_Y_MAX as f32*T),
                              a.unwrap_or(0) != 0);
                }
            }
            "boss_cd" => d.boss_cd =
                f(v).unwrap_or(0.0).clamp(0.0, 3600.0),
            "ponggo_cd" => d.ponggo_cd =
                f(v).unwrap_or(0.0).clamp(0.0, 3600.0),
            "golem_kills" => d.golem_kills =
                i(v).unwrap_or(0).clamp(0, 100_000) as i32,
            "ponggo_kills" => d.ponggo_kills =
                i(v).unwrap_or(0).clamp(0, 100_000) as i32,
            // clock absolut: hari dunia menentukan anti-farm
            // sosial (greet/help day); rem_euclid sehari membuat
            // hari selalu 0 sesudah reload = farm reputasi.
            // Clamp 10 tahun game, bukan dibungkus.
            "clock" => d.clock = f(v).unwrap_or(CLOCK_START)
                .clamp(0.0, DAY_SECS * 3650.0),
            "mirror" => d.mirror = i(v).unwrap_or(0) != 0,
            "btn_scale" => d.btn_scale =
                f(v).unwrap_or(1.0).clamp(0.7, 1.4),
            // sensitivitas orbit: rusak/ekstrem di-clamp,
            // field hilang (save lama) = bawaan 1,0/mati
            "cam_sens" => d.cam_sens =
                cam_sens_clamp(f(v).unwrap_or(1.0)),
            "cam_invert" => d.cam_invert =
                i(v).unwrap_or(0) != 0,
            // mode kamera: Orbit Lama (2) dimatikan ->
            // migrasi TPS Kanan; rusak/ekstrem/hilang sama
            "cam_mode" => d.cam_mode = match i(v) {
                Some(n) => cam_mode_clamp(
                    n.clamp(0, u8::MAX as i64) as u8),
                None => CAM_MODE_TPS_R,
            },
            "vol" => {
                for (j, part) in v.split(',').take(4).enumerate() {
                    d.vol[j] = f(part).unwrap_or(1.0).clamp(0.0, 1.0);
                }
            }
            "muted" => d.muted = i(v).unwrap_or(0) != 0,
            "perf" => d.perf_on = i(v).unwrap_or(0) != 0,
            // preset lama: rusak non-angka diabaikan (default
            // platform), ekstrem di-clamp 0..2
            "quality" => legacy_quality = i(v).map(
                |n| quality_clamp(n.clamp(0, 2) as u8)),
            "chunk" => gfx_new[0] = i(v).map(
                |n| quality_clamp(n.clamp(0, 2) as u8)),
            "grafis" => gfx_new[1] = i(v).map(
                |n| quality_clamp(n.clamp(0, 2) as u8)),
            "partikel" => gfx_new[2] = i(v).map(
                |n| quality_clamp(n.clamp(0, 2) as u8)),
            "shadow" => gfx_new[3] = i(v).map(
                |n| n.clamp(0, 3) as u8),
            "cahaya" => gfx_new[4] = i(v).map(
                |n| quality_clamp(n.clamp(0, 2) as u8)),
            // parse tepat per posisi: satu token rusak menolak
            // entri utuh, bukan menggeser field berikutnya jadi
            // quest/hari lain (filter_map lama melakukan itu)
            "quest" => {
                let n: Option<Vec<i64>> = if v.is_empty() {
                    Some(Vec::new())
                } else {
                    v.split(',').map(|s| s.parse().ok()).collect()
                };
                if let Some(n) = n {
                    if n.len() == 10 && (1..=5).contains(&n[0]) {
                        let c = |j: usize| n[j].clamp(MAP1_X_MIN as i64, MAP1_X_MAX as i64) as i32;
                        d.quest = Some(SideQuest {
                            kind: n[0] as u8,
                            stage: n[1].clamp(1, 2) as u8,
                            giver: (c(2), c(3)), target: (c(4), c(5)),
                            need: n[6].clamp(0, 999) as i32,
                            progress: n[7].clamp(0, 999) as i32,
                            reward_koin: n[8].clamp(0, 9999) as i32,
                            reward_bahan: n[9].clamp(0, 999) as i32,
                        });
                    }
                }
            }
            "quest_cds" => {
                d.quest_cds = v.split(';').take(64).filter_map(|e| {
                    let n: Option<Vec<f32>> = e.split(',')
                        .map(|s| s.parse::<f32>().ok()
                            .filter(|x| x.is_finite())).collect();
                    n.filter(|n| n.len() == 3).map(|n| (
                        (n[0].clamp(MAP1_X_MIN as f32, MAP1_X_MAX as f32) as i32,
                         n[1].clamp(MAP1_Y_MIN as f32, MAP1_Y_MAX as f32) as i32),
                        n[2].clamp(0.0, 3600.0)))
                }).collect();
            }
            "social" => {
                d.social = v.split(';').take(256).filter_map(|e| {
                    let n: Option<Vec<i32>> = e.split(',')
                        .map(|s| s.parse().ok()).collect();
                    n.filter(|n| n.len() == 2).map(|n| (
                        n[0].clamp(-1, 100_000),
                        n[1].clamp(-1, 100_000)))
                }).collect();
            }
            // cache POI sekali ambil: token rusak dibuang per
            // entri, koordinat di-clamp dunia, cap 512 entri
            "loot" => {
                // dedup dulu baru cap 512 unik: duplikat sampah
                // di save korup tidak boleh memakan cap lalu
                // membuang flag asli sesudah autosave (peti
                // hidup lagi tiap relog)
                let mut loot: Vec<(i32, i32)> = Vec::new();
                for e in v.split(';') {
                    if loot.len() >= 512 { break; }
                    let n: Option<Vec<i32>> = e.split(',')
                        .map(|s| s.parse().ok()).collect();
                    if let Some(n) = n.filter(|n| n.len() == 2) {
                        let t = (n[0].clamp(MAP1_X_MIN, MAP1_X_MAX),
                                 n[1].clamp(MAP1_Y_MIN, MAP1_Y_MAX));
                        if !loot.contains(&t) {
                            loot.push(t);
                        }
                    }
                }
                d.loot = loot;
            }
            // rebind: token rusak/reserved per aksi = bawaan
            // aksi itu, bentrok ditukar (Bindings::parse)
            "keys" => d.keys = Bindings::parse(v),
            _ => {} // field tak dikenal: abaikan (kompatibel maju)
        }
    }
    // terapkan pengaturan grafis: migrasi quality lama
    // (atau default platform), lalu field baru menimpa
    // per kategori yang ada dan valid saja
    d.gfx = GfxSettings::migrate(legacy_quality.unwrap_or_else(
        || quality_default(!cfg!(target_os = "android"))));
    if let Some(v) = gfx_new[0] { d.gfx.chunk = v; }
    if let Some(v) = gfx_new[1] { d.gfx.grafis = v; }
    if let Some(v) = gfx_new[2] { d.gfx.partikel = v; }
    if let Some(v) = gfx_new[3] { d.gfx.shadow = v; }
    if let Some(v) = gfx_new[4] { d.gfx.cahaya = v; }
    d.gfx = d.gfx.clamped();
    if have_version && have_seed && have_level {
        // normalisasi XP save lama/rusak ke kurva level
        let (lv, xp, _) = gain_xp(d.level, d.xp, 0);
        d.level = lv; d.xp = xp;
        d.hp = d.hp.min(max_hp(d.level));
        if save_version < 2 || d.world_mode == 0 {
            // migrasi Fase 1: progres terbawa, posisi dunia PCG
            // tidak dipetakan paksa -> dermaga Danau Limboto
            d.world_mode = 1; d.map_data_version = 1;
            d.pos = (16.0, 11.0*T-2.0);
            d.boat = (8.0*T+16.0, 185.0*T+16.0, false);
            d.visited = 1; d.quest = None; d.quest_cds.clear();
            d.loot.clear(); d.social.clear(); d.rep.clear();
        }
        Some(d)
    } else { None }
}

// Headless/preview: jangan baca/tulis save asli pemain.
pub(crate) static NO_SAVE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
pub(crate) fn save_path() -> Option<std::path::PathBuf> {
    if NO_SAVE.load(std::sync::atomic::Ordering::Relaxed) {
        return None;
    }
    data_dir().and_then(|d| {
        std::fs::create_dir_all(&d).ok()
            .map(|_| d.join("muse_n_one_save.txt"))
    })
}

// tulis tahan crash daya: tmp ditulis + sync, save lama
// disalin ke .bak (bukan di-rename pergi: tidak ada jendela
// save utama hilang), tmp di-rename menimpa utama, direktori
// di-sync supaya rename-nya sendiri awet.
pub(crate) fn save_write(path: &std::path::Path, d: &SaveData) -> bool {
    use std::io::Write;
    let tmp = path.with_extension("tmp");
    let bak = path.with_extension("bak");
    let write_tmp = || -> std::io::Result<()> {
        let mut fh = std::fs::File::create(&tmp)?;
        fh.write_all(save_serialize(d).as_bytes())?;
        fh.sync_all()
    };
    if write_tmp().is_err() { return false; }
    if path.exists() {
        let _ = std::fs::copy(path, &bak);
    }
    if std::fs::rename(&tmp, path).is_err() { return false; }
    if let Some(dir) = path.parent() {
        if let Ok(dh) = std::fs::File::open(dir) {
            let _ = dh.sync_all();
        }
    }
    true
}

// muat: utama dulu, gagal/rusak -> .bak. None = tidak ada save.
// Baca terbatas 64 KiB + lossy (seperti log panic): file
// membengkak tidak dimuat utuh, satu byte rusak tidak membuang
// save yang field-nya masih utuh.
pub(crate) fn save_read(path: &std::path::Path) -> Option<SaveData> {
    use std::io::Read;
    for p in [path.to_path_buf(), path.with_extension("bak")] {
        if let Ok(fh) = std::fs::File::open(&p) {
            let mut buf = Vec::new();
            if fh.take(64 * 1024).read_to_end(&mut buf).is_ok() {
                if let Some(d) = save_parse(
                        &String::from_utf8_lossy(&buf)) {
                    return Some(d);
                }
            }
        }
    }
    None
}

pub(crate) fn save_delete(path: &std::path::Path) {
    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(path.with_extension("bak"));
    let _ = std::fs::remove_file(path.with_extension("tmp"));
}
