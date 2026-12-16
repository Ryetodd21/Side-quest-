# Muse N One 0.5.4 — Linux (Arch)

JRPG pixel open-world grinding monster (Rust + wgpu/winit;
Vulkan dulu, GLES fallback).
Versi desktop Linux
x86_64, kontrol keyboard primer, mouse opsional untuk menu.

## Jalan cepat (tarball)

```sh
tar xzf muse-n-one-0.5.4-linux-x86_64.tar.gz
cd muse-n-one-0.5.4-linux-x86_64
./muse-n-one
```

Dependensi runtime Arch: `glibc alsa-lib libx11 libxkbcommon
wayland mesa vulkan-icd-loader` (binary hanya menaut langsung
libasound/libc/libm; Vulkan/GLES dan X11/Wayland dimuat wgpu/
winit saat runtime). Wayland native didukung winit; X11 juga.
Tanpa GPU Vulkan, wgpu mencoba GLES — jalur GLES belum
terverifikasi di perangkat nyata.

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
| Seret mouse (dunia kosong) | Kamera TPS (yaw 360, pitch -20..55 derajat; Pengaturan: TPS Kanan/Kiri/Orbit Lama) |
| X | Ganti bahu TPS kanan/kiri (rebindable; gamepad tidak ada tombol bebas) |
| Home / ketuk kompas HUD | Reset kamera ke utara (terhalus) |
| Shift | Sprint |
| F / J | Serang (tahan: tarik panah) |
| R / U | Skill 1 (Pedang Tameng, Tombak Terjang) |
| T | Skill 2 (Pedang Tusuk koridor, Tombak Rage) |
| Y | Dua tangan pedang (tameng ke punggung; rebindable) |
| H | Anti-Sihir pedang / Heal mage |
| Space | Lompat (lewati pagar/sumur rendah) |
| L | Parry startup 0,06 (tahan: block/guard) |
| I | Dash/roll pendek (stamina 16) |
| E / K | Bantu (volley pendamping) |
| G | Konteks: bicara/masuk/pancing/naik-turun perahu/gali |
| C | Ganti karakter |
| B / Q / Tab | Tas / equipment (ganti senjata hanya di sini) |
| M | Peta (Tab pilih tujuan, Enter jalan, Y/N konfirmasi) |
| P | Pengaturan (mode kamera TPS/Orbit, sensitivitas + balik Y) |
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

Combo tumbuh tiap 5 level: basis 3 tebasan (3/3/5 dmg), Lv5
Tebasan Bayu, Lv10 Silang Cahaya, Lv15 Putaran Daun, Lv20
Jatuh Bintang, Lv25 Gelombang Danau, Lv30 Mahkota Fajar
(total 9 tebasan, animasi/warna beda per langkah). Dua skill
buff: **Tameng** (R/U) damage fisik -50% dan **Anti-Sihir**
(H) damage sihir -60% (ludah racun, cambuk + jeritan Ponggo),
aktif 10 detik, cooldown 25 detik. Buff tetap jalan saat
ganti senjata, hilang saat tumbang, tidak disimpan di save.
Role Souls: ayunan berbiaya stamina per langkah, **Tusuk**
(T) koridor sempit panjang 4 dmg (dua tangan 5), **dua
tangan** (Y) damage +25% sweep lebih lebar tetapi block
tanpa tameng jauh lebih rapuh, guard regen stamina sangat
lambat, guard break 1,4 detik. Stance dua tangan **tidak
disimpan di save**: mulai satu tangan saat muat save, dan
reset ke satu tangan saat ganti senjata / tumbang. Sentuh:
ketuk tombol Anti/2T sekali = Anti-Sihir (ditunda 0,40
detik menunggu ketuk kedua), ketuk dua kali = dua tangan
tanpa Anti ikut cast.

## Tombak

Combo tusuk tumbuh tiap 5 level: basis 3 tusukan (4/4/6 dmg,
lebih sakit per tusukan dari pedang), Lv5 Angin Timur, Lv10
Silang Bambu, Lv15 Putaran Lontar, Lv20 Jatuh Langit, Lv25
Arus Danau, Lv30 Naga Petir (total 9, animasi/warna beda).
**Terjang** (R/U) dash berdamage 5, cooldown 6 detik,
i-frame seperti dash biasa. **Rage** (T) +1 damage,
cooldown serangan -15%, gerak +12% selama 10 detik,
cooldown 25 detik; hilang saat tumbang, tidak disimpan.

## Mage (Souls)

Catalyst cast berkomitmen: ancang-ancang 0-32%, channel,
release (orb 58%, skill 62%, Heal 66%, ganti elemen 55%),
pulih; cancel ke guard/roll/lompat/Tas/panel/konteks baru
sesudah 82% (sebelumnya konteks/pintu/dialog/peta/
Pengaturan/mancing ditolak; masuk-keluar bangunan, tangga,
dan teleport membersihkan cast, FP hangus tanpa release
menyeberang). Orb berikut tetap menunggu cooldown orb-nya
-- cancel tidak memotong anti-spam, jadi serangan berikut
sesudah orb tidak bisa menyusul di 82%. Durasi orb 0,52-0,68 dtk per langkah, skill 0,78,
Heal 0,92 (berlutut, catalyst diangkat), ganti elemen
0,46. Cast memakai FP dari pool stamina: orb 10-18,
skill 24, Heal 20, ganti elemen 6; stamina menyentuh 0 =
exhausted (cast x1,25, cooldown orb x1,45). Pose + partikel
beda per elemen (Api/Air/Petir/Tanah/Cahaya), badan atas
menghadap target lock, kaki strafe di bawahnya.
**Dua tangan catalyst** (Y; sentuh/gamepad ketuk dua kali
Heal/2T, ketuk sekali = Heal ditunda 0,40 dtk): cast
x1,22 (ganti elemen x0,85), FP x1,30, cooldown orb x1,15,
skill +1 damage, efek elemen x1,25, burst +16, Heal +2,
block lebih rapuh; orb utama tanpa +damage agar DPS tetap
di bawah panah. **Rolling Cast**: tekan Serang saat dash
atau dalam 0,45 dtk sesudahnya = cast x0,55 lebih cepat,
FP +6, cooldown orb tidak dipotong. Stance dua tangan
tidak disimpan di save.

## Rebinding + gamepad

Pengaturan > **Kontrol / Rebinding**: klik/Enter/A pada aksi,
lalu tekan tombol keyboard baru (Esc/Back/B/ketuk batal).
Tombol gamepad tetap dan ditolak saat capture. Tombol yang
bentrok **ditukar otomatis**; Esc/Enter/F1-F12/panah/
angka/Alt/Super/keypad ditolak karena cadangan menu/sistem. Cadangan lama
J/U/K/Q/Tab dan panah tetap hidup selama tidak dipakai
binding utama, dan petunjuk hanya menyebut cadangan yang
masih aktif. Binding tersimpan di save (`keys=`, save lama =
bawaan) dan ada baris reset ke bawaan. Bilah petunjuk +
panel F1 mengikuti binding nyata.

Gamepad Linux (joydev `/dev/input/js*`, tata letak Xbox;
semua js0-js3 yang terbaca digabung): stik kiri gerak
(deadzone radial 0,18; mentok = sprint), stik kanan orbit
kamera, X serang, RB skill, RT skill 2, LB parry/block,
B dash, A lompat/konfirmasi menu, Y konteks, LT Bantu,
Back Tas, Start Pengaturan, Dpad kanan Peta, Dpad atas
Heal/2T, Dpad kiri Suara, Dpad bawah pakaian, R3 ganti
karakter, L3 reset kamera. Pedang: **Dpad Atas dua kali**
= dua tangan (ketuk sekali = Anti-Sihir sesudah jendela
0,40 detik). Menu: dpad/stik kiri navigasi
(tahan = repeat), A konfirmasi, B kembali. Bila gamepad
tidak terbaca karena izin `/dev/input/js*`, panel Kontrol
menyebutnya: tambahkan user ke grup `input`
(`sudo usermod -aG input $USER`), login ulang, colok lagi.

Android: tombol gamepad (A/B/X/Y/L1/R1/L2/R2/Start/Select/
L3/R3) mengikuti pemetaan pad yang sama apa pun rebind
keyboard-nya; B = dash di gameplay dan kembali di menu,
Back Android = kembali/batal capture. Dpad Android =
navigasi menu. Stik analog Android belum didukung, jadi
gerak/sprint stik dan Dpad Heal/Peta/Suara/pakaian tidak
dijanjikan di Android (sentuh tetap penuh, termasuk dua
tangan lewat ketuk dua kali Anti/2T; gamepad Android tidak
punya jalur dua tangan).
Tombol C/Z/Mode gamepad Android tidak dipakai.
