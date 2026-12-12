# Build Muse N One

Catatan build supaya clone segar bisa dibangun di mesin lain.
`README.md` milik user tidak disentuh; ini file terpisah.

## Toolchain

- Rust stable (teruji rustc/cargo 1.100.1) + target Android:
  `rustup target add aarch64-linux-android`
- JDK 8 (`JAVA_HOME` menunjuk ke sana; cargo-quad-apk lama
  mencari `jre/lib/rt.jar`, JDK 9+ tidak punya file itu)
- Android SDK: platform 34 + build-tools 34
  (`ANDROID_HOME` + `ANDROID_SDK_HOME` menunjuk ke sana)
- Android NDK r26b (`NDK_HOME` + `ANDROID_NDK_ROOT`,
  di dalam SDK: `ndk/26.1.10909125`)
- `cargo-quad-apk` (fork cargo-apk untuk macroquad) di PATH,
  mis. `~/.cargo/bin/cargo-quad-apk`

## Build APK

```sh
export JAVA_HOME=/path/ke/jdk8
export ANDROID_HOME=/path/ke/android-sdk
export ANDROID_SDK_HOME=$ANDROID_HOME
export NDK_HOME=$ANDROID_HOME/ndk/26.1.10909125
export ANDROID_NDK_ROOT=$NDK_HOME
cargo quad-apk build --release
cp target/android-artifacts/release/apk/pixel.apk ../pixel.apk
```

Hasil: APK arm64 debug-signed, label "Muse N One", landscape.
Patch miniquad lokal ada di `patches/miniquad/` dan ikut repo
lewat `[patch.crates-io]` di `Cargo.toml` — jangan dihapus,
itu perlindungan crash sentuhan di Android.

## Tes

```sh
cargo test          # 61 tes; sweep PCG 40 seed (debug)
cargo test --release # sweep PCG penuh 200 seed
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

## Cargo.lock versi 3

`Cargo.lock` sengaja `version = 3`: parser cargo-quad-apk lama
menolak lockfile v4. Bila cargo baru menulis ulang lockfile jadi
v4 (mis. sesudah `cargo update`), turunkan baris `version = 4`
kembali ke `version = 3` sebelum build APK.
