# Fase 0 — Audit Peta 1:1 Telaga Biru–Danau Limboto

Tanggal audit: 18 Desember 2026. Patokan visual: gambar user
`14298_19_3weu.jpg` (“PETA SATELIT: TELAGA BIRU - DANAU LIMBOTO
(KAB. GORONTALO)”, 1152×864, skala bar 0–2 km). Gambar hanya patokan
extent, label, jalan utama, danau, dan perbukitan. Gambar satelitnya
**tidak** dimasukkan ke APK dan tidak ditrace sebagai geometri karena
lisensinya tidak diketahui. Geometri diambil dari OpenStreetMap dan DEM.

Preview bbox/data: `art-preview/fase0-bbox-telaga-biru-danau-limboto.png`.
Map game tidak diubah pada Fase 0.

## Keputusan bbox 12×9 km

| Batas | Koordinat WGS84 |
|---|---:|
| Selatan | 0.5750 |
| Utara | 0.6564 |
| Barat | 122.9380 |
| Timur | 123.0460 |

Ukuran: bujur 0.1080° ≈ 12.0 km di ekuator; lintang 0.0814° ≈ 9.0 km.
Bbox memuat Danau Limboto bagian utara-tengah, Limboto, Kayubulan,
Pentadio Barat/Timur, pusat Kecamatan Telaga Biru, koridor jalan utama
Limboto–Kota Gorontalo, dan perbukitan utara/barat/timur.

Penanda acuan nyata:

| Tempat | Lat | Lon | Sumber |
|---|---:|---:|---|
| Limboto | 0.6271912 | 122.9763798 | OSM node 6395386173 via Nominatim |
| Kayubulan | 0.6233540 | 122.9793512 | Wikipedia ID, halaman Kayubulan |
| Pentadio Barat | 0.6191436 | 123.0090087 | Wikipedia ID/Wikidata |
| Telaga Biru (kantor camat) | 0.60628 | 123.029142 | hasil pencarian lokasi Kantor Camat Telaga Biru |
| Danau Limboto (Bulalo Limboto) | 0.5837875 | 122.9926691 | OSM relation 4275077 via Nominatim |
| Batas OSM Danau Limboto | 0.5508556–0.6166990 | 122.9663618–123.0126876 | Nominatim |

### Ketidaksesuaian gambar vs geografi nyata — penting

Posisi label pada gambar user tidak sama persis dengan koordinat nyata:

- Pin “Telaga Biru” di gambar berada di utara, sedangkan kantor camat
  Telaga Biru nyata berada di tenggara bbox (0.60628, 123.029142),
  dekat pantai timur danau.
- Label “Kayubulan” di gambar jauh di timur, sedangkan Kayubulan nyata
  tepat di tenggara Limboto (selisih hanya ±0.5 km).
- Danau pada gambar memenuhi sisi bawah-tengah; pada bbox nyata danau
  juga memenuhi bawah-tengah, tetapi pantai utaranya berada di sekitar
  lintang 0.6167, bukan tepat di bawah Limboto.

Karena targetnya peta 1:1, bbox mengikuti koordinat nyata tempat-tempat
yang disebut gambar, bukan posisi piksel labelnya. Ini keputusan yang
perlu disetujui user pada gate Fase 0 sebelum Fase 1.

## Audit OpenStreetMap

Sumber: Overpass API, data OSM bertanda waktu
`2026-12-18T06:05:54Z`–`06:08:59Z` (14.05–14.08 WITA), query di dalam
bbox di atas. Angka adalah hitungan elemen OSM nyata, bukan estimasi.

### Jalan — 3.660 way, ±636,6 km

| Kelas `highway` | Way | Panjang |
|---|---:|---:|
| residential | 2.595 | 379,37 km |
| unclassified | 151 | 90,43 km |
| track | 179 | 50,28 km |
| path | 379 | 35,43 km |
| trunk | 48 | 35,60 km |
| tertiary | 30 | 23,92 km |
| service | 245 | 19,71 km |
| living_street | 15 | 1,13 km |
| footway | 8 | 0,48 km |
| construction | 2 | 0,21 km |
| trunk_link | 8 | 0,06 km |

Jalan bernama yang ditemukan hanya 17 nama unik, antara lain
“Limboto - Kota Gorontalo” (trunk), Hi. Adam Hoesa, Hi. Rahmijati Jahja,
Jalan Idris Dunggio, Jalan Said Hasan, dan Jalan Kampus UM Go.
Artinya jaringan jalan padat, tetapi nama jalan sangat tipis; label jalan
di game tidak bisa mengandalkan OSM saja.

### Bangunan — 37.992 elemen

37.986 way + 6 relation. Tag terbanyak `building=yes` 37.668;
house 125, mosque 39, farm 39, school 29, hotel 22, warehouse 18,
government_office 13, restaurant 12. Bangunan tersebar di 80 dari 108
sel 1×1 km; sel terpadat 1.847 bangunan. Ini jauh lebih padat dari
perkiraan awal: streaming dan instancing bangunan wajib, dan kota
Limboto/Pentadio/Telaga Biru adalah benchmark FPS terberat.

### Air — 50 elemen + relasi danau

- `waterway=river`: 38 way, 64,50 km.
- `waterway=stream`: 10 way, 10,43 km.
- `natural=water`: 2 elemen, termasuk relasi multipolygon
  Bulalo Limboto (OSM relation 4275077, 89 member: 9 outer, 80 inner).
- `natural=wetland`: 4 elemen.

Danau punya geometri lengkap di OSM, termasuk pulau/rawa inner.
Sungai ada, tetapi parit irigasi sawah hampir tidak terpetakan.

### Sawah / landuse — sangat tipis

Query `landuse=*` + `natural=*` hanya menghasilkan 25 elemen:
landuse=military 18, landuse=residential 1, natural=water 2,
natural=wetland 4. **Tidak ada** `landuse=farmland`, `landuse=paddy`,
`landuse=forest`, `landuse=grass`, atau `natural=wood` di bbox ini.
Kesimpulan: sawah, hutan, dan tutupan lahan tidak bisa diambil dari OSM;
harus dibangkitkan prosedural dari DEM + aturan ketinggian/jarak sungai/
jarak permukiman pada Fase 8–9, atau dicari dari dataset tutupan lahan
lain yang lisensinya jelas.

### POI / tempat bernama — 244 elemen

- place: 12 village + 1 town (Limboto).
- amenity: place_of_worship 54, animal_boarding 46, restaurant 22,
  post_office 12, marketplace 10, fuel 6, bank 4, theatre 4, clinic 3,
  university 3, hospital 1, police 1, school 1, bus_station 2.
- shop: hanya 17 elemen (supermarket 5, car_repair 5, hardware 3,
  convenience/coffee/kiosk/gift/sports masing-masing 1).
- tourism=hotel 22; leisure: pitch 6, park 3, track 3, swimming_pool 2,
  stadium 1.

POI cukup untuk landmark kasar (masjid, pasar, SPBU, kampus, hotel),
tetapi nama POI banyak generik (“Masjid”, “Toko”, “Penginapan”, “Kantor”).
Konten RPG (toko, NPC, quest) tetap harus ditulis manual per pusat.

### Kelengkapan per wilayah

Hitungan elemen yang pusatnya jatuh di sub-wilayah (wilayah tumpang
tindih, jadi jumlahnya melebihi total):

| Wilayah | Jalan | Bangunan | POI |
|---|---:|---:|---:|
| Danau/pantai utara (lat 0.575–0.620) | 1.597 | 18.096 | 198 |
| Limboto/Kayubulan | 960 | 13.395 | 46 |
| Pentadio/Telaga Biru | 1.410 | 13.043 | 147 |
| Utara/perbukitan (lat >0.635) | 765 | 5.730 | 0 |
| Barat (lon <122.970) | 476 | 5.730 | 12 |

Wilayah tipis: utara/perbukitan (POI 0), barat, dan seluruh tutupan
lahan sawah/hutan. Wilayah padat: koridor Limboto–Pentadio–Telaga Biru
dan pantai utara danau.

## Audit DEM

Pilihan utama: **Copernicus DEM GLO-30** (DSM 1 arc-second ≈30 m,
tile 1°×1° COG di bucket publik AWS `copernicus-dem-30m`, tanpa akun).
Bbox melintasi bujur 123°, jadi butuh dua tile:
`Copernicus_DSM_COG_10_N00_00_E122_00_DEM` dan
`Copernicus_DSM_COG_10_N00_00_E123_00_DEM`.
Cadangan: SRTM/NASADEM (domain publik, sitasi diminta).

Sampel elevasi audit memakai AWS Terrain Tiles terrarium zoom 12
(komposit turunan SRTM) di bbox yang sama, 75.208 sampel:
minimum −14 m, persentil 5 = 4 m, median 15 m, persentil 95 = 190 m,
maksimum 508 m; 41,5% sampel ≤10 m (danau/dataran pantai),
11,1% >100 m, 4,7% >200 m (perbukitan). Angka ini sampel audit, bukan
DEM final; Fase 2 wajib mengunduh tile Copernicus dan memvalidasi ulang.
Catatan: GLO-30 adalah DSM (termasuk kanopi/bangunan), jadi di kota
ketinggian harus diratakan ke tanah sebelum bangunan OSM diletakkan.

## Lisensi dan atribusi

- **OpenStreetMap**: ODbL 1.0. Wajib atribusi
  “© OpenStreetMap contributors” yang terlihat di game (layar kredit/
  peta). Jika database turunan OSM (bake sektor) didistribusikan publik,
  database turunan itu harus tersedia di bawah ODbL (share-alike).
  Kode game sendiri tidak otomatis menjadi ODbL, tetapi data petanya ya.
- **Copernicus DEM GLO-30**: gratis termasuk komersial dengan atribusi
  persis ke DLR/Airbus/Copernicus dan pernyataan liabilitas sesuai
  lisensi Copernicus DEM; teks atribusi final disalin dari lisensi resmi
  pada Fase 2 sebelum bake.
- **SRTM/NASADEM** (cadangan): domain publik, sitasi NASA/USGS diminta.
- **Gambar satelit user**: lisensi tidak diketahui, hanya referensi
  visual internal; tidak masuk APK, tidak ditrace.

## Keputusan Fase 0

1. Bbox 12×9 km di atas, mengikuti tempat nyata pada gambar.
2. Titik mulai: dermaga pantai utara Danau Limboto di sekitar
   (0.6175, 123.0000), dekat Pentadio Barat — usulan agent, perlu
   persetujuan user; titik persisnya disnap ke pantai/ jalan OSM pada
   Fase 3.
3. Dunia PCG sekarang tetap terpisah dan tidak diubah; nasib akhirnya
   diputuskan di Fase 12.
4. Geometri dari OSM + Copernicus GLO-30; sawah/hutan prosedural karena
   OSM kosong untuk landuse.
5. Atribusi OSM + Copernicus masuk layar kredit sejak build pertama
   yang memuat data nyata.

## Risiko / yang belum dicek

- Posisi label gambar vs koordinat nyata berbeda (lihat di atas);
  bbox bisa digeser bila user lebih ingin komposisi gambar daripada
  koordinat nyata, tetapi itu mengorbankan 1:1.
- 37.992 bangunan nyata adalah beban render/streaming terbesar;
  belum ada bukti HP sanggup — dibuktikan di Fase 4.
- Nama jalan/POI tipis dan generik; konten harus manual.
- Sawah/hutan tidak ada di OSM; hasil prosedural harus dicek visual
  terhadap gambar satelit oleh user.
- Tile Copernicus belum diunduh; elevasi audit masih sampel terrarium.
- Lisensi gambar satelit tidak diketahui; tetap di luar APK.

Gate Fase 0: user menyetujui bbox, titik mulai dermaga, dan keputusan
di atas sebelum Fase 1 dimulai.
