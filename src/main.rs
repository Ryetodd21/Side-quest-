pub(crate) use std::collections::{HashSet, VecDeque};

// Muse N One — JRPG pixel voxel grinding monster (tanpa cerita;
// save progres grinding baru 2026-12-12, boss Ponggo kuyang).
// Dua karakter bergantian dimainkan; yang tidak aktif mengikuti (party ala FF).
// Struktur: content (ekonomi/quest) | combat (aturan tempur murni) |
// grind (XP/monster/drop/upgrade) | world (tile/biome/memancing) |
// panic (log crash) | audio | draw (gambar/layout).
// main.rs = Game (state, sub-struct per sistem) + Frame (input/layout
// entitas dinamis (slime/proyektil/partikel/cincin) hidup di ECS (ecs.rs);
// per frame) + sistem begin_frame (input+timer) -> update -> draw;
// aturan murni di modul.
mod atlas;
mod audio;
mod audio_backend;
mod font_data;
mod platform;
mod wgpu_render;
mod combat;
mod content;
mod draw;
mod grind;
mod host;
mod input;
mod ecs;
mod pcg;
mod render3d;
mod lighting;
mod modpack;
mod optim;
mod panic;
mod save;
mod sfx_data;
mod sprites;
mod weather;
mod world;
pub(crate) use atlas::*;
pub(crate) use audio::*;
pub(crate) use audio_backend::{load_sound_from_bytes, play_sound,
    set_sound_volume, stop_sound, PlaySoundParams, Sound};
pub(crate) use platform::*;
pub(crate) use combat::*;
pub(crate) use content::*;
pub(crate) use draw::*;
pub(crate) use grind::*;
pub(crate) use input::*;
pub(crate) use ecs::*;
pub(crate) use pcg::*;
pub(crate) use render3d::*;
pub(crate) use lighting::*;
pub(crate) use modpack::*;
pub(crate) use optim::*;
pub(crate) use panic::*;
pub(crate) use save::*;
pub(crate) use sprites::*;
pub(crate) use weather::*;
pub(crate) use world::*;

const T: f32 = 32.0; // 32 unit = 1 tile = 1 meter
const VIEW_W: f32 = 25.0 * T;
const VIEW_H: f32 = 15.0 * T; // kamera 15 m: hero 1,7 m terbaca di HP
// Desktop (Linux): keyboard primer, HUD tanpa joystick/tombol
// sentuh raksasa; Android tetap kontrol sentuh penuh.
const DESKTOP: bool = !cfg!(target_os = "android");
// Alt+Enter = layar penuh; Enter itu tidak boleh juga jadi
// konfirmasi dialog/toko/judul di frame yang sama
fn enter_pressed() -> bool {
    is_key_pressed(KeyCode::Enter)
        && !is_key_down(KeyCode::LeftAlt)
        && !is_key_down(KeyCode::RightAlt)
}
// teks panel tidak boleh meluber: ukur, kecilkan, dan bila
// masih terlalu panjang potong dengan "..." (game-ui-ux)
fn draw_text_fit(text: &str, x: f32, y: f32, size: f32,
                 avail: f32, color: Color) {
    ui_text_fit(text, x, y, size, avail, color);
}

// teks label peta beroutline gelap: terbaca di atas
// daratan terang maupun laut (kontras game-ui-ux)
fn draw_text_outline(text: &str, x: f32, y: f32, size: f32,
                     color: Color) {
    let o = (size * 0.09).max(1.0);
    for (dx, dy) in [(-o, 0.0), (o, 0.0), (0.0, -o), (0.0, o)] {
        draw_text(text, x + dx, y + dy, size,
            Color::new(0.03, 0.05, 0.14, 0.9));
    }
    draw_text(text, x, y, size, color);
}

#[derive(PartialEq, Clone, Copy)]
enum State { Splash, Title, Play, Talk }

// dunia: lubang galian + entitas urut gambar
struct TileWorld {
    edits: HashSet<(i32, i32)>,
    seed: u64, // seed dunia PCG aktif (tersimpan di save)
    visited: u32, // bitmask node terunjungi (fast travel, sesi ini)
    interior: Option<Interior>, // ruangan bangunan aktif
    shops: Vec<Building>, // warung per klaster besar (cache per seed)
    stocks: Vec<ShopStock>, // stok per warung, sejajar shops
    restock_t: f32, // hitung mundur restock warung
    escort: Option<Escort>, // penghuni yang sedang diantar (quest)
    resident: Option<Resident>, // penghuni interior aktif (cache:
    // resident_for memindai geografi 37x37 tile, jangan per frame)
    resident_up: Option<Resident>, // penghuni lantai dua (dialog saja)
    door_grace: f32, // jeda auto-masuk sesudah keluar pintu
    villagers: Vec<Villager>, // warga aktif luar ruangan (jadwal harian)
    pois: Vec<Poi>, // lokasi aktif bernama (pasar/masjid/kolam/sawah)
    clock: f32, // jam dunia detik
    rep: Vec<i32>, // reputasi per desa: 0 hub, i+1 node i
    boat: Boat, // perahu desa gratis: posisi + naik
    sim_frame: u64, // penghitung frame sim LOD (stagger warga)
}

// warga aktif ala RDR2 versi RPG (game-ai FSM kecil): jalan ke
// tujuan jadwal -> kerja/idle di lokasi -> fase berikutnya;
// kabur/kesal sesudah diejek, melambai sesudah disapa/dibantu.
struct Villager {
    pos: Vec2, dir: Vec2, walk: f32, moving: bool,
    home: (i32, i32), node: usize, role: usize, name: usize,
    variant: usize, pick: usize, age: u8, // 0 dewasa 1 anak 2 lansia
    target: Vec2, activity: Activity, phase: Phase,
    ambush: Vec2, // titik sergapan bandit (warga: posisi awal, tak dipakai)
    state: u8, // 0 jalan 1 kerja 2 kabur 3 kesal 4 peringatan
    // 5 kejar 6 ancang 7 pulih (NPC bisa menyerang)
    timer: f32, mood: i32, work: u8, talk: bool,
    greet_day: i32, help_day: i32,
    hp: i32, max_hp: i32, provoke: u8, bandit: bool,
    flash: f32, hop: f32, // kilat kena + lompatan kecil visual
    burn_t: f32, burn_acc: f32, // burn panah Api saja
    ember_t: f32, ember_acc: f32, // bara mage Api, terpisah
    volley_hit: u32, volley_fx: u32, // anti shotgun + klaim burst/rantai/samping
    slow: SlowSlots, root_t: f32, // efek elemen mage ke NPC/bandit (slot per kekuatan)
    root_immune_t: f32, root_chain: u8, root_chain_t: f32,
    best_dist: f32, stuck_t: f32, // anti-stuck progres (stuck_step)
    aggro_cd: f32, // jeda peringatan sesudah kejar stuck menyerah
    sheltering: bool, shelter_t: f32, shelter_cd: f32,
    // berteduh badai luar ruangan + batas waktu/jeda coba lagi
    yield_t: f32, // jeda/menyamping saat pemain menghalangi
    retreat_used: bool, retreat_pending: bool,
    // bandit HP rendah: mundur sekali lalu melawan lagi
    lod_acc: f32, // dt terakumulasi sim LOD Mid/Far (optim.rs)
}

// penghuni escort: mengikuti pemain di dunia luar, tidak bisa mati
// (mundur/menunggu saat dikeroyok), timeout = pulang, quest tetap
#[derive(Clone, Copy)]
struct Escort {
    pos: Vec2, vel: Vec2, dir: Vec2, walk: f32,
    sprite: usize, name: usize, timer: f32,
    role: usize, node: usize, // identitas pakaian = penghuni asal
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
    // orbit kamera: target yaw/pitch dari seret + nilai
    // terhalus yang digambar + jarak spring-arm terhalus
    cam_yaw: f32, cam_pitch: f32,
    cam_yaw_s: f32, cam_pitch_s: f32, cam_dist_s: f32,
    cam_pitch_eff: f32, // pitch render nyata (blocked lift)
    // view_w HUD frame terakhir (begin_frame): snap fokus
    // di luar begin_frame (teleport/load/keluar pintu)
    // memakai lebar nyata ini, bukan VIEW_W tetap 800 --
    // fokus hasil snap = pos - view/2 persis target_cam
    last_view_w: f32,
    orbit_id: Option<u64>, // sentuhan seret kamera aktif
    orbit_last: Vec2,
    // jari kedua di zona orbit saat jari pertama aktif:
    // dipromosikan jadi orbit begitu jari pertama lepas
    orbit2_id: Option<u64>,
    orbit2_last: Vec2,
    mouse_orbit: Option<Vec2>, // posisi mouse awal seret
    mouse_last: Vec2,
    mouse_dragging: bool, // melewati ambang seret mouse
    joy_id: Option<u64>,
    joy_origin: Vec2,
    joy_pos: Vec2,
    anim_speed: [f32; 2], // blend amplitudo jalan (start/stop halus)
    hurt_t: [f32; 2],     // timer pose hurt (visual saja)
    hurt: [Vec2; 2],      // x recoil layar x amplitudo, y amplitudo
    jump_z: [f32; 2], jump_v: [f32; 2], jump_buf: f32, // lompat m
    land_t: [f32; 2],    // settle mendarat tersisa (pose)
    turn_lean: [f32; 2], // lean belokan terhalus -1..1
    turn_prev: [Vec2; 2], // hadap frame lalu (laju belok)
}

// progres grinding: level/XP/inti/upgrade, senjata, HP, bahan,
// memancing, NPC. Tersimpan otomatis (save.rs).
struct Progress {
    state: State,
    weapon: usize,
    hp: i32,
    invuln: f32,
    kills: i32,
    level: i32,
    xp: i32,
    inti: i32, // inti monster: mata uang upgrade senjata
    weapon_up: [i32; 4], // tingkat upgrade per senjata 0..=3
    boss_cd: f32, // respawn boss puncak (detik)
    ponggo_cd: f32, // respawn Ponggo (detik)
    golem_kills: i32, ponggo_kills: i32, // rekor boss (save)
    save_t: f32, // timer autosave
    fear_t: f32, // slow takut jeritan Ponggo (detik)
    saved: Option<SaveData>, // save di disk (judul Lanjut)
    title_confirm: bool, // konfirmasi timpa save di judul
    popups: Vec<(String, f32)>, // popup drop/XP di HUD
    bahan: i32,
    ikan: i32,
    koin: i32, // mata uang toko desa
    fish_state: FishState,
    fish_t: f32,
    bobber: Vec2,
    talk_npc: usize,
    talk_line: usize,
    talk_text: Vec<String>, // dialog penghuni interior; kosong = NPC hub
    talk_name: String,
    quest: Option<SideQuest>, // satu quest sampingan aktif
    quest_cds: Vec<((i32, i32), f32)>, // cooldown per rumah
    loot_claimed: Vec<(i32, i32)>, // tile cache POI sudah diambil (save)
    talk_action: TalkAction, // pilihan quest di akhir dialog penghuni
    outfit_sel: [usize; 2], // pakaian terpilih Muse/Hana
    outfit_owned: [u8; 2], // mask kepemilikan pakaian
    tool_owned: u8, // mask pacul/sekop/obor
    tool_equipped: usize, // 0 tanpa, 1 pacul, 2 sekop
    title_seed: u64, // seed pending di layar judul
    keypad: Option<String>, // buffer keypad seed; Some = modal terbuka
    splash_t: f32, // jam splash launch (detik)
    splash_sting: u8, // bit sting splash sudah bunyi (tebas/logo)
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
    banner_prio: u8, // prioritas banner tampil (banner_push)
    banner_queue: VecDeque<(String, f32, u8)>, // antrean level-up/quest
    trauma: f32,
    hit_stop: f32,
    atk_gate: bool,
    cue_cd: f32,
    contact_cue_cd: f32,
    // lock-on soulslike: monster ECS atau bandit warga
    lock_monster: Option<Entity>,
    lock_villager: Option<usize>,
    lock_pos: Option<Vec2>, // cache frame ini (framing/marker)
    lock_boss: bool,
    lock_los_t: f32, // lama LOS tertutup (lepas >4 dtk)
    lock_flick: f32, // akumulasi seret ganti target
    melee_hit_t: f32, // damage melee mendarat awal action Souls
    melee_dir: Vec2,
    melee_bonus: i32,
    melee_weapon: usize,
    melee_step: u8,
    melee_thrust: bool,  // tusuk koridor pedang (bukan busur)
    melee_twohand: bool, // snapshot pegangan saat ayun mulai
    melee_spear_mode: u8, // snapshot normal/poke/dua tangan tombak
    input_dir: Vec2, // input gerak dunia frame ini (varian arah)
    variant: u8, // varian arah serangan terakhir/berjalan
    melee_variant: u8, // snapshot varian melee pending
    bow_variant: u8,
    mage_variant: u8,
    fov_kick_t: f32, // sisa FOV kick pedang cinematic
    fov_kick_deg: f32, // amplitudo kick (derajat, maks 3)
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
    target_id: u64, // target utility kini (inertia anti-thrash)
    behind_off: Vec2, // offset bahu TPS terhalus (hysteresis)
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
    block_brute: bool,
    prev_parry_held: bool,
    block_held_t: f32,
    block_recover: f32,
    stamina: f32,
    stamina_idle: f32,
    guard_break_t: f32,
    combo_step: u8,
    swing_step: u8,
    combo_t: f32,
    skill_cd: [f32; 3], // skill tombak/panah (0 tak dipakai; mage per elemen)
    sword_buff_t: [f32; 2], // sisa aktif Tameng/Anti-Sihir
    sword_skill_cd: [f32; 2], // cooldown Tameng/Anti-Sihir
    rage_t: f32, // sisa aktif Rage tombak
    rage_cd: f32, // cooldown Rage (25 dtk sejak cast)
    spear_dash: bool, // dash berjalan = Terjang berdamage
    spear_dash_dmg: i32, // damage snapshot saat cast Terjang
    spear_dash_hit: Vec<Entity>, // musuh sudah kena Terjang ini
    spear_dash_npc: Vec<usize>, // warga sudah kena Terjang ini
    skill_buf: f32,
    skill2_buf: f32, // buffer skill kedua (tombol 9 / T)
    skill_t: f32, // timer pose skill (visual saja, seumur slash skill)
    bow_draw_t: f32, // lama menarik tali panah; 0 = tidak sedang menarik
    bow_fire_t: f32, // sisa aktif Api panah (6 dtk)
    bow_gap_t: f32, // sisa jeda anti-spam (timer sendiri; dash/ganti senjata tidak memotong)
    bow_gap_max: f32, // jeda awal siklus ini (skala cakram HUD)
    bow_volley_seq: u32, // id tembakan kipas berikut (panah+mage)
    bow_roll_t: f32, // jendela Rolling Shot sesudah dash panah
    bow_roll_armed: bool, // Serang ditekan saat roll: seed di akhir roll
    bow_rolling: bool, // tarikan berjalan hasil Rolling Shot (FX/HUD)
    bow_class: u8, // 0 Short 1 Long 2 Great (save)
    mage_element: u8, // elemen aktif 0..4 (tersimpan di save)
    mage_switch_cd: f32, // cooldown ganti elemen (10 dtk)
    mage_heal_cd: f32, // cooldown heal (45 dtk)
    mage_skill_cd: [f32; 5], // cd skill PER ELEMEN (ganti elemen tidak berbagi)
    mage_cast_t: f32, // sisa cast catalyst Souls; 0 = tidak cast
    mage_cast_dur: f32, // durasi penuh cast berjalan
    mage_cast_kind: u8, // MAGE_CAST_* / MAGE_CAST_NONE
    mage_cast_element: u8, // snapshot elemen cast (switch: elemen baru)
    mage_cast_step: u8, // snapshot langkah combo orb
    mage_cast_bonus: i32, // snapshot bonus damage orb
    mage_cast_counter: bool, // snapshot counter parry orb
    mage_cast_twohand: bool, // snapshot pegangan catalyst
    mage_cast_rolling: bool, // cast berjalan = Rolling Cast
    mage_cast_released: bool, // release sudah keluar (efek jalan)
    mage_cast_dir: Vec2, // arah bidik cast (lock/karakter)
    mage_roll_t: f32, // jendela Rolling Cast sesudah dash mage
    mage_roll_armed: bool, // Serang ditekan saat roll: cast di akhir roll
    rel_popup_cd: f32, // throttle popup Lemah/Tahan
    cahaya_heal_cd: f32, // cooldown internal heal-per-kena Cahaya
    tanah_volley: u32, // volley terakhir yang memberi stamina
    heal_buf: f32, // buffer tombol Heal/H
    dash_t: f32,
    dash_cd: f32,
    dash_buf: f32,
    dash_dir: Vec2,
    dash_ghost_t: f32,
    dash_ghosts: Vec<(Vec2, usize, Vec2, f32)>, // pos, hero, arah, umur
    twohand: bool,       // pegangan dua tangan pedang aktif
    twohand_t: f32,      // sisa transisi pegangan (kunci aksi)
    twohand_blend: f32,  // blend pose 0 satu tangan .. 1 dua
    thrust: bool,        // slash berjalan = tusuk koridor
    block_stun_t: f32,   // kunci aksi sesudah block kena hantam
    stamina_flash_t: f32, // kilat bar stamina saat terkuras
    anti_tap_t: f32,     // waktu ketuk Anti/2T pertama
    anti_pending: bool,  // ketuk tunggal menunggu jendela 2x
    twohand_buf: f32,    // buffer ganti pegangan saat terkunci
    guard_queue: bool,   // tahan parry di recovery: guard di 62%
}

// cache teks HUD: string + lebar ukur hanya dibangun ulang saat
// nilai yang ditampilkan berubah (game-ui-ux: HUD digerakkan
// perubahan state, bukan polling format+measure tiap frame)
struct HudCache {
    key: (i32, usize, i32, i32, i32, usize, usize, &'static str, u64,
          Option<(u8, i32, i32, i32, bool)>, i32, i32),
    hp: String, inv: String,
    obj: Option<(String, f32, bool)>,
    banner: String, bw: f32, bs: i32,
}

// pengaturan kontrol + audio + cache teks statis
struct Settings {
    mirror: bool,
    btn_scale: f32,
    cam_sens: f32, // sensitivitas orbit 0,3..2,0 (save)
    cam_invert: bool, // balik Y orbit (save)
    cam_mode: u8, // 0 TPS kanan 1 TPS kiri 2 Orbit Lama (save)
    sounds: Vec<Option<Sound>>,
    sprites: SpriteAtlas, // atlas pixel-data karakter/NPC (startup)
    tex: TexAtlas, // atlas tekstur tanah/bangunan Fase 2 (siap mesh 3D)
    wrap_cache: Option<((bool, usize, usize, usize, usize, i32, i32), Vec<String>)>,
    hud_cache: Option<HudCache>,
    // cache teks chip pedang: kunci (level, senjata, detik
    // buff/cd ter-ceil, skala) -> (baris1, baris2, lebar perlu)
    chip_cache: Option<([i32; 34],
                        String, String, f32)>,
    panic_note: Option<String>, // log crash terakhir, tampil di judul sampai dihapus user
    map_open: bool, // overlay minimap (pause lembut saat Play)
    panel_guard: bool, // frame pertama panel baru buka: semua input dibuang
    map_confirm: Option<usize>, // tujuan fast travel menunggu konfirmasi
    map_confirm_tile: Option<(i32, i32)>, // titik bebas menunggu konfirmasi
    map_msg: String, // pesan penolakan di overlay peta
    shop_open: bool, // overlay toko warung desa (pause lembut)
    shop_confirm: Option<ShopAction>, // transaksi menunggu konfirmasi
    shop_msg: String, // pesan toko (penolakan/hasil transaksi)
    social_open: Option<usize>, // overlay interaksi warga (indeks villagers)
    social_msg: String, // reaksi terakhir warga di panel sosial
    social_lines: Vec<String>, // dialog reaksi terakhir
    minimap_tex: Option<(u64, Texture2D)>, // cache lapisan statis per seed
    render3d: Render3d, // cache chunk mesh + material fog
    perf_on: bool, // overlay performa (Pengaturan FPS / F3), mati bawaan
    quality: u8, // preset kualitas Fase 2 (save `quality=`)
    perf_sub: [f32; 5], // EMA ms update/AI/chunk/render/UI
    perf_ms: f32, // EMA frame ms untuk overlay
    perf_t: f32, // jam monoton sampel performa (detik)
    perf_samples: VecDeque<(f32, f32)>, // (waktu, ms) jendela 1 dtk
    vol: [f32; 4], // slider bus master/musik/efek/suara 0..1 (sesi)
    muted: bool, // mute master (tersimpan di save)
    sound_open: bool, // panel suara (pause lembut seperti toko)
    sound_dirty: bool, // volume berubah, autosave saat tutup
    settings_open: bool, // panel Pengaturan pojok atas (pause lembut)
    bag_open: bool, // panel Tas/equipment (pause lembut)
    bag_msg: String, // pesan Tas (alat belum punya dll)
    sound_sel: usize, // baris terpilih panel suara (keyboard)
    menu_sel: usize, // baris terpilih Pengaturan/Tas/Toko (keyboard)
    map_sel: usize, // tujuan terpilih peta (Tab + Enter, keyboard)
    help_open: bool, // panel bantuan kontrol keyboard (F1)
    bindings: Bindings, // rebind keyboard (save `keys=`)
    pad: PadState, // gamepad Linux joydev (input.rs)
    pad_reader: PadReader,
    pad_edge: u32, // tombol gamepad baru ditekan frame ini
    pad_down: u32, // tombol gamepad ditahan (joydev + Android)
    pad_nav_prev: [bool; 4], // hysteresis stik menu
    nav_repeat: NavRepeat, // repeat navigasi menu saja
    nav_edge: [bool; 4], // atas/bawah/kiri/kanan frame ini
    pad_active: bool, // perangkat terakhir: gamepad (petunjuk)
    bind_open: bool, // subpanel Kontrol/Rebinding di Pengaturan
    bind_sel: usize, // baris aksi terpilih (0..ACT_N, ACT_N=reset)
    bind_capture: bool, // menunggu tombol berikutnya
    bind_pending_mod: Option<KeyCode>, // modifier capture
    bind_reset_confirm: bool,
    bind_msg: String,
    delete_confirm: bool, // konfirmasi hapus save di Pengaturan
    fullscreen: bool, // desktop: F11 / Alt+Enter
    sfx_pending: Vec<usize>, // suara tertunda, digenerasi per frame
    amb_vol: [f32; AMB_LAYERS], // volume lapisan ambient saat ini
    amb_applied: [f32; AMB_LAYERS], // volume lapisan terakhir dikirim ke audio
    mus_vols: [f32; MUS_THEMES], // level tema kini (crossfade)
    mus_applied: [f32; MUS_THEMES], // volume tema terakhir dikirim
    mus_cur: usize, // tema target kini (MUS_*)
    mus_battle_hold: f32, // hysteresis tema tempur (detik)
    mus_stem_vol: f32, // level stem intensitas tempur kini
    mus_stem_applied: f32, // volume stem terakhir dikirim
    battle_intensity: f32, // intensitas terhaluskan 0..1
    animal_t: f32, // timer suara hewan ambient
    animal_last: i32, // jenis hewan terakhir (anti pengulangan)
    mon_voice_cd: f32, // cooldown suara monster anti-spam
    amb_duck: f32, // faktor ducking halus musik/ambient/hujan
    amb_target: [f32; AMB_LAYERS], // target volume per tempat/waktu
    amb_t: f32, // timer hitung ulang target ambient
    chatter_t: f32, // timer gumam warga dekat
    voice_cd: f32, // cooldown suara warga anti-spam ketukan panel
    clock_cache: Option<((i32, i32, i32, u8), String, f32)>, // baris jam+cuaca HUD
    weather_i: f32, // intensitas cuaca terhaluskan 0..1 (weather.rs)
    rain_vol: f32, // volume lapisan hujan kini
    rain_applied: f32, // volume hujan terakhir dikirim ke audio
    rain_target: f32, // target volume hujan per tempat/cuaca
    thunder_t: f32, // hitung mundur guntur sesudah kilat (<=0 diam)
    strike_seen: i64, // jendela petir terakhir yang sudah berguntur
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
    raw_dt: f32, // waktu nyata: ambient/ducking jalan saat overlay
    time: f32,
    s: f32,
    view_w: f32,
    // aspect layar NYATA (w/h): FOV horizontal 3D/chunk
    // cull/bintang/cam_on_screen; view_w HUD di-clamp
    // min 640 di jendela sempit dan melebihkan FOV itu
    aspect: f32,
    oy: f32,
    btns: [(f32, f32); 12],
    btn_r: [f32; 12],
    joy_home: Vec2,
    joy_r: f32,
    labels: [&'static str; 12],
    top_btns: [(f32, f32, f32, f32); 2], // [Peta, Pengaturan]
    compass: (f32, f32, f32, f32), // tombol kompas reset kamera
    held: [bool; 12],
    pressed: [bool; 12],
    joy: Vec2,
    advance: bool,
    tap_pos: Option<Vec2>, // ketukan/klik terbawah frame ini (strip crash)
    taps: Vec<Vec2>, // semua ketukan frame ini (UI judul/peta)
    near_door: Option<Building>, // bangunan yang pintunya dekat pemimpin
    parry_edge: bool,
    near_npc: Option<usize>,
    near_villager: Option<usize>, // warga aktif dalam jangkauan sapa
    near_resident: Option<Resident>, // penghuni interior dalam jangkauan
    near_upper: bool, // near_resident = penghuni lantai dua
    near_stair: bool, // dekat tangga lantai dua
    near_wardrobe: bool, // dekat lemari pakaian rumah
    near_water: bool,
    near_boat: bool, // perahu dalam jangkauan naik
    boat_landing: Option<Vec2>, // titik turun saat di perahu
    near_loot: Option<(i32, i32, u8)>, // cache POI belum diambil dekat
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

// spawn rencana partikel pedang cinematic dengan cap preset:
// partikel ECS lama tidak dibuang, rencana baru dipotong bila
// cap penuh (finisher di HP lemah tetap terbaca, tidak meledak).
fn spawn_sword_fx(world: &mut World, plan: Vec<SwordFxParticle>,
                  quality: u8) {
    spawn_sword_fx_limit(world, plan, quality, usize::MAX);
}
fn spawn_sword_fx_limit(world: &mut World,
        plan: Vec<SwordFxParticle>, quality: u8, limit: usize) {
    // cap khusus partikel pedang FX 3..7; ring/mage/tombak
    // tidak menghabiskan budget pedang (dan sebaliknya).
    let existing = world.tint.iter()
        .filter(|(_, t)| (FX_GATHER..=FX_IMPACT).contains(&t.fx))
        .count();
    let n = sword_fx_budget(existing, quality, plan.len())
        .min(limit);
    for i in sword_fx_stride(plan.len(), n) {
        let p = plan[i];
        world.spawn_particle_fx(p.pos, p.vel, p.life,
            Color::new(p.color.0, p.color.1, p.color.2, p.color.3),
            p.fx, Vec2::ZERO);
    }
}
/// Bagi rata sisa budget partikel FX melintas seluruh target kena melee dalam satu scan `world.tint`.
fn spawn_melee_impact_fx(world: &mut World, hits: &[Vec2], quality: u8,
        mut make: impl FnMut(Vec2) -> Vec<SwordFxParticle>) {
    if hits.is_empty() { return; }
    let existing = world.tint.iter()
        .filter(|(_, t)| (FX_GATHER..=FX_IMPACT).contains(&t.fx))
        .count();
    let mut rem = sword_fx_cap(quality).saturating_sub(existing);
    for (hi, &hp) in hits.iter().enumerate() {
        let left = hits.len() - hi;
        let plan = make(hp);
        let n = plan.len().min(rem / left.max(1));
        for i in sword_fx_stride(plan.len(), n) {
            let p = plan[i];
            world.spawn_particle_fx(p.pos, p.vel, p.life,
                Color::new(p.color.0, p.color.1, p.color.2, p.color.3),
                p.fx, Vec2::ZERO);
        }
        rem = rem.saturating_sub(n);
    }
}

// satu hit ke musuh: damage + flash + aggro + knockback, dipakai
// skill pedang/tombak/petir, melee, dan proyektil. Perbedaan per
// situs hanya parameter: kb = (biasa, brute), stagger = petir
// membatalkan ancang-ancang. Slow elemen lewat apply_element_effect.
fn hit_enemy(w: &mut World, e: Entity, dmg: i32, dir: Vec2,
             kb: (f32, f32), stagger: bool) {
    // monster yang mati oleh parry di loop AI frame lalu belum
    // disapu: pukulan berikutnya tidak boleh mengenai mayatnya
    if w.health.get_or_default(e).hp <= 0 { return; }
    w.health.with_mut(e, |v| v.hp -= dmg);
    w.feedback.with_mut(e, |fb| fb.flash = 0.15);
    let epos = w.pos_of(e);
    w.ai.with_mut(e, |a| {
        if stagger && a.state == SlimeState::Windup {
            a.state = SlimeState::Chase;
            a.state_t = 0.0;
            a.atk_cd = a.atk_cd.max(1.2);
        } else if matches!(a.state, SlimeState::Wander | SlimeState::Alert) {
            a.state = SlimeState::Chase; // diserang = aggro
            a.state_t = 0.0;
            // cari ke arah datangnya serangan, bukan tahu
            // posisi pemain persis di balik dinding
            a.search_t = 2.6;
            if dir.length_squared() > 0.01 {
                a.last_known = epos - dir.normalize_or_zero() * 180.0;
            }
        }
    });
    let brute = w.brute.get_or_default(e).0;
    w.vel.with_mut(e, |v| v.0 += dir * if brute { kb.1 } else { kb.0 });
}


// efek elemen mage ke musuh (orb/skill/rantai/burst satu
// tempat): Api burn, Air/Petir/Tanah slow+root dari tabel
// mage_slow, diskala kelemahan (tahan = separuh) dan tier skill.
// Refresh mengambil yang lebih lama, tanpa stack.
fn apply_element_effect(w: &mut World, e: Entity, element: u8,
                        mult: f32, twohand: bool,
                        allow_root: bool) {
    // mult = mage_effect_total(resist, tier); dua tangan
    // x1,25 sekali di durations untuk burn/slow/root
    let (burn, slow, root) =
        mage_effect_durations(element, mult, twohand);
    let pow = mage_slow(element).1;
    let boss = mage_is_boss(w.monster.get_or_default(e).kind);
    w.feedback.with_mut(e, |fb| {
        if element_clamp(element) == 0 {
            // bara mage di field ember_*: burn panah tidak
            // diperpanjang/dipercepat, dan sebaliknya
            let (t, acc) = burn_apply(fb.ember_t, fb.ember_acc,
                burn);
            fb.ember_t = t; fb.ember_acc = acc;
        }
        if slow > 0.0 {
            fb.slow = slow_apply(fb.slow, slow, pow);
        }
        // root hanya orb utama/skill (allow_root), diminishing
        // + imun + resist boss: tidak bisa root-lock permanen
        if root > 0.0 && allow_root {
            let (r, immune, chain, chain_t) = mage_root_apply(
                root, boss, fb.root_immune_t,
                fb.root_chain, fb.root_chain_t);
            if r > 0.0 { fb.root_t = fb.root_t.max(r); }
            fb.root_immune_t = immune;
            fb.root_chain = chain; fb.root_chain_t = chain_t;
        }
    });
}
// efek elemen mage ke NPC/bandit: sama seperti monster (burn/
// slow/root diminishing/stagger ancang), tanpa kelemahan jenis
// was_windup ditangkap pemanggil SEBELUM hurt_npc: hurt menimpa
// state ancang (6) jadi kejar (5)/kabur (2), cek sesudahnya mati
// bersihkan status tempur NPC (burn/bara/slow/root/imun/chain/
// flash): masuk interior + reset jadwal + LOD jauh memakai ini
fn clear_npc_status(v: &mut Villager) {
    v.burn_t = 0.0; v.burn_acc = 0.0;
    v.ember_t = 0.0; v.ember_acc = 0.0;
    v.slow = SLOW_NONE; v.root_t = 0.0;
    v.root_immune_t = 0.0; v.root_chain = 0;
    v.root_chain_t = 0.0; v.flash = 0.0;
}
// LOD jauh (>95 tile): NPC tidak disimulasikan, jadi status
// tempurnya dibersihkan sekalian -- tanpa ini NPC damai
// ber-bara/slow/root membeku utuh dan status basi itu lanjut
// lagi saat pemain kembali (reset jadwal/fase belum tentu
// jalan). Tepat 95 tile masih disimulasikan normal.
// berteduh selesai/dibersihkan: target+kerja kembali jadwal
// (bandit ke sergapan), bukan tertinggal di titik berteduh;
// state damai jalan lagi, state kabur/tempur tidak diganggu
fn npc_restore_schedule(v: &mut Villager, pois: &[Poi]) {
    v.sheltering = false;
    v.target = npc_schedule_target(v.bandit, v.ambush,
        activity_target(pois, v.node, v.home, v.activity,
                        v.pick));
    v.work = if v.bandit { 7 } else { work_for(v.activity) };
    v.best_dist = f32::INFINITY; v.stuck_t = 0.0;
    if v.state <= 1 { v.state = 0; }
}
fn npc_far_lod_step(v: &mut Villager, dist: f32,
        pois: &[Poi]) -> bool {
    if dist <= NPC_FAR_RESET_DIST { return false; }
    v.moving = false;
    // teleport/mati/pemain pergi jauh: berteduh basi
    // dibersihkan + jadwal dipulihkan (shelter_cd
    // dipertahankan, tidak ikut direset; aggro_cd
    // dibersihkan: kembali dari jauh = aggro segar)
    if v.sheltering { npc_restore_schedule(v, pois); }
    v.aggro_cd = 0.0;
    clear_npc_status(v);
    true
}
fn apply_npc_element(v: &mut Villager, element: u8,
                     mult: f32, twohand: bool,
                     allow_root: bool, was_windup: bool) {
    let (burn, slow, root) =
        mage_effect_durations(element, mult, twohand);
    let pow = mage_slow(element).1;
    match element_clamp(element) {
        0 => {
            let (t, acc) = burn_apply(v.ember_t, v.ember_acc,
                burn);
            v.ember_t = t; v.ember_acc = acc;
        }
        2 => { (v.state, v.timer) =
            npc_petir_stagger(was_windup, v.state, v.timer); }
        _ => {}
    }
    if slow > 0.0 {
        v.slow = slow_apply(v.slow, slow, pow);
    }
    if root > 0.0 && allow_root {
        let (r, immune, chain, chain_t) = mage_root_apply(
            root, false, v.root_immune_t, v.root_chain,
            v.root_chain_t);
        if r > 0.0 { v.root_t = v.root_t.max(r); }
        v.root_immune_t = immune;
        v.root_chain = chain; v.root_chain_t = chain_t;
    }
}

// tujuan tile aktivitas warga dari POI desa yang sama (fallback
// berjenjang supaya tidak pernah kosong/soft-lock): kind desa ->
// pasar desa -> rumah. TIDAK fallback POI hub/desa lain: nelayan
// desa tanpa kolam tidak boleh teleport ke kolam kampus tiap pagi.
fn activity_target(pois: &[Poi], node: usize, home: (i32, i32),
                   act: Activity, pick: usize) -> Vec2 {
    let kind = match act {
        Activity::Market => Some(POI_MARKET),
        Activity::Mosque => Some(POI_MOSQUE),
        Activity::Fields => Some(POI_FIELDS),
        Activity::Campus => Some(POI_CAMPUS),
        Activity::Pond => Some(POI_POND),
        Activity::Shop => Some(POI_SHOP),
        Activity::Plaza => Some(POI_PLAZA),
        Activity::Home => None,
    };
    let tile = kind.and_then(|k| {
        pois.iter().find(|p| p.kind == k && p.node == node)
            .or_else(|| pois.iter().find(|p| p.kind == POI_MARKET
                                         && p.node == node))
            .map(|p| p.tile)
    }).unwrap_or(home);
    // sebar di sekitar titik kumpul supaya tidak menumpuk satu tile
    let ang = (pick % 360) as f32 * 0.01745;
    let rad = 34.0 + (pick % 5) as f32 * 26.0;
    let c = vec2(tile.0 as f32 * T + 16.0, tile.1 as f32 * T + 16.0);
    let pos = c + vec2(ang.cos(), ang.sin()) * rad;
    if blocked(pos) { c } else { pos }
}
// pose kerja voxel per aktivitas (render3d PersonPose.work)
fn work_for(act: Activity) -> u8 {
    match act {
        Activity::Fields => 1, Activity::Pond => 2,
        Activity::Shop | Activity::Market => 3,
        Activity::Campus => 4, Activity::Mosque => 6,
        Activity::Plaza | Activity::Home => 6,
    }
}
// bangun warga aktif dari data deterministik pcg: posisi awal di
// tujuan jadwal jam sekarang, mood awal dari reputasi desa.
// jadwal menurut umur: anak bermain di alun-alun/pasar siang-
// petang, lansia duduk masjid/plaza pagi-petang, malam semua
// pulang (game-ai: FSM sama, tujuan beda per kelompok umur)
fn activity_age(role: usize, age: u8, phase: Phase, pick: usize)
    -> Activity {
    use Activity::*;
    match (age, phase) {
        (_, Phase::Night) => Home,
        (1, Phase::Dawn) => Market,
        (1, Phase::Midday) => Home,
        (1, _) => if pick % 2 == 0 { Plaza } else { Market },
        (2, Phase::Midday) => Home,
        (2, Phase::Dawn) => Mosque,
        (2, _) => if pick % 2 == 0 { Plaza } else { Mosque },
        _ => activity_for(role, phase, pick),
    }
}
fn make_villagers(seed: u64, shops: &[Building], pois: &[Poi],
                  clock: f32, rep: &[i32]) -> Vec<Villager> {
    let phase = phase_of(clock);
    let mut out: Vec<Villager> =
        with_world(|w| villagers(seed, w, shops)).iter().map(|v| {
        let act = activity_age(v.role, v.age, phase, v.pick);
        let pos = activity_target(pois, v.node, v.home, act, v.pick);
        let r = rep.get(v.node).copied().unwrap_or(0);
        Villager {
            pos, dir: vec2(0.0, 1.0), walk: (v.pick % 60) as f32 * 0.1,
            moving: false, home: v.home, node: v.node,
            role: v.role % RESIDENT_ROLES.len(),
            name: v.name % RESIDENT_NAMES.len(),
            variant: v.variant % 6, pick: v.pick,
            age: v.age,
            target: pos, activity: act, phase, ambush: pos, state: 1,
            timer: 6.0 + (v.pick % 14) as f32,
            mood: if r >= 8 { 1 } else if r <= -8 { -2 } else { 0 },
            work: work_for(act), talk: false,
            greet_day: -1, help_day: -1, hp: 6, max_hp: 6,
            provoke: 0, bandit: false, flash: 0.0, hop: 0.0, burn_t: 0.0, burn_acc: 0.0, ember_t: 0.0, ember_acc: 0.0, volley_hit: 0, volley_fx: 0,
                slow: SLOW_NONE, root_t: 0.0, root_immune_t: 0.0, root_chain: 0, root_chain_t: 0.0,
            best_dist: f32::INFINITY, stuck_t: 0.0, aggro_cd: 0.0,
            sheltering: false, shelter_t: 0.0, shelter_cd: 0.0,
            yield_t: 0.0, retreat_used: false,
            retreat_pending: false, lod_acc: 0.0,
        }
        }).collect();
    // bandit/pencuri di alam liar: satu per node desa, ~55-80 m
    // dari pusat desa di titik bebas deterministik. Ditambah di
    // AKHIR daftar supaya indeks sosial warga tidak bergeser.
    // Hostile sejak awal (state kejar saat pemain dekat), tidak
    // bisa disapa, kalah = kabur lalu menyerah (tidak mati).
    let nodes = with_world(|w| w.nodes.clone());
    for (i, &(nx, ny, _)) in nodes.iter().enumerate() {
        let mut pos = None;
        for k in 0..24 {
            let ang = ((seed >> (k % 8)) as f32 + i as f32 * 2.4
                + k as f32 * 0.9) % std::f32::consts::TAU;
            let rad = (58.0 + (k % 5) as f32 * 6.0) * T;
            let c = vec2(nx as f32 * T, ny as f32 * T)
                + vec2(ang.cos(), ang.sin()) * rad;
            if !blocked(c) && !is_water((c.x / T) as i32,
                                       (c.y / T) as i32) {
                pos = Some(c); break;
            }
        }
        if let Some(pos) = pos {
            out.push(Villager {
                pos, dir: vec2(0.0, 1.0), walk: i as f32,
                moving: false, home: (nx, ny), node: i + 1,
                role: 0, name: i % 16, variant: 5, pick: 900 + i,
                age: 0, target: pos, activity: Activity::Plaza, ambush: pos,
                phase, state: 1, timer: 8.0, mood: -3, work: 7,
                talk: false, greet_day: -1, help_day: -1,
                hp: 8, max_hp: 8, provoke: 9, bandit: true,
                flash: 0.0, hop: 0.0, burn_t: 0.0, burn_acc: 0.0, ember_t: 0.0, ember_acc: 0.0, volley_hit: 0, volley_fx: 0,
                slow: SLOW_NONE, root_t: 0.0, root_immune_t: 0.0, root_chain: 0, root_chain_t: 0.0,
                best_dist: f32::INFINITY, stuck_t: 0.0,
                aggro_cd: 0.0, sheltering: false, shelter_t: 0.0,
                shelter_cd: 0.0, yield_t: 0.0,
                retreat_used: false, retreat_pending: false, lod_acc: 0.0,
            });
        }
    }
    out
}

impl Game {
    fn new() -> Game {
        crate::audio_backend::clear_voices();
        let edits: HashSet<(i32, i32)> = HashSet::new(); // tile lubang galian
        // dua karakter: posisi, arah hadap, fase jalan; leader yang dikendalikan
        let hero_pos = [spawn_pos(), spawn_pos() - vec2(42.0, 0.0)];
        let hero_dir = [vec2(0.0, 1.0), vec2(0.0, 1.0)];
        let hero_walk = [0.0f32, 0.0];
        let leader = 0usize;
        let vel = vec2(0.0, 0.0);
        let trail: VecDeque<Vec2> = VecDeque::new();
        let follower_speed = 0.0f32;
        // view_w nyata layar awal (rumus begin_frame):
        // snap fokus pertama tidak memakai VIEW_W tetap
        let last_view_w = {
            let sc = (screen_height() / VIEW_H)
                .min(screen_width() / 640.0);
            if sc > 0.0 { screen_width() / sc } else { VIEW_W }
        };
        let cam = hero_pos[0] - vec2(last_view_w, VIEW_H) / 2.0;
        let joy_id: Option<u64> = None;
        let (joy_origin, joy_pos) = (vec2(0.0, 0.0), vec2(0.0, 0.0));

        let state = State::Splash; // splash pixel dulu, judul sesudahnya
        let weapon = 0usize;
        let (hp, invuln) = (max_hp(1), 0.0f32);
        let (kills, bahan, ikan, koin) = (0i32, 0i32, 0i32, KOIN_AWAL);
        let fish_state = FishState::Idle;
        let (fish_t, bobber) = (0.0f32, vec2(0.0, 0.0));
        let (talk_npc, talk_line) = (0usize, 0usize);
        let (spawn_timer, cooldown, slash, atk_buf) = (1.0f32, 0.0f32, 0.0f32, 0.0f32);
        let (banner, banner_timer) = (String::new(), 0.0f32);
        let (banner_prio, banner_queue) = (BANNER_NORMAL, VecDeque::new());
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
        // layout kidal + ukuran tombol: ditimpa save bila ada
        let (mirror, btn_scale) = (false, 1.0f32); // ditimpa save di bawah
        let (cam_sens, cam_invert) = (1.0f32, false);
        let cam_mode = CAM_MODE_TPS_R;
        // parry + counter; skill
        let follower_vel = vec2(0.0, 0.0);
        let anim_speed = [0.0f32; 2];
        let (hurt_t, hurt) = ([0.0f32; 2], [vec2(0.0, 0.0); 2]);
        let (parry_t, parry_cd, counter_t) = (0.0f32, 0.0f32, 0.0f32);
        let (parry_fx_t, counter_swing) = (0.0f32, false);
        // block semua kombinasi (tahan Parry) + combo pedang 3 hit;
        // stamina + guard break (transien)
        let (block_armed, blocking, block_hit, block_brute) = (false, false, false, false);
        let prev_parry_held = false; // tepi naik tombol Parry (geser jempol masuk)
        let (block_held_t, block_recover) = (0.0f32, 0.0f32);
        let (stamina, stamina_idle, guard_break_t) =
            (STAMINA_MAX, STAMINA_DELAY, 0.0f32);
        let (combo_step, swing_step) = (0u8, 0u8);
        let (combo_t, slash_dur) = (0.0f32, 0.16f32);
        let cue_cd = 0.0f32; // throttle denting penanda parry antar musuh
        let contact_cue_cd = 0.0f32; // throttle peringatan kontak antar musuh
        let skill_cd = [0.0f32; 3];
        let skill_buf = 0.0f32; // buffer tekan Skill (termasuk saat block)
        let (rage_t, rage_cd) = (0.0f32, 0.0f32);
        let (sword_buff_t, sword_skill_cd, skill2_buf) =
            ([0.0f32; 2], [0.0f32; 2], 0.0f32);
        let skill_t = 0.0f32; // pose skill khas per senjata (visual)
        let bow_draw_t = 0.0f32; // tarikan tali panah (tahan Serang, lepas tembak)
        let (dash_t, dash_cd, dash_buf, dash_ghost_t) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let dash_dir = vec2(0.0, 1.0);
        let dash_ghosts: Vec<(Vec2, usize, Vec2, f32)> = Vec::new();
        let sounds = load_sfx();
        let sprites = SpriteAtlas::new();
        let tex = TexAtlas::new();
        // save dimuat sebelum musik mulai: mute/volume tersimpan
        // berlaku sejak layar judul, bukan sesudah masuk Play
        let saved = save_path().and_then(|p| save_read(&p));
        let mus_vol = if saved.as_ref().map_or(false, |d| d.muted) {
            0.0
        } else {
            let vol = saved.as_ref().map_or([1.0f32; 4], |d| d.vol);
            theme_vol(MUS_TITLE)
                * bus_gain(vol[BUS_MASTER]) * bus_gain(vol[BUS_MUSIC])
        };
        if let Some(Some(amb)) = sounds.get(SND_MUS_TITLE) {
            play_sound(amb, PlaySoundParams {
                looped: true, volume: mus_vol });
        }
        // lapisan ambient tempat/waktu: loop dari awal volume 0,
        // dinaikkan/diturunkan halus oleh update_ambient (ducking)
        for i in SND_AMB_DAY..=SND_AMB_FALLS {
            if let Some(Some(layer)) = sounds.get(i) {
                play_sound(layer, PlaySoundParams { looped: true, volume: 0.0 });
            }
        }
        // SAVE PROGRES BARU: muat save grinding bila ada (judul
        // menampilkan Lanjut Lv/seed); pengaturan dari save
        // langsung berlaku. Dunia awal = seed save/bawaan.
        let seed = pcg_init(
            saved.as_ref().map_or(DEFAULT_SEED, |d| d.seed));
        let visited = 1u32;
        let quest: Option<SideQuest> = None;
        let quest_cds: Vec<((i32, i32), f32)> = Vec::new();
        let restock_t = RESTOCK_SECS;
        let (outfit_sel, outfit_owned) = ([0usize; 2], [1u8; 2]);
        let (tool_owned_m, tool_equipped) = (0u8, 0usize);
        let vol = saved.as_ref().map_or([1.0f32; 4], |d| d.vol);
        let muted = saved.as_ref().map_or(false, |d| d.muted);
        let clock = CLOCK_START;
        let boat = boat_spawn(seed);
        let wrap_cache: Option<((bool, usize, usize, usize, usize, i32, i32), Vec<String>)> = None;

        let shops = with_world(|w| shop_buildings(w));
        let stocks: Vec<ShopStock> = shops.iter()
            .map(|b| initial_stock(seed, b.x, b.y)).collect();
        // lokasi aktif + warga + reputasi sejajar node dunia ini
        let pois = with_world(|w| pois(w, &shops));
        let n_nodes = with_world(|w| w.nodes.len());
        let rep = vec![0i32; n_nodes + 1];
        let villagers = make_villagers(seed, &shops, &pois, clock, &rep);
        let bindings = saved.as_ref()
            .map_or(Bindings::default(), |d| d.keys);
        let (mirror, btn_scale, perf_on, cam_sens, cam_invert,
             quality, cam_mode) = match &saved {
            Some(d) => (d.mirror, d.btn_scale, d.perf_on,
                        d.cam_sens, d.cam_invert, d.quality,
                        cam_mode_clamp(d.cam_mode)),
            None => (mirror, btn_scale, false, cam_sens,
                     cam_invert, quality_default(DESKTOP),
                     cam_mode),
        };
        Game { world: TileWorld { edits, seed, visited, interior: None, shops, stocks, restock_t, escort: None, resident: None, resident_up: None, door_grace: 0.0, villagers, pois, clock, rep, boat, sim_frame: 0 }, player: Player { hero_pos, hero_dir, hero_walk, leader, vel, trail, follower_speed, follower_vel, cam, cam_yaw: 0.0, cam_pitch: cam_pitch_default(cam_mode), cam_yaw_s: 0.0, cam_pitch_s: cam_pitch_default(cam_mode), cam_dist_s: cam_effective_mode(0.0, cam_pitch_default(cam_mode), false, cam_mode).2, cam_pitch_eff: cam_pitch_default(cam_mode), last_view_w, orbit_id: None, orbit_last: vec2(0.0, 0.0), orbit2_id: None, orbit2_last: vec2(0.0, 0.0), mouse_orbit: None, mouse_last: vec2(0.0, 0.0), mouse_dragging: false, joy_id, joy_origin, joy_pos, anim_speed, hurt_t, hurt, jump_z: [0.0; 2], jump_v: [0.0; 2], jump_buf: 0.0, land_t: [0.0; 2], turn_lean: [0.0; 2], turn_prev: hero_dir }, progress: Progress { state, weapon, hp, invuln, kills, level: 1, xp: 0, inti: 0, weapon_up: [0; 4], boss_cd: 0.0, ponggo_cd: 0.0, golem_kills: 0, ponggo_kills: 0, save_t: 0.0, fear_t: 0.0, saved, title_confirm: false, popups: Vec::new(), bahan, ikan, koin, fish_state, fish_t, bobber, talk_npc, talk_line, talk_text: Vec::new(), talk_name: String::new(), quest, quest_cds, loot_claimed: Vec::new(), talk_action: TalkAction::None, outfit_sel, outfit_owned, tool_owned: tool_owned_m, tool_equipped, title_seed: seed, keypad: None, splash_t: 0.0, splash_sting: 0 }, entities: Entities { world: World::new(), spawn_timer }, combat: Combat { cooldown, slash, slash_dur, atk_buf, banner, banner_timer, banner_prio, banner_queue, trauma, hit_stop, atk_gate, cue_cd, contact_cue_cd, lock_monster: None, lock_villager: None, lock_pos: None, lock_boss: false, lock_los_t: 0.0, lock_flick: 0.0, melee_hit_t: 0.0, melee_dir: vec2(0.0, 1.0), melee_bonus: 0, melee_weapon: 0, melee_step: 0, melee_thrust: false, melee_twohand: false, melee_spear_mode: 0, input_dir: vec2(0.0, 0.0), variant: 0, melee_variant: 0, bow_variant: 0, mage_variant: 0, fov_kick_t: 0.0, fov_kick_deg: 0.0 }, companion: Companion { comp_cd, cmd_cd, comp_atk, volley, volley_t, callout, callout_t, callout_cd, low_hp_warned, dash_t: comp_dash_t, dash_cd: comp_dash_cd, dash_dir: comp_dash_dir, dash_ghost_t: comp_dash_ghost_t, target_id: u64::MAX, behind_off: vec2(0.0, 0.0) }, guard: Guard { parry_t, parry_cd, counter_t, parry_fx_t, counter_swing, block_armed, blocking, block_hit, block_brute, prev_parry_held, block_held_t, block_recover, stamina, stamina_idle, guard_break_t, combo_step, swing_step, combo_t, skill_cd, sword_buff_t, sword_skill_cd, rage_t, rage_cd, spear_dash: false, spear_dash_dmg: 0, spear_dash_hit: Vec::new(), spear_dash_npc: Vec::new(), skill_buf, skill2_buf, skill_t, bow_draw_t, bow_fire_t: 0.0, bow_gap_t: 0.0, bow_gap_max: 1.0, bow_volley_seq: 0, bow_roll_t: 0.0, bow_roll_armed: false, bow_rolling: false, bow_class: 0, mage_element: 0, mage_switch_cd: 0.0,
            mage_heal_cd: 0.0, mage_skill_cd: [0.0; 5],
            mage_cast_t: 0.0, mage_cast_dur: 0.0,
            mage_cast_kind: MAGE_CAST_NONE, mage_cast_element: 0,
            mage_cast_step: 0, mage_cast_bonus: 0,
            mage_cast_counter: false, mage_cast_twohand: false,
            mage_cast_rolling: false, mage_cast_released: false,
            mage_cast_dir: vec2(0.0, 1.0), mage_roll_t: 0.0,
            mage_roll_armed: false,
            rel_popup_cd: 0.0,
            cahaya_heal_cd: 0.0, tanah_volley: 0, heal_buf: 0.0, dash_t, dash_cd, dash_buf, dash_dir, dash_ghost_t, dash_ghosts, twohand: false, twohand_t: 0.0, twohand_blend: 0.0, thrust: false, block_stun_t: 0.0, stamina_flash_t: 0.0, anti_tap_t: -9.0, anti_pending: false, twohand_buf: 0.0, guard_queue: false }, settings: Settings { mirror, btn_scale, cam_sens, cam_invert, cam_mode, sounds, sprites, tex, wrap_cache, hud_cache: None, chip_cache: None, panic_note, map_open: false, panel_guard: false, map_confirm: None, map_confirm_tile: None, map_msg: String::new(), shop_open: false, shop_confirm: None, shop_msg: String::new(), social_open: None, social_msg: String::new(), social_lines: Vec::new(), minimap_tex: None, render3d: Render3d::new(),
            perf_on, quality, perf_sub: [0.0; 5],
            perf_ms: 16.7, perf_t: 0.0,
            perf_samples: VecDeque::new(),
            vol, muted, sound_open: false, sound_dirty: false,
            settings_open: false,
            bag_open: false, bag_msg: String::new(), sound_sel: 0,
            menu_sel: 0, map_sel: 0, help_open: false, delete_confirm: false,
            bindings, pad: PadState::default(),
            pad_reader: PadReader::new(), pad_edge: 0,
            pad_down: 0, pad_nav_prev: [false; 4],
            nav_repeat: NavRepeat::default(),
            nav_edge: [false; 4],
            pad_active: false, bind_open: false, bind_sel: 0,
            bind_capture: false, bind_pending_mod: None,
            bind_reset_confirm: false, bind_msg: String::new(),
            fullscreen: false,
            sfx_pending: sfx_deferred(),
            amb_vol: [0.0; AMB_LAYERS], amb_applied: [0.0; AMB_LAYERS],
            mus_vols: [theme_vol(MUS_TITLE), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            mus_applied: [-1.0; MUS_THEMES], mus_cur: MUS_TITLE,
            mus_battle_hold: 0.0, mus_stem_vol: 0.0,
            mus_stem_applied: -1.0, battle_intensity: 0.0,
            animal_t: 3.0, animal_last: -1,
            mon_voice_cd: 0.0, amb_duck: 1.0,
            amb_target: [0.0; AMB_LAYERS], amb_t: 0.0,
            chatter_t: 4.0, voice_cd: 0.0, clock_cache: None,
            weather_i: weather_target(seed, CLOCK_START,
                                      BI_KAMPUS as usize),
            rain_vol: 0.0, rain_applied: -1.0, rain_target: 0.0,
            thunder_t: 0.0, strike_seen: i64::MIN } }
    }

    // gain efektif bus: mute master mengalahkan semua slider,
    // ducking ambient terpisah (update_ambient) supaya slider
    // musik pemain tidak tertimpa (audio-design)
    fn bus_level(&self, bus: usize) -> f32 {
        if self.settings.muted { 0.0 }
        else { bus_gain(self.settings.vol[BUS_MASTER])
            * bus_gain(self.settings.vol[bus]) }
    }
    fn play_sfx(&self, i: usize, vol: f32) {
        // echo ruang interior/masjid/puncak dipilih per take
        // pitch di audio::play_sfx (anti-repeat tetap hidup)
        let leader = self.player.hero_pos[self.player.leader];
        let bi = biome((leader.x / T) as i32,
                       (leader.y / T) as i32) as u8;
        play_sfx(&self.settings.sounds, i,
                 vol * self.bus_level(sfx_bus(i)),
                 self.world.interior.is_some(), bi);
    }
    fn play_sfx_at(&self, i: usize, vol: f32, rel: Vec2) {
                play_sfx_at(&self.settings.sounds, i,
                   vol * self.bus_level(sfx_bus(i)), rel);
    }
    fn play_voice(&self, kind: usize, variant: usize, vol: f32, rel: Vec2) {
                // pan dari kanan kamera orbit (rel.dot(
                // cam_right2(cam_yaw_s))), bukan timur dunia:
                // menatap selatan membalik kiri/kanan suara
                play_voice(&self.settings.sounds, kind, variant,
                   vol * self.bus_level(BUS_VOICE),
                   cam_rel(rel, self.player.cam_yaw_s));
    }
    // generasi suara tertunda: 1 per frame sesudah judul
    // tampil, startup tidak menunggu 36 suara warga + 4 lapisan.
    // Lapisan yang baru siap langsung loop di volume target kini.
    fn load_pending_sfx(&mut self) {
        // generasi tema/voice tertunda bisa hitch puluhan ms di
        // HP: jangan di frame dash (dash beruntun terasa freeze),
        // antrean lanjut frame berikutnya sesudah dash selesai
        if self.guard.dash_t > 0.0 || self.companion.dash_t > 0.0 {
            return;
        }
        for _ in 0..1 {
            if self.settings.sfx_pending.is_empty() { break; }
            let i = self.settings.sfx_pending.remove(0);
            if let Some(slot) = self.settings.sounds.get_mut(i) {
                *slot = load_one_sfx(i);
            }
            if (SND_AMB_WATER..=SND_AMB_FALLS).contains(&i) {
                if let Some(Some(layer)) = self.settings.sounds.get(i) {
                    play_sound(layer, PlaySoundParams {
                        looped: true,
                        volume: self.settings.amb_applied[i - SND_AMB_DAY] });
                }
            }
            if i == SND_AMB_RAIN {
                if let Some(Some(layer)) = self.settings.sounds.get(i) {
                    play_sound(layer, PlaySoundParams { looped: true,
                        volume: self.settings.rain_applied.max(0.0) });
                }
            }
            if (SND_MUS_VILLAGE..=SND_MUS_BOSS).contains(&i) {
                if let Some(Some(theme)) = self.settings.sounds.get(i) {
                    play_sound(theme, PlaySoundParams {
                        looped: true, volume: 0.0 });
                }
            }
            if i == SND_BATTLE_STEM {
                // stem + tema tempur dimulai ulang bersama supaya
                // sample-aligned (audio-design: stem jangan drift);
                // volume tema kini dipertahankan lewat mus_applied
                let battle = SND_MUS_TITLE + MUS_BATTLE;
                if let (Some(Some(base)), Some(Some(stem))) = (
                    self.settings.sounds.get(battle),
                    self.settings.sounds.get(i)) {
                    stop_sound(base);
                    stop_sound(stem);
                    play_sound(base, PlaySoundParams { looped: true,
                        volume: self.settings.mus_applied[MUS_BATTLE]
                            .max(0.0) });
                    play_sound(stem, PlaySoundParams { looped: true,
                        volume: 0.0 });
                    self.settings.mus_stem_applied = 0.0;
                }
            }
        }
    }

    // batalkan tarikan panah tanpa menembak (dash/skill/switch/dialog/
    // kalah/pill): atk_gate membuat tombol Serang yang masih ditahan
    // tidak memulai tarikan baru sampai dilepas + ditekan lagi.
    fn cancel_bow_draw(&mut self) {
        self.guard.bow_roll_t = 0.0;
        self.guard.bow_roll_armed = false;
        self.guard.bow_rolling = false;
        if self.guard.bow_draw_t > 0.0 {
            // derit tarikan berhenti bersama aksinya
            if let Some(Some(snd)) = self.settings.sounds
                .get(SND_BOW_DRAW) { stop_sound(snd); }
            self.guard.bow_draw_t = 0.0;
            self.combat.atk_gate = true;
        }
    }

    fn current_variant(&self, rolling: bool) -> u8 {
        // relatif kamera TPS: W/joystick atas = maju,
        // S = mundur, A/D = strafe; lock-on kamera di
        // belakang hero jadi sama dengan relatif target.
        // Hadap badan tidak dipakai (badan berputar ikut
        // gerak tanpa lock, varian jadi terbalik).
        let facing = cam_forward2(self.player.cam_yaw_s);
        directional_variant(self.combat.input_dir, facing,
            rolling || self.guard.dash_t > 0.0
                || self.guard.dash_cd > 0.40,
            self.player.jump_z[self.player.leader] > 0.05)
    }
    fn spawn_variant_fx(&mut self, weapon: usize, v: u8,
                        dir: Vec2) {
        self.combat.variant = v;
        if v == VAR_NEUTRAL { return; }
        let c = self.player.hero_pos[self.player.leader]
            - vec2(0.0, 14.0);
        spawn_sword_fx(&mut self.entities.world,
            variant_fx_plan(weapon, v, c, dir,
                self.settings.quality),
            self.settings.quality);
        self.combat.fov_kick_t = SWORD_FOV_KICK_T;
        self.combat.fov_kick_deg = self.combat.fov_kick_deg
            .max(1.0 + variant_mods(v).fov);
    }
    // Rolling Shot: seed tarikan setengah + stamina ekstra
    // + partikel busur cinematic; jeda anti-spam tidak disentuh
    fn start_rolling_shot(&mut self) {
        let bc = bow_class_data(self.guard.bow_class);
        self.guard.bow_draw_t = bc.seed;
        self.guard.bow_rolling = true;
        self.combat.bow_variant = VAR_ROLL;
        self.guard.bow_roll_t = 0.0;
        self.guard.bow_roll_armed = false;
        self.combat.atk_buf = 0.0;
        self.spend_stamina(bc.roll_stamina);
        self.play_sfx(SND_BOW_DRAW, 0.9);
        let c = self.player.hero_pos[self.player.leader]
            - vec2(0.0, 14.0);
        let dir = self.combat.lock_pos.map_or(
            self.player.hero_dir[self.player.leader],
            |lp| lock_facing(c, lp,
                self.player.hero_dir[self.player.leader]));
        self.player.hero_dir[self.player.leader] = dir;
        let col = Color::new(0.55, 0.95, 1.0, 1.0);
        for k in 0..14 {
            let a = dir.y.atan2(dir.x)
                + (k as f32 - 6.5) * 0.11;
            self.entities.world.spawn_particle(
                c + vec2(a.cos(), a.sin()) * 26.0,
                vec2(a.cos(), a.sin()) * 190.0
                    + vec2(0.0, -40.0), 0.32, col);
        }
    }

    // progres cast mage 0..1; -1 = tidak cast
    fn mage_cast_progress(&self) -> f32 {
        if self.guard.mage_cast_kind == MAGE_CAST_NONE {
            -1.0
        } else {
            mage_cast_progress(self.guard.mage_cast_t,
                               self.guard.mage_cast_dur)
        }
    }
    // komitmen cast: sebelum 82% tidak bisa block/dash/
    // lompat/serang/skill/Tas/ganti karakter
    fn mage_cast_locked(&self) -> bool {
        self.guard.mage_cast_kind != MAGE_CAST_NONE
            && !mage_cast_cancel_ready(self.mage_cast_progress())
    }
    // panel/konteks/lompat/Tas: ditolak sebelum 82% cast,
    // sesudahnya aksi itu membatalkan recovery cast
    fn mage_action_allowed(&self) -> bool {
        mage_cast_action_allowed(self.guard.mage_cast_kind,
                                 self.mage_cast_progress())
    }
    fn mage_release_ready(&self, kind: u8) -> bool {
        self.guard.mage_cast_kind == kind
            && self.guard.mage_cast_released
    }
    fn clear_mage_cast(&mut self) {
        self.guard.mage_cast_t = 0.0;
        self.guard.mage_cast_dur = 0.0;
        self.guard.mage_cast_kind = MAGE_CAST_NONE;
        self.guard.mage_cast_released = false;
        self.guard.mage_cast_rolling = false;
        self.guard.mage_roll_t = 0.0;
        self.guard.mage_roll_armed = false;
    }
    // mulai cast catalyst: FP/stamina dikuras di muka,
    // efek baru keluar di release (tick_mage_cast).
    // Kembali exhausted (FP menyentuh 0).
    fn start_mage_cast(&mut self, kind: u8, step: u8,
                       bonus: i32, counter: bool,
                       rolling: bool) -> bool {
        let two = self.guard.twohand;
        let variant = self.current_variant(rolling);
        self.combat.mage_variant = variant;
        let vm = variant_mods(variant);
        let exhausted = self.spend_stamina(
            mage_fp_cost(kind, step, two, rolling)
            + if kind == MAGE_CAST_ORB && !rolling {
                vm.stamina } else { 0.0 });
        if exhausted {
            // FP menyentuh 0: tahan Serang tidak mengalir ke
            // cast berikut, buffer serang dibersihkan (semua
            // kind, bukan orb saja)
            self.combat.atk_gate = true;
            self.combat.atk_buf = 0.0;
        }
        let dur = mage_cast_duration(kind, step, two,
                                     rolling, exhausted)
            * if kind == MAGE_CAST_ORB && !rolling {
                vm.cd } else { 1.0 };
        self.guard.mage_cast_t = dur;
        self.guard.mage_cast_dur = dur;
        self.guard.mage_cast_kind = kind;
        self.guard.mage_cast_element =
            if kind == MAGE_CAST_SWITCH {
                element_next(self.guard.mage_element)
            } else { self.guard.mage_element };
        self.guard.mage_cast_step = step;
        self.guard.mage_cast_bonus = bonus;
        self.guard.mage_cast_counter = counter;
        self.guard.mage_cast_twohand = two;
        self.guard.mage_cast_rolling = rolling;
        self.guard.mage_cast_released = false;
        let c = self.player.hero_pos[self.player.leader]
            - vec2(0.0, 14.0);
        self.guard.mage_cast_dir = self.combat.lock_pos.map_or(
            self.player.hero_dir[self.player.leader],
            |lp| lock_facing(c, lp,
                self.player.hero_dir[self.player.leader]));
        self.player.hero_dir[self.player.leader] =
            self.guard.mage_cast_dir;
        self.combat.slash_dur = dur;
        self.combat.slash = dur;
        self.guard.skill_t = dur;
        self.guard.mage_roll_t = 0.0;
        self.guard.mage_roll_armed = false;
        // gather cinematic ke catalyst (warna elemen cast;
        // heal hijau miracle)
        spawn_sword_fx(&mut self.entities.world,
            mage_fx_plan(MAGE_FX_GATHER, c,
                self.guard.mage_cast_dir,
                self.guard.mage_cast_element, kind, two,
                self.settings.quality,
                dur * mage_cast_release_frac(kind)),
            self.settings.quality);
        let (snd, svol) = element_orb_sound(
            self.guard.mage_cast_element);
        self.play_sfx(snd, 0.32 * svol);
        exhausted
    }
    // mulai cast orb (Serang biasa / Rolling Cast):
    // combo maju di muka, cooldown penuh sejak cast mulai
    // (rolling tidak memotong anti-spam orb)
    fn start_mage_orb_cast(&mut self, rolling: bool) {
        self.combat.atk_buf = 0.0;
        self.guard.swing_step = combo_step_for(
            self.guard.combo_step, self.guard.combo_t,
            self.progress.level);
        let step = self.guard.swing_step;
        self.guard.combo_step = (step + 1)
            % combo_steps(self.progress.level);
        self.guard.combo_t = MAGE_COMBO_WINDOW;
        self.guard.counter_swing = self.guard.counter_t > 0.0;
        if self.guard.counter_swing {
            self.guard.counter_t = 0.0;
        }
        let bonus = self.dmg_bonus()
            + if self.guard.counter_swing {
                counter_damage(0) } else { 0 };
        let counter = self.guard.counter_swing;
        let exhausted = self.start_mage_cast(MAGE_CAST_ORB,
            step, bonus, counter, rolling);
        self.combat.cooldown = mage_orb_cd(step,
            self.guard.mage_cast_twohand, exhausted);
    }
    // release orb: aim dihitung saat orb keluar (lock/
    // auto-aim hadap karakter), bukan saat cast mulai
    fn release_mage_orb(&mut self) {
        let step = self.guard.mage_cast_step;
        let mst = mage_step_data(step);
        let element = self.guard.mage_cast_element;
        let two = self.guard.mage_cast_twohand;
        let bonus = self.guard.mage_cast_bonus;
        let counter = self.guard.mage_cast_counter;
        let c = self.player.hero_pos[self.player.leader]
            - vec2(0.0, 14.0);
        let mut dir = aim_direction_mode(self.settings.cam_mode,
            outdoor_candidates(self.world.interior.is_some(),
            join3(&self.entities.world.ai,
                  &self.entities.world.pos,
                  &self.entities.world.vel)
                .filter(|(e, _, _, _)| self.entities.world
                    .health.get_or_default(*e).hp > 0)
                .map(|(e, _, p, v)| { let fb = self.entities
                    .world.feedback.get_or_default(e);
                    (p.0, v.0, aim_speed_factor(fb.slow,
                                               fb.root_t)) })
                .chain(self.world.villagers.iter()
                    .filter(|v| v.state >= 5)
                    .map(|v| (v.pos, v.dir * 60.0,
                        aim_speed_factor(v.slow, v.root_t))))),
                c, self.guard.mage_cast_dir,
                380.0 * mst.speed_mult, 560.0, 0.35,
                cam_shoulder_off2(self.player.cam_yaw_s,
                                  self.settings.cam_mode));
        if let Some(lp) = self.combat.lock_pos {
            dir = lock_facing(c, lp, dir);
        }
        self.guard.mage_cast_dir = dir;
        self.player.hero_dir[self.player.leader] = dir;
        let vm = variant_mods(self.combat.mage_variant);
        self.player.vel += dir * 35.0 * vm.step
            + vec2(-dir.y, dir.x) * vm.side_step * 55.0;
        self.spawn_variant_fx(3, self.combat.mage_variant, dir);
        self.combat.trauma = (self.combat.trauma
            + vm.trauma).min(1.0);
        let (snd, svol) = element_orb_sound(element);
        self.play_sfx(snd, mst.snd_vol * svol);
        if step >= 3 {
            self.play_sfx(combo_sound(3, step),
                          0.20 + 0.03 * step as f32);
        }
        spawn_sword_fx(&mut self.entities.world,
            mage_fx_plan(MAGE_FX_RELEASE, c, dir, element,
                MAGE_CAST_ORB, two, self.settings.quality, 0.0),
            self.settings.quality);
        if combo_is_finisher(step, self.progress.level) {
            let ec = element_col(element);
            self.entities.world.spawn_ring(c,
                Color::new(ec.0, ec.1, ec.2, 1.0));
            self.combat.fov_kick_t = SWORD_FOV_KICK_T;
            self.combat.fov_kick_deg = 2.2;
        }
        self.guard.bow_volley_seq = self.guard.bow_volley_seq
            .wrapping_add(1).max(1);
        let volley = self.guard.bow_volley_seq;
        let speed = 380.0 * mst.speed_mult * vm.speed;
        let base_ang = dir.y.atan2(dir.x);
        let main_i = mage_main_orb(step);
        let order: Vec<u8> = std::iter::once(main_i)
            .chain((0..mst.orbs).filter(|&i| i != main_i))
            .collect();
        for i in order {
            let a = base_ang + mage_orb_angle(step, i);
            let adir = vec2(a.cos(), a.sin());
            self.entities.world.spawn_mage_orb(
                proj_origin(self.player.hero_pos[
                    self.player.leader]),
                adir * speed,
                mage_orb_damage(step, i,
                    bonus - if counter { 1 } else { 0 })
                    + if i == main_i && counter { 1 } else { 0 },
                2.2, mst.pierce, element,
                if i == main_i {
                    mage_burst_radius(mst.burst, two)
                } else { 0.0 },
                i == main_i, volley, step + 1, two);
        }
    }
    // tick cast: release menyalakan efek (orb langsung;
    // skill/heal/switch lewat buffer yang sama dengan
    // cast lama, dieksekusi bloknya frame ini juga)
    fn tick_mage_cast(&mut self, dt: f32) {
        if self.guard.mage_cast_kind == MAGE_CAST_NONE
            || self.progress.state != State::Play {
            return; // dialog/judul membekukan cast
        }
        if self.world.boat.aboard
            || self.guard.guard_break_t > 0.0 {
            // perahu/guard-break membatalkan cast yang
            // belum release; FP yang sudah dibayar hangus
            if !self.guard.mage_cast_released {
                self.clear_mage_cast();
                return;
            }
        }
        self.guard.mage_cast_t =
            (self.guard.mage_cast_t - dt.max(0.0)).max(0.0);
        self.combat.slash = self.guard.mage_cast_t;
        self.combat.slash_dur = self.guard.mage_cast_dur;
        self.guard.skill_t = self.guard.mage_cast_t;
        let p = self.mage_cast_progress();
        if !self.guard.mage_cast_released
            && p >= mage_cast_release_frac(
                self.guard.mage_cast_kind) {
            self.guard.mage_cast_released = true;
            let kind = self.guard.mage_cast_kind;
            let c = self.player.hero_pos[self.player.leader]
                - vec2(0.0, 14.0);
            if kind != MAGE_CAST_ORB {
                spawn_sword_fx(&mut self.entities.world,
                    mage_fx_plan(MAGE_FX_RELEASE, c,
                        self.guard.mage_cast_dir,
                        self.guard.mage_cast_element, kind,
                        self.guard.mage_cast_twohand,
                        self.settings.quality, 0.0),
                    self.settings.quality);
            }
            match kind {
                MAGE_CAST_ORB => self.release_mage_orb(),
                MAGE_CAST_SKILL => {
                    self.guard.skill_buf = skill_buffer_step(
                        self.guard.skill_buf, 0.0, true);
                }
                MAGE_CAST_HEAL => {
                    self.guard.heal_buf = skill_buffer_step(
                        self.guard.heal_buf, 0.0, true);
                }
                _ => {
                    self.guard.skill2_buf = skill_buffer_step(
                        self.guard.skill2_buf, 0.0, true);
                }
            }
        }
        if self.guard.mage_cast_t <= 0.0 {
            let roll = self.guard.mage_roll_t;
            self.clear_mage_cast();
            self.guard.mage_roll_t = roll;
            self.guard.skill_t = 0.0;
            self.combat.slash = 0.0;
        }
    }
    // bonus damage grinding: level + upgrade senjata terpasang
    // (+ Rage hanya saat tombak terpasang)
    // kuras stamina aksi + kilat bar; kembali exhausted
    // (menyentuh 0) untuk hukuman recovery ayunan
    fn spend_stamina(&mut self, cost: f32) -> bool {
        let (left, exhausted) =
            stamina_spend(self.guard.stamina, cost);
        self.guard.stamina = left;
        self.guard.stamina_idle = 0.0;
        self.guard.stamina_flash_t = 0.35;
        exhausted
    }
    fn dmg_bonus(&self) -> i32 {
        level_damage_bonus(self.progress.level)
            + self.progress.weapon_up[self.progress.weapon]
            + if self.progress.weapon == 1 {
                rage_damage_bonus(self.guard.rage_t)
            } else { 0 }
    }
    // akhiri Terjang tanpa menyentuh dash biasa/cooldown:
    // ganti karakter/interior/tumbang/dash selesai
    fn clear_spear_dash(&mut self) {
        self.guard.spear_dash = false;
        self.guard.spear_dash_dmg = 0;
        self.guard.spear_dash_hit.clear();
        self.guard.spear_dash_npc.clear();
    }
    /// Gelombang kejut stagger + knockback untuk skill radial (Perseverance / Rage Warcry).
    fn apply_shockwave(&mut self, c: Vec2, fdir: Vec2, radius: f32, kb: (f32, f32)) {
        let knock_dir = |pos: Vec2| {
            let d = (pos - c).normalize_or_zero();
            if d == Vec2::ZERO { fdir } else { d }
        };
        for idx in 0..self.entities.world.ai.len() {
            let e = self.entities.world.ai.entity_at(idx);
            if self.entities.world.health.get_or_default(e).hp <= 0 { continue; }
            let epos = self.entities.world.pos_of(e);
            if within_radius(c, epos, radius)
                && !shot_blocked(c, epos - vec2(0.0, 10.0)) {
                hit_enemy(&mut self.entities.world, e, 1, knock_dir(epos), kb, true);
            }
        }
        for vi in 0..self.world.villagers.len() {
            let v = &self.world.villagers[vi];
            if v.state < 5 { continue; }
            let vp = v.pos;
            if within_radius(c, vp, radius)
                && !shot_blocked(c, vp - vec2(0.0, 10.0)) {
                self.hurt_npc(vi, 1, knock_dir(vp), true);
            }
        }
    }
    // banner lewat antrean prioritas (combat::banner_push):
    // level-up/quest tidak saling menimpa hilang
    fn show_banner(&mut self, text: String, dur: f32, prio: u8) {
        banner_push(&mut self.combat.banner,
            &mut self.combat.banner_timer,
            &mut self.combat.banner_prio,
            &mut self.combat.banner_queue, text, dur, prio);
    }
    fn popup(&mut self, text: String) {
        self.progress.popups.push((text, 2.6));
        if self.progress.popups.len() > 4 {
            self.progress.popups.remove(0);
        }
    }
    // selesaikan quest aktif: konsumsi antar + hadiah + cooldown
    // pemberi + banner/suara, satu tempat untuk tiga jalur
    // (serahkan ke pemberi, kunjungan, escort sampai). Banner
    // diformat pemanggil karena teksnya beda per jalur; false bila
    // quest belum siap (tidak ada hadiah ganda, quest tetap aktif).
    fn complete_quest(&mut self, banner: String, banner_timer: f32) -> bool {
        let Some(q) = self.progress.quest else { return false };
        let w = Wallet { koin: self.progress.koin,
            bahan: self.progress.bahan, ikan: self.progress.ikan,
            hp: self.progress.hp,
            max_hp: max_hp(self.progress.level) };
        let Some(w2) = quest_complete(&q, w) else { return false };
        self.progress.koin = w2.koin;
        self.progress.bahan = w2.bahan;
        self.progress.ikan = w2.ikan;
        self.progress.quest = None;
        quest_cd_set(&mut self.progress.quest_cds, q.giver, QUEST_COOLDOWN);
        self.world.escort = None;
        self.show_banner(banner, banner_timer, BANNER_IMPORTANT);
        self.play_sfx(SND_QUEST, 0.9);
        true
    }

    // snap cuaca ke biome posisi pemimpin saat ini + reset
    // petir/guntur tertunda: lompatan posisi (mulai/lanjut,
    // fast travel, respawn mati) tidak boleh membawa cuaca
    // biome asal yang baru mengejar lewat penghalusan 8 dtk,
    // dan guntur dari sambaran di tempat lama tidak bunyi
    // di tempat baru. Panggil SESUDAH hero_pos dipindah.
    fn snap_weather(&mut self) {
        let lp = self.player.hero_pos[self.player.leader];
        self.settings.weather_i = weather_target(
            self.world.seed, self.world.clock,
            biome((lp.x / T) as i32, (lp.y / T) as i32));
        self.settings.strike_seen = i64::MIN;
        self.settings.thunder_t = 0.0;
    }

    // reset pandangan: target yaw ke utara lewat busur
    // terpendek + pitch bawaan, terhalus (bukan snap) supaya
    // tidak pusing; kompas HUD + tombol Home memanggil ini
    fn reset_camera(&mut self) {
        self.player.cam_yaw = self.player.cam_yaw_s
            + cam_wrap_yaw(-self.player.cam_yaw_s);
        self.player.cam_pitch =
            cam_pitch_default(self.settings.cam_mode);
    }
    // lompatan posisi (teleport/respawn/masuk-keluar/lantai):
    // yaw/pitch dipertahankan, jarak spring-arm di-snap ke
    // jarak penuh konteks baru supaya tidak ada slingshot
    // zoom; pull-in mengoreksi lagi frame berikutnya
    // snap fokus kamera ke posisi: lebar nyata frame
    // terakhir (last_view_w), bukan VIEW_W tetap -- hasil
    // persis target_cam update (termasuk clamp batas dunia
    // di luar ruangan), tanpa geser menyusul sesudah
    // teleport/load/respawn/keluar pintu di tepi dunia
    fn snap_cam_focus(&mut self, pos: Vec2) {
        let mut cam = pos
            - vec2(self.player.last_view_w, VIEW_H) / 2.0;
        if self.world.interior.is_none() {
            cam.x = cam.x.clamp(-WORLD_HALF as f32 * T,
                WORLD_HALF as f32 * T - self.player.last_view_w);
            cam.y = cam.y.clamp(-WORLD_HALF as f32 * T,
                WORLD_HALF as f32 * T - VIEW_H);
        }
        self.player.cam = cam;
    }
    fn snap_camera_dist(&mut self) {
        self.player.cam_dist_s = cam_effective_mode(
            self.player.cam_yaw_s, self.player.cam_pitch_s,
            self.world.interior.is_some(),
            self.settings.cam_mode).2;
        // elevasi fokus ikut snap: teleport ke elevasi beda
        // tidak menyeret cam_y lama melintasi lereng (frame
        // berikut draw_world mengisi dari tanah tujuan)
        self.settings.render3d.cam_y = f32::NAN;
        self.settings.render3d.cam_lift_y = f32::NAN;
        self.player.cam_pitch_eff =
            cam_pitch_default(self.settings.cam_mode);
        self.player.orbit_id = None;
        self.player.orbit2_id = None;
        self.player.mouse_orbit = None;
        self.player.mouse_dragging = false;
    }
    // mulai grinding dari seed pilihan judul: progres segar Lv1
    // langsung main (tanpa cerita); autosave menimpa save lama
    // hanya sesudah konfirmasi di judul bila save ada
    fn start_new_game(&mut self, seed: u64, save: bool) {
        let seed = pcg_init(seed); // seed aktual (fallback PCG)
        self.world.seed = seed;
        self.world.visited = 1;
        self.world.edits.clear();
        self.world.interior = None;
        set_interior(None);
        self.settings.minimap_tex = None;
        // judul menampilkan seed aktual dunia (fallback PCG
        // bisa mengganti seed permintaan)
        self.progress.title_seed = seed;
        self.settings.map_open = false;
        self.settings.map_confirm = None;
        self.settings.map_confirm_tile = None;
        self.settings.shop_open = false;
        self.settings.shop_confirm = None;
        self.world.boat = boat_spawn(seed);
        self.world.shops = with_world(|w| shop_buildings(w));
        self.world.pois = with_world(|w| pois(w, &self.world.shops));
        self.world.clock = CLOCK_START;
        self.world.rep = vec![0; with_world(|w| w.nodes.len()) + 1];
        self.world.villagers = make_villagers(
            seed, &self.world.shops.clone(), &self.world.pois.clone(),
            self.world.clock, &self.world.rep.clone());
        self.progress.outfit_sel = [0, 0];
        self.progress.outfit_owned = [1, 1];
        self.progress.tool_owned = 0;
        self.progress.tool_equipped = 0;
        self.settings.settings_open = false;
        self.settings.bag_open = false;
        self.settings.social_open = None;
        self.world.stocks = self.world.shops.iter()
            .map(|b| initial_stock(seed, b.x, b.y)).collect();
        self.world.restock_t = RESTOCK_SECS;
        self.world.escort = None;
        self.world.resident = None;
        self.world.resident_up = None;
        self.progress.quest = None;
        self.progress.quest_cds.clear();
        self.progress.loot_claimed.clear();
        self.progress.talk_action = TalkAction::None;
        self.entities.world.clear_slimes();
        self.entities.world.clear_projs();
        self.entities.world.clear_fx(); // FX run lama tidak ikut
        self.combat.banner.clear();
        self.combat.banner_timer = 0.0;
        self.combat.banner_prio = BANNER_NORMAL;
        self.combat.banner_queue.clear();
        self.player.hero_pos = [spawn_pos(), spawn_pos() - vec2(42.0, 0.0)];
        self.player.leader = 0;
        self.player.vel = vec2(0.0, 0.0);
        self.player.follower_vel = vec2(0.0, 0.0);
        self.player.trail.clear();
        self.snap_cam_focus(self.player.hero_pos[0]);
        // run baru/Lanjut: kamera mulai utara pitch bawaan
        self.player.cam_yaw = 0.0;
        self.player.cam_yaw_s = 0.0;
        self.player.cam_pitch =
            cam_pitch_default(self.settings.cam_mode);
        self.player.cam_pitch_s =
            cam_pitch_default(self.settings.cam_mode);
        self.snap_camera_dist();
        self.snap_weather(); // spawn kampus, jam awal
        self.progress.weapon = 0;
        self.guard.mage_element = 0; // run baru: Api
        // stance 2T + cast tidak disimpan di save
        self.guard.twohand = false;
        self.guard.twohand_blend = 0.0;
        self.guard.twohand_t = 0.0;
        self.clear_mage_cast();
        self.guard.bow_class = 0; // run baru: Shortbow
        self.guard.mage_switch_cd = 0.0;
        self.guard.mage_heal_cd = 0.0;
        self.guard.mage_skill_cd = [0.0; 5];
        self.guard.rel_popup_cd = 0.0;
        self.guard.cahaya_heal_cd = 0.0;
        self.guard.heal_buf = 0.0;
        self.progress.level = 1;
        self.progress.xp = 0;
        self.progress.inti = 0;
        self.progress.weapon_up = [0; 4];
        self.progress.boss_cd = 0.0;
        self.progress.ponggo_cd = 0.0;
        self.progress.golem_kills = 0;
        self.progress.ponggo_kills = 0;
        self.progress.save_t = 0.0;
        self.progress.title_confirm = false;
        self.progress.popups.clear();
        self.progress.hp = max_hp(1);
        self.progress.kills = 0;
        self.progress.bahan = 0;
        self.progress.ikan = 0;
        self.progress.koin = KOIN_AWAL;
        self.progress.talk_text.clear();
        self.progress.keypad = None;
        self.progress.fish_state = FishState::Idle;
        self.progress.state = State::Play;
        self.combat.atk_gate = true;
        self.show_banner(format!( "Grinding mulai! Lv1 - Modal {} koin - Seed {} - autosave aktif", KOIN_AWAL, seed), 3.2, BANNER_NORMAL);
        if save { self.autosave(); }
    }

    // aksi bernama: binding utama + cadangan lama + gamepad.
    // Semua situs gameplay membaca ini, bukan KeyCode mentah.
    fn act_pressed(&self, a: usize) -> bool {
        is_key_pressed(self.settings.bindings.0[a])
            || self.settings.bindings.alt_active(a)
                .map_or(false, is_key_pressed)
            || (a == ACT_BAG
                && !self.settings.bindings.0.contains(&KeyCode::Tab)
                && is_key_pressed(KeyCode::Tab))
            || pad_button(a).map_or(false,
                |b| self.settings.pad_edge & (1u32 << b) != 0)
    }
    fn act_down(&self, a: usize) -> bool {
        is_key_down(self.settings.bindings.0[a])
            || self.settings.bindings.alt_active(a)
                .map_or(false, is_key_down)
            || pad_button(a).map_or(false,
                |b| self.settings.pad_down & (1u32 << b) != 0)
    }
    // toggle panel sadar sumber: saat panel terbuka, tombol
    // navigasi/konfirmasi panel (Space/Tab/Y/N, Dpad pad)
    // tidak ikut menutup panel; tombol toggle polos tetap bisa
    fn toggle_pressed(&self, a: usize, open: bool) -> bool {
        if !open { return self.act_pressed(a); }
        let k = self.settings.bindings.0[a];
        // tombol panel per aksi: Peta Tab/Y/N, lain Space saja
        let panel_key = k == KeyCode::Space
            || (a == ACT_MAP && matches!(k, KeyCode::Tab
                | KeyCode::Y | KeyCode::N));
        (!panel_key && is_key_pressed(k))
            || self.settings.bindings.alt_active(a)
                .map_or(false, is_key_pressed)
            || pad_button(a).map_or(false, |b|
                !(11..=14).contains(&b)
                && self.settings.pad_edge & (1u32 << b) != 0)
    }
    // navigasi menu: panah/dpad/stik, tepi + repeat berkala
    // (dihitung sekali di begin_frame, nav saja)
    fn nav_up(&self) -> bool { self.settings.nav_edge[0] }
    fn nav_down(&self) -> bool { self.settings.nav_edge[1] }
    fn nav_left(&self) -> bool { self.settings.nav_edge[2] }
    fn nav_right(&self) -> bool { self.settings.nav_edge[3] }
    fn menu_confirm(&self) -> bool {
        enter_pressed() || is_key_pressed(KeyCode::Space)
            || self.settings.pad_edge & 1 != 0 // A
    }
    fn menu_back(&self) -> bool {
        is_key_pressed(KeyCode::Escape)
            || is_key_pressed(KeyCode::Back) // Back Android
            || self.settings.pad_edge & (1u32 << 1) != 0 // B pad
    }
    // tangkap state grinding + pengaturan jadi data save polos
    fn capture_save(&self) -> SaveData {
        let leader = self.player.leader;
        // di interior hero_pos = koordinat lokal ruangan; save
        // harus posisi dunia di luar pintu, bukan dekat origin
        let pos = match &self.world.interior {
            Some(it) => (it.exit_outside.0 as f32 * T + 16.0,
                         (it.exit_outside.1 + 1) as f32 * T - 2.0),
            None => (self.player.hero_pos[leader].x,
                     self.player.hero_pos[leader].y),
        };
        SaveData {
            seed: self.world.seed,
            level: self.progress.level, xp: self.progress.xp,
            hp: self.progress.hp, kills: self.progress.kills,
            koin: self.progress.koin, bahan: self.progress.bahan,
            ikan: self.progress.ikan, inti: self.progress.inti,
            weapon: self.progress.weapon,
            weapon_up: self.progress.weapon_up,
            mage_element: self.guard.mage_element as usize,
            bow_class: self.guard.bow_class as usize,
            mage_switch_cd: self.guard.mage_switch_cd,
            mage_heal_cd: self.guard.mage_heal_cd,
            mage_skill_cd: self.guard.mage_skill_cd,
            cahaya_heal_cd: self.guard.cahaya_heal_cd, leader,
            pos,
            outfit_sel: self.progress.outfit_sel,
            outfit_owned: self.progress.outfit_owned,
            tool_owned: self.progress.tool_owned,
            tool_equipped: self.progress.tool_equipped,
            rep: self.world.rep.clone(),
            visited: self.world.visited,
            boat: (self.world.boat.pos.x, self.world.boat.pos.y,
                   self.world.boat.aboard),
            boss_cd: self.progress.boss_cd,
            ponggo_cd: self.progress.ponggo_cd,
            golem_kills: self.progress.golem_kills,
            ponggo_kills: self.progress.ponggo_kills,
            clock: self.world.clock,
            quest: self.progress.quest,
            quest_cds: self.progress.quest_cds.clone(),
            loot: self.progress.loot_claimed.clone(),
            social: self.world.villagers.iter()
                .map(|v| (v.greet_day, v.help_day)).collect(),
            mirror: self.settings.mirror,
            btn_scale: self.settings.btn_scale,
            cam_sens: self.settings.cam_sens,
            cam_invert: self.settings.cam_invert,
            cam_mode: cam_mode_clamp(self.settings.cam_mode),
            vol: self.settings.vol, muted: self.settings.muted,
            perf_on: self.settings.perf_on,
            quality: self.settings.quality,
            keys: self.settings.bindings,
        }
    }
    // autosave atomik; gagal tulis = banner jujur, game jalan terus
    fn autosave(&mut self) -> bool {
        if matches!(self.progress.state, State::Splash | State::Title) {
            return false;
        }
        let data = self.capture_save();
        let ok = save_path().map_or(false, |p| save_write(&p, &data));
        // timer reset juga saat gagal: coba lagi 15 dtk lagi,
        // bukan menulis + banner tiap frame saat disk penuh
        self.progress.save_t = 0.0;
        if ok {
            self.progress.saved = Some(data);
        } else {
            self.show_banner( "Gagal menyimpan progres! Cek ruang penyimpanan.".into(), 3.0, BANNER_IMPORTANT);
        }
        ok
    }
    // Lanjut dari save: bangun dunia seed save lalu terapkan
    // progres; posisi/perahu tak valid jatuh ke spawn aman.
    fn continue_game(&mut self) {
        let Some(d) = self.progress.saved.clone() else { return };
        self.start_new_game(d.seed, false);
        self.progress.level = d.level;
        self.progress.xp = d.xp;
        self.progress.hp = d.hp.min(max_hp(d.level)).max(1);
        self.progress.kills = d.kills;
        self.progress.koin = d.koin;
        self.progress.bahan = d.bahan;
        self.progress.ikan = d.ikan;
        self.progress.inti = d.inti;
        self.progress.weapon = d.weapon;
        self.progress.weapon_up = d.weapon_up;
        self.guard.mage_element =
            element_clamp(d.mage_element.min(255) as u8);
        self.guard.bow_class =
            bow_class_clamp(d.bow_class.min(255) as u8);
        // cooldown mage dari save (sudah di-clamp saat parse):
        // relog bukan jalan pintas heal/skill/ganti elemen
        self.guard.mage_switch_cd = d.mage_switch_cd;
        self.guard.mage_heal_cd = d.mage_heal_cd;
        self.guard.mage_skill_cd = d.mage_skill_cd;
        self.guard.cahaya_heal_cd = d.cahaya_heal_cd;
        self.progress.outfit_sel = d.outfit_sel;
        self.progress.outfit_owned = d.outfit_owned;
        self.progress.tool_owned = d.tool_owned;
        self.progress.tool_equipped = if d.tool_equipped == 0
            || tool_owned(d.tool_owned, d.tool_equipped) {
            d.tool_equipped } else { 0 };
        self.progress.boss_cd = d.boss_cd;
        self.progress.ponggo_cd = d.ponggo_cd;
        self.progress.golem_kills = d.golem_kills;
        self.progress.ponggo_kills = d.ponggo_kills;
        self.world.visited = d.visited;
        self.world.clock = d.clock;
        self.progress.quest = d.quest;
        self.progress.quest_cds = d.quest_cds.clone();
        // saring flag loot ke cache POI asli dunia ini: entri
        // sampah save korup tidak boleh memakan cap 512 lalu
        // membuang flag asli (peti farmable tiap relog)
        self.progress.loot_claimed = with_world(|w| d.loot.iter()
            .copied()
            .filter(|t| w.interest.iter().any(|&(ix, iy, kind)|
                poi_has_loot(kind) && (ix, iy) == *t))
            .collect());
        for (i, r) in d.rep.iter().enumerate() {
            if i < self.world.rep.len() { self.world.rep[i] = *r; }
        }
        // warga dibangun ulang dengan jam+reputasi save (bukan
        // pagi/rep 0 dari start_new_game): jadwal + mood cocok
        self.world.villagers = make_villagers(
            self.world.seed, &self.world.shops.clone(),
            &self.world.pois.clone(), self.world.clock,
            &self.world.rep.clone());
        for (v, &(g, h)) in self.world.villagers.iter_mut()
            .zip(d.social.iter()) {
            v.greet_day = g; v.help_day = h;
        }
        self.settings.mirror = d.mirror;
        self.settings.btn_scale = d.btn_scale;
        self.settings.cam_sens = d.cam_sens;
        self.settings.cam_invert = d.cam_invert;
        self.settings.cam_mode = cam_mode_clamp(d.cam_mode);
        // mode save berlaku: pitch/dist snap ke mode itu
        // (start_new_game memakai mode sesi sebelum ini)
        self.player.cam_pitch =
            cam_pitch_default(self.settings.cam_mode);
        self.player.cam_pitch_s = self.player.cam_pitch;
        self.snap_camera_dist();
        self.settings.vol = d.vol;
        self.settings.muted = d.muted;
        self.settings.perf_on = d.perf_on;
        self.settings.quality = quality_clamp(d.quality);
        self.settings.bindings = d.keys;
        self.player.leader = d.leader;
        let pos = vec2(d.pos.0, d.pos.1);
        let pos_ok = !blocked(pos)
            && !is_water((pos.x / T).floor() as i32,
                         (pos.y / T).floor() as i32);
        let leader_pos = if pos_ok { pos } else { spawn_pos() };
        self.player.hero_pos[d.leader] = leader_pos;
        let mate = leader_pos - vec2(42.0, 0.0);
        self.player.hero_pos[1 - d.leader] =
            if blocked(mate) { leader_pos } else { mate };
        self.snap_cam_focus(leader_pos);
        // perahu: posisi tersimpan hanya bila masih di air
        let bp = vec2(d.boat.0, d.boat.1);
        let boat_water = is_water((bp.x / T).floor() as i32,
                                  (bp.y / T).floor() as i32);
        if boat_water {
            self.world.boat.pos = bp;
            // arah haluan tidak tersimpan: pilih arah pertama
            // yang lambungnya utuh di air (bukan parkir di bank)
            for d8 in [vec2(0.0, 1.0), vec2(1.0, 0.0),
                       vec2(0.0, -1.0), vec2(-1.0, 0.0),
                       vec2(0.71, 0.71), vec2(-0.71, 0.71),
                       vec2(0.71, -0.71), vec2(-0.71, -0.71)] {
                if boat_water_ok(bp, d8) {
                    self.world.boat.dir = d8;
                    break;
                }
            }
            self.world.boat.aboard = boat_restore(
                d.boat.2, boat_water, (pos - bp).length());
            if self.world.boat.aboard {
                self.player.hero_pos[d.leader] = bp;
                self.player.hero_pos[1 - d.leader] = bp;
                self.snap_cam_focus(bp);
            }
        }
        // cuaca di-snap dari biome posisi tersimpan (bukan desa):
        // save mangrove badai tidak mulai sebagai hujan desa
        self.snap_weather();
        self.show_banner(format!( "Lanjut! Lv{} - Seed {} - autosave aktif", d.level, d.seed), 3.2, BANNER_NORMAL);
        self.autosave();
    }

    // masuk interior bangunan: musuh/proyektil luar dibersihkan
    // (tidak ada spawn di dalam), pendamping ikut masuk
    // Scene preview headless: jam dunia + interior opsional
    // + preset, tanpa save. Hanya jalur --headless.
    pub(crate) fn headless_scene(&mut self, hour: f32,
                                 interior: bool, quality: u8) {
        self.headless_scene_torch(hour, interior, quality, false);
    }
    pub(crate) fn headless_scene_torch(&mut self, hour: f32,
                                 interior: bool, quality: u8,
                                 torch: bool) {
        self.world.clock = hour.rem_euclid(24.0) * 30.0;
        self.settings.quality = quality_clamp(quality);
        self.settings.weather_i = 0.0;
        if torch {
            self.progress.tool_owned |= 4;
            self.progress.tool_equipped = 3;
        }
        if interior {
            if let Some(b) = self.world.shops.first().cloned() {
                self.enter_building(b);
            }
        }
    }
    fn enter_building(&mut self, b: Building) {
        let interior = with_world(|w| make_interior(self.world.seed, b, w));
        let mat = interior.mat_tile();
        // duck ke rumah bukan reset boss diam-diam: Ponggo
        // hidup yang terhapus interior memberi jeda respawn
        if self.entities.world.monster.iter()
            .any(|(_, m)| m.kind == MON_PONGGO) {
            self.progress.ponggo_cd =
                self.progress.ponggo_cd.max(30.0);
        }
        self.entities.world.clear_slimes();
        self.entities.world.clear_projs();
        self.entities.world.clear_fx(); // FX luar tidak masuk ruangan
        // status NPC luar dibersihkan: simulasi warga berhenti
        // selama interior, burn/root/slow tidak boleh membeku
        // lalu lanjut lagi utuh saat keluar (tick interior atau
        // clear -- dipilih clear, pola monster dibersihkan)
        for v in self.world.villagers.iter_mut() {
            clear_npc_status(v);
        }
        self.companion.volley = 0; self.companion.comp_atk = 0.0;
        self.progress.fish_state = FishState::Idle;
        self.cancel_bow_draw();
        self.clear_mage_cast(); // cast tidak menyeberang pintu
        // dash/block/parry tidak menyeberang pintu: dash yang masih
        // berjalan tidak boleh lanjut meluncur di dalam ruangan, dan
        // guard yang ditahan tidak tetap naik di interior
        self.guard.dash_t = 0.0;
        self.guard.dash_buf = 0.0;
        self.clear_spear_dash();
        self.companion.dash_t = 0.0;
        self.guard.blocking = false;
        self.guard.block_armed = false;
        self.guard.parry_t = 0.0;
        self.player.jump_z = [0.0; 2]; self.player.jump_v = [0.0; 2];
        self.player.jump_buf = 0.0;
        // counter parry tidak menyeberang pintu masuk: bonus
        // counter luar tidak boleh dipakai di dalam ruangan
        switch_counter_reset(&mut self.guard.counter_t,
                             &mut self.guard.counter_swing);
        self.guard.heal_buf = 0.0;
                                reset_skill_buffers(&mut self.guard.skill_buf,
                                    &mut self.guard.skill2_buf);
        self.combat.slash = 0.0; self.guard.skill_t = 0.0;
        self.guard.combo_step = 0; self.guard.combo_t = 0.0;
        self.combat.atk_buf = 0.0;
        self.combat.atk_gate = true; // Serang ditahan != serangan masuk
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
        self.world.resident_up = with_world(|w|
            upper_resident_for(self.world.seed,
                               &self.world.shops, w, &b));
        self.show_banner(match (b.kind, resident) { (_, Some(r)) if r.shop => format!( "Warung {} — dekati pedagangnya, tekan Toko. Keluar dari keset pintu.", RESIDENT_NAMES[r.name]), (TK_CAMPUS, _) if has_upper_floor(&b) => "Masuk gedung kampus. Tangga barat-laut ke lantai dua, Keluar di keset pintu.".into(), (TK_CAMPUS, _) => "Masuk gedung kampus. Ketuk Keluar di keset pintu untuk keluar.".into(), (TK_LANDMARK, _) if has_upper_floor(&b) => "Masuk masjid. Tangga barat-laut ke lantai dua, Keluar di keset pintu.".into(), (TK_LANDMARK, _) => "Masuk masjid. Ketuk Keluar di keset pintu untuk keluar.".into(), (_, Some(r)) => format!( "Rumah {} ({}). Dekati untuk Bicara, keluar dari keset pintu.", RESIDENT_NAMES[r.name], RESIDENT_ROLES[r.role]), _ => "Masuk rumah warga. Ketuk Keluar di keset pintu untuk keluar.".into(), }, 2.4, BANNER_NORMAL);
        self.world.resident = resident;
        set_interior(Some(interior.clone()));
        self.world.interior = Some(interior);
        // masuk: yaw/pitch di-clamp ke batas interior (keluar
        // mempertahankan yaw hasil clamp), jarak snap interior
        let (iy, ip, _) = cam_effective_mode(
            self.player.cam_yaw_s, self.player.cam_pitch_s,
            true, self.settings.cam_mode);
        self.player.cam_yaw = iy;
        self.player.cam_yaw_s = iy;
        self.player.cam_pitch = ip;
        self.player.cam_pitch_s = ip;
        // fokus snap ke tengah ruangan (target_cam interior)
        // dengan view_w nyata, bukan meluncur dari fokus luar
        if let Some(i) = &self.world.interior {
            let center = vec2(i.w as f32 * T / 2.0,
                              i.h as f32 * T / 2.0);
            self.snap_cam_focus(center);
        }
        self.snap_camera_dist();
    }

    fn exit_building(&mut self) {
        self.cancel_bow_draw(); // tarikan interior tidak menyeberang pintu
        self.clear_mage_cast();
        self.entities.world.clear_projs(); // proyektil lokal tidak menyeberang
        self.entities.world.clear_fx(); // FX ruangan tidak keluar
        self.companion.volley = 0; self.companion.comp_atk = 0.0;
        self.combat.slash = 0.0; self.guard.skill_t = 0.0;
        // counter parry tidak menyeberang pintu keluar juga
        // (counter_t lama tetap hidup walau swing dibersihkan)
        switch_counter_reset(&mut self.guard.counter_t,
                             &mut self.guard.counter_swing);
        self.guard.combo_step = 0; self.guard.combo_t = 0.0;
        self.guard.dash_t = 0.0; self.guard.dash_buf = 0.0;
        self.clear_spear_dash();
        self.companion.dash_t = 0.0;
        self.guard.blocking = false; self.guard.block_armed = false;
        self.guard.parry_t = 0.0;
        self.player.jump_z = [0.0; 2]; self.player.jump_v = [0.0; 2];
        self.guard.heal_buf = 0.0;
                                reset_skill_buffers(&mut self.guard.skill_buf,
                            &mut self.guard.skill2_buf);
        self.combat.atk_buf = 0.0; self.player.jump_buf = 0.0;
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
        self.snap_cam_focus(out);
        self.snap_camera_dist(); // yaw dipertahankan, zoom snap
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
                            timer: ESCORT_TIMEOUT,
                            role: r.role, node: r.node });
                        self.show_banner(format!( "{} mengikutimu. Antar ke titik Q di peta!", RESIDENT_NAMES[r.name]), 2.6, BANNER_NORMAL);
                    }
                }
            }
        }
        self.world.resident = None;
        self.world.resident_up = None;
    }

    // naik/turun tangga lantai dua: transisi bersih sama pintu
    // (proyektil/FX/tarikan/dash/combo tidak menyeberang lantai),
    // mendarat di pendekatan selatan tangga, pendamping ikut.
    fn switch_floor(&mut self) {
        let Some(interior) = self.world.interior.as_mut() else { return };
        if !interior.switch_floor() { return; }
        let floor = interior.floor;
        let kind = interior.building.kind;
        let stair = interior.stair_tile().unwrap_or((2, 3));
        let cloned = interior.clone();
        set_interior(Some(cloned));
        self.cancel_bow_draw();
        self.clear_mage_cast(); // cast tidak menyeberang lantai
        self.entities.world.clear_projs();
        self.entities.world.clear_fx();
        self.companion.volley = 0; self.companion.comp_atk = 0.0;
        self.combat.slash = 0.0; self.guard.skill_t = 0.0;
        switch_counter_reset(&mut self.guard.counter_t,
                             &mut self.guard.counter_swing);
        self.guard.combo_step = 0; self.guard.combo_t = 0.0;
        self.guard.dash_t = 0.0; self.guard.dash_buf = 0.0;
        self.clear_spear_dash();
        self.companion.dash_t = 0.0;
        self.guard.blocking = false; self.guard.block_armed = false;
        self.guard.parry_t = 0.0;
        self.guard.heal_buf = 0.0;
        reset_skill_buffers(&mut self.guard.skill_buf,
                            &mut self.guard.skill2_buf);
        self.combat.atk_buf = 0.0; self.player.jump_buf = 0.0;
        self.combat.atk_gate = true;
        self.player.jump_z = [0.0; 2]; self.player.jump_v = [0.0; 2];
        let land = vec2((stair.0 + 1) as f32 * T - 16.0,
                        6.0 * T - 4.0);
        self.player.hero_pos[self.player.leader] = land;
        let back = land - vec2(36.0, 0.0);
        self.player.hero_pos[1 - self.player.leader] =
            if blocked(back) { land } else { back };
        self.player.hero_dir = [vec2(0.0, -1.0), vec2(0.0, -1.0)];
        self.player.vel = vec2(0.0, 0.0);
        self.player.follower_vel = vec2(0.0, 0.0);
        self.player.trail.clear();
        if let Some(i) = &self.world.interior {
            let center = vec2(i.w as f32 * T / 2.0,
                              i.h as f32 * T / 2.0);
            self.snap_cam_focus(center);
        }
        self.snap_camera_dist(); // ganti lantai: yaw tetap
        self.play_sfx(SND_BLIP, 0.7);
        self.show_banner(if floor == 1 && kind == TK_LANDMARK {
            "Lantai dua masjid: balkon, ruang baca, ruang selatan. Tangga untuk turun.".into()
        } else if floor == 1 {
            "Lantai dua: perpustakaan, kantor, ruang selatan. Tangga untuk turun.".into()
        } else {
            "Lantai satu. Keset pintu untuk keluar.".into()
        }, 2.4, BANNER_NORMAL);
        // tanpa autosave: posisi save sama di kedua lantai
        // (capture_save = luar pintu), autosave periodik cukup
    }

    // geometri panel peta: (x, y, ukuran peta persegi) piksel layar
    fn map_rect(&self, fr: &Frame) -> (f32, f32, f32) {
        let (mx, my, size, ..) = map_layout(fr.view_w, fr.s, fr.oy);
        (mx, my, size)
    }

    fn engaged_near(&self, pos: Vec2, radius: f32) -> bool {
        join2(&self.entities.world.ai, &self.entities.world.pos)
            .any(|(_, a, p)| a.state != SlimeState::Wander
                && (p.0 - pos).length() < radius)
    }
    // teleport bersama fast travel node + titik bebas: pendamping
    // ikut, proyektil/volley dibersihkan, i-frame singkat tiba
    fn teleport_to(&mut self, tile: (i32, i32), banner: String) {
        // fast travel bukan reset boss diam-diam / Ponggo
        // tertinggal di desa asal memblokir desa tujuan
        if self.entities.world.monster.iter()
            .any(|(_, m)| m.kind == MON_PONGGO) {
            self.progress.ponggo_cd =
                self.progress.ponggo_cd.max(30.0);
            let ponggos: Vec<Entity> = self.entities.world
                .monster.iter()
                .filter(|(_, m)| m.kind == MON_PONGGO)
                .map(|(e, _)| e).collect();
            for e in ponggos { self.entities.world.despawn(e); }
        }
        self.combat.slash = 0.0; self.guard.skill_t = 0.0; self.guard.counter_swing = false;
        self.guard.dash_t = 0.0; self.guard.dash_buf = 0.0;
        self.clear_spear_dash();
        self.clear_mage_cast(); // cast tidak menyeberang teleport
        self.guard.heal_buf = 0.0;
                                reset_skill_buffers(&mut self.guard.skill_buf,
                            &mut self.guard.skill2_buf);
        // perahu pulang ke dermaga desa: fast travel dari pulau
        // tidak boleh meninggalkan satu-satunya perahu terdampar
        // tanpa jalan kembali (tidak ada renang/recall lain)
        let boat_home = boat_spawn(self.world.seed);
        let boat_moved = (self.world.boat.pos - boat_home.pos)
            .length() > 1.0;
        self.world.boat = boat_home;
        let pos = vec2(tile.0 as f32 * T + 16.0, (tile.1 + 1) as f32 * T - 2.0);
        self.player.hero_pos[self.player.leader] = pos;
        self.player.hero_pos[1 - self.player.leader] = pos - vec2(42.0, 0.0);
        if blocked(self.player.hero_pos[1 - self.player.leader]) {
            self.player.hero_pos[1 - self.player.leader] = pos;
        }
        self.player.vel = vec2(0.0, 0.0);
        self.player.follower_vel = vec2(0.0, 0.0);
        self.player.trail.clear();
        self.snap_cam_focus(pos);
        self.snap_camera_dist(); // fast travel: yaw tetap
        self.snap_weather(); // cuaca biome tujuan, bukan asal
        self.entities.world.clear_projs();
        self.entities.world.clear_fx(); // FX asal tidak ikut teleport
        self.companion.volley = 0;
        self.progress.fish_state = FishState::Idle;
        self.progress.invuln = self.progress.invuln.max(1.0);
        self.cancel_bow_draw();
        // buff/combo tidak menyeberang fast travel (cd tetap)
        self.guard.combo_step = 0; self.guard.combo_t = 0.0;
        self.guard.bow_fire_t = 0.0; self.guard.rage_t = 0.0;
        self.guard.counter_t = 0.0;
        self.combat.atk_gate = true;
        self.settings.map_open = false;
        self.settings.map_confirm = None;
        self.settings.map_confirm_tile = None;
        self.settings.map_msg.clear();
        self.show_banner(if boat_moved {
            format!("{banner} Perahu kembali ke dermaga desa.")
        } else { banner }, 2.4, BANNER_NORMAL);
        self.play_sfx(SND_BLIP, 0.9);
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
        if self.world.boat.aboard {
            self.settings.map_msg =
                "Turun dari perahu dulu untuk perjalanan cepat.".into();
            self.settings.map_confirm = None;
            return;
        }
        let engaged = self.engaged_near(
            self.player.hero_pos[self.player.leader], 640.0);
        if self.world.escort.is_some() {
            self.settings.map_msg =
                "Selesaikan antar penghuni dulu, atau batalkan quest-nya.".into();
            self.settings.map_confirm = None;
            return;
        }
        let node_count = with_world(|w| w.nodes.len());
        if !can_fast_travel(dest, node_count, engaged,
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
        if self.world.boat.aboard {
            self.settings.map_msg =
                "Turun dari perahu dulu untuk perjalanan cepat.".into();
            self.settings.map_confirm_tile = None;
            return;
        }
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
        match with_world(|w| free_travel_dest(w, tile.0, tile.1)) {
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
        let (mx, my, size, panel, close, ..) =
            map_layout(fr.view_w, fr.s, fr.oy);
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
            Color::new(0.02, 0.03, 0.12, 0.66));
        draw_rectangle(panel.0, panel.1, panel.2, panel.3,
            Color::new(0.05, 0.08, 0.30, 0.97));
        draw_rectangle_lines(panel.0, panel.1, panel.2, panel.3,
            3.0 * fr.s, Color::new(1.0, 0.92, 0.55, 1.0));
        let hero = self.player.hero_pos[self.player.leader];
        let bi = biome((hero.x / T) as i32, (hero.y / T) as i32);
        // judul singkat + subjudul muat panel (dulu satu baris
        // panjang meluber keluar panel, glyph pisah tofu)
        draw_text("Peta", mx, my - 16.0 * fr.s, 26.0 * fr.s, WHITE);
        ui_text_fit(&format!("Kamu di {} (zona Lv{}) | Koin {}",
                BIOME_NAMES[bi.min(BIOME_COUNT - 1)],
                zone_level(hero.length() / T, bi, ground_y(hero)),
                self.progress.koin),
            mx + 74.0 * fr.s, my - 16.0 * fr.s, 16.0 * fr.s,
            size - 150.0 * fr.s, Color::new(0.88, 0.93, 1.0, 1.0));
        ui_close(close, fr.s);
        if let Some((_, tex)) = &self.settings.minimap_tex {
            draw_texture_ex(tex, mx, my, WHITE, DrawTextureParams {
                dest_size: Some(vec2(size, size)), ..Default::default() });
        }
        let to_map = |tx: f32, ty: f32| vec2(
            mx + (tx + WORLD_HALF as f32) / WORLD_TILES as f32 * size,
            my + (ty + WORLD_HALF as f32) / WORLD_TILES as f32 * size);
        // hub kampus
        let hub = to_map(SPAWN_TILE.0 as f32, SPAWN_TILE.1 as f32);
        pixel_marker(hub.x, hub.y, 10.0 * fr.s, Color::new(0.91, 0.71, 0.30, 1.0));
        draw_text_outline("Kampus", hub.x + 11.0 * fr.s, hub.y + 5.0 * fr.s, 17.0 * fr.s,
            Color::new(1.0, 0.95, 0.75, 1.0));
        let nodes = with_world(|w| w.nodes.clone());
        let ponggo_vs = with_world(|w| ponggo_villages(w));
        for (i, &(nx, ny, _)) in nodes.iter().enumerate() {
            let p = to_map(nx as f32, ny as f32);
            let seen = self.world.visited & (1u32 << (i + 1)) != 0;
            if seen {
                pixel_marker(p.x, p.y, 9.0 * fr.s, Color::new(0.35, 0.95, 0.45, 1.0));
                draw_text_outline(village_name(i), p.x + 10.0 * fr.s, p.y + 5.0 * fr.s,
                    16.0 * fr.s, WHITE);
            } else {
                pixel_marker(p.x, p.y, 8.0 * fr.s, Color::new(0.55, 0.58, 0.65, 0.9));
                draw_text("?", p.x - 4.0 * fr.s, p.y + 5.0 * fr.s, 16.0 * fr.s, WHITE);
            }
            // dua desa Ponggo selalu ditandai ungu (tujuan
            // boss + reward terbaca; nama desa tetap rahasia
            // sampai ditemukan)
            if ponggo_vs.contains(&i) {
                pixel_ring(p.x, p.y, 13.0 * fr.s, Color::new(0.72, 0.35, 0.95, 1.0));
                draw_text_outline("PONGGO", p.x + 14.0 * fr.s,
                    p.y + 18.0 * fr.s, 14.0 * fr.s,
                    Color::new(0.85, 0.60, 1.0, 1.0));
            }
        }
        // tujuan terpilih Tab/Dpad: cincin putih + nama kaki
        {
            let sel = self.settings.map_sel % (nodes.len() + 1);
            let p = if sel == 0 { hub } else {
                to_map(nodes[sel - 1].0 as f32,
                       nodes[sel - 1].1 as f32)
            };
            pixel_ring(p.x, p.y, 16.0 * fr.s, WHITE);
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
            draw_text_outline("Toko", p.x + 9.0 * fr.s, p.y + 16.0 * fr.s,
                15.0 * fr.s, Color::new(0.91, 0.71, 0.30, 1.0));
        }
        // lokasi aktif bernama di hub + desa terunjungi: titik
        // hijau kecil (pasar/masjid/kolam/sawah), nama saat dekat
        // pemain di dunia (label 3D), di peta cukup penanda
        for poi in &self.world.pois {
            let seen = poi.node == 0
                || self.world.visited & (1u32 << poi.node) != 0;
            if !seen { continue; }
            let p = to_map(poi.tile.0 as f32, poi.tile.1 as f32);
            pixel_marker(p.x, p.y, 5.5 * fr.s, Color::new(0.45, 0.95, 0.55, 0.95));
        }
        // penanda perahu: segitiga cokelat + label (terlihat
        // walau pemain jauh, supaya perahu tidak pernah hilang)
        {
            let bp = to_map(self.world.boat.pos.x / T,
                            self.world.boat.pos.y / T);
            draw_triangle(bp + vec2(0.0, -9.0 * fr.s),
                          bp + vec2(-7.0 * fr.s, 7.0 * fr.s),
                          bp + vec2(7.0 * fr.s, 7.0 * fr.s),
                          Color::new(0.62, 0.40, 0.22, 1.0));
            draw_triangle_lines(bp + vec2(0.0, -9.0 * fr.s),
                          bp + vec2(-7.0 * fr.s, 7.0 * fr.s),
                          bp + vec2(7.0 * fr.s, 7.0 * fr.s),
                          2.0 * fr.s, BLACK);
            draw_text_outline("Perahu", bp.x + 10.0 * fr.s,
                      bp.y + 5.0 * fr.s, 15.0 * fr.s,
                      Color::new(0.95, 0.85, 0.65, 1.0));
        }
        // penanda PONGGO aktif: lingkaran ungu + label (boss
        // malam tidak pernah hilang dari peta saat bertarung)
        for (e, m) in self.entities.world.monster.iter() {
            if m.kind != MON_PONGGO { continue; }
            let mp = self.entities.world.pos_of(e);
            let p = to_map(mp.x / T, mp.y / T);
            pixel_marker(p.x, p.y, 12.0 * fr.s, Color::new(0.62, 0.25, 0.85, 1.0));
            pixel_ring(p.x, p.y, 14.0 * fr.s, Color::new(1.0, 0.45, 0.40, 1.0));
            draw_text_outline("PONGGO", p.x + 13.0 * fr.s, p.y + 5.0 * fr.s,
                      16.0 * fr.s, Color::new(0.92, 0.70, 1.0, 1.0));
        }
        // penanda quest aktif: Q ungu di tujuan (visit/escort) atau
        // di pemberi (antar/usir slime, emas bila siap diserahkan)
        if let Some(q) = self.progress.quest {
            let qt = if matches!(q.kind, QUEST_VISIT | QUEST_ESCORT) {
                q.target } else { q.giver };
            let p = to_map(qt.0 as f32, qt.1 as f32);
            let ready = quest_ready_at_giver(&q,
                self.progress.bahan, self.progress.ikan);
            pixel_marker(p.x, p.y, 12.0 * fr.s,
                if ready { Color::new(1.0, 0.80, 0.25, 1.0) }
                else { Color::new(0.62, 0.38, 0.95, 1.0) });
            draw_text("Q", p.x - 5.0 * fr.s, p.y + 6.0 * fr.s,
                17.0 * fr.s, WHITE);
        }
        // penanda titik bebas yang menunggu konfirmasi
        if let Some(tile) = self.settings.map_confirm_tile {
            let p = to_map(tile.0 as f32, tile.1 as f32);
            pixel_ring(p.x, p.y, 12.0 * fr.s, Color::new(1.0, 0.45, 0.35, 1.0));
            draw_line(p.x - 7.0 * fr.s, p.y, p.x + 7.0 * fr.s, p.y,
                3.0 * fr.s, Color::new(1.0, 0.45, 0.35, 1.0));
            draw_line(p.x, p.y - 7.0 * fr.s, p.x, p.y + 7.0 * fr.s,
                3.0 * fr.s, Color::new(1.0, 0.45, 0.35, 1.0));
        }
        // peta selalu utara-di-atas; label U + baji arah kamera
        draw_text("U", mx + size / 2.0 - 6.0 * fr.s,
                  my + 20.0 * fr.s, 18.0 * fr.s,
                  Color::new(1.0, 0.92, 0.55, 1.0));
        // pemain: titik putih berdenyut + cincin
        let pp = to_map(self.player.hero_pos[self.player.leader].x / T,
                        self.player.hero_pos[self.player.leader].y / T);
        {
            // baji pandangan kamera (utara peta = -y layar)
            let fwd = cam_forward2(self.player.cam_yaw_s);
            let side = vec2(-fwd.y, fwd.x);
            let tip = pp + fwd * 30.0 * fr.s;
            draw_triangle(tip,
                pp + side * 11.0 * fr.s - fwd * 4.0 * fr.s,
                pp - side * 11.0 * fr.s - fwd * 4.0 * fr.s,
                Color::new(1.0, 0.92, 0.55, 0.55));
        }
        let pulse = 7.0 + (fr.time * 5.0).sin() * 2.0;
        pixel_marker(pp.x, pp.y, 8.0 * fr.s, WHITE);
        pixel_ring(pp.x, pp.y, (pulse + 3.0) * fr.s,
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
            ui_text_fit(&format!("Perjalanan cepat ke {}?", name),
                mx, foot_y, 21.0 * fr.s, size,
                Color::new(1.0, 0.96, 0.75, 1.0));
            ui_text_fit(&cost_text, mx, foot_y + 26.0 * fr.s,
                19.0 * fr.s, size, Color::new(0.91, 0.71, 0.30, 1.0));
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
            let sel = self.settings.map_sel % (nodes.len() + 1);
            let sel_name = if sel == 0 { "Kampus Hikari".into() }
                else if self.world.visited & (1u32 << sel) != 0 {
                    format!("Desa {}", village_name(sel - 1))
                } else { "Desa belum ditemukan".into() };
            // legenda penanda: bentuk + label, bukan warna saja
            let legend: [(&str, Color); 6] = [
                ("Kamu", WHITE),
                ("Desa", Color::new(0.35, 0.95, 0.45, 1.0)),
                ("Toko", Color::new(1.0, 0.72, 0.20, 1.0)),
                ("Perahu", Color::new(0.95, 0.85, 0.65, 1.0)),
                ("Ponggo", Color::new(0.85, 0.60, 1.0, 1.0)),
                ("Tugas", Color::new(1.0, 0.80, 0.25, 1.0)),
            ];
            let mut lx = mx;
            for (label, col) in legend {
                pixel_marker(lx + 7.0 * fr.s, foot_y - 5.0 * fr.s,
                             6.0 * fr.s, col);
                draw_text(label, lx + 16.0 * fr.s, foot_y,
                    14.5 * fr.s, Color::new(0.92, 0.95, 1.0, 1.0));
                lx += 24.0 * fr.s + measure_text(label, None,
                    (14.5 * fr.s) as u16, 1.0).width;
            }
            let msg = if !self.settings.map_msg.is_empty() {
                self.settings.map_msg.clone()
            } else if DESKTOP {
                format!("Tujuan: {}. Ketuk desa/titik untuk perjalanan cepat, atau Tab pilih lalu Enter.",
                        sel_name)
            } else {
                format!("Tujuan: {}. Ketuk desa atau titik mana pun untuk perjalanan cepat.",
                        sel_name)
            };
            ui_text_fit(&msg, mx, foot_y + 26.0 * fr.s, 16.0 * fr.s,
                size, Color::new(1.0, 0.96, 0.75, 1.0));
        }
    }
    fn map_confirm_rects(&self, fr: &Frame)
        -> ((f32, f32, f32, f32), (f32, f32, f32, f32)) {
        let (.., yes, no) = map_layout(fr.view_w, fr.s, fr.oy);
        (yes, no)
    }


    // geometri panel toko: (x, y, lebar) piksel layar
    fn shop_rect(&self, fr: &Frame) -> (f32, f32, f32) {
        let w = (680.0 * fr.s).min(screen_width() * 0.94);
        ((screen_width() - w) / 2.0, fr.oy + 3.0 * fr.s, w)
    }
    // 11 baris (termasuk upgrade senjata) muat 480 unit:
    // kepala 70, baris 28+4, kaki 52
    fn shop_row_rect(&self, fr: &Frame, i: usize) -> (f32, f32, f32, f32) {
        let (x, y, w) = self.shop_rect(fr);
        (x + 16.0 * fr.s, y + (70.0 + i as f32 * 29.0) * fr.s,
         w - 32.0 * fr.s, 25.0 * fr.s)
    }
    // label baris toko dinamis: pakaian menampilkan nama berikut
    // + harga (atau gratis ganti bila sudah dimiliki)
    fn shop_row_label(&self, a: ShopAction, stock: ShopStock) -> String {
        if a == ShopAction::UpgradeSenjata {
            let tier = self.progress.weapon_up[self.progress.weapon];
            let name = WEAPONS[self.progress.weapon].0;
            return if tier >= UPGRADE_MAX {
                format!("Upgrade {} +{} (maks)", name, tier)
            } else if self.progress.weapon == 3 {
                // mage: orb utama hanya 3/4 bonus total (floor),
                // +1 upgrade bisa orb +0; skill elemen +1 penuh.
                // Sebut keduanya, bukan "+1 damage" generik.
                let (koin, inti) = upgrade_cost(tier).unwrap_or((0, 0));
                let orb = mage_upgrade_orb_gain(
                    level_damage_bonus(self.progress.level) + tier);
                format!("Upgrade {} +{}->+{} orb+{} skill+1: {} koin+{} inti ({})",
                    name, tier, tier + 1, orb, koin, inti,
                    self.progress.inti)
            } else {
                let (koin, inti) = upgrade_cost(tier).unwrap_or((0, 0));
                format!("Upgrade {} +{} -> +{}: {} koin + {} inti (inti {})",
                    name, tier, tier + 1, koin, inti, self.progress.inti)
            };
        }
        if matches!(a, ShopAction::BeliPacul | ShopAction::BeliSekop | ShopAction::BeliObor) {
            let tool = match a { ShopAction::BeliPacul => 1, ShopAction::BeliSekop => 2, _ => 3 };
            return if tool_owned(self.progress.tool_owned, tool) {
                format!("{}: sudah punya (pasang dari Tas)", TOOLS[tool])
            } else {
                format!("Beli {} ({}) - {} koin", TOOLS[tool],
                        if tool == 3 { "pandangan malam lebih jauh" }
                        else { "alat gali, tombol Gali muncul" },
                        rep_price(match tool { 1 => HARGA_PACUL,
                            2 => HARGA_SEKOP, _ => HARGA_OBOR },
                            self.shop_rep()))
            };
        }
        let hero = match a {
            ShopAction::OutfitMuse => 0,
            ShopAction::OutfitHana => 1,
            _ => return a.label_stock_rep(stock, self.shop_rep()),
        };
        let cur = self.progress.outfit_sel[hero];
        let next = outfit_next(cur);
        let price = if outfit_owned(self.progress.outfit_owned[hero], next) {
            "gratis ganti".to_string()
        } else {
            format!("{} koin", OUTFIT_PRICES[next])
        };
        format!("Pakaian {}: {} -> {} ({})",
                if hero == 0 { "Muse" } else { "Hana" },
                OUTFITS[hero][cur].name, OUTFITS[hero][next].name, price)
    }
    fn shop_confirm_rects(&self, fr: &Frame)
        -> ((f32, f32, f32, f32), (f32, f32, f32, f32)) {
        let (x, y, w) = self.shop_rect(fr);
        let by = y + (70.0 + 12.0 * 29.0 + 6.0) * fr.s;
        let bw = (w - 44.0 * fr.s) / 2.0;
        ((x + 16.0 * fr.s, by, bw, 42.0 * fr.s),
         (x + 28.0 * fr.s + bw, by, bw, 42.0 * fr.s))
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
    fn shop_rep(&self) -> i32 {
        // reputasi desa warung ini (node penghuninya) menentukan harga
        let node = self.shopkeeper().map_or(0, |r| r.node);
        self.world.rep.get(node).copied().unwrap_or(0)
    }
    fn shop_index(&self) -> Option<usize> {
        let interior = self.world.interior.as_ref()?;
        self.world.shops.iter().position(|b| *b == interior.building)
    }
    fn apply_shop(&mut self, a: ShopAction) {
        // upgrade senjata terpasang: koin + inti monster (grinding)
        if a == ShopAction::UpgradeSenjata {
            let tier = self.progress.weapon_up[self.progress.weapon];
            // kenaikan orb mage dihitung SEBELUM tier naik
            let orb_gain = mage_upgrade_orb_gain(
                level_damage_bonus(self.progress.level) + tier);
            match upgrade_buy(self.progress.koin, self.progress.inti, tier) {
                Ok((koin, inti, next)) => {
                    self.progress.koin = koin;
                    self.progress.inti = inti;
                    self.progress.weapon_up[self.progress.weapon] = next;
                    self.settings.shop_msg =
                        if self.progress.weapon == 3 {
                            format!("{} kini +{}: orb utama +{}, skill +1. Koin {} - Inti {}",
                                WEAPONS[self.progress.weapon].0, next,
                                orb_gain, koin, inti)
                        } else {
                            format!("{} kini +{} damage. Koin {} - Inti {}",
                                WEAPONS[self.progress.weapon].0, next,
                                koin, inti)
                        };
                    self.play_sfx(SND_COIN, 0.95);
                }
                Err(msg) => {
                    self.settings.shop_msg = msg.into();
                    self.play_sfx(SND_HIT, 0.4);
                }
            }
            self.settings.shop_confirm = None;
            return;
        }
        // alat gali: beli sekali, langsung terpasang (tombol
        // Gali muncul); lepas/ganti alat dari Tas
        if matches!(a, ShopAction::BeliPacul | ShopAction::BeliSekop | ShopAction::BeliObor) {
            let tool = match a { ShopAction::BeliPacul => 1, ShopAction::BeliSekop => 2, _ => 3 };
            match tool_buy(self.progress.koin,
                           self.progress.tool_owned, tool,
                           self.shop_rep()) {
                Ok((koin, mask, eq)) => {
                    self.progress.koin = koin;
                    self.progress.tool_owned = mask;
                    self.progress.tool_equipped = eq;
                    self.settings.shop_msg = format!(
                        "{} terpasang. {} Koin {}", TOOLS[tool],
                        if tool == 3 { "Obor menyala: malam lebih jauh." }
                        else { "Tombol Gali kini muncul." }, koin);
                    self.play_sfx(SND_COIN, 0.85);
                }
                Err(msg) => {
                    self.settings.shop_msg = msg.into();
                    self.play_sfx(SND_HIT, 0.4);
                }
            }
            self.settings.shop_confirm = None;
            return;
        }
        // pakaian: beli sekali / ganti gratis, langsung dipakai
        if matches!(a, ShopAction::OutfitMuse | ShopAction::OutfitHana) {
            let hero = if a == ShopAction::OutfitMuse { 0 } else { 1 };
            let next = outfit_next(self.progress.outfit_sel[hero]);
            match outfit_buy(self.progress.koin,
                             self.progress.outfit_owned[hero], next) {
                Ok((koin, mask)) => {
                    self.progress.koin = koin;
                    self.progress.outfit_owned[hero] = mask;
                    self.progress.outfit_sel[hero] = next;
                    self.settings.shop_msg = format!(
                        "{} sekarang memakai {}. Koin {}",
                        HEROES[hero], OUTFITS[hero][next].name, koin);
                    self.play_sfx(SND_COIN, 0.85);
                }
                Err(msg) => {
                    self.settings.shop_msg = msg.into();
                    self.play_sfx(SND_HIT, 0.4);
                }
            }
            self.settings.shop_confirm = None;
            return;
        }
        let before = Wallet { koin: self.progress.koin,
            bahan: self.progress.bahan, ikan: self.progress.ikan,
            hp: self.progress.hp,
            max_hp: max_hp(self.progress.level) };
        let Some(idx) = self.shop_index() else { return };
        let stock = self.world.stocks.get(idx).copied()
            .unwrap_or_else(|| self.world.shops.get(idx)
                .map_or_else(|| initial_stock(self.world.seed, 0, 0),
                    |b| initial_stock(self.world.seed, b.x, b.y)));
        match shop_trade_rep(before, stock, a, self.shop_rep()) {
            Ok((w, st)) => {
                if idx < self.world.stocks.len() {
                    self.world.stocks[idx] = st;
                }
                self.progress.koin = w.koin;
                self.progress.bahan = w.bahan;
                self.progress.ikan = w.ikan;
                self.progress.hp = w.hp;
                self.settings.shop_msg = format!(
                    "Berhasil. Koin {} - Bahan {} - Ikan {} - HP {}/{}",
                    w.koin, w.bahan, w.ikan, w.hp, w.max_hp);
                self.play_sfx(
                    if matches!(a, ShopAction::BeliNasi
                                | ShopAction::BeliIkanBakar) {
                        SND_EAT
                    } else { SND_COIN }, 0.9);
            }
            Err(msg) => {
                self.settings.shop_msg = msg.into();
                self.play_sfx(SND_HIT, 0.4);
            }
        }
        self.settings.shop_confirm = None;
    }
    // overlay toko warung (game-ui-ux: baris target besar, harga +
    // dompet selalu terlihat, konfirmasi sebelum transaksi)
    fn draw_shop(&mut self, fr: &Frame) {
        let (x, y, w) = self.shop_rect(fr);
        let h = (70.0 + 12.0 * 29.0 + 52.0) * fr.s;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
            Color::new(0.02, 0.03, 0.12, 0.66));
        draw_rectangle(x, y, w, h, Color::new(0.05, 0.08, 0.30, 0.98));
        draw_rectangle_lines(x, y, w, h, 3.0 * fr.s,
            Color::new(1.0, 0.92, 0.55, 1.0));
        let keeper = self.shopkeeper();
        let name = keeper.map_or("Pedagang", |r| RESIDENT_NAMES[r.name]);
        let lines = shopkeeper_lines(name);
        draw_text(&format!("Warung {}", name), x + 16.0 * fr.s,
            y + 30.0 * fr.s, 26.0 * fr.s, WHITE);
        draw_text("X", x + w - 34.0 * fr.s, y + 30.0 * fr.s, 26.0 * fr.s,
            Color::new(1.0, 0.75, 0.65, 1.0));
        draw_text(&lines[0], x + 16.0 * fr.s, y + 46.0 * fr.s,
            15.0 * fr.s, Color::new(0.88, 0.93, 1.0, 1.0));
        draw_text(&format!("Koin {} - Bahan {} - Ikan {} - Inti {} - HP {}/{} - {}",
            self.progress.koin, self.progress.bahan,
            self.progress.ikan, self.progress.inti, self.progress.hp,
            max_hp(self.progress.level),
            rep_price_note(self.shop_rep())),
            x + 16.0 * fr.s, y + 64.0 * fr.s, 16.0 * fr.s,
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
            if self.settings.menu_sel % 12 == i {
                draw_rectangle_lines(r.0 - 3.0 * fr.s, r.1 - 3.0 * fr.s,
                    r.2 + 6.0 * fr.s, r.3 + 6.0 * fr.s, 3.0 * fr.s, WHITE);
            }
            draw_text(&self.shop_row_label(*a, stock), r.0 + 14.0 * fr.s,
                r.1 + r.3 / 2.0 + 6.0 * fr.s, 18.0 * fr.s, WHITE);
        }
        if let Some(a) = self.settings.shop_confirm {
            draw_text(&format!("{}?", self.shop_row_label(a, stock)), x + 16.0 * fr.s,
                y + (70.0 + 12.0 * 29.0 - 2.0) * fr.s, 16.0 * fr.s,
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
                y + (70.0 + 12.0 * 29.0 + 24.0) * fr.s, 16.0 * fr.s,
                Color::new(0.88, 0.93, 1.0, 1.0));
        }
    }


    // ---- interaksi sosial warga aktif (RDR2 versi RPG):
    // panel 4 pilihan saat dekat warga: Sapa / Tanya / Bantu
    // (beri 1 bahan atau ikan) / Ejek. Reaksi mood+reputasi
    // murni di content::social_react; di sini konsumsi item,
    // anti-farm harian, state kabur/kesal/melambai.
    fn social_rect(&self, fr: &Frame) -> (f32, f32, f32) {
        let w = (640.0 * fr.s).min(screen_width() * 0.94);
        ((screen_width() - w) / 2.0, fr.oy + 26.0 * fr.s, w)
    }
    fn social_row_rect(&self, fr: &Frame, i: usize)
        -> (f32, f32, f32, f32) {
        let (x, y, w) = self.social_rect(fr);
        (x + 16.0 * fr.s, y + (150.0 + i as f32 * 52.0) * fr.s,
         w - 32.0 * fr.s, 45.0 * fr.s)
    }
    // NPC kena senjata pemain: tidak pernah mati (esensial
    // quest/toko aman dari soft-lock) -- HP lantai 1, kalah =
    // kabur/menyerah. Warga damai yang dipukul membela diri
    // (anak kabur), reputasi desa turun. Bandit tanpa reputasi.
    // cleanup respawn bersama semua jalur kematian
    fn death_cleanup(&mut self) {
            self.world.escort = None; // penghuni pulang; quest tetap
            self.world.resident = None;
            self.world.resident_up = None;
            self.world.interior = None;
            set_interior(None);
            self.settings.map_open = false;
            self.entities.world.clear_slimes(); self.entities.world.clear_projs();
            self.entities.world.clear_fx(); // FX tempat mati tidak ikut respawn
            self.companion.volley = 0; self.companion.callout_t = 0.0;
            self.guard.parry_t = 0.0; self.guard.counter_t = 0.0; self.player.follower_vel = vec2(0.0, 0.0);
            self.guard.blocking = false; self.guard.block_armed = false;
            self.guard.stamina = STAMINA_MAX; self.guard.guard_break_t = 0.0;
            self.guard.combo_step = 0; self.guard.combo_t = 0.0;
            self.combat.slash = 0.0; self.guard.skill_t = 0.0; self.guard.counter_swing = false;
            self.cancel_bow_draw(); // mati saat menarik: respawn tanpa panah bocor
            self.clear_mage_cast(); // cast belum release batal saat tumbang
            self.guard.skill_buf = 0.0; self.guard.skill2_buf = 0.0;
            self.guard.heal_buf = 0.0; // elemen+cooldown mage tetap
            self.guard.sword_buff_t = [0.0; 2]; // buff hilang saat tumbang, cooldown tetap
            // stance dua tangan tidak disimpan: reset 1T saat
            // tumbang / ganti senjata / muat save (README-LINUX)
            self.guard.twohand = false;
            self.guard.twohand_blend = 0.0;
            self.guard.twohand_t = 0.0;
            self.guard.block_stun_t = 0.0;
            self.guard.anti_pending = false;
            self.guard.twohand_buf = 0.0;
            self.guard.guard_queue = false;
            self.guard.rage_t = 0.0; // Rage hilang saat tumbang, cooldown tetap
            self.guard.bow_fire_t = 0.0; // Api juga hilang, cd tetap
            self.guard.bow_gap_t = 0.0; // respawn tanpa jeda basi
            self.clear_spear_dash();
            self.combat.atk_buf = 0.0;
            self.combat.fov_kick_t = 0.0;
            self.combat.fov_kick_deg = 0.0;
            self.combat.atk_gate = true; // Serang ditahan saat mati != serangan respawn
            self.guard.dash_t = 0.0; self.guard.dash_buf = 0.0;
            self.companion.dash_t = 0.0;
            self.guard.dash_ghosts.clear();
            self.progress.fish_state = FishState::Idle;
            // kedua situs respawn memindah hero_pos ke spawn
            // sebelum cleanup ini: cuaca kampus, bukan biome
            // tempat mati (interior sudah dibersihkan di atas)
            self.snap_weather();
    }
    // burst orb utama (Lv20/30) + rantai Petir: kena monster
    // DAN NPC/bandit di dalam visualnya, dari sumber monster
    // maupun NPC (rantai NPC -> monster/NPC terdekat). Target
    // disaring SEBELUM dipilih (hidup, belum kena volley/burst,
    // tidak di balik dinding, NPC bukan dari interior); klaim
    // volley_fx di kedua jenis target. Damage 1 + efek elemen
    // tanpa root (root hanya orb utama/skill langsung).
    // direct_npc: (indeks, outcome) NPC yang kena orb utama
    // langsung (banner individunya ditahan pemanggil). Semua
    // outcome NPC burst/rantai + langsung DIKEMBALIKAN ke
    // pemanggil untuk digabung ringkasan kipas orb satu frame
    // (NpcFanSummary), termasuk total reputasi yang turun --
    // banner sendiri di sini akan menimpa/ditimpa kena orb
    // samping frame yang sama. Suara hit proyektil pemanggil
    // adalah satu suara frame ini (tidak ditumpuk).
    #[allow(clippy::too_many_arguments)]
    fn mage_burst_chain(&mut self, center: Vec2, el: u8,
            burst: f32, volley: u32, source_idx: usize,
            twohand: bool,
            exclude_e: Option<Entity>, exclude_vi: Option<usize>,
            direct_npc: Option<(usize, NpcHitOutcome)>)
        -> Vec<(usize, NpcHitOutcome)> {
        let mut npc_hits: Vec<(usize, NpcHitOutcome)> =
            Vec::new();
        if let Some(hit) = direct_npc { npc_hits.push(hit); }
        if burst > 0.0 {
            let ec = element_col(el);
            let col = Color::new(ec.0, ec.1, ec.2, 1.0);
            for i in 0..20 {
                let a = i as f32 * std::f32::consts::TAU / 20.0;
                self.entities.world.spawn_particle(
                    center + vec2(a.cos(), a.sin()) * burst,
                    vec2(0.0, -40.0), 0.4, col);
            }
            for j in 0..self.entities.world.ai.len() {
                let e2 = self.entities.world.ai.entity_at(j);
                if Some(e2) == exclude_e { continue; }
                let p2 = self.entities.world.pos_of(e2);
                let fb = self.entities.world.feedback
                    .get_or_default(e2);
                if !mage_aoe_hits(center, burst, p2, false)
                    || !mage_fx_eligible(fb.volley_hit,
                        fb.volley_fx, volley,
                        shot_blocked(center, p2 - vec2(0.0, 10.0)),
                        self.entities.world.health
                            .get_or_default(e2).hp > 0) {
                    continue;
                }
                if volley != 0 {
                    self.entities.world.feedback.with_mut(e2,
                        |fb| fb.volley_fx = volley);
                }
                let k2 = self.entities.world.monster
                    .get_or_default(e2).kind;
                let (dmg, acc) = mage_element_damage(1, k2, el,
                    fb.weak_acc);
                self.entities.world.feedback.with_mut(e2,
                    |fb| fb.weak_acc = acc);
                hit_enemy(&mut self.entities.world, e2, dmg,
                    (p2 - center).normalize_or_zero(),
                    mage_knockback(el), el == 2);
                apply_element_effect(&mut self.entities.world, e2,
                    el, mage_effect_total(
                        mage_effect_scale(k2, el), 1.0), twohand,
                    false);
            }
            if self.world.interior.is_none() {
                for vi in 0..self.world.villagers.len() {
                    if Some(vi) == exclude_vi { continue; }
                    let vp = self.world.villagers[vi].pos;
                    let v = &self.world.villagers[vi];
                    if !mage_aoe_hits(center, burst, vp, false)
                        || !mage_fx_eligible(v.volley_hit,
                            v.volley_fx, volley,
                            shot_blocked(center,
                                vp - vec2(0.0, 10.0)), true) {
                        continue;
                    }
                    if volley != 0 {
                        self.world.villagers[vi].volley_fx = volley;
                    }
                    let was_windup =
                        self.world.villagers[vi].state == 6;
                    if let Some(o) = self.hurt_npc_outcome(vi, 1,
                            (vp - center).normalize_or_zero(),
                            true, false) {
                        npc_hits.push((vi, o));
                        apply_npc_element(
                            &mut self.world.villagers[vi], el,
                            mage_effect_total(1.0, 1.0), twohand,
                            false, was_windup);
                    }
                }
            }
        }
        if el == 2 {
            // posisi gabungan: monster lalu NPC, indeks sumber
            // dari pemanggil (sidx monster / ai_len+vi NPC)
            let ai_len = self.entities.world.ai.len();
            let mut positions: Vec<Vec2> = (0..ai_len).map(|j| {
                self.entities.world.pos_of(
                    self.entities.world.ai.entity_at(j))
            }).collect();
            positions.extend(self.world.villagers.iter()
                .map(|v| v.pos));
            let eligible: Vec<bool> = positions.iter().enumerate()
                .map(|(j, p2)| {
                    if j < ai_len {
                        let e2 = self.entities.world.ai
                            .entity_at(j);
                        let fb = self.entities.world.feedback
                            .get_or_default(e2);
                        j != source_idx
                            && (*p2 - center).length()
                                <= MAGE_CHAIN_RANGE
                            && mage_fx_eligible(fb.volley_hit,
                                fb.volley_fx, volley,
                                shot_blocked(center,
                                    *p2 - vec2(0.0, 10.0)),
                                self.entities.world.health
                                    .get_or_default(e2).hp > 0)
                    } else if self.world.interior.is_some() {
                        false
                    } else {
                        let v = &self.world.villagers[j - ai_len];
                        j != source_idx
                            && (*p2 - center).length()
                                <= MAGE_CHAIN_RANGE
                            && mage_fx_eligible(v.volley_hit,
                                v.volley_fx, volley,
                                shot_blocked(center,
                                    *p2 - vec2(0.0, 10.0)), true)
                    }
                }).collect();
            if let Some(j) = mage_chain_target(&positions,
                                               source_idx, &eligible) {
                for t in 0..8 {
                    let f = t as f32 / 8.0;
                    self.entities.world.spawn_particle(
                        center + (positions[j] - center) * f
                            - vec2(0.0, 12.0),
                        vec2(0.0, -30.0), 0.3,
                        Color::new(0.85, 0.92, 1.0, 1.0));
                }
                let dir = (positions[j] - center)
                    .normalize_or_zero();
                if j < ai_len {
                    let e2 = self.entities.world.ai.entity_at(j);
                    if volley != 0 {
                        self.entities.world.feedback.with_mut(e2,
                            |fb| fb.volley_fx = volley);
                    }
                    let k2 = self.entities.world.monster
                        .get_or_default(e2).kind;
                    let acc = self.entities.world.feedback
                        .get_or_default(e2).weak_acc;
                    let (dmg, acc) = mage_element_damage(
                        MAGE_CHAIN_DAMAGE, k2, el, acc);
                    self.entities.world.feedback.with_mut(e2,
                        |fb| fb.weak_acc = acc);
                    hit_enemy(&mut self.entities.world, e2, dmg,
                        dir, mage_knockback(el), true);
                    apply_element_effect(
                        &mut self.entities.world, e2, el,
                        mage_effect_total(
                            mage_effect_scale(k2, el), 1.0),
                        twohand, false);
                } else {
                    let vi = j - ai_len;
                    if volley != 0 {
                        self.world.villagers[vi].volley_fx = volley;
                    }
                    let was_windup =
                        self.world.villagers[vi].state == 6;
                    if let Some(o) = self.hurt_npc_outcome(vi,
                            MAGE_CHAIN_DAMAGE, dir, true, false) {
                        npc_hits.push((vi, o));
                        apply_npc_element(
                            &mut self.world.villagers[vi], el,
                            mage_effect_total(1.0, 1.0), twohand,
                            false, was_windup);
                    }
                }
            }
        }
        npc_hits
    }
    fn hurt_npc(&mut self, idx: usize, dmg: i32, dir: Vec2, by_player: bool) -> bool {
        self.hurt_npc_ex(idx, dmg, dir, by_player, true)
    }
    fn hurt_npc_ex(&mut self, idx: usize, dmg: i32, dir: Vec2, by_player: bool, announce: bool) -> bool {
        self.hurt_npc_outcome(idx, dmg, dir, by_player, announce)
            .is_some()
    }
    // seperti hurt_npc_ex, tapi mengembalikan outcome untuk
    // ringkasan AoE (announce=false: banner/suara digabung
    // pemanggil jadi satu per cast)
    fn hurt_npc_outcome(&mut self, idx: usize, dmg: i32, dir: Vec2, by_player: bool, announce: bool) -> Option<NpcHitOutcome> {
        if idx >= self.world.villagers.len() || self.world.interior.is_some() { return None; } // warga global tak kena dari koordinat lokal interior
        let (bandit, node, age, name) = {
            let v = &self.world.villagers[idx];
            (v.bandit, v.node, v.age,
             RESIDENT_NAMES[v.name % RESIDENT_NAMES.len()])
        };
        // kipas 5 panah satu tembakan = satu potongan
        // reputasi/provoke: hanya kena pertama (flash masih 0)
        let fresh = self.world.villagers[idx].flash <= 0.0;
        let (surrendered, retreating) = {
            let v = &mut self.world.villagers[idx];
            v.hp = (v.hp - dmg).max(1);
            v.flash = 0.25;
            if fresh { v.provoke = v.provoke.saturating_add(2); }
            v.mood = -3;
            // root Tanah: diam total, knockback tidak menggeser
            if v.root_t <= 0.0 {
                let old = v.pos;
                v.pos += dir * 14.0;
                if blocked(v.pos) { v.pos = old; }
            }
            if v.hp * 4 <= v.max_hp || age == 1 {
                if bandit && age != 1 && !v.retreat_used {
                    // HP rendah pertama: mundur lalu melawan
                    // lagi, belum menyerah; kena berikutnya
                    // saat mundur = menyerah seperti lama
                    v.retreat_used = true;
                    v.retreat_pending = true;
                    v.state = 2; v.timer = 1.6; (false, true)
                } else {
                    v.retreat_pending = false;
                    v.state = 2; v.timer = 3.2; (true, false)
                }
            } else {
                // masuk kejar dari state lain: anti-stuck
                // mulai bersih (sudah kejar = utuh)
                (v.best_dist, v.stuck_t) = npc_stuck_entry(
                    v.state, 5, v.best_dist, v.stuck_t);
                v.state = 5; v.timer = NPC_LOS_PATIENCE;
                (false, false)
            }
        };
        let mut rep_loss = 0;
        if fresh && by_player && !bandit && node < self.world.rep.len() {
            let before = self.world.rep[node];
            self.world.rep[node] = (before - 2).max(-20);
            rep_loss = before - self.world.rep[node];
        }
        if announce {
            self.show_banner(if surrendered {
                if bandit {
                    "Bandit menyerah dan kabur!".into() }
                else if by_player {
                    format!("{name} menyerah dan kabur! Reputasi desa turun.") }
                else {
                    format!("{name} menyerah dan kabur!") }
            }
            else if retreating {
                "Bandit mundur, bersiap melawan lagi!".into() }
            else if bandit {
                "Bandit melawan!".into() }
            else if by_player {
                format!("{name} membela diri! Reputasi desa turun.") }
            else {
                format!("{name} membela diri!") }
            , 2.0, BANNER_NORMAL);
        }
        if announce {
            self.play_sfx(SND_HIT, 0.8);
        }
        Some(NpcHitOutcome { bandit, surrendered, rep_loss }) }
    fn apply_social(&mut self, idx: usize, a: SocialAction) {
        if idx >= self.world.villagers.len() {
            return;
        }
        let today = clock_day(self.world.clock);
        // Bantu butuh barang: tanpa bahan/ikan tidak ada reaksi
        if a == SocialAction::Help && self.progress.bahan <= 0 && self.progress.ikan <= 0 {
            self.settings.social_msg = "Kamu tidak membawa bahan/ikan untuk diberikan.".into();
            self.play_sfx(SND_HIT, 0.4);
            return;
        }
        // anti-farm dicek SEBELUM barang dikonsumsi: Bantu ulang
        // di hari sama tidak memakan bahan/ikan tanpa reputasi
        if a == SocialAction::Help && self.world.villagers[idx].help_day == today {
            self.settings.social_msg = "Sudah dibantu hari ini; besok lagi ya.".into();
            return;
        }
        if a == SocialAction::Help {
            if self.progress.bahan > 0 {
                self.progress.bahan -= 1;
            }
            else {
                self.progress.ikan -= 1;
            }
        }
        let (name_i, role, node, mood0, pick, place) = {
            let v = &self.world.villagers[idx];
            let place = self.world.pois.iter() .filter(|p| p.node == v.node) .min_by_key(|p| {
                let c = vec2(p.tile.0 as f32 * T, p.tile.1 as f32 * T);
                ((c - v.pos).length() * 10.0) as i32 }
            ) .map_or("desa ini".to_string(), |p| p.name.clone());
            (v.name, v.role, v.node, v.mood, v.pick, place) }
        ;
        let rep0 = self.world.rep.get(node).copied().unwrap_or(0);
        let (mood, mut rep, reaction) = social_react(mood0, rep0, a);
        // anti-farm: reputasi sapa/bantu hanya sekali per warga
        // per hari (mood tetap berubah, hubungan tidak digrind)
        let v = &mut self.world.villagers[idx];
        if (a == SocialAction::Greet && v.greet_day == today) || (a == SocialAction::Help && v.help_day == today) {
            rep = rep0;
        }
        if a == SocialAction::Greet {
            v.greet_day = today;
        }
        if a == SocialAction::Help {
            v.help_day = today;
        }
        if a == SocialAction::Antagonize {
            // ejekan berulang tidak menggerus reputasi tanpa batas
            // dalam satu panel: sesudah warga membela diri, rep berhenti
            if v.provoke >= 3 {
                rep = rep0;
            }
            v.provoke = v.provoke.saturating_add(1);
            // diejek berulang / reputasi sangat buruk: warga
            // memperingatkan dulu (state 4), lalu membela diri
            if npc_should_defend(v.provoke, rep, v.role, v.age) {
                v.state = 4;
                v.timer = 1.2;
            }
        }
        v.mood = mood;
        v.talk = true;
        let defending = v.state == 4;
        match reaction {
            Reaction::Flee => {
                v.state = 2;
                v.timer = 3.2;
                v.moving = true;
            }
            Reaction::Annoyed => {
                v.state = 3;
                v.timer = 4.0;
                v.moving = false;
            }
            Reaction::Friendly => {
                v.work = 9;
                v.timer = v.timer.max(2.2);
            }
            Reaction::Neutral => {
            }
        }
        if defending {
            v.state = 4;
            v.timer = 1.2;
            v.moving = false;
        }
        if node < self.world.rep.len() {
            self.world.rep[node] = rep;
        }
        let name = RESIDENT_NAMES[name_i % RESIDENT_NAMES.len()];
        let mut lines = social_lines(name, role, &place, phase_of(self.world.clock), mood, rep, a, pick + today as usize);
        if a == SocialAction::Ask && rep >= 8 {
            // desa ramah: petunjuk lokasi persis terdekat
            if let Some(poi) = self.world.pois.iter() .filter(|p| p.node == node && p.kind == POI_SHOP) .next().or_else(|| self.world.pois.iter() .find(|p| p.node == node && p.kind == POI_MARKET)) {
                lines.push(format!( "{name}: {} ada di dekat sini, ikuti saja jalan desa.", poi.name));
            }
        }
        self.settings.social_lines = lines;
        self.settings.social_msg = format!( "{} - {} (reputasi desa {})", name, rep_label(rep), rep);
        let voice_kind = match (a, reaction) {
            (_, Reaction::Flee) => VOICE_FLEE, (_, Reaction::Annoyed) => VOICE_ANNOYED, (SocialAction::Help, _) => VOICE_HELP, (SocialAction::Ask, _) => VOICE_ASK, _ => VOICE_GREET, }
        ;
        let rel = self.world.villagers[idx].pos - self.player.hero_pos[self.player.leader];
        if self.settings.voice_cd <= 0.0 {
            self.play_voice(voice_kind, name_i + role, 0.95, rel);
            self.settings.voice_cd = 0.9;
        }
    }
    fn draw_social(&mut self, fr: &Frame) {
        let Some(idx) = self.settings.social_open else {
            return }
        ;
        if idx >= self.world.villagers.len() {
            return;
        }
        let (x, y, w) = self.social_rect(fr);
        let h = (150.0 + 4.0 * 52.0 + 58.0) * fr.s;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.02, 0.03, 0.12, 0.55));
        draw_rectangle(x, y, w, h, Color::new(0.05, 0.08, 0.30, 0.98));
        draw_rectangle_lines(x, y, w, h, 3.0 * fr.s, Color::new(1.0, 0.92, 0.55, 1.0));
        let v = &self.world.villagers[idx];
        let rep = self.world.rep.get(v.node).copied().unwrap_or(0);
        draw_text(&format!("{} - {}", RESIDENT_NAMES[v.name % RESIDENT_NAMES.len()], RESIDENT_ROLES[v.role % RESIDENT_ROLES.len()]), x + 16.0 * fr.s, y + 36.0 * fr.s, 27.0 * fr.s, WHITE);
        draw_text("X", x + w - 34.0 * fr.s, y + 36.0 * fr.s, 27.0 * fr.s, Color::new(1.0, 0.75, 0.65, 1.0));
        let hour = clock_hour(self.world.clock);
        draw_text(&format!("{} di {} - {:02.0}:{:02.0} - {} ({})", phase_label(phase_of(self.world.clock)), v.activity.label(), hour.floor(), (hour.fract() * 60.0).floor(), rep_label(rep), rep), x + 16.0 * fr.s, y + 64.0 * fr.s, 19.0 * fr.s, Color::new(0.88, 0.93, 1.0, 1.0));
        // dialog reaksi terakhir (atau sapaan pembuka)
        let opening;
        let lines: &[String] = if self.settings.social_lines.is_empty() {
            opening = [format!("{}: Selamat {}! Ada yang bisa kubantu?", RESIDENT_NAMES[v.name % RESIDENT_NAMES.len()], phase_label(phase_of(self.world.clock)))];
            &opening }
        else {
            &self.settings.social_lines }
        ;
        for (i, line) in lines.iter().take(3).enumerate() {
            draw_text(line, x + 16.0 * fr.s, y + (92.0 + i as f32 * 24.0) * fr.s, 18.0 * fr.s, Color::new(0.92, 0.95, 1.0, 1.0));
        }
        let labels = [ "Sapa (ramah)".to_string(), "Tanya kabar / petunjuk".to_string(), format!("Bantu: beri 1 {} (bahan {} / ikan {})", if self.progress.bahan > 0 {
            "bahan" }
        else {
            "ikan" }
        , self.progress.bahan, self.progress.ikan), "Ejek (warga bisa kesal/kabur)".to_string(), ];
        for (i, label) in labels.iter().enumerate() {
            let r = self.social_row_rect(fr, i);
            draw_rectangle(r.0, r.1, r.2, r.3, if i == 3 {
                Color::new(0.42, 0.16, 0.20, 0.95) }
            else {
                Color::new(0.10, 0.30, 0.55, 0.95) }
            );
            draw_rectangle_lines(r.0, r.1, r.2, r.3, 2.5 * fr.s, Color::new(1.0, 0.92, 0.55, 1.0));
            if self.settings.menu_sel % 4 == i {
                draw_rectangle_lines(r.0 - 3.0 * fr.s, r.1 - 3.0 * fr.s, r.2 + 6.0 * fr.s, r.3 + 6.0 * fr.s, 3.0 * fr.s, WHITE);
            }
            draw_text(label, r.0 + 16.0 * fr.s, r.1 + r.3 / 2.0 + 7.0 * fr.s, 21.0 * fr.s, WHITE);
        }
        if !self.settings.social_msg.is_empty() {
            draw_text(&self.settings.social_msg, x + 16.0 * fr.s, y + (150.0 + 4.0 * 52.0 + 34.0) * fr.s, 18.0 * fr.s, Color::new(1.0, 0.96, 0.75, 1.0));
        }
    }
    // reputasi desa terdekat pemain (hub vs node) untuk HUD
    fn rep_near(&self) -> (usize, i32) {
        let p = self.player.hero_pos[self.player.leader];
        let hub_d = (p - spawn_pos()).length();
        let mut best = (0usize, hub_d);
        with_world(|w| {
            for (i, &(nx, ny, _)) in w.nodes.iter().enumerate() {
                let d = (p - vec2(nx as f32 * T, ny as f32 * T)).length();
                if d < best.1 {
                    best = (i + 1, d);
                }
            }
        }
        );
        (best.0, self.world.rep.get(best.0).copied().unwrap_or(0)) }
    // satu frame: input+timer -> (Title) -> update -> draw
    fn frame(&mut self) {
        let fr = self.begin_frame();
        self.load_pending_sfx();
        if self.progress.state == State::Splash {
            // splash AAA 5,8 dtk (TDS -> Rust -> Fajar): generasi audio tertunda
            // tetap jalan 1/frame, tema judul bunyi sejak new(); sting kartu,
            // tebasan samurai, dan jingle logo sinkron timeline splash.
            self.progress.splash_t += fr.raw_dt.min(0.1);
            let t = self.progress.splash_t;
            if t >= 2.0 && self.progress.splash_sting & 4 == 0 {
                self.progress.splash_sting |= 4;
                self.play_sfx(SND_BLIP, 0.35);
            }
            if t >= SPLASH_WORLD_START + 0.45 && self.progress.splash_sting & 1 == 0 {
                self.progress.splash_sting |= 1;
                self.play_sfx(SND_SWING, 0.8);
            }
            if t >= SPLASH_WORLD_START + 1.05 && self.progress.splash_sting & 2 == 0 {
                self.progress.splash_sting |= 2;
                self.play_sfx(SND_LEVELUP, 0.7);
            }
            let pressed = !fr.taps.is_empty() || get_last_key_pressed().is_some() || self.settings.pad_edge != 0;
            draw_splash(&self.settings.sprites, fr.s, t);
            if splash_done(t) || splash_skip(t, pressed) {
                // homescreen meneruskan scene splash: skip awal
                // mendarat di frame final yang sama, jam scene
                // tidak direset (busa/idle tidak melompat)
                self.progress.splash_t = homescreen_scene_t(t);
                self.progress.state = State::Title;
            }
            
            return;
        }
        if self.progress.state == State::Title {
            // jam scene splash diteruskan di homescreen (gerak
            // halus busa/Ponggo/idle hero tetap hidup)
            self.progress.splash_t += fr.raw_dt.min(0.1);
            self.update_ambient(&fr, false);
            // tema judul + ambient bed
            // strip log crash (game-ui-ux): persisten tiap boot sampai
            // user menghapusnya sendiri; target ketuk setinggi strip
            // penuh di tepi bawah, teks kontras tinggi + label hapus
            // eksplisit (bukan warna saja), dan ketuk di luar strip
            // tetap memulai game seperti biasa (tidak menghalangi).
            let strip_h = 54.0 * fr.s;
            let strip_y = screen_height() - strip_h;
            let dismiss = self.progress.keypad.is_none() && self.settings.panic_note.is_some() && (fr.tap_pos.map_or(false, |p| p.y >= strip_y) || is_key_pressed(KeyCode::Escape));
            if dismiss {
                if let Some(p) = panic_log_path() {
                    panic_log_clear(&p);
                }
                self.settings.panic_note = None;
                self.play_sfx(SND_BLIP, 0.6);
            }
            // strip crash digambar di bawah ini, panel judul di atasnya
            draw_title(&self.settings.sprites, fr.s, self.progress.splash_t, self.progress.title_seed, self.progress.saved.as_ref() .map(|d| (d.level, d.seed)), self.progress.title_confirm);
            if let Some(note) = &self.settings.panic_note {
                draw_rectangle(0.0, strip_y, screen_width(), strip_h, Color::new(0.45, 0.05, 0.05, 0.95));
                draw_text("Crash terakhir \u{2014} ketuk strip ini untuk menghapus \u{2715}", 12.0 * fr.s, strip_y + 21.0 * fr.s, 18.0 * fr.s, WHITE);
                // pesan dipotong pas lebar layar supaya terbaca utuh
                // di screenshot, tidak meluber keluar tepi
                let mut line = note.clone();
                while measure_text(&line, None, (16.0 * fr.s) as u16, 1.0).width > screen_width() - 24.0 * fr.s && line.pop().is_some() {
                }
                draw_text(&line, 12.0 * fr.s, strip_y + 43.0 * fr.s, 16.0 * fr.s, Color::new(1.0, 0.90, 0.90, 1.0));
            }
            // modal keypad seed: hanya keypad yang menerima input
            // (game-ui-ux screen stack); konfirmasi seed kosong/nol
            // = batal, seed pending tidak berubah. Sesudah seed
            // dipilih, tombol Mulai memakai seed itu.
            if let Some(buf) = self.progress.keypad.clone() {
                draw_keypad(&buf, self.progress.title_seed, fr.s);
                let lay = keypad_layout(screen_width(), screen_height(), fr.s);
                let mut next: Option<Option<String>> = None;
                for &tap in fr.taps.iter().take(1) {
                    if rect_hit(lay.cancel, tap) {
                        next = Some(None);
                    }
                    else if rect_hit(lay.confirm, tap) {
                        if let Some(seed) = keypad_seed(&buf) {
                            self.progress.title_seed = seed;
                            self.play_sfx(SND_BLIP, 0.8);
                        }
                        next = Some(None);
                    }
                    else if let Some(i) = (0..12) .find(|&i| rect_hit(lay.keys[i], tap)) {
                        let key = match i {
                            9 => 'C', 11 => '\u{8}', 10 => '0', _ => (b'1' + i as u8) as char, }
                        ;
                        next = Some(Some(keypad_press(&buf, key)));
                        self.play_sfx(SND_BLIP, 0.5);
                    }
                }
                let mut typed = buf.clone();
                while let Some(c) = get_char_pressed() {
                    if c.is_ascii_digit() {
                        typed = keypad_press(&typed, c);
                    }
                }
                if is_key_pressed(KeyCode::Backspace) {
                    typed = keypad_press(&typed, '\u{8}');
                }
                if typed != buf && next.is_none() {
                    next = Some(Some(typed));
                }
                if enter_pressed() {
                    if let Some(seed) = keypad_seed(&buf) {
                        self.progress.title_seed = seed;
                    }
                    next = Some(None);
                }
                if self.menu_back() {
                    next = Some(None);
                }
                if let Some(n) = next {
                    self.progress.keypad = n;
                }
                
                return;
            }
            // UI seed judul: stepper/acak/ketik angka; ada save =
            // Lanjut utama + Mulai Baru berkonfirmasi timpa
            let lay = title_layout(screen_width(), screen_height(), fr.s);
            while let Some(c) = get_char_pressed() {
                if c.is_ascii_digit() {
                    self.progress.title_seed = seed_type(self.progress.title_seed, c);
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                self.progress.title_seed = seed_type(self.progress.title_seed, '\u{8}');
            }
            let mut act: Option<&str> = None;
            for &tap in fr.taps.iter().take(1) {
                if dismiss && tap.y >= strip_y {
                    continue;
                }
                if rect_hit(lay.seed_panel, tap) {
                    act = Some("keypad");
                }
                else if rect_hit(lay.minus, tap) {
                    act = Some("minus");
                }
                else if rect_hit(lay.plus, tap) {
                    act = Some("plus");
                }
                else if rect_hit(lay.random, tap) {
                    act = Some("random");
                }
                else if rect_hit(lay.primary, tap) {
                    act = Some("primary");
                }
                else if rect_hit(lay.new_game, tap) {
                    act = Some("new");
                }
            }
            // prioritas: back > konfirmasi > repeat navigasi;
            // satu aksi per frame, tidak ditimpa berikutnya
            if self.progress.title_confirm && self.menu_back() {
                self.progress.title_confirm = false;
                act = None;
            } else if act.is_none() && (enter_pressed()
                || self.settings.pad_edge & 1 != 0) { // A
                act = Some("primary");
            } else if act.is_none() && (is_key_pressed(KeyCode::N)
                || self.settings.pad_edge & (1 << 3) != 0) { // Y
                act = Some("new");
            } else if act.is_none() && (is_key_pressed(KeyCode::R)
                || self.settings.pad_edge & (1 << 2) != 0) { // X
                act = Some("random");
            } else if act.is_none() && self.nav_left() {
                act = Some("minus");
            } else if act.is_none() && self.nav_right() {
                act = Some("plus");
            }
            match act {
                Some("keypad") => {
                    self.progress.keypad = Some(String::new());
                    self.play_sfx(SND_BLIP, 0.6);
                }
                Some("minus") => {
                    self.progress.title_seed = seed_step(self.progress.title_seed, -1);
                    self.play_sfx(SND_BLIP, 0.5);
                }
                Some("plus") => {
                    self.progress.title_seed = seed_step(self.progress.title_seed, 1);
                    self.play_sfx(SND_BLIP, 0.5);
                }
                Some("random") => {
                    let nanos = std::time::SystemTime::now() .duration_since(std::time::UNIX_EPOCH) .map(|d| d.as_nanos() as u64).unwrap_or(0x5eed);
                    let mut seed = seed_from_time(nanos ^ (fr.time * 1e6) as u64);
                    if seed == self.progress.title_seed {
                        seed = seed_step(seed, 1);
                    }
                    self.progress.title_seed = seed;
                    self.play_sfx(SND_BLIP, 0.7);
                }
                Some("primary") => {
                    self.play_sfx(SND_BLIP, 0.8);
                    if self.progress.title_confirm {
                        self.progress.title_confirm = false;
                        // Batal
                    }
                    else {
                        match title_primary( self.progress.saved.as_ref().map(|d| d.seed), self.progress.title_seed) {
                            // seed dipilih beda dari save: kepakai,
                            // konfirmasi timpa dulu
                            TitlePrimary::StartSeed => {
                                self.progress.title_confirm = true;
                            }
                            TitlePrimary::Continue => {
                                self.continue_game();
                            }
                            TitlePrimary::StartFresh => {
                                let seed = self.progress.title_seed;
                                self.start_new_game(seed, true);
                            }
                        }
                    }
                }
                Some("new") => {
                    self.play_sfx(SND_BLIP, 0.8);
                    if self.progress.title_confirm && self.progress.saved.is_some() {
                        let seed = self.progress.title_seed;
                        self.start_new_game(seed, true);
                        // Ya, Timpa Save
                    }
                    else if self.progress.saved.is_some() && title_primary( self.progress.saved.as_ref().map(|d| d.seed), self.progress.title_seed) == TitlePrimary::StartSeed {
                        // seed berubah: tombol kedua = Lanjut save lama
                        self.continue_game();
                    }
                    else if self.progress.saved.is_some() {
                        // Mulai Baru menimpa save: konfirmasi dulu
                        self.progress.title_confirm = true;
                    }
                    else {
                        // Acak + Mulai (belum ada save)
                        let nanos = std::time::SystemTime::now() .duration_since(std::time::UNIX_EPOCH) .map(|d| d.as_nanos() as u64) .unwrap_or(0x5eed);
                        let seed = seed_from_time( nanos ^ (fr.time * 1e6) as u64);
                        self.progress.title_seed = seed;
                        self.start_new_game(seed, true);
                    }
                }
                _ => {
                }
            }
            
            return;
        }
        // toggle peta (M): hanya Play di luar bangunan
        if self.progress.state == State::Play && !self.settings.bind_open && self.toggle_pressed(ACT_SOUND, self.settings.sound_open) && !self.settings.help_open && !self.settings.map_open && !self.settings.shop_open && !self.settings.settings_open && !self.settings.bag_open && self.settings.social_open.is_none()
            && (self.settings.sound_open || self.mage_action_allowed()) {
            if !self.settings.sound_open {
                self.cancel_bow_draw();
                self.clear_mage_cast();
                self.guard.heal_buf = 0.0;
                reset_skill_buffers(&mut self.guard.skill_buf,
                                    &mut self.guard.skill2_buf);
                self.settings.sound_sel = 0;
                self.settings.panel_guard = true;
            }
            else {
                self.combat.atk_gate = true;
                if self.settings.sound_dirty {
                    self.settings.sound_dirty = false;
                    self.autosave();
                }
            }
            self.settings.sound_open = !self.settings.sound_open;
            self.player.joy_id = None;
        }
        if self.progress.state == State::Play && !self.settings.bind_open && self.toggle_pressed(ACT_SETTINGS, self.settings.settings_open) && !self.settings.help_open && !self.settings.map_open && !self.settings.shop_open && !self.settings.sound_open && !self.settings.bag_open && self.settings.social_open.is_none()
            && (self.settings.settings_open || self.mage_action_allowed()) {
            // Pengaturan (P / roda gigi pojok atas): Kidal, FPS,
            // Tombol, Suara, info grinding
            if !self.settings.settings_open {
                self.cancel_bow_draw();
                self.clear_mage_cast();
                self.guard.heal_buf = 0.0;
                reset_skill_buffers(&mut self.guard.skill_buf,
                                    &mut self.guard.skill2_buf);
                self.settings.menu_sel = 0;
                self.settings.panel_guard = true;
            }
            else {
                self.combat.atk_gate = true;
                self.player.joy_id = None;
            }
            self.settings.settings_open = !self.settings.settings_open;
            self.settings.delete_confirm = false;
            self.player.joy_id = None;
        }
        if self.progress.state == State::Play && !self.settings.bind_open && self.toggle_pressed(ACT_MAP, self.settings.map_open) && !self.settings.help_open && self.world.interior.is_none() && !self.settings.shop_open && !self.settings.sound_open && !self.settings.settings_open && !self.settings.bag_open && self.settings.social_open.is_none()
            && (self.settings.map_open || self.mage_action_allowed()) {
            // overlay membekukan update: tarikan panah yang dilepas
            // selama peta terbuka tidak boleh menembak saat ditutup;
            // cast terkunci tidak bisa membuka peta, >=82% batal
            if !self.settings.map_open {
                self.cancel_bow_draw();
                self.clear_mage_cast();
                self.guard.heal_buf = 0.0;
                reset_skill_buffers(&mut self.guard.skill_buf,
                                    &mut self.guard.skill2_buf);
                self.settings.panel_guard = true;
            }
            else {
                self.combat.atk_gate = true;
                self.player.joy_id = None;
            }
            self.settings.map_open = !self.settings.map_open;
            self.settings.map_confirm = None;
            self.settings.map_confirm_tile = None;
            self.settings.map_msg.clear();
        }
        // panel baru buka frame ini (toggle/ketuk/update):
        // SEMUA input frame pembuka dibuang (nav/konfirmasi/
        // ketuk/Y-N/back), panel hanya digambar sekali
        if self.settings.panel_guard {
            self.settings.panel_guard = false;
            let any_panel = self.settings.map_open
                || self.settings.shop_open
                || self.settings.social_open.is_some()
                || self.settings.bind_open
                || self.settings.settings_open
                || self.settings.bag_open
                || self.settings.sound_open
                || self.settings.help_open;
            if any_panel && self.progress.state == State::Play {
                self.update_ambient(&fr, false);
                self.draw(&fr);
                if self.settings.map_open { self.draw_map(&fr); }
                else if self.settings.shop_open {
                    self.draw_shop(&fr);
                } else if self.settings.social_open.is_some() {
                    self.draw_social(&fr);
                } else if self.settings.bind_open {
                    self.draw_bindings(&fr);
                } else if self.settings.settings_open {
                    self.draw_settings(&fr);
                } else if self.settings.bag_open {
                    self.draw_bag(&fr);
                } else if self.settings.sound_open {
                    self.draw_sound(&fr);
                } else if self.settings.help_open {
                    self.draw_controls(&fr);
                }
                
                return;
            }
        }
        if self.settings.map_open && self.progress.state == State::Play {
            // overlay peta = pause lembut: dunia membeku, hanya UI peta
            // yang menerima input (tidak ada fast travel saat dialog)
            if self.menu_back() {
                if self.settings.map_confirm.is_some()
                    || self.settings.map_confirm_tile.is_some() {
                    self.settings.map_confirm = None;
                    self.settings.map_confirm_tile = None;
                } else {
                    self.settings.map_open = false;
                    self.combat.atk_gate = true;
                    self.player.joy_id = None;
                }
                // back menang frame ini: konfirmasi/ketuk
                // frame sama tidak membuka lagi
                self.update_ambient(&fr, false);
                self.draw(&fr);
                if self.settings.map_open { self.draw_map(&fr); }
                
                return;
            }
            // keyboard: Tab/Shift+Tab pilih tujuan (hub+desa),
            // Enter konfirmasi, Y/N jawab konfirmasi
            {
                let n_dest = with_world(|w| w.nodes.len()) + 1;
                if is_key_pressed(KeyCode::Tab) || self.nav_right()
                    || self.nav_left() || self.nav_down()
                    || self.nav_up() {
                    self.settings.map_sel = if is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift)
                        || self.nav_left() || self.nav_up() {
                        (self.settings.map_sel + n_dest - 1) % n_dest }
                    else {
                        (self.settings.map_sel + 1) % n_dest }
                    ;
                    self.play_sfx(SND_BLIP, 0.5);
                }
                if self.settings.map_confirm.is_some() || self.settings.map_confirm_tile.is_some() {
                    if is_key_pressed(KeyCode::Y) || self.menu_confirm() {
                        if let Some(dest) = self.settings.map_confirm {
                            self.fast_travel(dest);
                        }
                        else if let Some(tile) = self.settings.map_confirm_tile {
                            self.free_travel(tile);
                        }
                    }
                    else if is_key_pressed(KeyCode::N) || self.menu_back() {
                        self.settings.map_confirm = None;
                        self.settings.map_confirm_tile = None;
                    }
                }
                else if self.menu_confirm() {
                    self.settings.map_confirm = Some(self.settings.map_sel % n_dest);
                    self.settings.map_confirm_tile = None;
                    self.settings.map_msg.clear();
                    self.play_sfx(SND_BLIP, 0.6);
                }
            }
            let (mx, my, size) = self.map_rect(&fr);
            let taps: Vec<Vec2> =
                fr.taps.iter().take(1).copied().collect();
            for &tap in &taps {
                let (.., close_r, _, _) =
                    map_layout(fr.view_w, fr.s, fr.oy);
                if rect_hit(close_r, tap) {
                    if self.settings.map_confirm.is_some()
                        || self.settings.map_confirm_tile.is_some() {
                        self.settings.map_confirm = None;
                        self.settings.map_confirm_tile = None;
                    } else {
                        self.settings.map_open = false;
                        self.combat.atk_gate = true;
                        self.player.joy_id = None;
                    }
                    continue;
                }
                if self.settings.map_confirm.is_some() || self.settings.map_confirm_tile.is_some() {
                    let (yes, no) = self.map_confirm_rects(&fr);
                    if rect_hit(yes, tap) {
                        if let Some(dest) = self.settings.map_confirm {
                            self.fast_travel(dest);
                        }
                        else if let Some(tile) = self.settings.map_confirm_tile {
                            self.free_travel(tile);
                        }
                    }
                    else if rect_hit(no, tap) {
                        self.settings.map_confirm = None;
                        self.settings.map_confirm_tile = None;
                    }
                    continue;
                }
                // ketuk marker: hub dest 0, node i dest i+1
                let to_map = |tx: f32, ty: f32| vec2( mx + (tx + WORLD_HALF as f32) / WORLD_TILES as f32 * size, my + (ty + WORLD_HALF as f32) / WORLD_TILES as f32 * size);
                let mut dests = vec![(0usize, to_map(SPAWN_TILE.0 as f32, SPAWN_TILE.1 as f32))];
                for (i, &(nx, ny, _)) in with_world(|w| w.nodes.clone()).iter().enumerate() {
                    dests.push((i + 1, to_map(nx as f32, ny as f32)));
                }
                if let Some(&(dest, _)) = dests.iter() .find(|(_, p)| (*p - tap).length() < 30.0 * fr.s) {
                    // desa belum ditemukan pun boleh: konfirmasi
                    // menampilkan ongkosnya sebelum berangkat
                    self.settings.map_confirm = Some(dest);
                    self.settings.map_confirm_tile = None;
                    self.settings.map_msg.clear();
                    self.play_sfx(SND_BLIP, 0.6);
                }
                else if tap.x >= mx && tap.x <= mx + size && tap.y >= my && tap.y <= my + size {
                    // titik bebas: layar -> tile dunia, snap + cek
                    // daerah dijelajahi di free_travel_dest (murni)
                    let tx = ((tap.x - mx) / size * WORLD_TILES as f32) as i32 - WORLD_HALF;
                    let ty = ((tap.y - my) / size * WORLD_TILES as f32) as i32 - WORLD_HALF;
                    match with_world(|w| free_travel_dest(w, tx, ty)) {
                        Ok(snap) => {
                            self.settings.map_confirm = None;
                            self.settings.map_confirm_tile = Some(snap);
                            self.settings.map_msg.clear();
                            self.play_sfx(SND_BLIP, 0.6);
                        }
                        Err(FreeTravelErr::Blocked) => {
                            self.settings.map_msg = "Titik itu tidak bisa didarati (air/bangunan/pohon).".into();
                        }
                    }
                }
            }
            self.update_ambient(&fr, false);
            self.draw(&fr);
            if self.settings.map_open {
                self.draw_map(&fr);
            }
            
            return;
        }
        if self.settings.shop_open && self.progress.state == State::Play {
            // overlay toko = pause lembut seperti peta: hanya UI
            // toko yang menerima input, dunia interior membeku
            if self.menu_back() {
                if self.settings.shop_confirm.is_some() {
                    self.settings.shop_confirm = None;
                } else {
                    self.settings.shop_open = false;
                    self.combat.atk_gate = true;
                    self.player.joy_id = None;
                }
                self.update_ambient(&fr, false);
                self.draw(&fr);
                if self.settings.shop_open { self.draw_shop(&fr); }
                
                return;
            }
            let (x, y, w) = self.shop_rect(&fr);
            {
                let n = ShopAction::ALL.len();
                if self.nav_up() {
                    self.settings.menu_sel = (self.settings.menu_sel + n - 1) % n;
                }
                else if self.nav_down() {
                    self.settings.menu_sel = (self.settings.menu_sel + 1) % n;
                }
                if self.settings.shop_confirm.is_some() {
                    if is_key_pressed(KeyCode::Y) || self.menu_confirm() {
                        if let Some(a) = self.settings.shop_confirm {
                            self.apply_shop(a);
                        }
                    }
                    else if is_key_pressed(KeyCode::N) || self.menu_back() {
                        self.settings.shop_confirm = None;
                    }
                }
                else if self.menu_confirm() {
                    self.settings.shop_confirm = Some( ShopAction::ALL[self.settings.menu_sel % n]);
                    self.settings.shop_msg.clear();
                    self.play_sfx(SND_BLIP, 0.6);
                }
            }
            for &tap in fr.taps.iter().take(1) {
                if self.settings.shop_confirm.is_some() {
                    let (yes, no) = self.shop_confirm_rects(&fr);
                    if rect_hit(yes, tap) {
                        if let Some(a) = self.settings.shop_confirm {
                            self.apply_shop(a);
                        }
                    }
                    else if rect_hit(no, tap) {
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
                if let Some(i) = (0..ShopAction::ALL.len()).find(|&i| rect_hit(self.shop_row_rect(&fr, i), tap)) {
                    self.settings.shop_confirm = Some(ShopAction::ALL[i]);
                    self.settings.shop_msg.clear();
                    self.play_sfx(SND_BLIP, 0.6);
                }
            }
            self.update_ambient(&fr, false);
            self.draw(&fr);
            if self.settings.shop_open {
                self.draw_shop(&fr);
            }
            
            return;
        }
        if self.settings.social_open.is_some() && self.progress.state == State::Play {
            // overlay sosial = pause lembut seperti toko: dunia
            // membeku, hanya pilihan interaksi yang menerima input
            let idx = self.settings.social_open.unwrap_or(0);
            let mut close = self.menu_back();
            if self.nav_up() {
                self.settings.menu_sel = (self.settings.menu_sel + 3) % 4;
            }
            else if self.nav_down() {
                self.settings.menu_sel = (self.settings.menu_sel + 1) % 4;
            }
            let actions = [SocialAction::Greet, SocialAction::Ask, SocialAction::Help, SocialAction::Antagonize];
            let mut pick: Option<SocialAction> = None;
            for (i, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4].iter().enumerate() {
                if is_key_pressed(*key) {
                    pick = Some(actions[i]);
                }
            }
            if self.menu_confirm() {
                pick = Some(actions[self.settings.menu_sel % 4]);
            }
            let (x, y, w) = self.social_rect(&fr);
            for &tap in fr.taps.iter().take(1) {
                let close_r = (x + w - 52.0 * fr.s, y, 52.0 * fr.s, 52.0 * fr.s);
                if rect_hit(close_r, tap) {
                    close = true;
                }
                else if let Some(i) = (0..4).find(|&i| rect_hit(self.social_row_rect(&fr, i), tap)) {
                    pick = Some(actions[i]);
                }
            }
            if close { pick = None; }
            if let Some(a) = pick {
                self.apply_social(idx, a);
            }
            if close {
                self.settings.social_open = None;
                self.settings.social_lines.clear();
                self.settings.social_msg.clear();
                if idx < self.world.villagers.len() {
                    self.world.villagers[idx].talk = false;
                }
                self.combat.atk_gate = true;
                self.player.joy_id = None;
            }
            self.update_ambient(&fr, false);
            self.draw(&fr);
            if self.settings.social_open.is_some() {
                self.draw_social(&fr);
            }
            
            return;
        }
        if self.settings.bind_open && self.progress.state == State::Play {
            // Kontrol/Rebinding: klik/Enter/A = tangkap tombol
            // berikutnya; Esc/B batal tangkap atau kembali;
            // bentrok = TUKAR; reserved ditolak berpesan;
            // baris terakhir reset bawaan. Tersimpan autosave.
            let (panel, rows, close_r, _msg_r) =
                bind_layout(fr.view_w, fr.s, fr.oy);
            let _ = panel;
            if self.settings.bind_capture {
                // jalan keluar capture selalu ada: Esc/Back/B
                // pad, atau ketuk/klik di mana pun (termasuk X)
                let pressed: Vec<KeyCode> = CAPTURE_KEYS.iter()
                    .copied().filter(|k| is_key_pressed(*k))
                    // Android: sentinel pad bukan kandidat
                    // keyboard; cabang pad_edge di bawah yang
                    // berpesan, capture tetap menunggu
                    .filter(|k| !cfg!(target_os = "android")
                        || android_pad_button(*k).is_none())
                    .collect();
                // modifier berurutan: Shift lalu F mengikat F;
                // Shift dilepas sendirian baru mengikat Shift
                let mut chosen = capture_pick(&pressed);
                if let Some(k) = chosen {
                    if is_modifier(k)
                        && key_bindable(k) {
                        self.settings.bind_pending_mod = Some(k);
                        chosen = None;
                    }
                }
                if chosen.is_none() {
                    if let Some(m) = self.settings.bind_pending_mod {
                        if !is_key_down(m) {
                            chosen = Some(m);
                            self.settings.bind_pending_mod = None;
                        }
                    }
                } else {
                    self.settings.bind_pending_mod = None;
                }
                // Dpad Android = panah/Enter: tombol pad tetap,
                // capture menunggu seperti tombol pad lain
                let android_dpad = cfg!(target_os = "android")
                    && matches!(chosen, Some(KeyCode::Up
                        | KeyCode::Down | KeyCode::Left
                        | KeyCode::Right | KeyCode::Enter
                        | KeyCode::Unknown));
                if self.menu_back() || !fr.taps.is_empty() {
                    self.settings.bind_capture = false;
                    self.settings.bind_pending_mod = None;
                    self.settings.bind_msg = "Dibatalkan.".into();
                } else if android_dpad {
                    self.settings.bind_msg =
                        "Tombol gamepad tetap, tidak di-rebind. Tekan tombol keyboard, atau Esc/ketuk batal."
                            .into();
                    self.play_sfx(SND_HIT, 0.4);
                } else if let Some(k) = chosen {
                    self.settings.bind_capture = false;
                    let a = self.settings.bind_sel % ACT_N;
                    if key_bindable(k) {
                        let swapped = self.settings.bindings
                            .rebind(a, k);
                        self.settings.bind_msg = match swapped {
                            Some(o) => format!(
                                "{} = {}; bentrok: {} kini {} (tukar).",
                                ACT_NAMES[a], key_name(k),
                                ACT_NAMES[o],
                                key_name(self.settings.bindings.0[o])),
                            None => format!("{} = {}.",
                                ACT_NAMES[a], key_name(k)),
                        };
                        self.autosave();
                        self.play_sfx(SND_BLIP, 0.7);
                    } else {
                        self.settings.bind_msg = format!(
                            "{} ditolak: tombol cadangan menu/sistem.",
                            key_name(k));
                        self.play_sfx(SND_HIT, 0.4);
                    }
                } else if self.settings.pad_edge != 0 {
                    // tombol gamepad tetap (tidak di-rebind):
                    // tolak berpesan, capture tetap menunggu
                    // tombol keyboard / batal
                    self.settings.bind_msg =
                        "Tombol gamepad tetap, tidak di-rebind. Tekan tombol keyboard, atau Esc/ketuk batal."
                            .into();
                    self.play_sfx(SND_HIT, 0.4);
                }
            } else {
                let mut back = self.menu_back();
                // navigasi dua kolom: atas/bawah dalam kolom,
                // kiri/kanan pindah kolom, reset di bawah
                // atas/bawah dalam kolom; dasar kolom -> reset
                // 25 aksi dua kolom (13+12) + reset baris 25:
                // Lock-on (23) + Dua tangan (24) terjangkau
                let sel = self.settings.bind_sel % (ACT_N + 1);
                // satu sumbu per frame: diagonal stik tidak
                // melompat dua langkah ke Reset
                if self.nav_up() {
                    self.settings.bind_sel = match sel {
                        0 => 12, 13 => 24, 25 => 12, s => s - 1,
                    };
                } else if self.nav_down() {
                    self.settings.bind_sel = match sel {
                        12 | 24 => 25, 25 => 0, s => s + 1,
                    };
                } else if self.nav_left() {
                    self.settings.bind_sel = match sel {
                        13..=24 => sel - 13, 25 => 12, s => s,
                    };
                } else if self.nav_right() {
                    self.settings.bind_sel = match sel {
                        0..=11 => sel + 13,
                        12 => 24, 25 => 13, s => s,
                    };
                }
                if self.settings.bind_sel != ACT_N {
                    self.settings.bind_reset_confirm = false;
                }
                let mut pick: Option<usize> = None;
                if self.menu_confirm() {
                    pick = Some(self.settings.bind_sel % (ACT_N + 1));
                }
                for &tap in fr.taps.iter().take(1) {
                    if rect_hit(close_r, tap) { back = true; }
                    else if let Some(i) = (0..ACT_N + 1)
                        .find(|&i| rect_hit(rows[i], tap)) {
                        self.settings.bind_sel = i;
                        pick = Some(i);
                    }
                }
                if back { pick = None; }
                if let Some(i) = pick {
                    if i == ACT_N && !self.settings.bind_reset_confirm {
                        self.settings.bind_reset_confirm = true;
                        self.settings.bind_msg =
                            "Reset semua binding? Tekan lagi untuk konfirmasi.".into();
                        self.play_sfx(SND_BLIP, 0.6);
                    } else if i == ACT_N {
                        self.settings.bind_reset_confirm = false;
                        self.settings.bindings = Bindings::default();
                        self.settings.bind_msg =
                            "Binding kembali bawaan.".into();
                        self.autosave();
                        self.play_sfx(SND_BLIP, 0.7);
                    } else {
                        self.settings.bind_reset_confirm = false;
                        self.settings.bind_capture = true;
                        self.settings.bind_msg = format!(
                            "Tekan tombol untuk {}... (Esc/ketuk batal)",
                            ACT_NAMES[i]);
                    }
                }
                if back {
                    self.settings.bind_open = false;
                    self.settings.bind_capture = false;
                    self.settings.bind_reset_confirm = false;
                    self.combat.atk_gate = true;
                    self.player.joy_id = None;
                }
            }
            self.update_ambient(&fr, false);
            self.draw(&fr);
            if self.settings.bind_open { self.draw_bindings(&fr); }
            
            return;
        }
        if self.settings.settings_open && self.progress.state == State::Play {
            // panel Pengaturan = pause lembut: Kidal/Tombol/FPS/
            // kamera/Suara/simpan/hapus + grinding, tanpa bocor
            let lay = settings_layout(fr.view_w, fr.s, fr.oy);
            let mut close = self.menu_back();
            // navigasi spasial dua kolom kartu
            for (dir, hit) in [(0usize, self.nav_up()),
                               (1, self.nav_down()),
                               (2, self.nav_left()),
                               (3, self.nav_right())] {
                if hit {
                    self.settings.menu_sel = settings_nav(
                        self.settings.menu_sel % 11, dir);
                    self.settings.delete_confirm = false;
                }
            }
            // Enter/Space = ketuk baris terpilih (satu jalur aksi)
            let mut taps: Vec<Vec2> = fr.taps.iter().take(1).copied().collect();
            if close { taps.clear(); }
            if !close && self.menu_confirm() {
                let r = lay.rows[self.settings.menu_sel % 11];
                taps = vec![vec2(r.0 + r.2 / 2.0, r.1 + r.3 / 2.0)];
            }
            for &tap in taps.iter() {
                // highlight mengikuti kartu yang disentuh;
                // aksi lain membatalkan konfirmasi hapus
                for i in 0..11 {
                    if rect_hit(lay.rows[i], tap) {
                        self.settings.menu_sel = i;
                        if i != 10 {
                            self.settings.delete_confirm = false;
                        }
                    }
                }
                if rect_hit(lay.close, tap) {
                    close = true;
                }
                else if rect_hit(lay.rows[0], tap) {
                    self.settings.mirror = !self.settings.mirror;
                    self.player.joy_id = None;
                    self.play_sfx(SND_BLIP, 0.6);
                }
                else if rect_hit(lay.rows[1], tap) {
                    self.settings.btn_scale = if self.settings.btn_scale < 0.95 {
                        1.0 }
                    else if self.settings.btn_scale > 1.05 {
                        0.85 }
                    else {
                        1.18 }
                    ;
                    self.play_sfx(SND_BLIP, 0.6);
                }
                else if rect_hit(lay.rows[2], tap) {
                    self.settings.perf_on = !self.settings.perf_on;
                    self.play_sfx(SND_BLIP, 0.6);
                }
                else if rect_hit(lay.rows[3], tap) {
                    // preset kualitas Fase 2 siklus Rendah/
                    // Sedang/Tinggi, langsung autosave; chunk
                    // cache menyesuaikan radius frame berikut
                    // (retain membuang cincin luar, budget
                    // bangun mengisi cincin baru bertahap)
                    self.settings.quality =
                        quality_next(self.settings.quality);
                    self.autosave();
                    self.play_sfx(SND_BLIP, 0.6);
                }
                else if rect_hit(lay.rows[4], tap) {
                    // sensitivitas orbit siklus Rendah/Sedang/
                    // Tinggi, langsung autosave (janji panel)
                    self.settings.cam_sens =
                        if self.settings.cam_sens < 0.8 { 1.0 }
                        else if self.settings.cam_sens > 1.2 { 0.6 }
                        else { 1.4 };
                    self.autosave();
                    self.play_sfx(SND_BLIP, 0.6);
                }
                else if rect_hit(lay.rows[5], tap) {
                    self.settings.cam_invert =
                        !self.settings.cam_invert;
                    self.autosave();
                    self.play_sfx(SND_BLIP, 0.6);
                }
                else if rect_hit(lay.rows[6], tap) {
                    // mode kamera siklus TPS Kanan/Kiri/Orbit
                    // Lama; pitch target di-clamp mode baru
                    // (terhalus), jarak menyesuaikan spring-arm
                    self.settings.cam_mode =
                        cam_mode_next(self.settings.cam_mode);
                    self.player.cam_pitch =
                        cam_clamp_pitch_mode(
                            self.player.cam_pitch,
                            self.world.interior.is_some(),
                            self.settings.cam_mode);
                    self.autosave();
                    self.play_sfx(SND_BLIP, 0.6);
                }
                else if rect_hit(lay.rows[7], tap) {
                    // subpanel Kontrol/Rebinding + gamepad
                    self.settings.bind_open = true;
                    self.settings.panel_guard = true;
                    self.settings.bind_reset_confirm = false;
                    self.settings.bind_sel = 0;
                    self.settings.bind_capture = false;
                    self.settings.bind_msg.clear();
                    self.play_sfx(SND_BLIP, 0.6);
                }
                else if rect_hit(lay.rows[8], tap) {
                    self.settings.settings_open = false;
                    self.settings.sound_open = true;
                    self.settings.panel_guard = true;
                    self.settings.sound_sel = 0;
                    self.player.joy_id = None;
                }
                else if rect_hit(lay.rows[9], tap) {
                    // simpan sekarang (di luar autosave 15 dtk)
                    self.settings.delete_confirm = false;
                    if self.autosave() {
                        self.show_banner("Progres tersimpan.".into(), 2.0, BANNER_NORMAL);
                        self.play_sfx(SND_COIN, 0.7);
                    } // gagal: banner gagal dari autosave tetap
                } else if rect_hit(lay.rows[10], tap) {
                    if self.settings.delete_confirm {
                        // hapus save + cadangan; progres sesi jalan
                        // terus, autosave berikutnya menulis baru
                        if let Some(path) = save_path() {
                            save_delete(&path);
                        }
                        self.progress.saved = None;
                        self.settings.delete_confirm = false;
                        self.show_banner( "Save dihapus. Autosave akan menulis save baru.".into(), 2.6, BANNER_NORMAL);
                        self.play_sfx(SND_HIT, 0.6);
                    } else {
                        self.settings.delete_confirm = true;
                        self.play_sfx(SND_BLIP, 0.6);
                    }
                }
            }
            if close {
                self.settings.settings_open = false;
                self.settings.delete_confirm = false;
                self.combat.atk_gate = true;
                self.player.joy_id = None;
            }
            self.update_ambient(&fr, false);
            self.draw(&fr);
            if self.settings.settings_open {
                self.draw_settings(&fr);
            }
            
            return;
        }
        if self.settings.bag_open && self.progress.state == State::Play {
            // Tas/equipment = pause lembut, satu-satunya tempat
            // ganti senjata + pasang alat gali + lihat pakaian
            let lay = bag_layout(fr.view_w, fr.s, fr.oy);
            let mut close = self.menu_back()
                || self.act_pressed(ACT_BAG);
            for (dir, hit) in [(0usize, self.nav_up()),
                               (1, self.nav_down()),
                               (2, self.nav_left()),
                               (3, self.nav_right())] {
                if hit {
                    self.settings.menu_sel = bag_nav(
                        self.settings.menu_sel % 9, dir);
                }
            }
            for (i, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3,
                             KeyCode::Key4, KeyCode::Key5, KeyCode::Key6,
                             KeyCode::Key7, KeyCode::Key8, KeyCode::Key9].iter().enumerate() {
                if is_key_pressed(*key) { self.settings.menu_sel = i; }
            }
            let mut taps: Vec<Vec2> = fr.taps.iter().take(1).copied().collect();
            // Space = binding Tas: menutup, bukan konfirmasi baris
            let confirm = enter_pressed()
                || (is_key_pressed(KeyCode::Space)
                    && self.settings.bindings.0[ACT_BAG]
                        != KeyCode::Space)
                || self.settings.pad_edge & 1 != 0;
            if close { taps.clear(); }
            if !close && confirm {
                let r = lay.rows[self.settings.menu_sel % 9];
                taps = vec![vec2(r.0 + r.2 / 2.0, r.1 + r.3 / 2.0)];
            }
            for &tap in taps.iter() {
                if rect_hit(lay.close, tap) { close = true; continue; }
                for i in 0..9 {
                    if !rect_hit(lay.rows[i], tap) { continue; }
                    self.settings.menu_sel = i;
                    match i {
                        0..=3 => { // senjata (semua dimiliki)
                            if self.progress.weapon != i {
                                self.progress.weapon = i;
                                // stance 2T tidak disimpan:
                                // ganti senjata = kembali 1T
                                self.guard.twohand = false;
                                self.guard.twohand_blend = 0.0;
                                self.guard.twohand_t = 0.0;
                                self.clear_mage_cast();
                                self.guard.thrust = false;
                                self.cancel_bow_draw();
                                self.clear_spear_dash();
                                self.guard.combo_step = 0;
                                self.guard.combo_t = 0.0;
                                // counter parry tidak menyeberang
                                // senjata (bonus gratis mage dll)
                                switch_counter_reset(
                                    &mut self.guard.counter_t,
                                    &mut self.guard.counter_swing);
                                self.guard.heal_buf = 0.0;
                                reset_skill_buffers(&mut self.guard.skill_buf,
                                    &mut self.guard.skill2_buf);
                                self.show_banner(format!("{} - {}", WEAPONS[i].0, WEAPONS[i].1), 2.2, BANNER_NORMAL);
                                self.settings.bag_msg = format!(
                                    "{} terpasang.", WEAPONS[i].0);
                                self.play_sfx(SND_BLIP, 0.7);
                            }
                        }
                        4..=7 => { // alat: tanpa/pacul/sekop/obor
                            let tool = i - 4;
                            if tool == 0
                                || tool_owned(self.progress.tool_owned,
                                              tool) {
                                self.progress.tool_equipped = tool;
                                self.settings.bag_msg = if tool == 0 {
                                    "Alat dilepas. Tombol Gali sembunyi."
                                        .into()
                                } else if tool == 3 {
                                    "Obor terpasang. Malam lebih jauh.".into()
                                } else {
                                    format!("{} terpasang. Tombol Gali muncul.",
                                            TOOLS[tool])
                                };
                                self.play_sfx(SND_BLIP, 0.7);
                            } else {
                                self.settings.bag_msg = format!(
                                    "{} belum punya: beli di warung ({} koin).",
                                    TOOLS[tool],
                                    match tool { 1 => HARGA_PACUL,
                                        2 => HARGA_SEKOP, _ => HARGA_OBOR });
                                self.play_sfx(SND_HIT, 0.4);
                            }
                        }
                        _ => { // pakaian pemimpin yang dimiliki
                            let hero = self.player.leader;
                            let next = outfit_next_owned(
                                self.progress.outfit_sel[hero],
                                self.progress.outfit_owned[hero]);
                            self.progress.outfit_sel[hero] = next;
                            self.settings.bag_msg = format!(
                                "{} memakai {}.", HEROES[hero],
                                OUTFITS[hero][next].name);
                            self.play_sfx(SND_BLIP, 0.6);
                        }
                    }
                }
            }
            if close {
                self.settings.bag_open = false;
                self.cancel_bow_draw();
                self.combat.atk_gate = true;
                self.player.joy_id = None;
            }
            self.update_ambient(&fr, false);
            self.draw(&fr);
            if self.settings.bag_open {
                self.draw_bag(&fr);
            }
            
            return;
        }
        if self.settings.sound_open && self.progress.state == State::Play {
            // panel suara = pause lembut seperti toko/sosial:
            // timer tempur membeku (dt=0 di begin_frame), hanya
            // stepper/mute yang menerima input, tidak ada bocor
            let lay = sound_layout(fr.view_w, fr.s, fr.oy);
            let mut close = self.menu_back();
            let mut changed = false;
            if self.nav_up() {
                self.settings.sound_sel =
                    (self.settings.sound_sel + 4) % 5;
            }
            else if self.nav_down() {
                self.settings.sound_sel =
                    (self.settings.sound_sel + 1) % 5;
            }
            let sel = self.settings.sound_sel;
            // bus yang benar-benar berubah -> probe wakil bus
            // itu; None = tidak ada umpan balik (mute menyala,
            // atau langkah mentok clamp = tidak berubah)
            let mut probe_bus: Option<usize> = None;
            let mut step = 0i32;
            if !self.nav_up() && !self.nav_down() {
                if self.nav_left() { step = -1; }
                else if self.nav_right() { step = 1; }
            }
            if close { step = 0; }
            if step != 0 && sel < 4 {
                let v = vol_step(self.settings.vol[sel],
                                 step as f32 * 0.1);
                if v != self.settings.vol[sel] {
                    self.settings.vol[sel] = v;
                    changed = true;
                    probe_bus = Some(sel);
                }
            }
            if !close && sel == 4 && self.menu_confirm() {
                self.settings.muted = !self.settings.muted;
                changed = true;
                // unmute wajib terdengar; mute senyap by design
                if !self.settings.muted {
                    probe_bus = Some(BUS_MASTER);
                }
            }
            for &tap in fr.taps.iter().take(1) {
                if close { break; }
                if rect_hit(lay.close, tap) { close = true; }
                else if rect_hit(lay.rows[4], tap) {
                    self.settings.muted = !self.settings.muted;
                    self.settings.sound_sel = 4;
                    changed = true;
                    probe_bus = if self.settings.muted { None }
                                else { Some(BUS_MASTER) };
                } else {
                    for i in 0..4 {
                        let d = if rect_hit(lay.minus[i], tap) { -0.1 }
                            else if rect_hit(lay.plus[i], tap) { 0.1 }
                            else { 0.0 };
                        if d != 0.0 {
                            // fokus pindah walau mentok clamp,
                            // tapi tanpa autosave/probe palsu
                            self.settings.sound_sel = i;
                            let v = vol_step(
                                self.settings.vol[i], d);
                            if v != self.settings.vol[i] {
                                self.settings.vol[i] = v;
                                changed = true;
                                probe_bus = Some(i);
                            }
                        }
                    }
                }
            }
            if changed {
                // autosave sekali saat panel tutup, bukan tiap
                // langkah repeat volume (sync file beruntun)
                self.settings.sound_dirty = true;
                if let Some(bus) = probe_bus {
                    let (probe, pv) = sound_probe(bus);
                    self.play_sfx(probe, pv);
                }
            }
            if close {
                if self.settings.sound_dirty {
                    self.settings.sound_dirty = false;
                    self.autosave();
                }
                self.settings.sound_open = false;
                self.combat.atk_gate = true;
                self.player.joy_id = None;
            }
            self.update_ambient(&fr, false);
            self.draw(&fr);
            if self.settings.sound_open { self.draw_sound(&fr); }
            
            return;
        }
        if self.settings.help_open && self.progress.state == State::Play {
            if self.menu_back() {
                self.settings.help_open = false;
                self.combat.atk_gate = true;
            }
            self.update_ambient(&fr, false);
            self.draw(&fr);
            if self.settings.help_open { self.draw_controls(&fr); }
            
            return;
        }
        // budget subsystem Fase 2: ukur update vs draw;
        // AI/chunk/render/UI diukur di dalam masing-masing
        let t_upd = get_time();
        self.update(&fr);
        self.settings.perf_sub[0] = perf_ema(
            self.settings.perf_sub[0],
            ((get_time() - t_upd) * 1000.0) as f32);
        self.draw(&fr);
        
    }

    // input sentuh/keyboard + layout tombol/pojok + timer global
    // (berkurang di semua state, termasuk Title: urutan lama dipertahankan)
    fn begin_frame(&mut self) -> Frame {
        let frame_t = get_frame_time();
        // gamepad: poll joydev Linux (tepi terakumulasi,
        // init = baseline) + sentinel tombol Android; nav
        // menu hysteresis+repeat; aktivitas nyata menentukan
        // petunjuk dinamis, putus membersihkan pad_active
        {
            let poll = self.settings.pad_reader
                .poll(&mut self.settings.pad, frame_t.min(0.05));
            #[cfg_attr(not(target_os = "android"),
                        allow(unused_mut))]
            let (mut pressed, mut down, mut active) =
                (poll.pressed, self.settings.pad.buttons,
                 poll.active);
            #[cfg(target_os = "android")]
            for bit in [0u8, 1, 2, 3, 4, 5, 6, 7, 9, 10, 16, 17] {
                if let Some(k) = android_pad_key(bit) {
                    if is_key_pressed(k) {
                        pressed |= 1u32 << bit;
                        active = true;
                        self.settings.pad.connected = true;
                    }
                    if is_key_down(k) {
                        down |= 1u32 << bit;
                        self.settings.pad.connected = true;
                    }
                }
            }
            self.settings.pad_edge = pressed;
            self.settings.pad_down = down;
            let pad_nav = self.settings.pad
                .nav_hyst(self.settings.pad_nav_prev);
            self.settings.pad_nav_prev = pad_nav;
            let held = [pad_nav[0] || is_key_down(KeyCode::Up),
                        pad_nav[1] || is_key_down(KeyCode::Down),
                        pad_nav[2] || is_key_down(KeyCode::Left),
                        pad_nav[3] || is_key_down(KeyCode::Right)];
            let menu_ctx = self.progress.state == State::Title
                || self.settings.map_open || self.settings.shop_open
                || self.settings.sound_open
                || self.settings.settings_open
                || self.settings.bag_open || self.settings.help_open
                || self.settings.bind_open
                || self.settings.social_open.is_some();
            if poll.just_connected || poll.disconnected
                || poll.device_lost {
                // X ditahan saat colok/cabut tidak menyerang/
                // melepas panah tanpa tekan di dalam game
                self.combat.atk_gate = true;
                self.cancel_bow_draw();
            }
            self.settings.nav_edge = if !menu_ctx
                || self.settings.panel_guard
                || poll.just_connected {
                // baseline: arah ditahan tidak menembak palsu
                self.settings.nav_repeat.reset(held);
                [false; 4]
            } else if poll.disconnected {
                // hanya arah pad hilang; repeat panah keyboard
                // yang ditahan tetap jalan
                self.settings.nav_repeat.step(
                    [is_key_down(KeyCode::Up),
                     is_key_down(KeyCode::Down),
                     is_key_down(KeyCode::Left),
                     is_key_down(KeyCode::Right)],
                    frame_t.min(0.05))
            } else {
                self.settings.nav_repeat
                    .step(held, frame_t.min(0.05))
            };
            if poll.disconnected {
                self.settings.pad_active = false;
                self.settings.pad_nav_prev = [false; 4];
            } else if active {
                self.settings.pad_active = true;
            } else if get_last_key_pressed().map_or(false,
                            |k| !cfg!(target_os = "android")
                                || android_pad_button(k).is_none())
                || is_mouse_button_pressed(MouseButton::Left) {
                self.settings.pad_active = false;
            }
        }
        let raw_dt = frame_t.min(0.05);
        // overlay performa: EMA + sampel jendela tetap 1 detik;
        // ms dari waktu frame TANPA cap supaya hitch >50 ms jujur
        let ms = frame_t * 1000.0;
        self.settings.perf_ms += (ms.min(100.0) - self.settings.perf_ms) * 0.06;
        self.settings.perf_t += frame_t;
        self.settings.perf_samples
            .push_back((self.settings.perf_t, ms));
        while self.settings.perf_samples.front()
            .map_or(false, |&(t, _)| self.settings.perf_t - t > 1.0) {
            self.settings.perf_samples.pop_front();
        }
        while self.settings.perf_samples.len() > 240 {
            self.settings.perf_samples.pop_front();
        }
        if !self.settings.bind_capture && is_key_pressed(KeyCode::F3) {
            self.settings.perf_on = !self.settings.perf_on;
        }
        if DESKTOP && !self.settings.bind_capture && (is_key_pressed(KeyCode::F11)
            || (is_key_pressed(KeyCode::Enter)
                && (is_key_down(KeyCode::LeftAlt)
                    || is_key_down(KeyCode::RightAlt)))) {
            self.settings.fullscreen = !self.settings.fullscreen;
            set_fullscreen(self.settings.fullscreen);
        }
        if DESKTOP && is_key_pressed(KeyCode::F1)
            && self.progress.state == State::Play
            && (self.settings.help_open
                || (self.mage_action_allowed()
                    && !self.settings.map_open && !self.settings.shop_open
                    && !self.settings.sound_open
                    && !self.settings.settings_open
                    && !self.settings.bag_open
                    && self.settings.social_open.is_none())) {
            self.settings.help_open = !self.settings.help_open;
            if self.settings.help_open {
                self.settings.panel_guard = true;
                self.cancel_bow_draw();
                self.clear_mage_cast();
                self.guard.heal_buf = 0.0;
                reset_skill_buffers(&mut self.guard.skill_buf,
                                    &mut self.guard.skill2_buf);
            }
            else { self.combat.atk_gate = true; }
            self.player.joy_id = None;
        }
        let dt = hit_stop_step(&mut self.combat.hit_stop, raw_dt);
        let time = get_time() as f32;
        let s = (screen_height() / VIEW_H).min(screen_width() / 640.0);
        let view_w = screen_width() / s;
        let aspect = screen_width() / screen_height().max(1.0);
        self.player.last_view_w = view_w;
        let oy = (screen_height() - VIEW_H * s) / 2.0;

        // kontrol sentuh multi-touch: joystick analog kiri + tombol kanan,
        // tiap sentuhan dilacak per id (bergerak sambil menyerang bisa)
        // Tas, Konteks/Gali, Serang, Karakter, Bantu, Parry, Skill, Dash
        let (btns, btn_r, joy_home, joy_r) =
            button_layout(view_w, s, oy, self.settings.btn_scale, self.settings.mirror);
        // konteks tombol tengah: Bicara dekat warga, Pancing/Tarik dekat air
        // di perahu konteks hanya Turun/Pancing: pintu/warga/NPC
        // pantai tidak boleh menyalip label (masuk bangunan dari
        // perahu = interior + aboard korup, soft-lock sesi)
        let near_npc = if self.world.boat.aboard { None } else {
            NPCS.iter().position(|&(nx, ny)| {
            (vec2(nx as f32 * T + 16.0, ny as f32 * T + 16.0) - self.player.hero_pos[self.player.leader]).length() < 68.0
            })
        };
        let near_water = {
            let (cx, cy) = ((self.player.hero_pos[self.player.leader].x / T).floor() as i32,
                            (self.player.hero_pos[self.player.leader].y / T).floor() as i32);
            (-4..=4).any(|dy| (-4..=4).any(|dx| is_water(cx + dx, cy + dy)
                && (vec2((cx + dx) as f32 * T + 16.0, (cy + dy) as f32 * T + 16.0)
                    - self.player.hero_pos[self.player.leader]).length() < 110.0))
        };
        // bangunan terdekat yang pintunya dalam jangkauan konteks
        // pindai pintu hanya saat Play luar ruangan: di judul/dialog/
        // dialog label Masuk tidak dipakai, scan 1.700+ bangunan sia-sia
        let near_door = if self.world.interior.is_some()
            || self.world.boat.aboard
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
        let near_upper = self.world.interior.as_ref()
            .map_or(false, |i| i.floor == 1);
        let near_stair = self.world.interior.as_ref()
            .and_then(|i| i.stair_tile()).map_or(false, |st| {
                (vec2((st.0 + 1) as f32 * T - 16.0,
                      (st.1 + 1) as f32 * T)
                    - self.player.hero_pos[self.player.leader])
                    .length() < 84.0
            });
        let wardrobe_dist = self.world.interior.as_ref()
            .filter(|i| i.building.kind == TK_HOUSE && i.floor == 0
                && !self.world.resident.map_or(false, |r| r.shop))
            .map(|i| { let (wx, wy) = i.wardrobe_pos();
                (vec2(wx * T, wy * T)
                 - self.player.hero_pos[self.player.leader])
                    .length() });
        // radius 52: samping/diagonal lemari saja, bukan tembus
        // partisi (55) atau dari keset keluar rumah 8x7 (62)
        let near_wardrobe = wardrobe_dist.map_or(false, |d| d < 52.0);
        let near_resident = self.world.interior.as_ref().and_then(|i| {
            // cache: tanpa pindai geografi; lantai menentukan orangnya
            let r = if i.floor == 1 { self.world.resident_up? }
                    else { self.world.resident? };
            let rt = if i.floor == 1 { i.upper_resident_tile() }
                     else { i.resident_tile(r.shop) };
            let pos = vec2(rt.0 as f32 * T + 16.0,
                           (rt.1 + 1) as f32 * T - 4.0);
            let d_res = (pos - self.player.hero_pos[self.player.leader]).length();
            let m = i.mat_tile();
            let d_mat = (vec2(m.0 as f32 * T + 16.0, m.1 as f32 * T + 16.0)
                - self.player.hero_pos[self.player.leader]).length();
            // ruangan kecil: berdiri di keset = Keluar menang atas
            // Bicara/Toko, supaya tidak pernah terkunci di dalam
            // lemari yang jelas lebih dekat menang atas Bicara
            // (rumah kecil: penghuni selalu dalam radius)
            if d_res < if i.floor == 1 { 79.0 } else { 84.0 }
                && d_mat >= d_res - 10.0
                && wardrobe_dist.map_or(true, |d| d >= d_res - 10.0) {
                Some(r)
            } else { None }
        });
        // perahu: jangkauan naik dari dermaga/pantai + titik
        // turun saat berlayar (label Turun vs Pancing)
        let near_boat = self.world.interior.is_none()
            && self.progress.state == State::Play
            && !self.world.boat.aboard
            && (self.world.boat.pos
                - self.player.hero_pos[self.player.leader]).length()
                < BOAT_BOARD_R
            // naik hanya dari darat setinggi air, sama aturan
            // turun (BOAT_STEP_MAX): bukan teleport dari tebing
            && ground_y(self.player.hero_pos[self.player.leader])
                <= ground_y(self.world.boat.pos) + BOAT_STEP_MAX;
        let boat_landing = if self.world.boat.aboard {
            boat_landing(self.world.boat.pos)
        } else { None };
        // warga aktif terdekat dalam jangkauan sapa (luar ruangan)
        let near_villager = if self.world.interior.is_some()
            || self.world.boat.aboard
            || self.progress.state != State::Play { None } else {
            self.world.villagers.iter().enumerate()
                .filter(|(_, v)| v.state != 2 && !v.bandit
                    && v.state < 4)
                .map(|(i, v)| (i, (v.pos
                    - self.player.hero_pos[self.player.leader]).length()))
                .filter(|(_, d)| *d < 72.0)
                .min_by(|a, b| a.1.partial_cmp(&b.1)
                    .unwrap_or(std::cmp::Ordering::Equal))
                .map(|(i, _)| i)
        };
        // cache loot titik minat belum diambil dalam jangkauan
        // konteks (luar ruangan, tidak di perahu): peti kemah/
        // kuil/clearing, sekali ambil per save
        let near_loot = if self.world.interior.is_some()
            || self.progress.state != State::Play
            || self.world.boat.aboard { None } else {
            let lp = self.player.hero_pos[self.player.leader];
            let ly = ground_y(lp);
            with_world(|w| w.interest.iter().copied()
                .filter(|&(_, _, kind)| poi_has_loot(kind))
                .map(|(ix, iy, kind)| {
                    let (ox, oz) = poi_chest_offset(kind);
                    let c = vec2((ix as f32 + 0.5 + ox) * T,
                                 (iy as f32 + 0.5 + oz) * T);
                    // tinggi tile peti (sama dengan render)
                    let ch = w.height_at(
                        (ix as f32 + 0.5 + ox).floor() as i32,
                        (iy as f32 + 0.5 + oz).floor() as i32);
                    ((c - lp).length(), (ix, iy, kind), ch)
                })
                .filter(|(d, (ix, iy, _), ch)| *d < 76.0
                    // tidak menembus tebing: beda tinggi tanah
                    // pemimpin vs tile peti maks 1 m
                    && (ly - ch).abs() <= 1.0
                    && !self.progress.loot_claimed.contains(&(*ix, *iy)))
                .min_by(|a, b| a.0.partial_cmp(&b.0)
                    .unwrap_or(std::cmp::Ordering::Equal))
                .map(|(_, v, _)| v))
        };
        // Tas (bukan Senjata): ganti senjata hanya dari Tas;
        // konteks kosong = tombol disembunyikan (Gali hanya
        // bila pacul/sekop terpasang, revisi user)
        let mut labels = ["Tas", "", "Serang", "Karakter", "Bantu", "Parry", "Skill", "Dash", "Lompat", "Anti-Sihir", "", "Lock"];
        if self.progress.weapon == 0 {
            labels[6] = "Tameng"; labels[9] = "Tusuk";
            labels[10] = "Anti/2T"; // ketuk Anti-Sihir, 2x dua tangan
        }
        if self.progress.weapon == 1 {
            labels[6] = "Terjang"; labels[9] = "Rage";
            labels[10] = "2T"; // ketuk: pegangan tombak
        }
        if self.progress.weapon == 2 {
            labels[6] = "Api"; labels[9] = "Rage";
            labels[10] = "Kelas"; // ketuk 2x siklus busur
        }
        if self.progress.weapon == 3 {
            labels[6] = mage_skill(self.guard.mage_element,
                                   self.progress.level).short;
            labels[9] = "Elemen"; labels[10] = "Heal/2T";
        }
        if let Some(r) = near_resident {
            labels[1] = if r.shop { "Toko" }
                else if near_upper { "Bicara" }
                else if self.progress.quest.is_none() { "Quest" }
                else { "Bicara" };
        } else if near_stair {
            labels[1] = if near_upper { "Turun" } else { "Naik" };
        } else if self.world.interior.is_some() {
            // dekat lemari pakaian rumah (hanya rumah, bukan
            // masjid/kampus/warung): ganti pakaian pemimpin
            labels[1] = if near_wardrobe {
                "Pakaian"
            } else if near_upper { "Tangga" } else { "Keluar" };
        }
        else if self.progress.fish_state != FishState::Idle { labels[1] = "Tarik!"; }
        else if self.world.boat.aboard {
            labels[1] = if boat_landing.is_some() { "Turun" }
                        else { "Pancing" };
        }
        else if near_boat { labels[1] = "Naik Perahu"; }
        else if near_npc.is_some() { labels[1] = "Bicara"; }
        else if near_villager.is_some() { labels[1] = "Sapa"; }
        else if near_door.is_some() { labels[1] = "Masuk"; }
        else if let Some((_, _, kind)) = near_loot {
            labels[1] = if kind == IP_PONGGO
                && self.progress.ponggo_kills == 0 {
                "Peti Terkunci"
            } else { "Buka Peti" };
        }
        else if near_water { labels[1] = "Pancing"; }
        else if dig_visible(self.progress.tool_equipped) {
            labels[1] = "Gali";
        }
        // pojok atas berlawanan panel HP: [Peta satu ketuk,
        // Pengaturan roda gigi]; Kidal/Tombol/FPS/Suara/bab di
        // panel Pengaturan (revisi user)
        let top_btns = top_corner_layout(view_w, s, oy,
                                         self.settings.mirror);
        let compass = compass_layout(view_w, s, oy,
                                     self.settings.mirror);
        // orbit hanya saat Play tanpa panel/dialog/judul
        let orbit_ok = self.progress.state == State::Play
            && !self.settings.map_open && !self.settings.shop_open
            && !self.settings.sound_open
            && !self.settings.settings_open
            && !self.settings.bag_open && !self.settings.help_open
            && self.settings.social_open.is_none();
        if !orbit_ok {
            self.player.orbit_id = None;
            self.player.orbit2_id = None;
            self.player.mouse_orbit = None;
            self.player.mouse_dragging = false;
        }
        // Home: reset kamera ke utara (tidak ada konflik tombol
        // lain; panel/dialog tidak menerima reset)
        if orbit_ok && self.act_pressed(ACT_CAMRESET) {
            self.reset_camera();
        }
        // obor: toggle pasang/lepas bila punya (beli warung)
        if orbit_ok && self.act_pressed(ACT_TORCH) {
            if self.progress.tool_equipped == 3 {
                self.progress.tool_equipped = 0;
                self.show_banner("Obor dilepas. Malam lebih pendek.".into(), 1.6, BANNER_NORMAL);
            } else if tool_owned(self.progress.tool_owned, 3) {
                self.progress.tool_equipped = 3;
                self.show_banner("Obor menyala. Pandangan malam lebih jauh.".into(), 1.6, BANNER_NORMAL);
            } else {
                self.show_banner(format!("Belum punya obor: beli di warung ({} koin).", HARGA_OBOR), 1.8, BANNER_NORMAL);
            }
            self.play_sfx(SND_BLIP, 0.7);
        }
        // ganti bahu TPS (X bawaan, rebindable; pad tidak ada
        // tombol bebas): kanan<->kiri, dari Orbit masuk TPS
        // Kanan. Tersimpan autosave seperti Pengaturan.
        if orbit_ok && self.act_pressed(ACT_SHOULDER) {
            self.settings.cam_mode =
                cam_shoulder_swap(self.settings.cam_mode);
            self.player.cam_pitch = cam_clamp_pitch_mode(
                self.player.cam_pitch,
                self.world.interior.is_some(),
                self.settings.cam_mode);
            self.show_banner(format!("Kamera {}",
                cam_mode_name(self.settings.cam_mode)),
                1.4, BANNER_NORMAL);
            self.autosave();
            self.play_sfx(SND_BLIP, 0.6);
        }
        // stik kanan gamepad: orbit analog (sensitivitas +
        // balik Y sama seret mouse; 240 unit/dtk pilihan agent)
        if orbit_ok {
            let rs = self.settings.pad.right_stick();
            if rs.length_squared() > 0.0 {
                let d = rs * 240.0 * raw_dt;
                let (y, pi) = cam_drag_mode(self.player.cam_yaw,
                    self.player.cam_pitch, d,
                    self.settings.cam_sens,
                    self.settings.cam_invert,
                    self.world.interior.is_some(),
                    self.settings.cam_mode);
                self.player.cam_yaw = y;
                self.player.cam_pitch = pi;
            }
        }
        let top_at = |p: Vec2| -> Option<usize> {
            (0..2).find(|&i| self.progress.state == State::Play
                && !self.settings.map_open && !self.settings.shop_open
                && !self.settings.sound_open
                && !self.settings.settings_open
                && !self.settings.bag_open && !self.settings.help_open
                && self.settings.social_open.is_none()
                && rect_hit(top_btns[i], p))
        };
        // radius sentuh minimum 20 unit: ikon kecil (Bantu/Tas)
        // tetap gampang kena jempol walau visualnya mungil;
        // satu sentuhan tetap tombol terdekat saja
        let in_btn = |i: usize, p: Vec2| (p - vec2(btns[i].0, btns[i].1)).length()
            < (btn_r[i] * 1.15).max(20.0) * s;
        // tombol yang benar-benar tampil (konteks kosong + Heal
        // non-mage disembunyikan: area itu dunia kosong)
        let in_visible_btn = |p: Vec2| (0..12).any(|i|
            !(i == 1 && labels[1].is_empty())
            && in_btn(i, p));
        // area dunia kosong untuk mulai seret orbit: bukan
        // joystick/tombol/pojok/kompas/HUD atas (panel HP, chip
        // jam/quest, bilah petunjuk bawah desktop)
        let mirror = self.settings.mirror;
        let orbit_zone = |p: Vec2| -> bool {
            // tombol sentuh/joystick tidak digambar di desktop:
            // area itu dunia kosong untuk seret mouse
            if !orbit_ok || top_at(p).is_some()
                || rect_hit(compass, p)
                || (!DESKTOP && in_visible_btn(p)) {
                return false;
            }
            if p.y < oy + 40.0 * s { return false; }
            // panel HP maks 300 + margin 28 = 328 dari tepi
            // sisi HP (hud_panel_layout): seret di panel
            // selebar apa pun bukan orbit, kedua cermin
            let hp_side = if mirror {
                p.x > view_w * s - 328.0 * s
            } else { p.x < 328.0 * s };
            if hp_side && p.y < oy + 76.0 * s { return false; }
            // chip jam/quest sisi pojok lebar maks 184;
            // chip senjata y92..126 di sisi panel HP
            let chip_side = if mirror {
                p.x < 184.0 * s
            } else { p.x > view_w * s - 184.0 * s };
            if chip_side && p.y < oy + 92.0 * s { return false; }
            let chip_w = ((view_w / 2.0 - 104.0) * s)
                .max(132.0 * s);
            let sword_chip = p.y >= oy + 92.0 * s
                && p.y < oy + 126.0 * s
                && if mirror {
                    p.x > view_w * s - 82.0 * s - chip_w
                        && p.x < view_w * s - 82.0 * s
                } else {
                    p.x >= 82.0 * s && p.x < 82.0 * s + chip_w
                };
            if sword_chip { return false; }
            if !DESKTOP && (p - joy_home).length() < joy_r * 1.2 {
                return false;
            }
            if DESKTOP && p.y > oy + VIEW_H * s - 58.0 * s {
                return false;
            }
            true
        };
        let (mut held, mut pressed) = ([false; 12], [false; 12]);
        let mut tap = false;
        let mut tap_pos: Option<Vec2> = None;
        let mut taps: Vec<Vec2> = Vec::new();
        let mut top_tap: Option<usize> = None;
        let mut compass_tap = false;
        if is_mouse_button_pressed(MouseButton::Left) {
            let mp = vec2(mouse_position().0, mouse_position().1);
            tap_pos = Some(mp);
            taps.push(mp);
            top_tap = top_at(mp);
            if orbit_ok && rect_hit(compass, mp) {
                compass_tap = true;
            } else if DESKTOP && orbit_zone(mp) {
                // mouse-orbit DESKTOP saja: di Android sentuhan
                // disimulasikan jadi mouse, seret yang sama
                // sudah ditangani touch orbit di bawah --
                // tanpa gate ini yaw/pitch berputar dua kali
                // calon seret mouse: rotasi baru sesudah ambang
                // 6 unit, klik menu/dunia biasa tidak berubah
                self.player.mouse_orbit = Some(mp);
                self.player.mouse_last = mp;
                self.player.mouse_dragging = false;
            }
        }
        if DESKTOP && self.player.mouse_orbit.is_some() {
            if !is_mouse_button_down(MouseButton::Left) {
                self.player.mouse_orbit = None;
                self.player.mouse_dragging = false;
            } else {
                let mp = vec2(mouse_position().0,
                              mouse_position().1);
                let start = self.player.mouse_orbit.unwrap();
                if !self.player.mouse_dragging
                    && (mp - start).length() > 6.0 * s {
                    self.player.mouse_dragging = true;
                    // ambang terlewati: titik acuan = posisi
                    // sekarang, bukan start -- delta frame ini
                    // nol, kamera tidak melompat sejauh ambang
                    self.player.mouse_last = mp;
                }
                if self.player.mouse_dragging {
                    let d = (mp - self.player.mouse_last) / s;
                    let (y, pi) = cam_drag_mode(self.player.cam_yaw,
                        self.player.cam_pitch, d,
                        self.settings.cam_sens,
                        self.settings.cam_invert,
                        self.world.interior.is_some(),
                        self.settings.cam_mode);
                    self.player.cam_yaw = y;
                    self.player.cam_pitch = pi;
                    self.player.mouse_last = mp;
                }
            }
        }
        // id sentuh basi sesudah suspend (platform_clear_input)
        // tidak boleh menggerakkan hero/kamera sendiri.
        {
            let active: Vec<u64> = touches().iter().map(|t| t.id).collect();
            if self.player.joy_id.is_some_and(|id| !active.contains(&id)) {
                self.player.joy_id = None;
            }
            if self.player.orbit_id.is_some_and(|id| !active.contains(&id)) {
                self.player.orbit_id = None;
            }
            if self.player.orbit2_id.is_some_and(|id| !active.contains(&id)) {
                self.player.orbit2_id = None;
            }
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
                if let Some(i) = top_at(p) { top_tap = Some(i); }
                if orbit_ok && rect_hit(compass, p) {
                    compass_tap = true;
                }
                let joy_zone = if self.settings.mirror {
                    p.x > view_w * s * 0.55
                } else {
                    p.x < view_w * s * 0.45
                };
                // cek pojok per-sentuhan: jari lain yang mengetuk
                // pojok di frame sama tidak menggagalkan joystick
                if self.player.joy_id.is_none() && self.progress.state == State::Play
                    && !self.settings.map_open && !self.settings.shop_open
                    && !self.settings.sound_open
                    && !self.settings.settings_open
                    && !self.settings.bag_open && !self.settings.help_open
                    && self.settings.social_open.is_none()
                    && top_at(p).is_none()
                    && joy_zone && p.y > oy + VIEW_H * s * 0.28
                    && !in_visible_btn(p) {
                    self.player.joy_id = Some(t.id);
                    self.player.joy_origin = p;
                    self.player.joy_pos = p;
                }
                // jari kedua/ketiga di dunia kosong = seret
                // kamera, bersamaan joystick + tombol aksi;
                // jari orbit kedua disimpan sebagai cadangan
                // dan dipromosikan saat jari pertama lepas
                // (dulu kamera mati sampai jari diangkat ulang)
                if Some(t.id) != self.player.joy_id
                    && orbit_zone(p) {
                    if self.player.orbit_id.is_none() {
                        self.player.orbit_id = Some(t.id);
                        self.player.orbit_last = p;
                    } else if self.player.orbit2_id.is_none()
                        && Some(t.id) != self.player.orbit_id {
                        self.player.orbit2_id = Some(t.id);
                        self.player.orbit2_last = p;
                    }
                }
            }
            if Some(t.id) == self.player.joy_id {
                if ended { self.player.joy_id = None; } else { self.player.joy_pos = p; }
            } else if Some(t.id) == self.player.orbit2_id {
                // cadangan: catat posisi terakhir saja, promosi
                // memakai posisi ini supaya yaw tidak melompat
                if ended {
                    self.player.orbit2_id = None;
                } else {
                    self.player.orbit2_last = p;
                }
            } else if Some(t.id) == self.player.orbit_id {
                if ended {
                    let (active, spare) = orbit_release(
                        self.player.orbit_id
                            .map(|id| (id, self.player.orbit_last)),
                        self.player.orbit2_id
                            .map(|id| (id, self.player.orbit2_last)),
                        t.id);
                    self.player.orbit_id = active.map(|a| a.0);
                    if let Some(a) = active {
                        self.player.orbit_last = a.1;
                    }
                    self.player.orbit2_id = spare.map(|a| a.0);
                } else if t.phase != TouchPhase::Started {
                    let d = (p - self.player.orbit_last) / s;
                    let (y, pi) = cam_drag_mode(self.player.cam_yaw,
                        self.player.cam_pitch, d,
                        self.settings.cam_sens,
                        self.settings.cam_invert,
                        self.world.interior.is_some(),
                        self.settings.cam_mode);
                    self.player.cam_yaw = y;
                    self.player.cam_pitch = pi;
                    self.player.orbit_last = p;
                }
            } else {
                // satu sentuhan = tombol terdekat saja
                // (radius sentuh Besar tumpang tindih grid
                // kompak: dulu Serang+Skill dobel)
                let nearest = (0..12)
                    .filter(|&i| !(i == 1
                        && labels[1].is_empty())
                        && in_btn(i, p))
                    .min_by(|&a, &b| {
                        let da = (p - vec2(btns[a].0, btns[a].1)).length();
                        let db = (p - vec2(btns[b].0, btns[b].1)).length();
                        da.partial_cmp(&db)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    });
                if let Some(i) = nearest {
                    if t.phase == TouchPhase::Started { pressed[i] = true; }
                    if !ended { held[i] = true; }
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
        // stik kiri gamepad bila joystick sentuh tidak aktif
        if self.player.joy_id.is_none() {
            let ls = self.settings.pad.left_stick();
            if ls.length_squared() > 0.0 { joy = ls; }
        }
        let advance = tap || is_key_pressed(KeyCode::Space)
            || enter_pressed()
            || self.settings.pad_edge & 1 != 0; // A gamepad
        // self.combat.trauma meluruh pakai waktu nyata supaya shake tidak membeku di hit-stop
        self.combat.trauma = (self.combat.trauma - raw_dt * 1.6).max(0.0);
        self.combat.fov_kick_t =
            (self.combat.fov_kick_t - raw_dt).max(0.0);
        if self.combat.fov_kick_t <= 0.0 {
            self.combat.fov_kick_deg = 0.0;
        }
        // overlay peta/toko/sosial = pause lembut: timer tempur membeku,
        // kalau tidak guard break/skill cooldown bisa ditunggu pulih
        // dengan aman di dalam overlay sementara slime membeku
        let overlay = self.progress.state == State::Talk
            || self.settings.map_open || self.settings.shop_open
            || self.settings.sound_open || self.settings.settings_open
            || self.settings.bag_open || self.settings.help_open
            || self.settings.bind_open
            || self.settings.social_open.is_some();
        if overlay {
            // buffer skill tidak boleh membeku lalu menyala basi
            // sesudah overlay ditutup
            self.guard.heal_buf = 0.0;
                                reset_skill_buffers(&mut self.guard.skill_buf,
                                &mut self.guard.skill2_buf);
            self.combat.atk_buf = 0.0;
            self.guard.dash_buf = 0.0;
            self.player.jump_buf = 0.0;
            self.guard.anti_pending = false;
            self.guard.twohand_buf = 0.0;
            self.guard.guard_queue = false;
        }
        let dt = if overlay { 0.0 } else { dt };
        // self.combat.cooldown/pose/buffer berkurang di semua self.progress.state (pakai dt: tetap
        // membeku saat hit-stop) supaya tidak bocor melewati dialog;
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
        self.guard.twohand_t = (self.guard.twohand_t - dt).max(0.0);
        self.guard.block_stun_t =
            (self.guard.block_stun_t - dt).max(0.0);
        self.guard.twohand_buf =
            (self.guard.twohand_buf - dt).max(0.0);
        self.guard.stamina_flash_t =
            (self.guard.stamina_flash_t - dt).max(0.0);
        // blend pegangan mengejar target selama transisi
        let tw_target = if self.guard.twohand { 1.0 } else { 0.0 };
        let tw_rate = dt / TWOHAND_TRANSITION.max(0.01);
        self.guard.twohand_blend = if self.guard.twohand_blend
            < tw_target {
            (self.guard.twohand_blend + tw_rate).min(tw_target)
        } else {
            (self.guard.twohand_blend - tw_rate).max(tw_target)
        };
        for t in self.player.land_t.iter_mut() {
            *t = (*t - dt).max(0.0);
        }
        for t in self.player.hurt_t.iter_mut() { *t = (*t - dt).max(0.0); }
        self.guard.stamina_idle += dt;
        // jendela combo panah berhenti selama menarik tali:
        // langkah yang preview-nya dijanjikan tidak dicuri
        if !(self.progress.weapon == 2
             && self.guard.bow_draw_t > 0.0) {
            self.guard.combo_t = (self.guard.combo_t - dt).max(0.0);
        }
        if !(self.progress.weapon == 2
             && self.guard.bow_draw_t > 0.0) {
            self.guard.counter_t = (self.guard.counter_t - dt).max(0.0);
        }
        self.guard.parry_fx_t = (self.guard.parry_fx_t - raw_dt).max(0.0); // flash pakai waktu nyata
        self.combat.cue_cd = (self.combat.cue_cd - dt).max(0.0);
        self.combat.contact_cue_cd = (self.combat.contact_cue_cd - dt).max(0.0);
        for cd in self.guard.skill_cd.iter_mut() { *cd = (*cd - dt).max(0.0); }
        // buff/cooldown pedang jalan terus walau ganti senjata
        for t in self.guard.sword_buff_t.iter_mut()
            .chain(self.guard.sword_skill_cd.iter_mut()) {
            *t = sword_timer_step(*t, dt);
        }
        self.guard.rage_t = sword_timer_step(self.guard.rage_t, dt);
        self.guard.rage_cd = sword_timer_step(self.guard.rage_cd, dt);
        self.guard.bow_fire_t = sword_timer_step(self.guard.bow_fire_t, dt);
        self.guard.bow_gap_t = sword_timer_step(self.guard.bow_gap_t, dt);
        self.guard.bow_roll_t = sword_timer_step(self.guard.bow_roll_t, dt);
        if self.guard.bow_roll_t <= 0.0 {
            self.guard.bow_roll_armed = false;
        }
        self.guard.skill_buf = skill_buffer_step(self.guard.skill_buf, dt, false);
        self.guard.skill2_buf = skill_buffer_step(self.guard.skill2_buf, dt, false);
        self.guard.heal_buf = skill_buffer_step(self.guard.heal_buf, dt, false);
        self.guard.mage_switch_cd =
            sword_timer_step(self.guard.mage_switch_cd, dt);
        self.guard.mage_heal_cd =
            sword_timer_step(self.guard.mage_heal_cd, dt);
        self.guard.cahaya_heal_cd =
            sword_timer_step(self.guard.cahaya_heal_cd, dt);
        for cd in self.guard.mage_skill_cd.iter_mut() {
            *cd = sword_timer_step(*cd, dt);
        }
        self.guard.mage_roll_t =
            sword_timer_step(self.guard.mage_roll_t, dt);
        if self.guard.mage_roll_t <= 0.0 {
            self.guard.mage_roll_armed = false;
        }
        self.tick_mage_cast(dt);
        self.guard.rel_popup_cd =
            sword_timer_step(self.guard.rel_popup_cd, dt);
        self.guard.dash_cd = (self.guard.dash_cd - dt).max(0.0);
        self.guard.dash_buf = (self.guard.dash_buf - dt).max(0.0);
        for g in self.guard.dash_ghosts.iter_mut() { g.3 += raw_dt; }
        self.guard.dash_ghosts.retain(|g| g.3 < 0.24);
        // cincin membeku di overlay seperti partikel (fr.dt=0),
        // tapi tetap waktu nyata saat hit-stop (ring_dt)
        ring_system(&mut self.entities.world,
                    ring_dt(overlay, raw_dt));
        if top_tap.is_some() { self.cancel_bow_draw(); }
        match top_tap {
            Some(0) => { // Peta satu ketuk
                if !self.mage_action_allowed() {
                    self.show_banner("Selesaikan cast dulu untuk membuka peta.".into(), 1.4, BANNER_NORMAL);
                } else if self.world.interior.is_some() {
                    self.show_banner("Keluar bangunan dulu untuk membuka peta.".into(), 1.8, BANNER_NORMAL);
                } else {
                    self.clear_mage_cast();
                    self.guard.heal_buf = 0.0;
                    reset_skill_buffers(&mut self.guard.skill_buf,
                                        &mut self.guard.skill2_buf);
                    self.settings.map_open = true;
                    self.settings.panel_guard = true;
                    self.settings.map_confirm = None;
                    self.settings.map_confirm_tile = None;
                    self.settings.map_msg.clear();
                    self.player.joy_id = None;
                }
            }
            Some(_) => { // Pengaturan: Kidal/FPS/Tombol/Suara/grinding
                if !self.mage_action_allowed() {
                    self.show_banner("Selesaikan cast dulu untuk membuka Pengaturan.".into(), 1.4, BANNER_NORMAL);
                } else {
                self.clear_mage_cast();
                self.guard.heal_buf = 0.0;
                reset_skill_buffers(&mut self.guard.skill_buf,
                                    &mut self.guard.skill2_buf);
                self.settings.settings_open = true;
                self.settings.panel_guard = true;
                self.settings.menu_sel = 0;
                self.settings.delete_confirm = false;
                self.player.joy_id = None;
                }
            }
            None => {}
        }

        if compass_tap {
            self.reset_camera();
            self.play_sfx(SND_BLIP, 0.6);
        }
        // yaw/pitch terhalus bebas frame-rate (rate 16: responsif
        // tanpa jitter); jalan juga saat dialog supaya reset
        // sebelum dialog selesai, berhenti di judul/splash
        if self.progress.state == State::Play
            || self.progress.state == State::Talk {
            self.player.cam_yaw_s = cam_smooth_yaw(
                self.player.cam_yaw_s, self.player.cam_yaw,
                raw_dt, 16.0);
            self.player.cam_pitch_s = cam_smooth(
                self.player.cam_pitch_s, self.player.cam_pitch,
                raw_dt, 16.0);
        }
        self.world.door_grace = (self.world.door_grace - dt).max(0.0);
        Frame { dt, raw_dt, time, s, view_w, aspect, oy, btns, btn_r, joy_home,
            joy_r, labels, top_btns, compass, held, pressed, joy,
            advance, tap_pos, taps, near_door, parry_edge, near_npc,
            near_villager, near_resident, near_upper, near_stair,
            near_wardrobe,
            near_water, near_boat,
            boat_landing, near_loot }
    }

    // lapisan ambient per tempat/waktu + ducking overlay halus
    // (audio-design: bus ambience di bawah SFX, duck saat bicara).
    // Target dihitung 4x/detik, volume digeser halus tiap frame.
    // advance = jam dunia maju frame ini (Play, dt>0);
    // pause/dialog/judul: penghalusan cuaca + guntur ditahan
    fn update_ambient(&mut self, fr: &Frame, advance: bool) {
        // cuaca: target murni seed+jam+biome pemimpin,
        // dihaluskan tau 8 dtk (batas biome tidak melompat).
        // Interior berteduh (hujan tidak digambar, suara
        // teredam rain_gain) tapi jadwal tetap jalan dengan
        // bobot netral desa, supaya hujan reda di luar juga
        // reda sayupnya di dalam; keluar mengejar biome asli.
        if advance {
            let leader = self.player.hero_pos[self.player.leader];
            let bi = if self.world.interior.is_some() {
                BI_DESA as usize
            } else {
                biome((leader.x / T) as i32,
                      (leader.y / T) as i32)
            };
            let target = weather_target(self.world.seed,
                                        self.world.clock, bi);
            self.settings.weather_i = weather_smooth(
                self.settings.weather_i, target, fr.raw_dt);
        }
        // petir badai: kilat visual di render, guntur menyusul
        // jeda deterministik; interior teredam, judul senyap
        let flash = if advance {
            lightning_flash(self.world.seed,
                self.world.clock, self.settings.weather_i)
        } else { 0.0 };
        if flash > 0.0 {
            let id = lightning_id(self.world.clock);
            if id != self.settings.strike_seen {
                self.settings.strike_seen = id;
                // guntur tertunda tidak ditimpa jeda lebih
                // panjang: yang paling awal bunyi duluan
                let delay = thunder_delay(self.world.seed, id);
                self.settings.thunder_t =
                    if self.settings.thunder_t <= 0.0 { delay }
                    else { self.settings.thunder_t.min(delay) };
            }
        }
        if advance && self.settings.thunder_t > 0.0 {
            self.settings.thunder_t -= fr.raw_dt;
            if self.settings.thunder_t <= 0.0
                && self.progress.state != State::Title {
                let vol = if self.world.interior.is_some() {
                    0.32 } else { 0.85 };
                self.play_sfx(SND_THUNDER, vol);
            }
        }
        self.settings.amb_t -= fr.raw_dt;
        self.settings.voice_cd = (self.settings.voice_cd - fr.raw_dt).max(0.0);
        if self.settings.amb_t <= 0.0 {
            self.settings.amb_t = 0.25;
            let leader = self.player.hero_pos[self.player.leader];
            let phase = phase_of(self.world.clock);
            let mut t = [0.0f32; AMB_LAYERS]; // hari, air, pasar, masjid, malam, bambu, hutan, gunung, terjun
            if self.world.interior.is_some() {
                // interior: dunia luar sayup, ikut siang/malam
                if phase == Phase::Night { t[4] = 0.03; }
                else { t[0] = 0.03; }
                if phase != Phase::Night
                    && self.world.resident.map_or(false, |r| r.shop) {
                    t[2] = 0.08;
                }
            } else {
                match phase {
                    Phase::Night => { t[4] = 0.20; t[0] = 0.02; }
                    Phase::Evening => { t[4] = 0.10; t[0] = 0.10; }
                    Phase::Dawn => { t[0] = 0.20; }
                    Phase::Midday => { t[0] = 0.13; }
                    _ => { t[0] = 0.17; }
                }
                if fr.near_water { t[1] = 0.26; }
                if self.world.boat.aboard { t[1] = 0.42; }
                // tepi laut: lapisan air rekaman asli lebih keras
                // (ombak dari lapisan yang sama, bukan aset baru)
                if crate::pcg::is_sea(crate::pcg::current_seed(),
                        (leader.x / T) as i32,
                        (leader.y / T) as i32 + 14) {
                    t[1] = t[1].max(0.34);
                }
                let poi_d = |kind: u8| self.world.pois.iter()
                    .filter(|p| p.kind == kind)
                    .map(|p| (vec2(p.tile.0 as f32 * T,
                                   p.tile.1 as f32 * T) - leader).length())
                    .fold(f32::MAX, f32::min);
                if poi_d(POI_POND) < 26.0 * T { t[1] = t[1].max(0.22); }
                let market_d = poi_d(POI_MARKET).min(poi_d(POI_SHOP));
                if market_d < 30.0 * T && phase != Phase::Night {
                    t[2] = 0.22 * (1.0 - market_d / (30.0 * T) * 0.6);
                }
                let mosque_d = poi_d(POI_MOSQUE);
                if mosque_d < 32.0 * T {
                    t[3] = 0.17 * (1.0 - mosque_d / (32.0 * T) * 0.6);
                    t[2] *= 0.35; // halaman masjid tenang
                }
                // warga berkumpul dekat = gumam pasar/plaza
                let crowd = self.world.villagers.iter()
                    .filter(|v| (v.pos - leader).length() < 15.0 * T)
                    .count();
                if crowd >= 3 && phase != Phase::Night {
                    t[2] = t[2].max(0.16);
                }
            }
            if self.world.interior.is_none() {
                // lapisan alam aset baru: bambu tepi air, hutan
                // jati, angin gunung, air terjun tebing-danau
                let (ltx, lty) = ((leader.x / T) as i32,
                                  (leader.y / T) as i32);
                let (mut trees, mut rocks, mut waters) = (0, 0, 0);
                for dy in (-12..=12).step_by(3) {
                    for dx in (-12..=12).step_by(3) {
                        match tile_at(ltx + dx, lty + dy) {
                            TK_TREE => trees += 1,
                            TK_ROCK => rocks += 1,
                            TK_WATER => waters += 1,
                            _ => {}
                        }
                    }
                }
                // penekanan ambient per biome (lapisan rekaman
                // berlisensi bebas lama, tanpa aset baru):
                // bambu/mangrove berdesir, jati/pinus hutan,
                // puncak/gunung/savana angin, tepi air ombak/
                // sungai, bunga/padang burung siang
                let bi = biome(ltx, lty) as u8;
                if (trees >= 3 && waters >= 1
                    || matches!(bi, BI_BAMBU | BI_MANGROVE))
                    && phase != Phase::Night {
                    t[5] = 0.20;
                }
                if matches!(bi, BI_JATI | BI_PINUS)
                    && phase != Phase::Night {
                    t[6] = 0.20;
                }
                if matches!(bi, BI_PUNCAK | BI_GUNUNG | BI_SAVANA)
                    || rocks >= 6 {
                    t[7] = 0.22;
                }
                if matches!(bi, BI_SUNGAI | BI_DANAU | BI_PESISIR
                    | BI_LAUT | BI_MANGROVE) {
                    t[1] = t[1].max(0.30);
                }
                if matches!(bi, BI_BUNGA | BI_PADANG | BI_SAWAH)
                    && phase != Phase::Night {
                    t[0] = t[0].max(0.20);
                }
                // air terjun: batu berbatasan air di selatan
                // dalam 30 m (tebing danau tenggara)
                let falls = (-30..=30).step_by(3).any(|dy| {
                    (-30..=30).step_by(3).any(|dx| {
                        tile_at(ltx + dx, lty + dy) == TK_ROCK
                            && tile_at(ltx + dx, lty + dy + 1)
                                == TK_WATER
                    })
                });
                if falls { t[8] = 0.30; t[1] = t[1].max(0.18); }
            }
            // tema musik adaptif: boss hidup dekat > tempur
            // (hysteresis 4 dtk supaya tidak flip-flop di tepi
            // aggro) > perahu/biome/malam (music_theme murni).
            // Tema yang belum tergenerasi tertunda: tema lama
            // bertahan sampai tema target siap (tanpa senyap).
            let boss_near = join2(&self.entities.world.monster,
                                  &self.entities.world.pos)
                .any(|(_, m, p)| matches!(m.kind, MON_BOSS | MON_PONGGO)
                    && (p.0 - leader).length() < 28.0 * T);
            if self.engaged_near(leader, 640.0) {
                self.settings.mus_battle_hold = 4.0;
            }
            // intensitas stem vertikal: musuh terlibat dekat +
            // HP rendah + boss (target; dihaluskan per frame)
            let engaged = join2(&self.entities.world.ai,
                                &self.entities.world.pos)
                .filter(|(_, a, p)| a.state != SlimeState::Wander
                    && (p.0 - leader).length() < 640.0)
                .count();
            let hp_frac = self.progress.hp as f32
                / max_hp(self.progress.level).max(1) as f32;
            let target = battle_intensity(engaged, hp_frac, boss_near);
            self.settings.battle_intensity +=
                (target - self.settings.battle_intensity) * 0.35;
            let want = music_theme(
                self.progress.state == State::Title, boss_near,
                self.settings.mus_battle_hold > 0.0,
                self.world.boat.aboard,
                biome((leader.x / T) as i32, (leader.y / T) as i32)
                    as u8,
                phase == Phase::Night,
                self.world.interior.is_some());
            if self.settings.sounds
                .get(SND_MUS_TITLE + want)
                .map_or(false, |s| s.is_some()) {
                self.settings.mus_cur = want;
            }
            // ducking diterapkan per frame di bawah (amb_duck
            // dihaluskan, bukan target ambient dikali seketika
            // di sini -- musik dulu melompat instan)
            self.settings.amb_target = t;
            // lapisan hujan sintesis: ducking sama per frame,
            // interior teredam; hujan menenggelamkan burung halus
            self.settings.rain_target = rain_gain(
                self.settings.weather_i,
                self.world.interior.is_some());
            let wet = rain_amount(self.settings.weather_i);
            if wet > 0.0 {
                t[0] *= 1.0 - wet * 0.7; // burung siang
                t[4] *= 1.0 - wet * 0.6; // jangkrik malam
                self.settings.amb_target = t;
            }
        }
        // ducking per frame: dialog/toko/peta/sosial/bantuan/
        // overlay lain menurunkan musik+ambient+hujan halus
        // (duck_step), bukan lompatan seketika saat panel buka
        let duck = duck_gain(self.progress.state == State::Talk
            || self.settings.shop_open || self.settings.map_open
            || self.settings.sound_open || self.settings.settings_open
            || self.settings.bag_open || self.settings.help_open
            || self.settings.social_open.is_some());
        self.settings.amb_duck =
            duck_step(self.settings.amb_duck, duck, fr.raw_dt);
        // crossfade tema: slider musik x ducking terpisah dari
        // level crossfade (bus duck tidak menimpa slider pemain).
        // Masuk tempur/boss lebih cepat, keluar/jelajah halus.
        self.settings.mus_battle_hold =
            (self.settings.mus_battle_hold - fr.raw_dt).max(0.0);
        self.settings.mon_voice_cd =
            (self.settings.mon_voice_cd - fr.raw_dt).max(0.0);
        let music_gain = self.bus_level(BUS_MUSIC);
        let fade = if matches!(self.settings.mus_cur,
                               MUS_BATTLE | MUS_BOSS) {
            1.4
        } else { 0.55 };
        for k in 0..MUS_THEMES {
            let tgt = if k == self.settings.mus_cur {
                theme_vol(k)
            } else { 0.0 };
            let cur = self.settings.mus_vols[k];
            let next = cur + (tgt - cur)
                * (1.0 - (-fr.raw_dt * fade).exp());
            self.settings.mus_vols[k] = next;
            let applied = next * self.settings.amb_duck * music_gain;
            if (applied - self.settings.mus_applied[k]).abs() > 0.001 {
                self.settings.mus_applied[k] = applied;
                if let Some(Some(theme)) =
                    self.settings.sounds.get(SND_MUS_TITLE + k) {
                    set_sound_volume(theme, applied);
                }
            }
        }
        // stem intensitas: hanya di atas tema tempur, fade
        // 0,8 dtk (audio-design vertical layering); di luar
        // tempur meluruh ke nol tanpa memutus sinkron loop
        let stem_tgt = if self.settings.mus_cur == MUS_BATTLE {
            self.settings.battle_intensity
                * theme_vol(MUS_BATTLE) * 0.85
        } else { 0.0 };
        let cur = self.settings.mus_stem_vol;
        let next = cur + (stem_tgt - cur)
            * (1.0 - (-fr.raw_dt * 1.25).exp());
        self.settings.mus_stem_vol = next;
        let applied = next * self.settings.amb_duck * music_gain;
        if (applied - self.settings.mus_stem_applied).abs() > 0.001 {
            self.settings.mus_stem_applied = applied;
            if let Some(Some(stem)) =
                self.settings.sounds.get(SND_BATTLE_STEM) {
                set_sound_volume(stem, applied);
            }
        }
        for k in 0..AMB_LAYERS {
            let cur = self.settings.amb_vol[k];
            let tgt = self.settings.amb_target[k];
            let next = cur + (tgt - cur) * (1.0 - (-fr.raw_dt * 1.6).exp());
            self.settings.amb_vol[k] = next;
            let applied = next * self.settings.amb_duck * music_gain;
            if (applied - self.settings.amb_applied[k]).abs() > 0.001 {
                self.settings.amb_applied[k] = applied;
                if let Some(Some(layer)) =
                    self.settings.sounds.get(SND_AMB_DAY + k) {
                    set_sound_volume(layer, applied);
                }
            }
        }
        // lapisan hujan: crossfade 1,6/dtk seperti ambient,
        // bus musik (mute/slider/ducking halus berlaku)
        {
            let cur = self.settings.rain_vol;
            let tgt = self.settings.rain_target;
            let next = cur + (tgt - cur)
                * (1.0 - (-fr.raw_dt * 1.6).exp());
            self.settings.rain_vol = next;
            let applied = next * self.settings.amb_duck * music_gain;
            if (applied - self.settings.rain_applied).abs() > 0.001 {
                self.settings.rain_applied = applied;
                if let Some(Some(layer)) =
                    self.settings.sounds.get(SND_AMB_RAIN) {
                    set_sound_volume(layer, applied);
                }
            }
        }
        // gumam warga terdekat sesekali (pan + redaman jarak)
        self.settings.chatter_t -= fr.raw_dt;
        if self.settings.chatter_t <= 0.0 {
            self.settings.chatter_t = rand::gen_range(3.5, 8.5);
            if self.progress.state == State::Play
                && self.world.interior.is_none()
                && self.settings.social_open.is_none()
                && !self.settings.shop_open && !self.settings.map_open
                && !self.settings.sound_open
                && !self.settings.settings_open && !self.settings.bag_open
                && self.settings.voice_cd <= 0.0
                && phase_of(self.world.clock) != Phase::Night {
                let leader = self.player.hero_pos[self.player.leader];
                if let Some(v) = self.world.villagers.iter()
                    .filter(|v| v.state < 2 && !v.talk)
                    .min_by(|a, b| (a.pos - leader).length()
                        .partial_cmp(&(b.pos - leader).length())
                        .unwrap_or(std::cmp::Ordering::Equal)) {
                    let rel = v.pos - leader;
                    if rel.length() < 14.0 * T {
                        self.play_voice(VOICE_CHATTER,
                                   v.name + v.role, 0.55, rel);
                        self.settings.voice_cd = 2.5;
                    }
                }
            }
        }
        // suara hewan ambient: pindai anchor hewan yang sama
        // dengan render (animal_at_biome) radius 18 m, pilih
        // satu kandidat acak berbobot dekat, cooldown global
        // 3,5-8 dtk + jenis terakhir tidak diulang. Burung/
        // camar dari biome bila tidak ada hewan darat dekat.
        self.settings.animal_t -= fr.raw_dt;
        if self.settings.animal_t <= 0.0 {
            self.settings.animal_t = rand::gen_range(3.5, 8.0);
            let phase = phase_of(self.world.clock);
            let night = phase == Phase::Night;
            // readiness SEBELUM pindai 37x37 tile: belum ada
            // suara hewan siap = coba lagi 0,25 dtk tanpa rescan
            // (retry lama memindai ulang tiap 0,25 dtk, dan load
            // gagal permanen = rescan selamanya). Kandidat di
            // bawah hanya jenis yang siap, jadi pick tidak
            // pernah memicu retry sesudah pindai.
            let ready: [bool; ANIMAL_VOICES] = std::array::from_fn(
                |k| self.settings.sounds.get(SND_ANIMAL + k)
                    .map_or(false, |s| s.is_some()));
            let can = self.progress.state == State::Play
                && self.world.interior.is_none()
                && !self.settings.map_open && !self.settings.shop_open;
            if can && !ready.iter().any(|&r| r) {
                self.settings.animal_t = 0.25;
            } else if can {
                let leader = self.player.hero_pos[self.player.leader];
                let (ltx, lty) = ((leader.x / T) as i32,
                                  (leader.y / T) as i32);
                let shops = &self.world.shops;
                let mut cand: Vec<(usize, Vec2)> = Vec::new();
                with_world(|w| {
                    let kinds: Vec<u8> = (0..w.nodes.len())
                        .map(|i| village_kind(w, i, shops)).collect();
                    for ty in lty - 18..=lty + 18 {
                        for tx in ltx - 18..=ltx + 18 {
                            let tile = w.tile(tx, ty);
                            if !matches!(tile, TK_WATER | TK_PLAZA
                                         | TK_PATH | TK_GRASS
                                         | TK_FIELD) { continue; }
                            let h = hash2(tx, ty);
                            let bi = w.biome_at(tx, ty) as u8;
                            if h % 89 != 0 && animal_at_biome(
                                tile, h, None, bi).is_none() {
                                continue;
                            }
                            if let Some(kind) = animal_at_biome(
                                tile, h,
                                node_at(w, tx, ty)
                                    .map(|i| kinds[i]), bi) {
                                if animal_audible(kind as usize,
                                                  phase)
                                    && ready.get(kind as usize)
                                        .copied().unwrap_or(false) {
                                    cand.push((kind as usize,
                                        vec2(tx as f32 * T,
                                             ty as f32 * T)
                                        - leader));
                                }
                            }
                        }
                    }
                });
                let bi = biome(ltx, lty) as u8;
                if cand.is_empty() && !night {
                    if ready[7] && matches!(bi, BI_PESISIR | BI_LAUT
                                | BI_MANGROVE) {
                        cand.push((7, vec2(rand::gen_range(-300.0, 300.0),
                                            rand::gen_range(-200.0, 300.0))));
                    } else if ready[6] && matches!(bi, BI_JATI | BI_PINUS
                                       | BI_BAMBU | BI_BUNGA
                                       | BI_PADANG) {
                        cand.push((6, vec2(rand::gen_range(-350.0, 350.0),
                                            rand::gen_range(-250.0, 250.0))));
                    }
                }
                // satu spesies saja: tetap bunyi (helper murni),
                // bukan dibuang semua jadi senyap
                animal_anti_repeat(&mut cand,
                                   self.settings.animal_last);
                if !cand.is_empty() {
                    // berbobot dekat: urut jarak, pilih dari 6
                    // terdekat supaya suara terasa dari sumbernya
                    cand.sort_by(|a, b| a.1.length()
                        .partial_cmp(&b.1.length())
                        .unwrap_or(std::cmp::Ordering::Equal));
                    let pick = cand[rand::gen_range(
                        0usize, cand.len().min(6))];
                    // pick pasti siap (kandidat tersaring ready)
                    self.settings.animal_last = pick.0 as i32;
                    // bus SFX (suara dunia), volume naik ~20%
                    // dari era bus musik: redaman spasial baru
                    // lebih jujur di jarak jauh
                    let mut vol = [0.60f32, 0.58, 0.62, 0.50, 0.65,
                               0.55, 0.48, 0.52][pick.0];
                    // burung/camar (6/7) tenggelam suara hujan
                    if pick.0 >= 6 {
                        vol *= 1.0 - rain_amount(
                            self.settings.weather_i) * 0.7;
                    }
                    self.play_sfx_at(SND_ANIMAL + pick.0, vol, pick.1);
                }
            }
        }
    }

    // update: koordinator dialog, warga/quest, gerak/pendamping, tempur, AI, konteks, kamera.
    fn update(&mut self, fr: &Frame) {
        // normalisasi indeks state sekali per frame: leader/
        // senjata/pakaian/NPC/alat dari save/input/state basi
        // tidak pernah mengindeks array tetap di luar batas
        self.player.leader = idx_clamp(self.player.leader, 2);
        self.progress.weapon = idx_clamp(self.progress.weapon, 4);
        for sel in &mut self.progress.outfit_sel {
            *sel = idx_clamp(*sel, OUTFIT_COUNT);
        }
        self.progress.talk_npc = idx_clamp(self.progress.talk_npc, 3);
        self.progress.tool_equipped =
            idx_clamp(self.progress.tool_equipped, 4);
        self.update_ambient(fr, weather_advances(
            self.progress.state == State::Play, fr.dt));
        let was_play = self.progress.state == State::Play;
        if self.progress.state == State::Talk {
            self.update_talk(fr);
        }
        if was_play {
            if self.update_villagers_and_quests(fr) { return; }
            let input = self.update_movement_and_companion(fr);
            self.update_combat_and_skills(fr, input);
            let died = self.update_projectiles_and_enemies(fr);
            self.update_context_and_doors(fr, died);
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
                target_cam.x = target_cam.x.clamp(-WORLD_HALF as f32 * T, WORLD_HALF as f32 * T - fr.view_w);
                target_cam.y = target_cam.y.clamp(-WORLD_HALF as f32 * T, WORLD_HALF as f32 * T - VIEW_H);
            }
            self.player.cam += (target_cam - self.player.cam) * (1.0 - (-fr.dt * 6.0).exp());
        }
    }

    fn update_talk(&mut self, fr: &Frame) {
        {
            let total = if self.progress.talk_text.is_empty() {
                npc_lines(self.progress.talk_npc).len()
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
                if is_key_pressed(KeyCode::Y) || self.settings.pad_edge & 1 != 0 { pick = Some(true); }
                if is_key_pressed(KeyCode::N) || self.settings.pad_edge & 2 != 0 { pick = Some(false); }
                if let Some(yes_pick) = pick {
                    self.play_sfx(SND_BLIP, 0.8);
                    let action = self.progress.talk_action;
                    self.progress.talk_action = TalkAction::None;
                    self.progress.state = State::Play;
                    self.progress.talk_text.clear();
                    self.combat.atk_gate = true;
                    match (action, yes_pick) {
                        (TalkAction::Offer(q), true) => {
                            self.progress.quest = Some(q);
                            self.show_banner(format!( "Quest diterima: {}", q.objective()), 3.0, BANNER_NORMAL);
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
                            self.show_banner( "Quest dibatalkan. Warga memaklumi.".into(), 2.4, BANNER_NORMAL);
                        }
                        (TalkAction::RestartEscort, true) => {
                            self.show_banner( "Keluar rumah ini, ia akan mengikutimu.".into(), 2.6, BANNER_NORMAL);
                        }
                        _ => {}
                    }
                }
            } else if fr.advance {
                self.play_sfx(SND_BLIP, 0.7);
                self.progress.talk_line += 1;
                if self.progress.talk_line >= total {
                    self.progress.state = State::Play;
                    self.progress.talk_text.clear();
                    self.progress.talk_action = TalkAction::None;
                    self.combat.atk_gate = true;
                }
            }
        }
    }

    fn update_villagers_and_quests(&mut self, fr: &Frame) -> bool {
        {
            // discovery node desa (fast travel): masuk radius node
            // membuka tujuan; banner + simpan sekali per node
            if self.world.interior.is_none() {
                let lt = ((self.player.hero_pos[self.player.leader].x / T).floor() as i32,
                          (self.player.hero_pos[self.player.leader].y / T).floor() as i32);
                let (visited, found) = with_world(|w|
                    visited_mark(self.world.visited, &w.nodes, lt));
                if let Some(i) = found {
                    self.world.visited = visited;
                    let is_ponggo = with_world(|w|
                        ponggo_villages(w).contains(&i));
                    self.show_banner(if is_ponggo {
                        format!("Desa {} ditemukan! Ini desa PONGGO: malam berbahaya, peti hadiahnya bagus.", village_name(i))
                    } else {
                        format!("Desa {} ditemukan! Buka Peta untuk perjalanan cepat.", village_name(i))
                    }, 3.2, BANNER_NORMAL);
                    self.play_sfx(SND_BLIP, 0.9);
                }
            }
            quest_cd_tick(&mut self.progress.quest_cds, fr.dt);
            // autosave progres tiap 15 dtk saat bermain (atomik,
            // save.rs); overlay pause tidak menggerakkan timer ini
            self.progress.save_t += fr.dt;
            if self.progress.save_t >= 15.0 {
                self.autosave();
            }
            self.progress.fear_t =
                (self.progress.fear_t - fr.dt).max(0.0);
            // jam dunia + warga aktif (FSM jadwal: jalan -> kerja
            // -> fase berikutnya; kabur/kesal dari interaksi).
            // Hanya warga dekat pemain disimulasikan penuh; yang
            // jauh melompat ke tujuan fase baru supaya lokasi
            // aktif selalu terisi saat pemain tiba (game-ai:
            // perception/LOD, bukan simulasi 1 km penuh).
            self.world.clock += fr.dt;
            if self.world.interior.is_none() {
                let phase = phase_of(self.world.clock);
                let leader_pos = self.player.hero_pos[self.player.leader];
                // budget AI Fase 2 diukur dari snapshot-nya
                let t_ai = get_time();
                let pois = std::mem::take(&mut self.world.pois);
                let rep_all = &self.world.rep;
                // snapshot AI NPC (cap perf): posisi tetangga
                // dekat untuk separasi, NPC hostile bertarung
                // untuk reaksi sosial, titik berteduh POI node.
                // Escort/quest/toko interior tidak ikut di sini.
                let mut near_pos: Vec<(usize, Vec2)> = Vec::new();
                let mut hostile_pos: Vec<Vec2> = Vec::new();
                for (i, v) in self.world.villagers.iter().enumerate() {
                    let d = (v.pos - leader_pos).length();
                    if d < 1200.0 && near_pos.len() < 48 {
                        near_pos.push((i, v.pos));
                    }
                    if matches!(v.state, 4..=7) && d < 700.0
                        && hostile_pos.len() < 16 {
                        hostile_pos.push(v.pos);
                    }
                }
                let storm_i = self.settings.weather_i;
                // titik berteduh hanya dialokasi saat badai
                // bisa aktif/berlanjut (>=0,80 hysteresis);
                // di bawah itu tidak ada yang memakainya
                let shelter_pts: Vec<(usize, Vec2, u8)> =
                    if storm_i >= 0.80 {
                        pois.iter()
                            .filter(|p| matches!(p.kind,
                                POI_PLAZA | POI_MARKET
                                | POI_MOSQUE | POI_SHOP))
                            .map(|p| (p.node,
                                vec2(p.tile.0 as f32 * T + 16.0,
                                     p.tile.1 as f32 * T + 16.0),
                                p.kind))
                            .collect()
                    } else { Vec::new() };
                // suara pukulan NPC diantre: loop meminjam
                // villagers, wrapper bus/mute dipanggil sesudahnya
                let mut npc_sfx: Vec<(usize, f32)> = Vec::new();
                // sim LOD (optim.rs): frame penghitung stagger +
                // warga panel sosial Near di <=95 m (Dormant
                // >95 m menang untuk semua). Escort/quest
                // penghuni bukan Villager (jalur sendiri, penuh).
                self.world.sim_frame =
                    self.world.sim_frame.wrapping_add(1);
                let sim_frame = self.world.sim_frame;
                let social_open = self.settings.social_open;
                for (vi, v) in self.world.villagers.iter_mut()
                        .enumerate() {
                    let dist = (v.pos - leader_pos).length();
                    // reset jadwal: ganti fase (ditunda saat
                    // tempur/kabur dekat pemain) ATAU NPC
                    // tempur/kabur >95 tile (tidak disimulasikan,
                    // tanpa reset membeku hostile selamanya).
                    // Bandit dikecualikan dari jadwal desa:
                    // targetnya selalu titik sergapan.
                    let far_reset = npc_far_combat_reset(v.state, dist);
                    if far_reset
                        || (v.phase != phase
                            && npc_schedule_due(v.state)) {
                        v.phase = phase;
                        if v.state <= 3 || far_reset {
                            v.provoke = 0; v.hp = v.max_hp;
                            v.retreat_used = false;
                            v.retreat_pending = false;
                            clear_npc_status(v);
                        }
                        v.sheltering = false; v.yield_t = 0.0;
                        v.aggro_cd = 0.0; // reset jadwal/far
                        v.activity = activity_age(v.role, v.age, phase,
                            v.pick + clock_day(self.world.clock) as usize);
                        v.target = npc_schedule_target(v.bandit,
                            v.ambush,
                            activity_target(&pois, v.node,
                                v.home, v.activity, v.pick));
                        v.best_dist = f32::INFINITY; v.stuck_t = 0.0;
                        v.state = 0;
                        v.work = if v.bandit { 7 }
                            else { work_for(v.activity) };
                        if dist > NPC_FAR_RESET_DIST {
                            v.pos = v.target; // tiba sebelum pemain
                            v.state = 1;
                            v.timer = 8.0 + (v.pick % 12) as f32;
                        }
                    }
                    if npc_far_lod_step(v, dist, &pois) {
                        v.lod_acc = 0.0; // Dormant: tanpa catch-up
                        continue;
                    }
                    // Mid/Far hanya warga damai state 0/1 tanpa
                    // status/dialog: bandit, tempur/kabur/kesal
                    // (2..=7), talk, panel sosial, burn/bara/
                    // slow/root Near tiap frame -- tapi hanya
                    // di <=95 m; gerbang Dormant di atas menang
                    // di jarak lebih jauh untuk semua. Reset
                    // fase jadwal + far-LOD di atas tetap jalan
                    // tiap frame, jadi jadwal tidak tertunda;
                    // langkah yang jalan memakai dt terakumulasi
                    // (kecepatan/timer kira-kira sama, jalur
                    // bisa drift dari Near karena steering/
                    // separasi disampel lebih jarang).
                    let force_near = v.bandit || v.state > 1
                        || v.talk || social_open == Some(vi)
                        || v.burn_t > 0.0 || v.ember_t > 0.0
                        || v.root_t > 0.0 || v.slow != SLOW_NONE;
                    let lod = sim_lod(dist / T, force_near);
                    // overlay dt=0: warga throttled membeku
                    // utuh, akumulasi tidak dikonsumsi saat pause
                    if lod != SimLod::Near && fr.dt <= 0.0 {
                        continue;
                    }
                    if !sim_step_due(sim_frame, vi, lod) {
                        v.lod_acc += fr.dt;
                        continue;
                    }
                    // dt=0 (overlay): langkah Near jalan
                    // dengan vdt 0 seperti dulu, akumulasi
                    // Mid/Far yang pending tidak dikonsumsi
                    let vdt = if fr.dt > 0.0 {
                        let d = sim_acc_dt(v.lod_acc, fr.dt);
                        v.lod_acc = 0.0; d
                    } else { 0.0 };
                    v.flash = (v.flash - vdt).max(0.0);
                    v.aggro_cd = (v.aggro_cd - vdt).max(0.0);
                    v.slow = slow_tick(v.slow, vdt);
                    v.root_t = slow_step(v.root_t, vdt);
                    v.root_immune_t =
                        slow_step(v.root_immune_t, vdt);
                    v.root_chain_t =
                        slow_step(v.root_chain_t, vdt);
                    let ef = aim_speed_factor(v.slow,
                                              v.root_t);
                    // burn panah + bara mage jalan sendiri-sendiri
                    let mut dot_dmg = 0;
                    if v.burn_t > 0.0 {
                        let (bt, acc, dmg) = burn_step(
                            v.burn_t, v.burn_acc, vdt, BURN_TICK);
                        v.burn_t = bt; v.burn_acc = acc;
                        dot_dmg += dmg;
                    }
                    if v.ember_t > 0.0 {
                        let (bt, acc, dmg) = burn_step(
                            v.ember_t, v.ember_acc, vdt,
                            MAGE_BURN_TICK);
                        v.ember_t = bt; v.ember_acc = acc;
                        dot_dmg += dmg;
                    }
                    if dot_dmg > 0 {
                        v.hp = (v.hp - dot_dmg).max(1);
                        v.flash = v.flash.max(0.12);
                        // tick saat bandit mundur = menyerah
                        // (pending bersih); state 3 tidak
                        // di-retrigger, tempur tidak diganggu
                        (v.state, v.timer, v.retreat_pending) =
                            npc_dot_transition(v.state, v.timer,
                                v.bandit, v.retreat_pending);
                    }
                    // root Tanah: NPC/bandit diam total sesudah
                    // burn tick di atas tetap berjalan
                    if v.root_t > 0.0 { v.moving = false; continue; }
                    // bandit menyerang saat pemain dekat; warga
                    // membela diri bila diprovokasi berulang /
                    // reputasi sangat buruk (peringatan dulu)
                    // pemicu jarak tidak menembus dinding:
                    // bandit/warga di balik rumah tidak
                    // memperingatkan pemain yang tak terlihat
                    if vdt > 0.0 && v.state <= 1
                        && npc_warning_trigger(v.bandit, dist,
                            npc_should_defend(v.provoke,
                                rep_all.get(v.node).copied()
                                    .unwrap_or(0), v.role, v.age),
                            !shot_blocked(v.pos,
                            leader_pos - vec2(0.0, 10.0)),
                            v.aggro_cd) {
                        v.state = 4; v.timer = 0.8;
                    }
                    // reaksi sosial + berteduh badai: hanya
                    // menimpa gerak state 0/1 warga (bandit,
                    // escort, quest/toko interior tidak kena;
                    // warga tetap state 0/1 = bisa disapa di
                    // titik berteduh luar ruangan, tidak pernah
                    // masuk bangunan/interior FSM).
                    v.shelter_cd = (v.shelter_cd - vdt).max(0.0);
                    if v.state >= 2 && v.sheltering {
                        npc_restore_schedule(v, &pois);
                    }
                    let react = if !v.bandit && v.state <= 1 {
                        npc_hostile_near(v.pos, &hostile_pos, v.age)
                    } else { None };
                    // overlay dt=0: berteduh membeku (tidak
                    // mulai/timeout/selesai); di luar gerbang
                    // (jauh >=1600/teleport/mati/state tempur)
                    // berteduh basi dibersihkan, cd dipertahankan
                    if !v.bandit && v.state <= 1 && dist < 1600.0 && vdt > 0.0 {
                        let active = storm_shelter_active(
                            v.sheltering, storm_i);
                        if active && v.shelter_cd <= 0.0 {
                            if !v.sheltering {
                                let home_pos = vec2(
                                    v.home.0 as f32 * T + 16.0,
                                    v.home.1 as f32 * T + 16.0);
                                let mut point = npc_shelter_point(
                                    v.pos, home_pos, &shelter_pts,
                                    v.node, v.role, v.pick);
                                if blocked(point) {
                                    // coba cincin titik bebas di
                                    // sekitar titik berteduh,
                                    // lalu pintu rumah, lalu diam
                                    // di tempat (selalu terjangkau)
                                    let mut found = None;
                                    for k in 0..8 {
                                        let a = k as f32
                                            * std::f32::consts::FRAC_PI_4;
                                        let p = point + vec2(
                                            a.cos(), a.sin()) * 44.0;
                                        if !blocked(p) {
                                            found = Some(p); break;
                                        }
                                    }
                                    point = found.unwrap_or(
                                        if blocked(home_pos) {
                                            v.pos } else { home_pos });
                                }
                                v.sheltering = true;
                                v.shelter_t = shelter_timeout(
                                    (point - v.pos).length());
                                v.target = point;
                                v.state = 0; v.work = 6;
                                v.best_dist = f32::INFINITY;
                                v.stuck_t = 0.0;
                            } else if v.state == 0 {
                                v.shelter_t -= vdt;
                                if v.shelter_t <= 0.0 {
                                    // tidak sampai: lanjut jadwal,
                                    // coba lagi sesudah jeda
                                    // (anti soft-lock berteduh)
                                    v.shelter_cd = 25.0;
                                    npc_restore_schedule(v, &pois);
                                }
                            } else {
                                // sudah berteduh: idle di luar,
                                // timer jadwal tidak mengusir
                                if v.work != 9 {
                                    v.work = 6;
                                    v.timer = v.timer.max(4.0);
                                }
                            }
                        } else if !active && v.sheltering {
                            // badai selesai: kembali jadwal
                            npc_restore_schedule(v, &pois);
                        }
                    } else if v.bandit || v.state > 1
                        || dist >= 1600.0 {
                        // jauh di luar gerbang berteduh:
                        // bersihkan + pulihkan target/kerja
                        // jadwal, bukan titik berteduh basi
                        if v.sheltering {
                            npc_restore_schedule(v, &pois);
                        }
                    }
                    // timer tempur (4..=7) dikurangi SEKALI di
                    // npc_combat_step; state lain di sini. Dulu
                    // keduanya = slow/stagger NPC separuh durasi.
                    // Menonton/kabur dari pertarungan menahan
                    // timer kerja supaya jadwal tidak retarget
                    // di tengah reaksi.
                    if !matches!(v.state, 4..=7)
                        && react.is_none() {
                        v.timer -= vdt * ef;
                    }
                    if let Some((hpos, safe, speed)) = react {
                        // anak kabur lebih jauh, dewasa/lansia
                        // mundur ke jarak aman lalu menonton
                        // menghadap pertarungan; jadwal/target
                        // tidak diubah, selesai = lanjut sendiri
                        if (v.pos - hpos).length() < safe {
                            let away = (v.pos - hpos)
                                .normalize_or_zero();
                            let away = if away == Vec2::ZERO {
                                vec2(1.0, 0.0) } else { away };
                            v.dir = companion_dash_steer(
                                v.pos, v.dir, away * 200.0,
                                vdt);
                            let old = v.pos;
                            // substep <=8 unit: vdt besar
                            // tidak melompati dinding 1 tile
                            v.pos = npc_move_step(v.pos,
                                v.dir * speed * ef * vdt);
                            v.moving = v.pos != old;
                            if v.moving {
                                v.walk = (v.walk
                                    + walk_phase_rate(speed)
                                        * ef * vdt)
                                    % std::f32::consts::TAU;
                            }
                        } else {
                            v.moving = false;
                            v.work = 6;
                            v.dir = turn_toward(v.dir,
                                (hpos - v.pos)
                                    .normalize_or_zero(), vdt);
                        }
                    } else { match v.state {
                        4..=7 => { // tempur NPC (game-ai FSM)
                            let prev_state = v.state;
                            let (mut ns, nt, strike) =
                                npc_combat_step(
                                v.state, v.timer, vdt * ef, dist,
                                v.hp, v.max_hp,
                                shot_blocked(v.pos,
                                    leader_pos - vec2(0.0, 10.0)));
                            v.state = ns; v.timer = nt;
                            // masuk kejar dari 4/6/7: anti-stuck
                            // bersih; tetap kejar = utuh
                            (v.best_dist, v.stuck_t) =
                                npc_stuck_entry(prev_state, ns,
                                    v.best_dist, v.stuck_t);
                            // bandit HP rendah pertama kali:
                            // mundur singkat lalu melawan lagi
                            // (state 2), bukan langsung menyerah;
                            // kena lagi saat mundur = menyerah
                            if ns == 2 && v.bandit
                                && !v.retreat_used {
                                v.retreat_used = true;
                                v.retreat_pending = true;
                                v.timer = 1.6;
                            }
                            v.work = 7;
                            let to_p = (leader_pos - v.pos)
                                .normalize_or_zero();
                            if to_p != Vec2::ZERO {
                                v.dir = turn_toward(v.dir, to_p,
                                    vdt);
                            }
                            v.moving = ns == 5;
                            if ns == 5 { // kejar 2,4 m/dtk
                                // bandit: strafe/mengelilingi
                                // jarak menengah lewat slot
                                // sudut indeksnya, fase mendekat
                                // berkala; hadap tetap ke pemain.
                                // Warga membela diri lurus lama.
                                let (move_dir, speed) = if v.bandit {
                                    bandit_move(v.pos, leader_pos,
                                        vi, v.hp, v.max_hp,
                                        self.world.clock
                                            + vi as f32 * 1.7)
                                } else { (v.dir, 76.0) };
                                let old = v.pos;
                                v.pos.x += move_dir.x * speed
                                    * ef * vdt;
                                if blocked(v.pos) { v.pos.x = old.x; }
                                v.pos.y += move_dir.y * speed
                                    * ef * vdt;
                                if blocked(v.pos) { v.pos.y = old.y; }
                                v.moving = v.pos != old;
                                v.walk = (v.walk
                                    + walk_phase_rate(speed) * ef * vdt)
                                    % std::f32::consts::TAU;
                                v.hop = (v.walk * 2.0).sin().abs()
                                    * 0.16; // lompatan kecil mengejar
                                // anti-stuck kejar: pagar/air
                                // terlihat (LOS jelas) tidak
                                // pernah menghabiskan kesabaran
                                // LOS, gerak terhalang selamanya.
                                // Tanpa progres >16 unit selama
                                // 8 dtk = menyerah tenang (ns=0
                                // di bawah: provoke/HP pulih).
                                // dt*ef sama seperti gerak/timer:
                                // slow tidak false give-up, root
                                // membeku di continue atas. Strafe
                                // bandit aman: fase mendekat
                                // berkala memberi progres jauh
                                // sebelum 8 dtk (tes simulasi).
                                let (best, stuck, give_up) =
                                    stuck_step(v.best_dist,
                                        v.stuck_t,
                                        (leader_pos - v.pos)
                                            .length(),
                                        vdt * ef);
                                v.best_dist = best;
                                v.stuck_t = stuck;
                                if give_up {
                                    ns = 0; v.state = 0;
                                    v.timer = 0.0;
                                    v.moving = false;
                                    v.hop = 0.0;
                                    v.best_dist = f32::INFINITY;
                                    v.stuck_t = 0.0;
                                    // jeda aggro: tanpa ini
                                    // peringatan langsung
                                    // terpicu lagi di jarak/
                                    // LOS sama, loop stuck
                                    v.aggro_cd = NPC_AGGRO_CD;
                                }
                            } else {
                                v.hop = if ns == 6 {
                                    0.10 // ancang: badan naik telegraph
                                } else { 0.0 };
                            }
                            if strike {
                                // pukulan NPC: damage 1 (bandit 2),
                                // tidak membunuh (lantai 1 HP:
                                // mereka mengusir, bukan membunuh)
                                let dmg = if v.bandit { 2 } else { 1 };
                                let away = (leader_pos - v.pos)
                                    .normalize_or_zero();
                                if parry_active(self.guard.parry_t)
                                    && self.progress.invuln <= 0.0
                                    && !dash_invulnerable(
                                        self.guard.dash_t)
                                    && self.player.jump_z[
                                        self.player.leader] < 0.55 {
                                    self.guard.parry_t = 0.0;
                                    self.guard.counter_t =
                                        COUNTER_WINDOW;
                                    v.hp = (v.hp - PARRY_DAMAGE)
                                        .max(1);
                                    v.flash = 0.25;
                                    v.state = 7; v.timer = 1.2;
                                    // banner_push langsung: loop
                                    // warga meminjam self.world,
                                    // show_banner &mut self bentrok
                                    banner_push(
                                        &mut self.combat.banner,
                                        &mut self.combat.banner_timer,
                                        &mut self.combat.banner_prio,
                                        &mut self.combat.banner_queue,
                                        "PARRY! Pukulan NPC terpental.".into(),
                                        1.4, BANNER_NORMAL);
                                    npc_sfx.push((SND_PARRY, 1.0));
                                } else if self.progress.invuln <= 0.0
                                    && !dash_invulnerable(
                                        self.guard.dash_t)
                                    && self.player.jump_z[
                                        self.player.leader] < 0.55 {
                                    let blocked = self.guard.blocking
                                        && block_covers(
                                            self.player.hero_dir[
                                                self.player.leader],
                                            -away);
                                    // pukulan NPC/bandit = fisik:
                                    // Tameng memotong, lantai 1 HP tetap
                                    let taken = buffed_damage(dmg,
                                        DmgKind::Fisik,
                                        self.guard.sword_buff_t[0],
                                        self.guard.sword_buff_t[1],
                                        blocked);
                                    if blocked {
                                        self.progress.hp =
                                            (self.progress.hp - taken)
                                                .max(1);
                                        npc_sfx.push((SND_BLOCK, 0.9));
                                        // drain/stun/guard-break sama
                                        // monster: bandit = brute,
                                        // dua tangan lebih rapuh
                                        let two = self.progress.weapon != 2
                                            && self.guard.twohand;
                                        let bh = blocked_hit(
                                            self.guard.stamina,
                                            v.bandit, two);
                                        self.guard.stamina = bh.stamina;
                                        self.guard.stamina_idle = 0.0;
                                        self.guard.stamina_flash_t = 0.35;
                                        self.guard.block_hit = true;
                                        self.guard.block_brute = v.bandit;
                                        self.guard.block_stun_t =
                                            self.guard.block_stun_t
                                                .max(bh.stun);
                                        self.player.vel += away * bh.knock;
                                        let slide = bh.knock * 0.07;
                                        self.player.hero_pos[
                                            self.player.leader]
                                            += away * slide;
                                        if blocked_leader(
                                            self.player.hero_pos[
                                                self.player.leader],
                                            false) {
                                            self.player.hero_pos[
                                                self.player.leader]
                                                -= away * slide;
                                        }
                                        self.player.hurt_t[
                                            self.player.leader] = 0.22;
                                        self.player.hurt[
                                            self.player.leader] =
                                            vec2(away.x * 0.35, 0.35);
                                        self.combat.hit_stop =
                                            self.combat.hit_stop.max(
                                                souls_hitstop(0, v.bandit));
                                        if bh.broken {
                                            self.guard.guard_break_t =
                                                GUARD_BREAK_T;
                                            self.combat.slash = 0.0;
                                            self.combat.melee_hit_t = 0.0;
                                            self.guard.blocking = false;
                                            self.guard.block_armed = false;
                                            self.guard.parry_t = 0.0;
                                            npc_sfx.push(
                                                (SND_GUARD_BREAK, 1.0));
                                            banner_push(
                                                &mut self.combat.banner,
                                                &mut self.combat.banner_timer,
                                                &mut self.combat.banner_prio,
                                                &mut self.combat.banner_queue,
                                                "GUARD BREAK! Stamina habis, guard pecah!".into(),
                                                1.6, BANNER_NORMAL);
                                        }
                                    } else {
                                        self.progress.hp =
                                            (self.progress.hp - taken)
                                                .max(1);
                                        npc_sfx.push((SND_HURT, 0.8));
                                        self.player.hurt_t[
                                            self.player.leader] = 0.38;
                                        self.player.hurt[
                                            self.player.leader] =
                                            vec2(away.x, 1.0);
                                        self.player.hero_pos[
                                            self.player.leader]
                                            += away * 20.0;
                                        if blocked_leader(
                                            self.player.hero_pos[
                                                self.player.leader],
                                            false) {
                                            self.player.hero_pos[
                                                self.player.leader]
                                                -= away * 20.0;
                                        }
                                    }
                                    self.progress.invuln = 0.9;
                                    self.combat.trauma =
                                        (self.combat.trauma + 0.35)
                                            .min(1.0);
                                }
                            }
                            if ns == 0 { v.provoke = 0; v.hp = v.max_hp;
                                v.retreat_used = false;
                                v.retreat_pending = false; }
                        }
                        2 => { // kabur menjauhi pemain
                            let away = (v.pos - leader_pos)
                                .normalize_or_zero();
                            let away = if away == Vec2::ZERO {
                                vec2(1.0, 0.0) } else { away };
                            let away = if v.bandit
                                && v.retreat_pending {
                                bandit_retreat_dir(v.pos,
                                    leader_pos, vi)
                            } else { away };
                            v.dir = companion_dash_steer(
                                v.pos, v.dir, away * 200.0, vdt);
                            // substep <=8 unit: 86*0,45=38,7
                            // unit > tile 32 tidak menembus
                            v.pos = npc_move_step(v.pos,
                                v.dir * 86.0 * ef * vdt);
                            v.moving = true;
                            v.walk = (v.walk + walk_phase_rate(86.0)
                                * ef * vdt) % std::f32::consts::TAU;
                            if v.timer <= 0.0 {
                                if v.bandit && v.retreat_pending {
                                    // mundur selesai: melawan
                                    // lagi lewat peringatan dulu
                                    // (telegraph adil), atau
                                    // pulang bila pemain pergi
                                    v.retreat_pending = false;
                                    // dekat: sembuh separuh +
                                    // peringatan, retreat_used
                                    // tetap (menyerah berikutnya);
                                    // jauh: pulang + reset
                                    let (ns, nt, hp) =
                                        bandit_retreat_end(v.hp,
                                            v.max_hp, dist);
                                    v.state = ns; v.timer = nt;
                                    v.hp = hp;
                                    if v.state == 0 {
                                        v.target = v.ambush;
                                        v.retreat_used = false;
                                    }
                                } else {
                                    v.state = 3; v.timer = 4.0;
                                }
                                v.moving = false;
                            }
                        }
                        3 => { // kesal: menghadap pemain, diam
                            v.dir = turn_toward(v.dir,
                                (leader_pos - v.pos).normalize_or_zero(),
                                vdt);
                            v.moving = false;
                            v.work = 7;
                            if v.timer <= 0.0 {
                                v.state = 0;
                                // sudah tenang: provokasi + HP pulih,
                                // tidak hostile selamanya tiap didekati
                                v.provoke = 0; v.hp = v.max_hp;
                                v.retreat_used = false;
                                v.retreat_pending = false;
                                v.work = if v.bandit { 7 }
                                    else { work_for(v.activity) };
                                if v.bandit { v.target = v.ambush; }
                            }
                        }
                        1 => { // kerja/idle di lokasi aktif
                            v.moving = false;
                            if v.work == 9 {
                                // melambai sapaan: berputar
                                // menghadap pemain dulu (render
                                // hanya melambai bila menghadap)
                                v.dir = turn_toward(v.dir,
                                    (leader_pos - v.pos)
                                        .normalize_or_zero(),
                                    vdt);
                                if v.timer <= 0.0 {
                                    v.work = if v.bandit { 7 }
                                        else if v.sheltering { 6 }
                                        else {
                                            work_for(v.activity) };
                                }
                            }
                            // warga desa marah kabur/kesal saat
                            // pemain mendekat (reputasi terasa)
                            let rep = rep_all.get(v.node)
                                .copied().unwrap_or(0);
                            if !v.bandit && rep <= -8
                                && dist < 110.0 && !v.talk {
                                v.state = if v.mood <= -3 { 2 } else { 3 };
                                v.timer = 3.0;
                            } else if v.timer <= 0.0 && v.sheltering {
                                // melambai selesai saat berteduh:
                                // idle lagi, jadwal tidak retarget
                                v.work = 6;
                                v.timer = 8.0;
                            } else if v.timer <= 0.0 {
                                // pindah titik di lokasi yang sama
                                // atau pulang/pergi sesuai fase
                                v.pick = v.pick.wrapping_add(37);
                                // bandit idle di sergapan: tidak
                                // pindah ke titik aktivitas desa
                                v.target = npc_schedule_target(
                                    v.bandit, v.ambush,
                                    activity_target(&pois, v.node,
                                        v.home, v.activity, v.pick));
                                v.best_dist = f32::INFINITY;
                                v.stuck_t = 0.0;
                                v.state = 0;
                            }
                        }
                        _ => { // jalan ke tujuan jadwal/berteduh
                            let to = v.target - v.pos;
                            if to.length() < 20.0 {
                                v.state = 1;
                                v.moving = false;
                                v.yield_t = 0.0;
                                v.timer = 8.0 + (v.pick % 14) as f32;
                                v.work = if v.bandit { 7 }
                                    else if v.sheltering { 6 }
                                    else { work_for(v.activity) };
                            } else {
                                v.dir = companion_dash_steer(
                                    v.pos, v.dir, to, vdt);
                                // pemain menghalangi jalur: jeda
                                // singkat lalu menyamping lewat,
                                // bukan mendorong/menembus pemain
                                let blocking = !v.bandit
                                    && npc_player_blocking(v.pos,
                                        v.dir, v.target,
                                        leader_pos);
                                let (yt, ymode) = npc_yield_step(
                                    v.yield_t, blocking, vdt);
                                v.yield_t = yt;
                                let move_dir = if ymode == 2 {
                                    let sign = if v.pick % 2 == 0 {
                                        1.0 } else { -1.0 };
                                    (vec2(-v.dir.y, v.dir.x)
                                        * sign + v.dir * 0.35)
                                        .normalize_or_zero()
                                } else { v.dir };
                                let speed = if ymode == 1 {
                                    0.0 } else { 40.0 * ef };
                                // 1,25 m/dtk santai x slow
                                let old = v.pos;
                                v.pos.x += move_dir.x * speed
                                    * vdt;
                                if blocked(v.pos) { v.pos.x = old.x; }
                                v.pos.y += move_dir.y * speed
                                    * vdt;
                                if blocked(v.pos) { v.pos.y = old.y; }
                                v.moving = v.pos != old;
                                if v.moving {
                                    v.walk = (v.walk
                                        + walk_phase_rate(speed) * vdt)
                                        % std::f32::consts::TAU;
                                }
                                // anti-stuck progres: meluncur di
                                // dinding tanpa mendekati tujuan
                                // 8 dtk = menyerah, kerja di sini;
                                // berteduh yang stuck kembali
                                // jadwal + jeda coba lagi
                                let (best, stuck, give_up) =
                                    stuck_step(v.best_dist, v.stuck_t,
                                               to.length(), vdt);
                                v.best_dist = best; v.stuck_t = stuck;
                                if give_up && v.sheltering {
                                    v.shelter_cd = 25.0;
                                    npc_restore_schedule(v, &pois);
                                } else if give_up {
                                    v.state = 1;
                                    v.moving = false;
                                    v.timer = 6.0;
                                    v.best_dist = f32::INFINITY;
                                    v.stuck_t = 0.0;
                                }
                            }
                        }
                    } }
                    // separasi warga damai (plaza/kerja/
                    // berteduh/menonton tidak menumpuk);
                    // tempur/kabur/bandit tidak digeser
                    if !v.bandit && v.state <= 1
                        && v.root_t <= 0.0 {
                        let push = npc_separation(v.pos, vi,
                            &near_pos, vdt);
                        // substep per sumbu: push Far vdt
                        // besar meluncur di dinding, bukan
                        // ditolak utuh / menembus titik akhir
                        if push != Vec2::ZERO {
                            v.pos = npc_move_step(v.pos, push);
                        }
                    }
                }
                self.world.pois = pois;
                // budget AI Fase 2: loop warga/bandit saja
                // (subset update; monster di loop tempur)
                self.settings.perf_sub[1] = perf_ema(
                    self.settings.perf_sub[1],
                    ((get_time() - t_ai) * 1000.0) as f32);
                for (i, vol) in npc_sfx { self.play_sfx(i, vol); }
            }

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
                        + (lt.1 - q.target.1).pow(2) <= 144; // 12 m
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
                    // dikeroyok hanya musuh terlibat+hidup:
                    // Wander damai/mati tidak mengusir escort
                    let health = &self.entities.world.health;
                    let crowded = join2(&self.entities.world.ai,
                            &self.entities.world.pos)
                        .filter(|(ent, a, p)| {
                            companion_engaged(a.state)
                                && health.get_or_default(*ent).hp > 0
                                && (p.0 - e.pos).length() < 95.0
                        }).count();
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
                        let speed: f32 = if crowded >= 2 { ESCORT_CROWDED_SPEED } else { ESCORT_SPEED };
                        let want = e.dir * speed.min(to.length() * 4.5);
                        e.vel += (want - e.vel)
                            * (1.0 - (-fr.dt * 8.0).exp());
                        let old = e.pos;
                        e.pos.x += e.vel.x * fr.dt;
                        if blocked(e.pos) { e.pos.x = old.x; }
                        e.pos.y += e.vel.y * fr.dt;
                        if blocked(e.pos) { e.pos.y = old.y; }
                        e.walk = (e.walk + walk_phase_rate(e.vel.length()) * fr.dt)
                            % std::f32::consts::TAU;
                    } else {
                        e.vel = vec2(0.0, 0.0);
                    }
                    let arrived = self.progress.quest.map_or(false, |q| {
                        q.kind == QUEST_ESCORT && {
                            let et = ((e.pos.x / T).floor() as i32,
                                      (e.pos.y / T).floor() as i32);
                            (et.0 - q.target.0).pow(2)
                                + (et.1 - q.target.1).pow(2) <= 144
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
                        self.show_banner(format!( "{} pulang dulu. Quest tetap aktif; bicara lagi di rumahnya.", RESIDENT_NAMES[e.name]), 3.0, BANNER_NORMAL);
                        self.world.escort = None;
                    } else {
                        self.world.escort = Some(e);
                    }
                }
            }
            self.progress.invuln = (self.progress.invuln - fr.dt).max(0.0);
            banner_tick(&mut self.combat.banner,
                &mut self.combat.banner_timer,
                &mut self.combat.banner_prio,
                &mut self.combat.banner_queue, fr.dt);
            self.companion.callout_t = (self.companion.callout_t - fr.dt).max(0.0);
            self.companion.callout_cd = (self.companion.callout_cd - fr.dt).max(0.0);

            // Tas/equipment: ganti senjata HANYA dari Tas (revisi
            // user, tidak ada siklus senjata bebas). Q/Tab/B juga
            // membuka Tas, bukan mengganti senjata. Tas pause
            // lembut; tidak bisa dibuka di tengah tebasan/dash/
            // block/guard-break, membuka membatalkan tarikan panah.
            // tabel kunci komitmen bersama (combat.rs)
            let locks0 = commit_locks(self.progress.weapon,
                self.combat.slash, self.combat.slash_dur,
                self.guard.parry_t, self.guard.block_stun_t,
                self.guard.guard_break_t, self.guard.twohand_t);
            if fr.pressed[0] || self.act_pressed(ACT_BAG) {
                let blocking = self.guard.block_armed
                    && (fr.held[5] || self.act_down(ACT_PARRY));
                // cast >=82%: slash/skill_t adalah sisa cast,
                // Tas membatalkannya (konsisten guard/roll)
                let cast_cancel = self.guard.mage_cast_kind
                        != MAGE_CAST_NONE
                    && self.mage_action_allowed();
                if can_open_bag(if self.guard.bow_draw_t > 0.0
                                    || cast_cancel { 0.0 }
                                else { self.combat.slash },
                                self.guard.dash_t,
                                blocking, self.guard.guard_break_t,
                                if cast_cancel { 0.0 }
                                else { self.guard.skill_t })
                    && !locks0.bag()
                    && self.mage_action_allowed() {
                    self.cancel_bow_draw();
                    self.clear_mage_cast();
                    self.combat.slash = 0.0;
                    self.guard.skill_t = 0.0;
                    // frame Tas dibuka tempur masih jalan:
                    // Serang/skill frame yang sama tidak bocor
                    self.combat.atk_gate = true;
                    self.combat.atk_buf = 0.0;
                    self.guard.heal_buf = 0.0;
                                reset_skill_buffers(&mut self.guard.skill_buf,
                                        &mut self.guard.skill2_buf);
                    self.settings.bag_open = true;
                    self.settings.menu_sel = self.progress.weapon;
                    self.settings.panel_guard = true;
                    self.settings.bag_msg.clear();
                    self.player.joy_id = None;
                    self.play_sfx(SND_BLIP, 0.6);
                    return true; // aksi frame pembuka tidak bocor
                } else {
                    self.show_banner( "Tidak bisa membuka Tas di tengah aksi!".into(), 1.4, BANNER_NORMAL);
                }
            }
            if self.act_pressed(ACT_OUTFIT) {
                // ganti pakaian pemimpin yang sudah dimiliki
                let hero = self.player.leader;
                let next = outfit_next_owned(
                    self.progress.outfit_sel[hero],
                    self.progress.outfit_owned[hero]);
                self.progress.outfit_sel[hero] = next;
                self.show_banner(format!("{} memakai {}", HEROES[hero], OUTFITS[hero][next].name), 1.8, BANNER_NORMAL);
                self.play_sfx(SND_BLIP, 0.6);
            }
            if (fr.pressed[3] || self.act_pressed(ACT_CHAR))
                && (locks0.char_switch()
                    || self.mage_cast_locked()) {
                // guard-break/block-stun/transisi 2T/komitmen
                // pedang: ganti karakter bukan jalan kabur
                self.show_banner(
                    "Tidak bisa ganti karakter di tengah aksi!".into(),
                    1.4, BANNER_NORMAL);
            } else if fr.pressed[3] || self.act_pressed(ACT_CHAR) {
                self.play_sfx(SND_BLIP, 0.6);
                self.player.leader = 1 - self.player.leader;
                self.player.trail.clear();
                self.companion.volley = 0; // self.companion.volley pendamping lama batal saat peran bertukar
                self.player.vel = vec2(0.0, 0.0);
                self.player.follower_vel = vec2(0.0, 0.0);
                self.guard.parry_t = 0.0;
                self.guard.dash_t = 0.0; self.guard.dash_buf = 0.0;
                self.clear_spear_dash();
                self.companion.dash_t = 0.0; // peran bertukar: dash pendamping lama batal (cd tetap)
                self.guard.dash_ghosts.clear();
                self.cancel_bow_draw();
                self.clear_mage_cast();
                if self.progress.weapon == 2 && fr.held[2] {
                    self.combat.atk_gate = true;
                }
                self.guard.combo_step = 0; self.guard.combo_t = 0.0; self.guard.heal_buf = 0.0;
                                reset_skill_buffers(&mut self.guard.skill_buf,
                    &mut self.guard.skill2_buf); // guard tetap naik bila ditahan
                self.combat.slash = 0.0; self.guard.skill_t = 0.0;
                // counter parry tidak menyeberang karakter
                switch_counter_reset(&mut self.guard.counter_t,
                                     &mut self.guard.counter_swing);
                self.show_banner(format!("Sekarang bermain sebagai {}", HEROES[self.player.leader]), 1.8, BANNER_NORMAL);
            }
        }
        false
    }

    fn update_movement_and_companion(&mut self, fr: &Frame) -> Vec2 {
        let move_input;
        {
            // parry + block: KETUK membuka jendela tangkis singkat (ala
            // Expedition 33); MENAHAN tombol sesudahnya mengangkat guard
            // (block ala Dead Cells) untuk semua karakter/senjata. Tekan
            // saat recovery parry / guard break tidak mengangkat guard:
            // spam dan stagger tetap dihukum.
            // di perahu: tidak ada tempur (serang/skill/parry/
            // dash/Bantu mati, pendamping duduk, slime tidak bisa
            // mencapai air) — hanya berlayar, memancing, turun.
            let aboard = self.world.boat.aboard;
            // lock-on soulslike (TPS saja): toggle Z/tombol
            // Lock sentuh (pad: tidak ada tombol bebas, R3 =
            // ganti karakter), seret/flick ganti target,
            // lepas mati/jauh/LOS lama/perahu/interior/Orbit
            {
                let leader_pos =
                    self.player.hero_pos[self.player.leader];
                let cands_all: Vec<((bool, u64), Vec2, bool)> =
                    join2(&self.entities.world.monster,
                          &self.entities.world.pos)
                    .filter(|(e, _, _)| self.entities.world
                        .health.get_or_default(*e).hp > 0)
                    .map(|(e, m, p)| ((false, e.0), p.0,
                                      mage_is_boss(m.kind)))
                    .chain(self.world.villagers.iter()
                        .enumerate()
                        .filter(|(_, v)| v.state >= 5
                            && v.hp > 0)
                        .map(|(i, v)| ((true, i as u64),
                                       v.pos, false)))
                    .collect();
                // kandidat lock hanya yang terlihat (LOS):
                // dulu musuh di balik dinding bisa ke-lock
                // lalu langsung lepas = terasa bug tidak
                // ngelock; target kini dipertahankan walau
                // LOS sesaat tertutup (grace di bawah)
                let lock_pressed = fr.pressed[11]
                    || self.act_pressed(ACT_LOCK);
                let cands: Vec<((bool, u64), Vec2, bool)> =
                    if lock_pressed
                        || self.combat.lock_monster.is_some()
                        || self.combat.lock_villager.is_some() {
                    cands_all.iter().copied().filter(|(_, pos, _)|
                        (*pos - leader_pos).length()
                            <= LOCK_RELEASE_R
                        && !shot_blocked(leader_pos,
                            *pos - vec2(0.0, 10.0)))
                    .collect()
                    } else { Vec::new() };
                let locked = self.combat.lock_monster.is_some()
                    || self.combat.lock_villager.is_some();
                if lock_pressed {
                    if locked {
                        self.combat.lock_monster = None;
                        self.combat.lock_villager = None;
                        self.combat.lock_pos = None;
                    } else if aboard
                        || self.world.interior.is_some() {
                        self.show_banner(
                            "Lock-on hanya di luar ruangan".into(),
                            1.4, BANNER_NORMAL);
                    } else {
                        if let Some((is_vil, id)) = lock_acquire(
                            cands.iter().copied(), leader_pos,
                            self.player.hero_dir
                                [self.player.leader]) {
                            if is_vil {
                                self.combat.lock_villager =
                                    Some(id as usize);
                            } else {
                                self.combat.lock_monster =
                                    Some(Entity(id));
                            }
                            self.combat.lock_los_t = 0.0;
                            self.play_sfx(SND_BLIP, 0.7);
                            self.show_banner(
                                "Lock-on aktif".into(), 1.0,
                                BANNER_NORMAL);
                        } else {
                            // jangan diam: user tahu kenapa
                            let any_near = cands_all.iter()
                                .any(|(_, pos, _)| (*pos
                                    - leader_pos).length()
                                    <= LOCK_ACQUIRE_R);
                            self.show_banner(if any_near {
                                "Musuh tertutup dinding/pohon"
                            } else {
                                "Tidak ada musuh dalam 25 m"
                            }.into(), 1.4, BANNER_NORMAL);
                            self.play_sfx(SND_BLIP, 0.4);
                        }
                    }
                }
                // validasi + framing target kini
                let cur: Option<((bool, u64), Vec2, bool)> =
                    if let Some(e) = self.combat.lock_monster {
                        cands_all.iter().copied()
                            .find(|(id, _, _)| *id == (false, e.0))
                    } else if let Some(i) =
                            self.combat.lock_villager {
                        cands_all.iter().copied()
                            .find(|(id, _, _)| {
                                *id == (true, i as u64) })
                    } else { None };
                match cur {
                    Some((cur_id, pos, boss))
                        if !aboard
                            && self.world.interior.is_none() => {
                        let dist = (pos - leader_pos).length();
                        if shot_blocked(leader_pos,
                                        pos - vec2(0.0, 10.0)) {
                            self.combat.lock_los_t += fr.dt;
                        } else {
                            self.combat.lock_los_t = 0.0;
                        }
                        if lock_should_release(dist,
                                self.combat.lock_los_t, true) {
                            self.combat.lock_monster = None;
                            self.combat.lock_villager = None;
                            self.combat.lock_pos = None;
                        } else {
                            // flick/seret menyamping: deviasi
                            // yaw dari framing terakumulasi
                            let (fyaw, _, _) =
                                lock_framing(leader_pos, pos,
                                             boss);
                            let dev = cam_wrap_yaw(
                                self.player.cam_yaw - fyaw);
                            self.combat.lock_flick =
                                self.combat.lock_flick
                                * (-fr.dt * 6.0).exp() + dev;
                            if self.combat.lock_flick.abs()
                                    > 0.5 {
                                let side =
                                    self.combat.lock_flick
                                        .signum();
                                if let Some((is_vil, id)) =
                                    lock_switch(
                                        cands.iter().copied(),
                                        leader_pos, cur_id,
                                        pos, side) {
                                    self.combat.lock_monster =
                                        if is_vil { None }
                                        else { Some(Entity(id)) };
                                    self.combat.lock_villager =
                                        if is_vil {
                                            Some(id as usize)
                                        } else { None };
                                    self.combat.lock_los_t = 0.0;
                                    self.play_sfx(SND_BLIP, 0.6);
                                }
                                self.combat.lock_flick = 0.0;
                            }
                            // framing: kamera di belakang
                            // pemain menghadap musuh (orbit
                            // bebas kembali saat unlock)
                            // target switch baru dipakai
                            // framing frame berikut
                            if cam_is_tps(
                                    self.settings.cam_mode) {
                                let (fyaw, fpitch, _) =
                                    lock_framing(leader_pos,
                                                 pos, boss);
                                self.player.cam_yaw = fyaw;
                                self.player.cam_pitch = fpitch;
                            }
                            self.combat.lock_pos = Some(pos);
                            self.combat.lock_boss = boss;
                        }
                    }
                    _ => {
                        self.combat.lock_monster = None;
                        self.combat.lock_villager = None;
                        self.combat.lock_pos = None;
                        self.combat.lock_boss = false;
                    }
                }
            }
            // Space kini LOMPAT (revisi pass gerakan); parry/block
            // keyboard = L saja, sentuh tetap tombol Parry.
            let parry_pressed = !aboard && self.guard.dash_t <= 0.0
                && (fr.pressed[5] || fr.parry_edge
                || self.act_pressed(ACT_PARRY));
            let parry_held = fr.held[5] || self.act_down(ACT_PARRY);
            // tabel kunci komitmen: ancang/aksi melee terkunci,
            // sesudah 62% recovery guard/roll boleh cancel;
            // block-stun mengunci parry baru (guard yang sudah
            // naik tetap bertahan selama stun)
            let locks = commit_locks(self.progress.weapon,
                self.combat.slash, self.combat.slash_dur,
                self.guard.parry_t, self.guard.block_stun_t,
                self.guard.guard_break_t, self.guard.twohand_t);
            let sword_commit = locks.melee;
            // tahan parry di tengah ayunan: antre guard, naik
            // tepat di cancel 62% tanpa parry segar; lepas
            // sebelum itu = antrean batal
            if parry_pressed
                && (locks.melee || self.mage_cast_locked()) {
                self.guard.guard_queue = true;
            }
            if !parry_held { self.guard.guard_queue = false; }
            if self.guard.guard_queue && parry_held && !aboard
                && self.guard.dash_t <= 0.0 && !locks.block()
                && !self.mage_cast_locked() {
                self.guard.guard_queue = false;
                if self.guard.mage_cast_kind != MAGE_CAST_NONE {
                    // cancel recovery cast ke guard (>=82%)
                    self.clear_mage_cast();
                    self.guard.skill_t = 0.0;
                }
                if self.combat.slash > 0.0 {
                    self.combat.slash = 0.0;
                    self.combat.melee_hit_t = 0.0;
                    self.guard.thrust = false;
                }
                self.guard.block_armed = true;
                self.guard.block_held_t = 0.0;
                self.guard.block_hit = false;
                // tanpa parry_t: ini guard, bukan tangkisan segar
            }
            if parry_pressed && self.guard.parry_cd <= 0.0 && self.guard.block_recover <= 0.0
                && !locks.parry() && !self.mage_cast_locked() {
                if self.progress.weapon <= 1
                    && self.combat.slash > 0.0 {
                    self.combat.slash = 0.0;
                    self.combat.melee_hit_t = 0.0;
                    self.guard.thrust = false;
                }
                if self.guard.mage_cast_kind != MAGE_CAST_NONE {
                    self.clear_mage_cast(); // cancel recovery
                    self.combat.slash = 0.0;
                    self.guard.skill_t = 0.0;
                }
                self.guard.parry_t = PARRY_STARTUP + PARRY_WINDOW;
                self.guard.parry_cd = PARRY_RECOVERY;
                self.guard.block_armed = true;
                self.guard.block_held_t = 0.0;
                self.guard.block_hit = false;
                self.play_sfx(SND_SWING, 0.45);
            }
            let blocking_now = !aboard && self.guard.dash_t <= 0.0
                && !self.mage_cast_locked()
                && self.guard.block_armed && parry_held && self.guard.block_recover <= 0.0
                && self.guard.guard_break_t <= 0.0
                && self.guard.twohand_t <= 0.0
                && (!sword_commit || (self.progress.weapon == 1
                    && self.combat.slash > 0.0
                    && self.combat.melee_spear_mode
                        == SPEAR_MODE_POKE))
                && (self.guard.blocking
                    || self.guard.block_stun_t <= 0.0);
            if blocking_now {
                self.guard.block_held_t += fr.dt;
                // shield-poke tombak satu tangan boleh menyerang
                // dari guard; senjata lain tahan Serang != gratis
                if !(self.progress.weapon == 1
                    && !self.guard.twohand) {
                    self.combat.atk_gate = true;
                    self.combat.atk_buf = 0.0;
                }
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
            if is_key_down(KeyCode::Left) || self.act_down(ACT_LEFT) { input.x = -1.0; }
            if is_key_down(KeyCode::Right) || self.act_down(ACT_RIGHT) { input.x = 1.0; }
            if is_key_down(KeyCode::Up) || self.act_down(ACT_UP) { input.y = -1.0; }
            if is_key_down(KeyCode::Down) || self.act_down(ACT_DOWN) { input.y = 1.0; }
            if input.length() > 1.0 { input = input.normalize(); }
            // gerak relatif kamera orbit: atas joystick/W selalu
            // menjauhi kamera, kanan selalu kanan layar. Dash,
            // block-turn, dan kemudi perahu membaca input dunia
            // ini; auto-aim tetap ruang dunia apa adanya.
            let cam_yaw_eff = cam_effective_mode(
                self.player.cam_yaw_s, self.player.cam_pitch_s,
                self.world.interior.is_some(),
                self.settings.cam_mode).0;
            let input = cam_move_input(input, cam_yaw_eff);
            move_input = input;
            self.combat.input_dir = input;
            // dash/dodge: buffer singkat, arah joystick atau hadap;
            // membatalkan recovery serangan/skill, tidak bisa saat block
            // ditahan atau guard break stagger. Stamina 16, boleh saat >0.
            if !aboard && (fr.pressed[7] || self.act_pressed(ACT_DASH)) {
                self.guard.dash_buf = dash_queue(self.guard.dash_cd);
            }
            if self.guard.dash_buf > 0.0 && dash_ready(self.guard.dash_cd,
                self.guard.dash_t, self.guard.blocking, self.guard.guard_break_t)
                && self.guard.stamina > 0.0
                && !locks.any() && self.guard.parry_t <= 0.0
                && !self.mage_cast_locked() {
                self.spend_stamina(DASH_STAMINA);
                self.guard.dash_dir = dash_direction(input,
                    self.player.hero_dir[self.player.leader]);
                self.guard.dash_t = DASH_TIME;
                self.guard.dash_cd = DASH_COOLDOWN;
                self.guard.dash_buf = 0.0;
                self.guard.dash_ghost_t = 0.0;
                self.combat.slash = 0.0;
                self.combat.melee_hit_t = 0.0;
                self.guard.thrust = false;
                self.guard.skill_t = 0.0;
                // dash membatalkan recovery pedang/tombak saja;
                // jeda panah + cooldown orb mage tetap utuh
                self.combat.cooldown = dash_cancel_cooldown(
                    self.progress.weapon, self.combat.cooldown);
                self.combat.atk_buf = 0.0;
                self.guard.heal_buf = 0.0;
                                reset_skill_buffers(&mut self.guard.skill_buf,
                                    &mut self.guard.skill2_buf);
                self.cancel_bow_draw(); // dash membatalkan tarikan panah
                // dash cancel recovery cast mage (>=82%
                // saja; sebelum itu gerbang di atas menolak)
                if self.guard.mage_cast_kind != MAGE_CAST_NONE {
                    self.clear_mage_cast();
                }
                // Rolling Shot: dash panah membuka jendela
                // quick-draw selama roll + 0,45 dtk sesudahnya
                if self.progress.weapon == 2 {
                    self.guard.bow_roll_t =
                        DASH_TIME + ROLLING_SHOT_WINDOW;
                }
                // Rolling Cast: dash mage membuka jendela
                // cast orb cepat yang sama
                if self.progress.weapon == 3 {
                    self.guard.mage_roll_t =
                        DASH_TIME + MAGE_ROLL_WINDOW;
                }
                self.guard.parry_t = 0.0;
                self.progress.fish_state = FishState::Idle;
                self.player.hero_dir[self.player.leader] = self.guard.dash_dir;
                self.player.vel = self.guard.dash_dir * dash_speed(DASH_TIME);
                let hp0 = self.player.hero_pos[self.player.leader];
                self.guard.dash_ghosts.push((hp0, self.player.leader,
                    self.guard.dash_dir, 0.0));
                dash_dust(&mut self.entities.world, hp0, self.guard.dash_dir,
                    Color::new(0.88, 0.84, 0.74, 0.75));
                self.play_sfx(SND_DASH, 0.9);
            }
            // LOMPAT: tombol Lompat / Space, buffer 0,12 dtk.
            // Tidak bisa saat block/guard-break/perahu (dialog
            // tidak sampai sini: was_play). Pendamping ikut
            // melompat mengikuti pemimpin.
            if !aboard && (fr.pressed[8]
                || self.act_pressed(ACT_JUMP)) {
                self.player.jump_buf = 0.12;
            }
            self.player.jump_buf =
                (self.player.jump_buf - fr.dt).max(0.0);
            let ld0 = self.player.leader;
            if self.player.jump_buf > 0.0 && !locks.jump()
                && !self.mage_cast_locked()
                && self.guard.parry_t <= 0.0
                && jump_can(
                self.player.jump_z[ld0] <= 0.0, self.guard.blocking,
                self.guard.guard_break_t > 0.0, aboard, false,
                self.guard.dash_t > 0.0) {
                self.player.jump_buf = 0.0;
                if self.guard.mage_cast_kind != MAGE_CAST_NONE {
                    // cancel recovery cast ke lompat (>=82%)
                    self.clear_mage_cast();
                    self.combat.slash = 0.0;
                    self.guard.skill_t = 0.0;
                    self.guard.heal_buf = 0.0;
                    reset_skill_buffers(&mut self.guard.skill_buf,
                                        &mut self.guard.skill2_buf);
                }
                self.player.jump_v[ld0] = JUMP_V;
                self.player.jump_z[ld0] = 0.01;
                self.play_sfx(SND_DASH, 0.35);
                let f0 = 1 - ld0;
                if self.player.jump_z[f0] <= 0.0 {
                    self.player.jump_v[f0] = JUMP_V * 0.92;
                    self.player.jump_z[f0] = 0.01;
                }
            }
            for f in 0..2 {
                let (z, v, landed) = jump_step(
                    self.player.jump_z[f], self.player.jump_v[f],
                    fr.dt);
                self.player.jump_z[f] = z;
                self.player.jump_v[f] = v;
                if landed { self.player.land_t[f] = 0.28; }
                if landed && f == ld0 {
                    // debu + bunyi mendarat; bila titik darat
                    // terblokir (pagar/air), geser ke titik bebas
                    // terdekat, tidak pernah soft-lock
                    let p = self.player.hero_pos[f];
                    if blocked_leader(p, false) {
                        'find: for r in 1..=4 {
                            for k in 0..8 {
                                let a = k as f32
                                    * std::f32::consts::FRAC_PI_4;
                                let c = p + vec2(a.cos(), a.sin())
                                    * (r as f32 * 18.0);
                                if !blocked_leader(c, false) {
                                    self.player.hero_pos[f] = c;
                                    break 'find;
                                }
                            }
                        }
                    }
                    // bunyi mendarat ikut permukaan titik darat
                    // akhir (sesudah geser bebas), bukan rumput
                    // selalu: batu/sawah/air/jalan/interior kayu
                    let lp = self.player.hero_pos[f];
                    let step = step_sound(
                        tile_at((lp.x / T).floor() as i32,
                                (lp.y / T).floor() as i32),
                        self.world.interior.is_some());
                    self.play_sfx(step, 0.55);
                    dash_dust(&mut self.entities.world,
                        self.player.hero_pos[f],
                        vec2(0.0, 1.0),
                        Color::new(0.88, 0.84, 0.74, 0.7));
                }
            }
            // saat ayunan serangan, gerak melambat sesaat lalu pulih
            // (komitmen serangan) tapi badan tidak membeku kaku
            // tombak menusuk lambat & berkomitmen (gerak jauh lebih
            // lambat selama tusukan), menarik tali panah juga melambat
            let atk_scale = if self.guard.mage_cast_kind
                    != MAGE_CAST_NONE {
                // cast catalyst: kaki strafe pelan (heal
                // berlutut hampir diam), badan atas bidik
                mage_cast_move_scale(self.guard.mage_cast_kind,
                    self.mage_cast_progress(),
                    self.guard.mage_cast_twohand)
            } else if self.guard.bow_draw_t > 0.0 {
                bow_class_data(self.guard.bow_class).move_scale
            } else if self.combat.slash > 0.0 && self.progress.weapon == 1 {
                0.22 + 0.35 * (1.0 - self.combat.slash / self.combat.slash_dur)
            } else if self.combat.slash > 0.0 {
                0.45 + 0.55 * (1.0 - self.combat.slash / self.combat.slash_dur)
            } else { 1.0 };
            // block: gerak melambat, komitmen bertahan; guard break
            // stagger lebih lambat lagi (rentan, tapi tidak terkunci total)
            let guard_dot = if input.length() > 0.01 {
                input.normalize().dot(
                    self.player.hero_dir[self.player.leader])
            } else { 1.0 };
            let block_scale = (if self.guard.guard_break_t > 0.0 { 0.3 }
                else if self.guard.blocking {
                    spear_guard_move_scale(self.progress.weapon,
                        true, self.guard.twohand, guard_dot)
                } else { 1.0 })
                * if self.progress.fear_t > 0.0 { 0.55 } else { 1.0 };
            // sprint: joystick mentok tepi (>0,9) atau Shift ditahan;
            // tidak saat block/tarik panah/guard break, tanpa drain stamina
            let sprint_key = self.act_down(ACT_SPRINT);
            let can_sprint = !self.guard.blocking && self.guard.bow_draw_t <= 0.0
                && self.guard.mage_cast_kind == MAGE_CAST_NONE
                && self.guard.guard_break_t <= 0.0;
            let scaled = scaled_move_input(input, sprint_key, can_sprint)
                * if self.progress.weapon == 1
                    && self.guard.rage_t > 0.0 {
                    RAGE_MOVE_FACTOR // Rage: gerak +12% (tombak saja)
                } else { 1.0 };
            if self.player.jump_z[self.player.leader] > 0.0
                && self.guard.dash_t <= 0.0 {
                // kontrol udara terbatas: momentum dipertahankan,
                // input hanya membelokkan perlahan (rate 2,2)
                let target = scaled * atk_scale * MOVE_SPEED;
                self.player.vel += (target - self.player.vel)
                    * (1.0 - (-fr.dt * 2.2).exp());
            } else {
                self.player.vel = move_velocity(self.player.vel,
                    scaled * atk_scale * block_scale, fr.dt);
            }
            if self.guard.dash_t > 0.0 {
                self.player.vel = self.guard.dash_dir * dash_speed(self.guard.dash_t);
                self.player.hero_dir[self.player.leader] = self.guard.dash_dir;
            } else if !aboard
                && self.combat.lock_pos.is_some() {
                // lock-on: badan ke musuh, gerak strafe/
                // backpedal relatif kamera (dash di atas
                // tetap arah input)
                self.player.hero_dir[self.player.leader] =
                    lock_facing(
                        self.player.hero_pos[self.player.leader],
                        self.combat.lock_pos.unwrap(),
                        self.player.hero_dir[self.player.leader]);
            } else if self.guard.mage_cast_kind != MAGE_CAST_NONE
                    && !aboard {
                // upper/lower: badan atas tetap menghadap
                // lock/bidik cast, kaki strafe di bawahnya
                if let Some(lp) = self.combat.lock_pos {
                    self.guard.mage_cast_dir = lock_facing(
                        self.player.hero_pos[self.player.leader],
                        lp, self.guard.mage_cast_dir);
                }
                self.player.hero_dir[self.player.leader] =
                    self.guard.mage_cast_dir;
            } else if self.guard.blocking && input.length() > 0.15 {
                // block berarah: joystick memutar hadap perlahan menghadapi
                // ancaman (peringatan pendamping "Di belakangmu!" kini
                // penting secara mekanik), bukan snap mengikuti gerak
                self.player.hero_dir[self.player.leader] = turn_capped(self.player.hero_dir[self.player.leader],
                    input.normalize(), 3.0, fr.dt);
            } else if self.player.vel.length() > 12.0 {
                self.player.hero_dir[self.player.leader] = turn_toward(self.player.hero_dir[self.player.leader], self.player.vel.normalize(), fr.dt);
            }
            // state animasi pemimpin: blend amplitudo jalan
            // (lean/sway/squash/face_x lama mati: renderer
            // voxel tidak pernah membacanya, dihapus)
            let ld = self.player.leader;
            self.player.anim_speed[ld] = anim_blend(self.player.anim_speed[ld],
                (self.player.vel.length() / SPRINT_SPEED).clamp(0.0, 1.0).sqrt(), fr.dt);
            // lean belokan: laju putar hadap bertanda terhalus
            for f in 0..2 {
                let (a, b) = (self.player.turn_prev[f],
                              self.player.hero_dir[f]);
                let want = turn_lean_target(a, b, fr.dt);
                self.player.turn_lean[f] += (want
                    - self.player.turn_lean[f])
                    * (1.0 - (-fr.dt * 8.0).exp());
                self.player.turn_prev[f] = b;
            }
            // gerak per sumbu supaya bisa meluncur di dinding; dash memakai
            // substep yang sama (musuh ditembus saat i-frame, dunia tidak)
            if aboard {
                boat_step(&mut self.world.boat, input, fr.dt);
                self.player.vel = self.world.boat.vel;
                self.player.hero_pos[self.player.leader] =
                    self.world.boat.pos;
                self.player.hero_dir[self.player.leader] =
                    self.world.boat.dir;
                self.progress.invuln =
                    self.progress.invuln.max(0.2);
                // bunyi kayu + cipratan buritan berkala saat
                // melaju (rekaman langkah kayu + splash asli,
                // bukan aset baru; volume ikut kecepatan)
                self.world.boat.creak_t -= fr.dt;
                let spd = self.world.boat.vel.length();
                if spd > 55.0 && self.world.boat.creak_t <= 0.0 {
                    self.world.boat.creak_t = 2.3;
                    self.play_sfx(SND_STEP_WOOD, 0.30);
                    self.play_sfx(SND_STEP_WATER, 0.35);
                }
                if spd > 70.0 {
                    let stern = self.world.boat.pos
                        - self.world.boat.dir * 44.0;
                    let side = vec2(-self.world.boat.dir.y,
                                    self.world.boat.dir.x);
                    for sgn in [-1.0f32, 1.0] {
                        self.entities.world.spawn_particle(
                            stern + side * sgn * 20.0,
                            -self.world.boat.vel * 0.35
                                + side * sgn * 26.0
                                - vec2(0.0, 30.0),
                            0.5, Color::new(0.85, 0.95, 1.0, 0.9));
                    }
                }
            } else if self.guard.dash_t > 0.0 {
                let dash_old = self.player.hero_pos[self.player.leader];
                self.player.hero_pos[self.player.leader] = dash_step(
                    dash_old, self.guard.dash_dir,
                    self.guard.dash_t, fr.dt.min(self.guard.dash_t),
                    self.world.door_grace <= 0.0);
                if self.guard.spear_dash {
                    // Terjang: kapsul jalur frame ini (badan +
                    // ujung tombak), tiap target sekali per dash,
                    // dinding tetap menghalangi garis ke target
                    let dash_new =
                        self.player.hero_pos[self.player.leader];
                    let dir = self.guard.dash_dir;
                    let dmg = self.guard.spear_dash_dmg;
                    let mut hit_any = false;
                    let mut first_hit: Option<Vec2> = None;
                    for idx in 0..self.entities.world.ai.len() {
                        let e = self.entities.world.ai.entity_at(idx);
                        if self.guard.spear_dash_hit.contains(&e)
                            || self.entities.world.health.get_or_default(e).hp <= 0 {
                            continue;
                        }
                        let tp = self.entities.world.pos_of(e);
                        if spear_dash_hits(dash_old, dash_new, dir, tp)
                            && !shot_blocked(dash_old,
                                tp - vec2(0.0, 10.0)) {
                            self.guard.spear_dash_hit.push(e);
                            hit_enemy(&mut self.entities.world, e,
                                      dmg, dir, (300.0, 80.0), true);
                            if first_hit.is_none() {
                                first_hit = Some(tp - vec2(0.0, 14.0));
                            }
                            hit_any = true;
                        }
                    }
                    for vi in 0..self.world.villagers.len() {
                        if self.guard.spear_dash_npc.contains(&vi) {
                            continue;
                        }
                        let vp = self.world.villagers[vi].pos;
                        if spear_dash_hits(dash_old, dash_new, dir, vp)
                            && !shot_blocked(dash_old,
                                vp - vec2(0.0, 10.0)) {
                            self.guard.spear_dash_npc.push(vi);
                            if self.hurt_npc(vi, dmg, dir, true) {
                                if first_hit.is_none() {
                                    first_hit = Some(vp - vec2(0.0, 14.0));
                                }
                                hit_any = true;
                            }
                        }
                    }
                    if hit_any {
                        self.play_sfx(SND_HIT, 0.85);
                        self.combat.hit_stop =
                            self.combat.hit_stop.max(0.07);
                        self.combat.trauma =
                            (self.combat.trauma + 0.2).min(1.0);
                        self.combat.fov_kick_t = SWORD_FOV_KICK_T;
                        self.combat.fov_kick_deg =
                            self.combat.fov_kick_deg.max(2.6);
                        if let Some(hp) = first_hit {
                            spawn_sword_fx(&mut self.entities.world,
                                spear_skill_fx_plan(2, hp, dir,
                                    self.settings.quality),
                                self.settings.quality);
                            self.entities.world.spawn_ring(
                                hp, Color::new(1.0, 0.68, 0.25, 1.0));
                        }
                    }
                }
                self.guard.dash_ghost_t -= fr.dt;
                if self.guard.dash_ghost_t <= 0.0 {
                    self.guard.dash_ghost_t = 0.032;
                    self.guard.dash_ghosts.push((
                        self.player.hero_pos[self.player.leader],
                        self.player.leader, self.guard.dash_dir, 0.0));
                    if self.guard.dash_ghosts.len() > 16 { // cukup untuk dash pemain+pendamping bersamaan
                        self.guard.dash_ghosts.remove(0);
                    }
                }
                self.guard.dash_t = (self.guard.dash_t - fr.dt).max(0.0);
                if self.guard.dash_t <= 0.0 {
                    self.clear_spear_dash();
                    self.player.vel = self.guard.dash_dir * SPRINT_SPEED * 0.82;
                }
            } else {
                let old = self.player.hero_pos[self.player.leader];
                // pintu bebas hanya bila masuk diizinkan (tidak guard
                // break, tidak jeda sesudah keluar): selain itu
                // pemimpin pun tidak menembus rumah 1x1
                let allow_door = self.guard.guard_break_t <= 0.0
                    && self.world.door_grace <= 0.0
                    && self.world.interior.is_none();
                let high = self.player.jump_z[self.player.leader] > 0.4;
                let was_blocked = blocked_jump(old, allow_door, high);
                self.player.hero_pos[self.player.leader].x += self.player.vel.x * fr.dt;
                if !was_blocked && blocked_jump(self.player.hero_pos[self.player.leader], allow_door, high) { self.player.hero_pos[self.player.leader].x = old.x; }
                self.player.hero_pos[self.player.leader].y += self.player.vel.y * fr.dt;
                if !was_blocked && blocked_jump(self.player.hero_pos[self.player.leader], allow_door, high) { self.player.hero_pos[self.player.leader].y = old.y; }
            }
            // fase jalan maju sebanding kecepatan; debu kaki tepat saat
            // fase melewati kelipatan PI (footfall kaki bergantian)
            let walk_old = self.player.hero_walk[self.player.leader];
            let walk_new = walk_old
                + walk_phase_rate(self.player.vel.length()) * fr.dt;
            if !aboard && self.guard.dash_t <= 0.0 && self.player.vel.length() >= 32.0
                && (walk_new / std::f32::consts::PI).floor()
                    > (walk_old / std::f32::consts::PI).floor() {
                // langkah kaki per permukaan (audio-design: variasi
                // volume kecil di play_sfx, tier kecil game-feel)
                {
                    let lp = self.player.hero_pos[self.player.leader];
                    let (tx, ty) = ((lp.x / T).floor() as i32,
                                    (lp.y / T).floor() as i32);
                    // permukaan persis: batu kerikil, sawah
                    // lumpur (dulu batu=rumput, sawah=air)
                    let step = step_sound(tile_at(tx, ty),
                        self.world.interior.is_some());
                    let vol = (self.player.vel.length() / SPRINT_SPEED)
                        .clamp(0.25, 1.0) * 0.5;
                    self.play_sfx(step, vol);
                }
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
            if aboard {
                // pendamping duduk di bangku haluan, hadap sama
                self.player.hero_pos[follower] = self.world.boat.pos
                    + self.world.boat.dir * 38.0;
                self.player.hero_dir[follower] = self.world.boat.dir;
                self.player.follower_vel = self.world.boat.vel;
                self.player.follower_speed = 0.0;
                self.player.anim_speed[follower] = 0.0;
                self.companion.volley = 0;
                self.companion.dash_t = 0.0;
            } else {
            // target utility: dekat + ancang + HP rendah,
            // inertia target kini anti-thrash; hanya musuh
            // terlibat untuk stance (Wander santai diabaikan)
            let comp_candidates: Vec<(u64, Vec2, SlimeState,
                i32, i32)> = if self.world.interior.is_some() {
                Vec::new()
            } else {
                join2(&self.entities.world.ai,
                      &self.entities.world.pos)
                    .map(|(e, a, p)| {
                        let h = self.entities.world.health
                            .get_or_default(e);
                        (e.0, p.0, a.state, h.hp, h.max_hp)
                    }).collect()
            };
            // stance dari posisi+garis pandang pendamping
            // sendiri (bukan pemimpin): target yang tertutup
            // dari pendamping tidak dipilih untuk stance
            let enemy_e = companion_pick(&comp_candidates,
                    self.player.hero_pos[follower],
                    420.0, true, self.companion.target_id, true)
                .map(|i| self.entities.world.ai.entity_at(i));
            if let Some(e) = enemy_e {
                self.companion.target_id = e.0;
            }
            // TPS: pendamping digeser ke sisi berlawanan bahu
            // kamera (38 unit, pilihan agent) supaya tidak
            // berdiri di antara kamera dan pemimpin/crosshair
            let behind_target =
                if cam_is_tps(self.settings.cam_mode) {
                    cam_right2(self.player.cam_yaw_s)
                        * (-cam_shoulder_sign(
                            self.settings.cam_mode) * 38.0)
                } else { vec2(0.0, 0.0) };
            // hysteresis: offset menyusul halus, ganti
            // bahu/yaw cepat tidak melompatkan target
            self.companion.behind_off = companion_behind_step(
                self.companion.behind_off, behind_target,
                fr.dt);
            let behind_off = self.companion.behind_off;
            let mut target_f = self.player.hero_pos[self.player.leader] - self.player.hero_dir[self.player.leader] * 42.0 + behind_off;
            let side = if follower == 0 { 1.0 } else { -1.0 };
            let mut crowded = 0usize; // musuh dekat pendamping (mundur + dash menghindar)
            if let Some(e) = enemy_e {
                let epos = self.entities.world.pos_of(e);
                let leader_pos =
                    self.player.hero_pos[self.player.leader];
                let comp_pos = self.player.hero_pos[follower];
                // pita jarak + garis pandang: sudah di pita
                // dan terlihat = tahan posisi; selain itu
                // titik dukung sisi ini, cermin bila tertutup
                // rumah/pohon, belakang pemimpin bila dua-
                // duanya tertutup
                target_f = if companion_in_band(comp_pos, epos,
                        leader_pos)
                    && !shot_blocked(comp_pos,
                        epos - vec2(0.0, 10.0))
                    && !blocked(comp_pos) {
                    comp_pos
                } else {
                    // stance + offset bahu berlawanan,
                    // fallback polos/cermin bila terhalang,
                    // terakhir belakang pemimpin (+offset,
                    // lalu polos, lalu pemimpin sendiri)
                    let mut chosen = None;
                    for cand in companion_stance_candidates(
                            leader_pos, epos, side,
                            behind_off) {
                        if !blocked(cand)
                            && !shot_blocked(cand,
                                epos - vec2(0.0, 10.0)) {
                            chosen = Some(cand);
                            break;
                        }
                    }
                    chosen.unwrap_or_else(|| {
                        let back = leader_pos
                            - self.player.hero_dir[
                                self.player.leader] * 75.0;
                        if !blocked(back + behind_off) {
                            back + behind_off
                        } else if !blocked(back) {
                            back
                        } else { leader_pos }
                    })
                };
                let health = &self.entities.world.health;
                crowded = join2(&self.entities.world.ai,
                        &self.entities.world.pos)
                    .filter(|(ent, a, p)| {
                        companion_engaged(a.state)
                            && health.get_or_default(*ent).hp > 0
                            && (p.0 - self.player.hero_pos[follower])
                                .length() < 95.0
                    }).count();
                if crowded >= 2 {
                    let back = self.player.hero_pos[self.player.leader]
                        - self.player.hero_dir[self.player.leader] * 75.0;
                    target_f = if !blocked(back + behind_off) {
                        back + behind_off
                    } else if !blocked(back) { back }
                    else { self.player.hero_pos[self.player.leader] };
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
                    if acc >= 42.0 {
                        target_f = p + behind_off;
                        if blocked(target_f) { target_f = p; }
                        if blocked(target_f) {
                            target_f = self.player.hero_pos[
                                self.player.leader];
                        }
                        break;
                    }
                }
            }
            // jangan berdiri di garis ancang/terjangan
            // musuh MANA PUN, bukan hanya target terpilih
            {
                // garis bahaya hanya musuh terlibat+hidup
                let health = &self.entities.world.health;
                let lines: Vec<(Vec2, Vec2)> = join2(
                        &self.entities.world.ai,
                        &self.entities.world.pos)
                    .filter(|(ent, a, _)| {
                        companion_engaged(a.state)
                            && health.get_or_default(*ent).hp > 0
                            && matches!(a.state,
                                SlimeState::Windup
                                | SlimeState::Lunge)
                    }).map(|(_, a, p)| (p.0, a.lunge_target))
                    .collect();
                let dodged = companion_avoid_lunges(
                    target_f, &lines, side);
                if !blocked(dodged) { target_f = dodged; }
            }
            let to_f = target_f - self.player.hero_pos[follower];
            self.player.follower_speed = 0.0;
            if (self.player.hero_pos[follower] - self.player.hero_pos[self.player.leader]).length() > 340.0 {
                // ketinggalan jauh: muncul lagi di belakang pemain
                let back = self.player.hero_pos[self.player.leader]
                    - self.player.hero_dir[self.player.leader] * 42.0;
                let catch = back + behind_off;
                // jangan mendarat di dalam partisi lantai dua:
                // offset terhalang -> polos -> pemimpin
                self.player.hero_pos[follower] =
                    if !blocked(catch) { catch }
                    else if !blocked(back) { back }
                    else { self.player.hero_pos[self.player.leader] };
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
                    self.guard.dash_ghosts.push((
                        self.player.hero_pos[follower], follower,
                        dir, 0.0));
                    // debu dash pendamping: bahasa sama dengan pemain,
                    // ditint halus biru Muse / merah muda Hana
                    dash_dust(&mut self.entities.world,
                        self.player.hero_pos[follower], dir,
                        if follower == 0 { Color::new(0.72, 0.80, 0.92, 0.75) }
                        else { Color::new(0.94, 0.78, 0.84, 0.75) });
                    // whoosh lebih pelan dari pemain; saat pemain sedang
                    // dash, bunyi dash pemain sudah menutupinya
                    if self.guard.dash_t <= 0.0 {
                        self.play_sfx(SND_DASH, 0.45);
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
                        self.companion.dash_dir, self.companion.dash_t,
                        fr.dt.min(self.companion.dash_t),
                        false);
                    self.companion.dash_ghost_t -= fr.dt;
                    if self.companion.dash_ghost_t <= 0.0 {
                        self.companion.dash_ghost_t = 0.032;
                        self.guard.dash_ghosts.push((
                            self.player.hero_pos[follower], follower,
                            self.companion.dash_dir, 0.0));
                        if self.guard.dash_ghosts.len() > 16 {
                            self.guard.dash_ghosts.remove(0);
                        }
                    }
                    self.companion.dash_t = (self.companion.dash_t - fr.dt).max(0.0);
                    if self.companion.dash_t <= 0.0 {
                        self.player.follower_vel = self.companion.dash_dir
                            * SPRINT_SPEED * 0.82;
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
                    let max_speed: f32 = if to_f.length() > 150.0 { COMP_CATCHUP_SPEED } else { COMP_FOLLOW_SPEED };
                    let want = if to_f.length() > 4.0 {
                        to_f.normalize() * max_speed.min(to_f.length() * 4.5)
                    } else { vec2(0.0, 0.0) };
                    self.player.follower_vel += (want - self.player.follower_vel) * (1.0 - (-fr.dt * 8.0).exp());
                    if want == vec2(0.0, 0.0) && self.player.follower_vel.length() < 6.0 {
                        self.player.follower_vel = vec2(0.0, 0.0);
                    }
                    let mv = self.player.follower_vel * fr.dt;
                    let high_f = self.player.jump_z[follower] > 0.4;
                    let was_blocked_f = blocked_jump(old_f, false, high_f);
                    self.player.hero_pos[follower].x += mv.x;
                    if !was_blocked_f && blocked_jump(self.player.hero_pos[follower], false, high_f) { self.player.hero_pos[follower].x = old_f.x; }
                    self.player.hero_pos[follower].y += mv.y;
                    if !was_blocked_f && blocked_jump(self.player.hero_pos[follower], false, high_f) { self.player.hero_pos[follower].y = old_f.y; }
                }
                let moved = (self.player.hero_pos[follower] - old_f).length();
                self.player.follower_speed = (moved / fr.dt.max(0.001) / SPRINT_SPEED).clamp(0.0, 1.0);
                self.player.anim_speed[follower] = anim_blend(
                    self.player.anim_speed[follower], self.player.follower_speed.sqrt(), fr.dt);
                // fase jalan hanya maju kalau benar-benar bergerak
                // (tidak jalan di tempat saat terhalang); wrap TAU supaya
                // presisi sin f32 awet di sesi sangat panjang
                let walk_old_f = self.player.hero_walk[follower];
                let walk_new_f = walk_old_f + walk_phase_rate(moved / fr.dt.max(0.001)) * fr.dt;
                if !comp_dashing && self.player.follower_speed > 0.8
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
            let comp_interior = self.world.interior.is_some();
            let comp_fire = |world: &mut World, from: Vec2, range: f32,
                                 engaged_only: bool,
                                 current_id: u64| -> Option<u64> {
                // target utility yang TERLIHAT (dekat + ancang
                // + HP rendah, inertia anti-thrash): tanpa cek
                // garis tembak pendamping menembak dinding.
                // Tembakan otomatis engaged_only: tidak memulai
                // pertarungan dengan slime Wander; volley
                // perintah pemain tidak dibatasi itu.
                let candidates: Vec<(u64, Vec2, SlimeState,
                    i32, i32)> = if comp_interior {
                    Vec::new()
                } else {
                    join2(&world.ai, &world.pos)
                        .map(|(e, a, p)| {
                            let h = world.health
                                .get_or_default(e);
                            (e.0, p.0, a.state, h.hp, h.max_hp)
                        }).collect()
                };
                let visible = companion_pick(&candidates,
                    from, range, engaged_only, current_id, true);
                match visible {
                    Some(i) => {
                        let e = world.ai.entity_at(i);
                        let speed = if comp_magic { 380.0 } else { 540.0 };
                        let dist = (world.pos_of(e) - from).length();
                        let aim = world.pos_of(e) - vec2(0.0, 10.0)
                            + world.vel.get_or_default(e).0
                            * { let fb = world.feedback
                                    .get_or_default(e);
                                aim_speed_factor(fb.slow, fb.root_t) }
                            * (dist / speed) * 0.7; // lead target (kecepatan efektif ter-slow)
                        let dir = (aim - from).normalize_or_zero();
                        // life cukup untuk mencapai target terjauh dalam
                        // jangkauan (orb Hana 380*1.8=684 < self.companion.volley 700: dulu
                        // tembakan terjauh mati sebelum sampai)
                        world.spawn_proj(from, dir * speed, 1,
                            comp_magic, range / speed + 0.25, true, 0);
                        Some(e.0)
                    }
                    None => None,
                }
            };
            let comp_from = proj_origin(self.player.hero_pos[follower]);
            let comp_shot = if self.companion.comp_cd <= 0.0 {
                comp_fire(&mut self.entities.world, comp_from,
                    350.0, true, self.companion.target_id)
            } else { None };
            if let Some(tid) = comp_shot {
                self.companion.target_id = tid;
                self.companion.comp_cd = 1.7;
                self.companion.comp_atk = 0.16;
                self.play_sfx(if comp_magic { SND_ORB } else { SND_VOLLEY }, 0.30);
            } else if self.companion.comp_cd <= 0.0 {
                // pendamping membantu melawan NPC yang menyerang
                let target = outdoor_candidates(
                        self.world.interior.is_some(),
                        self.world.villagers.iter())
                    .filter(|v| v.state >= 5
                        && (v.pos - comp_from).length() < 350.0
                        && !shot_blocked(comp_from,
                            v.pos - vec2(0.0, 10.0)))
                    .max_by(|a, b| {
                        let score = |v: &Villager| {
                            companion_utility(
                                (v.pos - comp_from).length(),
                                350.0,
                                if v.state == 6 {
                                    SlimeState::Windup
                                } else if v.state == 5 {
                                    SlimeState::Chase
                                } else { SlimeState::Recover },
                                v.hp, v.max_hp, false)
                        };
                        score(a).partial_cmp(&score(b))
                            .unwrap_or(
                                std::cmp::Ordering::Equal)
                    })
                    .map(|v| v.pos);
                if let Some(tp) = target {
                    let speed = if comp_magic { 380.0 } else { 540.0 };
                    let dir = (tp - vec2(0.0, 10.0) - comp_from)
                        .normalize_or_zero();
                    self.entities.world.spawn_proj(comp_from,
                        dir * speed, 1, comp_magic, 1.2, true, 0);
                    self.companion.comp_cd = 1.7;
                    self.companion.comp_atk = 0.16;
                    self.play_sfx(if comp_magic { SND_ORB } else { SND_VOLLEY }, 0.30);
                }
            }
            if fr.pressed[4] || self.act_pressed(ACT_HELP) {
                if self.companion.cmd_cd <= 0.0 {
                    // gerbang perintah juga harus terlihat dari pendamping,
                    // kalau tidak self.combat.cooldown 7 dtk terbakar untuk tembok
                    let comp_from_cmd = proj_origin(self.player.hero_pos[follower]);
                    let any_visible = outdoor_candidates(
                            self.world.interior.is_some(),
                            join2(&self.entities.world.ai, &self.entities.world.pos))
                        .any(|(e, _, p)|
                        self.entities.world.health
                            .get_or_default(e).hp > 0 &&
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
                    if let Some(tid) = comp_fire(
                            &mut self.entities.world, comp_from,
                            820.0, false,
                            self.companion.target_id) {
                        self.companion.target_id = tid;
                        self.companion.comp_atk = 0.16;
                        self.play_sfx(if comp_magic { SND_ORB } else { SND_VOLLEY }, 0.55);
                    }
                    self.companion.volley -= 1;
                    self.companion.volley_t = 0.14;
                }
            }
            } // akhir pendamping darat (di perahu: duduk, tidak menembak)
            // seruan peringatan HP rendah (sekali sampai pulih lagi)
            if self.progress.hp <= 3 && !self.companion.low_hp_warned && self.companion.callout_cd <= 0.0 {
                self.companion.low_hp_warned = true;
                self.companion.callout = "Hati-hati, tenagamu menipis!".into();
                self.companion.callout_t = 1.8;
                self.companion.callout_cd = 4.5;
            }
            if self.progress.hp > 5 { self.companion.low_hp_warned = false; }
        }
        move_input
    }

    fn update_combat_and_skills(&mut self, fr: &Frame, input: Vec2) {
        let aboard = self.world.boat.aboard;
        {
            // (trigger parry/block ada sebelum gerak: block memperlambat
            // gerak, jadi statusnya harus tahu sebelum velocity dihitung)
            // dua skill pedang (spek user): Tameng (tombol 6/R/U)
            // + Anti-Sihir (tombol 9/T), buff 10 dtk cooldown
            // 25 dtk. Cast instan, tidak memutus combo; gerbang
            // sama dengan skill lain (bukan saat block/dash/
            // guard break/perahu). Senjata lain: skill lama.
            // cast mage (skill/elemen/heal) digerbang seperti
            // serangan khusus: tidak saat mancing/udara, buffer
            // pun tidak disimpan supaya tidak menyala belakangan
            let mage_cast_blocked = self.progress.weapon == 3
                && (self.progress.fish_state != FishState::Idle
                    || self.player.jump_z[self.player.leader] > 0.0);
            if !aboard && !mage_cast_blocked && (fr.pressed[6] || self.act_pressed(ACT_SKILL)) {
                self.guard.skill_buf = skill_buffer_step(self.guard.skill_buf, 0.0, true);
            }
            if !aboard && !mage_cast_blocked
                && (fr.pressed[9] || self.act_pressed(ACT_SKILL2)) {
                self.guard.skill2_buf = skill_buffer_step(self.guard.skill2_buf, 0.0, true);
            }
            // mage Heal sentuh/Dpad = tombol Heal/2T: ketuk
            // sekali Heal ditunda 0,40 dtk, dua kali = dua
            // tangan catalyst (pola Anti/2T pedang di bawah);
            // keyboard H langsung seperti Anti pedang
            // pedang: Anti-Sihir tombol Heal/H keyboard langsung;
            // sentuh Anti/2T + gamepad Dpad Atas: ketuk sekali
            // = Anti DITUNDA sampai jendela 0,40 dtk lewat,
            // ketuk dua kali = dua tangan TANPA Anti ikut cast.
            // Ketuk kedua saat terkunci di-buffer 0,45 dtk.
            let locks2 = commit_locks(self.progress.weapon,
                self.combat.slash, self.combat.slash_dur,
                self.guard.parry_t, self.guard.block_stun_t,
                self.guard.guard_break_t, self.guard.twohand_t);
            if self.guard.anti_pending
                && fr.time - self.guard.anti_tap_t >= 0.40 {
                self.guard.anti_pending = false;
                if !aboard && (self.progress.weapon == 0
                        || self.progress.weapon == 3) {
                    self.guard.heal_buf = skill_buffer_step(
                        self.guard.heal_buf, 0.0, true);
                }
            }
            if !aboard && (self.progress.weapon == 0
                    || self.progress.weapon == 3)
                && !mage_cast_blocked
                && (is_key_pressed(
                        self.settings.bindings.0[ACT_HEAL])
                    || self.settings.bindings.alt_active(ACT_HEAL)
                        .map_or(false, is_key_pressed)) {
                self.guard.heal_buf = skill_buffer_step(self.guard.heal_buf, 0.0, true);
            }
            if !aboard && (self.progress.weapon <= 1
                    || self.progress.weapon == 3)
                && self.act_pressed(ACT_TWOHAND) {
                self.guard.twohand_buf = 0.45f32.max(self.combat.slash + 0.10);
            }
            // panah: Y / ketuk dua kali Anti = siklus kelas
            // busur Short->Long->Great, tidak saat menarik
            let anti_tap0 = fr.pressed[10]
                || self.settings.pad_edge & (1u32 << 11) != 0;
            // tombak: ketuk tombol 2T sekali = ganti pegangan
            if !aboard && self.progress.weapon == 1 && anti_tap0 {
                self.guard.twohand_buf = 0.45f32.max(self.combat.slash + 0.10);
            }
            let mut bow_cycle = !aboard
                && self.progress.weapon == 2
                && self.guard.bow_draw_t <= 0.0
                && self.guard.dash_t <= 0.0
                && !self.guard.blocking
                && self.act_pressed(ACT_TWOHAND);
            if !aboard && self.progress.weapon == 2 && anti_tap0
                && self.guard.bow_draw_t <= 0.0
                && self.guard.dash_t <= 0.0
                && !self.guard.blocking
                && self.guard.guard_break_t <= 0.0 {
                if self.guard.anti_pending
                    && fr.time - self.guard.anti_tap_t < 0.40 {
                    self.guard.anti_pending = false;
                    bow_cycle = true;
                } else {
                    self.guard.anti_pending = true;
                    self.guard.anti_tap_t = fr.time;
                }
            }
            if bow_cycle {
                self.guard.bow_class =
                    (self.guard.bow_class + 1) % 3;
                self.cancel_bow_draw();
                // jeda tidak bisa dipotong ganti kelas
                let ng = bow_gap_c(self.guard.rage_t,
                                   self.guard.bow_class);
                if self.guard.bow_gap_t > 0.0 {
                    self.guard.bow_gap_t =
                        self.guard.bow_gap_t.max(ng);
                    self.guard.bow_gap_max =
                        self.guard.bow_gap_max.max(ng);
                }
                let bc = bow_class_data(self.guard.bow_class);
                self.popup(format!(
                    "{}: tarik {:.2} jeda {:.2} dmg +{}",
                    bc.name, bc.draw_full, bc.gap,
                    bc.dmg_bonus));
                self.play_sfx(SND_SWING, 0.5);
            }
            let anti_tap = fr.pressed[10]
                || self.settings.pad_edge & (1u32 << 11) != 0;
            if !aboard && (self.progress.weapon == 0
                    || self.progress.weapon == 3) && anti_tap {
                if self.guard.anti_pending
                    && fr.time - self.guard.anti_tap_t < 0.40 {
                    self.guard.anti_pending = false;
                    self.guard.twohand_buf = 0.45f32.max(self.combat.slash + 0.10);
                } else {
                    self.guard.anti_pending = true;
                    self.guard.anti_tap_t = fr.time;
                }
            }
            // ganti pegangan: transisi 0,28 dtk kunci aksi,
            // tidak di tengah ayun/block/dash/guard-break/stun/
            // parry whiff; buffer menunggu kunci lepas
            if self.guard.twohand_buf > 0.0 && !aboard
                && (self.progress.weapon <= 1
                    || self.progress.weapon == 3)
                && self.guard.mage_cast_kind == MAGE_CAST_NONE
                && self.guard.twohand_t <= 0.0
                && self.combat.slash <= 0.0 && !self.guard.blocking
                && self.guard.dash_t <= 0.0
                && self.guard.guard_break_t <= 0.0
                && self.guard.block_stun_t <= 0.0
                && self.guard.parry_t <= 0.0 {
                self.guard.twohand_buf = 0.0;
                self.guard.twohand = !self.guard.twohand;
                self.guard.twohand_t = TWOHAND_TRANSITION;
                self.guard.skill_t = TWOHAND_TRANSITION;
                self.combat.atk_buf = 0.0;
                reset_skill_buffers(&mut self.guard.skill_buf,
                                    &mut self.guard.skill2_buf);
                self.play_sfx(SND_SWING, 0.55);
                self.popup(if self.progress.weapon == 3 {
                    if self.guard.twohand {
                        "Catalyst dua tangan: skill +1, efek x1,25, cast+cd lambat, block rapuh".into()
                    } else {
                        "Catalyst satu tangan: cast cepat, gestur bebas".into()
                    }
                } else if self.progress.weapon == 1 {
                    if self.guard.twohand {
                        "Tombak dua tangan: dmg +1, cepat, Partizan sweep, block rapuh".into()
                    } else {
                        "Tombak satu tangan: tameng + shield-poke dari guard".into()
                    }
                } else if self.guard.twohand {
                    "Dua tangan: dmg +25%, sweep lebar, block rapuh"
                        .into()
                } else {
                    "Satu tangan: tameng siap, block stabil".into()
                });
            }
            // tusuk pedang (Skill2/T): koridor sempit panjang,
            // stamina 18, tidak memajukan langkah combo
            if self.progress.weapon == 0
                && self.guard.skill2_buf > 0.0
                && self.combat.cooldown <= 0.0
                && self.guard.stamina > 0.0
                && !self.guard.blocking
                && self.guard.block_recover <= 0.0
                && self.guard.dash_t <= 0.0
                && self.guard.guard_break_t <= 0.0
                && self.guard.block_stun_t <= 0.0
                && self.guard.twohand_t <= 0.0 && !aboard
                && self.guard.parry_t <= 0.0
                && self.player.jump_z[self.player.leader] <= 0.0 {
                self.guard.skill2_buf = 0.0;
                let two = self.guard.twohand;
                let variant = self.current_variant(false);
                self.combat.melee_variant = variant;
                let exhausted = self.spend_stamina(
                    THRUST_STAMINA * if two { 1.35 } else { 1.0 }
                    + variant_mods(variant).stamina);
                if exhausted {
                    // tahan Serang tidak mengalir: lepas dulu
                    self.combat.atk_gate = true;
                    self.combat.atk_buf = 0.0;
                }
                self.combat.cooldown = THRUST_CD
                    * variant_mods(variant).cd
                    * if exhausted {
                        EXHAUSTED_RECOVERY_MULT } else { 1.0 };
                self.combat.slash_dur = THRUST_DUR;
                self.combat.slash = THRUST_DUR;
                self.guard.thrust = true;
                self.guard.counter_swing =
                    self.guard.counter_t > 0.0;
                if self.guard.counter_swing {
                    self.guard.counter_t = 0.0;
                }
                let bonus = self.dmg_bonus()
                    + if self.guard.counter_swing {
                        counter_damage(0) } else { 0 };
                let dir = attack_dir(
                    self.player.hero_dir[self.player.leader],
                    self.player.hero_pos[self.player.leader]
                        - vec2(0.0, 14.0),
                    self.combat.lock_pos);
                self.player.hero_dir[self.player.leader] = dir;
                self.combat.melee_hit_t = THRUST_DUR * THRUST_HIT_FRAC;
                self.combat.melee_dir = dir;
                self.combat.melee_bonus = bonus;
                self.combat.melee_weapon = 0;
                self.combat.melee_step = self.guard.swing_step;
                self.combat.melee_thrust = true;
                self.combat.melee_twohand = two;
                self.play_sfx(combo_sound(0, 6), 0.85);
                // anticipation tusuk: gather menyempit ke bilah
                // (action garis koridor menyusul di melee_hit_t)
                let c = self.player.hero_pos[self.player.leader]
                    - vec2(0.0, 14.0);
                self.spawn_variant_fx(0, variant, dir);
                spawn_sword_fx(&mut self.entities.world,
                    sword_fx_plan(SWORD_FX_ANTICIPATION, c, dir,
                        self.guard.swing_step, false, two, true,
                        self.settings.quality, THRUST_DUR * THRUST_HIT_FRAC),
                    self.settings.quality);
            }
            // TPS: cast skill/buff/elemen/heal menghadap
            // crosshair sejak buffer ditekan (arah cast =
            // cam forward, bukan arah jalan terakhir)
            // skill/buff menghadap hadap karakter/lock,
            // bukan kamera (revisi user)
            // mage TANPA Rage: tombol Elemen/T siklus Api->Air->
            // Petir->Tanah->Cahaya, cooldown 10 dtk; ganti elemen
            // memutus combo (orb berikutnya elemen baru). Heal/H:
            // 30% HP maks min 4, cooldown 45 dtk, HP penuh ditolak
            // tanpa membakar cooldown, fear bersih. Elemen +
            // cooldown tetap jalan saat ganti senjata/karakter.
            // cast Souls: buffer switch/heal memulai channel
            // dulu (FP dibayar di muka), efek keluar di
            // release lewat buffer yang sama; FP 0 = ditolak
            if !locks2.buff()
                && self.guard.mage_cast_kind == MAGE_CAST_NONE
                && self.guard.stamina > 0.0
                && mage_switch_ready(self.progress.weapon,
                    self.guard.skill2_buf, self.guard.mage_switch_cd,
                    self.guard.blocking, self.guard.block_recover,
                    self.guard.dash_t, self.guard.guard_break_t,
                    aboard,
                    self.progress.fish_state != FishState::Idle,
                    self.player.jump_z[self.player.leader] > 0.0) {
                self.guard.skill2_buf = 0.0;
                self.guard.combo_step = 0; self.guard.combo_t = 0.0;
                self.start_mage_cast(MAGE_CAST_SWITCH, 0, 0,
                                     false, false);
            }
            if !locks2.buff()
                && self.guard.mage_cast_kind == MAGE_CAST_NONE
                && self.guard.stamina > 0.0
                && mage_heal_ready(self.progress.weapon,
                    self.guard.heal_buf, self.guard.mage_heal_cd,
                    self.progress.hp, max_hp(self.progress.level),
                    self.guard.blocking, self.guard.block_recover,
                    self.guard.dash_t, self.guard.guard_break_t,
                    aboard,
                    self.progress.fish_state != FishState::Idle,
                    self.player.jump_z[self.player.leader] > 0.0) {
                self.guard.heal_buf = 0.0;
                self.guard.combo_step = 0; self.guard.combo_t = 0.0;
                self.start_mage_cast(MAGE_CAST_HEAL, 0, 0,
                                     false, false);
            }
            if self.mage_release_ready(MAGE_CAST_SWITCH)
                && mage_release_execute_ready(
                    self.progress.weapon, self.guard.skill2_buf,
                    self.guard.mage_switch_cd) {
                // buffer Skill lama tidak boleh menyalakan skill
                // elemen baru frame yang sama sesudah ganti elemen
                (self.guard.skill_buf, self.guard.skill2_buf,
                 self.guard.mage_element) =
                    mage_element_switch(self.guard.mage_element);
                self.guard.mage_switch_cd = ELEMENT_SWITCH_CD;
                self.guard.combo_step = 0; self.guard.combo_t = 0.0;
                self.guard.skill_t = 0.20;
                // komitmen cast: orb ditahan 0,20 dtk eksplisit
                self.combat.cooldown = self.combat.cooldown
                    .max(MAGE_CAST_ATTACK_CD);
                // suara elemen baru (pitch orb elemen), bukan
                // denting generik yang sama untuk semua elemen
                let (snd, svol) = element_orb_sound(
                    self.guard.mage_element);
                self.play_sfx(snd, 0.8 * svol);
                let e = self.guard.mage_element;
                let c = element_col(e);
                let col = Color::new(c.0, c.1, c.2, 1.0);
                let pc = self.player.hero_pos[self.player.leader]
                    - vec2(0.0, 14.0);
                self.entities.world.spawn_ring(pc, col);
                for k in 0..16 {
                    let a = k as f32 * std::f32::consts::TAU / 16.0;
                    self.entities.world.spawn_particle(pc,
                        vec2(a.cos(), a.sin()) * 120.0
                            + vec2(0.0, -70.0), 0.45, col);
                }
                self.show_banner(format!("Elemen {} - {}", element_name(e), ELEMENTS[e as usize].1), 1.8, BANNER_NORMAL);
            }
            if self.progress.weapon == 3 && self.guard.heal_buf > 0.0
                && !self.mage_release_ready(MAGE_CAST_HEAL)
                && self.guard.mage_heal_cd <= 0.0
                && self.progress.hp >= max_hp(self.progress.level)
                && !self.guard.blocking
                && self.guard.block_recover <= 0.0
                && self.guard.dash_t <= 0.0
                && self.guard.guard_break_t <= 0.0 && !aboard
                && self.progress.fish_state == FishState::Idle
                && self.player.jump_z[self.player.leader] <= 0.0 {
                self.guard.heal_buf = 0.0;
                self.popup("HP penuh - Heal disimpan".into());
                self.play_sfx(SND_BLIP, 0.6);
            }
            if self.mage_release_ready(MAGE_CAST_HEAL)
                && mage_release_execute_ready(
                    self.progress.weapon, self.guard.heal_buf,
                    self.guard.mage_heal_cd) {
                self.guard.heal_buf = 0.0;
                self.guard.mage_heal_cd = MAGE_HEAL_CD;
                let amt = mage_heal_actual(self.progress.hp,
                    max_hp(self.progress.level),
                    mage_heal_amount_two(
                        max_hp(self.progress.level),
                        self.guard.mage_cast_twohand));
                self.progress.hp += amt;
                self.progress.fear_t = 0.0;
                self.guard.combo_step = 0; self.guard.combo_t = 0.0;
                self.guard.skill_t = 0.20;
                // komitmen cast: orb ditahan 0,20 dtk eksplisit
                self.combat.cooldown = self.combat.cooldown
                    .max(MAGE_CAST_ATTACK_CD);
                // Heal = cast dasar, Nova = cast +12%
                let (snd, svol) = mage_heal_sound();
                self.play_sfx(snd, svol);
                let pc = self.player.hero_pos[self.player.leader]
                    - vec2(0.0, 14.0);
                let col = Color::new(0.40, 1.0, 0.55, 1.0);
                self.entities.world.spawn_ring(pc, col);
                for k in 0..18 {
                    let a = k as f32 * std::f32::consts::TAU / 18.0;
                    self.entities.world.spawn_particle(pc,
                        vec2(a.cos(), a.sin()) * 90.0
                            + vec2(0.0, -110.0), 0.55, col);
                }
                // HP keburu penuh selama cast: +0 jujur, fear
                // tetap bersih + cd terbakar di atas (FP yang
                // sudah dibayar tidak jadi buffer bocor)
                self.popup(if amt > 0 {
                    format!("Heal +{} HP (cd 45 dtk)", amt)
                } else {
                    "Heal +0 HP, takut bersih (cd 45 dtk)".into()
                });
            }
            if self.progress.weapon == 0 {
                for (i, buf) in [(0usize, self.guard.skill_buf),
                                 (1usize, self.guard.heal_buf)] {
                    if !locks2.buff() && sword_cast_ready(self.progress.weapon, buf,
                            self.guard.sword_skill_cd[i],
                            self.guard.blocking, self.guard.block_recover,
                            self.guard.dash_t, self.guard.guard_break_t,
                            aboard) {
                        if i == 0 { self.guard.skill_buf = 0.0; }
                        else { self.guard.heal_buf = 0.0; }
                        self.guard.sword_buff_t[i] = SWORD_BUFF_TIME;
                        self.guard.sword_skill_cd[i] = SWORD_SKILL_CD;
                        self.guard.skill_t = 0.20; // pose angkat bilah
                        self.play_sfx(skill_sound(if i == 0 {
                            SKILL_TAMENG } else { SKILL_ANTI_SIHIR }),
                            0.85);
                        let c = self.player.hero_pos[self.player.leader]
                            - vec2(0.0, 14.0);
                        let fdir = self.player.hero_dir[self.player.leader];
                        spawn_sword_fx(&mut self.entities.world,
                            sword_skill_fx_plan(i, c, self.settings.quality),
                            self.settings.quality);
                        let col = if i == 0 {
                            Color::new(0.55, 0.90, 1.0, 1.0)
                        } else { Color::new(0.76, 0.56, 1.0, 1.0) };
                        self.entities.world.spawn_ring(c, col);
                        if i == 0 {
                            self.apply_shockwave(c, fdir, PERSEVERANCE_RADIUS, (240.0, 75.0));
                            self.combat.trauma = (self.combat.trauma + 0.12).min(1.0);
                            self.combat.fov_kick_t = SWORD_FOV_KICK_T;
                            self.combat.fov_kick_deg = self.combat.fov_kick_deg.max(1.6);
                        } else {
                            // Darkmoon Vow: bersihkan proyektil musuh di sekitar caster
                            let cleared_list: Vec<(Entity, Vec2)> = join2(
                                    &self.entities.world.shot,
                                    &self.entities.world.pos)
                                .filter(|(_, s, p)| sword_vow_targets_shot(s.power)
                                    && sword_vow_clears_proj(c, p.0))
                                .map(|(e, _, p)| (e, p.0))
                                .collect();
                            for (pe, ppos) in cleared_list {
                                self.entities.world.despawn(pe);
                                for k in 0..4 {
                                    let a = k as f32 * std::f32::consts::FRAC_PI_2;
                                    self.entities.world.spawn_particle(
                                        ppos, vec2(a.cos(), a.sin()) * 90.0 + vec2(0.0, -55.0),
                                        0.35, col);
                                }
                            }
                            self.combat.trauma = (self.combat.trauma + 0.10).min(1.0);
                            self.combat.fov_kick_t = SWORD_FOV_KICK_T;
                            self.combat.fov_kick_deg = self.combat.fov_kick_deg.max(1.4);
                        }
                    }
                }
            }
            // Rage tombak (tombol 9/T): buff instan 10 dtk
            // cooldown 25 dtk, tidak memutus combo; gerbang sama
            // dengan buff pedang. Cast sebelum Terjang frame yang
            // sama = Terjang ikut bonus Rage.
            if !locks2.buff() && rage_weapon_ok(self.progress.weapon)
                && buff_cast_ready(self.progress.weapon,
                    self.progress.weapon,
                    self.guard.skill2_buf, self.guard.rage_cd,
                    self.guard.blocking, self.guard.block_recover,
                    self.guard.dash_t, self.guard.guard_break_t,
                    aboard) {
                self.guard.skill2_buf = 0.0;
                self.guard.rage_t = RAGE_TIME;
                if self.progress.weapon == 2 {
                    // jeda berjalan ikut memendek: HUD jujur
                    self.guard.bow_gap_t =
                        self.guard.bow_gap_t.min(BOW_RAGE_GAP);
                    self.guard.bow_gap_max = self.guard.bow_gap_max
                        .min(BOW_RAGE_GAP).max(self.guard.bow_gap_t);
                }
                self.guard.rage_cd = RAGE_CD;
                self.guard.skill_t = 0.20; // pose angkat tombak
                self.play_sfx(skill_sound(if self.progress.weapon == 2 {
                    SKILL_RAGE_BOW } else { SKILL_RAGE_SPEAR }), 0.9);
                let c = self.player.hero_pos[self.player.leader]
                    - vec2(0.0, 14.0);
                let col = Color::new(1.0, 0.45, 0.25, 1.0);
                self.entities.world.spawn_ring(c, col);
                if self.progress.weapon == 1 {
                    let fdir = self.player.hero_dir[self.player.leader];
                    spawn_sword_fx(&mut self.entities.world,
                        spear_skill_fx_plan(1, c, fdir, self.settings.quality),
                        self.settings.quality);
                    self.apply_shockwave(c, fdir, SPEAR_RAGE_ROAR_RADIUS, (260.0, 80.0));
                    self.combat.trauma = (self.combat.trauma + 0.14).min(1.0);
                    self.combat.fov_kick_t = SWORD_FOV_KICK_T;
                    self.combat.fov_kick_deg = self.combat.fov_kick_deg.max(1.8);
                } else {
                    for k in 0..18 {
                        let a = k as f32 * std::f32::consts::TAU / 18.0;
                        self.entities.world.spawn_particle(c,
                            vec2(a.cos(), a.sin()) * 120.0
                                + vec2(0.0, -90.0), 0.5, col);
                    }
                }
            }
            // Api panah (tombol 6/R/U): buff 6 dtk cd 18 dtk,
            // tidak memutus combo/tarikan (seperti Rage)
            if !locks2.buff() && buff_cast_ready(self.progress.weapon, 2,
                    self.guard.skill_buf, self.guard.skill_cd[2],
                    self.guard.blocking, self.guard.block_recover,
                    self.guard.dash_t, self.guard.guard_break_t,
                    aboard) {
                self.guard.skill_buf = 0.0;
                self.guard.bow_fire_t = BOW_FIRE_TIME;
                self.guard.skill_cd[2] = BOW_FIRE_CD;
                self.guard.skill_t = 0.20;
                self.play_sfx(skill_sound(SKILL_API_BOW), 0.9);
                let c = self.player.hero_pos[self.player.leader]
                    - vec2(0.0, 14.0);
                let col = Color::new(1.0, 0.50, 0.20, 1.0);
                self.entities.world.spawn_ring(c, col);
                for k in 0..18 {
                    let a = k as f32 * std::f32::consts::TAU / 18.0;
                    self.entities.world.spawn_particle(c,
                        vec2(a.cos(), a.sin()) * 110.0
                            + vec2(0.0, -80.0), 0.5, col);
                }
            }
            // cd skill berjalan: mage per elemen aktif, tombak
            // skill_cd[1]; skill mage juga digerbang mancing/udara
            let skill_cd_cur = if self.progress.weapon == 3 {
                self.guard.mage_skill_cd
                    [self.guard.mage_element as usize]
            } else { self.guard.skill_cd[self.progress.weapon.min(2)] };
            // skill mage: channel dulu, AoE keluar di release
            if !aboard && self.progress.weapon == 3
                && self.guard.mage_cast_kind == MAGE_CAST_NONE
                && self.guard.skill_buf > 0.0
                && skill_cd_cur <= 0.0
                && self.guard.stamina > 0.0
                && !self.guard.blocking
                && self.guard.block_recover <= 0.0
                && !locks2.any()
                && self.guard.dash_t <= 0.0
                && self.guard.guard_break_t <= 0.0
                && self.progress.fish_state == FishState::Idle
                && self.player.jump_z[self.player.leader] <= 0.0 {
                self.guard.skill_buf = 0.0;
                self.guard.combo_step = 0; self.guard.combo_t = 0.0;
                self.start_mage_cast(MAGE_CAST_SKILL, 0, 0,
                                     false, false);
            }
            // mage skill release: FP sudah dibayar, eksekusi
            // tanpa gerbang ulang (buffer tidak bocor);
            // Terjang tombak gerbang penuh seperti biasa
            let mage_skill_release = self.progress.weapon == 3
                && self.mage_release_ready(MAGE_CAST_SKILL)
                && mage_release_execute_ready(
                    self.progress.weapon, self.guard.skill_buf,
                    skill_cd_cur);
            if (mage_skill_release || (!aboard
                && self.progress.weapon != 0
                && self.progress.weapon != 3
                && self.progress.weapon != 2
                && self.guard.skill_buf > 0.0
                && skill_cd_cur <= 0.0 && !self.guard.blocking && self.guard.block_recover <= 0.0
                && !locks2.any()
                && self.guard.dash_t <= 0.0 && self.guard.guard_break_t <= 0.0))
                && (self.progress.weapon != 1
                    || spear_terjang_ready(self.progress.weapon,
                        self.guard.skill_buf,
                        self.guard.skill_cd[1], self.guard.dash_cd,
                        self.guard.blocking, self.guard.block_recover,
                        self.guard.dash_t, self.guard.guard_break_t,
                        aboard,
                        self.player.jump_z[self.player.leader] > 0.0,
                        self.guard.stamina)) {
                self.guard.skill_buf = 0.0;
                self.guard.counter_swing = false;
                self.cancel_bow_draw(); // skill = komitmen serangan, tarikan batal
                if self.progress.weapon == 3 {
                    let e = self.guard.mage_element as usize;
                    self.guard.mage_skill_cd[e] =
                        mage_skill(self.guard.mage_element,
                                   self.progress.level).cd;
                } else {
                    self.guard.skill_cd[self.progress.weapon] =
                        skill_cooldown(self.progress.weapon);
                }
                self.combat.slash_dur = 0.20;
                self.combat.slash = self.combat.slash_dur;
                self.guard.skill_t = 0.20; // pose skill khas
                if self.progress.weapon == 3 {
                    // komitmen cast: orb tidak keluar frame yang
                    // sama dengan skill (attack_gate_open)
                    self.combat.cooldown = self.combat.cooldown
                        .max(MAGE_CAST_ATTACK_CD);
                }
                self.guard.swing_step = 0;
                self.guard.combo_step = 0; self.guard.combo_t = 0.0; // skill memutus combo
                // mage: suara elemen sendiri di cabang skill,
                // tanpa lapisan generik di atasnya; tombak
                // Terjang suara skill khasnya sendiri
                if self.progress.weapon == 1 {
                    self.play_sfx(skill_sound(SKILL_TERJANG), 0.8);
                }
                let c = self.player.hero_pos[self.player.leader] - vec2(0.0, 14.0);
                let dir = self.player.hero_dir[self.player.leader];
                let bonus = self.dmg_bonus();
                match self.progress.weapon {
                    0 => {} // pedang: Tameng/Anti-Sihir di atas
                    1 => { // Terjang: dash biasa + kapsul damage
                        // (i-frame/tabrak/cooldown dash persis dash
                        // biasa; damage diterapkan per frame gerak
                        // di jalur dash, tiap target sekali)
                        let ddir = if self.combat.lock_pos.is_some() {
                            attack_dir(dir, c, self.combat.lock_pos)
                        } else { dash_direction(input, dir) };
                        // Terjang = dash: stamina sama, pending
                        // melee tombak batal (bukan damage ganda)
                        self.spend_stamina(DASH_STAMINA);
                        self.combat.melee_hit_t = 0.0;
                        self.guard.dash_dir = ddir;
                        self.guard.dash_t = DASH_TIME;
                        self.guard.dash_cd = DASH_COOLDOWN;
                        self.guard.dash_buf = 0.0;
                        self.guard.dash_ghost_t = 0.0;
                        self.guard.spear_dash = true;
                        self.guard.spear_dash_dmg =
                            SPEAR_DASH_DAMAGE + bonus;
                        self.guard.spear_dash_hit.clear();
                        self.guard.spear_dash_npc.clear();
                        self.guard.parry_t = 0.0; // sama dash biasa
                        self.progress.fish_state = FishState::Idle;
                        self.player.hero_dir[self.player.leader] = ddir;
                        self.player.vel = ddir * dash_speed(DASH_TIME);
                        self.combat.slash_dur = DASH_TIME;
                        self.combat.slash = DASH_TIME;
                        self.guard.skill_t = DASH_TIME;
                        let hp0 = self.player.hero_pos[self.player.leader];
                        self.guard.dash_ghosts.push((hp0,
                            self.player.leader, ddir, 0.0));
                        dash_dust(&mut self.entities.world, hp0, ddir,
                            Color::new(1.0, 0.62, 0.38, 0.8));
                        spawn_sword_fx(&mut self.entities.world,
                            spear_skill_fx_plan(0, c, ddir, self.settings.quality),
                            self.settings.quality);
                        self.entities.world.spawn_ring(
                            c, Color::new(1.0, 0.62, 0.25, 1.0));
                        self.combat.fov_kick_t = SWORD_FOV_KICK_T;
                        self.combat.fov_kick_deg =
                            self.combat.fov_kick_deg.max(2.2);
                        self.play_sfx(SND_DASH, 0.9);
                        // tanpa SND_SPEAR tambahan: suara skill
                        // Terjang di atas sudah berbasis tombak
                        // (fallback-nya SND_SPEAR persis), menumpuk
                        // caller ini = bunyi sama dobel lebih keras
                    }
                    _ => { // Sihir: skill elemen AoE. Api/Petir
                        // menyambar klaster terpadat, Air/Tanah/
                        // Cahaya berpusat di pemain. Radius tabel =
                        // hitbox = lingkaran partikel visual.
                        let element = self.guard.mage_element;
                        let sk = mage_skill(element,
                                            self.progress.level);
                        let ec = element_col(element);
                        let col = Color::new(ec.0, ec.1, ec.2, 1.0);
                        // pusat klaster Api/Petir: monster + NPC
                        // hostile, hanya luar ruangan; warga damai
                        // dan koordinat global saat interior dilewati
                        let positions: Vec<Vec2> = outdoor_candidates(
                            self.world.interior.is_some(),
                            self.entities.world.ai.iter()
                            .filter(|(e, _)| self.entities.world.health
                                .get_or_default(*e).hp > 0)
                            .map(|(e, _)| self.entities.world
                                .pos_of(e))
                            .chain(self.world.villagers.iter()
                                .filter(|v| npc_cluster_hostile(
                                    v.state, v.bandit))
                                .map(|v| v.pos))).collect();
                        // TPS: klaster hanya dari kerucut
                        // crosshair dot>=TPS_AIM_DOT; kosong =
                        // berpusat di pemain (lightning_target
                        // tanpa kandidat), bukan klaster
                        // belakang yang tidak dibidik
                        let positions = if sk.targeted
                            && self.combat.lock_pos.is_some() {
                            vec![self.combat.lock_pos.unwrap()]
                        } else if sk.targeted {
                            tps_cluster_filter(&positions, c,
                                dir, Vec2::ZERO)
                        } else { positions };
                        let target = if sk.targeted {
                            lightning_target_r(&positions, c, 560.0,
                                               sk.radius, shot_blocked)
                        } else { c };
                        if sk.targeted {
                            self.player.hero_dir[self.player.leader] =
                                (target - c).normalize_or_zero();
                            if self.player.hero_dir[self.player.leader]
                                == vec2(0.0, 0.0) {
                                self.player.hero_dir[self.player.leader]
                                    = dir;
                            }
                        }
                        self.entities.world.spawn_ring_radius(
                            target, col, sk.radius);
                        // lingkaran partikel tepat di radius hitbox
                        for i in 0..28 {
                            let a = i as f32
                                * std::f32::consts::TAU / 28.0;
                            self.entities.world.spawn_particle(
                                target + vec2(a.cos(), a.sin())
                                    * sk.radius,
                                vec2(0.0, -45.0), 0.42, col);
                        }
                        if mage_edge_flash(element) {
                            // damage masuk frame ini: tepi hitbox
                            // menyala putih seketika, meteor/ombak
                            // visual menyusul ke titik yang sama
                            for i in 0..36 {
                                self.entities.world.spawn_particle(
                                    mage_edge_flash_point(target,
                                        sk.radius, i, 36),
                                    vec2(0.0, -12.0), 0.16,
                                    Color::new(2.2, 2.2, 2.2, 1.0));
                            }
                        }
                        // suara skill per elemen: pitch/volume dari
                        // suara yang sudah ada (element_skill_sound)
                        let (snd, svol) =
                            element_skill_sound(element);
                        self.play_sfx(snd, svol);
                        if element == 2 { // baut petir bergerigi
                            // penanda FX_BOLT + anchor target:
                            // render vertikal tepat di target,
                            // tint = warna elemen persis
                            let mut bolt = target + vec2(0.0, -190.0);
                            for i in 1..=7 {
                                let next = target + vec2(
                                    if i == 7 { 0.0 }
                                    else if i % 2 == 0 { 14.0 }
                                    else { -14.0 },
                                    -190.0 + i as f32 * 190.0 / 7.0);
                                for j in 0..4 {
                                    let pp = bolt + (next - bolt)
                                        * (j as f32 / 4.0);
                                    self.entities.world
                                        .spawn_particle_fx(
                                            pp, vec2(0.0, 60.0),
                                            0.30, col, FX_BOLT,
                                            target);
                                }
                                bolt = next;
                            }
                        } else if element == 0 { // meteor jatuh miring
                            // penanda FX_METEOR + anchor target:
                            // tiap partikel mendarat tepat di
                            // anchor saat umurnya habis
                            // (meteor_particle), pudar di tanah
                            for i in 0..10 {
                                let (pos, vel, life) =
                                    meteor_particle(target, i, 10);
                                self.entities.world
                                    .spawn_particle_fx(
                                        pos, vel, life,
                                        col, FX_METEOR, target);
                            }
                        } else if element == 1 { // ombak cincin keluar
                            for i in 0..24 {
                                let a = i as f32
                                    * std::f32::consts::TAU / 24.0;
                                self.entities.world.spawn_particle(
                                    target + vec2(a.cos(), a.sin())
                                        * sk.radius * 0.55,
                                    // berhenti tepat di radius
                                    // hitbox: 0,55R + v*0,38 = R,
                                    // gravitasi partikel dikompensasi
                                    mage_air_wave_vel(
                                        vec2(a.cos(), a.sin()),
                                        sk.radius),
                                    0.38, col);
                            }
                        } else if element == 3 { // batu gempa naik
                            for i in 0..18 {
                                let a = i as f32 * 2.4;
                                let rr = sk.radius
                                    * (0.3 + 0.06 * (i % 10) as f32);
                                self.entities.world.spawn_particle(
                                    target + vec2(a.cos() * rr,
                                                  a.sin() * rr),
                                    vec2(0.0, -190.0), 0.45, col);
                            }
                        } else if element == 4 { // nova salib emas
                            for i in -5..=5 {
                                let f = i as f32 * sk.radius / 5.0;
                                self.entities.world.spawn_particle(
                                    target + vec2(f, 0.0),
                                    vec2(0.0, -120.0), 0.5, col);
                                self.entities.world.spawn_particle(
                                    target + vec2(0.0, f),
                                    vec2(0.0, -120.0), 0.5, col);
                            }
                        }
                        for i in 0..20 {
                            let a = i as f32
                                * std::f32::consts::TAU / 20.0;
                            self.entities.world.spawn_particle(
                                target - vec2(0.0, 8.0),
                                vec2(a.cos(), a.sin()) * 200.0,
                                0.4, col);
                        }
                        let heal_actual = mage_heal_actual(
                            self.progress.hp,
                            max_hp(self.progress.level), sk.heal);
                        if sk.heal > 0 { // Nova Cahaya: heal+fear
                            self.progress.hp += heal_actual;
                            self.progress.fear_t = 0.0;
                        }
                        let tier_mult = mage_skill_mult(sk.tier);
                        let mut hit_any = false;
                        // NPC AoE: kumpulkan outcome, satu
                        // banner ringkasan + satu suara per cast
                        let mut npc_summary =
                            NpcHitSummary::default();
                        for idx in 0..self.entities.world.ai.len() {
                            let e = self.entities.world.ai
                                .entity_at(idx);
                            // mayat hp<=0: tanpa damage/efek/feedback
                            if self.entities.world.health
                                .get_or_default(e).hp <= 0 { continue; }
                            let pos = self.entities.world.pos_of(e);
                            let to = pos - target;
                            if mage_aoe_hits(target, sk.radius, pos,
                                    false)
                                && !shot_blocked(target,
                                    pos - vec2(0.0, 10.0)) {
                                let kind = self.entities.world.monster
                                    .get_or_default(e).kind;
                                let acc = self.entities.world.feedback
                                    .get_or_default(e).weak_acc;
                                let (dmg, acc) = mage_element_damage(
                                    mage_skill_damage(sk.dmg, bonus,
                                        self.guard.mage_cast_twohand),
                                    kind, element, acc);
                                self.entities.world.feedback.with_mut(e,
                                    |fb| fb.weak_acc = acc);
                                hit_enemy(&mut self.entities.world, e,
                                    dmg, to.normalize_or_zero(),
                                    mage_knockback(element),
                                    element == 2);
                                apply_element_effect(
                                    &mut self.entities.world, e,
                                    element, mage_effect_total(
                                        mage_effect_scale(kind,
                                                          element),
                                        tier_mult),
                                    self.guard.mage_cast_twohand,
                                    true);
                                hit_any = true;
                            }
                        }
                        for vi in 0..self.world.villagers.len() {
                            let vp = self.world.villagers[vi].pos;
                            let to = vp - target;
                            if mage_aoe_hits(target, sk.radius, vp,
                                    false)
                                && !shot_blocked(target,
                                    vp - vec2(0.0, 10.0)) {
                                let was_windup = self.world
                                    .villagers[vi].state == 6;
                                if let Some(o) =
                                    self.hurt_npc_outcome(vi,
                                        mage_skill_damage(sk.dmg,
                                            bonus,
                                            self.guard
                                                .mage_cast_twohand),
                                        to.normalize_or_zero(),
                                        true, false) {
                                    npc_summary.add(o);
                                    hit_any = true;
                                    // NPC/bandit kena efek elemen
                                    // penuh seperti monster
                                    apply_npc_element(
                                        &mut self.world.villagers[vi],
                                        element, mage_effect_total(
                                            1.0, tier_mult),
                                        self.guard
                                            .mage_cast_twohand,
                                        true, was_windup);
                                    if element == 1
                                        && npc_air_push_allowed(
                                            self.world.villagers[vi]
                                                .root_t) {
                                        // Ombak tidak menggeser NPC
                                        // ter-root Tanah (pola orb)
                                        let v = &mut
                                            self.world.villagers[vi];
                                        let np = v.pos
                                            + to.normalize_or_zero()
                                                * 22.0;
                                        if !blocked(np) { v.pos = np; }
                                    }
                                }
                            }
                        }
                        if let Some(text) = npc_summary.banner() {
                            self.show_banner(text, 2.0,
                                             BANNER_NORMAL);
                            self.play_sfx(SND_HIT, 0.8);
                        }
                        self.popup(if heal_actual > 0 {
                            format!("{} +{} HP (cd {} dtk)",
                                sk.name, heal_actual, sk.cd as i32)
                        } else {
                            format!("{} (cd {} dtk)",
                                sk.name, sk.cd as i32)
                        });
                        if hit_any {
                            self.combat.hit_stop =
                                self.combat.hit_stop.max(0.07);
                            self.combat.trauma =
                                (self.combat.trauma + 0.3).min(1.0);
                        }
                    }
                }
            }

            // serang ke arah hadap pemimpin (buffer 0.15 dtk + tahan = berulang)
            if !aboard && (fr.pressed[2] || self.act_pressed(ACT_ATTACK)) {
                self.combat.atk_buf = 0.15;
                // poke dari guard: buffer melewati sisa jendela
                // parry supaya ketukan awal guard tidak hilang
                if self.progress.weapon == 1 && self.guard.blocking
                    && !self.guard.twohand {
                    self.combat.atk_buf = self.combat.atk_buf
                        .max(self.guard.parry_t + 0.05);
                }
                if self.progress.fish_state != FishState::Idle {
                    self.progress.fish_state = FishState::Idle;
                }
            }
            if self.combat.atk_gate && !fr.held[2] && !self.act_down(ACT_ATTACK) {
                self.combat.atk_gate = false;
            }
            // PANAH: TAHAN Serang menarik tali dulu, LEPAS menembak.
            // Tap = tembakan lemah, tarikan penuh = damage tier panah.
            // Auto-aim dikunci saat lepas, lalu lurus tanpa homing.
            // Tahan-berulang tidak berlaku untuk panah (siklus tarik-lepas).
            let atk_held = !aboard && (fr.held[2] || self.act_down(ACT_ATTACK));
            // TPS: serang/tarik panah menghadap crosshair
            // sebelum arah proyektil/ayunan dihitung frame ini
            // tarik panah menghadap hadap karakter/lock
            if self.progress.weapon == 2 {
                // Rolling Shot: tekan Serang saat roll =
                // armed, seed persis frame akhir roll; tekan
                // di jendela sesudah roll = seed langsung.
                // Tap (lepas) menembak seed, tahan lanjut
                // menarik ke penuh dari setengah tarikan.
                let roll_locked = self.guard.parry_t > 0.0
                    || self.guard.block_recover > 0.0
                    || self.guard.block_stun_t > 0.0
                    || self.guard.twohand_t > 0.0;
                let roll_ready = |buf: bool| {
                    self.guard.bow_draw_t <= 0.0
                    && rolling_shot_ready(self.guard.bow_roll_t,
                        buf, self.guard.bow_gap_t,
                        self.guard.stamina, self.guard.blocking,
                        self.guard.guard_break_t, aboard,
                        self.combat.atk_gate, roll_locked)
                };
                if roll_ready(self.combat.atk_buf > 0.0)
                    && self.guard.dash_t > 0.0 {
                    self.guard.bow_roll_armed = true;
                    self.combat.atk_buf = 0.0;
                } else if self.guard.dash_t <= 0.0
                    && roll_ready(self.combat.atk_buf > 0.0
                        || self.guard.bow_roll_armed) {
                    self.start_rolling_shot();
                }
                let can_draw = !aboard && self.guard.bow_gap_t <= 0.0 && !self.guard.blocking
                    && self.guard.block_recover <= 0.0 && self.guard.dash_t <= 0.0
                    && self.guard.guard_break_t <= 0.0 && !self.combat.atk_gate
                    && self.guard.parry_t <= 0.0
                    && self.guard.block_stun_t <= 0.0
                    && self.guard.twohand_t <= 0.0;
                // mesin state murni di combat.rs (bow_draw_step):
                // block/stagger membatalkan tanpa menembak, lepas
                // menembak, tap ter-buffer menembak lemah.
                match bow_draw_step_c(self.guard.bow_draw_t, atk_held, can_draw,
                        self.combat.atk_buf > 0.0,
                        self.guard.blocking || self.guard.guard_break_t > 0.0,
                        fr.dt, self.guard.bow_class) {
                    BowStep::Idle => {
                        // cancel block/guard-break: stop derit
                        // + gate sama cancel_bow_draw; Idle polos
                        // tidak menghapus jendela Rolling Shot
                        if self.guard.blocking
                            || self.guard.guard_break_t > 0.0 {
                            self.cancel_bow_draw();
                        }
                        self.guard.bow_draw_t = 0.0;
                        // buffer tap tidak bocor melewati
                        // block/dash/guard-break/perahu
                        if self.guard.blocking
                            || self.guard.guard_break_t > 0.0
                            || self.guard.dash_t > 0.0 || aboard {
                            self.combat.atk_buf = 0.0;
                        }
                    }
                    BowStep::Drawing(t) => {
                        if self.guard.bow_draw_t <= 0.0 {
                            if !self.guard.bow_rolling {
                                self.combat.bow_variant =
                                    self.current_variant(false);
                            }
                            // lewat wrapper: bus SFX + mute
                            // berlaku (dulu bypass slider/mute)
                            self.play_sfx(SND_BOW_DRAW, 0.8);
                        }
                        self.guard.bow_draw_t = t;
                        self.combat.atk_buf = 0.0;
                        // pose menarik tali mengikuti progres tarikan
                        self.combat.slash_dur = 0.16;
                        self.combat.slash = 0.16 * (1.0 - 0.7
                            * bow_pull_curve_c(t,
                                self.guard.bow_class));
                    }
                    BowStep::Fire(draw_t) => {
                    if let Some(Some(snd)) = self.settings.sounds
                        .get(SND_BOW_DRAW) { stop_sound(snd); }
                    // lepas tali: combo langkah berikut selama
                    // jendela combo hidup, jeda anti-spam 1 dtk
                    // (Rage 0,6) sebelum tarikan berikut
                    self.guard.bow_draw_t = 0.0;
                    let was_rolling = self.guard.bow_rolling;
                    self.guard.bow_rolling = false;
                    self.combat.atk_buf = 0.0;
                    let mut variant = if was_rolling {
                        VAR_ROLL } else { self.combat.bow_variant };
                    if !was_rolling && self.guard.stamina
                        < variant_mods(variant).stamina {
                        variant = VAR_NEUTRAL;
                    }
                    self.combat.bow_variant = variant;
                    let vm = variant_mods(variant);
                    if variant != VAR_NEUTRAL
                        && !was_rolling {
                        self.spend_stamina(vm.stamina);
                    }
                    // anti-spam spek user lantai mutlak:
                    // varian tidak memotong jeda
                    self.guard.bow_gap_t = bow_gap_c(self.guard.rage_t, self.guard.bow_class) * vm.cd.max(1.0);
                    self.guard.bow_gap_max = self.guard.bow_gap_t;
                    self.guard.bow_volley_seq =
                        self.guard.bow_volley_seq.wrapping_add(1).max(1);
                    self.guard.swing_step = combo_step_for(
                        self.guard.combo_step, self.guard.combo_t,
                        self.progress.level);
                    let step = self.guard.swing_step;
                    let bst = bow_step_data(step);
                    self.guard.combo_step = (step + 1)
                        % combo_steps(self.progress.level);
                    self.guard.combo_t = BOW_COMBO_WINDOW;
                    self.combat.slash_dur = 0.16;
                    self.combat.slash = self.combat.slash_dur;
                    self.guard.counter_swing = self.guard.counter_t > 0.0;
                    if self.guard.counter_swing { self.guard.counter_t = 0.0; }
                    let bonus = self.dmg_bonus()
                        + if self.guard.counter_swing { counter_damage(0) } else { 0 };
                    let fire = self.guard.bow_fire_t > 0.0;
                    let c = self.player.hero_pos[self.player.leader] - vec2(0.0, 14.0);
                    let speed = bow_speed_c(draw_t, self.guard.bow_class) * bst.speed_mult * vm.speed;
                    let dir = aim_direction_mode(self.settings.cam_mode,
                        outdoor_candidates(self.world.interior.is_some(),
                        join3(&self.entities.world.ai, &self.entities.world.pos, &self.entities.world.vel)
                            .filter(|(e, _, _, _)| self.entities.world
                                .health.get_or_default(*e).hp > 0)
                            .map(|(e, _, p, v)| { let fb = self.entities
                                .world.feedback.get_or_default(e);
                                (p.0, v.0, aim_speed_factor(fb.slow, fb.root_t)) })
                            .chain(self.world.villagers.iter()
                                .filter(|v| v.state >= 5)
                                .map(|v| (v.pos, v.dir * 60.0,
                                    aim_speed_factor(v.slow, v.root_t))))), c,
                        self.player.hero_dir[self.player.leader], speed, BOW_AIM_RANGE, BOW_AIM_DOT,
                        cam_shoulder_off2(self.player.cam_yaw_s,
                                          self.settings.cam_mode));
                    let dir = self.combat.lock_pos
                        .map_or(dir, |lp| lock_facing(c, lp, dir));
                    self.player.hero_dir[self.player.leader] = dir;
                    self.player.vel += dir * 35.0 * vm.step
                        + vec2(-dir.y, dir.x)
                            * vm.side_step * 55.0;
                    self.spawn_variant_fx(2, variant, dir);
                    self.combat.trauma = (self.combat.trauma
                        + vm.trauma).min(1.0);
                    // timbre per langkah combo (pitch ladder
                    // varian), bukan lepas tali yang sama
                    self.play_sfx(combo_sound(2, step),
                        bst.snd_vol * (0.55 + 0.45
                            * bow_pull_curve_c(draw_t,
                                self.guard.bow_class)));
                    if fire {
                        self.play_sfx(skill_sound(SKILL_API_BOW),
                                      0.30);
                    }
                    // kipas panah: sudut dari tabel yang sama
                    // dengan preview/hitbox; jejak warna tier
                    // (api = oranye), partikel di mulut busur
                    let base_ang = dir.y.atan2(dir.x);
                    // panah utama spawn/proses dulu: klaim
                    // anti-shotgun volley selalu milik utama
                    let main_i = bow_main_arrow(step);
                    let order: Vec<u8> = std::iter::once(main_i)
                        .chain((0..bst.arrows).filter(|&i| i != main_i))
                        .collect();
                    for i in order {
                        let a = base_ang + bow_arrow_angle(step, i);
                        let adir = vec2(a.cos(), a.sin());
                        let power = if fire { 4 }
                            else if self.guard.counter_swing
                                && i == bow_main_arrow(step) { 2 }
                            else if i == bow_main_arrow(step) { 6 }
                            else if step >= 3 { 5 } else { 0 };
                        self.entities.world.spawn_arrow(
                            proj_origin(self.player.hero_pos[self.player.leader]),
                            adir * speed,
                            bow_arrow_damage_c(step, i, draw_t, bonus, fire, self.guard.bow_class),
                            1.6, power, bow_pierce_c(step, fire, self.guard.bow_class), fire,
                            self.guard.bow_volley_seq, step + 1);
                    }
                    let col = if fire {
                        Color::new(1.0, 0.50, 0.20, 1.0)
                    } else {
                        Color::new(bst.col.0, bst.col.1, bst.col.2, 1.0)
                    };
                    let np = 4 + bst.shape as i32 * 2 + if was_rolling { 10 } else { 0 };
                    for k in 0..np {
                        let a = base_ang
                            + (k as f32 - (np - 1) as f32 / 2.0) * 0.09;
                        self.entities.world.spawn_particle(
                            c + dir * 30.0,
                            vec2(a.cos(), a.sin()) * 150.0
                                + vec2(0.0, -25.0), 0.30, col);
                    }
                    }
                }
            }
            // damage melee Souls mendarat awal fase action:
            // step-in root-motion, partikel jejak, hitbox,
            // hitstop -- semua sinkron bilah, bukan ancang
            if self.combat.melee_hit_t > 0.0 {
                self.combat.melee_hit_t -= fr.dt;
                if self.combat.melee_hit_t <= 0.0
                    && self.combat.slash > 0.0 && !aboard {
                    let weapon = self.combat.melee_weapon;
                    let step = self.combat.melee_step;
                    // tombak: arah hit mengikuti lock saat ujung
                    // tiba, bukan posisi target awal coil
                    let dir = if weapon == 1 {
                        let c0 = self.player.hero_pos
                            [self.player.leader] - vec2(0.0, 14.0);
                        self.combat.lock_pos.map_or(
                            self.combat.melee_dir,
                            |lp| lock_facing(c0, lp,
                                             self.combat.melee_dir))
                    } else { self.combat.melee_dir };
                    if weapon == 1 {
                        self.player.hero_dir[self.player.leader] = dir;
                    }
                    let bonus = self.combat.melee_bonus;
                    let c = self.player.hero_pos[self.player.leader]
                        - vec2(0.0, 14.0);
                    let vm = variant_mods(
                        self.combat.melee_variant);
                    self.player.vel += dir * (if self.combat.melee_thrust {
                        185.0 // lunge Piercing Fang
                    } else if weapon == 0 {
                        combo_step_data(step).step_in
                    } else { spear_step_in(step,
                        self.combat.melee_spear_mode) }) * vm.step
                        + vec2(-dir.y, dir.x)
                            * vm.side_step * 95.0;
                    let st = if weapon == 0 {
                        combo_step_data(step)
                    } else { spear_step_data(step) };
                    let fin = !self.combat.melee_thrust
                        && combo_is_finisher(step,
                                                 self.progress.level);
                    let col = if weapon == 1 && self.guard.rage_t > 0.0 {
                        Color::new(1.0, 0.45, 0.25, 1.0)
                    } else {
                        Color::new(st.col.0, st.col.1, st.col.2, 1.0)
                    };
                    if weapon == 0 {
                        spawn_sword_fx(&mut self.entities.world,
                            sword_fx_plan(SWORD_FX_ACTION, c, dir,
                                step, fin, self.combat.melee_twohand,
                                self.combat.melee_thrust,
                                self.settings.quality, 0.0),
                            self.settings.quality);
                        if !self.combat.melee_thrust && step % 4 == 3 {
                            // H4 heavy slam: cincin kejut + kepulan debu tanah
                            let slam_p = c + dir * (st.reach * 0.68);
                            self.entities.world.spawn_ring(slam_p,
                                Color::new(0.95, 0.82, 0.52, 1.0));
                            for k in 0..6 {
                                let a = k as f32 * std::f32::consts::TAU / 6.0;
                                self.entities.world.spawn_particle_fx(
                                    slam_p, vec2(a.cos() * 70.0, a.sin() * 70.0 - 30.0),
                                    0.38, Color::new(0.88, 0.78, 0.62, 0.9),
                                    FX_LEAF_DUST, slam_p);
                            }
                        }
                        self.combat.fov_kick_t = SWORD_FOV_KICK_T;
                        self.combat.fov_kick_deg = if fin { 2.6 }
                            else if self.combat.melee_twohand { 2.0 }
                            else if self.combat.melee_thrust { 1.6 }
                            else { 1.1 };
                    }
                    if weapon == 1 {
                        spawn_sword_fx(&mut self.entities.world,
                            spear_fx_plan(SPEAR_FX_THRUST, c, dir,
                                step, self.combat.melee_spear_mode,
                                self.settings.quality, 0.0),
                            self.settings.quality);
                        if step % 4 == 3 {
                            // H4 piercing charge: kepulan debu boot ke belakang
                            for k in -1..=1 {
                                let back = -dir * 85.0 + vec2(-dir.y, dir.x) * (k as f32 * 30.0);
                                self.entities.world.spawn_particle_fx(
                                    c, back + vec2(0.0, -24.0), 0.34,
                                    Color::new(0.86, 0.76, 0.60, 0.85),
                                    FX_LEAF_DUST, c);
                            }
                        }
                        self.combat.fov_kick_t = SWORD_FOV_KICK_T;
                        self.combat.fov_kick_deg =
                            if spear_partizan(step,
                                self.combat.melee_spear_mode) {
                                1.6 } else { 0.9 };
                    }
                    let n = 0; // pedang/tombak: rencana FX di atas
                    for k in 0..n {
                        let f = k as f32 / n as f32;
                        let pos = if self.combat.melee_thrust {
                            c + dir * (24.0 + f * (THRUST_REACH - 24.0))
                        } else if weapon == 0 {
                            let a = dir.y.atan2(dir.x) + st.sign
                                * (f - 0.5) * st.sweep;
                            c + vec2(a.cos(), a.sin()) * st.reach * 0.75
                        } else if st.shape == 5 {
                            let a = f * std::f32::consts::TAU;
                            c + vec2(a.cos(), a.sin()) * st.reach * 0.85
                        } else {
                            c + dir * (30.0 + f * (st.reach - 30.0))
                        };
                        self.entities.world.spawn_particle(pos,
                            dir * 90.0 + vec2(0.0, -30.0), 0.32, col);
                    }
                    let sword_bonus = sword_enchant_bonus(
                        weapon, self.guard.sword_buff_t[1]);
                    let dmg = if self.combat.melee_thrust {
                        thrust_damage(self.combat.melee_twohand)
                            + bonus + sword_bonus
                    } else if weapon == 0
                        && self.combat.melee_twohand {
                        twohand_damage(combo_damage(step))
                            + bonus + sword_bonus
                    } else if weapon == 0 {
                        combo_damage(step) + bonus + sword_bonus
                    } else { spear_damage(step,
                        self.combat.melee_spear_mode) + bonus };
                    let origin = if weapon == 1 {
                        self.player.hero_pos[self.player.leader]
                    } else { c };
                    let mut hit_any = false;
                    let mut hit_pos = [Vec2::ZERO; 3];
                    let mut hit_n = 0usize;
                    for idx in 0..self.entities.world.ai.len() {
                        let e = self.entities.world.ai.entity_at(idx);
                        let to = self.entities.world.pos_of(e) - c;
                        if (if weapon == 1 {
                                spear_hits_variant(step,
                                    self.combat.melee_spear_mode,
                                    origin, dir,
                                    self.entities.world.pos_of(e),
                                    self.combat.melee_variant)
                            } else if self.combat.melee_thrust {
                                thrust_hits_variant(dir, to,
                                    self.combat.melee_variant)
                            } else { combo_hits_variant(step, dir, to,
                                self.combat.melee_twohand,
                                self.combat.melee_variant) })
                            && !shot_blocked(origin,
                                self.entities.world.pos_of(e)
                                    - vec2(0.0, 10.0)) {
                            hit_enemy(&mut self.entities.world, e, dmg,
                                dir, (if fin { 300.0 } else { 160.0 },
                                      if fin { 95.0 } else { 55.0 }),
                                false);
                            hit_any = true;
                            if hit_n < 3 {
                                hit_pos[hit_n] =
                                    self.entities.world.pos_of(e)
                                    - vec2(0.0, 14.0);
                                hit_n += 1;
                            }
                        }
                    }
                    for vi in 0..self.world.villagers.len() {
                        let vp = self.world.villagers[vi].pos;
                        if (if weapon == 1 {
                                spear_hits_variant(step,
                                    self.combat.melee_spear_mode,
                                    origin, dir, vp,
                                    self.combat.melee_variant)
                            } else if self.combat.melee_thrust {
                                thrust_hits_variant(dir, vp - c,
                                    self.combat.melee_variant)
                            } else { combo_hits_variant(step, dir, vp - c,
                                self.combat.melee_twohand,
                                self.combat.melee_variant) })
                            && !shot_blocked(origin, vp - vec2(0.0, 10.0))
                            && self.hurt_npc(vi, dmg, dir, true) {
                            hit_any = true;
                            if hit_n < 3 {
                                hit_pos[hit_n] =
                                    vp - vec2(0.0, 14.0);
                                hit_n += 1;
                            }
                        }
                    }
                    if hit_any {
                        self.play_sfx(SND_HIT, 0.8);
                        if weapon == 0 {
                            let quality = self.settings.quality;
                            let twoh = self.combat.melee_twohand;
                            let thru = self.combat.melee_thrust;
                            spawn_melee_impact_fx(&mut self.entities.world,
                                &hit_pos[..hit_n], quality, |hp| {
                                    sword_fx_plan(SWORD_FX_IMPACT, hp, dir, step,
                                        fin, twoh, thru, quality, 0.0)
                                });
                            self.combat.trauma = (self.combat.trauma
                                + variant_mods(
                                    self.combat.melee_variant).trauma
                                + sword_impact_trauma(fin,
                                    self.combat.melee_twohand,
                                    self.combat.melee_thrust,
                                    self.guard.counter_swing))
                                .min(1.0);
                            self.combat.fov_kick_t = SWORD_FOV_KICK_T;
                            self.combat.fov_kick_deg =
                                self.combat.fov_kick_deg.max(
                                    if self.guard.counter_swing || fin { 3.0 } else { 1.8 });
                            if self.guard.counter_swing && hit_n > 0 {
                                spawn_sword_fx(&mut self.entities.world,
                                    sword_skill_fx_plan(2, hit_pos[0],
                                        self.settings.quality),
                                    self.settings.quality);
                                self.entities.world.spawn_ring(
                                    hit_pos[0], Color::new(1.0, 0.78, 0.25, 1.0));
                            }
                        }
                        self.combat.hit_stop = self.combat.hit_stop.max(
                            if self.guard.counter_swing || fin {
                                souls_hitstop(2, false)
                            } else { souls_hitstop(1, false) });
                        if fin {
                            self.entities.world.spawn_ring(c,
                                Color::new(st.col.0, st.col.1,
                                           st.col.2, 1.0));
                        }
                        if weapon == 1 {
                            let quality = self.settings.quality;
                            let sp_mode = self.combat.melee_spear_mode;
                            spawn_melee_impact_fx(&mut self.entities.world,
                                &hit_pos[..hit_n], quality, |hp| {
                                    spear_fx_plan(SPEAR_FX_IMPACT, hp, dir, step,
                                        sp_mode, quality, 0.0)
                                });
                            let two_sp = self.combat.melee_spear_mode
                                == SPEAR_MODE_TWOHAND;
                            self.combat.trauma = (self.combat.trauma
                                + variant_mods(
                                    self.combat.melee_variant).trauma
                                + spear_impact_trauma(fin, two_sp,
                                    self.guard.rage_t > 0.0,
                                    self.guard.counter_swing))
                                .min(1.0);
                            self.combat.fov_kick_t = SWORD_FOV_KICK_T;
                            self.combat.fov_kick_deg =
                                self.combat.fov_kick_deg.max(
                                    if self.guard.counter_swing || fin { 3.0 }
                                    else if two_sp { 2.0 } else { 1.5 });
                            if (self.guard.counter_swing || fin) && hit_n > 0 {
                                spawn_sword_fx(&mut self.entities.world,
                                    spear_skill_fx_plan(2, hit_pos[0], dir,
                                        self.settings.quality),
                                    self.settings.quality);
                                self.entities.world.spawn_ring(
                                    hit_pos[0], Color::new(1.0, 0.86, 0.34, 1.0));
                            }
                        }
                    } else if weapon == 1 {
                        // whiff: retract kaku lebih lama.
                        // Dinding hanya bounce bila garis tengah
                        // poros terhalang; koridor sempit aman.
                        let reach = spear_reach(step,
                            self.combat.melee_spear_mode);
                        let tip = origin + dir * reach;
                        let wall_t = proj_wall_t(origin, tip);
                        let bounce = spear_wall_bounce(wall_t,
                                                       false);
                        self.combat.cooldown +=
                            spear_whiff_penalty(
                                self.combat.melee_spear_mode,
                                bounce);
                        if bounce {
                            let wp = origin + dir
                                * (reach * wall_t.unwrap_or(1.0));
                            spawn_sword_fx(
                                &mut self.entities.world,
                                spear_fx_plan(SPEAR_FX_WALL, wp,
                                    dir, step,
                                    self.combat.melee_spear_mode,
                                    self.settings.quality, 0.0),
                                self.settings.quality);
                            self.play_sfx(SND_PARRY, 0.45);
                            self.combat.trauma =
                                (self.combat.trauma + 0.08).min(1.0);
                        }
                    }
                }
            }
            // Rolling Cast mage: tekan Serang saat roll =
            // armed, cast cepat persis frame akhir roll;
            // tekan di jendela sesudah roll = cast langsung.
            // Cooldown orb tidak dipotong (ready mensyaratkan
            // cooldown siap, cast memasang cooldown penuh).
            if self.progress.weapon == 3 {
                let roll_locked = self.guard.parry_t > 0.0
                    || self.guard.block_recover > 0.0
                    || self.guard.block_stun_t > 0.0
                    || self.guard.twohand_t > 0.0
                    || self.guard.mage_cast_kind != MAGE_CAST_NONE;
                let roll_ready = |buf: bool| {
                    rolling_cast_ready(self.guard.mage_roll_t,
                        buf, self.combat.cooldown,
                        self.guard.stamina, self.guard.blocking,
                        self.guard.guard_break_t, aboard,
                        self.combat.atk_gate, roll_locked)
                };
                if roll_ready(self.combat.atk_buf > 0.0)
                    && self.guard.dash_t > 0.0 {
                    self.guard.mage_roll_armed = true;
                    self.combat.atk_buf = 0.0;
                } else if self.guard.dash_t <= 0.0
                    && roll_ready(self.combat.atk_buf > 0.0
                        || self.guard.mage_roll_armed) {
                    self.start_mage_orb_cast(true);
                }
            }
            if !aboard && self.progress.weapon != 2
                && (self.combat.atk_buf > 0.0 || (!self.combat.atk_gate && atk_held))
                && (attack_gate_open(self.progress.weapon,
                    self.combat.cooldown, self.guard.skill_t)
                    || (self.progress.weapon == 3
                        && self.combat.cooldown <= 0.0
                        && self.guard.mage_cast_kind
                            != MAGE_CAST_NONE
                        && mage_cast_cancel_ready(
                            self.mage_cast_progress())))
                && (!self.guard.blocking
                    || (self.progress.weapon == 1
                        && !self.guard.twohand))
                && self.guard.block_recover <= 0.0
                && self.guard.dash_t <= 0.0 && self.guard.guard_break_t <= 0.0
                && self.guard.block_stun_t <= 0.0
                && self.guard.twohand_t <= 0.0
                && !commit_locks(self.progress.weapon,
                        self.combat.slash, self.combat.slash_dur,
                        self.guard.parry_t, self.guard.block_stun_t,
                        self.guard.guard_break_t,
                        self.guard.twohand_t).attack()
                && self.guard.stamina > 0.0
                && (self.progress.weapon != 3
                    || self.guard.mage_cast_kind == MAGE_CAST_NONE
                    || mage_cast_cancel_ready(
                        self.mage_cast_progress())) {
                if self.progress.weapon == 3 {
                    // orb = cast catalyst berkomitmen; orb
                    // keluar di release (tick_mage_cast)
                    if self.guard.mage_cast_kind
                            != MAGE_CAST_NONE {
                        self.clear_mage_cast();
                    }
                    self.start_mage_orb_cast(false);
                } else {
                self.combat.atk_buf = 0.0;
                // combo pedang: langkah berikut selama jendela combo hidup;
                // tahan Serang mengalir lewat combo, jeda lama = reset
                self.guard.swing_step = match self.progress.weapon {
                    0 => combo_step_for(self.guard.combo_step,
                                        self.guard.combo_t,
                                        self.progress.level),
                    1 | 3 => combo_step_for(self.guard.combo_step,
                                        self.guard.combo_t,
                                        self.progress.level),
                    _ => 0,
                };
                let spear_mode_now = spear_mode(
                    self.guard.blocking, self.guard.twohand);
                self.combat.melee_spear_mode = spear_mode_now;
                let variant = self.current_variant(false);
                self.combat.melee_variant = variant;
                let vm = variant_mods(variant);
                self.combat.cooldown = match self.progress.weapon {
                    0 => combo_cooldown(self.guard.swing_step),
                    // Rage x0,85; poke x0,82; dua tangan x0,88
                    1 => spear_cooldown(self.guard.swing_step,
                                        self.guard.rage_t,
                                        spear_mode_now),
                    3 => mage_step_data(self.guard.swing_step).cd,
                    _ => 0.55,
                } * vm.cd;
                self.combat.slash_dur = match self.progress.weapon {
                    0 => combo_step_data(self.guard.swing_step)
                        .slash_dur,
                    1 => spear_slash_dur(self.guard.swing_step,
                                         spear_mode_now),
                    3 => 0.16 + self.guard.swing_step as f32 * 0.012,
                    _ => 0.16,
                } * (0.92 + vm.cd * 0.08);
                self.combat.slash = self.combat.slash_dur;
                self.guard.thrust = false;
                self.combat.melee_thrust = false;
                self.combat.melee_twohand =
                    self.progress.weapon <= 1 && self.guard.twohand;
                if self.progress.weapon == 1 {
                    let fin = combo_is_finisher(
                        self.guard.swing_step, self.progress.level);
                    let exhausted = self.spend_stamina(
                        spear_stamina_cost(self.guard.swing_step,
                                           fin, spear_mode_now)
                        + vm.stamina);
                    if exhausted {
                        self.combat.cooldown *=
                            EXHAUSTED_RECOVERY_MULT;
                        self.combat.atk_gate = true;
                        self.combat.atk_buf = 0.0;
                    }
                }
                if self.progress.weapon == 0 {
                    // stamina ayunan: boleh selama >0, sentuh
                    // 0 = exhausted recovery x1,45
                    let fin = combo_is_finisher(
                        self.guard.swing_step, self.progress.level);
                    let exhausted = self.spend_stamina(
                        sword_stamina_cost(self.guard.swing_step,
                                           fin, self.guard.twohand)
                        + vm.stamina);
                    if exhausted {
                        self.combat.cooldown *=
                            EXHAUSTED_RECOVERY_MULT;
                        // ayunan exhausted: Serang ditahan tidak
                        // mengalir ke ayunan berikut, lepas dulu
                        self.combat.atk_gate = true;
                        self.combat.atk_buf = 0.0;
                    }
                }
                if self.progress.weapon != 2 {
                    self.guard.combo_step = (self.guard.swing_step + 1)
                        % combo_steps(self.progress.level);
                    self.guard.combo_t = match self.progress.weapon {
                        1 => SPEAR_COMBO_WINDOW,
                        3 => MAGE_COMBO_WINDOW,
                        _ => COMBO_WINDOW,
                    };
                }
                // counter hasil parry: serangan berikutnya berbonus + emas
                self.guard.counter_swing = self.guard.counter_t > 0.0;
                if self.guard.counter_swing { self.guard.counter_t = 0.0; }
                let bonus = self.dmg_bonus()
                        + if self.guard.counter_swing { counter_damage(0) } else { 0 };
                // suara ayun per langkah: volume naik per tier,
                // finisher + langkah khusus ditambah denting skill
                // orb mage: pitch/volume per elemen dari suara
                // orb yang sama (element_orb_sound)
                // timbre per langkah combo: varian pitch
                // ladder senjata (pedang/tombak primer);
                // mage orb elemen primer + lapisan langkah
                // combo pelan mulai langkah 3 (identitas
                // elemen tidak tertutup generik lagi)
                let (atk_snd, atk_vol) = if self.progress.weapon == 3 {
                    let (s, m) = element_orb_sound(
                        self.guard.mage_element);
                    (s, mage_step_data(self.guard.swing_step)
                        .snd_vol * m)
                } else if self.progress.weapon == 1 {
                    (combo_sound(1, self.guard.swing_step),
                     spear_step_data(self.guard.swing_step).snd_vol)
                } else if self.progress.weapon == 0 {
                    (combo_sound(0, self.guard.swing_step),
                     combo_step_data(self.guard.swing_step).snd_vol)
                } else { (SND_BOW_RELEASE, 0.7) };
                self.play_sfx(atk_snd, atk_vol);
                if self.progress.weapon == 3
                    && self.guard.swing_step >= 3 {
                    self.play_sfx(combo_sound(3,
                        self.guard.swing_step),
                        0.20 + 0.03 * self.guard.swing_step as f32);
                }
                let c = self.player.hero_pos[self.player.leader] - vec2(0.0, 14.0);
                let mut dir = self.player.hero_dir[self.player.leader];
                if self.progress.weapon == 3 {
                    dir = aim_direction_mode(self.settings.cam_mode,
                        outdoor_candidates(self.world.interior.is_some(),
                        join3(&self.entities.world.ai, &self.entities.world.pos, &self.entities.world.vel)
                            .filter(|(e, _, _, _)| self.entities.world
                                .health.get_or_default(*e).hp > 0)
                            .map(|(e, _, p, v)| { let fb = self.entities
                                .world.feedback.get_or_default(e);
                                (p.0, v.0, aim_speed_factor(fb.slow, fb.root_t)) })
                            .chain(self.world.villagers.iter()
                                .filter(|v| v.state >= 5)
                                .map(|v| (v.pos, v.dir * 60.0,
                                    aim_speed_factor(v.slow, v.root_t))))),
                            c, dir,
                            380.0 * mage_step_data(
                                self.guard.swing_step).speed_mult,
                            560.0, 0.35,
                            cam_shoulder_off2(self.player.cam_yaw_s,
                                              self.settings.cam_mode));
                }
                if self.progress.weapon <= 1 {
                    // melee/tombak: kerucut hadap karakter
                    let reach = if self.progress.weapon == 0 {
                        combo_step_data(
                            self.guard.swing_step).reach
                    } else {
                        spear_reach(self.guard.swing_step,
                                    spear_mode_now)
                    } + 48.0;
                    dir = auto_aim_direction(
                        outdoor_candidates(
                            self.world.interior.is_some(),
                        join3(&self.entities.world.ai,
                              &self.entities.world.pos,
                              &self.entities.world.vel)
                            .filter(|(e, _, _, _)| self.entities
                                .world.health
                                .get_or_default(*e).hp > 0)
                            .map(|(e, _, p, v)| { let fb =
                                self.entities.world.feedback
                                    .get_or_default(e);
                                (p.0, v.0, aim_speed_factor(
                                    fb.slow, fb.root_t)) })
                            .chain(self.world.villagers.iter()
                                .filter(|v| v.state >= 5)
                                .map(|v| (v.pos, v.dir * 60.0,
                                    aim_speed_factor(v.slow,
                                                     v.root_t))))),
                        c, dir, 10000.0, reach, 0.35);
                }
                // lock-on mengarahkan serangan melee/
                // tombak/mage ke target terkunci
                if let Some(lp) = self.combat.lock_pos {
                    dir = lock_facing(c, lp, dir);
                }
                if self.progress.weapon == 3
                    || self.progress.weapon <= 1
                    || self.combat.lock_pos.is_some() {
                    self.player.hero_dir[self.player.leader] = dir;
                }
                // step-in: badan ikut melangkah ke arah serangan, lalu
                // deselerasi gerak memulihkannya (tidak membeku kaku)
                // step-in per tebasan combo, finisher melangkah paling jauh
                if self.progress.weapon == 3 {
                    self.player.vel += dir * 35.0;
                } else {
                    // Souls: step-in + damage mendarat di
                    // awal fase action (35% slash), bukan
                    // saat ancang baru mulai
                    self.combat.melee_hit_t = self.combat.slash_dur
                        * if self.progress.weapon == 1 {
                            SPEAR_HIT_FRAC } else { 0.35 };
                    self.combat.melee_dir = dir;
                    self.combat.melee_bonus = bonus;
                    self.combat.melee_weapon = self.progress.weapon;
                    self.combat.melee_step = self.guard.swing_step;
                }
                self.spawn_variant_fx(self.progress.weapon,
                                      variant, dir);
                if self.progress.weapon == 0 {
                    // anticipation gather sinkron suara ayun;
                    // trail action menyusul awal fase action.
                    spawn_sword_fx(&mut self.entities.world,
                        sword_fx_plan(SWORD_FX_ANTICIPATION, c, dir,
                            self.guard.swing_step,
                            combo_is_finisher(self.guard.swing_step,
                                              self.progress.level),
                            self.guard.twohand, false,
                            self.settings.quality,
                            self.combat.slash_dur * 0.35),
                        self.settings.quality);
                }
                if self.progress.weapon == 1 {
                    spawn_sword_fx(&mut self.entities.world,
                        spear_fx_plan(SPEAR_FX_COIL, c, dir,
                            self.guard.swing_step, spear_mode_now,
                            self.settings.quality,
                            self.combat.slash_dur * SPEAR_HIT_FRAC),
                        self.settings.quality);
                }
                // partikel jejak warna tier (menonjol, game-feel):
                // pedang sepanjang busur, tombak sepanjang garis
                // tusuk (putaran = lingkaran)

                if self.progress.weapon == 3 {
                    // semburan cast warna elemen, jumlah naik
                    // per langkah combo (pose tongkat di render3d)
                    let ec = element_col(self.guard.mage_element);
                    let col = Color::new(ec.0, ec.1, ec.2, 1.0);
                    let n = 5 + self.guard.swing_step as i32 * 2;
                    let base_ang = dir.y.atan2(dir.x);
                    for k in 0..n {
                        let a = base_ang
                            + (k as f32 - (n - 1) as f32 / 2.0) * 0.10;
                        self.entities.world.spawn_particle(
                            c + dir * 30.0,
                            vec2(a.cos(), a.sin()) * 150.0
                                + vec2(0.0, -30.0), 0.32, col);
                    }
                    if combo_is_finisher(self.guard.swing_step,
                                         self.progress.level) {
                        self.entities.world.spawn_ring(c, col);
                    }
                }
                match self.progress.weapon {
                    0 | 1 => {} // damage pending fase action

                    _ => { // kipas orb elemen: utama spawn dulu
                        // (klaim anti-shotgun), samping damage 1
                        let step = self.guard.swing_step;
                        let mst = mage_step_data(step);
                        self.guard.bow_volley_seq = self.guard
                            .bow_volley_seq.wrapping_add(1).max(1);
                        let volley = self.guard.bow_volley_seq;
                        let speed = 380.0 * mst.speed_mult;
                        let base_ang = dir.y.atan2(dir.x);
                        let main_i = mage_main_orb(step);
                        let order: Vec<u8> = std::iter::once(main_i)
                            .chain((0..mst.orbs)
                                .filter(|&i| i != main_i)).collect();
                        for i in order {
                            let a = base_ang
                                + mage_orb_angle(step, i);
                            let adir = vec2(a.cos(), a.sin());
                            self.entities.world.spawn_mage_orb(
                                proj_origin(self.player.hero_pos[
                                    self.player.leader]),
                                adir * speed,
                                mage_orb_damage(step, i,
                                    bonus - if self.guard.counter_swing
                                        { 1 } else { 0 })
                                    + if i == main_i
                                        && self.guard.counter_swing
                                        { 1 } else { 0 },
                                2.2, mst.pierce,
                                self.guard.mage_element,
                                if i == main_i { mst.burst }
                                else { 0.0 },
                                i == main_i, volley, step + 1,
                                false);
                        }
                    }
                }
                }
            }
        }
    }

    fn update_projectiles_and_enemies(&mut self, fr: &Frame) -> bool {
        let aboard = self.world.boat.aboard;
        {
            let mut died = false; // kematian frame ini: konteks basi tak menembus respawn
            // sistem proyektil: query join Shot+Position+Velocity+Life
            // x slime (Ai+Position+...), spawn partikel jejak di tengah
            // iterasi aman karena komponen proyektil disalin ke lokal
            let mut hit_snd_done = false; // satu SND_HIT per frame
            // NPC kena kipas orb frame ini: satu banner
            // ringkasan + total reputasi di akhir loop, bukan
            // banner kena pertama lalu sisanya diam
            let mut npc_fan = NpcFanSummary::default();
            for idx in 0..self.entities.world.shot.len() {
                if died { break; } // death_cleanup membersihkan shot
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
                // ludah monster (power 3): hanya kena pemain,
                // block dari depan jadi chip, dash/invuln lolos
                if shot.power == 3 {
                    let pp = self.player.hero_pos[self.player.leader];
                    let seg = ppos - prev;
                    let t = if seg.length_squared() < 1.0 { 0.0 }
                        else { ((pp - prev).dot(seg)
                            / seg.length_squared()).clamp(0.0, 1.0) };
                    if (pp - (prev + seg * t)).length() < 30.0
                        && t <= life_frac
                        && wall_t.map_or(true, |wt| t <= wt)
                        && self.progress.invuln <= 0.0
                        && !dash_invulnerable(self.guard.dash_t)
                        && self.player.jump_z[self.player.leader] < 0.55 {
                        let away = pvel.normalize_or_zero();
                        // ludah racun + cambuk Ponggo = damage sihir:
                        // Anti-Sihir memotong, Tameng tidak; block
                        // dari depan tetap chip 1 (tak menumpuk)
                        let blocked = self.guard.blocking
                            && block_covers(
                                self.player.hero_dir[self.player.leader],
                                -away);
                        let dmg = buffed_damage(shot.dmg, DmgKind::Sihir,
                            self.guard.sword_buff_t[0],
                            self.guard.sword_buff_t[1], blocked);
                        self.progress.hp -= dmg;
                        if self.progress.hp <= 0 {
                            died = true;
                            // ludah membunuh: respawn sama seperti kontak
                            self.progress.hp =
                                max_hp(self.progress.level);
                            self.player.hero_pos = [spawn_pos(),
                                spawn_pos() - vec2(42.0, 0.0)];
                            self.player.trail.clear();
                            self.player.vel = vec2(0.0, 0.0);
                            self.snap_cam_focus(spawn_pos());
                            self.snap_camera_dist();
                            self.death_cleanup();
                            self.show_banner("Tumbang! Respawn di Kampus Hikari, level/XP sesi ini tetap.".into(), 3.0, BANNER_IMPORTANT);
                        }
                        self.progress.invuln = 0.9;
                        if blocked && !died {
                            // drain/stun/guard-break sama monster;
                            // proyektil berat (dmg>=2) = brute,
                            // dua tangan lebih rapuh
                            let brute = shot.dmg >= 2;
                            let two = self.progress.weapon != 2
                                && self.guard.twohand;
                            let bh = blocked_hit(
                                self.guard.stamina, brute, two);
                            self.guard.stamina = bh.stamina;
                            self.guard.stamina_idle = 0.0;
                            self.guard.stamina_flash_t = 0.35;
                            self.guard.block_hit = true;
                            self.guard.block_brute = brute;
                            self.guard.block_stun_t =
                                self.guard.block_stun_t.max(bh.stun);
                            self.player.vel += away * bh.knock;
                            let slide = bh.knock * 0.07;
                            self.player.hero_pos[self.player.leader]
                                += away * slide;
                            if blocked_leader(
                                self.player.hero_pos[self.player.leader],
                                false) {
                                self.player.hero_pos[self.player.leader]
                                    -= away * slide;
                            }
                            self.play_sfx(SND_BLOCK, 0.9);
                            self.player.hurt_t[self.player.leader] = 0.22;
                            self.player.hurt[self.player.leader] =
                                vec2(away.x * 0.35, 0.35);
                            self.combat.hit_stop = self.combat.hit_stop
                                .max(souls_hitstop(0, brute));
                            self.combat.trauma =
                                (self.combat.trauma + 0.22).min(1.0);
                            if bh.broken {
                                self.guard.guard_break_t = GUARD_BREAK_T;
                            self.combat.slash = 0.0;
                            self.combat.melee_hit_t = 0.0;
                                self.combat.slash = 0.0;
                                self.combat.melee_hit_t = 0.0;
                                self.guard.blocking = false;
                                self.guard.block_armed = false;
                                self.guard.parry_t = 0.0;
                                self.play_sfx(SND_GUARD_BREAK, 1.0);
                                self.show_banner("GUARD BREAK! Stamina habis, guard pecah!".into(), 1.6, BANNER_NORMAL);
                            }
                        } else if !died {
                            self.play_sfx(SND_HURT, 0.8);
                            self.player.hurt_t[self.player.leader] = 0.38;
                            self.player.hurt[self.player.leader] =
                                vec2(away.x, 1.0);
                        }
                        plife = 0.0;
                    }
                }
                // penetrasi (Api/combo tier): semua target di
                // segmen terurut jarak, tiap target sekali
                // (hit[] anti dobel antar frame), berhenti
                // sesudah pierce+1 target atau di dinding/umur.
                // Tanpa penetrasi = target terawal saja, persis
                // perilaku lama. NPC di garis yang sama ikut
                // tertembus sesudah monster (urutan gabungan
                // menurut fraksi segmen).
                let mut end_pos = ppos;
                if shot.power != 3 {
                    let mut targets: Vec<(f32, u64, Option<usize>,
                                          Option<usize>)> = Vec::new();
                    for (sidx, ht) in proj_all_enemies(prev, ppos,
                        (0..self.entities.world.ai.len()).filter_map(|sidx| {
                            let e = self.entities.world.ai.entity_at(sidx);
                            (self.entities.world.health.get_or_default(e).hp > 0)
                                .then(|| (sidx,
                                    self.entities.world.pos_of(e)
                                    - vec2(0.0, 10.0)))
                        }), wall_t) {
                        if ht <= life_frac {
                            let e = self.entities.world.ai
                                .entity_at(sidx);
                            targets.push((ht, e.0, Some(sidx), None));
                        }
                    }
                    // interior: warga global bukan target (koordinat
                    // lokal bisa berimpit posisi warga luar)
                    for (vi, ht) in proj_all_enemies(prev, ppos,
                        (0..if self.world.interior.is_some() { 0 }
                            else { self.world.villagers.len() })
                        .filter_map(|vi| {
                            let v = &self.world.villagers[vi];
                            (!shot.ally || v.state >= 5)
                                .then(|| (vi, v.pos - vec2(0.0, 10.0)))
                        }), wall_t) {
                        if ht <= life_frac {
                            targets.push((ht, (1u64 << 63) | vi as u64,
                                          None, Some(vi)));
                        }
                    }
                    targets.sort_by(|x, y| x.0.partial_cmp(&y.0)
                        .unwrap_or(std::cmp::Ordering::Equal));
                    let max_hits = if shot.pierce < 0 { usize::MAX }
                        else { shot.pierce as usize + 1 };
                    let mut hits_done = shot.hit_n as usize;
                    let mut last_ht: Option<f32> = None;
                    for (ht, tid, sidx, vi) in targets {
                        if hits_done >= max_hits { break; }
                        if shot.hit[..shot.hit_n as usize]
                            .contains(&tid) { continue; }
                        // sudah kena volley ini: lewat tanpa
                        // menghabiskan penetrasi/cap. Klaim
                        // volley_fx (samping/burst/rantai) hanya
                        // memblokir orb samping, BUKAN orb utama.
                        if shot.volley != 0 {
                            let is_mage = shot.element != 0;
                            let already = match (sidx, vi) {
                                (Some(si), _) => { let fb =
                                    self.entities.world.feedback
                                        .get_or_default(self.entities
                                            .world.ai.entity_at(si));
                                    volley_blocked(fb.volley_hit,
                                        fb.volley_fx, shot.volley,
                                        shot.main, is_mage) },
                                (_, Some(vi)) => { let v =
                                    &self.world.villagers[vi];
                                    volley_blocked(v.volley_hit,
                                        v.volley_fx, shot.volley,
                                        shot.main, is_mage) },
                                _ => false,
                            };
                            if already { continue; }
                        }
                        // catat anti dobel (cap 32: penetrasi
                        // lebih dari itu berhenti, bukan dobel)
                        if let Some(idx) = pierce_cap_index(hits_done) {
                            // indeks dari hits_done lokal, bukan
                            // snapshot basi: 2 target baru dalam
                            // satu frame di cap tidak panic
                            self.entities.world.shot.with_mut(pe,
                                |sh| {
                                    sh.hit[idx] = tid;
                                    sh.hit_n = (idx + 1) as u8;
                                });
                        } else if shot.pierce < 0 {
                            // cap anti-dobel tercapai: panah
                            // berhenti di target ini, tidak
                            // terbang menembus tanpa efek
                            plife = 0.0;
                            end_pos = prev + ab * ht;
                            break;
                        }
                        hits_done += 1;
                        last_ht = Some(ht);
                        // satu target sekali per volley kipas:
                        // panah samping lain lewat tanpa damage
                        // (anti shotgun jarak dekat)
                        if let Some(sidx) = sidx {
                            let e = self.entities.world.ai
                                .entity_at(sidx);
                            {
                                let elem = shot_element(shot.element);
                                if shot.volley != 0 {
                                    // samping mage klaim volley_fx
                                    // saja: utama tetap bisa kena
                                    let fx = volley_claim_is_fx(
                                        shot.main, elem.is_some());
                                    self.entities.world.feedback
                                        .with_mut(e, |fb| {
                                            if fx {
                                                fb.volley_fx =
                                                    shot.volley;
                                            } else {
                                                fb.volley_hit =
                                                    shot.volley;
                                            }
                                        });
                                }
                                let kind = self.entities.world.monster
                                    .get_or_default(e).kind;
                                let dmg = match elem {
                                    Some(el) => {
                                        let acc = self.entities.world
                                            .feedback
                                            .get_or_default(e).weak_acc;
                                        let (dmg, acc) =
                                            mage_element_damage(
                                                shot.dmg, kind, el, acc);
                                        self.entities.world.feedback
                                            .with_mut(e, |fb|
                                                fb.weak_acc = acc);
                                        dmg
                                    }
                                    None => shot.dmg,
                                };
                                hit_enemy(&mut self.entities.world, e,
                                    dmg, pvel.normalize_or_zero(),
                                    if shot.ally { (60.0, 25.0) }
                                    else if let Some(el) = elem {
                                        mage_knockback(el)
                                    } else { (120.0, 25.0) },
                                    elem == Some(2));
                                if let Some(el) = elem {
                                    apply_element_effect(
                                        &mut self.entities.world, e, el,
                                        mage_effect_total(
                                            mage_effect_scale(kind, el),
                                            1.0), shot.twohand,
                                        shot.main);
                                    let rel = mage_relation(kind, el);
                                    if rel != 0
                                        && self.guard.rel_popup_cd <= 0.0 {
                                        self.guard.rel_popup_cd = 1.2;
                                        self.popup(format!(
                                            "{} {}!",
                                            if rel > 0 { "Lemah" }
                                            else { "Tahan" },
                                            element_name(el)));
                                    }
                                    let epos = self.entities.world
                                        .pos_of(e);
                                    // burst Lv20/30 + rantai
                                    // Petir orb utama: monster
                                    // DAN NPC di visualnya
                                    if shot.main
                                        && (shot.burst > 0.0
                                            || el == 2) {
                                        for (nvi, o) in self
                                            .mage_burst_chain(epos,
                                            el, shot.burst,
                                            shot.volley, sidx,
                                            shot.twohand,
                                            Some(e), None, None) {
                                            npc_fan.add(nvi, o);
                                        }
                                    }
                                    // Tanah: stamina guard +20;
                                    // Cahaya: fear bersih + heal 1
                                    // (cd internal 4 dtk). Orb utama
                                    // saja, sekali per volley.
                                    if shot.main && el == 3
                                        && self.guard.tanah_volley
                                            != shot.volley {
                                        self.guard.tanah_volley =
                                            shot.volley;
                                        // popup+suara gain AKTUAL
                                        // (stamina penuh = diam,
                                        // bukan "+20" bohong)
                                        let gain =
                                            tanah_stamina_gain(
                                                self.guard.stamina);
                                        self.guard.stamina += gain;
                                        // popup floor gain
                                        // aktual (19,6 = +19,
                                        // bukan +20 round)
                                        if let Some(n) =
                                            tanah_stamina_popup(gain) {
                                            self.popup(format!(
                                                "+{} stamina Tanah",
                                                n));
                                            let (snd, svol) =
                                                tanah_stamina_sound();
                                            self.play_sfx(snd, svol);
                                        }
                                    }
                                    if shot.main && el == 4 {
                                        self.progress.fear_t = 0.0;
                                        if self.guard.cahaya_heal_cd
                                            <= 0.0
                                            && self.progress.hp
                                                < max_hp(
                                                    self.progress.level) {
                                            self.progress.hp += 1;
                                            self.guard.cahaya_heal_cd =
                                                CAHAYA_HEAL_CD;
                                            self.popup(
                                                "+1 HP Cahaya".into());
                                        }
                                    }
                                } else if shot.burn && !shot.ally {
                                    self.entities.world.feedback
                                        .with_mut(e, |fb| {
                                            let (t, acc) =
                                                burn_apply(fb.burn_t,
                                                    fb.burn_acc,
                                                    BURN_TIME);
                                            fb.burn_t = t;
                                            fb.burn_acc = acc;
                                        });
                                }
                            }
                        } else if let Some(vi) = vi {
                            {
                                let vpos = self.world.villagers[vi].pos;
                                if shot.volley != 0 {
                                    // samping mage klaim volley_fx
                                    // NPC juga: utama tetap kena
                                    if volley_claim_is_fx(shot.main,
                                            shot.element != 0) {
                                        self.world.villagers[vi]
                                            .volley_fx = shot.volley;
                                    } else {
                                        self.world.villagers[vi]
                                            .volley_hit = shot.volley;
                                    }
                                }
                                let was_windup = self.world
                                    .villagers[vi].state == 6;
                                // orb utama burst/rantai: banner
                                // NPC langsung ditahan, digabung
                                // ringkasan burst/chain di bawah
                                // (satu banner per cast)
                                let burst_chain = shot.main
                                    && !shot.ally
                                    && shot_element(shot.element)
                                        .map_or(false, |el|
                                            shot.burst > 0.0
                                                || el == 2);
                                // orb mage pemain: feedback
                                // NPC digabung ringkasan frame
                                // (reputasi semua kena disebut),
                                // bukan banner kena pertama saja
                                let mage_orb = !shot.ally
                                    && shot_element(shot.element)
                                        .is_some();
                                let direct_npc =
                                    self.hurt_npc_outcome(vi,
                                        shot.dmg,
                                        pvel.normalize_or_zero(),
                                        !shot.ally,
                                        !mage_orb
                                            && !hit_snd_done
                                            && !burst_chain);
                                if mage_orb && !burst_chain {
                                    if let Some(o) = direct_npc {
                                        npc_fan.add(vi, o);
                                    }
                                }
                                if let Some(el) =
                                    shot_element(shot.element) {
                                    // NPC/bandit: burn/slow/root/
                                    // stagger seperti monster
                                    apply_npc_element(
                                        &mut self.world.villagers[vi],
                                        el, mage_effect_total(
                                            1.0, 1.0), shot.twohand,
                                        shot.main, was_windup);
                                    // burst + rantai dari NPC:
                                    // monster/NPC sekitar ikut kena
                                    if shot.main
                                        && (shot.burst > 0.0
                                            || el == 2) {
                                        let src = self.entities
                                            .world.ai.len() + vi;
                                        for (nvi, o) in self
                                            .mage_burst_chain(vpos,
                                            el, shot.burst,
                                            shot.volley, src,
                                            shot.twohand,
                                            None, Some(vi),
                                            direct_npc
                                                .map(|o| (vi, o))) {
                                            npc_fan.add(nvi, o);
                                        }
                                    }
                                    // efek sisi pemain (stamina
                                    // Tanah/heal+fear Cahaya) hanya
                                    // dari kena monster: NPC abadi
                                    // tidak boleh jadi ladang farm.
                                } else if shot.burn && !shot.ally {
                                    let v = &mut self.world.villagers[vi];
                                    let (t, acc) = burn_apply(
                                        v.burn_t, v.burn_acc,
                                        BURN_TIME);
                                    v.burn_t = t; v.burn_acc = acc;
                                }
                                // Air mendorong warga lebih jauh
                                // (rooted tidak digeser)
                                if shot_element(shot.element)
                                    == Some(1)
                                    && npc_air_push_allowed(
                                        self.world.villagers[vi]
                                            .root_t) {
                                    let dir = pvel.normalize_or_zero();
                                    let old = self.world.villagers[vi].pos;
                                    let np = old + dir * 22.0;
                                    if !blocked(np) {
                                        self.world.villagers[vi].pos = np;
                                    }
                                }
                            }
                        }
                        if !shot.ally {
                            if !hit_snd_done {
                                hit_snd_done = true;
                                self.play_sfx(SND_HIT, 0.7);
                            }
                            self.combat.hit_stop =
                                self.combat.hit_stop.max(
                                    if shot.power == 2 { 0.09 }
                                    else if shot.power == 1
                                        || shot.power == 4 { 0.07 }
                                    else if shot.power == 7
                                        && shot.main { 0.07 }
                                    else if shot.magic { 0.06 }
                                    else { 0.04 });
                        }
                    }
                    if hits_done >= max_hits {
                        plife = 0.0;
                        if let Some(ht) = last_ht {
                            end_pos = prev + ab * ht;
                        }
                    } else if plife <= 0.0 && end_pos != ppos {
                        // berhenti di cap penetrasi (di atas)
                    } else if let Some(wt) = wall_t
                        .filter(|&wt| wt <= life_frac) {
                        plife = 0.0; // mati di muka dinding
                        end_pos = prev + ab * wt;
                    } else if plife <= 0.0 {
                        end_pos = prev + ab * life_frac.clamp(0.0, 1.0);
                    }
                } else if plife <= 0.0 {
                    end_pos = prev + ab * life_frac.clamp(0.0, 1.0);
                }
                self.entities.world.pos.with_mut(pe, |v| v.0 = end_pos);
                self.entities.world.life.with_mut(pe, |v| v.0 = plife);
                if shot.magic && (fr.time * 30.0) as i32 % 2 == 0 {
                    let col = match shot_element(shot.element) {
                        Some(el) => { let c = element_col(el);
                            Color::new(c.0, c.1, c.2, 1.0) }
                        None => PURPLE,
                    };
                    self.entities.world.spawn_particle(end_pos, vec2(0.0, -20.0), 0.3, col);
                }
                if shot.power > 0
                    && (fr.time * 30.0) as i32 % 2 == 0 {
                    // jejak 30 Hz warna tier; utama (power 6)
                    // lebih terang dari samping (power 5)
                    let col = if shot.power == 2 {
                        Color::new(0.91, 0.71, 0.30, 1.0)
                    } else if shot.power == 3 {
                        Color::new(0.45, 0.95, 0.40, 1.0)
                    } else if shot.power == 4 {
                        Color::new(1.0, 0.50, 0.20, 1.0)
                    } else if shot.power == 7 {
                        let c = element_col(
                            shot_element(shot.element).unwrap_or(2));
                        Color::new(c.0, c.1, c.2, 1.0)
                    } else if shot.tier > 0 {
                        let c = bow_step_data(shot.tier - 1).col;
                        let m = if shot.power == 6 { 1.25 } else { 0.8 };
                        Color::new(c.0 * m, c.1 * m, c.2 * m, 1.0)
                    } else { Color::new(0.55, 0.90, 1.0, 1.0) };
                    self.entities.world.spawn_particle(
                        end_pos, vec2(0.0, -12.0), 0.28, col);
                }
            }
            // satu banner ringkasan NPC kipas orb frame ini
            // (suara hit frame ini sudah bunyi di loop di atas)
            if let Some(text) = npc_fan.banner() {
                self.show_banner(text, 2.0, BANNER_NORMAL);
            }
            // proyektil habis umur/kena: despawn semua komponennya,
            // urutan yang selamat dipertahankan
            let dead_projs: Vec<Entity> = join2(&self.entities.world.shot, &self.entities.world.life)
                .filter(|(_, _, l)| l.0 <= 0.0).map(|(e, _, _)| e).collect();
            for e in dead_projs { self.entities.world.despawn(e); }

            // monster mati -> XP + drop (koin/bahan/inti) + popup;
            // naik level memulihkan separuh HP maks (grinding loop)
            let dead_list: Vec<(Entity, Vec2, Monster)> =
                self.entities.world.health.iter()
                    .filter(|(_, h)| h.hp <= 0)
                    .map(|(e, _)| (e, self.entities.world.pos_of(e),
                        self.entities.world.monster.get_or_default(e)))
                    .collect();
            let dead = dead_list.len() as i32;
            if dead > 0 {
                self.play_sfx(SND_DEATH, 0.8);
                self.progress.kills += dead;
                let mut xp_gain = 0;
                for (e, pos, mon) in &dead_list {
                    let col = if mon.elite || matches!(mon.kind, MON_BOSS | MON_PONGGO) {
                        Color::new(0.91, 0.71, 0.30, 1.0)
                    } else { LIME };
                    for i in 0..12 {
                        let ang = i as f32 * 0.52;
                        self.entities.world.spawn_particle(
                            *pos - vec2(0.0, 10.0),
                            vec2(ang.cos(), ang.sin()) * 140.0, 0.5, col);
                    }
                    let roll = rand::gen_range(0u32, 10000);
                    let (koin, bahan, inti) =
                        monster_drop(mon.kind, mon.lvl, mon.elite, roll);
                    let xp = monster_xp(mon.kind, mon.lvl, mon.elite);
                    xp_gain += xp;
                    self.progress.koin =
                        (self.progress.koin + koin).min(KOIN_MAKS);
                    self.progress.bahan += bahan;
                    self.progress.inti += inti;
                    self.popup(format!("{} Lv{} +{} XP +{} koin{}",
                        monster_spec(mon.kind).name, mon.lvl, xp, koin,
                        if inti > 0 {
                            format!(" +{} INTI", inti)
                        } else { String::new() }));
                    if mon.kind == MON_BOSS {
                        self.progress.boss_cd = 180.0; // respawn 3 mnt
                        self.progress.golem_kills += 1;
                        self.show_banner( "GOLEM PUNCAK TUMBANG! Inti +3, koin besar!".into(), 3.4, BANNER_IMPORTANT);
                    }
                    if mon.kind == MON_PONGGO {
                        self.progress.ponggo_cd = 600.0; // respawn 10 mnt
                        self.progress.ponggo_kills += 1;
                        self.progress.fear_t = 0.0;
                        self.show_banner( "PONGGO TUMBANG! Inti +5. Peti hadiah kedua desa Ponggo kini terbuka!".into(), 3.6, BANNER_IMPORTANT);
                        self.play_sfx(SND_JINGLE_WIN, 1.0);
                    }
                    if mon.kind == MON_BOSS {
                        self.play_sfx(SND_JINGLE_WIN, 1.0);
                    }
                    self.entities.world.despawn(*e);
                }
                let old_level = self.progress.level;
                let (lvl, xp, up) = gain_xp(self.progress.level,
                    self.progress.xp, xp_gain);
                self.progress.level = lvl;
                self.progress.xp = xp;
                if up {
                    self.progress.hp = (self.progress.hp
                        + max_hp(lvl) / 2).min(max_hp(lvl));
                    self.play_sfx(SND_LEVELUP, 0.95);
                    // tier dibandingkan sebelum vs sesudah:
                    // lompat multi-level tetap mengumumkan
                    // combo + skill mage yang terlewati
                    self.show_banner(level_up_banner(old_level, lvl,
                        self.progress.weapon,
                        self.guard.mage_element,
                        self.progress.weapon_up
                            [self.progress.weapon]),
                        3.6, BANNER_LEVELUP);
                    let pp = self.player.hero_pos[self.player.leader];
                    self.entities.world.spawn_ring(
                        pp - vec2(0.0, 16.0),
                        Color::new(0.91, 0.71, 0.30, 1.0));
                }
                if let Some(q) = self.progress.quest {
                    let q2 = quest_on_kills(q, dead);
                    if q2.stage == QUEST_READY && q.stage != QUEST_READY {
                        self.show_banner( "Quest monster selesai! Kembali ke pemberi quest.".into(), 3.0, BANNER_IMPORTANT);
                    }
                    self.progress.quest = Some(q2);
                }
                if up || dead_list.iter().any(|(_, _, m)|
                    matches!(m.kind, MON_BOSS | MON_PONGGO)) {
                    self.autosave(); // momen penting langsung tersimpan
                }
                self.combat.hit_stop = self.combat.hit_stop.max(0.09);
                self.combat.trauma = (self.combat.trauma + 0.25).min(1.0);
                // masak otomatis dari bahan buruan saat HP kurang
                if self.progress.bahan >= 3
                    && self.progress.hp < max_hp(self.progress.level)
                    && auto_cook_ok(self.progress.quest.as_ref(),
                        self.progress.bahan, self.progress.ikan).0 {
                    self.play_sfx(SND_COOK, 0.8);
                    self.progress.bahan -= 3;
                    self.progress.hp = (self.progress.hp + 3)
                        .min(max_hp(self.progress.level));
                    if !up {
                        self.show_banner( "Memasak hasil buruan: +3 HP.".into(), 2.2, BANNER_NORMAL);
                    }
                }
            }
            // popup drop/XP meluruh
            for (_, t) in self.progress.popups.iter_mut() { *t -= fr.dt; }
            self.progress.popups.retain(|(_, t)| *t > 0.0);
            self.progress.boss_cd = (self.progress.boss_cd - fr.dt).max(0.0);
            self.progress.ponggo_cd =
                (self.progress.ponggo_cd - fr.dt).max(0.0);
            // boss puncak: muncul di POI Puncak Vista saat pemain
            // dekat (respawn 3 menit sesudah tumbang)
            if self.world.interior.is_none() && !aboard
                && self.progress.boss_cd <= 0.0
                && !self.entities.world.monster.iter()
                    .any(|(_, m)| m.kind == MON_BOSS) {
                let leader = self.player.hero_pos[self.player.leader];
                if let Some(poi) = self.world.pois.iter()
                    .find(|q| q.kind == POI_SUMMIT) {
                    let bp = vec2(poi.tile.0 as f32 * T + 16.0,
                                  poi.tile.1 as f32 * T + 16.0);
                    if (bp - leader).length() < 26.0 * T
                        && !blocked(bp) {
                        let lvl = zone_level(bp.length() / T,
                            BI_PUNCAK as usize, ground_y(bp)) + 3;
                        let e = self.entities.world.spawn_monster(bp,
                            monster_hp(MON_BOSS, lvl, false),
                            0.0, MON_BOSS, lvl, false);
                        self.entities.world.ai.with_mut(e, |a| {
                            a.state = SlimeState::Alert;
                        });
                        self.show_banner( "GOLEM PUNCAK bangkit! Kalahkan untuk inti +3!".into(), 3.4, BANNER_IMPORTANT);
                        self.play_sfx(SND_THUNDER, 0.8);
                    }
                }
            }
            // boss PONGGO (kuyang Gorontalo): hanya malam dan
            // hanya di dua desa Ponggo (ponggo_villages, ditandai
            // ungu di peta; peti hadiahnya terkunci sampai ia
            // tumbang). Respawn 10 menit (tersimpan di save).
            if self.world.interior.is_none() && !aboard
                && self.progress.ponggo_cd <= 0.0
                && phase_of(self.world.clock) == Phase::Night
                && !self.entities.world.monster.iter()
                    .any(|(_, m)| m.kind == MON_PONGGO) {
                let leader = self.player.hero_pos[self.player.leader];
                let village = with_world(|w| {
                    ponggo_villages(w).into_iter().find(|&v| {
                        let (nx, ny, r) = w.nodes[v];
                        (vec2(nx as f32 * T, ny as f32 * T) - leader)
                            .length() < (r + 18) as f32 * T
                    }).map(|v| (v, w.nodes[v]))
                });
                if let Some((v, (nx, ny, _))) = village {
                    let center = vec2(nx as f32 * T, ny as f32 * T);
                    let away = (leader - center).normalize_or_zero();
                    let away = if away == Vec2::ZERO {
                        vec2(1.0, 0.0) } else { away };
                    // lahir 11 m ke arah pusat desa: terlihat
                    // (< AGGRO_R 440) dan arena menjangkau desa;
                    // kandidat diputar bila titiknya di dalam
                    // rumah/air (terbang, tapi tidak menembus atap)
                    let base_ang = (-away).y.atan2((-away).x);
                    // semua kandidat terhalang: tunda spawn
                    // frame ini (cd utuh, coba lagi pemain
                    // bergerak selangkah), bukan lahir di rumah
                    let bp_opt = [0.0f32, 0.7, -0.7, 1.4, -1.4,
                        2.2, -2.2].iter().map(|da| {
                            let a = base_ang + da;
                            leader + vec2(a.cos(), a.sin()) * 11.0 * T
                        }).find(|&c| !blocked(c));
                    if let Some(bp) = bp_opt {
                    let bi = biome((leader.x / T) as i32,
                                   (leader.y / T) as i32);
                    let lvl = (zone_level(leader.length() / T, bi,
                        ground_y(leader)) + 4).min(18);
                    let e = self.entities.world.spawn_monster(bp,
                        monster_hp(MON_PONGGO, lvl, false),
                        0.0, MON_PONGGO, lvl, false);
                    self.entities.world.ai.with_mut(e, |a| {
                        a.state = SlimeState::Alert;
                        a.home = bp; // arena: titik bangkit
                    });
                    self.show_banner(format!(
                        "PONGGO muncul di Desa {}! Ia menghilang saat fajar!",
                        village_name(v)), 3.6, BANNER_IMPORTANT);
                    self.companion.callout =
                        "Itu Ponggo! Jaga jarak, dash saat ia menukik!".into();
                    self.companion.callout_t = 2.4;
                    self.play_sfx(SND_THUNDER, 0.7);
                    }
                }
            }
            // spawn monster zona: jenis dari biome tile spawn,
            // level dari jarak/elevasi; cap 6, respawn timer 1,6 dtk
            // (farming di tempat tetap jalan tapi tidak banjir).
            // Tidak spawn di desa/kampus: permukiman aman.
            let ring = (fr.view_w / 2.0 + 60.0).max(460.0);
            self.entities.spawn_timer -= fr.dt;
            if self.entities.spawn_timer <= 0.0
                && self.entities.world.ai.len() < 6
                && self.world.interior.is_none() && !aboard {
                self.entities.spawn_timer = 1.6;
                let a = rand::gen_range(0.0, std::f32::consts::TAU);
                let pos = self.player.hero_pos[self.player.leader]
                    + vec2(a.cos(), a.sin())
                    * rand::gen_range(ring, ring + 160.0);
                let (tx, ty) = ((pos.x / T).floor() as i32,
                                (pos.y / T).floor() as i32);
                let bi = biome(tx, ty);
                if !blocked(pos) && bi != BI_DESA as usize
                    && bi != BI_KAMPUS as usize
                    && with_world(|w| w.is_reachable(tx, ty)) {
                    let lvl = zone_level(pos.length() / T, bi,
                                         ground_y(pos));
                    let roll = rand::gen_range(0u32, 10000);
                    let kind = monster_for_biome(bi, roll);
                    let elite = elite_roll(roll, lvl);
                    // hyena berburu berkelompok: +2 kawan
                    let pack = if kind == MON_HYENA { 3 } else { 1 };
                    for i in 0..pack {
                        if self.entities.world.ai.len() >= 6 { break; }
                        let p2 = pos + vec2(i as f32 * 46.0,
                                            (i % 2) as f32 * 38.0);
                        if blocked(p2) { continue; }
                        let e = self.entities.world.spawn_monster(p2,
                            monster_hp(kind, lvl, elite && i == 0),
                            flank_slot_angle(self.entities.world.ai.len()), kind, lvl,
                            elite && i == 0);
                        self.entities.world.ai.with_mut(e, |a| {
                            a.hop = rand::gen_range(0.2, 1.0);
                            a.atk_cd = rand::gen_range(0.3, 0.9);
                        });
                        if elite && i == 0 {
                            self.popup(format!(
                                "ELITE {} Lv{} di dekat sini!",
                                monster_spec(kind).name, lvl));
                        }
                    }
                }
            }
            // AI monster (gamedev-game-ai FSM): Wander -> Alert (telegraph "!") ->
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
                    let mon = w.monster.get_or_default(e);
                    if monster_spec(mon.kind).ranged { continue; }
                    let dist = (self.player.hero_pos[self.player.leader] - pos).length();
                    let speed = if a.state == SlimeState::Lunge {
                        w.vel.get_or_default(e).0.length()
                    } else { monster_lunge_speed(mon.kind, mon.lvl) };
                    let Some(eta) = parry_cue_eta(a.state, a.state_t, dist,
                                                  mon.kind, speed) else { continue };
                    let fb0 = w.feedback.get_or_default(e);
                    let eta = slow_eta(eta, fb0.slow,
                                       fb0.root_t);
                    let on_screen = cam_on_screen_mode(pos,
                        if cam_is_tps(self.settings.cam_mode) {
                            self.player.hero_pos[self.player.leader]
                        } else {
                            self.player.cam
                                + vec2(fr.view_w, VIEW_H) / 2.0
                        },
                        self.player.cam_yaw_s,
                        self.player.cam_pitch_eff,
                        self.player.cam_dist_s, cam_view_w(fr.aspect),
                        self.settings.cam_mode);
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
                    self.play_sfx(cue_sound_index(self.entities.world.brute.get_or_default(e).0, step), vol);
                }
            }
            // token serangan kawanan: ancang bersamaan dibatasi
            // (attack_token_available), dihitung ulang tiap frame
            let pack_n = self.entities.world.ai.len();
            let mut windup_count = self.entities.world.ai.iter()
                .filter(|(_, a)| a.state == SlimeState::Windup)
                .count();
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
                let mon = w.monster.get_or_default(e);
                let spec = monster_spec(mon.kind);
                let brain = monster_brain(mon.kind, mon.lvl, mon.elite);
                let mut fb = w.feedback.get_or_default(e);
                fb.flash = (fb.flash - fr.dt).max(0.0);
                fb.slow = slow_tick(fb.slow, fr.dt);
                fb.root_t = slow_step(fb.root_t, fr.dt);
                fb.root_immune_t = slow_step(fb.root_immune_t, fr.dt);
                fb.root_chain_t = slow_step(fb.root_chain_t, fr.dt);
                // burn panah api: 1 dmg/0,8 dtk, api visual
                // tiap tick; kematian disapu dead sweep frame
                // berikut (drop/XP sama seperti kill biasa)
                if health.hp > 0
                    && (fb.burn_t > 0.0 || fb.ember_t > 0.0) {
                    // burn panah + bara mage: timer terpisah,
                    // damage tick keduanya dijumlah frame ini
                    let mut dmg = 0;
                    if fb.burn_t > 0.0 {
                        let (bt, acc, d) = burn_step(fb.burn_t,
                            fb.burn_acc, fr.dt, BURN_TICK);
                        fb.burn_t = bt; fb.burn_acc = acc; dmg += d;
                    }
                    if fb.ember_t > 0.0 {
                        let (bt, acc, d) = burn_step(fb.ember_t,
                            fb.ember_acc, fr.dt, MAGE_BURN_TICK);
                        fb.ember_t = bt; fb.ember_acc = acc; dmg += d;
                    }
                    if dmg > 0 {
                        health.hp -= dmg;
                        fb.flash = fb.flash.max(0.12);
                        self.entities.world.spawn_particle(
                            pos - vec2(0.0, 18.0),
                            vec2(0.0, -70.0), 0.35,
                            Color::new(1.0, 0.50, 0.20, 1.0));
                        if a.state == SlimeState::Wander
                            || a.state == SlimeState::Alert {
                            a.state = SlimeState::Chase;
                            a.state_t = 0.0;
                            a.search_t = brain.search;
                            // last_known persis HANYA bila
                            // terlihat (blok seen di bawah
                            // me-refresh); burn di balik
                            // dinding tidak mahatahu
                        }
                    }
                }
                if health.hp <= 0 {
                    // mati oleh burn: tulis balik + lewati AI
                    // frame ini (mayat tidak bergerak/menyerang);
                    // sapuan kematian frame berikut memberi XP/drop
                    let w = &mut self.entities.world;
                    w.health.with_mut(e, |v| *v = health);
                    w.feedback.with_mut(e, |v| *v = fb);
                    continue;
                }
                // root Tanah = diam total + momentum dinolkan
                // (sdt 0 membekukan decay, tanpa ini terjangan
                // lama meluncur lagi begitu root habis)
                if fb.root_t > 0.0 { vel = Vec2::ZERO; }
                let sdt = if fb.root_t > 0.0 { 0.0 }
                    else { fr.dt * slow_factor(fb.slow) };
                a.atk_cd = (a.atk_cd - sdt).max(0.0);
                fb.cue_mark_t = (fb.cue_mark_t - fr.dt).max(0.0);
                fb.warn_cd = (fb.warn_cd - fr.dt).max(0.0);
                a.state_t += sdt;
                // state sebelum transisi frame ini: terjangan yang
                // mendarat + berubah Recover dalam frame yang sama
                // tetap bisa di-parry (cek segmen di bawah)
                let was_lunge = a.state == SlimeState::Lunge;
                let leader_pos =
                    self.player.hero_pos[self.player.leader];
                let to_player = leader_pos - pos;
                let dist = to_player.length();
                // persepsi tidak mahatahu: terlihat hanya
                // radius aggro + garis pandang bebas; hilang
                // dari pandangan = cari posisi terakhir
                // terlihat sebentar, bukan kejar posisi live
                let seen = monster_seen(dist,
                    dist < AGGRO_R && shot_blocked(pos,
                        leader_pos - vec2(0.0, 10.0)));
                if seen {
                    a.last_known = leader_pos;
                    a.search_t = brain.search;
                }
                let mut next = slime_transition(a.state, a.state_t, dist, a.atk_cd <= 0.0, windup_time(mon.kind), windup_range(mon.kind), brain.react);
                match (a.state, next) {
                    (SlimeState::Wander, SlimeState::Alert)
                        if !seen => next = SlimeState::Wander,
                    (SlimeState::Alert, SlimeState::Chase)
                        if !seen => {
                            next = if a.state_t > 1.2 {
                                SlimeState::Wander
                            } else { SlimeState::Alert };
                        }
                    (SlimeState::Chase, SlimeState::Windup)
                        if !seen || !attack_token_available(
                            windup_count, pack_n) => {
                            // belum terlihat / token ancang
                            // kawanan habis: tetap mengelilingi
                            // slot flank, coba lagi bergilir
                            next = SlimeState::Chase;
                            // spesies retreat tidak diisi atk_cd
                            // oleh penolakan token: cd itu gerbang
                            // hit-and-run "baru menyerang"
                            if seen && brain.retreat_hp == 0.0 {
                                a.atk_cd = a.atk_cd.max(
                                    0.18 + idx as f32 * 0.07);
                            }
                        }
                    _ => {}
                }
                if a.state == SlimeState::Chase && !seen {
                    let (t, give_up) = monster_search_step(
                        a.search_t, sdt,
                        (a.last_known - pos).length(), false);
                    a.search_t = t;
                    if give_up {
                        next = SlimeState::Wander;
                    } else if next == SlimeState::Wander {
                        // leash lewat tapi ingatan masih ada:
                        // selesaikan pencarian singkat dulu
                        next = SlimeState::Chase;
                    }
                }
                if next != a.state {
                    match next {
                        SlimeState::Alert => {
                            vel *= 0.2;
                            // suara monster per keluarga, spasial,
                            // cooldown global anti-spam kawanan
                            if self.settings.mon_voice_cd <= 0.0 {
                                self.settings.mon_voice_cd = 0.9;
                                self.play_sfx_at(
                                    mon_voice_index(mon.kind), 0.8,
                                    pos - self.player
                                        .hero_pos[self.player.leader]);
                            }
                            // seruan pendamping: musuh datang dari belakang/
                            // luar layar (dithrottle supaya tidak spam)
                            let behind = to_player.normalize_or_zero()
                                .dot(self.player.hero_dir[self.player.leader]) < -0.15;
                            let off_screen = !cam_on_screen_mode(pos,
                                if cam_is_tps(self.settings.cam_mode) {
                                    self.player.hero_pos[self.player.leader]
                                } else {
                                    self.player.cam
                                        + vec2(fr.view_w, VIEW_H) / 2.0
                                },
                                self.player.cam_yaw_s,
                                self.player.cam_pitch_eff,
                                self.player.cam_dist_s, cam_view_w(fr.aspect),
                                self.settings.cam_mode);
                            if self.companion.callout_cd <= 0.0 && (behind || off_screen) {
                                self.companion.callout = if behind { "Di belakangmu!".into() }
                                    else { "Awas, musuh mendekat!".into() };
                                self.companion.callout_t = 1.7;
                                self.companion.callout_cd = 4.5;
                            }
                        }
                        SlimeState::Windup => {
                            // prediksi gerak per karakter/level:
                            // slime ke posisi sekarang, serigala/
                            // Ponggo memimpin arah lari pemain
                            a.lunge_target = self.player
                                .hero_pos[self.player.leader]
                                + self.player.vel * brain.predict;
                            fb.cue_done = false; // serangan baru, penanda baru
                            windup_count += 1;
                        }
                        SlimeState::Lunge => {
                            windup_count =
                                windup_count.saturating_sub(1);
                            if spec.ranged {
                                // ludah proyektil ke posisi ancang;
                                // bisa dihindari/dash/block, bukan parry
                                let d = (a.lunge_target - pos)
                                    .normalize_or_zero();
                                self.entities.world.spawn_proj(
                                    pos - vec2(0.0, 14.0), d * 300.0,
                                    monster_dmg(mon.kind, mon.lvl,
                                                mon.elite),
                                    true, 1.3, false, 3);
                                self.play_sfx(SND_ORB, 0.55);
                                vel = vec2(0.0, 0.0);
                                a.atk_cd = 1.9 * brain.recover;
                            } else {
                                let d = (a.lunge_target - pos)
                                    .normalize_or_zero();
                                vel = d * monster_lunge_speed(
                                    mon.kind, mon.lvl);
                                a.atk_cd = 1.4 * brain.recover;
                            }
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
                // kemampuan boss PONGGO (game-ai: siklus fase,
                // telegraph banner/cincin, counterplay dash/block):
                // jeritan takut -> cambuk usus -> panggil kelelawar;
                // enrage HP<30%: siklus + gerak lebih cepat.
                if mon.kind == MON_PONGGO {
                    let enrage = health.hp * 10 <= health.max_hp * 3;
                    a.ability_t -= sdt;
                    if a.ability_t <= 0.0
                        && matches!(a.state, SlimeState::Chase
                                    | SlimeState::Alert)
                        && seen && dist < 560.0 {
                        a.ability_t = if enrage { 4.5 } else { 6.5 };
                        match a.phase % 3 {
                            0 => { // jeritan: slow takut radius
                                self.entities.world.spawn_ring(
                                    pos - vec2(0.0, 20.0),
                                    Color::new(0.85, 0.35, 0.95, 1.0));
                                self.play_sfx(SND_PONGGO_SHRIEK, 0.95);
                                if dist < 340.0
                                    && !dash_invulnerable(self.guard.dash_t) {
                                    self.progress.fear_t = fear_duration(
                                        self.guard.blocking,
                                        self.guard.sword_buff_t[1]);
                                    self.show_banner( "Jeritan Ponggo! Gerakmu melambat ketakutan!".into(), 1.8, BANNER_NORMAL);
                                }
                            }
                            1 => { // cambuk usus: proyektil cepat
                                let d = to_player.normalize_or_zero();
                                self.entities.world.spawn_proj(
                                    pos - vec2(0.0, 16.0), d * 360.0,
                                    monster_dmg(mon.kind, mon.lvl,
                                                mon.elite),
                                    true, 1.1, false, 3);
                                self.play_sfx(SND_SPEAR, 0.8);
                            }
                            _ => { // panggil 2 kelelawar (maks 2 hidup)
                                let bats = self.entities.world
                                    .monster.iter()
                                    .filter(|(_, m)| m.kind == MON_BAT)
                                    .count();
                                if bats < 2 {
                                    for k in 0..(2 - bats) {
                                        let bp = pos + vec2(
                                            (k as f32 - 0.5) * 90.0,
                                            -40.0);
                                        self.entities.world
                                            .spawn_monster(bp,
                                                monster_hp(MON_BAT,
                                                    mon.lvl, false),
                                                flank_slot_angle(
                                                    self.entities
                                                        .world.ai
                                                        .len()),
                                                MON_BAT,
                                                mon.lvl, false);
                                    }
                                    self.companion.callout =
                                        "Ponggo memanggil kelelawar!".into();
                                    self.companion.callout_t = 1.8;
                                }
                            }
                        }
                        a.phase = a.phase.wrapping_add(1);
                    }
                    if enrage && a.state == SlimeState::Chase {
                        vel *= 1.0 + sdt * 0.9; // enrage mengejar
                    }
                }
                a.hop -= sdt;
                match a.state {
                    SlimeState::Wander => {
                        if a.hop <= 0.0 {
                            a.hop = rand::gen_range(1.0, 1.5);
                            let ang = rand::gen_range(0.0, std::f32::consts::TAU);
                            // bias lembut: terlihat 0,45,
                            // terdengar dekat (<620) 0,2 supaya
                            // pertemuan tetap terjadi; pencarian
                            // sesudah aggro tetap posisi terakhir
                            // terlihat, bukan bias ini. Jauh dari
                            // rumah -> bias pulang
                            let home_w = if (a.home - pos).length() > 190.0 { 0.9 } else { 0.0 };
                            let dir = (vec2(ang.cos(), ang.sin())
                                + to_player.normalize_or_zero()
                                    * if seen { 0.45 }
                                      else if dist < 620.0 { 0.2 }
                                      else { 0.0 }
                                + (a.home - pos).normalize_or_zero() * home_w)
                                .normalize_or_zero();
                            vel = steer_avoid(pos, dir) * slime_wander_speed();
                        }
                        vel *= (-sdt * 3.2).exp();
                    }
                    SlimeState::Alert | SlimeState::Windup | SlimeState::Recover => {
                        vel *= (-sdt * 6.0).exp(); // berhenti: telegraph terbaca
                    }
                    SlimeState::Chase => {
                        if a.hop <= 0.0 {
                            a.hop = if low_hp { 0.38 } else if matches!(mon.kind, MON_WOLF | MON_HYENA | MON_BAT) { 0.34 } else { 0.5 };
                            // flank: slot sudut+radius beda per
                            // indeks di keliling pemain; tidak
                            // terlihat = ke titik terakhir
                            // terlihat, bukan posisi live
                            let flank_pt = if seen {
                                flank_point(leader_pos, pos,
                                    a.flank, idx,
                                    windup_range(mon.kind))
                            } else { a.last_known };
                            let mut dir = (flank_pt - pos).normalize_or_zero();
                            for i in 0..sn { // separation steering
                                if i == idx { continue; }
                                let away = pos - spos[i];
                                let d = away.length();
                                if d > 0.1 && d < 62.0 {
                                    dir += away / d * (62.0 - d) / 62.0 * 0.8;
                                }
                            }
                            // otak per karakter: kite jarak
                            // (ular/ubur), strafe menyamping
                            // (kepiting/kelelawar/kawanan),
                            // hit-and-run HP rendah (hyena dll).
                            // Tidak terlihat: tetap ke titik
                            // terakhir, tanpa kite/mundur palsu.
                            if seen {
                                let hp_frac = health.hp as f32
                                    / health.max_hp.max(1) as f32;
                                let (d2, evading) =
                                    monster_chase_dir(brain, pos,
                                        leader_pos, dist, hp_frac,
                                        idx, a.state_t * 2.2,
                                        a.atk_cd <= 0.0);
                                // separation tetap ikut arah otak
                                let sep = dir - (flank_pt - pos)
                                    .normalize_or_zero();
                                let sep = if sep.length() > 0.6 {
                                    sep.normalize_or_zero() * 0.6
                                } else { sep };
                                dir = (d2 + sep).normalize_or_zero();
                                // flank kawanan tetap menyebar,
                                // kecuali saat mundur/kite
                                if brain.pack && !evading {
                                    dir = (dir + (flank_pt - pos)
                                        .normalize_or_zero() * 0.7)
                                        .normalize_or_zero();
                                }
                            }
                            vel = steer_avoid(pos, dir.normalize_or_zero())
                                * monster_chase_speed(mon.kind, mon.lvl);
                        }
                        vel *= (-sdt * 3.2).exp();
                    }
                    SlimeState::Lunge => {
                        if spec.ranged {
                            a.state = SlimeState::Recover;
                            a.state_t = 0.0;
                        }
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
                if !matches!(mon.kind, MON_BAT | MON_PONGGO) && blocked(pos) {
                    pos.x = old.x; vel.x = 0.0;
                }
                pos.y += vel.y * sdt;
                if !matches!(mon.kind, MON_BAT | MON_PONGGO) && blocked(pos) {
                    pos.y = old.y; vel.y = 0.0;
                }
                // arena Ponggo: tidak keluar 30 m dari titik
                // bangkit (dinding lunak, pemain bisa kabur keluar)
                if mon.kind == MON_PONGGO {
                    let from_home = pos - a.home;
                    if from_home.length() > 30.0 * T {
                        pos = a.home + from_home.normalize_or_zero()
                            * 30.0 * T;
                    }
                }
                // peringatan bahaya kontak: musuh aggro mendekat tanpa
                // menerjang dan damage kontak sebentar lagi kena. Ketuk
                // rendah lembut, throttle per musuh 1,2 dtk + global 0,45
                // dtk supaya pengejaran tidak jadi bunyi terus-menerus.
                // Jendela parry terbuka = tidak perlu diperingatkan.
                if self.combat.contact_cue_cd <= 0.0 && fb.warn_cd <= 0.0 && self.guard.parry_t <= 0.0 {
                    let to_p = self.player.hero_pos[self.player.leader] - pos;
                    let d = to_p.length();
                    let closing = if d > 0.1 {
                        closing_speed(vel, fb.slow, fb.root_t,
                            self.player.vel, to_p / d)
                    } else { 0.0 };
                    if contact_cue_due(a.state, d, closing, self.progress.invuln) {
                        self.play_sfx(SND_CONTACT, 0.6);
                        fb.warn_cd = 1.2;
                        self.combat.contact_cue_cd = 0.45;
                    }
                }
                // PARRY berhasil: serangan mendarat di dalam jendela tangkis.
                // Damage batal, slow-mo singkat (hit-stop tier besar), kilat +
                // cincin percikan, musuh stagger lama, counter terbuka.
                if self.player.jump_z[self.player.leader] < 0.55
                    && parry_catches_frame(was_lunge, self.guard.parry_t, old, pos,
                    self.player.hero_pos[self.player.leader],
                    if dash_invulnerable(self.guard.dash_t) { 1.0 } else { self.progress.invuln }) {
                    self.guard.parry_t = 0.0;
                    self.guard.counter_t = COUNTER_WINDOW;
                    self.guard.parry_fx_t = 0.30;
                    self.progress.invuln = 0.6;
                    self.combat.hit_stop = self.combat.hit_stop.max(0.14);
                    self.combat.trauma = (self.combat.trauma + 0.35).min(1.0);
                    self.play_sfx(SND_PARRY, 1.0);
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
                    self.entities.world.spawn_ring(self.player.hero_pos[self.player.leader] - vec2(0.0, 16.0), Color::new(0.91, 0.71, 0.30, 1.0));
                    for i in 0..18 {
                        let a = i as f32 * std::f32::consts::TAU / 18.0;
                        self.entities.world.spawn_particle(self.player.hero_pos[self.player.leader] - vec2(0.0, 16.0), vec2(a.cos(), a.sin()) * 240.0, 0.4, Color::new(0.91, 0.71, 0.30, 1.0));
                    }
                    self.show_banner(format!("PARRY! Musuh kena {} damage. Counter siap!", PARRY_DAMAGE), 1.4, BANNER_NORMAL);
                } else if self.progress.invuln <= 0.0 && !dash_invulnerable(self.guard.dash_t)
                    && self.player.jump_z[self.player.leader] < 0.55
                    && (pos - self.player.hero_pos[self.player.leader]).length()
                        < if matches!(mon.kind, MON_GOLEM | MON_BOSS) { 46.0 } else if mon.kind == MON_PONGGO { 40.0 } else { 30.0 } {
                    if matches!(a.state, SlimeState::Wander | SlimeState::Alert) {
                        a.state = SlimeState::Chase; // ditabrak pemain = aggro
                        a.state_t = 0.0;
                    }
                    // kontak = tahu persis: ingatan pencarian
                    // diisi, tidak langsung lupa bila pemain
                    // lalu hilang dari pandangan
                    a.search_t = brain.search;
                    a.last_known =
                        self.player.hero_pos[self.player.leader];
                    let raw = monster_dmg(mon.kind, mon.lvl, mon.elite);
                    if mon.kind == MON_LEECH {
                        health.hp = (health.hp + 1).min(health.max_hp);
                    }
                    let away = (self.player.hero_pos[self.player.leader] - pos).normalize_or_zero();
                    // block BERARAH: hanya serangan dari kerucut depan yang
                    // tertahan; dari samping-belakang lolos full damage
                    // dengan feedback luka biasa (tanpa percikan guard)
                    if self.guard.blocking && block_covers(self.player.hero_dir[self.player.leader], -away) {
                        // BLOCK: damage jadi chip, knockback pemain kecil,
                        // musuh terpental, percikan di muka guard, self.guard.stamina
                        // terkuras (brute lebih berat)
                        self.progress.hp -= buffed_damage(raw,
                            DmgKind::Fisik, self.guard.sword_buff_t[0],
                            self.guard.sword_buff_t[1], true);
                        self.guard.block_hit = true;
                        self.guard.block_brute = brute;
                        self.play_sfx(SND_BLOCK, 0.9);
                        self.progress.invuln = 0.7;
                        self.player.hurt_t[self.player.leader] = 0.22;
                        self.player.hurt[self.player.leader] = vec2(away.x * 0.35, 0.35);
                        self.combat.hit_stop = self.combat.hit_stop.max(souls_hitstop(0, brute));
                        self.combat.trauma = (self.combat.trauma + 0.22).min(1.0);
                        vel += -away * if brute { 50.0 } else { 140.0 };
                        let face = self.player.hero_pos[self.player.leader] - vec2(0.0, 16.0) - away * 26.0;
                        for i in 0..8 {
                            let a = (-away).y.atan2((-away).x)
                                + (i as f32 - 3.5) * 0.22;
                            self.entities.world.spawn_particle(face, vec2(a.cos(), a.sin()) * 210.0, 0.3, Color::new(0.80, 0.90, 1.0, 1.0));
                        }
                        // block stun + knockback stability:
                        // tameng stabil, dua tangan terpental
                        let two = self.progress.weapon != 2
                            && self.guard.twohand;
                        let bh = blocked_hit(
                            self.guard.stamina, brute, two);
                        self.guard.block_stun_t =
                            self.guard.block_stun_t.max(bh.stun);
                        self.player.vel += away * bh.knock;
                        let slide = bh.knock * 0.07;
                        self.player.hero_pos[self.player.leader] += away * slide;
                        if blocked_leader(self.player.hero_pos[self.player.leader], false) { self.player.hero_pos[self.player.leader] -= away * slide; }
                        let broken = bh.broken;
                        self.guard.stamina = bh.stamina;
                        self.guard.stamina_idle = 0.0;
                        self.guard.stamina_flash_t = 0.35;
                        if broken {
                            // GUARD BREAK: hantaman ini tetap chip, lalu
                            // guard jatuh -- stagger rentan, bintang pecah,
                            // self.guard.stamina terisi lagi selama stagger
                            self.guard.guard_break_t = GUARD_BREAK_T;
                            self.combat.slash = 0.0;
                            self.combat.melee_hit_t = 0.0;
                            self.guard.blocking = false;
                            self.guard.block_armed = false;
                            self.guard.parry_t = 0.0;
                            self.play_sfx(SND_GUARD_BREAK, 1.0);
                            self.combat.trauma = (self.combat.trauma + 0.45).min(1.0);
                            self.player.hurt_t[self.player.leader] = 0.55;
                            self.player.hurt[self.player.leader] = vec2(away.x * 0.9, 0.9);
                            self.show_banner("GUARD BREAK! Stamina habis, guard pecah!".into(), 1.6, BANNER_NORMAL);
                            for i in 0..14 {
                                let a = i as f32 * std::f32::consts::TAU / 14.0;
                                self.entities.world.spawn_particle(self.player.hero_pos[self.player.leader] - vec2(0.0, 30.0), vec2(a.cos(), a.sin()) * 150.0
                                        - vec2(0.0, 70.0), 0.55, Color::new(1.0, 0.85, 0.30, 1.0));
                            }
                        }
                    } else {
                        self.progress.hp -= buffed_damage(raw,
                            DmgKind::Fisik, self.guard.sword_buff_t[0],
                            self.guard.sword_buff_t[1], false);
                        self.play_sfx(SND_HURT, 0.8);
                        self.progress.invuln = 1.0;
                        let amp = if raw >= 2 { 1.25 } else { 1.0 };
                        self.player.hurt_t[self.player.leader] = 0.38;
                        self.player.hurt[self.player.leader] = vec2(away.x * amp, amp);
                        self.combat.hit_stop = self.combat.hit_stop.max(0.04);
                        self.combat.trauma = (self.combat.trauma + 0.55).min(1.0);
                        self.player.hero_pos[self.player.leader] += away * 26.0;
                        if blocked_leader(self.player.hero_pos[self.player.leader], false) { self.player.hero_pos[self.player.leader] -= away * 26.0; }
                    }
                    if self.progress.hp <= 0 {
                        self.progress.hp = max_hp(self.progress.level);
                        died = true;
                        self.player.hurt_t[self.player.leader] = 0.95;
                        self.player.hurt[self.player.leader] = vec2(away.x * 1.4, 1.4);
                        self.progress.invuln = 2.0;
                        self.player.vel = vec2(0.0, 0.0);
                        self.player.hero_pos = [spawn_pos(), spawn_pos() - vec2(42.0, 0.0)];
                        self.player.trail.clear();
                        self.snap_cam_focus(self.player.hero_pos[self.player.leader]);
                        self.snap_camera_dist(); // respawn: yaw tetap
                        self.show_banner("Tumbang! Respawn di Kampus Hikari, level/XP sesi ini tetap.".into(), 3.0, BANNER_IMPORTANT);
                    }
                }
                let w = &mut self.entities.world;
                w.pos.with_mut(e, |v| v.0 = pos);
                w.vel.with_mut(e, |v| v.0 = vel);
                w.health.with_mut(e, |v| *v = health);
                w.ai.with_mut(e, |v| *v = a);
                w.feedback.with_mut(e, |v| *v = fb);
            }
            if died { self.death_cleanup(); }
            // separation antar monster: query Position per pasangan
            // indeks Ai (urutan spawn), dorong saling menjauh bila
            // terlalu dekat; yang ter-root tidak digeser sama
            // sekali, pasangannya menanggung seluruh dorongan
            for i in 0..self.entities.world.ai.len() {
                for j in i + 1..self.entities.world.ai.len() {
                    let (ei, ej) = (self.entities.world.ai.entity_at(i),
                                    self.entities.world.ai.entity_at(j));
                    let (pi, pj) = (self.entities.world.pos_of(ei),
                                    self.entities.world.pos_of(ej));
                    let (di, dj) = separation_push(pi, pj,
                        self.entities.world.feedback
                            .get_or_default(ei).root_t > 0.0,
                        self.entities.world.feedback
                            .get_or_default(ej).root_t > 0.0);
                    let (a, b) = (pi + di, pj + dj);
                    if di != Vec2::ZERO && !blocked(a) {
                        self.entities.world.pos.with_mut(ei, |v| v.0 = a);
                    }
                    if dj != Vec2::ZERO && !blocked(b) {
                        self.entities.world.pos.with_mut(ej, |v| v.0 = b);
                    }
                }
            }
            // cull monster tertinggal jauh; Ponggo juga pulang
            // saat fajar/ditinggal jauh (tanpa cooldown) supaya
            // malam berikutnya bisa muncul di desa satunya
            let ponggo_gone = phase_of(self.world.clock)
                != Phase::Night
                && self.entities.world.monster.iter()
                    .any(|(_, m)| m.kind == MON_PONGGO);
            if ponggo_gone {
                self.show_banner(
                    "Fajar tiba, Ponggo menghilang. Ia kembali malam nanti di desa bertanda ungu.".into(),
                    2.6, BANNER_NORMAL);
            }
            let leader_now = self.player.hero_pos[self.player.leader];
            let in_ponggo_village = with_world(|w|
                ponggo_villages(w).into_iter().any(|v| {
                    let (nx, ny, r) = w.nodes[v];
                    (vec2(nx as f32 * T, ny as f32 * T) - leader_now)
                        .length() < (r + 18) as f32 * T
                }));
            let far_slimes: Vec<Entity> = join2(&self.entities.world.ai, &self.entities.world.pos)
                .filter(|(e, _, p)| {
                    let kind = self.entities.world.monster
                        .get_or_default(*e).kind;
                    let far = (p.0 - leader_now).length()
                        >= ring + 420.0;
                    // Ponggo tidak di-cull jauh selama pemain
                    // masih di desa pemicunya (kite jaga jarak
                    // bukan reset boss); pergi dari desa = pulang
                    (far && kind != MON_BOSS
                        && !(kind == MON_PONGGO && in_ponggo_village))
                        || (kind == MON_PONGGO && ponggo_gone)
                })
                .map(|(e, _, _)| e).collect();
            for e in far_slimes { self.entities.world.despawn(e); }
            died
        }
    }

    fn update_context_and_doors(&mut self, fr: &Frame, died: bool) {
        {
            // tombol konteks: Bicara/Pancing-Tarik/Masuk/Sapa;
            // Gali hanya bila pacul/sekop terpasang, selain itu
            // tombol tersembunyi (revisi user).
            // stagger guard break tidak bisa kabur lewat dialog warga /
            // tarik kail / gali: tombol konteks ikut terkunci
            let ctx_pressed = (fr.pressed[1] || self.act_pressed(ACT_CONTEXT))
                && self.guard.guard_break_t <= 0.0
                && self.mage_action_allowed()
                && self.guard.dash_t <= 0.0; // tak ada konteks di tengah dash/Terjang/cast terkunci
            if self.progress.fish_state != FishState::Idle
                && (self.player.hero_pos[self.player.leader] - self.progress.bobber).length() > 170.0 {
                self.progress.fish_state = FishState::Idle; // menjauh: kail ditarik pulang
                self.show_banner("Kail ditarik pulang.".into(), 1.6, BANNER_NORMAL);
            }
            if self.progress.fish_state != FishState::Idle {
                if ctx_pressed
                    && self.guard.mage_cast_kind != MAGE_CAST_NONE {
                    // tarik kail >=82%: cast batal, tidak bocor
                    self.clear_mage_cast();
                    self.combat.slash = 0.0;
                    self.guard.skill_t = 0.0;
                    self.guard.heal_buf = 0.0;
                    reset_skill_buffers(&mut self.guard.skill_buf,
                                        &mut self.guard.skill2_buf);
                }
                let (ns, nt, ev) = fish_step(self.progress.fish_state, self.progress.fish_t, fr.dt, ctx_pressed);
                self.progress.fish_state = ns;
                self.progress.fish_t = nt;
                match ev {
                    "bite" => {
                        self.play_sfx(SND_FISH_BITE, 0.9);
                        for i in 0..8 {
                            let a = i as f32 * 0.79;
                            self.entities.world.spawn_particle(self.progress.bobber,
                                vec2(a.cos(), a.sin()) * 70.0 - vec2(0.0, 60.0),
                                0.4, Color::new(0.65, 0.85, 1.0, 1.0));
                        }
                    }
                    "catch" => {
                        self.play_sfx(SND_CATCH, 0.9);
                        self.progress.ikan += 1;
                        if self.progress.ikan >= 2 && self.progress.hp < max_hp(self.progress.level)
                            && auto_cook_ok(self.progress.quest.as_ref(),
                                self.progress.bahan, self.progress.ikan).1 {
                            self.progress.ikan -= 2;
                            self.progress.hp = (self.progress.hp + 4).min(max_hp(self.progress.level));
                            self.play_sfx(SND_COOK, 0.8);
                            self.show_banner("Ikan bakar matang: tenaga pulih. Sabar itu berbuah.".into(), 2.4, BANNER_NORMAL);
                        } else {
                            self.show_banner(format!("Dapat ikan! (Ikan: {})", self.progress.ikan), 2.4, BANNER_NORMAL);
                        }
                    }
                    "escape" => {
                        self.show_banner("Ikannya lepas... coba lagi, sabar.".into(), 2.0, BANNER_NORMAL);
                    }
                    "scare" => {
                        self.show_banner("Terlalu cepat, ikannya kaget.".into(), 1.8, BANNER_NORMAL);
                    }
                    _ => {}
                }
            } else if ctx_pressed && self.progress.state == State::Play && !died {
                self.cancel_bow_draw(); // aksi konteks membatalkan tarikan
                // konteks >=82% (dialog/pintu/toko/sosial/perahu/
                // mancing/gali/loot): cast batal + buffer bersih,
                // FP hangus tanpa release menyeberang konteks
                if self.guard.mage_cast_kind != MAGE_CAST_NONE {
                    self.clear_mage_cast();
                    self.combat.slash = 0.0;
                    self.guard.skill_t = 0.0;
                    self.guard.heal_buf = 0.0;
                    reset_skill_buffers(&mut self.guard.skill_buf,
                                        &mut self.guard.skill2_buf);
                }
                // self.progress.state bisa baru berubah ke Story di frame ini (kill pemicu
                // dialog) atau pemain baru mati/respawn: tombol konteks
                // tidak boleh menimpa dialog dengan Talk/memancing/menggali
                if self.world.interior.is_some() && fr.near_resident.is_some() {
                    let r = fr.near_resident.unwrap_or(Resident {
                        name: 0, role: 0, sprite: 0, pick: 0, shop: false,
                        place: PLACE_GENERIC, node: 0 });
                    self.cancel_bow_draw();
                    self.player.vel = vec2(0.0, 0.0);
                    self.play_sfx(SND_BLIP, 0.8);
                    self.guard.dash_t = 0.0; self.guard.dash_buf = 0.0;
                    self.clear_spear_dash();
                    self.guard.heal_buf = 0.0;
                                reset_skill_buffers(&mut self.guard.skill_buf,
                                        &mut self.guard.skill2_buf);
                    self.combat.atk_buf = 0.0;
                    self.player.jump_buf = 0.0;
                    if r.shop {
                        self.cancel_bow_draw(); // lepas tali di overlay
                        // toko tidak menembak saat toko ditutup
                        self.settings.shop_open = true;
                        self.settings.panel_guard = true;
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
                        // penghuni lantai dua dialog saja: quest
                        // tetap dari penghuni bawah (escort utuh)
                        if fr.near_upper {
                            lines.push(format!(
                                "{}: Di atas lebih tenang untuk membaca dan beristirahat.",
                                name));
                        }
                        match if fr.near_upper { (None, None) }
                              else { (self.progress.quest, giver) } {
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
                        self.guard.combo_step = 0; self.guard.combo_t = 0.0;
                        self.progress.state = State::Talk;
                    }
                } else if self.world.interior.is_some()
                    && fr.near_stair {
                    self.switch_floor();
                } else if self.world.interior.is_some() {
                    // keluar hanya dari keset pintu; tombol di tempat
                    // lain memberi petunjuk, bukan teleport diam-diam
                    if fr.near_wardrobe {
                        // lemari pakaian rumah: siklus pakaian yang
                        // dimiliki pemimpin (beli baru di warung)
                        let hero = self.player.leader;
                        let next = outfit_next_owned(
                            self.progress.outfit_sel[hero],
                            self.progress.outfit_owned[hero]);
                        self.progress.outfit_sel[hero] = next;
                        self.show_banner(format!( "{} memakai {}. Beli pakaian lain di warung.", HEROES[hero], OUTFITS[hero][next].name), 2.4, BANNER_NORMAL);
                        self.play_sfx(SND_BLIP, 0.8);
                    } else {
                    let near_mat = self.world.interior.as_ref().map_or(false, |i| {
                        let m = i.mat_tile();
                        (vec2(m.0 as f32 * T + 16.0, m.1 as f32 * T + 16.0)
                            - self.player.hero_pos[self.player.leader]).length() < 64.0
                    });
                    if near_mat && !fr.near_upper {
                        self.play_sfx(SND_BLIP, 0.8);
                        self.exit_building();
                    } else if fr.near_upper {
                        self.show_banner("Pergi ke tangga barat-laut untuk turun.".into(), 1.8, BANNER_NORMAL);
                    } else {
                        self.show_banner("Pergi ke keset pintu di bawah untuk keluar.".into(), 1.8, BANNER_NORMAL);
                    }
                    }
                } else if self.world.boat.aboard
                    && fr.boat_landing.is_some() {
                    // turun di dermaga/pantai/pulau terdekat;
                    // perahu tetap tertambat di air di situ
                    let land = fr.boat_landing.unwrap_or(
                        self.player.hero_pos[self.player.leader]);
                    self.world.boat.aboard = false;
                    self.world.boat.vel = Vec2::ZERO;
                    self.progress.fish_state = FishState::Idle;
                    self.player.hero_pos[self.player.leader] = land;
                    let back = land - self.world.boat.dir * 36.0;
                    self.player.hero_pos[1 - self.player.leader] =
                        if blocked(back) { land } else { back };
                    self.player.vel = Vec2::ZERO;
                    self.player.follower_vel = Vec2::ZERO;
                    self.player.trail.clear();
                    self.combat.atk_gate = true;
                    self.combat.atk_buf = 0.0;
                    self.play_sfx(SND_SPLASH, 0.7);
                    self.show_banner( "Turun dari perahu. Perahu menunggu di sini.".into(), 2.2, BANNER_NORMAL);
                } else if fr.near_boat {
                    if self.world.escort.is_some() {
                        self.show_banner("Antar warga dulu, perahu tidak muat bertiga.".into(), 2.4, BANNER_NORMAL);
                    } else {
                        self.cancel_bow_draw();
                        self.entities.world.clear_projs();
                        self.guard.dash_t = 0.0;
                        self.guard.dash_buf = 0.0;
                        self.clear_spear_dash();
                        // buffer serang/skill sebelum naik tidak
                        // boleh menyala di perahu (tanpa tempur)
                        self.guard.heal_buf = 0.0;
                                reset_skill_buffers(&mut self.guard.skill_buf,
                                    &mut self.guard.skill2_buf);
                        self.combat.slash = 0.0; self.guard.skill_t = 0.0;
                        self.guard.combo_step = 0;
                        self.guard.combo_t = 0.0;
                        self.combat.atk_buf = 0.0;
                        self.combat.atk_gate = true;
                        self.guard.blocking = false;
                        self.guard.block_armed = false;
                        self.guard.parry_t = 0.0;
                        self.player.jump_buf = 0.0;
                        self.player.jump_z = [0.0; 2];
                        self.player.jump_v = [0.0; 2];
                        switch_counter_reset(
                            &mut self.guard.counter_t,
                            &mut self.guard.counter_swing);
                        self.player.jump_z = [0.0; 2];
                        self.player.jump_v = [0.0; 2];
                        self.world.boat.aboard = true;
                        self.world.boat.vel = Vec2::ZERO;
                        self.player.hero_pos[self.player.leader] =
                            self.world.boat.pos;
                        self.player.hero_pos[1 - self.player.leader] =
                            self.world.boat.pos
                                + self.world.boat.dir * 38.0;
                        self.player.hero_dir = [self.world.boat.dir; 2];
                        self.player.vel = Vec2::ZERO;
                        self.player.trail.clear();
                        self.companion.volley = 0;
                        self.play_sfx(SND_SPLASH, 0.8);
                        for i in 0..10 {
                            let a = i as f32 * 0.63;
                            self.entities.world.spawn_particle(
                                self.world.boat.pos
                                    + vec2(a.cos(), a.sin()) * 34.0,
                                vec2(a.cos(), a.sin()) * 55.0
                                    - vec2(0.0, 70.0),
                                0.45, Color::new(0.75, 0.90, 1.0, 0.95));
                        }
                        self.show_banner("Naik perahu desa (gratis). Joystick untuk berlayar, Pancing di tengah laut, Turun dekat pantai.".into(), 3.4, BANNER_NORMAL);
                    }
                } else if fr.near_npc.is_none()
                    && fr.near_villager.is_some() {
                    // sapa warga aktif: panel pilihan RDR2 versi RPG
                    let idx = fr.near_villager.unwrap_or(0);
                    self.guard.dash_t = 0.0; self.guard.dash_buf = 0.0;
                    self.clear_spear_dash();
                    self.guard.heal_buf = 0.0;
                                reset_skill_buffers(&mut self.guard.skill_buf,
                                        &mut self.guard.skill2_buf);
                    self.combat.atk_buf = 0.0;
                    self.player.jump_buf = 0.0;
                    self.cancel_bow_draw();
                    self.player.vel = vec2(0.0, 0.0);
                    self.guard.combo_step = 0; self.guard.combo_t = 0.0;
                    self.settings.social_open = Some(idx);
                    self.settings.panel_guard = true;
                    self.settings.social_lines.clear();
                    self.settings.social_msg.clear();
                    if idx < self.world.villagers.len() {
                        self.world.villagers[idx].talk = true;
                        let to = self.player.hero_pos[self.player.leader]
                            - self.world.villagers[idx].pos;
                        self.world.villagers[idx].dir =
                            to.normalize_or_zero();
                    }
                    self.play_sfx(SND_BLIP, 0.8);
                } else if fr.near_npc.is_none() && fr.near_door.is_some() {
                    if let Some(b) = fr.near_door {
                        self.play_sfx(SND_BLIP, 0.8);
                        self.enter_building(b);
                    }
                } else if let Some(npc) = fr.near_npc {
                    self.progress.talk_npc = npc;
                    self.progress.talk_text.clear();
                    self.progress.talk_line = 0;
                    self.cancel_bow_draw(); // dialog warga: tarikan tidak bocor
                    self.guard.dash_t = 0.0; self.guard.dash_buf = 0.0;
                    self.clear_spear_dash();
                    self.guard.heal_buf = 0.0;
                                reset_skill_buffers(&mut self.guard.skill_buf,
                                        &mut self.guard.skill2_buf);
                    self.combat.atk_buf = 0.0;
                    self.player.jump_buf = 0.0;
                    self.guard.combo_step = 0; self.guard.combo_t = 0.0;
                        self.progress.state = State::Talk;
                    self.player.vel = vec2(0.0, 0.0);
                    self.play_sfx(SND_BLIP, 0.8);
                } else if let Some((ix, iy, kind)) = fr.near_loot
                    .filter(|&(_, _, k)| k != IP_PONGGO
                        || self.progress.ponggo_kills > 0) {
                    // buka cache POI sekali ambil: tandai dulu,
                    // beri isi deterministik (cap ekonomi di
                    // poi_loot), autosave langsung supaya relog/
                    // crash tidak bisa mengambil dua kali
                    let claimed =
                        self.progress.loot_claimed.contains(&(ix, iy));
                    match poi_claim(self.progress.koin, claimed,
                            poi_loot(self.world.seed, ix, iy, kind)) {
                        None if !claimed => {
                            // koin tidak muat utuh: peti tidak
                            // terkonsumsi, belanja dulu
                            self.show_banner( "Kantong koin hampir penuh. Belanja dulu di warung.".into(), 2.0, BANNER_NORMAL);
                        }
                        None => {}
                        Some((koin, bahan)) => {
                            self.progress.loot_claimed.push((ix, iy));
                            self.progress.koin += koin;
                            self.progress.bahan += bahan;
                            if kind == IP_PONGGO {
                                self.progress.inti += 2;
                            }
                            self.play_sfx(SND_CATCH, 0.9);
                            self.popup(if kind == IP_PONGGO {
                                format!("Peti Ponggo: +{koin} koin +{bahan} bahan +2 INTI")
                            } else {
                                format!("Peti: +{koin} koin +{bahan} bahan")
                            });
                            self.show_banner(format!( "Cache {} dibuka: +{koin} koin, +{bahan} bahan. Sekali ambil.", match kind { IP_KUIL => "kuil", IP_KEMAH => "kemah", IP_PONGGO => "hadiah desa Ponggo", _ => "clearing", }), 2.6, BANNER_NORMAL);
                            let (ox, oz) = poi_chest_offset(kind);
                            let c = vec2((ix as f32 + 0.5 + ox) * T,
                                         (iy as f32 + 0.5 + oz) * T);
                            for i in 0..12 {
                                let a = i as f32 * 0.52;
                                self.entities.world.spawn_particle(c,
                                    vec2(a.cos(), a.sin()) * 60.0
                                        - vec2(0.0, 80.0),
                                    0.5, Color::new(1.0, 0.85, 0.35, 1.0));
                            }
                            self.autosave();
                        }
                    }
                } else if fr.near_loot.map_or(false, |(_, _, k)|
                    k == IP_PONGGO) {
                    self.show_banner(
                        "Peti hadiah desa Ponggo terkunci. Kalahkan Ponggo di desa bertanda ungu malam hari dulu!".into(),
                        2.6, BANNER_NORMAL);
                    self.play_sfx(SND_BLIP, 0.7);
                } else if fr.near_water {
                    // lempar kail ke tile air terdekat
                    let (cx, cy) = ((self.player.hero_pos[self.player.leader].x / T).floor() as i32,
                                    (self.player.hero_pos[self.player.leader].y / T).floor() as i32);
                    let mut best: Option<Vec2> = None;
                    for dy in -4..=4 {
                        for dx in -4..=4 {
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
                        self.play_sfx(SND_FISH_CAST, 0.85);
                        self.show_banner("Menunggu ikan... tekan Tarik saat ada tanda seru!".into(), 2.2, BANNER_NORMAL);
                    }
                } else if !dig_visible(self.progress.tool_equipped) {
                    // tanpa pacul/sekop terpasang tidak ada gali
                    // (tombol Gali pun tersembunyi; G memberi petunjuk)
                    self.show_banner( "Perlu Pacul/Sekop: beli di warung, pasang dari Tas.".into(), 1.8, BANNER_NORMAL);
                } else {
                    // menggali tile di depan pemimpin (alat terpasang)
                    let d = self.player.hero_dir[self.player.leader];
                    let front = self.player.hero_pos[self.player.leader] + d * T;
                    let (tx, ty) = ((front.x / T).floor() as i32, (front.y / T).floor() as i32);
                    if !solid(tx, ty) && !is_path(tx, ty) && !self.world.edits.contains(&(tx, ty)) {
                        dig_insert(&mut self.world.edits, (tx, ty), self.player.hero_pos[self.player.leader]);
                        self.play_sfx(SND_HIT, 0.35);
                        // semburan debu gali (game-feel tier
                        // kecil): radial tanah kering/basah,
                        // parameter murni dig_dust (dites)
                        for i in 0..DIG_DUST_COUNT {
                            let (vel, life, color) = dig_dust(i);
                            self.entities.world.spawn_particle(
                                vec2(tx as f32 * T + 16.0,
                                     ty as f32 * T + 16.0),
                                vel, life, color);
                        }
                    }
                }
            }
            particle_system(&mut self.entities.world, fr.dt);
            // menginjak tile pintu = masuk interior (jeda sesudah
            // keluar mencegah masuk lagi tanpa sengaja)
            if self.world.interior.is_none() && self.world.door_grace <= 0.0
                && self.guard.guard_break_t <= 0.0
                && self.mage_action_allowed()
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
    }

    // draw: dunia, entitas y-sort, efek, HUD, dialog. Tanpa mengubah
    // state permainan (hanya cache teks + daftar urut gambar).
    // panel suara: slider bus master/musik/efek/suara + mute.
    // Label eksplisit + persen (bukan warna saja), bar terisi
    // mengikuti slider, baris terpilih keyboard berbingkai emas.

    // info grinding untuk panel Pengaturan: level/XP/zona/inti
    fn grind_line(&self) -> String {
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
    fn draw_controls(&mut self, fr: &Frame) {
        let w = (760.0 * fr.s).min(fr.view_w * fr.s - 24.0 * fr.s);
        let x = (fr.view_w * fr.s - w) / 2.0;
        let y = fr.oy + 34.0 * fr.s;
        let h = 412.0 * fr.s;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
            Color::new(0.02, 0.03, 0.12, 0.66));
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
                    "Gamepad: stik kiri gerak - X serang - RB/RT skill - LB parry - B dash/kembali - A lompat/konfirmasi - Y konteks - Dpad atas Anti/2T 2x - stik kanan kamera".to_string()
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
    fn draw_bindings(&mut self, fr: &Frame) {
        let (panel, rows, _close, msg_r) =
            bind_layout(fr.view_w, fr.s, fr.oy);
        let (x, y, w, h) = panel;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
            Color::new(0.02, 0.03, 0.12, 0.66));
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
            draw_rectangle(r.0, r.1, r.2, r.3,
                if capturing { Color::new(0.55, 0.32, 0.08, 0.98) }
                else if i == ACT_N { Color::new(0.35, 0.16, 0.20, 0.95) }
                else { Color::new(0.10, 0.30, 0.55, 0.95) });
            draw_rectangle_lines(r.0, r.1, r.2, r.3, 2.0 * fr.s,
                Color::new(1.0, 0.92, 0.55, 1.0));
            if self.settings.bind_sel % (ACT_N + 1) == i {
                draw_rectangle_lines(r.0 - 3.0 * fr.s,
                    r.1 - 3.0 * fr.s, r.2 + 6.0 * fr.s,
                    r.3 + 6.0 * fr.s, 3.0 * fr.s, WHITE);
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
    fn draw_settings(&mut self, fr: &Frame) {
        let lay = settings_layout(fr.view_w, fr.s, fr.oy);
        let (x, y, w, h) = lay.panel;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
            Color::new(0.02, 0.03, 0.12, 0.66));
        ff_panel(x, y, w, h, fr.s);
        pixel_icon(11, x + 30.0 * fr.s, y + 30.0 * fr.s,
                   fr.s * 0.8, WHITE);
        draw_text("Pengaturan", x + 52.0 * fr.s, y + 38.0 * fr.s,
                  26.0 * fr.s, WHITE);
        ui_close(lay.close, fr.s);
        // ringkasan progres satu baris, selalu muat (fit)
        ui_text_fit(&format!("{} | Koin {} | HP {}/{} | Tersimpan otomatis",
                self.grind_line(), self.progress.koin,
                self.progress.hp, max_hp(self.progress.level)),
            x + 20.0 * fr.s, y + 66.0 * fr.s, 16.0 * fr.s,
            w - 40.0 * fr.s, Color::new(1.0, 0.92, 0.55, 1.0));
        ui_section(lay.cats[0].0, lay.cats[0].1,
                   "Kontrol & kamera", fr.s);
        ui_section(lay.cats[1].0, lay.cats[1].1,
                   "Tampilan, suara & data", fr.s);
        let onoff = |b: bool| if b { "Nyala" } else { "Mati" };
        // (judul, keterangan, badge, kind badge, aktif)
        let cards: [(String, &str, String, u8, bool); 11] = [
            ("Mode kidal".into(),
             "Joystick di kanan, tombol di kiri",
             onoff(self.settings.mirror).into(),
             if self.settings.mirror { 1 } else { 2 },
             self.settings.mirror),
            ("Ukuran tombol".into(),
             "Ketuk untuk ganti Kecil/Sedang/Besar",
             if self.settings.btn_scale < 0.95 { "Kecil" }
             else if self.settings.btn_scale > 1.05 { "Besar" }
             else { "Sedang" }.into(), 0, false),
            ("Info FPS".into(),
             "Angka performa di layar (untuk cek HP)",
             onoff(self.settings.perf_on).into(),
             if self.settings.perf_on { 1 } else { 2 },
             self.settings.perf_on),
            ("Kualitas gambar".into(),
             "Rendah lebih ringan, Tinggi lebih jauh",
             quality_name(self.settings.quality).into(), 0, false),
            ("Kecepatan kamera".into(),
             "Seberapa cepat kamera berputar saat diseret",
             if self.settings.cam_sens < 0.8 { "Pelan" }
             else if self.settings.cam_sens > 1.2 { "Cepat" }
             else { "Sedang" }.into(), 0, false),
            ("Balik arah kamera".into(),
             "Seret atas = kamera turun (balik Y)",
             onoff(self.settings.cam_invert).into(),
             if self.settings.cam_invert { 1 } else { 2 },
             self.settings.cam_invert),
            ("Mode kamera".into(),
             "TPS di belakang karakter, atau Orbit lama",
             cam_mode_name(self.settings.cam_mode).into(), 0,
             cam_is_tps(self.settings.cam_mode)),
            ("Tombol & gamepad".into(),
             if !DESKTOP { "Lihat daftar tombol (pad tetap)" }
             else if self.settings.pad.connected {
                 "Gamepad terhubung, atur tombol di sini" }
             else if self.settings.pad_reader.permission_denied {
                 "Gamepad belum terbaca: izin input" }
             else { "Atur tombol keyboard sesukamu" },
             "Buka >".into(), 0, false),
            ("Suara".into(),
             "Volume musik, efek, warga, dan mute",
             "Buka >".into(), 0, false),
            ("Simpan sekarang".into(),
             "Simpan progres tanpa menunggu autosave",
             "Simpan".into(), 1, false),
            (if self.settings.delete_confirm {
                 "Yakin hapus? Ketuk lagi = hapus".into()
             } else { "Hapus data simpan".into() },
             "Progres hilang permanen, hati-hati",
             "Hapus".into(), 3, false),
        ];
        for (i, (title, desc, badge, kind, active))
                in cards.iter().enumerate() {
            let r = lay.rows[i];
            ui_card(r, fr.s, if i == 10 { 3 }
                    else if *active { 1 } else { 0 });
            if self.settings.menu_sel % 11 == i {
                draw_rectangle_lines(r.0 - 3.0 * fr.s,
                    r.1 - 3.0 * fr.s, r.2 + 6.0 * fr.s,
                    r.3 + 6.0 * fr.s, 3.0 * fr.s, WHITE);
            }
            let bw = ui_badge(r.0 + r.2 - 10.0 * fr.s,
                r.1 + 16.0 * fr.s, badge, fr.s, *kind);
            ui_text_fit(title, r.0 + 14.0 * fr.s,
                r.1 + 21.0 * fr.s, 17.0 * fr.s,
                r.2 - bw - 32.0 * fr.s, WHITE);
            ui_text_fit(desc, r.0 + 14.0 * fr.s,
                r.1 + r.3 - 9.0 * fr.s, 13.0 * fr.s,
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
    fn draw_bag(&mut self, fr: &Frame) {
        let lay = bag_layout(fr.view_w, fr.s, fr.oy);
        let (x, y, w, h) = lay.panel;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
            Color::new(0.02, 0.03, 0.12, 0.66));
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
                   format!("Koin {}", self.progress.koin),
                   format!("Inti {}", self.progress.inti)];
        let mut rx = x + 16.0 * fr.s;
        for t in &res {
            let tw = measure_text(t, None,
                (14.0 * fr.s) as u16, 1.0).width;
            draw_rectangle(rx, y + 56.0 * fr.s, tw + 20.0 * fr.s,
                26.0 * fr.s, Color::new(0.08, 0.16, 0.40, 0.96));
            draw_rectangle_lines(rx, y + 56.0 * fr.s,
                tw + 20.0 * fr.s, 26.0 * fr.s, 1.5 * fr.s,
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
                if self.progress.weapon == i { (1, "Dipakai", 1) }
                else { (0, "Ketuk pakai", 0) }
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
                draw_rectangle_lines(r.0 - 3.0 * fr.s,
                    r.1 - 3.0 * fr.s, r.2 + 6.0 * fr.s,
                    r.3 + 6.0 * fr.s, 3.0 * fr.s, WHITE);
            }
            if i < 4 {
                pixel_icon(i, r.0 + 26.0 * fr.s,
                    r.1 + r.3 / 2.0, fr.s * 0.72, WHITE);
                let bw = ui_badge(r.0 + r.2 - 10.0 * fr.s,
                    r.1 + 15.0 * fr.s, badge, fr.s, kind);
                let name = format!("{}{}", WEAPONS[i].0,
                    if self.progress.weapon_up[i] > 0 {
                        format!(" +{}", self.progress.weapon_up[i])
                    } else { String::new() });
                ui_text_fit(&name, r.0 + 48.0 * fr.s,
                    r.1 + 22.0 * fr.s, 19.0 * fr.s,
                    r.2 - bw - 66.0 * fr.s, WHITE);
                let sub = if i == 3 {
                    format!("{} | Elemen {}",
                        weapon_combo_chip_label(i,
                            self.progress.level),
                        element_name(self.guard.mage_element))
                } else {
                    weapon_combo_chip_label(i, self.progress.level)
                };
                ui_text_fit(&sub, r.0 + 48.0 * fr.s,
                    r.1 + 44.0 * fr.s, 13.5 * fr.s,
                    r.2 - 62.0 * fr.s,
                    Color::new(0.85, 0.90, 1.0, 0.95));
            } else if i < 8 {
                let tool = i - 4;
                let owned = tool == 0
                    || tool_owned(self.progress.tool_owned, tool);
                if tool > 0 {
                    pixel_icon(8, r.0 + r.2 / 2.0,
                        r.1 + 18.0 * fr.s, fr.s * 0.55,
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
                _ => "Pedang: ketuk Serang beruntun untuk combo, Skill untuk Tameng.".into(),
            }
        };
        ui_text_fit(&note, lay.footer.0, lay.footer.1 + 14.0 * fr.s,
            14.5 * fr.s, lay.footer.2,
            Color::new(1.0, 0.96, 0.75, 1.0));
    }

    fn draw_sound(&mut self, fr: &Frame) {
        let lay = sound_layout(fr.view_w, fr.s, fr.oy);
        let (x, y, w, h) = lay.panel;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(),
            Color::new(0.02, 0.03, 0.12, 0.66));
        draw_rectangle(x, y, w, h, Color::new(0.05, 0.08, 0.30, 0.98));
        draw_rectangle_lines(x, y, w, h, 3.0 * fr.s,
            Color::new(1.0, 0.92, 0.55, 1.0));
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
            draw_rectangle(r.0, r.1, r.2, r.3,
                if sel { Color::new(0.13, 0.34, 0.50, 0.98) }
                else { Color::new(0.10, 0.30, 0.55, 0.95) });
            draw_rectangle_lines(r.0, r.1, r.2, r.3, 2.5 * fr.s,
                if sel { Color::new(1.0, 0.92, 0.55, 1.0) }
                else { Color::new(1.0, 1.0, 1.0, 0.35) });
            draw_text(names[i], r.0 + 14.0 * fr.s,
                r.1 + 24.0 * fr.s, 20.0 * fr.s, WHITE);
            // bar volume + persen di antara label dan stepper
            let bar_x = r.0 + 14.0 * fr.s;
            let bar_w = (lay.minus[i].0 - bar_x - 76.0 * fr.s).max(40.0 * fr.s);
            draw_rectangle(bar_x, r.1 + 34.0 * fr.s, bar_w, 10.0 * fr.s,
                Color::new(0.05, 0.08, 0.20, 0.95));
            draw_rectangle(bar_x, r.1 + 34.0 * fr.s,
                bar_w * self.settings.vol[i], 10.0 * fr.s,
                Color::new(0.40, 0.90, 0.55, 1.0));
            draw_text(&format!("{:.0}%", self.settings.vol[i] * 100.0),
                lay.minus[i].0 - 68.0 * fr.s, r.1 + 34.0 * fr.s,
                20.0 * fr.s, Color::new(1.0, 0.96, 0.75, 1.0));
            for (btn, label) in [(lay.minus[i], "-"), (lay.plus[i], "+")] {
                draw_rectangle(btn.0, btn.1, btn.2, btn.3,
                    Color::new(0.16, 0.42, 0.24, 0.98));
                draw_rectangle_lines(btn.0, btn.1, btn.2, btn.3,
                    2.5 * fr.s, Color::new(1.0, 0.92, 0.55, 0.95));
                let tw = measure_text(label, None,
                    (26.0 * fr.s) as u16, 1.0).width;
                draw_text(label, btn.0 + (btn.2 - tw) / 2.0,
                    btn.1 + btn.3 / 2.0 + 9.0 * fr.s, 26.0 * fr.s, WHITE);
            }
        }
        let r = lay.rows[4];
        let sel = self.settings.sound_sel == 4;
        draw_rectangle(r.0, r.1, r.2, r.3,
            if self.settings.muted {
                Color::new(0.45, 0.16, 0.16, 0.98)
            } else { Color::new(0.10, 0.30, 0.55, 0.95) });
        draw_rectangle_lines(r.0, r.1, r.2, r.3, 2.5 * fr.s,
            if sel { Color::new(1.0, 0.92, 0.55, 1.0) }
            else { Color::new(1.0, 1.0, 1.0, 0.35) });
        draw_text(if self.settings.muted {
                "Mute: Nyala (semua senyap)"
            } else { "Mute: Mati" },
            r.0 + 14.0 * fr.s, r.1 + 34.0 * fr.s, 21.0 * fr.s, WHITE);
    }

    fn draw(&mut self, fr: &Frame) {
        // Fase 6: voxel 3D satu-satunya renderer dunia/interior;
        // HUD/dialog/minimap/toko tetap overlay 2D di draw_hud.
        // Budget Fase 2: render dunia vs UI diukur terpisah,
        // chunk = build_ms renderer (subset render).
        let t_render = get_time();
        // panel pause lembut: update/AI tidak jalan frame
        // ini, beri sampel 0 supaya overlay tidak menampilkan
        // angka basi seolah biaya sekarang
        if self.settings.settings_open || self.settings.sound_open
            || self.settings.help_open || self.settings.bag_open
            || self.settings.map_open || self.settings.shop_open
            || self.settings.bind_open
            || self.settings.social_open.is_some() {
            self.settings.perf_sub[0] =
                perf_ema(self.settings.perf_sub[0], 0.0);
            self.settings.perf_sub[1] =
                perf_ema(self.settings.perf_sub[1], 0.0);
        }
        if self.world.interior.is_some() {
            // interior: tidak ada chunk/AI warga dibangun
            self.settings.perf_sub[1] =
                perf_ema(self.settings.perf_sub[1], 0.0);
            self.settings.perf_sub[2] =
                perf_ema(self.settings.perf_sub[2], 0.0);
            let name = draw_interior_3d(self, fr);
            self.perf_render_done(t_render, false);
            let t_ui = get_time();
            self.draw_hud(fr, name);
            self.perf_ui_done(t_ui);
            return;
        }
        let (htx, hty) = ((self.player.hero_pos[self.player.leader].x / T).floor() as i32,
                          (self.player.hero_pos[self.player.leader].y / T).floor() as i32);
        let biome_name = if in_hub(htx, hty) {
            "Kampus Hikari"
        } else { BIOME_NAMES[biome(htx, hty).min(BIOME_COUNT - 1)] };
        draw_world_3d(self, fr);
        self.perf_render_done(t_render, true);
        let t_ui = get_time();
        self.draw_hud(fr, biome_name);
        self.perf_ui_done(t_ui);
    }
    fn perf_render_done(&mut self, t0: f64, outdoor: bool) {
        // submit = CPU saja (bukan GPU); chunk hanya outdoor
        self.settings.perf_sub[3] = perf_ema(
            self.settings.perf_sub[3],
            ((get_time() - t0) * 1000.0) as f32);
        if outdoor {
            self.settings.perf_sub[2] = perf_ema(
                self.settings.perf_sub[2],
                self.settings.render3d.build_ms);
        }
    }
    fn perf_ui_done(&mut self, t0: f64) {
        self.settings.perf_sub[4] = perf_ema(
            self.settings.perf_sub[4],
            ((get_time() - t0) * 1000.0) as f32);
    }

    fn draw_hud(&mut self, fr: &Frame, biome_name: &'static str) {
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
            self.progress.xp + self.progress.inti * 100_000);
        if self.settings.hud_cache.as_ref().map_or(true, |c| c.key != key) {
            let obj = self.progress.quest.map(|q| {
                let o = if ready {
                    format!("Tugas: kembali (+{} koin)", q.reward_koin)
                } else { format!("Tugas: {}", q.objective()) };
                let ow = measure_text(&o, None, (12.5 * fr.s) as u16, 1.0).width;
                (o, ow, ready)
            });
            self.settings.hud_cache = Some(HudCache {
                key, hp: format!("HP {}/{}", self.progress.hp,
                    max_hp(self.progress.level)),
                inv: format!("{}{} Bahan {} Ikan {} Koin {} Inti {}{}",
                    WEAPONS[self.progress.weapon].0,
                    if self.progress.weapon_up[self.progress.weapon] > 0 {
                        format!("+{}", self.progress.weapon_up
                            [self.progress.weapon])
                    } else { String::new() },
                    self.progress.bahan,
                    self.progress.ikan, self.progress.koin,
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
        let hp_c = if hp_frac > 0.5 { Color::new(0.38, 0.92, 0.42, 1.0) }
            else if hp_frac > 0.25 { Color::new(0.98, 0.80, 0.30, 1.0) } else { RED };
        let hp_cells = (hp_frac.clamp(0.0, 1.0) * 10.0).ceil() as i32;
        for i in 0..10 {
            let cx0 = hx + 20.0 * fr.s + i as f32 * 11.0 * fr.s;
            draw_rectangle(cx0, fr.oy + 29.0 * fr.s, 9.5 * fr.s, 7.0 * fr.s,
                if i < hp_cells { hp_c }
                else { Color::new(0.10, 0.12, 0.26, 0.95) });
            if i < hp_cells {
                draw_rectangle(cx0, fr.oy + 29.0 * fr.s, 9.5 * fr.s,
                    2.5 * fr.s, Color::new(1.0, 1.0, 1.0, 0.35));
            }
        }
        // bar self.guard.stamina di bawah HP (panel sama, layout terverifikasi utuh):
        // cyan penuh, kuning menipis, merah berkedip saat guard break
        let st_c = if self.guard.stamina_flash_t > 0.0
                && self.guard.guard_break_t <= 0.0 {
                Color::new(1.0, 0.45, 0.35, 1.0) // kilat terkuras
            } else if self.guard.guard_break_t > 0.0 {
                if (fr.time * 8.0) as i32 % 2 == 0 { RED } else { Color::new(0.6, 0.15, 0.15, 1.0) }
            } else if self.guard.stamina < 30.0 { Color::new(0.95, 0.75, 0.30, 1.0) }
            else { Color::new(0.42, 0.88, 0.98, 1.0) };
        let st_cells = ((self.guard.stamina / STAMINA_MAX)
            .clamp(0.0, 1.0) * 10.0).ceil() as i32;
        for i in 0..10 {
            draw_rectangle(hx + 20.0 * fr.s + i as f32 * 11.0 * fr.s,
                fr.oy + 39.0 * fr.s, 9.5 * fr.s, 5.0 * fr.s,
                if i < st_cells { st_c }
                else { Color::new(0.10, 0.12, 0.26, 0.95) });
        }
        // ST disembunyikan saat XP naik ke barisnya (panel
        // sempit XP mulai x202, menimpa label ini)
        if !xp_on_bar {
            draw_text("ST", hx + 132.0 * fr.s,
                fr.oy + 45.0 * fr.s, 10.5 * fr.s,
                Color::new(0.75, 0.92, 1.0, 1.0));
        }
        // ikon senjata aktif + inventaris
        pixel_icon(self.progress.weapon, hx + 17.0 * fr.s,
                   fr.oy + 54.0 * fr.s, fr.s * 0.42,
                   Color::new(0.92, 0.95, 1.0, 1.0));
        draw_text(&hud.inv, hx + 30.0 * fr.s, fr.oy + 58.0 * fr.s, 11.5 * fr.s * text_fit_scale(mw(&hud.inv, 11.5), panel_w - 38.0 * fr.s), WHITE);
        // bar XP ungu di kaki panel: progres ke level berikut
        let xp_frac = if self.progress.level >= LEVEL_MAX { 1.0 }
            else { self.progress.xp as f32
                / xp_to_next(self.progress.level) as f32 };
        draw_rectangle(hx + 10.0 * fr.s, fr.oy + 62.0 * fr.s,
            panel_w - 20.0 * fr.s, 4.0 * fr.s,
            Color::new(0.10, 0.12, 0.26, 0.95));
        draw_rectangle(hx + 10.0 * fr.s, fr.oy + 62.0 * fr.s,
            (panel_w - 20.0 * fr.s) * xp_frac.clamp(0.0, 1.0),
            4.0 * fr.s, Color::new(0.72, 0.45, 0.98, 1.0));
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
            xp_font, Color::new(0.85, 0.75, 1.0, 1.0));
        // chip senjata: tier combo + status dua skill pedang/
        // tombak. Tampil saat salah satunya terpasang ATAU buff
        // (Tameng/Anti-Sihir/Rage) masih aktif walau senjata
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
                let short = ["Tameng", "Anti-Sihir"];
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
                } else if fr.view_w >= 800.0 {
                    variant_hint(VAR_NEUTRAL)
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
                        if self.guard.twohand { "2T" } else { "1T" },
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
                draw_rectangle(cx0, cy0, cw, ch,
                    Color::new(0.05, 0.08, 0.30, 0.82));
                draw_rectangle_lines(cx0, cy0, cw, ch, 2.0 * fr.s,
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
            draw_rectangle(cx, fr.oy + 42.0 * fr.s,
                cw, 16.0 * fr.s,
                Color::new(0.05, 0.08, 0.3, 0.82));
            draw_rectangle(cx, fr.oy + 42.0 * fr.s,
                3.0 * fr.s, 16.0 * fr.s,
                Color::new(0.45, 0.90, 0.60, 1.0));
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
            let a = (self.combat.banner_timer / 0.6).clamp(0.0, 1.0);
            let bw = hud.bw.min(nw0 - 24.0 * fr.s);
            let bx = nx0 + (nw0 - bw) / 2.0 - 12.0 * fr.s;
            draw_rectangle(bx, fr.oy + 8.0 * fr.s,
                bw + 24.0 * fr.s, banner_h0 * fr.s,
                Color::new(0.05, 0.08, 0.3, 0.90 * a));
            draw_rectangle_lines(bx, fr.oy + 8.0 * fr.s,
                bw + 24.0 * fr.s, banner_h0 * fr.s, 2.0 * fr.s,
                Color::new(1.0, 0.92, 0.55, a));
            let col = Color::new(1.0, 0.96, 0.75, a);
            if wrap {
                for (li, line) in banner_wrap.iter().enumerate() {
                    draw_text_fit(line,
                        bx + 12.0 * fr.s,
                        fr.oy + (27.0 + li as f32 * 18.0) * fr.s,
                        14.5 * fr.s, bw, col);
                }
            } else {
                draw_text_fit(&self.combat.banner,
                    bx + 12.0 * fr.s, fr.oy + 30.0 * fr.s,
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
            draw_rectangle(px, py - 20.0 * fr.s,
                tw + 24.0 * fr.s, ph * fr.s,
                Color::new(0.05, 0.08, 0.3, 0.82 * a));
            let col = Color::new(1.0, 0.96, 0.75, a);
            if lines > 1 {
                for (li, line) in wrap_text.iter().enumerate() {
                    draw_text_fit(line,
                        px + 12.0 * fr.s,
                        py + li as f32 * 16.0 * fr.s,
                        14.5 * fr.s, tw, col);
                }
            } else {
                draw_text_fit(text, px + 12.0 * fr.s, py,
                    19.0 * fr.s, tw, col);
            }
            py += (30.0 + (lines - 1) as f32 * 16.0) * fr.s;
        }
        if false && self.progress.state == State::Play
            && crosshair_ranged(self.settings.cam_mode,
                                 self.world.boat.aboard,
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
                draw_rectangle(r.0 + 2.0 * fr.s, r.1 + 3.0 * fr.s,
                    r.2, r.3, Color::new(0.02, 0.03, 0.10, 0.40));
                draw_rectangle(r.0, r.1, r.2, r.3,
                    Color::new(0.06, 0.11, 0.38, 0.82));
                draw_rectangle(r.0, r.1, r.2, 4.0 * fr.s,
                    Color::new(0.20, 0.34, 0.70, 0.82));
                draw_rectangle_lines(r.0, r.1, r.2, r.3, 2.0 * fr.s,
                    Color::new(1.0, 1.0, 1.0, 0.65));
                draw_rectangle(r.0, r.1, 5.0 * fr.s, 5.0 * fr.s,
                    Color::new(0.91, 0.71, 0.30, 1.0));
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
                    Color::new(0.06, 0.11, 0.38, 0.82));
                draw_circle_lines(c.x, c.y, rad, 2.0 * fr.s,
                    Color::new(1.0, 1.0, 1.0, 0.65));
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
                draw_rectangle(px, py, pw, ph,
                    Color::new(0.02, 0.05, 0.10, 0.82));
                draw_rectangle_lines(px, py, pw, ph, 2.0 * fr.s,
                    Color::new(0.45, 0.95, 0.65, 0.9));
                let fps = if self.settings.perf_ms > 0.01 {
                    1000.0 / self.settings.perf_ms } else { 0.0 };
                let worst = worst_ms(&self.settings.perf_samples,
                                     self.settings.perf_t, 1.0);
                draw_text(&format!("FPS {:.0}  {:.1} ms {}",
                                   fps, self.settings.perf_ms,
                                   quality_name(
                                       self.settings.quality)),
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
                draw_rectangle(hx2 - 14.0 * fr.s, hy - 20.0 * fr.s,
                    hw + 28.0 * fr.s, 28.0 * fr.s,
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
                    draw_rectangle(cx2 - 14.0 * fr.s, hy - 62.0 * fr.s,
                        cw + 28.0 * fr.s, 32.0 * fr.s,
                        Color::new(0.14, 0.42, 0.26, 0.92));
                    draw_rectangle_lines(cx2 - 14.0 * fr.s,
                        hy - 62.0 * fr.s, cw + 28.0 * fr.s, 32.0 * fr.s,
                        2.0 * fr.s, Color::new(1.0, 0.92, 0.55, 1.0));
                    draw_text(&ctx, cx2, hy - 40.0 * fr.s,
                              20.0 * fr.s, WHITE);
                }
            } else {
            let base = if self.player.joy_id.is_some() { self.player.joy_origin } else { fr.joy_home };
            let base_a = if self.player.joy_id.is_some() { 0.30 } else { 0.16 };
            draw_circle(base.x, base.y, fr.joy_r, Color::new(0.05, 0.08, 0.25, base_a));
            draw_circle_lines(base.x, base.y, fr.joy_r, 3.0 * fr.s, Color::new(1.0, 1.0, 1.0, base_a + 0.25));
            draw_circle_lines(base.x, base.y, fr.joy_r * 0.55, 2.0 * fr.s, Color::new(1.0, 1.0, 1.0, base_a * 0.7));
            for k in 0..4 { // tick arah mata angin joystick
                let ta = k as f32 * std::f32::consts::FRAC_PI_2;
                draw_rectangle(base.x + ta.cos() * fr.joy_r * 0.86
                                   - 3.0 * fr.s,
                               base.y + ta.sin() * fr.joy_r * 0.86
                                   - 3.0 * fr.s,
                               6.0 * fr.s, 6.0 * fr.s,
                               Color::new(0.91, 0.71, 0.30,
                                          base_a + 0.30));
            }
            let knob = if self.player.joy_id.is_some() {
                base + (self.player.joy_pos - self.player.joy_origin).clamp_length_max(fr.joy_r)
            } else { base };
            draw_circle(knob.x, knob.y, 26.0 * fr.s * self.settings.btn_scale, Color::new(0.16, 0.28, 0.70, 0.62));
            draw_circle_lines(knob.x, knob.y, 26.0 * fr.s * self.settings.btn_scale, 2.5 * fr.s,
                Color::new(1.0, 1.0, 1.0, 0.80));
            draw_circle_lines(knob.x, knob.y,
                19.0 * fr.s * self.settings.btn_scale, 2.0 * fr.s,
                Color::new(0.55, 0.85, 1.0, 0.55));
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
                let r = fr.btn_r[i] * fr.s * if fr.held[i] { 0.92 } else { 1.0 };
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
                    else if fr.held[i] { 0.68 } else { 0.44 };
                draw_circle(bx + 3.0 * fr.s, by + 4.0 * fr.s, r,
                    Color::new(0.02, 0.03, 0.10, 0.35));
                draw_circle(bx, by, r, Color::new(0.06, 0.11, 0.38, a));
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
                           fr.s * (r / fr.s) / 58.0,
                           Color::new(0.95, 0.97, 1.0,
                               if cast_blocked { 0.40 }
                               else { 0.95 }));
                if i == 4 && self.companion.cmd_cd > 0.0 {
                    // overlay self.combat.cooldown perintah: cakram gelap menyusut
                    draw_circle(bx, by, r * (self.companion.cmd_cd / 7.0).clamp(0.0, 1.0),
                        Color::new(0.02, 0.03, 0.10, 0.55));
                }
                // cooldown skill: cakram + busur radial + detik.
                // Pedang Tameng/Anti-Sihir + Rage tombak cd 25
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
                        for k in 0..28 {
                            if k as f32 / 28.0 >= frac { break; }
                            let a = -std::f32::consts::FRAC_PI_2
                                + k as f32 / 28.0
                                    * std::f32::consts::TAU;
                            draw_rectangle(
                                bx + a.cos() * r * 1.06 - 2.5 * fr.s,
                                by + a.sin() * r * 1.06 - 2.5 * fr.s,
                                5.0 * fr.s, 5.0 * fr.s,
                                Color::new(1.0, 0.92, 0.55, 0.95));
                        }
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
                let fs0 = (fr.btn_r[i] * 0.36).clamp(9.5, 13.0) * fr.s;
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
}

fn main() {
    // desktop: --help/--version/--headless sebelum window dibuat
    #[cfg(not(target_os = "android"))]
    {
        let args: Vec<String> = std::env::args().skip(1).collect();
        match args.first().map(|a| a.as_str()) {
            Some("--help") | Some("-h") => {
                println!("Muse N One {} - JRPG pixel grinding monster", env!("CARGO_PKG_VERSION"));
                println!("Jalankan tanpa argumen untuk bermain (keyboard: F1 di dalam game).");
                println!("Save progres grinding: autosave 15 dtk, Lanjut di layar judul.");
                println!("Boss malam Ponggo (kuyang Gorontalo): hanya 2 desa bertanda ungu di peta, peti hadiahnya bagus.");
                println!("--headless <frame> <file.ppm> [play] [jam] [interior|obor] [preset0-2]: render offscreen wgpu.");
                return;
            }
            Some("--version") | Some("-V") => {
                println!("muse-n-one {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            Some("--headless") => {
                let frames: u32 = args.get(1).and_then(|a| a.parse().ok())
                    .unwrap_or(200);
                let path = args.get(2).map(|a| a.as_str())
                    .unwrap_or("headless.ppm");
                let play = args.get(3).map(|a| a == "play").unwrap_or(false);
                let hour: f32 = args.get(4)
                    .and_then(|a| a.parse().ok()).unwrap_or(7.0);
                let interior = args.get(5)
                    .map(|a| a == "interior").unwrap_or(false);
                let torch = args.get(5)
                    .map(|a| a == "obor").unwrap_or(false);
                let quality: u8 = args.get(6)
                    .and_then(|a| a.parse().ok()).unwrap_or(2);
                match host::run_headless(frames, path, play, hour,
                                         interior, quality, torch) {
                    Ok(msg) => println!("{msg}"),
                    Err(e) => {
                        eprintln!("headless gagal: {e}");
                        std::process::exit(1);
                    }
                }
                return;
            }
            _ => {}
        }
    }
    host::run_windowed();
}

#[cfg(test)]
mod tests;

// Entry Android: NativeActivity memanggil android_main;
// package tetap rust.pixel supaya save lama terbaca.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    host::run_android(app);
}
