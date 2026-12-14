# Spike wgpu Muse N One (bukan game utama)

Bukti jalur wgpu terpisah dari renderer macroquad: chunk voxel 24x24
ber-atlas prosedural (8.592 vertex, 2 draw call), HUD quad + teks blok
placeholder yang menampilkan `FPS <n> V` (Vulkan) atau `FPS <n> G`
(GLES), kamera orbit, FPS di HUD + log per detik. Backend dicoba
berurutan: **Vulkan, lalu GLES** (instance+surface dibuat ulang per
backend, satu request adapter per backend; semua error backend
terkumpul di pesan gagal). **Fallback GLES baru terbukti di level
request adapter/device — belum terbukti render di perangkat GLES.**
Renderer utama, `pixel.apk`, dan save tidak disentuh.

## Linux

```sh
# dari luar folder proyek: .cargo/config.toml utama (vendor macroquad)
# tidak boleh ikut spike
cd /tmp
cargo run --release --manifest-path /path/ke/pixel/spike-wgpu/Cargo.toml
# headless (offscreen 1280x720, tanpa vsync, tulis PPM; 1 frame
# pemanasan tidak dihitung, p95 nearest-rank):
cargo run --release --manifest-path /path/ke/pixel/spike-wgpu/Cargo.toml -- --headless 300 spike.ppm
# argumen tidak valid (frame 0/bukan angka/argumen ekstra) -> exit 2
```

Headless di VM ini memakai mesa llvmpipe lokal (ekstrak di
`target/mesa/`, tidak ikut repo). Env persisnya, dari folder spike:

```sh
SPIKE=$PWD
VK_ICD_FILENAMES=$SPIKE/target/mesa/usr/share/vulkan/icd.d/lvp_icd.json \
LD_LIBRARY_PATH=$SPIKE/target/mesa/usr/lib/x86_64-linux-gnu \
  $SPIKE/target/release/spike-wgpu --headless 300 /tmp/spike.ppm
```

## Android

```sh
export JAVA_HOME=... ANDROID_HOME=... NDK_HOME=...
sh build-apk.sh   # -> target/spike-apk/muse-n-one-wgpu-spike.apk
```

NativeActivity + winit `android-native-activity`, tanpa Java,
**minSdk 24** (Vulkan Android mulai API 24; game utama minSdk 18).
Package `rust.spike_wgpu` terpisah, bisa install berdampingan.
