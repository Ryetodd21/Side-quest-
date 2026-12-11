# Muse N One — Art Direction Brief

Acuan: RPG pixel klasik Final Fantasy I–VI, open world 2D TAMPAK ATAS (top-down,
jalan atas/bawah/kiri/kanan — bukan platformer), dibuat sebagai pixel modern
terarah baik dengan sentuhan semi-3D gaya HD-2D sebisa macroquad 2D. Semua digambar dengan
kode (rect/line/ellipse), tanpa aset gambar eksternal, tanpa dependency baru.
Panduan: skill `gamedev-create-game-assets` (+ art-direction, raster-pipeline)
dan `gamedev-game-feel`.

## Kerangka teknis (terkunci)
- Tile dunia 32 unit; pandangan 800×576 unit, diskala integer-ish ke layar landscape.
- Dua karakter chibi ±50 unit tinggi, jangkar di tengah kaki (bottom-center):
  Muse si samurai (topknot, hachimaki, kimono biru, katana) dan Hana si miko
  (rambut panjang, pita merah, atasan putih, hakama merah, tongkat). Bisa
  berganti dimainkan; yang tidak aktif mengikuti di belakang (party ala FF).
- Rumah desa 96 unit lebar (3 tile), dinding 64, atap sampai ±112.
- NPC ±30 unit. Slime ±30×22. Semua entitas punya bayangan elips lembut di tanah.
- Urutan gambar entitas berdasarkan y kaki (y-sort) supaya terasa berdimensi.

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
- Padang rumput: hijau jenuh, bunga, rumput bergoyang. Hutan: hijau gelap,
  jamur, pohon rimbun. Gurun: pasir bergelombang, kaktus, semak kering.
  Salju: putih-biru berkilau, pinus bersalju. Tile permukaan selalu berdetail
  (fringe, bintik, batu), tidak ada kotak polos.

## Yang sengaja tidak dilakukan tahap ini
- Bukan 3D sungguhan (macroquad 2D); semi-3D hanya lewat parallax, y-sort,
  bayangan, dan overlay cahaya.
- Kontrol joystick: logikanya sudah masuk dari fase 2 yang dihentikan;
  tahap ini hanya melengkapi gambarnya supaya game utuh. Penyempurnaan
  kontrol menunggu feedback user berikutnya.

## Fase 3 (2026-12-11 malam)
- Sprite Muse/Hana diperdetail tanpa mengubah siluet/jangkar: iris mata berwarna, alis, kilau rambut, pola kimono, lipatan hakama + lis, tabi/geta, detail senjata (tsuba+hamon katana, cincin tombak, lilitan busur, lonceng tongkat). Biome ke-5 Gunung Kuil: batu lavender, lumut, kelopak sakura, pinus miring + lentera batu. Varian brute: slime ungu-merah 1,45x bertanduk.
