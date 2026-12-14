# Spike wgpu Muse N One (bukan game utama)

Chunk renderer wgpu terpisah dari renderer macroquad (tetap
default, gate HP belum lulus): grid 7x7 chunk 16 m, mesh
ter-generate deterministik per frame secukup budget (bukan 49
mesh di muka), buffer GPU per-chunk `HashMap<ChunkId>`, antrean
upload 192 KiB/frame (budget lunak: satu chunk tidak bisa
dipotong, item pertama selalu maju) urut prioritas
`../src/optim.rs` (file bersama game utama:
prioritas/upload/format `SharedMesh`; `chunk_m` spike 16 vs
utama 32, kecepatan spike selalu 0 jadi lead kecepatan hanya
terbukti unit test, alpha vertex dunia selalu 0 = bukan HUD),
pohon instanced (1 draw/chunk + 1 draw pohon/chunk berpohon +
HUD — bukan 1 draw global), atlas prosedural nearest + depth,
kamera orbit yaw/pitch, HUD `FPS <n> V` (Vulkan) / `FPS <n> G`
(GLES), FPS di HUD + log per detik, headless mencetak statistik
chunks/draws/vertices/resident+uploaded byte/fill_frames.
Backend dicoba
berurutan: **Vulkan, lalu GLES** (instance+surface dibuat ulang per
backend, satu request adapter per backend; semua error backend
terkumpul di pesan gagal). **Fallback GLES baru terbukti di level
request adapter/device — belum terbukti render di perangkat GLES.**
Renderer utama, `pixel.apk`, dan save tidak disentuh. Spike
menggambar semua chunk resident tanpa frustum/fog culling,
jadi FPS/angka headless-nya tidak sebanding dengan renderer
utama yang men-cull chunk di luar pandang/fog.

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
