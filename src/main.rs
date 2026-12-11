pub(crate) use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
pub(crate) use macroquad::prelude::*;
pub(crate) use std::collections::{HashSet, VecDeque};

// Muse N One — JRPG pixel top-down ala Final Fantasy I-VI, sentuhan HD-2D.
// Dua karakter bergantian dimainkan; yang tidak aktif mengikuti (party ala FF).
// Struktur: content (cerita) | combat (aturan tempur murni) | world
// (tile/biome/memancing) | save | audio (sintesis) | draw (gambar/layout).
// main.rs = Game (state) + Frame (input/layout per frame) + sistem
// begin_frame (input+timer) -> update -> draw; aturan murni di modul.
mod audio;
mod combat;
mod content;
mod draw;
mod save;
mod world;
pub(crate) use audio::*;
pub(crate) use combat::*;
pub(crate) use content::*;
pub(crate) use draw::*;
pub(crate) use save::*;
pub(crate) use world::*;

const T: f32 = 32.0;
const VIEW_W: f32 = 25.0 * T;
const VIEW_H: f32 = 18.0 * T;

#[derive(PartialEq, Clone, Copy)]
enum State { Title, Story, Play, Talk }

// State permainan utuh dalam satu struct (bukan puluhan variabel lepas
// di loop): field dikelompokkan per sistem, tanpa lapisan abstraksi
// tambahan -- update/draw mengakses field langsung (borrow per-field).
struct Game {
    // dunia: lubang galian + entitas urut gambar
    edits: HashSet<(i32, i32)>,
    items: Vec<(f32, u8, i32, i32)>,
    // pemain: dua hero, pemimpin, gerak, kamera, joystick
    hero_pos: [Vec2; 2],
    hero_dir: [Vec2; 2],
    hero_walk: [f32; 2],
    leader: usize,
    vel: Vec2,
    trail: VecDeque<Vec2>,
    follower_speed: f32,
    follower_vel: Vec2,
    cam: Vec2,
    joy_id: Option<u64>,
    joy_origin: Vec2,
    joy_pos: Vec2,
    lean: [f32; 2],
    squash: [f32; 2],
    squash_v: [f32; 2],
    step_acc: f32,
    // cerita/progres: state, bab, senjata, HP, bahan, memancing, NPC
    state: State,
    chapter: usize,
    line: usize,
    weapon: usize,
    hp: i32,
    invuln: f32,
    kills: i32,
    bahan: i32,
    ikan: i32,
    fish_state: FishState,
    fish_t: f32,
    bobber: Vec2,
    talk_npc: usize,
    talk_line: usize,
    autosave_t: f32,
    has_save: bool,
    // musuh + proyektil + efek
    slimes: Vec<Slime>,
    projs: Vec<Proj>,
    particles: Vec<Particle>,
    rings: Vec<(Vec2, f32, Color)>,
    spawn_timer: f32,
    // tempur: cooldown, buffer, banner, trauma, hit-stop, gate
    cooldown: f32,
    slash: f32,
    slash_dur: f32,
    atk_buf: f32,
    banner: String,
    banner_timer: f32,
    trauma: f32,
    hit_stop: f32,
    atk_gate: bool,
    cue_cd: f32,
    contact_cue_cd: f32,
    // pendamping ala Atreus: tembakan, volley perintah, seruan
    comp_cd: f32,
    cmd_cd: f32,
    comp_atk: f32,
    volley: i32,
    volley_t: f32,
    callout: String,
    callout_t: f32,
    callout_cd: f32,
    low_hp_warned: bool,
    // parry/block/stamina/combo/skill
    parry_t: f32,
    parry_cd: f32,
    counter_t: f32,
    parry_fx_t: f32,
    counter_swing: bool,
    block_armed: bool,
    blocking: bool,
    block_hit: bool,
    prev_parry_held: bool,
    block_held_t: f32,
    block_recover: f32,
    stamina: f32,
    stamina_idle: f32,
    guard_break_t: f32,
    combo_step: u8,
    swing_step: u8,
    combo_t: f32,
    skill_cd: [f32; 4],
    skill_buf: f32,
    // pengaturan kontrol + audio + cache teks statis
    mirror: bool,
    btn_scale: f32,
    sounds: Vec<Option<Sound>>,
    pill_cache: Option<(bool, i32, i32, [String; 2], [f32; 2])>,
    wrap_cache: Option<((bool, usize, usize, usize, usize, i32, i32), Vec<String>)>,
}

// Data per-frame hasil input/layout: dihitung sekali di begin_frame,
// dipakai update lalu draw (tidak disimpan antar-frame).
struct Frame {
    dt: f32,
    time: f32,
    s: f32,
    view_w: f32,
    oy: f32,
    btns: [(f32, f32); 7],
    btn_r: [f32; 7],
    joy_home: Vec2,
    joy_r: f32,
    labels: [&'static str; 7],
    pills: [(f32, f32); 2],
    pill_y: f32,
    pill_h: f32,
    held: [bool; 7],
    pressed: [bool; 7],
    joy: Vec2,
    advance: bool,
    parry_edge: bool,
    near_npc: Option<usize>,
    near_water: bool,
}

impl Game {
    async fn new() -> Game {
        let edits: HashSet<(i32, i32)> = HashSet::new(); // tile lubang galian
        // dua karakter: posisi, arah hadap, fase jalan; leader yang dikendalikan
        let mut hero_pos = [vec2(5.0 * T, 2.0 * T), vec2(4.0 * T, 2.0 * T)];
        let hero_dir = [vec2(0.0, 1.0), vec2(0.0, 1.0)];
        let hero_walk = [0.0f32, 0.0];
        let mut leader = 0usize;
        let vel = vec2(0.0, 0.0);
        let trail: VecDeque<Vec2> = VecDeque::new();
        let follower_speed = 0.0f32;
        let mut cam = hero_pos[0] - vec2(VIEW_W, VIEW_H) / 2.0;
        let joy_id: Option<u64> = None;
        let (joy_origin, joy_pos) = (vec2(0.0, 0.0), vec2(0.0, 0.0));

        let state = State::Title;
        let (mut chapter, line) = (0usize, 0usize);
        let mut weapon = 0usize;
        let (mut hp, invuln) = (10i32, 0.0f32);
        let (mut kills, mut bahan, mut ikan) = (0i32, 0i32, 0i32);
        let fish_state = FishState::Idle;
        let (fish_t, bobber) = (0.0f32, vec2(0.0, 0.0));
        let (talk_npc, talk_line) = (0usize, 0usize);
        let autosave_t = 15.0f32;
        let slimes: Vec<Slime> = Vec::new();
        let projs: Vec<Proj> = Vec::new();
        let particles: Vec<Particle> = Vec::new();
        let items: Vec<(f32, u8, i32, i32)> = Vec::new();
        let (spawn_timer, cooldown, slash, atk_buf) = (1.0f32, 0.0f32, 0.0f32, 0.0f32);
        let (banner, banner_timer) = (String::new(), 0.0f32);
        let trauma = 0.0f32;
        let hit_stop = 0.0f32;
        // gate serangan-tahan: input yang sudah menempel sejak dialog tidak
        // boleh langsung menyerang saat Play mulai; lepas dulu baru aktif lagi
        let atk_gate = false;
        // AI pendamping ala Atreus: tembakan bantuan otomatis + perintah volley
        // (tombol Bantu) + seruan peringatan. Pendamping tidak punya HP/tidak
        // bisa mati; kalau dikeroyok dia mundur ke belakang pemain.
        let (comp_cd, cmd_cd, comp_atk) = (1.0f32, 0.0f32, 0.0f32);
        let (volley, volley_t) = (0i32, 0.0f32);
        let (callout, callout_t, callout_cd) = (String::new(), 0.0f32, 0.0f32);
        let low_hp_warned = false;
        // rebinding sentuh (gamedev-input-systems): layout kidal + ukuran tombol,
        // kini tersimpan permanen bersama progres (fase 3).
        let (mut mirror, mut btn_scale) = (false, 1.0f32);
        // karakter: lean/squash per hero + pegas squash; parry + counter; skill
        let (lean, squash, squash_v) = ([0.0f32; 2], [0.0f32; 2], [0.0f32; 2]);
        let follower_vel = vec2(0.0, 0.0);
        let step_acc = 0.0f32; // jarak langkah untuk debu kaki
        let (parry_t, parry_cd, counter_t) = (0.0f32, 0.0f32, 0.0f32);
        let (parry_fx_t, counter_swing) = (0.0f32, false);
        // block semua kombinasi (tahan Parry) + combo pedang 3 hit;
        // stamina + guard break (transien, tidak masuk save)
        let (block_armed, blocking, block_hit) = (false, false, false);
        let prev_parry_held = false; // tepi naik tombol Parry (geser jempol masuk)
        let (block_held_t, block_recover) = (0.0f32, 0.0f32);
        let (stamina, stamina_idle, guard_break_t) =
            (STAMINA_MAX, STAMINA_DELAY, 0.0f32);
        let (combo_step, swing_step) = (0u8, 0u8);
        let (combo_t, slash_dur) = (0.0f32, 0.16f32);
        let cue_cd = 0.0f32; // throttle denting penanda parry antar musuh
        let contact_cue_cd = 0.0f32; // throttle peringatan kontak antar musuh
        let skill_cd = [0.0f32; 4];
        let skill_buf = 0.0f32; // buffer tekan Skill (termasuk saat block)
        let rings: Vec<(Vec2, f32, Color)> = Vec::new(); // cincin efek parry/skill
        let sounds = load_sfx().await;
        if let Some(Some(amb)) = sounds.get(SND_AMBIENT) {
            play_sound(amb, PlaySoundParams { looped: true, volume: 0.16 });
        }
        // muat progres tersimpan (korup/tidak ada -> permainan segar, tidak crash)
        let mut has_save = false;
        if let Some(d) = save_path().and_then(|p| save_read(&p)) {
            // save hanya pernah ditulis setelah masuk Play, jadi keberadaannya
            // saja berarti ada progres/pengaturan yang layak dilanjutkan --
            // termasuk bab 0 tanpa kill (ikan/bahan/pengaturan tetap tersimpan)
            has_save = true;
            chapter = d.chapter;
            kills = d.kills;
            hp = d.hp;
            bahan = d.bahan;
            ikan = d.ikan;
            weapon = d.weapon;
            leader = d.leader;
            mirror = d.mirror;
            btn_scale = d.btn_scale;
            if !blocked(d.pos) {
                hero_pos[leader] = d.pos;
                hero_pos[1 - leader] = d.pos - vec2(42.0, 0.0);
                if blocked(hero_pos[1 - leader]) { hero_pos[1 - leader] = d.pos; }
                cam = hero_pos[leader] - vec2(VIEW_W, VIEW_H) / 2.0;
            }
        }
        // cache teks statis antar-frame: label pill + hasil wrap dialog hanya
        // berubah saat pengaturan/baris/lebar layar berubah, bukan tiap frame
        let pill_cache: Option<(bool, i32, i32, [String; 2], [f32; 2])> = None;
        let wrap_cache: Option<((bool, usize, usize, usize, usize, i32, i32), Vec<String>)> = None;

        Game { edits, items, hero_pos, hero_dir, hero_walk, leader, vel, trail, follower_speed, follower_vel, cam, joy_id, joy_origin, joy_pos, lean, squash, squash_v, step_acc, state, chapter, line, weapon, hp, invuln, kills, bahan, ikan, fish_state, fish_t, bobber, talk_npc, talk_line, autosave_t, has_save, slimes, projs, particles, rings, spawn_timer, cooldown, slash, slash_dur, atk_buf, banner, banner_timer, trauma, hit_stop, atk_gate, cue_cd, contact_cue_cd, comp_cd, cmd_cd, comp_atk, volley, volley_t, callout, callout_t, callout_cd, low_hp_warned, parry_t, parry_cd, counter_t, parry_fx_t, counter_swing, block_armed, blocking, block_hit, prev_parry_held, block_held_t, block_recover, stamina, stamina_idle, guard_break_t, combo_step, swing_step, combo_t, skill_cd, skill_buf, mirror, btn_scale, sounds, pill_cache, wrap_cache }
    }

    fn save_now(&self) {
        if let Some(p) = save_path() {
            save_write(&p, &SaveData { chapter: self.chapter,
                kills: self.kills, hp: self.hp, bahan: self.bahan,
                ikan: self.ikan, weapon: self.weapon, leader: self.leader,
                mirror: self.mirror, btn_scale: self.btn_scale,
                pos: self.hero_pos[self.leader] });
        }
    }

    // satu frame: input+timer -> (Title) -> update -> draw
    async fn frame(&mut self) {
        let fr = self.begin_frame();
        if self.state == State::Title {
            draw_title(fr.s, fr.time, self.has_save);
            if fr.advance {
                play_sfx(&self.sounds, SND_BLIP, 0.8);
                if self.has_save {
                    self.state = State::Play;
                    self.atk_gate = true;
                    self.banner = format!("Progres dimuat: Bab {}. Selamat datang kembali!", self.chapter + 1);
                    self.banner_timer = 2.6;
                } else {
                    self.state = State::Story; self.chapter = 0; self.line = 0;
                }
            }
            next_frame().await;
            return;
        }
        self.update(&fr);
        self.draw(&fr);
        next_frame().await;
    }

    // input sentuh/keyboard + layout tombol/pill + timer global
    // (berkurang di semua state, termasuk Title: urutan lama dipertahankan)
    fn begin_frame(&mut self) -> Frame {
        let raw_dt = get_frame_time().min(0.05);
        let dt = hit_stop_step(&mut self.hit_stop, raw_dt);
        let time = get_time() as f32;
        let s = (screen_height() / VIEW_H).min(screen_width() / 640.0);
        let view_w = screen_width() / s;
        let oy = (screen_height() - VIEW_H * s) / 2.0;

        // kontrol sentuh multi-touch: joystick analog kiri + tombol kanan,
        // tiap sentuhan dilacak per id (bergerak sambil menyerang bisa)
        // Senjata, Gali, Serang, Karakter, Bantu, Parry, Skill
        let (btns, btn_r, joy_home, joy_r) =
            button_layout(view_w, s, oy, self.btn_scale, self.mirror);
        // konteks tombol tengah: Bicara dekat warga, Pancing/Tarik dekat air
        let near_npc = NPCS.iter().position(|&(nx, ny)| {
            (vec2(nx as f32 * T + 16.0, ny as f32 * T + 16.0) - self.hero_pos[self.leader]).length() < 68.0
        });
        let near_water = {
            let (cx, cy) = ((self.hero_pos[self.leader].x / T).floor() as i32,
                            (self.hero_pos[self.leader].y / T).floor() as i32);
            (-3..=3).any(|dy| (-3..=3).any(|dx| is_water(cx + dx, cy + dy)
                && (vec2((cx + dx) as f32 * T + 16.0, (cy + dy) as f32 * T + 16.0)
                    - self.hero_pos[self.leader]).length() < 110.0))
        };
        let mut labels = ["Senjata", "Gali", "Serang", "Karakter", "Bantu", "Parry", "Skill"];
        if self.fish_state != FishState::Idle { labels[1] = "Tarik!"; }
        else if near_npc.is_some() { labels[1] = "Bicara"; }
        else if near_water { labels[1] = "Pancing"; }
        // dua pill pengaturan kontrol di tengah atas (hanya saat Play)
        let pill_key = (self.mirror, (self.btn_scale * 100.0) as i32, (s * 1000.0) as i32);
        if self.pill_cache.as_ref().map_or(true, |c| (c.0, c.1, c.2) != pill_key) {
            let labels = [
                format!("Kidal: {}", if self.mirror { "Nyala" } else { "Mati" }),
                format!("Tombol: {}", if self.btn_scale < 0.95 { "Kecil" }
                    else if self.btn_scale > 1.05 { "Besar" } else { "Sedang" }),
            ];
            let widths = labels.iter()
                .map(|l| measure_text(l, None, (19.0 * s) as u16, 1.0).width + 30.0 * s)
                .collect::<Vec<f32>>();
            self.pill_cache = Some((pill_key.0, pill_key.1, pill_key.2, labels,
                [widths[0], widths[1]]));
        }
        let pill_w = &self.pill_cache.as_ref().unwrap().4;
        let pill_y = oy + 12.0 * s;
        let pill_h = 36.0 * s;
        let pill_x = (view_w * s - pill_w[0] - pill_w[1] - 12.0 * s) / 2.0;
        let pills = [(pill_x, pill_w[0]), (pill_x + pill_w[0] + 12.0 * s, pill_w[1])];
        let pill_at = |p: Vec2| -> Option<usize> {
            (0..2).find(|&i| self.state == State::Play
                && p.x >= pills[i].0 && p.x <= pills[i].0 + pills[i].1
                && p.y >= pill_y && p.y <= pill_y + pill_h)
        };
        let in_btn = |i: usize, p: Vec2| (p - vec2(btns[i].0, btns[i].1)).length() < btn_r[i] * s * 1.15;
        let (mut held, mut pressed) = ([false; 7], [false; 7]);
        let mut tap = false;
        let mut pill_tap: Option<usize> = None;
        if is_mouse_button_pressed(MouseButton::Left) {
            pill_tap = pill_at(vec2(mouse_position().0, mouse_position().1));
        }
        for t in touches() {
            let p = t.position;
            let ended = t.phase == TouchPhase::Ended || t.phase == TouchPhase::Cancelled;
            if t.phase == TouchPhase::Started {
                tap = true;
                if let Some(i) = pill_at(p) { pill_tap = Some(i); }
                let joy_zone = if self.mirror {
                    p.x > view_w * s * 0.55
                } else {
                    p.x < view_w * s * 0.45
                };
                // cek pill per-sentuhan: jari lain yang mengetuk pill di frame
                // yang sama tidak boleh menggagalkan mulai joystick jari ini
                if self.joy_id.is_none() && self.state == State::Play && pill_at(p).is_none()
                    && joy_zone && p.y > oy + VIEW_H * s * 0.28
                    && !(0..7).any(|i| in_btn(i, p)) {
                    self.joy_id = Some(t.id);
                    self.joy_origin = p;
                    self.joy_pos = p;
                }
            }
            if Some(t.id) == self.joy_id {
                if ended { self.joy_id = None; } else { self.joy_pos = p; }
            } else {
                for i in 0..7 {
                    if in_btn(i, p) {
                        if t.phase == TouchPhase::Started { pressed[i] = true; }
                        if !ended { held[i] = true; }
                    }
                }
            }
        }
        // jempol yang bergeser masuk ke tombol Parry (sentuhan mulai di
        // tombol lain) tetap dihitung menekan; prev diperbarui tiap frame
        // di semua self.state supaya jari penutup dialog tidak bocor jadi parry
        let parry_edge = held[5] && !self.prev_parry_held;
        self.prev_parry_held = held[5];
        let mut joy = vec2(0.0, 0.0);
        if self.joy_id.is_some() {
            let d = (self.joy_pos - self.joy_origin) / joy_r;
            let len = d.length();
            if len > 0.12 {
                joy = d / len.max(1.0) * ((len.min(1.0) - 0.12) / 0.88);
                joy *= joy.length().powf(0.25);
            }
        }
        let advance = tap || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter);
        // self.trauma meluruh pakai waktu nyata supaya shake tidak membeku di hit-stop
        self.trauma = (self.trauma - raw_dt * 1.6).max(0.0);
        // self.cooldown/pose/buffer berkurang di semua self.state (pakai dt: tetap
        // membeku saat hit-stop) supaya tidak bocor melewati dialog cerita;
        // self.invuln + self.banner sengaja hanya di Play (perlindungan pasca-dialog
        // dan self.banner pelajaran tidak hilang selama dialog)
        self.cooldown = (self.cooldown - dt).max(0.0);
        self.slash = (self.slash - dt).max(0.0);
        self.atk_buf = (self.atk_buf - dt).max(0.0);
        self.comp_cd = (self.comp_cd - dt).max(0.0);
        self.cmd_cd = (self.cmd_cd - dt).max(0.0);
        self.comp_atk = (self.comp_atk - dt).max(0.0);
        self.parry_t = (self.parry_t - dt).max(0.0);
        self.parry_cd = (self.parry_cd - dt).max(0.0);
        self.block_recover = (self.block_recover - dt).max(0.0);
        self.guard_break_t = (self.guard_break_t - dt).max(0.0);
        self.stamina_idle += dt;
        self.combo_t = (self.combo_t - dt).max(0.0);
        self.counter_t = (self.counter_t - dt).max(0.0);
        self.parry_fx_t = (self.parry_fx_t - raw_dt).max(0.0); // flash pakai waktu nyata
        self.cue_cd = (self.cue_cd - dt).max(0.0);
        self.contact_cue_cd = (self.contact_cue_cd - dt).max(0.0);
        for cd in self.skill_cd.iter_mut() { *cd = (*cd - dt).max(0.0); }
        self.skill_buf = skill_buffer_step(self.skill_buf, dt, false);
        for ring in self.rings.iter_mut() { ring.1 += raw_dt; }
        self.rings.retain(|ring| ring.1 < 0.38);
        match pill_tap {
            Some(0) => { self.mirror = !self.mirror; self.joy_id = None; self.save_now(); }
            Some(_) => {
                self.btn_scale = if self.btn_scale < 0.95 { 1.0 }
                    else if self.btn_scale > 1.05 { 0.85 } else { 1.18 };
                self.save_now();
            }
            None => {}
        }

        Frame { dt, time, s, view_w, oy, btns, btn_r, joy_home,
            joy_r, labels, pills, pill_y, pill_h, held, pressed, joy,
            advance, parry_edge, near_npc, near_water }
    }

    // update: cerita/dialog, gerak, pendamping, tempur, AI slime,
    // memancing/gali, partikel, kamera. Tanpa menggambar.
    fn update(&mut self, fr: &Frame) {
        let was_play = self.state == State::Play;
        if self.state == State::Story && fr.advance {
            play_sfx(&self.sounds, SND_BLIP, 0.7);
            self.line += 1;
            if self.line >= CHAPTERS[self.chapter].len() { self.state = State::Play; self.atk_gate = true; }
        }
        if self.state == State::Talk && fr.advance {
            play_sfx(&self.sounds, SND_BLIP, 0.7);
            self.talk_line += 1;
            if self.talk_line >= npc_lines(self.talk_npc, self.chapter).len() {
                self.state = State::Play;
                self.atk_gate = true;
            }
        }

        if was_play {
            self.invuln = (self.invuln - fr.dt).max(0.0);
            self.banner_timer = (self.banner_timer - fr.dt).max(0.0);
            self.callout_t = (self.callout_t - fr.dt).max(0.0);
            self.callout_cd = (self.callout_cd - fr.dt).max(0.0);

            if fr.pressed[0] || is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::Tab) {
                play_sfx(&self.sounds, SND_BLIP, 0.6);
                self.weapon = (self.weapon + 1) % 4;
                self.combo_step = 0; self.combo_t = 0.0; self.skill_buf = 0.0;
                // self.block_armed TIDAK dibersihkan: semua senjata bisa block,
                // guard tetap naik selama tombol Parry ditahan (dulu
                // dibersihkan saat block khusus Muse+pedang; sekarang itu
                // membuat guard jatuh dan macet di bawah selama ditahan)
                self.banner = format!("{} — {}", WEAPONS[self.weapon].0, WEAPONS[self.weapon].1);
                self.banner_timer = 2.2;
                self.save_now(); // pilihan senjata/karakter jangan hilang <15 dtk
            }
            if fr.pressed[3] || is_key_pressed(KeyCode::C) {
                play_sfx(&self.sounds, SND_BLIP, 0.6);
                self.leader = 1 - self.leader;
                self.trail.clear();
                self.volley = 0; // self.volley pendamping lama batal saat peran bertukar
                self.vel = vec2(0.0, 0.0);
                self.follower_vel = vec2(0.0, 0.0);
                self.parry_t = 0.0;
                self.combo_step = 0; self.combo_t = 0.0; self.skill_buf = 0.0; // guard tetap naik bila ditahan
                self.banner = format!("Sekarang bermain sebagai {}", HEROES[self.leader]);
                self.banner_timer = 1.8;
                self.save_now();
            }
            // parry + block: KETUK membuka jendela tangkis singkat (ala
            // Expedition 33); MENAHAN tombol sesudahnya mengangkat guard
            // (block ala Dead Cells) untuk semua karakter/senjata. Tekan
            // saat recovery parry / guard break tidak mengangkat guard:
            // spam dan stagger tetap dihukum.
            let parry_pressed = fr.pressed[5] || fr.parry_edge || is_key_pressed(KeyCode::Space)
                || is_key_pressed(KeyCode::L);
            let parry_held = fr.held[5] || is_key_down(KeyCode::Space)
                || is_key_down(KeyCode::L);
            if parry_pressed && self.parry_cd <= 0.0 && self.block_recover <= 0.0
                && self.guard_break_t <= 0.0 {
                self.parry_t = PARRY_WINDOW;
                self.parry_cd = PARRY_RECOVERY;
                self.block_armed = true;
                self.block_held_t = 0.0;
                self.block_hit = false;
                self.squash_v[self.leader] -= 1.8; // badan merendah siap menangkis
                play_sfx(&self.sounds, SND_SWING, 0.45);
            }
            let blocking_now = self.block_armed && parry_held && self.block_recover <= 0.0
                && self.guard_break_t <= 0.0;
            if blocking_now {
                self.block_held_t += fr.dt;
                self.atk_gate = true; // tahan Serang saat block != serangan gratis
                self.atk_buf = 0.0;
            }
            if self.blocking && !blocking_now {
                // lepas guard setelah benar-benar dipakai block (bukan
                // ketukan parry) -> recovery singkat, block tidak gratis.
                // Guard break sudah menghukum sendiri, tanpa recovery ekstra.
                if !parry_held && self.guard_break_t <= 0.0
                    && (self.block_held_t > PARRY_WINDOW || self.block_hit) {
                    self.block_recover = BLOCK_RECOVERY;
                }
                self.block_armed = false;
                self.block_held_t = 0.0;
                self.block_hit = false;
            }
            self.blocking = blocking_now;
            // stamina: regen setelah jeda dan hanya saat tidak block;
            // selama guard break terisi penuh lagi (lihat stamina_step)
            self.stamina = stamina_step(self.stamina, fr.dt, self.stamina_idle, self.blocking,
                self.guard_break_t > 0.0);
            // gerak segala arah (joystick/keyboard) dengan akselerasi halus
            let mut input = fr.joy;
            if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) { input.x = -1.0; }
            if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) { input.x = 1.0; }
            if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) { input.y = -1.0; }
            if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) { input.y = 1.0; }
            if input.length() > 1.0 { input = input.normalize(); }
            // saat ayunan serangan, gerak melambat sesaat lalu pulih
            // (komitmen serangan) tapi badan tidak membeku kaku
            let atk_scale = if self.slash > 0.0 {
                0.45 + 0.55 * (1.0 - self.slash / self.slash_dur)
            } else { 1.0 };
            // block: gerak melambat, komitmen bertahan; guard break
            // stagger lebih lambat lagi (rentan, tapi tidak terkunci total)
            let block_scale = if self.guard_break_t > 0.0 { 0.3 }
                else if self.blocking { 0.45 } else { 1.0 };
            self.vel = move_velocity(self.vel, input * atk_scale * block_scale, fr.dt);
            if self.blocking && input.length() > 0.15 {
                // block berarah: joystick memutar hadap perlahan menghadapi
                // ancaman (peringatan pendamping "Di belakangmu!" kini
                // penting secara mekanik), bukan snap mengikuti gerak
                self.hero_dir[self.leader] = turn_capped(self.hero_dir[self.leader],
                    input.normalize(), 3.0, fr.dt);
            } else if self.vel.length() > 12.0 {
                self.hero_dir[self.leader] = turn_toward(self.hero_dir[self.leader], self.vel.normalize(), fr.dt);
            }
            // self.lean ke arah gerak + ekstra saat belok; self.squash pegas ke target
            // regang lari, impuls dari serangan/parry/kena pukul
            let lean_target = (self.vel.x / MOVE_SPEED).clamp(-1.0, 1.0) * 4.5
                + ((input.x * MOVE_SPEED - self.vel.x) / MOVE_SPEED).clamp(-1.0, 1.0) * 2.5;
            self.lean[self.leader] += (lean_target - self.lean[self.leader]) * (1.0 - (-fr.dt * 10.0).exp());
            let squash_target = (self.vel.length() / MOVE_SPEED).clamp(0.0, 1.0) * 0.05;
            self.squash_v[self.leader] += ((squash_target - self.squash[self.leader]) * 180.0
                - self.squash_v[self.leader] * 14.0) * fr.dt;
            self.squash[self.leader] = (self.squash[self.leader] + self.squash_v[self.leader] * fr.dt).clamp(-0.22, 0.22);
            // debu kaki tiap langkah penuh saat berlari
            self.step_acc += self.vel.length() * fr.dt;
            if self.step_acc > 52.0 {
                self.step_acc = 0.0;
                if self.vel.length() > 130.0 {
                    for i in 0..2 {
                        self.particles.push(Particle {
                            pos: self.hero_pos[self.leader] + vec2((i as f32 - 0.5) * 12.0, -1.0),
                            vel: vec2(-self.vel.x * 0.12, -24.0 - i as f32 * 10.0),
                            life: 0.35, color: Color::new(0.85, 0.80, 0.70, 0.8) });
                    }
                }
            }
            // gerak per sumbu supaya bisa meluncur di dinding
            let old = self.hero_pos[self.leader];
            let was_blocked = blocked(old);
            self.hero_pos[self.leader].x += self.vel.x * fr.dt;
            if !was_blocked && blocked(self.hero_pos[self.leader]) { self.hero_pos[self.leader].x = old.x; }
            self.hero_pos[self.leader].y += self.vel.y * fr.dt;
            if !was_blocked && blocked(self.hero_pos[self.leader]) { self.hero_pos[self.leader].y = old.y; }
            self.hero_walk[self.leader] = (self.hero_walk[self.leader] + self.vel.length() * fr.dt * 0.055)
                % std::f32::consts::TAU;
            // jejak untuk pengikut
            if self.trail.back().map_or(true, |&p: &Vec2| (p - self.hero_pos[self.leader]).length() > 4.0) {
                self.trail.push_back(self.hero_pos[self.leader]);
            }
            while self.trail.len() > 90 { self.trail.pop_front(); }
            // pendamping (ala Atreus): di luar tempur mengikuti jejak pemimpin;
            // saat musuh TERLIBAT dekat, ambil posisi dukung di sisi berlawanan
            // musuh itu (slime Wander santai diabaikan: stance + hadap tempur
            // hanya relatif musuh terlibat, sama seperti tembakan otomatis)
            // (tidak menghalangi pemain, jaga jarak dari musuh). Dikeroyok
            // (>=2 slime dekat) -> mundur ke belakang pemain, tidak bisa mati.
            let follower = 1 - self.leader;
            let enemy_i = companion_stance_target(&self.slimes, self.hero_pos[self.leader], 420.0);
            let mut target_f = self.hero_pos[self.leader] - self.hero_dir[self.leader] * 42.0;
            if let Some(i) = enemy_i {
                let away = (self.hero_pos[self.leader] - self.slimes[i].pos).normalize_or_zero();
                let side = vec2(-away.y, away.x) * if follower == 0 { 1.0 } else { -1.0 };
                target_f = self.hero_pos[self.leader] + away * 95.0 + side * 55.0;
                let crowded = self.slimes.iter()
                    .filter(|sl| (sl.pos - self.hero_pos[follower]).length() < 95.0).count();
                if crowded >= 2 {
                    target_f = self.hero_pos[self.leader] - self.hero_dir[self.leader] * 75.0;
                }
            } else {
                // titik ±42 unit di belakang pemimpin sepanjang jejak
                let mut acc = 0.0;
                let mut prev = self.hero_pos[self.leader];
                for &p in self.trail.iter().rev() {
                    acc += (prev - p).length();
                    prev = p;
                    if acc >= 42.0 { target_f = p; break; }
                }
            }
            let to_f = target_f - self.hero_pos[follower];
            self.follower_speed = 0.0;
            if (self.hero_pos[follower] - self.hero_pos[self.leader]).length() > 340.0 {
                // ketinggalan jauh: muncul lagi di belakang pemain
                self.hero_pos[follower] = self.hero_pos[self.leader] - self.hero_dir[self.leader] * 42.0;
                self.follower_vel = vec2(0.0, 0.0);
            } else {
                // kecepatan dikejar halus (akselerasi/deselerasi), melambat
                // saat dekat target: tidak lagi start-stop kaku
                let max_speed: f32 = if to_f.length() > 150.0 { 360.0 } else { 255.0 };
                let want = if to_f.length() > 4.0 {
                    to_f.normalize() * max_speed.min(to_f.length() * 4.5)
                } else { vec2(0.0, 0.0) };
                self.follower_vel += (want - self.follower_vel) * (1.0 - (-fr.dt * 8.0).exp());
                if want == vec2(0.0, 0.0) && self.follower_vel.length() < 6.0 {
                    self.follower_vel = vec2(0.0, 0.0);
                }
                let mv = self.follower_vel * fr.dt;
                let old_f = self.hero_pos[follower];
                let was_blocked_f = blocked(old_f);
                self.hero_pos[follower].x += mv.x;
                if !was_blocked_f && blocked(self.hero_pos[follower]) { self.hero_pos[follower].x = old_f.x; }
                self.hero_pos[follower].y += mv.y;
                if !was_blocked_f && blocked(self.hero_pos[follower]) { self.hero_pos[follower].y = old_f.y; }
                let moved = (self.hero_pos[follower] - old_f).length();
                self.follower_speed = (moved / fr.dt.max(0.001) / MOVE_SPEED).clamp(0.0, 1.0);
                // fase jalan hanya maju kalau benar-benar bergerak
                // (tidak jalan di tempat saat terhalang); wrap TAU supaya
                // presisi sin f32 awet di sesi sangat panjang
                self.hero_walk[follower] = (self.hero_walk[follower] + moved * 0.055)
                    % std::f32::consts::TAU;
                if enemy_i.is_none() && self.follower_vel.length() > 20.0 {
                    self.hero_dir[follower] = turn_toward(self.hero_dir[follower],
                        self.follower_vel.normalize(), fr.dt);
                }
                let lean_target = (self.follower_vel.x / MOVE_SPEED).clamp(-1.0, 1.0) * 4.5;
                self.lean[follower] += (lean_target - self.lean[follower])
                    * (1.0 - (-fr.dt * 10.0).exp());
                let squash_target = self.follower_speed * 0.05;
                self.squash_v[follower] += ((squash_target - self.squash[follower]) * 180.0
                    - self.squash_v[follower] * 14.0) * fr.dt;
                self.squash[follower] = (self.squash[follower] + self.squash_v[follower] * fr.dt)
                    .clamp(-0.22, 0.22);
            }
            if let Some(i) = enemy_i {
                // hadap musuh terdekat saat tempur (siap menembak), berputar halus
                let d = (self.slimes[i].pos - self.hero_pos[follower]).normalize_or_zero();
                if d != vec2(0.0, 0.0) {
                    self.hero_dir[follower] = turn_toward(self.hero_dir[follower], d, fr.dt);
                }
            }
            // tempur pendamping: tembakan bantuan otomatis (dmg 1, self.cooldown
            // 1.7 dtk) + perintah self.volley tombol Bantu (3 tembakan, cd 7 dtk).
            // Damage kecil supaya pacing pemain (2-4 hit) tidak dicuri.
            let comp_magic = follower == 1; // Hana orb sihir, Muse panah
            let comp_fire = |projs_out: &mut Vec<Proj>, slimes_in: &[Slime],
                                 from: Vec2, range: f32,
                                 engaged_only: bool| -> bool {
                // target terdekat yang TERLIHAT: tanpa cek garis tembak,
                // pendamping menembak dinding rumah berulang-ulang dan
                // self.volley perintah terbuang ke tembok. Tembakan otomatis
                // engaged_only: tidak memulai pertarungan dengan slime
                // Wander; self.volley perintah pemain tidak dibatasi itu.
                let visible = companion_target(slimes_in, from, range, engaged_only);
                match visible {
                    Some(i) => {
                        let speed = if comp_magic { 380.0 } else { 540.0 };
                        let dist = (slimes_in[i].pos - from).length();
                        let aim = slimes_in[i].pos - vec2(0.0, 10.0)
                            + slimes_in[i].vel * (dist / speed) * 0.7; // lead target
                        let dir = (aim - from).normalize_or_zero();
                        // life cukup untuk mencapai target terjauh dalam
                        // jangkauan (orb Hana 380*1.8=684 < self.volley 700: dulu
                        // tembakan terjauh mati sebelum sampai)
                        projs_out.push(Proj { pos: from, vel: dir * speed, dmg: 1,
                            magic: comp_magic, life: range / speed + 0.25, ally: true, power: 0 });
                        true
                    }
                    None => false,
                }
            };
            let comp_from = self.hero_pos[follower] - vec2(0.0, 14.0);
            if self.comp_cd <= 0.0 && comp_fire(&mut self.projs, &self.slimes, comp_from, 350.0, true) {
                self.comp_cd = 1.7;
                self.comp_atk = 0.16;
                play_sfx(&self.sounds, SND_VOLLEY, 0.30);
            }
            if fr.pressed[4] || is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::K) {
                if self.cmd_cd <= 0.0 {
                    // gerbang perintah juga harus terlihat dari pendamping,
                    // kalau tidak self.cooldown 7 dtk terbakar untuk tembok
                    let comp_from_cmd = self.hero_pos[follower] - vec2(0.0, 14.0);
                    let any_visible = self.slimes.iter().any(|sl|
                        (sl.pos - self.hero_pos[self.leader]).length() <= 640.0
                        && !shot_blocked(comp_from_cmd, sl.pos - vec2(0.0, 10.0)));
                    if any_visible {
                        self.volley = 3;
                        self.volley_t = 0.0;
                        self.cmd_cd = 7.0;
                    } else if self.callout_t <= 0.0 {
                        self.callout = "Tidak ada musuh di dekat sini.".into();
                        self.callout_t = 1.4;
                    }
                }
            }
            if self.volley > 0 {
                self.volley_t -= fr.dt;
                if self.volley_t <= 0.0 {
                    // 820: musuh lolos gerbang perintah (640 dari pemimpin)
                    // bisa sampai ~750 dari pendamping di sisi berlawanan;
                    // jangkauan lebih kecil membuat self.volley terbuang diam-diam
                    if comp_fire(&mut self.projs, &self.slimes, comp_from, 820.0, false) {
                        self.comp_atk = 0.16;
                        play_sfx(&self.sounds, SND_VOLLEY, 0.55);
                    }
                    self.volley -= 1;
                    self.volley_t = 0.14;
                }
            }
            // seruan peringatan HP rendah (sekali sampai pulih lagi)
            if self.hp <= 3 && !self.low_hp_warned && self.callout_cd <= 0.0 {
                self.low_hp_warned = true;
                self.callout = "Hati-hati, tenagamu menipis!".into();
                self.callout_t = 1.8;
                self.callout_cd = 4.5;
            }
            if self.hp > 5 { self.low_hp_warned = false; }

            // (trigger parry/block ada sebelum gerak: block memperlambat
            // gerak, jadi statusnya harus tahu sebelum velocity dihitung)
            // skill senjata (tombol Skill, self.cooldown per senjata)
            if fr.pressed[6] || is_key_pressed(KeyCode::R) || is_key_pressed(KeyCode::U) {
                self.skill_buf = skill_buffer_step(self.skill_buf, 0.0, true);
            }
            if self.skill_buf > 0.0
                && self.skill_cd[self.weapon] <= 0.0 && !self.blocking && self.block_recover <= 0.0
                && self.guard_break_t <= 0.0 {
                self.skill_buf = 0.0;
                self.skill_cd[self.weapon] = skill_cooldown(self.weapon);
                self.slash_dur = 0.20;
                self.slash = self.slash_dur;
                self.swing_step = 0;
                self.combo_step = 0; self.combo_t = 0.0; // skill memutus combo
                self.squash_v[self.leader] -= 3.2;
                play_sfx(&self.sounds, SND_SKILL, 0.8);
                let c = self.hero_pos[self.leader] - vec2(0.0, 14.0);
                let dir = self.hero_dir[self.leader];
                match self.weapon {
                    0 => { // Pedang: putaran tebasan melingkar
                        self.rings.push((c, 0.0, Color::new(0.55, 0.90, 1.0, 1.0)));
                        let mut hit_any = false;
                        for sl in self.slimes.iter_mut() {
                            let to = sl.pos - c;
                            if to.length() < 98.0
                                && !shot_blocked(c, sl.pos - vec2(0.0, 10.0)) {
                                sl.hp -= 3;
                                sl.flash = 0.15;
                                if matches!(sl.state, SlimeState::Wander | SlimeState::Alert) {
                                    sl.state = SlimeState::Chase;
                                    sl.state_t = 0.0;
                                }
                                sl.vel += to.normalize_or_zero()
                                    * if sl.brute { 70.0 } else { 220.0 };
                                hit_any = true;
                            }
                        }
                        if hit_any {
                            play_sfx(&self.sounds, SND_HIT, 0.85);
                            self.hit_stop = self.hit_stop.max(0.07);
                            self.trauma = (self.trauma + 0.3).min(1.0);
                        }
                    }
                    1 => { // Tombak: terjangan tusuk menembus garis musuh
                        self.vel += dir * 540.0;
                        self.invuln = self.invuln.max(0.25);
                        let mut hit_any = false;
                        for sl in self.slimes.iter_mut() {
                            let to = sl.pos - c;
                            let dist = to.length();
                            if dist < 165.0 && (dist < 30.0
                                || to.normalize_or_zero().dot(dir) > 0.82)
                                && !shot_blocked(c, sl.pos - vec2(0.0, 10.0)) {
                                sl.hp -= 4;
                                sl.flash = 0.15;
                                if matches!(sl.state, SlimeState::Wander | SlimeState::Alert) {
                                    sl.state = SlimeState::Chase;
                                    sl.state_t = 0.0;
                                }
                                sl.vel += dir * if sl.brute { 80.0 } else { 300.0 };
                                hit_any = true;
                            }
                        }
                        if hit_any {
                            play_sfx(&self.sounds, SND_HIT, 0.85);
                            self.hit_stop = self.hit_stop.max(0.07);
                        }
                    }
                    2 => { // Panah: AUTO-AIM saat dilepas saja. Arah dikunci
                        // ke musuh terdekat (+lead), sesudah itu panah terbang
                        // lurus sempurna -- TIDAK mengikuti/homing.
                        let speed = 840.0;
                        let aim = auto_aim_direction(&self.slimes, c, dir, speed, 720.0, -1.0);
                        if aim != vec2(0.0, 0.0) { self.hero_dir[self.leader] = aim; }
                        self.projs.push(Proj { pos: c, vel: aim * speed, dmg: 4,
                            magic: false, life: 1.1, ally: false, power: 1 });
                        play_sfx(&self.sounds, SND_VOLLEY, 0.85);
                    }
                    _ => { // Sihir: ledakan cahaya melingkar, membatalkan
                        // ancang-ancang musuh di sekitar
                        self.rings.push((c, 0.0, Color::new(0.75, 0.45, 1.0, 1.0)));
                        let mut hit_any = false;
                        for sl in self.slimes.iter_mut() {
                            let to = sl.pos - c;
                            if to.length() < 135.0
                                && !shot_blocked(c, sl.pos - vec2(0.0, 10.0)) {
                                sl.hp -= 3;
                                sl.flash = 0.15;
                                if sl.state == SlimeState::Windup {
                                    sl.state = SlimeState::Chase;
                                    sl.state_t = 0.0;
                                    sl.atk_cd = sl.atk_cd.max(1.2);
                                } else if matches!(sl.state,
                                    SlimeState::Wander | SlimeState::Alert) {
                                    sl.state = SlimeState::Chase;
                                    sl.state_t = 0.0;
                                }
                                sl.vel += to.normalize_or_zero()
                                    * if sl.brute { 60.0 } else { 200.0 };
                                hit_any = true;
                            }
                        }
                        if hit_any {
                            play_sfx(&self.sounds, SND_HIT, 0.8);
                            self.hit_stop = self.hit_stop.max(0.07);
                            self.trauma = (self.trauma + 0.3).min(1.0);
                        }
                    }
                }
            }

            // serang ke arah hadap pemimpin (buffer 0.15 dtk + tahan = berulang)
            if fr.pressed[2] || is_key_pressed(KeyCode::F) || is_key_pressed(KeyCode::J) {
                self.atk_buf = 0.15;
            }
            if self.atk_gate && !fr.held[2] && !is_key_down(KeyCode::F) && !is_key_down(KeyCode::J) {
                self.atk_gate = false;
            }
            if (self.atk_buf > 0.0 || (!self.atk_gate
                    && (fr.held[2] || is_key_down(KeyCode::F) || is_key_down(KeyCode::J))))
                && self.cooldown <= 0.0 && !self.blocking && self.block_recover <= 0.0
                && self.guard_break_t <= 0.0 {
                self.atk_buf = 0.0;
                // combo pedang: langkah berikut selama jendela combo hidup;
                // tahan Serang mengalir lewat combo, jeda lama = reset
                self.swing_step = if self.weapon == 0 { combo_step_for(self.combo_step, self.combo_t) }
                    else { 0 };
                self.cooldown = if self.weapon == 0 { combo_cooldown(self.swing_step) }
                    else { [0.32, 0.42, 0.45, 0.55][self.weapon] };
                self.slash_dur = if self.weapon == 0 && self.swing_step == 2 { 0.20 }
                    else if self.weapon == 0 { 0.15 } else { 0.16 };
                self.slash = self.slash_dur;
                if self.weapon == 0 {
                    self.combo_step = (self.swing_step + 1) % 3;
                    self.combo_t = COMBO_WINDOW;
                }
                // counter hasil parry: serangan berikutnya berbonus + emas
                self.counter_swing = self.counter_t > 0.0;
                if self.counter_swing { self.counter_t = 0.0; }
                let bonus = if self.counter_swing { counter_damage(0) } else { 0 };
                play_sfx(&self.sounds, match self.weapon { 2 => SND_VOLLEY, 3 => SND_BLIP, _ => SND_SWING },
                    if self.weapon == 3 { 0.5 }
                    else if self.weapon == 0 && self.swing_step == 2 { 0.9 } else { 0.7 });
                let c = self.hero_pos[self.leader] - vec2(0.0, 14.0);
                let mut dir = self.hero_dir[self.leader];
                if self.weapon == 2 {
                    dir = auto_aim_direction(&self.slimes, c, dir, 540.0, 620.0, -0.5);
                } else if self.weapon == 3 {
                    dir = auto_aim_direction(&self.slimes, c, dir, 380.0, 560.0, -0.5);
                }
                if self.weapon >= 2 { self.hero_dir[self.leader] = dir; }
                // step-in: badan ikut melangkah ke arah serangan, lalu
                // deselerasi gerak memulihkannya (tidak membeku kaku)
                // step-in per tebasan combo, finisher melangkah paling jauh
                self.vel += dir * if self.weapon == 0 { [85.0, 95.0, 135.0][self.swing_step as usize] }
                    else if self.weapon == 1 { 85.0 } else { 35.0 };
                self.squash_v[self.leader] -= 2.6;
                match self.weapon {
                    0 | 1 => {
                        let (reach, dmg) = if self.weapon == 0 {
                                (combo_reach(self.swing_step), combo_damage(self.swing_step) + bonus)
                            } else { (100.0, 2 + bonus) };
                        let mut hit_any = false;
                        for sl in self.slimes.iter_mut() {
                            let to = sl.pos - c;
                            let dist = to.length();
                            // jarak sangat dekat selalu kena: arah ke slime yang
                            // menempel di pusat pemain tidak terdefinisi
                            if dist < reach
                                && (dist < 30.0 || to.normalize_or_zero().dot(dir) > 0.25)
                                && !shot_blocked(c, sl.pos - vec2(0.0, 10.0)) {
                                sl.hp -= dmg;
                                sl.flash = 0.15;
                                if matches!(sl.state, SlimeState::Wander | SlimeState::Alert) {
                                    sl.state = SlimeState::Chase; // diserang = aggro
                                    sl.state_t = 0.0;
                                }
                                // knockback: finisher combo mendorong paling
                                // jauh; brute tetap tahan
                                sl.vel += dir * if sl.brute {
                                    if self.weapon == 0 && self.swing_step == 2 { 95.0 } else { 55.0 }
                                } else if self.weapon == 0 && self.swing_step == 2 { 300.0 }
                                else { 160.0 };
                                hit_any = true;
                            }
                        }
                        if hit_any {
                            play_sfx(&self.sounds, SND_HIT, 0.8);
                            self.hit_stop = self.hit_stop.max(if self.counter_swing { 0.09 }
                                else if self.weapon == 0 && self.swing_step == 2 { 0.075 }
                                else if self.weapon == 0 { 0.045 } else { 0.055 });
                            if self.counter_swing { self.trauma = (self.trauma + 0.3).min(1.0); }
                            if self.weapon == 0 && self.swing_step == 2 {
                                self.trauma = (self.trauma + 0.2).min(1.0);
                            }
                        }
                    }
                    2 => self.projs.push(Proj { pos: c, vel: dir * 540.0, dmg: 2 + bonus,
                        magic: false, life: 1.6, ally: false,
                        power: if self.counter_swing { 2 } else { 0 } }),
                    _ => self.projs.push(Proj { pos: c, vel: dir * 380.0, dmg: 3 + bonus,
                        magic: true, life: 2.2, ally: false,
                        power: if self.counter_swing { 2 } else { 0 } }),
                }
            }
            for p in self.projs.iter_mut() {
                let prev = p.pos;
                p.pos += p.vel * fr.dt;
                p.life -= fr.dt;
                // cek segmen, bukan cuma titik akhir: di FPS rendah panah
                // skill bergerak 42 unit/frame dan bisa menembus sudut rumah
                if proj_solid((p.pos.x / T).floor() as i32, (p.pos.y / T).floor() as i32)
                    || shot_blocked(prev, p.pos) { p.life = 0.0; }
                for sl in self.slimes.iter_mut() {
                    let center = sl.pos - vec2(0.0, 10.0);
                    let ab = p.pos - prev;
                    let t = if ab.length_squared() > 0.0 {
                        ((center - prev).dot(ab) / ab.length_squared()).clamp(0.0, 1.0)
                    } else { 0.0 };
                    if p.life > 0.0 && (prev + ab * t - center).length() < 22.0 {
                        sl.hp -= p.dmg;
                        sl.flash = 0.15;
                        if matches!(sl.state, SlimeState::Wander | SlimeState::Alert) {
                            sl.state = SlimeState::Chase; // ditembak = aggro
                            sl.state_t = 0.0;
                        }
                        sl.vel += p.vel.normalize_or_zero()
                            * if sl.brute { 25.0 } else if p.ally { 60.0 } else { 120.0 };
                        p.life = 0.0;
                        // tembakan pendamping tidak memicu hit-stop pemain
                        if !p.ally {
                            play_sfx(&self.sounds, SND_HIT, 0.7);
                            self.hit_stop = self.hit_stop.max(if p.power == 2 { 0.09 }
                                else if p.power == 1 { 0.07 }
                                else if p.magic { 0.06 } else { 0.04 });
                        }
                    }
                }
                if p.magic && (fr.time * 30.0) as i32 % 2 == 0 {
                    self.particles.push(Particle { pos: p.pos, vel: vec2(0.0, -20.0), life: 0.3, color: PURPLE });
                }
                if p.power > 0 { // jejak skill (cyan) / counter (emas)
                    self.particles.push(Particle { pos: p.pos, vel: vec2(0.0, -12.0), life: 0.28,
                        color: if p.power == 2 { Color::new(1.0, 0.82, 0.30, 1.0) }
                            else { Color::new(0.55, 0.90, 1.0, 1.0) } });
                }
            }
            self.projs.retain(|p| p.life > 0.0);

            // slime mati -> pelajaran + self.bahan masakan + bab berikutnya
            let before = self.slimes.len();
            for sl in self.slimes.iter().filter(|sl| sl.hp <= 0) {
                for i in 0..10 {
                    let a = i as f32 * 0.63;
                    self.particles.push(Particle { pos: sl.pos - vec2(0.0, 10.0),
                        vel: vec2(a.cos(), a.sin()) * 130.0, life: 0.5, color: LIME });
                }
            }
            self.slimes.retain(|sl| sl.hp > 0);
            let dead = (before - self.slimes.len()) as i32;
            if dead > 0 {
                play_sfx(&self.sounds, SND_DEATH, 0.8);
                self.kills += dead;
                self.bahan += dead;
                self.hit_stop = self.hit_stop.max(0.09); // kill: tier lebih berat
                self.trauma = (self.trauma + 0.25).min(1.0);
                if self.bahan >= 3 && self.hp < 10 {
                    play_sfx(&self.sounds, SND_COOK, 0.8);
                    self.bahan -= 3;
                    self.hp = (self.hp + 3).min(10);
                    self.banner = "Memasak hasil buruan: tenaga pulih. Merawat diri juga pelajaran.".into();
                } else {
                    self.banner = LESSONS[(self.kills as usize - 1) % LESSONS.len()].into();
                }
                self.banner_timer = 2.6;
                if self.chapter + 1 < CHAPTERS.len() && self.kills >= (self.chapter as i32 + 1) * 3 {
                    self.chapter += 1;
                    self.line = 0;
                    self.state = State::Story;
                    self.invuln = self.invuln.max(1.0);
                    self.vel = vec2(0.0, 0.0);
                    self.save_now(); // autosave di batas bab (save-systems)
                } else {
                    // kill/self.bahan/masak adalah progres inti: simpan sekarang,
                    // jangan tunggu autosave 15 dtk (aplikasi bisa ditutup)
                    self.save_now();
                }
            }
            // spawn slime di sekitar pemimpin (menguat per bab/jarak)
            let ring = (fr.view_w / 2.0 + 90.0).max(500.0);
            self.spawn_timer -= fr.dt;
            if self.spawn_timer <= 0.0 && self.slimes.len() < 3 {
                self.spawn_timer = 2.5;
                let a = rand::gen_range(0.0, std::f32::consts::TAU);
                let pos = self.hero_pos[self.leader] + vec2(a.cos(), a.sin()) * rand::gen_range(ring, ring + 160.0);
                if !blocked(pos) {
                    let max_hp = 3 + (self.chapter as i32
                        + ((self.hero_pos[self.leader].x / 2400.0) as i32).clamp(0, 3)).min(5);
                    // varian brute bertanduk: bab lanjut / Gunung Kuil, 1 dari 4
                    let brute = (self.chapter >= 6 || biome((pos.x / T).floor() as i32) == 4)
                        && rand::gen_range(0, 4) == 0;
                    let mut sl = new_slime(pos, if brute { max_hp + 4 } else { max_hp },
                        rand::gen_range(-0.8, 0.8), brute);
                    sl.hop = rand::gen_range(0.2, 1.0);
                    sl.atk_cd = rand::gen_range(0.3, 0.9); // stagger antar slime
                    self.slimes.push(sl);
                }
            }
            let mut died = false;
            // AI slime (gamedev-game-ai FSM): Wander -> Alert (telegraph "!") ->
            // Chase (flank + separation) -> Windup (ancang-ancang) -> Lunge
            // (terjangan ke posisi pemain saat windup mulai, bisa dihindari)
            // -> Recover. Lepas aggro lewat hysteresis LEASH_R.
            let mut spos = [Vec2::ZERO; 8]; // posisi untuk separation, tanpa alokasi
            let sn = self.slimes.len().min(8);
            for i in 0..sn { spos[i] = self.slimes[i].pos; }
            // penanda audio parry ala Clair Obscur: denting berbunyi saat
            // ETA terjangan mendarat mencapai PARRY_CUE_LEAD. Beberapa
            // musuh ancang-ancang bersamaan: yang paling dekat mendarat
            // yang berbunyi, sisanya di-throttle (tidak menumpuk jadi noise).
            if self.cue_cd <= 0.0 {
                let mut best: Option<(usize, f32, f32)> = None; // idx, eta, dist
                for (i, sl) in self.slimes.iter().enumerate() {
                    if sl.cue_done { continue; }
                    let dist = (self.hero_pos[self.leader] - sl.pos).length();
                    let speed = if sl.state == SlimeState::Lunge {
                        sl.vel.length()
                    } else { lunge_speed(sl.brute, self.chapter) };
                    let Some(eta) = parry_cue_eta(sl.state, sl.state_t, dist,
                                                  sl.brute, speed) else { continue };
                    let on_screen = sl.pos.x > self.cam.x - 80.0
                        && sl.pos.x < self.cam.x + fr.view_w + 80.0
                        && sl.pos.y > self.cam.y - 80.0
                        && sl.pos.y < self.cam.y + VIEW_H + 80.0;
                    // self.invuln harus sudah habis saat mendarat, kalau tidak
                    // parry memang tidak bisa dan cue cuma menyesatkan.
                    // Terjangan yang sudah melewati pemain juga tidak:
                    // eta-nya naik lagi saat menjauh dan cue terlambat
                    // berbunyi sesudah serangan lewat.
                    let approaching = sl.state == SlimeState::Windup
                        || sl.vel.dot(self.hero_pos[self.leader] - sl.pos) > 0.0;
                    if parry_cue_due(eta) && self.invuln <= eta && on_screen
                        && approaching
                        && lunge_will_near(sl.pos, sl.lunge_target, self.hero_pos[self.leader])
                        && best.map_or(true, |(_, e, _)| eta < e) {
                        best = Some((i, eta, dist));
                    }
                }
                if let Some((i, eta, dist)) = best {
                    self.slimes[i].cue_done = true;
                    // penanda visual sinkron denting: cincin menyempit +
                    // "!" putih-emas di musuh = SEKARANG parry (beda dari
                    // kedip oranye windup = ancang-ancang). Durasi cincin
                    // = sisa eta sebenarnya, bukan lead penuh, supaya
                    // cincin selesai menyempit tepat saat mendarat walau
                    // cue sedikit terlambat oleh throttle.
                    self.slimes[i].cue_mark_t = eta;
                    self.cue_cd = 0.2;
                    // volume sedikit mengikuti jarak, tetap jelas di
                    // jangkauan parry (audio-design: penanda di atas ambient);
                    // pitch divariasi acak +-3% supaya organik
                    let vol = (1.1 - dist / 600.0).clamp(0.8, 1.0);
                    let step = rand::gen_range(0, 5) as usize;
                    play_sfx(&self.sounds, cue_sound_index(self.slimes[i].brute, step), vol);
                }
            }
            for (idx, sl) in self.slimes.iter_mut().enumerate() {
                sl.flash = (sl.flash - fr.dt).max(0.0);
                sl.atk_cd = (sl.atk_cd - fr.dt).max(0.0);
                sl.cue_mark_t = (sl.cue_mark_t - fr.dt).max(0.0);
                sl.warn_cd = (sl.warn_cd - fr.dt).max(0.0);
                sl.state_t += fr.dt;
                let to_player = self.hero_pos[self.leader] - sl.pos;
                let dist = to_player.length();
                let next = slime_transition(sl.state, sl.state_t, dist, sl.atk_cd <= 0.0, windup_time(sl.brute));
                if next != sl.state {
                    match next {
                        SlimeState::Alert => {
                            sl.vel *= 0.2;
                            // seruan pendamping: musuh datang dari belakang/
                            // luar layar (dithrottle supaya tidak spam)
                            let behind = to_player.normalize_or_zero()
                                .dot(self.hero_dir[self.leader]) < -0.15;
                            let off_screen = sl.pos.x < self.cam.x || sl.pos.x > self.cam.x + fr.view_w
                                || sl.pos.y < self.cam.y || sl.pos.y > self.cam.y + VIEW_H;
                            if self.callout_cd <= 0.0 && (behind || off_screen) {
                                self.callout = if behind { "Di belakangmu!".into() }
                                    else { "Awas, musuh mendekat!".into() };
                                self.callout_t = 1.7;
                                self.callout_cd = 4.5;
                            }
                        }
                        SlimeState::Windup => {
                            sl.lunge_target = self.hero_pos[self.leader];
                            sl.cue_done = false; // serangan baru, penanda baru
                        }
                        SlimeState::Lunge => {
                            let d = (sl.lunge_target - sl.pos).normalize_or_zero();
                            sl.vel = d * lunge_speed(sl.brute, self.chapter);
                            sl.atk_cd = 1.4;
                        }
                        SlimeState::Wander => sl.home = sl.pos,
                        _ => {}
                    }
                    sl.state = next;
                    sl.state_t = 0.0;
                }
                let low_hp = sl.hp * 10 <= sl.max_hp * 3;
                sl.hop -= fr.dt;
                match sl.state {
                    SlimeState::Wander => {
                        if sl.hop <= 0.0 {
                            sl.hop = rand::gen_range(1.0, 1.5);
                            let a = rand::gen_range(0.0, std::f32::consts::TAU);
                            // bias lembut ke pemain supaya pertemuan tetap
                            // terjadi; jauh dari rumah -> bias pulang
                            let home_w = if (sl.home - sl.pos).length() > 190.0 { 0.9 } else { 0.0 };
                            let dir = (vec2(a.cos(), a.sin())
                                + to_player.normalize_or_zero() * 0.45
                                + (sl.home - sl.pos).normalize_or_zero() * home_w)
                                .normalize_or_zero();
                            sl.vel = steer_avoid(sl.pos, dir) * 62.0;
                        }
                        sl.vel *= (-fr.dt * 3.2).exp();
                    }
                    SlimeState::Alert | SlimeState::Windup | SlimeState::Recover => {
                        sl.vel *= (-fr.dt * 6.0).exp(); // berhenti: telegraph terbaca
                    }
                    SlimeState::Chase => {
                        if sl.hop <= 0.0 {
                            sl.hop = if low_hp { 0.38 } else { 0.5 };
                            // flank: titik keliling di sekitar pemain, bukan
                            // semua slime menabrak dari arah yang sama
                            let radial = (sl.pos - self.hero_pos[self.leader]).normalize_or_zero();
                            let radial = if radial == vec2(0.0, 0.0) { vec2(1.0, 0.0) } else { radial };
                            let (ca, sa) = (sl.flank.cos(), sl.flank.sin());
                            let flank_pt = self.hero_pos[self.leader]
                                + vec2(radial.x * ca - radial.y * sa,
                                       radial.x * sa + radial.y * ca) * 44.0;
                            let mut dir = (flank_pt - sl.pos).normalize_or_zero();
                            for i in 0..sn { // separation steering
                                if i == idx { continue; }
                                let away = sl.pos - spos[i];
                                let d = away.length();
                                if d > 0.1 && d < 62.0 {
                                    dir += away / d * (62.0 - d) / 62.0 * 0.8;
                                }
                            }
                            sl.vel = steer_avoid(sl.pos, dir.normalize_or_zero())
                                * (100.0 + self.chapter as f32 * 14.0)
                                * if sl.brute { 0.72 } else { 1.0 };
                        }
                        sl.vel *= (-fr.dt * 3.2).exp();
                    }
                    SlimeState::Lunge => {
                        sl.vel *= (-fr.dt * 1.1).exp(); // dash berkomitmen, bisa dihindari
                        if sl.state_t > 0.15
                            && (sl.pos - sl.lunge_target).length() < 26.0 {
                            sl.state = SlimeState::Recover;
                            sl.state_t = 0.0;
                        }
                    }
                }
                let old = sl.pos;
                sl.pos.x += sl.vel.x * fr.dt;
                if blocked(sl.pos) { sl.pos.x = old.x; sl.vel.x = 0.0; }
                sl.pos.y += sl.vel.y * fr.dt;
                if blocked(sl.pos) { sl.pos.y = old.y; sl.vel.y = 0.0; }
                // peringatan bahaya kontak: musuh aggro mendekat tanpa
                // menerjang dan damage kontak sebentar lagi kena. Ketuk
                // rendah lembut, throttle per musuh 1,2 dtk + global 0,45
                // dtk supaya pengejaran tidak jadi bunyi terus-menerus.
                // Jendela parry terbuka = tidak perlu diperingatkan.
                if self.contact_cue_cd <= 0.0 && sl.warn_cd <= 0.0 && self.parry_t <= 0.0 {
                    let to_p = self.hero_pos[self.leader] - sl.pos;
                    let d = to_p.length();
                    let closing = if d > 0.1 {
                        (sl.vel - self.vel).dot(to_p / d)
                    } else { 0.0 };
                    if contact_cue_due(sl.state, d, closing, self.invuln) {
                        play_sfx(&self.sounds, SND_CONTACT, 0.6);
                        sl.warn_cd = 1.2;
                        self.contact_cue_cd = 0.45;
                    }
                }
                // PARRY berhasil: serangan mendarat di dalam jendela tangkis.
                // Damage batal, slow-mo singkat (hit-stop tier besar), kilat +
                // cincin percikan, musuh stagger lama, counter terbuka.
                if parry_catches(sl.state, self.parry_t, (sl.pos - self.hero_pos[self.leader]).length(), self.invuln) {
                    self.parry_t = 0.0;
                    self.counter_t = COUNTER_WINDOW;
                    self.parry_fx_t = 0.30;
                    self.invuln = 0.6;
                    self.hit_stop = self.hit_stop.max(0.14);
                    self.trauma = (self.trauma + 0.35).min(1.0);
                    self.squash_v[self.leader] += 4.0;
                    play_sfx(&self.sounds, SND_PARRY, 1.0);
                    let away = (sl.pos - self.hero_pos[self.leader]).normalize_or_zero();
                    sl.vel += away * if sl.brute { 130.0 } else { 280.0 };
                    // parry berhasil MELUKAI penyerang (sekali per parry:
                    // self.parry_t langsung nol + musuh stagger Recover)
                    sl.hp -= PARRY_DAMAGE;
                    for i in 0..10 {
                        let a = i as f32 * std::f32::consts::TAU / 10.0;
                        self.particles.push(Particle {
                            pos: sl.pos - vec2(0.0, 12.0),
                            vel: vec2(a.cos(), a.sin()) * 170.0 + away * 90.0,
                            life: 0.35, color: Color::new(1.0, 0.45, 0.25, 1.0) });
                    }
                    sl.flash = 0.25;
                    sl.state = SlimeState::Recover;
                    sl.state_t = -0.65; // stagger ~1,2 dtk: terbuka dihajar
                    sl.atk_cd = sl.atk_cd.max(1.6);
                    self.rings.push((self.hero_pos[self.leader] - vec2(0.0, 16.0), 0.0,
                        Color::new(1.0, 0.85, 0.35, 1.0)));
                    for i in 0..18 {
                        let a = i as f32 * std::f32::consts::TAU / 18.0;
                        self.particles.push(Particle {
                            pos: self.hero_pos[self.leader] - vec2(0.0, 16.0),
                            vel: vec2(a.cos(), a.sin()) * 240.0,
                            life: 0.4, color: Color::new(1.0, 0.88, 0.45, 1.0) });
                    }
                    self.banner = format!("PARRY! Musuh kena {} damage. Counter siap!",
                        PARRY_DAMAGE);
                    self.banner_timer = 1.4;
                } else if self.invuln <= 0.0 && (sl.pos - self.hero_pos[self.leader]).length() < 30.0 {
                    if matches!(sl.state, SlimeState::Wander | SlimeState::Alert) {
                        sl.state = SlimeState::Chase; // ditabrak pemain = aggro
                        sl.state_t = 0.0;
                    }
                    let raw = (1 + self.chapter as i32 / 4).min(2);
                    let away = (self.hero_pos[self.leader] - sl.pos).normalize_or_zero();
                    // block BERARAH: hanya serangan dari kerucut depan yang
                    // tertahan; dari samping-belakang lolos full damage
                    // dengan feedback luka biasa (tanpa percikan guard)
                    if self.blocking && block_covers(self.hero_dir[self.leader], -away) {
                        // BLOCK: damage jadi chip, knockback pemain kecil,
                        // musuh terpental, percikan di muka guard, self.stamina
                        // terkuras (brute lebih berat)
                        self.hp -= blocked_damage(raw);
                        self.block_hit = true;
                        play_sfx(&self.sounds, SND_BLOCK, 0.9);
                        self.invuln = 0.7;
                        self.squash_v[self.leader] -= 2.0;
                        self.hit_stop = self.hit_stop.max(0.03);
                        self.trauma = (self.trauma + 0.22).min(1.0);
                        sl.vel += -away * if sl.brute { 50.0 } else { 140.0 };
                        let face = self.hero_pos[self.leader] - vec2(0.0, 16.0) - away * 26.0;
                        for i in 0..8 {
                            let a = (-away).y.atan2((-away).x)
                                + (i as f32 - 3.5) * 0.22;
                            self.particles.push(Particle { pos: face,
                                vel: vec2(a.cos(), a.sin()) * 210.0,
                                life: 0.3, color: Color::new(0.80, 0.90, 1.0, 1.0) });
                        }
                        self.hero_pos[self.leader] += away * 8.0;
                        if blocked(self.hero_pos[self.leader]) { self.hero_pos[self.leader] -= away * 8.0; }
                        let (left, broken) = stamina_block_hit(self.stamina, sl.brute);
                        self.stamina = left;
                        self.stamina_idle = 0.0;
                        if broken {
                            // GUARD BREAK: hantaman ini tetap chip, lalu
                            // guard jatuh -- stagger rentan, bintang pecah,
                            // self.stamina terisi lagi selama stagger
                            self.guard_break_t = GUARD_BREAK_T;
                            self.blocking = false;
                            self.block_armed = false;
                            self.parry_t = 0.0;
                            play_sfx(&self.sounds, SND_GUARD_BREAK, 1.0);
                            self.trauma = (self.trauma + 0.45).min(1.0);
                            self.squash_v[self.leader] -= 4.0;
                            self.banner = "GUARD BREAK! Stamina habis, guard pecah!".into();
                            self.banner_timer = 1.6;
                            for i in 0..14 {
                                let a = i as f32 * std::f32::consts::TAU / 14.0;
                                self.particles.push(Particle {
                                    pos: self.hero_pos[self.leader] - vec2(0.0, 30.0),
                                    vel: vec2(a.cos(), a.sin()) * 150.0
                                        - vec2(0.0, 70.0),
                                    life: 0.55,
                                    color: Color::new(1.0, 0.85, 0.30, 1.0) });
                            }
                        }
                    } else {
                        self.hp -= raw;
                        play_sfx(&self.sounds, SND_HURT, 0.8);
                        self.invuln = 1.0;
                        self.squash_v[self.leader] -= 4.0;
                        self.hit_stop = self.hit_stop.max(0.04);
                        self.trauma = (self.trauma + 0.55).min(1.0);
                        self.hero_pos[self.leader] += away * 26.0;
                        if blocked(self.hero_pos[self.leader]) { self.hero_pos[self.leader] -= away * 26.0; }
                    }
                    if self.hp <= 0 {
                        self.hp = 10;
                        died = true;
                        self.invuln = 2.0;
                        self.vel = vec2(0.0, 0.0);
                        self.hero_pos = [vec2(5.0 * T, 2.0 * T), vec2(4.0 * T, 2.0 * T)];
                        self.trail.clear();
                        self.cam = self.hero_pos[self.leader] - vec2(fr.view_w, VIEW_H) / 2.0;
                        self.banner = "Kalah bukan akhir. Istirahat di desa, lalu coba lagi.".into();
                        self.banner_timer = 3.0;
                    }
                }
            }
            if died {
                self.slimes.clear(); self.projs.clear(); self.volley = 0; self.callout_t = 0.0;
                self.parry_t = 0.0; self.counter_t = 0.0; self.follower_vel = vec2(0.0, 0.0);
                self.blocking = false; self.block_armed = false;
                self.stamina = STAMINA_MAX; self.guard_break_t = 0.0;
                self.combo_step = 0; self.combo_t = 0.0;
                self.fish_state = FishState::Idle;
                self.save_now();
            }
            // autosave berkala ter-throttle (save-systems), bukan tiap frame
            self.autosave_t -= fr.dt;
            if self.autosave_t <= 0.0 { self.autosave_t = 15.0; self.save_now(); }
            for i in 0..self.slimes.len() {
                for j in i + 1..self.slimes.len() {
                    let d = self.slimes[j].pos - self.slimes[i].pos;
                    let dist = d.length();
                    if dist > 0.1 && dist < 30.0 {
                        let push = d / dist * (30.0 - dist) / 2.0;
                        let (a, b) = (self.slimes[i].pos - push, self.slimes[j].pos + push);
                        if !blocked(a) { self.slimes[i].pos = a; }
                        if !blocked(b) { self.slimes[j].pos = b; }
                    }
                }
            }
            self.slimes.retain(|sl| (sl.pos - self.hero_pos[self.leader]).length() < ring + 420.0);
            // tombol konteks: Bicara (dekat warga) / Pancing-Tarik (dekat air)
            // / Gali (di tempat lain). Satu tombol, layout terverifikasi utuh.
            // stagger guard break tidak bisa kabur lewat dialog warga /
            // tarik kail / gali: tombol konteks ikut terkunci
            let ctx_pressed = (fr.pressed[1] || is_key_pressed(KeyCode::G))
                && self.guard_break_t <= 0.0;
            if self.fish_state != FishState::Idle
                && (self.hero_pos[self.leader] - self.bobber).length() > 170.0 {
                self.fish_state = FishState::Idle; // menjauh: kail ditarik pulang
                self.banner = "Kail ditarik pulang.".into();
                self.banner_timer = 1.6;
            }
            if self.fish_state != FishState::Idle {
                let (ns, nt, ev) = fish_step(self.fish_state, self.fish_t, fr.dt, ctx_pressed);
                self.fish_state = ns;
                self.fish_t = nt;
                match ev {
                    "bite" => {
                        play_sfx(&self.sounds, SND_SPLASH, 0.8);
                        for i in 0..8 {
                            let a = i as f32 * 0.79;
                            self.particles.push(Particle { pos: self.bobber,
                                vel: vec2(a.cos(), a.sin()) * 70.0 - vec2(0.0, 60.0),
                                life: 0.4, color: Color::new(0.65, 0.85, 1.0, 1.0) });
                        }
                    }
                    "catch" => {
                        play_sfx(&self.sounds, SND_CATCH, 0.9);
                        self.ikan += 1;
                        if self.ikan >= 2 && self.hp < 10 {
                            self.ikan -= 2;
                            self.hp = (self.hp + 4).min(10);
                            play_sfx(&self.sounds, SND_COOK, 0.8);
                            self.banner = "Ikan bakar matang: tenaga pulih. Sabar itu berbuah.".into();
                        } else {
                            self.banner = format!("Dapat self.ikan! (Ikan: {})", self.ikan);
                        }
                        self.banner_timer = 2.4;
                        self.save_now();
                    }
                    "escape" => {
                        self.banner = "Ikannya lepas... coba lagi, sabar.".into();
                        self.banner_timer = 2.0;
                    }
                    "scare" => {
                        self.banner = "Terlalu cepat, ikannya kaget.".into();
                        self.banner_timer = 1.8;
                    }
                    _ => {}
                }
            } else if ctx_pressed && self.state == State::Play && !died {
                // self.state bisa baru berubah ke Story di frame ini (kill pemicu
                // bab) atau pemain baru mati/respawn: tombol konteks tidak
                // boleh menimpa dialog bab dengan Talk/memancing/menggali
                if let Some(npc) = fr.near_npc {
                    self.talk_npc = npc;
                    self.talk_line = 0;
                    self.state = State::Talk;
                    self.vel = vec2(0.0, 0.0);
                    play_sfx(&self.sounds, SND_BLIP, 0.8);
                } else if fr.near_water {
                    // lempar kail ke tile air terdekat
                    let (cx, cy) = ((self.hero_pos[self.leader].x / T).floor() as i32,
                                    (self.hero_pos[self.leader].y / T).floor() as i32);
                    let mut best: Option<Vec2> = None;
                    for dy in -3..=3 {
                        for dx in -3..=3 {
                            if is_water(cx + dx, cy + dy) {
                                let c = vec2((cx + dx) as f32 * T + 16.0,
                                             (cy + dy) as f32 * T + 16.0);
                                if best.map_or(true, |b| (c - self.hero_pos[self.leader]).length()
                                    < (b - self.hero_pos[self.leader]).length()) {
                                    best = Some(c);
                                }
                            }
                        }
                    }
                    if let Some(c) = best {
                        self.bobber = c;
                        self.fish_state = FishState::Wait;
                        self.fish_t = rand::gen_range(1.6, 4.2);
                        play_sfx(&self.sounds, SND_CAST, 0.8);
                        self.banner = "Menunggu self.ikan... tekan Tarik saat ada tanda seru!".into();
                        self.banner_timer = 2.2;
                    }
                } else {
                    // menggali tile di depan pemimpin
                    let d = self.hero_dir[self.leader];
                    let front = self.hero_pos[self.leader] + d * T;
                    let (tx, ty) = ((front.x / T).floor() as i32, (front.y / T).floor() as i32);
                    if !solid(tx, ty) && !is_path(tx, ty) && !self.edits.contains(&(tx, ty)) {
                        dig_insert(&mut self.edits, (tx, ty), self.hero_pos[self.leader]);
                        play_sfx(&self.sounds, SND_HIT, 0.35);
                        for i in 0..6 {
                            self.particles.push(Particle { pos: vec2(tx as f32 * T + 16.0, ty as f32 * T + 16.0),
                                vel: vec2((i as f32 - 2.5) * 36.0, -70.0 - i as f32 * 12.0),
                                life: 0.45, color: Color::new(0.55, 0.38, 0.22, 1.0) });
                        }
                    }
                }
            }
            for p in self.particles.iter_mut() {
                p.pos += p.vel * fr.dt;
                p.vel.y += 260.0 * fr.dt;
                p.life -= fr.dt;
            }
            self.particles.retain(|p| p.life > 0.0);
        }
        if self.state != State::Title {
            // kamera: smoothing eksponensial (bebas frame-rate) + look-ahead
            let lead = if self.state == State::Play { self.vel * 0.16 } else { vec2(0.0, 0.0) };
            let target_cam = self.hero_pos[self.leader] + lead - vec2(fr.view_w, VIEW_H) / 2.0;
            self.cam += (target_cam - self.cam) * (1.0 - (-fr.dt * 6.0).exp());
        }

    }

    // draw: dunia, entitas y-sort, efek, HUD, dialog. Tanpa mengubah
    // state permainan (hanya cache teks + daftar urut gambar).
    fn draw(&mut self, fr: &Frame) {
        // ---- gambar dunia top-down (FF I-VI + sentuhan HD-2D) ----
        let shake = self.trauma * self.trauma * 13.0;
        let shx = shake * (fr.time * 47.0).sin() + shake * 0.6 * (fr.time * 31.0).sin();
        let shy = shake * (fr.time * 53.0).cos();
        let sx = |wx: f32| (wx - self.cam.x) * fr.s + shx * fr.s;
        let sy = |wy: f32| fr.oy + (wy - self.cam.y) * fr.s + shy * fr.s;
        let bidx = biome((self.hero_pos[self.leader].x / T).floor() as i32);
        let biome_name = if in_village((self.hero_pos[self.leader].x / T).floor() as i32,
                                       (self.hero_pos[self.leader].y / T).floor() as i32) {
            "Desa Hikari"
        } else { ["Padang Rumput", "Hutan", "Gurun", "Salju", "Gunung Kuil"][bidx] };
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), biome_colors(bidx).1);
        let tiles_x = (fr.view_w / T).ceil() as i32 + 2;
        let tx0 = (self.cam.x / T).floor() as i32 - 1;
        let ty0 = (self.cam.y / T).floor() as i32 - 1;
        for ty in ty0..ty0 + 20 {
            for tx in tx0..tx0 + tiles_x {
                let gx = sx(tx as f32 * T);
                let gy = sy(ty as f32 * T);
                let tb = if in_village(tx, ty) { 0 } else { biome(tx) };
                let (base_c, base_d, accent_c) = biome_colors(tb);
                let checker = (tx + ty) % 2 == 0;
                draw_rectangle(gx, gy, T * fr.s + 1.0, T * fr.s + 1.0, if checker { base_c } else { base_d });
                if is_water(tx, ty) {
                    draw_rectangle(gx, gy, T * fr.s + 1.0, T * fr.s + 1.0, Color::new(0.22, 0.52, 0.85, 1.0));
                    let wob = (fr.time * 2.0 + (tx + ty) as f32).sin() * 3.0;
                    draw_line(gx + (4.0 + wob) * fr.s, gy + 12.0 * fr.s, gx + (18.0 + wob) * fr.s, gy + 12.0 * fr.s,
                        2.5 * fr.s, Color::new(0.65, 0.85, 1.0, 0.8));
                    draw_line(gx + (12.0 - wob) * fr.s, gy + 23.0 * fr.s, gx + (26.0 - wob) * fr.s, gy + 23.0 * fr.s,
                        2.5 * fr.s, Color::new(0.65, 0.85, 1.0, 0.6));
                    continue;
                }
                if is_path(tx, ty) {
                    draw_rectangle(gx, gy, T * fr.s + 1.0, T * fr.s + 1.0, Color::new(0.79, 0.65, 0.45, 1.0));
                    draw_ellipse(gx + (8.0 + (hash2(tx, ty) % 16) as f32) * fr.s, gy + 20.0 * fr.s,
                        7.0 * fr.s, 3.2 * fr.s, 0.0, Color::new(0.69, 0.56, 0.39, 1.0));
                    draw_circle(gx + (hash2(tx, ty) % 26) as f32 * fr.s, gy + 8.0 * fr.s, 2.0 * fr.s,
                        Color::new(0.69, 0.56, 0.39, 1.0));
                    continue;
                }
                if self.edits.contains(&(tx, ty)) { // lubang galian
                    draw_ellipse(gx + 16.0 * fr.s, gy + 17.0 * fr.s, 12.0 * fr.s, 7.0 * fr.s, 0.0,
                        Color::new(0.36, 0.24, 0.13, 1.0));
                    draw_ellipse(gx + 16.0 * fr.s, gy + 15.0 * fr.s, 9.0 * fr.s, 5.0 * fr.s, 0.0,
                        Color::new(0.22, 0.14, 0.08, 1.0));
                    continue;
                }
                match tb {
                    2 => {
                        draw_line(gx + 3.0 * fr.s, gy + 10.0 * fr.s, gx + 20.0 * fr.s, gy + 8.0 * fr.s, 2.0 * fr.s, base_d);
                        if hash2(tx, ty) % 100 < 20 {
                            draw_circle(gx + (6.0 + (hash2(tx, ty) % 20) as f32) * fr.s, gy + 22.0 * fr.s,
                                2.4 * fr.s, accent_c);
                        }
                    }
                    3 => {
                        for k in 0..3 {
                            draw_circle(gx + (hash2(tx, ty * 3 + k) % 28) as f32 * fr.s,
                                gy + (hash2(tx * 3 + k, ty) % 28) as f32 * fr.s, 1.7 * fr.s, WHITE);
                        }
                    }
                    4 => {
                        draw_rectangle_lines(gx + 2.0 * fr.s, gy + 2.0 * fr.s, 28.0 * fr.s, 28.0 * fr.s,
                            1.6 * fr.s, base_d);
                        if hash2(tx, ty) % 100 < 30 {
                            draw_ellipse(gx + (8.0 + (hash2(tx, ty) % 16) as f32) * fr.s,
                                gy + 22.0 * fr.s, 6.0 * fr.s, 3.0 * fr.s, 0.0, accent_c);
                        }
                        if hash2(tx, ty) % 100 < 22 { // kelopak sakura jatuh
                            draw_circle(gx + (6.0 + (hash2(tx, ty) / 7 % 20) as f32) * fr.s,
                                gy + (8.0 + (hash2(tx, ty) / 11 % 16) as f32) * fr.s, 2.2 * fr.s,
                                Color::new(0.96, 0.72, 0.80, 0.9));
                        }
                    }
                    _ => {
                        let sway = (fr.time * 2.2 + (tx + ty) as f32 * 1.3).sin() * 2.0;
                        for k in 0..3 {
                            let bx = gx + (5.0 + k as f32 * 10.0 + (hash2(tx, ty + k) % 5) as f32) * fr.s;
                            let by = gy + (10.0 + (hash2(tx + k, ty) % 16) as f32) * fr.s;
                            draw_line(bx, by, bx + sway * fr.s, by - 7.0 * fr.s, 2.2 * fr.s, accent_c);
                        }
                        if hash2(tx, ty) % 100 < 16 {
                            let fx = gx + (6.0 + (hash2(tx, ty) / 7 % 20) as f32) * fr.s;
                            let fy = gy + (8.0 + (hash2(tx, ty) / 11 % 16) as f32) * fr.s;
                            let fc = [Color::new(0.95, 0.55, 0.65, 1.0),
                                      Color::new(0.98, 0.85, 0.35, 1.0),
                                      Color::new(0.9, 0.9, 0.98, 1.0)][(hash2(tx, ty) / 13 % 3) as usize];
                            for p in 0..4 {
                                let a = p as f32 * std::f32::consts::FRAC_PI_2;
                                draw_circle(fx + a.cos() * 3.0 * fr.s, fy + a.sin() * 3.0 * fr.s, 2.4 * fr.s, fc);
                            }
                            draw_circle(fx, fy, 2.0 * fr.s, Color::new(0.98, 0.8, 0.3, 1.0));
                        }
                        if tb == 1 && hash2(tx, ty) % 100 < 12 {
                            let mx = gx + (8.0 + (hash2(tx, ty) / 11 % 16) as f32) * fr.s;
                            let my = gy + 20.0 * fr.s;
                            draw_rectangle(mx - 2.0 * fr.s, my - 6.0 * fr.s, 4.0 * fr.s, 6.0 * fr.s,
                                Color::new(0.95, 0.9, 0.8, 1.0));
                            draw_ellipse(mx, my - 7.0 * fr.s, 6.0 * fr.s, 3.6 * fr.s, 0.0,
                                Color::new(0.8, 0.3, 0.28, 1.0));
                            draw_circle(mx - 2.0 * fr.s, my - 8.0 * fr.s, 1.3 * fr.s, WHITE);
                        }
                    }
                }
            }
        }
        // pagar desa
        for tx in tx0..tx0 + tiles_x {
            for &fy in &[-1i32, 3] {
                if !(-2..=19).contains(&tx) || is_path(tx, fy) || NPCS.contains(&(tx, fy)) { continue; }
                if hash2(tx, fy) % 3 == 0 { continue; }
                let gx = sx(tx as f32 * T);
                let gy = sy(fy as f32 * T + T);
                draw_rectangle(gx + 2.0 * fr.s, gy - 20.0 * fr.s, 4.0 * fr.s, 20.0 * fr.s, Color::new(0.5, 0.35, 0.18, 1.0));
                draw_rectangle(gx + 26.0 * fr.s, gy - 20.0 * fr.s, 4.0 * fr.s, 20.0 * fr.s, Color::new(0.5, 0.35, 0.18, 1.0));
                draw_rectangle(gx, gy - 17.0 * fr.s, T * fr.s, 3.5 * fr.s, Color::new(0.6, 0.42, 0.22, 1.0));
                draw_rectangle(gx, gy - 9.0 * fr.s, T * fr.s, 3.5 * fr.s, Color::new(0.6, 0.42, 0.22, 1.0));
            }
        }
        // entitas urut y kaki (y-sort ala HD-2D)
        // kind: 0 rumah, 1 npc, 2 pohon, 3 sumur/lampu, 4 slime, 5 pengikut, 6 pemimpin
        self.items.clear();
        for (i, &(_hx, hy)) in HOUSES.iter().enumerate() {
            self.items.push(((hy + 2) as f32 * T, 0, i as i32, 0));
        }
        for (i, &(_nx, ny)) in NPCS.iter().enumerate() {
            self.items.push(((ny + 1) as f32 * T, 1, i as i32, 0));
        }
        for ty in ty0..ty0 + 20 {
            for tx in tx0..tx0 + tiles_x {
                if is_tree(tx, ty) { self.items.push(((ty + 1) as f32 * T, 2, tx, ty)); }
            }
        }
        self.items.push((3.0 * T, 3, 12, 2));
        self.items.push((1.0 * T, 3, 5, 0));
        self.items.push((1.0 * T, 3, 18, 0));
        for (i, sl) in self.slimes.iter().enumerate() { self.items.push((sl.pos.y, 4, i as i32, 0)); }
        self.items.push((self.hero_pos[1 - self.leader].y, 5, 0, 0));
        self.items.push((self.hero_pos[self.leader].y, 6, 0, 0));
        self.items.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        for &(_, kind, a, b) in &self.items {
            match kind {
                0 => {
                    let (hx, hy) = HOUSES[a as usize];
                    draw_house(sx(hx as f32 * T), sy((hy + 2) as f32 * T), fr.s, a as usize, fr.time);
                }
                1 => {
                    let (nx, ny) = NPCS[a as usize];
                    draw_npc(sx(nx as f32 * T + 16.0), sy((ny + 1) as f32 * T), fr.s, a as usize, fr.time);
                    if self.state == State::Play && fr.near_npc == Some(a as usize) {
                        let bob = (fr.time * 5.0).sin() * 2.5;
                        let px = sx(nx as f32 * T + 16.0);
                        let py = sy((ny + 1) as f32 * T) - (52.0 + bob) * fr.s;
                        draw_circle(px, py, 11.0 * fr.s, Color::new(1.0, 0.98, 0.92, 0.95));
                        draw_circle_lines(px, py, 11.0 * fr.s, 2.0 * fr.s,
                            Color::new(0.35, 0.28, 0.18, 0.9));
                        draw_text("!", px - 2.5 * fr.s, py + 6.0 * fr.s, 20.0 * fr.s,
                            Color::new(0.78, 0.30, 0.20, 1.0));
                    }
                }
                2 => {
                    let tb = if in_village(a, b) { 0 } else { biome(a) };
                    draw_tree(sx(a as f32 * T), sy((b + 1) as f32 * T), fr.s, tb, hash2(a, b), fr.time);
                }
                3 if a == 12 => { // sumur
                    let gy = sy(3.0 * T);
                    let gx = sx(12.0 * T);
                    shadow(gx + 16.0 * fr.s, gy + 2.0 * fr.s, 22.0, fr.s, 0.25);
                    draw_rectangle(gx - 4.0 * fr.s, gy - 22.0 * fr.s, 40.0 * fr.s, 22.0 * fr.s,
                        Color::new(0.6, 0.6, 0.64, 1.0));
                    draw_ellipse(gx + 16.0 * fr.s, gy - 22.0 * fr.s, 20.0 * fr.s, 6.0 * fr.s, 0.0,
                        Color::new(0.25, 0.45, 0.75, 1.0));
                    draw_rectangle(gx - 2.0 * fr.s, gy - 58.0 * fr.s, 5.0 * fr.s, 38.0 * fr.s,
                        Color::new(0.45, 0.3, 0.16, 1.0));
                    draw_rectangle(gx + 29.0 * fr.s, gy - 58.0 * fr.s, 5.0 * fr.s, 38.0 * fr.s,
                        Color::new(0.45, 0.3, 0.16, 1.0));
                    draw_triangle(vec2(gx - 8.0 * fr.s, gy - 56.0 * fr.s), vec2(gx + 40.0 * fr.s, gy - 56.0 * fr.s),
                        vec2(gx + 16.0 * fr.s, gy - 76.0 * fr.s), Color::new(0.65, 0.3, 0.22, 1.0));
                    draw_line(gx + 16.0 * fr.s, gy - 56.0 * fr.s, gx + 16.0 * fr.s, gy - 34.0 * fr.s, 2.0 * fr.s,
                        Color::new(0.35, 0.25, 0.15, 1.0));
                    draw_rectangle(gx + 10.0 * fr.s, gy - 34.0 * fr.s, 12.0 * fr.s, 10.0 * fr.s,
                        Color::new(0.55, 0.38, 0.2, 1.0));
                }
                3 => { // lampu desa
                    let gy = sy(T);
                    let gx = sx(a as f32 * T + 16.0);
                    shadow(gx, gy + 2.0 * fr.s, 9.0, fr.s, 0.25);
                    draw_rectangle(gx - 2.0 * fr.s, gy - 52.0 * fr.s, 4.0 * fr.s, 52.0 * fr.s,
                        Color::new(0.3, 0.22, 0.14, 1.0));
                    let flick = 0.85 + (fr.time * 7.0 + a as f32).sin() * 0.15;
                    draw_circle(gx, gy - 58.0 * fr.s, 20.0 * fr.s, Color::new(1.0, 0.82, 0.42, 0.20 * flick));
                    draw_rectangle(gx - 6.0 * fr.s, gy - 66.0 * fr.s, 12.0 * fr.s, 15.0 * fr.s,
                        Color::new(1.0, 0.85, 0.45, 1.0));
                    draw_rectangle_lines(gx - 6.0 * fr.s, gy - 66.0 * fr.s, 12.0 * fr.s, 15.0 * fr.s, 2.5 * fr.s,
                        Color::new(0.3, 0.22, 0.14, 1.0));
                    draw_triangle(vec2(gx - 9.0 * fr.s, gy - 66.0 * fr.s), vec2(gx + 9.0 * fr.s, gy - 66.0 * fr.s),
                        vec2(gx, gy - 74.0 * fr.s), Color::new(0.55, 0.25, 0.2, 1.0));
                }
                4 => {
                    let sl = &self.slimes[a as usize];
                    shadow(sx(sl.pos.x), sy(sl.pos.y) + 2.0 * fr.s, 15.0, fr.s, 0.30);
                    // self.squash per self.state AI: telegraph terbaca sebelum menyerang
                    let sq = match sl.state {
                        SlimeState::Alert => 0.30,
                        SlimeState::Windup => 0.38,
                        SlimeState::Lunge => -0.22,
                        SlimeState::Recover => 0.22,
                        _ if sl.vel.length() < 25.0 => 0.16,
                        _ => -0.10,
                    };
                    let windup_tint = sl.state == SlimeState::Windup
                        && (fr.time * 10.0) as i32 % 2 == 0;
                    let sc = if sl.brute { 1.45 } else { 1.0 };
                    let c = if sl.flash > 0.0 { WHITE }
                        else if windup_tint { Color::new(0.95, 0.55, 0.30, 1.0) }
                        else if sl.brute { Color::new(0.72, 0.38, 0.78, 1.0) }
                        else { Color::new(0.42, 0.85, 0.35, 1.0) };
                    let cd = if sl.flash > 0.0 { WHITE }
                        else if windup_tint { Color::new(0.85, 0.42, 0.22, 1.0) }
                        else if sl.brute { Color::new(0.52, 0.26, 0.60, 1.0) }
                        else { Color::new(0.28, 0.68, 0.26, 1.0) };
                    draw_ellipse(sx(sl.pos.x), sy(sl.pos.y) - 10.0 * sc * (1.0 - sq) * fr.s,
                        16.0 * sc * (1.0 + sq * 0.6) * fr.s, 12.0 * sc * (1.0 - sq) * fr.s, 0.0, c);
                    draw_ellipse(sx(sl.pos.x), sy(sl.pos.y) - 4.0 * fr.s, 13.0 * sc * fr.s, 5.0 * fr.s, 0.0, cd);
                    if sl.brute { // tanduk + alis marah: varian terbaca sekilas
                        for sgn in [-1.0f32, 1.0] {
                            draw_triangle(
                                vec2(sx(sl.pos.x + sgn * 10.0), sy(sl.pos.y) - 20.0 * fr.s),
                                vec2(sx(sl.pos.x + sgn * 16.0), sy(sl.pos.y) - 18.0 * fr.s),
                                vec2(sx(sl.pos.x + sgn * 15.0), sy(sl.pos.y) - 32.0 * fr.s),
                                Color::new(0.92, 0.86, 0.72, 1.0));
                            draw_line(sx(sl.pos.x + sgn * 2.0), sy(sl.pos.y) - 21.0 * fr.s,
                                sx(sl.pos.x + sgn * 9.0), sy(sl.pos.y) - 17.0 * fr.s, 3.0 * fr.s, BLACK);
                        }
                    }
                    draw_ellipse(sx(sl.pos.x - 6.0), sy(sl.pos.y) - 17.0 * (1.0 - sq) * fr.s,
                        5.0 * fr.s, 3.0 * fr.s, -0.5, Color::new(1.0, 1.0, 1.0, 0.55));
                    let look = (self.hero_pos[self.leader].x - sl.pos.x).signum() * 2.0;
                    draw_circle(sx(sl.pos.x - 5.0 + look), sy(sl.pos.y) - 12.0 * (1.0 - sq) * fr.s, 2.6 * fr.s, BLACK);
                    draw_circle(sx(sl.pos.x + 5.0 + look), sy(sl.pos.y) - 12.0 * (1.0 - sq) * fr.s, 2.6 * fr.s, BLACK);
                    draw_circle(sx(sl.pos.x - 9.0), sy(sl.pos.y) - 8.0 * fr.s, 2.6 * fr.s,
                        Color::new(0.95, 0.6, 0.6, 0.7));
                    draw_circle(sx(sl.pos.x + 9.0), sy(sl.pos.y) - 8.0 * fr.s, 2.6 * fr.s,
                        Color::new(0.95, 0.6, 0.6, 0.7));
                    draw_rectangle(sx(sl.pos.x - 14.0 * sc), sy(sl.pos.y) - (30.0 + 8.0 * sc) * fr.s,
                        28.0 * sc * fr.s, 4.5 * fr.s, Color::new(0.0, 0.0, 0.0, 0.5));
                    draw_rectangle(sx(sl.pos.x - 14.0 * sc), sy(sl.pos.y) - (30.0 + 8.0 * sc) * fr.s,
                        28.0 * sc * fr.s * (sl.hp as f32 / sl.max_hp as f32).clamp(0.0, 1.0), 4.5 * fr.s, RED);
                    if sl.state == SlimeState::Alert { // tanda sadar "!"
                        let bob = (fr.time * 8.0).sin() * 2.0;
                        draw_text("!", sx(sl.pos.x) - 3.0 * fr.s,
                            sy(sl.pos.y) - (40.0 + bob) * fr.s, 26.0 * fr.s,
                            Color::new(1.0, 0.85, 0.25, 1.0));
                    }
                    if sl.cue_mark_t > 0.0 {
                        // penanda visual parry sinkron denting: cincin
                        // putih-emas MENYEMPIT ke badan musuh selama lead
                        // 0,32 dtk + "!" besar = tekan Parry SEKARANG.
                        // Beda bahasa dari kedip oranye (ancang-ancang)
                        // dan cincin emas mengembang (parry berhasil).
                        let f = 1.0 - (sl.cue_mark_t / PARRY_CUE_LEAD).clamp(0.0, 1.0);
                        let rad = (64.0 - 30.0 * f) * sc;
                        let a = 0.95 - 0.35 * f;
                        draw_circle_lines(sx(sl.pos.x), sy(sl.pos.y) - 12.0 * fr.s,
                            rad * fr.s, 5.0 * fr.s, Color::new(1.0, 0.85, 0.35, a));
                        draw_circle_lines(sx(sl.pos.x), sy(sl.pos.y) - 12.0 * fr.s,
                            (rad - 8.0) * fr.s, 2.5 * fr.s, Color::new(1.0, 1.0, 1.0, a));
                        let pop = 1.35 - 0.35 * f;
                        draw_text("!", sx(sl.pos.x) - 5.0 * fr.s,
                            sy(sl.pos.y) - (46.0 * sc + 6.0) * fr.s, 36.0 * fr.s * pop,
                            Color::new(1.0, 0.95, 0.80, a));
                    }
                }
                5 => { // pendamping: senjata khasnya + pose serang + seruan
                    let f = 1 - self.leader;
                    // senjata jarak jauh khas pendamping: Muse busur, Hana tongkat
                    let sig = if f == 0 { 2 } else { 3 };
                    let atk = if self.comp_atk > 0.0 { 1.0 - self.comp_atk / 0.16 } else { -1.0 };
                    draw_hero(f, sx(self.hero_pos[f].x), sy(self.hero_pos[f].y), fr.s, self.hero_dir[f],
                        self.hero_walk[f], self.follower_speed, atk, sig, fr.time,
                        self.lean[f], self.squash[f], false, false, 0);
                    if self.callout_t > 0.0 && self.state == State::Play {
                        let tw = measure_text(&self.callout, None, (19.0 * fr.s) as u16, 1.0).width;
                        let bx = sx(self.hero_pos[f].x) - tw / 2.0 - 10.0 * fr.s;
                        let by = sy(self.hero_pos[f].y) - 96.0 * fr.s;
                        draw_rectangle(bx, by, tw + 20.0 * fr.s, 30.0 * fr.s,
                            Color::new(1.0, 0.98, 0.92, 0.94));
                        draw_rectangle_lines(bx, by, tw + 20.0 * fr.s, 30.0 * fr.s, 2.0 * fr.s,
                            Color::new(0.35, 0.28, 0.18, 0.9));
                        draw_triangle(vec2(sx(self.hero_pos[f].x) - 6.0 * fr.s, by + 30.0 * fr.s),
                            vec2(sx(self.hero_pos[f].x) + 6.0 * fr.s, by + 30.0 * fr.s),
                            vec2(sx(self.hero_pos[f].x), by + 40.0 * fr.s),
                            Color::new(1.0, 0.98, 0.92, 0.94));
                        draw_text(&self.callout, bx + 10.0 * fr.s, by + 21.0 * fr.s, 19.0 * fr.s,
                            Color::new(0.16, 0.14, 0.20, 1.0));
                    }
                }
                _ => { // pemimpin: senjata terpilih, kedip saat kebal (hanya di Play)
                    if self.state != State::Play || self.invuln <= 0.0 || self.counter_t > 0.0
                        || (fr.time * 4.0) as i32 % 2 == 0 {
                        let atk = if self.slash > 0.0 {
                            (1.0 - self.slash / self.slash_dur).clamp(0.0, 1.0)
                        } else { -1.0 };
                        draw_hero(self.leader, sx(self.hero_pos[self.leader].x), sy(self.hero_pos[self.leader].y), fr.s,
                            self.hero_dir[self.leader], self.hero_walk[self.leader],
                            (self.vel.length() / MOVE_SPEED).clamp(0.0, 1.0), atk, self.weapon, fr.time,
                            self.lean[self.leader], self.squash[self.leader],
                            self.state == State::Play && (self.parry_t > 0.0 || self.blocking),
                            self.state == State::Play && self.blocking, self.swing_step);
                    }
                }
            }
        }
        // efek self.slash ke arah hadap (inti putih + pijar cyan) dengan jejak
        // bilah ghost di belakang ayunan; arah/besar arc mengikuti langkah
        // combo pedang (horizontal -> backhand terbalik -> overhead besar)
        if self.slash > 0.0 && self.weapon <= 1 {
            let c = self.hero_pos[self.leader] - vec2(0.0, 16.0);
            let dir = self.hero_dir[self.leader];
            let a = (self.slash / self.slash_dur).min(1.0);
            let base_ang = dir.y.atan2(dir.x);
            let (rad, sweep, sign) = if self.weapon == 1 { (100.0, 0.9, 1.0) }
                else { match self.swing_step {
                    1 => (66.0, 2.6, -1.0),
                    2 => (78.0, 3.2, 1.0),
                    _ => (62.0, 2.6, 1.0),
                } };
            // counter hasil parry: arc emas (gradient counter ala Exp. 33)
            for ghost in (0..3).rev() {
                let ga = (a + ghost as f32 * 0.16).min(1.0); // posisi lebih awal
                let fade = a * (1.0 - ghost as f32 * 0.32);
                let glow = if self.counter_swing {
                        Color::new(1.0, 0.82, 0.30, fade * 0.55)
                    } else { Color::new(0.55, 0.9, 1.0, fade * 0.45) };
                for (thick, col) in [(13.0, glow),
                        (6.0, Color::new(1.0, 1.0, 1.0, fade))] {
                    let mut prev: Option<Vec2> = None;
                    for i in 0..=12 {
                        let ang = base_ang + sign * (-sweep / 2.0
                            + (1.0 - ga) * sweep + i as f32 * sweep / 40.0);
                        let p = vec2(sx(c.x + ang.cos() * rad),
                                     sy(c.y + ang.sin() * rad));
                        if let Some(q) = prev {
                            draw_line(q.x, q.y, p.x, p.y, thick * fr.s, col);
                        }
                        prev = Some(p);
                    }
                }
            }
        }
        for p in &self.projs {
            if p.magic {
                draw_circle(sx(p.pos.x), sy(p.pos.y), 13.0 * fr.s, Color::new(0.7, 0.4, 1.0, 0.35));
                draw_circle(sx(p.pos.x), sy(p.pos.y), 7.0 * fr.s, PURPLE);
                draw_circle(sx(p.pos.x), sy(p.pos.y), 3.5 * fr.s, WHITE);
            } else {
                let d = p.vel.normalize_or_zero();
                draw_line(sx(p.pos.x - d.x * 18.0), sy(p.pos.y - d.y * 18.0),
                    sx(p.pos.x), sy(p.pos.y), 3.0 * fr.s, Color::new(0.5, 0.34, 0.16, 1.0));
                draw_circle(sx(p.pos.x), sy(p.pos.y), 3.5 * fr.s, Color::new(0.88, 0.9, 0.95, 1.0));
            }
        }
        for p in &self.particles {
            draw_rectangle(sx(p.pos.x), sy(p.pos.y), 5.0 * fr.s, 5.0 * fr.s,
                Color::new(p.color.r, p.color.g, p.color.b, (p.life * 2.0).clamp(0.0, 1.0)));
        }
        // cincin efek mengembang (parry emas / skill pedang / ledakan sihir)
        for (pos, age, col) in &self.rings {
            let f = age / 0.38;
            let rad = 18.0 + f * 105.0;
            draw_circle_lines(sx(pos.x), sy(pos.y), rad * fr.s, 6.0 * fr.s * (1.0 - f) + 1.0,
                Color::new(col.r, col.g, col.b, (1.0 - f) * 0.9));
            draw_circle_lines(sx(pos.x), sy(pos.y), rad * 0.72 * fr.s, 3.0 * fr.s,
                Color::new(1.0, 1.0, 1.0, (1.0 - f) * 0.8));
        }
        if self.state == State::Play && (self.parry_t > 0.0 || self.blocking) {
            // busur tangkis (jendela parry, cyan) / busur guard (block,
            // baja-emas selebar kerucut depan +-100 derajat supaya arah
            // yang tertahan terbaca; belakang busur = lolos)
            let c = self.hero_pos[self.leader] - vec2(0.0, 16.0);
            let base_ang = self.hero_dir[self.leader].y.atan2(self.hero_dir[self.leader].x);
            let (half, rad, col) = if self.blocking {
                (1.75, 46.0, Color::new(0.85, 0.72, 0.38, 0.55))
            } else {
                (1.0, 40.0, Color::new(0.65, 0.92, 1.0, 0.85))
            };
            let mut prev: Option<Vec2> = None;
            for i in 0..=14 {
                let ang = base_ang - half + i as f32 * (2.0 * half / 14.0);
                let p = vec2(sx(c.x + ang.cos() * rad), sy(c.y + ang.sin() * rad));
                if let Some(q) = prev {
                    draw_line(q.x, q.y, p.x, p.y, 5.0 * fr.s, col);
                }
                prev = Some(p);
            }
        }
        if self.state == State::Play && self.guard_break_t > 0.0 {
            // bintang pusing di atas kepala selama stagger guard break
            for i in 0..3 {
                let a = fr.time * 7.0 + i as f32 * std::f32::consts::TAU / 3.0;
                draw_circle(sx(self.hero_pos[self.leader].x) + a.cos() * 20.0 * fr.s,
                    sy(self.hero_pos[self.leader].y) - 66.0 * fr.s + a.sin() * 6.0 * fr.s,
                    4.5 * fr.s, Color::new(1.0, 0.85, 0.30, 1.0));
            }
        }
        if self.state == State::Play && self.counter_t > 0.0 {
            // penanda counter siap: teks emas berdenyut di atas kepala
            let pulse = 1.0 + (fr.time * 10.0).sin() * 0.12;
            let fs = 24.0 * fr.s * pulse;
            let tw = measure_text("COUNTER!", None, fs as u16, 1.0).width;
            draw_text("COUNTER!", sx(self.hero_pos[self.leader].x) - tw / 2.0,
                sy(self.hero_pos[self.leader].y) - 72.0 * fr.s, fs,
                Color::new(1.0, 0.82, 0.30, 1.0));
        }
        if self.parry_fx_t > 0.0 {
            // kilat parry sesaat (sekali per keberhasilan, self.cooldown membatasi)
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
                Color::new(1.0, 0.95, 0.80, 0.20 * (self.parry_fx_t / 0.30)));
        }
        if self.fish_state != FishState::Idle && self.state == State::Play {
            let hand = self.hero_pos[self.leader] - vec2(0.0, 20.0);
            let dip = if self.fish_state == FishState::Bite { 5.0 } else { (fr.time * 3.0).sin() * 1.5 };
            draw_line(sx(hand.x), sy(hand.y), sx(self.bobber.x), sy(self.bobber.y) + dip * fr.s,
                1.6 * fr.s, Color::new(1.0, 1.0, 1.0, 0.85));
            let ripple = 8.0 + (fr.time * 2.4).fract() * 16.0;
            draw_ellipse_lines(sx(self.bobber.x), sy(self.bobber.y) + 2.0 * fr.s, ripple * fr.s,
                ripple * 0.35 * fr.s, 0.0, 2.0 * fr.s, Color::new(0.75, 0.9, 1.0, 0.7));
            draw_circle(sx(self.bobber.x), sy(self.bobber.y) + dip * fr.s, 5.0 * fr.s, RED);
            draw_circle(sx(self.bobber.x), sy(self.bobber.y) + (dip - 3.0) * fr.s, 3.4 * fr.s, WHITE);
            if self.fish_state == FishState::Bite {
                let bob = (fr.time * 10.0).sin() * 3.0;
                draw_text("!", sx(self.bobber.x) - 4.0 * fr.s, sy(self.bobber.y) - (22.0 + bob) * fr.s,
                    34.0 * fr.s, Color::new(1.0, 0.85, 0.25, 1.0));
            }
        }
        // bayangan awan melayang + overlay hangat + vignette (rasa HD-2D)
        for i in 0..3 {
            let span = fr.view_w + 500.0;
            let cxw = ((i as f32 * 340.0 - self.cam.x * 0.6 + fr.time * 14.0).rem_euclid(span)) - 250.0;
            let cyw = 90.0 + i as f32 * 190.0;
            draw_ellipse(cxw * fr.s, fr.oy + cyw * fr.s, 150.0 * fr.s, 52.0 * fr.s, 0.0,
                Color::new(0.10, 0.16, 0.30, 0.10));
        }
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(1.0, 0.88, 0.66, 0.06));
        for i in 0..6 {
            let f = i as f32;
            let a = 0.15 * (1.0 - f / 6.0);
            let d = f * 16.0 * fr.s;
            draw_rectangle(0.0, d, screen_width(), 16.0 * fr.s + 1.0, Color::new(0.08, 0.06, 0.18, a * 0.7));
            draw_rectangle(0.0, screen_height() - d - 16.0 * fr.s, screen_width(), 16.0 * fr.s + 1.0,
                Color::new(0.08, 0.06, 0.18, a));
            draw_rectangle(d, 0.0, 16.0 * fr.s + 1.0, screen_height(), Color::new(0.08, 0.06, 0.18, a * 0.8));
            draw_rectangle(screen_width() - d - 16.0 * fr.s, 0.0, 16.0 * fr.s + 1.0, screen_height(),
                Color::new(0.08, 0.06, 0.18, a * 0.8));
        }
        // HUD panel FF: dua karakter + HP + senjata
        ff_panel(10.0 * fr.s, fr.oy + 10.0 * fr.s, 330.0 * fr.s, 92.0 * fr.s, fr.s);
        draw_text(HEROES[self.leader], 26.0 * fr.s, fr.oy + 36.0 * fr.s, 23.0 * fr.s, WHITE);
        draw_text(&format!("HP {}/10", self.hp), 215.0 * fr.s, fr.oy + 36.0 * fr.s, 22.0 * fr.s,
            Color::new(1.0, 0.92, 0.55, 1.0));
        draw_rectangle(26.0 * fr.s, fr.oy + 44.0 * fr.s, 180.0 * fr.s, 11.0 * fr.s, Color::new(0.1, 0.1, 0.2, 0.9));
        let hp_c = if self.hp > 5 { Color::new(0.35, 0.9, 0.4, 1.0) }
            else if self.hp > 2 { Color::new(0.95, 0.8, 0.3, 1.0) } else { RED };
        draw_rectangle(26.0 * fr.s, fr.oy + 44.0 * fr.s, 180.0 * fr.s * self.hp as f32 / 10.0, 11.0 * fr.s, hp_c);
        // bar self.stamina di bawah HP (panel sama, layout terverifikasi utuh):
        // cyan penuh, kuning menipis, merah berkedip saat guard break
        draw_rectangle(26.0 * fr.s, fr.oy + 58.0 * fr.s, 180.0 * fr.s, 8.0 * fr.s, Color::new(0.1, 0.1, 0.2, 0.9));
        let st_c = if self.guard_break_t > 0.0 {
                if (fr.time * 8.0) as i32 % 2 == 0 { RED } else { Color::new(0.6, 0.15, 0.15, 1.0) }
            } else if self.stamina < 30.0 { Color::new(0.95, 0.75, 0.30, 1.0) }
            else { Color::new(0.40, 0.85, 0.95, 1.0) };
        draw_rectangle(26.0 * fr.s, fr.oy + 58.0 * fr.s,
            180.0 * fr.s * (self.stamina / STAMINA_MAX).clamp(0.0, 1.0), 8.0 * fr.s, st_c);
        draw_text("ST", 212.0 * fr.s, fr.oy + 66.0 * fr.s, 15.0 * fr.s,
            Color::new(0.75, 0.92, 1.0, 1.0));
        draw_text(&format!("{}  Bahan {}  Ikan {}", WEAPONS[self.weapon].0, self.bahan, self.ikan),
            26.0 * fr.s, fr.oy + 84.0 * fr.s, 19.0 * fr.s, WHITE);
        let target = (self.chapter as i32 + 1) * 3;
        let quest = if self.chapter + 1 < CHAPTERS.len() {
            format!("Bab {} • {} • Pelajaran {}/{}", self.chapter + 1, biome_name, self.kills, target)
        } else {
            format!("Bab {} • {} • Pelajaran: {}", self.chapter + 1, biome_name, self.kills)
        };
        let qw = measure_text(&quest, None, (21.0 * fr.s) as u16, 1.0).width;
        ff_panel(fr.view_w * fr.s - qw - 46.0 * fr.s, fr.oy + 10.0 * fr.s, qw + 36.0 * fr.s, 40.0 * fr.s, fr.s);
        draw_text(&quest, fr.view_w * fr.s - qw - 28.0 * fr.s, fr.oy + 37.0 * fr.s, 21.0 * fr.s, WHITE);
        if self.banner_timer > 0.0 && self.state == State::Play {
            let a = (self.banner_timer / 0.6).clamp(0.0, 1.0);
            let bw = measure_text(&self.banner, None, (23.0 * fr.s) as u16, 1.0).width;
            draw_rectangle((fr.view_w * fr.s - bw) / 2.0 - 16.0 * fr.s, fr.oy + 116.0 * fr.s,
                bw + 32.0 * fr.s, 42.0 * fr.s, Color::new(0.05, 0.08, 0.3, 0.78 * a));
            draw_rectangle_lines((fr.view_w * fr.s - bw) / 2.0 - 16.0 * fr.s, fr.oy + 116.0 * fr.s,
                bw + 32.0 * fr.s, 42.0 * fr.s, 2.5 * fr.s, Color::new(1.0, 0.92, 0.55, a));
            draw_text(&self.banner, (fr.view_w * fr.s - bw) / 2.0, fr.oy + 144.0 * fr.s, 23.0 * fr.s,
                Color::new(1.0, 0.96, 0.75, a));
        }
        if self.state == State::Play {
            for i in 0..2 { // pill pengaturan kontrol (layout kidal + ukuran)
                draw_rectangle(fr.pills[i].0, fr.pill_y, fr.pills[i].1, fr.pill_h,
                    Color::new(0.05, 0.10, 0.38, 0.55));
                draw_rectangle_lines(fr.pills[i].0, fr.pill_y, fr.pills[i].1, fr.pill_h, 2.0 * fr.s,
                    Color::new(1.0, 1.0, 1.0, 0.6));
                draw_text(&self.pill_cache.as_ref().unwrap().3[i], fr.pills[i].0 + 15.0 * fr.s, fr.pill_y + fr.pill_h * 0.68,
                    19.0 * fr.s, WHITE);
            }
            let base = if self.joy_id.is_some() { self.joy_origin } else { fr.joy_home };
            let base_a = if self.joy_id.is_some() { 0.30 } else { 0.16 };
            draw_circle(base.x, base.y, fr.joy_r, Color::new(0.05, 0.08, 0.25, base_a));
            draw_circle_lines(base.x, base.y, fr.joy_r, 3.0 * fr.s, Color::new(1.0, 1.0, 1.0, base_a + 0.25));
            draw_circle_lines(base.x, base.y, fr.joy_r * 0.55, 2.0 * fr.s, Color::new(1.0, 1.0, 1.0, base_a * 0.7));
            let knob = if self.joy_id.is_some() {
                base + (self.joy_pos - self.joy_origin).clamp_length_max(fr.joy_r)
            } else { base };
            draw_circle(knob.x, knob.y, 34.0 * fr.s * self.btn_scale, Color::new(0.15, 0.25, 0.65, 0.55));
            draw_circle_lines(knob.x, knob.y, 34.0 * fr.s * self.btn_scale, 3.0 * fr.s,
                Color::new(1.0, 1.0, 1.0, 0.75));
            draw_circle(knob.x - 10.0 * fr.s, knob.y - 12.0 * fr.s, 9.0 * fr.s, Color::new(1.0, 1.0, 1.0, 0.35));
            for i in 0..7 {
                let (bx, by) = fr.btns[i];
                let r = fr.btn_r[i] * fr.s * if fr.held[i] { 0.92 } else { 1.0 };
                let a = if fr.held[i] { 0.62 } else { 0.38 };
                draw_circle(bx, by, r, Color::new(0.05, 0.10, 0.38, a));
                draw_circle_lines(bx, by, r, 3.0 * fr.s, Color::new(1.0, 1.0, 1.0, a + 0.35));
                if i == 4 && self.cmd_cd > 0.0 {
                    // overlay self.cooldown perintah: cakram gelap menyusut
                    draw_circle(bx, by, r * (self.cmd_cd / 7.0).clamp(0.0, 1.0),
                        Color::new(0.02, 0.03, 0.10, 0.55));
                }
                if i == 6 && self.skill_cd[self.weapon] > 0.0 {
                    draw_circle(bx, by, r * (self.skill_cd[self.weapon]
                        / skill_cooldown(self.weapon)).clamp(0.0, 1.0),
                        Color::new(0.02, 0.03, 0.10, 0.55));
                }
                if i == 5 {
                    if self.guard_break_t > 0.0 { // stagger: cakram merah menyusut
                        draw_circle(bx, by,
                            r * (self.guard_break_t / GUARD_BREAK_T).clamp(0.0, 1.0),
                            Color::new(0.55, 0.08, 0.08, 0.60));
                    } else if self.blocking { // guard naik: cincin baja-emas
                        draw_circle_lines(bx, by, r * 1.12, 4.5 * fr.s,
                            Color::new(0.85, 0.72, 0.38, 0.95));
                    } else if self.parry_t > 0.0 { // jendela tangkis: cincin cyan
                        draw_circle_lines(bx, by, r * 1.12, 4.0 * fr.s,
                            Color::new(0.65, 0.92, 1.0, 0.95));
                    } else if self.block_recover > 0.0 { // recovery lepas tameng
                        draw_circle(bx, by, r * (self.block_recover / BLOCK_RECOVERY).clamp(0.0, 1.0),
                            Color::new(0.02, 0.03, 0.10, 0.55));
                    } else if self.parry_cd > 0.0 { // recovery parry
                        draw_circle(bx, by, r * (self.parry_cd / PARRY_RECOVERY).clamp(0.0, 1.0),
                            Color::new(0.02, 0.03, 0.10, 0.55));
                    }
                }
                let fs = fr.btn_r[i] * fr.s * 0.36;
                let lw = measure_text(fr.labels[i], None, fs as u16, 1.0).width;
                draw_text(fr.labels[i], bx - lw / 2.0, by + fs * 0.36, fs, WHITE);
            }
        } else {
            let box_y = fr.oy + VIEW_H * fr.s - 156.0 * fr.s;
            ff_panel(28.0 * fr.s, box_y, fr.view_w * fr.s - 56.0 * fr.s, 136.0 * fr.s, fr.s);
            let (panel_title, panel_text) = if self.state == State::Talk {
                (NPC_NAMES[self.talk_npc].to_string(),
                 npc_lines(self.talk_npc, self.chapter)[self.talk_line.min(2)])
            } else {
                (format!("Bab {} — Muse N One", self.chapter + 1),
                 CHAPTERS[self.chapter][self.line.min(CHAPTERS[self.chapter].len() - 1)])
            };
            draw_text(&panel_title,
                52.0 * fr.s, box_y + 36.0 * fr.s, 22.0 * fr.s, Color::new(1.0, 0.92, 0.55, 1.0));
            // wrap hanya saat baris/lebar berubah (dulu: alokasi per kata
            // per frame selama dialog tampil)
            let wrap_key = (self.state == State::Talk, self.chapter, self.line, self.talk_npc,
                self.talk_line, (fr.view_w * fr.s) as i32, (fr.s * 1000.0) as i32);
            if self.wrap_cache.as_ref().map_or(true, |c| c.0 != wrap_key) {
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
                self.wrap_cache = Some((wrap_key, lines));
            }
            let lines = &self.wrap_cache.as_ref().unwrap().1;
            for (i, l) in lines.iter().enumerate() {
                draw_text(l, 52.0 * fr.s, box_y + (74.0 + i as f32 * 30.0) * fr.s, 24.0 * fr.s, WHITE);
            }
            if (fr.time * 2.0) as i32 % 2 == 0 {
                draw_text("Ketuk untuk lanjut >",
                    fr.view_w * fr.s - 252.0 * fr.s, box_y + 118.0 * fr.s, 20.0 * fr.s,
                    Color::new(0.8, 0.88, 1.0, 1.0));
            }
        }
    }
}

#[macroquad::main("Muse N One")]
async fn main() {
    let mut game = Game::new().await;
    loop { game.frame().await; }
}

#[cfg(test)]
mod tests;
