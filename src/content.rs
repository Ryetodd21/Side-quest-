// Konten cerita: senjata, bab, pelajaran, dialog warga.
pub(crate) const WEAPONS: [(&str, &str); 4] = [
    ("Pedang", "Keberanian: berani melangkah meski takut"),
    ("Tombak", "Kesabaran & fokus: tepat sasaran, tidak tergesa"),
    ("Panah", "Perencanaan: pikirkan dulu sebelum bertindak"),
    ("Sihir", "Ilmu: pengetahuan adalah cahaya"),
];
pub(crate) const HEROES: [&str; 2] = ["Muse si Samurai", "Hana si Miko"];
pub(crate) const LESSONS: [&str; 8] = [
    "Jatuh itu biasa, yang penting bangun lagi.",
    "Sabar: semua hal baik butuh waktu.",
    "Berani mencoba adalah awal belajar.",
    "Bersyukur membuat hati ringan melangkah.",
    "Gagal bukan akhir, itu guru yang jujur.",
    "Kebaikan kecil pun berarti besar.",
    "Fokus pada satu langkah, lalu langkah berikutnya.",
    "Ilmu yang dibagikan tidak pernah berkurang.",
];
pub(crate) const CHAPTERS: &[&[&str]] = &[
    &[
        "Narator: Di Kampus Hikari, Muse dan Hana tumbuh seperti mahasiswa lain: penasaran dan penuh tanya.",
        "Kakek: Hidup ini perjalanan belajar. Bukan soal siapa paling kuat.",
        "Kakek: Ambillah empat senjata ini. Tiap senjata mengajarkan satu pelajaran.",
        "Warga: Tolong! Slime liar menyerang kebun kampus kami!",
        "Muse: Aku bantu! Hana, ayo! Kalahkan 3 slime!",
    ],
    &[
        "Warga: Terima kasih! Kebun kampus selamat.",
        "Kakek: Kalian belajar keberanian hari ini. Tapi dunia lebih luas dari kampus ini.",
        "Kakek: Kristal Cahaya di puncak berkabut timur mulai redup. Slime bermunculan di desa-desa barat.",
        "Hana: Kami akan pergi melihatnya. Sambil jalan, kami belajar dari tiap tempat.",
    ],
    &[
        "Narator: Jalan ke desa-desa barat mengajarkan kesabaran. Pohon besar pun tumbuh perlahan.",
        "Muse: Tombakku butuh fokus. Hidup juga begitu: satu sasaran, hati tenang.",
        "Narator: Di kejauhan, puncak berkabut di timur terlihat samar.",
        "Hana: Terus jalan. Kalahkan slime yang menghalangi, kumpulkan pelajarannya.",
    ],
    &[
        "Narator: Ladang dan sawah selatan hidup dari irigasi. Air harus direncanakan, langkah harus dipikir.",
        "Hana: Seperti panah: bidik dulu, baru lepas. Rencana menyelamatkan tenaga.",
        "Petani: Anak muda, kalian belajar cepat. Kristal itu menunggu orang seperti kalian.",
        "Muse: Kami bukan yang terkuat. Kami hanya tidak berhenti belajar.",
    ],
    &[
        "Narator: Sungai berkelok dan jembatan menguji ketekunan. Arus tidak bisa dilawan tergesa.",
        "Hana: Sihir adalah ilmu. Makin dipelajari, makin terang jalan kita.",
        "Kakek (surat): Ingat, merawat diri dan sesama juga bagian perjalanan.",
        "Muse: Masak, istirahat, lalu lanjut. Pelan tapi pasti sampai.",
    ],
    &[
        "Narator: Di desa-desa barat laut, slime makin besar dan berani. Dunia memang makin berat, seperti hidup.",
        "Muse: Dulu aku gemetar melihat slime kecil. Sekarang aku tahu caranya.",
        "Narator: Pengalaman adalah guru yang tidak pernah berbohong.",
        "Hana: Ayo, sedikit lagi menuju puncak berkabut!",
    ],
    &[
        "Narator: Di kaki Gunung Kuil, cahaya kristal berkedip lemah di balik kabut.",
        "Hana: Kristal ini redup bukan karena musuh, tapi karena orang berhenti belajar.",
        "Muse: Keberanian, kesabaran, rencana, ilmu... empat pelajaran itu kuncinya.",
        "Narator: Muse dan Hana mengangkat senjata mereka. Cahaya mulai kembali.",
    ],
    &[
        "Narator: Cahaya Kristal menyala lagi, menerangi kampus, desa-desa barat, dan ladang selatan.",
        "Kakek: Kalian membuktikan: belajar kehidupan adalah perjalanan seumur hidup.",
        "Hana: Kami akan terus berjalan, menolong, dan belajar. Dunia ini masih luas!",
        "Narator: Petualangan bebas dimulai. Kumpulkan pelajaran sebanyak-banyaknya!",
    ],
    &[
        "Narator: Di timur, Gunung Kuil menjulang di puncak berkabut. Tangga batunya sepi, lenteranya padam.",
        "Hana: Kuil ini dulu tempat orang belajar diam dan mendengar diri sendiri.",
        "Muse: Slime besar berkumpul di sini. Yang bertanduk itu... lebih sabar, lebih berat.",
        "Narator: Musuh yang berat tidak dilawan dengan tergesa. Amati ancang-ancangnya.",
    ],
    &[
        "Kakek (surat): Kalian sudah jauh. Ingat pulang: kampus dan desa juga guru yang baik.",
        "Ibu Sari (surat): Ikan di kolam kampus sedang banyak. Memancing mengajarkan menunggu.",
        "Muse: Menunggu, memasak, menolong warga... pelajaran kecil yang menguatkan.",
        "Hana: Nyalakan lagi lentera kuil, lalu kita pulang membawa cahaya.",
    ],
    &[
        "Narator: Lentera Gunung Kuil menyala. Cahaya kristal dan cahaya kuil saling menyapa.",
        "Kakek: Kalian pulang bukan sebagai pahlawan, tapi sebagai murid kehidupan yang tekun.",
        "Hana: Kami akan terus belajar: dari kampus, desa, sungai, ladang, dan gunung.",
        "Narator: Petualangan bebas berlanjut. Dunia luas, pelajaran tidak habis.",
    ],
];
pub(crate) const NPC_NAMES: [&str; 3] = ["Kakek Gen", "Ibu Sari", "Pak Bimo"];
// dialog warga: petunjuk skill hidup + cerita, berubah setelah bab awal
pub(crate) fn npc_lines(npc: usize, chapter: usize) -> &'static [&'static str] {
    match (npc, chapter >= 4) {
        (0, false) => &["Kakek Gen: Pedang bercombo tiga tebasan, tombak menusuk jauh tapi lambat. Keduanya paling berat.",
            "Kakek Gen: Kumpulkan 3 bahan dari slime, masaklah. Merawat diri itu juga belajar.",
            "Kakek Gen: Kalau lelah, pulang ke kampus. Istirahat bukan menyerah."],
        (0, true) => &["Kakek Gen: Cahaya kristal makin terang. Kalian tumbuh tanpa kusadari.",
            "Kakek Gen: Di timur ada Gunung Kuil di puncak berkabut. Slime bertanduk di sana berat, amati dulu.",
            "Kakek Gen: Ilmu yang dibagikan tidak pernah berkurang. Ajari yang lain juga."],
        (1, false) => &["Ibu Sari: Kolam di tenggara kampus ikannya banyak, Nak.",
            "Ibu Sari: Dekati air, tekan tombol Pancing, tunggu sampai ada tanda seru, lalu tarik!",
            "Ibu Sari: Dua ikan bisa dimasak jadi tenaga. Menunggu itu pelajaran juga."],
        (1, true) => &["Ibu Sari: Kebun kampus aman berkat kalian. Warga desa-desa barat bangga sekali.",
            "Ibu Sari: Kalau HP menipis, memancinglah sebentar. Tenang, lalu lanjut lagi.",
            "Ibu Sari: Hana makin mahir sihirnya. Kamu juga, Muse. Terus belajar ya."],
        (_, false) => &["Pak Bimo: Slime menginjak sawahku! Untung kalian datang.",
            "Pak Bimo: Slime ancang-ancang oranye mau menerjang. Dengarkan dentingnya, lalu tekan Parry!",
            "Pak Bimo: Panah ditahan dulu untuk menarik tali. Sihir melambatkan musuh, skill-nya petir!"],
        (_, true) => &["Pak Bimo: Panen tahun ini bagus. Ladang selatan dan Kampus Hikari hidup lagi.",
            "Pak Bimo: Ke timur terus: hutan, bukit, puncak berkabut, lalu Gunung Kuil. Jauh, tapi bisa.",
            "Pak Bimo: Yang bertanduk jangan dilawan sendirian. Minta bantuan temanmu."],
    }
}

// nama desa node PCG (minimap + fast travel); indeks node deterministik
// per seed, nama mengikuti urutan node supaya bisa dibagikan pemain
pub(crate) const VILLAGE_NAMES: [&str; 17] = [
    "Tunggulo", "Bongoime", "Dutohe", "Suwawa", "Ulanta", "Moutong",
    "Tilongkabila", "Bube", "Luwoo", "Permata", "Toto", "Bulotalangi",
    "Iloheluma", "Mongiilo", "Lonuo", "Tamalate", "Boidu",
];
pub(crate) fn village_name(i: usize) -> &'static str {
    VILLAGE_NAMES[i % VILLAGE_NAMES.len()]
}

// ---- penghuni interior + toko (dialogue-systems: data, bukan kode;
// rpg: harga dari pacing hasil masak/memancing yang sudah ada).
// 3 bahan (3 slime) dimasak +3 HP, 2 ikan dimasak +4 HP, HP maks 10.
// Koin hanya lahir dari menjual surplus; harga beli > harga jual item
// yang sama dan makanan beli lebih mahal dari nilai jual bahannya,
// jadi tidak ada putaran uang tak terbatas (dites).
pub(crate) const HARGA_JUAL_BAHAN: i32 = 2;
pub(crate) const HARGA_JUAL_IKAN: i32 = 3;
pub(crate) const HARGA_BELI_BAHAN: i32 = 5;
pub(crate) const HARGA_BELI_IKAN: i32 = 7;
pub(crate) const HARGA_NASI: i32 = 9; // +3 HP, nilai jual 3 bahan = 6
pub(crate) const HARGA_IKAN_BAKAR: i32 = 12; // +4 HP, nilai jual 2 ikan = 6
pub(crate) const STOK_MAKS: i32 = 99; // cap bahan/ikan yang bisa dibeli
pub(crate) const KOIN_MAKS: i32 = 9999;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ShopAction {
    BeliNasi, BeliIkanBakar, BeliBahan, BeliIkan, JualBahan, JualIkan,
}
impl ShopAction {
    pub(crate) const ALL: [ShopAction; 6] = [
        ShopAction::BeliNasi, ShopAction::BeliIkanBakar,
        ShopAction::BeliBahan, ShopAction::BeliIkan,
        ShopAction::JualBahan, ShopAction::JualIkan,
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
        }
    }
    // label baris toko + stok warung saat ini (game-ui-ux: stok
    // terlihat sebelum konfirmasi, bukan kejutan sesudahnya)
    pub(crate) fn label_stock(self, s: ShopStock) -> String {
        let stok = match self {
            ShopAction::BeliNasi => s.nasi,
            ShopAction::BeliIkanBakar => s.ikan_bakar,
            ShopAction::BeliBahan | ShopAction::JualBahan => s.bahan,
            ShopAction::BeliIkan | ShopAction::JualIkan => s.ikan,
        };
        format!("{} • Stok {}", self.label(), stok)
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
    pub(crate) ikan: i32, pub(crate) hp: i32,
}
// satu transaksi: Ok(dompet baru) atau Err(pesan penolakan jelas).
// Makanan beli langsung dimakan; HP penuh ditolak (aturan masak:
// tidak ada yang terbuang saat tenaga penuh).
pub(crate) fn shop_trade(w: Wallet, stock: ShopStock, a: ShopAction)
    -> Result<(Wallet, ShopStock), &'static str> {
    let mut o = w;
    let mut st = stock;
    match a {
        ShopAction::BeliNasi | ShopAction::BeliIkanBakar => {
            let (harga, heal) = if a == ShopAction::BeliNasi {
                (HARGA_NASI, 3)
            } else { (HARGA_IKAN_BAKAR, 4) };
            if o.hp >= 10 { return Err("Tenagamu sudah penuh, simpan koinmu."); }
            let slot = if a == ShopAction::BeliNasi {
                &mut st.nasi } else { &mut st.ikan_bakar };
            if *slot <= 0 { return Err("Stok makanan warung habis. Kembali lagi nanti."); }
            if o.koin < harga { return Err("Koinmu tidak cukup."); }
            *slot -= 1;
            o.koin -= harga;
            o.hp = (o.hp + heal).min(10);
        }
        ShopAction::BeliBahan => {
            if o.bahan >= STOK_MAKS { return Err("Bahanmu sudah penuh."); }
            if st.bahan <= 0 { return Err("Stok bahan warung habis. Kembali lagi nanti."); }
            if o.koin < HARGA_BELI_BAHAN { return Err("Koinmu tidak cukup."); }
            st.bahan -= 1;
            o.koin -= HARGA_BELI_BAHAN;
            o.bahan += 1;
        }
        ShopAction::BeliIkan => {
            if o.ikan >= STOK_MAKS { return Err("Ikanmu sudah penuh."); }
            if st.ikan <= 0 { return Err("Stok ikan warung habis. Kembali lagi nanti."); }
            if o.koin < HARGA_BELI_IKAN { return Err("Koinmu tidak cukup."); }
            st.ikan -= 1;
            o.koin -= HARGA_BELI_IKAN;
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
    }
    Ok((o, st))
}

// penghuni rumah: nama + peran deterministik dari hash bangunan
// (pcg.rs yang memutuskan ada/tidaknya); dialog pendek tema belajar
// kehidupan, 3 baris berputar dari pool peran supaya rumah berbeda
// terasa berbeda tapi rumah yang sama selalu sama.
pub(crate) const RESIDENT_NAMES: [&str; 16] = [
    "Pak Rahman", "Bu Aminah", "Pak Yusuf", "Bu Fatimah", "Pak Hasan",
    "Bu Maryam", "Pak Ibrahim", "Bu Khadijah", "Pak Salim", "Bu Halimah",
    "Pak Umar", "Bu Zainab", "Pak Ridwan", "Bu Nur", "Pak Fikri",
    "Bu Sinta",
];
pub(crate) const RESIDENT_ROLES: [&str; 6] = [
    "petani", "nelayan", "guru", "penjaga masjid", "mahasiswa", "pedagang",
];
const ROLE_LINES: [&[&str]; 6] = [
    &["Sawah tidak pernah berbohong: yang dirawat, itu yang dipanen.",
      "Slime menginjak pematang lagi. Untung ada kalian yang berkeliling.",
      "Air irigasi dibagi bergiliran. Hidup juga begitu, harus mau antre.",
      "Bibit yang baik pun butuh tanah yang sabar. Jangan tergesa menilai orang."],
    &["Sungai mengajarkan menunggu. Ikan datang pada yang tidak ribut.",
      "Dua ikan cukup untuk makan berdua. Lebih dari itu, bagikan.",
      "Arus deras jangan dilawan, ikuti sampai tenang lalu menyeberang.",
      "Kolam kampus ikannya ramah, sungai lebih jujur soal kesabaran."],
    &["Anak-anak desa belajar membaca di serambi rumahku tiap sore.",
      "Ilmu yang dibagikan tidak berkurang, malah bertambah di kepala sendiri.",
      "Bertanya itu bukan tanda bodoh, itu tanda mulai pintar.",
      "Kampus Hikari jauh, tapi semangat belajarnya sampai ke desa kami."],
    &["Masjid kami kecil, tapi pintunya tidak pernah dikunci untuk musafir.",
      "Istirahatlah sebentar. Perjalanan jauh butuh hati yang tenang.",
      "Membersihkan halaman masjid juga belajar: rapi di luar, rapi di dalam.",
      "Lentera dinyalakan bukan untuk dirinya, tapi untuk yang lewat."],
    &["Aku mahasiswa Kampus Hikari, pulang ke desa tiap akhir pekan.",
      "Tugas kuliah menumpuk, tapi membantu orang tua di ladang tetap nomor satu.",
      "Dulu aku takut merantau. Ternyata berani itu dilatih, bukan ditunggu.",
      "Kalau ke kampus, sampaikan salamku untuk Kakek Gen ya."],
    &["Warungku kecil, tapi tetangga tidak pernah pulang dengan tangan kosong.",
      "Harga jujur membuat pelanggan kembali. Untung sedikit, berkah banyak.",
      "Bahan dan ikan surplusmu kubeli. Koinnya pakai untuk bekal perjalanan.",
      "Dagangan habis bukan masalah, yang masalah kalau kepercayaan habis."],
];
// konteks tempat penghuni (pcg.rs yang menentukan dari geografi
// node): dialog menyebut sungai/sawah/kampus hanya bila benar.
pub(crate) const PLACE_GENERIC: u8 = 0;
pub(crate) const PLACE_RIVER: u8 = 1;
pub(crate) const PLACE_FIELDS: u8 = 2;
pub(crate) const PLACE_CAMPUS: u8 = 3;
pub(crate) const PLACE_MOSQUE: u8 = 4;
pub(crate) const PLACE_SHOP: u8 = 5;
fn place_line(place: u8) -> &'static str {
    match place {
        PLACE_RIVER => "Rumah kami dekat sungai; airnya menghidupi desa ini.",
        PLACE_FIELDS => "Sawah dan ladang di sekitar sini adalah dapur desa kami.",
        PLACE_CAMPUS => "Kampus Hikari tidak jauh dari sini; anak desa banyak belajar di sana.",
        PLACE_MOSQUE => "Masjid ini tempat warga berkumpul dan musafir beristirahat.",
        PLACE_SHOP => "Warung ini tempat warga bertukar kabar dan kebutuhan.",
        _ => "Desa kami kecil, tapi tetangga saling menjaga.",
    }
}
// 3 baris dialog penghuni: sapaan bernama + konteks tempat +
// baris pool peran (offset hash supaya kombinasi berbeda per rumah)
pub(crate) fn resident_lines(name: &str, role: usize, pick: usize,
                             place: u8) -> Vec<String> {
    let pool = ROLE_LINES[role % ROLE_LINES.len()];
    vec![
        format!("{}: Selamat datang di rumahku. Aku {}, {}. Duduklah sebentar.",
            name, name, RESIDENT_ROLES[role % RESIDENT_ROLES.len()]),
        format!("{}: {}", name, place_line(place)),
        format!("{}: {}", name, pool[pick % pool.len()]),
    ]
}
pub(crate) fn shopkeeper_lines(name: &str) -> Vec<String> {
    vec![
        format!("{}: Selamat datang di warungku! Aku {}.", name, name),
        format!("{}: Nasi bungkus {} koin, ikan bakar {} koin. Bahan dan ikan surplusmu kubeli juga.",
            name, HARGA_NASI, HARGA_IKAN_BAKAR),
        format!("{}: Harga jujur, tidak berubah-ubah. Belajar dagang itu belajar dipercaya.", name),
    ]
}

// ---- quest sampingan penghuni (rpg: quest = state machine yang
// disimpan di save, termasuk counter objektif; dialogue-systems:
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
pub(crate) const ESCORT_TIMEOUT: f32 = 300.0; // detik; habis = pulang, quest tetap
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
    // 99 jadi 99. Hadiah selalu ditambah; save yang meng-clamp 9999.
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
