# Muse N One — Roadmap

## Slime + Raja Slime + Kerajaan Slime 0.6.52 (2026-12-18)
- Slime Brute kini Raja Slime (indeks 1/save tetap):
  HP tepat 2x Slime setara level, mahkota emas, boss bar.
- Skill keluarga slime: lompatan tinggi mengejar target
  terkunci (telegraph cincin mendarat, parabola, AoE
  kecil, parry/block/dash), pecah sekali jadi 2 anak
  kecil (anak tidak pecah; spawn awal maks 2, cap 4).
  Raja tambah Rage HP<=50%: visual merah/api, damage
  x1,5; pecah Raja di HP<=30% agar Rage terasa dulu.
- Kerajaan Slime: wilayah deterministik berlabel peta,
  istana/tahta gel, 2 kolam gel, gerbang + jalan masuk,
  Raja + 2 penjaga, peti 80 koin + 6 bahan + 2 inti.
  Angka cooldown/AoE/reward pilihan agent, gate HP belum.

## Cahaya pijar sumber + halo glow 0.6.34 (2026-12-18)
- Bukti screenshot HP fajar 05:26 Rendah FPS33: cahaya
  hanya pool di daratan, lentera/lampu/jendela tidak
  berpijar. Akar: warna vertex u8 meng-clamp semua tint
  HDR 1,45-2,55 jadi 1,0 sebelum shader, jadi inti
  sumber tidak pernah lebih terang dari permukaan.
- Fix: warna vertex/instance f32 HDR (rgb 0..4, alpha
  0..1), inti emissive jendela hangat >1 sebelum
  tonemap (masker luminans kaca, kusen gelap tidak
  menyala; kaca biru 16px pun hangat), kepala lampu/
  lentera tint hangat HDR, pool tanah gradasi radial
  linear dipertahankan (alpha diturunkan karena HDR
  kini nyata).
- Halo glow murah pengganti bloom fullscreen: billboard
  radial additive 1 quad/sumber (lentera, lampu jalan,
  jendela, api unggun/tungku/kemah/kuil/Ponggo/
  mercusuar, obor pemimpin/pendamping/perahu, interior),
  depth-test nyala + depth-write mati (dinding
  menghalangi inti), cap terdekat + ukuran/intensitas
  per Cahaya x Grafis (Rendah/Rendah 15 halo kecil
  redup, Tinggi/Tinggi 64), flicker api/lentera
  deterministik +-11%, siang mati (api menyala lantai
  kecil), HUD smooth tidak ikut glow, tekstur 16/32
  dan density rumput dekat tidak berubah.
- Angka halo/intensitas pilihan agent; biaya host dan
  gate visual/FPS HP menyusul di laporan PR.

## Cahaya tidak flat + shadow hemat 0.6.32 (2026-12-18)
- Bukti screenshot malam Rendah FPS 22-57, CPU kecil:
  cahaya flat karena ambient mendominasi, lantai wrap
  point-light 0,25 meratakan dinding, bulan/shadow malam
  lemah. Fix: wrap diffuse bergradasi, lantai point/spot
  0,12/0,10 kuadrat, ambient malam turun + bulan
  0,20->0,32 + shadow malam 0,38->0,55, emissive
  jendela/lentera naik, blend matahari-bulan kontinu
  senja/fajar (tidak teleport arah cahaya).
- Shadow hemat: PCF benar-benar di-skip permukaan gelap
  (if, bukan select) dengan fade terminator, tap PCF
  dipusatkan, interval cascade jauh/lokal lebih jarang
  (key gerak tetap memaksa update). Bayangan Mati tetap
  mati total; pengaturan pisah tidak berubah.
- Angka agent; visual/FPS gate HP siang+malam belum.

## Instancing kubus dinamis 0.6.30 (2026-12-18)
- Kubus dinamis entitas/FX (cube_at/beam/ring/arc/mbox:
  efek tempur, aura, proyektil, senjata) kini GPU
  instancing wgpu nyata: template kubus unit 20 vertex
  sekali di GPU + instance buffer 64 B/kubus, satu draw
  per kelompok opak/alpha (pass utama + shadow cascade/
  lokal). Dulu tiap kubus 20 vertex + 30 indeks dibangun
  CPU dan di-upload ulang tiap frame dalam mesh entitas.
- Audit: pohon/scatter/pagar/lampu/prop chunk sudah satu
  mesh cache per chunk (draw per rentang tier/caster/
  kuadran), instancing di sana tidak menurunkan draw dan
  akan memecah LOD tier/scatter gate/face culling, jadi
  tidak dipaksakan. Partikel cross/streak tetap batch
  mesh entitas yang sama.
- Ukur: 500 kubus upload 580.000 -> 32.000 byte/frame
  (-94%), vertex CPU 10.000 -> 0; segitiga GPU sama
  (10/kubus), bottleneck tetap shadow/overdraw.
  Visual/save/gameplay tidak berubah; gate HP belum.

## LOD jauh chunk 0.6.26 (2026-12-18)
- Segitiga chunk bertier: base selalu (tanah greedy,
  dinding+atap rumah, jendela emissive, landmark),
  detail dekat saja (scatter flag-8, cakram kontak pohon/
  bangunan, prop, pagar, fasad/rangka/teras rumah,
  pohon penuh), sederhana jauh saja (pohon batang+satu
  kubus kanopi se-siluet). Partisi indeks per tier x
  caster x kuadran: chunk jauh tidak mengirim tier
  detail ke GPU sama sekali (bukan dither saja), pass
  utama + shadow memilih tier yang sama.
- Ambang titik terdekat chunk per Grafis (angka agent):
  Rendah 36 m, Sedang 44 m, Tinggi 52 m. Density dekat
  patokan sedikit tidak berubah; bend rumput in place
  tetap (dinamis, bukan chunk).
- Ukur host scene sama (profil_frame_host): vertex
  terkirim dekat -> jauh chunk terpadat 33.000 -> 6.644,
  hub 4.476 -> 1.080, gunung 5.968 -> 1.152, 9 chunk
  terpadat jauh 25.680. Buffer GPU chunk naik (tier
  sederhana ikut ter-upload sekali), draw jauh turun.
  Visual dekat/save/gameplay tidak berubah; gate HP belum.

## Face culling chunk + interior 0.6.24 (2026-12-18)
- Rentang opak mesh chunk/interior di-backface-cull di
  pass utama + shadow (pipeline pipe3d_cull yang dulu
  ditunda review): winding CW strip tanah/buih/tepi jalan,
  rangka utara, jendela samping, gable/ventilasi dibalik
  indeksnya saja (vertex/normal/UV sama, visual persis);
  bidang dua sisi (spanduk desa/gerbang, jemuran, tenda)
  dipasangkan quad berlawanan. Alpha/daun/rumput silang/
  air/partikel/HUD/entitas dinamis tetap dua sisi
  (winding karakter CW + bidang tunggal, antrean berikut).
- Face culling CPU muka bersama: rel pagar tile + rel
  pagar halaman + dinding interior bersebelahan tidak
  lagi mengirim muka berimpit di dalam tetangga.
- Ukur host scene sama (profil_frame_host): chunk hub
  4.660 -> 4.476 vertex (muka bersama hilang), segitiga
  opak back-facing yang tidak lagi dirasterisasi dari
  kamera selatan miring: hub 500/1.334, chunk terpadat
  1.126/2.102 (vertex tetap terkirim; hemat raster/
  overdraw + shadow, bukan klaim FPS). Visual/save/
  gameplay/atlas tidak berubah; gate HP belum.

## Greedy meshing tanah + sisi tebing 0.6.22 (2026-12-17)
- Permukaan atas chunk (tanah/air/aspal/plaza/sawah/batu)
  digabung persegi terbesar se-sel/tint/ketinggian; muka
  tegak tebing/teras + lis digabung run segaris. UV satuan
  tile diulang shader per meter (sel terkemas normal.w),
  tekstur 16/32 per Grafis tetap per-meter, shadow/caster
  class sama. Face culling sisi tertutup sudah ada
  (terrain_sides hanya ke tetangga lebih rendah).
- Ukur host scene sama (profil_frame_host): chunk hub
  8.472 -> 4.660 vertex, gunung 10.428 -> 5.968, chunk
  terpadat hutan 37.228 -> 33.000 (pohon + cakram kontak
  dominan), 9 chunk terpadat 177.464 -> 138.744.
  Visual/save/gameplay tidak berubah; gate HP belum.

## HUD smooth beranimasi + fix dilewati 0.5.9 (2026-12-17)
- HUD/UI pass native terpisah render-scale dunia: panel/
  kartu/badge rounded gradient, font Liberation Sans Bold
  subset (OFL) anti-aliased, ikon smooth; dunia tetap pixel.
  Animasi delta-time: panel masuk-keluar, tombol press/
  ready pulse, bar HP ghost/flash + stamina/XP tween,
  cooldown arc radial, banner pop + level burst, popup
  slide/fade, chip siap pulse, lock pulse, joystick
  follow/return, dialog typewriter, angka damage pop.
  Preset Rendah mengurangi amplitudo.
- Shadow cache/update-rate per cascade (tile persisten,
  clear per tile), shadow lokal spot (Sedang) + point
  cube 128 (Tinggi), opak-dulu + backface culling
  (depth prepass ditolak: menggandakan vertex tile GPU).
- Parser model JSON/JEM/CTM/CIT/GUI orisinal Rust
  (tanpa aset pack di PR publik).
- Screenshot HP Rendah FPS 31-46: cahaya pool silang
  (quad tekstur ember) diganti cakram radial alpha
  linear + atenuasi point/spot linear mulus; bayangan
  kontak/arah di bawah karakter/NPC/monster/hewan;
  render-scale naik 0,80/0,88/0,95 (pixel lebih jelas);
  jendela lebih kecil; rumput cap sama semua preset
  (acuan Rendah) dan membengkok di tempat (akar tetap,
  ujung menekuk + spring) oleh hero/pendamping/NPC/
  monster. Stacked sesudah PR #63+#64+#65.

## Optimasi GPU + refactor file besar 0.5.7 (2026-12-17)
- Bukti HP malam desa: Tinggi FPS 11 (88 ms), Sedang
  FPS 17 (60 ms), CPU update/AI/chunk ~0, submit 6,5 ms
  (CPU draw dunia) -> bottleneck GPU/shadow, bukan
  gameplay. Stacked sesudah PR #63+#64; merge berurutan.
- Preset (angka agent): render-scale internal nearest
  Rendah 0,72 / Sedang 0,82 / Tinggi 0,90; shadow tile
  384x2 / 640x3 / 768x4; PCF nyata 4/4/8 tap (dari
  4/9/16, overlap cascade tetap blend). Partisi indeks
  caster opak/alpha-test x kuadran chunk + pipeline
  shadow opak tanpa fragment + culling AABB bidang
  cahaya. Shadow realistis + pixel nearest dipertahankan.
- Refactor behavior-preserving: combat_mage,
  combat_tombak_panah, render_alam, hud, tests_lanjutan,
  tests_kamera_senjata. Gate HP: FPS Rendah/Sedang/Tinggi
  scene malam desa yang sama + ketajaman HUD.

## Padanan orisinal kategori mod/resource pack 0.5.4 (2026-12-17)
- ZIP "Minecraft Reimagined" v1.63.7 (Reijvi) diinspeksi REA:
  14.929 file, tanpa berkas lisensi di dalam ZIP; credits
  menyebut shader/suara pihak ketiga berizin untuk pack itu,
  bukan untuk redistribusi. Karena itu TIDAK ada aset/kode
  pack yang di-embed. Padanan orisinal: daun/semak/bunga
  bergoyang angin (flag 5, shadow ikut), kilau air animasi
  (flag 4), emissive jendela/lampu malam (flag 6).

## Lighting/shadow adaptasi Bevy 0.5.3 (2026-12-17, belum cek HP)
- Rig cahaya eksplisit Directional/Ambient/Point x4/Spot +
  cascaded shadow map (Rendah 2x512, Sedang 3x768, Tinggi
  4x1024), bias Bevy, PCF Gaussian manual, atenuasi fisik,
  exposure EV100 + ACES ringan. Detail + batas jujur:
  ARCHITECTURE.md §0. Point/spot shadow belum dirender.

## Notifikasi ujung atas 0.5.2 (2026-12-16)
- Banner + popup kill/drop/XP mentok ujung atas kolom
  tengah; notifikasi serangan tetap dihapus (PR #61).

## Migrasi wgpu penuh (2026-12-16, belum cek HP)
- Game utama satu-satunya: Rust + wgpu 31 + winit 0.30 + audio FFI Rust (AAudio/OpenSL ES Android, cpal Linux)
  (Vulkan dulu, GLES fallback belum terbukti perangkat nyata).
  macroquad/miniquad, shell `spike-wgpu/` + patch dihapus lokal (stub README pensiun di repo);
  gameplay/PCG/save/190 suara dipakai ulang lewat lapisan
  `platform.rs`/`wgpu_render.rs`/`host.rs`/`audio_backend.rs`.
- Package `rust.pixel` + signer sama (install-over aman, save
  lama terbaca), **minSdk naik 18 -> 24**. APK 3.809.850 byte,
  binary Linux 10.266.952 byte, 171 tes lulus (200 seed),
  headless SwiftShader judul+gameplay benar
  (`art-preview/wgpu-title.png`, `wgpu-play.png`).
- Gate HP menunggu: install-over+save, backend/FPS/panas,
  multi-touch, immersive/notch, Back, audio, gamepad Android
  (stik analog tidak diekspos winit 0.30).
- 0.5.1 (versionCode 501): naik versi saja, tanpa perubahan
  gameplay. APK migrasi dan APK fix AAudio sama-sama
  versionCode 500 dan HP masih crash `__cxa_pure_virtual`
  sesudah file fix dipasang, padahal audit APK fix bersih;
  versionCode baru memastikan jalur upgrade
  Android mengganti paket lama.
  Badge judul `v0.5.1` jadi bukti paket baru terpasang.

## UI friendly (2026-12-15, belum cek HP)
- **Tas kartu berkategori**: senjata grid 2x2, alat 4 kartu,
  pakaian full-width; badge Dipakai/Punya/harga warung, yang
  belum punya redup + label teks, sumber daya jadi pill.
- **Pengaturan dua kolom** Kontrol & kamera / Tampilan, suara
  & data: kartu besar judul + keterangan bahasa sederhana +
  badge nilai, hapus save merah full-width terbawah.
- **Peta**: judul singkat tidak meluber, legenda penanda
  (Kamu/Desa/Toko/Perahu/Ponggo/Tugas), label beroutline,
  instruksi perjalanan cepat satu baris, tombol Tutup X.
- HUD bahasa sederhana (Tugas, Tameng, Satu/Dua tangan),
  tombol Tutup X berlabel di semua panel kartu.
  Preview: art-preview/ui-friendly.png.

## AI monster + Ponggo 2 desa (2026-12-14, belum cek HP)
- **Otak per karakter** (`monster_brain` combat.rs): slime polos
  tanpa prediksi, serigala/hyena kawanan memimpin arah lari +
  flank, ular/ubur kite jaga jarak, kepiting/kelelawar strafe,
  hyena/serigala/ular HP rendah hit-and-run, golem penjaga
  wilayah, Ponggo pemburu prediksi. Level zona (tier per 5
  level, elite +1) menaikkan prediksi/ingatan/reaksi/recovery;
  windup tidak dipendekkan (telegraph + parry tetap adil).
- **Ponggo hanya 2 desa**: desa terjauh barat + timur dari hub
  (`ponggo_villages`), ditandai ungu PONGGO di peta, banner
  discovery memperingatkan. Muncul hanya malam di radius desa
  itu. Peti hadiah di alun-alun tiap desa: 60 koin + 5 bahan
  + 2 inti, sekali per desa, terkunci sampai Ponggo tumbang
  (total 4 inti, ekonomi upgrade tetap tertutup). Preview:
  art-preview/ai-monster-ponggo.png.

Game pixel RPG voxel TPS berbahasa Rust + wgpu/winit, Android landscape + Linux. (Baris sejarah di bawah menyebut macroquad sesuai zamannya.)
Tema: grinding monster pixel open-world. Judul: **Muse N One** (Muse, bukan Miss).

## Kamera orbit (2026-12-14, belum build/cek HP)
- **Orbit bebas**: seret jari di dunia kosong (multi-touch
  bersamaan joystick + tombol) / seret mouse Linux (ambang
  6 unit, klik menu utuh). Yaw 360 derajat, pitch 22-62
  derajat (pilihan agent), bawaan tampilan lama 39,4 derajat
  jarak 21,74 m, smoothing eksponensial bebas frame-rate.
- **Gerak relatif kamera**: joystick/WASD/panah, dash,
  block-turn, kemudi perahu; auto-aim + preview panah/mage
  tetap ruang dunia. Kompas HUD (ketuk = reset utara
  terhalus) + Home; peta tetap utara-di-atas dengan baji
  arah kamera. Pengaturan: sensitivitas Rendah/Sedang/Tinggi
  (0,6/1,0/1,4) + Balik Y, tersimpan di save (save lama
  bawaan, nilai di-clamp).
- **Oklusi spring-arm pull-in** (material chunk tidak
  mendukung fade per-objek): sinar fokus->kamera terhadap
  tanah/tebing/bangunan/pohon/prop, lantai 0,55 m di atas
  z_near 0,5 (hero bisa terpotong di lantai, diterima),
  masuk cepat keluar lambat. Chunk gambar 7x7 simetris +
  cull frustum/fog, prefetch/cache 7x7 yang sama. Interior orbit terbatas
  yaw +-70/pitch 30-58/jarak 10,93 m + pull-in dinding
  (lantai dua sama); masuk meng-clamp yaw, keluar/teleport/
  respawn/fast-travel mempertahankan yaw, jarak di-snap
  anti-slingshot. Preview: art-preview/orbit-kamera.png.
- Review kamera orbit r2 difix (4 item): kanopi pohon
  diuji kotak 5x5 |dx|<=r && |dz|<=r (beringin +2,0 dan
  sudut jati kena); sinar pull-in luar+interior dari focus
  jalur kamera sungguhan, bukan target tatap +0,7/+0,5
  (pita atas penghalang tidak terlewat); tinggi masjid
  dari lookup bangunan (menara sudut wall+4,96 dan kubah
  tengah saja yang tinggi, atap biasa slab wall+0,32);
  cam_on_screen ikut pitch+jarak spring-arm (musuh 440 di
  depan di luar layar pitch 62, di dalam pitch 39) untuk
  cue parry + callout pendamping. 129 tes lulus
  (2 ignored), 0 warning, cargo test/build --release
  --offline. Belum build APK/cek HP.
- Review kamera orbit r5 difix (7 item): mouse-orbit hanya
  DESKTOP (sentuhan Android tersimulasi mouse tidak lagi
  memutar dua kali); lantai pull-in 0,55 luar+interior;
  prefilter per sinar bbox segmen bangunan/gerbang/rumpun/
  spanduk pasar + arrival/lighthouse sekali, uji titik
  daftar kecil saja (ekuivalen brute-force di spawn, 240
  sinar perf sanity); spanduk desa/pasar masuk prop_top
  band/top satu sumber mesh/FX, tiang+layar perahu dari
  pos/dir diteruskan ke sinar; snap fokus semua situs
  memakai last_view_w nyata; gambar chunk -3..=3 dengan
  fog cull FOG_FAR+6; aspect sempit FOV horizontal nyata
  (fr.aspect/cam_view_w) di chunk cull/cam_on_screen/
  bintang, bukan view_w HUD min 640. 132 tes lulus
  (2 ignored), 0 warning, cargo test/build --release
  --offline. Belum build APK/cek HP.
- Review kamera orbit r6-r7 difix: tiang/kain tipis
  (gerbang/pasar/desa/pintu interior) diperlebar +-0,2
  supaya tidak jatuh di antara sampel sinar 0,4; prop
  rendah papan arah 1,5/rak jemur 1,38/batu kuil 2,1/
  formasi batu 1,5/tenda kemah 1,5 masuk obstacle dari
  predikat+posisi mesh yang sama; panel bantuan (F1)
  menggerbangi tombol pojok + joystick seperti panel
  lain; label U kompas radius 0,80 di dalam lingkaran
  (tidak menimpa Tas kecil di yaw/aspek/cermin mana pun).
- Review kamera orbit r8 difix (6 item): puncak rumah/
  kampus per bangunan dari wall/roof + varian aslinya
  (kampus kecil 5,3 bukan rata 8,4; rumah datar
  wall+0,30 overhang 0,22, pelana wall+roof+0,12;
  cap HOUSE_TOP/CAMPUS_TOP tetap); cam_pos interior di
  dalam persegi dinding selatan cutaway y<0,85 diangkat
  ke 0,9 (sudut tenggara pull-in lantai, keset jarak
  penuh utuh); petunjuk orbit Android di Pengaturan
  (seret dunia kosong + ketuk kompas reset utara, baris
  hint layout sendiri); papan tanda halaman rumah 1,42
  masuk obstacle dari predikat hash yang sama dengan
  mesh (house_yard_sign); ambang seret mouse
  mouse_last=mp (tanpa lompatan sejauh ambang);
  preview orbit-kamera.png diperbarui + dicek visual
  (lantai pull-in 0,55 m, U di dalam kompas). 134 tes
  lulus (2 ignored), 0 warning, cargo test/build
  --release --offline. Belum build APK/cek HP.
- PERLU CEK HP: rasa seret bersamaan joystick+serang,
  pull-in di desa/hutan/tebing, interior lantai dua,
  kompas, FPS/panas chunk simetris.

## Keadaan sekarang (2026-12-13, fokus mage spek user)
Mage 5 elemen + combo orb + skill elemen + Heal (tanpa Rage;
pedang/tombak/panah selesai sebelumnya). Belum build APK/cek
HP tahap ini:
- **5 elemen** (tombol Elemen/T siklus Api->Air->Petir->
  Tanah->Cahaya, cooldown ganti 10 dtk, elemen + cooldown
  ganti/heal/skill per elemen tersimpan di save (di-clamp
  saat muat, save lama = Api + siap semua); ganti elemen/
  heal/skill menahan orb 0,20 dtk): orb dasar damage 1 +
  efek elemen. Api bara 1/3,6 dtk selama 4,8 dtk (terpisah
  dari burn panah 1/0,8 selama 3,2; tahan = lantai satu
  tick 3,6 dtk, tier maks netral 8,4 = 2 tick); Air slow ke
  35% kecepatan 3,5 dtk + dorong jauh (NPC ter-root tidak
  digeser, orb maupun Ombak); Petir slow 55% 1,2 dtk +
  stagger + rantai 1 dmg ke musuh terdekat <=110 unit;
  Tanah root 1 dtk + slow 45% 2 dtk + stamina guard +20
  sekali/volley; slow tiap kekuatan (0,35/0,45/0,55) timer
  kedaluwarsa sendiri-sendiri, yang terkuat berhenti tepat
  waktunya lalu berikutnya mengambil alih; Cahaya
  heal 1 HP per kena orb utama (cd internal 4 dtk) + fear
  bersih. Warna/bentuk orb, tongkat, aura per elemen.
- **Combo orb 9 langkah**: basis 3 (penutup +1), Lv5 Kembar
  Elemen 2 orb, Lv10 Segitiga Mantra 3, Lv15 Hujan Mantra 3
  + tembus 1, Lv20 Bintang Mantra tunggal +2 tembus semua +
  burst AoE 64, Lv25 Gelombang Mantra 4 + tembus 1, Lv30
  Mahkota Mantra 5 +1 tembus semua + burst 80. Orb samping
  damage 1 saja; samping mengklaim volley_fx (utama tetap
  kena, samping kedua/burst/rantai tidak dobel), jendela
  combo 2,35 dtk, cooldown langkah 1,40-1,85, bonus utama
  3/4 bonus level/upgrade. DPS target tunggal kasus terbaik
  (utama+samping+lemah+bara) Lv1 1,333 < panah full-draw
  1,505; Lv30 bonus maks 4,848 < 6,093 (dites). Burst/rantai
  orb utama kena monster DAN NPC/bandit di visualnya,
  termasuk rantai dari NPC ke monster.
- **Skill elemen** (tombol Skill/R/U, AoE radius = hitbox
  visual, dinding menghalangi): Meteor Api cd10 + burn,
  Ombak Air cd9 dorong+slow, Petir cd8, Gempa Tanah cd11
  root, Nova Cahaya cd12 heal+damage; Api/Petir menyambar
  klaster terpadat, lain berpusat di pemain. Varian baru
  tiap 5 level (tier Lv1/5/10/15/20/25/30): nama berubah
  tiap tier, radius 96/104/112/120/128/136/144, damage
  3/3/4/4/5/5/6 (+bonus), efek x1+0,125/tier (maks x1,75),
  heal nova 2/2/3/3/4/4/5. Meteor mendarat tepat di anchor
  target + pudar di tanah. Suara elemen tanpa lapisan
  generik SND_SKILL (Air splash + Cahaya cast disengaja,
  Api/Tanah/Petir thunder pitch -6%/+6%).
- **Heal** (tombol Heal khusus mage di kolom kiri bawah
  Karakter / tombol H): 30% HP maks (min 4), cooldown 45 dtk,
  fear bersih; HP penuh ditolak tanpa membakar cooldown.
  Pendamping tidak punya HP sendiri, tidak ikut ter-heal.
- **Kelemahan monster**: tiap jenis lemah satu elemen (bonus
  fraksional +0,25/kena lewat akumulator, +1 tiap 4 kena)
  dan tahan satu elemen lain (damage -1 lantai 1,
  durasi efek separuh), popup Lemah/Tahan. Ponggo lemah
  Cahaya tahan Api; Golem lemah Air tahan Tanah.
- Chip HUD combo+elemen+skill/Elemen/Heal cooldown (perahu/
  mancing/udara = —, label Heal 30% (min 4)), cakram
  cooldown 3 tombol, banner ganti elemen, Tas/F1/hint mage.
  Banner antre prioritas level-up > quest/boss > biasa
  (tidak saling menimpa hilang). Preview kipas orb sembunyi
  di balik dialog/overlay/judul. Ganti senjata/karakter,
  perahu, dialog, overlay, interior, fast travel, mati:
  combo/buffer reset, elemen + cooldown tetap; partikel/
  cincin FX dibersihkan di transisi interior/fast travel/
  respawn/run baru, status NPC (burn/bara/slow/root)
  dibersihkan saat masuk interior. Preview Codixel:
  art-preview/mage.png
- Review mage ronde 7 difix (12 item di atas): 106 tes
  lulus (2 ignored), 0 warning, cargo test --release.
  Belum build APK/cek HP.
- Review mage ronde 9 difix (7 item): NPC kesal state 3 ikut
  reset LOD jauh >95 tile; counter parry reset ganti senjata/
  karakter; feedback NPC AoE satu banner ringkasan + satu
  suara per cast (skill elemen + burst/rantai orb termasuk
  total reputasi turun, banner langsung orb utama digabung);
  cakram tombol sentuh Skill/Elemen/Heal gelap + "—" saat
  cast ditolak perahu/mancing/udara (Heal juga HP penuh);
  teks upgrade Sihir jujur (orb utama 3/4 bonus bisa +0,
  skill +1); stamina Tanah popup gain aktual + suara guard,
  Nova cast +12% vs Heal cast dasar (136 suara); bantuan
  keyboard eksplisit R/U skill, T ganti elemen, H Heal +
  hint desktop mage ada M peta. 108 tes lulus (2 ignored),
  0 warning, cargo test --release. Belum build APK/cek HP.
  (gen_mage.js; PNG lokal).
- Review mage ronde 10 difix (6 item): counter parry reset
  masuk+keluar bangunan; NPC kena kipas orb satu frame
  (utama+samping+burst/rantai) satu banner ringkasan +
  total reputasi, NPC sama dihitung sekali; banner level-up
  mage jujur (orb utama gain aktual 3/4 bonus total bisa +0,
  skill penuh, bonus tetap disebut tetap); popup stamina
  Tanah floor gain aktual (<1 diam); cahaya_heal_cd ikut
  save token ke-8 mage_cd (save lama 7 token = siap, clamp
  0..4); chip Rage mage dilabeli "(senjata lain)". 109 tes
  lulus (2 ignored), 0 warning, cargo test --release.
  Belum build APK/cek HP.
Combo panah tumbuh tiap 5 level + Api + Rage:
- **Panah anti-spam**: jeda pemulihan 1,0 dtk sesudah lepas
  tali sebelum tarikan berikut (waktu tarik di luar jeda;
  tap 1 dmg, tarikan >=0,35 dtk 2 dmg, penuh 0,55 dtk).
  Combo 9 langkah: basis 3 panah tunggal (penutup +1), Lv5
  Kembar Bayu 2 panah, Lv10 Segitiga Cahaya 3, Lv15 Hujan
  Daun 3 + tembus 1, Lv20 Bintang Jatuh tunggal +2 tembus
  semua, Lv25 Gelombang Danau 4 + tembus 1, Lv30 Mahkota
  Fajar 5 +1 tembus semua. Panah samping damage dasar saja
  (kerumunan), utama + bonus langkah/level/upgrade. Kipas
  terpasang + garis bidik = sudut hitbox persis.
- **Api** (tombol Skill/R/U): buff 6 dtk, cooldown 18 dtk
  sejak cast; panah utama damage 2x totalnya, semua panah
  burn 1 dmg/0,8 dtk selama 3,2 dtk (refresh, tanpa stack)
  dan menembus lurus musuh di belakangnya (dinding tetap
  menghalangi, tiap target sekali per panah).
- **Rage panah** (tombol kedua/T): jeda 0,6 dtk selama
  10 dtk, cooldown 25 dtk sejak cast. Timer Api/Rage jalan
  saat ganti senjata, hilang saat tumbang, tidak di save.
- **Rolling Shot** (DS3 quick-draw, angka agent): tekan
  Serang saat dash/roll atau <=0,45 dtk sesudahnya, tarikan
  langsung mulai 0,35 dtk (setengah tarik, tier 2 dmg),
  tap langsung lepas, tahan lanjut ke penuh. Stamina dash
  16 + rolling 8. Jeda anti-spam 1,0/0,6 TIDAK dipotong:
  harus siap sebelum trigger, tetap penuh sesudah lepas.
  Rig tali/nock/tangan/poros satu kurva, poros lewat grip
  persis.
- **Kelas busur** (Y / ketuk dua kali Anti, tersimpan,
  angka agent): Shortbow spek lama (tarik 0,55 jeda 1,0),
  Longbow (0,75/1,15, dmg +1, gerak tarik 0,35x),
  Greatbow (1,0/1,4, dmg +2 tembus +1, gerak 0,22x,
  lean belakang, kaki depan lurus belakang menekuk).
  Seed Rolling Shot per kelas 0,35/0,45/0,55 stamina
  8/10/14. Animasi: Nock Draw ease-out, Hold Aim
  breathing, Release recoil snap + limb getar, deformasi
  limb sebanding tarikan, tali IK child-of tangan tarik
  snap saat lepas, siku tarik segaris bahu, spinal twist,
  aim-offset lawan strafe (upper/lower blending).
  Chip HUD combo/Api/Rage, ikon panah api, aura Rage.
  Preview Codixel: art-preview/panah.png.
Combo tombak tumbuh tiap 5 level + Terjang + Rage:
- **Combo tombak 3 -> 9 tusukan**: basis Lv1 3/3/4 (lebih
  sakit per tusukan dari pedang 2/2/3); Lv5 Angin Timur (4),
  Lv10 Silang Bambu (4), Lv15 Putaran Lontar (5, AoE
  lingkaran), Lv20 Jatuh Langit (5), Lv25 Arus Danau (5),
  Lv30 Naga Petir (6). Reach garis 150->190 (Putaran AoE 132), lebar garis 26-44,
  cooldown 0,44-0,72 (DPS combo saja pedang di atas;
  rotasi Rage+Terjang tombak ofensif mengejar), jendela combo
  0,85 dtk. Tiap langkah pose/efek/warna sendiri (balik
  diagonal, angin ganda, silang X, putaran, jatuhan vertikal,
  arus rendah, naga bertanduk). Pacing dites: monster normal
  setara tier mati 2-4 hit semua tier.
- **Terjang** (tombol Skill/R/U): dash berdamage cooldown
  6 dtk, damage 5 + bonus. Memakai dash biasa persis
  (0,22 dtk, i-frame 0,18 pertama, 0,04 terakhir rentan,
  tabrakan dunia + cooldown dash ikut jalan); damage kapsul
  jalur badan + ujung tombak, tiap target sekali per dash,
  dinding menghalangi.
- **Rage** (tombol kedua/T): buff 10 dtk cooldown 25 dtk
  sejak cast, +1 damage serangan tombak, cooldown serangan
  x0,85, gerak +12% (tombak terpasang saja). Timer tetap
  jalan saat ganti senjata/karakter, hilang saat tumbang,
  tidak disimpan di save. Aura api + chip HUD combo/
  Terjang/Rage + ikon pixel baru.
- Preview Codixel lokal art-preview/tombak.png (di-generate gen_tombak.js; PNG tidak ikut repo).

## Sebelumnya (2026-12-13, fokus pedang spek user)
Combo pedang tumbuh tiap 5 level + 2 skill buff:
- **Combo 3 -> 9 tebasan**: basis Lv1 2/2/3 dipertahankan;
  Lv5 Tebasan Bayu (3), Lv10 Silang Cahaya (3), Lv15 Putaran
  Daun (4), Lv20 Jatuh Bintang (4), Lv25 Gelombang Danau (4),
  Lv30 Mahkota Fajar (5). Tiap langkah: pose/sudut ayun,
  bentuk busur (balik/lebar/silang X/putaran penuh/jatuhan
  vertikal/gelombang rendah/mahkota), warna tier, reach
  62->108, cooldown 0,25-0,48, step-in + volume suara naik.
  Langkah terakhir tier aktif = finisher (knockback, hit-stop
  0,085, trauma, cincin kilat). Slash dipertegas: 4 ghost arc
  + inti putih + partikel warna tier + spark ujung. Pacing
  dites: monster normal setara tier mati 2-4 hit semua tier.
  HUD chip + Tas menampilkan tier + unlock berikut; banner
  level-up khusus saat menyeberang tier.
- **Skill pedang (menggantikan putaran lama)**: Tameng
  damage fisik -50%, Anti-Sihir damage sihir -60%, masing-
  masing aktif 10 dtk cooldown 25 dtk sejak cast, independen.
  Sihir = ludah racun ranged + cambuk Ponggo + jeritan Ponggo
  (slow takut 2,2->0,88 dtk); fisik = kontak/terjangan +
  pukulan NPC/bandit. Lantai chip 1 (buff tidak membuat
  kebal), block chip tidak menumpuk buff, parry/dash/i-frame
  membatalkan sebelum buff. Buff pemain saja (pendamping
  tanpa HP sendiri); cast hanya pedang terpasang, timer tetap
  jalan saat ganti senjata/karakter, hilang saat tumbang,
  tidak disimpan di save (level tersimpan = tier pulih).
- **UI**: tombol Tameng menggantikan Skill saat pedang,
  tombol Anti-Sihir baru di sel grid kosong (tidak menggeser
  tombol lama, kidal cermin, dites 4 aspek x 3 ukuran tanpa
  tumpang tindih); cooldown cakram+busur radial+detik, cincin
  buff+detik, ikon pixel baru, aura cincin di badan. Keyboard
  R/U Tameng, T Anti-Sihir (F1 + hint desktop diperbarui).
- Preview Codixel art-preview/pedang.png (gen_pedang.js).
- Review ronde 1 difix: hitbox combo dari sweep tabel
  (Putaran Daun AoE penuh, Jatuh Bintang sempit), buffer
  Anti-Sihir reset saat ganti senjata/karakter/dash/perahu/
  interior, chip HUD layout murni anti-tabrak banner/quest/
  switch/perf + tampil saat buff aktif senjata lain + cache
  teks, teks Tas/F1/hint dipendekkan + font fit, pose cast
  tidak menimpa slash, label timer minimal 1.

## Sebelumnya (2026-12-13, perintah user)
"Audit masih AI slop Upgrade ke audio ala game RPG dengan
skill game dev" — dilaksanakan, **belum di-build**:
- **Audit audio**: satu loop pad Am-F-C-G 8 dtk untuk semua
  keadaan (judul=desa=tempur=boss), volume musik 0,12 tetap,
  jeritan Ponggo pinjam thunder/orb, monster tanpa suara,
  variasi SFX hanya volume 0,92-1,0. Rekaman CC0/CC-BY +
  ambient berlapis + bus/ducking sudah benar, dipertahankan.
- **7 tema RPG terkomposisi** (sequencer sintesis orisinal,
  BUKAN rekaman): judul 72bpm metalofon+gong, desa 96 petik+
  kendang+arp, ladang 88 suling, hutan/malam 66 minor suling,
  pesisir/perahu 92 petik, tempur 132 drum dorong, boss 140
  phrygian+gong. Loop 4-bar progresi akor + melodi
  pentatonik nuansa pelog, crossfade state/biome/waktu,
  hysteresis tempur 4 dtk, ducking dialog 0,45x, volume tema
  0,38-0,60. Jingle naik level + fanfare boss, jeritan
  Ponggo khusus, suara monster 6 keluarga spasial saat Alert.
- Terukur host: 102 suara, total WAV sintesis 13,48 MB,
  generasi 731 ms, esensial startup 46 suara 291 ms; tema
  12 kHz loop mulus + deterministik + puncak/RMS dites.
  PERLU DENGAR SESUDAH BUILD: tema per tempat terbaca beda,
  crossfade tempur tidak flip-flop, mix musik vs ambient/SFX
  di speaker HP + headset, jeritan Ponggo, suara monster.

## Sebelumnya (2026-12-13, perintah user)
"Fix semua dan berikan 100 koin secara default" — dilaksanakan,
**belum di-build** (perintah jangan build belum dicabut):
- **Modal awal 100 koin** (`KOIN_AWAL`): run baru + Mulai Baru
  mulai 100 koin, save lama mempertahankan koinnya. Cukup
  pacul+sekop (65) atau outfit tier-2 (60) + bekal; upgrade
  senjata tetap butuh inti grinding; tanpa arbitrase (dites).
- **Sisa audit/review difix**: scratch Dijkstra puncak dipakai
  ulang antar-puncak (reset hanya indeks tersentuh, hemat
  alokasi+memset ~8 MB x 7 puncak), bitset authored
  smooth_authored 1 MB -> 125 KB, budget bangun chunk
  4 ms/frame terdekat-dulu (teleport tidak satu hitch; chunk
  pertama selalu dibangun), unwrap runtime terakhir di HUD
  dihapus (nol unwrap/expect di luar tes). Output dunia
  identik (pin grid_hash tidak berubah), 79 tes lulus.
- Bukan bug kode (menunggu build/verdict HP, bukan difix di
  sini): FPS/panas HP, rasa kamera/input, audio Arch asli,
  sync direktori filesystem Android, script packaging belum
  dieksekusi ulang. Fitur yang pernah dilewati (cuaca per
  biome, suara hewan/jeritan Ponggo khusus, loot titik minat,
  interior lantai 2, kamera orbit, rebinding/gamepad, redraw
  sprite judul) tetap fitur baru, bukan fix.

## Sebelumnya (2026-12-12, perintah user)
"Buat save progres baru, balance, berikan boss kuyang atau
Gorontalo menyebut ponggo" — dilaksanakan:
- **Cerita tetap dihapus** (perintah sebelumnya): sandbox
  grinding terbuka, warga/warung/quest sampingan/perahu tetap.
- **Save progres BARU** (`src/save.rs`, gamedev-save-systems):
  format teks key=value berversi 1, tulis atomik tmp->.bak->
  rename, muat defensif (versi lebih baru ditolak, .bak
  cadangan, nilai di-clamp). Isi: seed, level/XP/HP/kill,
  koin/bahan/ikan/inti, senjata + upgrade, pemimpin + posisi,
  pakaian/alat, reputasi, visited, perahu, cooldown + rekor
  boss, jam dunia, pengaturan (kidal/tombol/volume/mute/FPS).
  Autosave tiap 15 dtk + saat naik level/boss tumbang/mulai;
  judul Lanjut vs Mulai Baru (konfirmasi timpa); Pengaturan
  Simpan sekarang + Hapus save (konfirmasi). Android folder
  privat paket, Linux XDG.
- **Balance** (gamedev-rpg, tabel terukur): kurva XP
  24+(L-1)*22+(L-1)^2*3 (total 32.770 XP, ~720 kill ke Lv30,
  ~1,6-2,4 jam); HP maks 10->29; damage monster +1/6 level
  zona; elite HP x4 (XP x4, dmg +1); Golem Puncak HP dasar
  70->85 (~27 hit pedang Lv12+1). Normal setara level 2-4 hit,
  pemain tahan 5-8 hit, boss 25-45 hit. Ekonomi inti tertutup
  (4% normal, 1 elite, 3 golem, 5 Ponggo; tidak bisa dibeli).
- **Boss PONGGO** (kuyang Gorontalo, Codixel preview
  `art-preview/ponggo.png`): hanya malam di mangrove/hutan
  jati/bambu/dekat masjid, arena 30 m titik bangkit, respawn
  600 dtk tersimpan. Kepala pucat melayang berambut panjang +
  untaian usus pita merah (stilisasi, tidak gore berlebihan),
  mata amber -> merah enrage HP<30%. Siklus kemampuan:
  jeritan (slow takut 2,2 dtk radius 340, block 0,8, dash
  lolos) -> cambuk usus proyektil -> panggil 2 kelelawar;
  menukik windup 200 unit bisa di-parry/block/dash/lompat.
  Drop inti 5 + koin 90+, XP 260+skala zona. Penanda PONGGO
  di peta saat aktif. Suara aset lama (thunder/orb/spear).
- **Monster 13 jenis** (12 lama + Ponggo); spawn zona maks 6
  tiap 1,6 dtk, elite emas 1/14 zona Lv3+, Golem Puncak
  respawn 180 dtk.
- Riwayat di bawah adalah catatan lama; bagian cerita dan
  save-lama di dalamnya sudah tidak berlaku.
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
- 2026-12-12: FIX CRASH layar hitam (laporan HP 10:11 WITA, uptime
  37 dtk, SIGABRT di surfaceOnTouch). Akar terkonfirmasi: data sprite
  Ibu Sari baris 37-41 (4 frame) rusak ("311K", "41522P" dll) ->
  decode atlas menulis keluar buffer -> panic di SpriteAtlas::new()
  sebelum frame pertama -> layar hitam, thread render mati, sentuhan
  berikutnya panic di send_message miniquad (unwrap receiver mati)
  dan abort karena unwind ke callback extern "C". Fix: (1) baris
  Sari direkonstruksi dari baris valid tetangga, semua 48 frame kini
  valid; (2) decoder atlas anti-panic (clamp run/angka, tidak pernah
  menulis keluar sel) + fungsi murni decode_atlas/decode_frame;
  (3) patch vendor/miniquad android.rs: send_message mengabaikan
  sender kosong/receiver mati, fase sentuh asing diabaikan (checksum
  vendor dikosongkan; CATATAN: vendor/ tidak ikut push GitHub, patch
  ini lokal -- build dari repo segar tidak memilikinya); (4) panic
  hook menulis muse_n_one_panic.txt di folder save, ditampilkan
  sekali di layar judul (strip merah) untuk screenshot laporan;
  (5) partial_cmp unwrap -> unwrap_or(Equal) di 3 situs. Tes baru:
  atlas decode semua frame terisi + data hostile, save lama/korup/
  ekstrem, log panic tulis-ambil, target pendamping tahan NaN.
  33 tes lulus, 0 warning Rust, APK 717.339 byte. Belum di-push.
  PERLU CEK HP: buka game harus langsung layar judul (bukan hitam),
  Ibu Sari tampil normal di desa, sentuh-sentuh tidak crash.
- 2026-12-12: tiga sisa fix crash dikerjakan. (1) Patch miniquad
  dipindah dari vendor/ (lokal) ke patches/miniquad/ (salinan crate
  0.4.11, 1,2 MB) + [patch.crates-io] di Cargo.toml, jadi ikut repo
  dan build clone segar tetap punya perlindungan abort sentuhan;
  terverifikasi string "Unsupported touch phase" hilang dari .so APK.
  Cargo.lock diturunkan lagi ke v3 (cargo-quad-apk lama). (2) Hardening
  unwrap: accessor aman ECS (get_or_default/with_mut, entity_at indeks
  basi -> sentinel, pos_of default) menggantikan semua unwrap runtime
  di main/ecs/world/save/audio (sisa unwrap hanya di tes); id basi /
  komponen hilang = default/no-op, tidak pernah panic dan tidak
  menghidupkan entitas. Tes baru id basi. (3) Sprite Ibu Sari
  diverifikasi visual (sheet preview): rekonstruksi rok/celemek bersih,
  satu cacat sabuk ganda baris 37 di idle/kedip/bicara diperbaiki jadi
  pita hitam mengikuti template Bimo. 34 tes lulus, 0 warning Rust
  (host + target Android). APK 713.243 byte. Belum di-push.
  PERLU CEK HP: buka langsung layar judul, Sari normal di desa,
  sentuh agresif tidak crash.
- 2026-12-12: ponytail-review + fix langsung atas mekanik senjata,
  fix crash, hardening unwrap. Temuan diperbaiki: (1) tarikan panah
  bocor lewat dialog warga/bab, kalah/respawn, skill, dan mulai lagi
  sendiri sesudah dash-cancel bila Serang masih ditahan -> mesin
  state murni bow_draw_step (combat.rs) + cancel_bow_draw di semua
  transisi (dash/skill/switch karakter+senjata/dialog/kalah/pill)
  dengan atk_gate, tarikan baru wajib tekanan segar; skill_buf/
  atk_buf ikut dibersihkan saat kalah. (2) ETA denting parry salah
  bila slow habis sebelum terjangan mendarat (eta/0,55 melebihkan)
  -> slow_eta konversi waktu-musuh ke waktu-nyata. (3) auto-aim
  panah/sihir + lead pendamping over-lead musuh ter-slow (orb
  meleset dari musuh yang baru di-slow) -> lead memakai kecepatan
  efektif vel*slow_factor. (4) petir menghitung musuh di balik
  rumah yang tidak akan kena damage saat memilih klaster ->
  lightning_target menerima predikat shot_blocked yang sama dengan
  cek damage. (5) peringatan kontak memakai vel mentah musuh
  ter-slow -> closing_speed diskala slow. (6) tes atlas kini
  memvalidasi lebar/tinggi PERSIS semua 48 frame (data rusak
  berikutnya ketahuan tes, bukan jadi sprite bergeser diam-diam);
  entri palet digit '1'/'2' yang mati+ambigu RLE dihapus.
  (7) file bloat patches/miniquad (Cargo.lock/.orig, ime_output,
  shell.nix) dihapus. Tes regresi baru tarikan_panah_cancel_dan_
  eta_slow + kasus slow/petir-terhalang di tes lama. 35 tes lulus,
  0 warning Rust (host + Android), APK 713.243 byte, patch miniquad
  terverifikasi di .so. Angka/timing gameplay tidak berubah.
  Belum di-push. PERLU CEK HP: tarik panah lalu dash/dialog/kalah
  tidak menembak bocor, orb sihir mengenai musuh ter-slow beruntun,
  denting parry musuh ter-slow tetap ritme sama.
- 2026-12-12: dua item terlewat ponytail-review dikerjakan dengan
  skill gamedev. (1) Proyektil hit terawal di segmen frame
  (gamedev-physics-tuning CCD ray-cast + game-feel titik dampak):
  proj_wall_t (world.rs, segmen-AABB slab vs tile rumah/pohon) +
  segment_circle_t/proj_earliest_enemy (combat.rs, radius 22) --
  musuh di depan dinding dalam segmen panjang FPS-rendah kini kena,
  musuh di balik dinding tetap terhalang, musuh terawal di segmen
  menang (bukan urutan spawn), umur proyektil jadi batas segmen
  (hit sebelum umur habis kena, sesudahnya tidak), titik akhir
  visual/jejak berhenti di titik dampak. Air/pagar tetap tidak
  menghalangi, LOS auto-aim tidak berubah, tanpa homing; berlaku
  panah/orb pemain + tembakan pendamping (sistem proyektil yang sama).
  (2) Strip log crash persisten (gamedev-game-ui-ux): panic_log_read
  tidak lagi menghapus file, strip merah dua baris di layar judul
  tampil tiap boot sampai user mengetuk strip itu sendiri
  (panic_log_clear; Esc di desktop), label hapus eksplisit + teks
  kontras tinggi dipotong pas lebar layar, hint "Ketuk untuk mulai"
  naik di atas strip, ketuk di luar strip tetap memulai game.
  Tes: proyektil_hit_terawal_musuh_sebelum_dinding baru +
  log_panic_persisten_sampai_dihapus_user (pengganti tes ambil-sekali).
  36 tes lulus, 0 warning Rust (host + Android), APK 713.243 byte,
  patch miniquad terverifikasi tetap di .so. Angka/timing gameplay
  tidak berubah. Belum di-push. PERLU CEK HP: tembak musuh menempel
  di depan rumah/pohon kena; strip crash (kalau ada) tampil lagi
  sesudah tutup-buka dan hilang hanya sesudah strip diketuk, ketuk
  di luar strip tetap masuk game.
- 2026-12-12: ponytail-review + fix langsung atas hit terawal
  proyektil + strip log crash persisten. Temuan diperbaiki:
  (1) proyektil lahir di dalam tile rumah/pohon (dada hero pos-14
  masuk tile saat menempel sisi selatan) mati seketika ke segala
  arah -> proj_origin menurunkan titik lahir keluar tile solid +
  proj_wall_t mengabaikan tile asal dan sentuhan muka saat bergerak
  menjauh; tepi bawah/kanan tile milik tile sebelah (floor).
  (2) musuh menempel di sisi jauh muka dinding kena menembus rumah
  karena radius hit 22 menjorok melewati muka -> proyeksi pusat
  musuh di segmen harus tidak melewati wall_t. (3) mayat frame ini
  (hp<=0 belum despawn) menyerap proyektil dan menamengi musuh
  hidup -> disaring dari target, indeks storage tetap dipetakan.
  (4) shot_blocked sampel 16 unit melewatkan serempetan sudut pohon
  (auto-aim mengunci target yang proyektilnya mati di sudut) ->
  memakai cast proj_wall_t yang sama dengan resolusi hit.
  (5) log panic byte rusak/raksasa tidak terbaca utuh -> baca
  terbatas 4KB + lossy. (6) hapus strip crash hanya membaca
  ketukan pertama -> tap_pos ketukan terbawah frame itu
  (multi-touch). Tes regresi diperluas di
  proyektil_hit_terawal_musuh_sebelum_dinding +
  log_panic_persisten_sampai_dihapus_user. 36 tes lulus, 0 warning
  Rust, APK 717.339 byte, patch miniquad terverifikasi di .so.
  Angka/timing gameplay tidak berubah. Belum di-push. PERLU CEK HP:
  tembak sambil menempel rumah (ke segala arah) tidak mati di
  tempat; musuh di balik rumah tidak kena; strip crash bisa
  dihapus walau jari lain mengetuk bersamaan.
- 2026-12-12: prototipe dunia PCG 500x500 tile (1 tile = 10 m,
  5x5 km, skala pilihan user) meniru pola referensi Kampus 4 UNG
  (map-reference/): seed deterministik SplitMix64 + child-seed per
  sistem (src/pcg.rs), grid byte tile+biome, jalan utama random-walk
  bias grid miring 15 derajat (spine T-B lewat hub, U-S barat, T-B
  utara), 14 node desa bias barat/barat laut + gang miring + masjid
  klaster besar, rumah footprint 1-3 tile densitas jatuh dari node,
  sungai berkelok + anak sungai + irigasi lurus sawah selatan,
  biome field noise elevasi/kelembapan (timur bukit/hutan/puncak,
  selatan ladang) mengganti pita 70 tile, pohon hash membaca
  densitas field. Hub kampus buatan tangan di tengah (gedung utama
  koordinat desa lama, NPC Kakek Gen/Ibu Sari/Pak Bimo + spawn +
  kolam pancing tenggara tetap), perbatasan batu, kamera clamp.
  Save menyimpan seed; save lama tanpa seed: progres tetap, respawn
  hub. Validasi flood-fill spawn->semua node + repair ukir jalan;
  tes determinisme (hash grid) + sweep 200 seed nol gagal + pin
  SplitMix64. Seed bawaan 20261212: jalan utama 4.748 tile, jalan
  desa/gang 6.487, rumah 1.731, node 14, masjid 7, pohon 15.509,
  air 3.885, sawah 37.842; generasi ~16-25 ms release host.
  Pratinjau peta dirender + diinspeksi (gunung timur/irigasi/gang
  dituning). 38 tes lulus, 0 warning Rust, APK 733.723 byte, patch
  miniquad terverifikasi di .so. Belum di-push. PERLU CEK HP: spawn
  hub kampus, ikuti spine ke desa, sungai/irigasi, zona tempur
  hutan timur, rasa menyeberang dunia skala 10 m, performa.
- 2026-12-12: empat item terlewat prototipe PCG dikerjakan dengan
  skill gamedev. (1) UI seed layar judul (game-ui-ux +
  procedural-gen): panel Seed terbaca, stepper -/+, tombol Acak
  (8 digit dari waktu), ketik angka/backspace di desktop, tombol
  Lanjut/Mulai + Dunia Baru eksplisit (ketuk sembarang tidak lagi
  memulai), konfirmasi modal sebelum progres diganti; seed juga
  tampil di HUD + header peta. Seed pemain 1..999999999, 0 tetap
  cadangan save lama. (2) Teks cerita ditulis ulang (dialogue +
  rpg pacing tetap 11 bab): Desa Hikari -> Kampus Hikari, gurun ->
  ladang/irigasi selatan, salju -> sungai/jembatan + puncak
  berkabut timur, desa-desa barat/barat laut; dialog NPC konsisten;
  tes memindai teks lama. (3) Minimap + fast travel (level-design
  landmark + game-ui-ux): pill Peta ketiga (M di desktop), overlay
  pause lembut, raster 250x250 downsample grid di-cache tekstur per
  seed (jalan/sungai/bangunan/kampus), marker hub emas + node desa
  hijau bernama bila terunjungi / "?" abu bila belum, titik pemain
  berdenyut; discovery masuk radius node (banner + bitmask visited
  tersimpan di save), ketuk marker -> konfirmasi -> perjalanan
  cepat hub<->desa terunjungi, pendamping ikut, ditolak saat
  bertarung/dialog/di dalam bangunan. (4) Rumah bisa dimasuki
  (level-design anti soft-lock): tile pintu selatan bangunan bisa
  diinjak (masuk otomatis) atau tombol konteks Masuk; interior satu
  ruangan diskala footprint (6x5..14x10) lantai kayu/perabot
  dinding deterministik/keset pintu, pendamping ikut, tanpa spawn
  musuh di dalam, keluar dari keset ke tile pintu luar persis;
  berlaku rumah desa + masjid + gedung kampus mekanisme sama; save
  saat di dalam menyimpan posisi pintu luar (muat ulang respawn di
  depan pintu). Tes baru: seed UI, teks tanpa biome lama,
  discovery/fast-travel rules + arrival, interior flood-fill
  keset->tengah semua footprint, raster minimap. 43 tes lulus,
  0 warning Rust, APK 754.203 byte, patch miniquad terverifikasi
  di .so. Belum di-push. PERLU CEK HP: alur seed judul (acak/
  stepper/konfirmasi), keterbacaan minimap, fast travel ke desa
  terunjungi, masuk/keluar rumah + gedung kampus, spot-check teks.
- 2026-12-12: tiga item di luar spek pass lalu dikerjakan dengan
  skill gamedev. (1) Penghuni interior + toko (dialogue-systems
  data + rpg ekonomi): penghuni deterministik seed+koordinat
  bangunan (rumah desa ~60% berpenghuni petani/nelayan/guru,
  gedung kampus mahasiswa, masjid penjaga; seed bawaan
  1.055/1.731 rumah), dialog 3 baris tema belajar kehidupan
  lewat sistem Talk yang sama; satu warung per klaster besar
  (node r>=23, rumah terdekat pusat node; seed bawaan 6 warung)
  berpapan TOKO di dunia + marker kotak emas "Toko" di minimap
  desa terunjungi, meja dagangan + pedagang di interior.
  Ekonomi koin baru (save lama default 0, tampil di HUD): jual
  bahan 2 / ikan 3 koin; beli nasi bungkus +3 HP 9 koin, ikan
  bakar +4 HP 12, bahan 5, ikan 7 (beli > jual item sama,
  makanan > nilai jual bahannya: tanpa arbitrase, dites);
  makanan langsung dimakan, HP penuh/koin kurang/stok kosong/
  cap stok 99/koin 9999 ditolak pesan jelas; overlay toko
  pause lembut, baris besar, konfirmasi sebelum transaksi.
  (2) Fast travel titik bebas (level-design + game-ui-ux): ketuk
  titik minimap -> snap tile bisa-didarati terdekat maks 6 tile
  (jalan/gang/pelataran didahulukan), hanya daerah dijelajahi
  = lingkaran hub 95 tile + node desa terunjungi (r+24),
  jangkar tetap bukan posisi pemain (anti lompat berantai ke
  puncak berkabut); air/bangunan/pohon ditolak, musuh terlibat
  di asal/tujuan ditolak, konfirmasi + pendamping ikut, aturan
  node lama utuh. (3) Keypad seed layar sentuh (game-ui-ux):
  ketuk panel seed di judul membuka modal keypad angka target
  besar (1-9/C/0/hapus + Batal/Pakai Seed ini), buffer maks 9
  digit, nol depan dibuang, kosong/nol = batal; stepper/Acak/
  ketik desktop tetap, alur konfirmasi dunia baru lama berlaku.
  Bonus fix: pill Peta kini ikut digambar (loop pill 0..3),
  prioritas keset Keluar atas Bicara/Toko di ruangan kecil
  (anti terkunci), daftar toko di-cache per seed. Tes baru:
  ekonomi toko, penghuni/toko deterministik, titik bebas,
  keypad. 47 tes lulus, 0 warning Rust, APK 770.587 byte,
  patch miniquad terverifikasi di .so. Belum di-push. PERLU
  CEK HP: bicara penghuni rumah, beli/jual di warung (papan
  TOKO + marker minimap), fast travel titik bebas valid +
  ditolak (jauh/air), keypad seed dari panel judul.
- 2026-12-12: empat item di luar spek pass lalu dikerjakan dengan
  skill gamedev. (1) Quest sampingan penghuni + escort (rpg state
  machine tersimpan + dialogue-systems pilihan): satu quest aktif,
  deterministik per rumah, bias peran (antar 3 bahan/2 ikan hadiah
  12 koin, usir 3 slime 20+2 bahan, kunjungan 14, antar penghuni
  26+2 bahan; hadiah antar di bawah harga beli ulang = tanpa
  arbitrase), pilihan Terima/Nanti, Ambil Hadiah, Lanjut/Batalkan
  di dialog, objektif di HUD + marker Q minimap. Escort mengikuti
  pemain (steering rintangan pendamping, mundur saat dikeroyok,
  tidak bisa mati, timeout 300 dtk/kalah = pulang, quest tetap,
  mulai lagi dari rumah pemberi; fast travel ditolak saat escort).
  (2) Stok warung terbatas: awal deterministik per warung (nasi
  3-5, ikan bakar 2-4, bahan 6-10, ikan 4-8), tampil di baris
  toko, beli mengurangi, jual menambah sampai cap 24, restock
  +1/item tiap 3 menit waktu main sampai stok awal, tersimpan.
  (3) Fast travel seluruh peta berbayar: daerah dijelajahi gratis,
  di luar itu 15 + 1 koin/20 tile (puncak ~250 tile = 28 koin),
  konfirmasi menampilkan biaya + koin dimiliki, koin kurang/
  air/bangunan/pohon/batu/tempur/dialog/interior ditolak jelas;
  desa belum ditemukan pun bisa dituju berbayar. (4) Peran
  penghuni dari geografi: dekat sungai nelayan, sawah/ladang
  petani, dekat kampus mahasiswa/guru, masjid penjaga, warung
  pedagang; dialog menyebut tempatnya; nama/ada-tidak tetap hash
  lama, peran seed lama bisa berubah mengikuti tempat. Tes baru:
  quest transisi/hadiah/escort, peran geografi; tes toko/peta
  diperluas stok+ongkos. 49 tes lulus, 0 warning Rust, APK
  786.971 byte, patch miniquad terverifikasi di .so. Belum
  di-push. PERLU CEK HP: ambil+selesaikan quest penghuni, escort
  mengikuti, beli sampai stok habis + restock, fast travel jauh
  berbayar + koin kurang, dialog peran per jenis desa.
- 2026-12-12: ponytail-review + fix langsung atas perubahan sejak
  gerbang proyektil/strip (PCG dunia, seed UI, minimap/fast travel,
  interior/penghuni/toko, quest/escort). Must fix: (1) restock
  menghapus stok di atas awal (jualan pemain ke rak hilang),
  (2) hadiah quest memotong bahan >99 jadi 99, (3) loop koin tak
  terbatas quest kunjungan + fast travel gratis -> cooldown quest
  240 dtk per rumah pemberi (tersimpan qcd), (4) tarikan panah
  bocor lewat overlay toko/peta (M) saat tali dilepas di overlay,
  (5) dash/block/parry menyeberang pintu interior + auto-masuk
  saat guard break, (6) escort muncul di dalam rumah tetangga,
  (7) tile keluar 52 bangunan/10 seed terkantong tak terjangkau
  spawn -> pilihan tile keluar menolak tile mati + ukiran gang
  Dijkstra (robohkan rumah tetangga jalan terakhir), reachable_ok
  kini termasuk tile keluar, sweep 200 seed membuktikannya.
  Should fix: timer tempur membeku di overlay peta/toko (guard
  break/skill tidak bisa ditunggu pulih), cache penghuni interior
  (tanpa pindai geografi 37x37 dua kali per frame), ongkos travel
  ke tile sendiri 0, normalisasi stage slay di parse save.
  49 tes lulus, 0 warning Rust, APK 791.067 byte, patch miniquad
  terverifikasi di .so. Belum di-push. PERLU CEK HP: quest
  kunjungan tidak bisa diulang dari rumah sama (cooldown), jual
  bahan ke warung lalu tunggu restock stok tidak menyusut, tahan
  panah lalu buka toko/peta dan lepas tali tidak menembak, dash
  ke pintu rumah, escort keluar rumah desa padat.
- 2026-12-12: 7 Must-fix audit ponytail diperbaiki (skill gamedev
  save-systems/procedural-gen/game-feel/input-systems/game-ui-ux
  + ponytail). (1) Cerita bab tertunda tersimpan (field story di
  save, -1 = selesai; save lama default langsung main): tutup
  aplikasi di tengah cerita -> Lanjut masuk cerita di baris itu.
  (2) Kegagalan save tidak lagi diam: save_now mencoba semua
  folder kandidat, banner "Gagal menyimpan" bila semua gagal,
  has_save hanya true sesudah tulis berhasil. (3) Pintu bangunan
  divalidasi bisa dimasuki (tile selatan pintu bisa diinjak +
  terjangkau spawn; rumah tetangga penutup dirobohkan utuh, gang
  diukir; penempatan menolak pintu menghadap landmark/kampus dan
  footprint menutup pintu landmark/kampus; footprint tidak
  menyentuh cincin perbatasan). (4) Parry frame kasar: state
  sebelum transisi + segmen gerak musuh (lompat 45->22 dalam satu
  frame tetap tertangkis; jendela 0,22 dtk + denting 0,32 dtk
  tidak berubah). (5) Ukiran gang membersihkan seluruh
  footprint rumah roboh (rute gang, sisa rumput) -- tidak ada
  lagi tile rumah tak terlihat; invariant tile<->bangunan di
  sweep. (6) Bitset flood-fill spawn disimpan di dunia (~31 KB):
  tujuan fast travel node/titik bebas, target quest/escort
  (arrival_tile), dan spawn slime wajib terhubung jalan kaki ke
  spawn. (7) .cargo/ masuk .gitignore + BUILD.md baru (toolchain
  Rust/JDK8/SDK34/NDK r26b/cargo-quad-apk, regenerasi vendor,
  Cargo.lock v3); README user tidak disentuh. Dunia seed bawaan
  berubah sedikit (rumah 1583, gang ukiran pintu; gen release
  59 ms). 49 tes lulus (sweep 200 seed kini juga membuktikan
  pintu semua bangunan + invariant footprint; debug sweep lambat
  ~4,5 mnt), 0 warning Rust, APK 795.163 byte, patch miniquad
  terverifikasi di .so. Belum di-push: push berikutnya wajib
  menyertakan .gitignore + BUILD.md dan mengecualikan .cargo/.
  PERLU CEK HP: tutup aplikasi di tengah cerita lalu Lanjut,
  masuk pintu rumah desa padat/masjid/warung, rasa parry saat
  FPS rendah, fast travel ke pusat desa.
- 2026-12-12: 11 Should-fix audit ponytail (8-18) diperbaiki
  (skill gamedev rpg/procedural-gen/input-systems/game-ui-ux/
  audio-design/save-systems + ponytail). (8) Cooldown quest jadi
  daftar per rumah pemberi (maks 32, tersimpan; format qcd lama
  satu entri termigrasi): dua rumah bergantian tidak lagi
  mengakali istirahat quest kunjungan. (9) Masak otomatis hanya
  dari surplus di atas kebutuhan antar quest aktif (bahan/ikan).
  (10) Tutup peta mengunci atk_gate + melepas joystick seperti
  toko; joystick tidak ditangkap selama overlay peta/toko.
  (11) Handler overlay/judul/keypad/pilihan quest maks satu
  ketukan per frame: ketukan kedua tidak mendarat di tombol Ya
  konfirmasi yang baru muncul. (12) Repair node PCG seed+target
  bervariasi per iterasi, iterasi akhir ukir gang Dijkstra dari
  pusat node; pcg_init fallback seed turunan bila reachable_ok
  false (tidak diabaikan diam-diam). (13) Landmark klaster besar
  mencoba offset sekitar pusat node, menolak air/jalan utama,
  tidak hilang di batu; sweep membuktikan jumlah landmark =
  node besar + masjid kampus. (14) Tile pintu solid untuk
  slime/pendamping/escort, bebas hanya pemimpin saat masuk
  diizinkan (guard break/jeda keluar pemimpin pun tertahan);
  dash pendamping + knockback pemimpin pintu tertutup.
  (15) walk_road batas langkah menurut jarak + bias grid dilepas
  ke arah target asli saat dekat: tidak mengorbit/menstempel
  spiral; sweep assert tile jalan+gang < 40.000. (16) Audio:
  cabang SND_AMBIENT eksplisit, indeks tak dikenal senyap pendek,
  mix overlay pakai zip (tidak panic indeks). (17) Tes baru:
  semua karakter frame sprite ada di palet, semua indeks suara
  WAV valid + puncak, cooldown dua rumah, masak vs antar.
  (18) Dump OSM mentah 2,0 MB dihapus (analisis/query/metadata
  tetap). Dunia seed bawaan berubah sedikit (rumah 1603, jalan
  utama 4722 + gang 7024 tile). 49 tes lulus (sweep 200 seed
  nol gagal termasuk assert landmark/batas jalan; debug sweep
  ~4,2 mnt), 0 warning Rust, APK 807.451 byte, patch miniquad
  terverifikasi di .so. Belum di-push. PERLU CEK HP: cooldown
  quest dua rumah bergantian, masak otomatis saat quest antar
  bahan/ikan, tutup peta sambil tahan Serang/joystick, ketuk
  ganda konfirmasi toko/peta, slime tidak menembus pintu rumah.

- Nice-to-have audit Ponytail 19-20 (2026-12-12): (19) ukur dulu
  di host (Rust -O, replika seam murni): scan near_door 1.740
  bangunan ~5 us/frame, collect bangunan terlihat ~1,4 us,
  format HUD x5 ~0,3 us -- semua jauh di bawah 0,1 ms, sesuai
  audit. Win murah saja: near_door hanya dipindai saat Play luar
  ruangan (judul/cerita/dialog nol scan), buffer bangunan
  terlihat dipakai ulang antar-frame (nol alokasi/frame), teks
  HUD + lebar ukur di-cache per nilai tampil (HudCache; banner
  per teks). (20) helper complete_quest (3 jalur: serah/kunjungan/
  escort; banner per jalur tetap) + hit_enemy (5 situs: skill
  pedang/tombak/petir, melee, proyektil; kb/slow/stagger jadi
  parameter), hapus Storage::retain/clear tanpa pemanggil,
  parameter mati panic_strip draw_title, 5 entri palet tak
  terpakai (g/c/N/u/t), ART.md basi diperbaiki (sprite
  pixel-data, NPC 40x56, biome PCG Kampus Hikari). Net
  src+ART -24 baris. Perilaku/angka/teks tidak berubah. 49 tes
  lulus (release; sweep 200 seed nol gagal), 0 warning Rust,
  APK 807.451 byte, patch miniquad terverifikasi di .so. Belum
  di-push. PERLU CEK HP: hadiah quest tiga jalur, feedback hit
  tempur, HUD tidak berubah, judul/dialog mulus.
- 2026-12-12 siang: upgrade besar atas feedback user ("maps gak akurat
  hampir 2x2 km kampus 4, upgrade pixel, proporsi orang-bangunan,
  upgrade karakter") + koreksi user "tetep PCG": dunia tetap PCG seed
  500x500 (sistem/bab/ekonomi utuh), pola inti dituning ke referensi
  OSM 2x2 km Kampus 4 (spine Habibie kurva-S selatan hub lalu ke
  timur laut, Kasmat Lahay diagonal BL->TG, drainase barat, anak
  sungai selatan y~+65, node cincin bias selatan/barat + klaster
  tenggara, TU jarang). Proporsi: hero 58->40 unit (1,25 tile),
  NPC 61->45, rumah min 2 tile lebar, dinding/pintu 34 unit,
  kamera VIEW_H 18->15 tile; hitbox/jangkauan/timing tidak berubah.
  Pixel art: tepi pasir air, marka tepi aspal, batu gang, kilau
  sawah, bangunan berfondasi/tirai/atap berlapis/kubah sabit/kolom
  kampus, pohon kelapa tropis; karakter outline+highlight decoder
  + palet wajah lebih bersih. Preview sprite & peta diinspeksi 2
  putaran. 49 tes lulus, 0 warning, sweep 200 seed nol gagal,
  APK 811.547 byte. Belum push GitHub.
- 2026-12-12 sore: rescale 1 tile = 1 meter atas perintah user
  ("Perkecil rasio tapi 1 tail 1m"), tetap PCG seed + pola
  referensi Kampus 4 UNG 2x2 km. Dunia 2000x2000 tile (2x2 km,
  bukan 5x5 km): grid tile+biome 8 MB + bitset reachable 0,5 MB,
  generate release ~0,21 dtk di host (noise kisi kecil + sumbu
  prahitung, flood tanpa salinan grid, Dijkstra ukiran lokal
  hashmap, minimap downsample 8 m/piksel ~10 ms). Semua parameter
  generator kini meter: node cincin 300-920 m radius 90-170 m,
  jalan utama lebar ~6-7 m, jalan desa ~4 m, gang 3 m spasi
  28/56 m, drainase barat ~6 m, sungai selatan ~10 m, irigasi
  2 m, rumah footprint 8-12x7-10 m (981 rumah seed bawaan),
  masjid 28x20 m, gedung kampus 32-42 m, hub kampus ~320x240 m,
  pohon batang solid kanopi gambar ~6 m tinggi ~8 m. Proporsi
  gambar: hero/NPC 54,5/54 unit = 1,7 m (skala 0,74 dihapus),
  pintu 64 unit = 2 m, dinding rumah 2,4 m atap total ~4,2 m,
  kamera VIEW_H 15 m. Interior = footprint meter apa adanya.
  Angka berubah: ongkos fast travel 15 + 1 koin/200 m (tepi
  dunia ~20 koin), discovery radius node +25 m, explored hub
  350 m/node +80 m, snap titik bebas 16 m, quest visit/escort
  target 250-900 m selesai radius 12 m, HP slime +1 per 300 m
  dari hub, warung/masjid node radius >=135 m. Senjata/timing/
  damage/cooldown/aggro/dash tidak berubah (unit sudah meter:
  tombak 4,7 m, dash 4,6 m, auto-aim panah 19 m); lari
  6,7 m/dtk: desa terdekat seed bawaan 334 m ~50 dtk, hub->tepi
  1000 m ~2,5 mnt, seberang dunia ~5 mnt. Save: field scale=1;
  save lama skala 10 m mempertahankan progres/seed/koin/quest,
  respawn hub, koordinat quest/cooldown dipetakan ke bangunan
  terdekat posisi fisik lama. Sweep: 200 seed di release, 40 di
  debug (generate debug ~3,6 dtk/seed). 49 tes lulus release
  (sweep 200 nol gagal + assert proporsi/lebar jalan/sungai/
  anggaran generate), 0 warning Rust, APK 811.547 byte. Belum
  push GitHub. PERLU CEK HP: proporsi orang vs pintu/rumah/pohon,
  jalan hub->desa terdekat terasa, jangkauan tempur, minimap,
  performa desa padat/hutan, save lama lanjut respawn hub.
- 2026-12-12 sore: kecepatan gerak spek user persis "Lari 1,5 per
  detik, sprint 2,5m perdetik": MOVE_SPEED 215 -> 48 unit/dtk
  (1,5 m/dtk), SPRINT_SPEED 80 unit/dtk (2,5 m/dtk). Sprint =
  joystick mentok tepi (magnitudo >0,9, ramp halus 1,5->2,5 di
  10% terakhir, analog proporsional di bawahnya, lari penuh di
  0,9) atau Shift ditahan (keyboard; dash keyboard kini I saja +
  tombol, Shift tidak lagi dash); tanpa drain stamina; tidak
  sprint saat block/tarik panah/guard break (skala lambat lama
  proporsional). Animasi: fase langkah dari panjang langkah
  0,63->1 m, lean/squash/sway/anim dinormalisasi sprint, debu
  kaki saat sprint (>2 m/dtk). Koherensi: pendamping ikut
  255/360 -> 96/128 unit/dtk (3/4 m/dtk, di atas sprint),
  escort 255/150 -> 112/96; musuh wander puncak 62 -> 32,
  chase puncak 100+14/bab -> 48+6/bab (rata-rata antar-hop
  ~setengah puncak: bab awal 0,75 m/dtk lari biasa bisa lepas,
  bab akhir 1,7 m/dtk harus sprint, sprint selalu menang),
  brute x0,72 tetap; lunge 330+18/bab cap 460 -> 175+8/bab cap
  240, brute 300 -> 170, WINDUP_R 135 -> 96 unit (3 m) supaya
  terjangan mendarat dalam durasi Lunge 0,42 dtk dan denting
  parry 0,32 dtk tetap terpicu (tes cue simulasi hijau);
  ambang peringatan kontak closing 45 -> 18; ring spawn slime
  min 500 -> 460 unit. Senjata/timing/damage/cooldown/dash/
  parry/block/proyektil identik. Pacing jujur: desa terdekat
  334 m = ~223 dtk lari / ~134 dtk sprint, hub->tepi 1000 m
  sprint 400 dtk, seberang dunia sprint 800 dtk; perjalanan
  jauh ditutup fast travel (gratis daerah dijelajahi, berbayar
  di luarnya), kecepatan tidak dinaikkan diam-diam. Tes baru
  kecepatan persis 48/80 + threshold/gate sprint + catch-up
  pendamping/escort + rasio musuh + terjangan mendarat/sprint
  menghindar: 50 tes lulus release (sweep 200 seed nol gagal),
  0 warning Rust, APK 811.547 byte, patch miniquad terverifikasi
  di .so. Belum push GitHub. PERLU CEK HP: rasa jalan vs
  sprint, ambang tepi joystick, lepas dari slime bab awal/akhir,
  escort/pendamping mengikuti sprint.

## Fase 1 PLAN-3D (2026-12-12): skala 1:2, hapus map lama, lari 2 m/dtk
- Dunia 1000x1000 tile (1 tile = 1 m, 1x1 km mewakili 2x2 km Kampus 4),
  tetap PCG pola sama; parameter spasial diskala setengah: node radius
  45-85 m, rumah 4-6x4-5 m, masjid 14x10, gedung kampus 16-21 m,
  jalan utama 3-3,5 m, sungai ~5 m, hub ~165x120 m, kolam 36x18 m.
  Orang 1,7 m/pintu 2 m/dinding tidak ikut setengah (kompresi JRPG).
- Lari 2 m/dtk (64 unit), sprint 3,5 m/dtk (112) default plan;
  pendamping 4/5, escort 4,5/4, slime wander puncak 1,3, chase
  puncak 64+8/bab (rata-rata bab awal 1, akhir 2,25), lunge
  220+10/bab cap 300 brute 215; parry/denting/senjata identik.
- Save scale=2; save lama respawn hub, progres/koin/quest utuh,
  koordinat quest/cooldown dipetakan (scale1 x1/2, scale0 x5).
- Seed bawaan: gen 63 ms host, 14 node, 1051 rumah, 5 masjid,
  node terdekat 166 m (83 dtk lari / 48 dtk sprint), hub->tepi
  500 m sprint 143 dtk, seberang 1000 m sprint 286 dtk.
- Ongkos travel 15 + 1/100 m, discovery +13 m, explored hub 175 m,
  quest target 125-450 m, HP slime +1/150 m.
- 50 tes lulus release (sweep 200 seed nol gagal konektivitas/
  pintu/footprint), 0 warning Rust, APK 815.643 byte, patch
  miniquad terverifikasi di .so. Belum push GitHub.
- PERLU CEK HP: pola rapat inti Kampus 4, lari vs sprint, desa
  terdekat ~48 dtk sprint, proporsi orang vs pintu/rumah, save lama
  Lanjut di hub, minimap/fast travel/quest.

## Fase 2 PLAN-3D (2026-12-12): gedung & grafik 2D siap 3D
- Atlas tekstur prosedural baru `src/atlas.rs`: 256x128, 32 sel
  32x32 (tanah/jalan/sawah/air/dinding/atap/kayu/batu/pintu/
  jendela/kubah/aksen/tenda), deterministik, nearest, UV inset
  setengah texel untuk mesh Fase 3. Tanah + dinding + fondasi +
  pintu + jendela 2D bertekstur atlas, detail prosedural di atas.
- Data tinggi per bangunan (wall_h/roof_h meter, hash koordinat,
  tanpa menggeser RNG layout): rumah 2,3-2,7/1,3-1,9, gudang
  2,6-3,0/0,8-1,1, masjid 3,2-3,8/2,2, kampus 3,8-4,4
  (utama 6,4)/0,5. grid_hash ikut gaya+tinggi.
- Varian: rumah 12 gaya (5 dinding x pelana/perisai/datar +
  gudang seng pintu geser X), warung tenda garis + peti, masjid
  kubah 3 warna + drum + menara kiri/kanan, kampus aksen
  biru/teal/marun + kolom + papan nama berbingkai.
- Preview sheet diinspeksi 2 putaran skala HP: kubah dipersempit
  + ditinggikan, parapet atap datar ditipiskan, tenda warung
  diturunkan, checker rumput dilembutkan, bayangan sisi
  disempitkan. Bug ditemukan tes: varian hanya genap (korelasi
  paritas hash) -> finalizer SplitMix di building_style.
- 51 tes lulus release (sweep 200 seed nol gagal + assert
  tinggi/varian/atlas), 0 warning Rust. Renderer tetap 2D,
  gameplay/save tidak berubah. Belum push GitHub.
- PERLU CEK HP: jenis gedung terbaca dari jauh, palet menyatu,
  tile berulang tidak mengganggu, performa desa padat.

- 2026-12-12: Fase 3 PLAN-3D dieksekusi (Opsi A voxel Minecraft
  versi RPG pixel, arahan user). Modul baru `src/render3d.rs`:
  chunk mesh 32x32 m dari grid PCG yang sama (tanah/jalan/sawah/
  air -0,28 m + tepi pasir/jembatan dek kayu/bukit batu voxel/
  pohon kanopi kotak + kelapa/pagar/sumur/bunga voxel), gedung
  kotak dari data tinggi Fase 2 (dinding per meter muka selatan,
  pintu/jendela, atap pelana/perisai/datar, kubah masjid
  bertingkat + menara, slab kampus + kolom, tenda warung),
  tekstur atlas Fase 2 nearest, arsiran sisi tetap. Kamera
  miring ~55 derajat tanpa orbit mengikuti cam smoothing lama,
  fog shader 34-74 m (gagal compile = pipeline bawaan, tanpa
  crash), langit biru. Hero/pendamping/NPC/escort billboard
  pixel sprite lama + bayangan blob; slime kubus voxel squash
  per state + mata + tanduk brute + "!" alert; proyektil kubus
  kecil. Toggle pill "3D: Nyala/Mati" + tombol V, bawaan nyala;
  interior + HUD/minimap/dialog tetap 2D overlay. Logika,
  angka gameplay, save tidak berubah. Performa host release:
  bangun chunk 0,045 ms, ~5,8-6,7 ribu vertex/chunk, 9 chunk
  terlihat ~54 ribu vertex/27 ribu segitiga, 11 draw call dunia.
  52 tes lulus (baru: mesh deterministik/batas/indeks/cakupan/
  galian/warung), sweep 200 seed nol gagal, 0 warning Rust,
  APK 840.219 byte. Belum push GitHub.
- PERLU CEK HP (gerbang Fase 3): kamera miring enak/pusing,
  gedung/jalan/sungai terbaca, FPS desa padat + hutan, panas
  HP 10 menit, billboard tidak tenggelam/melayang, toggle 2D/3D
  + sentuh agresif tanpa crash (screenshot strip merah bila ada).

- 2026-12-12: Item dilewati Fase 3 dikerjakan dengan skill
  gamedev = Fase 4 + Fase 5 PLAN-3D. Efek tempur voxel 3D:
  busur slash katana mengikuti combo + ghost arc (emas saat
  counter), garis tusuk tombak sepanjang SPEAR_REACH, garis
  bidik + cincin target tarikan panah, orb sihir berhalo +
  jejak, petir direka vertikal dari partikel baut + cincin
  sambarannya, cue parry cincin emas menyusut + "!" voxel
  sinkron denting 0,32 dtk, busur guard selebar kerucut depan
  + bubble sihir + tameng Muse, bintang guard break, cincin
  ECS di tanah, partikel kubus, afterimage dash billboard,
  telegraph windup oranye + busur arah, bintang slow, jejak
  volley emas pendamping, pelampung + tali pancing. Senjata
  terlihat di tangan hero + pendamping untuk keempat senjata
  (katana/tombak/busur+tali+anak panah/tongkat+orb berdenyut),
  pose billboard penuh sama seperti 2D (dash/skill/ancang/
  tebas/guard/hurt/jalan/idle + bob), ganti senjata/karakter
  langsung berubah. Interior 3D voxel cutaway: dinding utara
  2,6 m + jendela, samping 1,7 m, selatan 0,85 m, perabot
  rak buku, karpet, keset + kusen pintu, meja warung +
  dagangan; penghuni/pedagang billboard pose bicara/gestur,
  pendamping ikut masuk, escort tetap di luar, label nama/
  "!"/Keluar terproyeksi; aturan masuk/keluar/save sama.
  Label overlay terproyeksi: nama NPC + "!", TOKO, Q quest
  (emas siap/ungu), Q escort, callout pendamping, COUNTER!,
  kilat parry, "!" gigitan pancing. Kedip kebal alpha 0,55
  (di atas discard 0,45 shader fog: tembus, bukan hilang).
  Semua efek digabung ke 2 mesh entitas yang ada: draw call
  dunia tetap 11. Timing/angka gameplay/save tidak berubah.
  Renderer 2D + toggle TIDAK dihapus (Fase 6, menunggu
  verdict gerbang Fase 3 dari HP). 53 tes lulus (baru: mesh
  senjata/slash/interior/proyeksi label), sweep 200 seed nol
  gagal, 0 warning Rust, APK 856.603 byte. Belum push GitHub.
- PERLU CEK HP: efek tempur terbaca (slash/tombak/panah/
  sihir/petir/cue parry), senjata terlihat di tangan saat
  idle/jalan/serang/ganti, interior 3D masuk/keluar tanpa
  terjebak (rumah/masjid/kampus/warung), FPS + panas,
  toggle 2D/3D tetap aman.
- BUG HP 2026-12-12 (screenshot user, seed 91888241): dunia 3D
  putih semua, pita langit biru, hero siluet putih. Akar:
  shader fog kustom tidak membagi atribut color0 (Byte4
  0..255, tidak ternormalisasi) dengan 255 seperti shader
  bawaan macroquad -> warna vertex ~255x -> clamp putih.
  Fix ponytail-review + gamedev: color0/255.0, fog dihitung
  per-vertex (varying posisi mediump Mali kehilangan presisi
  di koordinat ~500 m), pill Kidal/Tombol/Peta/3D pindah baris
  kedua di bawah panel atas (sebelumnya menimpa panel bab di
  aspek HP), banner turun + latar lebih pekat, seed berlatar
  gelap, glyph bullet (tidak ada di font, tampil kotak)
  diganti "-". Tes regresi shader + layout HUD anti-overlap
  4 aspek. 54 tes lulus release, sweep 200 seed nol gagal,
  0 warning Rust, APK 856.603 byte, shader terverifikasi di
  .so. Renderer 2D + toggle tetap dipertahankan.
- PERLU CEK HP ULANG: seed 91888241 spawn, dunia berwarna
  (tanah/jalan/gedung/pohon), hero berwarna, pill tidak
  menimpa panel bab, toggle 3D mati/nyala bandingkan.
- FASE 6 PLAN-3D SELESAI 2026-12-12 ("Lanjutkan fasenya"):
  poles/performa/audit + hapus renderer dunia 2D. Voxel 3D
  satu-satunya renderer dunia/interior; toggle pill/V dan
  mode3d dihapus, pill tinggal Kidal/Tombol/Peta. draw() 2D
  (~660 baris), draw_interior 2D, draw_building/draw_npc/
  draw_hero_ghost, biome_colors, TileWorld.visible/items,
  atlas cell_color/draw_cell, world is_tree dihapus (dead code
  yang dibuka penghapusan, 0 warning). Performa terukur host:
  bangun chunk 0,078 ms, chunk 5,8-6,7 ribu vertex, 9 chunk
  terlihat ~54 ribu vertex/27 ribu segitiga, 11 draw call
  dunia; mesh ruangan interior kini di-cache per bangunan
  (sebelumnya dibangun ulang tiap frame), buffer builder
  entitas dipakai ulang antar-frame, clone callout per frame
  dihapus. Shader fog color0/255 dipertahankan + tes kunci.
  Ponytail review+audit era 3D: temuan Must/Should yang
  ditemukan (alokasi per frame interior/entitas, dead code
  renderer ganda) diperbaiki langsung; tidak ada temuan
  gameplay/save baru. 54 tes lulus release, sweep 200 seed
  nol gagal, 0 warning Rust (7 deprecation Java toolchain),
  APK 815.643 byte, alignment terverifikasi, patch miniquad
  di .so. PLAN-3D semua fase selesai. Belum push GitHub.
- PERLU CEK HP FINAL: dunia 3D berwarna (seed 91888241),
  tempur/interior voxel, FPS + panas 10-15 menit, HUD pill
  3 tidak tumpang tindih, save lama Lanjut utuh.
- PETA PADAT + WARGA AKTIF + PAKAIAN 2026-12-12 (screenshot
  seed 91888241: "Maps bug, karakter bug 2d, maps kosong,
  Tambahkan lokasi ada npc aktif, buat lebih padat, npc
  berinteraksi seperti rdr 2 versi RPG, pakaian juga ganti"):
  akar pita biru = kapasitas batch default macroquad
  (10000 vertex/5000 indeks) memotong mesh chunk ~10 ribu
  indeks di tengah -> separuh chunk hilang, langit terlihat
  melintang di tanah. window_conf kini 60000/100000 + skirt
  tanah radius 96 m menutup sudut pandang/fog 74 m; tes
  regresi cakupan vs fog vs kapasitas. Karakter billboard
  diganti orang voxel 3D (kepala/badan/lengan/kaki berkotak,
  ayun jalan, pose serang/skill/block/dash/kerja, senjata di
  tangan, ~1,8 m) untuk hero/pendamping/NPC/escort/penghuni.
  Kepadatan seed default: rumah 1051->1451, pohon
  4803->8713, prop lampu/papan/sumur/lapak/gerobak/peti/
  pagar/rumput/tanaman sawah. Lokasi aktif bernama (POI):
  pelataran/gedung/kolam/halaman masjid/pasar kampus, sawah,
  pasar/alun-alun + halaman masjid + sawah + warung tiap
  desa; label nama dekat pemain + titik hijau di minimap.
  Warga aktif 8 hub + 5/desa (78): jadwal jam dunia
  (1 hari = 12 menit main, mulai 07.00) jalan rumah/pasar/
  masjid/sawah/kampus/kolam/warung/plaza, animasi kerja
  (cangkul/pancing/buku/sapu/dagang), interaksi dekat
  Sapa/Tanya/Bantu (beri 1 bahan/ikan)/Ejek, mood per warga
  + reputasi per desa -20..20 tersimpan; rep >=8 warga ramah
  + petunjuk lokasi persis, rep <=-8 warga kesal/kabur dan
  sapa tidak memperbaiki (bantu yang memperbaiki), toko/
  quest tetap buka. Pakaian: 4 per hero (30/60/100 koin,
  kosmetik, beli sekali di warung, ganti gratis di lemari
  rumah/tombol O), tersimpan; NPC variasi pakaian per peran.
  58 tes lulus release, sweep 200 seed nol gagal, 0 warning,
  chunk terpadat sampel 9516 vertex/14274 indeks (cap
  60000/100000), bangun chunk 0,075 ms host, APK 856.603
  byte. Belum push GitHub.
- PERLU CEK HP: seed 91888241 pita biru hilang, karakter
  voxel terbaca + pose senjata, lokasi padat berlabel,
  sapa/tanya/bantu/ejek warga (kabur/kesal), beli+ganti
  pakaian lalu tutup-buka aplikasi, FPS/panas.
- Item dilewati + suara HD realistis (2026-12-12): mesin audio
  ditulis ulang stereo 44,1 kHz sintesis kode tanpa aset --
  harmonik, noise terfilter sweep, partial logam, vokal forman
  warga, reverb ruang, soft-clip puncak -1 dB, lebar Haas.
  83 suara: tempur per senjata (katana/tombak/busur tarik-lepas/
  orb/petir/parry/block/guard break/dash), langkah per
  permukaan (rumput/tanah/aspal/kayu/air-sawah), pancing
  lempar/gigitan/tangkap, masak/makan, koin, quest, UI, suara
  warga Sapa/Tanya/Bantu/Ejek/kabur/gumam (2 nada x 3 pan,
  redaman jarak), lapisan ambient per tempat/waktu (siang
  burung+angin, air sungai/kolam, pasar gumam, masjid tenang,
  malam jangkrik) + ducking dialog/toko/peta. Generasi 0,55 dtk
  host release, total 13,81 MB WAV di memori. Overlay performa
  pill FPS/F3 (FPS, frame ms, worst, chunk, vertex, draw),
  mati bawaan; hotspot HUD diperbaiki (cache baris jam,
  rep_near tanpa clone). Profil host: 9 chunk hub 78.220
  vertex, bangun 0,065 ms/chunk. Pakaian escort/penghuni:
  identitas peran+desa (corak warna desa), orang sama sama
  pakaian di interior/escort/luar. Reputasi memengaruhi harga
  beli warung: rep >=8 -15%, rep <=-8 +25%, jual tetap,
  pakaian tetap; tanpa arbitrase dites semua rep -20..20;
  alasan harga tampil di header toko. 59 tes lulus release,
  sweep 200 seed nol gagal, 0 warning Rust, APK 877.083 byte.
  Belum push GitHub.
- PERLU CEK HP: realisme suara per kategori + headphone stereo,
  sapaan warga pan kiri/kanan, ambient pasar/masjid/sungai/
  malam, overlay FPS angka desa padat + efek ramai (lapor
  FPS/ms/worst), harga warung desa ramah vs marah, startup
  tidak lama, FPS/panas 10-15 menit.
- Ponytail review + skill gamedev atas build suara HD (2026-12-12):
  Must/Should diperbaiki -- ducking ambient kini benar-benar jalan
  saat overlay peta/toko/sosial (update_ambient pakai raw_dt,
  dipanggil di cabang overlay; duck juga saat Story), kebocoran
  input overlay ditutup (pill/joystick/tombol M tidak tembus
  panel sosial/toko, timer tempur membeku juga di panel sosial),
  ingatan sosial warga (mood + anti-farm greet/help per hari)
  tersimpan di save (field social=, parse defensif ter-clamp),
  warga desa tanpa kolam/kampus tidak lagi teleport ke POI hub
  (fallback aktivitas lokal pasar desa/rumah), langkah kaki lari
  normal 64 unit/dtk kini bunyi (ambang 32) dan suara air hanya
  di tile air/sawah, anti-stuck warga reset saat bergerak, kabur
  meluncur per sumbu, panel Sapa tidak terbuka untuk warga kabur,
  cooldown suara warga anti-spam, clone rep/dialog per frame
  dihapus, estimasi draw overlay dari cap batch, dead code
  test-only (noise_sfx, wrapper shop_trade) dihapus. 60 tes
  lulus release, sweep 200 seed nol gagal, 0 warning.
- PERLU CEK HP (review): buka peta/toko/panel sosial ambient
  meredup lalu pulih, pill tidak tembus panel, sapa warga lalu
  tutup-buka aplikasi reputasi tidak bisa difarm hari yang sama,
  nelayan/guru desa tetap di desa pagi hari, langkah lari bunyi.
- Nice to have review (2026-12-12): (13) volume manual -- pill
  Suara (atau V) membuka panel pause-lembut 4 slider bus
  master/musik-ambient/efek/suara warga per 10% + mute, gain
  kuadrat slider (audio-design), tersimpan field vol= defensif,
  default 100% = level lama, ducking tetap relatif ke slider,
  umpan balik suara per bus, keyboard panah+Enter. (14) startup
  audio: musik/lapisan ambient/suara warga sintesis 22,05 kHz
  (isi <6 kHz; efek tetap 44,1 kHz), 40 suara tertunda
  (36 warga + 4 lapisan non-siang) digenerasi 1/frame sesudah
  judul tampil. Terukur host: total WAV 13,81 -> 8,48 MB,
  generasi semua 554 -> 417 ms, blocking startup 269 ms
  (43 suara esensial). Seam loop ambient dites mulus.
  (15) overlay FPS: worst = frame terburuk jendela tetap
  1 detik (ms tanpa cap), panel 3 baris pindah ke sisi
  joystick di bawah pill, dites tidak menyentuh joystick/
  tombol aspek 4:3..20:9 kedua mirror tombol terbesar.
  61 tes lulus release, sweep 200 seed nol gagal, 0 warning.
- PERLU CEK HP (nice to have): panel Suara stepper/mute +
  tutup-buka aplikasi volume tetap, startup terasa lebih
  cepat, loop ambient tanpa klik/putus, sapaan warga tetap
  jelas, overlay FPS worst + posisi tidak menutup kontrol.
- Pass pixel art + alam padat (2026-12-12, user: desain/grafik
  masih AI slop, map hampa, tambah aset bervariasi bambu/jati/
  pohon tinggi/gunung/air, suara realistis, "Game pixel art
  sekali lagi"): atlas pixel-art ditulis ulang (48 sel, cluster
  2x2, palet ramp terbatas 75 warna, dither transisi, foliage
  alpha bidang silang), spesies pohon beraturan geografi
  (bambu dekat air 282, jati 2795, pinus 390, mangga 2069,
  beringin 333, trembesi 1080, kelapa 369; pohon total
  8713 -> 12407 seed default), danau tenggara + tebing air
  terjun (49 titik), sungai lebih lebar (air 18780 tile),
  gunung berstrata (batu 8094 tile, puncak > 6 m), scatter
  padang, wajah/pola baju pixel, teras+lis+rumbia bangunan.
  Optimasi: culling muka tersembunyi (selatan bangunan, sisi
  gunung), tanah bawah bangunan tidak digambar, sprite silang
  8 vertex ganti kubus scatter; chunk terpadat sampel
  9516 -> 10348 vertex walau pohon +42%, bangun ~0,11 ms/chunk
  host. Suara: 4 lapisan ambient alam baru (bambu berdesir+
  ketuk ruas, hutan jati, angin gunung, air terjun) terpicu
  kedekatan aset, bus musik + ducking sama, tertunda;
  87 suara, 9,83 MB WAV, esensial startup tetap 43 suara.
  62 tes lulus release, sweep 200 seed nol gagal, 0 warning.
- PERLU CEK HP (pixel art/alam): tampang kohesif tidak slop,
  bambu tepi sungai/danau, tegakan jati hutan, pinus gunung,
  danau+air terjun tenggara, map terasa padat, FPS overlay di
  hutan/pasar, lapisan suara bambu/hutan/gunung/terjun terdengar.
- SELESAI (upgrade engine + versi 0.5, arahan user "Upgrade
  engine rust dan naik ke versi 0.5 dengan skill game dev"):
  rustc/cargo 1.100.1 = stable terbaru (rustup check), macroquad
  0.4.16 + miniquad 0.4.11 patch = terbaru crates.io (0.5 belum
  ada), cargo update 0 paket naik. edition 2024 teruji migrasi
  1 baris + 62 tes lulus tetapi ditolak parser cargo-quad-apk,
  jadi edition tetap 2021 (alasan di Cargo.toml + BUILD.md).
  Profil release LTO fat + codegen-units 1 + strip: APK
  897.563 -> 823.835 byte. Game 0.2.0 -> 0.5.0, badge v0.5.0
  layar judul, versionName APK 0.5.0, save lama tetap termuat
  (format save tidak berubah). 62 tes lulus release, sweep 200
  seed nol gagal, 0 warning, alignment + patch miniquad + shader
  fog terverifikasi di APK/.so.
- PERLU CEK HP (v0.5): badge v0.5.0 di judul, Lanjut save lama,
  sentuh agresif tanpa crash, FPS overlay tidak mundur.
- SELESAI (item dilewati upgrade engine + "Upgrade engine game
  ke versi terbaru stabil"): cargo-quad-apk 0.1.4 = terakhir di
  crates.io dan parser-nya menolak edition 2024; cargo-apk/
  xbuild jalur NativeActivity tidak cocok miniquad (tidak ada
  ANativeActivity_onCreate). Diganti tools/build-apk.sh resmi
  (cargo cdylib + javac + aapt2 + d8 + zipalign + apksigner),
  manifest/dex/signer identik keluaran lama. Edition naik
  2024 (quad_main #[unsafe(no_mangle)] di main.rs, lib.rs
  include main.rs). Toolchain stable terbaru: rustc 1.100.1,
  macroquad 0.4.16/miniquad 0.4.11 patch (terbaru crates.io),
  49 dependensi 0 naik, NDK r30, build-tools 37, platform
  37.1, JDK 25 LTS (zip resmi sha1 terverifikasi; sdkmanager
  gagal proxy Java, unduh langsung dl.google.com). Profiling
  host (tes profil_frame_host, diabaikan bawaan): generate
  ~76 ms, chunk terpadat 12.586 vertex bangun 0,104 ms, hutan
  0,109 ms, gunung 0,085 ms, hub 0,082 ms, 9 chunk terpadat
  99.490 vertex bangun 0,87 ms hanya saat pindah chunk, mesh
  entitas 0,010 ms/set — semua jauh di bawah budget 16,67 ms,
  tidak ada hot spot untuk diperbaiki. FPS/panas HP tetap
  verdict overlay FPS user.
- PERLU CEK HP (engine terbaru): install di atas APK lama
  (signer sama), judul v0.5.0, Lanjut save lama, sentuh
  agresif, FPS overlay desa padat/hutan/gunung + panas
  10-15 menit, laporkan FPS/ms/worst.

- Suara referensi MyInstants (2026-12-12): lisensi situs hanya personal nonkomersial + unggahan user berhak cipta, jadi TIDAK ada file yang di-embed; pilihan generik terbaik per kategori (pedang, parry, tombak, panah, petir, koin, air, burung/hutan, pasar, jangkrik) jadi target timbre/ritme, sintesis orisinal disesuaikan. Detail + URL di SOUNDS.md. NPC tetap forman, masjid tanpa rekaman religi.

- Suara rekaman asli berlisensi bebas (2026-12-12): user
  menegaskan game pribadi nonkomersial, boleh platform lain.
  File MyInstants tetap TIDAK di-embed (lisensi akses personal
  saja, repo publik). 39 suara asli CC0/CC-BY ter-embed OGG
  (Kenney RPG/Impact/UI/Jingles, rubberduck 80 RPG/100 SFX/
  splash-slime, Thimras park ambiences, Wolfgang_ jangkrik,
  StarNinjas keramaian+kunyah, pyranostudios whoosh,
  artisticdude swish, kurt air terjun CC-BY 3.0): senjata,
  parry/block, petir, langkah 5 permukaan, koin, quest,
  pancing, masak, makan, ambient burung/sungai/pasar/malam/
  bambu/hutan/gunung/air terjun. Kredit per file di SOUNDS.md.
  Tetap sintesis: musik, cue parry pitch presisi, suara warga
  forman, ambient masjid. Aset OGG 829 KB, APK 1.516.179 byte,
  63 tes lulus. PERLU CEK HP: suara asli terdengar, ambient
  loop mulus, bus/ducking, startup.

- Suara pushable sebagai teks (2026-12-12): snapshot push
  GitHub menolak file biner (`assets/sfx/snd00.ogg is not
  UTF-8`), jadi 39 OGG rekaman asli dikonversi base64 ke
  `src/sfx_data.rs` (@generated `tools/gen-sfx-data.py`,
  checksum FNV-1a64 per suara dites) + decoder kecil di
  `audio.rs` tanpa dependensi baru; `assets/` dihapus +
  di-gitignore, kredit CC0/CC-BY tetap di SOUNDS.md. Byte
  hasil decode SHA-256 identik 39/39 dengan OGG asli,
  perilaku runtime sama (bus/deferred/fallback sintesis/
  indeks tak dikenal senyap), 63 tes lulus. Clone segar
  compile tanpa assets; push cukup sertakan src/sfx_data.rs
  + tools/gen-sfx-data.py + SOUNDS.md, JANGAN assets/.

- Remake art Codixel (2026-12-12): semua karakter (Muse/Hana/
  pendamping/NPC hub/warga per peran/escort/penghuni/slime/
  brute + outfit), senjata, efek skill, HUD, dan tombol
  diremake dari preview `art-preview/` (pixel.js, diinspeksi +
  diiterasi) diterjemahkan ke voxel/atlas 56 sel. Tombol tiga
  kolom jempol (Serang r60 sudut bawah, baris atas di bawah
  pill), ikon pixel + cincin warna fungsi, bar HP/stamina
  bersegmen. Gameplay/timing/ekonomi/save tidak berubah;
  63 tes lulus (layout tanpa tumpang tindih 4:3-20:9 kedua
  cermin, palet/cluster atlas), sweep 200 seed, 0 warning,
  APK 1.544.851 byte v0.5.0. PERLU CEK HP: keterbacaan
  karakter/senjata/efek, jangkauan jempol tombol baru, mode
  kidal, salah sentuh.
- Karakter v2 anti-AI-slop (2026-12-12): redraw per karakter
  48x72 + preview 2 ronde iterasi, atlas 64 sel peta authored,
  voxel bertaper; 63 tes, sweep 200 seed, 0 warning, APK
  v0.5.0 terbangun ulang. PERLU CEK HP + verdict preview user.
- Revisi HUD (2026-12-12, permintaan user): pill tengah atas
  dihapus. Pojok atas berlawanan panel HP: Peta satu ketuk +
  Pengaturan roda gigi (panel pause lembut berisi info bab/
  pelajaran + seed, Kidal, ukuran Tombol, FPS/performa, Suara).
  Panel bab tidak lagi selalu tampil di HUD; seed/jam/objektif
  di bawah tombol pojok. Switch Karakter pindah ke bawah panel
  HP (kiri; kidal panel HP + switch cermin ke kanan, joystick
  kanan, pojok kiri atas), radius tetap 42. Tombol Senjata
  menjadi Tas: ganti senjata HANYA dari Tas/equipment (panel
  pause lembut: 4 senjata, alat Tanpa/Pacul/Sekop, pakaian
  pemimpin; Q/Tab/B membuka Tas, bukan siklus senjata; Tas
  tidak bisa dibuka di tengah tebasan/dash/block/guard-break,
  membuka membatalkan tarikan panah). Tombol Gali dihapus dari
  bawaan: muncul hanya bila Pacul (25 koin) / Sekop (40 koin)
  terpasang dari Tas; alat beli sekali di warung (harga ikut
  reputasi, langsung terpasang, tidak bisa dijual), mekanik
  gali tidak berubah, kepemilikan+terpasang tersimpan
  (save lama = tanpa alat, senjata lama tetap). Warung 10 baris
  dipadatkan muat layar 480 (dulu 8 baris meluber). Layout
  dites 4:3-20:9 kedua cermin + panel; preview HUD Codixel
  diperbarui + diinspeksi. PERLU CEK HP: jangkauan switch
  Karakter/Tas/Pengaturan, kidal cermin, alur beli-pasang
  alat -> Gali muncul, ganti senjata dari Tas saat tempur.
- Remake environment Codixel (2026-12-12): preview tile+scene
  4 frame diiterasi, atlas 72 sel peta authored env_map
  (tanah/air/dinding/atap/kanopi bukan speckle), sel api/daun/
  asap/bara/spanduk/jemuran/tanah aus/paving batu. Lapisan
  nature_fx cap 420: daun jatuh spesies+gust, arus/buih/riak
  air, air terjun+kerikil, api unggun/tungku/lentera+ bara+
  pijar, asap dapur, spanduk/jemuran/ember sumur, air mancur
  pelataran, debu lari, retak brute, percik parry, kunang/
  serbuk sari, burung. Marka jalan, plaza dua paving, tanah
  aus pintu, langit/malam per jam. Gameplay/save tidak berubah.
  PERLU CEK HP: kohesi tanah, gerak air, daun/angin, api/
  listrik/tanah, desa malam, FPS overlay.
- Remake bangunan+gunung Codixel (2026-12-12): preview fasad/
  profil 2 ronde, desain rumah plester/papan/bata + tiang sudut
  + jendela berdaun/lengkung + ventilasi gable + cerobong +
  papan nama warung/kampus + balkon menara, atlas 80 sel.
  Gunung punggungan lattice kontinu puncak-pelana, band
  puncak/strata/vegetasi/scree, pinus bahu. 66 tes, sweep
  200 seed, chunk terpadat 13.514 vertex bangun 0,116 ms.
  PERLU CEK HP: fasad terbaca, siluet gunung landmark, FPS.
- Perbaikan penempatan environment (2026-12-12, Codixel +
  gamedev level-design/procedural-gen/create-game-assets):
  diagnosis peta overhead + statistik, lalu jalan hierarki
  (aspal>konektor tanah>jalan desa/alun-alun>cabang gang),
  konektor menempel poliline jalan utama, spine ganda hub
  dihapus, rumah di sepanjang jalan desa, sawah petak 30x22 m
  di luar inti desa + irigasi hanya dalam sawah, rumput petak
  16 m tanpa checkerboard + bahu hierarki, pohon rumpun grove
  + clearing + jarak batang + zona spesies ketat. Seed default:
  gang 37.646->18.800 tile, ujung buntu jaringan 447->172,
  sawah 98.970->42.803, pohon 12.407->13.870 (0 menempel
  jalan/bangunan/pintu di luar hub), rumah 1.446->1.320.
  Dunia seed sama bergeser dekorasi/rumah; progres/quest/save
  tetap, posisi terblokir respawn aman (logika lama). Preview
  art-preview/peta-penempatan.png + zoom hub/desa/sawah/hutan.
  PERLU CEK HP: ikuti jalan desa->konektor->aspal, transisi
  rumput/hutan/sawah, zona pohon, kejelasan desa/alun-alun.
- Ambient hidup: patchwork tanah desa diperbaiki, hewan
  ambient (ayam/bebek/kambing/kucing/anjing/katak/kupu/
  capung/ikan), rumput goyang+menyibak, kilau air, pijar
  lampu senja + cahaya jendela malam. 68 tes.
- Layout diperbagus: grid tombol 3 kolom tanpa singgungan
  di semua ukuran, pojok Peta/Pengaturan label muat, chip
  seed ke Pengaturan, prop desa tepi saja + lampu jalan
  berirama. Preview art-preview/layout.png. 68 tes.
  PERLU CEK HP: jangkauan jempol grid baru, kidal, Besar.
- Desa hidup + laut selatan: identitas 6 jenis desa, warga
  78->138 (anak/lansia/pekerja khas), prop+gerbang spanduk,
  laut selatan 19,87% + desa nelayan pesisir wajib
  (dermaga/mercusuar/perahu/camar/kepiting). Preview
  art-preview/desa-hidup.png + pesisir-selatan.png. 69 tes.
  PERLU CEK HP: kunjungi desa nelayan pesisir + 2 jenis lain,
  hidup siang/sore/malam, dermaga+pancing, FPS overlay.
- Naik perahu (permintaan user): perahu nelayan desa GRATIS
  tertambat di sisi ujung dermaga (bukan beli/sewa, tanpa
  arbitrase); tombol konteks Naik Perahu, pendamping duduk
  di bangku haluan, joystick berlayar maks 5 m/dtk dengan
  akselerasi/drag/belok lambat, lambung 5 titik sampel hanya
  di air + meluncur di pantai/dermaga/batu (tidak terdampar).
  Di perahu: Turun dekat dermaga/pantai/pulau, Pancing di
  tengah laut; serang/skill/parry/dash/Bantu mati, slime
  tidak bisa mencapai air (tanpa farming aman), escort tidak
  bisa naik, perjalanan cepat ditolak sampai turun. Posisi +
  status naik tersimpan (bangun di perahu aman; rusak =
  tambatan). 3 pulau kecil + pelampung merah-putih di laut
  selatan, penanda Perahu di peta. Preview
  art-preview/perahu.png. 70 tes.
  PERLU CEK HP: naik di dermaga, berlayar+belok+nabrak
  pantai, pancing tengah laut, turun di pulau, tutup-buka
  aplikasi di perahu.
- Revisi art perahu v2 (verdict user atas preview v1):
  jukung cadik ganda lambung teal berplank + layar lateen
  berjahitan, atlas +2 sel (82), perahu tambat ambient
  disamakan. Preview art-preview/perahu-v2.png (3 ronde).
  Mekanik/save perahu tidak berubah. 70 tes.
  PERLU CEK HP: perahu tertambat + berlayar semua arah
  terbaca, label Naik Perahu muat.

- 2026-12-12 Linux Arch + keyboard: binary native x86_64
  1280x720 resizable, F11 layar penuh, HUD desktop tanpa
  tombol sentuh, bantuan F1, navigasi keyboard
  Pengaturan/Tas/Toko/Peta, save XDG, tarball + PKGBUILD +
  .desktop; APK Android tetap terbangun (71 tes).

- [x] Satu gaya Codixel + pixel padat (2026-12-12): style bible
  di ART.md, grade global + emas HUD satu warna master, sel
  atlas 64px grid logis 32x32 (4x detail, palet tetap <=8/sel,
  91 warna total), preview satu-gaya + pixel-padat.

- [x] Revisi world/biome (2026-12-12): 16 biome suhu/kelembapan/
  elevasi/pantai + transisi dither, flora/fauna/ambient per biome,
  273 titik minat + jalur setapak mengisi tempat sepi (radius
  kosong 389 -> 76 m seed default), preview art-preview/biome.png,
  72 tes + sweep 200 seed. Gameplay/ekonomi tidak berubah; dunia
  seed sama bergeser (jalur/titik minat baru), progres tersimpan.
  PERLU CEK HP: batas biome terbaca, titik minat terlihat dari
  kamera miring, jalur setapak tidak membingungkan, FPS/heat.

- [x] Gerakan/tempur NPC/hewan (2026-12-12): LOMPAT tombol
  sentuh Lompat (kolom tengah atas) + Space (parry keyboard
  pindah ke L saja, F1/README diperbarui), busur 0,89 m/0,74
  dtk, buffer 0,12 dtk, lewati pagar/sumur rendah saat tinggi,
  air/rumah/pohon tetap solid, darat terblokir digeser ke
  titik bebas, tidak bisa saat block/guard-break/perahu,
  kontrol udara terbatas, pendamping ikut lompat, debu+bunyi
  mendarat, pose udara + bayangan menyusut. NPC MENYERANG:
  bandit gelap-merah di alam liar tiap node desa hostile,
  warga membela diri setelah diejek berulang/reputasi <=-12
  (penjaga masjid lebih cepat, anak kabur), FSM peringatan ->
  kejar -> ancang telegraph 0,45 dtk -> pukul -> pulih ->
  kabur HP rendah; damage warga 1/bandit 2, lantai 1 HP
  pemain (mengusir, tidak membunuh), block chip 1, parry
  membalas 2, senjata pemain kena NPC, NPC tidak pernah mati
  (menyerah/kabur, quest/toko aman), pukul warga = reputasi
  -2, pendamping menembak NPC hostile. HEWAN: penyebab hilang
  = cap partikel bersama 420 + urutan pindai; kini pass hewan
  duluan cap 64, fade skala 26-30 m, model 1,28x + mata/
  kaki/ekor/bayangan, hadap arah jalan. GERAKAN: amplitudo
  ayunan menurut kecepatan, gestur idle garuk/melambai,
  menoleh melihat sekitar, ayunan bawa senjata, hop NPC
  mengejar. Kecepatan lari 2/sprint 3,5 tetap; akselerasi
  rate 11, balik arah 17, berhenti 9 (tanpa input lag).
  Preview art-preview/gerakan.png, 75 tes + sweep 200 seed.
  PERLU CEK HP: tombol Lompat terjangkau jempol, lompat
  pagar, bandit/warga menyerang terbaca, hewan tidak hilang
  saat mendekat, FPS.

- [x] Revisi world besar (2026-12-12): kamera rendah pitch
  55,4->39,4 derajat (13,8/16,8 m, fovy 43, fog 30/68),
  heightfield elevasi nyata per tile 0,45 m (bukit, punggungan
  ridged, plateau, ngarai, saluran sungai/danau, teras sawah,
  lereng pantai, pulau berkubah; seed default -1,3..15,8 m
  rata 5,6, tebing 12.751 tile), gunung bisa dinaiki jalur
  switchback ke 8 puncak 10,8-15,3 m + plaza/kuil/POI Vista
  (jalan <=0,9 m, lompat <=2,25 m, tebing memblokir), bangunan
  besar rumah 7-10x6-8/masjid 20x14/kampus 28x16 + interior
  multi-area tamu-dapur-kamar, minimap kontur. Entitas/
  proyektil/perahu duduk di elevasi tanah; save posisi lama
  yang kini terblokir/tak terjangkau respawn hub, progres aman.
  Preview art-preview/world-revisi.png + bangunan-besar.png.
  PERLU CEK HP: kamera rendah tidak tertutup bangunan/pohon
  selatan, naik gunung terasa, interior luas terbaca, FPS/heat.

- [x] Grinding + monster, cerita + save dihapus (2026-12-12):
  lihat "Keadaan sekarang" di atas. PERLU CEK HP+Linux: judul
  tanpa save terbaca, bar XP/popup drop, monster tiap biome +
  elite emas + boss puncak, upgrade di warung, tutup aplikasi =
  mulai Lv1 lagi, FPS/heat.

- [x] Save progres baru + balance + boss Ponggo (2026-12-12):
  lihat "Keadaan sekarang" di atas. PERLU CEK HP+Linux: Lanjut
  memulihkan level/posisi/perahu, Mulai Baru konfirmasi timpa,
  tutup-buka aplikasi progres utuh, Ponggo muncul malam di
  mangrove/jati/bambu/masjid + jeritan/cambuk/kelelawar/
  enrage terbaca, balance grind terasa, FPS/heat.

## Audio dilewati diperbaiki (2026-12-13, belum di-build)
- Suara hewan ambient 8 jenis sintesis spasial per biome/waktu
  (katak petang+malam), cooldown anti-spam, tanpa pengulangan jenis.
- Echo ruang interior/masjid/puncak: varian tap+reverb dibakar.
- Varian pitch +/-6% pra-generate 8 SFX kunci, take acak.
- Stem vertikal tempur sinkron, intensitas musuh/HP/boss.
- Musik rekaman CC0 dicari tetapi tidak di-embed (gaya/loop/
  ukuran tidak cocok, bukti di SOUNDS.md); instrumentasi
  sintesis diperkaya. 130 suara, 80 tes, belum di-build.

## Build APK + Linux (2026-12-13 00:28 WITA)
- Larangan build dicabut user ("Dan build apk dan linux").
  APK `../pixel.apk` 1.712.787 byte v0.5.0 versionCode 500,
  signer debug sama (install-over aman), shader fog
  `color0 / 255.0` terverifikasi di .so arm64.
- Linux `../muse-n-one-0.5.0-linux-x86_64.tar.gz` 1.780.244
  byte (binary + PKGBUILD + .desktop + README-LINUX +
  SOUNDS.md), --help/--version jalan, ldd libasound/libc/libm,
  smoke GUI Xvfb 1280x720 hidup 10 dtk tanpa crash.
- 80 tes release lulus (sweep 200 seed), 0 warning.
  Isi sejak build terakhir: kamera rendah + elevasi/gunung
  bisa dinaiki + bangunan besar, grinding/monster, save
  progres baru, boss Ponggo, fix review/audit, modal 100
  koin, audio RPG 7 tema + audio dilewati (130 suara).
  PERLU CEK HP+Linux: audio tema/hewan/echo/stem tempur,
  save Lanjut, grind/balance, Ponggo malam, kamera rendah,
  FPS/heat.

## Fix dash freeze + seed tidak kepakai (2026-12-13)
- Bug user: dash 3x beruntun freeze; seed pilihan tidak kepakai.
- Dash: buffer antrean ditahan sampai cooldown siap
  (dash_queue, dulu buffer 0,15 dtk hilang sebelum cooldown
  1,20 dtk siap); generasi suara tertunda tidak jalan di
  frame dash; budget bangun chunk 4 ms dihormati juga chunk
  pertama (pengecualian chunk fokus tanpa mesh). Tes
  dash_beruntun_tiga_kali_tidak_hilang.
- Seed: tombol utama judul memakai seed pending bila beda
  dari seed save ("Mulai Seed Ini", konfirmasi timpa;
  tombol kedua Lanjut), dulu selalu Lanjut = seed diabaikan.
  title_seed disinkronkan seed aktual dunia. Tes
  seed_dipilih_kepakai_di_tombol_utama.
- 82 tes release lulus (sweep 200 seed), 0 warning.
  APK + Linux dibangun ulang. PERLU CEK HP: dash 3x+
  beruntun, ganti seed di judul lalu Mulai Seed Ini.

- Crash strip index-14/len-5 (screenshot user): hardening indeks state/save/input (idx_clamp, normalisasi leader/senjata/pakaian/NPC/alat per frame, guard hurt_npc/atlas/sounds/shops, nama/role/kind monster clamp), tes regresi indeks_14_ke_koleksi_5_tidak_panic, 83 tes, APK+Linux rebuild.

## Splash animation pixel Codixel (2026-12-13)
- Launch: splash 2,6 dtk sebelum judul — partikel emas
  berkumpul, fajar gunung/desa/laut, tebasan samurai, logo
  Muse N One per huruf pop, garis emas + subjudul, hero pop,
  siluet Ponggo tease. Ketuk/tombol lewati sesudah 0,25 dtk.
- Sting tebas + jingle logo lewat bus efek (mute/volume save
  dihormati); generasi audio tertunda tetap 1/frame; strip
  crash tetap tampil di judul sesudah splash.
- Preview Codixel art-preview/splash.png (gen_splash.js),
  2 ronde iterasi. Tes splash_timing_skip_dan_huruf_logo,
  84 tes release, APK + Linux dibangun ulang.

## Platform stabil + malam gelap (2026-12-13)
- Laporan user: "platform atau lain kadang berubah ubah",
  malam harus gelap (Codixel + gamedev).
- Stabilitas: skirt horizon sel/tint per quad posisi dunia
  (dulu biome fokus = seluruh skirt ganti tekstur mendadak),
  skirt digambar sebelum chunk + turun 0,30 m (anti
  z-fighting kedip menembus tanah), cincin prefetch chunk
  satu lapis di luar radius gambar + retain +-3 (chunk masuk
  radius sudah ter-cache, bukan pop-in), chunk radius 1
  sekitar fokus selalu dibangun (anti lubang teleport/dash),
  fingerprint galian komutatif (urutan HashSet tidak lagi
  memicu rebuild chunk sia-sia), buih tepi air tumbuh/
  menyusut ikut sinus (bukan kedip ambang).
- Malam gelap: faktor malam smoothstep (senja 17.30-19.30,
  penuh 19.30-04.30, fajar 04.30-07.00), overlay 0,60
  biru-ungu (dulu 0,42), langit malam lebih gelap, bintang
  berkelip + bulan sabit berjalan, fog malam 24/54 m, pool
  cahaya hangat pemain/pendamping/perahu + lampu jalan/
  jendela/api diperkuat, interior malam hangat 0,38x overlay
  luar. Label/HUD/minimap sesudah overlay tetap terbaca.
- Preview Codixel art-preview/malam.png (gen_malam.js):
  siang/senja/malam desa sama. 84 tes release lulus
  (sweep 200 seed), 0 warning, chunk terpadat 19.972 vertex
  bangun 0,24 ms host. APK + Linux dibangun ulang.
  PERLU CEK HP: jalan menyeberang batas chunk/biome tanpa
  platform berubah, malam desa vs hutan vs perahu terbaca.
- Ombak + HUD (2026-12-13, screenshot user + ponytail-review):
  panel HP lebar dari teks terukur, HP/XP rata kanan, XP
  turun ke bar bila inventaris panjang (dulu "Lv8P 11/11"
  tumpang tindih). Ombak laut crest band 6 m menuju pantai
  (dangkal pecah kuat + shore break, dalam lembut, kilau
  bulan malam), sungai chevron crest hanyut ke hilir + buih
  kedua bank, danau strip riak lambat; bob perahu sinkron
  fase crest. Preview Codixel art-preview/ombak.png.
  85 tes release lulus (sweep 200 seed), 0 warning.
  APK + Linux dibangun ulang.
- Fullscreen immersive Android (2026-12-13): tema manifest
  NoTitleBar.Fullscreen + cutout shortEdges, Java
  applyImmersive (WindowInsetsController hide systemBars +
  transient-by-swipe API 30+, SYSTEM_UI immersive sticky di
  bawahnya) di onCreate/onResume/onWindowFocusChanged,
  padding layout hanya IME (system inset tidak lagi menyusutkan
  surface), conf fullscreen khusus Android. UI kritis masuk
  SAFE_MARGIN 28 unit (tombol/joystick/panel HP/pojok/chip),
  dites aspek 4:3..20:9 kedua cermin. 85 tes lulus, APK +
  Linux dibangun ulang; Linux tetap windowed + F11.
- Cuaca hujan/badai + debu gali + goyang kanopi
  (2026-12-13, item environment dilewati sebelumnya):
  jadwal deterministik murni seed+jam dunia (slot 180 dtk,
  transisi smoothstep 30 dtk + penghalusan tau 8 dtk),
  bobot biome (mangrove 1,6/pesisir-laut 1,45/tepi
  air-bambu 1,35/jati-sawah 1,2 vs savana 0,4/puncak 0,5/
  gunung 0,6; dasar badai 6% + hujan 18% x bobot, berawan
  26%). Pita intensitas cerah <0,18, berawan <0,55, hujan
  <0,88, badai >=0,88 di chip jam HUD. Garis hujan layar
  miring angin (cap 240), cipratan tanah + riak air per
  tile, tanah basah gelap, langit kelabu + fog pendek,
  bintang/bulan tertutup, petir dobel-kedip + guntur
  SND_THUNDER jeda 0,4-1,6 dtk (hanya badai), ombak/bob
  perahu + pelampung menguat, kanopi/rumput/bambu goyang
  ikut angin cuaca (kanopi +-0,24 m overlay, chunk utuh),
  kupu-kupu berteduh, burung/jangkrik teredam hujan.
  Interior berteduh: tanpa hujan, suara hujan 0,35x.
  Lapisan hujan sintesis orisinal loop 5,2 dtk indeks 130
  (131 suara, bus musik/ducking/mute sama). Debu gali
  14 partikel radial tanah. Preview Codixel
  art-preview/cuaca.png (gen_cuaca.js). Dilewati: warga
  berteduh pulang saat badai (FSM jadwal berisiko
  soft-lock quest; hewan/kupu-kupu saja yang berteduh).
  88 tes release lulus (85 lama + 3 cuaca, sapuan 200
  seed di tes cuaca), 0 warning bin. APK/Linux belum
  dibangun (menunggu review).
- Sprite judul grid dense + loot titik minat (2026-12-13,
  item dilewati sebelumnya): frame idle depan Muse/Hana
  digambar ulang 48x64 -> 96x128 (cluster EPX, rim hangat
  kiri-atas, bayangan ungu-biru bawah, outline selektif
  1px dense; wajah/palet persis gameplay) untuk judul +
  splash, preview Codixel art-preview/sprite-judul.png
  (gen_sprite_judul.py). Peti cache sekali ambil di kemah/
  kuil/clearing bunga: isi deterministik seed+posisi+jenis,
  rarity 60/25/10/5, 5-44 koin + 1-5 bahan (nilai jual
  maks 54 koin, tanpa inti/ikan = upgrade tetap grinding,
  tanpa arbitrase), flag per tile di save (field loot,
  autosave langsung saat dibuka), konteks "Buka Peti"
  prioritas di atas Pancing/Gali di bawah Sapa/Masuk/
  perahu, peti voxel tertutup band emas menyala -> terbuka
  gelap (fingerprint chunk ikut flag). 90 tes release
  lulus (sweep 200 seed), 0 warning bin.
- Interior lantai dua bangunan besar (2026-12-13, item
  dilewati sebelumnya): kampus/masjid >=16x10 m berlantai
  dua (rumah 7-10 m tetap satu lantai), tangga barat-laut
  2x3 tile undakan voxel tepi emas + label Tangga Naik/Turun,
  konteks Naik/Turun (G di Linux), lantai atas multi-area
  perpustakaan barat/kantor timur/ruang selatan dengan
  partisi + celah pintu, perabot rak/meja/lemari menempel
  dinding, tint lantai hangat beda lantai bawah, penghuni
  lantai dua deterministik dialog saja (quest/toko tetap
  bawah). Transisi bersih sama pintu (proyektil/FX/tarikan/
  dash/combo tidak menyeberang), save/autosave di lantai
  dua tetap posisi luar pintu, mati/fast-travel/peta aman.
  Flood-fill tes: keset->tangga dan tangga->semua lantai
  atas tercapai, switch dua kali pulih persis, batas ambang
  15/16 m dan 9/10 m dites. Preview Codixel
  art-preview/interior-lantai-dua.png
  (gen_interior_lantai_dua.js).
- Platform/jalan (2026-12-13, review round 1 diperbaiki):
  hierarki lebar transek 5 seed p10/p50/p90/maks: spine aspal
  3,9/4,1/4,7/5,1 m > sekunder 3,2/3,2/3,2/4,2 > konektor/
  utama desa tanah footprint 2,8-3,1/3,1/4,1 (visual median
  2,5) > gang 2,1/2,1/3,1 (visual median 1,7); miss dihitung
  0, lantai p10 + cap p99 dites. Band hipsometrik tabel
  tunggal, kelas muka per pasangan tile, air laut per jarak
  darat alami (BFS cap 55) + buih sisi alami saja, marka/strip
  aus satu garis tengah, tanah tidak menimpa aspal/plaza,
  alun-alun utuh. Preview art-preview/platform-jalan.png
  berskala 8 px=1 m. Belum build APK/Linux, menunggu review
  + cek HP (keterbacaan malam/hujan, FPS chunk).
- Platform/jalan review round 2+3 diperbaiki (2026-12-13):
  round 2 lampu aspal satu sisi + tiang tepat di pijar malam
  (gang/plaza/aspal/dermaga/jembatan, lamp_pos tunggal), dek
  jembatan dari run aspal berakhir air dua sisi, kelas muka
  jatuh ke air darat, kontur minimap sisi tinggi saja, perahu
  ambient hanya air 3x3 penuh. Round 3 lampu diagonal: sumbu
  dominan kontinuitas (EW>=NS utara fase tx kelipatan 24,
  selain itu barat fase ty kelipatan 24) menggantikan fase
  (tx+ty) yang berpasangan/bercelah 48-65 m di spine NE;
  jarak lampu 10-32 m dites sintetis diagonal lebar 4
  (NE -1/2 + curam 1/2) dan spine NE nyata seed bawaan.
  Cap dek jembatan run ≤8 tile dites batas persis 8=dek,
  9=bukan. 114 tes lulus, 2 ignored, 0 warning
  (cargo test --release --offline). Belum build APK/Linux,
  menunggu review + cek HP.
- Platform/jalan review round 4 Nice diperbaiki (2026-12-13):
  gerbang kontur minimap `lv>=8` dihapus, batas 3/4 dataran
  rendah kini bergaris 1 px sisi tinggi seperti batas lain
  (dites sintetis 3/4 + 11/12). Kontur level <8 terukur
  516-1.028 piksel = 1,2-2,3% piksel layak di 5 seed
  (bawaan/42/777/2026/1), jauh di bawah kontur >=8 yang
  sudah ada, jadi tanpa pengecualian dataran rendah.
  114 tes lulus, 2 ignored, 0 warning
  (cargo test --release --offline). APK 1.815.187 byte
  (v0.5.0 code 500, apksigner v1/v2/v3 terverifikasi) +
  tarball Linux 1.895.030 byte terbangun; menunggu cek HP
  (keterbacaan kontur rendah, malam/hujan, FPS chunk).
- AI NPC (2026-12-14): warga separasi anti-menumpuk +
  yield jeda/menyamping saat pemain menghalangi + reaksi
  sosial ke NPC hostile bertarung (anak kabur lebih jauh,
  dewasa/lansia menonton jarak aman) + melambai hanya
  menghadap pemain. Berteduh badai AMAN: hanya badai
  (hysteresis masuk >=0,88 keluar <0,80), jalan ke titik
  luar ruangan terdekat (pintu rumah/plaza/pasar/masjid/
  warung node sendiri, pedagang ke warung/pasar), idle di
  sana tetap bisa disapa, tidak masuk bangunan, escort/
  bandit/quest/toko interior tidak kena; badai selesai
  kembali jadwal, timeout/stuck kembali jadwal + jeda
  coba lagi 25 dtk (anti soft-lock). Bandit strafe/
  mengelilingi pita menengah slot sudut indeks + fase
  mendekat berkala, HP rendah mundur miring sekali lalu
  melawan lagi lewat peringatan (kena lagi = menyerah),
  telegraph/damage lama. Pendamping target utility
  (dekat+ancang+HP rendah, inertia anti-thrash) untuk
  stance/tembakan/volley/NPC hostile, posisi pita jarak +
  garis pandang (cermin sisi bila tertutup) + hindari
  garis terjangan. Monster persepsi LOS+radius aggro,
  hilang = cari posisi terakhir terlihat 2,6 dtk, token
  ancang maks 2 kawanan (1 sendirian), slot flank sudut+
  radius beda per indeks. Helper murni combat.rs + 3 tes
  batas baru. Preview Codixel art-preview/ai-npc.png
  (gen_ai_npc.js). 122 tes release lulus, 2 ignored,
  0 warning bin. Belum build APK/Linux, menunggu review
  + cek HP (berteduh badai, strafe bandit, token kawanan).
- Rebinding + gamepad (2026-12-14): aksi bernama 21
  (input.rs), Pengaturan>Kontrol/Rebinding dua kolom,
  bentrok tukar otomatis, reserved Esc/Enter/F1-F24/
  panah/angka/Alt/Super ditolak bernama, modifier
  berurutan, reset konfirmasi dua langkah, tersimpan
  save `keys=` (lama=bawaan), cadangan J/U/K/Q/Tab/panah
  hidup selama bebas, hint/F1 dinamis nama pendek.
  Gamepad Linux joydev js0-js3 digabung (std saja):
  deadzone radial 0,18, stik kiri gerak (mentok sprint
  bertahap rim), stik kanan orbit, X/RB/RT/LB/B/A/Y/LT/
  Back/Start/R3/L3 + Dpad Heal/Peta/Suara/pakaian,
  trigger hysteresis 0,55/0,40, menu dpad/stik repeat
  baseline anti-tepi-palsu, izin /dev/input/js* disebut
  di panel. Android tombol pad via sentinel F13-F24
  patch miniquad (B dash/kembali, Dpad gerak/navigasi;
  stik analog + C/Z/Mode belum). Preview Codixel
  art-preview/rebinding-gamepad.png
  (gen_rebinding_gamepad.js).
- Homescreen mengikuti splash (2026-12-14): layar judul
  memakai scene splash yang sama persis (satu fungsi
  draw_splash_scene; langit/matahari/gunung/desa/laut/logo/
  hero/Ponggo identik), jam scene diteruskan tanpa reset
  (busa/goyang Ponggo/idle hero tetap hidup halus), skip
  splash mendarat di frame final yang sama. Panel menu
  translusen di bawah logo, catatan save di dalam panel
  (strip crash tepi bawah tidak menimpa menu), badge versi
  kanan bawah. Preview Codixel
  art-preview/homescreen-splash.png
  (gen_homescreen_splash.js): splash final | homescreen |
  homescreen+crash berdampingan.
- Partikel pedang cinematic (2026-12-15): anticipation gather
  menyempit ke bilah + daun/debu kaki, action trail busur dua
  lapis finisher/dua tangan + spark/angin/daun/debu, tusuk
  garis koridor + sayap angin, impact burst per titik kena
  (maks 3 target) + micro-trauma + FOV kick maks 3 derajat
  0,22 dtk kembali 0. Warna per langkah combo, finisher emas,
  alpha trail <=0,72 dan radius busur luar pusat supaya lock-on
  TPS tidak tertutup. Cap partikel pedang FX preset Rendah/Sedang/
  Tinggi 72/120/180, gravitasi per jenis FX. Preview Codixel
  art-preview/partikel-pedang-cinematic.png
  (gen_partikel_pedang_cinematic.js, ilustratif).

- Senjata cinematic variatif + model tier (2026-12-15):
  semua senjata membaca input arah relatif hadap/lock:
  maju (reach/langkah jauh), mundur (spacing), strafe
  kiri/kanan (sweep lebar + langkah samping), roll dan
  udara; nama gerakan per senjata tampil popup + chip HUD.
  Damage tidak berubah (hierarki DPS utuh); modifier
  reach/sweep/cooldown/stamina/kecepatan proyektil angka
  agent. Partikel cinematic per varian (streak, crescent,
  arc strafe, spiral roll, spark jatuh, debu kaki) cap
  preset, FOV kick + micro-trauma. Model senjata naik
  detail per tier upgrade +0..+3: glow material, permata,
  ukiran emas, aura ujung tier maks; grip/tangan tetap.
  Preview Codixel art-preview/senjata-cinematic.png
  (gen_senjata_cinematic.js).

- Greatsword dua tangan (2026-12-18): pedang+tameng diganti
  greatsword dua tangan permanen (tameng hilang, guard/parry
  bilah, skill Tameng -> Benteng Baja angka sama), combo
  horizontal/vertikal/berputar bergantian, model bilah
  1,58 m gagang panjang, efek ayunan hanya angin tipis +
  suara ayunan berat rekaman CC0; percikan besi + darah
  hanya saat kena musuh, hitstop 45/70 ms. Suara baru
  StarNinjas CC0 + Kenney chop CC0 (SOUNDS.md). Preview
  art-preview/greatsword-dua-tangan-preview.png.
