// Warga umum: nama penghuni, dialog, jadwal fase dewasa.
use crate::*;
pub(crate) const WARN_DIST: f32 = 170.0; // pemicu peringatan membela diri
pub(crate) const REACT_DEWASA: (f32, f32, f32) = (260.0, 190.0, 58.0);
pub(crate) const RESIDENT_NAMES: [&str; 16] = [
    "Pak Rahman", "Bu Aminah", "Pak Yusuf", "Bu Fatimah", "Pak Hasan",
    "Bu Maryam", "Pak Ibrahim", "Bu Khadijah", "Pak Salim", "Bu Halimah",
    "Pak Umar", "Bu Zainab", "Pak Ridwan", "Bu Nur", "Pak Fikri",
    "Bu Sinta",
];

// konteks tempat penghuni (pcg.rs yang menentukan dari geografi
// node): dialog menyebut sungai/sawah/kampus hanya bila benar.
pub(crate) const PLACE_GENERIC: u8 = 0;
pub(crate) const PLACE_RIVER: u8 = 1;
pub(crate) const PLACE_FIELDS: u8 = 2;
pub(crate) const PLACE_CAMPUS: u8 = 3;
pub(crate) const PLACE_MOSQUE: u8 = 4;
pub(crate) const PLACE_SHOP: u8 = 5;
pub(crate) fn place_line(place: u8) -> &'static str {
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


// aktivitas per peran + fase; pick = variasi deterministik per
// NPC/hari supaya tidak semua orang bergerak serempak.
pub(crate) fn activity_for(role: usize, phase: Phase, pick: usize)
    -> Activity {
    use Activity::*;
    match phase {
        Phase::Night => Home,
        Phase::Dawn => if pick % 3 == 0 { Mosque } else { Market },
        Phase::Midday => if pick % 2 == 0 { Mosque } else { Market },
        Phase::Evening => if pick % 3 == 0 { Plaza } else { Market },
        Phase::Morning | Phase::Afternoon => match role % 6 {
            0 => petani::WORK, 1 => nelayan::WORK,
            2 => guru::WORK, 3 => penjaga_masjid::WORK,
            4 => mahasiswa::WORK, _ => pedagang::WORK,
        },
    }
}

// dialog kontekstual warga aktif: peran + tempat + fase + mood.
// Dua baris: reaksi atas pilihan pemain + info tempat/waktu.
pub(crate) fn social_lines(name: &str, role: usize, place: &str,
                           phase: Phase, mood: i32, rep: i32,
                           a: SocialAction, pick: usize)
    -> Vec<String> {
    let role_name = RESIDENT_ROLES[role % RESIDENT_ROLES.len()];
    let first = match a {
        SocialAction::Greet => {
            if mood >= 2 {
                format!("{name}: Eh, kalian lagi! Senang bertemu. Aku {name}, {role_name} di sini.")
            } else if mood <= -2 {
                format!("{name}: Hmm. Kamu lagi. Ada perlu apa?")
            } else {
                format!("{name}: Selamat {}! Aku {name}, {role_name}.",
                        phase_label(phase))
            }
        }
        SocialAction::Ask => {
            if rep >= 8 {
                format!("{name}: Tanya saja, kalian sudah seperti keluarga di sini.")
            } else if mood <= -2 {
                format!("{name}: Tanya orang lain saja. Aku sedang tidak ingin diganggu.")
            } else {
                format!("{name}: Boleh, tanya apa? Aku {role_name}, lagi {}.",
                        Activity::label(match phase {
                            Phase::Night => Activity::Home,
                            _ => activity_for(role, phase, pick),
                        }))
            }
        }
        SocialAction::Help => format!(
            "{name}: Wah, terima kasih! Bantuan kecil seperti ini tidak kulupakan."),
        SocialAction::Antagonize => {
            if mood <= -3 || rep <= -8 {
                format!("{name}: Jauhi aku! Tolong, ada orang mengganggu!")
            } else {
                format!("{name}: Hei, jaga bicaramu. Kami di sini saling menghormati.")
            }
        }
    };
    let second = match a {
        SocialAction::Ask => {
            let tips = [
                "Warung terdekat ditandai TOKO; desa yang ramah memberi harga lebih murah.",
                "Slime ancang-ancang oranye: dengarkan dentingnya, tekan Parry tepat sebelum terjangan.",
                "Dekati air dan tekan Pancing; tunggu tanda seru, baru tarik kailnya.",
                "Peta membuka perjalanan cepat ke desa yang sudah ditemukan.",
                "Penghuni rumah kadang memberi quest; hadiahnya koin untuk bekal.",
                "Pakaian baru bisa dibeli di warung. Gaya juga bagian perjalanan.",
            ];
            format!("{name}: {}", tips[pick % tips.len()])
        }
        _ => format!("{name}: Sekarang {} di {}. Warga di sini {}",
                     phase_label(phase), place,
                     if rep >= 8 { "menganggap kalian keluarga sendiri." }
                     else if rep <= -8 { "sedang kesal pada kalian. Perbaiki dengan membantu." }
                     else { "saling menjaga seperti keluarga." }),
    };
    vec![first, second]
}
