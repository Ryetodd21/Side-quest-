// Optimasi murni tanpa dependensi (ARCHITECTURE §5/§7/§13):
// simulation LOD, prioritas chunk, budget upload, dan format mesh
// bersama renderer. File ini di-include apa adanya oleh spike-wgpu
// (#[path]) supaya batas MeshData/prioritasnya SATU sumber, bukan
// salinan yang bisa menyimpang; karena itu tidak boleh memakai
// tipe macroquad/wgpu. Game utama tetap macroquad: wgpu belum
// masuk Cargo utama dan gate HP spike belum lulus.

// ---- Simulation LOD (§7) ----
// Radius/periode pilihan agent (user tidak menentukan angka):
// Near <=40 m tiap frame; Mid <=64 m tiap 4 frame; Far <=95 m
// tiap 8 frame (dt terakumulasi, jadi kecepatan/timer jadwal
// kira-kira sama -- steering/separasi yang disampel lebih
// jarang bisa membuat jalur/posisi drift dari hasil Near,
// bukan identik); Dormant >95 m = jalur lama npc_far_lod_step
// (skip + teleport fase), bukan di sini, dan gerbang Dormant
// itu jalan SEBELUM force_near di pemanggil: force_near
// (bandit/tempur/dialog/quest/status) hanya menang di
// <=95 m, di atasnya semua Dormant + status dibersihkan.
// Batas inklusif di tingkat yang lebih dekat.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SimLod { Near, Mid, Far, Dormant }
pub(crate) const SIM_NEAR_M: f32 = 40.0;
pub(crate) const SIM_MID_M: f32 = 64.0;
pub(crate) const SIM_FAR_M: f32 = 95.0;
pub(crate) fn sim_lod(dist_m: f32, force_near: bool) -> SimLod {
    if force_near || !(dist_m > SIM_NEAR_M) { SimLod::Near }
    else if dist_m <= SIM_MID_M { SimLod::Mid }
    else if dist_m <= SIM_FAR_M { SimLod::Far }
    else { SimLod::Dormant }
}
pub(crate) fn sim_period(lod: SimLod) -> u64 {
    match lod { SimLod::Near | SimLod::Dormant => 1,
                SimLod::Mid => 4, SimLod::Far => 8 }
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
/// Urutan bangun 7x7 di sekitar fokus menurut skor di atas;
/// seri dipecah (dy, dx) supaya deterministik antar-run.
pub(crate) fn chunk_priority_order(fcx: i32, fcy: i32,
    view: (f32, f32), vel_mps: (f32, f32), chunk_m: f32)
    -> [(i32, i32); 49] {
    let mut v = [(0i32, 0i32); 49];
    let mut i = 0;
    for dy in -3..=3 { for dx in -3..=3 {
        v[i] = (dx, dy); i += 1;
    }}
    v.sort_by(|a, b| {
        chunk_priority_score(a.0, a.1, view, vel_mps, chunk_m)
            .total_cmp(&chunk_priority_score(b.0, b.1, view,
                                             vel_mps, chunk_m))
            .then(a.1.cmp(&b.1)).then(a.0.cmp(&b.0))
    });
    v.map(|(dx, dy)| (fcx + dx, fcy + dy))
}

// ---- Budget upload (§13) ----
// Ambil item antrean (id, byte, skor) urut skor sampai budget
// byte frame habis. Item pertama SELALU diambil walau melebihi
// budget (termasuk budget 0): antrean tidak boleh macet oleh
// satu chunk raksasa. Item terambil dibuang dari antrean.
// Dipakai spike-wgpu + tes; game utama masih budget waktu 4 ms.
#[allow(dead_code)]
pub(crate) fn upload_take<T: Copy>(
    queue: &mut Vec<(T, usize, f32)>, budget_bytes: usize)
    -> Vec<T> {
    queue.sort_by(|a, b| a.2.total_cmp(&b.2));
    let mut taken = Vec::new();
    let mut spent = 0usize;
    while !queue.is_empty() {
        let bytes = queue[0].1;
        if !taken.is_empty()
            && spent.saturating_add(bytes) > budget_bytes {
            break;
        }
        spent = spent.saturating_add(bytes);
        taken.push(queue.remove(0).0);
    }
    taken
}

// ---- Format mesh bersama (§13) ----
// Batas renderer: posisi meter (x timur, y atas, z selatan),
// uv atlas, warna RGBA 0..1 (arsiran/bayangan), indeks u32
// (mesh utama u16 diperlebar saat konversi). Renderer apa pun
// (macroquad sekarang, wgpu spike) mengonsumsi bentuk ini;
// gameplay/PCG tidak tahu backend.
// SEAM ALPHA (wajib, dites): color[3] mesh dunia SELALU 0.
// Itu bukan transparansi: shader spike memakai alpha >0,5
// sebagai penanda vertex HUD (NDC), jadi alpha 1 dari tint
// macroquad akan salah digambar sebagai HUD. Cutout foliage
// datang dari alpha tekstur atlas, bukan alpha vertex;
// translusensi per-vertex (afterimage/kedip) tidak melewati
// batas ini. shared_mesh memaksa alpha 0, quad spike sama.
// Batas renderer: dipakai spike + converter/tes game utama.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(crate) struct SharedVertex {
    pub(crate) pos: [f32; 3],
    pub(crate) uv: [f32; 2],
    pub(crate) color: [f32; 4],
}
#[allow(dead_code)]
#[derive(Clone, Default, Debug)]
pub(crate) struct SharedMesh {
    pub(crate) vertices: Vec<SharedVertex>,
    pub(crate) indices: Vec<u32>,
}
#[allow(dead_code)]
impl SharedMesh {
    /// Byte GPU: vertex 36 B (9xf32) + indeks 4 B.
    pub(crate) fn byte_len(&self) -> usize {
        self.vertices.len() * 36 + self.indices.len() * 4
    }
    pub(crate) fn is_valid(&self) -> bool {
        self.indices.len() % 3 == 0
            && self.indices.iter()
                .all(|&i| (i as usize) < self.vertices.len())
            && self.vertices.iter().all(|v|
                v.pos.iter().chain(&v.uv).chain(&v.color)
                    .all(|x| x.is_finite()))
    }
}
