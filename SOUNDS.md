# Suara Muse N One — sumber & lisensi

Update 2026-12-12: user menegaskan game ini pribadi
nonkomersial dan suara boleh diambil dari platform lain.
**39 suara rekaman asli berlisensi bebas kini ter-embed**
(OGG Vorbis diproses trim + stereo + puncak -1 dB + loop
crossfade; efek 44,1 kHz, ambient 22,05 kHz). Byte OGG-nya
disimpan sebagai base64 teks di `src/sfx_data.rs` supaya repo
bisa di-push lewat snapshot teks dan clone segar compile tanpa
file biner; folder `assets/` sumbernya lokal saja, dihapus
sesudah konversi (byte hasil decode terverifikasi SHA-256
identik 39/39 dengan OGG asli). Regenerasi:
`tools/gen-sfx-data.py`, lihat `BUILD.md`. Kredit di bawah
tetap berlaku penuh untuk byte yang ter-embed. Sisanya tetap sintesis orisinal di kode
(`src/audio.rs`): musik tema RPG, cue denting parry (pitch
presisi gameplay), 36 suara warga forman (tidak ada sapaan
generik berlisensi bebas yang cocok), dan ambient masjid
(tanpa rekaman religi).

## Kenapa bukan file MyInstants

Ketentuan MyInstants hanya memberi lisensi akses situs
"solely for your own personal, noncommercial use" dan
melarang distribusi/reproduksi di luar yang dinyatakan
tegas; suaranya unggahan user, sebagian besar klip
film/game/anime/meme berhak cipta, dan situs tidak memberi
hak atas klip aslinya. Game pribadi pun APK-nya dibagikan
dan repo-nya publik di GitHub, jadi menanam file MyInstants
tetap redistribusi tanpa izin. **Tidak ada file MyInstants
yang di-embed.** Pilihan dari sana hanya jadi target
referensi bunyi pada pass sebelumnya.

## Kredit suara rekaman asli

### Kenney (Kenney Vleugels, kenney.nl) — CC0
https://creativecommons.org/publicdomain/zero/1.0/
Kredit tidak wajib, dicantumkan sukarela.

| Indeks | Suara game | File sumber | Pack |
|---|---|---|---|
| 0 | Tebasan pedang | knifeSlice.ogg | RPG Audio https://kenney.nl/assets/rpg-audio |
| 1 | Pukulan kena | impactPunch_medium_000.ogg | Impact Sounds https://kenney.nl/assets/impact-sounds |
| 3 | Masak (panci logam) | metalPot2.ogg | RPG Audio |
| 4 | UI klik | click1.ogg | UI Audio https://kenney.nl/assets/ui-audio |
| 23 | Ketuk kontak | impactWood_light_000.ogg | Impact Sounds |
| 24 | Block | impactPlate_medium_000.ogg | Impact Sounds |
| 25 | Guard break | impactMetal_heavy_000.ogg | Impact Sounds |
| 28 | Langkah rumput | footstep_grass_001.ogg | Impact Sounds |
| 30 | Langkah aspal | footstep_concrete_001.ogg | Impact Sounds |
| 31 | Langkah kayu | footstep_wood_001.ogg | Impact Sounds |
| 33 | Tarik busur (derit) | creak1.ogg | RPG Audio |
| 35 | Tombak | knifeSlice2.ogg (pitch +25%) | RPG Audio |
| 37 | Koin | handleCoins.ogg | RPG Audio |
| 38 | Quest selesai | jingles_STEEL00.ogg | Music Jingles https://kenney.nl/assets/music-jingles |

### rubberduck (OpenGameArt) — CC0
- 80 CC0 RPG SFX: https://opengameart.org/content/80-cc0-rpg-sfx
  (2 creature_die_01 = musuh mati, 5 spell_01 = cast,
  12 spell_02 = skill, 36 spell_fire_03 = orb sihir)
- 100 CC0 SFX #2: https://opengameart.org/content/100-cc0-sfx-2
  (8 air_01 = volley, 9 hit_02 = terluka,
  11 metal_hit_01 = parry, 27 thunder_01 = petir,
  29 footstep_01 = langkah tanah,
  32 footstep_wet_01 = langkah air,
  40 air_02 = lempar kail)
- 40 CC0 Water Splash / Slime SFX:
  https://opengameart.org/content/40-cc0-water-splash-slime-sfx
  (6 splash_03 = percik, 7 splash_01 = tangkap ikan,
  41 bubble_01 = gigitan ikan)

### OpenGameArt lain
| Indeks | Suara game | Sumber | Lisensi |
|---|---|---|---|
| 26 | Dash whoosh | whoosh2_0.wav, pyranostudios, https://opengameart.org/content/air-whoosh | CC0 |
| 34 | Lepas panah | swish-3.wav, artisticdude, https://opengameart.org/content/swishes-sound-pack | CC0 |
| 39 | Makan kunyah | crunch.3.ogg, StarNinjas, https://opengameart.org/content/7-eating-crunches | CC0 |
| 78 | Ambient siang burung | park_ambience_birds.wav (potongan), Thimras, https://opengameart.org/content/park-ambiences | CC0 |
| 79 | Ambient sungai | park_ambience_river.wav (potongan), Thimras, park-ambiences | CC0 |
| 80 | Ambient pasar | crowd_shouting.ogg (lowpass, loop), StarNinjas, https://opengameart.org/content/crowd-shoutingspeaking-ambience | CC0 |
| 82 | Ambient malam jangkrik | crickets-oneloop.mp3 (potongan), Wolfgang_, https://opengameart.org/content/crickets-ambient-noise-loopable | CC0 |
| 83 | Ambient bambu (angin daun) | park_ambience_wind.wav (potongan), Thimras, park-ambiences | CC0 |
| 84 | Ambient hutan jati | park_ambience_birds.wav (potongan lain), Thimras | CC0 |
| 85 | Ambient angin gunung | park_ambience_wind.wav (potongan lain), Thimras | CC0 |
| 86 | Ambient air terjun | waterfall1.ogg (potongan), kurt, https://opengameart.org/content/stream-sounds | **CC-BY 3.0** — atribusi: "Stream Sounds" oleh kurt, https://creativecommons.org/licenses/by/3.0/ |

## Yang tetap sintesis (dan kenapa)

- Musik tema RPG (87-93 + jingle 10/94): 7 tema loop 4-bar
  terkomposisi di sequencer kode (judul/desa/ladang/hutan-
  malam/pesisir/tempur/boss), progresi akor + melodi
  pentatonik nuansa pelog, metalofon/kendang/suling/petik
  SINTESIS orisinal -- bukan rekaman gamelan, tidak diklaim
  rekaman. Crossfade per state/biome/waktu, hysteresis
  tempur 4 dtk, ducking dialog 0,45x. Menggantikan pad
  Am-F-C-G tunggal yang terbaca AI-slop (audit 2026-12-13).
- Jeritan Ponggo (95) + suara monster 6 keluarga (96-101):
  sintesis forman/noise/partial, spasial redaman jarak;
  tidak ada rekaman monster berlisensi bebas yang cocok.
- Suara hewan (102-109 ayam/bebek/kambing/kucing/anjing/
  katak/burung/camar): sintesis forman/osc multi-segmen
  (kokok 3 segmen, embik tremolo, meong forman membuka-
  menutup, croak pulsa kantung suara), spasial dari anchor
  hewan render, cooldown anti-spam + jenis terakhir tidak
  diulang, katak petang+malam sisanya bukan malam. Bus EFEK + 22,05 kHz
  sejak audit immersive 2026-12-13 (sebelumnya salah di bus
  musik 12 kHz: slider musik membungkam hewan). Pencarian 2026-12-13: koleksi Animal
  Sounds OpenGameArt campur lisensi per item (sebagian
  CC-BY-SA, mis. Gull Sounds) sehingga tidak ada set
  per-hewan CC0/CC-BY terverifikasi yang aman di-embed.
- Stem intensitas tempur (110): lapisan vertikal sintesis
  sinkron persis tema tempur (132 bpm 4 bar), volume dari
  musuh terlibat + HP rendah + boss.
- Varian pitch (111-126): take +/-6% pra-generate dari
  buffer sintesis 8 SFX kunci (tebas/kena/UI/langkah),
  dipilih acak tanpa pengulangan; take dasar tetap
  rekaman asli. Mixer sekarang juga tanpa pitch per-play
  (varian pra-generate dipertahankan).
- Varian echo ruang (127-129): pantulan tap + reverb
  dibakar untuk kena/UI/langkah kayu di interior, aula
  masjid, dan biome puncak/gunung; bukan efek realtime.
- Musik rekaman asli TIDAK di-embed: kandidat CC0 ada
  (mis. Town Theme RPG cynicmusic, harpa/recorder Barat;
  Kenney Music Loops) tetapi gaya tidak cocok identitas
  pelog/metalofon game, loop/stem tidak tersedia, dan
  ukuran track penuh tidak sebanding APK 1,7 MB.
  Instrumentasi sintesis diperkaya sebagai gantinya:
  napas suling, ketuk+oktaf detune metalofon, badan+pick
  petik. Tidak ada klaim rekaman gamelan.
- Cue denting parry (13-22): pitch presisi per varian adalah
  penanda gameplay; rekaman bel tidak menjaga frekuensinya.
- Suara warga (42-77): tidak ditemukan sapaan manusia
  generik berlisensi bebas yang cocok; klip kata/meme
  ditolak. Forman dipertahankan.
- Ambient masjid (81): tanpa rekaman religi, ambient
  tenang sintesis dipertahankan.
- Desis masak khusus: tidak ada sizzle CC0 yang cocok
  ditemukan; suara masak memakai panci logam Kenney asli.

- Varian timbre combo (136-171, audit immersive 2026-12-13):
  4 senjata x 9 langkah sintesis orisinal -- pitch ladder
  naik per langkah (pedang 0,92-1,16, tombak 0,88-1,10,
  panah 0,94-1,14, mage 0,90-1,14) + denting metal mulai
  langkah 3 + dentum mulai langkah 6 + finisher langkah 8
  (panah dikecualikan sejak audit selarasan 2026-12-13:
  denting/dentum di lepas panah terdengar aneh menurut
  user -- varian panah kini snap tali + desis kipas saja,
  tarik busur derit kayu tanpa dengung nada, volley tanpa
  siulan, Rage panah tanpa denting).
  Sebelumnya langkah combo hanya beda volume satu suara.
  Pedang/tombak/panah: varian = suara primer combo (dasar
  non-combo tetap rekaman Kenney); mage: orb elemen primer
  + lapisan langkah combo pelan mulai langkah 3. Tertunda,
  belum siap = suara dasar senjata.
- Suara skill fisik (172-177): Benteng Baja/Anti-Sihir/Terjang/
  Rage tombak/Api panah/Rage panah masing-masing sintesis
  sendiri (pitch + lapisan identitas); sebelumnya satu
  SND_SKILL generik untuk semua buff. Mage tetap per elemen.
- Langkah batu kerikil (178) + lumpur sawah (179) + varian
  pitch keduanya (180-183): sintesis; sebelumnya batu bunyi
  rumput dan sawah bunyi air. Permukaan lain tetap rekaman
  Kenney/rubberduck lama + varian pitch anti-repeat.
- Echo ruang per take pitch (184-189: hit/blip/langkah kayu
  -6%/+6% + ekor echo): interior tidak lagi memaksa satu take
  echo yang sama; pitch elemen mage digenerasi sesudah blok
  combo/skill/langkah, sebelum warga/hewan.
- Tidak ada unduhan/MyInstants baru pada audit immersive:
  semua suara baru sintesis orisinal di kode, dinyatakan
  apa adanya; 39 rekaman CC0/CC-BY lama tidak berubah.

## Teknis

196 suara; 45 rekaman asli OGG ter-embed
(base64 di `src/sfx_data.rs`, ~1,2 MB teks source),
APK 823.955 -> 1.516.179 byte. Bus master/musik/efek/suara
+ ducking + slider kuadrat utuh (skill audio-design:
headroom puncak -1 dB, ducking terpisah dari slider).
Suara warga + lapisan non-siang + tema selain judul + suara
monster + hewan + stem + varian pitch/echo/elemen mage + lapisan hujan
+ varian combo/skill/langkah/echo-take baru (144 suara)
dimuat tertunda sesudah frame pertama (1/frame);
indeks tak dikenal senyap pendek. Loop ambient: rekaman
asli 78-80/82-86 loop 8,5 dtk, masjid sintesis 81 loop
6 dtk, hujan 130 loop 5,2 dtk; fallback sintesis bila
rekaman hilang 6 dtk (lapisan lama) / 4 dtk (alam baru
83-86), semua crossfade lipat; tema 4-bar 12 kHz (isi <5,5 kHz) loop mulus dites,
puncak tema -6 dBFS sebelum volume tema 0,38-0,60, stem
puncak -7,5 dBFS supaya tumpukan tema+stem < -1 dB, SFX
puncak <=-1 dB dites semua suara. Total WAV sintesis
terukur host 17,51 MB (tambahan semua tertunda), esensial startup tetap 46 suara
(4,88 MB; generasi host berisik 291-477 ms antar run).
Variasi anti-repetisi: volume acak 0,88-1,0x + take pitch
pra-generate; elemen mage beda pitch/volume dari orb/thunder/
splash/cast yang sama (varian pitch elemen 131-135 (135 cast Nova +12% di atas Heal dasar), tertunda,
belum siap = suara dasar); pan dibakar di suara warga, redaman jarak
suara dunia/hewan/monster 1/(1+0,18*d_m) + fade 24-40 m ke
senyap (kurva lama tanpa batas terdengar dari mana pun).
Ducking dialog/toko/peta/overlay 0,45x musik+ambient,
terpisah slider; tarik busur kini lewat bus efek+mute
(sebelumnya bypass slider/mute).

Lapisan hujan (2026-12-13): sintesis orisinal di kode
(noise terfilter lebar + gemuruh rendah + 90 tetes klik
stereo, loop 5,2 dtk 22,05 kHz (buffer 6 dtk dilipat
ekor 0,8 dtk loop_wrap), puncak master 0,50 sama
lapisan ambient; bukan rekaman). Indeks 130 sesudah echo
supaya indeks lama tidak bergeser, digenerasi tertunda,
bus musik + ducking dialog/toko/peta + mute berlaku;
volume ikut intensitas cuaca (maks 0,52), interior
teredam 0,35x, burung/jangkrik teredam saat hujan.
Guntur memakai SND_THUNDER lama, jeda 0,4-1,6 dtk
sesudah kilat, interior 0,32 vs luar 0,85.

## Greatsword dua tangan (2026-12-18)

- Indeks 190-192 ayunan berat 3 take (revisi 2026-12-18,
  take lama StarNinjas terdengar clash pedang-vs-pedang):
  whoosh udara asli, layer artisticdude `swing.wav`/
  `swing2.wav`/`swing3.wav` ("RPG Sound Pack",
  https://opengameart.org/content/rpg-sound-pack, CC0,
  pitch x0,82/x0,88/x0,76) + badan rendah qubodup
  `swosh-40/43/13.flac` ("Swish - bamboo stick weapon
  swhoshes", https://opengameart.org/content/swish-bamboo-stick-weapon-swhoshes,
  CC0, pitch x0,9, volume 0,30). Highpass 150 Hz,
  fade-out, limiter -1 dB, stereo 44,1 kHz, ~0,5 dtk.
  Verifikasi spektral: centroid 278-491 Hz, energi
  >3 kHz <=1,2% (clash indeks 194: centroid 8,7 kHz,
  >3 kHz 98%) - tidak ada denting logam di ayunan.
- Indeks 193 kena daging: Kenney `chop.ogg` (RPG Audio,
  https://kenney.nl/assets/rpg-audio, CC0), pitch x0,90,
  puncak -1 dB.
- Indeks 194 kena besi/block: StarNinjas
  `sword_clash.6.ogg` CC0, pitch x0,94, trim 0,72 dtk.
- Indeks 195 parry: StarNinjas `sword_clash.5.ogg` CC0,
  trim 0,58 dtk. Semua puncak -1 dB, stereo 44,1 kHz.
