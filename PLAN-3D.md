# Rencana Revisi Besar Muse N One — Skala 1:2 + Upgrade 3D

> Catatan status 2026-12-16: dokumen ini rencana historis era
> macroquad. Engine sekarang Rust + wgpu/winit (migrasi penuh,
> lihat ARCHITECTURE.md §13); fakta macroquad di bawah adalah
> konteks keputusan saat itu, bukan status sekarang.

Status: **Fase 1 selesai + lolos cek HP user 2026-12-12** ("Aman"). **Fase 2 selesai dieksekusi 2026-12-12** (gedung & grafik 2D siap 3D: atlas tekstur, data tinggi, varian gedung; APK terkirim, menunggu cek HP user). **Fase 3 selesai dieksekusi 2026-12-12** atas arahan user "Opsi A dengan pendekatan seperti Minecraft tapi versi RPG yang lebih banyak pixel" (renderer voxel `src/render3d.rs`: chunk 32 m, kamera miring ~55°, fog, billboard pixel, toggle 2D/3D; APK terkirim, menunggu gerbang cek HP user). **Fase 4 + 5 selesai dieksekusi 2026-12-12** atas perintah user "Kerjakan yang di lewati dengan skill game dev" (efek tempur voxel + senjata di tangan billboard + interior 3D cutaway + label terproyeksi; APK terkirim, menunggu cek HP).  **Bug gerbang HP 2026-12-12:** dunia 3D putih semua di Redmi user (shader fog tidak membagi color0 Byte4 dengan 255); sudah diperbaiki (color0/255.0 + fog per-vertex + pill baris kedua), menunggu cek ulang HP seed 91888241 sebelum Fase 6. **Fase 6 selesai dieksekusi 2026-12-12** atas perintah user "Lanjutkan fasenya" (poles/performa/audit, renderer dunia 2D + toggle dihapus, 3D satu-satunya renderer dunia; menunggu cek HP final). Dikerjakan per fase atas kata user:
satu fase → APK → user install, cek, revisi → fase berikutnya hanya atas perintah user.
Tidak ada fase yang jalan otomatis.

Kondisi sekarang (titik berangkat): Rust + macroquad 0.4.16, Android landscape,
dunia PCG 2000×2000 tile (1 tile = 1 m, 2×2 km), hero 1,7 m, lari 1,5 m/dtk /
sprint 2,5 m/dtk, minimap + fast travel, interior, penghuni, warung, quest + escort,
50 tes lulus. Kode: `main.rs` 4.464 baris, `pcg.rs` 1.431, `draw.rs` 1.137,
total src ±11.100 baris.

Permintaan user (2026-12-12): ukuran map revisi 1 tile = 1 meter tapi 1:2 dengan
map aslinya, lari 2 m/detik, generate map 2×2 km saja, hapus map lama, gedung
di-upgrade, grafik di-upgrade, semua di-upgrade dan dijadikan 3D dengan skill
game dev, dibuat per fase / plan.

---

## 1. Keputusan skala & kecepatan

**Skala:** 1 tile = 1 meter di dalam game, dunia game adalah 1:2 dari daerah
asli 2×2 km Kampus 4 UNG.

- Dunia game: **1000×1000 tile = 1×1 km**, mewakili 2×2 km aslinya.
- Pola PCG tetap meniru referensi 2×2 km (spine kurva-S, Kasmat diagonal,
  sungai selatan, drainase barat, node desa cincin bias selatan/barat) — yang
  berubah hanya skala kompresinya, bukan polanya. Tetap PCG dari seed, bukan
  rasterisasi OSM (keputusan user sebelumnya: "Tetep PCG").
- Map lama (2000×2000, skala 1:1) **dihapus**: konstanta, parameter tuning,
  dan jalur generate lama dibersihkan, bukan ditumpuk.
- Proporsi di skala 1:2: orang tetap **1,7 m** dan pintu tetap **2 m** (kalau
  ikut dikecilkan, orang jadi 0,85 m dan tidak terbaca). Yang dikompresi
  adalah jarak dan footprint: rumah 8–12 m asli → **4–6 m** di game, jalan
  utama 6–7 m → **3–3,5 m**, sungai ±10 m → **±5 m**, gedung kampus 32–42 m →
  **16–21 m**. Tinggi dinding/atap tidak ikut setengah (dinding rumah tetap
  ±2,4 m) supaya pintu dan orang tetap masuk akal — ini kompresi ala JRPG,
  dinyatakan terang-terangan.
- Grid memori turun dari ±8 MB ke ±2 MB; generate lebih cepat dari 0,21 dtk
  sekarang.

**Kecepatan:** lari **2 m/detik** (64 unit/dtk), sesuai spek user.

- Sprint: spek sebelumnya lari 1,5 / sprint 2,5. **Rekomendasi: sprint
  3,5 m/detik** (rasio 1,75×, mirip rasio lama 1,67×). Ini keputusan user —
  lihat §4. Default plan ini 3,5 sampai user bilang lain.
- Waktu tempuh (node terdekat sekarang 334 m → ±167 m di skala 1:2):
  - Hub → desa terdekat ±167 m: lari ±84 dtk, sprint ±48 dtk.
  - Hub → tepi dunia 500 m: lari 250 dtk, sprint ±143 dtk.
  - Seberang dunia 1000 m: lari 500 dtk, sprint ±286 dtk (±4,8 menit).
  - Fast travel tetap menutup perjalanan jauh; ongkos diskala ulang per jarak
    baru (keputusan kecil di Fase 1, angka dinyatakan di laporan fase itu).
- Kecepatan pendamping/escort/slime dituning ulang mengikuti rasio baru,
  sama seperti pass kecepatan sebelumnya. Senjata, timing, cooldown, damage,
  parry 0,22 dtk, denting 0,32 dtk tidak berubah.

---

## 2. Pilihan pendekatan 3D

Fakta engine (diperiksa dari vendor): macroquad 0.4.16 punya `Camera3D`
(perspektif + ortografik), `draw_mesh` (vertex + indeks **u16** + tekstur),
`draw_cube/sphere/cylinder/plane`, depth test beneran di pipeline quad_gl,
dan custom material/shader (`load_material`). Tidak ada: skeletal animation,
model loader matang, instancing API, lighting bawaan. Mesh dibangun manual
di kode. Patch miniquad di `patches/` tidak menghalangi 3D (patch-nya soal
sentuh, bukan render).

### Opsi A — 3D low-poly asli + karakter billboard pixel (REKOMENDASI)

Terrain, gedung, pohon, air jadi mesh 3D dari grid PCG yang sama. Karakter
(Muse, Hana, NPC, slime) tetap sprite pixel yang sudah ada, digambar sebagai
billboard menghadap kamera. Kamera miring top-down (±55°) mengikuti pemain.

- Kelebihan: identitas pixel samurai/miko yang sudah dibangun tidak hilang;
  48 frame atlas terpakai lagi; tidak butuh skeletal animation; logika game
  tetap 2D di bidang tanah (tempur, steering, tabrakan tidak ditulis ulang);
  mesh dari grid itu deterministik dan bisa di-chunk.
- Kekurangan: billboard harus selalu menghadap kamera (arah hadap karakter
  dibaca dari pose sprite, bukan rotasi model); transparansi billboard perlu
  urutan gambar hati-hati; mesh dibangun manual per chunk.
- Risiko utama: draw call dan fill-rate GPU HP — diatasi chunking + satu
  atlas tekstur + fog (lihat Fase 3 dan 6).

### Opsi B — Karakter low-poly 3D juga

Semua mesh, karakter dari kotak-kotak beranimasi prosedural (tangan/kaki
berayun dari kode).

- Kelebihan: dunia konsisten 3D penuh, arah hadap bebas.
- Kekurangan: macroquad tidak punya skeletal animation, jadi animasi =
  transform manual per anggota badan; risiko kaku persis keluhan lama user
  soal animasi; wajah/pakaian samurai-miko sulit terbaca di low-poly kecil;
  pekerjaan aset terbesar, hasil paling tidak pasti.

### Opsi C — 2.5D ekstrusi / isometrik (fallback)

Renderer 2D sekarang diberi tinggi palsu: dinding gedung diekstrusi ke atas,
kamera tetap.

- Kelebihan: termurah, performa aman, semua sistem tidak berubah.
- Kekurangan: bukan 3D beneran; kamera tidak bisa miring/bergerak bebas;
  user minta 3D, ini hanya layak jadi jalan mundur bila Fase 3 gagal di HP.

**Rekomendasi: Opsi A.** Alasan: perubahan terkecil yang benar-benar 3D,
identitas karakter selamat, logika game tidak ditulis ulang, dan setiap fase
bisa diverifikasi di HP sebelum lanjut. Opsi C disimpan sebagai fallback
tertulis bila prototipe 3D (Fase 3) tidak lolos performa/rasa di HP user.

Teknis kunci Opsi A:

- **Chunk mesh statis:** dunia dibagi chunk ±64×64 m; mesh terrain + gedung +
  pohon dibangun sekali per chunk dari grid, hanya chunk dekat kamera yang
  digambar. Indeks u16 membatasi ±65 ribu vertex per mesh — chunking bukan
  pilihan, memang wajib.
- **Satu atlas tekstur** untuk tanah/jalan/dinding/atap + vertex color untuk
  variasi biome dan bayangan palsu (sisi gelap, AO di kaki dinding).
- **Fog** lewat custom shader sederhana atau fade vertex color — sekaligus
  menyembunyikan tepi chunk dan menghemat fill-rate.
- **Bayangan:** blob shadow di bawah karakter/entitas + sisi bangunan
  berarsir tetap. Tidak ada shadow map (mahal, macroquad tidak menyediakan).
- **Kamera:** miring top-down ±55°, follow dengan deadzone + look-ahead +
  smoothing `1-exp(-rate*dt)` (skill camera-systems), clamp ke batas dunia,
  tanpa orbit bebas di awal (keputusan user, §4).
- **HUD/dialog/tombol/minimap tetap overlay 2D** di atas render 3D — tidak
  ada alasan mengubahnya, dan keterbacaan sentuh sudah terverifikasi.

---

## 3. Fase-fase

Urutan disengaja: skala dan kecepatan dulu (murah, terverifikasi cepat),
aset siap-3D berikutnya, baru renderer 3D sebagai prototipe yang bisa gagal
dengan aman, lalu karakter, lalu port sistem, terakhir poles + hapus 2D.
Setiap fase berakhir APK yang bisa dimainkan, bukan setengah jadi.

### Fase 1 — Skala 1:2, hapus map lama, lari 2 m/detik (masih 2D) ✅ SELESAI 2026-12-12

- **Tujuan:** dunia 1000×1000 tile pola 2×2 km Kampus 4, map lama terhapus,
  kecepatan baru, semua sistem tetap jalan di renderer 2D sekarang.
- **Dikerjakan:** `WORLD_TILES` 2000→1000; parameter PCG diskala (radius node,
  lebar jalan/sungai, footprint rumah 4–6 m, hub kampus ±160×120 m, kolam,
  discovery radius, ongkos travel, jarak quest/escort, HP slime per jarak);
  hapus konstanta/jalur tuning map lama; lari 2 m/dtk + sprint (default 3,5);
  kecepatan pendamping/escort/slime dituning ulang; save `scale=2`, migrasi
  respawn hub, progres/koin/quest dipertahankan; sweep seed + assert proporsi
  diperbarui.
- **Sengaja tidak dikerjakan:** grafik, gedung, 3D — fase ini murni skala.
- **Deliverable:** APK 2D dunia 1×1 km, 50+ tes hijau, sweep nol gagal.
- **Checklist cek HP:** pola jalan/desa terasa seperti inti Kampus 4 yang
  lebih rapat; lari vs sprint terasa; desa terdekat ±48 dtk sprint;
  proporsi orang vs pintu/rumah tetap masuk akal; save lama Lanjut muncul di
  hub, progres utuh; minimap/fast travel/quest jalan.
- **Risiko:** dunia terasa sempit (1 km) dibanding sebelumnya; kepadatan
  rumah di footprint kecil; pacing quest/travel berubah.
- **Ukuran perubahan:** sedang. `pcg.rs`, `main.rs`, `combat.rs`, `save.rs`,
  `tests.rs`. Tanpa modul baru.

### Fase 2 — Upgrade gedung & grafik 2D, aset siap 3D ✅ SELESAI 2026-12-12

- **Tujuan:** gedung dan grafik naik kelas, dan datanya disiapkan untuk mesh
  3D supaya Fase 3 tidak mengulang kerja aset.
- **Dikerjakan:** data tinggi per bangunan (dinding + atap) disimpan di grid/
  daftar bangunan; varian gedung diperbanyak (rumah, warung, masjid, gedung
  kampus, gudang) dengan palet dan cahaya kiri-atas konsisten (skill
  create-game-assets: satu target visual disetujui dulu di ukuran HP, lalu
  keluarga aset); atlas tekstur dinding/atap/tanah/jalan yang nanti dipakai
  mesh 3D apa adanya; tile tanah/jalan/sawah/air dipoles; preview sheet
  diinspeksi visual dua putaran.
- **Sengaja tidak dikerjakan:** renderer 3D; karakter (Fase 4).
- **Deliverable:** APK 2D grafik baru + atlas dan data tinggi siap mesh.
- **Checklist cek HP:** gedung terbaca jenisnya dari jauh; palet menyatu;
  tidak ada tile berulang yang mengganggu; performa desa padat.
- **Risiko:** aset 2D bagus belum tentu bagus jadi tekstur mesh — dimitigasi
  atlas dirancang untuk keduanya sejak awal.
- **Ukuran perubahan:** sedang. `draw.rs`, `sprites.rs`, `pcg.rs` (data
  tinggi), `ART.md`.

### Fase 3 — Prototipe renderer 3D di dunia yang sama

- **Tujuan:** membuktikan 3D Opsi A jalan dan enak di HP user, sebelum sistem
  lain dipindah. Ini fase gerbang: gagal di sini = fallback Opsi C dibahas,
  bukan diteruskan membabi buta.
- **Dikerjakan:** modul baru `src/render3d.rs`; `Camera3D` miring ±55° follow
  deadzone + look-ahead + clamp; mesh chunk terrain dari grid (tanah, jalan,
  sawah, air sebagai bidang, sungai); mesh gedung (kotak + prisma atap dari
  data tinggi Fase 2, tekstur atlas); pohon billboard/cross-quad; fog;
  karakter digambar billboard sederhana dari atlas yang ada supaya dunia bisa
  dinilai utuh; toggle debug 2D/3D untuk perbandingan rasa; ukur frame time
  dan draw call, laporkan angkanya.
- **Sengaja tidak dikerjakan:** efek tempur 3D final, interior 3D, poles
  karakter, hapus renderer 2D (masih jadi pembanding dan jalan mundur).
- **Deliverable:** APK dengan dunia 3D yang bisa dijelajahi, tempur dasar
  tetap berfungsi, angka performa dilaporkan.
- **Checklist cek HP:** kamera miring terasa enak atau pusing; gedung/jalan/
  sungai terbaca; FPS di desa padat dan hutan; HP panas atau tidak setelah
  10 menit; karakter billboard tidak tenggelam/melayang.
- **Risiko:** fill-rate GPU, urutan transparansi billboard, mesh chunk
  rebuild saat menggali, kamera menembus gedung tinggi di tepi layar.
- **Ukuran perubahan:** besar. Modul baru `render3d.rs`, cabang draw di
  `main.rs`, `draw.rs` sebagian.

### Fase 4 — Karakter, animasi, dan efek di 3D — SELESAI 2026-12-12

- **Tujuan:** Muse, Hana, NPC, slime, pendamping, escort tampil dan bergerak
  meyakinkan sebagai billboard pixel di dunia 3D.
- **Dikerjakan:** billboard selalu menghadap kamera dengan pose arah dari
  atlas; senjata overlay sebagai quad mengikuti pose; bayangan blob; partikel,
  cincin parry, slash, proyektil, petir, afterimage dash dipindah ke ruang
  3D; label nama/Q/TOKO diproyeksikan ke layar; cue parry (cincin + "!")
  dipastikan terbaca di kamera miring.
- **Sengaja tidak dikerjakan:** model karakter low-poly (Opsi B ditolak
  kecuali user berubah pikiran), interior 3D.
- **Deliverable:** APK 3D dengan tempur dan karakter rasa final.
- **Checklist cek HP:** wajah/pakaian/senjata terbaca; combo, parry mengikuti
  denting, block, dash terasa sama seperti 2D; pendamping dan escort tidak
  tertinggal; efek tidak menutupi musuh.
- **Risiko:** billboard berputar terasa seperti kertas; efek 2D yang
  dipindah mentah terasa datar; keterbacaan cue parry turun.
- **Ukuran perubahan:** besar. `render3d.rs`, `draw.rs`, `main.rs`,
  `sprites.rs` bila pose perlu ditambah.

### Fase 5 — Port sistem ke 3D — SELESAI 2026-12-12

- **Tujuan:** semua sistem permainan utuh di 3D, tidak ada yang tertinggal
  setengah 2D.
- **Dikerjakan:** verifikasi tempur penuh (reach, parry, block, dash, skill,
  auto-aim) di kamera miring — logika tidak berubah, yang diverifikasi rasa
  dan keterbacaannya; interior jadi ruangan 3D sederhana (mesh kotak,
  perabot kotak, penghuni billboard, toko) atau tetap 2D sesuai keputusan
  user (§4); minimap raster dari grid tetap, marker dan ongkos sama; dialog,
  HUD, tombol sentuh, keypad seed tetap overlay 2D; quest marker diproyeksi;
  memancing, memasak, menggali (mesh chunk rebuild saat lubang berubah)
  diverifikasi.
- **Sengaja tidak dikerjakan:** fitur baru di luar port; orbit kamera bebas
  kecuali user minta.
- **Deliverable:** APK 3D lengkap, semua sistem jalan.
- **Checklist cek HP:** masuk/keluar rumah, masjid, gedung kampus; bicara
  penghuni, belanja warung; quest antar/escort selesai; fast travel titik
  bebas; memancing; save tutup-buka posisi dan progres sama.
- **Risiko:** interior 3D terasa sempit di kamera miring; marker proyeksi
  meleset di tepi layar; chunk rebuild saat menggali menyebabkan hitch.
- **Ukuran perubahan:** sedang-besar. `main.rs`, `render3d.rs`, `world.rs`,
  `content.rs`.

### Fase 6 — Poles, performa, audit, hapus renderer 2D dunia ✅ SELESAI 2026-12-12

- **Tujuan:** 3D jadi satu-satunya renderer dunia, performa terukur, repo
  bersih.
- **Dikerjakan:** budget frame 16,67 ms diukur di HP (skill
  performance-optimization: ukur, bottleneck terbesar, ukur lagi); LOD/
  culling chunk, batas draw call, headroom termal 20–30%; poles cahaya/fog/
  warna; ponytail-review + audit atas kode 3D baru; hapus renderer dunia 2D
  dan toggle debug (HUD/dialog 2D tetap); cek ukuran APK; update BUILD.md,
  ROADMAP.md, ART.md.
- **Sengaja tidak dikerjakan:** konten/bab baru — itu fase berikutnya atas
  kata user, bukan diselipkan di poles.
- **Deliverable:** APK 3D final bersih, laporan performa dan audit.
- **Checklist cek HP:** sesi 15 menit frame time awal vs akhir; semua checklist
  fase sebelumnya lolos; tidak ada regresi save.
- **Risiko:** menghapus 2D menghilangkan jalan mundur — hanya dilakukan
  sesudah Fase 3–5 lolos cek HP user.
- **Ukuran perubahan:** sedang, banyak penghapusan. `draw.rs`, `main.rs`,
  `render3d.rs`.

---

## 4. Keputusan yang perlu jawaban user

Semua punya default rekomendasi — user cukup bilang "gas" untuk memakai
semuanya, atau sebut nomor yang mau diubah.

1. **Kecepatan sprint** (lari sudah pasti 2 m/dtk). Default: **sprint
   3,5 m/dtk**. Alternatif: tetap 2,5 (rasio kecil, perjalanan jauh terasa
   lama) atau 4 (cepat, dunia 1 km terasa kecil).
2. **Kamera.** Default: **miring top-down ±55° mengikuti pemain, tanpa orbit
   bebas** — paling dekat dengan rasa game sekarang, joystick tetap intuitif.
   Alternatif: orbit bebas dengan geser jari kedua (lebih 3D, tapi kontrol
   sentuh bertambah rumit dan tempur harus diuji ulang).
3. **Karakter.** Default: **billboard pixel** dari sprite sekarang. Alternatif:
   low-poly 3D (Opsi B, risiko kaku dan identitas hilang).
4. **Interior.** Default: **ruangan 3D sederhana di Fase 5**, 2D sampai
   Fase 4. Alternatif: interior tetap 2D selamanya (lebih murah, terasa
   beda dunia saat masuk rumah).
5. **Renderer 2D dunia.** Default: **dihapus di Fase 6** sesudah 3D lolos.
   Alternatif: dipertahankan sebagai mode pilihan (biaya rawat dua renderer).
6. **Seed dan dunia lama.** Default: **seed sama menghasilkan dunia baru**
   skala 1:2, progres/koin/quest dipertahankan, respawn di hub. Tidak ada
   cara mempertahankan bentuk dunia lama di skala baru.

---

## 5. Yang dipertahankan & migrasi save

Dipertahankan apa adanya di semua fase:

- Empat senjata dan hierarkinya (Pedang = Tombak > Panah > Sihir + slow),
  combo, cooldown, damage, skill, petir.
- Parry jendela 0,22 dtk, denting 0,32 dtk, block + stamina + guard break,
  dash i-frame dan cooldown.
- Pendamping ala Atreus, escort, AI slime/brute, pacing tempur.
- Ekonomi warung (harga anti-arbitrase, stok, restock), quest sampingan +
  cooldown per rumah, discovery, fast travel berbayar.
- Cerita 11 bab Kampus Hikari, dialog NPC, penghuni geografi.
- Seed deterministik SplitMix64 + child-seed per sistem, sweep validasi
  (konektivitas, pintu, footprint), save berversi defensif, panic hook +
  strip merah, patch miniquad permanen.

Migrasi save antar fase:

- Fase 1 menaikkan field `scale` save ke 2; save lama (skala 1 m 1:1 dan
  sebelumnya) termuat, progres dipertahankan, posisi respawn hub, koordinat
  quest/cooldown dipetakan ke bangunan terdekat seperti migrasi sebelumnya.
- Fase 2–6 tidak mengubah format save kecuali kebutuhan nyata dinyatakan di
  laporan fase itu; save dari fase sebelumnya selalu bisa dilanjutkan.
- Setiap fase: tes lama hijau (disesuaikan hanya untuk asumsi skala/render),
  0 warning, APK dikirim, berhenti menunggu kata user.

---

## Risiko terbesar (ringkas)

1. **Performa GPU HP** di dunia mesh + billboard — dimitigasi chunking, satu
   atlas, fog, dan gerbang Fase 3 sebelum investasi lanjut.
2. **`main.rs` 4.464 baris** — draw dan update tercampur; renderer 3D masuk
   sebagai modul baru dengan cabang draw, bukan menulis ulang main.
3. **Identitas visual** — billboard pixel di dunia low-poly bisa terasa
   tempelan; Fase 2 mengunci palet dan cahaya yang sama untuk keduanya.
4. **Pacing perjalanan** di dunia 1 km dengan lari 2 m/dtk — angka tempuh di
   §1, fast travel menutup sisanya, verdict rasa di tangan user per fase.

---

## Addendum revisi world besar (2026-12-12)

Kamera pitch 55,4 -> 39,4 derajat (tinggi 13,8 m, mundur
16,8 m, fovy 43, fog 30/68); heightfield elevasi per tile
0,45 m dengan slope jalan <=2 level, lompat <=5, tebing
memblokir, jalur switchback Dijkstra ke puncak ber-POI;
bangunan rumah 7-10x6-8, masjid 20x14, kampus 28x16,
interior multi-area; minimap kontur. Detail + angka terukur
di ART.md bagian "REVISI WORLD BESAR" dan ROADMAP.md.
