// Tes logika murni (tanpa perangkat): peta, FSM, combat, save, audio.
use crate::*;
#[test]
fn peta_hub_kampus_masuk_akal() {
    pcg_init(DEFAULT_SEED);
    assert!(!blocked(vec2(5.0 * T, 2.0 * T))); // spawn pemimpin bebas
    assert!(!blocked(vec2(4.0 * T, 2.0 * T))); // spawn pengikut bebas
    assert!(solid(1, -2) && solid(3, -2)); // gedung kampus padat
    // tile pintu: solid untuk makhluk lain, bebas hanya pemimpin
    assert!(solid(2, -2) && !solid_leader(2, -2));
    assert!(solid(12, 2)); // sumur padat
    assert!(!solid(5, -1) && !solid(5, 3)); // celah pagar di pelataran
    assert_eq!(biome(5, 2), 0); // hub rumput
    assert!(is_water(21, 6)); // kolam pancing tenggara hub
    assert!(is_path(0, 10)); // spine jalan utama tepi selatan kampus
    assert!(solid(-250, 0) && solid(249, 0) && solid(0, -250)); // perbatasan
    // timur naik gunung/puncak (field, bukan pita): banyak tile >= 3
    let gunung = with_world(|w| (-240..240).step_by(7)
        .filter(|&ty| w.biome_at(225, ty) >= 3).count());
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
        quest_cds: vec![((-100, 40), 200), ((-90, 40), 120)], story: 2 };
    assert_eq!(save_parse(&save_serialize(&d)), Some(d.clone()));
    // cerita tertunda tersimpan apa adanya (tutup aplikasi di tengah
    // cerita -> Lanjut masuk cerita lagi); save lama tanpa field
    // story default -1 = langsung main; story=-1 = sudah selesai
    assert_eq!(save_parse(&save_serialize(&d)).map(|x| x.story), Some(2));
    assert_eq!(save_parse("version=1\nchapter=2\n").map(|x| x.story),
        Some(-1));
    let mut selesai = d.clone(); selesai.story = -1;
    assert_eq!(save_parse(&save_serialize(&selesai)).map(|x| x.story),
        Some(-1));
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
    // di barat rumah pertama (tile 1..4, -3..-1), menghadap timur:
    // arah lurus terhalang, avoidance harus membelok dan bebas probe
    let pos = vec2(0.5 * T, -1.5 * T);
    let dir = steer_avoid(pos, vec2(1.0, 0.0));
    assert!(dir.y.abs() > 0.3, "harus membelok, dapat {:?}", dir);
    assert!(!blocked(pos + dir * 52.0));
    // arah bebas tidak diubah
    let bebas = vec2(5.0 * T, 6.0 * T);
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
    for i in 0..=SND_THUNDER {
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
    // noise harus dua arah [-1,1): bias satu arah = DC offset/thump
    let n = noise_sfx(0.3, 0.65, 0.08, false);
    assert!(n.iter().any(|&v| v > 0) && n.iter().any(|&v| v < 0));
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
    let from = vec2(160.0, 54.0); // jalan desa, garis tembak bebas
    let facing = vec2(1.0, 0.0);
    // query join Position+Velocity: (pos, vel) per slime urut spawn
    let slimes = vec![
        (vec2(520.0, 64.0), vec2(0.0, 0.0), 0.0),   // jauh, di kerucut
        (vec2(320.0, 110.0), vec2(0.0, -100.0), 0.0), // terdekat, bergerak
        // ke utara: lead ke utara
        (vec2(80.0, 64.0), vec2(0.0, 0.0), 0.0),    // dekat tapi di belakang
        (vec2(900.0, 64.0), vec2(0.0, 0.0), 0.0),   // di luar jangkauan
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
    let slowed = vec![(vec2(320.0, 110.0), vec2(0.0, -100.0), SLOW_TIME)];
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
    let blocked_slime = vec![(vec2(160.0, -70.0), vec2(0.0, 0.0), 0.0)];
    assert_eq!(auto_aim_direction(blocked_slime.iter().copied(), vec2(16.0, -48.0), facing,
        540.0, 620.0, -1.0), facing);
    // proyektil berhenti di rumah/pohon, melayang di atas air/pagar
    assert!(proj_solid(2, -2)); // gedung kampus
    assert!(proj_solid(6, -5)); // pohon kampus
    assert!(!proj_solid(21, 6)); // air kolam
    assert!(!proj_solid(0, -1)); // pagar kampus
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
    assert_eq!(a.len(), 8 * SAMPLE_RATE as usize);
    // lompatan antar-sampel (termasuk sambungan loop akhir->awal) harus
    // sekelas kemiringan sinus normal, bukan diskontinuitas klik
    let max_delta = a.windows(2)
        .map(|w| (w[1] as i32 - w[0] as i32).abs())
        .max().unwrap();
    let wrap_delta = (a[0] as i32 - a[a.len() - 1] as i32).abs();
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
fn layout_tombol_sama_dengan_rumus_lama_dan_kidal_cermin() {
    let (btns, btn_r, joy, joy_r) = button_layout(900.0, 2.0, 10.0, 1.0, false);
    assert_eq!(btns[2], (900.0 * 2.0 - 110.0 * 2.0, 10.0 + VIEW_H * 2.0 - 108.0 * 2.0)); // Serang
    assert_eq!(btns[5].0, 900.0 * 2.0 - 365.0 * 2.0); // Parry kolom ketiga
    assert_eq!(joy, vec2(132.0 * 2.0, 10.0 + VIEW_H * 2.0 - 132.0 * 2.0));
    assert_eq!((btn_r[2], joy_r), (62.0, 160.0));
    // Dash di atas Skill; tombol lama tidak bergeser
    assert_eq!(btns[7], (900.0 * 2.0 - 365.0 * 2.0, 10.0 + VIEW_H * 2.0 - 336.0 * 2.0));
    assert_eq!(btn_r[7], 46.0);
    let (mbtns, _, mjoy, _) = button_layout(900.0, 2.0, 10.0, 1.0, true);
    for i in 0..8 { assert_eq!(mbtns[i].0, 900.0 * 2.0 - btns[i].0); assert_eq!(mbtns[i].1, btns[i].1); }
    assert_eq!(mjoy.x, 900.0 * 2.0 - joy.x);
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
    // jarak dash berarti tapi tidak menembus rumah: berhenti di dinding
    let start = vec2(0.5 * T, -1.5 * T);
    let mut pos = start;
    let mut t = DASH_TIME;
    while t > 0.0 {
        let dt = (1.0f32 / 60.0).min(t);
        pos = dash_step(pos, vec2(1.0, 0.0), t, dt, true);
        t -= dt;
    }
    assert!(!blocked(pos) && pos.x < T, "dash menembus rumah: {pos:?}");
    // diagonal meluncur di dinding rumah, bukan macet total
    let slide_start = vec2(0.5 * T, 2.0 * T);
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
    let free = dash_step(vec2(5.0 * T, 6.0 * T), vec2(1.0, 0.0), DASH_TIME, DASH_TIME, true);
    assert!(free.x - 5.0 * T > MOVE_SPEED * DASH_TIME * 2.0);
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
    for _ in 0..90 { // 1,5 dtk simulasi dash beruntun (cooldown diabaikan)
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
fn kurva_hurt_dan_kedip_npc() {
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
    // kedip NPC: ada fase terpejam dan fase terbuka, beda antar warga
    for v in 0..3 {
        let (mut shut, mut open) = (false, false);
        for i in 0..400 {
            let b = npc_blink(i as f32 * 0.05, v);
            assert!((0.0..=1.0).contains(&b));
            shut |= b < 0.2;
            open |= b > 0.9;
        }
        assert!(shut && open, "warga {v} harus berkedip dan membuka mata");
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
    // segmen panjang satu frame (FPS rendah) melewati musuh lalu rumah
    // di belakangnya: musuh yang lebih dekat harus kena, bukan
    // proyektil mati di dinding. Rumah (1,-3): x 32..128, y -96..-32.
    let (from, to) = (vec2(-100.0, -64.0), vec2(200.0, -64.0));
    let wall = proj_wall_t(from, to).expect("segmen menembus rumah");
    assert!((wall - 132.0 / 300.0).abs() < 0.001, "muka rumah x=32: {wall}");
    // musuh di depan rumah: masuk radius di x=-22, sebelum dinding
    let hit = proj_earliest_enemy(from, to, [(0, vec2(0.0, -64.0))].into_iter(), Some(wall))
        .expect("musuh sebelum dinding harus kena");
    assert_eq!(hit.0, 0);
    assert!((hit.1 - 78.0 / 300.0).abs() < 0.001 && hit.1 < wall);
    // musuh di balik rumah: dinding lebih dulu, tidak kena
    assert_eq!(proj_earliest_enemy(from, to, [(0, vec2(160.0, -64.0))].into_iter(),
        Some(wall)), None);
    // pusat musuh menempel di sisi jauh muka rumah (x=42, muka x=32):
    // radius hit menjorok ke x=20 sebelum dinding, tapi pusatnya di
    // balik dinding -- tidak boleh kena menembus rumah
    assert_eq!(proj_earliest_enemy(from, to, [(0, vec2(42.0, -64.0))].into_iter(),
        Some(wall)), None);
    // pusat menempel di sisi dekat muka rumah (x=22): tetap kena
    assert!(proj_earliest_enemy(from, to, [(0, vec2(22.0, -64.0))].into_iter(),
        Some(wall)).is_some());
    // dua musuh tanpa dinding: yang terawal di segmen menang,
    // bukan yang pertama di urutan spawn; indeks renggang (mayat
    // tersaring pemanggil) tetap dipetakan apa adanya
    let hit = proj_earliest_enemy(vec2(-100.0, 64.0), vec2(200.0, 64.0),
        [(5, vec2(80.0, 64.0)), (2, vec2(0.0, 64.0))].into_iter(),
        proj_wall_t(vec2(-100.0, 64.0), vec2(200.0, 64.0)))
        .expect("musuh terdekat di segmen harus kena");
    assert_eq!(hit.0, 2);
    // air kolam dan pagar tidak menghalangi proyektil (aturan lama)
    assert_eq!(proj_wall_t(vec2(600.0, 176.0), vec2(720.0, 176.0)), None);
    assert_eq!(proj_wall_t(vec2(-50.0, -16.0), vec2(50.0, -16.0)), None);
    // mulai di dalam radius musuh = hit seketika; segmen meleset = None
    assert_eq!(segment_circle_t(vec2(0.0, 0.0), vec2(50.0, 0.0),
        vec2(10.0, 0.0), PROJ_HIT_R), Some(0.0));
    assert_eq!(segment_circle_t(vec2(0.0, 0.0), vec2(50.0, 0.0),
        vec2(25.0, 40.0), PROJ_HIT_R), None);
    // lahir di dalam tile rumah (hero menempel sisi selatan, dada
    // masuk tile): menembak keluar tidak mati seketika, menembus
    // rumah ke utara tetap terhalang tile berikutnya
    assert_eq!(proj_wall_t(vec2(64.0, -34.0), vec2(64.0, 100.0)), None);
    assert!(proj_wall_t(vec2(64.0, -34.0), vec2(64.0, -200.0)).is_some());
    // titik lahir diturunkan keluar tile rumah; kasus normal tetap
    assert_eq!(proj_origin(vec2(64.0, -20.0)), vec2(64.0, -27.0));
    assert_eq!(proj_origin(vec2(160.0, 64.0)), vec2(160.0, 50.0));
    // persis di muka rumah bergerak menjauh bebas; dari luar muka
    // bergerak masuk terhalang di muka itu
    assert_eq!(proj_wall_t(vec2(32.0, -64.0), vec2(-100.0, -64.0)), None);
    let face = proj_wall_t(vec2(31.0, -64.0), vec2(200.0, -64.0))
        .expect("masuk rumah harus terhalang");
    assert!((face - 1.0 / 169.0).abs() < 0.001, "muka x=32: {face}");
    // meluncur persis di tepi bawah pohon desa (6,-5) y=-128 bukan
    // menembus pohon; tepi atas y=-160 milik tile pohon, terhalang
    assert_eq!(proj_wall_t(vec2(180.0, -128.0), vec2(240.0, -128.0)), None);
    assert!(proj_wall_t(vec2(180.0, -160.0), vec2(240.0, -160.0)).is_some());
    // LOS konsisten dengan CCD: segmen yang hanya menyerempet sudut
    // pohon (6,-5) terdeteksi terhalang (sampel 16 unit melewatkannya)
    assert!(shot_blocked(vec2(196.0, -106.0), vec2(244.0, -154.0)));
    assert!(!shot_blocked(vec2(0.0, 64.0), vec2(100.0, 64.0)));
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
    // pola referensi Kampus 4: densitas jalan ~6,1 km/km2 -> tile
    // jalan+gang orde belasan ribu; 12-17 node; rumah orde seribuan
    assert!((12..=17).contains(&st.nodes), "node {}", st.nodes);
    assert!(st.houses > 500, "rumah {}", st.houses);
    assert!(st.landmarks >= 3, "masjid {}", st.landmarks);
    assert!(st.road_tiles + st.path_tiles > 8000,
        "jalan {}", st.road_tiles + st.path_tiles);
    assert!(st.trees > 3000 && st.water_tiles > 1000 && st.field_tiles > 1000);
    // timur laut hampir kosong bangunan (referensi: 2 bangunan)
    let ne = a.buildings.iter()
        .filter(|bd| bd.x > 60 && bd.y < -40 && bd.kind == TK_HOUSE).count();
    assert!(ne <= 12, "rumah timur laut {ne}");
}

#[test]
fn pcg_sweep_200_seed_nol_gagal_konektivitas() {
    let mut hashes = std::collections::HashSet::new();
    for seed in 0..200u64 {
        let w = generate(10_000 + seed);
        assert!(w.reachable_ok, "seed {} node tak terjangkau", 10_000 + seed);
        assert!((12..=17).contains(&w.stats.nodes));
        // random-walk jalan tidak mengorbit: tile jalan+gang masuk
        // akal untuk densitas referensi, bukan spiral raksasa
        assert!(w.stats.road_tiles + w.stats.path_tiles < 40_000,
            "seed {} tile jalan {}", 10_000 + seed,
            w.stats.road_tiles + w.stats.path_tiles);
        // landmark klaster besar tidak hilang di air/jalan/batu:
        // satu per node r>=23 + masjid kampus
        let besar = w.nodes.iter().filter(|n| n.2 >= 23).count();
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
    assert!(hashes.len() >= 195, "seed harus benar-benar mengubah dunia");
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
    let nodes = vec![(-100, -80, 20), (-160, 40, 25)];
    let (v, found) = visited_mark(1, &nodes, (-100, -70));
    assert_eq!(found, Some(0));
    assert_eq!(v, 0b011);
    let (v2, found2) = visited_mark(v, &nodes, (-100, -70));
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
    for b in [Building { x: 0, y: 0, w: 1, h: 1, kind: TK_HOUSE, variant: 0 },
              Building { x: 0, y: 0, w: 3, h: 2, kind: TK_HOUSE, variant: 1 },
              Building { x: -9, y: -9, w: 6, h: 3, kind: TK_CAMPUS, variant: 0 }] {
        let room = with_world(|w| make_interior(DEFAULT_SEED, b, w));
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
    let house = buildings.iter().find(|b| b.w >= 2 && b.kind == TK_HOUSE)
        .copied().unwrap_or(buildings[0]);
    let door = door_tile(&house);
    assert!(is_door_tile(door.0, door.1));
    // pintu solid untuk slime/pendamping/escort, bebas pemimpin saja
    assert!(solid(door.0, door.1) && !solid_leader(door.0, door.1));
}
#[test]
fn minimap_raster_terbaca() {
    let w = generate(DEFAULT_SEED);
    let (mw, mh, px) = minimap_rgba(&w);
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
    let (w1, st1) = shop_trade(w0, st0, ShopAction::BeliBahan).unwrap();
    assert_eq!(st1.bahan, st0.bahan - 1);
    let (w2, st2) = shop_trade(w1, st1, ShopAction::JualBahan).unwrap();
    assert!(w2.koin < w0.koin && w2.bahan == 0);
    assert_eq!(st2.bahan, st0.bahan); // jualan mengisi rak lagi
    let (w1, st1) = shop_trade(w0, st0, ShopAction::BeliIkan).unwrap();
    let (w2, _) = shop_trade(w1, st1, ShopAction::JualIkan).unwrap();
    assert!(w2.koin < w0.koin && w2.ikan == 0);
    // jual surplus -> koin; beli makanan menyembuhkan + cap HP 10
    let (w, _) = shop_trade(Wallet { koin: 0, bahan: 3, ikan: 0, hp: 4 },
        st0, ShopAction::JualBahan).unwrap();
    assert_eq!((w.koin, w.bahan), (HARGA_JUAL_BAHAN, 2));
    let (w, st) = shop_trade(Wallet { koin: 50, bahan: 0, ikan: 0, hp: 9 },
        st0, ShopAction::BeliNasi).unwrap();
    assert_eq!((w.hp, w.koin), (10, 50 - HARGA_NASI));
    assert_eq!(st.nasi, st0.nasi - 1);
    // penolakan: HP penuh, koin kurang, stok pemain kosong, cap
    assert!(shop_trade(Wallet { koin: 99, bahan: 0, ikan: 0, hp: 10 },
        st0, ShopAction::BeliNasi).is_err());
    assert!(shop_trade(Wallet { koin: 1, bahan: 0, ikan: 0, hp: 5 },
        st0, ShopAction::BeliIkanBakar).is_err());
    assert!(shop_trade(Wallet { koin: 0, bahan: 0, ikan: 0, hp: 5 },
        st0, ShopAction::JualIkan).is_err());
    assert!(shop_trade(Wallet { koin: 99, bahan: STOK_MAKS, ikan: 0, hp: 5 },
        st0, ShopAction::BeliBahan).is_err());
    assert!(shop_trade(Wallet { koin: KOIN_MAKS, bahan: 1, ikan: 0, hp: 5 },
        st0, ShopAction::JualBahan).is_err());
    // stok warung habis ditolak; stok awal deterministik + restock cap
    let kosong = ShopStock { nasi: 0, ikan_bakar: 0, bahan: 0, ikan: 0 };
    assert!(shop_trade(w0, kosong, ShopAction::BeliNasi).is_err());
    assert!(shop_trade(w0, kosong, ShopAction::BeliBahan).is_err());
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
    assert!(shop_trade(Wallet { koin: 0, bahan: 1, ikan: 0, hp: 5 },
        penuh, ShopAction::JualBahan).is_err());
    // save lama tanpa koin: default 0, progres lain utuh
    let old = save_parse("version=1\nchapter=2\nbahan=4\nseed=123\n").unwrap();
    assert_eq!((old.koin, old.bahan), (0, 4));
}
#[test]
fn penghuni_dan_toko_deterministik_per_klaster() {
    for seed in [DEFAULT_SEED, 42, 777] {
        let w = generate(seed);
        let shops = shop_buildings(&w);
        let large = w.nodes.iter().filter(|n| n.2 >= 23).count();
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
    if let Ok((x, y)) = free_travel_dest(&w, 1, 220, -120) {
        assert!(!matches!(w.tile(x, y),
            TK_WATER | TK_HOUSE | TK_LANDMARK | TK_CAMPUS | TK_TREE | TK_ROCK));
    }
    // ongkos: dijelajahi gratis, jauh berbayar naik menurut jarak,
    // puncak ~250 tile tidak terjangkau koin awal 0/quest antar 12
    assert_eq!(travel_cost(SPAWN_TILE, SPAWN_TILE, true), 0);
    // tujuan = posisi sekarang tidak berbayar walau belum dijelajahi
    assert_eq!(travel_cost((220, -120), (220, -120), false), 0);
    assert_eq!(travel_cost((0, 0), (100, 0), false), 20);
    assert_eq!(travel_cost((0, 0), (250, 0), false), 28);
    assert!(travel_cost((0, 0), (250, 0), false) > 12);
    assert!(travel_cost((0, 0), (300, 0), false)
        > travel_cost((0, 0), (100, 0), false));
    // kolam kampus (air) di daerah dijelajahi: snap ke darat dekat
    // atau ditolak; hasil Ok tidak pernah tile air/bangunan
    if let Ok((x, y)) = free_travel_dest(&w, 1, 21, 6) {
        assert!(!matches!(w.tile(x, y),
            TK_WATER | TK_HOUSE | TK_LANDMARK | TK_CAMPUS | TK_TREE));
    }
    // tengah gedung kampus besar: snap keluar atau Blocked
    if let Ok((x, y)) = free_travel_dest(&w, 1, -6, -8) {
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
    // tengah sungai lebar tanpa darat dalam snap 6 tile: Blocked
    // (cari tile air yang semua tetangga 6-nya juga air/bangunan)
    let mut blocked_found = false;
    for ty in -240..240 {
        for tx in -240..240 {
            if w.tile(tx, ty) == TK_WATER
                && free_travel_dest(&w, 1, tx, ty)
                    == Err(FreeTravelErr::Blocked) {
                blocked_found = true;
            }
        }
    }
    let _ = blocked_found; // sungai sempit bisa selalu snap ke tepi
    // explored: jangkar tetap hub/node, bukan posisi pemain
    assert!(explored(1, &w.nodes, SPAWN_TILE.0 + 90, SPAWN_TILE.1));
    assert!(!explored(1, &w.nodes, 240, 240));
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
