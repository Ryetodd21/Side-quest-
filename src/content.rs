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
        "Narator: Di Desa Hikari, Muse dan Hana tumbuh seperti anak lain: penasaran dan penuh tanya.",
        "Kakek: Hidup ini perjalanan belajar. Bukan soal siapa paling kuat.",
        "Kakek: Ambillah empat senjata ini. Tiap senjata mengajarkan satu pelajaran.",
        "Warga: Tolong! Slime liar menyerang kebun kami!",
        "Muse: Aku bantu! Hana, ayo! Kalahkan 3 slime!",
    ],
    &[
        "Warga: Terima kasih! Kebun kami selamat.",
        "Kakek: Kalian belajar keberanian hari ini. Tapi dunia lebih luas dari desa ini.",
        "Kakek: Kristal Cahaya di menara jauh mulai redup. Slime bermunculan di mana-mana.",
        "Hana: Kami akan pergi melihatnya. Sambil jalan, kami belajar dari tiap tempat.",
    ],
    &[
        "Narator: Hutan mengajarkan kesabaran. Pohon besar pun tumbuh perlahan.",
        "Muse: Tombakku butuh fokus. Hidup juga begitu: satu sasaran, hati tenang.",
        "Narator: Di kejauhan, menara kristal terlihat samar.",
        "Hana: Terus jalan. Kalahkan slime yang menghalangi, kumpulkan pelajarannya.",
    ],
    &[
        "Narator: Gurun itu panas dan sepi. Air harus direncanakan, langkah harus dipikir.",
        "Hana: Seperti panah: bidik dulu, baru lepas. Rencana menyelamatkan tenaga.",
        "Warga pengembara: Anak muda, kalian belajar cepat. Kristal itu menunggu orang seperti kalian.",
        "Muse: Kami bukan yang terkuat. Kami hanya tidak berhenti belajar.",
    ],
    &[
        "Narator: Salju menutupi jalan. Dingin menguji ketekunan.",
        "Hana: Sihir adalah ilmu. Makin dipelajari, makin terang jalan kita.",
        "Kakek (surat): Ingat, merawat diri dan sesama juga bagian perjalanan.",
        "Muse: Masak, istirahat, lalu lanjut. Pelan tapi pasti sampai.",
    ],
    &[
        "Narator: Slime makin besar dan berani. Dunia memang makin berat, seperti hidup.",
        "Muse: Dulu aku gemetar melihat slime kecil. Sekarang aku tahu caranya.",
        "Narator: Pengalaman adalah guru yang tidak pernah berbohong.",
        "Hana: Ayo, sedikit lagi menuju menara kristal!",
    ],
    &[
        "Narator: Di kaki menara, cahaya kristal berkedip lemah.",
        "Hana: Kristal ini redup bukan karena musuh, tapi karena orang berhenti belajar.",
        "Muse: Keberanian, kesabaran, rencana, ilmu... empat pelajaran itu kuncinya.",
        "Narator: Muse dan Hana mengangkat senjata mereka. Cahaya mulai kembali.",
    ],
    &[
        "Narator: Cahaya Kristal menyala lagi, menerangi desa dan dunia yang luas.",
        "Kakek: Kalian membuktikan: belajar kehidupan adalah perjalanan seumur hidup.",
        "Hana: Kami akan terus berjalan, menolong, dan belajar. Dunia ini masih luas!",
        "Narator: Petualangan bebas dimulai. Kumpulkan pelajaran sebanyak-banyaknya!",
    ],
    &[
        "Narator: Di timur salju, Gunung Kuil menjulang. Tangga batunya sepi, lenteranya padam.",
        "Hana: Kuil ini dulu tempat orang belajar diam dan mendengar diri sendiri.",
        "Muse: Slime besar berkumpul di sini. Yang bertanduk itu... lebih sabar, lebih berat.",
        "Narator: Musuh yang berat tidak dilawan dengan tergesa. Amati ancang-ancangnya.",
    ],
    &[
        "Kakek (surat): Kalian sudah jauh. Ingat pulang: desa juga guru yang baik.",
        "Ibu Sari (surat): Ikan di kolam desa sedang banyak. Memancing mengajarkan menunggu.",
        "Muse: Menunggu, memasak, menolong warga... pelajaran kecil yang menguatkan.",
        "Hana: Nyalakan lagi lentera kuil, lalu kita pulang membawa cahaya.",
    ],
    &[
        "Narator: Lentera Gunung Kuil menyala. Cahaya kristal dan cahaya kuil saling menyapa.",
        "Kakek: Kalian pulang bukan sebagai pahlawan, tapi sebagai murid kehidupan yang tekun.",
        "Hana: Kami akan terus belajar: dari desa, hutan, gurun, salju, dan gunung.",
        "Narator: Petualangan bebas berlanjut. Dunia luas, pelajaran tidak habis.",
    ],
];
pub(crate) const NPC_NAMES: [&str; 3] = ["Kakek Gen", "Ibu Sari", "Pak Bimo"];
// dialog warga: petunjuk skill hidup + cerita, berubah setelah bab awal
pub(crate) fn npc_lines(npc: usize, chapter: usize) -> &'static [&'static str] {
    match (npc, chapter >= 4) {
        (0, false) => &["Kakek Gen: Pedang bercombo tiga tebasan, tombak menusuk jauh tapi lambat. Keduanya paling berat.",
            "Kakek Gen: Kumpulkan 3 bahan dari slime, masaklah. Merawat diri itu juga belajar.",
            "Kakek Gen: Kalau lelah, pulang ke desa. Istirahat bukan menyerah."],
        (0, true) => &["Kakek Gen: Cahaya kristal makin terang. Kalian tumbuh tanpa kusadari.",
            "Kakek Gen: Di timur salju ada Gunung Kuil. Slime bertanduk di sana berat, amati dulu.",
            "Kakek Gen: Ilmu yang dibagikan tidak pernah berkurang. Ajari yang lain juga."],
        (1, false) => &["Ibu Sari: Kolam di tenggara desa ikannya banyak, Nak.",
            "Ibu Sari: Dekati air, tekan tombol Pancing, tunggu sampai ada tanda seru, lalu tarik!",
            "Ibu Sari: Dua ikan bisa dimasak jadi tenaga. Menunggu itu pelajaran juga."],
        (1, true) => &["Ibu Sari: Kebun kami aman berkat kalian. Warga desa bangga sekali.",
            "Ibu Sari: Kalau HP menipis, memancinglah sebentar. Tenang, lalu lanjut lagi.",
            "Ibu Sari: Hana makin mahir sihirnya. Kamu juga, Muse. Terus belajar ya."],
        (_, false) => &["Pak Bimo: Slime menginjak sawahku! Untung kalian datang.",
            "Pak Bimo: Slime ancang-ancang oranye mau menerjang. Dengarkan dentingnya, lalu tekan Parry!",
            "Pak Bimo: Panah ditahan dulu untuk menarik tali. Sihir melambatkan musuh, skill-nya petir!"],
        (_, true) => &["Pak Bimo: Panen tahun ini bagus. Desa Hikari hidup lagi.",
            "Pak Bimo: Ke timur terus: hutan, gurun, salju, lalu Gunung Kuil. Jauh, tapi bisa.",
            "Pak Bimo: Yang bertanduk jangan dilawan sendirian. Minta bantuan temanmu."],
    }
}
