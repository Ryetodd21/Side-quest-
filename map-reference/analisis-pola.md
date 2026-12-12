# Pola referensi Kampus 4 UNG 5x5 km (OSM, 2026-12-12)

Pusat 0.55593, 123.132441. Elemen 2.523 (way 2.476, node 46, relasi 1), file mentah ~2,0 MB.

## Jalan (terpotong bbox)
Total 152,3 km, densitas 6,09 km/km2. Residential 94,0 km (62%), secondary 17,0,
unclassified 11,1, service 10,3, tertiary 10,1, track 6,3, path 2,9.
Bernama: Jl. Bacharuddin Jusuf Habibie 7,36 km (tulang punggung timur-barat, melengkung
halus), Jl. Kasmat Lahay 4,94 km (utara-selatan di barat), Jl. Zainal Umar Sidiki
3,25 km (timur-barat di utara), Jl. Mohamad Van Gobel 2,74, Jl. Aisya Tangahu 2,21.
Orientasi segmen: puncak 15 derajat dari timur-barat 27%, 75 derajat 20%, 60 derajat
18% -> grid permukiman miring ~15 derajat, bukan kardinal murni, organik-diagon al.

## Air
Sungai Peyapata 1,83 km, stream tanpa nama 3,69 km, drain/irigasi 11,31 km.
Tidak ada danau terpetakan.

## Bangunan
1.616 bangunan, footprint total 43,5 ha, median 165 m2, p90 455 m2.
Hanya 3 bangunan dalam 750 m dari pusat: gedung kampus hampir tidak terpetakan di OSM.
Kuadran: barat-utara 906, barat-selatan 451, timur-selatan 257, timur-utara 2.
Kepadatan naik menjauhi kampus (cincin 0-500 m: 1; 2-2,5 km: 588) -> kampus di lahan
terbuka, permukiman desa mengelilingi terutama barat/barat laut.
17 node desa/kota (Tunggulo, Bongoime, Bongopini, Dutohe, Suwawa, Ulanta, dll).
37 tempat ibadah (masjid) tersebar per klaster desa.

## Hijau/lahan
Landuse nyaris tidak terpetakan: residential 0,55 km2 (2,2%), industrial 0,004.
Natural wood 1 poligon ~0. Leisure: 3 lapangan, 1 taman (Taman Tilongkabila,
817 m barat kampus). Tutupan lahan nyata (sawah/kebun/bukit timur) tidak ada di data.

## POI bernama dekat pusat
Kantor Bupati Bone Bolango 1,43 km timur, MAN Insan Cendekia 0,55 km barat daya,
PMI Bone Bolango ~0,11 km barat, NAFFIL Cafe 0,57 km tenggara, Taman Tilongkabila
0,82 km barat. Klaster layanan (pasar, puskesmas, polsek, lapangan kecamatan,
SMPN 1) di barat laut ~3 km.

## Kelengkapan OSM
Jalan + bangunan permukiman barat cukup baik. Kampus sendiri, landuse, hutan,
dan tutupan lahan buruk/kosong. Timur (arah Ulanta/Benteng Ulantha) hampir kosong
di data: bisa lahan terbuka/bukit nyata, bisa belum terpetakan.

## Tuning 2x2 km (2026-12-12)
Data OSM kotak 2x2 km berpusat Kampus 4 diambil ulang sebagai
referensi pola saja (user: "tetep PCG", bukan rasterisasi):
jalan total 42,5 km (residensial 24,6), bangunan terpetakan hanya
43 (kampus nyaris tidak terpetakan; klaster 37 di tenggara
750-1000 m), spine Habibie kurva-S (barat y~+90 m, menurun
+344 m di x+250..500, naik -223 m di x+1000), Kasmat Lahay
diagonal BL->TG (x-1116 utara ke -489 selatan), anak sungai
timur-barat selatan y~+570..710 m, drainase barat x~-750 m.
Parameter PCG dituning mengikuti pola ini; dunia tetap 500x500.
