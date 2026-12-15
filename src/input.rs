// Input bernama (gamedev-input-systems): aksi, bukan tombol
// mentah. Rebinding keyboard tersimpan di save; gamepad Linux
// dibaca dari joydev /dev/input/js* (std saja, tanpa dependensi
// baru -- macroquad/miniquad tidak punya API gamepad).
// Konflik rebind = TUKAR otomatis; Esc/Enter/F1/F3/F11/panah/
// angka panel ditolak (reserved, jalan pulang menu tidak bisa
// hilang). Tombol cadangan lama (J/U/K/Q/Tab/panah) tetap hidup
// selama tidak dipakai binding utama aksi lain.
use crate::*;

// indeks aksi (urutan = urutan token save `keys=`)
pub(crate) const ACT_UP: usize = 0;
pub(crate) const ACT_DOWN: usize = 1;
pub(crate) const ACT_LEFT: usize = 2;
pub(crate) const ACT_RIGHT: usize = 3;
pub(crate) const ACT_SPRINT: usize = 4;
pub(crate) const ACT_ATTACK: usize = 5;
pub(crate) const ACT_SKILL: usize = 6;
pub(crate) const ACT_SKILL2: usize = 7;
pub(crate) const ACT_HEAL: usize = 8;
pub(crate) const ACT_JUMP: usize = 9;
pub(crate) const ACT_PARRY: usize = 10;
pub(crate) const ACT_DASH: usize = 11;
pub(crate) const ACT_CONTEXT: usize = 12;
pub(crate) const ACT_HELP: usize = 13; // Bantu volley
pub(crate) const ACT_CHAR: usize = 14;
pub(crate) const ACT_BAG: usize = 15;
pub(crate) const ACT_MAP: usize = 16;
pub(crate) const ACT_SETTINGS: usize = 17;
pub(crate) const ACT_SOUND: usize = 18;
pub(crate) const ACT_OUTFIT: usize = 19;
pub(crate) const ACT_CAMRESET: usize = 20;
pub(crate) const ACT_TORCH: usize = 21;
pub(crate) const ACT_SHOULDER: usize = 22; // ganti bahu TPS
pub(crate) const ACT_LOCK: usize = 23; // lock-on soulslike
pub(crate) const ACT_TWOHAND: usize = 24; // dua tangan pedang
pub(crate) const ACT_N: usize = 25;

pub(crate) const ACT_NAMES: [&str; ACT_N] = [
    "Gerak atas", "Gerak bawah", "Gerak kiri", "Gerak kanan",
    "Sprint", "Serang", "Skill", "Skill 2 / Elemen", "Heal mage",
    "Lompat", "Parry / Block", "Dash", "Konteks", "Bantu",
    "Ganti karakter", "Tas", "Peta", "Pengaturan", "Suara",
    "Ganti pakaian", "Reset kamera", "Obor", "Ganti bahu TPS",
    "Lock-on musuh", "Dua tangan pedang",
];
pub(crate) const ACT_DEFAULT: [KeyCode; ACT_N] = [
    KeyCode::W, KeyCode::S, KeyCode::A, KeyCode::D,
    KeyCode::LeftShift, KeyCode::F, KeyCode::R, KeyCode::T,
    KeyCode::H, KeyCode::Space, KeyCode::L, KeyCode::I,
    KeyCode::G, KeyCode::E, KeyCode::C, KeyCode::B,
    KeyCode::M, KeyCode::P, KeyCode::V, KeyCode::O,
    KeyCode::Home, KeyCode::N, KeyCode::X, KeyCode::Z,
    KeyCode::Y,
];
// tombol cadangan tetap per aksi (None = tidak ada)
pub(crate) fn act_alt(a: usize) -> Option<KeyCode> {
    match a {
        ACT_ATTACK => Some(KeyCode::J),
        ACT_SKILL => Some(KeyCode::U),
        ACT_HELP => Some(KeyCode::K),
        ACT_BAG => Some(KeyCode::Q),
        ACT_SPRINT => Some(KeyCode::RightShift),
        _ => None,
    }
}

// tombol yang boleh di-bind: huruf, tanda baca, Space/Shift/
// Ctrl/Tab/Home/End/PgUp/PgDn/Insert/Delete/Backspace.
// Reserved (ditolak): Esc, Enter, F1-F12, panah (navigasi
// panel + gerak cadangan), angka 0-9 (pilihan sosial/Tas),
// Alt (Alt+Enter layar penuh), Super/Menu.
pub(crate) fn key_bindable(k: KeyCode) -> bool {
    use KeyCode::*;
    matches!(k, A|B|C|D|E|F|G|H|I|J|K|L|M|N|O|P|Q|R|S|T|U|V|W|X|Y|Z
        | Space | Tab | Backspace | Insert | Delete | PageUp
        | PageDown | Home | End | LeftShift | RightShift
        | LeftControl | RightControl | Apostrophe | Comma
        | Minus | Period | Slash | Semicolon | Equal
        | LeftBracket | Backslash | RightBracket | GraveAccent)
}

pub(crate) fn key_name(k: KeyCode) -> &'static str {
    use KeyCode::*;
    match k {
        A=>"A",B=>"B",C=>"C",D=>"D",E=>"E",F=>"F",G=>"G",H=>"H",
        I=>"I",J=>"J",K=>"K",L=>"L",M=>"M",N=>"N",O=>"O",P=>"P",
        Q=>"Q",R=>"R",S=>"S",T=>"T",U=>"U",V=>"V",W=>"W",X=>"X",
        Y=>"Y",Z=>"Z", Space=>"Space", Tab=>"Tab",
        Backspace=>"Backspace", Insert=>"Insert", Delete=>"Delete",
        PageUp=>"PgUp", PageDown=>"PgDn", Home=>"Home", End=>"End",
        LeftShift=>"Shift Kiri", RightShift=>"Shift Kanan",
        LeftControl=>"Ctrl Kiri", RightControl=>"Ctrl Kanan",
        Apostrophe=>"'", Comma=>",", Minus=>"-", Period=>".",
        Slash=>"/", Semicolon=>";", Equal=>"=",
        LeftBracket=>"[", Backslash=>"\\", RightBracket=>"]",
        GraveAccent=>"`", Escape=>"Esc", Enter=>"Enter",
        Back=>"Back", CapsLock=>"CapsLock",
        ScrollLock=>"ScrollLock", NumLock=>"NumLock",
        PrintScreen=>"PrintScreen", Pause=>"Pause",
        LeftAlt=>"Alt Kiri", RightAlt=>"Alt Kanan",
        LeftSuper=>"Super Kiri", RightSuper=>"Super Kanan",
        Menu=>"Menu", World1=>"World1", World2=>"World2",
        F25=>"F25", Unknown=>"Tombol tak dikenal", Key0=>"0",Key1=>"1",Key2=>"2",Key3=>"3",
        Key4=>"4",Key5=>"5",Key6=>"6",Key7=>"7",Key8=>"8",
        Key9=>"9", F1=>"F1",F2=>"F2",F3=>"F3",F4=>"F4",F5=>"F5",
        F6=>"F6",F7=>"F7",F8=>"F8",F9=>"F9",F10=>"F10",
        F11=>"F11",F12=>"F12",
        Kp0=>"Num0",Kp1=>"Num1",Kp2=>"Num2",Kp3=>"Num3",
        Kp4=>"Num4",Kp5=>"Num5",Kp6=>"Num6",Kp7=>"Num7",
        Kp8=>"Num8",Kp9=>"Num9", KpDecimal=>"Num.",
        KpDivide=>"Num/", KpMultiply=>"Num*",
        KpSubtract=>"Num-", KpAdd=>"Num+", KpEnter=>"NumEnter",
        KpEqual=>"Num=",
        // sentinel gamepad Android saja; desktop = F13..F24 asli
        #[cfg(target_os = "android")]
        F13=>"Pad A", #[cfg(target_os = "android")]
        F14=>"Pad B", #[cfg(target_os = "android")]
        F15=>"Pad X", #[cfg(target_os = "android")]
        F16=>"Pad Y", #[cfg(target_os = "android")]
        F17=>"Pad LB", #[cfg(target_os = "android")]
        F18=>"Pad RB", #[cfg(target_os = "android")]
        F19=>"Pad LT", #[cfg(target_os = "android")]
        F20=>"Pad RT", #[cfg(target_os = "android")]
        F21=>"Pad Back", #[cfg(target_os = "android")]
        F22=>"Pad Start", #[cfg(target_os = "android")]
        F23=>"Pad L3", #[cfg(target_os = "android")]
        F24=>"Pad R3",
        #[cfg(not(target_os = "android"))]
        F13=>"F13", #[cfg(not(target_os = "android"))]
        F14=>"F14", #[cfg(not(target_os = "android"))]
        F15=>"F15", #[cfg(not(target_os = "android"))]
        F16=>"F16", #[cfg(not(target_os = "android"))]
        F17=>"F17", #[cfg(not(target_os = "android"))]
        F18=>"F18", #[cfg(not(target_os = "android"))]
        F19=>"F19", #[cfg(not(target_os = "android"))]
        F20=>"F20", #[cfg(not(target_os = "android"))]
        F21=>"F21", #[cfg(not(target_os = "android"))]
        F22=>"F22", #[cfg(not(target_os = "android"))]
        F23=>"F23", #[cfg(not(target_os = "android"))]
        F24=>"F24",
        Up=>"Panah Atas", Down=>"Panah Bawah",
        Left=>"Panah Kiri", Right=>"Panah Kanan",
    }
}
pub(crate) fn key_from_name(s: &str) -> Option<KeyCode> {
    // nama simpan = key_name tanpa spasi untuk modifier
    let k = match s.trim() {
        "Space"=>KeyCode::Space, "Tab"=>KeyCode::Tab,
        "Backspace"=>KeyCode::Backspace, "Insert"=>KeyCode::Insert,
        "Delete"=>KeyCode::Delete, "PgUp"=>KeyCode::PageUp,
        "PgDn"=>KeyCode::PageDown, "Home"=>KeyCode::Home,
        "End"=>KeyCode::End, "ShiftL"=>KeyCode::LeftShift,
        "ShiftR"=>KeyCode::RightShift, "CtrlL"=>KeyCode::LeftControl,
        "CtrlR"=>KeyCode::RightControl, "'"=>KeyCode::Apostrophe,
        // "Comma", bukan ",": koma pemisah token save
        "Comma"=>KeyCode::Comma, "-"=>KeyCode::Minus,
        "."=>KeyCode::Period, "/"=>KeyCode::Slash,
        ";"=>KeyCode::Semicolon, "="=>KeyCode::Equal,
        "["=>KeyCode::LeftBracket, "\\"=>KeyCode::Backslash,
        "]"=>KeyCode::RightBracket, "`"=>KeyCode::GraveAccent,
        t if t.len() == 1 => {
            let c = t.as_bytes()[0];
            if c.is_ascii_uppercase() {
                // A..Z berurutan di enum miniquad? tidak
                // dijamin: tabel eksplisit lewat key_name
                (0..26).find_map(|i| {
                    let k = [KeyCode::A,KeyCode::B,KeyCode::C,
                        KeyCode::D,KeyCode::E,KeyCode::F,KeyCode::G,
                        KeyCode::H,KeyCode::I,KeyCode::J,KeyCode::K,
                        KeyCode::L,KeyCode::M,KeyCode::N,KeyCode::O,
                        KeyCode::P,KeyCode::Q,KeyCode::R,KeyCode::S,
                        KeyCode::T,KeyCode::U,KeyCode::V,KeyCode::W,
                        KeyCode::X,KeyCode::Y,KeyCode::Z][i];
                    if key_name(k) == t { Some(k) } else { None }
                })?
            } else { return None; }
        }
        _ => return None,
    };
    if key_bindable(k) { Some(k) } else { None }
}
fn key_save_name(k: KeyCode) -> &'static str {
    match k {
        KeyCode::LeftShift => "ShiftL",
        KeyCode::RightShift => "ShiftR",
        KeyCode::LeftControl => "CtrlL",
        KeyCode::RightControl => "CtrlR",
        KeyCode::Comma => "Comma",
        _ => key_name(k),
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Bindings(pub(crate) [KeyCode; ACT_N]);
impl Default for Bindings {
    fn default() -> Self { Bindings(ACT_DEFAULT) }
}
impl Bindings {
    pub(crate) fn serialize(&self) -> String {
        self.0.iter().map(|k| key_save_name(*k))
            .collect::<Vec<_>>().join(",")
    }
    // parse defensif: token sah unik pertama menang persis;
    // token rusak/reserved/duplikat = aksi itu memakai
    // bawaannya bila belum diambil token sah lain, selain itu
    // sisa tombol bawaan yang belum terpakai (urutan aksi).
    // Hasil selalu unik walau save diedit tangan; save lama
    // tanpa field = bawaan (pemanggil).
    pub(crate) fn parse(s: &str) -> Bindings {
        let mut want: [Option<KeyCode>; ACT_N] = [None; ACT_N];
        for (a, tok) in s.split(',').take(ACT_N).enumerate() {
            if let Some(k) = key_from_name(tok) {
                if !want.contains(&Some(k)) { want[a] = Some(k); }
            }
        }
        let mut out: [Option<KeyCode>; ACT_N] = want;
        for a in 0..ACT_N {
            if out[a].is_none()
                && !out.contains(&Some(ACT_DEFAULT[a])) {
                out[a] = Some(ACT_DEFAULT[a]);
            }
        }
        // sisa aksi (bawaannya diambil token sah) menerima
        // sisa tombol bawaan; jumlahnya selalu sama karena
        // ACT_DEFAULT unik.
        let spare: Vec<KeyCode> = ACT_DEFAULT.iter().copied()
            .filter(|k| !out.contains(&Some(*k))).collect();
        let mut spare = spare.into_iter();
        for a in 0..ACT_N {
            if out[a].is_none() { out[a] = spare.next(); }
        }
        Bindings(out.map(|k| k.unwrap_or(KeyCode::Space)))
    }
    // tukar bila bentrok; tombol sama = tidak berubah.
    // Mengembalikan aksi yang tertukar (untuk pesan UI).
    pub(crate) fn rebind(&mut self, a: usize, k: KeyCode)
        -> Option<usize> {
        if a >= ACT_N || !key_bindable(k) || self.0[a] == k {
            return None;
        }
        let other = (0..ACT_N).find(|&i| i != a && self.0[i] == k);
        if let Some(o) = other {
            self.0[o] = self.0[a];
        }
        self.0[a] = k;
        other
    }
    pub(crate) fn alt_active(&self, a: usize) -> Option<KeyCode> {
        // cadangan mati bila tombolnya kini binding utama aksi
        // lain (satu tombol tidak memicu dua aksi)
        act_alt(a).filter(|k| !self.0.contains(k))
    }
}

// label tombol aksi untuk hint/panel: utama + cadangan yang
// BENAR-BENAR masih aktif (alt_active), bukan teks tetap.
// Tas juga punya cadangan Tab selama Tab bukan binding utama.
pub(crate) fn key_label(b: &Bindings, a: usize) -> String {
    let mut s = key_name(b.0[a]).to_string();
    if let Some(alt) = b.alt_active(a) {
        s += &format!(" / {}", key_name(alt));
    }
    if a == ACT_BAG && !b.0.contains(&KeyCode::Tab) {
        s += " / Tab";
    }
    s
}
// nama pendek hint/panel sempit
pub(crate) fn key_name_short(k: KeyCode) -> &'static str {
    match k {
        KeyCode::LeftShift => "ShiftL",
        KeyCode::RightShift => "ShiftR",
        KeyCode::LeftControl => "CtrlL",
        KeyCode::RightControl => "CtrlR",
        KeyCode::Backspace => "Bksp",
        KeyCode::PageUp => "PgUp", KeyCode::PageDown => "PgDn",
        _ => key_name(k),
    }
}
pub(crate) fn alt_suffix(b: &Bindings, a: usize) -> String {
    b.alt_active(a).map_or(String::new(),
        |k| format!("/{}", key_name(k)))
}

// capture rebind: kandidat yang dipindai is_key_pressed satu
// per satu (deterministik, tanpa clone HashSet). Sentinel
// gamepad sengaja tidak ada: tombol pad ditolak terpisah.
pub(crate) const CAPTURE_KEYS: [KeyCode; 122] = {
    use KeyCode::*;
    [A,B,C,D,E,F,G,H,I,J,K,L,M,N,O,P,Q,R,S,T,U,V,W,X,Y,Z,
     Space,Tab,Backspace,Insert,Delete,PageUp,PageDown,Home,
     End,LeftShift,RightShift,LeftControl,RightControl,
     Apostrophe,Comma,Minus,Period,Slash,Semicolon,Equal,
     LeftBracket,Backslash,RightBracket,GraveAccent,
     Escape,Enter,Back,Up,Down,Left,Right,
     Key0,Key1,Key2,Key3,Key4,Key5,Key6,Key7,Key8,Key9,
     F1,F2,F3,F4,F5,F6,F7,F8,F9,F10,F11,F12,
     F13,F14,F15,F16,F17,F18,F19,F20,F21,F22,F23,F24,
     LeftAlt,RightAlt,LeftSuper,RightSuper,Menu,
     CapsLock,ScrollLock,NumLock,PrintScreen,Pause,
     Kp0,Kp1,Kp2,Kp3,Kp4,Kp5,Kp6,Kp7,Kp8,Kp9,KpDecimal,
     KpDivide,KpMultiply,KpSubtract,KpAdd,KpEnter,KpEqual,
     World1,World2,F25,Unknown]
};
pub(crate) fn is_modifier(k: KeyCode) -> bool {
    use KeyCode::*;
    matches!(k, LeftShift|RightShift|LeftControl|RightControl
        | LeftAlt|RightAlt|LeftSuper|RightSuper)
}
// pilihan capture dari tombol yang ditekan frame ini:
// Esc/Back = batal (menang atas semua); modifier diabaikan
// bila ada tombol non-modifier di frame yang sama (Shift+F
// mengikat F, bukan Shift); sisanya urutan CAPTURE_KEYS.
pub(crate) fn capture_pick(pressed: &[KeyCode])
    -> Option<KeyCode> {
    if pressed.contains(&KeyCode::Escape) {
        return Some(KeyCode::Escape);
    }
    if pressed.contains(&KeyCode::Back) {
        return Some(KeyCode::Back);
    }
    let mut modifier = None;
    for k in CAPTURE_KEYS {
        if !pressed.contains(&k) { continue; }
        if is_modifier(k) {
            if modifier.is_none() { modifier = Some(k); }
        } else {
            return Some(k);
        }
    }
    modifier
}

// repeat navigasi menu saja (bukan gerak/gameplay): tepi
// pertama langsung, lalu jeda, lalu berulang berkala.
// Angka pilihan agent.
pub(crate) const NAV_REPEAT_DELAY: f32 = 0.35;
pub(crate) const NAV_REPEAT_RATE: f32 = 0.09;
#[derive(Clone, Copy)]
pub(crate) struct NavRepeat {
    held: [bool; 4],
    next: [f32; 4],
    // baseline ditahan = belum bersenjata sampai dilepas:
    // arah gerak yang ditahan saat panel dibuka / pad
    // dicolok tidak menggerakkan menu sendiri
    armed: [bool; 4],
}
impl Default for NavRepeat {
    fn default() -> Self {
        NavRepeat { held: [false; 4],
                    next: [NAV_REPEAT_DELAY; 4],
                    armed: [true; 4] }
    }
}
impl NavRepeat {
    // baseline saat panel/gamepad baru muncul: arah yang
    // sedang ditahan tidak menembak tepi palsu
    pub(crate) fn reset(&mut self, held: [bool; 4]) {
        self.held = held;
        self.next = [NAV_REPEAT_DELAY; 4];
        self.armed = held.map(|h| !h);
    }
    pub(crate) fn step(&mut self, held: [bool; 4], dt: f32)
        -> [bool; 4] {
        let mut edge = [false; 4];
        for i in 0..4 {
            if !held[i] { self.armed[i] = true; }
            if held[i] && !self.held[i] && self.armed[i] {
                edge[i] = true;
                self.next[i] = NAV_REPEAT_DELAY;
            } else if held[i] && self.armed[i] {
                self.next[i] -= dt.max(0.0);
                if self.next[i] <= 0.0 {
                    edge[i] = true;
                    self.next[i] += NAV_REPEAT_RATE;
                    if self.next[i] <= 0.0 {
                        self.next[i] = NAV_REPEAT_RATE;
                    }
                }
            }
        }
        self.held = held;
        edge
    }
}

// --- gamepad (joydev Linux, tata letak Xbox) ---
// tombol: 0 A 1 B 2 X 3 Y 4 LB 5 RB 6 Back 7 Start 8 Guide
// 9 L3 10 R3; virtual 16 LT 17 RT (sumbu trigger > 0,5).
// sumbu: 0 LX 1 LY 2 LT 3 RX 4 RY 5 RT 6 DpadX 7 DpadY.
pub(crate) const PAD_DEADZONE: f32 = 0.18; // pilihan agent
#[cfg(any(test, target_os = "linux"))]
pub(crate) const PAD_TRIGGER: f32 = 0.5; // pilihan agent
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(crate) struct PadState {
    pub(crate) axes: [f32; 8],
    pub(crate) buttons: u32, // bit per tombol (+16/17 trigger)
    pub(crate) connected: bool,
}
impl PadState {
    #[cfg(test)]
    pub(crate) fn down(&self, b: u8) -> bool {
        self.connected && self.buttons & (1u32 << b) != 0
    }
    // satu event joydev 8 byte: u32 waktu, i16 nilai, u8 tipe,
    // u8 nomor. Tipe & 0x7f: 1 tombol, 2 sumbu; bit 0x80 =
    // event init (keadaan awal saat colok, tetap diterapkan).
#[cfg(any(test, target_os = "linux"))]
    pub(crate) fn apply_event(&mut self, ev: [u8; 8]) -> bool {
        let value = i16::from_le_bytes([ev[4], ev[5]]);
        let (kind, num) = (ev[6] & 0x7f, ev[7] as usize);
        match kind {
            // hanya tombol Xbox dikenal; 8 Guide + 11..15
            // fisik diabaikan (11..14 virtual dpad, 15 bebas)
            1 if num < 11 && num != 8 => {
                if value != 0 { self.buttons |= 1u32 << num; }
                else { self.buttons &= !(1u32 << num); }
                true
            }
            2 if num < 8 => {
                // -32768..32767 -> -1..1 (clamp diagonal >1)
                self.axes[num] = (value as f32 / 32767.0)
                    .clamp(-1.0, 1.0);
                // trigger virtual LT/RT hysteresis: tekan
                // >0,55 lepas <0,40, jitter di tengah diam
                for (ax, bit) in [(2usize, 16u8), (5, 17)] {
                    let was = self.buttons & (1u32 << bit) != 0;
                    let on = if was { self.axes[ax] >= 0.40 }
                             else { self.axes[ax] > 0.55 };
                    if on { self.buttons |= 1u32 << bit; }
                    else { self.buttons &= !(1u32 << bit); }
                }
                true
            }
            _ => false,
        }
    }
    pub(crate) fn stick(&self, x: usize, y: usize) -> Vec2 {
        deadzone(vec2(self.axes[x], self.axes[y]), PAD_DEADZONE)
    }
    pub(crate) fn left_stick(&self) -> Vec2 { self.stick(0, 1) }
    pub(crate) fn right_stick(&self) -> Vec2 { self.stick(3, 4) }
    // navigasi dengan hysteresis stik: masuk >0,55, lepas
    // <0,40 (dpad digital tetap >0,5) supaya stik di tepi
    // ambang tidak flicker arah menu
    pub(crate) fn nav_hyst(&self, prev: [bool; 4]) -> [bool; 4] {
        if !self.connected { return [false; 4]; }
        let (lx, ly) = (self.axes[0], self.axes[1]);
        let t = |was: bool| if was { 0.40 } else { 0.55 };
        [self.axes[7] < -0.5 || ly < -t(prev[0]),
         self.axes[7] > 0.5 || ly > t(prev[1]),
         self.axes[6] < -0.5 || lx < -t(prev[2]),
         self.axes[6] > 0.5 || lx > t(prev[3])]
    }
}
// deadzone radial + rescale (input-systems): di dalam = nol,
// tepi = 0, penuh = 1, diagonal tidak lebih cepat.
pub(crate) fn deadzone(v: Vec2, dead: f32) -> Vec2 {
    if !(dead >= 0.0 && dead < 1.0) || !v.x.is_finite()
        || !v.y.is_finite() {
        return vec2(0.0, 0.0);
    }
    let mag = v.length();
    if mag <= dead { return vec2(0.0, 0.0); }
    let scaled = ((mag - dead) / (1.0 - dead)).min(1.0);
    v / mag * scaled
}
// aksi -> tombol gamepad (None = stik/panah saja)
pub(crate) fn pad_button(a: usize) -> Option<u8> {
    Some(match a {
        ACT_ATTACK => 2,   // X
        ACT_SKILL => 5,    // RB
        ACT_SKILL2 => 17,  // RT
        ACT_HEAL => 11,    // virtual: Dpad atas (lihat poll)
        ACT_JUMP => 0,     // A
        ACT_PARRY => 4,    // LB
        ACT_DASH => 1,     // B
        ACT_CONTEXT => 3,  // Y
        ACT_HELP => 16,    // LT
        ACT_CHAR => 10,    // R3
        ACT_BAG => 6,      // Back
        ACT_MAP => 12,     // virtual: Dpad kanan
        ACT_SETTINGS => 7, // Start
        ACT_SOUND => 13,   // virtual: Dpad kiri
        ACT_OUTFIT => 14,  // virtual: Dpad bawah
        ACT_CAMRESET => 9, // L3
        // ACT_SHOULDER/ACT_TORCH/ACT_LOCK: tidak ada tombol
        // pad bebas (R3 = ganti karakter, bukan lock-on)
        // (semua bit Xbox+dpad virtual terpakai; Guide 8
        // diabaikan) = None, label panel menyebutnya jujur.
        // ACT_SPRINT: stik mentok = sprint bertahap aturan
        // rim yang sama dengan joystick sentuh, bukan tombol
        _ => return None,
    })
}
pub(crate) fn pad_button_name(b: u8) -> &'static str {
    match b {
        0=>"A",1=>"B",2=>"X",3=>"Y",4=>"LB",5=>"RB",6=>"Back",
        7=>"Start",9=>"L3",10=>"R3",11=>"Dpad Atas",
        12=>"Dpad Kanan",13=>"Dpad Kiri",14=>"Dpad Bawah",
        16=>"LT",17=>"RT", _=>"?",
    }
}
// bit virtual dpad/sprint dari sumbu (dipanggil sesudah poll)
#[cfg(any(test, target_os = "linux"))]
pub(crate) fn pad_virtual_bits(p: &PadState) -> u32 {
    let mut bits = 0u32;
    if p.axes[7] < -0.5 { bits |= 1 << 11; }
    if p.axes[6] > 0.5 { bits |= 1 << 12; }
    if p.axes[6] < -0.5 { bits |= 1 << 13; }
    if p.axes[7] > 0.5 { bits |= 1 << 14; }
    bits
}

// sentinel gamepad Android: BUTTON_* dipetakan patch
// miniquad ke KeyCode F13..F24 yang tidak dipakai keyboard
// game, BUKAN ke tombol bawaan aksi. Jadi aksi gamepad
// mengikuti pad_button() apa pun rebind keyboard-nya,
// capture bisa menolak tombol pad, dan B = kembali di menu
// (dash di gameplay). Stik analog Android tetap tidak ada.
pub(crate) fn android_pad_key(bit: u8) -> Option<KeyCode> {
    Some(match bit {
        0 => KeyCode::F13, 1 => KeyCode::F14, 2 => KeyCode::F15,
        3 => KeyCode::F16, 4 => KeyCode::F17, 5 => KeyCode::F18,
        16 => KeyCode::F19, 17 => KeyCode::F20,
        6 => KeyCode::F21, 7 => KeyCode::F22,
        9 => KeyCode::F23, 10 => KeyCode::F24,
        _ => return None,
    })
}
pub(crate) fn android_pad_button(k: KeyCode) -> Option<u8> {
    [0u8, 1, 2, 3, 4, 5, 6, 7, 9, 10, 16, 17].into_iter()
        .find(|b| android_pad_key(*b) == Some(k))
}
// label [pad ..] hanya untuk tombol yang benar-benar ada di
// platform itu: Android tanpa dpad virtual/sprint stik
pub(crate) fn pad_label_available(bit: u8, android: bool)
    -> bool {
    !android || android_pad_key(bit).is_some()
}

// hasil satu poll gamepad Linux
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct PadPoll {
    // bit yang baru ditekan selama poll, termasuk tekan+lepas
    // cepat di antara frame (terakumulasi per event)
    pub(crate) pressed: u32,
    // aktivitas nyata pemain: tekan tombol atau sumbu melewati
    // deadzone/ambang (drift kecil tidak mencuri petunjuk)
    pub(crate) active: bool,
    pub(crate) just_connected: bool,
    pub(crate) disconnected: bool,
    pub(crate) device_lost: bool, // satu device hilang
}

#[cfg(any(test, target_os = "linux"))]
pub(crate) const PAD_MAX_EVENTS: usize = 64; // per frame/device
// ambil maks `cap` event 8-byte dari buffer; sisa byte
// (event berlebih + potongan parsial) tetap di buffer untuk
// frame berikut, jadi baca parsial tidak menggeser alignment
#[cfg(any(test, target_os = "linux"))]
pub(crate) fn drain_pad_events(pending: &mut Vec<u8>, cap: usize)
    -> Vec<[u8; 8]> {
    let n = (pending.len() / 8).min(cap);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let mut e = [0u8; 8];
        e.copy_from_slice(&pending[i * 8..i * 8 + 8]);
        out.push(e);
    }
    pending.drain(..n * 8);
    out
}
// terapkan satu event ke state device: bit virtual ikut
// sumbu; event init (bit 0x80) hanya baseline keadaan, tidak
// menghasilkan tepi tekan/aktivitas. Transisi 0->1 non-init
// terakumulasi ke `pressed` walau lepas lagi di poll sama.
#[cfg(any(test, target_os = "linux"))]
pub(crate) fn apply_pad_event(pad: &mut PadState, ev: [u8; 8],
                              pressed: &mut u32,
                              active: &mut bool) {
    let init = ev[6] & 0x80 != 0;
    let before = pad.buttons;
    if !pad.apply_event(ev) { return; }
    pad.buttons = (pad.buttons & !(0b11111 << 11))
        | pad_virtual_bits(pad);
    if init { return; }
    let new = pad.buttons & !before;
    *pressed |= new;
    if new != 0 { *active = true; }
    if ev[6] & 0x7f == 2 {
        let v = pad.axes[(ev[7] as usize).min(7)];
        let over = match ev[7] {
            0 | 1 | 3 | 4 => v.abs() > PAD_DEADZONE,
            2 | 5 => v > PAD_TRIGGER,
            _ => v.abs() > 0.5,
        };
        if over { *active = true; }
    }
}
// gabung beberapa pad: tombol OR; sumbu stik/dpad = nilai
// absolut terbesar, trigger = nilai terbesar (istirahat -1
// pad lain tidak menelan trigger yang ditekan)
#[cfg(any(test, target_os = "linux"))]
pub(crate) fn merge_pad_states(states: &[PadState]) -> PadState {
    let mut out = PadState::default();
    out.axes[2] = -1.0;
    out.axes[5] = -1.0; // trigger istirahat -1
    for st in states {
        if !st.connected { continue; }
        out.connected = true;
        out.buttons |= st.buttons;
        for i in 0..8 {
            out.axes[i] = if i == 2 || i == 5 {
                out.axes[i].max(st.axes[i])
            } else if st.axes[i].abs() > out.axes[i].abs() {
                st.axes[i]
            } else { out.axes[i] };
        }
    }
    out
}
// device js akselerometer bukan gamepad; jangan ikut gabung
#[cfg(any(test, target_os = "linux"))]
pub(crate) fn pad_name_ok(name: &str) -> bool {
    !name.to_ascii_lowercase().contains("accelerometer")
}

// pembaca joydev non-blocking (Linux saja; Android tombol
// gamepad masuk lewat sentinel F13..F24 patch miniquad).
// Semua /dev/input/js0..3 yang bisa dibuka digabung, jadi
// pad kedua / js0 yang bukan pad tidak mengunci selamanya.
#[cfg(target_os = "linux")]
struct PadDevice {
    idx: usize,
    file: std::fs::File,
    state: PadState,
    pending: Vec<u8>,
    age: f32,
    announced: bool,
}
pub(crate) struct PadReader {
    #[cfg(target_os = "linux")]
    devices: Vec<PadDevice>,
    #[cfg(target_os = "linux")]
    was_connected: bool,
    retry_t: f32,
    // ada js* tapi tidak boleh dibaca: panel/README memberi
    // petunjuk izin (grup input) alih-alih diam
    pub(crate) permission_denied: bool,
}
impl PadReader {
    pub(crate) fn new() -> PadReader {
        PadReader {
            #[cfg(target_os = "linux")]
            devices: Vec::new(),
            #[cfg(target_os = "linux")]
            was_connected: false,
            retry_t: 0.0,
            permission_denied: false,
        }
    }
    // poll per frame: maks PAD_MAX_EVENTS event per device,
    // sisa antrean kernel/buffer untuk frame berikut. Pindai
    // device baru tiap 2 dtk (pilihan agent); putus =
    // pindai ulang segera frame berikut.
    pub(crate) fn poll(&mut self, pad: &mut PadState, dt: f32)
        -> PadPoll {
        #[cfg(target_os = "linux")]
        {
            use std::io::Read;
            use std::os::unix::fs::OpenOptionsExt;
            let mut out = PadPoll::default();
            self.retry_t -= dt;
            if self.retry_t <= 0.0 {
                self.retry_t = 2.0;
                let mut denied = false;
                for i in 0..4 {
                    if self.devices.iter().any(|d| d.idx == i) {
                        continue;
                    }
                    if let Ok(name) = std::fs::read_to_string(
                        format!("/sys/class/input/js{i}/device/name")) {
                        if !pad_name_ok(&name) { continue; }
                    }
                    // O_NONBLOCK = 0o4000 di Linux
                    match std::fs::OpenOptions::new().read(true)
                        .custom_flags(0o4000)
                        .open(format!("/dev/input/js{i}")) {
                        Ok(f) => {
                            self.devices.push(PadDevice {
                                idx: i, file: f,
                                state: PadState {
                                    connected: true,
                                    ..Default::default() },
                                pending: Vec::new(), age: 0.0,
                                announced: false,
                            });
                            // just_connected hanya sesudah
                            // device selamat satu poll baca
                            // (device EOF seketika tidak
                            // membekukan navigasi menu)
                        }
                        Err(e) if e.kind()
                            == std::io::ErrorKind::PermissionDenied => {
                            denied = true;
                        }
                        Err(_) => {}
                    }
                }
                self.permission_denied =
                    denied && self.devices.is_empty();
            }
            let mut dead: Vec<usize> = Vec::new();
            for dev in self.devices.iter_mut() {
                dev.age += dt;
                // baca sekali, terbatas: kelebihan event tetap
                // di antrean kernel, bukan menahan frame
                let want = (PAD_MAX_EVENTS * 8)
                    .saturating_sub(dev.pending.len());
                if want > 0 {
                    let mut buf = vec![0u8; want];
                    match dev.file.read(&mut buf) {
                        Ok(0) => dead.push(dev.idx), // EOF dicabut
                        Ok(n) => {
                            buf.truncate(n);
                            dev.pending.extend_from_slice(&buf);
                        }
                        Err(e) if e.kind()
                            == std::io::ErrorKind::WouldBlock
                            || e.kind()
                            == std::io::ErrorKind::Interrupted => {}
                        Err(_) => dead.push(dev.idx),
                    }
                }
                for ev in drain_pad_events(&mut dev.pending,
                                           PAD_MAX_EVENTS) {
                    apply_pad_event(&mut dev.state, ev,
                                    &mut out.pressed,
                                    &mut out.active);
                }
            }
            if !dead.is_empty() {
                out.device_lost = self.devices.iter()
                    .any(|d| dead.contains(&d.idx) && d.announced);
                let young = self.devices.iter()
                    .any(|d| dead.contains(&d.idx) && d.age < 0.5);
                self.devices.retain(|d| !dead.contains(&d.idx));
                // device mati seketika: backoff 2 dtk, bukan
                // buka-ulang tiap frame; cabut normal: segera
                self.retry_t = if young { 2.0 } else { 0.0 };
            }
            // umumkan hanya device baru yang masih hidup
            // sesudah baca poll ini (EOF seketika diam)
            for dev in self.devices.iter_mut() {
                if !dev.announced {
                    dev.announced = true;
                    out.just_connected = true;
                }
            }
            let states: Vec<PadState> =
                self.devices.iter().map(|d| d.state).collect();
            *pad = merge_pad_states(&states);
            out.disconnected =
                self.was_connected && self.devices.is_empty();
            self.was_connected = !self.devices.is_empty();
            out
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (pad, dt);
            self.retry_t = 0.0;
            PadPoll::default()
        }
    }
}
