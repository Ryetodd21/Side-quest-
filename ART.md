# Muse N One — Art Direction Brief

Acuan: RPG pixel klasik Final Fantasy I–VI, open world 2D TAMPAK ATAS (top-down,
jalan atas/bawah/kiri/kanan — bukan platformer), dibuat sebagai pixel modern
terarah baik dengan sentuhan semi-3D gaya HD-2D sebisa macroquad 2D. Karakter/NPC
adalah sprite pixel-data palette-mapped di `src/sprites.rs` (tanpa aset gambar
eksternal); dunia, senjata, dan efek digambar prosedural dengan kode.
Panduan: skill `gamedev-create-game-assets` (+ art-direction, raster-pipeline)
dan `gamedev-game-feel`.

## Kerangka teknis (terkunci)
- Tile dunia 32 unit; pandangan 800×576 unit, diskala integer-ish ke layar landscape.
- Dua karakter chibi ±50 unit tinggi, jangkar di tengah kaki (bottom-center):
  Muse si samurai (topknot, hachimaki, kimono biru, katana) dan Hana si miko
  (rambut panjang, pita merah, atasan putih, hakama merah, tongkat). Bisa
  berganti dimainkan; yang tidak aktif mengikuti di belakang (party ala FF).
- Rumah PCG footprint 1–3 tile (1 tile = 10 m), hub Kampus Hikari di tengah.
- NPC sprite 40×56, hero 48×64. Slime ±30×22. Semua entitas punya bayangan elips lembut di tanah.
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
- Dunia PCG 500×500 tile meniru pola sekitar Kampus 4 UNG: padang rumput,
  hutan, ladang/sawah selatan + irigasi, sungai, bukit/puncak berkabut dan
  Gunung Kuil di timur. Tile permukaan selalu berdetail (fringe, bintik,
  batu), tidak ada kotak polos.

## Yang sengaja tidak dilakukan tahap ini
- Bukan 3D sungguhan (macroquad 2D); semi-3D hanya lewat parallax, y-sort,
  bayangan, dan overlay cahaya.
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
