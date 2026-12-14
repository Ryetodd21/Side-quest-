# Muse N One 0.5.0 — Linux (Arch)

JRPG pixel open-world grinding monster (Rust + macroquad).
Versi desktop Linux
x86_64, kontrol keyboard primer, mouse opsional untuk menu.

## Jalan cepat (tarball)

```sh
tar xzf muse-n-one-0.5.0-linux-x86_64.tar.gz
cd muse-n-one-0.5.0-linux-x86_64
./muse-n-one
```

Dependensi runtime Arch: `glibc alsa-lib libx11 mesa`
(binary hanya menaut langsung libasound/libc/libm; libX11 dan
libGL dimuat miniquad saat runtime). Wayland: jalan lewat
XWayland (backend X11 bawaan miniquad).

## Install Arch (makepkg)

Taruh `PKGBUILD` dan tarball di folder yang sama, lalu:

```sh
makepkg -si
muse-n-one
```

## Save progres

Save grinding baru: level/XP/HP/koin/inti/upgrade senjata/
pakaian/alat/reputasi/posisi/perahu/rekor boss + pengaturan
tersimpan otomatis tiap 15 detik (atomik + cadangan .bak) di
`$XDG_DATA_HOME/muse-n-one/` atau `~/.local/share/muse-n-one/`.
Layar judul: **Lanjut** meneruskan save, **Mulai Baru**
menimpa sesudah konfirmasi. Pengaturan punya Simpan sekarang
dan Hapus save. Boss malam **Ponggo** (kuyang Gorontalo)
muncul di mangrove/hutan jati/bambu/dekat masjid.

## Kontrol keyboard

| Tombol | Aksi |
|---|---|
| WASD / Panah | Gerak relatif kamera / kemudi perahu |
| Seret mouse (dunia kosong) | Orbit kamera (yaw 360, pitch 22-62 derajat) |
| Home / ketuk kompas HUD | Reset kamera ke utara (terhalus) |
| Shift | Sprint |
| F / J | Serang (tahan: tarik panah) |
| R / U | Skill 1 (Pedang Tameng, Tombak Terjang) |
| T | Skill 2 (Pedang Anti-Sihir, Tombak Rage) |
| Space | Lompat (lewati pagar/sumur rendah) |
| L | Parry (tahan: block) |
| I | Dash |
| E / K | Bantu (volley pendamping) |
| G | Konteks: bicara/masuk/pancing/naik-turun perahu/gali |
| C | Ganti karakter |
| B / Q / Tab | Tas / equipment (ganti senjata hanya di sini) |
| M | Peta (Tab pilih tujuan, Enter jalan, Y/N konfirmasi) |
| P | Pengaturan (termasuk sensitivitas + balik Y kamera) |
| V | Suara / volume |
| O | Ganti pakaian |
| 1–4 / 1–8 | Pilihan sosial / baris Tas |
| Panah + Enter | Navigasi panel (Pengaturan/Tas/Toko/Suara) |
| Y / N | Ya / tidak (quest, toko, peta) |
| Enter / Space | Lanjut dialog |
| Esc | Tutup panel |
| F1 | Bantuan kontrol di dalam game |
| F3 | Overlay FPS |
| F11 / Alt+Enter | Layar penuh |

Judul: Enter mulai grinding, N acak+mulai, R seed acak, Panah kiri/kanan
ganti seed, ketik angka untuk seed.

## Kredit suara

39 suara rekaman CC0/CC-BY, kredit lengkap di `SOUNDS.md`.

## Pedang

Combo tumbuh tiap 5 level: basis 3 tebasan (2/2/3), Lv5
Tebasan Bayu, Lv10 Silang Cahaya, Lv15 Putaran Daun, Lv20
Jatuh Bintang, Lv25 Gelombang Danau, Lv30 Mahkota Fajar
(total 9 tebasan, animasi/warna beda per langkah). Dua skill
buff: **Tameng** (R/U) damage fisik -50% dan **Anti-Sihir**
(T) damage sihir -60% (ludah racun, cambuk + jeritan Ponggo),
aktif 10 detik, cooldown 25 detik. Buff tetap jalan saat
ganti senjata, hilang saat tumbang, tidak disimpan di save.

## Tombak

Combo tusuk tumbuh tiap 5 level: basis 3 tusukan (3/3/4,
lebih sakit per tusukan dari pedang), Lv5 Angin Timur, Lv10
Silang Bambu, Lv15 Putaran Lontar, Lv20 Jatuh Langit, Lv25
Arus Danau, Lv30 Naga Petir (total 9, animasi/warna beda).
**Terjang** (R/U) dash berdamage 5, cooldown 6 detik,
i-frame seperti dash biasa. **Rage** (T) +1 damage,
cooldown serangan -15%, gerak +12% selama 10 detik,
cooldown 25 detik; hilang saat tumbang, tidak disimpan.
