// Tes logika murni (tanpa perangkat): peta, FSM, combat, save, audio.
use crate::*;
#[test]
fn peta_desa_masuk_akal() {
    assert!(!blocked(vec2(5.0 * T, 2.0 * T))); // spawn pemimpin bebas
    assert!(!blocked(vec2(4.0 * T, 2.0 * T))); // spawn pengikut bebas
    assert!(solid(2, -2)); // badan rumah padat
    assert!(solid(12, 2)); // sumur padat
    assert!(!solid(5, -1) && !solid(5, 3)); // celah pagar di jalan setapak
    assert_eq!(biome(0), 0);
    assert_eq!(biome(70), 1);
    assert_eq!(biome(280), 4); // Gunung Kuil
    assert_eq!(biome(350), 0);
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
    let d = SaveData { chapter: 7, kills: 23, hp: 6, bahan: 2, ikan: 1,
        weapon: 3, leader: 1, mirror: true, btn_scale: 1.18,
        pos: vec2(1234.0, -567.0) };
    assert_eq!(save_parse(&save_serialize(&d)), Some(d));
    assert_eq!(save_parse("bukan save sama sekali"), None);
    assert_eq!(save_parse("version=99\nchapter=1\n"), None); // versi baru ditolak
    assert_eq!(save_parse("version=1\nchapter=999\n"), None); // di luar rentang
    // nilai liar di-clamp, bukan crash
    let liar = save_parse("version=1\nchapter=2\nhp=999\nweapon=9\n").unwrap();
    assert_eq!((liar.hp, liar.weapon), (10, 3));
    // posisi liar di-clamp, pemain tidak terlempar tak bisa pulang
    let jauh = save_parse("version=1\nchapter=2\nx=999999999\ny=-999999999\n").unwrap();
    assert_eq!(jauh.pos, vec2(2_000_000.0, -2_000_000.0));
    // tulis atomik + .bak: file utama korup -> jatuh ke cadangan
    let dir = std::env::temp_dir().join("muse_n_one_test_save");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("save.txt");
    assert!(save_write(&path, &d));
    let mut d2 = d;
    d2.hp = 4;
    assert!(save_write(&path, &d2));
    assert_eq!(save_read(&path), Some(d2));
    std::fs::write(&path, "version=1\nchap").unwrap();
    assert_eq!(save_read(&path), Some(d)); // .bak menyelamatkan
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
    for i in 0..=SND_CUE_BRUTE {
        let w = sfx_bytes(i);
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..12], b"WAVE");
        assert!(w.len() > 44);
    }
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
    use SlimeState::*;
    // terjangan mendarat di dalam jendela -> tertangkis
    assert!(parry_catches(Lunge, PARRY_WINDOW, 30.0, 0.0));
    assert!(parry_catches(Lunge, 0.05, 39.0, 0.0));
    // bukan terjangan: tekan Parry di dekat slime santai/mengejar/
    // ancang-ancang tidak boleh memicu counter gratis
    for st in [Wander, Alert, Chase, Windup, Recover] {
        assert!(!parry_catches(st, PARRY_WINDOW, 30.0, 0.0), "{st:?}");
    }
    // jendela lewat / musuh masih jauh / sedang kebal -> tidak
    assert!(!parry_catches(Lunge, 0.0, 30.0, 0.0));
    assert!(!parry_catches(Lunge, PARRY_WINDOW, 80.0, 0.0));
    assert!(!parry_catches(Lunge, PARRY_WINDOW, 30.0, 0.5));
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
        (vec2(520.0, 64.0), vec2(0.0, 0.0)),   // jauh, di kerucut
        (vec2(320.0, 110.0), vec2(0.0, -100.0)), // terdekat, bergerak
        // ke utara: lead ke utara
        (vec2(80.0, 64.0), vec2(0.0, 0.0)),    // dekat tapi di belakang
        (vec2(900.0, 64.0), vec2(0.0, 0.0)),   // di luar jangkauan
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
    let blocked_slime = vec![(vec2(160.0, -70.0), vec2(0.0, 0.0))];
    assert_eq!(auto_aim_direction(blocked_slime.iter().copied(), vec2(16.0, -48.0), facing,
        540.0, 620.0, -1.0), facing);
    // proyektil berhenti di rumah/pohon, melayang di atas air/pagar
    assert!(proj_solid(2, -2)); // rumah
    assert!(proj_solid(6, -5)); // pohon desa
    assert!(!proj_solid(20, 5)); // air kolam
    assert!(!proj_solid(0, -1)); // pagar desa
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
        pos = dash_step(pos, vec2(1.0, 0.0), t, dt);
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
        slid = dash_step(slid, vec2(1.0, -1.0).normalize(), t, dt);
        t -= dt;
    }
    assert!(!blocked(slid) && slid.y < slide_start.y, "slide gagal: {slid:?}");
    // ruang bebas: dash jauh lebih cepat dari jalan biasa
    let free = dash_step(vec2(5.0 * T, 6.0 * T), vec2(1.0, 0.0), DASH_TIME, DASH_TIME);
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
        pos = dash_step(pos, dir, DASH_TIME, dt);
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
    assert_eq!(lightning_target(&pos, vec2(0.0, 0.0), 560.0), vec2(300.0, 0.0),
        "klaster 3 musuh menang atas musuh tunggal lebih dekat");
    assert_eq!(lightning_target(&pos, vec2(0.0, 0.0), 200.0), vec2(120.0, 0.0),
        "di luar jangkauan tidak dipilih");
    assert_eq!(lightning_target(&[], vec2(7.0, 9.0), 560.0), vec2(7.0, 9.0),
        "tanpa musuh: menyambar di pemain");
    // AoE: di dalam radius kena, di luar tidak
    assert!((vec2(90.0, 0.0) - vec2(0.0, 0.0)).length() <= LIGHTNING_RADIUS);
    assert!((vec2(110.0, 0.0) - vec2(0.0, 0.0)).length() > LIGHTNING_RADIUS);
}
