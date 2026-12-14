# Arsitektur Muse N One — Custom Open-World Engine versi Rust

Dokumen ini mengadaptasi rancangan *data-oriented, chunk-based, hybrid
procedural game engine* ke keadaan nyata Muse N One: **Rust edition 2024 +
macroquad/miniquad, Android arm64 landscape + Linux x86_64, satu basis kode**.
Tidak ada rewrite ke C++. Tekniknya diambil, bahasanya tetap Rust.
wgpu dibuktikan lewat spike terpisah (§13), belum mengganti renderer utama.

Status tiap bagian ditandai jujur:

- **Sudah** — ada di kode dan dites.
- **Sebagian** — fondasinya ada, belum bentuk final rancangan.
- **Belum** — direncanakan, ada fase dan gerbang ukurnya di §12.
- **Ditunda** — sengaja tidak dikerjakan pada skala sekarang, alasannya
  ditulis, syarat membukanya ditulis.

Angka di dokumen ini diambil dari kode versi 0.5.0 saat dokumen ditulis (2026-12-14, di atas tumpukan PR #1–#17). Bila angka
berubah, kode adalah sumber kebenaran; perbarui dokumen ini dalam PR yang
sama (satu fakta, satu rumah).

---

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
| Gameplay | aturan sandbox, pemain, senjata/combo/skill, inventaris/Tas, quest, toko, sosial, perahu, memancing/memasak | `main.rs`, `combat.rs`, `content.rs`, `grind.rs` |
| World system | PCG, chunk mesh + streaming, cuaca, persistensi | `pcg.rs`, `world.rs`, `render3d.rs` (chunk), `weather.rs`, `save.rs` |
| Engine core | ECS minimal, atlas/render voxel, HUD/gambar 2D, audio, sprite, panic hook | `ecs.rs`, `atlas.rs`, `render3d.rs`, `draw.rs`, `audio.rs`, `sprites.rs`, `sfx_data.rs`, `panic.rs` |
| Platform abstraction | macroquad/miniquad (window, input, audio, GL), keyboard/gamepad, patch JNI lokal, build APK manual, save path per platform | dependensi `macroquad`, `input.rs`, `patches/miniquad/`, `tools/build-apk.sh`, `save.rs` |
| Hardware | CPU/GPU/RAM Android + Linux | — |

Aturan ketergantungan yang dijaga:

- `pcg.rs` tidak tahu renderer: `generate(seed) -> PcgWorld` menghasilkan
  grid data polos (`tiles`, `biome`, `height`, `water_dist` sebagai
  `Vec<u8>`/`Vec<i16>`), dites tanpa GPU.
- Render membaca dunia lewat `with_world(...)`; mesh chunk adalah fungsi
  murni `build_chunk(...) -> MeshData`, dites tanpa GPU.
- Gameplay tidak memanggil API GL langsung di luar jalur gambar
  macroquad; logika murni (damage, cooldown, AI, ekonomi) dipisah dan
  dites di `tests.rs`.
- Platform hanya bocor di titik yang memang beda: save path, immersive
  fullscreen Android, keyboard/gamepad Linux, tombol sentuh.

Ini pemetaan konseptual, bukan isolasi yang ditegakkan compiler: semua
modul menerima glob macroquad lewat `main.rs`, `pcg.rs` juga membuat
interior/quest/POI/warga, dan `DESKTOP = !android` berarti non-Android
apa pun dianggap desktop. Keuntungan rancangan didapat sebagian: PCG
dan logika murni tidak bergantung macroquad selain tipe di tepi. Mengganti macroquad tetap
pekerjaan besar di `render3d.rs`/`draw.rs`/`audio.rs`, dan itu diterima:
tidak ada alasan terukur untuk melakukannya sekarang (§11).

## 3. Teknologi: adaptasi Rust

| Komponen rancangan | Pilihan Muse N One | Alasan |
|---|---|---|
| C++20/23 | **Rust edition 2024** | keputusan user; keamanan memori tanpa GC, satu toolchain Android+Linux |
| CMake | Cargo + `tools/build-apk.sh` | APK dibangun cargo cdylib + aapt2/d8/apksigner resmi; `cargo-quad-apk` menolak edition 2024 (teruji) |
| Vulkan + fallback GLES | game utama macroquad/miniquad (GLES Android, GL Linux); spike `spike-wgpu/` wgpu 31 Vulkan→GLES | keputusan user 2026-12-14: ukuran APK naik boleh, pakai wgpu; migrasi bertahap bergate (§13), bukan rewrite sekali jalan |
| GLSL/SPIR-V | shader GLSL kecil untuk fog/alpha-test di `render3d.rs` | cukup untuk kebutuhan; material gagal = tanpa fog, cull 160 m |
| Jolt/custom physics | fisika custom tile/slope di `world.rs`+`combat.rs` (kapsul hanya hitbox Terjang) | dunia voxel tile; rigid body umum tidak dibutuhkan |
| miniaudio | audio macroquad + sintesis/rekaman CC0/CC-BY ter-embed | 190 suara, bus Master/Musik/Efek/Warga; 39 rekaman OGG sebagai base64 teks di `sfx_data.rs` |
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
- **Tanpa dependensi baru untuk pekerjaan kecil**: satu dependensi
  langsung (macroquad; 49 transitif) + patch miniquad lokal utuh. ECS,
  PCG, save, audio sintesis hand-rolled karena ukurannya kecil.
- Build APK memaksa `cargo build --offline`: clone segar butuh vendor
  dibuat dulu untuk APK (`BUILD.md`).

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
  (`chunk_m`: utama 32, spike 16) supaya jaraknya meter nyata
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

- Satu atlas tekstur prosedural (sel 64 px, grid logis 32×32, palet
  terbatas, nearest-neighbor) dipakai mesh chunk + entitas: draw call
  sedikit, texel chunky terbaca.
- Mesh chunk cache fingerprint; cap batch `dropped_quads=0` dites
  sampel chunk + chunk terpadat (`#[ignore]`). Batch entitas scene
  terburuk belum diperiksa dropped-nya — celah tes.
- Shader fog + alpha-test; fog malam/cuaca memendek, chunk ter-cull
  mengikuti fog nyata.
- Kamera orbit yaw 360°, pitch terbatas, spring-arm pull-in terhadap
  tanah/bangunan/pohon/prop; interior orbit terbatas + lift dinding.
- Overlay perf menampilkan chunk ter gambar, vertex, perkiraan draw,
  build ms — alat ukur yang ada sebelum profiler eksternal.
- Android immersive + margin aman; Linux windowed F11/Alt+Enter,
  mouse orbit, keyboard/gamepad. Minimum: APK arm64 saja, minSdk 18,
  targetSdk 29, GLES2 wajib; gamepad Android tombol saja; non-Android
  dianggap desktop.

Yang **Ditunda** dari rancangan GPU game utama: instancing GPU formal
(instancing pohon baru ada di spike wgpu §13), impostor,
HLOD, tessellation, Vulkan. Alasan sama: belum ada bukti GPU-bound di HP
target; fill-rate dan draw call saat ini kecil (chunk ter-cull + satu
atlas). Gerbangnya pengukuran: overlay perf + verdict FPS/panas user di
scene terburuk (desa ramai badai, hutan, kampus) sebelum optimasi GPU
apa pun.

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
| Renderer wgpu penuh | spike terbukti jalan (§13); gameplay/HUD/audio/input belum pindah | gate fase §13 lulus berurutan, verdict HP tiap fase |
| HLOD / impostor | fog + skirt menutup jarak pandang | jarak pandang naik jauh (dunia lebih besar / fog lebih jauh) |
| Floating origin | dunia 1 km, presisi float aman | dunia orde 8–16 km atau jitter terukur |
| Region/sector streaming 16 km | dunia muat digenerate utuh | dunia melewati ukuran generate-sekali yang wajar |
| Seed per chunk | idem | idem, bersamaan fase 4 |
| Erosion/Voronoi/cellular automata | tidak ada kebutuhan gameplay | gua, sungai dinamis, atau biome wilayah masuk scope |
| Physics engine umum | fisika tile/kapsul cukup dan adil | objek rigid body bebas masuk scope |
| Save binary | teks kecil dan migrasi terbukti | ukuran/waktu muat save terukur bermasalah |
| Networking | satu pemain | keputusan produk baru |
| Profiler eksternal, instancing/tessellation game utama | job system chunk Fase 3 kode selesai (§6), gate HP belum | verdict HP Fase 1–3 |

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

## 13. Keputusan wgpu: spike terbukti, migrasi bergate

Keputusan user (2026-12-14): ukuran APK naik boleh, pakai wgpu.
Yang sudah dikerjakan: spike + chunk renderer di dalam spike —
renderer utama macroquad tetap default dan tidak dihapus,
`pixel.apk` dan save tidak disentuh, wgpu tidak masuk Cargo
utama. **Gate HP spike belum lulus** (belum terpasang/terverifikasi
di HP user), jadi belum ada kode gameplay yang dipindah:

- `spike-wgpu/` crate terpisah (di luar build utama), kini chunk
  renderer: grid 7×7 chunk 16 m ter-generate deterministik dari
  koordinat dunia, buffer GPU per-chunk di `HashMap<ChunkId>`
  (vertex+indeks u32+instance pohon), API `enqueue_chunk`/
  `enqueue_chunk_id`/`drop_chunk`, mesh di-generate per frame
  secukup budget lalu di-upload budget 192 KiB/frame (pilihan
  agent; budget lunak, satu chunk tidak bisa dipotong dan item
  pertama selalu maju) urut prioritas `optim.rs` yang sama
  dengan game utama (`chunk_m` 16 di spike, 32 di utama;
  kecepatan spike selalu 0 jadi lead kecepatan hanya terbukti
  unit test, belum runtime spike),
  atlas prosedural nearest-neighbor + depth, kamera orbit
  yaw/pitch, HUD `FPS <n> V/G`, mode headless offscreen dengan
  statistik upload/draw. Batching jujur: 1 draw indexed per
  chunk + 1 draw instanced pohon per chunk berpohon + HUD
  (terukur headless llvmpipe: 49 chunk, 98 draw, 134.070 vertex
  ter-submit, resident 3.361.728 byte, grid terisi 25 frame
  upload) — bukan 1 draw global, dan angka llvmpipe bukan FPS
  GPU/HP. Format bersama: `optim.rs::SharedMesh/SharedVertex`
  (pos/uv/color + indeks u32) di-include spike apa adanya;
  `render3d::shared_mesh` mengonversi `MeshData` macroquad ke
  bentuk itu, dites — termasuk seam alpha: alpha vertex mesh
  dunia selalu 0 (shader spike memakai alpha >0,5 sebagai
  penanda HUD; cutout dari alpha tekstur). Spike awalnya 1
  chunk 24×24, 2 draw. Spike menggambar semua chunk resident
  tanpa frustum/fog culling, jadi FPS/angka frame-nya tidak
  sebanding dengan renderer utama yang men-cull.
- Backend dicoba berurutan **Vulkan, lalu GLES**; instance+surface
  dibuat ulang per backend (surface tidak dipakai lintas instance),
  satu request adapter per backend (caps + device dari adapter yang
  sama), semua error backend terkumpul di pesan gagal. Batas limit
  `downlevel_defaults` supaya jalur GLES tetap mungkin. **Fallback
  GLES baru ada di level request adapter/device; belum terbukti
  render di perangkat GLES** — jangan klaim GLES jalan sampai ada
  bukti perangkat/gate yang benar-benar memilih backend Gl.
- Linux: binary release 6.833.104 byte (game utama 3.924.976 byte).
  Headless 1280×720 di VM ini hanya punya rasterizer perangkat lunak
  llvmpipe (Vulkan): 300 frame ×3 run sesudah 1 frame pemanasan yang
  tidak dihitung, rata-rata 8,0–8,4 ms/frame submit+selesai, p95
  nearest-rank ~34–48 ms (stall berkala llvmpipe; metodologi p95/
  pemanasan berubah dari run pertama, angka tidak sebanding langsung).
  Env mesa persisnya ada di `spike-wgpu/README.md`. Ini bukti
  pipeline jalan, **bukan** FPS GPU/HP dan bukan perbandingan performa.
- Android: APK spike terpisah `muse-n-one-wgpu-spike.apk`
  2.236.910 byte vs APK utama 1.876.627 byte (+360.283 byte, +19%),
  padahal spike belum memuat gameplay/audio/aset — .so-nya saja
  5.159.456 byte vs `libpixel.so` 3.460.032 byte. Angka migrasi final
  akan lebih besar dari selisih ini; user sudah menyetujui kenaikan.
- **minSdk naik 18 → 24** untuk jalur wgpu (Vulkan Android mulai
  API 24). Spike memakai NativeActivity (winit
  `android-native-activity` + `android-activity`), tanpa Java,
  package terpisah `rust.spike_wgpu`, targetSdk 29 sama seperti utama.
  HP API 18–23 tidak bisa memasang build wgpu; itu konsekuensi
  keputusan, dicatat sebelum migrasi, bukan sesudah.
- Dependensi: wgpu 31.0.1 + winit 0.30.13 + bytemuck + pollster
  (+ android-activity di Android) = 142 crate unik di pohon Linux,
  127 di Android (244 entri lockfile semua platform), vs 49 game
  utama. Vendor offline utama belum memuatnya; spike mengambil crate
  dari jaringan dan harus dibangun dari luar folder proyek supaya
  `.cargo/config.toml` vendor macroquad tidak ikut.

### Bentuk migrasi (trait, bukan rewrite)

Renderer di belakang satu trait sempit; gameplay/PCG/save tidak tahu
backend. Sketsa bentuknya (nama final saat fase 1 migrasi):

```rust
trait Renderer {
    fn upload_chunk(&mut self, id: ChunkId, mesh: &MeshData);
    fn drop_chunk(&mut self, id: ChunkId);
    fn draw_frame(&mut self, scene: &SceneView, hud: &HudView);
    fn resize(&mut self, w: u32, h: u32);
    fn backend_name(&self) -> &str; // "Vulkan …" / "Gl …" untuk overlay
}
```

`MeshData` yang sudah murni (§6) adalah batasnya: worker/main thread
menghasilkan mesh, renderer mengunggah. HUD 2D, teks, sprite, dan
audio adalah pekerjaan terpisah yang tidak otomatis ikut wgpu —
audio/input/sentuh/gamepad tetap butuh rumah baru bila macroquad
dilepas, dan itu biaya terbesar migrasi, bukan shader chunk.

### Fase dan gate (tiap fase PR terpisah, verdict HP user)

1. **Spike + chunk renderer (kode selesai, gate belum lulus)**:
   bukti di atas. Gate keluar: APK spike terpasang dan jalan di
   HP user (grid chunk+HUD terlihat, FPS terbaca, backend
   tercatat, isi grid berbudget tidak hitch), Linux windowed
   jalan. Belum terverifikasi HP — jangan lanjut fase 2 sebelum
   verdict ini.
2. **Chunk wgpu di dalam game, macroquad tetap untuk sisanya** —
   hanya bila permukaan/konteks bisa berbagi tanpa hack; bila tidak,
   fase ini dilewati dan keputusan diambil di fase 3. Gate: scene
   terburuk sama, frame time sebelum/sesudah, tidak ada regresi save.
3. **Shell wgpu/winit penuh**: window, input sentuh/keyboard/gamepad,
   HUD/teks/sprite, audio pengganti macroquad. Gate: checklist HP
   kumulatif lulus, minSdk 24 diterima, ukuran APK final diukur.
4. **Hapus macroquad** hanya sesudah fase 3 stabil di HP; vendor dan
   patch miniquad ikut pensiun di PR yang sama.

Sampai gate fase 1 lulus, tidak ada kode gameplay yang dipindah.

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
