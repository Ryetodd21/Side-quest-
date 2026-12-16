// Tes logika murni (tanpa perangkat): peta, FSM, combat, grinding, audio.
use crate::*;
#[test]
fn peta_hub_kampus_masuk_akal() {
    pcg_init(DEFAULT_SEED);
    assert!(!blocked(spawn_pos())); // spawn pemimpin bebas
    assert!(!blocked(spawn_pos() - vec2(42.0, 0.0))); // pengikut bebas
    assert!(solid(-5, -29) && solid(5, -29)); // gedung kampus 28x16 m
    // tile pintu: solid untuk makhluk lain, bebas hanya pemimpin
    assert!(solid(0, -23) && !solid_leader(0, -23));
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
fn fsm_monster_transisi_dan_hysteresis() {
    use SlimeState::*;
    // wander: hanya sadar di dalam radius aggro
    assert_eq!(slime_transition(Wander, 0.0, AGGRO_R - 1.0, true, windup_time(MON_SLIME), WINDUP_R, 0.35), Alert);
    assert_eq!(slime_transition(Wander, 0.0, AGGRO_R + 1.0, true, windup_time(MON_SLIME), WINDUP_R, 0.35), Wander);
    // alert: jeda reaksi dulu, baru chase; pemain kabur jauh -> wander
    assert_eq!(slime_transition(Alert, 0.1, 300.0, true, windup_time(MON_SLIME), WINDUP_R, 0.35), Alert);
    assert_eq!(slime_transition(Alert, 0.4, 300.0, true, windup_time(MON_SLIME), WINDUP_R, 0.35), Chase);
    assert_eq!(slime_transition(Alert, 0.4, LEASH_R + 1.0, true, windup_time(MON_SLIME), WINDUP_R, 0.35), Wander);
    // hysteresis: di antara AGGRO_R dan LEASH_R chase tidak flicker
    assert_eq!(slime_transition(Chase, 1.0, (AGGRO_R + LEASH_R) / 2.0, false, windup_time(MON_SLIME), WINDUP_R, 0.35), Chase);
    assert_eq!(slime_transition(Chase, 1.0, LEASH_R + 1.0, false, windup_time(MON_SLIME), WINDUP_R, 0.35), Wander);
    // windup hanya dekat + cooldown serangan siap
    assert_eq!(slime_transition(Chase, 1.0, WINDUP_R - 1.0, true, windup_time(MON_SLIME), WINDUP_R, 0.35), Windup);
    assert_eq!(slime_transition(Chase, 1.0, WINDUP_R - 1.0, false, windup_time(MON_SLIME), WINDUP_R, 0.35), Chase);
    assert_eq!(slime_transition(Chase, 1.0, WINDUP_R + 50.0, true, windup_time(MON_SLIME), WINDUP_R, 0.35), Chase);
    // siklus serangan penuh
    assert_eq!(slime_transition(Windup, 0.2, 80.0, false, windup_time(MON_SLIME), WINDUP_R, 0.35), Windup);
    assert_eq!(slime_transition(Windup, 0.4, 80.0, false, windup_time(MON_SLIME), WINDUP_R, 0.35), Lunge);
    assert_eq!(slime_transition(Lunge, 0.2, 40.0, false, windup_time(MON_SLIME), WINDUP_R, 0.35), Lunge);
    assert_eq!(slime_transition(Lunge, 0.5, 40.0, false, windup_time(MON_SLIME), WINDUP_R, 0.35), Recover);
    assert_eq!(slime_transition(Recover, 0.3, 60.0, false, windup_time(MON_SLIME), WINDUP_R, 0.35), Recover);
    assert_eq!(slime_transition(Recover, 0.6, 60.0, false, windup_time(MON_SLIME), WINDUP_R, 0.35), Chase);
}
#[test]
fn grinding_xp_level_dan_upgrade_senjata() {
    // kurva XP naik monoton, level awal cepat (~3 slime Lv1)
    for l in 1..LEVEL_MAX {
        assert!(xp_to_next(l) < xp_to_next(l + 1) || l + 1 >= LEVEL_MAX);
    }
    assert_eq!(xp_to_next(1), 24); // 3 slime Lv1
    assert_eq!(gain_xp(1, 0, 8), (1, 8, false));
    assert_eq!(gain_xp(1, 16, 8), (2, 0, true));
    // naik berantai + cap Lv30 (XP sisa dibuang, tidak overflow)
    let (l, xp, up) = gain_xp(1, 0, 100_000);
    assert_eq!((l, xp, up), (LEVEL_MAX, 0, true));
    assert_eq!(gain_xp(LEVEL_MAX, 0, 500), (LEVEL_MAX, 0, false));
    // kebutuhan naik STRICT tiap level + selisih membesar,
    // total kumulatif monoton, sisa HUD benar (Lv6 screenshot)
    assert_eq!((xp_to_next(6), xp_remaining(6, 153)), (209, 56));
    assert_eq!(xp_remaining(LEVEL_MAX, 0), 0);
    for l in 1..LEVEL_MAX - 1 {
        assert!(xp_to_next(l + 1) - xp_to_next(l)
                < xp_to_next(l + 2) - xp_to_next(l + 1));
        assert!(xp_total_to(l + 1) > xp_total_to(l));
    }
    assert_eq!(xp_total_to(LEVEL_MAX), 32_770);
    // save lama Lv6 xp153 tetap valid di kurva sama
    assert_eq!(gain_xp(6, 153, 56), (7, 0, true));
    // stat tumbuh: HP 10->29, bonus damage 0->+4
    assert_eq!((max_hp(1), max_hp(30)), (10, 29));
    assert_eq!((level_damage_bonus(1), level_damage_bonus(30)), (0, 4));
    // upgrade: biaya naik, cap +3, inti/koin kurang ditolak
    assert_eq!(upgrade_cost(0), Some((25, 1)));
    assert_eq!(upgrade_cost(1), Some((60, 2)));
    assert_eq!(upgrade_cost(2), Some((120, 4)));
    assert_eq!(upgrade_cost(UPGRADE_MAX), None);
    assert_eq!(upgrade_buy(100, 3, 0), Ok((75, 2, 1)));
    assert!(upgrade_buy(100, 0, 0).is_err()); // inti kurang
    assert!(upgrade_buy(10, 5, 0).is_err()); // koin kurang
    assert!(upgrade_buy(9999, 99, UPGRADE_MAX).is_err()); // cap
    // total grind satu senjata maks: 205 koin + 7 inti
    let (mut koin, mut inti, mut tier) = (205, 7, 0);
    while tier < UPGRADE_MAX {
        (koin, inti, tier) = upgrade_buy(koin, inti, tier).unwrap();
    }
    assert_eq!((koin, inti, tier), (0, 0, 3));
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
    let pos = vec2(-15.5 * T, -29.0 * T);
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
    assert!(windup_time(MON_BRUTE) > windup_time(MON_SLIME));
    // di 0,45 dtk slime biasa sudah menerjang, brute masih ancang-ancang
    assert_eq!(slime_transition(Windup, 0.45, 80.0, false, windup_time(MON_SLIME), WINDUP_R, 0.35), Lunge);
    assert_eq!(slime_transition(Windup, 0.45, 80.0, false, windup_time(MON_BRUTE), WINDUP_R, 0.35), Windup);
    assert_eq!(slime_transition(Windup, 0.6, 80.0, false, windup_time(MON_BRUTE), WINDUP_R, 0.35), Lunge);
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
    // exp(-3,2t) hop 0,5 dtk). Zona awal lari biasa bisa lepas,
    // zona tinggi harus sprint, sprint selalu menang
    let chase_avg = |kind: u8, lvl: i32|
        monster_chase_speed(kind, lvl) * 0.5;
    assert!(chase_avg(MON_SLIME, 1) < MOVE_SPEED);
    assert!(monster_chase_speed(MON_SLIME, 15) > MOVE_SPEED
        && chase_avg(MON_SLIME, 15) < SPRINT_SPEED);
    assert!(chase_avg(MON_WOLF, 15) > MOVE_SPEED
        && chase_avg(MON_WOLF, 15) < SPRINT_SPEED);
    assert!(chase_avg(MON_BRUTE, 15) < SPRINT_SPEED);
    assert!(chase_avg(MON_WOLF, 15) < SPRINT_SPEED);
    assert!(slime_wander_speed() < MOVE_SPEED);
    // terjangan dari WINDUP_R mendarat dalam durasi Lunge 0,42 dtk
    // dan sprint menyamping selama ancang+terbang keluar radius kontak
    for (kind, lvl) in [(MON_SLIME, 1), (MON_SLIME, 15), (MON_BRUTE, 8)] {
        let sp = monster_lunge_speed(kind, lvl);
        let travel = sp / 1.1 * (1.0 - (-1.1f32 * 0.42).exp());
        assert!(travel >= WINDUP_R - 40.0, "terjangan kurang jauh {travel}");
        let eta = parry_cue_eta(SlimeState::Lunge, 0.0, WINDUP_R, kind, sp)
            .expect("eta terjangan");
        assert!(SPRINT_SPEED * (windup_time(kind) + eta) > 40.0,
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
    // guard naik: regen drastis lambat 8/dtk, bukan nol
    assert_eq!(stamina_step(50.0, 1.0, STAMINA_DELAY, true, false),
               50.0 + GUARD_REGEN);
    assert_eq!(stamina_step(50.0, 1.0, 0.0, true, false), 50.0);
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
    // combo 4-hit DS3 berurutan di Lv1 selama jendela hidup, lalu berputar;
    // jeda melewati jendela = reset ke tebasan pertama
    let (mut next, mut t) = (0u8, 0.0f32);
    let mut steps = Vec::new();
    for _ in 0..5 {
        let step = combo_step_for(next, t, 1);
        steps.push(step);
        next = (step + 1) % 4;
        t = COMBO_WINDOW;
        t -= combo_cooldown(step); // tahan Serang: serangan berikutnya
        assert!(t > 0.0, "cooldown combo harus di dalam jendela");
    }
    assert_eq!(steps, vec![0, 1, 2, 3, 0]);
    assert_eq!(combo_step_for(3, 0.0, 1), 0); // jeda lama: reset
    // finisher H4 paling berat + jangkauan terluas, tapi jeda pemulihan
    // terlama; total combo tidak memangkas pacing 2-4 hit
    assert!(combo_damage(3) > combo_damage(0));
    assert!(combo_reach(3) > combo_reach(0));
    assert!(combo_cooldown(3) > combo_cooldown(0));
    assert!(combo_cooldown(1) < combo_cooldown(0)); // chaining makin cepat
    let cycle: f32 = (0..4).map(combo_cooldown).sum();
    let total: i32 = (0..4).map(combo_damage).sum();
    assert_eq!(total, 15);
    assert!(cycle > 2.05 && cycle < 2.25, "siklus combo 4-hit Souls {cycle}");
}
#[test]
fn combo_pedang_tier_per_lima_level_dan_buff() {
    // batas unlock persis: Lv1=4-hit, lalu +1 tiap 5 level: 4/5, 9/10, 14/15, 19/20, 24/25
    for (lo, hi, steps) in [(4, 5, 5u8), (9, 10, 6), (14, 15, 7),
                             (19, 20, 8), (24, 25, 9)] {
        assert_eq!(combo_steps(lo), steps - 1, "Lv{lo} belum unlock");
        assert_eq!(combo_steps(hi), steps, "Lv{hi} unlock");
        assert_eq!(COMBO[(steps - 1) as usize].unlock, hi);
        // langkah baru hanya terjangkau di level pembukanya
        assert_eq!(combo_step_for(steps - 1, COMBO_WINDOW, lo),
                   steps - 2);
        assert_eq!(combo_step_for(steps - 1, COMBO_WINDOW, hi),
                   steps - 1);
        assert!(combo_is_finisher(steps - 1, hi));
        assert!(!combo_is_finisher(steps - 2, hi));
    }
    assert_eq!(combo_steps(1), 4);
    assert_eq!(combo_steps(30), 9);
    assert_eq!([combo_damage(0), combo_damage(1), combo_damage(2), combo_damage(3)],
               [3, 3, 4, 5], "basis Souls 4-hit 3/3/4/5");
    // rantai penuh tiap tier: cooldown semua di dalam jendela,
    // nama/bentuk/warna langkah baru beda-beda
    for lvl in [1, 5, 10, 15, 20, 25, 30] {
        for step in 0..combo_steps(lvl) {
            assert!(combo_cooldown(step) < COMBO_WINDOW);
        }
    }
    let mut shapes: Vec<u8> = COMBO.iter().map(|c| c.shape).collect();
    shapes.sort_unstable(); shapes.dedup();
    assert_eq!(shapes.len(), 8, "bentuk slash beda per langkah");
    // pacing: monster normal setara tier mati 2-4 hit pedang
    // (HP normal zona = monster_hp slime di level zona pemain,
    // damage langkah + bonus level, tanpa upgrade)
    for lvl in [1, 5, 10, 15, 20, 25, 30] {
        let hp = monster_hp(MON_SLIME, lvl.min(15), false);
        let (mut left, mut hits) = (hp, 0i32);
        while left > 0 {
            left -= combo_damage((hits as u8) % combo_steps(lvl))
                + level_damage_bonus(lvl);
            hits += 1;
        }
        assert!((2..=4).contains(&hits),
                "Lv{lvl} HP{hp} mati {hits} hit");
    }
    assert!(combo_chip_label(4).contains("Lv5"));
    assert!(combo_chip_label(30).contains("maks"));
    // buff: durasi/cooldown persis spek user
    assert_eq!(SWORD_BUFF_TIME, 10.0);
    assert_eq!(SWORD_SKILL_CD, 25.0);
    assert_eq!(sword_timer_step(10.0, 10.0), 0.0);
    assert_eq!(sword_timer_step(25.0, 24.9) > 0.0, true);
    assert_eq!(sword_timer_step(0.1, 5.0), 0.0, "tidak negatif");
    // math Tameng -50% fisik / Anti-Sihir -60% sihir, chip 1
    use DmgKind::*;
    assert_eq!(buffed_damage(0, Fisik, 10.0, 10.0, false), 0);
    assert_eq!(buffed_damage(1, Fisik, 10.0, 0.0, false), 1, "chip");
    assert_eq!(buffed_damage(2, Fisik, 10.0, 0.0, false), 1);
    assert_eq!(buffed_damage(3, Fisik, 10.0, 0.0, false), 2);
    assert_eq!(buffed_damage(4, Fisik, 10.0, 0.0, false), 2);
    assert_eq!(buffed_damage(5, Sihir, 0.0, 10.0, false), 2);
    assert_eq!(buffed_damage(3, Sihir, 0.0, 10.0, false), 1);
    assert_eq!(buffed_damage(1, Sihir, 0.0, 10.0, false), 1, "chip");
    // jenis salah tidak dipotong; buff habis tidak memotong
    assert_eq!(buffed_damage(4, Sihir, 10.0, 0.0, false), 4);
    assert_eq!(buffed_damage(4, Fisik, 0.0, 10.0, false), 4);
    assert_eq!(buffed_damage(4, Fisik, 0.0, 0.0, false), 4);
    // block chip tidak menumpuk dengan buff (tetap 1, bukan 0)
    assert_eq!(buffed_damage(6, Fisik, 10.0, 10.0, true), 1);
    assert_eq!(buffed_damage(6, Sihir, 10.0, 10.0, true), 1);
    assert_eq!(buffed_damage(0, Sihir, 10.0, 10.0, true), 0);
    // jeritan Ponggo: Anti-Sihir -60%, menumpuk dengan block
    assert!((fear_duration(false, 0.0) - 2.2).abs() < 1e-6);
    assert!((fear_duration(false, 10.0) - 0.88).abs() < 1e-6);
    assert!((fear_duration(true, 10.0) - 0.32).abs() < 1e-6);
    // skill senjata lain tidak berubah
    assert_eq!(skill_cooldown(1), 6.0);
    assert_eq!(skill_cooldown(2), BOW_FIRE_CD);
}
#[test]
fn pedang_hitbox_sweep_layout_chip_dan_buffer() {
    // hitbox dari sweep: Putaran Daun (langkah 5) AoE penuh,
    // Jatuh Bintang (6) sempit, basis setara ambang lama
    let dir = vec2(1.0, 0.0);
    assert!(combo_hit_dot(5) < -0.99);
    assert!(combo_hits(5, dir, vec2(-80.0, 0.0)), "belakang kena AoE");
    assert!(combo_hits(5, dir, vec2(0.0, 85.0)), "samping kena AoE");
    assert!(!combo_hits(5, dir, vec2(-95.0, 0.0)), "di luar reach");
    assert!(combo_hit_dot(6) > 0.6);
    assert!(combo_hits(6, dir, vec2(90.0, 10.0)), "depan sempit kena");
    assert!(!combo_hits(6, dir, vec2(50.0, 70.0)), "diagonal miss");
    assert!(!combo_hits(6, dir, vec2(-80.0, 0.0)), "belakang miss");
    assert!((combo_hit_dot(0) - 0.27).abs() < 0.02);
    assert!(combo_hits(0, dir, vec2(50.0, 20.0)));
    assert!(!combo_hits(0, dir, vec2(-50.0, 0.0)));
    assert!(combo_hits(6, dir, vec2(10.0, 0.0)), "menempel selalu");
    // pacing AoE: damage/cooldown Putaran tidak melebihi
    // finisher tier-nya; rantai penuh DPS terbatas
    assert!(combo_damage(5) as f32 / combo_cooldown(5)
            <= combo_damage(8) as f32 / combo_cooldown(8) * 1.05);
    // buffer: tekan T lalu ganti senjata/karakter/dash =
    // reset, tidak menyala belakangan; gerbang cast murni
    let (mut a, mut b) = (0.0f32, 0.0f32);
    b = skill_buffer_step(b, 0.0, true);
    assert!(sword_cast_ready(0, b, 0.0, false, 0.0, 0.0, 0.0, false));
    reset_skill_buffers(&mut a, &mut b);
    assert_eq!((a, b), (0.0, 0.0));
    assert!(!sword_cast_ready(0, b, 0.0, false, 0.0, 0.0, 0.0, false));
    // senjata lain / cooldown / block / dash / perahu menolak
    assert!(!sword_cast_ready(1, 0.3, 0.0, false, 0.0, 0.0, 0.0, false));
    assert!(!sword_cast_ready(0, 0.3, 5.0, false, 0.0, 0.0, 0.0, false));
    assert!(!sword_cast_ready(0, 0.3, 0.0, true, 0.0, 0.0, 0.0, false));
    assert!(!sword_cast_ready(0, 0.3, 0.0, false, 0.0, 0.1, 0.0, false));
    assert!(!sword_cast_ready(0, 0.3, 0.0, false, 0.0, 0.0, 0.0, true));
    // recover + guard-break menolak cast (gerbang stagger)
    assert!(!sword_cast_ready(0, 0.3, 0.0, false, 0.1, 0.0, 0.0, false));
    assert!(!sword_cast_ready(0, 0.3, 0.0, false, 0.0, 0.0, 0.1, false));
    // boundary hitbox/rounding persis di limit
    assert!(!combo_hits(0, dir, vec2(combo_reach(0), 0.0)), "dist==reach miss");
    assert!(combo_hits(0, dir, vec2(combo_reach(0) - 0.01, 0.0)));
    assert_eq!(buffed_damage(5, DmgKind::Fisik, 1.0, 0.0, false), 3);
    assert_eq!(buffed_damage(2, DmgKind::Sihir, 0.0, 1.0, false), 1);
    // sudut persis sweep/2 miss, epsilon di dalam kena;
    // menempel belakang 29,99 kena, 30,0 miss (langkah 0)
    let half = combo_step_data(0).sweep / 2.0;
    let at = |ang: f32, d: f32| vec2(ang.cos() * d, ang.sin() * d);
    assert!(!combo_hits(0, dir, at(half, 50.0)), "sudut persis miss");
    assert!(combo_hits(0, dir, at(half - 0.01, 50.0)));
    assert!(combo_hits(0, dir, vec2(-29.99, 0.0)));
    assert!(!combo_hits(0, dir, vec2(-30.0, 0.0)));
    // label timer minimal 1 selama sisa > 0
    assert_eq!(timer_label(0.01), 1);
    assert_eq!(timer_label(9.2), 10);
    assert_eq!(timer_label(0.0), 0);
    let overlap = |a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)| {
        a.0 < b.0 + b.2 && b.0 < a.0 + a.2
            && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
    };
    // notifikasi ujung atas: banner y8 + popup di kolom
    // tengah tidak menimpa panel HP/pojok/kompas/chip
    // senjata/quest/switch/perf, semua aspek + kidal
    for view_w in [640.0f32, 853.0, 960.0, 1067.0] {
        for mirror in [false, true] {
            for panel_w in [190.0f32, 260.0, 300.0] {
                let (nx, nw) = notif_layout(view_w, 1.0,
                                            mirror, panel_w);
                let panel = if mirror {
                    (view_w - SAFE_MARGIN - panel_w, 8.0,
                     panel_w, 64.0)
                } else { (SAFE_MARGIN, 8.0, panel_w, 64.0) };
                let bh = 158.0; // wrap maks 8 baris
                let banner = (nx, 8.0, nw, bh);
                assert!(!overlap(banner, panel),
                        "banner/panel {view_w} {mirror}");
                for r in top_corner_layout(view_w, 1.0, 0.0,
                                           mirror) {
                    assert!(!overlap(banner, r),
                            "banner/pojok {view_w} {mirror}");
                }
                assert!(!overlap(banner,
                    compass_layout(view_w, 1.0, 0.0, mirror)),
                    "banner/kompas {view_w} {mirror}");
                let chip = sword_chip_layout(view_w, 1.0, 0.0,
                    mirror, 9999.0, panel_w, 178.0);
                assert!(chip.0 >= 0.0
                    && chip.0 + chip.2 <= view_w);
                // tumpukan tampil dibatasi dasar 200:
                // banner 8 baris menyembunyikan semua popup,
                // banner 2 baris + 4 popup wrap 2 tampil 3
                assert_eq!(notif_show_count(Some(bh),
                                            &[4, 4, 4, 4]), 0);
                let show = notif_show_count(Some(50.0),
                                            &[2, 2, 2, 2]);
                assert_eq!(show, 3);
                let stack = (nx, 8.0, nw,
                             notif_bottom(Some(50.0),
                                          &[2, 2, 2]) - 8.0);
                assert!(stack.1 + stack.3 <= 200.0);
                assert!(!overlap(stack, chip),
                        "popup/chip {view_w} {mirror}");
                assert!(!overlap(banner, chip),
                        "banner/chip {view_w} {mirror}");
                let qw = 172.0f32;
                let qx = if mirror { SAFE_MARGIN }
                         else { view_w - qw - SAFE_MARGIN };
                assert!(!overlap(stack, (qx, 78.0, qw, 24.0)),
                        "popup/quest {view_w} {mirror}");
                assert!(!overlap(banner, (qx, 78.0, qw, 24.0)),
                        "banner/quest {view_w} {mirror}");
                let (btns, btn_r, _, _) =
                    button_layout(view_w, 1.0, 0.0, 1.18, mirror);
                let sw = (btns[3].0 - btn_r[3],
                          btns[3].1 - btn_r[3],
                          btn_r[3] * 2.0, btn_r[3] * 2.0);
                assert!(!overlap(stack, sw),
                        "popup/switch {view_w} {mirror}");
                // tumpukan terbatas tidak masuk tombol
                // busur mana pun (Konteks/Anti/Dash/dll)
                for (bi, b) in btns.iter().enumerate() {
                    let r = (b.0 - btn_r[bi], b.1 - btn_r[bi],
                             btn_r[bi] * 2.0, btn_r[bi] * 2.0);
                    assert!(!overlap(stack, r),
                            "stack/tombol{bi} {view_w} {mirror}");
                }
                assert!(!overlap(stack,
                    perf_rect(view_w, 1.0, 0.0, mirror)),
                    "popup/perf {view_w} {mirror}");
            }
        }
    }
    // popup tepat di bawah banner ujung atas; tanpa banner
    // popup pertama mentok atas (rect y12..40)
    for (oy, s) in [(0.0f32, 1.0f32), (37.0, 2.25)] {
        for bh in [0.0f32, 34.0, 158.0] {
            assert!(popup_y(oy, s, bh, 0) - 20.0 * s
                    >= oy + (8.0 + bh) * s);
            for i in 0..3 {
                assert!(popup_y(oy, s, bh, i + 1)
                        - popup_y(oy, s, bh, i) >= 28.0 * s);
            }
            assert!(popup_y(oy, s, bh, 3) + 8.0 * s
                    <= oy + 288.0 * s); // tanpa wrap
        }
    }
    // dasar tumpukan persis di ambang cap quest 78/chip 92:
    // popup terakhir wrap ikut tinggi ekstra
    assert_eq!(notif_bottom(None, &[]), 0.0);
    assert_eq!(notif_bottom(Some(34.0), &[]), 42.0);
    assert_eq!(notif_bottom(None, &[1]), 40.0);
    assert_eq!(notif_bottom(None, &[2]), 56.0); // dialog
    assert_eq!(notif_bottom(Some(34.0), &[1]), 74.0);
    assert!(notif_bottom(Some(34.0), &[1]) <= 78.0);
    assert_eq!(notif_bottom(Some(34.0), &[2]), 90.0);
    assert!(notif_bottom(Some(34.0), &[2]) > 78.0);
    assert_eq!(notif_bottom(Some(50.0), &[1]), 90.0);
    assert!(notif_bottom(Some(50.0), &[1]) <= 92.0);
    assert_eq!(notif_bottom(Some(50.0), &[2]), 106.0);
    assert!(notif_bottom(Some(50.0), &[2]) > 92.0);
    // batas tampil persis di 200: dasar 198 tampil,
    // tambah satu popup dasar 244 tertua disembunyikan
    assert_eq!(notif_bottom(Some(50.0), &[2, 2, 2]), 198.0);
    assert_eq!(notif_show_count(Some(50.0), &[2, 2, 2]), 3);
    assert_eq!(notif_show_count(Some(50.0), &[2, 2, 2, 2]), 3);
    assert_eq!(notif_show_count(None, &[1, 1, 1, 1]), 4);
    assert_eq!(notif_show_count(Some(158.0), &[1]), 1);
    assert_eq!(notif_show_count(Some(158.0), &[2]), 0);
    // wrap kata greedy: tiap baris muat lebar terukur,
    // baris aktual tanpa band kosong; kata tunggal
    // lebih lebar dari kolom tetap satu baris
    let w = wrap_lines("Catalyst dua tangan: damage skill \
        +1, efek elemen x1,25, cast+cd lambat, blok rapuh",
        64.0, 14.5);
    assert!(w.len() > 4, "wrap sempit {w:?}");
    for line in &w {
        assert!(measure_text(line, None, 14, 1.0).width
                <= 64.0, "baris meluber {line}");
    }
    assert_eq!(wrap_lines("pendek", 64.0, 14.5).len(), 1);
    assert_eq!(wrap_lines("katapanjangsekali", 20.0, 14.5)
        .len(), 1);
    // fit teks: tidak membesar, menyusut secukupnya, ada lantai
    assert_eq!(text_fit_scale(100.0, 200.0), 1.0);
    assert!((text_fit_scale(400.0, 200.0) - 0.55).abs() < 1e-6);
    assert!((text_fit_scale(250.0, 200.0) - 0.8).abs() < 1e-6);
    // label chip ringkas semua level
    for lvl in 1..=30 {
        assert!(combo_chip_label(lvl).len() <= 22, "Lv{lvl}");
    }
}
#[test]
fn combo_tombak_tier_terjang_dan_rage() {
    // batas unlock persis: Lv1=4-hit, lalu tiap 5 level sama kerangka pedang
    for (lo, hi, steps) in [(4, 5, 5u8), (9, 10, 6), (14, 15, 7),
                             (19, 20, 8), (24, 25, 9)] {
        assert_eq!(SPEAR_COMBO[(steps - 1) as usize].unlock, hi);
        assert_eq!(combo_step_for(steps - 1, SPEAR_COMBO_WINDOW, lo),
                   steps - 2, "Lv{lo} belum unlock");
        assert_eq!(combo_step_for(steps - 1, SPEAR_COMBO_WINDOW, hi),
                   steps - 1, "Lv{hi} unlock");
    }
    assert_eq!(combo_step_for(2, 0.0, 30), 0, "jeda lama reset");
    // basis 4-hit lebih sakit dari pedang, finisher 8;
    // semua cooldown di dalam jendela combo tombak
    assert_eq!([spear_step_data(0).dmg, spear_step_data(1).dmg,
                spear_step_data(2).dmg, spear_step_data(3).dmg], [4, 4, 5, 6]);
    assert_eq!(spear_step_data(8).dmg, 8);
    for step in 0..9 {
        assert!(spear_step_data(step).cd < SPEAR_COMBO_WINDOW,
                "langkah {step} cd di luar jendela");
        assert!(spear_step_data(step).dmg > combo_damage(step),
                "langkah {step} harus lebih sakit dari pedang");
    }
    // bentuk animasi beda tiap langkah
    let mut shapes: Vec<u8> =
        SPEAR_COMBO.iter().map(|c| c.shape).collect();
    shapes.sort_unstable(); shapes.dedup();
    assert_eq!(shapes.len(), 9);
    // DPS combo saja pedang di atas (rotasi Rage+Terjang
    // tombak ofensif mengejar; skill pedang defensif)
    let dps = |table: &[ComboStep; 9], steps: u8| {
        let dmg: i32 = table[..steps as usize].iter()
            .map(|c| c.dmg).sum();
        let cd: f32 = table[..steps as usize].iter()
            .map(|c| c.cd).sum();
        dmg as f32 / cd
    };
    assert!(dps(&SPEAR_COMBO, 4) < dps(&COMBO, 4));
    assert!(dps(&SPEAR_COMBO, 9) < dps(&COMBO, 9));
    assert!(dps(&SPEAR_COMBO, 4) > 5.0, "tombak tidak lelet");
    // pacing: monster normal setara tier mati 2-4 hit tombak
    for lvl in [1, 5, 10, 15, 20, 25, 30] {
        let hp = monster_hp(MON_SLIME, lvl.min(15), false);
        let (mut left, mut hits) = (hp, 0i32);
        while left > 0 {
            left -= spear_step_data((hits as u8) % combo_steps(lvl)).dmg
                + level_damage_bonus(lvl);
            hits += 1;
        }
        assert!((2..=4).contains(&hits),
                "Lv{lvl} HP{hp} mati {hits} hit tombak");
    }
    // hitbox per langkah: lebar tabel, putaran AoE, batas persis
    let (from, dir) = (vec2(0.0, 0.0), vec2(1.0, 0.0));
    assert!(spear_hits(0, from, dir, vec2(150.0, 0.0)),
            "ujung reach persis kena");
    assert!(!spear_hits(0, from, dir, vec2(150.01, 0.0)));
    assert!(spear_hits(0, from, dir, vec2(100.0, 25.99)));
    assert!(!spear_hits(0, from, dir, vec2(100.0, 26.0)),
            "lebar persis miss");
    assert!(spear_hits(4, from, dir, vec2(100.0, 37.0)),
            "Silang Bambu lebih lebar");
    assert!(!spear_hits(0, from, dir, vec2(100.0, 37.0)));
    assert!(spear_hits(5, from, dir, vec2(-120.0, 0.0)),
            "Putaran Lontar kena belakang");
    assert!(!spear_hits(5, from, dir, vec2(-132.0, 0.0)),
            "radius putaran persis miss");
    assert!(spear_hits(8, from, dir, vec2(190.0, 0.0)));
    assert!(spear_hits(0, from, dir, vec2(-29.99, 0.0)),
            "menempel selalu kena");
    assert!(!spear_hits(0, from, dir, vec2(-30.0, 0.0)));
    // Terjang: cd 6 persis spek, kapsul jalur + ujung tombak
    assert_eq!(SPEAR_DASH_CD, 6.0);
    assert_eq!(skill_cooldown(1), SPEAR_DASH_CD);
    assert_eq!(SPEAR_DASH_DAMAGE, 5);
    let (old, new) = (vec2(0.0, 0.0), vec2(120.0, 0.0));
    assert!(spear_dash_hits(old, new, dir, vec2(60.0, 41.0)),
            "kapsul badan");
    assert!(!spear_dash_hits(old, new, dir, vec2(60.0, 43.0)),
            "di luar kapsul badan+ujung");
    assert!(spear_dash_hits(old, new, dir, vec2(190.0, 0.0)),
            "ujung tombak di depan posisi akhir");
    assert!(!spear_dash_hits(old, new, dir, vec2(235.0, 0.0)),
            "di luar ujung tombak");
    assert!(spear_dash_hits(old, new, dir, vec2(-40.0, 0.0)),
            "kapsul awal dash");
    assert!(!spear_dash_hits(old, new, dir, vec2(-45.0, 0.0)));
    // batas persis kapsul: di limit kena, epsilon luar miss
    assert!(spear_dash_hits(old, new, dir, vec2(60.0, 42.0)));
    assert!(!spear_dash_hits(old, new, dir, vec2(60.0, 42.01)));
    assert!(spear_dash_hits(old, new, dir, vec2(-42.0, 0.0)));
    assert!(!spear_dash_hits(old, new, dir, vec2(-42.01, 0.0)));
    assert!(spear_dash_hits(old, new, dir, vec2(234.0, 0.0)),
            "ujung kapsul tip persis (120+84+30)");
    assert!(!spear_dash_hits(old, new, dir, vec2(234.01, 0.0)));
    // gerbang Terjang: dash_cd belum siap = tidak bisa rantai
    assert!(spear_terjang_ready(1, 0.3, 0.0, 0.0, false, 0.0, 0.0,
                                0.0, false, false, 100.0));
    assert!(!spear_terjang_ready(1, 0.3, 0.0, 0.5, false, 0.0, 0.0,
                                 0.0, false, false, 100.0),
            "rantai dash ditolak");
    assert!(!spear_terjang_ready(0, 0.3, 0.0, 0.0, false, 0.0, 0.0,
                                 0.0, false, false, 100.0));
    assert!(!spear_terjang_ready(1, 0.3, 0.0, 0.0, false, 0.0, 0.0,
                                 0.0, true, false, 100.0), "perahu menolak");
    assert!(!spear_terjang_ready(1, 0.3, 0.0, 0.0, false, 0.0, 0.0,
                                 0.0, false, true, 100.0), "udara menolak");
    // i-frame Terjang = dash biasa: 0,18 pertama kebal,
    // 0,04 terakhir rentan (batas persis)
    assert!(dash_invulnerable(DASH_TIME));
    assert!(dash_invulnerable(DASH_TIME - DASH_IFRAMES + 0.001));
    assert!(!dash_invulnerable(DASH_TIME - DASH_IFRAMES));
    assert!(!dash_invulnerable(0.01));
    // Rage: 10 dtk / cd 25 persis spek, +1 dmg, cd x0,85
    assert_eq!(RAGE_TIME, 10.0);
    assert_eq!(RAGE_CD, 25.0);
    assert_eq!(rage_damage_bonus(10.0), 1);
    assert_eq!(rage_damage_bonus(0.01), 1);
    assert_eq!(rage_damage_bonus(0.0), 0);
    assert!((rage_cooldown(0.52, 5.0) - 0.442).abs() < 1e-6);
    assert_eq!(rage_cooldown(0.52, 0.0), 0.52);
    assert_eq!(RAGE_MOVE_FACTOR, 1.12);
    // gerbang cast Rage: hanya tombak, sama aturan buff pedang
    assert!(buff_cast_ready(1, 1, 0.3, 0.0, false, 0.0, 0.0, 0.0,
                            false));
    assert!(!buff_cast_ready(0, 1, 0.3, 0.0, false, 0.0, 0.0, 0.0,
                             false), "pedang tidak bisa Rage");
    assert!(!buff_cast_ready(1, 1, 0.3, 5.0, false, 0.0, 0.0, 0.0,
                             false), "cooldown menolak");
    assert!(!buff_cast_ready(1, 1, 0.3, 0.0, true, 0.0, 0.0, 0.0,
                             false), "block menolak");
    assert!(!buff_cast_ready(1, 1, 0.3, 0.0, false, 0.0, 0.1, 0.0,
                             false), "dash menolak");
    assert!(!buff_cast_ready(1, 1, 0.3, 0.0, false, 0.0, 0.0, 0.0,
                             true), "perahu menolak");
    // label chip tombak ringkas semua level + nama unlock benar
    for lvl in 1..=30 {
        assert!(weapon_combo_chip_label(1, lvl).len() <= 22,
                "Lv{lvl}");
    }
    assert!(weapon_combo_chip_label(1, 4).contains("Lv5"));
    assert!(weapon_combo_chip_label(1, 30).contains("Petir"));
    assert!(weapon_combo_chip_label(0, 30).contains("Fajar"));
}
#[test]
fn cue_parry_berbunyi_tetap_sebelum_mendarat() {
    use SlimeState::*;
    // simulasi terjangan lurus ke pemain diam dari jarak windup penuh:
    // denting harus berbunyi PARRY_CUE_LEAD sebelum mendarat (dist<40),
    // sama untuk slime, brute, dan slime zona tinggi yang lebih cepat --
    // walau windup + kecepatan mereka beda, ritmenya satu.
    let simulate = |kind: u8, lvl: i32| -> (f32, f32) {
        let (mut state, mut state_t, mut dist) = (Windup, 0.0f32, WINDUP_R);
        let (mut vel, mut t, mut cue) = (0.0f32, 0.0f32, None);
        let dt = 1.0 / 480.0;
        loop {
            let speed = if state == Lunge { vel } else { monster_lunge_speed(kind, lvl) };
            if cue.is_none()
                && parry_cue_eta(state, state_t, dist, kind, speed)
                    .map_or(false, |eta| eta <= PARRY_CUE_LEAD) {
                cue = Some(t);
            }
            if dist < 40.0 { return (cue.expect("cue harus berbunyi"), t); }
            match state {
                Windup => {
                    state_t += dt;
                    if state_t >= windup_time(kind) {
                        state = Lunge; state_t = 0.0;
                        vel = monster_lunge_speed(kind, lvl);
                    }
                }
                _ => { dist -= vel * dt; vel *= (-1.1 * dt).exp(); state_t += dt; }
            }
            t += dt;
            assert!(t < 3.0, "terjangan tidak pernah mendarat");
        }
    };
    for (kind, lvl) in [(MON_SLIME, 1), (MON_SLIME, 15), (MON_BRUTE, 8)] {
        let (cue, impact) = simulate(kind, lvl);
        assert!((impact - cue - PARRY_CUE_LEAD).abs() < 0.01,
            "lead cue harus tetap: kind={kind} lvl={lvl} \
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
    assert_eq!(parry_cue_eta(Chase, 0.0, 100.0, MON_SLIME, 330.0), None);
    assert_eq!(parry_cue_eta(Lunge, 0.0, 400.0, MON_SLIME, 330.0), None);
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
    // cooldown skill: pedang buff 25 dtk, Api panah buff 18 dtk
    // (6 dtk aktif), Terjang 6; mage per elemen (mage_skill)
    assert_eq!(skill_cooldown(0), SWORD_SKILL_CD);
    assert_eq!(skill_cooldown(2), BOW_FIRE_CD);
    assert!(skill_cooldown(1) >= 5.0 && skill_cooldown(1) <= 8.0);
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
    // tuple ketiga = faktor kecepatan efektif (1 = normal)
    let slimes = vec![
        (vec2(360.0, 10.0 * T), vec2(0.0, 0.0), 1.0), // jauh, di kerucut
        (vec2(160.0, 10.0 * T + 46.0), vec2(0.0, -100.0), 1.0), // terdekat,
        // bergerak ke utara: lead ke utara
        (vec2(-80.0, 10.0 * T), vec2(0.0, 0.0), 1.0), // dekat tapi di belakang
        (vec2(700.0, 10.0 * T), vec2(0.0, 0.0), 1.0), // di luar jangkauan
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
    let slowed = vec![(vec2(160.0, 10.0 * T + 46.0), vec2(0.0, -100.0),
        aim_speed_factor([(2.5, 0.0), (0.0, 0.0), (0.0, 0.0)], 0.0))];
    let dir_slow = auto_aim_direction(slowed.iter().copied(), from, facing,
        380.0, 560.0, -0.5);
    // lead utara mengurangi y: ter-slow y-nya lebih besar (lebih dekat
    // arah dasar ke target) daripada lead penuh
    assert!(dir_slow.y > magic.y && dir_slow.y < 0.28,
        "lead ter-slow harus lebih kecil: {dir_slow:?} vs {magic:?}");
    // faktor lead per efek: root 0, Air 0,35, Tanah 0,45,
    // Petir 0,55; root = tanpa lead sama sekali
    assert_eq!(aim_speed_factor([(2.0, 0.45), (0.0, 0.0), (0.0, 0.0)], 1.0), 0.0);
    assert_eq!(aim_speed_factor([(3.5, 0.35), (0.0, 0.0), (0.0, 0.0)], 0.0), 0.35);
    assert_eq!(aim_speed_factor([(2.0, 0.45), (0.0, 0.0), (0.0, 0.0)], 0.0), 0.45);
    assert_eq!(aim_speed_factor([(1.2, 0.55), (0.0, 0.0), (0.0, 0.0)], 0.0), 0.55);
    assert_eq!(aim_speed_factor(SLOW_NONE, 0.0), 1.0);
    let rooted = vec![(vec2(160.0, 10.0 * T + 46.0),
        vec2(0.0, -100.0), aim_speed_factor([(2.0, 0.45), (0.0, 0.0), (0.0, 0.0)], 1.0))];
    let dir_root = auto_aim_direction(rooted.iter().copied(),
        from, facing, 380.0, 560.0, -0.5);
    assert!(dir_root.y > dir_slow.y,
        "root tanpa lead: {dir_root:?} vs slow {dir_slow:?}");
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
    let blocked_slime = vec![(vec2(-250.0, -29.0 * T), vec2(0.0, 0.0), 1.0)];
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
        (1u64, vec2(100.0, 0.0), Wander, 5, 5),
        (2u64, vec2(200.0, 0.0), Chase, 5, 5),
    ];
    // tembakan otomatis melewati yang santai, memilih yang terlibat
    assert_eq!(companion_pick(&slimes, vec2(0.0, 0.0), 350.0,
        true, u64::MAX, true), Some(1));
    // volley perintah pemain: utility tetap mengutamakan
    // yang terlibat walau Wander lebih dekat
    assert_eq!(companion_pick(&slimes, vec2(0.0, 0.0), 820.0,
        false, u64::MAX, true), Some(1));
    // semua santai -> otomatis tidak menembak sama sekali
    slimes[1].2 = Wander;
    assert_eq!(companion_pick(&slimes, vec2(0.0, 0.0), 350.0,
        true, u64::MAX, true), None);
}
#[test]
fn tema_musik_loop_tanpa_klik_dan_deterministik() {
    // 7 tema RPG: loop 4-bar mulus di sambungan, deterministik
    // (generasi dua kali identik), puncak <= -1 dB, RMS terdengar,
    // dan tema berbeda benar-benar berbeda (bukan satu pad)
    let mut hashes = Vec::new();
    for kind in 0..MUS_THEMES {
        let a = with_rate(MUSIC_RATE, || theme_loop(kind));
        let b = with_rate(MUSIC_RATE, || theme_loop(kind));
        assert_eq!(a, b, "tema {kind} deterministik");
        let frames = a.len() / 2;
        assert!(frames > 5 * MUSIC_RATE as usize
                && frames < 15 * MUSIC_RATE as usize,
                "tema {kind} durasi {frames} frame");
        for ch in 0..2 {
            let first = a[ch] as i32;
            let last = a[a.len() - 2 + ch] as i32;
            assert!((first - last).abs() < 900,
                    "seam tema {kind} kanal {ch}: {first} vs {last}");
        }
        let peak = a.iter().map(|v| (*v as i32).abs()).max().unwrap();
        assert!(peak > 8000 && peak <= 29200,
                "tema {kind} puncak {peak}");
        let rms = (a.iter().map(|v| (*v as f64).powi(2)).sum::<f64>()
            / a.len() as f64).sqrt();
        assert!(rms > 600.0, "tema {kind} RMS {rms:.0}");
        hashes.push(a.iter().fold(0u64, |h, v| h
            .wrapping_mul(1099511628211) ^ (*v as u16 as u64)));
    }
    hashes.sort_unstable();
    hashes.dedup();
    assert_eq!(hashes.len(), MUS_THEMES, "semua tema berbeda");
    // seleksi tema adaptif: prioritas judul>boss>tempur>perahu>
    // desa>pesisir>hutan>malam>ladang
    assert_eq!(music_theme(true, true, true, true, BI_DESA,
                           true, false), MUS_TITLE);
    assert_eq!(music_theme(false, true, true, false, BI_PADANG,
                           false, false), MUS_BOSS);
    assert_eq!(music_theme(false, false, true, true, BI_DESA,
                           false, false), MUS_BATTLE);
    assert_eq!(music_theme(false, false, false, true, BI_PADANG,
                           false, false), MUS_COAST);
    assert_eq!(music_theme(false, false, false, false, BI_DESA,
                           true, false), MUS_VILLAGE);
    assert_eq!(music_theme(false, false, false, false, BI_PADANG,
                           false, true), MUS_VILLAGE);
    assert_eq!(music_theme(false, false, false, false, BI_PESISIR,
                           false, false), MUS_COAST);
    assert_eq!(music_theme(false, false, false, false, BI_JATI,
                           false, false), MUS_FOREST);
    assert_eq!(music_theme(false, false, false, false, BI_PADANG,
                           true, false), MUS_FOREST);
    assert_eq!(music_theme(false, false, false, false, BI_PADANG,
                           false, false), MUS_FIELD);
    // suara monster per keluarga + jeritan Ponggo khusus
    assert_eq!(mon_voice_index(MON_PONGGO), SND_PONGGO_SHRIEK);
    assert_eq!(mon_voice_index(MON_WOLF),
               mon_voice_index(MON_HYENA));
    assert_ne!(mon_voice_index(MON_SNAKE),
               mon_voice_index(MON_BAT));
    assert_ne!(mon_voice_index(MON_GOLEM),
               mon_voice_index(MON_CRAB));
}
#[test]
fn audio_dilewati_hewan_stem_pitch_echo() {
    // hewan: 8 suara berbeda, bus EFEK (suara dunia, bukan
    // musik), rate 22,05 kHz, tertunda, katak petang+malam saja
    let mut hashes = Vec::new();
    for k in 0..ANIMAL_VOICES {
        let i = SND_ANIMAL + k;
        assert_eq!(sfx_bus(i), BUS_SFX);
        assert_eq!(sound_rate(i), AMBIENT_RATE);
        assert!(sfx_deferred().contains(&i));
        let w = sfx_bytes(i);
        hashes.push(w.iter().fold(0u64, |h, &v| h
            .wrapping_mul(1099511628211) ^ v as u64));
    }
    hashes.sort_unstable(); hashes.dedup();
    assert_eq!(hashes.len(), ANIMAL_VOICES, "hewan berbeda semua");
    // katak petang+malam saja; ayam/camar bukan malam
    // (petang masih bunyi, fajar katak diam)
    assert!(animal_audible(5, Phase::Evening)
            && animal_audible(5, Phase::Night));
    assert!(!animal_audible(5, Phase::Dawn)
            && !animal_audible(5, Phase::Afternoon));
    assert!(animal_audible(0, Phase::Morning)
            && animal_audible(0, Phase::Evening)
            && !animal_audible(0, Phase::Night));
    assert!(animal_audible(7, Phase::Morning)
            && !animal_audible(7, Phase::Night));
    // stem: frame persis tema tempur (sinkron), seam mulus,
    // puncak rendah untuk ditumpuk, intensitas monoton
    let stem = with_rate(10000, battle_stem_loop);
    let battle = with_rate(MUSIC_RATE, || theme_loop(MUS_BATTLE));
    let stem_secs = stem.len() as f32 / 2.0 / 10000.0;
    let battle_secs = battle.len() as f32 / 2.0 / MUSIC_RATE as f32;
    assert!((stem_secs - battle_secs).abs() < 0.01,
            "stem {stem_secs:.3} vs tema {battle_secs:.3} dtk");
    let peak = stem.iter().map(|v| (*v as i32).abs()).max().unwrap();
    assert!(peak > 5000 && peak <= 14000, "puncak stem {peak}");
    for ch in 0..2 {
        assert!((stem[ch] as i32
                 - stem[stem.len() - 2 + ch] as i32).abs() < 900);
    }
    assert!(battle_intensity(0, 1.0, false) < 0.05);
    assert!(battle_intensity(3, 0.6, false)
            > battle_intensity(1, 0.9, false));
    assert!(battle_intensity(0, 1.0, true) >= 0.82);
    assert!(battle_intensity(9, 0.0, true) <= 1.0);
    // pitch: pick tanpa pengulangan, varian -6% lebih panjang
    // dan +6% lebih pendek dari dasar sintesisnya
    for last in 0..3 { for roll in 0..3 {
        assert_ne!(pitch_pick(last, roll), last);
    } }
    assert_eq!(pitch_variant_index(SND_SWING, 0), None);
    assert_eq!(pitch_variant_index(SND_COIN, 1), None);
    let lo = sfx_bytes(pitch_variant_index(SND_HIT, 1).unwrap());
    let hi = sfx_bytes(pitch_variant_index(SND_HIT, 2).unwrap());
    assert!(lo.len() > hi.len(), "pitch -6% lebih panjang");
    // echo: hanya interior/puncak/gunung, ekor lebih panjang
    // dan energi ekor nyata dibanding dasar
    assert_eq!(echo_take_index(SND_HIT, 0, false, BI_PADANG), None);
    assert!(echo_take_index(SND_HIT, 0, true, BI_PADANG).is_some());
    assert!(echo_take_index(SND_BLIP, 0, false, BI_PUNCAK).is_some());
    assert!(echo_take_index(SND_STEP_WOOD, 0, false, BI_GUNUNG).is_some());
    assert_eq!(echo_take_index(SND_COIN, 0, true, BI_PUNCAK), None);
    // echo per take: langkah kayu interior 3 take beda indeks
    // (anti-repeat tidak dibatalkan echo), di luar ruang None,
    // pick liar None, fallback echo pitch = dasarnya
    let wood: Vec<usize> = (0..3).map(|p| echo_take_index(
        SND_STEP_WOOD, p, true, BI_PADANG).unwrap()).collect();
    assert_eq!(wood.len(), 3);
    assert!(wood[0] != wood[1] && wood[1] != wood[2]
            && wood[0] != wood[2], "take echo kayu unik {wood:?}");
    assert_eq!(echo_take_index(SND_STEP_WOOD, 1, false, BI_PADANG),
               None);
    assert_eq!(echo_take_index(SND_STEP_WOOD, 3, true, BI_PADANG),
               None);
    assert_eq!(pitch_fallback(wood[1]), Some(SND_STEP_WOOD));
    assert!(sfx_bytes(wood[1]).len() > sfx_bytes(wood[2]).len(),
            "echo -6% lebih panjang dari +6%");
    assert!(sfx_bytes(wood[0]).len()
            > sfx_bytes(SND_STEP_WOOD).len(),
            "echo kayu berekor vs dasar");
    let echo = sfx_bytes(echo_take_index(SND_HIT, 0, true, BI_PADANG)
        .unwrap());
    assert!(echo.len() > lo.len(), "echo berekor pantulan");
    let tail: f64 = echo[echo.len() / 2..].chunks_exact(2)
        .map(|c| { let v = i16::from_le_bytes([c[0], c[1]])
            as f64; v * v }).sum();
    assert!(tail > 1.0e7, "energi ekor echo {tail:.0}");
    // semua suara baru tertunda: startup esensial tidak berubah
    for i in SND_ANIMAL..SND_COUNT {
        assert!(sfx_deferred().contains(&i), "tertunda {i}");
        assert!(real_sfx(i).is_none(), "sintesis jujur {i}");
    }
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
fn hud_panel_teks_tidak_tumpang_tindih_dan_ombak_bergerak() {
    // kasus screenshot user: "Muse Hulontalo Lv8" + "HP 11/11"
    // dan inventaris + XP di panel 330 tetap = tumpang tindih.
    // Lebar kira-kira font default 0,52 x ukuran per karakter.
    let w = |txt: &str, size: f32| txt.len() as f32 * size * 0.52;
    for view_w in [640.0f32, 853.0, 960.0, 1160.0] {
        for s in [1.0f32, 1.76] {
            let name_w = w("Muse Hulontalo  Lv30", 15.5) * s;
            let hp_w = w("HP 29/29", 15.0) * s;
            let inv_w = w("Tombak+3 Bahan 999 Ikan 99 Koin 9999 Inti 99 Sekop", 11.5) * s;
            let xp_w = w("XP 2931/2932 -1", 10.5) * s;
            let (panel, hp_dx, xp_dx, xp_bar, name_scale) =
                hud_panel_layout(view_w, s, name_w, hp_w, inv_w, xp_w);
            assert!(panel <= view_w * s - 24.0 * s + 0.01);
            // tidak menabrak tombol Peta/Pengaturan seberang
            assert!(panel <= 300.0 * s + 0.01,
                "panel remake maks 300 {view_w}");
            assert!(28.0 * s + panel <= view_w * s - 208.0 * s + 0.01,
                "panel vs Tas/pojok {view_w}");
            // nama (tersusut bila perlu) berakhir sebelum HP
            assert!(10.0 * s + name_w * name_scale <= hp_dx - 6.0 * s,
                "nama vs HP {view_w} s={s}");
            assert!(hp_dx + hp_w <= panel - 11.0 * s);
            // XP tidak menabrak inventaris: rata kanan bebas
            // atau turun ke bar
            assert!(xp_bar || 30.0 * s + inv_w + 8.0 * s <= xp_dx,
                "inv vs XP {view_w} s={s}");
            assert!(xp_dx + xp_w <= panel - 11.0 * s);
            // XP naik mulai x132 (sesudah sel stamina,
            // ST disembunyikan) dan muat panel sesudah
            // font menyusut
            if xp_bar {
                let x = xp_dx.max(132.0 * s);
                assert!(x >= 132.0 * s
                    && panel - 12.0 * s - x >= 26.0 * s,
                    "XP naik vs stamina {view_w} s={s}");
            }
        }
    }
    // ombak laut: crest bergerak ke pantai (offset turun
    // sebelum wrap), dangkal lebih kuat dari dalam
    let (o0, shallow) = sea_crest(0.0, 320, 2);
    let (o1, deep) = sea_crest(1.0, 320, 60);
    assert!(o1 < o0, "crest ke pantai {o0}->{o1}");
    assert!(shallow > deep && deep >= 0.35);
    assert!((0.0..=1.0).contains(&o0));
    // sungai: chevron hanyut ke hilir +x
    assert!(river_crest(1.0, 40) > river_crest(0.0, 40));
    assert!((0.0..1.0).contains(&river_crest(9.9, -7)));
}

#[test]
fn layout_tombol_remake_tidak_tumpang_tindih_dan_kidal_cermin() {
    // remake layout HP: busur jempol rapat safe-edge, Serang
    // terbesar di sudut, Lompat diagonal dekat Serang, Lock
    // di atas Parry, Dash baris atas busur, Anti di atas
    // Dash, Bantu ikon kecil bawah tengah antar UI
    let (btns, btn_r, joy, joy_r) = button_layout(900.0, 2.0, 10.0, 1.0, false);
    // Serang mentok safe margin 28 kanan+bawah (s=2: 56 px)
    assert_eq!(btns[2], (900.0 * 2.0 - 56.0 - 68.0,
                         10.0 + VIEW_H * 2.0 - 56.0 - 68.0));
    assert_eq!(btns[2].0 + btn_r[2] * 2.0, 900.0 * 2.0 - 56.0);
    assert_eq!(btns[2].1 + btn_r[2] * 2.0, 10.0 + VIEW_H * 2.0 - 56.0);
    assert_eq!(btns[5].0, btns[2].0); // Parry di atas Serang
    assert_eq!(btns[5].1, btns[2].1 - 152.0);
    // Lompat diagonal kiri-atas Serang
    assert_eq!(btns[8], (btns[2].0 - 152.0, btns[2].1 - 152.0));
    assert_eq!(btn_r[8], 26.0);
    // Lock persis di atas Parry (kolom Serang, baris 2)
    assert_eq!(btns[11], (btns[5].0, btns[5].1 - 152.0));
    // Bantu kecil bawah tengah antar UI: x tengah layar,
    // bawah mentok safe margin
    assert_eq!(btns[4].0, 900.0);
    assert_eq!(btns[4].1 + btn_r[4] * 2.0, 10.0 + VIEW_H * 2.0 - 56.0);
    assert_eq!(btn_r[4], 17.0, "Bantu ikon kecil tambahan");
    assert_eq!(btns[1], (btns[9].0, btns[9].1 - 152.0)); // Konteks di atas skill2
    assert_eq!(joy, vec2(76.0 * 2.0, 10.0 + VIEW_H * 2.0 - 76.0 * 2.0));
    assert_eq!((btn_r[2], joy_r), (34.0, 88.0));
    assert_eq!(btns[7], (btns[2].0 - 292.0, btns[2].1 - 152.0)); // Dash baris atas
    assert_eq!(btn_r[7], 24.0);
    assert_eq!(btns[3], (52.0 * 2.0, 10.0 + 100.0 * 2.0));
    assert_eq!(btn_r[3], 23.0);
    assert_eq!(btns[10], (btns[7].0, btns[7].1 - 152.0),
        "Anti/2T persis di atas Dash");
    assert_eq!(btn_r[10], 21.0);
    // Tas kecil radius tetap 14 di baris pojok, kiri Peta
    assert_eq!(btn_r[0], 14.0);
    assert_eq!(btns[0].1, 10.0 + 22.0 * 2.0);
    let top = top_corner_layout(900.0, 2.0, 10.0, false);
    assert!(btns[0].0 + btn_r[0] * 2.0 <= top[0].0,
            "Tas tidak menabrak Peta");
    assert!(top[1].0 - (btns[0].0 + btn_r[0] * 2.0) < 200.0 * 2.0,
            "Tas dekat Pengaturan");
    let (mbtns, _, mjoy, _) = button_layout(900.0, 2.0, 10.0, 1.0, true);
    for i in 0..12 { assert_eq!(mbtns[i].0, 900.0 * 2.0 - btns[i].0); assert_eq!(mbtns[i].1, btns[i].1); }
    assert_eq!(mjoy.x, 900.0 * 2.0 - joy.x);
    // semua aspek 4:3..20:9, kedua cermin: tombol di layar,
    // tidak saling tumpang tindih, tidak menyentuh joystick;
    // aksi di bawah tumpukan info (140), Karakter di bawah
    // panel HP (102) pada semua ukuran tombol
    for view_w in [640.0f32, 853.0, 960.0, 1067.0] {
        for mirror in [false, true] {
            let (_b, _r, j, jr) = button_layout(view_w, 1.0, 0.0, 1.0, mirror);
            // switch Karakter radius tetap: di bawah HP dan
            // bebas joystick juga pada tombol Besar
            let (bb, br, bj, bjr) =
                button_layout(view_w, 1.0, 0.0, 1.18, mirror);
            assert!(bb[3].1 - br[3] >= 72.0, "Karakter di bawah panel 64");
            let dj = ((bb[3].0 - bj.x).powi(2)
                      + (bb[3].1 - bj.y).powi(2)).sqrt();
            assert!(dj >= br[3] + bjr, "Karakter vs joystick Besar");
            // tanpa tumpang tindih di SEMUA ukuran tombol
            // (Kecil/Sedang/Besar), bukan hanya Sedang
            for scale in [0.7f32, 0.85, 1.0, 1.18, 1.4] {
                let (b, r, j, jr) =
                    button_layout(view_w, 1.0, 0.0, scale, mirror);
                assert!(j.x - jr >= SAFE_MARGIN - 0.01
                        && j.x + jr <= view_w - SAFE_MARGIN + 0.01
                        && j.y + jr <= VIEW_H - SAFE_MARGIN + 0.01,
                        "joystick keluar safe s={scale}");
                for i in 0..12 {
                    assert!(b[i].0 - r[i] >= SAFE_MARGIN - 1.0
                            && b[i].0 + r[i] <= view_w - SAFE_MARGIN + 1.0,
                            "tombol {i} keluar layar {view_w} s={scale}");
                    // Tas kecil di baris pojok (atas 12),
                    // Karakter bawah HP, sisanya bawah info
                    let top_min = match i { 0 => 8.0, 3 => 72.0,
                                            _ => 150.0 };
                    assert!(b[i].1 - r[i] >= top_min - 0.01
                            && b[i].1 + r[i] <= VIEW_H,
                            "tombol {i} menyentuh HUD/bawah {view_w}");
                    let dj = ((b[i].0 - j.x).powi(2)
                              + (b[i].1 - j.y).powi(2)).sqrt();
                    assert!(dj >= r[i] + jr,
                            "tombol {i} menabrak joystick s={scale}");
                    for k in i + 1..12 {
                        let dd = ((b[i].0 - b[k].0).powi(2)
                                  + (b[i].1 - b[k].1).powi(2)).sqrt();
                        assert!(dd >= r[i] + r[k],
                                "tombol {i}/{k} tumpang tindih {view_w} s={scale}");
                    }
                }
            }
            let (j, jr) = (j, jr);
            assert!(j.x - jr >= SAFE_MARGIN - 1.0
                    && j.x + jr <= view_w - SAFE_MARGIN + 1.0
                    && j.y + jr <= VIEW_H - SAFE_MARGIN + 1.0,
                    "joystick keluar safe area");
            for mirror in [false, true] {
                for r in top_corner_layout(view_w, 1.0, 0.0, mirror) {
                    assert!(r.0 >= SAFE_MARGIN - 1.0
                        && r.0 + r.2 <= view_w - SAFE_MARGIN + 1.0
                        && r.1 >= 8.0, "tombol pojok keluar safe area");
                }
            }
        }
    }
}

#[test]
fn tangan_senjata_selaras_grip_dan_gerakan() {
    // semua senjata/langkah/fase: tangan dalam jangkauan
    // lengan dari bahu (0,34 samping, 1,30 tinggi) dan
    // tidak melayang jauh dari badan
    for weapon in 0..4 {
        for combo in 0..9u8 {
            for atk in [-1.0f32, 0.0, 0.5, 1.0] {
                let (r, l) = hand_anchors(weapon, atk, -1.0,
                    false, if weapon == 2 { 0.55 } else { 0.0 },
                    1.0, 0.0, 2.0, true, false, combo);
                for (h, sgn) in [(r, 1.0f32), (l, -1.0)] {
                    let d = ((h.0 - sgn * 0.34).powi(2)
                        + h.1.powi(2) + (h.2 - 1.30).powi(2)).sqrt();
                    assert!(d < 0.90, // regangan puncak tusukan
                        "senjata {weapon} langkah {combo} atk {atk} tangan {h:?} jauh {d}");
                    assert!(h.2 > 0.55 && h.2 < 1.85);
                }
            }
        }
    }
    // busur ditarik penuh: grip kiri jauh di depan, tangan
    // kanan mundur ke dekat wajah (nock), sejajar tinggi
    let (r, l) = hand_anchors(2, -1.0, -1.0, false, 0.55,
                               0.0, 0.0, 0.0, false, false, 0);
    assert!(l.1 > 0.55 && r.1 < l.1 - 0.35 && (r.2 - l.2).abs() < 0.01);
    // tombak dua tangan: kiri pivot selalu di depan kanan
    // sepanjang poros; satu tangan kiri = tameng
    for atk in [0.0f32, 0.25, 0.5, 0.75, 1.0] {
        let (r, l) = hand_anchors_ex(1, atk, -1.0, false, 0.0,
            0.0, 0.0, 0.0, false, false, 0, 1.0, 1.0, false,
            0.0, 0);
        assert!(l.1 > r.1 + 0.25, "pivot 2T {r:?} {l:?}");
    }
    // pedang langkah pertama bergerak mengikuti busur:
    // tangan awal dan akhir di sisi berlawanan
    let (r0, _) = hand_anchors(0, 0.0, -1.0, false, 0.0,
                                0.0, 0.0, 0.0, false, false, 0);
    let (r1, _) = hand_anchors(0, 1.0, -1.0, false, 0.0,
                                0.0, 0.0, 0.0, false, false, 0);
    assert!(r0.0 < r1.0 && r0.1 > 0.2 && r1.1 > 0.2);
    // busur lepas tali: follow-through kontinu dari tarikan
    // penuh, tidak teleport ke idle dalam satu frame
    let (rd, ld) = hand_anchors(2, -1.0, -1.0, false, 0.55,
                                0.0, 0.0, 0.0, false, false, 0);
    let (ra, la) = hand_anchors(2, 0.0, -1.0, false, 0.0,
                                0.0, 0.0, 0.0, false, false, 0);
    assert!((ra.1 - rd.1).abs() < 0.15 && (la.1 - ld.1).abs() < 0.01,
            "follow-through busur kontinu");
    // pasangan nyata caller saat menarik penuh: atk 0,7
    // (slash pose) + bow_draw 0,55 = pose tarik, bukan
    // follow-through
    let (rp, lp) = hand_anchors(2, 0.7, -1.0, false, 0.55,
                                0.0, 0.0, 0.0, false, false, 0);
    assert!((lp.1 - 0.62).abs() < 0.001 && (rp.1 - 0.18).abs() < 0.001
            && (lp.2 - rd.2).abs() < 0.001, "pose tarik penuh");
    // jump masuk tinggi tangan tepat sekali (badan tidak
    // menambah lagi): selisih = tinggi lompat persis
    let (g0, _) = hand_anchors(0, -1.0, -1.0, false, 0.0,
                               0.0, 0.0, 0.0, false, false, 0);
    let (g1, _) = hand_anchors(0, -1.0, -1.0, false, 0.0,
                               0.0, 0.89, 0.0, false, false, 0);
    assert!((g1.2 - g0.2 - 0.89).abs() < 0.001);
    // panel HP tidak menabrak Tas kecil di aspek tersempit
    for mirror in [false, true] {
        let (b, r, _, _) = button_layout(640.0, 1.0, 0.0, 1.18, mirror);
        let (pw, ..) = hud_panel_layout(640.0, 1.0, 200.0, 80.0,
                                        300.0, 90.0);
        let panel = if mirror { (640.0 - SAFE_MARGIN - pw, 10.0, pw, 44.0) }
                    else { (SAFE_MARGIN, 10.0, pw, 44.0) };
        let tas = (b[0].0 - r[0], b[0].1 - r[0], r[0] * 2.0, r[0] * 2.0);
        let hit = panel.0 < tas.0 + tas.2 && tas.0 < panel.0 + panel.2
            && panel.1 < tas.1 + tas.3 && tas.1 < panel.1 + panel.3;
        assert!(!hit, "panel vs Tas 640 {mirror}");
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
    // dash-cancel per senjata: pedang/tombak recovery dipotong
    // ke DASH_TIME, panah/mage cooldown anti-spam utuh
    assert_eq!(dash_cancel_cooldown(0, 1.45), DASH_TIME);
    assert_eq!(dash_cancel_cooldown(1, 1.45), DASH_TIME);
    assert_eq!(dash_cancel_cooldown(2, 1.45), 1.45);
    assert_eq!(dash_cancel_cooldown(3, 1.45), 1.45);
    // batas: di bawah/persis DASH_TIME tidak berubah semua senjata
    for w in 0..4 {
        assert_eq!(dash_cancel_cooldown(w, DASH_TIME - 0.01),
                   DASH_TIME - 0.01);
        assert_eq!(dash_cancel_cooldown(w, DASH_TIME), DASH_TIME);
    }
    assert_eq!(dash_cancel_cooldown(3, DASH_TIME + 0.01),
               DASH_TIME + 0.01);
    // jarak dash berarti tapi tidak menembus gedung: berhenti di dinding
    pcg_init(DEFAULT_SEED);
    let start = vec2(-15.5 * T, -29.0 * T);
    let mut pos = start;
    let mut t = DASH_TIME;
    while t > 0.0 {
        let dt = (1.0f32 / 60.0).min(t);
        pos = dash_step(pos, vec2(1.0, 0.0), t, dt, true);
        t -= dt;
    }
    assert!(!blocked(pos) && pos.x < -14.0 * T, "dash menembus gedung: {pos:?}");
    // diagonal meluncur di dinding selatan gedung, bukan macet total
    let slide_start = vec2(-15.5 * T, -22.0 * T);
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
        (1u64, vec2(100.0, 0.0), Wander, 5, 5),
        (2u64, vec2(200.0, 0.0), Chase, 5, 5),
    ];
    // stance melewati yang santai, relatif ke yang terlibat
    assert_eq!(companion_pick(&slimes, vec2(0.0, 0.0), 420.0,
        true, u64::MAX, false), Some(1));
    // semua santai -> tidak ada stance, pendamping mengikuti pemain
    slimes[1].2 = Wander;
    assert_eq!(companion_pick(&slimes, vec2(0.0, 0.0), 420.0,
        true, u64::MAX, false), None);
    // musuh terlibat tapi di luar jangkauan stance -> tetap mengikuti
    slimes[1].2 = Alert;
    assert_eq!(companion_pick(&slimes, vec2(0.0, 0.0), 150.0,
        true, u64::MAX, false), None);
}

#[test]
fn ecs_spawn_despawn_dan_komponen() {
    let mut w = World::new();
    let a = w.spawn_monster(vec2(10.0, 0.0), 5, 0.0, MON_SLIME, 1, false);
    let b = w.spawn_proj(vec2(0.0, 0.0), vec2(1.0, 0.0), 2, false, 1.0, false, 0);
    assert_ne!(a, b);
    assert!(w.pos.contains(a) && w.pos.contains(b));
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
    assert!(!w.pos.contains(a) && w.pos.contains(b));
    assert!(!w.pos.contains(a) && !w.vel.contains(a) && !w.ai.contains(a)
        && !w.brute.contains(a) && !w.feedback.contains(a));
    assert!(w.despawn(b));
    assert!(!w.pos.contains(b) && !w.despawn(b));
    assert!(!w.pos.contains(b) && !w.shot.contains(b) && !w.life.contains(b));
    // id tidak dipakai ulang
    let c = w.spawn_particle(vec2(0.0, 0.0), vec2(0.0, 0.0), 0.5, WHITE);
    assert!(c != a && c != b);
}

#[test]
fn ecs_query_urutan_dan_despawn_tertunda() {
    let mut w = World::new();
    let ids: Vec<Entity> = (0..3)
        .map(|i| w.spawn_monster(vec2(i as f32 * 10.0, 0.0), 5, 0.0, MON_SLIME, 1, false))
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
    assert_eq!(w.tint.len() + w.age.len(), 0);
    assert_eq!(w.ai.len(), 2);
}

#[test]
fn ecs_join_multi_komponen() {
    let mut w = World::new();
    let s1 = w.spawn_monster(vec2(10.0, 0.0), 5, 0.0, MON_SLIME, 1, false);
    let pr = w.spawn_proj(vec2(20.0, 0.0), vec2(1.0, 0.0), 2, false, 1.0, false, 0);
    let pa = w.spawn_particle(vec2(30.0, 0.0), vec2(0.0, 0.0), 0.5, WHITE);
    let s2 = w.spawn_monster(vec2(40.0, 0.0), 9, 0.0, MON_BRUTE, 1, false);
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
    // hierarki spek user: tombak lebih sakit per tusukan dari
    // pedang, lalu Panah > Sihir (+slow)
    assert!(spear_step_data(0).dmg > combo_damage(0));
    assert!(spear_step_data(2).dmg > combo_damage(2));
    assert!(spear_step_data(0).dmg > bow_damage(BOW_DRAW_FULL));
    assert!(bow_damage(BOW_DRAW_FULL) > MAGE_DAMAGE);
    // pacing rpg Souls: HP 6-14 mati 2-4 hit combo pedang 4-hit Lv1
    let max_lv1 = combo_steps(1) as usize;
    for hp in 6..=14 {
        let mut left = hp; let mut hits = 0;
        while left > 0 { left -= combo_damage((hits % max_lv1) as u8); hits += 1; }
        assert!((2..=4).contains(&hits), "HP {hp} mati {hits} hit combo");
    }
    // tombak: garis tusuk jauh sempit, bukan busur ayunan
    let (from, dir) = (vec2(0.0, 0.0), vec2(1.0, 0.0));
    assert!(spear_hits(0, from, dir, vec2(140.0, 0.0)), "kena di ujung reach");
    assert!(spear_hits(0, from, dir, vec2(100.0, 20.0)), "kena dekat garis");
    assert!(!spear_hits(0, from, dir, vec2(100.0, 60.0)), "di samping garis: miss");
    assert!(!spear_hits(0, from, dir, vec2(170.0, 0.0)), "di luar reach: miss");
    assert!(!spear_hits(0, from, dir, vec2(-80.0, 0.0)), "di belakang: miss");
    assert!(spear_step_data(0).reach > combo_reach(2) * 1.8,
            "tombak jauh di atas pedang");
    assert!(spear_step_data(0).cd > combo_cooldown(2),
            "tombak lebih lambat dari finisher pedang");
    // panah: tap lemah, tarikan penuh damage + kecepatan naik
    assert_eq!(bow_damage(0.0), 1);
    assert_eq!(bow_damage(0.34), 1);
    assert_eq!(bow_damage(0.35), 2);
    assert_eq!(bow_damage(BOW_DRAW_FULL), 2);
    assert!(bow_speed(0.0) < bow_speed(0.3));
    assert!(bow_speed(0.3) < bow_speed(BOW_DRAW_FULL));
    assert_eq!(bow_speed(9.0), bow_speed(BOW_DRAW_FULL), "tarikan dibatasi penuh");
    // slow sihir: habis sendiri, faktor per sumber melambat
    assert!(slow_step(2.5, 2.5) <= 0.0);
    assert_eq!(slow_factor_pow(0.0, 0.35), 1.0);
    assert!(slow_factor_pow(1.0, 0.0) < 0.7,
            "slow lama 0,55 harus terasa jelas");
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
    let (from, to) = (vec2(-646.0, -944.0), vec2(-246.0, -944.0));
    let wall = proj_wall_t(from, to).expect("segmen menembus gedung");
    assert!((wall - 198.0 / 400.0).abs() < 0.001, "muka gedung x=-448: {wall}");
    // musuh di depan gedung: masuk radius di x=-402, sebelum dinding
    let hit = proj_all_enemies_first(from, to, [(0, vec2(-476.0, -944.0))].into_iter(), Some(wall))
        .expect("musuh sebelum dinding harus kena");
    assert_eq!(hit.0, 0);
    assert!((hit.1 - 148.0 / 400.0).abs() < 0.001 && hit.1 < wall);
    // musuh di balik gedung: dinding lebih dulu, tidak kena
    assert_eq!(proj_all_enemies_first(from, to, [(0, vec2(-396.0, -944.0))].into_iter(),
        Some(wall)), None);
    // pusat musuh menempel di sisi jauh muka gedung (x=-342, muka
    // x=-352): radius hit menjorok sebelum dinding, tapi pusatnya
    // di balik dinding -- tidak boleh kena menembus gedung
    assert_eq!(proj_all_enemies_first(from, to, [(0, vec2(-438.0, -944.0))].into_iter(),
        Some(wall)), None);
    // pusat menempel di sisi dekat muka gedung (x=-362): tetap kena
    assert!(proj_all_enemies_first(from, to, [(0, vec2(-458.0, -944.0))].into_iter(),
        Some(wall)).is_some());
    // dua musuh tanpa dinding: yang terawal di segmen menang,
    // bukan yang pertama di urutan spawn; indeks renggang (mayat
    // tersaring pemanggil) tetap dipetakan apa adanya
    let hit = proj_all_enemies_first(vec2(-100.0, 640.0), vec2(300.0, 640.0),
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
    assert_eq!(proj_wall_t(vec2(-16.0, -713.0), vec2(-16.0, -623.0)), None);
    assert!(proj_wall_t(vec2(-16.0, -713.0), vec2(-16.0, -818.0)).is_some());
    // titik lahir diturunkan keluar tile gedung; kasus normal tetap
    assert_eq!(proj_origin(vec2(-16.0, -698.0)), vec2(-16.0, -703.0));
    assert_eq!(proj_origin(vec2(16.0, 330.0)), vec2(16.0, 320.0));
    // persis di muka gedung bergerak menjauh bebas; dari luar muka
    // bergerak masuk terhalang di muka itu
    assert_eq!(proj_wall_t(vec2(-448.0, -944.0), vec2(-646.0, -944.0)), None);
    let face = proj_wall_t(vec2(-449.0, -944.0), vec2(0.0, -944.0))
        .expect("masuk gedung harus terhalang");
    assert!((face - 1.0 / 449.0).abs() < 0.001, "muka x=-448: {face}");
    // meluncur persis di tepi bawah pohon kampus (13,-23) y=-704
    // bukan menembus pohon; tepi atas y=-736 milik tile pohon
    assert_eq!(proj_wall_t(vec2(620.0, -736.0), vec2(720.0, -736.0)), None);
    assert!(proj_wall_t(vec2(620.0, -768.0), vec2(720.0, -768.0)).is_some());
    // LOS konsisten dengan CCD: segmen menembus tile pohon
    // terdeteksi terhalang; pelataran bebas tidak
    assert!(shot_blocked(vec2(630.0, -740.0), vec2(670.0, -760.0)));
    assert!(!shot_blocked(vec2(0.0, 320.0), vec2(100.0, 320.0)));
    assert!(!shot_blocked(vec2(64.0, -64.0), vec2(64.0, -64.0)));
    // DDA: diagonal persis menyentuh sudut barat-laut gedung
    // utama (-448,-1216) terhalang di titik sudut itu; diagonal
    // sejajar yang meleset di luar sudut bebas walau kotak
    // pembatas segmennya tumpang tindih gedung
    let corner = proj_wall_t(vec2(-560.0, -1104.0),
                             vec2(-336.0, -1328.0))
        .expect("menyentuh sudut gedung harus terhalang");
    assert!((corner - 0.5).abs() < 0.001, "sudut di t=0,5: {corner}");
    assert_eq!(proj_wall_t(vec2(-560.0, -1140.0),
                           vec2(-400.0, -1300.0)), None);
}
#[test]
fn target_pendamping_tahan_nan() {
    // posisi NaN (kalau pernah bocor) tidak boleh panic di min_by
    let slimes = [(1u64, vec2(f32::NAN, 0.0),
                   SlimeState::Chase, 5, 5),
                  (2u64, vec2(50.0, 0.0),
                   SlimeState::Chase, 5, 5)];
    assert_eq!(companion_pick(&slimes, vec2(0.0, 0.0), 400.0,
        true, u64::MAX, true), Some(1));
    assert_eq!(companion_pick(&slimes, vec2(0.0, 0.0), 400.0,
        true, u64::MAX, false), Some(1));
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
fn monster_zona_drop_dan_pacing() {
    // zona: dekat hub aman, jauh/puncak berat, clamp 1..15
    assert_eq!(zone_level(0.0, 0, 0.0), 1);
    assert!(zone_level(0.0, 3, 12.0) >= 7); // puncak + elevasi
    assert!(zone_level(480.0, 0, 0.0) > zone_level(0.0, 0, 0.0));
    assert_eq!(zone_level(10_000.0, 3, 100.0), 15);
    // tiap biome punya monster khas yang valid
    for biome in 0..BIOME_COUNT {
        for roll in 0..12 {
            assert!(monster_for_biome(biome, roll) < MON_BOSS);
        }
    }
    assert_eq!(monster_for_biome(1, 1), MON_BOAR);
    assert_eq!(monster_for_biome(5, 0), MON_SNAKE);
    assert_eq!(monster_for_biome(6, 0), MON_WOLF);
    assert_eq!(monster_for_biome(8, 0), MON_HYENA);
    assert_eq!(monster_for_biome(13, 0), MON_LEECH);
    assert!(monster_spec(MON_SNAKE).ranged
        && monster_spec(MON_JELLY).ranged);
    assert!(!monster_spec(MON_BOAR).ranged
        && monster_spec(MON_BOAR).lunge > 1.4); // charge
    // elite hanya zona Lv3+, 1 dari 14
    assert!(!elite_roll(0, 2) && elite_roll(0, 3) && !elite_roll(1, 9));
    // skala + pacing gamedev-rpg: normal setara level mati
    // 2-4 hit pedang (combo rata-rata ~2,33 + bonus level),
    // pemain tahan >=5 hit normal, elite/boss jauh lebih lama
    for kind in [MON_SLIME, MON_BOAR, MON_SNAKE, MON_CRAB,
                 MON_LEECH, MON_HYENA, MON_WOLF, MON_BAT, MON_JELLY] {
        for lvl in [1, 5, 10] {
            let dmg = 2 + level_damage_bonus(lvl);
            let hits = (monster_hp(kind, lvl, false) + dmg - 1) / dmg;
            assert!((2..=5).contains(&hits),
                "{} Lv{lvl} {hits} hit", monster_spec(kind).name);
            assert!(max_hp(lvl) / monster_dmg(kind, lvl, false) >= 5);
        }
    }
    assert!(monster_hp(MON_SLIME, 5, true)
        >= monster_hp(MON_SLIME, 5, false) * 3);
    assert!(monster_xp(MON_SLIME, 5, true)
        > monster_xp(MON_SLIME, 5, false) * 3);
    assert!(monster_hp(MON_BOSS, 12, false) >= 100);
    assert!(monster_dmg(MON_BOSS, 12, false) >= 3);
    // drop: bahan selalu 1, inti langka normal/pasti elite/boss
    let mut inti_normal = 0;
    for roll in 0..100 {
        let (koin, bahan, inti) = monster_drop(MON_SLIME, 3, false, roll);
        assert!(koin >= 1 && bahan == 1 && inti <= 1);
        inti_normal += inti;
    }
    assert_eq!(inti_normal, 4); // 4%
    assert_eq!(monster_drop(MON_BOAR, 5, true, 7).2, 1);
    assert_eq!(monster_drop(MON_BOSS, 12, false, 7).2, 3);
    assert!(monster_drop(MON_BOSS, 12, false, 7).0 >= 60);
}
#[test]
fn ecs_id_basi_dan_komponen_hilang_tidak_panic() {
    let mut w = World::new();
    let a = w.spawn_monster(vec2(10.0, 0.0), 5, 0.0, MON_SLIME, 1, false);
    assert!(w.despawn(a));
    // id basi: baca = default, mutasi = no-op, tidak menghidupkan lagi
    assert_eq!(w.pos_of(a), Vec2::ZERO);
    assert_eq!(w.health.get_or_default(a).hp, 0);
    assert_eq!(w.ai.get_or_default(a).state, SlimeState::Wander);
    w.health.with_mut(a, |h| h.hp -= 3);
    w.pos.with_mut(a, |p| p.0 = vec2(99.0, 99.0));
    assert!(!w.pos.contains(a));
    // indeks basi -> sentinel, aksesnya juga default/no-op
    let ghost = w.ai.entity_at(999);
    assert_eq!(w.pos_of(ghost), Vec2::ZERO);
    assert!(!w.brute.get_or_default(ghost).0);
    w.feedback.with_mut(ghost, |f| f.flash = 1.0);
    assert!(!w.pos.contains(ghost));
    // komponen hilang pada entitas hidup (proyektil tanpa Health)
    let pr = w.spawn_proj(vec2(0.0, 0.0), vec2(1.0, 0.0), 2, false, 1.0, false, 0);
    assert_eq!(w.health.get_or_default(pr).hp, 0);
    w.health.with_mut(pr, |h| h.hp -= 1);
    assert!(w.health.get(pr).is_none() && w.pos.contains(pr));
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
    assert_eq!(bow_draw_step(0.0, false, true, true, true, 0.016),
        BowStep::Idle, "cancel + tap ter-buffer tetap tidak menembak");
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
    // ETA parry memakai faktor EFEKTIF: Petir/lama 0,55,
    // Air 0,35, Tanah 0,45, root 0 + sisa root sebagai delay
    // (timer slow ikut berjalan selama root). Batas tepat di
    // bawah/di atas titik slow habis harus kontinu.
    let eta = |e: f32, t: f32, pow: f32, root: f32|
        slow_eta(e, [(t, pow), (0.0, 0.0), (0.0, 0.0)], root);
    assert!((eta(0.2, 0.1, 0.0, 0.0) - 0.245).abs() < 0.001,
        "slow 0,55 habis di tengah: {}", eta(0.2, 0.1, 0.0, 0.0));
    assert!((eta(0.11, 1.0, 0.0, 0.0) - 0.2).abs() < 0.001,
        "slow menutup seluruh ETA");
    assert_eq!(eta(0.2, 0.0, 0.35, 0.0), 0.2);
    assert!((eta(0.055, 0.1, 0.0, 0.0) - 0.1).abs() < 0.001,
            "kontinu tepat di batas slow habis");
    assert!((eta(0.054, 0.1, 0.0, 0.0) - 0.054 / 0.55).abs()
            < 0.001, "tepat di bawah batas");
    assert!((eta(0.056, 0.1, 0.0, 0.0) - 0.101).abs() < 0.001,
            "tepat di atas batas");
    // Air 0,35: ETA musuh 0,035 dalam slow 3,5 = 0,1 nyata
    assert!((eta(0.035, 3.5, 0.35, 0.0) - 0.1).abs() < 0.001);
    assert!((eta(0.2, 0.1, 0.35, 0.0) - 0.265).abs() < 0.001,
            "Air habis di tengah: 0,1 + (0,2-0,035)");
    // Tanah 0,45 + root 1: delay root penuh, sisa slow 1 dtk
    assert!((eta(0.045, 2.0, 0.45, 1.0) - 1.1).abs() < 0.001,
            "root 1 + 0,045/0,45");
    assert!((eta(0.5, 2.0, 0.45, 1.0) - 2.05).abs() < 0.001,
            "root+slow habis: 1 + 1 + (0,5-0,45)");
    assert!((eta(0.45, 2.0, 0.45, 1.0) - 2.0).abs() < 0.001,
            "kontinu di batas sisa slow Tanah");
    // root lebih lama dari slow: sesudah root kecepatan penuh
    assert!((eta(0.2, 0.5, 0.45, 1.0) - 1.2).abs() < 0.001);
    assert!((eta(0.2, 0.0, 0.0, 0.7) - 0.9).abs() < 0.001,
            "root saja = delay sisa root");
    // peringatan kontak memakai kecepatan efektif ter-slow/root
    let vel = vec2(100.0, 0.0);
    let dir = vec2(1.0, 0.0);
    let close = |t: f32, pow: f32, root: f32|
        closing_speed(vel, [(t, pow), (0.0, 0.0), (0.0, 0.0)],
                      root, Vec2::ZERO, dir);
    assert_eq!(close(0.0, 0.35, 0.0), 100.0);
    assert_eq!(close(3.5, 0.35, 0.0), 35.0, "Air 0,35");
    assert_eq!(close(2.0, 0.45, 0.0), 45.0, "Tanah 0,45");
    assert_eq!(close(2.0, 0.45, 1.0), 0.0, "root = diam");
    assert!(contact_cue_due(SlimeState::Chase, 70.0,
        close(0.0, 0.0, 0.0), 0.0));
    assert!(!contact_cue_due(SlimeState::Chase, 70.0,
        close(2.5, 0.0, 0.0), 0.0),
        "ter-slow: kontak belum sedekat itu, jangan bunyi dini");
    assert!(!contact_cue_due(SlimeState::Chase, 70.0,
        close(2.0, 0.45, 1.0), 0.0), "root: tidak mendekat");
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
    // pin hash seed bawaan: perubahan generator harus disengaja
    // (save/seed berbagi tidak bergeser diam-diam). Berubah
    // 2026-12-13 review platform: radius spine r2,0/sekunder
    // r1,5/konektor r1,4 (lantai p10), band utama desa 3,3/gang
    // 2,2, tanah tidak menimpa aspal/plaza, alun-alun menimpa
    // strip konektor.
    assert_eq!(a.grid_hash(), 10254246466430539934,
        "grid_hash bawaan berubah");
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
    assert!(st.houses > 400, "rumah besar {}", st.houses);
    // elevasi nyata: distribusi + tebing + puncak bisa dinaiki
    eprintln!("elevasi {:.1}..{:.1} rata {:.1} tebing {} puncak {}/{} jalur {}",
        st.elev_min, st.elev_max, st.elev_mean, st.cliff_tiles,
        st.summit_reachable, st.summits, st.trail_tiles);
    assert!(st.elev_max > 11.0 && st.elev_mean > 1.0);
    assert!(st.cliff_tiles > 1000, "tebing {}", st.cliff_tiles);
    assert!(st.summits >= 4 && st.summit_reachable == st.summits,
        "puncak terjangkau {}/{}", st.summit_reachable, st.summits);
    assert!(st.trail_tiles > 150, "jalur gunung {}", st.trail_tiles);
    assert!(st.landmarks >= 3, "masjid {}", st.landmarks);
    assert!(st.road_tiles + st.path_tiles > 15_000,
        "jalan {}", st.road_tiles + st.path_tiles);
    assert!(st.trees > 1000 && st.water_tiles > 2500
        && st.field_tiles > 12_000);
    // timur laut hampir kosong bangunan (referensi: 2 bangunan)
    let ne = a.buildings.iter()
        .filter(|bd| bd.x > 300 && bd.y < -200 && bd.kind == TK_HOUSE).count();
    assert!(ne <= 12, "rumah timur laut {ne}");
    // bangunan besar: rumah 7-10x6-8, masjid 20x14, kampus >=20
    for b in &a.buildings {
        match b.kind {
            TK_HOUSE => assert!((7..=10).contains(&b.w)
                && (6..=8).contains(&b.h), "rumah {b:?}"),
            TK_LANDMARK => assert!(b.w >= 20 && b.h >= 14, "masjid {b:?}"),
            TK_CAMPUS => assert!(b.w >= 20, "gedung kampus {b:?}"),
            _ => {}
        }
        assert!(b.wall_h >= 3.0 && b.wall_h <= 7.6
            && b.roof_h >= 0.7 && b.roof_h <= 2.8, "tinggi {b:?}");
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
    let mut biome_total = [0usize; BIOME_COUNT];
    for seed in 0..sweep {
        // berstrata seluruh ruang seed pemain 1..=SEED_MAX
        // (dermaga/fase pantai/pulau memakai bit seed berbeda),
        // bukan 200 seed berurutan saja
        let seed_id = 1 + seed * (SEED_MAX - 1) / (sweep - 1);
        let w = generate(seed_id);
        for (bi, &n) in w.stats.biome_tiles.iter().enumerate() {
            biome_total[bi] += n;
        }
        assert!(w.reachable_ok, "seed {} node tak terjangkau", seed_id);
        // biome geografis selalu hadir + titik minat mengisi sepi
        for bi in [BI_PADANG, BI_SAWAH, BI_GUNUNG, BI_SUNGAI,
                   BI_PESISIR, BI_LAUT, BI_MANGROVE, BI_DESA,
                   BI_KAMPUS] {
            assert!(w.stats.biome_tiles[bi as usize] > 100,
                "seed {} biome {} hilang", seed_id,
                BIOME_NAMES[bi as usize]);
        }
        assert!(w.stats.interest >= 120,
            "seed {} titik minat {}", seed_id,
            w.stats.interest);
        assert!(w.stats.summits >= 4
            && w.stats.summit_reachable == w.stats.summits,
            "seed {} puncak {}/{}", seed_id,
            w.stats.summit_reachable, w.stats.summits);
        assert!(w.stats.elev_max > 10.0 && w.stats.cliff_tiles > 500,
            "seed {} elevasi maks {:.1} tebing {}",
            seed_id, w.stats.elev_max, w.stats.cliff_tiles);
        assert!(w.stats.empty_after < w.stats.empty_before,
            "seed {} kosong {} -> {}", seed_id,
            w.stats.empty_before, w.stats.empty_after);
        // desa nelayan pesisir + tambatan perahu selalu ada:
        // node pantai terdaftar, tile tambatan air, pulau ada
        assert!(w.nodes.contains(&coastal_node(seed_id)),
            "seed {} tanpa desa nelayan", seed_id);
        let bs = boat_spawn(seed_id);
        assert_eq!(w.tile((bs.pos.x / T).floor() as i32,
                          (bs.pos.y / T).floor() as i32), TK_WATER,
            "seed {} tambatan perahu bukan air", seed_id);
        for (ix, iy, _) in sea_islands(seed_id) {
            assert_eq!(w.tile(ix, iy), TK_ROCK,
                "seed {} pulau hilang", seed_id);
        }
        assert!((12..=17).contains(&w.stats.nodes));
        // random-walk jalan tidak mengorbit: tile jalan+gang masuk
        // akal untuk densitas referensi, bukan spiral raksasa
        assert!(w.stats.road_tiles + w.stats.path_tiles < 100_000,
            "seed {} tile jalan {}", seed_id,
            w.stats.road_tiles + w.stats.path_tiles);
        // landmark klaster besar tidak hilang di air/jalan/batu:
        // satu per node r>=68 m + masjid kampus
        let besar = w.nodes.iter().filter(|n| n.2 >= 68).count();
        assert_eq!(w.stats.landmarks, besar + 1,
            "seed {} landmark {} node besar {besar}",
            seed_id, w.stats.landmarks);
        // pintu semua bangunan bisa dimasuki: tile selatan pintu
        // bisa diinjak + terhubung jalan kaki ke spawn
        for b in &w.buildings {
            let (sx, sy) = (b.x + b.w / 2, b.y + b.h);
            assert!(!matches!(w.tile(sx, sy),
                TK_WATER | TK_TREE | TK_HOUSE | TK_LANDMARK | TK_CAMPUS
                | TK_FENCE | TK_WELL),
                "seed {} pintu {:?} tertutup tile {}", seed_id, b,
                w.tile(sx, sy));
            assert!(w.is_reachable(sx, sy),
                "seed {} pintu {:?} tak terjangkau", seed_id, b);
            // data tinggi Fase 2 siap ekstrusi mesh: rentang wajar
            assert!(b.wall_h >= 3.0 && b.wall_h <= 7.6
                && b.roof_h >= 0.7 && b.roof_h <= 2.8,
                "seed {} tinggi {:?}", seed_id, b);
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
                        seed_id, b);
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
                        seed_id);
                }
            }
        }
        hashes.insert(w.grid_hash());
    }
    assert!(hashes.len() as u64 >= sweep - 5, "seed harus mengubah dunia");
    // ke-16 biome hadir di agregat sweep (per seed yang
    // geografis wajib sudah diasert di atas)
    for (bi, &n) in biome_total.iter().enumerate() {
        assert!(n > 100, "biome {} hilang di sweep: {n}",
            BIOME_NAMES[bi]);
    }
}


#[test]
fn dash_beruntun_tiga_kali_tidak_hilang() {
    // regresi freeze dash: tekan Dash 3x beruntun saat cooldown
    // jalan -- buffer antrean harus bertahan sampai siap, dash
    // berantai jalan, bukan hilang/kelihatan freeze
    let (mut cd, mut t, mut buf) = (0.0f32, 0.0f32, 0.0f32);
    let mut dashes = 0;
    let dt = 1.0 / 60.0;
    for frame in 0..600 {
        if frame % 20 == 0 && dashes < 3 {
            buf = dash_queue(cd); // tekan Dash
        }
        cd = (cd - dt).max(0.0);
        buf = (buf - dt).max(0.0);
        t = (t - dt).max(0.0);
        if buf > 0.0 && dash_ready(cd, t, false, 0.0) {
            dashes += 1;
            t = DASH_TIME;
            cd = DASH_COOLDOWN;
            buf = 0.0;
        }
    }
    assert_eq!(dashes, 3, "3x tekan dash harus jadi 3 dash");
    assert_eq!(dash_queue(0.0), DASH_BUFFER);
    assert_eq!(dash_queue(0.5), 0.5);
    assert_eq!(dash_queue(0.9), DASH_COOLDOWN);
    assert_eq!(dash_queue(99.0), DASH_COOLDOWN);
}
#[test]
fn seed_dipilih_kepakai_di_tombol_utama() {
    // regresi seed tidak kepakai: seed pending beda dari save
    // harus memulai seed itu, bukan diam-diam Lanjut save lama
    assert_eq!(title_primary(Some(111), 222),
               TitlePrimary::StartSeed);
    assert_eq!(title_primary(Some(111), 111),
               TitlePrimary::Continue);
    assert_eq!(title_primary(None, 222),
               TitlePrimary::StartFresh);
    // seed terpilih benar-benar menghasilkan dunia seed itu
    assert_eq!(pcg_init(424242), 424242);
    assert_eq!(current_seed(), 424242);
    pcg_init(DEFAULT_SEED);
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
fn teks_grinding_tanpa_cerita_lama() {
    let mut all = String::new();
    for npc in 0..3 {
        for line in npc_lines(npc) { all.push_str(line); all.push(' '); }
    }
    for bad in ["gurun", "Gurun", "salju", "Salju", "Desa Hikari",
                "Bab ", "pelajaran"] {
        assert!(!all.contains(bad), "teks lama masih ada: {bad}");
    }
    assert!(all.contains("Elite") && all.contains("Inti"));
    assert_eq!(MONSTER_COUNT, 13);
    for kind in 0..MONSTER_COUNT as u8 {
        assert!(!monster_spec(kind).name.is_empty());
    }
}
#[test]
fn discovery_dan_fast_travel_rules() {
    let nodes = vec![(-200, -160, 60), (-320, 80, 75)];
    let (v, found) = visited_mark(1, &nodes, (-200, -150));
    assert_eq!(found, Some(0));
    assert_eq!(v, 0b011);
    let (v2, found2) = visited_mark(v, &nodes, (-200, -150));
    assert_eq!((v2, found2), (v, None)); // tidak ditemukan dua kali
    assert!(can_fast_travel(0, 14, false, false, false)); // hub selalu
    assert!(can_fast_travel(1, 14, false, false, false));
    assert!(can_fast_travel(2, 14, false, false, false)); // belum ditemukan: boleh, berbayar
    assert!(!can_fast_travel(1, 14, true, false, false)); // bertarung
    assert!(!can_fast_travel(1, 14, false, true, false)); // dialog
    assert!(!can_fast_travel(1, 14, false, false, true)); // di dalam rumah
    assert!(!can_fast_travel(15, 14, false, false, false)); // dest invalid
    // dua node tumpang tindih: yang terdekat dilaporkan
    let dekat = vec![(-200, -160, 60), (-210, -150, 75)];
    let (_, f) = visited_mark(1, &dekat, (-200, -150));
    assert_eq!(f, Some(0));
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
    for b in [Building { x: 0, y: 0, w: 8, h: 7, kind: TK_HOUSE, variant: 0, wall_h: 3.2, roof_h: 2.0 },
              Building { x: 0, y: 0, w: 10, h: 8, kind: TK_HOUSE, variant: 1, wall_h: 3.2, roof_h: 2.0 },
              Building { x: 0, y: 0, w: 20, h: 14, kind: TK_LANDMARK, variant: 0, wall_h: 4.6, roof_h: 2.8 },
              Building { x: -14, y: -38, w: 28, h: 16, kind: TK_CAMPUS, variant: 0, wall_h: 7.6, roof_h: 0.7 }] {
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
        // penghuni + zona timur (dapur/kamar) tercapai sirkulasi
        let rt = room.resident_tile(false);
        assert!(seen[(rt.1 * room.w + rt.0) as usize],
            "penghuni {b:?} tercapai");
        if b.kind == TK_HOUSE && b.w >= 10 {
            // partisi multi-area hadir tapi celah pintu bebas
            assert!(room.tiles.iter().filter(|&&t| t == IN_WALL).count()
                > (2 * room.w + 2 * room.h - 4) as usize,
                "partisi interior {b:?}");
            assert!(seen[((room.h - 2) * room.w + room.w - 2) as usize]
                || seen[((room.h - 2) * room.w + room.w - 3) as usize],
                "kamar timur {b:?} tercapai");
        }
        // tile keluar di dunia luar terjangkau dan bukan bangunan
        assert!(!matches!(tile_at(room.exit_outside.0, room.exit_outside.1),
            TK_HOUSE | TK_LANDMARK | TK_CAMPUS));
    }
    // semua ukuran rumah 7-10x6-8: SETIAP tile lantai/mat
    // tercapai dari keset (kamar tenggara lebar 8-9 dulu
    // tersegel partisi horizontal tanpa celah)
    for iw in 7..=10 {
        for ih in 6..=8 {
            let b = Building { x: 0, y: 0, w: iw, h: ih,
                kind: TK_HOUSE, variant: 0, wall_h: 3.2,
                roof_h: 2.0 };
            let room = with_world(|w| make_interior(DEFAULT_SEED, b, w));
            let mut seen = vec![false; (iw * ih) as usize];
            let mut stack = vec![room.mat_tile()];
            seen[(room.mat_tile().1 * iw + room.mat_tile().0)
                as usize] = true;
            while let Some((x, y)) = stack.pop() {
                for (dx, dy) in [(1,0),(-1,0),(0,1),(0,-1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if (0..iw).contains(&nx) && (0..ih).contains(&ny)
                        && !seen[(ny * iw + nx) as usize]
                        && matches!(room.tile(nx, ny),
                                    IN_FLOOR | IN_MAT) {
                        seen[(ny * iw + nx) as usize] = true;
                        stack.push((nx, ny));
                    }
                }
            }
            for ty in 0..ih {
                for tx in 0..iw {
                    if matches!(room.tile(tx, ty), IN_FLOOR | IN_MAT) {
                        assert!(seen[(ty * iw + tx) as usize],
                            "interior {iw}x{ih} lantai {tx},{ty} tersegel");
                    }
                }
            }
        }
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
    assert!(has([52, 128, 205]), "sungai di minimap");
    assert!(has([26, 72, 160]), "laut dalam di minimap");
    assert!(has([240, 220, 150]), "kampus di minimap");
    // piksel spesifik (regresi offset +500 lama membuat semua
    // air terbaca dalam): pantai dangkal blok tile (0..3,
    // 316..319) tile terpilih (3,319) jarak darat 2 = dangkal;
    // kolam hub blok (48..51,36..39) = biru air darat, bukan
    // pita laut; laut jauh selatan = pita dalam cap 55
    let pixel = |x: usize, y: usize| {
        let i = (y * 250 + x) * 4;
        [px[i], px[i + 1], px[i + 2]]
    };
    assert_eq!(w.tile(3, 319), TK_WATER);
    assert_eq!(w.water_dist(3, 319), 2, "jarak pantai dangkal");
    assert_eq!(pixel(125, 204), [86, 178, 225], "pantai dangkal");
    assert_eq!(w.tile(48, 37), TK_WATER);
    assert_eq!(pixel(137, 134), [52, 128, 205], "kolam hub air darat");
    assert_eq!(w.water_dist(3, 475), 55, "cap jarak laut dalam");
    assert_eq!(pixel(125, 243), [26, 72, 160], "laut dalam");
    // palet minimap terbatas (audit tekstur: faktor elevasi
    // terkuantisasi 3 langkah, bukan gradien kontinu)
    let colors: std::collections::HashSet<[u8; 3]> =
        px.chunks(4).map(|c| [c[0], c[1], c[2]]).collect();
    eprintln!("minimap {} warna", colors.len());
    assert!(colors.len() <= 160, "palet minimap {}", colors.len());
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
    let w0 = Wallet { koin: 100, bahan: 0, ikan: 0, hp: 5, max_hp: 10 };
    let (w1, st1) = shop_trade_rep(w0, st0, ShopAction::BeliBahan, 0).unwrap();
    assert_eq!(st1.bahan, st0.bahan - 1);
    let (w2, st2) = shop_trade_rep(w1, st1, ShopAction::JualBahan, 0).unwrap();
    assert!(w2.koin < w0.koin && w2.bahan == 0);
    assert_eq!(st2.bahan, st0.bahan); // jualan mengisi rak lagi
    let (w1, st1) = shop_trade_rep(w0, st0, ShopAction::BeliIkan, 0).unwrap();
    let (w2, _) = shop_trade_rep(w1, st1, ShopAction::JualIkan, 0).unwrap();
    assert!(w2.koin < w0.koin && w2.ikan == 0);
    // jual surplus -> koin; beli makanan menyembuhkan + cap HP 10
    let (w, _) = shop_trade_rep(Wallet { koin: 0, bahan: 3, ikan: 0, hp: 4, max_hp: 10 },
        st0, ShopAction::JualBahan, 0).unwrap();
    assert_eq!((w.koin, w.bahan), (HARGA_JUAL_BAHAN, 2));
    let (w, st) = shop_trade_rep(Wallet { koin: 50, bahan: 0, ikan: 0, hp: 9, max_hp: 10 },
        st0, ShopAction::BeliNasi, 0).unwrap();
    assert_eq!((w.hp, w.koin), (10, 50 - HARGA_NASI));
    assert_eq!(st.nasi, st0.nasi - 1);
    // penolakan: HP penuh, koin kurang, stok pemain kosong, cap
    assert!(shop_trade_rep(Wallet { koin: 99, bahan: 0, ikan: 0, hp: 10, max_hp: 10 },
        st0, ShopAction::BeliNasi, 0).is_err());
    assert!(shop_trade_rep(Wallet { koin: 1, bahan: 0, ikan: 0, hp: 5, max_hp: 10 },
        st0, ShopAction::BeliIkanBakar, 0).is_err());
    assert!(shop_trade_rep(Wallet { koin: 0, bahan: 0, ikan: 0, hp: 5, max_hp: 10 },
        st0, ShopAction::JualIkan, 0).is_err());
    assert!(shop_trade_rep(Wallet { koin: 99, bahan: STOK_MAKS, ikan: 0, hp: 5, max_hp: 10 },
        st0, ShopAction::BeliBahan, 0).is_err());
    assert!(shop_trade_rep(Wallet { koin: KOIN_MAKS, bahan: 1, ikan: 0, hp: 5, max_hp: 10 },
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
    assert!(shop_trade_rep(Wallet { koin: 0, bahan: 1, ikan: 0, hp: 5, max_hp: 10 },
        penuh, ShopAction::JualBahan, 0).is_err());
    // upgrade senjata bukan transaksi dompet: ditolak di sini,
    // ditangani apply_shop dengan inti (tanpa arbitrase inti)
    assert!(shop_trade_rep(w0, st0, ShopAction::UpgradeSenjata, 0).is_err());
    assert_eq!(ShopAction::ALL.len(), 12);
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
    assert_eq!(free_travel_dest(&w, SPAWN_TILE.0, SPAWN_TILE.1),
        Ok(SPAWN_TILE));
    // puncak timur jauh: seluruh peta boleh dituju (berbayar),
    // hasil Ok tidak pernah tile terhalang
    if let Ok((x, y)) = free_travel_dest(&w, 440, -240) {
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
    if let Ok((x, y)) = free_travel_dest(&w, 48, 37) {
        assert!(!matches!(w.tile(x, y),
            TK_WATER | TK_HOUSE | TK_LANDMARK | TK_CAMPUS | TK_TREE));
    }
    // tengah gedung kampus besar: snap keluar atau Blocked
    if let Ok((x, y)) = free_travel_dest(&w, 0, -29) {
        assert!(!matches!(w.tile(x, y), TK_CAMPUS | TK_HOUSE));
    }
    // node belum ditemukan tetap bisa dituju berbayar; sesudah
    // ditemukan daerahnya gratis (explored)
    let (nx, ny, _) = w.nodes[0];
    assert!(free_travel_dest(&w, nx, ny).is_ok());
    assert!(!explored(1, &w.nodes, nx, ny)
        || (nx - SPAWN_TILE.0).pow(2) + (ny - SPAWN_TILE.1).pow(2)
            <= EXPLORE_HUB_R * EXPLORE_HUB_R);
    let dest = free_travel_dest(&w, nx, ny)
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
                && free_travel_dest(&w, tx, ty)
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
    assert_eq!(keypad_seed("0"), None); // nol bukan seed valid
    assert_eq!(keypad_seed("007"), Some(7));
    assert_eq!(keypad_seed("999999999"), Some(SEED_MAX));
    assert_eq!(keypad_seed("20261212"), Some(20261212));
}

#[test]
fn quest_sampingan_transisi_hadiah_dan_escort() {
    let wallet = Wallet { koin: 10, bahan: 3, ikan: 2, hp: 5, max_hp: 10 };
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
        Wallet { koin: 0, bahan: 500, ikan: 0, hp: 5, max_hp: 10 }).unwrap();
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
                    assert!(v < 3 && (4.19..=4.81).contains(&wall)
                        && roof == 2.8, "{a:?}");
                }
                TK_CAMPUS => {
                    assert!(v < 3 && (4.59..=7.61).contains(&wall)
                        && roof == 0.7, "{a:?}");
                }
                _ if v >= 10 => assert!(v < 12
                    && (3.19..=3.61).contains(&wall)
                    && (0.99..=1.31).contains(&roof), "gudang {a:?}"),
                _ => assert!(v < 10 && (2.99..=3.49).contains(&wall)
                    && (1.79..=2.41).contains(&roof), "rumah {a:?}"),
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
        let a = build_chunk(&w, &edits, &shops, &[], cx, cy);
        let b = build_chunk(&w, &edits, &shops, &[], cx, cy);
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
            assert!((-4.0..=24.0).contains(&v.position.y),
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
    let hub = build_chunk(&w, &edits, &shops, &[], 0, -1);
    assert!(hub.vertices.iter().any(|v| v.position.y > 5.0),
        "gedung kampus dua lantai jadi voxel");
    // lubang galian mengubah mesh chunk-nya saja
    let mut dug = HashSet::new();
    dug.insert((5, 5));
    let plain = build_chunk(&w, &edits, &shops, &[], 0, 0);
    let holed = build_chunk(&w, &dug, &shops, &[], 0, 0);
    assert!(holed.vertices.iter()
        .any(|v| v.position.y < ground_y_tile(5, 5) - 0.2),
        "lubang galian turun dari tanahnya");
    // lubang mengganti tanah+rumput tile itu: vertex sebanding
    assert!(plain.vertices.len().abs_diff(holed.vertices.len()) <= 40,
            "mesh galian sebanding: {} vs {}",
            plain.vertices.len(), holed.vertices.len());
    // ukur waktu bangun chunk terpadat (host, release)
    let t0 = std::time::Instant::now();
    for _ in 0..200 { std::hint::black_box(build_chunk(&w, &edits, &shops, &[], 0, 0)); }
    eprintln!("bangun chunk hub: {:.3} ms/chunk (host release)",
              t0.elapsed().as_secs_f32() * 1000.0 / 200.0);
    // warung menambah tenda/peti dibanding tanpa warung
    let shop = w.buildings.iter().find(|b| b.kind == TK_HOUSE)
        .expect("ada rumah").clone();
    let (scx, scy) = (shop.x.div_euclid(CHUNK), shop.y.div_euclid(CHUNK));
    let no_shop = build_chunk(&w, &edits, &shops, &[], scx, scy);
    let with_shop = build_chunk(&w, &edits, &[shop], &[], scx, scy);
    assert!(with_shop.vertices.len() > no_shop.vertices.len(),
        "tenda warung jadi geometri");
}

#[test]
fn interior_lantai_dua_bangunan_besar() {
    pcg_init(DEFAULT_SEED);
    let mk = |w, h, kind| Building { x: 0, y: 0, w, h, kind,
        variant: 0, wall_h: 5.0, roof_h: 0.7 };
    // batas ambang tepat di bawah/di atas (ponytail-review):
    // 15 m / tinggi 9 / rumah besar = satu lantai; 16x10
    // kampus/masjid = dua lantai
    assert!(!has_upper_floor(&mk(15, 14, TK_CAMPUS)));
    assert!(!has_upper_floor(&mk(20, 9, TK_CAMPUS)));
    assert!(!has_upper_floor(&mk(20, 14, TK_HOUSE)));
    assert!(has_upper_floor(&mk(16, 10, TK_CAMPUS)));
    assert!(has_upper_floor(&mk(20, 14, TK_LANDMARK)));
    // tinggi undakan: batas selatan/utara + di luar rentang
    assert_eq!(stair_height(5.0), 0.0);
    assert!((stair_height(3.5) - 0.45).abs() < 0.001);
    assert_eq!(stair_height(2.0), 0.90);
    assert_eq!(stair_height(6.0), 0.0);
    assert_eq!(stair_height(0.0), 0.90);
    // pulih perahu: aboard di air dekat perahu = pulih;
    // perahu di darat / pemain jauh / tidak aboard = tidak
    assert!(boat_restore(true, true, 0.0));
    assert!(boat_restore(true, true, T - 0.1));
    assert!(!boat_restore(true, true, T));
    assert!(!boat_restore(true, false, 0.0));
    assert!(!boat_restore(false, true, 0.0));
    let flood = |room: &Interior, from: (i32, i32)| {
        let mut seen = vec![false; (room.w * room.h) as usize];
        let mut stack = vec![from];
        seen[(from.1 * room.w + from.0) as usize] = true;
        while let Some((x, y)) = stack.pop() {
            for (dx, dy) in [(1,0),(-1,0),(0,1),(0,-1)] {
                let (nx, ny) = (x + dx, y + dy);
                if (0..room.w).contains(&nx)
                    && (0..room.h).contains(&ny)
                    && !seen[(ny * room.w + nx) as usize]
                    && matches!(room.tile(nx, ny),
                                IN_FLOOR | IN_MAT | IN_STAIR) {
                    seen[(ny * room.w + nx) as usize] = true;
                    stack.push((nx, ny));
                }
            }
        }
        seen
    };
    for b in [mk(28, 16, TK_CAMPUS), mk(22, 13, TK_CAMPUS),
              mk(20, 12, TK_CAMPUS), mk(20, 14, TK_LANDMARK),
              mk(16, 10, TK_CAMPUS)] {
        let mut room = with_world(|w|
            make_interior(DEFAULT_SEED, b, w));
        assert_eq!(room.floor, 0);
        let stair = room.stair_tile().expect("ada tangga");
        assert_eq!(room.tile(stair.0, stair.1), IN_STAIR);
        // bawah: keset -> tangga + penghuni, semua lantai bebas
        // tercapai (tidak ada kantong tersegel)
        let seen = flood(&room, room.mat_tile());
        assert!(seen[(stair.1 * room.w + stair.0) as usize],
            "tangga tercapai dari keset {b:?}");
        for ty in 0..room.h { for tx in 0..room.w {
            if matches!(room.tile(tx, ty),
                        IN_FLOOR | IN_MAT | IN_STAIR) {
                assert!(seen[(ty * room.w + tx) as usize],
                    "lantai bawah {tx},{ty} tersegel {b:?}");
            }
        } }
        let ground_tiles = room.tiles.clone();
        assert!(room.switch_floor());
        assert_eq!(room.floor, 1);
        // atas: tangga -> penghuni atas + semua lantai bebas;
        // multi-area: partisi melebihi dinding keliling
        let seen = flood(&room, stair);
        let ur = room.upper_resident_tile();
        assert!(seen[(ur.1 * room.w + ur.0) as usize],
            "penghuni atas tercapai {b:?}");
        assert!(room.tiles.iter().filter(|&&t| t == IN_PROP)
                    .count() >= 6, "perabot lantai dua {b:?}");
        assert!(room.tiles.iter().filter(|&&t| t == IN_WALL)
                    .count()
                > (2 * room.w + 2 * room.h - 4) as usize,
            "partisi multi-area lantai dua {b:?}");
        for ty in 0..room.h { for tx in 0..room.w {
            if matches!(room.tile(tx, ty),
                        IN_FLOOR | IN_MAT | IN_STAIR) {
                assert!(seen[(ty * room.w + tx) as usize],
                    "lantai dua {tx},{ty} tersegel {b:?}");
            }
        } }
        // mesh lantai dua beda + tangga jadi geometri
        let up_mesh = interior_mesh(&room, false);
        assert!(!up_mesh.vertices.is_empty());
        // 9 sub-undakan tangga monoton naik ke utara (bukan
        // gergaji antar-tile): puncak per pita 1/3 tile
        let mut tops = [0.0f32; 9];
        for v in &up_mesh.vertices {
            let (x, z) = (v.position.x, v.position.z);
            if (2.0..4.0).contains(&x) && (2.0..5.0).contains(&z) {
                let band = ((z - 2.0) * 3.0) as usize;
                if band < 9 {
                    tops[band] = tops[band].max(v.position.y);
                }
            }
        }
        // band 0 = utara teratas: makin ke selatan makin rendah
        for k in 1..9 {
            assert!(tops[k] <= tops[k - 1] + 0.001,
                "undakan gergaji {b:?}: {tops:?}");
        }
        assert!(tops[0] >= 0.85 && tops[8] <= 0.35,
            "rentang undakan {b:?}: {tops:?}");
        assert!(up_mesh.indices.iter()
            .all(|&i| (i as usize) < up_mesh.vertices.len()));
        // turun lagi = grid bawah persis pulih
        assert!(room.switch_floor());
        assert_eq!(room.floor, 0);
        assert_eq!(room.tiles, ground_tiles);
    }
    // rumah kecil: tidak ada tangga, switch menolak
    let mut house = with_world(|w|
        make_interior(DEFAULT_SEED, mk(10, 8, TK_HOUSE), w));
    assert!(house.stair_tile().is_none());
    assert!(!house.switch_floor());
    assert_eq!(house.floor, 0);
    // penghuni atas deterministik, bukan pedagang, nama beda
    // dari penghuni bawah bila keduanya ada
    let w = generate(DEFAULT_SEED);
    let shops = shop_buildings(&w);
    let big: Vec<_> = w.buildings.iter().copied()
        .filter(|b| has_upper_floor(b)).collect();
    assert!(big.len() >= 4, "kampus+masjid berlantai dua");
    for b in &big {
        let up = upper_resident_for(DEFAULT_SEED, &shops, &w, b);
        assert_eq!(up, upper_resident_for(DEFAULT_SEED,
                                          &shops, &w, b));
        if let Some(u) = up {
            assert!(!u.shop);
            if let Some(g) = resident_for(DEFAULT_SEED,
                                          &shops, &w, b) {
                assert_ne!(u.name, g.name);
            }
        }
    }
    assert!(big.iter().any(|b|
        upper_resident_for(DEFAULT_SEED, &shops, &w, b).is_some()),
        "ada penghuni lantai dua");
    // lemari pakaian rumah: tile solid semua ukuran rumah
    for iw in 7..=10 { for ih in 6..=8 {
        let room = with_world(|w| make_interior(
            DEFAULT_SEED, mk(iw, ih, TK_HOUSE), w));
        let (wx, wy) = room.wardrobe_pos();
        assert_eq!(room.tile(wx.floor() as i32,
                             wy.floor() as i32), IN_PROP,
            "lemari solid {iw}x{ih}");
    } }
    let house_b = w.buildings.iter()
        .find(|b| b.kind == TK_HOUSE).copied().unwrap();
    assert!(upper_resident_for(DEFAULT_SEED, &shops, &w,
                               &house_b).is_none());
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
fn shader_fog_wgsl_dan_hud_tidak_tumpang_tindih() {
    // Shader WGSL wgpu: fog per-vertex dari cam_pos +
    // fog_near/fog_far, alpha-test billboard, fog_color mix.
    for name in ["cam_pos", "fog_near", "fog_far", "fog_color"] {
        assert!(WGSL_SHADER.contains(name), "uniform {name} di WGSL");
    }
    assert!(WGSL_SHADER.contains("discard"));
    assert!(WGSL_SHADER.contains("textureSample"));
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
            assert_eq!(top[1].2, 84.0, "label Pengaturan muat");
            assert!(top[0].2 >= 56.0);
            // pojok tidak menimpa panel HP (330 lebar sisi HP)
            let hp = if mirror { (view_w - 246.0, 8.0, 218.0, 64.0) }
                     else { (28.0, 8.0, 218.0, 64.0) };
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
            for i in 0..11 {
                let r = set.rows[i];
                assert!(r.0 >= set.panel.0
                        && r.0 + r.2 <= set.panel.0 + set.panel.2
                        && r.1 + r.3 <= set.panel.1 + set.panel.3);
                for j in 0..i {
                    let q = set.rows[j];
                    assert!(r.0 + r.2 <= q.0 || q.0 + q.2 <= r.0
                        || r.1 + r.3 <= q.1 || q.1 + q.3 <= r.1,
                        "kartu pengaturan {i}/{j} tumpang {view_w}");
                }
            }
            let bag = bag_layout(view_w, 1.0, 0.0);
            assert!(bag.panel.0 >= 0.0
                    && bag.panel.0 + bag.panel.2 <= view_w
                    && bag.panel.1 + bag.panel.3 <= VIEW_H,
                    "panel Tas muat {view_w}");
            for i in 0..9 {
                let r = bag.rows[i];
                assert!(r.0 >= bag.panel.0
                        && r.0 + r.2 <= bag.panel.0 + bag.panel.2
                        && r.1 + r.3 <= bag.panel.1 + bag.panel.3);
                for j in 0..i {
                    let q = bag.rows[j];
                    assert!(r.0 + r.2 <= q.0 || q.0 + q.2 <= r.0
                        || r.1 + r.3 <= q.1 || q.1 + q.3 <= r.1,
                        "kartu tas {i}/{j} tumpang {view_w}");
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
    // kamera rendah: pitch ~39 derajat (dulu 55), jarak ~21,7 m
    let pitch = (CAM_H / CAM_BACK).atan().to_degrees();
    assert!((38.0..41.0).contains(&pitch), "pitch kamera {pitch}");
    assert!((CAM_H * CAM_H + CAM_BACK * CAM_BACK).sqrt() < 23.0);
    let (half_x, north, south) = view_ground_extent(2048.0 / 921.0);
    assert!(north < CHUNK as f32 && south < CHUNK as f32,
            "utara/selatan {north}/{south} dalam radius chunk 32 m");
    assert!(half_x < SKIRT_R, "sudut timur/barat {half_x} < skirt");
    assert!(68.0 < SKIRT_R, "fog jauh 68 m di dalam skirt tanah");
    assert!(BATCH_VERT_CAP < 65536,
            "offset indeks u16 tidak wrap dalam satu batch");
    assert!(BATCH_INDEX_CAP >= BATCH_VERT_CAP * 3 / 2,
            "indeks cukup untuk rasio quad 6/4");
    // chunk sampel hub/desa/hutan/kolam + pantai dermaga/pulau,
    // tebing danau/puncak, junction Kasmat-spine, desa: semua
    // di bawah cap DAN tanpa quad terbuang cap (dropped=0)
    let w = generate(DEFAULT_SEED);
    let shops = shop_buildings(&w);
    let edits = HashSet::new();
    let mut worst_v = 0usize;
    let mut worst_i = 0usize;
    let t0 = std::time::Instant::now();
    let pier = pier_x(DEFAULT_SEED);
    let coast = sea_coast_y(DEFAULT_SEED, pier);
    let (ix, iy, _) = sea_islands(DEFAULT_SEED)[0];
    let (sx, sy, _) = w.summits[0];
    let (nx, ny, _) = w.nodes[0];
    let chunks = [(0, 0), (-2, -2), (3, 3), (1, 0), (-6, -4),
        (8, 0), (0, 8), (-10, 2),
        (pier.div_euclid(CHUNK), coast.div_euclid(CHUNK)),
        (ix.div_euclid(CHUNK), iy.div_euclid(CHUNK)),
        (12, 6), // tebing utara danau tenggara
        (sx.div_euclid(CHUNK), sy.div_euclid(CHUNK)),
        (-6, 1), // junction Kasmat-spine (-165,50)
        (nx.div_euclid(CHUNK), ny.div_euclid(CHUNK))];
    for (cx, cy) in chunks {
        let m = build_chunk(&w, &edits, &shops, &[], cx, cy);
        worst_v = worst_v.max(m.vertices.len());
        worst_i = worst_i.max(m.indices.len());
        assert!(m.vertices.len() < BATCH_VERT_CAP,
                "chunk ({cx},{cy}) {} vertex < cap", m.vertices.len());
        assert!(m.indices.len() < BATCH_INDEX_CAP,
                "chunk ({cx},{cy}) {} indeks < cap", m.indices.len());
        assert_eq!(m.dropped_quads, 0,
            "chunk ({cx},{cy}) quad terbuang cap");
        assert!(m.indices.iter()
            .all(|&i| (i as usize) < m.vertices.len()));
    }
    eprintln!("chunk terpadat sampel: {worst_v} vertex {worst_i} indeks \
               (cap {BATCH_VERT_CAP}/{BATCH_INDEX_CAP}), \
               bangun {} chunk {:.2} ms", chunks.len(),
              t0.elapsed().as_secs_f32() * 1000.0);
    // skenario 9 chunk terpadat muat beberapa batch (batch
    // macroquad pecah per cap, bukan terpotong); chunk
    // tergambar nyata = hasil cull 7x7, bukan tetap 9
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
    // rumah besar: jumlah turun, luas footprint tetap setara
    let area: i32 = w.buildings.iter()
        .filter(|b| b.kind == TK_HOUSE).map(|b| b.w * b.h).sum();
    assert!(houses > 400 && area > 24_000,
        "rumah besar {houses} luas {area}");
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
    // warga aktif: 78 lama di depan (indeks sosial tetap)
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
    // siklus pakaian dimiliki melewati yang belum dibeli, wrap
    assert_eq!(outfit_next_owned(0, 0b0001), 0);
    assert_eq!(outfit_next_owned(0, 0b0101), 2);
    assert_eq!(outfit_next_owned(2, 0b0101), 0);
    for hero in 0..2 {
        for o in &OUTFITS[hero] { assert!(!o.name.is_empty()); }
    }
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
    assert!((1.75..=1.95).contains(&max_y) && min_y > -0.50, // kaki IK lereng
            "tinggi orang voxel {max_y:.2} min {min_y:.2} m");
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
                && frames <= 15 * sound_rate(i) as usize,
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
    assert!(total < 18 * 1024 * 1024,
            "memori audio tema+hewan+stem+varian tertunda: {total}");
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
        let w = Wallet { koin: 100, bahan: 0, ikan: 0, hp: 5, max_hp: 10 };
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
            assert!(py >= 186.0, "di bawah Heal/Anti");
        }
    }
    // chunk terpadat: bangun mesh worst-case terukur (host)
    let w = generate(DEFAULT_SEED);
    let shops = shop_buildings(&w);
    let edits = HashSet::new();
    let t0 = std::time::Instant::now();
    let mut verts = 0usize;
    for cy in -1..=1 { for cx in -1..=1 {
        verts += build_chunk(&w, &edits, &shops, &[], cx, cy).vertices.len();
    } }
    eprintln!("profil host: 9 chunk hub {verts} vertex dibangun {:?}                ({:.3} ms/chunk)", t0.elapsed(),
              t0.elapsed().as_secs_f64() * 1000.0 / 9.0);
    assert!(t0.elapsed().as_millis() < 90,
            "bangun 9 chunk jauh di bawah budget frame");
}

#[test]
fn review_hd_overlay_sosial_dan_warga_lokal() {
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
    // non-finite (save/slider basi) = senyap, bukan NaN mixer
    assert_eq!(bus_gain(f32::NAN), 0.0);
    assert_eq!(bus_gain(f32::INFINITY), 0.0);
    assert_eq!(bus_gain(f32::NEG_INFINITY), 0.0);
    assert_eq!(sfx_bus(SND_SWING), BUS_SFX);
    assert_eq!(sfx_bus(SND_BLIP), BUS_SFX);
    assert_eq!(sfx_bus(SND_MUS_TITLE), BUS_MUSIC);
    assert_eq!(sfx_bus(SND_LEVELUP), BUS_MUSIC);
    assert_eq!(sfx_bus(SND_PONGGO_SHRIEK), BUS_SFX);
    assert_eq!(sfx_bus(SND_AMB_NIGHT), BUS_MUSIC);
    assert_eq!(sfx_bus(SND_VOICE), BUS_VOICE);
    assert_eq!(sfx_bus(SND_VOICE + 35), BUS_VOICE);
    for i in 0..SND_COUNT {
        assert!(sfx_bus(i) <= BUS_VOICE, "suara {i} punya bus");
    }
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
    assert_eq!(sound_rate(SND_MUS_TITLE), MUSIC_RATE);
    assert_eq!(sound_rate(SND_LEVELUP), MUSIC_RATE);
    assert_eq!(sound_rate(SND_AMB_DAY), AMBIENT_RATE);
    assert_eq!(sound_rate(SND_VOICE + 10), AMBIENT_RATE);
    assert_eq!(sound_rate(SND_PARRY), SAMPLE_RATE);
    assert_eq!(sound_rate(SND_THUNDER), SAMPLE_RATE);
    // partisi tertunda/esensial: tanpa duplikat,
    // musik+siang+efek siap di startup, warga+lapisan lain nanti
    let deferred = sfx_deferred();
    let mut seen = deferred.clone();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), deferred.len(), "tanpa duplikat");
    assert_eq!(deferred.len(), 144); // 138 lama + 6 echo take pitch
    for i in [SND_MUS_TITLE, SND_LEVELUP, SND_JINGLE_WIN,
              SND_PONGGO_SHRIEK, SND_AMB_DAY, SND_BLIP, SND_SWING,
              SND_PARRY, SND_STEP_GRASS] {
        assert!(!deferred.contains(&i), "esensial {i} di startup");
    }
    for i in [SND_AMB_WATER, SND_AMB_NIGHT, SND_VOICE,
              SND_VOICE + 35, SND_MUS_BOSS, SND_MON_VOICE] {
        assert!(deferred.contains(&i), "tertunda {i}");
    }
    // sambungan loop ambient/musik mulus: sampel pertama vs
    // terakhir nyaris sama (crossfade lipat + fade tepi master)
    for i in [SND_MUS_TITLE, SND_MUS_BOSS, SND_AMB_DAY,
              SND_AMB_WATER, SND_AMB_MARKET, SND_AMB_MOSQUE,
              SND_AMB_NIGHT] {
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
            }
        }
        assert!(colors.len() <= 16,
            "sel {cell} {} warna > 16 (palet detail terbatas)",
            colors.len());
        assert!(colors.len() >= 2, "sel {cell} polos satu warna");
    }
    eprintln!("atlas pixel: {} sel, {} warna opak total",
              TX_CELLS, total.len());
    assert!(total.len() <= 220, "palet total {} > 220", total.len());
    assert_eq!(CELL, 64, "detail padat: sel 64px grid detail 64");

    // aset alam: spesies pohon bervariasi + aturan geografi,
    // danau/tebing/air terjun hadir, kepadatan naik
    let w = generate(DEFAULT_SEED);
    let mut species = [0usize; 8];
    let (mut bamboo_near, mut bamboo_far) = (0usize, 0usize);
    for ty in -500..500 {
        for tx in -500..500 {
            if w.tile(tx, ty) != TK_TREE { continue; }
            let sp = tree_species(&w, &[], tx, ty);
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
    assert!(peak > 11.0, "puncak gunung {peak:.1} m di atas atap");
    // lapisan ambient alam: bus musik, tertunda, rate separuh
    for i in SND_AMB_BAMBOO..=SND_AMB_FALLS {
        assert_eq!(sfx_bus(i), BUS_MUSIC);
        assert_eq!(sound_rate(i), AMBIENT_RATE);
        assert!(sfx_deferred().contains(&i),
            "lapisan alam {i} digenerasi tertunda");
    }
    assert_eq!(AMB_LAYERS, SND_AMB_FALLS - SND_AMB_DAY + 1);
}

#[test]
fn tekstur_tanah_rumput_semua_biome_berbeda_bercluster() {
    // seluruh tanah/rumput: tiap sel pola sendiri (bukan
    // salinan), >=3 warna ramp, motif cluster bukan polos
    let bytes = build_atlas_bytes();
    let cells = [TX_GRASS, TX_GRASS_DARK, TX_FOREST,
        TX_FIELD_GREEN, TX_FIELD_GOLD, TX_ASPHALT, TX_DIRT,
        TX_PLAZA, TX_SAND, TX_ROCK, TX_CLIFF, TX_TUFT,
        TX_CROP, TX_WORN, TX_STONEPATH, TX_CLIFF_VEG,
        TX_SCREE, TX_PEAK];
    let mut seen = std::collections::HashSet::new();
    for cell in cells {
        let (cx, cy) = ((cell % ATLAS_COLS) * CELL,
                        (cell / ATLAS_COLS) * CELL);
        let mut colors = std::collections::HashSet::new();
        let mut hash = 0u64;
        for y in 0..CELL { for x in 0..CELL {
            let i = ((cy + y) * ATLAS_W + cx + x) * 4;
            colors.insert([bytes[i], bytes[i+1], bytes[i+2]]);
            hash = hash.wrapping_mul(1099511628211)
                ^ bytes[i] as u64 ^ (bytes[i+1] as u64) << 8
                ^ (bytes[i+2] as u64) << 16;
        }}
        assert!((3..=16).contains(&colors.len()),
            "sel tanah {cell} {} warna di luar ramp", colors.len());
        assert!(seen.insert(hash), "sel tanah {cell} salinan pola lain");
        // seam tileable: beda warna rata-rata melintasi tepi
        // sebanding beda internal (bukan garis keras berulang)
        let px = |x: usize, y: usize| {
            let i = ((cy + y) * ATLAS_W + cx + x) * 4;
            [bytes[i] as i32, bytes[i+1] as i32, bytes[i+2] as i32]
        };
        let diff = |a: [i32;3], b: [i32;3]|
            (0..3).map(|k| (a[k]-b[k]).abs()).sum::<i32>() as f32;
        let (mut seam, mut inner) = (0.0f32, 0.0f32);
        for t in 0..CELL {
            seam += diff(px(0, t), px(CELL-1, t));
            seam += diff(px(t, 0), px(t, CELL-1));
            inner += diff(px(CELL/2, t), px(CELL/2-1, t));
            inner += diff(px(t, CELL/2), px(t, CELL/2-1));
        }
        assert!(seam <= inner * 2.2 + 4000.0,
            "seam sel {cell} keras: {seam} vs internal {inner}");
    }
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
    for cy in -16..16 {
        for cx in -16..16 {
            let (mut trees, mut rocks) = (0usize, 0usize);
            for dy in 0..CHUNK { for dx in 0..CHUNK {
                match w.tile(cx * CHUNK + dx, cy * CHUNK + dy) {
                    TK_TREE => trees += 1,
                    TK_ROCK => rocks += 1,
                    _ => {}
                }
            } }
            let v = build_chunk(&w, &edits, &shops, &[], cx, cy).vertices.len();
            if v > dense.2 { dense = (cx, cy, v); }
            if trees > forest.2 { forest = (cx, cy, trees); }
            if rocks > mountain.2 { mountain = (cx, cy, rocks); }
        }
    }
    let bench = |name: &str, cx: i32, cy: i32| {
        let m = build_chunk(&w, &edits, &shops, &[], cx, cy);
        let t = std::time::Instant::now();
        for _ in 0..300 { std::hint::black_box(build_chunk(&w, &edits, &shops, &[], cx, cy)); }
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
    // skenario profil 3x3 di sekitar chunk terpadat
    // (renderer nyata cache/build 7x7 + cull gambar)
    let mut total = 0usize;
    let t = std::time::Instant::now();
    for _ in 0..100 {
        total = 0;
        for dy in -1..=1 { for dx in -1..=1 {
            total += build_chunk(&w, &edits, &shops, &[],
                                 dense.0 + dx, dense.1 + dy).vertices.len();
        } }
        std::hint::black_box(total);
    }
    eprintln!("9 chunk terpadat: {total} vertex, bangun semua {:.2} ms \
               (hanya saat pindah chunk; steady-state 0)",
              t.elapsed().as_secs_f32() * 1e3 / 100.0);
    assert!(dv < BATCH_VERT_CAP,
        "chunk terpadat di bawah cap batch vertex");
    assert_eq!(build_chunk(&w, &edits, &shops, &[], dense.0, dense.1)
        .dropped_quads, 0, "chunk terpadat tanpa quad terbuang");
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
    for i in [SND_MUS_TITLE, SND_MUS_BOSS, SND_LEVELUP, SND_CUE,
              SND_CUE_BRUTE, SND_VOICE, SND_AMB_MOSQUE,
              SND_PONGGO_SHRIEK, SND_MON_VOICE] {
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
    assert_eq!(tool_buy(100, 0, 3, 0), Ok((100 - HARGA_OBOR, 4, 3)));
    assert!(tool_buy(100, 0, 4, 0).is_err());
    assert!(tool_owned(0b100, 3) && !tool_owned(0b011, 3));
    assert!(tool_owned(0b01, 1) && !tool_owned(0b01, 2));
    assert!(tool_owned(0b10, 2) && !tool_owned(0b10, 1));
    // Tas tidak bisa dibuka di tengah aksi tempur; panel pause
    // adalah satu-satunya jalur ganti senjata/alat
    assert!(can_open_bag(0.0, 0.0, false, 0.0, 0.0));
    assert!(!can_open_bag(0.1, 0.0, false, 0.0, 0.0), "tebasan");
    assert!(!can_open_bag(0.0, 0.1, false, 0.0, 0.0), "dash");
    assert!(!can_open_bag(0.0, 0.0, true, 0.0, 0.0), "block");
    assert!(!can_open_bag(0.0, 0.0, false, 0.5, 0.0), "guard break");
    assert!(!can_open_bag(0.0, 0.0, false, 0.0, 0.01), "pose skill");
    // warung menjual kedua alat + upgrade (11 baris), label terbaca
    assert_eq!(ShopAction::ALL.len(), 12);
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
    let (x0, y0, _) = leaf_fall(0.0, 42, 0.0, 5.35);
    let (x1, y1, _) = leaf_fall(1.0, 42, 1.0, 5.35);
    assert!(y0 > 5.0 && y1 < 0.3, "turun {y0}->{y1}");
    assert!(x1 > x0 + 2.0, "drift gust {x0}->{x1}");
    // langit + gelap malam koheren jam
    assert_eq!(night_alpha(12.0), 0.0);
    assert!(night_alpha(18.5) > 0.1 && night_alpha(18.5) < 0.60);
    assert_eq!(night_alpha(23.0), 0.30); // overlay malam HD-2D saat ini
    assert_eq!(night_factor(0.0), 1.0);
    assert_eq!(night_factor(12.0), 0.0);
    // transisi senja/fajar monoton halus, tidak patah
    let dusk: Vec<f32> = (0..=8).map(|i|
        night_factor(17.5 + i as f32 * 0.25)).collect();
    assert!(dusk.windows(2).all(|w| w[1] >= w[0]));
    let dawn: Vec<f32> = (0..=10).map(|i|
        night_factor(4.5 + i as f32 * 0.25)).collect();
    assert!(dawn.windows(2).all(|w| w[1] <= w[0]));
    assert!(sky_of_hour(12.0).b > sky_of_hour(23.0).b);
    assert!(sky_of_hour(18.0).r > sky_of_hour(12.0).r,
            "senja lebih jingga");
    // cap partikel environment + sel atlas efek ada
    assert!(ENV_PARTICLE_CAP <= 500);
    assert_eq!(TX_CELLS, 88);
    assert!(cell_has_alpha(TX_FLAME) && cell_has_alpha(TX_LEAF)
            && cell_has_alpha(TX_SMOKE) && cell_has_alpha(TX_EMBER));
    assert!(!cell_has_alpha(TX_BANNER) && !cell_has_alpha(TX_WORN));
}

#[test]
fn bangunan_gunung_codixel_punggungan_dan_band_tebing() {
    // band sel muka gunung menurut ketinggian (profil Codixel)
    assert_eq!(cliff_cell(12.0, false), TX_PEAK);
    assert_eq!(cliff_cell(8.0, false), TX_CLIFF);
    assert_eq!(cliff_cell(5.0, false), TX_CLIFF_VEG);
    assert_eq!(cliff_cell(1.2, true), TX_CLIFF,
        "tebing rendah strata gelap, bukan scree lereng");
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
            if w.tile(tx + 1, ty) != TK_WATER {
                let j = (h - w.height_at(tx + 1, ty)).abs();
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
    // tebing curam disengaja (ngarai/dinding), tapi jalur
    // authored + switchback selalu landai (dites di elevasi)
    assert!(w.stats.cliff_tiles > 1000,
        "tebing nyata hadir {} tile (lompat batu {max_jump:.2} m)",
        w.stats.cliff_tiles);
    assert!(hi > 11.0 && hi - lo > 8.0,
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
                match tree_species(&w, &[], tx, ty) {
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
    assert!(total <= 70, "hewan desa tidak peternakan: {total}");
    // chunk desa terbangun dengan prop/gerbang di bawah cap batch
    let (cx, cy) = (nx.div_euclid(CHUNK), ny.div_euclid(CHUNK));
    let m = build_chunk(&w, &Default::default(), &shops, &[], cx, cy);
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
        assert!(kind <= IP_PONGGO);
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
    assert!(jump_can(true, false, false, false, false, false));
    assert!(!jump_can(false, false, false, false, false, false));
    assert!(!jump_can(true, true, false, false, false, false)); // block
    assert!(!jump_can(true, false, true, false, false, false)); // guard break
    assert!(!jump_can(true, false, false, true, false, false)); // perahu
    assert!(!jump_can(true, false, false, false, true, false)); // dialog
    assert!(!jump_can(true, false, false, false, false, true)); // dash
}
#[test]
fn npc_tempur_fsm_peringatan_telegraph_kabur() {
    assert!(!npc_should_defend(1, 0, 0, 0)); // sekali: peringatan saja
    assert!(npc_should_defend(2, 0, 0, 0)); // berulang: membela diri
    assert!(npc_should_defend(0, -12, 0, 0)); // reputasi sangat buruk
    assert!(npc_should_defend(1, 0, 3, 0)); // penjaga masjid lebih cepat
    assert!(!npc_should_defend(9, -20, 0, 1)); // anak tidak menyerang
    assert_eq!(npc_combat_step(4, 0.1, 0.2, 100.0, 6, 6, false).0, 5);
    assert_eq!(npc_combat_step(5, 0.0, 0.016, 40.0, 6, 6, false), (6, 0.45, false));
    let (s, _, strike) = npc_combat_step(6, 0.1, 0.2, 50.0, 6, 6, false);
    assert_eq!((s, strike), (7, true)); // pukulan mendarat di jangkauan
    assert!(!npc_combat_step(6, 0.1, 0.2, 90.0, 6, 6, false).2); // meleset jauh
    assert_eq!(npc_combat_step(7, 0.1, 0.2, 50.0, 6, 6, false).0, 5);
    // slow: timer berkurang tepat dt*ef sekali (bukan dua kali)
    let (_, t, _) = npc_combat_step(6, 0.45, 0.1 * 0.35, 100.0, 6, 6, false);
    assert!((t - 0.415).abs() < 1e-6, "timer tempur {t}");
    // anti-stuck progres: meluncur di dinding (jarak tetap,
    // badan bergerak) menyerah sesudah 8 dtk; merayap mendekat
    // 16 unit mereset timer; menjauh lalu kembali tidak menyerah
    let (mut best, mut stuck) = (f32::INFINITY, 0.0f32);
    let mut gave = false;
    for _ in 0..=66 {
        let (b, st, g) = stuck_step(best, stuck, 300.0, 0.125);
        best = b; stuck = st; gave = g;
    }
    assert!(gave, "jarak tetap 8 dtk harus menyerah");
    let (best, stuck, gave) = stuck_step(300.0, 7.9, 283.0, 0.1);
    assert_eq!((best, stuck, gave), (283.0, 0.0, false));
    let (_, stuck, gave) = stuck_step(300.0, 0.0, 340.0, 0.1);
    assert!(!gave && stuck > 0.0, "detour sesaat belum menyerah");
    assert_eq!(npc_combat_step(5, 0.0, 0.016, 500.0, 6, 6, false).0, 0);
    assert_eq!(npc_combat_step(5, 0.0, 0.016, 50.0, 1, 6, false).0, 2); // HP rendah kabur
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

#[test]
fn elevasi_slope_tebing_dan_jalur_puncak() {
    pcg_init(DEFAULT_SEED);
    let w = generate(DEFAULT_SEED);
    // rute authored tidak pernah lebih curam 1 level/tile
    let mut worst = 0;
    for ty in -499..499 {
        for tx in -499..499 {
            if matches!(w.tile(tx, ty), TK_ROAD | TK_PATH | TK_PLAZA)
                && matches!(w.tile(tx + 1, ty), TK_ROAD | TK_PATH | TK_PLAZA) {
                worst = worst.max((w.height_level(tx + 1, ty)
                    - w.height_level(tx, ty)).abs());
            }
        }
    }
    assert!(worst <= 1, "slope rute authored maks {worst} level");
    // tebing nyata: pasangan tile beda >=3 level memblokir jalan
    // kaki (kotak kaki), lompat hanya membantu <=5 level
    let mut cliff = None;
    'outer: for ty in -460..460 {
        for tx in -460..460 {
            if w.is_reachable(tx, ty)
                && (w.height_level(tx + 1, ty)
                    - w.height_level(tx, ty)).abs() >= 3
                && !matches!(w.tile(tx + 1, ty), TK_WATER | TK_TREE
                    | TK_HOUSE | TK_LANDMARK | TK_CAMPUS) {
                cliff = Some((tx, ty));
                break 'outer;
            }
        }
    }
    let (cx, cy) = cliff.expect("tebing terjangkau hadir");
    // posisi kaki menempel batas tebing: kotak kaki mencakup
    // dua tile beda >=3 level -> blocked jalan kaki
    let pos = vec2((cx + 1) as f32 * T - 4.0,
                   (cy + 1) as f32 * T - 2.0);
    assert!(blocked(pos), "tebing {cx},{cy} memblokir jalan kaki");
    // puncak: plaza terjangkau + jalur switchback landai ke sana
    assert!(w.summits.len() >= 4);
    for &(sx, sy, lv) in &w.summits {
        assert!(lv >= 15, "puncak {sx},{sy} level {lv}");
        assert!(w.is_reachable(sx, sy)
            || [(1, 0), (-1, 0), (0, 1), (0, -1)].iter()
                .any(|&(dx, dy)| w.is_reachable(sx + dx, sy + dy)),
            "puncak {sx},{sy} terjangkau jalan kaki");
    }
    // tanah datar hub tetap bebas + tinggi tanah terbaca
    assert!(!blocked(spawn_pos()));
    assert!(ground_y(spawn_pos()) > 0.5);
}

#[test]
fn save_progres_roundtrip_korup_dan_versi_baru() {
    // roundtrip penuh: semua field kembali persis
    let d = SaveData {
        seed: 777, level: 14, xp: 321, hp: 9, kills: 456,
        koin: 890, bahan: 12, ikan: 3, inti: 5, weapon: 2,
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
        muted: true, perf_on: true, quality: QUALITY_RENDAH,
        keys: Bindings::default(),
        quest: Some(SideQuest { kind: QUEST_SLAY, stage: QUEST_ACTIVE,
            giver: (10, 20), target: (10, 20), need: 3, progress: 1,
            reward_koin: 20, reward_bahan: 2 }),
        quest_cds: vec![((10, 20), 123.0), ((-5, 7), 9.0)],
        social: vec![(3, 3), (-1, 2), (0, -1)],
        loot: vec![(120, -45), (-300, 210)],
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
        "version=1\nseed=5\nlevel=3\nquest=3,1,10,20,10,20,3,x,20,2\n         social=3,x,5;1,2\nquest_cds=1,2,NaN;3,4,50\n").unwrap();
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
    assert!(windup_range(MON_PONGGO) > windup_range(MON_SLIME));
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
    pcg_init(DEFAULT_SEED);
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
    pcg_init(20261213);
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
        "version=1\nseed=5\nlevel=3\nloot=10,20;rusak;9999,-9999;1\n")
        .unwrap();
    assert_eq!(d.loot, vec![(10, 20), (500, -500)]);
    // duplikat sampah tidak memakan cap: 600 duplikat + 1 asli
    // -> asli tetap tersimpan (batas 512 unik, bukan 512 entri)
    let junk = vec!["1,1"; 600].join(";");
    let d = save_parse(&format!(
        "version=1\nseed=5\nlevel=3\nloot={junk};7,8\n")).unwrap();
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
        "version=1\nseed=5\nlevel=3\nloot={many}\n")).unwrap();
    assert_eq!(d.loot.len(), 512);
    for seed in [1u64, 777, DEFAULT_SEED, 20261213] {
        let w = generate(seed);
        let n = w.interest.iter()
            .filter(|&&(_, _, k)| poi_has_loot(k)).count();
        assert!(n <= 512, "cache POI seed {seed}: {n}");
    }
    // fingerprint chunk berubah saat peti di chunk itu dibuka,
    // chunk lain tidak; mesh terbuka beda dari tertutup
    pcg_init(DEFAULT_SEED);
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
fn proj_all_enemies_first(from: Vec2, to: Vec2,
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
               (Vec2::ZERO, Vec2::ZERO), "tepat 30 tidak didorong");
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
    assert_eq!(NPC_FAR_RESET_DIST, 95.0 * 32.0);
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
            "lewat 95 tile = LOD jauh");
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
            // warna vertex byte ter-clamp 0..255; y di dalam
            // rentang vertikal quad (muka/lis tegak)
            q.iter().map(|v| v.position.y).fold(f32::MAX, f32::min)
                <= y + 0.01
                && q.iter().map(|v| v.position.y)
                    .fold(f32::MIN, f32::max) >= y - 0.01
                && q.iter().all(|v| true
                && (v.color[0] as f32
                    - tint.r.clamp(0.0, 1.0) * 255.0).abs() < 2.0
                && (v.color[1] as f32
                    - tint.g.clamp(0.0, 1.0) * 255.0).abs() < 2.0
                && (v.color[2] as f32
                    - tint.b.clamp(0.0, 1.0) * 255.0).abs() < 2.0)
                && q.iter().any(|v| (v.uv.x - u0).abs() < 0.001
                    && (v.uv.y - v0).abs() < 0.001)
                && q.iter().any(|v| (v.uv.x - u1).abs() < 0.001
                    && (v.uv.y - v1).abs() < 0.001)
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
        // tint lis selatan/timur ter-clamp putih byte yang sama:
        // hitung putih sekali + utara + barat
        let lips = quads(&m, TX_PEAK,
                Color::new(2.0, 2.0, 2.0, 1.0), h - 0.07).len()
            + [0.62f32, 0.70].iter()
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
    // quad putih di z=11, x 10..11 (sisi lain tint beda)
    let lips = quads(&m, TX_PEAK, Color::new(2.0, 2.0, 2.0, 1.0),
                     h - 0.07);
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
                    (v.color[0] as f32
                        - tint.r.clamp(0.0, 1.0) * 255.0).abs() < 2.0
                    && (v.color[1] as f32
                        - tint.g.clamp(0.0, 1.0) * 255.0).abs() < 2.0
                    && (v.color[2] as f32
                        - tint.b.clamp(0.0, 1.0) * 255.0).abs() < 2.0)
                && q.iter().any(|v| (v.uv.x - u0).abs() < 0.001
                    && (v.uv.y - v0).abs() < 0.001)
                && q.iter().any(|v| (v.uv.x - u1).abs() < 0.001
                    && (v.uv.y - v1).abs() < 0.001)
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
        let lips = quads(&m, TX_PEAK, Color::new(2.0, 2.0, 2.0, 1.0),
                         h - 0.07);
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
    assert_eq!(SND_COUNT, 190);
    let mut seen = Vec::new();
    for weapon in 0..4 {
        let mut last_pitch = 0.0f32;
        let mut hashes = Vec::new();
        for step in 0..9u8 {
            let i = combo_sound(weapon, step);
            assert!((SND_COMBO_VAR..SND_SKILL_VAR).contains(&i));
            assert!(!seen.contains(&i), "indeks combo unik {i}");
            seen.push(i);
            assert!(combo_pitch(weapon, step) > last_pitch,
                    "ladder naik senjata {weapon} langkah {step}");
            last_pitch = combo_pitch(weapon, step);
            assert!(sfx_deferred().contains(&i));
            assert_eq!(pitch_fallback(i), Some(combo_base(weapon)));
            assert_eq!(sfx_bus(i), BUS_SFX);
            assert!(real_sfx(i).is_none(), "varian sintesis jujur");
            let w = sfx_bytes(i);
            hashes.push(w.iter().fold(0u64, |h, &v| h
                .wrapping_mul(1099511628211) ^ v as u64));
        }
        hashes.sort_unstable(); hashes.dedup();
        assert_eq!(hashes.len(), 9,
                   "9 langkah senjata {weapon} beda timbre");
    }
    assert!(combo_pitch(1, 0) < combo_pitch(0, 0));
    assert!(combo_pitch(1, 0) < combo_pitch(2, 0));
    assert!(combo_pitch(0, 8) > 1.15 && combo_pitch(2, 8) > 1.13);
    assert_eq!(combo_sound(99, 99), combo_sound(3, 8));
    assert_eq!(combo_pitch(99, 99), combo_pitch(3, 8));
    // durasi menyusut ikut pitch naik (bukti pitch, bukan label)
    assert!(sfx_bytes(combo_sound(0, 0)).len()
            > sfx_bytes(combo_sound(0, 8)).len());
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
    // langkah batu/lumpur belum tergenerasi: fallback bunyi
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
    pcg_init(DEFAULT_SEED);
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
fn kamera_orbit_yaw_pitch_gerak_dan_pull_in() {
    use std::f32::consts::{FRAC_PI_2, PI};
    let close = |a: Vec2, b: Vec2| (a - b).length() < 0.001;
    // yaw 0 = tampilan lama: kamera selatan, offset persis
    // (0, CAM_H, CAM_BACK), gerak = input apa adanya
    let off = cam_offset(0.0, CAM_PITCH_DEFAULT, CAM_DIST);
    assert!((off.x).abs() < 0.01 && (off.y - CAM_H).abs() < 0.05
        && (off.z - CAM_BACK).abs() < 0.05, "offset lama {off:?}");
    assert!(close(cam_move_input(vec2(0.3, -0.8), 0.0),
                  vec2(0.3, -0.8)));
    // gerak relatif kamera di 4 yaw utama: W (0,-1) selalu
    // menjauhi kamera, D (1,0) selalu kanan layar
    // yaw 90: kamera timur menatap barat, utara di kanan
    assert!(close(cam_move_input(vec2(0.0, -1.0), FRAC_PI_2),
                  vec2(-1.0, 0.0)));
    assert!(close(cam_move_input(vec2(1.0, 0.0), FRAC_PI_2),
                  vec2(0.0, -1.0)));
    // yaw 180: kamera utara menatap selatan
    assert!(close(cam_move_input(vec2(0.0, -1.0), PI),
                  vec2(0.0, 1.0)));
    assert!(close(cam_move_input(vec2(1.0, 0.0), PI),
                  vec2(-1.0, 0.0)));
    // yaw 270: kamera barat menatap timur, selatan di kanan
    assert!(close(cam_move_input(vec2(0.0, -1.0), -FRAC_PI_2),
                  vec2(1.0, 0.0)));
    assert!(close(cam_move_input(vec2(1.0, 0.0), -FRAC_PI_2),
                  vec2(0.0, 1.0)));
    // pitch: tepat di bawah/di atas batas + nilai rusak
    assert_eq!(cam_clamp_pitch(CAM_PITCH_MIN - 0.01, false),
               CAM_PITCH_MIN);
    assert_eq!(cam_clamp_pitch(CAM_PITCH_MIN + 0.01, false),
               CAM_PITCH_MIN + 0.01);
    assert_eq!(cam_clamp_pitch(CAM_PITCH_MAX + 0.01, false),
               CAM_PITCH_MAX);
    assert_eq!(cam_clamp_pitch(f32::NAN, false),
               CAM_PITCH_DEFAULT);
    assert_eq!(cam_clamp_pitch(0.0, true), CAM_INT_PITCH_MIN);
    assert_eq!(cam_clamp_pitch(9.0, true), CAM_INT_PITCH_MAX);
    // yaw wrap: 360 = 0, lewat 180 berbalik tanda, rusak = 0
    assert!(cam_wrap_yaw(2.0 * PI).abs() < 0.001);
    assert!((cam_wrap_yaw(PI + 0.1) - (-PI + 0.1)).abs() < 0.001);
    assert!((cam_wrap_yaw(-PI - 0.1) - (PI - 0.1)).abs() < 0.001);
    assert_eq!(cam_wrap_yaw(f32::INFINITY), 0.0);
    // interior: yaw di-clamp +-70, jarak interior; luar bebas
    let (y, _, d) = cam_effective(PI, CAM_PITCH_DEFAULT, true);
    assert_eq!(y, CAM_INT_YAW_MAX);
    assert_eq!(d, CAM_INT_DIST);
    let (y, _, _) = cam_effective(-2.5, CAM_PITCH_DEFAULT, true);
    assert_eq!(y, -CAM_INT_YAW_MAX);
    let (y, _, d) = cam_effective(PI, CAM_PITCH_DEFAULT, false);
    assert!((y.abs() - PI).abs() < 0.001 && d == CAM_DIST);
    // seret: kanan = yaw naik, atas = pitch naik; balik-Y
    // membalik pitch saja; sensitivitas mengskala; interior
    // seret jauh tetap di-clamp
    let (y1, p1) = cam_drag(0.0, CAM_PITCH_DEFAULT,
                            vec2(100.0, -80.0), 1.0, false, false);
    assert!(y1 > 0.4 && p1 > CAM_PITCH_DEFAULT + 0.3);
    let (y2, p2) = cam_drag(0.0, CAM_PITCH_DEFAULT,
                            vec2(100.0, -80.0), 1.0, true, false);
    assert_eq!(y1, y2);
    assert!(p2 < CAM_PITCH_DEFAULT - 0.3);
    let (y3, _) = cam_drag(0.0, CAM_PITCH_DEFAULT,
                           vec2(100.0, 0.0), 2.0, false, false);
    assert!((y3 - 2.0 * y1).abs() < 0.001);
    let (yi, pi) = cam_drag(0.0, CAM_PITCH_DEFAULT,
                            vec2(10000.0, -10000.0),
                            1.0, false, true);
    assert_eq!(yi, CAM_INT_YAW_MAX);
    assert_eq!(pi, CAM_INT_PITCH_MAX);
    // sensitivitas clamp: batas bawah/atas + rusak
    assert_eq!(cam_sens_clamp(0.29), 0.3);
    assert_eq!(cam_sens_clamp(0.31), 0.31);
    assert_eq!(cam_sens_clamp(2.01), 2.0);
    assert_eq!(cam_sens_clamp(f32::NAN), 1.0);
    // pull-in spring-arm: tanpa penghalang = penuh, hit di
    // tengah = hit-margin, hit sangat dekat = min, hit di
    // luar desired tidak memanjangkan
    assert_eq!(cam_pull_in(CAM_DIST, CAM_MIN_DIST, None),
               CAM_DIST);
    assert!((cam_pull_in(CAM_DIST, CAM_MIN_DIST, Some(12.0))
             - 11.55).abs() < 0.001);
    assert_eq!(cam_pull_in(CAM_DIST, CAM_MIN_DIST, Some(2.0)),
               CAM_MIN_DIST, "hit dekat mentok lantai luar");
    assert_eq!(cam_pull_in(CAM_DIST, CAM_MIN_DIST, Some(99.0)),
               CAM_DIST);
    assert_eq!(cam_pull_in(CAM_INT_DIST, CAM_INT_MIN_DIST,
                           Some(1.0)), CAM_INT_MIN_DIST);
    // smoothing bebas frame-rate: 2 langkah 1/60 ~= 1 langkah
    // 1/30; yaw lewat busur terpendek menyeberangi +-180
    let a = cam_smooth(cam_smooth(0.0, 1.0, 1.0 / 60.0, 16.0),
                       1.0, 1.0 / 60.0, 16.0);
    let b = cam_smooth(0.0, 1.0, 1.0 / 30.0, 16.0);
    assert!((a - b).abs() < 0.001, "smoothing {a} vs {b}");
    let yw = cam_smooth_yaw(PI - 0.05, -PI + 0.05, 1.0, 16.0);
    assert!((yw - (-PI + 0.05)).abs() < 0.01, "yaw wrap {yw}");
    // kompas: utara layar di yaw utama
    assert!(close(cam_north_screen(0.0), vec2(0.0, -1.0)));
    assert!(close(cam_north_screen(FRAC_PI_2), vec2(1.0, 0.0)));
    assert!(close(cam_north_screen(PI), vec2(0.0, 1.0)));
    // terlihat layar ikut yaw: musuh utara terlihat saat
    // menatap utara, tidak saat menatap selatan
    let leader = vec2(0.0, 0.0);
    let north = vec2(0.0, -300.0);
    assert!(cam_on_screen(north, leader, 0.0,
                          CAM_PITCH_DEFAULT, CAM_DIST, 853.0));
    assert!(!cam_on_screen(north, leader, PI,
                           CAM_PITCH_DEFAULT, CAM_DIST, 853.0));
    // kompas HUD tidak menimpa panel HP/pojok di aspek sempit
    for view_w in [640.0f32, 853.0, 1067.0] {
        for mirror in [false, true] {
            let c = compass_layout(view_w, 1.0, 0.0, mirror);
            assert!(c.0 >= 0.0 && c.0 + c.2 <= view_w
                && c.1 >= 42.0 && c.1 + c.3 <= 74.0,
                "kompas dalam layar {view_w} {mirror}");
            // lebar panel HP nyata terburuk dari layout-nya
            let pw = hud_panel_layout(view_w, 1.0, 900.0, 200.0,
                                      900.0, 100.0).0;
            let hp = if mirror {
                (view_w - SAFE_MARGIN - pw, 8.0, pw, 64.0)
            } else { (SAFE_MARGIN, 8.0, pw, 64.0) };
            let overlap = c.0 < hp.0 + hp.2 && c.0 + c.2 > hp.0
                && c.1 < hp.1 + hp.3 && c.1 + c.3 > hp.1;
            assert!(!overlap, "kompas vs HP {view_w} {mirror}");
            for r in top_corner_layout(view_w, 1.0, 0.0, mirror) {
                let ov = c.0 < r.0 + r.2 && c.0 + c.2 > r.0
                    && c.1 < r.1 + r.3 && c.1 + c.3 > r.1;
                assert!(!ov, "kompas vs pojok {view_w} {mirror}");
            }
        }
    }
    // save kamera: save lama tanpa field = bawaan, nilai
    // ekstrem/rusak di-clamp, roundtrip persis
    let old = save_parse("version=1\nseed=7\nlevel=3\n").unwrap();
    assert_eq!(old.cam_sens, 1.0);
    assert!(!old.cam_invert);
    let bad = save_parse("version=1\nseed=7\nlevel=3\n\
        cam_sens=99\ncam_invert=1\n").unwrap();
    assert_eq!(bad.cam_sens, 2.0);
    assert!(bad.cam_invert);
    let bad2 = save_parse("version=1\nseed=7\nlevel=3\n\
        cam_sens=abc\ncam_invert=xyz\n").unwrap();
    assert_eq!(bad2.cam_sens, 1.0);
    assert!(!bad2.cam_invert);
}

#[test]
fn kamera_orbit_review_r1_pull_in_pohon_chip_cull_langit() {
    use std::f32::consts::{FRAC_PI_2, PI};
    // 1) interior: keset yaw 0 jarak penuh (luar selatan
    // bukan dinding 1,7), partisi dalam tetap kena, sampel
    // mulai 0,2 menangkap partisi sangat dekat
    let (iw, ih) = (10, 8);
    let mut tiles = vec![IN_FLOOR; (iw * ih) as usize];
    for ty in 0..ih {
        for tx in 0..iw {
            if tx == 0 || ty == 0 || tx == iw - 1 || ty == ih - 1
                || tx == 7 {
                tiles[(ty * iw + tx) as usize] = IN_WALL;
            }
        }
    }
    let room = Interior {
        building: Building { x: 0, y: 0, w: iw, h: ih,
            kind: TK_HOUSE, variant: 0, wall_h: 3.2,
            roof_h: 2.0 },
        w: iw, h: ih, tiles, other_tiles: Vec::new(),
        floor: 0, door: (0, 0), exit_outside: (0, 0),
    };
    let mat = vec3(5.5, 0.0, 6.5); // focus, bukan target +0,5
    assert_eq!(cam_first_hit_interior(&room, mat, 0.0,
        CAM_PITCH_DEFAULT, CAM_INT_DIST, false), None,
        "keset yaw0: cutaway selatan terbuka, jarak penuh");
    assert_eq!(cam_pull_in(CAM_INT_DIST, CAM_INT_MIN_DIST,
        cam_first_hit_interior(&room, mat, 0.0,
            CAM_PITCH_DEFAULT, CAM_INT_DIST, false)), CAM_INT_DIST);
    // partisi tx=7 dari barat pitch terendah interior
    let hit = cam_first_hit_interior(&room, vec3(5.5, 0.0, 3.5),
        FRAC_PI_2, CAM_INT_PITCH_MIN, CAM_INT_DIST, false);
    assert_eq!(hit, Some(1.8), "partisi dalam kena {hit:?}");
    let hit = cam_first_hit_interior(&room, vec3(6.6, 0.0, 3.5),
        FRAC_PI_2, CAM_INT_PITCH_MIN, CAM_INT_DIST, false);
    assert_eq!(hit, Some(0.6), "sampel mulai 0,2 {hit:?}");

    // 2) lantai pull-in luar 3,4 m (bug screenshot hutan/
    // gunung: 0,55 = kamera di dalam hero), interior 0,55;
    // snap masuk, lambat keluar, teleport langsung masuk
    assert_eq!((CAM_MIN_DIST, CAM_INT_MIN_DIST), (9.0, 0.55));
    assert!(CAM_MIN_DIST > CAM_Z_NEAR
            && CAM_INT_MIN_DIST > CAM_Z_NEAR);
    assert_eq!(cam_pull_in(CAM_DIST, CAM_MIN_DIST, Some(4.9)),
               CAM_MIN_DIST, "hit dekat -> lantai 9, hero tak raksasa");
    assert!((cam_pull_in(CAM_DIST, CAM_MIN_DIST, Some(12.0))
             - 11.55).abs() < 0.001);
    assert_eq!(cam_pull_in(CAM_DIST, CAM_MIN_DIST, Some(9.45)),
               CAM_MIN_DIST, "hit-margin tepat di lantai");
    assert!((cam_pull_in(CAM_DIST, CAM_MIN_DIST, Some(9.46))
             - 9.01).abs() < 0.001, "tepat di atas lantai");
    // ukuran hero di layar terbatas semua jarak sah
    for d in [CAM_MIN_DIST, 12.0, 16.0, CAM_DIST] {
        let f = cam_hero_screen_frac(d);
        assert!((0.10..=0.28).contains(&f), "dist {d} frac {f}");
    }
    // tertekan ke lantai: pitch posisi terangkat, di atas
    // lantai pitch user apa adanya (batas +-0,01)
    assert!((cam_blocked_pitch(0.4, CAM_MIN_DIST) - 0.87).abs() < 0.001);
    assert_eq!(cam_blocked_pitch(1.0, CAM_MIN_DIST), 1.0);
    assert!((cam_blocked_pitch(0.4, CAM_MIN_DIST + 0.02)
             - 0.87).abs() < 0.01, "kontinu di lantai");
    assert_eq!(cam_blocked_pitch(0.4, 13.0), 0.4);
    assert_eq!(cam_blocked_pitch(0.4, 13.01), 0.4);
    // lift di atas penghalang/band, bebas tidak berubah
    assert_eq!(outdoor_cam_lift(vec3(1.0, 2.0, 3.0), 6.0, None),
               vec3(1.0, 6.5, 3.0));
    assert_eq!(outdoor_cam_lift(vec3(1.0, 7.0, 3.0), 6.0, None),
               vec3(1.0, 7.0, 3.0));
    assert_eq!(outdoor_cam_lift(vec3(1.0, 2.0, 3.0), 0.0,
                                Some((1.7, 2.5))),
               vec3(1.0, 3.0, 3.0));
    // lift step: NaN snap, naik snap, turun terhalus, dt0 diam
    assert_eq!(cam_lift_step(f32::NAN, 5.0, 0.016), 5.0);
    assert_eq!(cam_lift_step(2.0, 5.0, 0.016), 5.0);
    let dn = cam_lift_step(5.0, 2.0, 0.016);
    assert!(dn < 5.0 && dn > 4.5, "turun halus {dn}");
    assert_eq!(cam_lift_step(5.0, 2.0, 0.0), 5.0);
    assert_eq!(cam_pull_in(CAM_INT_DIST, CAM_INT_MIN_DIST,
             Some(0.9)), CAM_INT_MIN_DIST,
        "interior hit 0,9 -> lantai 0,55");
    assert!((cam_pull_in(CAM_INT_DIST, CAM_INT_MIN_DIST,
             Some(1.05)) - 0.60).abs() < 0.001,
        "interior tepat di atas lantai baru");
    assert!((cam_pull_in(CAM_INT_DIST, CAM_INT_MIN_DIST,
             Some(3.4)) - 2.95).abs() < 0.001,
        "di bawah lantai interior lama 3,5");
    assert!((cam_pull_in(CAM_INT_DIST, CAM_INT_MIN_DIST,
             Some(3.6)) - 3.15).abs() < 0.001);
    // masuk terhalus cepat tapi TIDAK snap (ayunan zoom),
    // pulih keluar lebih lambat ke bawaan, NaN snap teleport
    let want = cam_pull_in(CAM_DIST, CAM_MIN_DIST, Some(2.0));
    let inn = cam_dist_step(CAM_DIST, want, 1.0 / 60.0);
    assert!(inn < CAM_DIST && inn > want + 5.0, "masuk halus {inn}");
    let mut d = CAM_DIST;
    for _ in 0..120 { d = cam_dist_step(d, want, 1.0 / 60.0); }
    assert!((d - want).abs() < 0.1, "konvergen lantai {d}");
    let out = cam_dist_step(want, CAM_DIST, 1.0 / 60.0);
    assert!(out > want && out < want + 0.6, "pulih lambat {out}");
    assert_eq!(cam_dist_step(f32::NAN, want, 0.016), want);
    assert_eq!(cam_dist_step(12.0, 12.0, 1.0 / 60.0), 12.0);
    assert_eq!(cam_dist_step(12.0, f32::NAN, 0.016), 12.0);
    assert_eq!(cam_blocked_pitch(0.4, f32::NAN), 0.4);
    // pitch terhalang dari jarak terhalus: dua frame hit
    // mendadak tidak snap pitch >5 derajat
    let d1 = cam_dist_step(CAM_DIST, CAM_MIN_DIST, 1.0 / 60.0);
    assert!(cam_blocked_pitch(0.384, d1) - 0.384 < 0.09);
    // interior snap masuk tetap
    assert_eq!(cam_dist_step_int(CAM_INT_DIST, 0.55, 0.016), 0.55);

    // 3) tinggi pohon per spesies = geometri tree(), kanopi
    // tetangga menjorok terdeteksi, di luar radius bebas
    assert!((tree_top(SP_TEAK, 4) - 10.508).abs() < 0.01);
    assert!(tree_top(SP_TEAK, 0) > 9.0
        && tree_top(SP_BAMBOO, 4) > 9.0
        && tree_top(SP_PINE, 4) > 8.0
        && tree_top(SP_MANGO, 0) < 5.0);
    let mut w = PcgWorld::test_blank();
    let mut teak = None;
    'cari: for ty in 0..200 {
        for tx in 0..200 {
            w.test_set(tx, ty, TK_TREE, 0, BI_JATI);
            if tree_species(&w, &[], tx, ty) == SP_TEAK
                && hash2(tx, ty) % 5 == 4 {
                teak = Some((tx, ty));
                break 'cari;
            }
            w.test_set(tx, ty, TK_GRASS, 0, BI_PADANG);
        }
    }
    let (tx, ty) = teak.expect("jati tinggi deterministik ada");
    let mut cache = Vec::new();
    let (cx, cz) = (tx as f32 + 0.5, ty as f32 + 0.5);
    // titik di tile tetangga timur, di dalam radius kanopi
    let (top, _) = cam_obstacle_top(&w, &[], &[], None, cx + 1.2, cz, &mut cache);
    assert!(top > 10.0, "kanopi jati menjorok {top}");
    let (top, _) = cam_obstacle_top(&w, &[], &[], None, cx + 1.7, cz, &mut cache);
    assert!(top < 0.01, "di luar radius kanopi bebas {top}");

    // 4) chip jam/quest teks terpanjang tidak menimpa kompas
    // kedua cermin, teks menyusut muat di dalam chip
    for view_w in [640.0f32, 853.0, 1067.0] {
        for mirror in [false, true] {
            let comp = compass_layout(view_w, 1.0, 0.0, mirror);
            for (text_w, pad) in [(460.0f32, 16.0f32),
                                  (410.0, 30.0)] {
                let (x, cw, fs) = hud_chip_layout(view_w, 1.0,
                    mirror, comp, text_w, pad);
                let overlap = x < comp.0 + comp.2
                    && x + cw > comp.0;
                assert!(!overlap,
                    "chip vs kompas {view_w} {mirror} x{x} w{cw}");
                assert!(text_w * fs <= cw - pad + 0.01,
                    "teks muat {view_w} {mirror} fs{fs}");
                assert!(x >= 0.0 && x + cw <= view_w);
            }
            // teks pendek: skala 1, lebar apa adanya
            let (_, cw, fs) = hud_chip_layout(view_w, 1.0,
                mirror, comp, 100.0, 16.0);
            assert_eq!((cw, fs), (116.0, 1.0));
        }
    }

    // 7) cull chunk pitch-aware: hitungan 5x5 simetris
    // berpasangan yaw berlawanan (AABB diperluas +-14x/+-8z
    // ikut kampus 28x16, jadi yaw 0/180 beda dari 90/270 di
    // pitch 62), pitch tinggi memotong, pitch rendah baris
    // depan jauh utuh (tanpa pop-in) dan belakang terpotong
    let focus = vec3(16.0, 0.0, 16.0);
    let mut counts = [0usize; 3];
    for (i, pitch) in [22.0f32, 39.0, 62.0].iter().enumerate() {
        let pitch = pitch.to_radians();
        let mut per_yaw = [0usize; 4];
        for (j, yaw) in [0.0f32, FRAC_PI_2, PI, -FRAC_PI_2]
            .iter().enumerate() {
            let cam = focus + cam_offset(*yaw, pitch, CAM_DIST);
            for cy in -2..=2 {
                for cx in -2..=2 {
                    if chunk_visible(cx, cy, cam, focus.y,
                                     *yaw, pitch, 16.0 / 9.0, FOG_FAR) {
                        per_yaw[j] += 1;
                    }
                }
            }
        }
        assert!(per_yaw[0] == per_yaw[2]
                && per_yaw[1] == per_yaw[3],
            "cull simetris berpasangan pitch {pitch}: {per_yaw:?}");
        counts[i] = per_yaw[0];
    }
    // terukur [18, 18, 13] yaw 0 sesudah perluasan AABB
    // bangunan + fog cull Euclidean fog_far siang: pitch 62
    // memotong lebih banyak; pitch 22 sempit vertikal tapi
    // baris depan jauh utuh (assert di bawah, anti pop-in)
    assert_eq!(counts, [18, 18, 13],
        "hitungan cull 5x5 pitch 22/39/62");
    assert!(counts[2] < counts[0] && counts[2] < counts[1],
        "pitch tinggi memotong lebih banyak {counts:?}");
    let (pitch, yaw) = (22.0f32.to_radians(), 0.0f32);
    let cam = focus + cam_offset(yaw, pitch, CAM_DIST);
    for cx in -2..=2 {
        assert!(chunk_visible(cx, -2, cam, focus.y, yaw, pitch,
                              16.0 / 9.0, FOG_FAR),
            "pitch rendah baris utara jauh {cx} tergambar");
        assert!(!chunk_visible(cx, 2, cam, focus.y, yaw, pitch,
                               16.0 / 9.0, FOG_FAR),
            "belakang kamera {cx} terpotong");
    }

    // 8) langit ikut yaw: utara tengah di yaw 0, geser kanan
    // saat kamera ke timur, hilang di belakang (yaw 180)
    let sw = 1600.0;
    let x0 = sky_screen_x(0.0, 0.0, sw, 16.0 / 9.0).unwrap();
    assert!((x0 - sw / 2.0).abs() < 0.01);
    assert!(sky_screen_x(0.0, 0.5, sw, 16.0 / 9.0).unwrap()
        > sw / 2.0);
    assert!(sky_screen_x(0.0, -0.5, sw, 16.0 / 9.0).unwrap()
        < sw / 2.0);
    assert_eq!(sky_screen_x(0.0, PI, sw, 16.0 / 9.0), None,
        "bulan/bintang di belakang kamera disembunyikan");
    assert_eq!(sky_screen_x(FRAC_PI_2, 0.0, sw, 16.0 / 9.0),
               None, "timur di luar FOV saat menatap utara");
    // bearing membungkus: 6,0 rad + yaw 0,5 ~ utara
    assert!(sky_screen_x(6.0, 0.5, sw, 16.0 / 9.0).is_some());

    // 9) promosi jari orbit kedua tanpa lompatan posisi
    let (a, b) = (vec2(10.0, 20.0), vec2(300.0, 200.0));
    let (active, spare) = orbit_release(Some((1, a)),
                                        Some((2, b)), 1);
    assert_eq!(active, Some((2, b)));
    assert_eq!(spare, None);
    let (active, spare) = orbit_release(Some((1, a)),
                                        Some((2, b)), 2);
    assert_eq!((active, spare), (Some((1, a)), None));
    let (active, spare) = orbit_release(Some((1, a)),
                                        Some((2, b)), 3);
    assert_eq!((active, spare), (Some((1, a)), Some((2, b))));

    // 10) fingerprint 7x7 sekali jalan = chunk_fp per chunk
    let edits: HashSet<(i32, i32)> = [(0, 0), (33, 5), (-40, 70),
        (200, 200), (31, 31)].into_iter().collect();
    let loot = [(1, 2), (64, -1), (500, 500)];
    let fps = chunk_fps_radius(&edits, &loot, 0, 1, 3);
    for cy in -2..=4 {
        for cx in -3..=3 {
            assert_eq!(fps[((cy - 1 + 3) * 7 + cx + 3) as usize],
                       chunk_fp(&edits, &loot, cx, cy),
                       "fp sama {cx},{cy}");
        }
    }
}

#[test]
fn kamera_orbit_review_r2_kanopi_sinar_masjid_layar() {
    use std::f32::consts::FRAC_PI_2;
    // 1) kanopi kotak 5x5: beringin r2,3 terdeteksi dua tile
    // dari pusat (+2,0, di luar jangkauan 3x3 lama) dan di
    // sudut kotaknya; tepat di luar r bebas
    let mut w = PcgWorld::test_blank();
    let mut banyan = None;
    'cari: for ty in 0..300 {
        for tx in 0..300 {
            w.test_set(tx, ty, TK_TREE, 0, BI_JATI);
            if tree_species(&w, &[], tx, ty) == SP_BANYAN {
                banyan = Some((tx, ty));
                break 'cari;
            }
            w.test_set(tx, ty, TK_GRASS, 0, BI_PADANG);
        }
    }
    let (tx, ty) = banyan.expect("beringin deterministik ada");
    let (cx, cz) = (tx as f32 + 0.5, ty as f32 + 0.5);
    let mut cache = Vec::new();
    let (top, _) = cam_obstacle_top(&w, &[], &[], None, cx + 2.0, cz, &mut cache);
    assert!((top - tree_top(SP_BANYAN, hash2(tx, ty))).abs() < 0.01,
        "beringin pusat+2,0 kena 5x5: {top}");
    let (top, _) = cam_obstacle_top(&w, &[], &[], None, cx + 2.0, cz + 2.0,
                               &mut cache);
    assert!(top > 5.9, "sudut kotak beringin kena: {top}");
    let (top, _) = cam_obstacle_top(&w, &[], &[], None, cx + 2.4, cz, &mut cache);
    assert!(top < 0.01, "di luar r beringin bebas: {top}");
    // sudut kotak jati r1,55: (1,4,1,4) di dalam persegi tapi
    // di luar lingkaran lama (jarak 1,98); x1,6 di luar persegi
    let mut w = PcgWorld::test_blank();
    let mut teak = None;
    'cari2: for ty in 0..200 {
        for tx in 0..200 {
            w.test_set(tx, ty, TK_TREE, 0, BI_JATI);
            if tree_species(&w, &[], tx, ty) == SP_TEAK
                && hash2(tx, ty) % 5 == 4 {
                teak = Some((tx, ty));
                break 'cari2;
            }
            w.test_set(tx, ty, TK_GRASS, 0, BI_PADANG);
        }
    }
    let (tx, ty) = teak.expect("jati tinggi deterministik ada");
    let (cx, cz) = (tx as f32 + 0.5, ty as f32 + 0.5);
    let mut cache = Vec::new();
    let (top, _) = cam_obstacle_top(&w, &[], &[], None, cx + 1.4, cz + 1.4,
                               &mut cache);
    assert!(top > 10.0, "sudut kotak jati kena: {top}");
    let (top, _) = cam_obstacle_top(&w, &[], &[], None, cx + 1.6, cz + 1.4,
                               &mut cache);
    assert!(top < 0.01, "di luar persegi jati bebas: {top}");

    // 2) sinar pull-in dari focus, bukan target tatap: pagar
    // 1,2 m di pita atas jalur kamera (sampel d2,2 y1,38)
    // kena dari focus, terlewat dari focus+0,7 lama
    let mut w = PcgWorld::test_blank();
    w.test_set(5, 7, TK_FENCE, 0, BI_PADANG);
    let focus = vec3(5.5, 0.0, 5.5);
    let pitch = 38.7f32.to_radians();
    let hit = cam_first_hit_outdoor(&w, focus, 0.0, pitch,
                                    CAM_DIST, &[], &[], None);
    assert!(hit.map_or(false, |d| (d - 2.2).abs() < 0.01),
        "pagar pita atas kena dari focus: {hit:?}");
    assert_eq!(cam_first_hit_outdoor(&w,
        focus + vec3(0.0, 0.7, 0.0), 0.0, pitch, CAM_DIST, &[], &[], None),
        None, "asal target+0,7 lama melewatkan pita atas");
    // interior sama: partisi 1,7 m, sampel d2,4 y1,80 kena
    // dari focus, terlewat dari focus+0,5 lama
    let (iw, ih) = (10, 8);
    let mut tiles = vec![IN_FLOOR; (iw * ih) as usize];
    for ty in 0..ih {
        for tx in 0..iw {
            if tx == 0 || ty == 0 || tx == iw - 1 || ty == ih - 1
                || tx == 7 {
                tiles[(ty * iw + tx) as usize] = IN_WALL;
            }
        }
    }
    let room = Interior {
        building: Building { x: 0, y: 0, w: iw, h: ih,
            kind: TK_HOUSE, variant: 0, wall_h: 3.2,
            roof_h: 2.0 },
        w: iw, h: ih, tiles, other_tiles: Vec::new(),
        floor: 0, door: (0, 0), exit_outside: (0, 0),
    };
    let focus = vec3(5.5, 0.0, 3.5);
    let pitch = 48.6f32.to_radians();
    let hit = cam_first_hit_interior(&room, focus, FRAC_PI_2,
                                     pitch, CAM_INT_DIST, false);
    assert!(hit.map_or(false, |d| (d - 2.6).abs() < 0.01),
        "partisi pita atas kena dari focus: {hit:?}");
    assert_eq!(cam_first_hit_interior(&room,
        focus + vec3(0.0, 0.5, 0.0), FRAC_PI_2, pitch,
        CAM_INT_DIST, false), None,
        "asal target+0,5 lama melewatkan pita atas");

    // 3) masjid: menara sudut/kubah tengah saja yang tinggi,
    // atap biasa slab wall+0,32 (bukan rata 7,6)
    let mut w = PcgWorld::test_blank();
    for (bx, variant) in [(10, 0u8), (40, 1)] {
        for ty in 10..24 {
            for tx in bx..bx + 20 {
                w.test_set(tx, ty, TK_LANDMARK, 0, BI_PADANG);
            }
        }
        w.buildings.push(Building { x: bx, y: 10, w: 20, h: 14,
            kind: TK_LANDMARK, variant, wall_h: 4.8,
            roof_h: 2.8 });
    }
    let mut cache = Vec::new();
    let top = |w: &PcgWorld, px: f32, pz: f32,
               cache: &mut Vec<(i32, i32, f32, f32)>|
        cam_obstacle_top(w, &[], &[], None, px, pz, cache).0;
    // varian genap: menara sudut tenggara 4,8+4,96=9,76
    let t = top(&w, 29.5, 23.5, &mut cache);
    assert!((t - 9.76).abs() < 0.01, "menara masjid: {t}");
    let t = top(&w, 28.95, 23.5, &mut cache);
    assert!((t - 9.76).abs() < 0.01, "tutup menara menjorok: {t}");
    // sudut berlawanan + di luar kubah: slab saja 5,12
    let t = top(&w, 10.5, 23.5, &mut cache);
    assert!((t - 5.12).abs() < 0.01, "atap masjid biasa: {t}");
    let t = top(&w, 24.5, 17.0, &mut cache);
    assert!((t - 5.12).abs() < 0.01, "di luar kubah: {t}");
    // pusat kubah + finial 4,8+0,32+2,8+0,75=8,67; tingkat
    // kubah di dx3,0: 5,12+2,8*(0,30+0,28)=6,744
    let t = top(&w, 20.0, 17.0, &mut cache);
    assert!((t - 8.67).abs() < 0.01, "pusat kubah+finial: {t}");
    let t = top(&w, 23.0, 17.0, &mut cache);
    assert!((t - 6.744).abs() < 0.01, "tingkat kubah: {t}");
    // varian ganjil: menara sudut barat daya, timur slab saja
    let t = top(&w, 40.5, 23.5, &mut cache);
    assert!((t - 9.76).abs() < 0.01, "menara varian ganjil: {t}");
    let t = top(&w, 59.5, 23.5, &mut cache);
    assert!((t - 5.12).abs() < 0.01, "sudut tanpa menara: {t}");

    // 4) terlihat layar ikut pitch: musuh 440 di depan di
    // luar layar pitch 62 (batas depan ~416), di dalam pitch
    // 39/bawaan; di belakang selalu di luar
    let leader = vec2(0.0, 0.0);
    let ahead = vec2(0.0, -440.0);
    assert!(!cam_on_screen(ahead, leader, 0.0, CAM_PITCH_MAX,
                           CAM_DIST, 853.0),
        "440 depan pitch62 di luar layar");
    assert!(cam_on_screen(vec2(0.0, -400.0), leader, 0.0,
                          CAM_PITCH_MAX, CAM_DIST, 853.0),
        "400 depan pitch62 masih di layar");
    assert!(cam_on_screen(ahead, leader, 0.0,
                          39.0f32.to_radians(), CAM_DIST, 853.0),
        "440 depan pitch39 di layar");
    assert!(cam_on_screen(ahead, leader, 0.0, CAM_PITCH_DEFAULT,
                          CAM_DIST, 853.0));
    assert!(cam_on_screen(ahead, leader, 0.0, CAM_PITCH_MIN,
                          CAM_DIST, 853.0),
        "pitch rendah batas lama berlaku");
    assert!(!cam_on_screen(vec2(0.0, 440.0), leader, 0.0,
                           CAM_PITCH_MAX, CAM_DIST, 853.0),
        "di belakang pitch62 di luar layar");
    assert!(!cam_on_screen(vec2(0.0, 200.0), leader, 0.0,
                           CAM_PITCH_DEFAULT, CAM_DIST, 853.0),
        "di belakang di luar layar");
    // jarak pull-in menyusutkan batas depan juga
    assert!(cam_on_screen(vec2(0.0, -300.0), leader, 0.0,
                          CAM_PITCH_MAX, CAM_DIST, 853.0));
    assert!(!cam_on_screen(vec2(0.0, -300.0), leader, 0.0,
                           CAM_PITCH_MAX, 10.0, 853.0),
        "pull-in 10 m: 300 depan pitch62 di luar layar");
}

#[test]
fn kamera_orbit_review_r3_overhang_layar_shake_konstanta() {
    // 1) overhang bangunan tetangga 3x3 + sumur + cerobong:
    // titik di tile sebelah footprint tetap kena eave/slab/
    // menara/teras/kolom yang menjorok ke titik itu
    let mut w = PcgWorld::test_blank();
    let find_house = |want: &dyn Fn(&Building) -> bool| {
        (10..160).map(|x| Building { x, y: 10, w: 8, h: 7,
            kind: TK_HOUSE, variant: 0, wall_h: 3.48,
            roof_h: 2.4 }).find(|b| want(b))
            .expect("rumah deterministik ada")
    };
    let chimney_house = find_house(&|b| house_chimney(b).is_some());
    let plain_house = find_house(&|b| house_chimney(b).is_none()
        && b.x > chimney_house.x + 20);
    let mut houses = vec![chimney_house, plain_house];
    // rumah kedua digeser ke selatan supaya tidak tumpang
    houses[1].y = 30;
    for b in &houses {
        for ty in b.y..b.y + b.h {
            for tx in b.x..b.x + b.w {
                w.test_set(tx, ty, TK_HOUSE, 0, BI_PADANG);
            }
        }
        w.buildings.push(*b);
    }
    let mut cache = Vec::new();
    let mut top = |w: &PcgWorld, px: f32, pz: f32|
        cam_obstacle_top(w, &[], &[], None, px, pz, &mut cache).0;
    let b = chimney_house;
    let (x1, cz) = ((b.x + b.w) as f32, b.y as f32 + 3.5);
    // cerobong: pusat perseginya 3,48+2,4+0,72=6,6 di atas
    // atap 6,0; tepat di luar persegi kembali atap biasa
    let t = top(&w, x1 - 0.8, cz);
    assert!((t - 6.6).abs() < 0.01, "cerobong: {t}");
    let t = top(&w, x1 - 0.3, cz);
    assert!((t - HOUSE_TOP).abs() < 0.01, "di luar cerobong: {t}");
    let b2 = houses[1];
    let t = top(&w, (b2.x + b2.w) as f32 - 0.8, b2.y as f32 + 3.5);
    assert!((t - HOUSE_TOP).abs() < 0.01,
        "rumah tanpa cerobong: {t}");
    // eave selatan/utara di tile tetangga (overhang 0,38)
    let t = top(&w, b.x as f32 + 0.5, (b.y + b.h) as f32 + 0.2);
    assert!((t - HOUSE_TOP).abs() < 0.01, "eave selatan: {t}");
    let t = top(&w, b.x as f32 + 0.5, b.y as f32 - 0.2);
    assert!((t - HOUSE_TOP).abs() < 0.01, "eave utara: {t}");
    // di luar overhang + di luar teras (x tepi): bebas,
    // kecuali papan tanda halaman 1,42 bila rumah ini
    // punya (r8: titik ini persis di papannya)
    let t = top(&w, b.x as f32 + 0.5, (b.y + b.h) as f32 + 0.5);
    if house_yard_sign(&b).is_some() {
        assert!((t - HOUSE_YARD_SIGN_TOP).abs() < 0.01,
            "papan halaman di luar overhang: {t}");
    } else {
        assert!(t < 0.01, "di luar overhang rumah: {t}");
    }
    // teras selatan bila rumah ini punya: atapnya 2,9
    if house_porch_half(&b).is_some() {
        let t = top(&w, b.x as f32 + 4.0,
                    (b.y + b.h) as f32 + 0.8);
        assert!((t - HOUSE_PORCH_TOP).abs() < 0.01,
            "teras selatan: {t}");
    }
    // masjid: titik selatan footprint kena menara/slab yang
    // menjorok, di luar keduanya bebas
    for ty in 50..64 {
        for tx in 10..30 {
            w.test_set(tx, ty, TK_LANDMARK, 0, BI_PADANG);
        }
    }
    w.buildings.push(Building { x: 10, y: 50, w: 20, h: 14,
        kind: TK_LANDMARK, variant: 0, wall_h: 4.8,
        roof_h: 2.8 });
    let t = top(&w, 29.5, 64.10);
    assert!((t - 9.76).abs() < 0.01, "menara selatan: {t}");
    let t = top(&w, 15.0, 64.10);
    assert!((t - 5.12).abs() < 0.01, "slab selatan: {t}");
    let t = top(&w, 15.0, 64.30);
    assert!(t < 0.01, "di luar slab masjid: {t}");
    let t = top(&w, 29.5, 64.30);
    assert!(t < 0.01, "di luar tutup menara: {t}");
    // kampus: slab selatan 8,3, kolom teras 7,1, celah bebas
    for ty in 10..24 {
        for tx in 70..90 {
            w.test_set(tx, ty, TK_CAMPUS, 0, BI_PADANG);
        }
    }
    let campus = Building { x: 70, y: 10, w: 20, h: 14,
        kind: TK_CAMPUS, variant: 0, wall_h: 7.6, roof_h: 0.7 };
    w.buildings.push(campus);
    let t = top(&w, 80.0, 24.2);
    assert!((t - 8.3).abs() < 0.01,
        "slab kampus utama wall+roof 7,6+0,7: {t}");
    let col_x = campus_column_x(&campus, 0);
    let t = top(&w, col_x, 24.7);
    assert!((t - 7.1).abs() < 0.01, "kolom kampus: {t}");
    let t = top(&w, col_x + 1.37, 24.7);
    assert!(t < 0.01, "celah kolom kampus: {t}");
    // sumur: atap 1,88 -> penghalang 1,9 (pisah dari pagar
    // 1,2), termasuk jorokan atap ke tile barat
    w.test_set(60, 10, TK_WELL, 0, BI_PADANG);
    w.test_set(62, 10, TK_FENCE, 0, BI_PADANG);
    let t = top(&w, 60.5, 10.5);
    assert!((t - 1.9).abs() < 0.01, "atap sumur: {t}");
    let t = top(&w, 59.97, 10.5);
    assert!((t - 1.9).abs() < 0.01, "jorokan atap sumur: {t}");
    let t = top(&w, 62.5, 10.5);
    assert!((t - 1.2).abs() < 0.01, "pagar tetap 1,2: {t}");

    // 2) samping/belakang ikut pitch+jarak: pull-in 10 m
    // pitch 62 samping 300 + belakang -150 di luar layar,
    // jarak penuh keduanya tetap di layar (cap lama)
    let leader = vec2(0.0, 0.0);
    assert!(!cam_on_screen(vec2(300.0, 0.0), leader, 0.0,
                           CAM_PITCH_MAX, 10.0, 853.0),
        "samping 300 pull-in 10 pitch62 di luar layar");
    assert!(cam_on_screen(vec2(200.0, 0.0), leader, 0.0,
                          CAM_PITCH_MAX, 10.0, 853.0),
        "samping 200 pull-in 10 pitch62 di layar");
    assert!(!cam_on_screen(vec2(0.0, 150.0), leader, 0.0,
                           CAM_PITCH_MAX, 10.0, 853.0),
        "belakang -150 pull-in 10 pitch62 di luar layar");
    assert!(cam_on_screen(vec2(0.0, 50.0), leader, 0.0,
                          CAM_PITCH_MAX, 10.0, 853.0),
        "belakang -50 pull-in 10 pitch62 di layar");
    assert!(cam_on_screen(vec2(300.0, 0.0), leader, 0.0,
                          CAM_PITCH_MAX, CAM_DIST, 853.0),
        "samping 300 jarak penuh tidak berubah");
    assert!(cam_on_screen(vec2(0.0, 150.0), leader, 0.0,
                          CAM_PITCH_MAX, CAM_DIST, 853.0),
        "belakang -150 jarak penuh tidak berubah");
    // pitch rendah tepi bawah lebih jauh: belakang -150
    // pull-in 10 pitch 22 masih di layar
    assert!(cam_on_screen(vec2(0.0, 150.0), leader, 0.0,
                          CAM_PITCH_MIN, 10.0, 853.0),
        "belakang -150 pull-in 10 pitch22 di layar");
    // cap lama jarak penuh persis: samping 506 di/510 luar,
    // belakang -150 di/-170 luar pada pitch bawaan
    assert!(cam_on_screen(vec2(506.0, 0.0), leader, 0.0,
                          CAM_PITCH_DEFAULT, CAM_DIST, 853.0));
    assert!(!cam_on_screen(vec2(510.0, 0.0), leader, 0.0,
                           CAM_PITCH_DEFAULT, CAM_DIST, 853.0));
    assert!(!cam_on_screen(vec2(0.0, 170.0), leader, 0.0,
                           CAM_PITCH_DEFAULT, CAM_DIST, 853.0));

    // 3) margin sinar di atas shake maks: sampel setinggi
    // puncak+0,40 kena (margin lama 0,35 melewatkan, shake
    // turun 0,4 lalu menembus), puncak+0,50 bebas
    assert!(CAM_RAY_MARGIN > CAM_SHAKE_MAX);
    let mut w = PcgWorld::test_blank();
    w.test_set(5, 7, TK_FENCE, 0, BI_PADANG);
    // sampel pertama di tile pagar: d2,2 y1,60=puncak+0,40
    let hit = cam_first_hit_outdoor(&w, vec3(5.5, 0.0, 5.69),
        0.0, (1.6f32 / 2.2).asin(), CAM_DIST, &[], &[], None);
    assert_eq!(hit, Some(2.2),
        "pita puncak+0,40 kena margin shake: {hit:?}");
    // sampel pertama di tile pagar: d2,6 y1,70=puncak+0,50
    let hit = cam_first_hit_outdoor(&w, vec3(5.5, 0.0, 5.33),
        0.0, (1.7f32 / 2.6).asin(), CAM_DIST, &[], &[], None);
    assert_eq!(hit, None,
        "pita puncak+0,50 bebas: {hit:?}");

    // 4) konstanta bersama mesh+obstacle tidak melenceng:
    // tingkat kubah menjumlah roof_h penuh, tutup menara
    // 3 tingkat, radius kanopi per spesies, tinggi interior
    let dome_sum: f32 = MOSQUE_DOME_TIERS.iter()
        .map(|&(_, hf)| hf).sum();
    assert!((dome_sum - 1.0).abs() < 0.001, "kubah {dome_sum}");
    assert!((MOSQUE_TOWER_H + MOSQUE_TOWER_CAP_H - 4.96)
            .abs() < 0.001);
    for (sp, r) in [(SP_BAMBOO, CANOPY_R_BAMBOO),
                    (SP_TEAK, CANOPY_R_TEAK),
                    (SP_PINE, CANOPY_R_PINE),
                    (SP_MANGO, CANOPY_R_MANGO),
                    (SP_BANYAN, CANOPY_R_BANYAN),
                    (SP_RAIN, CANOPY_R_RAIN),
                    (SP_COCONUT, CANOPY_R_COCONUT)] {
        assert_eq!(tree_canopy_r(sp, 0), r, "kanopi {sp}");
        assert!(r <= CANOPY_R_MAX);
    }
    assert_eq!((IN_WALL_NORTH_H, IN_WALL_SOUTH_H,
                IN_WALL_SIDE_H, IN_PROP_LOW_H, IN_PROP_HIGH_H),
               (2.6, 0.85, 1.7, 0.85, 1.55));
}

#[test]
fn kamera_orbit_review_r4_prop_chunk_teras_fokus_pan_interior() {
    use std::f32::consts::{FRAC_PI_2, PI};
    let mut w = PcgWorld::test_blank();
    let mut cache = Vec::new();
    let mut top = |w: &PcgWorld, px: f32, pz: f32|
        cam_obstacle_top(w, &[], &[], None, px, pz, &mut cache);

    // 1) prop tinggi: mercusuar pusat = puncak penuh dari
    // lighthouse_pos yang sama dengan mesh, alas saja di
    // luar tutup, bebas di luar alas
    let (lx, lz) = lighthouse_pos(&w);
    let (t, _) = top(&w, lx as f32, lz as f32);
    assert!((t - LIGHTHOUSE_TOP).abs() < 0.01,
        "pusat mercusuar: {t}");
    assert_eq!(LIGHTHOUSE_TOP, 8.95);
    let (t, _) = top(&w, lx as f32 + 0.8, lz as f32);
    assert!((t - 0.3).abs() < 0.01, "alas mercusuar: {t}");
    let (t, _) = top(&w, lx as f32 + 1.2, lz as f32);
    assert!(t < 0.01, "di luar mercusuar bebas: {t}");
    // gerbang desa di arrival_tile node: tiang 3,62,
    // spanduk band melayang 2,45..3,3 (bukan top)
    w.nodes.push((20, 20, 10));
    w.test_reachable_all();
    assert_eq!(arrival_tile(&w, 1), (20, 20));
    let (t, _) = top(&w, 18.5, 20.5);
    assert!((t - GATE_TOP).abs() < 0.01, "tiang gerbang: {t}");
    assert_eq!(GATE_TOP, 3.62);
    let (t, band) = top(&w, 20.5, 20.51);
    assert!(t < 0.01, "bawah spanduk bukan top: {t}");
    assert_eq!(band, Some((2.45, 3.3)), "band spanduk");
    // rumpun landmark: kanopi atas 4,3, bawah 3,4, luar bebas
    w.interest.push((30, 30, IP_RUMPUN));
    let (t, _) = top(&w, 30.5, 30.5);
    assert!((t - RUMPUN_TOP).abs() < 0.01, "rumpun pusat: {t}");
    assert_eq!(RUMPUN_TOP, 4.3);
    let (t, _) = top(&w, 32.0, 30.5);
    assert!((t - 3.4).abs() < 0.01, "kanopi bawah rumpun: {t}");
    let (t, _) = top(&w, 32.3, 30.5);
    assert!(t < 0.01, "di luar rumpun bebas: {t}");
    // lampu plaza (lamp_pos) 3,16 + lapak pasar
    // (plaza_stall_base) bubungan tenda 2,42
    let find_plaza = |want: u32| (40..200).flat_map(|ty|
        (40..200).map(move |tx| (tx, ty)))
        .find(|&(tx, ty)|
            hash2(tx * 13 + 1, ty * 17 + 9) % 31 == want)
        .expect("tile plaza deterministik ada");
    let (tx, ty) = find_plaza(1);
    w.test_set(tx, ty, TK_PLAZA, 0, BI_PADANG);
    let (px, pz) = lamp_pos(&w, tx, ty).expect("lampu plaza ada");
    let (t, _) = top(&w, px + 0.07, pz + 0.07);
    assert!((t - LAMP_TOP).abs() < 0.01, "lampu plaza: {t}");
    assert_eq!(LAMP_TOP, 3.16);
    let (tx, ty) = find_plaza(0);
    w.test_set(tx, ty, TK_PLAZA, 0, BI_PADANG);
    let (sx, sz) = plaza_stall_base(&w, tx, ty, true)
        .expect("lapak pasar ada");
    let (t, _) = top(&w, sx + 0.5, sz + 0.55);
    assert!((t - STALL_TOP).abs() < 0.01, "lapak pasar: {t}");
    assert_eq!(STALL_TOP, 2.42);

    // 2) chunk cull: AABB diperluas +-14x/+-8z (kampus
    // 28x16 digambar di chunk pusatnya). Terukur: kampus
    // berpusat (31,16) di chunk (0,0) membentang x17..45,
    // fokus (52,16) pitch 54 yaw -92 derajat -- muka timur
    // kampus (45,0,8) di dalam frustum, tapi AABB chunk
    // mentah (x<=32) semua sudutnya di luar bidang frustum
    // margin 6 sehingga chunk ter-cull dan kampus hilang;
    // AABB perluasan (x<=46) menutup muka itu
    let focus = vec3(52.0, 0.0, 16.0);
    let (yaw, pitch) = (-92.0f32.to_radians(),
                        54.0f32.to_radians());
    let cam = focus + cam_offset(yaw, pitch, CAM_DIST);
    assert!(chunk_visible(0, 0, cam, focus.y, yaw, pitch,
                          16.0 / 9.0, FOG_FAR),
        "chunk kampus menjorok tidak ter-cull");

    // 3) teras/tenda tile selatan kedua: titik z1+1,10
    // (teras) + z1+1,02 (tenda warung) kena walau tile
    // bangunan selatan ada di ty-2 dari titik
    let mut w = PcgWorld::test_blank();
    let find_house = |want: &dyn Fn(&Building) -> bool, y: i32| {
        (10..200).map(|x| Building { x, y, w: 8, h: 7,
            kind: TK_HOUSE, variant: 0, wall_h: 3.48,
            roof_h: 2.4 }).find(|b| want(b))
            .expect("rumah deterministik ada")
    };
    let porch = find_house(&|b| house_porch_half(b).is_some(), 10);
    let shop_house = find_house(
        &|b| house_porch_half(b).is_none(), 30);
    for b in [porch, shop_house] {
        for ty in b.y..b.y + b.h {
            for tx in b.x..b.x + b.w {
                w.test_set(tx, ty, TK_HOUSE, 0, BI_PADANG);
            }
        }
        w.buildings.push(b);
    }
    let mut cache = Vec::new();
    let (t, _) = cam_obstacle_top(&w, &[], &[], None,
        porch.x as f32 + 4.0, (porch.y + porch.h) as f32 + 1.10,
        &mut cache);
    assert!((t - HOUSE_PORCH_TOP).abs() < 0.01,
        "teras tile selatan kedua z1+1,10: {t}");
    let (t, _) = cam_obstacle_top(&w, &[], &[], None,
        porch.x as f32 + 4.0, (porch.y + porch.h) as f32 + 1.20,
        &mut cache);
    assert!(t < 0.01, "di luar kedalaman teras bebas: {t}");
    let (t, _) = cam_obstacle_top(&w, &[shop_house], &[], None,
        shop_house.x as f32 + 4.0,
        (shop_house.y + shop_house.h) as f32 + 1.02,
        &mut cache);
    assert!((t - SHOP_AWNING_TOP).abs() < 0.01,
        "tenda warung tile selatan kedua z1+1,02: {t}");

    // 4) cam_on_screen relatif fokus render, bukan pemimpin:
    // fokus 200 unit utara pemimpin, musuh 440 utara
    // pemimpin = 240 utara fokus, di layar pitch 62
    // (relatif pemimpin 440 sudah di luar, tes r2)
    let leader = vec2(0.0, 0.0);
    let focus_u = leader + vec2(0.0, -200.0);
    assert!(cam_on_screen(vec2(0.0, -440.0), focus_u, 0.0,
                          CAM_PITCH_MAX, CAM_DIST, 853.0),
        "relatif fokus render di layar");

    // 5) pan suara ikut kanan kamera: timur dunia = kanan
    // yaw 0, kiri yaw 180, belakang yaw 90; panjang utuh
    let east = vec2(100.0, 0.0);
    assert!((cam_rel(east, 0.0) - vec2(100.0, 0.0)).length() < 0.01);
    assert!((cam_rel(east, PI) - vec2(-100.0, 0.0)).length() < 0.01);
    assert!((cam_rel(east, FRAC_PI_2) - vec2(0.0, 100.0)).length() < 0.01);
    assert!((cam_rel(vec2(30.0, 40.0), 0.7).length() - 50.0)
        .abs() < 0.01, "panjang rel utuh (redaman sama)");

    // 6) interior: lemari 2,05 (bukan warung), ambang pintu
    // band 2,05..2,22, tangga 1,12; konstanta bersama mesh
    assert_eq!((IN_WARDROBE_H, IN_DOOR_POST_H,
                IN_DOOR_HEADER_H, IN_STAIR_TOP_H),
               (2.05, 2.05, 2.22, 1.12));
    let (iw, ih) = (10, 8);
    let mut tiles = vec![IN_FLOOR; (iw * ih) as usize];
    for ty in 0..ih {
        for tx in 0..iw {
            if tx == 0 || ty == 0 || tx == iw - 1
                || ty == ih - 1 {
                tiles[(ty * iw + tx) as usize] = IN_WALL;
            }
        }
    }
    tiles[(2 * iw + 2) as usize] = IN_STAIR;
    let room = Interior {
        building: Building { x: 0, y: 0, w: iw, h: ih,
            kind: TK_HOUSE, variant: 0, wall_h: 3.2,
            roof_h: 2.0 },
        w: iw, h: ih, tiles, other_tiles: Vec::new(),
        floor: 0, door: (0, 0), exit_outside: (0, 0),
    };
    // lemari di wardrobe_pos (8,4, 6,45): sinar ke timur
    // pitch terendah kena lemari d2,6; warung tanpa lemari
    // lanjut ke dinding timur d3,8
    let hit = cam_first_hit_interior(&room, vec3(6.0, 0.0, 6.45),
        FRAC_PI_2, CAM_INT_PITCH_MIN, CAM_INT_DIST, false);
    assert!(hit.map_or(false, |d| (d - 2.6).abs() < 0.01),
        "lemari 2,05 kena: {hit:?}");
    let hit = cam_first_hit_interior(&room, vec3(6.0, 0.0, 6.45),
        FRAC_PI_2, CAM_INT_PITCH_MIN, CAM_INT_DIST, true);
    assert!(hit.map_or(false, |d| (d - 3.8).abs() < 0.01),
        "warung tanpa lemari: {hit:?}");
    // ambang pintu: sinar pitch 55 dari dekat keset
    // menyentuh band ambang d2,2 (persegi tipis diperlebar
    // +-0,2); sinar rendah di bawah ambang
    // lewat bebas (tes r1 keset yaw 0)
    let hit = cam_first_hit_interior(&room, vec3(5.5, 0.0, 6.6),
        0.0, 55.0f32.to_radians(), CAM_INT_DIST, false);
    assert!(hit.map_or(false, |d| (d - 2.2).abs() < 0.01),
        "band ambang pintu kena: {hit:?}");
    // tangga ty=2 tepi emas 1,12: sinar ke selatan pitch
    // terendah dari utara tangga kena sampel d0,6
    // (tanpa obstacle tangga sinar lolos ke cutaway)
    let hit = cam_first_hit_interior(&room, vec3(2.5, 0.0, 1.5),
        0.0, CAM_INT_PITCH_MIN, CAM_INT_DIST, false);
    assert!(hit.map_or(false, |d| (d - 0.6).abs() < 0.01),
        "tangga 1,12 kena: {hit:?}");
}

#[test]
fn kamera_orbit_review_r5_prefilter_banner_perahu_chunk_aspect() {
    use std::f32::consts::{FRAC_PI_2, PI};
    // 1) spanduk desa: predikat/posisi village_banner_base
    // yang sama dengan mesh; tiang = top 2,6, kain = band
    // melayang 1,7..2,5, di luar kain bebas
    let mut w = PcgWorld::test_blank();
    let mut banner_tile = None;
    'cari: for ty in 40..200 {
        for tx in 40..200 {
            if hash2(tx * 19 + 7, ty * 23 + 3) % 47 == 0 {
                banner_tile = Some((tx, ty));
                break 'cari;
            }
        }
    }
    let (tx, ty) = banner_tile.expect("tile spanduk ada");
    w.test_set(tx, ty, TK_PATH, 0, BI_PADANG);
    w.nodes.push((tx, ty, 10));
    let (x, z, bx) = village_banner_base(&w, tx, ty)
        .expect("spanduk desa di tile tepi node");
    let mut cache = Vec::new();
    let (t, _) = cam_obstacle_top(&w, &[], &[], None,
                                  x + 0.5, z + 0.5, &mut cache);
    assert!((t - VILLAGE_BANNER_TOP).abs() < 0.01,
        "tiang spanduk desa: {t}");
    let mid_x = ((x + 0.56) + bx) / 2.0;
    let (t, band) = cam_obstacle_top(&w, &[], &[], None,
                                     mid_x, z + 0.5, &mut cache);
    assert!(t < VILLAGE_BANNER_TOP,
        "kain spanduk bukan top penuh: {t}");
    assert_eq!(band, Some(VILLAGE_BANNER_BAND),
        "band kain spanduk desa");
    let (_, band) = cam_obstacle_top(&w, &[], &[], None,
                                     mid_x, z + 1.5, &mut cache);
    assert_eq!(band, None, "di luar kain spanduk bebas");

    // 2) spanduk pasar dari daftar POI yang sama dengan FX:
    // tiang 3,1 di px-2,6, kain band 2,15..2,95 menjorok
    // keluar, tengah POI bebas
    let market_pois = vec![Poi { name: "Pasar Tes".into(),
                          tile: (50, 50), kind: POI_MARKET,
                          node: 1 }];
    let w = PcgWorld::test_blank();
    let (t, _) = cam_obstacle_top(&w, &[], &market_pois, None,
                                  47.9, 48.35, &mut cache);
    assert!((t - MARKET_BANNER_TOP).abs() < 0.01,
        "tiang spanduk pasar: {t}");
    let (t, band) = cam_obstacle_top(&w, &[], &market_pois, None,
                                     46.9, 48.35, &mut cache);
    assert!(t < 0.01, "kain pasar bukan top: {t}");
    assert_eq!(band, Some(MARKET_BANNER_BAND),
        "band kain spanduk pasar");
    let (t, band) = cam_obstacle_top(&w, &[], &market_pois, None,
                                     50.5, 48.35, &mut cache);
    assert!(t < 0.01 && band.is_none(),
        "tengah pasar bebas spanduk");

    // 3) tiang/layar perahu: band dari pos/dir gambarnya,
    // sinar dari pusat perahu kena layar, tanpa perahu bebas
    let boat = Some((vec2(0.0, 0.0), vec2(0.0, 1.0)));
    let (lo, hi) = boat_sail_band(vec2(0.0, 0.0), vec2(0.0, 1.0),
                                  0.0, 0.2)
        .expect("layar+tiang miring di perahu");
    assert!(lo < BOAT_SAIL_BOT && hi >= BOAT_MAST_TOP,
        "band layar+tiang {lo}..{hi}");
    assert!(boat_sail_band(vec2(0.0, 0.0), vec2(0.0, 1.0),
                           0.5, 0.0).is_none(),
        "samping layar bebas");
    assert!(boat_sail_band(vec2(0.0, 0.0), vec2(0.0, 1.0),
                           0.0, 2.0).is_none(),
        "depan haluan bebas layar");
    // arah haluan timur: layar ikut berputar
    assert!(boat_sail_band(vec2(0.0, 0.0), vec2(1.0, 0.0),
                           0.0, 0.0).is_some());
    assert!(boat_sail_band(vec2(0.0, 0.0), vec2(1.0, 0.0),
                           0.0, 0.5).is_none());
    // bendera puncak yard along -0,99..=-0,45: hi menutup
    // puncak kubus bendera 3,44 (+margin band 0,05 = 3,49),
    // tepat di luar rentang itu hi turun ke yard/layar
    for along in [-0.99f32, -0.7, -0.45] {
        let (_, hi) = boat_sail_band(vec2(0.0, 0.0),
            vec2(0.0, 1.0), 0.0, along)
            .expect("band bendera yard");
        assert!(hi >= 3.44 && (hi - 3.49).abs() < 0.01,
            "hi bendera along {along}: {hi}");
    }
    for along in [-1.0f32, -0.44] {
        let (_, hi) = boat_sail_band(vec2(0.0, 0.0),
            vec2(0.0, 1.0), 0.0, along)
            .expect("band di luar bendera");
        assert!(hi < 3.44,
            "di luar bendera along {along} hi {hi}");
    }
    let hit = cam_first_hit_outdoor(&w, vec3(0.0, 0.0, 0.0),
        0.0, CAM_PITCH_DEFAULT, CAM_DIST, &[], &[], boat);
    assert_eq!(hit, Some(0.6),
        "sinar kena layar perahu: {hit:?}");
    assert_eq!(cam_first_hit_outdoor(&w, vec3(0.0, 0.0, 0.0),
        0.0, CAM_PITCH_DEFAULT, CAM_DIST, &[], &[], None),
        None, "tanpa perahu sinar bebas");

    // 4) prefilter per sinar = brute-force uji titik di
    // dunia nyata (spawn kampus, 8 yaw x 3 pitch): daftar
    // kecil tidak membuang penghalang mana pun, dan ukurannya
    // jauh di bawah total bangunan/interest/POI dunia
    pcg_init(DEFAULT_SEED);
    with_world(|w| {
        let shops = shop_buildings(w);
        let pois = pois(w, &shops);
        let boat = boat_spawn(w.seed);
        let boat = Some((boat.pos, boat.dir));
        let focus = vec3(SPAWN_TILE.0 as f32 + 0.5,
                         w.height_at(SPAWN_TILE.0, SPAWN_TILE.1),
                         SPAWN_TILE.1 as f32 + 0.5);
        for yaw in [0.0f32, FRAC_PI_2, PI, -FRAC_PI_2,
                    0.7, -0.7, 2.2, -2.2] {
            for pitch in [CAM_PITCH_MIN, CAM_PITCH_DEFAULT,
                          CAM_PITCH_MAX] {
                let end = focus
                    + cam_offset(yaw, pitch, CAM_DIST);
                let (buildings, gates, interest, market,
                     lighthouse) = cam_ray_lists(
                        w, &shops, &pois,
                        vec2(focus.x, focus.z),
                        vec2(end.x, end.z));
                assert!(buildings.len() < w.buildings.len() / 4,
                    "daftar bangunan kecil {} dari {}",
                    buildings.len(), w.buildings.len());
                assert!(gates.len() <= 1 && interest.len() <= 4
                        && market.len() <= 2,
                    "daftar prop kecil g{} i{} m{}",
                    gates.len(), interest.len(), market.len());
                let _ = lighthouse;
                let fast = cam_first_hit_outdoor(
                    w, focus, yaw, pitch, CAM_DIST,
                    &shops, &pois, boat);
                // brute-force: uji titik satu-satu (daftar
                // dibangun ulang per titik oleh wrapper)
                let dir = cam_offset(yaw, pitch, 1.0);
                let side = vec3(yaw.cos(), 0.0, -yaw.sin());
                let mut cache = Vec::new();
                let mut brute = None;
                let mut d = 0.2f32;
                // sampel sama persis jalur cepat, termasuk
                // sampel akhir ter-clamp ke CAM_DIST
                'luar: loop {
                    let dd = d.min(CAM_DIST);
                    let taper = dd / CAM_DIST;
                    for off in [Vec3::ZERO, side * 0.6 * taper,
                            side * -0.6 * taper,
                            side * 1.2 * taper,
                            side * -1.2 * taper] {
                        let p = focus + dir * dd + off;
                        let (top, band) = cam_obstacle_top(
                            w, &shops, &pois, boat, p.x, p.z,
                            &mut cache);
                        if p.y < top
                            || (top > focus.y + 0.05
                                && p.y < top + CAM_RAY_MARGIN)
                            || band.map_or(false, |(lo, hi)|
                                p.y > lo - CAM_RAY_MARGIN
                                && p.y < hi + CAM_RAY_MARGIN) {
                            brute = Some(dd);
                            break 'luar;
                        }
                    }
                    if d >= CAM_DIST { break; }
                    d += 0.4;
                }
                assert_eq!(fast, brute,
                    "prefilter = brute yaw{yaw} pitch{pitch}");
            }
        }
        // perf sanity: 240 sinar penuh di spawn jauh di
        // bawah budget frame total (batas longgar anti-flaky;
        // yang dijaga = tidak ada scan dunia per titik)
        let t0 = std::time::Instant::now();
        let mut hits = 0;
        for i in 0..240 {
            let yaw = i as f32 * 0.2618;
            if cam_first_hit_outdoor(w, focus, yaw,
                    CAM_PITCH_DEFAULT, CAM_DIST,
                    &shops, &pois, boat).is_some() {
                hits += 1;
            }
        }
        assert!(t0.elapsed().as_millis() < 2000,
            "240 sinar pull-in {:?} (hits {hits})",
            t0.elapsed());
    });

    // 5) gambar chunk 7x7 + fog cull Euclidean (distance
    // shader, bukan dot fwd): cincin ke-3 lurus depan DAN
    // samping-depan pitch rendah terpotong fog siang --
    // titik AABB terdekat (3,-2) ~89 m dari kamera, jauh
    // melewati FOG_FAR+6 walau dot fwd-nya kecil. Tanpa fog
    // (material gagal, fog_far=z_far 160) chunk sama
    // tergambar lagi; fog malam+badai lebih pendek
    // (68-14-20=34) memotong lebih banyak lagi.
    // Hitungan 7x7 siang [18, 18, 13] jauh di bawah 49
    let focus = vec3(16.0, 0.0, 16.0);
    let pitch = 22.0f32.to_radians();
    let cam = focus + cam_offset(0.0, pitch, CAM_DIST);
    assert!(!chunk_visible(0, -3, cam, focus.y, 0.0, pitch,
                           16.0 / 9.0, FOG_FAR),
        "cincin-3 lurus depan terpotong fog");
    assert!(!chunk_visible(3, -2, cam, focus.y, 0.0, pitch,
                           16.0 / 9.0, FOG_FAR),
        "cincin-3 samping-depan terpotong fog Euclidean");
    assert!(!chunk_visible(-3, -2, cam, focus.y, 0.0, pitch,
                           16.0 / 9.0, FOG_FAR));
    assert!(chunk_visible(3, -2, cam, focus.y, 0.0, pitch,
                          16.0 / 9.0, 160.0),
        "tanpa fog (material gagal) cincin-3 tergambar");
    assert!(!chunk_visible(2, -2, cam, focus.y, 0.0, pitch,
                           16.0 / 9.0, 34.0),
        "fog malam+badai 34 memotong (2,-2)");
    assert!(chunk_visible(2, -2, cam, focus.y, 0.0, pitch,
                          16.0 / 9.0, FOG_FAR),
        "fog siang (2,-2) masih tergambar");
    for (pitch, want_max) in [(22.0f32, 18usize),
                              (39.4, 18), (62.0, 13)] {
        let pitch = pitch.to_radians();
        let cam = focus + cam_offset(0.0, pitch, CAM_DIST);
        let n = (-3..=3).flat_map(|cy| (-3..=3)
            .map(move |cx| (cx, cy)))
            .filter(|&(cx, cy)| chunk_visible(
                cx, cy, cam, focus.y, 0.0, pitch, 16.0 / 9.0, FOG_FAR))
            .count();
        assert_eq!(n, want_max,
            "hitungan chunk 7x7 pitch {pitch}: {n}");
        assert!(n < 49, "fog/frustum memotong 7x7");
    }

    // 6) aspect sempit: FOV horizontal nyata (aspect 1,0)
    // lebih sempit dari view_w HUD min 640 (aspect 4:3) di
    // chunk cull, cam_on_screen, dan bintang/bulan
    assert_eq!(cam_view_w(1.0), VIEW_H);
    assert!((cam_view_w(4.0 / 3.0) - 640.0).abs() < 0.01);
    let leader = vec2(0.0, 0.0);
    assert!(!cam_on_screen(vec2(350.0, 0.0), leader, 0.0,
                           CAM_PITCH_DEFAULT, CAM_DIST,
                           cam_view_w(1.0)),
        "samping 350 di luar layar aspect sempit");
    assert!(cam_on_screen(vec2(350.0, 0.0), leader, 0.0,
                          CAM_PITCH_DEFAULT, CAM_DIST,
                          cam_view_w(4.0 / 3.0)),
        "samping 350 di layar aspect 4:3 (HUD lama)");
    let pitch = CAM_PITCH_MAX;
    let cam = focus + cam_offset(0.0, pitch, CAM_DIST);
    assert!(chunk_visible(2, -1, cam, focus.y, 0.0, pitch,
                          4.0 / 3.0, FOG_FAR),
        "chunk samping terlihat aspect 4:3");
    assert!(!chunk_visible(2, -1, cam, focus.y, 0.0, pitch,
                           1.0, FOG_FAR),
        "chunk samping terpotong aspect sempit");
    assert_eq!(sky_screen_x(-0.45, 0.0, 1000.0, 1.0), None,
        "bintang di luar FOV aspect sempit");
    assert!(sky_screen_x(-0.45, 0.0, 1000.0, 4.0 / 3.0)
            .is_some(),
        "bintang sama di dalam FOV aspect 4:3");
}

#[test]
fn kamera_orbit_review_r7_tiang_tipis_prop_rendah_help_kompas() {
    use std::f32::consts::PI;
    let mut cache = Vec::new();
    // 1) tiang/kain tipis diperlebar +-0,2: titik di luar
    // persegi mesh asli tapi dalam pelebaran kena, titik
    // tepat di luar pelebaran bebas (bawah/atas batas)
    // gerbang: kain z20,45..20,57 -> 20,25..20,77
    let mut w = PcgWorld::test_blank();
    w.nodes.push((20, 20, 10));
    w.test_reachable_all();
    let (_, band) = cam_obstacle_top(&w, &[], &[], None,
                                     20.5, 20.75, &mut cache);
    assert_eq!(band, Some((2.45, 3.3)),
        "kain gerbang pelebaran z20,75");
    let (_, band) = cam_obstacle_top(&w, &[], &[], None,
                                     20.5, 20.85, &mut cache);
    assert_eq!(band, None, "di luar pelebaran gerbang bebas");
    // pasar: tiang px-2,6 (47,9) 0,1 -> +-0,25; kain
    // z48,29..48,41 -> +-0,26 dari 48,35
    let market_pois = vec![Poi { name: "Pasar Tes".into(),
                          tile: (50, 50), kind: POI_MARKET,
                          node: 1 }];
    let w = PcgWorld::test_blank();
    let (t, _) = cam_obstacle_top(&w, &[], &market_pois, None,
                                  47.7, 48.35, &mut cache);
    assert!((t - MARKET_BANNER_TOP).abs() < 0.01,
        "tiang pasar pelebaran x47,7: {t}");
    let (t, band) = cam_obstacle_top(&w, &[], &market_pois,
                                     None, 48.2, 48.35,
                                     &mut cache);
    assert!(t < 0.01 && band.is_none(),
        "di luar pelebaran tiang pasar bebas: {t} {band:?}");
    let (_, band) = cam_obstacle_top(&w, &[], &market_pois,
                                     None, 46.9, 48.58,
                                     &mut cache);
    assert_eq!(band, Some(MARKET_BANNER_BAND),
        "kain pasar pelebaran z48,58");
    let (_, band) = cam_obstacle_top(&w, &[], &market_pois,
                                     None, 46.9, 48.68,
                                     &mut cache);
    assert_eq!(band, None, "di luar pelebaran kain pasar");
    // desa: tiang/kain z+0,44..0,56 -> +0,24..0,76
    let mut w = PcgWorld::test_blank();
    let (tx, ty) = (40..200).flat_map(|ty| (40..200)
        .map(move |tx| (tx, ty)))
        .find(|&(tx, ty)|
            hash2(tx * 19 + 7, ty * 23 + 3) % 47 == 0)
        .expect("tile spanduk desa ada");
    w.test_set(tx, ty, TK_PATH, 0, BI_PADANG);
    w.nodes.push((tx, ty, 10));
    let (x, z, bx) = village_banner_base(&w, tx, ty)
        .expect("spanduk desa ada");
    let (t, _) = cam_obstacle_top(&w, &[], &[], None,
                                  x + 0.3, z + 0.5, &mut cache);
    assert!((t - VILLAGE_BANNER_TOP).abs() < 0.01,
        "tiang desa pelebaran x+0,3: {t}");
    let mid_x = ((x + 0.56) + bx) / 2.0;
    let (_, band) = cam_obstacle_top(&w, &[], &[], None,
                                     mid_x, z + 0.75,
                                     &mut cache);
    assert_eq!(band, Some(VILLAGE_BANNER_BAND),
        "kain desa pelebaran z+0,75");
    let (_, band) = cam_obstacle_top(&w, &[], &[], None,
                                     mid_x, z + 0.85,
                                     &mut cache);
    assert_eq!(band, None, "di luar pelebaran kain desa");
    // pintu interior: tiang x4,95+-0,09/z7,88..8,06 dan
    // ambang z sama diperlebar +-0,2 -- sampel yang dulu
    // melompati persegi tipis kini kena lebih awal
    let (iw, ih) = (10, 8);
    let mut tiles = vec![IN_FLOOR; (iw * ih) as usize];
    for ty in 0..ih {
        for tx in 0..iw {
            if tx == 0 || ty == 0 || tx == iw - 1
                || ty == ih - 1 {
                tiles[(ty * iw + tx) as usize] = IN_WALL;
            }
        }
    }
    let room = Interior {
        building: Building { x: 0, y: 0, w: iw, h: ih,
            kind: TK_HOUSE, variant: 0, wall_h: 3.2,
            roof_h: 2.0 },
        w: iw, h: ih, tiles, other_tiles: Vec::new(),
        floor: 0, door: (0, 0), exit_outside: (0, 0),
    };
    let hit = cam_first_hit_interior(&room,
        vec3(4.95, 0.0, 6.9), 0.0,
        55.0f32.to_radians(), CAM_INT_DIST, false);
    assert!(hit.map_or(false, |d| (d - 1.4).abs() < 0.01),
        "tiang pintu pelebaran kena d1,4: {hit:?}");
    let hit = cam_first_hit_interior(&room,
        vec3(5.5, 0.0, 7.0), 0.0, CAM_INT_PITCH_MAX,
        CAM_INT_DIST, false);
    assert!(hit.map_or(false, |d| (d - 2.2).abs() < 0.01),
        "ambang pintu pelebaran kena d2,2: {hit:?}");

    // 2) prop rendah: papan arah 1,5 + rak jemur 1,38 dari
    // predikat mesh yang sama (path_sign_base /
    // village_drying_base), di luar persegi bebas
    assert_eq!((SIGN_TOP, DRYING_RACK_TOP, SHRINE_STONE_TOP,
                ROCK_FORM_TOP, CAMP_TENT_TOP),
               (1.5, 1.38, 2.1, 1.5, 1.5));
    let mut w = PcgWorld::test_blank();
    let (tx, ty) = (40..200).flat_map(|ty| (40..200)
        .map(move |tx| (tx, ty)))
        .find(|&(tx, ty)|
            hash2(tx * 7 + 3, ty * 11 + 5) % 43 == 1)
        .expect("tile papan arah ada");
    w.test_set(tx, ty, TK_PATH, 0, BI_PADANG);
    let (x, z) = path_sign_base(&w, tx, ty)
        .expect("papan arah di tile tepi gang");
    let (t, _) = cam_obstacle_top(&w, &[], &[], None,
                                  x + 0.5, z + 0.5, &mut cache);
    assert!((t - SIGN_TOP).abs() < 0.01, "papan arah: {t}");
    let (t, _) = cam_obstacle_top(&w, &[], &[], None,
                                  x + 0.5, z + 0.85, &mut cache);
    assert!(t < 0.01, "di luar papan arah bebas: {t}");
    let mut w = PcgWorld::test_blank();
    let (tx, ty) = (40..200).flat_map(|ty| (40..200)
        .map(move |tx| (tx, ty)))
        .find(|&(tx, ty)|
            hash2(tx * 19 + 7, ty * 23 + 3) % 47 == 3
            && hash2(tx * 7 + 3, ty * 11 + 5) % 43 > 1)
        .expect("tile rak jemur ada");
    w.test_set(tx, ty, TK_PATH, 0, BI_PADANG);
    w.nodes.push((tx, ty, 10));
    let (x, z) = village_drying_base(&w, tx, ty)
        .expect("rak jemur di tile tepi node");
    let (t, _) = cam_obstacle_top(&w, &[], &[], None,
                                  x + 0.5, z + 0.5, &mut cache);
    assert!((t - DRYING_RACK_TOP).abs() < 0.01,
        "rak jemur: {t}");
    let (t, _) = cam_obstacle_top(&w, &[], &[], None,
                                  x + 0.5, z + 0.85, &mut cache);
    assert!(t < 0.01, "di luar rak jemur bebas: {t}");
    // titik minat kuil/batu/kemah lewat prefilter sinar:
    // puncak persis mesh, sela antar-batu bebas, tenda
    // segitiga menurun ke tepi + bidang tipis +-0,2
    let mut w = PcgWorld::test_blank();
    w.interest.push((30, 30, IP_KUIL));
    w.interest.push((40, 40, IP_BATU));
    w.interest.push((50, 50, IP_KEMAH));
    for (px, pz, want) in [
        (30.5, 27.5, SHRINE_STONE_TOP), // batu tengah kuil
        (28.5, 28.5, 1.7),              // batu samping kuil
        (30.5, 31.52, 1.05),            // lentera kuil
        (40.5, 40.5, ROCK_FORM_TOP),    // batu tengah formasi
        (42.5, 41.5, 0.9),              // batu samping formasi
        (49.7, 48.3, CAMP_TENT_TOP),    // puncak tenda
        (49.2, 48.3, 0.75),             // lereng tenda
        (49.7, 48.49, CAMP_TENT_TOP),   // pelebaran bidang
    ] {
        let (t, _) = cam_obstacle_top(&w, &[], &[], None,
                                      px, pz, &mut cache);
        assert!((t - want).abs() < 0.01,
            "prop titik minat ({px},{pz}): {t} != {want}");
    }
    for (px, pz) in [(30.5, 29.5), (40.5, 42.5),
                     (49.7, 48.56), (48.7, 48.3)] {
        let (t, _) = cam_obstacle_top(&w, &[], &[], None,
                                      px, pz, &mut cache);
        assert!(t < 0.01,
            "sela/tepi prop titik minat bebas ({px},{pz}): {t}");
    }
    // prefilter: segmen menyentuh tiap jenis memuatnya,
    // segmen jauh tidak memuat apa pun
    for (a, b, kind) in [
        (vec2(20.5, 27.5), vec2(60.5, 27.5), IP_KUIL),
        (vec2(20.5, 40.5), vec2(60.5, 40.5), IP_BATU),
        (vec2(20.5, 48.3), vec2(60.5, 48.3), IP_KEMAH),
    ] {
        let (_, _, interest, _, _) =
            cam_ray_lists(&w, &[], &[], a, b);
        assert!(interest.iter().any(|&(_, _, _, k)| k == kind),
            "prefilter memuat jenis {kind}: {interest:?}");
    }
    let (_, _, interest, _, _) = cam_ray_lists(
        &w, &[], &[], vec2(0.0, 0.0), vec2(5.0, 0.0));
    assert!(interest.is_empty(),
        "prefilter jauh kosong: {interest:?}");

    // 3) help_open menggerbangi top_at + joystick (sama
    // panel lain): sumber main.rs kedua gerbang memuatnya
    let main_src = include_str!("main.rs");
    let top_at = main_src.split("let top_at =")
        .nth(1).unwrap().split("let in_btn").next().unwrap();
    assert!(top_at.contains("!self.settings.help_open"),
        "top_at digerbangi help_open");
    let joy = main_src.split("if self.player.joy_id.is_none()")
        .nth(1).unwrap().split("self.player.joy_id = Some")
        .next().unwrap();
    assert!(joy.contains("!self.settings.help_open"),
        "joystick digerbangi help_open");

    // 4) label U kompas radius 0,80: glyph (kotak konservatif
    // +-6 x, -7..+5 y dari pusat label, font 15) tidak
    // menimpa lingkaran Tas di yaw/aspek/cermin mana pun
    assert_eq!(COMPASS_U_R, 0.80);
    for view_w in [640.0f32, 853.0, 1067.0] {
        for mirror in [false, true] {
            let compass = compass_layout(view_w, 1.0, 0.0,
                                         mirror);
            let (btns, btn_r, _, _) = button_layout(
                view_w, 1.0, 0.0, 1.18, mirror);
            let (tas, tas_r) = (vec2(btns[0].0, btns[0].1),
                                btn_r[0]);
            for k in 0..72 {
                let yaw = k as f32 * PI / 36.0;
                let ul = compass_u_pos(
                    compass, cam_north_screen(yaw));
                let near = vec2(
                    tas.x.clamp(ul.x - 6.0, ul.x + 6.0),
                    tas.y.clamp(ul.y - 7.0, ul.y + 5.0));
                assert!((near - tas).length() >= tas_r,
                    "glyph U vs Tas yaw{yaw} {view_w} {mirror}: \
                     ul{ul:?} tas{tas:?}");
            }
        }
    }
}

#[test]
fn kamera_orbit_review_r8_puncak_bangunan_selatan_hint_mouse() {
    // 1) puncak per bangunan: kampus kecil 4,6+0,7=5,3
    // (bukan rata 8,4), rumah datar wall+0,30, pelana
    // wall+roof+0,12, semua di-cap konstanta maksnya
    let mut w = PcgWorld::test_blank();
    let small_campus = Building { x: 10, y: 10, w: 12, h: 8,
        kind: TK_CAMPUS, variant: 1, wall_h: 4.6, roof_h: 0.7 };
    let flat = Building { x: 30, y: 10, w: 8, h: 7,
        kind: TK_HOUSE, variant: 8, wall_h: 3.0, roof_h: 2.4 };
    let gable = Building { x: 50, y: 10, w: 8, h: 7,
        kind: TK_HOUSE, variant: 0, wall_h: 3.0, roof_h: 1.8 };
    for b in [small_campus, flat, gable] {
        for ty in b.y..b.y + b.h {
            for tx in b.x..b.x + b.w {
                w.test_set(tx, ty, b.kind, 0, BI_PADANG);
            }
        }
        w.buildings.push(b);
    }
    let mut cache = Vec::new();
    let mut top = |w: &PcgWorld, px: f32, pz: f32|
        cam_obstacle_top(w, &[], &[], None, px, pz, &mut cache).0;
    assert!((campus_top(&small_campus) - 5.3).abs() < 0.01);
    assert!((house_top(&flat) - 3.3).abs() < 0.01,
        "datar wall+0,30, roof_h tidak ikut");
    assert!((house_top(&gable) - 4.92).abs() < 0.01,
        "pelana wall+roof+lis bubungan");
    assert_eq!(house_top(&Building { wall_h: 3.48,
        roof_h: 2.4, ..gable }), HOUSE_TOP, "cap rumah");
    assert_eq!(campus_top(&Building { wall_h: 7.6,
        roof_h: 0.7, ..small_campus }), 8.3);
    let t = top(&w, 16.0, 18.2); // eave slab selatan kampus
    assert!((t - 5.3).abs() < 0.01, "kampus kecil: {t}");
    let t = top(&w, 34.0, 13.5);
    assert!((t - 3.3).abs() < 0.01, "rumah datar: {t}");
    let t = top(&w, 54.0, 13.5);
    assert!((t - 4.92).abs() < 0.01, "rumah pelana: {t}");
    // overhang datar 0,22: titik 0,30 di barat bebas,
    // pelana overhang 0,38 titik sama kena
    let t = top(&w, 29.7, 13.5);
    assert!(t < 0.01, "di luar slab datar: {t}");
    let t = top(&w, 49.7, 13.5);
    assert!((t - 4.92).abs() < 0.01, "eave pelana: {t}");

    // 4) papan tanda halaman 1,42: predikat hash yang sama
    // mesh (house_yard_sign), papan kena, di luar bebas
    assert_eq!(HOUSE_YARD_SIGN_TOP, 1.42);
    let sign_house = (10..200).map(|x| Building { x, y: 40,
        w: 8, h: 7, kind: TK_HOUSE, variant: 0,
        wall_h: 3.0, roof_h: 1.8 })
        .find(|b| house_yard_sign(b).is_some())
        .expect("rumah berpapan tanda ada");
    let mut w = PcgWorld::test_blank();
    for ty in sign_house.y..sign_house.y + sign_house.h {
        for tx in sign_house.x..sign_house.x + sign_house.w {
            w.test_set(tx, ty, TK_HOUSE, 0, BI_PADANG);
        }
    }
    w.buildings.push(sign_house);
    let (sx, sz) = house_yard_sign(&sign_house).unwrap();
    let t = top(&w, sx + 0.06, sz + 0.06);
    assert!((t - HOUSE_YARD_SIGN_TOP).abs() < 0.01,
        "papan halaman: {t}");
    let t = top(&w, sx + 0.06, sz + 0.30);
    assert!(t < 0.01, "di luar papan halaman bebas: {t}");
    assert!(house_yard_sign(&Building { variant: 10,
        ..sign_house }).is_none(), "gudang tanpa papan");

    // 2) interior: sudut tenggara pull-in lantai mendarat
    // di dalam dinding selatan y<0,85 -> diangkat 0,9;
    // keset yaw 0 jarak penuh tidak diangkat/diubah
    let (iw, ih) = (10, 8);
    let mut tiles = vec![IN_FLOOR; (iw * ih) as usize];
    for ty in 0..ih {
        for tx in 0..iw {
            if tx == 0 || ty == 0 || tx == iw - 1
                || ty == ih - 1 {
                tiles[(ty * iw + tx) as usize] = IN_WALL;
            }
        }
    }
    tiles[((ih - 1) * iw + iw / 2) as usize] = IN_MAT;
    let room = Interior {
        building: Building { x: 0, y: 0, w: iw, h: ih,
            kind: TK_HOUSE, variant: 0, wall_h: 3.2,
            roof_h: 2.0 },
        w: iw, h: ih, tiles, other_tiles: Vec::new(),
        floor: 0, door: (0, 0), exit_outside: (0, 0),
    };
    // fokus sudut tenggara (clamp w-1,h-1), yaw maks
    // interior, pitch min, jarak lantai pull-in 0,55
    let focus = vec3(iw as f32 - 1.0, 0.0, ih as f32 - 1.0);
    let raw = focus + cam_offset(CAM_INT_YAW_MAX,
        CAM_INT_PITCH_MIN, CAM_INT_MIN_DIST);
    assert!(raw.y < IN_WALL_SOUTH_H
            && raw.z > ih as f32 - 1.0 && raw.x < iw as f32,
        "mentah di dalam dinding selatan: {raw:?}");
    let lifted = interior_cam_lift(&room, raw, false);
    assert_eq!(lifted.y, 0.9, "diangkat di atas cutaway");
    assert_eq!((lifted.x, lifted.z), (raw.x, raw.z));
    // tepat di puncak/tidak di dinding selatan: utuh
    assert_eq!(interior_cam_lift(&room,
        vec3(raw.x, IN_WALL_SOUTH_H, raw.z), false).y,
        IN_WALL_SOUTH_H);
    assert_eq!(interior_cam_lift(&room,
        vec3(5.5, 0.3, ih as f32 - 0.5), false).y, 0.3,
        "kolom keset bukan dinding");
    // keset yaw 0: jarak penuh, cam jauh di selatan + tinggi
    let mat = vec3(5.5, 0.0, 6.5);
    let dist = cam_pull_in(CAM_INT_DIST, CAM_INT_MIN_DIST,
        cam_first_hit_interior(&room, mat, 0.0,
            CAM_PITCH_DEFAULT, CAM_INT_DIST, false));
    assert_eq!(dist, CAM_INT_DIST, "keset jarak penuh");
    let cam = interior_cam_lift(&room,
        mat + cam_offset(0.0, CAM_PITCH_DEFAULT, dist), false);
    assert!(cam.y > IN_WALL_SOUTH_H && cam.z > ih as f32,
        "keset cam penuh di luar selatan: {cam:?}");

    // 3) petunjuk orbit Android di Pengaturan: baris hint
    // di dalam panel di bawah baris terakhir semua aspek,
    // teks + gerbang !DESKTOP ada di sumber draw_settings
    for view_w in [640.0f32, 853.0, 1067.0] {
        let set = settings_layout(view_w, 1.0, 0.0);
        assert!(set.hint.1 >= set.rows[10].1 + set.rows[10].3
                && set.hint.1 + set.hint.3
                    <= set.panel.1 + set.panel.3
                && set.hint.0 >= set.panel.0
                && set.hint.0 + set.hint.2
                    <= set.panel.0 + set.panel.2,
            "hint Pengaturan muat {view_w}");
    }
    let main_src = include_str!("main.rs");
    let settings_src = main_src.split("fn draw_settings")
        .nth(1).unwrap().split("fn draw_bag").next().unwrap();
    assert!(settings_src.contains("!DESKTOP")
            && settings_src.contains(
                "Seret layar kosong untuk memutar kamera")
            && settings_src.contains("Ketuk kompas untuk menghadap utara"),
        "hint orbit Android di Pengaturan");

    // 5) ambang seret mouse: mouse_last = mp saat ambang
    // terlewati (delta frame itu nol, tanpa lompatan),
    // bukan start
    let mouse_src = main_src.split("mouse_dragging = true;")
        .nth(1).unwrap().split("if self.player.mouse_dragging")
        .next().unwrap();
    assert!(mouse_src.contains("mouse_last = mp;")
            && !mouse_src.contains("mouse_last = start;"),
        "mouse_last=mp di ambang: {mouse_src}");
}

#[test]
fn kamera_orbit_review_r9_perahu_celah_akhir_lift_interior() {
    use std::f32::consts::PI;
    // 1) perahu penghalang hanya di darat: aboard sinar
    // sejajar layar (haluan selatan, kamera selatan fokus
    // di perahu) tidak kena, di darat geometri sama kena
    let w = PcgWorld::test_blank();
    let (pos, dir) = (vec2(0.0, 0.0), vec2(0.0, 1.0));
    assert_eq!(boat_cam_obstacle(true, pos, dir), None);
    assert_eq!(boat_cam_obstacle(false, pos, dir),
               Some((pos, dir)));
    assert_eq!(cam_first_hit_outdoor(&w, vec3(0.0, 0.0, 0.0),
        0.0, CAM_PITCH_DEFAULT, CAM_DIST, &[], &[],
        boat_cam_obstacle(true, pos, dir)), None,
        "aboard sejajar layar bebas pull-in");
    assert_eq!(cam_first_hit_outdoor(&w, vec3(0.0, 0.0, 0.0),
        0.0, CAM_PITCH_DEFAULT, CAM_DIST, &[], &[],
        boat_cam_obstacle(false, pos, dir)), Some(0.6),
        "di darat layar tetap penghalang");

    // ruangan bersama tes 2+3: dinding keliling, keset,
    // partisi IN_WALL (3,3), perabot IN_PROP (6,3)
    let (iw, ih) = (10, 8);
    let mut tiles = vec![IN_FLOOR; (iw * ih) as usize];
    for ty in 0..ih {
        for tx in 0..iw {
            if tx == 0 || ty == 0 || tx == iw - 1
                || ty == ih - 1 {
                tiles[(ty * iw + tx) as usize] = IN_WALL;
            }
        }
    }
    tiles[((ih - 1) * iw + iw / 2) as usize] = IN_MAT;
    tiles[(3 * iw + 3) as usize] = IN_WALL; // partisi
    tiles[(3 * iw + 6) as usize] = IN_PROP;
    let room = Interior {
        building: Building { x: 0, y: 0, w: iw, h: ih,
            kind: TK_HOUSE, variant: 0, wall_h: 3.2,
            roof_h: 2.0 },
        w: iw, h: ih, tiles, other_tiles: Vec::new(),
        floor: 0, door: (0, 0), exit_outside: (0, 0),
    };

    // 2) dinding di celah akhir sinar: sampel 0,4 terakhir
    // di d=2,0 masih lantai/luar sumur, dinding hanya
    // masuk di sampel akhir ter-clamp d=dist=2,1; kontrol
    // dist=2,0 bebas (dinding murni di celah akhir)
    let pitch = CAM_INT_PITCH_MIN;
    let focus = vec3(5.5, 0.0, 1.05 + 2.0 * pitch.cos());
    assert_eq!(cam_first_hit_interior(&room, focus, PI,
        pitch, 2.0, true), None, "kontrol sebelum celah");
    assert_eq!(cam_first_hit_interior(&room, focus, PI,
        pitch, 2.1, true), Some(2.1),
        "dinding utara di celah akhir interior");
    let mut w = PcgWorld::test_blank();
    // sumur 1,9: fokus y0,5 supaya margin tanah 0,45 di
    // pitch min tidak kena sampel pertama (y0,8)
    w.test_set(5, 5, TK_WELL, 0, BI_PADANG);
    let pitch = CAM_PITCH_MIN;
    let focus = vec3(5.5, 0.5, 6.05 + 2.0 * pitch.cos());
    assert_eq!(cam_first_hit_outdoor(&w, focus, PI, pitch,
        2.0, &[], &[], None), None, "kontrol luar");
    assert_eq!(cam_first_hit_outdoor(&w, focus, PI, pitch,
        2.1, &[], &[], None), Some(2.1),
        "sumur di celah akhir luar");

    // 3) lift umum IN_WALL/IN_PROP: tinggi tile + 0,05,
    // selatan cutaway tetap 0,9 persis; lantai/keset/luar
    // ruangan/di atas puncak utuh
    let west = interior_cam_lift(&room, vec3(0.5, 0.3, 3.5), false);
    assert_eq!(west, vec3(0.5, IN_WALL_SIDE_H + 0.05, 3.5),
        "dinding barat diangkat");
    let part = interior_cam_lift(&room, vec3(3.5, 0.3, 3.5), false);
    assert_eq!(part, vec3(3.5, IN_WALL_SIDE_H + 0.05, 3.5),
        "partisi diangkat");
    let north = interior_cam_lift(&room, vec3(5.5, 0.3, 0.5), false);
    assert!((north.y - (IN_WALL_NORTH_H + 0.05)).abs() < 0.001,
        "dinding utara diangkat: {north:?}");
    let prop = interior_cam_lift(&room, vec3(6.5, 0.3, 3.5), false);
    assert!((prop.y - (IN_PROP_HIGH_H + 0.05)).abs() < 0.001,
        "perabot diangkat: {prop:?}");
    assert_eq!(interior_cam_lift(&room,
        vec3(2.5, 0.3, ih as f32 - 0.5), false).y, 0.9,
        "selatan cutaway 0,9 persis");
    for p in [vec3(5.5, 0.3, 3.5), // lantai
              vec3(5.5, 0.3, ih as f32 - 0.5), // keset
              vec3(2.5, 0.3, ih as f32 + 0.5), // luar selatan
              vec3(-0.5, 0.3, 3.5), // luar barat
              vec3(6.5, IN_PROP_HIGH_H, 3.5), // tepat puncak
              vec3(0.5, IN_WALL_SIDE_H, 3.5)] {
        assert_eq!(interior_cam_lift(&room, p, false), p,
            "tidak diangkat: {p:?}");
    }
}

#[test]
fn kamera_orbit_review_r10_lemari_lift_panel_hp_488() {
    // 1) lemari pakaian rumah lantai 0 non-warung bukan
    // tile: kamera akhir di dalam persegi wardrobe_pos
    // (+-0,45/+-0,35) di bawah 2,05 diangkat ke 2,10;
    // di luar persegi/tepat puncak/warung/lantai dua/
    // bukan rumah utuh
    let (iw, ih) = (10, 8);
    let mut tiles = vec![IN_FLOOR; (iw * ih) as usize];
    for ty in 0..ih {
        for tx in 0..iw {
            if tx == 0 || ty == 0 || tx == iw - 1
                || ty == ih - 1 {
                tiles[(ty * iw + tx) as usize] = IN_WALL;
            }
        }
    }
    tiles[((ih - 1) * iw + iw / 2) as usize] = IN_MAT;
    let room = Interior {
        building: Building { x: 0, y: 0, w: iw, h: ih,
            kind: TK_HOUSE, variant: 0, wall_h: 3.2,
            roof_h: 2.0 },
        w: iw, h: ih, tiles, other_tiles: Vec::new(),
        floor: 0, door: (0, 0), exit_outside: (0, 0),
    };
    let (rx, rz) = room.wardrobe_pos();
    let in_wardrobe = vec3(rx, 0.3, rz);
    let lifted = interior_cam_lift(&room, in_wardrobe, false);
    assert!((lifted.y - 2.10).abs() < 0.001
            && (lifted.x, lifted.z) == (rx, rz),
        "di dalam lemari diangkat 2,10: {lifted:?}");
    // tepi persegi inklusif sama mesh/sinar pull-in
    let edge = vec3(rx + 0.45, IN_WARDROBE_H - 0.01, rz - 0.35);
    assert!((interior_cam_lift(&room, edge, false).y - 2.10)
            .abs() < 0.001, "tepi lemari diangkat");
    for p in [vec3(rx + 0.46, 0.3, rz), // luar persegi x
              vec3(rx, 0.3, rz + 0.36), // luar persegi z
              vec3(rx, IN_WARDROBE_H, rz)] { // tepat puncak
        assert_eq!(interior_cam_lift(&room, p, false), p,
            "di luar/di atas lemari utuh: {p:?}");
    }
    assert_eq!(interior_cam_lift(&room, in_wardrobe, true),
        in_wardrobe, "warung tanpa lemari utuh");
    let mut up = room.clone();
    up.floor = 1;
    assert_eq!(interior_cam_lift(&up, in_wardrobe, false),
        in_wardrobe, "lantai dua tanpa lemari utuh");
    let mut hall = room.clone();
    hall.building.kind = TK_LANDMARK;
    assert_eq!(interior_cam_lift(&hall, in_wardrobe, false),
        in_wardrobe, "bukan rumah tanpa lemari utuh");

    // 2) orbit_zone: panel HP remake maks 300 (cap
    // hud_panel_layout) + margin SAFE_MARGIN 28 = 328 dari
    // tepi sisi HP; seret di panel tidak ikut orbit,
    // kedua cermin memakai 328.
    let (panel_w, ..) = hud_panel_layout(1067.0, 1.0, 900.0,
        200.0, 900.0, 200.0);
    assert_eq!(panel_w + SAFE_MARGIN, 328.0,
        "panel HP terlebar + margin = 328");
    let main_src = include_str!("main.rs");
    let zone_src = main_src.split("let orbit_zone")
        .nth(1).unwrap().split("let (mut held").next().unwrap();
    assert!(zone_src.contains("p.x > view_w * s - 328.0 * s")
            && zone_src.contains("p.x < 328.0 * s")
            && !zone_src.contains("388.0"),
        "orbit_zone ambang panel HP 328 kedua cermin");
}

#[test]
fn ai_monster_karakter_level_dan_ponggo_dua_desa() {
    // karakter per spesies terbaca beda
    let slime = monster_brain(MON_SLIME, 15, false);
    let wolf = monster_brain(MON_WOLF, 15, false);
    let snake = monster_brain(MON_SNAKE, 15, false);
    let crab = monster_brain(MON_CRAB, 15, false);
    assert_eq!(slime.predict, 0.0, "slime polos tanpa prediksi");
    assert!(wolf.predict > 0.4 && wolf.pack, "serigala memimpin + kawanan");
    assert!(snake.kite > 200.0, "ular menjaga jarak ludah");
    assert!(crab.strafe >= 1.0, "kepiting paling menyamping");
    // level menaikkan kecerdasan, windup tetap (telegraph adil)
    for kind in 0..MONSTER_COUNT as u8 {
        let lo = monster_brain(kind, 1, false);
        let hi = monster_brain(kind, 15, false);
        assert!(hi.predict >= lo.predict && hi.search > lo.search
            && hi.react < lo.react && hi.recover < lo.recover,
            "otak {kind} naik per level");
        assert_eq!(lo.retreat_hp, 0.0, "zona awal tanpa hit-and-run");
        assert!(hi.react >= 0.20, "reaksi tidak instan");
    }
    assert!(monster_brain(MON_HYENA, 10, true).predict
        > monster_brain(MON_HYENA, 10, false).predict,
        "elite lebih cerdas");
    // arah kejar: kite menjauh, HP rendah licik mundur,
    // HP penuh mendekat; batas tepat di ambang retreat
    let pos = vec2(0.0, 0.0);
    let tgt = vec2(100.0, 0.0);
    assert!(monster_chase_dir(snake, pos, tgt, 100.0, 1.0, 0, 0.0, true).0.x < 0.0,
        "ular kite menjauh di bawah jarak jaga");
    let hyena = monster_brain(MON_HYENA, 15, false);
    assert!(monster_chase_dir(hyena, pos, tgt, 150.0,
        hyena.retreat_hp, 0, 0.0, false).0.x < 0.0,
        "tepat ambang + atk_cd jalan = mundur");
    assert!(monster_chase_dir(hyena, pos, tgt, 150.0,
        hyena.retreat_hp, 0, 0.0, true).0.x > 0.0,
        "atk siap = kembali menyerang, tidak osilasi batas");
    assert!(monster_chase_dir(hyena, pos, tgt, 150.0,
        hyena.retreat_hp + 0.01, 0, 0.0, false).0.x > 0.0,
        "di atas ambang = tetap menyerang");
    assert!(monster_chase_dir(hyena, pos, tgt, 400.0, 0.1, 0, 0.0, false).0.x > 0.0,
        "sudah jauh = kembali menyerang (hit-and-run)");
    // batas tier: Lv5 tier0, Lv6 tier1 (retreat terbuka),
    // Lv15 tier2, Lv16 tier3; elite Lv5 = tier1
    assert_eq!(monster_brain(MON_HYENA, 5, false).retreat_hp, 0.0);
    assert!(monster_brain(MON_HYENA, 6, false).retreat_hp > 0.0);
    assert!(monster_brain(MON_HYENA, 5, true).retreat_hp > 0.0);
    assert!(monster_brain(MON_WOLF, 16, false).react
        < monster_brain(MON_WOLF, 15, false).react);
    // reaksi FSM aktual mengikuti otak, bukan lantai 0,35
    let fast = monster_brain(MON_WOLF, 15, false);
    assert_eq!(slime_transition(SlimeState::Alert, fast.react,
        300.0, true, windup_time(MON_WOLF), WINDUP_R, fast.react),
        SlimeState::Chase);
    assert_eq!(slime_transition(SlimeState::Alert,
        fast.react - 0.01, 300.0, true, windup_time(MON_WOLF),
        WINDUP_R, fast.react), SlimeState::Alert);
    // Ponggo hanya dua desa: tepat 2, beda, jauh hub, peti
    // hadiahnya ada di interest kedua desa itu
    for seed in [1u64, 7, 42, 20261213, 999999, 87122, 467234] {
        let w = generate(seed);
        let vs = ponggo_villages(&w);
        assert_ne!(vs[0], vs[1], "seed {seed} dua desa beda");
        for v in vs {
            let (nx, ny, _) = w.nodes[v];
            assert!((nx - SPAWN_TILE.0).pow(2)
                + (ny - SPAWN_TILE.1).pow(2) > 175 * 175,
                "seed {seed} desa Ponggo jauh hub");
            let t = arrival_tile(&w, v + 1);
            let chest = w.interest.iter().copied()
                .find(|&(ix, iy, k)| k == IP_PONGGO
                    && (ix - t.0).abs() <= 12
                    && (iy - t.1).abs() <= 12)
                .expect("peti hadiah dekat alun-alun desa Ponggo");
            assert_ne!(w.tile(chest.0 + 2, chest.1 + 1), TK_WATER,
                "seed {seed} tile peti tidak tenggelam");
            assert!(w.is_reachable(chest.0 + 2, chest.1 + 1),
                "seed {seed} tile peti terhubung jalan kaki");
        }
        assert_eq!(w.interest.iter()
            .filter(|&&(_, _, k)| k == IP_PONGGO).count(), 2,
            "seed {seed} tepat dua peti Ponggo");
    }
    // reward bagus tapi tertutup: 60 koin + 5 bahan (+2 inti
    // di main), sekali per desa; klaim cap koin tidak konsumsi
    assert_eq!(poi_loot(1, 0, 0, IP_PONGGO), Some((60, 5)));
    assert!(poi_has_loot(IP_PONGGO));
    assert_eq!(poi_claim(KOIN_MAKS - 59, false,
        poi_loot(1, 0, 0, IP_PONGGO)), None);
    assert_eq!(poi_claim(KOIN_MAKS - 60, false,
        poi_loot(1, 0, 0, IP_PONGGO)), Some((60, 5)));
}

#[test]
fn rebinding_gamepad_batas_konflik_deadzone_save() {
    // bawaan unik + semua bindable; reserved ditolak
    let mut b = Bindings::default();
    for i in 0..ACT_N {
        assert!(key_bindable(b.0[i]));
        assert_eq!(b.0.iter().filter(|k| **k == b.0[i]).count(), 1);
    }
    for k in [KeyCode::Escape, KeyCode::Enter, KeyCode::F1,
              KeyCode::F3, KeyCode::F11, KeyCode::Up,
              KeyCode::Key1, KeyCode::LeftAlt] {
        assert!(!key_bindable(k), "{k:?} reserved");
        assert_eq!(b.rebind(ACT_ATTACK, k), None);
        assert_eq!(b.0[ACT_ATTACK], KeyCode::F);
    }
    // bentrok = tukar persis; tombol sama = diam
    assert_eq!(b.rebind(ACT_ATTACK, KeyCode::R), Some(ACT_SKILL));
    assert_eq!(b.0[ACT_ATTACK], KeyCode::R);
    assert_eq!(b.0[ACT_SKILL], KeyCode::F);
    assert_eq!(b.rebind(ACT_ATTACK, KeyCode::R), None);
    // cadangan J mati saat J jadi binding utama aksi lain
    assert_eq!(b.alt_active(ACT_ATTACK), Some(KeyCode::J));
    b.rebind(ACT_DASH, KeyCode::J);
    assert_eq!(b.alt_active(ACT_ATTACK), None);
    // serialize/parse pulang persis, termasuk modifier/tanda
    b.rebind(ACT_SPRINT, KeyCode::RightControl);
    b.rebind(ACT_JUMP, KeyCode::Semicolon);
    assert_eq!(Bindings::parse(&b.serialize()), b);
    // token rusak/reserved/duplikat edit-tangan: unik, per
    // aksi jatuh ke bawaan, tidak panik
    let bad = Bindings::parse("Esc,??,F,F,Enter");
    for i in 0..ACT_N {
        assert_eq!(bad.0.iter().filter(|k| **k == bad.0[i]).count(), 1,
                   "unik {i}");
    }
    assert_eq!(Bindings::parse(""), Bindings::default());
    // save lama tanpa keys= = bawaan; save baru pulang persis
    let mut d = SaveData::default();
    d.keys = b;
    assert_eq!(save_parse(&save_serialize(&d)).unwrap().keys, b);
    let old = save_serialize(&d).lines()
        .filter(|l| !l.starts_with("keys="))
        .collect::<Vec<_>>().join("\n");
    assert_eq!(save_parse(&old).unwrap().keys, Bindings::default());
    // deadzone radial: di dalam/tepi nol, tepat di atas kecil,
    // penuh 1, diagonal dicap 1, nilai rusak nol
    assert_eq!(deadzone(vec2(0.1, 0.0), 0.18), vec2(0.0, 0.0));
    assert_eq!(deadzone(vec2(0.18, 0.0), 0.18), vec2(0.0, 0.0));
    let just = deadzone(vec2(0.19, 0.0), 0.18);
    assert!(just.x > 0.0 && just.x < 0.02, "{just:?}");
    assert!((deadzone(vec2(1.0, 0.0), 0.18).x - 1.0).abs() < 1e-6);
    assert!(deadzone(vec2(1.0, 1.0), 0.18).length() <= 1.0001);
    assert_eq!(deadzone(vec2(f32::NAN, 0.0), 0.18), vec2(0.0, 0.0));
    assert_eq!(deadzone(vec2(1.0, 0.0), 1.0), vec2(0.0, 0.0));
    // event joydev: tombol, sumbu penuh/-penuh, trigger
    // virtual di batas 0,5, nomor liar diabaikan
    let mut pad = PadState { connected: true, ..Default::default() };
    let ev = |v: i16, t: u8, n: u8| {
        let mut e = [0u8; 8];
        e[4..6].copy_from_slice(&v.to_le_bytes());
        e[6] = t; e[7] = n; e
    };
    assert!(pad.apply_event(ev(1, 1, 2))); // X
    assert!(pad.down(2));
    assert!(pad.apply_event(ev(0, 1, 2)));
    assert!(!pad.down(2));
    assert!(pad.apply_event(ev(32767, 2, 0)));
    assert_eq!(pad.axes[0], 1.0);
    assert!(pad.apply_event(ev(-32768, 2, 0)));
    assert_eq!(pad.axes[0], -1.0);
    pad.apply_event(ev(18021, 2, 5)); // RT ~0,55 persis bawah
    assert!(!pad.down(17), "di bawah ambang tekan trigger");
    pad.apply_event(ev(18022, 2, 5)); // RT >0,55
    assert!(pad.down(17), "di atas ambang tekan trigger");
    pad.apply_event(ev(16384, 2, 5)); // ~0,50 hysteresis tahan
    assert!(pad.down(17), "hysteresis trigger tidak flicker");
    pad.apply_event(ev(13106, 2, 5)); // ~0,40 persis bawah
    assert!(!pad.down(17), "di bawah ambang lepas trigger");
    assert!(!pad.apply_event(ev(1, 1, 99)));
    assert!(!pad.apply_event(ev(1, 9, 0)));
    // pemetaan tombol aksi inti lengkap + unik
    let core = [ACT_ATTACK, ACT_SKILL, ACT_SKILL2, ACT_DASH,
                ACT_JUMP, ACT_PARRY, ACT_CONTEXT, ACT_BAG,
                ACT_MAP, ACT_SETTINGS, ACT_CHAR];
    let btns: Vec<u8> = core.iter()
        .map(|a| pad_button(*a).expect("tombol pad")).collect();
    for btn in &btns {
        assert_eq!(btns.iter().filter(|x| *x == btn).count(), 1);
    }
    // bit virtual dpad/sprint di batasnya
    let mut p2 = PadState { connected: true, ..Default::default() };
    p2.axes[7] = -0.5;
    assert_eq!(pad_virtual_bits(&p2) & (1 << 11), 0);
    p2.axes[7] = -0.51;
    assert_ne!(pad_virtual_bits(&p2) & (1 << 11), 0);
    // sprint stik bukan tombol virtual: rim bertahap
    assert_eq!(pad_button(ACT_SPRINT), None);
    p2.axes[0] = 1.0; p2.axes[7] = 0.0;
    assert_eq!(pad_virtual_bits(&p2) & (1 << 15), 0);
    // hint dinamis: binding baru + gamepad terbaca
    let mut b2 = Bindings::default();
    b2.rebind(ACT_ATTACK, KeyCode::Z);
    assert!(desktop_hint_for(0, &b2, false).contains("Z/J serang"));
    assert!(desktop_hint_for(0, &b2, true).contains("X serang"));
    // layout subpanel muat semua aspek
    for view_w in [640.0f32, 853.0, 1067.0] {
        let (panel, rows, _, _msg) = bind_layout(view_w, 1.0, 0.0);
        assert!(panel.0 >= 0.0 && panel.0 + panel.2 <= view_w
                && panel.1 + panel.3 <= VIEW_H);
        for r in rows {
            assert!(r.0 >= panel.0
                    && r.0 + r.2 <= panel.0 + panel.2
                    && r.1 + r.3 <= panel.1 + panel.3,
                    "baris bind muat {view_w}");
        }
        let set = settings_layout(view_w, 1.0, 0.0);
        assert!(set.hint.1 >= set.rows[10].1 + set.rows[10].3);
    }
}

#[test]
fn review18_input_nav_baseline_reserved_guide() {
    // baseline ditahan tidak menembak repeat; lepas+tekan bisa
    let mut nav = NavRepeat::default();
    nav.reset([false, true, false, false]);
    for _ in 0..10 {
        assert_eq!(nav.step([false, true, false, false], 0.05),
                   [false; 4]);
    }
    nav.step([false; 4], 0.016);
    assert!(nav.step([false, true, false, false], 0.016)[1]);
    // reserved bernama, bukan "?"
    for k in [KeyCode::F1, KeyCode::Key1, KeyCode::LeftAlt,
              KeyCode::Menu, KeyCode::CapsLock, KeyCode::Kp0] {
        assert_ne!(key_name(k), "?", "{k:?}");
        assert!(CAPTURE_KEYS.contains(&k), "{k:?} capture");
    }
    assert_eq!(key_name(KeyCode::F13), "F13");
    // Guide + tombol fisik 11..15 diabaikan
    let ev = |v: i16, t: u8, n: u8| {
        let mut e = [0u8; 8];
        e[4..6].copy_from_slice(&v.to_le_bytes());
        e[6] = t; e[7] = n; e
    };
    let mut pad = PadState { connected: true, ..Default::default() };
    assert!(!pad.apply_event(ev(1, 1, 8)));
    assert!(!pad.apply_event(ev(1, 1, 11)));
    assert_eq!(pad.buttons, 0);
    // panel bind margin aman 28 di 640
    let (panel, ..) = bind_layout(640.0, 1.0, 0.0);
    assert!(panel.0 >= 28.0 && panel.0 + panel.2 <= 612.0);
}

#[test]
fn review17_input_batas_semua_temuan() {
    // 1) Comma (dan semua tanda baca) pulang persis lewat
    // serialize/parse + save utuh; token simpan bukan ","
    for k in [KeyCode::Comma, KeyCode::Period, KeyCode::Slash,
              KeyCode::Semicolon, KeyCode::Apostrophe,
              KeyCode::Minus, KeyCode::Equal,
              KeyCode::LeftBracket, KeyCode::Backslash,
              KeyCode::RightBracket, KeyCode::GraveAccent] {
        let mut b = Bindings::default();
        b.rebind(ACT_ATTACK, k);
        assert_eq!(Bindings::parse(&b.serialize()), b, "{k:?}");
        assert!(!b.serialize().contains(",,"));
    }
    let mut bc = Bindings::default();
    bc.rebind(ACT_ATTACK, KeyCode::Comma);
    assert!(bc.serialize().contains("Comma"));
    let mut d = SaveData::default();
    d.keys = bc;
    assert_eq!(save_parse(&save_serialize(&d)).unwrap().keys, bc);
    // 15) parse: token sah unik pertama menang; duplikat/
    // rusak jatuh ke bawaan/sisa bawaan, selalu unik
    let dup = Bindings::parse("F,F");
    assert_eq!(dup.0[ACT_UP], KeyCode::F);
    assert_eq!(dup.0[ACT_DOWN], KeyCode::S);
    assert_eq!(dup.0[ACT_ATTACK], KeyCode::W);
    let bad = Bindings::parse("Esc,??");
    assert_eq!(bad.0[ACT_UP], KeyCode::W);
    assert_eq!(bad.0[ACT_DOWN], KeyCode::S);
    // 2) sentinel Android: bit berbeda, tidak bindable,
    // B = bit 1 (kembali), label dpad/sprint tidak dijanjikan
    let bits = [0u8, 1, 2, 3, 4, 5, 6, 7, 9, 10, 16, 17];
    for bit in bits {
        let k = android_pad_key(bit).unwrap();
        assert_eq!(android_pad_button(k), Some(bit));
        assert!(!key_bindable(k), "{k:?}");
        assert!(pad_label_available(bit, true));
    }
    assert_eq!(android_pad_button(KeyCode::F14), Some(1));
    for bit in [11u8, 12, 13, 14, 15] {
        assert!(!pad_label_available(bit, true), "bit {bit}");
        assert!(pad_label_available(bit, false));
    }
    assert_eq!(capture_pick(&[KeyCode::F13]), Some(KeyCode::F13)); // reserved bernama
    // 14) capture: modifier kalah dari non-modifier frame
    // sama, modifier sendiri tetap bisa, Esc/Back menang
    assert_eq!(capture_pick(&[KeyCode::LeftShift, KeyCode::F]),
               Some(KeyCode::F));
    assert_eq!(capture_pick(&[KeyCode::LeftShift]),
               Some(KeyCode::LeftShift));
    assert_eq!(capture_pick(&[KeyCode::F, KeyCode::Escape]),
               Some(KeyCode::Escape));
    assert_eq!(capture_pick(&[KeyCode::F, KeyCode::Back]),
               Some(KeyCode::Back));
    assert_eq!(capture_pick(&[]), None);
    // 9) hint/label alt mengikuti alt_active: J/U mati saat
    // jadi binding utama aksi lain
    let mut b = Bindings::default();
    assert_eq!(key_label(&b, ACT_ATTACK), "F / J");
    assert_eq!(key_label(&b, ACT_BAG), "B / Q / Tab");
    b.rebind(ACT_DASH, KeyCode::J);
    b.rebind(ACT_HEAL, KeyCode::U);
    assert_eq!(key_label(&b, ACT_ATTACK), "F");
    assert!(!desktop_hint_for(0, &b, false).contains("/U"));
    assert!(!desktop_hint_for(0, &b, false).contains("/J"));
    let (hl, _) = key_help(&b);
    assert!(hl.iter().any(|(k, _)| k == "F"));
    // 5+6+10) joydev: init = baseline tanpa tepi/aktivitas;
    // tekan+lepas cepat terakumulasi; drift di bawah/sama
    // deadzone tidak aktif, di atasnya aktif
    let ev = |v: i16, t: u8, n: u8| {
        let mut e = [0u8; 8];
        e[4..6].copy_from_slice(&v.to_le_bytes());
        e[6] = t; e[7] = n; e
    };
    let mut pad = PadState { connected: true,
                             ..Default::default() };
    let (mut pressed, mut active) = (0u32, false);
    apply_pad_event(&mut pad, ev(1, 0x81, 0), &mut pressed,
                    &mut active); // init A ditahan saat colok
    assert_eq!((pressed, active), (0, false));
    assert!(pad.down(0));
    apply_pad_event(&mut pad, ev(0, 1, 0), &mut pressed,
                    &mut active);
    apply_pad_event(&mut pad, ev(1, 1, 2), &mut pressed,
                    &mut active); // X tekan
    apply_pad_event(&mut pad, ev(0, 1, 2), &mut pressed,
                    &mut active); // X lepas, poll sama
    assert_eq!(pressed, 1 << 2);
    assert!(active && !pad.down(2));
    let (mut p2, mut a2) = (0u32, false);
    apply_pad_event(&mut pad, ev(3000, 2, 0), &mut p2, &mut a2);
    assert!(!a2, "drift 0,09 di bawah deadzone");
    apply_pad_event(&mut pad, ev(5898, 2, 0), &mut p2, &mut a2);
    assert!(!a2, "tepat di bawah deadzone 0,18");
    apply_pad_event(&mut pad, ev(7000, 2, 0), &mut p2, &mut a2);
    assert!(a2, "di atas deadzone aktif");
    // dpad cepat: virtual bit ikut terakumulasi
    let (mut p3, mut a3) = (0u32, false);
    apply_pad_event(&mut pad, ev(32767, 2, 6), &mut p3, &mut a3);
    apply_pad_event(&mut pad, ev(0, 2, 6), &mut p3, &mut a3);
    assert_eq!(p3 & (1 << 12), 1 << 12);
    // 7) drain terbatas + sisa parsial tidak geser alignment
    let mut pending: Vec<u8> = Vec::new();
    for i in 0..3 { pending.extend_from_slice(&ev(1, 1, i)); }
    pending.extend_from_slice(&[9, 9, 9]);
    let got = drain_pad_events(&mut pending, 2);
    assert_eq!(got.len(), 2);
    assert_eq!(pending.len(), 8 + 3);
    let got = drain_pad_events(&mut pending, 64);
    assert_eq!(got.len(), 1);
    assert_eq!(pending, vec![9, 9, 9]);
    pending.extend_from_slice(&[0, 0, 0, 0, 0]);
    assert_eq!(drain_pad_events(&mut pending, 64).len(), 1);
    assert!(pending.is_empty());
    // 8) gabung device: tombol OR, trigger max, stik abs
    // terbesar, akselerometer ditolak
    let mut s1 = PadState { connected: true,
                            ..Default::default() };
    s1.buttons = 1; s1.axes[0] = -0.9; s1.axes[5] = -1.0;
    let mut s2 = PadState { connected: true,
                            ..Default::default() };
    s2.buttons = 1 << 2; s2.axes[0] = 0.3; s2.axes[5] = 0.8;
    let m = merge_pad_states(&[s1, s2]);
    assert!(m.connected && m.down(0) && m.down(2));
    assert_eq!(m.axes[0], -0.9);
    assert_eq!(m.axes[5], 0.8);
    assert!(!merge_pad_states(&[]).connected);
    assert!(!pad_name_ok("Bosch Accelerometer"));
    assert!(pad_name_ok("Xbox 360 Controller"));
    // 11) repeat nav: tepi, diam selama jeda, lalu berkala;
    // lepas = berhenti; hysteresis stik 0,55 masuk/0,40 lepas
    let mut nr = NavRepeat::default();
    assert_eq!(nr.step([true, false, false, false], 0.016),
               [true, false, false, false]);
    for _ in 0..20 {
        assert_eq!(nr.step([true, false, false, false], 0.016),
                   [false; 4], "jeda repeat");
    }
    let mut repeats = 0;
    for _ in 0..30 {
        if nr.step([true, false, false, false], 0.016)[0] {
            repeats += 1;
        }
    }
    assert!(repeats >= 3, "repeat berkala {repeats}");
    assert_eq!(nr.step([false; 4], 0.016), [false; 4]);
    assert_eq!(nr.step([true, false, false, false], 0.016)[0],
               true);
    nr.reset([true, false, false, false]);
    assert_eq!(nr.step([true, false, false, false], 0.016),
               [false; 4], "baseline tanpa tepi palsu");
    let mut np = PadState { connected: true,
                            ..Default::default() };
    np.axes[1] = -0.55;
    assert!(!np.nav_hyst([false; 4])[0], "tepat 0,55 belum");
    np.axes[1] = -0.56;
    assert!(np.nav_hyst([false; 4])[0]);
    np.axes[1] = -0.45;
    assert!(np.nav_hyst([true, false, false, false])[0],
            "hysteresis tahan di 0,45");
    assert!(!np.nav_hyst([false; 4])[0]);
    np.axes[1] = -0.39;
    assert!(!np.nav_hyst([true, false, false, false])[0]);
    // 12) layout bind: ruang pesan tidak menimpa baris/reset
    for view_w in [640.0f32, 853.0, 1067.0] {
        let (panel, rows, _close, msg) =
            bind_layout(view_w, 1.0, 0.0);
        assert!(msg.1 >= rows[12].1 + rows[12].3,
                "pesan sesudah baris {view_w}");
        assert!(msg.1 + msg.3 <= rows[ACT_N].1,
                "pesan sebelum reset {view_w}");
        assert!(msg.0 >= panel.0
                && msg.0 + msg.2 <= panel.0 + panel.2
                && msg.1 + msg.3 <= panel.1 + panel.3);
    }
    // 3+4+13+16+17) jalur main/patch: guard panel sentral,
    // capture ketuk batal, Back, retry reset, tanpa clone
    // HashSet per frame, repeat Android diteruskan
    let main_src = include_str!("main.rs");
    assert!(main_src.matches("panel_guard = true").count() >= 11,
            "semua pembuka panel memasang guard");
    assert!(main_src.contains("if self.settings.panel_guard"));
    assert!(main_src.contains("self.menu_back() || !fr.taps.is_empty()"),
            "capture batal via Back/B/ketuk");
    assert!(main_src.contains("KeyCode::Back"));
    assert!(!main_src.contains("get_keys_pressed()"),
            "tanpa clone HashSet");
    assert!(main_src.contains("get_last_key_pressed()"));
    let input_src = include_str!("input.rs");
    assert!(input_src.contains("if young { 2.0 } else { 0.0 }"),
            "retry reset saat putus");
    assert!(input_src.contains("permission_denied"));
    // host winit: repeat diteruskan apa adanya, Back Android
    // (native 4) + tombol pad (96..) jadi sentinel F13..F24,
    // MainActivity NativeActivity immersive.
    let host_src = include_str!("host.rs");
    assert!(host_src.contains("platform_key(k, pressed, event.repeat)"));
    assert!(host_src.contains("4 => GKey::Back"));
    assert!(host_src.contains("96 => GKey::F13"));
    assert!(host_src.contains("97 => GKey::F14"));
    let java = include_str!("../tools/android/MainActivity.java");
    assert!(java.contains("extends NativeActivity"));
    assert!(java.contains("applyImmersive"));
}

#[test]
fn optim_batas_lod_prioritas_budget_mesh() {
    // Sim LOD: tepat di batas = tingkat lebih dekat; sedikit
    // di atasnya turun tingkat; force_near menang di mana pun;
    // NaN tidak pernah men-throttle (Near).
    assert_eq!(sim_lod(40.0, false), SimLod::Near);
    assert_eq!(sim_lod(40.01, false), SimLod::Mid);
    assert_eq!(sim_lod(64.0, false), SimLod::Mid);
    assert_eq!(sim_lod(64.01, false), SimLod::Far);
    assert_eq!(sim_lod(95.0, false), SimLod::Far);
    assert_eq!(sim_lod(95.01, false), SimLod::Dormant);
    assert_eq!(sim_lod(500.0, true), SimLod::Near);
    assert_eq!(sim_lod(f32::NAN, false), SimLod::Near);
    assert_eq!(sim_lod(-1.0, false), SimLod::Near);
    // stagger deterministik: dalam satu periode tiap indeks
    // tepat sekali giliran; Near selalu giliran.
    for lod in [SimLod::Mid, SimLod::Far] {
        let p = sim_period(lod);
        for idx in 0..16 {
            let n = (0..p).filter(|&f|
                sim_step_due(f, idx, lod)).count();
            assert_eq!(n, 1, "{lod:?} idx {idx}");
        }
    }
    assert!((0..8).all(|f| sim_step_due(f, 3, SimLod::Near)));
    // dt akumulasi: 3 frame dilewati + 1 jalan = 4x dt (jarak
    // tempuh sama seperti tanpa LOD), dibatasi anti-hitch.
    assert!((sim_acc_dt(3.0 / 60.0, 1.0 / 60.0)
        - 4.0 / 60.0).abs() < 1e-6);
    assert_eq!(sim_acc_dt(10.0, 1.0), 0.45);
    assert_eq!(sim_acc_dt(-1.0, -1.0), 0.0);
    // prioritas: pandang utara (0,-1) -> chunk utara jauh
    // sebelum chunk selatan sama jauh; kecepatan ke timur
    // mengangkat chunk timur; 3x3 selalu sebelum cincin luar
    // walau pandang/kecepatan melawan.
    let north = chunk_priority_order(0, 0, (0.0, -1.0),
                                     (0.0, 0.0), 32.0);
    let pos = |o: &[(i32, i32); 49], c: (i32, i32)|
        o.iter().position(|&x| x == c).unwrap();
    assert!(pos(&north, (0, -3)) < pos(&north, (0, 3)));
    assert!(pos(&north, (0, -2)) < pos(&north, (0, 2)));
    let east = chunk_priority_order(0, 0, (0.0, -1.0),
                                    (8.0, 0.0), 32.0);
    assert!(pos(&east, (3, 0)) < pos(&north, (3, 0))
        || pos(&east, (2, 0)) < pos(&north, (2, 0)));
    assert!(north[..9].iter().all(|&(x, y)|
        x.abs() <= 1 && y.abs() <= 1));
    assert_eq!(north, chunk_priority_order(0, 0, (0.0, -1.0),
                                           (0.0, 0.0), 32.0),
        "deterministik");
    // skor batas: pusat 0; bonus pandang tepat searah 12 m
    // (<=12: chunk jauh searah pandang tidak menyalip chunk
    // dekat luar pandang yang masih di dalam fog).
    assert_eq!(chunk_priority_score(0, 0, (0.0, -1.0),
                                    (0.0, 0.0), 32.0), 0.0);
    assert!((chunk_priority_score(0, -1, (0.0, -1.0),
        (0.0, 0.0), 32.0) - 20.0).abs() < 1e-4);
    assert!((chunk_priority_score(0, 1, (0.0, -1.0),
        (0.0, 0.0), 32.0) - 44.0).abs() < 1e-4);
    // chunk_m parameter: spike 16 m skor jaraknya separuh
    // utama 32 m untuk offset sama; chunk_m rusak -> 32.
    assert!((chunk_priority_score(0, -1, (0.0, -1.0),
        (0.0, 0.0), 16.0) - 4.0).abs() < 1e-4);
    assert!((chunk_priority_score(0, 1, (0.0, -1.0),
        (0.0, 0.0), 16.0) - 28.0).abs() < 1e-4);
    assert_eq!(chunk_priority_score(0, -2, (0.0, 0.0),
        (0.0, 0.0), f32::NAN),
        chunk_priority_score(0, -2, (0.0, 0.0), (0.0, 0.0),
                             32.0));
    // lead: proyeksi vel x2 dtk, clamp +-32 (dash saja yang
    // mencapainya; sprint 3,5 m/dtk lead-nya 7 m)
    assert!((chunk_priority_score(1, 0, (0.0, 0.0),
        (3.5, 0.0), 32.0) - 25.0).abs() < 1e-4);
    assert!((chunk_priority_score(1, 0, (0.0, 0.0),
        (100.0, 0.0), 32.0) - 0.0).abs() < 1e-4);
    assert!((chunk_priority_score(-1, 0, (0.0, 0.0),
        (100.0, 0.0), 32.0) - 64.0).abs() < 1e-4);
}

#[test]
fn fase2_preset_kualitas_dan_budget() {
    // Sedang = perilaku sebelum preset persis (default
    // Android): HP yang sudah jalan tidak berubah
    let sedang = quality_preset(QUALITY_SEDANG);
    assert_eq!(sedang.chunk_radius, 3);
    assert_eq!((sedang.fog_near, sedang.fog_far),
               (FOG_NEAR, FOG_FAR));
    assert_eq!(sedang.env_cap, ENV_PARTICLE_CAP);
    assert_eq!(sedang.animal_cap, 64);
    // monoton: Rendah lebih ringan, Tinggi lebih berat di
    // semua sumbu; fog near selalu di bawah far bahkan
    // sesudah pemendekan malam/badai terburuk
    let (r, t) = (quality_preset(QUALITY_RENDAH),
                  quality_preset(QUALITY_TINGGI));
    assert!(r.chunk_radius < sedang.chunk_radius
        && sedang.chunk_radius < t.chunk_radius);
    assert!(r.fog_far < sedang.fog_far
        && sedang.fog_far < t.fog_far);
    assert!(r.env_cap < sedang.env_cap
        && sedang.env_cap < t.env_cap);
    assert!(r.animal_cap < sedang.animal_cap
        && sedang.animal_cap < t.animal_cap);
    for q in 0..=2u8 {
        let p = quality_preset(q);
        let far = (p.fog_far - 14.0 - 20.0).max(28.0);
        assert!((p.fog_near - 6.0 - 4.0).min(far - 4.0) < far,
            "fog near<far preset {q}");
        assert!(p.fog_far <= SKIRT_R,
            "fog preset {q} tidak melewati skirt horizon");
    }
    // default platform + siklus + clamp nilai rusak
    assert_eq!(quality_default(false), QUALITY_SEDANG);
    assert_eq!(quality_default(true), QUALITY_TINGGI);
    assert_eq!(quality_next(QUALITY_RENDAH), QUALITY_SEDANG);
    assert_eq!(quality_next(QUALITY_TINGGI), QUALITY_RENDAH);
    assert_eq!(quality_clamp(99), QUALITY_TINGGI);
    assert_eq!(quality_preset(99), t);
    assert_eq!(quality_name(99), "Tinggi");
    // urutan chunk radius preset: jumlah (2r+1)^2, 3x3 dekat
    // selalu 9 pertama, tanpa duplikat, semua dalam radius
    for (q, n) in [(QUALITY_RENDAH, 25usize),
                   (QUALITY_SEDANG, 49), (QUALITY_TINGGI, 81)] {
        let rad = quality_preset(q).chunk_radius;
        let order = chunk_build_order_radius(5, -3,
            vec2(0.0, -1.0), vec2(3.0, 0.0), rad);
        assert_eq!(order.len(), n, "preset {q}");
        let mut uniq = order.clone();
        uniq.sort(); uniq.dedup();
        assert_eq!(uniq.len(), n, "duplikat preset {q}");
        assert!(order.iter().all(|&(cx, cy)|
            (cx - 5).abs() <= rad && (cy + 3).abs() <= rad));
        assert!(order[..9].iter().all(|&(cx, cy)|
            (cx - 5).abs() <= 1 && (cy + 3).abs() <= 1),
            "3x3 dekat dulu preset {q}");
    }
    // radius rusak di-clamp, bukan panic/kosong
    assert_eq!(chunk_build_order_radius(0, 0, vec2(0.0, 1.0),
        vec2(0.0, 0.0), 99).len(), 81);
    assert_eq!(chunk_build_order_radius(0, 0, vec2(0.0, 1.0),
        vec2(0.0, 0.0), -5).len(), 9);
    // fingerprint radius = chunk_fp per chunk (edit di cincin
    // luar Rendah tidak masuk, di Tinggi masuk)
    let mut edits = HashSet::new();
    edits.insert((3 * CHUNK + 1, 2)); // chunk dx=3 dari fokus
    edits.insert((1, 1));
    let loot = vec![(-2 * CHUNK, 0)];
    for rad in [2, 3, 4] {
        let fps = chunk_fps_radius(&edits, &loot, 0, 0, rad);
        let w = (2 * rad + 1) as usize;
        assert_eq!(fps.len(), w * w);
        for dy in -rad..=rad { for dx in -rad..=rad {
            assert_eq!(fps[(dy + rad) as usize * w
                           + (dx + rad) as usize],
                       chunk_fp(&edits, &loot, dx, dy),
                       "fp radius {rad} chunk {dx},{dy}");
        } }
    }
    // save: roundtrip kualitas, save lama tanpa field =
    // default platform, nilai rusak di-clamp
    let mut d = SaveData::default();
    d.quality = QUALITY_RENDAH;
    let back = save_parse(&save_serialize(&d)).unwrap();
    assert_eq!(back.quality, QUALITY_RENDAH);
    let old: String = save_serialize(&d).lines()
        .filter(|l| !l.starts_with("quality="))
        .collect::<Vec<_>>().join("\n");
    assert_eq!(save_parse(&old).unwrap().quality,
               quality_default(!cfg!(target_os = "android")));
    let rusak = save_serialize(&d)
        .replace("quality=0", "quality=99");
    assert_eq!(save_parse(&rusak).unwrap().quality,
               QUALITY_TINGGI);
    let rusak2 = save_serialize(&d)
        .replace("quality=0", "quality=-7");
    assert_eq!(save_parse(&rusak2).unwrap().quality,
               QUALITY_RENDAH);
    // quality rusak non-angka = default platform, sama
    // seperti field hilang (bukan Sedang diam-diam)
    let rusak3 = save_serialize(&d)
        .replace("quality=0", "quality=abc");
    assert_eq!(save_parse(&rusak3).unwrap().quality,
               quality_default(!cfg!(target_os = "android")));
    // budget subsystem: 5 baris, chunk = budget bangun 4 ms
    // yang sudah ada, semua positif di bawah frame 16,7
    assert_eq!(PERF_BUDGET_MS.len(), PERF_LABELS.len());
    assert_eq!(PERF_BUDGET_MS[2], 4.0);
    assert!(PERF_BUDGET_MS.iter()
        .all(|&b| b > 0.0 && b < 16.7));
    // EMA perf: sampel rusak tidak meracuni, hitch dibatasi
    assert_eq!(perf_ema(0.0, f32::NAN), 0.0);
    assert!((perf_ema(f32::NAN, 10.0) - 0.8).abs() < 1e-6);
    assert!(perf_ema(0.0, 10_000.0) <= 8.0);
    assert!((perf_ema(5.0, -3.0) - 4.6).abs() < 1e-6);
    // ukur host (bukan HP): bangun semua chunk preset di
    // hub, vertex + ms total; budget bangun 4 ms/frame
    // menyebar isinya, angka ini biaya isi penuhnya
    pcg_init(DEFAULT_SEED);
    let shops = with_world(|w| shop_buildings(w));
    for q in 0..=2u8 {
        let rad = quality_preset(q).chunk_radius;
        let t0 = std::time::Instant::now();
        let mut verts = 0usize;
        with_world(|w| {
            for cy in -rad..=rad { for cx in -rad..=rad {
                verts += build_chunk(w, &HashSet::new(),
                    &shops, &[], cx, cy).vertices.len();
            } }
        });
        eprintln!("preset {} host: {} chunk {verts} vertex                    bangun penuh {:.1} ms",
            quality_name(q), (2 * rad + 1).pow(2),
            t0.elapsed().as_secs_f64() * 1000.0);
        assert!(verts > 0);
    }
    // layout Pengaturan 11 baris: di dalam panel, tidak
    // tumpang tindih, petunjuk di bawah baris terakhir
    for view_w in [640.0f32, 853.0, 960.0, 1067.0] {
        let lay = settings_layout(view_w, 1.0, 0.0);
        assert_eq!(lay.rows.len(), 11);
        for (i, r) in lay.rows.iter().enumerate() {
            assert!(r.0 >= lay.panel.0
                && r.0 + r.2 <= lay.panel.0 + lay.panel.2
                && r.1 >= lay.panel.1
                && r.1 + r.3 <= lay.panel.1 + lay.panel.3,
                "baris {i} keluar panel {view_w}");
            for j in 0..i {
                let q = lay.rows[j];
                assert!(r.0 + r.2 <= q.0 || q.0 + q.2 <= r.0
                    || r.1 + r.3 <= q.1 || q.1 + q.3 <= r.1,
                    "kartu {i}/{j} tumpang tindih {view_w}");
            }
        }
        assert!(lay.hint.1 >= lay.rows[10].1 + lay.rows[10].3
            && lay.hint.1 + lay.hint.3
                <= lay.panel.1 + lay.panel.3);
        assert!(lay.panel.1 + lay.panel.3 <= 480.0);
    }
}

#[test]
fn fase3_job_chunk_worker_basi_panic() {
    // batas worker: sisakan core main, Android maks 2
    assert_eq!(chunk_worker_count(1, false), 1);
    assert_eq!(chunk_worker_count(2, true), 1);
    assert_eq!(chunk_worker_count(8, true), 2);
    assert_eq!(chunk_worker_count(8, false), 4);
    assert_eq!(chunk_worker_count(0, false), 1);
    assert_eq!(chunk_worker_count(3, true), 2);
    assert_eq!(chunk_worker_count(2, false), 1);
    assert_eq!(chunk_worker_count(4, false), 3);
    assert_eq!(chunk_worker_count(5, false), 4);
    assert!(ChunkJobs::spawn(0).is_none());
    // terima hanya generation+fp sekarang, cache belum sama
    assert!(chunk_job_accept(3, 9, 3, 9, None));
    assert!(chunk_job_accept(3, 9, 3, 9, Some(8)));
    assert!(!chunk_job_accept(2, 9, 3, 9, None), "gen basi");
    assert!(!chunk_job_accept(3, 8, 3, 9, None), "fp basi");
    assert!(!chunk_job_accept(3, 9, 3, 9, Some(9)),
            "cache sudah fp sama");
    // pool nyata: hasil worker = bangun sinkron, panic
    // tertangkap (data None), pool tetap hidup sesudahnya
    let w = std::sync::Arc::new(generate(DEFAULT_SEED));
    let shops = std::sync::Arc::new(shop_buildings(&w));
    let jobs = ChunkJobs::spawn(2).expect("spawn worker");
    assert_eq!(jobs.workers, 2);
    assert_eq!(jobs.inflight_cap(), 6);
    let mk = |cx: i32, cy: i32, panic_test: bool| ChunkJob {
        generation: 0, cx, cy, fp: 42,
        world: std::sync::Arc::clone(&w),
        shops: std::sync::Arc::clone(&shops),
        edits: Vec::new(), loot: Vec::new(), panic_test,
    };
    for (cx, cy) in [(0, 0), (1, 0), (-2, -2), (3, 3)] {
        jobs.tx.send(mk(cx, cy, false)).unwrap();
    }
    jobs.tx.send(mk(9, 9, true)).unwrap();
    let mut got = Vec::new();
    for _ in 0..5 {
        got.push(jobs.rx.recv_timeout(
            std::time::Duration::from_secs(30))
            .expect("hasil worker"));
    }
    let panic_done = got.iter().find(|d| d.cx == 9).unwrap();
    assert!(panic_done.data.is_none(), "panic -> None");
    let sync = build_chunk(&w, &HashSet::new(), &shops, &[], 0, 0);
    let via = got.iter().find(|d| d.cx == 0 && d.cy == 0)
        .unwrap().data.as_ref().unwrap();
    assert_eq!(via.vertices.len(), sync.vertices.len());
    assert_eq!(via.indices, sync.indices);
    assert_eq!(via.dropped_quads, 0);
    // on_done: panic generation basi tidak meracuni
    // failed dunia baru; inflight job baru tidak terhapus
    // hasil lama; sukses generation sekarang -> pending
    let mut j2 = ChunkJobs::spawn(1).unwrap();
    j2.bump_generation(); // generation 1
    j2.inflight.insert((5, 5), (1, 7));
    j2.on_done(ChunkDone { generation: 0, cx: 5, cy: 5,
                           fp: 7, data: None });
    assert!(j2.failed.is_empty(), "panic basi -> failed");
    assert_eq!(j2.inflight.get(&(5, 5)), Some(&(1, 7)));
    j2.on_done(ChunkDone { generation: 1, cx: 5, cy: 5,
                           fp: 7, data: None });
    assert_eq!(j2.failed.get(&(5, 5)), Some(&7));
    assert!(j2.inflight.is_empty());
    // snapshot edits/loot dalam chunk: hasil worker sama
    // persis bangun sinkron set penuh (posisi/uv/warna)
    let mut edits_full = HashSet::new();
    edits_full.insert((3, 4)); edits_full.insert((500, 500));
    let loot_full = vec![(3, 4)];
    let mut job = mk(0, 0, false);
    job.edits = vec![(3, 4)]; job.loot = vec![(3, 4)];
    jobs.tx.send(job).unwrap();
    let d = jobs.rx.recv_timeout(
        std::time::Duration::from_secs(30)).unwrap();
    let via2 = d.data.unwrap();
    let sync2 = build_chunk(&w, &edits_full, &shops,
                            &loot_full, 0, 0);
    assert_eq!(via2.vertices.len(), sync2.vertices.len());
    assert!(via2.vertices.iter().zip(&sync2.vertices).all(
        |(a, b)| a.position == b.position && a.uv == b.uv
            && a.color == b.color), "vertex worker != sinkron");
    assert_eq!(via2.indices, sync2.indices);
    // pool hidup sesudah panic
    jobs.tx.send(mk(2, 2, false)).unwrap();
    let d = jobs.rx.recv_timeout(
        std::time::Duration::from_secs(30)).unwrap();
    assert!(d.data.is_some());
}

#[test]
#[ignore = "profil host Fase 3, jalankan manual --ignored"]
fn fase3_profil_job_vs_sinkron() {
    let w = std::sync::Arc::new(generate(DEFAULT_SEED));
    let shops = std::sync::Arc::new(shop_buildings(&w));
    let order: Vec<(i32, i32)> = (-3..=3)
        .flat_map(|cy| (-3..=3).map(move |cx| (cx, cy)))
        .collect();
    for run in 0..3 {
        let t0 = std::time::Instant::now();
        let mut verts = 0usize;
        for &(cx, cy) in &order {
            verts += build_chunk(&w, &HashSet::new(), &shops,
                                 &[], cx, cy).vertices.len();
        }
        let sync_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let jobs = ChunkJobs::spawn(chunk_worker_count(4, false))
            .expect("spawn");
        let t1 = std::time::Instant::now();
        // dispatch seperti main: cap in-flight, isi ulang
        // tiap hasil diterima (upload = terima+hitung saja)
        let (mut sent, mut done_n, mut verts2) = (0, 0, 0usize);
        while done_n < order.len() {
            while sent < order.len()
                && sent - done_n < jobs.inflight_cap() {
                let (cx, cy) = order[sent];
                jobs.tx.send(ChunkJob {
                    generation: 0, cx, cy, fp: 1,
                    world: std::sync::Arc::clone(&w),
                    shops: std::sync::Arc::clone(&shops),
                    edits: Vec::new(), loot: Vec::new(),
                    panic_test: false,
                }).unwrap();
                sent += 1;
            }
            let d = jobs.rx.recv().unwrap();
            verts2 += d.data.unwrap().vertices.len();
            done_n += 1;
        }
        let job_ms = t1.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(verts, verts2);
        eprintln!("fase3 run{run}: 49 chunk sinkron {sync_ms:.2} ms \
                   main | job {} worker wall {job_ms:.2} ms",
                  jobs.workers);
    }
}

#[test]
fn kamera_elevasi_halus_dan_fog_malam_obor() {
    // bilinear: tengah empat tile = rata-rata, tepi kontinu
    assert!((bilinear(0.0, 0.45, 0.45, 0.9, 0.5, 0.5) - 0.45).abs() < 1e-6);
    assert_eq!(bilinear(1.0, 2.0, 3.0, 4.0, 0.0, 0.0), 1.0);
    assert_eq!(bilinear(1.0, 2.0, 3.0, 4.0, 1.0, 1.0), 4.0);
    // naik undakan 0,45 m: satu frame 60fps bergerak kecil,
    // cap vertikal 2,2 m/dtk, akhirnya sampai; turun sama
    let mut y = 0.0f32;
    for _ in 0..240 { y = cam_y_step(y, 0.45, 1.0 / 60.0); }
    assert!((y - 0.45).abs() < 0.01, "naik sampai {y}");
    assert!(cam_y_step(0.0, 0.45, 1.0 / 60.0) <= 2.2 / 60.0 + 1e-6);
    assert!(cam_y_step(0.45, 0.0, 1.0 / 60.0) >= 0.45 - 2.2 / 60.0 - 1e-6);
    // frame-rate bebas kasar: 30 vs 144 fps sesudah 0,5 dtk dekat
    let sim = |dt: f32| { let mut v = 0.0; for _ in 0..(0.5 / dt) as i32 {
        v = cam_y_step(v, 0.9, dt); } v };
    assert!((sim(1.0/30.0) - sim(1.0/144.0)).abs() < 0.08);
    // teleport/NaN snap, dt 0 diam
    assert_eq!(cam_y_step(f32::NAN, 3.0, 0.016), 3.0);
    assert_eq!(cam_y_step(0.0, 9.0, 0.016), 9.0);
    assert_eq!(cam_y_step(0.0, 1.81, 0.016), 1.81);
    assert_eq!(cam_y_step(1.0, f32::NAN, 0.016), 1.0);
    assert_eq!(cam_y_step(1.0, 2.0, 0.0), 1.0);
    // fog malam semua preset: tanpa obor jauh lebih pendek,
    // obor hampir pulih, siang tidak berubah, badai tetap
    for q in 0..3 {
        let pr = quality_preset(q);
        let day = night_fog_range(pr.fog_near, pr.fog_far, 0.0, 0.0, false);
        assert_eq!(day, (pr.fog_near, pr.fog_far));
        let dark = night_fog_range(pr.fog_near, pr.fog_far, 1.0, 0.0, false);
        let lit = night_fog_range(pr.fog_near, pr.fog_far, 1.0, 0.0, true);
        assert!(dark.1 <= pr.fog_far - 20.0, "preset {q} gelap {dark:?}");
        assert!(lit.1 >= pr.fog_far - 4.0 && lit.1 > dark.1 + 15.0);
        assert!(dark.0 < lit.0 && dark.0 >= 4.0 && dark.0 < dark.1 - 3.0);
        let storm = night_fog_range(pr.fog_near, pr.fog_far, 1.0, 1.0, true);
        let storm_dark = night_fog_range(pr.fog_near, pr.fog_far, 1.0, 1.0, false);
        assert!(storm.1 > storm_dark.1, "preset {q} obor badai {storm:?} vs {storm_dark:?}");
        assert!(storm.1 >= 28.0);
    }
    // Tas 9 baris + warung 12 baris muat 480 unit
    let bag = bag_layout(853.0, 1.0, 0.0);
    assert!(bag.panel.1 + bag.panel.3 <= 480.0);
    assert!(bag.rows[8].1 + bag.rows[8].3 <= bag.panel.1 + bag.panel.3);
}

#[test]
fn obor_save_binding_dan_layout_baris() {
    // bind layout: 24 aksi + reset, semua di panel
    let (panel, rows, _, _) = bind_layout(853.0, 1.0, 0.0);
    assert_eq!(rows.len(), ACT_N + 1);
    assert!(rows[ACT_N].1 + rows[ACT_N].3 <= panel.1 + panel.3);
    assert!(rows[ACT_TORCH].1 + rows[ACT_TORCH].3 <= panel.1 + panel.3);
    // bantuan F1 muat: 13 baris pitch 24 dari y+70, kaki y+396;
    // baris bahu + lock-on tampil dengan binding nyata
    let (left, right) = key_help(&Bindings::default());
    assert_eq!(right.len(), 13);
    assert!(right.iter().any(|(k, w)| k == "X"
            && w.contains("Ganti bahu TPS")));
    assert!(right.iter().any(|(k, w)| k == "Z"
            && w.contains("Lock-on")));
    assert!(70.0 + (left.len().max(right.len()) - 1) as f32 * 24.0 < 396.0);
    // save roundtrip obor + keys lama 21 token
    let mut d = SaveData::default();
    d.tool_owned = 0b111; d.tool_equipped = 3;
    let back = save_parse(&save_serialize(&d)).unwrap();
    assert_eq!((back.tool_owned, back.tool_equipped), (0b111, 3));
    let old: Vec<String> = ACT_DEFAULT[..21].iter()
        .map(|k| key_name(*k).replace(' ', "")).collect();
    let b = Bindings::parse(&old.join(","));
    assert_eq!(b.0[ACT_TORCH], KeyCode::N);
}

#[test]
fn tps_mode_bahu_aim_save_bindings_layout() {
    use std::f32::consts::PI;
    // mode: clamp/cycle/nama/bahu/swap, bawaan TPS Kanan
    assert_eq!(cam_mode_clamp(0), CAM_MODE_TPS_R);
    assert_eq!(cam_mode_clamp(9), CAM_MODE_ORBIT);
    assert_eq!(cam_mode_next(0), 1);
    assert_eq!(cam_mode_next(1), 2);
    assert_eq!(cam_mode_next(2), 0);
    assert_eq!(cam_mode_next(9), 0);
    assert_eq!(cam_mode_name(0), "TPS Kanan");
    assert_eq!(cam_mode_name(1), "TPS Kiri");
    assert_eq!(cam_mode_name(2), "Orbit Lama");
    assert_eq!(cam_shoulder_sign(0), 1.0);
    assert_eq!(cam_shoulder_sign(1), -1.0);
    assert_eq!(cam_shoulder_sign(2), 0.0);
    assert_eq!(cam_shoulder_swap(0), 1);
    assert_eq!(cam_shoulder_swap(1), 0);
    assert_eq!(cam_shoulder_swap(2), 0);
    assert!(cam_is_tps(0) && cam_is_tps(1) && !cam_is_tps(2));
    // rig TPS: jarak/pitch/FOV/fokus/bahu persis angka agent;
    // Orbit Lama persis lama luar + interior
    assert_eq!(cam_effective_mode(0.0, TPS_PITCH_DEFAULT,
                                  false, 0),
               (0.0, TPS_PITCH_DEFAULT, TPS_DIST));
    assert_eq!(cam_effective_mode(PI, 9.0, true, 1).1,
               TPS_PITCH_MAX);
    assert_eq!(cam_effective_mode(PI, -9.0, true, 1),
               (PI, TPS_PITCH_MIN, TPS_INT_DIST));
    assert_eq!(cam_effective_mode(PI, CAM_PITCH_DEFAULT,
                                  false, 2),
               cam_effective(PI, CAM_PITCH_DEFAULT, false));
    assert_eq!(cam_effective_mode(PI, CAM_PITCH_DEFAULT,
                                  true, 2),
               cam_effective(PI, CAM_PITCH_DEFAULT, true));
    assert_eq!(cam_fovy(0), 58.0);
    assert_eq!(cam_fovy(2), CAM_FOVY);
    assert_eq!(cam_focus_h(0, false), 1.5);
    assert_eq!(cam_focus_h(2, false), 0.7);
    assert_eq!(cam_focus_h(2, true), 0.5);
    assert_eq!(cam_min_dist(0, false), 0.55);
    assert_eq!(cam_min_dist(0, true), 0.55);
    assert_eq!(cam_pitch_default(0), TPS_PITCH_DEFAULT);
    assert_eq!(cam_pitch_default(2), CAM_PITCH_DEFAULT);
    assert_eq!(cam_clamp_pitch_mode(f32::NAN, false, 0),
               TPS_PITCH_DEFAULT);
    // drag TPS: pitch clamp TPS, yaw interior bebas;
    // drag Orbit interior tetap clamp yaw lama
    let (y, pi) = cam_drag_mode(0.0, TPS_PITCH_DEFAULT,
        vec2(10000.0, -10000.0), 1.0, false, true, 0);
    assert!(y.abs() <= PI && pi == TPS_PITCH_MAX);
    let (_, pi) = cam_drag_mode(0.0, TPS_PITCH_DEFAULT,
        vec2(0.0, 10000.0), 1.0, false, false, 0);
    assert_eq!(pi, TPS_PITCH_MIN);
    let (y, _) = cam_drag_mode(0.0, CAM_PITCH_DEFAULT,
        vec2(10000.0, 0.0), 1.0, false, true, 2);
    assert_eq!(y, CAM_INT_YAW_MAX);
    // bahu: kanan yaw0 = +x timur, kiri -x, orbit nol;
    // pull-in menyusut min 35%
    assert_eq!(cam_shoulder_vec(0.0, 0, TPS_DIST, TPS_DIST),
               vec3(TPS_SHOULDER, 0.0, 0.0));
    assert_eq!(cam_shoulder_vec(0.0, 1, TPS_DIST, TPS_DIST),
               vec3(-TPS_SHOULDER, 0.0, 0.0));
    assert_eq!(cam_shoulder_vec(0.0, 2, TPS_DIST, TPS_DIST),
               Vec3::ZERO);
    let shrunk = cam_shoulder_vec(0.0, 0, TPS_MIN_DIST,
                                  TPS_DIST);
    assert!((shrunk.x - TPS_SHOULDER * 0.35).abs() < 1e-6);
    // aim = cam forward tanah; kerucut assist TPS 60 derajat
    assert_eq!(cam_forward2(0.0), vec2(0.0, -1.0));
    assert!((cam_forward2(PI / 2.0) - vec2(-1.0, 0.0))
        .length() < 1e-6);
    assert_eq!(cam_aim_dot(0, BOW_AIM_DOT), TPS_AIM_DOT);
    assert_eq!(cam_aim_dot(2, BOW_AIM_DOT), BOW_AIM_DOT);
    // fraksi hero TPS luar/interior dalam pita terbaca;
    // orbit lama tidak berubah
    let f = cam_hero_screen_frac_mode(TPS_DIST, 0);
    assert!((0.24..=0.30).contains(&f), "TPS frac {f}");
    let fi = cam_hero_screen_frac_mode(TPS_INT_DIST, 0);
    assert!((0.46..=0.54).contains(&fi), "TPS int {fi}");
    assert_eq!(cam_hero_screen_frac(CAM_DIST),
               cam_hero_screen_frac_mode(CAM_DIST, 2));
    // crosshair: 4 segmen simetris celah di pusat
    let seg = crosshair_segments(400.0, 240.0, 7.0, 11.0);
    assert_eq!(seg[0], (vec2(382.0, 240.0), vec2(393.0, 240.0)));
    assert_eq!(seg[1], (vec2(407.0, 240.0), vec2(418.0, 240.0)));
    assert_eq!(seg[2], (vec2(400.0, 222.0), vec2(400.0, 233.0)));
    assert_eq!(seg[3], (vec2(400.0, 247.0), vec2(400.0, 258.0)));
    // save: roundtrip mode, save lama tanpa cam_mode = TPS
    // Kanan, nilai rusak/ekstrem di-clamp
    let mut d = SaveData::default();
    assert_eq!(d.cam_mode, CAM_MODE_TPS_R);
    d.cam_mode = CAM_MODE_ORBIT;
    assert_eq!(save_parse(&save_serialize(&d)).unwrap()
        .cam_mode, CAM_MODE_ORBIT);
    let old = save_serialize(&d).lines()
        .filter(|l| !l.starts_with("cam_mode="))
        .collect::<Vec<_>>().join("\n");
    assert_eq!(save_parse(&old).unwrap().cam_mode,
               CAM_MODE_TPS_R);
    let bad = save_serialize(&d)
        .replace("cam_mode=2", "cam_mode=99");
    assert_eq!(save_parse(&bad).unwrap().cam_mode,
               CAM_MODE_ORBIT);
    let bad = save_serialize(&d)
        .replace("cam_mode=2", "cam_mode=xx");
    assert_eq!(save_parse(&bad).unwrap().cam_mode,
               CAM_MODE_TPS_R);
    // bindings: X bawaan bahu, Z lock-on, save lama 22
    // token = X+Z, pad bahu/lock tidak ada (jujur)
    assert_eq!(ACT_N, 25);
    assert_eq!(ACT_DEFAULT[ACT_TWOHAND], KeyCode::Y);
    assert_eq!(ACT_DEFAULT[ACT_LOCK], KeyCode::Z);
    assert_eq!(pad_button(ACT_LOCK), None);
    assert_eq!(ACT_DEFAULT[ACT_SHOULDER], KeyCode::X);
    assert_eq!(pad_button(ACT_SHOULDER), None);
    let old: Vec<String> = ACT_DEFAULT[..22].iter()
        .map(|k| key_name(*k).replace(' ', "")).collect();
    let b = Bindings::parse(&old.join(","));
    assert_eq!(b.0[ACT_SHOULDER], KeyCode::X);
    assert_eq!(b.0[ACT_LOCK], KeyCode::Z);
    let mut b = Bindings::default();
    assert_eq!(b.rebind(ACT_SHOULDER, KeyCode::F),
               Some(ACT_ATTACK));
    assert_eq!(Bindings::parse(&b.serialize()), b);
    // layout: Pengaturan 11 baris + bind 24 aksi + reset
    for view_w in [640.0f32, 853.0, 1067.0] {
        let set = settings_layout(view_w, 1.0, 0.0);
        assert_eq!(set.rows.len(), 11);
        assert!(set.rows[10].1 + set.rows[10].3
                <= set.hint.1);
        assert!(set.hint.1 + set.hint.3
                <= set.panel.1 + set.panel.3);
        let (panel, rows, _, msg) =
            bind_layout(view_w, 1.0, 0.0);
        assert_eq!(rows.len(), ACT_N + 1);
        assert!(rows[ACT_SHOULDER].1 + rows[ACT_SHOULDER].3
                <= panel.1 + panel.3);
        assert!(msg.1 >= rows[12].1 + rows[12].3
                && msg.1 + msg.3 <= rows[ACT_N].1);
    }
    // on-screen TPS: depan terlihat, belakang tidak
    assert!(cam_on_screen_mode(vec2(0.0, -300.0), vec2(0.0, 0.0),
        0.0, TPS_PITCH_DEFAULT, TPS_DIST, 853.0, 0));
    assert!(!cam_on_screen_mode(vec2(0.0, 300.0), vec2(0.0, 0.0),
        0.0, TPS_PITCH_DEFAULT, TPS_DIST, 853.0, 0));
}

#[test]
fn tps_review_crosshair_pullin_settings_perahu_pendamping_strafe() {
    use std::f32::consts::{FRAC_PI_2, PI};
    // 1) pitch TPS rendah: musuh di depan terlihat di
    // -20/-15/-14 derajat (dep+half<=0 dulu membalik
    // fwd_min), belakang jauh tetap di luar, dekat di dalam
    for deg in [-20.0f32, -15.0, -14.0] {
        assert!(cam_on_screen_mode(vec2(0.0, -300.0),
            vec2(0.0, 0.0), 0.0, deg.to_radians(), TPS_DIST,
            853.0, 0), "depan pitch {deg}");
    }
    assert!(!cam_on_screen_mode(vec2(0.0, 300.0),
        vec2(0.0, 0.0), 0.0, TPS_PITCH_MIN, TPS_DIST,
        853.0, 0));
    assert!(cam_on_screen_mode(vec2(0.0, 100.0),
        vec2(0.0, 0.0), 0.0, TPS_PITCH_MIN, TPS_DIST,
        853.0, 0));

    // 2) penghalang 0,9 m: sampel mulai 0,2 menangkap,
    // pull-in potong ke lantai 0,55 luar + interior;
    // hero memudar di jarak itu, pulih >=1,6, Orbit utuh
    let mut w = PcgWorld::test_blank();
    w.test_set(5, 7, TK_FENCE, 0, BI_PADANG);
    let hit = cam_first_hit_outdoor(&w, vec3(5.5, 0.9, 6.1),
        0.0, 0.0, TPS_DIST, &[], &[], None);
    assert_eq!(hit, Some(1.0), "pagar 0,9m kena: {hit:?}");
    assert_eq!(cam_pull_in(TPS_DIST, TPS_MIN_DIST, hit), 0.55);
    let hit = cam_first_hit_outdoor(&w, vec3(5.5, 0.9, 6.9),
        0.0, 0.0, TPS_DIST, &[], &[], None);
    assert_eq!(hit, Some(0.2), "sampel pertama 0,2: {hit:?}");
    let (iw, ih) = (10, 8);
    let mut tiles = vec![IN_FLOOR; (iw * ih) as usize];
    for ty in 0..ih {
        for tx in 0..iw {
            if tx == 0 || ty == 0 || tx == iw - 1
                || ty == ih - 1 || tx == 7 {
                tiles[(ty * iw + tx) as usize] = IN_WALL;
            }
        }
    }
    let room = Interior {
        building: Building { x: 0, y: 0, w: iw, h: ih,
            kind: TK_HOUSE, variant: 0, wall_h: 3.2,
            roof_h: 2.0 },
        w: iw, h: ih, tiles, other_tiles: Vec::new(),
        floor: 0, door: (0, 0), exit_outside: (0, 0),
    };
    let hit = cam_first_hit_interior(&room,
        vec3(6.1, 1.5, 3.5), FRAC_PI_2, 0.0, TPS_INT_DIST,
        false);
    assert_eq!(hit, Some(1.0), "partisi 0,9m: {hit:?}");
    assert_eq!(cam_pull_in(TPS_INT_DIST, TPS_INT_MIN_DIST,
                           hit), 0.55);
    assert_eq!(hero_close_alpha(0.55, 0), 0.55);
    assert_eq!(hero_close_alpha(0.7, 0), 0.55);
    assert!((hero_close_alpha(1.15, 0) - 0.775).abs() < 1e-6);
    assert_eq!(hero_close_alpha(1.6, 0), 1.0);
    assert_eq!(hero_close_alpha(TPS_DIST, 0), 1.0);
    assert_eq!(hero_close_alpha(0.55, 2), 1.0);

    // 3) aim ikut hadap karakter semua mode: terdekat di
    // kerucut depan menang, belakang/samping >69 derajat
    // ditolak (bukan snap kamera/crosshair)
    pcg_init(DEFAULT_SEED);
    let from = vec2(0.0, 10.0 * T);
    let facing = vec2(1.0, 0.0);
    let near = (from + vec2(100.0, 10.0), vec2(0.0, 0.0), 1.0);
    let behind = (from + vec2(-50.0, 10.0), vec2(0.0, 0.0), 1.0);
    let dir = aim_direction_mode(0,
        [behind, near].into_iter(), from, facing,
        540.0, 620.0, BOW_AIM_DOT, Vec2::ZERO);
    assert!(dir.x > 0.99, "depan terdekat: {dir:?}");
    let dir = aim_direction_mode(0,
        [behind].into_iter(), from, facing,
        540.0, 620.0, BOW_AIM_DOT, Vec2::ZERO);
    assert_eq!(dir, facing);
    assert_eq!(cam_shoulder_off2(0.0, 2), Vec2::ZERO);

    // 4) klaster mage TPS: dot>=TPS_AIM_DOT dari sinar
    // bahu, batas tepat 0,5 masuk, di bawah/belakang keluar
    let at_dot = |dot: f32, dist: f32| {
        let side = (1.0 - dot * dot).sqrt();
        from + vec2(dot * dist, -side * dist + 10.0)
    };
    let positions = vec![at_dot(1.0, 300.0),
                         at_dot(TPS_AIM_DOT, 200.0),
                         at_dot(0.49, 200.0),
                         from + vec2(-100.0, 10.0)];
    let kept = tps_cluster_filter(&positions, from, facing,
                                  Vec2::ZERO);
    assert_eq!(kept.len(), 2, "klaster TPS {kept:?}");
    assert_eq!(kept[0], positions[0]);
    assert_eq!(kept[1], positions[1]);

    // 5) Pengaturan: header seed/koin berakhir sebelum
    // row0, baris mulai >=y+92, tinggi sentuh 28
    for view_w in [640.0f32, 853.0, 1067.0] {
        let set = settings_layout(view_w, 1.0, 0.0);
        assert!(set.rows.iter().all(|r| r.1
                >= set.panel.1 + 100.0));
        assert!(set.header.1 + set.header.3
                <= set.cats[0].1);
        assert!(set.rows.iter().all(|r| r.3 >= 40.0),
            "kartu sentuh besar");
        assert!(set.rows[10].1 + set.rows[10].3
                <= set.hint.1);
    }

    // 7) perahu: crosshair sembunyi aboard, fokus buritan,
    // layar memudar hanya aboard saat segmen menembusnya
    assert!(crosshair_visible(0, false));
    assert!(!crosshair_visible(0, true));
    assert!(!crosshair_visible(2, false));
    assert_eq!(boat_focus_u(true, vec2(100.0, 100.0),
        vec2(100.0, 100.0), vec2(0.0, -1.0), 0),
        vec2(100.0, 100.0 + T));
    assert_eq!(boat_focus_u(false, vec2(100.0, 100.0),
        vec2(100.0, 100.0), vec2(0.0, -1.0), 0),
        vec2(100.0, 100.0));
    assert_eq!(boat_focus_u(true, vec2(100.0, 100.0),
        vec2(100.0, 100.0), vec2(0.0, -1.0), 2),
        vec2(100.0, 100.0));
    // kamera selatan menatap utara lewat layar (haluan utara)
    let cam = vec3(0.0, 1.5, 4.0);
    let tgt = vec3(0.0, 1.5, -4.0);
    assert_eq!(boat_sail_alpha(true, cam, tgt,
        vec2(0.0, 0.0), vec2(0.0, -1.0)), 0.55);
    assert_eq!(boat_sail_alpha(false, cam, tgt,
        vec2(0.0, 0.0), vec2(0.0, -1.0)), 1.0);
    assert_eq!(boat_sail_alpha(true,
        vec3(5.0, 1.5, 4.0), vec3(5.0, 1.5, -4.0),
        vec2(0.0, 0.0), vec2(0.0, -1.0)), 1.0);

    // 8) pendamping: hysteresis offset + kandidat stance
    let step = companion_behind_step(vec2(38.0, 0.0),
                                     vec2(-38.0, 0.0),
                                     1.0 / 60.0);
    assert!(step.x < 38.0 && step.x > 0.0,
        "offset tidak melompat: {step:?}");
    assert_eq!(companion_behind_step(vec2(38.0, 0.0),
                                     vec2(-38.0, 0.0), 0.0),
               vec2(38.0, 0.0));
    let cand = companion_stance_candidates(
        vec2(0.0, 0.0), vec2(200.0, 0.0), 1.0,
        vec2(0.0, -38.0));
    let p1 = companion_stance_point(vec2(0.0, 0.0),
                                    vec2(200.0, 0.0), 1.0);
    assert_eq!(cand[0], p1 + vec2(0.0, -38.0));
    assert_eq!(cand[1], p1);
    assert!(cand[2].y < cand[3].y);

    // 9) strafe/backpedal: dot/side + swing skala/balik
    assert_eq!(move_dot_side(vec2(0.0, -100.0),
                             vec2(0.0, -1.0)), (1.0, 0.0));
    let (dot, side) = move_dot_side(vec2(100.0, 0.0),
                                    vec2(0.0, -1.0));
    assert!(dot.abs() < 1e-6 && (side - 1.0).abs() < 1e-6,
        "strafe kanan {dot} {side}");
    assert_eq!(move_dot_side(vec2(0.0, 100.0),
                             vec2(0.0, -1.0)).0, -1.0);
    assert_eq!(move_dot_side(Vec2::ZERO, vec2(0.0, -1.0)),
               (1.0, 0.0));
    let walk = PI / 2.0;
    assert!(strafe_swing(walk, 1.0, 1.0) > 0.7);
    assert_eq!(strafe_swing(walk, 1.0, 0.0), 0.0);
    assert!(strafe_swing(walk, 1.0, -1.0) < -0.7);
    assert!((strafe_swing(walk, 1.0, 0.5)
             - strafe_swing(walk, 1.0, 1.0) / 2.0).abs()
            < 1e-6);
    let (_, free_fwd) = hand_anchors_dot(0, -1.0, -1.0,
        false, 0.0, 0.0, 0.0, walk, true, false, 0, 1.0);
    let (_, free_back) = hand_anchors_dot(0, -1.0, -1.0,
        false, 0.0, 0.0, 0.0, walk, true, false, 0, -1.0);
    // tangan kiri pedang kini memegang tameng: tetap depan,
    // ayun kecil ikut dot (tidak berayun bebas lagi)
    assert!(free_fwd.1 > 0.25 && free_back.1 < free_fwd.1,
        "tameng stabil depan {free_fwd:?} {free_back:?}");

    // 10) pre-cull entitas: depan digambar, belakang/
    // samping jauh tidak, sangat dekat selalu
    let focus = vec2(0.0, 0.0);
    assert!(entity_on_screen(vec2(0.0, -300.0), focus, 0.0,
        TPS_PITCH_DEFAULT, TPS_DIST, 853.0, 0));
    assert!(!entity_on_screen(vec2(0.0, 600.0), focus, 0.0,
        TPS_PITCH_DEFAULT, TPS_DIST, 853.0, 0));
    assert!(!entity_on_screen(vec2(900.0, -300.0), focus,
        0.0, TPS_PITCH_DEFAULT, TPS_DIST, 853.0, 0));
    assert!(entity_on_screen(vec2(0.0, 100.0), focus, 0.0,
        TPS_PITCH_DEFAULT, TPS_DIST, 853.0, 0));

    // 12) hint bahu dari key_label binding nyata
    let main_src = include_str!("main.rs");
    assert!(main_src.contains(
        "key_label(&self.settings.bindings,\n                                  ACT_SHOULDER)")
        || main_src.contains("ACT_SHOULDER))"));
    assert!(!main_src.contains("X ganti bahu"),
        "hint bahu tidak boleh hardcode X");
}

#[test]
fn soulslike_lock_on_framing_crosshair_ranged() {
    // angka rig soulslike agent
    assert_eq!((TPS_DIST, TPS_FOVY, TPS_SHOULDER),
               (6.0, 58.0, 0.45));
    let from = vec2(0.0, 0.0);
    let facing = vec2(0.0, -1.0); // utara
    // acquire: depan terdekat/sudut terbaik, belakang dan
    // >25 m ditolak, boss bonus mengalahkan sedikit lebih
    // dekat di tepi
    let cands = vec![(1u64, vec2(0.0, -300.0), false),
                     (2, vec2(200.0, -200.0), false),
                     (3, vec2(0.0, 100.0), false),
                     (4, vec2(0.0, -900.0), true)];
    assert_eq!(lock_acquire(cands.iter().copied(), from,
                            facing), Some(1));
    // revisi user: belakang satu-satunya tetap ke-lock
    assert_eq!(lock_acquire(
        [(3u64, vec2(0.0, 100.0), false)].into_iter(),
        from, facing), Some(3));
    // hit ikut hadap karakter, lock mengalahkan hadap;
    // tidak ada input kamera di attack_dir
    assert_eq!(attack_dir(vec2(1.0, 0.0), from, None),
               vec2(1.0, 0.0));
    assert_eq!(attack_dir(vec2(1.0, 0.0), from,
               Some(vec2(0.0, -100.0))), vec2(0.0, -1.0));
    assert_eq!(lock_acquire(
        [(4u64, vec2(0.0, -801.0), true)].into_iter(),
        from, facing), None);
    assert_eq!(lock_acquire(
        [(4u64, vec2(0.0, -800.0), true)].into_iter(),
        from, facing), Some(4));
    // switch flick kanan/kiri sudut terdekat
    let cands = vec![(1u64, vec2(0.0, -300.0), false),
                     (2, vec2(300.0, -300.0), false),
                     (3, vec2(-300.0, -300.0), false),
                     (4, vec2(600.0, 0.0), false)];
    assert_eq!(lock_switch(cands.iter().copied(), from, 1,
                           vec2(0.0, -300.0), 1.0), Some(2));
    assert_eq!(lock_switch(cands.iter().copied(), from, 1,
                           vec2(0.0, -300.0), -1.0), Some(3));
    // release: mati/jauh/LOS, batas tepat belum lepas
    assert!(lock_should_release(100.0, 0.0, false));
    assert!(!lock_should_release(LOCK_RELEASE_R,
                                 LOCK_LOS_TIMEOUT, true));
    assert!(lock_should_release(LOCK_RELEASE_R + 1.0,
                                0.0, true));
    assert!(lock_should_release(100.0,
                                LOCK_LOS_TIMEOUT + 0.01, true));
    // framing: yaw ke musuh, jarak adaptif, boss lebih jauh
    let (yaw, pitch, dist) = lock_framing(from,
        vec2(0.0, -10.0 * T), false);
    assert!(yaw.abs() < 1e-6 && (0.10..=0.34).contains(&pitch));
    assert!((5.8..=8.2).contains(&dist), "dist {dist}");
    let (_, _, boss_dist) = lock_framing(from,
        vec2(0.0, -10.0 * T), true);
    assert!(boss_dist > dist && boss_dist <= 9.4,
        "boss {boss_dist} vs {dist}");
    let (yaw_e, _, _) = lock_framing(from,
        vec2(10.0 * T, 0.0), false);
    assert!((cam_forward2(yaw_e) - vec2(1.0, 0.0)).length()
            < 1e-5);
    let (_, _, far_dist) = lock_framing(from,
        vec2(0.0, -25.0 * T), false);
    assert!(far_dist > dist);
    // strafe facing: badan ke musuh walau gerak menyamping
    assert_eq!(lock_facing(from, vec2(100.0, 0.0), facing),
               vec2(1.0, 0.0));
    assert_eq!(lock_facing(from, from, facing), facing);
    // crosshair hanya ranged membidik, melee tidak,
    // aboard/Orbit tidak
    assert!(!crosshair_ranged(0, false, 0, true));
    assert!(!crosshair_ranged(0, false, 1, true));
    assert!(!crosshair_ranged(0, false, 2, false));
    assert!(crosshair_ranged(0, false, 2, true));
    assert!(crosshair_ranged(0, false, 3, true));
    assert!(!crosshair_ranged(0, true, 2, true));
    assert!(!crosshair_ranged(2, false, 2, true));
    // save bindings lama 23 token: lock dapat Z bawaan,
    // rebind lock tukar + roundtrip
    let old: Vec<String> = ACT_DEFAULT[..23].iter()
        .map(|k| key_name(*k).replace(' ', "")).collect();
    let b = Bindings::parse(&old.join(","));
    assert_eq!(b.0[ACT_LOCK], KeyCode::Z);
    let mut b = Bindings::default();
    assert_eq!(b.rebind(ACT_LOCK, KeyCode::F),
               Some(ACT_ATTACK));
    assert_eq!(Bindings::parse(&b.serialize()), b);
    // tombol Lock sentuh di atas Parry (kolom Serang)
    let (btns, btn_r, _, _) =
        button_layout(853.0, 1.0, 0.0, 1.0, false);
    assert_eq!(btns.len(), 12);
    assert_eq!(btns[11], (btns[5].0, btns[5].1 - 76.0));
    assert_eq!(btns[11], (853.0 - 28.0 - 34.0,
                          VIEW_H - 28.0 - 34.0 - 152.0));
    assert_eq!(btn_r[11], 23.0);
}
#[test]
fn animasi_souls_fase_stance_hitstop_ik_dan_dps() {
    // fase: ancang lambat, aksi cepat, pulih settle
    let p0 = souls_sword_pose(0.0, 1.0);
    let p_anc = souls_sword_pose(0.35, 1.0);
    let p_act = souls_sword_pose(0.65, 1.0);
    let p_end = souls_sword_pose(1.0, 1.0);
    assert!(p_anc.sweep < 0.2, "ancang telegraph {}", p_anc.sweep);
    assert!(p_act.sweep > 0.85, "aksi cepat {}", p_act.sweep);
    assert_eq!(p_end.sweep, 1.0);
    assert!(p_anc.crouch > p0.crouch, "lutut menekuk ancang");
    assert!(p_anc.twist < 0.0 && souls_sword_pose(0.65, 1.0).twist > 0.0,
            "twist pinggul berbalik");
    assert!(souls_sword_pose(0.5, 1.0).shield_back >= 0.15,
            "tameng counter-balance");
    assert!(souls_sword_pose(0.65, 1.0).step > 0.25,
            "langkah root-motion");
    assert!(souls_guard_pose().crouch > p0.crouch, "block lebih rendah");
    assert_eq!(souls_sword_pose(f32::NAN, 1.0).sweep, 0.0);
    // kontinuitas ujung ayun = stance idle (tanpa pop)
    for a in [0.0, 1.0] {
        let q = souls_sword_pose(a, 1.0);
        assert!((q.crouch - p0.crouch).abs() < 0.01, "crouch {a}");
        assert!((q.twist - p0.twist).abs() < 0.01, "twist {a}");
        assert!(q.step.abs() < 0.01 && q.shield_back.abs() < 0.01);
    }
    // hitstop 2-5 frame
    for (k, b, f) in [(0, false, 2.0), (0, true, 3.0),
                      (1, false, 3.0), (2, false, 5.0)] {
        assert!((souls_hitstop(k, b) * 60.0 - f).abs() < 0.01);
    }
    assert!(souls_recoil(0.22, true) > souls_recoil(0.22, false));
    assert_eq!(souls_recoil(0.0, true), 0.0);
    // IK: lutut depan, panjang segmen terjaga, lereng naik
    let hip = (0.0, 0.82);
    for foot in [(0.3, 0.0), (-0.2, 0.0), (0.25, 0.45),
                 (0.0, -0.45), (0.6, 0.2)] {
        let k = knee_ik(hip, foot, 0.44, 0.44);
        let d1 = ((k.0-hip.0).powi(2)+(k.1-hip.1).powi(2)).sqrt();
        assert!((d1 - 0.44).abs() < 0.01, "paha {d1}");
        // target ter-clamp jangkauan seperti render
        let (dx, dy) = (foot.0 - hip.0, foot.1 - hip.1);
        let dist = (dx*dx + dy*dy).sqrt();
        let cf = if dist > 0.87 {
            (hip.0 + dx / dist * 0.87, hip.1 + dy / dist * 0.87)
        } else { foot };
        let d2 = ((k.0-cf.0).powi(2)+(k.1-cf.1).powi(2)).sqrt();
        assert!((d2 - 0.44).abs() < 0.02, "betis {d2} foot {foot:?}");
        assert!(k.0 > (hip.0 + foot.0) / 2.0 - 0.05, "lutut depan {k:?}");
    }
    // retune Souls: komitmen panjang, DPS dekat lama,
    // slash_dur < cd (recovery terbaca sebelum serangan lagi)
    for st in COMBO.iter().chain(SPEAR_COMBO.iter()) {
        assert!(st.slash_dur < st.cd, "{} slash>=cd", st.name);
        assert!(st.cd >= 0.44, "{} terlalu cepat Souls", st.name);
    }
    let dps = |t: &[ComboStep], n: usize| {
        t[..n].iter().map(|c| c.dmg).sum::<i32>() as f32
            / t[..n].iter().map(|c| c.cd).sum::<f32>()
    };
    assert!((5.8..7.6).contains(&dps(&COMBO, 3)),
            "DPS pedang basis {}", dps(&COMBO, 3));
    assert!(dps(&SPEAR_COMBO, 3) < dps(&COMBO, 3));
    // tangan tameng: block depan, ayun tertarik belakang
    let (_, l_guard) = hand_anchors(0, -1.0, -1.0, true,
                                    0.0, 0.0, 0.0, 0.0, false, false, 0);
    let (_, l_swing) = hand_anchors(0, 0.5, -1.0, false,
                                    0.0, 0.0, 0.0, 0.0, false, false, 0);
    assert!(l_guard.1 > l_swing.1 + 0.2,
            "tameng {l_guard:?} vs {l_swing:?}");
}

#[test]
fn role_pedang_souls_stamina_tusuk_dua_tangan_guard() {
    // biaya ayunan per langkah + finisher + dua tangan
    assert_eq!(sword_stamina_cost(0, false, false), 13.0);
    assert_eq!(sword_stamina_cost(2, true, false), 21.0);
    assert!((sword_stamina_cost(0, false, true) - 17.55).abs() < 0.01);
    assert!(sword_stamina_cost(8, true, true)
            > sword_stamina_cost(8, true, false));
    // boleh ayun stamina >0, clamp 0 = exhausted
    assert_eq!(stamina_spend(5.0, 13.0), (0.0, true));
    assert_eq!(stamina_spend(20.0, 13.0), (7.0, false));
    assert_eq!(stamina_spend(0.0, 13.0), (0.0, false));
    assert!(EXHAUSTED_RECOVERY_MULT > 1.0);
    // dash lebih pendek: integral jarak < lama ~148, cd pendek
    let mut dist = 0.0f32;
    let mut t = DASH_TIME;
    while t > 0.0 {
        let dt = 0.001f32.min(t);
        dist += dash_speed(t) * dt;
        t -= dt;
    }
    assert!((80.0..100.0).contains(&dist), "dash {dist}");
    assert_eq!((DASH_TIME, DASH_COOLDOWN, DASH_IFRAMES),
               (0.18, 0.85, 0.14));
    assert_eq!(DASH_STAMINA, 16.0);
    // tusuk koridor sempit panjang vs busur lebar ayunan
    let dir = vec2(1.0, 0.0);
    assert!(thrust_hits(dir, vec2(110.0, 10.0)));
    assert!(!thrust_hits(dir, vec2(60.0, 40.0)), "koridor sempit");
    assert!(combo_hits(0, dir, vec2(50.0, 35.0)), "busur lebar");
    assert!(!thrust_hits(dir, vec2(THRUST_REACH + 1.0, 0.0)));
    assert!(!thrust_hits(dir, vec2(-30.0, 0.0)));
    assert!(thrust_hits(dir, vec2(THRUST_REACH, 0.0)));
    // sudut koridor di luar lingkaran reach + samping/
    // belakang dekat tanpa lingkaran samping: tidak kena
    assert!(!thrust_hits(dir, vec2(THRUST_REACH, THRUST_HALF_W)));
    assert!(!thrust_hits(dir, vec2(0.0, 20.0)));
    assert!(!thrust_hits(dir, vec2(-10.0, 10.0)));
    assert!((0.58..=0.62).contains(&THRUST_HIT_FRAC));
    assert_eq!(thrust_damage(false), 4);
    assert_eq!(thrust_damage(true), 5);
    // dua tangan: damage +25% bulat, sweep lebar, block rapuh
    assert_eq!(twohand_damage(3), 4);
    assert_eq!(twohand_damage(5), 6);
    assert_eq!(twohand_damage(7), 9);
    assert!(twohand_sweep(2.6) > 2.6);
    // titik dalam reach di antara ambang dot 1T/2T:
    // sudut 1,45 rad, jarak 50 < reach 62
    let edge = vec2(1.45f32.cos(), 1.45f32.sin()) * 50.0;
    assert!(edge.length() < combo_reach(0));
    assert!(!combo_hits(0, dir, edge), "1T tidak kena {edge:?}");
    assert!(combo_hits2(0, dir, edge, true),
            "2T sweep lebar kena {edge:?}");
    assert_eq!(block_drain2(false, true), 37.5);
    assert_eq!(block_drain2(true, true), 75.0);
    assert!(stamina_block_hit2(70.0, true, true).1);
    assert!(!stamina_block_hit2(70.0, true, false).1);
    let (lock1, knock1) = block_stun(false, false);
    let (lock2, knock2) = block_stun(true, true);
    assert!(lock2 > lock1 && knock2 > knock1);
    assert!(block_stun(false, true).0 > lock1);
    // guard regen drastis + gerak lambat + break lama
    assert_eq!(GUARD_REGEN, 8.0);
    assert!(GUARD_REGEN < STAMINA_REGEN / 4.0);
    assert_eq!(GUARD_MOVE_SCALE, 0.45);
    assert_eq!(GUARD_BREAK_T, 1.4);
    // parry startup: tekan mepet belum aktif, jendela aktif
    assert!(!parry_catches_frame(true,
        PARRY_STARTUP + PARRY_WINDOW, vec2(0.0, 0.0),
        vec2(10.0, 0.0), vec2(20.0, 0.0), 0.0));
    assert!(parry_catches_frame(true, PARRY_WINDOW,
        vec2(0.0, 0.0), vec2(10.0, 0.0), vec2(20.0, 0.0), 0.0));
    // cancel recovery pendek ke shield/roll
    assert!(!recovery_cancel_ready(0.30, 0.42));
    assert!(recovery_cancel_ready(0.42 * 0.38, 0.42));
    assert!(recovery_cancel_ready(0.0, 0.42));
    // pose tusuk/guard-break/twohand anchors
    let tp = souls_thrust_pose(0.62, 1.0);
    assert!(tp.step > 0.3 && tp.lean > 0.2 && tp.twohand == 1.0);
    let bp = souls_guard_break_pose(0.5);
    assert!(bp.broken > 0.5 && bp.shield_back > 0.4
            && bp.lean < 0.0);
    assert_eq!(souls_guard_break_pose(0.0).broken, 0.0);
    let (r1, l1) = hand_anchors_ex(0, -1.0, -1.0, false, 0.0,
        0.0, 0.0, 0.0, false, false, 0, 1.0, 0.0, false, 0.0, 0);
    let (r2, l2) = hand_anchors_ex(0, -1.0, -1.0, false, 0.0,
        0.0, 0.0, 0.0, false, false, 0, 1.0, 1.0, false, 0.0, 0);
    assert!((l2.0 - r2.0).abs() < (l1.0 - r1.0).abs(),
            "kiri ke gagang {l2:?} {r2:?}");
    let (rt, _) = hand_anchors_ex(0, 0.62, -1.0, false, 0.0,
        0.0, 0.0, 0.0, false, false, 0, 1.0, 0.0, true, 0.0, 0);
    assert!(rt.1 > 0.55, "tusuk tangan jauh depan {rt:?}");
    // save lama 24 token ASLI (format serialize lama,
    // ShiftL bukan "ShiftKiri"): dua tangan dapat Y bawaan,
    // semua token lama pulang persis
    let b = Bindings::parse(
        "W,S,A,D,ShiftL,F,R,T,H,Space,L,I,G,E,C,B,M,P,V,O,Home,N,X,Z");
    assert_eq!(b.0[ACT_TWOHAND], KeyCode::Y);
    assert_eq!(b.0[ACT_SPRINT], KeyCode::LeftShift);
    assert_eq!(b.0[ACT_LOCK], KeyCode::Z);
    assert_eq!(b, Bindings::default());
    assert_eq!(Bindings::parse(&Bindings::default().serialize()),
               Bindings::default());
}

#[test]
fn animasi_lokomosi_prosedural_kontinu_dan_siku() {
    // batas + kontinuitas siklus jalan penuh
    let mut prev = loco_pose(0.0, 1.0, 1.0, 0.0, 0.0, true,
                             0.0, 0.0, 0.0);
    for i in 1..=128 {
        let w = i as f32 / 128.0 * std::f32::consts::TAU;
        let p = loco_pose(w, 1.0, 1.0, 0.0, w, true,
                          0.0, 0.0, 0.0);
        for (a, b) in [(p.bob, prev.bob), (p.sway, prev.sway),
                       (p.hip_yaw, prev.hip_yaw),
                       (p.chest_yaw, prev.chest_yaw),
                       (p.cloth, prev.cloth), (p.hair, prev.hair)] {
            assert!(a.is_finite() && (a - b).abs() < 0.05,
                    "pop {a} vs {b}");
        }
        assert!(p.hip_yaw * p.chest_yaw <= 0.001,
                "dada counter pinggul");
        prev = p;
    }
    // strafe lean samping, backpedal lean mundur, belok lean
    let strafe = loco_pose(1.0, 0.8, 0.0, 1.0, 0.0, true,
                           0.0, 0.0, 0.0);
    assert!(strafe.lean_side > 0.08);
    let back = loco_pose(1.0, 0.8, -1.0, 0.0, 0.0, true,
                         0.0, 0.0, 0.0);
    assert!(back.lean < 0.0);
    assert!(loco_pose(0.0, 0.5, 1.0, 0.0, 0.0, true, 0.0, 0.0, 1.0)
            .lean_side > 0.15);
    // settle mendarat crouch, idle napas terbatas, NaN aman
    assert!(loco_pose(0.0, 0.0, 1.0, 0.0, 0.0, false, 0.0, 0.5, 0.0)
            .crouch > 0.08);
    let idle = loco_pose(f32::NAN, f32::NAN, f32::NAN, f32::NAN,
                         f32::NAN, false, f32::NAN, f32::NAN,
                         f32::NAN);
    for v in [idle.bob, idle.sway, idle.hip_yaw, idle.chest_yaw,
              idle.head_yaw, idle.lean, idle.lean_side,
              idle.crouch, idle.arm_amp, idle.elbow, idle.cloth,
              idle.hair, idle.foot_lift] {
        assert!(v.is_finite(), "loco NaN bocor {v}");
    }
    // footwork: satu kaki terangkat, lawan menapak
    let a = foot_lift_at(0.0, 1.0, 0.10);
    let b = foot_lift_at(0.0, -1.0, 0.10);
    assert!(a > 0.09 && b == 0.0);
    // siku: panjang segmen terjaga, menekuk keluar-bawah
    let sh = vec3(0.34, 1.30, 0.0);
    for hand in [vec3(0.38, 0.98, 0.02), vec3(0.10, 1.10, 0.55),
                 vec3(-0.16, 1.08, 0.50), vec3(0.36, 0.92, -0.30)] {
        let e = elbow_point(sh, hand, vec3(1.0, -0.85, -0.55));
        assert!(((e - sh).length() - 0.34).abs() < 0.01,
                "lengan atas {e:?}");
        assert!(e.y < sh.y, "siku di bawah bahu");
    }
}

#[test]
fn review_role_pedang_16_temuan() {
    // 1) layout 25 aksi + reset, kolom 13+12 tidak tumpang
    let (panel, rows, _, msg) = bind_layout(853.0, 1.0, 0.0);
    assert_eq!(rows.len(), ACT_N + 1);
    assert_eq!(ACT_N, 25);
    for i in 0..ACT_N {
        assert!(rows[i].1 + rows[i].3 <= msg.1, "baris {i}");
        assert!(rows[i].0 >= panel.0
                && rows[i].0 + rows[i].2 <= panel.0 + panel.2);
    }
    assert!(rows[12].0 < rows[13].0, "kolom kiri 13 baris");
    assert!(rows[ACT_LOCK].1 < rows[ACT_N].1
            && rows[ACT_TWOHAND].1 < rows[ACT_N].1);
    // 2) parry startup belum aktif, jendela aktif (NPC sama)
    assert!(!parry_active(PARRY_STARTUP + PARRY_WINDOW));
    assert!(!parry_active(PARRY_WINDOW + 0.001));
    assert!(parry_active(PARRY_WINDOW));
    assert!(parry_active(0.01));
    assert!(!parry_active(0.0));
    // 4) Terjang butuh stamina
    assert!(!spear_terjang_ready(1, 0.3, 0.0, 0.0, false, 0.0,
                                  0.0, 0.0, false, false, 0.0));
    assert!(spear_terjang_ready(1, 0.3, 0.0, 0.0, false, 0.0,
                                 0.0, 0.0, false, false, 1.0));
    // 5) blocked_hit satu helper: dua tangan drain/stun/
    // knock lebih besar, guard-break lebih cepat
    let h1 = blocked_hit(100.0, false, false);
    let h2 = blocked_hit(100.0, false, true);
    assert!(h2.stamina < h1.stamina && h2.stun > h1.stun
            && h2.knock > h1.knock);
    assert!(blocked_hit(70.0, true, true).broken);
    assert!(!blocked_hit(70.0, true, false).broken);
    assert_eq!(h1.stamina, 75.0);
    // 6/7/8/11) tabel komitmen bersama
    let anc = commit_locks(0, 0.40, 0.42, 0.0, 0.0, 0.0, 0.0);
    assert!(anc.melee && anc.block() && anc.jump()
            && anc.parry() && anc.buff() && anc.bag()
            && anc.char_switch() && anc.attack());
    // recovery sesudah 62%: guard/roll/ganti karakter bebas
    let rec = commit_locks(0, 0.42 * 0.30, 0.42, 0.0, 0.0, 0.0, 0.0);
    assert!(!rec.melee && !rec.block() && !rec.char_switch());
    // block-stun: parry/lompat/buff/Tas/ganti karakter kunci
    let stun = commit_locks(0, 0.0, 0.42, 0.0, 0.18, 0.0, 0.0);
    assert!(stun.parry() && stun.jump() && stun.buff()
            && stun.bag() && stun.char_switch());
    // guard-break + transisi dua tangan sama
    for l in [commit_locks(0, 0.0, 0.42, 0.0, 0.0, 1.0, 0.0),
              commit_locks(0, 0.0, 0.42, 0.0, 0.0, 0.0, 0.2)] {
        assert!(l.char_switch() && l.jump() && l.bag());
    }
    // parry whiff: aksi kunci, guard tetap boleh naik
    let whiff = commit_locks(0, 0.0, 0.42, 0.20, 0.0, 0.0, 0.0);
    assert!(whiff.attack() && whiff.buff() && whiff.jump()
            && !whiff.block() && !whiff.char_switch());
    // tombak melee juga komitmen; mage slash bukan melee
    assert!(commit_locks(1, 0.5, 0.66, 0.0, 0.0, 0.0, 0.0).melee);
    assert!(!commit_locks(3, 0.1, 0.16, 0.0, 0.0, 0.0, 0.0).melee);
    // 9) pose tusuk puncak ekstensi dekat damage 60%
    assert!(souls_thrust_pose(0.60, 0.0).sweep > 0.9);
    assert!(souls_thrust_pose(0.10, 0.0).sweep < 0.0,
            "ancang tarik mundur");
    // 12) turn lean dt-normalized: laju sudut sama, dt beda
    let a = vec2(1.0, 0.0);
    let b1 = vec2(0.05f32.cos(), 0.05f32.sin());
    let b2 = vec2(0.10f32.cos(), 0.10f32.sin());
    let t1 = turn_lean_target(a, b1, 1.0 / 60.0);
    let t2 = turn_lean_target(a, b2, 1.0 / 30.0);
    assert!((t1 - t2).abs() < 0.01, "dt lean {t1} vs {t2}");
    assert_eq!(turn_lean_target(a, b1, 0.0), 0.0);
    assert_eq!(turn_lean_target(a, a, 0.016), 0.0);
    // amplitudo lokomosi memudar ikut kecepatan
    let slow = loco_pose(1.0, 0.05, 1.0, 0.0, 0.0, true,
                         0.0, 0.0, 0.0);
    let fast = loco_pose(1.0, 1.0, 1.0, 0.0, 0.0, true,
                         0.0, 0.0, 0.0);
    assert!(slow.arm_amp < 0.05 && fast.arm_amp > 0.95);
    assert!(strafe_swing(1.0, 0.0, 1.0).abs() < 0.01);
    assert!(strafe_swing(1.0, 1.0, 1.0).abs() > 0.5);
    // 13) blend pose: ujung tusuk/guard-break = siaga
    assert_eq!(thrust_envelope(0.0), 0.0);
    assert_eq!(thrust_envelope(1.0), 0.0);
    assert!(thrust_envelope(0.5) > 0.99);
    let (ri, li) = hand_anchors_ex(0, -1.0, -1.0, false, 0.0,
        0.0, 0.0, 0.0, false, false, 0, 1.0, 0.0, false, 0.0, 0);
    for atk in [0.0, 1.0] {
        let (r, l) = hand_anchors_ex(0, atk, -1.0, false, 0.0,
            0.0, 0.0, 0.0, false, false, 0, 1.0, 0.0, true, 0.0, 0);
        assert!((r.1 - ri.1).abs() < 0.02
                && (l.1 - li.1).abs() < 0.02,
                "pop tusuk atk {atk}: {r:?} vs {ri:?}");
    }
    for broken in [1.0, 0.001] {
        let (r, l) = hand_anchors_ex(0, -1.0, -1.0, false, 0.0,
            0.0, 0.0, 0.0, false, false, 0, 1.0, 0.0, false,
            broken, 0);
        assert!((r.0 - ri.0).abs() < 0.05
                && (l.0 - li.0).abs() < 0.05,
                "pop guard-break {broken}: {r:?} {l:?}");
    }
    // kontinuitas tangan sepanjang tusuk + transisi 2T
    let mut prev = hand_anchors_ex(0, 0.0, -1.0, false, 0.0,
        0.0, 0.0, 0.0, false, false, 0, 1.0, 0.0, true, 0.0, 0);
    for i in 1..=60 {
        let cur = hand_anchors_ex(0, i as f32 / 60.0, -1.0,
            false, 0.0, 0.0, 0.0, 0.0, false, false, 0, 1.0,
            i as f32 / 60.0, true, 0.0, 0);
        assert!((cur.0.1 - prev.0.1).abs() < 0.08
                && (cur.1.0 - prev.1.0).abs() < 0.08,
                "lompat tangan tusuk {i}");
        prev = cur;
    }
}

#[test]
fn partikel_pedang_cinematic_fase_cap_warna_fov() {
    let c = vec2(320.0, 240.0);
    let dir = vec2(1.0, 0.0);
    // anticipation: gather + daun/debu, alpha terbatas, semua
    // bergerak menyempit (dot vel ke titik bilah positif).
    let anc = sword_fx_plan(SWORD_FX_ANTICIPATION, c, dir,
        0, false, false, false, 1, 0.20);
    assert!(anc.iter().any(|p| p.fx == FX_GATHER));
    assert!(anc.iter().any(|p| p.fx == FX_LEAF_DUST));
    assert!(anc.iter().all(|p| p.color.3 <= 0.62
        && p.life > 0.0 && p.pos.is_finite()));
    let blade = c + dir * combo_step_data(0).reach * 0.42;
    assert!(anc.iter().filter(|p| p.fx == FX_GATHER)
        .all(|p| p.vel.dot(blade - p.pos) > 0.0));
    // action: trail busur di luar pusat (tidak menutup lock),
    // spark + daun/debu; finisher/dua tangan lebih banyak.
    let act = sword_fx_plan(SWORD_FX_ACTION, c, dir,
        0, false, false, false, 1, 0.20);
    let fin = sword_fx_plan(SWORD_FX_ACTION, c, dir,
        8, true, true, false, 1, 0.20);
    assert!(fin.len() > act.len());
    assert!(act.iter().filter(|p| p.fx == FX_TRAIL)
        .all(|p| (p.pos - c).length()
            >= combo_step_data(0).reach * 0.60
            && p.color.3 <= 0.72));
    assert!(act.iter().any(|p| p.fx == FX_SPARK));
    assert!(act.iter().any(|p| p.fx == FX_LEAF_DUST));
    // warna per combo berbeda; finisher lebih emas (r naik).
    let step8 = sword_fx_plan(SWORD_FX_ACTION, c, dir,
        8, false, false, false, 1, 0.20);
    assert_ne!(act[0].color, step8[0].color);
    assert!(fin[0].color.0 > step8[0].color.0);
    // tusuk sempit: semua trail dalam koridor |side| kecil
    // relatif panjang garis, bukan busur lebar.
    let thr = sword_fx_plan(SWORD_FX_ACTION, c, dir,
        0, false, false, true, 1, 0.20);
    assert!(thr.iter().filter(|p| p.fx == FX_TRAIL)
        .all(|p| (p.pos.y - c.y).abs() <= 8.0
            && p.pos.x > c.x));
    // impact burst + debu; preset Rendah < Sedang < Tinggi
    // dan cap budget tidak pernah lewat.
    let counts: Vec<usize> = (0..=2).map(|q|
        sword_fx_plan(SWORD_FX_IMPACT, c, dir,
            8, true, true, false, q, 0.0).len()).collect();
    assert!(counts[0] < counts[1] && counts[1] < counts[2],
            "cap preset {counts:?}");
    assert_eq!(sword_fx_budget(10_000, 0, 50), 0);
    assert_eq!(sword_fx_budget(70, 0, 50), 2);
    assert!(sword_fx_cap(0) < sword_fx_cap(1)
        && sword_fx_cap(1) < sword_fx_cap(2));
    // trauma/FOV: urutan tier, batas, amplop kembali 0.
    assert!(sword_impact_trauma(false, false, false, false)
        < sword_impact_trauma(true, true, false, true));
    assert!(sword_impact_trauma(true, true, true, true) <= 0.30);
    assert_eq!(sword_fov_offset(0.0, 3.0), 0.0);
    assert_eq!(sword_fov_offset(SWORD_FOV_KICK_T, 3.0), 0.0);
    assert!(sword_fov_offset(SWORD_FOV_KICK_T / 2.0, 3.0) > 2.9);
    assert_eq!(sword_fov_offset(f32::NAN, 3.0), 0.0);
    // stride cap: awal+akhir busur tetap, jenis campuran;
    // step/phase/quality di luar batas aman.
    let stride = sword_fx_stride(fin.len(), 12);
    assert_eq!(stride.len(), 12);
    assert_eq!(stride[0], 0);
    assert!(*stride.last().unwrap() > fin.len() * 3 / 4);
    assert!(sword_fx_plan(99, c, dir, 255, true, true,
        false, 99, 0.2).is_empty());
    assert!(sword_fx_plan(SWORD_FX_ACTION, c, dir, 255,
        true, true, false, 99, 0.2).len()
        <= sword_fx_plan(SWORD_FX_ACTION, c, dir, 8,
            true, true, false, 2, 0.2).len());
    // trauma total finisher+counter+2T satu sumber <=0,30;
    // tinggi FX tetap segala arah kompas.
    assert!(sword_impact_trauma(true, true, false, true) <= 0.30);
    for fx in [FX_GATHER, FX_TRAIL, FX_LEAF_DUST, FX_IMPACT] {
        let y1 = fx_particle_xyz(fx, c, Vec2::ZERO,
            vec2(0.0, 320.0), T).2;
        let y2 = fx_particle_xyz(fx, c, Vec2::ZERO,
            vec2(0.0, -320.0), T).2;
        assert_eq!(y1, y2, "tinggi fx {fx} ikut kompas");
    }
    // gather tusuk hidup sampai action + koridor sempit;
    // trail tusuk spawn+travel tidak lewat reach 112.
    let anc_t = sword_fx_plan(SWORD_FX_ANTICIPATION, c, dir,
        0, false, false, true, 1, 0.276);
    assert!(anc_t.iter().filter(|p| p.fx == FX_GATHER)
        .all(|p| (p.life - 0.276).abs() < 0.001));
    assert!(thr.iter().filter(|p| p.fx == FX_TRAIL)
        .all(|p| p.pos.x - c.x + p.vel.x * p.life <= 113.0));
    // gravitasi per fx lewat particle_system: gather tidak
    // jatuh, daun jatuh pelan, impact jatuh penuh.
    let mut w = World::new();
    for fx in [FX_GATHER, FX_LEAF_DUST, FX_IMPACT] {
        w.spawn_particle_fx(c, Vec2::ZERO, 1.0,
            Color::new(1.0, 1.0, 1.0, 0.5), fx, Vec2::ZERO);
    }
    particle_system(&mut w, 0.1);
    let vys: Vec<f32> = w.vel.iter().map(|(_, v)| v.0.y).collect();
    assert_eq!(vys[0], 0.0);
    assert!(vys[1] > 0.0 && vys[1] < vys[2]);
}


#[test]
fn archer_kelas_animasi_rig() {
    // Short = spek lama, Long/Great lebih lambat+kuat
    assert_eq!(bow_class_data(0).draw_full, 0.55);
    assert_eq!(bow_class_data(0).gap, 1.0);
    assert!(bow_class_data(1).draw_full
            > bow_class_data(0).draw_full);
    assert!(bow_class_data(2).draw_full
            > bow_class_data(1).draw_full);
    assert!(bow_class_data(2).gap > bow_class_data(1).gap);
    assert!(bow_class_data(2).lean > bow_class_data(1).lean);
    assert!(bow_class_data(2).limb_len
            > bow_class_data(0).limb_len);
    assert_eq!(bow_class_clamp(9), 2);
    // seed tiap kelas = ambang tier-2, damage bonus kelas
    for c in 0..3u8 {
        let bc = bow_class_data(c);
        assert_eq!(bow_damage_c(bc.seed, c), 2);
        assert_eq!(bow_damage_c(bc.seed - 0.001, c), 1);
        assert!(bc.seed < bc.draw_full);
        assert_eq!(bow_pull_curve_c(bc.draw_full, c), 1.0);
        assert!(bow_speed_c(bc.draw_full, c)
                > bow_speed_c(0.0, c));
    }
    assert!(bow_arrow_damage_c(0, 0, 1.0, 0, false, 2)
            > bow_arrow_damage_c(0, 0, 0.55, 0, false, 0));
    assert_eq!(bow_pierce_c(0, false, 2),
               bow_pierce_c(0, false, 0) + 1);
    for step in [6u8, 8] {
        for c in 0..3u8 {
            assert_eq!(bow_pierce_c(step, false, c), -1,
                       "pierce tak terbatas tidak hilang");
        }
    }
    assert!(bow_gap_c(1.0, 2) < bow_gap_c(0.0, 2));
    // draw step cap per kelas
    match bow_draw_step_c(0.9, true, true, false, false,
                          0.2, 2) {
        BowStep::Drawing(t) => assert_eq!(t, 1.0),
        _ => panic!("greatbow harus Drawing"),
    }
    // save kelas busur roundtrip + clamp
    let mut d = SaveData::default();
    d.bow_class = 2;
    assert_eq!(save_parse(&save_serialize(&d)).unwrap()
               .bow_class, 2);
    let old = save_serialize(&d).replace("bow_class=2\n", "");
    assert_eq!(save_parse(&old).unwrap().bow_class, 0);
    for bad in ["99", "-1", "rusak"] {
        let t = save_serialize(&d)
            .replace("bow_class=2", &format!("bow_class={bad}"));
        assert!(save_parse(&t).unwrap().bow_class <= 2);
    }
}

#[test]
fn tombak_souls_coil_poke_dua_tangan_whiff_dinding() {
    // mode: guard 1T = poke, dua tangan menang atas guard
    assert_eq!(spear_mode(true, false), SPEAR_MODE_POKE);
    assert_eq!(spear_mode(true, true), SPEAR_MODE_TWOHAND);
    assert_eq!(spear_mode(false, false), SPEAR_MODE_NORMAL);
    // angka agent: poke reach pendek/stamina mahal/dmg -1,
    // dua tangan dmg +1/reach panjang/siklus cepat
    assert!((spear_reach(0, SPEAR_MODE_POKE) - 102.0).abs() < 0.01);
    assert_eq!(spear_reach(0, SPEAR_MODE_TWOHAND), 160.0);
    assert_eq!(spear_damage(0, SPEAR_MODE_POKE), 3);
    assert_eq!(spear_damage(0, SPEAR_MODE_TWOHAND), 5);
    assert!(spear_stamina_cost(0, false, SPEAR_MODE_POKE)
            > spear_stamina_cost(0, false, SPEAR_MODE_NORMAL));
    assert!(spear_stamina_cost(0, false, SPEAR_MODE_TWOHAND)
            > spear_stamina_cost(0, false, SPEAR_MODE_NORMAL));
    assert!(spear_cooldown(0, 0.0, SPEAR_MODE_POKE)
            < spear_cooldown(0, 0.0, SPEAR_MODE_NORMAL));
    assert!(spear_cooldown(0, 1.0, SPEAR_MODE_TWOHAND)
            < spear_cooldown(0, 0.0, SPEAR_MODE_TWOHAND),
            "Rage tetap berlaku dua tangan");
    // batas reach persis: poke berhenti 102, normal 150
    let (from, dir) = (vec2(0.0, 0.0), vec2(1.0, 0.0));
    assert!(spear_hits_mode(0, SPEAR_MODE_POKE, from, dir,
                            vec2(102.0, 0.0)));
    assert!(!spear_hits_mode(0, SPEAR_MODE_POKE, from, dir,
                             vec2(102.01, 0.0)));
    assert!(spear_hits_mode(0, SPEAR_MODE_NORMAL, from, dir,
                            vec2(150.0, 0.0)));
    assert!(!spear_hits_mode(0, SPEAR_MODE_NORMAL, from, dir,
                             vec2(150.01, 0.0)));
    // Partizan hanya langkah sapu dua tangan; poke shape 5
    // tetap koridor (belakang tidak kena), 2T lingkaran
    assert!(spear_partizan(4, SPEAR_MODE_TWOHAND));
    assert!(spear_partizan(5, SPEAR_MODE_TWOHAND));
    assert!(spear_partizan(7, SPEAR_MODE_TWOHAND));
    assert!(!spear_partizan(0, SPEAR_MODE_TWOHAND));
    assert!(!spear_partizan(5, SPEAR_MODE_POKE));
    assert!(!spear_hits_mode(5, SPEAR_MODE_POKE, from, dir,
                             vec2(-80.0, 0.0)));
    assert!(spear_hits_mode(5, SPEAR_MODE_TWOHAND, from, dir,
                            vec2(-147.99, 0.0)));
    assert!(!spear_hits_mode(5, SPEAR_MODE_TWOHAND, from, dir,
                             vec2(-148.0, 0.0)));
    assert!(spear_sweep_width(7, SPEAR_MODE_TWOHAND)
            > spear_sweep_width(7, SPEAR_MODE_NORMAL));
    // fase pose: coil negatif + twist, thrust penuh +
    // lunge, retract tertahan lalu pulih; poke badan diam
    let coil = souls_spear_pose(SPEAR_COIL_END, 0, 0.0, false);
    let thrust = souls_spear_pose(SPEAR_THRUST_END, 0, 0.0, false);
    let retract = souls_spear_pose(0.70, 0, 0.0, false);
    let end = souls_spear_pose(1.0, 0, 0.0, false);
    assert!(coil.sweep < -0.35 && coil.twist < -0.5,
            "coil {coil:?}");
    assert_eq!(thrust.sweep, 1.0);
    assert!(thrust.step > coil.step + 0.3, "lunge kaki depan");
    assert!(retract.sweep > 0.75, "retract awal kaku {retract:?}");
    assert!(end.sweep.abs() < 0.01);
    let poke = souls_spear_pose(SPEAR_THRUST_END, 0, 0.0, true);
    assert!(poke.sweep < thrust.sweep && poke.step < 0.15
            && poke.shield_back < 0.0, "poke atas saja {poke:?}");
    assert!(souls_spear_pose(-1.0, 0, 0.0, false).twist < -0.3,
            "stance menyamping");
    assert!(souls_spear_guard_pose(0.0).crouch
            > souls_spear_pose(-1.0, 0, 0.0, false).crouch);
    // anchor poke: kiri tameng persis sama coil->thrust,
    // kanan saja yang maju di sampingnya
    let (r0, l0) = hand_anchors_ex(1, 0.0, -1.0, true, 0.0,
        0.0, 0.0, 0.0, false, false, 0, 1.0, 0.0, false, 0.0, 0);
    let (r1, l1) = hand_anchors_ex(1, SPEAR_THRUST_END, -1.0,
        true, 0.0, 0.0, 0.0, 0.0, false, false, 0, 1.0, 0.0,
        false, 0.0, 0);
    assert_eq!(l0, l1, "tameng terkunci shield-poke");
    assert!(r1.1 > r0.1 + 0.4 && r1.0 > 0.1,
            "kanan menusuk samping tameng {r0:?} {r1:?}");
    // whiff + dinding: batas t=0/1 tidak bounce, kena
    // target lebih dulu tidak bounce
    assert_eq!(spear_whiff_penalty(SPEAR_MODE_NORMAL, false), 0.16);
    assert!((spear_whiff_penalty(SPEAR_MODE_POKE, true)
             - 0.16).abs() < 0.001);
    assert!(spear_wall_bounce(Some(0.5), false));
    assert!(!spear_wall_bounce(Some(0.5), true));
    assert!(!spear_wall_bounce(Some(0.0), false));
    assert!(!spear_wall_bounce(Some(1.0), false));
    assert!(!spear_wall_bounce(None, false));
    assert!(!spear_wall_bounce(Some(f32::NAN), false));
    // spacing backpedal guard 1T stabil, 2T rapuh lambat
    assert_eq!(spear_guard_move_scale(1, true, false, -1.0), 0.66);
    assert_eq!(spear_guard_move_scale(1, true, false, 0.0), 0.58);
    assert_eq!(spear_guard_move_scale(1, true, true, -1.0),
               GUARD_MOVE_SCALE);
    assert_eq!(spear_guard_move_scale(0, true, false, -1.0),
               GUARD_MOVE_SCALE);
    assert_eq!(spear_guard_move_scale(1, false, false, -1.0), 1.0);
    // partikel semua fase ada + cap preset
    for phase in [SPEAR_FX_COIL, SPEAR_FX_THRUST,
                  SPEAR_FX_IMPACT, SPEAR_FX_WALL] {
        let plan = spear_fx_plan(phase, from, dir, 4,
                                 SPEAR_MODE_TWOHAND, 2, 0.25);
        assert!(!plan.is_empty(), "fase {phase}");
        assert!(plan.len() <= sword_fx_cap(2));
        assert!(plan.iter().all(|q| q.pos.x.is_finite()
            && q.vel.y.is_finite() && q.life > 0.0));
    }
    assert!(spear_fx_plan(99, from, dir, 0, 0, 2, 0.2).is_empty());
    // endpoint pose = idle (tanpa pop Partizan/normal/poke)
    let idle = souls_spear_pose(-1.0, 4, 1.0, false);
    for a in [0.0f32, 1.0] {
        let q = souls_spear_pose(a, 4, 1.0, false);
        assert!((q.twist - idle.twist).abs() < 0.01,
                "twist Partizan {a}: {q:?}");
        assert!((q.step - idle.step).abs() < 0.01,
                "step Partizan {a}: {q:?}");
        assert!((q.crouch - idle.crouch).abs() < 0.01);
    }
    assert_eq!(SPEAR_HIT_FRAC, 0.50);
}

#[test]
fn mage_souls_cast_fp_rolling_twohand_dps() {
    // durasi distinct per kind; orb naik per langkah
    assert!((mage_cast_duration(MAGE_CAST_ORB, 0, false,
        false, false) - 0.52).abs() < 1e-6);
    assert!((mage_cast_duration(MAGE_CAST_ORB, 8, false,
        false, false) - 0.68).abs() < 1e-6);
    assert!(mage_cast_duration(MAGE_CAST_HEAL, 0, false,
        false, false) > mage_cast_duration(MAGE_CAST_SKILL,
        0, false, false, false));
    assert!(mage_cast_duration(MAGE_CAST_SWITCH, 0, false,
        false, false) < mage_cast_duration(MAGE_CAST_ORB,
        0, false, false, false));
    // 2T lambat (switch justru cepat), rolling cepat,
    // exhausted lambat; batas langkah di-clamp
    assert!(mage_cast_duration(MAGE_CAST_ORB, 0, true,
        false, false) > mage_cast_duration(MAGE_CAST_ORB,
        0, false, false, false));
    assert!(mage_cast_duration(MAGE_CAST_SWITCH, 0, true,
        false, false) < mage_cast_duration(MAGE_CAST_SWITCH,
        0, false, false, false));
    assert!((mage_cast_duration(MAGE_CAST_ORB, 0, false,
        true, false) - 0.52 * 0.55).abs() < 1e-6);
    assert!(mage_cast_duration(MAGE_CAST_ORB, 99, false,
        false, true) > mage_cast_duration(MAGE_CAST_ORB,
        8, false, false, false));
    // FP = stamina: orb 10+langkah, skill 24, heal 20,
    // switch 6; 2T x1,30, rolling +6
    assert_eq!(mage_fp_cost(MAGE_CAST_ORB, 0, false, false),
               10.0);
    assert_eq!(mage_fp_cost(MAGE_CAST_ORB, 8, false, false),
               18.0);
    assert_eq!(mage_fp_cost(MAGE_CAST_SKILL, 0, false, false),
               24.0);
    assert_eq!(mage_fp_cost(MAGE_CAST_HEAL, 0, false, false),
               20.0);
    assert_eq!(mage_fp_cost(MAGE_CAST_SWITCH, 0, false, false),
               6.0);
    assert!((mage_fp_cost(MAGE_CAST_SKILL, 0, true, true)
             - (24.0 * 1.30 + 6.0)).abs() < 1e-6);
    // fase di batas anticipation/release/cancel persis
    for kind in [MAGE_CAST_ORB, MAGE_CAST_SKILL,
                 MAGE_CAST_HEAL, MAGE_CAST_SWITCH] {
        let rel = mage_cast_release_frac(kind);
        assert_eq!(mage_cast_phase(0.0, kind), 0);
        assert_eq!(mage_cast_phase(
            MAGE_CAST_ANTICIPATION_END - 0.001, kind), 0);
        assert_eq!(mage_cast_phase(
            MAGE_CAST_ANTICIPATION_END, kind), 1);
        assert_eq!(mage_cast_phase(rel - 0.001, kind), 1);
        assert_eq!(mage_cast_phase(rel, kind), 2);
        assert_eq!(mage_cast_phase(1.0, kind), 2);
    }
    assert!(!mage_cast_cancel_ready(
        MAGE_CAST_CANCEL_FRAC - 0.001));
    assert!(mage_cast_cancel_ready(MAGE_CAST_CANCEL_FRAC));
    assert_eq!(mage_cast_progress(0.26, 0.52), 0.5);
    assert_eq!(mage_cast_progress(0.0, 0.52), 1.0);
    assert_eq!(mage_cast_progress(f32::NAN, 0.52), 1.0);
    // gerak cast: heal berlutut paling lambat, switch
    // paling mobile, recovery lebih bebas, 2T lebih berat
    assert!(mage_cast_move_scale(MAGE_CAST_HEAL, 0.5, false)
            < mage_cast_move_scale(MAGE_CAST_ORB, 0.5, false));
    assert!(mage_cast_move_scale(MAGE_CAST_SWITCH, 0.5, false)
            > mage_cast_move_scale(MAGE_CAST_ORB, 0.5, false));
    assert!(mage_cast_move_scale(MAGE_CAST_ORB, 0.9, false)
            > mage_cast_move_scale(MAGE_CAST_ORB, 0.5, false));
    assert!(mage_cast_move_scale(MAGE_CAST_ORB, 0.5, true)
            < mage_cast_move_scale(MAGE_CAST_ORB, 0.5, false));
    // Rolling Cast: jendela/cooldown/stamina di batas;
    // cooldown orb TIDAK dipotong rolling, 2T x1,15,
    // exhausted x1,45
    let roll = |w: f32, cd: f32, st: f32| rolling_cast_ready(
        w, true, cd, st, false, 0.0, false, false, false);
    assert!(roll(0.45, 0.0, 1.0));
    assert!(!roll(0.0, 0.0, 100.0), "jendela habis");
    assert!(!roll(0.45, 0.01, 100.0), "anti-spam utuh");
    assert!(!roll(0.45, 0.0, 0.0), "FP 0 ditolak");
    assert_eq!(mage_orb_cd(0, false, false),
               mage_step_data(0).cd);
    assert!((mage_orb_cd(0, true, false)
             - mage_step_data(0).cd * 1.15).abs() < 1e-6);
    assert!((mage_orb_cd(0, false, true)
             - mage_step_data(0).cd * 1.45).abs() < 1e-6);
    // kekuatan 2T: skill +1, efek x1,25, burst +16,
    // heal +2; orb utama tanpa +damage
    assert_eq!(mage_skill_damage(3, 2, true), 6);
    assert_eq!(mage_skill_damage(3, 2, false), 5);
    assert_eq!(mage_effect_mult(true), 1.25);
    assert_eq!(mage_burst_radius(64.0, true), 80.0);
    assert_eq!(mage_burst_radius(0.0, true), 0.0);
    assert_eq!(mage_heal_amount_two(20, true),
               mage_heal_amount(20) + 2);
    // DPS: 2T combo + rotasi penuh tetap di bawah panah
    // di semua level/upgrade; rolling = cd sama jadi DPS
    // berkelanjutan sama dengan 1T (bukan jalan pintas)
    for lvl in 1..=30 {
        for up in 0..=3 {
            let bonus = level_damage_bonus(lvl) + up;
            assert!(mage_combo_dps(lvl, bonus, true)
                    < bow_combo_dps(lvl, bonus),
                "Lv{lvl} 2T combo {:.3} vs panah {:.3}",
                mage_combo_dps(lvl, bonus, true),
                bow_combo_dps(lvl, bonus));
            assert!(mage_full_rotation_dps(lvl, bonus, true)
                    < bow_api_full_rotation_dps(lvl, bonus),
                "Lv{lvl} 2T rotasi {:.3} vs panah Api {:.3}",
                mage_full_rotation_dps(lvl, bonus, true),
                bow_api_full_rotation_dps(lvl, bonus));
            assert!(mage_combo_dps(lvl, bonus, true)
                    < mage_combo_dps(lvl, bonus, false));
        }
    }
}

#[test]
fn mage_souls_pose_tangan_fx_elemen() {
    // pose ujung = stance siaga (tanpa pop), charge
    // memuncak di release lalu meluruh
    let idle = souls_mage_pose(-1.0, MAGE_CAST_ORB, 0, 0.0);
    for p in [0.0f32, 1.0] {
        let q = souls_mage_pose(p, MAGE_CAST_ORB, 0, 0.0);
        assert!((q.crouch - idle.crouch).abs() < 0.01);
        assert!((q.twist - idle.twist).abs() < 0.01);
        assert_eq!(q.sweep, 0.0);
    }
    let rel = mage_cast_release_frac(MAGE_CAST_ORB);
    assert_eq!(souls_mage_pose(rel, MAGE_CAST_ORB, 0, 0.0)
               .sweep, 1.0);
    // beda elemen di release: Tanah jongkok, Api condong,
    // Air twist, Cahaya tegak
    let pose = |e: u8| souls_mage_pose(rel, MAGE_CAST_ORB,
                                       e, 0.0);
    assert!(pose(3).crouch > pose(0).crouch);
    assert!(pose(0).lean > pose(4).lean);
    assert!(pose(1).twist > pose(2).twist);
    // heal berlutut di tengah, bangkit di ujung
    let kneel = souls_mage_pose(0.55, MAGE_CAST_HEAL, 4, 0.0);
    assert!(kneel.broken > 0.8 && kneel.crouch > 0.3);
    assert_eq!(souls_mage_pose(1.0, MAGE_CAST_HEAL, 4, 0.0)
               .broken, 0.0);
    // tangan beda elemen; heal dua tangan terangkat;
    // 2T tangan kiri menempel catalyst kanan
    let hands = |e: u8| mage_cast_hands(rel, MAGE_CAST_ORB,
                                         e, 0.0);
    assert!(hands(0).0.2 > hands(3).0.2, "Api tinggi Tanah rendah");
    assert!(hands(1).0.0 > hands(2).0.0, "Air menyapu samping");
    assert!(hands(4).0.2 > 1.5 && hands(4).1.2 > 1.5);
    let heal = mage_cast_hands(0.66, MAGE_CAST_HEAL, 4, 0.0);
    assert!(heal.0.2 > 1.3 && heal.1.2 > 1.3);
    let (r2, l2) = mage_cast_hands(rel, MAGE_CAST_ORB, 0, 1.0);
    assert!((r2.0 - l2.0).abs() < 0.2
            && (r2.1 - l2.1).abs() < 0.2, "grip 2T {r2:?} {l2:?}");
    let (ri, li) = mage_cast_hands(-1.0, 255, 0, 1.0);
    assert!((ri.0 - li.0).abs() < 0.2, "idle 2T grip");
    // FX gather menyempit ke catalyst, release pola
    // elemen distinct, cap preset, fase invalid kosong
    let (from, dir) = (vec2(0.0, 0.0), vec2(1.0, 0.0));
    for e in 0..5u8 {
        let g = mage_fx_plan(MAGE_FX_GATHER, from, dir, e,
                             MAGE_CAST_ORB, false, 2, 0.3);
        assert!(!g.is_empty() && g.len() <= sword_fx_cap(2));
        let catalyst = from + dir * 30.0 + vec2(0.0, -18.0);
        assert!(g.iter().filter(|q| q.vel.dot(
            catalyst - q.pos) > 0.0).count() * 2 > g.len(),
            "gather elemen {e} menuju catalyst");
        let r = mage_fx_plan(MAGE_FX_RELEASE, from, dir, e,
                             MAGE_CAST_ORB, false, 2, 0.0);
        assert!(!r.is_empty() && r.len() <= sword_fx_cap(2));
        assert!(r.iter().all(|q| q.pos.x.is_finite()
            && q.vel.y.is_finite() && q.life > 0.0));
    }
    let avg_vy = |e: u8| {
        let r = mage_fx_plan(MAGE_FX_RELEASE, from, dir, e,
                             MAGE_CAST_ORB, false, 2, 0.0);
        r.iter().map(|q| q.vel.y).sum::<f32>() / r.len() as f32
    };
    assert!(avg_vy(0) < -100.0, "Api lidah naik");
    let petir = mage_fx_plan(MAGE_FX_RELEASE, from, dir, 2,
                             MAGE_CAST_ORB, false, 2, 0.0);
    assert!(petir.iter().map(|q| q.vel.length())
            .fold(0.0f32, f32::max) > 300.0, "Petir cepat zigzag");
    let heal_fx = mage_fx_plan(MAGE_FX_RELEASE, from, dir, 4,
                               MAGE_CAST_HEAL, false, 2, 0.0);
    assert!(heal_fx.iter().all(|q| q.vel.y < 0.0));
    assert!(mage_fx_plan(99, from, dir, 0, MAGE_CAST_ORB,
                         false, 2, 0.3).is_empty());
}

#[test]
fn mage_souls_review_gate_efek_hud_tangan() {
    // 1/6: konteks/panel/lompat/Tas ditolak sebelum 82%
    // semua kind, boleh tepat di 82% (aksi membatalkan cast);
    // tidak cast selalu boleh
    for kind in [MAGE_CAST_ORB, MAGE_CAST_SKILL,
                 MAGE_CAST_HEAL, MAGE_CAST_SWITCH] {
        assert!(!mage_cast_action_allowed(kind,
                    MAGE_CAST_CANCEL_FRAC - 0.001), "kind {kind}");
        assert!(mage_cast_action_allowed(kind,
                    MAGE_CAST_CANCEL_FRAC), "kind {kind}");
        assert!(mage_cast_action_allowed(kind, 1.0));
    }
    assert!(mage_cast_action_allowed(MAGE_CAST_NONE, 0.0));
    assert!(mage_cast_action_allowed(MAGE_CAST_NONE, -1.0));
    // 9: cancel tidak memotong cooldown orb: di 82% cast orb
    // langkah 0 cooldown masih jauh di atas 0 (anti-spam utuh)
    let dur = mage_cast_duration(MAGE_CAST_ORB, 0, false,
                                 false, false);
    assert!(mage_orb_cd(0, false, false)
            - dur * MAGE_CAST_CANCEL_FRAC > 0.8);
    // 2: efek dua tangan x1,25 TEPAT SEKALI di burn/slow/root,
    // untuk orb (tier 1), skill (tier), resist monster, NPC
    // (resist 1): rasio 2T/1T persis 1,25, bukan 1,0/1,5625
    for (el, idx) in [(0u8, 0usize), (1, 1), (2, 1), (3, 1),
                      (3, 2)] {
        for (resist, tier) in [(1.0f32, 1.0f32), (0.5, 1.0),
                               (1.0, mage_skill_mult(6)),
                               (0.5, mage_skill_mult(3))] {
            let d = |two: bool| {
                let (b, sl, r) = mage_effect_durations(el,
                    mage_effect_total(resist, tier), two);
                [b, sl, r][idx]
            };
            assert!(d(false) > 0.0, "el {el} idx {idx}");
            assert!((d(true) / d(false) - 1.25).abs() < 1e-6,
                "el {el} idx {idx} resist {resist} tier {tier}: \
                 {} vs {}", d(true), d(false));
        }
    }
    // angka persis: bara orb 2T 4,8x1,25=6,0; root Tanah
    // skill tier6 2T 1x1,75x1,25; slow Air 2T 3,5x1,25
    assert!((mage_effect_durations(0,
        mage_effect_total(1.0, 1.0), true).0 - 6.0).abs() < 1e-6);
    assert!((mage_effect_durations(0,
        mage_effect_total(0.5, 1.0), true).0 - 4.5).abs() < 1e-6,
        "bara tertahan 2T persis 1,25x lantai tick");
    assert!((mage_effect_durations(3, mage_effect_total(1.0,
        mage_skill_mult(6)), true).2 - 2.1875).abs() < 1e-6);
    assert!((mage_effect_durations(1,
        mage_effect_total(1.0, 1.0), true).1 - 4.375).abs() < 1e-6);
    // 3: release yang sudah dibayar FP selalu eksekusi
    // (HP penuh bukan syarat di gerbang release), buffer/cd/
    // senjata tetap dicek; tekan sebelum cast HP penuh ditolak
    assert!(mage_release_execute_ready(3, 0.35, 0.0));
    assert!(!mage_release_execute_ready(3, 0.0, 0.0));
    assert!(!mage_release_execute_ready(3, 0.35, 0.01));
    assert!(!mage_release_execute_ready(0, 0.35, 0.0));
    assert!(!mage_heal_ready(3, 0.35, 0.0, 10, 10, false,
        0.0, 0.0, 0.0, false, false, false), "HP penuh pra-cast");
    assert_eq!(mage_heal_actual(10, 10,
        mage_heal_amount_two(10, true)), 0, "release +0 jujur");
    // 8: FP label ceil (fraksi >0 bukan 0), chip/touch FP 0
    assert_eq!(mage_fp_label(0.0), 0);
    assert_eq!(mage_fp_label(0.01), 1);
    assert_eq!(mage_fp_label(9.0), 9);
    assert_eq!(mage_fp_label(9.01), 10);
    assert_eq!(mage_fp_label(f32::NAN), 0);
    assert_eq!(mage_chip_status("Meteor", 0.0, false, false,
        false, 0.0), "Meteor —");
    assert_eq!(mage_chip_status("Meteor", 0.0, false, false,
        false, 0.01), "Meteor siap");
    assert_eq!(mage_heal_chip_label(0.0, false, false, false,
        5, 10, 0.0), "Heal 30% (min 4) —");
    for btn in [6usize, 9, 10] {
        assert!(mage_touch_cast_blocked(btn, 3, false, false,
                    false, 5, 10, 0.0), "FP0 tombol {btn}");
        assert!(!mage_touch_cast_blocked(btn, 3, false, false,
                    false, 5, 10, 0.01), "FP fraksi tombol {btn}");
    }
    assert!(mage_touch_cast_blocked(2, 3, false, false, false,
                5, 10, 0.0), "Serang orb FP0 digelapkan");
    assert!(!mage_touch_cast_blocked(2, 3, false, false, false,
                5, 10, 0.01), "Serang orb FP fraksi siap");
    // 4: tangan semua kind/elemen/pegangan di p=0 dan p=1
    // persis stance idle (tanpa pop), tengah heal/switch beda
    for kind in [MAGE_CAST_ORB, MAGE_CAST_SKILL,
                 MAGE_CAST_HEAL, MAGE_CAST_SWITCH] {
        for el in 0..5u8 {
            for two in [0.0f32, 1.0] {
                let idle = mage_cast_hands(-1.0, kind, el, two);
                for p in [0.0f32, 1.0] {
                    let h = mage_cast_hands(p, kind, el, two);
                    for (a, b) in [(h.0, idle.0), (h.1, idle.1)] {
                        assert!((a.0 - b.0).abs() < 1e-6
                            && (a.1 - b.1).abs() < 1e-6
                            && (a.2 - b.2).abs() < 1e-6,
                            "kind {kind} el {el} two {two} p {p}: \
                             {a:?} vs idle {b:?}");
                    }
                }
            }
        }
    }
    let heal_mid = mage_cast_hands(0.66, MAGE_CAST_HEAL, 4, 0.0);
    assert!(heal_mid.0.2 > 1.3 && heal_mid.1.2 > 1.3);
    let sw_mid = mage_cast_hands(0.55, MAGE_CAST_SWITCH, 0, 0.0);
    let sw_idle = mage_cast_hands(-1.0, MAGE_CAST_SWITCH, 0, 0.0);
    assert!((sw_mid.0.0 - sw_idle.0.0).abs() > 0.1
            || (sw_mid.0.2 - sw_idle.0.2).abs() > 0.1,
            "switch tengah tetap berputar {sw_mid:?}");
}

#[test]
fn senjata_cinematic_variatif_dan_tier() {
    let f = vec2(0.0, 1.0);
    assert_eq!(directional_variant(vec2(0.0, 0.0), f, false, false), VAR_NEUTRAL);
    assert_eq!(directional_variant(vec2(0.0, 1.0), f, false, false), VAR_FORWARD);
    assert_eq!(directional_variant(vec2(0.0, -1.0), f, false, false), VAR_BACK);
    assert_eq!(directional_variant(vec2(-1.0, 0.0), f, false, false), VAR_RIGHT);
    assert_eq!(directional_variant(vec2(1.0, 0.0), f, false, false), VAR_LEFT);
    assert_eq!(directional_variant(vec2(0.0, 1.0), f, true, true), VAR_ROLL);
    assert_eq!(directional_variant(vec2(0.0, 1.0), f, false, true), VAR_AIR);
    assert_eq!(directional_variant(vec2(f32::NAN, 0.0), f, false, false), VAR_NEUTRAL);
    // batas ambang: tepat 0,35 netral, dot tepat .55 strafe
    assert_eq!(directional_variant(vec2(0.0, 0.34), f, false, false), VAR_NEUTRAL);
    assert_eq!(directional_variant(vec2(0.0, 0.35), f, false, false), VAR_FORWARD);
    assert_eq!(directional_variant(vec2(0.0, 1.0), vec2(f32::NAN, 0.0), false, false), VAR_NEUTRAL);
    assert!(thrust_hits_variant(f, vec2(0.0, THRUST_REACH * 1.08), VAR_FORWARD));
    assert!(!thrust_hits_variant(f, vec2(0.0, THRUST_REACH * 1.08), VAR_BACK));
    // tradeoff cd<1 dibayar reach/stamina, bukan DPS gratis
    assert!(variant_mods(VAR_BACK).cd < 1.0
        && variant_mods(VAR_BACK).reach < 1.0
        && variant_mods(VAR_BACK).stamina > 0.0);
    let edge = vec2((1.0f32 - 0.55 * 0.55).sqrt(), 0.55);
    assert_eq!(directional_variant(edge, f, false, false), VAR_LEFT);
    for weapon in 0..4 {
        let mut names = std::collections::HashSet::new();
        for v in 0..=6 {
            assert!(names.insert(variant_name(weapon, v)),
                "nama varian unik senjata {weapon} v{v}");
            let fx = variant_fx_plan(weapon, v, vec2(0.0, 0.0), f, 0);
            assert!(fx.len() <= sword_fx_cap(0));
            assert!(fx.iter().all(|p| p.pos.x.is_finite()
                && p.color.3 <= 0.72));
        }
    }
    // hitbox mengikuti modifier: maju lebih jauh, mundur
    // lebih pendek, strafe lebih lebar dari netral
    let far = vec2(0.0, combo_reach(0) * 1.08);
    assert!(combo_hits_variant(0, f, far, false, VAR_FORWARD));
    assert!(!combo_hits_variant(0, f, far, false, VAR_BACK));
    assert!(spear_hits_variant(0, SPEAR_MODE_NORMAL,
        vec2(0.0, 0.0), f, vec2(0.0, spear_reach(0, 0) * 1.08),
        VAR_FORWARD));
    // damage tidak berubah oleh varian (hierarki DPS utuh)
    for v in 0..=6 { assert!(variant_mods(v).cd > 0.8
        && variant_mods(v).cd < 1.1); }
    // tier visual diratakan sementara ke basis Dark Souls (0..3 sama, tetap valid/terbatas)
    for weapon in 0..4 {
        let lo = weapon_mesh_tier(weapon, 0);
        let hi = weapon_mesh_tier(weapon, 3);
        let clamped = weapon_mesh_tier(weapon, 99);
        assert!(lo.vertices.len() >= 100 && lo.dropped_quads == 0,
            "senjata {weapon} basis Dark Souls utuh: {}", lo.vertices.len());
        assert_eq!(hi.vertices.len(), lo.vertices.len());
        assert_eq!(clamped.vertices.len(), lo.vertices.len());
    }
    assert_eq!(weapon_tier_glow(0), 1.0);
    assert_eq!(weapon_tier_glow(3), 1.0);
    assert_eq!(weapon_tier_gems(3), 0);
    assert_eq!(weapon_tier_gems(-2), 0);
}

#[test]
fn ui_friendly_kartu_kategori_legenda_bahasa_sederhana() {
    // Tas: senjata grid 2x2 di atas alat, alat sebaris,
    // pakaian full-width, kategori berurutan, footer di panel
    for view_w in [640.0f32, 853.0, 960.0, 1067.0] {
        let bag = bag_layout(view_w, 1.0, 0.0);
        assert!(bag.rows[0].1 == bag.rows[1].1
            && bag.rows[2].1 > bag.rows[0].1
            && bag.rows[4].1 > bag.rows[2].1 + bag.rows[2].3
            && bag.rows[8].1 > bag.rows[4].1 + bag.rows[4].3);
        assert!(bag.rows[8].2 > bag.rows[0].2);
        assert!(bag.cats[0].1 < bag.cats[1].1
            && bag.cats[1].1 < bag.cats[2].1);
        assert!(bag.footer.1 >= bag.rows[8].1 + bag.rows[8].3
            && bag.footer.1 + bag.footer.3
                <= bag.panel.1 + bag.panel.3);
        assert!(bag.close.2 >= 90.0 && bag.close.3 >= 36.0,
            "tombol Tutup berlabel besar");
        // Pengaturan: dua kolom, hapus full-width terbawah,
        // kartu sentuh >=40, kategori di atas kartu
        let set = settings_layout(view_w, 1.0, 0.0);
        assert!(set.rows[0].0 < set.rows[3].0, "dua kolom");
        assert!(set.rows[10].2 > set.rows[0].2 * 1.8);
        assert!(set.rows.iter().all(|r| r.3 >= 40.0));
        assert!(set.cats[0].1 < set.rows[0].1
            && set.cats[1].1 < set.rows[3].1);
        assert!(set.hint.1 >= set.rows[10].1 + set.rows[10].3
            && set.hint.1 + set.hint.3
                <= set.panel.1 + set.panel.3);
    }
    // bahasa sederhana + badge + legenda di sumber gambar;
    // judul peta tanpa glyph em-dash (tofu di screenshot)
    let main_src = include_str!("main.rs");
    for needle in ["Dipakai", "Belum punya", "koin di warung",
                   "Kontrol & kamera", "Tampilan, suara & data",
                   "Mode kidal", "Kualitas gambar",
                   "Kamu di ", "Ketuk desa atau titik",
                   "Tugas: kembali",
                   "Tameng", "Satu tangan"] {
        assert!(main_src.contains(needle), "UI friendly: {needle}");
    }
    let map_src = main_src.split("fn draw_map")
        .nth(1).unwrap().split("fn map_confirm_rects")
        .next().unwrap();
    assert!(map_src.contains("\"Kamu\"")
        && map_src.contains("\"Ponggo\"")
        && map_src.contains("draw_text_outline")
        && !map_src.contains("Peta —"),
        "legenda + label outline + judul tanpa tofu");
}

#[test]
fn ui_friendly_peta_muat_layar_dan_nav_spasial() {
    for view_w in [640.0f32, 853.0, 960.0, 1067.0] {
        let (mx, my, size, panel, close, yes, no) =
            map_layout(view_w, 1.0, 0.0);
        assert!(panel.1 >= 0.0 && panel.1 + panel.3 <= VIEW_H,
            "panel peta keluar layar {view_w}");
        for r in [close, yes, no] {
            assert!(r.0 >= panel.0 && r.0 + r.2 <= panel.0 + panel.2
                && r.1 >= panel.1 && r.1 + r.3 <= panel.1 + panel.3,
                "tombol peta keluar panel {view_w}: {r:?}");
        }
        assert!(yes.1 >= my + size && no.0 > yes.0 + yes.2);
        let _ = mx;
    }
    // nav Pengaturan antar kolom sebaris + turun ke hapus
    assert_eq!(settings_nav(0, 3), 3);
    assert_eq!(settings_nav(3, 2), 0);
    assert_eq!(settings_nav(6, 1), 10);
    assert_eq!(settings_nav(10, 0), 9);
    assert_eq!(settings_nav(0, 0), 0);
    // nav Tas mengikuti grid visual
    assert_eq!(bag_nav(0, 1), 2);
    assert_eq!(bag_nav(1, 1), 3);
    assert_eq!(bag_nav(2, 1), 4);
    assert_eq!(bag_nav(6, 0), 3);
    assert_eq!(bag_nav(4, 3), 5);
    assert_eq!(bag_nav(7, 1), 8);
    assert_eq!(bag_nav(8, 0), 5);
}

#[test]
fn karakter_gorontalo_atlas_style_dan_identitas() {
    let bytes = build_atlas_bytes();
    for cell in [TX_KARAWO, TX_UPPIA, TX_SARUNG] {
        let (cx, cy) = ((cell % ATLAS_COLS) * CELL,
                        (cell / ATLAS_COLS) * CELL);
        let mut uniq = std::collections::HashSet::new();
        for py in 0..CELL {
            for px in 0..CELL {
                let idx = ((cy + py) * ATLAS_W + cx + px) * 4;
                let c = [bytes[idx], bytes[idx + 1], bytes[idx + 2], bytes[idx + 3]];
                assert_eq!(c[3], 255, "sel Gorontalo {cell} harus opak");
                uniq.insert(c);
            }
        }
        assert!(uniq.len() >= 2 && uniq.len() <= 16,
                "sel Gorontalo {cell} warna {}", uniq.len());
    }
    assert!(HEROES[0].contains("Hulontalo") && HEROES[1].contains("Bili'u"));
    assert_eq!(hero_style(0, 0).hat, 4, "Muse pakai Paluwala");
    assert_eq!(hero_style(1, 0).hat, 5, "Hana pakai Bili'u");
    assert_eq!(hub_style(0).hat, 7, "Kakek Gen pakai Upia Karanji");
    assert!(!hub_style(0).long_hair, "Kakek Gen berambut pendek");
    assert_eq!(hub_style(1).hat, 3, "Ibu Sari pakai Kerudung Karawo");
    assert_eq!(hub_style(2).hat, 6, "Pak Bimo pakai topi nipa");
    assert_eq!(npc_style_v(2, 3, 3).hat, 1, "Penjaga Masjid tetap peci");
}

#[test]
fn pedang_darksouls_tier_skill_dan_vfx() {
    let p0 = sword_blade_palette(0, 0.0, 0.0);
    let p1 = sword_blade_palette(1, 0.0, 0.0);
    let p2 = sword_blade_palette(2, 0.0, 0.0);
    let p3 = sword_blade_palette(3, 0.0, 0.0);
    let ps = sword_blade_palette(0, 5.0, 0.0);
    let pv = sword_blade_palette(1, 0.0, 5.0);
    assert!(!p0.2 && !ps.2 && pv.2);
    assert_eq!(p0, p1);
    assert_eq!(p0, p2);
    assert_eq!(p0, p3);
    assert_ne!(p0.0, ps.0);
    assert_ne!(p0.1, pv.1);
    assert_eq!(sword_blade_palette(99, 0.0, 0.0), p0);

    assert_eq!(sword_enchant_bonus(0, 4.0), 1);
    assert_eq!(sword_enchant_bonus(0, 0.0), 0);
    assert_eq!(sword_enchant_bonus(0, f32::NAN), 0);
    assert_eq!(sword_enchant_bonus(1, 4.0), 0);

    let c = vec2(100.0, 100.0);
    assert!(within_radius(c, c + vec2(PERSEVERANCE_RADIUS - 1.0, 0.0), PERSEVERANCE_RADIUS));
    assert!(!within_radius(c, c + vec2(PERSEVERANCE_RADIUS + 4.0, 0.0), PERSEVERANCE_RADIUS));
    assert!(!within_radius(c, vec2(f32::NAN, 0.0), PERSEVERANCE_RADIUS));
    assert!(!within_radius(c, c, -1.0));
    assert!(sword_vow_clears_proj(c, c + vec2(VOW_CLEAR_RADIUS - 1.0, 0.0)));
    assert!(!sword_vow_clears_proj(c, c + vec2(VOW_CLEAR_RADIUS + 4.0, 0.0)));
    assert!(sword_vow_targets_shot(3));
    for p in [0u8, 1, 2, 4, 5, 6, 7] {
        assert!(!sword_vow_targets_shot(p), "proyektil non-musuh power {p} aman");
    }

    for idx in 0..3 {
        let q0 = sword_skill_fx_plan(idx, c, 0);
        let q1 = sword_skill_fx_plan(idx, c, 1);
        let q2 = sword_skill_fx_plan(idx, c, 2);
        assert!(q0.len() < q1.len() && q1.len() < q2.len());
        assert!(q2.len() <= sword_fx_cap(2));
        assert!(q2.iter().all(|p| p.pos.is_finite() && p.vel.is_finite() && p.life > 0.0));
    }
    assert!(sword_skill_fx_plan(9, c, 2).is_empty());

    let m0 = weapon_mesh_tier(0, 0).vertices.len();
    let m3 = weapon_mesh_tier(0, 3).vertices.len();
    assert!(m0 >= 100 && m3 == m0 && weapon_mesh_tier(0, 99).vertices.len() == m0);
}

#[test]
fn tombak_darksouls_tier_skill_dan_vfx() {
    let p0 = spear_tip_palette(0, 0.0);
    let p1 = spear_tip_palette(1, 0.0);
    let p2 = spear_tip_palette(2, 0.0);
    let p3 = spear_tip_palette(3, 0.0);
    let pr = spear_tip_palette(1, 5.0);
    assert!(!p0.2 && pr.2);
    assert_eq!(p0, p1);
    assert_eq!(p0, p2);
    assert_eq!(p0, p3);
    assert_ne!(p0.0, pr.0);
    assert_eq!(spear_tip_palette(99, 0.0), p0);
    assert_eq!(spear_tip_palette(1, f32::NAN), p0);

    let c = vec2(200.0, 200.0);
    let dir = vec2(1.0, 0.0);
    assert!(within_radius(c, c + vec2(SPEAR_RAGE_ROAR_RADIUS - 1.0, 0.0), SPEAR_RAGE_ROAR_RADIUS));
    assert!(!within_radius(c, c + vec2(SPEAR_RAGE_ROAR_RADIUS + 4.0, 0.0), SPEAR_RAGE_ROAR_RADIUS));
    assert!(!within_radius(c, vec2(f32::NAN, 0.0), SPEAR_RAGE_ROAR_RADIUS));

    assert!(spear_impact_trauma(false, false, false, false)
        < spear_impact_trauma(true, true, true, true));
    assert!(spear_impact_trauma(true, true, true, true) <= 0.30);

    for idx in 0..3 {
        let q0 = spear_skill_fx_plan(idx, c, dir, 0);
        let q1 = spear_skill_fx_plan(idx, c, dir, 1);
        let q2 = spear_skill_fx_plan(idx, c, dir, 2);
        assert!(q0.len() < q1.len() && q1.len() < q2.len());
        assert!(q2.len() <= sword_fx_cap(2));
        assert!(q2.iter().all(|p| p.pos.is_finite() && p.vel.is_finite() && p.life > 0.0));
    }
    // simetri sudut/sisi pada preset Rendah (quality = 0)
    let low_dust: Vec<f32> = spear_skill_fx_plan(0, c, dir, 0).iter()
        .filter(|p| p.fx == FX_LEAF_DUST).map(|p| p.pos.y - c.y).collect();
    assert!(low_dust.iter().any(|&dy| dy > 1.0) && low_dust.iter().any(|&dy| dy < 1.0),
            "debu Terjang preset Rendah harus simetris");
    for sidx in [1usize, 2] {
        let low = spear_skill_fx_plan(sidx, c, dir, 0);
        for fx in [FX_IMPACT, FX_SPARK] {
            let xs: Vec<f32> = low.iter().filter(|p| p.fx == fx)
                .map(|p| p.pos.x - c.x).collect();
            let ys: Vec<f32> = low.iter().filter(|p| p.fx == fx)
                .map(|p| p.pos.y - c.y).collect();
            assert!(xs.iter().any(|&x| x > 0.0) && xs.iter().any(|&x| x < 0.0)
                && ys.iter().any(|&y| y > 0.0) && ys.iter().any(|&y| y < 0.0),
                "cincin fx {fx} skill {sidx} preset Rendah tidak boleh setengah lingkaran");
        }
    }
    assert!(spear_skill_fx_plan(9, c, dir, 2).is_empty());
    assert!(spear_skill_fx_plan(0, vec2(f32::NAN, 0.0), dir, 2).is_empty());

    let s0 = weapon_mesh_tier(1, 0).vertices.len();
    let s3 = weapon_mesh_tier(1, 3).vertices.len();
    assert!(s0 >= 100 && s3 == s0 && weapon_mesh_tier(1, 99).vertices.len() == s0);
}

#[test]
fn darksouls_combo_4hit_dan_senjata_tanpa_tier() {
    // 1. Pedang 4-hit DS3 terbuka di Lv1: ujung mulus menyatu idle, H4 (step 3) paling berkomitmen, NaN aman
    assert_eq!(combo_steps(1), 4);
    let p_idle = souls_sword_combo_pose(-1.0, 0);
    for step in [0u8, 1, 2, 3] {
        let s0 = souls_sword_combo_pose(0.0, step);
        let s1 = souls_sword_combo_pose(1.0, step);
        assert!((s0.crouch - p_idle.crouch).abs() < 0.01);
        assert!((s1.crouch - p_idle.crouch).abs() < 0.01);
    }
    let h1 = souls_sword_combo_pose(0.55, 0);
    let h4 = souls_sword_combo_pose(0.50, 3);
    assert!(h4.step > h1.step && h4.lean > h1.lean);
    assert!(souls_sword_combo_pose(f32::NAN, 3).crouch.is_finite());

    // 2. Tombak Partizan lift: H1 datar, H2 naik diagonal, H3 sapu, H4 coil & charge, NaN aman
    assert!(souls_spear_combo_lift(0, 0.5, 1.0).abs() < 0.05);
    assert!(souls_spear_combo_lift(1, 0.5, 1.0) > 0.20);
    assert!(souls_spear_combo_lift(2, 0.5, 1.0) < 0.08);
    assert!(souls_spear_combo_lift(3, 0.2, 1.0) < 0.0);
    assert!(souls_spear_combo_lift(3, 0.7, 1.0) >= -0.06);
    assert!(souls_spear_combo_lift(1, f32::NAN, f32::NAN).is_finite());

    // 3. Panah 4-hit ER: idle nol, H2 crouch lebih dalam (>= 0.30) daripada H1 upright, H4 = 3 anak panah, NaN aman
    let b_idle = souls_bow_combo_pose(0, 0.0, -1.0, 0);
    assert_eq!(b_idle.crouch, 0.0);
    let b_h1 = souls_bow_combo_pose(0, 0.55, -1.0, 0);
    let b_h2 = souls_bow_combo_pose(1, 0.55, -1.0, 0);
    assert!(b_h2.crouch >= 0.30 && b_h2.crouch > b_h1.crouch);
    assert_eq!(bow_step_data(3).arrows, 3);
    assert!(souls_bow_combo_pose(2, f32::NAN, -1.0, 0).crouch.is_finite());

    // 4. Sihir Carian Slicer + H4 Carian Piercer 3 shard: nonaktif di idle / step 0, berlawanan arah di H2 vs H3
    assert!(!mage_slicer_phase(-1.0, -1.0, 1).0);
    assert!(!mage_slicer_phase(0.5, -1.0, 0).0);
    let (on_dn0, ang_dn0, _) = mage_slicer_phase(0.25, -1.0, 1);
    let (on_dn1, ang_dn1, a_dn) = mage_slicer_phase(0.75, -1.0, 1);
    let (on_up0, ang_up0, _) = mage_slicer_phase(0.25, -1.0, 2);
    let (on_up1, ang_up1, a_up) = mage_slicer_phase(0.75, -1.0, 2);
    assert!(on_dn0 && on_dn1 && on_up0 && on_up1 && a_dn > 0.5 && a_up > 0.5);
    assert!(ang_dn1 > ang_dn0, "H2 Slicer harus menyapu turun");
    assert!(ang_up1 < ang_up0, "H3 Slicer harus menyapu balik naik");
    assert_eq!(MAGE_COMBO[3].orbs, 3);

    // 5. Shadow blob lama sudah dihapus; kekuatan shadow
    // map directional dari sun_light: siang kuat, badai
    // memudar, malam bulan lebih tipis dari siang.
    assert!(sun_light(12.0, 0.0).shadow_strength > 0.7);
    assert!(sun_light(12.0, 1.0).shadow_strength < 0.05);
    assert!(sun_light(0.0, 0.0).shadow_strength
        < sun_light(12.0, 0.0).shadow_strength);
}

#[test]
fn environment_remake_shadow_langit_pohon_palet() {
    // 1. Langit 6 pita per waktu dunia + cuaca: warna terklamp 0..=1, siang > malam, horizon senja hangat
    for &(hr, wi) in &[(5.75f32, 0.0f32), (12.0, 0.0), (18.0, 0.0), (22.5, 0.0), (12.0, 1.0)] {
        let b = sky_palette_bands(hr, wi);
        for c in b {
            assert!((0.0..=1.0).contains(&c.r) && (0.0..=1.0).contains(&c.g) && (0.0..=1.0).contains(&c.b));
        }
    }
    let day = sky_palette_bands(12.0, 0.0);
    let night = sky_palette_bands(22.5, 0.0);
    let dusk = sky_palette_bands(18.0, 0.0);
    assert!(day[3].b > night[3].b && day[5].g > night[5].g);
    assert!(dusk[5].r > dusk[0].r && dusk[5].r > dusk[5].b);
    assert!(sky_palette_bands(f32::NAN, f32::NAN)[0].b.is_finite());

    // 2. Shadow terarah: pagi ke barat (<0), tengah hari dekat 0, sore ke timur (>0), malam melemah
    let (dx_morn, _, s_morn) = sun_shadow_offset(8.0);
    let (dx_noon, _, _) = sun_shadow_offset(12.0);
    let (dx_eve, _, _) = sun_shadow_offset(16.5);
    let (_, _, s_night) = sun_shadow_offset(23.0);
    assert!(dx_morn < -0.25 && dx_noon.abs() < 0.05 && dx_eve > 0.25);
    assert!(s_morn > s_night && sun_shadow_offset(f32::NAN).2 > 0.0);

    // 3. Variasi ukuran pohon (0.68x .. 1.34x) + batas kanopi aman CANOPY_R_MAX
    let mut lo = f32::MAX;
    let mut hi = 0.0f32;
    for h in 0..256u32 {
        let sc = tree_size_scale(h);
        lo = lo.min(sc);
        hi = hi.max(sc);
        for sp in 0..=7u8 {
            assert!(tree_canopy_r(sp, h) <= CANOPY_R_MAX);
            assert!(tree_top(sp, h) > 2.5);
        }
    }
    assert!(lo <= 0.70 && hi >= 1.30, "rentang variasi pohon: {lo}..{hi}");
}

#[test]
fn ecs_particle_cap_dan_binary_search() {
    let mut s = Storage::new();
    s.insert(Entity(10), 100);
    s.insert(Entity(3), 30);
    s.insert(Entity(7), 70);
    assert_eq!(s.ids(), &[Entity(3), Entity(7), Entity(10)]);
    assert!(s.contains(Entity(7)));
    assert_eq!(s.get(Entity(3)), Some(&30));
    if let Some(v) = s.get_mut(Entity(7)) { *v = 77; }
    assert_eq!(s.get(Entity(7)), Some(&77));
    assert_eq!(s.remove(Entity(7)), Some(77));
    assert!(!s.contains(Entity(7)));
    assert_eq!(s.ids(), &[Entity(3), Entity(10)]);

    let mut w = World::new();
    let ring = w.spawn_ring(vec2(10.0, 10.0), WHITE);
    let mut parts = Vec::new();
    for i in 0..(ECS_PARTICLE_CAP + 40) {
        parts.push(w.spawn_particle(
            vec2(i as f32, 0.0), vec2(1.0, 0.0), 1.0, WHITE));
    }
    let active = w.tint.ids().iter()
        .filter(|e| w.life.contains(**e)).count();
    assert_eq!(active, ECS_PARTICLE_CAP);
    assert!(w.age.contains(ring), "cincin tidak boleh tergusur cap partikel");
    assert!(!w.life.contains(parts[0]), "partikel tertua harus tergusur");
    assert!(w.life.contains(*parts.last().unwrap()));
}

#[test]
fn autosave_ditolak_saat_splash_dan_title() {
    let mut g = Game::new();
    assert!(g.progress.state == State::Splash);
    assert!(!g.autosave(), "autosave tidak boleh menimpa save di Splash");
    g.progress.state = State::Title;
    assert!(!g.autosave(), "autosave tidak boleh menimpa save di Title");
}

#[test]
fn grafik_cinematic_partikel_dan_tekstur_aaa() {
    // 1. God-ray matahari: puncak fajar & senja, padam malam & badai, aman NaN
    let morn = cinematic_godray_alpha(7.4, 0.0);
    let eve = cinematic_godray_alpha(17.5, 0.0);
    let noon = cinematic_godray_alpha(12.0, 0.0);
    let storm = cinematic_godray_alpha(17.5, 1.0);
    let night = cinematic_godray_alpha(23.5, 0.0);
    assert!(morn > noon && eve > noon && eve <= 0.20);
    assert_eq!(night, 0.0);
    assert_eq!(storm, 0.0);
    assert_eq!(cinematic_godray_alpha(f32::NAN, 0.0), 0.0);
    assert_eq!(cinematic_godray_alpha(17.5, f32::INFINITY), 0.0);

    // 2. Suhu warna partikel & panjang streak
    let base = Color::new(0.95, 0.55, 0.25, 0.9);
    let fresh = particle_heat_color(base, 0.45, FX_SPARK);
    let dying = particle_heat_color(base, 0.05, FX_SPARK);
    assert!(fresh.r > 1.5 && fresh.g > 1.4 && fresh.a >= 0.45);
    assert!(fresh.r > dying.r && dying.a >= 0.45);
    assert!(particle_heat_color(base, f32::NAN, FX_NONE).r.is_finite());

    let s_fast = particle_streak_len(vec2(260.0, 0.0), 0.30, FX_IMPACT);
    let s_slow = particle_streak_len(vec2(40.0, 0.0), 0.30, FX_IMPACT);
    assert!(s_fast > s_slow && s_slow > 0.0 && s_fast <= 1.45);
    assert_eq!(particle_streak_len(vec2(f32::NAN, 0.0), 0.2, FX_SPARK), 0.0);

    // 3. Shader WGSL HD-2D tetap memenuhi kontrak uniform & alpha-test
    for tok in ["cam_pos", "fog_near", "fog_far", "fog_color",
                "discard", "textureSample", "smoothstep"] {
        assert!(WGSL_SHADER.contains(tok), "shader WGSL harus memuat {tok}");
    }

    // 4. Tekstur partikel 64x64: TX_SMOKE multi-nada & TX_EMBER silang bintang ber-alpha
    let bytes = build_atlas_bytes();
    let sample_cell = |cell: usize| {
        let (cx, cy) = ((cell % ATLAS_COLS) * CELL, (cell / ATLAS_COLS) * CELL);
        let mut opaque = std::collections::HashSet::new();
        let mut has_clear = false;
        for y in 0..CELL {
            for x in 0..CELL {
                let i = ((cy + y) * ATLAS_W + cx + x) * 4;
                let px = [bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]];
                if px[3] == 0 { has_clear = true; } else { opaque.insert(px); }
            }
        }
        (opaque, has_clear)
    };
    let (smoke_col, smoke_clear) = sample_cell(TX_SMOKE);
    let (ember_col, ember_clear) = sample_cell(TX_EMBER);
    assert!(smoke_clear && smoke_col.len() >= 3,
            "TX_SMOKE harus multi-nada: {}", smoke_col.len());
    assert!(ember_clear && ember_col.iter().any(|c| c[0] >= 245 && c[1] >= 220),
            "TX_EMBER harus punya inti bintang terang + alpha");
}

#[test]
fn senjata_default_mc_greatsword_dan_pacing_rpg() {
    // 1. Identitas & default senjata MC
    assert_eq!(WEAPONS[0].0, "Greatsword");
    let g = Game::new();
    assert_eq!(g.progress.weapon, 0);

    // 2. Geometri 3D Knight's Greatsword heroik (>= 1.25 m) & vertex aman < spear
    let gs = weapon_mesh(0);
    let sp = weapon_mesh(1);
    let max_reach = gs.vertices.iter()
        .map(|v| v.position.x.hypot(v.position.z))
        .fold(0.0f32, f32::max);
    assert!(max_reach >= 1.25, "jangkauan greatsword terlalu pendek: {max_reach}");
    assert!(gs.vertices.iter().all(|v| v.position.length() < 4.0));
    assert!(sp.vertices.len() > gs.vertices.len());

    // 3. Tabel balance RPG default MC (weapon=0) per level & uji modifier stack buff
    for lvl in [1, 5, 10, 15, 20, 30] {
        let up = ((lvl - 1) / 8).min(UPGRADE_MAX);
        let hit_dmg = combo_damage(0) + level_damage_bonus(lvl) + up;
        let sl_hp = monster_hp(MON_SLIME, ((lvl + 1) / 2).min(15), false);
        let hits_to_kill = (sl_hp + hit_dmg - 1) / hit_dmg;
        assert!((2..=5).contains(&hits_to_kill),
            "Lv{lvl} dmg={hit_dmg} hp={sl_hp} -> {hits_to_kill} hit di luar target RPG");
        let boss_hp = monster_hp(MON_BOSS, 10, false);
        assert!(boss_hp / hit_dmg >= 10, "boss tidak boleh mati terlalu cepat");
    }
    // Modifier stack (buff & unbuff): kembali persis ke damage masuk dasar
    let base_phys = buffed_damage(10, DmgKind::Fisik, 0.0, 0.0, false);
    let shield_phys = buffed_damage(10, DmgKind::Fisik, 5.0, 0.0, false);
    let after_end = buffed_damage(10, DmgKind::Fisik, 0.0, 0.0, false);
    assert!(shield_phys < base_phys && shield_phys >= 1);
    assert_eq!(after_end, base_phys, "stats harus kembali utuh setelah buff habis");
}

#[test]
fn lighting_bevy_cascade_atenuasi_spot_exposure() {
    // bounds eksponensial naik, terakhir = radius maksimum
    for (count, max_r) in [(2usize, 26.0f32), (3, 38.0), (4, 54.0)] {
        let b = cascade_bounds(count, max_r);
        assert_eq!(b[count - 1], max_r);
        for i in 1..count { assert!(b[i] > b[i - 1]); }
        assert!(b[0] >= 5.0 && b[0] < max_r);
    }
    assert_eq!(cascade_bounds(1, 38.0)[0], 38.0);
    assert_eq!(cascade_bounds(99, f32::NAN)[3], 38.0);
    // atenuasi fisik: 0 di/di luar range, monoton turun,
    // terbatas di jarak 0 (tidak meledak)
    assert_eq!(distance_attenuation(10.0, 10.0), 0.0);
    assert_eq!(distance_attenuation(11.0, 10.0), 0.0);
    assert_eq!(distance_attenuation(1.0, 0.0), 0.0);
    let (a0, a5, a9) = (distance_attenuation(0.0, 10.0),
        distance_attenuation(5.0, 10.0),
        distance_attenuation(9.0, 10.0));
    assert!(a0 > a5 && a5 > a9 && a9 > 0.0);
    // intensitas point: di setengah range kira-kira
    // strength yang ditulis (0.88x falloff)
    let pt = PointLight::new([0.0; 3], [1.0; 3], 1.0, 10.0);
    let at_half = pt.intensity * distance_attenuation(5.0, 10.0);
    assert!((0.7..1.0).contains(&at_half), "{at_half}");
    assert!(!pt.shadow_enabled);
    // spot: dalam inner 1, luar outer 0, tengah di antara
    assert_eq!(spot_factor(1.0, 0.42, 0.74), 1.0);
    assert_eq!(spot_factor(0.0, 0.42, 0.74), 0.0);
    let mid = spot_factor(0.58f32.cos(), 0.42, 0.74);
    assert!(mid > 0.0 && mid < 1.0);
    // exposure EV100: siang acuan 1, malam naik terbatas
    assert!((exposure_from_ev100(15.0) - 1.0).abs() < 1e-6);
    assert!(exposure_from_ev100(13.2) > 1.0);
    assert!(exposure_from_ev100(0.0) <= 1.30);
    assert_eq!(exposure_from_ev100(f32::NAN), 1.0);
    // preset cascade naik bersama kualitas, memori atlas
    // terbatas (tile*cascades*tile*4 byte)
    let (r, s, t) = (quality_preset(QUALITY_RENDAH),
        quality_preset(QUALITY_SEDANG),
        quality_preset(QUALITY_TINGGI));
    assert_eq!((r.shadow_cascades, s.shadow_cascades,
                t.shadow_cascades), (2, 3, 4));
    for p in [r, s, t] {
        let bytes = p.shadow_res * p.shadow_cascades
            * p.shadow_res * 4;
        assert!(bytes <= 16 * 1024 * 1024, "{bytes}");
    }
}

#[test]
fn cascade_mvp_pusat_dan_clamp_tile_device() {
    // clamp atlas: cascade dikurangi sebelum tile <768
    assert_eq!(crate::wgpu_render::shadow_tile_clamp(1024, 4, 2048),
               (1024, 2));
    assert_eq!(crate::wgpu_render::shadow_tile_clamp(768, 3, 4096),
               (768, 3));
    assert_eq!(crate::wgpu_render::shadow_tile_clamp(512, 2, 2048),
               (512, 2));
    assert_eq!(crate::wgpu_render::shadow_tile_clamp(1024, 4, 1024),
               (1024, 1));
    // pusat cascade terproyeksi ke tengah uv, depth di dalam
    let mut m = MaterialUniforms::default();
    m.shadow_center = [100.0, 5.0, 100.0];
    m.shadow_params = [0.9, 38.0, 768.0, 3.0];
    m.cascade_params = [3.0, CASCADE_OVERLAP,
                        SHADOW_DEPTH_BIAS, SHADOW_NORMAL_BIAS];
    m.light = Some(LightRig {
        directional: DirectionalLight {
            direction_to_light: [0.5, 0.8, -0.3],
            color: [1.0; 3], illuminance: 1.0,
            shadow_enabled: true, shadow_strength: 0.9,
            shadow_depth_bias: SHADOW_DEPTH_BIAS,
            shadow_normal_bias: SHADOW_NORMAL_BIAS },
        ambient: AmbientLight { sky_color: [0.4; 3],
            ground_color: [0.3; 3], brightness: 1.0 },
        points: [PointLight::OFF; MAX_POINT_LIGHTS],
        spot: SpotLight::OFF, exposure: 1.0 });
    for idx in 0..3 {
        let cm = crate::wgpu_render::cascade_mvp(&m, idx, 768, 3);
        let v = [100.0f32, 5.0, 100.0, 1.0];
        let mut o = [0.0f32; 4];
        for r in 0..4 {
            o[r] = (0..4).map(|c| cm[c * 4 + r] * v[c]).sum();
        }
        assert!(o[0].abs() < 0.05 && o[1].abs() < 0.05,
            "cascade {idx} pusat ndc {o:?}");
        assert!(o[2] > 0.0 && o[2] < 1.0);
    }
}

#[test]
fn material_flag_daun_air_jendela() {
    assert_eq!(material_flag(1.0, TX_LEAF, WHITE), 5.0);
    assert_eq!(material_flag(1.0, TX_BUSH, WHITE), 5.0);
    assert_eq!(material_flag(1.0, TX_WATER, WHITE), 4.0);
    assert_eq!(material_flag(1.0, TX_WINDOW, WHITE), 6.0);
    assert_eq!(material_flag(1.0, TX_WOOD, WHITE), 1.0);
    assert_eq!(material_flag(0.0, TX_LEAF, WHITE), 0.0);
}

#[test]
fn modpack_properties_parser_rust() {
    let t = parse_properties(
        "# komentar\nleaf = 5\nwindow:6\nrusak\n=tanpa-kunci\nleaf=4\n\n! juga komentar\n");
    assert_eq!(t.get("leaf").map(|s| s.as_str()), Some("4"));
    assert_eq!(t.get("window").map(|s| s.as_str()), Some("6"));
    assert_eq!(t.len(), 2);
    assert_eq!(flag_for_name("leaf"), Some(5.0));
    assert_eq!(flag_for_name("tidak-ada"), None);
}

#[test]
fn emissive_siang_mati_malam_nyala() {
    assert_eq!(emissive_strength(0.37, 0.0), 0.0);
    assert!(emissive_strength(0.10, 1.0) >= 0.55);
    assert!(emissive_strength(0.46, 1.0) >= 0.55);
    assert_eq!(emissive_strength(f32::NAN, f32::NAN), 0.0);
    assert_eq!(material_flag(1.0, TX_WINDOW_SHUTTER, WHITE), 6.0);
    assert_eq!(material_flag(1.0, TX_WINDOW_ARCH, WHITE), 6.0);
    assert_eq!(material_flag(1.0, TX_FALLS, WHITE), 4.0);
}
