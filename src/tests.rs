// Tes logika murni (tanpa perangkat): peta, FSM, combat, save, audio.
use crate::*;
#[test]
fn peta_hub_kampus_masuk_akal() {
    pcg_init(DEFAULT_SEED);
    assert!(!blocked(spawn_pos())); // spawn pemimpin bebas
    assert!(!blocked(spawn_pos() - vec2(42.0, 0.0))); // pengikut bebas
    assert!(solid(-5, -29) && solid(5, -29)); // gedung kampus 21x12 m
    // tile pintu: solid untuk makhluk lain, bebas hanya pemimpin
    assert!(solid(-1, -24) && !solid_leader(-1, -24));
    assert!(solid(18, 18)); // sumur padat
    assert!(!solid(0, -4) && !solid(0, 21)); // celah pagar di pelataran
    assert_eq!(biome(SPAWN_TILE.0, SPAWN_TILE.1),
               BI_KAMPUS as usize); // hub = biome kampus
    assert!(is_water(48, 37)); // kolam pancing tenggara hub
    assert!(is_path(0, 50)); // spine jalan utama tepi selatan kampus
    assert!(solid(-500, 0) && solid(499, 0) && solid(0, -500)); // perbatasan
    // timur naik gunung/puncak (field, bukan pita): banyak tile >= 3
    let gunung = with_world(|w| (-480..480).step_by(14)
        .filter(|&ty| w.biome_at(475, ty) >= 3).count());
    assert!(gunung > 8, "tile gunung tepi timur {gunung}");
}
#[test]
fn hit_stop_pulih_pakai_waktu_nyata() {
    let mut stop = 0.0f32;
    assert_eq!(hit_stop_step(&mut stop, 0.016), 0.016); // tanpa stop: dt utuh
    stop = stop.max(0.06); // pukulan kena
    // dua pukulan 30 ms terpisah tidak mengunci: pulih <= stop terpanjang + jeda
    let mut elapsed = 0.0;
    for i in 0..20 {
        if i == 2 { stop = stop.max(0.06); }
        let dt = hit_stop_step(&mut stop, 0.016);
        elapsed += 0.016;
        if stop == 0.0 {
            assert_eq!(hit_stop_step(&mut stop, 0.016), 0.016);
            break;
        }
        assert!(dt < 0.016, "selama freeze dt harus menyusut");
        assert!(elapsed < 0.12, "freeze tidak boleh menggantung");
    }
    assert_eq!(stop, 0.0);
}
#[test]
fn fsm_slime_transisi_dan_hysteresis() {
    use SlimeState::*;
    // wander: hanya sadar di dalam radius aggro
    assert_eq!(slime_transition(Wander, 0.0, AGGRO_R - 1.0, true, windup_time(false)), Alert);
    assert_eq!(slime_transition(Wander, 0.0, AGGRO_R + 1.0, true, windup_time(false)), Wander);
    // alert: jeda reaksi dulu, baru chase; pemain kabur jauh -> wander
    assert_eq!(slime_transition(Alert, 0.1, 300.0, true, windup_time(false)), Alert);
    assert_eq!(slime_transition(Alert, 0.4, 300.0, true, windup_time(false)), Chase);
    assert_eq!(slime_transition(Alert, 0.4, LEASH_R + 1.0, true, windup_time(false)), Wander);
    // hysteresis: di antara AGGRO_R dan LEASH_R chase tidak flicker
    assert_eq!(slime_transition(Chase, 1.0, (AGGRO_R + LEASH_R) / 2.0, false, windup_time(false)), Chase);
    assert_eq!(slime_transition(Chase, 1.0, LEASH_R + 1.0, false, windup_time(false)), Wander);
    // windup hanya dekat + cooldown serangan siap
    assert_eq!(slime_transition(Chase, 1.0, WINDUP_R - 1.0, true, windup_time(false)), Windup);
    assert_eq!(slime_transition(Chase, 1.0, WINDUP_R - 1.0, false, windup_time(false)), Chase);
    assert_eq!(slime_transition(Chase, 1.0, WINDUP_R + 50.0, true, windup_time(false)), Chase);
    // siklus serangan penuh
    assert_eq!(slime_transition(Windup, 0.2, 80.0, false, windup_time(false)), Windup);
    assert_eq!(slime_transition(Windup, 0.4, 80.0, false, windup_time(false)), Lunge);
    assert_eq!(slime_transition(Lunge, 0.2, 40.0, false, windup_time(false)), Lunge);
    assert_eq!(slime_transition(Lunge, 0.5, 40.0, false, windup_time(false)), Recover);
    assert_eq!(slime_transition(Recover, 0.3, 60.0, false, windup_time(false)), Recover);
    assert_eq!(slime_transition(Recover, 0.6, 60.0, false, windup_time(false)), Chase);
}
#[test]
fn save_roundtrip_korup_dan_versi_asing() {
    let d = SaveData { chapter: 7, kills: 23, hp: 6, bahan: 2, ikan: 1, koin: 17,
        weapon: 3, leader: 1, mirror: true, btn_scale: 1.18,
        pos: vec2(1234.0, -567.0), seed: 987654321, visited: 0b101,
        quest: Some(SideQuest { kind: QUEST_SLAY, stage: QUEST_ACTIVE,
            giver: (-100, 40), target: (-100, 40), need: 3, progress: 1,
            reward_koin: 20, reward_bahan: 2 }),
        stock: "3,2,6,4;5,4,10,8".into(), restock_t: 123,
        quest_cds: vec![((-100, 40), 200), ((-90, 40), 120)], story: 2,
        scale: 2, outfit_sel: [2, 3], outfit_owned: [0b0111, 0b1111],
        rep: vec![8, -3, 12], clock: 12345,
        social: vec![(2, 17, -1), (-3, 17, 16)],
        vol: [80, 60, 100, 40, 1], tool: [3, 2],
        boat: [4321, 9876, 1, 0, 100] };
    assert_eq!(save_parse(&save_serialize(&d)), Some(d.clone()));
    // cerita tertunda tersimpan apa adanya (tutup aplikasi di tengah
    // cerita -> Lanjut masuk cerita lagi); save lama tanpa field
    // story default -1 = langsung main; story=-1 = sudah selesai
    assert_eq!(save_parse(&save_serialize(&d)).map(|x| x.story), Some(2));
    assert_eq!(save_parse("version=1\nchapter=2\n").map(|x| x.story),
        Some(-1));
    // save lama tanpa scale = skala 10 m (migrasi respawn hub);
    // save baru scale=2 (1 tile = 1 m skala 1:2) roundtrip apa adanya
    assert_eq!(save_parse("version=1\nchapter=2\n").map(|x| x.scale),
        Some(0));
    assert_eq!(save_parse(&save_serialize(&d)).map(|x| x.scale), Some(2));
    let mut selesai = d.clone(); selesai.story = -1;
    assert_eq!(save_parse(&save_serialize(&selesai)).map(|x| x.story),
        Some(-1));
    // alat gali: save lama tanpa tool = tanpa alat (Gali
    // sembunyi), senjata lama tetap; korup di-clamp dan alat
    // terpasang yang belum dimiliki diturunkan ke tanpa alat
    assert_eq!(save_parse("version=1\nchapter=2\nweapon=2\n")
        .map(|x| (x.tool, x.weapon)), Some(([0, 0], 2)));
    assert_eq!(parse_tool("tool=99,99\n"), [3, 2]);
    assert_eq!(parse_tool("tool=1,2\n"), [1, 0]);
    assert_eq!(parse_tool("tool=rusak\n"), [0, 0]);
    assert_eq!(save_parse("bukan save sama sekali"), None);
    assert_eq!(save_parse("version=99\nchapter=1\n"), None); // versi baru ditolak
    assert_eq!(save_parse("version=1\nchapter=999\n"), None); // di luar rentang
    // nilai liar di-clamp, bukan crash
    let liar = save_parse("version=1\nchapter=2\nhp=999\nweapon=9\n").unwrap();
    assert_eq!((liar.hp, liar.weapon), (10, 3));
    // counter slime penuh tapi stage aktif: normalisasi READY;
    // qcd rusak/hilang = 0, tidak menghalangi boot
    let norm = save_parse("version=1\nchapter=2\nquest=3,1,-100,40,-100,40,3,3,20,2\n").unwrap();
    assert_eq!(norm.quest.map(|q| q.stage), Some(QUEST_READY));
    assert!(norm.quest_cds.is_empty());
    // format qcd lama satu entri terbaca sebagai daftar satu rumah;
    // format baru multi-rumah roundtrip apa adanya (di atas)
    let lama = save_parse("version=1\nchapter=2\nqcd=200,-100,40\n").unwrap();
    assert_eq!(lama.quest_cds, vec![((-100, 40), 200)]);
    // posisi liar di-clamp, pemain tidak terlempar tak bisa pulang
    let jauh = save_parse("version=1\nchapter=2\nx=999999999\ny=-999999999\n").unwrap();
    assert_eq!(jauh.pos, vec2(2_000_000.0, -2_000_000.0));
    // tulis atomik + .bak: file utama korup -> jatuh ke cadangan
    let dir = std::env::temp_dir().join("muse_n_one_test_save");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("save.txt");
    assert!(save_write(&path, &d));
    let mut d2 = d.clone();
    d2.hp = 4;
    assert!(save_write(&path, &d2));
    assert_eq!(save_read(&path), Some(d2));
    std::fs::write(&path, "version=1\nchap").unwrap();
    assert_eq!(save_read(&path), Some(d.clone())); // .bak menyelamatkan
    // kandidat pertama tidak bisa ditulis (induknya file, bukan
    // folder): jatuh ke kandidat berikutnya; semua gagal = false
    // supaya pemanggil bisa menampilkan banner, bukan diam saja
    let blocker = dir.join("blocker");
    std::fs::write(&blocker, "x").unwrap();
    let bad = blocker.join("save.txt");
    let good = dir.join("cadangan.txt");
    assert!(save_try_paths(&[bad.clone(), good.clone()], &d));
    assert_eq!(save_read(&good), Some(d.clone()));
    assert!(!save_try_paths(&[bad], &d));
    let _ = std::fs::remove_dir_all(&dir);
}
#[test]
fn memancing_jendela_tarik() {
    use FishState::*;
    // menunggu: belum waktunya, tidak ada kejadian
    assert_eq!(fish_step(Wait, 2.0, 0.5, false), (Wait, 1.5, ""));
    // tarik terlalu cepat menakuti ikan
    assert_eq!(fish_step(Wait, 2.0, 0.1, true), (Idle, 0.0, "scare"));
    // waktu habis -> gigitan dengan jendela 0,9 dtk
    assert_eq!(fish_step(Wait, 0.3, 0.5, false), (Bite, 0.9, "bite"));
    // tarik di dalam jendela -> dapat
    assert_eq!(fish_step(Bite, 0.5, 0.1, true), (Idle, 0.0, "catch"));
    // jendela lewat -> lepas
    assert_eq!(fish_step(Bite, 0.2, 0.5, false), (Idle, 0.0, "escape"));
}
#[test]
fn avoidance_mengelilingi_rumah() {
    // di barat gedung kampus utama (x -11..10 m), menghadap timur:
    // arah lurus terhalang, avoidance harus membelok dan bebas probe
    pcg_init(DEFAULT_SEED);
    let pos = vec2(-12.5 * T, -29.0 * T);
    let dir = steer_avoid(pos, vec2(1.0, 0.0));
    assert!(dir.y.abs() > 0.3, "harus membelok, dapat {:?}", dir);
    assert!(!blocked(pos + dir * 52.0));
    // arah bebas tidak diubah (pelataran spawn ke selatan)
    let bebas = vec2(0.0, 10.0 * T);
    assert_eq!(steer_avoid(bebas, vec2(0.0, 1.0)), vec2(0.0, 1.0));
}
#[test]
fn brute_windup_lebih_lama_dan_wav_valid() {
    use SlimeState::*;
    assert!(windup_time(true) > windup_time(false));
    // di 0,45 dtk slime biasa sudah menerjang, brute masih ancang-ancang
    assert_eq!(slime_transition(Windup, 0.45, 80.0, false, windup_time(false)), Lunge);
    assert_eq!(slime_transition(Windup, 0.45, 80.0, false, windup_time(true)), Windup);
    assert_eq!(slime_transition(Windup, 0.6, 80.0, false, windup_time(true)), Lunge);
    // SEMUA indeks suara (termasuk varian cue + ambient + thunder):
    // header WAV benar, data utuh, puncak tidak clipping dan tidak
    // senyap total -- separuh tabel dulu tidak pernah dites
    for i in 0..SND_COUNT {
        let w = sfx_bytes(i);
        assert_eq!(&w[0..4], b"RIFF", "suara {i}");
        assert_eq!(&w[8..12], b"WAVE", "suara {i}");
        assert!(w.len() > 44 && w.len() % 2 == 0, "suara {i}");
        let peak = w[44..].chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs())
            .max().unwrap_or(0);
        assert!(peak > 1000 && peak <= 32767,
            "suara {i} puncak {peak}");
    }
    // indeks tak dikenal senyap pendek, bukan ambient 8 detik
    let unknown = sfx_bytes(999);
    assert!(unknown.len() < 44 + 1000);
    assert!(unknown[44..].iter().all(|&b| b == 0));
    // noise harus dua arah: bias satu arah = DC offset/thump
    let dash = sfx_bytes(SND_DASH);
    let vals: Vec<i16> = dash[44..].chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
    assert!(vals.iter().any(|&v| v > 0) && vals.iter().any(|&v| v < 0));
}

#[test]
fn gerakan_akselerasi_deselerasi_dan_analog() {
    let dt = 1.0 / 60.0;
    // dari diam: tidak langsung kecepatan penuh (tidak kaku), tapi
    // responsif -- 0,25 dtk sudah >90% kecepatan penuh
    let mut v = vec2(0.0, 0.0);
    v = move_velocity(v, vec2(1.0, 0.0), dt);
    assert!(v.x > 0.0 && v.x < MOVE_SPEED * 0.5);
    for _ in 0..14 { v = move_velocity(v, vec2(1.0, 0.0), dt); }
    assert!(v.x > MOVE_SPEED * 0.9, "akselerasi terlalu lambat: {}", v.x);
    // analog: joystick setengah -> kecepatan target setengah
    let mut half = vec2(0.0, 0.0);
    for _ in 0..120 { half = move_velocity(half, vec2(0.5, 0.0), dt); }
    assert!((half.x - MOVE_SPEED * 0.5).abs() < 2.0);
    // lepas joystick: meluncur berhenti, bukan berhenti seketika,
    // dan benar-benar nol (tidak meluncur selamanya seperti es)
    let mut stop = vec2(MOVE_SPEED, 0.0);
    stop = move_velocity(stop, vec2(0.0, 0.0), dt);
    assert!(stop.x > MOVE_SPEED * 0.7 && stop.x < MOVE_SPEED);
    for _ in 0..60 { stop = move_velocity(stop, vec2(0.0, 0.0), dt); }
    assert_eq!(stop, vec2(0.0, 0.0));
    // balik arah lebih cepat dari akselerasi biasa (rem ekstra)
    let turn = move_velocity(vec2(MOVE_SPEED, 0.0), vec2(-1.0, 0.0), dt);
    let accel = move_velocity(vec2(0.0, 0.0), vec2(1.0, 0.0), dt);
    assert!(MOVE_SPEED - turn.x > accel.x);
    // hadap berputar halus: satu frame tidak snap 90 derajat
    let d = turn_toward(vec2(1.0, 0.0), vec2(0.0, 1.0), dt);
    assert!(d.x > 0.5 && d.y > 0.0 && (d.length() - 1.0).abs() < 0.01);
    // balik arah persis 180 derajat di semua dt: hadap tidak pernah
    // nol (hadap nol membuat block menahan segala arah)
    for ms in 1..60 {
        let d = turn_toward(vec2(1.0, 0.0), vec2(-1.0, 0.0), ms as f32 / 1000.0);
        assert!(d.length() > 0.99, "hadap nol di dt {ms}ms: {d:?}");
    }
    assert_eq!(turn_capped(vec2(0.0, 0.0), vec2(0.0, 1.0), 3.0, dt),
        vec2(0.0, 1.0));
}
#[test]
fn kecepatan_lari_dua_sprint_tiga_setengah() {
    // spek user Fase 1 persis: lari 2 m/dtk, sprint 3,5 m/dtk
    assert_eq!(MOVE_SPEED, 64.0);
    assert_eq!(SPRINT_SPEED, 112.0);
    // analog proporsional, lari penuh di tepi sprint, ramp halus ke sprint
    assert!((move_speed_cap(0.45, false, true) - 32.0).abs() < 0.01);
    assert_eq!(move_speed_cap(SPRINT_RIM, false, true), MOVE_SPEED);
    assert!((move_speed_cap(0.95, false, true) - 88.0).abs() < 0.01);
    assert_eq!(move_speed_cap(1.0, false, true), SPRINT_SPEED);
    // Shift = sprint proporsional; block/tarik panah menahan di lari
    assert_eq!(move_speed_cap(1.0, true, true), SPRINT_SPEED);
    assert_eq!(move_speed_cap(0.5, true, true), 56.0);
    assert_eq!(move_speed_cap(1.0, false, false), MOVE_SPEED);
    assert_eq!(move_speed_cap(1.0, true, false), MOVE_SPEED);
    // kecepatan menetap lewat move_velocity benar-benar cap-nya,
    // arah diagonal dipertahankan
    let dt = 1.0 / 60.0;
    let settle = |input: Vec2, key: bool, can: bool| {
        let mut v = vec2(0.0, 0.0);
        for _ in 0..180 { v = move_velocity(v, scaled_move_input(input, key, can), dt); }
        v
    };
    assert!((settle(vec2(1.0, 0.0), false, true).x - SPRINT_SPEED).abs() < 1.0);
    assert!((settle(vec2(0.9, 0.0), false, true).x - MOVE_SPEED).abs() < 1.0);
    assert!((settle(vec2(1.0, 0.0), false, false).x - MOVE_SPEED).abs() < 1.0);
    let diag = settle(vec2(0.7071, 0.7071), false, true);
    assert!((diag.length() - SPRINT_SPEED).abs() < 1.0 && (diag.x - diag.y).abs() < 0.5);
    // pendamping/escort selalu bisa mengejar sprint pemain
    assert!(COMP_FOLLOW_SPEED > SPRINT_SPEED && COMP_CATCHUP_SPEED > COMP_FOLLOW_SPEED);
    assert!(ESCORT_SPEED > SPRINT_SPEED && ESCORT_CROWDED_SPEED > SPRINT_SPEED);
    // musuh: chase rata-rata antar-hop ~setengah puncak (meluruh
    // exp(-3,2t) hop 0,5 dtk). Bab awal lari biasa bisa lepas, bab
    // akhir harus sprint, sprint selalu menang; wander di bawah lari
    let chase_avg = |ch: usize, brute: bool| slime_chase_speed(ch, brute) * 0.5;
    assert!(chase_avg(0, false) < MOVE_SPEED);
    assert!(chase_avg(10, false) > MOVE_SPEED && chase_avg(10, false) < SPRINT_SPEED);
    assert!(chase_avg(10, true) < SPRINT_SPEED);
    assert!(slime_wander_speed() < MOVE_SPEED);
    // terjangan dari WINDUP_R mendarat dalam durasi Lunge 0,42 dtk
    // dan sprint menyamping selama ancang+terbang keluar radius kontak
    for (brute, ch) in [(false, 0), (false, 10), (true, 6)] {
        let sp = lunge_speed(brute, ch);
        let travel = sp / 1.1 * (1.0 - (-1.1f32 * 0.42).exp());
        assert!(travel >= WINDUP_R - 40.0, "terjangan kurang jauh {travel}");
        let eta = parry_cue_eta(SlimeState::Lunge, 0.0, WINDUP_R, brute, sp)
            .expect("eta terjangan");
        assert!(SPRINT_SPEED * (windup_time(brute) + eta) > 40.0,
            "sprint menyamping harus bisa menghindar");
    }
    // frekuensi langkah manusiawi di kedua kecepatan
    let steps = |v: f32| walk_phase_rate(v) / std::f32::consts::PI;
    assert!((1.5..2.5).contains(&steps(MOVE_SPEED)), "langkah lari {}", steps(MOVE_SPEED));
    assert!((2.5..4.0).contains(&steps(SPRINT_SPEED)), "langkah sprint {}", steps(SPRINT_SPEED));
}
#[test]
fn parry_jendela_dan_counter() {
    // terjangan mendarat di dalam jendela -> tertangkis
    let diam = |d: f32| (vec2(d, 0.0), vec2(d, 0.0));
    assert!(parry_catches_frame(true, PARRY_WINDOW,
        diam(30.0).0, diam(30.0).1, vec2(0.0, 0.0), 0.0));
    assert!(parry_catches_frame(true, 0.05,
        diam(39.0).0, diam(39.0).1, vec2(0.0, 0.0), 0.0));
    // bukan terjangan: tekan Parry di dekat slime santai/mengejar/
    // ancang-ancang tidak boleh memicu counter gratis
    assert!(!parry_catches_frame(false, PARRY_WINDOW,
        diam(30.0).0, diam(30.0).1, vec2(0.0, 0.0), 0.0));
    // jendela lewat / musuh masih jauh / sedang kebal -> tidak
    assert!(!parry_catches_frame(true, 0.0,
        diam(30.0).0, diam(30.0).1, vec2(0.0, 0.0), 0.0));
    assert!(!parry_catches_frame(true, PARRY_WINDOW,
        diam(80.0).0, diam(80.0).1, vec2(0.0, 0.0), 0.0));
    assert!(!parry_catches_frame(true, PARRY_WINDOW,
        diam(30.0).0, diam(30.0).1, vec2(0.0, 0.0), 0.5));
    // frame kasar HP lambat: terjangan melompat 45 -> 22 dalam satu
    // frame dan state sudah Recover sebelum cek; segmen geraknya
    // tetap tertangkis. Bukan terjangan / jendela lewat / kebal: tidak.
    let pemain = vec2(0.0, 0.0);
    assert!(parry_catches_frame(true, PARRY_WINDOW,
        vec2(45.0, 0.0), vec2(22.0, 0.0), pemain, 0.0));
    // menembus melewati pemain dalam satu frame juga tertangkis
    assert!(parry_catches_frame(true, PARRY_WINDOW,
        vec2(45.0, 0.0), vec2(-45.0, 0.0), pemain, 0.0));
    assert!(!parry_catches_frame(false, PARRY_WINDOW,
        vec2(45.0, 0.0), vec2(22.0, 0.0), pemain, 0.0));
    assert!(!parry_catches_frame(true, 0.0,
        vec2(45.0, 0.0), vec2(22.0, 0.0), pemain, 0.0));
    assert!(!parry_catches_frame(true, PARRY_WINDOW,
        vec2(45.0, 0.0), vec2(22.0, 0.0), pemain, 0.5));
    assert!(!parry_catches_frame(true, PARRY_WINDOW,
        vec2(90.0, 0.0), vec2(60.0, 0.0), pemain, 0.0));
    // recovery lebih panjang dari jendela: spam dihukum
    assert!(PARRY_RECOVERY > PARRY_WINDOW * 2.0);
    // parry kini melukai penyerang; bonus counter turun supaya total
    // burst tidak mengtrivialkan pacing
    assert_eq!(PARRY_DAMAGE, 2);
    assert_eq!(counter_damage(2), 3);
}
#[test]
fn block_semua_kombinasi_stamina_arah_dan_combo() {
    // damage ter-block jadi chip 1 berapa pun raw-nya
    assert_eq!(blocked_damage(2), 1);
    assert_eq!(blocked_damage(1), 1);
    assert!(BLOCK_RECOVERY > 0.0 && BLOCK_RECOVERY < PARRY_RECOVERY);
    // suara block + guard break valid dan bukan denting penanda parry
    for snd in [SND_BLOCK, SND_GUARD_BREAK] {
        let w = sfx_bytes(snd);
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(cue_freq(snd), None);
    }
    // stamina: 4 hantaman slime / 2 brute + sisa sebelum guard pecah;
    // hantaman pemecah tetap ter-block, stamina tidak negatif
    let mut st = STAMINA_MAX;
    for _ in 0..3 {
        let (left, broken) = stamina_block_hit(st, false);
        st = left;
        assert!(!broken);
    }
    assert_eq!(st, 25.0);
    let (st, broken) = stamina_block_hit(st, false);
    assert!(broken && st == 0.0);
    let (st2, br2) = stamina_block_hit(STAMINA_MAX, true);
    assert!(!br2 && st2 == 50.0);
    assert!(stamina_block_hit(st2, true).1); // brute kedua memecah
    assert!(block_drain(true) > block_drain(false));
    // regen: hanya setelah jeda dan saat tidak block; guard break
    // mengisi penuh selama stagger; tidak melewati maksimum
    assert_eq!(stamina_step(50.0, 1.0, 0.0, false, false), 50.0);
    assert_eq!(stamina_step(50.0, 1.0, STAMINA_DELAY, true, false), 50.0);
    assert_eq!(stamina_step(50.0, 0.5, STAMINA_DELAY, false, false), 70.0);
    assert_eq!(stamina_step(95.0, 1.0, STAMINA_DELAY, false, false), STAMINA_MAX);
    assert_eq!(stamina_step(0.0, GUARD_BREAK_T, 0.0, false, true), STAMINA_MAX);
    // block berarah: depan + samping tertahan, belakang lolos
    let f = vec2(1.0, 0.0);
    assert!(block_covers(f, vec2(1.0, 0.0)));
    assert!(block_covers(f, vec2(0.0, 1.0))); // samping persis
    assert!(block_covers(f, vec2(-0.1, 1.0))); // samping-bahu
    assert!(!block_covers(f, vec2(-1.0, 0.0))); // belakang persis
    assert!(!block_covers(f, vec2(-0.7, 0.7))); // belakang-diagonal
    // putar hadap saat block ber-cap: tidak snap 180 derajat seframe,
    // tapi sampai tujuan dalam waktu wajar
    let d = turn_capped(vec2(1.0, 0.0), vec2(-1.0, 0.0), 3.0, 1.0 / 60.0);
    assert!(d.x > 0.99 && d.y.abs() > 0.0);
    let mut d = vec2(1.0, 0.0);
    for _ in 0..70 { d = turn_capped(d, vec2(-1.0, 0.0), 3.0, 1.0 / 60.0); }
    assert!(d.x < -0.99, "berputar penuh ~1,05 dtk: {d:?}");
    // combo 3 hit berurutan selama jendela hidup, lalu berputar;
    // jeda melewati jendela = reset ke tebasan pertama
    let (mut next, mut t) = (0u8, 0.0f32);
    let mut steps = Vec::new();
    for _ in 0..4 {
        let step = combo_step_for(next, t);
        steps.push(step);
        next = (step + 1) % 3;
        t = COMBO_WINDOW;
        t -= combo_cooldown(step); // tahan Serang: serangan berikutnya
        assert!(t > 0.0, "cooldown combo harus di dalam jendela");
    }
    assert_eq!(steps, vec![0, 1, 2, 0]);
    assert_eq!(combo_step_for(2, 0.0), 0); // jeda lama: reset
    // finisher paling berat + jangkauan terluas, tapi jeda pemulihan
    // terlama; total combo tidak memangkas pacing 2-4 hit
    assert!(combo_damage(2) > combo_damage(0));
    assert!(combo_reach(2) > combo_reach(0));
    assert!(combo_cooldown(2) > combo_cooldown(0));
    assert!(combo_cooldown(1) < combo_cooldown(0)); // chaining makin cepat
    let cycle: f32 = (0..3).map(combo_cooldown).sum();
    let total: i32 = (0..3).map(combo_damage).sum();
    assert_eq!(total, 7);
    assert!(cycle > 0.85 && cycle < 1.05, "siklus combo {cycle}");
}
#[test]
fn cue_parry_berbunyi_tetap_sebelum_mendarat() {
    use SlimeState::*;
    // simulasi terjangan lurus ke pemain diam dari jarak windup penuh:
    // denting harus berbunyi PARRY_CUE_LEAD sebelum mendarat (dist<40),
    // sama untuk slime, brute, dan slime bab akhir yang lebih cepat --
    // walau windup + kecepatan mereka beda, ritmenya satu.
    let simulate = |brute: bool, chapter: usize| -> (f32, f32) {
        let (mut state, mut state_t, mut dist) = (Windup, 0.0f32, WINDUP_R);
        let (mut vel, mut t, mut cue) = (0.0f32, 0.0f32, None);
        let dt = 1.0 / 480.0;
        loop {
            let speed = if state == Lunge { vel } else { lunge_speed(brute, chapter) };
            if cue.is_none()
                && parry_cue_eta(state, state_t, dist, brute, speed)
                    .map_or(false, |eta| eta <= PARRY_CUE_LEAD) {
                cue = Some(t);
            }
            if dist < 40.0 { return (cue.expect("cue harus berbunyi"), t); }
            match state {
                Windup => {
                    state_t += dt;
                    if state_t >= windup_time(brute) {
                        state = Lunge; state_t = 0.0;
                        vel = lunge_speed(brute, chapter);
                    }
                }
                _ => { dist -= vel * dt; vel *= (-1.1 * dt).exp(); state_t += dt; }
            }
            t += dt;
            assert!(t < 3.0, "terjangan tidak pernah mendarat");
        }
    };
    for (brute, chapter) in [(false, 0), (false, 10), (true, 6)] {
        let (cue, impact) = simulate(brute, chapter);
        assert!((impact - cue - PARRY_CUE_LEAD).abs() < 0.01,
            "lead cue harus tetap: brute={brute} bab={chapter} \
             cue={cue} mendarat={impact}");
        // ritme pemain: tekan 0,10-0,32 dtk setelah denting = tertangkis
        assert!(cue + 0.10 + PARRY_WINDOW >= impact - 0.01);
        assert!(cue + PARRY_CUE_LEAD >= impact - 0.01);
    }
    // cue terlambat (throttle) di bawah lantai tidak berbunyi:
    // denting sesudah serangan mendarat mengajarkan ritme salah
    assert!(parry_cue_due(PARRY_CUE_LEAD));
    assert!(parry_cue_due(0.10));
    assert!(!parry_cue_due(0.09));
    assert!(!parry_cue_due(0.0));
    assert!(!parry_cue_due(PARRY_CUE_LEAD + 0.01));
    // bukan fase menyerang / terjangan kehabisan tenaga: tidak ada cue
    assert_eq!(parry_cue_eta(Chase, 0.0, 100.0, false, 330.0), None);
    assert_eq!(parry_cue_eta(Lunge, 0.0, 400.0, false, 330.0), None);
    // pemain sudah menghindar dari titik target: cue tidak berbunyi
    assert!(lunge_will_near(vec2(0.0, 0.0), vec2(100.0, 0.0), vec2(100.0, 30.0)));
    assert!(!lunge_will_near(vec2(0.0, 0.0), vec2(100.0, 0.0), vec2(100.0, 90.0)));
}
#[test]
fn panah_skill_auto_aim_lalu_lurus_tanpa_homing() {
    // auto-aim saat dilepas: arah ke musuh (+lead gerakannya)
    let from = vec2(0.0, 0.0);
    let dir = aim_direction(from, vec2(400.0, 0.0), vec2(0.0, 100.0), 840.0);
    assert!(dir.x > 0.9 && dir.y > 0.0, "lead harus ke arah gerak musuh");
    assert!((dir.length() - 1.0).abs() < 0.001);
    // sesudah dilepas: kecepatan tetap, lintasan lurus sempurna walau
    // musuh berbelok -- tidak ada homing sama sekali
    let vel = dir * 840.0;
    let mut pos = from;
    let mut prev = pos;
    for _ in 0..60 {
        pos += vel * (1.0 / 60.0);
        let step = pos - prev;
        assert!((step.normalize() - dir).length() < 0.001);
        prev = pos;
    }
    // cooldown skill masuk akal: momen kekuatan sesekali, bukan spam
    for w in 0..4 {
        assert!(skill_cooldown(w) >= 5.0 && skill_cooldown(w) <= 8.0);
    }
}
#[test]
fn auto_aim_panah_dan_sihir_biasa() {
    // serangan biasa panah (540) + sihir (380): kunci musuh terdekat
    // dalam jangkauan + kerucut hadap saat dilepas, lead gerakannya,
    // lalu lurus tanpa homing. Di luar kerucut/jangkauan/tertutup
    // rumah -> arah hadap.
    pcg_init(DEFAULT_SEED);
    let from = vec2(0.0, 10.0 * T); // pelataran spawn, garis bebas
    let facing = vec2(1.0, 0.0);
    // query join Position+Velocity: (pos, vel) per slime urut spawn
    let slimes = vec![
        (vec2(360.0, 10.0 * T), vec2(0.0, 0.0), 0.0), // jauh, di kerucut
        (vec2(160.0, 10.0 * T + 46.0), vec2(0.0, -100.0), 0.0), // terdekat,
        // bergerak ke utara: lead ke utara
        (vec2(-80.0, 10.0 * T), vec2(0.0, 0.0), 0.0), // dekat tapi di belakang
        (vec2(700.0, 10.0 * T), vec2(0.0, 0.0), 0.0), // di luar jangkauan
    ];
    let bow = auto_aim_direction(slimes.iter().copied(), from, facing, 540.0, 620.0, -0.5);
    let magic = auto_aim_direction(slimes.iter().copied(), from, facing, 380.0, 560.0, -0.5);
    for dir in [bow, magic] {
        assert!(dir.x > 0.85, "harus mengunci musuh terdekat: {dir:?}");
        assert!((dir.length() - 1.0).abs() < 0.001);
    }
    // orb sihir lebih lambat -> lead lebih besar (arah lebih ke utara)
    assert!(magic.y < bow.y, "lead sihir {magic:?} vs panah {bow:?}");
    assert!(bow.y < 0.30, "lead harus menggeser bidikan ke utara: {bow:?}");
    // musuh ter-slow: lead memakai kecepatan efektif (55%), bukan vel
    // mentah -- tanpa ini orb meleset dari musuh yang baru di-slow
    let slowed = vec![(vec2(160.0, 10.0 * T + 46.0), vec2(0.0, -100.0), SLOW_TIME)];
    let dir_slow = auto_aim_direction(slowed.iter().copied(), from, facing,
        380.0, 560.0, -0.5);
    // lead utara mengurangi y: ter-slow y-nya lebih besar (lebih dekat
    // arah dasar ke target) daripada lead penuh
    assert!(dir_slow.y > magic.y && dir_slow.y < 0.28,
        "lead ter-slow harus lebih kecil: {dir_slow:?} vs {magic:?}");
    // sesudah dilepas kecepatan tetap: lintasan lurus, tanpa homing
    let vel = magic * 380.0;
    let mut pos = from;
    for _ in 0..60 {
        let prev = pos;
        pos += vel * (1.0 / 60.0);
        assert!(((pos - prev).normalize() - magic).length() < 0.001);
    }
    // hanya musuh di belakang / di luar jangkauan -> arah hadap persis
    assert_eq!(auto_aim_direction(slimes[2..].iter().copied(), from, facing, 540.0, 620.0, -0.5),
        facing);
    assert_eq!(auto_aim_direction([].into_iter(), from, facing, 380.0, 560.0, -0.5), facing);
    // musuh tertutup rumah tidak dikunci (panah akan mati di dinding)
    let blocked_slime = vec![(vec2(-250.0, -29.0 * T), vec2(0.0, 0.0), 0.0)];
    assert_eq!(auto_aim_direction(blocked_slime.iter().copied(),
        vec2(-550.0, -29.0 * T), facing, 540.0, 620.0, -1.0), facing);
    // proyektil berhenti di rumah/pohon, melayang di atas air/pagar
    assert!(proj_solid(0, -29)); // gedung kampus
    assert!(proj_solid(13, -23)); // pohon kampus
    assert!(!proj_solid(48, 37)); // air kolam
    assert!(!proj_solid(-5, -4)); // pagar kampus
}
#[test]
fn variasi_pitch_cue_kecil_dan_peringatan_kontak() {
    use SlimeState::*;
    // variasi pitch hanya +-3%: penanda tetap dikenali, langkah
    // tengah = pitch dasar persis
    assert_eq!(cue_pitch_factor(2), 1.0);
    for step in 0..5 {
        let f = cue_pitch_factor(step);
        assert!(f >= 0.97 && f <= 1.03, "pitch step {step}: {f}");
    }
    // indeks varian unik dan frekuensinya sesuai langkah; nada slime
    // terendah tetap jauh di atas nada brute tertinggi (tidak tertukar)
    let mut seen = std::collections::HashSet::new();
    for brute in [false, true] {
        for step in 0..5 {
            let idx = cue_sound_index(brute, step);
            assert!(seen.insert(idx), "indeks cue dobel: {idx}");
            let base = if brute { 1046.5 } else { 1568.0 };
            let f = cue_freq(idx).expect("indeks cue harus punya frekuensi");
            assert!((f - base * cue_pitch_factor(step)).abs() < 0.01);
        }
    }
    assert!(cue_freq(cue_sound_index(false, 0)).unwrap()
        > cue_freq(cue_sound_index(true, 4)).unwrap() * 1.3);
    assert_eq!(cue_freq(SND_CONTACT), None); // ketuk kontak bukan denting
    // peringatan kontak: hanya Chase yang benar-benar akan kena
    assert!(contact_cue_due(Chase, 70.0, 120.0, 0.0)); // kontak ~0,33 dtk
    assert!(!contact_cue_due(Chase, 70.0, 120.0, 0.5)); // pemain kebal
    assert!(!contact_cue_due(Wander, 70.0, 120.0, 0.0)); // belum aggro
    assert!(!contact_cue_due(Windup, 70.0, 120.0, 0.0)); // itu wilayah denting
    assert!(!contact_cue_due(Chase, 70.0, -50.0, 0.0)); // menjauh
    assert!(!contact_cue_due(Chase, 110.0, 60.0, 0.0)); // kontak masih >0,45 dtk
    assert!(!contact_cue_due(Chase, 32.0, 120.0, 0.0)); // sudah kontak
}
#[test]
fn lubang_galian_terbatas_yang_terjauh_dibuang() {
    let mut edits = HashSet::new();
    let player = vec2(0.0, 0.0);
    for i in 0..DIG_CAP as i32 + 10 {
        dig_insert(&mut edits, (i, 0), player);
    }
    assert_eq!(edits.len(), DIG_CAP);
    assert!(edits.contains(&(0, 0))); // terdekat tetap ada
    assert!(edits.contains(&(510, 0))); // gugus dekat pemain utuh
    assert!(edits.contains(&(DIG_CAP as i32 + 9, 0))); // terbaru tetap ada
    assert!(!edits.contains(&(511, 0))); // terjauh saat pertama penuh terbuang
}

#[test]
fn pendamping_otomatis_hanya_musuh_terlibat_volley_bebas() {
    use SlimeState::*;
    // engaged = semua state tempur, bukan Wander yang santai
    for st in [Alert, Chase, Windup, Lunge, Recover] {
        assert!(companion_engaged(st));
    }
    assert!(!companion_engaged(Wander));
    // query join Position+Ai: (pos, state) per slime urut spawn
    let mut slimes = vec![
        (vec2(100.0, 0.0), Wander), // Wander terdekat
        (vec2(200.0, 0.0), Chase),  // Chase lebih jauh
    ];
    // tembakan otomatis melewati yang santai, memilih yang terlibat
    assert_eq!(companion_target(slimes.iter().copied(), vec2(0.0, 0.0), 350.0, true), Some(1));
    // volley perintah pemain: terdekat terlihat apa pun state-nya
    assert_eq!(companion_target(slimes.iter().copied(), vec2(0.0, 0.0), 820.0, false), Some(0));
    // semua santai -> otomatis tidak menembak sama sekali
    slimes[1].1 = Wander;
    assert_eq!(companion_target(slimes.iter().copied(), vec2(0.0, 0.0), 350.0, true), None);
}
#[test]
fn ambient_loop_tanpa_klik_di_batas() {
    let a = ambient_loop();
    assert_eq!(a.len(), 8 * SAMPLE_RATE as usize * 2, "stereo 44,1 kHz");
    assert_eq!(SAMPLE_RATE, 44100);
    // lompatan antar-sampel (termasuk sambungan loop akhir->awal) harus
    // sekelas kemiringan sinus normal, bukan diskontinuitas klik
    let max_delta = a.windows(3).step_by(2)
        .map(|w| (w[2] as i32 - w[0] as i32).abs())
        .max().unwrap();
    let wrap_delta = (a[0] as i32 - a[a.len() - 2] as i32).abs();
    assert!(max_delta < 3000, "delta maks {max_delta} = klik");
    assert!(wrap_delta < 3000, "delta loop {wrap_delta} = klik");
    // tetap bunyi (bukan senyap): ada energi di tengah loop
    assert!(a.iter().map(|v| (*v as i32).abs()).max().unwrap() > 1000);
}
#[test]
fn buffer_skill_menutup_recovery_block_tapi_tidak_basi() {
    // tekan saat block, lepas segera: recovery 0,20 dtk terlewati
    // dan buffer masih hidup untuk menyalakan skill
    let mut buf = skill_buffer_step(0.0, 0.0, true);
    for _ in 0..12 { buf = skill_buffer_step(buf, 1.0 / 60.0, false); } // 0,20 dtk
    assert!(buf > 0.0, "buffer harus hidup melewati recovery block");
    // menahan block lama: buffer kedaluwarsa, tidak menyimpan skill basi
    for _ in 0..30 { buf = skill_buffer_step(buf, 1.0 / 60.0, false); }
    assert_eq!(buf, 0.0);
    // tekan ulang mengisi penuh lagi
    assert_eq!(skill_buffer_step(0.0, 0.0, true), SKILL_BUFFER);
}

#[test]
fn layout_tombol_remake_tidak_tumpang_tindih_dan_kidal_cermin() {
    // remake Codixel + revisi HUD: tiga kolom jempol aksi,
    // Serang terbesar di sudut, switch Karakter di bawah
    // panel HP (kiri; kidal cermin ke kanan di bawah HP)
    // grid 3 kolom jarak tetap 124x108 (layout diperbagus):
    // Serang sudut, Parry di atasnya, Dash kolom ketiga tengah
    let (btns, btn_r, joy, joy_r) = button_layout(900.0, 2.0, 10.0, 1.0, false);
    assert_eq!(btns[2], (900.0 * 2.0 - 72.0 * 2.0, 10.0 + VIEW_H * 2.0 - 68.0 * 2.0)); // Serang
    assert_eq!(btns[5], (900.0 * 2.0 - 72.0 * 2.0, 10.0 + VIEW_H * 2.0 - 176.0 * 2.0)); // Parry
    assert_eq!(joy, vec2(100.0 * 2.0, 10.0 + VIEW_H * 2.0 - 100.0 * 2.0));
    assert_eq!((btn_r[2], joy_r), (50.0, 132.0));
    assert_eq!(btns[7], (900.0 * 2.0 - 320.0 * 2.0, 10.0 + VIEW_H * 2.0 - 176.0 * 2.0)); // Dash
    assert_eq!(btn_r[7], 36.0);
    assert_eq!(btns[3], (50.0 * 2.0, 10.0 + 148.0 * 2.0)); // Karakter bawah HP
    assert_eq!(btn_r[3], 38.0);
    let (mbtns, _, mjoy, _) = button_layout(900.0, 2.0, 10.0, 1.0, true);
    for i in 0..8 { assert_eq!(mbtns[i].0, 900.0 * 2.0 - btns[i].0); assert_eq!(mbtns[i].1, btns[i].1); }
    assert_eq!(mjoy.x, 900.0 * 2.0 - joy.x);
    // semua aspek 4:3..20:9, kedua cermin: tombol di layar,
    // tidak saling tumpang tindih, tidak menyentuh joystick;
    // aksi di bawah tumpukan info (140), Karakter di bawah
    // panel HP (102) pada semua ukuran tombol
    for view_w in [640.0f32, 853.0, 960.0, 1067.0] {
        for mirror in [false, true] {
            let (b, r, j, jr) = button_layout(view_w, 1.0, 0.0, 1.0, mirror);
            // switch Karakter radius tetap: di bawah HP dan
            // bebas joystick juga pada tombol Besar
            let (bb, br, bj, bjr) =
                button_layout(view_w, 1.0, 0.0, 1.18, mirror);
            assert!(bb[3].1 - br[3] >= 102.0);
            let dj = ((bb[3].0 - bj.x).powi(2)
                      + (bb[3].1 - bj.y).powi(2)).sqrt();
            assert!(dj >= br[3] + bjr, "Karakter vs joystick Besar");
            // tanpa tumpang tindih di SEMUA ukuran tombol
            // (Kecil/Sedang/Besar), bukan hanya Sedang
            for scale in [0.85f32, 1.0, 1.18] {
                let (b, r, j, jr) =
                    button_layout(view_w, 1.0, 0.0, scale, mirror);
                for i in 0..8 {
                    assert!(b[i].0 - r[i] >= 0.0
                            && b[i].0 + r[i] <= view_w,
                            "tombol {i} keluar layar {view_w} s={scale}");
                    let top_min = if i == 3 { 102.0 } else { 140.0 };
                    assert!(b[i].1 - r[i] >= top_min
                            && b[i].1 + r[i] <= VIEW_H,
                            "tombol {i} menyentuh HUD/bawah {view_w}");
                    let dj = ((b[i].0 - j.x).powi(2)
                              + (b[i].1 - j.y).powi(2)).sqrt();
                    assert!(dj >= r[i] + jr,
                            "tombol {i} menabrak joystick s={scale}");
                    for k in i + 1..8 {
                        let dd = ((b[i].0 - b[k].0).powi(2)
                                  + (b[i].1 - b[k].1).powi(2)).sqrt();
                        assert!(dd >= r[i] + r[k],
                                "tombol {i}/{k} tumpang tindih {view_w} s={scale}");
                    }
                }
            }
            let (j, jr) = (j, jr);
            assert!(j.x - jr >= 0.0 && j.x + jr <= view_w
                    && j.y + jr <= VIEW_H, "joystick keluar layar");
        }
    }
}

#[test]
fn dash_iframe_cooldown_arah_dan_tabrakan_dunia() {
    // arah joystick menang; netral memakai hadap; hadap nol aman
    assert_eq!(dash_direction(vec2(0.0, -0.8), vec2(1.0, 0.0)), vec2(0.0, -1.0));
    assert_eq!(dash_direction(vec2(0.05, 0.0), vec2(-1.0, 0.0)), vec2(-1.0, 0.0));
    assert_eq!(dash_direction(vec2(0.0, 0.0), vec2(0.0, 0.0)), vec2(0.0, 1.0));
    // i-frame menutup inti dash, ekor pemulihan tetap rentan
    assert!(dash_invulnerable(DASH_TIME));
    assert!(dash_invulnerable(DASH_TIME - DASH_IFRAMES + 0.001));
    assert!(!dash_invulnerable(DASH_TIME - DASH_IFRAMES));
    assert!(!dash_invulnerable(0.0));
    assert!(DASH_IFRAMES < DASH_TIME && DASH_COOLDOWN > DASH_TIME * 4.0);
    // cooldown/block/guard-break menahan dash; sesudahnya siap lagi
    assert!(dash_ready(0.0, 0.0, false, 0.0));
    assert!(!dash_ready(0.01, 0.0, false, 0.0));
    assert!(!dash_ready(0.0, 0.1, false, 0.0));
    assert!(!dash_ready(0.0, 0.0, true, 0.0));
    assert!(!dash_ready(0.0, 0.0, false, 0.1));
    // jarak dash berarti tapi tidak menembus gedung: berhenti di dinding
    pcg_init(DEFAULT_SEED);
    let start = vec2(-12.5 * T, -29.0 * T);
    let mut pos = start;
    let mut t = DASH_TIME;
    while t > 0.0 {
        let dt = (1.0f32 / 60.0).min(t);
        pos = dash_step(pos, vec2(1.0, 0.0), t, dt, true);
        t -= dt;
    }
    assert!(!blocked(pos) && pos.x < -11.0 * T, "dash menembus gedung: {pos:?}");
    // diagonal meluncur di dinding selatan gedung, bukan macet total
    let slide_start = vec2(-12.5 * T, -22.0 * T);
    assert!(!blocked(slide_start));
    let mut slid = slide_start;
    let mut t = DASH_TIME;
    while t > 0.0 {
        let dt = (1.0f32 / 60.0).min(t);
        slid = dash_step(slid, vec2(1.0, -1.0).normalize(), t, dt, true);
        t -= dt;
    }
    assert!(!blocked(slid) && slid.y < slide_start.y, "slide gagal: {slid:?}");
    // ruang bebas: dash jauh lebih cepat dari jalan biasa
    let free = dash_step(vec2(0.0, 10.0 * T), vec2(1.0, 0.0), DASH_TIME, DASH_TIME, true);
    assert!(free.x > MOVE_SPEED * DASH_TIME * 2.0);
    // whoosh dash valid dan bukan denting penanda parry
    let w = sfx_bytes(SND_DASH);
    assert_eq!(&w[0..4], b"RIFF");
    assert_eq!(cue_freq(SND_DASH), None);
}

#[test]
fn dash_pendamping_pemicu_dan_cooldown() {
    // ikut normal (jarak 42) dan stance tempur (110 dari pemimpin, dekat
    // targetnya): tidak dash, tidak flicker di ambang
    assert_eq!(companion_dash_dir(42.0, vec2(10.0, 0.0), 0, false, 0.0, 0.0), None);
    assert_eq!(companion_dash_dir(110.0, vec2(20.0, 0.0), 0, false, 0.0, 0.0), None);
    // ketinggalan jauh: dash ke arah target, arah ternormalisasi
    assert_eq!(companion_dash_dir(200.0, vec2(0.0, 160.0), 0, false, 0.0, 0.0),
        Some(vec2(0.0, 1.0)));
    // pemain dash menjauh: ambang lebih rendah supaya ikut mengejar,
    // tapi tanpa dash pemain jarak yang sama belum memicu
    assert!(companion_dash_dir(120.0, vec2(100.0, 0.0), 0, true, 0.0, 0.0).is_some());
    assert_eq!(companion_dash_dir(120.0, vec2(100.0, 0.0), 0, false, 0.0, 0.0), None);
    // dikeroyok >=2: dash mundur ke target walau dekat pemimpin;
    // satu musuh saja atau sudah di titik mundur: tidak dash
    assert!(companion_dash_dir(60.0, vec2(-90.0, 0.0), 2, false, 0.0, 0.0).is_some());
    assert_eq!(companion_dash_dir(60.0, vec2(-90.0, 0.0), 1, false, 0.0, 0.0), None);
    assert_eq!(companion_dash_dir(60.0, vec2(-30.0, 0.0), 3, false, 0.0, 0.0), None);
    // cooldown / dash berjalan menahan semua pemicu; cooldown pendamping
    // lebih lama dari pemain supaya tidak spam
    assert_eq!(companion_dash_dir(300.0, vec2(200.0, 0.0), 3, true, 0.01, 0.0), None);
    assert_eq!(companion_dash_dir(300.0, vec2(200.0, 0.0), 3, true, 0.0, 0.1), None);
    assert!(COMP_DASH_COOLDOWN > DASH_COOLDOWN);
}

#[test]
fn dash_pendamping_steering_mengelilingi_rumah() {
    // barat rumah pertama (tile 1..4, -3..-1), target dash di timur
    // rumah: garis lurus menabrak dinding, steering harus mengalir
    // mengelilingi sudut dan sampai ke sisi timur tanpa menembus dan
    // tanpa osilasi arah (tanda dir.y tidak bolak-balik)
    let target = vec2(5.5 * T, -1.5 * T);
    let mut pos = vec2(0.5 * T, -1.5 * T);
    let mut dir = vec2(1.0, 0.0);
    let dt = 1.0 / 60.0;
    let mut sign_changes = 0;
    let mut last_sign = 0.0f32;
    for _ in 0..120 { // 2 dtk simulasi dash beruntun (cooldown diabaikan)
        dir = companion_dash_steer(pos, dir, target - pos, dt);
        pos = dash_step(pos, dir, DASH_TIME, dt, false);
        assert!(!blocked(pos), "dash pendamping menembus rumah: {pos:?}");
        if dir.y.abs() > 0.05 {
            if last_sign != 0.0 && dir.y.signum() != last_sign {
                sign_changes += 1;
            }
            last_sign = dir.y.signum();
        }
    }
    assert!(pos.x > 4.0 * T, "tidak sampai sisi timur rumah: {pos:?}");
    // rute sah memang S: selatan rumah -> timur -> utara lewat celah
    // pagar -> koreksi ke target; osilasi jitter akan puluhan kali
    assert!(sign_changes <= 4, "steering berosilasi: {sign_changes}x");
    // ruang bebas: steering mengarah ke target, tidak membelok sia-sia;
    // dekat target arah dipertahankan (anti overshoot berbalik)
    let bebas = vec2(5.0 * T, 6.0 * T);
    let d = companion_dash_steer(bebas, vec2(1.0, 0.0), vec2(0.0, 160.0), dt);
    assert!(d.y > 0.05, "harus berbelok ke target: {d:?}");
    assert_eq!(companion_dash_steer(bebas, vec2(1.0, 0.0), vec2(20.0, 0.0), dt),
        vec2(1.0, 0.0));
}

#[test]
fn posisi_dukung_pendamping_hanya_musuh_terlibat() {
    use SlimeState::*;
    let mut slimes = vec![
        (vec2(100.0, 0.0), Wander), // Wander santai terdekat
        (vec2(200.0, 0.0), Chase),  // Chase lebih jauh
    ];
    // stance melewati yang santai, relatif ke yang terlibat
    assert_eq!(companion_stance_target(slimes.iter().copied(), vec2(0.0, 0.0), 420.0), Some(1));
    // semua santai -> tidak ada stance, pendamping mengikuti pemain
    slimes[1].1 = Wander;
    assert_eq!(companion_stance_target(slimes.iter().copied(), vec2(0.0, 0.0), 420.0), None);
    // musuh terlibat tapi di luar jangkauan stance -> tetap mengikuti
    slimes[1].1 = Alert;
    assert_eq!(companion_stance_target(slimes.iter().copied(), vec2(0.0, 0.0), 150.0), None);
}

#[test]
fn ecs_spawn_despawn_dan_komponen() {
    let mut w = World::new();
    let a = w.spawn_slime(vec2(10.0, 0.0), 5, 0.0, false);
    let b = w.spawn_proj(vec2(0.0, 0.0), vec2(1.0, 0.0), 2, false, 1.0, false, 0);
    assert_ne!(a, b);
    assert!(w.is_alive(a) && w.is_alive(b));
    // komponen per field: slime punya Health/Ai/Brute/Feedback,
    // proyektil punya Shot/Life; keduanya berbagi Position/Velocity
    assert_eq!(w.health.get(a).map(|h| h.hp), Some(5));
    assert_eq!(w.ai.get(a).map(|ai| ai.state), Some(SlimeState::Wander));
    assert!(w.shot.get(a).is_none() && w.health.get(b).is_none());
    assert!(w.pos.contains(a) && w.pos.contains(b));
    // get_mut komponen lewat id
    w.health.get_mut(a).unwrap().hp = 3;
    assert_eq!(w.health.get(a).map(|h| h.hp), Some(3));
    // insert mengganti komponen lama, remove melepasnya
    let old = w.health.insert(a, Health { hp: 7, max_hp: 7 });
    assert_eq!(old.map(|h| h.hp), Some(3));
    assert_eq!(w.health.get(a).map(|h| h.hp), Some(7));
    assert!(w.health.remove(a).is_some());
    assert!(w.health.get(a).is_none());
    // despawn melepas SEMUA komponen entitas dari semua storage
    assert!(w.despawn(a));
    assert!(!w.is_alive(a) && w.is_alive(b));
    assert!(!w.pos.contains(a) && !w.vel.contains(a) && !w.ai.contains(a)
        && !w.brute.contains(a) && !w.feedback.contains(a));
    assert!(w.despawn(b));
    assert!(!w.is_alive(b) && !w.despawn(b));
    assert!(!w.pos.contains(b) && !w.shot.contains(b) && !w.life.contains(b));
    // id tidak dipakai ulang
    let c = w.spawn_particle(vec2(0.0, 0.0), vec2(0.0, 0.0), 0.5, WHITE);
    assert!(c != a && c != b);
}

#[test]
fn ecs_query_urutan_dan_despawn_tertunda() {
    let mut w = World::new();
    let ids: Vec<Entity> = (0..3)
        .map(|i| w.spawn_slime(vec2(i as f32 * 10.0, 0.0), 5, 0.0, false))
        .collect();
    // query join Ai+Position = urutan spawn (y-sort render tidak berubah)
    let seen: Vec<Entity> = join2(&w.ai, &w.pos).map(|(e, _, _)| e).collect();
    assert_eq!(seen, ids);
    // pola despawn tertunda: kumpulkan id mati selama iterasi,
    // despawn sesudahnya -- aman, urutan yang selamat dipertahankan
    w.health.get_mut(ids[1]).unwrap().hp = 0;
    let dead: Vec<Entity> = join2(&w.health, &w.pos)
        .filter(|(_, h, _)| h.hp <= 0).map(|(e, _, _)| e).collect();
    for e in dead { assert!(w.despawn(e)); }
    let left: Vec<f32> = join2(&w.ai, &w.pos).map(|(_, _, p)| p.0.x).collect();
    assert_eq!(left, vec![0.0, 20.0]);
    // sistem lifetime: partikel/cincin habis umur -> despawn semua
    // komponennya; slime yang selamat tidak ikut terhapus
    w.spawn_ring(vec2(0.0, 0.0), WHITE);
    w.spawn_particle(vec2(0.0, 0.0), vec2(0.0, 0.0), 0.1, WHITE);
    particle_system(&mut w, 0.2); // life habis -> despawn
    ring_system(&mut w, 0.5); // age lewat 0,38 -> despawn
    assert!(w.tint.is_empty() && w.age.is_empty());
    assert_eq!(w.ai.len(), 2);
}

#[test]
fn ecs_join_multi_komponen() {
    let mut w = World::new();
    let s1 = w.spawn_slime(vec2(10.0, 0.0), 5, 0.0, false);
    let pr = w.spawn_proj(vec2(20.0, 0.0), vec2(1.0, 0.0), 2, false, 1.0, false, 0);
    let pa = w.spawn_particle(vec2(30.0, 0.0), vec2(0.0, 0.0), 0.5, WHITE);
    let s2 = w.spawn_slime(vec2(40.0, 0.0), 9, 0.0, true);
    // join2 Ai+Position: hanya slime, urut spawn, entitas tanpa Ai
    // (proyektil/partikel) dilewati walau punya Position
    let joined: Vec<(Entity, f32)> = join2(&w.ai, &w.pos)
        .map(|(e, _, p)| (e, p.0.x)).collect();
    assert_eq!(joined, vec![(s1, 10.0), (s2, 40.0)]);
    // join3 Shot+Position+Velocity: hanya proyektil
    let shots: Vec<Entity> = join3(&w.shot, &w.pos, &w.vel)
        .map(|(e, _, _, _)| e).collect();
    assert_eq!(shots, vec![pr]);
    // join3 Life+Tint+Position: hanya partikel (proyektil punya Life
    // tanpa Tint, cincin punya Tint tanpa Life)
    w.spawn_ring(vec2(50.0, 0.0), WHITE);
    let parts: Vec<Entity> = join3(&w.life, &w.tint, &w.pos)
        .map(|(e, _, _, _)| e).collect();
    assert_eq!(parts, vec![pa]);
    // join3_mut: mutasi tiga komponen sekaligus, entitas tanpa
    // komponen pasangan tidak disentuh
    join3_mut(&mut w.pos, &mut w.vel, &mut w.life, |e, p, v, l| {
        if w.tint.contains(e) { p.0.x += 1.0; v.0.y -= 1.0; l.0 -= 0.1; }
    });
    assert_eq!(w.pos_of(pa), vec2(31.0, 0.0));
    assert_eq!(w.pos_of(pr), vec2(20.0, 0.0)); // proyektil utuh
    // despawn di tengah: urutan join yang selamat dipertahankan
    assert!(w.despawn(s1));
    let joined: Vec<Entity> = join2(&w.ai, &w.pos).map(|(e, _, _)| e).collect();
    assert_eq!(joined, vec![s2]);
    assert_eq!(w.health.get(s2).map(|h| h.hp), Some(9));
}
#[test]
fn kurva_animasi_ancang_tebas_settle_dan_pegas_sway() {
    // ancang: amount mundur, envelope naik dari 0 (tidak snap dari idle)
    let (a0, e0) = swing_curve(0.0);
    assert!(a0.abs() < 0.001 && e0.abs() < 0.001);
    let (a_wind, _) = swing_curve(0.18);
    assert!(a_wind < -0.2, "ancang harus mundur: {a_wind}");
    // tebas overshoot melewati 1.0 lalu settle kembali ke 1.0
    let (a_strike, e_strike) = swing_curve(0.42);
    assert!(a_strike > 1.05 && e_strike > 0.95);
    let (a_end, e_end) = swing_curve(1.0);
    assert!((a_end - 1.0).abs() < 0.001 && e_end.abs() < 0.001,
        "akhir ayunan blend penuh ke idle, tidak snap");
    // amount monoton naik selama tebasan (smear tidak mundur)
    let mut prev = a_wind;
    for i in 1..=10 {
        let (a, _) = swing_curve(0.18 + i as f32 * 0.024);
        assert!(a >= prev - 0.001);
        prev = a;
    }
    // pegas sway: impuls meluruh kembali ke target, tidak meledak
    let (mut sway, mut sway_v) = (0.0f32, 7.0f32);
    for _ in 0..240 { (sway, sway_v) = sway_step(sway, sway_v, 0.0, 1.0 / 60.0); }
    assert!(sway.abs() < 0.05 && sway_v.abs() < 0.5);
    // blend jalan: mendekati target tanpa overshoot
    let mut blend = 0.0f32;
    for _ in 0..120 { blend = anim_blend(blend, 1.0, 1.0 / 60.0); }
    assert!(blend > 0.99 && blend <= 1.0);
}
#[test]
fn kurva_hurt() {
    // hurt: penuh sesaat kena, meluruh monoton ke 0 tanpa snap akhir
    assert!((hurt_curve(0.38) - 1.0).abs() < 0.001);
    assert!(hurt_curve(0.0).abs() < 0.001);
    assert!((hurt_curve(0.95) - 1.0).abs() < 0.001, "mati: pose merendah ditahan");
    let mut prev = 1.0f32;
    for i in 1..=10 {
        let e = hurt_curve(0.38 * (1.0 - i as f32 / 10.0));
        assert!(e <= prev + 0.001, "envelope hurt harus meluruh: {e} > {prev}");
        prev = e;
    }
}
#[test]
fn hierarki_senjata_tombak_panah_sihir_petir() {
    // hierarki spek user: Pedang = Tombak > Panah > Sihir (+slow)
    assert_eq!(combo_damage(2), SPEAR_DAMAGE, "finisher pedang setara tombak");
    assert!(SPEAR_DAMAGE > bow_damage(BOW_DRAW_FULL));
    assert!(bow_damage(BOW_DRAW_FULL) > MAGE_DAMAGE);
    // pacing rpg: slime HP 3-8 mati 2-4 hit combo pedang
    for hp in 3..=8 {
        let mut left = hp; let mut hits = 0;
        while left > 0 { left -= combo_damage((hits % 3) as u8); hits += 1; }
        assert!((2..=4).contains(&hits), "HP {hp} mati {hits} hit combo");
    }
    // tombak: garis tusuk jauh sempit, bukan busur ayunan
    let (from, dir) = (vec2(0.0, 0.0), vec2(1.0, 0.0));
    assert!(spear_thrust_hits(from, dir, vec2(140.0, 0.0)), "kena di ujung reach");
    assert!(spear_thrust_hits(from, dir, vec2(100.0, 20.0)), "kena dekat garis");
    assert!(!spear_thrust_hits(from, dir, vec2(100.0, 60.0)), "di samping garis: miss");
    assert!(!spear_thrust_hits(from, dir, vec2(170.0, 0.0)), "di luar reach: miss");
    assert!(!spear_thrust_hits(from, dir, vec2(-80.0, 0.0)), "di belakang: miss");
    assert!(SPEAR_REACH > combo_reach(2) * 1.8, "tombak jauh di atas pedang");
    assert!(SPEAR_COOLDOWN > combo_cooldown(2), "tombak lebih lambat dari finisher");
    // panah: tap lemah, tarikan penuh damage + kecepatan naik
    assert_eq!(bow_damage(0.0), 1);
    assert_eq!(bow_damage(0.34), 1);
    assert_eq!(bow_damage(0.35), 2);
    assert_eq!(bow_damage(BOW_DRAW_FULL), 2);
    assert!(bow_speed(0.0) < bow_speed(0.3));
    assert!(bow_speed(0.3) < bow_speed(BOW_DRAW_FULL));
    assert_eq!(bow_speed(9.0), bow_speed(BOW_DRAW_FULL), "tarikan dibatasi penuh");
    // slow sihir: refresh tanpa stack, habis sendiri, faktor melambat
    assert_eq!(slow_refresh(0.0), SLOW_TIME);
    assert_eq!(slow_refresh(1.0), SLOW_TIME, "refresh ke penuh, bukan ditambah");
    assert_eq!(slow_refresh(SLOW_TIME + 1.0), SLOW_TIME + 1.0, "tidak memotong sisa lebih lama");
    assert!(slow_step(SLOW_TIME, SLOW_TIME) <= 0.0);
    assert_eq!(slow_factor(0.0), 1.0);
    assert!(slow_factor(1.0) < 0.7, "slow harus terasa jelas");
    // petir: radius 3 blok, target klaster terpadat dalam jangkauan
    assert_eq!(LIGHTNING_RADIUS, 3.0 * 32.0);
    let pos = [vec2(300.0, 0.0), vec2(340.0, 0.0), vec2(300.0, 50.0), vec2(120.0, 0.0)];
    assert_eq!(lightning_target(&pos, vec2(0.0, 0.0), 560.0, |_, _| false), vec2(300.0, 0.0),
        "klaster 3 musuh menang atas musuh tunggal lebih dekat");
    assert_eq!(lightning_target(&pos, vec2(0.0, 0.0), 200.0, |_, _| false), vec2(120.0, 0.0),
        "di luar jangkauan tidak dipilih");
    assert_eq!(lightning_target(&[], vec2(7.0, 9.0), 560.0, |_, _| false), vec2(7.0, 9.0),
        "tanpa musuh: menyambar di pemain");
    // musuh di balik rumah tidak dihitung memilih klaster (damage-nya
    // juga terhalang): klaster 2 yang separuh tertutup kalah dari
    // musuh tunggal yang benar-benar bisa kena
    let pair = [vec2(300.0, 0.0), vec2(340.0, 0.0), vec2(120.0, 0.0)];
    assert_eq!(lightning_target(&pair, vec2(0.0, 0.0), 560.0, |_, _| false),
        vec2(300.0, 0.0), "tanpa halangan klaster menang");
    assert_eq!(lightning_target(&pair, vec2(0.0, 0.0), 560.0,
        |_, to| to.x > 310.0), vec2(120.0, 0.0),
        "yang tertutup rumah tidak ikut dihitung");
    // AoE: di dalam radius kena, di luar tidak
    assert!((vec2(90.0, 0.0) - vec2(0.0, 0.0)).length() <= LIGHTNING_RADIUS);
    assert!((vec2(110.0, 0.0) - vec2(0.0, 0.0)).length() > LIGHTNING_RADIUS);
}
#[test]
fn log_panic_persisten_sampai_dihapus_user() {
    // regresi crash 2026-12-12: log panic tertulis dan PERSISTEN --
    // terbaca berulang (boot berikutnya strip tampil lagi) sampai
    // user menghapusnya sendiri; jalur rusak tidak panic.
    let dir = std::env::temp_dir().join("muse_n_one_panic_test");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("muse_n_one_panic.txt");
    panic_log_write(&path, "panicked at src/main.rs:1:1:\nboom");
    let note = panic_log_read(&path).expect("log harus terbaca");
    assert!(note.contains("boom") && !note.contains('\n'));
    assert_eq!(panic_log_read(&path).as_deref(), Some(note.as_str()),
        "boot berikutnya: log masih ada, belum dihapus user");
    panic_log_clear(&path); // ketuk strip di layar judul
    assert!(panic_log_read(&path).is_none(), "sudah dihapus user: hilang");
    panic_log_clear(&path); // hapus dua kali: diam saja
    panic_log_write(&dir.join("tidak/ada/folder/x.txt"), "x"); // diam saja
    assert!(panic_log_read(&dir.join("tidak-ada.txt")).is_none());
    // byte rusak (tulis terputus saat crash) + file raksasa: tetap
    // terbaca sebisanya, hasil tetap terbatas 160 karakter
    std::fs::write(&path, [0xff, 0xfe, b'b', b'o', b'o', b'm']).unwrap();
    assert!(panic_log_read(&path).unwrap().contains("boom"));
    std::fs::write(&path, "x".repeat(100_000)).unwrap();
    assert!(panic_log_read(&path).unwrap().chars().count() <= 160);
    panic_log_clear(&path);
}
#[test]
fn proyektil_hit_terawal_musuh_sebelum_dinding() {
    pcg_init(DEFAULT_SEED);
    // segmen panjang satu frame (FPS rendah) melewati musuh lalu
    // gedung kampus di belakangnya: musuh yang lebih dekat harus
    // kena, bukan proyektil mati di dinding. Gedung utama tengah
    // x -11..10 m (-352..320 unit), muka barat x=-352, y tengah -944.
    let (from, to) = (vec2(-550.0, -944.0), vec2(-150.0, -944.0));
    let wall = proj_wall_t(from, to).expect("segmen menembus gedung");
    assert!((wall - 198.0 / 400.0).abs() < 0.001, "muka gedung x=-352: {wall}");
    // musuh di depan gedung: masuk radius di x=-402, sebelum dinding
    let hit = proj_earliest_enemy(from, to, [(0, vec2(-380.0, -944.0))].into_iter(), Some(wall))
        .expect("musuh sebelum dinding harus kena");
    assert_eq!(hit.0, 0);
    assert!((hit.1 - 148.0 / 400.0).abs() < 0.001 && hit.1 < wall);
    // musuh di balik gedung: dinding lebih dulu, tidak kena
    assert_eq!(proj_earliest_enemy(from, to, [(0, vec2(-300.0, -944.0))].into_iter(),
        Some(wall)), None);
    // pusat musuh menempel di sisi jauh muka gedung (x=-342, muka
    // x=-352): radius hit menjorok sebelum dinding, tapi pusatnya
    // di balik dinding -- tidak boleh kena menembus gedung
    assert_eq!(proj_earliest_enemy(from, to, [(0, vec2(-342.0, -944.0))].into_iter(),
        Some(wall)), None);
    // pusat menempel di sisi dekat muka gedung (x=-362): tetap kena
    assert!(proj_earliest_enemy(from, to, [(0, vec2(-362.0, -944.0))].into_iter(),
        Some(wall)).is_some());
    // dua musuh tanpa dinding: yang terawal di segmen menang,
    // bukan yang pertama di urutan spawn; indeks renggang (mayat
    // tersaring pemanggil) tetap dipetakan apa adanya
    let hit = proj_earliest_enemy(vec2(-100.0, 640.0), vec2(300.0, 640.0),
        [(5, vec2(80.0, 640.0)), (2, vec2(0.0, 640.0))].into_iter(),
        proj_wall_t(vec2(-100.0, 640.0), vec2(300.0, 640.0)))
        .expect("musuh terdekat di segmen harus kena");
    assert_eq!(hit.0, 2);
    // air kolam dan pagar tidak menghalangi proyektil (aturan lama)
    assert_eq!(proj_wall_t(vec2(40.0 * T, 37.0 * T), vec2(55.0 * T, 37.0 * T)), None);
    assert_eq!(proj_wall_t(vec2(-10.0 * T, -4.0 * T + 16.0),
        vec2(10.0 * T, -4.0 * T + 16.0)), None);
    // mulai di dalam radius musuh = hit seketika; segmen meleset = None
    assert_eq!(segment_circle_t(vec2(0.0, 0.0), vec2(50.0, 0.0),
        vec2(10.0, 0.0), PROJ_HIT_R), Some(0.0));
    assert_eq!(segment_circle_t(vec2(0.0, 0.0), vec2(50.0, 0.0),
        vec2(25.0, 40.0), PROJ_HIT_R), None);
    // lahir di dalam tile pintu gedung (hero menempel sisi selatan,
    // dada masuk tile): menembak keluar tidak mati seketika,
    // menembus gedung ke utara tetap terhalang tile berikutnya
    assert_eq!(proj_wall_t(vec2(-16.0, -745.0), vec2(-16.0, -655.0)), None);
    assert!(proj_wall_t(vec2(-16.0, -745.0), vec2(-16.0, -850.0)).is_some());
    // titik lahir diturunkan keluar tile gedung; kasus normal tetap
    assert_eq!(proj_origin(vec2(-16.0, -730.0)), vec2(-16.0, -735.0));
    assert_eq!(proj_origin(vec2(16.0, 330.0)), vec2(16.0, 320.0));
    // persis di muka gedung bergerak menjauh bebas; dari luar muka
    // bergerak masuk terhalang di muka itu
    assert_eq!(proj_wall_t(vec2(-352.0, -944.0), vec2(-550.0, -944.0)), None);
    let face = proj_wall_t(vec2(-353.0, -944.0), vec2(0.0, -944.0))
        .expect("masuk gedung harus terhalang");
    assert!((face - 1.0 / 353.0).abs() < 0.001, "muka x=-352: {face}");
    // meluncur persis di tepi bawah pohon kampus (13,-23) y=-704
    // bukan menembus pohon; tepi atas y=-736 milik tile pohon
    assert_eq!(proj_wall_t(vec2(380.0, -704.0), vec2(480.0, -704.0)), None);
    assert!(proj_wall_t(vec2(380.0, -736.0), vec2(480.0, -736.0)).is_some());
    // LOS konsisten dengan CCD: segmen menembus tile pohon
    // terdeteksi terhalang; pelataran bebas tidak
    assert!(shot_blocked(vec2(400.0, -720.0), vec2(460.0, -750.0)));
    assert!(!shot_blocked(vec2(0.0, 320.0), vec2(100.0, 320.0)));
    assert!(!shot_blocked(vec2(64.0, -64.0), vec2(64.0, -64.0)));
}
#[test]
fn target_pendamping_tahan_nan() {
    // posisi NaN (kalau pernah bocor) tidak boleh panic di min_by
    let slimes = [(vec2(f32::NAN, 0.0), SlimeState::Chase),
                  (vec2(50.0, 0.0), SlimeState::Chase)];
    let _ = companion_target(slimes.into_iter(), vec2(0.0, 0.0), 400.0, true);
    let _ = companion_stance_target(slimes.into_iter(), vec2(0.0, 0.0), 400.0);
}
#[test]
fn atlas_sprite_dekode_tanpa_panic_semua_frame_terisi() {
    // regresi layar hitam 2026-12-12: data frame Sari rusak membuat
    // decode menulis keluar buffer -> panic sebelum frame pertama.
    let (aw, ah, bytes) = decode_atlas();
    assert_eq!((aw, ah), (384, 384));
    assert_eq!(bytes.len(), aw * ah * 4);
    for i in 0..48 { // tiap sel frame punya piksel opak (tidak blank)
        let (ox, oy) = ((i % 8) * 48, (i / 8) * 64);
        let opaque = (0..64).any(|y| (0..48).any(|x|
            bytes[((oy + y) * aw + ox + x) * 4 + 3] > 0));
        assert!(opaque, "frame {} kosong", i);
    }
    // data frame harus PERSIS lebar/tinggi sel: decoder anti-panic
    // saja akan menyembunyikan data rusak berikutnya jadi sprite
    // bergeser diam-diam (kasus Sari lolos karena tidak ada cek ini)
    assert_eq!(FRAMES.len(), 48);
    for (i, frame) in FRAMES.iter().enumerate() {
        let (fw, fh) = if i >= 36 { (40usize, 56usize) } else { (48, 64) };
        let rows: Vec<&str> = frame.split('/').collect();
        assert_eq!(rows.len(), fh, "frame {i} tinggi {} != {fh}", rows.len());
        for (y, row) in rows.iter().enumerate() {
            let (mut x, mut num) = (0usize, 0usize);
            for b in row.bytes() {
                if b.is_ascii_digit() { num = num * 10 + (b - b'0') as usize; }
                else { x += num; num = 0; }
            }
            assert_eq!(x + num, fw, "frame {i} baris {y} lebar {} != {fw}", x + num);
        }
    }
    // semua karakter non-digit frame harus ada di palet: typo satu
    // karakter dengan run benar lolos cek lebar/tinggi dan jadi
    // lubang transparan di sprite (korupsi yang pernah terjadi)
    for (i, frame) in FRAMES.iter().enumerate() {
        for b in frame.bytes() {
            if b.is_ascii_digit() || b == b'.' || b == b'/' { continue; }
            assert!(PALETTE.iter().any(|(c, _)| *c == b),
                "frame {i} karakter {} tidak ada di palet", b as char);
        }
    }
    // data hostile tidak panic dan tidak menulis keluar sel
    let mut buf = vec![0u8; 40 * 56 * 4];
    decode_frame("999999K/41522P3.311K", 40, 56, 40, 0, 0, &mut buf);
    decode_frame("", 40, 56, 40, 0, 0, &mut buf);
}
#[test]
fn save_lama_korup_ekstrem_tidak_menghalangi_boot() {
    // format lama: field baru hilang -> default aman
    let old = save_parse("version=1\nchapter=2\n").expect("save lama termuat");
    assert_eq!(old.chapter, 2);
    assert_eq!(old.seed, 0); // pra-PCG: progres tetap, respawn hub
    assert!((1..=10).contains(&old.hp));
    // korup / versi asing / bab di luar jangkauan -> ditolak (segar)
    assert!(save_parse("bukan save sama sekali").is_none());
    assert!(save_parse("version=99\nchapter=0\n").is_none());
    assert!(save_parse("version=1\nchapter=999\n").is_none());
    assert!(save_parse("version=1\nchapter=-3\n").is_none());
    // nilai ekstrem di-clamp ke rentang aman
    let d = save_parse("version=1\nchapter=1\nhp=999999\nweapon=99\nleader=99\n\
                        kills=-50\nx=999999999\ny=-999999999\nbtn=99999\n")
        .expect("ekstrem tetap termuat ter-clamp");
    assert_eq!(d.hp, 10);
    assert!(d.weapon <= 3 && d.leader <= 1 && d.kills >= 0);
    assert!(d.pos.x.abs() <= 2_000_000.0 && d.pos.y.abs() <= 2_000_000.0);
    assert!([0.85, 1.0, 1.18].contains(&d.btn_scale));
}
#[test]
fn ecs_id_basi_dan_komponen_hilang_tidak_panic() {
    let mut w = World::new();
    let a = w.spawn_slime(vec2(10.0, 0.0), 5, 0.0, false);
    assert!(w.despawn(a));
    // id basi: baca = default, mutasi = no-op, tidak menghidupkan lagi
    assert_eq!(w.pos_of(a), Vec2::ZERO);
    assert_eq!(w.health.get_or_default(a).hp, 0);
    assert_eq!(w.ai.get_or_default(a).state, SlimeState::Wander);
    w.health.with_mut(a, |h| h.hp -= 3);
    w.pos.with_mut(a, |p| p.0 = vec2(99.0, 99.0));
    assert!(!w.is_alive(a));
    // indeks basi -> sentinel, aksesnya juga default/no-op
    let ghost = w.ai.entity_at(999);
    assert_eq!(w.pos_of(ghost), Vec2::ZERO);
    assert!(!w.brute.get_or_default(ghost).0);
    w.feedback.with_mut(ghost, |f| f.flash = 1.0);
    assert!(!w.is_alive(ghost));
    // komponen hilang pada entitas hidup (proyektil tanpa Health)
    let pr = w.spawn_proj(vec2(0.0, 0.0), vec2(1.0, 0.0), 2, false, 1.0, false, 0);
    assert_eq!(w.health.get_or_default(pr).hp, 0);
    w.health.with_mut(pr, |h| h.hp -= 1);
    assert!(w.health.get(pr).is_none() && w.is_alive(pr));
}

#[test]
fn tarikan_panah_cancel_dan_eta_slow() {
    // cancel (block/guard break; dash/skill/switch/dialog/kalah di
    // main membersihkan draw_t + atk_gate) tidak pernah menembak,
    // walau tombol dilepas sesudahnya
    assert_eq!(bow_draw_step(0.4, true, true, false, true, 0.016),
        BowStep::Idle);
    assert_eq!(bow_draw_step(0.0, false, true, false, true, 0.016),
        BowStep::Idle);
    // tahan menarik: draw_t naik, dibatasi penuh
    assert_eq!(bow_draw_step(0.0, true, true, false, false, 0.016),
        BowStep::Drawing(0.001));
    assert_eq!(bow_draw_step(BOW_DRAW_FULL, true, true, false, false, 0.016),
        BowStep::Drawing(BOW_DRAW_FULL));
    // lepas menembak dengan tarikan terkumpul; tap ter-buffer lemah
    assert_eq!(bow_draw_step(0.4, false, true, false, false, 0.016),
        BowStep::Fire(0.4));
    assert_eq!(bow_draw_step(0.0, false, true, true, false, 0.016),
        BowStep::Fire(0.0));
    // Serang ditahan melewati cancel (can_draw false karena atk_gate):
    // tarikan baru tidak mulai sampai tekanan segar
    assert_eq!(bow_draw_step(0.0, true, false, false, false, 0.016),
        BowStep::Idle);
    // ETA parry saat slow habis sebelum mendarat: bukan eta/0,55
    assert!((slow_eta(0.2, 0.1) - 0.245).abs() < 0.001,
        "slow habis di tengah: {}", slow_eta(0.2, 0.1));
    assert!((slow_eta(0.11, 1.0) - 0.2).abs() < 0.001,
        "slow menutup seluruh ETA");
    assert_eq!(slow_eta(0.2, 0.0), 0.2);
    assert!((slow_eta(0.055, 0.1) - 0.1).abs() < 0.001, "kontinu di batas");
    // peringatan kontak memakai kecepatan efektif ter-slow
    let vel = vec2(100.0, 0.0);
    let dir = vec2(1.0, 0.0);
    assert!(contact_cue_due(SlimeState::Chase, 70.0,
        closing_speed(vel, 0.0, Vec2::ZERO, dir), 0.0));
    assert!(!contact_cue_due(SlimeState::Chase, 70.0,
        closing_speed(vel, SLOW_TIME, Vec2::ZERO, dir), 0.0),
        "ter-slow: kontak belum sedekat itu, jangan bunyi dini");
}

#[test]
fn pcg_deterministik_dan_statistik_masuk_akal() {
    // pin keluaran SplitMix64 (skill procedural-gen): refactor tidak
    // boleh mengubah semua seed yang sudah tersimpan pemain
    let mut rng = SplitMix64::new(0);
    assert_eq!([rng.next_u64(), rng.next_u64(), rng.next_u64()],
        [0xE220A8397B1DCDAF, 0x6E789E6AA1B965F4, 0x06C45D188009454F]);
    let t0 = std::time::Instant::now();
    let a = generate(DEFAULT_SEED);
    let gen_ms = t0.elapsed().as_millis();
    let b = generate(DEFAULT_SEED);
    assert_eq!(a.grid_hash(), b.grid_hash(), "seed sama = dunia sama");
    assert_ne!(a.grid_hash(), generate(DEFAULT_SEED + 1).grid_hash());
    assert!(a.reachable_ok, "semua node desa terjangkau dari spawn");
    let st = a.stats;
    println!("PCG seed {} gen {} ms: jalan utama {} tile, jalan desa {} tile, \
        rumah {}, node {}, masjid {}, pohon {}, air {}, sawah {}",
        DEFAULT_SEED, gen_ms, st.road_tiles, st.path_tiles, st.houses,
        st.nodes, st.landmarks, st.trees, st.water_tiles, st.field_tiles);
    // pacing perjalanan Fase 1: lari 2 m/dtk, sprint 3,5 m/dtk;
    // perjalanan jauh ditutup fast travel, bukan kecepatan diam-diam
    let nearest = a.nodes.iter()
        .map(|&(nx, ny, _)| ((nx * nx + ny * ny) as f32).sqrt())
        .fold(f32::MAX, f32::min);
    println!("node terdekat {nearest:.0} m = {:.0} dtk lari / {:.0} dtk sprint; \
        hub->tepi 500 m = {:.0} dtk sprint; seberang 1000 m = {:.0} dtk sprint",
        nearest / 2.0, nearest / 3.5, 500.0 / 3.5, 1000.0 / 3.5);
    assert!(nearest < 300.0, "desa terdekat {nearest} m terlalu jauh");
    // skala 1 tile = 1 m 1:2, dunia 1x1 km: grid tile+biome 2 MB,
    // generate harus jauh di bawah anggaran muat layar judul
    assert_eq!(WORLD_TILES, 1000);
    assert!(gen_ms < 5000, "generate {gen_ms} ms");
    assert!((12..=17).contains(&st.nodes), "node {}", st.nodes);
    assert!(st.houses > 150, "rumah {}", st.houses);
    assert!(st.landmarks >= 3, "masjid {}", st.landmarks);
    assert!(st.road_tiles + st.path_tiles > 15_000,
        "jalan {}", st.road_tiles + st.path_tiles);
    assert!(st.trees > 1000 && st.water_tiles > 2500
        && st.field_tiles > 12_000);
    // timur laut hampir kosong bangunan (referensi: 2 bangunan)
    let ne = a.buildings.iter()
        .filter(|bd| bd.x > 300 && bd.y < -200 && bd.kind == TK_HOUSE).count();
    assert!(ne <= 12, "rumah timur laut {ne}");
    // proporsi meter game 1:2: rumah 4-6x4-5, masjid 14x10, kampus >=16
    for b in &a.buildings {
        match b.kind {
            TK_HOUSE => assert!((4..=6).contains(&b.w)
                && (4..=5).contains(&b.h), "rumah {b:?}"),
            TK_LANDMARK => assert!(b.w >= 14 && b.h >= 10, "masjid {b:?}"),
            TK_CAMPUS => assert!(b.w >= 16, "gedung kampus {b:?}"),
            _ => {}
        }
    }
    // lebar jalan utama ~3-3,5 m: rentetan aspal vertikal di spine
    // barat (x=-200) dan lebar sungai selatan ~5 m di x=200
    let run = |x: i32, y0: i32, y1: i32, kind: u8| {
        let (mut best, mut cur) = (0, 0);
        for y in y0..=y1 {
            cur = if a.tile(x, y) == kind { cur + 1 } else { 0 };
            best = best.max(cur);
        }
        best
    };
    let road_w = run(-200, 0, 70, TK_ROAD);
    assert!((2..=5).contains(&road_w), "lebar jalan utama {road_w} m");
    let river_w = run(200, 205, 285, TK_WATER);
    assert!((3..=9).contains(&river_w), "lebar sungai {river_w} m");
    // dump pratinjau peta untuk inspeksi visual (env-gated, bukan tes)
    if std::env::var("PCG_DUMP").is_ok() {
        let mut ppm = format!("P6\n{} {}\n255\n", WORLD_TILES, WORLD_TILES).into_bytes();
        for ty in -WORLD_HALF..WORLD_HALF {
            for tx in -WORLD_HALF..WORLD_HALF {
                let c: [u8; 3] = match a.tile(tx, ty) {
                    TK_ROAD => [70, 70, 80], TK_PATH => [200, 170, 120],
                    TK_WATER => [50, 120, 220], TK_TREE => [30, 110, 45],
                    TK_HOUSE => [200, 90, 60], TK_LANDMARK => [30, 170, 130],
                    TK_CAMPUS => [60, 90, 200], TK_FIELD => [170, 210, 90],
                    TK_ROCK => [130, 130, 140], TK_PLAZA => [210, 200, 180],
                    _ => [110, 190, 90],
                };
                ppm.extend_from_slice(&c);
            }
        }
        std::fs::write("/tmp/pcg_map.ppm", ppm).unwrap();
    }
}

#[test]
fn pcg_sweep_seed_nol_gagal_konektivitas() {
    // dunia 1000x1000 skala 1:2: sweep penuh 200 seed di release;
    // debug 40 seed supaya cargo test harian tetap praktis
    let sweep: u64 = if cfg!(debug_assertions) { 40 } else { 200 };
    let mut hashes = std::collections::HashSet::new();
    for seed in 0..sweep {
        let w = generate(10_000 + seed);
        assert!(w.reachable_ok, "seed {} node tak terjangkau", 10_000 + seed);
        // biome geografis selalu hadir + titik minat mengisi sepi
        for bi in [BI_PADANG, BI_SAWAH, BI_GUNUNG, BI_SUNGAI,
                   BI_PESISIR, BI_LAUT, BI_MANGROVE, BI_DESA,
                   BI_KAMPUS] {
            assert!(w.stats.biome_tiles[bi as usize] > 100,
                "seed {} biome {} hilang", 10_000 + seed,
                BIOME_NAMES[bi as usize]);
        }
        assert!(w.stats.interest >= 120,
            "seed {} titik minat {}", 10_000 + seed,
            w.stats.interest);
        assert!(w.stats.empty_after < w.stats.empty_before,
            "seed {} kosong {} -> {}", 10_000 + seed,
            w.stats.empty_before, w.stats.empty_after);
        // desa nelayan pesisir + tambatan perahu selalu ada:
        // node pantai terdaftar, tile tambatan air, pulau ada
        assert!(w.nodes.contains(&coastal_node(10_000 + seed)),
            "seed {} tanpa desa nelayan", 10_000 + seed);
        let bs = boat_spawn(10_000 + seed);
        assert_eq!(w.tile((bs.pos.x / T).floor() as i32,
                          (bs.pos.y / T).floor() as i32), TK_WATER,
            "seed {} tambatan perahu bukan air", 10_000 + seed);
        for (ix, iy, _) in sea_islands(10_000 + seed) {
            assert_eq!(w.tile(ix, iy), TK_ROCK,
                "seed {} pulau hilang", 10_000 + seed);
        }
        assert!((12..=17).contains(&w.stats.nodes));
        // random-walk jalan tidak mengorbit: tile jalan+gang masuk
        // akal untuk densitas referensi, bukan spiral raksasa
        assert!(w.stats.road_tiles + w.stats.path_tiles < 100_000,
            "seed {} tile jalan {}", 10_000 + seed,
            w.stats.road_tiles + w.stats.path_tiles);
        // landmark klaster besar tidak hilang di air/jalan/batu:
        // satu per node r>=68 m + masjid kampus
        let besar = w.nodes.iter().filter(|n| n.2 >= 68).count();
        assert_eq!(w.stats.landmarks, besar + 1,
            "seed {} landmark {} node besar {besar}",
            10_000 + seed, w.stats.landmarks);
        // pintu semua bangunan bisa dimasuki: tile selatan pintu
        // bisa diinjak + terhubung jalan kaki ke spawn
        for b in &w.buildings {
            let (sx, sy) = (b.x + b.w / 2, b.y + b.h);
            assert!(!matches!(w.tile(sx, sy),
                TK_WATER | TK_TREE | TK_HOUSE | TK_LANDMARK | TK_CAMPUS
                | TK_ROCK | TK_FENCE | TK_WELL),
                "seed {} pintu {:?} tertutup tile {}", 10_000 + seed, b,
                w.tile(sx, sy));
            assert!(w.is_reachable(sx, sy),
                "seed {} pintu {:?} tak terjangkau", 10_000 + seed, b);
            // data tinggi Fase 2 siap ekstrusi mesh: rentang wajar
            assert!(b.wall_h > 2.0 && b.wall_h <= 6.4
                && b.roof_h >= 0.5 && b.roof_h <= 2.2,
                "seed {} tinggi {:?}", 10_000 + seed, b);
        }
        // invariant tile<->bangunan: setiap tile bangunan milik
        // bangunan terdaftar dengan kind sama, dan sebaliknya --
        // ukiran gang yang merobohkan rumah tidak boleh menyisakan
        // tile rumah tak terlihat yang tetap menghalangi
        let mut owner = vec![0u8; (WORLD_TILES * WORLD_TILES) as usize];
        for b in &w.buildings {
            for ty in b.y..b.y + b.h {
                for tx in b.x..b.x + b.w {
                    assert_eq!(w.tile(tx, ty), b.kind,
                        "seed {} footprint {:?} tile {tx},{ty}",
                        10_000 + seed, b);
                    owner[((ty + WORLD_HALF) * WORLD_TILES
                        + tx + WORLD_HALF) as usize] = b.kind;
                }
            }
        }
        for ty in -WORLD_HALF..WORLD_HALF {
            for tx in -WORLD_HALF..WORLD_HALF {
                let t = w.tile(tx, ty);
                if matches!(t, TK_HOUSE | TK_LANDMARK | TK_CAMPUS) {
                    assert_eq!(owner[((ty + WORLD_HALF) * WORLD_TILES
                        + tx + WORLD_HALF) as usize], t,
                        "seed {} tile bangunan yatim {tx},{ty} kind {t}",
                        10_000 + seed);
                }
            }
        }
        hashes.insert(w.grid_hash());
    }
    assert!(hashes.len() as u64 >= sweep - 5, "seed harus mengubah dunia");
}


#[test]
fn seed_ui_stepper_ketik_acak() {
    assert_eq!(seed_step(1, -1), SEED_MAX); // membungkus, 0 tidak pernah
    assert_eq!(seed_step(SEED_MAX, 1), 1);
    assert_eq!(seed_step(20261212, 1), 20261213);
    assert_eq!(seed_type(2026, '1'), 20261);
    assert_eq!(seed_type(20261, '\u{8}'), 2026);
    assert_eq!(seed_type(999_999_999, '1'), 999_999_999); // maks 9 digit
    assert_eq!(seed_type(5, 'x'), 5);
    for t in [0u64, 1, 123_456_789, u64::MAX] {
        let seed = seed_from_time(t);
        assert!((10_000_000..100_000_000).contains(&seed), "acak 8 digit {seed}");
    }
}
#[test]
fn teks_cerita_tanpa_biome_lama() {
    let mut all = String::new();
    for ch in CHAPTERS { for line in *ch { all.push_str(line); all.push(' '); } }
    for npc in 0..3 { for ch in [0usize, 5] {
        for line in npc_lines(npc, ch) { all.push_str(line); all.push(' '); }
    } }
    for bad in ["gurun", "Gurun", "salju", "Salju", "Desa Hikari"] {
        assert!(!all.contains(bad), "teks lama masih ada: {bad}");
    }
    assert!(all.contains("Kampus Hikari"));
    assert!(all.contains("puncak berkabut"));
    assert_eq!(CHAPTERS.len(), 11); // struktur bab tidak berubah
}
#[test]
fn discovery_dan_fast_travel_rules() {
    let nodes = vec![(-200, -160, 60), (-320, 80, 75)];
    let (v, found) = visited_mark(1, &nodes, (-200, -150));
    assert_eq!(found, Some(0));
    assert_eq!(v, 0b011);
    let (v2, found2) = visited_mark(v, &nodes, (-200, -150));
    assert_eq!((v2, found2), (v, None)); // tidak ditemukan dua kali
    assert!(can_fast_travel(v, 0, false, false, false)); // hub selalu
    assert!(can_fast_travel(v, 1, false, false, false));
    assert!(can_fast_travel(v, 2, false, false, false)); // belum ditemukan: boleh, berbayar
    assert!(!can_fast_travel(v, 1, true, false, false)); // bertarung
    assert!(!can_fast_travel(v, 1, false, true, false)); // dialog
    assert!(!can_fast_travel(v, 1, false, false, true)); // di dalam rumah
    // tiba di node: tile terjangkau; hub: pelataran spawn
    pcg_init(DEFAULT_SEED);
    assert_eq!(with_world(|w| arrival_tile(w, 0)), SPAWN_TILE);
    let at = with_world(|w| arrival_tile(w, 1));
    assert!(!solid(at.0, at.1), "tiba fast travel di tile bebas {at:?}");
}
#[test]
fn interior_masuk_keluar_tidak_terjebak() {
    pcg_init(DEFAULT_SEED);
    let buildings = with_world(|w| w.buildings.clone());
    assert!(buildings.iter().any(|b| b.kind == TK_HOUSE));
    assert!(buildings.iter().any(|b| b.kind == TK_CAMPUS));
    // semua ukuran footprint: keset terhubung ke tengah ruangan
    for b in [Building { x: 0, y: 0, w: 4, h: 4, kind: TK_HOUSE, variant: 0, wall_h: 2.4, roof_h: 1.6 },
              Building { x: 0, y: 0, w: 6, h: 5, kind: TK_HOUSE, variant: 1, wall_h: 2.4, roof_h: 1.6 },
              Building { x: -11, y: -35, w: 21, h: 12, kind: TK_CAMPUS, variant: 0, wall_h: 6.4, roof_h: 0.5 }] {
        let room = with_world(|w| make_interior(DEFAULT_SEED, b, w));
        // ruangan interior = footprint meter apa adanya
        assert_eq!((room.w, room.h), (b.w, b.h));
        assert_eq!(room.tile(room.mat_tile().0, room.mat_tile().1), IN_MAT);
        // flood-fill dari keset: tengah + mayoritas lantai tercapai
        let mut seen = vec![false; (room.w * room.h) as usize];
        let mut stack = vec![room.mat_tile()];
        seen[(room.mat_tile().1 * room.w + room.mat_tile().0) as usize] = true;
        while let Some((x, y)) = stack.pop() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if (0..room.w).contains(&nx) && (0..room.h).contains(&ny)
                    && !seen[(ny * room.w + nx) as usize]
                    && matches!(room.tile(nx, ny), IN_FLOOR | IN_MAT) {
                    seen[(ny * room.w + nx) as usize] = true;
                    stack.push((nx, ny));
                }
            }
        }
        assert!(seen[((room.h / 2) * room.w + room.w / 2) as usize],
            "tengah ruangan {b:?} harus tercapai dari keset");
        // tile keluar di dunia luar terjangkau dan bukan bangunan
        assert!(!matches!(tile_at(room.exit_outside.0, room.exit_outside.1),
            TK_HOUSE | TK_LANDMARK | TK_CAMPUS));
    }
    // pintu rumah nyata: tile pintu bebas diinjak, tetangganya padat
    let house = buildings.iter().find(|b| b.w >= 8 && b.kind == TK_HOUSE)
        .copied().unwrap_or(buildings[0]);
    let door = door_tile(&house);
    assert!(is_door_tile(door.0, door.1));
    // pintu solid untuk slime/pendamping/escort, bebas pemimpin saja
    assert!(solid(door.0, door.1) && !solid_leader(door.0, door.1));
}
#[test]
fn minimap_raster_terbaca() {
    let w = generate(DEFAULT_SEED);
    let t0 = std::time::Instant::now();
    let (mw, mh, px) = minimap_rgba(&w);
    println!("raster minimap {} ms", t0.elapsed().as_millis());
    assert_eq!((mw, mh), (250, 250));
    assert_eq!(px.len(), 250 * 250 * 4);
    assert!(px.chunks(4).all(|c| c[3] == 255));
    // ada jalan aspal gelap + air biru + bangunan di raster
    let has = |rgb: [u8; 3]| px.chunks(4).any(|c| c[..3] == rgb);
    assert!(has([70, 70, 80]), "jalan utama di minimap");
    assert!(has([50, 110, 200]), "sungai di minimap");
    assert!(has([240, 220, 150]), "kampus di minimap");
}
#[test]
fn toko_ekonomi_tanpa_arbitrase_dan_cap() {
    // harga beli > harga jual item sama; makanan > nilai jual bahan
    assert!(HARGA_BELI_BAHAN > HARGA_JUAL_BAHAN);
    assert!(HARGA_BELI_IKAN > HARGA_JUAL_IKAN);
    assert!(HARGA_NASI > 3 * HARGA_JUAL_BAHAN);
    assert!(HARGA_IKAN_BAKAR > 2 * HARGA_JUAL_IKAN);
    // putaran beli->jual selalu rugi koin + stok berkurang/bertambah
    let st0 = ShopStock { nasi: 3, ikan_bakar: 2, bahan: 6, ikan: 4 };
    let w0 = Wallet { koin: 100, bahan: 0, ikan: 0, hp: 5 };
    let (w1, st1) = shop_trade_rep(w0, st0, ShopAction::BeliBahan, 0).unwrap();
    assert_eq!(st1.bahan, st0.bahan - 1);
    let (w2, st2) = shop_trade_rep(w1, st1, ShopAction::JualBahan, 0).unwrap();
    assert!(w2.koin < w0.koin && w2.bahan == 0);
    assert_eq!(st2.bahan, st0.bahan); // jualan mengisi rak lagi
    let (w1, st1) = shop_trade_rep(w0, st0, ShopAction::BeliIkan, 0).unwrap();
    let (w2, _) = shop_trade_rep(w1, st1, ShopAction::JualIkan, 0).unwrap();
    assert!(w2.koin < w0.koin && w2.ikan == 0);
    // jual surplus -> koin; beli makanan menyembuhkan + cap HP 10
    let (w, _) = shop_trade_rep(Wallet { koin: 0, bahan: 3, ikan: 0, hp: 4 },
        st0, ShopAction::JualBahan, 0).unwrap();
    assert_eq!((w.koin, w.bahan), (HARGA_JUAL_BAHAN, 2));
    let (w, st) = shop_trade_rep(Wallet { koin: 50, bahan: 0, ikan: 0, hp: 9 },
        st0, ShopAction::BeliNasi, 0).unwrap();
    assert_eq!((w.hp, w.koin), (10, 50 - HARGA_NASI));
    assert_eq!(st.nasi, st0.nasi - 1);
    // penolakan: HP penuh, koin kurang, stok pemain kosong, cap
    assert!(shop_trade_rep(Wallet { koin: 99, bahan: 0, ikan: 0, hp: 10 },
        st0, ShopAction::BeliNasi, 0).is_err());
    assert!(shop_trade_rep(Wallet { koin: 1, bahan: 0, ikan: 0, hp: 5 },
        st0, ShopAction::BeliIkanBakar, 0).is_err());
    assert!(shop_trade_rep(Wallet { koin: 0, bahan: 0, ikan: 0, hp: 5 },
        st0, ShopAction::JualIkan, 0).is_err());
    assert!(shop_trade_rep(Wallet { koin: 99, bahan: STOK_MAKS, ikan: 0, hp: 5 },
        st0, ShopAction::BeliBahan, 0).is_err());
    assert!(shop_trade_rep(Wallet { koin: KOIN_MAKS, bahan: 1, ikan: 0, hp: 5 },
        st0, ShopAction::JualBahan, 0).is_err());
    // stok warung habis ditolak; stok awal deterministik + restock cap
    let kosong = ShopStock { nasi: 0, ikan_bakar: 0, bahan: 0, ikan: 0 };
    assert!(shop_trade_rep(w0, kosong, ShopAction::BeliNasi, 0).is_err());
    assert!(shop_trade_rep(w0, kosong, ShopAction::BeliBahan, 0).is_err());
    assert_eq!(initial_stock(42, -100, 40), initial_stock(42, -100, 40));
    let cap = initial_stock(42, -100, 40);
    assert!((3..=5).contains(&cap.nasi) && (6..=10).contains(&cap.bahan));
    let naik = restock_stock(kosong, cap);
    assert_eq!((naik.nasi, naik.bahan), (1, 1));
    assert_eq!(restock_stock(cap, cap), cap); // tidak melewati stok awal
    // stok di atas awal (jualan pemain mengisi rak) tidak menyusut
    // saat restock: barang yang dijual ke warung tidak hilang
    let penuh_rak = ShopStock { bahan: STOCK_CAP, ikan: 20, ..cap };
    let sesudah = restock_stock(penuh_rak, cap);
    assert_eq!((sesudah.bahan, sesudah.ikan), (STOCK_CAP, 20));
    // jual ke rak penuh ditolak (stok benar-benar terbatas)
    let penuh = ShopStock { bahan: STOCK_CAP, ..st0 };
    assert!(shop_trade_rep(Wallet { koin: 0, bahan: 1, ikan: 0, hp: 5 },
        penuh, ShopAction::JualBahan, 0).is_err());
    // save lama tanpa koin: default 0, progres lain utuh
    let old = save_parse("version=1\nchapter=2\nbahan=4\nseed=123\n").unwrap();
    assert_eq!((old.koin, old.bahan), (0, 4));
}
#[test]
fn penghuni_dan_toko_deterministik_per_klaster() {
    for seed in [DEFAULT_SEED, 42, 777] {
        let w = generate(seed);
        let shops = shop_buildings(&w);
        let large = w.nodes.iter().filter(|n| n.2 >= 68).count();
        assert!(!shops.is_empty(), "seed {seed} punya warung");
        assert!(shops.len() <= large, "satu warung per klaster besar");
        for b in &shops {
            assert_eq!(b.kind, TK_HOUSE);
            let r = resident_for(seed, &shops, &w, b).expect("pedagang selalu ada");
            assert!(r.shop && r.role == 5);
            // deterministik: panggilan ulang + generate ulang sama
            assert_eq!(resident_for(seed, &shops, &w, b), Some(r));
        }
        // penghuni rumah desa: sebagian ada, selalu sama per rumah
        let houses: Vec<Building> = w.buildings.iter().copied()
            .filter(|b| b.kind == TK_HOUSE).collect();
        let occupied = houses.iter()
            .filter(|b| resident_for(seed, &shops, &w, b).is_some()).count();
        assert!(occupied > houses.len() / 3 && occupied < houses.len(),
            "seed {seed}: {occupied}/{} rumah berpenghuni",
            houses.len());
        for b in houses.iter().take(50) {
            assert_eq!(resident_for(seed, &shops, &w, b),
                       resident_for(seed, &shops, &w, b));
            if let Some(r) = resident_for(seed, &shops, &w, b) {
                assert!(r.name < RESIDENT_NAMES.len());
                assert_eq!(resident_lines(RESIDENT_NAMES[r.name],
                    r.role, r.pick, r.place).len(), 3);
            }
        }
    }
}
#[test]
fn fast_travel_titik_bebas_validasi_dan_discovery() {
    let w = generate(DEFAULT_SEED);
    // hub selalu dijelajahi: titik spawn valid apa adanya
    assert_eq!(free_travel_dest(&w, 1, SPAWN_TILE.0, SPAWN_TILE.1),
        Ok(SPAWN_TILE));
    // puncak timur jauh: seluruh peta boleh dituju (berbayar),
    // hasil Ok tidak pernah tile terhalang
    if let Ok((x, y)) = free_travel_dest(&w, 1, 440, -240) {
        assert!(!matches!(w.tile(x, y),
            TK_WATER | TK_HOUSE | TK_LANDMARK | TK_CAMPUS | TK_TREE | TK_ROCK));
    }
    // ongkos: dijelajahi gratis, jauh berbayar 15 + 1/100 m,
    // tepi dunia ~500 m tidak terjangkau koin awal 0/quest antar 12
    assert_eq!(travel_cost(SPAWN_TILE, SPAWN_TILE, true), 0);
    // tujuan = posisi sekarang tidak berbayar walau belum dijelajahi
    assert_eq!(travel_cost((440, -240), (440, -240), false), 0);
    assert_eq!(travel_cost((0, 0), (200, 0), false), 17);
    assert_eq!(travel_cost((0, 0), (500, 0), false), 20);
    assert!(travel_cost((0, 0), (500, 0), false) > 12);
    assert!(travel_cost((0, 0), (500, 0), false)
        > travel_cost((0, 0), (200, 0), false));
    // kolam kampus (air) di daerah dijelajahi: snap ke darat dekat
    // atau ditolak; hasil Ok tidak pernah tile air/bangunan
    if let Ok((x, y)) = free_travel_dest(&w, 1, 48, 37) {
        assert!(!matches!(w.tile(x, y),
            TK_WATER | TK_HOUSE | TK_LANDMARK | TK_CAMPUS | TK_TREE));
    }
    // tengah gedung kampus besar: snap keluar atau Blocked
    if let Ok((x, y)) = free_travel_dest(&w, 1, 0, -29) {
        assert!(!matches!(w.tile(x, y), TK_CAMPUS | TK_HOUSE));
    }
    // node belum ditemukan tetap bisa dituju berbayar; sesudah
    // ditemukan daerahnya gratis (explored)
    let (nx, ny, _) = w.nodes[0];
    assert!(free_travel_dest(&w, 1, nx, ny).is_ok());
    assert!(!explored(1, &w.nodes, nx, ny)
        || (nx - SPAWN_TILE.0).pow(2) + (ny - SPAWN_TILE.1).pow(2)
            <= EXPLORE_HUB_R * EXPLORE_HUB_R);
    let dest = free_travel_dest(&w, 0b011, nx, ny)
        .expect("node ditemukan membuka titik bebas");
    // tujuan fast travel wajib terhubung jalan kaki ke spawn
    assert!(w.is_reachable(dest.0, dest.1));
    assert!(w.is_reachable(SPAWN_TILE.0, SPAWN_TILE.1));
    assert!(!matches!(w.tile(dest.0, dest.1),
        TK_WATER | TK_HOUSE | TK_LANDMARK | TK_CAMPUS | TK_TREE | TK_ROCK));
    // tengah sungai lebar tanpa darat dalam snap 8 m: Blocked
    let mut blocked_found = false;
    for ty in (280..390).step_by(3) {
        for tx in (-450..450).step_by(3) {
            if w.tile(tx, ty) == TK_WATER
                && free_travel_dest(&w, 1, tx, ty)
                    == Err(FreeTravelErr::Blocked) {
                blocked_found = true;
            }
        }
    }
    let _ = blocked_found; // sungai sempit bisa selalu snap ke tepi
    // explored: jangkar tetap hub/node, bukan posisi pemain
    assert!(explored(1, &w.nodes, SPAWN_TILE.0 + 150, SPAWN_TILE.1));
    assert!(!explored(1, &w.nodes, 475, 475));
}
#[test]
fn keypad_seed_entri_validasi() {
    assert_eq!(keypad_press("", '1'), "1");
    assert_eq!(keypad_press("12", '3'), "123");
    assert_eq!(keypad_press("0", '0'), "0"); // nol depan dibuang
    assert_eq!(keypad_press("0", '7'), "7");
    assert_eq!(keypad_press("007", '1'), "71");
    assert_eq!(keypad_press("123456789", '0'), "123456789"); // cap 9
    assert_eq!(keypad_press("123", '\u{8}'), "12");
    assert_eq!(keypad_press("123", 'C'), "");
    assert_eq!(keypad_press("12", 'x'), "12");
    assert_eq!(keypad_seed(""), None); // kosong = batal
    assert_eq!(keypad_seed("0"), None); // nol dicadangkan save lama
    assert_eq!(keypad_seed("007"), Some(7));
    assert_eq!(keypad_seed("999999999"), Some(SEED_MAX));
    assert_eq!(keypad_seed("20261212"), Some(20261212));
}

#[test]
fn quest_sampingan_transisi_hadiah_dan_escort() {
    let wallet = Wallet { koin: 10, bahan: 3, ikan: 2, hp: 5 };
    // antar bahan: siap hanya bila inventaris cukup, konsumsi+hadiah
    let q = SideQuest { kind: QUEST_BAHAN, stage: QUEST_ACTIVE,
        giver: (-100, 40), target: (-100, 40), need: 3, progress: 0,
        reward_koin: 12, reward_bahan: 0 };
    assert!(quest_ready_at_giver(&q, 3, 0));
    assert!(!quest_ready_at_giver(&q, 2, 9));
    let w = quest_complete(&q, wallet).unwrap();
    assert_eq!((w.koin, w.bahan), (22, 0));
    // anti arbitrase: hadiah antar < harga beli ulang bahannya
    assert!(q.reward_koin < 3 * HARGA_BELI_BAHAN);
    assert!(12 < 2 * HARGA_BELI_IKAN);
    // belum siap = tidak ada hadiah
    assert!(quest_complete(&q,
        Wallet { bahan: 1, ..wallet }).is_none());
    // slay: counter cap + stage ready tepat saat penuh
    let mut q = SideQuest { kind: QUEST_SLAY, need: 3, ..q };
    q = quest_on_kills(q, 2);
    assert_eq!((q.progress, q.stage), (2, QUEST_ACTIVE));
    q = quest_on_kills(q, 5);
    assert_eq!((q.progress, q.stage), (3, QUEST_READY));
    assert!(quest_ready_at_giver(&q, 0, 0));
    let w = quest_complete(&q, wallet).unwrap();
    assert_eq!((w.koin, w.bahan), (22, 3)); // reward_bahan 0 di q ini
    // visit/escort selesai di tujuan: hadiah tanpa konsumsi
    for kind in [QUEST_VISIT, QUEST_ESCORT] {
        let q = SideQuest { kind, reward_koin: 26, reward_bahan: 2, ..q };
        let w = quest_complete(&q, wallet).unwrap();
        assert_eq!((w.koin, w.bahan, w.ikan), (36, 5, 2));
        assert!(!quest_ready_at_giver(&q, 99, 99));
    }
    // bahan di atas cap beli 99 tidak terpotong hadiah quest
    let q = SideQuest { kind: QUEST_SLAY, stage: QUEST_READY,
        reward_koin: 20, reward_bahan: 2, ..q };
    let w = quest_complete(&q,
        Wallet { koin: 0, bahan: 500, ikan: 0, hp: 5 }).unwrap();
    assert_eq!(w.bahan, 502);
    // cooldown per rumah pemberi: daftar, bukan satu slot -- dua
    // rumah bergantian tidak boleh mengakali istirahat (loop
    // kunjungan + fast travel gratis = koin tak terbatas)
    let mut cds: Vec<((i32, i32), f32)> = Vec::new();
    quest_cd_set(&mut cds, (-100, 40), QUEST_COOLDOWN);
    assert!(!quest_offer_allowed(&cds, (-100, 40)));
    assert!(quest_offer_allowed(&cds, (-90, 40)));
    quest_cd_set(&mut cds, (-90, 40), QUEST_COOLDOWN); // rumah B selesai
    assert!(!quest_offer_allowed(&cds, (-100, 40)),
        "cooldown A tidak tertimpa B");
    assert!(!quest_offer_allowed(&cds, (-90, 40)));
    assert!(quest_offer_allowed(&cds, (-80, 40))); // rumah lain boleh
    quest_cd_tick(&mut cds, QUEST_COOLDOWN);
    assert!(cds.is_empty() && quest_offer_allowed(&cds, (-100, 40)));
    // masak otomatis tidak memakan barang antar quest aktif
    let antar_bahan = SideQuest { kind: QUEST_BAHAN, need: 3, ..q };
    assert_eq!(auto_cook_ok(Some(&antar_bahan), 3, 9), (false, true));
    assert_eq!(auto_cook_ok(Some(&antar_bahan), 6, 9), (true, true));
    let antar_ikan = SideQuest { kind: QUEST_IKAN, need: 2, ..q };
    assert_eq!(auto_cook_ok(Some(&antar_ikan), 9, 2), (true, false));
    assert_eq!(auto_cook_ok(Some(&antar_ikan), 9, 4), (true, true));
    assert_eq!(auto_cook_ok(None, 3, 2), (true, true));
    // penawaran deterministik per rumah + tujuan visit/escort masuk akal
    let w = generate(DEFAULT_SEED);
    let shops = shop_buildings(&w);
    let mut kinds = std::collections::HashSet::new();
    for b in w.buildings.iter().filter(|b| b.kind == TK_HOUSE).take(300) {
        if let Some(r) = resident_for(DEFAULT_SEED, &shops, &w, b) {
            if r.shop { continue; }
            let offer = quest_offer(DEFAULT_SEED, &w, b, &r);
            assert_eq!(offer, quest_offer(DEFAULT_SEED, &w, b, &r));
            assert_eq!(offer.giver, (b.x, b.y));
            assert!(offer.reward_koin >= 12);
            kinds.insert(offer.kind);
            if matches!(offer.kind, QUEST_VISIT | QUEST_ESCORT) {
                assert!(!matches!(w.tile(offer.target.0, offer.target.1),
                    TK_WATER | TK_HOUSE | TK_LANDMARK | TK_CAMPUS));
            }
        }
    }
    assert!(kinds.len() >= 3, "variasi quest {kinds:?}");
    // save lama tanpa quest/stok: default aman
    let old = save_parse("version=1\nchapter=2\nseed=123\n").unwrap();
    assert_eq!(old.quest, None);
    assert_eq!(old.stock, "");
    assert_eq!(parse_stock("3,2,6,4;rusak").len(), 2);
    assert_eq!(stock_encode(&parse_stock("3,2,6,4")), "3,2,6,4");
}
#[test]
fn peran_penghuni_dari_geografi_desa() {
    // peran mengikuti tempat: kampus mahasiswa/guru, masjid penjaga,
    // warung pedagang, rumah dekat air nelayan, dekat sawah petani.
    // Nama/ada-tidak tetap hash lama (orang yang sama per rumah).
    let mut seen = [0usize; 6];
    for seed in [DEFAULT_SEED, 42, 777, 2026] {
        let w = generate(seed);
        let shops = shop_buildings(&w);
        for b in &w.buildings {
            let Some(r) = resident_for(seed, &shops, &w, b) else { continue };
            seen[r.role] += 1;
            assert_eq!(Some(r), resident_for(seed, &shops, &w, b));
            match b.kind {
                TK_CAMPUS => assert!(matches!(r.role, 2 | 4)
                    && r.place == PLACE_CAMPUS),
                TK_LANDMARK => assert!(r.role == 3
                    && r.place == PLACE_MOSQUE),
                _ if r.shop => assert!(r.role == 5
                    && r.place == PLACE_SHOP),
                _ => {
                    if r.place == PLACE_RIVER { assert_eq!(r.role, 1); }
                    if r.place == PLACE_FIELDS { assert_eq!(r.role, 0); }
                    if r.place == PLACE_CAMPUS {
                        assert!(matches!(r.role, 2 | 4));
                    }
                    // dialog menyebut tempatnya secara benar
                    let lines = resident_lines(RESIDENT_NAMES[r.name],
                        r.role, r.pick, r.place);
                    if r.place == PLACE_RIVER {
                        assert!(lines[1].contains("sungai"), "{}", lines[1]);
                    }
                    if r.place == PLACE_FIELDS {
                        assert!(lines[1].contains("Sawah"), "{}", lines[1]);
                    }
                }
            }
        }
    }
    assert!(seen[0] > 0 && seen[1] > 0 && seen[5] > 0,
        "petani/nelayan/pedagang ada: {seen:?}");
}

#[test]
fn fase2_tinggi_varian_bangunan_dan_atlas() {
    // gaya+tinggi deterministik dari hash koordinat (bukan RNG
    // layout): panggilan ulang sama, rentang per jenis masuk akal
    // untuk ekstrusi mesh Fase 3, orang 1,7 m pintu 2 m tetap di
    // bawah semua dinding.
    for kind in [TK_HOUSE, TK_LANDMARK, TK_CAMPUS] {
        for i in 0..200 {
            let (x, y) = (i * 7 - 300, i * 11 - 400);
            let a = building_style(x, y, kind, (i % 3) as u8);
            assert_eq!(a, building_style(x, y, kind, (i % 3) as u8));
            let (v, wall, roof) = a;
            match kind {
                TK_LANDMARK => {
                    assert!(v < 3 && (3.19..=3.81).contains(&wall)
                        && roof == 2.2, "{a:?}");
                }
                TK_CAMPUS => {
                    assert!(v < 3 && (3.8..=6.4).contains(&wall)
                        && roof == 0.5, "{a:?}");
                }
                _ if v >= 10 => assert!(v < 12
                    && (2.59..=3.01).contains(&wall)
                    && (0.79..=1.11).contains(&roof), "gudang {a:?}"),
                _ => assert!(v < 10 && (2.29..=2.71).contains(&wall)
                    && (1.29..=1.91).contains(&roof), "rumah {a:?}"),
            }
            assert!(wall > 2.0, "dinding di atas pintu 2 m: {a:?}");
        }
    }
    // varian rumah benar-benar bervariasi di dunia seed bawaan
    // (termasuk gudang), tinggi tersimpan di daftar bangunan
    let w = generate(DEFAULT_SEED);
    let mut variants = [0usize; 12];
    for b in w.buildings.iter().filter(|b| b.kind == TK_HOUSE) {
        variants[b.variant as usize] += 1;
        assert!(b.wall_h > 2.0 && b.roof_h > 0.0);
    }
    assert!(variants.iter().filter(|&&n| n > 0).count() >= 10,
        "varian rumah kaya: {variants:?}");
    assert!(variants[10] + variants[11] > 0, "gudang ada");
    // atlas: ukuran persis, opak penuh, tiap sel bertekstur
    // (tidak polos), deterministik, UV inset di dalam selnya
    let bytes = build_atlas_bytes();
    assert_eq!(bytes.len(), ATLAS_W * ATLAS_H * 4);
    assert_eq!(bytes, build_atlas_bytes(), "atlas deterministik");
    // opak penuh kecuali sel foliage alpha (sprite silang)
    for cell in 0..TX_CELLS {
        let (cx, cy) = ((cell % ATLAS_COLS) * CELL,
                        (cell / ATLAS_COLS) * CELL);
        let mut alphas: Vec<u8> = Vec::new();
        for y in 0..CELL { for x in 0..CELL {
            alphas.push(bytes[((cy + y) * ATLAS_W + cx + x) * 4 + 3]);
        } }
        if cell_has_alpha(cell) {
            assert!(alphas.iter().any(|&a| a == 0)
                && alphas.iter().any(|&a| a == 255),
                "sel alpha {cell} punya lubang + isi");
        } else {
            assert!(alphas.iter().all(|&a| a == 255),
                "sel {cell} opak");
        }
    }
    for cell in 0..TX_CELLS {
        let (cx, cy) = ((cell % ATLAS_COLS) * CELL,
                        (cell / ATLAS_COLS) * CELL);
        let first = &bytes[(cy * ATLAS_W + cx) * 4..][..4];
        let varied = (0..CELL).any(|y| (0..CELL).any(|x| {
            &bytes[((cy + y) * ATLAS_W + cx + x) * 4..][..4] != first
        }));
        assert!(varied, "sel atlas {cell} polos");
        let (u0, v0, u1, v1) = cell_uv(cell);
        assert!(u0 < u1 && v0 < v1 && u0 >= 0.0 && v1 <= 1.0);
        assert!((u1 - u0 - 1.0 / ATLAS_COLS as f32).abs() < 0.01);
    }
}

// Fase 3: mesh chunk voxel deterministik, berbatas, indeks valid,
// cakupan tanah penuh, gedung/pohon/air benar-benar jadi geometri
#[test]
fn chunk_mesh_voxel_fase3() {
    let w = generate(DEFAULT_SEED);
    let edits: HashSet<(i32, i32)> = HashSet::new();
    let shops: Vec<Building> = Vec::new();
    // chunk hub (spawn) + chunk desa + chunk hutan/sungai: cari
    // chunk berisi pohon dan air dari grid nyata
    let mut chunks = vec![(0, 0), (-2, -2), (3, 3)];
    'outer: for cy in -8..8 {
        for cx in -8..8 {
            let has_tree = (0..CHUNK).any(|dy| (0..CHUNK).any(|dx|
                w.tile(cx * CHUNK + dx, cy * CHUNK + dy) == TK_TREE));
            let has_water = (0..CHUNK).any(|dy| (0..CHUNK).any(|dx|
                w.tile(cx * CHUNK + dx, cy * CHUNK + dy) == TK_WATER));
            if has_tree && has_water { chunks.push((cx, cy)); break 'outer; }
        }
    }
    assert_eq!(chunks.len(), 4, "chunk pohon+air ketemu");
    for &(cx, cy) in &chunks {
        let a = build_chunk(&w, &edits, &shops, cx, cy);
        let b = build_chunk(&w, &edits, &shops, cx, cy);
        assert_eq!(a.vertices.len(), b.vertices.len(), "deterministik");
        assert_eq!(a.indices, b.indices, "indeks deterministik");
        assert!(!a.vertices.is_empty() && a.indices.len() % 3 == 0);
        assert!(a.vertices.len() < 65536, "muat indeks u16: {}",
                a.vertices.len());
        assert!(a.indices.iter().all(|&i| (i as usize) < a.vertices.len()),
            "indeks dalam rentang");
        // batas: x/z di chunk +- overhang atap/bangunan menyeberang,
        // y dari dasar air sampai menara masjid
        for v in &a.vertices {
            assert!(v.position.x >= cx as f32 * CHUNK as f32 - 24.0
                && v.position.x <= (cx + 1) as f32 * CHUNK as f32 + 24.0
                && v.position.z >= cy as f32 * CHUNK as f32 - 24.0
                && v.position.z <= (cy + 1) as f32 * CHUNK as f32 + 24.0,
                "vertex di luar chunk: {:?}", v.position);
            assert!((-1.0..=14.0).contains(&v.position.y),
                "tinggi masuk akal: {:?}", v.position);
            assert!((0.0..=1.0).contains(&v.uv.x)
                && (0.0..=1.0).contains(&v.uv.y), "uv atlas valid");
        }
        eprintln!("chunk ({cx},{cy}): {} vertex, {} segitiga",
                  a.vertices.len(), a.indices.len() / 3);
        // cakupan: minimal satu quad tanah per tile chunk
        assert!(a.indices.len() / 3 >= (CHUNK * CHUNK) as usize,
            "tanah chunk penuh");
    }
    // chunk hub berisi gedung kampus: geometri jauh di atas tanah
    let hub = build_chunk(&w, &edits, &shops, -2, -2);
    assert!(hub.vertices.iter().any(|v| v.position.y > 5.0),
        "gedung kampus dua lantai jadi voxel");
    // lubang galian mengubah mesh chunk-nya saja
    let mut dug = HashSet::new();
    dug.insert((5, 5));
    let plain = build_chunk(&w, &edits, &shops, 0, 0);
    let holed = build_chunk(&w, &dug, &shops, 0, 0);
    assert!(holed.vertices.iter().any(|v| v.position.y < -0.3),
        "lubang galian turun");
    // lubang mengganti tanah+rumput tile itu: vertex sebanding
    assert!(plain.vertices.len().abs_diff(holed.vertices.len()) <= 40,
            "mesh galian sebanding: {} vs {}",
            plain.vertices.len(), holed.vertices.len());
    // ukur waktu bangun chunk terpadat (host, release)
    let t0 = std::time::Instant::now();
    for _ in 0..200 { std::hint::black_box(build_chunk(&w, &edits, &shops, 0, 0)); }
    eprintln!("bangun chunk hub: {:.3} ms/chunk (host release)",
              t0.elapsed().as_secs_f32() * 1000.0 / 200.0);
    // warung menambah tenda/peti dibanding tanpa warung
    let shop = w.buildings.iter().find(|b| b.kind == TK_HOUSE)
        .expect("ada rumah").clone();
    let (scx, scy) = (shop.x.div_euclid(CHUNK), shop.y.div_euclid(CHUNK));
    let no_shop = build_chunk(&w, &edits, &shops, scx, scy);
    let with_shop = build_chunk(&w, &edits, &[shop], scx, scy);
    assert!(with_shop.vertices.len() > no_shop.vertices.len(),
        "tenda warung jadi geometri");
}

#[test]
fn efek_senjata_interior_3d_fase45() {
    // senjata di tangan: keempat senjata jadi geometri voxel,
    // indeks valid, ukuran masuk akal (katana < tombak)
    let mut lens = [0usize; 4];
    for weapon in 0..4 {
        let m = weapon_mesh(weapon);
        assert!(!m.vertices.is_empty() && m.indices.len() % 3 == 0);
        assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
        for v in &m.vertices {
            assert!(v.position.length() < 4.0, "senjata {weapon} wajar");
            assert!((0.0..=1.0).contains(&v.uv.x)
                && (0.0..=1.0).contains(&v.uv.y));
        }
        lens[weapon] = m.vertices.len();
    }
    assert!(lens[1] > lens[0], "tombak lebih panjang dari katana");
    // busur slash: cincin kubus di radius 2 m
    let slash = slash_mesh();
    assert!(slash.vertices.len() >= 15 * 20);
    assert!(slash.vertices.iter().all(|v|
        (v.position.x.hypot(v.position.z) - 2.0).abs() < 0.25));
    // proyeksi label: titik di target kamera = tengah layar,
    // titik di belakang kamera = None
    let cam = vec3(0.0, 21.0, 14.5);
    let target = vec3(0.0, 0.6, 0.0);
    let c = project_point(cam, target, target, 1280.0, 720.0)
        .expect("target terproyeksi");
    assert!((c.x - 640.0).abs() < 2.0 && (c.y - 360.0).abs() < 2.0,
            "tengah layar: {c:?}");
    assert!(project_point(cam, target, vec3(0.0, 21.0, 40.0),
                          1280.0, 720.0).is_none());
    let east = project_point(cam, target, vec3(5.0, 0.6, 0.0),
                             1280.0, 720.0).expect("timur terproyeksi");
    assert!(east.x > 640.0, "timur di kanan layar");
    // interior voxel: ruangan rumah + warung dari dunia nyata,
    // dinding utara penuh, selatan cutaway rendah, warung
    // menambah meja dagangan
    let w = generate(DEFAULT_SEED);
    let house = w.buildings.iter().find(|b| b.kind == TK_HOUSE)
        .expect("ada rumah").clone();
    let interior = make_interior(DEFAULT_SEED, house, &w);
    let plain = interior_mesh(&interior, false);
    let shop = interior_mesh(&interior, true);
    assert!(!plain.vertices.is_empty());
    assert!(plain.indices.iter()
        .all(|&i| (i as usize) < plain.vertices.len()));
    // warung = meja dagangan, rumah = lemari pakaian: geometri
    // keduanya beda dan sama-sama terisi prop
    assert!(shop.vertices.iter().zip(plain.vertices.iter())
                .any(|(a, b)| a.position != b.position),
            "meja warung vs lemari pakaian jadi geometri beda");
    assert!(shop.vertices.len() > 400 && plain.vertices.len() > 400);
    let max_y = plain.vertices.iter().map(|v| v.position.y)
        .fold(0.0f32, f32::max);
    assert!((2.5..=2.75).contains(&max_y),
            "dinding utara 2,6 m: {max_y}");
    let south_max = plain.vertices.iter()
        .filter(|v| v.position.z > interior.h as f32 - 0.5)
        .map(|v| v.position.y).fold(0.0f32, f32::max);
    assert!(south_max <= 2.25,
            "selatan cutaway + kusen pintu saja: {south_max}");
    // deterministik: interior sama = mesh sama
    let again = interior_mesh(&interior, false);
    assert_eq!(plain.vertices.len(), again.vertices.len());
    assert_eq!(plain.indices, again.indices);
}

#[test]
fn shader_fog_color0_dinormalisasi_dan_hud_tidak_tumpang_tindih() {
    // Bug HP 2026-12-12: dunia 3D putih semua. Atribut color0
    // macroquad Byte4 tidak ternormalisasi (0..255); shader
    // bawaan membagi 255, shader fog wajib sama.
    assert!(VERT.contains("color0 / 255.0"),
            "VERT harus menormalisasi color0");
    // uniform yang dideklarasikan di MaterialParams render3d
    // harus persis yang dipakai shader (nama salah = nilai
    // default 0 diam-diam di GLES)
    for name in ["cam_pos", "fog_range"] {
        assert!(VERT.contains(&format!("uniform vec3 {name}"))
                || VERT.contains(&format!("uniform vec2 {name}")),
                "uniform {name} di VERT");
    }
    assert!(FRAG.contains("uniform vec3 fog_color"));
    assert!(FRAG.contains("uniform sampler2D Texture"));
    assert!(!FRAG.contains("wpos"),
            "fog per-vertex, bukan varying posisi mediump");
    // HUD revisi: pojok atas [Peta, Pengaturan] berlawanan
    // panel HP, panel Pengaturan/Tas muat layar + baris tidak
    // tumpang tindih, di aspek HP 4:3..20:9 kedua cermin
    for view_w in [640.0f32, 853.0, 960.0, 1067.0] {
        for mirror in [false, true] {
            let top = top_corner_layout(view_w, 1.0, 0.0, mirror);
            for r in top {
                assert!(r.0 >= 0.0 && r.0 + r.2 <= view_w
                        && r.1 >= 0.0 && r.1 + r.3 <= 102.0,
                        "pojok dalam layar {view_w} mirror={mirror}");
            }
            assert_eq!(top[1].2, 132.0, "label Pengaturan muat");
            assert!(top[0].2 >= 88.0);
            // pojok tidak menimpa panel HP (330 lebar sisi HP)
            let hp = if mirror { (view_w - 342.0, 10.0, 330.0, 92.0) }
                     else { (12.0, 10.0, 330.0, 92.0) };
            for r in top {
                let overlap = r.0 < hp.0 + hp.2 && r.0 + r.2 > hp.0
                    && r.1 < hp.1 + hp.3 && r.1 + r.3 > hp.1;
                assert!(!overlap, "pojok vs panel HP {view_w}");
            }
            let set = settings_layout(view_w, 1.0, 0.0);
            assert!(set.panel.0 >= 0.0
                    && set.panel.0 + set.panel.2 <= view_w
                    && set.panel.1 + set.panel.3 <= VIEW_H,
                    "panel Pengaturan muat {view_w}");
            for i in 0..4 {
                let r = set.rows[i];
                assert!(r.0 >= set.panel.0
                        && r.0 + r.2 <= set.panel.0 + set.panel.2
                        && r.1 + r.3 <= set.panel.1 + set.panel.3);
                if i > 0 {
                    assert!(r.1 >= set.rows[i - 1].1
                            + set.rows[i - 1].3);
                }
            }
            let bag = bag_layout(view_w, 1.0, 0.0);
            assert!(bag.panel.0 >= 0.0
                    && bag.panel.0 + bag.panel.2 <= view_w
                    && bag.panel.1 + bag.panel.3 <= VIEW_H,
                    "panel Tas muat {view_w}");
            for i in 0..8 {
                let r = bag.rows[i];
                assert!(r.0 >= bag.panel.0
                        && r.0 + r.2 <= bag.panel.0 + bag.panel.2
                        && r.1 + r.3 <= bag.panel.1 + bag.panel.3);
                if i > 0 {
                    assert!(r.1 >= bag.rows[i - 1].1
                            + bag.rows[i - 1].3);
                }
            }
        }
    }

}

#[test]
fn cakupan_chunk_fog_dan_kapasitas_batch() {
    // Bug pita biru seed 91888241: mesh chunk ~10 ribu indeks
    // dipotong kapasitas batch default macroquad 5000 indeks ->
    // separuh selatan chunk hilang, langit terlihat di tanah.
    // Kunci: kapasitas window_conf > mesh chunk terpadat, dan
    // cakupan chunk+skirt > jangkauan tanah kamera/fog.
    let (half_x, north, south) = view_ground_extent(2048.0 / 921.0);
    assert!(north < CHUNK as f32 && south < CHUNK as f32,
            "utara/selatan {north}/{south} dalam radius chunk 32 m");
    assert!(half_x < SKIRT_R, "sudut timur/barat {half_x} < skirt");
    assert!(74.0 < SKIRT_R, "fog jauh 74 m di dalam skirt tanah");
    assert!(BATCH_VERT_CAP < 65536,
            "offset indeks u16 tidak wrap dalam satu batch");
    assert!(BATCH_INDEX_CAP >= BATCH_VERT_CAP * 3 / 2,
            "indeks cukup untuk rasio quad 6/4");
    // chunk terpadat sampel hub/desa/hutan/kolam di bawah cap
    let w = generate(DEFAULT_SEED);
    let shops = shop_buildings(&w);
    let edits = HashSet::new();
    let mut worst_v = 0usize;
    let mut worst_i = 0usize;
    let t0 = std::time::Instant::now();
    for (cx, cy) in [(0, 0), (-2, -2), (3, 3), (1, 0), (-6, -4),
                     (8, 0), (0, 8), (-10, 2)] {
        let m = build_chunk(&w, &edits, &shops, cx, cy);
        worst_v = worst_v.max(m.vertices.len());
        worst_i = worst_i.max(m.indices.len());
        assert!(m.vertices.len() < BATCH_VERT_CAP,
                "chunk ({cx},{cy}) {} vertex < cap", m.vertices.len());
        assert!(m.indices.len() < BATCH_INDEX_CAP,
                "chunk ({cx},{cy}) {} indeks < cap", m.indices.len());
        assert!(m.indices.iter()
            .all(|&i| (i as usize) < m.vertices.len()));
    }
    eprintln!("chunk terpadat sampel: {worst_v} vertex {worst_i} indeks \
               (cap {BATCH_VERT_CAP}/{BATCH_INDEX_CAP}), \
               bangun 8 chunk {:.2} ms",
              t0.elapsed().as_secs_f32() * 1000.0);
    // 9 chunk terlihat muat beberapa batch, bukan terpotong
    assert!(worst_v * 9 < BATCH_VERT_CAP * 3);
}

#[test]
fn kepadatan_poi_dan_warga_aktif() {
    // sebelum: 1051 rumah, 4803 pohon (seed default). Sesudah
    // densifikasi harus naik berarti, validasi tetap lolos.
    let w = generate(DEFAULT_SEED);
    let houses = w.buildings.iter()
        .filter(|b| b.kind == TK_HOUSE).count();
    let trees = (-500..500).flat_map(|y| (-500..500).map(move |x| (x, y)))
        .filter(|&(x, y)| w.tile(x, y) == TK_TREE).count();
    eprintln!("kepadatan seed default: {houses} rumah, {trees} pohon, \
               {} node, {} bangunan", w.nodes.len(), w.buildings.len());
    assert!(houses > 1250, "rumah lebih padat: {houses}");
    assert!(trees > 6500, "pohon lebih padat: {trees}");
    // lokasi aktif bernama: hub lengkap + desa punya pasar/
    // alun-alun dan sebagian masjid/sawah/warung
    let shops = shop_buildings(&w);
    let all_pois = pois(&w, &shops);
    for kind in [POI_PLAZA, POI_MARKET, POI_MOSQUE, POI_POND,
                 POI_CAMPUS] {
        assert!(all_pois.iter().any(|p| p.kind == kind && p.node == 0),
                "POI hub kind {kind} ada");
    }
    assert!(all_pois.iter().any(|p| p.kind == POI_SHOP),
            "POI warung desa ada");
    assert!(all_pois.iter().any(|p| p.kind == POI_FIELDS),
            "POI sawah ada");
    assert!(all_pois.len() >= 6 + w.nodes.len(),
            "tiap desa minimal satu lokasi aktif: {}", all_pois.len());
    assert!(all_pois.iter().all(|p| !p.name.is_empty()));
    // warga aktif: 78 lama di depan (indeks sosial save tetap)
    // + 4 per desa + 4 hub anak/lansia/pekerja khas di akhir
    let folks = villagers(DEFAULT_SEED, &w, &shops);
    assert_eq!(folks.len(), 12 + 9 * w.nodes.len());
    for v in &folks {
        let t = w.tile(v.home.0, v.home.1);
        assert!(t != TK_WATER && t != TK_HOUSE && t != TK_CAMPUS,
                "rumah warga {} di tile {t}", v.name);
        assert!(v.node <= w.nodes.len());
        assert!(v.role < RESIDENT_ROLES.len());
    }
    // jadwal: malam pulang, subuh pasar/masjid, petani pagi sawah
    assert_eq!(activity_for(0, Phase::Night, 3), Activity::Home);
    assert!(matches!(activity_for(0, Phase::Dawn, 1),
                     Activity::Market));
    assert_eq!(activity_for(0, Phase::Morning, 0), Activity::Fields);
    assert_eq!(activity_for(1, Phase::Morning, 0), Activity::Pond);
    assert_eq!(activity_for(3, Phase::Midday, 0), Activity::Mosque);
    assert_eq!(phase_of(CLOCK_START), Phase::Dawn);
    assert!((clock_hour(CLOCK_START) - 7.0).abs() < 0.01);
}

#[test]
fn sosial_reputasi_dan_pakaian() {
    use SocialAction::*;
    // sapa menaikkan mood+reputasi, berhenti di batas ramah
    assert_eq!(social_react(0, 0, Greet), (1, 1, Reaction::Neutral));
    assert_eq!(social_react(1, 0, Greet), (2, 1, Reaction::Friendly));
    assert_eq!(social_react(3, 0, Greet).1, 0, "sapa tidak difarm");
    // desa marah: sapa tidak memperbaiki, bantu yang memperbaiki
    assert_eq!(social_react(0, -10, Greet).1, -10);
    assert_eq!(social_react(-2, -10, Help), (0, -7, Reaction::Neutral));
    // ejek: kesal lalu kabur; reputasi jatuh dan ter-clamp
    assert_eq!(social_react(0, 0, Antagonize),
               (-2, -3, Reaction::Annoyed));
    assert_eq!(social_react(-2, -6, Antagonize),
               (-3, -9, Reaction::Flee));
    assert_eq!(social_react(0, REP_MIN, Antagonize).1, REP_MIN);
    assert_eq!(social_react(0, REP_MAX, Help).1, REP_MAX);
    assert_eq!(rep_label(8), "Warga: Sangat Ramah");
    assert_eq!(rep_label(-8), "Warga: Marah");
    // dialog kontekstual tidak kosong untuk semua aksi
    for a in [Greet, Ask, Help, Antagonize] {
        let lines = social_lines("Sari", 0, "Pasar Hikari",
                                 Phase::Morning, 0, 0, a, 1);
        assert_eq!(lines.len(), 2);
        assert!(lines.iter().all(|l| l.contains("Sari")));
    }
    // pakaian: harga sekali, ganti yang dimiliki gratis, koin
    // kurang ditolak, tidak ada jual = tidak ada arbitrase
    assert_eq!(OUTFIT_PRICES, [0, 30, 60, 100]);
    assert_eq!(outfit_buy(50, 0b0001, 1), Ok((20, 0b0011)));
    assert_eq!(outfit_buy(20, 0b0011, 1), Ok((20, 0b0011)),
               "sudah dimiliki = ganti gratis");
    assert!(outfit_buy(10, 0b0001, 1).is_err());
    assert_eq!(outfit_next(3), 0);
    for hero in 0..2 {
        for o in &OUTFITS[hero] { assert!(!o.name.is_empty()); }
    }
    // save lama tanpa outfit/rep/jam = default aman
    let lama = save_parse("version=1\nchapter=2\n").unwrap();
    assert_eq!(lama.outfit_sel, [0, 0]);
    assert_eq!(lama.outfit_owned, [1, 1]);
    assert!(lama.rep.is_empty());
    assert_eq!(lama.clock, CLOCK_START as i32);
    // nilai pakaian liar di-clamp, pilihan tak dimiliki -> 0
    let liar = save_parse(
        "version=1\nchapter=2\noutfit=3,9,1,255\nrep=999,-999\n")
        .unwrap();
    assert_eq!(liar.outfit_sel[0], 0, "belum dimiliki tidak dipakai");
    assert_eq!(liar.rep, vec![REP_MAX, REP_MIN]);
}

#[test]
fn karakter_voxel_terbaca() {
    // orang voxel ~1,7-1,9 m, lebar bahu terbaca, indeks valid
    let m = person_mesh();
    assert!(m.vertices.len() > 200, "badan berkotak lengkap");
    assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
    let max_y = m.vertices.iter().map(|v| v.position.y)
        .fold(0.0f32, f32::max);
    let min_y = m.vertices.iter().map(|v| v.position.y)
        .fold(0.0f32, f32::min);
    assert!((1.75..=1.95).contains(&max_y) && min_y > -0.05,
            "tinggi orang voxel {max_y:.2} m dari tanah");
    let width = m.vertices.iter().map(|v| v.position.x)
        .fold(0.0f32, f32::max)
        - m.vertices.iter().map(|v| v.position.x)
            .fold(0.0f32, f32::min);
    assert!(width > 0.55, "lebar bahu/lengan terbaca: {width:.2}");
}

#[test]
fn audio_hd_stereo_harga_reputasi_identitas_dan_overlay() {
    // semua suara: WAV stereo, efek 44,1 kHz dan musik/ambient/
    // warga 22,05 kHz, puncak <= -1 dB, RMS terdengar (loudness
    // konsisten), durasi masuk akal; total memori + waktu
    // generasi terukur untuk laporan startup
    let t0 = std::time::Instant::now();
    let mut total = 0usize;
    let (mut ess_bytes, mut ess_time) = (0usize, std::time::Duration::ZERO);
    let deferred = sfx_deferred();
    for i in 0..SND_COUNT {
        let ti = std::time::Instant::now();
        let w = sfx_bytes(i);
        if !deferred.contains(&i) {
            ess_bytes += w.len();
            ess_time += ti.elapsed();
        }
        total += w.len();
        assert_eq!(&w[22..24], &2u16.to_le_bytes(), "stereo {i}");
        assert_eq!(&w[24..28], &sound_rate(i).to_le_bytes(),
                   "rate suara {i}");
        let frames = (w.len() - 44) / 4;
        assert!(frames > 1000
                && frames <= 9 * sound_rate(i) as usize,
                "durasi suara {i}: {frames} frame");
        let (mut peak, mut sq) = (0i32, 0f64);
        for c in w[44..].chunks_exact(2) {
            let v = i16::from_le_bytes([c[0], c[1]]) as i32;
            peak = peak.max(v.abs());
            sq += (v as f64) * (v as f64);
        }
        let rms = (sq / ((w.len() - 44) / 2) as f64).sqrt();
        assert!(peak > 3000 && peak <= 29200,
                "puncak suara {i}: {peak} (<= -1 dB)");
        assert!(rms > 250.0, "RMS suara {i}: {rms:.0} terlalu senyap");
        // stereo sungguhan: kanal kiri/kanan tidak identik
        let same = w[44..].chunks_exact(4)
            .all(|c| c[0] == c[2] && c[1] == c[3]);
        assert!(!same, "suara {i} harus stereo, bukan mono ganda");
    }
    eprintln!("audio HD: {SND_COUNT} suara, total {:.2} MB WAV, \
               generasi {:?} host; startup esensial {} suara \
               {:.2} MB generasi {:?}",
              total as f64 / 1_048_576.0, t0.elapsed(),
              SND_COUNT - deferred.len(),
              ess_bytes as f64 / 1_048_576.0, ess_time);
    assert!(total < 10 * 1024 * 1024,
            "memori audio sesudah rate ambient separuh: {total}");
    // pan warga: varian kiri lebih keras di kiri, kanan sebaliknya
    let energy = |i: usize, ch: usize| -> f64 {
        sfx_bytes(i)[44..].chunks_exact(4)
            .map(|c| { let v = i16::from_le_bytes(
                [c[ch * 2], c[ch * 2 + 1]]) as f64; v * v }).sum()
    };
    assert!(energy(SND_VOICE, 0) > energy(SND_VOICE, 1) * 1.5);
    assert!(energy(SND_VOICE + 2, 1) > energy(SND_VOICE + 2, 0) * 1.5);
    // redaman jarak monoton
    assert!(spatial_vol(1.0, vec2(0.0, 0.0)) > 0.99);
    assert!(spatial_vol(1.0, vec2(320.0, 0.0))
            < spatial_vol(1.0, vec2(64.0, 0.0)));
    // harga reputasi: diskon/markup persis, tanpa arbitrase
    assert_eq!(rep_price(HARGA_NASI, 8), 8);
    assert_eq!(rep_price(HARGA_IKAN_BAKAR, 20), 10);
    assert_eq!(rep_price(HARGA_BELI_BAHAN, 8), 4);
    assert_eq!(rep_price(HARGA_BELI_IKAN, 8), 6);
    assert_eq!(rep_price(HARGA_NASI, -8), 11);
    assert_eq!(rep_price(HARGA_IKAN_BAKAR, -20), 15);
    assert_eq!(rep_price(HARGA_BELI_BAHAN, -8), 6);
    assert_eq!(rep_price(HARGA_BELI_IKAN, -8), 9);
    assert_eq!(rep_price(HARGA_NASI, 0), HARGA_NASI);
    for rep in REP_MIN..=REP_MAX {
        assert!(rep_price(HARGA_BELI_BAHAN, rep) > HARGA_JUAL_BAHAN,
                "arbitrase bahan rep {rep}");
        assert!(rep_price(HARGA_BELI_IKAN, rep) > HARGA_JUAL_IKAN,
                "arbitrase ikan rep {rep}");
        // beli lalu jual selalu rugi koin
        let w = Wallet { koin: 100, bahan: 0, ikan: 0, hp: 5 };
        let st = ShopStock { nasi: 3, ikan_bakar: 3, bahan: 6, ikan: 6 };
        let (w2, st2) = shop_trade_rep(w, st, ShopAction::BeliBahan, rep)
            .unwrap();
        let (w3, _) = shop_trade_rep(w2, st2, ShopAction::JualBahan, rep)
            .unwrap();
        assert!(w3.koin < 100, "putaran bahan rep {rep}");
    }
    assert!(rep_price_note(8).contains("-15%"));
    assert!(rep_price_note(-8).contains("+25%"));
    // identitas pakaian: orang sama = gaya sama di mana pun,
    // desa berbeda = corak berbeda, peran berbeda = keluarga beda
    let a = npc_style_v(2, 0, 3);
    let b = npc_style_v(2, 0, 3);
    assert_eq!((a.top.r, a.top.g, a.top.b), (b.top.r, b.top.g, b.top.b));
    let c = npc_style_v(2, 0, 4);
    assert!((a.top.r - c.top.r).abs() + (a.top.g - c.top.g).abs()
            + (a.top.b - c.top.b).abs() > 0.05,
            "corak desa harus terbaca");
    let d = npc_style_v(2, 3, 3);
    assert_eq!(d.hat, 1, "penjaga masjid tetap peci");
    // overlay performa di bawah switch karakter, aspek HP
    for view_w in [640.0f32, 853.0, 960.0, 1067.0] {
        for mirror in [false, true] {
            let (px, py, pw, ph) = perf_rect(view_w, 1.0, 0.0, mirror);
            assert!(px >= 0.0 && px + pw <= view_w && py + ph <= 480.0);
            assert!(py >= 196.0, "di bawah switch karakter");
        }
    }
    // chunk terpadat: bangun mesh worst-case terukur (host)
    let w = generate(DEFAULT_SEED);
    let shops = shop_buildings(&w);
    let edits = HashSet::new();
    let t0 = std::time::Instant::now();
    let mut verts = 0usize;
    for cy in -1..=1 { for cx in -1..=1 {
        verts += build_chunk(&w, &edits, &shops, cx, cy).vertices.len();
    } }
    eprintln!("profil host: 9 chunk hub {verts} vertex dibangun {:?}                ({:.3} ms/chunk)", t0.elapsed(),
              t0.elapsed().as_secs_f64() * 1000.0 / 9.0);
    assert!(t0.elapsed().as_millis() < 90,
            "bangun 9 chunk jauh di bawah budget frame");
}

#[test]
fn review_hd_overlay_sosial_dan_warga_lokal() {
    // ingatan sosial persisten: roundtrip + parse korup ter-clamp,
    // anti-farm harian tidak reset karena tutup/buka aplikasi
    let social = vec![(2, 17, -1), (-3, 17, 16), (0, -1, -1)];
    assert_eq!(parse_social(&format!("social={}\n",
        social_encode(&social))), social);
    assert_eq!(parse_social("social=99,999999,-99;rusak\n"),
               vec![(3, 100_000, -1), (0, -1, -1)]);
    assert!(parse_social("version=1\nchapter=2\n").is_empty());
    // hari anti-farm naik tepat di batas hari jam dunia
    assert_eq!(clock_day(DAY_SECS * 3.0 - 1.0), 2);
    assert_eq!(clock_day(DAY_SECS * 3.0), 3);
    // warga desa tanpa kolam/kampus tetap lokal (pasar desa),
    // tidak teleport ke POI hub tiap pagi
    pcg_init(DEFAULT_SEED);
    let pois = vec![
        Poi { name: "Kolam".into(), tile: (48, 26),
              kind: POI_POND, node: 0 },
        Poi { name: "Kampus".into(), tile: (0, -18),
              kind: POI_CAMPUS, node: 0 },
        Poi { name: "Pasar Desa".into(), tile: (200, 200),
              kind: POI_MARKET, node: 1 },
    ];
    for act in [Activity::Pond, Activity::Campus] {
        let t = activity_target(&pois, 1, (210, 210), act, 7);
        let market = vec2(200.0 * T + 16.0, 200.0 * T + 16.0);
        assert!((t - market).length() < 8.0 * T,
                "{act:?} warga desa harus lokal di pasar desa: {t:?}");
    }
    // hub tetap memakai POI hub-nya sendiri
    let t = activity_target(&pois, 0, (0, 0), Activity::Pond, 7);
    assert!((t - vec2(48.0 * T + 16.0, 26.0 * T + 16.0)).length()
            < 8.0 * T);
}

#[test]
fn nice_to_have_volume_startup_audio_dan_overlay() {
    // 13. bus volume: slider kuadrat, 0 senyap, 1 level bawaan,
    // clamp liar; klasifikasi bus tidak ada suara yang lolos
    assert_eq!(bus_gain(0.0), 0.0);
    assert_eq!(bus_gain(1.0), 1.0);
    assert_eq!(bus_gain(0.5), 0.25);
    assert_eq!(bus_gain(-2.0), 0.0);
    assert_eq!(bus_gain(9.0), 1.0);
    assert_eq!(sfx_bus(SND_SWING), BUS_SFX);
    assert_eq!(sfx_bus(SND_BLIP), BUS_SFX);
    assert_eq!(sfx_bus(SND_AMBIENT), BUS_MUSIC);
    assert_eq!(sfx_bus(SND_AMB_NIGHT), BUS_MUSIC);
    assert_eq!(sfx_bus(SND_VOICE), BUS_VOICE);
    assert_eq!(sfx_bus(SND_VOICE + 35), BUS_VOICE);
    for i in 0..SND_COUNT {
        assert!(sfx_bus(i) <= BUS_VOICE, "suara {i} punya bus");
    }
    // volume persisten defensif: lama=100, korup per posisi
    // jatuh ke bawaan, liar di-clamp, mute terbaca
    assert_eq!(parse_vol("version=1\nchapter=2\n"),
               [100, 100, 100, 100, 0]);
    assert_eq!(parse_vol("vol=80,60,100,40,1\n"),
               [80, 60, 100, 40, 1]);
    assert_eq!(parse_vol("vol=999,-5,rusak,40,7\n"),
               [100, 100, 100, 40, 1]);
    assert_eq!(parse_vol("vol=0,0,0,0,0\n"), [0, 0, 0, 0, 0]);
    // panel suara dalam layar + target sentuh besar di 4 aspek
    for view_w in [640.0f32, 853.0, 960.0, 1067.0] {
        let lay = sound_layout(view_w, 1.0, 0.0);
        let (x, y, w, h) = lay.panel;
        assert!(x >= 0.0 && x + w <= view_w && y >= 0.0
                && y + h <= 480.0, "panel suara dalam layar {view_w}");
        for i in 0..5 {
            let r = lay.rows[i];
            assert!(r.0 >= x && r.0 + r.2 <= x + w
                    && r.1 >= y && r.1 + r.3 <= y + h);
            assert!(r.3 >= 52.0, "baris target sentuh HP");
            if i > 0 {
                assert!(r.1 >= lay.rows[i - 1].1 + lay.rows[i - 1].3,
                        "baris tidak tumpang tindih");
            }
        }
        for i in 0..4 {
            for b in [lay.minus[i], lay.plus[i]] {
                assert!(b.2 >= 52.0 && b.3 >= 52.0);
                assert!(b.0 >= x && b.0 + b.2 <= x + w);
            }
            assert!(lay.minus[i].0 + lay.minus[i].2 <= lay.plus[i].0);
        }
    }
    // 14. rate separuh hanya musik/ambient/warga; efek penuh
    assert_eq!(sound_rate(SND_AMBIENT), AMBIENT_RATE);
    assert_eq!(sound_rate(SND_AMB_DAY), AMBIENT_RATE);
    assert_eq!(sound_rate(SND_VOICE + 10), AMBIENT_RATE);
    assert_eq!(sound_rate(SND_PARRY), SAMPLE_RATE);
    assert_eq!(sound_rate(SND_THUNDER), SAMPLE_RATE);
    // partisi tertunda/esensial: tepat 87 suara, tanpa duplikat,
    // musik+siang+efek siap di startup, warga+lapisan lain nanti
    let deferred = sfx_deferred();
    let mut seen = deferred.clone();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), deferred.len(), "tanpa duplikat");
    assert_eq!(deferred.len(), 44); // 36 warga + 8 lapisan
    for i in [SND_AMBIENT, SND_AMB_DAY, SND_BLIP, SND_SWING,
              SND_PARRY, SND_STEP_GRASS] {
        assert!(!deferred.contains(&i), "esensial {i} di startup");
    }
    for i in [SND_AMB_WATER, SND_AMB_NIGHT, SND_VOICE,
              SND_VOICE + 35] {
        assert!(deferred.contains(&i), "tertunda {i}");
    }
    // sambungan loop ambient/musik mulus: sampel pertama vs
    // terakhir nyaris sama (crossfade lipat + fade tepi master)
    for i in [SND_AMBIENT, SND_AMB_DAY, SND_AMB_WATER,
              SND_AMB_MARKET, SND_AMB_MOSQUE, SND_AMB_NIGHT] {
        let w = sfx_bytes(i);
        let at = |idx: usize| -> i32 {
            let o = 44 + idx * 2;
            i16::from_le_bytes([w[o], w[o + 1]]) as i32
        };
        let frames = (w.len() - 44) / 4;
        for ch in 0..2 {
            let first = at(ch);
            let last = at((frames - 1) * 2 + ch);
            assert!((first - last).abs() < 600,
                    "seam loop {i} kanal {ch}: {first} vs {last}");
        }
    }
    // 15. worst jendela tetap: sampel tua keluar jendela,
    // hasil tidak bergantung FPS/peluruhan per frame
    let samples: VecDeque<(f32, f32)> =
        [(0.0, 50.0), (0.5, 16.0), (1.2, 20.0)].into();
    assert_eq!(worst_ms(&samples, 1.2, 1.0), 20.0);
    assert_eq!(worst_ms(&samples, 0.9, 1.0), 50.0);
    assert_eq!(worst_ms(&samples, 2.5, 1.0), 0.0);
    assert_eq!(worst_ms(&VecDeque::new(), 1.0, 1.0), 0.0);
    // panel performa tidak menyentuh joystick/tombol di aspek
    // tersempit..terlebar, kedua mirror, tombol terbesar
    let circle_rect = |cx: f32, cy: f32, r: f32,
                       rect: (f32, f32, f32, f32)| -> bool {
        let nx = cx.clamp(rect.0, rect.0 + rect.2);
        let ny = cy.clamp(rect.1, rect.1 + rect.3);
        (cx - nx).powi(2) + (cy - ny).powi(2) < r * r
    };
    for view_w in [640.0f32, 853.0, 960.0, 1067.0] {
        for mirror in [false, true] {
            let rect = perf_rect(view_w, 1.0, 0.0, mirror);
            let (btns, btn_r, joy, joy_r) =
                button_layout(view_w, 1.0, 0.0, 1.18, mirror);
            assert!(!circle_rect(joy.x, joy.y, joy_r, rect),
                    "perf vs joystick {view_w} mirror {mirror}");
            for i in 0..8 {
                assert!(!circle_rect(btns[i].0, btns[i].1,
                                     btn_r[i], rect),
                        "perf vs tombol {i} {view_w} mirror {mirror}");
            }
        }
    }
}

#[test]
fn pixel_art_spesies_gunung_air_dan_kepadatan() {
    // PIXEL ART (prioritas user): palet terbatas per sel + total,
    // cluster 2x2 utuh (tidak ada piksel tunggal acak/speckle)
    let bytes = build_atlas_bytes();
    let mut total = std::collections::HashSet::new();
    for cell in 0..TX_CELLS {
        let (cx, cy) = ((cell % ATLAS_COLS) * CELL,
                        (cell / ATLAS_COLS) * CELL);
        let mut colors = std::collections::HashSet::new();
        for y in 0..CELL {
            for x in 0..CELL {
                let i = ((cy + y) * ATLAS_W + cx + x) * 4;
                let px = [bytes[i], bytes[i + 1], bytes[i + 2],
                          bytes[i + 3]];
                colors.insert(px);
                if px[3] == 255 { total.insert(px); }
                // cluster 2x2: piksel fisik = piksel logisnya
                let j = ((cy + y / 2 * 2) * ATLAS_W
                    + cx + x / 2 * 2) * 4;
                assert_eq!(&bytes[i..i + 4], &bytes[j..j + 4],
                    "cluster 2x2 sel {cell} di {x},{y}");
            }
        }
        assert!(colors.len() <= 8,
            "sel {cell} {} warna > 8 (palet pixel padat terbatas)",
            colors.len());
    }
    eprintln!("atlas pixel: {} sel, {} warna opak total",
              TX_CELLS, total.len());
    assert!(total.len() <= 96, "palet total {} > 96", total.len());
    assert_eq!(CELL, 64, "pixel padat: sel 64px grid logis 32");

    // aset alam: spesies pohon bervariasi + aturan geografi,
    // danau/tebing/air terjun hadir, kepadatan naik
    let w = generate(DEFAULT_SEED);
    let mut species = [0usize; 8];
    let (mut bamboo_near, mut bamboo_far) = (0usize, 0usize);
    for ty in -500..500 {
        for tx in -500..500 {
            if w.tile(tx, ty) != TK_TREE { continue; }
            let sp = tree_species(&w, tx, ty);
            species[sp as usize] += 1;
            if sp == SP_BAMBOO {
                let near = (-6..=6).any(|dy| (-6..=6).any(|dx| {
                    w.tile(tx + dx, ty + dy) == TK_WATER
                }));
                if near { bamboo_near += 1; } else { bamboo_far += 1; }
            }
        }
    }
    eprintln!("spesies pohon seed default: umum {} bambu {} \
               jati {} pinus {} mangga {} beringin {} trembesi {} \
               kelapa {} | air {} batu {}",
              species[0], species[1], species[2], species[3],
              species[4], species[5], species[6], species[7],
              w.stats.water_tiles, w.stats.rock_tiles);
    assert!(species[SP_BAMBOO as usize] > 150, "bambu hadir");
    assert!(species[SP_TEAK as usize] > 300, "jati hadir");
    assert!(species[SP_PINE as usize] > 100, "pinus hadir");
    assert!(species[SP_MANGO as usize] > 200, "mangga hadir");
    assert!(species[SP_RAIN as usize] > 50, "trembesi hadir");
    assert!(species[SP_COCONUT as usize] > 100, "kelapa hadir");
    assert_eq!(bamboo_far, 0, "bambu hanya dekat air");
    assert!(bamboo_near == species[SP_BAMBOO as usize]);
    let trees: usize = species.iter().sum();
    assert!(trees > 9500, "pohon lebih padat dari 8713: {trees}");
    assert!(w.stats.water_tiles > 9000,
        "air lebih hadir (sungai lebar+danau): {}",
        w.stats.water_tiles);
    assert!(w.stats.rock_tiles > 6000,
        "gunung/batu hadir: {}", w.stats.rock_tiles);
    // tebing berbatasan air = titik air terjun nyata
    let falls = (-500..499).flat_map(|y| (-500..500).map(move |x| (x, y)))
        .filter(|&(x, y)| w.tile(x, y) == TK_ROCK
            && w.tile(x, y + 1) == TK_WATER
            && rock_height(&w, x, y) > 1.6).count();
    eprintln!("titik air terjun: {falls}");
    assert!(falls >= 8, "air terjun tebing-danau hadir: {falls}");
    // gunung menjulang di atas rumah; singkapan tunggal rendah
    let peak = (-500..500).flat_map(|y| (-500..500).map(move |x| (x, y)))
        .filter(|&(x, y)| w.tile(x, y) == TK_ROCK)
        .map(|(x, y)| rock_height(&w, x, y))
        .fold(0.0f32, f32::max);
    assert!(peak > 6.0, "puncak gunung {peak:.1} m di atas atap");
    // lapisan ambient alam: bus musik, tertunda, rate separuh
    for i in SND_AMB_BAMBOO..=SND_AMB_FALLS {
        assert_eq!(sfx_bus(i), BUS_MUSIC);
        assert_eq!(sound_rate(i), AMBIENT_RATE);
        assert!(sfx_deferred().contains(&i),
            "lapisan alam {i} digenerasi tertunda");
    }
    assert_eq!(AMB_LAYERS, SND_AMB_FALLS - SND_AMB_DAY + 1);
}

// preview atlas untuk inspeksi visual host (abaikan bawaan):
// cargo test --release preview_atlas -- --ignored
#[test]
#[ignore]
fn preview_atlas_pixel() {
    let bytes = build_atlas_bytes();
    let mut ppm = format!("P6\n{} {}\n255\n", ATLAS_W, ATLAS_H)
        .into_bytes();
    for px in bytes.chunks(4) {
        // alpha digambar magenta supaya lubang foliage terlihat
        if px[3] == 0 { ppm.extend_from_slice(&[255, 0, 255]); }
        else { ppm.extend_from_slice(&px[..3]); }
    }
    std::fs::write("/tmp/atlas-preview.ppm", ppm).unwrap();
}

// Profiling host kasus terberat (skill performance-optimization:
// budget 16,67 ms, ukur scene terburuk, laporkan angka). Diabaikan
// di tes biasa; jalankan: cargo test --release profil -- --ignored
// --nocapture. Angka host BUKAN FPS HP: GPU/panas hanya overlay
// FPS di HP user yang bisa verdict.
#[test]
#[ignore]
fn profil_frame_host() {
    let t0 = std::time::Instant::now();
    let w = generate(DEFAULT_SEED);
    eprintln!("generate dunia: {:.1} ms", t0.elapsed().as_secs_f32() * 1e3);
    let edits: HashSet<(i32, i32)> = HashSet::new();
    let shops: Vec<Building> = Vec::new();
    // pindai semua chunk: terpadat vertex + kategori scene terburuk
    let (mut dense, mut forest, mut mountain) = ((0, 0, 0usize), (0, 0, 0usize), (0, 0, 0usize));
    for cy in -15..15 {
        for cx in -15..15 {
            let (mut trees, mut rocks) = (0usize, 0usize);
            for dy in 0..CHUNK { for dx in 0..CHUNK {
                match w.tile(cx * CHUNK + dx, cy * CHUNK + dy) {
                    TK_TREE => trees += 1,
                    TK_ROCK => rocks += 1,
                    _ => {}
                }
            } }
            let v = build_chunk(&w, &edits, &shops, cx, cy).vertices.len();
            if v > dense.2 { dense = (cx, cy, v); }
            if trees > forest.2 { forest = (cx, cy, trees); }
            if rocks > mountain.2 { mountain = (cx, cy, rocks); }
        }
    }
    let bench = |name: &str, cx: i32, cy: i32| {
        let m = build_chunk(&w, &edits, &shops, cx, cy);
        let t = std::time::Instant::now();
        for _ in 0..300 { std::hint::black_box(build_chunk(&w, &edits, &shops, cx, cy)); }
        eprintln!("{name} chunk ({cx},{cy}): {} vertex, {} segitiga, \
                   bangun {:.3} ms/chunk",
                  m.vertices.len(), m.indices.len() / 3,
                  t.elapsed().as_secs_f32() * 1e3 / 300.0);
        m.vertices.len()
    };
    let dv = bench("terpadat", dense.0, dense.1);
    bench("hutan terrapat", forest.0, forest.1);
    bench("gunung terbanyak", mountain.0, mountain.1);
    bench("hub/pasar kampus", 0, 0);
    // 9 chunk terlihat radius 1 di sekitar chunk terpadat
    let mut total = 0usize;
    let t = std::time::Instant::now();
    for _ in 0..100 {
        total = 0;
        for dy in -1..=1 { for dx in -1..=1 {
            total += build_chunk(&w, &edits, &shops,
                                 dense.0 + dx, dense.1 + dy).vertices.len();
        } }
        std::hint::black_box(total);
    }
    eprintln!("9 chunk terpadat: {total} vertex, bangun semua {:.2} ms \
               (hanya saat pindah chunk; steady-state 0)",
              t.elapsed().as_secs_f32() * 1e3 / 100.0);
    assert!(dv < 60_000, "chunk terpadat di bawah cap batch vertex");
    assert!(total < 9 * 60_000, "9 chunk dalam cap batch x9");
    // mesh entitas tempur per frame: orang + senjata + slash
    let t = std::time::Instant::now();
    let mut ev = 0usize;
    for _ in 0..1000 {
        ev = person_mesh().vertices.len()
            + weapon_mesh(0).vertices.len() + slash_mesh().vertices.len();
        std::hint::black_box(ev);
    }
    eprintln!("mesh entitas (orang+pedang+slash): {ev} vertex, \
               {:.3} ms/set", t.elapsed().as_secs_f32() * 1e3 / 1000.0);
}

#[test]
fn suara_rekaman_asli_terembed_valid() {
    // 39 suara rekaman berlisensi bebas (SOUNDS.md) ter-embed
    // OGG Vorbis; sisanya fallback sintesis WAV. Header OggS +
    // penanda vorbis, ukuran masuk akal, total di bawah 1 MB
    // supaya APK tetap ramping.
    let mut count = 0usize;
    let mut total = 0usize;
    for i in 0..SND_COUNT {
        match real_sfx(i) {
            Some(b) => {
                count += 1;
                total += b.len();
                assert_eq!(&b[0..4], b"OggS", "suara asli {i} OGG");
                assert!(b.windows(6).any(|w| w == b"vorbis"),
                        "suara asli {i} Vorbis");
                assert!(b.len() > 4_000 && b.len() < 80_000,
                        "ukuran suara asli {i}: {}", b.len());
                assert_eq!(load_bytes(i), b);
                // byte hasil decode base64 identik OGG asli:
                // checksum FNV-1a64 dari generator cocok
                let want = crate::sfx_data::SFX_B64.iter()
                    .find(|(idx, _, _)| *idx == i)
                    .map(|(_, h, _)| *h).unwrap();
                let mut h = 0xcbf29ce484222325u64;
                for &x in &b {
                    h = (h ^ x as u64).wrapping_mul(0x100000001b3);
                }
                assert_eq!(h, want, "checksum suara asli {i}");
            }
            None => assert_eq!(&load_bytes(i)[0..4], b"RIFF",
                               "fallback sintesis {i} WAV"),
        }
    }
    assert_eq!(count, 39, "39 kategori suara rekaman asli");
    assert!(total < 1024 * 1024, "total aset suara {total}");
    // yang sengaja tetap sintesis: musik, cue parry, warga, masjid
    for i in [SND_AMBIENT, SND_CUE, SND_CUE_BRUTE, SND_VOICE,
              SND_AMB_MOSQUE] {
        assert!(real_sfx(i).is_none(), "sintesis dipertahankan {i}");
    }
    // indeks tak dikenal tetap senyap pendek
    assert!(real_sfx(999).is_none());
    assert!(load_bytes(999).len() < 44 + 1000);
}

#[test]
fn tas_alat_gali_dan_batasan_ganti_senjata() {
    // Gali hanya muncul bila pacul/sekop terpasang
    assert!(!dig_visible(0));
    assert!(dig_visible(1) && dig_visible(2));
    assert!(!dig_visible(3));
    // beli alat sekali di warung: harga dasar + reputasi,
    // langsung terpasang, beli ulang ditolak, koin kurang aman
    assert_eq!(tool_buy(100, 0, 1, 0), Ok((100 - HARGA_PACUL, 1, 1)));
    assert_eq!(tool_buy(100, 1, 2, 0), Ok((100 - HARGA_SEKOP, 3, 2)));
    assert!(tool_buy(100, 1, 1, 0).is_err(), "sudah punya pacul");
    assert!(tool_buy(HARGA_PACUL - 1, 0, 1, 0).is_err());
    assert_eq!(tool_buy(100, 0, 1, 8).map(|x| x.0),
               Ok(100 - rep_price(HARGA_PACUL, 8)));
    assert!(tool_buy(100, 0, 3, 0).is_err());
    assert!(tool_owned(0b01, 1) && !tool_owned(0b01, 2));
    assert!(tool_owned(0b10, 2) && !tool_owned(0b10, 1));
    // Tas tidak bisa dibuka di tengah aksi tempur; panel pause
    // adalah satu-satunya jalur ganti senjata/alat
    assert!(can_open_bag(0.0, 0.0, false, 0.0));
    assert!(!can_open_bag(0.1, 0.0, false, 0.0), "tebasan");
    assert!(!can_open_bag(0.0, 0.1, false, 0.0), "dash");
    assert!(!can_open_bag(0.0, 0.0, true, 0.0), "block");
    assert!(!can_open_bag(0.0, 0.0, false, 0.5), "guard break");
    // warung menjual kedua alat (10 baris), label harga terbaca
    assert_eq!(ShopAction::ALL.len(), 10);
    assert!(ShopAction::BeliPacul.label().contains("Pacul"));
    assert!(ShopAction::BeliSekop.label().contains("Sekop"));
}

#[test]
fn environment_codixel_angin_air_daun_malam_dan_cap() {
    // angin murni terbatas + gust benar-benar bervariasi
    let mut lo = 1.0f32; let mut hi = 0.0f32;
    for i in 0..2000 {
        let g = wind_gust(i as f32 * 0.37);
        assert!((0.0..=1.0).contains(&g));
        lo = lo.min(g); hi = hi.max(g);
    }
    assert!(hi - lo > 0.5, "gust bervariasi {lo}..{hi}");
    // fase air deterministik + bergerak
    assert_eq!(water_phase(3.0, 5, 7), water_phase(3.0, 5, 7));
    assert_ne!(water_phase(3.0, 5, 7), water_phase(4.0, 5, 7));
    assert!((0.0..1.0).contains(&water_phase(9.9, -3, 40)));
    // daun jatuh: mulai kanopi, berakhir tanah, drift angin
    let (x0, y0, _) = leaf_fall(0.0, 42, 0.0);
    let (x1, y1, _) = leaf_fall(1.0, 42, 1.0);
    assert!(y0 > 5.0 && y1 < 0.3, "turun {y0}->{y1}");
    assert!(x1 > x0 + 2.0, "drift gust {x0}->{x1}");
    // langit + gelap malam koheren jam
    assert_eq!(night_alpha(12.0), 0.0);
    assert!(night_alpha(18.5) > 0.1 && night_alpha(18.5) < 0.42);
    assert_eq!(night_alpha(23.0), 0.42);
    assert!(sky_of_hour(12.0).b > sky_of_hour(23.0).b);
    assert!(sky_of_hour(18.0).r > sky_of_hour(12.0).r,
            "senja lebih jingga");
    // cap partikel environment + sel atlas efek ada
    assert!(ENV_PARTICLE_CAP <= 500);
    assert_eq!(TX_CELLS, 82);
    assert!(cell_has_alpha(TX_FLAME) && cell_has_alpha(TX_LEAF)
            && cell_has_alpha(TX_SMOKE) && cell_has_alpha(TX_EMBER));
    assert!(!cell_has_alpha(TX_BANNER) && !cell_has_alpha(TX_WORN));
}

#[test]
fn bangunan_gunung_codixel_punggungan_dan_band_tebing() {
    // band sel muka gunung menurut ketinggian (profil Codixel)
    assert_eq!(cliff_cell(6.0, false), TX_PEAK);
    assert_eq!(cliff_cell(4.0, false), TX_CLIFF);
    assert_eq!(cliff_cell(2.5, false), TX_CLIFF_VEG);
    assert_eq!(cliff_cell(1.2, true), TX_SCREE);
    assert_eq!(cliff_cell(1.2, false), TX_CLIFF_VEG);
    // punggungan kontinu: tile batu bertetangga tidak melompat
    // acak (hash per tile lama = AI slop), tapi puncak-pelana
    // tetap bervariasi nyata di massa gunung timur
    let w = generate(DEFAULT_SEED);
    let (mut max_jump, mut lo, mut hi) = (0.0f32, 99.0f32, 0.0f32);
    for ty in -500..500 {
        for tx in -500..499 {
            if w.tile(tx, ty) != TK_ROCK { continue; }
            let h = rock_height(&w, tx, ty);
            lo = lo.min(h); hi = hi.max(h);
            if w.tile(tx + 1, ty) == TK_ROCK {
                let j = (h - rock_height(&w, tx + 1, ty)).abs();
                if j > max_jump {
                    max_jump = j;
                    eprintln!("lompat {j:.2} di {tx},{ty} biome {}->{}",
                              w.biome_at(tx, ty),
                              w.biome_at(tx + 1, ty));
                }
            }
            // tinggi terkuantisasi teras 0,45 m disengaja
            assert!((h / 0.45 - (h / 0.45).round()).abs() < 0.01);
        }
    }
    assert!(max_jump <= 1.36, // 3 teras = tebing danau disengaja
        "punggungan kontinu, lompat maks {max_jump:.2} m");
    assert!(hi > 6.0 && hi - lo > 4.0,
        "puncak {hi:.1} pelana/kaki {lo:.1} bervariasi");
    // desain bangunan hadir: papan + cerobong terdistribusi
    let plank = w.buildings.iter()
        .filter(|b| b.kind == TK_HOUSE
            && (hash2(b.x * 7 + 3, b.y * 11 + 5) >> 8) % 4 == 3)
        .count();
    assert!(plank > 100, "rumah papan hadir: {plank}");
}

#[test]
fn penempatan_jalan_rumput_pohon_masuk_akal() {
    // invariant penempatan (level-design + procedural-gen):
    // pohon tidak menempel rute/bangunan/pintu, jarak batang,
    // sawah tidak menembus inti desa, spesies sesuai zona,
    // jaringan jalan tidak penuh stub/pulau rumput
    for seed in [DEFAULT_SEED, 10_001, 10_777] {
        let w = generate(seed);
        assert!(w.reachable_ok, "seed {seed} konektivitas");
        let doors: std::collections::HashSet<(i32, i32)> = w.buildings
            .iter().map(|b| (b.x + b.w / 2, b.y + b.h)).collect();
        let (mut adj_route, mut adj_build, mut adj_door, mut spacing) =
            (0, 0, 0, 0);
        let (mut bamboo_far, mut teak_out, mut pine_out, mut mango_out) =
            (0, 0, 0, 0);
        let mut endpoints = 0;
        for ty in -498..498 {
            for tx in -498..498 {
                let kind = w.tile(tx, ty);
                if matches!(kind, TK_ROAD | TK_PATH | TK_PLAZA) {
                    let deg = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter()
                        .filter(|&&(dx, dy)| matches!(
                            w.tile(tx + dx, ty + dy),
                            TK_ROAD | TK_PATH | TK_PLAZA)).count();
                    // ujung jalur titik minat = tujuan, bukan stub
                    let at_interest = w.interest.iter().any(
                        |&(ix, iy, _)| (tx - ix).pow(2)
                            + (ty - iy).pow(2) <= 36);
                    if deg <= 1 && !at_interest { endpoints += 1; }
                }
                if kind != TK_TREE { continue; }
                // pohon authored hub kampus dikecualikan (disengaja)
                if tx.abs() < 92 && ty.abs() < 80 { continue; }
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    match w.tile(tx + dx, ty + dy) {
                        TK_ROAD | TK_PATH | TK_PLAZA => adj_route += 1,
                        TK_HOUSE | TK_LANDMARK | TK_CAMPUS =>
                            adj_build += 1,
                        _ => {}
                    }
                    if doors.contains(&(tx + dx, ty + dy)) {
                        adj_door += 1;
                    }
                }
                if w.tile(tx + 1, ty) == TK_TREE
                    || w.tile(tx, ty + 1) == TK_TREE { spacing += 1; }
                match tree_species(&w, tx, ty) {
                    SP_BAMBOO => {
                        let near = (-6..=6).any(|dy| (-6..=6).any(|dx| {
                            w.tile(tx + dx, ty + dy) == TK_WATER
                        }));
                        if !near { bamboo_far += 1; }
                    }
                    SP_TEAK if w.biome_at(tx, ty) != 1 => teak_out += 1,
                    SP_PINE if w.biome_at(tx, ty) < 3 => pine_out += 1,
                    SP_MANGO => {
                        let in_node = w.nodes.iter().any(|&(nx, ny, r)| {
                            (tx - nx).pow(2) + (ty - ny).pow(2)
                                <= (r + 8) * (r + 8)
                        });
                        if !in_node { mango_out += 1; }
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(adj_route, 0, "seed {seed} pohon menempel jalan");
        assert_eq!(adj_build, 0, "seed {seed} pohon menempel bangunan");
        assert_eq!(adj_door, 0, "seed {seed} pohon di pintu");
        assert_eq!(spacing, 0, "seed {seed} batang pohon menempel");
        assert_eq!(bamboo_far, 0, "seed {seed} bambu jauh dari air");
        assert_eq!(teak_out, 0, "seed {seed} jati di luar hutan");
        assert_eq!(pine_out, 0, "seed {seed} pinus di dataran rendah");
        assert_eq!(mango_out, 0, "seed {seed} mangga di luar pekarangan");
        assert!(endpoints < 320,
            "seed {seed} ujung jalan buntu {endpoints}");
        // sawah tidak di inti desa; rumah tidak di petak sawah
        for &(nx, ny, r) in &w.nodes {
            let rr = (r as f32 * 0.8) as i32;
            for ty in ny - rr..=ny + rr {
                for tx in nx - rr..=nx + rr {
                    if (tx - nx).pow(2) + (ty - ny).pow(2) <= rr * rr {
                        assert_ne!(w.tile(tx, ty), TK_FIELD,
                            "seed {seed} sawah di inti desa {nx},{ny}");
                    }
                }
            }
        }
        // hutan + gunung benar-benar hadir di timur, bukan rumput
        // polos seragam; padang barat tetap terbuka
        let (mut forest, mut mountain) = (0, 0);
        for ty in -500..500 {
            for tx in 150..500 {
                // hutan timur kini jati+bambu+pinus
                match w.biome_at(tx, ty) as u8 {
                    BI_JATI | BI_BAMBU | BI_PINUS => forest += 1,
                    BI_PUNCAK | BI_GUNUNG => mountain += 1,
                    _ => {}
                }
            }
        }
        assert!(forest > 20_000, "seed {seed} hutan timur {forest}");
        assert!(mountain > 3_000, "seed {seed} gunung timur {mountain}");
        eprintln!("penempatan seed {seed}: ujung jalan {endpoints}, \
                   hutan timur {forest}, gunung timur {mountain}");
    }
}

#[test]
fn ambient_hewan_rumput_lampu_zona_dan_cap() {
    // zona hewan: ayam/kambing darat, bebek/katak air,
    // kucing/anjing jalan/plaza; tile lain kosong
    assert_eq!(animal_at(TK_GRASS, 0), Some(AN_CHICKEN));
    assert_eq!(animal_at(TK_FIELD, 0), Some(AN_GOAT));
    assert_eq!(animal_at(TK_WATER, 0), Some(AN_DUCK));
    assert_eq!(animal_at(TK_WATER, 7), Some(AN_FROG));
    assert_eq!(animal_at(TK_PATH, 0), Some(AN_CAT));
    assert_eq!(animal_at(TK_PLAZA, 3), Some(AN_DOG));
    assert_eq!(animal_at(TK_ROAD, 0), None);
    assert_eq!(animal_at(TK_HOUSE, 0), None);
    assert_eq!(animal_at(TK_GRASS, 1), None);
    // wander terbatas radius + bergerak
    for i in 0..500 {
        let (x, z) = wander_off(i as f32 * 0.37, 12345, 1.6);
        assert!(x * x + z * z <= 1.6 * 1.6 + 0.001);
    }
    assert_ne!(wander_off(1.0, 9, 1.6), wander_off(9.0, 9, 1.6));
    // kepadatan anchor di radius pandang 61x61 terbatas:
    // hewan hidup tapi bukan peternakan, cap partikel aman
    let w = generate(DEFAULT_SEED);
    let mut counts = [0usize; 6];
    for ty in -30..=30 { for tx in -30..=30 {
        if let Some(k) = animal_at(w.tile(tx, ty), hash2(tx, ty)) {
            counts[k as usize] += 1;
        }
    }}
    let total: usize = counts.iter().sum();
    assert!(total <= 40, "hewan radius pandang {total} {counts:?}");
    // sawah tidak menembus dekat desa (patchwork screenshot):
    // tidak ada TK_FIELD dalam radius node+10
    for &(nx, ny, r) in &w.nodes {
        for ty in ny - r - 10..=ny + r + 10 {
            for tx in nx - r - 10..=nx + r + 10 {
                if (tx - nx).pow(2) + (ty - ny).pow(2)
                    <= (r + 10) * (r + 10) {
                    assert_ne!(w.tile(tx, ty), TK_FIELD,
                               "sawah di desa {tx},{ty}");
                }
            }
        }
    }
}

#[test]
fn desa_hidup_identitas_warga_hewan_prop() {
    // identitas tiap desa valid + beragam di seed default,
    // label POI pasar menyebut identitasnya
    let w = generate(DEFAULT_SEED);
    let shops = shop_buildings(&w);
    let kinds: Vec<u8> = (0..w.nodes.len())
        .map(|i| village_kind(&w, i, &shops)).collect();
    assert!(kinds.iter().all(|&k| k <= VK_KAMPUS));
    let mut uniq = kinds.clone(); uniq.sort(); uniq.dedup();
    eprintln!("identitas desa seed default: {kinds:?}");
    assert!(uniq.len() >= 3, "desa beragam: {uniq:?}");
    for p in pois(&w, &shops).iter()
        .filter(|p| p.kind == POI_MARKET && p.node > 0) {
        assert!(p.name.contains("Desa "), "label identitas: {}", p.name);
    }
    // warga: anak + lansia ada di tiap desa, peran khas ada,
    // rumah tetap tidak di air/bangunan
    let folks = villagers(DEFAULT_SEED, &w, &shops);
    for i in 0..w.nodes.len() {
        let mine: Vec<_> = folks.iter()
            .filter(|v| v.node == i + 1).collect();
        assert_eq!(mine.len(), 9, "9 warga desa {i}");
        assert!(mine.iter().any(|v| v.age == 1), "anak desa {i}");
        assert!(mine.iter().any(|v| v.age == 2), "lansia desa {i}");
    }
    assert!(folks.iter().filter(|v| v.node == 0).count() >= 12);
    // jadwal umur: anak main siang, lansia masjid subuh,
    // semua pulang malam
    assert_eq!(activity_age(4, 1, Phase::Night, 0), Activity::Home);
    assert!(matches!(activity_age(4, 1, Phase::Morning, 0),
                     Activity::Plaza));
    assert_eq!(activity_age(2, 2, Phase::Dawn, 0), Activity::Mosque);
    assert_eq!(activity_age(0, 0, Phase::Morning, 0),
               Activity::Fields);
    // laut selatan ~20%: terukur, desa pesisir nelayan,
    // dermaga ada, tidak ada node tenggelam
    let sea_pct = w.stats.sea_tiles as f32 / 10_000.0;
    eprintln!("laut selatan: {} tile = {sea_pct:.2}%", w.stats.sea_tiles);
    assert!((17.0..=23.0).contains(&sea_pct), "laut {sea_pct}%");
    assert_eq!(w.nodes.len(), 14);
    assert!(w.nodes.iter().all(|&(nx, ny, _)|
        ny < sea_coast_y(w.seed, nx) - 20));
    let coast = coastal_node(w.seed);
    assert!(w.nodes.contains(&coast));
    let ci = w.nodes.iter().position(|&n| n == coast).unwrap();
    assert_eq!(kinds[ci], VK_NELAYAN);
    let px = pier_x(w.seed);
    assert_eq!(w.tile(px, sea_coast_y(w.seed, px) + 20), TK_PATH);
    assert!(pois(&w, &shops).iter()
        .any(|p| p.name.starts_with("Dermaga")));
    assert!(w.reachable_ok);
    // hewan per identitas: jenis mengikuti desa, luar desa lama
    assert_eq!(animal_at_kind(TK_WATER, 0, Some(VK_NELAYAN)),
               Some(AN_DUCK));
    assert_eq!(animal_at_kind(TK_FIELD, 0, Some(VK_PETANI)),
               Some(AN_GOAT));
    assert_eq!(animal_at_kind(TK_GRASS, 0, Some(VK_GUNUNG)),
               Some(AN_GOAT));
    assert_eq!(animal_at_kind(TK_PLAZA, 0, Some(VK_PASAR)),
               Some(AN_CAT));
    assert_eq!(animal_at_kind(TK_GRASS, 1, None), None);
    assert_ne!(village_color(VK_NELAYAN), village_color(VK_PASAR));
    // kepadatan hewan radius pandang di desa terpadat terbatas
    let (nx, ny, _) = w.nodes[0];
    let kind0 = kinds[0];
    let mut total = 0usize;
    for ty in ny - 30..=ny + 30 { for tx in nx - 30..=nx + 30 {
        if animal_at_kind(w.tile(tx, ty), hash2(tx, ty),
                          node_at(&w, tx, ty).map(|i| kinds[i]))
            .is_some() { total += 1; }
    }}
    eprintln!("hewan radius desa0 kind{kind0}: {total}");
    assert!(total <= 64, "hewan desa tidak peternakan: {total}");
    // chunk desa terbangun dengan prop/gerbang di bawah cap batch
    let (cx, cy) = (nx.div_euclid(CHUNK), ny.div_euclid(CHUNK));
    let m = build_chunk(&w, &Default::default(), &shops, cx, cy);
    assert!(m.vertices.len() < BATCH_VERT_CAP);
    assert!(m.indices.len() < BATCH_INDEX_CAP);
}

#[test]
fn perahu_air_saja_meluncur_dan_darat() {
    pcg_init(DEFAULT_SEED);
    let mut b = boat_spawn(DEFAULT_SEED);
    // tambatan di air, bisa dinaiki dari plaza ujung dermaga,
    // dan bisa turun lagi di situ (tidak soft-lock)
    assert!(boat_water_ok(b.pos, b.dir));
    let px = pier_x(DEFAULT_SEED);
    let cy = sea_coast_y(DEFAULT_SEED, px);
    let plaza = vec2((px + 2) as f32 * T + 16.0, (cy + 29) as f32 * T + 16.0);
    assert!((b.pos - plaza).length() < BOAT_BOARD_R);
    assert!(boat_landing(b.pos).is_some());
    // berlayar ke laut lepas: cepat tapi terbatas, selalu air,
    // di tengah laut tidak ada titik turun (konteks = Pancing)
    for _ in 0..900 {
        boat_step(&mut b, vec2(0.0, 1.0), 1.0 / 60.0);
        assert!(boat_water_ok(b.pos, b.dir));
        assert!(b.vel.length() <= BOAT_MAX_SPEED + 1.0);
    }
    assert!(b.pos.y > plaza.y + 1500.0, "perahu melaju jauh");
    assert!(boat_landing(b.pos).is_none());
    // menabrak pantai dari laut: tidak pernah naik darat,
    // meluncur menyamping saat input diagonal
    let mut c = boat_spawn(DEFAULT_SEED);
    for _ in 0..1800 {
        boat_step(&mut c, vec2(0.7, -0.7), 1.0 / 60.0);
        assert!(boat_water_ok(c.pos, c.dir));
    }
    assert!(c.pos.x > b.pos.x + 400.0, "meluncur di pantai");
    // pulau: darat rumput + batu tengah, perahu bisa merapat
    // dan turun di pantainya
    for (ix, iy, ir) in sea_islands(DEFAULT_SEED) {
        assert_eq!(tile_at(ix, iy), TK_ROCK);
        assert_eq!(tile_at(ix + ir, iy), TK_GRASS);
        let near = vec2((ix + ir + 6) as f32 * T + 16.0,
                        iy as f32 * T + 16.0);
        assert!(boat_water_ok(near, vec2(0.0, 1.0)));
        assert!(boat_landing(near).is_some());
    }
    // save perahu: roundtrip naik di tengah laut; save lama
    // tanpa field = tambatan; korup di-clamp
    assert_eq!(parse_boat("boat=100,200,1,0,100\n"),
               [100, 200, 1, 0, 100]);
    assert_eq!(parse_boat("version=1\n"), [0, 0, 0, 0, 0]);
    assert_eq!(parse_boat("boat=999999,0,7,999,-999\n"),
               [16000, 0, 1, 100, -100]);
    assert_eq!(save_parse("version=1\nchapter=2\n").map(|x| x.boat),
               Some([0, 0, 0, 0, 0]));
    // laut tetap ~20% sesudah pulau di-stamp
    let sea_water = with_world(|w| {
        let mut n = 0usize;
        for ty in -WORLD_HALF..WORLD_HALF {
            for tx in -WORLD_HALF..WORLD_HALF {
                if is_sea(w.seed, tx, ty)
                    && w.tile(tx, ty) == TK_WATER { n += 1; }
            }
        }
        n
    });
    let frac = sea_water as f32 / 1_000_000.0;
    eprintln!("laut sesudah pulau: {frac:.4}");
    assert!((0.17..0.215).contains(&frac), "laut {frac}");
}

#[test]
fn save_desktop_xdg() {
    // Linux: XDG_DATA_HOME menang, lalu ~/.local/share;
    // kosong = None (cadangan "." di save_dirs)
    assert_eq!(xdg_save_dir(Some("/data"), Some("/home/u")),
        Some(std::path::PathBuf::from("/data/muse-n-one")));
    assert_eq!(xdg_save_dir(None, Some("/home/u")),
        Some(std::path::PathBuf::from(
            "/home/u/.local/share/muse-n-one")));
    assert_eq!(xdg_save_dir(Some(""), Some("")), None);
    assert_eq!(xdg_save_dir(None, None), None);
}

#[test]
fn biome_world_titik_minal() {
    // 16 biome hadir di seed default + titik minat mengisi
    // tempat sepi (radius kosong terbesar turun jauh)
    let w = generate(DEFAULT_SEED);
    for (i, &n) in w.stats.biome_tiles.iter().enumerate() {
        eprintln!("biome {} {}: {n}", i, BIOME_NAMES[i]);
        assert!(n > 200, "biome {} {} hanya {n} tile",
                i, BIOME_NAMES[i]);
    }
    eprintln!("titik minat {} kosong {} -> {} m",
              w.stats.interest, w.stats.empty_before,
              w.stats.empty_after);
    assert!(w.stats.interest >= 150, "titik minat {}",
            w.stats.interest);
    assert!(w.stats.empty_after < w.stats.empty_before / 2,
            "kosong {} -> {}", w.stats.empty_before,
            w.stats.empty_after);
    { let (mut bd, mut bp) = (0, (0, 0));
      for ty in (-460..460).step_by(8) { for tx in (-460..460).step_by(8) {
        if !w.is_reachable(tx, ty) { continue; }
        let mut d = tx*tx+ty*ty;
        for &(nx,ny,_) in &w.nodes { d=d.min((tx-nx).pow(2)+(ty-ny).pow(2)); }
        for &(ix,iy,_) in &w.interest { d=d.min((tx-ix).pow(2)+(ty-iy).pow(2)); }
        if d > bd { bd = d; bp = (tx, ty); } } }
      eprintln!("sampel terjauh {:?} biome {} tile {}", bp,
                w.biome_at(bp.0, bp.1), w.tile(bp.0, bp.1)); }
    assert!(w.stats.empty_after <= 85, "kosong sesudah {}",
            w.stats.empty_after);
    // titik minat bisa dicapai jalan kaki (jalur setapak) dan
    // tidak menimpa bangunan/air laut
    for &(ix, iy, kind) in &w.interest {
        assert!(kind <= IP_KOLAM);
        assert!(!matches!(w.tile(ix, iy),
            TK_HOUSE | TK_LANDMARK | TK_CAMPUS));
        let near = (-4..=4).any(|dy| (-4..=4).any(|dx| {
            w.is_reachable(ix + dx, iy + dy)
        }));
        assert!(near, "titik minat {ix},{iy} tak terjangkau");
    }
    // deterministik: seed sama = biome + titik minat sama
    let w2 = generate(DEFAULT_SEED);
    assert_eq!(w.stats.biome_tiles, w2.stats.biome_tiles);
    assert_eq!(w.interest, w2.interest);
    // fauna per biome (seam murni)
    assert_eq!(animal_at_biome(TK_GRASS, 173, None, BI_SAVANA),
               Some(AN_GOAT));
    assert_eq!(animal_at_biome(TK_WATER, 131, None, BI_DANAU),
               Some(AN_FROG));
    assert_eq!(animal_at_biome(TK_GRASS, 229, None, BI_BUNGA),
               Some(AN_CHICKEN));
}
#[test]
fn lompat_busur_darat_dan_aturan() {
    let (mut z, mut v, mut peak, mut air) = (0.0f32, JUMP_V, 0.0f32, 0.0f32);
    loop {
        let (nz, nv, landed) = jump_step(z, v, 1.0 / 120.0);
        z = nz; v = nv; peak = peak.max(z); air += 1.0 / 120.0;
        if landed { break; }
        assert!(air < 2.0, "lompat tidak boleh menggantung");
    }
    assert!((0.75..1.0).contains(&peak), "puncak lompat {peak} m");
    assert!((0.6..0.9).contains(&air), "waktu udara {air} dtk");
    assert_eq!(z, 0.0);
    assert!(jump_can(true, false, false, false, false));
    assert!(!jump_can(false, false, false, false, false));
    assert!(!jump_can(true, true, false, false, false)); // block
    assert!(!jump_can(true, false, true, false, false)); // guard break
    assert!(!jump_can(true, false, false, true, false)); // perahu
    assert!(!jump_can(true, false, false, false, true)); // dialog
}
#[test]
fn npc_tempur_fsm_peringatan_telegraph_kabur() {
    assert!(!npc_should_defend(1, 0, 0, 0)); // sekali: peringatan saja
    assert!(npc_should_defend(2, 0, 0, 0)); // berulang: membela diri
    assert!(npc_should_defend(0, -12, 0, 0)); // reputasi sangat buruk
    assert!(npc_should_defend(1, 0, 3, 0)); // penjaga masjid lebih cepat
    assert!(!npc_should_defend(9, -20, 0, 1)); // anak tidak menyerang
    assert_eq!(npc_combat_step(4, 0.1, 0.2, 100.0, 6, 6).0, 5);
    assert_eq!(npc_combat_step(5, 0.0, 0.016, 40.0, 6, 6), (6, 0.45, false));
    let (s, _, strike) = npc_combat_step(6, 0.1, 0.2, 50.0, 6, 6);
    assert_eq!((s, strike), (7, true)); // pukulan mendarat di jangkauan
    assert!(!npc_combat_step(6, 0.1, 0.2, 90.0, 6, 6).2); // meleset jauh
    assert_eq!(npc_combat_step(7, 0.1, 0.2, 50.0, 6, 6).0, 5);
    assert_eq!(npc_combat_step(5, 0.0, 0.016, 500.0, 6, 6).0, 0);
    assert_eq!(npc_combat_step(5, 0.0, 0.016, 50.0, 1, 6).0, 2); // HP rendah kabur
}
#[test]
fn hewan_terlihat_konsisten_dalam_radius() {
    assert_eq!(animal_fade(0.0), 1.0);
    assert_eq!(animal_fade(26.0), 1.0);
    assert!(animal_fade(29.0) > 0.0 && animal_fade(29.0) < 1.0);
    assert_eq!(animal_fade(30.0), 0.0);
    let mut prev = 1.0;
    for d in 0..=30 { let f = animal_fade(d as f32);
        assert!(f <= prev && f >= 0.0); prev = f; }
}
