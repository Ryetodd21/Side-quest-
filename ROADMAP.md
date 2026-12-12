# Muse N One — Roadmap

Game pixel 2D RPG (JRPG) berbahasa Rust + macroquad, untuk Android (landscape).
Tema: perjalanan belajar kehidupan. Judul: **Muse N One** (Muse, bukan Miss).
Proyek: `~/workspace/your_files/pixel/` — APK hasil build: `~/workspace/your_files/pixel.apk`

## Visi user (2026-12-11)
- Karakter pixel 2D: jalan kanan-kiri, lompat, menggali.
- Open world luas ala Minecraft dengan banyak biome.
- Empat senjata/role: sword (slash, keberanian), spear (tusuk jauh, kesabaran & fokus),
  panah (proyektil, perencanaan), mage (bola sihir, ilmu pengetahuan).
- Efek slash yang keren, efek pixel makin bagus.
- Cerita JRPG panjang (target akhir ±2 jam) bertema belajar kehidupan, per bab.
- Alur cerita (user, 2026-12-11): pahlawan mulai di desa, masih tumbuh/belajar —
  mengambil senjata, membantu warga desa yang diserang, melawan musuh sepele dulu.
  Skill kehidupan: memasak dan memancing untuk upgrade skill. Skill menyesuaikan
  level tiap bab: bab 1 ringan, bab berikutnya dunia lebih luas dan musuh lebih
  berat, pola yang sama berlanjut.
- Ringan: Rust, satu dependency macroquad.
- Dikembangkan terus-menerus: cerita, senjata, efek, perbaikan bug.

## Status
- [x] Kode awal: gerak, lompat, gali, sprite pixel 8x8
- [x] Build APK pertama (touch controls, landscape, 4 senjata, slash, slime,
      open world + biome, bab cerita awal) — selesai 2026-12-11, 8 bab, desa +
      3 warga NPC, memasak otomatis; ~453 KB, label "Muse N One"
- [x] Desain visual top-down ala FF I-VI + sentuhan HD-2D (2026-12-11): game
      diubah jadi open world 2D tampak atas (bukan platformer), 2 karakter
      bergantian (samurai Muse + miko Hana, pengikut ala party FF), rumah desa
      detail, tile biome berdetail, senjata terlihat di tangan, brief di ART.md.
      APK ±481 KB. Menunggu user install/cek/revisi sebelum fase berikutnya.
- [ ] Bab cerita berikutnya (target: terus bertambah menuju ±2 jam)
- [x] Desa awal: rumah-rumah sederhana + warga desa (NPC) yang dibantu/diserang
- [x] Skill kehidupan: memasak + memancing, memberi upgrade (mis. pulih HP / naik damage)
- [ ] Level + skill menyesuaikan bab; musuh makin berat tiap bab/biome jauh
- [x] Biome tambahan + dekorasi khas tiap biome
- [x] Musuh variasi per biome + boss sederhana
- [ ] Efek pixel: partikel slash/hit, latar berlapis, transisi biome
- [x] Suara/musik sederhana
- [x] Simpan progres (bab, posisi, slime kalah)
- [ ] Perbaikan bug dari laporan user setelah mencoba APK

## Aturan kerja tiap iterasi
1. Baca file ini + `src/main.rs`. Pilih SATU item belum selesai yang paling
   berdampak; kerjakan seminimal mungkin (Ponytail full).
2. `cargo check` harus bersih; build ulang APK debug-signed ke
   `~/workspace/your_files/pixel.apk` (cargo-quad; toolchain di home).
3. Centang item yang selesai di file ini, catat tanggal + ringkasan 1 baris
   di bagian Log. Jangan hapus riwayat.
4. Laporkan ke user dalam bahasa Indonesia: yang berubah, yang dilewati,
   risiko. Sertakan APK terbaru sebagai lampiran bila build berhasil.
5. Berhenti mengembangkan bila user bilang stop/jangan, atau semua item
   selesai dan user puas. Jangan mengubah judul/tema tanpa persetujuan user.

## Log
- 2026-12-11: proyek dibuat; build APK pertama dimulai; roadmap + jadwal
  pengembangan berkala dibuat atas permintaan user ("berjalan otomatis
  terus menerus sampai gamenya benar-benar jadi di Android").
- 2026-12-11 malam: feedback user (kontrol susah, animasi kurang, karakter
  mirip Mario, pedang tak terlihat). Fase 2 joystick dihentikan user; skill
  gamedev dipasang. Arah baru: desain visual dulu ala FF I-VI, lalu klarifikasi
  user: open world top-down, 2 karakter bergantian, pixel modern terarah.
  Dikerjakan satu tahap: visual + top-down + 2 karakter, cek bug ponytail-review
  (4 bug diperbaiki), build APK ±481 KB. BERHENTI di sini: user install/cek/
  revisi sendiri; fase berikut hanya atas kata user, cron otomatis tetap mati.
- 2026-12-11 malam: fix pass fase 2 atas permintaan user (tanpa fase 3),
  standar skill gamedev (rpg/input/game-feel/camera/assets) + ponytail-review:
  buffer+tahan serangan, kamera eksponensial+look-ahead+snap respawn, layar
  landscape penuh tanpa pillarbox, warna biome per tile, bar HP slime benar,
  scaling musuh dibatasi target RPG, masak tak terbuang, proyektil anti
  tunneling, HUD tak tumpang tindih, respawn bersih. Tes lulus, APK dibangun
  ulang ±492 KB. Tetap berhenti: user cek/revisi, fase 3 hanya atas kata user.
- 2026-12-11 malam: user tes APK di HP fisik, semua lolos (joystick, view
  lebar, HUD). Fix tiga item yang sempat dilewati, tetap tanpa fase 3:
  hit-stop tier medium per senjata (kill 0.09 dtk, pulih waktu nyata, buffer
  ikut membeku), rebinding sentuh sesi-saja (layout kidal + ukuran tombol
  Kecil/Sedang/Besar, dua pill tengah atas; simpan permanen menunggu sistem
  simpan fase 3), cap lubang galian 512 (terjauh dari pemain dibuang).
  3 tes lulus, APK dibangun ulang ±492 KB. Fase 3 hanya atas kata user.
- 2026-12-11 malam: gerbang ponytail-review sebelum fase 3 (review seluruh
  main.rs, bukan hanya diff). Diperbaiki: kebocoran input dialog→Play
  (serangan-tahan kini digate sampai dilepas; cooldown/pose/buffer tidak
  lagi membeku melewati dialog; kedip kebal tidak tampil selama dialog),
  melee jarak nol selalu kena, animasi jalan pengikut berhenti saat
  terhalang, fase jalan di-wrap TAU (presisi sesi panjang), lubang galian
  HashMap→HashSet. Dilewati sengaja: konstanta ox=0 (diff besar, nol
  manfaat), split main() (risiko regresi), potensi overlap pill/panel
  quest di 16:9 (estimasi, HP user lolos), hitbox tombak lebih lebar dari
  arc visual (balance/feel), pathfinding slime + scaling ke barat (desain).
  0 warning Rust, 3 tes lulus, APK dibangun ulang ±492 KB. Fase 3 tetap
  hanya atas kata user; cron otomatis tetap mati.
- 2026-12-11 malam: fase 3 dibuka user dengan dua tambahan AI saja (skill
  gamedev-game-ai + rpg): (1) AI musuh FSM slime Wander->Alert (telegraph
  "!", jeda reaksi 0,35 dtk) -> Chase (flank + separation) -> Windup
  (ancang-ancang 0,38 dtk, tint oranye) -> Lunge (terjangan ke posisi
  pemain saat windup mulai, bisa dihindari, makin cepat per bab) ->
  Recover; hysteresis aggro 440/leash 760, aggro saat diserang/ditabrak,
  HP rendah hop lebih cepat. Pacing tetap: slime 2-4 hit pedang, pemain
  tahan >=5 hit kontak. (2) AI pendamping ala Atreus: posisi dukung sisi
  berlawanan musuh + mundur saat dikeroyok (tidak bisa mati), tembakan
  bantuan otomatis dmg 1 cd 1,7 dtk (Hana orb, Muse busur), tombol
  perintah "Bantu" volley 3 tembakan cd 7 dtk dengan overlay cooldown
  (di atas Senjata, ikut layout kidal + ukuran tombol), seruan peringatan
  "Di belakangmu!"/"Awas, musuh mendekat!"/HP rendah (throttle 4,5 dtk).
  Sisa fase 3 (sprite detail, memancing, simpan progres, suara, NPC
  bicara, konten baru) belum disentuh. 5 tes lulus (2 baru: FSM+hysteresis,
  targeting pendamping), 0 warning, APK ±496 KB. Menunggu user tes di HP:
  posisi tombol Bantu, rasa AI/balance. Cron tetap mati.
- 2026-12-11 malam: sisa fase 3 dikerjakan atas kata user ("lanjut yang
  dilewati", skill gamedev): (1) sprite Muse/Hana lebih detail (iris mata,
  alis, pola kimono, lipatan hakama, tabi/geta, detail senjata: tsuba+hamon,
  cincin tombak, lilitan busur, lonceng tongkat; NPC ikut detail). (2)
  Memancing di kolam desa: tombol konteks Pancing/Tarik (satu tombol dengan
  Gali/Bicara, layout terverifikasi utuh), jendela tarik 0,9 dtk, 2 ikan
  dimasak +4 HP. (3) Simpan progres std::fs ke internal storage Android
  (quad-storage ditolak: menulis relatif CWD), format teks berversi, tulis
  atomik tmp+rename+.bak, muat defensif, autosave batas bab/masak/ikan/
  pengaturan/15 dtk; Kidal+ukuran tombol kini permanen; judul "Ketuk untuk
  lanjut" bila ada progres. (4) Suara prosedural WAV disintesis di kode via
  fitur audio macroquad (quad-snd, vendor diperbarui): ayunan, kena, mati,
  masak, blip dialog, lempar/cipratan/dapat ikan, volley, terluka + loop
  ambient 8 dtk pelan; gagal audio tidak mengganggu game. (5) NPC bicara:
  Kakek Gen/Ibu Sari/Pak Bimo, prompt "!", panel FF, dialog berubah setelah
  bab 4, petunjuk memancing/memasak/brute. (6) Konten: bab 9-11 (Gunung
  Kuil -> pulang), biome ke-5 Gunung Kuil (lempeng batu, lumut, sakura,
  pinus + lentera batu), varian musuh brute bertanduk (HP+4, windup 0,55
  dtk, lambat, tahan knockback; bab>=6/gunung, 1 dari 4). Senjata tetap 4,
  tidak ada senjata ke-5. Damage kontak dibatasi 2 (pemain tahan >=5 hit).
  (7) Slime avoidance steering (probe+belok) + gerak per sumbu meluncur di
  dinding, tidak lagi tersangkut di rumah. 9 tes lulus (4 baru: save
  round-trip+korup+.bak, jendela memancing, avoidance rumah, windup brute
  + WAV valid), 0 warning Rust, APK +-635 KB (naik karena quad-snd).
  PERLU CEK HP: save bertahan setelah aplikasi ditutup penuh, suara benar
  bunyi, keterbacaan sprite baru, rasa memancing, interaksi NPC, balance
  brute/bab baru. Cron tetap mati.
- 2026-12-11 malam: ponytail-review seluruh kode fase 3 + fix sekalian
  (permintaan user). Must fix: (1) tombol konteks di frame kill pemicu bab
  bisa menimpa dialog Story dengan Talk/memancing/gali (guard state==Play
  + tidak baru mati); (2) noise SFX bias satu arah [-1,0) karena pembagi
  salah -> DC offset/thump, kini [-1,1) + tes tanda; (3) save bab 0 tanpa
  kill (ikan/bahan/pengaturan) dianggap tidak ada -> judul "mulai" dan
  intro diulang, kini keberadaan save = lanjut. Should fix: posisi save
  liar di-clamp +-2jt (tes), volley pendamping diperpanjang jangkauan 820
  + life proyektil sesuai jangkauan (orb Hana dulu mati di 684 < target
  700, volley bisa terbuang diam-diam), ketuk pill tidak lagi menggagalkan
  joystick jari lain di frame sama, save langsung saat kill/ganti
  senjata/ganti karakter (jendela hilang <15 dtk ditutup), cache label
  pill + wrap dialog (tidak alokasi per frame). Dilewati sengaja: klik
  fase ambient, konstanta ox=0, split main(), potensi overlap pill/panel
  quest 16:9 (estimasi), pendamping menembak slime Wander (feel/desain),
  auto-masak hanya saat dapat bahan/ikan baru, kontrol mouse desktop.
  9 tes lulus, 0 warning Rust, APK dibangun ulang +-640 KB, paket
  rust.pixel terverifikasi dari manifest (jalur save benar). PERLU CEK HP:
  save bertahan setelah aplikasi ditutup penuh, suara benar bunyi
  (termasuk noise ayunan/cipratan setelah fix bias), volley tombol Bantu
  mengenai musuh jauh. Cron tetap mati.
- 2026-12-12 dini hari: fokus karakter (permintaan user, skill gamedev
  game-feel/input/rpg/audio). (1) Gerakan tidak kaku: akselerasi/deselerasi
  beda laju (balik arah direm ekstra, lepas joystick meluncur berhenti
  ~0,25 dtk, analog sebanding magnitudo), hadap berputar halus, lean badan
  ke arah gerak/belok, squash-stretch pegas, goyang badan + debu kaki
  mengikuti langkah, napas idle, step-in saat menyerang + gerak melambat
  sesaat saat ayunan (tidak membeku), pendamping mengejar posisi dengan
  kecepatan halus. (2) Parry ala Clair Obscur: Expedition 33: tombol Parry
  baru (sejajar Serang, kolom ketiga; tombol lama tidak bergeser, ikut
  Kidal/ukuran; keyboard Space/L), jendela tangkis 0,22 dtk + recovery
  total 0,55 dtk (spam dihukum), pose guard + busur tangkis. Berhasil:
  damage batal, hit-stop 0,14 dtk (slow-mo), kilat + cincin emas +
  percikan, dentang logam prosedural, musuh stagger ~1,2 dtk, counter
  1,6 dtk (serangan berikutnya +2 damage, arc/jejak emas, teks COUNTER!).
  Telegraph windup oranye slime/brute adalah cue timing-nya. (3) Skill per
  senjata (tombol Skill di atas Parry, overlay cooldown, keyboard R/U,
  cooldown sendiri-sendiri 5-8 dtk): Pedang putaran tebasan melingkar
  dmg3, Tombak terjangan tusuk menembus dmg4, Panah AUTO-AIM hanya saat
  dilepas (kunci arah musuh terdekat + lead, lalu terbang lurus sempurna
  tanpa homing, dmg4 cepat + jejak cyan), Sihir ledakan cahaya melingkar
  dmg3 + membatalkan windup musuh. 12 tes lulus (3 baru: kurva gerak,
  jendela parry/counter, auto-aim lurus tanpa homing), 0 warning Rust,
  APK +-648 KB. PERLU CEK HP: rasa gerakan baru, posisi tombol
  Parry/Skill, timing parry lawan windup slime/brute, balance skill.
  Cron tetap mati.
- 2026-12-12 dini hari: penanda audio parry ala Clair Obscur (permintaan
  user, skill gamedev audio-design/game-feel). Denting logam prosedural
  (slime 1568 Hz, brute 1046,5 Hz, pitch tetap supaya hafal) berbunyi tepat
  0,32 dtk sebelum terjangan mendarat -- ETA dihitung dari fisika lunge
  sebenarnya (windup tersisa + terbang meluruh exp(-1,1t) sampai jarak 40),
  jadi ritmenya sama untuk slime/brute/bab berapa pun: dengar denting,
  tekan Parry dalam 0,10-0,32 dtk = tertangkis (jendela 0,22). Hanya untuk
  terjangan yang mengarah ke pemain (sudah menghindar = tidak berbunyi),
  di layar/dekat layar, dan invuln habis saat mendarat; beberapa musuh
  bersamaan: yang paling dekat mendarat berbunyi, throttle 0,2 dtk.
  Volume 0,8-1,0 mengikuti jarak, di atas ambient. Petunjuk Pak Bimo
  diperbarui. 13 tes lulus (1 baru: simulasi cue slime/brute/bab akhir
  lead tetap 0,32), 0 warning Rust, APK +-652 KB. PERLU CEK HP: denting
  terdengar jelas di speaker di atas ambient, ritme tekan terasa adil.
  Cron tetap mati.
- 2026-12-12 dini hari: tiga item penanda parry yang kemarin dilewati
  dikerjakan (permintaan user, skill gamedev audio-design/game-feel).
  (1) Penanda visual sinkron denting: cincin putih-emas MENYEMPIT ke
  badan musuh selama lead 0,32 dtk + "!" besar pop = tekan Parry
  SEKARANG; beda bahasa dari kedip oranye windup (ancang-ancang) dan
  cincin emas mengembang (parry berhasil). (2) Peringatan bahaya
  kontak: musuh aggro (Chase) mendekat tanpa menerjang dan damage
  kontak diprediksi kena dalam ~0,45 dtk -> ketuk rendah lembut
  466->349 Hz, timbre jelas beda dari denting logam (denting = parry
  sekarang, ketuk = menjauh); hanya kalau pemain tidak kebal dan
  jendela parry tidak terbuka; throttle per musuh 1,2 dtk + global
  0,45 dtk. (3) Variasi pitch denting acak +-3% (5 langkah pra-sintesis
  per bunyi, sekitar setengah semitone): organik tapi penanda tetap
  dikenali, jarak nada slime/brute tetap jauh, ritme 0,32 dtk tidak
  berubah. 14 tes lulus (1 baru: batas pitch/indeks varian + syarat
  peringatan kontak), 0 warning Rust, APK +-652 KB. PERLU CEK HP:
  penanda visual terbaca tanpa clutter, ketuk kontak tidak spam/
  mengganggu dan tidak tertukar denting, variasi pitch terasa pas.
  Cron tetap mati.
- 2026-12-12 dini hari: ponytail-review + auto-aim panah/sihir (laporan
  user: panah belum auto-aim, sihir harus bisa juga). Akar masalah: yang
  auto-aim baru skill panah; serangan panah biasa masih lurus arah hadap.
  Sekarang serangan biasa panah (jangkauan 620) dan sihir (560) auto-aim
  saat dilepas: kunci musuh terdekat dalam kerucut lebar depan/samping
  yang terlihat + lead gerakan, lalu terbang lurus tanpa homing; tidak
  ada target layak = arah hadap. Skill panah tetap power shot auto-aim
  720 segala arah; skill sihir tetap ledakan cahaya melingkar. Badan
  berputar ke target saat menembak. Bug review yang difix sekalian:
  (1) parry bisa dipicu slime yang tidak menerjang = counter gratis,
  kini hanya terjangan mendarat; (2) proyektil mati kena air/pagar/
  sumur/warga, kini hanya rumah/pohon yang menghalangi, dan melee/skill
  tidak lagi menembus rumah/pohon (cek garis serang); (3) cache wrap
  dialog tidak peka skala layar; (4) arc/pose ayunan skill melewati
  progres 1. Cooldown/damage/pacing tidak diubah. 15 tes lulus (1 baru:
  auto-aim panah+sihir), 0 warning Rust, APK +-652 KB. PERLU CEK HP:
  rasa auto-aim panah/sihir, balance senjata jarak jauh. Cron tetap mati.
- 2026-12-12 dini hari: fokus role samurai+pedang (permintaan user,
  skill gamedev game-feel/input/rpg/audio/assets). (1) Block tameng ala
  Dead Cells khusus Muse+pedang: TAHAN tombol Parry = tameng naik
  terlihat di lengan kiri (muka baja biru, rim emas, boss, emblem),
  damage jadi chip 1, knockback pemain kecil + musuh terpental,
  percikan + thud logam rendah (beda dari denting penanda parry),
  gerak melambat 0,45x, tidak bisa menyerang/skill saat block, lepas
  tameng setelah dipakai = recovery 0,20 dtk. KETUK tepat waktu tetap
  parry 0,22 dtk seperti semula; karakter/senjata lain hanya tap-parry.
  Tekan saat recovery parry tidak mengangkat tameng (spam dihukum).
  (2) Parry berhasil kini MELUKAI penyerang 2 damage (sekali per parry,
  percikan oranye di musuh) di semua kombinasi; bonus counter turun
  +2 -> +1 supaya total burst tidak mengtrivialkan pacing 2-4 hit.
  (3) Combo pedang hack-and-slash ala Dead Cells: 3 tebasan berantai
  horizontal -> backhand terbalik -> overhead finisher (dmg 2/2/3,
  jangkauan 62/66/78, cooldown 0,27/0,25/0,44 = chaining makin cepat,
  finisher knockback + hit-stop + trauma lebih besar), jejak bilah
  ghost 3 lapis, step-in per tebasan, katana terlihat sepanjang
  ayunan; tahan Serang mengalir lewat combo, jeda >0,55 dtk/ganti
  senjata/karakter/skill = reset. Petunjuk Kakek Gen + Pak Bimo
  diperbarui. Tanpa stamina/skill-tree, tanpa tombol baru, HUD/Kidal/
  ukuran tombol utuh. 16 tes lulus (1 baru: block hanya samurai+pedang,
  chip, combo berurutan/reset), 0 warning Rust, APK +-652 KB.
  PERLU CEK HP: rasa tahan-block vs ketuk-parry di jempol, ritme combo,
  balance parry-damage+counter. Cron tetap mati.
- 2026-12-12 dini hari: kerjakan yang dilewati (permintaan user, skill
  gamedev game-feel/rpg/input/ui/audio). (1) STAMINA untuk block: bar ST
  cyan di bawah bar HP (panel HUD sama), 100 penuh, hantaman ter-block
  menguras 25 (slime) / 50 (brute) = tahan 4 slime atau 2 brute; menahan
  guard tidak menguras, parry ketuk gratis stamina; regen 40/dtk setelah
  jeda 0,8 dtk dan hanya saat tidak block. Stamina habis saat block =
  GUARD BREAK: hantaman pemecah tetap chip, lalu guard jatuh, stagger
  rentan 0,9 dtk (gerak 0,3x, tidak bisa serang/skill/parry/block,
  bintang pusing + bunyi retak + banner), stamina terisi penuh selama
  stagger. Transien, tanpa field save baru. (2) BLOCK BERARAH: hanya
  serangan dari kerucut depan +-100 derajat yang tertahan (busur guard
  baja-emas selebar kerucut saat block); dari belakang lolos full damage
  feedback luka biasa. Saat block joystick memutar hadap perlahan
  (cap 3 rad/dtk) menghadapi ancaman; peringatan pendamping kini penting
  mekanik. Parry sengaja TIDAK berarah (skill timing denting vs posisi).
  (3) BLOCK SEMUA KARAKTER/SENJATA: tahan Parry kini guard untuk Hana dan
  Muse tombak/panah/sihir juga (chip 1, lambat, recovery, stamina, arah
  sama); visual per senjata: Muse+pedang tameng, tombak gagang melintang
  diagonal, busur terangkat + lengkung penghalang, sihir/Hana gelembung
  cahaya berdenyut; senjata tetap terlihat di tangan. Petunjuk Pak Bimo
  diperbarui. Pacing utuh (slime 2-4 hit, pemain tahan >=5 hit tanpa
  block). 16 tes lulus (tes block diperbarui: kurasan/regen/guard-break,
  kerucut depan vs belakang, cap putar hadap), 0 warning Rust, APK
  +-652 KB. PERLU CEK HP: bar stamina terbaca, rasa block berarah +
  putar hadap saat block, guard break terasa adil/tidak frustrasi.
  Cron tetap mati.
- 2026-12-12 dini hari: ponytail-review seluruh kode (3.624 baris) +
  fix bug. MUST: (1) hadap bisa nol saat balik arah persis 180 derajat
  pada dt tertentu -> block_covers menahan segala arah; turn_toward/
  turn_capped kini tidak pernah mengembalikan vektor nol. (2) ganti
  senjata/karakter membersihkan block_armed (sisa era block khusus
  Muse+pedang) -> guard jatuh dan macet di bawah selama tombol Parry
  masih ditahan; kini guard tetap naik. (3) denting penanda parry yang
  terlambat oleh throttle antar-musuh bisa berbunyi sesudah serangan
  mendarat/melewati pemain; kini ada lantai eta 0,10 dtk + syarat musuh
  masih mendekat, dan cincin penanda menyempit selama sisa eta
  sebenarnya. SHOULD: pendamping kini hanya menarget musuh yang
  terlihat (tidak menembak dinding rumah / volley terbuang ke tembok,
  gerbang perintah Bantu juga cek garis tembak); proyektil cek segmen
  dinding (tidak menembus sudut rumah di FPS rendah); jempol bergeser
  masuk ke tombol Parry kini terhitung menekan (tepi naik, anti bocor
  dialog); stagger guard break tidak bisa kabur lewat tombol konteks
  (Bicara/Pancing/Gali terkunci); pose guard tidak lagi tergambar
  selama dialog. Warning tes lama dibersihkan. Beban diasumsikan: satu
  pemain, satu HP, sesi panjang, dunia tak terbatas. 16 tes lulus
  (asersi baru: hadap tidak pernah nol, lantai cue), 0 warning Rust,
  APK +-652 KB label Muse N One landscape arm64. PERLU CEK HP: geser
  jempol ke Parry terasa benar, guard tetap naik saat ganti senjata/
  karakter sambil menahan Parry, denting tidak pernah terlambat.
  Cron tetap mati.
- 2026-12-12 dini hari: fix yang sengaja dilewati (permintaan user,
  skill gamedev router->audio/ai/input). (1) REFACTOR behavior-preserving:
  main.rs 3.691 baris satu file -> modul content (cerita) / combat
  (aturan tempur murni) / world (tile+memancing) / save / audio
  (sintesis) / draw (gambar+layout) / tests; main.rs kini loop saja
  (~1.950 baris). Kode dipindah verbatim (hanya pub(crate) + header),
  draw_title + button_layout diekstrak dari loop, konstanta mati ox=0
  (~40 pemakaian) dihapus. 16 tes lama lulus tanpa diubah; tes layout
  membuktikan posisi tombol = rumus lama + cermin kidal. Sisa: update+
  render Play masih satu fungsi loop (memecahnya butuh struct Game,
  risiko regresi; ditunda). (2) Pendamping tidak memulai pertarungan:
  tembakan otomatis hanya musuh terlibat (Alert/Chase/Windup/Lunge/
  Recover, bukan Wander); volley Bantu perintah pemain tetap bebas
  menarget musuh terlihat terdekat. (3) Klik ambient hilang: fase pad
  diintegrasikan + frekuensi digeser halus antar-akor, fase petikan
  mulai nol tiap langkah; tes kontinuitas sampel termasuk sambungan
  loop. (4) Buffer Skill 0,35 dtk (pola atk_buf): tekan Skill saat
  block menyala begitu guard+recovery (0,20 dtk) selesai, tidak
  menyala saat guard naik, tidak basi kalau block ditahan lama, reset
  saat ganti senjata/karakter. 20 tes lulus (4 baru), 0 warning Rust,
  APK +-653 KB label Muse N One landscape arm64. PERLU CEK HP: rasa
  pendamping tidak menembak slime santai, klik ambient benar hilang di
  speaker, buffer Skill terasa pas, tidak ada rasa/layout berubah
  akibat refactor. Cron tetap mati.
- 2026-12-12 dini hari: dua sisa refactor/pendamping dikerjakan (skill
  gamedev router->game-ai + Ponytail). (1) REFACTOR behavior-preserving:
  loop Play ~1.900 baris puluhan variabel lepas -> struct Game (field
  dikelompokkan per sistem: dunia/pemain/cerita/musuh/tempur/pendamping/
  parry-block-combo/pengaturan-audio-cache, tanpa sub-struct/ECS) +
  struct Frame (input/layout per frame) + sistem begin_frame (input+timer,
  urutan lama) -> update -> draw terpisah; main() tinggal new+loop frame.
  Kode dipindah verbatim (hanya prefix self./fr.), save_now macro ->
  method, nearest_slime mati dihapus beserta tesnya. (2) Posisi dukung
  pendamping hanya relatif musuh terlibat (companion_stance_target):
  slime Wander santai tidak lagi membuat pendamping stance/menghadap
  tempur, ia mengikuti pemain seperti eksplorasi; volley Bantu + seruan
  tidak berubah. 20 tes lulus (19 lama relevan + 1 baru stance; 1 tes
  nearest_slime dihapus bersama fungsi mati), 0 warning Rust, APK
  +-653 KB label Muse N One landscape arm64. PERLU CEK HP: rasa/layout
  identik akibat refactor (kritis), pendamping santai di dekat slime
  Wander. Cron tetap mati.
- 2026-12-12 dini hari: item dilewati terakhir dikerjakan (skill
  gamedev router, tidak ada skill arsitektur khusus Rust/macroquad +
  Ponytail). REFACTOR behavior-preserving: field flat struct Game
  dipecah jadi sub-struct per sistem mengikuti pengelompokan yang
  sudah ada -- World (galian/urutan gambar), Player (hero/gerak/
  kamera/joystick), Progress (cerita/HP/bahan/memancing/NPC),
  Entities (slime/proyektil/partikel/cincin/spawn), Combat (cooldown/
  buffer/banner/trauma/hit-stop/cue), Companion (tembakan/volley/
  seruan), Guard (parry/block/stamina/combo/skill), Settings
  (kidal/ukuran tombol/audio/cache teks); Game mengomposisi
  kedelapannya. Tanpa ECS/framework/registry -- kepemilikan state
  saja. 1.022 akses self.field diganti mekanis jadi self.grup.field;
  bukti: sesudah prefix grup dilepas, diff vs sebelum hanya definisi
  struct + konstruktor + komentar (nol logika/angka berubah). 20 tes
  lulus tanpa diubah (termasuk tes layout tombol + cermin kidal),
  0 warning, APK +-653 KB label Muse N One landscape arm64. Belum
  di-push ke GitHub. PERLU CEK HP: rasa/layout identik akibat
  refactor (kritis). Cron tetap mati.
- 2026-12-12 dini hari: ECS dipasang atas kata user ("Pasang ecs"),
  skill gamedev router->game-ai + Ponytail. ECS minimal hand-rolled
  src/ecs.rs (143 baris, TANPA crate bevy_ecs/hecs/legion -- build
  vendored/offline, entitas kecil): Entity id monoton tidak dipakai
  ulang, Storage<T> kolom bertipe (insert/get/get_mut/remove/clear/
  iter query/retain, urutan spawn dipertahankan saat despawn),
  World { slimes, projs, particles, rings } + spawn_*/despawn/is_alive,
  sistem lifetime particle_system/ring_system. Entitas dinamis migrasi
  dari Vec Entities ke ECS World: slime/brute, proyektil, partikel,
  cincin efek (tuple jadi struct Ring); sistem AI musuh + proyektil
  mengiterasi query storage di update(), render y-sort urutan sama
  persis. Hero/pendamping tetap singleton (logika bespoke), aturan
  murni combat.rs tetap menerima &[Slime] dari storage.data().
  Komponen = struct per archetype, belum dipecah per field (shortcut
  tercatat di ecs.rs). Behavior-preserving: nol angka/urutan update/
  layout berubah; 20 tes lama lulus tanpa diubah + 2 tes ECS baru
  (spawn/despawn/komponen, query urutan + despawn tertunda) = 22 tes,
  0 warning, APK +-653 KB label Muse N One landscape arm64. Belum
  di-push ke GitHub. PERLU CEK HP: rasa/layout identik akibat ECS
  (kritis), performa tempur ramai. Cron tetap mati.
- 2026-12-12 dini hari: komponen ECS dipecah per field atas kata user
  ("Lanjukan kerjaan yang di lewati"), skill gamedev game-ai +
  Ponytail. Struct per archetype (Slime/Proj/Particle/Ring) dihapus;
  komponen sejati per storage: bersama Position/Velocity (slime/proj/
  partikel), Life countdown (proj/partikel), Tint (partikel/ring),
  Age countup (ring, aritmetika render persis sama); slime Health,
  Ai (FSM+timer), Brute, Feedback (flash/cue/warn); proj Shot
  (dmg/magic/ally/power). Query join antar-storage per Entity:
  join2/join3 (baca, iterator, driver urut spawn, entitas tanpa
  komponen pasangan dilewati) + join3_mut (callback, dipakai
  particle_system); sistem AI/proyektil/skill/melee = loop indeks
  driver Ai/Shot + join get/get_mut per Entity dengan salinan lokal
  komponen (spawn partikel di tengah iterasi aman, write-back di
  akhir). Fungsi murni combat.rs (companion_target/stance, auto-aim)
  kini menerima iterator query (pos,state)/(pos,vel), indeks hasil
  berarti sama. Despawn melepas semua komponen; kematian/cull/
  proyektil habis = kumpulkan Entity lalu despawn (urutan selamat
  dipertahankan). Komentar shortcut: di ecs.rs dihapus. Behavior-
  preserving: nol angka/urutan update/iterasi/layout berubah, RNG
  spawn sama urutannya; 22 tes lama lulus (tes targeting/ECS
  disesuaikan API-nya, asersi sama) + 1 tes join multi-komponen
  baru = 23 tes, 0 warning, APK +-656 KB label Muse N One
  landscape arm64. Belum di-push ke GitHub. PERLU CEK HP:
  rasa/layout identik akibat pemecahan komponen (kritis), performa
  tempur ramai. Cron tetap mati.
- 2026-12-12 dini hari: overhaul animasi karakter gaya Dead Cells atas
  kata user (gerakan skill/menyerang/berjalan masih kaku), skill gamedev
  create-game-assets + game-feel + Ponytail. draw_hero ditulis ulang
  sebagai pose system prosedural: kurva ayunan swing_curve (ancang
  mundur -> tebas overshoot -> settle, envelope blend ke idle tanpa
  snap), siklus jalan dua segmen (paha+betis+lutut, angkat kaki
  melengkung, lengan berlawanan + siku, torso twist + hip shift +
  kepala lag/counter-bob), secondary motion pegas sway (rambut Hana,
  hem hakama bergelombang, hachimaki, pita, topknot), blend amplitudo
  jalan + cermin hadap terhaluskan (start/stop/belok tidak snap),
  debu kaki sinkron footfall fase jalan. Serangan per senjata: katana
  combo 3 hit smear+ghost bilah+stance, tombak ancang-tarik/tusuk
  overshoot/gagang melentur, busur tarik tali->lepas snap->getar tali
  (panah hanya saat membidik), tongkat angkat-kumpul->hentak. Skill
  berpose khas (timer visual skill_t): pedang spin 360 + smear cincin,
  tombak terjangan condong + garis kecepatan, panah crouch bidik dalam
  + recoil + panah bercahaya, sihir kumpul cincin menyusut -> mekar
  terangkat. Pendamping ikut pose busur/tongkat + impuls sway.
  Murni animasi: nol angka gameplay/timing/hitbox berubah (momen kena
  tetap di trigger, smear menyeberang paruh pertama ayunan), busur
  slash disinkronkan ke swing_curve. 23 tes lama lulus tanpa diubah +
  1 tes kurva animasi baru = 24 tes, 0 warning, APK +-669 KB label
  Muse N One landscape arm64. Belum di-push ke GitHub. PERLU CEK HP:
  keterbacaan pose di ukuran nyata, squash/overshoot pas atau
  berlebihan, rasa sinkron animasi vs momen kena. Cron tetap mati.
- 2026-12-12 dini hari: dua item animasi yang dilewati dikerjakan atas
  kata user (skill gamedev create-game-assets + game-feel + Ponytail):
  (1) pose hurt khusus: flinch berarah menjauhi penyerang (recoil lean
  + kepala tersentak + lengan terlempar + stance melebar + mata
  terpejam/mulut terbuka + katana terkulai), envelope hurt_curve
  snap-in lalu meluruh ease-out ke idle tanpa snap, dilemahkan saat
  serangan/skill supaya tidak melawan pose; skala per keparahan: chip
  block jolt kecil lengan tameng, kena penuh amp 1.0 (damage 2: 1.25)
  + impuls sway, guard break flinch + pose reel terhuyung (badan
  merendah, lengan terkulai, kepala goyah) seirama bintang pusing,
  mati = pose bangkit merendah di desa selama invuln respawn (timing
  respawn tidak berubah), pendamping flinch kecil saat dikeroyok
  mundur. Murni visual, tidak mengunci input. (2) animasi NPC warga:
  napas + goyang badan + kedip berkala beda fase (npc_blink) + lirik
  (menghadap pemain bila dekat, melirik keliling bila jauh) + ujung
  kimono/rambut secondary motion; idle khas: Kakek Gen membungkuk +
  tongkat ketuk tanah berkala + janggut bergoyang, Ibu Sari bergoyang
  mengayun + keranjang + sesekali angkat lengan baju + sanggul
  memantul tertinggal, Pak Bimo tangan di pinggang + ketuk kaki +
  pindah berat + topi jerami miring; saat bicara: angguk + mulut
  membuka-menutup + gestur tangan kanan. Nol angka gameplay/timing/
  dialog/posisi NPC berubah. 24 tes lama lulus tanpa diubah + 1 tes
  kurva hurt/kedip NPC baru = 25 tes, 0 warning, APK +-669 KB label
  Muse N One landscape arm64. Belum di-push ke GitHub. PERLU CEK HP:
  keterbacaan pose hurt, flinch tidak terasa mengunci input, gerak
  NPC tidak mengganggu. Cron tetap mati.
- 2026-12-12 pagi: remake karakter + dash/dodge atas kata user (skill
  gamedev create-game-assets + game-feel + Ponytail). Muse/Hana digambar
  ulang prosedural: skala visual +6% (jangkar/hitbox tetap), palet tiga
  nilai + outline tinta + cahaya kiri-atas, wajah meruncing/telinga/leher,
  poni & rambut berlapis, mata almond iris/highlight/bulu mata, kedip +
  ekspresi fokus/usaha/hurt, bahu lebar pinggang ramping, kerah ganda,
  pola seigaiha/sakura, obi simpul+ekor, hakama berlipit panel depan,
  sleeve meruncing + balutan lengan Muse, tabi/geta bergigi, senjata
  diperdetail (katana meruncing/hamon/tsuba/lilitan, tombak mata daun/
  rumbai, busur beroutline/lilitan grip, tongkat cincin/lonceng/streamer/
  orb faset). NPC sentuhan murah sekeluarga (bayangan sisi, kerah, simpul
  obi, outline kepala). Dash/dodge: tombol Dash di atas Skill tanpa
  menggeser tombol lama (Kidal + ukuran tombol ikut, keyboard Shift/I),
  arah joystick atau hadap, 0,22 dtk, i-frame 0,18 dtk inti dash,
  cooldown 1,20 dtk overlay tombol, TANPA stamina (stamina tetap identitas
  block), buffer 0,15 dtk, membatalkan recovery serangan/skill, tidak bisa
  saat block ditahan/guard-break stagger, menembus musuh saat i-frame tapi
  rumah/pohon/dunia tetap menghentikan (substep anti-tunneling, slide
  dinding), parry tetap berhadiah damage+counter dan tidak bisa dipicu
  selama i-frame dash, pendamping tidak dash. Animasi dash: pose condong,
  lengan/kaki tersapu, rambut/kain/pita tertinggal, afterimage siluet
  khas karakter 0,24 dtk, semburan debu, whoosh prosedural baru, kamera
  look-ahead dibatasi. Petunjuk Pak Bimo menyebut Dash. Angka lama
  (damage/cooldown senjata/parry/skill/save) tidak berubah. 25 tes lama
  lulus (layout diperluas 8 tombol) + 1 tes dash baru = 26 tes, 0 warning
  Rust (7 warning deprecation Java toolchain lama), APK 709.147 byte
  label Muse N One landscape arm64. Belum di-push ke GitHub. PERLU CEK HP:
  gaya remake subjektif + keterbacaan ukuran nyata, posisi tombol Dash,
  rasa timing i-frame/cooldown, kejelasan afterimage, whoosh terdengar.
  Cron tetap mati.
- 2026-12-12 pagi: tiga item yang dilewati dikerjakan atas kata user
  (skill gamedev create-game-assets + game-feel + game-ai + Ponytail):
  (1) pixel-data character art: Muse/Hana pindah dari gambar prosedural
  ke peta piksel palette-mapped sebagai data di src/sprites.rs (48 frame:
  hero 48x64 depan/belakang x idle/jalan2/ancang/tebas/skill/guard/
  hurt/dash + NPC 40x56 x idle/kedip/bicara/gestur), didekode sekali
  saat startup jadi atlas texture nearest-neighbor; preview sheet
  dirender dan diinspeksi visual sebelum integrasi (siluet/wajah terbaca
  di ukuran HP). Senjata/smear/afterimage/efek tetap prosedural di atas
  sprite supaya pose tempur cair; transform bob/lean/squash/sway/recoil
  pose system lama dipertahankan. (2) dash pendamping: dash mengejar
  saat pemain dash menjauh/ketinggalan dan menghindar saat dikeroyok,
  arah ke target gerak saat ini, tabrakan dunia via dash_step (tidak
  menembus rumah/pohon; teleport >340 tetap backstop), cooldown 1,60
  dtk, afterimage warna karakter + pose dash + whoosh volume rendah;
  tanpa i-frame/hadiah untuk pemain, targeting/stance/volley/seruan
  tidak berubah. (3) remake NPC penuh: Kakek Gen/Ibu Sari/Pak Bimo
  kualitas hero (proporsi, shading tiga nilai, outline tinta, wajah/
  pakaian/prop detail: tongkat, keranjang, topi jerami) dalam pixel-data
  yang sama, bahasa idle/gestur/kedip/dialog dipertahankan. Angka
  gameplay/timing pemain tidak berubah. 26 tes lama + 1 tes dash
  pendamping = 27 tes, 0 warning. Belum di-push ke GitHub. PERLU CEK HP:
  gaya/keterbacaan pixel art di ukuran nyata, rasa dash pendamping
  (overshoot/mirroring), NPC tidak mengganggu. Cron tetap mati.
- 2026-12-12 pagi: tiga item yang dilewati dikerjakan atas kata user
  (skill gamedev game-feel + game-ai + create-game-assets + Ponytail):
  (1) partikel dash pendamping: semburan debu di awal dash + debu
  pengereman di akhir dash, bahasa sama dengan pemain (helper dash_dust
  bersama), ditint halus biru Muse / merah muda Hana. (2) steering
  rintangan dash pendamping: companion_dash_steer memilih kandidat
  belok rapat di sekitar arah target dengan probe dua titik (28+56)
  dan skor searah target, belok terhalus cap 9 rad/dtk; pendamping
  mengalir mengelilingi rumah/pagar ke target dash, tabrakan dunia
  tetap dash_step, dekat target arah dipertahankan anti-overshoot;
  dash pemain sengaja tidak di-steer. (3) senjata di afterimage dash:
  siluet senjata yang dipegang (katana/tombak/busur/tongkat, pemain +
  pendamping) digambar dalam tint afterimage di jangkar tangan pose
  dash, fade 0,24 dtk dan warna tidak berubah. Angka gameplay/timing
  pemain, cooldown/pemicu dash pendamping, dan save tidak berubah.
  27 tes lama + 1 tes steering dash pendamping = 28 tes, 0 warning
  Rust, APK 709.147 byte label Muse N One landscape arm64. Belum
  di-push ke GitHub. PERLU CEK HP: keterbacaan partikel dash
  pendamping, aliran dash pendamping mengelilingi rumah, kejelasan
  siluet senjata di afterimage. Cron tetap mati.
- 2026-12-12: rebalance mekanik senjata spek user (skill gamedev-rpg/
  game-feel/input/audio + Ponytail). Hierarki damage: Pedang = Tombak
  > Panah > Sihir(+slow). (1) Tombak serangan biasa = tusukan garis
  sempit reach 150 (bukan ayunan), damage 3, cooldown 0,62 dtk,
  gerak jauh melambat selama menusuk; skill terjangan tombak tetap 4.
  (2) Panah TAHAN Serang menarik tali (gerak melambat), lepas menembak:
  tap damage 1/kecepatan 420, tarikan >=0,35 dtk damage 2, full 0,55
  dtk kecepatan 840; auto-aim dikunci saat lepas, lurus tanpa homing;
  cooldown lepas 0,30 dtk; tahan-berulang tidak berlaku untuk panah.
  (3) Sihir orb damage 1 (di bawah panah) + slow 55% selama 2,5 dtk
  (gerak/FSM/terjangan musuh, refresh tanpa stack, tint beku + ikon *,
  ETA cue parry ikut melambat); skill sihir diganti PETIR: sambaran
  AoE radius 3 blok (96 unit) ke klaster musuh terpadat dalam 560,
  damage 3 + slow + membatalkan windup (stagger seperti ledakan lama),
  baut bergerigi + gemuruh prosedural baru, cooldown 8 dtk. Hint NPC
  diperbarui. 28 tes lama + 1 tes hierarki/tusuk/draw/slow/petir =
  29 tes, 0 warning Rust, APK 713.243 byte label Muse N One landscape
  arm64. Belum di-push ke GitHub. PERLU CEK HP: rasa tahan-lepas
  panah, kelambatan tusukan tombak, keterbacaan slow, rasa AoE petir.
  Cron tetap mati.
