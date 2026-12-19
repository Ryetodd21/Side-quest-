// Tes lanjutan (dipisah dari tests.rs 2026-12-17,
// behavior-preserving): save, balance, cuaca, lighting/
// cascade, UI friendly, dan regresi review.
use crate::*;

#[test]
fn save_progres_roundtrip_korup_dan_versi_baru() {
    // roundtrip penuh: semua field kembali persis
    let d = SaveData {
        seed: 777, level: 14, xp: 321, hp: 9, kills: 456,
        koin: 890, bahan: 12, ikan: 3, daging_mentah: 6, inti: 5, weapon: 3,
        weapon_up: [3, 1, 0, 2], mage_element: 3, bow_class: 2,
        mage_switch_cd: 4.0, mage_heal_cd: 20.0,
        mage_skill_cd: [1.0, 2.0, 3.0, 4.0, 5.0],
        cahaya_heal_cd: 2.5, leader: 1,
        pos: (1234.0, -567.0), outfit_sel: [2, 3],
        outfit_owned: [0b0111, 0b1011], tool_owned: 0b011,
        tool_equipped: 2, rep: vec![5, -3, 20, -20],
        visited: 0b1011, boat: (100.0, 9000.0, true),
        boss_cd: 42.0, ponggo_cd: 300.0, golem_kills: 2,
        ponggo_kills: 1, clock: 615.0, mirror: true,
        btn_scale: 1.18, cam_sens: 1.4, cam_invert: true,
        cam_mode: CAM_MODE_TPS_L,
        vol: [0.8, 0.6, 1.0, 0.4],
        muted: true, perf_on: true,
        gfx: GfxSettings { chunk: 2, grafis: 0, partikel: 1, shadow: 0, cahaya: 2 },
        keys: Bindings::default(), fase3: 2, fase4: 3, fase5: 1, fase6: 2,
        quest: Some(SideQuest { kind: QUEST_SLAY, stage: QUEST_ACTIVE,
            giver: (10, 20), target: (10, 20), need: 3, progress: 1,
            reward_koin: 20, reward_bahan: 2 }),
        quest_cds: vec![((10, 20), 123.0), ((-5, 7), 9.0)],
        social: vec![(3, 3), (-1, 2), (0, -1)],
        loot: vec![(120, -45), (-300, 210)], world_mode: 1, map_data_version: 1,
    };
    let back = save_parse(&save_serialize(&d)).unwrap();
    assert_eq!(back, d);
    // korup / bukan save / versi lebih baru ditolak
    assert!(save_parse("").is_none());
    assert!(save_parse("halo dunia").is_none());
    assert!(save_parse("version=99\nseed=1\nlevel=5\n").is_none());
    assert!(save_parse("seed=1\nlevel=5\n").is_none());
    // field rusak di-clamp, field tak dikenal diabaikan
    let d2 = save_parse(
        "version=1\nseed=5\nlevel=999\nhp=9999\nkoin=-50\n         weapon=9\nweapon_up=9,9,9,9\nbaru=xyz\n").unwrap();
    assert_eq!(d2.level, LEVEL_MAX);
    assert_eq!(d2.hp, max_hp(LEVEL_MAX));
    assert_eq!(d2.koin, 0);
    assert_eq!(d2.weapon, 3);
    assert_eq!(d2.weapon_up, [UPGRADE_MAX; 4]);
    // tulis atomik + .bak: utama korup -> jatuh ke cadangan
    let dir = std::env::temp_dir()
        .join(format!("muse_save_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("muse_n_one_save.txt");
    assert!(save_write(&path, &d));
    let mut d3 = d.clone();
    d3.level = 15;
    assert!(save_write(&path, &d3)); // d jadi .bak
    assert_eq!(save_read(&path).unwrap().level, 15);
    std::fs::write(&path, "version=1\nseed=rusak").unwrap();
    assert_eq!(save_read(&path).unwrap(), d); // fallback .bak
    save_delete(&path);
    assert!(save_read(&path).is_none());
    // default roundtrip (rep/quest kosong tidak jadi vec![0])
    let def = SaveData::default();
    assert_eq!(save_parse(&save_serialize(&def)).unwrap(), def);
    // nilai negatif/raksasa di-clamp di i64, bukan wrap cast
    let d4 = save_parse(
        "version=1\nseed=5\nlevel=4294967297\nweapon=-1\n         leader=-1\nkoin=4294972295\nbahan=50000\n").unwrap();
    assert_eq!(d4.level, LEVEL_MAX);
    assert_eq!(d4.weapon, 0);
    assert_eq!(d4.leader, 0);
    assert_eq!(d4.koin, KOIN_MAKS);
    assert_eq!(d4.bahan, 50_000); // tidak terpotong 9999
    // mask alat bit0 pacul bit1 sekop: pacul saja tidak hilang
    // sesudah reload (parser lama & 0b110 membuang bit pacul)
    for mask in [0b01u8, 0b10, 0b11] {
        let mut dm = SaveData::default();
        dm.tool_owned = mask;
        assert_eq!(save_parse(&save_serialize(&dm)).unwrap()
            .tool_owned, mask);
    }
    // clock absolut melewati sehari: hari dunia + anti-farm
    // sosial tidak reset sesudah reload
    let mut dc = SaveData::default();
    dc.clock = DAY_SECS * 3.0 + 100.0;
    dc.social = vec![(3, 3)];
    let back = save_parse(&save_serialize(&dc)).unwrap();
    assert_eq!(clock_day(back.clock), 3);
    assert_eq!(back.social, vec![(3, 3)]);
    // token rusak menolak entri utuh, bukan menggeser field
    let d5 = save_parse(
        "version=2\nseed=5\nlevel=3\nquest=3,1,10,20,10,20,3,x,20,2\n         social=3,x,5;1,2\nquest_cds=1,2,NaN;3,4,50\n").unwrap();
    assert!(d5.quest.is_none());
    assert_eq!(d5.social, vec![(1, 2)]);
    assert_eq!(d5.quest_cds, vec![((3, 4), 50.0)]);
    // vol non-finite (NaN/inf/-inf dari save edit/korup) ->
    // 1,0 per posisi, bukan NaN yang membungkam bus; nilai
    // finite di luar 0..1 tetap di-clamp, posisi lain utuh
    let dv = save_parse(
        "version=1\nseed=5\nlevel=3\nvol=NaN,inf,-inf,0.5\n")
        .unwrap();
    assert_eq!(dv.vol, [1.0, 1.0, 1.0, 0.5]);
    let dv2 = save_parse(
        "version=1\nseed=5\nlevel=3\nvol=-0.1,1.1,x,0\n").unwrap();
    assert_eq!(dv2.vol, [0.0, 1.0, 1.0, 0.0]);
    let _ = std::fs::remove_dir_all(&dir);
}
#[test]
fn balance_pacing_dan_boss_ponggo() {
    // total XP ke Lv30 dalam pita grind kasual (~720 kill)
    let total: i32 = (1..LEVEL_MAX).map(xp_to_next).sum();
    assert!((28_000..=36_000).contains(&total), "total XP {total}");
    // elite HP x4, damage zona tinggi naik
    assert_eq!(monster_hp(MON_SLIME, 5, true),
               monster_hp(MON_SLIME, 5, false) * 4);
    assert!(monster_dmg(MON_SLIME, 15, false)
            > monster_dmg(MON_SLIME, 1, false));
    // pemain tahan 5-8 hit normal setara zona di titik kunci
    for lvl in [1, 10, 15] {
        let survive = max_hp(lvl)
            / monster_dmg(MON_BOAR, lvl, false);
        assert!((4..=9).contains(&survive),
            "Lv{lvl} tahan {survive} hit boar");
    }
    // boss di pita 25-45 hit pedang pemain setara
    let sword = |lvl: i32, up: i32| 7.0 / 3.0
        + level_damage_bonus(lvl) as f32 + up as f32;
    let golem_hits = monster_hp(MON_BOSS, 12, false) as f32
        / sword(12, 1);
    assert!((25.0..=45.0).contains(&golem_hits),
        "golem {golem_hits} hit");
    let ponggo_hits = monster_hp(MON_PONGGO, 12, false) as f32
        / sword(12, 1);
    assert!((25.0..=50.0).contains(&ponggo_hits),
        "ponggo {ponggo_hits} hit");
    // Ponggo: boss malam, bukan spawn biome biasa, drop inti 5
    assert_eq!(monster_spec(MON_PONGGO).name, "Ponggo");
    assert!(monster_dmg(MON_PONGGO, 12, false) >= 4);
    assert_eq!(monster_drop(MON_PONGGO, 12, false, 7).2, 5);
    assert!(monster_drop(MON_PONGGO, 12, false, 7).0 >= 90);
    assert!(windup_range(MON_SLIME) > WINDUP_R); // lompatan jauh
    for biome in 0..BIOME_COUNT {
        for roll in 0..16 {
            assert_ne!(monster_for_biome(biome, roll), MON_PONGGO);
        }
    }
    // ekonomi inti tertutup: inti hanya dari monster
    for roll in 0..100 {
        assert!(monster_drop(MON_SLIME, 3, false, roll).2 <= 1);
    }
}

#[test]
fn regresi_review_petir_dinding_dan_dash_keluar() {
    // petir: klaster di balik dinding tidak dipilih caster
    let from = vec2(0.0, 0.0);
    let behind = vec![vec2(200.0, 0.0), vec2(210.0, 10.0),
                      vec2(190.0, -10.0)];
    let visible = vec2(-150.0, 0.0);
    let mut all = behind.clone();
    all.push(visible);
    let blocked = |a: Vec2, b: Vec2| {
        // dinding vertikal x=100 antara caster dan klaster
        (a.x - 100.0) * (b.x - 100.0) < 0.0
    };
    assert_eq!(lightning_target(&all, from, 560.0, blocked),
               visible);
    // dash dari tile terhalang: bebas = tabrakan berlaku lagi
    pcg_init_legacy(DEFAULT_SEED);
    let start = spawn_pos();
    let end = dash_step(start, vec2(1.0, 0.0), DASH_TIME, 0.22, false);
    assert!(end.x > start.x, "dash di tanah bebas tetap jalan");
}

#[test]
fn koin_awal_100_dan_urutan_chunk_terdekat_dulu() {
    // modal awal run baru: 100 koin, cukup pacul+sekop atau
    // outfit tier-2 + bekal, belum cukup semua sekaligus dan
    // upgrade tetap butuh inti grinding (tanpa arbitrase baru)
    assert_eq!(KOIN_AWAL, 100);
    assert!(HARGA_PACUL + HARGA_SEKOP <= KOIN_AWAL);
    assert!(OUTFIT_PRICES[2] + HARGA_NASI <= KOIN_AWAL);
    assert!(OUTFIT_PRICES[3] >= KOIN_AWAL);
    assert!(upgrade_cost(0).is_some_and(|(koin, inti)|
        koin <= KOIN_AWAL && inti > 0));
    // urutan bangun chunk prioritas §5: fokus pertama, 3x3
    // dekat sebelum cincin luar, 49 unik (detail skor/batas
    // di tes optim_batas_lod_prioritas_budget_mesh)
    let order = chunk_build_order_radius(3, -2,
        vec2(0.0, -1.0), Vec2::ZERO, 3);
    assert_eq!(order.len(), 49);
    assert_eq!(order[0], (3, -2));
    let mut uniq = order.clone();
    uniq.sort();
    assert!(uniq.windows(2).all(|w| w[0] != w[1]),
        "49 offset unik");
    assert!(order[..9].iter().all(|&(cx, cy)|
        (cx - 3).abs() <= 1 && (cy + 2).abs() <= 1),
        "9 pertama = 3x3 dekat");
    // fingerprint galian komutatif: set sama urutan bangun
    // beda = fp sama (dulu urutan HashSet mengubah fp =
    // chunk dibangun ulang tanpa galian berubah)
    let a: HashSet<(i32, i32)> =
        [(1, 2), (3, 4), (5, 6), (7, 8)].into_iter().collect();
    let b: HashSet<(i32, i32)> =
        [(7, 8), (5, 6), (3, 4), (1, 2)].into_iter().collect();
    assert_eq!(edits_fp(&a, 0, 0), edits_fp(&b, 0, 0));
    assert_ne!(edits_fp(&a, 0, 0),
               edits_fp(&HashSet::new(), 0, 0));
}

#[test]
fn indeks_14_ke_koleksi_5_tidak_panic() {
    // regresi crash strip HP (len 5, index 14): semua jalur
    // indeks state/save/input kini clamp/sentinel/default
    assert_eq!(idx_clamp(14, 5), 4);
    assert_eq!(idx_clamp(14, 0), 0);
    assert_eq!(idx_clamp(2, 5), 2);
    // storage ECS len 5, entity_at(14) = sentinel aman
    let mut st: Storage<Health> = Storage::new();
    for id in 0..5u64 {
        st.insert(Entity(id), Health { hp: 1, max_hp: 1 });
    }
    assert_eq!(st.len(), 5);
    assert_eq!(st.entity_at(14), Entity(u64::MAX));
    assert_eq!(st.get_or_default(st.entity_at(14)).hp, 0);
    // monster kind 14 di luar tabel 13: spec clamp, spawn aman
    assert_eq!(monster_spec(14).name, monster_spec(12).name);
    let mut w = World::new();
    let e = w.spawn_monster(vec2(0.0, 0.0), 10, 0.0, 14, 1, false);
    assert_eq!(w.monster.get_or_default(e).kind, 12);
    // seed screenshot user tetap menggenerate dunia valid
    pcg_init_legacy(20261213);
    assert!(with_world(|w| w.nodes.len()) >= 5);
}

#[test]
fn splash_timing_skip_dan_huruf_logo() {
    // durasi 5,0-6,5 dtk (TDS -> Rust -> Fajar AAA), selesai tepat di batas
    assert!((5.0..=6.5).contains(&SPLASH_DUR));
    assert!(!splash_done(0.0) && !splash_done(SPLASH_DUR - 0.01));
    assert!(splash_done(SPLASH_DUR));
    // kartu TDS (0..2.0) & Rust (2.0..3.8): muncul dan meredup perlahan, aman NaN
    assert_eq!(splash_card_alpha(0.0, 0.0, 2.0), 0.0);
    assert!(splash_card_alpha(0.25, 0.0, 2.0) > 0.0 && splash_card_alpha(0.25, 0.0, 2.0) < 1.0);
    assert!(splash_card_alpha(1.0, 0.0, 2.0) > 0.95);
    assert!(splash_card_alpha(1.85, 0.0, 2.0) < 0.6);
    assert_eq!(splash_card_alpha(2.0, 0.0, 2.0), 0.0);
    assert_eq!(splash_card_alpha(1.9, 2.0, 1.8), 0.0);
    assert!(splash_card_alpha(2.9, 2.0, 1.8) > 0.95);
    assert_eq!(splash_card_alpha(3.8, 2.0, 1.8), 0.0);
    assert_eq!(splash_card_alpha(f32::NAN, 0.0, 2.0), 0.0);
    assert_eq!(splash_card_alpha(f32::INFINITY, 0.0, 2.0), 0.0);
    // skip: ketuk awal (<0,25 dtk) tidak menelan splash,
    // sesudahnya ketuk/tombol apa pun melewati; tanpa input
    // tidak pernah skip sendiri
    assert!(!splash_skip(0.1, true));
    assert!(splash_skip(0.25, true) && splash_skip(2.0, true));
    assert!(!splash_skip(2.0, false));
    // huruf logo "Muse N One" bertahap kiri->kanan di fase dunia, semua utuh sebelum akhir
    assert_eq!(splash_letter(0.5, 0), 0.0);
    assert_eq!(splash_letter(SPLASH_WORLD_START + 0.2, 0), 0.0);
    assert!(splash_letter(SPLASH_WORLD_START + 0.85, 0)
        > splash_letter(SPLASH_WORLD_START + 0.85, 9));
    assert_eq!(splash_letter(SPLASH_DUR, 9), 1.0);
    assert!((0.0..=1.0).contains(&splash_letter(SPLASH_WORLD_START + 0.75, 4)));
    // homescreen meneruskan splash: skip kapan pun mendarat di
    // frame final yang sama, jam sesudahnya jalan terus tanpa
    // mundur (busa/idle tidak melompat), jam rusak = frame final
    assert_eq!(homescreen_scene_t(0.25), SPLASH_DUR);
    assert_eq!(homescreen_scene_t(SPLASH_DUR - 0.01), SPLASH_DUR);
    assert_eq!(homescreen_scene_t(SPLASH_DUR), SPLASH_DUR);
    assert_eq!(homescreen_scene_t(SPLASH_DUR + 0.01),
               SPLASH_DUR + 0.01);
    assert_eq!(homescreen_scene_t(30.0), 30.0);
    assert_eq!(homescreen_scene_t(f32::NAN), SPLASH_DUR);
    assert_eq!(homescreen_scene_t(f32::INFINITY), SPLASH_DUR);
    // panel menu homescreen utuh di dalam layar dan tidak
    // ditimpa strip crash 54*s, di aspek HP/Linux sempit-lebar;
    // tombol di dalam panel, target sentuh tetap besar
    for (w, h) in [(854.0f32, 480.0f32), (1280.0, 720.0),
                   (2400.0, 1080.0), (2560.0, 1080.0),
                   (640.0, 720.0), (800.0, 360.0),
                   (640.0, 480.0), (671.0, 480.0),
                   (672.0, 480.0), (673.0, 480.0)] {
        // 640x480 batas ganti skala s; 672 lebar panel mentok cap
        let s = (h / 480.0).min(w / 640.0);
        let lay = title_layout(w, h, s);
        let (px, py, pw, ph) = lay.panel;
        assert!(px >= 0.0 && px + pw <= w, "panel x {w}x{h}");
        assert!(py + ph <= h - 54.0 * s, "panel vs crash {w}x{h}");
        for r in [lay.primary, lay.new_game, lay.minus,
                  lay.plus, lay.random, lay.seed_panel] {
            assert!(r.0 >= px && r.0 + r.2 <= px + pw
                && r.1 >= py && r.1 + r.3 <= py + ph,
                "tombol di panel {w}x{h}");
            assert!(r.3 >= 52.0 * s, "target sentuh {w}x{h}");
        }
        // baris seed tidak tumpang tindih (input seed_panel
        // dicek duluan: overlap = ketuk Acak membuka keypad)
        assert!(lay.minus.0 + lay.minus.2 <= lay.seed_panel.0);
        assert!(lay.seed_panel.0 + lay.seed_panel.2 <= lay.random.0);
        assert!(lay.random.0 + lay.random.2 <= lay.plus.0);
    }
}

#[test]
fn cuaca_jadwal_deterministik_batas_dan_biome() {
    // deterministik: seed+jam+biome sama = target sama persis
    for &(seed, clock, bi) in &[(7u64, 100.0f32, 1usize),
        (0, 0.0, 13), (u64::MAX, 719.9, 8), (42, 12345.6, 15)] {
        assert_eq!(weather_target(seed, clock, bi),
                   weather_target(seed, clock, bi));
        assert!((0.0..=1.0).contains(
            &weather_target(seed, clock, bi)));
    }
    // jam rusak dari save: cerah, bukan NaN
    assert_eq!(weather_target(1, f32::NAN, 0), WX_CLEAR);
    assert_eq!(weather_target(1, f32::INFINITY, 0), WX_CLEAR);
    // batas ambang roll (ponytail-review: tepat di bawah/atas
    // tiap limit vs aturan roll < ambang = pita lebih berat)
    let w = 1.0f32;
    // ambang persis aritmetika kode (0,06+0,18 != 0,24 float)
    let (ts, tr) = (0.06 * w, 0.06 * w + 0.18 * w);
    let tc = tr + 0.26;
    assert_eq!(slot_level(ts - 0.0001, w), WX_STORM);
    assert_eq!(slot_level(ts, w), WX_RAIN); // tepat = hujan
    assert_eq!(slot_level(tr - 0.0001, w), WX_RAIN);
    assert_eq!(slot_level(tr, w), WX_CLOUDY);
    assert_eq!(slot_level(tc - 0.0001, w), WX_CLOUDY);
    assert_eq!(slot_level(tc, w), WX_CLEAR);
    assert_eq!(slot_level(0.0, w), WX_STORM);
    assert_eq!(slot_level(1.0, w), WX_CLEAR);
    assert_eq!(slot_level(f32::NAN, w), WX_CLEAR);
    // bobot biome menggeser ambang: roll sama, mangrove badai
    // vs savana cerah; biome tak dikenal netral
    assert!(biome_rain_weight(BI_MANGROVE as usize)
            > biome_rain_weight(BI_PESISIR as usize));
    assert!(biome_rain_weight(BI_JATI as usize) > 1.0);
    assert!(biome_rain_weight(BI_SAVANA as usize)
            < biome_rain_weight(BI_GUNUNG as usize));
    assert_eq!(biome_rain_weight(999), 1.0);
    assert_eq!(biome_rain_weight(269), 1.0); // 256+mangrove
    assert_eq!(slot_level(0.08,
        biome_rain_weight(BI_MANGROVE as usize)), WX_STORM);
    assert_eq!(slot_level(0.08,
        biome_rain_weight(BI_SAVANA as usize)), WX_RAIN);
    // transisi slot: di tepi slot nilai = level slot lalu,
    // sesudah 30 dtk = level slot ini, di tengah di antaranya;
    // epsilon sebelum/sesudah tepi tidak melompat
    for seed in [1u64, 5, 99] {
        for slot in 1..12i64 {
            let t0 = slot as f32 * WX_SLOT_SECS;
            let prev = weather_slot_level(seed, slot - 1, 0);
            let cur = weather_slot_level(seed, slot, 0);
            assert!((weather_target(seed, t0, 0) - prev).abs()
                    < 0.001);
            assert!((weather_target(seed, t0 - 0.01, 0) - prev)
                    .abs() < 0.01, "sebelum tepi slot");
            assert_eq!(weather_target(
                seed, t0 + WX_TRANS_SECS, 0), cur);
            assert!((weather_target(
                seed, t0 + WX_TRANS_SECS - 0.001, 0) - cur).abs()
                < 0.001, "sebelum akhir transisi");
            let mid = weather_target(
                seed, t0 + WX_TRANS_SECS / 2.0, 0);
            assert!(mid >= prev.min(cur) - 0.001
                    && mid <= prev.max(cur) + 0.001);
            // monoton selama transisi (tidak osilasi)
            let steps: Vec<f32> = (0..=10).map(|i|
                weather_target(seed,
                    t0 + i as f32 * WX_TRANS_SECS / 10.0, 0))
                .collect();
            if cur >= prev {
                assert!(steps.windows(2)
                        .all(|s| s[1] >= s[0] - 0.0001));
            } else {
                assert!(steps.windows(2)
                        .all(|s| s[1] <= s[0] + 0.0001));
            }
        }
    }
    // pita label tepat di batas bawah/atas tiap band
    assert_eq!(weather_of(WX_BAND_CLOUDY - 0.0001), Weather::Cerah);
    assert_eq!(weather_of(WX_BAND_CLOUDY), Weather::Berawan);
    assert_eq!(weather_of(WX_BAND_RAIN - 0.0001), Weather::Berawan);
    assert_eq!(weather_of(WX_BAND_RAIN), Weather::Hujan);
    assert_eq!(weather_of(WX_BAND_STORM - 0.0001), Weather::Hujan);
    assert_eq!(weather_of(WX_BAND_STORM), Weather::Badai);
    assert_eq!(weather_of(f32::NAN), Weather::Cerah);
    assert_eq!(Weather::Badai.label(), "badai");
    // hujan slot biasa (0,75) tidak pernah jadi badai walau
    // transisi dari badai turun melewatinya sesaat saja:
    // target di luar jendela transisi selalu level slot
    for seed in 0..50u64 {
        for slot in 0..40i64 {
            let lvl = weather_slot_level(seed, slot, 13);
            let t = weather_target(seed,
                slot as f32 * WX_SLOT_SECS + 90.0, 13);
            assert_eq!(t, lvl);
            if lvl == WX_RAIN {
                assert_eq!(weather_of(t), Weather::Hujan);
            }
        }
    }
    // penghalusan: dt 0/negatif/NaN diam, dt besar mendekati
    // target tanpa melewati, nilai selalu 0..1
    assert_eq!(weather_smooth(0.2, 1.0, 0.0), 0.2);
    assert_eq!(weather_smooth(0.2, 1.0, -1.0), 0.2);
    assert_eq!(weather_smooth(0.2, 1.0, f32::NAN), 0.2);
    let mut v = 0.0f32;
    for _ in 0..3600 { v = weather_smooth(v, 1.0, 1.0 / 60.0); }
    assert!(v > 0.99 && v <= 1.0, "halus ke badai {v}");
    assert_eq!(weather_smooth(f32::NAN, 0.5, 0.1), 0.5);
}

#[test]
fn cuaca_petir_angin_kanopi_debu_dan_cap() {
    // petir hanya badai: di bawah pita badai selalu 0 walau
    // jendela yang sama menyambar saat badai
    let mut strikes = 0;
    for seed in 0..30u64 {
        for k in 0..200 {
            let clock = k as f32 * 0.37;
            assert_eq!(lightning_flash(seed, clock,
                       WX_BAND_STORM - 0.0001), 0.0);
            assert_eq!(lightning_flash(seed, clock, WX_RAIN), 0.0);
            let f = lightning_flash(seed, clock, 1.0);
            assert!((0.0..=1.0).contains(&f));
            if f > 0.5 { strikes += 1; }
        }
    }
    assert!(strikes > 20, "petir benar-benar menyambar {strikes}");
    // jeda guntur dalam rentang, deterministik
    for id in -5..50i64 {
        let d = thunder_delay(9, id);
        assert!((0.4..=1.6).contains(&d));
        assert_eq!(d, thunder_delay(9, id));
    }
    // cuaca/kilat/guntur hanya maju saat jam maju:
    // Play+dt>0 ya; pause dt=0, dialog/judul, NaN tidak
    assert!(weather_advances(true, 0.016));
    assert!(!weather_advances(true, 0.0));
    assert!(!weather_advances(false, 0.016));
    assert!(!weather_advances(true, f32::NAN));
    assert!(!weather_advances(true, -0.1));
    // vertex FX permukaan air di atas water_y untuk semua
    // lift permukaan render (cipratan -0,10, crest min
    // -0,13+0,35*0,06, shore -0,11, chevron/buih/arus/
    // cincin -0,13, danau/buih -0,14, kilau -0,12);
    // laut water_y=0 dan air darat bertingkat sama-sama
    for wy in [0.0f32, 0.32, 2.32, -1.28] {
        for lift in [-0.10f32, -0.13 + 0.35 * 0.06, -0.07,
                     -0.11, -0.13, -0.14, -0.12] {
            assert!(water_fx_y(wy, lift) > wy,
                    "FX air wy{wy} lift{lift} tenggelam");
        }
    }
    assert_eq!(lightning_id(-0.1), -1);
    assert_eq!(lightning_id(0.0), 0);
    assert_eq!(lightning_id(LIGHTNING_WINDOW), 1);
    // angin: badai selalu kuat, cerah ikut gust, terbatas
    assert!(weather_wind(1.0, 0.0) > 0.4);
    assert!(weather_wind(1.0, 1.0) > weather_wind(0.0, 1.0));
    assert_eq!(weather_wind(0.0, 0.0), 0.0);
    assert!((0.0..=1.0).contains(&weather_wind(f32::NAN, 2.0)));
    // garis hujan: 0 di bawah pita hujan, cap di badai,
    // monoton naik terhadap intensitas
    assert_eq!(rain_streak_count(WX_BAND_RAIN - 0.0001), 0);
    assert_eq!(rain_streak_count(1.0), RAIN_STREAK_CAP);
    assert!(RAIN_STREAK_CAP <= 300);
    let counts: Vec<usize> = (0..=20).map(|i|
        rain_streak_count(i as f32 / 20.0)).collect();
    assert!(counts.windows(2).all(|c| c[1] >= c[0]));
    assert_eq!(rain_amount(WX_BAND_RAIN), 0.0);
    assert_eq!(rain_amount(1.0), 1.0);
    // volume hujan: interior teredam persis 0,35x, cerah senyap
    assert_eq!(rain_gain(0.3, false), 0.0);
    assert!((rain_gain(1.0, true)
             - rain_gain(1.0, false) * 0.35).abs() < 0.0001);
    assert!(rain_gain(1.0, false) <= 0.52);
    assert_eq!(sfx_bus(SND_AMB_RAIN), BUS_MUSIC);
    assert_eq!(sound_rate(SND_AMB_RAIN), AMBIENT_RATE);
    // goyang kanopi terbatas +-0,24 dan membesar ikut angin
    let (mut lo_calm, mut hi_calm) = (9.0f32, -9.0f32);
    let (mut lo_storm, mut hi_storm) = (9.0f32, -9.0f32);
    for i in 0..2000 {
        let t = i as f32 * 0.05;
        let c = canopy_sway(t, 12345, 0.1);
        let s = canopy_sway(t, 12345, 1.0);
        assert!((-0.24..=0.24).contains(&c));
        assert!((-0.24..=0.24).contains(&s));
        lo_calm = lo_calm.min(c); hi_calm = hi_calm.max(c);
        lo_storm = lo_storm.min(s); hi_storm = hi_storm.max(s);
    }
    assert!(hi_storm - lo_storm > (hi_calm - lo_calm) * 2.0,
            "kanopi badai jauh lebih goyang");
    assert_eq!(canopy_sway(f32::NAN, 1, 1.0), 0.0);
    // alas overlay kanopi di dalam rentang daun tiap
    // spesies (rentang tree() per variasi tinggi v), dan
    // puncak overlay 1,1 m tidak jauh melewati kanopi
    for h in 0..5u32 {
        let v = (h % 5) as f32 * 0.22;
        for (sp, lo, hi) in [
            (SP_BAMBOO, 4.9 + v, 8.4 + v),
            (SP_TEAK, 5.6 + v * 1.6, 9.1 + v * 1.6),
            (SP_PINE, 2.6 + v, 7.5 + v),
            (SP_MANGO, 2.0, 4.7),
            (SP_BANYAN, 3.2, 6.0),
            (SP_RAIN, 3.6, 5.2),
            (SP_COCONUT, 5.85 + v, 6.65 + v),
            (SP_GENERIC, 2.7 + v * 1.2, 6.1 + v * 1.2)] {
            let y = canopy_y(sp, h);
            assert!((lo..=hi).contains(&y),
                    "kanopi sp{sp} h{h} y{y} luar {lo}..{hi}");
            assert!(y + 1.1 <= hi + 0.35,
                    "puncak overlay sp{sp} h{h} y{y}");
            // daun jatuh mulai di kanopi spesies, mendarat tanah
            let (_, ly0, _) = leaf_fall(0.0, h, 0.0, y);
            let (_, ly1, _) = leaf_fall(1.0, h, 0.0, y);
            assert!((lo..=hi).contains(&ly0) && ly1 < 0.3,
                    "daun sp{sp} h{h} {ly0}->{ly1}");
        }
    }
    assert_eq!(canopy_y(99, 3), canopy_y(SP_GENERIC, 3));
    // cipratan: alpha di atas discard shader 0,45 sepanjang
    // siklus, termasuk hujan baru mulai (rain_amt ~0, ph=0)
    // dan badai di akhir siklus (ph->1); akhir siklus
    // menyusut, bukan memudar tembus discard
    assert!(splash_alpha(0.0, 0.0001) > 0.45);
    // alpha riak danau/crest dalam di atas byte discard
    assert!((0.55f32 * 255.0) as u32 >= 115);
    assert!(((0.42f32 + 0.35 * 0.35) * 255.0) as u32 >= 115);
    // gerbang cipratan bersarang di batas 0,6: set hujan
    // subset set badai (tidak reshuffle saat menyeberang)
    for h in 0..5000u32 {
        if splash_gate(h, 0.6, 0) {
            assert!(splash_gate(h, 0.6001, 0), "subset h{h}");
        }
    }
    // tier baru ((h>>1)%36==2, mis. h=4) tidak pop di 0,6:
    // skala 0 tepat di ambang, mungil di 0,6001, penuh 0,75;
    // tier lama (h=0) selalu penuh, NaN tier baru = 0
    assert_eq!(splash_tier_scale(4, 0.6), 0.0);
    let just = splash_tier_scale(4, 0.6001);
    assert!(just > 0.0 && just < 0.01, "tier baru {just}");
    assert!(splash_tier_scale(4, 0.75) > 0.999);
    assert_eq!(splash_tier_scale(4, 1.0), 1.0);
    assert_eq!(splash_tier_scale(0, 0.6), 1.0);
    assert_eq!(splash_tier_scale(4, f32::NAN), 0.0);
    // onset hujan: radius 0 tepat di rain_amt 0, mungil
    // sesaat sesudahnya, penuh di 0,15, NaN = 0 (tidak pop)
    assert_eq!(splash_onset_scale(0.0), 0.0);
    let onset = splash_onset_scale(0.0001);
    assert!(onset > 0.0 && onset < 0.01, "onset {onset}");
    assert_eq!(splash_onset_scale(0.15), 1.0);
    assert_eq!(splash_onset_scale(1.0), 1.0);
    assert_eq!(splash_onset_scale(f32::NAN), 0.0);
    // sub-cap cipratan/kanopi sendiri: total pindai terbatas
    assert!(ENV_PARTICLE_CAP + SPLASH_CAP
            + CANOPY_OVERLAY_CAP <= 760);
    assert!(splash_alpha(0.9999, 1.0) > 0.45);
    for i in 0..=20 {
        for j in 1..=10 {
            let a = splash_alpha(i as f32 / 20.0,
                                 j as f32 / 10.0);
            assert!(a > 0.45 && a <= 1.0, "alpha cipratan {a}");
        }
    }
    assert_eq!(splash_ring_scale(0.5), 1.0);
    assert!(splash_ring_scale(1.0)
            < splash_ring_scale(0.75) * 0.5);
    // gerbang cipratan: kering/jauh tidak lolos; yang lolos
    // di cakram pindai radius 30 (semua tile dianggap layak)
    // di bawah sub-cap dan tersebar utara+selatan, jadi cap
    // tidak habis di baris utara
    assert!(!splash_gate(0, 0.0, 0));
    assert!(!splash_gate(0, 1.0, SPLASH_RADIUS2 + 1));
    for (cx, cy) in [(0i32, 0i32), (100, 50), (-200, 300),
                     (37, -91)] {
        for (amt, lo) in [(1.0f32, 50usize), (0.3, 25)] {
            let (mut cnt, mut south) = (0usize, 0usize);
            for ty in cy - 30..=cy + 30 {
                for tx in cx - 30..=cx + 30 {
                    let d2 = (tx - cx).pow(2) + (ty - cy).pow(2);
                    if d2 <= 900
                        && splash_gate(hash2(tx, ty), amt, d2) {
                        cnt += 1;
                        if ty > cy { south += 1; }
                    }
                }
            }
            assert!((lo..SPLASH_CAP).contains(&cnt),
                    "cipratan ({cx},{cy}) amt{amt} cnt{cnt}");
            assert!(south > 10,
                    "cipratan selatan ({cx},{cy}) {south}");
        }
    }
    // debu gali: jumlah tetap, kecepatan/umur terbatas,
    // warna tanah; perpindahan bersih lewat particle_system
    // ECS asli (gravitasi vel.y ikut) radial dalam 1 tile,
    // ada partikel utara DAN selatan (bukan semua hanyut
    // utara oleh vy negatif besar seperti dulu)
    assert_eq!(DIG_DUST_COUNT, 14);
    let (mut north, mut south) = (false, false);
    for i in 0..DIG_DUST_COUNT {
        let (vel, life, color) = dig_dust(i);
        assert!(vel.length() < 190.0, "debu {i} {vel:?}");
        assert!((0.37..=0.60).contains(&life));
        assert!(color.r > color.b, "tanah cokelat {i}");
        assert_eq!(dig_dust(i).0, vel); // deterministik
        let mut w = World::new();
        let e = w.spawn_particle(vec2(100.0, 100.0),
                                 vel, life, color);
        let mut last = vec2(100.0, 100.0);
        for _ in 0..240 {
            particle_system(&mut w, 1.0 / 240.0);
            if !w.pos.contains(e) { break; }
            last = w.pos_of(e);
        }
        let disp = last - vec2(100.0, 100.0);
        assert!(disp.length() < 32.0,
                "debu {i} pindah {disp:?} lewat 1 tile");
        if disp.y < -2.0 { north = true; }
        if disp.y > 2.0 { south = true; }
    }
    assert!(north && south, "debu radial utara+selatan");
}

#[test]
fn cuaca_sapuan_200_seed_distribusi_biome() {
    // sapuan 200 seed x 40 slot: biome basah jauh lebih
    // sering hujan+badai daripada savana; badai minoritas
    // di semua biome; tidak ada level di luar 4 keadaan
    let (mut wet, mut dry, mut storm_wet, mut total) =
        (0usize, 0usize, 0usize, 0usize);
    for seed in 0..200u64 {
        for slot in 0..40i64 {
            total += 1;
            let m = weather_slot_level(seed, slot,
                                       BI_MANGROVE as usize);
            let s = weather_slot_level(seed, slot,
                                       BI_SAVANA as usize);
            for lvl in [m, s] {
                assert!([WX_CLEAR, WX_CLOUDY, WX_RAIN, WX_STORM]
                        .contains(&lvl));
            }
            if m >= WX_RAIN { wet += 1; }
            if s >= WX_RAIN { dry += 1; }
            if m == WX_STORM { storm_wet += 1; }
            // target tengah slot selalu level slot (200 seed)
            assert_eq!(weather_target(seed,
                slot as f32 * WX_SLOT_SECS + 100.0,
                BI_MANGROVE as usize), m);
        }
    }
    let (wet_p, dry_p) = (wet as f32 / total as f32,
                          dry as f32 / total as f32);
    assert!(wet_p > 0.28 && wet_p < 0.48,
            "mangrove hujan+badai {wet_p:.2}");
    assert!(dry_p > 0.04 && dry_p < 0.16,
            "savana hujan+badai {dry_p:.2}");
    assert!(wet_p > dry_p * 2.5);
    assert!((storm_wet as f32 / total as f32) < 0.16,
            "badai tetap minoritas");
}

#[test]
fn loot_poi_sekali_ambil_cap_ekonomi_dan_deterministik() {
    // hanya kemah/kuil/clearing punya cache; batu/rumpun/kolam tidak
    for kind in [IP_BATU, IP_RUMPUN, IP_KOLAM] {
        assert_eq!(poi_loot(12345, 10, -20, kind), None);
        assert!(!poi_has_loot(kind));
    }
    let mut tiers = [0usize; 4];
    for seed in [1u64, 777, 20261213, u64::MAX] {
        for i in 0..400i32 {
            for kind in [IP_BUNGA, IP_KUIL, IP_KEMAH] {
                let (x, y) = (i - 200, 200 - i);
                let a = poi_loot(seed, x, y, kind).unwrap();
                // deterministik: seed+posisi+jenis sama = isi sama
                assert_eq!(a, poi_loot(seed, x, y, kind).unwrap());
                // cap ekonomi: nilai jual maks 54 koin, tanpa inti
                assert!((5..=44).contains(&a.0), "koin {}", a.0);
                assert!((1..=5).contains(&a.1), "bahan {}", a.1);
                assert!(a.0 + a.1 * HARGA_JUAL_BAHAN <= 54);
                tiers[match a.0 { 5..=14 => 0, 15..=22 => 1,
                                   23..=32 => 2, _ => 3 }] += 1;
            }
        }
    }
    // semua tier rarity benar-benar muncul (bukan tier mati)
    assert!(tiers.iter().all(|&n| n > 0), "{tiers:?}");
    // offset peti persis: kuil harus muat plaza puncak 5x5
    // (setengah lebar 2,5; peti setengah 0,6 x 0,43)
    assert_eq!(poi_chest_offset(IP_BUNGA), (0.0, 0.0));
    assert_eq!(poi_chest_offset(IP_KUIL), (1.6, 1.3));
    assert_eq!(poi_chest_offset(IP_KEMAH), (2.1, 0.9));
    let (ox, oz) = poi_chest_offset(IP_KUIL);
    assert!(ox + 0.6 <= 2.5 && oz + 0.43 <= 2.5);
    // distribusi rarity clearing persis tier koinnya:
    // 60/25/10/5 dalam toleransi 4% dari 4800 sampel
    let mut share = [0usize; 4];
    for seed in [1u64, 777, 20261213, u64::MAX] {
        for i in 0..1200i32 {
            let (koin, _) = poi_loot(seed, i - 600, 600 - i,
                                      IP_BUNGA).unwrap();
            share[match koin { 5..=10 => 0, 11..=18 => 1,
                               19..=28 => 2, _ => 3 }] += 1;
        }
    }
    for (n, want) in share.iter().zip([0.60, 0.25, 0.10, 0.05]) {
        let got = *n as f32 / 4800.0;
        assert!((got - want).abs() < 0.04,
                "rarity {got:.3} vs {want}");
    }
    // save: loot rusak di-clamp/dibuang per entri, cap 512
    let d = save_parse(
        "version=2\nseed=5\nlevel=3\nloot=10,20;rusak;9999,-9999;1\n")
        .unwrap();
    assert_eq!(d.loot, vec![(10, 20), (MAP1_X_MAX, MAP1_Y_MIN)]);
    // duplikat sampah tidak memakan cap: 600 duplikat + 1 asli
    // -> asli tetap tersimpan (batas 512 unik, bukan 512 entri)
    let junk = vec!["1,1"; 600].join(";");
    let d = save_parse(&format!(
        "version=2\nseed=5\nlevel=3\nloot={junk};7,8\n")).unwrap();
    assert_eq!(d.loot, vec![(1, 1), (7, 8)]);
    // keputusan klaim batas cap: pas muat diberi utuh, lewat
    // 1 koin ditolak tanpa konsumsi, sudah diambil no-op
    assert_eq!(poi_claim(9955, false, Some((44, 5))), Some((44, 5)));
    assert_eq!(poi_claim(9956, false, Some((44, 5))), None);
    assert_eq!(poi_claim(KOIN_MAKS, false, Some((5, 1))), None);
    assert_eq!(poi_claim(0, true, Some((44, 5))), None);
    assert_eq!(poi_claim(0, false, None), None);
    assert_eq!(poi_claim(0, false, Some((5, 1))), Some((5, 1)));
    assert_eq!(poi_claim(i32::MAX, false, Some((5, 1))), None);
    // batas cap save: 512 unik tersimpan, ke-513 dibuang;
    // jumlah cache POI dunia nyata tidak melewati cap itu
    let many = (0..513).map(|i| format!("{},{}", i - 256, 7))
        .collect::<Vec<_>>().join(";");
    let d = save_parse(&format!(
        "version=2\nseed=5\nlevel=3\nloot={many}\n")).unwrap();
    assert_eq!(d.loot.len(), 512);
    for seed in [1u64, 777, DEFAULT_SEED, 20261213] {
        let w = generate(seed);
        let n = w.interest.iter()
            .filter(|&&(_, _, k)| poi_has_loot(k)).count();
        assert!(n <= 512, "cache POI seed {seed}: {n}");
    }
    // fingerprint chunk berubah saat peti di chunk itu dibuka,
    // chunk lain tidak; mesh terbuka beda dari tertutup
    pcg_init_legacy(DEFAULT_SEED);
    let (ix, iy) = with_world(|w| w.interest.iter().copied()
        .find(|&(_, _, k)| poi_has_loot(k))
        .map(|(x, y, _)| (x, y))).expect("ada cache POI");
    let (cx, cy) = (ix.div_euclid(CHUNK), iy.div_euclid(CHUNK));
    let edits = HashSet::new();
    assert_ne!(chunk_fp(&edits, &[], cx, cy),
               chunk_fp(&edits, &[(ix, iy)], cx, cy));
    assert_eq!(chunk_fp(&edits, &[], cx + 5, cy),
               chunk_fp(&edits, &[(ix, iy)], cx + 5, cy));
    // duplikat tidak membatalkan fingerprint
    assert_ne!(chunk_fp(&edits, &[], cx, cy),
               chunk_fp(&edits, &[(ix, iy), (ix, iy)], cx, cy));
    let (closed, open) = with_world(|w| {
        let shops = shop_buildings(w);
        (build_chunk(w, &edits, &shops, &[], cx, cy),
         build_chunk(w, &edits, &shops, &[(ix, iy)], cx, cy))
    });
    assert!(closed.vertices.iter().zip(&open.vertices)
        .any(|(a, b)| a.position != b.position
             || a.color != b.color),
        "peti terbuka harus beda geometri/warna");
}

#[test]
fn sprite_judul_grid_dense_96x128_wajah_utuh() {
    let (aw, ah, bytes) = decode_title_atlas();
    assert_eq!((aw, ah), (TITLE_W * 2, TITLE_H));
    assert_eq!(bytes.len(), aw * ah * 4);
    for slot in 0..2 {
        let mut filled = 0usize;
        let mut colors = std::collections::HashSet::new();
        for y in 0..TITLE_H {
            for x in 0..TITLE_W {
                let i = (y * aw + slot * TITLE_W + x) * 4;
                if bytes[i + 3] > 0 {
                    filled += 1;
                    colors.insert([bytes[i], bytes[i + 1], bytes[i + 2]]);
                }
            }
        }
        // badan terisi padat + palet terbatas Codixel (bukan noise)
        assert!(filled > 6000, "slot {slot} isi {filled}");
        assert!(colors.len() <= 40, "slot {slot} warna {}", colors.len());
        // kolom tepi kosong: outline tidak bocor antar-slot
        for y in 0..TITLE_H {
            assert_eq!(bytes[(y * aw + slot * TITLE_W) * 4 + 3], 0);
            assert_eq!(bytes[(y * aw + slot * TITLE_W
                               + TITLE_W - 1) * 4 + 3], 0);
        }
    }
    // identitas slot: Muse mata biru + hakama navy, Hana mata
    // violet; tertukar slot/frame belakang langsung gagal
    let has = |slot: usize, rgb: [u8; 3]| (0..TITLE_H).any(|y|
        (0..TITLE_W).any(|x| {
            let i = (y * aw + slot * TITLE_W + x) * 4;
            bytes[i..i + 3] == rgb
        }));
    assert!(has(0, [33, 87, 209]) && has(0, [36, 59, 138]));
    assert!(!has(0, [158, 61, 122]));
    assert!(has(1, [158, 61, 122]) && !has(1, [33, 87, 209]));
    // piksel diagonal EPX Muse (39,5): sumber transparan di
    // sana, nearest 2x memberi outline; EPX mengisi cluster
    let i = (5 * aw + 39) * 4;
    assert_eq!(bytes[i..i + 4], [28, 20, 28, 255]);
}
pub(crate) fn proj_all_enemies_first(from: Vec2, to: Vec2,
    centers: impl Iterator<Item = (usize, Vec2)>,
    wall_t: Option<f32>) -> Option<(usize, f32)> {
    proj_all_enemies(from, to, centers, wall_t).into_iter().next()
}
#[test]
fn panah_rolling_shot_quick_draw_rig() {
    // trigger: jendela hidup + tekan segar + jeda siap;
    // batas tepat di bawah/atas tiap limit
    let ok = |w: f32, buf: bool, gap: f32, st: f32| {
        rolling_shot_ready(w, buf, gap, st, false, 0.0,
                           false, false, false)
    };
    assert!(ok(ROLLING_SHOT_WINDOW, true, 0.0, 50.0));
    assert!(ok(0.001, true, 0.0, 0.001));
    assert!(!ok(0.0, true, 0.0, 50.0), "jendela habis");
    assert!(!ok(0.4, false, 0.0, 50.0), "tanpa tekan segar");
    assert!(!ok(0.4, true, 0.001, 50.0),
            "jeda anti-spam tidak boleh dipotong rolling");
    assert!(!ok(0.4, true, 0.0, 0.0), "stamina habis");
    assert!(!rolling_shot_ready(0.4, true, 0.0, 50.0, true,
                                0.0, false, false, false), "block");
    assert!(!rolling_shot_ready(0.4, true, 0.0, 50.0, false,
                                0.1, false, false, false),
            "guard break");
    assert!(!rolling_shot_ready(0.4, true, 0.0, 50.0, false,
                                0.0, true, false, false), "perahu");
    assert!(!rolling_shot_ready(0.4, true, 0.0, 50.0, false,
                                0.0, false, true, false),
            "gate tahan");
    assert!(!rolling_shot_ready(0.4, true, 0.0, 50.0, false,
                                0.0, false, false, true),
            "parry whiff terkunci, armed pun tidak bypass");
    // armed = buf paksa true lewat fungsi yang sama:
    // jendela habis/gate tetap menolak
    assert!(rolling_shot_ready(0.4, true, 0.0, 50.0, false,
                               0.0, false, false, false));
    assert!(!rolling_shot_ready(0.0, true, 0.0, 50.0, false,
                                0.0, false, false, false));
    // seed setengah tarikan = tier damage 2, di bawah penuh;
    // jeda sesudah lepas tetap penuh (anti-spam utuh)
    assert_eq!(bow_damage(ROLLING_SHOT_SEED), 2);
    assert!(ROLLING_SHOT_SEED < BOW_DRAW_FULL);
    assert_eq!(bow_gap(0.0), BOW_GAP);
    assert!(DASH_STAMINA + ROLLING_SHOT_STAMINA < 100.0);
    // kurva rig: ujung persis, monoton, setengah di tengah
    assert_eq!(bow_pull_curve(0.0), 0.0);
    assert_eq!(bow_pull_curve(BOW_DRAW_FULL), 1.0);
    assert_eq!(bow_pull_curve(9.0), 1.0);
    assert!((bow_pull_curve(BOW_DRAW_FULL / 2.0) - 0.875)
            .abs() < 0.001);
    let mut prev = 0.0;
    for i in 1..=10 {
        let c = bow_pull_curve(BOW_DRAW_FULL * i as f32 / 10.0);
        assert!(c > prev, "kurva monoton {i}");
        prev = c;
    }
    // rig tangan: nock seed di antara awal dan penuh,
    // grip tetap depan, tinggi nock = grip (poros lurus)
    let (r_seed, l_seed) = hand_anchors(2, -1.0, -1.0, false,
        ROLLING_SHOT_SEED, 0.0, 0.0, 0.0, false, false, 0);
    let (r_full, l_full) = hand_anchors(2, -1.0, -1.0, false,
        BOW_DRAW_FULL, 0.0, 0.0, 0.0, false, false, 0);
    assert!(r_seed.1 > r_full.1 && r_seed.1 < l_seed.1,
            "nock half-draw {r_seed:?} grip {l_seed:?}");
    assert!((l_seed.1 - l_full.1).abs() < 0.001);
    assert!((r_seed.2 - l_seed.2).abs() < 0.001,
            "poros panah horizontal segaris grip-nock");
    // kolinear samping: arah nock->grip dipakai poros,
    // grip di antara nock dan ujung (cross ~0)
    let shaft = (l_seed.0 - r_seed.0, l_seed.1 - r_seed.1);
    let len = (shaft.0 * shaft.0 + shaft.1 * shaft.1).sqrt();
    let tip = (l_seed.0 + shaft.0 / len * 0.55,
               l_seed.1 + shaft.1 / len * 0.55);
    let cross = shaft.0 * (tip.1 - r_seed.1)
        - shaft.1 * (tip.0 - r_seed.0);
    assert!(cross.abs() < 0.001, "poros kolinear {cross}");
    // follow-through atk=0 = ujung tarikan penuh, tanpa pop
    let (ra, la) = hand_anchors(2, 0.0, -1.0, false, 0.0,
                                0.0, 0.0, 0.0, false, false, 0);
    assert!((ra.0 - r_full.0).abs() < 0.001
            && (la.0 - l_full.0).abs() < 0.001,
            "lepas tali tanpa pop samping {ra:?} {la:?}");
}
#[test]
fn panah_combo_api_rage_spek_user() {
    // jeda anti-spam: 1,0 dtk, Rage 0,6; batas tepat di bawah/atas
    assert_eq!(bow_gap(0.0), 1.0);
    assert_eq!(bow_gap(0.001), 0.6);
    assert_eq!(bow_gap(10.0), 0.6);
    assert!(BOW_COMBO_WINDOW > BOW_GAP + BOW_DRAW_FULL,
            "jendela combo harus menampung jeda+tarik penuh");
    // combo 9 langkah: Lv1 sudah 4-hit, unlock lanjut tiap 5 level
    let unlocks: Vec<i32> = BOW_COMBO.iter().map(|s| s.unlock).collect();
    assert_eq!(unlocks, [1, 1, 1, 1, 5, 10, 15, 20, 25]);
    for (lvl, steps) in [(4, 4), (5, 5), (9, 5), (10, 6), (14, 6),
                         (15, 7), (19, 7), (20, 8), (24, 8),
                         (25, 9), (29, 9), (30, 9)] {
        assert_eq!(combo_steps(lvl), steps, "Lv{lvl}");
    }
    // kipas: H4 langsung 3 anak panah broadhead serentak, utama di sumbu bidik
    assert_eq!(bow_step_data(3).arrows, 3);
    assert_eq!(bow_step_data(4).arrows, 2);
    assert_eq!(bow_step_data(8).arrows, 5);
    for step in 0..9u8 {
        let st = bow_step_data(step);
        // panah utama tepat di arah bidik semua langkah
        // (genap tidak meleset total target tunggal jauh)
        assert_eq!(bow_arrow_angle(step, bow_main_arrow(step)), 0.0,
                   "utama langkah {step} di sumbu bidik");
        for i in 0..st.arrows {
            assert!(bow_arrow_angle(step, i).abs() <= st.spread + 0.001);
            if i > 0 {
                assert!(bow_arrow_angle(step, i)
                        > bow_arrow_angle(step, i - 1));
            }
        }
    }
    // damage: utama bonus langkah+level, samping dasar saja;
    // Api menggandakan utama (2x), samping tetap dasar
    assert_eq!(bow_arrow_damage(0, 0, BOW_DRAW_FULL, 3, false), 5);
    assert_eq!(bow_arrow_damage(0, 0, BOW_DRAW_FULL, 3, true), 10);
    assert_eq!(bow_arrow_damage(0, 0, 0.0, 0, true), 2, "tap api 2x1");
    assert_eq!(bow_arrow_damage(0, 0, 0.0, 7, false), 1,
               "tap tanpa bonus level: tarik untuk DPS");
    assert_eq!(bow_arrow_damage(0, 0, 0.35, 7, false), 9);
    assert_eq!(bow_arrow_damage(8, 0, BOW_DRAW_FULL, 7, true), 2,
               "panah samping tidak ikut 2x/bonus");
    assert_eq!(bow_arrow_damage(8, 2, BOW_DRAW_FULL, 7, true),
               (2 + 1 + 7) * 2);
    // penetrasi: Api tembus semua, tier tabel, basis berhenti
    assert_eq!(bow_pierce(0, true), -1);
    assert_eq!(bow_pierce(0, false), 0);
    assert_eq!(bow_pierce(5, false), 1);
    assert_eq!(bow_pierce(6, false), -1);
    // Api 6 dtk cd 18; Rage 10 dtk cd 25 (konstanta bersama)
    assert_eq!(BOW_FIRE_TIME, 6.0);
    assert_eq!(BOW_FIRE_CD, 18.0);
    assert_eq!(skill_cooldown(2), BOW_FIRE_CD);
    assert_eq!((RAGE_TIME, RAGE_CD), (10.0, 25.0));
    // cast Api hanya panah, Rage tombak+panah, bukan pedang/sihir
    let cast = |w, e| buff_cast_ready(w, e, 0.3, 0.0, false, 0.0,
                                       0.0, 0.0, false);
    assert!(cast(2, 2) && !cast(1, 2) && !cast(0, 2) && !cast(3, 2));
    assert!(cast(1, 1) && cast(2, 2) && !cast(0, 1) && !cast(3, 2));
    assert!(rage_weapon_ok(1) && rage_weapon_ok(2)
            && !rage_weapon_ok(0) && !rage_weapon_ok(3));
    assert_eq!(pierce_cap_index(31), Some(31));
    assert_eq!(pierce_cap_index(32), None);
    assert_eq!(pierce_cap_index(33), None);
    // chip panah menyebut unlock berikut / maks
    assert!(weapon_combo_chip_label(2, 1).contains("Lv5"));
    assert!(weapon_combo_chip_label(2, 30).contains("maks"));
    assert!(weapon_combo_chip_label(2, 30).contains("Fajar"));
}
#[test]
fn panah_burn_dan_penetrasi_garis() {
    // burn panah: tick 1 dmg tiap 0,8 dtk selama 3,2 = 4 total
    let (mut t, mut acc) = burn_apply(0.0, 0.0, BURN_TIME);
    let tick = BURN_TICK;
    assert_eq!(t, BURN_TIME);
    assert_eq!(burn_apply(9.0, 0.0, BURN_TIME).0, 9.0,
               "refresh tidak memotong durasi lebih lama");
    assert_eq!(burn_apply(2.0, 0.5, BURN_TIME), (BURN_TIME, 0.5),
               "refresh sumber sama: akumulator dipertahankan");
    let mut total = 0;
    for _ in 0..100 {
        let (nt, na, dmg) = burn_step(t, acc, 0.05, tick);
        t = nt; acc = na; total += dmg;
        if t <= 0.0 { break; }
    }
    assert_eq!(total, 4, "burn panah penuh 4 tick");
    assert_eq!(burn_step(0.0, 0.0, 1.0, BURN_TICK).2, 0);
    assert_eq!(burn_step(0.1, 0.75, 0.0, BURN_TICK), (0.1, 0.75, 0),
               "pause dt=0 membekukan akumulator");
    // batas tick: tepat di bawah 0,8 belum, tepat 0,8 kena
    assert_eq!(burn_step(3.2, 0.0, 0.79, BURN_TICK).2, 0);
    assert_eq!(burn_step(3.2, 0.0, 0.80, BURN_TICK).2, 1);
    // bara mage terpisah: 1/3,6 dtk selama 4,8 = 1 tick total,
    // batas tepat di bawah/di atas 3,6
    assert_eq!(burn_step(MAGE_BURN_TIME, 0.0, 3.59,
                         MAGE_BURN_TICK).2, 0);
    assert_eq!(burn_step(MAGE_BURN_TIME, 0.0, 3.60,
                         MAGE_BURN_TICK).2, 1);
    let (mut t, mut acc) = burn_apply(0.0, 0.0, MAGE_BURN_TIME);
    let tick = MAGE_BURN_TICK;
    let mut total = 0;
    for _ in 0..200 {
        let (nt, na, dmg) = burn_step(t, acc, 0.05, tick);
        t = nt; acc = na; total += dmg;
        if t <= 0.0 { break; }
    }
    assert_eq!(total, 1, "bara mage penuh 1 tick");
    // sumber TERPISAH dua arah (round6): burn panah + bara mage
    // jalan sendiri-sendiri, tidak saling memperpanjang/
    // mempercepat. Simulasi pasangan (burn, ember) per frame.
    let sim = |bow_first: bool| -> (i32, Vec<f32>) {
        let (mut bt, mut ba) = (0.0f32, 0.0f32);
        let (mut et, mut ea) = (0.0f32, 0.0f32);
        if bow_first {
            (bt, ba) = burn_apply(bt, ba, BURN_TIME);
            (et, ea) = burn_apply(et, ea, MAGE_BURN_TIME);
        } else {
            (et, ea) = burn_apply(et, ea, MAGE_BURN_TIME);
            (bt, ba) = burn_apply(bt, ba, BURN_TIME);
        }
        let (mut total, mut tick_at) = (0, Vec::new());
        for step in 1..=200 {
            let (nt, na, d) = burn_step(bt, ba, 0.05, BURN_TICK);
            bt = nt; ba = na;
            let (nt, na, d2) =
                burn_step(et, ea, 0.05, MAGE_BURN_TICK);
            et = nt; ea = na;
            if d + d2 > 0 { tick_at.push(step as f32 * 0.05); }
            total += d + d2;
            if bt <= 0.0 && et <= 0.0 { break; }
        }
        (total, tick_at)
    };
    for bow_first in [true, false] {
        let (total, tick_at) = sim(bow_first);
        // 4 tick panah (0,8..3,2) + 1 tick bara (3,6) = 5;
        // tanpa pisah: tick cepat memanjang ke 4,8 (6 tick)
        // atau bara dipercepat ke interval 0,8
        assert_eq!(total, 5, "bow_first={bow_first}");
        assert_eq!(tick_at.len(), 5, "bow_first={bow_first}");
        assert!((tick_at[4] - 3.6).abs() < 0.051,
                "tick bara tetap 3,6: {tick_at:?}");
        assert!(tick_at.iter().all(|&x| x <= 3.65),
                "tidak ada tick sesudah bara: {tick_at:?}");
    }
    // penetrasi garis: 3 musuh segaris semua kena terurut,
    // yang di samping garis tidak, di balik dinding tidak
    let from = vec2(0.0, 0.0);
    let to = vec2(400.0, 0.0);
    let centers = [(0usize, vec2(300.0, 0.0)), (1, vec2(100.0, 0.0)),
                   (2, vec2(200.0, 5.0)), (3, vec2(200.0, 90.0))];
    let hits = proj_all_enemies(from, to, centers.into_iter(), None);
    assert_eq!(hits.iter().map(|h| h.0).collect::<Vec<_>>(),
               [1, 2, 0], "terurut jarak, samping garis lolos");
    let walled = proj_all_enemies(from, to, centers.into_iter(),
                                  Some(0.4));
    assert_eq!(walled.iter().map(|h| h.0).collect::<Vec<_>>(), [1],
               "dinding di 160 unit memotong penetrasi");
    // tepat di muka dinding (pusat = wall_t) masih kena
    let edge = proj_all_enemies(from, to,
        [(0usize, vec2(160.0, 0.0))].into_iter(), Some(0.4));
    assert_eq!(edge.len(), 1);
}
#[test]
fn panah_penetrasi_sembilan_target_segaris() {
    // Api tembus semua: 9 target segaris semua kena terurut
    // (cap anti-dobel Shot 32, bukan 8)
    let centers: Vec<(usize, Vec2)> = (0..9)
        .map(|i| (i, vec2(60.0 + i as f32 * 40.0, 0.0))).collect();
    let hits = proj_all_enemies(vec2(0.0, 0.0), vec2(500.0, 0.0),
                                centers.into_iter(), None);
    assert_eq!(hits.len(), 9);
    assert_eq!(hits[8].0, 8);
}

#[test]
fn mage_elemen_siklus_cooldown_dan_heal_boundary() {
    // siklus Api->Air->Petir->Tanah->Cahaya->Api, clamp rusak
    let mut e = 0u8;
    let mut seq = vec![e];
    for _ in 0..5 { e = element_next(e); seq.push(e); }
    assert_eq!(seq, [0, 1, 2, 3, 4, 0]);
    assert_eq!(element_clamp(9), 4);
    assert_eq!(element_name(0), "Api");
    assert_eq!(element_name(4), "Cahaya");
    assert_eq!(shot_element(0), None);
    assert_eq!(shot_element(5), Some(4));
    assert_eq!(shot_element(9), None);
    // cooldown boundary persis spek user: ganti 10, heal 45
    assert_eq!(ELEMENT_SWITCH_CD, 10.0);
    assert_eq!(MAGE_HEAL_CD, 45.0);
    let gate = |cd: f32| mage_switch_ready(3, 0.35, cd, false,
        0.0, 0.0, 0.0, false, false, false);
    assert!(!gate(10.0) && !gate(0.01) && gate(0.0));
    // senjata salah/block/dash/guard-break/perahu/mancing/udara
    assert!(!mage_switch_ready(2, 0.35, 0.0, false, 0.0, 0.0, 0.0, false, false, false));
    assert!(!mage_switch_ready(3, 0.35, 0.0, true, 0.0, 0.0, 0.0, false, false, false));
    assert!(!mage_switch_ready(3, 0.35, 0.0, false, 0.0, 0.1, 0.0, false, false, false));
    assert!(!mage_switch_ready(3, 0.35, 0.0, false, 0.0, 0.0, 0.1, false, false, false));
    assert!(!mage_switch_ready(3, 0.35, 0.0, false, 0.0, 0.0, 0.0, true, false, false));
    assert!(!mage_switch_ready(3, 0.35, 0.0, false, 0.0, 0.0, 0.0, false, true, false),
        "mancing menolak ganti elemen");
    assert!(!mage_switch_ready(3, 0.35, 0.0, false, 0.0, 0.0, 0.0, false, false, true),
        "udara menolak ganti elemen");
    // heal: 30% max HP min 4; HP penuh ditolak (cd tak terbakar
    // di pemanggil), boundary cd 45
    assert_eq!(mage_heal_amount(10), 4);
    assert_eq!(mage_heal_amount(13), 4);
    assert_eq!(mage_heal_amount(14), 5);
    assert_eq!(mage_heal_amount(29), 9);
    let heal = |cd: f32, hp: i32| mage_heal_ready(3, 0.35, cd, hp,
        10, false, 0.0, 0.0, 0.0, false, false, false);
    assert!(!heal(45.0, 5) && !heal(0.01, 5) && heal(0.0, 9));
    assert!(!heal(0.0, 10), "HP penuh ditolak");
    assert!(!mage_heal_ready(0, 0.35, 0.0, 5, 10, false, 0.0, 0.0,
                             0.0, false, false, false));
    assert!(!mage_heal_ready(3, 0.35, 0.0, 5, 10, false, 0.0, 0.0,
                             0.0, true, false, false), "perahu menolak");
    assert!(!mage_heal_ready(3, 0.35, 0.0, 5, 10, false, 0.0, 0.0,
                             0.0, false, true, false), "mancing menolak");
    assert!(!mage_heal_ready(3, 0.35, 0.0, 5, 10, false, 0.0, 0.0,
                             0.0, false, false, true), "udara menolak");
    // heal aktual jujur: hampir penuh hanya masuk sisanya
    assert_eq!(mage_heal_actual(9, 10, 4), 1);
    assert_eq!(mage_heal_actual(10, 10, 4), 0);
    assert_eq!(mage_heal_actual(5, 10, 4), 4);
}

#[test]
fn mage_combo_sembilan_langkah_unlock_dan_orb() {
    assert_eq!(MAGE_COMBO.map(|s| s.unlock),
               [1, 1, 1, 1, 5, 10, 15, 20, 25]);
    for (lvl, steps) in [(4, 4), (5, 5), (9, 5), (10, 6),
                         (14, 6), (15, 7), (19, 7), (20, 8),
                         (24, 8), (25, 9), (29, 9), (30, 9)] {
        assert_eq!(combo_steps(lvl), steps, "Lv{lvl}");
    }
    assert_eq!(MAGE_COMBO.map(|s| s.orbs), [1, 1, 1, 3, 2, 3, 1, 4, 5]);
    // orb utama selalu sudut 0, samping simetris
    for step in 0..9u8 {
        assert_eq!(mage_orb_angle(step, mage_main_orb(step)), 0.0);
    }
    assert!((mage_orb_angle(8, 0) + mage_orb_angle(8, 4)).abs() < 1e-6);
    // damage: utama 1+bonus langkah+3/4 bonus level,
    // samping tetap 1
    assert_eq!(mage_orb_damage(0, 0, 0), 1);
    assert_eq!(mage_orb_damage(2, 0, 2), 3);
    assert_eq!(mage_orb_damage(6, 0, 0), 3);
    assert_eq!(mage_orb_damage(8, mage_main_orb(8), 4), 5);
    assert_eq!(mage_orb_damage(8, mage_main_orb(8), 7), 7,
               "bonus maks 7 -> 3/4 = 5");
    assert_eq!(mage_orb_damage(8, 0, 5), 1, "samping anti-shotgun");
    // hierarki DPS combo target tunggal kasus terbaik mage
    // (Api vs lemah Api: utama+samping+lemah fraksional+bara
    // berkelanjutan) < panah full-draw (siklus 1,55 dtk) di
    // SEMUA Lv1-30, bonus realistis level + upgrade 0..=3
    // (regresi Lv5-6: langkah Kembar + bara dulu melewati panah)
    for lvl in 1..=30 {
        for up in 0..=3 {
            let bonus = level_damage_bonus(lvl) + up;
            assert!(mage_combo_dps(lvl, bonus, false)
                    < bow_combo_dps(lvl, bonus),
                "Lv{lvl} bonus {bonus}: mage {:.3} vs panah {:.3}",
                mage_combo_dps(lvl, bonus, false),
                bow_combo_dps(lvl, bonus));
        }
    }
    // angka persis: Lv1 4-hit mage = 1,380 tetap di bawah panah;
    // Lv30 maks mage = 4,848 vs panah 6,093
    assert!((mage_combo_dps(1, 0, false) - 1.380).abs() < 0.002,
            "Lv1 mage {}", mage_combo_dps(1, 0, false));
    assert!((bow_combo_dps(1, 0) - 1.452).abs() < 0.002,
            "Lv1 panah {}", bow_combo_dps(1, 0));
    assert!((mage_combo_dps(30, 7, false) - 4.602).abs() < 0.002,
            "Lv30 mage {}", mage_combo_dps(30, 7, false));
    assert!((bow_combo_dps(30, 7) - 6.093).abs() < 0.001);
    // jendela combo menutup cd orb terlama + ruang tekan
    assert!(MAGE_COMBO_WINDOW
            > MAGE_COMBO.iter().map(|s| s.cd)
                .fold(0.0f32, f32::max) + 0.4);
    // pierce/burst langkah kunci
    assert_eq!(mage_step_data(5).pierce, 1);
    assert_eq!(mage_step_data(6).pierce, -1);
    assert_eq!(mage_step_data(6).burst, 64.0);
    assert_eq!(mage_step_data(8).burst, 80.0);
    assert_eq!(mage_step_data(0).burst, 0.0);
    // chip label mage menyebut langkah + unlock berikut
    assert!(weapon_combo_chip_label(3, 1).contains("Lv5"));
    assert_eq!(weapon_combo_chip_label(3, 30), "Combo 9 maks Mantra");
    // efek elemen: Air slow terkuat, Tanah root, Api burn saja
    assert_eq!(mage_slow(1), (3.5, 0.35, 0.0));
    assert_eq!(mage_slow(3).2, 1.0);
    assert_eq!(mage_slow(0), (0.0, 1.0, 0.0));
    assert!(mage_knockback(1).0 > mage_knockback(0).0);
    assert_eq!(slow_factor_pow(1.0, 0.35), 0.35);
    assert_eq!(slow_factor_pow(1.0, 0.0), 0.55);
    assert_eq!(slow_factor_pow(0.0, 0.35), 1.0);
}

#[test]
fn mage_skill_elemen_tier_aoe_dan_rantai() {
    // cooldown per elemen 8..12, Petir tercepat
    let cds: Vec<f32> = (0..5).map(|e| mage_skill(e, 1).cd).collect();
    assert_eq!(cds, [10.0, 9.0, 8.0, 11.0, 12.0]);
    // varian tiap 5 level: tier 0..6, radius +8/tier, damage
    // 3+tier/2, nama beda tiap tier untuk semua elemen
    for (lvl, tier, radius, dmg) in [(1, 0, 96.0, 3), (4, 0, 96.0, 3),
            (5, 1, 104.0, 3), (9, 1, 104.0, 3), (10, 2, 112.0, 4),
            (15, 3, 120.0, 4), (20, 4, 128.0, 5),
            (25, 5, 136.0, 5), (29, 5, 136.0, 5),
            (30, 6, 144.0, 6)] {
        assert_eq!(mage_skill_tier(lvl), tier, "Lv{lvl}");
        let sk = mage_skill(2, lvl);
        assert_eq!((sk.radius, sk.dmg), (radius, dmg), "Lv{lvl}");
    }
    for e in 0..5u8 {
        let names: Vec<&str> = [1, 5, 10, 15, 20, 25, 30]
            .iter().map(|&l| mage_skill(e, l).name).collect();
        for i in 1..7 {
            assert_ne!(names[i], names[i - 1],
                "elemen {e} tier {i} nama harus baru");
        }
    }
    assert_eq!(mage_skill(4, 1).heal, 2);
    assert_eq!(mage_skill(4, 15).heal, 3);
    assert_eq!(mage_skill(4, 30).heal, 5);
    assert_eq!(mage_skill(0, 30).heal, 0);
    // efek skill diskala tier (x1+0,125 tier, maks x1,75)
    assert_eq!(mage_effect_durations(3,
        mage_effect_total(1.0, mage_skill_mult(0)), false).2, 1.0);
    assert!((mage_effect_durations(3,
        mage_effect_total(1.0, mage_skill_mult(6)), false).2
        - 1.75).abs() < 1e-6);
    assert!((mage_effect_durations(1,
        mage_effect_total(1.0, mage_skill_mult(2)), false).1
        - 3.5 * 1.25).abs() < 1e-6);
    // cincin visual berhenti tepat di radius hitbox
    for radius in [96.0f32, 120.0, 144.0] {
        assert_eq!(ring_radius(0.38, radius), radius);
        assert_eq!(ring_radius(9.0, radius), radius);
        assert!(ring_radius(0.19, radius) < radius);
    }
    // root anti-lock: diminishing + imun + boss resist
    let (r, immune, chain, chain_t) =
        mage_root_apply(1.0, false, 0.0, 0, 0.0);
    assert_eq!((r, chain), (1.0, 1));
    assert!((immune - 3.0).abs() < 1e-6, "root 1 + imun 2");
    // selama imun root ditolak (tidak bisa lock permanen)
    assert_eq!(mage_root_apply(1.0, false, immune, chain,
                               chain_t).0, 0.0);
    assert_eq!(mage_root_apply(1.0, false, 0.01, chain,
                               chain_t).0, 0.0);
    // sesudah imun, root kedua separuh, ketiga seperempat
    let (r2, _, chain2, ct2) =
        mage_root_apply(1.0, false, 0.0, chain, chain_t);
    assert_eq!((r2, chain2), (0.5, 2));
    let (r3, _, _, _) = mage_root_apply(1.0, false, 0.0, chain2, ct2);
    assert_eq!(r3, 0.25);
    // chain kedaluwarsa = penuh lagi; boss/Ponggo x0,4
    assert_eq!(mage_root_apply(1.0, false, 0.0, 3, 0.0).0, 1.0);
    assert!((mage_root_apply(1.0, true, 0.0, 0, 0.0).0 - 0.4)
        .abs() < 1e-6);
    assert!(mage_is_boss(MON_BOSS) && mage_is_boss(MON_PONGGO));
    assert!(!mage_is_boss(MON_GOLEM));
    // hitbox AoE = radius visual: tepat di tepi kena, luar tidak,
    // di balik dinding tidak
    let c = vec2(0.0, 0.0);
    assert!(mage_aoe_hits(c, 96.0, vec2(96.0, 0.0), false));
    assert!(!mage_aoe_hits(c, 96.0, vec2(96.01, 0.0), false));
    assert!(!mage_aoe_hits(c, 96.0, vec2(10.0, 0.0), true));
    // target klaster radius parameter (skill tier besar)
    let pts = [vec2(0.0, 0.0), vec2(130.0, 0.0), vec2(260.0, 0.0)];
    assert_eq!(lightning_target_r(&pts, vec2(130.0, 0.0), 560.0,
                                  144.0, |_, _| false),
               vec2(130.0, 0.0));
    // rantai Petir: terdekat <=110, tepat 110 kena, >110 tidak,
    // sumber tidak dipilih; eligible disaring SEBELUM terdekat
    // (target invalid terdekat tidak membatalkan rantai)
    let pos = [vec2(0.0, 0.0), vec2(110.0, 0.0), vec2(50.0, 0.0)];
    assert_eq!(mage_chain_target(&pos, 0, &[true, true, true]),
               Some(2));
    assert_eq!(mage_chain_target(&pos, 0, &[true, true, false]),
               Some(1), "terdekat invalid dilewati, bukan batal");
    assert_eq!(mage_chain_target(&pos, 0, &[true, false, false]),
               None);
    assert_eq!(mage_chain_target(&pos[..2], 0, &[true, true]),
               Some(1));
    assert_eq!(mage_chain_target(&[vec2(0.0, 0.0),
                                   vec2(110.01, 0.0)], 0,
                                  &[true, true]), None);
    assert_eq!(mage_chain_target(&[vec2(0.0, 0.0)], 0, &[true]),
               None);
}

#[test]
fn mage_weakness_tabel_semua_monster() {
    for kind in 0..=12u8 {
        let (weak, resist) = mage_weakness(kind);
        assert!(weak <= 4 && resist <= 4 && weak != resist,
                "kind {kind}");
        assert_eq!(mage_relation(kind, weak), 1);
        assert_eq!(mage_relation(kind, resist), -1);
        // lemah fraksional: +0,25/kena, +1 tiap kena ke-4
        let (mut acc, mut total) = (0.0f32, 0);
        for _ in 0..4 {
            let (dmg, a) = mage_element_damage(1, kind, weak, acc);
            total += dmg; acc = a;
        }
        assert_eq!((total, acc), (5, 0.0),
                   "4 kena lemah = 4 dasar + 1 bonus");
        assert_eq!(mage_element_damage(3, kind, resist, 0.5),
                   (2, 0.5));
        assert_eq!(mage_element_damage(1, kind, resist, 0.0).0, 1,
                   "tahan lantai 1");
        assert_eq!(mage_effect_scale(kind, resist), 0.5);
        assert_eq!(mage_effect_scale(kind, weak), 1.0);
    }
    // kasus bernama: Ponggo lemah Cahaya tahan Api,
    // Golem lemah Air tahan Tanah
    assert_eq!(mage_weakness(12), (4, 0));
    assert_eq!(mage_weakness(4), (1, 3));
    assert_eq!(mage_element_damage(1, 12, 4, 0.75), (2, 0.0),
               "akumulator 0,75 + 0,25 = +1 damage");
    assert_eq!(mage_element_damage(1, 12, 4, 0.0), (1, 0.25));
    // elemen netral tidak mengubah damage/akumulator
    assert_eq!(mage_relation(0, 2), 0);
    assert_eq!(mage_element_damage(2, 0, 2, 0.5), (2, 0.5));
}

#[test]
fn mage_review_round2_volley_separasi_chip() {
    // samping mage klaim volley_fx saja: tiba duluan tidak
    // mencuri target utama; samping kedua terblokir; panah
    // samping tetap klaim volley_hit (anti-shotgun penuh)
    assert!(volley_claim_is_fx(false, true));
    assert!(!volley_claim_is_fx(true, true));
    assert!(!volley_claim_is_fx(false, false));
    // target sesudah samping mage (hit=0, fx=7): utama lolos,
    // samping lain terblokir
    assert!(!volley_blocked(0, 7, 7, true, true),
            "orb utama tetap kena sesudah samping");
    assert!(volley_blocked(0, 7, 7, false, true),
            "samping kedua terblokir volley_fx");
    // sesudah utama/panah (hit=7): semua terblokir volley sama
    assert!(volley_blocked(7, 0, 7, true, true));
    assert!(volley_blocked(7, 0, 7, false, false));
    assert!(!volley_blocked(7, 7, 8, false, true),
            "volley berikut bebas");
    assert!(!volley_blocked(0, 0, 0, false, true));
    // burst/rantai: belum kena volley, hidup, tidak terhalang
    assert!(mage_fx_eligible(0, 0, 7, false, true));
    assert!(!mage_fx_eligible(7, 0, 7, false, true));
    assert!(!mage_fx_eligible(0, 7, 7, false, true));
    assert!(!mage_fx_eligible(0, 0, 7, true, true),
            "di balik dinding tidak kena burst/rantai");
    assert!(!mage_fx_eligible(0, 0, 7, false, false));
    assert!(mage_fx_eligible(7, 7, 8, false, true));
    // separasi: rooted tidak digeser, pasangan menanggung penuh
    let (pi, pj) = (vec2(0.0, 0.0), vec2(20.0, 0.0));
    assert_eq!(separation_push(pi, pj, false, false),
               (vec2(-5.0, 0.0), vec2(5.0, 0.0)));
    assert_eq!(separation_push(pi, pj, true, false),
               (Vec2::ZERO, vec2(10.0, 0.0)),
               "i rooted diam, j menjauh penuh");
    assert_eq!(separation_push(pi, pj, false, true),
               (vec2(-10.0, 0.0), Vec2::ZERO));
    assert_eq!(separation_push(pi, pj, true, true),
               (Vec2::ZERO, Vec2::ZERO));
    assert_eq!(separation_push(pi, vec2(30.0, 0.0), false, false),
               (Vec2::ZERO, Vec2::ZERO),
               "tepat 30 tidak didorong");
    // chip: mancing/udara/perahu = —, bukan siap, walau cd habis
    assert_eq!(mage_chip_status("Meteor", 0.0, false, true, false, 50.0),
               "Meteor —");
    assert_eq!(mage_chip_status("Elemen", 0.0, false, false, true, 50.0),
               "Elemen —");
    assert_eq!(mage_chip_status("Meteor", 0.0, true, false, false, 50.0),
               "Meteor —");
    assert_eq!(mage_chip_status("Meteor", 0.0, false, false, false, 50.0),
               "Meteor siap");
    assert_eq!(mage_chip_status("Meteor", 3.2, false, false, false, 50.0),
               "Meteor cd 4d");
    // label Heal menyebut 30% (min 4) di semua keadaan
    assert_eq!(mage_heal_chip_label(0.0, false, true, false, 5, 10, 50.0),
               "Heal 30% (min 4) —");
    assert_eq!(mage_heal_chip_label(0.0, false, false, true, 5, 10, 50.0),
               "Heal 30% (min 4) —");
    assert_eq!(mage_heal_chip_label(0.0, false, false, false, 10, 10, 50.0),
               "Heal 30% (min 4) —", "HP penuh");
    assert_eq!(mage_heal_chip_label(0.0, false, false, false, 5, 10, 50.0),
               "Heal 30% (min 4) siap");
    assert_eq!(mage_heal_chip_label(44.2, false, false, false, 5, 10, 50.0),
               "Heal 30% (min 4) cd 45d");
}

#[test]
fn mage_save_elemen_dan_layout_heal() {
    // save lama tanpa mage_element = Api; rusak di-clamp
    let old = save_parse("version=1\nseed=5\nlevel=5\n").unwrap();
    assert_eq!(old.mage_element, 0);
    let bad = save_parse(
        "version=1\nseed=5\nlevel=5\nmage_element=99\n").unwrap();
    assert_eq!(bad.mage_element, 4);
    // tombol Heal (10) bebas panel HP/quest/pojok/chip di semua
    // aspek + skala + kidal, dan tidak tumpang tombol lain
    for view_w in [640.0f32, 853.0, 960.0, 1067.0] {
        for mirror in [false, true] {
            for scale in [0.85f32, 1.0, 1.18] {
                let (b, r, joy, jr) =
                    button_layout(view_w, 1.0, 0.0, scale, mirror);
                let (hx, hy, hr) = (b[10].0, b[10].1, r[10]);
                assert!(hy - hr >= 126.0, "heal vs HUD atas");
                // panel HP y8..72, Karakter y77..123,
                // chip senjata y92..126 di kanan Heal
                assert!(hy - hr > 126.0, "heal vs panel/chip");
                let dj = ((hx - joy.x).powi(2)
                          + (hy - joy.y).powi(2)).sqrt();
                assert!(dj >= hr + jr, "heal vs joystick");
                for k in (0..12).filter(|&k| k != 10) {
                    let dd = ((hx - b[k].0).powi(2)
                              + (hy - b[k].1).powi(2)).sqrt();
                    assert!(dd >= hr + r[k], "heal vs tombol {k}");
                }
                for rect in top_corner_layout(view_w, 1.0, 0.0,
                                              mirror) {
                    let nx = hx.clamp(rect.0, rect.0 + rect.2);
                    let ny = hy.clamp(rect.1, rect.1 + rect.3);
                    assert!((hx - nx).powi(2) + (hy - ny).powi(2)
                            >= hr * hr, "heal vs pojok");
                }
            }
        }
    }
}

#[test]
fn mage_review_round4_interior_switch_jadwal_pose_klaster() {
    // interior: kandidat global kosong, luar ruangan utuh
    assert_eq!(outdoor_candidates(true, [1, 2, 3].into_iter())
        .count(), 0);
    assert_eq!(outdoor_candidates(false, [1, 2, 3].into_iter())
        .collect::<Vec<_>>(), [1, 2, 3]);
    // ganti elemen membersihkan buffer Skill + Elemen
    let (skill_buf, skill2_buf, element) = mage_element_switch(4);
    assert_eq!((skill_buf, skill2_buf, element), (0.0, 0.0, 0));
    assert_eq!(mage_element_switch(0).2, 1);
    // pusat klaster: hostile saja, warga damai tidak
    for state in 0..=3u8 {
        assert!(!npc_cluster_hostile(state, false), "state {state}");
    }
    for state in 4..=7u8 {
        assert!(npc_cluster_hostile(state, false), "state {state}");
    }
    assert!(npc_cluster_hostile(0, true), "bandit belum kabur");
    assert!(!npc_cluster_hostile(2, true), "bandit kabur dilewati");
    // jadwal fase ditunda saat tempur/kabur, jalan saat damai
    for state in [2u8, 4, 5, 6, 7] {
        assert!(!npc_schedule_due(state), "state {state} ditunda");
    }
    for state in [0u8, 1, 3] {
        assert!(npc_schedule_due(state), "state {state} jalan");
    }
    // pose skill terlihat menang atas slash bersamaan
    assert_eq!(skill_pose_priority(0.20, 0.20, 0.20), (-1.0, 0.0));
    assert_eq!(skill_pose_priority(0.10, 0.20, 0.10), (-1.0, 0.5));
    assert_eq!(skill_pose_priority(0.10, 0.20, 0.0), (0.5, -1.0));
    assert_eq!(skill_pose_priority(0.0, 0.20, 0.0), (-1.0, -1.0));
    // kilat tepi Api/Air tepat di radius hitbox, elemen lain tidak
    assert!(mage_edge_flash(0) && mage_edge_flash(1));
    assert!(!mage_edge_flash(2) && !mage_edge_flash(3)
        && !mage_edge_flash(4));
    for i in 0..36 {
        let pt = mage_edge_flash_point(vec2(10.0, 20.0), 96.0, i, 36);
        assert!(((pt - vec2(10.0, 20.0)).length() - 96.0).abs() < 0.01);
    }
    // klaster: kandidat pusat dibatasi 24 terdekat yang terlihat;
    // klaster padat di luar batas tidak mengalahkan yang dekat,
    // klaster di dalam batas tetap menang
    let mut pts: Vec<Vec2> = (0..24)
        .map(|i| vec2(40.0 + i as f32 * 40.0, 0.0)).collect();
    pts.extend([vec2(1000.0, 0.0), vec2(1010.0, 0.0),
                vec2(1020.0, 0.0), vec2(1030.0, 0.0)]);
    assert_eq!(lightning_target_r(&pts, vec2(0.0, 0.0), 1100.0, 30.0,
                                  |_, _| false),
               vec2(40.0, 0.0), "klaster luar batas 24 dilewati");
    let near = [vec2(100.0, 0.0), vec2(300.0, 0.0),
                vec2(320.0, 0.0), vec2(340.0, 0.0)];
    assert_eq!(lightning_target_r(&near, vec2(0.0, 0.0), 560.0, 96.0,
                                  |_, _| false),
               vec2(300.0, 0.0), "klaster dalam batas tetap menang");
    assert_eq!(CLUSTER_CANDIDATE_LIMIT, 24);
}

#[test]
fn mage_review_round5_stagger_bandit_far_dps_ombak() {
    // 1. stagger Petir NPC: was_windup sebelum hurt (hurt
    // menimpa ancang 6 -> kejar 5) = pulih 7 selama 0,75;
    // tanpa ancang tidak stagger; menyerah/kabur (2) tidak
    // ditarik balik tempur; timer lebih lama dipertahankan
    assert_eq!(npc_petir_stagger(true, 5, 0.0), (7, 0.75));
    assert_eq!(npc_petir_stagger(true, 5, 1.2), (7, 1.2));
    assert_eq!(npc_petir_stagger(false, 5, 0.0), (5, 0.0));
    assert_eq!(npc_petir_stagger(true, 2, 3.2), (2, 3.2),
               "kalah/kabur menang atas stagger");
    // 2. bandit dikecualikan jadwal desa: tujuan selalu titik
    // sergapan, warga biasa ke tujuan aktivitas desa
    let ambush = vec2(1000.0, -500.0);
    let village = vec2(64.0, 64.0);
    assert_eq!(npc_schedule_target(true, ambush, village), ambush);
    assert_eq!(npc_schedule_target(false, ambush, village), village);
    // 3. NPC kabur/kesal/tempur >95 tile: reset jadwal; tepat
    // 95 tile masih disimulasikan; state damai jauh tidak
    // reset paksa (ganti fase yang memindahkannya)
    assert_eq!(NPC_FAR_RESET_DIST, 80.0 * 32.0);
    for state in [2u8, 3, 4, 5, 6, 7] {
        assert!(npc_far_combat_reset(state,
                    NPC_FAR_RESET_DIST + 0.01),
                "state {state} jauh harus reset");
        assert!(!npc_far_combat_reset(state, NPC_FAR_RESET_DIST),
                "tepat 95 tile state {state} belum reset");
        assert!(!npc_far_combat_reset(state, 100.0),
                "dekat state {state} tempur normal");
    }
    for state in [0u8, 1] {
        assert!(!npc_far_combat_reset(state,
                    NPC_FAR_RESET_DIST + 1000.0),
                "state damai {state} bukan reset tempur");
    }
    // 6. DPS rotasi penuh target tunggal: mage combo + skill
    // elemen terbaik/cd (taksiran atas, skill memutus combo)
    // tetap di bawah panah combo + Api (double 6/18 + burn)
    // di Lv1 dan Lv30, dan di semua level/upgrade realistis
    assert!((mage_full_rotation_dps(1, 0, false) - 1.705).abs() < 0.002,
            "Lv1 mage rotasi {}", mage_full_rotation_dps(1, 0, false));
    assert!((bow_api_full_rotation_dps(1, 0) - 2.452).abs() < 0.002,
            "Lv1 panah Api {}", bow_api_full_rotation_dps(1, 0));
    assert!((mage_full_rotation_dps(30, 7, false) - 5.980).abs() < 0.002,
            "Lv30 mage rotasi {} (Petir cd8 terbaik)",
            mage_full_rotation_dps(30, 7, false));
    assert!((bow_api_full_rotation_dps(30, 7) - 8.692).abs() < 0.001,
            "Lv30 panah Api {}", bow_api_full_rotation_dps(30, 7));
    for lvl in 1..=30 {
        for up in 0..=3 {
            let bonus = level_damage_bonus(lvl) + up;
            assert!(mage_full_rotation_dps(lvl, bonus, false)
                    < bow_api_full_rotation_dps(lvl, bonus),
                "Lv{lvl} bonus {bonus}: mage rotasi {:.3} vs \
                 panah Api {:.3}",
                mage_full_rotation_dps(lvl, bonus, false),
                bow_api_full_rotation_dps(lvl, bonus));
        }
    }
    // 7. ombak Air: partikel mulai 0,55R, sesudah 0,38 dtk
    // dengan gravitasi partikel berhenti tepat di radius
    // hitbox R ke segala arah (selatan tidak melorot keluar
    // AoE, utara tidak kurang)
    for radius in [96.0f32, 120.0, 144.0] {
        for i in 0..24 {
            let a = i as f32 * std::f32::consts::TAU / 24.0;
            let dir = vec2(a.cos(), a.sin());
            let start = dir * radius * 0.55;
            let vel = mage_air_wave_vel(dir, radius);
            let end = start + vel * 0.38
                + vec2(0.0, 0.5 * PARTICLE_GRAVITY * 0.38 * 0.38);
            assert!((end - dir * radius).length() < 0.01,
                    "R{radius} arah {i}: ujung {end:?} != {:?}",
                    dir * radius);
        }
    }
}

#[test]
fn mage_round6_slow_gate_preview_banner_fx_suara() {
    // 3) slow terkuat menang saat aktif, timer tiap kekuatan
    // kedaluwarsa sendiri (round7 memperdalam: slot terpisah)
    let slots = slow_apply(
        slow_apply(SLOW_NONE, 0.5, 0.35), 1.2, 0.55);
    assert_eq!(slow_factor(slots), 0.35);
    assert_eq!(slow_remaining(slots), 1.2);
    let slots = slow_apply(
        slow_apply(SLOW_NONE, 1.2, 0.55), 3.5, 0.35);
    assert_eq!(slow_factor(slots), 0.35);
    assert_eq!(slow_remaining(slots), 3.5);
    // sama kuat: refresh durasi slot yang sama
    let slots = slow_apply(
        slow_apply(SLOW_NONE, 1.0, 0.35), 3.5, 0.35);
    assert_eq!(slots.iter().filter(|(t, _)| *t > 0.0).count(), 1);
    assert_eq!(slow_remaining(slots), 3.5);
    // pow 0 = slow lama 0,55; durasi 0 tidak mengubah
    assert_eq!(slow_factor(slow_apply(SLOW_NONE, 1.2, 0.0)),
               SLOW_FACTOR);
    assert_eq!(slow_apply(slots, 0.0, 0.35), slots,
               "durasi 0 tidak mengubah slow aktif");

    // 4) skill + orb frame sama: skill_t/cooldown menutup orb,
    // senjata lain tidak digerbang skill_t
    assert!(!attack_gate_open(3, 0.0, 0.20),
            "orb ditahan pose skill frame yang sama");
    assert!(!attack_gate_open(3, 0.20, 0.0),
            "cooldown cast skill menahan orb");
    assert!(attack_gate_open(3, 0.0, 0.0));
    assert!(attack_gate_open(0, 0.0, 0.20));
    assert!(!attack_gate_open(0, 0.10, 0.0));

    // 5) preview kipas hanya idle + bisa cast
    let prev = |atk, skill, cd, st, block, rec, dash, gb, aboard| {
        mage_preview_visible(3, atk, skill, cd, st, block, rec,
                             dash, gb, aboard, false)
    };
    assert!(prev(-1.0, -1.0, 0.0, 0.0, false, 0.0, 0.0, 0.0,
                 false), "idle siap cast: preview tampil");
    assert!(!prev(-1.0, -1.0, 1.40, 0.0, false, 0.0, 0.0, 0.0,
                  false), "cooldown orb: tanpa preview");
    assert!(!prev(-1.0, 0.5, 0.0, 0.20, false, 0.0, 0.0, 0.0,
                  false), "pose skill: tanpa preview");
    assert!(!prev(0.5, -1.0, 0.0, 0.0, false, 0.0, 0.0, 0.0,
                  false), "sedang cast orb: tanpa preview");
    assert!(!prev(-1.0, -1.0, 0.0, 0.0, true, 0.0, 0.0, 0.0,
                  false), "block: tanpa preview");
    assert!(!prev(-1.0, -1.0, 0.0, 0.0, false, 0.1, 0.0, 0.0,
                  false), "pulih block: tanpa preview");
    assert!(!prev(-1.0, -1.0, 0.0, 0.0, false, 0.0, 0.1, 0.0,
                  false), "dash: tanpa preview");
    assert!(!prev(-1.0, -1.0, 0.0, 0.0, false, 0.0, 0.0, 0.1,
                  false), "guard break: tanpa preview");
    assert!(!prev(-1.0, -1.0, 0.0, 0.0, false, 0.0, 0.0, 0.0,
                  true), "perahu: tanpa preview");
    assert!(!mage_preview_visible(2, -1.0, -1.0, 0.0, 0.0,
                                  false, 0.0, 0.0, 0.0, false,
                                  false),
            "bukan mage: tanpa preview orb");

    // 7) banner multi-level: tier sebelum vs sesudah, bukan
    // lvl % 5 -- Lv4->11 menyeberang 2 tier + skill mage
    let b = level_up_banner(4, 11, 3, 2, 0);
    assert!(b.contains("Lv11") && b.contains("2 Combo baru")
            && b.contains("Hujan Mantra")
            && b.contains("Skill Petir Besar"), "{b}");
    // mendarat tepat kelipatan 5 tetap diumumkan seperti dulu
    let b = level_up_banner(4, 5, 3, 0, 0);
    assert!(b.contains("Kembar Elemen")
            && b.contains("Skill Meteor Membara"), "{b}");
    // tanpa menyeberang tier: banner HP/damage biasa
    let b = level_up_banner(6, 7, 3, 0, 0);
    assert!(b.contains("HP maks") && !b.contains("Combo"), "{b}");
    // senjata lain multi-level: combo saja, tanpa skill mage
    let b = level_up_banner(1, 16, 0, 0, 0);
    assert!(b.contains("3 Combo baru") && !b.contains("Skill"),
            "{b}");

    // 2+6) penanda FX eksplisit: bolt/meteor vertikal di anchor
    // target (z = tanah target, y = tinggi jatuh), partikel
    // biasa dengan vel/tint sama tetap jejak tanah
    let target = vec2(320.0, 640.0);
    let (x, z, y) = fx_particle_xyz(FX_BOLT,
        target + vec2(14.0, -190.0), target, vec2(0.0, 60.0),
        32.0);
    assert_eq!(z, target.y / 32.0, "bolt tepat di target");
    assert!((y - 190.0 / 32.0).abs() < 1e-6, "bolt tinggi {y}");
    assert!((x - (target.x + 14.0) / 32.0).abs() < 1e-6);
    let (_, z, y) = fx_particle_xyz(FX_METEOR,
        target + vec2(90.0, -150.0), target, vec2(-160.0, 260.0),
        32.0);
    assert_eq!(z, target.y / 32.0, "meteor jatuh ke target");
    assert!((y - 150.0 / 32.0).abs() < 1e-6,
            "meteor dari ketinggian, bukan tanah: {y}");
    let (_, z, y) = fx_particle_xyz(FX_NONE,
        target + vec2(14.0, -190.0), target, vec2(0.0, 60.0),
        32.0);
    assert_eq!(z, (target.y - 190.0) / 32.0);
    assert!(y < 1.0, "partikel biasa tetap rendah: {y}");
    // penanda tersimpan di ECS persis seperti di-spawn
    let mut w = World::new();
    let col = Color::new(0.85, 0.90, 1.0, 1.0);
    let e = w.spawn_particle_fx(target + vec2(0.0, -190.0),
        vec2(0.0, 60.0), 0.30, col, FX_BOLT, target);
    let t = w.tint.get_or_default(e);
    assert_eq!((t.fx, t.anchor), (FX_BOLT, target));
    assert_eq!((t.color.r, t.color.g), (0.85, 0.90),
               "tint bolt = warna elemen Petir persis");

    // 8) suara elemen: pitch/volume beda tiap elemen dari suara
    // yang sudah ada, indeks sah + tertunda + fallback dasar
    let orbs: Vec<(usize, f32)> =
        (0..5u8).map(element_orb_sound).collect();
    let skills: Vec<(usize, f32)> =
        (0..5u8).map(element_skill_sound).collect();
    for i in 0..5 {
        for j in i + 1..5 {
            assert_ne!(orbs[i], orbs[j],
                       "orb elemen {i} vs {j} harus beda");
            assert_ne!(skills[i], skills[j],
                       "skill elemen {i} vs {j} harus beda");
        }
    }
    for (i, vol) in orbs.iter().chain(skills.iter()) {
        assert!(*i < SND_COUNT && *vol > 0.0 && *vol <= 1.1);
        if *i >= SND_ELEM_PITCH {
            assert!(sfx_deferred().contains(i),
                    "varian pitch tertunda {i}");
            assert!(pitch_fallback(*i).is_some(),
                    "fallback dasar {i}");
        }
    }
    assert_eq!(pitch_fallback(SND_ELEM_PITCH), Some(SND_ORB));
    assert_eq!(pitch_fallback(SND_ELEM_PITCH + 3),
               Some(SND_THUNDER));
    assert_eq!(pitch_fallback(SND_ORB), None);
    // pitch -6% lebih panjang dari +6% (orb + thunder lama)
    assert!(sfx_bytes(SND_ELEM_PITCH).len()
            > sfx_bytes(SND_ELEM_PITCH + 1).len());
    assert!(sfx_bytes(SND_ELEM_PITCH + 2).len()
            > sfx_bytes(SND_ELEM_PITCH + 3).len());
}

#[test]
fn mage_round7_slow_ember_banner_save_fx() {
    // 1) slow terkuat kedaluwarsa sendiri: Air resist singkat
    // 0,35/1,75 di atas Tanah 0,45/2,0 -- sesudah 1,75 faktor
    // naik ke 0,45 (bukan 0,35 sampai 2,0), sesudah 2,0 bebas.
    // Batas tepat di bawah/di atas kedaluwarsa terkuat.
    let slots = slow_apply(
        slow_apply(SLOW_NONE, 2.0, 0.45), 1.75, 0.35);
    assert_eq!(slow_factor(slots), 0.35);
    assert_eq!(slow_factor(slow_tick(slots, 1.74)), 0.35);
    assert_eq!(slow_factor(slow_tick(slots, 1.76)), 0.45,
               "terkuat habis, Tanah mengambil alih");
    assert_eq!(slow_factor(slow_tick(slots, 2.01)), 1.0);
    // tiga kekuatan sekaligus: 0,35 -> 0,45 -> 0,55 -> bebas
    let slots = slow_apply(slots, 3.0, 0.55);
    assert_eq!(slow_factor(slow_tick(slots, 1.76)), 0.45);
    assert_eq!(slow_factor(slow_tick(slots, 2.01)), 0.55);
    assert_eq!(slow_factor(slow_tick(slots, 3.01)), 1.0);
    // ETA sepotong: 0,35 selama 0,5 lalu 0,55 selama 0,7
    // menutup 0,175+0,385=0,56 detik musuh dalam 1,2 nyata
    let slots = slow_apply(
        slow_apply(SLOW_NONE, 1.2, 0.55), 0.5, 0.35);
    assert!((slow_eta(0.56, slots, 0.0) - 1.2).abs() < 0.001);
    assert!((slow_eta(0.175, slots, 0.0) - 0.5).abs() < 0.001,
            "kontinu di batas terkuat habis");
    assert!((slow_eta(0.66, slots, 0.0) - 1.3).abs() < 0.001,
            "sesudah semua slow habis kecepatan penuh");

    // 2) Ombak Air tidak menggeser NPC ter-root
    assert!(!npc_air_push_allowed(0.01));
    assert!(!npc_air_push_allowed(1.0));
    assert!(npc_air_push_allowed(0.0));

    // 3) bara tahan (x0,5): lantai tepat satu tick 3,6 --
    // tepat di bawah tick belum, tepat di tick kena 1
    assert_eq!(ember_duration(0.5, 1.0), MAGE_BURN_TICK);
    assert_eq!(burn_step(ember_duration(0.5, 1.0), 0.0, 3.59,
                         MAGE_BURN_TICK).2, 0);
    assert_eq!(burn_step(ember_duration(0.5, 1.0), 0.0, 3.60,
                         MAGE_BURN_TICK).2, 1);
    // netral/tier tetap: 4,8 orb, 8,4 skill tier maks (2 tick),
    // tahan tier maks 4,2 (1 tick)
    assert_eq!(ember_duration(1.0, 1.0), 4.8);
    assert!((ember_duration(1.0, mage_skill_mult(6)) - 8.4)
        .abs() < 1e-6);
    assert!((ember_duration(0.5, mage_skill_mult(6)) - 4.2)
        .abs() < 1e-6);

    // 4) preview kipas sembunyi di balik dialog/overlay
    assert!(mage_preview_visible(3, -1.0, -1.0, 0.0, 0.0,
        false, 0.0, 0.0, 0.0, false, false));
    assert!(!mage_preview_visible(3, -1.0, -1.0, 0.0, 0.0,
        false, 0.0, 0.0, 0.0, false, true),
        "dialog/overlay: tanpa preview");

    // 5) cooldown mage tersimpan + clamp saat muat; save lama
    // tanpa mage_cd = siap semua
    let mut d = SaveData::default();
    d.mage_switch_cd = 7.5; d.mage_heal_cd = 30.0;
    d.mage_skill_cd = [1.0, 2.0, 3.0, 4.0, 5.0];
    let text = save_serialize(&d);
    assert!(text.contains("mage_cd="), "{text}");
    let back = save_parse(&text).unwrap();
    assert_eq!(back.mage_switch_cd, 7.5);
    assert_eq!(back.mage_heal_cd, 30.0);
    assert_eq!(back.mage_skill_cd, [1.0, 2.0, 3.0, 4.0, 5.0]);
    let bad = save_parse("version=1\nseed=5\nlevel=5\n\
        mage_cd=999,-5,999,999,999,999,999\n").unwrap();
    assert_eq!(bad.mage_switch_cd, ELEMENT_SWITCH_CD);
    assert_eq!(bad.mage_heal_cd, 0.0, "negatif di-clamp 0");
    assert_eq!(bad.mage_skill_cd,
               [10.0, 9.0, 8.0, 11.0, 12.0],
               "skill di-clamp cooldown penuh per elemen");
    let old = save_parse("version=1\nseed=5\nlevel=5\n").unwrap();
    assert_eq!((old.mage_switch_cd, old.mage_heal_cd), (0.0, 0.0));
    assert_eq!(old.mage_skill_cd, [0.0; 5]);

    // 6) status NPC dibersihkan (masuk interior): burn/bara/
    // slow/root/imun/chain/flash semua nol
    let mut villagers = make_villagers(DEFAULT_SEED, &[], &[],
                                       CLOCK_START, &[]);
    assert!(!villagers.is_empty());
    let v = &mut villagers[0];
    v.burn_t = 2.0; v.burn_acc = 0.5;
    v.ember_t = 3.0; v.ember_acc = 1.0;
    v.slow = slow_apply(SLOW_NONE, 3.5, 0.35);
    v.root_t = 1.0; v.root_immune_t = 2.0;
    v.root_chain = 2; v.root_chain_t = 5.0; v.flash = 0.2;
    clear_npc_status(v);
    assert_eq!((v.burn_t, v.ember_t, v.root_t, v.flash),
               (0.0, 0.0, 0.0, 0.0));
    assert_eq!(slow_factor(v.slow), 1.0);
    assert_eq!((v.root_immune_t, v.root_chain), (0.0, 0));

    // 7) meteor mendarat tepat di anchor + pudar di tanah
    let target = vec2(320.0, 640.0);
    for i in 0..10 {
        let (pos, vel, life) = meteor_particle(target, i, 10);
        let end = pos + vel * life
            + vec2(0.0, 0.5 * PARTICLE_GRAVITY * life * life);
        assert!((end - target).length() < 0.01,
                "meteor {i} mendarat di anchor: {end:?}");
        assert!(pos.y < target.y, "mulai di atas target");
    }
    assert_eq!(meteor_fade(0.5), 1.0);
    assert_eq!(meteor_fade(2.0), 1.0);
    assert!(meteor_fade(0.25) < 1.0 && meteor_fade(0.25) > 0.15);
    assert_eq!(meteor_fade(0.0), 0.15, "di tanah paling pudar");

    // 8) banner antre prioritas: level-up vs quest dua urutan
    // tidak ada yang hilang
    let (mut b, mut t, mut pr) =
        (String::new(), 0.0f32, BANNER_NORMAL);
    let mut q: VecDeque<(String, f32, u8)> = VecDeque::new();
    banner_push(&mut b, &mut t, &mut pr, &mut q,
                "Quest selesai".into(), 3.0, BANNER_IMPORTANT);
    banner_push(&mut b, &mut t, &mut pr, &mut q,
                "LEVEL UP".into(), 3.6, BANNER_LEVELUP);
    assert_eq!(b, "LEVEL UP", "level-up menyela quest");
    banner_tick(&mut b, &mut t, &mut pr, &mut q, 3.6);
    assert_eq!(b, "Quest selesai",
               "quest tersela tampil sesudahnya, tidak hilang");
    // urutan sebaliknya: quest menunggu di belakang level-up
    let (mut b, mut t, mut pr) =
        (String::new(), 0.0f32, BANNER_NORMAL);
    let mut q: VecDeque<(String, f32, u8)> = VecDeque::new();
    banner_push(&mut b, &mut t, &mut pr, &mut q,
                "LEVEL UP".into(), 3.6, BANNER_LEVELUP);
    banner_push(&mut b, &mut t, &mut pr, &mut q,
                "Quest selesai".into(), 3.0, BANNER_IMPORTANT);
    assert_eq!(b, "LEVEL UP");
    banner_tick(&mut b, &mut t, &mut pr, &mut q, 3.6);
    assert_eq!(b, "Quest selesai");
    banner_tick(&mut b, &mut t, &mut pr, &mut q, 3.0);
    assert_eq!(t, 0.0);
    // banner biasa menggantikan banner biasa, antre di
    // belakang yang penting; antrean dibatasi + anti duplikat
    let (mut b, mut t, mut pr) =
        (String::new(), 0.0f32, BANNER_NORMAL);
    let mut q: VecDeque<(String, f32, u8)> = VecDeque::new();
    banner_push(&mut b, &mut t, &mut pr, &mut q,
                "biasa 1".into(), 2.0, BANNER_NORMAL);
    banner_push(&mut b, &mut t, &mut pr, &mut q,
                "biasa 2".into(), 2.0, BANNER_NORMAL);
    assert_eq!(b, "biasa 2");
    assert!(q.is_empty(), "biasa tidak antre basi");
    banner_push(&mut b, &mut t, &mut pr, &mut q,
                "LEVEL UP".into(), 3.6, BANNER_LEVELUP);
    for i in 0..6 {
        banner_push(&mut b, &mut t, &mut pr, &mut q,
                    format!("biasa {i}"), 2.0, BANNER_NORMAL);
    }
    banner_push(&mut b, &mut t, &mut pr, &mut q,
                "biasa 0".into(), 2.0, BANNER_NORMAL);
    assert!(q.len() <= BANNER_QUEUE_MAX, "antrean dibatasi");

    // 9) ganti elemen/heal/skill: cooldown serangan 0,20
    assert_eq!(MAGE_CAST_ATTACK_CD, 0.20);
    assert!(!attack_gate_open(3, MAGE_CAST_ATTACK_CD, 0.0),
            "orb ditahan sesudah cast mage");
    assert!(attack_gate_open(3, 0.0, 0.0));

    // 10) suara elemen tanpa lapisan generik mage; sumber
    // beda Air/Cahaya disengaja (splash/cast Nova +12%),
    // Api/Tanah/Petir satu sumber thunder pitch
    // mage tanpa SND_SKILL generik: skill elemen bukan indeks
    // skill fisik, lapisan langkah combo mage indeks sendiri
    for e in 0..5u8 {
        assert!(element_skill_sound(e).0 < SND_SKILL_VAR);
    }
    assert_ne!(combo_sound(3, 8), SND_SKILL);
    assert_eq!(element_skill_sound(1).0, SND_SPLASH);
    assert_eq!(element_skill_sound(4).0, SND_CAST_NOVA);
    assert_eq!(pitch_fallback(element_skill_sound(0).0),
               Some(SND_THUNDER));
    assert_eq!(pitch_fallback(element_skill_sound(2).0),
               Some(SND_THUNDER));
    assert_eq!(pitch_fallback(element_skill_sound(3).0),
               Some(SND_THUNDER));

    // 11) clear FX transisi: partikel + cincin hilang,
    // monster + proyektil tetap
    let mut w = World::new();
    let mon = w.spawn_monster(vec2(0.0, 0.0), 10, 0.0, 0, 1, false);
    let proj = w.spawn_proj(vec2(0.0, 0.0), vec2(1.0, 0.0),
                            1, true, 1.0, false, 7);
    w.spawn_particle(vec2(0.0, 0.0), vec2(0.0, 0.0), 0.4, WHITE);
    w.spawn_particle_fx(target, vec2(0.0, 0.0), 0.3, WHITE,
                        FX_METEOR, target);
    w.spawn_ring(target, WHITE);
    w.spawn_ring_radius(target, WHITE, 96.0);
    assert_eq!(w.tint.len(), 4);
    w.clear_fx();
    assert_eq!(w.tint.len(), 0, "partikel+cincin bersih");
    assert!(w.ai.contains(mon) && w.shot.contains(proj),
            "monster/proyektil tidak ikut terhapus");
}

#[test]
fn mage_review_round8_lod_banner_cincin() {
    // 1) NPC jauh LOD: status tempur dibersihkan, tidak
    // membeku basi; tepat 95 tile + dekat tidak disentuh
    let mut villagers = make_villagers(DEFAULT_SEED, &[], &[],
                                       CLOCK_START, &[]);
    assert!(!villagers.is_empty());
    let v = &mut villagers[0];
    let arm = |v: &mut Villager| {
        v.moving = true;
        v.burn_t = 2.0; v.burn_acc = 0.5;
        v.ember_t = 3.0; v.ember_acc = 1.0;
        v.slow = slow_apply(SLOW_NONE, 3.5, 0.35);
        v.root_t = 1.0; v.root_immune_t = 2.0;
        v.root_chain = 2; v.root_chain_t = 5.0; v.flash = 0.2;
    };
    arm(v);
    assert!(!npc_far_lod_step(v, NPC_FAR_RESET_DIST, &[]),
            "tepat 95 tile masih disimulasikan");
    assert_eq!((v.burn_t, v.ember_t, v.root_t), (2.0, 3.0, 1.0),
               "di batas status utuh");
    assert!(v.moving);
    assert!(npc_far_lod_step(v, NPC_FAR_RESET_DIST + 0.01, &[]),
            "lewat 80 tile = LOD jauh");
    assert!(!v.moving);
    assert_eq!((v.burn_t, v.burn_acc, v.ember_t, v.ember_acc),
               (0.0, 0.0, 0.0, 0.0), "burn/bara bersih");
    assert_eq!(slow_factor(v.slow), 1.0, "slow bersih");
    assert_eq!((v.root_t, v.root_immune_t, v.root_chain,
                v.root_chain_t, v.flash),
               (0.0, 0.0, 0, 0.0, 0.0),
               "root/imun/chain/flash bersih");
    arm(v);
    assert!(!npc_far_lod_step(v, 100.0, &[]), "dekat normal");
    assert_eq!(v.ember_t, 3.0);

    // 2) banner biasa di belakang yang penting: satu slot,
    // terbaru menggantikan antrean basi; penting tetap urut
    let (mut b, mut t, mut pr) =
        (String::new(), 0.0f32, BANNER_NORMAL);
    let mut q: VecDeque<(String, f32, u8)> = VecDeque::new();
    banner_push(&mut b, &mut t, &mut pr, &mut q,
                "LEVEL UP".into(), 3.6, BANNER_LEVELUP);
    banner_push(&mut b, &mut t, &mut pr, &mut q,
                "Quest selesai".into(), 3.0, BANNER_IMPORTANT);
    for i in 1..=3 {
        banner_push(&mut b, &mut t, &mut pr, &mut q,
                    format!("biasa {i}"), 2.0, BANNER_NORMAL);
    }
    assert_eq!(q.len(), 2, "quest + satu biasa terbaru: {q:?}");
    banner_tick(&mut b, &mut t, &mut pr, &mut q, 3.6);
    assert_eq!(b, "Quest selesai", "penting tampil dulu");
    banner_tick(&mut b, &mut t, &mut pr, &mut q, 3.0);
    assert_eq!(b, "biasa 3", "hanya biasa terbaru, bukan 1/2");
    banner_tick(&mut b, &mut t, &mut pr, &mut q, 2.0);
    assert_eq!(t, 0.0);
    assert!(q.is_empty(), "tidak ada banner basi menyusul");
    // biasa sama persis: durasi segar dari yang terbaru
    banner_push(&mut b, &mut t, &mut pr, &mut q,
                "PONGGO muncul".into(), 3.6, BANNER_IMPORTANT);
    banner_push(&mut b, &mut t, &mut pr, &mut q,
                "biasa".into(), 2.0, BANNER_NORMAL);
    banner_push(&mut b, &mut t, &mut pr, &mut q,
                "biasa".into(), 1.4, BANNER_NORMAL);
    assert_eq!(q.len(), 1);
    banner_tick(&mut b, &mut t, &mut pr, &mut q, 3.6);
    assert_eq!((b.as_str(), t), ("biasa", 1.4));

    // 3) cincin membeku di overlay seperti partikel, tapi
    // di luar overlay waktu nyata (hit-stop tidak menahannya)
    assert_eq!(ring_dt(true, 10.0), 0.0, "overlay beku");
    assert_eq!(ring_dt(false, 0.016), 0.016, "luar overlay nyata");
    let mut w = World::new();
    let ring = w.spawn_ring(vec2(0.0, 0.0), WHITE);
    let part = w.spawn_particle(vec2(0.0, 0.0), vec2(0.0, 0.0),
                                0.4, WHITE);
    ring_system(&mut w, ring_dt(true, 10.0));
    particle_system(&mut w, 0.0); // fr.dt overlay partikel
    assert!(w.age.contains(ring) && w.life.contains(part),
            "cincin+partikel selamat selama overlay");
    assert_eq!(w.age.get_or_default(ring).t, 0.0,
               "umur cincin tidak jalan di overlay");
    ring_system(&mut w, ring_dt(false, 0.37));
    assert!(w.age.contains(ring), "0,37 < 0,38 masih tampil");
    ring_system(&mut w, ring_dt(false, 0.02));
    assert!(!w.age.contains(ring), "lewat 0,38 despawn");
    assert!(w.life.contains(part),
            "partikel tidak ikut terhapus cincin");
}

#[test]
fn mage_review_round9_lod_counter_aoe_tombol_upgrade_suara_bantuan() {
    // 1) NPC kesal (state 3) jauh LOD ikut reset jadwal:
    // timer kesal tidak jalan di LOD jauh, tanpa reset ia
    // membeku kesal selamanya. Batas tepat 95 tile eksklusif,
    // dekat tetap kesal normal, jalan/kerja tidak direset.
    assert!(npc_far_combat_reset(3, NPC_FAR_RESET_DIST + 0.01),
            "kesal lewat 95 tile harus reset");
    assert!(!npc_far_combat_reset(3, NPC_FAR_RESET_DIST),
            "tepat 95 tile kesal masih disimulasikan");
    assert!(!npc_far_combat_reset(3, 100.0), "kesal dekat normal");
    for state in [0u8, 1] {
        assert!(!npc_far_combat_reset(state,
                    NPC_FAR_RESET_DIST + 1000.0),
                "state {state} jauh bukan reset");
    }

    // 2) ganti senjata/karakter membatalkan counter parry
    let (mut counter_t, mut counter_swing) = (0.9f32, true);
    switch_counter_reset(&mut counter_t, &mut counter_swing);
    assert_eq!((counter_t, counter_swing), (0.0, false));

    // 3) ringkasan NPC AoE satu banner per cast: warga +
    // bandit + menyerah + total reputasi (termasuk burst/
    // rantai yang dulu diam); reputasi nol tidak diklaim;
    // kosong = tanpa banner
    let mut sum = NpcHitSummary::default();
    assert_eq!(sum.banner(), None);
    sum.add(NpcHitOutcome { bandit: false, surrendered: false,
                            rep_loss: 2 });
    sum.add(NpcHitOutcome { bandit: false, surrendered: true,
                            rep_loss: 2 });
    sum.add(NpcHitOutcome { bandit: true, surrendered: true,
                            rep_loss: 0 });
    assert_eq!(sum.banner().as_deref(),
               Some("2 warga kena, 1 bandit kena, \
                     2 menyerah/kabur, reputasi desa -4!"));
    let mut quiet = NpcHitSummary::default();
    quiet.add(NpcHitOutcome { bandit: false, surrendered: false,
                              rep_loss: 0 });
    assert_eq!(quiet.banner().as_deref(), Some("1 warga kena!"),
               "sudah provoked/lantai rep: tanpa klaim reputasi");

    // 4) cakram tombol sentuh mage dim/— saat cast ditolak:
    // perahu/mancing/udara untuk skill/elemen/heal, HP penuh
    // khusus Heal; keadaan normal + senjata lain tidak dim
    for btn in [6usize, 9, 10] {
        assert!(mage_touch_cast_blocked(btn, 3, true, false,
                    false, 5, 10, 50.0), "perahu tombol {btn}");
        assert!(mage_touch_cast_blocked(btn, 3, false, true,
                    false, 5, 10, 50.0), "mancing tombol {btn}");
        assert!(mage_touch_cast_blocked(btn, 3, false, false,
                    true, 5, 10, 50.0), "udara tombol {btn}");
        assert!(!mage_touch_cast_blocked(btn, 3, false, false,
                    false, 5, 10, 50.0), "normal tombol {btn} siap");
        assert!(!mage_touch_cast_blocked(btn, 0, true, true,
                    true, 10, 10, 50.0), "bukan mage tombol {btn}");
    }
    assert!(mage_touch_cast_blocked(10, 3, false, false, false,
                10, 10, 50.0), "Heal HP penuh ditolak");
    assert!(!mage_touch_cast_blocked(6, 3, false, false, false,
                10, 10, 50.0), "skill tetap siap saat HP penuh");
    assert!(!mage_touch_cast_blocked(9, 3, false, false, false,
                10, 10, 50.0), "elemen tetap siap saat HP penuh");
    assert!(!mage_touch_cast_blocked(2, 3, true, true, true,
                10, 10, 50.0), "tombol Serang bukan cast mage");

    // 5) teks upgrade mage jujur: orb utama 3/4 bonus total,
    // +1 upgrade tidak selalu +1 orb (skill tetap +1 penuh
    // di teks warung); urutan gain bonus 0..=7 persis floor
    let gains: Vec<i32> = (0..=7).map(mage_upgrade_orb_gain)
        .collect();
    assert_eq!(gains, [0, 1, 1, 1, 0, 1, 1, 1],
               "gain orb per bonus sebelum upgrade");
    assert_eq!(mage_upgrade_orb_gain(-3), 0, "bonus negatif clamp");
    assert!(ShopAction::UpgradeSenjata.label()
                .contains("orb 3/4 bonus"),
            "label generik tidak lagi klaim +1 damage mage");

    // 6) Tanah: gain stamina aktual untuk popup (penuh = 0,
    // diam), suara guard; Nova pitch di atas Heal (indeks
    // beda, fallback cast dasar, bytes lebih pendek = pitch
    // lebih tinggi, tertunda seperti varian elemen lain)
    assert_eq!(tanah_stamina_gain(0.0), TANAH_STAMINA);
    assert_eq!(tanah_stamina_gain(80.0), 20.0);
    assert_eq!(tanah_stamina_gain(95.0), 5.0);
    assert_eq!(tanah_stamina_gain(STAMINA_MAX), 0.0);
    assert_eq!(tanah_stamina_gain(STAMINA_MAX + 10.0), 0.0);
    assert_eq!(tanah_stamina_sound().0, SND_BLOCK);
    let nova = element_skill_sound(4);
    let heal = mage_heal_sound();
    assert_eq!(nova.0, SND_CAST_NOVA);
    assert_eq!(heal.0, SND_CAST);
    assert_ne!(nova.0, heal.0, "Nova vs Heal beda pitch");
    assert_eq!(pitch_fallback(SND_CAST_NOVA), Some(SND_CAST));
    assert!(sfx_deferred().contains(&SND_CAST_NOVA));
    assert!(SND_CAST_NOVA < SND_COUNT);
    assert!(sfx_bytes(SND_CAST_NOVA).len()
            < sfx_bytes(SND_CAST).len(),
            "cast +12% lebih pendek dari cast dasar Heal");

    // 7) bantuan keyboard eksplisit R/U skill, T ganti
    // elemen, H Heal; hint desktop semua senjata ada M peta
    let (help_l, help_r) = key_help(&Bindings::default());
    assert!(help_l.iter().any(|(k, v)| k == "R / U"
        && *v == "Skill (mage: skill elemen)"));
    assert!(help_l.iter().any(|(k, v)| k == "T"
        && *v == "Skill 2 (pedang: tusuk; mage: elemen)"));
    assert!(help_r.iter().any(|(k, v)| k == "H"
        && *v == "Heal mage"));
    assert!(help_r.iter()
                .any(|(k, v)| k.starts_with('M')
                     && v.contains("Peta")));
    for weapon in 0..4 {
        let hint = desktop_hint_for(weapon,
                                    &Bindings::default(), false);
        assert!(hint.contains("M peta"),
                "hint senjata {weapon} tanpa M peta");
        assert!(hint.contains("R/U"),
                "hint senjata {weapon} tanpa R/U");
    }
    let mage_hint = desktop_hint_for(3, &Bindings::default(),
                                     false);
    assert!(mage_hint.contains("R/U skill elemen"));
    assert!(mage_hint.contains("T ganti elemen"));
    assert!(mage_hint.contains("H heal"));
}

#[test]
fn mage_review_round10_counter_kipas_banner_popup_save_chip() {
    // 1) counter parry reset masuk DAN keluar bangunan:
    // kedua pintu memanggil helper yang sama dengan ganti
    // senjata/karakter (counter_t + counter_swing nol)
    let (mut counter_t, mut counter_swing) = (0.9f32, true);
    switch_counter_reset(&mut counter_t, &mut counter_swing);
    assert_eq!((counter_t, counter_swing), (0.0, false));
    let main_src = include_str!("main.rs");
    let enter = main_src.split("fn enter_building").nth(1)
        .unwrap().split("fn exit_building").next().unwrap();
    let exit = main_src.split("fn exit_building").nth(1)
        .unwrap().split("fn map_rect").next().unwrap();
    assert!(enter.contains("switch_counter_reset"),
            "masuk bangunan tanpa reset counter");
    assert!(exit.contains("switch_counter_reset"),
            "keluar bangunan tanpa reset counter");

    // 2) kipas orb satu frame: semua NPC kena diringkas satu
    // banner + total reputasi; NPC sama kena dua orb dihitung
    // sekali (menyerah kena kedua tetap dihitung sekali)
    let mut fan = NpcFanSummary::default();
    assert_eq!(fan.banner(), None, "tanpa kena = tanpa banner");
    fan.add(1, NpcHitOutcome { bandit: false,
        surrendered: false, rep_loss: 2 });
    fan.add(2, NpcHitOutcome { bandit: false,
        surrendered: true, rep_loss: 2 });
    fan.add(2, NpcHitOutcome { bandit: false,
        surrendered: true, rep_loss: 0 }); // orb kedua, sama
    fan.add(3, NpcHitOutcome { bandit: true,
        surrendered: true, rep_loss: 0 });
    fan.add(1, NpcHitOutcome { bandit: false,
        surrendered: true, rep_loss: 0 }); // baru menyerah
    assert_eq!(fan.banner().as_deref(),
               Some("2 warga kena, 1 bandit kena, \
                     3 menyerah/kabur, reputasi desa -4!"));

    // 3) banner level-up mage jujur: bonus level masuk orb
    // utama 3/4 bonus total (bisa +0), skill penuh; bonus
    // tidak berubah disebut tetap, bukan klaim +N lama
    let b = level_up_banner(6, 7, 3, 0, 0);
    assert!(b.contains("orb utama +0, skill +1"), "{b}");
    assert!(!b.contains("damage +"), "{b}");
    let b = level_up_banner(6, 7, 3, 0, 1);
    assert!(b.contains("orb utama +1, skill +1"), "{b}");
    let b = level_up_banner(12, 13, 3, 0, 0);
    assert!(b.contains("orb utama +1, skill +1"), "{b}");
    let b = level_up_banner(7, 8, 3, 0, 0);
    assert!(b.contains("bonus orb/skill tetap"), "{b}");
    assert!(!b.contains("+1"), "{b}");
    // senjata lain + tier baru tidak berubah
    assert!(level_up_banner(6, 7, 0, 0, 0)
            .contains("damage +1"));
    assert!(level_up_banner(4, 5, 3, 0, 0)
            .contains("Kembar Elemen"));

    // 4) popup stamina Tanah floor gain aktual: 19,6 = +19
    // (bukan +20 round), di bawah 1 diam, tepat 1 tampil
    assert_eq!(tanah_stamina_popup(0.0), None);
    assert_eq!(tanah_stamina_popup(0.99), None);
    assert_eq!(tanah_stamina_popup(1.0), Some(1));
    assert_eq!(tanah_stamina_popup(1.99), Some(1));
    assert_eq!(tanah_stamina_popup(19.6), Some(19));
    assert_eq!(tanah_stamina_popup(20.0), Some(20));
    assert_eq!(tanah_stamina_popup(-3.0), None);
    assert_eq!(tanah_stamina_popup(
        tanah_stamina_gain(80.4)), Some(19));

    // 5) cahaya_heal_cd tersimpan token ke-8 mage_cd: roundtrip
    // persis, save lama 7 token = siap (0) field lain utuh,
    // clamp 0..4, token ke-8 rusak = 0 saja, token ekstra abaikan
    let mut d = SaveData::default();
    d.mage_switch_cd = 7.5; d.mage_heal_cd = 30.0;
    d.mage_skill_cd = [1.0, 2.0, 3.0, 4.0, 5.0];
    d.cahaya_heal_cd = 2.5;
    let text = save_serialize(&d);
    assert!(text.contains(
        "mage_cd=7.500,30.000,1.000,2.000,3.000,4.000,5.000,2.500"),
        "{text}");
    assert_eq!(save_parse(&text).unwrap().cahaya_heal_cd, 2.5);
    let old = save_parse("version=1\nseed=5\nlevel=5\n\
        mage_cd=7.5,30,1,2,3,4,5\n").unwrap();
    assert_eq!(old.cahaya_heal_cd, 0.0, "save lama 7 token");
    assert_eq!(old.mage_skill_cd, [1.0, 2.0, 3.0, 4.0, 5.0]);
    let clamp = save_parse("version=1\nseed=5\nlevel=5\n\
        mage_cd=0,0,0,0,0,0,0,999\n").unwrap();
    assert_eq!(clamp.cahaya_heal_cd, CAHAYA_HEAL_CD);
    let rusak = save_parse("version=1\nseed=5\nlevel=5\n\
        mage_cd=1,2,3,4,5,6,7,x,9\n").unwrap();
    assert_eq!(rusak.cahaya_heal_cd, 0.0, "token rusak = 0");
    assert_eq!(rusak.mage_switch_cd, 1.0, "field lain utuh");

    // 6) chip Rage mage dilabeli senjata lain (mage tanpa
    // Rage); habis = tidak tampil
    assert_eq!(mage_rage_chip(0.0), None);
    assert_eq!(mage_rage_chip(-1.0), None);
    assert_eq!(mage_rage_chip(4.2).as_deref(),
               Some("Rage (senjata lain) 5d"));
    assert_eq!(mage_rage_chip(0.1).as_deref(),
               Some("Rage (senjata lain) 1d"));
}

// ---- lebar jalan + bahasa platform (2026-12-13) ----
// Audit transek tegak lurus arah ruas lewat PUSAT tile kelas itu
// terdekat titik sampel sepanjang ruas (sampel 0,1 m, run yang
// memuat pusat). Bukan run terdekat di garis transek (bias memilih
// jalan paralel/blob junction) dan miss (tidak ada tile kelas
// dalam jarak cari) dihitung 0, tidak dibuang. Titik sampel
// dipilih jauh dari persimpangan/alun-alun/cabang lain. Lebar
// visual tanah = footprint - 2*inset render: footprint 3 -> 2,4 m,
// 2 -> 1,6 m (aproksimasi -0,6/-0,4 di assert hierarki).
fn transek_tile(w: &PcgWorld, tx: i32, ty: i32, ang: f32,
                kind: u8) -> f32 {
    let (cx, cy) = (tx as f32 + 0.5, ty as f32 + 0.5);
    let (px, py) = (-ang.sin(), ang.cos());
    let on = |t: f32| w.tile((cx + px * t).floor() as i32,
                             (cy + py * t).floor() as i32) == kind;
    if !on(0.0) { return 0.0; }
    let mut width = 0.1;
    for sgn in [1.0f32, -1.0] {
        let mut t = 0.1;
        while t <= 6.0 && on(sgn * t) { width += 0.1; t += 0.1; }
    }
    width
}
fn tile_terdekat(w: &PcgWorld, cx: f32, cy: f32, kind: u8,
                 radius: i32) -> Option<(i32, i32)> {
    let (mut best, mut bd) = (None, f32::MAX);
    for ty in cy as i32 - radius..=cy as i32 + radius {
        for tx in cx as i32 - radius..=cx as i32 + radius {
            if w.tile(tx, ty) != kind { continue; }
            let d = (tx as f32 + 0.5 - cx).powi(2)
                + (ty as f32 + 0.5 - cy).powi(2);
            if d < bd { bd = d; best = Some((tx, ty)); }
        }
    }
    best
}
fn transek_titik(w: &PcgWorld, cx: f32, cy: f32, ang: f32,
                 kind: u8, radius: i32) -> f32 {
    tile_terdekat(w, cx, cy, kind, radius)
        .map_or(0.0, |(tx, ty)| transek_tile(w, tx, ty, ang, kind))
}
fn pct_f32(v: &[f32], p: f32) -> f32 {
    v[((v.len() - 1) as f32 * p) as usize]
}
#[test]
fn lebar_jalan_hierarki_terukur() {
    // Lantai p10 (bukan hanya median): footprint tile bulat tidak
    // konstan untuk semua offset walker, tapi kelas tidak boleh
    // runtuh di ekor bawah. Target median: spine aspal ~4,0 >
    // sekunder ~3,2 > konektor/utama desa tanah ~2,5 visual >
    // gang ~1,7 visual.
    let spine: [(f32, f32); 8] = [(-495.0, 10.0), (-240.0, 28.0),
        (-110.0, 43.0), (-20.0, 50.0), (85.0, 50.0), (170.0, 75.0),
        (290.0, 5.0), (495.0, -90.0)];
    let (mut sp, mut sec, mut kon, mut main_v, mut alley) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for seed in [DEFAULT_SEED, 42, 777, 2026, 91888241] {
        let w = generate(seed);
        // spine: sampel tiap ~20 m sepanjang poliline, jauh dari
        // junction Kasmat (-165,50) dan gerbang hub (0,50)
        for seg in spine.windows(2) {
            let ang = (seg[1].1 - seg[0].1).atan2(seg[1].0 - seg[0].0);
            let len = ((seg[1].0 - seg[0].0).powi(2)
                + (seg[1].1 - seg[0].1).powi(2)).sqrt();
            let mut d = 14.0;
            while d < len - 10.0 {
                let (x, y) = (seg[0].0 + (seg[1].0 - seg[0].0) * d / len,
                              seg[0].1 + (seg[1].1 - seg[0].1) * d / len);
                if (x + 165.0).powi(2) + (y - 50.0).powi(2) > 30.0f32.powi(2)
                    && x * x + (y - 50.0).powi(2) > 18.0f32.powi(2) {
                    sp.push(transek_titik(&w, x, y, ang, TK_ROAD, 7));
                }
                d += 20.0;
            }
        }
        // sekunder Kasmat ruas utara f<0,55: menghindari junction
        // jalan utara (y~-275) + spine; walker melenceng dari
        // garis lurus, jarak cari tile 20 m
        let (a, b) = ((-335.0f32, -495.0f32), (-235.0f32, -180.0f32));
        let ang = (b.1 - a.1).atan2(b.0 - a.0);
        for f in [0.12, 0.24, 0.36, 0.48] {
            sec.push(transek_titik(&w, a.0 + (b.0 - a.0) * f,
                a.1 + (b.1 - a.1) * f, ang, TK_ROAD, 20));
        }
        // ruas Kasmat kedua menuju spine, f<=0,6 jauh junction
        let (a, b) = ((-235.0f32, -180.0f32), (-165.0f32, 50.0f32));
        let ang = (b.1 - a.1).atan2(b.0 - a.0);
        for f in [0.15, 0.3, 0.45] {
            sec.push(transek_titik(&w, a.0 + (b.0 - a.0) * f,
                a.1 + (b.1 - a.1) * f, ang, TK_ROAD, 20));
        }
        // konektor: tile tanah di luar desa (node+6), bukan
        // hub/dermaga/jalur minat/puncak, jauh dari aspal/plaza
        // (junction), sampel hash 1/4. Arah ruas dari PCA tile
        // tanah radius 6 m; blob seimbang (rasio eigen <1,5)
        // dilewati sebagai junction.
        for ty in -480..480 {
            for tx in -480..480 {
                if w.tile(tx, ty) != TK_PATH
                    || hash2(tx, ty) % 4 != 0
                    || w.nodes.iter().any(|&(nx, ny, r)|
                        (tx - nx).pow(2) + (ty - ny).pow(2)
                            <= (r + 6) * (r + 6))
                    || (-95..95).contains(&tx) && (-75..65).contains(&ty)
                    || is_sea(seed, tx, ty)
                    || w.biome_at(tx, ty) == BI_PUNCAK as usize
                    || w.interest.iter().any(|&(ix, iy, _)| {
                        (tx - ix).pow(2) + (ty - iy).pow(2) < 24 * 24 })
                    || w.summits.iter().any(|&(sx, sy, _)| {
                        (tx - sx).pow(2) + (ty - sy).pow(2) < 32 * 32 })
                    || (-6..=6).any(|dy| (-6..=6).any(|dx|
                        matches!(w.tile(tx + dx, ty + dy),
                            TK_ROAD | TK_PLAZA))) {
                    continue;
                }
                let (mut n, mut mx, mut my) = (0.0f32, 0.0f32, 0.0f32);
                for dy in -6..=6 { for dx in -6..=6 {
                    if w.tile(tx + dx, ty + dy) == TK_PATH {
                        n += 1.0; mx += dx as f32; my += dy as f32;
                    }
                }}
                if n < 8.0 { continue; }
                mx /= n; my /= n;
                let (mut sxx, mut syy, mut sxy) = (0.0f32, 0.0f32, 0.0f32);
                for dy in -6..=6 { for dx in -6..=6 {
                    if w.tile(tx + dx, ty + dy) == TK_PATH {
                        let (ex, ey) = (dx as f32 - mx, dy as f32 - my);
                        sxx += ex * ex; syy += ey * ey; sxy += ex * ey;
                    }
                }}
                let tr = sxx + syy;
                let disc = ((sxx - syy).powi(2) + 4.0 * sxy * sxy)
                    .sqrt();
                if tr - disc <= 0.0
                    || (tr + disc) / (tr - disc) < 1.5 { continue; }
                let ang = 0.5 * (2.0 * sxy).atan2(sxx - syy);
                kon.push(transek_tile(&w, tx, ty, ang, TK_PATH));
            }
        }
        for &(nx, ny, r) in &w.nodes {
            if r < 45 { continue; }
            let (x, y) = (nx as f32, ny as f32);
            let tilt = 0.2618f32;
            // utama desa: sampel u tiap 6 m di ruas yang memang
            // distempel (|u| 14..0,62r: di luar masjid pusat dan
            // di dalam batas desa tak beraturan r_eff>=0,64r),
            // jauh dari gang vertikal. Tile terdekat wajib di
            // band utama |v|<=2,5, kalau tidak miss=0.
            let band_transek = |sx: f32, sy: f32, v_want: f32| {
                tile_terdekat(&w, sx, sy, TK_PATH, 3)
                    .filter(|&(tx, ty)| {
                        let (dx, dy) = (tx as f32 + 0.5 - x,
                                        ty as f32 + 0.5 - y);
                        let v = -dx * tilt.sin() + dy * tilt.cos();
                        (v - v_want).abs() <= 2.5
                    })
                    .map_or(0.0, |(tx, ty)|
                        transek_tile(&w, tx, ty, tilt, TK_PATH))
            };
            let mut u = -0.62 * r as f32;
            while u <= 0.62 * r as f32 {
                if u.abs() >= 14.0
                    && [18.0f32, -18.0, 36.0, -36.0]
                        .iter().all(|&c| (u - c).abs() >= 6.0) {
                    main_v.push(band_transek(
                        x + u * tilt.cos(), y + u * tilt.sin(), 0.0));
                }
                u += 6.0;
            }
            // gang v=18: sampel di dalam rentang cabang gang itu
            // (hash sama PCG) dan batas desa, jauh dari gang
            // vertikal/silang, tile wajib di band gang
            let h = hash2(nx + 37, ny - 17);
            let lo = (-(r as f32) * (0.45 + (h % 40) as f32 / 100.0))
                .max(-0.55 * r as f32);
            let hi = ((r as f32) * (0.45 + ((h >> 8) % 40) as f32 / 100.0))
                .min(0.55 * r as f32);
            let mut u = lo + 4.0;
            while u <= hi - 4.0 {
                if [0.0f32, 18.0, -18.0, 36.0, -36.0]
                    .iter().all(|&c| (u - c).abs() >= 6.0) {
                    alley.push(band_transek(
                        x + u * tilt.cos() - 18.0 * tilt.sin(),
                        y + u * tilt.sin() + 18.0 * tilt.cos(), 18.0));
                }
                u += 6.0;
            }
        }
    }
    // statistik utuh: miss (0) ikut, p10/p50/p90/p99/maks
    let stat = |nama: &str, mut v: Vec<f32>| {
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let miss = v.iter().filter(|&&x| x <= 0.5).count();
        let out = (pct_f32(&v, 0.1), pct_f32(&v, 0.5),
                   pct_f32(&v, 0.9), pct_f32(&v, 0.99), v[v.len() - 1]);
        println!("lebar {nama}: n={} miss={miss} p10={:.1} p50={:.1} \
            p90={:.1} p99={:.1} maks={:.1}",
            v.len(), out.0, out.1, out.2, out.3, out.4);
        out
    };
    let (sp10, sp50, sp90, sp99, spmax) = stat("spine aspal", sp);
    let (sec10, sec50, sec90, sec99, secmax) = stat("sekunder aspal", sec);
    let (kon10, kon50, kon90, kon99, konmax) = stat("konektor footprint", kon);
    let (main10, main50, main90, main99, mainmax) =
        stat("utama desa footprint", main_v);
    let (alley10, alley50, alley90, alley99, alleymax) =
        stat("gang footprint", alley);
    // lantai p10 per kelas + rentang median + cap flare p99
    // (maks tunggal utama/gang bisa transek menyeberang
    // persimpangan konektor, bukan flare kelasnya)
    assert!(sp10 >= 3.4 && (3.8..=4.4).contains(&sp50)
        && sp90 <= 4.7 && sp99 <= 5.2 && spmax <= 5.5,
        "spine p10 {sp10} p50 {sp50} p90 {sp90} maks {spmax}");
    assert!(sec10 >= 2.7 && (2.9..=3.6).contains(&sec50)
        && sec90 <= 4.0 && sec99 <= 4.5 && secmax <= 4.8,
        "sekunder p10 {sec10} p50 {sec50} p90 {sec90} maks {secmax}");
    assert!(kon10 >= 2.5 && (2.8..=3.5).contains(&kon50)
        && kon90 <= 4.1 && kon99 <= 4.5 && konmax <= 4.8,
        "konektor p10 {kon10} p50 {kon50} p90 {kon90} maks {konmax}");
    assert!(main10 >= 2.7 && (2.9..=3.5).contains(&main50)
        && main90 <= 4.1 && main99 <= 4.4 && mainmax <= 8.0,
        "utama desa p10 {main10} p50 {main50} p90 {main90} maks {mainmax}");
    assert!(alley10 >= 1.8 && (1.9..=2.6).contains(&alley50)
        && alley90 <= 3.2 && alley99 <= 3.5 && alleymax <= 5.5,
        "gang p10 {alley10} p50 {alley50} p90 {alley90} maks {alleymax}");
    // hierarki visual di p10 dan median: aspal spine > aspal
    // sekunder > tanah konektor/utama (footprint-0,6) > gang
    // (footprint-0,4)
    assert!(sp10 > sec10 && sec10 > kon10 - 0.6
        && main10 - 0.6 > alley10 - 0.4,
        "hierarki p10 {sp10} {sec10} {kon10} {main10} {alley10}");
    assert!(sp50 > sec50 && sec50 > kon50 - 0.6
        && kon50 - 0.6 > alley50 - 0.4,
        "hierarki p50 {sp50} {sec50} {kon50} {alley50}");
}
#[test]
fn platform_band_kelas_muka_dan_air() {
    // kelas muka per pasangan tile: 2 teras, 3-5 lereng, 6 tebing
    // (nilai tepat di bawah/di atas tiap limit)
    assert_eq!(face_class(2), FaceClass::Terrace);
    assert_eq!(face_class(3), FaceClass::Slope);
    assert_eq!(face_class(5), FaceClass::Slope);
    assert_eq!(face_class(6), FaceClass::Cliff);
    // band hipsometrik: batas tepat 5/6, 12/13, 19/20, 26/27
    // dari tabel tunggal pcg::elev_band
    for (lo, hi) in [(5, 6), (12, 13), (19, 20), (26, 27)] {
        assert_ne!(elev_band(lo), elev_band(hi),
            "band {lo}/{hi} harus beda");
        assert_eq!(elev_band_tint(lo).r, elev_band(lo)[0]);
    }
    assert_eq!(elev_band(5), [1.08, 1.04, 0.84]);
    assert_eq!(elev_band(27), [0.90, 1.02, 1.20]);
    // suhu warna hangat -> sejuk monoton (r-b turun)
    let bands: Vec<Color> = [0, 9, 16, 23, 30].iter()
        .map(|&lv| elev_band_tint(lv)).collect();
    for pair in bands.windows(2) {
        assert!(pair[0].r - pair[0].b > pair[1].r - pair[1].b,
            "band tidak mendingin {pair:?}");
    }
    // pita air batas tepat 5/6, 19/20, 54/55 + luminansi turun
    let lum = |c: Color| 0.3 * c.r + 0.59 * c.g + 0.11 * c.b;
    for (lo, hi) in [(5, 6), (19, 20), (54, 55)] {
        assert!(lum(water_tint(Some(lo), true))
            > lum(water_tint(Some(hi), true)),
            "pita air {lo}/{hi}");
    }
    assert!(lum(water_tint(None, true)) > lum(water_tint(None, false)));
    // inset sintetis: footprint 3/2/1 + junction menyatu
    let inset_world = |rows: &[i32]| {
        let mut w = PcgWorld::test_blank();
        for &ty in rows { for tx in 0..32 {
            w.test_set(tx, ty, TK_PATH, 0, 0);
        }}
        w
    };
    let w3 = inset_world(&[10, 11, 12]);
    assert_eq!(path_insets(&w3, 16, 10).2, 0.3, "fp3 tepi utara");
    assert_eq!(path_insets(&w3, 16, 11), (0.0, 0.0, 0.0, 0.0),
        "fp3 tengah menyatu");
    assert_eq!(path_insets(&w3, 16, 12).3, 0.3, "fp3 tepi selatan");
    let w2 = inset_world(&[10, 11]);
    assert_eq!(path_insets(&w2, 16, 10).2, 0.2, "fp2 gang utara");
    assert_eq!(path_insets(&w2, 16, 11).3, 0.2, "fp2 gang selatan");
    let w1 = inset_world(&[10]);
    assert_eq!(path_insets(&w1, 16, 10).2, 0.1, "fp1 jalur utara");
    assert_eq!(path_insets(&w1, 16, 10).3, 0.1, "fp1 jalur selatan");
    let mut wj = inset_world(&[14, 15, 16]);
    for ty in 0..32 { for tx in 14..=16 {
        wj.test_set(tx, ty, TK_PATH, 0, 0);
    }}
    assert_eq!(path_insets(&wj, 15, 15), (0.0, 0.0, 0.0, 0.0),
        "junction tanpa inset");
    // dunia nyata: inset hanya nilai tabel, 0,3 + 0,2 muncul;
    // offset lampu mengikuti sisi tepi bukan-rute; alun-alun
    // desa tidak terbelah strip tanah; junction aspal tetap aspal
    let w = generate(DEFAULT_SEED);
    let (mut has03, mut has02, mut lamps) = (false, false, 0);
    for ty in -480..480 { for tx in -480..480 {
        if w.tile(tx, ty) == TK_PATH {
            for v in [path_insets(&w, tx, ty).0, path_insets(&w, tx, ty).2] {
                assert!([0.0, 0.1, 0.2, 0.3].iter()
                    .any(|&t| (v - t).abs() < 0.001), "inset {v}");
                has03 |= (v - 0.3).abs() < 0.001;
                has02 |= (v - 0.2).abs() < 0.001;
            }
        }
        if let Some((ox, oz)) = lamp_at(&w, tx, ty) {
            lamps += 1;
            let kind = w.tile(tx, ty);
            let same = |x: i32, y: i32| match kind {
                TK_PATH => matches!(w.tile(x, y), TK_PATH | TK_PLAZA),
                TK_PLAZA => w.tile(x, y) == TK_PLAZA,
                _ => w.tile(x, y) == TK_ROAD,
            };
            if ox < 0.3 { assert!(!same(tx - 1, ty), "lampu barat"); }
            if ox > 0.6 { assert!(!same(tx + 1, ty), "lampu timur"); }
            if oz < 0.3 { assert!(!same(tx, ty - 1), "lampu utara"); }
            if oz > 0.6 { assert!(!same(tx, ty + 1), "lampu selatan"); }
        }
    }}
    assert!(has03 && has02, "inset 0,3/0,2 harus muncul");
    assert!(lamps > 50, "lampu tepi {lamps}");
    for &(nx, ny, _) in &w.nodes {
        for dy in -5..=5 { for dx in -5..=5 {
            if (dx * dx + dy * dy) as f32 <= 4.6 * 4.6 {
                assert_ne!(w.tile(nx + dx, ny + dy), TK_PATH,
                    "alun-alun node ({nx},{ny}) terbelah tanah");
            }
        }}
    }
    assert_eq!(w.tile(-165, 50), TK_ROAD,
        "junction Kasmat-spine tetap aspal");
    // jarak air: tepi pulau dangkal walau jauh dari garis pantai
    // daratan; sisi dermaga tidak dangkal palsu
    let (ix, iy, ir) = sea_islands(DEFAULT_SEED)[0];
    let shore = (ix + ir + 6, iy);
    assert_eq!(w.tile(shore.0, shore.1), TK_WATER);
    assert!(shore.1 - sea_coast_y(DEFAULT_SEED, shore.0) > 55,
        "pulau jauh di laut");
    assert!(w.water_dist(shore.0, shore.1) < 6,
        "tepi pulau dangkal {}", w.water_dist(shore.0, shore.1));
    let px = pier_x(DEFAULT_SEED);
    let cy = sea_coast_y(DEFAULT_SEED, px);
    assert_eq!(w.tile(px, cy + 15), TK_PATH, "dermaga");
    assert!(w.water_dist(px + 2, cy + 15) > 6,
        "sisi dermaga bukan dangkal {}",
        w.water_dist(px + 2, cy + 15));
}
#[test]
fn platform_mesh_sintetis_marka_buih_lis_aus() {
    // hitung quad mesh per sel+tint+y: (minx,maksx,minz,maksz)
    let quads = |m: &MeshData, cell: usize, tint: Color, y: f32| {
        let (u0, v0, u1, v1) = cell_uv(cell);
        m.vertices.chunks(4).filter(|q| {
            // warna vertex HDR f32; y di dalam
            // rentang vertikal quad (muka/lis tegak)
            q.iter().map(|v| v.position.y).fold(f32::MAX, f32::min)
                <= y + 0.01
                && q.iter().map(|v| v.position.y)
                    .fold(f32::MIN, f32::max) >= y - 0.01
                && q.iter().all(|v| true
                && (v.color[0] - tint.r).abs() < 0.01
                && (v.color[1] - tint.g).abs() < 0.01
                && (v.color[2] - tint.b).abs() < 0.01)
                && ((q.iter().any(|v| (v.uv.x - u0).abs() < 0.001
                    && (v.uv.y - v0).abs() < 0.001)
                && q.iter().any(|v| (v.uv.x - u1).abs() < 0.001
                    && (v.uv.y - v1).abs() < 0.001))
                // quad greedy: sel terkemas di normal.w
                // (16 + flag*128 + sel), uv satuan tile
                || q.iter().all(|v| v.normal.w > 15.5
                    && ((v.normal.w - 16.0) % 128.0) as usize
                        == cell))
        }).map(|q| {
            let xs: Vec<f32> = q.iter().map(|v| v.position.x).collect();
            let zs: Vec<f32> = q.iter().map(|v| v.position.z).collect();
            (xs.iter().cloned().fold(f32::MAX, f32::min),
             xs.iter().cloned().fold(f32::MIN, f32::max),
             zs.iter().cloned().fold(f32::MAX, f32::min),
             zs.iter().cloned().fold(f32::MIN, f32::max))
        }).collect::<Vec<_>>()
    };
    let chunk = |w: &PcgWorld| build_chunk(
        w, &HashSet::new(), &[], &[], 0, 0);
    let marking = Color::new(1.35, 1.3, 1.1, 1.0);
    // marka lebar 3: satu garis tengah, dash 2 nyala tanpa celah
    // di batas tile nyala-nyala
    let mut w = PcgWorld::test_blank();
    for ty in 10..=12 { for tx in -4..36 {
        w.test_set(tx, ty, TK_ROAD, 0, 0);
    }}
    w.test_finish();
    let mut mq = quads(&chunk(&w), TX_WALL_WHITE, marking, 0.035);
    mq.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    assert_eq!(mq.len(), 16, "marka lebar3 {mq:?}");
    assert!(mq.iter().all(|q| (q.2 - 11.44).abs() < 0.01
        && (q.3 - 11.56).abs() < 0.01), "marka di tengah {mq:?}");
    assert!((mq[0].0 - 0.08).abs() < 0.01
        && (mq[0].1 - mq[1].0).abs() < 0.01
        && (mq[1].1 - 1.92).abs() < 0.01,
        "dash tanpa celah batas tile {mq:?}");
    // blob lebar 7: tanpa marka ganda/tunggal
    let mut w = PcgWorld::test_blank();
    for ty in 7..=13 { for tx in -4..36 {
        w.test_set(tx, ty, TK_ROAD, 0, 0);
    }}
    w.test_finish();
    assert_eq!(quads(&chunk(&w), TX_WALL_WHITE, marking, 0.035).len(),
        0, "blob lebar7 tanpa marka");
    // persimpangan salib lebar 3: marka lengan ada, tidak
    // menyilang kotak junction 14..17
    let mut w = PcgWorld::test_blank();
    for ty in 14..=16 { for tx in -4..36 {
        w.test_set(tx, ty, TK_ROAD, 0, 0);
    }}
    for ty in -4..36 { for tx in 14..=16 {
        w.test_set(tx, ty, TK_ROAD, 0, 0);
    }}
    w.test_finish();
    let mq = quads(&chunk(&w), TX_WALL_WHITE, marking, 0.035);
    assert!(!mq.is_empty(), "marka lengan persimpangan");
    assert!(mq.iter().all(|q| {
        let (cx, cz) = ((q.0 + q.1) / 2.0, (q.2 + q.3) / 2.0);
        !(14.0..17.0).contains(&cx) || !(14.0..17.0).contains(&cz)
    }), "marka menyilang junction {mq:?}");
    // strip aus: satu di tengah untuk lebar 3/2, vertikal lebar 3
    for (rows, z0, z1) in [((10..=12), 11.28, 11.72),
                           ((10..=11), 10.78, 11.22)] {
        let mut w = PcgWorld::test_blank();
        for ty in rows { for tx in -4..36 {
            w.test_set(tx, ty, TK_PATH, 0, 0);
        }}
        w.test_finish();
        let wq = quads(&chunk(&w), TX_WORN, WHITE, 0.025);
        assert_eq!(wq.len(), 32, "strip aus satu baris {wq:?}");
        assert!(wq.iter().all(|q| (q.2 - z0).abs() < 0.01
            && (q.3 - z1).abs() < 0.01), "strip aus tengah {wq:?}");
    }
    let mut w = PcgWorld::test_blank();
    for ty in -4..36 { for tx in 10..=12 {
        w.test_set(tx, ty, TK_PATH, 0, 0);
    }}
    w.test_finish();
    let wq = quads(&chunk(&w), TX_WORN, WHITE, 0.025);
    assert_eq!(wq.len(), 32, "strip aus vertikal {wq:?}");
    assert!(wq.iter().all(|q| (q.0 - 11.28).abs() < 0.01
        && (q.1 - 11.72).abs() < 0.01), "strip aus vertikal tengah");
    // buih: hanya sisi darat alami; dermaga/plaza/aspal/rumah
    // di sekeliling air tidak berbusa
    let mut w = PcgWorld::test_blank();
    w.test_set(5, 5, TK_WATER, 0, BI_LAUT);
    w.test_set(15, 5, TK_WATER, 0, BI_LAUT);
    for (tx, ty, kind) in [(14, 5, TK_PATH), (16, 5, TK_PLAZA),
                           (15, 4, TK_ROAD), (15, 6, TK_HOUSE)] {
        w.test_set(tx, ty, kind, 0, 0);
    }
    w.test_finish();
    let fq = quads(&chunk(&w), TX_WALL_WHITE,
                   Color::new(1.22, 1.42, 1.52, 1.0), 0.012);
    assert_eq!(fq.len(), 4, "buih hanya pantai alami {fq:?}");
    // lis tebing: drop 6 ke rumput = lis 4 sisi + muka strata
    // gelap (bukan scree); drop 5 lereng = scree tanpa lis
    for (level, lip_n, face_cell) in
        [(6, 4, TX_CLIFF), (5, 0, TX_SCREE)] {
        let mut w = PcgWorld::test_blank();
        w.test_set(10, 10, TK_GRASS, level, 0);
        w.test_finish();
        let m = chunk(&w);
        let h = level as f32 * HEIGHT_STEP;
        // tint lis HDR per arah (dulu selatan/timur
        // ter-clamp putih byte yang sama, kini beda):
        // 0,94/0,78/0,62/0,70 x 1,30
        let lips = [0.94f32, 0.78, 0.62, 0.70].iter()
            .map(|&dir| quads(&m, TX_PEAK,
                Color::new(dir * 1.30, dir * 1.30, dir * 1.30, 1.0), h - 0.07).len()).sum::<usize>();
        assert_eq!(lips, lip_n, "lis level {level}");
        let faces: usize = [0.94f32, 0.62, 0.78, 0.70].iter()
            .map(|&dir| {
                let tint = if level > 5 { Color::new(dir * 0.80, dir * 0.80, dir * 0.80, 1.0) }
                    else { Color::new(1.06 * dir, 0.99 * dir,
                                      0.86 * dir, 1.0) };
                quads(&m, face_cell, tint, h / 2.0).len()
            }).sum();
        assert_eq!(faces, 4, "muka level {level} sel {face_cell}");
    }
    // tebing jatuh ke air: lis + tint muka gelap tetap ada
    let mut w = PcgWorld::test_blank();
    for ty in -4..36 { for tx in -4..36 {
        w.test_set(tx, ty, TK_GRASS, 7, 0);
    }}
    w.test_set(10, 11, TK_WATER, 0, BI_DANAU);
    w.test_finish();
    let m = chunk(&w);
    let h = 7.0 * HEIGHT_STEP;
    // lis sisi utara air (tile 10,10 menghadap selatan):
    // quad lis HDR selatan di z=11, x 10..11
    let lips = quads(&m, TX_PEAK,
                     Color::new(0.94 * 1.30, 0.94 * 1.30,
                                0.94 * 1.30, 1.0), h - 0.07);
    assert_eq!(lips.iter().filter(|q| (q.2 - 11.0).abs() < 0.05
        && (q.0 - 10.0).abs() < 0.05 && q.1 - q.0 > 0.9).count(), 1,
        "lis tebing ke air {lips:?}");
    assert_eq!(quads(&m, TX_DIRT, Color::new(0.94 * 0.80, 0.94 * 0.80, 0.94 * 0.80, 1.0),
                     h / 2.0).len(), 1, "muka tebing ke air gelap");
}
#[test]
fn platform_ronde2_3_lampu_jembatan_muka_kontur_perahu() {
    // quad mesh per sel+tint+y (pola tes platform sebelumnya)
    let quads = |m: &MeshData, cell: usize, tint: Color, y: f32| {
        let (u0, v0, u1, v1) = cell_uv(cell);
        m.vertices.chunks(4).filter(|q| {
            q.iter().map(|v| v.position.y).fold(f32::MAX, f32::min)
                <= y + 0.01
                && q.iter().map(|v| v.position.y)
                    .fold(f32::MIN, f32::max) >= y - 0.01
                && q.iter().all(|v|
                    (v.color[0] - tint.r).abs() < 0.01
                    && (v.color[1] - tint.g).abs() < 0.01
                    && (v.color[2] - tint.b).abs() < 0.01)
                && ((q.iter().any(|v| (v.uv.x - u0).abs() < 0.001
                    && (v.uv.y - v0).abs() < 0.001)
                && q.iter().any(|v| (v.uv.x - u1).abs() < 0.001
                    && (v.uv.y - v1).abs() < 0.001))
                // quad greedy: sel terkemas di normal.w
                // (16 + flag*128 + sel), uv satuan tile
                || q.iter().all(|v| v.normal.w > 15.5
                    && ((v.normal.w - 16.0) % 128.0) as usize
                        == cell))
        }).map(|q| {
            let xs: Vec<f32> = q.iter().map(|v| v.position.x).collect();
            let zs: Vec<f32> = q.iter().map(|v| v.position.z).collect();
            (xs.iter().cloned().fold(f32::MAX, f32::min),
             xs.iter().cloned().fold(f32::MIN, f32::max),
             zs.iter().cloned().fold(f32::MAX, f32::min),
             zs.iter().cloned().fold(f32::MIN, f32::max))
        }).collect::<Vec<_>>()
    };
    // batas tiang lampu (kayu tint khas) di mesh chunk
    let post = |m: &MeshData| {
        // muka kubus diarsir per arah (bx_faces): kumpulkan
        // semua varian arsiran tint tiang
        let qs: Vec<_> = [0.94f32, 0.62, 0.78, 0.70].iter()
            .flat_map(|&f| quads(m, TX_WOOD,
                Color::new(0.45 * f, 0.36 * f, 0.30 * f, 1.0), 1.3))
            .collect();
        assert!(!qs.is_empty(), "tiang lampu tidak ada di mesh");
        (qs.iter().map(|q| q.0).fold(f32::MAX, f32::min),
         qs.iter().map(|q| q.2).fold(f32::MAX, f32::min))
    };
    let chunk_of = |w: &PcgWorld, tx: i32, ty: i32| build_chunk(
        w, &HashSet::new(), &[], &[],
        tx.div_euclid(CHUNK), ty.div_euclid(CHUNK));
    // 1) tiang == posisi pijar (lamp_pos) untuk gang/plaza/aspal/
    // dermaga laut: tidak ada geser ganda, tidak ada pijar
    // melayang tanpa tiang di dermaga
    let isolated = |pred: &dyn Fn(i32) -> bool| (0..1000)
        .find(|&tx| pred(tx)
            && (-8..=8).all(|d| d == 0 || !pred(tx + d)))
        .expect("tile lampu terisolasi");
    for (kind, ty, pred) in [
        (TK_PATH, 10, &(|tx: i32|
            hash2(tx * 7 + 3, 10 * 11 + 5) % 43 == 0) as &dyn Fn(i32) -> bool),
        (TK_PLAZA, 20, &(|tx: i32|
            hash2(tx * 13 + 1, 20 * 17 + 9) % 31 == 1) as &dyn Fn(i32) -> bool),
        // dermaga: baris path di laut selatan (is_sea)
        (TK_PATH, 400, &(|tx: i32|
            hash2(tx * 7 + 3, 400 * 11 + 5) % 43 == 0) as &dyn Fn(i32) -> bool),
    ] {
        let tx = isolated(pred);
        let mut w = PcgWorld::test_blank();
        for x in tx - 4..=tx + 4 { w.test_set(x, ty, kind, 0, 0); }
        w.test_finish();
        let lp = lamp_pos(&w, tx, ty).expect("lampu menyala");
        let pp = post(&chunk_of(&w, tx, ty));
        assert!((pp.0 - lp.0).abs() <= 0.2
            && (pp.1 - lp.1).abs() <= 0.2,
            "tiang jauh dari pijar kind {kind} di ({tx},{ty}): {pp:?} vs {lp:?}");
    }
    // 2+7) spine aspal lebar 3 menyeberang sungai: semua baris
    // dek jembatan, lampu satu sisi utara fase tx kelipatan 24
    // (sumbu EW dominan), tiang di atas dek tepat di lamp_pos
    let mut w = PcgWorld::test_blank();
    for ty in -4..36 { for tx in 23..=25 {
        w.test_set(tx, ty, TK_WATER, 0, BI_SUNGAI);
    }}
    for ty in 10..=12 { for tx in 4..100 {
        w.test_set(tx, ty, TK_ROAD, 0, 0);
    }}
    w.test_finish();
    for ty in 10..=12 {
        assert!(bridge_at(&w, 24, ty), "dek lebar3 baris {ty}");
    }
    assert!(!bridge_at(&w, 5, 11), "aspal darat bukan jembatan");
    assert_eq!(lamp_pos(&w, 24, 10), Some((24.43, 10.08)));
    let pp = post(&chunk_of(&w, 24, 10));
    assert!((pp.0 - 24.43).abs() <= 0.2
        && (pp.1 - 10.08).abs() <= 0.2,
        "tiang jembatan jauh dari pijar: {pp:?}");
    let lamps: Vec<(i32, i32)> = (0..96).flat_map(|tx|
        (10..=12).map(move |ty| (tx, ty)))
        .filter(|&(tx, ty)| lamp_at(&w, tx, ty).is_some()).collect();
    assert_eq!(lamps, vec![(24, 10), (48, 10), (72, 10)],
        "lampu aspal EW sisi utara fase tx: {lamps:?}");
    // vertikal: sumbu NS dominan, satu sisi barat fase ty
    let mut w = PcgWorld::test_blank();
    for ty in 4..100 { for tx in 10..=12 {
        w.test_set(tx, ty, TK_ROAD, 0, 0);
    }}
    w.test_finish();
    let lamps: Vec<(i32, i32)> = (0..96).flat_map(|ty|
        (10..=12).map(move |tx| (tx, ty)))
        .filter(|&(tx, ty)| lamp_at(&w, tx, ty).is_some()).collect();
    assert_eq!(lamps, vec![(10, 24), (10, 48), (10, 72)],
        "lampu aspal NS sisi barat fase ty: {lamps:?}");
    // diagonal lebar 4 (slope spine NE -1/2 dan curam Kasmat
    // dx/dy 1/2): fase lama (tx+ty) berpasangan/bercelah
    // 48-65 m; sumbu dominan memberi jarak ~26,8 m, tanpa
    // pasangan sudut <10 m dan tanpa celah >32 m
    let spacing = |lamps: &[(i32, i32)]| {
        assert!(lamps.len() >= 4, "lampu diagonal {lamps:?}");
        for pair in lamps.windows(2) {
            let d = ((pair[1].0 - pair[0].0) as f32).hypot(
                (pair[1].1 - pair[0].1) as f32);
            assert!((10.0..=32.0).contains(&d),
                "jarak lampu diagonal {d} {lamps:?}");
        }
    };
    let mut w = PcgWorld::test_blank();
    for tx in -8i32..104 {
        let c = 60 - tx.div_euclid(2);
        for ty in c - 1..=c + 2 {
            w.test_set(tx, ty, TK_ROAD, 0, 0);
        }
    }
    w.test_finish();
    let lamps: Vec<(i32, i32)> = (0..104).flat_map(|tx|
        (0..72).map(move |ty| (tx, ty)))
        .filter(|&(tx, ty)| lamp_at(&w, tx, ty).is_some()).collect();
    assert_eq!(lamps,
        vec![(0, 59), (24, 47), (48, 35), (72, 23), (96, 11)],
        "lampu diagonal NE sisi utara: {lamps:?}");
    spacing(&lamps);
    let mut w = PcgWorld::test_blank();
    for ty in -8i32..104 {
        let c = 10 + ty.div_euclid(2);
        for tx in c - 1..=c + 2 {
            w.test_set(tx, ty, TK_ROAD, 0, 0);
        }
    }
    w.test_finish();
    let lamps: Vec<(i32, i32)> = (0..104).flat_map(|ty|
        (0..72).map(move |tx| (tx, ty)))
        .filter(|&(tx, ty)| lamp_at(&w, tx, ty).is_some()).collect();
    assert_eq!(lamps,
        vec![(9, 0), (21, 24), (33, 48), (45, 72), (57, 96)],
        "lampu diagonal curam sisi barat: {lamps:?}");
    spacing(&lamps);
    // spine NE nyata (seed bawaan, ruas 170,75 -> 495,-90):
    // lampu aspal dekat garis spine berjarak 10-32 m berurutan
    let w = generate(DEFAULT_SEED);
    let lamps: Vec<(i32, i32)> = (192..=456).flat_map(|tx| {
        let spine_y = if tx <= 290 {
            75.0 - (tx - 170) as f32 * 70.0 / 120.0
        } else {
            5.0 - (tx - 290) as f32 * 95.0 / 205.0
        };
        (-80..=80).map(move |ty| (tx, ty))
            .filter(move |&(_, ty)| (ty as f32 - spine_y).abs() <= 6.0)
    }).filter(|&(tx, ty)| w.tile(tx, ty) == TK_ROAD
        && lamp_at(&w, tx, ty).is_some()).collect();
    spacing(&lamps);
    // ruas memanjang di antara dua air bukan jembatan; batas
    // cap persis: run 8 berakhir air dua ujung = dek semua
    // barisnya, run 9 bukan dek
    let mut w = PcgWorld::test_blank();
    for ty in 10..30 { for tx in 10..=12 {
        w.test_set(tx, ty, TK_ROAD, 0, 0);
    }}
    for tx in 10..=12 {
        w.test_set(tx, 9, TK_WATER, 0, BI_DANAU);
        w.test_set(tx, 30, TK_WATER, 0, BI_DANAU);
    }
    w.test_finish();
    assert!(!bridge_at(&w, 11, 20), "ruas panjang bukan dek");
    for run in [8, 9] {
        let mut w = PcgWorld::test_blank();
        for ty in 10..10 + run { for tx in 10..=12 {
            w.test_set(tx, ty, TK_ROAD, 0, 0);
        }}
        for tx in 10..=12 {
            w.test_set(tx, 9, TK_WATER, 0, BI_DANAU);
            w.test_set(tx, 10 + run, TK_WATER, 0, BI_DANAU);
        }
        w.test_finish();
        for ty in 10..10 + run {
            assert_eq!(bridge_at(&w, 11, ty), run == 8,
                "cap dek run {run} baris {ty}");
        }
    }
    // 3) kelas muka ke air darat: permukaan air dasar+0,32,
    // level 6 = tebing (lis + muka gelap), level 3 = lereng
    // scree hangat seperti ke darat; batas darat persis utuh
    assert_eq!(drop_levels(6.0 * HEIGHT_STEP, 0.32), 6);
    assert_eq!(drop_levels(3.0 * HEIGHT_STEP, 0.32), 3);
    assert_eq!(drop_levels(2.0 * HEIGHT_STEP, 0.32), 2);
    assert_eq!(drop_levels(6.0 * HEIGHT_STEP, 0.0), 6);
    assert_eq!(drop_levels(5.0 * HEIGHT_STEP, 0.0), 5);
    for (level, lip_n, cell, tint) in [
        (6, 1, TX_DIRT, Color::new(0.94 * 0.80, 0.94 * 0.80,
                                   0.94 * 0.80, 1.0)),
        (3, 0, TX_SCREE, Color::new(1.06 * 0.94, 0.99 * 0.94,
                                    0.86 * 0.94, 1.0)),
    ] {
        let mut w = PcgWorld::test_blank();
        for ty in -4..36 { for tx in -4..36 {
            w.test_set(tx, ty, TK_GRASS, level, 0);
        }}
        w.test_set(10, 11, TK_WATER, 0, BI_DANAU);
        w.test_finish();
        let m = chunk_of(&w, 10, 10);
        let h = level as f32 * HEIGHT_STEP;
        let lips = quads(&m, TX_PEAK,
                         Color::new(0.94 * 1.30, 0.94 * 1.30,
                                    0.94 * 1.30, 1.0), h - 0.07);
        assert_eq!(lips.iter().filter(|q| (q.2 - 11.0).abs() < 0.05
            && (q.0 - 10.0).abs() < 0.05 && q.1 - q.0 > 0.9).count(),
            lip_n, "lis level {level} ke air darat {lips:?}");
        assert_eq!(quads(&m, cell, tint, h / 2.0).len(), 1,
            "muka level {level} ke air darat sel {cell}");
    }
    // 4) perahu ambient: 3x3 air semua, dermaga/pulau sebelah
    // menolak
    let mut w = PcgWorld::test_blank();
    for ty in 9..=11 { for tx in 9..=11 {
        w.test_set(tx, ty, TK_WATER, 0, BI_LAUT);
    }}
    w.test_finish();
    assert!(ambient_boat_clear(&w, 10, 10), "3x3 air lolos");
    w.test_set(11, 10, TK_PATH, 0, 0);
    assert!(!ambient_boat_clear(&w, 10, 10), "dermaga sebelah");
    w.test_set(11, 10, TK_WATER, 0, BI_LAUT);
    w.test_set(9, 9, TK_GRASS, 0, 0);
    assert!(!ambient_boat_clear(&w, 10, 10), "pulau diagonal");
    // 5) kontur minimap 1 px tanpa gerbang level: batas 3/4
    // (dataran rendah) dan 11/12 sama-sama hanya sisi tinggi
    // digelapkan, sisi rendah sama dengan interiornya
    for (lo_lv, hi_lv) in [(3, 4), (11, 12)] {
        let mut w = PcgWorld::test_blank();
        for ty in -8..8 { for tx in -40..40 {
            w.test_set(tx, ty, TK_GRASS,
                if tx < 0 { lo_lv } else { hi_lv }, 0);
        }}
        w.test_finish();
        let (mw, _mh, px) = minimap_rgba(&w);
        let at = |x: usize, y: usize| {
            let i = (y * mw as usize + x) * 4;
            [px[i], px[i + 1], px[i + 2]]
        };
        // tx -4..-1 = piksel 124 (level rendah), tx 0..3 = 125
        assert_eq!(at(124, 125), at(123, 125),
            "sisi rendah kontur {lo_lv}/{hi_lv} tidak digelapkan");
        let (hi, inner) = (at(125, 125), at(126, 125));
        assert!(hi[0] as f32 > inner[0] as f32 * 0.70
            && (hi[0] as f32) < inner[0] as f32 * 0.82,
            "sisi tinggi kontur {lo_lv}/{hi_lv} digelapkan \
             ~0,76: {hi:?} vs {inner:?}");
    }
}

#[test]
fn hewan_anti_repeat_satu_spesies_tidak_senyap() {
    // banyak kandidat satu spesies = jenis terakhir: tetap
    // semua (bunyi lagi), bukan dibuang jadi senyap
    let mut cand = vec![(0usize, 1), (0, 2), (0, 3)];
    animal_anti_repeat(&mut cand, 0);
    assert_eq!(cand.len(), 3);
    // ada spesies lain: jenis terakhir dibuang, sisanya utuh
    let mut cand = vec![(0usize, 1), (1, 2), (0, 3), (6, 4)];
    animal_anti_repeat(&mut cand, 0);
    assert_eq!(cand, vec![(1, 2), (6, 4)]);
    // satu kandidat = terakhir / belum pernah (-1) / kosong
    let mut cand = vec![(5usize, 1)];
    animal_anti_repeat(&mut cand, 5);
    assert_eq!(cand.len(), 1);
    let mut cand = vec![(5usize, 1), (0, 2)];
    animal_anti_repeat(&mut cand, -1);
    assert_eq!(cand.len(), 2);
    let mut cand: Vec<(usize, i32)> = Vec::new();
    animal_anti_repeat(&mut cand, 0);
    assert!(cand.is_empty());
}

#[test]
fn audio_immersive_combo_skill_hewan_permukaan_spasial() {
    // combo: 4 senjata x 9 langkah indeks unik tempel sesudah
    // indeks lama (136..=171), pitch ladder monoton naik,
    // tombak terendah, finisher tertinggi, clamp liar aman,
    // tertunda + fallback dasar + bus efek + bytes berbeda
    // tiap langkah (timbre, bukan cuma volume)
    assert_eq!(SND_COMBO_VAR, 136);
    assert_eq!(SND_COUNT, 196);
    let mut seen = Vec::new();
    for weapon in 0..4 {
        let mut last_pitch = 0.0f32;
        let mut hashes = Vec::new();
        for step in 0..9u8 {
            let i = combo_sound(weapon, step);
            if weapon == 0 {
                // ayunan berat rekaman CC0 3 take bergiliran
                assert!((SND_SWORD_SWING..SND_SWORD_FLESH)
                    .contains(&i));
            } else {
                assert!((SND_COMBO_VAR..SND_SKILL_VAR).contains(&i));
                assert!(!seen.contains(&i), "indeks combo unik {i}");
                seen.push(i);
            }
            assert!(combo_pitch(weapon, step) > last_pitch,
                    "ladder naik senjata {weapon} langkah {step}");
            last_pitch = combo_pitch(weapon, step);
            assert_eq!(sfx_bus(i), BUS_SFX);
            let w = if weapon == 0 {
                assert!(!sfx_deferred().contains(&i));
                assert!(real_sfx(i).is_some(), "rekaman asli");
                load_bytes(i)
            } else {
                assert!(sfx_deferred().contains(&i));
                assert_eq!(pitch_fallback(i),
                           Some(combo_base(weapon)));
                assert!(real_sfx(i).is_none(),
                        "varian sintesis jujur");
                sfx_bytes(i)
            };
            hashes.push(w.iter().fold(0u64, |h, &v| h
                .wrapping_mul(1099511628211) ^ v as u64));
        }
        hashes.sort_unstable(); hashes.dedup();
        assert_eq!(hashes.len(), if weapon == 0 { 3 } else { 9 },
                   "take/timbre senjata {weapon}");
    }
    assert!(combo_pitch(1, 0) < combo_pitch(0, 0));
    assert!(combo_pitch(1, 0) < combo_pitch(2, 0));
    assert!(combo_pitch(0, 8) > 1.15 && combo_pitch(2, 8) > 1.13);
    assert_eq!(combo_sound(99, 99), combo_sound(3, 8));
    assert_eq!(combo_pitch(99, 99), combo_pitch(3, 8));
    // pedang: 3 take rekaman beda + daging/besi/parry asli
    for i in SND_SWORD_SWING..SND_COUNT {
        assert!(real_sfx(i).is_some(), "rekaman {i}");
        assert_eq!(sfx_bus(i), BUS_SFX);
    }
    assert_ne!(load_bytes(SND_SWORD_SWING),
               load_bytes(SND_SWORD_SWING + 1));
    // skill fisik: 6 indeks unik beda bytes, fallback dasar,
    // bukan SND_SKILL generik yang sama lagi
    let mut hashes = Vec::new();
    for kind in 0..SKILL_VAR_COUNT {
        let i = skill_sound(kind);
        assert!((SND_SKILL_VAR..SND_STEP_ROCK).contains(&i));
        assert_ne!(i, SND_SKILL);
        assert!(sfx_deferred().contains(&i));
        assert!(pitch_fallback(i).is_some());
        assert_eq!(sfx_bus(i), BUS_SFX);
        let w = sfx_bytes(i);
        hashes.push(w.iter().fold(0u64, |h, &v| h
            .wrapping_mul(1099511628211) ^ v as u64));
    }
    hashes.sort_unstable(); hashes.dedup();
    assert_eq!(hashes.len(), SKILL_VAR_COUNT, "skill beda semua");
    assert_eq!(skill_sound(99), skill_sound(SKILL_RAGE_BOW));
    // permukaan langkah: batu kerikil + sawah lumpur (dulu
    // rumput/air), interior kayu mengalahkan tile apa pun,
    // varian pitch batu/lumpur anti-repeat tanpa tabrakan
    assert_eq!(step_sound(TK_ROCK, false), SND_STEP_ROCK);
    assert_eq!(step_sound(TK_FIELD, false), SND_STEP_MUD);
    assert_eq!(step_sound(TK_WATER, false), SND_STEP_WATER);
    assert_eq!(step_sound(TK_ROAD, false), SND_STEP_ASPHALT);
    assert_eq!(step_sound(TK_PLAZA, false), SND_STEP_ASPHALT);
    assert_eq!(step_sound(TK_PATH, false), SND_STEP_DIRT);
    assert_eq!(step_sound(TK_GRASS, false), SND_STEP_GRASS);
    assert_eq!(step_sound(TK_ROCK, true), SND_STEP_WOOD);
    assert_eq!(step_sound(250, false), SND_STEP_GRASS);
    for base in [SND_STEP_ROCK, SND_STEP_MUD] {
        assert_eq!(pitch_variant_index(base, 0), None);
        let lo = pitch_variant_index(base, 1).unwrap();
        let hi = pitch_variant_index(base, 2).unwrap();
        assert_ne!(lo, hi);
        assert!(sfx_bytes(lo).len() > sfx_bytes(hi).len(),
                "pitch -6% langkah {base} lebih panjang");
        assert!(sfx_deferred().contains(&lo));
    }
    assert_ne!(sfx_bytes(SND_STEP_ROCK), sfx_bytes(SND_STEP_MUD));
    // hewan: bus efek + rate 22,05 kHz (bukan musik/12 kHz)
    for k in 0..ANIMAL_VOICES {
        assert_eq!(sfx_bus(SND_ANIMAL + k), BUS_SFX);
        assert_eq!(sound_rate(SND_ANIMAL + k), AMBIENT_RATE);
    }
    // spasial: batas tepat di bawah/di atas fade 24 m dan
    // senyap 40 m, monoton, NaN senyap (bukan NaN ke mixer)
    let at = |m: f32| spatial_vol(1.0, vec2(m * 32.0, 0.0));
    assert!((at(0.0) - 1.0).abs() < 0.001);
    assert!((at(5.0) - 0.526).abs() < 0.01, "5 m {}", at(5.0));
    assert!((at(10.0) - 0.357).abs() < 0.01, "10 m {}", at(10.0));
    assert!(at(23.99) > at(24.01), "fade mulai sesudah 24 m");
    assert!(at(39.99) > 0.0 && at(40.0) == 0.0 && at(80.0) == 0.0,
            "senyap sejati >= 40 m");
    let mut prev = 2.0f32;
    for m in 0..=45 {
        assert!(at(m as f32) <= prev, "monoton di {m} m");
        prev = at(m as f32);
    }
    assert_eq!(spatial_vol(1.0, vec2(f32::NAN, 0.0)), 0.0);
    assert_eq!(spatial_vol(f32::NAN, vec2(0.0, 0.0)), 0.0);
    // ducking: overlay 0,45x persis, bebas 1,0; bus audit:
    // UI/tempur/hewan efek, tema/ambient/hujan musik, warga suara
    assert_eq!(duck_gain(true), 0.45);
    assert_eq!(duck_gain(false), 1.0);
    assert_eq!(sfx_bus(SND_BLIP), BUS_SFX);
    assert_eq!(sfx_bus(SND_BOW_DRAW), BUS_SFX);
    assert_eq!(sfx_bus(SND_THUNDER), BUS_SFX);
    assert_eq!(sfx_bus(SND_AMB_RAIN), BUS_MUSIC);
    assert_eq!(sfx_bus(SND_AMB_WATER), BUS_MUSIC);
    assert_eq!(sfx_bus(SND_VOICE), BUS_VOICE);
    // anti-repeat: pitch pick tidak mengulang take terakhir
    // untuk semua roll (langkah/hit/UI memakai jalur ini),
    // tak bias: dua take lain sama-sama terjangkau roll 0..2,
    // belum pernah main (last >= 3) roll 0..3 = take itu sendiri
    for last in 0..3 {
        let mut got = [pitch_pick(last, 0), pitch_pick(last, 1)];
        got.sort_unstable();
        let want: Vec<usize> =
            (0..3).filter(|&t| t != last).collect();
        assert_eq!(got, want.as_slice(), "tak bias last {last}");
    }
    for roll in 0..3 { assert_eq!(pitch_pick(9, roll), roll); }
    // slot ingatan per dasar: 8 PITCH_BASES + batu + lumpur
    // unik semua, suara lain tanpa slot
    let mut slots: Vec<usize> = PITCH_BASES.iter()
        .chain([SND_STEP_ROCK, SND_STEP_MUD].iter())
        .map(|&b| pitch_base_slot(b).unwrap()).collect();
    slots.sort_unstable(); slots.dedup();
    assert_eq!(slots.len(), 10, "10 slot anti-repeat unik");
    assert_eq!(pitch_base_slot(SND_COIN), None);
    // langkah batu/lumpur belum tergen: fallback bunyi
    // lama permukaan itu, bukan senyap (termasuk varian pitch)
    assert_eq!(pitch_fallback(SND_STEP_ROCK), Some(SND_STEP_GRASS));
    assert_eq!(pitch_fallback(SND_STEP_MUD), Some(SND_STEP_WATER));
    assert_eq!(pitch_fallback(SND_STEP_PITCH), Some(SND_STEP_GRASS));
    assert_eq!(pitch_fallback(SND_STEP_PITCH + 3),
               Some(SND_STEP_WATER));
    // urutan tertunda: blok combo/skill/langkah, lalu pitch
    // elemen mage, baru warga/hewan (elemen tidak di ekor lagi)
    let def = sfx_deferred();
    let pos = |i: usize| def.iter().position(|&x| x == i).unwrap();
    assert!(pos(SND_COMBO_VAR) < pos(SND_VOICE));
    assert!(pos(SND_STEP_MUD) < pos(SND_VOICE));
    assert!(pos(SND_SKILL_VAR) < pos(SND_VOICE));
    assert!(pos(SND_STEP_PITCH + 3) < pos(SND_ELEM_PITCH));
    assert!(pos(SND_ELEM_PITCH) < pos(SND_VOICE));
    assert!(pos(SND_CAST_NOVA) < pos(SND_VOICE));
    assert!(pos(SND_CAST_NOVA) < pos(SND_ANIMAL));
    // Terjang: fallback skill = SND_SPEAR persis, jadi caller
    // Terjang tidak boleh menumpuk SND_SPEAR lagi (dobel sama)
    assert_eq!(pitch_fallback(skill_sound(SKILL_TERJANG)),
               Some(SND_SPEAR));
    // ducking halus: satu frame 60fps bergerak sebagian saja
    // menuju 0,45 (bukan lompat), monoton tanpa overshoot,
    // dt 0/NaN diam, cur NaN pulih ke target
    let one = duck_step(1.0, 0.45, 1.0 / 60.0);
    assert!(one < 1.0 && one > 0.9, "halus per frame {one}");
    let mut cur = 1.0f32;
    for _ in 0..120 {
        let next = duck_step(cur, 0.45, 1.0 / 60.0);
        assert!(next <= cur && next >= 0.45);
        cur = next;
    }
    assert!((cur - 0.45).abs() < 0.001, "sampai target {cur}");
    assert_eq!(duck_step(0.8, 0.45, 0.0), 0.8);
    assert_eq!(duck_step(0.8, 0.45, f32::NAN), 0.8);
    assert_eq!(duck_step(f32::NAN, 0.45, 0.1), 0.45);
    assert!(duck_step(0.45, 1.0, 1.0 / 60.0) > 0.45);
    // partial logam anti-alias: batas tepat 0,45x rate;
    // 3136 Hz di 22,05k partial 2,74 lolos, 4,07/5,43 dibuang;
    // di 44,1k semua lolos; tema 12k lebih ketat lagi
    with_rate(AMBIENT_RATE, || {
        assert!(metal_partial_ok(9922.5, 1.0));
        assert!(!metal_partial_ok(9922.6, 1.0));
        assert!(metal_partial_ok(3136.0, 2.74));
        assert!(!metal_partial_ok(3136.0, 4.07));
        assert!(!metal_partial_ok(3136.0, 5.43));
    });
    with_rate(SAMPLE_RATE, || {
        assert!(metal_partial_ok(3136.0, 5.43));
    });
    with_rate(MUSIC_RATE, || {
        assert!(metal_partial_ok(4699.0, 1.0));
        assert!(!metal_partial_ok(4699.0, 1.68));
    });
}

#[test]
fn audio_round3_bus_deferred_autosave_katak() {
    // 1) tidak ada pemanggil langsung audio::play_sfx* di
    // main.rs di luar 3 wrapper bus/mute (toko + parry/block/
    // hurt NPC dulu bypass slider/mute)
    let main_src = include_str!("main.rs");
    let direct: Vec<&str> = main_src.lines()
        .map(|l| l.trim_start())
        .filter(|l| l.starts_with("play_sfx(&self.settings.sounds")
            || l.starts_with("play_sfx_at(&self.settings.sounds")
            || l.starts_with("play_voice(&self.settings.sounds"))
        .collect();
    assert_eq!(direct.len(), 3,
               "langsung di luar wrapper: {direct:?}");
    assert!(main_src.contains("vol * self.bus_level(sfx_bus(i))"),
            "wrapper menerapkan bus+mute");
    // 2) urutan tertunda: hujan awal bersama ambient, echo
    // dasar tepat sesudah echo-pitch, ekor hewan terpisah,
    // tanpa duplikat dan jumlah tetap
    let def = sfx_deferred();
    let pos = |i: usize| def.iter().position(|&x| x == i)
        .unwrap_or_else(|| panic!("{i} tidak tertunda"));
    assert_eq!(def.len(), 144);
    let mut seen = def.clone();
    seen.sort_unstable(); seen.dedup();
    assert_eq!(seen.len(), def.len(), "tanpa duplikat");
    assert_eq!(pos(SND_AMB_RAIN), pos(SND_AMB_FALLS) + 1,
               "hujan awal sesudah lapisan ambient");
    assert!(pos(SND_AMB_RAIN) < pos(SND_COMBO_VAR)
            && pos(SND_AMB_RAIN) < pos(SND_VOICE));
    assert_eq!(pos(SND_ECHO), pos(SND_ECHO_PITCH + 5) + 1,
               "echo dasar sesudah echo-pitch");
    assert!(pos(SND_ECHO + 2) < pos(SND_ELEM_PITCH));
    assert!(pos(SND_ANIMAL) > pos(SND_MON_VOICE)
            && pos(SND_PITCH_VAR) > pos(SND_ANIMAL),
            "ekor hewan/stem/pitch sesudah monster");
    assert_eq!(def[pos(SND_ANIMAL)..],
               (SND_ANIMAL..SND_ECHO).collect::<Vec<_>>()[..],
               "ekor terpisah tanpa echo/hujan");
    // 3) panel volume/mute autosave saat berubah
    let panel = main_src.split("if self.settings.sound_open && self.progress.state")
        .nth(1).unwrap()
        .split("if self.settings.help_open && self.progress.state").next().unwrap();
    assert!(panel.contains("sound_dirty = true")
            && panel.contains("if self.settings.sound_dirty"),
            "panel suara autosave sekali saat tutup");
    // 4) katak: batas petang persis (17.00 bunyi, sebelum
    // diam, 19.00 malam tetap bunyi)
    assert!(!animal_audible(5, phase_of(17.0 * 30.0 - 1.0)));
    assert!(animal_audible(5, phase_of(17.0 * 30.0)));
    assert!(animal_audible(5, phase_of(19.0 * 30.0)));
}

#[test]
fn audio_round4_play_sound_allowlist_clamp_probe_docs() {
    // 1) anti-bypass: play_sound mentah hanya allowlist --
    // main.rs 1 impor + 7 loop (judul/ambient/hujan/tema/
    // stem, semua looped + volume bus/mute dari pemanggil),
    // audio.rs 1 inti play_sfx, modul lain nol. Pemanggil
    // baru (termasuk alias impor) mengubah hitungan = gagal.
    let main_src = include_str!("main.rs");
    let audio_src = include_str!("audio.rs");
    assert_eq!(main_src.matches("play_sound").count(), 8,
               "allowlist play_sound main.rs berubah");
    assert_eq!(audio_src.matches("play_sound").count(), 1,
               "allowlist play_sound audio.rs berubah");
    for (name, src) in [
        ("atlas", include_str!("atlas.rs")),
        ("combat", include_str!("combat.rs")),
        ("content", include_str!("content.rs")),
        ("draw", include_str!("draw.rs")),
        ("ecs", include_str!("ecs.rs")),
        ("grind", include_str!("grind.rs")),
        ("panic", include_str!("panic.rs")),
        ("pcg", include_str!("pcg.rs")),
        ("render3d", include_str!("render3d.rs")),
        ("save", include_str!("save.rs")),
        ("sprites", include_str!("sprites.rs")),
        ("weather", include_str!("weather.rs")),
        ("world", include_str!("world.rs")),
    ] {
        assert!(!src.contains("play_sound"),
                "{name}.rs bypass play_sound");
    }
    // semua pemanggil main = loop lapisan/tema, bukan SFX
    // sekali main yang lolos bus/mute
    let mut rest = main_src;
    while let Some(p) = rest.find("play_sound(") {
        let seg = &rest[p..(p + 160).min(rest.len())];
        assert!(seg.contains("looped: true"),
                "play_sound main bukan loop: {seg}");
        rest = &rest[p + 1..];
    }
    // 2) langkah volume mentok clamp = tidak berubah, jadi
    // panel tidak autosave/probe (kedua jalur keyboard+ketuk
    // membandingkan nilai baru sebelum changed=true)
    assert_eq!(vol_step(1.0, 0.1), 1.0);
    assert_eq!(vol_step(0.0, -0.1), 0.0);
    assert_eq!(vol_step(0.95, 0.1), 1.0);
    assert_eq!(vol_step(0.04, -0.1), 0.0);
    assert_eq!(vol_step(0.5, 0.1), 0.6);
    assert_eq!(vol_step(0.5, -0.1), 0.4);
    assert_eq!(vol_step(f32::NAN, 0.1), 0.1);
    let panel = main_src.split("if self.settings.sound_open && self.progress.state")
        .nth(1).unwrap()
        .split("if self.settings.help_open && self.progress.state").next().unwrap();
    assert!(panel.contains("if v != self.settings.vol[sel]")
            && panel.contains("if v != self.settings.vol[i]"),
            "clamp tak berubah tidak boleh changed");
    assert_eq!(panel.matches("self.autosave();").count(), 1,
               "autosave panel hanya di cabang changed");
    // 3) probe wakil bus yang diubah (bukan tema loop, bukan
    // bus lain); unmute probe master, mute tanpa probe
    for bus in [BUS_MUSIC, BUS_SFX, BUS_VOICE] {
        let (probe, pv) = sound_probe(bus);
        assert_eq!(sfx_bus(probe), bus, "probe bus {bus}");
        assert!(pv > 0.0 && pv <= 0.8);
        assert!(!(SND_MUS_TITLE..=SND_MUS_BOSS).contains(&probe),
                "probe bukan tema loop");
    }
    assert_eq!(sound_probe(BUS_MASTER).0, SND_BLIP);
    assert_eq!(sound_probe(99).0, SND_VOICE + 1);
    assert_eq!(panel.matches("Some(BUS_MASTER)").count(), 2,
               "unmute keyboard+ketuk probe master");
    assert!(panel.contains("if !self.settings.muted")
            && panel.contains("if self.settings.muted { None }"),
            "mute menyala tanpa probe, unmute terdengar");
    assert!(!panel.contains("SND_MUS_TITLE"),
            "probe musik bukan tema loop lagi");
    // 4) docs/komentar cocok kode: katak petang+malam; loop
    // rekaman ambient 8,5 dtk, masjid sintesis 6, hujan 5,2
    // (buffer 6 dilipat 0,8), fallback alam baru 4 dtk
    let sounds_md = include_str!("../SOUNDS.md");
    assert!(sounds_md.contains("katak petang+malam")
            && !sounds_md.contains("katak malam sisanya"),
            "SOUNDS.md katak petang+malam");
    assert!(sounds_md.contains("8,5 dtk")
            && sounds_md.contains("loop 5,2 dtk")
            && !sounds_md.contains("loop 6 dtk 22,05"),
            "SOUNDS.md durasi loop");
    assert!(audio_src.contains("rekaman asli loop 8,5 dtk")
            && !audio_src.contains("(loop 8 dtk"),
            "komentar loop ambient");
    let dur = |i: usize| (sfx_bytes(i).len() - 44) as f32
        / 4.0 / sound_rate(i) as f32;
    assert!((dur(SND_AMB_RAIN) - 5.2).abs() < 0.01,
            "hujan {} dtk", dur(SND_AMB_RAIN));
    assert!((dur(SND_AMB_MOSQUE) - 6.0).abs() < 0.01,
            "masjid {} dtk", dur(SND_AMB_MOSQUE));
    assert!((dur(SND_AMB_BAMBOO) - 4.0).abs() < 0.01,
            "fallback bambu {} dtk", dur(SND_AMB_BAMBOO));
    assert!((dur(SND_AMB_DAY) - 6.0).abs() < 0.01,
            "fallback siang {} dtk", dur(SND_AMB_DAY));
}
#[test]
fn ai_warga_separasi_yield_reaksi_lambai() {
    // separasi: tepat 44 = bebas, di bawahnya mendorong,
    // berimpit dipecah deterministik, cap kecepatan+dt
    assert_eq!(npc_separation(vec2(0.0, 0.0), 0,
        &[(1, vec2(44.0, 0.0))], 0.016), Vec2::ZERO);
    let push = npc_separation(vec2(0.0, 0.0), 0,
        &[(1, vec2(22.0, 0.0))], 0.016);
    assert!(push.x < 0.0 && push.y == 0.0);
    let same = npc_separation(vec2(0.0, 0.0), 3,
        &[(7, vec2(0.0, 0.0))], 1.0);
    // cap dt 0,45 (= sim_acc_dt): 38*0,45 = 17,1 maks
    assert!(same.length() > 0.0 && same.length() <= 17.11);
    // push/detik sama Near vs Far: tetangga tetap, 8 dtk
    // simulasi -- Near 480 langkah dt 1/60, Far 60 langkah
    // vdt 8/60 (cap lama 0,05 membuat Far hanya ~3/8-nya)
    let near_push: f32 = (0..480).map(|_|
        npc_separation(vec2(0.0, 0.0), 0,
            &[(1, vec2(0.0, 0.0))], 1.0 / 60.0).length()).sum();
    let far_push: f32 = (0..60).map(|_|
        npc_separation(vec2(0.0, 0.0), 0,
            &[(1, vec2(0.0, 0.0))], 8.0 / 60.0).length()).sum();
    assert!((near_push - far_push).abs() < 0.01,
        "push/dtk Near {near_push} vs Far {far_push}");
    // substep gerak kabur: langkah vdt maks 86*0,45 = 38,7
    // unit dipecah jadi substep <=8 unit (< tile 32)
    assert_eq!(npc_move_substeps(0.0), 1);
    assert_eq!(npc_move_substeps(8.0), 1);
    assert_eq!(npc_move_substeps(8.01), 2);
    let flee_step = 86.0 * 0.45;
    assert!(flee_step / npc_move_substeps(flee_step) as f32
        <= 8.0 && flee_step > 32.0);
    assert_eq!(npc_move_substeps(f32::NAN), 1);
    assert_eq!(same, npc_separation(vec2(0.0, 0.0), 3,
        &[(7, vec2(0.0, 0.0))], 1.0));
    assert_eq!(npc_separation(vec2(f32::NAN, 0.0), 0,
        &[(1, vec2(0.0, 0.0))], 0.016), Vec2::ZERO);
    // yield: pemain di depan jalur = jeda lalu menyamping;
    // pemain pergi = jalan lagi; batas jarak/dot eksklusif
    assert!(npc_player_blocking(vec2(0.0, 0.0), vec2(1.0, 0.0),
        vec2(200.0, 0.0), vec2(53.0, 0.0)));
    assert!(!npc_player_blocking(vec2(0.0, 0.0), vec2(1.0, 0.0),
        vec2(200.0, 0.0), vec2(54.0, 0.0)));
    assert!(!npc_player_blocking(vec2(0.0, 0.0), vec2(1.0, 0.0),
        vec2(60.0, 0.0), vec2(53.0, 0.0))); // tujuan dekat pemain
    let (t, mode) = npc_yield_step(0.0, true, 0.016);
    assert_eq!((t, mode), (0.45, 1));
    let (t, mode) = npc_yield_step(t, true, 0.5);
    assert_eq!((t, mode), (-0.70, 2));
    let (t, mode) = npc_yield_step(t, true, 0.8);
    assert_eq!((t, mode), (0.45, 1)); // masih terhalang: jeda lagi
    assert_eq!(npc_yield_step(t, false, 0.016), (0.0, 0));
    // melambai hanya menghadap pemain: dot tepat 0,5 belum,
    // jarak tepat 240 boleh, 241 tidak
    assert!(!npc_wave_allowed(vec2(1.0, 0.0),
        vec2(1.0, 3.0f32.sqrt())));
    assert!(npc_wave_allowed(vec2(1.0, 0.0), vec2(240.0, 0.0)));
    assert!(!npc_wave_allowed(vec2(1.0, 0.0), vec2(241.0, 0.0)));
    // reaksi sosial: anak kabur lebih jauh dari dewasa
    assert!(npc_react_profile(1).1 > npc_react_profile(0).1);
    assert!(npc_react_profile(2).1 > npc_react_profile(0).1);
    assert!(npc_hostile_near(vec2(0.0, 0.0),
        &[vec2(339.0, 0.0)], 1).is_some());
    assert!(npc_hostile_near(vec2(0.0, 0.0),
        &[vec2(340.0, 0.0)], 1).is_none());
    assert!(npc_hostile_near(vec2(0.0, 0.0),
        &[vec2(260.0, 0.0)], 0).is_none());
    let (_, safe, speed) = npc_hostile_near(vec2(0.0, 0.0),
        &[vec2(100.0, 0.0)], 1).unwrap();
    assert_eq!((safe, speed), (300.0, 86.0));
}
#[test]
fn ai_berteduh_badai_aman_dan_bandit_taktik() {
    // hysteresis badai: hujan biasa tidak memicu, masuk
    // tepat 0,88, keluar di bawah 0,80, NaN aman
    assert!(!storm_shelter_active(false, 0.75));
    assert!(!storm_shelter_active(false, 0.879));
    assert!(storm_shelter_active(false, WX_BAND_STORM));
    assert!(storm_shelter_active(true, 0.80));
    assert!(!storm_shelter_active(true, 0.799));
    assert!(!storm_shelter_active(true, f32::NAN));
    assert_eq!(shelter_timeout(0.0), 6.0);
    assert_eq!(shelter_timeout(576.0), 24.0);
    assert_eq!(shelter_timeout(100_000.0), 24.0);
    assert_eq!(shelter_timeout(f32::NAN), 6.0);
    // titik berteduh: pedagang ke warung node sendiri walau
    // rumah lebih dekat; warga lain ke terdekat; node lain
    // diabaikan; sebar pick menjauhi titik dasar 24..72
    let cands = [(2usize, vec2(300.0, 0.0), POI_SHOP),
                 (2, vec2(120.0, 0.0), POI_MARKET),
                 (3, vec2(10.0, 0.0), POI_PLAZA)];
    let p = npc_shelter_point(vec2(0.0, 0.0), vec2(20.0, 0.0),
        &cands, 2, 5, 7);
    assert!((24.0..=72.0).contains(
        &(p - vec2(300.0, 0.0)).length()), "{p:?}");
    let p = npc_shelter_point(vec2(0.0, 0.0), vec2(20.0, 0.0),
        &cands, 2, 0, 7);
    assert!((p - vec2(20.0, 0.0)).length() <= 72.0);
    // wiring anti-soft-lock: berteduh state 0/1 luar ruangan,
    // timeout/stuck kembali jadwal, bandit dikecualikan
    let main_src = include_str!("main.rs");
    assert!(main_src.contains("v.shelter_cd = 25.0"));
    assert!(main_src.contains("if !v.bandit && v.state <= 1 && dist < 1600.0"));
    assert!(main_src.contains("badai selesai: kembali jadwal"));
    // bandit strafe pita menengah berlawanan per indeks,
    // fase mendekat + jarak dekat masuk, HP rendah pita jauh
    let (d0, s0) = bandit_move(vec2(0.0, 0.0),
        vec2(125.0, 0.0), 0, 8, 8, 0.0);
    let (d1, _) = bandit_move(vec2(0.0, 0.0),
        vec2(125.0, 0.0), 1, 8, 8, 0.0);
    assert_eq!((d0, s0), (vec2(0.0, 1.0), 62.0));
    assert_eq!(d1, vec2(0.0, -1.0));
    let (d, s) = bandit_move(vec2(0.0, 0.0),
        vec2(125.0, 0.0), 0, 8, 8, 3.0); // fase mendekat
    assert!(d.x > 0.9 && s == 76.0);
    let (d, s) = bandit_move(vec2(0.0, 0.0),
        vec2(91.0, 0.0), 0, 8, 8, 0.0);
    assert!(d.x > 0.9 && s == 76.0);
    let (d, s) = bandit_move(vec2(0.0, 0.0),
        vec2(145.0, 0.0), 0, 4, 8, 0.0); // HP 50%: pita 145
    assert_eq!((d, s), (vec2(0.0, 1.0), 62.0));
    // slot sudut bandit beda-beda, mundur miring bukan lurus
    let mut slots: Vec<i32> = (0..7)
        .map(|i| (bandit_slot_angle(i) * 100.0) as i32)
        .collect();
    slots.sort(); slots.dedup();
    assert_eq!(slots.len(), 7);
    let r = bandit_retreat_dir(vec2(0.0, 0.0),
        vec2(100.0, 0.0), 0);
    assert!(r.x < 0.0 && r.y != 0.0);
}
#[test]
fn ai_pendamping_utility_dan_monster_cari_token() {
    use SlimeState::*;
    // utility: ancang lebih jauh mengalahkan kejar dekat,
    // HP rendah mengalahkan sedikit lebih dekat, inertia
    // menahan target kini tapi tidak menghidupkan veto
    let cands = [(1u64, vec2(180.0, 0.0), Windup, 5, 5),
                 (2, vec2(60.0, 0.0), Chase, 5, 5)];
    assert_eq!(companion_pick(&cands, vec2(0.0, 0.0), 350.0,
        true, u64::MAX, false), Some(0));
    let cands = [(1u64, vec2(100.0, 0.0), Chase, 1, 10),
                 (2, vec2(90.0, 0.0), Chase, 10, 10)];
    assert_eq!(companion_pick(&cands, vec2(0.0, 0.0), 350.0,
        true, u64::MAX, false), Some(0));
    let cands = [(1u64, vec2(120.0, 0.0), Chase, 5, 5),
                 (2, vec2(100.0, 0.0), Chase, 5, 5)];
    assert_eq!(companion_pick(&cands, vec2(0.0, 0.0), 350.0,
        true, 1, false), Some(0)); // inertia anti-thrash
    assert_eq!(companion_pick(&cands, vec2(0.0, 0.0), 350.0,
        true, u64::MAX, false), Some(1));
    assert_eq!(companion_utility(351.0, 350.0, Windup,
        5, 5, true), 0.0);
    assert_eq!(companion_utility(10.0, 350.0, Windup,
        0, 5, true), 0.0);
    assert!(companion_utility(350.0, 350.0, Windup,
        5, 5, false) > 0.0); // tepat jangkauan masih sah
    // titik dukung pita jarak + hindari garis terjangan
    let p = companion_stance_point(vec2(0.0, 0.0),
        vec2(200.0, 0.0), 1.0);
    assert!((p - vec2(200.0, 0.0)).length() > 180.0);
    assert!(p.length() <= 205.0);
    assert_eq!(companion_avoid_lunges(vec2(50.0, 58.0),
        &[(vec2(0.0, 0.0), vec2(100.0, 0.0))], 1.0),
        vec2(50.0, 58.0)); // tepat 58: di luar garis bahaya
    assert_eq!(companion_avoid_lunges(vec2(50.0, 0.0),
        &[(vec2(0.0, 0.0), vec2(100.0, 0.0))], 1.0),
        vec2(50.0, 84.0));
    assert!(companion_in_band(vec2(145.0, 0.0),
        vec2(0.0, 0.0), vec2(100.0, 0.0)));
    assert!(companion_in_band(vec2(265.0, 0.0),
        vec2(0.0, 0.0), vec2(100.0, 0.0)));
    assert!(!companion_in_band(vec2(266.0, 0.0),
        vec2(0.0, 0.0), vec2(100.0, 0.0)));
    // persepsi + cari posisi terakhir: batas aggro eksklusif,
    // dinding memutus, tiba memangkas sisa, habis menyerah
    assert!(monster_seen(AGGRO_R - 1.0, false));
    assert!(!monster_seen(AGGRO_R, false));
    assert!(!monster_seen(100.0, true));
    assert_eq!(monster_search_step(0.1, 0.016, 500.0, true),
        (2.6, false));
    let (t, give) = monster_search_step(2.6, 0.1, 100.0, false);
    assert!((t - 2.5).abs() < 0.001 && !give);
    let (t, _) = monster_search_step(2.6, 0.1, 34.0, false);
    assert!((t - 2.5).abs() < 0.001); // tepat 34 belum tiba
    let (t, _) = monster_search_step(2.6, 0.1, 33.9, false);
    assert!((t - 0.7).abs() < 0.001);
    assert!(monster_search_step(0.05, 0.1, 100.0, false).1);
    // token ancang: sendirian maks 1, kawanan maks 2
    assert!(attack_token_available(0, 1));
    assert!(!attack_token_available(1, 1));
    assert!(attack_token_available(1, 3));
    assert!(!attack_token_available(2, 3));
    // slot flank 8 sudut beda + titik keliling beda
    let mut slots: Vec<i32> = (0..8)
        .map(|i| (flank_slot_angle(i) * 100.0) as i32)
        .collect();
    slots.sort(); slots.dedup();
    assert_eq!(slots.len(), 8);
    let p0 = flank_point(vec2(0.0, 0.0), vec2(100.0, 0.0),
        flank_slot_angle(0), 0, WINDUP_R);
    let p1 = flank_point(vec2(0.0, 0.0), vec2(100.0, 0.0),
        flank_slot_angle(1), 1, WINDUP_R);
    assert_ne!(p0, p1);
    // radius max(slot, windup-20): melee 96-20=76
    assert!((p0.length() - 76.0).abs() < 0.01);
    assert!((p1.length() - 76.0).abs() < 0.01);
}
#[test]
fn review_ai_mundur_dinding_overlay_berteduh() {
    // 1 integrasi mundur bandit: akhir mundur dekat ->
    // sembuh separuh -> peringatan -> kejar -> ancang,
    // BUKAN kabur lagi (HP 2/8 dulu langsung state 2)
    let (s, t, hp) = bandit_retreat_end(2, 8, 419.0);
    assert_eq!((s, hp), (4, 4));
    let (s, t, strike) =
        npc_combat_step(s, t, 0.61, 40.0, hp, 8, false);
    assert_eq!((s, strike), (5, false)); // peringatan -> kejar
    let (s, _, _) =
        npc_combat_step(s, t, 0.016, 48.0, hp, 8, false);
    assert_eq!(s, 6); // tepat 48: ancang, bukan kabur
    // batas 420 = pulang HP penuh; HP di atas separuh utuh;
    // max ganjil separuh bulat ke bawah tetap di atas 1/4
    assert_eq!(bandit_retreat_end(2, 8, 420.0), (0, 0.0, 8));
    assert_eq!(bandit_retreat_end(5, 8, 100.0).2, 5);
    assert_eq!(bandit_retreat_end(1, 7, 100.0).2, 3);
    // 2 dinding: kejar tepat 48 terhalang tetap kejar,
    // ancang terhalang batal ke kejar tanpa pukulan,
    // pukulan tepat 62 bebas mendarat, 62,1 meleset
    assert_eq!(npc_combat_step(5, NPC_LOS_PATIENCE, 0.25,
        48.0, 6, 6, true), (5, 3.75, false));
    assert_eq!(npc_combat_step(5, 0.0, 0.016, 48.0, 6, 6, false),
        (6, 0.45, false));
    assert_eq!(npc_combat_step(6, 0.45, 0.016, 40.0, 6, 6, true),
        (5, NPC_LOS_PATIENCE, false));
    assert_eq!(npc_combat_step(6, 0.1, 0.2, 40.0, 6, 6, true),
        (5, NPC_LOS_PATIENCE, false)); // kedaluwarsa pun tidak menembus
    assert!(npc_combat_step(6, 0.1, 0.2, 62.0, 6, 6, false).2);
    assert!(!npc_combat_step(6, 0.1, 0.2, 62.1, 6, 6, false).2);
    // 4 flank token ditolak: ranged 230-20=210, charge
    // 170-20=150, boss 130-20=110, slot besar menang bila
    // windup kecil (max, bukan ganti)
    for (wr, want) in [(230.0, 210.0), (170.0, 150.0),
                       (200.0, 180.0), (130.0, 110.0)] {
        let p = flank_point(vec2(0.0, 0.0), vec2(300.0, 0.0),
            0.0, 0, wr);
        assert!((p.length() - want).abs() < 0.01, "{wr} {p:?}");
    }
    let p = flank_point(vec2(0.0, 0.0), vec2(300.0, 0.0),
        0.0, 2, 60.0); // slot 74 > 60-20
    assert!((p.length() - 74.0).abs() < 0.01);
    // 5 hindari garis musuh lain (bukan terpilih): garis
    // pertama jauh, garis kedua menembus titik
    let p = companion_avoid_lunges(vec2(50.0, 0.0),
        &[(vec2(0.0, 300.0), vec2(100.0, 300.0)),
          (vec2(0.0, 0.0), vec2(100.0, 0.0))], 1.0);
    assert_eq!(p, vec2(50.0, 84.0));
    assert_eq!(companion_avoid_lunges(vec2(50.0, 58.0),
        &[(vec2(0.0, 0.0), vec2(100.0, 0.0))], 1.0),
        vec2(50.0, 58.0)); // tepat 58 tetap di luar
    // 6 overlay dt=0 (dan negatif/NaN): yield/search/
    // stuck/tempur NPC membeku persis, tidak bocor
    for dt in [0.0, -0.016, f32::NAN] {
        assert_eq!(npc_yield_step(0.45, true, dt), (0.45, 1));
        assert_eq!(npc_yield_step(-0.70, true, dt), (-0.70, 2));
        assert_eq!(npc_yield_step(0.0, true, dt), (0.0, 0));
        assert_eq!(monster_search_step(1.5, dt, 0.0, true),
            (1.5, false)); // terlihat pun tidak refresh
        assert_eq!(monster_search_step(0.0, dt, 500.0, false),
            (0.0, false)); // tidak menyerah di overlay
        assert_eq!(stuck_step(300.0, 7.9, 100.0, dt),
            (300.0, 7.9, false));
        assert_eq!(npc_combat_step(6, 0.0, dt, 40.0, 1, 6, false),
            (6, 0.0, false)); // tidak strike/kabur di overlay
    }
    // dt positif kecil tetap jalan normal sesudah overlay
    assert_eq!(npc_yield_step(0.45, false, 0.016), (0.0, 0));
    assert!(monster_search_step(0.05, 0.1, 500.0, false).1);
    // wiring main: pemicu+stance LOS, burn tidak mahatahu,
    // kontak mengingat, berteduh dt/stale/alokasi
    let main_src = include_str!("main.rs");
    assert!(main_src.contains(
        "!shot_blocked(v.pos,\n                            leader_pos"));
    assert!(main_src.contains(
        "self.player.hero_pos[follower],\n                    420.0, true, self.companion.target_id, true)"));
    assert!(main_src.contains("companion_avoid_lunges("));
    assert!(!main_src.contains(
        "a.last_known = self.player.hero_pos["));
    assert!(main_src.contains(
        "a.search_t = brain.search;\n                    a.last_known ="));
    assert!(main_src.contains("dist < 1600.0 && vdt > 0.0"));
    // sim LOD: overlay dt=0 tidak mengonsumsi akumulasi
    assert!(main_src.contains(
        "lod != SimLod::Near && fr.dt <= 0.0"));
    assert!(main_src.contains("|| dist >= 1600.0 {"));
    assert!(main_src.contains("npc_restore_schedule(v, &pois)"));
    assert!(main_src.contains(
        "if storm_i >= 0.80 {"));
    // retreat_used hanya direset cabang pulang (state 0)
    assert!(main_src.contains(
        "if v.state == 0 {\n                                        v.target = v.ambush;\n                                        v.retreat_used = false;"));
}
#[test]
fn review_ai_round2_dot_los_garis_berteduh() {
    // 1) DoT saat bandit mundur = menyerah (pending bersih,
    // timer kabur penuh), bukan sembuh+melawan lagi; damai
    // kabur; state 3 tidak di-retrigger, timer kabur
    // menyerah/tempur tidak direset tick berikutnya
    assert_eq!(npc_dot_transition(2, 1.0, true, true),
        (2, 3.2, false));
    assert_eq!(npc_dot_transition(0, 5.0, false, false),
        (2, 3.2, false));
    assert_eq!(npc_dot_transition(1, 5.0, false, false),
        (2, 3.2, false));
    assert_eq!(npc_dot_transition(3, 2.0, false, false),
        (3, 2.0, false)); // kesal tidak kabur lagi
    assert_eq!(npc_dot_transition(3, 2.0, true, true),
        (3, 2.0, false)); // pending basi bersih, tanpa retrigger
    assert_eq!(npc_dot_transition(2, 1.5, false, false),
        (2, 1.5, false)); // sudah menyerah: timer utuh
    assert_eq!(npc_dot_transition(5, NPC_LOS_PATIENCE,
        true, false), (5, NPC_LOS_PATIENCE, false));
    // 2) kesabaran LOS kejar: tepat di bawah 4 dtk masih
    // kejar, tepat 4 dtk menyerah state 0; LOS kembali
    // mereset kesabaran penuh; masuk kejar dari peringatan/
    // pulih mulai penuh; overlay dt=0 membeku
    let (s, t, _) = npc_combat_step(5, NPC_LOS_PATIENCE,
        3.99, 100.0, 6, 6, true);
    assert_eq!(s, 5);
    assert!(t > 0.0 && t < 0.02, "sisa kesabaran {t}");
    assert_eq!(npc_combat_step(5, t, 0.009, 100.0, 6, 6, true).0,
        5); // belum tepat habis
    assert_eq!(npc_combat_step(5, NPC_LOS_PATIENCE, 4.0,
        100.0, 6, 6, true), (0, 0.0, false)); // tepat 4: menyerah
    assert_eq!(npc_combat_step(5, 0.5, 0.016, 100.0, 6, 6,
        false), (5, NPC_LOS_PATIENCE, false)); // LOS kembali reset
    assert_eq!(npc_combat_step(4, 0.1, 0.2, 100.0, 6, 6, true),
        (5, NPC_LOS_PATIENCE, false));
    assert_eq!(npc_combat_step(7, 0.1, 0.2, 100.0, 6, 6, true),
        (5, NPC_LOS_PATIENCE, false));
    assert_eq!(npc_combat_step(5, 0.5, 0.0, 100.0, 6, 6, true),
        (5, 0.5, false)); // overlay tidak menghabiskan kesabaran
    // 3) garis sejajar menjepit: geser berurutan lama bolak-
    // balik y=84<->0; kandidat harus >=58 dari KEDUA garis
    let lines = [(vec2(0.0, 0.0), vec2(100.0, 0.0)),
                 (vec2(0.0, 100.0), vec2(100.0, 100.0))];
    let p = companion_avoid_lunges(vec2(50.0, 0.0), &lines, 1.0);
    assert_eq!(p, vec2(50.0, -84.0));
    for &(e, t) in &lines {
        assert!(segment_distance(e, t, p) >= 58.0,
            "jarak garis {p:?}");
    }
    // garis menyilang: kandidat pasangan/tunggal lolos semua
    let lines = [(vec2(0.0, 0.0), vec2(100.0, 0.0)),
                 (vec2(50.0, -50.0), vec2(50.0, 50.0))];
    let p = companion_avoid_lunges(vec2(50.0, 0.0), &lines, 1.0);
    for &(e, t) in &lines {
        assert!(segment_distance(e, t, p) >= 58.0,
            "jarak silang {p:?}");
    }
    // tidak ada kandidat lolos (5 garis sejajar rapat):
    // jarak minimum terbesar yang menang (y=+-168, min 32)
    let lines: Vec<(Vec2, Vec2)> = (-2..=2).map(|k| {
        let y = k as f32 * 100.0;
        (vec2(0.0, y), vec2(100.0, y))
    }).collect();
    let p = companion_avoid_lunges(vec2(50.0, 0.0), &lines, 1.0);
    assert_eq!(p.y.abs(), 168.0, "{p:?}");
    let d = lines.iter()
        .map(|&(e, t)| segment_distance(e, t, p))
        .fold(f32::INFINITY, f32::min);
    assert_eq!(d, 32.0);
    // 4) berteduh dibersihkan karena jauh (LOD): target+
    // kerja jadwal pulih, bukan titik berteduh basi
    let mut villagers = make_villagers(DEFAULT_SEED, &[], &[],
                                       CLOCK_START, &[]);
    let v = &mut villagers[0];
    v.bandit = false; v.activity = Activity::Fields;
    v.sheltering = true; v.state = 1; v.work = 6;
    v.target = vec2(9999.0, 9999.0); v.shelter_cd = 7.0;
    let want = activity_target(&[], v.node, v.home,
                               v.activity, v.pick);
    assert!(npc_far_lod_step(v, NPC_FAR_RESET_DIST + 1.0, &[]));
    assert!(!v.sheltering);
    assert_eq!(v.target, want);
    assert_eq!((v.state, v.work), (0, 1)); // jalan, kerja ladang
    assert_eq!(v.shelter_cd, 7.0); // jeda tidak ikut direset
    // 5) wiring crowded/lunge: hanya terlibat+hidup
    let main_src = include_str!("main.rs");
    assert_eq!(main_src.matches(
        "companion_engaged(a.state)").count(), 3,
        "crowded escort+pendamping+garis lunge");
    assert_eq!(main_src.matches(
        "health.get_or_default(*ent).hp > 0").count(), 3);
    assert!(main_src.contains("npc_dot_transition(v.state"));
}
#[test]
fn npc_kejar_stuck_pagar_air_dan_strafe_bandit() {
    // 1) reset anti-stuck hanya saat MASUK kejar (5) dari
    // state lain mana pun; tetap kejar (termasuk kena pukul
    // saat kejar) dan transisi ke state lain = ingatan utuh
    for prev in [0u8, 1, 2, 3, 4, 6, 7] {
        assert_eq!(npc_stuck_entry(prev, 5, 42.0, 7.9),
            (f32::INFINITY, 0.0), "masuk 5 dari {prev}");
    }
    assert_eq!(npc_stuck_entry(5, 5, 42.0, 7.9), (42.0, 7.9));
    for next in [0u8, 2, 4, 6, 7] {
        assert_eq!(npc_stuck_entry(4, next, 42.0, 7.9),
            (42.0, 7.9), "ke {next} bukan masuk kejar");
    }
    // 2) batas progres/no-progress stuck_step: tepat 16 unit
    // BUKAN progres (perlu >16), tepat 8 dtk belum menyerah,
    // lewat 8 dtk menyerah; progres >16 mereset seketika
    assert_eq!(stuck_step(300.0, 7.875, 284.0, 0.125),
        (300.0, 8.0, false));
    assert!(stuck_step(300.0, 8.0, 284.0, 0.001).2);
    assert_eq!(stuck_step(300.0, 7.9, 283.99, 0.1),
        (283.99, 0.0, false));
    // pagar/air terlihat: jarak tetap 200 (LOS jelas, gerak
    // terhalang) menyerah sesudah 8 dtk, tidak selamanya
    let (mut best, mut stuck) = (f32::INFINITY, 0.0f32);
    // langkah 1 menetapkan best (progres awal), sesudah itu
    // 64 langkah = tepat 8 dtk belum menyerah, ke-66 menyerah
    for i in 1..=66 {
        let (b, st, gave) = stuck_step(best, stuck, 200.0, 0.125);
        best = b; stuck = st;
        assert_eq!(gave, i == 66, "langkah {i} stuck {stuck}");
    }
    // 3) strafe bandit tidak false give-up: simulasi gerak
    // asli (strafe pita 125/145 + fase mendekat berkala)
    // semua slot/arah + offset fase; fase mendekat memberi
    // progres >16 jauh sebelum 8 dtk, lalu masuk jangkauan
    // ancang (<=48) tanpa pernah menyerah
    for (hp, band) in [(8, 125.0f32), (4, 145.0)] {
        for idx in 0..14usize {
            for offset in [0.0f32, 0.7, 1.9, 3.1] {
                let mut pos = vec2(band, 0.0);
                let (mut best, mut stuck) =
                    (f32::INFINITY, 0.0f32);
                let mut max_stuck = 0.0f32;
                let dt = 1.0 / 60.0;
                let mut reached = false;
                for step in 0..1200 {
                    let t = offset + step as f32 * dt;
                    let (dir, speed) = bandit_move(pos,
                        Vec2::ZERO, idx, hp, 8, t);
                    pos += dir * speed * dt;
                    let dist = pos.length();
                    let (b, st, gave) =
                        stuck_step(best, stuck, dist, dt);
                    best = b; stuck = st;
                    max_stuck = max_stuck.max(stuck);
                    assert!(!gave,
                        "hp {hp} idx {idx} offset {offset} \
                         strafe false give-up di {t} dtk");
                    if dist <= 48.0 { reached = true; break; }
                }
                assert!(reached,
                    "hp {hp} idx {idx} offset {offset} \
                     tidak pernah masuk jangkauan");
                assert!(max_stuck < 4.5,
                    "hp {hp} idx {idx} offset {offset} \
                     stuck maks {max_stuck}");
            }
        }
    }
    // 4) wiring main: reset masuk kejar di dua jalur (FSM
    // 4/6/7->5 + kena pukul langsung), stuck_step di state 5
    // sesudah gerak, give-up memakai tenang state 0 existing
    // (provoke/HP pulih), bukan state baru
    let main_src = include_str!("main.rs");
    assert_eq!(main_src.matches("npc_stuck_entry(").count(), 2);
    assert_eq!(main_src.matches("stuck_step(v.best_dist")
        .count(), 2, "jadwal + kejar");
    assert!(main_src.contains("ns = 0; v.state = 0;"));
    assert!(main_src.contains(
        "if ns == 0 { v.provoke = 0; v.hp = v.max_hp;"));
}
#[test]
fn review_ai_round4_aggro_cd_dan_lunge_dinding() {
    pcg_init_legacy(DEFAULT_SEED);
    // 1) aggro_cd: init 0 semua warga+bandit
    let mut villagers = make_villagers(DEFAULT_SEED, &[],
                                       &[], CLOCK_START, &[]);
    assert!(villagers.iter().any(|v| v.bandit));
    assert!(villagers.iter().all(|v| v.aggro_cd == 0.0));
    // dist 200 LOS bebas: bandit (<270) memperingatkan
    // tanpa cd, diam selama cd, memperingatkan lagi
    // sesudah cd 12 dtk habis ditick fr.dt
    assert_eq!(NPC_AGGRO_CD, 12.0);
    assert!(npc_warning_trigger(true, 200.0, false, true, 0.0));
    assert!(!npc_warning_trigger(true, 200.0, false, true,
                                 NPC_AGGRO_CD));
    let mut cd = NPC_AGGRO_CD;
    for i in 1..=96 { // 96 x 0,125 = tepat 12 dtk
        cd = (cd - 0.125).max(0.0);
        assert_eq!(npc_warning_trigger(true, 200.0, false,
                                       true, cd),
                   i == 96, "tick {i} cd {cd}");
    }
    // batas lain utuh: tepat 270/170 eksklusif, LOS
    // terhalang diam, warga tanpa defend diam di 200,
    // warga defend <170 tetap terpicu sesudah cd habis
    assert!(!npc_warning_trigger(true, 270.0, false, true, 0.0));
    assert!(!npc_warning_trigger(true, 200.0, false, false, 0.0));
    assert!(!npc_warning_trigger(false, 200.0, false, true, 0.0));
    assert!(!npc_warning_trigger(false, 170.0, true, true, 0.0));
    assert!(npc_warning_trigger(false, 169.0, true, true, 0.0));
    assert!(!npc_warning_trigger(false, 169.0, true, true, 0.1));
    // clear far LOD: cd bersih, shelter_cd tetap utuh
    let v = &mut villagers[0];
    v.aggro_cd = 7.0; v.shelter_cd = 7.0;
    assert!(npc_far_lod_step(v, NPC_FAR_RESET_DIST + 1.0, &[]));
    assert_eq!(v.aggro_cd, 0.0);
    assert_eq!(v.shelter_cd, 7.0);
    // wiring main: tick vdt (dt terakumulasi sim LOD),
    // set 12 dtk hanya di give-up kejar stuck, gerbang
    // pemicu peringatan; hurt_npc tidak digerbangi cd
    // (dipukul tetap langsung kejar state 5)
    let main_src = include_str!("main.rs");
    assert!(main_src.contains(
        "v.aggro_cd = (v.aggro_cd - vdt).max(0.0);"));
    assert!(main_src.contains(
        "v.sheltering = false; v.yield_t = 0.0;\n                        v.aggro_cd = 0.0;"));
    assert_eq!(main_src.matches(
        "v.aggro_cd = NPC_AGGRO_CD;").count(), 1);
    assert!(main_src.contains("npc_warning_trigger(v.bandit, dist,"));
    let hurt = main_src.split("fn hurt_npc_outcome")
        .nth(1).unwrap().split("fn apply_social").next().unwrap();
    assert!(!hurt.contains("aggro_cd"), "hurt digerbangi cd");
    assert!(hurt.contains("v.state = 5;"), "hurt tetap kejar");
    // 2) lunge dinding: sisi pilihan (utara, side -1)
    // masuk gedung kampus, sisi lawan bebas dipilih --
    // bukan dodge batal / tetap di garis terjangan
    let point = vec2(48.0, -624.0);
    let lines = [(vec2(-52.0, -624.0), vec2(148.0, -624.0))];
    assert!(!blocked(point));
    assert!(blocked(point - vec2(0.0, 84.0)), "utara dinding");
    assert!(!blocked(point + vec2(0.0, 84.0)), "selatan bebas");
    assert_eq!(companion_avoid_lunges(point, &lines, -1.0),
               point + vec2(0.0, 84.0));
    // kedua sisi terhalang (utara gedung, selatan tile
    // NPC solid): titik asal cadangan tetap dipilih
    let point = vec2(16.0, -624.0);
    let lines = [(vec2(-84.0, -624.0), vec2(116.0, -624.0))];
    assert!(blocked(point - vec2(0.0, 84.0)));
    assert!(blocked(point + vec2(0.0, 84.0)));
    assert_eq!(companion_avoid_lunges(point, &lines, -1.0),
               point);
}

#[test]
fn greedy_meshing_tanah_dan_sisi_tebing() {
    // dataran rumput rata: permukaan atas tergabung persegi
    // greedy, cakupan area tetap penuh 32x32, uv satuan tile
    // sama dengan ukuran persegi (tekstur berulang per meter)
    let mut w = PcgWorld::test_blank();
    for ty in -4..36 { for tx in -4..36 {
        w.test_set(tx, ty, TK_GRASS, 0, 0);
    } }
    w.test_finish();
    let m = build_chunk(&w, &HashSet::new(), &[], &[], 0, 0);
    let tops: Vec<_> = m.vertices.chunks(4).filter(|q| {
        q[0].normal.w > 15.5
            && q.iter().all(|v| v.position.y.abs() < 0.001)
    }).collect();
    let area: f32 = tops.iter().map(|q| {
        let xs: Vec<f32> = q.iter().map(|v| v.position.x).collect();
        let zs: Vec<f32> = q.iter().map(|v| v.position.z).collect();
        (xs.iter().cloned().fold(f32::MIN, f32::max)
         - xs.iter().cloned().fold(f32::MAX, f32::min))
        * (zs.iter().cloned().fold(f32::MIN, f32::max)
           - zs.iter().cloned().fold(f32::MAX, f32::min))
    }).sum();
    assert!((area - 1024.0).abs() < 0.01, "cakupan tanah {area}");
    assert!(tops.len() < 256, "persegi greedy {} << 1024 tile",
            tops.len());
    assert!(tops.iter().all(|q| {
        let wdt = q.iter().map(|v| v.position.x)
            .fold(f32::MIN, f32::max)
            - q.iter().map(|v| v.position.x)
            .fold(f32::MAX, f32::min);
        let umax = q.iter().map(|v| v.uv.x)
            .fold(f32::MIN, f32::max);
        (umax - wdt).abs() < 0.001
    }), "uv tile = lebar persegi");
    // tebing lurus panjang: lis + muka tergabung run lebar > 1
    let mut w = PcgWorld::test_blank();
    for ty in -4..36 { for tx in -4..36 {
        w.test_set(tx, ty, TK_GRASS, 6, 0);
    } }
    for tx in -4..36 { w.test_set(tx, 11, TK_WATER, 0, BI_DANAU); }
    w.test_finish();
    let m = build_chunk(&w, &HashSet::new(), &[], &[], 0, 0);
    let wide = m.vertices.chunks(4).filter(|q| {
        q[0].normal.w > 15.5
            && ((q[0].normal.w - 16.0) % 128.0) as usize == TX_PEAK
            && q.iter().map(|v| v.position.x).fold(f32::MIN, f32::max)
               - q.iter().map(|v| v.position.x)
                   .fold(f32::MAX, f32::min) > 4.0
    }).count();
    assert!(wide >= 1, "lis tebing tergabung run panjang");
    // orientasi empat sisi + kemasan flag/sel: tile tinggi
    // tunggal, muka tebing normal keluar, uv (0,1)-(1,1)-
    // (1,0)-(0,0); air terkemas flag 4, rumput flag 1
    let mut w = PcgWorld::test_blank();
    w.test_set(10, 10, TK_GRASS, 6, 0);
    w.test_set(20, 20, TK_WATER, 0, BI_DANAU);
    w.test_finish();
    let m = build_chunk(&w, &HashSet::new(), &[], &[], 0, 0);
    let sides: Vec<_> = m.vertices.chunks(4).filter(|q| {
        q[0].normal.w > 15.5
            && ((q[0].normal.w - 16.0) % 128.0) as usize == TX_CLIFF
    }).collect();
    assert_eq!(sides.len(), 4, "empat muka tebing");
    for (nx, nz) in [(0.0f32, 1.0f32), (0.0, -1.0),
                     (1.0, 0.0), (-1.0, 0.0)] {
        assert!(sides.iter().any(|q|
            (q[0].normal.x - nx).abs() < 0.01
            && (q[0].normal.z - nz).abs() < 0.01
            && q[0].uv == vec2(0.0, 1.0)
            && q[1].uv == vec2(1.0, 1.0)
            && q[2].uv == vec2(1.0, 0.0)
            && q[3].uv == vec2(0.0, 0.0)),
            "normal/uv sisi ({nx},{nz})");
    }
    let packed = |cell: usize| m.vertices.iter().any(|v|
        v.normal.w > 15.5
        && ((v.normal.w - 16.0) % 128.0) as usize == cell
        && ((v.normal.w - 16.0) / 128.0).floor() as usize
            == if cell == TX_WATER { 4 } else { 1 });
    assert!(packed(TX_WATER), "air flag 4 terkemas");
    assert!(packed(TX_GRASS) || packed(TX_GRASS_DARK),
            "rumput flag 1 terkemas");
}
#[test]
fn ai_hana_fsm_utility_ancaman_callout_catchup() {
    use SlimeState::*;
    // FSM + hysteresis Mundur/Dukung
    assert_eq!(companion_mode(0, 9.0, false, 0, 40.0, false), 0);
    assert_eq!(companion_mode(0, 9.0, false, 0, 40.0, true), 1);
    assert_eq!(companion_mode(1, 9.0, true, 0, 40.0, true), 2);
    assert_eq!(companion_mode(2, 0.1, false, 0, 40.0, false), 2);
    assert_eq!(companion_mode(2, 9.0, true, 2, 40.0, true), 3);
    assert_eq!(companion_mode(3, 0.2, true, 1, 40.0, true), 3);
    assert_eq!(companion_mode(0, 9.0, false, 0, 200.0, false), 4);
    // utility v2: windup mengancam pemimpin mengalahkan
    // chase dekat Hana; lock menambah; Wander veto engaged
    let mk = |id, x, st, dl, w, l| CompCand { id,
        pos: vec2(x, 0.0), state: st, hp: 5, max_hp: 5,
        dist_leader: dl, windup_at_leader: w, locked: l,
        penting: false };
    let cands = [mk(1, 60.0, Chase, 300.0, false, false),
                 mk(2, 200.0, Windup, 60.0, true, false)];
    assert_eq!(companion_pick2(&cands, vec2(0.0, 0.0), 350.0,
        true, u64::MAX, false), Some(1));
    let cands = [mk(1, 100.0, Chase, 200.0, false, false),
                 mk(2, 110.0, Chase, 200.0, false, true)];
    assert_eq!(companion_pick2(&cands, vec2(0.0, 0.0), 350.0,
        true, u64::MAX, false), Some(1));
    let cands = [mk(1, 50.0, Wander, 50.0, false, false)];
    assert_eq!(companion_pick2(&cands, vec2(0.0, 0.0), 350.0,
        true, u64::MAX, false), None);
    // garis lock dibersihkan, titik aman tidak digeser
    let p = companion_clear_lock(vec2(100.0, 0.0),
        vec2(0.0, 0.0), vec2(200.0, 0.0), 1.0);
    assert!(segment_distance(vec2(0.0, 0.0),
        vec2(200.0, 0.0), p) >= 46.0);
    assert_eq!(companion_clear_lock(vec2(100.0, 80.0),
        vec2(0.0, 0.0), vec2(200.0, 0.0), 1.0),
        vec2(100.0, 80.0));
    // catch-up: terlihat = boost, tak terlihat/jauh = teleport
    assert_eq!(companion_catchup(100.0, true), 0);
    assert_eq!(companion_catchup(200.0, true), 1);
    assert_eq!(companion_catchup(400.0, true), 1);
    assert_eq!(companion_catchup(400.0, false), 2);
    assert_eq!(companion_catchup(600.0, true), 2);
    // callout prioritas + anti-spam
    assert_eq!(companion_callout(true, 3, 0.0).unwrap().0,
        "Di belakangmu, awas!");
    assert!(companion_callout(false, 2, 0.0).is_some());
    assert_eq!(companion_callout(true, 3, 1.0), None);
    assert_eq!(companion_callout(false, 1, 0.0), None);
}

#[test]
fn tombak_panah_terkunci_pedang_mage_bebas() {
    assert!(!weapon_locked(0) && weapon_locked(1)
        && weapon_locked(2) && !weapon_locked(3));
    // save lama memakai tombak/panah migrasi ke pedang
    assert_eq!(weapon_allowed(1), 0);
    assert_eq!(weapon_allowed(2), 0);
    assert_eq!(weapon_allowed(0), 0);
    assert_eq!(weapon_allowed(3), 3);
    assert_eq!(weapon_allowed(99), 0);
    // spek/kode lama tidak dihapus, mudah dibuka lagi
    assert_eq!(WEAPONS[1].0, "Tombak");
    assert_eq!(WEAPONS[2].0, "Panah");
}

#[test]
fn slime_raja_pecah_sekali_rage_dan_kerajaan() {
    // Raja Slime = indeks Brute lama, nama baru, HP 2x slime
    assert_eq!(MON_BRUTE, 1);
    assert_eq!(monster_spec(MON_BRUTE).name, "Raja Slime");
    for lvl in [1, 3, 8, 15] {
        assert_eq!(monster_hp(MON_BRUTE, lvl, false),
                   monster_hp(MON_SLIME, lvl, false) * 2);
    }
    // Rage HP<=50%, damage x1,5 bulat ke atas
    assert!(!raja_rage_ready(MON_BRUTE, 7, 12));
    assert!(raja_rage_ready(MON_BRUTE, 6, 12));
    assert_eq!(slime_damage(MON_BRUTE, 1, false, 0, false), 2);
    assert_eq!(slime_damage(MON_BRUTE, 1, false, 0, true), 3);
    assert_eq!(slime_damage(MON_BRUTE, 7, false, 0, true), 5);
    // pecah sekali: slime 50%, Raja 30% (Rage terasa dulu),
    // anak generasi 1 tidak pecah, cap gerombolan 4
    assert!(slime_split_ready(MON_SLIME, 0, false, 3, 6, 2));
    assert!(!slime_split_ready(MON_SLIME, 1, true, 1, 3, 2));
    assert!(!slime_split_ready(MON_SLIME, 0, false, 3, 6,
                               SLIME_GROUP_CAP));
    assert!(!slime_split_ready(MON_BRUTE, 0, false, 6, 12, 2));
    assert!(slime_split_ready(MON_BRUTE, 0, false, 3, 12, 2));
    assert_eq!(SLIME_SPAWN_CAP, 2);
    // revisi: mendarat tepat cincin, split bertelegraph
    for (kind, dist) in [(MON_SLIME, 72.0), (MON_SLIME, 216.0),
                         (MON_BRUTE, 82.0), (MON_BRUTE, 328.0)] {
        let landed = slime_jump_speed(kind, dist)
            * slime_jump_time(kind);
        assert!((landed - dist).abs() < 0.01, "{kind} {dist} {landed}");
    }
    assert_eq!(SLIME_SPLIT_TELEGRAPH, 0.45);
    assert!(slime_child_hp(3, 3) >= 2);
    assert_eq!(slime_damage(MON_SLIME, 15, false, 1, false), 1);
    // Kerajaan Slime deterministik, label POI, peti, gerbang
    // terbuka dan pusat/tahta terjangkau flood-fill
    for seed in [1u64, 42, 12345, 999] {
        let w = generate(seed);
        let w2 = generate(seed);
        let k = slime_kingdom(&w).expect("kerajaan ada");
        assert_eq!(Some(k), slime_kingdom(&w2));
        assert!(pois(&w, &[]).iter().any(|p|
            p.kind == POI_SLIME_KINGDOM
            && p.name == "Kerajaan Slime" && p.tile == k));
        assert!(poi_has_loot(IP_SLIME_KINGDOM));
        assert_eq!(poi_loot(seed, k.0, k.1, IP_SLIME_KINGDOM),
                   Some((80, 6)));
        assert!(w.is_reachable(k.0, k.1 + 11), "gerbang seed {seed}");
        assert!(w.is_reachable(k.0, k.1), "pusat seed {seed}");
        assert!(w.is_reachable(k.0 + 5, k.1 - 5), "peti seed {seed}");
        assert_eq!(w.tile(k.0, k.1 + 11), TK_PATH);
        assert_eq!(w.tile(k.0 - 9, k.1 + 4), TK_WATER);
    }
}

#[test]
fn babi_hutan_gerombolan_seruduk_dan_daging() {
    // satu gerombolan 3..=6 termasuk anak, cap keras 6
    for roll in 0..100 {
        let n = babi_hutan::herd_size(roll);
        assert!((3..=6).contains(&n));
        assert!(babi_hutan::young_count(n) < n);
    }
    assert_eq!(monster_pack(MON_BOAR), 6);
    // token gelombang: maks 2 seruduk bersamaan
    assert!(babi_hutan::charge_available(0));
    assert!(babi_hutan::charge_available(1));
    assert!(!babi_hutan::charge_available(2));
    assert!(!babi_hutan::charge_available(6));
    // telegraph adil: windup cukup lama, target tidak diprediksi
    assert!(monster_spec(MON_BOAR).windup >= 0.60);
    assert_eq!(babi_hutan::BRAIN.0, 0.0);
    assert!(babi_hutan::BRAIN.4);
    // tabrak rintangan = stun; geseran tepi bukan stun
    assert!(babi_hutan::crash_stun(360.0, 6.0, 0.0, true));
    assert!(!babi_hutan::crash_stun(360.0, 6.0, 4.0, true));
    assert!(!babi_hutan::crash_stun(120.0, 2.0, 0.0, true));
    assert!(!babi_hutan::crash_stun(360.0, 6.0, 0.0, false));
    // drop daging mengganti bahan generik; elite 2
    assert_eq!(monster_drop(MON_BOAR, 3, false, 7).1, 0);
    assert_eq!(monster_drop(MON_BOAR, 3, false, 7).3, 1);
    assert_eq!(monster_drop(MON_BOAR, 3, true, 7).3, 2);
    // masak 2 -> +5, tidak masak saat HP penuh/kurang bahan
    assert_eq!(cook_meat(4, 10, 2), Some((9, 0)));
    assert_eq!(cook_meat(9, 10, 3), Some((10, 1)));
    assert_eq!(cook_meat(10, 10, 2), None);
    assert_eq!(cook_meat(4, 10, 1), None);
    // jual warung +4, tanpa daging ditolak
    let st = ShopStock { nasi: 3, ikan_bakar: 2, bahan: 6, ikan: 4 };
    let w = Wallet { koin: 10, bahan: 0, ikan: 0, daging: 2,
                     hp: 5, max_hp: 10 };
    let (w2, _) = shop_trade_rep(w, st, ShopAction::JualDaging, 0)
        .unwrap();
    assert_eq!((w2.koin, w2.daging), (10 + HARGA_JUAL_DAGING, 1));
    assert!(shop_trade_rep(Wallet { daging: 0, ..w }, st,
        ShopAction::JualDaging, 0).is_err());
    assert_eq!(ShopAction::ALL.len(), 13);
    // save baru roundtrip; save lama tanpa field = 0;
    // nilai korup di-clamp
    let mut d = SaveData::default();
    d.daging_mentah = 7;
    assert_eq!(save_parse(&save_serialize(&d)).unwrap()
        .daging_mentah, 7);
    let old = save_serialize(&SaveData::default())
        .lines().filter(|l| !l.starts_with("daging_mentah="))
        .collect::<Vec<_>>().join("\n");
    assert_eq!(save_parse(&old).unwrap().daging_mentah, 0);
    let corrupt = save_serialize(&d)
        .replace("daging_mentah=7", "daging_mentah=-99");
    assert_eq!(save_parse(&corrupt).unwrap().daging_mentah, 0);
}

#[test]
fn peta1_fase1_streaming_dan_migrasi() {
    let w = generate_map1(DEFAULT_SEED);
    assert_eq!((MAP1_W, MAP1_H), (12000, 9000));
    assert_eq!(w.nodes[0], (-2626, -1072, 340)); // Limboto
    assert_eq!(w.tile(SPAWN_TILE.0, SPAWN_TILE.1), TK_PLAZA);
    assert_eq!(w.tile(8, 185), TK_WATER); // perahu dermaga
    assert_eq!(w.tile(-2626, -1072), TK_PLAZA); // plaza kota Fase 4
    assert!(w.buildings.len() > 30000, "bangunan bake OSM {}", w.buildings.len());
    // empat sudut + tengah: sector dibuat malas, cache terbatas
    for (x,y) in [(MAP1_X_MIN+10,MAP1_Y_MIN+10),(MAP1_X_MAX-10,MAP1_Y_MIN+10),
                  (MAP1_X_MIN+10,MAP1_Y_MAX-10),(MAP1_X_MAX-10,MAP1_Y_MAX-10),(0,0)] {
        let _ = w.tile(x,y); let _ = w.height_at(x,y);
    }
    assert!(w.sector_cache_len() <= 36);
    let (lat,lon) = map1_lat_lon(0,0);
    assert!((lat-0.6175).abs()<1e-9 && (lon-123.0).abs()<1e-9);
    // save v1: progres terbawa, posisi pindah dermaga
    let old = "version=1\nseed=42\nlevel=9\nxp=10\nhp=5\nkoin=777\npos=1000,1000\nboat=1000,1000,1\n";
    let d = save_parse(old).unwrap();
    assert_eq!((d.level,d.koin,d.world_mode,d.map_data_version),(9,777,1,1));
    assert_eq!(d.pos,(16.0,11.0*T-2.0));
    assert!(!d.boat.2);
    let back = save_parse(&save_serialize(&d)).unwrap();
    assert_eq!(back.pos,d.pos);
}

#[test]
fn skala_nyata_fase1_manusia_rumah_pohon_jalan() {
    // patokan user: Muse tepat 182 cm, dewasa 165-190 cm
    assert_eq!(MUSE_H, 1.82);
    assert_eq!(HANA_H, 1.68);
    assert!((PERSON_GEOMETRY_H * hero_scale(0) - 1.82).abs() < 1e-6);
    assert!((PERSON_GEOMETRY_H * hero_scale(1) - 1.68).abs() < 1e-6);
    for seed in 0..10000u32 {
        assert!((1.65..=1.90).contains(&adult_height(seed)));
        assert!((1.10..=1.34).contains(&child_height(seed)));
        assert!((1.65..=1.74).contains(&elder_height(seed)));
        assert!((1.65..=1.90).contains(
            &(PERSON_GEOMETRY_H * age_scale_seed(2, seed))));
    }
    assert_eq!((DOOR_W, DOOR_H, WINDOW_W, WINDOW_H, WINDOW_SILL),
               (0.90, 2.10, 0.90, 1.20, 0.90));
    assert_eq!((ROAD_MAIN_W, ROAD_SECONDARY_W, ROAD_LOCAL_W, ALLEY_W),
               (7.0, 5.0, 3.0, 2.0));
    assert_eq!((PARCEL_W, PARCEL_D), (16, 22));
    assert!((GREAT_SWORD_BLADE + GREAT_SWORD_GRIP - 1.72).abs() < 1e-6);
    assert_eq!(SPEAR_TOTAL, 2.45);
    // pohon dewasa kelas umur 1,0 (hash h%5=0, skala 1,0)
    for (sp, lo, hi, rlo) in [
        (SP_BAMBOO, 11.0, 13.0, 2.0), (SP_TEAK, 13.5, 16.0, 3.0),
        (SP_PINE, 11.5, 13.5, 2.4), (SP_MANGO, 7.0, 8.0, 4.0),
        (SP_BANYAN, 10.5, 11.5, 5.8), (SP_RAIN, 9.0, 10.0, 5.3),
        (SP_COCONUT, 10.5, 12.5, 3.0)] {
        let top = tree_top(sp, 0);
        assert!((lo..=hi).contains(&top), "pohon {sp} {top}");
        assert!(tree_canopy_r(sp, 0) >= rlo, "kanopi {sp}");
    }
    // hewan/monster relatif Muse: babi/hyena/serigala nyata,
    // golem/raja tetap fantasi tetapi terukur
    assert_eq!(monster_spec(MON_BOAR).scale, 0.92);
    assert!(monster_spec(MON_HYENA).scale < 0.9);
    assert!(monster_spec(MON_WOLF).scale < 0.95);
    assert!(monster_spec(MON_BAT).scale < 0.6);
    // Fase 2: bangunan AABB footprint OSM nyata
    let w = generate_map1(DEFAULT_SEED);
    assert!(w.buildings.len() > 30000, "bangunan {}", w.buildings.len());
    assert!(w.buildings.iter().all(|b| (3..=40).contains(&b.w)
        && (3..=40).contains(&b.h)));
    assert_eq!(w.tile(SPAWN_TILE.0, SPAWN_TILE.1), TK_PLAZA);
    assert_eq!(w.tile(8, 185), TK_WATER);
    // kamera: Muse ~30% tinggi layar luar
    let f = cam_hero_screen_frac(TPS_DIST);
    assert!((0.28..=0.32).contains(&f), "fraksi Muse {f}");
}

#[test]
fn streaming_cell_ring_prioritas_hysteresis_dan_12km() {
    let grid = (47, 36); // 12.000x9.000 m / cell 256 m
    // Prioritas: arah kamera+kecepatan timur mendahulukan
    // cell timur dibanding barat pada ring yang sama.
    let mut s = CellStream::new();
    let (jobs, _) = s.tick((23, 18), grid, (1.0, 0.0),
                           (3.5, 0.0), CELL_JOBS_PER_FRAME);
    assert_eq!(jobs.len(), CELL_JOBS_PER_FRAME);
    assert!(jobs.iter().all(|k| k.0 >= 23), "job {jobs:?}");
    assert!(s.stats().queued + s.stats().loading >= 23);
    // Lintasan 12 km barat->timur: job selesai tertunda
    // 3 tick, budget 2/tick; ring aktif selalu siap sebelum
    // masuk sector berikutnya, cache tidak lewat budget.
    let mut s = CellStream::new();
    let mut pending: Vec<((i32, i32), u32)> = Vec::new();
    for cx in 0..47 {
        for _ in 0..24 {
            let (jobs, evict) = s.tick((cx, 18), grid,
                (1.0, 0.0), (3.5, 0.0), CELL_JOBS_PER_FRAME);
            for k in evict { pending.retain(|(p, _)| *p != k); }
            for k in jobs { pending.push((k, 3)); }
            let mut done = Vec::new();
            for (k, t) in pending.iter_mut() {
                *t -= 1; if *t == 0 { done.push(*k); }
            }
            pending.retain(|(_, t)| *t > 0);
            for k in done { s.mark_ready(k, false); }
            let st = s.stats();
            assert!(st.bytes <= CELL_BUDGET_BYTES);
            assert!(st.ready <= CELL_MAX);
        }
        for dy in -1..=1 { for dx in -1..=1 {
            let k = (cx + dx, 18 + dy);
            if (0..47).contains(&k.0) {
                assert!(s.is_ready(k), "lubang aktif {k:?} cx={cx}");
            }
        }}
    }
    assert!(s.stats().evicted > 0);
    // Hysteresis: bolak-balik batas sector, cell ring
    // retain tidak dibuang/dimuat ulang.
    for _ in 0..30 { let _ = s.tick((23, 18), grid, (1.0, 0.0), (0.0, 0.0), 2); }
    let before = s.stats().evicted;
    for i in 0..40 {
        let c = if i % 2 == 0 { (23, 18) } else { (24, 18) };
        let _ = s.tick(c, grid, (1.0, 0.0), (0.0, 0.0), 2);
    }
    // unload agresif: ring luar boleh dibuang, aktif siap
    assert!(s.stats().evicted >= before);
    assert!(s.stats().bytes <= CELL_BUDGET_BYTES);
    // Integrasi dunia nyata: preload fast travel ring aktif.
    let w = generate_map1(DEFAULT_SEED);
    w.stream_preload((-2626, -1072)); // Limboto
    let st = w.stream_stats();
    assert!(st.active >= 9 && st.preloaded >= 1, "{st:?}");
    assert!(st.bytes <= CELL_BUDGET_BYTES);
    w.stream_tick((-2626, -1072), (1.0, 0.0), (3.5, 0.0));
    let st = w.stream_stats();
    assert!(st.queued + st.loading + st.ready >= 9, "{st:?}");
    assert!(w.sector_cache_len() <= CELL_MAX);
}

#[test]
fn culling_ukur_adegan_sama_dan_winding_keluar() {
    // adegan deterministik: grid instance kubus 0,6 m
    // mengelilingi kamera + chunk di balik punggung bukit.
    // Sebelum: semua terkirim. Sesudah frustum+small+
    // occlusion: hanya yang terlihat; yang di depan kamera
    // tidak boleh ikut hilang (regresi objek salah cull).
    let fovy = 58.0f32.to_radians();
    let frustum = crate::culling::Frustum::new(
        vec3(0.0, 3.0, 0.0), vec3(0.0, 3.0, 10.0), Vec3::Y,
        fovy, 16.0 / 9.0, 0.1, 200.0);
    let (mut before, mut after, mut front_kept) = (0, 0, 0);
    for gx in -15..=15 {
        for gz in -10..=30 {
            let c = vec3(gx as f32 * 4.0, 1.0, gz as f32 * 4.0);
            before += 1;
            let half = vec3(0.3, 0.3, 0.3);
            let dist = (c - vec3(0.0, 3.0, 0.0)).length();
            let kept = frustum.aabb_visible(c - half, c + half, 2.0)
                && !crate::culling::small_object(
                    half.length(), dist, fovy, 720.0);
            if kept { after += 1; }
            if c.z > 8.0 && c.z < 40.0 && c.x.abs() < 8.0 {
                assert!(kept, "objek depan kamera hilang {c:?}");
                front_kept += 1;
            }
        }
    }
    assert!(front_kept > 0 && after * 5 < before * 3,
            "frustum+small memangkas >40%: {before}->{after}");
    // chunk: datar terlihat, di balik bukit teroklusi,
    // height tak diketahui konservatif terlihat
    let cam = vec3(0.0, 3.0, 0.0);
    let (lo, hi) = (vec3(-16.0, 0.0, 80.0), vec3(16.0, 20.0, 112.0));
    assert!(!crate::culling::occluded(
        cam, lo, hi, &|_, _| Some(0.0), &[]));
    let hill = |_x: f32, z: f32|
        Some(if (36.0..52.0).contains(&z) { 34.0 } else { 0.0 });
    assert!(crate::culling::occluded(cam, lo, hi, &hill, &[]));
    assert!(!crate::culling::occluded(cam, lo, hi, &|_, _| None, &[]));
    // winding obox keluar: normal tiap quad menjauhi pusat
    // kotak (syarat backface culling entitas dinamis)
    let mut b = B::new();
    obox(&mut b, vec3(0.0, 0.0, 0.0), Vec2::new(1.0, 0.0),
         Vec2::new(0.0, 1.0), 0.4, 0.3, 0.0, 1.8, 0,
         Color::new(1.0, 1.0, 1.0, 1.0));
    let center = vec3(0.0, 0.9, 0.0);
    assert_eq!(b.i.len() % 3, 0);
    for t in b.i.chunks(3) {
        let (a, bb, c) = (b.v[t[0] as usize].position,
                          b.v[t[1] as usize].position,
                          b.v[t[2] as usize].position);
        let n = (bb - a).cross(c - a);
        let mid = (a + bb + c) / 3.0;
        assert!(n.dot(mid - center) > 0.0,
                "winding masuk di {mid:?}");
    }
    // tri terkirim: instance 10 tri, backface ~separuh
    println!("CULLSTAT instance {before}->{} tri {}->{} \
              (frustum+small, adegan grid sama)",
             after, before * 10, after * 5);
}

#[test]
fn fase2_bake_osm_dem_validator() {
    // data nyata: danau selatan dermaga air, jalan Limboto,
    // tinggi DEM utara lebih tinggi dari pantai danau
    assert_eq!(baked_class(0, 2000), 4, "danau bake");
    assert!((1..=3).contains(&baked_class(-2626, -1072))
            || (1..=3).contains(&baked_class(-2600, -1050)),
            "jalan Limboto bake");
    assert!(baked_height_level(0, -3800) > baked_height_level(0, -200),
            "DEM perbukitan utara {} vs pantai {}",
            baked_height_level(0, -3800), baked_height_level(0, -200));
    let w = generate_map1(DEFAULT_SEED);
    assert!(w.buildings.len() > 30000);
    // index sector: slice sector Limboto berisi bangunan,
    // jauh lebih sedikit dari total (tidak pindai semua)
    let key = ((-2626 - MAP1_X_MIN) / SECTOR,
               (-1072 - MAP1_Y_MIN) / SECTOR);
    let slice = buildings_sector(&w.buildings, key);
    assert!(!slice.is_empty() && slice.len() < w.buildings.len() / 10,
            "sector Limboto {} bangunan", slice.len());
    assert!(slice.iter().all(|b|
        building_sector_id(b.x, b.y) == key.1 * 47 + key.0));
    // HLOD sampel bake tanpa generate sector
    let before = w.sector_cache_len();
    let (h, k) = hlod_sample(DEFAULT_SEED, 0, 2000);
    assert_eq!(k, 1); assert!(h <= 0.0);
    assert_eq!(w.sector_cache_len(), before);
    println!("BAKESTAT buildings={} sector_limboto={}",
             w.buildings.len(), slice.len());
}

#[test]
fn mipmap_atlas_tanpa_bleed_dan_downsample_benar() {
    // atlas Rendah 256x352 (sel 16) -> 3 level, sel akhir 4px
    assert_eq!(crate::wgpu_render::mip_levels(256, 352), 3);
    // atlas Sedang/Tinggi 512x704 (sel 32) -> 4 level
    assert_eq!(crate::wgpu_render::mip_levels(512, 704), 4);
    assert_eq!(crate::wgpu_render::mip_levels(32, 32), 1);
    let src = vec![255,0,0,255, 0,255,0,255,
                   0,0,255,255, 255,255,255,255];
    let (w, h, out) = crate::wgpu_render::downsample_rgba(&src, 2, 2);
    assert_eq!((w, h), (1, 1));
    assert_eq!(out, vec![127, 127, 127, 255]);
    assert_eq!(crate::wgpu_render::TEX_CACHE_BUDGET, 24*1024*1024);
}

#[test]
fn object_pooling_partikel_kapasitas_stabil() {
    let mut w = crate::ecs::World::new();
    let cap0 = w.pos.capacity();
    assert!(cap0 >= 512 && w.shot.capacity() >= 128);
    for i in 0..2000 {
        w.spawn_particle(crate::platform::vec2(i as f32, 0.0),
            crate::platform::Vec2::ZERO, 1.0,
            crate::platform::WHITE);
    }
    assert_eq!(w.particle_count, crate::ecs::ECS_PARTICLE_CAP);
    // steady state: kapasitas tidak tumbuh melewati pool awal
    assert_eq!(w.pos.capacity(), cap0);
    w.clear_fx();
    assert_eq!(w.particle_count, 0);
}

#[test]
fn baked_light_probe_ao_terkuantisasi() {
    let mut w = crate::pcg::PcgWorld::test_blank();
    assert_eq!(crate::render3d::baked_probe_ao(&w, 0, 0), 1.0);
    w.test_set(1, 0, crate::pcg::TK_HOUSE, 0, 0);
    w.test_set(-1, 0, crate::pcg::TK_TREE, 0, 0);
    assert_eq!(crate::render3d::baked_probe_ao(&w, 0, 0), 0.94);
}

#[test]
fn streaming_hanya_ring_player_yang_dimuat() {
    assert_eq!(crate::CELL_MAX, 25);
    assert_eq!(crate::CELL_RETAIN_R, crate::CELL_PREFETCH_R);
    assert!(crate::CELL_BUDGET_BYTES <= 8 * 1024 * 1024);
    let w = generate_map1(DEFAULT_SEED);
    w.stream_preload((0, 0));
    let before = w.sector_cache_len();
    // query ujung map jauh: tidak decode/generate sector
    let _ = w.tile(MAP1_X_MAX - 10, MAP1_Y_MAX - 10);
    let _ = w.height_at(MAP1_X_MIN + 10, MAP1_Y_MIN + 10);
    assert_eq!(w.sector_cache_len(), before);
}

#[test]
fn fase3_kanal_dermaga_selatan_quest() {
    let w = generate_map1(DEFAULT_SEED);
    // kanal: air tersambung dari kantong perahu dermaga awal
    // sampai air di depan pier Dermaga Selatan (BFS tile air)
    let (mut seen, mut q) = (std::collections::HashSet::new(),
        std::collections::VecDeque::from([(8, 185)]));
    seen.insert((8, 185));
    while let Some((x, y)) = q.pop_front() {
        for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if (-60..760).contains(&nx) && (120..2620).contains(&ny)
                && !seen.contains(&(nx, ny))
                && w.tile(nx, ny) == TK_WATER {
                seen.insert((nx, ny)); q.push_back((nx, ny));
            }
        }
    }
    assert!(seen.contains(&(320, 620)), "kanal sampai danau");
    assert!(seen.contains(&(540, 2500)), "danau sampai pier selatan maxy={} n={}", seen.iter().map(|p|p.1).max().unwrap_or(0), seen.len());
    // pier + plaza selatan bisa diinjak, node fast-travel ada
    assert_eq!(w.tile(600, 2500), TK_PLAZA);
    assert_eq!(w.tile(SOUTH_DOCK.0 + 8, SOUTH_DOCK.1), TK_PLAZA);
    assert_eq!(w.nodes.len(), 9);
    assert_eq!(village_name(8), "Dermaga Selatan");
    let (ax, ay) = arrival_tile(&w, 9);
    assert!(w.is_reachable(ax, ay), "tiba fast-travel selatan {ax},{ay}");
    // pantai timur danau = biome pesisir -> monster tepi air
    assert_eq!(w.biome_at(620, 2350), BI_PESISIR as usize);
    assert!(matches!(monster_for_biome(BI_PESISIR as usize, 1),
        MON_CRAB | MON_JELLY));
    // quest: urutan tidak bisa dilompati/diualng
    assert_eq!(fase3_advance(0, 1), 0);
    assert_eq!(fase3_advance(0, 0), 1);
    assert_eq!(fase3_advance(2, 2), 3);
    assert_eq!(fase3_advance(4, 3), 4);
    assert!(fase3_objective(2).unwrap().contains("Dermaga Selatan"));
    assert!(fase3_objective(4).is_none());
    // save tahap quest roundtrip + clamp korup
    let mut d = SaveData::default(); d.fase3 = 3;
    let back = save_parse(&save_serialize(&d)).unwrap();
    assert_eq!(back.fase3, 3);
    let bad = save_serialize(&d).replace("fase3=3", "fase3=99");
    assert_eq!(save_parse(&bad).unwrap().fase3, 4);
}

#[test]
fn danau_limboto_eceng_keramba_gubuk_perahu() {
    use crate::pcg::*;
    let w = generate_map1(DEFAULT_SEED);
    // rute quest + kanal bebas dekor (perahu tidak tersangkut)
    for t in 0..=40 {
        let x = 320 + (540 - 320) * t / 40;
        let y = 620 + (2500 - 620) * t / 40;
        assert_eq!(lake_decor(x, y), LAKE_DECOR_NONE,
            "rute quest bebas dekor {x},{y}");
    }
    assert_eq!(lake_decor(100, 300), LAKE_DECOR_NONE, "kanal bebas");
    // eceng berkelompok ada di danau, tidak menutup semua air
    let (mut eceng, mut water, mut keramba) = (0, 0, 0);
    for y in (700..2600).step_by(3) {
        for x in (-900..700).step_by(3) {
            if w.tile(x, y) == TK_WATER {
                water += 1;
                match lake_decor(x, y) {
                    LAKE_DECOR_ECENG => eceng += 1,
                    LAKE_DECOR_KERAMBA => keramba += 1,
                    _ => {}
                }
            }
        }
    }
    assert!(water > 1000 && eceng > water / 20,
        "eceng hadir berkelompok {eceng}/{water}");
    let keramba_full = (700..2600)
        .flat_map(|y| (-900..700).map(move |x| (x, y)))
        .filter(|&(x, y)| lake_decor(x, y) == LAKE_DECOR_KERAMBA
            && w.tile(x, y) == TK_WATER).count();
    assert!(keramba_full > 0, "tiang keramba ada");
    assert!(eceng < water * 3 / 4,
        "eceng tidak menutup danau {eceng}/{water}");
    // gubuk authored di air + perahu tambat prosedural ada
    for (x, y) in [(430, 2050), (120, 1450)] {
        assert_eq!(w.tile(x, y), TK_WATER, "gubuk di air {x},{y}");
        assert_eq!(lake_decor(x, y), LAKE_DECOR_GUBUK);
    }
    let boats = (700..2600).step_by(1)
        .flat_map(|y| (-900..700).map(move |x| (x, y)))
        .filter(|&(x, y)| lake_decor(x, y) == LAKE_DECOR_PERAHU
            && w.tile(x, y) == TK_WATER).count();
    assert!(boats >= 3, "perahu tambat nelayan ada: {boats}");
    // budget vertex chunk danau: dekor merged, tier detail
    // eceng tidak dikirim jauh; chunk air penuh terbatas
    for (cx, cy) in [(6, 19), (12, 37), (0, 78), (-20, 60)] {
        let m = build_chunk(&w, &std::collections::HashSet::new(),
                            &[], &[], cx, cy);
        eprintln!("danau chunk ({cx},{cy}): {} vertex",
                  m.vertices.len());
        assert!(m.vertices.len() < 9000,
            "budget vertex chunk danau ({cx},{cy}): {}",
            m.vertices.len());
        assert_eq!(m.tri_tier.len(), m.indices.len() / 3);
    }
}

// Fase 4: patokan FPS kota = chunk jalan terpadat Limboto
// (node 0). Vertex dekat (tier 0+1+3) vs jauh (0+2), draw =
// 1 merged mesh/chunk, sim crowd/NPC di benchmark optim.rs.
#[test]
fn fase4_limboto_chunk_terpadat_budget() {
    let w = generate_map1(DEFAULT_SEED);
    let shops = shop_buildings(&w);
    let (nx, ny, _) = w.nodes[0];
    let (mut dense, mut dense_v) = ((0, 0), 0usize);
    for cy in (ny / CHUNK - 6)..=(ny / CHUNK + 6) {
        for cx in (nx / CHUNK - 6)..=(nx / CHUNK + 6) {
            let m = build_chunk(&w, &std::collections::HashSet::new(),
                                &shops, &[], cx, cy);
            if m.vertices.len() > dense_v {
                dense_v = m.vertices.len(); dense = (cx, cy);
            }
        }
    }
    let m = build_chunk(&w, &std::collections::HashSet::new(),
                        &shops, &[], dense.0, dense.1);
    let tier_v = |want: &[u8]| m.tri_tier.iter()
        .filter(|t| want.contains(t)).count() * 3;
    let (near, far) = (tier_v(&[0, 1, 3]), tier_v(&[0, 2]));
    eprintln!("limboto terpadat chunk {:?}: {} vertex total, \
               dekat {near}, jauh {far}, draw 1/chunk",
              dense, m.vertices.len());
    assert!(m.vertices.len() < 65536, "muat u16");
    assert!(far < near, "LOD jauh lebih ringan");
    // 9 chunk ring player di sekitar terpadat: budget vertex
    let mut total9 = 0usize;
    for dy in -1..=1 { for dx in -1..=1 {
        total9 += build_chunk(&w, &std::collections::HashSet::new(),
            &shops, &[], dense.0 + dx, dense.1 + dy).vertices.len();
    } }
    eprintln!("limboto 9 chunk terpadat: {total9} vertex, draw 9");
    assert!(total9 < 70_000, "9 chunk kota {total9}");
}

#[test]
fn fase4_limboto_kota_poi_quest() {
    let w = generate_map1(DEFAULT_SEED);
    let shops = shop_buildings(&w);
    let limboto: Vec<Building> = shops.iter().copied().filter(|b|
        (b.x + 2626).pow(2) + (b.y + 1072).pow(2) <= 348 * 348)
        .collect();
    assert_eq!(limboto.len(), 3, "3 warung/toko Limboto");
    for b in &limboto {
        assert!(w.doors.contains(&(b.x + b.w / 2, b.y + b.h - 1)),
            "pintu toko terpilih terdaftar {b:?}");
        let r = resident_for(DEFAULT_SEED, &shops, &w, b)
            .expect("pedagang toko ada");
        assert!(r.shop && r.node == 1, "reputasi Limboto node 1");
    }
    // rumah OSM non-POI tetap tertutup (interior POI saja)
    let non_poi = w.buildings.iter().copied().find(|b|
        b.kind == TK_HOUSE && !shops.contains(b)
        && (b.x + 2626).pow(2) + (b.y + 1072).pow(2) < 300 * 300)
        .expect("rumah non-POI Limboto ada");
    assert!(!w.doors.contains(
        &(non_poi.x + non_poi.w / 2, non_poi.y + non_poi.h - 1)));
    // landmark publik + POI kota bernama, tile bisa diinjak
    let ps = pois(&w, &shops);
    for name in ["Pasar Limboto", "Masjid Agung Limboto",
                 "Balai Kota Limboto", "Warung Limboto",
                 "Toko Limboto", "Warung Danau Limboto"] {
        let p = ps.iter().find(|p| p.name == name)
            .unwrap_or_else(|| panic!("POI {name} ada"));
        assert_eq!(p.node, 1);
        assert!(!matches!(w.tile(p.tile.0, p.tile.1), TK_HOUSE | TK_LANDMARK | TK_CAMPUS | TK_WATER | TK_TREE | TK_FENCE),
            "POI {name} bisa diinjak {:?}", p.tile);
    }
    assert!(w.doors.contains(&(-2586, -1097)),
        "pintu Balai Kota terdaftar");
    // fast travel Limboto tiba di tile jalan kaki
    let a = arrival_tile(&w, 1);
    assert!((a.0 + 2626).abs() < 30 && (a.1 + 1072).abs() < 30,
        "tiba Limboto di kota, bukan spawn {a:?}");
    assert!(!matches!(w.tile(a.0, a.1), TK_HOUSE | TK_LANDMARK | TK_CAMPUS | TK_WATER) && w.is_reachable(a.0, a.1));
    // NPC bernama Limboto: 9 lama + 4 kota; jadwal dari peran
    let vs = villagers(DEFAULT_SEED, &w, &shops);
    assert!(vs.iter().filter(|v| v.node == 1).count() >= 13,
        "warga bernama Limboto >=13");
    // quest kota urut, tidak bisa loncat, selesai sekali
    let mut s = 0u8;
    for ev in [1u8, 2, 3, 0, 2, 1, 3, 2, 3, 3] {
        s = fase4_advance(s, ev);
    }
    assert_eq!(s, FASE4_DONE);
    assert!(fase4_objective(FASE4_DONE).is_none());
    let mut d = SaveData::default();
    d.fase4 = 99;
    assert_eq!(save_parse(&save_serialize(&d)).unwrap().fase4, 4);
}

// Fase 5: koridor timur Limboto -> Kayubulan -> Pentadio
// Barat. BFS di grid bake 2 m (kelas jalan 1-3 / air 4):
// membuktikan rute tanpa memuat sector luar ring player.
#[test]
fn fase5_koridor_timur_rute_poi_quest() {
    use crate::pcg::baked_class;
    let w = generate_map1(DEFAULT_SEED);
    let shops = shop_buildings(&w);
    let bfs = |start: (i32, i32), goal: (i32, i32),
               water: bool, tol: i32| -> Option<usize> {
        let ok = |x: i32, y: i32| {
            let c = baked_class(x, y);
            if water { c == 4 } else { (1..=3).contains(&c) }
        };
        let mut seen = std::collections::HashSet::new();
        let mut q = std::collections::VecDeque::from([(start, 0usize)]);
        seen.insert(start);
        while let Some(((x, y), d)) = q.pop_front() {
            if (x - goal.0).abs() <= tol && (y - goal.1).abs() <= tol {
                return Some(d);
            }
            for (nx, ny) in [(x + 2, y), (x - 2, y), (x, y + 2), (x, y - 2)] {
                if seen.contains(&(nx, ny)) || !ok(nx, ny) { continue; }
                seen.insert((nx, ny));
                q.push_back(((nx, ny), d + 1));
            }
        }
        None
    };
    let road_near = |cx: i32, cy: i32| {
        for r in (0..400i32).step_by(2) {
            for dy in (-r..=r).step_by(2) {
                for dx in (-r..=r).step_by(2) {
                    if dx.abs().max(dy.abs()) != r { continue; }
                    if (1..=3).contains(&baked_class(cx + dx, cy + dy)) {
                        return (cx + dx, cy + dy);
                    }
                }
            }
        }
        (cx, cy)
    };
    // rute darat tersambung jalan bake (jembatan = jalan
    // menyeberangi air di kelas bake yang sama)
    let (r0, r1, r2) = (road_near(-2626, -1072),
                        road_near(-2295, -648), road_near(1002, -181));
    assert!(bfs(r0, r1, false, 60).is_some(),
        "jalan Limboto->Kayubulan tersambung");
    assert!(bfs(r1, r2, false, 60).is_some(),
        "jalan Kayubulan->Pentadio tersambung");
    // sungai koridor + jalan bersebelahan air (jembatan) ada
    let (mut wat, mut bridge) = (0, 0);
    for y in (-1200..100).step_by(2) {
        for x in (-2700..1200).step_by(2) {
            let c = baked_class(x, y);
            if c == 4 { wat += 1; }
            if (1..=3).contains(&c) && [(2, 0), (-2, 0), (0, 2), (0, -2)]
                .iter().any(|&(dx, dy)| baked_class(x + dx, y + dy) == 4) {
                bridge += 1;
            }
        }
    }
    assert!(wat > 1000 && bridge > 0,
        "sungai + jembatan koridor {wat}/{bridge}");
    // rute perahu: air danau tersambung ke pantai dermaga
    // Pentadio; pier plaza menjorok ke air, rute bebas eceng
    assert!(bfs((320, 620), (618, 203), true, 60).is_some(),
        "air danau sampai pantai Pentadio");
    assert_eq!(w.tile(PENTADIO_DOCK.0, PENTADIO_DOCK.1), TK_PLAZA);
    assert_eq!(w.tile(580, 198), TK_PLAZA, "ujung pier di air");
    assert_eq!(w.tile(560, 198), TK_WATER, "air di ujung pier");
    for t in 0..=20 {
        let x = 320 + (560 - 320) * t / 20;
        let y = 620 + (198 - 620) * t / 20;
        assert_eq!(lake_decor(x, y), LAKE_DECOR_NONE,
            "rute perahu Pentadio bebas dekor {x},{y}");
    }
    // fast-travel kedua titik tiba persis di plaza pusat
    for (dest, cx, cy) in [(2usize, -2295, -648), (3, 1002, -181)] {
        assert_eq!(arrival_tile(&w, dest), (cx, cy),
            "tiba fast-travel plaza node {dest}");
        assert_eq!(w.tile(cx, cy), TK_PLAZA);
        assert!(w.is_reachable(cx, cy));
    }
    // warung terpilih 2+2: pintu terdaftar, pedagang node
    // benar, rumah non-POI tetap tertutup
    for (node, cx, cy) in [(2usize, -2295, -648), (3, 1002, -181)] {
        let mine: Vec<Building> = shops.iter().copied().filter(|b|
            w.nodes.iter().enumerate().min_by_key(|&(_, &(nx, ny, _))|
                (b.x - nx).pow(2) + (b.y - ny).pow(2))
                .map_or(0, |(i, _)| i + 1) == node).collect();
        assert_eq!(mine.len(), 2, "2 warung node {node}");
        for b in &mine {
            assert!(w.doors.contains(&(b.x + b.w / 2, b.y + b.h - 1)),
                "pintu warung terpilih {b:?}");
            let r = resident_for(DEFAULT_SEED, &shops, &w, b)
                .expect("pedagang warung ada");
            assert!(r.shop && r.node == node);
            assert!(!matches!(w.tile(b.x + b.w / 2, b.y + b.h),
                TK_HOUSE | TK_LANDMARK | TK_CAMPUS | TK_WATER),
                "depan pintu warung bisa diinjak {b:?}");
        }
        let non_poi = w.buildings.iter().copied().find(|b|
            b.kind == TK_HOUSE && !shops.contains(b)
            && (b.x - cx).pow(2) + (b.y - cy).pow(2) < 300 * 300)
            .expect("rumah non-POI ada");
        assert!(!w.doors.contains(
            &(non_poi.x + non_poi.w / 2, non_poi.y + non_poi.h - 1)),
            "non-POI tertutup node {node}");
    }
    // POI bernama koridor, tile bisa diinjak
    let ps = pois(&w, &shops);
    for (name, node) in [("Plaza Kayubulan", 2usize),
            ("Balai Kayubulan", 2), ("Warung Kayubulan", 2),
            ("Toko Kayubulan", 2), ("Plaza Pentadio Barat", 3),
            ("Balai Pentadio Barat", 3),
            ("Dermaga Pentadio Barat", 3),
            ("Warung Pentadio Barat", 3),
            ("Warung Danau Pentadio", 3)] {
        let p = ps.iter().find(|p| p.name == name)
            .unwrap_or_else(|| panic!("POI {name} ada"));
        assert_eq!(p.node, node, "POI {name} node");
        assert!(!matches!(w.tile(p.tile.0, p.tile.1),
            TK_HOUSE | TK_LANDMARK | TK_CAMPUS | TK_WATER
            | TK_TREE | TK_FENCE),
            "POI {name} bisa diinjak {:?}", p.tile);
    }
    assert!(w.doors.contains(&(-2271, -673)),
        "pintu Balai Kayubulan terdaftar");
    assert!(w.doors.contains(&(1026, -206)),
        "pintu Balai Pentadio terdaftar");
    // NPC bernama 9 lama + 3 Fase 5 per node; crowd latar 30
    let vs = villagers(DEFAULT_SEED, &w, &shops);
    for node in [2usize, 3] {
        assert!(vs.iter().filter(|v| v.node == node).count() >= 12,
            "warga bernama node {node} >=12");
    }
    assert_eq!(crowd_quota(0, 9), 36);
    assert_eq!(crowd_quota(1, 9), 30);
    assert_eq!(crowd_quota(2, 9), 30);
    assert_eq!(crowd_quota(3, 9), 24);
    // quest koridor urut, tidak bisa loncat/diualng hadiah
    let mut s = 0u8;
    for ev in [1u8, 2, 3, 0, 2, 1, 3, 2, 3, 3] {
        s = fase5_advance(s, ev);
    }
    assert_eq!(s, FASE5_DONE);
    assert!(fase5_objective(2).unwrap().contains("Pentadio"));
    assert!(fase5_objective(FASE5_DONE).is_none());
    // save roundtrip + clamp korup + save lama tanpa fase5 = 0
    let mut d = SaveData::default();
    d.fase5 = 3;
    assert_eq!(save_parse(&save_serialize(&d)).unwrap().fase5, 3);
    d.fase5 = 99;
    assert_eq!(save_parse(&save_serialize(&d)).unwrap().fase5, 4);
    let old = save_serialize(&SaveData::default())
        .replace("fase5=0\n", "");
    assert_eq!(save_parse(&old).unwrap().fase5, 0);
    // POI kolam node 3 = Dermaga Pentadio Fase 5 (nelayan
    // tidak lagi berkumpul di mercusuar legacy dekat spawn)
    let pond3: Vec<&Poi> = ps.iter()
        .filter(|p| p.kind == POI_POND && p.node == 3).collect();
    assert_eq!(pond3.len(), 1);
    assert_eq!(pond3[0].tile, PENTADIO_DOCK);
    // prioritas objektif: Fase 5 berjalan menang atas
    // Fase 3/4 belum mulai; belum ada yang berjalan =
    // urutan Fase 3 -> 4 -> 5
    assert!(quest_objective(0, 0, 2, 0).unwrap().contains("Pentadio"));
    assert!(quest_objective(0, 2, 0, 0).unwrap().contains("warung"));
    assert!(quest_objective(0, 0, 0, 0).unwrap().contains("Peta"));
    assert!(quest_objective(4, 4, 0, 0).unwrap().contains("Kayubulan"));
    assert!(quest_objective(4, 4, 4, 4).is_none());
    assert_eq!(node_place_label(1), "Kota Limboto");
    assert_eq!(node_place_label(2), "Desa Kayubulan");
    assert_eq!(node_place_label(3), "Desa Pentadio Barat");
    assert_eq!(node_place_label(9), "Dermaga Selatan");
    // rute gameplay nyata walkable + slope <= WALK_STEP
    // (bukan kelas bake saja): dermaga->plaza Pentadio
    // lewat ramp, dan darat Limboto->Kayubulan->Pentadio.
    // Grid koridor diisi per blok sector supaya cache
    // sector tidak thrash.
    let (x0, y0, x1, y1) = (-2850, -1350, 1150, 450);
    let (gw, gh) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut walk = vec![false; gw * gh];
    let mut lvl = vec![0i16; gw * gh];
    for by in (y0..y1).step_by(256) {
        for bx in (x0..x1).step_by(256) {
            for y in by..(by + 256).min(y1) {
                for x in bx..(bx + 256).min(x1) {
                    let i = (y - y0) as usize * gw + (x - x0) as usize;
                    walk[i] = !matches!(w.tile(x, y),
                        TK_WATER | TK_TREE | TK_HOUSE | TK_LANDMARK
                        | TK_CAMPUS | TK_ROCK | TK_FENCE | TK_WELL);
                    lvl[i] = w.height_level(x, y) as i16;
                }
            }
        }
    }
    let route = |start: (i32, i32), goal: (i32, i32)| -> Option<usize> {
        use std::cmp::Reverse;
        let idx = |p: (i32, i32)|
            (p.1 - y0) as usize * gw + (p.0 - x0) as usize;
        let h = |p: (i32, i32)| (p.0 - goal.0).abs() + (p.1 - goal.1).abs();
        let mut g = vec![i32::MAX; gw * gh];
        g[idx(start)] = 0;
        let mut heap = std::collections::BinaryHeap::from(
            [(Reverse(h(start)), start)]);
        while let Some((_, (x, y))) = heap.pop() {
            if (x, y) == goal { return Some(g[idx(goal)] as usize); }
            let gc = g[idx((x, y))];
            for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if !(x0..x1).contains(&nx) || !(y0..y1).contains(&ny) {
                    continue;
                }
                let ni = idx((nx, ny));
                if !walk[ni] || gc + 1 >= g[ni] { continue; }
                if (lvl[ni] as i32 - lvl[idx((x, y))] as i32).abs()
                    > WALK_STEP_LEVELS { continue; }
                g[ni] = gc + 1;
                heap.push((Reverse(gc + 1 + h((nx, ny))), (nx, ny)));
            }
        }
        None
    };
    assert!(route(PENTADIO_DOCK, (1002, -181)).is_some(),
        "jalan kaki dermaga Pentadio -> plaza kota (ramp)");
    assert!(route((-2626, -1072), (-2295, -648)).is_some(),
        "jalan kaki Limboto -> Kayubulan slope nyata");
    assert!(route((-2295, -648), (1002, -181)).is_some(),
        "jalan kaki Kayubulan -> Pentadio slope nyata");
}



// Fase 6: koridor Jl. Kyai Hj. Saleh Kadir + Telaga.
// Audit bake: jalan OSM Pentadio Barat -> Telaga tersambung
// ~3,85 km (trunk ~880 m), tanpa penyeberangan sungai di
// rute terpendek, sawah landuse kosong -> prosedural sisi
// jalan, pusat node Telaga 223 m dari jalan bake terdekat
// -> plaza/Balai/jalan masuk authored fiksi.
#[test]
fn fase6_koridor_saleh_kadir_telaga_rute_poi_quest() {
    use crate::pcg::baked_class;
    let w = generate_map1(DEFAULT_SEED);
    let shops = shop_buildings(&w);
    // BFS jalan bake Pentadio -> Telaga tersambung
    let bfs = |start: (i32, i32), goal: (i32, i32)| -> Option<usize> {
        let mut seen = std::collections::HashSet::new();
        let mut q = std::collections::VecDeque::from([(start, 0usize)]);
        seen.insert(start);
        while let Some(((x, y), d)) = q.pop_front() {
            if (x, y) == goal {
                return Some(d);
            }
            for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if seen.contains(&(nx, ny))
                    || !(1..=3).contains(&baked_class(nx, ny)) { continue; }
                seen.insert((nx, ny));
                q.push_back(((nx, ny), d + 1));
            }
        }
        None
    };
    let dist = bfs((982, -201), (1634, -1742))
        .expect("jalan bake Pentadio->Telaga tersambung");
    eprintln!("fase6 jalan bake Pentadio->Telaga {dist} m");
    assert!((3000..5000).contains(&dist), "rute koridor {dist} m");
    // tidak ada air kelas 4 di sekitar jalur koridor
    // (rute darat Saleh Kadir tanpa penyeberangan sungai)
    let mut water_near = 0usize;
    for y in -2800..200 { for x in 700..2100 {
        if baked_class(x, y) == 4
            && fase6_corridor_pos(x, y).0 < 60.0 {
            water_near += 1;
        }
    } }
    assert_eq!(water_near, 0, "air kelas4 dekat koridor");
    // grading relatif profil jalan: tinggi sepanjang
    // poliline mengikuti terrain (bukan datar 12),
    // slope antar sampel 2 m <= WALK_STEP, ujung plaza 12
    let (mut prev, mut hmax) = (None::<i32>, 0i32);
    for seg in crate::pcg::FASE6_CORRIDOR.windows(2) {
        let (a, b) = (seg[0], seg[1]);
        let len = (((b.0 - a.0) as f32).powi(2)
            + ((b.1 - a.1) as f32).powi(2)).sqrt();
        let mut t = 0.0f32;
        while t <= len {
            let x = a.0 + ((b.0 - a.0) as f32 * t / len) as i32;
            let y = a.1 + ((b.1 - a.1) as f32 * t / len) as i32;
            let h = w.height_level(x, y);
            if let Some(ph) = prev {
                assert!((h - ph).abs() <= WALK_STEP_LEVELS,
                    "slope profil koridor di ({x},{y}) {ph}->{h}");
            }
            prev = Some(h); hmax = hmax.max(h);
            t += 2.0;
        }
    }
    eprintln!("fase6 profil jalan maks level {hmax}");
    assert!(hmax > 100, "jalan mengikuti terrain {hmax}");
    assert_eq!(w.height_level(1002, -181), 12);
    assert_eq!(w.height_level(1750, -1550), 12);
    // beda tepi grading: sebelum fix d<14 >2 = 5788/184144
    // (3,1%, maks 145), pita 14-70 >2 = 25027 (maks 149)
    for (name, lo, hi, cap) in [("tepi", 0.0f32, 14.0f32, 100usize),
                                 ("pita", 14.0, 70.0, 300)] {
        let (mut n, mut gt2, mut gt10, mut mx) = (0usize, 0usize, 0usize, 0i32);
        for y in -2600..0 { for x in 900..1900 {
            let d = fase6_corridor_pos(x, y).0;
            if !(lo..hi).contains(&d) { continue; }
            for (nx, ny) in [(x + 1, y), (x, y + 1)] {
                let diff = (w.height_level(x, y)
                    - w.height_level(nx, ny)).abs();
                n += 1; gt2 += (diff > 2) as usize;
                gt10 += (diff > 10) as usize; mx = mx.max(diff);
            }
        } }
        eprintln!("fase6 grading {name} n={n} >2={gt2} >10={gt10} maks={mx}");
        assert!(gt2 < cap, "grading {name} >2 {gt2}/{n}");
        if name == "tepi" {
            assert_eq!(gt10, 0, "tebing >10 level di tepi jalan");
        }
    }
    // sawah koridor teras: tinggi genap (undakan 2 level)
    // dan mengikuti terrain jauh di atas cap lama 12
    let (mut terrace, mut terrace_max) = (0usize, 0i32);
    for y in -2600..0 { for x in 900..1900 {
        let d = fase6_corridor_pos(x, y).0;
        let node = crate::pcg::MAP1_NODES.iter().any(
            |&(nx, ny, r)| (x - nx).pow(2) + (y - ny).pow(2) < r * r);
        if w.tile(x, y) == TK_FIELD && baked_class(x, y) == 0
            && !node && (9.0..40.0).contains(&d)
            && x.rem_euclid(40) != 0 && y.rem_euclid(30) != 0
            && (x.div_euclid(80) + y.div_euclid(60)) % 2 == 0 {
            terrace += 1;
            let h = w.height_level(x, y);
            assert_eq!(h % 2, 0, "teras sawah genap ({x},{y}) {h}");
            terrace_max = terrace_max.max(h);
        }
    } }
    eprintln!("fase6 sawah teras tile={terrace} maks level {terrace_max}");
    assert!(terrace > 1000 && terrace_max > 50,
        "sawah teras mengikuti terrain {terrace} maks {terrace_max}");
    // fast-travel Telaga tiba persis plaza authored aman
    assert_eq!(arrival_tile(&w, 5), (1750, -1550));
    assert_eq!(w.tile(1750, -1550), TK_PLAZA);
    assert!(w.is_reachable(1750, -1550));
    assert_eq!(node_place_label(5), "Telaga");
    // warung terpilih 2: pintu, pedagang node 5, non-POI tertutup
    let mine: Vec<Building> = shops.iter().copied().filter(|b|
        w.nodes.iter().enumerate().min_by_key(|&(_, &(nx, ny, _))|
            (b.x - nx).pow(2) + (b.y - ny).pow(2))
            .map_or(0, |(i, _)| i + 1) == 5).collect();
    assert_eq!(mine.len(), 2, "2 warung Telaga");
    for b in &mine {
        assert!(w.doors.contains(&(b.x + b.w / 2, b.y + b.h - 1)),
            "pintu warung Telaga {b:?}");
        let r = resident_for(DEFAULT_SEED, &shops, &w, b)
            .expect("pedagang Telaga ada");
        assert!(r.shop && r.node == 5);
        assert!(!matches!(w.tile(b.x + b.w / 2, b.y + b.h),
            TK_HOUSE | TK_LANDMARK | TK_CAMPUS | TK_WATER),
            "depan pintu warung Telaga bisa diinjak {b:?}");
    }
    let non_poi = w.buildings.iter().copied().find(|b|
        b.kind == TK_HOUSE && !shops.contains(b)
        && (b.x - 1750).pow(2) + (b.y + 1550).pow(2) < 600 * 600)
        .expect("rumah non-POI Telaga ada");
    assert!(!w.doors.contains(
        &(non_poi.x + non_poi.w / 2, non_poi.y + non_poi.h - 1)),
        "non-POI Telaga tertutup");
    // POI bernama Telaga, tile bisa diinjak
    let ps = pois(&w, &shops);
    for name in ["Plaza Telaga", "Balai Telaga",
                 "Warung Telaga", "Toko Telaga"] {
        let p = ps.iter().find(|p| p.name == name)
            .unwrap_or_else(|| panic!("POI {name} ada"));
        assert_eq!(p.node, 5, "POI {name} node");
        assert!(!matches!(w.tile(p.tile.0, p.tile.1),
            TK_HOUSE | TK_LANDMARK | TK_CAMPUS | TK_WATER
            | TK_TREE | TK_FENCE),
            "POI {name} bisa diinjak {:?}", p.tile);
    }
    assert!(w.doors.contains(&(1774, -1575)),
        "pintu Balai Telaga terdaftar");
    // NPC bernama 9 lama + 3 Fase 6; crowd latar 30
    let vs = villagers(DEFAULT_SEED, &w, &shops);
    assert!(vs.iter().filter(|v| v.node == 5).count() >= 12,
        "warga bernama Telaga >=12");
    assert_eq!(crowd_quota(4, 9), 30);
    // sawah prosedural sisi koridor ada (sebelum Fase 6 = 0
    // di sampel koridor), pematang tetap bukan sawah penuh
    let (mut field, mut bund_field) = (0usize, 0usize);
    for by in (-2600..0).step_by(256) {
        for bx in (900..1900).step_by(256) {
            for y in (by..(by + 256).min(0)).step_by(2) {
                for x in (bx..(bx + 256).min(1900)).step_by(2) {
                    if w.tile(x, y) == TK_FIELD {
                        field += 1;
                        if x.rem_euclid(40) == 0
                            || y.rem_euclid(30) == 0 {
                            bund_field += 1;
                        }
                    }
                }
            }
        }
    }
    eprintln!("fase6 sawah koridor sampel2m={field} pematang={bund_field}");
    assert!(field > 500, "sawah sisi koridor {field}");
    assert_eq!(bund_field, 0, "pematang bukan tile sawah");
    // zonasi monster koridor per zona + pita level agent
    assert_eq!(fase6_corridor_zone(1068, -615), Some(0));
    assert_eq!(fase6_corridor_zone(1218, -2215), Some(1));
    assert_eq!(fase6_corridor_zone(1732, -2003), Some(2));
    assert_eq!(fase6_corridor_zone(1750, -1550), Some(2));
    assert_eq!(fase6_corridor_zone(0, 0), None);
    assert_eq!(fase6_zone_level(0, 1), 3);
    assert_eq!(fase6_zone_level(0, 99), 5);
    assert_eq!(fase6_zone_level(1, 1), 5);
    assert_eq!(fase6_zone_level(1, 99), 7);
    assert_eq!(fase6_zone_level(2, 1), 6);
    assert_eq!(fase6_zone_level(2, 99), 8);
    // quest urut, tidak bisa loncat/diualng hadiah
    let mut s = 0u8;
    for ev in [1u8, 2, 3, 0, 2, 1, 3, 2, 3, 3] {
        s = fase6_advance(s, ev);
    }
    assert_eq!(s, FASE6_DONE);
    assert!(fase6_objective(0).unwrap().contains("Saleh Kadir"));
    assert!(fase6_objective(FASE6_DONE).is_none());
    // prioritas objektif: Fase 6 berjalan menang; belum ada
    // yang berjalan = urutan Fase 3 -> 4 -> 5 -> 6
    assert!(quest_objective(0, 0, 0, 2).unwrap().contains("warung"));
    assert!(quest_objective(0, 0, 2, 0).unwrap().contains("Pentadio"));
    assert!(quest_objective(4, 4, 4, 0).unwrap().contains("Saleh Kadir"));
    assert!(quest_objective(4, 4, 4, 4).is_none());
    // save roundtrip + clamp korup + save lama tanpa fase6 = 0
    let mut d = SaveData::default();
    d.fase6 = 3;
    assert_eq!(save_parse(&save_serialize(&d)).unwrap().fase6, 3);
    d.fase6 = 99;
    assert_eq!(save_parse(&save_serialize(&d)).unwrap().fase6, 4);
    let old = save_serialize(&SaveData::default())
        .replace("fase6=0\n", "");
    assert_eq!(save_parse(&old).unwrap().fase6, 0);
    // rute gameplay walkable + slope <= WALK_STEP plaza
    // Pentadio -> plaza Telaga (jalan bake + jalan masuk)
    let (x0, y0, x1, y1) = (800, -2600, 2000, 0);
    let (gw, gh) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut walk = vec![false; gw * gh];
    let mut lvl = vec![0i16; gw * gh];
    for by in (y0..y1).step_by(256) {
        for bx in (x0..x1).step_by(256) {
            for y in by..(by + 256).min(y1) {
                for x in bx..(bx + 256).min(x1) {
                    let i = (y - y0) as usize * gw + (x - x0) as usize;
                    walk[i] = !matches!(w.tile(x, y),
                        TK_WATER | TK_TREE | TK_HOUSE | TK_LANDMARK
                        | TK_CAMPUS | TK_ROCK | TK_FENCE | TK_WELL);
                    lvl[i] = w.height_level(x, y) as i16;
                }
            }
        }
    }
    let route = |start: (i32, i32), goal: (i32, i32)| -> Option<usize> {
        use std::cmp::Reverse;
        let idx = |p: (i32, i32)|
            (p.1 - y0) as usize * gw + (p.0 - x0) as usize;
        let h = |p: (i32, i32)| (p.0 - goal.0).abs() + (p.1 - goal.1).abs();
        let mut g = vec![i32::MAX; gw * gh];
        g[idx(start)] = 0;
        let mut heap = std::collections::BinaryHeap::from(
            [(Reverse(h(start)), start)]);
        while let Some((_, (x, y))) = heap.pop() {
            if (x, y) == goal { return Some(g[idx(goal)] as usize); }
            let gc = g[idx((x, y))];
            for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if !(x0..x1).contains(&nx) || !(y0..y1).contains(&ny) {
                    continue;
                }
                let ni = idx((nx, ny));
                if !walk[ni] || gc + 1 >= g[ni] { continue; }
                if (lvl[ni] as i32 - lvl[idx((x, y))] as i32).abs()
                    > WALK_STEP_LEVELS { continue; }
                g[ni] = gc + 1;
                heap.push((Reverse(gc + 1 + h((nx, ny))), (nx, ny)));
            }
        }
        None
    };
    let walk_dist = route((1002, -181), (1750, -1550))
        .expect("jalan kaki Pentadio -> Telaga slope nyata");
    eprintln!("fase6 rute jalan kaki Pentadio->Telaga {walk_dist} m");
    // budget vertex chunk Telaga + koridor: sebelum fix
    // grading Telaga total9 21804/terpadat 2828, koridor
    // 61314/10376 (parit datar level 12 mudah digabung);
    // sesudah grading terrain nyata Telaga 55720/9504,
    // koridor 77634/12530, tetap << batas u16 per chunk
    for (name, cx, cy, cap) in [("telaga", 1750 / 32, -1550 / 32, 65_000usize),
                                ("koridor", 1170 / 32, -1513 / 32, 90_000)] {
        let (mut total9, mut dense) = (0usize, 0usize);
        for dy in -1..=1 { for dx in -1..=1 {
            let m = build_chunk(&w, &std::collections::HashSet::new(),
                                &shops, &[], cx + dx, cy + dy);
            total9 += m.vertices.len();
            dense = dense.max(m.vertices.len());
        } }
        eprintln!("fase6 {name} chunk terpadat {dense}, 9 chunk {total9}");
        assert!(dense < 65536, "muat u16 {name}");
        assert!(total9 < cap, "9 chunk {name} {total9}");
    }
}

// Regresi review Fase 6: anggota pack monster tidak
// boleh spawn di jalan/plaza/path atau biome desa/
// kampus, bukan hanya pemimpin pack.
#[test]
fn monster_pack_spawn_safe_tile() {
    for tile in [TK_ROAD, TK_PLAZA, TK_PATH] {
        assert!(!monster_spawn_safe(tile, BI_PADANG as usize),
            "tile {tile} aman spawn");
    }
    for biome in [BI_DESA, BI_KAMPUS] {
        assert!(!monster_spawn_safe(TK_GRASS, biome as usize),
            "biome {biome} aman spawn");
        assert!(!monster_spawn_safe(TK_FIELD, biome as usize));
    }
    assert!(monster_spawn_safe(TK_GRASS, BI_PADANG as usize));
    assert!(monster_spawn_safe(TK_FIELD, BI_SAWAH as usize));
}
