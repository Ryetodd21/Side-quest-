pub(crate) use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
pub(crate) use macroquad::prelude::*;
pub(crate) use std::collections::{HashSet, VecDeque};

// Muse N One — JRPG pixel top-down ala Final Fantasy I-VI, sentuhan HD-2D.
// Dua karakter bergantian dimainkan; yang tidak aktif mengikuti (party ala FF).
// Struktur: content (cerita) | combat (aturan tempur murni) | world
// (tile/biome/memancing) | save | audio (sintesis) | draw (gambar/layout).
// main.rs = Game (state, sub-struct per sistem) + Frame (input/layout
// entitas dinamis (slime/proyektil/partikel/cincin) hidup di ECS (ecs.rs);
// per frame) + sistem begin_frame (input+timer) -> update -> draw;
// aturan murni di modul.
mod audio;
mod combat;
mod content;
mod draw;
mod ecs;
mod save;
mod sprites;
mod world;
pub(crate) use audio::*;
pub(crate) use combat::*;
pub(crate) use content::*;
pub(crate) use draw::*;
pub(crate) use ecs::*;
pub(crate) use save::*;
pub(crate) use sprites::*;
pub(crate) use world::*;

const T: f32 = 32.0;
const VIEW_W: f32 = 25.0 * T;
const VIEW_H: f32 = 18.0 * T;

#[derive(PartialEq, Clone, Copy)]
enum State { Title, Story, Play, Talk }

// dunia: lubang galian + entitas urut gambar
struct TileWorld {
    edits: HashSet<(i32, i32)>,
    items: Vec<(f32, u8, i32, i32)>,
}

// pemain: dua hero, pemimpin, gerak, kamera, joystick
struct Player {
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
    anim_speed: [f32; 2], // blend amplitudo jalan (start/stop halus)
    sway: [f32; 2],       // pegas secondary motion rambut/kain
    sway_v: [f32; 2],
    face_x: [f32; 2],     // cermin hadap terhaluskan (belok tanpa snap)
    hurt_t: [f32; 2],     // timer pose hurt (visual saja)
    hurt: [Vec2; 2],      // x recoil layar x amplitudo, y amplitudo
}

// cerita/progres: state, bab, senjata, HP, bahan, memancing, NPC
struct Progress {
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
}

// musuh + proyektil + efek
struct Entities {
    world: World, // ECS: slime/brute, proyektil, partikel, cincin efek
    spawn_timer: f32,
}

// tempur: cooldown, buffer, banner, trauma, hit-stop, gate
struct Combat {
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
}

// pendamping ala Atreus: tembakan, volley perintah, seruan
struct Companion {
    comp_cd: f32,
    cmd_cd: f32,
    comp_atk: f32,
    volley: i32,
    volley_t: f32,
    callout: String,
    callout_t: f32,
    callout_cd: f32,
    low_hp_warned: bool,
    dash_t: f32,      // dash pendamping (mengejar/menghindar, lihat combat.rs)
    dash_cd: f32,
    dash_dir: Vec2,
    dash_ghost_t: f32,
}

// parry/block/stamina/combo/skill
struct Guard {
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
    skill_t: f32, // timer pose skill (visual saja, seumur slash skill)
    bow_draw_t: f32, // lama menarik tali panah; 0 = tidak sedang menarik
    dash_t: f32,
    dash_cd: f32,
    dash_buf: f32,
    dash_dir: Vec2,
    dash_ghost_t: f32,
    dash_ghosts: Vec<(Vec2, usize, usize, f32, Vec2, f32)>,
}

// pengaturan kontrol + audio + cache teks statis
struct Settings {
    mirror: bool,
    btn_scale: f32,
    sounds: Vec<Option<Sound>>,
    sprites: SpriteAtlas, // atlas pixel-data karakter/NPC (startup)
    pill_cache: Option<(bool, i32, i32, [String; 2], [f32; 2])>,
    wrap_cache: Option<((bool, usize, usize, usize, usize, i32, i32), Vec<String>)>,
}

// State permainan utuh: Game mengomposisi sub-struct per sistem
// (kepemilikan state jelas per sistem, tanpa ECS/framework --
// update/draw mengakses lewat sub-struct, borrow per-field).
struct Game {
    world: TileWorld,
    player: Player,
    progress: Progress,
    entities: Entities,
    combat: Combat,
    companion: Companion,
    guard: Guard,
    settings: Settings,
}

// Data per-frame hasil input/layout: dihitung sekali di begin_frame,
// dipakai update lalu draw (tidak disimpan antar-frame).
struct Frame {
    dt: f32,
    time: f32,
    s: f32,
    view_w: f32,
    oy: f32,
    btns: [(f32, f32); 8],
    btn_r: [f32; 8],
    joy_home: Vec2,
    joy_r: f32,
    labels: [&'static str; 8],
    pills: [(f32, f32); 2],
    pill_y: f32,
    pill_h: f32,
    held: [bool; 8],
    pressed: [bool; 8],
    joy: Vec2,
    advance: bool,
    parry_edge: bool,
    near_npc: Option<usize>,
    near_water: bool,
}

// semburan debu dash (game-feel, tier kecil): menyembur ke belakang
// arah dash, bahasa yang sama untuk pemain dan pendamping; warna
// pendamping ditint halus per karakter supaya terbaca siapa yang dash.
fn dash_dust(world: &mut World, pos: Vec2, dir: Vec2, color: Color) {
    for i in 0..9 {
        let spread = (i as f32 - 4.0) * 0.14;
        let back = vec2(-dir.x - dir.y * spread, -dir.y + dir.x * spread);
        world.spawn_particle(
            pos + vec2(back.x * 8.0, -2.0 + back.y * 5.0),
            back * (70.0 + i as f32 * 9.0) + vec2(0.0, -18.0),
            0.34, color);
    }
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
        let (comp_dash_t, comp_dash_cd, comp_dash_ghost_t) = (0.0f32, 0.0f32, 0.0f32);
        let comp_dash_dir = vec2(0.0, 1.0);
        // rebinding sentuh (gamedev-input-systems): layout kidal + ukuran tombol,
        // kini tersimpan permanen bersama progres (fase 3).
        let (mut mirror, mut btn_scale) = (false, 1.0f32);
        // karakter: lean/squash per hero + pegas squash; parry + counter; skill
        let (lean, squash, squash_v) = ([0.0f32; 2], [0.0f32; 2], [0.0f32; 2]);
        let follower_vel = vec2(0.0, 0.0);
        // state animasi: blend jalan, pegas sway kain/rambut, cermin hadap
        let (anim_speed, sway, sway_v) = ([0.0f32; 2], [0.0f32; 2], [0.0f32; 2]);
        let (hurt_t, hurt) = ([0.0f32; 2], [vec2(0.0, 0.0); 2]);
        let face_x = [1.0f32, 1.0];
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
        let skill_t = 0.0f32; // pose skill khas per senjata (visual)
        let bow_draw_t = 0.0f32; // tarikan tali panah (tahan Serang, lepas tembak)
        let (dash_t, dash_cd, dash_buf, dash_ghost_t) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let dash_dir = vec2(0.0, 1.0);
        let dash_ghosts: Vec<(Vec2, usize, usize, f32, Vec2, f32)> = Vec::new();
        let sounds = load_sfx().await;
        let sprites = SpriteAtlas::new();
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

        Game { world: TileWorld { edits, items }, player: Player { hero_pos, hero_dir, hero_walk, leader, vel, trail, follower_speed, follower_vel, cam, joy_id, joy_origin, joy_pos, lean, squash, squash_v, anim_speed, sway, sway_v, face_x, hurt_t, hurt }, progress: Progress { state, chapter, line, weapon, hp, invuln, kills, bahan, ikan, fish_state, fish_t, bobber, talk_npc, talk_line, autosave_t, has_save }, entities: Entities { world: World::new(), spawn_timer }, combat: Combat { cooldown, slash, slash_dur, atk_buf, banner, banner_timer, trauma, hit_stop, atk_gate, cue_cd, contact_cue_cd }, companion: Companion { comp_cd, cmd_cd, comp_atk, volley, volley_t, callout, callout_t, callout_cd, low_hp_warned, dash_t: comp_dash_t, dash_cd: comp_dash_cd, dash_dir: comp_dash_dir, dash_ghost_t: comp_dash_ghost_t }, guard: Guard { parry_t, parry_cd, counter_t, parry_fx_t, counter_swing, block_armed, blocking, block_hit, prev_parry_held, block_held_t, block_recover, stamina, stamina_idle, guard_break_t, combo_step, swing_step, combo_t, skill_cd, skill_buf, skill_t, bow_draw_t, dash_t, dash_cd, dash_buf, dash_dir, dash_ghost_t, dash_ghosts }, settings: Settings { mirror, btn_scale, sounds, sprites, pill_cache, wrap_cache } }
    }

    fn save_now(&self) {
        if let Some(p) = save_path() {
            save_write(&p, &SaveData { chapter: self.progress.chapter,
                kills: self.progress.kills, hp: self.progress.hp, bahan: self.progress.bahan,
                ikan: self.progress.ikan, weapon: self.progress.weapon, leader: self.player.leader,
                mirror: self.settings.mirror, btn_scale: self.settings.btn_scale,
                pos: self.player.hero_pos[self.player.leader] });
        }
    }

    // satu frame: input+timer -> (Title) -> update -> draw
    async fn frame(&mut self) {
        let fr = self.begin_frame();
        if self.progress.state == State::Title {
            draw_title(&self.settings.sprites, fr.s, fr.time, self.progress.has_save);
            if fr.advance {
                play_sfx(&self.settings.sounds, SND_BLIP, 0.8);
                if self.progress.has_save {
                    self.progress.state = State::Play;
                    self.combat.atk_gate = true;
                    self.combat.banner = format!("Progres dimuat: Bab {}. Selamat datang kembali!", self.progress.chapter + 1);
                    self.combat.banner_timer = 2.6;
                } else {
                    self.progress.state = State::Story; self.progress.chapter = 0; self.progress.line = 0;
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
        let dt = hit_stop_step(&mut self.combat.hit_stop, raw_dt);
        let time = get_time() as f32;
        let s = (screen_height() / VIEW_H).min(screen_width() / 640.0);
        let view_w = screen_width() / s;
        let oy = (screen_height() - VIEW_H * s) / 2.0;

        // kontrol sentuh multi-touch: joystick analog kiri + tombol kanan,
        // tiap sentuhan dilacak per id (bergerak sambil menyerang bisa)
        // Senjata, Gali, Serang, Karakter, Bantu, Parry, Skill
        let (btns, btn_r, joy_home, joy_r) =
            button_layout(view_w, s, oy, self.settings.btn_scale, self.settings.mirror);
        // konteks tombol tengah: Bicara dekat warga, Pancing/Tarik dekat air
        let near_npc = NPCS.iter().position(|&(nx, ny)| {
            (vec2(nx as f32 * T + 16.0, ny as f32 * T + 16.0) - self.player.hero_pos[self.player.leader]).length() < 68.0
        });
        let near_water = {
            let (cx, cy) = ((self.player.hero_pos[self.player.leader].x / T).floor() as i32,
                            (self.player.hero_pos[self.player.leader].y / T).floor() as i32);
            (-3..=3).any(|dy| (-3..=3).any(|dx| is_water(cx + dx, cy + dy)
                && (vec2((cx + dx) as f32 * T + 16.0, (cy + dy) as f32 * T + 16.0)
                    - self.player.hero_pos[self.player.leader]).length() < 110.0))
        };
        let mut labels = ["Senjata", "Gali", "Serang", "Karakter", "Bantu", "Parry", "Skill", "Dash"];
        if self.progress.fish_state != FishState::Idle { labels[1] = "Tarik!"; }
        else if near_npc.is_some() { labels[1] = "Bicara"; }
        else if near_water { labels[1] = "Pancing"; }
        // dua pill pengaturan kontrol di tengah atas (hanya saat Play)
        let pill_key = (self.settings.mirror, (self.settings.btn_scale * 100.0) as i32, (s * 1000.0) as i32);
        if self.settings.pill_cache.as_ref().map_or(true, |c| (c.0, c.1, c.2) != pill_key) {
            let labels = [
                format!("Kidal: {}", if self.settings.mirror { "Nyala" } else { "Mati" }),
                format!("Tombol: {}", if self.settings.btn_scale < 0.95 { "Kecil" }
                    else if self.settings.btn_scale > 1.05 { "Besar" } else { "Sedang" }),
            ];
            let widths = labels.iter()
                .map(|l| measure_text(l, None, (19.0 * s) as u16, 1.0).width + 30.0 * s)
                .collect::<Vec<f32>>();
            self.settings.pill_cache = Some((pill_key.0, pill_key.1, pill_key.2, labels,
                [widths[0], widths[1]]));
        }
        let pill_w = &self.settings.pill_cache.as_ref().unwrap().4;
        let pill_y = oy + 12.0 * s;
        let pill_h = 36.0 * s;
        let pill_x = (view_w * s - pill_w[0] - pill_w[1] - 12.0 * s) / 2.0;
        let pills = [(pill_x, pill_w[0]), (pill_x + pill_w[0] + 12.0 * s, pill_w[1])];
        let pill_at = |p: Vec2| -> Option<usize> {
            (0..2).find(|&i| self.progress.state == State::Play
                && p.x >= pills[i].0 && p.x <= pills[i].0 + pills[i].1
                && p.y >= pill_y && p.y <= pill_y + pill_h)
        };
        let in_btn = |i: usize, p: Vec2| (p - vec2(btns[i].0, btns[i].1)).length() < btn_r[i] * s * 1.15;
        let (mut held, mut pressed) = ([false; 8], [false; 8]);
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
                let joy_zone = if self.settings.mirror {
                    p.x > view_w * s * 0.55
                } else {
                    p.x < view_w * s * 0.45
                };
                // cek pill per-sentuhan: jari lain yang mengetuk pill di frame
                // yang sama tidak boleh menggagalkan mulai joystick jari ini
                if self.player.joy_id.is_none() && self.progress.state == State::Play && pill_at(p).is_none()
                    && joy_zone && p.y > oy + VIEW_H * s * 0.28
                    && !(0..8).any(|i| in_btn(i, p)) {
                    self.player.joy_id = Some(t.id);
                    self.player.joy_origin = p;
                    self.player.joy_pos = p;
                }
            }
            if Some(t.id) == self.player.joy_id {
                if ended { self.player.joy_id = None; } else { self.player.joy_pos = p; }
            } else {
                for i in 0..8 {
                    if in_btn(i, p) {
                        if t.phase == TouchPhase::Started { pressed[i] = true; }
                        if !ended { held[i] = true; }
                    }
                }
            }
        }
        // jempol yang bergeser masuk ke tombol Parry (sentuhan mulai di
        // tombol lain) tetap dihitung menekan; prev diperbarui tiap frame
        // di semua self.progress.state supaya jari penutup dialog tidak bocor jadi parry
        let parry_edge = held[5] && !self.guard.prev_parry_held;
        self.guard.prev_parry_held = held[5];
        let mut joy = vec2(0.0, 0.0);
        if self.player.joy_id.is_some() {
            let d = (self.player.joy_pos - self.player.joy_origin) / joy_r;
            let len = d.length();
            if len > 0.12 {
                joy = d / len.max(1.0) * ((len.min(1.0) - 0.12) / 0.88);
                joy *= joy.length().powf(0.25);
            }
        }
        let advance = tap || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter);
        // self.combat.trauma meluruh pakai waktu nyata supaya shake tidak membeku di hit-stop
        self.combat.trauma = (self.combat.trauma - raw_dt * 1.6).max(0.0);
        // self.combat.cooldown/pose/buffer berkurang di semua self.progress.state (pakai dt: tetap
        // membeku saat hit-stop) supaya tidak bocor melewati dialog cerita;
        // self.progress.invuln + self.combat.banner sengaja hanya di Play (perlindungan pasca-dialog
        // dan self.combat.banner pelajaran tidak hilang selama dialog)
        self.combat.cooldown = (self.combat.cooldown - dt).max(0.0);
        self.combat.slash = (self.combat.slash - dt).max(0.0);
        self.guard.skill_t = (self.guard.skill_t - dt).max(0.0);
        self.combat.atk_buf = (self.combat.atk_buf - dt).max(0.0);
        self.companion.comp_cd = (self.companion.comp_cd - dt).max(0.0);
        self.companion.cmd_cd = (self.companion.cmd_cd - dt).max(0.0);
        self.companion.comp_atk = (self.companion.comp_atk - dt).max(0.0);
        self.companion.dash_cd = (self.companion.dash_cd - dt).max(0.0);
        self.guard.parry_t = (self.guard.parry_t - dt).max(0.0);
        self.guard.parry_cd = (self.guard.parry_cd - dt).max(0.0);
        self.guard.block_recover = (self.guard.block_recover - dt).max(0.0);
        self.guard.guard_break_t = (self.guard.guard_break_t - dt).max(0.0);
        for t in self.player.hurt_t.iter_mut() { *t = (*t - dt).max(0.0); }
        self.guard.stamina_idle += dt;
        self.guard.combo_t = (self.guard.combo_t - dt).max(0.0);
        self.guard.counter_t = (self.guard.counter_t - dt).max(0.0);
        self.guard.parry_fx_t = (self.guard.parry_fx_t - raw_dt).max(0.0); // flash pakai waktu nyata
        self.combat.cue_cd = (self.combat.cue_cd - dt).max(0.0);
        self.combat.contact_cue_cd = (self.combat.contact_cue_cd - dt).max(0.0);
        for cd in self.guard.skill_cd.iter_mut() { *cd = (*cd - dt).max(0.0); }
        self.guard.skill_buf = skill_buffer_step(self.guard.skill_buf, dt, false);
        self.guard.dash_cd = (self.guard.dash_cd - dt).max(0.0);
        self.guard.dash_buf = (self.guard.dash_buf - dt).max(0.0);
        for g in self.guard.dash_ghosts.iter_mut() { g.5 += raw_dt; }
        self.guard.dash_ghosts.retain(|g| g.5 < 0.24);
        ring_system(&mut self.entities.world, raw_dt);
        match pill_tap {
            Some(0) => { self.settings.mirror = !self.settings.mirror; self.player.joy_id = None; self.save_now(); }
            Some(_) => {
                self.settings.btn_scale = if self.settings.btn_scale < 0.95 { 1.0 }
                    else if self.settings.btn_scale > 1.05 { 0.85 } else { 1.18 };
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
        let was_play = self.progress.state == State::Play;
        if self.progress.state == State::Story && fr.advance {
            play_sfx(&self.settings.sounds, SND_BLIP, 0.7);
            self.progress.line += 1;
            if self.progress.line >= CHAPTERS[self.progress.chapter].len() { self.progress.state = State::Play; self.combat.atk_gate = true; }
        }
        if self.progress.state == State::Talk && fr.advance {
            play_sfx(&self.settings.sounds, SND_BLIP, 0.7);
            self.progress.talk_line += 1;
            if self.progress.talk_line >= npc_lines(self.progress.talk_npc, self.progress.chapter).len() {
                self.progress.state = State::Play;
                self.combat.atk_gate = true;
            }
        }

        if was_play {
            self.progress.invuln = (self.progress.invuln - fr.dt).max(0.0);
            self.combat.banner_timer = (self.combat.banner_timer - fr.dt).max(0.0);
            self.companion.callout_t = (self.companion.callout_t - fr.dt).max(0.0);
            self.companion.callout_cd = (self.companion.callout_cd - fr.dt).max(0.0);

            if fr.pressed[0] || is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::Tab) {
                play_sfx(&self.settings.sounds, SND_BLIP, 0.6);
                self.progress.weapon = (self.progress.weapon + 1) % 4;
                self.guard.combo_step = 0; self.guard.combo_t = 0.0; self.guard.skill_buf = 0.0; self.guard.bow_draw_t = 0.0;
                // self.guard.block_armed TIDAK dibersihkan: semua senjata bisa block,
                // guard tetap naik selama tombol Parry ditahan (dulu
                // dibersihkan saat block khusus Muse+pedang; sekarang itu
                // membuat guard jatuh dan macet di bawah selama ditahan)
                self.combat.banner = format!("{} — {}", WEAPONS[self.progress.weapon].0, WEAPONS[self.progress.weapon].1);
                self.combat.banner_timer = 2.2;
                self.save_now(); // pilihan senjata/karakter jangan hilang <15 dtk
            }
            if fr.pressed[3] || is_key_pressed(KeyCode::C) {
                play_sfx(&self.settings.sounds, SND_BLIP, 0.6);
                self.player.leader = 1 - self.player.leader;
                self.player.trail.clear();
                self.companion.volley = 0; // self.companion.volley pendamping lama batal saat peran bertukar
                self.player.vel = vec2(0.0, 0.0);
                self.player.follower_vel = vec2(0.0, 0.0);
                self.guard.parry_t = 0.0;
                self.guard.dash_t = 0.0; self.guard.dash_buf = 0.0;
                self.companion.dash_t = 0.0; // peran bertukar: dash pendamping lama batal (cd tetap)
                self.guard.dash_ghosts.clear();
                self.guard.combo_step = 0; self.guard.combo_t = 0.0; self.guard.skill_buf = 0.0; self.guard.bow_draw_t = 0.0; // guard tetap naik bila ditahan
                self.combat.banner = format!("Sekarang bermain sebagai {}", HEROES[self.player.leader]);
                self.combat.banner_timer = 1.8;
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
            if parry_pressed && self.guard.parry_cd <= 0.0 && self.guard.block_recover <= 0.0
                && self.guard.guard_break_t <= 0.0 {
                self.guard.parry_t = PARRY_WINDOW;
                self.guard.parry_cd = PARRY_RECOVERY;
                self.guard.block_armed = true;
                self.guard.block_held_t = 0.0;
                self.guard.block_hit = false;
                self.player.squash_v[self.player.leader] -= 1.8; // badan merendah siap menangkis
                play_sfx(&self.settings.sounds, SND_SWING, 0.45);
            }
            let blocking_now = self.guard.block_armed && parry_held && self.guard.block_recover <= 0.0
                && self.guard.guard_break_t <= 0.0;
            if blocking_now {
                self.guard.block_held_t += fr.dt;
                self.combat.atk_gate = true; // tahan Serang saat block != serangan gratis
                self.combat.atk_buf = 0.0;
            }
            if self.guard.blocking && !blocking_now {
                // lepas guard setelah benar-benar dipakai block (bukan
                // ketukan parry) -> recovery singkat, block tidak gratis.
                // Guard break sudah menghukum sendiri, tanpa recovery ekstra.
                if !parry_held && self.guard.guard_break_t <= 0.0
                    && (self.guard.block_held_t > PARRY_WINDOW || self.guard.block_hit) {
                    self.guard.block_recover = BLOCK_RECOVERY;
                }
                self.guard.block_armed = false;
                self.guard.block_held_t = 0.0;
                self.guard.block_hit = false;
            }
            self.guard.blocking = blocking_now;
            // stamina: regen setelah jeda dan hanya saat tidak block;
            // selama guard break terisi penuh lagi (lihat stamina_step)
            self.guard.stamina = stamina_step(self.guard.stamina, fr.dt, self.guard.stamina_idle, self.guard.blocking,
                self.guard.guard_break_t > 0.0);
            // gerak segala arah (joystick/keyboard) dengan akselerasi halus
            let mut input = fr.joy;
            if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) { input.x = -1.0; }
            if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) { input.x = 1.0; }
            if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) { input.y = -1.0; }
            if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) { input.y = 1.0; }
            if input.length() > 1.0 { input = input.normalize(); }
            // dash/dodge: buffer singkat, arah joystick atau hadap;
            // membatalkan recovery serangan/skill, tidak bisa saat block
            // ditahan atau guard break stagger. Cooldown saja, tanpa stamina.
            if fr.pressed[7] || is_key_pressed(KeyCode::LeftShift)
                || is_key_pressed(KeyCode::I) {
                self.guard.dash_buf = DASH_BUFFER;
            }
            if self.guard.dash_buf > 0.0 && dash_ready(self.guard.dash_cd,
                self.guard.dash_t, self.guard.blocking, self.guard.guard_break_t) {
                self.guard.dash_dir = dash_direction(input,
                    self.player.hero_dir[self.player.leader]);
                self.guard.dash_t = DASH_TIME;
                self.guard.dash_cd = DASH_COOLDOWN;
                self.guard.dash_buf = 0.0;
                self.guard.dash_ghost_t = 0.0;
                self.combat.slash = 0.0;
                self.guard.skill_t = 0.0;
                self.combat.cooldown = self.combat.cooldown.min(DASH_TIME);
                self.combat.atk_buf = 0.0;
                self.guard.skill_buf = 0.0;
                self.guard.bow_draw_t = 0.0; // dash membatalkan tarikan panah
                self.guard.parry_t = 0.0;
                self.progress.fish_state = FishState::Idle;
                self.player.hero_dir[self.player.leader] = self.guard.dash_dir;
                self.player.vel = self.guard.dash_dir * dash_speed(DASH_TIME);
                self.player.squash_v[self.player.leader] += 2.4;
                self.player.sway_v[self.player.leader] -= self.guard.dash_dir.x * 10.0;
                let hp0 = self.player.hero_pos[self.player.leader];
                self.guard.dash_ghosts.push((hp0, self.player.leader,
                    self.progress.weapon, self.player.face_x[self.player.leader],
                    self.guard.dash_dir, 0.0));
                dash_dust(&mut self.entities.world, hp0, self.guard.dash_dir,
                    Color::new(0.88, 0.84, 0.74, 0.75));
                play_sfx(&self.settings.sounds, SND_DASH, 0.9);
            }
            // saat ayunan serangan, gerak melambat sesaat lalu pulih
            // (komitmen serangan) tapi badan tidak membeku kaku
            // tombak menusuk lambat & berkomitmen (gerak jauh lebih
            // lambat selama tusukan), menarik tali panah juga melambat
            let atk_scale = if self.guard.bow_draw_t > 0.0 {
                0.45
            } else if self.combat.slash > 0.0 && self.progress.weapon == 1 {
                0.22 + 0.35 * (1.0 - self.combat.slash / self.combat.slash_dur)
            } else if self.combat.slash > 0.0 {
                0.45 + 0.55 * (1.0 - self.combat.slash / self.combat.slash_dur)
            } else { 1.0 };
            // block: gerak melambat, komitmen bertahan; guard break
            // stagger lebih lambat lagi (rentan, tapi tidak terkunci total)
            let block_scale = if self.guard.guard_break_t > 0.0 { 0.3 }
                else if self.guard.blocking { 0.45 } else { 1.0 };
            self.player.vel = move_velocity(self.player.vel, input * atk_scale * block_scale, fr.dt);
            if self.guard.dash_t > 0.0 {
                self.player.vel = self.guard.dash_dir * dash_speed(self.guard.dash_t);
                self.player.hero_dir[self.player.leader] = self.guard.dash_dir;
            } else if self.guard.blocking && input.length() > 0.15 {
                // block berarah: joystick memutar hadap perlahan menghadapi
                // ancaman (peringatan pendamping "Di belakangmu!" kini
                // penting secara mekanik), bukan snap mengikuti gerak
                self.player.hero_dir[self.player.leader] = turn_capped(self.player.hero_dir[self.player.leader],
                    input.normalize(), 3.0, fr.dt);
            } else if self.player.vel.length() > 12.0 {
                self.player.hero_dir[self.player.leader] = turn_toward(self.player.hero_dir[self.player.leader], self.player.vel.normalize(), fr.dt);
            }
            // self.player.lean ke arah gerak + ekstra saat belok; self.player.squash pegas ke target
            // regang lari, impuls dari serangan/parry/kena pukul
            let lean_target = (self.player.vel.x / MOVE_SPEED).clamp(-1.0, 1.0) * 4.5
                + ((input.x * MOVE_SPEED - self.player.vel.x) / MOVE_SPEED).clamp(-1.0, 1.0) * 2.5;
            self.player.lean[self.player.leader] += (lean_target - self.player.lean[self.player.leader]) * (1.0 - (-fr.dt * 10.0).exp());
            let squash_target = if self.guard.dash_t > 0.0 { 0.17 }
                else { (self.player.vel.length() / MOVE_SPEED).clamp(0.0, 1.0) * 0.05 };
            self.player.squash_v[self.player.leader] += ((squash_target - self.player.squash[self.player.leader]) * 180.0
                - self.player.squash_v[self.player.leader] * 14.0) * fr.dt;
            self.player.squash[self.player.leader] = (self.player.squash[self.player.leader] + self.player.squash_v[self.player.leader] * fr.dt).clamp(-0.22, 0.22);
            // state animasi pemimpin: blend amplitudo jalan, pegas sway
            // kain/rambut tertinggal kecepatan, cermin hadap terhaluskan
            let ld = self.player.leader;
            self.player.anim_speed[ld] = anim_blend(self.player.anim_speed[ld],
                (self.player.vel.length() / MOVE_SPEED).clamp(0.0, 1.0), fr.dt);
            let sway_target = if self.guard.dash_t > 0.0 { -self.guard.dash_dir.x * 8.0 }
                else { (-self.player.vel.x / MOVE_SPEED).clamp(-1.0, 1.0) * 5.0 };
            let (sw, swv) = sway_step(self.player.sway[ld], self.player.sway_v[ld],
                sway_target, fr.dt);
            self.player.sway[ld] = sw; self.player.sway_v[ld] = swv;
            let face_target = if self.player.hero_dir[ld].x < -0.2 { -1.0 }
                else if self.player.hero_dir[ld].x > 0.2 { 1.0 }
                else { self.player.face_x[ld] };
            self.player.face_x[ld] += (face_target - self.player.face_x[ld])
                * (1.0 - (-fr.dt * 16.0).exp());
            // gerak per sumbu supaya bisa meluncur di dinding; dash memakai
            // substep yang sama (musuh ditembus saat i-frame, dunia tidak)
            if self.guard.dash_t > 0.0 {
                self.player.hero_pos[self.player.leader] = dash_step(
                    self.player.hero_pos[self.player.leader], self.guard.dash_dir,
                    self.guard.dash_t, fr.dt);
                self.guard.dash_ghost_t -= fr.dt;
                if self.guard.dash_ghost_t <= 0.0 {
                    self.guard.dash_ghost_t = 0.032;
                    self.guard.dash_ghosts.push((
                        self.player.hero_pos[self.player.leader], self.player.leader,
                        self.progress.weapon, self.player.face_x[self.player.leader],
                        self.guard.dash_dir, 0.0));
                    if self.guard.dash_ghosts.len() > 16 { // cukup untuk dash pemain+pendamping bersamaan
                        self.guard.dash_ghosts.remove(0);
                    }
                }
                self.guard.dash_t = (self.guard.dash_t - fr.dt).max(0.0);
                if self.guard.dash_t <= 0.0 {
                    self.player.vel = self.guard.dash_dir * MOVE_SPEED * 0.82;
                }
            } else {
                let old = self.player.hero_pos[self.player.leader];
                let was_blocked = blocked(old);
                self.player.hero_pos[self.player.leader].x += self.player.vel.x * fr.dt;
                if !was_blocked && blocked(self.player.hero_pos[self.player.leader]) { self.player.hero_pos[self.player.leader].x = old.x; }
                self.player.hero_pos[self.player.leader].y += self.player.vel.y * fr.dt;
                if !was_blocked && blocked(self.player.hero_pos[self.player.leader]) { self.player.hero_pos[self.player.leader].y = old.y; }
            }
            // fase jalan maju sebanding kecepatan; debu kaki tepat saat
            // fase melewati kelipatan PI (footfall kaki bergantian)
            let walk_old = self.player.hero_walk[self.player.leader];
            let walk_new = walk_old
                + self.player.vel.length().min(260.0) * fr.dt * 0.055;
            if self.guard.dash_t <= 0.0 && self.player.vel.length() > 130.0
                && (walk_new / std::f32::consts::PI).floor()
                    > (walk_old / std::f32::consts::PI).floor() {
                let side = if (walk_new / std::f32::consts::PI).floor() as i32 % 2 == 0
                    { -6.0 } else { 6.0 };
                for i in 0..2 {
                    self.entities.world.spawn_particle(
                        self.player.hero_pos[self.player.leader] + vec2(side + (i as f32 - 0.5) * 8.0, -1.0),
                        vec2(-self.player.vel.x * 0.12, -24.0 - i as f32 * 10.0),
                        0.35, Color::new(0.85, 0.80, 0.70, 0.8));
                }
            }
            self.player.hero_walk[self.player.leader] = walk_new % std::f32::consts::TAU;
            // jejak untuk pengikut
            if self.player.trail.back().map_or(true, |&p: &Vec2| (p - self.player.hero_pos[self.player.leader]).length() > 4.0) {
                self.player.trail.push_back(self.player.hero_pos[self.player.leader]);
            }
            while self.player.trail.len() > 90 { self.player.trail.pop_front(); }
            // pendamping (ala Atreus): di luar tempur mengikuti jejak pemimpin;
            // saat musuh TERLIBAT dekat, ambil posisi dukung di sisi berlawanan
            // musuh itu (slime Wander santai diabaikan: stance + hadap tempur
            // hanya relatif musuh terlibat, sama seperti tembakan otomatis)
            // (tidak menghalangi pemain, jaga jarak dari musuh). Dikeroyok
            // (>=2 slime dekat) -> mundur ke belakang pemain, tidak bisa mati.
            let follower = 1 - self.player.leader;
            let enemy_e = companion_stance_target(
                    join2(&self.entities.world.ai, &self.entities.world.pos)
                        .map(|(_, a, p)| (p.0, a.state)),
                    self.player.hero_pos[self.player.leader], 420.0)
                .map(|i| self.entities.world.ai.entity_at(i));
            let mut target_f = self.player.hero_pos[self.player.leader] - self.player.hero_dir[self.player.leader] * 42.0;
            let mut crowded = 0usize; // musuh dekat pendamping (mundur + dash menghindar)
            if let Some(e) = enemy_e {
                let away = (self.player.hero_pos[self.player.leader] - self.entities.world.pos_of(e)).normalize_or_zero();
                let side = vec2(-away.y, away.x) * if follower == 0 { 1.0 } else { -1.0 };
                target_f = self.player.hero_pos[self.player.leader] + away * 95.0 + side * 55.0;
                crowded = join2(&self.entities.world.ai, &self.entities.world.pos)
                    .filter(|(_, _, p)| (p.0 - self.player.hero_pos[follower]).length() < 95.0).count();
                if crowded >= 2 {
                    target_f = self.player.hero_pos[self.player.leader] - self.player.hero_dir[self.player.leader] * 75.0;
                    if self.player.hurt_t[follower] <= 0.0 { // kaget dikeroyok
                        self.player.hurt_t[follower] = 0.32;
                        let side = (self.player.hero_pos[follower]
                            - self.player.hero_pos[self.player.leader]).x.signum();
                        self.player.hurt[follower] = vec2(side * 0.45, 0.45);
                    }
                }
            } else {
                // titik ±42 unit di belakang pemimpin sepanjang jejak
                let mut acc = 0.0;
                let mut prev = self.player.hero_pos[self.player.leader];
                for &p in self.player.trail.iter().rev() {
                    acc += (prev - p).length();
                    prev = p;
                    if acc >= 42.0 { target_f = p; break; }
                }
            }
            let to_f = target_f - self.player.hero_pos[follower];
            self.player.follower_speed = 0.0;
            if (self.player.hero_pos[follower] - self.player.hero_pos[self.player.leader]).length() > 340.0 {
                // ketinggalan jauh: muncul lagi di belakang pemain
                self.player.hero_pos[follower] = self.player.hero_pos[self.player.leader] - self.player.hero_dir[self.player.leader] * 42.0;
                self.player.follower_vel = vec2(0.0, 0.0);
                self.companion.dash_t = 0.0;
            } else {
                // dash pendamping (pemicu murni di combat.rs): mengikuti
                // dash pemain yang menjauh, mengejar saat ketinggalan, atau
                // mundur saat dikeroyok. Afterimage memakai antrean ghost
                // yang sama (warna per karakter + senjata khas pendamping);
                // tembakan/volley/seruan tidak diubah sama sekali.
                let gap = (self.player.hero_pos[follower]
                    - self.player.hero_pos[self.player.leader]).length();
                let dashing_away = self.guard.dash_t > 0.0
                    && (self.player.hero_pos[self.player.leader]
                        - self.player.hero_pos[follower]).normalize_or_zero()
                        .dot(self.guard.dash_dir) > 0.35;
                if let Some(dir) = companion_dash_dir(gap, to_f, crowded,
                    dashing_away, self.companion.dash_cd, self.companion.dash_t) {
                    self.companion.dash_dir = dir;
                    self.companion.dash_t = DASH_TIME;
                    self.companion.dash_cd = COMP_DASH_COOLDOWN;
                    self.companion.dash_ghost_t = 0.0;
                    self.player.hero_dir[follower] = dir;
                    self.player.squash_v[follower] += 2.4;
                    self.player.sway_v[follower] -= dir.x * 10.0;
                    self.guard.dash_ghosts.push((self.player.hero_pos[follower],
                        follower, if follower == 0 { 2 } else { 3 },
                        self.player.face_x[follower], dir, 0.0));
                    // debu dash pendamping: bahasa sama dengan pemain,
                    // ditint halus biru Muse / merah muda Hana
                    dash_dust(&mut self.entities.world,
                        self.player.hero_pos[follower], dir,
                        if follower == 0 { Color::new(0.72, 0.80, 0.92, 0.75) }
                        else { Color::new(0.94, 0.78, 0.84, 0.75) });
                    // whoosh lebih pelan dari pemain; saat pemain sedang
                    // dash, bunyi dash pemain sudah menutupinya
                    if self.guard.dash_t <= 0.0 {
                        play_sfx(&self.settings.sounds, SND_DASH, 0.45);
                    }
                }
                let comp_dashing = self.companion.dash_t > 0.0;
                let old_f = self.player.hero_pos[follower];
                if comp_dashing {
                    // steering rintangan: mengalir mengelilingi rumah/
                    // pohon ke target dash, bukan menggerus dinding;
                    // hadap mengikuti arah dash yang berbelok
                    self.companion.dash_dir = companion_dash_steer(old_f,
                        self.companion.dash_dir, to_f, fr.dt);
                    self.player.hero_dir[follower] = self.companion.dash_dir;
                    // dash_step yang sama: meluncur di dinding rumah/pohon,
                    // tidak pernah menembus dunia
                    self.player.follower_vel = self.companion.dash_dir
                        * dash_speed(self.companion.dash_t);
                    self.player.hero_pos[follower] = dash_step(old_f,
                        self.companion.dash_dir, self.companion.dash_t, fr.dt);
                    self.companion.dash_ghost_t -= fr.dt;
                    if self.companion.dash_ghost_t <= 0.0 {
                        self.companion.dash_ghost_t = 0.032;
                        self.guard.dash_ghosts.push((
                            self.player.hero_pos[follower], follower,
                            if follower == 0 { 2 } else { 3 },
                            self.player.face_x[follower],
                            self.companion.dash_dir, 0.0));
                        if self.guard.dash_ghosts.len() > 16 {
                            self.guard.dash_ghosts.remove(0);
                        }
                    }
                    self.companion.dash_t = (self.companion.dash_t - fr.dt).max(0.0);
                    if self.companion.dash_t <= 0.0 {
                        self.player.follower_vel = self.companion.dash_dir
                            * MOVE_SPEED * 0.82;
                        // debu pengereman di akhir dash: menyembur ke
                        // depan saat kaki menjejak berhenti
                        dash_dust(&mut self.entities.world,
                            self.player.hero_pos[follower],
                            -self.companion.dash_dir,
                            if follower == 0 { Color::new(0.72, 0.80, 0.92, 0.75) }
                            else { Color::new(0.94, 0.78, 0.84, 0.75) });
                    }
                } else {
                    // kecepatan dikejar halus (akselerasi/deselerasi), melambat
                    // saat dekat target: tidak lagi start-stop kaku
                    let max_speed: f32 = if to_f.length() > 150.0 { 360.0 } else { 255.0 };
                    let want = if to_f.length() > 4.0 {
                        to_f.normalize() * max_speed.min(to_f.length() * 4.5)
                    } else { vec2(0.0, 0.0) };
                    self.player.follower_vel += (want - self.player.follower_vel) * (1.0 - (-fr.dt * 8.0).exp());
                    if want == vec2(0.0, 0.0) && self.player.follower_vel.length() < 6.0 {
                        self.player.follower_vel = vec2(0.0, 0.0);
                    }
                    let mv = self.player.follower_vel * fr.dt;
                    let was_blocked_f = blocked(old_f);
                    self.player.hero_pos[follower].x += mv.x;
                    if !was_blocked_f && blocked(self.player.hero_pos[follower]) { self.player.hero_pos[follower].x = old_f.x; }
                    self.player.hero_pos[follower].y += mv.y;
                    if !was_blocked_f && blocked(self.player.hero_pos[follower]) { self.player.hero_pos[follower].y = old_f.y; }
                }
                let moved = (self.player.hero_pos[follower] - old_f).length();
                self.player.follower_speed = (moved / fr.dt.max(0.001) / MOVE_SPEED).clamp(0.0, 1.0);
                self.player.anim_speed[follower] = anim_blend(
                    self.player.anim_speed[follower], self.player.follower_speed, fr.dt);
                let sway_target_f = if comp_dashing {
                    -self.companion.dash_dir.x * 8.0
                } else {
                    (-self.player.follower_vel.x / MOVE_SPEED).clamp(-1.0, 1.0) * 5.0
                };
                let (swf, swvf) = sway_step(self.player.sway[follower],
                    self.player.sway_v[follower], sway_target_f, fr.dt);
                self.player.sway[follower] = swf; self.player.sway_v[follower] = swvf;
                let face_target_f = if self.player.hero_dir[follower].x < -0.2 { -1.0 }
                    else if self.player.hero_dir[follower].x > 0.2 { 1.0 }
                    else { self.player.face_x[follower] };
                self.player.face_x[follower] += (face_target_f - self.player.face_x[follower])
                    * (1.0 - (-fr.dt * 16.0).exp());
                // fase jalan hanya maju kalau benar-benar bergerak
                // (tidak jalan di tempat saat terhalang); wrap TAU supaya
                // presisi sin f32 awet di sesi sangat panjang
                let walk_old_f = self.player.hero_walk[follower];
                let walk_new_f = walk_old_f + moved * 0.055;
                if !comp_dashing && self.player.follower_speed > 0.6
                    && (walk_new_f / std::f32::consts::PI).floor()
                        > (walk_old_f / std::f32::consts::PI).floor() {
                    self.entities.world.spawn_particle(
                        self.player.hero_pos[follower] + vec2(0.0, -1.0),
                        vec2(-self.player.follower_vel.x * 0.12, -26.0),
                        0.32, Color::new(0.85, 0.80, 0.70, 0.7));
                }
                self.player.hero_walk[follower] = walk_new_f % std::f32::consts::TAU;
                if enemy_e.is_none() && self.player.follower_vel.length() > 20.0 {
                    self.player.hero_dir[follower] = turn_toward(self.player.hero_dir[follower],
                        self.player.follower_vel.normalize(), fr.dt);
                }
                let lean_target = (self.player.follower_vel.x / MOVE_SPEED).clamp(-1.0, 1.0) * 4.5;
                self.player.lean[follower] += (lean_target - self.player.lean[follower])
                    * (1.0 - (-fr.dt * 10.0).exp());
                let squash_target = if comp_dashing { 0.17 }
                    else { self.player.follower_speed * 0.05 };
                self.player.squash_v[follower] += ((squash_target - self.player.squash[follower]) * 180.0
                    - self.player.squash_v[follower] * 14.0) * fr.dt;
                self.player.squash[follower] = (self.player.squash[follower] + self.player.squash_v[follower] * fr.dt)
                    .clamp(-0.22, 0.22);
            }
            if let Some(e) = enemy_e {
                // hadap musuh terdekat saat tempur (siap menembak), berputar
                // halus; saat dash hadap mengikuti arah dash (pose dodge),
                // sesudahnya kembali menghadap musuh seperti biasa
                let d = (self.entities.world.pos_of(e) - self.player.hero_pos[follower]).normalize_or_zero();
                if d != vec2(0.0, 0.0) && self.companion.dash_t <= 0.0 {
                    self.player.hero_dir[follower] = turn_toward(self.player.hero_dir[follower], d, fr.dt);
                }
            }
            // tempur pendamping: tembakan bantuan otomatis (dmg 1, self.combat.cooldown
            // 1.7 dtk) + perintah self.companion.volley tombol Bantu (3 tembakan, cd 7 dtk).
            // Damage kecil supaya pacing pemain (2-4 hit) tidak dicuri.
            let comp_magic = follower == 1; // Hana orb sihir, Muse panah
            let comp_fire = |world: &mut World, from: Vec2, range: f32,
                                 engaged_only: bool| -> bool {
                // target terdekat yang TERLIHAT: tanpa cek garis tembak,
                // pendamping menembak dinding rumah berulang-ulang dan
                // self.companion.volley perintah terbuang ke tembok. Tembakan otomatis
                // engaged_only: tidak memulai pertarungan dengan slime
                // Wander; self.companion.volley perintah pemain tidak dibatasi itu.
                let visible = companion_target(
                    join2(&world.ai, &world.pos).map(|(_, a, p)| (p.0, a.state)),
                    from, range, engaged_only);
                match visible {
                    Some(i) => {
                        let e = world.ai.entity_at(i);
                        let speed = if comp_magic { 380.0 } else { 540.0 };
                        let dist = (world.pos_of(e) - from).length();
                        let aim = world.pos_of(e) - vec2(0.0, 10.0)
                            + world.vel.get(e).unwrap().0 * (dist / speed) * 0.7; // lead target
                        let dir = (aim - from).normalize_or_zero();
                        // life cukup untuk mencapai target terjauh dalam
                        // jangkauan (orb Hana 380*1.8=684 < self.companion.volley 700: dulu
                        // tembakan terjauh mati sebelum sampai)
                        world.spawn_proj(from, dir * speed, 1,
                            comp_magic, range / speed + 0.25, true, 0);
                        true
                    }
                    None => false,
                }
            };
            let comp_from = self.player.hero_pos[follower] - vec2(0.0, 14.0);
            if self.companion.comp_cd <= 0.0 && comp_fire(&mut self.entities.world, comp_from, 350.0, true) {
                self.companion.comp_cd = 1.7;
                self.companion.comp_atk = 0.16;
                self.player.sway_v[follower] -= self.player.hero_dir[follower].x * 4.0;
                play_sfx(&self.settings.sounds, SND_VOLLEY, 0.30);
            }
            if fr.pressed[4] || is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::K) {
                if self.companion.cmd_cd <= 0.0 {
                    // gerbang perintah juga harus terlihat dari pendamping,
                    // kalau tidak self.combat.cooldown 7 dtk terbakar untuk tembok
                    let comp_from_cmd = self.player.hero_pos[follower] - vec2(0.0, 14.0);
                    let any_visible = join2(&self.entities.world.ai, &self.entities.world.pos)
                        .any(|(_, _, p)|
                        (p.0 - self.player.hero_pos[self.player.leader]).length() <= 640.0
                        && !shot_blocked(comp_from_cmd, p.0 - vec2(0.0, 10.0)));
                    if any_visible {
                        self.companion.volley = 3;
                        self.companion.volley_t = 0.0;
                        self.companion.cmd_cd = 7.0;
                    } else if self.companion.callout_t <= 0.0 {
                        self.companion.callout = "Tidak ada musuh di dekat sini.".into();
                        self.companion.callout_t = 1.4;
                    }
                }
            }
            if self.companion.volley > 0 {
                self.companion.volley_t -= fr.dt;
                if self.companion.volley_t <= 0.0 {
                    // 820: musuh lolos gerbang perintah (640 dari pemimpin)
                    // bisa sampai ~750 dari pendamping di sisi berlawanan;
                    // jangkauan lebih kecil membuat self.companion.volley terbuang diam-diam
                    if comp_fire(&mut self.entities.world, comp_from, 820.0, false) {
                        self.companion.comp_atk = 0.16;
                        self.player.sway_v[follower] -= self.player.hero_dir[follower].x * 4.0;
                        play_sfx(&self.settings.sounds, SND_VOLLEY, 0.55);
                    }
                    self.companion.volley -= 1;
                    self.companion.volley_t = 0.14;
                }
            }
            // seruan peringatan HP rendah (sekali sampai pulih lagi)
            if self.progress.hp <= 3 && !self.companion.low_hp_warned && self.companion.callout_cd <= 0.0 {
                self.companion.low_hp_warned = true;
                self.companion.callout = "Hati-hati, tenagamu menipis!".into();
                self.companion.callout_t = 1.8;
                self.companion.callout_cd = 4.5;
            }
            if self.progress.hp > 5 { self.companion.low_hp_warned = false; }

            // (trigger parry/block ada sebelum gerak: block memperlambat
            // gerak, jadi statusnya harus tahu sebelum velocity dihitung)
            // skill senjata (tombol Skill, self.combat.cooldown per senjata)
            if fr.pressed[6] || is_key_pressed(KeyCode::R) || is_key_pressed(KeyCode::U) {
                self.guard.skill_buf = skill_buffer_step(self.guard.skill_buf, 0.0, true);
            }
            if self.guard.skill_buf > 0.0
                && self.guard.skill_cd[self.progress.weapon] <= 0.0 && !self.guard.blocking && self.guard.block_recover <= 0.0
                && self.guard.dash_t <= 0.0 && self.guard.guard_break_t <= 0.0 {
                self.guard.skill_buf = 0.0;
                self.guard.skill_cd[self.progress.weapon] = skill_cooldown(self.progress.weapon);
                self.combat.slash_dur = 0.20;
                self.combat.slash = self.combat.slash_dur;
                self.guard.skill_t = 0.20; // pose skill khas (visual saja)
                self.player.sway_v[self.player.leader] -=
                    self.player.hero_dir[self.player.leader].x * 7.0;
                self.guard.swing_step = 0;
                self.guard.combo_step = 0; self.guard.combo_t = 0.0; // skill memutus combo
                self.player.squash_v[self.player.leader] -= 3.2;
                play_sfx(&self.settings.sounds, SND_SKILL, 0.8);
                let c = self.player.hero_pos[self.player.leader] - vec2(0.0, 14.0);
                let dir = self.player.hero_dir[self.player.leader];
                match self.progress.weapon {
                    0 => { // Pedang: putaran tebasan melingkar
                        self.entities.world.spawn_ring(c, Color::new(0.55, 0.90, 1.0, 1.0));
                        let mut hit_any = false;
                        for idx in 0..self.entities.world.ai.len() {
                            let e = self.entities.world.ai.entity_at(idx);
                            let to = self.entities.world.pos_of(e) - c;
                            if to.length() < 98.0
                                && !shot_blocked(c, self.entities.world.pos_of(e) - vec2(0.0, 10.0)) {
                                let w = &mut self.entities.world;
                                w.health.get_mut(e).unwrap().hp -= 3;
                                w.feedback.get_mut(e).unwrap().flash = 0.15;
                                let a = w.ai.get_mut(e).unwrap();
                                if matches!(a.state, SlimeState::Wander | SlimeState::Alert) {
                                    a.state = SlimeState::Chase;
                                    a.state_t = 0.0;
                                }
                                let brute = w.brute.get(e).unwrap().0;
                                w.vel.get_mut(e).unwrap().0 += to.normalize_or_zero()
                                    * if brute { 70.0 } else { 220.0 };
                                hit_any = true;
                            }
                        }
                        if hit_any {
                            play_sfx(&self.settings.sounds, SND_HIT, 0.85);
                            self.combat.hit_stop = self.combat.hit_stop.max(0.07);
                            self.combat.trauma = (self.combat.trauma + 0.3).min(1.0);
                        }
                    }
                    1 => { // Tombak: terjangan tusuk menembus garis musuh
                        self.player.vel += dir * 540.0;
                        self.progress.invuln = self.progress.invuln.max(0.25);
                        let mut hit_any = false;
                        for idx in 0..self.entities.world.ai.len() {
                            let e = self.entities.world.ai.entity_at(idx);
                            let to = self.entities.world.pos_of(e) - c;
                            let dist = to.length();
                            if dist < 165.0 && (dist < 30.0
                                || to.normalize_or_zero().dot(dir) > 0.82)
                                && !shot_blocked(c, self.entities.world.pos_of(e) - vec2(0.0, 10.0)) {
                                let w = &mut self.entities.world;
                                w.health.get_mut(e).unwrap().hp -= 4;
                                w.feedback.get_mut(e).unwrap().flash = 0.15;
                                let a = w.ai.get_mut(e).unwrap();
                                if matches!(a.state, SlimeState::Wander | SlimeState::Alert) {
                                    a.state = SlimeState::Chase;
                                    a.state_t = 0.0;
                                }
                                let brute = w.brute.get(e).unwrap().0;
                                w.vel.get_mut(e).unwrap().0 += dir * if brute { 80.0 } else { 300.0 };
                                hit_any = true;
                            }
                        }
                        if hit_any {
                            play_sfx(&self.settings.sounds, SND_HIT, 0.85);
                            self.combat.hit_stop = self.combat.hit_stop.max(0.07);
                        }
                    }
                    2 => { // Panah: AUTO-AIM saat dilepas saja. Arah dikunci
                        // ke musuh terdekat (+lead), sesudah itu panah terbang
                        // lurus sempurna -- TIDAK mengikuti/homing.
                        let speed = 840.0;
                        let aim = auto_aim_direction(
                            join3(&self.entities.world.ai, &self.entities.world.pos, &self.entities.world.vel)
                                .map(|(_, _, p, v)| (p.0, v.0)), c, dir, speed, 720.0, -1.0);
                        if aim != vec2(0.0, 0.0) { self.player.hero_dir[self.player.leader] = aim; }
                        self.entities.world.spawn_proj(c, aim * speed, 4,
                            false, 1.1, false, 1);
                        play_sfx(&self.settings.sounds, SND_VOLLEY, 0.85);
                    }
                    _ => { // Sihir: PETIR menyambar klaster musuh terpadat,
                        // AoE radius 3 blok (96 unit): damage + slow +
                        // membatalkan ancang-ancang (stagger petir, seperti
                        // ledakan cahaya lama). Tanpa musuh dalam 560:
                        // menyambar di sekitar pemain.
                        let positions: Vec<Vec2> = self.entities.world.ai.iter()
                            .map(|(e, _)| self.entities.world.pos_of(e)).collect();
                        let target = lightning_target(&positions, c, 560.0);
                        self.player.hero_dir[self.player.leader] =
                            (target - c).normalize_or_zero();
                        if self.player.hero_dir[self.player.leader] == vec2(0.0, 0.0) {
                            self.player.hero_dir[self.player.leader] = dir;
                        }
                        self.entities.world.spawn_ring(target, Color::new(0.75, 0.85, 1.0, 1.0));
                        // baut petir bergerigi dari langit ke titik sambaran
                        let mut bolt = target + vec2(0.0, -190.0);
                        for i in 1..=7 {
                            let next = target + vec2(
                                if i == 7 { 0.0 } else if i % 2 == 0 { 14.0 } else { -14.0 },
                                -190.0 + i as f32 * 190.0 / 7.0);
                            for j in 0..4 {
                                let p = bolt + (next - bolt) * (j as f32 / 4.0);
                                self.entities.world.spawn_particle(p,
                                    vec2(0.0, 60.0), 0.30,
                                    Color::new(0.85, 0.92, 1.0, 1.0));
                            }
                            bolt = next;
                        }
                        for i in 0..16 {
                            let a = i as f32 * std::f32::consts::TAU / 16.0;
                            self.entities.world.spawn_particle(target - vec2(0.0, 8.0),
                                vec2(a.cos(), a.sin()) * 190.0, 0.4,
                                Color::new(0.75, 0.85, 1.0, 1.0));
                        }
                        play_sfx(&self.settings.sounds, SND_THUNDER, 1.0);
                        let mut hit_any = false;
                        for idx in 0..self.entities.world.ai.len() {
                            let e = self.entities.world.ai.entity_at(idx);
                            let to = self.entities.world.pos_of(e) - target;
                            if to.length() <= LIGHTNING_RADIUS
                                && !shot_blocked(target, self.entities.world.pos_of(e) - vec2(0.0, 10.0)) {
                                let w = &mut self.entities.world;
                                w.health.get_mut(e).unwrap().hp -= LIGHTNING_DAMAGE;
                                let fb = w.feedback.get_mut(e).unwrap();
                                fb.flash = 0.15;
                                fb.slow_t = slow_refresh(fb.slow_t);
                                let a = w.ai.get_mut(e).unwrap();
                                if a.state == SlimeState::Windup {
                                    a.state = SlimeState::Chase;
                                    a.state_t = 0.0;
                                    a.atk_cd = a.atk_cd.max(1.2);
                                } else if matches!(a.state,
                                    SlimeState::Wander | SlimeState::Alert) {
                                    a.state = SlimeState::Chase;
                                    a.state_t = 0.0;
                                }
                                let brute = w.brute.get(e).unwrap().0;
                                w.vel.get_mut(e).unwrap().0 += to.normalize_or_zero()
                                    * if brute { 60.0 } else { 200.0 };
                                hit_any = true;
                            }
                        }
                        if hit_any {
                            self.combat.hit_stop = self.combat.hit_stop.max(0.07);
                            self.combat.trauma = (self.combat.trauma + 0.3).min(1.0);
                        }
                    }
                }
            }

            // serang ke arah hadap pemimpin (buffer 0.15 dtk + tahan = berulang)
            if fr.pressed[2] || is_key_pressed(KeyCode::F) || is_key_pressed(KeyCode::J) {
                self.combat.atk_buf = 0.15;
            }
            if self.combat.atk_gate && !fr.held[2] && !is_key_down(KeyCode::F) && !is_key_down(KeyCode::J) {
                self.combat.atk_gate = false;
            }
            // PANAH: TAHAN Serang menarik tali dulu, LEPAS menembak.
            // Tap = tembakan lemah, tarikan penuh = damage tier panah.
            // Auto-aim dikunci saat lepas, lalu lurus tanpa homing.
            // Tahan-berulang tidak berlaku untuk panah (siklus tarik-lepas).
            let atk_held = fr.held[2] || is_key_down(KeyCode::F) || is_key_down(KeyCode::J);
            if self.progress.weapon == 2 {
                let can_draw = self.combat.cooldown <= 0.0 && !self.guard.blocking
                    && self.guard.block_recover <= 0.0 && self.guard.dash_t <= 0.0
                    && self.guard.guard_break_t <= 0.0 && !self.combat.atk_gate;
                if self.guard.bow_draw_t > 0.0 && (self.guard.blocking
                    || self.guard.guard_break_t > 0.0) {
                    self.guard.bow_draw_t = 0.0; // block/stagger membatalkan tarikan
                } else if self.guard.bow_draw_t > 0.0 && atk_held {
                    self.guard.bow_draw_t = (self.guard.bow_draw_t + fr.dt).min(BOW_DRAW_FULL);
                    // pose menarik tali mengikuti progres tarikan
                    self.combat.slash_dur = 0.16;
                    self.combat.slash = 0.16 * (1.0 - 0.7
                        * (self.guard.bow_draw_t / BOW_DRAW_FULL).clamp(0.0, 1.0));
                } else if self.guard.bow_draw_t > 0.0
                    || (can_draw && self.combat.atk_buf > 0.0 && !atk_held) {
                    // lepas tali (atau tap ter-buffer yang sudah lepas)
                    let draw_t = self.guard.bow_draw_t;
                    self.guard.bow_draw_t = 0.0;
                    self.combat.atk_buf = 0.0;
                    self.combat.cooldown = BOW_COOLDOWN;
                    self.combat.slash_dur = 0.16;
                    self.combat.slash = self.combat.slash_dur;
                    self.guard.counter_swing = self.guard.counter_t > 0.0;
                    if self.guard.counter_swing { self.guard.counter_t = 0.0; }
                    let bonus = if self.guard.counter_swing { counter_damage(0) } else { 0 };
                    let c = self.player.hero_pos[self.player.leader] - vec2(0.0, 14.0);
                    let speed = bow_speed(draw_t);
                    let dir = auto_aim_direction(
                        join3(&self.entities.world.ai, &self.entities.world.pos, &self.entities.world.vel)
                            .map(|(_, _, p, v)| (p.0, v.0)), c,
                        self.player.hero_dir[self.player.leader], speed, 620.0, -0.5);
                    self.player.hero_dir[self.player.leader] = dir;
                    self.player.vel += dir * 35.0;
                    self.player.squash_v[self.player.leader] -= 2.6;
                    self.player.sway_v[self.player.leader] -= dir.x * 5.0;
                    play_sfx(&self.settings.sounds, SND_VOLLEY,
                        0.45 + 0.45 * (draw_t / BOW_DRAW_FULL).clamp(0.0, 1.0));
                    self.entities.world.spawn_proj(c, dir * speed,
                        bow_damage(draw_t) + bonus, false, 1.6, false,
                        if self.guard.counter_swing { 2 } else { 0 });
                } else if can_draw && atk_held {
                    self.guard.bow_draw_t = 0.001; // mulai menarik tali
                    self.combat.atk_buf = 0.0;
                }
            }
            if self.progress.weapon != 2
                && (self.combat.atk_buf > 0.0 || (!self.combat.atk_gate && atk_held))
                && self.combat.cooldown <= 0.0 && !self.guard.blocking && self.guard.block_recover <= 0.0
                && self.guard.dash_t <= 0.0 && self.guard.guard_break_t <= 0.0 {
                self.combat.atk_buf = 0.0;
                // combo pedang: langkah berikut selama jendela combo hidup;
                // tahan Serang mengalir lewat combo, jeda lama = reset
                self.guard.swing_step = if self.progress.weapon == 0 { combo_step_for(self.guard.combo_step, self.guard.combo_t) }
                    else { 0 };
                self.combat.cooldown = if self.progress.weapon == 0 { combo_cooldown(self.guard.swing_step) }
                    else if self.progress.weapon == 1 { SPEAR_COOLDOWN }
                    else { 0.55 }; // sihir; panah siklus tarik-lepas sendiri
                self.combat.slash_dur = if self.progress.weapon == 1 { 0.28 } // tusukan lambat
                    else if self.progress.weapon == 0 && self.guard.swing_step == 2 { 0.20 }
                    else if self.progress.weapon == 0 { 0.15 } else { 0.16 };
                self.combat.slash = self.combat.slash_dur;
                if self.progress.weapon == 0 {
                    self.guard.combo_step = (self.guard.swing_step + 1) % 3;
                    self.guard.combo_t = COMBO_WINDOW;
                }
                // counter hasil parry: serangan berikutnya berbonus + emas
                self.guard.counter_swing = self.guard.counter_t > 0.0;
                if self.guard.counter_swing { self.guard.counter_t = 0.0; }
                let bonus = if self.guard.counter_swing { counter_damage(0) } else { 0 };
                play_sfx(&self.settings.sounds, match self.progress.weapon { 2 => SND_VOLLEY, 3 => SND_BLIP, _ => SND_SWING },
                    if self.progress.weapon == 3 { 0.5 }
                    else if self.progress.weapon == 0 && self.guard.swing_step == 2 { 0.9 } else { 0.7 });
                let c = self.player.hero_pos[self.player.leader] - vec2(0.0, 14.0);
                let mut dir = self.player.hero_dir[self.player.leader];
                if self.progress.weapon == 3 {
                    dir = auto_aim_direction(
                        join3(&self.entities.world.ai, &self.entities.world.pos, &self.entities.world.vel)
                            .map(|(_, _, p, v)| (p.0, v.0)), c, dir, 380.0, 560.0, -0.5);
                }
                if self.progress.weapon == 3 { self.player.hero_dir[self.player.leader] = dir; }
                // step-in: badan ikut melangkah ke arah serangan, lalu
                // deselerasi gerak memulihkannya (tidak membeku kaku)
                // step-in per tebasan combo, finisher melangkah paling jauh
                self.player.vel += dir * if self.progress.weapon == 0 { [85.0, 95.0, 135.0][self.guard.swing_step as usize] }
                    else if self.progress.weapon == 1 { 55.0 } else { 35.0 }; // tusukan: langkah kecil, komitmen di tempat
                self.player.squash_v[self.player.leader] -= 2.6;
                self.player.sway_v[self.player.leader] -= dir.x * 5.0;
                match self.progress.weapon {
                    0 | 1 => {
                        let (reach, dmg) = if self.progress.weapon == 0 {
                                (combo_reach(self.guard.swing_step), combo_damage(self.guard.swing_step) + bonus)
                            } else { (SPEAR_REACH, SPEAR_DAMAGE + bonus) };
                        let mut hit_any = false;
                        for idx in 0..self.entities.world.ai.len() {
                            let e = self.entities.world.ai.entity_at(idx);
                            let to = self.entities.world.pos_of(e) - c;
                            let dist = to.length();
                            // jarak sangat dekat selalu kena: arah ke slime yang
                            // menempel di pusat pemain tidak terdefinisi
                            if (if self.progress.weapon == 1 {
                                    spear_thrust_hits(c, dir, self.entities.world.pos_of(e))
                                } else {
                                    dist < reach && (dist < 30.0
                                        || to.normalize_or_zero().dot(dir) > 0.25)
                                })
                                && !shot_blocked(c, self.entities.world.pos_of(e) - vec2(0.0, 10.0)) {
                                let w = &mut self.entities.world;
                                w.health.get_mut(e).unwrap().hp -= dmg;
                                w.feedback.get_mut(e).unwrap().flash = 0.15;
                                let a = w.ai.get_mut(e).unwrap();
                                if matches!(a.state, SlimeState::Wander | SlimeState::Alert) {
                                    a.state = SlimeState::Chase; // diserang = aggro
                                    a.state_t = 0.0;
                                }
                                // knockback: finisher combo mendorong paling
                                // jauh; brute tetap tahan
                                let brute = w.brute.get(e).unwrap().0;
                                w.vel.get_mut(e).unwrap().0 += dir * if brute {
                                    if self.progress.weapon == 0 && self.guard.swing_step == 2 { 95.0 } else { 55.0 }
                                } else if self.progress.weapon == 0 && self.guard.swing_step == 2 { 300.0 }
                                else { 160.0 };
                                hit_any = true;
                            }
                        }
                        if hit_any {
                            play_sfx(&self.settings.sounds, SND_HIT, 0.8);
                            self.combat.hit_stop = self.combat.hit_stop.max(if self.guard.counter_swing { 0.09 }
                                else if self.progress.weapon == 0 && self.guard.swing_step == 2 { 0.075 }
                                else if self.progress.weapon == 0 { 0.045 } else { 0.055 });
                            if self.guard.counter_swing { self.combat.trauma = (self.combat.trauma + 0.3).min(1.0); }
                            if self.progress.weapon == 0 && self.guard.swing_step == 2 {
                                self.combat.trauma = (self.combat.trauma + 0.2).min(1.0);
                            }
                        }
                    }
                    _ => { self.entities.world.spawn_proj(c, dir * 380.0, MAGE_DAMAGE + bonus,
                        true, 2.2, false,
                        if self.guard.counter_swing { 2 } else { 0 }); }
                }
            }
            // sistem proyektil: query join Shot+Position+Velocity+Life
            // x slime (Ai+Position+...), spawn partikel jejak di tengah
            // iterasi aman karena komponen proyektil disalin ke lokal
            for idx in 0..self.entities.world.shot.len() {
                let pe = self.entities.world.shot.entity_at(idx);
                let shot = *self.entities.world.shot.get(pe).unwrap();
                let prev = self.entities.world.pos_of(pe);
                let pvel = self.entities.world.vel.get(pe).unwrap().0;
                let ppos = prev + pvel * fr.dt;
                let mut plife = self.entities.world.life.get(pe).unwrap().0 - fr.dt;
                // cek segmen, bukan cuma titik akhir: di FPS rendah panah
                // skill bergerak 42 unit/frame dan bisa menembus sudut rumah
                if proj_solid((ppos.x / T).floor() as i32, (ppos.y / T).floor() as i32)
                    || shot_blocked(prev, ppos) { plife = 0.0; }
                for sidx in 0..self.entities.world.ai.len() {
                    let e = self.entities.world.ai.entity_at(sidx);
                    let center = self.entities.world.pos_of(e) - vec2(0.0, 10.0);
                    let ab = ppos - prev;
                    let t = if ab.length_squared() > 0.0 {
                        ((center - prev).dot(ab) / ab.length_squared()).clamp(0.0, 1.0)
                    } else { 0.0 };
                    if plife > 0.0 && (prev + ab * t - center).length() < 22.0 {
                        let w = &mut self.entities.world;
                        w.health.get_mut(e).unwrap().hp -= shot.dmg;
                        let fb = w.feedback.get_mut(e).unwrap();
                        fb.flash = 0.15;
                        // orb sihir PEMAIN memberi slow (refresh, tanpa
                        // stack); tembakan pendamping tidak berubah
                        if shot.magic && !shot.ally {
                            fb.slow_t = slow_refresh(fb.slow_t);
                        }
                        let a = w.ai.get_mut(e).unwrap();
                        if matches!(a.state, SlimeState::Wander | SlimeState::Alert) {
                            a.state = SlimeState::Chase; // ditembak = aggro
                            a.state_t = 0.0;
                        }
                        let brute = w.brute.get(e).unwrap().0;
                        w.vel.get_mut(e).unwrap().0 += pvel.normalize_or_zero()
                            * if brute { 25.0 } else if shot.ally { 60.0 } else { 120.0 };
                        plife = 0.0;
                        // tembakan pendamping tidak memicu hit-stop pemain
                        if !shot.ally {
                            play_sfx(&self.settings.sounds, SND_HIT, 0.7);
                            self.combat.hit_stop = self.combat.hit_stop.max(if shot.power == 2 { 0.09 }
                                else if shot.power == 1 { 0.07 }
                                else if shot.magic { 0.06 } else { 0.04 });
                        }
                    }
                }
                self.entities.world.pos.get_mut(pe).unwrap().0 = ppos;
                self.entities.world.life.get_mut(pe).unwrap().0 = plife;
                if shot.magic && (fr.time * 30.0) as i32 % 2 == 0 {
                    self.entities.world.spawn_particle(ppos, vec2(0.0, -20.0), 0.3, PURPLE);
                }
                if shot.power > 0 { // jejak skill (cyan) / counter (emas)
                    self.entities.world.spawn_particle(ppos, vec2(0.0, -12.0), 0.28,
                        if shot.power == 2 { Color::new(1.0, 0.82, 0.30, 1.0) }
                            else { Color::new(0.55, 0.90, 1.0, 1.0) });
                }
            }
            // proyektil habis umur/kena: despawn semua komponennya,
            // urutan yang selamat dipertahankan
            let dead_projs: Vec<Entity> = join2(&self.entities.world.shot, &self.entities.world.life)
                .filter(|(_, _, l)| l.0 <= 0.0).map(|(e, _, _)| e).collect();
            for e in dead_projs { self.entities.world.despawn(e); }

            // slime mati -> pelajaran + self.progress.bahan masakan + bab berikutnya
            let before = self.entities.world.ai.len();
            let dead_pos: Vec<Vec2> = join2(&self.entities.world.health, &self.entities.world.pos)
                .filter(|(_, h, _)| h.hp <= 0).map(|(_, _, p)| p.0).collect();
            for pos in dead_pos {
                for i in 0..10 {
                    let a = i as f32 * 0.63;
                    self.entities.world.spawn_particle(pos - vec2(0.0, 10.0),
                        vec2(a.cos(), a.sin()) * 130.0, 0.5, LIME);
                }
            }
            let dead_slimes: Vec<Entity> = self.entities.world.health.iter()
                .filter(|(_, h)| h.hp <= 0).map(|(e, _)| e).collect();
            for e in dead_slimes { self.entities.world.despawn(e); }
            let dead = (before - self.entities.world.ai.len()) as i32;
            if dead > 0 {
                play_sfx(&self.settings.sounds, SND_DEATH, 0.8);
                self.progress.kills += dead;
                self.progress.bahan += dead;
                self.combat.hit_stop = self.combat.hit_stop.max(0.09); // kill: tier lebih berat
                self.combat.trauma = (self.combat.trauma + 0.25).min(1.0);
                if self.progress.bahan >= 3 && self.progress.hp < 10 {
                    play_sfx(&self.settings.sounds, SND_COOK, 0.8);
                    self.progress.bahan -= 3;
                    self.progress.hp = (self.progress.hp + 3).min(10);
                    self.combat.banner = "Memasak hasil buruan: tenaga pulih. Merawat diri juga pelajaran.".into();
                } else {
                    self.combat.banner = LESSONS[(self.progress.kills as usize - 1) % LESSONS.len()].into();
                }
                self.combat.banner_timer = 2.6;
                if self.progress.chapter + 1 < CHAPTERS.len() && self.progress.kills >= (self.progress.chapter as i32 + 1) * 3 {
                    self.progress.chapter += 1;
                    self.progress.line = 0;
                    self.progress.state = State::Story;
                    self.progress.invuln = self.progress.invuln.max(1.0);
                    self.player.vel = vec2(0.0, 0.0);
                    self.save_now(); // autosave di batas bab (save-systems)
                } else {
                    // kill/self.progress.bahan/masak adalah progres inti: simpan sekarang,
                    // jangan tunggu autosave 15 dtk (aplikasi bisa ditutup)
                    self.save_now();
                }
            }
            // spawn slime di sekitar pemimpin (menguat per bab/jarak)
            let ring = (fr.view_w / 2.0 + 90.0).max(500.0);
            self.entities.spawn_timer -= fr.dt;
            if self.entities.spawn_timer <= 0.0 && self.entities.world.ai.len() < 3 {
                self.entities.spawn_timer = 2.5;
                let a = rand::gen_range(0.0, std::f32::consts::TAU);
                let pos = self.player.hero_pos[self.player.leader] + vec2(a.cos(), a.sin()) * rand::gen_range(ring, ring + 160.0);
                if !blocked(pos) {
                    let max_hp = 3 + (self.progress.chapter as i32
                        + ((self.player.hero_pos[self.player.leader].x / 2400.0) as i32).clamp(0, 3)).min(5);
                    // varian brute bertanduk: bab lanjut / Gunung Kuil, 1 dari 4
                    let brute = (self.progress.chapter >= 6 || biome((pos.x / T).floor() as i32) == 4)
                        && rand::gen_range(0, 4) == 0;
                    let e = self.entities.world.spawn_slime(pos,
                        if brute { max_hp + 4 } else { max_hp },
                        rand::gen_range(-0.8, 0.8), brute);
                    let a = self.entities.world.ai.get_mut(e).unwrap();
                    a.hop = rand::gen_range(0.2, 1.0);
                    a.atk_cd = rand::gen_range(0.3, 0.9); // stagger antar slime
                }
            }
            let mut died = false;
            // AI slime (gamedev-game-ai FSM): Wander -> Alert (telegraph "!") ->
            // Chase (flank + separation) -> Windup (ancang-ancang) -> Lunge
            // (terjangan ke posisi pemain saat windup mulai, bisa dihindari)
            // -> Recover. Lepas aggro lewat hysteresis LEASH_R.
            let mut spos = [Vec2::ZERO; 8]; // posisi untuk separation, tanpa alokasi
            let sn = self.entities.world.ai.len().min(8);
            for i in 0..sn {
                spos[i] = self.entities.world.pos_of(self.entities.world.ai.entity_at(i));
            }
            // penanda audio parry ala Clair Obscur: denting berbunyi saat
            // ETA terjangan mendarat mencapai PARRY_CUE_LEAD. Beberapa
            // musuh ancang-ancang bersamaan: yang paling dekat mendarat
            // yang berbunyi, sisanya di-throttle (tidak menumpuk jadi noise).
            if self.combat.cue_cd <= 0.0 {
                let mut best: Option<(Entity, f32, f32)> = None; // entitas, eta, dist
                for idx in 0..self.entities.world.ai.len() {
                    let e = self.entities.world.ai.entity_at(idx);
                    let w = &self.entities.world;
                    if w.feedback.get(e).unwrap().cue_done { continue; }
                    let a = w.ai.get(e).unwrap();
                    let pos = w.pos_of(e);
                    let brute = w.brute.get(e).unwrap().0;
                    let dist = (self.player.hero_pos[self.player.leader] - pos).length();
                    let speed = if a.state == SlimeState::Lunge {
                        w.vel.get(e).unwrap().0.length()
                    } else { lunge_speed(brute, self.progress.chapter) };
                    let Some(eta) = parry_cue_eta(a.state, a.state_t, dist,
                                                  brute, speed) else { continue };
                    let eta = eta / slow_factor(w.feedback.get(e).unwrap().slow_t);
                    let on_screen = pos.x > self.player.cam.x - 80.0
                        && pos.x < self.player.cam.x + fr.view_w + 80.0
                        && pos.y > self.player.cam.y - 80.0
                        && pos.y < self.player.cam.y + VIEW_H + 80.0;
                    // self.progress.invuln harus sudah habis saat mendarat, kalau tidak
                    // parry memang tidak bisa dan cue cuma menyesatkan.
                    // Terjangan yang sudah melewati pemain juga tidak:
                    // eta-nya naik lagi saat menjauh dan cue terlambat
                    // berbunyi sesudah serangan lewat.
                    let approaching = a.state == SlimeState::Windup
                        || w.vel.get(e).unwrap().0.dot(self.player.hero_pos[self.player.leader] - pos) > 0.0;
                    if parry_cue_due(eta) && self.progress.invuln <= eta && on_screen
                        && approaching
                        && lunge_will_near(pos, a.lunge_target, self.player.hero_pos[self.player.leader])
                        && best.map_or(true, |(_, e, _)| eta < e) {
                        best = Some((e, eta, dist));
                    }
                }
                if let Some((e, eta, dist)) = best {
                    self.entities.world.feedback.get_mut(e).unwrap().cue_done = true;
                    // penanda visual sinkron denting: cincin menyempit +
                    // "!" putih-emas di musuh = SEKARANG parry (beda dari
                    // kedip oranye windup = ancang-ancang). Durasi cincin
                    // = sisa eta sebenarnya, bukan lead penuh, supaya
                    // cincin selesai menyempit tepat saat mendarat walau
                    // cue sedikit terlambat oleh throttle.
                    self.entities.world.feedback.get_mut(e).unwrap().cue_mark_t = eta;
                    self.combat.cue_cd = 0.2;
                    // volume sedikit mengikuti jarak, tetap jelas di
                    // jangkauan parry (audio-design: penanda di atas ambient);
                    // pitch divariasi acak +-3% supaya organik
                    let vol = (1.1 - dist / 600.0).clamp(0.8, 1.0);
                    let step = rand::gen_range(0, 5) as usize;
                    play_sfx(&self.settings.sounds, cue_sound_index(self.entities.world.brute.get(e).unwrap().0, step), vol);
                }
            }
            // sistem AI musuh: query komponen slime (Ai driver urut
            // spawn, join Position/Velocity/Health/Brute/Feedback per
            // Entity); komponen disalin ke lokal supaya spawn
            // partikel/cincin parry-block di tengah iterasi aman,
            // lalu ditulis balik di akhir iterasi
            for idx in 0..self.entities.world.ai.len() {
                let e = self.entities.world.ai.entity_at(idx);
                let w = &self.entities.world;
                let mut pos = w.pos_of(e);
                let mut vel = w.vel.get(e).unwrap().0;
                let mut health = *w.health.get(e).unwrap();
                let mut a = *w.ai.get(e).unwrap();
                let brute = w.brute.get(e).unwrap().0;
                let mut fb = *w.feedback.get(e).unwrap();
                fb.flash = (fb.flash - fr.dt).max(0.0);
                fb.slow_t = slow_step(fb.slow_t, fr.dt);
                let sdt = fr.dt * slow_factor(fb.slow_t); // waktu musuh saat slow
                a.atk_cd = (a.atk_cd - sdt).max(0.0);
                fb.cue_mark_t = (fb.cue_mark_t - fr.dt).max(0.0);
                fb.warn_cd = (fb.warn_cd - fr.dt).max(0.0);
                a.state_t += sdt;
                let to_player = self.player.hero_pos[self.player.leader] - pos;
                let dist = to_player.length();
                let next = slime_transition(a.state, a.state_t, dist, a.atk_cd <= 0.0, windup_time(brute));
                if next != a.state {
                    match next {
                        SlimeState::Alert => {
                            vel *= 0.2;
                            // seruan pendamping: musuh datang dari belakang/
                            // luar layar (dithrottle supaya tidak spam)
                            let behind = to_player.normalize_or_zero()
                                .dot(self.player.hero_dir[self.player.leader]) < -0.15;
                            let off_screen = pos.x < self.player.cam.x || pos.x > self.player.cam.x + fr.view_w
                                || pos.y < self.player.cam.y || pos.y > self.player.cam.y + VIEW_H;
                            if self.companion.callout_cd <= 0.0 && (behind || off_screen) {
                                self.companion.callout = if behind { "Di belakangmu!".into() }
                                    else { "Awas, musuh mendekat!".into() };
                                self.companion.callout_t = 1.7;
                                self.companion.callout_cd = 4.5;
                            }
                        }
                        SlimeState::Windup => {
                            a.lunge_target = self.player.hero_pos[self.player.leader];
                            fb.cue_done = false; // serangan baru, penanda baru
                        }
                        SlimeState::Lunge => {
                            let d = (a.lunge_target - pos).normalize_or_zero();
                            vel = d * lunge_speed(brute, self.progress.chapter);
                            a.atk_cd = 1.4;
                        }
                        SlimeState::Wander => a.home = pos,
                        _ => {}
                    }
                    a.state = next;
                    a.state_t = 0.0;
                }
                let low_hp = health.hp * 10 <= health.max_hp * 3;
                a.hop -= sdt;
                match a.state {
                    SlimeState::Wander => {
                        if a.hop <= 0.0 {
                            a.hop = rand::gen_range(1.0, 1.5);
                            let ang = rand::gen_range(0.0, std::f32::consts::TAU);
                            // bias lembut ke pemain supaya pertemuan tetap
                            // terjadi; jauh dari rumah -> bias pulang
                            let home_w = if (a.home - pos).length() > 190.0 { 0.9 } else { 0.0 };
                            let dir = (vec2(ang.cos(), ang.sin())
                                + to_player.normalize_or_zero() * 0.45
                                + (a.home - pos).normalize_or_zero() * home_w)
                                .normalize_or_zero();
                            vel = steer_avoid(pos, dir) * 62.0;
                        }
                        vel *= (-sdt * 3.2).exp();
                    }
                    SlimeState::Alert | SlimeState::Windup | SlimeState::Recover => {
                        vel *= (-sdt * 6.0).exp(); // berhenti: telegraph terbaca
                    }
                    SlimeState::Chase => {
                        if a.hop <= 0.0 {
                            a.hop = if low_hp { 0.38 } else { 0.5 };
                            // flank: titik keliling di sekitar pemain, bukan
                            // semua slime menabrak dari arah yang sama
                            let radial = (pos - self.player.hero_pos[self.player.leader]).normalize_or_zero();
                            let radial = if radial == vec2(0.0, 0.0) { vec2(1.0, 0.0) } else { radial };
                            let (ca, sa) = (a.flank.cos(), a.flank.sin());
                            let flank_pt = self.player.hero_pos[self.player.leader]
                                + vec2(radial.x * ca - radial.y * sa,
                                       radial.x * sa + radial.y * ca) * 44.0;
                            let mut dir = (flank_pt - pos).normalize_or_zero();
                            for i in 0..sn { // separation steering
                                if i == idx { continue; }
                                let away = pos - spos[i];
                                let d = away.length();
                                if d > 0.1 && d < 62.0 {
                                    dir += away / d * (62.0 - d) / 62.0 * 0.8;
                                }
                            }
                            vel = steer_avoid(pos, dir.normalize_or_zero())
                                * (100.0 + self.progress.chapter as f32 * 14.0)
                                * if brute { 0.72 } else { 1.0 };
                        }
                        vel *= (-sdt * 3.2).exp();
                    }
                    SlimeState::Lunge => {
                        vel *= (-sdt * 1.1).exp(); // dash berkomitmen, bisa dihindari
                        if a.state_t > 0.15
                            && (pos - a.lunge_target).length() < 26.0 {
                            a.state = SlimeState::Recover;
                            a.state_t = 0.0;
                        }
                    }
                }
                let old = pos;
                pos.x += vel.x * sdt;
                if blocked(pos) { pos.x = old.x; vel.x = 0.0; }
                pos.y += vel.y * sdt;
                if blocked(pos) { pos.y = old.y; vel.y = 0.0; }
                // peringatan bahaya kontak: musuh aggro mendekat tanpa
                // menerjang dan damage kontak sebentar lagi kena. Ketuk
                // rendah lembut, throttle per musuh 1,2 dtk + global 0,45
                // dtk supaya pengejaran tidak jadi bunyi terus-menerus.
                // Jendela parry terbuka = tidak perlu diperingatkan.
                if self.combat.contact_cue_cd <= 0.0 && fb.warn_cd <= 0.0 && self.guard.parry_t <= 0.0 {
                    let to_p = self.player.hero_pos[self.player.leader] - pos;
                    let d = to_p.length();
                    let closing = if d > 0.1 {
                        (vel - self.player.vel).dot(to_p / d)
                    } else { 0.0 };
                    if contact_cue_due(a.state, d, closing, self.progress.invuln) {
                        play_sfx(&self.settings.sounds, SND_CONTACT, 0.6);
                        fb.warn_cd = 1.2;
                        self.combat.contact_cue_cd = 0.45;
                    }
                }
                // PARRY berhasil: serangan mendarat di dalam jendela tangkis.
                // Damage batal, slow-mo singkat (hit-stop tier besar), kilat +
                // cincin percikan, musuh stagger lama, counter terbuka.
                if parry_catches(a.state, self.guard.parry_t, (pos - self.player.hero_pos[self.player.leader]).length(),
                    if dash_invulnerable(self.guard.dash_t) { 1.0 } else { self.progress.invuln }) {
                    self.guard.parry_t = 0.0;
                    self.guard.counter_t = COUNTER_WINDOW;
                    self.guard.parry_fx_t = 0.30;
                    self.progress.invuln = 0.6;
                    self.combat.hit_stop = self.combat.hit_stop.max(0.14);
                    self.combat.trauma = (self.combat.trauma + 0.35).min(1.0);
                    self.player.squash_v[self.player.leader] += 4.0;
                    play_sfx(&self.settings.sounds, SND_PARRY, 1.0);
                    let away = (pos - self.player.hero_pos[self.player.leader]).normalize_or_zero();
                    vel += away * if brute { 130.0 } else { 280.0 };
                    // parry berhasil MELUKAI penyerang (sekali per parry:
                    // self.guard.parry_t langsung nol + musuh stagger Recover)
                    health.hp -= PARRY_DAMAGE;
                    for i in 0..10 {
                        let a = i as f32 * std::f32::consts::TAU / 10.0;
                        self.entities.world.spawn_particle(pos - vec2(0.0, 12.0), vec2(a.cos(), a.sin()) * 170.0 + away * 90.0, 0.35, Color::new(1.0, 0.45, 0.25, 1.0));
                    }
                    fb.flash = 0.25;
                    a.state = SlimeState::Recover;
                    a.state_t = -0.65; // stagger ~1,2 dtk: terbuka dihajar
                    a.atk_cd = a.atk_cd.max(1.6);
                    self.entities.world.spawn_ring(self.player.hero_pos[self.player.leader] - vec2(0.0, 16.0), Color::new(1.0, 0.85, 0.35, 1.0));
                    for i in 0..18 {
                        let a = i as f32 * std::f32::consts::TAU / 18.0;
                        self.entities.world.spawn_particle(self.player.hero_pos[self.player.leader] - vec2(0.0, 16.0), vec2(a.cos(), a.sin()) * 240.0, 0.4, Color::new(1.0, 0.88, 0.45, 1.0));
                    }
                    self.combat.banner = format!("PARRY! Musuh kena {} damage. Counter siap!",
                        PARRY_DAMAGE);
                    self.combat.banner_timer = 1.4;
                } else if self.progress.invuln <= 0.0 && !dash_invulnerable(self.guard.dash_t)
                    && (pos - self.player.hero_pos[self.player.leader]).length() < 30.0 {
                    if matches!(a.state, SlimeState::Wander | SlimeState::Alert) {
                        a.state = SlimeState::Chase; // ditabrak pemain = aggro
                        a.state_t = 0.0;
                    }
                    let raw = (1 + self.progress.chapter as i32 / 4).min(2);
                    let away = (self.player.hero_pos[self.player.leader] - pos).normalize_or_zero();
                    // block BERARAH: hanya serangan dari kerucut depan yang
                    // tertahan; dari samping-belakang lolos full damage
                    // dengan feedback luka biasa (tanpa percikan guard)
                    if self.guard.blocking && block_covers(self.player.hero_dir[self.player.leader], -away) {
                        // BLOCK: damage jadi chip, knockback pemain kecil,
                        // musuh terpental, percikan di muka guard, self.guard.stamina
                        // terkuras (brute lebih berat)
                        self.progress.hp -= blocked_damage(raw);
                        self.guard.block_hit = true;
                        play_sfx(&self.settings.sounds, SND_BLOCK, 0.9);
                        self.progress.invuln = 0.7;
                        self.player.squash_v[self.player.leader] -= 2.0;
                        self.player.hurt_t[self.player.leader] = 0.22;
                        self.player.hurt[self.player.leader] = vec2(away.x * 0.35, 0.35);
                        self.combat.hit_stop = self.combat.hit_stop.max(0.03);
                        self.combat.trauma = (self.combat.trauma + 0.22).min(1.0);
                        vel += -away * if brute { 50.0 } else { 140.0 };
                        let face = self.player.hero_pos[self.player.leader] - vec2(0.0, 16.0) - away * 26.0;
                        for i in 0..8 {
                            let a = (-away).y.atan2((-away).x)
                                + (i as f32 - 3.5) * 0.22;
                            self.entities.world.spawn_particle(face, vec2(a.cos(), a.sin()) * 210.0, 0.3, Color::new(0.80, 0.90, 1.0, 1.0));
                        }
                        self.player.hero_pos[self.player.leader] += away * 8.0;
                        if blocked(self.player.hero_pos[self.player.leader]) { self.player.hero_pos[self.player.leader] -= away * 8.0; }
                        let (left, broken) = stamina_block_hit(self.guard.stamina, brute);
                        self.guard.stamina = left;
                        self.guard.stamina_idle = 0.0;
                        if broken {
                            // GUARD BREAK: hantaman ini tetap chip, lalu
                            // guard jatuh -- stagger rentan, bintang pecah,
                            // self.guard.stamina terisi lagi selama stagger
                            self.guard.guard_break_t = GUARD_BREAK_T;
                            self.guard.blocking = false;
                            self.guard.block_armed = false;
                            self.guard.parry_t = 0.0;
                            play_sfx(&self.settings.sounds, SND_GUARD_BREAK, 1.0);
                            self.combat.trauma = (self.combat.trauma + 0.45).min(1.0);
                            self.player.squash_v[self.player.leader] -= 4.0;
                            self.player.hurt_t[self.player.leader] = 0.55;
                            self.player.hurt[self.player.leader] = vec2(away.x * 0.9, 0.9);
                            self.combat.banner = "GUARD BREAK! Stamina habis, guard pecah!".into();
                            self.combat.banner_timer = 1.6;
                            for i in 0..14 {
                                let a = i as f32 * std::f32::consts::TAU / 14.0;
                                self.entities.world.spawn_particle(self.player.hero_pos[self.player.leader] - vec2(0.0, 30.0), vec2(a.cos(), a.sin()) * 150.0
                                        - vec2(0.0, 70.0), 0.55, Color::new(1.0, 0.85, 0.30, 1.0));
                            }
                        }
                    } else {
                        self.progress.hp -= raw;
                        play_sfx(&self.settings.sounds, SND_HURT, 0.8);
                        self.progress.invuln = 1.0;
                        self.player.squash_v[self.player.leader] -= 4.0;
                        let amp = if raw >= 2 { 1.25 } else { 1.0 };
                        self.player.hurt_t[self.player.leader] = 0.38;
                        self.player.hurt[self.player.leader] = vec2(away.x * amp, amp);
                        self.player.sway_v[self.player.leader] += away.x * 7.0;
                        self.combat.hit_stop = self.combat.hit_stop.max(0.04);
                        self.combat.trauma = (self.combat.trauma + 0.55).min(1.0);
                        self.player.hero_pos[self.player.leader] += away * 26.0;
                        if blocked(self.player.hero_pos[self.player.leader]) { self.player.hero_pos[self.player.leader] -= away * 26.0; }
                    }
                    if self.progress.hp <= 0 {
                        self.progress.hp = 10;
                        died = true;
                        self.player.hurt_t[self.player.leader] = 0.95;
                        self.player.hurt[self.player.leader] = vec2(away.x * 1.4, 1.4);
                        self.progress.invuln = 2.0;
                        self.player.vel = vec2(0.0, 0.0);
                        self.player.hero_pos = [vec2(5.0 * T, 2.0 * T), vec2(4.0 * T, 2.0 * T)];
                        self.player.trail.clear();
                        self.player.cam = self.player.hero_pos[self.player.leader] - vec2(fr.view_w, VIEW_H) / 2.0;
                        self.combat.banner = "Kalah bukan akhir. Istirahat di desa, lalu coba lagi.".into();
                        self.combat.banner_timer = 3.0;
                    }
                }
                let w = &mut self.entities.world;
                w.pos.get_mut(e).unwrap().0 = pos;
                w.vel.get_mut(e).unwrap().0 = vel;
                *w.health.get_mut(e).unwrap() = health;
                *w.ai.get_mut(e).unwrap() = a;
                *w.feedback.get_mut(e).unwrap() = fb;
            }
            if died {
                self.entities.world.clear_slimes(); self.entities.world.clear_projs(); self.companion.volley = 0; self.companion.callout_t = 0.0;
                self.guard.parry_t = 0.0; self.guard.counter_t = 0.0; self.player.follower_vel = vec2(0.0, 0.0);
                self.guard.blocking = false; self.guard.block_armed = false;
                self.guard.stamina = STAMINA_MAX; self.guard.guard_break_t = 0.0;
                self.guard.combo_step = 0; self.guard.combo_t = 0.0;
                self.guard.dash_t = 0.0; self.guard.dash_buf = 0.0;
                self.companion.dash_t = 0.0;
                self.guard.dash_ghosts.clear();
                self.progress.fish_state = FishState::Idle;
                self.save_now();
            }
            // autosave berkala ter-throttle (save-systems), bukan tiap frame
            self.progress.autosave_t -= fr.dt;
            if self.progress.autosave_t <= 0.0 { self.progress.autosave_t = 15.0; self.save_now(); }
            // separation antar slime: query Position per pasangan indeks
            // Ai (urutan spawn), dorong saling menjauh bila terlalu dekat
            for i in 0..self.entities.world.ai.len() {
                for j in i + 1..self.entities.world.ai.len() {
                    let (ei, ej) = (self.entities.world.ai.entity_at(i),
                                    self.entities.world.ai.entity_at(j));
                    let (pi, pj) = (self.entities.world.pos_of(ei),
                                    self.entities.world.pos_of(ej));
                    let d = pj - pi;
                    let dist = d.length();
                    if dist > 0.1 && dist < 30.0 {
                        let push = d / dist * (30.0 - dist) / 2.0;
                        let (a, b) = (pi - push, pj + push);
                        if !blocked(a) { self.entities.world.pos.get_mut(ei).unwrap().0 = a; }
                        if !blocked(b) { self.entities.world.pos.get_mut(ej).unwrap().0 = b; }
                    }
                }
            }
            // cull slime yang tertinggal jauh: despawn semua komponennya
            let far_slimes: Vec<Entity> = join2(&self.entities.world.ai, &self.entities.world.pos)
                .filter(|(_, _, p)| (p.0 - self.player.hero_pos[self.player.leader]).length() >= ring + 420.0)
                .map(|(e, _, _)| e).collect();
            for e in far_slimes { self.entities.world.despawn(e); }
            // tombol konteks: Bicara (dekat warga) / Pancing-Tarik (dekat air)
            // / Gali (di tempat lain). Satu tombol, layout terverifikasi utuh.
            // stagger guard break tidak bisa kabur lewat dialog warga /
            // tarik kail / gali: tombol konteks ikut terkunci
            let ctx_pressed = (fr.pressed[1] || is_key_pressed(KeyCode::G))
                && self.guard.guard_break_t <= 0.0;
            if self.progress.fish_state != FishState::Idle
                && (self.player.hero_pos[self.player.leader] - self.progress.bobber).length() > 170.0 {
                self.progress.fish_state = FishState::Idle; // menjauh: kail ditarik pulang
                self.combat.banner = "Kail ditarik pulang.".into();
                self.combat.banner_timer = 1.6;
            }
            if self.progress.fish_state != FishState::Idle {
                let (ns, nt, ev) = fish_step(self.progress.fish_state, self.progress.fish_t, fr.dt, ctx_pressed);
                self.progress.fish_state = ns;
                self.progress.fish_t = nt;
                match ev {
                    "bite" => {
                        play_sfx(&self.settings.sounds, SND_SPLASH, 0.8);
                        for i in 0..8 {
                            let a = i as f32 * 0.79;
                            self.entities.world.spawn_particle(self.progress.bobber,
                                vec2(a.cos(), a.sin()) * 70.0 - vec2(0.0, 60.0),
                                0.4, Color::new(0.65, 0.85, 1.0, 1.0));
                        }
                    }
                    "catch" => {
                        play_sfx(&self.settings.sounds, SND_CATCH, 0.9);
                        self.progress.ikan += 1;
                        if self.progress.ikan >= 2 && self.progress.hp < 10 {
                            self.progress.ikan -= 2;
                            self.progress.hp = (self.progress.hp + 4).min(10);
                            play_sfx(&self.settings.sounds, SND_COOK, 0.8);
                            self.combat.banner = "Ikan bakar matang: tenaga pulih. Sabar itu berbuah.".into();
                        } else {
                            self.combat.banner = format!("Dapat self.progress.ikan! (Ikan: {})", self.progress.ikan);
                        }
                        self.combat.banner_timer = 2.4;
                        self.save_now();
                    }
                    "escape" => {
                        self.combat.banner = "Ikannya lepas... coba lagi, sabar.".into();
                        self.combat.banner_timer = 2.0;
                    }
                    "scare" => {
                        self.combat.banner = "Terlalu cepat, ikannya kaget.".into();
                        self.combat.banner_timer = 1.8;
                    }
                    _ => {}
                }
            } else if ctx_pressed && self.progress.state == State::Play && !died {
                // self.progress.state bisa baru berubah ke Story di frame ini (kill pemicu
                // bab) atau pemain baru mati/respawn: tombol konteks tidak
                // boleh menimpa dialog bab dengan Talk/memancing/menggali
                if let Some(npc) = fr.near_npc {
                    self.progress.talk_npc = npc;
                    self.progress.talk_line = 0;
                    self.progress.state = State::Talk;
                    self.player.vel = vec2(0.0, 0.0);
                    play_sfx(&self.settings.sounds, SND_BLIP, 0.8);
                } else if fr.near_water {
                    // lempar kail ke tile air terdekat
                    let (cx, cy) = ((self.player.hero_pos[self.player.leader].x / T).floor() as i32,
                                    (self.player.hero_pos[self.player.leader].y / T).floor() as i32);
                    let mut best: Option<Vec2> = None;
                    for dy in -3..=3 {
                        for dx in -3..=3 {
                            if is_water(cx + dx, cy + dy) {
                                let c = vec2((cx + dx) as f32 * T + 16.0,
                                             (cy + dy) as f32 * T + 16.0);
                                if best.map_or(true, |b| (c - self.player.hero_pos[self.player.leader]).length()
                                    < (b - self.player.hero_pos[self.player.leader]).length()) {
                                    best = Some(c);
                                }
                            }
                        }
                    }
                    if let Some(c) = best {
                        self.progress.bobber = c;
                        self.progress.fish_state = FishState::Wait;
                        self.progress.fish_t = rand::gen_range(1.6, 4.2);
                        play_sfx(&self.settings.sounds, SND_CAST, 0.8);
                        self.combat.banner = "Menunggu self.progress.ikan... tekan Tarik saat ada tanda seru!".into();
                        self.combat.banner_timer = 2.2;
                    }
                } else {
                    // menggali tile di depan pemimpin
                    let d = self.player.hero_dir[self.player.leader];
                    let front = self.player.hero_pos[self.player.leader] + d * T;
                    let (tx, ty) = ((front.x / T).floor() as i32, (front.y / T).floor() as i32);
                    if !solid(tx, ty) && !is_path(tx, ty) && !self.world.edits.contains(&(tx, ty)) {
                        dig_insert(&mut self.world.edits, (tx, ty), self.player.hero_pos[self.player.leader]);
                        play_sfx(&self.settings.sounds, SND_HIT, 0.35);
                        for i in 0..6 {
                            self.entities.world.spawn_particle(vec2(tx as f32 * T + 16.0, ty as f32 * T + 16.0),
                                vec2((i as f32 - 2.5) * 36.0, -70.0 - i as f32 * 12.0),
                                0.45, Color::new(0.55, 0.38, 0.22, 1.0));
                        }
                    }
                }
            }
            particle_system(&mut self.entities.world, fr.dt);
        }
        if self.progress.state != State::Title {
            // kamera: smoothing eksponensial (bebas frame-rate) + look-ahead
            let lead = if self.progress.state == State::Play {
                let l = self.player.vel * 0.16;
                if l.length() > 60.0 { l.normalize() * 60.0 } else { l }
            } else { vec2(0.0, 0.0) };
            let target_cam = self.player.hero_pos[self.player.leader] + lead - vec2(fr.view_w, VIEW_H) / 2.0;
            self.player.cam += (target_cam - self.player.cam) * (1.0 - (-fr.dt * 6.0).exp());
        }

    }

    // draw: dunia, entitas y-sort, efek, HUD, dialog. Tanpa mengubah
    // state permainan (hanya cache teks + daftar urut gambar).
    fn draw(&mut self, fr: &Frame) {
        // ---- gambar dunia top-down (FF I-VI + sentuhan HD-2D) ----
        let shake = self.combat.trauma * self.combat.trauma * 13.0;
        let shx = shake * (fr.time * 47.0).sin() + shake * 0.6 * (fr.time * 31.0).sin();
        let shy = shake * (fr.time * 53.0).cos();
        let sx = |wx: f32| (wx - self.player.cam.x) * fr.s + shx * fr.s;
        let sy = |wy: f32| fr.oy + (wy - self.player.cam.y) * fr.s + shy * fr.s;
        let bidx = biome((self.player.hero_pos[self.player.leader].x / T).floor() as i32);
        let biome_name = if in_village((self.player.hero_pos[self.player.leader].x / T).floor() as i32,
                                       (self.player.hero_pos[self.player.leader].y / T).floor() as i32) {
            "Desa Hikari"
        } else { ["Padang Rumput", "Hutan", "Gurun", "Salju", "Gunung Kuil"][bidx] };
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), biome_colors(bidx).1);
        let tiles_x = (fr.view_w / T).ceil() as i32 + 2;
        let tx0 = (self.player.cam.x / T).floor() as i32 - 1;
        let ty0 = (self.player.cam.y / T).floor() as i32 - 1;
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
                if self.world.edits.contains(&(tx, ty)) { // lubang galian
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
        self.world.items.clear();
        for (i, &(_hx, hy)) in HOUSES.iter().enumerate() {
            self.world.items.push(((hy + 2) as f32 * T, 0, i as i32, 0));
        }
        for (i, &(_nx, ny)) in NPCS.iter().enumerate() {
            self.world.items.push(((ny + 1) as f32 * T, 1, i as i32, 0));
        }
        for ty in ty0..ty0 + 20 {
            for tx in tx0..tx0 + tiles_x {
                if is_tree(tx, ty) { self.world.items.push(((ty + 1) as f32 * T, 2, tx, ty)); }
            }
        }
        self.world.items.push((3.0 * T, 3, 12, 2));
        self.world.items.push((1.0 * T, 3, 5, 0));
        self.world.items.push((1.0 * T, 3, 18, 0));
        for (i, (_, _, p)) in join2(&self.entities.world.ai, &self.entities.world.pos).enumerate() {
            self.world.items.push((p.0.y, 4, i as i32, 0));
        }
        self.world.items.push((self.player.hero_pos[1 - self.player.leader].y, 5, 0, 0));
        self.world.items.push((self.player.hero_pos[self.player.leader].y, 6, 0, 0));
        self.world.items.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        // afterimage dash di bawah semua entitas: siluet hero memudar
        for &(gpos, gkind, gweapon, gface, gdir, age) in self.guard.dash_ghosts.iter() {
            draw_hero_ghost(&self.settings.sprites, gkind, sx(gpos.x), sy(gpos.y), fr.s, gweapon,
                gface, gdir, (1.0 - age / 0.24).clamp(0.0, 1.0));
        }
        for &(_, kind, a, b) in &self.world.items {
            match kind {
                0 => {
                    let (hx, hy) = HOUSES[a as usize];
                    draw_house(sx(hx as f32 * T), sy((hy + 2) as f32 * T), fr.s, a as usize, fr.time);
                }
                1 => {
                    let (nx, ny) = NPCS[a as usize];
                    let to_p = self.player.hero_pos[self.player.leader]
                        - vec2(nx as f32 * T + 16.0, (ny + 1) as f32 * T);
                    let face = if to_p.length() < 150.0 {
                        (to_p.x / 70.0).clamp(-1.0, 1.0)
                    } else { 0.0 };
                    let talk = if self.progress.state == State::Talk
                        && self.progress.talk_npc == a as usize { 1.0 } else { 0.0 };
                    draw_npc(&self.settings.sprites, sx(nx as f32 * T + 16.0), sy((ny + 1) as f32 * T), fr.s,
                        a as usize, fr.time, face, talk);
                    if self.progress.state == State::Play && fr.near_npc == Some(a as usize) {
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
                    let e = self.entities.world.ai.entity_at(a as usize);
                    let w = &self.entities.world;
                    let pos = w.pos_of(e);
                    let state = w.ai.get(e).unwrap().state;
                    let vel = w.vel.get(e).unwrap().0;
                    let brute = w.brute.get(e).unwrap().0;
                    let flash = w.feedback.get(e).unwrap().flash;
                    let slowed = w.feedback.get(e).unwrap().slow_t > 0.0;
                    let cue_mark_t = w.feedback.get(e).unwrap().cue_mark_t;
                    let (hp, max_hp) = { let h = w.health.get(e).unwrap(); (h.hp, h.max_hp) };
                    shadow(sx(pos.x), sy(pos.y) + 2.0 * fr.s, 15.0, fr.s, 0.30);
                    // self.player.squash per self.progress.state AI: telegraph terbaca sebelum menyerang
                    let sq = match state {
                        SlimeState::Alert => 0.30,
                        SlimeState::Windup => 0.38,
                        SlimeState::Lunge => -0.22,
                        SlimeState::Recover => 0.22,
                        _ if vel.length() < 25.0 => 0.16,
                        _ => -0.10,
                    };
                    let windup_tint = state == SlimeState::Windup
                        && (fr.time * 10.0) as i32 % 2 == 0;
                    let sc = if brute { 1.45 } else { 1.0 };
                    let c = if flash > 0.0 { WHITE }
                        else if slowed { Color::new(0.55, 0.80, 0.95, 1.0) }
                        else if windup_tint { Color::new(0.95, 0.55, 0.30, 1.0) }
                        else if brute { Color::new(0.72, 0.38, 0.78, 1.0) }
                        else { Color::new(0.42, 0.85, 0.35, 1.0) };
                    let cd = if flash > 0.0 { WHITE }
                        else if slowed { Color::new(0.38, 0.62, 0.85, 1.0) }
                        else if windup_tint { Color::new(0.85, 0.42, 0.22, 1.0) }
                        else if brute { Color::new(0.52, 0.26, 0.60, 1.0) }
                        else { Color::new(0.28, 0.68, 0.26, 1.0) };
                    draw_ellipse(sx(pos.x), sy(pos.y) - 10.0 * sc * (1.0 - sq) * fr.s,
                        16.0 * sc * (1.0 + sq * 0.6) * fr.s, 12.0 * sc * (1.0 - sq) * fr.s, 0.0, c);
                    draw_ellipse(sx(pos.x), sy(pos.y) - 4.0 * fr.s, 13.0 * sc * fr.s, 5.0 * fr.s, 0.0, cd);
                    if brute { // tanduk + alis marah: varian terbaca sekilas
                        for sgn in [-1.0f32, 1.0] {
                            draw_triangle(
                                vec2(sx(pos.x + sgn * 10.0), sy(pos.y) - 20.0 * fr.s),
                                vec2(sx(pos.x + sgn * 16.0), sy(pos.y) - 18.0 * fr.s),
                                vec2(sx(pos.x + sgn * 15.0), sy(pos.y) - 32.0 * fr.s),
                                Color::new(0.92, 0.86, 0.72, 1.0));
                            draw_line(sx(pos.x + sgn * 2.0), sy(pos.y) - 21.0 * fr.s,
                                sx(pos.x + sgn * 9.0), sy(pos.y) - 17.0 * fr.s, 3.0 * fr.s, BLACK);
                        }
                    }
                    draw_ellipse(sx(pos.x - 6.0), sy(pos.y) - 17.0 * (1.0 - sq) * fr.s,
                        5.0 * fr.s, 3.0 * fr.s, -0.5, Color::new(1.0, 1.0, 1.0, 0.55));
                    let look = (self.player.hero_pos[self.player.leader].x - pos.x).signum() * 2.0;
                    draw_circle(sx(pos.x - 5.0 + look), sy(pos.y) - 12.0 * (1.0 - sq) * fr.s, 2.6 * fr.s, BLACK);
                    draw_circle(sx(pos.x + 5.0 + look), sy(pos.y) - 12.0 * (1.0 - sq) * fr.s, 2.6 * fr.s, BLACK);
                    draw_circle(sx(pos.x - 9.0), sy(pos.y) - 8.0 * fr.s, 2.6 * fr.s,
                        Color::new(0.95, 0.6, 0.6, 0.7));
                    draw_circle(sx(pos.x + 9.0), sy(pos.y) - 8.0 * fr.s, 2.6 * fr.s,
                        Color::new(0.95, 0.6, 0.6, 0.7));
                    draw_rectangle(sx(pos.x - 14.0 * sc), sy(pos.y) - (30.0 + 8.0 * sc) * fr.s,
                        28.0 * sc * fr.s, 4.5 * fr.s, Color::new(0.0, 0.0, 0.0, 0.5));
                    draw_rectangle(sx(pos.x - 14.0 * sc), sy(pos.y) - (30.0 + 8.0 * sc) * fr.s,
                        28.0 * sc * fr.s * (hp as f32 / max_hp as f32).clamp(0.0, 1.0), 4.5 * fr.s, RED);
                    if slowed { // penanda slow: keping es di atas kepala
                        draw_text("*", sx(pos.x) - 4.0 * fr.s,
                            sy(pos.y) - (38.0 * sc + 4.0) * fr.s, 24.0 * fr.s,
                            Color::new(0.75, 0.92, 1.0, 1.0));
                    }
                    if state == SlimeState::Alert { // tanda sadar "!"
                        let bob = (fr.time * 8.0).sin() * 2.0;
                        draw_text("!", sx(pos.x) - 3.0 * fr.s,
                            sy(pos.y) - (40.0 + bob) * fr.s, 26.0 * fr.s,
                            Color::new(1.0, 0.85, 0.25, 1.0));
                    }
                    if cue_mark_t > 0.0 {
                        // penanda visual parry sinkron denting: cincin
                        // putih-emas MENYEMPIT ke badan musuh selama lead
                        // 0,32 dtk + "!" besar = tekan Parry SEKARANG.
                        // Beda bahasa dari kedip oranye (ancang-ancang)
                        // dan cincin emas mengembang (parry berhasil).
                        let f = 1.0 - (cue_mark_t / PARRY_CUE_LEAD).clamp(0.0, 1.0);
                        let rad = (64.0 - 30.0 * f) * sc;
                        let a = 0.95 - 0.35 * f;
                        draw_circle_lines(sx(pos.x), sy(pos.y) - 12.0 * fr.s,
                            rad * fr.s, 5.0 * fr.s, Color::new(1.0, 0.85, 0.35, a));
                        draw_circle_lines(sx(pos.x), sy(pos.y) - 12.0 * fr.s,
                            (rad - 8.0) * fr.s, 2.5 * fr.s, Color::new(1.0, 1.0, 1.0, a));
                        let pop = 1.35 - 0.35 * f;
                        draw_text("!", sx(pos.x) - 5.0 * fr.s,
                            sy(pos.y) - (46.0 * sc + 6.0) * fr.s, 36.0 * fr.s * pop,
                            Color::new(1.0, 0.95, 0.80, a));
                    }
                }
                5 => { // pendamping: senjata khasnya + pose serang + seruan
                    let f = 1 - self.player.leader;
                    // senjata jarak jauh khas pendamping: Muse busur, Hana tongkat
                    let sig = if f == 0 { 2 } else { 3 };
                    let atk = if self.companion.comp_atk > 0.0 { 1.0 - self.companion.comp_atk / 0.16 } else { -1.0 };
                    draw_hero(&self.settings.sprites, f, sx(self.player.hero_pos[f].x), sy(self.player.hero_pos[f].y), fr.s, self.player.hero_dir[f],
                        self.player.hero_walk[f], self.player.anim_speed[f], atk, sig, fr.time,
                        self.player.lean[f], self.player.squash[f], false, false, 0,
                        self.player.face_x[f], -1.0,
                        if self.companion.dash_t > 0.0 {
                            (1.0 - self.companion.dash_t / DASH_TIME).clamp(0.0, 1.0)
                        } else { -1.0 },
                        self.player.sway[f],
                        self.player.hurt[f] * hurt_curve(self.player.hurt_t[f]), 0.0);
                    if self.companion.callout_t > 0.0 && self.progress.state == State::Play {
                        let tw = measure_text(&self.companion.callout, None, (19.0 * fr.s) as u16, 1.0).width;
                        let bx = sx(self.player.hero_pos[f].x) - tw / 2.0 - 10.0 * fr.s;
                        let by = sy(self.player.hero_pos[f].y) - 96.0 * fr.s;
                        draw_rectangle(bx, by, tw + 20.0 * fr.s, 30.0 * fr.s,
                            Color::new(1.0, 0.98, 0.92, 0.94));
                        draw_rectangle_lines(bx, by, tw + 20.0 * fr.s, 30.0 * fr.s, 2.0 * fr.s,
                            Color::new(0.35, 0.28, 0.18, 0.9));
                        draw_triangle(vec2(sx(self.player.hero_pos[f].x) - 6.0 * fr.s, by + 30.0 * fr.s),
                            vec2(sx(self.player.hero_pos[f].x) + 6.0 * fr.s, by + 30.0 * fr.s),
                            vec2(sx(self.player.hero_pos[f].x), by + 40.0 * fr.s),
                            Color::new(1.0, 0.98, 0.92, 0.94));
                        draw_text(&self.companion.callout, bx + 10.0 * fr.s, by + 21.0 * fr.s, 19.0 * fr.s,
                            Color::new(0.16, 0.14, 0.20, 1.0));
                    }
                }
                _ => { // pemimpin: senjata terpilih, kedip saat kebal (hanya di Play)
                    if self.progress.state != State::Play || self.progress.invuln <= 0.0 || self.guard.counter_t > 0.0
                        || (fr.time * 4.0) as i32 % 2 == 0 {
                        let atk = if self.combat.slash > 0.0 {
                            (1.0 - self.combat.slash / self.combat.slash_dur).clamp(0.0, 1.0)
                        } else { -1.0 };
                        let skill_p = if self.guard.skill_t > 0.0 {
                            (1.0 - self.guard.skill_t / 0.20).clamp(0.0, 1.0)
                        } else { -1.0 };
                        draw_hero(&self.settings.sprites, self.player.leader, sx(self.player.hero_pos[self.player.leader].x), sy(self.player.hero_pos[self.player.leader].y), fr.s,
                            self.player.hero_dir[self.player.leader], self.player.hero_walk[self.player.leader],
                            self.player.anim_speed[self.player.leader], atk, self.progress.weapon, fr.time,
                            self.player.lean[self.player.leader], self.player.squash[self.player.leader],
                            self.progress.state == State::Play && (self.guard.parry_t > 0.0 || self.guard.blocking),
                            self.progress.state == State::Play && self.guard.blocking, self.guard.swing_step,
                            self.player.face_x[self.player.leader], skill_p,
                            if self.guard.dash_t > 0.0 {
                                (1.0 - self.guard.dash_t / DASH_TIME).clamp(0.0, 1.0)
                            } else { -1.0 },
                            self.player.sway[self.player.leader],
                            self.player.hurt[self.player.leader]
                                * hurt_curve(self.player.hurt_t[self.player.leader]),
                            if self.progress.state == State::Play {
                                (self.guard.guard_break_t / GUARD_BREAK_T).clamp(0.0, 1.0)
                            } else { 0.0 });
                    }
                }
            }
        }
        // efek self.combat.slash ke arah hadap (inti putih + pijar cyan) dengan jejak
        // bilah ghost di belakang ayunan; arah/besar arc mengikuti langkah
        // combo pedang (horizontal -> backhand terbalik -> overhead besar)
        if self.combat.slash > 0.0 && self.progress.weapon <= 1 {
            let c = self.player.hero_pos[self.player.leader] - vec2(0.0, 16.0);
            let dir = self.player.hero_dir[self.player.leader];
            let a = (self.combat.slash / self.combat.slash_dur).min(1.0);
            let base_ang = dir.y.atan2(dir.x);
            if self.progress.weapon == 1 {
                // tusukan tombak: garis sempit memanjang ke depan,
                // bukan busur ayunan -- panjang = SPEAR_REACH hitbox-nya
                let p = 1.0 - a;
                let (amt, env) = swing_curve(p);
                let ext = SPEAR_REACH * (0.35 + 0.65 * ((amt + 0.22) / 1.34).clamp(0.0, 1.0));
                let glow = if self.guard.counter_swing {
                        Color::new(1.0, 0.82, 0.30, env * 0.55)
                    } else { Color::new(0.55, 0.9, 1.0, env * 0.45) };
                for (thick, col, len) in [(11.0, glow, ext), (5.0, Color::new(1.0, 1.0, 1.0, env), ext)] {
                    draw_line(sx(c.x + dir.x * 24.0), sy(c.y + dir.y * 24.0),
                        sx(c.x + dir.x * len), sy(c.y + dir.y * len), thick * fr.s, col);
                }
            } else {
            let (rad, sweep, sign) = match self.guard.swing_step {
                    1 => (66.0, 2.6, -1.0),
                    2 => (78.0, 3.2, 1.0),
                    _ => (62.0, 2.6, 1.0),
                };
            // counter hasil parry: arc emas (gradient counter ala Exp. 33).
            // Posisi arc mengikuti swing_curve pose: ancang belum ada arc,
            // smear menyeberang saat tebasan, memudar saat settle.
            for ghost in (0..3).rev() {
                let gp = (1.0 - a - ghost as f32 * 0.14).max(0.0);
                let (gamt, genv) = swing_curve(gp);
                let ga = 1.0 - ((gamt + 0.22) / 1.34).clamp(0.0, 1.0);
                let fade = genv * (1.0 - ghost as f32 * 0.32);
                let glow = if self.guard.counter_swing {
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
        }
        for (_, shot, p, v) in join3(&self.entities.world.shot,
                &self.entities.world.pos, &self.entities.world.vel) {
            if shot.magic {
                draw_circle(sx(p.0.x), sy(p.0.y), 13.0 * fr.s, Color::new(0.7, 0.4, 1.0, 0.35));
                draw_circle(sx(p.0.x), sy(p.0.y), 7.0 * fr.s, PURPLE);
                draw_circle(sx(p.0.x), sy(p.0.y), 3.5 * fr.s, WHITE);
            } else {
                let d = v.0.normalize_or_zero();
                draw_line(sx(p.0.x - d.x * 18.0), sy(p.0.y - d.y * 18.0),
                    sx(p.0.x), sy(p.0.y), 3.0 * fr.s, Color::new(0.5, 0.34, 0.16, 1.0));
                draw_circle(sx(p.0.x), sy(p.0.y), 3.5 * fr.s, Color::new(0.88, 0.9, 0.95, 1.0));
            }
        }
        for (_, l, t, p) in join3(&self.entities.world.life,
                &self.entities.world.tint, &self.entities.world.pos) {
            draw_rectangle(sx(p.0.x), sy(p.0.y), 5.0 * fr.s, 5.0 * fr.s,
                Color::new(t.0.r, t.0.g, t.0.b, (l.0 * 2.0).clamp(0.0, 1.0)));
        }
        // cincin efek mengembang (parry emas / skill pedang / ledakan sihir)
        for (_, age, p, t) in join3(&self.entities.world.age,
                &self.entities.world.pos, &self.entities.world.tint) {
            let f = age.0 / 0.38;
            let rad = 18.0 + f * 105.0;
            draw_circle_lines(sx(p.0.x), sy(p.0.y), rad * fr.s, 6.0 * fr.s * (1.0 - f) + 1.0,
                Color::new(t.0.r, t.0.g, t.0.b, (1.0 - f) * 0.9));
            draw_circle_lines(sx(p.0.x), sy(p.0.y), rad * 0.72 * fr.s, 3.0 * fr.s,
                Color::new(1.0, 1.0, 1.0, (1.0 - f) * 0.8));
        }
        if self.progress.state == State::Play && (self.guard.parry_t > 0.0 || self.guard.blocking) {
            // busur tangkis (jendela parry, cyan) / busur guard (block,
            // baja-emas selebar kerucut depan +-100 derajat supaya arah
            // yang tertahan terbaca; belakang busur = lolos)
            let c = self.player.hero_pos[self.player.leader] - vec2(0.0, 16.0);
            let base_ang = self.player.hero_dir[self.player.leader].y.atan2(self.player.hero_dir[self.player.leader].x);
            let (half, rad, col) = if self.guard.blocking {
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
        if self.progress.state == State::Play && self.guard.guard_break_t > 0.0 {
            // bintang pusing di atas kepala selama stagger guard break
            for i in 0..3 {
                let a = fr.time * 7.0 + i as f32 * std::f32::consts::TAU / 3.0;
                draw_circle(sx(self.player.hero_pos[self.player.leader].x) + a.cos() * 20.0 * fr.s,
                    sy(self.player.hero_pos[self.player.leader].y) - 66.0 * fr.s + a.sin() * 6.0 * fr.s,
                    4.5 * fr.s, Color::new(1.0, 0.85, 0.30, 1.0));
            }
        }
        if self.progress.state == State::Play && self.guard.counter_t > 0.0 {
            // penanda counter siap: teks emas berdenyut di atas kepala
            let pulse = 1.0 + (fr.time * 10.0).sin() * 0.12;
            let fs = 24.0 * fr.s * pulse;
            let tw = measure_text("COUNTER!", None, fs as u16, 1.0).width;
            draw_text("COUNTER!", sx(self.player.hero_pos[self.player.leader].x) - tw / 2.0,
                sy(self.player.hero_pos[self.player.leader].y) - 72.0 * fr.s, fs,
                Color::new(1.0, 0.82, 0.30, 1.0));
        }
        if self.guard.parry_fx_t > 0.0 {
            // kilat parry sesaat (sekali per keberhasilan, self.combat.cooldown membatasi)
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
                Color::new(1.0, 0.95, 0.80, 0.20 * (self.guard.parry_fx_t / 0.30)));
        }
        if self.progress.fish_state != FishState::Idle && self.progress.state == State::Play {
            let hand = self.player.hero_pos[self.player.leader] - vec2(0.0, 20.0);
            let dip = if self.progress.fish_state == FishState::Bite { 5.0 } else { (fr.time * 3.0).sin() * 1.5 };
            draw_line(sx(hand.x), sy(hand.y), sx(self.progress.bobber.x), sy(self.progress.bobber.y) + dip * fr.s,
                1.6 * fr.s, Color::new(1.0, 1.0, 1.0, 0.85));
            let ripple = 8.0 + (fr.time * 2.4).fract() * 16.0;
            draw_ellipse_lines(sx(self.progress.bobber.x), sy(self.progress.bobber.y) + 2.0 * fr.s, ripple * fr.s,
                ripple * 0.35 * fr.s, 0.0, 2.0 * fr.s, Color::new(0.75, 0.9, 1.0, 0.7));
            draw_circle(sx(self.progress.bobber.x), sy(self.progress.bobber.y) + dip * fr.s, 5.0 * fr.s, RED);
            draw_circle(sx(self.progress.bobber.x), sy(self.progress.bobber.y) + (dip - 3.0) * fr.s, 3.4 * fr.s, WHITE);
            if self.progress.fish_state == FishState::Bite {
                let bob = (fr.time * 10.0).sin() * 3.0;
                draw_text("!", sx(self.progress.bobber.x) - 4.0 * fr.s, sy(self.progress.bobber.y) - (22.0 + bob) * fr.s,
                    34.0 * fr.s, Color::new(1.0, 0.85, 0.25, 1.0));
            }
        }
        // bayangan awan melayang + overlay hangat + vignette (rasa HD-2D)
        for i in 0..3 {
            let span = fr.view_w + 500.0;
            let cxw = ((i as f32 * 340.0 - self.player.cam.x * 0.6 + fr.time * 14.0).rem_euclid(span)) - 250.0;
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
        draw_text(HEROES[self.player.leader], 26.0 * fr.s, fr.oy + 36.0 * fr.s, 23.0 * fr.s, WHITE);
        draw_text(&format!("HP {}/10", self.progress.hp), 215.0 * fr.s, fr.oy + 36.0 * fr.s, 22.0 * fr.s,
            Color::new(1.0, 0.92, 0.55, 1.0));
        draw_rectangle(26.0 * fr.s, fr.oy + 44.0 * fr.s, 180.0 * fr.s, 11.0 * fr.s, Color::new(0.1, 0.1, 0.2, 0.9));
        let hp_c = if self.progress.hp > 5 { Color::new(0.35, 0.9, 0.4, 1.0) }
            else if self.progress.hp > 2 { Color::new(0.95, 0.8, 0.3, 1.0) } else { RED };
        draw_rectangle(26.0 * fr.s, fr.oy + 44.0 * fr.s, 180.0 * fr.s * self.progress.hp as f32 / 10.0, 11.0 * fr.s, hp_c);
        // bar self.guard.stamina di bawah HP (panel sama, layout terverifikasi utuh):
        // cyan penuh, kuning menipis, merah berkedip saat guard break
        draw_rectangle(26.0 * fr.s, fr.oy + 58.0 * fr.s, 180.0 * fr.s, 8.0 * fr.s, Color::new(0.1, 0.1, 0.2, 0.9));
        let st_c = if self.guard.guard_break_t > 0.0 {
                if (fr.time * 8.0) as i32 % 2 == 0 { RED } else { Color::new(0.6, 0.15, 0.15, 1.0) }
            } else if self.guard.stamina < 30.0 { Color::new(0.95, 0.75, 0.30, 1.0) }
            else { Color::new(0.40, 0.85, 0.95, 1.0) };
        draw_rectangle(26.0 * fr.s, fr.oy + 58.0 * fr.s,
            180.0 * fr.s * (self.guard.stamina / STAMINA_MAX).clamp(0.0, 1.0), 8.0 * fr.s, st_c);
        draw_text("ST", 212.0 * fr.s, fr.oy + 66.0 * fr.s, 15.0 * fr.s,
            Color::new(0.75, 0.92, 1.0, 1.0));
        draw_text(&format!("{}  Bahan {}  Ikan {}", WEAPONS[self.progress.weapon].0, self.progress.bahan, self.progress.ikan),
            26.0 * fr.s, fr.oy + 84.0 * fr.s, 19.0 * fr.s, WHITE);
        let target = (self.progress.chapter as i32 + 1) * 3;
        let quest = if self.progress.chapter + 1 < CHAPTERS.len() {
            format!("Bab {} • {} • Pelajaran {}/{}", self.progress.chapter + 1, biome_name, self.progress.kills, target)
        } else {
            format!("Bab {} • {} • Pelajaran: {}", self.progress.chapter + 1, biome_name, self.progress.kills)
        };
        let qw = measure_text(&quest, None, (21.0 * fr.s) as u16, 1.0).width;
        ff_panel(fr.view_w * fr.s - qw - 46.0 * fr.s, fr.oy + 10.0 * fr.s, qw + 36.0 * fr.s, 40.0 * fr.s, fr.s);
        draw_text(&quest, fr.view_w * fr.s - qw - 28.0 * fr.s, fr.oy + 37.0 * fr.s, 21.0 * fr.s, WHITE);
        if self.combat.banner_timer > 0.0 && self.progress.state == State::Play {
            let a = (self.combat.banner_timer / 0.6).clamp(0.0, 1.0);
            let bw = measure_text(&self.combat.banner, None, (23.0 * fr.s) as u16, 1.0).width;
            draw_rectangle((fr.view_w * fr.s - bw) / 2.0 - 16.0 * fr.s, fr.oy + 116.0 * fr.s,
                bw + 32.0 * fr.s, 42.0 * fr.s, Color::new(0.05, 0.08, 0.3, 0.78 * a));
            draw_rectangle_lines((fr.view_w * fr.s - bw) / 2.0 - 16.0 * fr.s, fr.oy + 116.0 * fr.s,
                bw + 32.0 * fr.s, 42.0 * fr.s, 2.5 * fr.s, Color::new(1.0, 0.92, 0.55, a));
            draw_text(&self.combat.banner, (fr.view_w * fr.s - bw) / 2.0, fr.oy + 144.0 * fr.s, 23.0 * fr.s,
                Color::new(1.0, 0.96, 0.75, a));
        }
        if self.progress.state == State::Play {
            for i in 0..2 { // pill pengaturan kontrol (layout kidal + ukuran)
                draw_rectangle(fr.pills[i].0, fr.pill_y, fr.pills[i].1, fr.pill_h,
                    Color::new(0.05, 0.10, 0.38, 0.55));
                draw_rectangle_lines(fr.pills[i].0, fr.pill_y, fr.pills[i].1, fr.pill_h, 2.0 * fr.s,
                    Color::new(1.0, 1.0, 1.0, 0.6));
                draw_text(&self.settings.pill_cache.as_ref().unwrap().3[i], fr.pills[i].0 + 15.0 * fr.s, fr.pill_y + fr.pill_h * 0.68,
                    19.0 * fr.s, WHITE);
            }
            let base = if self.player.joy_id.is_some() { self.player.joy_origin } else { fr.joy_home };
            let base_a = if self.player.joy_id.is_some() { 0.30 } else { 0.16 };
            draw_circle(base.x, base.y, fr.joy_r, Color::new(0.05, 0.08, 0.25, base_a));
            draw_circle_lines(base.x, base.y, fr.joy_r, 3.0 * fr.s, Color::new(1.0, 1.0, 1.0, base_a + 0.25));
            draw_circle_lines(base.x, base.y, fr.joy_r * 0.55, 2.0 * fr.s, Color::new(1.0, 1.0, 1.0, base_a * 0.7));
            let knob = if self.player.joy_id.is_some() {
                base + (self.player.joy_pos - self.player.joy_origin).clamp_length_max(fr.joy_r)
            } else { base };
            draw_circle(knob.x, knob.y, 34.0 * fr.s * self.settings.btn_scale, Color::new(0.15, 0.25, 0.65, 0.55));
            draw_circle_lines(knob.x, knob.y, 34.0 * fr.s * self.settings.btn_scale, 3.0 * fr.s,
                Color::new(1.0, 1.0, 1.0, 0.75));
            draw_circle(knob.x - 10.0 * fr.s, knob.y - 12.0 * fr.s, 9.0 * fr.s, Color::new(1.0, 1.0, 1.0, 0.35));
            for i in 0..8 {
                let (bx, by) = fr.btns[i];
                let r = fr.btn_r[i] * fr.s * if fr.held[i] { 0.92 } else { 1.0 };
                let a = if fr.held[i] { 0.62 } else { 0.38 };
                draw_circle(bx, by, r, Color::new(0.05, 0.10, 0.38, a));
                draw_circle_lines(bx, by, r, 3.0 * fr.s, Color::new(1.0, 1.0, 1.0, a + 0.35));
                if i == 4 && self.companion.cmd_cd > 0.0 {
                    // overlay self.combat.cooldown perintah: cakram gelap menyusut
                    draw_circle(bx, by, r * (self.companion.cmd_cd / 7.0).clamp(0.0, 1.0),
                        Color::new(0.02, 0.03, 0.10, 0.55));
                }
                if i == 6 && self.guard.skill_cd[self.progress.weapon] > 0.0 {
                    draw_circle(bx, by, r * (self.guard.skill_cd[self.progress.weapon]
                        / skill_cooldown(self.progress.weapon)).clamp(0.0, 1.0),
                        Color::new(0.02, 0.03, 0.10, 0.55));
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
                let fs = fr.btn_r[i] * fr.s * 0.36;
                let lw = measure_text(fr.labels[i], None, fs as u16, 1.0).width;
                draw_text(fr.labels[i], bx - lw / 2.0, by + fs * 0.36, fs, WHITE);
            }
        } else {
            let box_y = fr.oy + VIEW_H * fr.s - 156.0 * fr.s;
            ff_panel(28.0 * fr.s, box_y, fr.view_w * fr.s - 56.0 * fr.s, 136.0 * fr.s, fr.s);
            let (panel_title, panel_text) = if self.progress.state == State::Talk {
                (NPC_NAMES[self.progress.talk_npc].to_string(),
                 npc_lines(self.progress.talk_npc, self.progress.chapter)[self.progress.talk_line.min(2)])
            } else {
                (format!("Bab {} — Muse N One", self.progress.chapter + 1),
                 CHAPTERS[self.progress.chapter][self.progress.line.min(CHAPTERS[self.progress.chapter].len() - 1)])
            };
            draw_text(&panel_title,
                52.0 * fr.s, box_y + 36.0 * fr.s, 22.0 * fr.s, Color::new(1.0, 0.92, 0.55, 1.0));
            // wrap hanya saat baris/lebar berubah (dulu: alokasi per kata
            // per frame selama dialog tampil)
            let wrap_key = (self.progress.state == State::Talk, self.progress.chapter, self.progress.line, self.progress.talk_npc,
                self.progress.talk_line, (fr.view_w * fr.s) as i32, (fr.s * 1000.0) as i32);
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
            let lines = &self.settings.wrap_cache.as_ref().unwrap().1;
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
