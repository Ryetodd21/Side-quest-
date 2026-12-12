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
(`src/audio.rs`): musik ambient, cue denting parry (pitch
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

- Musik ambient (10): komposisi pad orisinal, bukan rekaman.
- Cue denting parry (13-22): pitch presisi per varian adalah
  penanda gameplay; rekaman bel tidak menjaga frekuensinya.
- Suara warga (42-77): tidak ditemukan sapaan manusia
  generik berlisensi bebas yang cocok; klip kata/meme
  ditolak. Forman dipertahankan.
- Ambient masjid (81): tanpa rekaman religi, ambient
  tenang sintesis dipertahankan.
- Desis masak khusus: tidak ada sizzle CC0 yang cocok
  ditemukan; suara masak memakai panci logam Kenney asli.

## Teknis

87 suara; 39 rekaman asli OGG total 829.414 byte ter-embed
(base64 di `src/sfx_data.rs`, ~1,2 MB teks source),
APK 823.955 -> 1.516.179 byte. Bus master/musik/efek/suara
+ ducking + slider kuadrat utuh (skill audio-design:
headroom puncak -1 dB, ducking terpisah dari slider).
Suara warga + lapisan non-siang dimuat tertunda sesudah
frame pertama; indeks tak dikenal senyap pendek. Loop
ambient 8,5 dtk crossfade lipat 1,5 dtk.
