# Spike wgpu Muse N One (bukan game utama)

Bukti jalur wgpu terpisah dari renderer macroquad: chunk voxel 24x24
ber-atlas prosedural (8.430 vertex, 2 draw call), HUD quad + teks blok
placeholder, kamera orbit, FPS di HUD + log per detik. Backend dicoba
berurutan: **Vulkan, lalu GLES** (instance+surface dibuat ulang per
backend). Renderer utama, `pixel.apk`, dan save tidak disentuh.

## Linux

```sh
# dari luar folder proyek: .cargo/config.toml utama (vendor macroquad)
# tidak boleh ikut spike
cd /tmp
cargo run --release --manifest-path /path/ke/pixel/spike-wgpu/Cargo.toml
# headless (offscreen 1280x720, tanpa vsync, tulis PPM):
cargo run --release --manifest-path /path/ke/pixel/spike-wgpu/Cargo.toml -- --headless 300 spike.ppm
```

## Android

```sh
export JAVA_HOME=... ANDROID_HOME=... NDK_HOME=...
sh build-apk.sh   # -> target/spike-apk/muse-n-one-wgpu-spike.apk
```

NativeActivity + winit `android-native-activity`, tanpa Java,
**minSdk 24** (Vulkan Android mulai API 24; game utama minSdk 18).
Package `rust.spike_wgpu` terpisah, bisa install berdampingan.
