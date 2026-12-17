# Arsitektur Muse N One — Custom Open-World Engine versi Rust

Dokumen ini mengadaptasi rancangan *data-oriented, chunk-based, hybrid
procedural game engine* ke keadaan nyata Muse N One: **Rust edition 2024 +
wgpu 31 + winit 0.30 + audio FFI Rust (AAudio/OpenSL ES Android, cpal Linux), Android arm64 landscape + Linux x86_64, satu basis kode**.
Tidak ada rewrite ke C++. Tekniknya diambil, bahasanya tetap Rust.
Migrasi gameplay penuh dari macroquad selesai di kode 2026-12-16 atas
perintah user (§13); gate HP-nya belum lulus.

Status tiap bagian ditandai jujur:

- **Sudah** — ada di kode dan dites.
- **Sebagian** — fondasinya ada, belum bentuk final rancangan.
- **Belum** — direncanakan, ada fase dan gerbang ukurnya di §12.
- **Ditunda** — sengaja tidak dikerjakan pada skala sekarang, alasannya
  ditulis, syarat membukanya ditulis.

Angka di dokumen ini diambil dari kode versi 0.5.4 (ditulis 2026-12-14, status wgpu diperbarui 2026-12-16, lighting Bevy 2026-12-17). Bila angka
berubah, kode adalah sumber kebenaran; perbarui dokumen ini dalam PR yang
sama (satu fakta, satu rumah).

---

## 0. Pencahayaan & shadow adaptasi Bevy (0.5.3, 2026-12-17)

Engine campuran: gameplay/ECS/save tetap engine sendiri; sistem
light/shadow mengadaptasi teknik Bevy (repo resmi
bevyengine/bevy commit `79896718fc4828751632b065e2c05da762d55c5a`,
versi workspace 0.20.0-dev, lisensi **MIT OR Apache-2.0**; tidak ada
kode Bevy yang disalin sebagai dependency, tekniknya diterjemahkan
ke `src/lighting.rs` + shader WGSL sendiri):

- **Sudah**: model eksplisit `DirectionalLight` (matahari/bulan),
  `AmbientLight` hemisphere, `PointLight` obor pemimpin + lentera
  pendamping + lampu interior (2 slot cadangan dari 4), 1 `SpotLight` sorot obor; warna/
  intensitas/range per light, `shadow_enabled` per light.
- **Sudah**: cascaded shadow map directional (atlas tile berjajar):
  Rendah 2 cascade x 512, Sedang 3 x 768, Tinggi 4 x 1024 (angka
  agent), bounds eksponensial, overlap blend 0.2, texel snapping
  per cascade, bias depth 0.02 m + bias normal 1.8 x texel (default
  Bevy directional), PCF manual berbobot Gaussian (tanpa comparison
  sampler, aman GLES/API24), fade jarak. Caster: terrain/bangunan/
  pohon/prop/karakter/NPC/monster (flag vertex + alpha-test daun);
  receiver dunia + karakter.
- **Sudah**: atenuasi fisik Bevy (falloff range halus x 1/d^2,
  penyebut dilunakkan radius sumber), diffuse normal, specular
  hemat air/logam/gem, exposure EV100 + tonemapping ACES ringan
  dicampur 35% supaya palet pixel nearest-neighbor tetap terbaca.
- **Belum setara Bevy**: cascade difit bola di sekitar fokus, bukan
  frustum kamera penuh; point/spot shadow belum dirender
  (`shadow_enabled=false`, struktur siap; prioritas directional di
  Android, Bevy sendiri menyarankan 1-2 shadow light); tidak ada
  PBR/GGX penuh, clustered lighting, PCSS/contact shadow, atau
  lightmap; intensitas relatif, bukan lux/lumen literal.
- Gate HP belum: FPS/panas per preset, acne/peter-panning/shimmer,
  seam cascade saat berjalan.

## 1. Sasaran dan batas skala

Sasaran rancangan, diterjemahkan ke game ini:

1. Dunia sandbox diperluas tanpa membuat tiap area manual. **Sudah**:
   dunia 1000×1000 tile (1 tile = 1 m, skala 1:2 dari daerah referensi
   2×2 km) dibangkitkan dari seed; hub kampus dan pola geografi
   *hand-authored* sebagai aturan, bukan geometri peta asli.
2. Konsistensi dan reproduksibilitas seed. **Sebagian**: seed sama =
   dunia sama di host yang dites (sapuan 200 seed release), tetapi PCG
   memakai `sin/cos/powf` lalu truncasi, jadi kesamaan Android arm64 vs
   Linux x86_64 belum terbukti golden hash. Validasi mencoba maksimal
   8 turunan seed; sesudah itu dunia `reachable_ok=false` tetap dipakai
   dan seed aktual bisa beda dari seed diminta.
3. CPU/GPU/RAM dikendalikan jarak dan prioritas. **Sebagian**: chunk
   mesh, fog, culling, budget bangun, prioritas arah pandang +
   kecepatan, dan simulation LOD warga sudah (§5, §7); verdict
   HP-nya belum.
4. Satu basis engine, kualitas beda per platform. **Sebagian**: satu
   basis Android/Linux sudah; preset kualitas Fase 2 **Sudah** (§10), gate HP belum.
5. PCG tidak menyebabkan stutter saat menjelajah. **Sebagian**: PCG dunia
   jalan sekali saat mulai/seed baru; bangun mesh chunk oleh worker
   thread Fase 3, main thread dispatch/upload budget 4 ms (§6);
   verdict HP belum.
6. Simulasi logis tetap jalan di area yang tidak dirender.
   **Sebagian**: jadwal warga dan jam dunia berbasis waktu absolut;
   simulasi statistik area jauh **Belum** (§7).

Batas skala yang menentukan semua keputusan di bawah: dunia 1×1 km,
138 warga damai + ≤14 bandit, monster zona cap 6 plus boss jalur terpisah,
satu pemain, tanpa networking. Arsitektur untuk dunia 16×16 km dan
5.000 NPC akan jadi *over-engineering* di sini; yang diambil adalah
prinsipnya pada ukuran yang terbukti dibutuhkan.

## 2. Lapisan arsitektur

Rancangan empat lapisan dipetakan ke modul Rust yang ada. Ini pemetaan,
bukan struktur folder baru; memecah `main.rs` hanya karena diagram adalah
pekerjaan tanpa manfaat terukur.

| Lapisan rancangan | Isi di Muse N One | Modul |
|---|---|---|
| Gameplay | aturan sandbox, pemain, senjata/combo/skill, inventaris/Tas, quest, toko, sosial, perahu, memancing/memasak | `main.rs`, `combat.rs`, `content.rs`, `grind.rs`, `nonhuman/<spesies>.rs` (satu file per monster/hewan), `karakter/<nama>.rs` (satu file per karakter human/peran warga: definisi/penampilan/dialog/AI murni; registry tipis `karakter/mod.rs`, rig/combat/suara bersama tetap bersama) |
| World system | PCG, chunk mesh + streaming, cuaca, persistensi | `pcg.rs`, `world.rs`, `render3d.rs` (chunk), `weather.rs`, `save.rs` |
| Engine core | ECS minimal, atlas/render voxel, HUD/gambar 2D, audio, sprite, panic hook | `ecs.rs`, `atlas.rs`, `render3d.rs`, `draw.rs`, `audio.rs`, `sprites.rs`, `sfx_data.rs`, `panic.rs` |
| Platform abstraction | wgpu/winit/audio-FFI (window, input, audio, Vulkan/GLES), keyboard/gamepad, MainActivity immersive, build APK manual, save path per platform | `platform.rs`, `wgpu_render.rs`, `host.rs`, `audio_backend.rs`, `input.rs`, `tools/build-apk.sh`, `tools/android/MainActivity.java`, `save.rs` |
| Hardware | CPU/GPU/RAM Android + Linux | — |

Aturan ketergantungan yang dijaga:

- `pcg.rs` tidak tahu renderer: `generate(seed) -> PcgWorld` menghasilkan
  grid data polos (`tiles`, `biome`, `height`, `water_dist` sebagai
  `Vec<u8>`/`Vec<i16>`), dites tanpa GPU.
- Render membaca dunia lewat `with_world(...)`; mesh chunk adalah fungsi
  murni `build_chunk(...) -> MeshData`, dites tanpa GPU.
- Gameplay menggambar lewat antrean perintah `platform.rs`
  (tipe vektor/warna/mesh/teks sendiri), dieksekusi renderer wgpu
  berurutan dalam satu render pass; logika murni (damage, cooldown,
  AI, ekonomi) dipisah dan dites di `tests.rs`.
- Platform hanya bocor di titik yang memang beda: save path, immersive
  fullscreen Android, keyboard/gamepad Linux, tombol sentuh.

Ini pemetaan konseptual, bukan isolasi yang ditegakkan compiler: semua
modul menerima glob tipe platform lewat `main.rs`, `pcg.rs` juga membuat
interior/quest/POI/warga, dan `DESKTOP = !android` berarti non-Android
apa pun dianggap desktop. Lapisan platform sempit inilah yang membuat
migrasi macroquad -> wgpu bisa tanpa rewrite gameplay (§13).

## 3. Teknologi: adaptasi Rust

| Komponen rancangan | Pilihan Muse N One | Alasan |
|---|---|---|
| C++20/23 | **Rust edition 2024** | keputusan user; keamanan memori tanpa GC, satu toolchain Android+Linux |
| CMake | Cargo + `tools/build-apk.sh` | APK dibangun cargo cdylib + aapt2/d8/apksigner resmi; `cargo-quad-apk` menolak edition 2024 (teruji) |
| Vulkan + fallback GLES | game utama wgpu 31 Vulkan dulu, GLES fallback (satu game, shell terpisah sudah dihapus) | keputusan user 2026-12-14 ukuran APK naik boleh + 2026-12-15 migrasi penuh; GLES belum terbukti render di perangkat nyata (§13) |
| GLSL/SPIR-V | satu shader WGSL di `wgpu_render.rs` (2D piksel + 3D fog/alpha-test) | paritas shader GLSL lama: fog per-vertex kuadrat, discard alpha <0,45 |
| Jolt/custom physics | fisika custom tile/slope di `world.rs`+`combat.rs` (kapsul hanya hitbox Terjang) | dunia voxel tile; rigid body umum tidak dibutuhkan |
| miniaudio | mixer sendiri (`audio_backend.rs` + `audio_android.rs` FFI AAudio/OpenSL ES, Linux cpal, OGG lewton + WAV sintesis) | 190 suara sama, bus Master/Musik/Efek/Warga; 39 rekaman OGG base64 di `sfx_data.rs` |
| Basis/KTX2 | atlas voxel prosedural + tekstur sprite/title + minimap, nearest-neighbor | gaya Codixel chunky texel; kompresi tekstur merusak pixel art |
| FlatBuffers/binary | save teks `key=value` berversi | kecil, bisa dibaca manusia, defensif; binary belum perlu (§9) |
| Tracy/RenderDoc/AGI | overlay perf in-game (FPS, worst ms, chunk, vertex, estimasi draw), tes profil host `#[ignore]`, verdict HP user | `build_ms` tampil di overlay perf baris chunk (Fase 2); belum ada profiler eksternal |

Profil rilis: LTO fat, satu codegen unit, strip simbol, panic tetap
unwind (panic hook strip crash bergantung padanya). Build offline
vendored di mesin ini; clone segar mengambil crate dari jaringan
(`BUILD.md`).

Prinsip Rust yang menggantikan pola C++ rancangan:

- **Data-oriented tanpa framework**: komponen sebagai struct data polos di
  storage kolom bertipe (`ecs.rs`), grid dunia sebagai `Vec<u8>` datar.
- **Ownership sebagai job system**: data yang dikirim ke worker
  harus `Send`; `PcgWorld` data polos `Send + Sync` dibagikan
  `Arc<PcgWorld>` (`world_arc()`, Fase 3), thread-local hanya
  memegang Arc dunia aktif untuk query lama.
- **Tanpa dependensi baru untuk pekerjaan kecil**: dependensi langsung
  wgpu/winit/fontdue/lewton/bytemuck/pollster (295 entri lockfile
  semua platform); ECS, PCG, save, audio sintesis hand-rolled.
- Vendor offline lokal diregenerasi untuk wgpu (~662 MB, gitignore);
  clone segar mengambil crate dari jaringan (`BUILD.md`).

## 4. PCG hierarkis hybrid

**Sudah**, dengan bentuk yang disesuaikan skala 1 km. Generasi berjalan
sekali per seed (mulai/seed baru/Lanjut seed beda), bukan per chunk saat
jalan; yang di-streaming adalah mesh-nya (§5). Alasan: seluruh grid
1000×1000 hanya beberapa MB data polos, dan aturan global (jalan spine,
desa, sungai, laut selatan, keterhubungan) lebih mudah dijamin bila
dihitung utuh sekali daripada per chunk.

Tahapan konseptual `pcg::generate(seed)` (urutan kode: node → field
biome → air → jalan → bangunan/pohon → titik minat → elevasi →
validasi → finalisasi biome; generate sinkron bisa sampai 9 kali
lewat `generate_ok`, belum ada budget waktu Android — gerbang fase 1):

1. **Geografi**: pola referensi Kampus 4 UNG sebagai aturan (spine
   timur-barat melengkung, jalan utara-selatan barat, node desa
   barat/barat laut, timur sepi zona tempur, sungai + irigasi, laut
   selatan ±20% peta). Peta asli hanya referensi pola; geometri murni
   dari seed, tidak pernah rasterisasi OSM.
2. **Jalan**: walker bernoise hierarki lebar terukur transek (footprint
   tile vs visual ber-inset dibedakan di tes; spine sekitar 4 m,
   sekunder 3,2 m, konektor/desa 2,5 m, gang 1,7 m),
   jembatan dek kayu di penyeberangan sungai.
3. **Biome**: field suhu/kelembapan/elevasi/jarak pantai diklasifikasi
   jadi 16 biome (`Biome = f(height, temperature, moisture, coast)`;
   slope rancangan belum masukan klasifikasi), transisi dither strip.
4. **Elevasi**: heightfield per tile terkuantisasi 0,45 m/level; lereng
   ≤2 level jalan kaki, ≤5 lompat, lebih curam tebing; puncak dengan
   jalur switchback yang dijamin bisa dinaiki.
5. **Objek**: bangunan di sepanjang jalan desa, pohon grove-noise
   (tes invariant luar hub: tidak bertetangga ortogonal jalan/pintu;
   adjasensi sawah belum di-assert), titik minat pengisi area sepi
   (sampel 8 m: radius kosong ≤85 m dan < separuh sebelumnya, dites;
   389→76 m pengukuran lama, bukan invariant terpin), spesies per zona.
6. **Validasi**: flood-fill dari spawn; perbaikan mengukir jalan ke area
   terputus; bitset `reachable` disimpan (~0,13 MB) supaya fast
   travel/quest/spawn hanya menarget tile yang terhubung jalan kaki.
   Seed gagal validasi dicoba ulang maksimal 8 turunan; sesudah itu
   dunia `reachable_ok=false` tetap dipakai (celah tercatat).

Determinisme:

- PRNG SplitMix64 milik sendiri (`pcg::SplitMix64`), bukan `rand` crate
  untuk dunia: urutan yang sama di semua versi/platform.
- Child-seed per sistem (`child()`), dan hash koordinat untuk dekorasi
  (gaya bangunan, spesies pohon) supaya menambah variasi visual tidak
  mengacak layout.
- Hash grid dipin di tes; sapuan 200 seed release. Golden hash
  Android vs Linux **Belum** ada.

Yang **tidak** dipakai dari rancangan, dan kenapa:

- Hydraulic erosion, Voronoi, cellular automata gua: belum ada kebutuhan
  gameplay (tidak ada gua); lembah/sungai dibentuk aturan + noise.
  Membuka lagi bila gua/sungai dinamis masuk scope.
- Poisson disk formal: penempatan memakai jitter grid + aturan jarak
  minimum yang dites invariant-nya; hasil sama, kode lebih kecil.
- Seed per chunk `hash(worldSeed, chunkX, chunkZ, version)`: belum
  perlu karena dunia digenerate utuh. Ini prasyarat bila dunia tumbuh
  melewati ukuran yang muat digenerate sekali (§12 fase 4).

## 5. World streaming

**Sebagian.** Yang di-streaming adalah mesh chunk, bukan data dunia.

Keadaan sekarang (`render3d.rs`):

- Chunk 32×32 m (`CHUNK = 32`), cache/build 7×7 chunk di sekitar fokus
  (span 224 m), simetris karena kamera orbit menatap segala arah.
- Urutan bangun prioritas `optim.rs::chunk_priority_order`:
  3×3 dekat fokus selalu dulu, lalu jarak pusat chunk dikurangi
  bonus arah pandang (maks 12 m, sengaja di bawah setengah chunk
  supaya chunk jauh searah pandang tidak menyalip chunk dekat
  luar pandang yang masih di dalam fog) dan lead kecepatan
  pemain (proyeksi ×2 dtk, di-clamp ±32 m — clamp itu hanya
  tercapai sesaat saat dash, lead nyata jalan/sprint/perahu
  ≤~10 m; bobot pilihan agent). Ukuran chunk parameter skor
  (`chunk_m`: utama 32, shell 16) supaya jaraknya meter nyata
  di kedua renderer. Cincin luar tetap prefetch supaya chunk
  yang masuk radius sudah bermesh.
- Budget bangun **4 ms/frame, deadline lunak (soft)**: dicek
  sebelum tiap chunk, bangun satu chunk tidak bisa dipotong di
  tengah, dan pengecualian chunk radius 1 yang belum punya mesh
  sama sekali selalu dibangun melewati deadline (lubang tanah
  dekat pemain lebih buruk dari hitch) — frame bisa lewat 4 ms
  sebesar satu chunk padat atau beberapa chunk dekat sesudah
  teleport. Chunk basi bermesh lama tetap digambar.
- Fingerprint per chunk (galian + peti loot terbuka) dihitung sekali per
  frame untuk 49 chunk; rebuild hanya chunk yang berubah.
- Gambar di-cull frustum yaw/pitch + fog Euclidean nyata
  (`chunk_visible`), bukan 49 draw call buta; AABB diperluas untuk
  bangunan besar yang menjorok keluar chunk pusatnya.
- Cache dibuang di luar radius 3 chunk: tidak tumbuh tanpa batas.
- Skirt horizon menutup sudut pandang di luar chunk; fog menutup pop
  chunk tepi.

Pemetaan ke rancangan:

| Rancangan | Keadaan |
|---|---|
| Region 16 km / Sector 2 km / Chunk 256 m / Subchunk 32 m | Dunia 1 km = satu sector; chunk kita 32 m adalah subchunk rancangan. Hierarki di atasnya tidak ada karena tidak ada yang di-streaming pada skala itu. |
| Loaded vs Active vs HLOD vs belum dimuat | Mesh ada/belum + terlihat ter-cull/tidak. HLOD **Ditunda**: fog + skirt sudah menutup jarak pandang maksimum; HLOD membuka lagi bila jarak pandang naik jauh. |
| Pipeline IO → dekompresi → PCG worker → aktivasi main thread | Tidak ada IO/PCG per chunk; worker bangun `MeshData`, main thread aktivasi/upload budget 4 ms (Fase 3, §6). |
| Prioritas `P = w_d·D + w_v·V + w_m·M + w_g·G` | **Sudah** bentuk kecilnya: `chunk_priority_score(dx, dy, view, vel_mps, chunk_m)` murni di `optim.rs`, dites batas/seri; state chunk ditangani pemanggil (stale/fingerprint + pengecualian `near_missing`), bukan skor. |

Cache 49 chunk span 224 m padahal fog normal lebih pendek: biaya
prefetch tak terlihat belum diukur di HP; definisi pop-in
terhitung + verdict lari/berlayar user masih gerbang fase 1.

## 6. ECS dan job system

### ECS — Sudah (minimal, disengaja)

`ecs.rs` adalah ECS hand-rolled untuk entitas dinamis: monster,
proyektil/panah/orb, partikel, cincin efek.

- `Entity(u64)` monoton, tidak pernah dipakai ulang: id basi tidak bisa
  menunjuk entitas baru.
- Komponen data polos dikelompokkan menurut sistem yang membacanya
  bersama: `Position`, `Velocity`, `Life`, `Health`, `Ai` (FSM + timer),
  `Monster`, `Brute`, `Feedback`, `Shot`, `Tint`, `Age`. Komponen tetap
  struct AoS per storage dan `Storage::get` linear (join bisa O(n×m)):
  cukup pada cap sekarang, batas dicatat.
- `Storage<T>` kolom bertipe; urutan storage = urutan spawn dan despawn
  mempertahankan urutan, jadi iterasi dan y-sort deterministik.
- Query `join2`/`join3`/`join3_mut` tanpa `unsafe`.
- Hero, pendamping, warga **bukan** entitas ECS: singleton bespoke di
  struct `Game`/`Vec<Villager>`. Jumlahnya kecil dan logikanya khusus;
  memasukkannya ke ECS hanya menambah indirection. Ini keputusan
  tercatat di kepala `ecs.rs`.

Tidak memakai bevy_ecs/hecs/legion: build vendored/offline dan jumlah
entitas kecil membuat framework penuh tidak sebanding. Membuka lagi bila
entitas dinamis naik orde (ribuan) atau query majemuk jadi pola dominan.

### Job system — Sudah (chunk), gate HP belum

Fase 3 (2026-12-14, atas perintah user sesudah Fase 2):
worker thread bangun `MeshData` chunk, main thread
dispatch + aktivasi/upload. Kanal `std::sync::mpsc`,
tanpa dependensi baru.

- `PcgWorld` data polos `Send + Sync` dibagikan
  `Arc<PcgWorld>` (`world_arc()`); thread-local lama hanya
  memegang Arc dunia aktif. Worker membaca grid yang sama
  + snapshot edits/loot tile chunk itu + `Arc` shops per
  seed. Worker tidak menyentuh save, state game, atau GPU:
  tidak ada race save/transisi.
- Worker dibatasi: core−1, maks 2 Android (thermal),
  maks 4 Linux (pilihan agent). Antrean terbatas: main
  hanya dispatch sampai in-flight 3×worker urut prioritas
  `optim.rs`, sisanya diurutkan ulang tiap frame, jadi
  berbalik arah/teleport tidak menumpuk job basi.
- Hasil basi dibuang lewat generation (seed/transisi
  menaikkan generation bersama `AtomicU64`, worker
  melewati job antre lama tanpa membangunnya, cache+shops
  dibersihkan; panic generation basi tidak mengisi
  `failed` dunia baru) dan
  fingerprint (galian/loot berubah selagi job jalan;
  chunk bermesh lama tetap tergambar sampai hasil baru).
- Worker panic tertangkap `catch_unwind`: chunk ditandai
  gagal untuk fingerprint yang sama (tidak retry tiap
  frame), pool tetap hidup, panic hook tidak menulis log
  crash palsu untuk thread `chunk-job-*`; chunk gagal
  tidak dibangun sinkron saat mendekat. Spawn gagal =
  jatuh ke bangun sinkron lama persis (kematian worker
  di luar `catch_unwind` praktis mustahil di safe Rust,
  tidak diawasi watchdog).
- Chunk radius 1 belum bermesh tetap dibangun sinkron
  (anti lubang dekat fokus sesudah teleport/dash).
  `build_ms` overlay kini biaya main thread
  dispatch+upload+sinkron near, lawan budget chunk 4 ms;
  baris chunk overlay juga menampilkan `w<worker>
  q<inflight> u<pending-upload>`.
- Ukur host (4 core, release, 49 chunk hub Sedang, 3 run):
  sinkron 8,07–8,16 ms main thread; job 3 worker wall
  3,33–3,98 ms dan main thread hanya dispatch/upload.
  Host bukan HP: gate keluar tetap checklist HP
  (hitch/pop-in, panas, FPS preset Rendah/Sedang/Tinggi).

Generasi suara tertunda satu/frame tanpa budget ms masih
di luar job system ini.

## 7. Simulation LOD

**Sebagian.** Tingkat formal warga sudah di `optim.rs`
(`SimLod` + `sim_step_due` stagger deterministik per indeks +
frame penghitung di `TileWorld`); hewan/monster belum di-throttle
(hewannya sudah fungsi waktu, monster cap kecil + combat
fairness — tidak disentuh).

Yang sudah berjalan:

- Monster zona spawn berkala (1,6 dtk, cap 6, luar Desa/Kampus);
  boss/Ponggo jalur terpisah, boss tidak di-cull jauh.
- Hewan ambient deterministik dari hash + waktu di radius render, cap
  sendiri 64, fade 26–30 m; tidak ada state hewan persisten.
- Warga 138 damai + ≤14 bandit, jadwal jam absolut. Tingkat
  (angka pilihan agent): Near ≤40 m tiap frame; Mid ≤64 m tiap
  4 frame; Far ≤95 m tiap 8 frame — hanya warga damai state 0/1
  tanpa status/dialog, memakai dt terakumulasi (dibatas 0,45 dtk)
  sehingga kecepatan gerak dan timer jadwal kira-kira sama,
  hanya lebih jarang; steering/separasi yang disampel lebih
  jarang bisa membuat jalur/posisi drift dari hasil Near (bukan
  identik — separasi kini push/detik sama di semua tingkat dan
  gerak kabur di-substep ≤8 unit supaya tidak menembus dinding,
  tetapi arah beloknya tetap disampel kasar). Bandit, state
  tempur/kabur/kesal, talk, panel sosial, burn/bara/slow/root
  Near tiap frame **hanya di ≤95 m**; escort/quest penghuni
  jalur sendiri selalu penuh. Reset fase jadwal +
  `npc_far_lod_step` Dormant >95 m tetap jalan tiap frame
  sebelum gating dan menang atas force-near untuk semua warga
  (status dibersihkan), jadi jadwal tidak tertunda dan tidak
  ada catch-up sesudah Dormant.
  Langkah Mid/Far terlihat sebagai gerak 15/7,5 Hz pada 60 FPS —
  verdict HP (halus/tidak di 40–95 m) belum ada.
- Suara hewan/monster berattenuasi jarak dengan cooldown anti-spam.
- Partikel lingkungan cap 420 radius 30 m + splash 140 + canopy
  overlay 180 + overshoot cuaca.

Bentuk rancangan awalnya (yang terimplementasi di atas menyimpang
tercatat: batas Mid 64 bukan 90 supaya Far 64–95 nyata, tanpa
hysteresis karena dt akumulasi membuat osilasi batas tidak
mengubah hasil, hanya frekuensi):

| Tingkat | Warga | Hewan | Monster |
|---|---|---|---|
| Near (≤ ~40 m) | AI penuh, separasi, reaksi sosial | gerak + suara | FSM penuh, telegraph |
| Mid (~40–90 m) | jadwal + gerak kasar update berkala (mis. 4 Hz, dt terakumulasi) | posisi dari fungsi waktu | tidak spawn; yang ada menyelesaikan state aman |
| Far (> ~90 m) | posisi diturunkan dari jadwal + jam, tanpa integrasi per frame | tidak dihitung | tidak ada |
| Dormant | data jadwal saja | — | — |

Angka radius/frekuensi adalah pilihan agent yang wajib dinyatakan saat
implementasi dan diukur sebelum/sesudah di scene terburuk yang sama.

Aturan keras yang tidak boleh dilanggar simulation LOD:

- Quest, toko, escort, sosial anti-farm, reputasi: hasil
  dimaksudkan sama seperti tanpa LOD (warga quest/escort/dialog
  Near di ≤95 m), tetapi drift jalur Mid/Far di atas berarti
  kesamaan persis tidak diklaim — yang dijaga adalah tidak ada
  hadiah/quest yang berubah karena tingkat simulasi.
- Combat fairness: monster yang terlibat pertarungan selalu Near;
  telegraph/parry cue tidak pernah di-throttle.
- Determinisme: posisi warga Mid/Far hasil integrasi dt
  terakumulasi bisa drift dari hasil Near pada jam yang sama;
  perbedaan itu dinyatakan di sini, bukan diklaim nol. Pemain
  tidak boleh melihat warga teleport saat mendekat (reset
  Dormant >95 m adalah jalur lama yang disengaja, di luar
  jangkauan pandang).
- Transisi tingkat tidak mengubah save: yang disimpan tetap progres,
  bukan tingkat simulasi.

## 8. Floating origin dan koordinat

**Ditunda, alasan terukur sebagian.** Dunia 1000×1000 m, tile
−500..500, posisi entitas/save/perahu `f32` unit dunia (`T=32`/tile),
interior lokal terpisah. CPU `f32` aman; GPU tidak gratis: varying
`mediump` Mali kehilangan presisi sekitar 500 m, dihindari posisi
relatif. Ambang 8–16 km perkiraan belum diturunkan dari texel/GPU.

Yang sudah benar dari rancangan: identitas chunk/tile berbasis integer
(`(i32, i32)`), posisi lokal float. Yang ditunda hanya penggeseran
origin.

Syarat membuka lagi: dunia tumbuh melewati orde 8–16 km, atau jitter
posisi/physics terukur di tepi dunia. Bentuk Rust-nya nanti:
`WorldPosition { chunk: (i64, i64), local: Vec2 }` (satuan local
dinyatakan) render relatif kamera — menyentuh satuan save, tidak
spekulatif.

## 9. Persistensi

**Sudah**, bentuknya disesuaikan: yang disimpan adalah progres dan
perubahan pemain, bukan dunia.

- Dunia direproduksi dari seed; save menyimpan seed + progres (level,
  XP, koin, senjata/upgrade, outfit, alat), posisi, reputasi desa,
  visited fast-travel, perahu, cooldown boss, jam dunia absolut, quest,
  cooldown rumah, sosial greet/help per hari, peti loot terambil,
  pengaturan termasuk rebinding dan kamera.
- Format teks `key=value`, `SAVE_VERSION = 1`, tulis tmp → `.bak` →
  rename (salin `.bak`/sync direktori best-effort, bukan atomik penuh);
  muat defensif: versi baru ditolak, korup ke `.bak`, clamp sebelum
  cast, field tak dikenal diabaikan, save lama memuat.
- Autosave 15 dtk + kejadian penting, sukses senyap; banner hanya
  simpan manual. Gagal retry berkala.
- **Sesi saja**: stok warung + restock (reset mulai/Lanjut), escort,
  resident, cuaca, arah perahu, yaw/pitch/jarak kamera, galian.
- Posisi interior disimpan sebagai posisi luar pintu; save di lantai dua
  tetap muncul di luar pintu. Save tidak valid → respawn hub aman,
  progres dipertahankan.
- Peti loot terambil adalah delta persisten di atas dunia prosedural —
  pola rancangan "konten dasar dari seed, perubahan pemain disimpan".
  Galian pemain (`edits`, cap 512) saat ini **sesi saja**: tidak ada di
  `SaveData`, dibersihkan saat seed baru. Menyimpannya adalah pekerjaan
  masa depan bila galian jadi fitur permanen, bukan klaim dokumen ini.

Binary/FlatBuffers **Ditunda**: save teks kecil, bisa di-debug user dan
agent, dan migrasi field terbukti jalan. Membuka lagi bila ukuran save
atau waktu muat terukur jadi masalah.

## 10. GPU dan render

**Sudah** untuk skala voxel pixel:

- Satu atlas tekstur prosedural (sel 16/32 px per Grafis, grid logis 16×16, palet
  terbatas, nearest-neighbor) dipakai mesh chunk + entitas: draw call
  sedikit, texel chunky terbaca.
- Mesh chunk cache fingerprint; cap batch `dropped_quads=0` dites
  sampel chunk + chunk terpadat (`#[ignore]`). Batch entitas scene
  terburuk belum diperiksa dropped-nya — celah tes.
- Shader fog + alpha-test; fog malam/cuaca memendek, chunk ter-cull
  mengikuti fog nyata.
- Kamera TPS soulslike (Pengaturan: TPS Kanan/Kiri saja,
  Orbit Lama dimatikan 2026-12-17, tersimpan `cam_mode=`,
  save lama Orbit (2) bermigrasi TPS Kanan;
  X ganti bahu, Z lock-on, keduanya rebindable + tombol
  Lock sentuh, gamepad tidak ada tombol bebas (R3 = ganti
  karakter)): di belakang karakter jarak 6,0 m (interior
  3,2 m yaw bebas), FOV 58, pitch −20..55° bawaan 12°,
  fokus dada 1,5 m + bahu halus 0,45 m, orbit bebas,
  lock-on musuh/boss/bandit (framing yaw/pitch/jarak
  adaptif, boss lebih lebar, marker emas, seret ganti
  target, lepas mati/>30 m/LOS >2,5 dtk, strafe/backpedal
  menghadap musuh, dash tetap arah input), crosshair hanya
  bidik ranged (panah ditarik/mage), spring-arm pull-in
  min 0,55 m luar+interior tanpa lift top-down, gerak
  relatif kamera, auto-aim assist kerucut 60° dari
  crosshair saat tanpa lock. Angka TPS pilihan agent.
- Overlay perf menampilkan chunk ter gambar, vertex, perkiraan draw,
  build ms — alat ukur yang ada sebelum profiler eksternal.
- Android immersive (MainActivity NativeActivity + cutout
  shortEdges, margin aman tetap) + Linux windowed F11/Alt+Enter,
  mouse orbit, keyboard/gamepad. Minimum: APK arm64 saja,
  **minSdk 24** (naik dari 18 untuk Vulkan), targetSdk 29,
  Vulkan/GLES3 fitur tidak wajib (fallback); gamepad Android
  tombol saja (stik analog tidak diekspos winit 0.30);
  non-Android dianggap desktop. Notch/Back/immersive belum
  terverifikasi HP.

Face culling **Sudah** (0.6.24): rentang opak chunk/
interior backface-cull pass utama + shadow sesudah
winding CW (strip/rangka utara/jendela samping/gable)
dibalik indeksnya dan bidang dua sisi dipasangkan;
muka bersama rel pagar + dinding interior tidak dikirim
CPU. Entitas dinamis tetap dua sisi (winding campuran).

Greedy meshing **Sudah** (0.6.22): permukaan atas chunk
digabung persegi se-sel/tint/ketinggian dan muka tegak
tebing/teras digabung run segaris, UV satuan tile diulang
shader per meter (sel terkemas di normal.w, baris atlas
dari dimensi tekstur). Vertex hub 8.472 -> 4.660, 9 chunk
terpadat 177.464 -> 138.744 (host, scene sama).

Yang **Ditunda** dari rancangan GPU game utama: instancing GPU formal,
impostor, HLOD, tessellation. Vulkan sudah dipakai lewat wgpu.
Alasan penundaan sama: belum ada bukti GPU-bound di HP target;
fill-rate dan draw call kecil (chunk ter-cull + satu atlas, mesh
chunk ter-cache GPU, entitas dinamis per frame). Gerbangnya
pengukuran: overlay perf + verdict FPS/panas user di scene terburuk
sebelum optimasi GPU apa pun.

Kualitas per platform **Sudah (kode), gate HP belum**: preset
kualitas Rendah/Sedang/Tinggi di Pengaturan (Fase 2) mengubah radius
chunk (5x5/7x7/9x9), fog (52/68/84 m), cap partikel lingkungan
(180/420/640) dan hewan (32/64/96), tersimpan di save `quality=`;
Sedang = perilaku sebelum preset persis dan default Android, Tinggi
default Linux/desktop, save lama tanpa field memakai default
platform. Angka preset pilihan agent; deteksi perangkat otomatis
tidak ada — verdict HP lemah user yang menentukan Rendah cukup
ringan atau belum.

## 11. Yang ditunda dan kenapa

| Ditunda | Alasan | Syarat membuka |
|---|---|---|
| Rewrite C++ | keputusan user tetap Rust; membuang tes/fitur teruji | hanya keputusan produk baru |
| Instancing/HLOD wgpu | renderer wgpu penuh sudah jalan (§13), draw call kecil | verdict HP GPU-bound terukur |
| HLOD / impostor | fog + skirt menutup jarak pandang | jarak pandang naik jauh (dunia lebih besar / fog lebih jauh) |
| Floating origin | dunia 1 km, presisi float aman | dunia orde 8–16 km atau jitter terukur |
| Region/sector streaming 16 km | dunia muat digenerate utuh | dunia melewati ukuran generate-sekali yang wajar |
| Seed per chunk | idem | idem, bersamaan fase 4 |
| Erosion/Voronoi/cellular automata | tidak ada kebutuhan gameplay | gua, sungai dinamis, atau biome wilayah masuk scope |
| Physics engine umum | fisika tile/kapsul cukup dan adil | objek rigid body bebas masuk scope |
| Save binary | teks kecil dan migrasi terbukti | ukuran/waktu muat save terukur bermasalah |
| Networking | satu pemain | keputusan produk baru |
| Profiler eksternal, instancing/tessellation | job system chunk Fase 3 + wgpu kode selesai, gate HP belum | verdict HP Fase 1–3 + migrasi wgpu |

## 12. Roadmap fase dan gerbang ukur

Aturan semua fase: budget, ukur scene terburuk sama sebelum, fix
bottleneck terbesar, ukur lagi, laporkan angka. Target frame, rute
baku, perangkat, durasi panas, ambang pop-in/RAM **belum diputuskan**
— menetapkannya pekerjaan pertama fase 1. Host bukan HP. Tiap fase
PR terpisah, review segar, PR terbuka untuk merge user.

### Fase 0 — dokumen ini

`ARCHITECTURE.md` + pemetaan keadaan. Tanpa perubahan kode. Gerbang:
review akurasi dokumen terhadap kode.

### Fase 1 — simulation LOD + prioritas streaming

- **Kode selesai, gate HP belum**: simulation LOD warga (§7) +
  prioritas chunk arah pandang/kecepatan (§5) di `optim.rs`,
  dites batas; budget 4 ms dan pengecualian radius 1 dipertahankan.
  Hewan/monster tidak di-throttle (alasan §7).
- Ukur yang masih utang: pop-in terdefinisi, sebelum/sesudah
  scene sama di HP; checklist HP desa ramai + lari/berlayar +
  kehalusan gerak warga Mid/Far.

### Fase 2 — preset kualitas + budget subsystem

- **Kode selesai, gate HP belum**: preset Rendah/Sedang/Tinggi
  (radius chunk 2/3/4, fog far 52/68/84, cap partikel 180/420/640,
  hewan 32/64/96; angka pilihan agent) di Pengaturan, tersimpan
  save `quality=`, default Android Sedang (= perilaku lama persis),
  Linux Tinggi. Gameplay/spawn/damage tidak berubah per preset.
- Budget frame per subsystem tertulis di `optim.rs`
  (`PERF_BUDGET_MS`: update 5, AI warga 2, chunk build 4, submit CPU 6,
  UI 2 ms; AI subset update, chunk subset render, tidak
  dijumlahkan) dan overlay perf menampilkannya ms/budget, merah
  bila lewat. `build_ms` kini tampil lewat baris chunk itu.
- Gerbang: HP lemah verdict user; tanpa itu preset adalah tebakan.

### Fase 3 — job system chunk

- **Kode selesai, gate HP belum**: `Arc<PcgWorld>`, worker
  terbatas (Android maks 2, Linux maks 4) bangun `MeshData`,
  main upload budget 4 ms, generation+fingerprint anti-basi,
  panic aman, fallback sinkron (§6). Preset Fase 2 utuh.
- Ukur host 49 chunk: sinkron 8,1 ms main; job 3 worker
  wall 3,3–4,0 ms. Keluar: checklist HP hitch/pop-in/
  panas + baris `chunk.. w q u` overlay terbaca.

### Fase 4 — dunia lebih besar (hanya bila diputuskan)

- Seed per chunk, generate per region, HLOD, floating origin, save
  delta per chunk, versi generator + migrasi save. Perubahan produk:
  keputusan user ukuran dunia + nasib save lama sebelum kode.

## 13. Keputusan wgpu: spike, shell, lalu migrasi penuh

**Status kini (2026-12-16)**: atas perintah user 2026-12-15 23:58
WITA, gameplay PENUH sudah migrasi ke satu game utama wgpu 31 +
winit 0.30 + audio FFI. macroquad/miniquad, `spike-wgpu/` dan `patches/` dihapus lokal (stub README pensiun di repo; snapshot push tidak bisa menghapus file lama di GitHub); vendor diregenerasi. Bentuknya bukan trait
Renderer sketsa lama, melainkan lapisan platform sempit:
`platform.rs` (tipe/antrean gambar/input/teks ProggyClean yang
sama), `wgpu_render.rs` (satu shader WGSL, pipeline 2D/3D,
cache mesh chunk + tekstur + atlas glyph), `host.rs` (winit
Linux/Android, surface lifecycle, Back/gamepad native code),
`audio_backend.rs`/`audio_android.rs` (mixer 190 suara; Android AAudio API 26+ dlopen + fallback OpenSL ES API 24-25, Linux cpal; cpal/Oboe/C++ runtime keluar dari Android sesudah crash dlopen `__cxa_pure_virtual` 2026-12-16, gerbang simbol di build-apk.sh). Modul gameplay/PCG/
save/audio data dipakai ulang apa adanya. Package tetap
`rust.pixel`, signer sama, save lama terbaca, **minSdk 24**.
Terukur host: 171 tes lulus (200 seed), APK 3.809.850 byte,
binary Linux 10.266.952 byte, headless SwiftShader Vulkan
judul+gameplay render benar. **Gate HP belum lulus**: backend/
FPS/panas, multi-touch, immersive/notch, Back, gamepad analog
Android (tidak diekspos winit), GLES perangkat nyata, audio
Oboe, install-over di HP — semua menunggu verdict user.
Paragraf sejarah spike/shell di bawah dipertahankan apa adanya
sebagai log, bukan status sekarang.

Keputusan user (2026-12-14): ukuran APK naik boleh, pakai wgpu.
Spike + chunk renderer selesai lebih dulu; sesudah itu user
memerintahkan fase shell dikerjakan di atas tumpukan lokal
(mendahului urutan gate lama di bawah). Yang ada sekarang:
**shell wgpu/winit playable di crate terpisah** — renderer
utama macroquad tetap default dan tidak dihapus, `pixel.apk`
tidak disentuh, wgpu tidak masuk Cargo utama. **Gate HP belum
lulus** (shell belum terpasang/terverifikasi di HP user) dan
**sistem gameplay belum migrasi**: combat, NPC/warga, quest,
senjata, PCG dunia, interior, dan aset final tetap hanya di
game utama. Shell membuktikan rumah barunya saja:

- `spike-wgpu/` crate terpisah (nama crate/package tidak
  diganti supaya APK install berdampingan; fase/label/APK
  bernama shell: `muse-n-one-wgpu-shell.apk`). Chunk renderer
  grid 7×7 chunk 16 m deterministik dari koordinat dunia
  (placeholder, bukan PCG dunia utama), buffer GPU per-chunk
  `HashMap<ChunkId>`, API `enqueue_chunk`/`enqueue_chunk_id`/
  `drop_chunk`, generate+upload budget 192 KiB/frame (pilihan
  agent; budget lunak, item pertama selalu maju) urut prioritas
  `optim.rs` yang sama dengan game utama (`chunk_m` 16 shell,
  32 utama; lead kecepatan kini runtime nyata dari kecepatan
  pemain). Format bersama `optim.rs::SharedMesh/SharedVertex` (sudah
  dihapus saat migrasi penuh) di-include apa adanya; alpha vertex dunia 0, alpha >0,5
  penanda HUD, cutout sprite dari alpha tekstur. Batching
  jujur: 1 draw indexed per chunk + 1 draw instanced pohon
  per chunk berpohon + hero + HUD. Cull frustum chunk
  ada, tanpa fog shader/fog cull, jadi angka frame shell
  tidak sebanding renderer utama.
- Pemain + streaming: fokus chunk mengikuti pemain
  (enqueue radius 3, resident hysteresis cincin radius 4
  maks 9×9 tanpa digambar, antrean luar radius dibuang),
  gerak WASD/panah relatif kamera + Shift sprint (6/9,5
  m/dtk, pilihan agent; keyboard tanpa Shift tidak sprint,
  analog >0,92 sprint, alias fisik ditahan terpisah, dash
  magnitudo penuh, batas dunia ±500 m), joystick sentuh +
  tombol ATK/DSH/SKL/MUT/
  SAVE multi-touch (joystick/tombol/orbit bersamaan), orbit
  seret mouse/sentuh, roda zoom, gamepad Linux joydev
  `/dev/input/js0..3` (stik kiri gerak, kanan orbit, tombol
  aksi), gamepad Android lewat winit sebagai native keycode
  `AKEYCODE_BUTTON_*` + dpad sebagai panah — **sumbu analog
  Android tidak diekspos winit 0.30, stik analog Android
  belum jalan**. Serang/skill/dash shell hanya umpan balik
  visual+SFX, bukan sistem combat.
- Hero sprite billboard silindris (atlas tile alpha-cutout,
  placeholder blok warna, bukan aset Codixel final; selalu
  menghadap kamera, tidak berputar arah/animasi jalan), HUD
  panel status + teks blok 3×5 alfanumerik penuh + joystick/
  tombol digambar dari tata letak yang sama dengan hit-test
  (hit tombol paling atas, aspek HUD di-clamp 1..4 gambar+
  hit-test, rebuild ter-cache teks maks 10 Hz). Surface
  timeout meminta redraw lagi; occluded menunggu event.
- Save subset format sama game utama (`key=value` berversi):
  shell memiliki `seed/level/xp/koin/pos/vol/muted`, baris
  lain dipertahankan apa adanya supaya progres utama tidak
  hilang. Linux menulis file save yang sama persis (XDG)
  tetapi shell tidak membuat save bersama pertama (belum
  ada = diblokir + HUD, game utama yang membuat); Android
  menulis internal data path paket shell (format
  kompatibel, file tidak berbagi antar paket, boleh dibuat
  shell). Tiap simpan merge file segar (baris asing + field
  tak diubah shell dari disk), utama hilang/korup jatuh ke
  `.bak` valid kecuali utama versi lebih baru, save korup/
  versi lebih baru tidak pernah ditimpa; tulis atomik tmp
  unik → .bak → rename; autosave + simpan saat suspend/
  tutup. Batas: baca 64 KiB/96 baris, clamp level 1..30,
  xp 0..100.000, koin 0..9.999, pos ±500 m, vol 0..1,
  tanpa lock antar-proses (field diubah dua pihak:
  penulis terakhir menang).
- Audio cpal (ALSA Linux, Oboe Android; satu-satunya
  dependensi baru fase shell): mixer bus master/musik/efek/
  warga, gain kuadrat slider sama game utama, musik nada
  sintesis pelog pelan + SFX sintesis, satu jalur
  `Mixer::render` — mute/master 0 membungkam semua, tidak
  ada bypass. Device tidak ada = jalan senyap + pesan HUD.
  Ini bukan 190 suara game utama; aset audio belum migrasi.
- Backend dicoba berurutan **Vulkan, lalu GLES**; instance+
  surface dibuat ulang per backend, satu request adapter per
  backend, limit `downlevel_defaults`. **Fallback GLES baru
  ada di level request adapter/device; belum terbukti render
  di perangkat GLES.**
- Ukuran terukur fase shell: binary Linux release 7.035.584
  byte; APK shell terpisah 2.380.270 byte vs APK utama
  terukur sebelumnya 1.925.779 byte (+454.491, +24%)
  padahal gameplay/aset belum ikut — .so shell 5.496.416
  byte. Angka migrasi final akan
  lebih besar; user sudah menyetujui kenaikan.
  **minSdk jalur wgpu 24** (Vulkan Android mulai API 24;
  utama 18): HP API 18–23 tidak bisa memasang build wgpu.
  NativeActivity tanpa Java, package `rust.spike_wgpu`,
  targetSdk 29 sama utama, APK arm64 saja
  (`lib/arm64-v8a`). **Belum terverifikasi di HP**: notch/
  safe-area (fullscreen tanpa mode cutout/inset khusus),
  tombol Back Android (tidak ditangani eksplisit), arm64
  perangkat nyata, Vulkan/GLES, sentuh, audio, save.
- Headless host (llvmpipe Vulkan, 1280×720, 300 frame,
  simulasi pemain sprint 47 m + streaming mengikuti):
  56 chunk resident (49 digambar + cincin hysteresis),
  pending 0, 99 draw, 139.512 vertex, resident 3.866.568
  byte, grid terisi 25 frame upload, audio peak 0,426 /
  mute 0,000, rata-rata ±34 ms/frame submit+selesai p95
  ±70 ms (stall llvmpipe, kamera shell
  lebih dekat dari spike lama sehingga angka tidak sebanding
  run spike). Bukti pipeline + streaming + audio mixer jalan
  di host, **bukan FPS GPU/HP**. Preview
  `art-preview/shell-wgpu.png`, env mesa di
  `spike-wgpu/README.md`.
- Dependensi shell: wgpu 31 + winit 0.30 + bytemuck +
  pollster + cpal 0.15 (+ android-activity Android) = 284
  entri lockfile semua platform vs 49 game utama. Vendor
  offline utama belum memuatnya; shell mengambil crate dari
  jaringan dan dibangun dari luar folder proyek supaya
  `.cargo/config.toml` vendor macroquad tidak ikut. Build
  Android butuh cmake + `ANDROID_NDK_ROOT` (oboe-sys).

### Bentuk migrasi (trait, bukan rewrite)

Renderer di belakang satu trait sempit; gameplay/PCG/save tidak tahu
backend. Sketsa bentuknya (nama final saat migrasi gameplay):

```rust
trait Renderer {
    fn upload_chunk(&mut self, id: ChunkId, mesh: &MeshData);
    fn drop_chunk(&mut self, id: ChunkId);
    fn draw_frame(&mut self, scene: &SceneView, hud: &HudView);
    fn resize(&mut self, w: u32, h: u32);
    fn backend_name(&self) -> &str; // "Vulkan …" / "Gl …" untuk overlay
}
```

`MeshData` yang sudah murni (§6) adalah batasnya. Shell sudah
membuktikan window/input/HUD/audio/save punya rumah di luar
macroquad; yang tersisa adalah memindah gameplay/PCG/aset ke
shell itu per sistem, bukan menulis ulang shell-nya.

### Fase dan gate (verdict HP user)

1. **Spike + chunk renderer (kode selesai, gate belum lulus)**.
2. **Chunk wgpu di dalam game** — dilewati: permukaan/konteks
   berbagi dengan macroquad tidak dicoba; keputusan diambil
   langsung di shell (fase 3) atas perintah user.
3. **Shell wgpu/winit (kode selesai, gate belum lulus)**:
   window, input sentuh/keyboard/gamepad, HUD/teks/sprite,
   audio, save subset — bukti di atas. Gate keluar: APK shell
   terpasang dan jalan di HP user (bergerak, streaming tidak
   hitch, sentuh multi-touch, audio bunyi + mute, save tidak
   merusak progres, backend/FPS tercatat, notch/safe-area
   tidak menutup HUD, Back berperilaku benar, arm64 jalan),
   Linux windowed jalan, minSdk 24 diterima.
4. **Migrasi gameplay per sistem ke shell** hanya sesudah
   gate fase 3 lulus; macroquad dihapus di PR terakhir
   sesudah shell stabil di HP (vendor + patch miniquad ikut
   pensiun di PR yang sama).

(Sejarah: sampai gate fase 3 lulus rencana awalnya tidak ada
kode gameplay dipindah; user membatalkan penantian itu
2026-12-15 dan memerintahkan migrasi penuh — lihat status kini
di awal §13.)

## 14. Aturan kerja yang mengikat dokumen ini

- Ponytail: perubahan terkecil yang lengkap; dokumen ini tidak
  mengizinkan rewrite, dependensi baru, atau abstraksi spekulatif.
- Combo Game lengkap: skill gamedev relevan + Codixel untuk art pixel;
  angka yang user tidak tentukan dinyatakan sebagai pilihan agent.
- Determinisme seed, keadilan combat/telegraph, dan keamanan save tidak
  boleh dikorbankan demi performa.
- Setiap klaim performa butuh angka sebelum/sesudah scene yang sama;
  "terasa lebih cepat" bukan bukti.
- PR stacked dinyatakan terbuka; merge berurutan oleh user, agent tidak
  merge.
