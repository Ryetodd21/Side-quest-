// Optimasi murni tanpa dependensi (ARCHITECTURE §5/§7/§13):
// simulation LOD, prioritas chunk, dan preset kualitas untuk
// renderer wgpu game utama. Tidak memakai tipe wgpu/winit
// supaya aturan prioritas/LOD bisa dites murni.

// ---- Simulation LOD (§7) ----
// Radius/periode pilihan agent (user tidak menentukan angka):
// Near <=24 m tiap frame; Mid <=48 m tiap 6 frame; Far <=80 m
// tiap 12 frame (PS2 agresif: dekat terlihat tetap penuh,
// jauh tetap bergerak dt terakumulasi, dorman >80 m) (dt terakumulasi, jadi kecepatan/timer jadwal
// kira-kira sama -- steering/separasi yang disampel lebih
// jarang bisa membuat jalur/posisi drift dari hasil Near,
// bukan identik); Dormant >80 m = jalur lama npc_far_lod_step
// (skip + teleport fase), bukan di sini, dan gerbang Dormant
// itu jalan SEBELUM force_near di pemanggil: force_near
// (bandit/tempur/dialog/quest/status) hanya menang di
// <=80 m, di atasnya semua Dormant + status dibersihkan.
// Batas inklusif di tingkat yang lebih dekat.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SimLod { Near, Mid, Far, Dormant }
pub(crate) const SIM_NEAR_M: f32 = 24.0;
pub(crate) const SIM_MID_M: f32 = 48.0;
pub(crate) const SIM_FAR_M: f32 = 80.0;
pub(crate) fn sim_lod(dist_m: f32, force_near: bool) -> SimLod {
    if force_near || !(dist_m > SIM_NEAR_M) { SimLod::Near }
    else if dist_m <= SIM_MID_M { SimLod::Mid }
    else if dist_m <= SIM_FAR_M { SimLod::Far }
    else { SimLod::Dormant }
}
pub(crate) fn sim_period(lod: SimLod) -> u64 {
    match lod { SimLod::Near | SimLod::Dormant => 1,
                SimLod::Mid => 6, SimLod::Far => 12 }
}
/// Giliran deterministik: indeks menyebar rata dalam periode,
/// jadi warga Mid/Far tidak menumpuk di frame yang sama.
pub(crate) fn sim_step_due(frame: u64, index: usize, lod: SimLod)
    -> bool {
    let p = sim_period(lod);
    p <= 1 || (frame + index as u64) % p == 0
}
/// dt langkah throttled: akumulasi frame yang dilewati + frame
/// ini, dibatasi 0,45 dtk supaya hitch/teleport tidak membuat
/// satu langkah gerak raksasa menembus dinding/arrival radius.
pub(crate) fn sim_acc_dt(acc: f32, dt: f32) -> f32 {
    (acc.max(0.0) + dt.max(0.0)).min(0.45)
}
/// Budget langkah sim damai per frame (PS2): hostile/fokus
/// tidak pernah ditunda, damai selebihnya dt terakumulasi
/// ke frame berikut. Batas keras CPU sim/frame.
pub(crate) const SIM_STEP_BUDGET: usize = 20;
pub(crate) const CROWD_STEP_BUDGET: usize = 24;
pub(crate) fn sim_budget_take(used: usize, force: bool,
        budget: usize) -> bool {
    force || used < budget
}

// ---- Prioritas chunk (§5) ----
// Skor lebih kecil dibangun/di-upload lebih dulu. Chunk 3x3
// sekitar fokus selalu sebelum cincin luar (lubang dekat
// pemain paling buruk); di dalam tingkatnya: jarak pusat
// chunk dikurangi bonus arah pandang (maks 12 m -- sengaja
// di bawah setengah chunk utama supaya chunk jauh searah
// pandang tidak menyalip chunk dekat di luar pandang yang
// masih di dalam fog) dan bonus lead kecepatan (proyeksi
// kecepatan m/dtk x 2 dtk, di-clamp +-32 m; clamp itu hanya
// tercapai sesaat saat dash ~24 m/dtk, lead nyata jalan/
// sprint/perahu <=~10 m). Bobot pilihan agent. view/vel
// bidang tanah: x timur, y selatan (sama sumbu chunk cx/cy).
// chunk_m = sisi chunk pemanggil (utama 32, spike 16):
// jarak skor dalam meter nyata kedua renderer.
pub(crate) fn chunk_priority_score(dx: i32, dy: i32,
    view: (f32, f32), vel_mps: (f32, f32), chunk_m: f32) -> f32 {
    let chunk_m = if chunk_m.is_finite() && chunk_m > 0.0 {
        chunk_m } else { 32.0 };
    let (cx, cy) = (dx as f32 * chunk_m, dy as f32 * chunk_m);
    let dist = (cx * cx + cy * cy).sqrt();
    let tier = if dx.abs() <= 1 && dy.abs() <= 1 { 0.0 }
               else { 10_000.0 };
    if dist < 0.001 { return tier; }
    let (ux, uy) = (cx / dist, cy / dist);
    let vl = (view.0 * view.0 + view.1 * view.1).sqrt();
    let view_dot = if vl > 0.001 {
        ((ux * view.0 + uy * view.1) / vl).clamp(-1.0, 1.0)
    } else { 0.0 };
    let lead = ((ux * vel_mps.0 + uy * vel_mps.1) * 2.0)
        .clamp(-32.0, 32.0);
    tier + dist - 12.0 * view_dot - lead
}
/// Urutan bangun (2r+1)x(2r+1) di sekitar fokus menurut
/// skor di atas; seri dipecah (dy, dx) supaya deterministik
/// antar-run. radius di-clamp 1..4 (preset kualitas Fase 2:
/// Rendah 2, Sedang 3, Tinggi 4).
pub(crate) fn chunk_priority_order_radius(fcx: i32, fcy: i32,
    view: (f32, f32), vel_mps: (f32, f32), chunk_m: f32,
    radius: i32) -> Vec<(i32, i32)> {
    let mut v = Vec::new();
    chunk_priority_order_into(fcx, fcy, view, vel_mps,
                              chunk_m, radius, &mut v);
    v
}
/// Sama, ke buffer pemanggil yang dipakai ulang antar-frame
/// (jalur render tidak mengalokasi Vec tiap frame).
pub(crate) fn chunk_priority_order_into(fcx: i32, fcy: i32,
    view: (f32, f32), vel_mps: (f32, f32), chunk_m: f32,
    radius: i32, v: &mut Vec<(i32, i32)>) {
    let r = radius.clamp(1, 4);
    v.clear();
    for dy in -r..=r { for dx in -r..=r { v.push((dx, dy)); } }
    v.sort_by(|a, b| {
        chunk_priority_score(a.0, a.1, view, vel_mps, chunk_m)
            .total_cmp(&chunk_priority_score(b.0, b.1, view,
                                             vel_mps, chunk_m))
            .then(a.1.cmp(&b.1)).then(a.0.cmp(&b.0))
    });
    for e in v.iter_mut() { *e = (fcx + e.0, fcy + e.1); }
}
/// Urutan bangun 7x7 (radius 3, preset Sedang/spike wgpu).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn chunk_priority_order(fcx: i32, fcy: i32,
    view: (f32, f32), vel_mps: (f32, f32), chunk_m: f32)
    -> [(i32, i32); 49] {
    let v = chunk_priority_order_radius(fcx, fcy, view,
        vel_mps, chunk_m, 3);
    let mut out = [(0i32, 0i32); 49];
    out.copy_from_slice(&v);
    out
}

// ---- Preset kualitas (Fase 2, ARCHITECTURE §10) ----
// Angka pilihan agent (user tidak menentukan): Sedang =
// perilaku sebelum preset PERSIS (chunk 7x7, fog 30..68,
// partikel 420, hewan 64) dan default Android, jadi HP yang
// sudah jalan tidak berubah. Rendah untuk HP lemah: chunk
// 5x5 + fog lebih pendek + cap lebih kecil. Tinggi default
// Linux/desktop: chunk 9x9 + fog lebih jauh + cap lebih
// besar. Preset hanya visual/perf: gameplay, spawn, damage,
// dan save progres tidak berubah di preset mana pun.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct QualityPreset {
    pub(crate) chunk_radius: i32, // chunk dari fokus (2=5x5)
    pub(crate) fog_near: f32,
    pub(crate) fog_far: f32,
    pub(crate) env_cap: usize,    // cap partikel lingkungan
    pub(crate) animal_cap: usize, // cap hewan tergambar
    // Cascaded shadow map directional adaptasi Bevy (angka
    // agent): resolusi per cascade (atlas = res x cascades),
    // jumlah cascade, radius maksimum dari fokus (m), tap
    // PCF/sisi. Cascade dekat texelnya rapat, jauh longgar;
    // di luar radius shadow memudar ke ambient.
    pub(crate) shadow_res: u32,
    pub(crate) shadow_cascades: u32,
    pub(crate) shadow_radius: f32,
    pub(crate) shadow_pcf: u32,
    // Skala render internal (angka agent, bukti HP
    // 2026-12-17 GPU-bound 88/60 ms): frame digambar ke
    // target lebih kecil lalu di-upscale nearest (pixel
    // art tetap tegas, HUD/koordinat sentuh logis utuh).
    // 1.0 = resolusi penuh.
    pub(crate) render_scale: f32,
}
pub(crate) const QUALITY_RENDAH: u8 = 0;
pub(crate) const QUALITY_SEDANG: u8 = 1;
pub(crate) const QUALITY_TINGGI: u8 = 2;
pub(crate) fn quality_clamp(q: u8) -> u8 { q.min(QUALITY_TINGGI) }
pub(crate) fn quality_preset(q: u8) -> QualityPreset {
    match quality_clamp(q) {
        QUALITY_RENDAH => QualityPreset {
            chunk_radius: 2, fog_near: 24.0, fog_far: 52.0,
            env_cap: 180, animal_cap: 32,
            shadow_res: 384, shadow_cascades: 2,
            shadow_radius: 24.0, shadow_pcf: 2,
            render_scale: 0.80 },
        QUALITY_TINGGI => QualityPreset {
            chunk_radius: 4, fog_near: 38.0, fog_far: 84.0,
            env_cap: 640, animal_cap: 96,
            shadow_res: 768, shadow_cascades: 4,
            shadow_radius: 50.0, shadow_pcf: 4,
            render_scale: 0.95 },
        _ => QualityPreset {
            chunk_radius: 3, fog_near: 30.0, fog_far: 68.0,
            env_cap: 420, animal_cap: 64,
            shadow_res: 640, shadow_cascades: 3,
            shadow_radius: 36.0, shadow_pcf: 3,
            render_scale: 0.88 },
    }
}
/// Fraksi scatter kecil (rumput/bunga/semak/padi chunk)
/// yang dipertahankan pada jarak kamera d meter.
/// Koreksi user: jauh terlihat BANYAK, dekat SEDIKIT, dan
/// patokannya yang sedikit (dekat) -- density jauh
/// diturunkan menyamai dekat, BUKAN dekat ditambah.
/// Okupansi layar tuft ~ keep(d) * d (area tanah per
/// piksel layar tumbuh ~d^3 di bidang miring, area tuft
/// menyusut 1/d^2), jadi keep lama (penuh s/d 14 m)
/// membuat jauh 2-3x lebih padat di layar daripada
/// dekat 6 m. Kurva baru keep = 7/d sesudah 7 m membuat
/// okupansi layar rata ~konstan = patokan dekat, lalu
/// memudar ke nol di 52 m. Shader meniru persis + dither
/// per piksel layar (tanaman larut, tidak pop).
pub(crate) fn scatter_lod_keep(d: f32) -> f32 {
    if !d.is_finite() || d <= 7.0 { return 1.0; }
    if d >= 52.0 { return 0.0; }
    let keep = 7.0 / d;
    if d > 38.0 { keep * (52.0 - d) / 14.0 } else { keep }
}
/// Okupansi layar relatif scatter pada jarak d terhadap
/// patokan dekat 6 m (model keep*d di atas): tes
/// memastikan jauh tidak lebih padat dari dekat.
pub(crate) fn scatter_screen_density(d: f32) -> f32 {
    if !d.is_finite() || d <= 0.0 { return 1.0; }
    scatter_lod_keep(d) * d / 6.0
}
/// Vegetasi murah: tanaman scatter dipertahankan utuh
/// (collapse per tanaman di vertex shader, bukan dither
/// piksel yang tetap meraster semua quad). Kurva keep
/// sama scatter_lod_keep: dekat penuh = patokan sedikit,
/// jauh turun, nol di 52 m. hash01 stabil per tanaman.
pub(crate) fn veg_plant_keep(d: f32, hash01: f32) -> bool {
    hash01.is_finite() && hash01 < scatter_lod_keep(d)
}
/// Bobot wind vertex: akar (height_frac 0) diam persis,
/// ujung (1) penuh, kuadrat supaya pangkal tidak geser.
pub(crate) fn veg_wind_weight(height_frac: f32) -> f32 {
    if !height_frac.is_finite() { return 0.0; }
    let h = height_frac.clamp(0.0, 1.0);
    h * h
}
/// Shadow vegetasi hanya dekat (dalam radius cascade
/// terkecil yang berguna); scatter flag8 tidak cast sama
/// sekali, pohon LOD1 cast impostor, HLOD tidak cast.
pub(crate) fn veg_shadow_near(d: f32) -> bool {
    d.is_finite() && d <= 36.0
}
/// Tier LOD entitas orang: 0 penuh <=30 m, 1 siluet
/// sederhana 30-55 m, 2 tidak digambar >55 m (dulu voxel
/// penuh sampai 70 m: jauh padat + mahal).
pub(crate) fn person_lod(d_m: f32, fog_far: f32) -> u8 {
    // hilang hanya sesudah 55 m DAN fog sudah menelan
    // sebagian besar siluet (Tinggi fog 84: sampai 71 m)
    let far = (fog_far * 0.85).max(55.0);
    if d_m.is_nan() || d_m <= 30.0 { 0 }
    else if d_m <= far { 1 } else { 2 }
}
/// LOD orang per Grafis: jarak rig penuh Rendah lebih
/// pendek (siluet lebih awal), Tinggi lebih jauh; hilang
/// tetap sesudah fog menelan (person_lod).
/// Chunk LOD jauh: jarak titik terdekat chunk ke kamera
/// melewati ambang Grafis -> tier detail (scatter, cakram
/// kontak, prop, pohon/rumah penuh) tidak dikirim ke GPU,
/// diganti tier sederhana se-siluet. Angka agent: Rendah
/// lebih awal; scatter dither sudah memudar 38-52 m jadi
/// transisi di ambang ini nyaris tak terlihat, density
/// dekat (patokan sedikit) tidak berubah sama sekali.
pub(crate) fn chunk_lod_far(nearest_m: f32, grafis: u8) -> bool {
    let t = match quality_clamp(grafis) {
        QUALITY_RENDAH => 36.0, QUALITY_TINGGI => 52.0,
        _ => 44.0 };
    nearest_m.is_finite() && nearest_m > t
}
/// Hierarki LOD/HLOD cell (sebelum pipeline): 0 detail
/// dekat (chunk penuh), 1 sederhana (chunk tier jauh),
/// 2 HLOD sector 256 m gabungan (terrain+bangunan+pohon
/// impostor, 1 draw/sector, tanpa shadow). Ambang LOD0 =
/// ambang lama chunk_lod_far (density dekat patokan tidak
/// berubah); LOD1 sampai fog chunk; HLOD sesudahnya.
pub(crate) fn lod_thresholds(grafis: u8) -> (f32, f32) {
    match quality_clamp(grafis) {
        QUALITY_RENDAH => (36.0, 90.0),
        QUALITY_TINGGI => (52.0, 150.0),
        _ => (44.0, 120.0),
    }
}
pub(crate) fn lod_tier(nearest_m: f32, grafis: u8) -> u8 {
    if !nearest_m.is_finite() { return 0; }
    let (t0, t1) = lod_thresholds(grafis);
    if nearest_m <= t0 { 0 } else if nearest_m <= t1 { 1 } else { 2 }
}
/// Hysteresis anti-pop: naik tier di ambang+6 m, turun di
/// ambang-6 m; bolak-balik di batas tidak berkedip.
pub(crate) fn lod_tier_hyst(prev: u8, nearest_m: f32,
                             grafis: u8) -> u8 {
    if !nearest_m.is_finite() { return 0; }
    let (t0, t1) = lod_thresholds(grafis);
    let h = 6.0;
    match prev {
        0 if nearest_m <= t0 + h => 0,
        1 if nearest_m > t0 - h && nearest_m <= t1 + h => 1,
        2 if nearest_m > t1 - h => 2,
        _ => lod_tier(nearest_m, grafis),
    }
}
/// Shadow per tier: LOD0 cast detail, LOD1 cast geometri
/// sederhana saja, HLOD tidak cast sama sekali.
pub(crate) fn lod_casts_shadow(tier: u8) -> bool { tier < 2 }
/// Jarak pandang HLOD horizon per Grafis (fog material);
/// cull chunk detail tetap fog chunk lama.
pub(crate) fn hlod_view_m(grafis: u8) -> f32 {
    match quality_clamp(grafis) {
        QUALITY_RENDAH => 320.0, QUALITY_TINGGI => 560.0,
        _ => 440.0,
    }
}
pub(crate) fn person_lod_grafis(d_m: f32, fog_far: f32,
                                grafis: u8) -> u8 {
    let full = match quality_clamp(grafis) {
        QUALITY_RENDAH => 22.0, QUALITY_TINGGI => 38.0,
        _ => 30.0 };
    if d_m.is_nan() || d_m <= full { 0 }
    else if person_lod(d_m, fog_far) == 2 { 2 } else { 1 }
}
pub(crate) fn quality_name(q: u8) -> &'static str {
    match quality_clamp(q) {
        QUALITY_RENDAH => "Rendah",
        QUALITY_TINGGI => "Tinggi",
        _ => "Sedang",
    }
}
/// Default platform: desktop Tinggi, Android Sedang
/// (= perilaku lama). Save lama tanpa field kualitas
/// memakai default ini.
pub(crate) fn quality_default(desktop: bool) -> u8 {
    if desktop { QUALITY_TINGGI } else { QUALITY_SEDANG }
}
pub(crate) fn quality_next(q: u8) -> u8 {
    (quality_clamp(q) + 1) % 3
}

// ---- Pengaturan terpisah (perintah user 2026-12-17) ----
// Dulu satu preset `quality` mengikat chunk+grafis+
// partikel+shadow+cahaya. Kini tiap kategori sendiri:
// chunk/grafis/partikel/cahaya 0 Rendah 1 Sedang 2 Tinggi,
// shadow 0 Mati 1 Rendah 2 Sedang 3 Tinggi. Angka tiap
// kategori = potongan preset lama yang setara, jadi
// migrasi save lama (quality=q) menghasilkan perilaku
// PERSIS sama: semua kategori q, shadow q+1.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct GfxSettings {
    pub(crate) chunk: u8,
    pub(crate) grafis: u8,
    pub(crate) partikel: u8,
    pub(crate) shadow: u8, // 0 Mati .. 3 Tinggi
    pub(crate) cahaya: u8,
}
impl GfxSettings {
    pub(crate) fn migrate(quality: u8) -> GfxSettings {
        let q = quality_clamp(quality);
        GfxSettings { chunk: q, grafis: q, partikel: q,
                      shadow: q + 1, cahaya: q }
    }
    pub(crate) fn clamped(self) -> GfxSettings {
        GfxSettings {
            chunk: quality_clamp(self.chunk),
            grafis: quality_clamp(self.grafis),
            partikel: quality_clamp(self.partikel),
            shadow: self.shadow.min(3),
            cahaya: quality_clamp(self.cahaya),
        }
    }
    pub(crate) fn default_platform(desktop: bool) -> GfxSettings {
        GfxSettings::migrate(quality_default(desktop))
    }
}
pub(crate) fn shadow_name(s: u8) -> &'static str {
    match s.min(3) {
        0 => "Mati", 1 => "Rendah", 3 => "Tinggi",
        _ => "Sedang",
    }
}
pub(crate) fn shadow_next(s: u8) -> u8 { (s.min(3) + 1) % 4 }
/// Chunk saja: radius + fog. Fog far selalu < jarak tepi
/// chunk terluar (radius*32+16) supaya horizon tidak
/// berlubang di kombinasi mana pun; skirt menutup sisanya.
pub(crate) fn chunk_preset(q: u8) -> (i32, f32, f32) {
    let p = quality_preset(q);
    (p.chunk_radius, p.fog_near, p.fog_far)
}
/// Grafis saja: skala render + cap hewan tergambar.
/// (Detail rig/animasi memakai nilai grafis langsung;
/// kepadatan rumput/scatter TIDAK ikut grafis: sama
/// semua preset acuan Rendah, perintah user.)
pub(crate) fn grafis_preset(q: u8) -> (f32, usize) {
    let p = quality_preset(q);
    (p.render_scale, p.animal_cap)
}
/// Partikel saja: cap partikel lingkungan (FX tempur
/// memakai nilai partikel langsung di sword_fx_*).
pub(crate) fn partikel_env_cap(q: u8) -> usize {
    quality_preset(q).env_cap
}
/// Shadow saja: None = mati total (renderer tidak
/// menggambar shadow pass dan shader tidak men-sample
/// atlas basi). Some = (res tile, cascade, radius, PCF)
/// setara preset lama shadow-1.
pub(crate) fn shadow_preset(s: u8)
    -> Option<(u32, u32, f32, u32)> {
    if s == 0 { return None; }
    let p = quality_preset(s.min(3) - 1);
    Some((p.shadow_res, p.shadow_cascades,
          p.shadow_radius, p.shadow_pcf))
}
/// Shadow lokal (spot/point) hanya bila shadow kategori
/// cukup tinggi: spot >= Sedang, point = Tinggi saja
/// (dulu gerbang tile 512/704 setara itu).
pub(crate) fn local_shadow_on(shadow: u8) -> (bool, bool) {
    (shadow >= 2, shadow >= 3)
}
/// Cahaya saja (angka agent): (jumlah point maks,
/// spot nyala, skala range point/spot, skala emissive).
/// Atenuasi radial linear smooth di shader TIDAK berubah
/// di tingkat mana pun (perintah user); yang berubah
/// hanya berapa lampu dihitung + jangkauannya.
pub(crate) fn cahaya_preset(q: u8) -> (usize, bool, f32, f32) {
    match quality_clamp(q) {
        QUALITY_RENDAH => (1, false, 0.75, 0.6),
        QUALITY_TINGGI => (4, true, 1.15, 1.0),
        _ => (2, true, 1.0, 0.85),
    }
}

// ---- Budget subsystem (Fase 2) ----
// Budget frame ms per subsystem untuk overlay perf (render =
// CPU submit saja, bukan GPU; begin_frame input/layout dan
// panel di luar draw_hud tidak terukur), target
// 60 FPS (16,7 ms) dengan headroom termal HP. AI adalah
// subset update dan chunk subset render, jadi budget TIDAK
// dijumlahkan: tiap baris dinilai sendiri lawan budgetnya.
// Angka pilihan agent; verdict HP lemah user yang menilai
// apakah budget ini realistis di perangkatnya.
pub(crate) const PERF_BUDGET_MS: [f32; 5] =
    [5.0, 2.0, 4.0, 6.0, 2.0]; // update, AI, chunk, render, UI
pub(crate) const PERF_LABELS: [&str; 5] =
    ["upd", "sim", "chunk", "submit", "ui"];
/// EMA sampel ms: nilai rusak (NaN/negatif) tidak meracuni
/// overlay; sampel dibatasi 100 ms seperti perf_ms frame.
pub(crate) fn perf_ema(prev: f32, sample_ms: f32) -> f32 {
    let prev = if prev.is_finite() && prev > 0.0 { prev } else { 0.0 };
    let s = if sample_ms.is_finite() {
        sample_ms.clamp(0.0, 100.0) } else { 0.0 };
    prev + (s - prev) * 0.08
}

// ---- NPC PS2: label + spatial hash + cap aktif ----
// Label nama hanya NPC relevan: maks 6 terdekat <=12 m,
// NPC fokus interaksi selalu tampil. Anti label bertumpuk
// seperti screenshot Balai Dermaga.
pub(crate) const NPC_LABEL_MAX: usize = 6;
pub(crate) const NPC_LABEL_M: f32 = 12.0;
pub(crate) fn npc_label_pick(dist_m: &[f32],
        focus: Option<usize>) -> Vec<bool> {
    let mut order: Vec<usize> = (0..dist_m.len())
        .filter(|&i| dist_m[i].is_finite()
            && dist_m[i] <= NPC_LABEL_M).collect();
    if order.len() > NPC_LABEL_MAX {
        order.select_nth_unstable_by(NPC_LABEL_MAX - 1,
            |&a, &b| dist_m[a].total_cmp(&dist_m[b])
                .then(a.cmp(&b)));
        order.truncate(NPC_LABEL_MAX);
    }
    let mut show = vec![false; dist_m.len()];
    for &i in order.iter().take(NPC_LABEL_MAX) { show[i] = true; }
    if let Some(f) = focus { if f < show.len() { show[f] = true; } }
    show
}
/// Spatial hash sel 2 m: tetangga separasi hanya dari sel
/// sendiri + 8 sekitar, bukan pindai semua NPC.
pub(crate) fn npc_hash_cell(x_m: f32, y_m: f32) -> (i32, i32) {
    ((x_m / 2.0).floor() as i32, (y_m / 2.0).floor() as i32)
}
/// Indeks hash sungguhan: bangun sekali/frame, query
/// tetangga hanya 9 sel sekitar (dulu pindai semua sel
/// per NPC = O(n^2) menyamar spatial hash).
pub(crate) fn npc_hash_build(cells: &[(i32, i32)])
    -> std::collections::HashMap<(i32, i32), Vec<usize>> {
    let mut map: std::collections::HashMap<(i32, i32),
        Vec<usize>> = std::collections::HashMap::new();
    for (i, &c) in cells.iter().enumerate() {
        map.entry(c).or_default().push(i);
    }
    map
}
pub(crate) fn npc_hash_neighbors_into(
        map: &std::collections::HashMap<(i32, i32),
            Vec<usize>>,
        cells: &[(i32, i32)], i: usize,
        out: &mut Vec<usize>) {
    out.clear();
    if i >= cells.len() { return; }
    let (cx, cy) = cells[i];
    for dy in -1..=1 { for dx in -1..=1 {
        if let Some(v) = map.get(&(cx + dx, cy + dy)) {
            out.extend(v.iter().copied().filter(|&j| j != i));
        }
    } }
}
/// Cap NPC aktif penuh per frame (PS2): Near diurut jarak,
/// selebihnya turun Mid. Hostile/fokus tidak pernah diturunkan.
pub(crate) const NPC_ACTIVE_CAP: usize = 16;
pub(crate) fn npc_active_rank(dist_m: &[f32],
        force: &[bool]) -> Vec<bool> {
    let mut order: Vec<usize> = (0..dist_m.len())
        .filter(|&i| !force.get(i).copied().unwrap_or(false)
            && dist_m[i].is_finite()).collect();
    if order.len() > NPC_ACTIVE_CAP {
        order.select_nth_unstable_by(NPC_ACTIVE_CAP - 1,
            |&a, &b| dist_m[a].total_cmp(&dist_m[b])
                .then(a.cmp(&b)));
        order.truncate(NPC_ACTIVE_CAP);
    }
    let mut full = vec![false; dist_m.len()];
    for i in 0..dist_m.len() {
        if force.get(i).copied().unwrap_or(false) { full[i] = true; }
    }
    for &i in order.iter().take(NPC_ACTIVE_CAP) { full[i] = true; }
    full
}
/// Offset slot titik kumpul NPC (meter): golden-angle,
/// radius 2,2..8,8 m deterministik per pick.
pub(crate) fn npc_slot_offset(pick: usize) -> (f32, f32) {
    let ang = pick as f32 * 2.399_963;
    let rad = 2.2 + (pick % 7) as f32 * 1.1;
    (ang.cos() * rad, ang.sin() * rad)
}

// ---- Engine/wgpu: dynamic resolution adaptif ----
// Faktor terhadap render-scale preset Grafis. Frame EMA
// >22 ms turun 0,05 (min 0,70 = piksel 49% dari preset),
// <13 ms naik 0,025 sampai 1,0. Hysteresis anti osilasi.
pub(crate) fn dyn_res_step(cur: f32, ema_ms: f32) -> f32 {
    let cur = if cur.is_finite() { cur.clamp(0.70, 1.0) }
        else { 1.0 };
    if !ema_ms.is_finite() || ema_ms <= 0.0 { return cur; }
    if ema_ms > 22.0 { (cur - 0.05).max(0.70) }
    else if ema_ms < 13.0 { (cur + 0.025).min(1.0) }
    else { cur }
}

// ---- Crowd PS2: banyak NPC terlihat, budget CPU tetap ----
// FSM 2 state (idle/jalan waypoint), tick bergilir per
// jarak, persepsi pemain berkala, fisik lingkaran separasi
// spatial hash, dorman >80 m. Pool tetap, tanpa alokasi
// per frame di jalur crowd.
pub(crate) const CROWD_PER_NODE: usize = 24;
// kuota warga latar per node peta 1:1: Limboto kota 36,
// Kayubulan/Pentadio Barat/Telaga 30, node lain 24 (AI
// ringan PS2; budget sim tetap membatasi langkah/frame).
pub(crate) fn crowd_quota(ni: usize, nodes: usize) -> usize {
    if nodes != 9 { CROWD_PER_NODE }
    else if ni == 0 { CROWD_PER_NODE + 12 }
    else if ni <= 2 || ni == 4 { CROWD_PER_NODE + 6 }
    else { CROWD_PER_NODE }
}
pub(crate) const CROWD_VISIBLE_CAP: usize = 96;
pub(crate) fn crowd_period(dist_m: f32) -> u64 {
    if dist_m <= 24.0 { 3 }
    else if dist_m <= 48.0 { 8 }
    else if dist_m <= 80.0 { 16 }
    else { 0 } // dorman
}
/// Satu langkah FSM crowd murni (meter). state 0 idle,
/// 1 jalan ke waypoint. Mengembalikan (pos, state, timer).
pub(crate) fn crowd_step(pos: (f32, f32), target: (f32, f32),
        state: u8, timer: f32, dt: f32, speed: f32)
        -> ((f32, f32), u8, f32) {
    let dt = dt.clamp(0.0, 0.45);
    if state == 0 {
        let t = timer - dt;
        return (pos, if t <= 0.0 { 1 } else { 0 }, t);
    }
    let (dx, dy) = (target.0 - pos.0, target.1 - pos.1);
    let d = (dx * dx + dy * dy).sqrt();
    let step = speed.max(0.0) * dt;
    if d <= step.max(0.05) {
        (target, 0, 2.0 + (target.0.abs() % 5.0))
    } else {
        ((pos.0 + dx / d * step, pos.1 + dy / d * step),
         1, timer)
    }
}
/// Tick crowd per frame untuk N NPC tersebar tier: bukti
/// budget tetap walau jumlah naik (time-slicing).
pub(crate) fn crowd_ticks_per_frame(n: usize) -> f32 {
    // asumsi sebaran: 1/4 dekat /3, 1/4 tengah /8,
    // 1/4 jauh /16, 1/4 dorman 0
    let q = n as f32 / 4.0;
    q / 3.0 + q / 8.0 + q / 16.0
}
