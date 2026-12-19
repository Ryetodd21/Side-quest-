# Rencana Peta 1:1 Telaga Biru–Danau Limboto — Muse N One

Status: **rencana saja**. Dokumen ini tidak memasukkan wilayah baru ke map,
tidak mengubah kode game, dan tidak mengganti dunia yang sekarang.
Pengerjaan dilakukan bertahap; tiap fase berhenti di gate HP user sebelum
fase berikutnya dibuka.

Sumber perintah: gambar user `14298_19_3weu.jpg` — “PETA SATELIT:
TELAGA BIRU - DANAU LIMBOTO (KAB. GORONTALO)”, wilayah **12×9 km**,
dibuat **1:1**, bertahap, jangan semuanya dimasukkan sekaligus.

---

## 1. Keputusan yang dikunci dokumen ini

1. **Skala 1:1 berarti jarak dan geometri wilayah nyata dipertahankan.**
   1 tile game = 1 m. Wilayah 12.000 × 9.000 m menjadi grid
   **12.000 × 9.000 tile = 108.000.000 tile (108 juta)**.
2. **1:1 bukan berarti setiap rumah, pohon, dan orang nyata direplikasi.**
   Yang 1:1: posisi/bentuk danau, sungai, jalan utama dan jalan lingkungan
   yang datanya tersedia, garis pantai, kontur perbukitan, blok permukiman,
   sawah, dan landmark publik. Yang tetap prosedural/fiksi: tinggi dan
   warna bangunan bila data tidak ada, interior, NPC, nama toko fiksi,
   monster, quest, vegetasi per pohon, dan isi rumah.
3. **Gambar satelit user adalah referensi wilayah, bukan data sumber.**
   Gambar itu tidak di-trace menjadi geometri dan tidak dimasukkan ke APK.
   Geometri diambil dari data terbuka yang lisensinya jelas (OSM + DEM),
   lalu diolah offline menjadi data game.
4. **Dunia lama tidak dihapus diam-diam.** Dunia PCG 1×1 km sekarang tetap
   jalan selama fase-fase awal. Peta 1:1 dibangun sebagai mode/wilayah
   terpisah sampai gate akhir memutuskan nasib dunia lama dan save lama.
5. **Bertahap per wilayah, bukan big-bang.** Urutan wilayah mengikuti
   tulang punggung selatan→utara pada gambar:
   Danau Limboto → Limboto → Kayubulan/Pentadio → koridor
   Jl. Kyai Hj. Saleh Kadir → Telaga → Telaga Biru → sawah/sungai →
   perbukitan. Fondasi teknis dan pipeline data mendahului semua wilayah.
6. **Android adalah patokan performa**, bukan Linux. Setiap fase punya
   budget dan gate HP; fase tidak dianggap selesai dari tes host saja.

## 2. Beda perintah lama vs perintah baru

| Hal | Aturan lama (berlaku sampai sekarang) | Perintah baru (dokumen ini) |
|---|---|---|
| Referensi peta nyata | Hanya pola; geometri dibangun PCG. “Bukan rasterisasi OSM.” | Geometri wilayah nyata dipakai 1:1 dari data terbuka. |
| Ukuran dunia | 1.000×1.000 tile, skala 1:2 dari daerah 2×2 km | 12.000×9.000 tile, 108× luas dunia sekarang |
| Seed | Dunia berubah per seed | Wilayah tetap; seed hanya untuk detail prosedural (vegetasi, warna, NPC, loot) |
| Generasi | PCG utuh sekali saat mulai | Data wilayah di-bake offline per sector; runtime hanya streaming |
| Save posisi | Koordinat dunia PCG | Koordinat wilayah + versi data peta; perlu migrasi |
| Peran PCG | Membuat geografi | Mengisi detail di atas geografi nyata: scatter, interior, NPC, quest, monster |

Aturan lama **tidak dibatalkan untuk dunia sekarang**. Ia hanya tidak lagi
menjadi aturan untuk wilayah 1:1 ini. Bila nanti user memutuskan dunia
1:1 menggantikan dunia PCG, itu keputusan terpisah di Fase 12.

## 3. Skala dalam angka

### 3.1 Grid dan hierarki chunk

Hierarki yang dipakai rencana ini mengikuti chunk 32 m yang sudah ada:

| Tingkat | Ukuran | Jumlah untuk 12×9 km | Fungsi |
|---|---:|---:|---|
| Tile | 1×1 m | 108.000.000 | Satuan gameplay/collision |
| Chunk | 32×32 m | 375×282 = 105.750 | Mesh, collision, scatter dekat |
| Sector | 256×256 m (8×8 chunk) | 47×36 = 1.692 | Satuan file data bake, delta save, HLOD |
| Region | 1.024×1.024 m (4×4 sector) | 12×9 = 108 | Satuan peta UI, zonasi level, nama wilayah |
| Dunia | 12.000×9.000 m | 1 | Batas keras; tepi diberi penghalang alami/UI |

Catatan tepi: 9.000 tidak habis dibagi 32/256/1.024. Grid data dibulatkan
ke atas (9.024 m untuk chunk, 9.216 m untuk sector) dan sisa di luar
12.000×9.000 ditandai `outside` — tidak bisa dimasuki, tidak di-render
sebagai tanah kosong.

### 3.2 Kenapa grid penuh tidak boleh tinggal di RAM

| Data per tile | Seluruh dunia |
|---:|---:|
| 1 byte (jenis tanah saja) | 108 MB |
| 2 byte (tanah + elevasi kasar) | 216 MB |
| 4 byte | 432 MB |
| 8 byte | 864 MB |

Itu baru grid mentah, belum mesh, bangunan, NPC, dan tekstur. Di HP,
grid penuh = memori habis dan loading lama. Karena itu:

- Data dunia **di-bake offline per sector** (256×256 m) menjadi file
  biner terkompresi di dalam APK/asset.
- Runtime hanya memuat sector di sekitar pemain + ring HLOD.
- Di dalam sector aktif, data didekompresi ke struktur ringkas
  (jenis tanah `u8`, elevasi `i16` dalam 0,1 m, flag `u8`).
- Estimasi sector aktif: 256×256×4 byte ≈ 256 KB per sector;
  5×5 sector aktif ≈ 6,4 MB data mentah. Mesh chunk tetap biaya utama
  dan sudah dikendalikan sistem chunk/LOD yang ada.

Target ukuran data bake seluruh wilayah: **≤ 60 MB terkompresi**
(anggaran awal, dibuktikan di Fase 2; bila lewat, resolusi layer
non-kritis diturunkan, bukan skala wilayah yang dikecilkan).

### 3.3 Waktu tempuh — konsekuensi gameplay 1:1

Kecepatan sekarang: jalan 2 m/s, sprint 3,5 m/s, perahu maks 5 m/s.

| Rute | Jalan | Sprint | Perahu |
|---|---:|---:|---:|
| Barat–timur 12 km | 100 mnt | 57 mnt | 40 mnt |
| Selatan–utara 9 km | 75 mnt | 43 mnt | — |
| Diagonal 15 km | 125 mnt | 71 mnt | — |

Artinya peta 1:1 **tidak bisa** diperlakukan seperti dunia 1 km:
tanpa fast-travel/titik singgah, pemain menghabiskan sesi hanya berjalan.
Rencana ini mewajibkan, sebagai bagian fase wilayah (bukan tambahan
belakangan):

- Titik fast-travel di tiap pusat wilayah yang sudah dikunjungi
  (dermaga Danau Limboto, Limboto, Kayubulan, Pentadio, Telaga,
  Telaga Biru), dibuka dengan tiba di sana lebih dulu.
- Quest/aktivitas dikelompokkan per wilayah agar rute harian pendek;
  quest lintas wilayah memberi fast-travel atau perahu, bukan jalan kaki
  40 menit.
- Zonasi level per region, bukan per jarak dari satu hub, supaya wilayah
  jauh tidak mustahil dan wilayah awal tidak kosong sesudah level naik.
- Keputusan user yang masih terbuka: kendaraan darat (sepeda/motor)
  atau tetap jalan kaki + perahu + fast-travel. Dokumen ini tidak
  mengasumsikan kendaraan; fase tidak bergantung padanya.

### 3.4 Koordinat dan floating origin

- Posisi dunia disimpan sebagai **integer tile** (i32) + offset lokal
  float di dalam tile/chunk. Identitas chunk/sector selalu integer.
- Render selalu **relatif kamera** (posisi dunia dikurangi posisi kamera
  di CPU sebelum masuk GPU), meneruskan pola yang sudah dipakai.
  Alasan: koordinat f32 dalam unit game (32 unit/m) di tepi 12 km
  mencapai 384.000 unit; presisi f32 di sana ≈ 0,03 unit (≈1 mm) di CPU
  masih aman, tetapi `mediump` GPU HP jauh lebih kasar dan menimbulkan
  jitter. Render-relatif menghilangkan kelas bug itu tanpa mengubah save.
- Floating origin penuh (origin dunia bergeser per 1–2 km) **hanya**
  bila pengukuran HP menunjukkan jitter sesudah render-relatif.
  Ponytail: jangan bangun sebelum terbukti perlu; render-relatif +
  koordinat integer adalah bentuk terkecil yang menyelesaikan masalah.
- Save menyimpan posisi sebagai tile integer + offset, bukan float dunia
  besar, agar migrasi dan reproduksi posisi eksak.

## 4. Sumber data, lisensi, atribusi

| Layer | Sumber rencana | Lisensi | Kewajiban |
|---|---|---|---|
| Jalan, bangunan, air, nama tempat, batas permukiman/sawah | OpenStreetMap | ODbL 1.0 | Atribusi “© OpenStreetMap contributors” + tautan lisensi di layar peta dan kredit; database turunan yang didistribusikan publik harus tersedia di bawah ODbL |
| Elevasi | Copernicus DEM GLO-30 (±30 m) atau SRTM/NASADEM (±30 m) | Copernicus: lisensi khusus, gratis; SRTM: domain publik AS | Copernicus: notice atribusi persis + kalimat liabilitas di kredit. SRTM: sitasi diminta, tanpa endorsement |
| Citra satelit | **Tidak dipakai** sebagai tekstur/trace | Gambar user tidak jelas lisensinya untuk redistribusi | Hanya referensi visual wilayah |
| Landcover tambahan (bila perlu) | Diputuskan di Fase 0 sesudah cek lisensi | — | Tidak ada layer masuk tanpa catatan lisensi |

Konsekuensi ODbL yang harus diterima sebelum Fase 2:

- File data bake yang berisi geometri turunan OSM adalah database
  turunan. Bila APK/data itu didistribusikan publik, data turunan
  tersebut harus bisa diperoleh publik di bawah ODbL. Praktiknya:
  repo publik memuat data bake + atribusi, atau menyediakan unduhan
  data turunan yang setara.
- Kode game, art, dan konten fiksi tidak ikut menjadi ODbL; yang
  share-alike adalah databasenya.
- Atribusi tampil di: sudut layar peta dalam game, halaman kredit,
  dan README repo. Bukan hanya di dokumen ini.

Kualitas data adalah risiko nyata: kelengkapan bangunan/jalan lingkungan
di OSM wilayah ini belum diaudit. Fase 0 mengauditnya; wilayah dengan
data tipis diisi blok permukiman prosedural di atas pola jalan yang ada,
dan dicatat sebagai “aproksimasi”, bukan diklaim 1:1 per rumah.

Elevasi ±30 m berarti kontur bukit benar secara bentuk besar, tetapi
lereng per meter adalah interpolasi + detail prosedural. Jalan dan
permukiman diratakan (flatten) mengikuti koridornya agar tidak
bergelombang mengikuti noise DEM.

## 5. Pipeline data (offline, bukan di HP)

```text
OSM extract wilayah ─┐
DEM GLO-30/SRTM ─────┼─> proyeksi UTM 51N ─> raster 1 m per sector
Batas wilayah user ──┘        │
                              ├─> layer tanah/air/jalan/bangunan/sawah
                              ├─> elevasi + flatten koridor jalan/permukiman
                              ├─> graf jalan (node/edge) untuk NPC & quest
                              ├─> POI/landmark publik + nama wilayah
                              └─> bake biner per sector + manifest versi
Runtime: streaming sector -> chunk 32 m -> mesh/LOD yang sudah ada
```

Aturan pipeline:

- Proyeksi: UTM zona 51N (bujur Gorontalo ±123°E). Semua jarak meter
  dihitung sesudah proyeksi, bukan dari derajat lat/lon.
- Batas wilayah (bounding box) ditetapkan di Fase 0 dari gambar user
  dan diverifikasi terhadap posisi Danau Limboto/Telaga Biru nyata.
  Angka 12×9 km dari user adalah ukuran; titik sudut persisnya adalah
  deliverable Fase 0, bukan tebakan dokumen ini.
- Bake deterministik: input sama + versi pipeline sama = output sama
  (hash per sector di manifest). Perubahan data OSM tidak mengubah
  dunia diam-diam; pembaruan peta adalah rilis data berversi.
- Detail prosedural (pohon, batu, warna rumah, NPC) di-generate runtime
  dari seed per chunk `hash(seed, chunk_x, chunk_z, versi)` memakai
  SplitMix64 yang sudah dimiliki proyek. Menambah satu jenis scatter
  tidak mengacak ulang layout wilayah.
- Validator offline wajib lulus sebelum data masuk game: tidak ada
  jalan putus di koridor utama, danau/sungai tersambung, tiap pusat
  wilayah reachable dari dermaga awal lewat jalan/perahu, tidak ada
  bangunan di air/jalan, elevasi tepi sector sambung tanpa retak.

## 6. Streaming, LOD/HLOD, simulasi

### 6.1 Ring streaming (mengikuti preset yang ada)

Preset Jarak chunk sekarang: radius 2/3/4 chunk (fog 52/68/84 m).
Untuk wilayah 1:1, ring-nya diperluas bertingkat, bukan radius chunk
penuh yang dibesarkan membabi buta:

| Ring | Jarak | Isi |
|---|---:|---|
| Aktif penuh | ≤ 96 m (radius 3 chunk) | Mesh penuh, collision, NPC/monster simulasi penuh, scatter |
| Mesh LOD | 96–256 m | Chunk tier jauh yang sudah ada, tanpa scatter kecil |
| HLOD sector | 256 m–2 km | Satu mesh kasar per sector: tanah berwarna per jenis, air, blok bangunan gabungan, jalan utama sebagai garis |
| Siluet region | 2–6 km | Mesh sangat kasar per region untuk perbukitan/danau; hanya bila gate HP membuktikan perlu |
| Di luar itu | > 6 km | Fog/langit; peta UI tetap menunjukkan wilayah |

HLOD adalah pekerjaan baru yang nyata (dunia 1 km sekarang tidak
membutuhkannya karena fog menutup). Ia masuk di Fase 11, tetapi format
sector sejak Fase 1 harus menyisakan ringkasannya (warna dominan,
elevasi rata-rata/maks, ada air/jalan utama) agar HLOD tidak memaksa
bake ulang.

### 6.2 Simulasi jauh

- NPC hanya disimulasi penuh di ring aktif. Di luar itu: jadwal berbasis
  jam dunia (pola yang sudah ada), tanpa pathfinding per NPC.
- Populasi tidak diskalakan ke penduduk nyata. Tiap pusat wilayah punya
  kuota NPC bernama + warga latar dengan cap per preset; kota terasa
  hidup dari kepadatan lokal, bukan jumlah total.
- Monster: spawn per zonasi region dengan cap aktif yang sama seperti
  sekarang; wilayah aman (permukiman/jalan utama) vs liar (sawah jauh,
  tepi danau, perbukitan) ditentukan layer tanah, bukan radius hub.
- Graf jalan hasil bake dipakai NPC/quest/fast-travel; pathfinding
  runtime hanya di ring aktif + rute antar-pusat yang sudah dihitung.

### 6.3 Budget performa Android (gate tiap fase)

| Hal | Budget |
|---|---|
| Frame | p95 ≤ 33 ms di preset Sedang pada adegan terpadat fase itu; target 60 FPS tidak dijanjikan untuk kota padat |
| Chunk build/upload | Tetap ≤ 4 ms/frame di main thread (budget yang sudah ada) |
| Memori data wilayah aktif | ≤ 32 MB (sector + ring HLOD), di luar mesh/tekstur |
| Loading masuk wilayah | ≤ 5 dtk di HP user dari menu ke bisa bergerak |
| Ukuran data bake total | ≤ 60 MB terkompresi (Fase 2 membuktikan) |
| Sesi panjang | 15 mnt main: FPS akhir tidak jatuh >20% dari awal (panas) |

Pengukuran selalu: adegan terpadat fase itu, preset dicatat, angka
sebelum→sesudah. Klaim “lebih cepat” tanpa angka tidak diterima,
mengikuti kewajiban optimalisasi yang sudah disimpan.

## 7. Save dan migrasi

- Save sekarang versi 1 (teks `key=value`, atomik tmp→`.bak`→rename).
  Peta 1:1 menaikkan ke **versi 2** dengan field baru:
  `world_mode`, `map_data_version`, posisi tile integer + offset,
  wilayah/fast-travel terbuka, delta per sector.
- Delta pemain (peti terbuka, galian bila permanen, quest wilayah)
  disimpan per sector ID, bukan sebagai grid. Sector tanpa delta
  tidak menulis apa pun.
- Peta terjelajahi disimpan sebagai bitset sel 32 m:
  375×282 bit ≈ 13 KB. Bukan per tile (13,5 MB).
- Migrasi save lama: progres karakter (level, senjata, koin, outfit,
  pengaturan) terbawa; posisi dunia PCG tidak dipetakan paksa ke
  wilayah nyata — pemain mulai di titik awal Danau Limboto dengan
  banner penjelasan. Dunia PCG tetap bisa dimainkan dari save/mode
  lama selama Fase 12 belum memutuskan penggabungan.
- Save dari versi data peta lebih baru ditolak dengan pesan jelas,
  bukan dimuat separuh. Fixture save tiap versi diuji round-trip.

## 8. UI peta

- Peta UI memakai piramida gambar hasil bake (bukan render dunia):
  tingkat zoom region (12×9 km utuh) → sector → jalan. Atribusi OSM
  di sudut peta.
- Marker: pemain, fast-travel terbuka, quest aktif, pusat wilayah.
  Nama wilayah dari data; nama fiksi hanya untuk POI game.
- Kompas dan label wilayah mengikuti HUD gelap-emas yang ada; teks
  tetap anti-aliased terbaca, ornamen Codixel hanya aksen.
- Peta tidak membuka seluruh wilayah sejak awal: fog-of-war per sel
  32 m yang sudah dijelajahi, pusat wilayah dikenal sesudah tiba.

## 9. Fase pengerjaan

Ukuran relatif: S kecil, M sedang, L besar, XL sangat besar.
Tidak ada janji waktu; urutan dan gate yang mengikat, bukan tanggal.

### Fase 0 — Keputusan, batas wilayah, audit data (S)

Tujuan: mengunci fakta sebelum kode apa pun.

- Tetapkan bounding box 12×9 km: sudut barat-daya dan timur-laut,
  diverifikasi memuat Danau Limboto di selatan dan Telaga Biru di
  utara seperti gambar user.
- Audit OSM: hitung jalan per kelas, bangunan, air, sawah, nama tempat
  di dalam bbox; tandai wilayah data tipis.
- Pilih DEM (Copernicus GLO-30 vs SRTM) dan catat lisensi/atribusi.
- Keputusan user: titik mulai, nasib sementara dunia PCG (tetap
  terpisah — rekomendasi dokumen ini), kendaraan atau tidak,
  bangunan boleh dimasuki semua atau hanya landmark/POI.
- Deliverable: catatan bbox + laporan audit data + keputusan tertulis.
- Gate: user menyetujui bbox dan keputusan. Tanpa ini Fase 1 tidak mulai.

### Fase 1 — Fondasi dunia besar kosong (L)

Tujuan: membuktikan engine sanggup 12×9 km sebelum isi apa pun.

- Koordinat tile integer + render relatif kamera; batas dunia keras.
- Streaming sector 256 m + chunk 32 m yang ada; ring aktif/LOD.
- Dunia uji: tanah datar berwarna per sector + satu danau kasar +
  jalan lurus selatan–utara sebagai tulang uji. Belum ada wilayah nyata.
- Save versi 2 + migrasi progres; mode wilayah terpisah dari dunia PCG.
- Tes: jalan/teleport ke empat sudut dan tengah, tidak ada jitter,
  tidak ada lubang chunk, memori aktif terukur, save round-trip.
- Gate HP: FPS/panas 15 mnt, loading, jitter di tepi dunia.
- Tidak termasuk: HLOD, bangunan, NPC wilayah, peta UI final.

### Fase 2 — Pipeline data + bake + validator (L)

Tujuan: data nyata menjadi file game yang bisa dipercaya.

- Unduh OSM extract + DEM sesuai bbox Fase 0; proyeksi UTM 51N.
- Rasterisasi layer per sector, graf jalan, flatten koridor,
  ringkasan sector untuk HLOD nanti.
- Bake biner + manifest hash + versi data; atribusi masuk kredit.
- Validator: reachability antar-pusat, sambungan tepi sector,
  bangunan tidak di air/jalan, ukuran total ≤ budget.
- Preview peta hasil bake dibandingkan gambar user secara visual.
- Gate: user memeriksa preview — bentuk danau, jalan utama, posisi
  Limboto/Telaga/Telaga Biru dikenali. Belum masuk gameplay.
- Risiko utama fase ini: data OSM tipis dan ukuran bake. Keduanya
  dilaporkan dengan angka, bukan ditambal diam-diam.

### Fase 3 — Danau Limboto dan pantai selatan (M)

Wilayah pertama yang bisa dimainkan: air adalah batas alami dan
membuktikan perahu, memancing, dan garis pantai 1:1.

- Danau, pantai, dermaga awal, perahu, memancing, monster tepi air.
- Titik mulai pemain + fast-travel pertama (dermaga).
- Quest pembuka pendek yang mengajarkan perahu dan peta.
- Gate HP: berlayar menyusuri pantai, FPS di air terbuka, save di perahu.

### Fase 4 — Limboto, kota tepi danau (XL)

Wilayah terpadat; membuktikan bangunan dan NPC skala kota.

- Blok bangunan dari footprint OSM, jalan kota, landmark publik,
  warung/toko fiksi di bangunan terpilih, interior POI saja.
- NPC bernama + warga latar berkuota, jadwal, reputasi wilayah.
- Fast-travel Limboto; quest kota pertama.
- Gate HP: adegan jalan terpadat adalah patokan FPS seluruh proyek.
  Bila gagal, kepadatan detail diturunkan di sini, bukan di fase akhir.

### Fase 5 — Kayubulan dan Pentadio, koridor timur (L)

- Jalan timur dari Limboto, permukiman Kayubulan, Pentadio di tepi
  danau timur, sungai/jembatan yang ada di data.
- Fast-travel kedua titik; quest rute darat vs perahu.
- Gate HP: perjalanan Limboto→Pentadio tanpa lubang/streaming pop.

### Fase 6 — Koridor Jl. Kyai Hj. Saleh Kadir dan Telaga (L)

Tulang punggung selatan–utara pada gambar user.

- Jalan utama diagonal, permukiman Telaga, sawah di sisi jalan,
  sungai yang menyeberangi koridor, jembatan.
- Fast-travel Telaga; monster zonasi koridor.
- Gate HP: sprint menyusuri koridor, chunk streaming tidak tertinggal.

### Fase 7 — Telaga Biru, ujung utara (L)

- Kecamatan Telaga Biru, jalan masuk dari koridor, permukiman utara,
  perbukitan mulai mengepung.
- Fast-travel Telaga Biru; quest wilayah utara.
- Gate HP: tiba dari Telaga, FPS permukiman + bukit latar.

### Fase 8 — Sawah, sungai, irigasi barat–tengah (M)

- Petak sawah dari layer data + detail prosedural (pematang, air
  dangkal), sungai dan saluran, jembatan kecil, desa-desa kecil
  di antara pusat wilayah.
- Aktivitas: memancing sungai, bahan, monster sawah/rawa.
- Gate HP: area sawah luas tidak menjadi blob scatter jauh
  (patokan densitas dekat yang sudah dikunci tetap berlaku).

### Fase 9 — Perbukitan dan hutan keliling (L)

- Elevasi penuh dari DEM, lereng bisa dinaiki vs tebing, hutan
  scatter per chunk, jalan setapak, titik pandang.
- Wilayah liar level tinggi; tidak ada fast-travel di tengah bukit.
- Gate HP: mendaki, kamera di lereng, shadow di terrain miring,
  FPS hutan padat.

### Fase 10 — Isi RPG lintas wilayah (L)

Dikerjakan sesudah semua wilayah ada bentuknya, agar quest tidak
ditulis untuk tempat yang berubah.

- Zonasi level per region, tabel monster per layer tanah,
  quest per wilayah + satu rangkaian lintas wilayah selatan→utara.
- Ekonomi: warung per pusat wilayah, harga/daging/ikan/material
  konsisten dengan sistem yang ada.
- NPC bernama final, dialog menyebut tempat nyata secara wajar;
  tidak mengarang fakta tentang orang/tempat nyata yang spesifik.
- Gate: rute quest utama bisa diselesaikan tanpa grind paksa;
  menit-per-level diukur, bukan ditebak.

### Fase 11 — HLOD, peta UI final, polish performa (L)

- HLOD sector 256 m–2 km; siluet region hanya bila terbukti perlu.
- Peta UI piramida + fog-of-war + marker + atribusi.
- Audit performa semua pusat wilayah; perbaiki bottleneck terbesar
  saja per putaran, ukur ulang adegan yang sama.
- Gate HP: pemandangan dari bukit ke danau, peta dibuka-tutup,
  sesi 15 mnt panas.

### Fase 12 — Keputusan akhir dan rilis bertahap (M)

- Keputusan user: dunia 1:1 menggantikan dunia PCG, berdampingan
  sebagai mode, atau dunia PCG pensiun dengan migrasi penuh.
- Migrasi save final diuji dari fixture semua versi.
- Checklist gate gabungan satu sesi rute: dermaga → Limboto →
  Pentadio → Telaga → Telaga Biru → bukit → kembali fast-travel.
- Atribusi/lisensi diperiksa di APK, repo, dan layar kredit.
- Rilis hanya sesudah gate gabungan lulus di HP user.

## 10. Risiko terbesar, urut dampak

1. **Waktu tempuh membosankan.** 12 km jalan kaki bukan konten.
   Mitigasi: fast-travel per pusat, quest berkelompok, perahu.
2. **Kepadatan kota membunuh FPS HP.** Limboto adalah adegan patokan;
   dibuktikan di Fase 4, bukan di akhir.
3. **Data OSM tidak lengkap.** Bangunan/jalan lingkungan bisa tipis;
   aproksimasi prosedural dicatat jujur per wilayah.
4. **Ukuran APK/data.** Bake 108 juta tile harus terkompresi ≤ budget
   atau layer diturunkan resolusinya.
5. **Lisensi database turunan ODbL.** Data bake publik = kewajiban
   share-alike database; diputuskan sadar di Fase 0/2.
6. **Save lama rusak oleh migrasi.** Fixture + round-trip + `.bak`
   dipertahankan; posisi lama tidak dipetakan paksa.
7. **Streaming pop di jalan lurus cepat.** Koridor Fase 6 adalah tesnya;
   prioritas arah pandang yang ada harus terbukti cukup.
8. **Elevasi DEM kasar.** Bukit benar bentuk besarnya; detail lereng
   adalah interpolasi, jangan diklaim survei 1 m.

## 11. Yang sengaja tidak dikerjakan rencana ini

- Memasukkan seluruh 12×9 km sekaligus ke map sekarang.
- Menyalin citra satelit sebagai tekstur tanah.
- Interior setiap rumah, penduduk sejumlah nyata, lalu lintas kendaraan
  nyata, nama pemilik rumah/toko nyata.
- Multiplayer, server, atau unduhan data saat runtime. Semua data
  wilayah ikut APK; game tetap offline.
- Mengganti bahasa/stack: tetap Rust + wgpu/winit, Android + Linux.

## 12. Persetujuan yang dibutuhkan untuk mulai

Fase 0 hanya butuh tiga jawaban user:

1. Bbox 12×9 km mengikuti gambar (Danau Limboto selatan, Telaga Biru
   utara) — setuju, atau geser batasnya?
2. Dunia PCG sekarang tetap terpisah selama pembangunan — setuju?
3. Titik mulai di dermaga Danau Limboto — setuju, atau mulai di Limboto?

Sesudah itu Fase 0 berjalan sebagai audit data dan laporan, belum
mengubah map game.
