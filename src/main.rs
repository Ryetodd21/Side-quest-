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
mod pcg;
mod save;
mod sprites;
mod world;
pub(crate) use audio::*;
pub(crate) use combat::*;
pub(crate) use content::*;
pub(crate) use draw::*;
pub(crate) use ecs::*;
pub(crate) use pcg::*;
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
    visible: Vec<Building>, // buffer bangunan terlihat, dipakai ulang
    seed: u64, // seed dunia PCG aktif (tersimpan di save)
    visited: u32, // bitmask node terunjungi (fast travel, tersimpan)
    interior: Option<Interior>, // ruangan bangunan aktif
    shops: Vec<Building>, // warung per klaster besar (cache per seed)
    stocks: Vec<ShopStock>, // stok per warung, sejajar shops (tersimpan)
    restock_t: f32, // hitung mundur restock warung (tersimpan)
    escort: Option<Escort>, // penghuni yang sedang diantar (quest)
    resident: Option<Resident>, // penghuni interior aktif (cache:
    // resident_for memindai geografi 37x37 tile, jangan per frame)
    door_grace: f32, // jeda auto-masuk sesudah keluar pintu
}

// penghuni escort: mengikuti pemain di dunia luar, tidak bisa mati
// (mundur/menunggu saat dikeroyok), timeout = pulang, quest tetap
#[derive(Clone, Copy)]
struct Escort {
    pos: Vec2, vel: Vec2, dir: Vec2, walk: f32,
    sprite: usize, name: usize, timer: f32,
}

// pilihan dialog quest di baris terakhir (dialogue-systems: biaya/
// hadiah di transisi pilihan, bukan node yang dikunjungi ulang)
#[derive(Clone, Copy, PartialEq)]
enum TalkAction {
    None,
    Offer(SideQuest),
    Complete,
    Abandon,
    RestartEscort,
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
    story_pending: bool, // cerita bab belum selesai (tersimpan)
    weapon: usize,
    hp: i32,
    invuln: f32,
    kills: i32,
    bahan: i32,
    ikan: i32,
    koin: i32, // mata uang toko desa (tersimpan di save)
    fish_state: FishState,
    fish_t: f32,
    bobber: Vec2,
    talk_npc: usize,
    talk_line: usize,
    talk_text: Vec<String>, // dialog penghuni interior; kosong = NPC hub
    talk_name: String,
    quest: Option<SideQuest>, // satu quest sampingan aktif (tersimpan)
    quest_cds: Vec<((i32, i32), f32)>, // cooldown per rumah (tersimpan)
    talk_action: TalkAction, // pilihan quest di akhir dialog penghuni
    autosave_t: f32,
    has_save: bool,
    title_seed: u64, // seed pending di layar judul
    title_confirm: bool, // konfirmasi ganti progres (dunia baru)
    keypad: Option<String>, // buffer keypad seed; Some = modal terbuka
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

// cache teks HUD: string + lebar ukur hanya dibangun ulang saat
// nilai yang ditampilkan berubah (game-ui-ux: HUD digerakkan
// perubahan state, bukan polling format+measure tiap frame)
struct HudCache {
    key: (i32, usize, i32, i32, i32, usize, i32, &'static str, u64,
          Option<(u8, i32, i32, i32, bool)>, i32),
    hp: String, inv: String, quest: String, qw: f32,
    seed: String, sw: f32, obj: Option<(String, f32, bool)>,
    banner: String, bw: f32,
}

// pengaturan kontrol + audio + cache teks statis
struct Settings {
    mirror: bool,
    btn_scale: f32,
    sounds: Vec<Option<Sound>>,
    sprites: SpriteAtlas, // atlas pixel-data karakter/NPC (startup)
    pill_cache: Option<(bool, i32, i32, [String; 3], [f32; 3])>,
    wrap_cache: Option<((bool, usize, usize, usize, usize, i32, i32), Vec<String>)>,
    hud_cache: Option<HudCache>,
    panic_note: Option<String>, // log crash terakhir, tampil di judul sampai dihapus user
    map_open: bool, // overlay minimap (pause lembut saat Play)
    map_just_opened: bool, // ketuk pembuka tidak ikut memilih node
    map_confirm: Option<usize>, // tujuan fast travel menunggu konfirmasi
    map_confirm_tile: Option<(i32, i32)>, // titik bebas menunggu konfirmasi
    map_msg: String, // pesan penolakan di overlay peta
    shop_open: bool, // overlay toko warung desa (pause lembut)
    shop_confirm: Option<ShopAction>, // transaksi menunggu konfirmasi
    shop_msg: String, // pesan toko (penolakan/hasil transaksi)
    minimap_tex: Option<(u64, Texture2D)>, // cache lapisan statis per seed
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
    pills: [(f32, f32); 3],
    pill_y: f32,
    pill_h: f32,
    held: [bool; 8],
    pressed: [bool; 8],
    joy: Vec2,
    advance: bool,
    tap_pos: Option<Vec2>, // ketukan/klik terbawah frame ini (strip crash)
    taps: Vec<Vec2>, // semua ketukan frame ini (UI judul/peta)
    near_door: Option<Building>, // bangunan yang pintunya dekat pemimpin
    parry_edge: bool,
    near_npc: Option<usize>,
    near_resident: Option<Resident>, // penghuni interior dalam jangkauan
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

// satu hit ke musuh: damage + flash + aggro + knockback, dipakai
// skill pedang/tombak/petir, melee, dan proyektil. Perbedaan per
// situs hanya parameter: kb = (biasa, brute), slow = orb/petir
// memberi slow, stagger = petir membatalkan ancang-ancang.
fn hit_enemy(w: &mut World, e: Entity, dmg: i32, dir: Vec2,
             kb: (f32, f32), slow: bool, stagger: bool) {
    w.health.with_mut(e, |v| v.hp -= dmg);
    w.feedback.with_mut(e, |fb| {
        fb.flash = 0.15;
        if slow { fb.slow_t = slow_refresh(fb.slow_t); }
    });
    w.ai.with_mut(e, |a| {
        if stagger && a.state == SlimeState::Windup {
            a.state = SlimeState::Chase;
            a.state_t = 0.0;
            a.atk_cd = a.atk_cd.max(1.2);
        } else if matches!(a.state, SlimeState::Wander | SlimeState::Alert) {
            a.state = SlimeState::Chase; // diserang = aggro
            a.state_t = 0.0;
        }
    });
    let brute = w.brute.get_or_default(e).0;
    w.vel.with_mut(e, |v| v.0 += dir * if brute { kb.1 } else { kb.0 });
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
        let (mut chapter, mut line, mut story_pending) = (0usize, 0usize, false);
        let mut weapon = 0usize;
        let (mut hp, invuln) = (10i32, 0.0f32);
        let (mut kills, mut bahan, mut ikan, mut koin) = (0i32, 0i32, 0i32, 0i32);
        let fish_state = FishState::Idle;
        let (fish_t, bobber) = (0.0f32, vec2(0.0, 0.0));
        let (talk_npc, talk_line) = (0usize, 0usize);
        let autosave_t = 15.0f32;
        let items: Vec<(f32, u8, i32, i32)> = Vec::new();
        let visible: Vec<Building> = Vec::new();
        let (spawn_timer, cooldown, slash, atk_buf) = (1.0f32, 0.0f32, 0.0f32, 0.0f32);
        let (banner, banner_timer) = (String::new(), 0.0f32);
        // crash sesi lalu? ambil lognya untuk ditampilkan di layar judul
        let panic_note = panic_log_path().and_then(|p| panic_log_read(&p));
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
        // dunia PCG dibangkitkan dari seed save SEBELUM posisi divalidasi;
        // save lama tanpa seed (0) memakai seed bawaan + respawn hub,
        // progresnya tetap dipertahankan (migrasi aman)
        let saved = save_candidates().iter().find_map(|p| save_read(p));
        let seed = saved.as_ref().map_or(DEFAULT_SEED,
            |d| if d.seed != 0 { d.seed } else { DEFAULT_SEED });
        pcg_init(seed);
        let mut has_save = false;
        let mut visited = 1u32;
        let mut quest: Option<SideQuest> = None;
        let mut quest_cds: Vec<((i32, i32), f32)> = Vec::new();
        let mut saved_stock = String::new();
        let mut restock_t = RESTOCK_SECS;
        if let Some(d) = saved {
            // save hanya pernah ditulis setelah masuk Play, jadi keberadaannya
            // saja berarti ada progres/pengaturan yang layak dilanjutkan --
            // termasuk bab 0 tanpa kill (ikan/bahan/pengaturan tetap tersimpan)
            has_save = true;
            chapter = d.chapter;
            // cerita tertunda dari sesi lalu (aplikasi ditutup di
            // tengah cerita): Lanjut masuk cerita di baris itu lagi
            if d.story >= 0 && (d.story as usize) < CHAPTERS[d.chapter].len() {
                story_pending = true;
                line = d.story as usize;
            }
            kills = d.kills;
            hp = d.hp;
            bahan = d.bahan;
            ikan = d.ikan;
            koin = d.koin;
            weapon = d.weapon;
            leader = d.leader;
            mirror = d.mirror;
            btn_scale = d.btn_scale;
            visited = d.visited;
            quest = d.quest;
            quest_cds = d.quest_cds.iter()
                .map(|&(g, t)| (g, t as f32)).collect();
            saved_stock = d.stock.clone();
            restock_t = d.restock_t as f32;
            let pos_valid = d.seed != 0
                && d.pos.x.abs() < 247.0 * T && d.pos.y.abs() < 247.0 * T
                && !blocked(d.pos);
            if pos_valid {
                hero_pos[leader] = d.pos;
                hero_pos[1 - leader] = d.pos - vec2(42.0, 0.0);
                if blocked(hero_pos[1 - leader]) { hero_pos[1 - leader] = d.pos; }
                cam = hero_pos[leader] - vec2(VIEW_W, VIEW_H) / 2.0;
            }
        }
        // cache teks statis antar-frame: label pill + hasil wrap dialog hanya
        // berubah saat pengaturan/baris/lebar layar berubah, bukan tiap frame
        let pill_cache: Option<(bool, i32, i32, [String; 3], [f32; 3])> = None;
        let wrap_cache: Option<((bool, usize, usize, usize, usize, i32, i32), Vec<String>)> = None;

        let shops = with_world(|w| shop_buildings(w));
        // stok tersimpan diselaraskan ke daftar warung seed ini;
        // entri kurang/rusak = stok awal deterministik warung itu
        let parsed_stock = parse_stock(&saved_stock);
        let stocks: Vec<ShopStock> = shops.iter().enumerate().map(|(i, b)|
            parsed_stock.get(i).copied()
                .unwrap_or_else(|| initial_stock(seed, b.x, b.y))).collect();
        Game { world: TileWorld { edits, items, visible, seed, visited, interior: None, shops, stocks, restock_t, escort: None, resident: None, door_grace: 0.0 }, player: Player { hero_pos, hero_dir, hero_walk, leader, vel, trail, follower_speed, follower_vel, cam, joy_id, joy_origin, joy_pos, lean, squash, squash_v, anim_speed, sway, sway_v, face_x, hurt_t, hurt }, progress: Progress { state, chapter, line, story_pending, weapon, hp, invuln, kills, bahan, ikan, koin, fish_state, fish_t, bobber, talk_npc, talk_line, talk_text: Vec::new(), talk_name: String::new(), quest, quest_cds, talk_action: TalkAction::None, autosave_t, has_save, title_seed: seed, title_confirm: false, keypad: None }, entities: Entities { world: World::new(), spawn_timer }, combat: Combat { cooldown, slash, slash_dur, atk_buf, banner, banner_timer, trauma, hit_stop, atk_gate, cue_cd, contact_cue_cd }, companion: Companion { comp_cd, cmd_cd, comp_atk, volley, volley_t, callout, callout_t, callout_cd, low_hp_warned, dash_t: comp_dash_t, dash_cd: comp_dash_cd, dash_dir: comp_dash_dir, dash_ghost_t: comp_dash_ghost_t }, guard: Guard { parry_t, parry_cd, counter_t, parry_fx_t, counter_swing, block_armed, blocking, block_hit, prev_parry_held, block_held_t, block_recover, stamina, stamina_idle, guard_break_t, combo_step, swing_step, combo_t, skill_cd, skill_buf, skill_t, bow_draw_t, dash_t, dash_cd, dash_buf, dash_dir, dash_ghost_t, dash_ghosts }, settings: Settings { mirror, btn_scale, sounds, sprites, pill_cache, wrap_cache, hud_cache: None, panic_note, map_open: false, map_just_opened: false, map_confirm: None, map_confirm_tile: None, map_msg: String::new(), shop_open: false, shop_confirm: None, shop_msg: String::new(), minimap_tex: None } }
    }

    // batalkan tarikan panah tanpa menembak (dash/skill/switch/dialog/
    // kalah/pill): atk_gate membuat tombol Serang yang masih ditahan
    // tidak memulai tarikan baru sampai dilepas + ditekan lagi.
    fn cancel_bow_draw(&mut self) {
        if self.guard.bow_draw_t > 0.0 {
            self.guard.bow_draw_t = 0.0;
            self.combat.atk_gate = true;
        }
    }

    // selesaikan quest aktif: konsumsi antar + hadiah + cooldown
    // pemberi + banner/suara/save, satu tempat untuk tiga jalur
    // (serahkan ke pemberi, kunjungan, escort sampai). Banner
    // diformat pemanggil karena teksnya beda per jalur; false bila
    // quest belum siap (tidak ada hadiah ganda, quest tetap aktif).
    fn complete_quest(&mut self, banner: String, banner_timer: f32) -> bool {
        let Some(q) = self.progress.quest else { return false };
        let w = Wallet { koin: self.progress.koin,
            bahan: self.progress.bahan, ikan: self.progress.ikan,
            hp: self.progress.hp };
        let Some(w2) = quest_complete(&q, w) else { return false };
        self.progress.koin = w2.koin;
        self.progress.bahan = w2.bahan;
        self.progress.ikan = w2.ikan;
        self.progress.quest = None;
        quest_cd_set(&mut self.progress.quest_cds, q.giver, QUEST_COOLDOWN);
        self.world.escort = None;
        self.combat.banner = banner;
        self.combat.banner_timer = banner_timer;
        play_sfx(&self.settings.sounds, SND_COOK, 0.8);
        self.save_now();
        true
    }

    // simpan progres; false + banner bila semua folder gagal ditulis
    // (storage penuh/read-only) -- kegagalan simpan tidak boleh diam,
    // dan has_save hanya true sesudah tulis benar-benar berhasil.
    fn save_now(&mut self) -> bool {
        let ok = save_try_paths(&save_candidates(), &SaveData { chapter: self.progress.chapter,
                kills: self.progress.kills, hp: self.progress.hp, bahan: self.progress.bahan,
                ikan: self.progress.ikan, koin: self.progress.koin,
                weapon: self.progress.weapon, leader: self.player.leader,
                mirror: self.settings.mirror, btn_scale: self.settings.btn_scale,
                // save saat di dalam rumah: posisi disimpan di pintu
                // luar, muat ulang respawn di depan pintu (tidak terjebak)
                pos: self.world.interior.as_ref().map_or(
                    self.player.hero_pos[self.player.leader],
                    |i| vec2(i.exit_outside.0 as f32 * T + 16.0,
                             (i.exit_outside.1 + 1) as f32 * T - 2.0)),
                seed: self.world.seed, visited: self.world.visited,
                quest: self.progress.quest,
                stock: stock_encode(&self.world.stocks),
                restock_t: self.world.restock_t.ceil() as i32,
                quest_cds: self.progress.quest_cds.iter()
                    .map(|&(g, t)| (g, t.ceil() as i32)).collect(),
                story: if self.progress.story_pending {
                    self.progress.line as i32
                } else { -1 } });
        if ok {
            self.progress.has_save = true;
        } else {
            self.combat.banner =
                "Gagal menyimpan! Periksa ruang penyimpanan HP.".into();
            self.combat.banner_timer = 3.0;
        }
        ok
    }


    // mulai dunia baru dari seed pilihan judul: progres segar,
    // pengaturan kontrol dipertahankan, seed tersimpan di save
    fn start_new_game(&mut self, seed: u64) {
        self.world.seed = seed;
        self.world.visited = 1;
        self.world.edits.clear();
        self.world.interior = None;
        set_interior(None);
        self.settings.minimap_tex = None;
        self.settings.map_open = false;
        self.settings.map_confirm = None;
        self.settings.map_confirm_tile = None;
        self.settings.shop_open = false;
        self.settings.shop_confirm = None;
        pcg_init(seed);
        self.world.shops = with_world(|w| shop_buildings(w));
        self.world.stocks = self.world.shops.iter()
            .map(|b| initial_stock(seed, b.x, b.y)).collect();
        self.world.restock_t = RESTOCK_SECS;
        self.world.escort = None;
        self.world.resident = None;
        self.progress.quest = None;
        self.progress.quest_cds.clear();
        self.progress.talk_action = TalkAction::None;
        self.entities.world.clear_slimes();
        self.entities.world.clear_projs();
        self.player.hero_pos = [vec2(5.0 * T, 2.0 * T), vec2(4.0 * T, 2.0 * T)];
        self.player.leader = 0;
        self.player.vel = vec2(0.0, 0.0);
        self.player.follower_vel = vec2(0.0, 0.0);
        self.player.trail.clear();
        self.player.cam = self.player.hero_pos[0] - vec2(VIEW_W, VIEW_H) / 2.0;
        self.progress.chapter = 0;
        self.progress.line = 0;
        self.progress.weapon = 0;
        self.progress.hp = 10;
        self.progress.kills = 0;
        self.progress.bahan = 0;
        self.progress.ikan = 0;
        self.progress.koin = 0;
        self.progress.talk_text.clear();
        self.progress.keypad = None;
        self.progress.fish_state = FishState::Idle;
        self.progress.has_save = false; // true lagi hanya bila simpan berhasil
        self.progress.title_confirm = false;
        self.progress.story_pending = true;
        self.progress.state = State::Story;
        self.combat.atk_gate = true;
        self.combat.banner = format!("Dunia baru — Seed {}", seed);
        self.combat.banner_timer = 2.6;
        self.save_now();
    }

    // masuk interior bangunan: musuh/proyektil luar dibersihkan
    // (tidak ada spawn di dalam), pendamping ikut masuk
    fn enter_building(&mut self, b: Building) {
        let interior = with_world(|w| make_interior(self.world.seed, b, w));
        let mat = interior.mat_tile();
        self.entities.world.clear_slimes();
        self.entities.world.clear_projs();
        self.companion.volley = 0;
        self.progress.fish_state = FishState::Idle;
        self.cancel_bow_draw();
        // dash/block/parry tidak menyeberang pintu: dash yang masih
        // berjalan tidak boleh lanjut meluncur di dalam ruangan, dan
        // guard yang ditahan tidak tetap naik di interior
        self.guard.dash_t = 0.0;
        self.guard.dash_buf = 0.0;
        self.companion.dash_t = 0.0;
        self.guard.blocking = false;
        self.guard.block_armed = false;
        self.guard.parry_t = 0.0;
        self.guard.skill_buf = 0.0;
        self.combat.atk_buf = 0.0;
        self.player.hero_pos[self.player.leader] =
            vec2(mat.0 as f32 * T + 16.0, (mat.1 + 1) as f32 * T - 4.0);
        self.player.hero_pos[1 - self.player.leader] =
            self.player.hero_pos[self.player.leader] - vec2(36.0, 0.0);
        self.player.hero_dir = [vec2(0.0, -1.0), vec2(0.0, -1.0)];
        self.player.vel = vec2(0.0, 0.0);
        self.player.follower_vel = vec2(0.0, 0.0);
        self.player.trail.clear();
        let resident = with_world(|w|
            resident_for(self.world.seed, &self.world.shops, w, &b));
        self.combat.banner = match (b.kind, resident) {
            (_, Some(r)) if r.shop => format!(
                "Warung {} — dekati pedagangnya, tekan Toko. Keluar dari keset pintu.",
                RESIDENT_NAMES[r.name]),
            (TK_CAMPUS, _) => "Masuk gedung kampus. Ketuk Keluar di keset pintu untuk keluar.".into(),
            (TK_LANDMARK, _) => "Masuk masjid. Ketuk Keluar di keset pintu untuk keluar.".into(),
            (_, Some(r)) => format!(
                "Rumah {} ({}). Dekati untuk Bicara, keluar dari keset pintu.",
                RESIDENT_NAMES[r.name], RESIDENT_ROLES[r.role]),
            _ => "Masuk rumah warga. Ketuk Keluar di keset pintu untuk keluar.".into(),
        };
        self.combat.banner_timer = 2.4;
        self.world.resident = resident;
        set_interior(Some(interior.clone()));
        self.world.interior = Some(interior);
        self.save_now(); // posisi tersimpan di pintu luar
    }

    fn exit_building(&mut self) {
        self.settings.shop_open = false;
        self.settings.shop_confirm = None;
        let Some(interior) = self.world.interior.take() else { return };
        set_interior(None);
        // cache penghuni dibersihkan di akhir fn (escort memakainya)
        self.world.door_grace = 1.0;
        let out = vec2(interior.exit_outside.0 as f32 * T + 16.0,
                       (interior.exit_outside.1 + 1) as f32 * T - 2.0);
        self.player.hero_pos[self.player.leader] = out;
        self.player.hero_pos[1 - self.player.leader] = out - vec2(36.0, 0.0);
        if blocked(self.player.hero_pos[1 - self.player.leader]) {
            self.player.hero_pos[1 - self.player.leader] = out;
        }
        self.player.hero_dir = [vec2(0.0, 1.0), vec2(0.0, 1.0)];
        self.player.vel = vec2(0.0, 0.0);
        self.player.follower_vel = vec2(0.0, 0.0);
        self.player.trail.clear();
        self.player.cam = out - vec2(VIEW_W, VIEW_H) / 2.0;
        self.combat.atk_gate = true;
        // quest escort dari rumah ini: penghuni keluar mengikuti;
        // timeout mulai sekarang, quest tetap aktif bila ia pulang
        if self.world.escort.is_none() {
            if let Some(q) = self.progress.quest {
                if q.kind == QUEST_ESCORT
                    && q.giver == (interior.building.x, interior.building.y) {
                    if let Some(r) = self.world.resident {
                        // titik muncul escort dicek tabrakan seperti
                        // pendamping: 52 unit ke barat bisa di dalam
                        // rumah tetangga di desa padat, dan steering
                        // tidak bisa keluar dari tile solid
                        let epos = out - vec2(52.0, 0.0);
                        self.world.escort = Some(Escort {
                            pos: if blocked(epos) { out } else { epos },
                            vel: vec2(0.0, 0.0),
                            dir: vec2(0.0, 1.0), walk: 0.0,
                            sprite: r.sprite, name: r.name,
                            timer: ESCORT_TIMEOUT });
                        self.combat.banner = format!(
                            "{} mengikutimu. Antar ke titik Q di peta!",
                            RESIDENT_NAMES[r.name]);
                        self.combat.banner_timer = 2.6;
                    }
                }
            }
        }
        self.world.resident = None;
        self.save_now();
    }

    // geometri panel peta: (x, y, ukuran peta persegi) piksel layar
    fn map_rect(&self, fr: &Frame) -> (f32, f32, f32) {
        let size = (VIEW_H * fr.s * 0.74).min(screen_width() * 0.92);
        ((screen_width() - size) / 2.0, fr.oy + 44.0 * fr.s, size)
    }

    fn engaged_near(&self, pos: Vec2, radius: f32) -> bool {
        join2(&self.entities.world.ai, &self.entities.world.pos)
            .any(|(_, a, p)| a.state != SlimeState::Wander
                && (p.0 - pos).length() < radius)
    }
    // teleport bersama fast travel node + titik bebas: pendamping
    // ikut, proyektil/volley dibersihkan, i-frame singkat tiba
    fn teleport_to(&mut self, tile: (i32, i32), banner: String) {
        let pos = vec2(tile.0 as f32 * T + 16.0, (tile.1 + 1) as f32 * T - 2.0);
        self.player.hero_pos[self.player.leader] = pos;
        self.player.hero_pos[1 - self.player.leader] = pos - vec2(42.0, 0.0);
        if blocked(self.player.hero_pos[1 - self.player.leader]) {
            self.player.hero_pos[1 - self.player.leader] = pos;
        }
        self.player.vel = vec2(0.0, 0.0);
        self.player.follower_vel = vec2(0.0, 0.0);
        self.player.trail.clear();
        self.player.cam = pos - vec2(VIEW_W, VIEW_H) / 2.0;
        self.entities.world.clear_projs();
        self.companion.volley = 0;
        self.progress.fish_state = FishState::Idle;
        self.progress.invuln = self.progress.invuln.max(1.0);
        self.cancel_bow_draw();
        self.combat.atk_gate = true;
        self.settings.map_open = false;
        self.settings.map_confirm = None;
        self.settings.map_confirm_tile = None;
        self.settings.map_msg.clear();
        self.combat.banner = banner;
        self.combat.banner_timer = 2.4;
        play_sfx(&self.settings.sounds, SND_BLIP, 0.9);
        self.save_now();
    }
    fn player_tile(&self) -> (i32, i32) {
        let p = self.player.hero_pos[self.player.leader];
        ((p.x / T).floor() as i32, (p.y / T).floor() as i32)
    }
    // ongkos ke tile tujuan: gratis di daerah dijelajahi, berbayar
    // menurut jarak di luar itu (travel_cost murni di pcg.rs)
    fn travel_quote(&self, tile: (i32, i32)) -> i32 {
        let explored_dest = with_world(|w|
            explored(self.world.visited, &w.nodes, tile.0, tile.1));
        travel_cost(self.player_tile(), tile, explored_dest)
    }
    fn fast_travel(&mut self, dest: usize) {
        let engaged = self.engaged_near(
            self.player.hero_pos[self.player.leader], 640.0);
        if self.world.escort.is_some() {
            self.settings.map_msg =
                "Selesaikan antar penghuni dulu, atau batalkan quest-nya.".into();
            self.settings.map_confirm = None;
            return;
        }
        if !can_fast_travel(self.world.visited, dest, engaged,
                self.progress.state != State::Play, self.world.interior.is_some()) {
            self.settings.map_msg =
                "Tidak bisa perjalanan cepat saat bertarung!".into();
            self.settings.map_confirm = None;
            return;
        }
        let tile = with_world(|w| arrival_tile(w, dest));
        let cost = self.travel_quote(tile);
        if self.progress.koin < cost {
            self.settings.map_msg = format!(
                "Koin tidak cukup: perlu {} koin, punyamu {}.",
                cost, self.progress.koin);
            self.settings.map_confirm = None;
            return;
        }
        self.progress.koin -= cost;
        let banner = if dest == 0 {
            "Tiba di Kampus Hikari.".into()
        } else { format!("Tiba di Desa {}.", village_name(dest - 1)) };
        self.teleport_to(tile, banner);
    }
    // titik bebas: validasi ulang saat konfirmasi (musuh bisa
    // mendekat selama peta terbuka? dunia membeku, tapi cek tetap)
    fn free_travel(&mut self, tile: (i32, i32)) {
        if self.world.interior.is_some()
            || self.progress.state != State::Play {
            self.settings.map_msg =
                "Keluar bangunan dulu untuk perjalanan cepat.".into();
            self.settings.map_confirm_tile = None;
            return;
        }
        let dest_pos = vec2(tile.0 as f32 * T + 16.0, tile.1 as f32 * T + 16.0);
        if self.engaged_near(self.player.hero_pos[self.player.leader], 640.0) {
            self.settings.map_msg =
                "Tidak bisa perjalanan cepat saat bertarung!".into();
            self.settings.map_confirm_tile = None;
            return;
        }
        if self.engaged_near(dest_pos, 192.0) {
            self.settings.map_msg =
                "Titik itu sedang dikerumuni slime. Pilih titik lain.".into();
            self.settings.map_confirm_tile = None;
            return;
        }
        if self.world.escort.is_some() {
            self.settings.map_msg =
                "Selesaikan antar penghuni dulu, atau batalkan quest-nya.".into();
            self.settings.map_confirm_tile = None;
            return;
        }
        match with_world(|w| free_travel_dest(w, self.world.visited, tile.0, tile.1)) {
            Ok(snap) => {
                let cost = self.travel_quote(snap);
                if self.progress.koin < cost {
                    self.settings.map_msg = format!(
                        "Koin tidak cukup: perlu {} koin, punyamu {}.",
                        cost, self.progress.koin);
                    self.settings.map_confirm_tile = None;
                    return;
                }
                self.progress.koin -= cost;
                self.teleport_to(snap, "Tiba di titik pilihanmu.".into());
            }
            Err(FreeTravelErr::Blocked) => {
                self.settings.map_msg =
                    "Titik itu tidak bisa didarati (air/bangunan/pohon).".into();
                self.settings.map_confirm_tile = None;
            }
        }
    }

    // overlay minimap: lapisan statis di-cache per seed, marker
    // hub/node/pemain digambar per frame (game-ui-ux: label + warna,
    // bukan warna saja; target ketuk node besar)
    fn draw_map(&mut self, fr: &Frame) {
        if self.settings.minimap_tex.as_ref().map_or(true, |(seed, _)| *seed != self.world.seed) {
            let (mw, mh, bytes) = with_world(|w| minimap_rgba(w));
            let img = Image { bytes, width: mw, height: mh };
            let tex = Texture2D::from_image(&img);
            tex.set_filter(FilterMode::Nearest);
            self.settings.minimap_tex = Some((self.world.seed, tex));
        }
        let (mx, my, size) = self.map_rect(fr);
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
            Color::new(0.02, 0.03, 0.12, 0.66));
        draw_rectangle(mx - 8.0 * fr.s, my - 40.0 * fr.s, size + 16.0 * fr.s,
            size + 132.0 * fr.s, Color::new(0.05, 0.08, 0.30, 0.97));
        draw_rectangle_lines(mx - 8.0 * fr.s, my - 40.0 * fr.s, size + 16.0 * fr.s,
            size + 132.0 * fr.s, 3.0 * fr.s, Color::new(1.0, 0.92, 0.55, 1.0));
        draw_text(&format!("Peta — Seed {} • Koin {}",
                self.world.seed, self.progress.koin),
            mx, my - 14.0 * fr.s, 24.0 * fr.s, WHITE);
        draw_text("X", mx + size - 26.0 * fr.s, my - 14.0 * fr.s, 26.0 * fr.s,
            Color::new(1.0, 0.75, 0.65, 1.0));
        if let Some((_, tex)) = &self.settings.minimap_tex {
            draw_texture_ex(tex, mx, my, WHITE, DrawTextureParams {
                dest_size: Some(vec2(size, size)), ..Default::default() });
        }
        let to_map = |tx: f32, ty: f32| vec2(
            mx + (tx + WORLD_HALF as f32) / WORLD_TILES as f32 * size,
            my + (ty + WORLD_HALF as f32) / WORLD_TILES as f32 * size);
        // hub kampus
        let hub = to_map(SPAWN_TILE.0 as f32, SPAWN_TILE.1 as f32);
        draw_circle(hub.x, hub.y, 8.0 * fr.s, Color::new(1.0, 0.85, 0.25, 1.0));
        draw_circle_lines(hub.x, hub.y, 8.0 * fr.s, 2.5 * fr.s, BLACK);
        draw_text("Kampus", hub.x + 11.0 * fr.s, hub.y + 5.0 * fr.s, 17.0 * fr.s,
            Color::new(1.0, 0.95, 0.75, 1.0));
        let nodes = with_world(|w| w.nodes.clone());
        for (i, &(nx, ny, _)) in nodes.iter().enumerate() {
            let p = to_map(nx as f32, ny as f32);
            let seen = self.world.visited & (1u32 << (i + 1)) != 0;
            if seen {
                draw_circle(p.x, p.y, 7.0 * fr.s, Color::new(0.35, 0.95, 0.45, 1.0));
                draw_circle_lines(p.x, p.y, 7.0 * fr.s, 2.5 * fr.s, BLACK);
                draw_text(village_name(i), p.x + 10.0 * fr.s, p.y + 5.0 * fr.s,
                    16.0 * fr.s, WHITE);
            } else {
                draw_circle(p.x, p.y, 6.0 * fr.s, Color::new(0.55, 0.58, 0.65, 0.9));
                draw_text("?", p.x - 4.0 * fr.s, p.y + 5.0 * fr.s, 16.0 * fr.s, WHITE);
            }
        }
        // warung desa terunjungi: kotak emas + label Toko (landmark
        // layanan; desa belum ditemukan tidak dibocorkan posisinya)
        for b in self.world.shops.clone() {
            let near_visited = nodes.iter().enumerate()
                .any(|(i, &(nx, ny, r))| self.world.visited & (1u32 << (i + 1)) != 0
                    && (b.x - nx).pow(2) + (b.y - ny).pow(2) <= (r + 4).pow(2));
            if !near_visited { continue; }
            let p = to_map(b.x as f32, b.y as f32);
            draw_rectangle(p.x - 6.0 * fr.s, p.y - 6.0 * fr.s,
                12.0 * fr.s, 12.0 * fr.s, Color::new(1.0, 0.72, 0.20, 1.0));
            draw_rectangle_lines(p.x - 6.0 * fr.s, p.y - 6.0 * fr.s,
                12.0 * fr.s, 12.0 * fr.s, 2.0 * fr.s, BLACK);
            draw_text("Toko", p.x + 9.0 * fr.s, p.y + 16.0 * fr.s,
                15.0 * fr.s, Color::new(1.0, 0.85, 0.45, 1.0));
        }
        // penanda quest aktif: Q ungu di tujuan (visit/escort) atau
        // di pemberi (antar/usir slime, emas bila siap diserahkan)
        if let Some(q) = self.progress.quest {
            let qt = if matches!(q.kind, QUEST_VISIT | QUEST_ESCORT) {
                q.target } else { q.giver };
            let p = to_map(qt.0 as f32, qt.1 as f32);
            let ready = quest_ready_at_giver(&q,
                self.progress.bahan, self.progress.ikan);
            draw_circle(p.x, p.y, 10.0 * fr.s,
                if ready { Color::new(1.0, 0.80, 0.25, 1.0) }
                else { Color::new(0.62, 0.38, 0.95, 1.0) });
            draw_circle_lines(p.x, p.y, 10.0 * fr.s, 2.5 * fr.s, BLACK);
            draw_text("Q", p.x - 5.0 * fr.s, p.y + 6.0 * fr.s,
                17.0 * fr.s, WHITE);
        }
        // penanda titik bebas yang menunggu konfirmasi
        if let Some(tile) = self.settings.map_confirm_tile {
            let p = to_map(tile.0 as f32, tile.1 as f32);
            draw_circle_lines(p.x, p.y, 11.0 * fr.s, 3.0 * fr.s,
                Color::new(1.0, 0.45, 0.35, 1.0));
            draw_line(p.x - 7.0 * fr.s, p.y, p.x + 7.0 * fr.s, p.y,
                3.0 * fr.s, Color::new(1.0, 0.45, 0.35, 1.0));
            draw_line(p.x, p.y - 7.0 * fr.s, p.x, p.y + 7.0 * fr.s,
                3.0 * fr.s, Color::new(1.0, 0.45, 0.35, 1.0));
        }
        // pemain: titik putih berdenyut + cincin
        let pp = to_map(self.player.hero_pos[self.player.leader].x / T,
                        self.player.hero_pos[self.player.leader].y / T);
        let pulse = 7.0 + (fr.time * 5.0).sin() * 2.0;
        draw_circle(pp.x, pp.y, 6.0 * fr.s, WHITE);
        draw_circle_lines(pp.x, pp.y, pulse * fr.s, 3.0 * fr.s,
            Color::new(1.0, 0.35, 0.30, 1.0));
        let foot_y = my + size + 30.0 * fr.s;
        if self.settings.map_confirm.is_some()
            || self.settings.map_confirm_tile.is_some() {
            let name = match (self.settings.map_confirm,
                              self.settings.map_confirm_tile) {
                (Some(0), _) => "Kampus Hikari".to_string(),
                (Some(dest), _) => format!("Desa {}", village_name(dest - 1)),
                _ => "titik pilihanmu".to_string(),
            };
            let dest_tile = match (self.settings.map_confirm,
                                   self.settings.map_confirm_tile) {
                (Some(dest), _) => with_world(|w| arrival_tile(w, dest)),
                (_, Some(tile)) => tile,
                _ => self.player_tile(),
            };
            let cost = self.travel_quote(dest_tile);
            let cost_text = if cost == 0 { "Gratis".to_string() }
                else { format!("Biaya {} koin (punyamu {})",
                    cost, self.progress.koin) };
            draw_text(&format!("Perjalanan cepat ke {}?", name), mx, foot_y,
                22.0 * fr.s, Color::new(1.0, 0.96, 0.75, 1.0));
            draw_text(&cost_text, mx, foot_y + 26.0 * fr.s,
                20.0 * fr.s, Color::new(1.0, 0.88, 0.45, 1.0));
            let (yes, no) = self.map_confirm_rects(fr);
            for (r, label) in [(yes, "Ya, berangkat"), (no, "Batal")] {
                draw_rectangle(r.0, r.1, r.2, r.3, Color::new(0.10, 0.30, 0.55, 0.95));
                draw_rectangle_lines(r.0, r.1, r.2, r.3, 2.5 * fr.s,
                    Color::new(1.0, 0.92, 0.55, 1.0));
                let tw = measure_text(label, None, (21.0 * fr.s) as u16, 1.0).width;
                draw_text(label, r.0 + (r.2 - tw) / 2.0, r.1 + r.3 / 2.0 + 7.0 * fr.s,
                    21.0 * fr.s, WHITE);
            }
        } else {
            let msg = if self.settings.map_msg.is_empty() {
                "Ketuk desa/titik mana pun. Daerah dijelajahi gratis, jauh berbayar. X = tutup."
            } else { &self.settings.map_msg };
            draw_text(msg, mx, foot_y, 19.0 * fr.s, Color::new(0.88, 0.93, 1.0, 1.0));
        }
    }
    fn map_confirm_rects(&self, fr: &Frame) -> ((f32, f32, f32, f32), (f32, f32, f32, f32)) {
        let (mx, my, size) = self.map_rect(fr);
        let y = my + size + 68.0 * fr.s;
        let bw = (size - 12.0 * fr.s) / 2.0;
        ((mx, y, bw, 44.0 * fr.s), (mx + bw + 12.0 * fr.s, y, bw, 44.0 * fr.s))
    }

    // geometri panel toko: (x, y, lebar) piksel layar
    fn shop_rect(&self, fr: &Frame) -> (f32, f32, f32) {
        let w = (680.0 * fr.s).min(screen_width() * 0.94);
        ((screen_width() - w) / 2.0, fr.oy + 30.0 * fr.s, w)
    }
    fn shop_row_rect(&self, fr: &Frame, i: usize) -> (f32, f32, f32, f32) {
        let (x, y, w) = self.shop_rect(fr);
        (x + 16.0 * fr.s, y + (118.0 + i as f32 * 58.0) * fr.s,
         w - 32.0 * fr.s, 50.0 * fr.s)
    }
    fn shop_confirm_rects(&self, fr: &Frame)
        -> ((f32, f32, f32, f32), (f32, f32, f32, f32)) {
        let (x, y, w) = self.shop_rect(fr);
        let by = y + (118.0 + 6.0 * 58.0 + 12.0) * fr.s;
        let bw = (w - 44.0 * fr.s) / 2.0;
        ((x + 16.0 * fr.s, by, bw, 52.0 * fr.s),
         (x + 28.0 * fr.s + bw, by, bw, 52.0 * fr.s))
    }
    // geometri tombol pilihan quest di panel dialog bawah
    fn quest_choice_rects(&self, fr: &Frame)
        -> ((f32, f32, f32, f32), (f32, f32, f32, f32)) {
        let box_y = fr.oy + VIEW_H * fr.s - 212.0 * fr.s;
        let bw = (fr.view_w * fr.s - 140.0 * fr.s) / 2.0;
        ((52.0 * fr.s, box_y + 148.0 * fr.s, bw, 36.0 * fr.s),
         (64.0 * fr.s + bw, box_y + 148.0 * fr.s, bw, 36.0 * fr.s))
    }
    fn quest_choice_labels(&self) -> Option<(&'static str, &'static str)> {
        match self.progress.talk_action {
            TalkAction::Offer(_) => Some(("Terima Quest", "Nanti Saja")),
            TalkAction::Complete => Some(("Ambil Hadiah", "Nanti")),
            TalkAction::Abandon => Some(("Lanjut Quest", "Batalkan Quest")),
            TalkAction::RestartEscort =>
                Some(("Mulai Antar", "Batalkan Quest")),
            TalkAction::None => None,
        }
    }
    fn shopkeeper(&self) -> Option<Resident> {
        self.world.interior.as_ref()?;
        self.world.resident.filter(|r| r.shop)
    }
    fn shop_index(&self) -> Option<usize> {
        let interior = self.world.interior.as_ref()?;
        self.world.shops.iter().position(|b| *b == interior.building)
    }
    fn apply_shop(&mut self, a: ShopAction) {
        let before = Wallet { koin: self.progress.koin,
            bahan: self.progress.bahan, ikan: self.progress.ikan,
            hp: self.progress.hp };
        let Some(idx) = self.shop_index() else { return };
        let stock = self.world.stocks.get(idx).copied()
            .unwrap_or_else(|| initial_stock(self.world.seed,
                self.world.shops[idx].x, self.world.shops[idx].y));
        match shop_trade(before, stock, a) {
            Ok((w, st)) => {
                if idx < self.world.stocks.len() {
                    self.world.stocks[idx] = st;
                }
                self.progress.koin = w.koin;
                self.progress.bahan = w.bahan;
                self.progress.ikan = w.ikan;
                self.progress.hp = w.hp;
                self.settings.shop_msg = format!(
                    "Berhasil. Koin {} • Bahan {} • Ikan {} • HP {}/10",
                    w.koin, w.bahan, w.ikan, w.hp);
                play_sfx(&self.settings.sounds, SND_BLIP, 0.9);
                self.save_now();
            }
            Err(msg) => {
                self.settings.shop_msg = msg.into();
                play_sfx(&self.settings.sounds, SND_HIT, 0.4);
            }
        }
        self.settings.shop_confirm = None;
    }
    // overlay toko warung (game-ui-ux: baris target besar, harga +
    // dompet selalu terlihat, konfirmasi sebelum transaksi)
    fn draw_shop(&mut self, fr: &Frame) {
        let (x, y, w) = self.shop_rect(fr);
        let h = (118.0 + 6.0 * 58.0 + 76.0) * fr.s;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
            Color::new(0.02, 0.03, 0.12, 0.66));
        draw_rectangle(x, y, w, h, Color::new(0.05, 0.08, 0.30, 0.98));
        draw_rectangle_lines(x, y, w, h, 3.0 * fr.s,
            Color::new(1.0, 0.92, 0.55, 1.0));
        let keeper = self.shopkeeper();
        let name = keeper.map_or("Pedagang", |r| RESIDENT_NAMES[r.name]);
        let lines = shopkeeper_lines(name);
        draw_text(&format!("Warung {}", name), x + 16.0 * fr.s,
            y + 36.0 * fr.s, 28.0 * fr.s, WHITE);
        draw_text("X", x + w - 34.0 * fr.s, y + 36.0 * fr.s, 28.0 * fr.s,
            Color::new(1.0, 0.75, 0.65, 1.0));
        draw_text(&lines[0], x + 16.0 * fr.s, y + 64.0 * fr.s,
            19.0 * fr.s, Color::new(0.88, 0.93, 1.0, 1.0));
        draw_text(&format!("Koin {} • Bahan {} • Ikan {} • HP {}/10",
            self.progress.koin, self.progress.bahan,
            self.progress.ikan, self.progress.hp),
            x + 16.0 * fr.s, y + 94.0 * fr.s, 22.0 * fr.s,
            Color::new(1.0, 0.96, 0.75, 1.0));
        let stock = self.shop_index()
            .and_then(|i| self.world.stocks.get(i).copied())
            .unwrap_or(ShopStock { nasi: 0, ikan_bakar: 0, bahan: 0, ikan: 0 });
        for (i, a) in ShopAction::ALL.iter().enumerate() {
            let r = self.shop_row_rect(fr, i);
            let pending = self.settings.shop_confirm == Some(*a);
            draw_rectangle(r.0, r.1, r.2, r.3,
                if pending { Color::new(0.16, 0.42, 0.24, 0.98) }
                else { Color::new(0.10, 0.30, 0.55, 0.95) });
            draw_rectangle_lines(r.0, r.1, r.2, r.3, 2.5 * fr.s,
                Color::new(1.0, 0.92, 0.55, 1.0));
            draw_text(&a.label_stock(stock), r.0 + 16.0 * fr.s,
                r.1 + r.3 / 2.0 + 8.0 * fr.s, 23.0 * fr.s, WHITE);
        }
        if let Some(a) = self.settings.shop_confirm {
            draw_text(&format!("{}?", a.label_stock(stock)), x + 16.0 * fr.s,
                y + (118.0 + 6.0 * 58.0) * fr.s, 20.0 * fr.s,
                Color::new(1.0, 0.96, 0.75, 1.0));
            let (yes, no) = self.shop_confirm_rects(fr);
            for (r, label) in [(yes, "Ya"), (no, "Batal")] {
                draw_rectangle(r.0, r.1, r.2, r.3,
                    Color::new(0.10, 0.30, 0.55, 0.95));
                draw_rectangle_lines(r.0, r.1, r.2, r.3, 2.5 * fr.s,
                    Color::new(1.0, 0.92, 0.55, 1.0));
                let tw = measure_text(label, None, (22.0 * fr.s) as u16, 1.0).width;
                draw_text(label, r.0 + (r.2 - tw) / 2.0,
                    r.1 + r.3 / 2.0 + 8.0 * fr.s, 22.0 * fr.s, WHITE);
            }
        } else {
            let msg = if self.settings.shop_msg.is_empty() {
                &lines[2]
            } else { &self.settings.shop_msg };
            draw_text(msg, x + 16.0 * fr.s,
                y + (118.0 + 6.0 * 58.0 + 22.0) * fr.s, 19.0 * fr.s,
                Color::new(0.88, 0.93, 1.0, 1.0));
        }
    }

    // satu frame: input+timer -> (Title) -> update -> draw
    async fn frame(&mut self) {
        let fr = self.begin_frame();
        if self.progress.state == State::Title {
            // strip log crash (game-ui-ux): persisten tiap boot sampai
            // user menghapusnya sendiri; target ketuk setinggi strip
            // penuh di tepi bawah, teks kontras tinggi + label hapus
            // eksplisit (bukan warna saja), dan ketuk di luar strip
            // tetap memulai game seperti biasa (tidak menghalangi).
            let strip_h = 54.0 * fr.s;
            let strip_y = screen_height() - strip_h;
            let dismiss = self.progress.keypad.is_none()
                && self.settings.panic_note.is_some()
                && (fr.tap_pos.map_or(false, |p| p.y >= strip_y)
                    || is_key_pressed(KeyCode::Escape));
            if dismiss {
                if let Some(p) = panic_log_path() { panic_log_clear(&p); }
                self.settings.panic_note = None;
                play_sfx(&self.settings.sounds, SND_BLIP, 0.6);
            }
            // strip crash digambar di bawah ini, panel judul di atasnya
            draw_title(&self.settings.sprites, fr.s, fr.time,
                self.progress.has_save,
                self.progress.title_seed, self.progress.title_confirm);
            if let Some(note) = &self.settings.panic_note {
                draw_rectangle(0.0, strip_y, screen_width(), strip_h,
                    Color::new(0.45, 0.05, 0.05, 0.95));
                draw_text("Crash terakhir \u{2014} ketuk strip ini untuk menghapus \u{2715}",
                    12.0 * fr.s, strip_y + 21.0 * fr.s, 18.0 * fr.s, WHITE);
                // pesan dipotong pas lebar layar supaya terbaca utuh
                // di screenshot, tidak meluber keluar tepi
                let mut line = note.clone();
                while measure_text(&line, None, (16.0 * fr.s) as u16, 1.0).width
                        > screen_width() - 24.0 * fr.s && line.pop().is_some() {}
                draw_text(&line, 12.0 * fr.s, strip_y + 43.0 * fr.s,
                    16.0 * fr.s, Color::new(1.0, 0.90, 0.90, 1.0));
            }
            // modal keypad seed: hanya keypad yang menerima input
            // (game-ui-ux screen stack); konfirmasi seed kosong/nol
            // = batal, seed pending tidak berubah. Sesudah seed
            // dipilih, alur Dunia Baru + konfirmasi lama berlaku.
            if let Some(buf) = self.progress.keypad.clone() {
                draw_keypad(&buf, self.progress.title_seed, fr.s);
                let lay = keypad_layout(screen_width(), screen_height(), fr.s);
                let mut next: Option<Option<String>> = None;
                for &tap in fr.taps.iter().take(1) {
                    if rect_hit(lay.cancel, tap) { next = Some(None); }
                    else if rect_hit(lay.confirm, tap) {
                        if let Some(seed) = keypad_seed(&buf) {
                            self.progress.title_seed = seed;
                            play_sfx(&self.settings.sounds, SND_BLIP, 0.8);
                        }
                        next = Some(None);
                    } else if let Some(i) = (0..12)
                        .find(|&i| rect_hit(lay.keys[i], tap)) {
                        let key = match i {
                            9 => 'C', 11 => '\u{8}',
                            10 => '0',
                            _ => (b'1' + i as u8) as char,
                        };
                        next = Some(Some(keypad_press(&buf, key)));
                        play_sfx(&self.settings.sounds, SND_BLIP, 0.5);
                    }
                }
                let mut typed = buf.clone();
                while let Some(c) = get_char_pressed() {
                    if c.is_ascii_digit() { typed = keypad_press(&typed, c); }
                }
                if is_key_pressed(KeyCode::Backspace) {
                    typed = keypad_press(&typed, '\u{8}');
                }
                if typed != buf && next.is_none() { next = Some(Some(typed)); }
                if is_key_pressed(KeyCode::Enter) {
                    if let Some(seed) = keypad_seed(&buf) {
                        self.progress.title_seed = seed;
                    }
                    next = Some(None);
                }
                if is_key_pressed(KeyCode::Escape) { next = Some(None); }
                if let Some(n) = next { self.progress.keypad = n; }
                next_frame().await;
                return;
            }
            // UI seed judul: stepper/acak/ketik angka, tombol eksplisit
            // (ketuk sembarang tidak lagi memulai: mencegah progres
            // tertimpa tak sengaja), konfirmasi modal dunia baru
            let lay = title_layout(screen_width(), screen_height(), fr.s);
            while let Some(c) = get_char_pressed() {
                if c.is_ascii_digit() && !self.progress.title_confirm {
                    self.progress.title_seed = seed_type(self.progress.title_seed, c);
                }
            }
            if is_key_pressed(KeyCode::Backspace) && !self.progress.title_confirm {
                self.progress.title_seed = seed_type(self.progress.title_seed, '\u{8}');
            }
            let mut act: Option<&str> = None;
            for &tap in fr.taps.iter().take(1) {
                if dismiss && tap.y >= strip_y { continue; }
                if self.progress.title_confirm {
                    if rect_hit(lay.yes, tap) { act = Some("yes"); }
                    else if rect_hit(lay.no, tap) { act = Some("no"); }
                } else if rect_hit(lay.seed_panel, tap) { act = Some("keypad"); }
                else if rect_hit(lay.minus, tap) { act = Some("minus"); }
                else if rect_hit(lay.plus, tap) { act = Some("plus"); }
                else if rect_hit(lay.random, tap) { act = Some("random"); }
                else if rect_hit(lay.primary, tap) { act = Some("primary"); }
                else if rect_hit(lay.new_game, tap) { act = Some("new"); }
            }
            if is_key_pressed(KeyCode::Enter) {
                act = Some(if self.progress.title_confirm { "yes" } else { "primary" });
            }
            if is_key_pressed(KeyCode::Escape) && self.progress.title_confirm {
                act = Some("no");
            }
            if !self.progress.title_confirm {
                if is_key_pressed(KeyCode::N) { act = Some("new"); }
                if is_key_pressed(KeyCode::R) { act = Some("random"); }
                if is_key_pressed(KeyCode::Left) { act = Some("minus"); }
                if is_key_pressed(KeyCode::Right) { act = Some("plus"); }
            }
            match act {
                Some("keypad") => {
                    self.progress.keypad = Some(String::new());
                    play_sfx(&self.settings.sounds, SND_BLIP, 0.6);
                }
                Some("minus") => { self.progress.title_seed =
                    seed_step(self.progress.title_seed, -1);
                    play_sfx(&self.settings.sounds, SND_BLIP, 0.5); }
                Some("plus") => { self.progress.title_seed =
                    seed_step(self.progress.title_seed, 1);
                    play_sfx(&self.settings.sounds, SND_BLIP, 0.5); }
                Some("random") => {
                    let nanos = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_nanos() as u64).unwrap_or(0x5eed);
                    let mut seed = seed_from_time(nanos ^ (fr.time * 1e6) as u64);
                    if seed == self.progress.title_seed { seed = seed_step(seed, 1); }
                    self.progress.title_seed = seed;
                    play_sfx(&self.settings.sounds, SND_BLIP, 0.7);
                }
                Some("primary") if self.progress.has_save
                    && self.progress.title_seed == self.world.seed => {
                    play_sfx(&self.settings.sounds, SND_BLIP, 0.8);
                    // cerita bab tertunda dilanjutkan dulu, bukan dilewati
                    self.progress.state = if self.progress.story_pending {
                        State::Story
                    } else { State::Play };
                    self.combat.atk_gate = true;
                    self.combat.banner = format!("Progres dimuat: Bab {} • Seed {}. Selamat datang kembali!",
                        self.progress.chapter + 1, self.world.seed);
                    self.combat.banner_timer = 2.6;
                }
                Some("primary") | Some("new") => {
                    play_sfx(&self.settings.sounds, SND_BLIP, 0.8);
                    if self.progress.has_save {
                        self.progress.title_confirm = true;
                    } else {
                        let seed = self.progress.title_seed;
                        self.start_new_game(seed);
                    }
                }
                Some("yes") => {
                    let seed = self.progress.title_seed;
                    self.start_new_game(seed);
                }
                Some("no") => { self.progress.title_confirm = false; }
                _ => {}
            }
            next_frame().await;
            return;
        }
        // toggle peta (M): hanya Play di luar bangunan
        if self.progress.state == State::Play && is_key_pressed(KeyCode::M)
            && self.world.interior.is_none() {
            // overlay membekukan update: tarikan panah yang dilepas
            // selama peta terbuka tidak boleh menembak saat ditutup
            // (jalur pill sudah cancel lewat pill_tap di begin_frame)
            if !self.settings.map_open { self.cancel_bow_draw(); }
            else { self.combat.atk_gate = true; self.player.joy_id = None; }
            self.settings.map_open = !self.settings.map_open;
            self.settings.map_just_opened = self.settings.map_open;
            self.settings.map_confirm = None;
            self.settings.map_confirm_tile = None;
            self.settings.map_msg.clear();
        }
        if self.settings.map_open && self.progress.state == State::Play {
            // overlay peta = pause lembut: dunia membeku, hanya UI peta
            // yang menerima input (tidak ada fast travel saat dialog)
            if is_key_pressed(KeyCode::Escape) {
                self.settings.map_open = false;
                self.settings.map_confirm = None;
                self.settings.map_confirm_tile = None;
                self.combat.atk_gate = true;
                self.player.joy_id = None;
            }
            let (mx, my, size) = self.map_rect(&fr);
            let taps = if self.settings.map_just_opened {
                self.settings.map_just_opened = false;
                Vec::new()
            } else { fr.taps.iter().take(1).copied().collect() };
            for &tap in &taps {
                if self.settings.map_confirm.is_some()
                    || self.settings.map_confirm_tile.is_some() {
                    let (yes, no) = self.map_confirm_rects(&fr);
                    if rect_hit(yes, tap) {
                        if let Some(dest) = self.settings.map_confirm {
                            self.fast_travel(dest);
                        } else if let Some(tile) =
                            self.settings.map_confirm_tile {
                            self.free_travel(tile);
                        }
                    } else if rect_hit(no, tap) {
                        self.settings.map_confirm = None;
                        self.settings.map_confirm_tile = None;
                    }
                    continue;
                }
                let close = (mx + size - 44.0 * fr.s, my - 40.0 * fr.s,
                             52.0 * fr.s, 40.0 * fr.s);
                if rect_hit(close, tap) {
                    self.settings.map_open = false;
                    self.combat.atk_gate = true;
                    self.player.joy_id = None;
                    continue;
                }
                // ketuk marker: hub dest 0, node i dest i+1
                let to_map = |tx: f32, ty: f32| vec2(
                    mx + (tx + WORLD_HALF as f32) / WORLD_TILES as f32 * size,
                    my + (ty + WORLD_HALF as f32) / WORLD_TILES as f32 * size);
                let mut dests = vec![(0usize, to_map(SPAWN_TILE.0 as f32, SPAWN_TILE.1 as f32))];
                for (i, &(nx, ny, _)) in with_world(|w| w.nodes.clone()).iter().enumerate() {
                    dests.push((i + 1, to_map(nx as f32, ny as f32)));
                }
                if let Some(&(dest, _)) = dests.iter()
                    .find(|(_, p)| (*p - tap).length() < 30.0 * fr.s) {
                    // desa belum ditemukan pun boleh: konfirmasi
                    // menampilkan ongkosnya sebelum berangkat
                    self.settings.map_confirm = Some(dest);
                    self.settings.map_confirm_tile = None;
                    self.settings.map_msg.clear();
                    play_sfx(&self.settings.sounds, SND_BLIP, 0.6);
                } else if tap.x >= mx && tap.x <= mx + size
                    && tap.y >= my && tap.y <= my + size {
                    // titik bebas: layar -> tile dunia, snap + cek
                    // daerah dijelajahi di free_travel_dest (murni)
                    let tx = ((tap.x - mx) / size * WORLD_TILES as f32) as i32
                        - WORLD_HALF;
                    let ty = ((tap.y - my) / size * WORLD_TILES as f32) as i32
                        - WORLD_HALF;
                    match with_world(|w| free_travel_dest(
                        w, self.world.visited, tx, ty)) {
                        Ok(snap) => {
                            self.settings.map_confirm = None;
                            self.settings.map_confirm_tile = Some(snap);
                            self.settings.map_msg.clear();
                            play_sfx(&self.settings.sounds, SND_BLIP, 0.6);
                        }
                        Err(FreeTravelErr::Blocked) => {
                            self.settings.map_msg =
                                "Titik itu tidak bisa didarati (air/bangunan/pohon).".into();
                        }
                    }
                }
            }
            self.draw(&fr);
            if self.settings.map_open { self.draw_map(&fr); }
            next_frame().await;
            return;
        }
        if self.settings.shop_open && self.progress.state == State::Play {
            // overlay toko = pause lembut seperti peta: hanya UI
            // toko yang menerima input, dunia interior membeku
            if is_key_pressed(KeyCode::Escape) {
                self.settings.shop_open = false;
                self.settings.shop_confirm = None;
                self.combat.atk_gate = true;
                self.player.joy_id = None;
            }
            let (x, y, w) = self.shop_rect(&fr);
            for &tap in fr.taps.iter().take(1) {
                if self.settings.shop_confirm.is_some() {
                    let (yes, no) = self.shop_confirm_rects(&fr);
                    if rect_hit(yes, tap) {
                        if let Some(a) = self.settings.shop_confirm {
                            self.apply_shop(a);
                        }
                    } else if rect_hit(no, tap) {
                        self.settings.shop_confirm = None;
                    }
                    continue;
                }
                let close = (x + w - 52.0 * fr.s, y, 52.0 * fr.s, 52.0 * fr.s);
                if rect_hit(close, tap) {
                    self.settings.shop_open = false;
                    self.combat.atk_gate = true;
                    self.player.joy_id = None;
                    continue;
                }
                if let Some(i) = (0..6).find(|&i|
                    rect_hit(self.shop_row_rect(&fr, i), tap)) {
                    self.settings.shop_confirm = Some(ShopAction::ALL[i]);
                    self.settings.shop_msg.clear();
                    play_sfx(&self.settings.sounds, SND_BLIP, 0.6);
                }
            }
            self.draw(&fr);
            if self.settings.shop_open { self.draw_shop(&fr); }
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
        // bangunan terdekat yang pintunya dalam jangkauan konteks
        // pindai pintu hanya saat Play luar ruangan: di judul/cerita/
        // dialog label Masuk tidak dipakai, scan 1.700+ bangunan sia-sia
        let near_door = if self.world.interior.is_some()
            || self.progress.state != State::Play { None } else {
            with_world(|w| w.buildings.iter().copied()
                .filter(|b| {
                    let d = door_tile(b);
                    (vec2(d.0 as f32 * T + 16.0, d.1 as f32 * T + 16.0)
                        - self.player.hero_pos[self.player.leader]).length() < 76.0
                })
                .min_by_key(|b| {
                    let d = door_tile(b);
                    ((d.0 as f32 * T - self.player.hero_pos[self.player.leader].x).powi(2)
                        + (d.1 as f32 * T - self.player.hero_pos[self.player.leader].y).powi(2)) as i32
                }))
        };
        let near_resident = self.world.interior.as_ref().and_then(|i| {
            let r = self.world.resident?; // cache: tanpa pindai geografi
            let pos = vec2(i.w as f32 * T / 2.0, 3.0 * T - 4.0);
            let d_res = (pos - self.player.hero_pos[self.player.leader]).length();
            let m = i.mat_tile();
            let d_mat = (vec2(m.0 as f32 * T + 16.0, m.1 as f32 * T + 16.0)
                - self.player.hero_pos[self.player.leader]).length();
            // ruangan kecil: berdiri di keset = Keluar menang atas
            // Bicara/Toko, supaya tidak pernah terkunci di dalam
            if d_res < 84.0 && d_mat >= d_res - 10.0 {
                Some(r)
            } else { None }
        });
        let mut labels = ["Senjata", "Gali", "Serang", "Karakter", "Bantu", "Parry", "Skill", "Dash"];
        if let Some(r) = near_resident {
            labels[1] = if r.shop { "Toko" }
                else if self.progress.quest.is_none() { "Quest" }
                else { "Bicara" };
        } else if self.world.interior.is_some() { labels[1] = "Keluar"; }
        else if self.progress.fish_state != FishState::Idle { labels[1] = "Tarik!"; }
        else if near_npc.is_some() { labels[1] = "Bicara"; }
        else if near_door.is_some() { labels[1] = "Masuk"; }
        else if near_water { labels[1] = "Pancing"; }
        // dua pill pengaturan kontrol di tengah atas (hanya saat Play)
        let pill_key = (self.settings.mirror, (self.settings.btn_scale * 100.0) as i32, (s * 1000.0) as i32);
        if self.settings.pill_cache.as_ref().map_or(true, |c| (c.0, c.1, c.2) != pill_key) {
            let labels = [
                format!("Kidal: {}", if self.settings.mirror { "Nyala" } else { "Mati" }),
                format!("Tombol: {}", if self.settings.btn_scale < 0.95 { "Kecil" }
                    else if self.settings.btn_scale > 1.05 { "Besar" } else { "Sedang" }),
                "Peta".to_string(),
            ];
            let widths = labels.iter()
                .map(|l| measure_text(l, None, (19.0 * s) as u16, 1.0).width + 30.0 * s)
                .collect::<Vec<f32>>();
            self.settings.pill_cache = Some((pill_key.0, pill_key.1, pill_key.2, labels,
[widths[0], widths[1], widths[2]]));
        }
        let pill_w = self.settings.pill_cache.as_ref().map_or([0.0, 0.0, 0.0], |c| c.4);
        let pill_y = oy + 12.0 * s;
        let pill_h = 36.0 * s;
        let pill_x = (view_w * s - pill_w[0] - pill_w[1] - pill_w[2] - 24.0 * s) / 2.0;
        let pills = [(pill_x, pill_w[0]),
            (pill_x + pill_w[0] + 12.0 * s, pill_w[1]),
            (pill_x + pill_w[0] + pill_w[1] + 24.0 * s, pill_w[2])];
        let pill_at = |p: Vec2| -> Option<usize> {
            (0..3).find(|&i| self.progress.state == State::Play && !self.settings.map_open
                && !self.settings.shop_open
                && p.x >= pills[i].0 && p.x <= pills[i].0 + pills[i].1
                && p.y >= pill_y && p.y <= pill_y + pill_h)
        };
        let in_btn = |i: usize, p: Vec2| (p - vec2(btns[i].0, btns[i].1)).length() < btn_r[i] * s * 1.15;
        let (mut held, mut pressed) = ([false; 8], [false; 8]);
        let mut tap = false;
        let mut tap_pos: Option<Vec2> = None;
        let mut taps: Vec<Vec2> = Vec::new();
        let mut pill_tap: Option<usize> = None;
        if is_mouse_button_pressed(MouseButton::Left) {
            tap_pos = Some(vec2(mouse_position().0, mouse_position().1));
            taps.push(vec2(mouse_position().0, mouse_position().1));
            pill_tap = pill_at(vec2(mouse_position().0, mouse_position().1));
        }
        for t in touches() {
            let p = t.position;
            let ended = t.phase == TouchPhase::Ended || t.phase == TouchPhase::Cancelled;
            if t.phase == TouchPhase::Started {
                tap = true;
                taps.push(p);
                // tap_pos = ketukan terbawah frame ini: strip log
                // crash di tepi bawah layar judul harus bisa dihapus
                // walau jari lain mengetuk di atasnya di frame sama
                if tap_pos.map_or(true, |q| p.y > q.y) { tap_pos = Some(p); }
                if let Some(i) = pill_at(p) { pill_tap = Some(i); }
                let joy_zone = if self.settings.mirror {
                    p.x > view_w * s * 0.55
                } else {
                    p.x < view_w * s * 0.45
                };
                // cek pill per-sentuhan: jari lain yang mengetuk pill di frame
                // yang sama tidak boleh menggagalkan mulai joystick jari ini
                if self.player.joy_id.is_none() && self.progress.state == State::Play
                    && !self.settings.map_open && !self.settings.shop_open
                    && pill_at(p).is_none()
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
        // overlay peta/toko = pause lembut: timer tempur ikut membeku,
        // kalau tidak guard break/skill cooldown bisa ditunggu pulih
        // dengan aman di dalam overlay sementara slime membeku
        let dt = if self.settings.map_open || self.settings.shop_open {
            0.0 } else { dt };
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
        if pill_tap.is_some() { self.cancel_bow_draw(); }
        match pill_tap {
            Some(0) => { self.settings.mirror = !self.settings.mirror; self.player.joy_id = None; self.save_now(); }
            Some(2) => {
                if self.world.interior.is_some() {
                    self.combat.banner = "Keluar bangunan dulu untuk membuka peta.".into();
                    self.combat.banner_timer = 1.8;
                } else {
                    self.settings.map_open = true;
                    self.settings.map_just_opened = true;
                    self.settings.map_confirm = None;
                    self.settings.map_confirm_tile = None;
                    self.settings.map_msg.clear();
                }
            }
            Some(_) => {
                self.settings.btn_scale = if self.settings.btn_scale < 0.95 { 1.0 }
                    else if self.settings.btn_scale > 1.05 { 0.85 } else { 1.18 };
                self.save_now();
            }
            None => {}
        }

        self.world.door_grace = (self.world.door_grace - dt).max(0.0);
        Frame { dt, time, s, view_w, oy, btns, btn_r, joy_home,
            joy_r, labels, pills, pill_y, pill_h, held, pressed, joy,
            advance, tap_pos, taps, near_door, parry_edge, near_npc,
            near_resident, near_water }
    }

    // update: cerita/dialog, gerak, pendamping, tempur, AI slime,
    // memancing/gali, partikel, kamera. Tanpa menggambar.
    fn update(&mut self, fr: &Frame) {
        let was_play = self.progress.state == State::Play;
        if self.progress.state == State::Story && fr.advance {
            play_sfx(&self.settings.sounds, SND_BLIP, 0.7);
            self.progress.line += 1;
            if self.progress.line >= CHAPTERS[self.progress.chapter].len() {
                self.progress.state = State::Play;
                self.progress.story_pending = false;
                self.combat.atk_gate = true;
            }
            self.save_now(); // posisi cerita tersimpan tiap baris
        }
        if self.progress.state == State::Talk {
            let total = if self.progress.talk_text.is_empty() {
                npc_lines(self.progress.talk_npc, self.progress.chapter).len()
            } else { self.progress.talk_text.len() };
            let at_choice = self.progress.talk_action != TalkAction::None
                && self.progress.talk_line + 1 >= total;
            if at_choice {
                // baris terakhir + pilihan quest: hanya tombol pilihan
                // (atau Y/N) yang menutup dialog, ketuk lain tidak
                // membocorkan keputusan
                let (yes, no) = self.quest_choice_rects(fr);
                let mut pick: Option<bool> = None;
                for &tap in fr.taps.iter().take(1) {
                    if rect_hit(yes, tap) { pick = Some(true); }
                    else if rect_hit(no, tap) { pick = Some(false); }
                }
                if is_key_pressed(KeyCode::Y) { pick = Some(true); }
                if is_key_pressed(KeyCode::N) { pick = Some(false); }
                if let Some(yes_pick) = pick {
                    play_sfx(&self.settings.sounds, SND_BLIP, 0.8);
                    let action = self.progress.talk_action;
                    self.progress.talk_action = TalkAction::None;
                    self.progress.state = State::Play;
                    self.progress.talk_text.clear();
                    self.combat.atk_gate = true;
                    match (action, yes_pick) {
                        (TalkAction::Offer(q), true) => {
                            self.progress.quest = Some(q);
                            self.combat.banner = format!(
                                "Quest diterima: {}", q.objective());
                            self.combat.banner_timer = 3.0;
                            self.save_now();
                        }
                        (TalkAction::Complete, true) => {
                            if let Some(q) = self.progress.quest {
                                self.complete_quest(format!(
                                    "Quest selesai! +{} koin{}. Terima kasih!",
                                    q.reward_koin,
                                    if q.reward_bahan > 0 {
                                        format!(" +{} bahan", q.reward_bahan)
                                    } else { String::new() }), 3.2);
                            }
                        }
                        (TalkAction::Abandon, false)
                        | (TalkAction::RestartEscort, false) => {
                            self.progress.quest = None;
                            self.world.escort = None;
                            self.combat.banner =
                                "Quest dibatalkan. Warga memaklumi.".into();
                            self.combat.banner_timer = 2.4;
                            self.save_now();
                        }
                        (TalkAction::RestartEscort, true) => {
                            self.combat.banner =
                                "Keluar rumah ini, ia akan mengikutimu.".into();
                            self.combat.banner_timer = 2.6;
                        }
                        _ => {}
                    }
                }
            } else if fr.advance {
                play_sfx(&self.settings.sounds, SND_BLIP, 0.7);
                self.progress.talk_line += 1;
                if self.progress.talk_line >= total {
                    self.progress.state = State::Play;
                    self.progress.talk_text.clear();
                    self.progress.talk_action = TalkAction::None;
                    self.combat.atk_gate = true;
                }
            }
        }

        if was_play {
            // discovery node desa (fast travel): masuk radius node
            // membuka tujuan; banner + simpan sekali per node
            if self.world.interior.is_none() {
                let lt = ((self.player.hero_pos[self.player.leader].x / T).floor() as i32,
                          (self.player.hero_pos[self.player.leader].y / T).floor() as i32);
                let (visited, found) = with_world(|w|
                    visited_mark(self.world.visited, &w.nodes, lt));
                if let Some(i) = found {
                    self.world.visited = visited;
                    self.combat.banner = format!(
                        "Desa {} ditemukan! Buka Peta untuk perjalanan cepat.",
                        village_name(i));
                    self.combat.banner_timer = 2.8;
                    play_sfx(&self.settings.sounds, SND_BLIP, 0.9);
                    self.save_now();
                }
            }
            quest_cd_tick(&mut self.progress.quest_cds, fr.dt);
            // restock warung: +1/item tiap 3 menit waktu main sampai
            // stok awalnya (ekonomi pacing, bukan gudang tak terbatas)
            self.world.restock_t -= fr.dt;
            if self.world.restock_t <= 0.0 {
                self.world.restock_t = RESTOCK_SECS;
                for (i, b) in self.world.shops.clone().iter().enumerate() {
                    if i < self.world.stocks.len() {
                        self.world.stocks[i] = restock_stock(
                            self.world.stocks[i],
                            initial_stock(self.world.seed, b.x, b.y));
                    }
                }
                self.save_now();
            }
            // quest kunjungan/escort: selesai di titik tujuan.
            // Escort mengikuti pemain (steering rintangan yang sama
            // dengan pendamping), mundur/menunggu saat dikeroyok,
            // tidak bisa mati; timeout/kalah = pulang, quest tetap
            // aktif dan bisa dimulai lagi dari rumah pemberi.
            if self.world.interior.is_none() {
                if let Some(q) = self.progress.quest {
                    let lt = self.player_tile();
                    let near_target = (lt.0 - q.target.0).pow(2)
                        + (lt.1 - q.target.1).pow(2) <= 16;
                    if q.kind == QUEST_VISIT && near_target {
                        self.complete_quest(format!(
                            "Quest kunjungan selesai! +{} koin{}.",
                            q.reward_koin,
                            if q.reward_bahan > 0 {
                                format!(" +{} bahan", q.reward_bahan)
                            } else { String::new() }), 3.2);
                    }
                }
                if let Some(mut e) = self.world.escort {
                    e.timer -= fr.dt;
                    let leader = self.player.hero_pos[self.player.leader];
                    let crowded = join2(&self.entities.world.ai,
                            &self.entities.world.pos)
                        .filter(|(_, _, p)| (p.0 - e.pos).length() < 95.0)
                        .count();
                    // dikeroyok: mundur ke belakang pemain + menunggu
                    let target = if crowded >= 2 {
                        leader - self.player.hero_dir[self.player.leader] * 80.0
                    } else {
                        leader - self.player.hero_dir[self.player.leader] * 62.0
                            + vec2(34.0, 0.0)
                    };
                    let to = target - e.pos;
                    if (e.pos - leader).length() > 420.0 {
                        // ketinggalan jauh: muncul lagi dekat pemain
                        // (anti soft-lock, sama seperti pendamping)
                        e.pos = leader - vec2(52.0, 0.0);
                        if blocked(e.pos) { e.pos = leader; }
                        e.vel = vec2(0.0, 0.0);
                    } else if to.length() > 6.0 {
                        e.dir = companion_dash_steer(e.pos, e.dir, to, fr.dt);
                        let speed: f32 = if crowded >= 2 { 150.0 } else { 255.0 };
                        let want = e.dir * speed.min(to.length() * 4.5);
                        e.vel += (want - e.vel)
                            * (1.0 - (-fr.dt * 8.0).exp());
                        let old = e.pos;
                        e.pos.x += e.vel.x * fr.dt;
                        if blocked(e.pos) { e.pos.x = old.x; }
                        e.pos.y += e.vel.y * fr.dt;
                        if blocked(e.pos) { e.pos.y = old.y; }
                        e.walk = (e.walk + (e.pos - old).length() * 0.055)
                            % std::f32::consts::TAU;
                    } else {
                        e.vel = vec2(0.0, 0.0);
                    }
                    let arrived = self.progress.quest.map_or(false, |q| {
                        q.kind == QUEST_ESCORT && {
                            let et = ((e.pos.x / T).floor() as i32,
                                      (e.pos.y / T).floor() as i32);
                            (et.0 - q.target.0).pow(2)
                                + (et.1 - q.target.1).pow(2) <= 25
                        }
                    });
                    if arrived {
                        if let Some(q) = self.progress.quest {
                            self.complete_quest(format!(
                                "{} sampai dengan selamat! Quest selesai +{} koin{}.",
                                RESIDENT_NAMES[e.name], q.reward_koin,
                                if q.reward_bahan > 0 {
                                    format!(" +{} bahan", q.reward_bahan)
                                } else { String::new() }), 3.4);
                        }
                    } else if e.timer <= 0.0 {
                        self.combat.banner = format!(
                            "{} pulang dulu. Quest tetap aktif; bicara lagi di rumahnya.",
                            RESIDENT_NAMES[e.name]);
                        self.combat.banner_timer = 3.0;
                        self.world.escort = None;
                        self.save_now();
                    } else {
                        self.world.escort = Some(e);
                    }
                }
            }
            self.progress.invuln = (self.progress.invuln - fr.dt).max(0.0);
            self.combat.banner_timer = (self.combat.banner_timer - fr.dt).max(0.0);
            self.companion.callout_t = (self.companion.callout_t - fr.dt).max(0.0);
            self.companion.callout_cd = (self.companion.callout_cd - fr.dt).max(0.0);

            if fr.pressed[0] || is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::Tab) {
                play_sfx(&self.settings.sounds, SND_BLIP, 0.6);
                self.cancel_bow_draw();
                self.progress.weapon = (self.progress.weapon + 1) % 4;
                if self.progress.weapon == 2 && fr.held[2] {
                    self.combat.atk_gate = true; // tarikan mulai dari tekanan segar
                }
                self.guard.combo_step = 0; self.guard.combo_t = 0.0; self.guard.skill_buf = 0.0;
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
                self.cancel_bow_draw();
                if self.progress.weapon == 2 && fr.held[2] {
                    self.combat.atk_gate = true;
                }
                self.guard.combo_step = 0; self.guard.combo_t = 0.0; self.guard.skill_buf = 0.0; // guard tetap naik bila ditahan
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
                self.cancel_bow_draw(); // dash membatalkan tarikan panah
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
                    self.guard.dash_t, fr.dt,
                    self.world.door_grace <= 0.0);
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
                // pintu bebas hanya bila masuk diizinkan (tidak guard
                // break, tidak jeda sesudah keluar): selain itu
                // pemimpin pun tidak menembus rumah 1x1
                let allow_door = self.guard.guard_break_t <= 0.0
                    && self.world.door_grace <= 0.0
                    && self.world.interior.is_none();
                let was_blocked = blocked_leader(old, allow_door);
                self.player.hero_pos[self.player.leader].x += self.player.vel.x * fr.dt;
                if !was_blocked && blocked_leader(self.player.hero_pos[self.player.leader], allow_door) { self.player.hero_pos[self.player.leader].x = old.x; }
                self.player.hero_pos[self.player.leader].y += self.player.vel.y * fr.dt;
                if !was_blocked && blocked_leader(self.player.hero_pos[self.player.leader], allow_door) { self.player.hero_pos[self.player.leader].y = old.y; }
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
                        self.companion.dash_dir, self.companion.dash_t, fr.dt,
                        false);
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
                            + world.vel.get_or_default(e).0
                            * slow_factor(world.feedback.get_or_default(e).slow_t)
                            * (dist / speed) * 0.7; // lead target (kecepatan efektif ter-slow)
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
            let comp_from = proj_origin(self.player.hero_pos[follower]);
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
                    let comp_from_cmd = proj_origin(self.player.hero_pos[follower]);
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
                self.cancel_bow_draw(); // skill = komitmen serangan, tarikan batal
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
                                hit_enemy(&mut self.entities.world, e, 3,
                                    to.normalize_or_zero(), (220.0, 70.0),
                                    false, false);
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
                                hit_enemy(&mut self.entities.world, e, 4,
                                    dir, (300.0, 80.0), false, false);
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
                                .map(|(e, _, p, v)| (p.0, v.0,
                                    self.entities.world.feedback.get_or_default(e).slow_t)), c, dir, speed, 720.0, -1.0);
                        if aim != vec2(0.0, 0.0) { self.player.hero_dir[self.player.leader] = aim; }
                        self.entities.world.spawn_proj(proj_origin(self.player.hero_pos[self.player.leader]), aim * speed, 4,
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
                        let target = lightning_target(&positions, c, 560.0, shot_blocked);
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
                                hit_enemy(&mut self.entities.world, e,
                                    LIGHTNING_DAMAGE, to.normalize_or_zero(),
                                    (200.0, 60.0), true, true);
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
                // mesin state murni di combat.rs (bow_draw_step):
                // block/stagger membatalkan tanpa menembak, lepas
                // menembak, tap ter-buffer menembak lemah.
                match bow_draw_step(self.guard.bow_draw_t, atk_held, can_draw,
                        self.combat.atk_buf > 0.0,
                        self.guard.blocking || self.guard.guard_break_t > 0.0,
                        fr.dt) {
                    BowStep::Idle => self.guard.bow_draw_t = 0.0,
                    BowStep::Drawing(t) => {
                        self.guard.bow_draw_t = t;
                        self.combat.atk_buf = 0.0;
                        // pose menarik tali mengikuti progres tarikan
                        self.combat.slash_dur = 0.16;
                        self.combat.slash = 0.16 * (1.0 - 0.7
                            * (t / BOW_DRAW_FULL).clamp(0.0, 1.0));
                    }
                    BowStep::Fire(draw_t) => {
                    // lepas tali (atau tap ter-buffer yang sudah lepas)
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
                            .map(|(e, _, p, v)| (p.0, v.0,
                                self.entities.world.feedback.get_or_default(e).slow_t)), c,
                        self.player.hero_dir[self.player.leader], speed, 620.0, -0.5);
                    self.player.hero_dir[self.player.leader] = dir;
                    self.player.vel += dir * 35.0;
                    self.player.squash_v[self.player.leader] -= 2.6;
                    self.player.sway_v[self.player.leader] -= dir.x * 5.0;
                    play_sfx(&self.settings.sounds, SND_VOLLEY,
                        0.45 + 0.45 * (draw_t / BOW_DRAW_FULL).clamp(0.0, 1.0));
                    self.entities.world.spawn_proj(proj_origin(self.player.hero_pos[self.player.leader]), dir * speed,
                        bow_damage(draw_t) + bonus, false, 1.6, false,
                        if self.guard.counter_swing { 2 } else { 0 });
                    }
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
                            .map(|(e, _, p, v)| (p.0, v.0,
                                self.entities.world.feedback.get_or_default(e).slow_t)), c, dir, 380.0, 560.0, -0.5);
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
                                // knockback: finisher combo mendorong
                                // paling jauh; brute tetap tahan
                                let finisher = self.progress.weapon == 0
                                    && self.guard.swing_step == 2;
                                hit_enemy(&mut self.entities.world, e, dmg,
                                    dir, (if finisher { 300.0 } else { 160.0 },
                                          if finisher { 95.0 } else { 55.0 }),
                                    false, false);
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
                    _ => { self.entities.world.spawn_proj(proj_origin(self.player.hero_pos[self.player.leader]), dir * 380.0, MAGE_DAMAGE + bonus,
                        true, 2.2, false,
                        if self.guard.counter_swing { 2 } else { 0 }); }
                }
            }
            // sistem proyektil: query join Shot+Position+Velocity+Life
            // x slime (Ai+Position+...), spawn partikel jejak di tengah
            // iterasi aman karena komponen proyektil disalin ke lokal
            for idx in 0..self.entities.world.shot.len() {
                let pe = self.entities.world.shot.entity_at(idx);
                let shot = self.entities.world.shot.get_or_default(pe);
                let prev = self.entities.world.pos_of(pe);
                let pvel = self.entities.world.vel.get_or_default(pe).0;
                let ppos = prev + pvel * fr.dt;
                let mut plife = self.entities.world.life.get_or_default(pe).0 - fr.dt;
                // hit terawal di segmen frame (CCD, physics-tuning):
                // di FPS rendah segmen panjang bisa melewati musuh DAN
                // dinding di belakangnya -- yang lebih dekat yang kena,
                // bukan dinding selalu menang. Umur proyektil juga
                // batas segmen: hit sesudah umur habis tidak dihitung,
                // hit sebelum habis tetap kena. Rumah/pohon menghalangi,
                // air/pagar tidak (proj_wall_t memakai proj_solid).
                let ab = ppos - prev;
                let life_frac = if fr.dt > 0.0 { (plife + fr.dt) / fr.dt }
                    else { 1.0 };
                let wall_t = proj_wall_t(prev, ppos);
                // mayat frame ini (hp<=0, belum di-despawn) tidak
                // menyerap proyektil dan tidak menamengi musuh hidup
                // di belakangnya dalam frame yang sama
                let hit = proj_earliest_enemy(prev, ppos,
                        (0..self.entities.world.ai.len()).filter_map(|sidx| {
                            let e = self.entities.world.ai.entity_at(sidx);
                            (self.entities.world.health.get_or_default(e).hp > 0)
                                .then(|| (sidx,
                                    self.entities.world.pos_of(e)
                                    - vec2(0.0, 10.0)))
                        }), wall_t)
                    .filter(|&(_, ht)| ht <= life_frac);
                // titik akhir visual = titik dampak (game-feel: jejak/
                // partikel berhenti di musuh/dinding, bukan meluber
                // ke balik dinding); umur habis = berhenti di titik habis
                let mut end_pos = ppos;
                if let Some((sidx, ht)) = hit {
                    let e = self.entities.world.ai.entity_at(sidx);
                    // orb sihir PEMAIN memberi slow (refresh, tanpa
                    // stack); tembakan pendamping tidak berubah
                    hit_enemy(&mut self.entities.world, e, shot.dmg,
                        pvel.normalize_or_zero(),
                        (if shot.ally { 60.0 } else { 120.0 }, 25.0),
                        shot.magic && !shot.ally, false);
                    plife = 0.0;
                    end_pos = prev + ab * ht;
                    // tembakan pendamping tidak memicu hit-stop pemain
                    if !shot.ally {
                        play_sfx(&self.settings.sounds, SND_HIT, 0.7);
                        self.combat.hit_stop = self.combat.hit_stop.max(if shot.power == 2 { 0.09 }
                            else if shot.power == 1 { 0.07 }
                            else if shot.magic { 0.06 } else { 0.04 });
                    }
                } else if let Some(wt) = wall_t.filter(|&wt| wt <= life_frac) {
                    plife = 0.0; // mati di muka dinding
                    end_pos = prev + ab * wt;
                } else if plife <= 0.0 {
                    end_pos = prev + ab * life_frac.clamp(0.0, 1.0);
                }
                self.entities.world.pos.with_mut(pe, |v| v.0 = end_pos);
                self.entities.world.life.with_mut(pe, |v| v.0 = plife);
                if shot.magic && (fr.time * 30.0) as i32 % 2 == 0 {
                    self.entities.world.spawn_particle(end_pos, vec2(0.0, -20.0), 0.3, PURPLE);
                }
                if shot.power > 0 { // jejak skill (cyan) / counter (emas)
                    self.entities.world.spawn_particle(end_pos, vec2(0.0, -12.0), 0.28,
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
                if let Some(q) = self.progress.quest {
                    let q2 = quest_on_kills(q, dead);
                    if q2.stage == QUEST_READY && q.stage != QUEST_READY {
                        self.combat.banner =
                            "Quest slime selesai! Kembali ke pemberi quest.".into();
                        self.combat.banner_timer = 3.0;
                    }
                    self.progress.quest = Some(q2);
                }
                self.combat.hit_stop = self.combat.hit_stop.max(0.09); // kill: tier lebih berat
                self.combat.trauma = (self.combat.trauma + 0.25).min(1.0);
                if self.progress.bahan >= 3 && self.progress.hp < 10
                    && auto_cook_ok(self.progress.quest.as_ref(),
                        self.progress.bahan, self.progress.ikan).0 {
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
                    self.cancel_bow_draw(); // dialog bab: tarikan tidak bocor
                    self.progress.story_pending = true;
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
            if self.entities.spawn_timer <= 0.0 && self.entities.world.ai.len() < 3
                && self.world.interior.is_none() {
                self.entities.spawn_timer = 2.5;
                let a = rand::gen_range(0.0, std::f32::consts::TAU);
                let pos = self.player.hero_pos[self.player.leader] + vec2(a.cos(), a.sin()) * rand::gen_range(ring, ring + 160.0);
                // spawn hanya di tile terhubung jalan kaki ke hub:
                // slime di kantong tertutup tidak pernah bertemu pemain
                if !blocked(pos) && with_world(|w| w.is_reachable(
                    (pos.x / T).floor() as i32, (pos.y / T).floor() as i32)) {
                    let dist_hub = self.player.hero_pos[self.player.leader].length();
                    let max_hp = 3 + (self.progress.chapter as i32
                        + ((dist_hub / 2400.0) as i32).clamp(0, 3)).min(5);
                    // varian brute bertanduk: bab lanjut / gunung timur, 1 dari 4
                    let brute = (self.progress.chapter >= 6
                        || biome((pos.x / T).floor() as i32, (pos.y / T).floor() as i32) >= 3)
                        && rand::gen_range(0, 4) == 0;
                    let e = self.entities.world.spawn_slime(pos,
                        if brute { max_hp + 4 } else { max_hp },
                        rand::gen_range(-0.8, 0.8), brute);
                    self.entities.world.ai.with_mut(e, |a| {
                        a.hop = rand::gen_range(0.2, 1.0);
                        a.atk_cd = rand::gen_range(0.3, 0.9); // stagger antar slime
                    });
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
                    if w.feedback.get_or_default(e).cue_done { continue; }
                    let a = w.ai.get_or_default(e);
                    let pos = w.pos_of(e);
                    let brute = w.brute.get_or_default(e).0;
                    let dist = (self.player.hero_pos[self.player.leader] - pos).length();
                    let speed = if a.state == SlimeState::Lunge {
                        w.vel.get_or_default(e).0.length()
                    } else { lunge_speed(brute, self.progress.chapter) };
                    let Some(eta) = parry_cue_eta(a.state, a.state_t, dist,
                                                  brute, speed) else { continue };
                    let eta = slow_eta(eta, w.feedback.get_or_default(e).slow_t);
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
                        || w.vel.get_or_default(e).0.dot(self.player.hero_pos[self.player.leader] - pos) > 0.0;
                    if parry_cue_due(eta) && self.progress.invuln <= eta && on_screen
                        && approaching
                        && lunge_will_near(pos, a.lunge_target, self.player.hero_pos[self.player.leader])
                        && best.map_or(true, |(_, e, _)| eta < e) {
                        best = Some((e, eta, dist));
                    }
                }
                if let Some((e, eta, dist)) = best {
                    self.entities.world.feedback.with_mut(e, |v| v.cue_done = true);
                    // penanda visual sinkron denting: cincin menyempit +
                    // "!" putih-emas di musuh = SEKARANG parry (beda dari
                    // kedip oranye windup = ancang-ancang). Durasi cincin
                    // = sisa eta sebenarnya, bukan lead penuh, supaya
                    // cincin selesai menyempit tepat saat mendarat walau
                    // cue sedikit terlambat oleh throttle.
                    self.entities.world.feedback.with_mut(e, |v| v.cue_mark_t = eta);
                    self.combat.cue_cd = 0.2;
                    // volume sedikit mengikuti jarak, tetap jelas di
                    // jangkauan parry (audio-design: penanda di atas ambient);
                    // pitch divariasi acak +-3% supaya organik
                    let vol = (1.1 - dist / 600.0).clamp(0.8, 1.0);
                    let step = rand::gen_range(0, 5) as usize;
                    play_sfx(&self.settings.sounds, cue_sound_index(self.entities.world.brute.get_or_default(e).0, step), vol);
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
                let mut vel = w.vel.get_or_default(e).0;
                let mut health = w.health.get_or_default(e);
                let mut a = w.ai.get_or_default(e);
                let brute = w.brute.get_or_default(e).0;
                let mut fb = w.feedback.get_or_default(e);
                fb.flash = (fb.flash - fr.dt).max(0.0);
                fb.slow_t = slow_step(fb.slow_t, fr.dt);
                let sdt = fr.dt * slow_factor(fb.slow_t); // waktu musuh saat slow
                a.atk_cd = (a.atk_cd - sdt).max(0.0);
                fb.cue_mark_t = (fb.cue_mark_t - fr.dt).max(0.0);
                fb.warn_cd = (fb.warn_cd - fr.dt).max(0.0);
                a.state_t += sdt;
                // state sebelum transisi frame ini: terjangan yang
                // mendarat + berubah Recover dalam frame yang sama
                // tetap bisa di-parry (cek segmen di bawah)
                let was_lunge = a.state == SlimeState::Lunge;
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
                // termasuk yang baru mulai menerjang frame ini
                let was_lunge = was_lunge || a.state == SlimeState::Lunge;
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
                        closing_speed(vel, fb.slow_t, self.player.vel, to_p / d)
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
                if parry_catches_frame(was_lunge, self.guard.parry_t, old, pos,
                    self.player.hero_pos[self.player.leader],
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
                        if blocked_leader(self.player.hero_pos[self.player.leader], false) { self.player.hero_pos[self.player.leader] -= away * 8.0; }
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
                        if blocked_leader(self.player.hero_pos[self.player.leader], false) { self.player.hero_pos[self.player.leader] -= away * 26.0; }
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
                        self.combat.banner = "Kalah bukan akhir. Istirahat di Kampus Hikari, lalu coba lagi.".into();
                        self.combat.banner_timer = 3.0;
                    }
                }
                let w = &mut self.entities.world;
                w.pos.with_mut(e, |v| v.0 = pos);
                w.vel.with_mut(e, |v| v.0 = vel);
                w.health.with_mut(e, |v| *v = health);
                w.ai.with_mut(e, |v| *v = a);
                w.feedback.with_mut(e, |v| *v = fb);
            }
            if died {
                self.world.escort = None; // penghuni pulang; quest tetap
                self.world.resident = None;
                self.world.interior = None;
                set_interior(None);
                self.settings.map_open = false;
                self.entities.world.clear_slimes(); self.entities.world.clear_projs(); self.companion.volley = 0; self.companion.callout_t = 0.0;
                self.guard.parry_t = 0.0; self.guard.counter_t = 0.0; self.player.follower_vel = vec2(0.0, 0.0);
                self.guard.blocking = false; self.guard.block_armed = false;
                self.guard.stamina = STAMINA_MAX; self.guard.guard_break_t = 0.0;
                self.guard.combo_step = 0; self.guard.combo_t = 0.0;
                self.cancel_bow_draw(); // mati saat menarik: respawn tanpa panah bocor
                self.guard.skill_buf = 0.0; self.combat.atk_buf = 0.0;
                self.combat.atk_gate = true; // Serang ditahan saat mati != serangan respawn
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
                        if !blocked(a) { self.entities.world.pos.with_mut(ei, |v| v.0 = a); }
                        if !blocked(b) { self.entities.world.pos.with_mut(ej, |v| v.0 = b); }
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
                        if self.progress.ikan >= 2 && self.progress.hp < 10
                            && auto_cook_ok(self.progress.quest.as_ref(),
                                self.progress.bahan, self.progress.ikan).1 {
                            self.progress.ikan -= 2;
                            self.progress.hp = (self.progress.hp + 4).min(10);
                            play_sfx(&self.settings.sounds, SND_COOK, 0.8);
                            self.combat.banner = "Ikan bakar matang: tenaga pulih. Sabar itu berbuah.".into();
                        } else {
                            self.combat.banner = format!("Dapat ikan! (Ikan: {})", self.progress.ikan);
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
                if self.world.interior.is_some() && fr.near_resident.is_some() {
                    let r = fr.near_resident.unwrap_or(Resident {
                        name: 0, role: 0, sprite: 0, pick: 0, shop: false,
                        place: PLACE_GENERIC });
                    self.cancel_bow_draw();
                    self.player.vel = vec2(0.0, 0.0);
                    play_sfx(&self.settings.sounds, SND_BLIP, 0.8);
                    if r.shop {
                        self.cancel_bow_draw(); // lepas tali di overlay
                        // toko tidak menembak saat toko ditutup
                        self.settings.shop_open = true;
                        self.settings.shop_confirm = None;
                        self.settings.shop_msg.clear();
                    } else {
                        self.progress.talk_name =
                            RESIDENT_NAMES[r.name].into();
                        let name = RESIDENT_NAMES[r.name];
                        let building = self.world.interior.as_ref()
                            .map(|i| i.building);
                        let giver = building.map(|b| (b.x, b.y));
                        let mut lines = resident_lines(
                            name, r.role, r.pick, r.place);
                        self.progress.talk_action = TalkAction::None;
                        match (self.progress.quest, giver) {
                            (Some(q), Some(g)) if q.giver == g => {
                                if quest_ready_at_giver(&q,
                                        self.progress.bahan,
                                        self.progress.ikan) {
                                    lines.push(format!(
                                        "{}: Kamu sudah membawanya!                                          Terima hadiah {} koin{}.",
                                        name, q.reward_koin,
                                        if q.reward_bahan > 0 {
                                            format!(" + {} bahan",
                                                q.reward_bahan)
                                        } else { String::new() }));
                                    self.progress.talk_action =
                                        TalkAction::Complete;
                                } else if q.kind == QUEST_ESCORT
                                    && self.world.escort.is_none() {
                                    lines.push(format!(
                                        "{}: Aku siap berangkat.                                          Antar aku ke titik Q ya.",
                                        name));
                                    self.progress.talk_action =
                                        TalkAction::RestartEscort;
                                } else {
                                    lines.push(format!(
                                        "{}: Quest kita: {}.                                          Lanjutkan, atau batalkan saja.",
                                        name, q.objective()));
                                    self.progress.talk_action =
                                        TalkAction::Abandon;
                                }
                            }
                            (Some(q), _) => {
                                lines.push(format!(
                                    "{}: Kamu sedang membantu warga lain                                      ({}). Selesaikan dulu ya.",
                                    name, q.objective()));
                            }
                            (None, Some(g)) if !quest_offer_allowed(
                                    &self.progress.quest_cds, g) => {
                                lines.push(format!(
                                    "{}: Terima kasih untuk bantuanmu tadi.                                      Istirahat dulu ya, nanti kuberi tugas lagi.",
                                    name));
                            }
                            (None, Some(_)) => {
                                if let Some(b) = building {
                                    let offer = with_world(|w|
                                        quest_offer(self.world.seed, w, &b, &r));
                                    lines.push(offer.offer_text(name));
                                    self.progress.talk_action =
                                        TalkAction::Offer(offer);
                                }
                            }
                            _ => {}
                        }
                        self.progress.talk_text = lines;
                        self.progress.talk_line = 0;
                        self.settings.wrap_cache = None;
                        self.progress.state = State::Talk;
                    }
                } else if self.world.interior.is_some() {
                    // keluar hanya dari keset pintu; tombol di tempat
                    // lain memberi petunjuk, bukan teleport diam-diam
                    let near_mat = self.world.interior.as_ref().map_or(false, |i| {
                        let m = i.mat_tile();
                        (vec2(m.0 as f32 * T + 16.0, m.1 as f32 * T + 16.0)
                            - self.player.hero_pos[self.player.leader]).length() < 64.0
                    });
                    if near_mat {
                        play_sfx(&self.settings.sounds, SND_BLIP, 0.8);
                        self.exit_building();
                    } else {
                        self.combat.banner = "Pergi ke keset pintu di bawah untuk keluar.".into();
                        self.combat.banner_timer = 1.8;
                    }
                } else if fr.near_npc.is_none() && fr.near_door.is_some() {
                    if let Some(b) = fr.near_door {
                        play_sfx(&self.settings.sounds, SND_BLIP, 0.8);
                        self.enter_building(b);
                    }
                } else if let Some(npc) = fr.near_npc {
                    self.progress.talk_npc = npc;
                    self.progress.talk_text.clear();
                    self.progress.talk_line = 0;
                    self.cancel_bow_draw(); // dialog warga: tarikan tidak bocor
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
                        self.combat.banner = "Menunggu ikan... tekan Tarik saat ada tanda seru!".into();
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
            // menginjak tile pintu = masuk interior (jeda sesudah
            // keluar mencegah masuk lagi tanpa sengaja)
            if self.world.interior.is_none() && self.world.door_grace <= 0.0
                && self.guard.guard_break_t <= 0.0
                && self.progress.state == State::Play {
                let lt = ((self.player.hero_pos[self.player.leader].x / T).floor() as i32,
                          (self.player.hero_pos[self.player.leader].y / T).floor() as i32);
                if is_door_tile(lt.0, lt.1) {
                    if let Some(b) = with_world(|w| w.buildings.iter().copied()
                        .find(|b| door_tile(b) == lt)) {
                        self.enter_building(b);
                    }
                }
            }
        }
        if self.progress.state != State::Title {
            // kamera: smoothing eksponensial (bebas frame-rate) + look-ahead
            let lead = if self.progress.state == State::Play {
                let l = self.player.vel * 0.16;
                if l.length() > 60.0 { l.normalize() * 60.0 } else { l }
            } else { vec2(0.0, 0.0) };
            let mut target_cam = if let Some(i) = &self.world.interior {
                // ruangan kecil: kamera diam di tengah ruangan
                vec2(i.w as f32 * T / 2.0 - fr.view_w / 2.0,
                     i.h as f32 * T / 2.0 - VIEW_H / 2.0)
            } else {
                self.player.hero_pos[self.player.leader] + lead - vec2(fr.view_w, VIEW_H) / 2.0
            };
            if self.world.interior.is_none() {
                target_cam.x = target_cam.x.clamp(-250.0 * T, 250.0 * T - fr.view_w);
                target_cam.y = target_cam.y.clamp(-250.0 * T, 250.0 * T - VIEW_H);
            }
            self.player.cam += (target_cam - self.player.cam) * (1.0 - (-fr.dt * 6.0).exp());
        }

    }

    // draw: dunia, entitas y-sort, efek, HUD, dialog. Tanpa mengubah
    // state permainan (hanya cache teks + daftar urut gambar).
    fn draw(&mut self, fr: &Frame) {
        if self.world.interior.is_some() {
            self.draw_interior(fr);
            return;
        }
        // ---- gambar dunia top-down (FF I-VI + sentuhan HD-2D) ----
        let shake = self.combat.trauma * self.combat.trauma * 13.0;
        let shx = shake * (fr.time * 47.0).sin() + shake * 0.6 * (fr.time * 31.0).sin();
        let shy = shake * (fr.time * 53.0).cos();
        let sx = |wx: f32| (wx - self.player.cam.x) * fr.s + shx * fr.s;
        let sy = |wy: f32| fr.oy + (wy - self.player.cam.y) * fr.s + shy * fr.s;
        let (htx, hty) = ((self.player.hero_pos[self.player.leader].x / T).floor() as i32,
                          (self.player.hero_pos[self.player.leader].y / T).floor() as i32);
        let bidx = biome(htx, hty);
        let biome_name = if in_hub(htx, hty) {
            "Kampus Hikari"
        } else { ["Padang Rumput", "Hutan", "Ladang", "Puncak Berkabut", "Gunung Kuil"][bidx] };
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), biome_colors(bidx).1);
        let tiles_x = (fr.view_w / T).ceil() as i32 + 2;
        let tx0 = (self.player.cam.x / T).floor() as i32 - 1;
        let ty0 = (self.player.cam.y / T).floor() as i32 - 1;
        for ty in ty0..ty0 + 20 {
            for tx in tx0..tx0 + tiles_x {
                let gx = sx(tx as f32 * T);
                let gy = sy(ty as f32 * T);
                let tb = biome(tx, ty);
                let (base_c, base_d, accent_c) = biome_colors(tb);
                let checker = (tx + ty) % 2 == 0;
                draw_rectangle(gx, gy, T * fr.s + 1.0, T * fr.s + 1.0, if checker { base_c } else { base_d });
                let kind = tile_at(tx, ty);
                if kind == TK_WATER {
                    draw_rectangle(gx, gy, T * fr.s + 1.0, T * fr.s + 1.0, Color::new(0.22, 0.52, 0.85, 1.0));
                    let wob = (fr.time * 2.0 + (tx + ty) as f32).sin() * 3.0;
                    draw_line(gx + (4.0 + wob) * fr.s, gy + 12.0 * fr.s, gx + (18.0 + wob) * fr.s, gy + 12.0 * fr.s,
                        2.5 * fr.s, Color::new(0.65, 0.85, 1.0, 0.8));
                    draw_line(gx + (12.0 - wob) * fr.s, gy + 23.0 * fr.s, gx + (26.0 - wob) * fr.s, gy + 23.0 * fr.s,
                        2.5 * fr.s, Color::new(0.65, 0.85, 1.0, 0.6));
                    continue;
                }
                if kind == TK_ROAD { // jalan utama aspal + marka tengah
                    draw_rectangle(gx, gy, T * fr.s + 1.0, T * fr.s + 1.0, Color::new(0.32, 0.33, 0.38, 1.0));
                    if hash2(tx, ty) % 3 == 0 {
                        draw_rectangle(gx + 6.0 * fr.s, gy + 14.5 * fr.s, 20.0 * fr.s, 3.0 * fr.s,
                            Color::new(0.95, 0.85, 0.45, 0.85));
                    }
                    continue;
                }
                if kind == TK_PLAZA { // pelataran kampus
                    draw_rectangle(gx, gy, T * fr.s + 1.0, T * fr.s + 1.0,
                        if checker { Color::new(0.78, 0.74, 0.68, 1.0) } else { Color::new(0.71, 0.67, 0.61, 1.0) });
                    draw_rectangle_lines(gx, gy, T * fr.s, T * fr.s, 1.2 * fr.s,
                        Color::new(0.60, 0.56, 0.50, 1.0));
                    continue;
                }
                if kind == TK_PATH {
                    draw_rectangle(gx, gy, T * fr.s + 1.0, T * fr.s + 1.0, Color::new(0.79, 0.65, 0.45, 1.0));
                    draw_ellipse(gx + (8.0 + (hash2(tx, ty) % 16) as f32) * fr.s, gy + 20.0 * fr.s,
                        7.0 * fr.s, 3.2 * fr.s, 0.0, Color::new(0.69, 0.56, 0.39, 1.0));
                    draw_circle(gx + (hash2(tx, ty) % 26) as f32 * fr.s, gy + 8.0 * fr.s, 2.0 * fr.s,
                        Color::new(0.69, 0.56, 0.39, 1.0));
                    continue;
                }
                if kind == TK_FIELD { // sawah/ladang selatan: petak + pematang
                    draw_rectangle(gx, gy, T * fr.s + 1.0, T * fr.s + 1.0,
                        if checker { Color::new(0.55, 0.78, 0.30, 1.0) } else { Color::new(0.85, 0.78, 0.35, 1.0) });
                    for k in 0..3 {
                        draw_line(gx + (5.0 + k as f32 * 10.0) * fr.s, gy + 26.0 * fr.s,
                            gx + (7.0 + k as f32 * 10.0) * fr.s, gy + 12.0 * fr.s,
                            2.0 * fr.s, Color::new(0.35, 0.62, 0.22, 1.0));
                    }
                    continue;
                }
                if kind == TK_ROCK { // bukit batu / perbatasan dunia
                    draw_rectangle(gx, gy, T * fr.s + 1.0, T * fr.s + 1.0, Color::new(0.52, 0.52, 0.58, 1.0));
                    draw_triangle(vec2(gx + 3.0 * fr.s, gy + 28.0 * fr.s),
                        vec2(gx + 29.0 * fr.s, gy + 28.0 * fr.s),
                        vec2(gx + 16.0 * fr.s, gy + 6.0 * fr.s), Color::new(0.64, 0.64, 0.70, 1.0));
                    draw_line(gx + 16.0 * fr.s, gy + 6.0 * fr.s, gx + 16.0 * fr.s, gy + 28.0 * fr.s,
                        2.0 * fr.s, Color::new(0.42, 0.42, 0.48, 1.0));
                    continue;
                }
                if kind == TK_FENCE { // pagar kampus
                    draw_rectangle(gx + 2.0 * fr.s, gy + 10.0 * fr.s, 4.0 * fr.s, 20.0 * fr.s, Color::new(0.5, 0.35, 0.18, 1.0));
                    draw_rectangle(gx + 26.0 * fr.s, gy + 10.0 * fr.s, 4.0 * fr.s, 20.0 * fr.s, Color::new(0.5, 0.35, 0.18, 1.0));
                    draw_rectangle(gx, gy + 13.0 * fr.s, T * fr.s, 3.5 * fr.s, Color::new(0.6, 0.42, 0.22, 1.0));
                    draw_rectangle(gx, gy + 21.0 * fr.s, T * fr.s, 3.5 * fr.s, Color::new(0.6, 0.42, 0.22, 1.0));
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
        // entitas urut y kaki (y-sort ala HD-2D)
        // kind: 0 rumah, 1 npc, 2 pohon, 3 sumur/lampu, 4 slime, 5 pengikut, 6 pemimpin
        self.world.items.clear();
        // bangunan PCG (rumah desa/masjid/gedung kampus) dalam pandangan
        self.world.visible.clear();
        with_world(|w| self.world.visible.extend(w.buildings.iter().copied()
            .filter(|b| b.x + b.w > tx0 && b.x < tx0 + tiles_x
                && b.y + b.h > ty0 - 2 && b.y < ty0 + 22)));
        for (i, b) in self.world.visible.iter().enumerate() {
            self.world.items.push(((b.y + b.h) as f32 * T, 0, i as i32, 0));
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
        if let Some(e) = self.world.escort {
            self.world.items.push((e.pos.y, 7, 0, 0));
        }
        self.world.items.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        // afterimage dash di bawah semua entitas: siluet hero memudar
        for &(gpos, gkind, gweapon, gface, gdir, age) in self.guard.dash_ghosts.iter() {
            draw_hero_ghost(&self.settings.sprites, gkind, sx(gpos.x), sy(gpos.y), fr.s, gweapon,
                gface, gdir, (1.0 - age / 0.24).clamp(0.0, 1.0));
        }
        for &(_, kind, a, b) in &self.world.items {
            match kind {
                0 => {
                    let b = self.world.visible[a as usize];
                    draw_building(sx(b.x as f32 * T), sy((b.y + b.h) as f32 * T),
                        b.w, b.h, fr.s, b.variant as usize, b.kind, fr.time);
                    if b.kind == TK_HOUSE
                        && is_shop(&self.world.shops, &b) {
                        // papan TOKO: label eksplisit, bukan warna saja
                        let cx = sx((b.x as f32 + b.w as f32 / 2.0) * T);
                        let py = sy((b.y + b.h) as f32 * T)
                            - (52.0 + b.h as f32 * 13.0) * fr.s;
                        draw_rectangle(cx - 34.0 * fr.s, py - 24.0 * fr.s,
                            68.0 * fr.s, 26.0 * fr.s,
                            Color::new(0.45, 0.28, 0.14, 0.97));
                        draw_rectangle_lines(cx - 34.0 * fr.s, py - 24.0 * fr.s,
                            68.0 * fr.s, 26.0 * fr.s, 2.0 * fr.s,
                            Color::new(1.0, 0.85, 0.45, 1.0));
                        let tw = measure_text("TOKO", None,
                            (19.0 * fr.s) as u16, 1.0).width;
                        draw_text("TOKO", cx - tw / 2.0, py - 5.0 * fr.s,
                            19.0 * fr.s, Color::new(1.0, 0.92, 0.60, 1.0));
                    }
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
                    let tb = biome(a, b);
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
                    let state = w.ai.get_or_default(e).state;
                    let vel = w.vel.get_or_default(e).0;
                    let brute = w.brute.get_or_default(e).0;
                    let flash = w.feedback.get_or_default(e).flash;
                    let slowed = w.feedback.get_or_default(e).slow_t > 0.0;
                    let cue_mark_t = w.feedback.get_or_default(e).cue_mark_t;
                    let (hp, max_hp) = { let h = w.health.get_or_default(e); (h.hp, h.max_hp) };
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
                7 => { // penghuni escort: sprite NPC + label nama + Q
                    if let Some(e) = self.world.escort {
                        draw_npc(&self.settings.sprites, sx(e.pos.x),
                            sy(e.pos.y), fr.s, e.sprite, fr.time,
                            (e.dir.x).clamp(-1.0, 1.0), 0.0);
                        let label = format!("Q {}",
                            RESIDENT_NAMES[e.name]);
                        let tw = measure_text(&label, None,
                            (15.0 * fr.s) as u16, 1.0).width;
                        draw_rectangle(sx(e.pos.x) - tw / 2.0 - 8.0 * fr.s,
                            sy(e.pos.y) - 84.0 * fr.s,
                            tw + 16.0 * fr.s, 24.0 * fr.s,
                            Color::new(0.30, 0.18, 0.55, 0.85));
                        draw_text(&label, sx(e.pos.x) - tw / 2.0,
                            sy(e.pos.y) - 67.0 * fr.s, 15.0 * fr.s, WHITE);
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
        self.draw_hud(fr, biome_name);
    }

    // HUD + tombol + panel dialog (dipakai dunia luar & interior)
    fn draw_hud(&mut self, fr: &Frame, biome_name: &'static str) {
        // cache HUD: bangun ulang hanya saat nilai tampil berubah
        let ready = self.progress.quest.map_or(false, |q|
            quest_ready_at_giver(&q, self.progress.bahan, self.progress.ikan));
        let key = (self.progress.hp, self.progress.weapon, self.progress.bahan,
            self.progress.ikan, self.progress.koin, self.progress.chapter,
            self.progress.kills, biome_name, self.world.seed,
            self.progress.quest.map(|q| (q.kind, q.progress, q.need,
                q.reward_koin, ready)), (fr.s * 1000.0) as i32);
        if self.settings.hud_cache.as_ref().map_or(true, |c| c.key != key) {
            let target = (self.progress.chapter as i32 + 1) * 3;
            let quest = if self.progress.chapter + 1 < CHAPTERS.len() {
                format!("Bab {} • {} • Pelajaran {}/{}", self.progress.chapter + 1, biome_name, self.progress.kills, target)
            } else {
                format!("Bab {} • {} • Pelajaran: {}", self.progress.chapter + 1, biome_name, self.progress.kills)
            };
            let seed = format!("Seed {}", self.world.seed);
            let obj = self.progress.quest.map(|q| {
                let o = if ready {
                    format!("Q: Kembali ke pemberi quest (+{} koin)", q.reward_koin)
                } else { format!("Q: {}", q.objective()) };
                let ow = measure_text(&o, None, (17.0 * fr.s) as u16, 1.0).width;
                (o, ow, ready)
            });
            self.settings.hud_cache = Some(HudCache {
                key, hp: format!("HP {}/10", self.progress.hp),
                inv: format!("{}  Bahan {}  Ikan {}  Koin {}",
                    WEAPONS[self.progress.weapon].0, self.progress.bahan,
                    self.progress.ikan, self.progress.koin),
                qw: measure_text(&quest, None, (21.0 * fr.s) as u16, 1.0).width,
                quest,
                sw: measure_text(&seed, None, (16.0 * fr.s) as u16, 1.0).width,
                seed, obj, banner: String::new(), bw: 0.0 });
        }
        let hud = self.settings.hud_cache.as_mut().unwrap();
        if hud.banner != self.combat.banner {
            hud.banner = self.combat.banner.clone();
            hud.bw = measure_text(&hud.banner, None, (23.0 * fr.s) as u16, 1.0).width;
        }
        // HUD panel FF: dua karakter + HP + senjata
        ff_panel(10.0 * fr.s, fr.oy + 10.0 * fr.s, 330.0 * fr.s, 92.0 * fr.s, fr.s);
        draw_text(HEROES[self.player.leader], 26.0 * fr.s, fr.oy + 36.0 * fr.s, 23.0 * fr.s, WHITE);
        draw_text(&hud.hp, 215.0 * fr.s, fr.oy + 36.0 * fr.s, 22.0 * fr.s,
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
        draw_text(&hud.inv, 26.0 * fr.s, fr.oy + 84.0 * fr.s, 19.0 * fr.s, WHITE);
        ff_panel(fr.view_w * fr.s - hud.qw - 46.0 * fr.s, fr.oy + 10.0 * fr.s, hud.qw + 36.0 * fr.s, 40.0 * fr.s, fr.s);
        draw_text(&hud.quest, fr.view_w * fr.s - hud.qw - 28.0 * fr.s, fr.oy + 37.0 * fr.s, 21.0 * fr.s, WHITE);
        draw_text(&hud.seed, fr.view_w * fr.s - hud.sw - 16.0 * fr.s, fr.oy + 68.0 * fr.s,
            16.0 * fr.s, Color::new(0.85, 0.90, 1.0, 0.9));
        if let Some((obj, ow, ready)) = &hud.obj {
            ff_panel(fr.view_w * fr.s - ow - 40.0 * fr.s, fr.oy + 78.0 * fr.s,
                ow + 30.0 * fr.s, 34.0 * fr.s, fr.s);
            draw_text(obj, fr.view_w * fr.s - ow - 25.0 * fr.s,
                fr.oy + 101.0 * fr.s, 17.0 * fr.s,
                if *ready { Color::new(1.0, 0.88, 0.45, 1.0) }
                else { Color::new(0.88, 0.82, 1.0, 1.0) });
        }
        if self.combat.banner_timer > 0.0 && self.progress.state == State::Play {
            let a = (self.combat.banner_timer / 0.6).clamp(0.0, 1.0);
            let bw = hud.bw;
            draw_rectangle((fr.view_w * fr.s - bw) / 2.0 - 16.0 * fr.s, fr.oy + 116.0 * fr.s,
                bw + 32.0 * fr.s, 42.0 * fr.s, Color::new(0.05, 0.08, 0.3, 0.78 * a));
            draw_rectangle_lines((fr.view_w * fr.s - bw) / 2.0 - 16.0 * fr.s, fr.oy + 116.0 * fr.s,
                bw + 32.0 * fr.s, 42.0 * fr.s, 2.5 * fr.s, Color::new(1.0, 0.92, 0.55, a));
            draw_text(&self.combat.banner, (fr.view_w * fr.s - bw) / 2.0, fr.oy + 144.0 * fr.s, 23.0 * fr.s,
                Color::new(1.0, 0.96, 0.75, a));
        }
        if self.progress.state == State::Play {
            for i in 0..3 { // pill Kidal/Tombol/Peta
                draw_rectangle(fr.pills[i].0, fr.pill_y, fr.pills[i].1, fr.pill_h,
                    Color::new(0.05, 0.10, 0.38, 0.55));
                draw_rectangle_lines(fr.pills[i].0, fr.pill_y, fr.pills[i].1, fr.pill_h, 2.0 * fr.s,
                    Color::new(1.0, 1.0, 1.0, 0.6));
                draw_text(self.settings.pill_cache.as_ref().map_or("", |c| &c.3[i]), fr.pills[i].0 + 15.0 * fr.s, fr.pill_y + fr.pill_h * 0.68,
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
            } else if self.progress.state == State::Talk {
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
            for (i, l) in lines.iter().enumerate() {
                draw_text(l, 52.0 * fr.s, box_y + (74.0 + i as f32 * 30.0) * fr.s, 24.0 * fr.s, WHITE);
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
                        draw_rectangle(r.0, r.1, r.2, r.3,
                            Color::new(0.10, 0.30, 0.55, 0.95));
                        draw_rectangle_lines(r.0, r.1, r.2, r.3,
                            2.5 * fr.s, Color::new(1.0, 0.92, 0.55, 1.0));
                        let tw = measure_text(label, None,
                            (20.0 * fr.s) as u16, 1.0).width;
                        draw_text(label, r.0 + (r.2 - tw) / 2.0,
                            r.1 + r.3 / 2.0 + 7.0 * fr.s, 20.0 * fr.s, WHITE);
                    }
                }
            } else if (fr.time * 2.0) as i32 % 2 == 0 {
                draw_text("Ketuk untuk lanjut >",
                    fr.view_w * fr.s - 252.0 * fr.s, box_y + 118.0 * fr.s, 20.0 * fr.s,
                    Color::new(0.8, 0.88, 1.0, 1.0));
            }
        }
    }

    // interior bangunan: satu ruangan, lantai kayu, dinding, perabot
    // dinding, keset pintu; hero digambar di atasnya lalu HUD sama
    fn draw_interior(&mut self, fr: &Frame) {
        let Some(interior) = self.world.interior.clone() else { return };
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
            Color::new(0.10, 0.08, 0.14, 1.0));
        let sx = |wx: f32| (wx - self.player.cam.x) * fr.s;
        let sy = |wy: f32| fr.oy + (wy - self.player.cam.y) * fr.s;
        for ty in 0..interior.h {
            for tx in 0..interior.w {
                let gx = sx(tx as f32 * T);
                let gy = sy(ty as f32 * T);
                match interior.tile(tx, ty) {
                    IN_WALL => {
                        draw_rectangle(gx, gy, T * fr.s + 1.0, T * fr.s + 1.0,
                            Color::new(0.55, 0.42, 0.32, 1.0));
                        draw_rectangle(gx, gy + 22.0 * fr.s, T * fr.s + 1.0, 10.0 * fr.s,
                            Color::new(0.42, 0.31, 0.23, 1.0));
                        if ty == 0 && tx % 3 == 1 {
                            draw_rectangle(gx + 6.0 * fr.s, gy + 5.0 * fr.s,
                                20.0 * fr.s, 15.0 * fr.s, Color::new(0.75, 0.88, 0.95, 1.0));
                            draw_rectangle_lines(gx + 6.0 * fr.s, gy + 5.0 * fr.s,
                                20.0 * fr.s, 15.0 * fr.s, 2.0 * fr.s,
                                Color::new(0.35, 0.25, 0.16, 1.0));
                        }
                    }
                    IN_PROP => {
                        draw_rectangle(gx, gy, T * fr.s + 1.0, T * fr.s + 1.0,
                            Color::new(0.72, 0.55, 0.36, 1.0));
                        draw_rectangle(gx + 3.0 * fr.s, gy + 4.0 * fr.s,
                            26.0 * fr.s, 24.0 * fr.s, Color::new(0.48, 0.34, 0.20, 1.0));
                        for k in 0..3 {
                            let bc = [Color::new(0.80, 0.30, 0.28, 1.0),
                                Color::new(0.25, 0.45, 0.80, 1.0),
                                Color::new(0.30, 0.65, 0.35, 1.0)][k];
                            draw_rectangle(gx + (6.0 + k as f32 * 8.0) * fr.s,
                                gy + 7.0 * fr.s, 6.0 * fr.s, 18.0 * fr.s, bc);
                        }
                    }
                    IN_MAT => {
                        draw_rectangle(gx, gy, T * fr.s + 1.0, T * fr.s + 1.0,
                            Color::new(0.72, 0.55, 0.36, 1.0));
                        draw_rectangle(gx + 3.0 * fr.s, gy + 8.0 * fr.s,
                            26.0 * fr.s, 16.0 * fr.s, Color::new(0.70, 0.25, 0.30, 1.0));
                        draw_rectangle_lines(gx + 3.0 * fr.s, gy + 8.0 * fr.s,
                            26.0 * fr.s, 16.0 * fr.s, 2.0 * fr.s,
                            Color::new(0.95, 0.85, 0.55, 1.0));
                    }
                    _ => {
                        let c = if (tx + ty) % 2 == 0 {
                            Color::new(0.76, 0.59, 0.39, 1.0)
                        } else { Color::new(0.70, 0.53, 0.34, 1.0) };
                        draw_rectangle(gx, gy, T * fr.s + 1.0, T * fr.s + 1.0, c);
                        draw_line(gx, gy + 16.0 * fr.s, gx + T * fr.s,
                            gy + 16.0 * fr.s, 1.5 * fr.s,
                            Color::new(0.60, 0.44, 0.27, 0.8));
                    }
                }
            }
        }
        // penghuni ruangan (deterministik): berdiri dekat dinding
        // atas; warung dapat meja dagangan di depannya
        let resident = self.world.resident; // cache saat masuk
        if let Some(r) = resident {
            let rx = sx(interior.w as f32 * T / 2.0);
            let ry = sy(3.0 * T - 4.0);
            if r.shop {
                draw_rectangle(rx - 52.0 * fr.s, ry + 2.0 * fr.s,
                    104.0 * fr.s, 20.0 * fr.s,
                    Color::new(0.48, 0.34, 0.20, 1.0));
                draw_rectangle(rx - 52.0 * fr.s, ry - 2.0 * fr.s,
                    104.0 * fr.s, 6.0 * fr.s,
                    Color::new(0.62, 0.45, 0.26, 1.0));
                for k in 0..4 {
                    let gc = [Color::new(0.85, 0.45, 0.25, 1.0),
                        Color::new(0.45, 0.75, 0.35, 1.0),
                        Color::new(0.95, 0.80, 0.35, 1.0),
                        Color::new(0.55, 0.70, 0.90, 1.0)][k];
                    draw_circle(rx + (-36.0 + k as f32 * 24.0) * fr.s,
                        ry - 8.0 * fr.s, 7.0 * fr.s, gc);
                }
            }
            let talk = if self.progress.state == State::Talk
                || self.settings.shop_open { 1.0 } else { 0.0 };
            draw_npc(&self.settings.sprites, rx, ry, fr.s,
                r.sprite, fr.time, 0.0, talk);
            if self.progress.state == State::Play && fr.near_resident.is_some() {
                let bob = (fr.time * 5.0).sin() * 2.5;
                let py = ry - (52.0 + bob) * fr.s;
                draw_circle(rx, py, 11.0 * fr.s,
                    Color::new(1.0, 0.98, 0.92, 0.95));
                draw_circle_lines(rx, py, 11.0 * fr.s, 2.0 * fr.s,
                    Color::new(0.35, 0.28, 0.18, 0.9));
                draw_text("!", rx - 2.5 * fr.s, py + 6.0 * fr.s,
                    20.0 * fr.s, Color::new(0.78, 0.30, 0.20, 1.0));
            }
        }
        // karpet tengah ruangan
        draw_ellipse(sx(interior.w as f32 * T / 2.0), sy(interior.h as f32 * T / 2.0),
            interior.w as f32 * T * 0.22 * fr.s, interior.h as f32 * T * 0.20 * fr.s,
            0.0, Color::new(0.45, 0.55, 0.75, 0.55));
        for kind in [1 - self.player.leader, self.player.leader] {
            let sig = if kind == self.player.leader { self.progress.weapon }
                else if kind == 0 { 2 } else { 3 };
            draw_hero(&self.settings.sprites, kind,
                sx(self.player.hero_pos[kind].x), sy(self.player.hero_pos[kind].y),
                fr.s, self.player.hero_dir[kind], self.player.hero_walk[kind],
                self.player.anim_speed[kind], -1.0, sig, fr.time,
                self.player.lean[kind], self.player.squash[kind],
                false, false, 0, self.player.face_x[kind], -1.0, -1.0,
                self.player.sway[kind], vec2(0.0, 0.0), 0.0);
        }
        let name = match (interior.building.kind, resident) {
            (_, Some(r)) if r.shop => "Warung Desa",
            (TK_CAMPUS, _) => "Gedung Kampus",
            (TK_LANDMARK, _) => "Masjid",
            _ => "Rumah Warga",
        };
        self.draw_hud(fr, name);
    }

}

#[macroquad::main("Muse N One")]
async fn main() {
    install_panic_hook(); // sebelum apa pun: crash tercatat ke file
    let mut game = Game::new().await;
    loop { game.frame().await; }
}

#[cfg(test)]
mod tests;
