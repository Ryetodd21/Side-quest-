//! Spike wgpu Muse N One — BUKAN renderer game utama.
//! Bukti jalur: chunk voxel ber-atlas + HUD quad/teks blok + kamera
//! orbit + FPS, di Linux (window/headless) dan Android (NativeActivity).
//! Backend: Vulkan dulu, GLES fallback (lihat `init_gpu`).
use std::sync::Arc;
use std::time::Instant;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex { pos: [f32; 3], uv: [f32; 2], col: [f32; 4] } // col.a: 1 = HUD (NDC)

const SHADER: &str = r#"
struct U { mvp: mat4x4<f32> }
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;
struct Vs { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) col: vec4<f32> }
@vertex fn vs(@location(0) pos: vec3<f32>, @location(1) uv: vec2<f32>, @location(2) col: vec4<f32>) -> Vs {
    var o: Vs;
    o.p = select(u.mvp * vec4<f32>(pos, 1.0), vec4<f32>(pos.xy, 0.0, 1.0), col.a > 0.5);
    o.uv = uv; o.col = col; return o;
}
@fragment fn fs(v: Vs) -> @location(0) vec4<f32> {
    return vec4<f32>(textureSample(atlas, samp, v.uv).rgb * v.col.rgb, 1.0);
}"#;

// Atlas prosedural 5 tile 32px: rumput, tanah, batu, daun, putih(HUD).
// Palet terbatas + pola hash deterministik, nearest-neighbor (Codixel).
fn atlas_rgba() -> Vec<u8> {
    let pal: [[u8; 3]; 5] = [[86,168,64],[121,85,52],[128,128,136],[46,116,52],[255,255,255]];
    let dark: [[u8; 3]; 5] = [[62,132,46],[94,64,38],[98,98,106],[32,88,38],[255,255,255]];
    let mut px = vec![0u8; 160 * 32 * 4];
    for tile in 0..5 { for y in 0..32 { for x in 0..32 {
        let h = (((x / 4) * 374761393 + (y / 4) * 668265263 + tile * 974634) >> 13) & 3; // klaster 4px, bukan noise per-piksel
        let c = if h == 0 { dark[tile] } else { pal[tile] };
        let i = ((y * 160) + tile * 32 + x) * 4;
        px[i..i + 3].copy_from_slice(&c); px[i + 3] = 255;
    }}}
    px
}
fn tile_uv(tile: usize) -> (f32, f32) { (tile as f32 / 5.0, (tile as f32 + 1.0) / 5.0) }

fn quad(v: &mut Vec<Vertex>, p: [[f32; 3]; 4], tile: usize, shade: f32) {
    let (u0, u1) = tile_uv(tile);
    let uv = [[u0, 1.0], [u1, 1.0], [u1, 0.0], [u0, 0.0]];
    for i in [0, 1, 2, 0, 2, 3] {
        v.push(Vertex { pos: p[i], uv: uv[i], col: [shade, shade, shade, 0.0] });
    }
}
fn height(x: i32, z: i32) -> i32 {
    2 + ((x as f32 * 0.35).sin() * 1.6 + (z as f32 * 0.28).cos() * 1.6 + 2.0) as i32
}
/// Chunk sampel 24x24: hanya muka atas + sisi yang terekspos tetangga.
fn chunk_vertices() -> Vec<Vertex> {
    let mut v = Vec::new();
    for z in 0..24 { for x in 0..24 {
        let h = height(x, z);
        let (xf, zf, hf) = (x as f32, z as f32, h as f32);
        quad(&mut v, [[xf, hf, zf], [xf + 1.0, hf, zf], [xf + 1.0, hf, zf + 1.0], [xf, hf, zf + 1.0]], 0, 1.0);
        for (dx, dz, shade) in [(1, 0, 0.78f32), (-1, 0, 0.62), (0, 1, 0.70), (0, -1, 0.86)] {
            let nh = if (0..24).contains(&(x + dx)) && (0..24).contains(&(z + dz)) { height(x + dx, z + dz) } else { 0 };
            for y in nh.max(0)..h {
                let yf = y as f32;
                let p = match (dx, dz) {
                    (1, 0) => [[xf + 1.0, yf, zf], [xf + 1.0, yf, zf + 1.0], [xf + 1.0, yf + 1.0, zf + 1.0], [xf + 1.0, yf + 1.0, zf]],
                    (-1, 0) => [[xf, yf, zf + 1.0], [xf, yf, zf], [xf, yf + 1.0, zf], [xf, yf + 1.0, zf + 1.0]],
                    (0, 1) => [[xf + 1.0, yf, zf + 1.0], [xf, yf, zf + 1.0], [xf, yf + 1.0, zf + 1.0], [xf + 1.0, yf + 1.0, zf + 1.0]],
                    _ => [[xf, yf, zf], [xf + 1.0, yf, zf], [xf + 1.0, yf + 1.0, zf], [xf, yf + 1.0, zf]],
                };
                quad(&mut v, p, if y < h - 2 { 2 } else { 1 }, shade);
            }
        }
        // Pohon deterministik: batang 1 kubus + daun 1 kubus.
        if (x * 7 + z * 13) % 61 == 0 && x > 1 && z > 1 {
            quad(&mut v, [[xf, hf + 1.0, zf], [xf + 1.0, hf + 1.0, zf], [xf + 1.0, hf + 1.0, zf + 1.0], [xf, hf + 1.0, zf + 1.0]], 3, 1.0);
            quad(&mut v, [[xf, hf, zf + 1.0], [xf + 1.0, hf, zf + 1.0], [xf + 1.0, hf + 1.0, zf + 1.0], [xf, hf + 1.0, zf + 1.0]], 3, 0.7);
            quad(&mut v, [[xf + 1.0, hf, zf], [xf + 1.0, hf, zf + 1.0], [xf + 1.0, hf + 1.0, zf + 1.0], [xf + 1.0, hf + 1.0, zf]], 3, 0.78);
        }
    }}
    v
}

fn glyph(c: char) -> [&'static str; 5] {
    match c {
        'F' => ["111", "100", "110", "100", "100"],
        'P' => ["110", "101", "110", "100", "100"],
        'S' => ["111", "100", "111", "001", "111"],
        'W' => ["101", "101", "101", "111", "101"],
        'G' => ["111", "100", "101", "101", "111"],
        'U' => ["101", "101", "101", "101", "111"],
        '0' => ["111", "101", "101", "101", "111"],
        '1' => ["010", "110", "010", "010", "111"],
        '2' => ["110", "001", "010", "100", "111"],
        '3' => ["110", "001", "010", "001", "110"],
        '4' => ["101", "101", "111", "001", "001"],
        '5' => ["111", "100", "110", "001", "110"],
        '6' => ["111", "100", "111", "101", "111"],
        '7' => ["111", "001", "010", "010", "010"],
        '8' => ["111", "101", "111", "101", "111"],
        '9' => ["111", "101", "111", "001", "111"],
        _ => ["000"; 5],
    }
}
/// HUD: panel gelap pojok kiri-atas + teks blok (placeholder font atlas).
fn hud_vertices(text: &str) -> Vec<Vertex> {
    let mut v = Vec::new();
    let (u0, u1) = tile_uv(4);
    let push = |v: &mut Vec<Vertex>, x: f32, y: f32, w: f32, h: f32, c: [f32; 3]| {
        for (px, py) in [(x, y), (x + w, y), (x + w, y - h), (x, y), (x + w, y - h), (x, y - h)] {
            v.push(Vertex { pos: [px, py, 0.0], uv: [(u0 + u1) / 2.0, 0.5], col: [c[0], c[1], c[2], 1.0] });
        }
    };
    push(&mut v, -0.98, 0.98, 0.62, 0.16, [0.08, 0.10, 0.14]);
    let (mut cx, cy, s) = (-0.95f32, 0.95f32, 0.018f32);
    for ch in text.chars() {
        for (row, line) in glyph(ch).iter().enumerate() {
            for (col, b) in line.bytes().enumerate() {
                if b == b'1' { push(&mut v, cx + col as f32 * s, cy - row as f32 * s * 1.4, s * 0.85, s * 1.2, [1.0, 0.9, 0.4]); }
            }
        }
        cx += s * 4.2;
    }
    v
}

// Mat4 kolom-mayor minimal: perspektif * look-at orbit.
fn mvp(angle: f32, aspect: f32) -> [f32; 16] {
    let eye = [12.0 + angle.cos() * 26.0, 19.0, 12.0 + angle.sin() * 26.0];
    let f = norm([12.0 - eye[0], 1.5 - eye[1], 12.0 - eye[2]]);
    let r = norm(cross(f, [0.0, 1.0, 0.0]));
    let u = cross(r, f);
    let view = [r[0], u[0], -f[0], 0.0, r[1], u[1], -f[1], 0.0, r[2], u[2], -f[2], 0.0,
        -dot(r, eye), -dot(u, eye), dot(f, eye), 1.0];
    let (t, near, far) = (1.0 / (30f32.to_radians()).tan(), 0.1f32, 120.0f32);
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

struct Gpu {
    device: wgpu::Device, queue: wgpu::Queue, pipeline: wgpu::RenderPipeline,
    bind: wgpu::BindGroup, uniform: wgpu::Buffer,
    chunk: wgpu::Buffer, chunk_n: u32, hud: wgpu::Buffer, hud_n: u32,
    depth: Option<(u32, u32, wgpu::TextureView)>, backend: String,
}
fn buffer(device: &wgpu::Device, queue: &wgpu::Queue, data: &[u8], usage: wgpu::BufferUsages) -> wgpu::Buffer {
    let b = device.create_buffer(&wgpu::BufferDescriptor {
        label: None, size: data.len() as u64, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    queue.write_buffer(&b, 0, data); b
}
async fn init_gpu(instance: &wgpu::Instance, surface: Option<&wgpu::Surface<'_>>, format: wgpu::TextureFormat) -> Result<Gpu, String> {
    // Satu percobaan pada instance ini. Pemanggil mencoba Vulkan dulu,
    // lalu instance+surface GLES baru — surface tidak boleh dipakai
    // lintas instance/backend.
    let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: surface, force_fallback_adapter: false, ..Default::default() }).await
        .map_err(|e| e.to_string())?;
    let info = adapter.get_info();
    let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("spike-wgpu"), required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::downlevel_defaults(), ..Default::default() }).await
        .map_err(|e| e.to_string())?;
    Ok(build_gpu(device, queue, format, format!("{:?} {}", info.backend, info.name)))
}
fn build_gpu(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat, backend: String) -> Gpu {
    let atlas = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("atlas"), size: wgpu::Extent3d { width: 160, height: 32, depth_or_array_layers: 1 },
        mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[], texture_binding_view_dimension: None });
    queue.write_texture(wgpu::TexelCopyTextureInfo { texture: &atlas, mip_level: 0,
        origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        &atlas_rgba(), wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(160 * 4), rows_per_image: Some(32) },
        wgpu::Extent3d { width: 160, height: 32, depth_or_array_layers: 1 });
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
            ]})] },
        fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })] }),
        primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
        depth_stencil: Some(wgpu::DepthStencilState { format: wgpu::TextureFormat::Depth24Plus,
            depth_write_enabled: Some(true), depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: Default::default(), bias: Default::default() }),
        multisample: Default::default(), multiview_mask: None, cache: None });
    let cv = chunk_vertices();
    let chunk = buffer(&device, &queue, bytemuck::cast_slice(&cv), wgpu::BufferUsages::VERTEX);
    let hv = hud_vertices("WGPU 31");
    let hud = buffer(&device, &queue, bytemuck::cast_slice(&vec![<Vertex as bytemuck::Zeroable>::zeroed(); 4096]), wgpu::BufferUsages::VERTEX);
    queue.write_buffer(&hud, 0, bytemuck::cast_slice(&hv));
    Gpu { device, queue, pipeline, bind, uniform, chunk, chunk_n: cv.len() as u32,
        hud, hud_n: hv.len() as u32, depth: None, backend }
}
impl Gpu {
    fn set_hud(&mut self, text: &str) {
        let hv = hud_vertices(text);
        self.hud_n = ((hv.len() as u32).min(4096) / 3) * 3;
        self.queue.write_buffer(&self.hud, 0, bytemuck::cast_slice(&hv[..self.hud_n as usize]));
    }
    fn render(&mut self, view: &wgpu::TextureView, w: u32, h: u32, angle: f32) {
        if self.depth.as_ref().map(|d| (d.0, d.1)) != Some((w, h)) {
            let t = self.device.create_texture(&wgpu::TextureDescriptor { label: Some("depth"),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth24Plus, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[], texture_binding_view_dimension: None });
            self.depth = Some((w, h, t.create_view(&Default::default())));
        }
        self.queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&mvp(angle, w as f32 / h as f32)));
        let mut enc = self.device.create_command_encoder(&Default::default());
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
            pass.set_vertex_buffer(0, self.chunk.slice(..));
            pass.draw(0..self.chunk_n, 0..1);
            pass.set_vertex_buffer(0, self.hud.slice(..));
            pass.draw(0..self.hud_n, 0..1);
        }
        self.queue.submit([enc.finish()]);
    }
}

/// Headless: render offscreen N frame (tanpa vsync), ukur submit+selesai
/// GPU per frame, tulis frame terakhir sebagai PPM. Angka host saja.
pub fn headless(frames: u32, ppm: &str) -> Result<String, String> {
    let (w, h) = (1280u32, 720u32);
    let frames = frames.max(1);
    let mut gpu = None; let mut last = String::new();
    for backends in [wgpu::Backends::VULKAN, wgpu::Backends::GL] {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends, ..wgpu::InstanceDescriptor::new_without_display_handle() });
        match pollster::block_on(init_gpu(&instance, None, wgpu::TextureFormat::Rgba8UnormSrgb)) {
            Ok(g) => { gpu = Some(g); break; }
            Err(e) => last = format!("{backends:?}: {e}"),
        }
    }
    let mut gpu = gpu.ok_or_else(|| format!("tidak ada adapter Vulkan/GLES: {last}"))?;
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor { label: None,
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[], texture_binding_view_dimension: None });
    let view = target.create_view(&Default::default());
    let mut times = Vec::new();
    for i in 0..frames {
        let t0 = Instant::now();
        gpu.render(&view, w, h, 0.7 + i as f32 * 0.01);
        gpu.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None })
            .map_err(|e| e.to_string())?;
        times.push(t0.elapsed().as_secs_f64() * 1000.0);
    }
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
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let avg = times.iter().sum::<f64>() / times.len() as f64;
    let p95 = times[(times.len() as f64 * 0.95) as usize % times.len()];
    Ok(format!("backend={} chunk_vertex={} frames={} avg_ms={:.3} p95_ms={:.3} fps_setara={:.1} ppm={}",
        gpu.backend, gpu.chunk_n, frames, avg, p95, 1000.0 / avg, ppm))
}

// ---- Windowed (Linux + Android) ----
struct App {
    window: Option<Arc<winit::window::Window>>,
    surface: Option<wgpu::Surface<'static>>,
    gpu: Option<Gpu>, config: Option<wgpu::SurfaceConfiguration>,
    start: Instant, frames: u32, fps_at: Instant, fps: u32,
}
impl winit::application::ApplicationHandler for App {
    fn resumed(&mut self, el: &winit::event_loop::ActiveEventLoop) {
        if self.window.is_some() { return; }
        let window = Arc::new(el.create_window(winit::window::Window::default_attributes()
            .with_title("Muse N One — spike wgpu")).expect("window"));
        let mut chosen = None; let mut last = String::new();
        for backends in [wgpu::Backends::VULKAN, wgpu::Backends::GL] {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
                backends,
                ..wgpu::InstanceDescriptor::new_with_display_handle(Box::new(el.owned_display_handle())) });
            let Ok(surface) = instance.create_surface(window.clone()) else { continue };
            let Ok(adapter) = pollster::block_on(instance.request_adapter(
                &wgpu::RequestAdapterOptions { compatible_surface: Some(&surface), ..Default::default() }))
                else { last = format!("{backends:?} adapter"); continue };
            let caps = surface.get_capabilities(&adapter);
            if caps.formats.is_empty() || caps.alpha_modes.is_empty() { continue; }
            let format = caps.formats.iter().copied()
                .find(|f| matches!(f, wgpu::TextureFormat::Bgra8UnormSrgb | wgpu::TextureFormat::Rgba8UnormSrgb))
                .unwrap_or(caps.formats[0]);
            match pollster::block_on(init_gpu(&instance, Some(&surface), format)) {
                Ok(gpu) => { chosen = Some((surface, gpu, format, caps.alpha_modes[0])); break; }
                Err(e) => last = format!("{backends:?}: {e}"),
            }
        }
        let (surface, gpu, format, alpha_mode) = chosen
            .unwrap_or_else(|| panic!("tidak ada adapter Vulkan/GLES: {last}"));
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration { usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format, color_space: wgpu::SurfaceColorSpace::Auto,
            width: size.width.max(1), height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync, desired_maximum_frame_latency: 2,
            alpha_mode, view_formats: vec![] };
        eprintln!("spike-wgpu backend={} format={format:?}", gpu.backend);
        surface.configure(&gpu.device, &config);
        self.window = Some(window); self.surface = Some(surface);
        self.gpu = Some(gpu); self.config = Some(config);
        self.window.as_ref().unwrap().request_redraw();
    }
    fn suspended(&mut self, _el: &winit::event_loop::ActiveEventLoop) {
        self.surface = None; self.window = None; self.gpu = None; self.config = None;
    }
    fn window_event(&mut self, el: &winit::event_loop::ActiveEventLoop,
        _id: winit::window::WindowId, event: winit::event::WindowEvent) {
        use winit::event::WindowEvent;
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(size) => {
                if let (Some(s), Some(g), Some(c)) = (&self.surface, &self.gpu, &mut self.config) {
                    c.width = size.width.max(1); c.height = size.height.max(1);
                    s.configure(&g.device, c);
                }
            }
            WindowEvent::RedrawRequested => {
                let (Some(surface), Some(gpu), Some(config), Some(window)) =
                    (&self.surface, &mut self.gpu, &self.config, &self.window) else { return };
                let frame = match surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
                    wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                        surface.configure(&gpu.device, config); window.request_redraw(); return;
                    }
                    _ => { window.request_redraw(); return; }
                };
                let view = frame.texture.create_view(&Default::default());
                gpu.render(&view, config.width, config.height, self.start.elapsed().as_secs_f32() * 0.25);
                gpu.queue.present(frame);
                self.frames += 1;
                if self.fps_at.elapsed().as_secs_f32() >= 1.0 {
                    self.fps = self.frames; self.frames = 0; self.fps_at = Instant::now();
                    eprintln!("spike-wgpu fps={}", self.fps);
                    gpu.set_hud(&format!("FPS {}", self.fps));
                }
                window.request_redraw();
            }
            _ => {}
        }
    }
}
pub fn run_windowed() {
    let el = winit::event_loop::EventLoop::new().expect("event loop");
    let mut app = App { window: None, surface: None, gpu: None, config: None,
        start: Instant::now(), frames: 0, fps_at: Instant::now(), fps: 0 };
    el.run_app(&mut app).expect("run");
}
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    let el = winit::event_loop::EventLoop::builder().with_android_app(app).build().expect("event loop");
    let mut a = App { window: None, surface: None, gpu: None, config: None,
        start: Instant::now(), frames: 0, fps_at: Instant::now(), fps: 0 };
    el.run_app(&mut a).expect("run");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chunk_dan_hud_valid() {
        let c = chunk_vertices();
        assert!(c.len() > 1000 && c.len() % 3 == 0, "chunk {} vertex", c.len());
        assert!(c.iter().all(|v| v.pos.iter().all(|x| x.is_finite())));
        assert!(hud_vertices("FPS 60").len() > 50);
        assert_eq!(atlas_rgba().len(), 160 * 32 * 4);
        assert!(mvp(0.7, 16.0 / 9.0).iter().all(|x| x.is_finite()));
        assert!((0..24).all(|x| (0..24).all(|z| (0..=8).contains(&height(x, z)))));
    }
}
