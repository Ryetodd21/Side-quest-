# Data peta 1:1 Telaga Biru-Danau Limboto

Fase 2 bake: bbox S0.5750 N0.6564 W122.9380 E123.0460
(12x9 km), origin dermaga (0.6175, 123.0000), 1 tile = 1 m.
Pipeline `tools/bake-map1.py`: OSM Overpass (jalan 3.660 way
634,9 km, air, 37.795 bangunan AABB) + Copernicus DEM GLO-30
tile N00_00_E122_00/E123_00 (grid tinggi 16 m) dibake ke
`src/map1_data.rs` (class jalan/air grid 2 m RLE+LZ, height
delta+LZ, bangunan terurut sector 256 m). Sector streaming/
LOD/HLOD/culling membaca bake ini; sawah/hutan tetap
prosedural (OSM landuse kosong, Fase 8-9). Validator:
`map-reference/bake-map1-report.json` (jalan terjangkau dari
dermaga 98,79%, node Limboto/Kayubulan/Pentadio Barat/
Telaga Biru terhubung). Preview perbandingan:
`art-preview/fase2-bake-osm-dem-preview.png`.

Atribusi: (c) OpenStreetMap contributors, ODbL 1.0 — database
turunan bake ini tersedia di bawah ODbL (share-alike).
Copernicus DEM GLO-30: DLR/Airbus/Copernicus.
Gambar satelit user hanya referensi internal, tidak masuk APK.
