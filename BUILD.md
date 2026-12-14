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
- TIDAK butuh cargo-quad-apk lagi: versi terakhirnya 0.1.4
  (crates.io) dan parser Cargo bawaannya menolak edition 2024 +
  lockfile v4. cargo-apk/xbuild tidak cocok: keduanya jalur
  NativeActivity/android-activity, sedangkan miniquad memakai
  MainActivity Java sendiri + entry `quad_main` (tidak ada
  `ANativeActivity_onCreate` di .so). APK dibangun script repo
  `tools/build-apk.sh`: cargo cdylib + javac MainActivity
  miniquad (patch lokal) + aapt2 + d8 + zipalign + apksigner.
  Manifest/dex/signer hasil script semantik identik keluaran
  cargo-quad-apk lama (signer debug yang sama, upgrade install
  di atas APK lama aman).

## Build APK

```sh
export JAVA_HOME=/path/ke/jdk25
export ANDROID_HOME=/path/ke/android-sdk
export NDK_HOME=$ANDROID_HOME/ndk/30.0.16248370
sh tools/build-apk.sh
cp target/manual-apk/pixel.apk ../pixel.apk
```

Hasil: APK arm64 debug-signed, label "Muse N One", landscape,
versionName dari `Cargo.toml`. Patch miniquad lokal ada di
`patches/miniquad/` dan ikut repo lewat `[patch.crates-io]` —
jangan dihapus, itu perlindungan crash sentuhan di Android.
Entry Android `quad_main` diekspor `src/main.rs`
(`#[unsafe(no_mangle)]`, edition 2024); `src/lib.rs`
meng-include `main.rs` yang sama sebagai cdylib.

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
kecil di `src/audio.rs` tanpa dependensi baru). Folder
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

## Versi engine (terverifikasi 2026-12-12)

- Game `0.5.0` (`Cargo.toml`; badge `v0.5.0` di layar judul dari
  `CARGO_PKG_VERSION`, `versionName` APK ikut).
- rustc/cargo 1.100.1 stable terbaru; edition **2024**.
- macroquad `0.4.16` + miniquad `0.4.11` (patch lokal): keduanya
  versi terbaru di crates.io — macroquad 0.5 belum ada.
  `cargo update --dry-run`: 0 paket naik dari 49 dependensi,
  semua tertinggi yang kompatibel Rust 1.100.1.
- NDK r30 + build-tools 37 + platform 37.1 + JDK 25 LTS:
  stable terbaru yang bisa diambil VM ini (sha1 zip resmi
  terverifikasi), APK terbangun + align + sign terverifikasi.
- `[profile.release]`: `lto = "fat"`, `codegen-units = 1`,
  `strip = "symbols"` (panic tetap unwind untuk panic hook).

## Build Linux (Arch) + keyboard

Binary native x86_64 glibc, window 1280x720 resizable,
F11/Alt+Enter layar penuh, vsync hint swap_interval=1.
Keyboard primer (F1 bantuan di game, tabel di
`README-LINUX.md`), mouse opsional menu, HUD desktop tanpa
joystick/tombol sentuh. Save progres grinding atomik
(src/save.rs) di folder data XDG/Android, autosave 15 dtk.

```sh
cargo build --release --offline --bin pixel
./target/release/pixel --help
```

Runtime Arch: `glibc alsa-lib libx11 mesa` (ldd langsung:
libasound/libc/libm; libX11/libGL di-dlopen miniquad).
Wayland lewat XWayland. Paket: tarball
`muse-n-one-0.5.0-linux-x86_64.tar.gz` (binary + README +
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
