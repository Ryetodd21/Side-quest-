// Dunia PCG 1000x1000 tile (1 tile = 1 m, 1x1 km = skala 1:2 dari
// daerah asli 2x2 km) meniru pola
// referensi Kampus 4 UNG (map-reference/analisis-pola.md): jalan
// spine timur-barat melengkung lewat hub kampus, jalan utara-selatan
// di barat, timur-barat di utara, grid permukiman miring ~15 derajat,
// 12-17 node desa menumpuk barat/barat laut, timur hampir kosong
// (zona tempur), sungai + irigasi lurus selatan, masjid per klaster.
// Peta hanya referensi pola; geometri dibangkitkan dari seed.
// Deterministik (gamedev-procedural-gen): PRNG SplitMix64 milik
// sendiri, child-seed per sistem, generate ke grid data polos,
// validasi flood-fill dari spawn, sweep 200 seed di tes.
use std::cell::RefCell;
use std::sync::Arc;

pub(crate) const WORLD_TILES: i32 = 1000; // dunia PCG lama (tes/legacy)
pub(crate) const WORLD_HALF: i32 = WORLD_TILES / 2;
// Peta aktif 1:1 Telaga Biru-Danau Limboto, bbox Fase 0
// S0.5750 N0.6564 W122.9380 E123.0460. Origin = dermaga
// (0.6175,123.0000), 1 tile=1 m, utara = -y.
pub(crate) const MAP1_W: i32 = 12000;
pub(crate) const MAP1_H: i32 = 9000;
pub(crate) const MAP1_X_MIN: i32 = -6894;
pub(crate) const MAP1_Y_MIN: i32 = -4326;
pub(crate) const MAP1_X_MAX: i32 = MAP1_X_MIN + MAP1_W;
pub(crate) const MAP1_Y_MAX: i32 = MAP1_Y_MIN + MAP1_H;
pub(crate) const SECTOR: i32 = 256;
pub(crate) const DEFAULT_SEED: u64 = 20261212;

// jenis tile (byte grid)
pub(crate) const TK_GRASS: u8 = 0;
pub(crate) const TK_PATH: u8 = 1; // jalan desa/gang tanah
pub(crate) const TK_ROAD: u8 = 2; // jalan utama aspal
// Hierarki lebar jalan (1 tile=1 m, orang ~0,6 m lebar, rumah
// 7-10 m). Radius stempel cakram (kondisi d2<=r2+0,5, radius
// efektif sqrt(r2+0,5)): spine r2,0 (efektif 2,12), sekunder
// r1,5 (1,66), konektor r1,4 (1,57). Footprint tile bulat tidak
// bisa konstan untuk semua offset pecahan pusat walker (interval
// pusat tile selebar 2*r_efektif memuat 3-5 tile), jadi yang
// dijanjikan lantai p10 transek di tes, bukan lebar persis:
// spine p10>=3,4, sekunder>=2,7, konektor footprint>=2,4
// (visual tanah = footprint-0,6 inset dua sisi). Jalan utama
// desa band pusat-tile 2*1,65=3,3 m, gang 2*1,1=2,2 m; jalur
// minat/puncak r0,75 footprint 1-2 tile, visual 0,8-1,6 m
// (inset 0,1-0,2/sisi). Aspal selalu lebih lebar + lebih gelap
// dari tanah di kelas yang sama.
pub(crate) const ROAD_SPINE_R: f32 = 2.0;
pub(crate) const ROAD_SECOND_R: f32 = 1.5;
pub(crate) const PATH_CONNECTOR_R: f32 = 1.4;
pub(crate) const TK_WATER: u8 = 3;
pub(crate) const TK_TREE: u8 = 4;
pub(crate) const TK_HOUSE: u8 = 5;
pub(crate) const TK_LANDMARK: u8 = 6; // masjid klaster
pub(crate) const TK_CAMPUS: u8 = 7;
pub(crate) const TK_FIELD: u8 = 8; // sawah/ladang
pub(crate) const TK_ROCK: u8 = 9; // bukit batu + perbatasan dunia
pub(crate) const TK_FENCE: u8 = 10;
pub(crate) const TK_WELL: u8 = 11;
pub(crate) const TK_PLAZA: u8 = 12; // pelataran kampus

// Biome (revisi world 2026-12-12): field suhu/kelembapan/elevasi/
// jarak-pantai diklasifikasi jadi 16 biome; ID lama 0-4 dipertahankan
// supaya palet lama tidak bergeser. Aturan lengkap di ART.md.
// Batas mengikuti geografi (noise sel besar + air/elevasi), transisi
// tanah digambar strip dither di render3d::edge_strips/ground_cell.
pub(crate) const BI_PADANG: u8 = 0;   // meadow rumput
pub(crate) const BI_JATI: u8 = 1;     // hutan jati lembap
pub(crate) const BI_SAWAH: u8 = 2;    // petak sawah + irigasi
pub(crate) const BI_PUNCAK: u8 = 3;   // puncak berkabut
pub(crate) const BI_GUNUNG: u8 = 4;   // lereng gunung batu
pub(crate) const BI_BAMBU: u8 = 5;    // rumpun bambu dekat air
pub(crate) const BI_PINUS: u8 = 6;    // dataran tinggi pinus
pub(crate) const BI_BUNGA: u8 = 7;    // padang bunga
pub(crate) const BI_SAVANA: u8 = 8;   // rumput kering panas
pub(crate) const BI_SUNGAI: u8 = 9;   // tepi sungai
pub(crate) const BI_DANAU: u8 = 10;   // tepi danau/kolam
pub(crate) const BI_PESISIR: u8 = 11; // pantai pasir
pub(crate) const BI_LAUT: u8 = 12;    // laut selatan
pub(crate) const BI_MANGROVE: u8 = 13;// pantai bakau
pub(crate) const BI_DESA: u8 = 14;    // permukiman desa
pub(crate) const BI_KAMPUS: u8 = 15;  // hub Kampus Hikari
pub(crate) const BIOME_COUNT: usize = 16;
pub(crate) const BIOME_NAMES: [&str; BIOME_COUNT] = [
    "Padang", "Hutan Jati", "Sawah", "Puncak", "Gunung", "Bambu",
    "Pinus", "Padang Bunga", "Savana", "Tepi Sungai", "Tepi Danau",
    "Pesisir", "Danau", "Mangrove", "Permukiman", "Dermaga",
];
// jenis titik minat pengisi tempat luas sepi (grid jitter ~64 m)
pub(crate) const IP_BUNGA: u8 = 0;  // clearing bunga
pub(crate) const IP_BATU: u8 = 1;   // formasi batu
pub(crate) const IP_KUIL: u8 = 2;   // batu kuil/ruin + lentera
pub(crate) const IP_KEMAH: u8 = 3;  // kemah api unggun
pub(crate) const IP_RUMPUN: u8 = 4; // rumpun pohon landmark
pub(crate) const IP_KOLAM: u8 = 5;  // kolam kecil pancing
pub(crate) const IP_PONGGO: u8 = 6; // peti hadiah desa Ponggo
pub(crate) const IP_SLIME_KINGDOM: u8 = 7; // Kerajaan Slime

// Elevasi nyata (revisi besar 2026-12-12): heightfield per tile
// terkuantisasi 0,45 m/level (teras voxel Codixel terbaca, bukan
// lereng mulus licin). Jalan kaki naik/turun <=2 level (0,9 m)
// per tile; lompat membantu <=5 level; lebih curam = tebing.
pub(crate) const HEIGHT_STEP: f32 = 0.45;
pub(crate) const WALK_STEP_LEVELS: i32 = 2;
pub(crate) const JUMP_STEP_LEVELS: i32 = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Building {
    pub(crate) x: i32, pub(crate) y: i32, // tile kiri-atas
    pub(crate) w: i32, pub(crate) h: i32,
    pub(crate) kind: u8, // TK_HOUSE / TK_LANDMARK / TK_CAMPUS
    // gaya visual deterministik (Fase 2): rumah 0..12 (palet dinding
    // x bentuk atap; 10-11 gudang), masjid 0..3 warna kubah,
    // kampus 0..3 aksen. Diturunkan dari hash koordinat, bukan RNG
    // layout, supaya menambah gaya tidak mengacak dunia.
    pub(crate) variant: u8,
    // tinggi meter nyata: rumah dinding 2,8-3,2 atap 1,6-2,2;
    // gudang 3,4-4,0/1,2-1,6; masjid 5,0-6,0/kubah 3,2; kampus
    // 3,6-4,2 (utama 7,2 dua lantai)/0,7. Muse 1,82, pintu 2,10.
    pub(crate) wall_h: f32,
    pub(crate) roof_h: f32,
}

// gaya + tinggi bangunan dari hash koordinat+jenis (procedural-gen:
// child-stream dekorasi terpisah dari layout). Murni + dites.
pub(crate) fn building_style(x: i32, y: i32, kind: u8, given: u8)
    -> (u8, f32, f32) {
    // finalizer SplitMix: hash koordinat mentah berkorelasi paritas
    // (varian hanya genap), dicampur supaya sebaran gaya rata
    let mut h = crate::hash2(x.wrapping_mul(3) + kind as i32,
                             y.wrapping_mul(5)) as u64;
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let h = ((h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB)
        >> 32) as u32;
    match kind {
        TK_LANDMARK => ((h % 3) as u8, 5.0 + (h / 3 % 4) as f32 * 0.33, 3.2),
        TK_CAMPUS => {
            // variant pemberian = aksen gedung hub; gedung utama
            // (variant 0, footprint terbesar) dua lantai
            let wall = if given == 0 { 7.2 }
                else { 3.6 + (h % 3) as f32 * 0.3 };
            (given % 3, wall, 0.7)
        }
        _ => {
            let variant = (h % 12) as u8;
            if variant >= 10 { // gudang: dinding tinggi, atap seng landai
                (variant, 3.4 + (h / 12 % 3) as f32 * 0.3,
                 1.2 + (h / 36 % 3) as f32 * 0.2)
            } else {
                (variant, 2.8 + (h / 12 % 5) as f32 * 0.1,
                 1.6 + (h / 60 % 5) as f32 * 0.15)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
// statistik laporan: diisi + dibaca hanya di tes
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct PcgStats {
    pub(crate) road_tiles: usize, pub(crate) path_tiles: usize,
    pub(crate) houses: usize, pub(crate) nodes: usize,
    pub(crate) landmarks: usize, pub(crate) trees: usize,
    pub(crate) water_tiles: usize, pub(crate) field_tiles: usize,
    pub(crate) rock_tiles: usize, pub(crate) sea_tiles: usize,
    // titik minat + radius kosong terbesar (m) sebelum/sesudahnya:
    // jarak sampel darat ke node/hub terdekat vs +titik minat
    pub(crate) interest: usize,
    pub(crate) empty_before: i32, pub(crate) empty_after: i32,
    pub(crate) biome_tiles: [usize; BIOME_COUNT],
    // elevasi: min/maks/rata darat (m), tile tebing (beda >=3
    // level ke tetangga), puncak bisa dinaiki + tile jalur gunung
    pub(crate) elev_min: f32, pub(crate) elev_max: f32,
    pub(crate) elev_mean: f32, pub(crate) cliff_tiles: usize,
    pub(crate) summits: usize, pub(crate) summit_reachable: usize,
    pub(crate) trail_tiles: usize,
}

pub(crate) struct PcgWorld {
    #[allow(dead_code)] // identitas dunia (debug/tes); save menyimpan salinannya
    pub(crate) seed: u64,
    tiles: Vec<u8>,
    biome: Vec<u8>,
    height: Vec<i16>, // level 0,45 m per tile (lihat HEIGHT_STEP)
    // jarak tile air ke darat alami terdekat (BFS, cap 55):
    // kedalaman visual laut mengikuti pantai/pulau sungguhan,
    // bukan garis lintang; dermaga/jembatan/plaza bukan sumber
    // darat supaya air di sisinya tidak jadi dangkal palsu
    water_dist: Vec<u8>,
    pub(crate) summits: Vec<(i32, i32, i32)>, // x, y, level puncak
    pub(crate) buildings: Vec<Building>,
    pub(crate) doors: std::collections::HashSet<(i32, i32)>,
    pub(crate) nodes: Vec<(i32, i32, i32)>, // x, y, radius node desa
    pub(crate) interest: Vec<(i32, i32, u8)>, // x, y, IP_* titik minat
    pub(crate) stats: PcgStats,
    pub(crate) reachable_ok: bool,
    // bitset flood-fill terakhir dari spawn (~0,13 MB): tile tujuan
    // fast travel/quest/spawn slime wajib terhubung jalan kaki ke
    // spawn, bukan cuma bisa diinjak (kantong tertutup rumah/pohon
    // membuat pemain tiba di tempat yang tidak bisa ditinggalkan)
    reachable: Vec<u64>,
    big: bool,
    sectors: std::sync::Mutex<SectorCache>,
}
struct Sector { tiles: Vec<u8>, biome: Vec<u8>, height: Vec<i16>, water_dist: Vec<u8> }
// Cache cell + scheduler streaming + satu worker async.
// Sector aktif yang belum siap dibuat sinkron (anti lubang);
// prefetch ring luar lewat worker dengan budget job/frame.
#[derive(Default)]
struct SectorCache {
    map: std::collections::HashMap<(i32,i32), Arc<Sector>>,
    stream: Option<crate::CellStream>,
    tx: Option<std::sync::mpsc::Sender<(i32,i32)>>,
    rx: Option<std::sync::mpsc::Receiver<((i32,i32), Arc<Sector>)>>,
    worker_failed: bool,
}
impl SectorCache {
    fn stream(&mut self) -> &mut crate::CellStream {
        self.stream.get_or_insert_with(crate::CellStream::new)
    }
    fn insert(&mut self, key:(i32,i32), sec:Arc<Sector>, sync:bool) {
        self.map.insert(key, sec);
        self.stream().mark_ready(key, sync);
        // Budget keras juga untuk jalur sinkron tanpa tick.
        while self.map.len() > crate::CELL_MAX {
            let far = self.map.keys().filter(|&&k| k != key)
                .max_by_key(|&&k| (k.0-key.0).abs().max((k.1-key.1).abs()))
                .copied();
            match far {
                Some(k) => { self.map.remove(&k); self.stream().forget(k); }
                None => break,
            }
        }
    }
}
thread_local! {
    static LAST_SECTOR: std::cell::RefCell<Option<
        ((u64,usize,usize),(i32,i32),Arc<Sector>)>> =
        const { std::cell::RefCell::new(None) };
}
fn sector_key(tx:i32,ty:i32)->(i32,i32){
    ((tx-MAP1_X_MIN).div_euclid(SECTOR),
     (ty-MAP1_Y_MIN).div_euclid(SECTOR))
}
fn sector_grid()->(i32,i32){
    ((MAP1_W+SECTOR-1)/SECTOR,(MAP1_H+SECTOR-1)/SECTOR)
}

// PRNG yang urutannya kita miliki (skill procedural-gen pola 2):
// seed yang sama -> dunia yang sama di semua versi/platform.
pub(crate) struct SplitMix64 { state: u64 }
impl SplitMix64 {
    pub(crate) fn new(seed: u64) -> Self { Self { state: seed } }
    pub(crate) fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub(crate) fn below(&mut self, n: u64) -> u64 {
        if n == 0 { return 0; }
        let limit = u64::MAX - (u64::MAX % n + 1) % n;
        loop {
            let x = self.next_u64();
            if x <= limit { return x % n; }
        }
    }
    pub(crate) fn range_i32(&mut self, lo: i32, hi: i32) -> i32 {
        lo + self.below((hi - lo).max(1) as u64) as i32
    }
    pub(crate) fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub(crate) fn chance(&mut self, p: f32) -> bool { self.f32() < p }
    fn child(&mut self) -> SplitMix64 { SplitMix64::new(self.next_u64()) }
}

fn idx(tx: i32, ty: i32) -> Option<usize> {
    let (gx, gy) = (tx + WORLD_HALF, ty + WORLD_HALF);
    if (0..WORLD_TILES).contains(&gx) && (0..WORLD_TILES).contains(&gy) {
        Some((gy * WORLD_TILES + gx) as usize)
    } else { None }
}

impl PcgWorld {
    pub(crate) fn tile(&self, tx: i32, ty: i32) -> u8 {
        if self.big { return self.sector_at(tx,ty).map_or(TK_ROCK,|s| s.tiles[sector_idx(tx,ty)]); }
        idx(tx, ty).map_or(TK_ROCK, |i| self.tiles[i])
    }
    fn sector_at(&self, tx:i32, ty:i32) -> Option<Arc<Sector>> {
        if !(MAP1_X_MIN..MAP1_X_MAX).contains(&tx) || !(MAP1_Y_MIN..MAP1_Y_MAX).contains(&ty) { return None; }
        let key=sector_key(tx,ty);
        // Cache sector terakhir per thread: query tile/height
        // collision+render ribuan/frame, mayoritas sector sama;
        // tanpa ini tiap query Mutex+HashMap+clone Arc.
        // Kunci dunia = seed + identitas daftar bangunan.
        let wid=(self.seed,self.buildings.as_ptr() as usize,
                 self.buildings.len());
        if let Some(s)=LAST_SECTOR.with(|c| {
            let c=c.borrow();
            match &*c {
                Some((w,k,s)) if *w==wid && *k==key =>
                    Some(s.clone()),
                _ => None,
            }
        }) { return Some(s); }
        let found=if let Ok(cache)=self.sectors.lock() {
            cache.map.get(&key).cloned()
        } else { None };
        if let Some(s)=found {
            LAST_SECTOR.with(|c| *c.borrow_mut()=
                Some((wid,key,s.clone())));
            return Some(s);
        }
        // Hanya ring player yang boleh di-load: query jauh
        // (minimap/NPC dorman/HLOD) tidak memicu decode/
        // generate sector; pemanggil memakai default.
        // Belum ada center (spawn pertama) = izinkan.
        if let Ok(cache)=self.sectors.lock() {
            if let Some(c)=cache.stream.as_ref()
                .and_then(|st| st.center()) {
                if (key.0-c.0).abs().max((key.1-c.1).abs())
                    > crate::CELL_PREFETCH_R {
                    return None;
                }
            }
        }
        // Fallback sinkron: cell aktif tidak pernah berlubang
        // walau worker prefetch belum selesai.
        let sec=Arc::new(make_sector(self.seed,key,buildings_sector(&self.buildings,key)));
        if let Ok(mut cache)=self.sectors.lock() {
            cache.insert(key,sec.clone(),true);
        }
        LAST_SECTOR.with(|c| *c.borrow_mut()=
            Some((wid,key,sec.clone())));
        Some(sec)
    }
    pub(crate) fn sector_cache_len(&self)->usize{
        self.sectors.lock().map_or(0,|c|c.map.len())
    }
    pub(crate) fn stream_stats(&self)->crate::StreamStats{
        self.sectors.lock().map_or_default(|mut c|{
            let mut s=c.stream().stats();
            s.ready=c.map.len();
            s.bytes=s.ready*crate::CELL_BYTES;
            s
        })
    }
    /// Tick streaming sekali/frame dari main thread.
    pub(crate) fn stream_tick(&self, tile:(i32,i32),
        view:(f32,f32), vel_mps:(f32,f32)) {
        if !self.big { return; }
        let center=sector_key(tile.0.clamp(MAP1_X_MIN,MAP1_X_MAX-1),
                              tile.1.clamp(MAP1_Y_MIN,MAP1_Y_MAX-1));
        let Ok(mut cache)=self.sectors.lock() else { return };
        // Panen hasil worker tanpa menunggu.
        let done:Vec<_>=cache.rx.as_ref().map_or(Vec::new(),|rx|{
            std::iter::from_fn(||rx.try_recv().ok()).collect()
        });
        for (k,sec) in done { cache.insert(k,sec,false); }
        if cache.tx.is_none() && !cache.worker_failed {
            let (jtx,jrx)=std::sync::mpsc::channel::<(i32,i32)>();
            let (rtx,rrx)=std::sync::mpsc::channel();
            let (seed,buildings)=(self.seed,self.buildings.clone());
            let spawned=std::thread::Builder::new()
                .name("cell-stream".into()).spawn(move||{
                    while let Ok(k)=jrx.recv() {
                        let sec=Arc::new(make_sector(seed,k,buildings_sector(&buildings,k)));
                        if rtx.send((k,sec)).is_err() { break; }
                    }
                });
            match spawned {
                Ok(_) => { cache.tx=Some(jtx); cache.rx=Some(rrx); }
                Err(_) => cache.worker_failed=true,
            }
        }
        let (jobs,evict)=cache.stream().tick(center,sector_grid(),
            view,vel_mps,crate::CELL_JOBS_PER_FRAME);
        for k in evict { cache.map.remove(&k); }
        for k in jobs {
            let sent=cache.tx.as_ref().map_or(false,|tx|tx.send(k).is_ok());
            if !sent {
                // Worker mati/gagal spawn: tetap dalam budget
                // job frame ini, dibuat sinkron di main thread.
                cache.tx=None; cache.rx=None; cache.worker_failed=true;
                let sec=Arc::new(make_sector(self.seed,k,buildings_sector(&self.buildings,k)));
                cache.insert(k,sec,true);
            }
        }
    }
    /// Fast travel: ring aktif tujuan siap sebelum teleport.
    pub(crate) fn stream_preload(&self, tile:(i32,i32)) {
        if !self.big { return; }
        let c=sector_key(tile.0.clamp(MAP1_X_MIN,MAP1_X_MAX-1),
                         tile.1.clamp(MAP1_Y_MIN,MAP1_Y_MAX-1));
        let grid=sector_grid(); let mut loaded=0;
        for dy in -crate::CELL_ACTIVE_R..=crate::CELL_ACTIVE_R {
            for dx in -crate::CELL_ACTIVE_R..=crate::CELL_ACTIVE_R {
                let k=(c.0+dx,c.1+dy);
                if !(0..grid.0).contains(&k.0)
                    || !(0..grid.1).contains(&k.1) { continue; }
                let have=self.sectors.lock()
                    .map_or(false,|cache|cache.map.contains_key(&k));
                if !have {
                    let sec=Arc::new(make_sector(self.seed,k,buildings_sector(&self.buildings,k)));
                    if let Ok(mut cache)=self.sectors.lock() {
                        cache.stream().set_center(c);
                        cache.insert(k,sec,true); loaded+=1;
                    }
                }
            }
        }
        if let Ok(mut cache)=self.sectors.lock() {
            cache.stream().set_center(c);
            cache.stream().note_preload(loaded);
        }
    }
    pub(crate) fn is_reachable(&self, tx: i32, ty: i32) -> bool {
        if self.big { return !matches!(self.tile(tx,ty), TK_WATER|TK_TREE|TK_HOUSE|TK_LANDMARK|TK_CAMPUS|TK_ROCK|TK_FENCE|TK_WELL); }
        idx(tx, ty).map_or(false, |i| {
            self.reachable.get(i / 64)
                .map_or(false, |bits| bits >> (i % 64) & 1 == 1)
        })
    }
    pub(crate) fn biome_at(&self, tx: i32, ty: i32) -> usize {
        if self.big { return self.sector_at(tx,ty).map_or(4,|s| s.biome[sector_idx(tx,ty)] as usize); }
        idx(tx, ty).map_or(4, |i| self.biome[i] as usize)
    }
    pub(crate) fn height_level(&self, tx: i32, ty: i32) -> i32 {
        // luar dunia = dinding perbatasan tinggi: tidak bisa dilompati
        if self.big { return self.sector_at(tx,ty).map_or(64,|s| s.height[sector_idx(tx,ty)] as i32); }
        idx(tx, ty).map_or(32, |i| self.height[i] as i32)
    }
    pub(crate) fn height_at(&self, tx: i32, ty: i32) -> f32 {
        self.height_level(tx, ty) as f32 * HEIGHT_STEP
    }
    /// Tinggi hanya bila sector sudah di cache: occlusion
    /// culling tidak boleh memicu loading sector jauh.
    /// None = tidak diketahui (pemanggil konservatif).
    pub(crate) fn height_at_cached(&self, tx: i32, ty: i32)
        -> Option<f32> {
        if !self.big {
            return idx(tx, ty)
                .map(|i| self.height[i] as f32 * HEIGHT_STEP);
        }
        if !(MAP1_X_MIN..MAP1_X_MAX).contains(&tx)
            || !(MAP1_Y_MIN..MAP1_Y_MAX).contains(&ty) {
            return None;
        }
        let cache = self.sectors.lock().ok()?;
        cache.map.get(&sector_key(tx, ty)).map(|s|
            s.height[sector_idx(tx, ty)] as f32 * HEIGHT_STEP)
    }
    // jarak ke darat alami (0 = darat, 1 = air menempel darat,
    // 55 = cap laut dalam); luar dunia = dalam
    pub(crate) fn water_dist(&self, tx: i32, ty: i32) -> i32 {
        if self.big { return self.sector_at(tx,ty).map_or(55,|s| s.water_dist[sector_idx(tx,ty)] as i32); }
        idx(tx, ty).map_or(55, |i| self.water_dist[i] as i32)
    }
    // dunia sintetis kosong untuk tes mesh/batas (tanpa PCG):
    // isi tile lewat test_set, lalu test_finish hitung water_dist
    #[cfg(test)]
    pub(crate) fn test_blank() -> PcgWorld {
        let n = (WORLD_TILES * WORLD_TILES) as usize;
        PcgWorld {
            seed: DEFAULT_SEED, tiles: vec![TK_GRASS; n],
            biome: vec![0; n], height: vec![0; n],
            water_dist: vec![55; n], summits: Vec::new(),
            buildings: Vec::new(), doors: Default::default(),
            nodes: Vec::new(), interest: Vec::new(),
            stats: PcgStats::default(), reachable_ok: true,
            reachable: vec![0; n.div_ceil(64)], big: false, sectors: Default::default(),
        }
    }
    #[cfg(test)]
    pub(crate) fn test_set(&mut self, tx: i32, ty: i32,
                           kind: u8, level: i32, biome: u8) {
        self.set(tx, ty, kind);
        self.set_height(tx, ty, level);
        if let Some(i) = idx(tx, ty) { self.biome[i] = biome; }
    }
    #[cfg(test)]
    pub(crate) fn test_finish(&mut self) { compute_water_dist(self); }
    #[cfg(test)]
    pub(crate) fn test_reachable_all(&mut self) {
        for b in self.reachable.iter_mut() { *b = u64::MAX; }
    }
    // permukaan air tile: laut tetap 0 (perahu/pantai), air darat
    // mengikuti dasar saluran +0,32 (sungai turun mengikuti lembah)
    pub(crate) fn water_y(&self, tx: i32, ty: i32) -> f32 {
        if matches!(self.biome_at(tx, ty), x if x==BI_LAUT as usize || x==BI_DANAU as usize) { 0.0 }
        else { self.height_at(tx, ty) + 0.32 }
    }
    pub(crate) fn surf_y(&self, tx: i32, ty: i32) -> f32 {
        if self.tile(tx, ty) == TK_WATER { self.water_y(tx, ty) }
        else { self.height_at(tx, ty) }
    }
    fn set_height(&mut self, tx: i32, ty: i32, level: i32) {
        if let Some(i) = idx(tx, ty) {
            self.height[i] = level.clamp(-16, 40) as i16;
        }
    }
    fn set(&mut self, tx: i32, ty: i32, kind: u8) {
        if let Some(i) = idx(tx, ty) { self.tiles[i] = kind; }
    }
    // hash grid untuk tes determinisme
    #[cfg(test)]
    pub(crate) fn grid_hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64 ^ self.seed;
        for &b in self.tiles.iter().chain(self.biome.iter()) {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        for &lv in &self.height {
            h ^= lv as u16 as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        // gaya + tinggi bangunan ikut hash: seed sama = tampang sama
        for b in &self.buildings {
            h ^= (b.variant as u64) << 8
                ^ (b.wall_h * 100.0) as u64
                ^ ((b.roof_h * 100.0) as u64) << 16;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        h
    }
}

// value-noise bilinear: kisi hash kecil (sel 100-180 m -> kisi
// <12x12) + sumbu interpolasi prahitung 1000 posisi, dievaluasi
// per tile tanpa menyimpan field f32 1000x1000 (4 MB/oktaf).
struct Noise { lat: Vec<f32>, n: usize, axis: Vec<(usize, f32)> }
impl Noise {
    fn new(seed: u64, cell: f32) -> Noise {
        let n = (WORLD_TILES as f32 / cell).ceil() as usize + 2;
        let mut rng = SplitMix64::new(seed);
        let lat = (0..n * n).map(|_| rng.f32()).collect();
        let axis = (0..WORLD_TILES).map(|g| {
            let f = g as f32 / cell;
            let i0 = (f.floor() as usize).min(n - 2);
            let t = f - i0 as f32;
            (i0, t * t * (3.0 - 2.0 * t))
        }).collect();
        Noise { lat, n, axis }
    }
    fn at(&self, x: i32, y: i32) -> f32 {
        let (x0, sx) = self.axis[(x + WORLD_HALF) as usize];
        let (y0, sy) = self.axis[(y + WORLD_HALF) as usize];
        let (r0, r1) = (y0 * self.n, (y0 + 1) * self.n);
        let top = self.lat[r0 + x0] * (1.0 - sx)
            + self.lat[r0 + x0 + 1] * sx;
        let bot = self.lat[r1 + x0] * (1.0 - sx)
            + self.lat[r1 + x0 + 1] * sx;
        top * (1.0 - sy) + bot * sy
    }
}

const TILT: f32 = 0.2618; // grid permukiman miring ~15 derajat

// stempel cakram jalan; jalan menimpa air = jembatan, menimpa pohon/
// ladang/batu; tidak menimpa bangunan (rumah digenerate sesudah jalan,
// hub kampus distempel terakhir).
fn stamp(w: &mut PcgWorld, cx: f32, cy: f32, r: f32, kind: u8) {
    let (x0, x1) = ((cx - r).floor() as i32, (cx + r).ceil() as i32);
    let (y0, y1) = ((cy - r).floor() as i32, (cy + r).ceil() as i32);
    for ty in y0..=y1 {
        for tx in x0..=x1 {
            let (dx, dy) = (tx as f32 - cx, ty as f32 - cy);
            if dx * dx + dy * dy <= r * r + 0.5 {
                let cur = w.tile(tx, ty);
                // hierarki permukaan: tanah tidak pernah menimpa
                // aspal (persimpangan konektor tetap aspal) nor
                // plaza (alun-alun tidak terbelah strip tanah)
                let protected = kind == TK_PATH
                    && matches!(cur, TK_ROAD | TK_PLAZA);
                if !protected && cur != TK_HOUSE
                    && cur != TK_LANDMARK && cur != TK_CAMPUS {
                    w.set(tx, ty, kind);
                }
            }
        }
    }
}

// random-walk terarah: heading dibelokkan halus + bias sudut grid
// miring 15 derajat, mengejar target; dipakai jalan utama & desa.
fn walk_road(w: &mut PcgWorld, rng: &mut SplitMix64, from: (f32, f32),
             to: (f32, f32), width: f32, kind: u8, wobble: f32) {
    let (mut x, mut y) = from;
    let mut heading = (to.1 - from.1).atan2(to.0 - from.0);
    // batas langkah menurut jarak (~2x garis lurus): walker yang
    // mengorbit target tidak menstempel spiral jalan tanpa henti
    let dist0 = ((to.0 - from.0).powi(2) + (to.1 - from.1).powi(2)).sqrt();
    let max_steps = (dist0 * 2.0) as usize + 100; // langkah 1 m
    for _ in 0..max_steps {
        stamp(w, x, y, width, kind);
        let (dx, dy) = (to.0 - x, to.1 - y);
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < 2.0 { break; }
        let want = dy.atan2(dx);
        // bias ke arah grid miring terdekat (kelipatan 45 + 15 derajat)
        let step = std::f32::consts::FRAC_PI_4;
        let snapped = ((want - TILT) / step).round() * step + TILT;
        // dekat target bias grid dilepas bertahap ke arah target
        // asli: snap murni di dekat target membuat heading berbalik
        // dan walker mengelilingi target sambil menstempel spiral
        let near = (1.0 - dist / 60.0).clamp(0.0, 1.0);
        let mut diff = snapped - want;
        while diff > std::f32::consts::PI { diff -= std::f32::consts::TAU; }
        while diff < -std::f32::consts::PI { diff += std::f32::consts::TAU; }
        // bias grid hanya 25%: jalan utama mengikuti kurva tujuan,
        // bukan zigzag mengejar kelipatan 45 derajat (aneh di peta)
        let desired = want + diff * 0.25 * (1.0 - near);
        let mut diff = desired - heading;
        while diff > std::f32::consts::PI { diff -= std::f32::consts::TAU; }
        while diff < -std::f32::consts::PI { diff += std::f32::consts::TAU; }
        // langkah 1 m (skala 1:2): belokan halus, jalan tidak bergerigi
        heading += diff.clamp(-0.035, 0.035)
            + (rng.f32() - 0.5) * wobble * 0.15 * (1.0 - near * 0.7);
        x += heading.cos();
        y += heading.sin();
        x = x.clamp(-495.0, 495.0);
        y = y.clamp(-495.0, 495.0);
    }
    stamp(w, to.0, to.1, width, kind);
}

// ---- laut selatan 20% dunia (permintaan user): garis pantai
// bergelombang di y~302 (selatan = +y), kedalaman rata-rata
// ~198 m dari 1000 = ~19,8% tile. Murni dari seed+x supaya
// render/minimap/tes sepakat tanpa data tambahan.
pub(crate) fn sea_coast_y(seed: u64, tx: i32) -> i32 {
    let ph = (seed % 628) as f32 / 100.0;
    (302.0 + 17.0 * (tx as f32 * 0.008 + ph).sin()
        + 9.0 * (tx as f32 * 0.021 + ph * 2.0).sin()) as i32
}
pub(crate) fn is_sea(seed: u64, tx: i32, ty: i32) -> bool {
    ty > sea_coast_y(seed, tx)
}
// x dermaga desa nelayan pesisir (deterministik seed)
pub(crate) fn pier_x(seed: u64) -> i32 {
    -160 + (seed % 320) as i32
}
pub(crate) fn coastal_node(seed: u64) -> (i32, i32, i32) {
    let fx = pier_x(seed);
    (fx, sea_coast_y(seed, fx) - 44, 62)
}
// tiga pulau kecil di laut selatan (tujuan berlayar: pantai
// pendaratan + kelapa dari pass pohon tepi air + batu tengah).
// Deterministik seed, jauh dari kolom dermaga supaya jalur
// keluar dermaga tidak pernah tertutup pulau.
pub(crate) fn sea_islands(seed: u64) -> [(i32, i32, i32); 3] {
    let mut out = [(0, 0, 0); 3];
    for i in 0..3 {
        let h = (seed >> (i * 17 + 5)) as i32;
        let mut x = -350 + i as i32 * 330 + (h.rem_euclid(121) - 60);
        if (x - pier_x(seed)).abs() < 70 { x += 90; }
        let y = sea_coast_y(seed, x) + 78
            + (h / 128).rem_euclid(64);
        out[i] = (x, y.min(462), 11 + (h / 8192).rem_euclid(6));
    }
    out
}
// Tabel band hipsometrik tunggal (render3d + minimap membaca
// ini, tidak ada salinan): level 0,45 m/level, band <=5
// (<=2,25 m) hangat, 6-12 netral, 13-19 sejuk, 20-26 biru-abu,
// >=27 (>=12,15 m) pucat biru. Batas dites tepat di bawah/atas.
pub(crate) fn elev_band(level: i32) -> [f32; 3] {
    match level {
        i32::MIN..=5 => [1.08, 1.04, 0.84],
        6..=12 => [1.0, 1.0, 1.0],
        13..=19 => [0.86, 1.0, 0.96],
        20..=26 => [0.80, 0.92, 1.06],
        _ => [0.90, 1.02, 1.20],
    }
}
// BFS jarak air ke darat alami, cap 55 (pita terdalam water_tint
// mulai 55, lebih jauh tidak dibedakan). Sumber = tile alami
// (rumput/pohon/sawah/batu); rute/plaza/bangunan bukan sumber.
fn compute_water_dist(w: &mut PcgWorld) {
    use std::collections::VecDeque;
    let mut q: VecDeque<usize> = VecDeque::new();
    for (i, &t) in w.tiles.iter().enumerate() {
        if matches!(t, TK_GRASS | TK_TREE | TK_FIELD | TK_ROCK) {
            w.water_dist[i] = 0;
            q.push_back(i);
        } else {
            w.water_dist[i] = 55;
        }
    }
    while let Some(i) = q.pop_front() {
        let d = w.water_dist[i];
        if d >= 55 { continue; }
        let (x, y) = (i as i32 % WORLD_TILES - WORLD_HALF,
                      i as i32 / WORLD_TILES - WORLD_HALF);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            if let Some(ni) = idx(x + dx, y + dy) {
                if w.water_dist[ni] > d + 1 {
                    w.water_dist[ni] = d + 1;
                    q.push_back(ni);
                }
            }
        }
    }
}
pub(crate) fn generate(seed: u64) -> PcgWorld {
    let mut root = SplitMix64::new(seed);
    let mut rng_field = root.child();
    let mut rng_road = root.child();
    let mut rng_node = root.child();
    let mut rng_house = root.child();
    let mut rng_tree = root.child();

    let n = (WORLD_TILES * WORLD_TILES) as usize;
    let mut w = PcgWorld {
        seed, tiles: vec![TK_GRASS; n], biome: vec![0; n],
        height: vec![0; n], water_dist: vec![55; n],
        summits: Vec::new(),
        buildings: Vec::new(), doors: Default::default(), nodes: Vec::new(),
        interest: Vec::new(),
        stats: PcgStats::default(), reachable_ok: false,
        reachable: vec![0; n.div_ceil(64)], big: false, sectors: Default::default(),
    };

    // ---- node desa: 14 titik cincin mengelilingi hub seperti
    // permukiman 2x2 km nyata (jalan residensial di semua arah,
    // lebih padat selatan/barat + klaster tenggara, timur laut
    // jarang); timur jauh tetap zona tempur bukit.
    let mut attempts = 0;
    while w.nodes.len() < 13 && attempts < 6000 {
        attempts += 1;
        let ang = rng_node.f32() * std::f32::consts::TAU;
        let rad = 150.0 + rng_node.f32().powf(0.8) * 310.0; // meter game dari hub
        let (x, y) = ((ang.cos() * rad) as i32, (ang.sin() * rad) as i32);
        // timur laut jarang (referensi: kuadran TU hampir kosong)
        if x > 110 && y < -110 && !rng_node.chance(0.18) { continue; }
        // timur jauh = bukit zona tempur, bukan permukiman
        if x > 350 && y < 60 { continue; }
        // selatan = laut: node acak tidak tenggelam; desa
        // nelayan pesisir ditambah khusus di bawah
        if y > 208 { continue; }
        if w.nodes.iter().any(|&(nx, ny, _)| (nx - x).pow(2) + (ny - y).pow(2) < 115 * 115) {
            continue;
        }
        let r = rng_node.range_i32(45, 86); // radius desa meter game
        w.nodes.push((x, y, r));
    }
    // desa nelayan pesisir wajib: ganti node yang bertabrakan,
    // isi ulang node acak sampai tetap 14 (relokasi jujur:
    // dunia seed sama bergeser di selatan, progres tersimpan)
    {
        let coast = coastal_node(seed);
        w.nodes.retain(|&(nx, ny, _)| {
            (nx - coast.0).pow(2) + (ny - coast.1).pow(2)
                >= 115 * 115
        });
        w.nodes.push(coast);
        let mut att = 0;
        while w.nodes.len() < 14 && att < 6000 {
            att += 1;
            let ang = rng_node.f32() * std::f32::consts::TAU;
            let rad = 150.0 + rng_node.f32().powf(0.8) * 310.0;
            let (x, y) = ((ang.cos() * rad) as i32,
                          (ang.sin() * rad) as i32);
            if y > 208 || (x > 350 && y < 60) { continue; }
            if w.nodes.iter().any(|&(nx, ny, _)|
                (nx - x).pow(2) + (ny - y).pow(2) < 115 * 115) {
                continue;
            }
            let r = rng_node.range_i32(45, 86);
            w.nodes.push((x, y, r));
        }
    }


    // cache garis pantai per kolom + mask cakram node: loop
    // per-tile di bawah (field/finalisasi/pohon, 1 jt tile)
    // dulu memanggil sea_coast_y (2 sin) dan memindai 14 node
    // per tile = kerja kuadratik terhadap jumlah node; mask
    // distempel sekali dari cakram yang sama persis, hasil
    // dunia identik (grid_hash ter-pin di tes).
    let coast: Vec<i32> = (-WORLD_HALF..WORLD_HALF)
        .map(|tx| sea_coast_y(seed, tx)).collect();
    let (mut node_r, mut node_near, mut node_core) =
        (vec![false; n], vec![false; n], vec![false; n]);
    for &(nx, ny, r) in &w.nodes {
        for (mask, rad) in [(&mut node_r, r),
                            (&mut node_near, r + 24),
                            (&mut node_core, (r as f32 * 0.96) as i32)] {
            for ty in ny - rad..=ny + rad {
                for tx in nx - rad..=nx + rad {
                    if (tx - nx).pow(2) + (ty - ny).pow(2) <= rad * rad {
                        if let Some(i) = idx(tx, ty) { mask[i] = true; }
                    }
                }
            }
        }
    }

    // ---- field biome: elevasi naik ke timur, kelembapan + suhu
    // memilih hutan/bambu/savana/bunga; selatan sawah/pesisir.
    // Noise suhu/bunga digambar SESUDAH tiga noise lama supaya
    // elevasi/kelembapan/sawah seed lama tidak bergeser.
    let elev_n = Noise::new(rng_field.next_u64(), 140.0);
    let moist_n = Noise::new(rng_field.next_u64(), 180.0);
    let field_n = Noise::new(rng_field.next_u64(), 100.0);
    let temp_n = Noise::new(rng_field.next_u64(), 220.0);
    let flower_n = Noise::new(rng_field.next_u64(), 85.0);
    let east_col: Vec<f32> = (0..WORLD_TILES)
        .map(|gx| (gx as f32 / WORLD_TILES as f32).powf(1.6)).collect();
    for gy in 0..WORLD_TILES {
        for gx in 0..WORLD_TILES {
            let i = (gy * WORLD_TILES + gx) as usize;
            let (tx, ty) = (gx - WORLD_HALF, gy - WORLD_HALF);
            let east = east_col[gx as usize];
            let d2 = tx * tx + ty * ty;
            let hub_flat = if d2 > 175 * 175 { 1.0 }
                else { ((d2 as f32).sqrt() / 175.0).clamp(0.25, 1.0) };
            // field hanya dipakai selatan: hemat sepertiga noise
            let (elev_v, moist_v, field_v) = (elev_n.at(tx, ty),
                moist_n.at(tx, ty),
                if ty > 175 { field_n.at(tx, ty) } else { 0.0 });
            let elev = (elev_v * 0.40 + east * 0.64) * hub_flat;
            let moist = moist_v + if ty > 125 { 0.08 } else { 0.0 };
            // inti desa bukan sawah/batu: petak sawah mengelilingi
            // permukiman, tidak menembus rumah/gang (aneh di peta)
            let in_node = ty > 120 && node_core[i];
            // sawah/biome kering menjauhi desa +24 m: celah antar
            // rumah tetap rumput/tanah aus tenang, bukan petak
            // emas-hijau patchwork di dalam permukiman (screenshot)
            let near_node = node_near[i];
            // sawah = petak persegi panjang 30x22 m dengan pematang
            // rumput 2 m, dipilih per petak (bukan amoeba noise yang
            // menelan desa); warna hijau/emas juga per petak di render
            let (pcx, pcy) = (tx.div_euclid(30), ty.div_euclid(22));
            let (plx, ply) = (tx.rem_euclid(30), ty.rem_euclid(22));
            let plot = crate::hash2(pcx * 7 + (seed % 997) as i32,
                                    pcy * 11 - 3) % 100 < 66;
            let field_plot = ty > 158 && ty < coast[gx as usize] - 26
                && !near_node && elev < 0.68
                && plot && field_v > 0.34
                && (2..28).contains(&plx) && (2..20).contains(&ply);
            // suhu: noise besar + hangat ke selatan, dingin naik
            // elevasi (puncak berkabut dingin, savana panas kering)
            let temp = temp_n.at(tx, ty) + ty as f32 / 500.0 * 0.10
                - elev * 0.28;
            w.biome[i] = if elev > 0.905 { BI_PUNCAK }
                else if elev > 0.80 { BI_GUNUNG }
                else if elev > 0.62 && moist > 0.34 { BI_PINUS }
                else if field_plot { BI_SAWAH }
                else if moist > 0.63 && elev < 0.56 { BI_BAMBU }
                else if moist > 0.56 && elev > 0.26 { BI_JATI }
                else if temp > 0.64 && moist < 0.46 && elev < 0.55 {
                    BI_SAVANA
                }
                else if ty > 225 && field_v > 0.50 && !near_node {
                    BI_SAVANA // ladang kering lama = savana selatan
                }
                else if flower_n.at(tx, ty) > 0.69
                    && (0.34..0.66).contains(&moist) && elev < 0.62 {
                    BI_BUNGA
                } else { BI_PADANG };
            if field_plot {
                w.tiles[i] = TK_FIELD;
            }
            // batu berkelompok di punggungan timur, bukan titik acak:
            // hanya massa elevasi tinggi + noise massa yang sama
            if elev > 0.94 && elev_v > 0.55 && !in_node
                && ty < coast[gx as usize] - 8 {
                w.tiles[i] = TK_ROCK;
            }
        }
    }

    // ---- laut selatan: semua tile di selatan garis pantai
    // jadi air (pantai pasir digambar renderer di strip utara
    // garis; kolisi air lama = tidak bisa jalan ke laut dalam)
    for ty in -WORLD_HALF..WORLD_HALF {
        for tx in -WORLD_HALF..WORLD_HALF {
            if ty > coast[(tx + WORLD_HALF) as usize] {
                w.set(tx, ty, TK_WATER);
            }
        }
    }
    // ---- air referensi 2x2 km diskala 1:2: drainase utara-selatan
    // di barat (x~-390 m, lebar ~3 m) + anak sungai timur-barat di
    // selatan kampus (y~+330 m, lebar ~5 m); jalan menyeberang = jembatan.
    {
        // drainase barat: berkelok halus utara -> selatan
        let base_x = -390.0 + rng_road.range_i32(-30, 31) as f32;
        let mut x = base_x;
        let mut y = -495.0f32;
        while y < 495.0 {
            stamp(&mut w, x, y, 2.0, TK_WATER);
            let target_x = base_x + (y * 0.0032).sin() * 45.0;
            x += (target_x - x) * 0.02 + (rng_road.f32() - 0.5) * 0.5;
            y += 2.0;
        }
        // anak sungai selatan: timur-barat berkelok di y~+65,
        // dari bukit timur menuju drainase barat
        let base_y = 246.0 + rng_road.range_i32(-14, 15) as f32;
        let mut y = base_y;
        let mut x = 495.0f32;
        while x > -495.0 {
            stamp(&mut w, x, y, 3.0, TK_WATER);
            let target_y = base_y + (x * 0.004).sin() * 30.0;
            y += (target_y - y) * 0.02 + (rng_road.f32() - 0.5) * 0.5;
            x -= 2.0;
        }
    }
    // irigasi lurus di zona ladang selatan (saluran referensi 11 km)
    for k in 0..7 {
        let ty = 260 + k * 33 + rng_road.range_i32(-5, 6);
        for tx in -480..300 {
            // saluran hanya di dalam sawah (sawah di kedua sisi):
            // garis lurus tidak lagi memotong desa/rumput
            if w.tile(tx, ty) == TK_FIELD
                && w.tile(tx, ty - 3) == TK_FIELD
                && w.tile(tx, ty + 3) == TK_FIELD {
                w.set(tx, ty, TK_WATER);
            }
        }
    }
    for k in 0..5 {
        let tx = -380 + k * 110 + rng_road.range_i32(-10, 11);
        for ty in 190..490 {
            if w.tile(tx, ty) == TK_FIELD
                && w.tile(tx - 3, ty) == TK_FIELD
                && w.tile(tx + 3, ty) == TK_FIELD {
                w.set(tx, ty, TK_WATER);
            }
        }
    }

    // ---- danau tenggara di kaki bukit timur + tebing batu di
    // utara danau: air terjun digambar renderer di muka tebing
    // yang berbatasan air (gunung+air, landmark alam zona timur).
    // Distempel sebelum jalan/rumah: jalan menyeberang = jembatan,
    // place_building menolak footprint di air/batu.
    {
        let (lx, ly) = (390 + rng_road.range_i32(-25, 26),
                        222 + rng_road.range_i32(-12, 13));
        for ty in ly - 34..=ly + 34 {
            for tx in lx - 52..=lx + 52 {
                let (dx, dy) = ((tx - lx) as f32 / 52.0,
                                (ty - ly) as f32 / 34.0);
                let wob = 1.0 + ((tx * 7 + ty * 13) % 5) as f32 * 0.02;
                if dx * dx + dy * dy < wob {
                    w.set(tx, ty, TK_WATER);
                }
            }
        }
        // punggung tebing melengkung di tepi utara danau
        for tx in lx - 46..=lx + 46 {
            let edge = ly - 30 + ((tx - lx) * (tx - lx)) / 90;
            for ty in edge - 7..=edge {
                if w.tile(tx, ty) != TK_WATER {
                    w.set(tx, ty, TK_ROCK);
                }
            }
        }
        // kolam kecil barat laut dekat drainase (bambu tepi air)
        let (px, py) = (-330 + rng_road.range_i32(-20, 21),
                        -300 + rng_road.range_i32(-20, 21));
        for ty in py - 13..=py + 13 {
            for tx in px - 19..=px + 19 {
                let (dx, dy) = ((tx - px) as f32 / 19.0,
                                (ty - py) as f32 / 13.0);
                if dx * dx + dy * dy < 1.0 {
                    w.set(tx, ty, TK_WATER);
                }
            }
        }
    }

    // ---- jalan utama meniru geometri 2x2 km: spine Habibie
    // kurva-S (barat y~+9, lewat selatan hub, menurun ke tenggara
    // y~+30, lalu naik ke timur laut), Kasmat Lahay diagonal
    // barat-laut -> tenggara menyatu spine di barat daya hub,
    // Zainal Umar Sidiki timur-barat di utara.
    let spine_y = 50.0; // spine lewat selatan hub kampus
    let spine_pts: [(f32, f32); 8] = [
        (-495.0, 10.0), (-240.0, 28.0), (-110.0, 43.0), (-20.0, 50.0),
        (85.0, 50.0), (170.0, 75.0), (290.0, 5.0), (495.0, -90.0),
    ];
    for seg in spine_pts.windows(2) {
        walk_road(&mut w, &mut rng_road, seg[0], seg[1],
                  ROAD_SPINE_R, TK_ROAD, 0.025);
    }
    let west_x = -165.0; // titik temu Kasmat-spine barat daya hub
    walk_road(&mut w, &mut rng_road, (-335.0, -495.0), (-235.0, -180.0), ROAD_SECOND_R, TK_ROAD, 0.025);
    walk_road(&mut w, &mut rng_road, (-235.0, -180.0), (west_x, spine_y), ROAD_SECOND_R, TK_ROAD, 0.025);
    walk_road(&mut w, &mut rng_road, (west_x, spine_y), (-75.0, 240.0), ROAD_SECOND_R, TK_ROAD, 0.025);
    walk_road(&mut w, &mut rng_road, (-75.0, 240.0),
        (-35.0, sea_coast_y(seed, -35) as f32 - 8.0), ROAD_SECOND_R, TK_ROAD, 0.025);
    let north_y = -275.0 + rng_road.range_i32(-28, 29) as f32;
    walk_road(&mut w, &mut rng_road, (-495.0, north_y), (-235.0, north_y + 15.0), ROAD_SECOND_R, TK_ROAD, 0.025);
    walk_road(&mut w, &mut rng_road, (-235.0, north_y + 15.0),
        (430.0, north_y - 20.0), ROAD_SECOND_R, TK_ROAD, 0.025);
    // y spine aproksimasi per x untuk target jalan desa/rumah tepi
    let spine_at = |x: i32| -> f32 {
        match x {
            i32::MIN..=-110 => 35.0,
            -109..=85 => 50.0,
            86..=200 => 70.0,
            201..=320 => 10.0,
            _ => -55.0,
        }
    };

    // jalan desa: pusat desa -> titik terdekat PERSIS di poliline
    // jalan utama (spine/Kasmat/utara), bukan aproksimasi garis
    // yang berhenti sebagai stub di rumput. Hierarki lebar di
    // konstanta ROAD_*/PATH_* di atas.
    let nodes = w.nodes.clone();
    let kasmat_pts: [(f32, f32); 5] = [(-335.0, -495.0), (-235.0, -180.0),
        (west_x, spine_y), (-75.0, 240.0),
        (-35.0, sea_coast_y(seed, -35) as f32 - 8.0)];
    let north_pts: [(f32, f32); 3] = [(-495.0, north_y),
        (-235.0, north_y + 15.0), (430.0, north_y - 20.0)];
    let nearest_on = |pts: &[(f32, f32)], x: f32, y: f32| {
        let mut best = (f32::MAX, pts[0]);
        for seg in pts.windows(2) {
            let (ax, ay) = seg[0];
            let (dx, dy) = (seg[1].0 - ax, seg[1].1 - ay);
            let t = (((x - ax) * dx + (y - ay) * dy)
                / (dx * dx + dy * dy).max(1.0)).clamp(0.0, 1.0);
            let q = (ax + dx * t, ay + dy * t);
            let d = (q.0 - x).powi(2) + (q.1 - y).powi(2);
            if d < best.0 { best = (d, q); }
        }
        best
    };
    for &(nx, ny, _) in &nodes {
        let (x, y) = (nx as f32, ny as f32);
        let target = [nearest_on(&spine_pts, x, y),
                      nearest_on(&kasmat_pts, x, y),
                      nearest_on(&north_pts, x, y)]
            .iter().copied()
            .min_by(|a, b| a.0.partial_cmp(&b.0)
                .unwrap_or(std::cmp::Ordering::Equal))
            .map_or((0.0, spine_y), |(_, q)| q);
        walk_road(&mut w, &mut rng_road, (x, y), target,
                  PATH_CONNECTOR_R, TK_PATH, 0.05);
    }

    // jalan internal desa (level-design: golden path + cabang,
    // bukan waffle lingkaran penuh): jalan utama desa + jalan
    // silang lewat alun-alun pusat, cabang gang terbatas panjang
    // di blok yang dihuni, tepi desa tidak beraturan (bukan
    // lingkaran sempurna terklip grid).
    let (cos_t, sin_t) = (TILT.cos(), TILT.sin());
    for &(nx, ny, r) in &nodes {
        let phase = (crate::hash2(nx * 3, ny * 5) % 628) as f32 / 100.0;
        // cabang: (posisi, awal, akhir) deterministik per desa
        let branch = |k: i32| {
            let h = crate::hash2(nx + k * 37, ny - k * 17);
            let lo = -((r as f32) * (0.45 + (h % 40) as f32 / 100.0));
            let hi = (r as f32) * (0.45 + ((h >> 8) % 40) as f32 / 100.0);
            (lo, hi)
        };
        for ty in ny - r - 4..=ny + r + 4 {
            for tx in nx - r - 4..=nx + r + 4 {
                let (dx, dy) = ((tx - nx) as f32, (ty - ny) as f32);
                let dist = (dx * dx + dy * dy).sqrt();
                let ang = dy.atan2(dx);
                let r_eff = r as f32 * (0.86
                    + 0.14 * (3.0 * ang + phase).sin()
                    + 0.08 * (5.0 * ang - phase).sin());
                if dist > r_eff { continue; }
                let u = dx * cos_t + dy * sin_t;
                let v = -dx * sin_t + dy * cos_t;
                let main_st = (v.abs() <= 1.65 && u.abs() <= r as f32 * 0.88)
                    || (u.abs() <= 1.65 && v.abs() <= r as f32 * 0.88);
                let mut lane = false;
                for (k, off) in [(1, 18.0f32), (2, -18.0), (3, 36.0), (4, -36.0)] {
                    if r >= 45 && (v - off).abs() <= 1.1 {
                        let (lo, hi) = branch(k);
                        lane |= (lo..=hi).contains(&u);
                    }
                    if r >= 58 && (u - off).abs() <= 1.1 {
                        let (lo, hi) = branch(k + 10);
                        lane |= (lo..=hi).contains(&v);
                    }
                }
                // alun-alun pusat: cakram paving tempat konektor,
                // jalan utama desa, masjid, dan pasar bertemu
                let plaza = dist <= 4.6; // alun-alun ~9 m
                if main_st || lane || plaza {
                    let cur = w.tile(tx, ty);
                    // alun-alun menimpa strip tanah konektor yang
                    // membelahnya; aspal tetap dilindungi
                    if cur == TK_GRASS || cur == TK_FIELD
                        || (plaza && cur == TK_PATH) {
                        w.set(tx, ty, if plaza { TK_PLAZA } else { TK_PATH });
                    }
                }
            }
        }
    }

    // ---- dermaga desa nelayan: dek kayu menjorok ke laut
    // dari pantai + ujung plaza kecil (spot pancing/POI);
    // jalan desa nelayan menyambung ke konektor seperti biasa
    {
        let px = pier_x(seed);
        let cy = sea_coast_y(seed, px);
        for ty in cy - 6..=cy + 30 {
            for tx in px - 1..=px + 1 {
                if w.tile(tx, ty) == TK_WATER || ty < cy {
                    w.set(tx, ty, TK_PATH);
                }
            }
        }
        for ty in cy + 27..=cy + 31 {
            for tx in px - 2..=px + 2 { w.set(tx, ty, TK_PLAZA); }
        }
    }
    // ---- pulau kecil laut selatan: elips rumput (tepi pasir
    // digambar renderer di sisi air), batu kecil di tengah.
    // Di-stamp sesudah laut+dermaga, sebelum rumah/pohon: pass
    // pohon tepi air menanam kelapa, rumah tidak pernah di sini
    // (node semua di darat).
    for (ix, iy, ir) in sea_islands(seed) {
        for dy in -ir..=ir {
            for dx in -ir - 4..=ir + 4 {
                let q = (dx as f32 / (ir + 4) as f32).powi(2)
                    + (dy as f32 / ir as f32).powi(2);
                if q <= 1.0 && w.tile(ix + dx, iy + dy) == TK_WATER {
                    w.set(ix + dx, iy + dy, TK_GRASS);
                }
            }
        }
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                if dx.abs() + dy.abs() < 2 {
                    w.set(ix + dx, iy + dy, TK_ROCK);
                }
            }
        }
    }
    // ---- landmark masjid per klaster besar + rumah-rumah.
    // Footprint besar (revisi): rumah 7-10 x 6-8 m, masjid
    // 20x14 m; pekarangan + celah napas lebih lebar supaya
    // jalan/plaza bernapas, bukan blok rapat.
    for &(nx, ny, r) in &nodes {
        if r >= 68 {
            // pusat node bisa di sungai/jalan utama/batu: coba offset
            // di sekitar pusat sebelum menyerah, landmark tidak boleh
            // berdiri di air atau memutus jalan utama (place_building
            // menolak tile itu untuk landmark) dan tidak boleh hilang
            // diam-diam di batu bukit
            let mut placed: Option<(i32, i32)> = None;
            for (ox, oy) in [(0, 0), (-22, 0), (22, 0), (0, -22), (0, 22),
                             (-22, -22), (22, -22), (-22, 22), (22, 22),
                             (-40, 0), (40, 0), (0, -40), (0, 40),
                             (-40, -40), (40, 40)] {
                if place_building(&mut w, nx - 10 + ox, ny - 7 + oy,
                                  20, 14, TK_LANDMARK, 0, true) {
                    placed = Some((nx + ox, ny + oy));
                    break;
                }
            }
            if let Some((cx, cy)) = placed {
                // halaman masjid: cincin gang di luar footprint
                for dy in -9i32..=9 {
                    for dx in -12i32..=12 {
                        if dx.abs() == 12i32 || dy.abs() == 9i32 {
                            let cur = w.tile(cx + dx, cy + dy);
                            if cur == TK_GRASS || cur == TK_FIELD {
                                w.set(cx + dx, cy + dy, TK_PATH);
                            }
                        }
                    }
                }
            }
        }
        let tries = (r * r) as usize; // footprint besar: desa bernapas
        for _ in 0..tries {
            // rumah disampel di sepanjang jalan desa (utama/silang/
            // cabang) dengan pekarangan 3-10 m, bukan titik polar
            // acak di cakram desa (blok acak = aneh di peta)
            let rf = r as f32;
            let along = (rng_house.f32() * 2.0 - 1.0) * rf * 0.86;
            let side = if rng_house.chance(0.5) { 1.0 } else { -1.0 };
            let yard = 5.0 + rng_house.f32().powf(1.5) * 5.0;
            let (u, v) = match rng_house.below(100) {
                0..=44 => (along, side * yard),
                45..=69 => (side * yard, along),
                _ if r >= 58 => {
                    let off = [18.0, -18.0, 36.0, -36.0]
                        [rng_house.below(4) as usize];
                    if rng_house.chance(0.6) {
                        (along * 0.8, off + side * (5.0 + rng_house.f32() * 5.0))
                    } else {
                        (off + side * (5.0 + rng_house.f32() * 5.0), along * 0.8)
                    }
                }
                _ => (along, side * yard),
            };
            let (dx, dy) = (u * cos_t - v * sin_t, u * sin_t + v * cos_t);
            let d = (dx * dx + dy * dy).sqrt();
            if d > rf * 0.98 { continue; }
            let (hx, hy) = (nx + dx as i32, ny + dy as i32);
            let falloff = 1.0 - d / (rf + 12.0);
            if !rng_house.chance(0.55 + falloff * 0.45) { continue; }
            // footprint rumah besar: lebar 7-10, dalam 6-8
            let (bw, bh) = match rng_house.below(100) {
                0..=24 => (7, 6),
                25..=54 => (8, 6),
                55..=74 => (8, 7),
                75..=89 => (9, 7),
                _ => (10, 8),
            };
            // bonus menempel jalan/gang (dalam 2 m dari footprint);
            // jauh dari jalan jarang lolos
            let near_road = (hy - 4..hy + bh + 4).any(|ty| {
                (hx - 4..hx + bw + 4).any(|tx| {
                    matches!(w.tile(tx, ty), TK_PATH | TK_ROAD | TK_PLAZA)
                })
            });
            // rumah menempel jalan/alun-alun; rumah pekarangan
            // jauh dari jalan hanya sesekali (blok tidak acak)
            if !near_road && !rng_house.chance(0.10) { continue; }
            let variant = rng_house.below(3) as u8;
            place_building(&mut w, hx, hy, bw, bh, TK_HOUSE, variant, false);
        }
    }
    // rumah renggang sepanjang spine di luar node (permukiman tepi jalan)
    for _ in 0..1700 {
        let hx = rng_house.range_i32(-480, 240);
        let hy = spine_at(hx) as i32 + rng_house.range_i32(-26, 27);
        if hx * hx + hy * hy < 140 * 140 { continue; } // lahan kampus
        let (bw, bh) = (rng_house.range_i32(7, 11), rng_house.range_i32(6, 9));
        let near_road = (hy - 3..hy + bh + 3).any(|ty| {
            (hx - 3..hx + bw + 3).any(|tx| w.tile(tx, ty) == TK_ROAD)
        });
        if near_road {
            let variant = rng_house.below(3) as u8;
            place_building(&mut w, hx, hy, bw, bh, TK_HOUSE, variant, false);
        }
    }

    // ---- pohon: rumpun + clearing, bukan scatter seragam.
    // Densitas dari field grove 42 m (procedural-gen: child-stream
    // dekorasi + noise berkelompok): hutan rapat di rumpun, lapang
    // terbuka di clearing, pekarangan desa jarang, gradien
    // desa->hutan. Aturan keras: tidak menempel jalan/gang/plaza/
    // bangunan/pintu/sawah (kanopi tidak menutup rute/label),
    // jarak batang ortogonal >= 2 m, bambu hanya tepi air.
    {
        let grove_n = Noise::new(rng_tree.next_u64(), 42.0);
        let n_tiles = w.tiles.len();
        // mask jarak: near_water radius 6 (zona bambu/kelapa),
        // clear1 radius 1 dari rute/bangunan, clear2 radius 2 dari
        // bangunan + tile selatan pintu
        let mut near_water = vec![false; n_tiles];
        let mut clear = vec![false; n_tiles];
        let dilate = |mask: &mut Vec<bool>, tx: i32, ty: i32, r: i32| {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx * dx + dy * dy <= r * r + r {
                        if let Some(i) = idx(tx + dx, ty + dy) {
                            mask[i] = true;
                        }
                    }
                }
            }
        };
        for ty in -WORLD_HALF..WORLD_HALF {
            for tx in -WORLD_HALF..WORLD_HALF {
                match w.tile(tx, ty) {
                    // hanya air tepi: mask dibaca tile darat,
                    // dilasi dari air pedalaman tidak menambah
                    // cakupan darat (tepi lebih dekat)
                    TK_WATER if [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter().any(|&(dx, dy)|
                            w.tile(tx + dx, ty + dy) != TK_WATER) =>
                        dilate(&mut near_water, tx, ty, 6),
                    TK_ROAD | TK_PATH | TK_PLAZA | TK_FENCE | TK_WELL =>
                        dilate(&mut clear, tx, ty, 1),
                    TK_HOUSE | TK_LANDMARK | TK_CAMPUS =>
                        dilate(&mut clear, tx, ty, 2),
                    _ => {}
                }
            }
        }
        for b in &w.buildings {
            let (sx, sy) = door_south(b);
            dilate(&mut clear, sx, sy, 2);
        }
        for ty in -WORLD_HALF..WORLD_HALF {
            for tx in -WORLD_HALF..WORLD_HALF {
                let i = ((ty + WORLD_HALF) * WORLD_TILES
                    + tx + WORLD_HALF) as usize;
                if w.tiles[i] != TK_GRASS || clear[i] { continue; }
                if tx * tx + ty * ty < 92 * 92 { continue; } // kampus
                // sawah menempel: pohon hanya di pematang jauh,
                // bukan kanopi di atas petak
                if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter()
                    .any(|&(dx, dy)| w.tile(tx + dx, ty + dy) == TK_FIELD)
                    && !near_water[i] { continue; }
                // jarak batang: tidak ada pohon ortogonal menempel
                if w.tile(tx - 1, ty) == TK_TREE
                    || w.tile(tx, ty - 1) == TK_TREE { continue; }
                let grove = grove_n.at(tx, ty);
                let in_node = node_r[i];
                // per 10000 m2 sebelum jarak batang
                let density = if in_node {
                    // pekarangan: mangga/trembesi/beringin jarang,
                    // rumpun kecil di sudut blok
                    30.0 + grove * grove * 95.0
                } else if near_water[i] && grove > 0.42 {
                    520.0 // rumpun bambu tepi air
                } else {
                    match w.biome[i] {
                        BI_JATI => 80.0 + grove * grove * 1500.0,
                        BI_BAMBU => 160.0 + grove * grove * 1700.0,
                        BI_PINUS => 70.0 + grove * grove * 760.0,
                        BI_GUNUNG => 90.0 + grove * grove * 520.0,
                        BI_PUNCAK => 45.0 + grove * grove * 260.0,
                        BI_SAWAH => 18.0 + grove * grove * 90.0,
                        // bunga/savana terbuka: pohon payung jarang
                        BI_BUNGA => 4.0 + grove.powi(4) * 120.0,
                        BI_SAVANA => 6.0 + grove.powi(4) * 150.0,
                        _ => 8.0 + grove.powi(4) * 300.0, // padang
                    }
                };
                let mut h = seed ^ ((tx as u64) << 32)
                    ^ (ty as u32 as u64) ^ 0x706f_686f_6e21;
                h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                let h = (h ^ (h >> 27)) % 10_000;
                if (h as f32) < density { w.tiles[i] = TK_TREE; }
            }
        }
    }

    // ---- hub kampus buatan tangan di atas grid PCG (landmark hub):
    // pelataran, 3 gedung utama (bekas rumah desa, koordinat sama
    // supaya NPC/spawn/kolam tetap), gedung tambahan, kolam pancing
    // tenggara, sumur, pagar dengan celah jalan.
    stamp_hub(&mut w);

    // perbatasan dunia: cincin batu 2 m
    for t in -WORLD_HALF..WORLD_HALF {
        for k in 0..2 {
            w.set(t, -WORLD_HALF + k, TK_ROCK);
            // selatan = laut terbuka, bukan cincin batu
            if !is_sea(seed, t, WORLD_HALF - 1 - k) {
                w.set(t, WORLD_HALF - 1 - k, TK_ROCK);
            }
            w.set(-WORLD_HALF + k, t, TK_ROCK);
            w.set(WORLD_HALF - 1 - k, t, TK_ROCK);
        }
    }

    // pulau rumput kecil yang dikepung jalan/plaza diisi permukaan
    // mayoritas tetangga: persimpangan tidak berlubang rumput
    for _ in 0..2 {
        let mut fill: Vec<(i32, i32, u8)> = Vec::new();
        for ty in -WORLD_HALF + 1..WORLD_HALF - 1 {
            for tx in -WORLD_HALF + 1..WORLD_HALF - 1 {
                if !matches!(w.tile(tx, ty), TK_GRASS | TK_ROCK) { continue; }
                let (mut road, mut path, mut plaza) = (0, 0, 0);
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    match w.tile(tx + dx, ty + dy) {
                        TK_ROAD => road += 1,
                        TK_PATH => path += 1,
                        TK_PLAZA => plaza += 1,
                        _ => {}
                    }
                }
                if road + path + plaza >= 3 {
                    fill.push((tx, ty, if road >= path && road >= plaza {
                        TK_ROAD
                    } else if plaza > path { TK_PLAZA } else { TK_PATH }));
                }
            }
        }
        if fill.is_empty() { break; }
        for (tx, ty, kind) in fill { w.set(tx, ty, kind); }
    }


    // ---- titik minat pengisi tempat luas sepi (level-design:
    // landmark + jalur penghubung, bukan scatter acak): grid
    // jitter 46 m, satu titik per sel darat jauh dari desa/hub/
    // rute/air; jenis mengikuti biome; jalur setapak tipis ke
    // rute terdekat supaya pemain menemukan + bisa kembali.
    // Prop kebanyakan bisa diinjak (clearing/kemah/kolam tepi);
    // batu/kuil/rumpun solid kecil, tidak menutup koridor.
    {
        let mut rng_ip = SplitMix64::new(seed ^ 0x6269_6f6d_6521);
        for cy in -10..11 {
            for cx in -10..11 {
                let jx = (rng_ip.f32() - 0.5) * 36.0;
                let jy = (rng_ip.f32() - 0.5) * 36.0;
                // 5 percobaan offset per sel: sel pesisir/gunung
                // tidak kosong hanya karena jitter pertama buruk
                for (ox, oy) in [(0, 0), (18, 10), (-18, -12),
                                 (12, -18), (-14, 16)] {
                let (tx, ty) = (cx * 46 + 23 + jx as i32 + ox,
                                cy * 46 + 23 + jy as i32 + oy);
                if tx.abs() > 484 || ty.abs() > 484 { continue; }
                if ty > sea_coast_y(seed, tx) - 6 { continue; } // bukan pulau/laut
                if tx * tx + ty * ty < 100 * 100 { continue; } // hub
                if w.nodes.iter().any(|&(nx, ny, r)| {
                    (tx - nx).pow(2) + (ty - ny).pow(2)
                        <= (r + 8) * (r + 8)
                }) { continue; }
                if !matches!(w.tile(tx, ty), TK_GRASS | TK_ROCK) { continue; }
                // jauh dari rute/air/bangunan: titik minat di
                // tempat sepi, bukan menempel jalan desa
                let mut clear = true;
                for dy in -5..=5 {
                    for dx in -5..=5 {
                        let t = w.tile(tx + dx, ty + dy);
                        // air boleh 4-5 m (kemah pesisir/tepi
                        // sungai), rute/bangunan tetap jauh
                        if matches!(t, TK_ROAD | TK_PATH | TK_PLAZA
                            | TK_HOUSE | TK_LANDMARK | TK_CAMPUS
                            | TK_FIELD | TK_WELL)
                            || (t == TK_WATER
                                && dx.abs() <= 3 && dy.abs() <= 3)
                            || (t == TK_ROCK && (dx, dy) != (0, 0)
                                && dx.abs() <= 2 && dy.abs() <= 2) {
                            clear = false;
                        }
                    }
                }
                if !clear || ty > sea_coast_y(seed, tx) - 10 { continue; }
                let bi = w.biome_at(tx, ty) as u8;
                let h = rng_ip.next_u64() % 100;
                let kind = match bi {
                    BI_BUNGA | BI_PADANG if h < 45 => IP_BUNGA,
                    BI_GUNUNG | BI_PINUS | BI_PUNCAK if h < 70 => IP_BATU,
                    BI_JATI | BI_BAMBU if h < 50 => IP_RUMPUN,
                    _ if h < 22 => IP_KUIL,
                    _ if h < 42 => IP_KOLAM,
                    _ if h < 68 => IP_KEMAH,
                    _ => IP_BUNGA,
                };
                // stempel bentuk dasar per jenis
                match kind {
                    IP_BUNGA => {
                        stamp(&mut w, tx as f32, ty as f32, 2.8, TK_PLAZA);
                        if let Some(i) = idx(tx, ty) { w.biome[i] = BI_BUNGA; }
                    }
                    IP_BATU => {
                        stamp(&mut w, tx as f32, ty as f32, 2.6, TK_PLAZA);
                        for (dx, dy) in [(0, 0), (2, 1), (-2, 1)] {
                            w.set(tx + dx, ty + dy, TK_ROCK);
                        }
                    }
                    IP_KUIL => {
                        stamp(&mut w, tx as f32, ty as f32, 3.0, TK_PLAZA);
                        for (dx, dy) in [(-2, -2), (2, -2), (0, -3)] {
                            w.set(tx + dx, ty + dy, TK_ROCK);
                        }
                    }
                    IP_KEMAH => stamp(&mut w, tx as f32, ty as f32,
                                      2.3, TK_PATH),
                    IP_RUMPUN => {
                        stamp(&mut w, tx as f32, ty as f32, 3.0, TK_PLAZA);
                        for (dx, dy) in [(-5, -3), (5, -3), (-5, 3),
                                         (5, 3), (0, -6)] {
                            // jarak batang ortogonal >= 2 m
                            if w.tile(tx + dx, ty + dy) == TK_GRASS
                                && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                                    .iter().all(|&(ax, ay)| {
                                        w.tile(tx + dx + ax,
                                               ty + dy + ay) != TK_TREE
                                    }) {
                                w.set(tx + dx, ty + dy, TK_TREE);
                            }
                        }
                    }
                    _ => { // kolam kecil: air + tepi plaza pasir
                        stamp(&mut w, tx as f32, ty as f32, 3.6, TK_PLAZA);
                        stamp(&mut w, tx as f32, ty as f32, 2.8, TK_WATER);
                    }
                }
                // jalur ke rute terdekat (sampel tiap 2 m, <=110 m)
                let (mut best, mut bd) = (None, i32::MAX);
                for sy in (ty - 110..=ty + 110).step_by(2) {
                    for sx in (tx - 110..=tx + 110).step_by(2) {
                        if matches!(w.tile(sx, sy),
                            TK_ROAD | TK_PATH | TK_PLAZA) {
                            let d = (sx - tx).pow(2) + (sy - ty).pow(2);
                            if d < bd { bd = d; best = Some((sx, sy)); }
                        }
                    }
                }
                if let Some((sx, sy)) = best {
                    let mut rng_t = SplitMix64::new(
                        seed ^ (tx as u64) << 20 ^ ty as u32 as u64);
                    walk_road(&mut w, &mut rng_t,
                        (tx as f32, ty as f32 + 3.0),
                        (sx as f32, sy as f32), 0.75, TK_PATH, 0.05);
                }
                w.interest.push((tx, ty, kind));
                break;
                }
            }
        }
    }

    place_slime_kingdom(&mut w, seed);
    // ---- elevasi nyata + jalur puncak sebelum validasi:
    // flood/repair di bawah wajib menghormati slope tebing
    build_height(&mut w, seed, &coast, &node_near);
    summit_trails(&mut w, seed);

    // ---- validasi flood-fill dari spawn; node tak terjangkau
    // diperbaiki dengan mengukir jalan desa ke spine (repair, skill
    // procedural-gen: validate -> repair, bukan reject). Tile keluar
    // bangunan juga wajib terjangkau: klaster rumah bisa tertutup
    // sungai/pohon/rumah lain walau pusat nodenya terjangkau, dan
    // pemain yang fast-travel masuk kantong itu keluar ke tempat
    // yang tidak bisa ditinggalkan jalan kaki.
    let mut clean_seen: Option<Vec<bool>> = None;
    for iter in 0..6 {
        let seen = flood(&w, crate::SPAWN_TILE);
        let bad: Vec<(i32, i32, i32)> = nodes.iter().copied()
            .filter(|&(nx, ny, _)| !ring_reachable(&w, &seen, nx, ny))
            .collect();
        let bad_exits: Vec<Building> = w.buildings.iter().copied()
            .filter(|b| {
                let (ex, ey) = exit_outside(&w, b);
                !idx(ex, ey).map_or(false, |i| seen[i])
            })
            .collect();
        // pintu wajib bisa dimasuki: tile selatan pintu (satu-satunya
        // jalan masuk bangunan lebar) harus bisa diinjak + terjangkau
        // spawn; kalau tidak, masjid/warung/penghuni/quest bangunan
        // itu tidak bisa diakses selamanya di seed ini
        let bad_doors: Vec<Building> = w.buildings.iter().copied()
            .filter(|b| !door_enterable(&w, &seen, b))
            .collect();
        let bad_summits: Vec<(i32, i32)> = w.summits.iter()
            .map(|&(x, y, _)| (x, y))
            .filter(|&(x, y)| !idx(x, y).map_or(false, |i| seen[i])
                && ![(1, 0), (-1, 0), (0, 1), (0, -1)].iter()
                    .any(|&(dx, dy)| idx(x + dx, y + dy)
                        .map_or(false, |i| seen[i])))
            .collect();
        let bad_interest: Vec<(i32, i32)> = w.interest.iter()
            .map(|&(x, y, _)| (x, y))
            .filter(|&(x, y)| !(-4..=4).any(|dy| (-4..=4).any(|dx|
                idx(x + dx, y + dy).map_or(false, |i| seen[i]))))
            .collect();
        if bad.is_empty() && bad_exits.is_empty() && bad_doors.is_empty()
            && bad_summits.is_empty() && bad_interest.is_empty() {
            w.reachable_ok = true;
            clean_seen = Some(seen); // flood bersih dipakai ulang
            break;
        }
        for (nx, ny, nr) in bad {
            if iter < 2 {
                // seed + target bervariasi per iterasi: seed sama
                // menggambar rute persis sama dan tidak mengubah apa
                // pun bila strip bangunan menghalangi
                let mut rng_fix = SplitMix64::new(
                    seed ^ (nx as u64) << 16 ^ ny as u32 as u64
                    ^ (iter as u64) << 40);
                let target = if iter == 0 {
                    (nx as f32, spine_at(nx))
                } else { (west_x, ny as f32) };
                walk_road(&mut w, &mut rng_fix, (nx as f32, ny as f32),
                    target, PATH_CONNECTOR_R, TK_PATH, 0.03);
            } else {
                // jalan terakhir: ukir gang Dijkstra dari tile bebas
                // terdekat pusat node ke tile terjangkau (menembus
                // pohon/air, rumah tetangga roboh) -- konektivitas
                // node tidak bergantung keberuntungan random-walk
                let start = (-nr..=nr).flat_map(|dy| (-nr..=nr)
                    .map(move |dx| (nx + dx, ny + dy)))
                    .filter(|&(tx, ty)| walkable(&w, tx, ty))
                    .min_by_key(|&(tx, ty)| (tx - nx).pow(2)
                        + (ty - ny).pow(2))
                    .unwrap_or((nx, ny));
                carve_to_seen(&mut w, &seen, start, None);
            }
        }
        for b in bad_exits {
            if !w.buildings.contains(&b) { continue; }
            let exit = exit_outside(&w, &b);
            carve_to_seen(&mut w, &seen, exit, Some(&b));
        }
        for b in bad_doors {
            if !w.buildings.contains(&b) { continue; }
            let (sx, sy) = door_south(&b);
            // rumah tetangga menutup tile selatan pintu: robohkan
            // utuh (footprint jadi rumput, bukan tile rumah sisa)
            if w.tile(sx, sy) == TK_HOUSE {
                if let Some(hb) = w.buildings.iter().copied().find(|h| {
                    h.kind == TK_HOUSE && *h != b
                        && (h.x..h.x + h.w).contains(&sx)
                        && (h.y..h.y + h.h).contains(&sy)
                }) {
                    demolish(&mut w, &hb);
                }
            }
            // landmark/kampus tidak pernah dirobohkan; bila tile
            // selatan pintu itu landmark/kampus, reachable_ok akhir
            // akan false dan sweep menangkapnya (tidak terjadi di
            // penempatan sekarang: node berjauhan, hub bersih)
            if matches!(w.tile(sx, sy), TK_LANDMARK | TK_CAMPUS) {
                continue;
            }
            carve_to_seen(&mut w, &seen, (sx, sy), Some(&b));
        }
        for (sx, sy) in bad_summits {
            carve_to_seen(&mut w, &seen, (sx, sy), None);
        }
        for (sx, sy) in bad_interest {
            carve_to_seen(&mut w, &seen, (sx, sy), None);
        }
        // jalan repair random-walk menyeberangi lereng: ratakan
        // elevasi rute authored sebelum flood berikutnya
        smooth_authored(&mut w);
    }
    // flood terakhir: verdict reachable_ok + bitset untuk query
    // tujuan fast travel/quest/spawn selama permainan
    {
        let seen = clean_seen.unwrap_or_else(|| flood(&w, crate::SPAWN_TILE));
        w.reachable_ok = nodes.iter()
            .all(|&(nx, ny, _)| ring_reachable(&w, &seen, nx, ny))
            && w.summits.iter().all(|&(x, y, _)|
                idx(x, y).map_or(false, |i| seen[i])
                || [(1, 0), (-1, 0), (0, 1), (0, -1)].iter()
                    .any(|&(dx, dy)| idx(x + dx, y + dy)
                        .map_or(false, |i| seen[i])))
            && w.buildings.iter().all(|b| {
                let (ex, ey) = exit_outside(&w, b);
                idx(ex, ey).map_or(false, |i| seen[i])
                    && door_enterable(&w, &seen, b)
            })
            && w.interest.iter().all(|&(x, y, _)| (-4..=4).any(|dy|
                (-4..=4).any(|dx| idx(x + dx, y + dy)
                    .map_or(false, |i| seen[i]))));
        for (i, &v) in seen.iter().enumerate() {
            if v { w.reachable[i / 64] |= 1u64 << (i % 64); }
        }
    }


    // peti hadiah dua desa Ponggo di alun-alunnya (sekali ambil,
    // terkunci sampai Ponggo tumbang: main.rs/grind.rs)
    for v in ponggo_villages(&w) {
        // tile dasar dicari supaya tile peti (offset 2,4/1,4
        // -> +2,+1) walkable+terhubung, bukan tenggelam di
        // sungai/kolam tepi alun-alun
        let a = arrival_tile(&w, v + 1);
        let mut t = a;
        'cari: for r in 0..30i32 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dy.abs()) != r { continue; }
                    let c = (a.0 + dx, a.1 + dy);
                    if walkable(&w, c.0, c.1)
                        && walkable(&w, c.0 + 2, c.1 + 1)
                        && w.is_reachable(c.0 + 2, c.1 + 1) {
                        t = c;
                        break 'cari;
                    }
                }
            }
        }
        if !w.interest.iter().any(|&(ix, iy, k)|
            k == IP_PONGGO && (ix, iy) == t) {
            w.interest.push((t.0, t.1, IP_PONGGO));
        }
    }

    // ---- finalisasi biome mengikuti geografi akhir: laut/
    // pesisir/mangrove dari jarak pantai, tepi sungai/danau dari
    // jarak air darat, sawah dari tile, desa/kampus dari node/hub.
    // Bambu jauh dari air turun jadi hutan jati (bambu = tepi air).
    {
        let n_tiles = w.tiles.len();
        let mut near_water = vec![false; n_tiles]; // radius 3
        let mut near_water6 = vec![false; n_tiles];
        for ty in -WORLD_HALF..WORLD_HALF {
            for tx in -WORLD_HALF..WORLD_HALF {
                if w.tile(tx, ty) != TK_WATER
                    || ty > coast[(tx + WORLD_HALF) as usize]
                    || [(1, 0), (-1, 0), (0, 1), (0, -1)].iter()
                        .all(|&(dx, dy)|
                            w.tile(tx + dx, ty + dy) == TK_WATER) {
                    continue; // air pedalaman: lihat dilasi pohon
                }
                for (mask, r) in [(&mut near_water, 3),
                                  (&mut near_water6, 6)] {
                    for dy in -r..=r {
                        for dx in -r..=r {
                            if dx * dx + dy * dy <= r * r + r {
                                if let Some(i) = idx(tx + dx, ty + dy) {
                                    mask[i] = true;
                                }
                            }
                        }
                    }
                }
            }
        }
        for ty in -WORLD_HALF..WORLD_HALF {
            for tx in -WORLD_HALF..WORLD_HALF {
                let i = ((ty + WORLD_HALF) * WORLD_TILES
                    + tx + WORLD_HALF) as usize;
                let t = w.tiles[i];
                let coast_d = coast[(tx + WORLD_HALF) as usize] - ty;
                w.biome[i] = if t == TK_WATER && coast_d < 0 {
                    BI_LAUT
                } else if crate::in_hub(tx, ty) && t != TK_WATER {
                    BI_KAMPUS
                } else if node_r[i]
                    && t != TK_WATER && t != TK_FIELD {
                    BI_DESA
                } else if t == TK_FIELD {
                    BI_SAWAH
                } else if t == TK_ROCK {
                    // batu selalu gunung/puncak/pinus, bukan
                    // tepi danau/pesisir (tinggi kontinu)
                    if matches!(w.biome[i],
                        BI_PUNCAK | BI_GUNUNG | BI_PINUS) {
                        w.biome[i]
                    } else { BI_GUNUNG }
                } else if t != TK_WATER
                    && w.height_level(tx, ty) >= 25 {
                    BI_PUNCAK // elevasi nyata menentukan biome tinggi
                } else if t != TK_WATER
                    && w.height_level(tx, ty) >= 18 {
                    BI_GUNUNG
                } else if t != TK_WATER
                    && w.height_level(tx, ty) >= 12
                    && !matches!(w.biome[i], BI_JATI | BI_BAMBU) {
                    BI_PINUS
                } else if (0..=7).contains(&coast_d) && t != TK_WATER {
                    // petak bakau 24 m bergantian pantai pasir
                    if crate::hash2(tx.div_euclid(24),
                                    ty.div_euclid(24)) % 100 < 42 {
                        BI_MANGROVE
                    } else { BI_PESISIR }
                } else if near_water[i] && t != TK_WATER {
                    // danau timur + kolam hub/barat-laut vs sungai
                    if (tx > 290 && ty > 150) || crate::in_hub(tx, ty)
                        || (tx < -260 && ty < -220) {
                        BI_DANAU
                    } else { BI_SUNGAI }
                } else if w.biome[i] == BI_BAMBU && !near_water6[i] {
                    BI_JATI
                } else { w.biome[i] };
                #[cfg(test)]
                { w.stats.biome_tiles[w.biome[i] as usize] += 1; }
            }
        }
        // ukur kekosongan (statistik tes saja): sampel darat
        // tiap 8 m, jarak node/hub vs +titik minat
        #[cfg(test)]
        let (mut before, mut after) = (0i32, 0i32);
        #[cfg(test)]
        // interior bermain saja: strip perbatasan 40 m
        // dikeluarkan dari metrik (dinyatakan di ART.md)
        for ty in (-460..460).step_by(8) {
            for tx in (-460..460).step_by(8) {
                if !w.is_reachable(tx, ty)
                    || matches!(w.tile(tx, ty), TK_WATER
                    | TK_HOUSE | TK_LANDMARK | TK_CAMPUS) { continue; }
                let mut d0 = tx * tx + ty * ty; // hub di asal
                for &(nx, ny, _) in &w.nodes {
                    d0 = d0.min((tx - nx).pow(2) + (ty - ny).pow(2));
                }
                let mut d1 = d0;
                for &(ix, iy, _) in &w.interest {
                    d1 = d1.min((tx - ix).pow(2) + (ty - iy).pow(2));
                }
                before = before.max((d0 as f32).sqrt() as i32);
                after = after.max((d1 as f32).sqrt() as i32);
            }
        }
        // jalur setapak tidak menyisakan pohon menempel rute
        // (invariant penempatan): pohon tepi jalur jadi rumput,
        // kecuali pohon authored hub/desa
        let mut clear_trees = Vec::new();
        for ty in -WORLD_HALF..WORLD_HALF {
            for tx in -WORLD_HALF..WORLD_HALF {
                if w.tile(tx, ty) != TK_TREE { continue; }
                if crate::in_hub(tx, ty) { continue; }
                if idx(tx, ty).map_or(false, |i| node_r[i]) {
                    continue;
                }
                if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter()
                    .any(|&(dx, dy)| matches!(w.tile(tx + dx, ty + dy),
                        TK_ROAD | TK_PATH | TK_PLAZA)) {
                    clear_trees.push((tx, ty));
                }
            }
        }
        for (tx, ty) in clear_trees { w.set(tx, ty, TK_GRASS); }
        #[cfg(test)]
        {
            w.stats.interest = w.interest.len();
            w.stats.empty_before = before;
            w.stats.empty_after = after;
        }
    }

    w.doors = w.buildings.iter().map(door_tile).collect();
    // statistik hanya dibaca tes: produksi tidak membayar
    // pindai grid penuh untuk angka laporan
    #[cfg(test)]
    {
    for &t in &w.tiles {
        match t {
            TK_ROAD => w.stats.road_tiles += 1,
            TK_PATH => w.stats.path_tiles += 1,
            TK_TREE => w.stats.trees += 1,
            TK_WATER => w.stats.water_tiles += 1,
            TK_FIELD => w.stats.field_tiles += 1,
            TK_ROCK => w.stats.rock_tiles += 1,
            _ => {}
        }
    }
    w.stats.houses = w.buildings.iter().filter(|b| b.kind == TK_HOUSE).count();
    w.stats.landmarks = w.buildings.iter().filter(|b| b.kind == TK_LANDMARK).count();
    w.stats.nodes = w.nodes.len();
    // statistik elevasi darat + tebing + puncak terjangkau
    {
        let (mut lo, mut hi, mut sum, mut cnt, mut cliff) =
            (f32::MAX, f32::MIN, 0.0f64, 0usize, 0usize);
        for ty in -WORLD_HALF..WORLD_HALF {
            for tx in -WORLD_HALF..WORLD_HALF {
                if w.tile(tx, ty) == TK_WATER { continue; }
                let h = w.height_at(tx, ty);
                lo = lo.min(h); hi = hi.max(h);
                sum += h as f64; cnt += 1;
                let lv = w.height_level(tx, ty);
                if [(1, 0), (0, 1)].iter().any(|&(dx, dy)|
                    (w.height_level(tx + dx, ty + dy) - lv).abs() >= 3
                    && w.tile(tx + dx, ty + dy) != TK_WATER) {
                    cliff += 1;
                }
            }
        }
        w.stats.elev_min = lo; w.stats.elev_max = hi;
        w.stats.elev_mean = (sum / cnt.max(1) as f64) as f32;
        w.stats.cliff_tiles = cliff;
        w.stats.summits = w.summits.len();
        w.stats.summit_reachable = w.summits.iter()
            .filter(|&&(x, y, _)| w.is_reachable(x, y)
                || [(1, 0), (-1, 0), (0, 1), (0, -1)].iter()
                    .any(|&(dx, dy)| w.is_reachable(x + dx, y + dy)))
            .count();
    }
    w.stats.sea_tiles = (-WORLD_HALF..WORLD_HALF)
        .flat_map(|ty| (-WORLD_HALF..WORLD_HALF)
            .map(move |tx| (tx, ty)))
        .filter(|&(tx, ty)| ty > coast[(tx + WORLD_HALF) as usize]
            && w.tile(tx, ty) == TK_WATER).count();
    }
    compute_water_dist(&mut w);
    w
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn authored(t: u8) -> bool {
    matches!(t, TK_ROAD | TK_PATH | TK_PLAZA)
}
// Rute authored (jalan/gang/plaza/dermaga/jalur gunung) tidak
// pernah lebih curam dari 1 level/tile: relaksasi Lipschitz
// memotong tebing jadi ramp + bahu tanah di tepi rute dibatasi
// 3 level supaya tidak ada dinding persis menempel jalan.
fn smooth_authored(w: &mut PcgWorld) {
    // Envelope Lipschitz dua arah di graf rute authored:
    // h1 = min_j(raw_j + jarak) memotong puncak, h2 =
    // max_j(raw_j - jarak) menimbun lembah; rata-rata keduanya
    // beda <=1 level antar tile authored bertetangga, pasti
    // konvergen (Dijkstra multi-source, biaya langkah 1).
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let n = (WORLD_TILES * WORLD_TILES) as usize;
    // bitset authored: 125 KB, bukan Vec<bool> 1 MB per panggilan
    let mut auth = vec![0u64; n.div_ceil(64)];
    let mut tiles: Vec<(i32, i32)> = Vec::new();
    for ty in -WORLD_HALF..WORLD_HALF {
        for tx in -WORLD_HALF..WORLD_HALF {
            if authored(w.tile(tx, ty)) && !is_sea(w.seed, tx, ty) {
                if let Some(i) = idx(tx, ty) {
                    auth[i / 64] |= 1u64 << (i % 64);
                }
                tiles.push((tx, ty));
            }
        }
    }
    let is_auth = |auth: &[u64], i: usize| auth[i / 64] >> (i % 64) & 1 == 1;
    let mut lo = vec![i32::MAX; n];
    let mut hi = vec![i32::MIN; n];
    let mut heap_lo = BinaryHeap::new();
    let mut heap_hi = BinaryHeap::new();
    for &(tx, ty) in &tiles {
        if let Some(i) = idx(tx, ty) {
            let lv = w.height[i] as i32;
            lo[i] = lv; hi[i] = lv;
            heap_lo.push(Reverse((lv, i)));
            heap_hi.push((lv, i));
        }
    }
    while let Some(Reverse((c, i))) = heap_lo.pop() {
        if lo[i] != c { continue; }
        let (x, y) = (i as i32 % WORLD_TILES - WORLD_HALF,
                      i as i32 / WORLD_TILES - WORLD_HALF);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            if let Some(ni) = idx(x + dx, y + dy) {
                if is_auth(&auth, ni) && c + 1 < lo[ni] {
                    lo[ni] = c + 1;
                    heap_lo.push(Reverse((c + 1, ni)));
                }
            }
        }
    }
    while let Some((c, i)) = heap_hi.pop() {
        if hi[i] != c { continue; }
        let (x, y) = (i as i32 % WORLD_TILES - WORLD_HALF,
                      i as i32 / WORLD_TILES - WORLD_HALF);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            if let Some(ni) = idx(x + dx, y + dy) {
                if is_auth(&auth, ni) && c - 1 > hi[ni] {
                    hi[ni] = c - 1;
                    heap_hi.push((c - 1, ni));
                }
            }
        }
    }
    for &(tx, ty) in &tiles {
        if let Some(i) = idx(tx, ty) {
            let lv = (lo[i] + hi[i]).div_euclid(2);
            w.height[i] = lv.clamp(-16, 40) as i16;
        }
    }
    // bahu tanah tepi rute dibatasi 3 level: tidak ada dinding
    // persis menempel jalan, tebing mulai sesudah bahu
    for &(tx, ty) in &tiles {
        let lv = w.height_level(tx, ty);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (tx + dx, ty + dy);
            if idx(nx, ny).is_some()
                && !matches!(w.tile(nx, ny), TK_WATER | TK_HOUSE
                    | TK_LANDMARK | TK_CAMPUS)
                && (w.height_level(nx, ny) - lv).abs() > 3 {
                w.set_height(nx, ny,
                    w.height_level(nx, ny).clamp(lv - 2, lv + 2));
            }
        }
    }
}

// Heightfield landform (gamedev-procedural-gen + level-design):
// bukit bergelombang + punggungan ridge timur + plateau +
// ngarai canyon + lembah sungai + teras sawah + lereng pantai
// ke laut + kubah pulau. Pad datar di hub/desa/bangunan/titik
// minat; rute diratakan smooth_authored. Child-seed sendiri:
// menambah elevasi tidak mengacak stream layout lama.

// Kerajaan Slime: satu wilayah deterministik di lahan kosong
// timur/utara, pusat sejajar chunk agar istana utuh dalam satu
// mesh. Tidak menimpa bangunan/desa/air; jalan masuk dihubungkan
// ke rute terdekat lalu validasi flood/repair biasa menjaga
// tidak soft-lock. Save lama hanya melihat dunia seed yang sama
// dengan wilayah baru; posisi tersimpan tidak diubah.
fn place_slime_kingdom(w: &mut PcgWorld, seed: u64) {
    let mut best: Option<(i64, i32, i32)> = None;
    for cy in (-432..=144).step_by(32) {
        for cx in (176..=432).step_by(32) {
            let (x, y) = (cx + 16, cy + 16);
            if y > sea_coast_y(seed, x) - 40 { continue; }
            if w.nodes.iter().any(|&(nx, ny, r)|
                (x - nx).pow(2) + (y - ny).pow(2)
                    <= (r + 34).pow(2)) { continue; }
            let mut bad = 0i64;
            let mut trees = 0i64;
            for dy in -15..=15 {
                for dx in -19..=19 {
                    match w.tile(x + dx, y + dy) {
                        TK_WATER | TK_HOUSE | TK_LANDMARK
                        | TK_CAMPUS | TK_FIELD | TK_WELL => bad += 100,
                        TK_ROAD | TK_PATH | TK_PLAZA => bad += 12,
                        TK_TREE => trees += 1,
                        TK_ROCK => bad += 2,
                        _ => {}
                    }
                }
            }
            if bad >= 100 { continue; }
            let hash = crate::hash2(x ^ seed as i32, y) % 997;
            let score = bad * 10 + trees * 3 + hash as i64
                - ((x * x + y * y) as f64).sqrt() as i64 / 4;
            if best.map_or(true, |(bs, _, _)| score < bs) {
                best = Some((score, x, y));
            }
        }
    }
    let Some((_, x, y)) = best else { return };
    // rute authored terdekat sebelum stempel kerajaan
    let (mut route, mut rd) = (None, i32::MAX);
    for sy in (y - 180..=y + 180).step_by(2) {
        for sx in (x - 180..=x + 180).step_by(2) {
            if matches!(w.tile(sx, sy), TK_ROAD | TK_PATH)
                && (sx - x).abs() > 20 {
                let d = (sx - x).pow(2) + (sy - y).pow(2);
                if d < rd { rd = d; route = Some((sx, sy)); }
            }
        }
    }
    w.interest.retain(|&(ix, iy, _)|
        (ix - x).abs() > 20 || (iy - y).abs() > 16);
    for dy in -11..=11 {
        for dx in -15..=15 {
            w.set(x + dx, y + dy, TK_PLAZA);
            if let Some(i) = idx(x + dx, y + dy) {
                w.biome[i] = BI_PADANG;
            }
        }
    }
    // kolam gel kiri/kanan (air = solid, tepi plaza aman)
    for dy in 2..=6 {
        for dx in (-12..=-7).chain(7..=12) {
            w.set(x + dx, y + dy, TK_WATER);
        }
    }
    // alas tahta batu utara
    for dy in -10..=-7 {
        for dx in -3..=3 { w.set(x + dx, y + dy, TK_ROCK); }
    }
    // pagar keliling, gerbang selatan terbuka lebar
    for dx in -15..=15 {
        w.set(x + dx, y - 11, TK_FENCE);
        if dx.abs() > 2 { w.set(x + dx, y + 11, TK_FENCE); }
    }
    for dy in -11..=11 {
        w.set(x - 15, y + dy, TK_FENCE);
        w.set(x + 15, y + dy, TK_FENCE);
    }
    for dy in 11..=19 {
        for dx in -2..=2 { w.set(x + dx, y + dy, TK_PATH); }
    }
    if let Some((sx, sy)) = route {
        let mut rng = SplitMix64::new(seed ^ 0x736c_696d_6521);
        walk_road(w, &mut rng, (x as f32, y as f32 + 19.0),
                  (sx as f32, sy as f32), 1.4, TK_PATH, 0.03);
        // gerbang tidak boleh tertutup stempel jalan
        for dx in -2..=2 { w.set(x + dx, y + 11, TK_PATH); }
    }
    w.interest.push((x, y, IP_SLIME_KINGDOM));
}
pub(crate) fn slime_kingdom(w: &PcgWorld) -> Option<(i32, i32)> {
    w.interest.iter().find(|&&(_, _, k)| k == IP_SLIME_KINGDOM)
        .map(|&(x, y, _)| (x, y))
}

fn build_height(w: &mut PcgWorld, seed: u64, coast: &[i32],
                node_near: &[bool]) {
    let broad = Noise::new(seed ^ 0x6865_6967_6874_31, 180.0);
    let hill = Noise::new(seed ^ 0x6865_6967_6874_32, 88.0);
    let detail = Noise::new(seed ^ 0x6865_6967_6874_33, 38.0);
    let ridge_n = Noise::new(seed ^ 0x6865_6967_6874_34, 125.0);
    let plateau_n = Noise::new(seed ^ 0x6865_6967_6874_35, 155.0);
    let canyon_n = Noise::new(seed ^ 0x6865_6967_6874_36, 95.0);
    let n = (WORLD_TILES * WORLD_TILES) as usize;
    let mut raw = vec![0.0f32; n];
    for ty in -WORLD_HALF..WORLD_HALF {
        for tx in -WORLD_HALF..WORLD_HALF {
            let i = ((ty + WORLD_HALF) * WORLD_TILES
                + tx + WORLD_HALF) as usize;
            let east01 = (tx + WORLD_HALF) as f32 / WORLD_TILES as f32;
            let east = east01.powf(1.6);
            let ridge_v = 1.0 - (2.0 * ridge_n.at(tx, ty) - 1.0).abs();
            let ridge = ridge_v * ridge_v;
            let mut h = 0.9 + broad.at(tx, ty) * 2.0
                + hill.at(tx, ty) * 1.3
                + (detail.at(tx, ty) - 0.5) * 0.5
                + east * 5.5
                + ridge * (1.5 + 8.5 * east01 * east01);
            h += match w.biome[i] {
                BI_PUNCAK => 3.5, BI_GUNUNG => 2.2, BI_PINUS => 1.2,
                BI_JATI => 0.4, BI_BUNGA => 0.2, BI_SAVANA => -0.3,
                _ => 0.0,
            };
            // plateau: dataran tinggi berteras lebar
            let pn = plateau_n.at(tx, ty);
            if pn > 0.60 {
                let band = (h / 1.8).round() * 1.8;
                h += (band - h) * smoothstep(0.60, 0.72, pn) * 0.75;
            }
            // ngarai: garis valley-noise diukir dalam di luar
            // permukiman/sawah (tebing dua sisi, dasar sempit)
            let coast = coast[(tx + WORLD_HALF) as usize];
            // BI_DESA/BI_KAMPUS baru ditetapkan sesudah height:
            // pengecualian ngarai memakai geometri node/hub
            // langsung (mask cakram r+24 + hub), bukan biome mati
            if w.biome[i] != BI_SAWAH && !node_near[i]
                && !crate::in_hub(tx, ty) && ty < coast - 14 {
                let d = (canyon_n.at(tx, ty) - 0.5) / 0.04;
                h -= (-d * d).exp() * (2.0 + 4.5 * east01);
            }
            // hub kampus di dataran landai
            let hub_d = ((tx * tx + ty * ty) as f32).sqrt();
            if hub_d < 170.0 {
                h = 1.8 + (h - 1.8) * smoothstep(85.0, 170.0, hub_d);
            }
            let t = w.tiles[i];
            if t == TK_WATER && ty > coast {
                // dasar laut menurun menjauhi pantai
                let depth = (ty - coast).max(0) as f32;
                h = -0.5 - depth.min(90.0) * 0.04;
            } else if t != TK_WATER && (0..14).contains(&(coast - ty)) {
                // lereng pantai pasir turun ke laut
                let cd = (coast - ty) as f32;
                let beach = 0.45 + cd * 0.10;
                h = beach + (h - beach) * smoothstep(6.0, 14.0, cd);
            }
            if t == TK_FIELD {
                h = (h / 0.9).round() * 0.9; // teras sawah
            }
            if t == TK_ROCK {
                h = h.max(2.4 + ridge * 3.0 + east * 3.0);
            }
            h = h.min(15.5); // puncak tertinggi ~15,5 m
            if tx.abs() >= WORLD_HALF - 2 || ty <= -WORLD_HALF + 1 {
                h = h.max(13.5); // dinding perbatasan gunung
            }
            if t == TK_WATER && ty <= coast {
                h -= 0.85; // dasar saluran sungai/danau/kolam
            }
            if authored(t) && ty > coast {
                h = 0.55; // dek dermaga di atas laut
            }
            raw[i] = h;
        }
    }
    // pad desa: plateau landai miring halus per node
    for &(nx, ny, r) in &w.nodes.clone() {
        let ci = ((ny + WORLD_HALF) * WORLD_TILES
            + nx + WORLD_HALF) as usize;
        let pad = raw[ci].clamp(1.0, 5.0);
        for ty in ny - r - 18..=ny + r + 18 {
            for tx in nx - r - 18..=nx + r + 18 {
                let Some(i) = idx(tx, ty) else { continue };
                if w.tiles[i] == TK_WATER { continue; }
                let d = (((tx - nx).pow(2) + (ty - ny).pow(2)) as f32)
                    .sqrt();
                let target = pad + (tx - nx) as f32 * 0.004
                    + (ty - ny) as f32 * 0.003;
                let f = 1.0 - smoothstep(r as f32 * 0.92,
                                         r as f32 + 16.0, d);
                raw[i] += (target - raw[i]) * f;
            }
        }
    }
    // pad bangunan + margin 2 m + ramp depan pintu
    for b in &w.buildings.clone() {
        let (cx, cy) = (b.x + b.w / 2, b.y + b.h / 2);
        let pad = idx(cx, cy).map_or(1.8, |i| raw[i]).clamp(0.7, 6.5);
        for ty in b.y - 2..b.y + b.h + 3 {
            for tx in b.x - 2..b.x + b.w + 2 {
                if let Some(i) = idx(tx, ty) {
                    if w.tiles[i] != TK_WATER { raw[i] = pad; }
                }
            }
        }
    }
    // pad titik minat
    for &(ix, iy, kind) in &w.interest.clone() {
        let pad = idx(ix, iy).map_or(1.8, |i| raw[i]);
        let (rx, ry) = if kind == IP_SLIME_KINGDOM {
            (18, 15)
        } else { (4, 4) };
        for dy in -ry..=ry {
            for dx in -rx..=rx {
                if let Some(i) = idx(ix + dx, iy + dy) {
                    raw[i] = if w.tiles[i] == TK_WATER {
                        pad - 0.85
                    } else { pad };
                }
            }
        }
    }
    // kubah pulau laut selatan: pantai landai -> bukit tengah
    for (ix, iy, ir) in sea_islands(seed) {
        for dy in -ir - 2..=ir + 2 {
            for dx in -ir - 6..=ir + 6 {
                let Some(i) = idx(ix + dx, iy + dy) else { continue };
                if w.tiles[i] == TK_WATER { continue; }
                let q = (dx as f32 / (ir + 4) as f32).powi(2)
                    + (dy as f32 / ir as f32).powi(2);
                raw[i] = 0.7 + (1.0 - q.min(1.0)) * 1.9;
                if w.tiles[i] == TK_ROCK { raw[i] = 2.7; }
            }
        }
    }
    for i in 0..n {
        w.height[i] = (raw[i] / HEIGHT_STEP).round()
            .clamp(-16.0, 40.0) as i16;
    }
    smooth_authored(w);
}

// Puncak bisa dinaiki: pilih maxima lokal tinggi, ukir jalur
// switchback Dijkstra berbiaya slope (jalur zigzag mengikuti
// kontur lebih murah daripada lurus menembus tebing), plaza
// + kuil kecil di puncak sebagai vista/POI (+ peti cache
// kecil sekali ambil seperti kuil lain, cap di poi_loot).
fn summit_trails(w: &mut PcgWorld, seed: u64) {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let mut cand: Vec<(i32, i32, i32)> = Vec::new();
    for ty in (-420..420).step_by(4) {
        for tx in (-420..420).step_by(4) {
            let lv = w.height_level(tx, ty);
            if lv < 15 { continue; } // >= 6,75 m
            if ty > sea_coast_y(seed, tx) - 20 { continue; }
            if tx * tx + ty * ty < 150 * 150 { continue; }
            if w.nodes.iter().any(|&(nx, ny, r)|
                (tx - nx).pow(2) + (ty - ny).pow(2) <= (r + 24).pow(2)) {
                continue;
            }
            if matches!(w.tile(tx, ty), TK_WATER | TK_HOUSE
                | TK_LANDMARK | TK_CAMPUS | TK_FIELD) { continue; }
            let local_max = (-20..=20).step_by(4).all(|dy| {
                (-20..=20).step_by(4).all(|dx|
                    w.height_level(tx + dx, ty + dy) <= lv + 1)
            });
            if local_max { cand.push((lv, tx, ty)); }
        }
    }
    cand.sort_by(|a, b| b.0.cmp(&a.0));
    let mut peaks: Vec<(i32, i32)> = Vec::new();
    for &(_, tx, ty) in &cand {
        if peaks.len() >= 8 { break; }
        if peaks.iter().all(|&(px, py)|
            (px - tx).pow(2) + (py - ty).pow(2) >= 140 * 140) {
            peaks.push((tx, ty));
        }
    }
    let n = (WORLD_TILES * WORLD_TILES) as usize;
    // scratch Dijkstra dialokasi sekali untuk semua puncak
    // (dulu cost+parent 8 MB dialokasi ulang per puncak);
    // hanya indeks tersentuh yang direset sesudah tiap puncak,
    // hasil identik karena nilai awal sama persis
    let mut cost = vec![i32::MAX; n];
    let mut parent = vec![-1i32; n];
    let mut touched: Vec<usize> = Vec::new();
    for (sx, sy) in peaks {
        // Dijkstra dari puncak ke rute authored terdekat
        let mut heap = BinaryHeap::new();
        let Some(start) = idx(sx, sy) else { continue };
        cost[start] = 0;
        touched.push(start);
        heap.push(Reverse((0i32, start)));
        let mut goal: Option<usize> = None;
        while let Some(Reverse((c, i))) = heap.pop() {
            if cost[i] != c { continue; }
            let (x, y) = (i as i32 % WORLD_TILES - WORLD_HALF,
                          i as i32 / WORLD_TILES - WORLD_HALF);
            if i != start && authored(w.tile(x, y))
                && (x - sx).pow(2) + (y - sy).pow(2) > 12 * 12 {
                goal = Some(i);
                break;
            }
            if (x - sx).abs() > 300 || (y - sy).abs() > 300 {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                let Some(ni) = idx(nx, ny) else { continue };
                let t = w.tile(nx, ny);
                if matches!(t, TK_WATER | TK_HOUSE | TK_LANDMARK
                    | TK_CAMPUS) { continue; }
                if crate::NPCS.contains(&(nx, ny)) { continue; }
                let slope = (w.height_level(nx, ny)
                    - w.height_level(x, y)).abs();
                let step = 10 + match t {
                    TK_ROAD | TK_PATH | TK_PLAZA => -8,
                    TK_ROCK => 6, TK_TREE => 35, TK_FIELD => 45,
                    TK_FENCE | TK_WELL => 60, _ => 0,
                } + if slope <= 1 { 0 }
                    else if slope == 2 { 18 }
                    else { 40 + (slope - 2) * (slope - 2) * 55 };
                if c + step < cost[ni] {
                    if cost[ni] == i32::MAX { touched.push(ni); }
                    cost[ni] = c + step;
                    parent[ni] = i as i32;
                    heap.push(Reverse((c + step, ni)));
                }
            }
        }
        let Some(mut cur) = goal else {
            for i in touched.drain(..) { cost[i] = i32::MAX; parent[i] = -1; }
            continue;
        };
        let mut route: Vec<(i32, i32)> = Vec::new();
        loop {
            route.push((cur as i32 % WORLD_TILES - WORLD_HALF,
                        cur as i32 / WORLD_TILES - WORLD_HALF));
            if cur == start { break; }
            let p = parent[cur];
            if p < 0 { break; }
            cur = p as usize;
        }
        route.reverse(); // puncak -> rute
        // plaza puncak + kuil vista
        let top_lv = w.height_level(sx, sy);
        for dy in -2..=2 {
            for dx in -2..=2 {
                let t = w.tile(sx + dx, sy + dy);
                if matches!(t, TK_GRASS | TK_ROCK | TK_TREE) {
                    w.set(sx + dx, sy + dy, TK_PLAZA);
                    w.set_height(sx + dx, sy + dy, top_lv);
                }
            }
        }
        if matches!(w.tile(sx, sy - 2),
            TK_GRASS | TK_ROCK | TK_TREE | TK_PLAZA) {
            w.set(sx, sy - 2, TK_ROCK);
            w.set_height(sx, sy - 2, top_lv + 1);
        }
        for &(tx, ty) in &route {
            if matches!(w.tile(tx, ty),
                TK_GRASS | TK_ROCK | TK_TREE | TK_FIELD
                | TK_FENCE | TK_WELL) {
                w.set(tx, ty, TK_PATH);
            }
        }
        // ramp jalur: beda level antar tile <=1 (switchback)
        for _ in 0..3 {
            for k in 1..route.len() {
                let (px, py) = route[k - 1];
                let (x, y) = route[k];
                let lv = w.height_level(x, y)
                    .clamp(w.height_level(px, py) - 1,
                           w.height_level(px, py) + 1);
                w.set_height(x, y, lv);
            }
            for k in (0..route.len().saturating_sub(1)).rev() {
                let (px, py) = route[k + 1];
                let (x, y) = route[k];
                let lv = w.height_level(x, y)
                    .clamp(w.height_level(px, py) - 1,
                           w.height_level(px, py) + 1);
                w.set_height(x, y, lv);
            }
        }
        w.stats.trail_tiles += route.len();
        w.summits.push((sx, sy, top_lv));
        if !w.interest.iter().any(|&(ix, iy, _)|
            (ix - sx).pow(2) + (iy - sy).pow(2) < 20 * 20) {
            w.interest.push((sx, sy, IP_KUIL));
        }
        for i in touched.drain(..) { cost[i] = i32::MAX; parent[i] = -1; }
    }
    smooth_authored(w);
    // pohon di tebing curam / menempel jalur gunung dibersihkan
    let mut clear = Vec::new();
    for ty in -WORLD_HALF + 1..WORLD_HALF - 1 {
        for tx in -WORLD_HALF + 1..WORLD_HALF - 1 {
            if w.tile(tx, ty) != TK_TREE { continue; }
            let lv = w.height_level(tx, ty);
            let steep = lv >= 30 || [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter().any(|&(dx, dy)|
                    (w.height_level(tx + dx, ty + dy) - lv).abs() >= 4);
            let touching = !crate::in_hub(tx, ty)
                && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter()
                    .any(|&(dx, dy)| authored(w.tile(tx + dx, ty + dy)));
            if steep || touching { clear.push((tx, ty)); }
        }
    }
    for (tx, ty) in clear { w.set(tx, ty, TK_GRASS); }
}

fn place_building(w: &mut PcgWorld, x: i32, y: i32, bw: i32, bh: i32,
                  kind: u8, variant: u8, force: bool) -> bool {
    // footprint tidak boleh menyentuh cincin batu perbatasan (2 m):
    // cincin distempel sesudah bangunan dan akan menimpa tile-nya,
    // menyisakan bangunan terdaftar dengan tile batu (invariant
    // tile<->bangunan di sweep) dan pintu yang tidak bisa dimasuki
    if x < -WORLD_HALF + 2 || y < -WORLD_HALF + 2
        || x + bw > WORLD_HALF - 2 || y + bh > WORLD_HALF - 2 {
        return false;
    }
    for ty in y..y + bh {
        for tx in x..x + bw {
            let cur = w.tile(tx, ty);
            let ok = if force {
                !matches!(cur, TK_HOUSE | TK_LANDMARK | TK_CAMPUS | TK_ROCK)
                    // landmark paksa tetap tidak di air/jalan utama
                    && !(kind == TK_LANDMARK
                         && matches!(cur, TK_WATER | TK_ROAD))
            } else {
                cur == TK_GRASS // rumah tidak berdiri di sawah
            };
            if !ok { return false; }
        }
    }
    // pintu tidak boleh menghadap landmark/kampus (tidak bisa
    // dirobohkan saat repair), dan footprint tidak boleh menutup
    // tile selatan pintu landmark/kampus/bangunan lain bila yang
    // ditempatkan landmark/kampus; rumah-vs-rumah ditangani repair
    // validasi (robohkan tetangga). Tanpa ini rumah yang menempel
    // utara masjid pintunya masuk tile masjid = tidak bisa dimasuki.
    if matches!(w.tile(x + bw / 2, y + bh),
                TK_LANDMARK | TK_CAMPUS | TK_WATER) {
        return false;
    }
    if w.buildings.iter().any(|b| {
        (b.kind != TK_HOUSE || kind != TK_HOUSE) && {
            let (sx, sy) = door_south(b);
            (x..x + bw).contains(&sx) && (y..y + bh).contains(&sy)
        }
    }) {
        return false;
    }
    // jangan menempel rapat bangunan lain: celah napas 2 m
    if !force && (y - 2..y + bh + 2).any(|ty| (x - 2..x + bw + 2).any(|tx| {
        matches!(w.tile(tx, ty), TK_HOUSE | TK_LANDMARK | TK_CAMPUS)
    })) {
        return false;
    }
    for ty in y..y + bh {
        for tx in x..x + bw { w.set(tx, ty, kind); }
    }
    let (variant, wall_h, roof_h) = building_style(x, y, kind, variant);
    w.buildings.push(Building { x, y, w: bw, h: bh, kind, variant,
                                wall_h, roof_h });
    true
}

fn stamp_hub(w: &mut PcgWorld) {
    // rumah node bisa menjorok ke lahan kampus: robohkan yang
    // beririsan sebelum lahan dibersihkan, kalau tidak footprint-nya
    // tertimpa plaza/jalan (invariant tile<->bangunan rusak)
    let removed: Vec<Building> = w.buildings.iter().copied()
        .filter(|b| b.x < 95 && b.x + b.w > -91
            && b.y < 61 && b.y + b.h > -73).collect();
    for b in &removed {
        for ty in b.y..b.y + b.h {
            for tx in b.x..b.x + b.w { w.set(tx, ty, TK_GRASS); }
        }
    }
    w.buildings.retain(|b| !removed.contains(b));
    // lahan kampus ~180x128 m: pelataran + jalan silang,
    // gedung utama 28x16 m, masjid kampus 20x14 m, kolam
    // pancing tenggara ~36x18 m, spine tepi selatan (y~50).
    for ty in -70..=58 {
        for tx in -88..=92 {
            // konektor desa yang menyeberangi lahan kampus tetap
            // menyambung ke spine, tidak terputus clearing hub
            if w.tile(tx, ty) != TK_PATH { w.set(tx, ty, TK_GRASS); }
            if let Some(i) = idx(tx, ty) { w.biome[i] = 0; }
        }
    }
    // pelataran utama + jalan setapak penghubung gedung
    for ty in -21..=34 {
        for tx in -80..=80 {
            if (-21..=-18).contains(&ty) || (9..=12).contains(&ty)
                || (-2..=2).contains(&tx) || (-29..=-26).contains(&tx)
                || (26..=29).contains(&tx) || (31..=34).contains(&ty) {
                w.set(tx, ty, TK_PLAZA);
            }
        }
    }
    // spine jalan utama lewat tepi selatan kampus (lebar 4 m,
    // sama kelas spine di luar hub)
    for ty in 48..=51 {
        for tx in -88..=92 { w.set(tx, ty, TK_ROAD); }
    }
    // spine asli yang melengkung di selatan hub dihapus di lebar
    // lahan kampus: satu jalan lurus tepi selatan, bukan dua
    // aspal paralel dengan pulau rumput di antaranya
    for ty in 52..=78 {
        for tx in -88..=92 {
            if w.tile(tx, ty) == TK_ROAD { w.set(tx, ty, TK_GRASS); }
        }
    }
    for ty in 31..=51 { // gerbang kampus: jalan masuk 3 m
        for tx in -1..=1 { w.set(tx, ty, TK_PLAZA); }
    }
    // gedung kampus: 3 utama menghadap pelataran + tambahan
    for (i, &(hx, hy)) in crate::HOUSES.iter().enumerate() {
        place_building(w, hx, hy, 28, 16, TK_CAMPUS, i as u8, true);
    }
    place_building(w, -78, -8, 22, 13, TK_CAMPUS, 1, true);
    place_building(w, 56, -8, 22, 13, TK_CAMPUS, 2, true);
    place_building(w, -72, 16, 20, 12, TK_CAMPUS, 0, true);
    place_building(w, 48, 12, 20, 14, TK_LANDMARK, 0, true); // masjid kampus
    // kolam pancing tenggara hub (Ibu Sari: "kolam di tenggara")
    for ty in 28..=46 {
        for tx in 28..=68 {
            let (dx, dy) = ((tx - 48) as f32 / 18.0, (ty - 37) as f32 / 9.0);
            if dx * dx + dy * dy <= 1.0 { w.set(tx, ty, TK_WATER); }
        }
    }
    // pohon hias kampus + sumur + pagar celah jalan
    for &(tx, ty) in &[(20, -24), (76, -24), (-84, 20), (82, -5),
                       (-84, -24), (75, 30), (-60, 35), (23, 23),
                       (-15, 16), (15, 16), (-45, 16), (45, 16),
                       (-15, -9), (15, -9), (-53, -9), (53, -9)] {
        if w.tile(tx, ty) == TK_GRASS { w.set(tx, ty, TK_TREE); }
    }
    w.set(18, 18, TK_WELL);
    for &fy in &[-4i32, 21] {
        for tx in -48..=48 {
            if w.tile(tx, fy) == TK_GRASS
                && crate::hash2(tx, fy) % 5 != 0
                && !crate::NPCS.contains(&(tx, fy)) {
                w.set(tx, fy, TK_FENCE);
            }
        }
    }
    // NPC tile bebas padat lewat solid(); pastikan tanahnya plaza
    for &(nx, ny) in crate::NPCS.iter() { w.set(nx, ny, TK_PLAZA); }
    w.set(crate::SPAWN_TILE.0, crate::SPAWN_TILE.1, TK_PLAZA);
    w.set(crate::SPAWN_TILE.0 - 1, crate::SPAWN_TILE.1, TK_PLAZA);
}

fn walkable(w: &PcgWorld, tx: i32, ty: i32) -> bool {
    // batu = terrain puncak/lereng: bisa diinjak bila slope
    // tetangga mengizinkan (flood cek beda level), bukan solid.
    // Dunia besar: batas bbox 1:1, bukan grid legacy +-500
    // (fast travel/POI/exit node jauh dulu jatuh ke spawn).
    (if w.big {
        (MAP1_X_MIN..MAP1_X_MAX).contains(&tx)
            && (MAP1_Y_MIN..MAP1_Y_MAX).contains(&ty)
    } else { idx(tx, ty).is_some() })
        && !matches!(w.tile(tx, ty),
            TK_WATER | TK_TREE | TK_HOUSE | TK_LANDMARK | TK_CAMPUS
            | TK_FENCE | TK_WELL)
        && !crate::NPCS.contains(&(tx, ty))
}

fn flood(w: &PcgWorld, from: (i32, i32)) -> Vec<bool> {
    // tanpa salinan grid walkable kedua (4 MB): cek tile langsung;
    // stack berisi indeks tile, bukan pasangan koordinat
    let mut seen = vec![false; w.tiles.len()];
    let mut stack: Vec<i32> = Vec::new();
    if let Some(i) = idx(from.0, from.1) {
        seen[i] = true;
        stack.push(i as i32);
    }
    while let Some(i) = stack.pop() {
        let (x, y) = (i % WORLD_TILES - WORLD_HALF,
                      i / WORLD_TILES - WORLD_HALF);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if let Some(ni) = idx(nx, ny) {
                if !seen[ni] && walkable(w, nx, ny)
                    && (w.height_level(nx, ny)
                        - w.height_level(x, y)).abs()
                        <= WALK_STEP_LEVELS {
                    seen[ni] = true;
                    stack.push(ni as i32);
                }
            }
        }
    }
    seen
}

fn ring_reachable(w: &PcgWorld, seen: &[bool], nx: i32, ny: i32) -> bool {
    // radius 11: masjid besar 20x14 di pusat node menutup
    // cincin radius 6 seluruhnya (pintu selatan di dy=7)
    (-11..=11).any(|dy| (-11..=11).any(|dx| {
        let (x, y) = (nx + dx, ny + dy);
        walkable(w, x, y) && idx(x, y).map_or(false, |i| seen[i])
    }))
}

fn door_south(b: &Building) -> (i32, i32) {
    (door_tile(b).0, b.y + b.h) // tile tepat di selatan pintu
}
fn door_enterable(w: &PcgWorld, seen: &[bool], b: &Building) -> bool {
    let (x, y) = door_south(b);
    walkable(w, x, y) && idx(x, y).map_or(false, |i| seen[i])
}
// robohkan rumah utuh: footprint jadi rumput + hapus dari daftar
// (toko/penghuni/quest diturunkan dari daftar sesudah generate)
fn demolish(w: &mut PcgWorld, b: &Building) {
    for ty in b.y..b.y + b.h {
        for tx in b.x..b.x + b.w {
            if w.tile(tx, ty) == TK_HOUSE { w.set(tx, ty, TK_GRASS); }
        }
    }
    w.buildings.retain(|x| x != b);
}

// ukir gang dari tile keluar yang terkantong ke tile terjangkau
// terdekat: Dijkstra menembus tile non-bangunan (pohon/air/pagar/
// batu jadi gang/jembatan). Kantong yang terkepung cincin rumah
// tidak bisa ditembus BFS biasa, jadi menembus rumah tetangga
// berbiaya tinggi dan rumah yang tertembus dirobohkan dari daftar
// bangunan (toko/penghuni/quest diturunkan dari daftar sesudah
// generate, jadi tidak ada referensi basi). Bangunan sendiri dan
// landmark/kampus tidak pernah ditembus.
fn carve_to_seen(w: &mut PcgWorld, seen: &[bool], from: (i32, i32),
                 own: Option<&Building>) {
    use std::cmp::Reverse;
    use std::collections::{BinaryHeap, HashMap};
    // Dijkstra lokal: peta hash hanya untuk tile yang dijelajahi,
    // bukan array parent+cost 4M tile (32 MB) per ukiran
    let mut parent: HashMap<usize, usize> = HashMap::new();
    let mut cost: HashMap<usize, i32> = HashMap::new();
    let mut heap = BinaryHeap::new();
    let Some(start) = idx(from.0, from.1) else { return };
    parent.insert(start, start);
    cost.insert(start, 0);
    heap.push(Reverse((0i32, start)));
    let mut goal: Option<usize> = None;
    while let Some(Reverse((c, i))) = heap.pop() {
        if cost.get(&i) != Some(&c) { continue; }
        if seen[i] { goal = Some(i); break; }
        let (x, y) = (i as i32 % WORLD_TILES - WORLD_HALF,
                      i as i32 / WORLD_TILES - WORLD_HALF);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            let Some(ni) = idx(nx, ny) else { continue };
            if own.map_or(false, |o| (o.x..o.x + o.w).contains(&nx)
                && (o.y..o.y + o.h).contains(&ny)) { continue; }
            let slope = (w.height_level(nx, ny)
                - w.height_level(x, y)).abs();
            let step = match w.tile(nx, ny) {
                TK_LANDMARK | TK_CAMPUS => continue,
                TK_HOUSE => 100, // robohkan rumah tetangga: jalan terakhir
                _ if crate::NPCS.contains(&(nx, ny)) => continue,
                // ukiran repair mengikuti rute/rumput, menghindari
                // sawah/pohon/air/batu (gang tidak memotong petak)
                TK_ROAD | TK_PATH | TK_PLAZA => 1,
                TK_GRASS => 2,
                TK_FIELD => 6,
                TK_TREE => 9,
                TK_WATER => 16,
                TK_ROCK => 10,
                _ => 4,
            } + if slope > WALK_STEP_LEVELS {
                (slope - WALK_STEP_LEVELS) * 14
            } else { 0 };
            if c + step < cost.get(&ni).copied().unwrap_or(i32::MAX) {
                cost.insert(ni, c + step);
                parent.insert(ni, i);
                heap.push(Reverse((c + step, ni)));
            }
        }
    }
    let Some(mut cur) = goal else { return };
    let mut route = Vec::new();
    loop {
        route.push(cur);
        if cur == start { break; }
        cur = parent.get(&cur).copied().unwrap_or(start);
    }
    for &i in &route {
        let (tx, ty) = (i as i32 % WORLD_TILES - WORLD_HALF,
                        i as i32 / WORLD_TILES - WORLD_HALF);
        let own_tile = own.map_or(false, |o|
            (o.x..o.x + o.w).contains(&tx)
            && (o.y..o.y + o.h).contains(&ty));
        if !own_tile && !matches!(w.tile(tx, ty),
            TK_ROAD | TK_PATH | TK_PLAZA | TK_LANDMARK | TK_CAMPUS) {
            w.set(tx, ty, TK_PATH);
        }
    }
    // rumah yang tile-nya tertembus gang dirobohkan UTUH: seluruh
    // footprint dibersihkan (rute jadi gang, sisanya rumput), bukan
    // hanya tile rute -- sisa footprint yang tertinggal menggambar
    // rumput tapi tetap menghalangi gerak/proyektil (dinding tak
    // terlihat). Invariant tile<->bangunan dibuktikan sweep.
    // ratakan elevasi rute ukiran: beda level antar tile rute
    // <=1 (ramp tanah), supaya flood slope benar-benar lewat
    {
        let mut pts: Vec<(i32, i32)> = route.iter()
            .map(|&i| (i as i32 % WORLD_TILES - WORLD_HALF,
                       i as i32 / WORLD_TILES - WORLD_HALF)).collect();
        pts.reverse(); // dari tile terkantong ke tile terjangkau
        // kedua ujung dijangkar: tile goal yang sudah terjangkau
        // tidak boleh berubah tinggi (ramp lama menaikkannya jadi
        // tebing dari tetangga terjangkau = rute putus sendiri).
        // Interior di-clamp ke envelope Lipschitz kedua ujung,
        // lalu pass tetangga merapikan beda <=1.
        if pts.len() > 2 {
            let (sx, sy) = pts[0];
            let (gx, gy) = pts[pts.len() - 1];
            let (slv, glv) = (w.height_level(sx, sy),
                              w.height_level(gx, gy));
            let n = pts.len() as i32;
            for k in 1..pts.len() - 1 {
                let (x, y) = pts[k];
                if w.tile(x, y) == TK_WATER { continue; }
                let lo = (slv - k as i32).max(glv - (n - 1 - k as i32));
                let hi = (slv + k as i32).min(glv + (n - 1 - k as i32));
                // rute lebih pendek dari beda tinggi ujung:
                // envelope kosong -> ramp lurus kedua ujung
                let lv = if lo <= hi {
                    w.height_level(x, y).clamp(lo, hi)
                } else {
                    slv + (glv - slv) * k as i32 / (n - 1)
                };
                w.set_height(x, y, lv);
            }
            for _ in 0..3 {
                for k in 1..pts.len() - 1 {
                    let (px, py) = pts[k - 1];
                    let (x, y) = pts[k];
                    let lv = w.height_level(x, y).clamp(
                        w.height_level(px, py) - 1,
                        w.height_level(px, py) + 1);
                    if w.tile(x, y) != TK_WATER {
                        w.set_height(x, y, lv);
                    }
                }
                for k in (1..pts.len() - 1).rev() {
                    let (px, py) = pts[k + 1];
                    let (x, y) = pts[k];
                    let lv = w.height_level(x, y).clamp(
                        w.height_level(px, py) - 1,
                        w.height_level(px, py) + 1);
                    if w.tile(x, y) != TK_WATER {
                        w.set_height(x, y, lv);
                    }
                }
            }
        }
    }
    let route_tiles: std::collections::HashSet<(i32, i32)> = route.iter()
        .map(|&i| (i as i32 % WORLD_TILES - WORLD_HALF,
                   i as i32 / WORLD_TILES - WORLD_HALF)).collect();
    let demolished: Vec<Building> = w.buildings.iter().copied()
        .filter(|b| b.kind == TK_HOUSE && (b.y..b.y + b.h).any(|ty|
            (b.x..b.x + b.w).any(|tx| route_tiles.contains(&(tx, ty)))))
        .collect();
    for b in &demolished {
        for ty in b.y..b.y + b.h {
            for tx in b.x..b.x + b.w {
                if w.tile(tx, ty) == TK_HOUSE
                    && !route_tiles.contains(&(tx, ty)) {
                    w.set(tx, ty, TK_GRASS);
                }
            }
        }
    }
    w.buildings.retain(|b| !demolished.contains(b));
}

// ---- akses global per-thread: query tile lama (solid/is_water/...)
// membaca grid ini tanpa mengoper referensi ke semua call site.
// Thread-local: tes paralel tiap thread punya dunianya sendiri.
// Isinya Arc (Fase 3) supaya worker chunk bisa ikut membaca.
thread_local! {
    static WORLD: RefCell<Option<Arc<PcgWorld>>> = const { RefCell::new(None) };
}


// ---- Fase 2 bake OSM/DEM (src/map1_data.rs) ----
fn b64_decode(s:&str)->Vec<u8>{
    let mut out=Vec::with_capacity(s.len()*3/4);
    let mut acc=0u32; let mut nbits=0;
    for c in s.bytes() {
        let v=match c { b'A'..=b'Z'=>(c-b'A') as u32,
            b'a'..=b'z'=>(c-b'a'+26) as u32,
            b'0'..=b'9'=>(c-b'0'+52) as u32,
            b'+'=>62, b'/'=>63, _=>continue };
        acc=(acc<<6)|v; nbits+=6;
        if nbits>=8 { nbits-=8; out.push((acc>>nbits) as u8); }
    }
    out
}
fn read_varint(data:&[u8],i:&mut usize)->u64{
    let (mut v,mut sh)=(0u64,0);
    loop { let b=data[*i]; *i+=1;
        v|=((b&0x7f) as u64)<<sh; sh+=7;
        if b<0x80 { return v; } }
}
fn lz_decode(data:&[u8])->Vec<u8>{
    let mut out=Vec::new(); let mut i=0;
    while i<data.len() {
        let tok=read_varint(data,&mut i);
        if tok%2==0 {
            let len=(tok/2) as usize;
            out.extend_from_slice(&data[i..i+len]); i+=len;
        } else {
            let len=(tok/2) as usize+4;
            let off=read_varint(data,&mut i) as usize;
            let start=out.len()-off;
            for k in 0..len { let b=out[start+k]; out.push(b); }
        }
    }
    out
}
fn baked_height_grid()->&'static [i16]{
    static G:std::sync::OnceLock<Vec<i16>>=std::sync::OnceLock::new();
    G.get_or_init(||{
        let raw=lz_decode(&b64_decode(crate::map1_data::MAP1_HEIGHT_B64));
        let (mut out,mut i,mut prev)=(Vec::new(),0usize,0i64);
        while i<raw.len() {
            let z=read_varint(&raw,&mut i) as i64;
            let d=if z%2==0 { z/2 } else { -(z+1)/2 };
            prev+=d; out.push(prev as i16);
        }
        out
    })
}
fn baked_class_grid()->&'static [u8]{
    static G:std::sync::OnceLock<Vec<u8>>=std::sync::OnceLock::new();
    G.get_or_init(||{
        let raw=lz_decode(&b64_decode(crate::map1_data::MAP1_CLASS_B64));
        let mut out=vec![0u8;6000*4500]; let (mut i,mut pos)=(0usize,0usize);
        while i<raw.len() {
            let run=read_varint(&raw,&mut i) as usize;
            let c=raw[i]; i+=1;
            for v in &mut out[pos..pos+run] { *v=c; }
            pos+=run;
        }
        out
    })
}
/// Kelas bake 2 m: 0 kosong 1 trunk 2 jalan 3 gang 4 air.
pub(crate) fn baked_class(x:i32,y:i32)->u8{
    if !(MAP1_X_MIN..MAP1_X_MAX).contains(&x)
        || !(MAP1_Y_MIN..MAP1_Y_MAX).contains(&y) { return 0; }
    baked_class_grid()[((y-MAP1_Y_MIN)/2) as usize*6000
        +((x-MAP1_X_MIN)/2) as usize]
}
/// Level tinggi DEM bilinear grid 16 m (level 0,45 m).
pub(crate) fn baked_height_level(x:i32,y:i32)->i32{
    let g=baked_height_grid();
    let fx=((x-MAP1_X_MIN) as f32/16.0).clamp(0.0,749.0);
    let fy=((y-MAP1_Y_MIN) as f32/16.0).clamp(0.0,561.0);
    let (x0,y0)=(fx.floor() as usize,fy.floor() as usize);
    let (tx,ty)=(fx-x0 as f32,fy-y0 as f32);
    let at=|dx:usize,dy:usize| g[(y0+dy)*751+x0+dx] as f32;
    let v=at(0,0)*(1.0-tx)*(1.0-ty)+at(1,0)*tx*(1.0-ty)
        +at(0,1)*(1.0-tx)*ty+at(1,1)*tx*ty;
    v.round() as i32
}
fn baked_buildings()->Vec<Building>{
    let raw=b64_decode(crate::map1_data::MAP1_BUILDINGS_B64);
    raw.chunks_exact(7).map(|c|{
        let x=MAP1_X_MIN+u16::from_le_bytes([c[0],c[1]]) as i32;
        let y=MAP1_Y_MIN+u16::from_le_bytes([c[2],c[3]]) as i32;
        let (variant,wall_h,roof_h)=building_style(x,y,c[6],0);
        Building{x,y,w:c[4] as i32,h:c[5] as i32,kind:c[6],
                 variant,wall_h,roof_h}
    }).collect()
}
pub(crate) fn building_sector_id(x:i32,y:i32)->i32{
    ((y-MAP1_Y_MIN).div_euclid(SECTOR))*47
        +(x-MAP1_X_MIN).div_euclid(SECTOR)
}
/// Slice bangunan satu sector (daftar big terurut sector).
pub(crate) fn buildings_sector<'a>(all:&'a [Building],
                                  key:(i32,i32))->&'a [Building]{
    let id=key.1*47+key.0;
    let lo=all.partition_point(|b| building_sector_id(b.x,b.y)<id);
    let hi=all.partition_point(|b| building_sector_id(b.x,b.y)<=id);
    &all[lo..hi]
}
impl PcgWorld {
    /// Bangunan sekitar titik tanpa clone Vec (index sector;
    /// legacy = semua). Radius 256 m di Limboto padat =
    /// ribuan bangunan: clone per frame = hotspot CPU.
    /// f return false = berhenti awal.
    pub(crate) fn buildings_near(&self,x:i32,y:i32,r:i32)
        ->Vec<Building>{
        let mut out=Vec::new();
        self.buildings_near_each(x,y,r,|b|{out.push(b.clone());true});
        out
    }
    pub(crate) fn buildings_near_each(&self,x:i32,y:i32,r:i32,
            mut f:impl FnMut(&Building)->bool){
        if !self.big {
            for b in &self.buildings { if !f(b) { return; } }
            return;
        }
        let (sx0,sy0)=sector_key(x-r,y-r);
        let (sx1,sy1)=sector_key(x+r,y+r);
        for sy in sy0..=sy1 { for sx in sx0..=sx1 {
            for b in buildings_sector(&self.buildings,(sx,sy)) {
                if !f(b) { return; }
            }
        }}
    }
}

// ---- Fase 1 peta 1:1: sector streaming analitik ----
// shortcut: geometri awal dari penanda/bbox Fase 0 + jalan utama
// aproksimasi; bake OSM/DEM per sector adalah Fase 2.
// Fase 3: dermaga pantai selatan (fast-travel kedua di danau).
// Titik di darat timur garis pantai bake (air berakhir x~594
// pada y=2500); pier authored menjorok ke barat ke air.
pub(crate) const SOUTH_DOCK: (i32,i32) = (660,2500);
// Fase 5: dermaga Pentadio Barat di pantai timur danau
// (air bake berakhir x~618 pada y=203; pier authored
// menjorok ke barat, plaza layanan di darat timur).
pub(crate) const PENTADIO_DOCK: (i32,i32) = (640,198);
pub(crate) const MAP1_NODES: [(i32,i32,i32); 9] = [
    (-2626,-1072,340), // Limboto
    (-2295,-648,240),  // Kayubulan
    (1002,-181,300),   // Pentadio Barat
    (3240,1252,300),   // Telaga Biru (kantor camat)
    (1750,-1550,240),  // koridor Telaga utara
    (-3600,-2350,220), // barat laut
    (3600,-2400,220),  // timur laut
    (-5200,650,220),   // barat danau
    (660,2500,120),    // Dermaga Selatan (Fase 3)
];
// Fase 6 koridor Jl. Kyai Hj. Saleh Kadir: poliline titik
// jalan bake OSM nyata Pentadio Barat -> utara -> trunk
// timur -> Telaga (audit BFS kelas jalan bake: tersambung
// ~3,85 km, trunk ~880 m, tanpa penyeberangan sungai di
// rute terpendek). Ruas terakhir (1732,-2003)->pusat node
// Telaga adalah jalan masuk plaza authored karena pusat
// node 223 m dari jalan bake terdekat. Dipakai grading,
// sawah sisi jalan + zonasi monster; geometri jalan bake.
pub(crate) const FASE6_CORRIDOR: [(i32,i32); 9] = [
    (1002,-181),(1068,-615),(1130,-1053),(1170,-1513),
    (1218,-2215),(1388,-2393),(1636,-2141),(1732,-2003),
    (1750,-1550),
];
// panjang ruas + kumulatif + total poliline (konstanta:
// fase6_corridor_pos dipanggil per tile sector koridor,
// jangan hitung ulang sqrt total tiap panggilan)
const FASE6_SEG_LEN: [f32; 8] = [438.98975,442.36636,
    461.73586,703.6391,246.13818,353.5647,168.1071,453.35748];
const FASE6_SEG_ACC: [f32; 8] = [0.0,438.98975,881.3561,
    1343.0919,2046.731,2292.8693,2646.4338,2814.541];
const FASE6_TOTAL: f32 = 3267.8984;
// jarak + fraksi panjang koridor (0 Pentadio, 1 Telaga).
// Jarak kuadrat per ruas, sqrt sekali di akhir; ruas yang
// bbox-nya sudah lebih jauh dari terbaik dilewati (hasil
// sama persis: batas bawah bbox >= terbaik tidak menang).
pub(crate) fn fase6_corridor_pos(x:i32,y:i32)->(f32,f32){
    let (fx,fy)=(x as f32,y as f32);
    let (mut best2,mut frac)=(1e18f32,0.0f32);
    for i in 0..8 {
        let (a,b)=(FASE6_CORRIDOR[i],FASE6_CORRIDOR[i+1]);
        let (ax,ay)=(a.0 as f32,a.1 as f32);
        let (vx,vy)=((b.0-a.0) as f32,(b.1-a.1) as f32);
        // jarak bbox ruas sebagai batas bawah jarak ruas
        let bx=(ax.min(ax+vx)-fx).max(fx-ax.max(ax+vx)).max(0.0);
        let by=(ay.min(ay+vy)-fy).max(fy-ay.max(ay+vy)).max(0.0);
        if bx*bx+by*by>=best2 { continue; }
        let t=(((fx-ax)*vx+(fy-ay)*vy)/(vx*vx+vy*vy))
            .clamp(0.0,1.0);
        let (dx,dy)=(fx-ax-vx*t,fy-ay-vy*t);
        let d2=dx*dx+dy*dy;
        if d2<best2 {
            best2=d2;
            frac=(FASE6_SEG_ACC[i]+FASE6_SEG_LEN[i]*t)/FASE6_TOTAL;
        }
    }
    (best2.sqrt(),frac)
}
// Profil tinggi jalan koridor: DEM bake di sepanjang
// poliline, dihaluskan rata-rata +-60 m, lalu dibatasi
// kemiringan 0,4 level/m dari kedua plaza (level 12,
// datar 48 m di ujung) supaya rute jalan kaki slope
// <=WALK_STEP dan jalan mengikuti terrain nyata
// (level ~31 Pentadio -> ~152 trunk -> ~104 Telaga),
// bukan parit datar level 12 di terrain 15-70 m.
// Sampel tiap 4 m, dihitung sekali.
fn fase6_road_profile()->&'static [f32]{
    static P:std::sync::OnceLock<Vec<f32>>=
        std::sync::OnceLock::new();
    P.get_or_init(||{
        let n=(FASE6_TOTAL/4.0).ceil() as usize+1;
        let mut dem=vec![0.0f32;n];
        for (i,v) in dem.iter_mut().enumerate() {
            let s=(i as f32*4.0).min(FASE6_TOTAL);
            let seg=FASE6_SEG_ACC.iter().rposition(|&a| a<=s)
                .unwrap_or(0).min(7);
            let t=((s-FASE6_SEG_ACC[seg])/FASE6_SEG_LEN[seg])
                .clamp(0.0,1.0);
            let (a,b)=(FASE6_CORRIDOR[seg],FASE6_CORRIDOR[seg+1]);
            let x=(a.0 as f32+(b.0-a.0) as f32*t).round() as i32;
            let y=(a.1 as f32+(b.1-a.1) as f32*t).round() as i32;
            *v=baked_height_level(x,y) as f32;
        }
        // haluskan +-15 sampel (60 m); ujung plaza datar 12
        let mut sm=vec![0.0f32;n];
        for i in 0..n {
            let (lo,hi)=(i.saturating_sub(15),(i+15).min(n-1));
            sm[i]=dem[lo..=hi].iter().sum::<f32>()
                /(hi-lo+1) as f32;
            if i<12 || i+12>=n { sm[i]=12.0; }
        }
        // batasi kemiringan 1,6 level/sampel (0,4/m) dari
        // kedua ujung; min dua arah tetap Lipschitz sama
        let (mut fwd,mut bwd)=(sm.clone(),sm);
        fwd[0]=12.0;
        for i in 1..n {
            fwd[i]=fwd[i].clamp(fwd[i-1]-1.6,fwd[i-1]+1.6);
        }
        bwd[n-1]=12.0;
        for i in (0..n-1).rev() {
            bwd[i]=bwd[i].clamp(bwd[i+1]-1.6,bwd[i+1]+1.6);
        }
        (0..n).map(|i| fwd[i].min(bwd[i])).collect()
    })
}
pub(crate) fn fase6_road_level(frac:f32)->f32{
    let p=fase6_road_profile();
    let s=(frac.clamp(0.0,1.0)*FASE6_TOTAL/4.0)
        .min((p.len()-1) as f32);
    let i=s.floor() as usize;
    let t=s-i as f32;
    p[i]+(p[(i+1).min(p.len()-1)]-p[i])*t
}
// Grading koridor relatif profil jalan: tinggi DEM tile
// dijepit kerucut taper 1,5 level/m menjauhi jalan
// (penuh di d<=7 m), jadi beda tepi <=2 level/tile dan
// jauh dari jalan terrain DEM utuh tanpa cincin tebing.
// shortcut: kerucut lurus, bukan smoothstep; naikkan
// lebar taper bila HP menilai talud terlalu curam.
pub(crate) fn fase6_grade(d:f32,frac:f32,dem:i32)->i32{
    let road=fase6_road_level(frac);
    // apron plaza ujung koridor: cone mulai 24 m dari
    // jalan di plaza Pentadio/Telaga (Balai/warung/
    // crowd di tanah datar), menyempit ke 7 m dalam
    // 240 m pertama/terakhir koridor
    let s_end=frac.min(1.0-frac)*FASE6_TOTAL;
    let apron=17.0*(1.0-s_end/240.0).clamp(0.0,1.0);
    let cone=1.5*(d-7.0-apron).max(0.0);
    let h=(dem as f32).clamp(road-cone,road+cone);
    // talud taper (d>9) diteras kelipatan 2 level:
    // undakan <=WALK_STEP, permukaan atas bisa digabung
    // greedy meshing per strip kontur (vertex budget);
    // bahu jalan d<=9 tetap halus mengikuti profil
    if d>9.0 && h!=dem as f32 {
        ((h/2.0).round()*2.0) as i32
    } else {
        h.round() as i32
    }
}
// zona monster koridor: 0 selatan, 1 tengah sawah,
// 2 utara Telaga; None di luar pita 90 m koridor.
pub(crate) fn fase6_corridor_zone(x:i32,y:i32)->Option<u8>{
    let (d,f)=fase6_corridor_pos(x,y);
    if d>90.0 { None }
    else if f<0.40 { Some(0) }
    else if f<0.75 { Some(1) }
    else { Some(2) }
}
fn sector_idx(tx:i32,ty:i32)->usize{
    let x=(tx-MAP1_X_MIN).rem_euclid(SECTOR) as usize;
    let y=(ty-MAP1_Y_MIN).rem_euclid(SECTOR) as usize;
    y*SECTOR as usize+x
}
fn seg_dist(px:f32,py:f32,a:(f32,f32),b:(f32,f32))->f32{
    let (vx,vy)=(b.0-a.0,b.1-a.1);
    let t=(((px-a.0)*vx+(py-a.1)*vy)/(vx*vx+vy*vy)).clamp(0.0,1.0);
    let (dx,dy)=(px-a.0-vx*t,py-a.1-vy*t); (dx*dx+dy*dy).sqrt()
}
// Fase 3: kanal navigasi dermaga awal -> danau. Bake OSM di
// sekitar dermaga kelasnya rawa/kosong (bukan air), jadi perahu
// dulu terjebak kantong 5x10 m di ujung pier. Kanal authored
// lebar 14 m (perahu 5,6 m + cadik) menyusuri jalur air bake
// yang mulai di (200,400); garis pantai selebihnya tetap bake.
pub(crate) fn in_boat_channel(x:i32,y:i32)->bool{
    seg_dist(x as f32,y as f32,(10.0,185.0),(200.0,400.0))<7.0
        || seg_dist(x as f32,y as f32,(200.0,400.0),(320.0,620.0))<7.0
}

// Dekor Danau Limboto (referensi foto user + Republika:
// eceng gondok menutup ~70% danau): predikat murni per tile,
// deterministik hash, hanya dievaluasi build_chunk untuk tile
// air di ring player (tidak memuat sector luar ring).
// 0 kosong, 1 eceng gondok, 2 tiang keramba/jermal,
// 3 gubuk panggung nelayan, 4 perahu tambat nelayan.
// Jalur kanal + rute quest dermaga awal -> Dermaga Selatan
// bebas dekor selebar 16 m supaya perahu tidak tersangkut
// visual; eceng berkelompok (sel 20 m) bukan hamparan rata.
pub(crate) const LAKE_DECOR_NONE: u8 = 0;
pub(crate) const LAKE_DECOR_ECENG: u8 = 1;
pub(crate) const LAKE_DECOR_KERAMBA: u8 = 2;
pub(crate) const LAKE_DECOR_GUBUK: u8 = 3;
pub(crate) const LAKE_DECOR_PERAHU: u8 = 4;
pub(crate) fn lake_route_clear(x:i32,y:i32)->bool{
    let (fx,fy)=(x as f32,y as f32);
    seg_dist(fx,fy,(10.0,185.0),(200.0,400.0))<16.0
        || seg_dist(fx,fy,(200.0,400.0),(320.0,620.0))<16.0
        || seg_dist(fx,fy,(320.0,620.0),(540.0,2500.0))<16.0
        || seg_dist(fx,fy,(320.0,620.0),(560.0,198.0))<16.0
        || (x-600).pow(2)+(y-198).pow(2)<34*34
        || (x-8).pow(2)+(y-185).pow(2)<28*28
        || (x-560).pow(2)+(y-2500).pow(2)<34*34
}
fn lake_anchor(x:i32,y:i32,cell:i32,salt:i32,keep:u32)->bool{
    let (cx,cy)=(x.div_euclid(cell),y.div_euclid(cell));
    let h=crate::hash2(cx*7+salt,cy*13+salt*3);
    if h%100>=keep { return false; }
    let ax=cx*cell+8+((h>>8)%(cell-16) as u32) as i32;
    let ay=cy*cell+8+((h>>16)%(cell-16) as u32) as i32;
    x==ax && y==ay
}
pub(crate) fn lake_decor(x:i32,y:i32)->u8{
    if lake_route_clear(x,y) { return LAKE_DECOR_NONE; }
    // gubuk authored dekat rute (terbaca saat quest) +
    // prosedural jarang sel 160 m
    if matches!((x,y),(430,2050)|(120,1450)|(-260,950)|(760,2750))
        || lake_anchor(x,y,160,41,30) {
        return LAKE_DECOR_GUBUK;
    }
    if lake_anchor(x,y,72,17,34) { return LAKE_DECOR_PERAHU; }
    // keramba/jermal: baris tiang bambu grid 6x18 m di sel
    // 48 m terpilih (referensi: tiang-tiang rapat di air)
    let (cx,cy)=(x.div_euclid(48),y.div_euclid(48));
    if crate::hash2(cx*3+5,cy*11+9)%100<36
        && x.rem_euclid(6)==0 && y.rem_euclid(18)==0 {
        return LAKE_DECOR_KERAMBA;
    }
    // eceng gondok berkelompok: sel 20 m, ~62% sel berklaster
    // radius 4-8 m, tile dalam klaster 55% tertutup daun
    let (cx,cy)=(x.div_euclid(20),y.div_euclid(20));
    let h=crate::hash2(cx*3+11,cy*5+7);
    if h%100<62 {
        let ax=cx*20+4+((h>>8)%12) as i32;
        let ay=cy*20+4+((h>>16)%12) as i32;
        let r=4+((h>>24)%5) as i32;
        if (x-ax).pow(2)+(y-ay).pow(2)<=r*r
            && crate::hash2(x,y)%100<55 {
            return LAKE_DECOR_ECENG;
        }
    }
    LAKE_DECOR_NONE
}
// pier + plaza dermaga selatan: dek 4 m menjorok ke air di
// barat, plaza layanan di darat timur (skala nyata Fase 1).
// Ramp jalan dermaga Pentadio -> plaza kota: terrain bake
// timur dermaga level 15-16 (tebing dari plaza dermaga
// level 3), jadi jalur authored lebar 5 m bergradasi
// level 3 -> 12 (plaza Pentadio) mengikuti garis pantai
// timur danau lalu naik ke kota. Beda level antar tile
// << WALK_STEP_LEVELS, bisa jalan kaki tanpa lompat.
const PENTADIO_RAMP: &[((f32,f32,i32),(f32,f32,i32))] = &[
    ((680.0,198.0,3),(800.0,160.0,6)),
    ((800.0,160.0,6),(900.0,40.0,9)),
    ((900.0,40.0,9),(980.0,-120.0,11)),
    ((980.0,-120.0,11),(1002.0,-181.0,12)),
];
// jarak + level ramp terdekat (grading koridor Fase 6
// menjepit terrain sisi ramp relatif level ini supaya
// tepi ramp Fase 5 tidak jadi tebing lagi)
fn pentadio_ramp_pos(x:i32,y:i32)->(f32,i32){
    let (fx,fy)=(x as f32,y as f32);
    let (mut best,mut lvl)=(1e9f32,12);
    for &((ax,ay,ah),(bx,by,bh)) in PENTADIO_RAMP {
        let (vx,vy)=(bx-ax,by-ay);
        let t=(((fx-ax)*vx+(fy-ay)*vy)/(vx*vx+vy*vy)).clamp(0.0,1.0);
        let (dx,dy)=(fx-ax-vx*t,fy-ay-vy*t);
        let d=(dx*dx+dy*dy).sqrt();
        if d<best {
            best=d;
            lvl=(ah as f32+(bh-ah) as f32*t).round() as i32;
        }
    }
    (best,lvl)
}
pub(crate) fn pentadio_ramp_level(x:i32,y:i32)->Option<i32>{
    let (d,l)=pentadio_ramp_pos(x,y);
    if d<2.5 { Some(l) } else { None }
}
pub(crate) fn pentadio_dock_tile(x:i32,y:i32)->Option<u8>{
    if (576..664).contains(&x) && (196..200).contains(&y) {
        return Some(TK_PLAZA);
    }
    if (664..692).contains(&x) && (188..208).contains(&y) {
        return Some(TK_PLAZA);
    }
    None
}
fn south_dock_tile(x:i32,y:i32)->Option<u8>{
    if (560..660).contains(&x) && (2498..2502).contains(&y) {
        return Some(TK_PLAZA);
    }
    if (660..692).contains(&x) && (2484..2516).contains(&y) {
        return Some(TK_PLAZA);
    }
    None
}
const MAP1_ROADS: &[((f32,f32),(f32,f32),f32)] = &[
    ((-6894.0,-900.0),(-2626.0,-1072.0),3.5),((-2626.0,-1072.0),(-2295.0,-648.0),3.5),
    ((-2295.0,-648.0),(-700.0,-260.0),3.5),((-700.0,-260.0),(1002.0,-181.0),3.5),
    ((1002.0,-181.0),(2200.0,420.0),3.5),((2200.0,420.0),(3240.0,1252.0),3.5),
    ((3240.0,1252.0),(5106.0,2100.0),3.5),
    ((-2626.0,-1072.0),(-3000.0,-2600.0),2.5),((-3000.0,-2600.0),(-3600.0,-4326.0),2.5),
    ((-2295.0,-648.0),(-900.0,-1900.0),2.5),((-900.0,-1900.0),(1750.0,-1550.0),2.5),
    ((1750.0,-1550.0),(3600.0,-2400.0),2.5),((3600.0,-2400.0),(4700.0,-4326.0),2.5),
    ((1002.0,-181.0),(1750.0,-1550.0),2.5),((0.0,10.0),(1002.0,-181.0),2.5),
    ((-5200.0,650.0),(-2626.0,-1072.0),2.5),((-6894.0,650.0),(-5200.0,650.0),2.5),
    ((-3600.0,-2350.0),(-2626.0,-1072.0),2.5),
];
// sungai: (awal, akhir, setengah lebar m) = lebar 5-11 m,
// bukan satu lebar 6 m untuk semua ruas.
const MAP1_RIVERS: &[((f32,f32),(f32,f32),f32)] = &[
    ((-4200.0,-4326.0),(-3300.0,-1800.0),2.5),((-3300.0,-1800.0),(-2500.0,500.0),4.0),
    ((2600.0,-4326.0),(2100.0,-1500.0),3.0),((2100.0,-1500.0),(1500.0,300.0),5.0),
    ((4300.0,-3000.0),(3600.0,600.0),2.5),((-6000.0,-2500.0),(-4300.0,200.0),3.5),
];
fn road_dist(x:i32,y:i32)->(f32,f32){
    let (mut d,mut w)=(1e9f32,0.0f32);
    for &(a,b,r) in MAP1_ROADS {
        if (x as f32) < a.0.min(b.0)-80.0 || (x as f32)>a.0.max(b.0)+80.0
            || (y as f32)<a.1.min(b.1)-80.0 || (y as f32)>a.1.max(b.1)+80.0 { continue; }
        let dd=seg_dist(x as f32,y as f32,a,b); if dd<d { d=dd; w=r; }
    }
    // jalan lingkungan grid di node (Fase 4-7 memperdetail)
    for &(nx,ny,r) in &MAP1_NODES {
        if (x-nx).abs()<r && (y-ny).abs()<r {
            let gx=((x-nx).rem_euclid(32)).min(32-(x-nx).rem_euclid(32)) as f32;
            let gy=((y-ny).rem_euclid(32)).min(32-(y-ny).rem_euclid(32)) as f32;
            let dd=gx.min(gy); if dd<d { d=dd; w=1.5; } // jalan lokal 3 m
            let ax=((x-nx-16).rem_euclid(32)).min(32-(x-nx-16).rem_euclid(32)) as f32;
            let ay=((y-ny-16).rem_euclid(32)).min(32-(y-ny-16).rem_euclid(32)) as f32;
            let ad=ax.min(ay); if ad<d { d=ad; w=-1.0; } // gang 2 m
        }
    }
    (d,w)
}
fn lake_shore_y(x:i32)->f32{ 90.0+650.0*((x as f32+200.0)/2600.0).powi(2) }
fn in_lake(x:i32,y:i32)->bool{
    (-3750..1480).contains(&x) && (y as f32)>lake_shore_y(x)
        && ((x as f32+1150.0)/2700.0).powi(2)+((y as f32-2900.0)/2900.0).powi(2)<1.15
}
fn noise2(seed:u64,x:i32,y:i32,cell:i32)->f32{
    let (gx,gy)=(x.div_euclid(cell),y.div_euclid(cell));
    let (fx,fy)=((x.rem_euclid(cell)) as f32/cell as f32,(y.rem_euclid(cell)) as f32/cell as f32);
    let h=|a:i32,b:i32| { let mut r=SplitMix64::new(seed^((a as u64)<<32)^(b as u32 as u64)); r.f32() };
    let (a,b,c,d)=(h(gx,gy),h(gx+1,gy),h(gx,gy+1),h(gx+1,gy+1));
    let (sx,sy)=(fx*fx*(3.0-2.0*fx),fy*fy*(3.0-2.0*fy));
    a+(b-a)*sx+(c-a)*sy+(a-b-c+d)*sx*sy
}
fn map1_height(seed:u64,x:i32,y:i32,rd:f32)->i32{
    let north=((-y-1800).max(0) as f32/2500.0).clamp(0.0,1.0);
    let west=((-x-4200).max(0) as f32/2600.0).clamp(0.0,1.0);
    let east=((x-3300).max(0) as f32/1800.0).clamp(0.0,1.0);
    let hill=(north*1.0+west*0.55+east*0.65).clamp(0.0,1.25);
    let mut h=2.0+hill*hill*150.0+noise2(seed,x,y,192)*18.0*hill+noise2(seed^9,x,y,48)*3.0;
    if in_lake(x,y) { h=-2.0; }
    let node_flat=MAP1_NODES.iter().any(|&(nx,ny,r)| (x-nx).pow(2)+(y-ny).pow(2)<r*r);
    if rd<24.0 || node_flat || (x.abs()<180 && (-120..240).contains(&y)) { h=h.min(5.0); }
    h.round().clamp(-2.0,190.0) as i32
}
/// Sampel HLOD analitik: TANPA memicu generate sector
/// (streaming cell jauh tidak boleh hitch/evict). Kelas:
/// 0 rumput 1 air 2 sawah 3 hutan 4 jalan 5 node/kota.
/// Tinggi meter nyata (level x HEIGHT_STEP), danau -0,9.
pub(crate) fn hlod_sample(seed:u64,x:i32,y:i32)->(f32,u8){
    if !(MAP1_X_MIN..MAP1_X_MAX).contains(&x)
        || !(MAP1_Y_MIN..MAP1_Y_MAX).contains(&y) { return (28.0,3); }
    let cls=baked_class(x,y);
    let h=baked_height_level(x,y) as f32*HEIGHT_STEP;
    if cls==4 { return (h.min(0.0),1); }
    if (1..=3).contains(&cls) { return (h,4); }
    let node=MAP1_NODES.iter().any(|&(nx,ny,r)| (x-nx).pow(2)+(y-ny).pow(2)<r*r);
    if node { return (h,5); }
    let forest=h>12.6 || y< -2200;
    if forest { return (h,3); }
    let field=y>-2100 && h<6.3
        && ((x.div_euclid(160)+y.div_euclid(120))%2==0)
        && noise2(seed^77,x,y,384)>0.38;
    (h,if field {2} else {0})
}
fn make_sector(seed:u64,key:(i32,i32),buildings:&[Building])->Sector{
    let n=(SECTOR*SECTOR) as usize;
    let mut sec=Sector{tiles:vec![TK_GRASS;n],biome:vec![BI_PADANG;n],height:vec![2;n],water_dist:vec![0;n]};
    let (ox,oy)=(MAP1_X_MIN+key.0*SECTOR,MAP1_Y_MIN+key.1*SECTOR);
    for ly in 0..SECTOR { for lx in 0..SECTOR {
        let (x,y)=(ox+lx,oy+ly); let i=(ly*SECTOR+lx) as usize;
        if x>=MAP1_X_MAX || y>=MAP1_Y_MAX { sec.tiles[i]=TK_ROCK; sec.biome[i]=BI_GUNUNG; sec.height[i]=64; continue; }
        let (rd,rw)=road_dist(x,y);
        let cls=baked_class(x,y);
        let lake=(cls==4 && y>0) || in_boat_channel(x,y);
        let river=cls==4 && y<=0;
        // DEM nyata; ratakan dekat jalan/node/dermaga
        // (DSM kota) supaya bangunan/jalan tidak melayang
        let dem=baked_height_level(x,y);
        let mut h=dem;
        let node_flat=MAP1_NODES.iter().any(|&(nx,ny,r)|
            (x-nx).pow(2)+(y-ny).pow(2)<r*r);
        // node Telaga (Fase 6): cap naik bertahap 2
        // level/m dari apron plaza r60 ke DEM, bukan
        // pit datar 12 bertebing cincin di r240
        let telaga_r=((x-1750).pow(2)+(y+1550).pow(2)) as f32;
        if telaga_r<240.0*240.0 {
            let cap=12+(2.0*(telaga_r.sqrt()-60.0).max(0.0)) as i32;
            h=h.min(cap);
        } else if cls!=0 || node_flat
            || (x.abs()<180 && (-120..240).contains(&y)) {
            h=h.min(12);
        }
        if cls==4 || in_boat_channel(x,y) { h=h.min(0); }
        if south_dock_tile(x,y).is_some()
            || pentadio_dock_tile(x,y).is_some() { h=h.min(3); }
        // Fase 6 grading koridor Saleh Kadir: relatif
        // profil jalan DEM dihaluskan + taper kerucut
        // menjauhi jalan (fase6_grade), menggantikan
        // parit datar level 12 + cap sawah absolut 12.
        // Pengaruh d<176 m (kerucut lebih lebar dari
        // beda DEM maksimum, di luar itu DEM utuh);
        // air, dermaga + ramp Pentadio authored tetap.
        let corr=if (700..2100).contains(&x)
            && (-2800..200).contains(&y) {
            fase6_corridor_pos(x,y) } else { (1e9,0.0) };
        let telaga_path=corr.1>0.87 && corr.0<3.0;
        if cls!=4 && corr.0<176.0
            && pentadio_dock_tile(x,y).is_none()
            && pentadio_ramp_level(x,y).is_none() {
            let graded=fase6_grade(corr.0,corr.1,dem);
            // transisi cincin pengaruh d96-176 ke tinggi
            // capped lama (node/jalan level 12) taper
            // 1,5 level/m: tanpa ini cincin d176 jadi
            // tebing penghalang rute Kayubulan->Pentadio
            h=if corr.0>96.0 {
                let cone=1.5*(176.0-corr.0);
                (graded as f32).clamp(h as f32-cone,
                                      h as f32+cone).round() as i32
            } else { graded };
            // sisi ramp Pentadio: jepit relatif level
            // ramp taper 1,5 level/m yang sama
            let (rd,rl)=pentadio_ramp_pos(x,y);
            if rd<40.0 {
                h=h.min(rl+(1.5*rd) as i32);
            }
        }
        if let Some(l)=pentadio_ramp_level(x,y) { h=l; }
        sec.height[i]=h as i16;
        let node=MAP1_NODES.iter().any(|&(nx,ny,r)| (x-nx).pow(2)+(y-ny).pow(2)<r*r);
        // petak sawah nyata 40x30 m dengan pematang 1 m;
        // blok irigasi besar tetap dari noise 384 m.
        let bund=x.rem_euclid(40)==0 || y.rem_euclid(30)==0;
        let field=!lake && !node && y>-2100 && h<14 && !bund
            && ((x.div_euclid(160)+y.div_euclid(120))%2==0)
            && noise2(seed^77,x,y,384)>0.38;
        // Fase 6 sawah sisi jalan koridor: prosedural
        // (landuse OSM kosong, audit field koridor = 0),
        // petak blok 80x60 m berselang, pematang bund yang
        // sama, densitas scatter dekat tidak ditambah.
        // sawah koridor teras bertingkat mengikuti
        // terrain hasil grading (bukan cap absolut 12):
        // tinggi dikuantisasi kelipatan 2 level supaya
        // petak datar berundak <=WALK_STEP antar petak
        let corr_field=!lake && !river && cls==0 && !node
            && !bund && (9.0..40.0).contains(&corr.0)
            && (x.div_euclid(80)+y.div_euclid(60))%2==0;
        if corr_field {
            sec.height[i]=(((h+1)/2)*2) as i16;
        }
        let field=field || corr_field;
        let hash=crate::hash2(x,y)%1000;
        let forest=h>28 || y< -2200;
        sec.biome[i]=if lake {BI_DANAU} else if river {BI_SUNGAI}
            else if x.abs()<150 && (-100..220).contains(&y) {BI_KAMPUS}
            else if node {BI_DESA}
            else if y>0 && [baked_class(x,y-18),baked_class(x,y+18),baked_class(x-18,y),baked_class(x+18,y)].contains(&4) {BI_PESISIR}
            else if field {BI_SAWAH}
            else if h>120 {BI_PUNCAK} else if h>55 {BI_GUNUNG}
            else if forest {BI_JATI}
            else {BI_PADANG};
        // dermaga lebar 4 m; plaza layanan di pangkalnya saja.
        // Fase 4: plaza kota Limboto di pusat node (jalan kota
        // bake tetap; bangunan footprint menimpa sesudah ini)
        sec.tiles[i]=if cls!=4 && [(-2626,-1072),(-2295,-648),
            (1002,-181),(1750,-1550)].iter().any(|&(cx,cy)|
            (x-cx).abs()<12 && (y-cy).abs()<8) {TK_PLAZA}
            else if telaga_path && cls==0 {TK_PATH}
            else if let Some(t)=south_dock_tile(x,y) {t}
            else if let Some(t)=pentadio_dock_tile(x,y) {t}
            else if in_boat_channel(x,y) {TK_WATER}
            else if (-7..=7).contains(&x) && (-10..14).contains(&y) {TK_PLAZA}
            else if (-2..=8).contains(&x) && (0..175).contains(&y) {TK_PLAZA}
            else if (6..=10).contains(&x) && (180..190).contains(&y) {TK_WATER}
            else if cls==1 || cls==2 {TK_ROAD}
            else if cls==3 {TK_PATH}
            else if cls==4 {TK_WATER}
            else if pentadio_ramp_level(x,y).is_some() {TK_PATH}
            else if field {TK_FIELD}
            // tegakan nyata: hutan ~2% tile (jarak rata-rata
            // ~7 m), dataran 0,3%, pekarangan node 0,4%.
            else if hash < if forest {20} else if node {4} else if h>14 {10} else {3}
                && rd>9.0 && !(x.abs()<120 && (-80..220).contains(&y)) {TK_TREE}
            else {TK_GRASS};
        sec.water_dist[i]=if lake {18} else if river {3} else {0};
    }}
    for b in buildings {
        if b.x+b.w<ox || b.x>=ox+SECTOR || b.y+b.h<oy || b.y>=oy+SECTOR { continue; }
        for y in b.y..b.y+b.h { for x in b.x..b.x+b.w {
            if x>=ox && x<ox+SECTOR && y>=oy && y<oy+SECTOR {
                let i=((y-oy)*SECTOR+(x-ox)) as usize;
                sec.tiles[i]=b.kind; sec.biome[i]=BI_DESA;
                    // bangunan pita koridor Fase 6 ikut
                    // tinggi grading (min(5) = lubang
                    // tebing di terrain koridor); di luar
                    // itu perilaku lama tetap
                    if !(((700..2100).contains(&x)
                        && (-2800..200).contains(&y)
                        && fase6_corridor_pos(x,y).0<176.0)
                        || (x-1750).pow(2)+(y+1550).pow(2)
                            <240*240) {
                        sec.height[i]=sec.height[i].min(5);
                    }
            }
        }}
        // jalan setapak 1 m dari pintu ke gerbang + pagar
        // depan parcel 5 m di selatan fasad (celah gerbang 2 m).
        if b.kind==TK_HOUSE {
            let (dx,gy)=(b.x+b.w/2,b.y+b.h+5);
            for y in b.y+b.h..=gy {
                if dx>=ox && dx<ox+SECTOR && y>=oy && y<oy+SECTOR {
                    let i=((y-oy)*SECTOR+(dx-ox)) as usize;
                    if sec.tiles[i]==TK_GRASS { sec.tiles[i]=TK_PATH; }
                }
            }
            for x in b.x-3..b.x+b.w+3 {
                if (x-dx).abs()<=0 { continue; }
                if x>=ox && x<ox+SECTOR && gy>=oy && gy<oy+SECTOR {
                    let i=((gy-oy)*SECTOR+(x-ox)) as usize;
                    if sec.tiles[i]==TK_GRASS { sec.tiles[i]=TK_FENCE; }
                }
            }
        }
    }
    sec
}
pub(crate) fn generate_map1(seed:u64)->PcgWorld{
    let mut buildings=Vec::new(); let mut doors=std::collections::HashSet::new();
    let add=|buildings:&mut Vec<Building>,doors:&mut std::collections::HashSet<(i32,i32)>,x:i32,y:i32,w:i32,h:i32,kind:u8|{
        let (variant,wall_h,roof_h)=building_style(x,y,kind,0);
        buildings.push(Building{x,y,w,h,kind,variant,wall_h,roof_h});
        doors.insert((x+w/2,y+h-1));
    };
    // dermaga awal: beberapa bangunan layanan, bukan kota penuh
    for (x,y) in [(-42,-28),(28,-28),(-42,28),(28,28)] { add(&mut buildings,&mut doors,x,y,8,7,TK_HOUSE); }
    add(&mut buildings,&mut doors,-10,-62,20,12,TK_CAMPUS);
    for &(nx,ny,_r) in &MAP1_NODES {
        add(&mut buildings,&mut doors,nx-9,ny-36,18,14,TK_LANDMARK);
    }
    // Fase 4 landmark publik Limboto: Balai Kota fiksi 20x12 m
    // di timur Masjid Agung authored, interior POI.
    add(&mut buildings,&mut doors,-2596,-1108,20,12,TK_CAMPUS);
    // Fase 5: Balai Kayubulan + Balai Pentadio Barat fiksi
    // 16x10 m di timur masjid node, interior POI.
    add(&mut buildings,&mut doors,-2279,-682,16,10,TK_CAMPUS);
    add(&mut buildings,&mut doors,1018,-215,16,10,TK_CAMPUS);
    // Fase 6: Balai Telaga fiksi 16x10 m di timur masjid
    // node, interior POI.
    add(&mut buildings,&mut doors,1766,-1584,16,10,TK_CAMPUS);
    // Fase 2: 37.795 bangunan OSM nyata (AABB footprint),
    // kecuali area dermaga authored + pusat landmark node.
    for b in baked_buildings() {
        if b.x>-90 && b.x<90 && b.y>-110 && b.y<90 { continue; }
        if b.x>540 && b.x<720 && b.y>2460 && b.y<2540 { continue; }
        if MAP1_NODES.iter().any(|&(nx,ny,_)| {
            (b.x+b.w/2-nx).abs()<24 && (b.y+b.h/2-ny+29).abs()<24
        }) { continue; }
        if (b.x+b.w/2+2586).abs()<18 && (b.y+b.h/2+1102).abs()<14 {
            continue; // area Balai Kota Limboto authored
        }
        // Fase 5: plaza + Balai Kayubulan/Pentadio + dermaga
        // Pentadio authored bebas footprint OSM (tiba
        // fast-travel di plaza aman, pier tidak tertutup)
        if PENTADIO_RAMP.iter().any(|&((ax,ay,_),(bx,by,_))|
            seg_dist((b.x+b.w/2) as f32,(b.y+b.h/2) as f32,
                     (ax,ay),(bx,by))<12.0) {
            continue; // koridor ramp dermaga Pentadio
        }
        if [(-2307,-656,24,16),(990,-189,24,16),
            (-2279,-682,16,10),(1018,-215,16,10),
            (1738,-1558,24,16),(1766,-1584,16,10),
            (576,188,116,20)].iter().any(|&(rx,ry,rw,rh)|
            b.x < rx+rw && b.x+b.w > rx
            && b.y < ry+rh && b.y+b.h > ry) {
            continue;
        }
        buildings.push(b);
    }
    buildings.sort_by_key(|b| (building_sector_id(b.x,b.y),b.y,b.x));
    let mut interest=Vec::new();
    for gy in 0..10 { for gx in 0..13 {
        let x=MAP1_X_MIN+500+gx*920+(crate::hash2(gx,gy)%300) as i32;
        let y=MAP1_Y_MIN+500+gy*820+(crate::hash2(gy,gx)%260) as i32;
        if !in_lake(x,y) && MAP1_NODES.iter().all(|&(nx,ny,r)| (x-nx).pow(2)+(y-ny).pow(2)>(r+120).pow(2)) {
            interest.push((x,y,((gx+gy)%6) as u8));
        }
    }}
    interest.push((4200,-2750,IP_SLIME_KINGDOM));
    let summits=vec![(-4200,-3600,150),(0,-3900,170),(4300,-3500,145),(-6100,-1800,90),(4600,900,80)];
    let mut stats=PcgStats::default();
    stats.houses=buildings.len(); stats.nodes=MAP1_NODES.len(); stats.interest=interest.len();
    stats.summits=summits.len(); stats.summit_reachable=summits.len();
    let mut world=PcgWorld{seed,tiles:Vec::new(),biome:Vec::new(),height:Vec::new(),water_dist:Vec::new(),
        summits,buildings,doors,nodes:MAP1_NODES.to_vec(),interest,stats,
        reachable_ok:true,reachable:Vec::new(),big:true,sectors:Default::default()};
    // Fase 4: interior POI saja. Warung/toko terpilih (footprint
    // OSM) pintunya terdaftar; rumah OSM non-POI tetap tertutup.
    for b in shop_buildings(&world) {
        world.doors.insert((b.x+b.w/2,b.y+b.h-1));
    }
    world
}
pub(crate) fn map1_lat_lon(tx:i32,ty:i32)->(f64,f64){
    (0.6175-ty as f64/110574.0,123.0+tx as f64/111195.0)
}

// generate + fallback: reachable_ok false tidak boleh diabaikan
// diam-diam saat game jalan (desa tak terjangkau tanpa tanda);
// coba seed turunan deterministik sampai valid. Sweep 200 seed
// membuktikan jalur ini tidak terpakai di seed yang dites.
fn generate_ok(seed: u64) -> PcgWorld {
    let mut w = generate(seed);
    let mut tries = 0;
    while !w.reachable_ok && tries < 8 {
        tries += 1;
        w = generate(seed ^ 0x9E37_79B9_7F4A_7C15u64.wrapping_mul(tries));
    }
    w
}

// kembalikan seed AKTUAL dunia (fallback generate_ok bisa
// mengganti seed): pemanggil wajib memakai nilai ini untuk
// perahu/warga/save, bukan seed yang diminta.
#[cfg(test)]
pub(crate) fn pcg_init_legacy(seed: u64) -> u64 {
    let world = generate_ok(seed); let actual = world.seed;
    WORLD.with(|w| *w.borrow_mut() = Some(Arc::new(world))); actual
}
pub(crate) fn pcg_init(seed: u64) -> u64 {
    let world = generate_map1(seed);
    let actual = world.seed;
    WORLD.with(|w| *w.borrow_mut() = Some(Arc::new(world)));
    actual
}

pub(crate) fn with_world<R>(f: impl FnOnce(&PcgWorld) -> R) -> R {
    WORLD.with(|cell| {
        if cell.borrow().is_none() {
            *cell.borrow_mut() = Some(Arc::new(generate_map1(DEFAULT_SEED)));
        }
        let rc = cell.borrow().as_ref().map(Arc::clone);
        match rc {
            Some(world) => f(&world),
            None => f(&generate_map1(DEFAULT_SEED)),
        }
    })
}

// Arc dunia aktif untuk worker chunk Fase 3: PcgWorld data
// polos Send+Sync, worker membaca grid yang sama tanpa
// thread_local. Seed berganti = Arc baru; hasil job lama
// dibuang lewat generation di render3d, bukan di sini.
pub(crate) fn world_arc() -> Arc<PcgWorld> {
    WORLD.with(|cell| {
        if cell.borrow().is_none() {
            *cell.borrow_mut() =
                Some(Arc::new(generate_map1(DEFAULT_SEED)));
        }
        cell.borrow().as_ref().map(Arc::clone)
            .unwrap_or_else(|| Arc::new(generate_map1(DEFAULT_SEED)))
    })
}

pub(crate) fn world_is_big() -> bool { WORLD.with(|c| c.borrow().as_ref().map_or(false,|w|w.big)) }
pub(crate) fn current_seed() -> u64 { with_world(|w| w.seed) }
pub(crate) fn tile_at(tx: i32, ty: i32) -> u8 {
    // di dalam bangunan: query tile membaca ruangan interior
    // (dinding/perabot solid, lantai/keset bebas, luar ruangan batu)
    // supaya gerak/tabrak/proyektil lama bekerja tanpa cabang baru
    let inside = INTERIOR.with(|c| c.borrow().as_ref().map(|i| i.tile(tx, ty)));
    if let Some(t) = inside {
        return match t {
            IN_WALL | IN_PROP => TK_HOUSE,
            _ => TK_PLAZA,
        };
    }
    with_world(|w| w.tile(tx, ty))
}
pub(crate) fn is_door_tile(tx: i32, ty: i32) -> bool {
    with_world(|w| w.doors.contains(&(tx, ty)))
}
thread_local! {
    static INTERIOR: RefCell<Option<Arc<Interior>>> = const { RefCell::new(None) };
}
pub(crate) fn set_interior(i: Option<Interior>) {
    INTERIOR.with(|c| *c.borrow_mut() = i.map(Arc::new));
}

// ---- seed UI (murni, dites): seed pemain 1..=999999999 (0 dicadangkan
// save lama), stepper membungkus, ketik digit maks 9, acak 8 digit
// supaya gampang dibagikan (procedural-gen: seed bisa dibagikan).
pub(crate) const SEED_MAX: u64 = 999_999_999;
pub(crate) fn seed_step(seed: u64, delta: i64) -> u64 {
    let cur = seed.clamp(1, SEED_MAX) as i64 - 1;
    (cur + delta).rem_euclid(SEED_MAX as i64) as u64 + 1
}
pub(crate) fn seed_type(seed: u64, c: char) -> u64 {
    match c {
        '0'..='9' if seed < 100_000_000 =>
            (seed * 10 + (c as u64 - '0' as u64)).max(1),
        '\u{8}' => (seed / 10).max(1), // backspace
        _ => seed.clamp(1, SEED_MAX),
    }
}
// aksi tombol utama judul (murni, dites): seed pending yang
// BERBEDA dari seed save harus kepakai -- dulu tombol utama
// selalu Lanjut sehingga seed yang dipilih/di-keypad diam-diam
// diabaikan ("seed tidak kepakai"). Seed berubah = utama mulai
// seed itu (konfirmasi timpa tetap), Lanjut pindah tombol kedua.
#[derive(PartialEq, Clone, Copy, Debug)]
pub(crate) enum TitlePrimary { Continue, StartSeed, StartFresh }
pub(crate) fn title_primary(saved_seed: Option<u64>,
                             title_seed: u64) -> TitlePrimary {
    match saved_seed {
        Some(sd) if sd != title_seed => TitlePrimary::StartSeed,
        Some(_) => TitlePrimary::Continue,
        None => TitlePrimary::StartFresh,
    }
}
pub(crate) fn seed_from_time(nanos: u64) -> u64 {
    let mut rng = SplitMix64::new(nanos ^ 0x4d75_7365_4e4f_6e65);
    10_000_000 + rng.below(90_000_000)
}

// ---- discovery + fast travel (murni): bit0 hub, bit i+1 node i.
// Node ditemukan saat pemain masuk radius node (+margin gang).
pub(crate) fn visited_mark(visited: u32, nodes: &[(i32, i32, i32)],
                           pos_tile: (i32, i32)) -> (u32, Option<usize>) {
    let mut out = visited | 1;
    // dua radius tumpang tindih masuk sekaligus: laporkan yang
    // terdekat, bukan yang terakhir diproses
    let mut found: Option<(usize, i32)> = None;
    for (i, &(nx, ny, r)) in nodes.iter().enumerate().take(31) {
        let (dx, dy) = (pos_tile.0 - nx, pos_tile.1 - ny);
        let d2 = dx * dx + dy * dy;
        if d2 <= (r + 13) * (r + 13) && out & (1u32 << (i + 1)) == 0 {
            out |= 1u32 << (i + 1);
            if found.map_or(true, |(_, bd)| d2 < bd) {
                found = Some((i, d2));
            }
        }
    }
    (out, found.map(|(i, _)| i))
}
// gerbang keadaan saja: tujuan belum ditemukan kini boleh, tapi
// berbayar (travel_cost); visited menentukan gratis atau tidak.
pub(crate) fn can_fast_travel(dest: usize, node_count: usize,
                              in_combat: bool, in_dialog: bool,
                              inside: bool) -> bool {
    // dest 0 = hub, 1..=node_count = desa; di luar itu invalid
    !in_combat && !in_dialog && !inside && dest <= node_count
}
// ongkos perjalanan cepat (rpg pacing): daerah dijelajahi gratis,
// di luar itu 15 koin + 1 koin per 100 m jarak (skala 1:2). Awal
// game koin 0 dan quest antar membayar 12, jadi lompat ke tepi
// dunia (~500 m = 20 koin) butuh beberapa quest/jualan dulu; akhir
// game ongkosnya receh dibanding penghasilan quest 14-26.
pub(crate) fn travel_cost(from: (i32, i32), to: (i32, i32),
                          explored_dest: bool) -> i32 {
    // tujuan = posisi sekarang tidak pernah berbayar, walau pemain
    // berdiri di daerah yang belum "dijelajahi" menurut jangkar
    if explored_dest || from == to { return 0; }
    let dx = (to.0 - from.0) as f32;
    let dy = (to.1 - from.1) as f32;
    15 + ((dx * dx + dy * dy).sqrt() / 100.0).ceil() as i32
}
// tile tiba fast travel: hub = pelataran spawn; node = tile jalan/
// tanah terjangkau terdekat dari pusat node (cincin membesar).
pub(crate) fn arrival_tile(w: &PcgWorld, dest: usize) -> (i32, i32) {
    if dest == 0 { return crate::SPAWN_TILE; }
    let Some(&(nx, ny, _)) = w.nodes.get(dest - 1) else {
        return crate::SPAWN_TILE;
    };
    for r in 0..30i32 {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r { continue; }
                let (x, y) = (nx + dx, ny + dy);
                // wajib terhubung jalan kaki ke spawn, bukan cuma
                // bisa diinjak (kantong tertutup rumah/pohon)
                if walkable(w, x, y) && w.is_reachable(x, y) {
                    return (x, y);
                }
            }
        }
    }
    crate::SPAWN_TILE
}

// ---- interior bangunan (murni): satu ruangan diskala footprint,
// pintu di sisi selatan, keset keluar di dinding bawah. Perabot
// menempel dinding (deterministik dari seed+koordinat bangunan)
// supaya jalur keset->tengah selalu bebas (level-design: tidak ada
// soft-lock; flood-fill di tes membuktikan).
pub(crate) const IN_FLOOR: u8 = 0;
pub(crate) const IN_WALL: u8 = 1;
pub(crate) const IN_PROP: u8 = 2;
pub(crate) const IN_MAT: u8 = 3;
pub(crate) const IN_STAIR: u8 = 4;
// bangunan besar berlantai dua: kampus/masjid 20-28 m (rumah
// 7-10 m tetap satu lantai, tinggi dinding luarnya 3 m).
// Batas dites tepat di bawah/di atas ambang.
pub(crate) fn has_upper_floor(b: &Building) -> bool {
    b.w >= 16 && b.h >= 10
        && matches!(b.kind, TK_CAMPUS | TK_LANDMARK)
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Interior {
    pub(crate) building: Building,
    pub(crate) w: i32, pub(crate) h: i32,
    pub(crate) tiles: Vec<u8>,       // lantai aktif (0/1)
    pub(crate) other_tiles: Vec<u8>, // lantai satunya; kosong = 1 lantai
    pub(crate) floor: u8,            // 0 bawah, 1 atas
    pub(crate) door: (i32, i32),      // tile pintu di dunia luar
    pub(crate) exit_outside: (i32, i32), // tile tiba sesudah keluar
}
impl Interior {
    pub(crate) fn tile(&self, tx: i32, ty: i32) -> u8 {
        if (0..self.w).contains(&tx) && (0..self.h).contains(&ty) {
            self.tiles[(ty * self.w + tx) as usize]
        } else { IN_WALL }
    }
    pub(crate) fn mat_tile(&self) -> (i32, i32) { (self.w / 2, self.h - 2) }
    // tangga barat-laut 2x3 tile, sama di kedua lantai supaya
    // naik/turun selalu mendarat di tempat yang dikenal pemain
    pub(crate) fn stair_tile(&self) -> Option<(i32, i32)> {
        if self.other_tiles.is_empty() { None } else { Some((2, 3)) }
    }
    // ganti lantai murni: tukar grid aktif, dua kali = kembali
    // persis (dites). False bila bangunan satu lantai.
    pub(crate) fn switch_floor(&mut self) -> bool {
        if self.other_tiles.is_empty() { return false; }
        std::mem::swap(&mut self.tiles, &mut self.other_tiles);
        self.floor ^= 1;
        true
    }
    // posisi penghuni: warung di belakang counter, rumah/kampus
    // di ruang tamu/kantor barat, masjid di aula utara
    pub(crate) fn resident_tile(&self, shop: bool) -> (i32, i32) {
        if shop { (self.w / 2, 2) }
        else if self.building.kind == TK_LANDMARK { (self.w / 2, 3) }
        else { (self.w / 3, 3) }
    }
    // posisi lemari pakaian (tile): satu sumber untuk render,
    // label, dan aksi -- dulu render tenggara, aksi barat-laut
    pub(crate) fn wardrobe_pos(&self) -> (f32, f32) {
        if self.w >= 8 && self.h >= 7 {
            (self.w as f32 - 1.6, self.h as f32 - 1.55)
        } else { (1.6, 1.55) }
    }
    // penghuni lantai dua di ruang timur (kantor/perpustakaan)
    pub(crate) fn upper_resident_tile(&self) -> (i32, i32) {
        (self.w * 3 / 4, 3)
    }
}
// tile keluar bangunan: selatan pintu bila terjangkau, else
// keliling bangunan (deterministik). Tile mati terkepung 4 sisi
// ditolak: pemain keluar ke kantong 1 tile. Kantong lebih besar
// diukir gang oleh validasi generate (carve_to_seen).
fn exit_outside(w: &PcgWorld, b: &Building) -> (i32, i32) {
    let exit_ok = |x: i32, y: i32| walkable(w, x, y)
        && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter()
            .any(|&(dx, dy)| walkable(w, x + dx, y + dy));
    let mut exit = (door_tile(b).0, b.y + b.h);
    if !exit_ok(exit.0, exit.1) {
        'outer: for r in 1..16 {
            for ty in b.y - r..=b.y + b.h - 1 + r {
                for tx in b.x - r..=b.x + b.w - 1 + r {
                    if exit_ok(tx, ty) {
                        exit = (tx, ty);
                        break 'outer;
                    }
                }
            }
        }
    }
    exit
}
pub(crate) fn door_tile(b: &Building) -> (i32, i32) {
    (b.x + b.w / 2, b.y + b.h - 1) // tengah sisi selatan bangunan
}
pub(crate) fn make_interior(seed: u64, b: Building, w: &PcgWorld) -> Interior {
    // ruangan = footprint besar apa adanya (rumah 7-10x6-8,
    // masjid 20x14, gedung kampus sampai 28x16): multi-area
    // ruang tamu / dapur-makan / kamar-belajar dengan partisi
    // + celah pintu lebar; masjid aula terbuka; warung counter
    // + gudang. Sirkulasi keset->penghuni selalu bebas (tes).
    let iw = b.w.clamp(4, 32);
    let ih = b.h.clamp(4, 20);
    let mut tiles = vec![IN_FLOOR; (iw * ih) as usize];
    for ty in 0..ih {
        for tx in 0..iw {
            if tx == 0 || ty == 0 || tx == iw - 1 || ty == ih - 1 {
                tiles[(ty * iw + tx) as usize] = IN_WALL;
            }
        }
    }
    let mut rng = SplitMix64::new(seed ^ ((b.x as u64) << 32)
        ^ (b.y as u32 as u64) ^ ((b.kind as u64) << 8));
    let shop = b.kind == TK_HOUSE && is_shop(&shop_buildings(w), &b);
    let set = |tiles: &mut Vec<u8>, tx: i32, ty: i32, v: u8| {
        if (1..iw - 1).contains(&tx) && (1..ih - 1).contains(&ty) {
            tiles[(ty * iw + tx) as usize] = v;
        }
    };
    if iw >= 8 && ih >= 7 && b.kind != TK_LANDMARK {
        let px = iw * 2 / 3; // partisi vertikal ruang timur
        let hy = ih / 2;     // partisi horizontal dapur/kamar
        for ty in 1..ih - 1 {
            if ty != hy - 1 && ty != hy {
                set(&mut tiles, px, ty, IN_WALL);
            }
        }
        if !shop {
            // celah di kolom timur terakhir: rumah lebar 8-9
            // ruang timurnya 1 kolom, celah px+2/px+3 lama di
            // luar ruangan = kamar tenggara tersegel permanen
            for tx in px + 1..iw - 1 {
                if tx != iw - 2 && tx != px + 2 {
                    set(&mut tiles, tx, hy, IN_WALL);
                }
            }
        }
        // zona perabot (render membedakan dapur/kamar/tamu)
        for tx in px + 2..iw - 2 { // counter dapur / rak gudang
            if rng.chance(0.85) { set(&mut tiles, tx, 1, IN_PROP); }
        }
        if !shop && iw >= 10 {
            // ranjang hanya bila ruang timur punya kolom bebas
            // lain; 1 kolom = prop menutup jalan ke kamar
            for ty in hy + 2..ih - 1 {
                if rng.chance(0.8) {
                    set(&mut tiles, iw - 2, ty, IN_PROP);
                }
            }
            set(&mut tiles, px + 3, 3, IN_PROP); // meja makan
        }
        for tx in 2..px - 1 { // rak/sofa ruang tamu utara
            if tx != iw / 3 && rng.chance(0.55) {
                set(&mut tiles, tx, 1, IN_PROP);
            }
        }
    } else {
        // ruangan kecil / aula masjid: perabot menempel dinding
        for tx in 1..iw - 1 {
            if rng.chance(0.18) { set(&mut tiles, tx, 1, IN_PROP); }
        }
        for ty in 2..ih - 2 {
            if rng.chance(0.12) { set(&mut tiles, 1, ty, IN_PROP); }
            if rng.chance(0.12) {
                set(&mut tiles, iw - 2, ty, IN_PROP);
            }
        }
    }
    if shop && iw >= 8 && ih >= 7 {
        // counter warung melintang, celah tengah untuk lewat
        for tx in 2..iw - 2 {
            if tx != iw / 2 { set(&mut tiles, tx, 3, IN_PROP); }
        }
    }
    if b.kind == TK_HOUSE && !shop {
        // tile lemari pakaian solid (render/label/aksi sama):
        // bukan hantu yang bisa ditembus / tumpang ranjang
        let (wx, wy) = if iw >= 8 && ih >= 7 {
            (iw - 2, ih - 2)
        } else { (1, 1) };
        set(&mut tiles, wx, wy, IN_PROP);
    }
    // sudut lantai tersegel dua perabot: bersihkan satu
    // perabot tetangga (tanpa mengubah urutan RNG)
    for (cx, cy, dx, dy) in [(1, 1, 1, 0), (iw - 2, 1, -1, 0),
                             (1, ih - 2, 1, 0),
                             (iw - 2, ih - 2, -1, 0)] {
        let at = |tiles: &Vec<u8>, x: i32, y: i32|
            tiles[(y * iw + x) as usize];
        if at(&tiles, cx, cy) == IN_FLOOR
            && matches!(at(&tiles, cx + dx, cy), IN_PROP | IN_WALL)
            && matches!(at(&tiles, cx, cy + dy), IN_PROP | IN_WALL) {
            if at(&tiles, cx + dx, cy) == IN_PROP {
                tiles[(cy * iw + cx + dx) as usize] = IN_FLOOR;
            } else if at(&tiles, cx, cy + dy) == IN_PROP {
                tiles[((cy + dy) * iw + cx) as usize] = IN_FLOOR;
            }
        }
    }
    let mat = (iw / 2, ih - 2);
    tiles[(mat.1 * iw + mat.0) as usize] = IN_MAT;
    tiles[((ih - 1) * iw + mat.0) as usize] = IN_MAT; // ambang pintu
    // kolom keset + tile penghuni selalu bebas perabot
    for ty in 2..ih - 1 {
        if tiles[(ty * iw + mat.0) as usize] == IN_PROP {
            tiles[(ty * iw + mat.0) as usize] = IN_FLOOR;
        }
    }
    // lantai dua bangunan besar: multi-area perpustakaan barat /
    // kantor timur / ruang selatan, partisi + celah pintu lebar,
    // perabot menempel dinding, tangga sama persis posisinya.
    // Sirkulasi tangga->semua lantai dibuktikan flood-fill tes
    // (level-design: tidak ada soft-lock, jalan pulang selalu ada).
    let mut other_tiles = Vec::new();
    if has_upper_floor(&b) {
        // tangga lantai bawah: bersihkan perabot/partisi di
        // 2x3 barat-laut + jalur pendekatan selatannya
        for ty in 2..=5 {
            for tx in 2..=3 {
                tiles[(ty * iw + tx) as usize] =
                    if ty <= 4 { IN_STAIR } else { IN_FLOOR };
            }
        }
        let mut up = vec![IN_FLOOR; (iw * ih) as usize];
        for ty in 0..ih {
            for tx in 0..iw {
                if tx == 0 || ty == 0 || tx == iw - 1 || ty == ih - 1 {
                    up[(ty * iw + tx) as usize] = IN_WALL;
                }
            }
        }
        let px = iw / 2;      // partisi vertikal barat/timur
        let hy = ih / 2;      // partisi horizontal utara/selatan
        for ty in 1..ih - 1 {
            if ty != hy - 1 && ty != hy {
                set(&mut up, px, ty, IN_WALL);
            }
        }
        for tx in 1..iw - 1 {
            if tx != px - 2 && tx != px + 2 {
                set(&mut up, tx, hy, IN_WALL);
            }
        }
        // perabot: rak buku utara, meja timur, ranjang/lemari
        // selatan -- semua menempel dinding, jalur bebas
        for tx in 5..px - 1 {
            if rng.chance(0.8) { set(&mut up, tx, 1, IN_PROP); }
        }
        for tx in px + 2..iw - 2 {
            if tx != iw * 3 / 4 && rng.chance(0.75) {
                set(&mut up, tx, 1, IN_PROP);
            }
        }
        for ty in hy + 2..ih - 1 {
            if rng.chance(0.8) { set(&mut up, 1, ty, IN_PROP); }
            if rng.chance(0.8) { set(&mut up, iw - 2, ty, IN_PROP); }
        }
        for tx in px + 3..iw - 3 {
            if rng.chance(0.6) { set(&mut up, tx, ih - 2, IN_PROP); }
        }
        // tangga + pendekatan + tile penghuni atas selalu bebas
        for ty in 2..=5 {
            for tx in 2..=3 {
                up[(ty * iw + tx) as usize] =
                    if ty <= 4 { IN_STAIR } else { IN_FLOOR };
            }
        }
        let ur = (iw * 3 / 4, 3);
        up[(ur.1 * iw + ur.0) as usize] = IN_FLOOR;
        other_tiles = up;
    }
    Interior { building: b, w: iw, h: ih, tiles, other_tiles,
               floor: 0,
               door: door_tile(&b), exit_outside: exit_outside(w, &b) }
}
// ---- raster minimap (murni): downsample 4 tile/piksel, prioritas
// bangunan > jalan > air > gang > sawah > pohon > biome. Lapisan
// statis di-cache jadi tekstur di main; marker digambar per frame.
// Semua atribut piksel (biome/level/jarak air) milik tile terpilih
// yang sama, bukan maksimum blok: band/kontur tidak bocor dari
// tile tetangga dalam blok 4x4.
pub(crate) fn minimap_rgba(w: &PcgWorld) -> (u16, u16, Vec<u8>) {
    if w.big {
        let (mw,mh)=(480usize,360usize); let mut px=vec![0u8;mw*mh*4];
        for py in 0..mh { for px_i in 0..mw {
            let x=MAP1_X_MIN+(px_i as i32*25); let y=MAP1_Y_MIN+(py as i32*25);
            let c=match w.tile(x,y){TK_WATER=>[45,120,205],TK_ROAD=>[65,65,75],TK_FIELD=>[150,195,80],TK_TREE=>[35,110,45],TK_HOUSE=>[196,120,70],TK_LANDMARK=>[90,200,170],TK_PLAZA=>[205,198,180],_=>match w.biome_at(x,y){x if x==BI_GUNUNG as usize||x==BI_PUNCAK as usize=>[150,150,160],x if x==BI_DESA as usize=>[175,185,110],x if x==BI_JATI as usize=>[70,140,70],_=>[95,175,85]}};
            let i=(py*mw+px_i)*4; px[i..i+3].copy_from_slice(&c); px[i+3]=255;
        }}
        return (mw as u16,mh as u16,px);
    }
    // downsample 4 tile/piksel (1000 m -> 250 px, 4 m per piksel):
    // satu lintasan atas grid, prioritas per piksel disimpan kecil
    let n = (WORLD_TILES / 4) as usize;
    let mut best_prio = vec![0u8; n * n];
    let mut best_tile = vec![TK_GRASS; n * n];
    let mut best_biome = vec![0u8; n * n];
    let mut best_level = vec![0i16; n * n];
    let mut best_wdist = vec![55u8; n * n];
    let prio = |t: u8| match t {
        TK_HOUSE | TK_LANDMARK | TK_CAMPUS => 7,
        TK_ROAD => 6, TK_WATER => 5, TK_PATH | TK_PLAZA => 4,
        TK_FIELD => 3, TK_TREE => 2, TK_ROCK => 1, _ => 0,
    };
    for gy in 0..WORLD_TILES {
        for gx in 0..WORLD_TILES {
            let i = (gy * WORLD_TILES + gx) as usize;
            let p = prio(w.tiles[i]);
            let pi = (gy as usize / 4) * n + gx as usize / 4;
            if p >= best_prio[pi] {
                best_prio[pi] = p;
                best_tile[pi] = w.tiles[i];
                best_biome[pi] = w.biome[i];
                best_level[pi] = w.height[i];
                best_wdist[pi] = w.water_dist[i];
            }
        }
    }
    let mut px = vec![0u8; n * n * 4];
    for pi in 0..n * n {
        // air laut per jarak ke darat alami (water_dist tile
        // terpilih), pita sama render3d::water_tint: <6 dangkal,
        // 6-19, 20-54, >=55 dalam. Air darat (biome bukan laut)
        // satu biru sungai/kolam, bukan pita laut.
        let d = best_wdist[pi] as i32;
        let c: [u8; 3] = match best_tile[pi] {
            TK_HOUSE => [196, 120, 70],
            TK_LANDMARK => [90, 200, 170],
            TK_CAMPUS => [240, 220, 150],
            TK_ROAD => [70, 70, 80],
            TK_WATER if best_biome[pi] != BI_LAUT => [52, 128, 205],
            TK_WATER => if d < 6 { [86, 178, 225] }
                else if d < 20 { [58, 140, 210] }
                else if d < 55 { [40, 105, 190] }
                else { [26, 72, 160] },
            TK_PATH => [190, 160, 110],
            TK_PLAZA => [205, 198, 180],
            TK_FIELD => [150, 195, 80],
            TK_TREE => [35, 110, 45],
            TK_ROCK => [130, 130, 140],
            _ => match best_biome[pi] {
                BI_JATI => [70, 140, 70], BI_SAWAH => [215, 195, 120],
                BI_PUNCAK => [235, 240, 248], BI_GUNUNG => [150, 150, 160],
                BI_BAMBU => [90, 185, 95], BI_PINUS => [55, 125, 90],
                BI_BUNGA => [150, 205, 105], BI_SAVANA => [220, 185, 95],
                BI_SUNGAI => [95, 180, 130], BI_DANAU => [100, 175, 150],
                BI_PESISIR => [240, 220, 165], BI_LAUT => [50, 110, 200],
                BI_MANGROVE => [60, 145, 95], BI_DESA => [175, 185, 110],
                BI_KAMPUS => [190, 215, 140],
                _ => [95, 175, 85],
            },
        };
        // band hipsometrik dari tabel tunggal elev_band, level
        // tile terpilih. Kontur: gelapkan hanya piksel sisi
        // lebih tinggi yang menyeberang kelipatan 4 level ke
        // piksel tetangga (garis 1 px), bukan dua sisinya.
        let c = if matches!(best_tile[pi], TK_WATER | TK_ROAD
            | TK_HOUSE | TK_LANDMARK | TK_CAMPUS) {
            c
        } else {
            let lv = (best_level[pi] as i32).max(0);
            let band = elev_band(lv);
            let (px_x, px_y) = ((pi % n) as i32, (pi / n) as i32);
            // kontur hanya sisi lebih tinggi dari batas band:
            // dua sisi digelapkan = garis 2 px yang kabur
            let contour = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter().any(|&(dx, dy)| {
                    let (nx, ny) = (px_x + dx, px_y + dy);
                    (0..n as i32).contains(&nx)
                        && (0..n as i32).contains(&ny)
                        && (best_level[(ny as usize) * n
                            + nx as usize] as i32).max(0)
                            .div_euclid(4) < lv.div_euclid(4)
                });
            let mut f = 0.94 + ((lv.min(28) / 10) as f32) * 0.04; // 3 langkah palet
            // tanpa gerbang level: batas 3/4 dataran rendah juga
            // bergaris (kontur <8 hanya 1,2-2,3% piksel layak di
            // 5 seed terukur, bukan noise berlebihan)
            if contour { f *= 0.76; }
            [ (c[0] as f32 * f * band[0]).min(255.0) as u8,
              (c[1] as f32 * f * band[1]).min(255.0) as u8,
              (c[2] as f32 * f * band[2]).min(255.0) as u8 ]
        };
        px[pi * 4..pi * 4 + 3].copy_from_slice(&c);
        px[pi * 4 + 3] = 255;
    }
    (n as u16, n as u16, px)
}
pub(crate) fn interior_active() -> bool {
    INTERIOR.with(|c| c.borrow().is_some())
}
pub(crate) fn interior_tile_at(tx: i32, ty: i32) -> Option<u8> {
    INTERIOR.with(|c| c.borrow().as_ref().map(|i| i.tile(tx, ty)))
}
// tinggi undakan tangga (m) dari posisi y dalam tile: 0 di
// pendekatan selatan (y=5) naik linear ke 0,90 di tepi utara
// (y=2), sama tinggi undakan teratas render. Di-clamp supaya
// posisi di luar rentang tidak melayang/tenggelam.
pub(crate) fn stair_height(y_tiles: f32) -> f32 {
    ((5.0 - y_tiles) / 3.0 * 0.90).clamp(0.0, 0.90)
}

// ---- penghuni + toko interior (murni, deterministik seed+koordinat
// bangunan: rumah yang sama selalu penghuni yang sama, tanpa data
// tambahan di grid/save). Toko: satu rumah per klaster besar
// (radius node >= 68 m, ambang sama dengan masjid landmark) =
// rumah terdekat ke pusat node; ditandai papan TOKO di dunia +
// marker di minimap desa yang sudah ditemukan.
pub(crate) fn shop_buildings(w: &PcgWorld) -> Vec<Building> {
    let mut out = Vec::new();
    for (ni, &(nx, ny, r)) in w.nodes.iter().enumerate() {
        if r < 68 { continue; }
        // Fase 4/5: Limboto kota 3, Kayubulan + Pentadio
        // Barat 2 warung/toko bangunan terpilih tersebar
        // >=48 m; node lain tetap 1.
        let quota = if !w.big { 1 }
            else if ni == 0 { 3 }
            else if ni <= 2 || ni == 4 { 2 } else { 1 };
        let mut cand: Vec<Building> = w.buildings.iter().copied()
            .filter(|b| b.kind == TK_HOUSE && !out.contains(b))
            .filter(|b| (b.x - nx).pow(2) + (b.y - ny).pow(2) <= (r + 8).pow(2))
            // Fase 5: pintu warung koridor timur tidak boleh
            // tertutup footprint bangunan lain (POI/pintu mati)
            .filter(|b| !(w.big && (ni <= 2 || ni == 4)) || {
                let (dx, dy) = (b.x + b.w / 2, b.y + b.h);
                let mut blocked = false;
                w.buildings_near_each(dx, dy, 48, |o| {
                    if o != b && dx >= o.x && dx < o.x + o.w
                        && dy >= o.y && dy < o.y + o.h {
                        blocked = true;
                    }
                    !blocked
                });
                !blocked
            })
            .collect();
        cand.sort_by_key(|b| (b.x - nx).pow(2) + (b.y - ny).pow(2));
        let mut picked = 0;
        for b in cand {
            if picked >= quota { break; }
            if out.iter().any(|o: &Building|
                (o.x - b.x).pow(2) + (o.y - b.y).pow(2) < 48 * 48) {
                continue;
            }
            out.push(b); picked += 1;
        }
    }
    out
}
pub(crate) fn is_shop(shops: &[Building], b: &Building) -> bool {
    shops.contains(b)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Resident {
    pub(crate) name: usize,   // indeks RESIDENT_NAMES
    pub(crate) role: usize,   // indeks RESIDENT_ROLES (5 = pedagang)
    pub(crate) sprite: usize, // varian sprite NPC 0..3 yang sudah ada
    pub(crate) pick: usize,   // offset pool dialog peran
    pub(crate) shop: bool,
    pub(crate) place: u8,     // konteks tempat (PLACE_* di content.rs)
    pub(crate) node: usize,   // desa asal (0 hub, i+1 node): warna pakaian
}
fn building_hash(seed: u64, b: &Building) -> u64 {
    let mut h = seed ^ ((b.x as u64) << 32) ^ (b.y as u32 as u64)
        ^ ((b.kind as u64) << 8) ^ 0x7265_7369_6465_6e74;
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^ (h >> 27)
}
// penghuni bangunan: toko selalu ada pedagangnya; rumah desa ~60%
// berpenghuni, gedung kampus ~50%, masjid ~40% penjaga. Ada/tidak,
// nama, sprite, dan offset dialog dari hash bangunan yang sama
// seperti sebelumnya (rumah yang sama = orang yang sama); PERAN
// kini dari geografi node: dekat sungai = nelayan, dekat sawah/
// ladang selatan = petani, dekat kampus = mahasiswa/guru, masjid
// = penjaga, warung = pedagang. Peran rumah seed lama bisa berubah
// dari hash lama -- orangnya tetap, pekerjaannya mengikuti tempat.
pub(crate) fn resident_for(seed: u64, shops: &[Building],
                           w: &PcgWorld, b: &Building) -> Option<Resident> {
    let h = building_hash(seed, b);
    let shop = b.kind == TK_HOUSE && is_shop(shops, b);
    let (cx, cy) = (b.x + b.w / 2, b.y + b.h / 2);
    let (chance, role, place) = if shop {
        (100, 5, crate::PLACE_SHOP)
    } else {
        match b.kind {
            TK_CAMPUS => (50, if h % 4 == 0 { 2 } else { 4 },
                          crate::PLACE_CAMPUS),
            TK_LANDMARK => (40, 3, crate::PLACE_MOSQUE),
            _ => {
                // geografi sekitar rumah: air vs sawah dalam radius
                // 30 m, disampel tiap 2 m; jarak ke hub kampus
                let (mut water, mut field) = (0i32, 0i32);
                for ty in (cy - 30..=cy + 30).step_by(2) {
                    for tx in (cx - 30..=cx + 30).step_by(2) {
                        match w.tile(tx, ty) {
                            TK_WATER => water += 1,
                            TK_FIELD => field += 1,
                            _ => {}
                        }
                    }
                }
                let hub_d2 = (cx - crate::SPAWN_TILE.0).pow(2)
                    + (cy - crate::SPAWN_TILE.1).pow(2);
                if hub_d2 <= 150 * 150 {
                    (60, if h % 3 == 0 { 2 } else { 4 },
                     crate::PLACE_CAMPUS)
                } else if water >= 10 && water * 2 >= field {
                    (60, 1, crate::PLACE_RIVER)
                } else if field >= 75 || cy > 175 {
                    (60, 0, crate::PLACE_FIELDS)
                } else if water >= 3 && h % 3 == 0 {
                    (60, 1, crate::PLACE_RIVER)
                } else {
                    (60, if h % 4 == 0 { 2 } else { 0 },
                     crate::PLACE_GENERIC)
                }
            }
        }
    };
    if (h % 100) as i32 >= chance { return None; }
    // desa terdekat = identitas warna pakaian penghuni/escort
    let hub_d2 = (cx - crate::SPAWN_TILE.0).pow(2)
        + (cy - crate::SPAWN_TILE.1).pow(2);
    let mut node = 0usize;
    let mut best = hub_d2;
    for (i, &(nx, ny, _)) in w.nodes.iter().enumerate() {
        let d2 = (cx - nx).pow(2) + (cy - ny).pow(2);
        if d2 < best { best = d2; node = i + 1; }
    }
    Some(Resident {
        name: (h >> 8) as usize % crate::RESIDENT_NAMES.len(),
        role,
        sprite: (h >> 24) as usize % 3,
        pick: (h >> 32) as usize,
        shop,
        place,
        node,
    })
}

// penghuni lantai dua bangunan besar: orang kedua deterministik
// (seed digeser, geografi/peran sama), nama tidak sama dengan
// penghuni bawah. Hanya dialog -- quest/toko tetap lantai bawah
// supaya escort tidak muncul dari orang yang salah.
pub(crate) fn upper_resident_for(seed: u64, shops: &[Building],
                                 w: &PcgWorld, b: &Building)
    -> Option<Resident> {
    if !has_upper_floor(b) { return None; }
    let mut r = resident_for(seed ^ 0x6c61_6e74_6169_3200,
                             shops, w, b)?;
    if let Some(g) = resident_for(seed, shops, w, b) {
        if r.name == g.name {
            r.name = (r.name + 1) % crate::RESIDENT_NAMES.len();
        }
    }
    r.shop = false;
    Some(r)
}

// ---- quest sampingan penghuni (murni, deterministik seed+bangunan:
// rumah yang sama selalu menawarkan quest yang sama). Jenis bias
// peran: nelayan minta ikan/antar ke sungai-kampus, petani minta
// bahan/usir slime, guru/mahasiswa kunjungan/antar ke kampus,
// penjaga masjid kunjungan. Tujuan visit/escort = hub kampus atau
// node desa lain terdekat yang cukup jauh; tile tiba di-snap ke
// tanah terjangkau (arrival_tile untuk node, spawn untuk hub).
pub(crate) fn quest_offer(seed: u64, w: &PcgWorld, b: &Building,
                           r: &Resident) -> crate::SideQuest {
    let h = building_hash(seed ^ 0x7175_6573_7400_0001, b);
    let kinds: &[u8] = match r.role {
        1 => &[crate::QUEST_IKAN, crate::QUEST_ESCORT, crate::QUEST_SLAY],
        0 => &[crate::QUEST_BAHAN, crate::QUEST_SLAY, crate::QUEST_ESCORT],
        3 => &[crate::QUEST_VISIT, crate::QUEST_BAHAN, crate::QUEST_SLAY],
        _ => &[crate::QUEST_VISIT, crate::QUEST_ESCORT, crate::QUEST_BAHAN],
    };
    let kind = kinds[(h >> 20) as usize % kinds.len()];
    let (need, reward_koin, reward_bahan) = match kind {
        crate::QUEST_BAHAN => (3, 12, 0),
        crate::QUEST_IKAN => (2, 12, 0),
        crate::QUEST_SLAY => (3, 20, 2),
        crate::QUEST_VISIT => (1, 14, 0),
        _ => (1, 26, 2), // escort: waktu + risiko perjalanan
    };
    let giver = (b.x, b.y);
    let target = if matches!(kind, crate::QUEST_VISIT | crate::QUEST_ESCORT) {
        // kandidat: hub + node desa; pilih deterministik di antara
        // yang 125..=450 m jauhnya (tidak trivial, tidak menyeberang
        // seluruh dunia), fallback hub
        let mut cands: Vec<(i32, i32)> = Vec::new();
        let hub_d2 = (crate::SPAWN_TILE.0 - b.x).pow(2)
            + (crate::SPAWN_TILE.1 - b.y).pow(2);
        if (125 * 125..=450 * 450).contains(&hub_d2) {
            cands.push(crate::SPAWN_TILE);
        }
        for (i, &(nx, ny, _)) in w.nodes.iter().enumerate() {
            let d2 = (nx - b.x).pow(2) + (ny - b.y).pow(2);
            if (125 * 125..=450 * 450).contains(&d2) {
                cands.push(arrival_tile(w, i + 1));
            }
        }
        if cands.is_empty() { crate::SPAWN_TILE }
        else { cands[(h >> 28) as usize % cands.len()] }
    } else { giver };
    crate::SideQuest {
        kind, stage: crate::QUEST_ACTIVE, giver, target,
        need, progress: 0, reward_koin, reward_bahan,
    }
}

// ---- fast travel titik bebas di minimap (murni): ketuk titik ->
// snap ke tile bisa-didarati terdekat dalam radius kecil (jalan/
// gang/pelataran didahulukan), ditolak hanya bila air/bangunan/
// pohon/batu. Seluruh peta boleh dituju; daerah dijelajahi
// (lingkaran hub + node ditemukan, jangkar tetap) gratis, di luar
// itu berbayar menurut jarak (travel_cost) supaya puncak berkabut
// tidak bisa dilompati di menit pertama tanpa penghasilan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum FreeTravelErr { Blocked }
pub(crate) const EXPLORE_HUB_R: i32 = 175; // meter game dari spawn kampus
pub(crate) fn explored(visited: u32, nodes: &[(i32, i32, i32)],
                       tx: i32, ty: i32) -> bool {
    let (dx, dy) = (tx - crate::SPAWN_TILE.0, ty - crate::SPAWN_TILE.1);
    if dx * dx + dy * dy <= EXPLORE_HUB_R * EXPLORE_HUB_R { return true; }
    nodes.iter().enumerate().take(31).any(|(i, &(nx, ny, r))| {
        visited & (1u32 << (i + 1)) != 0
            && (tx - nx).pow(2) + (ty - ny).pow(2) <= (r + 40).pow(2)
    })
}
pub(crate) fn free_travel_dest(w: &PcgWorld, tx: i32, ty: i32)
    -> Result<(i32, i32), FreeTravelErr> {
    // snap: cincin membesar maks 8 m (ketukan peta 1 km kasar);
    // jalan/gang/pelataran menang atas tanah biasa: sesudah
    // tanah biasa ketemu, cari 2 cincin lagi untuk rute
    let mut best: Option<(i32, i32, i32)> = None; // x, y, skor
    let mut first_r: Option<i32> = None;
    for r in 0..=8i32 {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r { continue; }
                let (x, y) = (tx + dx, ty + dy);
                if !walkable(w, x, y) || !w.is_reachable(x, y) {
                    continue;
                }
                let score = match w.tile(x, y) {
                    TK_ROAD | TK_PATH | TK_PLAZA => 0,
                    _ => 1,
                };
                if best.map_or(true, |(_, _, bs)| score < bs) {
                    best = Some((x, y, score));
                }
            }
        }
        if best.is_some() && first_r.is_none() { first_r = Some(r); }
        if best.map_or(false, |(_, _, bs)| bs == 0)
            || first_r.map_or(false, |fr| r >= fr + 2) {
            break;
        }
    }
    let Some((x, y, _)) = best else {
        return Err(FreeTravelErr::Blocked);
    };
    Ok((x, y))
}

// ---- keypad seed layar sentuh (murni): buffer digit maks 9,
// nol di depan dibuang, kosong/nol = batal (seed tidak berubah).
pub(crate) fn keypad_press(buf: &str, key: char) -> String {
    match key {
        '0'..='9' => {
            let digits: String = buf.chars().filter(|c| c.is_ascii_digit()).collect();
            if digits.len() >= 9 { return digits; }
            let mut out = digits;
            out.push(key);
            let trimmed = out.trim_start_matches('0');
            if trimmed.is_empty() { "0".into() } else { trimmed.into() }
        }
        'C' => String::new(),
        '\u{8}' => {
            let mut out: String = buf.chars().filter(|c| c.is_ascii_digit()).collect();
            out.pop();
            out
        }
        _ => buf.into(),
    }
}
pub(crate) fn keypad_seed(buf: &str) -> Option<u64> {
    let digits: String = buf.chars().filter(|c| c.is_ascii_digit())
        .take(9).collect();
    match digits.parse::<u64>() {
        Ok(v) if (1..=SEED_MAX).contains(&v) => Some(v),
        _ => None, // kosong / 0 = batal, seed lama dipertahankan
    }
}

// ---- lokasi aktif bernama (level-design: landmark + tujuan yang
// terbaca; procedural-gen: diturunkan deterministik dari grid yang
// sama, tanpa mengubah grid/save). POI = titik kumpul warga:
// plaza kampus, kolam pancing, halaman masjid, pasar/alun-alun
// tiap desa, deretan warung, sawah. Label tampil saat dekat,
// warga aktif berjalan ke sini sesuai jadwal (karakter/).
pub(crate) const POI_PLAZA: u8 = 0;
pub(crate) const POI_MARKET: u8 = 1;
pub(crate) const POI_MOSQUE: u8 = 2;
pub(crate) const POI_POND: u8 = 3;
pub(crate) const POI_SHOP: u8 = 4;
pub(crate) const POI_FIELDS: u8 = 5;
pub(crate) const POI_CAMPUS: u8 = 6;
pub(crate) const POI_SUMMIT: u8 = 7; // puncak vista bisa dinaiki
pub(crate) const POI_SLIME_KINGDOM: u8 = 8;
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Poi {
    pub(crate) name: String,
    pub(crate) tile: (i32, i32),
    pub(crate) kind: u8,
    pub(crate) node: usize, // 0 hub kampus, i+1 node desa i
}
// tile sawah terjangkau terdekat dari titik (cincin melebar,
// dibatasi): tujuan petani; None bila tidak ada sawah dekat.
fn nearest_field(w: &PcgWorld, cx: i32, cy: i32, max_r: i32)
    -> Option<(i32, i32)> {
    for r in (4..=max_r).step_by(4) {
        let mut best: Option<(i32, (i32, i32))> = None;
        for ty in (cy - r..=cy + r).step_by(2) {
            for tx in (cx - r..=cx + r).step_by(2) {
                if w.tile(tx, ty) == TK_FIELD && w.is_reachable(tx, ty) {
                    let d = (tx - cx).pow(2) + (ty - cy).pow(2);
                    if best.map_or(true, |(bd, _)| d < bd) {
                        best = Some((d, (tx, ty)));
                    }
                }
            }
        }
        if let Some((_, t)) = best { return Some(t); }
    }
    None
}
// ---- identitas desa dari geografi (level-design: tiap desa
// terbaca beda; procedural-gen: murni dari grid, tanpa save).
// Warna spanduk/gerbang, campuran peran warga, spesies pohon,
// hewan, dan prop mengikuti identitas ini.
pub(crate) const VK_NELAYAN: u8 = 0;
pub(crate) const VK_PETANI: u8 = 1;
pub(crate) const VK_HUTAN: u8 = 2;
pub(crate) const VK_GUNUNG: u8 = 3;
pub(crate) const VK_PASAR: u8 = 4;
pub(crate) const VK_KAMPUS: u8 = 5;
pub(crate) fn village_kind_label(k: u8) -> &'static str {
    match k {
        VK_NELAYAN => "Desa Nelayan", VK_PETANI => "Desa Petani",
        VK_HUTAN => "Desa Hutan Jati", VK_GUNUNG => "Desa Gunung",
        VK_PASAR => "Desa Pasar", _ => "Desa Kampus",
    }
}
thread_local! {
    // identitas desa statis per dunia: pindai cakram ribuan tile
    // hanya sekali per node, bukan per tile prop/frame hewan
    static VK_CACHE: RefCell<Vec<(u64, usize, u64, u8)>> =
        const { RefCell::new(Vec::new()) };
}
pub(crate) fn village_kind(w: &PcgWorld, i: usize,
                           shops: &[Building]) -> u8 {
    let shop_fp = shops.iter().fold(shops.len() as u64, |a, b|
        a.wrapping_mul(131) ^ ((b.x as u64) << 20) ^ b.y as u32 as u64);
    if let Some(k) = VK_CACHE.with(|c| c.borrow().iter()
        .find(|&&(s, j, f, _)| s == w.seed && j == i && f == shop_fp)
        .map(|&(_, _, _, k)| k)) {
        return k;
    }
    let k = village_kind_compute(w, i, shops);
    VK_CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 256 { c.clear(); }
        c.push((w.seed, i, shop_fp, k));
    });
    k
}
fn village_kind_compute(w: &PcgWorld, i: usize,
                        shops: &[Building]) -> u8 {
    let Some(&(nx, ny, r)) = w.nodes.get(i) else {
        return VK_KAMPUS;
    };
    let hub_d2 = (nx - crate::SPAWN_TILE.0).pow(2)
        + (ny - crate::SPAWN_TILE.1).pow(2);
    if hub_d2 <= 175 * 175 { return VK_KAMPUS; }
    let (mut water, mut field, mut tree, mut rock) = (0, 0, 0, 0);
    let rr = r + 42;
    for ty in (ny - rr..=ny + rr).step_by(3) {
        for tx in (nx - rr..=nx + rr).step_by(3) {
            if (tx - nx).pow(2) + (ty - ny).pow(2) > rr * rr {
                continue;
            }
            match w.tile(tx, ty) {
                TK_WATER => water += 1,
                TK_FIELD => field += 1,
                TK_TREE => tree += 1,
                TK_ROCK => rock += 1,
                _ => {}
            }
            if w.biome_at(tx, ty) == 1 { tree += 1; } // biome hutan
        }
    }
    let has_shop = shops.iter().any(|b|
        (b.x - nx).pow(2) + (b.y - ny).pow(2) <= (r + 10).pow(2));
    // urutan prioritas = penanda geografi terkuat dulu;
    // pasar hanya bila geografi tidak dominan
    if rock >= 90 { VK_GUNUNG }
    else if water >= 55 && water * 2 >= field { VK_NELAYAN }
    else if tree >= 110 && tree >= field { VK_HUTAN }
    else if field >= 110 { VK_PETANI }
    else if has_shop && r >= 68 { VK_PASAR }
    else if water >= 22 { VK_NELAYAN }
    else if tree >= 80 { VK_HUTAN }
    else { VK_PETANI }
}
// node desa terdekat yang memuat tile (untuk render prop/hewan
// per identitas); None di luar permukiman
pub(crate) fn node_at(w: &PcgWorld, tx: i32, ty: i32)
    -> Option<usize> {
    w.nodes.iter().enumerate()
        .filter(|&(_, &(nx, ny, r))|
            (tx - nx).pow(2) + (ty - ny).pow(2) <= (r + 16).pow(2))
        .min_by_key(|&(_, &(nx, ny, _))|
            (tx - nx).pow(2) + (ty - ny).pow(2))
        .map(|(i, _)| i)
}
// Dua desa Ponggo (level-design: boss punya rumah tetap yang
// terbaca di peta, bukan muncul acak di mana-mana): desa
// terjauh dari hub di sisi barat dan timur peta, deterministik
// dari node seed ini. Desa dekat hub (<175 m, identitas kampus)
// tidak pernah dipilih selama ada pilihan lain.
pub(crate) fn ponggo_villages(w: &PcgWorld) -> [usize; 2] {
    let far = |west: bool, skip: Option<usize>| -> Option<usize> {
        w.nodes.iter().enumerate()
            .filter(|&(i, &(nx, ny, _))| Some(i) != skip
                && (nx < crate::SPAWN_TILE.0) == west
                && (nx - crate::SPAWN_TILE.0).pow(2)
                    + (ny - crate::SPAWN_TILE.1).pow(2) > 175 * 175)
            .max_by_key(|&(_, &(nx, ny, _))|
                (nx - crate::SPAWN_TILE.0).pow(2)
                    + (ny - crate::SPAWN_TILE.1).pow(2))
            .map(|(i, _)| i)
    };
    let any = |skip: Option<usize>| -> usize {
        w.nodes.iter().enumerate()
            .filter(|&(i, _)| Some(i) != skip)
            .max_by_key(|&(_, &(nx, ny, _))|
                (nx - crate::SPAWN_TILE.0).pow(2)
                    + (ny - crate::SPAWN_TILE.1).pow(2))
            .map_or(0, |(i, _)| i)
    };
    let a = far(true, None).unwrap_or_else(|| any(None));
    let b = far(false, Some(a)).unwrap_or_else(|| any(Some(a)));
    [a, b]
}
pub(crate) fn pois(w: &PcgWorld, shops: &[Building]) -> Vec<Poi> {
    let mut out = vec![
        Poi { name: "Dermaga Danau Limboto".into(),
              tile: crate::SPAWN_TILE, kind: POI_PLAZA, node: 0 },
        Poi { name: "Balai Dermaga".into(), tile: (0, -18),
              kind: POI_CAMPUS, node: 0 },
        Poi { name: "Dermaga Pancing".into(), tile: (8, 160),
              kind: POI_POND, node: 0 },
        Poi { name: "Masjid Dermaga".into(), tile: (57, 26),
              kind: POI_MOSQUE, node: 0 },
        Poi { name: "Pasar Dermaga".into(), tile: (0, 33),
              kind: POI_MARKET, node: 0 },
    ];
    if let Some(t) = nearest_field(w, 0, 300, 160) {
        out.push(Poi { name: "Sawah Selatan".into(), tile: t,
                       kind: POI_FIELDS, node: 0 });
    }
    for (i, &(nx, ny, r)) in w.nodes.iter().enumerate() {
        let vname = crate::village_name(i);
        let has_shop = shops.iter().any(|b|
            (b.x - nx).pow(2) + (b.y - ny).pow(2) <= (r + 10).pow(2));
        out.push(Poi {
            name: if w.big && i == 0 {
                "Pasar Limboto".into()
            } else if has_shop {
                format!("Pasar {vname} ({})",
                        village_kind_label(village_kind(w, i, shops)))
            } else {
                format!("Alun-alun {vname} ({})",
                        village_kind_label(village_kind(w, i, shops)))
            },
            tile: arrival_tile(w, i + 1), kind: POI_MARKET, node: i + 1 });
        if let Some(m) = w.buildings.iter().copied()
            .filter(|b| b.kind == TK_LANDMARK)
            .filter(|b| (b.x - nx).pow(2) + (b.y - ny).pow(2)
                        <= (r + 24).pow(2))
            .min_by_key(|b| (b.x - nx).pow(2) + (b.y - ny).pow(2)) {
            out.push(Poi { name: if w.big && i == 0 {
                    "Masjid Agung Limboto".into()
                } else { format!("Halaman Masjid {vname}") },
                           tile: door_south(&m), kind: POI_MOSQUE,
                           node: i + 1 });
        }
        if let Some(t) = nearest_field(w, nx, ny, 110) {
            out.push(Poi { name: format!("Sawah {vname}"), tile: t,
                           kind: POI_FIELDS, node: i + 1 });
        }
    }
    // dermaga desa nelayan: POI kolam (nelayan jadwal pagi ke
    // sini, spot pancing pemain di ujung dermaga)
    {
        let px = pier_x(w.seed);
        let cy = sea_coast_y(w.seed, px);
        // peta 1:1: pier legacy dekat dermaga awal = POI
        // hub, bukan node terdekat (dulu Pentadio Barat:
        // nelayan node 3 berkumpul di mercusuar spawn dan
        // menutupi Dermaga Pentadio Fase 5)
        let node = if w.big { 0 } else {
            w.nodes.iter().enumerate()
                .min_by_key(|&(_, &(nx, ny, _))|
                    (px - nx).pow(2) + (cy - ny).pow(2))
                .map_or(0, |(i, _)| i + 1)
        };
        out.push(Poi {
            name: if w.big { "Dermaga Mercusuar".into() } else {
                format!("Dermaga {} (mercusuar)",
                        crate::village_name(node - 1))
            },
            tile: (px, cy + 29), kind: POI_POND, node });
    }
    for (i, &(sx, sy, lv)) in w.summits.iter().enumerate() {
        out.push(Poi {
            name: format!("Puncak Vista {} ({:.0} m)", i + 1,
                          lv as f32 * HEIGHT_STEP),
            tile: (sx, sy), kind: POI_SUMMIT, node: 0 });
    }
    if let Some(&(kx, ky, _)) = w.interest.iter()
        .find(|&&(_, _, k)| k == IP_SLIME_KINGDOM) {
        out.push(Poi { name: "Kerajaan Slime".into(),
                       tile: (kx, ky), kind: POI_SLIME_KINGDOM,
                       node: 0 });
    }
    if w.big {
        out.push(Poi { name: "Plaza Limboto".into(),
                       tile: (-2626, -1072), kind: POI_PLAZA,
                       node: 1 });
        out.push(Poi { name: "Balai Kota Limboto".into(),
                       tile: (-2586, -1096), kind: POI_CAMPUS,
                       node: 1 });
        out.push(Poi { name: "Plaza Kayubulan".into(),
                       tile: (-2295, -648), kind: POI_PLAZA,
                       node: 2 });
        out.push(Poi { name: "Plaza Pentadio Barat".into(),
                       tile: (1002, -181), kind: POI_PLAZA,
                       node: 3 });
        out.push(Poi { name: "Balai Kayubulan".into(),
                       tile: (-2271, -672), kind: POI_CAMPUS,
                       node: 2 });
        out.push(Poi { name: "Balai Pentadio Barat".into(),
                       tile: (1026, -205), kind: POI_CAMPUS,
                       node: 3 });
        out.push(Poi { name: "Dermaga Pentadio Barat".into(),
                       tile: PENTADIO_DOCK, kind: POI_POND,
                       node: 3 });
        out.push(Poi { name: "Plaza Telaga".into(),
                       tile: (1750, -1550), kind: POI_PLAZA,
                       node: 5 });
        out.push(Poi { name: "Balai Telaga".into(),
                       tile: (1774, -1574), kind: POI_CAMPUS,
                       node: 5 });
    }
    let mut limboto_shop = 0;
    let mut fase5_shop = [0usize; 2];
    let mut fase6_shop = 0usize;
    for b in shops {
        // warung milik node terdekat (reputasi desa yang sama)
        let node = w.nodes.iter().enumerate()
            .min_by_key(|&(_, &(nx, ny, _))|
                (b.x - nx).pow(2) + (b.y - ny).pow(2))
            .map_or(0, |(i, _)| i + 1);
        let name = if w.big && node == 1 {
            limboto_shop += 1;
            ["Warung Limboto", "Toko Limboto",
             "Warung Danau Limboto"][limboto_shop.min(3) - 1].into()
        } else if w.big && node == 5 {
            fase6_shop += 1;
            ["Warung Telaga", "Toko Telaga"]
                [fase6_shop.min(2) - 1].into()
        } else if w.big && (node == 2 || node == 3) {
            let k = &mut fase5_shop[node - 2];
            *k += 1;
            if node == 2 {
                ["Warung Kayubulan", "Toko Kayubulan"]
                    [(*k).min(2) - 1].into()
            } else {
                ["Warung Pentadio Barat",
                 "Warung Danau Pentadio"][(*k).min(2) - 1].into()
            }
        } else {
            format!("Warung {}", crate::village_name(node - 1))
        };
        out.push(Poi { name, tile: door_south(b),
                       kind: POI_SHOP, node });
    }
    out
}

// ---- warga aktif luar ruangan (game-ai: agen FSM kecil; data
// awal deterministik seed+node, simulasi di main.rs hanya dekat
// pemain). 8 warga hub + 5 per desa: pasar/masjid/kampus/kolam/
// sawah tidak pernah kosong saat pemain datang.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct VillagerSeed {
    pub(crate) home: (i32, i32), // tile depan pintu rumah
    pub(crate) node: usize,      // 0 hub, i+1 desa i
    pub(crate) role: usize,      // indeks RESIDENT_ROLES
    pub(crate) name: usize,      // indeks RESIDENT_NAMES
    pub(crate) variant: usize,   // varian pakaian/rambut 0..5
    pub(crate) pick: usize,      // variasi jadwal/dialog
    pub(crate) age: u8,          // 0 dewasa, 1 anak, 2 lansia
}
pub(crate) fn villagers(seed: u64, w: &PcgWorld,
                        shops: &[Building]) -> Vec<VillagerSeed> {
    let mut out = Vec::new();
    let h0 = seed ^ 0x7761_7267_6121_0001;
    // hub kampus: mahasiswa, guru, penjaga masjid, nelayan kolam,
    // pedagang pasar kampus, petani kebun
    let hub_roles = [4usize, 4, 2, 3, 1, 5, 0, 4];
    let hub_homes = [(-20, 10), (20, 10), (-35, -2), (57, 26),
                     (48, 26), (0, 33), (-24, 33), (35, -2)];
    for k in 0..hub_roles.len() {
        let h = h0 ^ (k as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        out.push(VillagerSeed {
            home: hub_homes[k], node: 0, role: hub_roles[k],
            name: (h >> 8) as usize % crate::RESIDENT_NAMES.len(),
            variant: (h >> 20) as usize % 6,
            pick: (h >> 32) as usize, age: 0,
        });
    }
    for (i, &(nx, ny, r)) in w.nodes.iter().enumerate() {
        // rumah dekat pusat node, urut hash: rumah sama = warga sama
        let mut houses: Vec<Building> = w.buildings.iter().copied()
            .filter(|b| b.kind == TK_HOUSE)
            .filter(|b| (b.x - nx).pow(2) + (b.y - ny).pow(2)
                        <= (r + 8).pow(2))
            .collect();
        houses.sort_by_key(|b| building_hash(seed ^ 0x7761_7267_61, b));
        let has_mosque = w.buildings.iter().any(|b|
            b.kind == TK_LANDMARK
            && (b.x - nx).pow(2) + (b.y - ny).pow(2) <= (r + 24).pow(2));
        let has_shop = shops.iter().any(|b|
            (b.x - nx).pow(2) + (b.y - ny).pow(2) <= (r + 10).pow(2));
        for k in 0..5usize {
            let h = h0 ^ ((i as u64 + 1) << 16) ^ (k as u64) * 0x2545;
            let home = houses.get(k).map_or_else(
                || arrival_tile(w, i + 1), |b| door_south(b));
            // peran campuran per desa: pedagang/penjaga bila ada
            // warung/masjid, sisanya petani/nelayan/guru/mahasiswa
            let role = match k {
                0 if has_shop => 5,
                1 if has_mosque => 3,
                _ => [0usize, 1, 2, 4, 0][(h >> 12) as usize % 5],
            };
            out.push(VillagerSeed {
                home, node: i + 1, role,
                name: (h >> 8) as usize % crate::RESIDENT_NAMES.len(),
                variant: (h >> 20) as usize % 6,
                pick: (h >> 32) as usize, age: 0,
            });
        }
    }
    // warga tambahan desa hidup: anak bermain, lansia duduk,
    // 2 pekerja khas identitas desa. Ditambah DI AKHIR daftar
    // supaya indeks sosial save lama (78 warga pertama) tetap.
    for (i, &(nx, ny, r)) in w.nodes.iter().enumerate() {
        let kind = village_kind(w, i, shops);
        let mut houses: Vec<Building> = w.buildings.iter().copied()
            .filter(|b| b.kind == TK_HOUSE)
            .filter(|b| (b.x - nx).pow(2) + (b.y - ny).pow(2)
                        <= (r + 8).pow(2))
            .collect();
        houses.sort_by_key(|b| building_hash(seed ^ 0x7761_7267_61, b));
        let roles: [usize; 4] = match kind {
            VK_NELAYAN => [1, 1, 5, 0],
            VK_PETANI => [0, 0, 5, 1],
            VK_HUTAN => [0, 2, 0, 5],
            VK_GUNUNG => [0, 3, 2, 0],
            VK_PASAR => [5, 5, 0, 4],
            _ => [4, 2, 4, 5],
        };
        for k in 0..4usize {
            let h = h0 ^ ((i as u64 + 1) << 24) ^ (k as u64) * 0x9E37;
            out.push(VillagerSeed {
                home: houses.get(5 + k).map_or_else(
                    || arrival_tile(w, i + 1), |b| door_south(b)),
                node: i + 1, role: roles[k],
                name: (h >> 8) as usize % crate::RESIDENT_NAMES.len(),
                variant: (h >> 20) as usize % 6,
                pick: (h >> 32) as usize,
                age: [1u8, 2, 0, 0][k],
            });
        }
    }
    // hub: 2 anak + 1 lansia + 1 mahasiswa ekstra di akhir
    for (k, (age, role)) in [(1u8, 4usize), (1, 4), (2, 2), (0, 4)]
        .iter().enumerate() {
        let h = h0 ^ 0x6875_62 ^ (k as u64) * 0x2545;
        out.push(VillagerSeed {
            home: hub_homes[k % hub_homes.len()], node: 0,
            role: *role,
            name: (h >> 8) as usize % crate::RESIDENT_NAMES.len(),
            variant: (h >> 20) as usize % 6,
            pick: (h >> 32) as usize, age: *age,
        });
    }
    // Fase 4: 4 warga bernama kota Limboto di AKHIR daftar
    // (indeks sosial lama tidak bergeser): 2 pedagang toko
    // terpilih, guru Balai Kota, penjaga Masjid Agung.
    if w.big {
        let limboto_shops: Vec<Building> = shops.iter().copied()
            .filter(|b| (b.x + 2626).pow(2) + (b.y + 1072).pow(2)
                        <= 348 * 348).collect();
        let homes = [
            limboto_shops.get(1).map_or((-2626, -1072),
                |b| door_south(b)),
            limboto_shops.get(2).map_or((-2626, -1072),
                |b| door_south(b)),
            (-2586, -1096), (-2626, -1094)];
        for (k, (role, age)) in
            [(5usize, 0u8), (5, 0), (2, 0), (3, 2)]
                .iter().enumerate() {
            let h = h0 ^ 0xF45E_4000 ^ (k as u64) * 0x9E37;
            out.push(VillagerSeed {
                home: homes[k], node: 1, role: *role,
                name: (h >> 8) as usize
                    % crate::RESIDENT_NAMES.len(),
                variant: (h >> 20) as usize % 6,
                pick: (h >> 32) as usize, age: *age,
            });
        }
        // Fase 5: 3 warga bernama Kayubulan + 3 Pentadio
        // Barat di AKHIR daftar (indeks sosial lama tetap):
        // pedagang warung terpilih, guru/penjaga masjid,
        // nelayan danau Pentadio.
        for (node, cx, cy, roles) in [
            (2usize, -2295, -648, [(5usize, 0u8), (2, 0), (3, 2)]),
            (3usize, 1002, -181, [(1usize, 0u8), (5, 0), (3, 2)]),
        ] {
            let node_shops: Vec<Building> = shops.iter().copied()
                .filter(|b| w.nodes.iter().enumerate()
                    .min_by_key(|&(_, &(nx, ny, _))|
                        (b.x - nx).pow(2) + (b.y - ny).pow(2))
                    .map_or(0, |(i, _)| i + 1) == node).collect();
            let homes = [
                node_shops.get(1).or_else(|| node_shops.first())
                    .map_or((cx, cy), |b| door_south(b)),
                (cx, cy), (cx, cy - 21)];
            for (k, (role, age)) in roles.iter().enumerate() {
                let h = h0 ^ 0xF45E_5000 ^ ((node as u64) << 8)
                    ^ (k as u64) * 0x9E37;
                out.push(VillagerSeed {
                    home: homes[k], node, role: *role,
                    name: (h >> 8) as usize
                        % crate::RESIDENT_NAMES.len(),
                    variant: (h >> 20) as usize % 6,
                    pick: (h >> 32) as usize, age: *age,
                });
            }
        }
        // Fase 6: 3 warga bernama Telaga di AKHIR daftar
        // (indeks sosial lama tetap): pedagang warung
        // terpilih, petani sawah koridor, penjaga masjid.
        let telaga_shops: Vec<Building> = shops.iter().copied()
            .filter(|b| w.nodes.iter().enumerate()
                .min_by_key(|&(_, &(nx, ny, _))|
                    (b.x - nx).pow(2) + (b.y - ny).pow(2))
                .map_or(0, |(i, _)| i + 1) == 5).collect();
        let homes = [
            telaga_shops.get(1).or_else(|| telaga_shops.first())
                .map_or((1750, -1550), |b| door_south(b)),
            (1750, -1550), (1750, -1571)];
        for (k, (role, age)) in
            [(5usize, 0u8), (0, 0), (3, 2)].iter().enumerate() {
            let h = h0 ^ 0xF45E_6000 ^ (k as u64) * 0x9E37;
            out.push(VillagerSeed {
                home: homes[k], node: 5, role: *role,
                name: (h >> 8) as usize
                    % crate::RESIDENT_NAMES.len(),
                variant: (h >> 20) as usize % 6,
                pick: (h >> 32) as usize, age: *age,
            });
        }
    }
    out
}
