// HUD + panel UI (dipisah dari main.rs 2026-12-17,
// behavior-preserving): kontrol sentuh, pengaturan,
// tas, suara, binding, dan draw_hud utama. Layout dan
// angka tidak berubah.
use crate::*;

impl Game {
    pub(crate) fn grind_line(&self) -> String {
        let (htx, hty) = self.player_tile();
        let bi = biome(htx, hty);
        let zone = if let Some(i) = &self.world.interior {
            if i.floor == 1 { "Dalam bangunan lantai 2".to_string() }
            else { "Dalam bangunan".to_string() }
        } else {
            format!("{} Zona Lv{}", BIOME_NAMES[bi.min(BIOME_COUNT - 1)],
                zone_level(self.player.hero_pos[self.player.leader]
                    .length() / T, bi,
                    ground_y(self.player.hero_pos[self.player.leader])))
        };
        format!("Lv{} XP {}/{} - {} - Kill {} - Inti {}",
            self.progress.level, self.progress.xp,
            if self.progress.level >= LEVEL_MAX { 0 }
            else { xp_to_next(self.progress.level) },
            zone, self.progress.kills, self.progress.inti)
    }
    // bantuan kontrol keyboard desktop (F1): tabel dua kolom,
    // label eksplisit (game-ui-ux), panel pause lembut
    pub(crate) fn draw_controls(&mut self, fr: &Frame) {
        let w = (760.0 * fr.s).min(fr.view_w * fr.s - 24.0 * fr.s);
        let x = (fr.view_w * fr.s - w) / 2.0;
        let y = fr.oy + 34.0 * fr.s;
        let h = 412.0 * fr.s;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
            Color::new(0.02, 0.02, 0.02, 0.86));
        ff_panel(x, y, w, h, fr.s);
        draw_text(if self.settings.pad_active {
                "Kontrol Gamepad + Keyboard" } else { "Kontrol Keyboard" },
                  x + 20.0 * fr.s,
                  y + 38.0 * fr.s, 26.0 * fr.s, WHITE);
        draw_text("F1 / Esc: tutup", x + w - 170.0 * fr.s,
                  y + 38.0 * fr.s, 17.0 * fr.s,
                  Color::new(0.85, 0.90, 1.0, 0.95));
        // satu sumber key_help (draw.rs): binding nyata +
        // cadangan aktif; gamepad di kaki panel
        let (left, right) = key_help(&self.settings.bindings);
        let foot = if self.settings.pad.connected {
                if self.progress.weapon == 1 {
                    "Gamepad: stik kiri gerak - X serang - RB/RT skill - LB parry - B dash/kembali - A lompat/konfirmasi - Y konteks - Dpad atas 2T 1x - stik kanan kamera".to_string()
                } else {
                    "Gamepad: stik kiri gerak - X serang - RB/RT skill - LB parry - B dash/kembali - A lompat/konfirmasi - Y konteks - Dpad atas Anti-Sihir - stik kanan kamera".to_string()
                }
            } else if self.settings.pad_reader.permission_denied {
                "Gamepad belum terbaca: beri izin /dev/input/js* (grup input), lalu colok ulang".to_string()
            } else {
                format!("Seret kamera TPS - {} lock-on (seret: ganti target) - {} ganti bahu - Pengaturan: mode/sensitivitas/balik Y",
                        key_label(&self.settings.bindings,
                                  ACT_LOCK),
                        key_label(&self.settings.bindings,
                                  ACT_SHOULDER))
            };
        draw_text_fit(&foot, x + 20.0 * fr.s, y + h - 16.0 * fr.s,
                      16.0 * fr.s, w - 40.0 * fr.s,
                      Color::new(0.85, 0.95, 0.85, 0.95));
        let col_w = (w - 40.0 * fr.s) / 2.0;
        for (col, rows) in [left, right].iter().enumerate() {
            let cx = x + 20.0 * fr.s + col as f32 * col_w;
            for (i, (key, what)) in rows.iter().enumerate() {
                let ry = y + (70.0 + i as f32 * 24.0) * fr.s;
                draw_text_fit(key, cx, ry, 18.0 * fr.s,
                              118.0 * fr.s,
                              Color::new(1.0, 0.92, 0.55, 1.0));
                draw_text_fit(what, cx + 124.0 * fr.s, ry,
                              17.0 * fr.s, col_w - 128.0 * fr.s,
                              WHITE);
            }
        }
    }
    // subpanel Kontrol/Rebinding (Codixel: panel FF sama,
    // baris datar, bingkai emas pilihan, tanpa gradien)
    pub(crate) fn draw_bindings(&mut self, fr: &Frame) {
        let (panel, rows, _close, msg_r) =
            bind_layout(fr.view_w, fr.s, fr.oy);
        let (x, y, w, h) = panel;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
            Color::new(0.02, 0.02, 0.02, 0.86));
        ff_panel(x, y, w, h, fr.s);
        pixel_icon(11, x + 30.0 * fr.s, y + 30.0 * fr.s,
                   fr.s * 0.8, WHITE);
        draw_text("Kontrol / Rebinding", x + 52.0 * fr.s,
                  y + 38.0 * fr.s, 26.0 * fr.s, WHITE);
        draw_text("X", x + w - 34.0 * fr.s, y + 38.0 * fr.s,
                  26.0 * fr.s, Color::new(1.0, 0.75, 0.65, 1.0));
        // kepala jujur per platform; cadangan aktif tampil
        // per baris lewat key_label
        let head = if !DESKTOP {
            "Ketuk/Enter: ganti tombol - bentrok tukar - Esc/Back/ketuk batal - pad Android: tombol tetap, Dpad gerak/navigasi, stik analog belum".to_string()
        } else if self.settings.pad_reader.permission_denied
            && !self.settings.pad.connected {
            "Gamepad belum terbaca: izin /dev/input/js* (grup input) lalu colok ulang - Esc/ketuk batal".to_string()
        } else if self.settings.pad.connected {
            "Klik/Enter/A: ganti tombol - bentrok tukar - Esc/B/ketuk batal - gamepad terhubung, tombol pad tetap".to_string()
        } else {
            "Klik/Enter: ganti tombol - bentrok tukar - Esc/ketuk batal - cadangan per baris + panah".to_string()
        };
        draw_text_fit(&head, x + 20.0 * fr.s, y + 64.0 * fr.s,
                      16.0 * fr.s, w - 40.0 * fr.s,
                      Color::new(0.85, 0.90, 1.0, 0.95));
        for i in 0..ACT_N + 1 {
            let r = rows[i];
            let capturing = self.settings.bind_capture
                && self.settings.bind_sel % (ACT_N + 1) == i;
            ui_card(r, fr.s, if capturing { 1 }
                else if i == ACT_N { 3 } else { 0 });
            if self.settings.bind_sel % (ACT_N + 1) == i {
                draw_rounded_lines(r.0 - 3.0 * fr.s, r.1 - 3.0 * fr.s,
                    r.2 + 6.0 * fr.s, r.3 + 6.0 * fr.s,
                    14.0 * fr.s, 3.0 * fr.s, WHITE);
            }
            let label = if i == ACT_N {
                if self.settings.bind_reset_confirm {
                    "Yakin reset? Tekan lagi untuk konfirmasi".into()
                } else {
                    "Reset semua binding ke bawaan".into()
                }
            } else if capturing {
                format!("{}: tekan tombol...", ACT_NAMES[i])
            } else {
                // label pad hanya tombol yang ada di platform
                let pad = if i == ACT_TWOHAND && DESKTOP {
                    " [pad: Dpad Atas 2x]".to_string()
                } else if i == ACT_SPRINT && DESKTOP {
                    " [Stik Mentok]".to_string()
                } else if pad_button(i).is_none() {
                    // tidak ada tombol pad bebas: jujur di label
                    " [pad: tidak ada]".to_string()
                } else {
                    pad_button(i)
                        .filter(|b| pad_label_available(*b, !DESKTOP))
                        .map_or(String::new(),
                            |b| format!(" [{}]", pad_button_name(b)))
                };
                format!("{}: {}{}", ACT_NAMES[i],
                        key_label(&self.settings.bindings, i), pad)
            };
            draw_text_fit(&label, r.0 + 12.0 * fr.s,
                          r.1 + r.3 / 2.0 + 6.0 * fr.s,
                          17.0 * fr.s, r.2 - 20.0 * fr.s, WHITE);
        }
        if !self.settings.bind_msg.is_empty() {
            draw_text_fit(&self.settings.bind_msg,
                          msg_r.0, msg_r.1 + 15.0 * fr.s,
                          16.0 * fr.s, msg_r.2,
                          Color::new(1.0, 0.92, 0.55, 1.0));
        }
    }
    // panel Pengaturan: kartu dua kolom berketerangan,
    // bahasa sederhana, nilai jadi badge (bukan teks panjang)
    pub(crate) fn draw_settings(&mut self, fr: &Frame) {
        let lay = settings_layout(fr.view_w, fr.s, fr.oy);
        let (x, y, w, h) = lay.panel;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
            Color::new(0.02, 0.02, 0.02, 0.86));
        ff_panel(x, y, w, h, fr.s);
        pixel_icon(11, x + 30.0 * fr.s, y + 30.0 * fr.s,
                   fr.s * 0.8, WHITE);
        draw_text("Pengaturan", x + 52.0 * fr.s, y + 38.0 * fr.s,
                  26.0 * fr.s, WHITE);
        ui_close(lay.close, fr.s);
        // ringkasan progres satu baris, selalu muat (fit)
        ui_text_fit(&format!("Lv{}  •  XP {}/{}  •  Koin {}  •  HP {}/{}",
                self.progress.level, self.progress.xp,
                if self.progress.level >= LEVEL_MAX { 0 }
                else { xp_to_next(self.progress.level) },
                self.progress.koin, self.progress.hp,
                max_hp(self.progress.level)),
            x + 20.0 * fr.s, y + 66.0 * fr.s, 16.0 * fr.s,
            w - 40.0 * fr.s, Color::new(1.0, 0.92, 0.55, 1.0));
        ui_section(lay.cats[0].0, lay.cats[0].1,
                   "Kontrol & kamera", fr.s);
        ui_section(lay.cats[1].0, lay.cats[1].1,
                   "Grafis (pisah)", fr.s);
        ui_section(lay.cats[2].0, lay.cats[2].1,
                   "Lainnya", fr.s);
        let onoff = |b: bool| if b { "Nyala" } else { "Mati" };
        // (judul, keterangan, badge, kind badge, aktif)
        let cards: [(String, &str, String, u8, bool); 15] = [
            ("Mode kidal".into(),
             "Joystick kanan, tombol kiri",
             onoff(self.settings.mirror).into(),
             if self.settings.mirror { 1 } else { 2 },
             self.settings.mirror),
            ("Ukuran tombol".into(),
             "Kecil / Sedang / Besar",
             if self.settings.btn_scale < 0.95 { "Kecil" }
             else if self.settings.btn_scale > 1.05 { "Besar" }
             else { "Sedang" }.into(), 0, false),
            ("Info FPS".into(),
             "Angka performa untuk cek HP",
             onoff(self.settings.perf_on).into(),
             if self.settings.perf_on { 1 } else { 2 },
             self.settings.perf_on),
            ("Grafis".into(),
             "Ketajaman, detail hewan & tekstur",
             format!("{} {}x{}", quality_name(
                 self.settings.gfx.grafis),
                 tex_res(self.settings.gfx.grafis),
                 tex_res(self.settings.gfx.grafis)), 0, false),
            ("Kamera cepat".into(),
             "Putaran kamera saat diseret",
             if self.settings.cam_sens < 0.8 { "Pelan" }
             else if self.settings.cam_sens > 1.2 { "Cepat" }
             else { "Sedang" }.into(), 0, false),
            ("Balik arah kamera".into(),
             "Balik Y: seret atas, kamera turun",
             onoff(self.settings.cam_invert).into(),
             if self.settings.cam_invert { 1 } else { 2 },
             self.settings.cam_invert),
            ("Mode kamera".into(),
             "TPS bahu kanan atau kiri",
             cam_mode_name(self.settings.cam_mode).into(), 0,
             true),
            ("Tombol & gamepad".into(),
             if !DESKTOP { "Lihat daftar tombol (pad tetap)" }
             else if self.settings.pad.connected {
                 "Gamepad terhubung, atur di sini" }
             else if self.settings.pad_reader.permission_denied {
                 "Gamepad belum terbaca: izin input" }
             else { "Atur tombol keyboard" },
             "Buka >".into(), 0, false),
            ("Suara".into(),
             "Volume musik, efek & mute",
             "Buka >".into(), 0, false),
            ("Simpan sekarang".into(),
             "Simpan tanpa menunggu autosave",
             "Simpan".into(), 1, false),
            (if self.settings.delete_confirm {
                 "Yakin hapus? Ketuk lagi = hapus".into()
             } else { "Hapus data simpan".into() },
             "Progres hilang permanen, hati-hati",
             "Hapus".into(), 3, false),
            ("Jarak chunk".into(),
             "Seberapa jauh dunia dimuat",
             quality_name(self.settings.gfx.chunk).into(), 0, false),
            ("Partikel".into(),
             "Debu, percikan & efek serangan",
             quality_name(self.settings.gfx.partikel).into(), 0, false),
            ("Bayangan".into(),
             "Shadow matahari & lampu",
             shadow_name(self.settings.gfx.shadow).into(),
             if self.settings.gfx.shadow == 0 { 2 } else { 0 },
             false),
            ("Cahaya".into(),
             "Lampu obor & jendela menyala",
             quality_name(self.settings.gfx.cahaya).into(), 0, false),
        ];
        for (i, (title, desc, badge, kind, active))
                in cards.iter().enumerate() {
            let r = lay.rows[i];
            ui_card(r, fr.s, if i == 10 { 3 }
                    else if *active { 1 } else { 0 });
            if self.settings.menu_sel % SETTINGS_N == i {
                draw_rounded_lines(r.0 - 3.0 * fr.s, r.1 - 3.0 * fr.s,
                    r.2 + 6.0 * fr.s, r.3 + 6.0 * fr.s,
                    14.0 * fr.s, 3.0 * fr.s, WHITE);
            }
            let bw = ui_badge(r.0 + r.2 - 10.0 * fr.s,
                r.1 + 16.0 * fr.s, badge, fr.s, *kind);
            ui_text_fit(title, r.0 + 14.0 * fr.s,
                r.1 + 21.0 * fr.s, 17.0 * fr.s,
                r.2 - bw - 32.0 * fr.s, WHITE);
            ui_text_fit(desc, r.0 + 14.0 * fr.s,
                r.1 + r.3 - 7.0 * fr.s, 12.5 * fr.s,
                r.2 - 28.0 * fr.s,
                Color::new(0.85, 0.90, 1.0, 0.95));
        }
        // petunjuk singkat bahasa sederhana
        ui_text_fit(&if !DESKTOP {
                "Seret layar kosong untuk memutar kamera. Ketuk kompas untuk menghadap utara.".to_string()
            } else if self.settings.pad.connected {
                "Gamepad: stik kiri gerak, stik kanan kamera, Start membuka Pengaturan.".to_string()
            } else if self.settings.pad_reader.permission_denied {
                "Gamepad belum terbaca: beri izin /dev/input/js* lalu colok ulang.".to_string()
            } else {
                format!("Seret kamera | {} kunci target | {} ganti bahu | F1 bantuan tombol",
                        key_label(&self.settings.bindings, ACT_LOCK),
                        key_label(&self.settings.bindings, ACT_SHOULDER))
            },
            lay.hint.0, lay.hint.1 + 14.0 * fr.s, 14.0 * fr.s,
            lay.hint.2, Color::new(0.85, 0.95, 0.85, 0.95));
    }
    // panel Tas: kartu senjata/alat/pakaian berkategori,
    // badge Dipakai/Punya/harga, yang belum punya redup
    pub(crate) fn draw_bag(&mut self, fr: &Frame) {
        let lay = bag_layout(fr.view_w, fr.s, fr.oy);
        let (x, y, w, h) = lay.panel;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
            Color::new(0.02, 0.02, 0.02, 0.86));
        ff_panel(x, y, w, h, fr.s);
        pixel_icon(10, x + 30.0 * fr.s, y + 30.0 * fr.s,
                   fr.s * 0.8, WHITE);
        draw_text("Tas", x + 52.0 * fr.s, y + 38.0 * fr.s,
                  26.0 * fr.s, WHITE);
        ui_text_fit(&format!("{} Lv{} - ketuk kartu untuk memakai",
                HEROES[self.player.leader], self.progress.level),
            x + 110.0 * fr.s, y + 38.0 * fr.s, 16.0 * fr.s,
            w - 230.0 * fr.s, Color::new(0.85, 0.90, 1.0, 1.0));
        ui_close(lay.close, fr.s);
        // sumber daya jadi pill terpisah, tidak meluber
        let res = [format!("Bahan {}", self.progress.bahan),
                   format!("Ikan {}", self.progress.ikan),
                   format!("Daging {}", self.progress.daging_mentah),
                   format!("Koin {}", self.progress.koin),
                   format!("Inti {}", self.progress.inti)];
        let mut rx = x + 16.0 * fr.s;
        for t in &res {
            let tw = measure_text(t, None,
                (14.0 * fr.s) as u16, 1.0).width;
            draw_rounded_rectangle(rx, y + 56.0 * fr.s, tw + 20.0 * fr.s,
                26.0 * fr.s, 13.0 * fr.s, Color::new(0.10, 0.09, 0.08, 0.97));
            draw_rounded_lines(rx, y + 56.0 * fr.s,
                tw + 20.0 * fr.s, 26.0 * fr.s, 13.0 * fr.s, 1.2 * fr.s,
                Color::new(0.91, 0.71, 0.30, 0.8));
            draw_text(t, rx + 10.0 * fr.s, y + 74.0 * fr.s,
                14.0 * fr.s, Color::new(1.0, 0.96, 0.80, 1.0));
            rx += tw + 30.0 * fr.s;
        }
        ui_section(lay.cats[0].0, lay.cats[0].1, "Senjata", fr.s);
        ui_section(lay.cats[1].0, lay.cats[1].1, "Alat", fr.s);
        ui_section(lay.cats[2].0, lay.cats[2].1, "Pakaian", fr.s);
        for i in 0..9 {
            let r = lay.rows[i];
            let (state, badge, kind) = if i < 4 {
                if weapon_locked(i) { (2, "Terkunci", 2) }
                else if self.progress.weapon == i { (1, "Dipakai", 1) }
                else { (0, "Pakai", 0) }
            } else if i < 8 {
                let tool = i - 4;
                let owned = tool == 0
                    || tool_owned(self.progress.tool_owned, tool);
                if self.progress.tool_equipped == tool {
                    (1, "Dipakai", 1)
                } else if owned { (0, "Punya", 0) }
                else { (2, "Belum punya", 2) }
            } else { (0, "Ketuk ganti", 0) };
            ui_card(r, fr.s, state);
            if self.settings.menu_sel % 9 == i {
                draw_rounded_lines(r.0 - 3.0 * fr.s, r.1 - 3.0 * fr.s,
                    r.2 + 6.0 * fr.s, r.3 + 6.0 * fr.s,
                    14.0 * fr.s, 3.0 * fr.s, WHITE);
            }
            if i < 4 {
                draw_circle(r.0 + 28.0 * fr.s, r.1 + r.3 / 2.0, 21.0 * fr.s,
                    Color::new(1.0, 1.0, 1.0, 0.12));
                pixel_icon(i, r.0 + 28.0 * fr.s,
                    r.1 + r.3 / 2.0, fr.s * 1.35, WHITE);
                let bw = ui_badge(r.0 + r.2 - 10.0 * fr.s,
                    r.1 + 15.0 * fr.s, badge, fr.s, kind);
                let name = format!("{}{}", WEAPONS[i].0,
                    if self.progress.weapon_up[i] > 0 {
                        format!(" +{}", self.progress.weapon_up[i])
                    } else { String::new() });
                ui_text_fit(&name, r.0 + 56.0 * fr.s,
                    r.1 + 22.0 * fr.s, 19.0 * fr.s,
                    r.2 - bw - 72.0 * fr.s, WHITE);
                let sub = if weapon_locked(i) {
                    "Terkunci dulu - belum bisa dipakai".to_string()
                } else if i == 3 {
                    format!("{} | Elemen {}",
                        weapon_combo_chip_label(i,
                            self.progress.level),
                        element_name(self.guard.mage_element))
                } else {
                    weapon_combo_chip_label(i, self.progress.level)
                };
                ui_text_fit(&sub, r.0 + 56.0 * fr.s,
                    r.1 + 44.0 * fr.s, 13.5 * fr.s,
                    r.2 - 68.0 * fr.s,
                    Color::new(0.85, 0.90, 1.0, 0.95));
            } else if i < 8 {
                let tool = i - 4;
                let owned = tool == 0
                    || tool_owned(self.progress.tool_owned, tool);
                draw_circle(r.0 + r.2 / 2.0, r.1 + 19.0 * fr.s,
                    16.0 * fr.s, Color::new(1.0, 1.0, 1.0, 0.10));
                {
                    pixel_icon(if tool == 3 { 17 } else { 8 },
                        r.0 + r.2 / 2.0,
                        r.1 + 19.0 * fr.s, fr.s * 1.10,
                        if owned { WHITE }
                        else { Color::new(0.6, 0.65, 0.8, 1.0) });
                }
                let name = if tool == 0 { "Tanpa alat" }
                           else { TOOLS[tool] };
                let nw = measure_text(name, None,
                    (16.0 * fr.s) as u16, 1.0).width;
                draw_text(name, r.0 + (r.2 - nw) / 2.0,
                    r.1 + 42.0 * fr.s, 16.0 * fr.s,
                    if owned { WHITE }
                    else { Color::new(0.75, 0.80, 0.95, 1.0) });
                let sub = if self.progress.tool_equipped == tool {
                    "Dipakai".to_string()
                } else if owned { "Ketuk pakai".to_string() }
                else {
                    format!("{} koin di warung",
                        match tool { 1 => HARGA_PACUL,
                            2 => HARGA_SEKOP, _ => HARGA_OBOR })
                };
                let sw = measure_text(&sub, None,
                    (12.5 * fr.s) as u16, 1.0).width;
                draw_text(&sub, r.0 + (r.2 - sw) / 2.0,
                    r.1 + 59.0 * fr.s, 12.5 * fr.s,
                    if owned { Color::new(0.85, 0.95, 0.85, 1.0) }
                    else { Color::new(1.0, 0.85, 0.55, 1.0) });
            } else {
                ui_badge(r.0 + r.2 - 10.0 * fr.s,
                    r.1 + r.3 / 2.0, badge, fr.s, kind);
                ui_text_fit(&format!("{} memakai {}",
                        HEROES[self.player.leader],
                        OUTFITS[self.player.leader]
                            [self.progress.outfit_sel
                                [self.player.leader]].name),
                    r.0 + 16.0 * fr.s, r.1 + 22.0 * fr.s,
                    18.0 * fr.s, r.2 - 140.0 * fr.s, WHITE);
                ui_text_fit("Ketuk untuk ganti pakaian yang sudah dimiliki",
                    r.0 + 16.0 * fr.s, r.1 + 41.0 * fr.s,
                    13.0 * fr.s, r.2 - 140.0 * fr.s,
                    Color::new(0.85, 0.90, 1.0, 0.95));
            }
        }
        // catatan bawah: pesan aksi, atau cara pakai senjata
        // aktif dengan bahasa sederhana
        let note = if !self.settings.bag_msg.is_empty() {
            self.settings.bag_msg.clone()
        } else {
            match self.progress.weapon {
                1 => "Tombak: tahan Parry + Serang untuk menusuk dari balik tameng.".into(),
                2 => "Panah: tahan Serang untuk menarik, lepas untuk menembak.".into(),
                3 => format!("Sihir elemen {}: ketuk Serang untuk cast, Skill untuk skill elemen.",
                        element_name(self.guard.mage_element)),
                _ => "Pedang dua tangan: ketuk Serang beruntun untuk combo horizontal/vertikal/berputar, Skill untuk Benteng Baja.".into(),
            }
        };
        ui_text_fit(&note, lay.footer.0, lay.footer.1 + 14.0 * fr.s,
            14.5 * fr.s, lay.footer.2,
            Color::new(1.0, 0.96, 0.75, 1.0));
    }

    pub(crate) fn draw_sound(&mut self, fr: &Frame) {
        let lay = sound_layout(fr.view_w, fr.s, fr.oy);
        let (x, y, w, h) = lay.panel;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
            Color::new(0.02, 0.02, 0.02, 0.86));
        ff_panel(x, y, w, h, fr.s);
        draw_text("Suara", x + 16.0 * fr.s, y + 38.0 * fr.s,
            28.0 * fr.s, WHITE);
        draw_text("X", x + w - 34.0 * fr.s, y + 38.0 * fr.s,
            28.0 * fr.s, Color::new(1.0, 0.75, 0.65, 1.0));
        draw_text("Geser per 10% - tersimpan otomatis",
            x + 16.0 * fr.s, y + 64.0 * fr.s, 17.0 * fr.s,
            Color::new(0.88, 0.93, 1.0, 1.0));
        let names = ["Master", "Musik & Ambient", "Efek", "Suara Warga"];
        for i in 0..4 {
            let r = lay.rows[i];
            let sel = self.settings.sound_sel == i;
            ui_card(r, fr.s, if sel { 1 } else { 0 });
            draw_text(names[i], r.0 + 14.0 * fr.s,
                r.1 + 24.0 * fr.s, 20.0 * fr.s, WHITE);
            // bar volume + persen di antara label dan stepper
            let bar_x = r.0 + 14.0 * fr.s;
            let bar_w = (lay.minus[i].0 - bar_x - 76.0 * fr.s).max(40.0 * fr.s);
            draw_rounded_rectangle(bar_x, r.1 + 34.0 * fr.s, bar_w,
                10.0 * fr.s, 5.0 * fr.s, Color::new(0.05, 0.08, 0.20, 0.95));
            if self.settings.vol[i] > 0.02 {
                draw_rounded_rectangle(bar_x, r.1 + 34.0 * fr.s,
                    (bar_w * self.settings.vol[i]).max(10.0 * fr.s),
                    10.0 * fr.s, 5.0 * fr.s, Color::new(0.40, 0.90, 0.55, 1.0));
            }
            draw_text(&format!("{:.0}%", self.settings.vol[i] * 100.0),
                lay.minus[i].0 - 68.0 * fr.s, r.1 + 34.0 * fr.s,
                20.0 * fr.s, Color::new(1.0, 0.96, 0.75, 1.0));
            for (btn, label) in [(lay.minus[i], "-"), (lay.plus[i], "+")] {
                ui_card(btn, fr.s, 1);
                let tw = measure_text(label, None,
                    (26.0 * fr.s) as u16, 1.0).width;
                draw_text(label, btn.0 + (btn.2 - tw) / 2.0,
                    btn.1 + btn.3 / 2.0 + 9.0 * fr.s, 26.0 * fr.s, WHITE);
            }
        }
        let r = lay.rows[4];
        let sel = self.settings.sound_sel == 4;
        ui_card(r, fr.s, if self.settings.muted { 3 }
            else if sel { 1 } else { 0 });
        draw_text(if self.settings.muted {
                "Mute: Nyala (semua senyap)"
            } else { "Mute: Mati" },
            r.0 + 14.0 * fr.s, r.1 + 34.0 * fr.s, 21.0 * fr.s, WHITE);
    }

    pub(crate) fn draw_hud(&mut self, fr: &Frame, biome_name: &'static str) {
        // Modal terbuka: HUD/label kontrol belakang tidak
        // digambar sama sekali (z-order + fokus, bukan sekadar
        // ditimpa scrim). Panel aktif digambar sesudah draw().
        let opens_now = [self.settings.bag_open,
            self.settings.settings_open, self.settings.map_open,
            self.settings.shop_open,
            self.settings.social_open.is_some(),
            self.settings.help_open, self.settings.sound_open,
            self.settings.bind_open];
        if opens_now.iter().any(|o| *o) {
            for k in 0..8 {
                if !opens_now[k] {
                    self.settings.ui_anim.panel[k] = 0.0;
                }
            }
            return;
        }
        // cache HUD: bangun ulang hanya saat nilai tampil berubah
        let ready = self.progress.quest.map_or(false, |q|
            quest_ready_at_giver(&q, self.progress.bahan, self.progress.ikan));
        let key = (self.progress.hp, self.progress.weapon, self.progress.bahan,
            self.progress.ikan, self.progress.koin,
            self.progress.level as usize,
            self.progress.tool_equipped,
            biome_name, self.world.seed,
            self.progress.quest.map(|q| (q.kind, q.progress, q.need,
                q.reward_koin, ready)), (fr.s * 1000.0) as i32,
            self.progress.xp + self.progress.inti * 100_000
                + self.progress.daging_mentah * 1_000_000
                + self.progress.fase3 as i32 * 100_000_000
                + self.progress.fase4 as i32 * 10_000_000
                + self.progress.fase5 as i32 * 1_000_000
                + self.progress.fase6 as i32 * 100_000);
        if self.settings.hud_cache.as_ref().map_or(true, |c| c.key != key) {
            let obj = self.progress.quest.map(|q| {
                let o = if ready {
                    format!("Tugas: kembali (+{} koin)", q.reward_koin)
                } else { format!("Tugas: {}", q.objective()) };
                let ow = measure_text(&o, None, (12.5 * fr.s) as u16, 1.0).width;
                (o, ow, ready)
            }).or_else(|| quest_objective(self.progress.fase3,
                self.progress.fase4, self.progress.fase5,
                self.progress.fase6)
                .map(|o| {
                    let o = o.to_string();
                    let ow = measure_text(&o, None,
                        (12.5 * fr.s) as u16, 1.0).width;
                    (o, ow, false)
                }));
            self.settings.hud_cache = Some(HudCache {
                key, hp: format!("HP {}/{}", self.progress.hp,
                    max_hp(self.progress.level)),
                inv: format!("{}{} Bahan {} Ikan {} Daging {} Koin {} Inti {}{}",
                    WEAPONS[self.progress.weapon].0,
                    if self.progress.weapon_up[self.progress.weapon] > 0 {
                        format!("+{}", self.progress.weapon_up
                            [self.progress.weapon])
                    } else { String::new() },
                    self.progress.bahan,
                    self.progress.ikan, self.progress.daging_mentah,
                    self.progress.koin,
                    self.progress.inti,
                    if dig_visible(self.progress.tool_equipped) {
                        format!("  {}", TOOLS[self.progress.tool_equipped])
                    } else { String::new() }),
                obj, banner: String::new(), bw: 0.0, bs: 0 });
        }
        let hud_clock = {
            let hour = clock_hour(self.world.clock);
            let (_, rep) = self.rep_near();
            let wx = weather_of(self.settings.weather_i);
            let key = ((hour * 60.0) as i32, rep,
                       (fr.s * 1000.0) as i32, wx as u8);
            if self.settings.clock_cache.as_ref()
                .map_or(true, |c| c.0 != key) {
                let line = format!("{:02.0}:{:02.0} {} {} - {}",
                    hour.floor(), (hour.fract() * 60.0).floor(),
                    phase_label(phase_of(self.world.clock)),
                    wx.label(), rep_label(rep));
                let lw = measure_text(&line, None,
                    (15.0 * fr.s) as u16, 1.0).width;
                self.settings.clock_cache = Some((key, line, lw));
            }
            match self.settings.clock_cache.as_ref() {
                Some(c) => (c.1.clone(), c.2),
                None => (String::new(), 0.0),
            }
        };
        // Animasi HUD delta-time nyata (jalan saat overlay):
        // bar tween/ghost/flash, banner pop, level burst.
        let hp_frac0 = self.progress.hp as f32
            / max_hp(self.progress.level) as f32;
        let xp_frac0 = if self.progress.level >= LEVEL_MAX { 1.0 }
            else { self.progress.xp as f32
                / xp_to_next(self.progress.level) as f32 };
        self.settings.ui_anim.tick_bars(hp_frac0,
            (self.guard.stamina / STAMINA_MAX).clamp(0.0, 1.0),
            xp_frac0, self.progress.level, fr.raw_dt);
        let (hp_show, hp_ghost, st_show, xp_show, hp_flash,
             level_burst) = (self.settings.ui_anim.hp_show,
            self.settings.ui_anim.hp_ghost,
            self.settings.ui_anim.st_show,
            self.settings.ui_anim.xp_show,
            self.settings.ui_anim.hp_flash,
            self.settings.ui_anim.level_burst);
        let banner_pop = if self.combat.banner_timer > 0.0 {
            self.settings.ui_anim.banner(&self.combat.banner.clone(),
                                         fr.raw_dt)
        } else { 1.0 };
        let anim_amp = anim_scale(self.settings.gfx.grafis);
        let Some(hud) = self.settings.hud_cache.as_mut() else { return };
        if hud.banner != self.combat.banner
            || hud.bs != (fr.s * 1000.0) as i32 {
            hud.bs = (fr.s * 1000.0) as i32;
            hud.banner = self.combat.banner.clone();
            hud.bw = measure_text(&hud.banner, None, (16.0 * fr.s) as u16, 1.0).width;
        }
        // HUD panel FF: HP + senjata; kidal panel cermin ke kanan
        // (switch Karakter di bawahnya, revisi user)
        // lebar panel dari teks terukur: nama/HP/inventaris/XP
        // tidak pernah tumpang tindih (screenshot user)
        let name = format!("{}  Lv{}", HEROES[self.player.leader],
                           self.progress.level);
        let xp_text = if self.progress.level >= LEVEL_MAX {
            "XP MAKS".to_string()
        } else { format!("XP {}/{} -{}", self.progress.xp,
            xp_to_next(self.progress.level),
            xp_remaining(self.progress.level, self.progress.xp)) };
        let mw = |txt: &str, size: f32|
            measure_text(txt, None, (size * fr.s) as u16, 1.0).width;
        let (panel_w, hp_dx, xp_dx, xp_on_bar, name_scale) =
            hud_panel_layout(fr.view_w, fr.s, mw(&name, 15.5),
                             mw(&hud.hp, 15.0), mw(&hud.inv, 11.5),
                             mw(&xp_text, 10.5));
        let hx = if self.settings.mirror {
            fr.view_w * fr.s - SAFE_MARGIN * fr.s - panel_w
        } else { SAFE_MARGIN * fr.s };
        ff_panel(hx, fr.oy + 8.0 * fr.s, panel_w, 64.0 * fr.s, fr.s);
        draw_text(&name, hx + 10.0 * fr.s, fr.oy + 24.0 * fr.s,
                  15.5 * fr.s * name_scale, WHITE);
        draw_text(&hud.hp, hx + hp_dx, fr.oy + 24.0 * fr.s, 15.0 * fr.s,
            Color::new(1.0, 0.92, 0.55, 1.0));
        // bar HP bersegmen 10 sel + ikon hati: nilai terbaca
        // sekilas tanpa membaca angka (game-ui-ux: bukan warna saja)
        draw_rectangle(hx + 10.0 * fr.s, fr.oy + 28.0 * fr.s, 6.0 * fr.s, 6.0 * fr.s,
            Color::new(0.88, 0.28, 0.34, 1.0));
        draw_rectangle(hx + 12.0 * fr.s, fr.oy + 34.0 * fr.s, 2.5 * fr.s, 2.5 * fr.s,
            Color::new(0.88, 0.28, 0.34, 1.0));
        let hp_frac = self.progress.hp as f32
            / max_hp(self.progress.level) as f32;
        // HP merah ramping ala Souls; rendah berkedip
        // (angka HP tetap terbaca, bukan warna saja)
        let hp_c = if hp_frac > 0.25 {
            Color::new(0.62, 0.10, 0.12, 1.0) } else { RED };
        // bar HP smooth kontinu: ghost damage tertinggal,
        // flash putih saat kena, pulse saat HP rendah.
        let bar_x = hx + 20.0 * fr.s;
        let bar_w = 110.0 * fr.s;
        draw_rounded_rectangle(bar_x, fr.oy + 29.0 * fr.s,
            bar_w, 8.0 * fr.s, 4.0 * fr.s,
            Color::new(0.02, 0.02, 0.02, 0.95));
        if hp_ghost > hp_show + 0.003 {
            draw_rounded_rectangle(bar_x, fr.oy + 29.0 * fr.s,
                bar_w * hp_ghost.clamp(0.0, 1.0), 8.0 * fr.s,
                4.0 * fr.s, Color::new(1.0, 0.55, 0.50, 0.75));
        }
        let low_pulse = if hp_frac <= 0.25 {
            0.75 + 0.25 * (fr.time * 6.0).sin() as f32
        } else { 1.0 };
        draw_rounded_gradient(bar_x, fr.oy + 29.0 * fr.s,
            (bar_w * hp_show.clamp(0.0, 1.0)).max(2.0 * fr.s),
            8.0 * fr.s, 4.0 * fr.s,
            Color::new(hp_c.r, hp_c.g, hp_c.b, low_pulse),
            Color::new(hp_c.r * 0.65, hp_c.g * 0.65,
                       hp_c.b * 0.65, low_pulse));
        if hp_flash > 0.0 {
            draw_rounded_lines(bar_x, fr.oy + 29.0 * fr.s,
                bar_w, 8.0 * fr.s, 4.0 * fr.s, 2.0 * fr.s,
                Color::new(1.0, 1.0, 1.0, hp_flash * 0.9));
        }
        for i in 1..10 {
            draw_rectangle(bar_x + i as f32 * 11.0 * fr.s,
                fr.oy + 29.0 * fr.s, 1.0 * fr.s, 8.0 * fr.s,
                Color::new(0.04, 0.06, 0.18, 0.55));
        }
        // bar self.guard.stamina di bawah HP (panel sama, layout terverifikasi utuh):
        // cyan penuh, kuning menipis, merah berkedip saat guard break
        let st_c = if self.guard.stamina_flash_t > 0.0
                && self.guard.guard_break_t <= 0.0 {
                Color::new(1.0, 0.45, 0.35, 1.0) // kilat terkuras
            } else if self.guard.guard_break_t > 0.0 {
                if (fr.time * 8.0) as i32 % 2 == 0 { RED } else { Color::new(0.6, 0.15, 0.15, 1.0) }
            } else if self.guard.stamina < 30.0 { Color::new(0.95, 0.75, 0.30, 1.0) }
            else { Color::new(0.30, 0.62, 0.28, 1.0) }; // stamina hijau
        draw_rounded_rectangle(bar_x, fr.oy + 39.0 * fr.s,
            bar_w, 6.0 * fr.s, 3.0 * fr.s,
            Color::new(0.02, 0.02, 0.02, 0.95));
        draw_rounded_gradient(bar_x, fr.oy + 39.0 * fr.s,
            (bar_w * st_show.clamp(0.0, 1.0)).max(2.0 * fr.s),
            6.0 * fr.s, 3.0 * fr.s, st_c,
            Color::new(st_c.r * 0.65, st_c.g * 0.65,
                       st_c.b * 0.65, 1.0));
        // ST disembunyikan saat XP naik ke barisnya (panel
        // sempit XP mulai x202, menimpa label ini)
        if !xp_on_bar {
            draw_text("ST", hx + 132.0 * fr.s,
                fr.oy + 45.0 * fr.s, 10.5 * fr.s,
                Color::new(0.75, 0.92, 1.0, 1.0));
        }
        // ikon senjata aktif + inventaris
        // kotak equipment bersudut emas (ikon senjata aktif)
        draw_rectangle(hx + 8.0 * fr.s, fr.oy + 45.0 * fr.s,
            18.0 * fr.s, 18.0 * fr.s,
            Color::new(0.03, 0.03, 0.03, 0.85));
        draw_rectangle_lines(hx + 8.0 * fr.s, fr.oy + 45.0 * fr.s,
            18.0 * fr.s, 18.0 * fr.s, 1.4 * fr.s, UI_GOLD);
        pixel_icon(self.progress.weapon, hx + 17.0 * fr.s,
                   fr.oy + 54.0 * fr.s, fr.s * 0.42,
                   Color::new(0.92, 0.95, 1.0, 1.0));
        draw_text(&hud.inv, hx + 30.0 * fr.s, fr.oy + 58.0 * fr.s, 11.5 * fr.s * text_fit_scale(mw(&hud.inv, 11.5), panel_w - 38.0 * fr.s), WHITE);
        // bar XP ungu di kaki panel: progres ke level berikut
        let xp_frac = if self.progress.level >= LEVEL_MAX { 1.0 }
            else { self.progress.xp as f32
                / xp_to_next(self.progress.level) as f32 };
        draw_rounded_rectangle(hx + 10.0 * fr.s, fr.oy + 62.0 * fr.s,
            panel_w - 20.0 * fr.s, 4.5 * fr.s, 2.2 * fr.s,
            Color::new(0.02, 0.02, 0.02, 0.95));
        draw_rounded_gradient(hx + 10.0 * fr.s, fr.oy + 62.0 * fr.s,
            ((panel_w - 20.0 * fr.s)
                * xp_show.clamp(0.0, 1.0)).max(2.0 * fr.s),
            4.5 * fr.s, 2.2 * fr.s,
            Color::new(0.95, 0.82, 0.52, 1.0),
            Color::new(0.62, 0.48, 0.24, 1.0));
        // XP rata kanan; inventaris panjang = XP baris atas
        // (73, glyph 62..73 di atas inventaris 74..86)
        // XP naik: mulai sesudah sel stamina (x202) dan
        // font menyusut bila panel sempit, tepi kanan tetap
        // di dalam panel
        let (xp_x, xp_font) = if xp_on_bar {
            let x = xp_dx.max(132.0 * fr.s);
            let avail = (panel_w - 12.0 * fr.s - x).max(26.0 * fr.s);
            (x, 10.5 * fr.s * (avail / mw(&xp_text, 10.5)).min(1.0))
        } else { (xp_dx, 10.5 * fr.s) };
        draw_text(&xp_text, hx + xp_x,
            fr.oy + if xp_on_bar { 48.0 } else { 58.0 } * fr.s,
            xp_font, Color::new(0.92, 0.84, 0.62, 1.0));
        // chip senjata: tier combo + status dua skill pedang/
        // tombak. Tampil saat salah satunya terpasang ATAU buff
        // (Benteng Baja/Anti-Sihir/Rage) masih aktif walau senjata
        // diganti. Teks+lebar di-cache per detik timer; layout
        // murni (draw.rs) membatasi lebar chip saat tumpukan
        // notifikasi ujung atas turun ke baris chip.
        // dasar tumpukan notifikasi (banner wrap multi-baris
        // + popup) menentukan cap chip/quest di bawah
        let (nx0, nw0) = notif_layout(fr.view_w, fr.s,
            self.settings.mirror, panel_w);
        // banner/popup panjang dibungkus kata greedy per
        // lebar kolom terukur: baris aktual menentukan
        // tinggi kotak + dasar tumpukan, tanpa band kosong
        // dan tanpa potongan "..." di kolom tersempit
        let banner_wrap: Vec<String> =
            if hud.bw > nw0 - 24.0 * fr.s {
                wrap_lines(&self.combat.banner,
                    nw0 - 24.0 * fr.s, 14.5 * fr.s)
            } else { vec![self.combat.banner.clone()] };
        let banner_h0 = if banner_wrap.len() > 1 {
            18.0 * banner_wrap.len() as f32 + 14.0
        } else { 34.0 };
        // popup digambar di semua state (beku saat dialog):
        // banner hanya Play. Wrap diukur sekali di sini,
        // dipakai cap chip/quest + gambar di bawah; dasar
        // tumpukan dibatasi 200, popup tertua disembunyikan
        let popup_wrap: Vec<Vec<String>> = self.progress.popups
            .iter().map(|(text, _)| {
                if measure_text(text, None,
                        (19.0 * fr.s) as u16, 1.0).width
                        <= nw0 - 24.0 * fr.s {
                    vec![text.clone()]
                } else {
                    wrap_lines(text, nw0 - 24.0 * fr.s,
                               14.5 * fr.s)
                }
            }).collect();
        let popup_lines: Vec<usize> = popup_wrap.iter()
            .map(|w| w.len()).collect();
        let banner_opt =
            if self.progress.state == State::Play
                && self.combat.banner_timer > 0.0 {
                Some(banner_h0)
            } else { None };
        let popup_show = notif_show_count(banner_opt,
                                          &popup_lines);
        let popup_skip = popup_lines.len() - popup_show;
        let notif_bottom = notif_bottom(banner_opt,
            &popup_lines[popup_skip..]);
        let chip_visible = self.progress.state == State::Play
            && (self.progress.weapon <= 3
                || self.guard.sword_buff_t.iter().any(|&t| t > 0.0)
                || self.guard.rage_t > 0.0
                || self.guard.bow_fire_t > 0.0);
        if chip_visible {
            let key = [self.progress.level, self.progress.weapon as i32,
                timer_label(self.guard.sword_buff_t[0]),
                timer_label(self.guard.sword_buff_t[1]),
                timer_label(self.guard.sword_skill_cd[0]),
                timer_label(self.guard.sword_skill_cd[1]),
                timer_label(self.guard.skill_cd[1]),
                timer_label(self.guard.rage_t),
                timer_label(self.guard.rage_cd),
                timer_label(self.guard.dash_cd),
                timer_label(self.guard.bow_fire_t),
                timer_label(self.guard.skill_cd[2]),
                timer_label(self.guard.bow_gap_t),
                self.world.boat.aboard as i32,
                self.guard.mage_element as i32,
                timer_label(self.guard.mage_skill_cd
                    [self.guard.mage_element as usize]),
                timer_label(self.guard.mage_switch_cd),
                timer_label(self.guard.mage_heal_cd),
                self.progress.hp,
                (self.progress.fish_state != FishState::Idle) as i32,
                (self.player.jump_z[self.player.leader] > 0.0) as i32,
                (fr.s * 1000.0) as i32,
                self.guard.twohand as i32,
                (self.guard.bow_roll_t > 0.0
                    && self.guard.bow_gap_t <= 0.0
                    && self.guard.stamina > 0.0) as i32,
                self.guard.bow_rolling as i32,
                self.guard.bow_class as i32,
                self.guard.blocking as i32,
                self.guard.stamina.floor() as i32,
                (self.guard.mage_roll_t > 0.0
                    && self.combat.cooldown <= 0.0
                    && self.guard.stamina > 0.0) as i32,
                self.guard.mage_cast_rolling as i32,
                if self.guard.mage_cast_kind == MAGE_CAST_NONE {
                    -1
                } else {
                    self.guard.mage_cast_kind as i32 * 4
                        + mage_cast_phase(
                            mage_cast_progress(self.guard.mage_cast_t,
                            self.guard.mage_cast_dur),
                            self.guard.mage_cast_kind) as i32
                }, self.combat.variant as i32,
                self.progress.weapon_up[self.progress.weapon.min(3)],
                fr.view_w as i32];
            if self.settings.chip_cache.as_ref()
                .map_or(true, |c| c.0 != key) {
                let short = ["Benteng", "Anti-Sihir"];
                let st = |i: usize| {
                    if self.guard.sword_buff_t[i] > 0.0 {
                        format!("{} {}d", short[i],
                                timer_label(self.guard.sword_buff_t[i]))
                    } else if self.guard.sword_skill_cd[i] > 0.0 {
                        format!("{} tunggu {}d", short[i],
                                timer_label(self.guard.sword_skill_cd[i]))
                    } else { format!("{} siap", short[i]) }
                };
                let line1 = if self.progress.weapon == 3 {
                    let cast = if self.guard.mage_cast_kind
                            == MAGE_CAST_NONE {
                        String::new()
                    } else {
                        let kind = match self.guard.mage_cast_kind {
                            MAGE_CAST_SKILL => "Skill",
                            MAGE_CAST_HEAL => "Heal",
                            MAGE_CAST_SWITCH => "Elemen",
                            _ => "Orb",
                        };
                        let phase = match mage_cast_phase(
                                mage_cast_progress(self.guard.mage_cast_t,
                            self.guard.mage_cast_dur),
                                self.guard.mage_cast_kind) {
                            0 => "ancang", 1 => "channel",
                            _ => "pulih",
                        };
                        format!(" | {kind} {phase}")
                    };
                    format!("{} | {}{}",
                        weapon_combo_chip_label(3,
                            self.progress.level),
                        element_name(self.guard.mage_element),
                        cast)
                } else if self.progress.weapon <= 2 {
                    weapon_combo_chip_label(self.progress.weapon,
                                            self.progress.level)
                } else { "Buff aktif".to_string() };
                let tier = self.progress.weapon_up
                    [self.progress.weapon.min(3)];
                let gaya = if self.combat.variant != VAR_NEUTRAL {
                    variant_name(self.progress.weapon,
                                 self.combat.variant)
                } else { "" };
                let line1 = if gaya.is_empty() {
                    format!("{}{}",
                        if tier > 0 { format!("+{tier} ") }
                        else { String::new() }, line1)
                } else {
                    format!("{}{} | {}",
                        if tier > 0 { format!("+{tier} ") }
                        else { String::new() }, gaya, line1)
                };
                let line2 = if self.progress.weapon == 1 {
                    // siap hanya bila cd skill DAN cd dash siap
                    let tcd = self.guard.skill_cd[1]
                        .max(self.guard.dash_cd);
                    let terjang = if self.world.boat.aboard {
                        "Terjang —".to_string() // cast ditolak di perahu
                    } else if tcd > 0.0 {
                        format!("Terjang cd {}d", timer_label(tcd))
                    } else { "Terjang siap".to_string() };
                    let rage = if self.guard.rage_t > 0.0 {
                        format!("Rage {}d",
                                timer_label(self.guard.rage_t))
                    } else if self.guard.rage_cd > 0.0 {
                        format!("Rage cd {}d",
                                timer_label(self.guard.rage_cd))
                    } else if self.world.boat.aboard {
                        "Rage —".to_string()
                    } else { "Rage siap".to_string() };
                    let stance = if self.guard.twohand { "Dua tangan" }
                        else if self.guard.blocking { "Poke tameng" }
                        else { "Satu tangan" };
                    let mut line = format!("{} | {} | {}",
                        stance, terjang, rage);
                    if self.guard.bow_fire_t > 0.0 {
                        line += &format!(" | Api {}d",
                            timer_label(self.guard.bow_fire_t));
                    }
                    line
                } else if self.progress.weapon == 2 {
                    let api = if self.guard.bow_fire_t > 0.0 {
                        format!("Api {}d",
                                timer_label(self.guard.bow_fire_t))
                    } else if self.guard.skill_cd[2] > 0.0 {
                        format!("Api cd {}d",
                                timer_label(self.guard.skill_cd[2]))
                    } else if self.world.boat.aboard {
                        "Api —".to_string()
                    } else { "Api siap".to_string() };
                    let rage = if self.guard.rage_t > 0.0 {
                        format!("Rage {}d jeda {:.2}",
                                timer_label(self.guard.rage_t),
                                bow_class_data(
                                    self.guard.bow_class)
                                    .rage_gap)
                    } else if self.guard.rage_cd > 0.0 {
                        format!("Rage cd {}d",
                                timer_label(self.guard.rage_cd))
                    } else if self.world.boat.aboard {
                        "Rage —".to_string()
                    } else { "Rage siap".to_string() };
                    let mut line = format!("{} | {} | {}",
                        bow_class_data(self.guard.bow_class).name,
                        api, rage);
                    if self.guard.bow_gap_t > 0.0 {
                        line += &format!(" | Jeda {}d",
                            timer_label(self.guard.bow_gap_t));
                    }
                    if self.guard.bow_rolling {
                        line += " | Rolling Shot";
                    } else if self.guard.bow_roll_t > 0.0
                        && self.guard.bow_gap_t <= 0.0
                        && self.guard.stamina > 0.0 {
                        line += " | Serang: Rolling Shot";
                    }
                    line
                } else if self.progress.weapon == 3 {
                    let sk = mage_skill(self.guard.mage_element,
                                        self.progress.level);
                    let skill_cd = self.guard.mage_skill_cd
                        [self.guard.mage_element as usize];
                    // chip jujur: perahu/mancing/udara (dan HP
                    // penuh untuk Heal) = cast ditolak, tampil —
                    let fishing = self.progress.fish_state
                        != FishState::Idle;
                    let airborne = self.player.jump_z
                        [self.player.leader] > 0.0;
                    let skill = mage_chip_status(sk.short, skill_cd,
                        self.world.boat.aboard, fishing, airborne,
                        self.guard.stamina);
                    let elem = mage_chip_status("Elemen",
                        self.guard.mage_switch_cd,
                        self.world.boat.aboard, fishing, airborne,
                        self.guard.stamina);
                    let heal = mage_heal_chip_label(
                        self.guard.mage_heal_cd,
                        self.world.boat.aboard, fishing, airborne,
                        self.progress.hp,
                        max_hp(self.progress.level),
                        self.guard.stamina);
                    let mut line = format!(
                        "{} FP {} | {} | {} | {}",
                        if self.guard.twohand { "2T" }
                        else { "1T" },
                        mage_fp_label(self.guard.stamina),
                        skill, elem, heal);
                    if self.guard.mage_cast_rolling {
                        line += " | Rolling Cast";
                    } else if self.guard.mage_roll_t > 0.0
                            && self.combat.cooldown <= 0.0
                            && self.guard.stamina > 0.0 {
                        line += " | Serang: Rolling Cast";
                    }
                    // buff aktif dari senjata lain tetap terlihat
                    for i in 0..2 {
                        if self.guard.sword_buff_t[i] > 0.0 {
                            line += &format!(" | {}", st(i));
                        }
                    }
                    // Rage senjata lain (tombak/panah): mage
                    // tanpa Rage, timer dilabeli apa adanya
                    if let Some(rage) =
                        mage_rage_chip(self.guard.rage_t) {
                        line += &format!(" | {}", rage);
                    }
                    if self.guard.bow_fire_t > 0.0 {
                        line += &format!(" | Api {}d",
                            timer_label(self.guard.bow_fire_t));
                    }
                    line
                } else if self.progress.weapon == 0 {
                    let mut line = format!("{} | {} | {}",
                        "2T",
                        st(0), st(1));
                    if self.guard.bow_fire_t > 0.0 {
                        line += &format!(" | Api {}d",
                            timer_label(self.guard.bow_fire_t));
                    }
                    if self.guard.rage_t > 0.0 {
                        line += &format!(" | Rage {}d",
                            timer_label(self.guard.rage_t));
                    }
                    line
                } else {
                    // senjata lain: hanya buff yang masih aktif
                    let mut parts: Vec<String> = Vec::new();
                    for i in 0..2 {
                        if self.guard.sword_buff_t[i] > 0.0 {
                            parts.push(st(i));
                        }
                    }
                    if self.guard.rage_t > 0.0 {
                        parts.push(format!("Rage {}d",
                            timer_label(self.guard.rage_t)));
                    }
                    if self.guard.bow_fire_t > 0.0 {
                        parts.push(format!("Api {}d",
                            timer_label(self.guard.bow_fire_t)));
                    }
                    parts.join(" | ")
                };
                let need = mw(&line1, 14.0)
                    .max(mw(&line2, 13.0) + 26.0 * fr.s)
                    + 20.0 * fr.s;
                self.settings.chip_cache =
                    Some((key, line1, line2, need));
            }
            if let Some((_, line1, line2, need)) =
                self.settings.chip_cache.clone() {
                let rect = sword_chip_layout(fr.view_w, fr.s,
                    fr.oy, self.settings.mirror, need, panel_w, notif_bottom);
                let (cx0, cy0, cw, ch) = rect;
                let chip_ready = line1.contains("siap")
                    || line2.contains("siap");
                let chip_pulse = if chip_ready {
                    0.72 + 0.28 * (fr.time * 4.0).sin() as f32
                } else { 1.0 };
                draw_rounded_gradient(cx0, cy0, cw, ch, 11.0 * fr.s,
                    Color::new(0.11, 0.10, 0.09, 0.86),
                    Color::new(0.04, 0.035, 0.03, 0.86));
                draw_rounded_lines(cx0, cy0, cw, ch, 11.0 * fr.s,
                    2.0 * fr.s * chip_pulse,
                    if self.progress.weapon >= 1
                        || self.guard.rage_t > 0.0
                        || self.guard.bow_fire_t > 0.0 {
                        Color::new(1.0, 0.55, 0.35, 0.9)
                    } else { Color::new(0.55, 0.90, 1.0, 0.85) });
                draw_text_fit(&line1, cx0 + 10.0 * fr.s,
                          cy0 + 17.0 * fr.s, 14.0 * fr.s,
                          cw - 20.0 * fr.s,
                          Color::new(1.0, 0.92, 0.55, 1.0));
                pixel_icon(if self.progress.weapon == 3 { 19 }
                           else if self.progress.weapon == 2
                           || self.guard.bow_fire_t > 0.0 { 17 }
                           else if self.progress.weapon == 1
                           || self.guard.rage_t > 0.0 { 16 }
                           else { 13 },
                           cx0 + 14.0 * fr.s, cy0 + 28.0 * fr.s,
                           fr.s * 0.38,
                           if self.guard.rage_t > 0.0
                               || self.guard.bow_fire_t > 0.0 {
                               Color::new(1.0, 0.55, 0.35, 1.0)
                           } else if self.guard.sword_buff_t[0] > 0.0 {
                               Color::new(0.55, 0.90, 1.0, 1.0)
                           } else { Color::new(0.6, 0.65, 0.75, 1.0) });
                draw_text_fit(&line2, cx0 + 26.0 * fr.s,
                          cy0 + 32.0 * fr.s, 13.0 * fr.s,
                          cw - 36.0 * fr.s, WHITE);
            }
        }
        // seed/jam/objektif di bawah tombol pojok,
        // berlawanan panel HP (kidal: kiri)
        // satu chip jam/reputasi saja di bawah pojok; seed
        // pindah Pengaturan (kurang clutter kanan atas)
        // chip dibatasi tepi kompas +8, teks menyusut muat:
        // teks terpanjang tidak lagi menutup kompas
        {
            let (line, lw) = &hud_clock;
            let (cx, cw, fs) = hud_chip_layout(fr.view_w, fr.s,
                self.settings.mirror, fr.compass, *lw,
                16.0 * fr.s);
            draw_rounded_rectangle(cx, fr.oy + 42.0 * fr.s,
                cw, 16.0 * fr.s, 8.0 * fr.s,
                Color::new(0.05, 0.08, 0.3, 0.82));
            draw_circle(cx + 5.0 * fr.s, fr.oy + 50.0 * fr.s,
                3.0 * fr.s, Color::new(0.45, 0.90, 0.60, 1.0));
            draw_text(line, cx + 7.0 * fr.s,
                fr.oy + 54.0 * fr.s, 11.0 * fr.s * fs,
                Color::new(0.85, 0.95, 0.85, 0.95));
        }
        if let Some((obj, ow, ready)) = &hud.obj {
            // chip Tugas di bawah kompas, lebar mengikuti teks
            // (maks 46% layar); cap kolom pojok hanya saat
            // tumpukan notifikasi turun ke baris quest
            let cw = (ow + 30.0 * fr.s).min(
                if notif_bottom > 78.0 { 172.0 * fr.s }
                else { fr.view_w * fr.s * 0.46 });
            let cx = if self.settings.mirror {
                SAFE_MARGIN * fr.s
            } else {
                fr.view_w * fr.s - SAFE_MARGIN * fr.s - cw
            };
            ff_panel(cx, fr.oy + 78.0 * fr.s, cw, 24.0 * fr.s, fr.s);
            ui_text_fit(obj, cx + 13.0 * fr.s,
                fr.oy + 94.0 * fr.s, 12.5 * fr.s,
                cw - 22.0 * fr.s,
                if *ready { Color::new(0.91, 0.71, 0.30, 1.0) }
                else { Color::new(0.88, 0.82, 1.0, 1.0) });
        }
        // notifikasi ujung atas: banner mentok y8 di kolom
        // tengah (panel HP <-> pojok), popup bertumpuk di
        // bawahnya dalam kolom sama. Teks banner panjang
        // dibungkus multi-baris, bukan menyusut tak terbaca.
        let banner_on = self.combat.banner_timer > 0.0
            && self.progress.state == State::Play;
        let wrap = banner_on && banner_wrap.len() > 1;
        if banner_on {
            let a = (self.combat.banner_timer / 0.6).clamp(0.0, 1.0)
                * (0.35 + 0.65 * banner_pop.min(1.0));
            let bw = hud.bw.min(nw0 - 24.0 * fr.s);
            let bx = nx0 + (nw0 - bw) / 2.0 - 12.0 * fr.s;
            let by = fr.oy + 8.0 * fr.s
                - (1.0 - banner_pop.min(1.0)) * 12.0 * fr.s * anim_amp;
            draw_rounded_gradient(bx, by,
                bw + 24.0 * fr.s, banner_h0 * fr.s, 12.0 * fr.s,
                Color::new(0.11, 0.10, 0.09, 0.92 * a),
                Color::new(0.04, 0.035, 0.03, 0.92 * a));
            draw_rounded_lines(bx, by,
                bw + 24.0 * fr.s, banner_h0 * fr.s, 12.0 * fr.s,
                2.0 * fr.s, Color::new(1.0, 0.92, 0.55, a));
            if level_burst > 0.0 {
                let rr = (1.0 - level_burst) * 70.0 * fr.s * anim_amp
                    + 18.0 * fr.s;
                draw_circle_lines(bx + (bw + 24.0 * fr.s) / 2.0,
                    by + banner_h0 * fr.s / 2.0, rr, 3.0 * fr.s,
                    Color::new(1.0, 0.85, 0.35,
                               level_burst * 0.8));
                for k in 0..10 {
                    let ang = k as f32 * std::f32::consts::TAU / 10.0
                        + fr.time as f32 * 1.5;
                    draw_circle(bx + (bw + 24.0 * fr.s) / 2.0
                            + ang.cos() * rr,
                        by + banner_h0 * fr.s / 2.0 + ang.sin() * rr * 0.45,
                        2.5 * fr.s,
                        Color::new(1.0, 0.92, 0.55, level_burst));
                }
            }
            let col = Color::new(1.0, 0.96, 0.75, a);
            if wrap {
                for (li, line) in banner_wrap.iter().enumerate() {
                    draw_text_fit(line,
                        bx + 12.0 * fr.s,
                        by + (19.0 + li as f32 * 18.0) * fr.s,
                        14.5 * fr.s, bw, col);
                }
            } else {
                draw_text_fit(&self.combat.banner,
                    bx + 12.0 * fr.s, by + 22.0 * fr.s,
                    16.0 * fr.s, bw, col);
            }
        }
        let mut py = popup_y(fr.oy, fr.s,
            if banner_on { banner_h0 } else { 0.0 }, 0);
        for (((text, t), &lines), wrap_text) in
                self.progress.popups.iter().skip(popup_skip)
                    .zip(&popup_lines[popup_skip..])
                    .zip(&popup_wrap[popup_skip..]) {
            let a = (t / 0.6).clamp(0.0, 1.0);
            let full = measure_text(text, None,
                (19.0 * fr.s) as u16, 1.0).width;
            let tw = full.min(nw0 - 24.0 * fr.s);
            // popup panjang di kolom sempit: wrap kata
            // greedy terukur, bukan terpotong "..."
            let ph = 28.0 + (lines - 1) as f32 * 16.0;
            let px = nx0 + (nw0 - tw) / 2.0 - 12.0 * fr.s;
            let age = (2.6 - t).clamp(0.0, 2.6);
            let pin = ease_out_cubic((age / 0.22).min(1.0));
            let py2 = py - (1.0 - pin) * 10.0 * fr.s * anim_amp;
            draw_rounded_gradient(px, py2 - 20.0 * fr.s,
                tw + 24.0 * fr.s, ph * fr.s, 11.0 * fr.s,
                Color::new(0.11, 0.10, 0.09, 0.86 * a * pin),
                Color::new(0.04, 0.035, 0.03, 0.86 * a * pin));
            draw_rounded_lines(px, py2 - 20.0 * fr.s,
                tw + 24.0 * fr.s, ph * fr.s, 11.0 * fr.s,
                1.2 * fr.s,
                Color::new(1.0, 1.0, 1.0, 0.35 * a * pin));
            let col = Color::new(1.0, 0.96, 0.75, a);
            if lines > 1 {
                for (li, line) in wrap_text.iter().enumerate() {
                    draw_text_fit(line,
                        px + 12.0 * fr.s,
                        py2 + li as f32 * 16.0 * fr.s,
                        14.5 * fr.s, tw, col);
                }
            } else {
                draw_text_fit(text, px + 12.0 * fr.s, py2,
                    19.0 * fr.s, tw, col);
            }
            py += (30.0 + (lines - 1) as f32 * 16.0) * fr.s;
        }
        if self.progress.state == State::Play
            && crosshair_ranged(self.world.boat.aboard,
                                 self.progress.weapon,
                                 self.guard.bow_draw_t > 0.0
                                     || self.progress.weapon == 3) {
            // crosshair hanya bidik ranged (panah ditarik/
            // mage); melee marker lock-on, aboard sembunyi: garis gelap + putih
            // + titik emas, terbaca di langit/tanah terang
            let (cx, cy) = (screen_width() / 2.0,
                            fr.oy + VIEW_H * fr.s / 2.0);
            for (a, b) in crosshair_segments(cx, cy,
                    7.0 * fr.s, 11.0 * fr.s) {
                draw_line(a.x, a.y, b.x, b.y, 5.0 * fr.s,
                          Color::new(0.02, 0.03, 0.10, 0.75));
                draw_line(a.x, a.y, b.x, b.y, 2.5 * fr.s,
                          Color::new(1.0, 1.0, 1.0, 0.95));
            }
            draw_circle(cx, cy, 2.5 * fr.s,
                        Color::new(1.0, 0.85, 0.35, 1.0));
        }
        if self.progress.state == State::Play {
            // pojok atas: Peta satu ketuk + Pengaturan roda gigi
            // (Kidal/FPS/Tombol/Suara/grinding di panel Pengaturan)
            for (i, label) in ["Peta", "Pengaturan"].iter().enumerate() {
                let r = fr.top_btns[i];
                draw_rounded_rectangle(r.0 + 2.0 * fr.s,
                    r.1 + 3.0 * fr.s, r.2, r.3, 11.0 * fr.s,
                    Color::new(0.02, 0.03, 0.10, 0.40));
                draw_rounded_gradient(r.0, r.1, r.2, r.3, 11.0 * fr.s,
                    Color::new(0.12, 0.10, 0.09, 0.90),
                    Color::new(0.05, 0.045, 0.04, 0.90));
                draw_rounded_lines(r.0, r.1, r.2, r.3, 11.0 * fr.s,
                    1.6 * fr.s, Color::new(1.0, 1.0, 1.0, 0.65));
                if i == 1 {
                    pixel_icon(11, r.0 + 12.0 * fr.s,
                               r.1 + r.3 / 2.0, fr.s * 0.48, WHITE);
                }
                let tx = r.0 + if i == 1 { 22.0 } else { 8.0 } * fr.s;
                draw_text(label, tx, r.1 + r.3 * 0.68, 12.5 * fr.s, WHITE);
            }
            {
                // kompas: ketuk = reset kamera ke utara; jarum
                // merah menunjuk utara dunia relatif yaw kamera,
                // label U tetap terbaca (bukan warna saja)
                let r = fr.compass;
                let c = vec2(r.0 + r.2 / 2.0, r.1 + r.3 / 2.0);
                let rad = r.2 / 2.0;
                draw_circle(c.x + 2.0 * fr.s, c.y + 3.0 * fr.s,
                    rad, Color::new(0.02, 0.03, 0.10, 0.40));
                draw_circle(c.x, c.y, rad,
                    Color::new(0.04, 0.04, 0.04, 0.78));
                draw_circle_lines(c.x, c.y, rad, 1.6 * fr.s,
                    Color::new(0.78, 0.64, 0.36, 0.85));
                let n = cam_north_screen(self.player.cam_yaw_s);
                let tip = c + n * rad * 0.78;
                let side = vec2(-n.y, n.x);
                draw_triangle(tip,
                    c + side * rad * 0.30,
                    c - side * rad * 0.30,
                    Color::new(0.92, 0.30, 0.28, 0.95));
                draw_triangle(c - n * rad * 0.62,
                    c + side * rad * 0.22,
                    c - side * rad * 0.22,
                    Color::new(0.92, 0.95, 1.0, 0.85));
                draw_circle(c.x, c.y, 3.5 * fr.s,
                    Color::new(0.91, 0.71, 0.30, 1.0));
                let ul = compass_u_pos(r, n);
                draw_text("U", ul.x - 4.0 * fr.s,
                          ul.y + 4.0 * fr.s, 13.0 * fr.s,
                          Color::new(1.0, 0.92, 0.55, 1.0));
            }
            if self.settings.perf_on {
                // overlay performa untuk laporan angka HP asli user:
                // worst = frame terburuk jendela tetap 1 detik
                let (px, py, pw, ph) =
                    perf_rect(fr.view_w, fr.s, fr.oy, self.settings.mirror);
                draw_rounded_rectangle(px, py, pw, ph, 10.0 * fr.s,
                    Color::new(0.02, 0.05, 0.10, 0.82));
                draw_rounded_lines(px, py, pw, ph, 10.0 * fr.s,
                    1.6 * fr.s,
                    Color::new(0.45, 0.95, 0.65, 0.9));
                let fps = if self.settings.perf_ms > 0.01 {
                    1000.0 / self.settings.perf_ms } else { 0.0 };
                let worst = worst_ms(&self.settings.perf_samples,
                                     self.settings.perf_t, 1.0);
                draw_text(&format!("FPS {:.0}  {:.1} ms {}",
                                   fps, self.settings.perf_ms,
                                   quality_name(
                                       self.settings.gfx.grafis)),
                          px + 8.0 * fr.s, py + 15.0 * fr.s,
                          13.0 * fr.s, Color::new(0.75, 1.0, 0.82, 1.0));
                draw_text(&format!("terburuk {:.1} ms", worst),
                          px + 8.0 * fr.s, py + 28.0 * fr.s,
                          12.0 * fr.s, Color::new(1.0, 0.92, 0.65, 1.0));
                draw_text(&format!("dunia {} petak, {}rb titik",
                                   self.settings.render3d.last_chunks,
                                   self.settings.render3d.last_verts / 1000),
                          px + 8.0 * fr.s, py + 41.0 * fr.s,
                          11.5 * fr.s, Color::new(0.85, 0.93, 1.0, 1.0));
                let cs=crate::platform::cull_stats();
                let st=with_world(|w|w.stream_stats());
                draw_text(&format!("npc {} {} {} {} label<=6",
                    self.settings.npc_counts[0],
                    self.settings.npc_counts[1],
                    self.settings.npc_counts[2],
                    self.settings.npc_counts[3]),
                    px + 8.0 * fr.s, py + 54.0 * fr.s,
                    11.0 * fr.s, Color::new(1.0, 0.85, 0.65, 1.0));
                draw_text(&format!("lod{}/{}/{} cull o{} f{}",
                                   self.settings.render3d.lod_counts[0],
                                   self.settings.render3d.lod_counts[1],
                                   self.settings.render3d.lod_counts[2],
                                   self.settings.render3d.cull_occluded,
                                   cs.frustum),
                          px + 8.0 * fr.s, py + 67.0 * fr.s,
                          11.0 * fr.s, Color::new(0.85, 1.0, 0.75, 1.0));
                draw_text(&format!("cell a{} q{} l{} e{} {:.1}/{:.1}MB s{} bf{}k",
                                   st.active,st.queued,st.loading,
                                   st.evicted,
                                   st.bytes as f32/1048576.0,
                                   crate::CELL_BUDGET_BYTES as f32/1048576.0,
                                   cs.small,
                                   cs.backface_tri/1000),
                          px + 8.0 * fr.s, py + 80.0 * fr.s,
                          11.0 * fr.s, Color::new(0.75, 0.90, 1.0, 1.0));
                // budget subsystem Fase 2: ms/budget, merah
                // bila lewat (AI subset upd, chunk subset
                // render: tidak dijumlahkan)
                for (row, idxs) in [(0usize, [0usize, 1, 2]),
                                    (1, [3, 4, usize::MAX])] {
                    // font menyusut: baris subsystem tidak
                    // meluber rect 150 (kidal safe area)
                    let row_w: f32 = idxs.iter()
                        .filter(|&&i| i != usize::MAX)
                        .map(|&i| measure_text(
                            &format!("{} {:.1}/{:.0} ",
                                PERF_LABELS[i],
                                self.settings.perf_sub[i].min(99.9),
                                PERF_BUDGET_MS[i]),
                            None, (11.0 * fr.s) as u16, 1.0).width)
                        .sum();
                    let pfs = 11.0 * fr.s
                        * text_fit_scale(row_w, pw - 16.0 * fr.s);
                    let mut x = px + 8.0 * fr.s;
                    for i in idxs {
                        if i == usize::MAX { break; }
                        let shown = self.settings.perf_sub[i]
                            .min(99.9);
                        let over = (shown * 10.0).round() / 10.0
                            > PERF_BUDGET_MS[i];
                        let txt = format!("{} {:.1}/{:.0} ",
                            PERF_LABELS[i], shown,
                            PERF_BUDGET_MS[i]);
                        draw_text(&txt, x,
                            py + (54.0 + row as f32 * 12.0)
                                * fr.s,
                            pfs,
                            if over {
                                Color::new(1.0, 0.45, 0.40, 1.0)
                            } else {
                                Color::new(0.80, 0.95, 0.85, 1.0)
                            });
                        x += measure_text(&txt, None,
                            pfs.max(1.0).ceil() as u16, 1.0).width;
                    }
                }
            }
            // Boss bar bawah ala Souls: nama + bar merah
            // ramping berbingkai emas saat boss dekat/terlock.
            {
                let hero = self.player.hero_pos[self.player.leader];
                let mut boss: Option<(&'static str, f32)> = None;
                for idx in 0..self.entities.world.ai.len() {
                    let e = self.entities.world.ai.entity_at(idx);
                    let mon = self.entities.world.monster.get_or_default(e);
                    if !matches!(mon.kind, MON_BOSS | MON_PONGGO | MON_BRUTE) { continue; }
                    let h = self.entities.world.health.get_or_default(e);
                    if h.hp <= 0 { continue; }
                    let d = (self.entities.world.pos_of(e) - hero).length();
                    if d < 900.0 || self.combat.lock_monster == Some(e) {
                        boss = Some((if mon.kind == MON_PONGGO {
                            "PONGGO" } else if mon.kind == MON_BRUTE {
                            if mon.rage { "RAJA SLIME — RAGE" }
                            else { "RAJA SLIME" }
                        } else { "GOLEM PUNCAK" },
                            h.hp as f32 / h.max_hp.max(1) as f32));
                    }
                }
                if let Some((name, frac)) = boss {
                    let bw = (fr.view_w * 0.52).min(460.0) * fr.s;
                    let bx = (fr.view_w * fr.s - bw) / 2.0;
                    let by = fr.oy + (VIEW_H - 58.0) * fr.s;
                    let nw = measure_text(name, None,
                        (17.0 * fr.s) as u16, 1.0).width;
                    draw_text(name, bx + (bw - nw) / 2.0, by,
                        17.0 * fr.s, Color::new(0.95, 0.90, 0.78, 1.0));
                    draw_rectangle(bx, by + 6.0 * fr.s, bw, 7.0 * fr.s,
                        Color::new(0.02, 0.02, 0.02, 0.88));
                    draw_rectangle(bx, by + 6.0 * fr.s,
                        bw * frac.clamp(0.0, 1.0), 7.0 * fr.s,
                        Color::new(0.62, 0.10, 0.12, 1.0));
                    draw_rectangle_lines(bx, by + 6.0 * fr.s, bw,
                        7.0 * fr.s, 1.4 * fr.s, UI_GOLD);
                    pixel_marker(bx, by + 9.5 * fr.s, 5.0 * fr.s, UI_GOLD);
                    pixel_marker(bx + bw, by + 9.5 * fr.s, 5.0 * fr.s, UI_GOLD);
                }
            }
            if DESKTOP {
                // HUD desktop: tanpa joystick/tombol sentuh;
                // bilah petunjuk tombol + prompt konteks [G]
                let hint = desktop_hint_for(self.progress.weapon,
                    &self.settings.bindings,
                    self.settings.pad_active
                        && self.settings.pad.connected);
                let hw0 = measure_text(&hint, None, (16.0 * fr.s) as u16, 1.0).width;
                let hfs = 16.0 * fr.s * ((fr.view_w * fr.s
                    - 56.0 * fr.s) / hw0.max(1.0)).clamp(0.35, 1.0);
                let hw = hw0 * hfs / (16.0 * fr.s);
                let hx2 = (fr.view_w * fr.s - hw) / 2.0;
                let hy = fr.oy + VIEW_H * fr.s - 34.0 * fr.s;
                draw_rounded_rectangle(hx2 - 14.0 * fr.s, hy - 20.0 * fr.s,
                    hw + 28.0 * fr.s, 28.0 * fr.s, 12.0 * fr.s,
                    Color::new(0.05, 0.08, 0.30, 0.78));
                draw_text(&hint, hx2, hy, hfs,
                          Color::new(0.88, 0.93, 1.0, 0.95));
                if !fr.labels[1].is_empty() {
                    let ctx = if self.settings.pad_active
                        && self.settings.pad.connected {
                        format!("[Y] {}", fr.labels[1])
                    } else {
                        format!("[{}] {}",
                            key_name(self.settings.bindings.0[ACT_CONTEXT]),
                            fr.labels[1])
                    };
                    let cw = measure_text(&ctx, None,
                        (20.0 * fr.s) as u16, 1.0).width;
                    let cx2 = (fr.view_w * fr.s - cw) / 2.0;
                    draw_rounded_rectangle(cx2 - 14.0 * fr.s, hy - 62.0 * fr.s,
                        cw + 28.0 * fr.s, 32.0 * fr.s, 12.0 * fr.s,
                        Color::new(0.14, 0.42, 0.26, 0.92));
                    draw_rounded_lines(cx2 - 14.0 * fr.s,
                        hy - 62.0 * fr.s, cw + 28.0 * fr.s, 32.0 * fr.s,
                        12.0 * fr.s, 2.0 * fr.s, Color::new(1.0, 0.92, 0.55, 1.0));
                    draw_text(&ctx, cx2, hy - 40.0 * fr.s,
                              20.0 * fr.s, WHITE);
                }
            } else {
            let base = if self.player.joy_id.is_some() { self.player.joy_origin } else { fr.joy_home };
            let base_a = if self.player.joy_id.is_some() { 0.30 } else { 0.16 };
            draw_circle(base.x, base.y, fr.joy_r, Color::new(0.03, 0.03, 0.03, base_a));
            draw_circle_lines(base.x, base.y, fr.joy_r, 3.0 * fr.s, Color::new(1.0, 1.0, 1.0, base_a + 0.25));
            draw_circle_lines(base.x, base.y, fr.joy_r * 0.55, 2.0 * fr.s, Color::new(1.0, 1.0, 1.0, base_a * 0.7));
            for k in 0..4 { // tick arah mata angin joystick
                let ta = k as f32 * std::f32::consts::FRAC_PI_2;
                draw_circle(base.x + ta.cos() * fr.joy_r * 0.86,
                               base.y + ta.sin() * fr.joy_r * 0.86,
                               3.0 * fr.s,
                               Color::new(0.91, 0.71, 0.30,
                                          base_a + 0.30));
            }
            let knob_target = if self.player.joy_id.is_some() {
                base + (self.player.joy_pos - self.player.joy_origin).clamp_length_max(fr.joy_r)
            } else { base };
            let (kx, ky) = self.settings.ui_anim.joy_knob;
            let knob = if kx == 0.0 && ky == 0.0 { knob_target }
                else { vec2(approach(kx, knob_target.x, fr.raw_dt, 26.0),
                            approach(ky, knob_target.y, fr.raw_dt, 26.0)) };
            self.settings.ui_anim.joy_knob = (knob.x, knob.y);
            draw_circle(knob.x, knob.y, 26.0 * fr.s * self.settings.btn_scale, Color::new(0.10, 0.09, 0.08, 0.62));
            draw_circle_lines(knob.x, knob.y, 26.0 * fr.s * self.settings.btn_scale, 2.5 * fr.s,
                Color::new(1.0, 1.0, 1.0, 0.80));
            draw_circle_lines(knob.x, knob.y,
                19.0 * fr.s * self.settings.btn_scale, 2.0 * fr.s,
                Color::new(0.78, 0.64, 0.36, 0.55));
            draw_circle(knob.x - 8.0 * fr.s, knob.y - 9.0 * fr.s, 7.0 * fr.s, Color::new(1.0, 1.0, 1.0, 0.35));
            // warna cincin per fungsi + ikon pixel di atas label:
            // Serang merah, Skill ungu, Parry cyan, Dash langit,
            // Bantu hijau, Tas emas, Gali cokelat, Karakter pink
            let btn_col = [
                Color::new(0.98, 0.80, 0.38, 1.0),
                Color::new(0.85, 0.62, 0.36, 1.0),
                Color::new(0.98, 0.42, 0.40, 1.0),
                Color::new(0.95, 0.58, 0.85, 1.0),
                Color::new(0.48, 0.95, 0.58, 1.0),
                Color::new(0.55, 0.92, 1.0, 1.0),
                Color::new(0.78, 0.60, 1.0, 1.0),
                Color::new(0.55, 0.85, 1.0, 1.0),
                Color::new(0.62, 0.95, 0.72, 1.0),
                Color::new(0.75, 0.55, 1.0, 1.0),
                Color::new(0.45, 0.95, 0.60, 1.0),
                Color::new(1.0, 0.85, 0.35, 1.0), // Lock emas
            ];
            let btn_icon = [10usize, 8, 0, 9, 7, 4, 5, 6, 12, 21, 22, 20];
            for i in 0..12 {
                if i == 1 && fr.labels[1].is_empty() { continue; }
                let (bx, by) = fr.btns[i];
                let ready_btn = i == 6 || i == 9 || i == 10;
                let (press, ready_pulse) = self.settings.ui_anim
                    .button(i, fr.held[i], ready_btn
                        && self.guard.skill_cd.iter().all(|&c| c <= 0.0),
                        fr.raw_dt);
                let r = fr.btn_r[i] * fr.s
                    * (1.0 - 0.09 * press * anim_amp)
                    * (1.0 + 0.05 * ready_pulse * anim_amp);
                // cast mage ditolak (perahu/mancing/udara, Heal
                // HP penuh): tombol digelapkan + cakram "—" di
                // bawah, sama jujurnya dengan chip HUD
                let cast_blocked = mage_touch_cast_blocked(i,
                    self.progress.weapon, self.world.boat.aboard,
                    self.progress.fish_state != FishState::Idle,
                    self.player.jump_z[self.player.leader] > 0.0,
                    self.progress.hp,
                    max_hp(self.progress.level),
                    self.guard.stamina);
                let a = if cast_blocked { 0.20 }
                    else { 0.44 + 0.26 * press };
                draw_circle(bx + 3.0 * fr.s, by + 4.0 * fr.s, r,
                    Color::new(0.02, 0.03, 0.10, 0.35));
                draw_circle(bx, by, r * (1.0 + 0.10 * press),
                    Color::new(btn_col[i].r, btn_col[i].g,
                               btn_col[i].b, 0.16 * press
                                   + 0.22 * ready_pulse));
                draw_circle(bx, by, r, Color::new(0.04, 0.04, 0.04, a));
                draw_circle(bx - r * 0.28, by - r * 0.34, r * 0.42,
                    Color::new(1.0, 1.0, 1.0, 0.10 + 0.10 * press));
                draw_circle_lines(bx, by, r, 3.5 * fr.s,
                    Color::new(btn_col[i].r, btn_col[i].g,
                               btn_col[i].b, a + 0.45));
                draw_circle_lines(bx, by, r * 0.84, 1.8 * fr.s,
                    Color::new(btn_col[i].r, btn_col[i].g,
                               btn_col[i].b, a * 0.55));
                let icon_kind = if i == 1 && fr.labels[1] != "Gali" { 9 }
                    else if i == 2 { self.progress.weapon }
                    else if i == 6 && self.progress.weapon == 0 { 13 }
                    else if i == 6 && self.progress.weapon == 1 { 15 }
                    else if i == 6 && self.progress.weapon == 2 { 17 }
                    else if i == 9 && self.progress.weapon >= 1
                        && self.progress.weapon <= 2 { 16 }
                    else if i == 9 && self.progress.weapon == 3 { 19 }
                    else if i == 10 && self.progress.weapon == 3 { 18 }
                    else { btn_icon[i] };
                pixel_icon(icon_kind, bx, by - r * 0.30,
                           fr.s * (r / fr.s) / 46.0,
                           Color::new(0.95, 0.97, 1.0,
                               if cast_blocked { 0.40 }
                               else { 0.95 }));
                if i == 4 && self.companion.cmd_cd > 0.0 {
                    // overlay self.combat.cooldown perintah: cakram gelap menyusut
                    draw_circle(bx, by, r * (self.companion.cmd_cd / 7.0).clamp(0.0, 1.0),
                        Color::new(0.02, 0.03, 0.10, 0.55));
                }
                // cooldown skill: cakram + busur radial + detik.
                // Pedang Benteng Baja/Anti-Sihir + Rage tombak cd 25
                // dtk, cincin terang selama buff aktif 10 dtk;
                // Terjang tombak cd 6 dtk di tombol 6.
                let skill_state = if i == 2 && self.progress.weapon == 2
                        && self.guard.bow_gap_t > 0.0 {
                        // jeda anti-spam panah di tombol Serang:
                        // cakram + detik sama seperti skill
                        Some((self.guard.bow_gap_t, 0.0,
                              self.guard.bow_gap_max))
                    } else if i == 6 && self.progress.weapon == 0 {
                        Some((self.guard.sword_skill_cd[0],
                              self.guard.sword_buff_t[0], SWORD_SKILL_CD))
                    } else if i == 10 && self.progress.weapon == 0 {
                        Some((self.guard.sword_skill_cd[1],
                              self.guard.sword_buff_t[1], SWORD_SKILL_CD))
                    } else if i == 9 && self.progress.weapon >= 1
                        && self.progress.weapon <= 2 {
                        Some((self.guard.rage_cd, self.guard.rage_t,
                              RAGE_CD))
                    } else if i == 6 && self.progress.weapon == 2 {
                        Some((self.guard.skill_cd[2],
                              self.guard.bow_fire_t, BOW_FIRE_CD))
                    } else if i == 6 && self.progress.weapon == 1 {
                        // Terjang juga menunggu cooldown dash biasa:
                        // cakram tombol sama jujurnya dengan chip
                        Some((self.guard.skill_cd[1].max(self.guard.dash_cd),
                              0.0, SPEAR_DASH_CD))
                    } else if i == 6 && self.progress.weapon == 3 {
                        Some((self.guard.mage_skill_cd
                                  [self.guard.mage_element as usize],
                              0.0,
                              mage_skill(self.guard.mage_element,
                                         self.progress.level).cd))
                    } else if i == 9 && self.progress.weapon == 3 {
                        Some((self.guard.mage_switch_cd, 0.0,
                              ELEMENT_SWITCH_CD))
                    } else if i == 10 && self.progress.weapon == 3 {
                        Some((self.guard.mage_heal_cd, 0.0,
                              MAGE_HEAL_CD))
                    } else if i == 6 && self.progress.weapon <= 2 {
                        Some((self.guard.skill_cd[self.progress.weapon],
                              0.0, skill_cooldown(self.progress.weapon)))
                    } else { None };
                if cast_blocked {
                    // cakram gelap penuh + "—": cast ditolak
                    // sekarang, mengalahkan tampilan cooldown
                    // (chip juga menampilkan — lebih dulu)
                    draw_circle(bx, by, r,
                        Color::new(0.02, 0.03, 0.10, 0.62));
                    let t = "—";
                    let tw = measure_text(t, None,
                        (17.0 * fr.s) as u16, 1.0).width;
                    draw_text(t, bx - tw / 2.0, by - r * 0.62,
                              17.0 * fr.s,
                              Color::new(0.75, 0.80, 0.90, 0.95));
                } else if let Some((cd, buff, cd_max)) = skill_state {
                    if buff > 0.0 {
                        draw_circle_lines(bx, by, r * 1.12, 4.5 * fr.s,
                            Color::new(btn_col[i].r, btn_col[i].g,
                                       btn_col[i].b, 0.98));
                        let t = format!("{}", timer_label(buff));
                        let tw = measure_text(&t, None,
                            (17.0 * fr.s) as u16, 1.0).width;
                        draw_text(&t, bx - tw / 2.0, by - r * 0.62,
                                  17.0 * fr.s,
                                  Color::new(0.75, 1.0, 0.85, 1.0));
                    } else if cd > 0.0 {
                        let frac = (cd / cd_max).clamp(0.0, 1.0);
                        draw_circle(bx, by, r * frac,
                            Color::new(0.02, 0.03, 0.10, 0.55));
                        draw_arc(bx, by, r * 1.10, 4.5 * fr.s,
                            frac, Color::new(1.0, 0.92, 0.55, 0.95));
                        let t = format!("{}", timer_label(cd));
                        let tw = measure_text(&t, None,
                            (17.0 * fr.s) as u16, 1.0).width;
                        draw_text(&t, bx - tw / 2.0, by - r * 0.62,
                                  17.0 * fr.s,
                                  Color::new(1.0, 0.92, 0.55, 1.0));
                    }
                }
                if i == 7 {
                    if self.guard.dash_cd > 0.0 {
                        draw_circle(bx, by, r * (self.guard.dash_cd / DASH_COOLDOWN).clamp(0.0, 1.0),
                            Color::new(0.02, 0.03, 0.10, 0.55));
                    } else if self.guard.dash_t > 0.0 {
                        draw_circle_lines(bx, by, r * 1.12, 4.0 * fr.s,
                            Color::new(0.65, 0.92, 1.0, 0.95));
                    }
                }
                if i == 5 {
                    if self.guard.guard_break_t > 0.0 { // stagger: cakram merah menyusut
                        draw_circle(bx, by,
                            r * (self.guard.guard_break_t / GUARD_BREAK_T).clamp(0.0, 1.0),
                            Color::new(0.55, 0.08, 0.08, 0.60));
                    } else if self.guard.blocking { // guard naik: cincin baja-emas
                        draw_circle_lines(bx, by, r * 1.12, 4.5 * fr.s,
                            Color::new(0.85, 0.72, 0.38, 0.95));
                    } else if self.guard.parry_t > 0.0 { // jendela tangkis: cincin cyan
                        draw_circle_lines(bx, by, r * 1.12, 4.0 * fr.s,
                            Color::new(0.65, 0.92, 1.0, 0.95));
                    } else if self.guard.block_recover > 0.0 { // recovery lepas tameng
                        draw_circle(bx, by, r * (self.guard.block_recover / BLOCK_RECOVERY).clamp(0.0, 1.0),
                            Color::new(0.02, 0.03, 0.10, 0.55));
                    } else if self.guard.parry_cd > 0.0 { // recovery parry
                        draw_circle(bx, by, r * (self.guard.parry_cd / PARRY_RECOVERY).clamp(0.0, 1.0),
                            Color::new(0.02, 0.03, 0.10, 0.55));
                    }
                }
                // label terbaca tapi selalu muat diameter:
                // font dasar dibatasi, label panjang (Konteks
                // "Naik Perahu") menyusut secukupnya
                let fs0 = (fr.btn_r[i] * 0.40).clamp(10.5, 14.0) * fr.s;
                let lw0 = measure_text(fr.labels[i], None,
                    fs0 as u16, 1.0).width;
                let fs = if lw0 > r * 1.88 {
                    (fs0 * r * 1.88 / lw0).max(7.5 * fr.s)
                } else { fs0 };
                let lw = measure_text(fr.labels[i], None, fs as u16, 1.0).width;
                draw_text(fr.labels[i], bx - lw / 2.0,
                          by + r * 0.52 + fs * 0.36, fs,
                          if cast_blocked {
                              Color::new(0.75, 0.80, 0.90, 0.75)
                          } else { WHITE });
            }
            }
        } else {
            let choice_pending = self.progress.state == State::Talk
                && self.progress.talk_action != TalkAction::None;
            let box_y = fr.oy + VIEW_H * fr.s
                - if choice_pending { 212.0 } else { 156.0 } * fr.s;
            ff_panel(28.0 * fr.s, box_y, fr.view_w * fr.s - 56.0 * fr.s,
                if choice_pending { 192.0 } else { 136.0 } * fr.s, fr.s);
            let talk_owned: String;
            let (panel_title, panel_text) = if self.progress.state == State::Talk
                && !self.progress.talk_text.is_empty() {
                talk_owned = self.progress.talk_text
                    [self.progress.talk_line.min(self.progress.talk_text.len() - 1)]
                    .clone();
                (self.progress.talk_name.clone(), talk_owned.as_str())
            } else {
                (NPC_NAMES[idx_clamp(self.progress.talk_npc, 3)].to_string(),
                 npc_lines(self.progress.talk_npc)[self.progress.talk_line.min(2)])
            };
            draw_text(&panel_title,
                52.0 * fr.s, box_y + 36.0 * fr.s, 22.0 * fr.s, Color::new(1.0, 0.92, 0.55, 1.0));
            // wrap hanya saat baris/lebar berubah (dulu: alokasi per kata
            // per frame selama dialog tampil)
            let wrap_key = (self.progress.state == State::Talk, self.progress.level as usize, self.progress.xp as usize, self.progress.talk_npc,
                self.progress.talk_line + panel_text.len() * 16,
                (fr.view_w * fr.s) as i32, (fr.s * 1000.0) as i32);
            if self.settings.wrap_cache.as_ref().map_or(true, |c| c.0 != wrap_key) {
                let mut lines: Vec<String> = Vec::new();
                let mut cur = String::new();
                for word in panel_text.split(' ') {
                    let trial = if cur.is_empty() { word.to_string() } else { format!("{} {}", cur, word) };
                    if measure_text(&trial, None, (24.0 * fr.s) as u16, 1.0).width > fr.view_w * fr.s - 130.0 * fr.s {
                        lines.push(cur);
                        cur = word.to_string();
                    } else {
                        cur = trial;
                    }
                }
                lines.push(cur);
                self.settings.wrap_cache = Some((wrap_key, lines));
            }
            let empty_lines: Vec<String> = Vec::new();
            let lines = self.settings.wrap_cache.as_ref().map_or(&empty_lines, |c| &c.1);
            let shown = self.settings.ui_anim.dialog(panel_text,
                                                     fr.raw_dt);
            let mut remain = shown;
            for (i, l) in lines.iter().enumerate() {
                let take = remain.min(l.chars().count());
                remain -= take;
                let part: String = l.chars().take(take).collect();
                if !part.is_empty() {
                    draw_text(&part, 52.0 * fr.s,
                        box_y + (74.0 + i as f32 * 30.0) * fr.s,
                        24.0 * fr.s, WHITE);
                }
            }
            let at_choice = self.progress.state == State::Talk
                && self.progress.talk_action != TalkAction::None
                && self.progress.talk_line + 1
                    >= self.progress.talk_text.len().max(1);
            if at_choice {
                if let Some((yes_label, no_label)) =
                    self.quest_choice_labels() {
                    let (yes, no) = self.quest_choice_rects(fr);
                    for (r, label) in [(yes, yes_label), (no, no_label)] {
                        draw_rounded_gradient(r.0, r.1, r.2, r.3,
                            12.0 * fr.s,
                            Color::new(0.16, 0.42, 0.72, 0.95),
                            Color::new(0.08, 0.24, 0.48, 0.95));
                        draw_rounded_lines(r.0, r.1, r.2, r.3,
                            12.0 * fr.s, 2.0 * fr.s,
                            Color::new(1.0, 0.92, 0.55, 1.0));
                        let tw = measure_text(label, None,
                            (20.0 * fr.s) as u16, 1.0).width;
                        draw_text(label, r.0 + (r.2 - tw) / 2.0,
                            r.1 + r.3 / 2.0 + 7.0 * fr.s, 20.0 * fr.s, WHITE);
                    }
                }
            } else {
                let ha = 0.55 + 0.45 * (fr.time * 3.0).sin() as f32;
                draw_text("Ketuk untuk lanjut >",
                    fr.view_w * fr.s - 252.0 * fr.s, box_y + 118.0 * fr.s, 20.0 * fr.s,
                    Color::new(0.8, 0.88, 1.0, ha));
            }
        }
        // Panel keluar: bool sudah false (input dunia hidup),
        // visual fade/slide mundur <=0,22 dtk tanpa memblokir.
        if self.progress.state == State::Play {
            let opens = [self.settings.bag_open,
                self.settings.settings_open, self.settings.map_open,
                self.settings.shop_open,
                self.settings.social_open.is_some(),
                self.settings.help_open, self.settings.sound_open,
                self.settings.bind_open];
            for kind in 0..8 {
                if opens[kind] { continue; }
                if self.settings.ui_anim.panel[kind] <= 0.01 {
                    self.settings.ui_anim.panel[kind] = 0.0;
                    continue;
                }
                let p = self.settings.ui_anim.tick_panel(
                    kind, false, fr.raw_dt);
                ui_transform(0.0,
                    (1.0 - p) * 18.0 * fr.s * anim_amp,
                    0.55 * p);
                match kind {
                    0 => self.draw_bag(fr),
                    1 => self.draw_settings(fr),
                    2 => self.draw_map(fr),
                    3 => self.draw_shop(fr),
                    4 => self.draw_social(fr),
                    5 => self.draw_controls(fr),
                    6 => self.draw_sound(fr),
                    _ => self.draw_bindings(fr),
                }
                ui_transform_reset();
            }
        }
    }

    // interior bangunan: satu ruangan, lantai kayu, dinding, perabot
    // dinding, keset pintu; hero digambar di atasnya lalu HUD sama
}
