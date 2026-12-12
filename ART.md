# Muse N One — Art Direction Brief (v0.5.0)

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

## Biome
- Dunia PCG 1000×1000 tile (1 tile = 1 m, 1:2) meniru pola sekitar Kampus 4 UNG: padang rumput,
  hutan, ladang/sawah selatan + irigasi, sungai, bukit/puncak berkabut dan
  Gunung Kuil di timur. Tile permukaan selalu berdetail (fringe, bintik,
  batu), tidak ada kotak polos.

## Yang sengaja tidak dilakukan
- Bukan model karakter low-poly/skeletal: karakter tetap billboard pixel
  (identitas samurai/miko), dunia yang 3D voxel.
- Tidak ada shadow map/orbit kamera bebas: bayangan blob + arsiran sisi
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
  dibagi 255 (bug dunia putih HP 2026-12-12, dites).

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
