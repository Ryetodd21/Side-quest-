# Muse N One — Art Direction Brief (v0.5.4)

Acuan: RPG pixel klasik Final Fantasy I–VI, dunia voxel 3D gaya Minecraft
versi RPG (kamera miring top-down ~55°, jalan segala arah — bukan
platformer), tekstur pixel chunky nearest. Karakter/NPC adalah orang
voxel 3D berkotak (kepala/badan/lengan/kaki, ayun jalan, pose aksi/kerja,
pakaian per hero/peran NPC) sejak 2026-12-12; sprite pixel-data di
`src/sprites.rs` tinggal untuk layar judul. Terrain/gedung/pohon/efek mesh
voxel prosedural dari grid PCG + atlas `src/atlas.rs`. Renderer dunia 2D
sudah dihapus di Fase 6; HUD/dialog/minimap tetap overlay 2D.
Panduan: skill `gamedev-create-game-assets` (+ art-direction, raster-pipeline)
dan `gamedev-game-feel`.

## Kerangka teknis (terkunci)
- Tile dunia 32 unit = 1 meter; kamera tinggi 15 m (480 unit), lebar mengikuti aspek landscape.
- Dua karakter chibi 54,5 unit = 1,7 m tinggi, jangkar di tengah kaki (bottom-center):
  Muse si samurai (topknot, hachimaki, kimono biru, katana) dan Hana si miko
  (rambut panjang, pita merah, atasan putih, hakama merah, tongkat). Bisa
  berganti dimainkan; yang tidak aktif mengikuti di belakang (party ala FF).
- Rumah PCG footprint 4–6×4–5 m, pintu 2 m, masjid 14×10 m, gedung kampus 16–21 m, hub Kampus Hikari ~165×120 m di tengah dunia PCG 1000×1000 tile (1×1 km = skala 1:2 dari 2×2 km asli).
- NPC sprite 40×56, hero 48×64. Slime ±30×22. Semua entitas punya bayangan elips lembut di tanah.
- Entitas voxel + mesh dunia diurutkan depth test GPU; bayangan blob di tanah.

## Sistem visual
- **Bentuk:** chunky dan ramah; siluet harus terbaca di skala game (topknot +
  ikat kepala merah + katana = samurai, bukan ninja/Mario).
- **Palet (peran tetap):** langit biru hangat, rumput hijau jenuh, tanah cokelat,
  dinding plester krem + balok kayu cokelat tua, atap genting merah/biru/teal
  bergantian per rumah, jendela kuning menyala, kimono biru + obi/ikat kepala
  merah (aksen pahlawan), ungu = sihir, merah = bahaya/HP.
- **Nilai (value):** latar lebih terang & rendah kontras; karakter/objek penting
  lebih gelap/jenuh supaya menonjol di atas latar apa pun.
- **Tepi:** cluster pixel keras (rect/line tegas), tanpa blur; detail hanya
  yang bertahan di ukuran tampil (genting, balok, kerah kimono, mata anime).
- **Cahaya:** dari atas; bayangan elips di bawah semua entitas, overlay hangat
  tipis + vignette halus di tepi layar (rasa HD-2D), jendela/lampu berpendar.
- **Gerak:** halus dan hidup — ayunan kaki/lengan mengikuti kecepatan, bob
  napas saat idle, squash & stretch saat lompat/mendarat, asap cerobong,
  awan melayang, lapisan parallax (gunung jauh, bukit tengah).

## Konsistensi karakter (anti-drift)
- Proporsi, palet, kostum, dan jangkar kaki tidak berubah antar pose.
- Senjata SELALU terlihat di tangan (katana/tombak/busur/tongkat), bukan hanya
  efek serangannya; sarung katana tetap di pinggang saat senjata lain dipakai.
- NPC satu keluarga visual: kimono warna beda + penanda kepala beda
  (sanggul/kerudung/topi jerami).

## Biome (revisi world 2026-12-12)
- Dunia PCG 1000×1000 tile (1 tile = 1 m, 1:2) pola Kampus 4 UNG.
  16 biome dari field suhu/kelembapan/elevasi/jarak-pantai
  (noise sel 85–220 m, batas mengikuti geografi, bukan checkerboard;
  transisi = strip dither warna biome tetangga di tepi tile):
  Padang, Hutan Jati (lembap), Sawah (petak + irigasi), Puncak
  (elevasi >0,905), Gunung (>0,80), Bambu (sangat lembap dekat air),
  Pinus (elevasi >0,62), Padang Bunga (noise bunga), Savana
  (panas-kering + ladang kering selatan), Tepi Sungai, Tepi Danau,
  Pesisir, Laut, Mangrove (petak bakau pantai), Desa (radius node),
  Kampus (hub). ID lama 0–4 dipertahankan.
- Tiap biome: palet tanah sendiri (satu keluarga hue-shift Codixel),
  flora scatter berkelompok petak 10 m, spesies pohon, fauna
  (kambing savana/gunung, bebek/katak tepi air, ayam padang/bunga),
  penekanan ambient dari lapisan rekaman berlisensi bebas lama
  (tanpa aset baru; siang/malam tetap koheren). Nama biome tampil
  di judul peta. Preview: art-preview/biome.png (Codixel pixel.js).
- Tempat luas sepi diisi titik minat grid jitter 46 m (273 di seed
  default): clearing bunga, formasi batu, batu kuil + lentera,
  kemah api unggun, rumpun pohon landmark, kolam kecil; jalur
  setapak tipis ke rute terdekat. Radius kosong terbesar interior
  bermain (|±460| m, sampel 8 m): 389 m -> 76 m.

## Yang sengaja tidak dilakukan
- Bukan model karakter low-poly/skeletal: karakter tetap billboard pixel
  (identitas samurai/miko), dunia yang 3D voxel.
- Shadow map CSM adaptasi Bevy (0.5.4) + orbit/TPS: bayangan sungguhan + arsiran sisi
  tetap, kamera miring mengikuti pemain.
- Kontrol joystick: logikanya sudah masuk dari fase 2 yang dihentikan;
  tahap ini hanya melengkapi gambarnya supaya game utuh. Penyempurnaan
  kontrol menunggu feedback user berikutnya.

## Fase 3 (2026-12-11 malam)
- Sprite Muse/Hana diperdetail tanpa mengubah siluet/jangkar: iris mata berwarna, alis, kilau rambut, pola kimono, lipatan hakama + lis, tabi/geta, detail senjata (tsuba+hamon katana, cincin tombak, lilitan busur, lonceng tongkat). Biome ke-5 Gunung Kuil: batu lavender, lumut, kelopak sakura, pinus miring + lentera batu. Varian brute: slime ungu-merah 1,45x bertanduk.

## Remake karakter + dash (2026-12-12)
- Hero digambar ulang prosedural, skala visual +6% (±55 unit), jangkar kaki
  dan hitbox tetap. Palet tiga nilai (cahaya/dasar/bayangan) per bahan,
  outline tinta, cahaya konsisten kiri-atas.
- Muse: wajah meruncing, poni berlapis, sanggul terikat, hachimaki di atas
  alis dengan ekor meruncing, kimono indigo pola seigaiha, kerah ganda,
  obi simpul+ekor, hakama berlipit panel depan, balutan lengan, tabi/geta
  bergigi, katana meruncing + hamon + tsuba + lilitan gagang.
- Hana: rambut panjang berlapis helai highlight ujung runcing, pita miko
  dua loop + ekor, haori putih trim merah pola sakura, hakama merah
  berlipit, tongkat cincin/lonceng/streamer + orb faset berbingkai emas.
- Ekspresi: kedip, fokus ancang/dash, usaha serangan/skill, hurt/reel.
  Secondary motion rambut/kain/pita/sleeve mengikuti sway + dash.
- Dash/dodge: pose condong berkomitmen, afterimage siluet khas karakter,
  debu, whoosh prosedural. Tombol Dash di atas Skill (tombol lama tetap),
  i-frame inti dash, cooldown saja tanpa stamina.

## Pixel-data + dash pendamping + remake NPC (2026-12-12)
- Karakter/NPC kini peta piksel palette-mapped sebagai data di
  `src/sprites.rs` (palet bersama, RLE per baris), didekode sekali saat
  startup jadi atlas texture nearest-neighbor: hero 48x64 depan/belakang
  x 9 pose (idle, jalan 2 frame, ancang, tebas, skill, guard, hurt,
  dash), NPC 40x56 x idle/kedip/bicara/gestur. Preview sheet diinspeksi
  visual sebelum integrasi; siluet, wajah, dan identitas kostum terbaca
  di ukuran HP.
- Senjata, smear, shield/bubble, afterimage, partikel, dan efek tetap
  prosedural di atas sprite; transform bob/lean/squash/sway/recoil dari
  pose system lama dipertahankan supaya animasi tetap cair.
- NPC remake penuh kualitas hero: Kakek Gen (janggut, tongkat ketuk),
  Ibu Sari (sanggul, kerudung, keranjang anyaman), Pak Bimo (topi
  jerami, tangan di pinggang, ketuk kaki); idle/gestur/kedip/dialog sama.
- Pendamping kini dash mengejar/menghindar dengan afterimage warna
  karakter + pose dash + whoosh pelan; tabrakan dunia berlaku.

## Fase 2 PLAN-3D (2026-12-12): gedung & grafik siap 3D
- Atlas tekstur prosedural `src/atlas.rs`: satu tekstur 256×128, 32 sel
  32×32 px (rumput/hutan/sawah/aspal/tanah/plaza/air/pasir/batu,
  dinding krem/putih/biru/hijau/bata/masjid/kampus, atap
  merah/biru/teal/cokelat/seng, kayu, fondasi batu, pintu, jendela,
  kubah, aksen kampus, tenda warung). Pola deterministik, nearest
  filter, UV inset setengah texel — sel yang sama dipakai mesh
  Fase 3 apa adanya. Tanah/jalan/sawah/air/dinding/fondasi/pintu/
  jendela bertekstur atlas; sel yang sama jadi tekstur mesh voxel.
- Data tinggi per bangunan di `Building` (dinding + atap meter,
  deterministik hash koordinat): rumah 2,3–2,7/1,3–1,9, gudang
  2,6–3,0/0,8–1,1, masjid 3,2–3,8/kubah 2,2, kampus 3,8–4,4
  (utama 6,4 dua lantai)/0,5. Siap ekstrusi mesh Fase 3.
- Varian gaya: rumah 12 (5 palet dinding × atap pelana/perisai/
  datar + 2 gudang seng pintu geser), warung tenda garis + peti,
  masjid kubah 3 warna + menara kiri/kanan, kampus aksen
  biru/teal/marun + kolom + papan nama. Cahaya kiri-atas tetap:
  tepi kiri terang, sisi kanan bayangan.
- Preview sheet atlas/bangunan/landmark diinspeksi visual dua
  putaran di skala HP; kubah, parapet atap datar, tenda warung,
  dan checker rumput dituning dari hasil lihat.

## Fase 6 PLAN-3D (2026-12-12): 3D satu-satunya renderer dunia
- Renderer dunia/interior 2D + toggle dihapus; voxel 3D
  (`src/render3d.rs`) satu-satunya jalur gambar dunia. Layar judul
  tetap seni 2D (rumah/pohon/hero dekorasi), HUD/dialog/minimap/
  toko overlay 2D.
- Shader fog: color0 Byte4 macroquad tidak ternormalisasi, wajib
  dibagi 255 (bug dunia putih HP 2026-12-12, dites). Sejak
  migrasi wgpu 2026-12-16 shader WGSL `wgpu_render.rs`
  menormalisasi warna vertex u8 di CPU dan mempertahankan
  fog per-vertex + alpha-test yang sama; atlas/palet tidak
  berubah.

## Pass pixel art + alam (2026-12-12, arahan user "Game pixel art sekali lagi")
- **Prioritas terkunci: pixel art di atas realisme voxel.**
  Setiap permukaan harus terbaca pixel art buatan tangan di zoom
  HP; pilihan yang menukar keterbacaan pixel dengan realisme
  dimenangkan pixel art.
- Atlas ditulis ulang: 256x192, 48 sel 32x32, pola grid logis
  16x16 dengan cluster 2x2 px (texel chunky konsisten), ramp
  palet terbatas per bahan (hijau 6, tanah 5, air 4, batu 4,
  kayu 4, genting 4, krem 3 + aksen), tiap sel <= 8 warna,
  total 75 warna opak (dites). Tanpa gradien halus dan tanpa
  speckle noise per-piksel: variasi = cluster bentuk (helai,
  baris genting, ruas bambu, gelombang) + dither checker dua
  warna untuk transisi tepi tanah/jalan/air/sawah.
- Sel foliage alpha (daun bambu, semak, rumpun, bunga, padi)
  digambar sprite bidang silang: murah dan siluet pixel bersih.
- Spesies pohon bersiluet beda + aturan geografi: bambu rumpun
  beruas 7-9 m hanya dekat air, jati tegakan hutan batang lurus
  8-10 m, pinus bertingkat dataran tinggi, mangga pekarangan
  berbuah, beringin akar gantung, trembesi payung, kelapa
  pelepah. Pohon lebih tinggi dari rumah; orang tetap 1,7 m.
- Gunung tebing berstrata (tinggi dari massa punggungan, puncak
  > 6 m), danau tenggara + tebing utara dengan air terjun
  bergaris pixel + buih, sungai/drainase lebih lebar, kolam
  barat laut. Scatter padang padat: rumpun/semak/bunga/batu.
- Karakter: wajah pixel utuh (mata anime/alis/blush/mulut) +
  pola kerah baju di muka depan; bangunan: teras berpilar, lis
  trim, atap rumbia sebagian rumah, bayangan kontak tanah.
- Preview atlas diinspeksi visual host (tes abaikan
  `preview_atlas_pixel` -> /tmp/atlas-preview.ppm); verdict
  keterbacaan akhir tetap layar HP user.

## Remake Codixel (2026-12-12)

- Alur Codixel: preview sprite digenerate `core/pixel.js`
  (hue-shift ramp, selective outline dari ramp sendiri, rim
  light, dither hanya strip pertemuan, cleanup piksel tunggal)
  di `art-preview/` (karakter/senjata/efek/hud.png +
  gen_preview.js), diinspeksi visual, diiterasi (kulit lebih
  hangat, topknot Muse terlihat di atas hachimaki, katana lebih
  ramping, orb lebih kecil, hijab warga tidak neon), lalu
  diterjemahkan ke voxel + atlas; renderer tetap voxel 3D.
- Atlas 256x224, 56 sel: wajah remake (iris biru, kilau ganda,
  blush dither), pola baju seigaiha + simpul obi, sel baru
  slime/hamon bilah/permata orb/emblem tameng/anyaman
  jerami/celemek/janggut/trim emas; aturan cluster 2x2,
  <=8 warna/sel, total <=96 warna tetap dites.
- Karakter: jambang, manset aksen, simpul obi, lis rok; Muse
  topknot + hachimaki merah berekor; Hana pita miko besar
  berekor; Kakek Gen janggut abu, Ibu Sari kerudung +
  keranjang sayur, Pak Bimo topi jerami lebar; petani jerami,
  pedagang celemek, penunggu masjid peci band emas, variasi
  warna kulit warga; outfit 4+4 palet hue-shift.
- Senjata: katana melengkung 3 segmen + hamon + tsuba silang
  emas + lilitan gagang; tombak mata daun + rumbai merah;
  busur recurve + grip merah + bulu dua sirip; tongkat orb
  permata faset + cincin emas + lonceng + streamer putih.
- Efek: spark emas ujung tebasan, garis kecepatan tombak,
  sparkle orbit orb, cabang petir, tick kardinal cincin parry,
  bintang slow salib berputar, pelat tameng emblem + lis emas,
  partikel salib; timing tidak berubah.
- HUD/tombol: panel band datar + bingkai pixel ganda + stud
  sudut emas (tanpa gradien halus), bar HP/stamina bersegmen
  10 sel + ikon hati/senjata, chip aksen warna, joystick tick
  mata angin, tombol tiga kolom jempol dengan ikon pixel +
  label + cincin warna per fungsi; layout dites tanpa tumpang
  tindih di 4:3-20:9, kedua cermin.
- Revisi HUD (2026-12-12): pill tengah atas + panel bab HUD
  dihapus; pojok atas Peta + Pengaturan roda gigi (ikon gigi
  pixel, panel bab/Kidal/Tombol/FPS/Suara), switch Karakter
  di bawah panel HP (kidal cermin), tombol Tas ikon ransel
  menggantikan Senjata (ganti senjata dari Tas/equipment),
  Gali hanya tampil bila pacul/sekop terpasang. Preview
  `art-preview/hud.png` diperbarui (pixel.js, diinspeksi).
- Karakter v2 (2026-12-12, verdict user remake sebelumnya
  "masih sangat AI"): digambar ulang per orang di grid 48x72
  (`art-preview/gen_karakter_v2.py`, preview
  `karakter-v2.png` + `karakter-v2-heroes.png`, diinspeksi
  2 ronde iterasi) -- siluet beda per karakter (bukan template
  recolor), wajah bertaper berplane, rambut berhelai, pakaian
  berlipat, properti peran. Diterjemahkan ke game: atlas 64
  sel, wajah pria/perempuan/tua + rambut helai + punggung
  baju + lipatan hakama + wajah slime sebagai peta piksel
  authored 16x16; geometri voxel bertaper (leher, bahu->
  pinggang, rahang). Batas jujur: tanpa gambar referensi dari
  user, kemiripan persis tidak dijanjikan; preview untuk
  persetujuan user sebelum iterasi berikutnya.

## Environment Codixel (2026-12-12)
- Preview dulu: `art-preview/environment.png` (tile authored) +
  `environment-scene.png` (4 frame gerak air/api/daun/asap) via
  `gen_environment.js` (pixel.js), diiterasi: inti api kuning,
  cluster rumput 2-3px, sela sawah dither lembut, rect scene.
- Atlas 72 sel (256x288): tanah/aspal/plaza/sawah/pasir/batu/
  tebing/air/dinding/bata/genting/seng/ijuk/kayu/bambu/kanopi
  = peta piksel 16x16 authored `env_map()` di atlas.rs, bukan
  hash speckle. Ramp hue-shift, dither strip pertemuan saja,
  <=8 warna/sel, total palet opak <=96 (dites).
- Sel efek baru: api, daun, asap, bara (alpha), spanduk pasar,
  jemuran, tanah aus, paving batu desa.
- Lapisan alam animasi `nature_fx` (deterministik hash+waktu,
  cap 420 partikel, radius 30 m): daun jatuh warna spesies +
  drift gust, arus sungai + buih tepi + riak kolam, air terjun
  jatuh + buih kaki, kerikil tebing, api unggun pasar/pelataran
  + tungku warung + lentera malam (api berdenyut, bara, pijar),
  asap dapur rumah/warung, spanduk berkibar, jemuran bergoyang,
  ember sumur, air mancur pelataran kampus, debu lari/dash,
  retak tanah + debu hantaman brute, percik listrik parry,
  serbuk sari siang/kunang malam, aliran daun gust, burung V.
- Desa/kota: marka tengah jalan putus-putus ruas lurus, plaza
  paving krem vs paving batu blok 4 m + aus keramaian, tanah
  aus depan pintu + jalur desa, langit/fog/gelap malam per jam
  dunia (fajar jingga, senja oranye, malam biru tua).

## Bangunan + gunung Codixel (2026-12-12)
Preview `art-preview/bangunan-gunung.png` (fasad + profil
gunung, 2 ronde iterasi ditolak sendiri: gunung garis diagonal
+ puncak topi + air terjun checker; blob hutan kotak).
Bangunan = desain beda, bukan recolor kotak: plester teras
berpilar, papan panggung, bata perisai bercerobong, warung
papan nama + tenda gerigi, masjid jendela lengkung + balkon
menara, kampus papan nama, gudang X-brace. Rangka tiang sudut,
lis fasad, jendela berdaun sisi+selsatan, ventilasi gable,
fascia eave, bubungan terang. Atlas 80 sel.
Gunung = punggungan lattice halus dua oktaf (puncak/pelana
kontinu, teras 0,45 m), band muka per tinggi: puncak terang,
tebing strata, vegetasi, scree kaki; pinus bahu. Bukan tinggi
hash per tile.

## Penempatan jalan/rumput/pohon (2026-12-12)
Diagnosis preview overhead + statistik dulu (Codixel preview-
first; aturan dari gamedev level-design/procedural-gen/create-
game-assets): desa waffle lingkaran sempurna, gang 37.646 tile
505 ujung buntu, spine ganda selatan hub, sawah amoeba 98.970
tile menembus desa + irigasi lurus memotong desa, rumput
checkerboard 4 m, pohon scatter seragam (11,4% dalam 2 m dari
jalan/plaza), timur nyaris rumput polos.
Aturan sekarang: hierarki aspal utama 3-4 m > konektor tanah
2 m menempel persis poliline jalan utama > jalan desa/alun-
alun pusat + cabang gang terbatas; rumah disampel di sepanjang
jalan desa; tepi desa tidak beraturan. Sawah petak 30x22 m
berpematang di luar inti desa, warna per petak, irigasi hanya
di dalam sawah. Rumput petak 16 m berkelompok (bukan checker-
board), lantai hutan gelap vs padang terang, bahu jalan tanah/
lis aus/pematang/pasir per hierarki, scatter berkelompok per
biome dengan bahu bersih. Pohon rumpun grove-noise 42 m +
clearing, jarak batang >=2 m, tidak menempel jalan/gang/plaza/
bangunan/pintu/sawah; spesies per zona: bambu tepi air, jati
tegakan hutan, pinus gunung/puncak, mangga pekarangan, kelapa
tepi air selatan, trembesi peneduh jalan/desa, beringin langka.
Preview: art-preview/peta-penempatan.png + peta-hub/desa/sawah/
hutan.png via gen_peta_penempatan.js (Codixel P.sheet).

## Ambient hidup (screenshot desa patchwork)
- Diagnosis: tint biome kering kuning kuat di petak 16 m +
  sawah terlalu dekat inti desa = patchwork emas/hijau.
  Tint kini hangat tipis, sawah/biome kering menjauhi node
  +24 m (dites: nol sawah radius node+10).
- Hewan ambient deterministik hash+waktu (preview Codixel
  art-preview/ambient.png): ayam pekarangan mematuk, bebek +
  katak air, kambing sawah/rumput merumput, kucing/anjing
  jalan/plaza, kupu-kupu, capung, ikan melompat. Wander
  terbatas, kabur pemain/dash, non-solid non-hostile.
- Rumput goyang gust + menyibak dilewati pemain, bunga
  mengangguk, kilau air bergerak, pijar lampu sejak senja,
  cahaya jendela rumah malam. Cap partikel tetap 420.

## Layout diperbagus (HUD + desa)
- Preview Codixel art-preview/layout.png (gen_layout.js):
  mock 20:9, 4:3, kidal; diinspeksi + iterasi (objektif
  quest digeser agar tidak menyentuh panel HP di 4:3).
- Tombol aksi grid 3 kolom jarak tetap 124x108, radius
  Serang 50 / Skill+Parry 40 / Tas+Konteks 38 / Bantu+Dash
  36: tidak bersinggungan di ukuran Kecil/Sedang/Besar
  (dites semua), baris atas hanya Bantu, tengah terbuka.
- Pojok Peta 88 + Pengaturan 132 (label muat penuh, dulu
  terpotong), margin grid 12 sejajar panel HP; chip seed
  dicabut dari HUD (ada di Pengaturan), satu chip
  jam/reputasi + objektif quest di bawahnya.
- Karakter r38 di bawah panel HP, joystick r66.
- Desa: prop gang/plaza hanya membingkai tepi (tengah
  jalur/alun-alun bersih), lampu aspal berirama tetap
  tiap 24 m di tepi jalan, celah pagar pintu lebih lebar.

## Desa hidup + laut selatan 20%
- Preview Codixel art-preview/desa-hidup.png (6 identitas desa)
  + art-preview/pesisir-selatan.png (pantai/dermaga/perahu/
  mercusuar), diinspeksi + iterasi proporsi orang/gunung.
- Identitas desa dari geografi: Nelayan/Petani/Hutan Jati/
  Gunung/Pasar/Kampus — spanduk gerbang warna khas, label POI
  pasar menyebut identitas, campuran pohon/hewan/peran warga
  mengikuti identitas. Seed default: Nelayan 5, Hutan 4,
  Petani 2, Gunung 2, Kampus 1, Pasar 0 (geografi dominan).
- Warga 78 -> 138 (9/desa + 12 hub): anak main siang, lansia
  masjid subuh/plaza sore, pekerja khas identitas; jadwal/
  sosial/reputasi lama utuh, warga lama tetap indeks awal.
- Prop tepi gang/plaza: tiang spanduk, kandang ayam, tumpukan
  kayu bakar, jemuran ikan/padi/cucian per identitas, petak
  bunga + pagar bambu; tengah jalur/pintu bersih.
- LAUT SELATAN 19,87% tile terukur (198.664/1.000.000):
  garis pantai bergelombang y~302, pantai pasir, pita
  kedalaman dangkal->dalam, buih/kilau animasi lama.
  Desa nelayan pesisir wajib tiap seed: dermaga kayu 30 m
  ke laut + POI Dermaga (nelayan pagi, spot pancing),
  mercusuar garis merah, perahu bergoyang, camar, kepiting
  pantai, kelapa; ambient air rekaman asli lebih keras di
  tepi laut. Node acak tidak tenggelam (y<=208), danau/
  sungai selatan digeser utara laut, sawah dipadatkan di
  zona tersisa. Kolisi air lama: tidak bisa jalan ke laut.
  Dunia seed sama bergeser di selatan; save/quest tetap.
- 69 tes lulus (sweep 200 seed), perf host: chunk terpadat
  16.888 vertex bangun 0,22 ms, 9 chunk 96.580 vertex.

## Perahu nelayan v2 (Codixel, art-preview/perahu-v2.png)
Revisi art style atas verdict user (v1 terbaca lemah: lambung
cokelat pipih, layar kotak bergaris, cadik dash). Jukung
cadik ganda: lambung teal dicat berplank (sel atlas baru
TX_BOAT_HULL) + lis krem + garis merah + bawah merah tua,
haluan melengkung naik berujung emas, papan nama buritan
beraksen emas, geladak plank + dua bangku, cadik bambu
beruas runcing + palang melengkung + ikatan merah, tiang
miring + yard diagonal + layar lateen krem berjahitan/pita
merah/tambalan (TX_SAIL), bendera segitiga, lentera haluan
beratap merah, keranjang ikan + ikan perak, gulungan tali,
dayung. Perahu tambat ambient = desain sama versi mini.
Bob + tilt cadik + pitch kecepatan, busa haluan + jejak V.
Atlas 80->82 sel (256x320), palet warna lama dipakai ulang.
Preview 3 ronde iterasi ditolak sendiri sebelum integrasi.

## SATU GAYA Codixel + PIXEL PADAT (2026-12-12)
Style bible tunggal (acuan contoh repo Codixel: hue_shift,
outline+rim, dither strip, ocean/waterfall band datar):
- Ramp per bahan hue-shift: gelap ke dingin (biru/ungu),
  terang ke hangat (kuning), saturasi puncak di tengah.
- Cahaya kiri-atas di semua kategori; rim terang sisi cahaya,
  shade dingin sisi lawan; outline selektif dari ramp sendiri,
  bukan hitam.
- Dither HANYA strip pertemuan dua band/warna; tanpa gradien
  halus, tanpa speckle per-piksel, cluster bentuk deliberate.
- Grade global atlas: terang ditarik krem hangat 10%, gelap
  ke tinta dingin 12% -- saturasi/kontras satu keluarga di
  karakter/senjata/efek/HUD/terrain/air/bangunan/gunung/
  pohon/hewan/perahu/interior/judul. Emas HUD disnap satu
  warna master (0.91,0.71,0.30), panel navy + teks krem tetap.
- PIXEL PADAT: sel atlas 32->64 px, grid logis 16x16 ->
  32x32 (4x piksel logis/sel), cluster fisik tetap 2x2.
  Lapisan detail 32 = dither strip pertemuan warna tetangga
  + cluster mikro bahan meminjam warna tetangga: padat
  tanpa warna baru, palet tetap <=8 warna/sel, total 91
  warna opak (dites). Wajah authored dipertahankan persis.
  Geometri/draw call sama; tekstur 512x704 (dari 256x320).
- Preview: art-preview/satu-gaya.png (semua kategori satu
  sheet) + art-preview/pixel-padat.png (16 vs 32), generator
  gen_satu_gaya.js (pixel.js), diinspeksi + iterasi wajah/HUD.
- GERAKAN (2026-12-12): pose udara kaki menekuk + lengan
  terangkat + condong depan, bayangan blob menyusut mengikuti
  tinggi lompat (tetap di tanah); ancang NPC lengan terangkat
  + tanda seru merah-oranye (telegraph terbaca); bandit gelap
  ungu + aksen merah + cap (hostile terbaca sebelum menyerang);
  hewan 1,28x siluet lebih besar + mata/hidung/kaki/ekor +
  bayangan blob, hadap arah jalan sebenarnya, fade skala
  halus 26-30 m bukan pop-out. Preview art-preview/gerakan.png
  (gen_gerakan.js, pixel.js).

## REVISI WORLD BESAR: ELEVASI + BANGUNAN BESAR + KAMERA RENDAH (2026-12-12)
Preview: art-preview/world-revisi.png (profil elevasi, tebing+
air terjun, framing kamera 55 vs 39 derajat, peta kontur) +
art-preview/bangunan-besar.png (rumah 9x7, masjid 20x14,
kampus 28x16, denah interior multi-area), generator
gen_world_revisi.js (pixel.js), diinspeksi 2 ronde.
- KAMERA RENDAH: tinggi 21,0->13,8 m, mundur 14,5->16,8 m,
  pitch 55,4->39,4 derajat, fovy 48->43, jarak 25,5->21,7 m.
  Karakter/bangunan ~1,25x lebih besar di layar, horizon/
  langit + siluet gunung terlihat. Fokus kamera mengikuti
  elevasi tanah (halus, snap saat fast travel). Fog 34/74 ->
  30/68 m. Interior kamera pitch sama ~39,8 derajat.
- ELEVASI NYATA: heightfield per tile terkuantisasi 0,45 m
  (noise lebar/bukit/detail + punggungan ridged timur +
  mask biome + plateau + ngarai canyon + saluran sungai/
  danau + teras sawah 0,9 m + lereng pantai ke laut +
  pulau berkubah). Seed default elevasi darat -1,3..15,8 m
  rata 5,6 m, tebing 12.751 tile. Muka tebing = quad sisi
  ke tetangga lebih rendah (hidden-face), sel strata menurut
  ketinggian absolut: puncak >11 m, tebing >7, tebing
  bervegetasi >4, scree/pasir pantai/tanah teras di bawah.
- GUNUNG BISA DINAIKI: 8 puncak seed default 10,8-15,3 m,
  jalur switchback Dijkstra mengikuti kontur (hukuman slope
  berat) ke rute authored, plaza puncak + batu kuil, POI
  "Puncak Vista" di peta. Aturan jalan: beda <=2 level
  (0,9 m) jalan kaki, 3-5 level hanya lompat, >5 tebing
  memblokir. Rute authored tidak pernah >1 level/tile
  (envelope Lipschitz), bahu tanah tepi rute <=2 level.
- BANGUNAN BESAR: rumah 4-6x4-5 -> 7-10x6-8 m dinding
  3,0-3,5 m; masjid 14x10 -> 20x14 dinding 4,2-4,8 kubah
  2,8; kampus utama 21x12 -> 28x16 dinding 7,6, gedung
  lain 20-22x12-13. Pintu 1,56x2,28 m, teras berskala
  fasad, fondasi turun ke lereng. Jumlah rumah seed default
  1.320->518, luas footprint setara (~27 rb m2).
- INTERIOR LUAS MULTI-AREA: ruangan = footprint penuh,
  partisi ruang tamu/kantor barat, dapur-makan timur laut,
  kamar-belajar tenggara, celah pintu 2 tile; warung partisi
  gudang + konter; masjid aula terbuka. Penghuni di zona
  tamu/belakang konter/aula. Sirkulasi keset->tengah->
  penghuni->kamar dites flood-fill.
- MINIMAP KONTUR: darat makin terang menurut ketinggian,
  garis kontur tiap 4 level; jalan/bangunan/air warna tetap.

## Monster grinding (Codixel, 2026-12-12)
- Preview sheet 12 monster: `art-preview/monster.png` dari
  `art-preview/gen_monster.js` (pixel.js Codixel: ramp hue-shift,
  outline selektif, dither hanya strip pertemuan, rim light).
  Tanpa gambar referensi user, kemiripan persis tidak dijanjikan.
- Model voxel per jenis di `src/render3d.rs`: slime/brute kubus +
  wajah authored + tanduk; babi/hyena/serigala berkaki empat
  (moncong/telinga/ekor, taring babi, totol hyena, abu serigala);
  ular/lintah segmen bergelombang + lidah/mulut; golem/boss batu
  berlumut mata menyala; kepiting cangkang lebar + capit +
  tangkai mata; kelelawar sayap mengepak melayang; ubur kubah
  tembus cahaya + tentakel. Elite = tint emas + mahkota emas +
  skala 1,3x; bar HP di atas kepala bila terluka/elite/boss.
  Telegraph ancang (cincin oranye + busur arah), cue parry, kilat
  kena/slow tetap bahasa visual lama.

## Boss Ponggo — kuyang Gorontalo (Codixel, 2026-12-12)
- Preview `art-preview/ponggo.png` dari `gen_ponggo.js`
  (pixel.js): melayang/menukik/jeritan/enrage + skala malam.
  Dua ronde ditolak sendiri (mata bintang, untaian kisi belah
  ketupat, wajah kotak) sebelum diterima. Tanpa referensi
  user, kemiripan persis tidak dijanjikan.
- Desain hormat folklor: kepala pucat melayang, rambut hitam
  panjang belah tengah, mata amber menyala (merah enrage),
  anting emas, untaian usus sebagai pita merah bergelombang
  beruas — horor pixel terbaca, tidak gore berlebihan.
  Ramp hue-shift kulit dingin/bayangan ungu, selective
  outline ramp sendiri, rim kiri-atas.
- Voxel di render3d: kepala berlapis dagu meruncing, rambut
  sisi bergelombang, 4 pita usus segmen bergoyang, mulut
  terbuka saat windup, bar HP boss, penanda peta ungu.

## Malam gelap (2026-12-13, Codixel)
- Ramp malam hue-shift: bayangan biru-ungu sejuk, aksen
  cahaya hangat emas; band langit datar, bintang pixel,
  bulan sabit. Overlay malam 0,60 (faktor smoothstep
  17.30-19.30 naik, 04.30-07.00 turun), fog malam pendek,
  pool cahaya hangat pemain/pendamping/perahu/lampu/
  jendela/api, interior hangat. Preview: art-preview/
  malam.png (gen_malam.js), siang/senja/malam desa sama.

## Cuaca hujan/badai (2026-12-13, Codixel)
- Preview art-preview/cuaca.png (gen_cuaca.js): adegan tepi
  air sama cerah/berawan/hujan/badai. Ramp kelabu-biru
  hue-shift, band datar, awan alas datar makin rendah/
  gelap, garis hujan miring angin, cipratan tanah + riak
  air, tanah basah gelap kebiruan, kanopi condong angin,
  perahu bob/miring + ombak pecah, kilat petir.
- Di game: garis hujan 2D deterministik cap 240 sesudah
  tint malam sebelum label/HUD, cincin cipratan pipih per
  tile (4 quad, sub-cap cipratan 140 sendiri), overlay tanah
  basah alpha maks 0,17, flash petir maks 0,34.

## Pedang: combo tier + buff (2026-12-13, Codixel)
- Preview art-preview/pedang.png (gen_pedang.js): 9 langkah
  combo + ikon Tameng/Anti-Sihir. Busur slash tebal warna
  tier + inti putih + ghost arc gelap + partikel ujung;
  warna naik cyan -> hijau bayu -> kuning silang -> hijau
  putaran -> ungu bintang -> biru danau -> emas fajar.
- Di game (render3d): 4 ghost arc voxel, bentuk khas per
  langkah (silang X busur cermin, putaran cincin penuh,
  jatuhan garis vertikal, gelombang cincin tanah rendah,
  mahkota cincin tanah+kepala emas), pose katana mengikuti
  arah/lebar/tinggi ayun tabel combo, aura buff cincin
  pinggang cyan (Tameng) / kepala ungu (Anti-Sihir).

## Tombak: combo tier + Terjang/Rage (2026-12-13, Codixel)
- Preview lokal art-preview/tombak.png (di-generate gen_tombak.js; PNG tidak ikut repo): 9 langkah
  combo tusuk + Terjang + Rage. Garis tusuk warna tier +
  inti putih + garis tepi selebar hitbox, poros kayu dan
  mata daun tetap terbaca di atas efek.
- Di game (render3d): pose poros per langkah (balik
  diagonal, silang, putaran penuh, jatuhan dari atas, arus
  rendah, naga bertanduk emas), bentuk khas (angin ganda,
  X, cincin putaran, balok vertikal, busur tanah, kepala
  naga), aura Rage cincin api + lidah api mengelilingi
  badan, garis ujung tombak Terjang sepanjang kapsul.

## Platform + hierarki jalan (2026-12-13, Codixel)
- Preview art-preview/platform-jalan.png (gen_platform_jalan.js):
  sebelum/sesudah pesisir-air, daratan tinggi lereng/tebing,
  hierarki jalan berskala orang 0,6x1,7 m + rumah 8 m.
- Audit transek 5 seed (miss dihitung 0, lantai p10 + cap flare
  p99 dites; angka = p10/p50/p90/maks footprint, visual tanah =
  footprint-0,6 konektor/utama, -0,4 gang): spine aspal
  3,9/4,1/4,7/5,1 m > sekunder 3,2/3,2/3,2/4,2 > konektor
  tanah 2,8/3,1/4,1/4,1 (visual median 2,5) = utama desa
  3,1/3,1/4,1/7,6 (maks = transek menyeberang persimpangan
  konektor) > gang 2,1/2,1/3,1/5,2 (visual median 1,7).
  Footprint tile bulat tidak konstan untuk semua offset walker;
  yang dijanjikan lantai p10, bukan lebar persis. Aspal bergaris
  tepi pucat + satu marka tengah dash 2 nyala 2 mati (blob
  lebar >=6 dan junction tanpa marka menyilang); tanah satu
  strip aus di garis tengah, digelapkan di pasir/savana. Tanah
  tidak menimpa aspal/plaza; alun-alun desa menimpa strip
  konektor yang membelahnya.
- Bahasa platform: band hipsometrik elevasi dari tabel tunggal
  pcg::elev_band (rendah hangat -> tengah netral -> tinggi
  sejuk -> gunung biru-abu -> puncak pucat, hue bergeser) di
  tanah + minimap (level tile terpilih piksel, kontur 1 px
  hanya sisi lebih tinggi yang menyeberang kelipatan 4 level,
  tanpa gerbang level: batas 3/4 dataran rendah juga bergaris;
  kontur level <8 terukur hanya 1,2-2,3% piksel layak di
  5 seed, bukan noise berlebihan).
  Kelas muka per pasangan tile (bukan persis aturan gerak kotak
  kaki; drop di-ceil dari permukaan nyata, air darat dasar+0,32
  tidak menggeser kelas): lereng 3-5 level scree terang hangat
  termasuk jatuh ke air, tebing >5 strata gelap + lis pucat di
  bibir (termasuk jatuh ke air), teras <=2 tanah. Aspal yang
  run tegak lurusnya berakhir air dua sisi (run ≤8 tile) = dek
  jembatan kayu (lebar berapa pun; run 9+ ruas darat biasa),
  lampu aspal satu sisi mengikuti sumbu dominan kontinuitas
  (EW>=NS: utara, fase tx kelipatan 24; selain itu: barat,
  fase ty kelipatan 24) irama ~24 m termasuk diagonal NE
  (jarak antar lampu 10-32 m dites sintetis + spine nyata),
  tiang gang/plaza/aspal/dermaga/jembatan tepat di posisi
  pijar malam (lamp_pos tunggal), perahu ambient hanya di air
  3x3 penuh supaya lambung tidak menembus dermaga/pulau.
  Air laut 4 pita jarak ke darat alami (BFS cap 55 m, tepi
  pulau dangkal, sisi dermaga/jembatan tidak dangkal palsu) +
  buih hanya sisi darat alami; air darat tepi terang. Semua
  dibakar ke mesh chunk/minimap, tanpa alokasi per frame.

## Karakter & NPC Khas Gorontalo + Upgrade Pedang Dark Souls (2026-12-16)
- **Karakter & NPC Gorontalo** (`art-preview/karakter-gorontalo.png`, `src/atlas.rs`, `src/sprites.rs`, `src/render3d.rs`):
  - Palet Tilabataila 4 warna (*hulawa* kuning-emas, *yidu* hijau, *moyitomo* ungu-indigo, *delomo* merah tua) + 3 sel kain baru (`TX_KARAWO`, `TX_UPPIA`, `TX_SARUNG`, total `88` sel di atlas `8×11`).
  - Hero: **Muse Hulontalo** (Takowa, Paluwala, Alumbu) dan **Hana Bili'u** (mahkota Bili'u + bunga Mela, Selendang Sampir, rok lipit emas); nama panggilan akrab tetap.
  - Hub & warga: **Kakek Gen** (`Upia Karanji` berlis emas), **Ibu Sari** (Kerudung berlis Karawo tanpa menutup `TX_FACE_F`), **Pak Bimo** (anyaman nipa lebar + pita Tilabataila), petani/pedagang/guru/nelayan/lansia mengenakan kerudung/upia/sarung; Penjaga Masjid tetap peci hitam-emas (`hat = 1`).
- **Pedang Dark Souls Tier 0..3 & Skill** (`art-preview/pedang-darksouls.png`, `src/combat.rs`, `src/render3d.rs`, `src/main.rs`):
  - **Model Tier (`weapon == 0`)**: Greatsword Souls (`0.96 + tier * 0.06` m) dengan gagang obsidian, pommel runcing, crossguard bersayap ganda (Tier 2+), fuller tengah, rune `TX_GEM`, serta nyala bara Cinder (`TX_FLAME`/`TX_EMBER`, Tier 2/3 & buff aktif); tangan kiri memakai Kite/Heater Shield runcing (`TX_SHIELD`) + emblem & paku per tier.
  - **Skill & VFX**: `Tameng` (*Perseverance*): buff fisik -50% + gelombang kejut tolak radius `96` + cincin/rune mengorbit; `Anti-Sihir` (*Darkmoon Vow*): buff sihir -60% + hapus proyektil musuh radius `116` + bonus damage bilah `+1` + kabut violet; `Tusuk` (*Piercing Fang*): lunge `185` + cincin kejut spiral + ember koridor; Finisher & Parry Riposte: busur Cinder 3 lapis, retak tanah slam, FOV kick, serta semburan riposte emas.
- **Tombak Dragonslayer Tier 0..3 & Skill** (`art-preview/tombak-darksouls.png`, `src/combat.rs`, `src/render3d.rs`, `src/main.rs`):
  - **Model Tier (`weapon == 1`)**: Tombak Dragonslayer bertumbuh dengan poros obsidian mulai Tier 2, counterweight butt-spike, mata daun lebar + sayap berkait ganda (`tier >= 2`), rumbai crimson perang, cincin & rune `TX_GEM`, serta kilau bara/petir (`TX_FLAME`/`TX_EMBER` pada `tier >= 2` atau `Rage` aktif). Tangan kiri memakai `draw_kite_shield` terpadu.
  - **Skill & VFX**: `Terjang` (*Dragonslayer Charge*): dash kapsul dengan stagger (`hit_enemy(..., true)`), cincin kejut lintasan ganda, ember spiral, + trauma & FOV kick; `Rage` (*Warcry*): raungan radius `104` (stagger + knockback monster & bandit `state >= 5`), aura terpadu `draw_rage_aura` di luar/interior, + partikel warcry merah-emas; *Finisher Naga Petir* & *Counter Riposte*: cincin petir emas, semburan tembus `FX_SPARK`, trauma terukur `<= 0.30`, dan FOV kick `<= 3.0°`.

## Remake rumah identitas desa (2026-12-17)
Preview `art-preview/remake-rumah-preview.png` (skematik, generator
`gen_remake_rumah.py`): enam identitas desa (nelayan panggung
biru/teal, petani krem/genting/rumbia, hutan papan/cokelat,
gunung bata/biru + lis salju bubungan, pasar putih/merah,
kampus biru/teal) lewat `house_style(vk, variant)` murni.
Geometri: pondasi dua undak, rangka fasad balok+tiang, kusen
pintu aksen desa + lentera + tanah aus ke jalan, bingkai/
ambang/kotak bunga jendela, dek+pagar+lentera teras, fascia
atap dua sisi, ventilasi gable dua ujung, tiang tenda warung.
Interior: wainscot papan, balok langit-langit, permadani
Karawo, lentera sudut. Collision/interior/lantai dua/quest/
shop tidak berubah; chunk rumah dites tanpa quad terbuang.

## Tekstur per Grafis 16/32/64 (2026-12-17)
Grafis Rendah/Sedang/Tinggi = tekstur dunia 16/32/64 per sel
(`tex_res`, `build_atlas_bytes_res`): 16 authored apa adanya,
32 detail menengah, 64 detail penuh dari aturan bahan yang
sama pada skala resolusi (rim+guratan diskalakan, nearest,
bukan upscale blur). Ganti Grafis langsung reload atlas
(tanpa restart, save tidak berubah); HUD smooth native tidak
ikut turun. Memori atlas publik 90.112 / 360.448 / 1.441.792 B.
Preview skematik `art-preview/tekstur-resolusi-preview.png`.
