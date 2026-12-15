# Shell wgpu/winit Muse N One (bukan game utama)

Fase 3 migrasi wgpu (ARCHITECTURE §13): rumah baru untuk
window/input/HUD/audio/save di crate terpisah. **Game utama
macroquad tetap default, gate HP belum lulus, dan sistem
gameplay (combat, NPC, quest, PCG dunia, senjata) belum
migrasi** — shell ini playable sebatas berjalan di dunia chunk
prosedural placeholder, bukan Muse N One yang utuh. Nama crate
tetap `spike-wgpu` (folder/package tidak diganti supaya APK
bisa install berdampingan dan riwayat PR tidak putus); yang
bernama shell adalah fase, label, dan APK-nya.

Yang jalan di shell:

- Window Linux (X11/Wayland) + Android NativeActivity, backend
  **Vulkan dulu, GLES fallback** (instance+surface dibuat ulang
  per backend). Fallback GLES baru terbukti di level request
  adapter/device — belum terbukti render di perangkat GLES.
- Pemain bergerak relatif kamera (batas dunia ±500 m sama
  game utama): WASD/panah + Shift sprint (keyboard tanpa
  Shift tidak sprint; joystick/stik dorong penuh >0,92
  sprint), alias W/panah dan Shift kiri/kanan ditahan
  terpisah, dash selalu magnitudo penuh,
  joystick sentuh + tombol ATK/DSH/SKL/MUT/SAVE multi-touch
  (jari joystick, tombol, dan orbit bersamaan), kamera TPS
  soulslike Kanan (jarak 6,0 m, pitch -20..55 derajat
  bawaan 12, FOV 58, bahu halus 0,45 m, tanpa crosshair
  (belum ada bidik ranged/musuh lock-on; framing lock-on
  baru matematika), pull-in tanah/pohon lantai 0,55 m +
  mata >= tanah+0,35; tanpa Pengaturan/ganti bahu/Orbit
  di shell — paritas sebagian) seret mouse/sentuh (tanda
  sama game utama) + roda zoom 3,5..8,5 m khusus shell
  (game utama 6,0 m, lock-on framing adaptif), gamepad Linux joydev
  `/dev/input/js0..3` (stik kiri gerak, stik kanan kamera TPS,
  X serang, B dash, RB skill, Back bisu, Start simpan).
  Android: tombol gamepad masuk lewat winit sebagai native
  keycode `AKEYCODE_BUTTON_*` (X/B/R1/Select/Start), dpad
  sebagai panah; **sumbu analog Android tidak diekspos
  winit 0.30**, jadi stik analog Android belum jalan.
- Streaming chunk 7×7 (16 m) mengikuti pemain dengan
  hysteresis satu cincin (resident maks 9×9 dipertahankan
  tanpa digambar supaya bolak-balik batas chunk tidak
  upload ulang; antrean luar radius dibuang),
  generate+upload berbudget 192 KiB/frame
  (budget lunak, item pertama selalu maju) urut prioritas
  `../src/optim.rs` yang sama dengan game utama (jarak,
  pandang, lead kecepatan pemain). Pohon instanced 1 draw per
  chunk berpohon, cull frustum chunk (tanpa fog shader/
  fog cull) — FPS shell tetap tidak sebanding renderer
  utama.
- Sprite hero billboard (atlas tile alpha-cutout, placeholder
  blok warna, bukan aset final Codixel), HUD panel status
  (backend/FPS/level/XP/koin/pos/seed/suara), teks blok 3×5
  alfanumerik penuh, joystick + tombol yang digambar dari
  tata letak yang sama dengan hit-test sentuh/mouse (hit
  mengenai tombol paling atas saat overlap). Aspek HUD
  di-clamp 1..4 untuk gambar+hit-test, jadi layar sempit/
  portrait tidak mendorong HUD keluar layar. Rebuild HUD
  di-cache: teks status maks 10 Hz, sentuh/aspek langsung.
- Save subset format sama game utama (`key=value` berversi):
  shell memiliki `seed/level/xp/koin/pos/vol/muted`, baris
  lain (quest, senjata, keys, …) dipertahankan apa adanya.
  Linux menulis file yang sama persis dengan game utama
  (`$XDG_DATA_HOME/muse-n-one/muse_n_one_save.txt`, fallback
  `~/.local/share/...`); Android menulis internal data path
  paket shell — format kompatibel, file tidak berbagi antar
  paket (sandbox Android). **Shell tidak membuat save
  bersama pertama**: bila file Linux belum ada, simpan
  diblokir + HUD `SAVE UTAMA BELUM ADA` (buka game utama
  dulu, lalu restart shell); save sendiri Android boleh
  dibuat shell. Tiap simpan membaca ulang file segar dan
  menggabung: baris asing + field yang tidak diubah shell
  sejak muat/simpan terakhir diambil dari file segar, jadi
  progres game utama di tengah sesi tidak tertimpa data
  basi. Save korup/versi lebih baru **tidak pernah
  ditimpa**; utama hilang/korup jatuh ke `.bak` valid
  (utama versi lebih baru tidak jatuh ke `.bak` lama).
  Tulis atomik tmp unik per proses → .bak → rename.
  Autosave 10 dtk bila kotor, simpan saat suspend/tutup,
  tombol SAVE / F5 / Start gamepad.
  Batas save shell: baca maks 64 KiB dan 96 baris pertama
  (baris asing di luar itu hilang saat shell menulis
  ulang); `level` di-clamp 1..30, `xp` 0..100.000, `koin`
  0..9.999, `pos` ±500 m, `vol` 0..1; `version`/`seed`/
  `level` rusak atau versi lebih baru ditolak, field lain
  yang rusak jatuh ke default/clamp per field, kunci
  duplikat nilai terakhir menang dan ditulis sekali.
  Tidak ada lock antar-proses: field yang diubah game
  utama dan shell bersamaan dimenangkan penulis terakhir.
- Audio cpal (ALSA Linux, Oboe Android): mixer bus
  master/musik/efek/warga, gain kuadrat slider, musik nada
  sintesis pelog pelan + SFX sintesis (serang/dash/skill/
  langkah/UI). Satu jalur `Mixer::render` untuk semua suara —
  mute/master 0 membungkam semuanya, tidak ada bypass.
  Device audio tidak ada = shell jalan senyap + pesan HUD.

## Linux

```sh
# dari luar folder proyek: .cargo/config.toml utama (vendor macroquad)
# tidak boleh ikut shell
cd /tmp
cargo run --release --manifest-path /path/ke/pixel/spike-wgpu/Cargo.toml
# headless (offscreen 1280x720, simulasi pemain sprint +
# streaming mengikuti, cek audio mixer, tulis PPM):
cargo run --release --manifest-path /path/ke/pixel/spike-wgpu/Cargo.toml -- --headless 300 shell.ppm
# argumen tidak valid (frame 0/bukan angka/argumen ekstra) -> exit 2
```

Kontrol: WASD/panah gerak, Shift sprint, F/J serang, R skill,
Space/I dash, M bisu, -/= volume master, F5 simpan, Esc keluar, seret mouse
kamera TPS, roda zoom. Linux butuh libasound runtime untuk audio
(ALSA); tanpa itu shell tetap jalan senyap.

Headless di VM ini memakai mesa llvmpipe lokal (ekstrak di
`target/mesa/`, tidak ikut repo). Env persisnya, dari folder
shell:

```sh
SPIKE=$PWD
VK_ICD_FILENAMES=$SPIKE/target/mesa/usr/share/vulkan/icd.d/lvp_icd.json \
LD_LIBRARY_PATH=$SPIKE/target/mesa/usr/lib/x86_64-linux-gnu \
  $SPIKE/target/release/spike-wgpu --headless 300 /tmp/shell.ppm
```

Angka llvmpipe adalah bukti pipeline jalan di host, **bukan**
FPS GPU/HP. Preview: `../art-preview/shell-wgpu.png`.

## Android

```sh
export JAVA_HOME=... ANDROID_HOME=... NDK_HOME=...
sh build-apk.sh   # -> target/shell-apk/muse-n-one-wgpu-shell.apk
```

NativeActivity + winit `android-native-activity`, tanpa Java,
**minSdk 24** (Vulkan Android mulai API 24; game utama
minSdk 18). Package `rust.spike_wgpu` terpisah, bisa install
berdampingan dengan game utama. APK hanya berisi
`lib/arm64-v8a` (arm64 saja, tidak ada armeabi-v7a/x86_64).
Build butuh cmake + `ANDROID_NDK_ROOT` (di-set script dari
`NDK_HOME`) untuk oboe-sys audio cpal. Password keystore
diberikan ke apksigner lewat env (`KEYSTORE_PASS`, opsional
`KEY_PASS`), bukan argv.
**Belum terverifikasi di HP** (gate belum lulus): notch/
safe-area (manifest fullscreen tanpa mode cutout/inset
khusus, HUD bisa tertutup notch), tombol Back Android
(tidak ditangani eksplisit; perilaku NativeActivity/winit
belum dibuktikan), arm64 di perangkat nyata, backend
Vulkan/GLES, sentuh, audio, dan save Android.
