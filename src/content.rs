// Konten grinding: senjata, dialog warga, ekonomi warung, quest.
pub(crate) const WEAPONS: [(&str, &str); 4] = [
    ("Greatsword", "Greatsword dua tangan; Tusuk + Benteng Baja + Anti-Sihir (+1 bilah)"),
    ("Tombak", "dragonslayer & tameng Souls; 1T poke, 2T Partizan; Terjang (stagger) + Rage (warcry)"),
    ("Panah", "combo kipas + varian arah; Api + Rage"),
    ("Sihir", "5 elemen, cast varian arah, heal; tanpa Rage"),
];
// tombak + panah dikunci dulu atas perintah user (2026-12-18):
// kode/spek/upgrade tetap ada, tinggal balik false untuk buka lagi
pub(crate) const WEAPON_LOCKED: [bool; 4] =
    [false, true, true, false];
pub(crate) fn weapon_locked(i: usize) -> bool {
    WEAPON_LOCKED.get(i).copied().unwrap_or(true)
}
// senjata terkunci dari save lama migrasi aman ke pedang
pub(crate) fn weapon_allowed(i: usize) -> usize {
    if weapon_locked(i) { 0 } else { i }
}
// indeks state/save/input ke array tetap: clamp, jangan panic
// (crash strip HP: len 5 index 14 dari build lama)
pub(crate) fn idx_clamp(i: usize, len: usize) -> usize {
    if len == 0 { 0 } else { i.min(len - 1) }
}
// nama desa node PCG (minimap + fast travel); indeks node deterministik
// per seed, nama mengikuti urutan node supaya bisa dibagikan pemain
pub(crate) const VILLAGE_NAMES: [&str; 17] = [
    "Limboto", "Kayubulan", "Pentadio Barat", "Telaga Biru", "Telaga",
    "Barat Laut", "Timur Laut", "Barat Danau", "Dermaga Selatan", "Bongoime",
    "Dutohe", "Suwawa", "Ulanta", "Moutong", "Tilongkabila", "Bube", "Luwoo",
];
pub(crate) fn village_name(i: usize) -> &'static str {
    VILLAGE_NAMES[i % VILLAGE_NAMES.len()]
}
// label tujuan fast-travel/discovery yang akurat: dest 0
// hub dermaga, 1 Kota Limboto, 9 Dermaga Selatan, sisanya
// desa node.
pub(crate) fn node_place_label(dest: usize) -> String {
    match dest {
        0 => "Dermaga Danau Limboto".into(),
        1 => "Kota Limboto".into(),
        5 => "Telaga".into(),
        9 => "Dermaga Selatan".into(),
        _ => format!("Desa {}", village_name(dest - 1)),
    }
}
// objektif HUD quest fase: tahap yang SEDANG berjalan
// (terbaru dulu) menang atas quest belum mulai, supaya
// progres Fase 5 tidak tertutup objektif Fase 3/4.
pub(crate) fn quest_objective(f3: u8, f4: u8, f5: u8, f6: u8)
    -> Option<&'static str> {
    if (1..FASE6_DONE).contains(&f6) { return fase6_objective(f6); }
    if (1..FASE5_DONE).contains(&f5) { return fase5_objective(f5); }
    if (1..FASE4_DONE).contains(&f4) { return fase4_objective(f4); }
    if f3 < FASE3_DONE { return fase3_objective(f3); }
    if f4 < FASE4_DONE { return fase4_objective(f4); }
    if f5 < FASE5_DONE { return fase5_objective(f5); }
    fase6_objective(f6)
}

// ---- penghuni interior + toko (dialogue-systems: data, bukan kode;
// rpg: harga dari pacing hasil masak/memancing yang sudah ada).
// 3 bahan dimasak +3 HP, 2 ikan dimasak +4 HP, HP maks naik per level.
// Koin hanya lahir dari menjual surplus; harga beli > harga jual item
// yang sama dan makanan beli lebih mahal dari nilai jual bahannya,
// jadi tidak ada putaran uang tak terbatas (dites).
pub(crate) const HARGA_JUAL_BAHAN: i32 = 2;
pub(crate) const HARGA_JUAL_IKAN: i32 = 3;
// daging mentah: jual 4 (di atas ikan 3, hasil buru berisiko),
// masak 2 -> +5 HP. Tidak dijual warung, jadi tidak ada
// putaran beli-jual; gerombolan 6 maks 6 daging = 24 koin.
pub(crate) const HARGA_JUAL_DAGING: i32 = 4;
pub(crate) const RESEP_DAGING: i32 = 2;
pub(crate) const MASAK_DAGING_HEAL: i32 = 5;
pub(crate) fn cook_meat(hp: i32, max_hp: i32, daging: i32)
    -> Option<(i32, i32)> {
    if daging >= RESEP_DAGING && hp < max_hp {
        Some(((hp + MASAK_DAGING_HEAL).min(max_hp),
              daging - RESEP_DAGING))
    } else { None }
}
pub(crate) const HARGA_BELI_BAHAN: i32 = 5;
pub(crate) const HARGA_BELI_IKAN: i32 = 7;
pub(crate) const HARGA_NASI: i32 = 9; // +3 HP, nilai jual 3 bahan = 6
pub(crate) const HARGA_IKAN_BAKAR: i32 = 12; // +4 HP, nilai jual 2 ikan = 6
pub(crate) const STOK_MAKS: i32 = 99; // cap bahan/ikan yang bisa dibeli
pub(crate) const KOIN_MAKS: i32 = 9999;
// modal awal run baru (perintah user): cukup pacul+sekop (65)
// atau outfit tier-2 (60) + bekal, belum cukup upgrade senjata
// pertama (25 koin + 1 inti; inti tetap harus grinding) dan
// tidak membuka arbitrase (semua harga beli > jual, dites)
pub(crate) const KOIN_AWAL: i32 = 100;
// reputasi desa memengaruhi harga BELI warung saja, terbatas:
// rep >= 8 diskon 15%, rep <= -8 markup 25%, di antaranya normal.
// Harga jual pemain TIDAK berubah, jadi harga beli termurah
// (bahan 5->4, ikan 7->6) tetap di atas harga jual (2/3):
// tidak ada arbitrase di reputasi berapa pun (dites semua rep).
// Harga pakaian tidak berubah (kosmetik, keputusan terpisah).
pub(crate) fn rep_price(base: i32, rep: i32) -> i32 {
    if rep >= 8 { (base * 85 + 50) / 100 }
    else if rep <= -8 { (base * 125 + 50) / 100 }
    else { base }
}
pub(crate) fn rep_price_note(rep: i32) -> &'static str {
    if rep >= 8 { "reputasi sangat ramah: harga warung -15%" }
    else if rep <= -8 { "reputasi marah: harga warung +25%" }
    else { "harga warung normal" }
}

// alat gali (revisi HUD user): tombol Gali hanya muncul bila
// pacul/sekop terpasang dari Tas. Beli sekali di warung, tidak
// bisa dijual (tanpa arbitrase), harga ikut diskon reputasi
// warung seperti makanan/bahan. equipped: 0 tanpa, 1 pacul,
// 2 sekop; owned mask bit0 pacul, bit1 sekop.
pub(crate) const HARGA_PACUL: i32 = 25;
pub(crate) const HARGA_SEKOP: i32 = 40;
pub(crate) const HARGA_OBOR: i32 = 30; // pilihan agent
pub(crate) const TOOLS: [&str; 4] = ["Tanpa Alat", "Pacul", "Sekop", "Obor"];
pub(crate) fn tool_owned(mask: u8, tool: usize) -> bool {
    (1..=3).contains(&tool) && mask & (1u8 << (tool - 1)) != 0
}
// beli alat: Ok((koin, mask, equipped)) langsung terpasang;
// sudah punya = Err jelas (pasang dari Tas, bukan beli lagi)
pub(crate) fn tool_buy(koin: i32, mask: u8, tool: usize, rep: i32)
    -> Result<(i32, u8, usize), &'static str> {
    if !(1..=3).contains(&tool) { return Err("Alat itu tidak ada."); }
    if tool_owned(mask, tool) {
        return Err("Sudah punya alat itu. Pasang dari Tas.");
    }
    let harga = rep_price(
        match tool { 1 => HARGA_PACUL, 2 => HARGA_SEKOP, _ => HARGA_OBOR }, rep);
    if koin < harga { return Err("Koinmu tidak cukup untuk alat itu."); }
    Ok((koin - harga, mask | (1u8 << (tool - 1)), tool))
}
// tombol Gali tampil hanya bila alat terpasang (murni, dites)
pub(crate) fn dig_visible(tool_equipped: usize) -> bool {
    (1..=2).contains(&tool_equipped)
}
// Tas tidak bisa dibuka di tengah aksi tempur (ganti senjata
// dibatasi ke Tas + panel pause; murni, dites)
pub(crate) fn can_open_bag(slash: f32, dash_t: f32,
                           blocking: bool, guard_break_t: f32,
                           skill_t: f32) -> bool {
    slash <= 0.0 && dash_t <= 0.0 && !blocking
        && guard_break_t <= 0.0 && skill_t <= 0.0
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ShopAction {
    BeliNasi, BeliIkanBakar, BeliBahan, BeliIkan, JualBahan, JualIkan, JualDaging,
    OutfitMuse, OutfitHana, BeliPacul, BeliSekop, BeliObor, UpgradeSenjata,
}
impl ShopAction {
    pub(crate) const ALL: [ShopAction; 13] = [
        ShopAction::BeliNasi, ShopAction::BeliIkanBakar,
        ShopAction::BeliBahan, ShopAction::BeliIkan,
        ShopAction::JualBahan, ShopAction::JualIkan, ShopAction::JualDaging,
        ShopAction::OutfitMuse, ShopAction::OutfitHana,
        ShopAction::BeliPacul, ShopAction::BeliSekop,
        ShopAction::BeliObor, ShopAction::UpgradeSenjata,
    ];
    pub(crate) fn label(self) -> String {
        match self {
            ShopAction::BeliNasi =>
                format!("Beli Nasi Bungkus (+3 HP) — {} koin", HARGA_NASI),
            ShopAction::BeliIkanBakar =>
                format!("Beli Ikan Bakar (+4 HP) — {} koin", HARGA_IKAN_BAKAR),
            ShopAction::BeliBahan =>
                format!("Beli 1 Bahan — {} koin", HARGA_BELI_BAHAN),
            ShopAction::BeliIkan =>
                format!("Beli 1 Ikan — {} koin", HARGA_BELI_IKAN),
            ShopAction::JualBahan =>
                format!("Jual 1 Bahan — +{} koin", HARGA_JUAL_BAHAN),
            ShopAction::JualIkan =>
                format!("Jual 1 Ikan — +{} koin", HARGA_JUAL_IKAN),
            ShopAction::JualDaging =>
                format!("Jual 1 Daging Mentah — +{} koin", HARGA_JUAL_DAGING),
            ShopAction::OutfitMuse =>
                "Pakaian Muse berikutnya".into(),
            ShopAction::OutfitHana =>
                "Pakaian Hana berikutnya".into(),
            ShopAction::BeliPacul =>
                format!("Beli Pacul (alat gali) — {} koin", HARGA_PACUL),
            ShopAction::BeliSekop =>
                format!("Beli Sekop (alat gali) — {} koin", HARGA_SEKOP),
            ShopAction::BeliObor =>
                format!("Beli Obor (malam lebih jauh) — {} koin", HARGA_OBOR),
            ShopAction::UpgradeSenjata =>
                "Upgrade senjata terpasang (mage: orb 3/4 bonus, skill +1)".into(),
        }
    }
    // label baris toko + stok warung saat ini (game-ui-ux: stok
    // terlihat sebelum konfirmasi, bukan kejutan sesudahnya)
    pub(crate) fn label_stock_rep(self, s: ShopStock, rep: i32)
        -> String {
        let buy = |base: i32| rep_price(base, rep);
        let priced = match self {
            ShopAction::BeliNasi => Some(format!(
                "Beli Nasi Bungkus (+3 HP) - {} koin", buy(HARGA_NASI))),
            ShopAction::BeliIkanBakar => Some(format!(
                "Beli Ikan Bakar (+4 HP) - {} koin",
                buy(HARGA_IKAN_BAKAR))),
            ShopAction::BeliBahan => Some(format!(
                "Beli 1 Bahan - {} koin", buy(HARGA_BELI_BAHAN))),
            ShopAction::BeliIkan => Some(format!(
                "Beli 1 Ikan - {} koin", buy(HARGA_BELI_IKAN))),
            _ => None,
        };
        if let Some(label) = priced {
            let stok = match self {
                ShopAction::BeliNasi => s.nasi,
                ShopAction::BeliIkanBakar => s.ikan_bakar,
                ShopAction::BeliBahan => s.bahan,
                _ => s.ikan,
            };
            return format!("{label} - Stok {stok}");
        }
        let stok = match self {
            ShopAction::BeliNasi => s.nasi,
            ShopAction::BeliIkanBakar => s.ikan_bakar,
            ShopAction::BeliBahan | ShopAction::JualBahan => s.bahan,
            ShopAction::BeliIkan | ShopAction::JualIkan => s.ikan,
            // pakaian/alat: label dinamis di main.rs (nama/harga)
            ShopAction::JualDaging | ShopAction::OutfitMuse
            | ShopAction::OutfitHana | ShopAction::BeliPacul
            | ShopAction::BeliSekop | ShopAction::BeliObor
            | ShopAction::UpgradeSenjata => return self.label(),
        };
        format!("{} - Stok {}", self.label(), stok)
    }
}

// stok warung terbatas per item (rpg: ekonomi pacing; warung desa
// kecil, bukan gudang tak terbatas). Stok awal deterministik dari
// seed+koordinat warung; restock +1/item tiap 3 menit waktu main
// sampai stok awalnya (main.rs yang menjalankan timernya), menjual
// bahan/ikan ke warung menambah stoknya sampai cap.
pub(crate) const STOCK_CAP: i32 = 24;
pub(crate) const RESTOCK_SECS: f32 = 180.0;
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ShopStock {
    pub(crate) nasi: i32, pub(crate) ikan_bakar: i32,
    pub(crate) bahan: i32, pub(crate) ikan: i32,
}
pub(crate) fn initial_stock(seed: u64, x: i32, y: i32) -> ShopStock {
    let mut h = seed ^ ((x as u64) << 32) ^ (y as u32 as u64)
        ^ 0x7374_6f6b_7761_7275;
    let mut next = || {
        h = h.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = h;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    ShopStock {
        nasi: 3 + (next() % 3) as i32,        // 3..=5
        ikan_bakar: 2 + (next() % 3) as i32,  // 2..=4
        bahan: 6 + (next() % 5) as i32,       // 6..=10
        ikan: 4 + (next() % 5) as i32,        // 4..=8
    }
}
// satu langkah restock: +1 per item, tidak melewati stok awal.
// Stok di ATAS awal (jualan pemain mengisi rak sampai cap 24) tidak
// boleh menyusut: min(cap) polos menghapus barang yang baru dijual
// pemain ke warung pada restock berikutnya.
pub(crate) fn restock_stock(s: ShopStock, cap: ShopStock) -> ShopStock {
    let up = |cur: i32, top: i32| (cur + 1).min(top).max(cur);
    ShopStock {
        nasi: up(s.nasi, cap.nasi),
        ikan_bakar: up(s.ikan_bakar, cap.ikan_bakar),
        bahan: up(s.bahan, cap.bahan),
        ikan: up(s.ikan, cap.ikan),
    }
}

// dompet pemain untuk transaksi toko (murni, dites)
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Wallet {
    pub(crate) koin: i32, pub(crate) bahan: i32,
    pub(crate) ikan: i32, pub(crate) daging: i32,
    pub(crate) hp: i32, pub(crate) max_hp: i32,
}
// satu transaksi: Ok(dompet baru) atau Err(pesan penolakan jelas).
// Makanan beli langsung dimakan; HP penuh ditolak (aturan masak:
// tidak ada yang terbuang saat tenaga penuh).
pub(crate) fn shop_trade_rep(w: Wallet, stock: ShopStock,
                              a: ShopAction, rep: i32)
    -> Result<(Wallet, ShopStock), &'static str> {
    let mut o = w;
    let mut st = stock;
    match a {
        ShopAction::OutfitMuse | ShopAction::OutfitHana => {
            return Err("Pakaian dipilih dari baris pakaian warung.");
        }
        ShopAction::BeliPacul | ShopAction::BeliSekop | ShopAction::BeliObor => {
            return Err("Alat dipilih dari baris alat warung.");
        }
        ShopAction::UpgradeSenjata => {
            return Err("Upgrade dipilih dari baris upgrade warung.");
        }
        ShopAction::BeliNasi | ShopAction::BeliIkanBakar => {
            let (harga, heal) = if a == ShopAction::BeliNasi {
                (rep_price(HARGA_NASI, rep), 3)
            } else { (rep_price(HARGA_IKAN_BAKAR, rep), 4) };
            if o.hp >= o.max_hp { return Err("Tenagamu sudah penuh, simpan koinmu."); }
            let slot = if a == ShopAction::BeliNasi {
                &mut st.nasi } else { &mut st.ikan_bakar };
            if *slot <= 0 { return Err("Stok makanan warung habis. Kembali lagi nanti."); }
            if o.koin < harga { return Err("Koinmu tidak cukup."); }
            *slot -= 1;
            o.koin -= harga;
            o.hp = (o.hp + heal).min(o.max_hp);
        }
        ShopAction::BeliBahan => {
            if o.bahan >= STOK_MAKS { return Err("Bahanmu sudah penuh."); }
            if st.bahan <= 0 { return Err("Stok bahan warung habis. Kembali lagi nanti."); }
            let harga = rep_price(HARGA_BELI_BAHAN, rep);
            if o.koin < harga { return Err("Koinmu tidak cukup."); }
            st.bahan -= 1;
            o.koin -= harga;
            o.bahan += 1;
        }
        ShopAction::BeliIkan => {
            if o.ikan >= STOK_MAKS { return Err("Ikanmu sudah penuh."); }
            if st.ikan <= 0 { return Err("Stok ikan warung habis. Kembali lagi nanti."); }
            let harga = rep_price(HARGA_BELI_IKAN, rep);
            if o.koin < harga { return Err("Koinmu tidak cukup."); }
            st.ikan -= 1;
            o.koin -= harga;
            o.ikan += 1;
        }
        ShopAction::JualBahan => {
            if o.bahan <= 0 { return Err("Kamu tidak punya bahan untuk dijual."); }
            if o.koin >= KOIN_MAKS { return Err("Kantong koinmu sudah penuh."); }
            if st.bahan >= STOCK_CAP { return Err("Stok bahan warung sudah penuh."); }
            o.bahan -= 1;
            st.bahan += 1; // jualan pemain mengisi lagi rak warung
            o.koin = (o.koin + HARGA_JUAL_BAHAN).min(KOIN_MAKS);
        }
        ShopAction::JualIkan => {
            if o.ikan <= 0 { return Err("Kamu tidak punya ikan untuk dijual."); }
            if o.koin >= KOIN_MAKS { return Err("Kantong koinmu sudah penuh."); }
            if st.ikan >= STOCK_CAP { return Err("Stok ikan warung sudah penuh."); }
            o.ikan -= 1;
            st.ikan += 1;
            o.koin = (o.koin + HARGA_JUAL_IKAN).min(KOIN_MAKS);
        }
        ShopAction::JualDaging => {
            if o.daging <= 0 { return Err("Kamu tidak punya daging mentah untuk dijual."); }
            if o.koin >= KOIN_MAKS { return Err("Kantong koinmu sudah penuh."); }
            o.daging -= 1;
            o.koin = (o.koin + HARGA_JUAL_DAGING).min(KOIN_MAKS);
        }
    }
    Ok((o, st))
}

// penghuni rumah: nama + peran deterministik dari hash bangunan
// (pcg.rs yang memutuskan ada/tidaknya); dialog pendek tema belajar
// kehidupan, 3 baris berputar dari pool peran supaya rumah berbeda
// terasa berbeda tapi rumah yang sama selalu sama.
// ---- quest sampingan penghuni (rpg: quest = state machine yang
// state machine sesi (tanpa save); dialogue-systems:
// pilihan terima/batal/selesai di transisi dialog, bukan di node
// yang bisa dikunjungi ulang). Satu quest aktif dalam satu waktu.
// Hadiah diseimbangkan ke ekonomi warung: antar bahan/ikan dibayar
// 12 koin (di atas nilai jual 6, di bawah harga beli ulang 15/14,
// jadi membeli dari warung untuk disetor tetap rugi -- tanpa
// arbitrase); slime 20, kunjungan 14, antar penghuni 26.
pub(crate) const QUEST_BAHAN: u8 = 1;
pub(crate) const QUEST_IKAN: u8 = 2;
pub(crate) const QUEST_SLAY: u8 = 3;
pub(crate) const QUEST_VISIT: u8 = 4;
pub(crate) const QUEST_ESCORT: u8 = 5;
pub(crate) const QUEST_ACTIVE: u8 = 1;
pub(crate) const QUEST_READY: u8 = 2;
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SideQuest {
    pub(crate) kind: u8,
    pub(crate) stage: u8, // QUEST_ACTIVE / QUEST_READY
    pub(crate) giver: (i32, i32),  // tile kiri-atas bangunan pemberi
    pub(crate) target: (i32, i32), // tile tujuan (visit/escort) / pemberi
    pub(crate) need: i32,
    pub(crate) progress: i32, // counter slime; antar memakai inventaris
    pub(crate) reward_koin: i32,
    pub(crate) reward_bahan: i32,
}
impl SideQuest {
    pub(crate) fn objective(&self) -> String {
        match self.kind {
            QUEST_BAHAN => format!("Antar {} bahan ke pemberi quest", self.need),
            QUEST_IKAN => format!("Antar {} ikan ke pemberi quest", self.need),
            QUEST_SLAY => format!("Kalahkan slime pengganggu {}/{}",
                self.progress.min(self.need), self.need),
            QUEST_VISIT => "Kunjungi titik bertanda Q di peta".into(),
            QUEST_ESCORT => "Antar penghuni ke titik bertanda Q di peta".into(),
            _ => "Quest warga".into(),
        }
    }
    pub(crate) fn offer_text(&self, name: &str) -> String {
        let ask = match self.kind {
            QUEST_BAHAN => format!("Bawakan aku {} bahan untuk dapur desa", self.need),
            QUEST_IKAN => format!("Bawakan aku {} ikan segar untuk warga", self.need),
            QUEST_SLAY => format!("Kalahkan {} slime yang mengganggu desa kami", self.need),
            QUEST_VISIT => "Tolong kunjungi titik yang kutandai di petamu".into(),
            QUEST_ESCORT => "Antar aku ke titik yang kutandai di petamu; aku ikut berjalan".into(),
            _ => "Tolong bantu desa kami".into(),
        };
        format!("{}: {}. Hadiahnya {} koin{}. Mau membantu?",
            name, ask, self.reward_koin,
            if self.reward_bahan > 0 {
                format!(" + {} bahan", self.reward_bahan)
            } else { String::new() })
    }
}
// counter slime: hanya quest slay aktif yang maju; cap di need,
// stage jadi READY tepat saat terpenuhi (transisi murni, dites)
pub(crate) fn quest_on_kills(mut q: SideQuest, dead: i32) -> SideQuest {
    if q.kind == QUEST_SLAY && q.stage == QUEST_ACTIVE && dead > 0 {
        q.progress = (q.progress + dead).min(q.need);
        if q.progress >= q.need { q.stage = QUEST_READY; }
    }
    q
}
// siap diselesaikan ke pemberi? antar = inventaris cukup sekarang,
// slay = counter penuh. Visit/escort selesai di titik tujuan,
// bukan ke pemberi (main.rs yang memeriksa kedatangan).
pub(crate) fn quest_ready_at_giver(q: &SideQuest, bahan: i32, ikan: i32) -> bool {
    match q.kind {
        QUEST_BAHAN => bahan >= q.need,
        QUEST_IKAN => ikan >= q.need,
        QUEST_SLAY => q.stage == QUEST_READY,
        _ => false,
    }
}
// selesaikan quest: konsumsi antar + hadiah, cap koin/bahan sama
// dengan ekonomi toko. None bila belum siap (tidak ada hadiah ganda:
// quest yang sudah selesai dibuang pemanggil, bukan di sini).
pub(crate) fn quest_complete(q: &SideQuest, w: Wallet) -> Option<Wallet> {
    if !quest_ready_at_giver(q, w.bahan, w.ikan)
        && !matches!(q.kind, QUEST_VISIT | QUEST_ESCORT) {
        return None;
    }
    let mut o = w;
    match q.kind {
        QUEST_BAHAN => o.bahan -= q.need,
        QUEST_IKAN => o.ikan -= q.need,
        _ => {}
    }
    o.koin = (o.koin + q.reward_koin).min(KOIN_MAKS);
    // bahan dari buruan tidak ter-cap 99 (cap itu hanya untuk beli
    // di toko): min(STOK_MAKS) polos memotong bahan pemain di atas
    // 99 jadi 99. Hadiah selalu ditambah.
    o.bahan += q.reward_bahan;
    Some(o)
}
// cooldown quest per rumah pemberi: tanpa ini quest kunjungan bisa
// diulang tanpa henti dengan fast travel gratis daerah dijelajahi
// (terima -> lompat ke Q -> selesai -> lompat pulang -> terima lagi
// = koin tak terbatas dalam hitungan detik). Rumah lain tetap boleh
// memberi quest; rumah yang sama istirahat dulu.
pub(crate) const QUEST_COOLDOWN: f32 = 240.0; // detik waktu main
// daftar cooldown per rumah pemberi (tile bangunan, detik tersisa):
// satu slot saja bisa diakali dua rumah bergantian (A selesai ->
// B menimpa cooldown A -> A lagi = koin tak terbatas). Daftar kecil
// dibatasi; entri habis dibuang saat tick/set.
pub(crate) const QUEST_CD_MAX: usize = 32;
pub(crate) fn quest_cd_left(cds: &[((i32, i32), f32)],
                             giver: (i32, i32)) -> f32 {
    cds.iter().find(|(g, _)| *g == giver).map_or(0.0, |(_, t)| *t)
}
pub(crate) fn quest_offer_allowed(cds: &[((i32, i32), f32)],
                                  giver: (i32, i32)) -> bool {
    quest_cd_left(cds, giver) <= 0.0
}
pub(crate) fn quest_cd_set(cds: &mut Vec<((i32, i32), f32)>,
                           giver: (i32, i32), secs: f32) {
    cds.retain(|(g, t)| *g != giver && *t > 0.0);
    if secs > 0.0 { cds.push((giver, secs)); }
    // cap: buang yang paling cepat habis, bukan yang baru selesai
    while cds.len() > QUEST_CD_MAX {
        let i = cds.iter().enumerate()
            .min_by(|a, b| a.1.1.partial_cmp(&b.1.1)
                .unwrap_or(std::cmp::Ordering::Equal))
            .map(|(i, _)| i).unwrap_or(0);
        cds.remove(i);
    }
}
pub(crate) fn quest_cd_tick(cds: &mut Vec<((i32, i32), f32)>, dt: f32) {
    for (_, t) in cds.iter_mut() { *t -= dt; }
    cds.retain(|(_, t)| *t > 0.0);
}
// masak otomatis (3 bahan / 2 ikan saat HP belum penuh) tidak boleh
// memakan barang antar quest aktif: kebutuhan antar persis sama
// dengan resep, jadi pemain terluka tidak pernah bisa mengumpulkan
// jumlah antarnya. Masak hanya dari surplus di atas kebutuhan.
pub(crate) fn auto_cook_ok(quest: Option<&SideQuest>, bahan: i32,
                           ikan: i32) -> (bool, bool) {
    let need_bahan = quest.filter(|q| q.kind == QUEST_BAHAN)
        .map_or(0, |q| q.need);
    let need_ikan = quest.filter(|q| q.kind == QUEST_IKAN)
        .map_or(0, |q| q.need);
    (bahan - 3 >= need_bahan, ikan - 2 >= need_ikan)
}

// ---- pakaian hero (create-game-assets: satu keluarga voxel, palet
// peran jelas; rpg: kosmetik murni, tanpa stat, jadi harga tidak
// menyentuh pacing tempur/ekonomi makanan). 4 outfit per hero,
// outfit 0 bawaan dimiliki; harga naik 30/60/100 koin (quest
// antar 12, slime 20, escort 26: outfit pertama ~2 quest, terakhir
// tujuan jangka panjang). Tidak bisa dijual lagi = tanpa arbitrase.
pub(crate) const OUTFIT_COUNT: usize = 4;
pub(crate) const OUTFIT_PRICES: [i32; OUTFIT_COUNT] = [0, 30, 60, 100];
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Outfit {
    pub(crate) name: &'static str,
    pub(crate) top: [f32; 3],    // baju
    pub(crate) bottom: [f32; 3], // celana/rok
    pub(crate) accent: [f32; 3], // sabuk/syal/pita
}
// outfit berikutnya dalam siklus (untuk baris warung + tombol O)
pub(crate) fn outfit_next(cur: usize) -> usize {
    (cur + 1) % OUTFIT_COUNT
}
pub(crate) fn outfit_owned(mask: u8, idx: usize) -> bool {
    idx < OUTFIT_COUNT && mask & (1u8 << idx) != 0
}
// pakaian dimiliki berikutnya dalam siklus (Tas/tombol O/lemari):
// satu loop bersama, bukan tiga salinan yang harus berubah bareng.
// Mask selalu memuat outfit 0, jadi loop pasti berhenti.
pub(crate) fn outfit_next_owned(cur: usize, mask: u8) -> usize {
    let mut next = outfit_next(cur);
    while !outfit_owned(mask, next) { next = outfit_next(next); }
    next
}
// beli/pakai outfit: sudah punya = gratis ganti; belum = bayar
// harga persis sekali (biaya di transisi, dialogue-systems).
// Ok((koin baru, mask baru)) atau Err(pesan penolakan).
pub(crate) fn outfit_buy(koin: i32, mask: u8, idx: usize)
    -> Result<(i32, u8), &'static str> {
    if idx >= OUTFIT_COUNT { return Err("Pakaian itu tidak ada."); }
    if outfit_owned(mask, idx) { return Ok((koin, mask)); }
    let harga = OUTFIT_PRICES[idx];
    if koin < harga { return Err("Koinmu tidak cukup untuk pakaian itu."); }
    Ok((koin - harga, mask | (1u8 << idx)))
}

// ---- interaksi sosial NPC ala RDR2 versi RPG (dialogue-systems:
// pilihan + variabel reputasi di luar UI; game-ai: FSM kecil
// kerja/jalan/kabur/annoyed dengan hysteresis mood). Reputasi per
// desa (hub = indeks 0, node i = i+1), rentang -20..20, tersimpan.
// Efek reputasi (dinyatakan; harga warung: rep_price):
//   rep >= 8  : warga menyapa duluan, dialog Tanya memberi petunjuk
//               lokasi persis, mood awal warga +1.
//   rep <= -8 : warga kesal/kabur saat didekati, Sapa tidak menaikkan
//               reputasi (harus Bantu dulu), toko/quest tetap buka
//               (tidak ada soft-lock ekonomi).
pub(crate) const REP_MIN: i32 = -20;
pub(crate) const REP_MAX: i32 = 20;
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SocialAction { Greet, Ask, Help, Antagonize }
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Reaction { Friendly, Neutral, Annoyed, Flee }
// transisi murni mood+reputasi satu interaksi. mood per NPC
// -3..3 (ingatan perlakuan terakhir), rep per desa.
// Sapa: mood+1, rep+1 hanya bila mood sebelum <2 (anti-farm sapa
// berulang ke orang yang sama; cooldown harian di main.rs juga).
// Tanya: netral, mood+1 bila desa sudah ramah. Bantu (beri bahan/
// ikan, konsumsi di main.rs): mood+2, rep+3. Ejek: mood-2, rep-3,
// kabur bila mood jatuh ke -3 atau desa sudah sangat kesal.
pub(crate) fn social_react(mood: i32, rep: i32, a: SocialAction)
    -> (i32, i32, Reaction) {
    let (mood2, drep) = match a {
        SocialAction::Greet => ((mood + 1).min(3),
                                if mood < 2 && rep > -8 { 1 } else { 0 }),
        SocialAction::Ask => (if rep >= 8 { (mood + 1).min(3) } else { mood }, 0),
        SocialAction::Help => ((mood + 2).min(3), 3),
        SocialAction::Antagonize => ((mood - 2).max(-3), -3),
    };
    let rep2 = (rep + drep).clamp(REP_MIN, REP_MAX);
    let reaction = if a == SocialAction::Antagonize
        && (mood2 <= -3 || rep2 <= -8) {
        Reaction::Flee
    } else if mood2 >= 2 {
        Reaction::Friendly
    } else if mood2 <= -2 {
        Reaction::Annoyed
    } else {
        Reaction::Neutral
    };
    (mood2, rep2, reaction)
}
pub(crate) fn rep_label(rep: i32) -> &'static str {
    match rep {
        8.. => "Warga: Sangat Ramah",
        3..=7 => "Warga: Ramah",
        -2..=2 => "Warga: Biasa",
        -7..=-3 => "Warga: Kesal",
        _ => "Warga: Marah",
    }
}

// ---- jam dunia + jadwal aktivitas harian NPC. Satu hari = 720
// detik main (12 menit), mulai 07.00. Fase menentukan tujuan
// warga: pagi pasar/masjid, siang kerja peran, tengah hari
// masjid/pasar, sore kerja, petang pasar/plaza, malam pulang.
pub(crate) const DAY_SECS: f32 = 720.0;
pub(crate) const CLOCK_START: f32 = 7.0 * 30.0; // 07.00 (30 dtk/jam)
pub(crate) fn clock_hour(clock: f32) -> f32 {
    (clock / 30.0).rem_euclid(24.0)
}
pub(crate) fn clock_day(clock: f32) -> i32 {
    (clock / DAY_SECS).floor() as i32
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Phase { Dawn, Morning, Midday, Afternoon, Evening, Night }
pub(crate) fn phase_of(clock: f32) -> Phase {
    match clock_hour(clock) {
        h if (5.0..8.0).contains(&h) => Phase::Dawn,
        h if (8.0..12.0).contains(&h) => Phase::Morning,
        h if (12.0..14.0).contains(&h) => Phase::Midday,
        h if (14.0..17.0).contains(&h) => Phase::Afternoon,
        h if (17.0..19.0).contains(&h) => Phase::Evening,
        _ => Phase::Night,
    }
}
pub(crate) fn phase_label(p: Phase) -> &'static str {
    match p {
        Phase::Dawn => "pagi", Phase::Morning => "pagi menjelang siang",
        Phase::Midday => "tengah hari", Phase::Afternoon => "sore",
        Phase::Evening => "petang", Phase::Night => "malam",
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Activity {
    Home, Market, Mosque, Fields, Campus, Pond, Shop, Plaza,
}
impl Activity {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Activity::Home => "di rumah", Activity::Market => "di pasar",
            Activity::Mosque => "di halaman masjid",
            Activity::Fields => "di sawah/ladang",
            Activity::Campus => "di kampus",
            Activity::Pond => "di kolam pancing",
            Activity::Shop => "di warung", Activity::Plaza => "di plaza",
        }
    }
}

// ---- quest pembuka Fase 3 Danau Limboto (rpg + level-design:
// ajarkan dulu di tempat aman, baru uji): buka peta -> naik
// perahu -> berlayar ke Dermaga Selatan -> memancing 1 ikan.
// Tahap tersimpan (save.rs fase3=); hadiah angka agent:
// 30 koin + 20 XP, sekitar satu quest antar awal.
pub(crate) const FASE3_DONE: u8 = 4;
pub(crate) const FASE3_REWARD_KOIN: i32 = 30;
pub(crate) const FASE3_REWARD_XP: i32 = 20;

// Quest kota pertama Fase 4 Limboto: tiba kota -> sapa warga
// -> masuk warung/toko terpilih -> transaksi. Urut, hadiah
// sekali, reputasi Limboto +2 (angka pilihan agent).
pub(crate) const FASE4_DONE: u8 = 4;
pub(crate) const FASE4_REWARD_KOIN: i32 = 40;
pub(crate) const FASE4_REWARD_XP: i32 = 30;
pub(crate) fn fase4_objective(stage: u8) -> Option<&'static str> {
    match stage {
        0 => Some("Quest Kota: pergi ke Limboto (peta / perjalanan cepat)"),
        1 => Some("Quest Kota: sapa warga Limboto"),
        2 => Some("Quest Kota: masuk warung/toko Limboto"),
        3 => Some("Quest Kota: beli atau jual di warung Limboto"),
        _ => None,
    }
}
pub(crate) fn fase4_advance(stage: u8, event: u8) -> u8 {
    if stage < FASE4_DONE && event == stage { stage + 1 } else { stage }
}

// Quest koridor timur Fase 5 Kayubulan/Pentadio: jalan timur
// Limboto -> Kayubulan -> sapa warga -> Pentadio Barat (darat
// atau perahu menyusuri danau) -> transaksi warung Pentadio.
// Urut, hadiah sekali; angka pilihan agent: 50 koin + 40 XP
// (rute ~3,6 km, di atas quest kota 40/30), reputasi
// Pentadio Barat +2.
pub(crate) const FASE5_DONE: u8 = 4;
pub(crate) const FASE5_REWARD_KOIN: i32 = 50;
pub(crate) const FASE5_REWARD_XP: i32 = 40;
pub(crate) fn fase5_objective(stage: u8) -> Option<&'static str> {
    match stage {
        0 => Some("Quest Koridor Timur: ikuti jalan timur ke Kayubulan"),
        1 => Some("Quest Koridor Timur: sapa warga Kayubulan"),
        2 => Some("Quest Koridor Timur: ke Pentadio Barat (jalan darat / perahu danau)"),
        3 => Some("Quest Koridor Timur: beli atau jual di warung Pentadio Barat"),
        _ => None,
    }
}
pub(crate) fn fase5_advance(stage: u8, event: u8) -> u8 {
    if stage < FASE5_DONE && event == stage { stage + 1 } else { stage }
}

// Quest koridor Fase 6 Jl. Kyai Hj. Saleh Kadir + Telaga:
// ikuti jalan bake utara dari Pentadio Barat ke Telaga ->
// sapa warga -> masuk warung -> transaksi. Urut, hadiah
// sekali; angka pilihan agent: 60 koin + 50 XP (rute bake
// ~3,9 km dari Pentadio, di atas quest koridor timur
// 50/40), reputasi Telaga +2.
pub(crate) const FASE6_DONE: u8 = 4;
pub(crate) const FASE6_REWARD_KOIN: i32 = 60;
pub(crate) const FASE6_REWARD_XP: i32 = 50;
pub(crate) fn fase6_objective(stage: u8) -> Option<&'static str> {
    match stage {
        0 => Some("Quest Koridor Saleh Kadir: ikuti jalan utara Pentadio Barat ke Telaga"),
        1 => Some("Quest Koridor Saleh Kadir: sapa warga Telaga"),
        2 => Some("Quest Koridor Saleh Kadir: masuk warung/toko Telaga"),
        3 => Some("Quest Koridor Saleh Kadir: beli atau jual di warung Telaga"),
        _ => None,
    }
}
pub(crate) fn fase6_advance(stage: u8, event: u8) -> u8 {
    if stage < FASE6_DONE && event == stage { stage + 1 } else { stage }
}
pub(crate) fn fase3_objective(stage: u8) -> Option<&'static str> {
    match stage {
        0 => Some("Quest Danau: buka Peta (tombol peta)"),
        1 => Some("Quest Danau: naik perahu di ujung dermaga"),
        2 => Some("Quest Danau: berlayar ke Dermaga Selatan"),
        3 => Some("Quest Danau: memancing, dapat 1 ikan"),
        _ => None,
    }
}
// peristiwa: 0 peta dibuka, 1 naik perahu, 2 tiba dermaga
// selatan, 3 dapat ikan. Hanya tahap yang cocok yang maju,
// jadi urutan tidak bisa dilompati atau diulang hadiahnya.
pub(crate) fn fase3_advance(stage: u8, event: u8) -> u8 {
    if stage < FASE3_DONE && stage == event { stage + 1 } else { stage }
}
