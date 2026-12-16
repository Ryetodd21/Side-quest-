# Build Muse N One

Catatan build supaya clone segar bisa dibangun di mesin lain.
`README.md` milik user tidak disentuh; ini file terpisah.

## Toolchain (stable terbaru terverifikasi 2026-12-12)

- Rust stable 1.100.1 (`rustup check`: up to date) + target
  Android: `rustup target add aarch64-linux-android`
- JDK 25 LTS (Temurin 25.0.5.1; JDK 17 juga teruji jalan)
- Android SDK: platform 37.1 + build-tools 37.0.0
  (override `ANDROID_PLATFORM` / `BUILD_TOOLS` bila perlu)
- Android NDK r30 (`30.0.16248370`)
- Sejak migrasi wgpu (2026-12-15/16) game utama Rust +
  wgpu 31 + winit 0.30 + audio FFI Rust (AAudio/OpenSL ES Android, cpal Linux); macroquad/miniquad dan patch
  lokalnya sudah dihapus. APK dibangun script repo
  `tools/build-apk.sh`: cargo cdylib + javac
  `tools/android/MainActivity.java` (subclass NativeActivity,
  immersive fullscreen + cutout shortEdges) + aapt2 + d8 +
  zipalign + apksigner. Package tetap `rust.pixel`, label
  "Muse N One", signer debug yang sama — install di atas APK
  lama aman dan save lama terbaca. **minSdk naik 18 -> 24**
  (Vulkan Android); HP API 18-23 tidak bisa memasang build ini.
  targetSdk tetap 29. Build Android butuh cmake +


## Build APK

```sh
export JAVA_HOME=/path/ke/jdk25
export ANDROID_HOME=/path/ke/android-sdk
export NDK_HOME=$ANDROID_HOME/ndk/30.0.16248370
sh tools/build-apk.sh
cp target/manual-apk/pixel.apk ../pixel.apk
```

Hasil: APK arm64 debug-signed, label "Muse N One", landscape,
versionName dari `Cargo.toml`, minSdk 24. Entry Android
`android_main` di `src/main.rs` (android-activity
NativeActivity); `src/lib.rs` meng-include `main.rs` yang sama
sebagai cdylib. Backend dicoba Vulkan dulu lalu GLES;
fallback GLES baru terbukti di level request adapter/device,
belum render di perangkat GLES nyata.

Unduh komponen SDK tanpa sdkmanager (mis. proxy Java gagal):
zip resmi `https://dl.google.com/android/repository/` —
`android-ndk-r30-linux.zip`, `build-tools_r37_linux.zip`,
`platform-37.1_r01.zip`; verifikasi sha1 dari
`repository2-3.xml`, unzip ke `ndk/30.0.16248370`,
`build-tools/37.0.0`, `platforms/android-37.1`.

## Suara rekaman ter-embed (base64 teks)

39 suara rekaman asli CC0/CC-BY (kredit di `SOUNDS.md`) tidak
disimpan sebagai file biner di repo: snapshot push teks menolak
biner, dan clone segar harus compile tanpa folder `assets/`.
Byte OGG-nya ada sebagai base64 di `src/sfx_data.rs`
(@generated, ~1,2 MB teks; APK tidak ikut membesar, decoder
lewton di `src/audio_backend.rs` (mixer bersama)). Folder
`assets/` lokal saja dan di-gitignore. Regenerasi sesudah
menambah/mengganti suara: taruh OGG hasil proses (trim,
stereo, puncak -1 dB, loop crossfade) di
`assets/sfx/snd<indeks>.ogg`, lalu:

```sh
python3 tools/gen-sfx-data.py
cargo test --release --offline  # checksum FNV tiap suara cocok
```

## Tes

```sh
cargo test          # sweep PCG 40 seed (debug)
cargo test --release # sweep PCG penuh 200 seed
cargo test --release profil -- --ignored --nocapture
# profiling host scene terburuk (chunk terpadat/hutan/gunung/
# hub, 9 chunk, mesh entitas); angka host, bukan FPS HP
```

## vendor/ dan .cargo/config.toml (lokal, tidak ikut repo)

Di mesin ini build berjalan offline: `.cargo/config.toml`
mengarahkan crates-io ke folder `vendor/`. Keduanya lokal dan
di-gitignore — clone segar TIDAK memilikinya dan build normal
mengambil crate dari jaringan. Untuk membuat ulang vendor
offline di mesin baru:

```sh
rm -rf .cargo vendor        # pastikan tidak ada config vendor lama
cargo vendor vendor         # mencetak snippet config
mkdir -p .cargo
# tempel snippet cetakan cargo vendor ke .cargo/config.toml
cargo test --offline        # verifikasi
```

## Cargo.lock

`Cargo.lock` saat ini `version = 3` dan tetap valid; jalur
build baru tidak lagi menolak lockfile v4 bila cargo menulisnya
kelak. Refresh vendor sesudah upgrade dependensi: hapus
`.cargo` + `vendor`, `cargo vendor vendor`, pasang ulang
snippet config, verifikasi `cargo test --release --offline`
+ `sh tools/build-apk.sh`.

## Versi engine (toolchain terverifikasi 2026-12-12)

- Game `0.5.2` (`Cargo.toml`; badge `v0.5.2` di layar judul dari
  `CARGO_PKG_VERSION`, `versionName` APK ikut).
- rustc/cargo 1.100.1 stable terbaru; edition **2024**.
- wgpu 31 + winit 0.30 + fontdue + lewton + cpal 0.15 Linux saja +
  bytemuck + pollster (+ android-activity di Android):
  295 entri Cargo.lock semua platform. macroquad/miniquad
  tidak ada lagi di dependensi game utama.
- NDK r30 + build-tools 37 + platform 37.1 + JDK 25 LTS:
  stable terbaru yang bisa diambil VM ini (sha1 zip resmi
  terverifikasi), APK terbangun + align + sign terverifikasi.
- `[profile.release]`: `lto = "fat"`, `codegen-units = 1`,
  `strip = "symbols"` (panic tetap unwind untuk panic hook).

## Build Linux (Arch) + keyboard

Binary native x86_64 glibc, window 1280x720 resizable,
F11/Alt+Enter layar penuh (winit), present vsync wgpu.
Headless: `./target/release/pixel --headless <frame> <file.ppm>
[play]` render offscreen wgpu (butuh ICD Vulkan/GLES; di VM
ini SwiftShader).
Keyboard primer (F1 bantuan di game, tabel di
`README-LINUX.md`), mouse opsional menu, HUD desktop tanpa
joystick/tombol sentuh. Save progres grinding atomik
(src/save.rs) di folder data XDG/Android, autosave 15 dtk.

```sh
cargo build --release --offline --bin pixel
./target/release/pixel --help
```

Runtime Arch: `glibc alsa-lib libx11 libxkbcommon wayland
mesa vulkan-icd-loader` (ldd langsung: libasound/libc/libm;
Vulkan/GLES/X11/Wayland di-dlopen wgpu/winit). Wayland native
+ X11. Paket: tarball
`muse-n-one-0.5.2-linux-x86_64.tar.gz` (binary + README +
SOUNDS.md + .desktop + PKGBUILD); install Arch taruh
PKGBUILD + tarball sefolder lalu `makepkg -si`.

## Catatan build 2026-12-13
APK 1.819.283 byte (v0.5.0, versionCode 500, signer debug
sama) + tarball Linux 1.898.540 byte terbangun sesudah fix
review audio ronde 1; 115 tes release lulus (2 ignored),
0 warning bin.
Sesudah fix review audio ronde 2 (hewan satu spesies, vol save
non-finite, echo per take, landing permukaan, urutan pitch
elemen mage, readiness hewan): APK 1.819.283 byte + tarball
Linux 1.899.147 byte; 116 tes release lulus (2 ignored),
0 warning bin.
Sesudah fix review audio ronde 3 (4 pemanggil langsung
play_sfx lewat wrapper bus/mute, hujan awal + echo dasar
sesudah echo-pitch di antrean tertunda, panel volume/mute
autosave saat berubah, katak petang+malam): APK 1.819.283
byte + tarball Linux 1.900.523 byte; 117 tes release lulus
(2 ignored), 0 warning Rust (javac/apksigner tetap warning
toolchain lama).
Sesudah fix review audio ronde 4 (tes allowlist play_sound
main 7 loop + audio 1 inti, langkah volume mentok clamp
tanpa autosave/probe, probe wakil bus + unmute terdengar,
docs katak petang+malam + loop rekaman 8,5/masjid 6/
hujan 5,2 dtk): APK 1.819.283 byte + tarball Linux
1.900.434 byte; 118 tes release lulus (2 ignored),
0 warning Rust (javac/apksigner tetap warning toolchain
lama).

## Catatan build migrasi wgpu 2026-12-16
Gameplay penuh pindah macroquad -> wgpu/winit/audio-FFI (lapisan
`src/platform.rs` + `src/wgpu_render.rs` + `src/host.rs` +
`src/audio_backend.rs`; modul gameplay/PCG/save/audio data
dipakai ulang). `spike-wgpu/` dan `patches/` dihapus lokal (stub README pensiun; file lama di GitHub aman dihapus manual), vendor
diregenerasi (lokal, ~662 MB semua platform, offline check
lulus). Terukur: 170 tes release lulus (3 ignored, sweep 200
seed), APK 3.809.850 byte (package rust.pixel, versionCode
500, minSdk 24, signer SHA-256 sama dengan APK lama), binary
Linux 10.266.952 byte, headless SwiftShader Vulkan 220 frame
judul + 300 frame gameplay render benar (preview
`art-preview/wgpu-title.png` + `wgpu-play.png`). Belum
terverifikasi HP: backend/FPS/panas, sentuh multi-touch,
immersive/notch, tombol Back, gamepad Android (stik analog
tidak diekspos winit 0.30), audio AAudio/OpenSL ES, install-over + save
lama di perangkat nyata.

## Catatan build 0.5.1 (2026-12-16)
Versi naik 0.5.0 -> 0.5.1 (versionCode 500 -> 501) tanpa
perubahan gameplay: APK migrasi wgpu pertama dan APK fix
AAudio sama-sama versionCode 500, dan HP user masih crash
`__cxa_pure_virtual` sesudah memasang file fix, padahal audit
APK fix tidak menemukan simbol itu. versionCode baru memastikan
jalur upgrade Android memasang paket baru.
Package `rust.pixel`, signer, minSdk 24, dan format save
tidak berubah; badge judul harus terbaca `v0.5.1`.

## Catatan build 0.5.2 (2026-12-16)
Notifikasi (banner + popup kill/drop/XP) pindah ke ujung
atas layar di kolom tengah antara panel HP dan pojok
Peta/Pengaturan; badge judul `v0.5.2`, versionCode 502.
