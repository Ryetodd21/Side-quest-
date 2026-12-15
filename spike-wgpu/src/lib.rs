//! Shell wgpu/winit Muse N One (fase 3 §13) — BUKAN game utama:
//! macroquad tetap default, gate HP belum lulus, sistem gameplay
//! (combat/NPC/quest/PCG dunia) belum migrasi. Yang dibuktikan
//! shell ini di crate terpisah: window Android/Linux, pemain
//! bergerak (WASD/panah, joystick+ tombol sentuh multi-touch,
//! gamepad joydev Linux + tombol gamepad Android via winit),
//! orbit mouse/sentuh/stik, streaming chunk 7x7 mengikuti pemain
//! (enqueue/drop berbudget byte, prioritas optim.rs bersama),
//! sprite hero billboard, HUD panel/teks alfanumerik/tombol,
//! save subset format sama game utama, audio bus + sintesis
//! SFX/musik via cpal (satu jalur render, tanpa bypass mute).
//! Cull frustum chunk; tanpa fog shader/fog cull.
//! Batching jujur: 1 draw indexed per chunk (+1 draw instanced
//! pohon per chunk berpohon + hero + HUD).
//! Backend: Vulkan dulu, GLES fallback (lihat `init_gpu`).
// File bersama game utama: bagian sim LOD dipakai main,
// shell memakai prioritas/upload/mesh — dead_code di sini
// bukan kode mati, melainkan sisi lain batas bersama.
#[allow(dead_code)]
#[path = "../../src/optim.rs"]
mod optim;
mod shell;
use shell::{Btn, Held, KeyAlias, Mixer, Pad, Player, Sfx,
            ShellSave, TouchPad};
use optim::{chunk_priority_score, upload_take, SharedMesh,
            SharedVertex};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex { pos: [f32; 3], uv: [f32; 2], col: [f32; 4] } // col.a: 0 = mesh dunia, 1 = HUD (NDC); seam optim.rs
impl From<SharedVertex> for Vertex {
    fn from(v: SharedVertex) -> Self {
        Vertex { pos: v.pos, uv: v.uv, col: v.color }
    }
}
/// Instance pohon/prop: offset xyz + skala seragam.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Instance { off: [f32; 3], scale: f32 }
type ChunkId = (i32, i32);
const CHUNK_TILES: i32 = 16; // meter per sisi chunk shell
const UPLOAD_BUDGET: usize = 192 * 1024; // byte/frame, pilihan agent

const SHADER: &str = r#"
struct U { mvp: mat4x4<f32> }
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;
struct Vs { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) col: vec4<f32> }
@vertex fn vs(@location(0) pos: vec3<f32>, @location(1) uv: vec2<f32>, @location(2) col: vec4<f32>,
               @location(3) inst: vec4<f32>) -> Vs {
    var o: Vs;
    let world = pos * inst.w + inst.xyz;
    o.p = select(u.mvp * vec4<f32>(world, 1.0), vec4<f32>(pos.xy, 0.0, 1.0), col.a > 0.5);
    o.uv = uv; o.col = col; return o;
}
@fragment fn fs(v: Vs) -> @location(0) vec4<f32> {
    let t = textureSample(atlas, samp, v.uv);
    if (t.a < 0.5) { discard; } // cutout sprite hero
    return vec4<f32>(t.rgb * v.col.rgb, 1.0);
}"#;

// Atlas prosedural 6 tile 32px: rumput, tanah, batu, daun,
// putih(HUD), sprite hero (alpha cutout). Palet terbatas +
// pola hash deterministik, nearest-neighbor (Codixel).
const ATLAS_W: u32 = 192;
fn atlas_rgba() -> Vec<u8> {
    let pal: [[u8; 3]; 5] = [[86,168,64],[121,85,52],[128,128,136],[46,116,52],[255,255,255]];
    let dark: [[u8; 3]; 5] = [[62,132,46],[94,64,38],[98,98,106],[32,88,38],[255,255,255]];
    let mut px = vec![0u8; (ATLAS_W * 32 * 4) as usize];
    for tile in 0..5 { for y in 0..32 { for x in 0..32 {
        let h = (((x / 4) * 374761393 + (y / 4) * 668265263 + tile * 974634) >> 13) & 3; // klaster 4px, bukan noise per-piksel
        let c = if h == 0 { dark[tile] } else { pal[tile] };
        let i = ((y * ATLAS_W as usize) + tile * 32 + x) * 4;
        px[i..i + 3].copy_from_slice(&c); px[i + 3] = 255;
    }}}
    // Sprite hero tile 5: samurai chibi blok warna (placeholder
    // shell, bukan aset final Codixel): rambut, wajah, kimono
    // teal, sabuk, kaki, katana diagonal. Sisanya transparan.
    let rect = |px: &mut Vec<u8>, x0: usize, y0: usize,
                    x1: usize, y1: usize, c: [u8; 3]| {
        for y in y0..y1 { for x in x0..x1 {
            let i = ((y * ATLAS_W as usize) + 5 * 32 + x) * 4;
            px[i..i + 3].copy_from_slice(&c); px[i + 3] = 255;
        }}
    };
    rect(&mut px, 11, 1, 21, 6, [38, 32, 40]);    // rambut
    rect(&mut px, 12, 6, 20, 11, [240, 196, 160]); // wajah
    rect(&mut px, 13, 8, 15, 9, [30, 26, 30]);    // mata
    rect(&mut px, 17, 8, 19, 9, [30, 26, 30]);
    rect(&mut px, 10, 11, 22, 22, [28, 122, 128]); // kimono teal
    rect(&mut px, 10, 11, 14, 22, [22, 96, 102]);  // bayangan kiri
    rect(&mut px, 15, 11, 17, 17, [238, 232, 214]); // kerah
    rect(&mut px, 10, 17, 22, 19, [146, 44, 44]);  // sabuk merah
    rect(&mut px, 8, 12, 10, 19, [28, 122, 128]);  // lengan
    rect(&mut px, 22, 12, 24, 19, [28, 122, 128]);
    rect(&mut px, 11, 22, 15, 30, [44, 48, 66]);   // kaki
    rect(&mut px, 17, 22, 21, 30, [44, 48, 66]);
    rect(&mut px, 10, 30, 16, 32, [60, 44, 32]);   // sandal
    rect(&mut px, 16, 30, 22, 32, [60, 44, 32]);
    for i in 0..12 { // katana diagonal di tangan kanan
        rect(&mut px, 23 + i / 2, 18 - i, 25 + i / 2, 19 - i,
             [210, 218, 226]);
    }
    px
}
fn tile_uv(tile: usize) -> (f32, f32) { (tile as f32 / 6.0, (tile as f32 + 1.0) / 6.0) }

/// Quad indexed ke SharedMesh (format bersama optim.rs):
/// 4 vertex + 6 indeks, bukan 6 vertex duplikat.
fn quad(m: &mut SharedMesh, p: [[f32; 3]; 4], tile: usize,
        shade: f32) {
    let (u0, u1) = tile_uv(tile);
    let uv = [[u0, 1.0], [u1, 1.0], [u1, 0.0], [u0, 0.0]];
    let base = m.vertices.len() as u32;
    for i in 0..4 {
        m.vertices.push(SharedVertex { pos: p[i], uv: uv[i],
            color: [shade, shade, shade, 0.0] });
    }
    m.indices.extend_from_slice(
        &[base, base + 1, base + 2, base, base + 2, base + 3]);
}
fn height(x: i32, z: i32) -> i32 {
    2 + ((x as f32 * 0.35).sin() * 1.6 + (z as f32 * 0.28).cos() * 1.6 + 2.0) as i32
}
/// Puncak penghalang kamera shell di (x,z): tanah tile +
/// kanopi pohon instance deterministik yang sama dengan
/// generate_chunk (hash%61, kubus kanopi -0,4..1,4 diskala,
/// puncak 2,1*scale di atas tanah pohon).
fn obstacle_top(x: f32, z: f32) -> f32 {
    let mut top = height(x.floor() as i32,
                         z.floor() as i32) as f32;
    for tz in z.floor() as i32 - 1..=z.floor() as i32 + 1 {
        for tx in x.floor() as i32 - 1..=x.floor() as i32 + 1 {
            let hh = hash2(tx, tz);
            if hh % 61 != 0 { continue; }
            let scale = 0.85 + (hh % 5) as f32 * 0.12;
            let (x0, x1) = (tx as f32 - 0.4 * scale,
                            tx as f32 + 1.4 * scale);
            let (z0, z1) = (tz as f32 - 0.4 * scale,
                            tz as f32 + 1.4 * scale);
            if (x0..=x1).contains(&x)
                && (z0..=z1).contains(&z) {
                top = top.max(height(tx, tz) as f32
                              + 2.1 * scale);
            }
        }
    }
    top
}
/// Kubus penuh 6 muka di (x,y,z) ukuran s (geometri pohon).
fn cube(m: &mut SharedMesh, x: f32, y: f32, z: f32, s: f32,
        tile: usize) {
    quad(m, [[x, y + s, z], [x + s, y + s, z], [x + s, y + s, z + s], [x, y + s, z + s]], tile, 1.0);
    quad(m, [[x, y, z + s], [x + s, y, z + s], [x + s, y, z], [x, y, z]], tile, 0.45);
    quad(m, [[x, y, z + s], [x + s, y, z + s], [x + s, y + s, z + s], [x, y + s, z + s]], tile, 0.70);
    quad(m, [[x + s, y, z], [x, y, z], [x, y + s, z], [x + s, y + s, z]], tile, 0.86);
    quad(m, [[x + s, y, z], [x + s, y, z + s], [x + s, y + s, z + s], [x + s, y + s, z]], tile, 0.78);
    quad(m, [[x, y, z + s], [x, y, z], [x, y + s, z], [x, y + s, z + s]], tile, 0.62);
}
/// Geometri pohon sekali: batang tanah + kanopi daun; digambar
/// instanced per chunk (1 draw untuk semua pohon chunk itu).
fn tree_mesh() -> SharedMesh {
    let mut m = SharedMesh::default();
    cube(&mut m, 0.35, 0.0, 0.35, 0.3, 1); // batang
    cube(&mut m, -0.4, 0.3, -0.4, 1.8, 3); // kanopi
    m
}
fn hash2(x: i32, z: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374761393)
        ^ (z as u32).wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}
/// Satu chunk 16x16 dari koordinat dunia deterministik (seed =
/// posisi: chunk sama selalu mesh sama, sambungan antar-chunk
/// mulus karena tinggi tetangga dibaca dari dunia, bukan lokal).
/// Pohon dikembalikan sebagai instance, bukan dibakar ke mesh.
fn generate_chunk(id: ChunkId) -> (SharedMesh, Vec<Instance>) {
    let mut m = SharedMesh::default();
    let mut trees = Vec::new();
    let (ox, oz) = (id.0 * CHUNK_TILES, id.1 * CHUNK_TILES);
    for z in oz..oz + CHUNK_TILES { for x in ox..ox + CHUNK_TILES {
        let h = height(x, z);
        let (xf, zf, hf) = (x as f32, z as f32, h as f32);
        quad(&mut m, [[xf, hf, zf], [xf + 1.0, hf, zf], [xf + 1.0, hf, zf + 1.0], [xf, hf, zf + 1.0]], 0, 1.0);
        for (dx, dz, shade) in [(1, 0, 0.78f32), (-1, 0, 0.62), (0, 1, 0.70), (0, -1, 0.86)] {
            let nh = height(x + dx, z + dz);
            for y in nh.max(0)..h {
                let yf = y as f32;
                let p = match (dx, dz) {
                    (1, 0) => [[xf + 1.0, yf, zf], [xf + 1.0, yf, zf + 1.0], [xf + 1.0, yf + 1.0, zf + 1.0], [xf + 1.0, yf + 1.0, zf]],
                    (-1, 0) => [[xf, yf, zf + 1.0], [xf, yf, zf], [xf, yf + 1.0, zf], [xf, yf + 1.0, zf + 1.0]],
                    (0, 1) => [[xf + 1.0, yf, zf + 1.0], [xf, yf, zf + 1.0], [xf, yf + 1.0, zf + 1.0], [xf + 1.0, yf + 1.0, zf + 1.0]],
                    _ => [[xf, yf, zf], [xf + 1.0, yf, zf], [xf + 1.0, yf + 1.0, zf], [xf, yf + 1.0, zf]],
                };
                quad(&mut m, p, if y < h - 2 { 2 } else { 1 }, shade);
            }
        }
        let hh = hash2(x, z);
        if hh % 61 == 0 {
            trees.push(Instance { off: [xf, hf, zf],
                scale: 0.85 + (hh % 5) as f32 * 0.12 });
        }
    }}
    (m, trees)
}

// HUD dibangun dalam koordinat ternormalisasi layar
// (x 0..1, y 0..1 dari atas) lalu dikonversi ke NDC; tata
// letak tombol/joystick dari shell.rs yang sama dengan
// hit-test sentuh/mouse.
struct HudBuilder { v: Vec<Vertex>, aspect: f32 }
impl HudBuilder {
    fn ndc(&self, x: f32, y: f32) -> [f32; 3] {
        [x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0]
    }
    fn vert(&mut self, x: f32, y: f32, c: [f32; 3]) {
        let (u0, u1) = tile_uv(4);
        self.v.push(Vertex { pos: self.ndc(x, y),
            uv: [(u0 + u1) / 2.0, 0.5],
            col: [c[0], c[1], c[2], 1.0] });
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32,
            c: [f32; 3]) {
        for (px, py) in [(x, y), (x + w, y), (x + w, y + h),
                         (x, y), (x + w, y + h), (x, y + h)] {
            self.vert(px, py, c);
        }
    }
    /// Lingkaran penuh; r dalam satuan y, x dikoreksi aspek.
    fn circle(&mut self, cx: f32, cy: f32, r: f32, c: [f32; 3]) {
        let n = 24;
        for i in 0..n {
            let a0 = i as f32 / n as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / n as f32
                * std::f32::consts::TAU;
            self.vert(cx, cy, c);
            self.vert(cx + a0.cos() * r / self.aspect,
                      cy + a0.sin() * r, c);
            self.vert(cx + a1.cos() * r / self.aspect,
                      cy + a1.sin() * r, c);
        }
    }
    fn ring(&mut self, cx: f32, cy: f32, r: f32, c: [f32; 3]) {
        // cincin = lingkaran luar warna ring, dalam warna gelap
        self.circle(cx, cy, r, c);
        self.circle(cx, cy, r * 0.88, [0.06, 0.08, 0.11]);
    }
    /// Teks blok 3x5; px = ukuran piksel glyph satuan y.
    fn text(&mut self, x: f32, y: f32, px: f32, c: [f32; 3],
            text: &str) {
        let pw = px / self.aspect;
        let mut cx = x;
        for ch in text.chars() {
            for (row, line) in shell::glyph(ch).iter().enumerate() {
                for (col, b) in line.bytes().enumerate() {
                    if b == b'1' {
                        self.rect(cx + col as f32 * pw,
                            y + row as f32 * px * 1.25,
                            pw * 0.85, px * 1.05, c);
                    }
                }
            }
            cx += pw * 4.0;
        }
    }
    fn text_w(&self, px: f32, text: &str) -> f32 {
        shell::text_cells(text) as f32 * px / self.aspect
    }
}
/// HUD shell: panel status kiri-atas, joystick kiri-bawah,
/// tombol kanan, petunjuk bawah. lines = baris status.
fn hud_vertices(lines: &[String], touch: &TouchPad, aspect: f32)
    -> Vec<Vertex> {
    // Aspek efektif sama hit-test: layar sempit tidak
    // mendorong tombol/teks keluar NDC.
    let aspect = shell::hud_aspect(aspect);
    let mut h = HudBuilder { v: Vec::new(), aspect };
    let px = 0.0062f32;
    let line_h = px * 7.5;
    let max_chars = ((0.94 * aspect) / (px * 4.0)) as usize;
    let lines: Vec<String> = lines.iter()
        .map(|l| l.chars().take(max_chars.max(4)).collect())
        .collect();
    let lines = &lines[..];
    let panel_w = lines.iter().map(|l| h.text_w(px, l))
        .fold(0.0f32, f32::max) + 0.03;
    h.rect(0.012, 0.015, panel_w.min(0.97),
           line_h * lines.len() as f32 + 0.025,
           [0.05, 0.07, 0.10]);
    for (i, line) in lines.iter().enumerate() {
        h.text(0.027, 0.028 + i as f32 * line_h, px,
               [1.0, 0.9, 0.4], line);
    }
    // joystick + knob
    h.ring(shell::JOY_CENTER.0, shell::JOY_CENTER.1,
           shell::JOY_RADIUS, [0.75, 0.82, 0.88]);
    let knob = touch.joy_knob(aspect)
        .unwrap_or(shell::JOY_CENTER);
    h.circle(knob.0, knob.1, 0.045, [0.85, 0.88, 0.92]);
    // tombol aksi (label + keadaan ditekan)
    for (btn, cx, cy, r, label) in shell::button_layout() {
        let down = touch.button_down(btn);
        h.circle(cx, cy, r,
                 if down { [0.35, 0.48, 0.26] }
                 else { [0.10, 0.15, 0.22] });
        let tw = h.text_w(px, label);
        h.text(cx - tw / 2.0, cy - px * 3.0, px,
               [0.95, 0.95, 0.9], label);
    }
    // tanpa crosshair: shell belum punya bidik ranged/
    // musuh lock-on (utama: crosshair ranged saja,
    // melee marker lock-on)
    let hint = "WASD GERAK - SERET KAMERA TPS - F SERANG - M BISU";
    let mut hpx = px * 0.85;
    let hw = h.text_w(hpx, hint);
    if hw > 0.96 { hpx *= 0.96 / hw; }
    let hw = h.text_w(hpx, hint);
    h.text((1.0 - hw) / 2.0, 0.93, hpx,
           [0.85, 0.88, 0.9], hint);
    h.v
}

/// Huruf backend untuk HUD: V = Vulkan, G = GLES (Gl), ? = lain.
fn backend_letter(backend: &str) -> char {
    if backend.starts_with("Vulkan") { 'V' } else if backend.starts_with("Gl") { 'G' } else { '?' }
}
/// Vertex HUD yang muat buffer: dibatasi kapasitas, dipotong per segitiga.
const HUD_CAP: usize = 16384;
fn hud_fit(n: usize) -> usize { (n.min(HUD_CAP) / 3) * 3 }
/// FPS dari frame terhitung selama elapsed detik (bukan asumsi 1 dtk pas).
fn fps_of(frames: u32, elapsed_secs: f64) -> u32 {
    if elapsed_secs > 0.0 { (frames as f64 / elapsed_secs).round() as u32 } else { 0 }
}
/// (rata-rata, p95 nearest-rank) dari waktu frame ms.
fn frame_stats(mut times: Vec<f64>) -> (f64, f64) {
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let avg = times.iter().sum::<f64>() / times.len() as f64;
    let idx = ((0.95 * times.len() as f64).ceil() as usize).saturating_sub(1).min(times.len() - 1);
    (avg, times[idx])
}
/// CLI: tanpa argumen = windowed; `--headless [frame>0] [ppm]`.
pub fn parse_cli(args: &[String]) -> Result<Option<(u32, String)>, String> {
    match args {
        [] => Ok(None),
        [flag] if flag == "--headless" => Ok(Some((120, "shell-wgpu.ppm".into()))),
        [flag, frames] if flag == "--headless" => Ok(Some((parse_frames(frames)?, "shell-wgpu.ppm".into()))),
        [flag, frames, ppm] if flag == "--headless" && !ppm.is_empty() =>
            Ok(Some((parse_frames(frames)?, ppm.clone()))),
        _ => Err("pakai: spike-wgpu [--headless [frame>0] [file.ppm]] (shell wgpu)".into()),
    }
}
fn parse_frames(s: &str) -> Result<u32, String> {
    match s.parse::<u32>() { Ok(n) if n > 0 => Ok(n),
        _ => Err(format!("frame harus bilangan > 0, dapat '{s}'")) }
}

// Mat4 kolom-mayor: perspektif FOV TPS 58 * look-at yaw/pitch
// di sekitar pivot bahu (konvensi sama cam_offset game utama:
// yaw 0 = kamera di selatan fokus menatap utara).
#[cfg(test)]
fn mvp(yaw: f32, pitch: f32, aspect: f32, center: [f32; 3],
       dist: f32) -> [f32; 16] {
    // mata pull-in tanah/pohon + clamp tanah+0,35
    let eye = shell::tps_eye(center, yaw, pitch, dist,
                             obstacle_top);
    mvp_eye(aspect, center, eye)
}
fn mvp_eye(aspect: f32, center: [f32; 3],
           eye: [f32; 3]) -> [f32; 16] {
    let f = norm([center[0] - eye[0], center[1] - eye[1],
                  center[2] - eye[2]]);
    let r = norm(cross(f, [0.0, 1.0, 0.0]));
    let u = cross(r, f);
    let view = [r[0], u[0], -f[0], 0.0, r[1], u[1], -f[1], 0.0, r[2], u[2], -f[2], 0.0,
        -dot(r, eye), -dot(u, eye), dot(f, eye), 1.0];
    let (t, near, far) = (1.0 / (shell::TPS_FOVY / 2.0).to_radians().tan(), 0.5f32, 400.0f32);
    let proj = [t / aspect, 0.0, 0.0, 0.0, 0.0, t, 0.0, 0.0,
        0.0, 0.0, far / (near - far), -1.0, 0.0, 0.0, near * far / (near - far), 0.0];
    let mut o = [0f32; 16];
    for c in 0..4 { for row in 0..4 {
        o[c * 4 + row] = (0..4).map(|k| proj[k * 4 + row] * view[c * 4 + k]).sum();
    }}
    o
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
fn norm(a: [f32; 3]) -> [f32; 3] { let l = dot(a, a).sqrt(); [a[0]/l, a[1]/l, a[2]/l] }
/// Arah pandang bidang tanah dari yaw (x timur, y selatan).
fn view_dir(yaw: f32) -> (f32, f32) { (-yaw.sin(), -yaw.cos()) }

struct GpuChunk {
    vertex: wgpu::Buffer, index: wgpu::Buffer, index_n: u32,
    inst: wgpu::Buffer, inst_n: u32, bytes: usize,
}
struct Pending { id: ChunkId, mesh: SharedMesh,
                 trees: Vec<Instance> }
impl Pending {
    fn bytes(&self) -> usize {
        self.mesh.byte_len() + self.trees.len() * 16
    }
}
struct Gpu {
    device: wgpu::Device, queue: wgpu::Queue, pipeline: wgpu::RenderPipeline,
    bind: wgpu::BindGroup, uniform: wgpu::Buffer,
    chunks: HashMap<ChunkId, GpuChunk>, pending: Vec<Pending>,
    to_generate: Vec<ChunkId>, // id belum di-generate (per frame)
    tree_vertex: wgpu::Buffer, tree_index: wgpu::Buffer,
    tree_index_n: u32, dummy_inst: wgpu::Buffer,
    hero: wgpu::Buffer,
    hud: wgpu::Buffer, hud_n: u32,
    hud_gate: shell::HudGate, hud_epoch: Instant,
    depth: Option<(u32, u32, wgpu::TextureView)>, backend: String,
    // statistik terukur (headless + log): byte ter-upload,
    // frame upload, draw/vertex frame terakhir.
    uploaded_bytes: usize, upload_frames: u32,
    last_draws: u32, last_vertices: u32,
}
fn buffer(device: &wgpu::Device, queue: &wgpu::Queue, data: &[u8], usage: wgpu::BufferUsages) -> wgpu::Buffer {
    let b = device.create_buffer(&wgpu::BufferDescriptor {
        label: None, size: (data.len() as u64).max(16), usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    queue.write_buffer(&b, 0, data); b
}
async fn init_gpu(adapter: wgpu::Adapter, format: wgpu::TextureFormat) -> Result<Gpu, String> {
    // Adapter diminta SEKALI oleh pemanggil (yang juga membaca caps
    // surface darinya) lalu diteruskan ke sini — tidak ada request
    // kedua yang bisa memilih adapter lain yang tak cocok caps.
    let info = adapter.get_info();
    let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("shell-wgpu"), required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::downlevel_defaults(), ..Default::default() }).await
        .map_err(|e| e.to_string())?;
    Ok(build_gpu(device, queue, format, format!("{:?} {}", info.backend, info.name)))
}
fn build_gpu(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat, backend: String) -> Gpu {
    let atlas = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("atlas"), size: wgpu::Extent3d { width: ATLAS_W, height: 32, depth_or_array_layers: 1 },
        mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[], texture_binding_view_dimension: None });
    queue.write_texture(wgpu::TexelCopyTextureInfo { texture: &atlas, mip_level: 0,
        origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        &atlas_rgba(), wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(ATLAS_W * 4), rows_per_image: Some(32) },
        wgpu::Extent3d { width: ATLAS_W, height: 32, depth_or_array_layers: 1 });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Nearest, min_filter: wgpu::FilterMode::Nearest, ..Default::default() });
    let uniform = buffer(&device, &queue, bytemuck::bytes_of(&[0f32; 16]), wgpu::BufferUsages::UNIFORM);
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[
        wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::VERTEX,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None },
        wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None },
        wgpu::BindGroupLayoutEntry { binding: 2, visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
    ]});
    let bind = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &layout, entries: &[
        wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() },
        wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&atlas.create_view(&Default::default())) },
        wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
    ]});
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None, source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
    let pl_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None, bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None, layout: Some(&pl_layout),
        vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs"), compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout { array_stride: 36, step_mode: wgpu::VertexStepMode::Vertex, attributes: &[
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 12, shader_location: 1 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 20, shader_location: 2 },
            ]}), Some(wgpu::VertexBufferLayout { array_stride: 16,
                step_mode: wgpu::VertexStepMode::Instance, attributes: &[
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 0, shader_location: 3 },
            ]})] },
        fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })] }),
        primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
        depth_stencil: Some(wgpu::DepthStencilState { format: wgpu::TextureFormat::Depth24Plus,
            depth_write_enabled: Some(true), depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: Default::default(), bias: Default::default() }),
        multisample: Default::default(), multiview_mask: None, cache: None });
    let tm = tree_mesh();
    let tv: Vec<Vertex> = tm.vertices.iter().copied()
        .map(Vertex::from).collect();
    let tree_vertex = buffer(&device, &queue,
        bytemuck::cast_slice(&tv), wgpu::BufferUsages::VERTEX);
    let tree_index = buffer(&device, &queue,
        bytemuck::cast_slice(&tm.indices),
        wgpu::BufferUsages::INDEX);
    let dummy_inst = buffer(&device, &queue,
        bytemuck::bytes_of(&Instance { off: [0.0; 3], scale: 1.0 }),
        wgpu::BufferUsages::VERTEX);
    let hv = hud_vertices(
        &[format!("SHELL WGPU {}", backend_letter(&backend))],
        &TouchPad::default(), 16.0 / 9.0);
    let hud = buffer(&device, &queue, bytemuck::cast_slice(&vec![<Vertex as bytemuck::Zeroable>::zeroed(); HUD_CAP]), wgpu::BufferUsages::VERTEX);
    queue.write_buffer(&hud, 0, bytemuck::cast_slice(&hv[..hud_fit(hv.len())]));
    let hero = buffer(&device, &queue,
        bytemuck::cast_slice(&[<Vertex as bytemuck::Zeroable>::zeroed(); 6]),
        wgpu::BufferUsages::VERTEX);
    // Grid chunk tidak diantre di muka: render pertama
    // sync_streaming(fokus pemain) mengantre 7x7 di sekitarnya.
    Gpu { device, queue, pipeline, bind, uniform,
        chunks: HashMap::new(), pending: Vec::new(),
        to_generate: Vec::new(),
        tree_vertex, tree_index,
        tree_index_n: tm.indices.len() as u32, dummy_inst, hero,
        hud, hud_n: hud_fit(hv.len()) as u32,
        hud_gate: shell::HudGate::default(),
        hud_epoch: Instant::now(), depth: None, backend,
        uploaded_bytes: 0, upload_frames: 0,
        last_draws: 0, last_vertices: 0 }
}
/// Keadaan scene satu frame dari shell (pemain + kamera).
struct Scene {
    center: [f32; 3], eye: [f32; 3],
    yaw: f32, pitch: f32,
    hero_pos: (f32, f32), hero_flash: bool,
    focus: ChunkId, vel: (f32, f32),
}
impl Scene {
    fn of(player: &Player, yaw: f32, pitch: f32, dist: f32)
        -> Scene {
        let ground = height(player.pos.0.floor() as i32,
                            player.pos.1.floor() as i32) as f32;
        let center = shell::tps_pivot(player.pos, ground, yaw);
        Scene { eye: shell::tps_eye(center, yaw, pitch, dist,
                                    obstacle_top),
                center,
                yaw, pitch, hero_pos: player.pos,
                hero_flash: player.flash_t > 0.0,
                focus: player.chunk(CHUNK_TILES), vel: player.vel }
    }
}
impl Gpu {
    /// Rebuild HUD hanya bila berubah: teks status maks
    /// 10 Hz, sentuh/aspek langsung, force untuk headless.
    fn set_hud(&mut self, lines: &[String], touch: &TouchPad,
               aspect: f32, force: bool) {
        use std::hash::{Hash, Hasher};
        let mut th = std::collections::hash_map::DefaultHasher::new();
        lines.hash(&mut th);
        let mut vh = std::collections::hash_map::DefaultHasher::new();
        shell::hud_aspect(aspect).to_bits().hash(&mut vh);
        for (btn, ..) in shell::button_layout() {
            touch.button_down(btn).hash(&mut vh);
        }
        match touch.joy_knob(aspect) {
            Some((x, y)) => {
                ((x * 512.0).round() as i32).hash(&mut vh);
                ((y * 512.0).round() as i32).hash(&mut vh);
            }
            None => 0i32.hash(&mut vh),
        }
        let now_ms = self.hud_epoch.elapsed().as_millis() as u64;
        if !self.hud_gate.decide(now_ms, th.finish(),
                                 vh.finish(), force) {
            return;
        }
        let hv = hud_vertices(lines, touch, aspect);
        self.hud_n = hud_fit(hv.len()) as u32;
        self.queue.write_buffer(&self.hud, 0, bytemuck::cast_slice(&hv[..self.hud_n as usize]));
    }
    /// Streaming mengikuti fokus pemain: antre chunk yang masuk
    /// radius 3, buang yang keluar (resident + antrean).
    fn sync_streaming(&mut self, focus: ChunkId) {
        // Hysteresis: resident cincin radius+1 dipertahankan
        // (tidak digambar, lihat render) supaya bolak-balik
        // batas chunk tidak upload ulang; antrean luar
        // radius dibuang.
        let resident: std::collections::HashSet<ChunkId> =
            self.chunks.keys().copied().collect();
        let mut queued: std::collections::HashSet<ChunkId> =
            self.pending.iter().map(|p| p.id).collect();
        queued.extend(self.to_generate.iter().copied());
        let (enqueue, drop_resident, drop_queued) =
            shell::stream_plan(&resident, &queued, focus, 3);
        for id in drop_resident.into_iter().chain(drop_queued) {
            self.drop_chunk(id);
        }
        for id in enqueue { self.enqueue_chunk_id(id); }
    }
    /// Antre generate+upload chunk id (mesh dibuat per frame di
    /// process_uploads, bukan sekarang).
    fn enqueue_chunk_id(&mut self, id: ChunkId) {
        self.pending.retain(|p| p.id != id);
        if !self.to_generate.contains(&id) {
            self.to_generate.push(id);
        }
    }
    /// Antre upload chunk bermesh (mengganti antrean lama id
    /// yang sama; buffer GPU lama tetap digambar sampai upload
    /// baru jalan). Alpha vertex wajib 0 = mesh dunia (seam
    /// optim.rs), bukan penanda HUD.
    fn enqueue_chunk(&mut self, id: ChunkId, mesh: SharedMesh,
                     trees: Vec<Instance>) {
        debug_assert!(mesh.is_valid(),
            "enqueue_chunk mesh tidak valid {id:?}");
        debug_assert!(mesh.vertices.iter()
            .all(|v| v.color[3] == 0.0),
            "enqueue_chunk alpha dunia harus 0 {id:?}");
        self.to_generate.retain(|&x| x != id);
        self.pending.retain(|p| p.id != id);
        self.pending.push(Pending { id, mesh, trees });
    }
    /// Buang chunk dari GPU + antrean. true bila ada yang dibuang.
    fn drop_chunk(&mut self, id: ChunkId) -> bool {
        let had = self.chunks.remove(&id).is_some();
        let before = self.pending.len() + self.to_generate.len();
        self.pending.retain(|p| p.id != id);
        self.to_generate.retain(|&x| x != id);
        had || self.pending.len() + self.to_generate.len() != before
    }
    /// Generate mesh secukup budget lalu upload sampai budget
    /// byte frame ini, urut skor prioritas optim.rs (3x3 dekat,
    /// jarak, pandang, lead kecepatan; chunk shell 16 m).
    /// Budget lunak: generate/upload satu chunk tidak bisa
    /// dipotong, item pertama selalu maju walau lewat budget.
    /// Mengembalikan byte ter-upload frame ini.
    fn process_uploads(&mut self, budget: usize,
        focus: ChunkId, view: (f32, f32), vel_mps: (f32, f32))
        -> usize {
        // Generate per frame: urut prioritas, berhenti saat
        // antrean upload sudah >= budget (satu chunk terakhir
        // boleh melewatinya); antrean kosong = generate satu
        // supaya budget 0 pun tetap maju.
        self.to_generate.sort_by(|a, b| {
            chunk_priority_score(a.0 - focus.0, a.1 - focus.1,
                                 view, vel_mps,
                                 CHUNK_TILES as f32)
                .total_cmp(&chunk_priority_score(
                    b.0 - focus.0, b.1 - focus.1, view, vel_mps,
                    CHUNK_TILES as f32))
                .then(a.1.cmp(&b.1)).then(a.0.cmp(&b.0))
        });
        let mut queued: usize =
            self.pending.iter().map(|p| p.bytes()).sum();
        while !self.to_generate.is_empty()
            && (self.pending.is_empty() || queued < budget) {
            let id = self.to_generate.remove(0);
            let (mesh, trees) = generate_chunk(id);
            queued += mesh.byte_len() + trees.len() * 16;
            self.enqueue_chunk(id, mesh, trees);
        }
        if self.pending.is_empty() { return 0; }
        let mut items: Vec<(ChunkId, usize, f32)> = self.pending
            .iter().map(|p| (p.id, p.bytes(),
                chunk_priority_score(p.id.0 - focus.0,
                    p.id.1 - focus.1, view, vel_mps,
                    CHUNK_TILES as f32))).collect();
        let take = upload_take(&mut items, budget);
        let mut bytes = 0usize;
        for id in take {
            let Some(i) = self.pending.iter()
                .position(|p| p.id == id) else { continue };
            let p = self.pending.remove(i);
            bytes += p.bytes();
            if p.mesh.indices.is_empty() {
                self.chunks.remove(&id);
                continue;
            }
            let verts: Vec<Vertex> = p.mesh.vertices.iter()
                .copied().map(Vertex::from).collect();
            let chunk = GpuChunk {
                vertex: buffer(&self.device, &self.queue,
                    bytemuck::cast_slice(&verts),
                    wgpu::BufferUsages::VERTEX),
                index: buffer(&self.device, &self.queue,
                    bytemuck::cast_slice(&p.mesh.indices),
                    wgpu::BufferUsages::INDEX),
                index_n: p.mesh.indices.len() as u32,
                inst: buffer(&self.device, &self.queue,
                    bytemuck::cast_slice(&p.trees),
                    wgpu::BufferUsages::VERTEX),
                inst_n: p.trees.len() as u32,
                bytes: p.bytes(),
            };
            self.chunks.insert(id, chunk);
        }
        self.uploaded_bytes += bytes;
        self.upload_frames += 1;
        bytes
    }
    fn resident_bytes(&self) -> usize {
        self.chunks.values().map(|c| c.bytes).sum()
    }
    fn render(&mut self, view: &wgpu::TextureView, w: u32,
              h: u32, scene: &Scene) {
        // Streaming mengikuti pemain + upload berbudget:
        // grid terisi/bergeser dalam beberapa frame, bukan
        // satu hitch (prioritas dekat/pandang/kecepatan).
        self.sync_streaming(scene.focus);
        self.process_uploads(UPLOAD_BUDGET, scene.focus,
                             view_dir(scene.yaw), scene.vel);
        if self.depth.as_ref().map(|d| (d.0, d.1)) != Some((w, h)) {
            let t = self.device.create_texture(&wgpu::TextureDescriptor { label: Some("depth"),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth24Plus, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[], texture_binding_view_dimension: None });
            self.depth = Some((w, h, t.create_view(&Default::default())));
        }
        self.queue.write_buffer(&self.uniform, 0,
            bytemuck::bytes_of(&mvp_eye(
                w as f32 / h as f32, scene.center,
                scene.eye)));
        // Hero billboard silindris: quad tegak menghadap kamera
        // (sumbu kanan kamera), sprite atlas tile 5 alpha-cutout.
        {
            let (hx, hz) = scene.hero_pos;
            let ground = height(hx.floor() as i32,
                                hz.floor() as i32) as f32;
            let (sy, cy) = scene.yaw.sin_cos();
            let right = (cy, -sy);
            let (hw, hh) = (0.65f32, 2.0f32);
            let (u0, u1) = tile_uv(5);
            let tint = if scene.hero_flash { 1.6 } else { 1.0 };
            let corner = |dx: f32, y: f32, u: f32, v: f32| Vertex {
                pos: [hx + right.0 * dx, y, hz + right.1 * dx],
                uv: [u, v], col: [tint, tint, tint, 0.0] };
            let quad = [
                corner(-hw, ground, u0, 1.0),
                corner(hw, ground, u1, 1.0),
                corner(hw, ground + hh, u1, 0.0),
                corner(-hw, ground, u0, 1.0),
                corner(hw, ground + hh, u1, 0.0),
                corner(-hw, ground + hh, u0, 0.0),
            ];
            self.queue.write_buffer(&self.hero, 0,
                bytemuck::cast_slice(&quad));
        }
        let mut enc = self.device.create_command_encoder(&Default::default());
        let (mut draws, mut verts) = (0u32, 0u32);
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor { label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None,
                    resolve_target: None, ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.45, g: 0.72, b: 0.92, a: 1.0 }),
                        store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth.as_ref().unwrap().2,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None }),
                timestamp_writes: None, occlusion_query_set: None, multiview_mask: None });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            // Urut id deterministik (HashMap tidak berurutan):
            // 1 draw indexed per chunk + 1 draw instanced pohon
            // per chunk berpohon. Itu batching-nya, dinyatakan.
            let aspect = w as f32 / h.max(1) as f32;
            let mut ids: Vec<ChunkId> = self.chunks.keys()
                .copied()
                .filter(|id| (id.0 - scene.focus.0).abs() <= 3
                    && (id.1 - scene.focus.1).abs() <= 3
                    && shell::chunk_visible(*id, scene.eye,
                        scene.yaw, scene.pitch, aspect))
                .collect();
            ids.sort();
            for id in ids {
                let c = &self.chunks[&id];
                pass.set_vertex_buffer(0, c.vertex.slice(..));
                pass.set_vertex_buffer(1, self.dummy_inst.slice(..));
                pass.set_index_buffer(c.index.slice(..),
                                      wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..c.index_n, 0, 0..1);
                draws += 1; verts += c.index_n;
                if c.inst_n > 0 {
                    pass.set_vertex_buffer(0,
                        self.tree_vertex.slice(..));
                    pass.set_vertex_buffer(1, c.inst.slice(..));
                    pass.set_index_buffer(
                        self.tree_index.slice(..),
                        wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(0..self.tree_index_n, 0,
                                      0..c.inst_n);
                    draws += 1;
                    verts += self.tree_index_n * c.inst_n;
                }
            }
            pass.set_vertex_buffer(0, self.hero.slice(..));
            pass.set_vertex_buffer(1, self.dummy_inst.slice(..));
            pass.draw(0..6, 0..1);
            draws += 1; verts += 6;
            pass.set_vertex_buffer(0, self.hud.slice(..));
            pass.set_vertex_buffer(1, self.dummy_inst.slice(..));
            pass.draw(0..self.hud_n, 0..1);
            draws += 1; verts += self.hud_n;
        }
        self.last_draws = draws;
        self.last_vertices = verts;
        self.queue.submit([enc.finish()]);
    }
}

/// Headless: simulasi pemain bergerak + streaming mengikuti,
/// render offscreen N frame (tanpa vsync), ukur submit+selesai
/// GPU per frame, cek render audio mixer, tulis frame terakhir
/// sebagai PPM. Angka host saja, bukan FPS HP.
pub fn headless(frames: u32, ppm: &str) -> Result<String, String> {
    let (w, h) = (1280u32, 720u32);
    let frames = frames.max(1);
    let mut gpu = None; let mut errors: Vec<String> = Vec::new();
    for backends in [wgpu::Backends::VULKAN, wgpu::Backends::GL] {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends, ..wgpu::InstanceDescriptor::new_without_display_handle() });
        // Satu request adapter per backend; adapter itu yang dipakai.
        let adapter = match pollster::block_on(instance.request_adapter(
            &wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance,
                ..Default::default() })) {
            Ok(a) => a,
            Err(e) => { errors.push(format!("{backends:?} adapter: {e}")); continue; }
        };
        match pollster::block_on(init_gpu(adapter, wgpu::TextureFormat::Rgba8UnormSrgb)) {
            Ok(g) => { gpu = Some(g); break; }
            Err(e) => errors.push(format!("{backends:?} device: {e}")),
        }
    }
    let mut gpu = gpu.ok_or_else(|| format!("tidak ada adapter Vulkan/GLES: {}", errors.join("; ")))?;
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor { label: None,
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[], texture_binding_view_dimension: None });
    let view = target.create_view(&Default::default());
    // Pemain simulasi mulai (0,0); grid diisi lewat antrean
    // berbudget yang sama seperti windowed.
    let mut player = Player::new((0.0, 0.0));
    let (yaw, pitch, dist) = (0.7f32, shell::TPS_PITCH_DEFAULT, shell::TPS_DIST);
    gpu.sync_streaming(player.chunk(CHUNK_TILES));
    let mut fill_frames = 0u32;
    while (!gpu.pending.is_empty()
        || !gpu.to_generate.is_empty()) && fill_frames < 600 {
        gpu.process_uploads(UPLOAD_BUDGET,
                            player.chunk(CHUNK_TILES),
                            view_dir(yaw), (0.0, 0.0));
        fill_frames += 1;
    }
    // Bukti drop+re-upload satu chunk tepi (API streaming):
    // sesudah ini resident kembali 49 sebelum pengukuran.
    let dropped = gpu.drop_chunk((3, 3));
    let (mesh, trees) = generate_chunk((3, 3));
    gpu.enqueue_chunk((3, 3), mesh, trees);
    gpu.process_uploads(UPLOAD_BUDGET, (0, 0), view_dir(yaw),
                        (0.0, 0.0));
    let backend = backend_letter(&gpu.backend);
    let hud_lines = |player: &Player, fps: u32| vec![
        format!("SHELL WGPU {} FPS {}", backend, fps),
        "LV 1 XP 0 KOIN 0".to_string(),
        format!("POS {:.1} {:.1} SEED 20261212",
                player.pos.0, player.pos.1),
        "SUARA NYALA".to_string(),
    ];
    gpu.set_hud(&hud_lines(&player, 60), &TouchPad::default(),
                w as f32 / h as f32, true);
    // Frame pemanasan (kompilasi pipeline) tidak dihitung.
    gpu.render(&view, w, h, &Scene::of(&player, yaw, pitch, dist));
    gpu.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None })
        .map_err(|e| e.to_string())?;
    // Frame terukur: pemain sprint diagonal, streaming
    // enqueue/drop mengikuti fokus (chunk bergeser).
    let mut times = Vec::new();
    for _ in 0..frames {
        player.step(1.0 / 60.0, (0.8, 0.6), yaw, true);
        let t0 = Instant::now();
        gpu.render(&view, w, h,
                   &Scene::of(&player, yaw, pitch, dist));
        gpu.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None })
            .map_err(|e| e.to_string())?;
        times.push(t0.elapsed().as_secs_f64() * 1000.0);
    }
    gpu.set_hud(&hud_lines(&player, 60), &TouchPad::default(),
                w as f32 / h as f32, true);
    gpu.render(&view, w, h, &Scene::of(&player, yaw, pitch, dist));
    gpu.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None })
        .map_err(|e| e.to_string())?;
    // Cek audio mixer tanpa device: musik+SFX terdengar,
    // mute senyap total (tidak ada bypass).
    let audio_peak = {
        let mut m = Mixer::new([1.0; 4], false);
        m.trigger(Sfx::Skill);
        let mut buf = vec![0.0f32; 48000];
        m.render(&mut buf, 2, 48000);
        buf.iter().fold(0.0f32, |a, b| a.max(b.abs()))
    };
    let audio_muted_peak = {
        let mut m = Mixer::new([1.0; 4], true);
        m.trigger(Sfx::Attack);
        let mut buf = vec![0.0f32; 48000];
        m.render(&mut buf, 2, 48000);
        buf.iter().fold(0.0f32, |a, b| a.max(b.abs()))
    };
    // Baca balik frame terakhir -> PPM (preview dikonversi ke PNG di luar).
    let padded = (w * 4).div_ceil(256) * 256;
    let readback = gpu.device.create_buffer(&wgpu::BufferDescriptor { label: None,
        size: (padded * h) as u64, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false });
    let mut enc = gpu.device.create_command_encoder(&Default::default());
    enc.copy_texture_to_buffer(wgpu::TexelCopyTextureInfo { texture: &target, mip_level: 0,
        origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        wgpu::TexelCopyBufferInfo { buffer: &readback, layout: wgpu::TexelCopyBufferLayout {
            offset: 0, bytes_per_row: Some(padded), rows_per_image: Some(h) } },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 });
    gpu.queue.submit([enc.finish()]);
    let (tx, rx) = std::sync::mpsc::channel();
    readback.slice(..).map_async(wgpu::MapMode::Read, move |r| { let _ = tx.send(r); });
    gpu.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).map_err(|e| e.to_string())?;
    rx.recv().map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
    let data = readback.slice(..).get_mapped_range().map_err(|e| e.to_string())?;
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    for row in 0..h { for x in 0..w {
        let i = (row * padded + x * 4) as usize;
        out.extend_from_slice(&data[i..i + 3]);
    }}
    drop(data); readback.unmap();
    std::fs::write(ppm, out).map_err(|e| e.to_string())?;
    let (avg, p95) = frame_stats(times);
    Ok(format!("backend={} chunks={} pending={} draws={} vertices={} resident_bytes={} uploaded_bytes={} fill_frames={} dropped={} player_pos={:.1},{:.1} focus={:?} hud_vertices={} audio_peak={:.3} audio_muted_peak={:.3} frames={} avg_ms={:.3} p95_ms={:.3} ppm={}",
        gpu.backend, gpu.chunks.len(),
        gpu.pending.len() + gpu.to_generate.len(),
        gpu.last_draws, gpu.last_vertices, gpu.resident_bytes(),
        gpu.uploaded_bytes, fill_frames, dropped,
        player.pos.0, player.pos.1, player.chunk(CHUNK_TILES),
        gpu.hud_n, audio_peak, audio_muted_peak, frames, avg,
        p95, ppm))
}

// ---- Windowed (Linux + Android) ----
// Keadaan shell yang hidup melewati suspend/resume (GPU/surface/
// audio dibuang saat suspend, pemain+save+input tidak).
struct ShellState {
    player: Player,
    save: ShellSave,
    save_baseline: ShellSave, // muat/simpan terakhir (merge)
    save_path: Option<std::path::PathBuf>,
    save_shared: bool, // Linux: file sama game utama
    save_blocked: bool, // korup/baru/belum ada: jangan ditimpa
    save_block_msg: String,
    save_msg: String,
    held: Held,
    touch: TouchPad,
    yaw: f32, pitch: f32, dist: f32,
    cursor: (f64, f64),
    mouse_drag: Option<(f64, f64)>,
    mixer: Arc<std::sync::Mutex<Mixer>>,
    audio: Option<cpal::Stream>,
    audio_msg: String,
    pad: Pad,
    pad_prev: u32,
    pad_reader: PadReader,
    step_acc: f32,
    autosave_t: f32,
    dirty: bool,
    last_frame: Instant,
}
impl ShellState {
    fn new(save_path: Option<std::path::PathBuf>,
           save_shared: bool) -> ShellState {
        let (save, blocked, msg) = match &save_path {
            Some(path) => match shell::save_load(path) {
                Ok(Some(loaded)) => (loaded.data, false,
                    if loaded.from_backup {
                        "SAVE CADANGAN DIMUAT".to_string()
                    } else { "SAVE DIMUAT".to_string() }),
                // Save bersama belum ada: shell tidak membuat
                // save pertama (seed/modal game utama); HUD
                // menyatakan blokirnya, restart shell sesudah
                // game utama membuat save.
                Ok(None) if save_shared => (ShellSave::default(),
                    true, "SAVE UTAMA BELUM ADA".to_string()),
                Ok(None) => (ShellSave::default(), false,
                             "SAVE BARU".to_string()),
                Err(e) => (ShellSave::default(), true,
                           format!("SAVE DIBLOKIR: {e}")),
            },
            None => (ShellSave::default(), true,
                     "TANPA PATH SAVE".to_string()),
        };
        let player = Player::new((
            save.pos_m.0.clamp(-shell::WORLD_LIMIT_M,
                               shell::WORLD_LIMIT_M),
            save.pos_m.1.clamp(-shell::WORLD_LIMIT_M,
                               shell::WORLD_LIMIT_M)));
        let mixer = Arc::new(std::sync::Mutex::new(
            Mixer::new(save.vol, save.muted)));
        ShellState { player, save_baseline: save.clone(), save,
            save_path, save_shared,
            save_blocked: blocked,
            save_block_msg: if blocked { msg.clone() }
                            else { String::new() },
            save_msg: msg,
            held: Held::default(), touch: TouchPad::default(),
            yaw: 0.7, pitch: shell::TPS_PITCH_DEFAULT, dist: shell::TPS_DIST,
            cursor: (0.0, 0.0), mouse_drag: None,
            mixer, audio: None, audio_msg: String::new(),
            pad: Pad::default(), pad_prev: 0,
            pad_reader: PadReader::new(),
            step_acc: 0.0, autosave_t: 0.0, dirty: false,
            last_frame: Instant::now() }
    }
    fn sfx(&self, sfx: Sfx) {
        if let Ok(mut m) = self.mixer.lock() { m.trigger(sfx); }
    }
    fn save_now(&mut self) {
        if self.save_blocked {
            self.save_msg = self.save_block_msg.clone();
            return;
        }
        let Some(path) = self.save_path.clone() else { return };
        self.save.pos_m = self.player.pos;
        if let Ok(m) = self.mixer.lock() {
            self.save.vol = m.vol;
            self.save.muted = m.muted;
        }
        match shell::save_store(&path, &self.save,
                                &self.save_baseline,
                                !self.save_shared) {
            Ok(merged) => {
                // Adopsi hasil gabung: HUD + baseline segar.
                self.save = merged.clone();
                self.save_baseline = merged;
                self.save_msg = "TERSIMPAN".into();
                self.dirty = false;
            }
            Err(e) => {
                self.save_msg = format!("SIMPAN GAGAL: {e}");
                // Save bersama terhapus di tengah sesi:
                // blokir, jangan buat ulang dari shell.
                if self.save_shared && !path.exists()
                    && !path.with_extension("bak").exists() {
                    self.save_blocked = true;
                    self.save_block_msg =
                        "SAVE UTAMA BELUM ADA".into();
                    self.save_msg = self.save_block_msg.clone();
                }
            }
        }
    }
    fn action(&mut self, btn: Btn) {
        match btn {
            Btn::Attack => { self.player.flash_t = 0.18;
                             self.player.facing = self.yaw;
                             self.sfx(Sfx::Attack); }
            Btn::Dash => { self.player.dash_t = 0.22;
                           self.sfx(Sfx::Dash); }
            Btn::Skill => { self.player.flash_t = 0.45;
                            self.player.facing = self.yaw;
                            self.sfx(Sfx::Skill); }
            Btn::Mute => {
                if let Ok(mut m) = self.mixer.lock() {
                    m.muted = !m.muted;
                    self.save_msg = if m.muted { "BISU".into() }
                                    else { "SUARA NYALA".into() };
                }
                self.dirty = true;
            }
            Btn::Save => { self.save_now(); self.sfx(Sfx::Ui); }
        }
    }
    /// Satu langkah shell: gamepad, gerak, orbit stik, autosave.
    fn update(&mut self, dt: f32, aspect: f32) {
        let pressed = self.pad_reader.poll(&mut self.pad, dt);
        let edges = pressed & !self.pad_prev;
        self.pad_prev = pressed;
        for bit in 0..18u8 {
            if edges & (1u32 << bit) != 0 {
                if let Some(btn) = shell::pad_button_action(bit) {
                    self.action(btn);
                }
            }
        }
        let (ox, oy) = self.pad.orbit_axis();
        if ox != 0.0 || oy != 0.0 {
            (self.yaw, self.pitch) = shell::tps_drag(
                self.yaw, self.pitch,
                ox * dt * 2.4, oy * dt * 1.8);
        }
        let k = self.held.axis();
        let t = self.touch.move_axis(aspect);
        let g = self.pad.move_axis();
        let mut mv = (k.0 + t.0 + g.0, k.1 + t.1 + g.1);
        let l = (mv.0 * mv.0 + mv.1 * mv.1).sqrt();
        if l > 1.0 { mv = (mv.0 / l, mv.1 / l); }
        let before = self.player.pos;
        let sprint = shell::sprint_requested(
            self.held.sprint(), t, g);
        let moved = self.player.step(dt, mv, self.yaw, sprint);
        // ATK/SKL: hadap = crosshair selama flash, gerak tetap
        // strafe/backpedal relatif kamera
        if self.player.flash_t > 0.0 {
            self.player.facing = self.yaw;
        }
        if moved {
            self.dirty = true;
            let dx = self.player.pos.0 - before.0;
            let dy = self.player.pos.1 - before.1;
            self.step_acc += (dx * dx + dy * dy).sqrt();
            if self.step_acc > 2.4 {
                self.step_acc = 0.0;
                self.sfx(Sfx::Step);
            }
        }
        self.autosave_t += dt;
        if self.autosave_t > 10.0 {
            self.autosave_t = 0.0;
            if self.dirty { self.save_now(); }
        }
    }
    fn hud_lines(&self, backend: char, fps: u32) -> Vec<String> {
        let muted = self.mixer.lock().map(|m| m.muted)
            .unwrap_or(false);
        let mut lines = vec![
            format!("SHELL WGPU {backend} FPS {fps}"),
            format!("LV {} XP {} KOIN {}",
                    self.save.level, self.save.xp, self.save.coins),
            format!("POS {:.1} {:.1} SEED {}",
                    self.player.pos.0, self.player.pos.1,
                    self.save.seed),
            if muted { "BISU (M)".to_string() }
            else { "SUARA NYALA (M)".to_string() },
        ];
        if !self.save_msg.is_empty() {
            lines.push(self.save_msg.clone());
        }
        if !self.audio_msg.is_empty() {
            lines.push(self.audio_msg.clone());
        }
        if self.pad.connected {
            lines.push("GAMEPAD TERHUBUNG".to_string());
        }
        lines
    }
    fn start_audio(&mut self) {
        if self.audio.is_some() { return; }
        match start_audio(self.mixer.clone()) {
            Ok(stream) => { self.audio = Some(stream);
                            self.audio_msg.clear(); }
            Err(e) => {
                eprintln!("shell-wgpu audio gagal: {e}");
                self.audio_msg = "AUDIO TIDAK ADA".into();
            }
        }
    }
}

/// Output audio cpal (ALSA Linux, Oboe Android): satu stream,
/// callback hanya memanggil Mixer::render (bus+mute di sana).
fn start_audio(mixer: Arc<std::sync::Mutex<Mixer>>)
    -> Result<cpal::Stream, String> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let host = cpal::default_host();
    let device = host.default_output_device()
        .ok_or("tidak ada device output")?;
    let supported = device.default_output_config()
        .map_err(|e| e.to_string())?;
    let config = supported.config();
    let (channels, rate) =
        (config.channels as usize, config.sample_rate.0);
    let err = |e: cpal::StreamError| eprintln!("audio: {e}");
    let stream = match supported.sample_format() {
        cpal::SampleFormat::F32 => {
            let m = mixer.clone();
            device.build_output_stream(&config,
                move |data: &mut [f32], _| {
                    if let Ok(mut mx) = m.lock() {
                        mx.render(data, channels, rate);
                    } else { data.fill(0.0); }
                }, err, None)
        }
        cpal::SampleFormat::I16 => {
            let m = mixer.clone();
            let mut scratch: Vec<f32> = Vec::new();
            device.build_output_stream(&config,
                move |data: &mut [i16], _| {
                    scratch.resize(data.len(), 0.0);
                    if let Ok(mut mx) = m.lock() {
                        mx.render(&mut scratch, channels, rate);
                    } else { scratch.fill(0.0); }
                    for (o, s) in data.iter_mut().zip(&scratch) {
                        *o = (s * 32767.0) as i16;
                    }
                }, err, None)
        }
        cpal::SampleFormat::U16 => {
            let m = mixer.clone();
            let mut scratch: Vec<f32> = Vec::new();
            device.build_output_stream(&config,
                move |data: &mut [u16], _| {
                    scratch.resize(data.len(), 0.0);
                    if let Ok(mut mx) = m.lock() {
                        mx.render(&mut scratch, channels, rate);
                    } else { scratch.fill(0.0); }
                    for (o, s) in data.iter_mut().zip(&scratch) {
                        *o = ((s * 0.5 + 0.5) * 65535.0) as u16;
                    }
                }, err, None)
        }
        other => return Err(format!("format sampel {other:?}")),
    }.map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok(stream)
}

// Gamepad joydev Linux (std saja, pola input.rs game utama
// disederhanakan): /dev/input/js0..3 non-blocking, digabung.
// Platform lain: stub (Android tombol via event winit).
#[cfg(target_os = "linux")]
struct PadDevice {
    idx: usize, file: std::fs::File, state: Pad,
    pending: Vec<u8>,
}
struct PadReader {
    #[cfg(target_os = "linux")]
    devices: Vec<PadDevice>,
    #[cfg(target_os = "linux")]
    retry_t: f32,
}
impl PadReader {
    fn new() -> PadReader {
        PadReader { #[cfg(target_os = "linux")] devices: Vec::new(),
                    #[cfg(target_os = "linux")] retry_t: 0.0 }
    }
    /// Poll; mengembalikan bit tombol gabungan kini (tepi
    /// dihitung pemanggil dari bit sebelumnya).
    fn poll(&mut self, pad: &mut Pad, dt: f32) -> u32 {
        #[cfg(target_os = "linux")]
        {
            use std::io::Read;
            use std::os::unix::fs::OpenOptionsExt;
            self.retry_t -= dt;
            if self.retry_t <= 0.0 {
                self.retry_t = 2.0;
                for i in 0..4 {
                    if self.devices.iter().any(|d| d.idx == i) {
                        continue;
                    }
                    if let Ok(name) = std::fs::read_to_string(
                        format!("/sys/class/input/js{i}/device/name")) {
                        if name.to_ascii_lowercase()
                            .contains("accelerometer") { continue; }
                    }
                    if let Ok(f) = std::fs::OpenOptions::new()
                        .read(true).custom_flags(0o4000) // O_NONBLOCK
                        .open(format!("/dev/input/js{i}")) {
                        self.devices.push(PadDevice { idx: i,
                            file: f,
                            state: Pad { connected: true,
                                         ..Default::default() },
                            pending: Vec::new() });
                    }
                }
            }
            let mut dead = Vec::new();
            for dev in self.devices.iter_mut() {
                let mut buf = [0u8; 512];
                match dev.file.read(&mut buf) {
                    Ok(0) => dead.push(dev.idx),
                    Ok(n) => dev.pending.extend_from_slice(&buf[..n]),
                    Err(e) if e.kind()
                        == std::io::ErrorKind::WouldBlock
                        || e.kind()
                        == std::io::ErrorKind::Interrupted => {}
                    Err(_) => dead.push(dev.idx),
                }
                let events = dev.pending.len() / 8;
                for i in 0..events.min(64) {
                    let mut ev = [0u8; 8];
                    ev.copy_from_slice(
                        &dev.pending[i * 8..i * 8 + 8]);
                    dev.state.apply_event(ev);
                }
                dev.pending.drain(..events.min(64) * 8);
            }
            if !dead.is_empty() {
                self.devices.retain(|d| !dead.contains(&d.idx));
                self.retry_t = 0.0;
            }
            let mut merged = Pad::default();
            merged.axes[2] = -1.0;
            merged.axes[5] = -1.0;
            for dev in &self.devices {
                merged.connected = true;
                merged.buttons |= dev.state.buttons;
                for i in 0..8 {
                    merged.axes[i] = if i == 2 || i == 5 {
                        merged.axes[i].max(dev.state.axes[i])
                    } else if dev.state.axes[i].abs()
                        > merged.axes[i].abs() {
                        dev.state.axes[i]
                    } else { merged.axes[i] };
                }
            }
            *pad = merged;
            merged.buttons
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = dt;
            pad.connected = false;
            0
        }
    }
}

struct App {
    window: Option<Arc<winit::window::Window>>,
    // Instance disimpan supaya surface yang Lost bisa dibuat ulang
    // dari instance yang sama (surface tidak lintas instance).
    instance: Option<wgpu::Instance>,
    surface: Option<wgpu::Surface<'static>>,
    gpu: Option<Gpu>, config: Option<wgpu::SurfaceConfiguration>,
    backend: char, // 'V' Vulkan / 'G' GLES, ditampilkan di HUD
    frames: u32, fps_at: Instant, fps: u32,
    shell: ShellState,
}
impl App {
    fn new(save_path: Option<std::path::PathBuf>,
           save_shared: bool) -> Self {
        App { window: None, instance: None, surface: None,
            gpu: None, config: None, backend: '?',
            frames: 0, fps_at: Instant::now(), fps: 0,
            shell: ShellState::new(save_path, save_shared) }
    }
    fn reset_timers(&mut self) {
        self.fps_at = Instant::now();
        self.frames = 0; self.fps = 0;
        self.shell.last_frame = Instant::now();
    }
    /// Buat ulang surface dari instance+window tersimpan, lalu configure.
    fn recreate_surface(&mut self) -> bool {
        let (Some(instance), Some(window), Some(gpu), Some(config)) =
            (&self.instance, &self.window, &self.gpu, &self.config) else { return false };
        match instance.create_surface(window.clone()) {
            Ok(surface) => { surface.configure(&gpu.device, config); self.surface = Some(surface); true }
            Err(e) => { eprintln!("shell-wgpu surface gagal dibuat ulang: {e}"); self.surface = None; false }
        }
    }
}
impl winit::application::ApplicationHandler for App {
    fn resumed(&mut self, el: &winit::event_loop::ActiveEventLoop) {
        self.reset_timers();
        self.shell.start_audio();
        if self.window.is_some() {
            // Resume tanpa suspend penuh: pulihkan surface bila hilang.
            if self.surface.is_none() && self.recreate_surface() {
                if let Some(w) = &self.window { w.request_redraw(); }
            }
            return;
        }
        let window = Arc::new(el.create_window(winit::window::Window::default_attributes()
            .with_title("Muse N One — shell wgpu")).expect("window"));
        let mut chosen = None; let mut errors: Vec<String> = Vec::new();
        for backends in [wgpu::Backends::VULKAN, wgpu::Backends::GL] {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
                backends,
                ..wgpu::InstanceDescriptor::new_with_display_handle(Box::new(el.owned_display_handle())) });
            let surface = match instance.create_surface(window.clone()) {
                Ok(s) => s,
                Err(e) => { errors.push(format!("{backends:?} surface: {e}")); continue; }
            };
            // Satu request adapter: caps dibaca darinya dan adapter yang
            // sama diteruskan ke init_gpu (tanpa request kedua).
            let adapter = match pollster::block_on(instance.request_adapter(
                &wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: Some(&surface), ..Default::default() })) {
                Ok(a) => a,
                Err(e) => { errors.push(format!("{backends:?} adapter: {e}")); continue; }
            };
            let caps = surface.get_capabilities(&adapter);
            if caps.formats.is_empty() || caps.alpha_modes.is_empty() {
                errors.push(format!("{backends:?} caps kosong")); continue;
            }
            let format = caps.formats.iter().copied()
                .find(|f| matches!(f, wgpu::TextureFormat::Bgra8UnormSrgb | wgpu::TextureFormat::Rgba8UnormSrgb))
                .unwrap_or(caps.formats[0]);
            match pollster::block_on(init_gpu(adapter, format)) {
                Ok(gpu) => { chosen = Some((instance, surface, gpu, format, caps.alpha_modes[0])); break; }
                Err(e) => errors.push(format!("{backends:?} device: {e}")),
            }
        }
        let (instance, surface, gpu, format, alpha_mode) = chosen
            .unwrap_or_else(|| panic!("tidak ada adapter Vulkan/GLES: {}", errors.join("; ")));
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration { usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format, color_space: wgpu::SurfaceColorSpace::Auto,
            width: size.width.max(1), height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync, desired_maximum_frame_latency: 2,
            alpha_mode, view_formats: vec![] };
        eprintln!("shell-wgpu backend={} format={format:?}", gpu.backend);
        surface.configure(&gpu.device, &config);
        self.backend = backend_letter(&gpu.backend);
        self.window = Some(window); self.instance = Some(instance);
        self.surface = Some(surface); self.gpu = Some(gpu); self.config = Some(config);
        self.reset_timers();
        self.window.as_ref().unwrap().request_redraw();
    }
    fn suspended(&mut self, _el: &winit::event_loop::ActiveEventLoop) {
        // Simpan progres + lepas GPU/audio; keadaan shell tetap.
        if self.shell.dirty { self.shell.save_now(); }
        self.shell.held = Held::default();
        self.shell.touch.clear();
        self.shell.mouse_drag = None;
        self.shell.audio = None;
        self.surface = None; self.instance = None; self.window = None;
        self.gpu = None; self.config = None; self.backend = '?';
        self.reset_timers();
    }
    fn window_event(&mut self, el: &winit::event_loop::ActiveEventLoop,
        _id: winit::window::WindowId, event: winit::event::WindowEvent) {
        use winit::event::{ElementState, MouseButton, MouseScrollDelta,
                           TouchPhase, WindowEvent};
        use winit::keyboard::{KeyCode, PhysicalKey};
        let size = self.window.as_ref()
            .map(|w| w.inner_size()).unwrap_or_default();
        let aspect = if size.height > 0 {
            size.width as f32 / size.height as f32
        } else { 16.0 / 9.0 };
        match event {
            WindowEvent::CloseRequested => {
                if self.shell.dirty { self.shell.save_now(); }
                el.exit();
            }
            WindowEvent::Occluded(false) | WindowEvent::Focused(true) => {
                self.shell.last_frame = Instant::now();
                if let Some(w) = &self.window { w.request_redraw(); }
            }
            WindowEvent::Focused(false) => {
                // anti tombol lengket saat alt-tab
                self.shell.held = Held::default();
                self.shell.touch.clear();
                self.shell.mouse_drag = None;
            }
            WindowEvent::Resized(size) => {
                if size.width == 0 || size.height == 0 { return; }
                if let (Some(s), Some(g), Some(c)) = (&self.surface, &self.gpu, &mut self.config) {
                    c.width = size.width; c.height = size.height;
                    s.configure(&g.device, c);
                }
                if let Some(w) = &self.window { w.request_redraw(); }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state == ElementState::Pressed;
                match event.physical_key {
                    PhysicalKey::Code(code) => {
                        // Alias fisik terpisah: lepas W
                        // tidak membatalkan panah atas yang
                        // masih ditahan (dan sebaliknya).
                        let held = &mut self.shell.held;
                        match code {
                            KeyCode::KeyW =>
                                held.set(KeyAlias::UpW, pressed),
                            KeyCode::ArrowUp =>
                                held.set(KeyAlias::UpArrow, pressed),
                            KeyCode::KeyS =>
                                held.set(KeyAlias::DownS, pressed),
                            KeyCode::ArrowDown =>
                                held.set(KeyAlias::DownArrow, pressed),
                            KeyCode::KeyA =>
                                held.set(KeyAlias::LeftA, pressed),
                            KeyCode::ArrowLeft =>
                                held.set(KeyAlias::LeftArrow, pressed),
                            KeyCode::KeyD =>
                                held.set(KeyAlias::RightD, pressed),
                            KeyCode::ArrowRight =>
                                held.set(KeyAlias::RightArrow, pressed),
                            KeyCode::ShiftLeft =>
                                held.set(KeyAlias::ShiftLeft, pressed),
                            KeyCode::ShiftRight =>
                                held.set(KeyAlias::ShiftRight, pressed),
                            _ => {}
                        }
                        if pressed && !event.repeat {
                            match code {
                                KeyCode::KeyF | KeyCode::KeyJ =>
                                    self.shell.action(Btn::Attack),
                                KeyCode::KeyR =>
                                    self.shell.action(Btn::Skill),
                                KeyCode::Space | KeyCode::KeyI =>
                                    self.shell.action(Btn::Dash),
                                KeyCode::KeyM =>
                                    self.shell.action(Btn::Mute),
                                KeyCode::Minus | KeyCode::Equal => {
                                    let d = if code == KeyCode::Equal
                                        { 0.1 } else { -0.1 };
                                    if let Ok(mut m) =
                                        self.shell.mixer.lock() {
                                        m.vol[shell::BUS_MASTER] =
                                            shell::vol_step(
                                                m.vol[shell::BUS_MASTER],
                                                d);
                                        self.shell.save_msg = format!(
                                            "VOLUME {}%",
                                            (m.vol[shell::BUS_MASTER]
                                             * 100.0) as i32);
                                    }
                                    self.shell.dirty = true;
                                    self.shell.sfx(Sfx::Ui);
                                }
                                KeyCode::F5 =>
                                    self.shell.action(Btn::Save),
                                KeyCode::Escape => {
                                    if self.shell.dirty {
                                        self.shell.save_now();
                                    }
                                    el.exit();
                                }
                                _ => {}
                            }
                        }
                    }
                    // Android gamepad: AKEYCODE_BUTTON_* sebagai
                    // native code (sumbu analog tidak diekspos
                    // winit; dpad masuk sebagai panah di atas).
                    PhysicalKey::Unidentified(
                        winit::keyboard::NativeKeyCode::Android(code))
                        if pressed && !event.repeat => {
                        if let Some(btn) =
                            shell::android_pad_action(code) {
                            self.shell.pad.connected = true;
                            self.shell.action(btn);
                        }
                    }
                    _ => {}
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.shell.cursor = (position.x, position.y);
                if let Some(prev) = self.shell.mouse_drag {
                    let dx = (position.x - prev.0) as f32;
                    let dy = (position.y - prev.1) as f32;
                    (self.shell.yaw, self.shell.pitch) =
                        shell::tps_drag(self.shell.yaw,
                            self.shell.pitch,
                            dx * 0.005, dy * 0.005);
                    self.shell.mouse_drag =
                        Some((position.x, position.y));
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if button == MouseButton::Left {
                    if state == ElementState::Pressed {
                        let (cx, cy) = self.shell.cursor;
                        let nx = if size.width > 0 {
                            cx as f32 / size.width as f32
                        } else { 0.0 };
                        let ny = if size.height > 0 {
                            cy as f32 / size.height as f32
                        } else { 0.0 };
                        if let Some(btn) =
                            shell::button_at(nx, ny, aspect) {
                            self.shell.action(btn);
                        } else {
                            self.shell.mouse_drag = Some((cx, cy));
                        }
                    } else {
                        self.shell.mouse_drag = None;
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) =>
                        p.y as f32 / 50.0,
                };
                // roda: zoom 3,5..8,5 m KHUSUS shell
                // (utama TPS 6,0 m, lock-on framing saja)
                self.shell.dist = (self.shell.dist
                    * (1.0 - dy * 0.08)).clamp(3.5, 8.5);
            }
            WindowEvent::Touch(touch) => {
                if size.width == 0 || size.height == 0 { return; }
                let nx = touch.location.x as f32
                    / size.width as f32;
                let ny = touch.location.y as f32
                    / size.height as f32;
                let phase = match touch.phase {
                    TouchPhase::Started => 0,
                    TouchPhase::Moved => 1,
                    TouchPhase::Ended | TouchPhase::Cancelled => 2,
                };
                let (btn, orbit) = self.shell.touch
                    .on_touch(touch.id, phase, nx, ny, aspect);
                if let Some(btn) = btn { self.shell.action(btn); }
                if orbit != (0.0, 0.0) {
                    (self.shell.yaw, self.shell.pitch) =
                        shell::tps_drag(self.shell.yaw,
                            self.shell.pitch,
                            orbit.0 * 3.0, orbit.1 * 2.0);
                }
            }
            WindowEvent::RedrawRequested => {
                let (Some(window), Some(config)) = (self.window.clone(), self.config.clone())
                    else { return };
                let Some(surface) = self.surface.take() else { return };
                let (frame, suboptimal) = match surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(f) => (f, false),
                    wgpu::CurrentSurfaceTexture::Suboptimal(f) => (f, true),
                    wgpu::CurrentSurfaceTexture::Outdated => {
                        if let Some(gpu) = &self.gpu { surface.configure(&gpu.device, &config); }
                        self.surface = Some(surface); window.request_redraw(); return;
                    }
                    wgpu::CurrentSurfaceTexture::Lost => {
                        drop(surface);
                        if self.recreate_surface() { window.request_redraw(); }
                        return;
                    }
                    // Timeout: lewati frame ini, minta redraw
                    // lagi (tanpa ini shell membeku permanen).
                    wgpu::CurrentSurfaceTexture::Timeout => {
                        self.surface = Some(surface);
                        window.request_redraw(); return;
                    }
                    // Occluded: tunggu event Occluded(false)/
                    // Focused yang meminta redraw. Validation:
                    // berhenti menggambar, jangan busy-loop.
                    wgpu::CurrentSurfaceTexture::Occluded => {
                        self.surface = Some(surface); return;
                    }
                    wgpu::CurrentSurfaceTexture::Validation => {
                        eprintln!("shell-wgpu surface validation error");
                        self.surface = Some(surface); return;
                    }
                };
                let dt = self.shell.last_frame.elapsed()
                    .as_secs_f32().clamp(0.0, 0.1);
                self.shell.last_frame = Instant::now();
                let aspect = config.width as f32
                    / config.height.max(1) as f32;
                self.shell.update(dt, aspect);
                let Some(gpu) = &mut self.gpu else { self.surface = Some(surface); return };
                let lines = self.shell.hud_lines(self.backend,
                                                 self.fps);
                gpu.set_hud(&lines, &self.shell.touch, aspect, false);
                let scene = Scene::of(&self.shell.player,
                    self.shell.yaw, self.shell.pitch,
                    self.shell.dist);
                let view = frame.texture.create_view(&Default::default());
                gpu.render(&view, config.width, config.height, &scene);
                gpu.queue.present(frame);
                if suboptimal { surface.configure(&gpu.device, &config); }
                self.surface = Some(surface);
                self.frames += 1;
                let elapsed = self.fps_at.elapsed().as_secs_f64();
                if elapsed >= 1.0 {
                    self.fps = fps_of(self.frames, elapsed);
                    self.frames = 0; self.fps_at = Instant::now();
                    eprintln!("shell-wgpu fps={} backend={} pos={:.1},{:.1}",
                        self.fps, self.backend,
                        self.shell.player.pos.0,
                        self.shell.player.pos.1);
                }
                window.request_redraw();
            }
            _ => {}
        }
    }
}
pub fn run_windowed() {
    let el = winit::event_loop::EventLoop::new().expect("event loop");
    // Linux: file save sama persis game utama (XDG, format sama,
    // baris asing dipertahankan shell::save_serialize).
    let save_path = shell::save_path_linux(
        std::env::var("XDG_DATA_HOME").ok(),
        std::env::var("HOME").ok());
    let mut app = App::new(save_path, true); // Linux: bersama
    el.run_app(&mut app).expect("run");
}
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    // Android internal data path paket shell (sandbox terpisah
    // dari game utama; format save kompatibel, file tidak
    // berbagi antar-paket).
    let save_path = app.internal_data_path()
        .map(|d| d.join("muse_n_one_save.txt"));
    let el = winit::event_loop::EventLoop::builder().with_android_app(app).build().expect("event loop");
    let mut a = App::new(save_path, false); // Android: sendiri
    el.run_app(&mut a).expect("run");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chunk_dan_hud_valid() {
        // 7x7 chunk: semua mesh valid, deterministik, pohon
        // instance di dalam batas chunk-nya.
        let mut total_trees = 0;
        for cy in -3..=3 { for cx in -3..=3 {
            let (m, trees) = generate_chunk((cx, cy));
            assert!(m.is_valid(), "chunk {cx},{cy}");
            assert!(m.vertices.len() > 256);
            assert!(m.vertices.iter()
                .all(|v| v.color[3] == 0.0));
            total_trees += trees.len();
            for t in &trees {
                assert!((cx * 16..cx * 16 + 16)
                    .contains(&(t.off[0] as i32)));
                assert!((0.8..=1.4).contains(&t.scale));
            }
        }}
        assert!(total_trees > 20, "pohon {total_trees}");
        let (a, ta) = generate_chunk((2, -1));
        let (b, tb) = generate_chunk((2, -1));
        assert_eq!(a.vertices, b.vertices);
        assert_eq!(a.indices, b.indices);
        assert_eq!(ta.len(), tb.len());
        // converter SharedVertex -> Vertex GPU persis.
        let v = Vertex::from(a.vertices[0]);
        assert_eq!(v.pos, a.vertices[0].pos);
        assert_eq!(v.uv, a.vertices[0].uv);
        assert_eq!(v.col, a.vertices[0].color);
        assert_eq!(std::mem::size_of::<Vertex>(), 36);
        assert_eq!(std::mem::size_of::<Instance>(), 16);
        let hud = hud_vertices(
            &["SHELL WGPU V FPS 60".to_string()],
            &TouchPad::default(), 16.0 / 9.0);
        assert!(hud.len() > 500
            && hud.iter().all(|v| v.col[3] == 1.0));
        assert!(hud.iter().all(|v| (-1.0..=1.0).contains(&v.pos[0])
            && (-1.0..=1.0).contains(&v.pos[1])));
        assert_eq!(atlas_rgba().len(), 192 * 32 * 4);
        // tile hero: ada piksel opak + transparan (cutout)
        let atlas = atlas_rgba();
        let mut hero_alpha = Vec::new();
        for y in 0..32 { for x in 0..32 {
            hero_alpha.push(atlas[((y * 192) + 5 * 32 + x) * 4 + 3]);
        }}
        assert!(hero_alpha.iter().any(|&a| a == 255));
        assert!(hero_alpha.iter().any(|&a| a == 0));
        assert!((-56..56).all(|x| (-56..56)
            .all(|z| (0..=8).contains(&height(x, z)))));
    }
    #[test]
    fn antrean_upload_prioritas_dan_budget() {
        // Skor sama optim.rs: dekat/pandang dulu; budget kecil
        // tetap maju; sisa antrean tidak hilang.
        let mut items: Vec<(ChunkId, usize, f32)> =
            [(-3, 3), (0, -3), (0, 0), (3, 3)].iter()
                .map(|&id| (id, 1000usize,
                    chunk_priority_score(id.0, id.1,
                        view_dir(0.0), (0.0, 0.0),
                        CHUNK_TILES as f32))).collect();
        assert_eq!(upload_take(&mut items, 1000), vec![(0, 0)]);
        assert_eq!(upload_take(&mut items, 1000), vec![(0, -3)],
            "utara searah pandang sebelum sudut jauh");
        assert_eq!(items.len(), 2);
        assert_eq!(upload_take(&mut items, 0).len(), 1);
        // chunk shell 16 m: skor jarak meter nyata (bukan 32
        // utama), bonus pandang 12 m; lead vel x2 clamp 32
        assert_eq!(chunk_priority_score(0, -1, view_dir(0.0),
            (0.0, 0.0), CHUNK_TILES as f32), 4.0);
        assert_eq!(chunk_priority_score(0, 1, view_dir(0.0),
            (0.0, 0.0), CHUNK_TILES as f32), 28.0);
        assert_eq!(chunk_priority_score(1, 0, (0.0, 0.0),
            (100.0, 0.0), CHUNK_TILES as f32), -16.0);
    }
    #[test]
    fn backend_huruf_dan_glyph() {
        assert_eq!(backend_letter("Vulkan llvmpipe"), 'V');
        assert_eq!(backend_letter("Gl Mesa"), 'G');
        assert_eq!(backend_letter("Metal"), '?');
        for ch in ['V', 'G', '?'] {
            assert!(shell::glyph(ch).iter().any(|r| r.contains('1')), "glyph {ch} kosong");
        }
        assert_ne!(shell::glyph('V'), shell::glyph('G'));
    }
    #[test]
    fn hud_tidak_overflow_dan_truncasi_segiriga() {
        // Teks sangat panjang tetap di dalam NDC [-1, 1].
        let hud = hud_vertices(
            &["SHELL WGPU V FPS 9999 ".repeat(20)],
            &TouchPad::default(), 16.0 / 9.0);
        assert!(hud.iter().all(|v| (-1.0..=1.0).contains(&v.pos[0])
            && (-1.0..=1.0).contains(&v.pos[1])));
        assert_eq!(hud_fit(0), 0);
        assert_eq!(hud_fit(5), 3);
        assert_eq!(hud_fit(HUD_CAP), HUD_CAP - 1);
        assert_eq!(hud_fit(100_000), HUD_CAP - 1);
        // Aspek sempit/portrait + ultrawide: semua vertex
        // HUD tetap di dalam NDC (tombol/joystick/teks).
        for aspect in [0.4, 0.5, 0.99, 1.0, 16.0 / 9.0, 4.0, 8.0] {
            let hud = hud_vertices(
                &["SHELL WGPU V FPS 60".to_string(),
                  "SAVE UTAMA BELUM ADA".to_string(),
                  "POS -500.0 500.0 SEED 20261212".to_string()],
                &TouchPad::default(), aspect);
            assert!(hud.iter().all(|v|
                (-1.0..=1.0).contains(&v.pos[0])
                && (-1.0..=1.0).contains(&v.pos[1])),
                "HUD keluar NDC aspek {aspect}");
            assert!(hud.len() <= HUD_CAP);
        }
    }
    #[test]
    fn kubus_pohon_enam_muka() {
        let mut m = SharedMesh::default();
        cube(&mut m, 3.0, 5.0, 7.0, 1.0, 3);
        assert_eq!(m.vertices.len(), 24);
        assert_eq!(m.indices.len(), 36);
        assert!(m.is_valid());
        for (axis, val) in [(1, 6.0), (1, 5.0), (2, 8.0), (2, 7.0), (0, 4.0), (0, 3.0)] {
            assert!(m.vertices.chunks(4)
                .any(|f| f.iter().all(|p| p.pos[axis] == val)),
                "muka sumbu {axis}={val} hilang");
        }
        let t = tree_mesh();
        assert_eq!(t.indices.len(), 72); // batang + kanopi
        assert!(t.is_valid());
    }
    #[test]
    fn mvp_pusat_chunk_di_tengah_layar() {
        for (yaw, pitch) in [(0.0, 0.75), (0.7, 0.4),
                             (3.1, 1.0), (-2.0, 0.75)] {
            let m = mvp(yaw, pitch, 16.0 / 9.0, [0.0, 2.0, 0.0], 30.0);
            assert!(m.iter().all(|x| x.is_finite()));
        }
        let m = mvp(0.7, 0.75, 16.0 / 9.0, [0.0, 2.0, 0.0], 30.0);
        let p = [0.0f32, 2.0, 0.0, 1.0]; // target look-at
        let clip: Vec<f32> = (0..4).map(|r| (0..4).map(|c| m[c * 4 + r] * p[c]).sum()).collect();
        assert!(clip[3] > 0.0, "w={}", clip[3]);
        let (nx, ny, nz) = (clip[0] / clip[3], clip[1] / clip[3], clip[2] / clip[3]);
        assert!(nx.abs() < 0.01 && ny.abs() < 0.01, "ndc=({nx},{ny})");
        assert!((0.0..=1.0).contains(&nz), "z={nz}");
    }
    #[test]
    fn statistik_dan_fps() {
        let (avg, p95) = frame_stats((1..=100).map(|i| i as f64).collect());
        assert!((avg - 50.5).abs() < 1e-9 && p95 == 95.0);
        assert_eq!(frame_stats(vec![7.0]).1, 7.0);
        assert_eq!(frame_stats((1..=20).map(|i| i as f64).collect()).1, 19.0);
        assert_eq!(fps_of(90, 1.5), 60);
        assert_eq!(fps_of(10, 0.0), 0);
    }
    #[test]
    fn cli_validasi() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(parse_cli(&a(&[])).unwrap(), None);
        assert_eq!(parse_cli(&a(&["--headless"])).unwrap().unwrap().0, 120);
        assert_eq!(parse_cli(&a(&["--headless", "300", "x.ppm"])).unwrap().unwrap(),
            (300, "x.ppm".to_string()));
        for bad in [&["--headless", "0"][..], &["--headless", "abc"][..],
                    &["--headless", "-1"][..], &["--lain"][..],
                    &["--headless", "10", "x.ppm", "ekstra"][..]] {
            assert!(parse_cli(&a(bad)).is_err(), "{bad:?} harus ditolak");
        }
    }
}
