// Gambar: rumah, NPC, pohon, hero, panel FF, layar judul, layout tombol.
use crate::*;

pub(crate) fn shadow(cx: f32, gy: f32, rx: f32, s: f32, a: f32) {
    draw_ellipse(cx, gy, rx * s, rx * 0.28 * s, 0.0, Color::new(0.05, 0.1, 0.05, a));
}
pub(crate) fn ff_panel(x: f32, y: f32, w: f32, h: f32, s: f32) {
    for i in 0..8 {
        let f = i as f32 / 8.0;
        draw_rectangle(x, y + h * f, w, h / 8.0 + 1.0,
            Color::new(0.05 + 0.10 * f, 0.10 + 0.18 * f, 0.45 + 0.25 * (1.0 - f), 0.92));
    }
    draw_rectangle_lines(x, y, w, h, 3.0 * s, WHITE);
    draw_rectangle_lines(x + 5.0 * s, y + 5.0 * s, w - 10.0 * s, h - 10.0 * s, 1.5 * s,
        Color::new(0.75, 0.85, 1.0, 0.8));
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
// warga desa: kimono warna beda + penanda kepala beda, bob halus
pub(crate) fn draw_npc(cx: f32, feet_y: f32, s: f32, variant: usize, time: f32) {
    let bob = (time * 2.6 + variant as f32 * 2.1).sin() * 1.4 * s;
    let kimono = [Color::new(0.25, 0.45, 0.75, 1.0), Color::new(0.75, 0.35, 0.40, 1.0),
        Color::new(0.45, 0.35, 0.65, 1.0)][variant % 3];
    let skin = Color::new(0.98, 0.80, 0.64, 1.0);
    shadow(cx, feet_y + 2.0 * s, 13.0, s, 0.28);
    draw_triangle(vec2(cx - 6.0 * s, feet_y - 20.0 * s + bob), vec2(cx + 6.0 * s, feet_y - 20.0 * s + bob),
        vec2(cx + 9.0 * s, feet_y + bob * 0.3), kimono);
    draw_triangle(vec2(cx - 6.0 * s, feet_y - 20.0 * s + bob), vec2(cx + 9.0 * s, feet_y + bob * 0.3),
        vec2(cx - 9.0 * s, feet_y + bob * 0.3), kimono);
    draw_rectangle(cx - 6.5 * s, feet_y - 14.0 * s + bob, 13.0 * s, 3.5 * s,
        Color::new(0.9, 0.85, 0.7, 1.0)); // obi
    for px in [-4.5f32, 0.0, 4.5] { // pola bunga kecil di kimono
        draw_circle(cx + px * s, feet_y - 7.0 * s + bob * 0.5, 1.4 * s,
            Color::new(1.0, 1.0, 1.0, 0.55));
    }
    draw_circle(cx - 4.6 * s, feet_y - 23.4 * s + bob, 1.5 * s, Color::new(0.96, 0.62, 0.62, 0.7));
    draw_circle(cx + 4.6 * s, feet_y - 23.4 * s + bob, 1.5 * s, Color::new(0.96, 0.62, 0.62, 0.7));
    draw_line(cx - 5.0 * s, feet_y - 19.0 * s + bob, cx - 9.0 * s, feet_y - 11.0 * s + bob, 4.5 * s, kimono);
    draw_line(cx + 5.0 * s, feet_y - 19.0 * s + bob, cx + 9.0 * s, feet_y - 11.0 * s + bob, 4.5 * s, kimono);
    draw_circle(cx - 9.0 * s, feet_y - 10.5 * s + bob, 2.2 * s, skin);
    draw_circle(cx + 9.0 * s, feet_y - 10.5 * s + bob, 2.2 * s, skin);
    // kepala + wajah
    draw_rectangle(cx - 6.0 * s, feet_y - 31.0 * s + bob, 12.0 * s, 11.0 * s, skin);
    draw_rectangle(cx - 2.8 * s, feet_y - 26.0 * s + bob, 1.8 * s, 3.2 * s, Color::new(0.1, 0.1, 0.14, 1.0));
    draw_rectangle(cx + 1.2 * s, feet_y - 26.0 * s + bob, 1.8 * s, 3.2 * s, Color::new(0.1, 0.1, 0.14, 1.0));
    draw_rectangle(cx - 1.2 * s, feet_y - 22.6 * s + bob, 2.4 * s, 1.0 * s, Color::new(0.65, 0.35, 0.3, 1.0));
    match variant % 3 {
        0 => { // kakek: rambut putih + janggut
            draw_rectangle(cx - 6.5 * s, feet_y - 33.0 * s + bob, 13.0 * s, 4.0 * s, WHITE);
            draw_triangle(vec2(cx - 4.5 * s, feet_y - 22.0 * s + bob), vec2(cx + 4.5 * s, feet_y - 22.0 * s + bob),
                vec2(cx, feet_y - 13.0 * s + bob), WHITE);
        }
        1 => { // ibu: sanggul + kerudung merah muda
            draw_rectangle(cx - 6.5 * s, feet_y - 33.0 * s + bob, 13.0 * s, 5.0 * s,
                Color::new(0.85, 0.5, 0.55, 1.0));
            draw_circle(cx, feet_y - 35.0 * s + bob, 3.6 * s, Color::new(0.15, 0.12, 0.16, 1.0));
        }
        _ => { // petani: topi jerami
            draw_ellipse(cx, feet_y - 30.0 * s + bob, 11.0 * s, 3.2 * s, 0.0,
                Color::new(0.88, 0.74, 0.42, 1.0));
            draw_ellipse(cx, feet_y - 32.0 * s + bob, 6.0 * s, 3.4 * s, 0.0,
                Color::new(0.80, 0.65, 0.35, 1.0));
        }
    }
}
// pohon/kaktus/pinus per biome, berdetail + bayangan
pub(crate) fn draw_tree(gx: f32, gy: f32, s: f32, biome_i: usize, seed: u32, time: f32) {
    shadow(gx + 16.0 * s, gy + 2.0 * s, 20.0, s, 0.22);
    let sway = (time * 1.4 + seed as f32 * 0.7).sin() * 1.5 * s;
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
                Color::new(1.0, 0.85, 0.45, 1.0));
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


// Karakter chibi tampak atas ala FF: kind 0 = samurai Muse, 1 = miko Hana.
// dir: arah hadap (vektor); walk: fase langkah; speed_f 0..1;
// atk: -1 diam, 0..1 progres ayunan; weapon selalu terlihat di tangan.
// lean: miring badan ke arah gerak/belok (unit lokal di kepala, kaki tetap);
// squash: regang vertikal (+ tinggi, - memipih) dengan lebar berlawanan;
// guard: pose parry, senjata terangkat menangkis di depan badan.
pub(crate) fn draw_hero(kind: usize, cx: f32, feet_y: f32, s: f32, dir: Vec2, walk: f32,
             speed_f: f32, atk: f32, weapon: usize, time: f32,
             lean: f32, squash: f32, guard: bool, shield: bool, combo: u8) {
    let skin = Color::new(0.98, 0.80, 0.64, 1.0);
    let hair = if kind == 0 { Color::new(0.10, 0.09, 0.14, 1.0) } else { Color::new(0.23, 0.13, 0.10, 1.0) };
    let top = if kind == 0 { Color::new(0.15, 0.24, 0.55, 1.0) } else { Color::new(0.97, 0.95, 0.92, 1.0) };
    let top_d = if kind == 0 { Color::new(0.10, 0.16, 0.40, 1.0) } else { Color::new(0.86, 0.83, 0.78, 1.0) };
    let bottom = if kind == 0 { Color::new(0.28, 0.32, 0.48, 1.0) } else { Color::new(0.78, 0.20, 0.24, 1.0) };
    let bottom_d = if kind == 0 { Color::new(0.20, 0.24, 0.38, 1.0) } else { Color::new(0.62, 0.15, 0.19, 1.0) };
    let red = Color::new(0.78, 0.18, 0.20, 1.0);
    let white = Color::new(0.96, 0.95, 0.92, 1.0);
    let steel = Color::new(0.90, 0.93, 0.98, 1.0);
    let wood = Color::new(0.45, 0.30, 0.16, 1.0);
    let back = dir.y < -0.4;
    let flip = if dir.x < -0.2 { -1.0 } else { 1.0 };
    let bob = if speed_f > 0.1 { (walk * 2.0).sin().abs() * -2.0 * speed_f }
        else { (time * 2.4).sin() * 0.9 }; // idle: napas naik-turun
    let sway_x = walk.sin() * 1.7 * speed_f; // badan bergoyang mengikuti langkah
    let widen = 1.0 - squash * 0.55;
    let x = |lx: f32| cx + (flip * lx * widen + sway_x) * s;
    let y = |ly: f32| feet_y - ly * (1.0 + squash) * s;
    // titik dengan lean: makin tinggi dari kaki, makin miring
    let px = |lx: f32, ly: f32| x(lx) + lean * (ly / 44.0) * s;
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
    let swing = walk.sin() * speed_f;
    let swing2 = (walk + std::f32::consts::PI).sin() * speed_f;

    shadow(cx, feet_y + 2.0 * s, 15.0, s, 0.30);
    // kaki + sandal (berayun bergantian)
    let fy1 = (walk.cos() * speed_f).max(0.0) * 3.5;
    let fy2 = ((walk + std::f32::consts::PI).cos() * speed_f).max(0.0) * 3.5;
    ln(-4.0, 12.0 + bob, -4.0 + swing2 * 3.0, fy2 + 2.0, 6.0, bottom_d);
    r(-4.0 + swing2 * 3.0, fy2, 7.5, 2.6, Color::new(0.45, 0.32, 0.18, 1.0));
    ln(4.0, 12.0 + bob, 4.0 + swing * 3.0, fy1 + 2.0, 6.0, bottom);
    r(4.0 + swing * 3.0, fy1, 7.5, 2.6, Color::new(0.45, 0.32, 0.18, 1.0));
    // kaus kaki tabi putih + tali geta merah
    r(-4.0 + swing2 * 3.0, fy2 + 2.4, 5.0, 2.2, white);
    r(4.0 + swing * 3.0, fy1 + 2.4, 5.0, 2.2, white);
    ln(-4.0 + swing2 * 3.0, fy2 + 2.6, -4.0 + swing2 * 3.0, fy2 + 0.6, 1.4, red);
    ln(4.0 + swing * 3.0, fy1 + 2.6, 4.0 + swing * 3.0, fy1 + 0.6, 1.4, red);
    // sarung katana di pinggang kiri (samurai)
    if kind == 0 {
        ln(-6.0, 19.0 + bob, -16.0, 13.0 + bob, 3.6, Color::new(0.08, 0.08, 0.12, 1.0));
        if weapon != 0 {
            ln(-6.0, 19.0 + bob, -1.0, 22.0 + bob, 2.8, Color::new(0.25, 0.15, 0.10, 1.0));
            circ(-6.0, 19.0 + bob, 2.0, Color::new(0.75, 0.60, 0.25, 1.0));
        }
    }
    // lengan kiri berayun berlawanan langkah; idle ikut napas
    let idle_sway = if speed_f <= 0.1 { (time * 2.4).sin() * 0.8 } else { 0.0 };
    // block tameng (Muse+pedang): lengan kiri maju memegang tameng;
    // kombinasi lain guard-nya di senjata/gelembung, lengan biasa
    let (lhx, lhy) = if shield && kind == 0 && weapon == 0 { (7.0, 19.0 + bob) }
        else { (-11.0 + idle_sway, 15.0 + bob + swing * 3.0) };
    ln(-7.0, 26.0 + bob, lhx, lhy + 3.0, 6.5, top_d);
    circ(lhx, lhy, 2.6, skin);
    // hakama / rok hakama melebar
    let sway = swing * 1.6;
    draw_triangle(vec2(px(-8.0, 20.0 + bob), y(20.0 + bob)), vec2(px(8.0, 20.0 + bob), y(20.0 + bob)),
        vec2(px(10.5 + sway, 5.0 + bob * 0.4), y(5.0 + bob * 0.4)), bottom);
    draw_triangle(vec2(px(-8.0, 20.0 + bob), y(20.0 + bob)), vec2(px(10.5 + sway, 5.0 + bob * 0.4), y(5.0 + bob * 0.4)),
        vec2(px(-10.5 + sway, 5.0 + bob * 0.4), y(5.0 + bob * 0.4)), bottom);
    ln(-10.5 + sway, 5.0 + bob * 0.4, 10.5 + sway, 5.0 + bob * 0.4, 2.0, bottom_d);
    // lipatan hakama + lis bawah (detail fase 3, siluet tetap)
    for px in [-6.0f32, -2.0, 2.0, 6.0] {
        ln(px, 19.0 + bob, px * 1.25 + sway, 6.0 + bob * 0.4, 1.6, bottom_d);
    }
    ln(-10.5 + sway, 6.6 + bob * 0.4, 10.5 + sway, 6.6 + bob * 0.4, 1.6,
        if kind == 0 { Color::new(0.75, 0.60, 0.25, 1.0) } else { white });
    // torso + obi + kerah
    r(0.0, 19.0 + bob, 16.0, 11.0, top);
    r(0.0, 19.0 + bob, 17.0, 4.0, red);
    // pola kimono: Muse garis gelombang, Hana bunga sakura kecil
    if !back {
        if kind == 0 {
            for px in [-5.0f32, 0.0, 5.0] {
                circ(px, 26.5 + bob, 1.5, Color::new(0.55, 0.70, 0.95, 0.8));
                circ(px, 24.2 + bob, 1.1, Color::new(0.55, 0.70, 0.95, 0.6));
            }
        } else {
            for px in [-5.0f32, 5.0] {
                circ(px, 26.0 + bob, 1.8, Color::new(0.95, 0.60, 0.68, 0.9));
                circ(px, 26.0 + bob, 0.8, Color::new(0.98, 0.85, 0.4, 1.0));
            }
        }
    }
    circ(0.0, 21.0 + bob, 2.2, Color::new(0.85, 0.68, 0.3, 1.0)); // simpul obi emas
    r(0.0, 28.6 + bob, 17.0, 2.2, top_d); // kerah/bahu bayangan
    if !back {
        ln(-4.0, 30.0 + bob, 0.5, 24.5 + bob, 2.4, if kind == 0 { white } else { red });
        ln(4.0, 30.0 + bob, 0.5, 24.5 + bob, 2.4, if kind == 0 { white } else { red });
    }
    // rambut panjang Hana di punggung/sisi
    if kind == 1 {
        r(-8.5, 14.0 + bob, 4.0, 22.0, hair);
        r(8.5, 14.0 + bob, 4.0, 22.0, hair);
        if back { r(0.0, 12.0 + bob, 15.0, 24.0, hair); }
    }
    // kepala anime besar
    let hy = 30.0 + bob;
    r(0.0, hy, 16.0, 14.0, skin);
    if back {
        r(0.0, hy, 16.5, 14.5, hair); // belakang kepala tertutup rambut
    } else {
        r(0.0, hy + 10.0, 16.5, 5.0, hair);
        r(-7.5, hy + 4.0, 3.0, 9.0, hair);
        r(7.5, hy + 4.0, 3.0, 9.0, hair);
        // mata anime besar + kilau + pipi + mulut
        let look = dir.x.clamp(-1.0, 1.0) * 1.6;
        r(-3.4 + look, hy + 4.0, 2.4, 4.6, Color::new(0.08, 0.08, 0.14, 1.0));
        r(3.4 + look, hy + 4.0, 2.4, 4.6, Color::new(0.08, 0.08, 0.14, 1.0));
        circ(-3.4 + look, hy + 7.8, 0.9, white);
        circ(3.4 + look, hy + 7.8, 0.9, white);
        circ(-5.8, hy + 3.2, 1.7, Color::new(0.96, 0.62, 0.62, 0.75));
        circ(5.8, hy + 3.2, 1.7, Color::new(0.96, 0.62, 0.62, 0.75));
        r(0.0, hy + 1.4, 2.4, 1.0, Color::new(0.65, 0.35, 0.30, 1.0));
        // iris berwarna + bulu mata + alis + hidung (wajah anime detail)
        let iris = if kind == 0 { Color::new(0.15, 0.35, 0.75, 1.0) }
            else { Color::new(0.55, 0.25, 0.45, 1.0) };
        circ(-3.4 + look, hy + 5.6, 1.15, iris);
        circ(3.4 + look, hy + 5.6, 1.15, iris);
        circ(-3.4 + look, hy + 5.6, 0.55, Color::new(0.05, 0.05, 0.1, 1.0));
        circ(3.4 + look, hy + 5.6, 0.55, Color::new(0.05, 0.05, 0.1, 1.0));
        ln(-4.8 + look, hy + 8.8, -2.0 + look, hy + 9.2, 1.5, Color::new(0.08, 0.08, 0.14, 1.0));
        ln(2.0 + look, hy + 9.2, 4.8 + look, hy + 8.8, 1.5, Color::new(0.08, 0.08, 0.14, 1.0));
        ln(-4.6, hy + 10.6, -2.2, hy + 11.0, 1.3, hair);
        ln(2.2, hy + 11.0, 4.6, hy + 10.6, 1.3, hair);
        circ(0.0, hy + 3.4, 0.55, Color::new(0.85, 0.60, 0.45, 1.0));
    }
    if !back { // kilau helai rambut
        let shine = if kind == 0 { Color::new(0.35, 0.38, 0.55, 1.0) }
            else { Color::new(0.55, 0.32, 0.24, 1.0) };
        ln(-6.0, hy + 13.6, -2.0, hy + 14.4, 1.6, shine);
        ln(1.0, hy + 14.4, 5.0, hy + 13.6, 1.6, shine);
    }
    if kind == 0 {
        // topknot + hachimaki berkibar
        ln(-1.0, hy + 14.0, -6.0, hy + 18.5, 4.2, hair);
        circ(-6.5, hy + 19.0, 2.9, hair);
        circ(-2.5, hy + 15.0, 1.6, red);
        r(0.0, hy + 9.2, 16.8, 3.2, red);
        let flutter = (time * 9.0).sin() * 1.6 - speed_f * 4.0;
        ln(-8.0, hy + 10.0, -15.0, hy + 6.0 + flutter, 2.4, red);
        ln(-8.0, hy + 9.0, -14.0, hy + 2.5 + flutter * 1.3, 2.4, red);
    } else {
        // pita rambut besar + jepit emas
        draw_triangle(vec2(px(0.0, hy + 15.0), y(hy + 15.0)), vec2(px(-9.0, hy + 19.0), y(hy + 19.0)),
            vec2(px(-8.0, hy + 11.5), y(hy + 11.5)), red);
        draw_triangle(vec2(px(0.0, hy + 15.0), y(hy + 15.0)), vec2(px(9.0, hy + 19.0), y(hy + 19.0)),
            vec2(px(8.0, hy + 11.5), y(hy + 11.5)), red);
        circ(0.0, hy + 15.0, 2.4, Color::new(0.85, 0.68, 0.3, 1.0));
        r(0.0, hy + 12.5, 16.5, 2.6, hair);
    }
    // tangan kanan memegang senjata (selalu terlihat)
    let p = atk.max(0.0);
    let (mut hx, mut hy2) = (11.0, 17.0 + bob + swing2 * 2.0 + idle_sway * 0.6);
    match weapon {
        0 => { // KATANA: bilah terlihat, mengayun saat menyerang
            // ease ayunan: ancang pelan, tebas cepat, pulih melambat
            let pe = p * p * (3.0 - 2.0 * p);
            // combo 3 tebasan: horizontal -> backhand terbalik -> overhead
            let ang = if guard { -0.9 } // bilah diagonal ke atas menangkis
                else if atk >= 0.0 { match combo {
                    1 => 0.8 - pe * 2.9,
                    2 => -2.7 + pe * 3.1,
                    _ => -2.1 + pe * 2.9,
                } }
                else { 0.7 + swing * 0.08 + idle_sway * 0.05 };
            if guard { hx = 10.0; hy2 = 21.0 + bob; }
            if atk >= 0.0 { hx = 8.0 + ang.cos() * 8.0; hy2 = 24.0 + bob - ang.sin() * 8.0; }
            let (dx, dy) = (ang.cos(), -ang.sin());
            ln(hx - dx * 6.0, hy2 - dy * 6.0, hx, hy2, 3.0, Color::new(0.25, 0.15, 0.10, 1.0));
            circ(hx, hy2, 2.2, Color::new(0.75, 0.60, 0.25, 1.0));
            ln(hx, hy2, hx + dx * 24.0, hy2 + dy * 24.0, 3.2, steel);
            ln(hx, hy2, hx + dx * 24.0, hy2 + dy * 24.0, 1.2, white);
            circ(hx + dx * 2.5, hy2 + dy * 2.5, 2.6, Color::new(0.75, 0.60, 0.25, 1.0)); // tsuba
            for k in 1..4 { // garis hamon di bilah
                circ(hx + dx * (6.0 + k as f32 * 5.0), hy2 + dy * (6.0 + k as f32 * 5.0),
                    0.8, Color::new(0.65, 0.78, 0.95, 1.0));
            }
        }
        1 => { // TOMBAK tegak di tangan, menusuk saat menyerang
            if guard { hx = 12.0; hy2 = 20.0 + bob; } // tombak tegak menangkis
            let ext = if atk >= 0.0 { (p * std::f32::consts::PI).sin() } else { 0.0 };
            if shield && atk < 0.0 {
                // block tombak: gagang melintang diagonal di depan badan
                ln(hx - 16.0, hy2 - 8.0, hx + 15.0, hy2 + 16.0, 3.6, wood);
                draw_triangle(vec2(px(hx + 12.0, hy2 + 12.0), y(hy2 + 12.0)),
                    vec2(px(hx + 18.0, hy2 + 13.0), y(hy2 + 13.0)),
                    vec2(px(hx + 20.0, hy2 + 22.0), y(hy2 + 22.0)), steel);
                circ(hx + 6.0, hy2 + 8.0, 2.4, red); // rumbai
                circ(hx - 2.0, hy2 + 1.0, 1.8, Color::new(0.75, 0.60, 0.25, 1.0));
            } else {
                let (tx, ty) = (hx + 6.0 + ext * 14.0, hy2 + 26.0 - ext * 10.0);
                ln(hx - 3.0, hy2 - 14.0, tx, ty, 3.2, wood);
                draw_triangle(vec2(px(tx - 3.2, ty - 2.0), y(ty - 2.0)), vec2(px(tx + 3.2, ty - 2.0), y(ty - 2.0)),
                    vec2(px(tx + ext * 6.0, ty + 11.0), y(ty + 11.0)), steel);
                circ(hx + 2.0, hy2 + 8.0, 2.4, red); // rumbai
                circ(hx + 0.5, hy2 + 2.0, 1.8, Color::new(0.75, 0.60, 0.25, 1.0)); // cincin gagang
            }
        }
        2 => { // BUSUR di depan badan + tali (+ panah saat menyerang)
            hx = if guard { 14.0 } else { 12.0 };
            hy2 = 22.0 + bob + if guard { 3.0 } else { 0.0 };
            if shield && kind == 0 && atk < 0.0 {
                // block busur: busur terangkat + lengkung penghalang samar
                draw_ellipse_lines(px(hx + 6.0, hy2), y(hy2), 10.0 * s, 19.0 * s,
                    0.0, 2.4 * s, Color::new(0.65, 0.90, 1.0, 0.55));
            }
            let mut prev: Option<Vec2> = None;
            let (mut top, mut bot) = (vec2(0.0, 0.0), vec2(0.0, 0.0));
            for i in 0..=10 {
                let a = -1.15 + i as f32 * 0.23;
                let pt = vec2(hx + a.cos() * 5.0, hy2 + a.sin() * 14.0);
                if i == 0 { bot = pt; }
                if i == 10 { top = pt; }
                if let Some(q) = prev { draw_line(px(q.x, q.y), y(q.y), px(pt.x, pt.y), y(pt.y), 2.6 * s, wood); }
                prev = Some(pt);
            }
            r(hx + 4.6, hy2 - 3.0, 3.4, 6.0, red); // lilitan gagang busur
            let pull = if atk >= 0.0 { 6.0 } else { 0.0 };
            ln(top.x, top.y, hx - pull, hy2, 1.2, white);
            ln(bot.x, bot.y, hx - pull, hy2, 1.2, white);
            if atk >= 0.0 {
                ln(hx - pull, hy2, hx + 15.0, hy2, 2.0, wood);
                draw_triangle(vec2(px(hx + 15.0, hy2 - 2.5), y(hy2 - 2.5)), vec2(px(hx + 15.0, hy2 + 2.5), y(hy2 + 2.5)),
                    vec2(px(hx + 21.0, hy2), y(hy2)), steel);
            }
        }
        _ => { // TONGKAT mage/miko: batang + orb bercahaya (+ pita kertas untuk Hana)
            if atk >= 0.0 || guard { hy2 += 7.0; }
            if guard { hx = 13.0; }
            ln(hx, hy2 - 18.0, hx + 1.5, hy2 + 20.0, 3.2, wood);
            let glow = if atk >= 0.0 { 8.5 } else { 5.5 + (time * 4.0).sin() * 1.0 };
            circ(hx + 1.5, hy2 + 23.0, glow, Color::new(0.7, 0.4, 1.0, 0.35));
            circ(hx + 1.5, hy2 + 23.0, 3.6, PURPLE);
            circ(hx + 1.5, hy2 + 23.0, 1.8, white);
            circ(hx - 2.5, hy2 + 17.0, 1.7, Color::new(0.9, 0.75, 0.35, 1.0)); // lonceng kecil
            circ(hx + 5.5, hy2 + 17.0, 1.7, Color::new(0.9, 0.75, 0.35, 1.0));
            if kind == 1 {
                let fl = (time * 6.0).sin() * 1.5;
                ln(hx + 1.5, hy2 + 19.0, hx + 6.0 + fl, hy2 + 10.0, 2.6, white);
                ln(hx + 1.5, hy2 + 19.0, hx - 3.0 + fl, hy2 + 9.0, 2.6, white);
            }
        }
    }
    if shield && (kind == 1 || weapon == 3) {
        // block sihir/Hana: gelembung cahaya mengelilingi badan, orb tetap
        // terlihat di tangan; berdenyut pelan supaya terbaca sebagai guard
        let pulse = 1.0 + (time * 6.0).sin() * 0.04;
        draw_ellipse(px(2.0, 22.0 + bob), y(22.0 + bob), 21.0 * pulse * s,
            27.0 * pulse * s, 0.0, Color::new(0.70, 0.45, 1.0, 0.16));
        draw_ellipse_lines(px(2.0, 22.0 + bob), y(22.0 + bob), 21.0 * pulse * s,
            27.0 * pulse * s, 0.0, 2.6 * s, Color::new(0.82, 0.62, 1.0, 0.85));
        draw_ellipse_lines(px(2.0, 22.0 + bob), y(22.0 + bob), 17.0 * pulse * s,
            23.0 * pulse * s, 0.0, 1.6 * s, Color::new(1.0, 1.0, 1.0, 0.55));
    }
    if shield && kind == 0 && weapon == 0 {
        // tameng samurai di lengan kiri, di depan torso: muka baja biru,
        // rim emas, boss tengah, garis emblem merah -- siluet terbaca
        let (shx, shy) = (13.0, 22.0 + bob);
        draw_ellipse(px(shx, shy), y(shy), 8.5 * s, 12.5 * s, 0.0,
            Color::new(0.16, 0.24, 0.48, 1.0));
        draw_ellipse_lines(px(shx, shy), y(shy), 8.5 * s, 12.5 * s, 0.0,
            2.6 * s, Color::new(0.85, 0.68, 0.30, 1.0));
        draw_ellipse_lines(px(shx, shy), y(shy), 6.2 * s, 10.0 * s, 0.0,
            1.6 * s, Color::new(0.55, 0.68, 0.92, 1.0));
        ln(shx, shy + 9.0, shx, shy - 9.0, 2.4, red);
        circ(shx, shy, 3.0, Color::new(0.85, 0.68, 0.30, 1.0));
        circ(shx, shy, 1.5, steel);
        circ(lhx, lhy, 2.6, skin); // tangan kiri di balik tameng
    }
    // lengan kanan di atas gagang
    ln(7.0, 26.0 + bob, hx, hy2 + 2.0, 6.5, top);
    circ(hx, hy2, 2.6, skin);
}

// Layout tombol sentuh + joystick (posisi terverifikasi di HP: jangan
// geser tanpa cek perangkat). Kidal mencerminkan sumbu x.
pub(crate) fn button_layout(view_w: f32, s: f32, oy: f32, btn_scale: f32,
                            mirror: bool)
    -> ([(f32, f32); 7], [f32; 7], Vec2, f32) {
    let btn_r = [46.0f32, 46.0, 62.0, 56.0, 46.0, 50.0, 46.0].map(|r| r * btn_scale);
    let mut btns = [
        (view_w * s - 105.0 * s, oy + VIEW_H * s - 248.0 * s),
        (view_w * s - 242.0 * s, oy + VIEW_H * s - 208.0 * s),
        (view_w * s - 110.0 * s, oy + VIEW_H * s - 108.0 * s),
        (view_w * s - 238.0 * s, oy + VIEW_H * s - 82.0 * s),
        // Bantu (perintah pendamping) di atas Senjata: tidak menggeser
        // tombol lama yang sudah lolos tes HP, jauh dari pill/panel quest
        (view_w * s - 105.0 * s, oy + VIEW_H * s - 348.0 * s),
        // Parry sejajar Serang di kolom ketiga (jempol tinggal geser),
        // Skill di atasnya; tombol lama tidak ada yang bergeser
        (view_w * s - 365.0 * s, oy + VIEW_H * s - 108.0 * s),
        (view_w * s - 365.0 * s, oy + VIEW_H * s - 222.0 * s),
    ];
    let mut joy_home = vec2(132.0 * s, oy + VIEW_H * s - 132.0 * s);
    if mirror { // layout kidal: joystick kanan, tombol kiri
        for b in btns.iter_mut() { b.0 = view_w * s - b.0; }
        joy_home.x = view_w * s - joy_home.x;
    }
    let joy_r = 80.0 * s * btn_scale;
    (btns, btn_r, joy_home, joy_r)
}

// Layar judul (gambar saja; transisi state tetap di main).
pub(crate) fn draw_title(s: f32, time: f32, has_save: bool) {
    for i in 0..10 {
        let f = i as f32 / 10.0;
        draw_rectangle(0.0, screen_height() * f, screen_width(), screen_height() / 10.0 + 1.0,
            Color::new(0.30 + 0.55 * f, 0.42 + 0.25 * f, 0.85 - 0.25 * f, 1.0));
    }
    draw_circle(screen_width() * 0.78, screen_height() * 0.24, 46.0 * s,
        Color::new(1.0, 0.85, 0.5, 0.35));
    draw_circle(screen_width() * 0.78, screen_height() * 0.24, 30.0 * s,
        Color::new(1.0, 0.90, 0.62, 1.0));
    for i in 0..4 {
        let hx = screen_width() * (i as f32 / 3.0);
        draw_triangle(vec2(hx - 260.0 * s, screen_height() * 0.82),
            vec2(hx + 260.0 * s, screen_height() * 0.82),
            vec2(hx, screen_height() * 0.82 - 210.0 * s), Color::new(0.32, 0.42, 0.62, 0.8));
        draw_triangle(vec2(hx - 42.0 * s, screen_height() * 0.82 - 168.0 * s),
            vec2(hx + 42.0 * s, screen_height() * 0.82 - 168.0 * s),
            vec2(hx, screen_height() * 0.82 - 210.0 * s), WHITE);
    }
    draw_rectangle(0.0, screen_height() * 0.80, screen_width(), screen_height() * 0.20,
        Color::new(0.24, 0.58, 0.26, 1.0));
    draw_rectangle(0.0, screen_height() * 0.80, screen_width(), 8.0 * s,
        Color::new(0.38, 0.78, 0.34, 1.0));
    draw_house(screen_width() * 0.08, screen_height() * 0.86, s * 1.5, 0, time);
    draw_house(screen_width() * 0.74, screen_height() * 0.86, s * 1.5, 2, time);
    draw_tree(screen_width() * 0.30, screen_height() * 0.86, s * 1.4, 0, 7, time);
    draw_hero(0, screen_width() * 0.46, screen_height() * 0.92, s * 2.0,
        vec2(0.0, 1.0), 0.0, 0.0, -1.0, 0, time, 0.0, 0.0, false, false, 0);
    draw_hero(1, screen_width() * 0.56, screen_height() * 0.92, s * 2.0,
        vec2(0.0, 1.0), 0.0, 0.0, -1.0, 3, time, 0.0, 0.0, false, false, 0);
    let title = "Muse N One";
    let tw = measure_text(title, None, (76.0 * s) as u16, 1.0).width;
    draw_text(title, (screen_width() - tw) / 2.0 + 3.0 * s, screen_height() * 0.30 + 3.0 * s,
        76.0 * s, Color::new(0.1, 0.15, 0.4, 0.9));
    draw_text(title, (screen_width() - tw) / 2.0, screen_height() * 0.30, 76.0 * s, WHITE);
    let sub = "Perjalanan Belajar Kehidupan";
    let sw2 = measure_text(sub, None, (30.0 * s) as u16, 1.0).width;
    draw_text(sub, (screen_width() - sw2) / 2.0, screen_height() * 0.30 + 50.0 * s, 30.0 * s,
        Color::new(1.0, 0.92, 0.55, 1.0));
    if (time * 2.0) as i32 % 2 == 0 {
        let hint = if has_save { "Ketuk untuk lanjut" } else { "Ketuk untuk mulai" };
        let hw = measure_text(hint, None, (26.0 * s) as u16, 1.0).width;
        draw_text(hint, (screen_width() - hw) / 2.0, screen_height() * 0.97, 26.0 * s, WHITE);
    }
}
