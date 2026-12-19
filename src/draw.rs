// Gambar: rumah, NPC, pohon, hero, panel FF, layar judul, layout tombol.
use crate::*;

// Margin aman UI kritis (unit logis VIEW_H=480): notch landscape,
// lengkungan sudut, dan zona gestur tepi tidak menelan HUD/tombol
// saat immersive fullscreen; dunia/dekorasi tetap bleed penuh.
pub(crate) const SAFE_MARGIN: f32 = 28.0;

// bantuan keyboard F1 (dua kolom 10 baris), SATU sumber
// untuk panel + tes: label mengikuti binding nyata dan
// cadangan yang masih aktif (key_label), bukan teks tetap.
// Mage eksplisit: skill = skill elemen, skill2 = ganti
// elemen, Heal terpisah.
pub(crate) fn key_help(b: &Bindings)
    -> (Vec<(String, &'static str)>, Vec<(String, &'static str)>) {
    let k = |a: usize| key_label(b, a);
    let ks = |a: usize| key_name_short(b.0[a]);
    let left = vec![
        (format!("{}/{}/{}/{} / Panah", ks(ACT_UP),
                 ks(ACT_LEFT), ks(ACT_DOWN), ks(ACT_RIGHT)),
         "Gerak relatif kamera"),
        (k(ACT_SPRINT), "Sprint"),
        (k(ACT_ATTACK), "Serang (tahan: tarik panah)"),
        (k(ACT_SKILL), "Skill (mage: skill elemen)"),
        (k(ACT_SKILL2), "Skill 2 (pedang: tusuk; mage: elemen)"),
        (k(ACT_TWOHAND), "Dua tangan tombak/catalyst (pedang selalu dua tangan)"),
        (k(ACT_JUMP), "Lompat (lewati pagar rendah)"),
        (format!("{} / {}", key_name(b.0[ACT_PARRY]),
                 key_name(b.0[ACT_DASH])), "Parry/block / Dash"),
        (k(ACT_HELP), "Bantu (volley pendamping)"),
        (k(ACT_CONTEXT), "Konteks: bicara/masuk/pancing/gali"),
        (k(ACT_CHAR), "Ganti karakter"),
    ];
    let right = vec![
        (k(ACT_BAG), "Tas / equipment"),
        (format!("{} (Tab/panah+Enter)", key_name(b.0[ACT_MAP])),
         "Peta"),
        (k(ACT_SETTINGS), "Pengaturan (rebind di Kontrol)"),
        (format!("{} / {}", key_name(b.0[ACT_SOUND]),
                 key_name(b.0[ACT_OUTFIT])),
         "Suara / ganti pakaian"),
        (k(ACT_HEAL), "Heal mage"),
        ("1-4 / 1-9".into(), "Pilihan sosial / baris Tas"),
        ("Panah+Enter".into(), "Navigasi panel"),
        ("Y / N".into(), "Ya / tidak (quest/toko/peta)"),
        (k(ACT_CAMRESET), "Reset kamera ke utara"),
        (k(ACT_TORCH), "Obor (malam lebih jauh)"),
        (k(ACT_SHOULDER), "Ganti bahu TPS (mode di Pengaturan)"),
        (k(ACT_LOCK), "Lock-on musuh (seret: ganti target)"),
        ("F3 / F11".into(), "FPS / layar penuh"),
    ];
    (left, right)
}
// bilah petunjuk mengikuti binding nyata + cadangan aktif +
// perangkat terakhir (input-systems: prompt ganti glyph
// tanpa restart). Mage menyebut skill elemen/ganti elemen/
// heal, DAN peta seperti senjata lain.
pub(crate) fn desktop_hint_for(weapon: usize, b: &Bindings,
                               pad: bool) -> String {
    if pad {
        return if weapon == 1 {
            "Stik kiri gerak (mentok sprint) - X serang - RB skill - RT skill 2 - LB parry - B dash - A lompat - Y konteks - Back tas - Dpad kanan peta - Dpad atas 2T (1x dua tangan) - tahan LB+X shield-poke - Start pengaturan - stik kanan kamera".into()
        } else {
            "Stik kiri gerak (mentok sprint) - X serang - RB skill - RT skill 2 - LB parry - B dash - A lompat - Y konteks - Back tas - Dpad kanan peta - Dpad atas Anti-Sihir - Start pengaturan - stik kanan kamera".into()
        };
    }
    let k = |a: usize| key_name_short(b.0[a]);
    let (skill, skill2) = match weapon {
        0 => ("Benteng", "Tusuk"), 1 => ("Terjang", "Rage"),
        2 => ("Api", "Rage"), _ => ("skill elemen", "ganti elemen"),
    };
    let heal = if weapon == 3 {
        format!(" - {} heal", k(ACT_HEAL))
    } else if weapon == 1 {
        format!(" - {} dua tangan - tahan parry+serang shield-poke",
                k(ACT_TWOHAND))
    } else if weapon == 0 {
        format!(" - {} Anti-Sihir (pedang selalu dua tangan)",
                k(ACT_HEAL))
    } else { String::new() };
    format!("{}/{}/{}/{} gerak - {}{} serang - {}{} {} - {} {}{} - {} parry - {} dash - {} lock-on - {} tas - {} peta - seret: kamera - {} utara - F1",
        k(ACT_UP), k(ACT_LEFT), k(ACT_DOWN), k(ACT_RIGHT),
        k(ACT_ATTACK), alt_suffix(b, ACT_ATTACK),
        k(ACT_SKILL), alt_suffix(b, ACT_SKILL), skill,
        k(ACT_SKILL2), skill2,
        heal, k(ACT_PARRY), k(ACT_DASH), k(ACT_LOCK),
        k(ACT_BAG), k(ACT_MAP),
        k(ACT_CAMRESET))
}

pub(crate) fn shadow(cx: f32, gy: f32, rx: f32, s: f32, a: f32) {
    draw_ellipse(cx, gy, rx * s, rx * 0.28 * s, 0.0, Color::new(0.05, 0.1, 0.05, a));
}
// Panel HUD remake Codixel: band datar (bukan gradien halus),
// bingkai pixel ganda putih-emas, stud sudut, bayangan bawah.
// Kontras teks >= 4.5:1 di atas biru tua (game-ui-ux).
pub(crate) const UI_GOLD: Color = Color::new(0.78, 0.64, 0.36, 1.0);
pub(crate) const UI_GOLD_HI: Color = Color::new(0.95, 0.82, 0.52, 1.0);
pub(crate) const UI_INK: Color = Color::new(0.05, 0.045, 0.04, 0.92);
// Ornamen sudut Codixel: cluster pixel belah ketupat emas
// (palet terbatas, bukan gradien) di empat sudut panel.
pub(crate) fn ui_corner_ornaments(x: f32, y: f32, w: f32, h: f32, s: f32) {
    for (cx, cy) in [(x, y), (x + w, y), (x, y + h), (x + w, y + h)] {
        for (dx, dy, c) in [(0.0, -3.0, UI_GOLD_HI), (-3.0, 0.0, UI_GOLD),
                            (3.0, 0.0, UI_GOLD), (0.0, 3.0, UI_GOLD),
                            (0.0, 0.0, UI_GOLD_HI)] {
            draw_rectangle(cx + (dx - 1.5) * s, cy + (dy - 1.5) * s,
                3.0 * s, 3.0 * s, c);
        }
    }
}
// Panel ala Elden Ring (bahasa visual orisinal): gelap
// transparan, garis emas tipis ganda, sudut hampir siku.
// Kontras teks >= 4.5:1 di atas hitam hangat.
pub(crate) fn ff_panel(x: f32, y: f32, w: f32, h: f32, s: f32) {
    let r = 4.0 * s;
    draw_rounded_rectangle(x + 3.0 * s, y + 5.0 * s, w, h, r,
        Color::new(0.0, 0.0, 0.0, 0.45));
    draw_rounded_gradient(x, y, w, h, r,
        Color::new(0.10, 0.09, 0.08, 0.94),
        Color::new(0.03, 0.03, 0.03, 0.96));
    draw_rounded_lines(x, y, w, h, r, 1.6 * s,
        Color::new(0.78, 0.64, 0.36, 0.95));
    draw_rounded_lines(x + 3.0 * s, y + 3.0 * s,
        w - 6.0 * s, h - 6.0 * s, 3.0 * s,
        1.0 * s, Color::new(0.78, 0.64, 0.36, 0.35));
    ui_corner_ornaments(x, y, w, h, s);
}
// penanda peta belah ketupat pixel (cluster rect, bukan
// lingkaran halus): outline gelap + isi + titik terang
pub(crate) fn pixel_marker(cx: f32, cy: f32, r: f32, col: Color) {
    for (rr, c) in [(r, Color::new(0.05, 0.05, 0.12, 1.0)),
                    (r * 0.72, col)] {
        let steps = 4;
        for i in 0..steps {
            let f = i as f32 / steps as f32;
            let hw = rr * (0.28 + f * 0.72);
            let y = cy - rr + f * rr;
            draw_rectangle(cx - hw, y, hw * 2.0, rr / steps as f32 + 1.0, c);
            draw_rectangle(cx - hw, cy + rr - (f + 1.0 / steps as f32) * rr,
                           hw * 2.0, rr / steps as f32 + 1.0, c);
        }
    }
    draw_rectangle(cx - r * 0.18, cy - r * 0.42, r * 0.36, r * 0.36,
                   Color::new(1.0, 1.0, 1.0, 0.85));
}
// cincin pilihan pixel: 4 sudut siku, bukan lingkaran halus
pub(crate) fn pixel_ring(cx: f32, cy: f32, r: f32, col: Color) {
    let t = (r * 0.22).max(2.0);
    for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        draw_rectangle(cx + dx * r - if dx < 0.0 { 0.0 } else { r * 0.55 },
                       cy + dy * r - if dy < 0.0 { 0.0 } else { t },
                       r * 0.55, t, col);
        draw_rectangle(cx + dx * r - if dx < 0.0 { 0.0 } else { t },
                       cy + dy * r - if dy < 0.0 { 0.0 } else { r * 0.55 },
                       t, r * 0.55, col);
    }
}
// cakram pixel berundak (matahari/kepala siluet splash)
fn pixel_disc(cx: f32, cy: f32, r: f32, col: Color) {
    let rows = 7;
    for i in 0..rows {
        let f = (i as f32 + 0.5) / rows as f32 * 2.0 - 1.0;
        let hw = r * (1.0 - f * f).max(0.0).sqrt();
        let hw = (hw / (r * 0.22)).round() * r * 0.22;
        draw_rectangle(cx - hw, cy - r + i as f32 * 2.0 * r / rows as f32,
                       hw * 2.0, 2.0 * r / rows as f32 + 1.0, col);
    }
}
// ikon HUD smooth vector-like (rounded/capsule, pass native): 0 katana 1 tombak 2 busur 3 tongkat
// 4 parry 5 skill 6 dash 7 bantu 8 gali 9 karakter 10 tas 11 gigi
// 12 lompat 13 tameng 14 anti-sihir 15 Terjang 16 Rage 17 Api
// panah 18 heal (salib hijau) 19 ganti elemen (5 titik siklus)
// 20 lock-on (reticle emas) 21 tusuk pedang 22 anti/2T
pub(crate) fn pixel_icon(kind: usize, cx: f32, cy: f32, s: f32,
                         col: Color) {
    let r = |dx: f32, dy: f32, w: f32, h: f32, c: Color| {
        draw_rounded_rectangle(cx + dx * s, cy + dy * s, w * s, h * s,
            (w.min(h) * 0.42 * s).max(0.8), c);
    };
    let gold = Color::new(0.95, 0.78, 0.38, 1.0);
    match kind {
        0 => { // ikon Knight's Greatsword lebar + crossguard emas + fuller
               for i in 0..7 { r(-8.5 + i as f32 * 2.5,
                                 6.5 - i as f32 * 2.5, 4.6, 4.6, col); }
               r(-10.0, 3.0, 8.5, 2.8, gold);
               r(-11.5, 9.5, 4.0, 4.0, Color::new(0.68, 0.24, 0.26, 1.0));
               r(-13.5, 11.5, 3.5, 3.5, gold); }
        1 => { for i in 0..7 { r(-10.0 + i as f32 * 2.6,
                                 9.0 - i as f32 * 2.6, 3.0, 3.0,
                                 Color::new(0.72, 0.52, 0.32, 1.0)); }
               r(7.0, -13.0, 6.0, 6.0, col); r(3.0, -4.0, 5.0, 5.0,
                 Color::new(0.88, 0.28, 0.30, 1.0)); }
        2 => { for i in 0..7 { let a = -1.2 + i as f32 * 0.4;
                   r(-6.0 + a.cos() * 9.0, a.sin() * 12.0 - 1.5,
                     3.4, 3.4, Color::new(0.72, 0.52, 0.32, 1.0)); }
               r(-11.0, -1.5, 22.0, 3.0, col);
               r(9.0, -3.5, 5.0, 7.0, WHITE); }
        3 => { for i in 0..6 { r(-8.0 + i as f32 * 2.2,
                                 10.0 - i as f32 * 3.0, 3.2, 3.2,
                                 Color::new(0.72, 0.52, 0.32, 1.0)); }
               r(3.0, -13.0, 9.0, 9.0, col); r(5.0, -11.0, 3.0, 3.0, WHITE); }
        4 => { r(-3.0, -12.0, 6.0, 18.0, col);
               r(-8.0, -7.0, 16.0, 5.0, col);
               r(-2.0, 9.0, 4.0, 4.0, gold); } // tanda seru parry
        5 => { r(-2.0, -13.0, 4.0, 26.0, col);
               r(-13.0, -2.0, 26.0, 4.0, col);
               r(-8.0, -8.0, 16.0, 16.0,
                 Color::new(col.r, col.g, col.b, 0.35)); } // bintang skill
        6 => { for i in 0..3 { r(-13.0, -8.0 + i as f32 * 7.0,
                                 15.0 + i as f32 * 4.0, 3.4, col); }
               r(8.0, -4.0, 6.0, 8.0, gold); } // garis dash
        7 => { r(-11.0, -6.0, 8.0, 12.0, col);
               r(3.0, -6.0, 8.0, 12.0, gold);
               r(-9.0, -12.0, 5.0, 5.0, WHITE);
               r(5.0, -12.0, 5.0, 5.0, WHITE); } // dua kawan
        8 => { for i in 0..6 { r(-10.0 + i as f32 * 3.0,
                                 8.0 - i as f32 * 3.0, 3.4, 3.4,
                                 Color::new(0.72, 0.52, 0.32, 1.0)); }
               r(4.0, -13.0, 11.0, 5.0, col); } // cangkul gali
        9 => { r(-6.0, -12.0, 12.0, 11.0, col);
               r(-8.0, 1.0, 16.0, 11.0, gold); } // karakter
        10 => { r(-11.0, -4.0, 22.0, 16.0,
                    Color::new(0.55, 0.36, 0.20, 1.0));
                r(-11.0, -4.0, 22.0, 5.0,
                    Color::new(0.72, 0.50, 0.30, 1.0));
                r(-6.0, -11.0, 12.0, 4.0, gold);
                r(-3.0, -1.0, 6.0, 6.0, gold); } // tas
        12 => { for i in 0..4 { r(-10.0 + i as f32 * 3.0,
                                 2.0 - i as f32 * 3.0, 3.6, 3.6, col);
                                r(6.0 - i as f32 * 3.0,
                                 2.0 - i as f32 * 3.0, 3.6, 3.6, col); }
                r(-11.0, 10.0, 22.0, 3.0, gold); } // lompat: chevron naik
        13 => { // Benteng Baja: bilah tegak dua tangan + busur baja
                r(-2.5, -14.0, 5.0, 19.0, WHITE);
                r(-8.0, 4.0, 16.0, 3.6, gold);
                r(-2.0, 7.6, 4.0, 6.0, col);
                r(-11.0, -10.0, 3.4, 16.0, col);
                r(7.6, -10.0, 3.4, 16.0, col); }
        14 => { // anti-sihir: orb ungu dicoret garis putih
                r(-8.0, -10.0, 16.0, 16.0,
                  Color::new(0.62, 0.40, 0.98, 1.0));
                r(-5.0, -7.0, 5.0, 5.0, WHITE);
                for i in 0..6 { r(-11.0 + i as f32 * 3.6,
                                  8.0 - i as f32 * 3.6, 4.2, 4.2,
                                  WHITE); } }
        15 => { // terjang: tombak + garis kecepatan
                for i in 0..3 { r(-14.0, -8.0 + i as f32 * 7.0,
                                  12.0, 3.0, col); }
                r(-4.0, -2.0, 13.0, 4.0,
                  Color::new(0.72, 0.52, 0.32, 1.0));
                r(8.0, -5.0, 7.0, 10.0, WHITE);
                r(3.0, 4.0, 5.0, 5.0,
                  Color::new(0.88, 0.28, 0.30, 1.0)); }
        16 => { // rage: lidah api merah-oranye-kuning
                r(-8.0, 2.0, 16.0, 10.0,
                  Color::new(0.85, 0.22, 0.16, 1.0));
                r(-6.0, -6.0, 12.0, 10.0,
                  Color::new(0.96, 0.45, 0.18, 1.0));
                r(-3.0, -13.0, 7.0, 9.0,
                  Color::new(1.0, 0.72, 0.28, 1.0));
                r(-2.0, 0.0, 5.0, 9.0,
                  Color::new(1.0, 0.92, 0.55, 1.0)); }
        17 => { // panah api: poros oranye + lidah api + ujung
                r(-13.0, -2.0, 22.0, 4.0,
                  Color::new(0.96, 0.45, 0.18, 1.0));
                r(9.0, -4.0, 7.0, 8.0, WHITE);
                r(-8.0, -10.0, 6.0, 8.0,
                  Color::new(1.0, 0.72, 0.28, 1.0));
                r(0.0, -9.0, 5.0, 7.0,
                  Color::new(1.0, 0.92, 0.55, 1.0));
                r(-14.0, -7.0, 5.0, 5.0,
                  Color::new(0.88, 0.28, 0.30, 1.0));
                r(-14.0, 3.0, 5.0, 5.0,
                  Color::new(0.88, 0.28, 0.30, 1.0)); }
        18 => { // heal: salib hijau di lingkaran emas
                r(-3.0, -12.0, 6.0, 24.0,
                  Color::new(0.35, 0.95, 0.50, 1.0));
                r(-12.0, -3.0, 24.0, 6.0,
                  Color::new(0.35, 0.95, 0.50, 1.0));
                r(-3.0, -3.0, 6.0, 6.0, WHITE); }
        19 => { // ganti elemen: 5 titik warna siklus + panah
                for k in 0..5 { let a = k as f32
                        * std::f32::consts::TAU / 5.0 - 1.57;
                    let c = element_col(k as u8);
                    r(a.cos() * 10.0 - 3.5, a.sin() * 10.0 - 3.5,
                      7.0, 7.0, Color::new(c.0, c.1, c.2, 1.0)); }
                r(-2.5, -2.5, 5.0, 5.0, WHITE); }
        20 => { // lock-on: reticle sudut + titik tengah emas
                for (dx, dy) in [(-13.0, -13.0), (6.0, -13.0),
                                 (-13.0, 6.0), (6.0, 6.0)] {
                    r(dx, dy, 7.0, 3.4, gold);
                    r(if dx < 0.0 { dx } else { dx + 3.6 },
                      dy, 3.4, 7.0, gold);
                }
                r(-3.0, -3.0, 6.0, 6.0, col); }
        21 => { // tusuk: bilah horizontal lurus + garis koridor
                r(-14.0, -8.0, 10.0, 3.0, col);
                r(-14.0, 5.0, 10.0, 3.0, col);
                r(-12.0, -2.0, 17.0, 4.0, WHITE);
                r(5.0, -5.0, 6.0, 10.0, WHITE);
                r(11.0, -2.5, 5.0, 5.0, gold);
                r(-15.0, -5.0, 4.0, 10.0, gold); }
        22 => { // anti/2T: dua tangan menggenggam + orb dicoret
                r(-3.0, -13.0, 6.0, 20.0,
                  Color::new(0.72, 0.52, 0.32, 1.0));
                r(-8.0, -6.0, 16.0, 6.0, col);
                r(-8.0, 1.0, 16.0, 6.0, gold);
                r(6.0, -13.0, 8.0, 8.0,
                  Color::new(0.62, 0.40, 0.98, 1.0));
                for i in 0..3 { r(5.0 + i as f32 * 3.4,
                                  -4.0 - i as f32 * 3.4, 3.6, 3.6,
                                  WHITE); } }
        _ => { for k in 0..8 { let a = k as f32
                    * std::f32::consts::FRAC_PI_4;
                    r(a.cos() * 10.0 - 3.0, a.sin() * 10.0 - 3.0,
                      6.0, 6.0, col); }
               r(-7.0, -7.0, 14.0, 14.0, col);
               r(-3.0, -3.0, 6.0, 6.0,
                 Color::new(0.06, 0.10, 0.34, 1.0)); } // roda gigi
    }
}
// rumah desa ala kota FF: plester + balok kayu, atap genting, cerobong berasap,
// jendela menyala, pintu, fondasi batu. gx,gy = sudut kiri-bawah (layar), s skala.
pub(crate) fn draw_house(gx: f32, gy: f32, s: f32, variant: usize, time: f32) {
    let wall = Color::new(0.94, 0.88, 0.74, 1.0);
    let wall_sh = Color::new(0.84, 0.76, 0.60, 1.0);
    let beam = Color::new(0.38, 0.24, 0.13, 1.0);
    let (roof, roof_d) = match variant % 3 {
        0 => (Color::new(0.72, 0.28, 0.20, 1.0), Color::new(0.55, 0.20, 0.15, 1.0)),
        1 => (Color::new(0.30, 0.42, 0.62, 1.0), Color::new(0.22, 0.32, 0.50, 1.0)),
        _ => (Color::new(0.20, 0.55, 0.50, 1.0), Color::new(0.15, 0.42, 0.38, 1.0)),
    };
    shadow(gx + 48.0 * s, gy + 3.0 * s, 58.0, s, 0.25);
    // fondasi batu
    draw_rectangle(gx - 2.0 * s, gy - 10.0 * s, 100.0 * s, 10.0 * s, Color::new(0.55, 0.55, 0.58, 1.0));
    for i in 0..6 {
        draw_rectangle_lines(gx + (i as f32 * 16.0 + 2.0) * s, gy - 9.0 * s, 14.0 * s, 8.0 * s,
            1.5 * s, Color::new(0.40, 0.40, 0.44, 1.0));
    }
    // dinding + sisi bayangan
    draw_rectangle(gx, gy - 66.0 * s, 96.0 * s, 58.0 * s, wall);
    draw_rectangle(gx + 84.0 * s, gy - 66.0 * s, 12.0 * s, 58.0 * s, wall_sh);
    // balok kayu (timber frame)
    for bx in [0.0, 30.0, 62.0, 92.0] {
        draw_rectangle(gx + bx * s, gy - 66.0 * s, 4.0 * s, 58.0 * s, beam);
    }
    draw_rectangle(gx, gy - 66.0 * s, 96.0 * s, 5.0 * s, beam);
    draw_rectangle(gx, gy - 38.0 * s, 96.0 * s, 4.0 * s, beam);
    // atap genting berlapis
    draw_triangle(vec2(gx - 10.0 * s, gy - 64.0 * s), vec2(gx + 106.0 * s, gy - 64.0 * s),
        vec2(gx + 48.0 * s, gy - 112.0 * s), roof);
    for row in 0..4 {
        let f = row as f32 / 4.0;
        let y = gy - (70.0 + f * 36.0) * s;
        let half = 56.0 - f * 44.0;
        draw_line(gx + (48.0 - half) * s, y, gx + (48.0 + half) * s, y, 3.0 * s, roof_d);
    }
    draw_line(gx + 48.0 * s, gy - 112.0 * s, gx - 10.0 * s, gy - 64.0 * s, 4.0 * s, roof_d);
    draw_line(gx + 48.0 * s, gy - 112.0 * s, gx + 106.0 * s, gy - 64.0 * s, 4.0 * s, roof_d);
    draw_rectangle(gx + 42.0 * s, gy - 116.0 * s, 12.0 * s, 6.0 * s, roof_d); // bubungan
    // cerobong + asap melayang
    draw_rectangle(gx + 72.0 * s, gy - 104.0 * s, 10.0 * s, 22.0 * s, Color::new(0.60, 0.42, 0.36, 1.0));
    draw_rectangle(gx + 70.0 * s, gy - 108.0 * s, 14.0 * s, 5.0 * s, Color::new(0.48, 0.33, 0.28, 1.0));
    for i in 0..4 {
        let ph = (time * 0.35 + i as f32 * 0.25 + variant as f32 * 0.13) % 1.0;
        draw_circle(gx + (77.0 + ph * 14.0) * s, gy - (112.0 + ph * 34.0) * s,
            (4.0 + ph * 7.0) * s, Color::new(1.0, 1.0, 1.0, 0.45 * (1.0 - ph)));
    }
    // jendela menyala + kusen silang + kotak bunga
    for wx in [8.0, 68.0] {
        draw_circle(gx + (wx + 9.0) * s, gy - 50.0 * s, 17.0 * s, Color::new(1.0, 0.85, 0.4, 0.18));
        draw_rectangle(gx + wx * s, gy - 60.0 * s, 18.0 * s, 20.0 * s, Color::new(1.0, 0.82, 0.38, 1.0));
        draw_rectangle_lines(gx + wx * s, gy - 60.0 * s, 18.0 * s, 20.0 * s, 3.0 * s, beam);
        draw_line(gx + (wx + 9.0) * s, gy - 60.0 * s, gx + (wx + 9.0) * s, gy - 40.0 * s, 2.5 * s, beam);
        draw_line(gx + wx * s, gy - 50.0 * s, gx + (wx + 18.0) * s, gy - 50.0 * s, 2.5 * s, beam);
        draw_rectangle(gx + (wx - 2.0) * s, gy - 40.0 * s, 22.0 * s, 5.0 * s, beam);
        for fi in 0..3 {
            draw_circle(gx + (wx + 3.0 + fi as f32 * 6.0) * s, gy - 42.0 * s, 2.6 * s,
                [Color::new(0.9, 0.35, 0.45, 1.0), Color::new(0.95, 0.75, 0.3, 1.0),
                 Color::new(0.85, 0.5, 0.9, 1.0)][fi]);
        }
    }
    // pintu melengkung + gagang + keset
    draw_rectangle(gx + 39.0 * s, gy - 42.0 * s, 18.0 * s, 34.0 * s, Color::new(0.45, 0.28, 0.14, 1.0));
    draw_circle(gx + 48.0 * s, gy - 42.0 * s, 9.0 * s, Color::new(0.45, 0.28, 0.14, 1.0));
    draw_rectangle_lines(gx + 39.0 * s, gy - 42.0 * s, 18.0 * s, 34.0 * s, 2.5 * s, beam);
    draw_line(gx + 48.0 * s, gy - 50.0 * s, gx + 48.0 * s, gy - 8.0 * s, 2.0 * s, beam);
    draw_circle(gx + 53.0 * s, gy - 25.0 * s, 2.2 * s, Color::new(0.85, 0.68, 0.3, 1.0));
    draw_rectangle(gx + 36.0 * s, gy - 8.0 * s, 24.0 * s, 4.0 * s, Color::new(0.65, 0.3, 0.25, 1.0));
}
// Bangunan PCG Fase 2 (siap mesh 3D): tinggi dinding/atap dari
// data Building (meter), varian gaya deterministik, dinding +
// fondasi + pintu + jendela bertekstur atlas (sel yang sama akan
// dipakai mesh Fase 3), atap warna sel atlas + garis struktur.
// Cahaya kiri-atas: tepi kiri terang, sisi kanan bayangan.
// gx,gy = kiri-bawah layar (tepi selatan footprint), s skala.
// face: -1..1 arah pandang ke pemain (0 = santai), talk: 0..1 bicara.
pub(crate) fn draw_tree(gx: f32, gy: f32, s: f32, biome_i: usize, seed: u32, time: f32) {
    shadow(gx + 16.0 * s, gy + 2.0 * s, 20.0, s, 0.22);
    let sway = (time * 1.4 + seed as f32 * 0.7).sin() * 1.5 * s;
    // kelapa tropis dataran rendah (Gorontalo): 1 dari 3 pohon biome 0/2
    if matches!(biome_i, 0 | 2) && seed % 3 == 0 {
        let lean = if seed % 2 == 0 { 6.0 } else { -6.0 };
        for i in 0..5 {
            let f = i as f32 / 5.0;
            draw_rectangle(gx + (14.0 + lean * f * f) * s, gy - (12.0 + i as f32 * 11.0) * s,
                5.0 * s, 12.0 * s, Color::new(0.55, 0.42, 0.30, 1.0));
        }
        let (txp, typ) = (gx + (16.5 + lean) * s + sway, gy - 66.0 * s);
        for i in 0..7 {
            let a = i as f32 / 7.0 * std::f32::consts::TAU;
            let (ex, ey) = (txp + a.cos() * 26.0 * s, typ + a.sin().abs() * 12.0 * s - 6.0 * s);
            draw_line(txp, typ, ex, ey, 3.2 * s, Color::new(0.18, 0.58, 0.26, 1.0));
            draw_line(txp, typ, (txp + ex) / 2.0, (typ + ey) / 2.0 - 5.0 * s, 3.2 * s,
                Color::new(0.28, 0.70, 0.32, 1.0));
        }
        draw_circle(txp - 4.0 * s, typ + 4.0 * s, 3.6 * s, Color::new(0.45, 0.32, 0.16, 1.0));
        draw_circle(txp + 4.0 * s, typ + 4.0 * s, 3.6 * s, Color::new(0.52, 0.38, 0.20, 1.0));
        return;
    }
    match biome_i {
        2 => { // kaktus berbunga
            let g = Color::new(0.22, 0.55, 0.30, 1.0);
            let gd = Color::new(0.16, 0.42, 0.23, 1.0);
            draw_rectangle(gx + 12.0 * s, gy - 46.0 * s, 9.0 * s, 46.0 * s, g);
            draw_circle(gx + 16.5 * s, gy - 46.0 * s, 4.5 * s, g);
            draw_rectangle(gx + 2.0 * s, gy - 34.0 * s, 7.0 * s, 16.0 * s, gd);
            draw_rectangle(gx + 2.0 * s, gy - 22.0 * s, 11.0 * s, 6.0 * s, gd);
            draw_rectangle(gx + 24.0 * s, gy - 40.0 * s, 7.0 * s, 14.0 * s, g);
            draw_rectangle(gx + 20.0 * s, gy - 30.0 * s, 11.0 * s, 6.0 * s, g);
            draw_line(gx + 16.5 * s, gy - 44.0 * s, gx + 16.5 * s, gy - 4.0 * s, 2.0 * s, gd);
            draw_circle(gx + 16.5 * s, gy - 51.0 * s, 3.4 * s, Color::new(0.92, 0.45, 0.55, 1.0));
            draw_circle(gx + 16.5 * s, gy - 51.0 * s, 1.5 * s, Color::new(0.98, 0.85, 0.4, 1.0));
        }
        3 => { // pinus bersalju berlapis
            draw_rectangle(gx + 13.0 * s, gy - 16.0 * s, 6.0 * s, 16.0 * s, Color::new(0.4, 0.27, 0.15, 1.0));
            for i in 0..3 {
                let f = i as f32;
                let w = 30.0 - f * 7.0;
                let yb = gy - (12.0 + f * 17.0) * s;
                draw_triangle(vec2(gx + (16.0 - w / 2.0) * s, yb), vec2(gx + (16.0 + w / 2.0) * s, yb),
                    vec2(gx + 16.0 * s + sway * f * 0.4, yb - 24.0 * s), Color::new(0.16, 0.42, 0.34, 1.0));
                draw_triangle(vec2(gx + (16.0 - w / 4.0) * s, yb - 12.0 * s),
                    vec2(gx + (16.0 + w / 4.0) * s, yb - 12.0 * s),
                    vec2(gx + 16.0 * s + sway * f * 0.4, yb - 24.0 * s), WHITE);
            }
        }
        4 => { // pinus gunung miring + lentera batu kuil
            draw_line(gx + 10.0 * s, gy, gx + 18.0 * s, gy - 34.0 * s, 6.0 * s,
                Color::new(0.36, 0.24, 0.16, 1.0));
            for (ox2, oy2, rr) in [(8.0f32, -40.0f32, 15.0f32), (24.0, -48.0, 17.0), (14.0, -60.0, 13.0)] {
                draw_circle(gx + ox2 * s + sway, gy + oy2 * s, rr * s, Color::new(0.14, 0.42, 0.30, 1.0));
                draw_circle(gx + (ox2 - 4.0) * s + sway, gy + (oy2 - 5.0) * s, rr * 0.55 * s,
                    Color::new(0.24, 0.58, 0.38, 1.0));
            }
            let stone = Color::new(0.58, 0.58, 0.64, 1.0);
            draw_rectangle(gx + 24.0 * s, gy - 8.0 * s, 8.0 * s, 8.0 * s, stone);
            draw_rectangle(gx + 26.5 * s, gy - 20.0 * s, 3.0 * s, 12.0 * s, stone);
            let flick = 0.8 + (time * 6.0 + seed as f32).sin() * 0.2;
            draw_circle(gx + 28.0 * s, gy - 25.0 * s, 9.0 * s, Color::new(1.0, 0.82, 0.42, 0.22 * flick));
            draw_rectangle(gx + 23.0 * s, gy - 30.0 * s, 10.0 * s, 9.0 * s,
                Color::new(0.91, 0.71, 0.30, 1.0));
            draw_triangle(vec2(gx + 20.0 * s, gy - 30.0 * s), vec2(gx + 36.0 * s, gy - 30.0 * s),
                vec2(gx + 28.0 * s, gy - 38.0 * s), stone);
        }
        _ => { // pohon rimbun: batang bercabang + tajuk berlapis + buah/bunga
            let dark = biome_i == 1;
            draw_rectangle(gx + 13.0 * s, gy - 30.0 * s, 7.0 * s, 30.0 * s, Color::new(0.42, 0.28, 0.15, 1.0));
            draw_line(gx + 16.0 * s, gy - 26.0 * s, gx + 6.0 * s, gy - 40.0 * s, 4.5 * s,
                Color::new(0.42, 0.28, 0.15, 1.0));
            draw_line(gx + 17.0 * s, gy - 28.0 * s, gx + 27.0 * s, gy - 42.0 * s, 4.5 * s,
                Color::new(0.42, 0.28, 0.15, 1.0));
            let (c1, c2, c3) = if dark {
                (Color::new(0.10, 0.38, 0.18, 1.0), Color::new(0.14, 0.48, 0.22, 1.0),
                 Color::new(0.22, 0.60, 0.28, 1.0))
            } else {
                (Color::new(0.16, 0.52, 0.22, 1.0), Color::new(0.24, 0.66, 0.28, 1.0),
                 Color::new(0.38, 0.80, 0.36, 1.0))
            };
            draw_circle(gx + 16.0 * s + sway, gy - 52.0 * s, 24.0 * s, c1);
            draw_circle(gx + 4.0 * s + sway, gy - 42.0 * s, 15.0 * s, c2);
            draw_circle(gx + 28.0 * s + sway, gy - 44.0 * s, 16.0 * s, c2);
            draw_circle(gx + 12.0 * s + sway, gy - 60.0 * s, 14.0 * s, c3);
            for i in 0..5 {
                let h = hash2(seed as i32, i);
                draw_circle(gx + (4.0 + (h % 24) as f32) * s + sway,
                    gy - (40.0 + (h / 24 % 22) as f32) * s, 2.4 * s,
                    if dark { Color::new(0.85, 0.75, 0.35, 1.0) } else { Color::new(0.9, 0.4, 0.45, 1.0) });
            }
        }
    }
}


// ---------- kurva animasi (gaya Dead Cells: ancang -> tebas -> settle) ----------
// Semua easing, tidak ada interpolasi linear di badan: ancang ease-out
// mundur, tebas ease-out cepat dengan overshoot, pulih ease-in-out.
pub(crate) fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}
pub(crate) fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
// Kurva ayunan serangan: amount -0.22 (ancang mundur) -> 1.12 (tebas
// overshoot) -> 1.0 (settle); envelope blend pose serangan ke idle
// supaya akhir ayunan tidak snap. Momen kena gameplay tetap di trigger;
// smear visual menyeberangi zona target di paruh pertama ayunan.
pub(crate) fn swing_curve(p: f32) -> (f32, f32) {
    let p = p.clamp(0.0, 1.0);
    let amount = if p < 0.18 {
        -0.22 * ease_out(p / 0.18)
    } else if p < 0.42 {
        -0.22 + 1.34 * ease_out((p - 0.18) / 0.24)
    } else {
        1.12 - 0.12 * ease_in_out((p - 0.42) / 0.58)
    };
    let env = ease_out(p / 0.18) * (1.0 - ease_in_out((p - 0.62) / 0.38));
    (amount, env)
}
// Pegas secondary motion (rambut/kain/ikat kepala tertinggal gerak):
// target dari kecepatan horizontal, impuls dari serangan.
// Envelope pose hurt dari sisa timer: penuh sesaat kena (snap-in),
// meluruh ease-out kembali ke idle tanpa snap. Timer lebih panjang dari
// 0,38 (mati/respawn) menahan pose merendah dulu lalu bangkit.
pub(crate) fn hurt_curve(t: f32) -> f32 {
    (t / 0.38).clamp(0.0, 1.0).powf(0.55)
}
// Blend amplitudo animasi jalan: start/stop/belok tidak snap pose.
pub(crate) fn anim_blend(cur: f32, target: f32, dt: f32) -> f32 {
    cur + (target - cur) * (1.0 - (-dt * 11.0).exp())
}

// Karakter chibi tampak atas ala FF: kind 0 = samurai Muse, 1 = miko Hana.
// Animasi prosedural gaya Dead Cells: siklus jalan dua segmen (paha+betis,
// lengan berlawanan + siku), torso twist + hip shift + kepala lag,
// secondary motion (rambut, hakama, hachimaki/pita ikut pegas sway),
// serangan ancang->tebas overshoot->settle dengan smear, skill berpose
// khas per senjata. dir: arah hadap; walk: fase langkah; speed_f: blend
// amplitudo jalan 0..1; atk/skill: -1 diam, 0..1 progres; face_x: cermin
// hadap terhaluskan (belok lewat squash kertas); sway: pegas kain/rambut.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_hero(atlas: &SpriteAtlas, kind: usize, cx: f32, feet_y: f32, s: f32, dir: Vec2, walk: f32,
             speed_f: f32, atk: f32, weapon: usize, time: f32,
             lean: f32, squash: f32, guard: bool, shield: bool,
             face_x: f32, skill: f32, dash: f32, sway: f32, hurt: Vec2, reel: f32) {
    // proporsi meter: hero 54,5 unit = 1,7 m, pintu 64 unit = 2 m,
    // katana 25,5 unit = 0,8 m; cahaya konsisten dari kiri-atas
    let ink = Color::new(0.07, 0.06, 0.11, 1.0);
    let skin = Color::new(0.98, 0.80, 0.63, 1.0);
    let skin_d = Color::new(0.90, 0.66, 0.50, 1.0);
    let top = if kind == 0 { Color::new(0.14, 0.23, 0.54, 1.0) } else { Color::new(0.98, 0.96, 0.92, 1.0) };
    let top_l = if kind == 0 { Color::new(0.27, 0.40, 0.75, 1.0) } else { Color::new(1.0, 0.99, 0.96, 1.0) };
    let red = Color::new(0.80, 0.16, 0.20, 1.0);
    let red_d = Color::new(0.58, 0.09, 0.14, 1.0);
    let red_l = Color::new(0.95, 0.34, 0.34, 1.0);
    let white = Color::new(0.96, 0.95, 0.92, 1.0);
    let steel = Color::new(0.90, 0.93, 0.98, 1.0);
    let wood = Color::new(0.45, 0.30, 0.16, 1.0);
    let gold = Color::new(0.91, 0.71, 0.30, 1.0);
    let back = dir.y < -0.4;
    let flip = face_x.clamp(-1.0, 1.0);
    let sp = speed_f.clamp(0.0, 1.0);
    let dashing = dash >= 0.0;
    let denv = if dashing { (dash.clamp(0.0, 1.0) * std::f32::consts::PI).sin() } else { 0.0 };
    let attacking = atk >= 0.0 && skill < 0.0 && !dashing;
    let skilling = skill >= 0.0 && !dashing;
    let (amt, env) = if attacking { swing_curve(atk) } else { (0.0, 0.0) };
    let q = skill.clamp(0.0, 1.0);
    let senv = if skilling {
        ease_out(q / 0.15) * (1.0 - ease_in_out((q - 0.65) / 0.35))
    } else { 0.0 };
    let antic = (-amt / 0.22).clamp(0.0, 1.0) * env; // ancang serangan biasa
    let combo_sign = 1.0; // fallback judul/splash: langkah 0
    // pose hurt: hurt.x recoil layar (menjauhi penyerang) x amplitudo,
    // hurt.y envelope x amplitudo; reel = envelope stagger guard break.
    // Murni visual: tidak mengunci input, dilemahkan saat serangan/skill.
    let he = hurt.y.clamp(0.0, 1.4) * (1.0 - env.max(senv) * 0.75);
    let hside = hurt.x;
    let hloc = hside * flip.signum(); // recoil dalam ruang lokal (tercermin)

    // ---- pose badan: bob, crouch ancang, rise, twist, hip, kepala lag ----
    let walk_bob = if sp > 0.03 { -(walk * 2.0).sin().abs() * 2.1 * sp }
        else { (time * 2.4).sin() * 0.9 }; // idle: napas naik-turun
    let mut bob = walk_bob * (1.0 - env * 0.75) * (1.0 - senv * 0.8);
    bob -= antic * 2.4; // merendah saat ancang
    bob += (amt.clamp(0.0, 1.12) - 0.4).max(0.0) * env * 1.6; // badan terangkat tebasan
    if guard { bob -= 1.0 + (time * 2.4).sin() * 0.4; } // brace + napas guard
    let mut flare = sp * 0.8; // hakama melebar saat berlari
    if dashing { // pose dodge berkomitmen: merendah, condong, kain mengembang
        bob -= denv * 2.3;
        flare += denv * 3.2;
    }
    let mut lean2 = lean;
    let mut twist = walk.sin() * 1.7 * sp; // bahu berputar mengikuti langkah
    if attacking {
        twist += combo_sign * (amt * 3.4 - antic * 1.6) * env;
        if weapon == 2 { twist -= 2.2 * env; } // badan memutar saat membidik
        if weapon == 3 { twist += amt * 1.6 * env; }
    }
    if guard { twist += 1.6; }
    if dashing { twist += dir.x * 1.4 * denv; lean2 += dir.x * 7.5 * denv; }
    bob -= he * 3.2 + reel * 4.5; // badan merendah kena pukul / terhuyung
    lean2 += hside * he * 7.0 + reel * (time * 9.0).sin() * 3.0; // recoil / goyah
    twist -= hloc * he * 2.6;
    match (skilling, weapon) {
        (true, 0) => { // cast Benteng Baja/Anti-Sihir: angkat bilah, brace
            twist += 1.8 * senv;
            flare += (q * std::f32::consts::PI).sin() * 2.2;
            bob -= ease_out(q / 0.2) * (1.0 - q) * 1.8;
        }
        (true, 1) => { // terjangan tombak: badan condong jauh ke depan
            let lunge = ease_out((q - 0.18) / 0.3) * (1.0 - ease_in_out((q - 0.7) / 0.3));
            lean2 += 11.0 * lunge * flip.signum();
            bob -= ease_out(q / 0.18) * 2.6 * senv - lunge * 1.2;
            twist += 2.6 * lunge;
            flare += lunge * 1.5;
        }
        (true, 2) => { // power shot: crouch bidik dalam, recoil saat lepas
            let draw = ease_out(q / 0.42);
            let recoil = ease_out((q - 0.45) / 0.15) * (1.0 - ease_in_out((q - 0.6) / 0.4));
            bob -= draw * (1.0 - recoil) * 2.8 * senv;
            twist += (-3.0 * draw + 2.4 * recoil) * senv;
            lean2 += (-4.0 * draw + 5.0 * recoil) * senv * flip.signum();
        }
        (true, _) => { // ledakan sihir: kumpul merendah -> mekar terangkat
            let gather = ease_out(q / 0.45) * (1.0 - ease_in_out((q - 0.45) / 0.2));
            let burst = ease_out((q - 0.45) / 0.18) * (1.0 - ease_in_out((q - 0.7) / 0.3));
            bob += -gather * 2.4 + burst * 4.2;
            flare += burst * 4.0 + gather * 1.0;
            twist += burst * 1.2;
        }
        _ => {}
    }
    flare += he * 1.6 + reel * 1.2;
    let hip_shift = -twist * 0.45 + walk.cos() * 1.1 * sp;
    let head_x = twist * 0.38 + sway * 0.22 + hloc * he * 3.6
        + reel * (time * 10.0).sin() * 2.2; // kepala tersentak / goyah pusing
    let head_bob = (walk * 2.0 + 0.7).sin() * 0.85 * sp * (1.0 - env)
        + antic * -0.8 + (amt.clamp(0.0, 1.0)) * env * 0.7
        - he * 1.8 - reel * 1.6;
    let sway_x = walk.sin() * 1.7 * sp * (1.0 - env * 0.6);
    let widen = 1.0 - squash * 0.55;
    let x = |lx: f32| cx + (flip * lx * widen + sway_x) * s;
    let y = |ly: f32| feet_y - ly * (1.0 + squash) * s;
    let px = |lx: f32, ly: f32| x(lx) + lean2 * (ly / 44.0) * s;
    let r = |lcx: f32, ly: f32, w: f32, h: f32, c: Color| {
        draw_rectangle(px(lcx, ly + h / 2.0) - w * widen * s / 2.0, y(ly + h),
            w * widen * s, h * (1.0 + squash) * s, c);
    };
    let ln = |x1: f32, y1: f32, x2: f32, y2: f32, t: f32, c: Color| {
        draw_line(px(x1, y1), y(y1), px(x2, y2), y(y2), t * s, c);
    };
    let circ = |lcx: f32, ly: f32, rad: f32, c: Color| {
        draw_circle(px(lcx, ly), y(ly), rad * s, c);
    };
    let tri = |a: (f32, f32), b: (f32, f32), c: (f32, f32), col: Color| {
        draw_triangle(vec2(px(a.0, a.1), y(a.1)), vec2(px(b.0, b.1), y(b.1)),
            vec2(px(c.0, c.1), y(c.1)), col);
    };
    let quad = |a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32), col: Color| {
        tri(a, b, c, col);
        tri(a, c, d, col);
    };
    let oln = |x1: f32, y1: f32, x2: f32, y2: f32, t: f32, c: Color| {
        ln(x1, y1, x2, y2, t + 2.1, ink);
        ln(x1, y1, x2, y2, t, c);
    };
    // smear ayunan: kipas tembus pandang antara sudut bilah lama -> baru
    let smear = |pcx: f32, pcy: f32, rad: f32, a1: f32, a2: f32, col: Color| {
        for i in 0..6 {
            let t0 = i as f32 / 6.0;
            let t1 = (i + 1) as f32 / 6.0;
            let ang0 = a1 + (a2 - a1) * t0;
            let ang1 = a1 + (a2 - a1) * t1;
            tri((pcx, pcy),
                (pcx + ang0.cos() * rad, pcy - ang0.sin() * rad),
                (pcx + ang1.cos() * rad, pcy - ang1.sin() * rad), col);
        }
    };
    let swing = walk.sin() * sp;
    let swing2 = (walk + std::f32::consts::PI).sin() * sp;
    let idle_sway = if sp <= 0.1 { (time * 2.4).sin() * 0.8 } else { 0.0 };

    shadow(cx, feet_y + 2.0 * s, 16.5, s, 0.32);
    // badan pixel-data: frame pose dipilih dari state animasi yang sama
    // (idle/jalan/ancang/tebas/skill/guard/hurt/dash, depan/belakang);
    // transform bob/lean/squash/sway/recoil menjaga rasa pose system lama
    let pose = if dashing { POSE_DASH }
        else if skilling { POSE_SKILL }
        else if attacking { if atk < 0.35 { POSE_WINDUP } else { POSE_STRIKE } }
        else if guard { POSE_GUARD }
        else if he > 0.22 || reel > 0.18 { POSE_HURT }
        else if sp > 0.22 {
            if (walk / std::f32::consts::PI).floor() as i32 % 2 == 0 {
                POSE_WALK0
            } else { POSE_WALK1 }
        } else { POSE_IDLE };
    let spr_w = (40.0 + flare * 0.55) * s * (1.0 - squash * 0.35);
    let spr_h = 54.5 * s * (1.0 + squash);
    // judul/splash: idle depan grid dense 96x128 (Codixel);
    // pose lain tetap frame gameplay 48x64
    let (dcx, dfy) = (cx + (lean2 * 0.35 + sway_x + head_x * 0.35
                            + hside * he * 4.0) * s,
                      feet_y - (bob * 0.45 + head_bob * 0.3) * s);
    if pose == POSE_IDLE && !back {
        draw_title_sprite(atlas, kind, dcx, dfy, spr_w, spr_h,
                          flip < 0.0, lean2 * 0.004 + twist * 0.002);
    } else {
        draw_sprite(atlas, hero_frame(kind, back, pose),
            dcx, dfy, spr_w, spr_h, flip < 0.0, WHITE,
            lean2 * 0.004 + twist * 0.002);
    }
    if kind == 0 { // overlay zirah splash/homescreen: helm terbuka,
        // pauldrons, cuirass baja, tabard biru Karawo (wajah tetap)
        let st = Color::new(0.58, 0.64, 0.74, 1.0);
        let st_d = Color::new(0.34, 0.38, 0.48, 1.0);
        let st_l = Color::new(0.84, 0.88, 0.94, 1.0);
        let by = bob;
        // cuirass + tabard
        quad((-8.5, 24.0 + by), (8.5, 24.0 + by), (7.0, 38.0 + by),
             (-7.0, 38.0 + by), ink);
        quad((-7.5, 24.8 + by), (7.5, 24.8 + by), (6.2, 37.2 + by),
             (-6.2, 37.2 + by), st);
        quad((-2.6, 18.0 + by), (2.6, 18.0 + by), (2.6, 37.2 + by),
             (-2.6, 37.2 + by), top);
        ln(0.0, 18.0 + by, 0.0, 37.2 + by, 1.6, gold);
        ln(-6.5, 33.0 + by, 6.5, 33.0 + by, 1.4, st_l);
        // pauldrons berlapis
        for sgn in [-1.0f32, 1.0] {
            circ(sgn * 10.5, 36.5 + by, 5.2, ink);
            circ(sgn * 10.5, 36.8 + by, 4.4, st);
            circ(sgn * 11.5, 33.8 + by, 3.6, st_d);
            circ(sgn * 10.5, 39.5 + by, 1.3, gold);
        }
        // helm: kubah + visor brow + nasal + crest Paluwala emas
        quad((-7.0, 47.0 + by), (7.0, 47.0 + by), (5.5, 54.5 + by),
             (-5.5, 54.5 + by), ink);
        quad((-6.2, 47.6 + by), (6.2, 47.6 + by), (4.8, 53.8 + by),
             (-4.8, 53.8 + by), st);
        r(0.0, 47.8 + by, 13.0, 2.2, st_d);
        r(0.0, 44.5 + by, 2.0, 5.0, st);
        // wajah Muse splash: alis tegas + mata + mulut
        // (selaras TX_FACE voxel, di bawah visor helm)
        ln(-4.6, 46.4 + by, -1.6, 46.0 + by, 1.1, ink);
        ln(4.6, 46.4 + by, 1.6, 46.0 + by, 1.1, ink);
        circ(-3.1, 44.9 + by, 0.85, ink);
        circ(3.1, 44.9 + by, 0.85, ink);
        ln(-1.8, 41.6 + by, 1.8, 41.6 + by, 1.0,
           Color::new(0.55, 0.25, 0.22, 1.0));
        quad((-1.2, 53.5 + by), (1.2, 53.5 + by), (0.8, 57.5 + by),
             (-0.8, 57.5 + by), gold);
        // greaves
        for sgn in [-1.0f32, 1.0] {
            r(sgn * 4.5, 6.0, 5.0, 11.0, ink);
            r(sgn * 4.5, 6.0, 4.0, 10.0, st_d);
            ln(sgn * 4.5, 1.5, sgn * 4.5, 10.5, 1.2, st_l);
        }
    }
    if kind == 1 { // wajah + pita Hana splash/homescreen:
        // alis melengkung, mata violet besar, bibir kecil
        // (selaras TX_FACE_F voxel), ekor pita merah
        let by = bob;
        ln(-4.8, 46.8 + by, -1.8, 47.2 + by, 0.9, ink);
        ln(4.8, 46.8 + by, 1.8, 47.2 + by, 0.9, ink);
        circ(-3.2, 45.2 + by, 1.05, Color::new(0.42, 0.16, 0.48, 1.0));
        circ(3.2, 45.2 + by, 1.05, Color::new(0.42, 0.16, 0.48, 1.0));
        circ(-2.8, 45.6 + by, 0.35, white);
        circ(3.6, 45.6 + by, 0.35, white);
        ln(-1.2, 41.8 + by, 1.2, 41.8 + by, 0.9,
           Color::new(0.66, 0.29, 0.27, 1.0));
        for sgn in [-1.0f32, 1.0] { // ekor pita merah
            quad((sgn * 6.5, 50.0 + by), (sgn * 9.5, 48.5 + by),
                 (sgn * 10.5, 40.0 + by), (sgn * 7.5, 41.5 + by),
                 red);
            circ(sgn * 7.0, 50.5 + by, 1.6, red_l);
        }
    }
    // jangkar tangan/bahu untuk overlay senjata + tameng prosedural
    let sh_tilt = walk.sin() * 1.8 * sp * (1.0 - env);
    let sh_r = (7.0 + twist, 27.0 + bob - sh_tilt);
    let (lhx, lhy) = if kind == 0 && weapon == 0 {
        (8.0, 18.0 + bob) // tangan kiri di gagang greatsword
    } else {
        (-11.0 + idle_sway + swing * 4.2, 15.0 + bob + swing.abs() * 1.6)
    };
    // ---- tangan kanan + senjata (selalu terlihat) ----
    let p = atk.max(0.0);
    let idle_hand = (11.0 + swing2 * 3.6 - he * 3.5,
        17.0 + bob + swing2.abs() * 1.4 + idle_sway * 0.6 + he * 6.0 - reel * 7.0);
    let (mut hx, mut hy2) = if dashing {
        (idle_hand.0 * (1.0 - denv) + (-7.5 + sway * 0.25) * denv,
         idle_hand.1 * (1.0 - denv) + (18.5 + bob) * denv)
    } else { idle_hand };
    // blend tangan idle -> pose serangan/skill supaya tidak snap
    let blend_hand = |tx: f32, ty: f32, e: f32, hx: &mut f32, hy2: &mut f32| {
        *hx = idle_hand.0 + (tx - idle_hand.0) * e;
        *hy2 = idle_hand.1 + (ty - idle_hand.1) * e;
    };
    match weapon {
        0 => { // KNIGHT'S GREATSWORD (gaya Dark Souls 2D untuk splash/homescreen)
            let dark_iron = Color::new(0.24, 0.22, 0.30, 1.0);
            let oxblood = Color::new(0.58, 0.16, 0.20, 1.0);
            let gs_ang = if skilling {
                let ang = 0.8 + ease_in_out(q) * 1.9;
                let (pcx, pcy) = (2.0 + hip_shift, 23.0 + bob);
                hx = pcx + ang.cos() * 9.0;
                hy2 = pcy - ang.sin() * 9.0;
                smear(pcx, pcy, 35.0, ang + 2.3, ang + 0.25,
                    Color::new(0.55, 0.90, 1.0, 0.30 * senv));
                smear(pcx, pcy, 29.0, ang + 1.7, ang + 0.15,
                    Color::new(1.0, 1.0, 1.0, 0.35 * senv));
                ang
            } else {
                let (a0, a1) = (-2.1, 0.8);
                let t = ((amt + 0.22) / 1.34).clamp(0.0, 1.0);
                let idle_ang = 0.92 + swing * 0.08 + idle_sway * 0.04
                    + he * 0.65 + reel * 0.55;
                let ang = if guard { -0.85 }
                    else if attacking { a0 + (a1 - a0) * t }
                    else if dashing { idle_ang * (1.0 - denv) + 2.35 * denv }
                    else { idle_ang };
                if guard { hx = 10.0; hy2 = 21.0 + bob; }
                if attacking {
                    let orbit = 8.0;
                    blend_hand(8.0 + ang.cos() * orbit, 24.0 + bob - ang.sin() * orbit,
                        env, &mut hx, &mut hy2);
                    let (amt_old, _) = swing_curve((p - 0.14).max(0.0));
                    let t_old = ((amt_old + 0.22) / 1.34).clamp(0.0, 1.0);
                    let ang_old = a0 + (a1 - a0) * t_old;
                    if (ang - ang_old).abs() > 0.05 {
                        smear(8.0, 24.0 + bob, 32.0, ang_old, ang,
                            Color::new(0.55, 0.90, 1.0, 0.42 * env));
                        smear(8.0, 24.0 + bob, 26.0, ang_old, ang,
                            Color::new(1.0, 1.0, 1.0, 0.38 * env));
                    }
                }
                ang
            };
            let (dx, dy) = (gs_ang.cos(), -gs_ang.sin());
            // Gagang dua-tangan oxblood + Wheel Pommel kuningan tua
            oln(hx - dx * 8.5, hy2 - dy * 8.5, hx, hy2, 3.0, oxblood);
            circ(hx - dx * 9.0, hy2 - dy * 9.0, 2.3, ink);
            circ(hx - dx * 9.0, hy2 - dy * 9.0, 1.7, gold);
            // Crossguard Gothic lebar menyilang + finial emas
            let (gx0, gy0) = (hx + dx * 2.0 - dy * 7.2, hy2 + dy * 2.0 + dx * 7.2);
            let (gx1, gy1) = (hx + dx * 2.0 + dy * 7.2, hy2 + dy * 2.0 - dx * 7.2);
            oln(gx0, gy0, gx1, gy1, 2.6, dark_iron);
            circ(gx0, gy0, 1.4, gold);
            circ(gx1, gy1, 1.4, gold);
            // Bilah Greatsword lurus lebar bermata ganda + fuller gelap + ujung berlian
            quad((hx + dx * 3.0 - dy * 2.75, hy2 + dy * 3.0 + dx * 2.75),
                 (hx + dx * 3.0 + dy * 2.75, hy2 + dy * 3.0 - dx * 2.75),
                 (hx + dx * 30.0 + dy * 2.1, hy2 + dy * 30.0 - dx * 2.1),
                 (hx + dx * 30.0 - dy * 2.1, hy2 + dy * 30.0 + dx * 2.1), ink);
            tri((hx + dx * 30.0 - dy * 2.1, hy2 + dy * 30.0 + dx * 2.1),
                (hx + dx * 30.0 + dy * 2.1, hy2 + dy * 30.0 - dx * 2.1),
                (hx + dx * 35.5, hy2 + dy * 35.5), ink);
            quad((hx + dx * 3.2 - dy * 2.1, hy2 + dy * 3.2 + dx * 2.1),
                 (hx + dx * 3.2 + dy * 2.1, hy2 + dy * 3.2 - dx * 2.1),
                 (hx + dx * 29.6 + dy * 1.5, hy2 + dy * 29.6 - dx * 1.5),
                 (hx + dx * 29.6 - dy * 1.5, hy2 + dy * 29.6 + dx * 1.5), steel);
            tri((hx + dx * 29.6 - dy * 1.5, hy2 + dy * 29.6 + dx * 1.5),
                (hx + dx * 29.6 + dy * 1.5, hy2 + dy * 29.6 - dx * 1.5),
                (hx + dx * 34.4, hy2 + dy * 34.4), white);
            ln(hx + dx * 4.5, hy2 + dy * 4.5, hx + dx * 26.5, hy2 + dy * 26.5,
               1.25, dark_iron);
            ln(hx + dx * 3.8 - dy * 1.4, hy2 + dy * 3.8 + dx * 1.4,
               hx + dx * 32.5, hy2 + dy * 32.5, 0.95, white);
        }
        1 => { // TOMBAK
            if shield && atk < 0.0 && !skilling {
                hx = 12.0; hy2 = 20.0 + bob;
                ln(hx - 16.0, hy2 - 8.0, hx + 15.0, hy2 + 16.0, 3.6, wood);
                tri((hx + 12.0, hy2 + 12.0), (hx + 18.0, hy2 + 13.0), (hx + 20.0, hy2 + 22.0), steel);
                circ(hx + 6.0, hy2 + 8.0, 2.4, red);
                circ(hx - 2.0, hy2 + 1.0, 1.8, Color::new(0.75, 0.60, 0.25, 1.0));
            } else if skilling {
                // terjangan: ancang tarik mundur -> tombak horizontal maju
                let lunge = ease_out((q - 0.18) / 0.3) * (1.0 - ease_in_out((q - 0.7) / 0.3));
                let pull = ease_out(q / 0.18) * (1.0 - lunge);
                blend_hand(10.0 - pull * 5.0 + lunge * 7.0, 21.0 + bob - pull * 2.0,
                    senv, &mut hx, &mut hy2);
                let tip = (hx + 8.0 + lunge * 26.0, hy2 + 14.0 - lunge * 12.0 + pull * 6.0);
                let butt = (hx - 10.0 - pull * 4.0, hy2 - 12.0 + lunge * 8.0);
                // gagang melentur saat hantaman terjangan
                let flex = (q * std::f32::consts::PI).sin() * 2.2 * senv;
                let mid = ((butt.0 + tip.0) / 2.0, (butt.1 + tip.1) / 2.0 + flex);
                oln(butt.0, butt.1, mid.0, mid.1, 2.9, wood);
                oln(mid.0, mid.1, tip.0, tip.1, 2.9, wood);
                tri((tip.0 - 2.0, tip.1 - 3.4), (tip.0 - 2.0, tip.1 + 3.4),
                    (tip.0 + 12.0, tip.1), steel);
                circ(hx + 4.0, hy2 + 5.0, 2.6, red);
                if lunge > 0.4 { // garis kecepatan di belakang mata tombak
                    for k in 0..3 {
                        let ly = tip.1 - 4.0 + k as f32 * 4.0;
                        ln(tip.0 - 16.0, ly, tip.0 - 4.0, ly, 1.8,
                            Color::new(1.0, 1.0, 1.0, 0.5 * lunge));
                    }
                }
            } else {
                if guard { hx = 12.0; hy2 = 20.0 + bob; }
                // ancang: tombak ditarik naik-mundur; tusuk: ekstensi overshoot
                let ext = amt.clamp(0.0, 1.12);
                if attacking {
                    blend_hand(11.0 - antic * 4.0 + ext * 3.0, 19.0 + bob + antic * 3.0,
                        env, &mut hx, &mut hy2);
                }
                let (tx, ty) = (hx + 6.0 + ext * 15.0 - antic * 3.0,
                                hy2 + 26.0 - ext * 11.0 + antic * 5.0);
                let butt = (hx - 3.0 - antic * 2.0, hy2 - 14.0);
                let flex = (p * std::f32::consts::PI).sin() * 1.8 * env;
                let mid = ((butt.0 + tx) / 2.0 + flex, (butt.1 + ty) / 2.0);
                oln(butt.0, butt.1, mid.0, mid.1, 2.8, wood);
                oln(mid.0, mid.1, tx, ty, 2.8, wood);
                tri((tx - 3.6, ty - 2.4), (tx + 3.6, ty - 2.4),
                    (tx + ext * 7.0, ty + 12.0 - ext * 4.0), ink);
                tri((tx - 2.8, ty - 1.8), (tx + 2.8, ty - 1.8),
                    (tx + ext * 7.0, ty + 11.2 - ext * 4.0), steel);
                ln(tx, ty - 1.2, tx + ext * 6.2, ty + 9.6 - ext * 3.6, 1.1, white);
                for k in 0..3 { // rumbai merah tertinggal sway/dash
                    oln(hx + 2.0, hy2 + 8.0, hx - 1.0 + k as f32 * 2.6 + sway * 0.5,
                        hy2 + 1.0 - denv * 2.0, 1.35, if k == 1 { red_l } else { red });
                }
                circ(hx + 2.0, hy2 + 8.0, 2.4, red);
                circ(hx + 0.5, hy2 + 2.0, 1.8, Color::new(0.75, 0.60, 0.25, 1.0));
                if attacking && ext > 0.5 { // smear tusukan
                    ln(tx - 14.0, ty + 4.0, tx + 4.0, ty + 8.0, 3.0,
                        Color::new(0.85, 0.95, 1.0, 0.40 * env));
                }
            }
        }
        2 => { // BUSUR: tarik tali -> lepas snap -> getar + follow-through
            let (pull, arrow, glow_arrow) = if skilling {
                let draw = ease_out(q / 0.42);
                let rel = ease_out((q - 0.45) / 0.10);
                let vib = if q > 0.55 { ((q - 0.55) * 46.0).sin() * 1.6 * (1.0 - q) } else { 0.0 };
                (9.5 * draw * (1.0 - rel) + vib, q < 0.47, true)
            } else if attacking {
                let draw = ease_out(p / 0.35);
                let rel = ease_out((p - 0.38) / 0.12);
                let vib = if p > 0.5 { ((p - 0.5) * 42.0).sin() * 1.1 * (1.0 - p) } else { 0.0 };
                (6.5 * draw * (1.0 - rel) + vib, p < 0.42, false)
            } else { (0.0, false, false) };
            let e = env.max(senv);
            blend_hand(if guard { 14.0 } else { 12.5 }, 22.0 + bob + if guard { 3.0 } else { 0.0 }
                - e * 1.5, e.max(if guard { 1.0 } else { 0.0 }), &mut hx, &mut hy2);
            if shield && kind == 0 && atk < 0.0 && !skilling {
                draw_ellipse_lines(px(hx + 6.0, hy2), y(hy2), 10.0 * s, 19.0 * s,
                    0.0, 2.4 * s, Color::new(0.65, 0.90, 1.0, 0.55));
            }
            // busur melentur saat tali ditarik (ujung menekuk ke belakang)
            let bend = pull * 0.35;
            let mut prev: Option<Vec2> = None;
            let (mut top, mut bot) = (vec2(0.0, 0.0), vec2(0.0, 0.0));
            for i in 0..=10 {
                let a = -1.15 + i as f32 * 0.23;
                let pt = vec2(hx + a.cos() * 5.0 - bend * a.sin().abs(),
                              hy2 + a.sin() * 14.0);
                if i == 0 { bot = pt; }
                if i == 10 { top = pt; }
                if let Some(q2) = prev {
                    draw_line(px(q2.x, q2.y), y(q2.y), px(pt.x, pt.y), y(pt.y), 4.4 * s, ink);
                    draw_line(px(q2.x, q2.y), y(q2.y), px(pt.x, pt.y), y(pt.y), 2.7 * s, wood);
                    draw_line(px(q2.x, q2.y), y(q2.y), px(pt.x, pt.y), y(pt.y), 1.0 * s,
                        Color::new(0.72, 0.50, 0.28, 1.0));
                }
                prev = Some(pt);
            }
            r(hx + 4.6, hy2 - 3.4, 4.2, 6.8, ink);
            r(hx + 4.6, hy2 - 3.0, 3.4, 6.0, red);
            ln(hx + 3.4, hy2 - 2.2, hx + 5.8, hy2 + 2.2, 1.0, red_l);
            ln(hx + 5.8, hy2 - 2.2, hx + 3.4, hy2 + 2.2, 1.0, red_d);
            ln(top.x, top.y, hx - pull, hy2, 1.2, white);
            ln(bot.x, bot.y, hx - pull, hy2, 1.2, white);
            if arrow {
                if glow_arrow {
                    ln(hx - pull, hy2, hx + 17.0, hy2, 4.5, Color::new(0.45, 0.90, 1.0, 0.55));
                }
                ln(hx - pull, hy2, hx + 15.0, hy2, 2.0, wood);
                tri((hx + 15.0, hy2 - 2.5), (hx + 15.0, hy2 + 2.5), (hx + 21.0, hy2), steel);
                ln(hx - pull + 1.0, hy2, hx - pull - 2.5, hy2 + 2.6, 1.8, red);
                ln(hx - pull + 1.0, hy2, hx - pull - 2.5, hy2 - 2.6, 1.8, red);
            }
        }
        _ => { // TONGKAT mage/miko: angkat kumpul -> hentak lepas
            let (raise, glow) = if skilling {
                let gather = ease_out(q / 0.45);
                let burst = ease_out((q - 0.45) / 0.18) * (1.0 - ease_in_out((q - 0.7) / 0.3));
                (gather * 9.0 + burst * 4.0,
                 5.5 + gather * 6.5 + burst * 7.0 - ease_in_out((q - 0.7) / 0.3) * 6.0)
            } else if attacking {
                (amt.clamp(0.0, 1.12) * 7.0 - antic * 3.0,
                 5.5 + antic * 2.5 + amt.clamp(0.0, 1.0) * 3.5)
            } else if guard {
                (6.0, 6.5)
            } else {
                (0.0, 5.5 + (time * 4.0).sin() * 1.0)
            };
            let e = env.max(senv).max(if guard { 1.0 } else { 0.0 });
            blend_hand(if guard { 13.0 } else { 11.5 }, 17.0 + bob + raise, e, &mut hx, &mut hy2);
            // batang miring mengikuti ayunan tangan (lag sudut)
            let tilt = (amt * 2.2 - antic * 1.5) * env + sway * 0.12
                + if skilling { (q * std::f32::consts::PI).sin() * 2.0 * senv } else { 0.0 };
            oln(hx - tilt, hy2 - 18.5, hx + 1.5 + tilt, hy2 + 20.0, 2.8, wood);
            circ(hx - tilt * 0.7, hy2 - 12.0, 1.7, gold);
            circ(hx + 0.4 + tilt * 0.35, hy2 + 4.0, 1.55, gold);
            let (ox, oy) = (hx + 1.5 + tilt * 1.15, hy2 + 23.0);
            if skilling && q < 0.45 { // cincin kumpul menyusut ke orb
                let gr = 16.0 - ease_out(q / 0.45) * 9.0;
                draw_circle_lines(px(ox, oy), y(oy), gr * s, 2.2 * s,
                    Color::new(0.82, 0.62, 1.0, 0.75 * senv));
            }
            circ(ox, oy, glow, Color::new(0.7, 0.4, 1.0, 0.35));
            let orb_r = 4.1 + (glow - 5.5).max(0.0) * 0.35;
            tri((ox, oy + orb_r), (ox + orb_r, oy), (ox, oy - orb_r), ink);
            tri((ox, oy + orb_r), (ox, oy - orb_r), (ox - orb_r, oy), ink);
            tri((ox, oy + orb_r * 0.88), (ox + orb_r * 0.88, oy),
                (ox, oy - orb_r * 0.88), PURPLE);
            tri((ox, oy + orb_r * 0.88), (ox, oy - orb_r * 0.88),
                (ox - orb_r * 0.88, oy), Color::new(0.78, 0.55, 1.0, 1.0));
            tri((ox, oy + orb_r * 0.88), (ox + orb_r * 0.45, oy + orb_r * 0.2),
                (ox - orb_r * 0.45, oy + orb_r * 0.2), Color::new(0.92, 0.78, 1.0, 1.0));
            circ(ox - orb_r * 0.28, oy + orb_r * 0.34, 0.85, white);
            draw_circle_lines(px(ox, oy), y(oy), (orb_r + 2.3) * s, 1.5 * s, gold);
            let bell = (time * 7.0).sin() * 0.8 + sway * 0.2;
            circ(hx - 2.5 + bell, hy2 + 17.0, 1.7, Color::new(0.91, 0.71, 0.30, 1.0));
            circ(hx + 5.5 + bell, hy2 + 17.0, 1.7, Color::new(0.91, 0.71, 0.30, 1.0));
            if kind == 1 {
                let fl = (time * 6.0).sin() * 1.5 + sway * 0.6;
                quad((hx + 0.6, hy2 + 19.2), (hx + 2.6, hy2 + 19.2),
                     (hx + 7.2 + fl, hy2 + 9.2), (hx + 4.8 + fl, hy2 + 8.8), white);
                quad((hx + 0.4, hy2 + 19.2), (hx + 2.4, hy2 + 19.2),
                     (hx - 1.8 + fl, hy2 + 8.4), (hx - 4.2 + fl, hy2 + 8.8), white);
                ln(hx + 1.5, hy2 + 18.6, hx + 6.0 + fl, hy2 + 9.4, 1.0, red_l);
                ln(hx + 1.3, hy2 + 18.6, hx - 3.0 + fl, hy2 + 9.0, 1.0, red_l);
            }
        }
    }
    if shield && (kind == 1 || weapon == 3) && !skilling {
        let pulse = 1.0 + (time * 6.0).sin() * 0.04;
        draw_ellipse(px(2.0, 22.0 + bob), y(22.0 + bob), 21.0 * pulse * s,
            27.0 * pulse * s, 0.0, Color::new(0.70, 0.45, 1.0, 0.16));
        draw_ellipse_lines(px(2.0, 22.0 + bob), y(22.0 + bob), 21.0 * pulse * s,
            27.0 * pulse * s, 0.0, 2.6 * s, Color::new(0.82, 0.62, 1.0, 0.85));
        draw_ellipse_lines(px(2.0, 22.0 + bob), y(22.0 + bob), 17.0 * pulse * s,
            23.0 * pulse * s, 0.0, 1.6 * s, Color::new(1.0, 1.0, 1.0, 0.55));
    }
    if shield && kind == 0 && weapon == 0 && !skilling {
        // Benteng Baja: busur baja di depan bilah, bukan tameng
        draw_ellipse_lines(px(6.0, 22.0 + bob), y(22.0 + bob),
            15.0 * s, 21.0 * s, 0.0, 2.4 * s,
            Color::new(0.62, 0.78, 0.92, 0.80));
        circ(lhx, lhy, 2.4, skin);
    }
    // lengan kanan dua segmen di atas gagang (siku menekuk alami)
    let elbow_r = ((sh_r.0 + hx) / 2.0 + 2.6, (sh_r.1 + hy2) / 2.0 - 2.2);
    quad((sh_r.0 - 2.6, sh_r.1 + 2.8), (sh_r.0 + 2.6, sh_r.1 + 2.8),
         (elbow_r.0 + 3.2, elbow_r.1 - 2.6), (elbow_r.0 - 2.0, elbow_r.1 - 2.6), ink);
    quad((sh_r.0 - 1.9, sh_r.1 + 2.4), (sh_r.0 + 1.8, sh_r.1 + 2.4),
         (elbow_r.0 + 2.5, elbow_r.1 - 2.0), (elbow_r.0 - 1.4, elbow_r.1 - 2.0), top);
    ln(sh_r.0 - 1.0, sh_r.1 + 1.6, elbow_r.0 - 0.6, elbow_r.1 - 1.2, 1.2, top_l);
    oln(elbow_r.0, elbow_r.1, hx, hy2 + 2.0, 4.2, if kind == 0 { white } else { top });
    if kind == 0 { for k in 0..3 {
        let f = 0.25 + k as f32 * 0.24;
        circ(elbow_r.0 + (hx - elbow_r.0) * f, elbow_r.1 + (hy2 - elbow_r.1) * f,
            1.05, red_d);
    } }
    circ(hx, hy2, 2.7, ink);
    circ(hx, hy2, 2.25, skin);
    ln(hx + 1.0, hy2 + 0.8, hx + 2.4, hy2 + 1.5, 1.0, skin_d);
}

// Afterimage dash: siluet hero tembus pandang (bukan salinan penuh),
// warna khas karakter, senjata tetap terbaca, memudar 0,24 dtk.
// Layout tombol sentuh + joystick (posisi terverifikasi di HP: jangan
// geser tanpa cek perangkat). Kidal mencerminkan sumbu x.
pub(crate) fn button_layout(view_w: f32, s: f32, oy: f32, btn_scale: f32,
                            mirror: bool)
    -> ([(f32, f32); 12], [f32; 12], Vec2, f32) {
    // Remake layout HP (revisi user sesudah HUD ML masih
    // terlalu besar): busur jempol dua baris rapat ke tepi
    // aman kanan-bawah, bukan grid 3x3 menjulang ke tengah.
    // Serang terbesar mentok safe-edge; Skill/Lompat diagonal
    // dekat Serang; Lock di atas Parry (kolom Serang);
    // Dash di baris atas busur (bekas Lock, diagonal kiri
    // Lompat) supaya baris bawah bebas; Bantu ikon kecil di
    // bawah tengah antar UI kiri/kanan (revisi user);
    // Konteks hanya tampil saat ada konteks, di atas skill
    // kedua; Anti/2T (slot Heal mage) persis di atas Dash.
    // Indeks tetap: 0 Tas 1 Konteks/Gali 2 Serang 3 Karakter
    // 4 Bantu 5 Parry 6 Skill/Benteng Baja 7 Dash 8 Lompat
    // 9 skill kedua 10 Heal/Anti 11 Lock-on.
    // Jarak kolom/baris ikut btn_scale: ukuran Besar tetap
    // tidak bersinggungan dan Serang tetap di safe-edge
    // (pusat dihitung dari radiusnya, bukan offset tetap).
    let mut btn_r = [14.0f32, 24.0, 34.0, 23.0, 17.0, 26.0,
                     26.0, 24.0, 26.0, 23.0, 21.0, 23.0]
        .map(|r| r * btn_scale);
    // Tas/Karakter/Anti ikut skala sebagian (Besar tetap
    // membantu sentuh, HUD tidak membengkak penuh)
    let fixed = 0.65 + 0.35 * btn_scale;
    btn_r[0] = 14.0 * fixed;
    btn_r[3] = 23.0 * fixed;
    btn_r[10] = 21.0 * fixed;
    let right = view_w * s - SAFE_MARGIN * s;
    let bottom = oy + VIEW_H * s - SAFE_MARGIN * s;
    // kolom busur dari Serang ke kiri; baris 0 bawah, 1 atas,
    // 2 khusus Konteks + Lock di atas Parry
    let col = [0.0f32, 76.0, 146.0, 212.0]
        .map(|d| d * btn_scale * s);
    let row = 76.0 * btn_scale * s;
    let at = |c: usize, r: usize| {
        (right - btn_r[2] * s - col[c],
         bottom - btn_r[2] * s - row * r as f32)
    };
    let mut btns = [
        // Tas kecil kiri Peta (pojok total 146 + gap 6 + r14)
        (right - (146.0 + 6.0 + btn_r[0]) * s,
         oy + (8.0 + btn_r[0]).max(22.0) * s),
        at(3, 2),  // Konteks/Gali di atas skill kedua
        at(0, 0),  // Serang mentok safe-edge kanan-bawah
        ((SAFE_MARGIN + btn_r[3]).max(52.0) * s, oy + 100.0 * s),
        (view_w * s / 2.0, bottom - btn_r[4] * s), // Bantu kecil bawah tengah
        at(0, 1),  // Parry di atas Serang
        at(1, 0),  // Skill kiri Serang
        at(2, 1),  // Dash baris atas busur
        at(1, 1),  // Lompat diagonal dekat Serang
        at(3, 1),  // skill kedua
        at(2, 2),  // Anti/2T persis di atas Dash
        at(0, 2), // Lock-on di atas Parry
    ];
    let joy_r = 44.0 * s * btn_scale;
    // pusat ikut radius: lingkaran tidak keluar safe area
    // walau tombol Besar (skala 1,18..1,4 save clamp)
    let joy_cx = (76.0 * s).max(SAFE_MARGIN * s + joy_r);
    let joy_cy = (oy + (VIEW_H - 76.0) * s)
        .min(oy + (VIEW_H - SAFE_MARGIN) * s - joy_r);
    let mut joy_home = vec2(joy_cx, joy_cy);
    if mirror { // kidal: busur + joystick cermin penuh
        for b in btns.iter_mut() { b.0 = view_w * s - b.0; }
        joy_home.x = view_w * s - joy_home.x;
    }
    (btns, btn_r, joy_home, joy_r)
}

// Chip senjata HUD: di kanan tombol Karakter (kidal
// cermin). Lebar penuh setengah layar, kecuali tumpukan
// notifikasi ujung atas turun sampai baris chip (y92):
// saat itu chip berhenti sebelum kolom notifikasi.
// Murni: dites semua aspek + kidal.
pub(crate) fn sword_chip_layout(view_w: f32, s: f32, oy: f32,
                                mirror: bool, need_w: f32,
                                panel_w: f32, notif_bottom: f32)
    -> (f32, f32, f32, f32) {
    let max_w = if notif_bottom > 92.0 {
        (SAFE_MARGIN * s + panel_w + 8.0 * s
            - 82.0 * s - 8.0 * s).max(96.0 * s)
    } else { ((view_w / 2.0 - 104.0) * s).max(132.0 * s) };
    let w = need_w.min(max_w);
    let x = if mirror { view_w * s - 82.0 * s - w }
            else { 82.0 * s };
    (x, oy + 92.0 * s, w, 34.0 * s)
}
// Kolom notifikasi ujung atas: celah tengah antara panel
// HP dan pojok Peta/Pengaturan+Tas+kompas, banner mentok
// y8 (sejajar panel/pojok, aman notch). Kembalikan
// (x, lebar kolom). Kidal cermin penuh.
pub(crate) fn notif_layout(view_w: f32, s: f32, mirror: bool,
                           panel_w: f32) -> (f32, f32) {
    let panel_end = SAFE_MARGIN * s + panel_w + 8.0 * s;
    let corner = 216.0 * s; // Tas+kompas+Peta+Pengaturan+gap
    let w = (view_w * s - panel_end - corner).max(80.0 * s);
    let x = if mirror { corner } else { panel_end };
    (x, w)
}
// Baseline popup kill/drop/XP: tumpukan tepat di bawah
// banner ujung atas (banner y8..8+banner_h). Rect popup
// y-20..y+8 (+16/baris wrap ekstra), maks 4 popup
// (popup() cap) dan dasar tumpukan dibatasi
// notif_show_count agar tidak masuk baris tombol busur.
pub(crate) fn popup_y(oy: f32, s: f32, banner_h: f32,
                      i: usize) -> f32 {
    oy + (32.0 + banner_h + i as f32 * 30.0) * s
}
// Bungkus kata greedy per lebar terukur font wrap:
// tiap baris muat kolom (kata tunggal lebih lebar dari
// kolom tetap satu baris, ui_text_fit menyusutkannya).
// Baris aktual = tinggi kotak, tanpa band kosong.
pub(crate) fn wrap_lines(text: &str, avail_w: f32,
                         size: f32) -> Vec<String> {
    let px = (size as u16).max(1);
    let mut lines = vec![String::new()];
    for word in text.split(' ') {
        let last = lines.last().unwrap();
        let cand = if last.is_empty() { word.to_string() }
                   else { format!("{last} {word}") };
        if last.is_empty()
            || measure_text(&cand, None, px, 1.0).width
                <= avail_w {
            *lines.last_mut().unwrap() = cand;
        } else {
            lines.push(word.to_string());
        }
    }
    lines
}
// Popup terbaru yang ditampilkan: dasar tumpukan maks
// 200 (di atas baris Konteks/Anti busur y~204 skala
// tombol terbesar), popup tertua disembunyikan dulu;
// banner sangat tinggi = popup menunggu banner hilang.
pub(crate) fn notif_show_count(banner_h: Option<f32>,
                               lines: &[usize]) -> usize {
    let mut n = lines.len();
    while n > 0
        && notif_bottom(banner_h, &lines[lines.len() - n..])
            > 200.0 {
        n -= 1;
    }
    n
}
// Dasar tumpukan notifikasi persis (unit logis, oy=0):
// banner_h Some hanya bila banner benar digambar (Play).
// Popup terakhir wrap ikut dihitung tinggi ekstranya.
pub(crate) fn notif_bottom(banner_h: Option<f32>,
                           lines: &[usize]) -> f32 {
    if lines.is_empty() {
        return banner_h.map_or(0.0, |bh| 8.0 + bh);
    }
    let mut bottom = 40.0 + banner_h.unwrap_or(0.0);
    for (i, &l) in lines.iter().enumerate() {
        let extra = (l - 1) as f32 * 16.0;
        bottom += if i + 1 == lines.len() { extra }
                  else { 30.0 + extra };
    }
    bottom
}
// faktor font supaya teks muat lebar tersedia (tidak pernah
// membesar, lantai 0,55 supaya tetap terbaca)
pub(crate) fn text_fit_scale(need_w: f32, avail_w: f32) -> f32 {
    if need_w <= avail_w || need_w <= 0.0 { 1.0 }
    else { (avail_w / need_w).clamp(0.55, 1.0) }
}
// Panel HP: lebar mengikuti teks terukur (dulu tetap 330 +
// HP/XP di x tetap = "Lv8P 11/11" tumpang tindih screenshot
// user). HP/XP rata kanan panel; XP turun ke bar bila
// inventaris panjang (XP naik ke y73). Lebar input px terskala, hasil px
// terskala: (lebar panel, x HP relatif, x XP relatif,
// XP di bar, faktor font nama).
pub(crate) fn hud_panel_layout(view_w: f32, s: f32, name_w: f32,
                               hp_w: f32, inv_w: f32, xp_w: f32)
    -> (f32, f32, f32, bool, f32) {
    let want = (218.0 * s).max(name_w + hp_w + 28.0 * s)
        .max(inv_w + 38.0 * s);
    // cap menjauhi Tas kecil + Peta + Pengaturan seberang
    // (total pojok 146 + Tas 34 + gap) dan maks 300: panel
    // remake jauh lebih ramping dari 360 lama
    let panel_w = want.min((view_w * s - 220.0 * s).max(190.0 * s))
        .min(272.0 * s);
    // nama menyusut hanya bila panel mentok lebar layar
    let avail = (panel_w - hp_w - 28.0 * s).max(44.0 * s);
    let name_scale = if name_w > avail { avail / name_w } else { 1.0 };
    let xp_on_bar = 30.0 * s + inv_w + 8.0 * s + xp_w
        > panel_w - 12.0 * s;
    (panel_w, panel_w - 12.0 * s - hp_w,
     panel_w - 12.0 * s - xp_w, xp_on_bar, name_scale)
}

// Tombol pojok atas: [Peta, Pengaturan(roda gigi)] di pojok
// berlawanan panel HP (normal kanan atas, kidal kiri atas).
// Kidal/FPS/Tombol/Suara/grinding hidup di panel Pengaturan;
// Peta tetap satu ketuk (sering dipakai, game-ui-ux).
pub(crate) fn top_corner_layout(view_w: f32, s: f32, oy: f32,
                                mirror: bool)
    -> [(f32, f32, f32, f32); 2] {
    let y = oy + 8.0 * s;
    let h = 28.0 * s;
    // Pengaturan 84 lebar: label muat penuh di font 12,5;
    // margin SAFE_MARGIN sejajar panel HP, gap antar tombol 8.
    if mirror {
        [(SAFE_MARGIN * s, y, 56.0 * s, h),          // Peta
         ((SAFE_MARGIN + 62.0) * s, y, 84.0 * s, h)] // Pengaturan
    } else {
        [(view_w * s - (SAFE_MARGIN + 146.0) * s, y, 56.0 * s, h),
         (view_w * s - (SAFE_MARGIN + 84.0) * s, y, 84.0 * s, h)]
    }
}

// Tombol kompas HUD: kotak 32 di bawah Tas kecil (sisi
// pojok atas), ketuk = reset kamera ke utara, jarum U berputar
// ikut yaw. Di bawah baris pojok, di atas chip quest, tidak
// menimpa panel HP/chip jam di aspek tersempit (dites).
pub(crate) fn compass_layout(view_w: f32, s: f32, oy: f32,
                             mirror: bool)
    -> (f32, f32, f32, f32) {
    let tas_cx = if mirror {
        (SAFE_MARGIN + 146.0 + 6.0 + 14.0) * s
    } else {
        view_w * s - (SAFE_MARGIN + 146.0 + 6.0 + 14.0) * s
    };
    (tas_cx - 16.0 * s, oy + 42.0 * s, 32.0 * s, 32.0 * s)
}
// pusat label U kompas: 0,80 radius dari pusat (dulu
// 1,02 = glyph utara menimpa Tas kecil tepat di atasnya)
pub(crate) const COMPASS_U_R: f32 = 0.80;
pub(crate) fn compass_u_pos(compass: (f32, f32, f32, f32),
                            north: Vec2) -> Vec2 {
    vec2(compass.0 + compass.2 / 2.0,
         compass.1 + compass.3 / 2.0)
        + north * (compass.2 / 2.0) * COMPASS_U_R
}

// Chip HUD sisi pojok (jam y62, quest y110): lebar dibatasi
// supaya TIDAK menimpa kompas -- tepi chip menghadap kompas
// berhenti 8 unit sesudah kompas, teks menyusut (skala font)
// sampai muat di dalam chip. Dulu chip rata tepi layar
// selebar teks terpanjang (~430 unit jam) menutup kompas.
// Kembalikan (x, lebar chip, skala font). Murni, dites teks
// terpanjang kedua cermin. pad = total bantalan horizontal.
pub(crate) fn hud_chip_layout(view_w: f32, s: f32, mirror: bool,
                              compass: (f32, f32, f32, f32),
                              text_w: f32, pad: f32)
    -> (f32, f32, f32) {
    let (edge, limit) = if mirror {
        // kidal: chip rata kiri, tepi kanan berhenti 8
        // sebelum kompas (kompas di kanan chip)
        (SAFE_MARGIN * s, compass.0 - 8.0 * s)
    } else {
        (view_w * s - SAFE_MARGIN * s,
         compass.0 + compass.2 + 8.0 * s)
    };
    let avail = (edge - limit).abs().max(60.0 * s);
    let w = (text_w + pad).min(avail);
    let inner = (w - pad).max(10.0 * s);
    let scale = if text_w > inner && text_w > 0.0 {
        (inner / text_w).clamp(0.25, 1.0)
    } else { 1.0 };
    let x = if mirror { edge } else { edge - w };
    (x, w, scale)
}


// --- UI friendly (revisi screenshot user): kartu, badge,
// judul kategori, tombol Tutup berlabel. Satu bahasa pixel
// Codixel: band datar, sudut emas, teks selalu di dalam.
pub(crate) fn ui_text_fit(text: &str, x: f32, y: f32, size: f32,
                          avail: f32, color: Color) {
    // ukur trunc(size) persis raster draw_text, bukan
    // ceil: teks yang muat sesudah menyusut tidak
    // terpotong "..." percuma
    let w0 = measure_text(text, None,
        (size as u16).max(1), 1.0).width;
    let fs = size * text_fit_scale(w0, avail.max(8.0));
    let mut t = text.to_string();
    while measure_text(&t, None, (fs as u16).max(1), 1.0)
            .width > avail && t.chars().count() > 4 {
        if t.ends_with("...") { t.truncate(t.len() - 3); }
        t.pop(); t += "...";
    }
    draw_text(&t, x, y, fs, color);
}
// state: 0 biasa, 1 aktif/dipakai, 2 belum punya (redup),
// 3 bahaya (hapus). Aktif juga berlabel teks, bukan warna saja.
pub(crate) fn ui_card(r: (f32, f32, f32, f32), s: f32, state: u8) {
    let (top, bottom, line) = match state {
        1 => (Color::new(0.16, 0.14, 0.10, 0.97),
              Color::new(0.07, 0.06, 0.05, 0.97),
              UI_GOLD_HI),
        2 => (Color::new(0.08, 0.08, 0.08, 0.95),
              Color::new(0.04, 0.04, 0.04, 0.95),
              Color::new(0.55, 0.50, 0.42, 0.55)),
        3 => (Color::new(0.28, 0.08, 0.08, 0.97),
              Color::new(0.16, 0.04, 0.04, 0.97),
              Color::new(0.85, 0.45, 0.38, 1.0)),
        _ => (Color::new(0.11, 0.10, 0.09, 0.97),
              Color::new(0.05, 0.045, 0.04, 0.97),
              Color::new(0.78, 0.64, 0.36, 0.75)),
    };
    let rad = 4.0 * s;
    draw_rounded_rectangle(r.0 + 2.0 * s, r.1 + 3.0 * s, r.2, r.3,
        rad, Color::new(0.02, 0.03, 0.10, 0.38));
    draw_rounded_gradient(r.0, r.1, r.2, r.3, rad, top, bottom);
    draw_rounded_lines(r.0, r.1, r.2, r.3, rad, 1.8 * s, line);
}
// badge pill rata kanan di (x_right, cy); kind 0 emas,
// 1 hijau aktif, 2 abu mati/belum, 3 merah. Lebar terukur.
pub(crate) fn ui_badge(x_right: f32, cy: f32, text: &str,
                       s: f32, kind: u8) -> f32 {
    let fs = 13.0 * s;
    let tw = measure_text(text, None, fs as u16, 1.0).width;
    let w = tw + 16.0 * s;
    let (fill, fg) = match kind {
        1 => (Color::new(0.78, 0.64, 0.36, 1.0),
              Color::new(0.10, 0.08, 0.04, 1.0)),
        2 => (Color::new(0.16, 0.15, 0.14, 1.0),
              Color::new(0.72, 0.68, 0.60, 1.0)),
        3 => (Color::new(0.45, 0.12, 0.12, 1.0), WHITE),
        _ => (Color::new(0.91, 0.71, 0.30, 1.0),
              Color::new(0.16, 0.10, 0.02, 1.0)),
    };
    draw_rounded_rectangle(x_right - w, cy - 11.0 * s, w, 22.0 * s,
        3.0 * s, fill);
    draw_rounded_lines(x_right - w, cy - 11.0 * s, w, 22.0 * s,
        3.0 * s, 1.2 * s, Color::new(0.78, 0.64, 0.36, 0.8));
    draw_text(text, x_right - w + 8.0 * s, cy + 4.5 * s, fs, fg);
    w
}
pub(crate) fn ui_section(x: f32, y: f32, text: &str, s: f32) {
    pixel_marker(x + 4.0 * s, y - 5.0 * s, 5.0 * s, UI_GOLD);
    draw_text(text, x + 14.0 * s, y, 15.0 * s,
        Color::new(1.0, 0.92, 0.65, 1.0));
}
pub(crate) fn ui_close(r: (f32, f32, f32, f32), s: f32) {
    draw_rounded_gradient(r.0, r.1, r.2, r.3, 4.0 * s,
        Color::new(0.22, 0.07, 0.07, 0.96),
        Color::new(0.10, 0.04, 0.04, 0.96));
    draw_rounded_lines(r.0, r.1, r.2, r.3, 4.0 * s, 1.6 * s,
        Color::new(0.78, 0.64, 0.36, 0.9));
    let label = "Tutup X";
    let tw = measure_text(label, None, (15.0 * s) as u16, 1.0).width;
    draw_text(label, r.0 + (r.2 - tw) / 2.0,
        r.1 + r.3 / 2.0 + 5.0 * s, 15.0 * s, WHITE);
}


// urutan visual Pengaturan: kontrol | grafis terpisah |
// lainnya, hapus. Indeks lama tetap; 11 chunk, 3 grafis,
// 12 partikel, 13 shadow, 14 cahaya (kategori sendiri).
pub(crate) const SETTINGS_N: usize = 15;
pub(crate) const SETTINGS_COLS: [&[usize]; 3] = [
    &[0, 1, 4, 5, 6], &[11, 3, 12, 13, 14], &[2, 8, 7, 9]];
pub(crate) const SETTINGS_ORDER: [usize; 15] =
    [0, 1, 4, 5, 6, 11, 3, 12, 13, 14, 2, 8, 7, 9, 10];
// navigasi spasial kartu: dir 0 atas 1 bawah 2 kiri 3 kanan
pub(crate) fn settings_nav(sel: usize, dir: usize) -> usize {
    if sel == 10 {
        return if dir == 0 { 9 } else { 10 };
    }
    let mut pos = None;
    for (col, idxs) in SETTINGS_COLS.iter().enumerate() {
        if let Some(row) = idxs.iter().position(|&i| i == sel) {
            pos = Some((col, row));
        }
    }
    let Some((col, row)) = pos else { return 0 };
    match dir {
        0 => if row > 0 { SETTINGS_COLS[col][row - 1] }
             else { sel },
        1 => if row + 1 < SETTINGS_COLS[col].len() {
                 SETTINGS_COLS[col][row + 1] } else { 10 },
        2 => if col > 0 {
                 let c = SETTINGS_COLS[col - 1];
                 c[row.min(c.len() - 1)] } else { sel },
        _ => if col < 2 {
                 let c = SETTINGS_COLS[col + 1];
                 c[row.min(c.len() - 1)] } else { sel },
    }
}
pub(crate) fn bag_nav(sel: usize, dir: usize) -> usize {
    // senjata 2x2 (0,1/2,3), alat sebaris 4-7, pakaian 8
    match (sel, dir) {
        (0, 1) => 2, (1, 1) => 3, (2, 0) => 0, (3, 0) => 1,
        (2, 1) => 4, (3, 1) => 6,
        (4..=7, 0) => if sel < 6 { 2 } else { 3 },
        (4..=7, 1) => 8, (8, 0) => 5,
        (0, 3) => 1, (1, 2) => 0, (2, 3) => 3, (3, 2) => 2,
        (4..=6, 3) => sel + 1, (5..=7, 2) => sel - 1,
        _ => sel.min(8),
    }
}
// Layout Peta murni: panel + konfirmasi selalu di dalam
// VIEW_H 480 (dulu size 355 membuat tombol Ya/Batal keluar
// layar bawah). (mx,my,size,panel,close,yes,no)
pub(crate) fn map_layout(view_w: f32, s: f32, oy: f32)
    -> (f32, f32, f32, (f32, f32, f32, f32),
        (f32, f32, f32, f32), (f32, f32, f32, f32),
        (f32, f32, f32, f32)) {
    let size = (VIEW_H * s * 0.66).min(view_w * s * 0.92);
    let mx = (view_w * s - size) / 2.0;
    let my = oy + 44.0 * s;
    let panel = (mx - 8.0 * s, my - 40.0 * s,
                 size + 16.0 * s, size + 148.0 * s);
    let close = (mx + size - 76.0 * s, my - 38.0 * s,
                 76.0 * s, 30.0 * s);
    let bw = (size - 12.0 * s) / 2.0;
    let by = my + size + 64.0 * s;
    (mx, my, size, panel, close,
     (mx, by, bw, 40.0 * s),
     (mx + bw + 12.0 * s, by, bw, 40.0 * s))
}

// Panel Pengaturan (modal pause lembut): tiga kolom kartu
// berketerangan bahasa sederhana. Kiri Kontrol & kamera,
// tengah Grafis terpisah (Chunk/Grafis/Partikel/Shadow/
// Cahaya, perintah user), kanan Lainnya; hapus full-width.
// Murni, dites layout semua aspek.
pub(crate) struct SettingsLayout {
    pub(crate) panel: (f32, f32, f32, f32),
    pub(crate) header: (f32, f32, f32, f32),
    pub(crate) rows: [(f32, f32, f32, f32); 15],
    pub(crate) cats: [(f32, f32); 3],
    pub(crate) close: (f32, f32, f32, f32),
    pub(crate) hint: (f32, f32, f32, f32),
}
pub(crate) fn settings_layout(view_w: f32, s: f32, oy: f32)
    -> SettingsLayout {
    let w = (760.0 * s).min(view_w * s - 56.0 * s);
    let x = (view_w * s - w) / 2.0;
    let y = oy + 8.0 * s;
    let h = 464.0 * s;
    let cw = (w - 56.0 * s) / 3.0;
    let mut rows = [(0.0, 0.0, 0.0, 0.0); 15];
    for (col, idxs) in SETTINGS_COLS.iter().enumerate() {
        for (row, &i) in idxs.iter().enumerate() {
            rows[i] = (x + 16.0 * s
                + col as f32 * (cw + 12.0 * s),
                y + (104.0 + row as f32 * 56.0) * s, cw, 52.0 * s);
        }
    }
    rows[10] = (x + 16.0 * s, y + 388.0 * s, w - 32.0 * s, 40.0 * s);
    SettingsLayout { panel: (x, y, w, h),
        header: (x + 16.0 * s, y, w - 32.0 * s, 80.0 * s),
        rows,
        cats: [(x + 16.0 * s, y + 96.0 * s),
               (x + 28.0 * s + cw, y + 96.0 * s),
               (x + 40.0 * s + cw * 2.0, y + 96.0 * s)],
        close: (x + w - 108.0 * s, y + 12.0 * s, 92.0 * s, 38.0 * s),
        hint: (x + 16.0 * s, y + 436.0 * s, w - 32.0 * s, 20.0 * s) }
}

// Subpanel Kontrol/Rebinding: 25 aksi dua kolom (13+12) +
// baris pesan + baris reset; murni, dites layout. Pesan
// punya ruang sendiri di antara baris aksi dan reset,
// tidak menimpa keduanya.
pub(crate) fn bind_layout(view_w: f32, s: f32, oy: f32)
    -> ((f32, f32, f32, f32), [(f32, f32, f32, f32); 26],
        (f32, f32, f32, f32), (f32, f32, f32, f32)) {
    // margin aman 28 dua sisi (notch/gestur)
    let w = (760.0 * s).min(view_w * s - 56.0 * s);
    let x = (view_w * s - w) / 2.0;
    let y = oy + 8.0 * s;
    let h = 464.0 * s;
    let cw = (w - 48.0 * s) / 2.0;
    let mut rows = [(0.0, 0.0, 0.0, 0.0); 26];
    for i in 0..25 {
        let (col, row) = (i / 13, i % 13);
        rows[i] = (x + 16.0 * s + col as f32 * (cw + 16.0 * s),
                   y + (66.0 + row as f32 * 24.0) * s, cw, 21.0 * s);
    }
    // baris aksi terakhir berakhir y+375; pesan y+384..402;
    // reset y+410..440, semua di dalam panel 464
    let msg = (x + 16.0 * s, y + 384.0 * s, w - 32.0 * s,
               18.0 * s);
    rows[25] = (x + 16.0 * s, y + 410.0 * s, w - 32.0 * s, 30.0 * s);
    ((x, y, w, h), rows,
     (x + w - 52.0 * s, y, 52.0 * s, 52.0 * s), msg)
}

// Panel Tas/Equipment (modal pause lembut): 4 senjata +
// 4 alat (Tanpa/Pacul/Sekop/Obor) + 1 pakaian = 9 baris.
// Ganti senjata HANYA dari sini (revisi user).
pub(crate) struct BagLayout {
    pub(crate) panel: (f32, f32, f32, f32),
    pub(crate) rows: [(f32, f32, f32, f32); 9],
    pub(crate) cats: [(f32, f32); 3], // Senjata/Alat/Pakaian
    pub(crate) close: (f32, f32, f32, f32),
    pub(crate) footer: (f32, f32, f32, f32),
}
// Kartu berkategori (dulu 9 baris teks panjang): senjata
// grid 2x2, alat 4 kartu sebaris, pakaian full-width.
// Indeks tetap 0-3 senjata, 4-7 alat, 8 pakaian.
pub(crate) fn bag_layout(view_w: f32, s: f32, oy: f32) -> BagLayout {
    let w = (660.0 * s).min(view_w * s - 56.0 * s);
    let x = (view_w * s - w) / 2.0;
    let h = 448.0 * s;
    let y = oy + (VIEW_H * s - h) / 2.0;
    let inner = w - 32.0 * s;
    let mut rows = [(0.0, 0.0, 0.0, 0.0); 9];
    let ww = (inner - 12.0 * s) / 2.0;
    for i in 0..4 {
        rows[i] = (x + 16.0 * s + (i % 2) as f32 * (ww + 12.0 * s),
            y + (108.0 + (i / 2) as f32 * 62.0) * s, ww, 58.0 * s);
    }
    let tw = (inner - 36.0 * s) / 4.0;
    for i in 0..4 {
        rows[4 + i] = (x + 16.0 * s + i as f32 * (tw + 12.0 * s),
            y + 258.0 * s, tw, 66.0 * s);
    }
    rows[8] = (x + 16.0 * s, y + 352.0 * s, inner, 48.0 * s);
    BagLayout { panel: (x, y, w, h), rows,
        cats: [(x + 16.0 * s, y + 100.0 * s),
               (x + 16.0 * s, y + 250.0 * s),
               (x + 16.0 * s, y + 344.0 * s)],
        close: (x + w - 108.0 * s, y + 12.0 * s, 92.0 * s, 38.0 * s),
        footer: (x + 16.0 * s, y + 408.0 * s, inner, 32.0 * s) }
}

// rect overlay performa: sisi joystick (berlawanan tombol), di
// bawah switch karakter dan di atas lingkaran joystick -- di aspek
// tersempit 4:3 pun tidak menyentuh joystick/tombol/pill.
// Kidal mencerminkan ke sisi kanan mengikuti joystick-nya.
pub(crate) fn perf_rect(view_w: f32, s: f32, oy: f32, mirror: bool)
    -> (f32, f32, f32, f32) {
    // tinggi 86 (baris cell streaming): baris subsystem Fase 2 tetap di atas
    // lingkaran joystick terbesar (dites semua aspek)
    let (w, h) = (150.0 * s, 86.0 * s);
    let x = if mirror { view_w * s - SAFE_MARGIN * s - w } else { SAFE_MARGIN * s };
    // di bawah Heal/Anti (pusat oy+154, r21): tidak
    // menabrak switch/panel HP/joystick di tombol terbesar
    (x, oy + 186.0 * s, w, h)
}
// frame terburuk dalam jendela waktu tetap terakhir (detik):
// sampel lebih tua dari jendela tidak dihitung, hasil tidak
// bergantung FPS (beda dari peluruhan per frame lama).
pub(crate) fn worst_ms(samples: &std::collections::VecDeque<(f32, f32)>,
                       now: f32, window: f32) -> f32 {
    samples.iter().filter(|&&(t, _)| now - t <= window)
        .map(|&(_, ms)| ms).fold(0.0f32, f32::max)
}
// Layout panel suara (modal seperti toko/sosial): panel tengah,
// 5 baris (Master/Musik/Efek/Suara/Mute) setinggi 58 unit skala
// (>= target sentuh HP), stepper -/+ 56 unit di kanan tiap baris
// volume. Murni: gambar + input satu sumber, dites dalam layar
// di aspek 4:3..20:9.
pub(crate) struct SoundLayout {
    pub(crate) panel: (f32, f32, f32, f32),
    pub(crate) rows: [(f32, f32, f32, f32); 5],
    pub(crate) minus: [(f32, f32, f32, f32); 4],
    pub(crate) plus: [(f32, f32, f32, f32); 4],
    pub(crate) close: (f32, f32, f32, f32),
}
pub(crate) fn sound_layout(view_w: f32, s: f32, oy: f32) -> SoundLayout {
    let w = (540.0 * s).min(view_w * s - 56.0 * s);
    let x = (view_w * s - w) / 2.0;
    let y = oy + 64.0 * s;
    let h = (76.0 + 5.0 * 58.0 + 18.0) * s;
    let mut rows = [(0.0, 0.0, 0.0, 0.0); 5];
    let mut minus = [(0.0, 0.0, 0.0, 0.0); 4];
    let mut plus = [(0.0, 0.0, 0.0, 0.0); 4];
    for i in 0..5 {
        rows[i] = (x + 16.0 * s, y + (76.0 + i as f32 * 58.0) * s,
                   w - 32.0 * s, 52.0 * s);
        if i < 4 {
            plus[i] = (x + w - 72.0 * s, rows[i].1, 56.0 * s, 52.0 * s);
            minus[i] = (x + w - 136.0 * s, rows[i].1, 56.0 * s, 52.0 * s);
        }
    }
    SoundLayout { panel: (x, y, w, h), rows, minus, plus,
                  close: (x + w - 52.0 * s, y, 52.0 * s, 52.0 * s) }
}

// Layout UI layar judul (game-ui-ux: target sentuh besar >=52 unit
// skala, label eksplisit bukan warna saja, konfirmasi modal untuk
// aksi merusak progres). Rect (x,y,w,h) piksel layar; dipakai
// bersama gambar (draw_title) dan input (main) satu sumber kebenaran.
pub(crate) struct TitleLayout {
    pub(crate) primary: (f32, f32, f32, f32),
    pub(crate) new_game: (f32, f32, f32, f32),
    pub(crate) minus: (f32, f32, f32, f32),
    pub(crate) plus: (f32, f32, f32, f32),
    pub(crate) random: (f32, f32, f32, f32),
    pub(crate) seed_panel: (f32, f32, f32, f32), // ketuk = keypad angka
    pub(crate) panel: (f32, f32, f32, f32), // panel menu utuh (catatan save di dalam)
}
pub(crate) fn title_layout(w: f32, h: f32, s: f32) -> TitleLayout {
    let pw = (640.0 * s).min(w - 32.0 * s);
    let px = (w - pw) / 2.0;
    // panel di bawah logo splash, catatan save di dalam panel:
    // strip crash 54*s di tepi bawah tidak menimpa menu
    let py = h * 0.46;
    let bw = (pw - 36.0 * s) / 2.0;
    TitleLayout {
        minus: (px + 16.0 * s, py + 14.0 * s, 56.0 * s, 52.0 * s),
        plus: (px + pw - 72.0 * s, py + 14.0 * s, 56.0 * s, 52.0 * s),
        random: (px + pw * 0.62, py + 14.0 * s, 150.0 * s, 52.0 * s),
        primary: (px + 16.0 * s, py + 82.0 * s, bw, 58.0 * s),
        new_game: (px + 20.0 * s + bw, py + 82.0 * s, bw, 58.0 * s),
        // area label seed di antara stepper dan tombol Acak
        seed_panel: (px + 76.0 * s, py + 8.0 * s,
                     (pw * 0.62 - 84.0 * s).max(80.0 * s), 64.0 * s),
        panel: (px, py, pw, 196.0 * s),
    }
}
pub(crate) fn rect_hit(r: (f32, f32, f32, f32), p: Vec2) -> bool {
    p.x >= r.0 && p.x <= r.0 + r.2 && p.y >= r.1 && p.y <= r.1 + r.3
}
fn draw_ui_btn(r: (f32, f32, f32, f32), label: &str, s: f32, primary: bool) {
    // Tombol homescreen smooth konsisten UI baru (scene pixel).
    let rad = 4.0 * s;
    draw_rounded_rectangle(r.0 + 2.0 * s, r.1 + 4.0 * s, r.2, r.3,
        rad, Color::new(0.01, 0.02, 0.08, 0.45));
    draw_rounded_gradient(r.0, r.1, r.2, r.3, rad,
        if primary { Color::new(0.20, 0.17, 0.12, 0.97) }
        else { Color::new(0.10, 0.09, 0.08, 0.94) },
        Color::new(0.04, 0.035, 0.03, 0.97));
    draw_rounded_lines(r.0, r.1, r.2, r.3, rad, 1.6 * s,
        if primary { UI_GOLD_HI }
        else { Color::new(0.78, 0.64, 0.36, 0.65) });
    if primary { pixel_marker(r.0 + 14.0 * s,
        r.1 + r.3 / 2.0, 6.0 * s, UI_GOLD_HI); }
    let fs = if r.3 >= 52.0 * s { 24.0 * s } else { 20.0 * s };
    let fs = fs * text_fit_scale(
        measure_text(label, None, fs as u16, 1.0).width,
        r.2 - 16.0 * s);
    let tw = measure_text(label, None, fs as u16, 1.0).width;
    draw_text(label, r.0 + (r.2 - tw) / 2.0,
              r.1 + r.3 / 2.0 + fs * 0.36, fs, WHITE);
}

// Layar judul/homescreen (gambar saja; transisi state tetap di
// main). Latar = scene splash yang sama persis (satu fungsi
// draw_splash_scene, jam scene diteruskan dari splash tanpa
// reset): langit/matahari/gunung/desa/laut/logo/hero/Ponggo
// tidak melompat, busa + goyang Ponggo + idle hero tetap hidup
// halus. Menu melayang translusen bingkai ganda emas di atasnya.
pub(crate) fn draw_title(atlas: &SpriteAtlas, s: f32, scene_t: f32,
                         seed: u64, saved: Option<(i32, u64)>,
                         confirm_new: bool) {
    draw_splash_scene(atlas, s, scene_t, false);
    // kredit tipis developer/engine kiri bawah + badge versi kanan bawah
    let dev = "TDS / Rust";
    let dw = measure_text(dev, None, (19.0 * s) as u16, 1.0).width;
    draw_rounded_rectangle(14.0 * s, screen_height() - 40.0 * s, dw + 20.0 * s, 28.0 * s,
        14.0 * s, Color::new(0.05, 0.045, 0.04, 0.90));
    draw_rounded_lines(14.0 * s, screen_height() - 40.0 * s, dw + 20.0 * s, 28.0 * s,
        14.0 * s, 1.2 * s, Color::new(0.92, 0.72, 0.32, 0.65));
    draw_text(dev, 24.0 * s, screen_height() - 19.0 * s, 19.0 * s,
        Color::new(1.0, 0.94, 0.72, 1.0));
    let ver = concat!("v", env!("CARGO_PKG_VERSION"));
    let vw = measure_text(ver, None, (20.0 * s) as u16, 1.0).width;
    draw_rounded_rectangle(screen_width() - vw - 36.0 * s,
        screen_height() - 40.0 * s, vw + 20.0 * s, 28.0 * s,
        14.0 * s, Color::new(0.05, 0.045, 0.04, 0.90));
    draw_rounded_lines(screen_width() - vw - 36.0 * s,
        screen_height() - 40.0 * s, vw + 20.0 * s, 28.0 * s,
        14.0 * s, 1.2 * s, Color::new(0.92, 0.72, 0.32, 0.65));
    draw_text(ver, screen_width() - vw - 26.0 * s,
        screen_height() - 19.0 * s, 20.0 * s,
        Color::new(0.82, 0.90, 1.0, 1.0));
    // Menu masuk halus sesudah splash; scene tidak berubah.
    let enter = splash_ease((scene_t - SPLASH_DUR) / 0.45);
    ui_transform(0.0, (1.0 - enter) * 8.0 * s, 0.25 + 0.75 * enter);
    let lay = title_layout(screen_width(), screen_height(), s);
    let (px, py, pw, ph) = lay.panel;
    ff_panel(px, py, pw, ph, s);
    draw_ui_btn(lay.minus, "-", s, false);
    draw_ui_btn(lay.plus, "+", s, false);
    // label seed di antara stepper dan tombol acak tidak tumpang tindih:
    // seed di kiri-tengah, acak digeser labelnya ke dalam tombol
    let seed_label = format!("Seed {}", seed);
    let slw = measure_text(&seed_label, None, (26.0 * s) as u16, 1.0).width;
    draw_text(&seed_label, px + pw * 0.33 - slw / 2.0, py + 34.0 * s, 26.0 * s,
        Color::new(1.0, 0.96, 0.75, 1.0));
    let hint = "ketuk panel seed untuk keypad angka";
    let hw = measure_text(hint, None, (17.0 * s) as u16, 1.0).width;
    draw_text(hint, (px + pw * 0.33 - hw / 2.0).max(px + 80.0 * s), py + 58.0 * s, 17.0 * s,
        Color::new(0.82, 0.90, 1.0, 1.0));
    draw_ui_btn(lay.random, "Acak", s, false);
    // ada save: Lanjut (utama) + Mulai Baru (konfirmasi timpa);
    // belum ada: Mulai Grinding + Acak + Mulai seperti dulu
    // seed pending beda dari save: tombol utama memakai seed
    // itu (dulu selalu Lanjut = seed pilihan diabaikan)
    let seed_changed = saved.map_or(false, |(_, sd)| sd != seed);
    let (primary_label, new_label) = match (saved, confirm_new) {
        (Some(_), true) => ("Batal", "Ya, Timpa Save"),
        (Some(_), false) if seed_changed =>
            ("Mulai Seed Ini", "Lanjut"),
        (Some(_), false) => ("Lanjut", "Mulai Baru"),
        (None, _) => ("Mulai Grinding", "Acak + Mulai"),
    };
    draw_ui_btn(lay.primary, primary_label, s, true);
    draw_ui_btn(lay.new_game, new_label, s, false);
    let note_owned;
    let note = match (saved, confirm_new) {
        (Some((lvl, sd)), true) => {
            note_owned = format!(
                "Timpa progres Lv{} seed {}? Tidak bisa dibatalkan.", lvl, sd);
            &note_owned
        }
        (Some((lvl, sd)), false) if seed_changed => {
            note_owned = format!(
                "Seed {} dipilih: Mulai Seed Ini menimpa save Lv{} seed {}",
                seed, lvl, sd);
            &note_owned
        }
        (Some((lvl, sd)), false) => {
            note_owned = format!(
                "Save tersimpan: Lv{} seed {} - autosave tiap 15 dtk", lvl, sd);
            &note_owned
        }
        (None, _) => "Belum ada save: mulai grinding, progres tersimpan otomatis",
    };
    // catatan save di baris bawah panel (di dalam, bukan strip
    // terpisah yang bisa ditimpa strip crash); teks panjang
    // dipotong pas lebar panel supaya tidak meluber di aspek sempit
    let mut note_fit = note.to_owned();
    while measure_text(&note_fit, None, (19.0 * s) as u16, 1.0).width
            > pw - 24.0 * s && note_fit.pop().is_some() {}
    let nw = measure_text(&note_fit, None, (19.0 * s) as u16, 1.0).width;
    draw_text(&note_fit, px + (pw - nw) / 2.0, py + 178.0 * s,
        19.0 * s, Color::new(1.0, 0.96, 0.75, 1.0));
    ui_transform_reset();
}

// Keypad angka seed (game-ui-ux: target sentuh besar >=64 unit
// skala, label eksplisit, modal menahan input di bawahnya).
// Rect dipakai bersama gambar + input main, satu sumber kebenaran.
// Urutan tombol: 1-9, C, 0, hapus; lalu Batal / Pakai Seed ini.
pub(crate) struct KeypadLayout {
    pub(crate) keys: [(f32, f32, f32, f32); 12],
    pub(crate) cancel: (f32, f32, f32, f32),
    pub(crate) confirm: (f32, f32, f32, f32),
    pub(crate) panel: (f32, f32, f32, f32),
}
pub(crate) fn keypad_layout(w: f32, h: f32, s: f32) -> KeypadLayout {
    let kw = 108.0 * s;
    let kh = 64.0 * s;
    let gap = 10.0 * s;
    let pw = kw * 3.0 + gap * 4.0;
    let ph = 92.0 * s + (kh + gap) * 4.0 + 74.0 * s;
    let px = (w - pw) / 2.0;
    let py = ((h - ph) / 2.0).max(8.0 * s);
    let mut keys = [(0.0, 0.0, 0.0, 0.0); 12];
    for i in 0..12 {
        let (col, row) = ((i % 3) as f32, (i / 3) as f32);
        keys[i] = (px + gap + col * (kw + gap),
                   py + 92.0 * s + row * (kh + gap), kw, kh);
    }
    let by = py + 92.0 * s + (kh + gap) * 4.0 + 6.0 * s;
    let bw = (pw - gap * 3.0) / 2.0;
    KeypadLayout {
        keys,
        cancel: (px + gap, by, bw, 58.0 * s),
        confirm: (px + gap * 2.0 + bw, by, bw, 58.0 * s),
        panel: (px, py, pw, ph),
    }
}
pub(crate) const KEYPAD_LABELS: [&str; 12] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "C", "0", "\u{232b}",
];
pub(crate) fn draw_keypad(buf: &str, current_seed: u64, s: f32) {
    let lay = keypad_layout(screen_width(), screen_height(), s);
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
        Color::new(0.02, 0.02, 0.02, 0.86));
    let (px, py, pw, ph) = lay.panel;
    ff_panel(px, py, pw, ph, s);
    let title = "Ketik Seed Dunia";
    let tw = measure_text(title, None, (26.0 * s) as u16, 1.0).width;
    draw_text(title, px + (pw - tw) / 2.0, py + 36.0 * s, 26.0 * s, WHITE);
    let shown = if buf.is_empty() {
        format!("Seed sekarang: {}", current_seed)
    } else {
        format!("Seed baru: {}", buf)
    };
    let sw = measure_text(&shown, None, (30.0 * s) as u16, 1.0).width;
    draw_text(&shown, px + (pw - sw) / 2.0, py + 76.0 * s, 30.0 * s,
        Color::new(1.0, 0.96, 0.75, 1.0));
    for (i, r) in lay.keys.iter().enumerate() {
        draw_ui_btn(*r, KEYPAD_LABELS[i], s, false);
    }
    draw_ui_btn(lay.cancel, "Batal", s, false);
    draw_ui_btn(lay.confirm, "Pakai Seed ini", s, true);
}

// Splash pixel AAA saat launch (Codixel + game-feel/game-ui-ux):
// 1) Kartu Developer (0..2.0s): logo TDS saja + Developer muncul-redup perlahan
// 2) Kartu Engine (2.0..3.8s): emblem roda gigi Rust + Game Engine muncul-redup
// 3) Scene Fajar AAA (3.8..5.8s): god-rays + gunung + api unggun + tebasan samurai
//    -> Muse N One + Hero + Ponggo -> lanjut seamless ke Homescreen.
// Bisa dilewati kapan saja setelah 0.25s.
pub(crate) const SPLASH_WORLD_START: f32 = 3.8;
pub(crate) const SPLASH_DUR: f32 = 5.8;
pub(crate) fn splash_done(t: f32) -> bool { t >= SPLASH_DUR }
pub(crate) fn splash_skip(t: f32, pressed: bool) -> bool {
    pressed && t >= 0.25
}
fn splash_ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x).powi(3)
}
pub(crate) fn splash_card_alpha(t: f32, start: f32, dur: f32) -> f32 {
    if !t.is_finite() || !start.is_finite() || !dur.is_finite() || dur <= 0.0 {
        return 0.0;
    }
    let local = t - start;
    if local <= 0.0 || local >= dur { return 0.0; }
    let fade_in = splash_ease(local / 0.70);
    let fade_out = if local > dur - 0.50 {
        1.0 - ((local - (dur - 0.50)) / 0.50).clamp(0.0, 1.0).powi(2)
    } else { 1.0 };
    (fade_in * fade_out).clamp(0.0, 1.0)
}
// kemajuan huruf logo "Muse N One" ke-i: 0 belum, 1 utuh (bertahap kiri->kanan)
pub(crate) fn splash_letter(t: f32, i: usize) -> f32 {
    splash_ease((t - (SPLASH_WORLD_START + 0.55) - i as f32 * 0.048) / 0.28)
}
fn lerp_col(a: Color, b: Color, u: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * u, a.g + (b.g - a.g) * u,
               a.b + (b.b - a.b) * u, a.a + (b.a - a.a) * u)
}
pub(crate) fn homescreen_scene_t(t: f32) -> f32 {
    if t.is_finite() { t.max(SPLASH_DUR) } else { SPLASH_DUR }
}
pub(crate) fn draw_splash(atlas: &SpriteAtlas, s: f32, t: f32) {
    draw_splash_scene(atlas, s, t, true);
}
fn draw_splash_vignette(w: f32, h: f32, s: f32, strength: f32) {
    for k in 0..4 {
        let inset = k as f32 * 12.0 * s;
        let a = strength * (1.0 - k as f32 * 0.24);
        let c = Color::new(0.02, 0.03, 0.08, a);
        draw_rectangle(0.0, inset, w, 12.0 * s, c);
        draw_rectangle(0.0, h - inset - 12.0 * s, w, 12.0 * s, c);
        draw_rectangle(inset, 0.0, 12.0 * s, h, c);
        draw_rectangle(w - inset - 12.0 * s, 0.0, 12.0 * s, h, c);
    }
}
fn draw_splash_star(cx: f32, cy: f32, r: f32, col: Color, a: f32) {
    draw_rectangle(cx - r, cy - 1.5, r * 2.0, 3.0, Color::new(col.r, col.g, col.b, a));
    draw_rectangle(cx - 1.5, cy - r, 3.0, r * 2.0, Color::new(col.r, col.g, col.b, a));
    draw_rectangle(cx - 2.0, cy - 2.0, 4.0, 4.0, Color::new(1.0, 1.0, 1.0, a));
}
fn draw_splash_embers(w: f32, h: f32, s: f32, t: f32, count: u32,
                      base: Color, hi: Color, alpha: f32) {
    for i in 0..count {
        let h0 = hash2(i as i32 * 43, 913);
        let spd = 28.0 + (h0 % 40) as f32;
        let ph = ((h0 >> 6) % 200) as f32 * 0.1;
        let x0 = ((h0 >> 10) % 997) as f32 / 997.0 * w;
        let x = (x0 + (t * 1.9 + ph).sin() * 14.0 * s).rem_euclid(w);
        let y = h - ((t * spd * s + ph * 32.0 * s) % (h + 24.0 * s));
        let tw = 0.35 + 0.65 * (t * 3.1 + ph).sin().abs();
        let c = if i % 3 == 0 { hi } else { base };
        let sz = if i % 4 == 0 { 4.0 * s } else { 2.5 * s };
        draw_rectangle(x, y, sz, sz, Color::new(c.r, c.g, c.b, alpha * tw));
    }
}
fn draw_splash_skip_hint(w: f32, h: f32, s: f32, t: f32) {
    if t < 0.65 { return; }
    let hint = "Ketuk / tombol apa saja untuk lewati";
    let hw = measure_text(hint, None, (18.0 * s) as u16, 1.0).width;
    let blink = (0.45 + 0.35 * (t * 4.0).sin()) * splash_ease((t - 0.65) / 0.45);
    draw_text(hint, (w - hw) / 2.0, h * 0.962, 18.0 * s,
              Color::new(1.0, 0.95, 0.72, blink));
}
fn draw_tds_card(w: f32, h: f32, s: f32, t: f32, skip_hint: bool) {
    for i in 0..8 {
        let f = i as f32 / 8.0;
        draw_rectangle(0.0, h * f, w, h / 8.0 + 1.0,
            Color::new(0.03 + 0.03 * f, 0.04 + 0.04 * f, 0.10 + 0.08 * f, 1.0));
    }
    let a = splash_card_alpha(t, 0.0, 2.0);
    draw_splash_embers(w, h, s, t, 36,
        Color::new(0.92, 0.70, 0.28, 1.0),
        Color::new(1.0, 0.92, 0.58, 1.0), 0.72 * a.max(0.22));
    // Logo hanya "TDS": crest obsidian-crimson-emas ber-bevel
    let bw = 204.0 * s;
    let bh = 96.0 * s;
    let bx = (w - bw) * 0.5;
    let by = h * 0.27;
    draw_rectangle(bx + 4.0 * s, by + 5.0 * s, bw, bh, Color::new(0.02, 0.02, 0.06, 0.75 * a));
    draw_rectangle(bx, by, bw, bh, Color::new(0.08, 0.10, 0.22, a));
    draw_rectangle(bx + 5.0 * s, by + 5.0 * s, bw - 10.0 * s, bh - 10.0 * s,
        Color::new(0.42, 0.09, 0.16, a));
    draw_rectangle(bx + 9.0 * s, by + 9.0 * s, bw - 18.0 * s, bh - 18.0 * s,
        Color::new(0.06, 0.08, 0.18, a));
    draw_rectangle_lines(bx, by, bw, bh, 3.0 * s, Color::new(0.98, 0.84, 0.44, a));
    let logo = "TDS";
    let fs = 64.0 * s;
    let tw = measure_text(logo, None, fs as u16, 1.0).width;
    let tx = (w - tw) * 0.5;
    let ty = by + bh * 0.5 + fs * 0.34;
    draw_text(logo, tx + 3.0 * s, ty + 3.0 * s, fs, Color::new(0.05, 0.06, 0.16, 0.9 * a));
    draw_text(logo, tx, ty, fs, Color::new(1.0, 0.98, 0.92, a));
    draw_splash_star(bx + 12.0 * s, by + 12.0 * s, 9.0 * s,
        Color::new(1.0, 0.92, 0.56, 1.0), a);
    // Garis emas tumbuh perlahan + sublabel Developer
    let gw = 160.0 * s * splash_ease(t / 0.85);
    if gw > 2.0 {
        draw_rectangle(w * 0.5 - gw, by + bh + 22.0 * s, gw * 2.0, 4.0 * s,
            Color::new(0.92, 0.72, 0.30, a));
    }
    let sub = "DEVELOPER";
    let sw = measure_text(sub, None, (22.0 * s) as u16, 1.0).width;
    draw_text(sub, (w - sw) * 0.5, by + bh + 56.0 * s, 22.0 * s,
        Color::new(1.0, 0.92, 0.58, a));
    draw_splash_vignette(w, h, s, 0.24);
    if skip_hint { draw_splash_skip_hint(w, h, s, t); }
}
fn draw_rust_card(w: f32, h: f32, s: f32, t: f32, skip_hint: bool) {
    let local = t - 2.0;
    for i in 0..8 {
        let f = i as f32 / 8.0;
        draw_rectangle(0.0, h * f, w, h / 8.0 + 1.0,
            Color::new(0.06 + 0.06 * f, 0.04 + 0.03 * f, 0.08 + 0.04 * f, 1.0));
    }
    let a = splash_card_alpha(t, 2.0, 1.8);
    draw_splash_embers(w, h, s, t, 42,
        Color::new(0.88, 0.42, 0.16, 1.0),
        Color::new(1.0, 0.82, 0.42, 1.0), 0.78 * a.max(0.22));
    // Emblem roda gigi Rust 8-gigi
    let (cx, cy) = (w * 0.5, h * 0.34);
    for k in 0..8 {
        let ang = k as f32 * std::f32::consts::FRAC_PI_4 + local * 0.22;
        let gx = cx + ang.cos() * 38.0 * s;
        let gy = cy + ang.sin() * 38.0 * s;
        let tc = if k < 4 { Color::new(0.94, 0.52, 0.24, a) }
                 else { Color::new(0.68, 0.26, 0.14, a) };
        draw_rectangle(gx - 8.0 * s, gy - 8.0 * s, 16.0 * s, 16.0 * s, tc);
    }
    pixel_disc(cx, cy, 34.0 * s, Color::new(0.84, 0.38, 0.18, a));
    pixel_disc(cx - 2.0 * s, cy - 2.0 * s, 26.0 * s, Color::new(0.96, 0.58, 0.26, a));
    pixel_disc(cx, cy, 20.0 * s, Color::new(0.10, 0.07, 0.12, a));
    let r_glyph = "R";
    let rfs = 38.0 * s;
    let rw = measure_text(r_glyph, None, rfs as u16, 1.0).width;
    draw_text(r_glyph, cx - rw * 0.5, cy + rfs * 0.34, rfs,
        Color::new(1.0, 0.92, 0.58, a));
    draw_splash_star(cx - 26.0 * s, cy - 26.0 * s, 9.0 * s,
        Color::new(1.0, 0.92, 0.58, 1.0), a);
    let title = "RUST";
    let fs = 54.0 * s;
    let tw = measure_text(title, None, fs as u16, 1.0).width;
    draw_text(title, (w - tw) * 0.5 + 3.0 * s, h * 0.60 + 3.0 * s, fs,
        Color::new(0.08, 0.04, 0.06, 0.9 * a));
    draw_text(title, (w - tw) * 0.5, h * 0.60, fs,
        Color::new(0.98, 0.72, 0.42, a));
    let gw = 140.0 * s * splash_ease(local / 0.75);
    if gw > 2.0 {
        draw_rectangle(w * 0.5 - gw, h * 0.60 + 18.0 * s, gw * 2.0, 4.0 * s,
            Color::new(0.88, 0.42, 0.18, a));
    }
    let sub = "GAME ENGINE";
    let sw = measure_text(sub, None, (22.0 * s) as u16, 1.0).width;
    draw_text(sub, (w - sw) * 0.5, h * 0.60 + 50.0 * s, 22.0 * s,
        Color::new(0.98, 0.92, 0.80, a));
    draw_splash_vignette(w, h, s, 0.24);
    if skip_hint { draw_splash_skip_hint(w, h, s, t); }
}
// Satu scene untuk splash (skip_hint=true) dan homescreen
// (skip_hint=false, seluruh jam scene di-clamp >= frame final):
// transisi seamless dari kartu Rust -> fajar AAA + god-rays -> Homescreen.
fn draw_splash_scene(atlas: &SpriteAtlas, s: f32, t: f32,
                     skip_hint: bool) {
    let (w, h) = (screen_width(), screen_height());
    let t = if skip_hint { t } else { homescreen_scene_t(t) };
    if skip_hint && t < 2.0 {
        draw_tds_card(w, h, s, t, true);
        return;
    }
    if skip_hint && t < SPLASH_WORLD_START {
        draw_rust_card(w, h, s, t, true);
        return;
    }
    let ph = (t - SPLASH_WORLD_START).max(0.0);
    let dawn_raw = splash_ease(ph / 1.05);
    let dawn = (dawn_raw * 8.0).round() / 8.0;
    // langit band hue-shifted fajar AAA: indigo malam -> biru & emas horizon
    for i in 0..10 {
        let f = i as f32 / 10.0;
        let dark = Color::new(0.04 + 0.03 * f, 0.06 + 0.05 * f,
                              0.18 + 0.10 * f, 1.0);
        let lit = Color::new(0.24 + 0.62 * f * f, 0.36 + 0.36 * f,
                             0.78 - 0.16 * f, 1.0);
        draw_rectangle(0.0, h * f, w, h / 10.0 + 1.0,
                       lerp_col(dark, lit, dawn));
    }
    // bintang pixel deterministik, memudar saat fajar
    for i in 0..90u32 {
        let hx = (i.wrapping_mul(2654435761) >> 8) % 1000;
        let hy = (i.wrapping_mul(40503) >> 4) % 1000;
        if (hy as f32 / 1000.0) < dawn * 0.9 { continue; }
        let px = if i % 7 == 0 { 3.0 } else { 2.0 } * s;
        draw_rectangle(hx as f32 / 1000.0 * w,
                       hy as f32 / 1000.0 * h * 0.58, px, px,
                       Color::new(1.0, 0.95, 0.84,
                                  0.9 * (1.0 - dawn * 0.8)));
    }
    // matahari terbit kanan + korona 3-lapis + volumetric god-rays miring
    let (sun_x, sun_y) = (w * 0.85, h * (0.68 - 0.39 * dawn_raw));
    pixel_disc(sun_x, sun_y, 56.0 * s, Color::new(1.0, 0.80, 0.44, 0.18 * dawn));
    pixel_disc(sun_x, sun_y, 38.0 * s, Color::new(1.0, 0.88, 0.56, 0.38));
    pixel_disc(sun_x, sun_y, 24.0 * s, Color::new(1.0, 0.94, 0.72, 0.98));
    if dawn > 0.15 {
        for k in 0..4 {
            let sway = (t * 0.9 + k as f32 * 1.1).sin() * 14.0 * s;
            let tx = sun_x - w * (0.42 - k as f32 * 0.14) + sway;
            let bw = 54.0 * s + (k % 2) as f32 * 22.0 * s;
            draw_triangle(
                vec2(sun_x, sun_y),
                vec2(tx - bw, h * 0.80),
                vec2(tx + bw, h * 0.80),
                Color::new(1.0, 0.90, 0.62, 0.085 * dawn),
            );
        }
    }
    // awan pixel berpendar matahari melayang pelan
    for c in 0..4 {
        let drift = (t * (8.0 + c as f32 * 2.5) * s + c as f32 * 240.0 * s)
            .rem_euclid(w + 220.0 * s) - 110.0 * s;
        let cy = h * (0.14 + (c % 2) as f32 * 0.08);
        let cw = (86.0 + (c % 3) as f32 * 28.0) * s;
        draw_rectangle(drift, cy, cw, 16.0 * s,
            Color::new(0.42 + 0.25 * dawn, 0.48 + 0.22 * dawn, 0.72, 0.55));
        draw_rectangle(drift + 10.0 * s, cy - 6.0 * s, cw * 0.72, 8.0 * s,
            Color::new(0.98, 0.88, 0.68, 0.48 * dawn.max(0.25)));
    }
    // gunung naik bertahap 3 kedalaman (jauh nila + tengah salju + bukit depan)
    let rise = splash_ease(ph / 0.85);
    for (cx, mh, col_f, snow) in [
        (w * 0.18, 152.0, Color::new(0.24, 0.30, 0.50, 0.88), true),
        (w * 0.50, 185.0, Color::new(0.28, 0.36, 0.58, 0.94), true),
        (w * 0.84, 146.0, Color::new(0.24, 0.30, 0.50, 0.88), true),
        (w * 0.33, 108.0, Color::new(0.14, 0.34, 0.28, 0.95), false),
        (w * 0.69, 104.0, Color::new(0.14, 0.34, 0.28, 0.95), false),
    ] {
        let peak = h * 0.82 - mh * s * rise;
        for row in 0..9 {
            let f = row as f32 / 9.0;
            let hw = mh * 1.32 * s * (1.0 - f);
            let y = h * 0.82 - (h * 0.82 - peak) * f;
            let rh = (h * 0.82 - peak) / 9.0 + 1.0;
            draw_rectangle(cx - hw, y - rh, hw * 2.0, rh,
                if snow && row >= 7 { Color::new(0.98, 0.96, 0.90, 0.95) }
                else { col_f });
        }
    }
    // laut selatan + refleksi matahari fajar + busa bergerak, strip rumput desa
    draw_rectangle(0.0, h * 0.88, w, h * 0.12,
                   Color::new(0.08, 0.28, 0.54, 1.0));
    for r in 0..4 {
        let rw = (58.0 - r as f32 * 11.0) * s;
        let off = (t * 5.0 + r as f32).sin() * 4.0 * s;
        draw_rectangle(sun_x - rw * 0.5 + off, h * (0.89 + r as f32 * 0.025),
            rw, 3.0 * s, Color::new(1.0, 0.88, 0.58, (0.55 - r as f32 * 0.1) * dawn));
    }
    let foam = (t * 46.0 * s) % (52.0 * s);
    let mut fx = -52.0 * s + foam;
    while fx < w {
        draw_rectangle(fx, h * 0.915, 22.0 * s, 3.0 * s,
                       Color::new(0.62, 0.88, 0.94, 0.82));
        fx += 52.0 * s;
    }
    draw_rectangle(0.0, h * 0.80, w, h * 0.08,
                   Color::new(0.20, 0.48, 0.24, 1.0));
    draw_rectangle(0.0, h * 0.80, w, 8.0 * s,
                   Color::new(0.36, 0.72, 0.34, 1.0));
    // rumah + pohon + api unggun plaza muncul bertahap
    let hv = splash_ease((ph - 0.15) / 0.6);
    if hv > 0.05 {
        draw_house(w * 0.08, h * 0.86, s * 1.5 * hv, 0, t);
        draw_house(w * 0.74, h * 0.86, s * 1.5 * hv, 2, t);
        draw_tree(w * 0.28, h * 0.86, s * 1.4 * hv, 0, 7, t);
        // api unggun + asap naik hidup
        let (cx_f, cy_f) = (w * 0.35, h * 0.84);
        let fl = 0.85 + 0.20 * (t * 11.0).sin();
        draw_rectangle(cx_f - 10.0 * s, cy_f - 3.0 * s, 20.0 * s, 4.0 * s,
            Color::new(0.32, 0.20, 0.14, hv));
        draw_rectangle(cx_f - 6.0 * s, cy_f - 18.0 * s * fl, 12.0 * s, 16.0 * s * fl,
            Color::new(0.95, 0.42, 0.14, 0.9 * hv));
        draw_rectangle(cx_f - 3.0 * s, cy_f - 12.0 * s * fl, 6.0 * s, 10.0 * s * fl,
            Color::new(1.0, 0.90, 0.44, hv));
        for k in 0..3 {
            let cyc = (t * 0.55 + k as f32 * 0.33).fract();
            let sx = cx_f + (cyc * 6.0 + k as f32).sin() * 5.0 * s;
            let sw = (6.0 + cyc * 9.0) * s;
            draw_rectangle(sx - sw * 0.5, cy_f - (22.0 + cyc * 34.0) * s, sw, 6.0 * s,
                Color::new(0.80, 0.84, 0.90, (0.50 * (1.0 - cyc)) * hv));
        }
    }
    // tebasan samurai diagonal bercahaya menyapu logo
    if (0.45..0.95).contains(&ph) {
        let p = (ph - 0.45) / 0.50;
        let x0 = w * (0.18 + 0.64 * p);
        for i in 0..46 {
            let f = i as f32;
            draw_rectangle(x0 - f * 5.0 * s,
                           h * 0.16 + f * 3.4 * s, 9.0 * s, 5.0 * s,
                if i < 8 { WHITE }
                else { Color::new(0.95, 0.76, 0.32,
                                  1.0 - f / 46.0) });
        }
        draw_splash_star(x0 + 4.0 * s, h * 0.16, 10.0 * s,
            Color::new(1.0, 0.92, 0.56, 1.0), 0.95);
    }
    // logo "Muse N One" per huruf jatuh pop + bayangan dalam
    let title = "Muse N One";
    let fs = 76.0 * s;
    let widths: Vec<f32> = title.chars()
        .map(|c| measure_text(&c.to_string(), None,
                              fs as u16, 1.0).width).collect();
    let total: f32 = widths.iter().sum();
    let mut lx = (w - total) / 2.0;
    for (i, c) in title.chars().enumerate() {
        let p = splash_letter(t, i);
        if p > 0.0 && c != ' ' {
            let drop = (1.0 - p) * -34.0 * s;
            let y = h * 0.28 + drop;
            draw_text(&c.to_string(), lx + 3.0 * s, y + 3.0 * s, fs,
                      Color::new(0.08, 0.12, 0.34, 0.92 * p));
            draw_text(&c.to_string(), lx, y, fs,
                      Color::new(1.0, 1.0, 1.0, p));
        }
        lx += widths[i];
    }
    // garis emas ber-berlian + subjudul
    let bar = splash_ease((ph - 1.05) / 0.4);
    if bar > 0.0 {
        draw_rectangle(w / 2.0 - 190.0 * s * bar, h * 0.28 + 22.0 * s,
                       380.0 * s * bar, 5.0 * s,
                       Color::new(0.95, 0.76, 0.32, 1.0));
        draw_rectangle(w / 2.0 - 5.0 * s, h * 0.28 + 19.0 * s,
                       10.0 * s, 10.0 * s, Color::new(1.0, 0.94, 0.62, 1.0));
    }
    let sub_a = splash_ease((ph - 1.2) / 0.35);
    if sub_a > 0.0 {
        let sub = "Grinding Monster Pixel";
        let sw = measure_text(sub, None, (30.0 * s) as u16, 1.0).width;
        draw_text(sub, (w - sw) / 2.0 + 2.0 * s, h * 0.28 + 64.0 * s, 30.0 * s,
                  Color::new(0.06, 0.09, 0.26, 0.85 * sub_a));
        draw_text(sub, (w - sw) / 2.0, h * 0.28 + 62.0 * s, 30.0 * s,
                  Color::new(1.0, 0.92, 0.55, sub_a));
    }
    // hero pop di tanah desa
    let pop = splash_ease((ph - 1.25) / 0.3);
    if pop > 0.05 {
        draw_hero(atlas, 0, w * 0.46, h * 0.92, s * 2.0 * pop,
            vec2(0.0, 1.0), 0.0, 0.0, -1.0, 0, t, 0.0, 0.0,
            false, true, 1.0, -1.0, -1.0, 0.0,
            vec2(0.0, 0.0), 0.0);
        draw_hero(atlas, 1, w * 0.56, h * 0.92, s * 2.0 * pop,
            vec2(0.0, 1.0), 0.0, 0.0, -1.0, 3, t, 0.0, 0.0,
            false, false, 1.0, -1.0, -1.0, 0.0,
            vec2(0.0, 0.0), 0.0);
    }
    // siluet Ponggo pojok kiri atas
    let pa = splash_ease((ph - 1.4) / 0.4);
    if pa > 0.0 {
        let (cx, cy) = (w * 0.09, h * 0.16);
        pixel_disc(cx, cy, 30.0 * s,
                   Color::new(0.10, 0.08, 0.17, 0.92 * pa));
        for i in 0..5 {
            let sx = cx + (i as f32 - 2.0) * 9.0 * s;
            let sway = (t * 6.0 + i as f32).sin() * 4.0 * s;
            draw_rectangle(sx + sway, cy + 24.0 * s, 5.0 * s,
                           34.0 * s,
                           Color::new(0.59, 0.17, 0.20, 0.9 * pa));
        }
        for dx in [-11.0, 7.0] {
            draw_rectangle(cx + dx * s, cy - 4.0 * s, 7.0 * s,
                           7.0 * s,
                           Color::new(1.0, 0.69, 0.25, pa));
        }
    }
    // bara keemasan hidup sepanjang fajar + homescreen + vignette halus
    draw_splash_embers(w, h, s, t, 28,
        Color::new(0.95, 0.72, 0.28, 1.0),
        Color::new(1.0, 0.94, 0.62, 1.0), 0.62);
    draw_splash_vignette(w, h, s, 0.18);
    if skip_hint && ph < 0.25 {
        draw_rectangle(0.0, 0.0, w, h,
            Color::new(0.06, 0.04, 0.08, 1.0 - ph / 0.25));
    }
    if skip_hint && ph > 1.35 {
        let hint = "Ketuk / tombol apa saja untuk lewati";
        let hw = measure_text(hint, None, (19.0 * s) as u16, 1.0).width;
        let blink = 0.65 + 0.35 * (t * 4.0).sin();
        draw_text(hint, (w - hw) / 2.0, h * 0.965, 19.0 * s,
                  Color::new(1.0, 0.96, 0.75, blink));
    }
}
