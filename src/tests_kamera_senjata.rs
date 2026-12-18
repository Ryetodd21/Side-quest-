// Tes kamera, TPS/lock-on, animasi Souls, dan senjata
// (dipisah dari tests.rs 2026-12-17,
// behavior-preserving).
use crate::*;

#[test]
fn kamera_orbit_yaw_pitch_gerak_dan_pull_in() {
    use std::f32::consts::{FRAC_PI_2, PI};
    let close = |a: Vec2, b: Vec2| (a - b).length() < 0.001;
    // yaw 0: kamera selatan TPS, gerak = input apa adanya
    let off = cam_offset(0.0, TPS_PITCH_DEFAULT, TPS_DIST);
    assert!(off.x.abs() < 0.01 && off.y > 1.0 && off.z > 5.0,
        "offset TPS {off:?}");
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
    assert_eq!(cam_clamp_pitch(TPS_PITCH_MIN - 0.01),
               TPS_PITCH_MIN);
    assert_eq!(cam_clamp_pitch(TPS_PITCH_MIN + 0.01),
               TPS_PITCH_MIN + 0.01);
    assert_eq!(cam_clamp_pitch(TPS_PITCH_MAX + 0.01),
               TPS_PITCH_MAX);
    assert_eq!(cam_clamp_pitch(f32::NAN),
               TPS_PITCH_DEFAULT);
    assert_eq!(cam_clamp_pitch(-9.0), TPS_PITCH_MIN);
    assert_eq!(cam_clamp_pitch(9.0), TPS_PITCH_MAX);
    // yaw wrap: 360 = 0, lewat 180 berbalik tanda, rusak = 0
    assert!(cam_wrap_yaw(2.0 * PI).abs() < 0.001);
    assert!((cam_wrap_yaw(PI + 0.1) - (-PI + 0.1)).abs() < 0.001);
    assert!((cam_wrap_yaw(-PI - 0.1) - (PI - 0.1)).abs() < 0.001);
    assert_eq!(cam_wrap_yaw(f32::INFINITY), 0.0);
    // interior TPS: yaw bebas 360, jarak interior
    let (y, _, d) = cam_effective(PI, TPS_PITCH_DEFAULT, true);
    assert_eq!(y, PI);
    assert_eq!(d, TPS_INT_DIST);
    let (y, _, _) = cam_effective(-2.5, TPS_PITCH_DEFAULT, true);
    assert_eq!(y, -2.5);
    let (y, _, d) = cam_effective(PI, TPS_PITCH_DEFAULT, false);
    assert!((y.abs() - PI).abs() < 0.001 && d == TPS_DIST);
    // seret: kanan = yaw naik, atas = pitch naik; balik-Y
    // membalik pitch saja; sensitivitas mengskala; interior
    // seret jauh tetap di-clamp
    let (y1, p1) = cam_drag(0.0, TPS_PITCH_DEFAULT,
                            vec2(100.0, -80.0), 1.0, false);
    assert!(y1 > 0.4 && p1 > TPS_PITCH_DEFAULT + 0.3);
    let (y2, p2) = cam_drag(0.0, TPS_PITCH_DEFAULT,
                            vec2(100.0, -80.0), 1.0, true);
    assert_eq!(y1, y2);
    assert!(p2 < TPS_PITCH_DEFAULT - 0.3);
    let (y3, _) = cam_drag(0.0, TPS_PITCH_DEFAULT,
                           vec2(100.0, 0.0), 2.0, false);
    assert!((y3 - 2.0 * y1).abs() < 0.001);
    let (yi, pi) = cam_drag(0.0, TPS_PITCH_DEFAULT,
                            vec2(10000.0, -10000.0),
                            1.0, false);
    assert!(yi.abs() <= PI);
    assert_eq!(pi, TPS_PITCH_MAX);
    // sensitivitas clamp: batas bawah/atas + rusak
    assert_eq!(cam_sens_clamp(0.29), 0.3);
    assert_eq!(cam_sens_clamp(0.31), 0.31);
    assert_eq!(cam_sens_clamp(2.01), 2.0);
    assert_eq!(cam_sens_clamp(f32::NAN), 1.0);
    // pull-in spring-arm: tanpa penghalang = penuh, hit di
    // tengah = hit-margin, hit sangat dekat = min, hit di
    // luar desired tidak memanjangkan
    assert_eq!(cam_pull_in(TPS_DIST, TPS_MIN_DIST, None),
               TPS_DIST);
    assert!((cam_pull_in(TPS_DIST, TPS_MIN_DIST, Some(4.0))
             - 3.55).abs() < 0.001);
    assert_eq!(cam_pull_in(TPS_DIST, TPS_MIN_DIST, Some(0.9)),
               TPS_MIN_DIST, "hit dekat mentok lantai TPS");
    assert_eq!(cam_pull_in(TPS_DIST, TPS_MIN_DIST, Some(99.0)),
               TPS_DIST);
    assert_eq!(cam_pull_in(TPS_INT_DIST, TPS_INT_MIN_DIST,
                           Some(0.9)), TPS_INT_MIN_DIST);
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
                          TPS_PITCH_DEFAULT, TPS_DIST, 853.0));
    assert!(!cam_on_screen(north, leader, PI,
                           TPS_PITCH_DEFAULT, TPS_DIST, 853.0));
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
        TPS_PITCH_DEFAULT, TPS_INT_DIST, false), None,
        "keset yaw0: cutaway selatan terbuka, jarak penuh");
    assert_eq!(cam_pull_in(TPS_INT_DIST, TPS_INT_MIN_DIST,
        cam_first_hit_interior(&room, mat, 0.0,
            TPS_PITCH_DEFAULT, TPS_INT_DIST, false)), TPS_INT_DIST);
    // partisi tx=7 dari barat pitch terendah interior
    let hit = cam_first_hit_interior(&room, vec3(5.5, 0.0, 3.5),
        FRAC_PI_2, TPS_PITCH_MIN, TPS_INT_DIST, false);
    assert_eq!(hit, Some(1.8), "partisi dalam kena {hit:?}");
    let hit = cam_first_hit_interior(&room, vec3(6.6, 0.0, 3.5),
        FRAC_PI_2, TPS_PITCH_MIN, TPS_INT_DIST, false);
    assert_eq!(hit, Some(0.6), "sampel mulai 0,2 {hit:?}");

    // 2) lantai pull-in TPS 0,55 luar+interior (di atas
    // z_near 0,5); snap masuk interior, lambat keluar
    assert_eq!((TPS_MIN_DIST, TPS_INT_MIN_DIST), (0.55, 0.55));
    assert!(TPS_MIN_DIST > CAM_Z_NEAR);
    assert_eq!(cam_pull_in(TPS_DIST, TPS_MIN_DIST, Some(0.9)),
               TPS_MIN_DIST, "hit dekat -> lantai 0,55");
    assert!((cam_pull_in(TPS_DIST, TPS_MIN_DIST, Some(4.0))
             - 3.55).abs() < 0.001);
    assert_eq!(cam_pull_in(TPS_DIST, TPS_MIN_DIST, Some(1.0)),
               TPS_MIN_DIST, "hit-margin tepat di lantai");
    assert!((cam_pull_in(TPS_DIST, TPS_MIN_DIST, Some(1.01))
             - 0.56).abs() < 0.001, "tepat di atas lantai");
    assert_eq!(cam_pull_in(TPS_INT_DIST, TPS_INT_MIN_DIST,
             Some(0.9)), TPS_INT_MIN_DIST,
        "interior hit 0,9 -> lantai 0,55");
    assert!((cam_pull_in(TPS_INT_DIST, TPS_INT_MIN_DIST,
             Some(1.05)) - 0.60).abs() < 0.001,
        "interior tepat di atas lantai baru");
    assert!((cam_pull_in(TPS_INT_DIST, TPS_INT_MIN_DIST,
             Some(2.4)) - 1.95).abs() < 0.001);
    // masuk terhalus cepat tapi TIDAK snap (ayunan zoom),
    // pulih keluar lebih lambat ke bawaan, NaN snap teleport
    let want = cam_pull_in(TPS_DIST, TPS_MIN_DIST, Some(0.9));
    let inn = cam_dist_step(TPS_DIST, want, 1.0 / 60.0);
    assert!(inn < TPS_DIST && inn > want + 3.0, "masuk halus {inn}");
    let mut d = TPS_DIST;
    for _ in 0..120 { d = cam_dist_step(d, want, 1.0 / 60.0); }
    assert!((d - want).abs() < 0.1, "konvergen lantai {d}");
    let out = cam_dist_step(want, TPS_DIST, 1.0 / 60.0);
    assert!(out > want && out < want + 0.6, "pulih lambat {out}");
    assert_eq!(cam_dist_step(f32::NAN, want, 0.016), want);
    assert_eq!(cam_dist_step(12.0, 12.0, 1.0 / 60.0), 12.0);
    assert_eq!(cam_dist_step(12.0, f32::NAN, 0.016), 12.0);
    // interior snap masuk tetap
    assert_eq!(cam_dist_step_int(TPS_INT_DIST, 0.55, 0.016), 0.55);

    // 3) tinggi pohon per spesies = geometri tree(), kanopi
    // tetangga menjorok terdeteksi, di luar radius bebas
    assert!((tree_top(SP_TEAK, 4) - 15.408).abs() < 0.01);
    assert!(tree_top(SP_TEAK, 0) > 13.0
        && tree_top(SP_BAMBOO, 4) > 11.0
        && tree_top(SP_PINE, 4) > 12.0
        && tree_top(SP_MANGO, 0) < 8.0);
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
    let (top, _) = cam_obstacle_top(&w, &[], &[], None, cx + 3.4, cz, &mut cache);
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
    for (i, pitch) in [TPS_PITCH_MIN, TPS_PITCH_DEFAULT,
                       TPS_PITCH_MAX].iter().enumerate() {
        let pitch = *pitch;
        let mut per_yaw = [0usize; 4];
        for (j, yaw) in [0.0f32, FRAC_PI_2, PI, -FRAC_PI_2]
            .iter().enumerate() {
            let cam = focus + cam_offset(*yaw, pitch, TPS_DIST);
            for cy in -2..=2 {
                for cx in -2..=2 {
                    if chunk_visible_fov(cx, cy, cam, focus.y,
                                     *yaw, pitch, 16.0 / 9.0, FOG_FAR, TPS_FOVY) {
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
    // terukur TPS [18, 18, 18] yaw 0: FOV 58 + jarak 6 m,
    // fog cull Euclidean siang; baris depan jauh utuh di
    // pitch min (assert di bawah, anti pop-in)
    assert_eq!(counts, [18, 18, 18],
        "hitungan cull 5x5 TPS {counts:?}");
    let (pitch, yaw) = (TPS_PITCH_MIN, 0.0f32);
    let cam = focus + cam_offset(yaw, pitch, TPS_DIST);
    for cx in -2..=2 {
        assert!(chunk_visible_fov(cx, -2, cam, focus.y, yaw, pitch,
                              16.0 / 9.0, FOG_FAR, TPS_FOVY),
            "pitch rendah baris utara jauh {cx} tergambar");
        assert!(!chunk_visible_fov(cx, 2, cam, focus.y, yaw, pitch,
                               16.0 / 9.0, FOG_FAR, TPS_FOVY),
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
    let (top, _) = cam_obstacle_top(&w, &[], &[], None, cx + 6.4, cz, &mut cache);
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
    let (top, _) = cam_obstacle_top(&w, &[], &[], None, cx + 3.4, cz + 1.4,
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
                                    21.7412f32, &[], &[], None);
    assert!(hit.map_or(false, |d| (d - 2.2).abs() < 0.01),
        "pagar pita atas kena dari focus: {hit:?}");
    assert_eq!(cam_first_hit_outdoor(&w,
        focus + vec3(0.0, 0.7, 0.0), 0.0, pitch, 21.7412f32, &[], &[], None),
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
                                     pitch, 10.9343f32, false);
    assert!(hit.map_or(false, |d| (d - 2.6).abs() < 0.01),
        "partisi pita atas kena dari focus: {hit:?}");
    assert_eq!(cam_first_hit_interior(&room,
        focus + vec3(0.0, 0.5, 0.0), FRAC_PI_2, pitch,
        10.9343f32, false), None,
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

    // 4) terlihat layar TPS ikut pitch: pitch maks jarak
    // penuh batas depan ~445 unit, pitch bawaan cap lama
    let leader = vec2(0.0, 0.0);
    let ahead = vec2(0.0, -440.0);
    assert!(cam_on_screen(ahead, leader, 0.0, TPS_PITCH_MAX,
                           TPS_DIST, 853.0),
        "440 depan pitch maks TPS di layar");
    assert!(!cam_on_screen(vec2(0.0, -490.0), leader, 0.0,
                           TPS_PITCH_MAX, TPS_DIST, 853.0),
        "490 depan pitch maks TPS di luar layar");
    assert!(cam_on_screen(ahead, leader, 0.0,
                          TPS_PITCH_DEFAULT, TPS_DIST, 853.0),
        "440 depan pitch bawaan di layar");
    assert!(!cam_on_screen(vec2(0.0, 200.0), leader, 0.0,
                           TPS_PITCH_DEFAULT, TPS_DIST, 853.0),
        "di belakang di luar layar");
    // pull-in menyusutkan batas samping juga
    assert!(!cam_on_screen(vec2(200.0, 0.0), leader, 0.0,
                           TPS_PITCH_MAX, 3.0, 853.0),
        "pull-in 3 m: samping 200 pitch maks di luar layar");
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
    assert!((t - 2.32).abs() < 0.01, "atap sumur: {t}");
    let t = top(&w, 59.97, 10.5);
    assert!((t - 2.32).abs() < 0.01, "jorokan atap sumur: {t}");
    let t = top(&w, 62.5, 10.5);
    assert!((t - 1.2).abs() < 0.01, "pagar tetap 1,2: {t}");

    // 2) samping/belakang TPS ikut pitch+jarak: jarak
    // penuh pitch maks samping ~246, belakang ~-64 unit
    let leader = vec2(0.0, 0.0);
    assert!(!cam_on_screen(vec2(300.0, 0.0), leader, 0.0,
                           TPS_PITCH_MAX, TPS_DIST, 853.0),
        "samping 300 TPS di luar layar");
    assert!(cam_on_screen(vec2(200.0, 0.0), leader, 0.0,
                          TPS_PITCH_MAX, TPS_DIST, 853.0),
        "samping 200 TPS di layar");
    assert!(!cam_on_screen(vec2(0.0, 150.0), leader, 0.0,
                           TPS_PITCH_MAX, TPS_DIST, 853.0),
        "belakang 150 TPS di luar layar");
    assert!(cam_on_screen(vec2(0.0, 50.0), leader, 0.0,
                          TPS_PITCH_MAX, TPS_DIST, 853.0),
        "belakang 50 TPS di layar");
    // batas TPS pitch bawaan: samping ~246, belakang ~-108
    assert!(cam_on_screen(vec2(215.0, 0.0), leader, 0.0,
                          TPS_PITCH_DEFAULT, TPS_DIST, 853.0));
    assert!(!cam_on_screen(vec2(235.0, 0.0), leader, 0.0,
                           TPS_PITCH_DEFAULT, TPS_DIST, 853.0));
    assert!(!cam_on_screen(vec2(0.0, 170.0), leader, 0.0,
                           TPS_PITCH_DEFAULT, TPS_DIST, 853.0));

    // 3) margin sinar di atas shake maks: sampel setinggi
    // puncak+0,40 kena (margin lama 0,35 melewatkan, shake
    // turun 0,4 lalu menembus), puncak+0,50 bebas
    assert!(CAM_RAY_MARGIN > CAM_SHAKE_MAX);
    let mut w = PcgWorld::test_blank();
    w.test_set(5, 7, TK_FENCE, 0, BI_PADANG);
    // sampel pertama di tile pagar: d2,2 y1,60=puncak+0,40
    let hit = cam_first_hit_outdoor(&w, vec3(5.5, 0.0, 5.69),
        0.0, (1.6f32 / 2.2).asin(), 21.7412f32, &[], &[], None);
    assert_eq!(hit, Some(2.2),
        "pita puncak+0,40 kena margin shake: {hit:?}");
    // sampel pertama di tile pagar: d2,6 y1,70=puncak+0,50
    let hit = cam_first_hit_outdoor(&w, vec3(5.5, 0.0, 5.33),
        0.0, (1.7f32 / 2.6).asin(), 21.7412f32, &[], &[], None);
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
               (2.9, 0.85, 1.7, 0.9, 1.8));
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
    assert_eq!(LIGHTHOUSE_TOP, 14.0);
    let (t, _) = top(&w, lx as f32 + 1.4, lz as f32);
    assert!((t - 0.3).abs() < 0.01, "alas mercusuar: {t}");
    let (t, _) = top(&w, lx as f32 + 1.7, lz as f32);
    assert!(t < 0.01, "di luar mercusuar bebas: {t}");
    // gerbang desa di arrival_tile node: tiang 3,62,
    // spanduk band melayang 2,45..3,3 (bukan top)
    w.nodes.push((20, 20, 10));
    w.test_reachable_all();
    assert_eq!(arrival_tile(&w, 1), (20, 20));
    let (t, _) = top(&w, 18.0, 20.5);
    assert!((t - GATE_TOP).abs() < 0.01, "tiang gerbang: {t}");
    assert_eq!(GATE_TOP, 4.4);
    let (t, band) = top(&w, 20.5, 20.51);
    assert!(t < 0.01, "bawah spanduk bukan top: {t}");
    assert_eq!(band, Some((3.05, 4.0)), "band spanduk");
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
    assert_eq!(LAMP_TOP, 5.16);
    let (tx, ty) = find_plaza(0);
    w.test_set(tx, ty, TK_PLAZA, 0, BI_PADANG);
    let (sx, sz) = plaza_stall_base(&w, tx, ty, true)
        .expect("lapak pasar ada");
    let (t, _) = top(&w, sx + 0.5, sz + 0.55);
    assert!((t - STALL_TOP).abs() < 0.01, "lapak pasar: {t}");
    assert_eq!(STALL_TOP, 2.65);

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
    let cam = focus + cam_offset(yaw, pitch, 21.7412f32);
    assert!(chunk_visible_fov(0, 0, cam, focus.y, yaw, pitch,
                          16.0 / 9.0, FOG_FAR, TPS_FOVY),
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
        porch.x as f32 + 4.0, (porch.y + porch.h) as f32 + 1.75,
        &mut cache);
    assert!((t - HOUSE_PORCH_TOP).abs() < 0.01,
        "teras tile selatan kedua z1+1,10: {t}");
    let (t, _) = cam_obstacle_top(&w, &[], &[], None,
        porch.x as f32 + 4.0, (porch.y + porch.h) as f32 + 1.90,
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
                          1.0821f32, 21.7412f32, 853.0),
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
               (2.1, 2.1, 2.24, 1.12));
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
        FRAC_PI_2, 0.5236f32, 10.9343f32, false);
    assert!(hit.map_or(false, |d| (d - 2.2).abs() < 0.01),
        "lemari 2,10 kena: {hit:?}");
    let hit = cam_first_hit_interior(&room, vec3(6.0, 0.0, 6.45),
        FRAC_PI_2, 0.5236f32, 10.9343f32, true);
    assert!(hit.map_or(false, |d| (d - 3.8).abs() < 0.01),
        "warung tanpa lemari: {hit:?}");
    // ambang pintu: sinar pitch 55 dari dekat keset
    // menyentuh band ambang d2,2 (persegi tipis diperlebar
    // +-0,2); sinar rendah di bawah ambang
    // lewat bebas (tes r1 keset yaw 0)
    let hit = cam_first_hit_interior(&room, vec3(5.5, 0.0, 6.6),
        0.0, 55.0f32.to_radians(), 10.9343f32, false);
    assert!(hit.map_or(false, |d| (d - 2.2).abs() < 0.01),
        "band ambang pintu kena: {hit:?}");
    // tangga ty=2 tepi emas 1,12: sinar ke selatan pitch
    // terendah dari utara tangga kena sampel d0,6
    // (tanpa obstacle tangga sinar lolos ke cutaway)
    let hit = cam_first_hit_interior(&room, vec3(2.5, 0.0, 1.5),
        0.0, 0.5236f32, 10.9343f32, false);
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
                           0.0, 2.6).is_none(),
        "depan haluan bebas layar");
    // arah haluan timur: layar ikut berputar
    assert!(boat_sail_band(vec2(0.0, 0.0), vec2(1.0, 0.0),
                           0.0, 0.0).is_some());
    assert!(boat_sail_band(vec2(0.0, 0.0), vec2(1.0, 0.0),
                           0.0, 0.5).is_none());
    // bendera puncak yard along -0,99..=-0,45: hi menutup
    // puncak kubus bendera 3,44 (+margin band 0,05 = 3,49),
    // tepat di luar rentang itu hi turun ke yard/layar
    for along in [-1.29f32, -1.0, -0.75] {
        let (_, hi) = boat_sail_band(vec2(0.0, 0.0),
            vec2(0.0, 1.0), 0.0, along)
            .expect("band bendera yard");
        assert!(hi >= 4.62 && (hi - 4.67).abs() < 0.01,
            "hi bendera along {along}: {hi}");
    }
    for along in [-1.3f32, -0.74] {
        let (_, hi) = boat_sail_band(vec2(0.0, 0.0),
            vec2(0.0, 1.0), 0.0, along)
            .expect("band di luar bendera");
        assert!(hi < 4.62,
            "di luar bendera along {along} hi {hi}");
    }
    let hit = cam_first_hit_outdoor(&w, vec3(0.0, 0.0, 0.0),
        0.0, 0.6877f32, 21.7412f32, &[], &[], boat);
    assert_eq!(hit, Some(0.6),
        "sinar kena layar perahu: {hit:?}");
    assert_eq!(cam_first_hit_outdoor(&w, vec3(0.0, 0.0, 0.0),
        0.0, 0.6877f32, 21.7412f32, &[], &[], None),
        None, "tanpa perahu sinar bebas");

    // 4) prefilter per sinar = brute-force uji titik di
    // dunia nyata (spawn kampus, 8 yaw x 3 pitch): daftar
    // kecil tidak membuang penghalang mana pun, dan ukurannya
    // jauh di bawah total bangunan/interest/POI dunia
    pcg_init_legacy(DEFAULT_SEED);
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
            for pitch in [0.5236f32, 0.6877f32,
                          1.0821f32] {
                let end = focus
                    + cam_offset(yaw, pitch, 21.7412f32);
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
                    w, focus, yaw, pitch, 21.7412f32,
                    &shops, &pois, boat);
                // brute-force: uji titik satu-satu (daftar
                // dibangun ulang per titik oleh wrapper)
                let dir = cam_offset(yaw, pitch, 1.0);
                let side = vec3(yaw.cos(), 0.0, -yaw.sin());
                let mut cache = Vec::new();
                let mut brute = None;
                let mut d = 0.2f32;
                // sampel sama persis jalur cepat, termasuk
                // sampel akhir ter-clamp ke 21.7412f32
                'luar: loop {
                    let dd = d.min(21.7412f32);
                    let taper = dd / 21.7412f32;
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
                    if d >= 21.7412f32 { break; }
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
                    0.6877f32, 21.7412f32,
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
    // Hitungan 7x7 TPS siang [20, 20, 18] jauh di bawah 49
    let focus = vec3(16.0, 0.0, 16.0);
    let pitch = TPS_PITCH_MIN;
    let cam = focus + cam_offset(0.0, pitch, TPS_DIST);
    assert!(!chunk_visible_fov(0, -3, cam, focus.y, 0.0, pitch,
                           16.0 / 9.0, FOG_FAR, TPS_FOVY),
        "cincin-3 lurus depan terpotong fog");
    assert!(!chunk_visible_fov(3, -2, cam, focus.y, 0.0, pitch,
                           16.0 / 9.0, FOG_FAR, TPS_FOVY),
        "cincin-3 samping-depan terpotong fog Euclidean");
    assert!(!chunk_visible_fov(-3, -2, cam, focus.y, 0.0, pitch,
                           16.0 / 9.0, FOG_FAR, TPS_FOVY));
    assert!(chunk_visible_fov(3, -2, cam, focus.y, 0.0, pitch,
                          16.0 / 9.0, 160.0, TPS_FOVY),
        "tanpa fog (material gagal) cincin-3 tergambar");
    assert!(!chunk_visible_fov(2, -2, cam, focus.y, 0.0, pitch,
                           16.0 / 9.0, 34.0, TPS_FOVY),
        "fog malam+badai 34 memotong (2,-2)");
    assert!(chunk_visible_fov(2, -2, cam, focus.y, 0.0, pitch,
                          16.0 / 9.0, FOG_FAR, TPS_FOVY),
        "fog siang (2,-2) masih tergambar");
    for (pitch, want_max) in [(TPS_PITCH_MIN, 20usize),
                              (TPS_PITCH_DEFAULT, 20),
                              (TPS_PITCH_MAX, 18)] {
        let cam = focus + cam_offset(0.0, pitch, TPS_DIST);
        let n = (-3..=3).flat_map(|cy| (-3..=3)
            .map(move |cx| (cx, cy)))
            .filter(|&(cx, cy)| chunk_visible_fov(
                cx, cy, cam, focus.y, 0.0, pitch,
                16.0 / 9.0, FOG_FAR, TPS_FOVY))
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
    assert!(!cam_on_screen(vec2(180.0, 0.0), leader, 0.0,
                           TPS_PITCH_MAX, TPS_DIST,
                           cam_view_w(1.0)),
        "samping 180 di luar layar aspect sempit");
    assert!(cam_on_screen(vec2(180.0, 0.0), leader, 0.0,
                          TPS_PITCH_MAX, TPS_DIST,
                          cam_view_w(4.0 / 3.0)),
        "samping 180 di layar aspect 4:3");
    let pitch = TPS_PITCH_MAX;
    let cam = focus + cam_offset(0.0, pitch, TPS_DIST);
    assert!(chunk_visible_fov(2, -1, cam, focus.y, 0.0, pitch,
                          4.0 / 3.0, FOG_FAR, TPS_FOVY),
        "chunk samping terlihat aspect 4:3");
    assert!(!chunk_visible_fov(2, -1, cam, focus.y, 0.0, pitch,
                           1.0, FOG_FAR, TPS_FOVY),
        "chunk samping terpotong aspect sempit");
    assert_eq!(sky_screen_x(-0.60, 0.0, 1000.0, 1.0), None,
        "bintang di luar FOV aspect sempit");
    assert!(sky_screen_x(-0.60, 0.0, 1000.0, 4.0 / 3.0)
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
    assert_eq!(band, Some((3.05, 4.0)),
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
        55.0f32.to_radians(), 10.9343f32, false);
    assert!(hit.map_or(false, |d| (d - 1.4).abs() < 0.01),
        "tiang pintu pelebaran kena d1,4: {hit:?}");
    let hit = cam_first_hit_interior(&room,
        vec3(5.5, 0.0, 7.0), 0.0, 1.0821f32,
        10.9343f32, false);
    assert!(hit.map_or(false, |d| (d - 2.2).abs() < 0.01),
        "ambang pintu pelebaran kena d2,2: {hit:?}");

    // 2) prop rendah: papan arah 1,5 + rak jemur 1,38 dari
    // predikat mesh yang sama (path_sign_base /
    // village_drying_base), di luar persegi bebas
    assert_eq!((SIGN_TOP, DRYING_RACK_TOP, SHRINE_STONE_TOP,
                ROCK_FORM_TOP, CAMP_TENT_TOP),
               (1.65, 1.65, 2.1, 1.5, 1.75));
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
        (49.2, 48.3, 0.9545),             // lereng tenda
        (49.7, 48.49, CAMP_TENT_TOP),   // pelebaran bidang
    ] {
        let (t, _) = cam_obstacle_top(&w, &[], &[], None,
                                      px, pz, &mut cache);
        assert!((t - want).abs() < 0.01,
            "prop titik minat ({px},{pz}): {t} != {want}");
    }
    for (px, pz) in [(30.5, 29.5), (40.5, 42.5),
                     (49.7, 50.65), (48.5, 48.3)] {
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
    let main_src = concat!(include_str!("main.rs"),
        include_str!("hud.rs"));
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
    let raw = focus + cam_offset(1.2217,
        0.5236f32, TPS_INT_MIN_DIST);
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
    let dist = cam_pull_in(10.9343f32, TPS_INT_MIN_DIST,
        cam_first_hit_interior(&room, mat, 0.0,
            0.6877f32, 10.9343f32, false));
    assert_eq!(dist, 10.9343f32, "keset jarak penuh");
    let cam = interior_cam_lift(&room,
        mat + cam_offset(0.0, 0.6877f32, dist), false);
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
    let main_src = concat!(include_str!("main.rs"),
        include_str!("hud.rs"));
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
        0.0, 0.6877f32, 21.7412f32, &[], &[],
        boat_cam_obstacle(true, pos, dir)), None,
        "aboard sejajar layar bebas pull-in");
    assert_eq!(cam_first_hit_outdoor(&w, vec3(0.0, 0.0, 0.0),
        0.0, 0.6877f32, 21.7412f32, &[], &[],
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
    let pitch = 0.5236f32;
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
    let pitch = 0.5236f32;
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
    assert!((lifted.y - 2.15).abs() < 0.001
            && (lifted.x, lifted.z) == (rx, rz),
        "di dalam lemari diangkat 2,10: {lifted:?}");
    // tepi persegi inklusif sama mesh/sinar pull-in
    let edge = vec3(rx + 0.6, IN_WARDROBE_H - 0.01, rz - 0.3);
    assert!((interior_cam_lift(&room, edge, false).y - 2.15)
            .abs() < 0.001, "tepi lemari diangkat");
    for p in [vec3(rx - 0.61, 0.3, rz), // luar persegi x
              vec3(rx, 0.3, rz + 0.31), // luar persegi z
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

    // 2) orbit_zone: panel HP revisi maks 272 (cap
    // hud_panel_layout) + margin SAFE_MARGIN 28 = 300 dari
    // tepi sisi HP; seret di panel tidak ikut orbit,
    // kedua cermin memakai 300.
    let (panel_w, ..) = hud_panel_layout(1067.0, 1.0, 900.0,
        200.0, 900.0, 200.0);
    assert_eq!(panel_w + SAFE_MARGIN, 300.0,
        "panel HP terlebar + margin = 300");
    let main_src = concat!(include_str!("main.rs"),
        include_str!("hud.rs"));
    let zone_src = main_src.split("let orbit_zone")
        .nth(1).unwrap().split("let (mut held").next().unwrap();
    assert!(zone_src.contains("p.x > view_w * s - 300.0 * s")
            && zone_src.contains("p.x < 300.0 * s")
            && !zone_src.contains("388.0"),
        "orbit_zone ambang panel HP 300 kedua cermin");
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
    let main_src = concat!(include_str!("main.rs"),
        include_str!("hud.rs"));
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
    assert_eq!(sim_lod(24.0, false), SimLod::Near);
    assert_eq!(sim_lod(24.01, false), SimLod::Mid);
    assert_eq!(sim_lod(48.0, false), SimLod::Mid);
    assert_eq!(sim_lod(48.01, false), SimLod::Far);
    assert_eq!(sim_lod(80.0, false), SimLod::Far);
    assert_eq!(sim_lod(80.01, false), SimLod::Dormant);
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
fn lod_jauh_monoton_tidak_lebih_padat_dari_dekat() {
    // bug user: jauh BANYAK, dekat SEDIKIT, patokan yang
    // sedikit. keep penuh hanya s/d 7 m, lalu 7/d supaya
    // okupansi layar (keep*d) jauh tidak melebihi dekat.
    assert_eq!(scatter_lod_keep(0.0), 1.0);
    assert_eq!(scatter_lod_keep(7.0), 1.0);
    assert!((scatter_lod_keep(14.0) - 0.5).abs() < 1e-6);
    assert!((scatter_lod_keep(28.0) - 0.25).abs() < 1e-6);
    let mut prev = 1.0f32;
    for d in (7..=70).step_by(1) {
        let k = scatter_lod_keep(d as f32);
        assert!(k <= prev + 1e-6, "naik di {d} m: {k} > {prev}");
        assert!((0.0..=1.0).contains(&k));
        // okupansi layar jauh <= patokan dekat 7 m (1,17x
        // terhadap 6 m) di semua jarak, monoton turun
        // sesudah 38 m
        assert!(scatter_screen_density(d as f32) <= 1.17,
                "jauh lebih padat di {d} m: {}",
                scatter_screen_density(d as f32));
        prev = k;
    }
    assert_eq!(scatter_lod_keep(52.0), 0.0);
    assert_eq!(scatter_lod_keep(f32::NAN), 1.0);
    // tier orang: penuh/siluet/hilang berurutan jarak
    assert_eq!(person_lod(30.0, 68.0), 0);
    assert_eq!(person_lod(30.1, 68.0), 1);
    assert_eq!(person_lod(57.0, 68.0), 1);
    assert_eq!(person_lod(60.0, 68.0), 2);
    assert_eq!(person_lod(70.0, 84.0), 1);
    // LOD orang per Grafis: Rendah siluet lebih awal
    assert_eq!(person_lod_grafis(25.0, 68.0, 0), 1);
    assert_eq!(person_lod_grafis(25.0, 68.0, 1), 0);
    assert_eq!(person_lod_grafis(35.0, 68.0, 2), 0);
    assert!(WGSL_SHADER.contains("flag 8")
        || WGSL_SHADER.contains("normal.w > 7.5"));
    // flag 8 scatter LOD diteruskan material_flag
    assert_eq!(material_flag(8.0, TX_TUFT, WHITE), 8.0);
    assert_eq!(material_flag(1.0, TX_TUFT, WHITE), 5.0);
    // tuft dekat kecil + normal atas (bukan blob silang
    // gelap raksasa): cross_bend 0,55x0,40 akar tetap
    let mut b = B::new();
    b.cross_bend(5.0, 0.0, 5.0, 0.55, 0.40, TX_TUFT,
                 WHITE, (0.2, 0.1));
    assert_eq!(b.v.len(), 8);
    for v in &b.v {
        assert_eq!((v.normal.x, v.normal.y, v.normal.z),
                   (0.0, 1.0, 0.0), "normal tuft atas");
        assert!(v.position.y <= 0.40 + 1e-6, "tuft tidak raksasa");
    }
    // akar (y=0) tidak ikut bend
    assert!(b.v.iter().filter(|v| v.position.y == 0.0)
        .all(|v| (v.position.x - 5.0).abs() <= 0.28
             && (v.position.z - 5.0).abs() <= 0.28));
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
    // save: kategori terpisah roundtrip; save lama hanya
    // quality= dimigrasi setara (shadow = quality+1);
    // field baru menang per kategori; rusak di-clamp
    let mut d = SaveData::default();
    d.gfx = GfxSettings { chunk: 2, grafis: 0, partikel: 1,
                          shadow: 0, cahaya: 2 };
    let back = save_parse(&save_serialize(&d)).unwrap();
    assert_eq!(back.gfx, d.gfx);
    // save lama: buang field baru, quality=0 -> semua
    // Rendah, shadow Rendah (1)
    let old: String = save_serialize(&d).lines()
        .filter(|l| !["chunk=", "grafis=", "partikel=",
                      "shadow=", "cahaya="].iter()
            .any(|k| l.starts_with(k)))
        .collect::<Vec<_>>().join("\n");
    assert_eq!(save_parse(&old).unwrap().gfx,
               GfxSettings::migrate(QUALITY_RENDAH));
    // tanpa quality maupun field baru = default platform
    let old2: String = old.lines()
        .filter(|l| !l.starts_with("quality="))
        .collect::<Vec<_>>().join("\n");
    assert_eq!(save_parse(&old2).unwrap().gfx,
               GfxSettings::default_platform(
                   !cfg!(target_os = "android")));
    // ekstrem di-clamp, shadow boleh 0..3
    let rusak = save_serialize(&d)
        .replace("chunk=2", "chunk=99")
        .replace("shadow=0", "shadow=99")
        .replace("cahaya=2", "cahaya=-7");
    let g = save_parse(&rusak).unwrap().gfx;
    assert_eq!((g.chunk, g.shadow, g.cahaya), (2, 3, 0));
    // field baru rusak non-angka: jatuh ke migrasi
    // quality lama, kategori lain tetap dari field baru
    let rusak2 = save_serialize(&d)
        .replace("grafis=0", "grafis=abc");
    let g2 = save_parse(&rusak2).unwrap().gfx;
    assert_eq!(g2.grafis, QUALITY_RENDAH); // quality=0 lama
    assert_eq!(g2.chunk, 2);
    // kombinasi ekstrem aman: chunk Tinggi + grafis
    // Rendah + shadow Mati + cahaya/partikel Rendah, dan
    // semua Tinggi: fog tidak melewati tepi chunk
    for gfx in [GfxSettings { chunk: 2, grafis: 0,
                              partikel: 0, shadow: 0,
                              cahaya: 0 },
                GfxSettings { chunk: 2, grafis: 2,
                              partikel: 2, shadow: 3,
                              cahaya: 2 },
                GfxSettings { chunk: 0, grafis: 2,
                              partikel: 2, shadow: 3,
                              cahaya: 2 }] {
        let (r, fn_, ff) = chunk_preset(gfx.chunk);
        assert!(fn_ < ff && ff < r as f32 * 32.0 + 16.0,
                "fog chunk {gfx:?}");
        assert_eq!(shadow_preset(gfx.shadow).is_none(),
                   gfx.shadow == 0);
        let (pm, sp, rk, ek) = cahaya_preset(gfx.cahaya);
        assert!(pm >= 1 && rk > 0.0 && ek > 0.0 && sp == (gfx.cahaya > 0));
        assert!(grafis_preset(gfx.grafis).0 <= 1.0);
        assert!(partikel_env_cap(gfx.partikel) > 0);
    }
    assert_eq!(shadow_name(0), "Mati");
    assert_eq!(shadow_next(3), 0);
    assert_eq!(local_shadow_on(0), (false, false));
    assert_eq!(local_shadow_on(2), (true, false));
    assert_eq!(local_shadow_on(3), (true, true));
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
    pcg_init_legacy(DEFAULT_SEED);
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
    // layout Pengaturan 15 kartu tiga kolom: di dalam panel, tidak
    // tumpang tindih, petunjuk di bawah baris terakhir
    for view_w in [640.0f32, 853.0, 960.0, 1067.0] {
        let lay = settings_layout(view_w, 1.0, 0.0);
        assert_eq!(lay.rows.len(), SETTINGS_N);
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
    assert_eq!(cam_mode_clamp(2), CAM_MODE_TPS_R);
    assert_eq!(cam_mode_clamp(9), CAM_MODE_TPS_R);
    assert_eq!(cam_mode_next(0), 1);
    assert_eq!(cam_mode_next(1), 0);
    assert_eq!(cam_mode_next(2), 1); // 2 migrasi 0 lalu siklus
    assert_eq!(cam_mode_next(9), 1);
    assert_eq!(cam_mode_name(0), "TPS Kanan");
    assert_eq!(cam_mode_name(1), "TPS Kiri");
    assert_eq!(cam_mode_name(2), "TPS Kanan");
    assert_eq!(cam_shoulder_sign(0), 1.0);
    assert_eq!(cam_shoulder_sign(1), -1.0);
    assert_eq!(cam_shoulder_sign(2), 1.0);
    assert_eq!(cam_shoulder_swap(0), 1);
    assert_eq!(cam_shoulder_swap(1), 0);
    assert_eq!(cam_shoulder_swap(2), 1); // 2 migrasi 0 lalu swap
    // rig TPS: jarak/pitch/FOV/fokus/bahu persis angka agent;
    // mode 2 lama bermigrasi TPS Kanan di semua fungsi
    assert_eq!(cam_effective(0.0, TPS_PITCH_DEFAULT,
                                  false),
               (0.0, TPS_PITCH_DEFAULT, TPS_DIST));
    assert_eq!(cam_effective(PI, 9.0, true).1,
               TPS_PITCH_MAX);
    assert_eq!(cam_effective(PI, -9.0, true),
               (PI, TPS_PITCH_MIN, TPS_INT_DIST));
    assert_eq!(cam_effective(PI, TPS_PITCH_DEFAULT,
                                  false),
               cam_effective(PI, TPS_PITCH_DEFAULT, false));
    assert_eq!(cam_effective(PI, TPS_PITCH_DEFAULT,
                                  true),
               cam_effective(PI, TPS_PITCH_DEFAULT, true));
    assert_eq!(cam_fovy(), 58.0);
    assert_eq!(cam_fovy(), 58.0);
    assert_eq!(cam_focus_h(), 1.55);
    assert_eq!(cam_focus_h(), 1.55);
    assert_eq!(cam_focus_h(), 1.55);
    assert_eq!(cam_min_dist(false), 0.55);
    assert_eq!(cam_min_dist(true), 0.55);
    assert_eq!(cam_pitch_default(), TPS_PITCH_DEFAULT);
    assert_eq!(cam_pitch_default(), TPS_PITCH_DEFAULT);
    assert_eq!(cam_clamp_pitch(f32::NAN),
               TPS_PITCH_DEFAULT);
    // drag TPS: pitch clamp TPS, yaw interior bebas
    let (y, pi) = cam_drag(0.0, TPS_PITCH_DEFAULT,
        vec2(10000.0, -10000.0), 1.0, false);
    assert!(y.abs() <= PI && pi == TPS_PITCH_MAX);
    let (_, pi) = cam_drag(0.0, TPS_PITCH_DEFAULT,
        vec2(0.0, 10000.0), 1.0, false);
    assert_eq!(pi, TPS_PITCH_MIN);
    let (y, _) = cam_drag(0.0, TPS_PITCH_DEFAULT,
        vec2(10000.0, 0.0), 1.0, false);
    assert!(y.abs() <= PI);
    // bahu: kanan yaw0 = +x timur, kiri -x, mode 2 = kanan;
    // pull-in menyusut min 35%
    assert_eq!(cam_shoulder_vec(0.0, 0, TPS_DIST, TPS_DIST),
               vec3(TPS_SHOULDER, 0.0, 0.0));
    assert_eq!(cam_shoulder_vec(0.0, 1, TPS_DIST, TPS_DIST),
               vec3(-TPS_SHOULDER, 0.0, 0.0));
    assert_eq!(cam_shoulder_vec(0.0, 2, TPS_DIST, TPS_DIST),
               vec3(TPS_SHOULDER, 0.0, 0.0));
    let shrunk = cam_shoulder_vec(0.0, 0, TPS_MIN_DIST,
                                  TPS_DIST);
    assert!((shrunk.x - TPS_SHOULDER * 0.35).abs() < 1e-6);
    // aim = cam forward tanah; kerucut assist TPS 60 derajat
    assert_eq!(cam_forward2(0.0), vec2(0.0, -1.0));
    assert!((cam_forward2(PI / 2.0) - vec2(-1.0, 0.0))
        .length() < 1e-6);
    assert_eq!(TPS_AIM_DOT, 0.5);
    // fraksi hero TPS luar/interior dalam pita terbaca
    let f = cam_hero_screen_frac(TPS_DIST);
    assert!((0.28..=0.32).contains(&f), "TPS frac {f}");
    let fi = cam_hero_screen_frac(TPS_INT_DIST);
    assert!((0.52..=0.58).contains(&fi), "TPS int {fi}");
    // crosshair: 4 segmen simetris celah di pusat
    let seg = crosshair_segments(400.0, 240.0, 7.0, 11.0);
    assert_eq!(seg[0], (vec2(382.0, 240.0), vec2(393.0, 240.0)));
    assert_eq!(seg[1], (vec2(407.0, 240.0), vec2(418.0, 240.0)));
    assert_eq!(seg[2], (vec2(400.0, 222.0), vec2(400.0, 233.0)));
    assert_eq!(seg[3], (vec2(400.0, 247.0), vec2(400.0, 258.0)));
    // save: roundtrip TPS Kiri; save lama Orbit Lama (2),
    // tanpa field, rusak, ekstrem, negatif semua migrasi
    // aman ke TPS Kanan
    let mut d = SaveData::default();
    assert_eq!(d.cam_mode, CAM_MODE_TPS_R);
    d.cam_mode = CAM_MODE_TPS_L;
    assert_eq!(save_parse(&save_serialize(&d)).unwrap()
        .cam_mode, CAM_MODE_TPS_L);
    let old = save_serialize(&d).lines()
        .filter(|l| !l.starts_with("cam_mode="))
        .collect::<Vec<_>>().join("\n");
    assert_eq!(save_parse(&old).unwrap().cam_mode,
               CAM_MODE_TPS_R);
    d.cam_mode = 2;
    assert!(save_serialize(&d).contains("cam_mode=0"),
        "serialize mode lama menulis TPS Kanan");
    d.cam_mode = CAM_MODE_TPS_L;
    for v in ["2", "99", "xx", "-1"] {
        let bad = save_serialize(&d)
            .replace("cam_mode=1", &format!("cam_mode={v}"));
        assert_eq!(save_parse(&bad).unwrap().cam_mode,
                   CAM_MODE_TPS_R, "cam_mode={v} migrasi");
    }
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
    // layout: Pengaturan 15 kartu + bind 24 aksi + reset
    for view_w in [640.0f32, 853.0, 1067.0] {
        let set = settings_layout(view_w, 1.0, 0.0);
        assert_eq!(set.rows.len(), SETTINGS_N);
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
    assert!(cam_on_screen(vec2(0.0, -300.0), vec2(0.0, 0.0),
        0.0, TPS_PITCH_DEFAULT, TPS_DIST, 853.0));
    assert!(!cam_on_screen(vec2(0.0, 300.0), vec2(0.0, 0.0),
        0.0, TPS_PITCH_DEFAULT, TPS_DIST, 853.0));
}

#[test]
fn tps_review_crosshair_pullin_settings_perahu_pendamping_strafe() {
    use std::f32::consts::{FRAC_PI_2, PI};
    // 1) pitch TPS rendah: musuh di depan terlihat di
    // -20/-15/-14 derajat (dep+half<=0 dulu membalik
    // fwd_min), belakang jauh tetap di luar, dekat di dalam
    for deg in [-20.0f32, -15.0, -14.0] {
        assert!(cam_on_screen(vec2(0.0, -300.0),
            vec2(0.0, 0.0), 0.0, deg.to_radians(), TPS_DIST,
            853.0), "depan pitch {deg}");
    }
    assert!(!cam_on_screen(vec2(0.0, 300.0),
        vec2(0.0, 0.0), 0.0, TPS_PITCH_MIN, TPS_DIST,
        853.0));
    assert!(cam_on_screen(vec2(0.0, 100.0),
        vec2(0.0, 0.0), 0.0, TPS_PITCH_MIN, TPS_DIST,
        853.0));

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
    assert_eq!(hero_close_alpha(0.55), 0.55);
    assert_eq!(hero_close_alpha(0.7), 0.55);
    assert!((hero_close_alpha(1.15) - 0.775).abs() < 1e-6);
    assert_eq!(hero_close_alpha(1.6), 1.0);
    assert_eq!(hero_close_alpha(TPS_DIST), 1.0);
    assert_eq!(hero_close_alpha(0.55), 0.55); // mode 2 migrasi TPS

    // 3) aim ikut hadap karakter semua mode: terdekat di
    // kerucut depan menang, belakang/samping >69 derajat
    // ditolak (bukan snap kamera/crosshair)
    pcg_init_legacy(DEFAULT_SEED);
    let from = vec2(0.0, 10.0 * T);
    let facing = vec2(1.0, 0.0);
    let near = (from + vec2(100.0, 10.0), vec2(0.0, 0.0), 1.0);
    let behind = (from + vec2(-50.0, 10.0), vec2(0.0, 0.0), 1.0);
    let dir = aim_direction_facing(
        [behind, near].into_iter(), from, facing,
        540.0, 620.0, BOW_AIM_DOT);
    assert!(dir.x > 0.99, "depan terdekat: {dir:?}");
    let dir = aim_direction_facing(
        [behind].into_iter(), from, facing,
        540.0, 620.0, BOW_AIM_DOT);
    assert_eq!(dir, facing);
    assert_eq!(cam_shoulder_off2(0.0, 2), vec2(TPS_SHOULDER * T, 0.0));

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
    assert!(crosshair_visible(false));
    assert!(!crosshair_visible(true));
    assert!(crosshair_visible(false)); // mode 2 migrasi TPS
    assert_eq!(boat_focus_u(true, vec2(100.0, 100.0),
        vec2(100.0, 100.0), vec2(0.0, -1.0)),
        vec2(100.0, 100.0 + T));
    assert_eq!(boat_focus_u(false, vec2(100.0, 100.0),
        vec2(100.0, 100.0), vec2(0.0, -1.0)),
        vec2(100.0, 100.0));
    assert_eq!(boat_focus_u(true, vec2(100.0, 100.0),
        vec2(100.0, 100.0), vec2(0.0, -1.0)),
        vec2(100.0, 100.0 + T)); // mode 2 migrasi TPS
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
        TPS_PITCH_DEFAULT, TPS_DIST, 853.0));
    assert!(!entity_on_screen(vec2(0.0, 600.0), focus, 0.0,
        TPS_PITCH_DEFAULT, TPS_DIST, 853.0));
    assert!(!entity_on_screen(vec2(900.0, -300.0), focus,
        0.0, TPS_PITCH_DEFAULT, TPS_DIST, 853.0));
    assert!(entity_on_screen(vec2(0.0, 100.0), focus, 0.0,
        TPS_PITCH_DEFAULT, TPS_DIST, 853.0));

    // 12) hint bahu dari key_label binding nyata
    let main_src = concat!(include_str!("main.rs"),
        include_str!("hud.rs"));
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
               (5.4, 58.0, 0.42));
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
    // aboard tidak; mode 2 lama = TPS Kanan
    assert!(!crosshair_ranged(false, 0, true));
    assert!(!crosshair_ranged(false, 1, true));
    assert!(!crosshair_ranged(false, 2, false));
    assert!(crosshair_ranged(false, 2, true));
    assert!(crosshair_ranged(false, 3, true));
    assert!(!crosshair_ranged(true, 2, true));
    assert!(crosshair_ranged(false, 2, true));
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
    // hitstop: block 2-3 frame, kena 45 ms, finisher 70 ms
    assert!((souls_hitstop(0, false) * 60.0 - 2.0).abs() < 0.01);
    assert!((souls_hitstop(0, true) * 60.0 - 3.0).abs() < 0.01);
    assert_eq!(souls_hitstop(1, false), 0.045);
    assert_eq!(souls_hitstop(2, false), 0.070);
    assert!(souls_hitstop(2, false) < 1.0 / 12.0);
    // jenis ayunan bergantian H/V/putar, basis Lv1 semua ada
    let kinds: Vec<u8> = (0..9).map(sword_swing_kind).collect();
    assert_eq!(kinds, vec![0, 1, 2, 1, 0, 2, 1, 0, 2]);
    // grip dua tangan: tangan kiri dekat kanan saat ayun/guard
    for (atk, guard) in [(0.5, false), (-1.0, true), (-1.0, false)] {
        let (r, l) = hand_anchors_ex(0, atk, -1.0, guard, 0.0,
            0.0, 0.0, 0.0, false, false, 1, 1.0, 1.0, false, 0.0, 0);
        let d = ((r.0 - l.0).powi(2) + (r.1 - l.1).powi(2)
            + (r.2 - l.2).powi(2)).sqrt();
        assert!(d < 0.30, "grip dua tangan {atk} {guard}: {d}");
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
    // greatsword diperlambat perintah user, damage tetap:
    // DPS basis turun 6,9 -> 4,85, di bawah tombak
    assert!((4.5..5.2).contains(&dps(&COMBO, 3)),
            "DPS pedang basis {}", dps(&COMBO, 3));
    assert!(dps(&SPEAR_COMBO, 3) > dps(&COMBO, 3));
    // tangan kiri selalu di gagang (dua tangan permanen)
    let (r_guard, l_guard) = hand_anchors_ex(0, -1.0, -1.0,
        true, 0.0, 0.0, 0.0, 0.0, false, false, 0, 1.0, 1.0,
        false, 0.0, 0);
    assert!((r_guard.0 - l_guard.0).abs() < 0.30
        && (r_guard.1 - l_guard.1).abs() < 0.30,
        "grip guard {r_guard:?} vs {l_guard:?}");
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
    // anticipation kosong: berat dari pose+suara saja
    assert!(sword_fx_plan(SWORD_FX_ANTICIPATION, c, dir,
        0, false, true, false, 1, 0.20).is_empty());
    // action HANYA angin tipis: tanpa spark/darah/daun
    for step in 0..9u8 {
        let act = sword_fx_plan(SWORD_FX_ACTION, c, dir,
            step, step == 8, true, false, 2, 0.20);
        assert!(!act.is_empty());
        assert!(act.iter().all(|p| p.fx == FX_TRAIL
            && p.color.3 <= 0.34 && p.life <= 0.18), "step {step}");
    }
    let act = sword_fx_plan(SWORD_FX_ACTION, c, dir,
        0, false, true, false, 1, 0.20);
    let fin = sword_fx_plan(SWORD_FX_ACTION, c, dir,
        8, true, true, false, 1, 0.20);
    assert!(fin.len() > act.len());
    // tusuk: angin garis koridor sempit saja
    let thr = sword_fx_plan(SWORD_FX_ACTION, c, dir,
        0, false, true, true, 1, 0.20);
    assert!(thr.iter().all(|p| p.fx == FX_TRAIL
        && (p.pos.y - c.y).abs() <= 8.0 && p.pos.x > c.x));
    // impact (hanya saat kena): darah merah + percikan besi
    let imp = sword_fx_plan(SWORD_FX_IMPACT, c, dir,
        0, false, true, false, 2, 0.0);
    assert!(imp.iter().any(|p| p.fx == FX_IMPACT
        && p.color.0 > 0.5 && p.color.1 < 0.2));
    assert!(imp.iter().any(|p| p.fx == FX_SPARK
        && p.color.0 > 0.9 && p.color.1 > 0.5));
    assert!(imp.iter().all(|p| p.fx == FX_IMPACT
        || p.fx == FX_SPARK));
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
    let stride = sword_fx_stride(fin.len(), 8);
    assert_eq!(stride.len(), 8);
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
    assert!(sword_fx_plan(SWORD_FX_ANTICIPATION, c, dir,
        0, false, true, true, 1, 0.276).is_empty());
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
    let main_src = concat!(include_str!("main.rs"),
        include_str!("hud.rs"));
    for needle in ["Dipakai", "Belum punya", "koin di warung",
                   "Kontrol & kamera", "Grafis (pisah)", "Lainnya",
                   "Jarak chunk", "Partikel", "Bayangan", "Cahaya",
                   "Mode kidal", "Grafis",
                   "Kamu di ", "Ketuk desa atau titik",
                   "Tugas: kembali",
                   "Benteng", "selalu dua tangan"] {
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
    // tiga kolom: kontrol -> grafis terpisah -> lainnya
    assert_eq!(settings_nav(0, 3), 11);
    assert_eq!(settings_nav(11, 2), 0);
    assert_eq!(settings_nav(11, 3), 2);
    assert_eq!(settings_nav(14, 3), 9);
    assert_eq!(settings_nav(11, 1), 3);
    assert_eq!(settings_nav(13, 1), 14);
    assert_eq!(settings_nav(14, 1), 10);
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
    assert_eq!(hero_style(0, 0).hat, 8, "Muse helm zirah crest Paluwala");
    assert!(hero_style(0, 0).armor && !hero_style(1, 0).armor);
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
    // cahaya malam tidak flat: bulan + shadow terbaca,
    // ambient di bawah cahaya arah (kontras dimensi)
    let night = sun_light(0.0, 0.0);
    assert!(night.shadow_strength > 0.5);
    assert!(night.color[2] > night.ambient_sky[2]);
    assert!(night.ambient_sky[2] > night.ambient_ground[2]);
    assert!(emissive_strength(0.1, 1.0) > 0.7);
    assert!(emissive_strength(0.8, 0.0) < 0.05);
    // kontinuitas senja/fajar: arah+warna tidak teleport
    for h in [19.19f32, 19.21, 19.49, 19.51, 4.49, 4.51, 4.99, 5.01] {
        let a = sun_light(h, 0.0);
        let b = sun_light(h + 0.02, 0.0);
        // dir boleh flip hanya saat cahaya redup (bulan
        // terbit/terbenam, intensitas sin->0)
        if a.color[2] > 0.08 && b.color[2] > 0.08 {
            assert!((a.dir[0] - b.dir[0]).abs() < 0.2, "dir lompat {h}");
        }
        assert!((a.color[2] - b.color[2]).abs() < 0.1, "warna lompat {h}");
    }
    assert!(crate::wgpu_render::cascade_interval(384, 1) > crate::wgpu_render::cascade_interval(384, 0));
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

    // 4. Tekstur partikel 32x32: TX_SMOKE multi-nada & TX_EMBER silang bintang ber-alpha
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
    // atenuasi linear: setengah range = 0.5 persis
    assert!((a5 - 0.5).abs() < 1e-6 && (a0 - 1.0).abs() < 1e-6);
    assert!(pt.shadow_enabled); // gate preset di renderer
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
    // optimasi 2026-12-17 (angka agent): atlas menyusut,
    // render-scale naik bersama kualitas, tap PCF tetap
    // 2/3/4 sebagai kode pola shader (4/4/8 tap nyata)
    assert_eq!((r.shadow_res, s.shadow_res, t.shadow_res),
               (384, 640, 768));
    assert!(r.render_scale < s.render_scale
        && s.render_scale < t.render_scale
        && t.render_scale <= 1.0);
    assert_eq!((r.shadow_pcf, s.shadow_pcf, t.shadow_pcf),
               (2, 3, 4));
}

#[test]
fn cascade_mvp_pusat_dan_clamp_tile_device() {
    // clamp atlas: cascade dikurangi sebelum tile <512
    assert_eq!(crate::wgpu_render::shadow_tile_clamp(768, 4, 2048),
               (512, 4));
    assert_eq!(crate::wgpu_render::shadow_tile_clamp(640, 3, 4096),
               (640, 3));
    assert_eq!(crate::wgpu_render::shadow_tile_clamp(384, 2, 2048),
               (384, 2));
    assert_eq!(crate::wgpu_render::shadow_tile_clamp(768, 4, 1024),
               (512, 2));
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

#[test]
fn halo_pijar_siang_mati_skala_cap_flicker_inti_hdr() {
    // siang mati total (tidak washout), fajar screenshot
    // 05:26 (night_factor ~0,69) sudah penuh, malam penuh
    assert_eq!(halo_night_k(0.0), 0.0);
    assert_eq!(halo_night_k(f32::NAN), 0.0);
    assert!(halo_night_k(night_factor(5.43)) > 0.95);
    assert_eq!(halo_night_k(1.0), 1.0);
    assert!(halo_night_k(0.3) > 0.0
        && halo_night_k(0.3) < halo_night_k(0.6));
    // skala per Cahaya x Grafis: Rendah/Rendah paling
    // kecil/redup/sedikit, monoton naik ke Tinggi/Tinggi
    let lo = halo_preset(0, 0);
    let mid = halo_preset(1, 1);
    let hi = halo_preset(2, 2);
    assert_eq!(lo.0, 15);
    assert!(lo.0 < mid.0 && mid.0 < hi.0, "{lo:?} {mid:?} {hi:?}");
    assert!(lo.1 < mid.1 && mid.1 < hi.1);
    assert!(lo.2 < mid.2 && mid.2 < hi.2);
    assert_eq!(halo_preset(9, 9), hi, "preset rusak ter-clamp");
    // flicker deterministik terbatas +-11%, beda fase
    // tidak serempak, waktu rusak = stabil
    for phase in [0.0f32, 1.7, 4.2] {
        for i in 0..200 {
            let f = halo_flicker(phase, i as f32 * 0.037);
            assert!((0.89..=1.11).contains(&f), "{f}");
        }
    }
    assert_ne!(halo_flicker(0.0, 1.0), halo_flicker(2.0, 1.0));
    assert_eq!(halo_flicker(f32::NAN, 1.0), 1.0);
    // inti emissive: kaca biru 16px + kaca hangat 32px
    // jadi hangat >1 malam, kusen gelap tidak menyala,
    // siang (strength 0) nol persis
    let es = emissive_strength(0.12, 0.69) * 0.6; // Cahaya Rendah
    let blue = emissive_core([96.0/255.0, 140.0/255.0,
                              190.0/255.0], es);
    assert!(blue[0] > 0.55 && blue[0] > blue[2] * 3.0,
            "inti biru harus hangat: {blue:?}");
    let warm = emissive_core([1.0, 209.0/255.0, 97.0/255.0], es);
    assert!(warm[0] > 1.0, "inti 32px >1: {warm:?}");
    let frame = emissive_core([0.30, 0.20, 0.12], es);
    assert!(frame[0] < 0.02, "kusen ikut menyala: {frame:?}");
    assert_eq!(emissive_core([1.0, 1.0, 1.0], 0.0), [0.0; 3]);
    // cap terdekat: kandidat jauh dibuang, yang teremit
    // persis cap dan semuanya yang terdekat; 1 halo =
    // 4 vertex/2 tri flag 9
    let mut arr = [HaloSrc::EMPTY; 64];
    let mut nh = 0usize;
    for i in 0..64 {
        halo_push(&mut arr, &mut nh, Vec3::ZERO, HaloSrc {
            pos: vec3(i as f32 + 1.0, 1.0, 0.0),
            radius: 1.0, col: HALO_WARM, k: 1.0,
            phase: -1.0, d2: 0.0 });
    }
    let mut hb = B::new();
    let (right, up) = halo_axes(0.0, 0.5);
    assert!((right.length() - 1.0).abs() < 1e-5
        && (up.length() - 1.0).abs() < 1e-5
        && right.dot(up).abs() < 1e-5);
    let emitted = halo_emit(&mut hb, &mut arr[..nh],
        lo.0, lo.1, lo.2, right, up, 1.0);
    assert_eq!(emitted, lo.0);
    assert_eq!(hb.v.len(), lo.0 * 4);
    assert_eq!(hb.i.len(), lo.0 * 6);
    assert!(hb.v.iter().all(|v| v.normal.w == 9.0));
    // pusat halo teremit = kandidat terdekat (x <= cap)
    assert!(hb.v.iter().all(|v| v.position.x
        <= lo.0 as f32 + 1.0));
    assert_eq!(material_flag(9.0, TX_WINDOW, WHITE), 9.0);
    assert_eq!(material_flag(8.0, TX_TUFT, WHITE), 8.0);
    // shader: halo radial tanpa sample + emissive hangat;
    // renderer additive depth-test/no-write (string gate,
    // perilaku GPU diverifikasi headless + HP)
    let sh = crate::wgpu_render::SHADER;
    assert!(sh.contains("mat_flag(v.normal.w) > 8.5"));
    assert!(sh.contains("vec3<f32>(1.45, 0.88, 0.40)"));
    let wg = include_str!("wgpu_render.rs");
    assert!(wg.contains("pipe3d_add = mk_pipe(false,"));
    assert!(wg.contains("dst_factor: wgpu::BlendFactor::One"));
}

#[test]
fn revisi_ui_gradient_strip_modal_sembunyi_tanpa_orbit() {
    // Gradient kartu = strip horizontal (warna fungsi y),
    // bukan fan dari pusat yang membentuk envelope/V.
    let plat = include_str!("platform.rs");
    let grad = plat.split("pub(crate) fn draw_rounded_gradient")
        .nth(1).unwrap().split("pub(crate) fn").next().unwrap();
    assert!(grad.contains("Strip horizontal")
        && !grad.contains("cx"), "gradient strip vertikal");
    assert!(plat.contains("measure_cache"),
        "measure_text ter-cache (target ui <= 2ms)");
    // Modal terbuka: HUD belakang tidak digambar.
    let hud = include_str!("hud.rs");
    let dh = hud.split("pub(crate) fn draw_hud")
        .nth(1).unwrap();
    assert!(dh[..900].contains("bag_open")
        && dh[..900].contains("return;"),
        "HUD disembunyikan saat modal");
    // Tidak ada teks Orbit lama tersisa di UI.
    let all = concat!(include_str!("hud.rs"),
        include_str!("draw.rs"), include_str!("main.rs"));
    assert!(!all.contains("Orbit lama")
        && !all.contains("orbit lama"), "teks orbit lama hilang");
    // Homescreen: menu masuk halus, scene splash utuh.
    let draw = include_str!("draw.rs");
    assert!(draw.contains("Menu masuk halus sesudah splash")
        && draw.contains("ui_transform_reset();"),
        "entrance homescreen");
}
