// Renderer wgpu: mengeksekusi antrean perintah platform.rs
// dalam urutan gambar yang sama seperti macroquad lama
// (langit 2D -> mesh 3D fog/alpha-test -> HUD 2D), satu pass,
// depth LessEqual untuk 3D dan Always tanpa tulis untuk 2D.
// Warna dipertahankan mentah (format Unorm, bukan sRGB) supaya
// tampilan pixel tidak berubah dari framebuffer lama; bila
// surface hanya menyediakan sRGB, shader mengonversi balik.
use crate::platform::*;
use std::collections::HashMap;

pub(crate) const SHADER: &str = r#"
struct U {
    mvp: mat4x4<f32>,
    cam_pos: vec3<f32>, fog_near: f32,
    fog_color: vec3<f32>, fog_far: f32,
    screen: vec2<f32>, mode: f32, srgb: f32,
}
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;
struct Vs {
    @builtin(position) p: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) col: vec4<f32>,
    @location(2) fog_f: f32,
}
@vertex fn vs(@location(0) pos: vec3<f32>,
              @location(1) uv: vec2<f32>,
              @location(2) col: vec4<f32>) -> Vs {
    var o: Vs;
    o.uv = uv; o.col = col; o.fog_f = 0.0;
    if (u.mode < 0.5) {
        o.p = vec4<f32>(pos.x * 2.0 / u.screen.x - 1.0,
                        1.0 - pos.y * 2.0 / u.screen.y, 0.0, 1.0);
    } else {
        o.p = u.mvp * vec4<f32>(pos, 1.0);
        let d = distance(pos, u.cam_pos);
        let span = max(u.fog_far - u.fog_near, 0.0001);
        o.fog_f = clamp((d - u.fog_near) / span,
                        0.0, 1.0);
    }
    return o;
}
@fragment fn fs(v: Vs) -> @location(0) vec4<f32> {
    var c = textureSample(tex, samp, v.uv) * v.col;
    if (u.mode > 0.5) {
        if (c.a < 0.45) { discard; }
        let over = max(c.rgb - vec3<f32>(1.0), vec3<f32>(0.0));
        let bloom = dot(over, vec3<f32>(0.299, 0.587, 0.114)) * 0.24;
        var rgb = c.rgb / (vec3<f32>(1.0) + over * 0.45) + vec3<f32>(bloom);
        let lum = dot(rgb, vec3<f32>(0.299, 0.587, 0.114));
        let sh_w = smoothstep(0.42, 0.0, lum) * 0.075;
        let hi_w = smoothstep(0.58, 1.0, lum) * 0.06;
        rgb = mix(rgb, rgb * vec3<f32>(0.88, 0.93, 1.12), sh_w);
        rgb = mix(rgb, rgb * vec3<f32>(1.07, 1.03, 0.95), hi_w);
        let fog_k = clamp(mix(v.fog_f * 0.18, v.fog_f * v.fog_f, v.fog_f), 0.0, 1.0);
        rgb = mix(rgb, u.fog_color, fog_k);
        let sc = v.p.xy / max(u.screen, vec2<f32>(1.0)) - vec2<f32>(0.5);
        let vig = 1.0 - smoothstep(0.30, 0.85, dot(sc, sc) * 2.35) * 0.22;
        c = vec4<f32>(rgb * vig, c.a);
    }
    if (u.srgb > 0.5) {
        c = vec4<f32>(pow(clamp(c.rgb, vec3<f32>(0.0), vec3<f32>(1.0)),
                           vec3<f32>(2.2)), c.a);
    }
    return c;
}
"#;
const UNIFORM_SIZE: usize = 112;
const UNIFORM_STRIDE: usize = 256;
const INIT_UNIFORMS: usize = 64;

fn next_uniform_cap(cur: usize, need: usize) -> usize {
    let mut cap = cur.max(INIT_UNIFORMS);
    while cap < need { cap *= 2; }
    cap
}
fn push_uniform(uniforms: &mut Vec<[u8; UNIFORM_SIZE]>,
                bytes: [u8; UNIFORM_SIZE]) -> u32 {
    if let Some(idx) = uniforms.iter().position(|u| *u == bytes) {
        return idx as u32;
    }
    uniforms.push(bytes);
    (uniforms.len() - 1) as u32
}
fn make_bind_group(device: &wgpu::Device, layout: &wgpu::BindGroupLayout,
                   uniform: &wgpu::Buffer, view: &wgpu::TextureView,
                   sampler: &wgpu::Sampler) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None, layout, entries: &[
            wgpu::BindGroupEntry { binding: 0, resource:
                wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: uniform, offset: 0,
                    size: wgpu::BufferSize::new(UNIFORM_SIZE as u64) }) },
            wgpu::BindGroupEntry { binding: 1, resource:
                wgpu::BindingResource::TextureView(view) },
            wgpu::BindGroupEntry { binding: 2, resource:
                wgpu::BindingResource::Sampler(sampler) },
        ]})
}

#[derive(Clone, Copy, PartialEq)]
enum TexKey { White, Font, Id(u32) }
struct Prepared {
    tex: TexKey, uniform: u32,
    mesh: Option<u64>, // None = buffer dinamis frame ini
    index_start: u32, index_end: u32,
}
struct GpuMesh {
    vertex: wgpu::Buffer, index: wgpu::Buffer, index_n: u32,
    last_frame: u64, bytes: usize,
}
struct DynBuf { buf: wgpu::Buffer, cap: usize }
impl DynBuf {
    fn new(device: &wgpu::Device, usage: wgpu::BufferUsages) -> DynBuf {
        DynBuf { buf: device.create_buffer(&wgpu::BufferDescriptor {
            label: None, size: 65536,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false }), cap: 65536 }
    }
    fn write(&mut self, device: &wgpu::Device, queue: &wgpu::Queue,
             data: &[u8], usage: wgpu::BufferUsages) {
        if data.len() > self.cap {
            let mut cap = self.cap.max(65536);
            while cap < data.len() { cap *= 2; }
            self.buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: None, size: cap as u64,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false });
            self.cap = cap;
        }
        if !data.is_empty() { queue.write_buffer(&self.buf, 0, data); }
    }
}
pub(crate) struct Renderer {
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    pub(crate) backend: String,
    format: wgpu::TextureFormat,
    pipe2d: wgpu::RenderPipeline,
    pipe3d: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler_nearest: wgpu::Sampler,
    sampler_linear: wgpu::Sampler,
    uniform: wgpu::Buffer,
    uniform_cap: usize,
    white_view: wgpu::TextureView,
    white_bind: wgpu::BindGroup,
    font_tex: wgpu::Texture,
    font_view: wgpu::TextureView,
    font_bind: wgpu::BindGroup,
    tex_cache: HashMap<u32, (wgpu::TextureView, bool, wgpu::BindGroup)>,
    mesh_cache: HashMap<u64, GpuMesh>,
    seen_mesh: HashMap<u64, u64>,
    dyn_v: DynBuf, dyn_i: DynBuf,
    depth: Option<(u32, u32, wgpu::TextureView)>,
    frame: u64,
}
fn make_buffer(device: &wgpu::Device, queue: &wgpu::Queue, data: &[u8],
               usage: wgpu::BufferUsages) -> wgpu::Buffer {
    let b = device.create_buffer(&wgpu::BufferDescriptor {
        label: None, size: (data.len() as u64).max(16),
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false });
    if !data.is_empty() { queue.write_buffer(&b, 0, data); }
    b
}
fn mesh_gpu_verts(mesh: &Mesh) -> Vec<GpuVertex> {
    mesh.vertices.iter().map(|v| GpuVertex {
        pos: [v.position.x, v.position.y, v.position.z],
        uv: [v.uv.x, v.uv.y],
        color: [v.color[0] as f32 / 255.0, v.color[1] as f32 / 255.0,
                v.color[2] as f32 / 255.0, v.color[3] as f32 / 255.0],
    }).collect()
}
pub(crate) fn camera_mvp(cam: &Camera3D, aspect: f32) -> [f32; 16] {
    let fwd = (cam.target - cam.position).normalize_or_zero();
    let right = fwd.cross(cam.up).normalize_or_zero();
    let up = right.cross(fwd);
    let (near, far) = (cam.z_near.max(0.001), cam.z_far.max(cam.z_near + 0.01));
    let f = 1.0 / (cam.fovy.max(0.01) / 2.0).tan();
    let aspect = cam.aspect.unwrap_or(aspect).max(0.01);
    // baris view lalu proyeksi wgpu (z 0..w)
    let view = [
        [right.x, right.y, right.z, -right.dot(cam.position)],
        [up.x, up.y, up.z, -up.dot(cam.position)],
        [-fwd.x, -fwd.y, -fwd.z, fwd.dot(cam.position)],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let proj = [
        [f / aspect, 0.0, 0.0, 0.0],
        [0.0, f, 0.0, 0.0],
        [0.0, 0.0, far / (near - far), near * far / (near - far)],
        [0.0, 0.0, -1.0, 0.0],
    ];
    let mut m = [[0.0f32; 4]; 4];
    for r in 0..4 { for c in 0..4 {
        m[r][c] = (0..4).map(|k| proj[r][k] * view[k][c]).sum();
    } }
    // WGSL mat4x4 = kolom mayor
    let mut out = [0.0f32; 16];
    for c in 0..4 { for r in 0..4 { out[c * 4 + r] = m[r][c]; } }
    out
}
impl Renderer {
    pub(crate) fn new(device: wgpu::Device, queue: wgpu::Queue,
                      format: wgpu::TextureFormat, backend: String) -> Renderer {
        let layout = device.create_bind_group_layout(
            &wgpu::BindGroupLayoutDescriptor { label: None, entries: &[
                wgpu::BindGroupLayoutEntry { binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX
                        | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: wgpu::BufferSize::new(UNIFORM_SIZE as u64) },
                    count: None },
                wgpu::BindGroupLayoutEntry { binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false },
                    count: None },
                wgpu::BindGroupLayoutEntry { binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None },
            ]});
        let uniform_cap = INIT_UNIFORMS;
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: None, size: (UNIFORM_STRIDE * uniform_cap) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false });
        let sampler_nearest = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default() });
        let sampler_linear = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default() });
        let mk_tex = |w: u32, h: u32| device.create_texture(
            &wgpu::TextureDescriptor { label: None,
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1, sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::COPY_DST,
                view_formats: &[], texture_binding_view_dimension: None });
        let white = mk_tex(1, 1);
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &white, mip_level: 0,
                origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            &[255, 255, 255, 255],
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4),
                                          rows_per_image: Some(1) },
            wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 });
        let white_view = white.create_view(&Default::default());
        let white_bind = make_bind_group(
            &device, &layout, &uniform, &white_view, &sampler_nearest);
        let font_tex = mk_tex(FONT_ATLAS, FONT_ATLAS);
        let font_view = font_tex.create_view(&Default::default());
        let font_bind = make_bind_group(
            &device, &layout, &uniform, &font_view, &sampler_linear);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None, source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let pl_layout = device.create_pipeline_layout(
            &wgpu::PipelineLayoutDescriptor { label: None,
                bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let mk_pipe = |depth_write: bool, depth_compare: wgpu::CompareFunction| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: None, layout: Some(&pl_layout),
                vertex: wgpu::VertexState { module: &shader,
                    entry_point: Some("vs"), compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: 36, step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[
                            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 },
                            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 12, shader_location: 1 },
                            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 20, shader_location: 2 },
                        ] })] },
                fragment: Some(wgpu::FragmentState { module: &shader,
                    entry_point: Some("fs"), compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL })] }),
                primitive: wgpu::PrimitiveState { cull_mode: None,
                    ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth24Plus,
                    depth_write_enabled: Some(depth_write),
                    depth_compare: Some(depth_compare),
                    stencil: Default::default(), bias: Default::default() }),
                multisample: Default::default(), multiview_mask: None, cache: None })
        };
        let pipe2d = mk_pipe(false, wgpu::CompareFunction::Always);
        let pipe3d = mk_pipe(true, wgpu::CompareFunction::LessEqual);
        font_atlas_invalidate();
        let dyn_v = DynBuf::new(&device, wgpu::BufferUsages::VERTEX);
        let dyn_i = DynBuf::new(&device, wgpu::BufferUsages::INDEX);
        Renderer { device, queue, backend, format, pipe2d, pipe3d, layout,
                   sampler_nearest, sampler_linear, uniform, uniform_cap,
                   white_view, white_bind, font_tex, font_view, font_bind,
                   tex_cache: HashMap::new(), mesh_cache: HashMap::new(),
                   seen_mesh: HashMap::new(), dyn_v, dyn_i,
                   depth: None, frame: 0 }
    }
    fn ensure_uniform_cap(&mut self, need: usize) {
        if need <= self.uniform_cap { return; }
        self.uniform_cap = next_uniform_cap(self.uniform_cap, need);
        self.uniform = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None, size: (UNIFORM_STRIDE * self.uniform_cap) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false });
        self.white_bind = make_bind_group(&self.device, &self.layout,
            &self.uniform, &self.white_view, &self.sampler_nearest);
        self.font_bind = make_bind_group(&self.device, &self.layout,
            &self.uniform, &self.font_view, &self.sampler_linear);
        for (_, (view, linear, bind)) in &mut self.tex_cache {
            let samp = if *linear { &self.sampler_linear }
                       else { &self.sampler_nearest };
            *bind = make_bind_group(
                &self.device, &self.layout, &self.uniform, view, samp);
        }
    }
    fn srgb(&self) -> bool {
        matches!(self.format, wgpu::TextureFormat::Bgra8UnormSrgb
            | wgpu::TextureFormat::Rgba8UnormSrgb)
    }
    fn ensure_texture(&mut self, tex: &Texture2D) -> TexKey {
        let id = tex.id;
        if self.tex_cache.contains_key(&id) { return TexKey::Id(id); }
        let data = tex.data.lock().unwrap();
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: data.width, height: data.height,
                                   depth_or_array_layers: 1 },
            mip_level_count: 1, sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[], texture_binding_view_dimension: None });
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &tex, mip_level: 0,
                origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            &data.rgba,
            wgpu::TexelCopyBufferLayout { offset: 0,
                bytes_per_row: Some(data.width * 4),
                rows_per_image: Some(data.height) },
            wgpu::Extent3d { width: data.width, height: data.height,
                             depth_or_array_layers: 1 });
        let linear = data.filter == FilterMode::Linear;
        let sampler = if linear {
            &self.sampler_linear
        } else { &self.sampler_nearest };
        let view = tex.create_view(&Default::default());
        let bind = make_bind_group(
            &self.device, &self.layout, &self.uniform, &view, sampler);
        self.tex_cache.insert(id, (view, linear, bind));
        TexKey::Id(id)
    }
    fn uniform_bytes(&self, w: u32, h: u32, mode: f32,
                     cam: Option<(&Camera3D, &Option<MaterialUniforms>)>) -> [u8; UNIFORM_SIZE] {
        let mut vals = [0.0f32; UNIFORM_SIZE / 4];
        match cam {
            Some((c, mat)) => {
                vals[..16].copy_from_slice(&camera_mvp(c, w as f32 / h.max(1) as f32));
                vals[16] = c.position.x; vals[17] = c.position.y; vals[18] = c.position.z;
                let (fog_color, fog_range) = match mat {
                    Some(m) => (m.fog_color, m.fog_range),
                    None => ([0.0; 3], [1.0e9, 1.0e9 + 1.0]),
                };
                vals[19] = fog_range[0];
                vals[20] = fog_color[0]; vals[21] = fog_color[1]; vals[22] = fog_color[2];
                vals[23] = fog_range[1];
            }
            None => { vals[0] = 1.0; vals[5] = 1.0; vals[10] = 1.0; vals[15] = 1.0; }
        }
        vals[24] = w as f32; vals[25] = h as f32;
        vals[26] = mode; vals[27] = if self.srgb() { 1.0 } else { 0.0 };
        let mut out = [0u8; UNIFORM_SIZE];
        for (i, v) in vals.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes());
        }
        out
    }
    pub(crate) fn render(&mut self, view: &wgpu::TextureView,
                         w: u32, h: u32, clear: Color, draws: Vec<DrawCmd>) {
        if w == 0 || h == 0 { return; }
        let max_dim = self.device.limits().max_texture_dimension_2d.max(1);
        let (w, h) = (w.min(max_dim), h.min(max_dim));
        self.tex_cache.retain(|id, _| platform_texture(*id).is_some());
        self.frame += 1;
        // upload glyph baru (wilayah kotor saja)
        if let Some((x, y, gw, gh, rgba)) = font_atlas_dirty() {
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &self.font_tex, mip_level: 0,
                    origin: wgpu::Origin3d { x, y, z: 0 },
                    aspect: wgpu::TextureAspect::All },
                &rgba,
                wgpu::TexelCopyBufferLayout { offset: 0,
                    bytes_per_row: Some(gw * 4), rows_per_image: Some(gh) },
                wgpu::Extent3d { width: gw, height: gh, depth_or_array_layers: 1 });
        }
        let mut dyn_verts: Vec<GpuVertex> = Vec::new();
        let mut dyn_idx: Vec<u32> = Vec::new();
        let mut uniforms: Vec<[u8; UNIFORM_SIZE]> = Vec::new();
        let mut prepared: Vec<Prepared> = Vec::new();
        for cmd in draws {
            match cmd {
                DrawCmd::Tri2 { tex, verts, indices } => {
                    let key = match &tex {
                        None => TexKey::White,
                        Some(TexRef::Font) => TexKey::Font,
                        Some(TexRef::Tex(t)) => self.ensure_texture(t),
                    };
                    let base = dyn_verts.len() as u32;
                    let start = dyn_idx.len() as u32;
                    dyn_verts.extend_from_slice(&verts);
                    dyn_idx.extend(indices.iter().map(|i| i + base));
                    let ub = self.uniform_bytes(w, h, 0.0, None);
                    let uniform = push_uniform(&mut uniforms, ub);
                    // gabung dengan draw 2D sebelumnya se-tekstur
                    if let Some(last) = prepared.last_mut() {
                        if last.mesh.is_none() && last.tex == key
                            && last.uniform == uniform
                            && last.index_end == start {
                            last.index_end = dyn_idx.len() as u32;
                            continue;
                        }
                    }
                    prepared.push(Prepared { tex: key, uniform, mesh: None,
                        index_start: start, index_end: dyn_idx.len() as u32 });
                }
                DrawCmd::Mesh { mesh, camera, material } => {
                    if mesh.indices.is_empty() { continue; }
                    let key = match &mesh.texture {
                        Some(t) => self.ensure_texture(t),
                        None => TexKey::White,
                    };
                    let ub = self.uniform_bytes(w, h, 1.0,
                                                 Some((&camera, &material)));
                    let uniform = push_uniform(&mut uniforms, ub);
                    if let Some(gm) = self.mesh_cache.get_mut(&mesh.id) {
                        gm.last_frame = self.frame;
                        prepared.push(Prepared { tex: key, uniform,
                            mesh: Some(mesh.id), index_start: 0,
                            index_end: gm.index_n });
                    } else if self.seen_mesh.contains_key(&mesh.id) {
                        // mesh yang sama tampil lagi (chunk/room):
                        // cache buffer GPU-nya sekali.
                        let verts = mesh_gpu_verts(&mesh);
                        let idx: Vec<u32> = mesh.indices.iter()
                            .map(|i| *i as u32).collect();
                        let bytes = verts.len() * 36 + idx.len() * 4;
                        let gm = GpuMesh {
                            vertex: make_buffer(&self.device, &self.queue,
                                bytemuck::cast_slice(&verts),
                                wgpu::BufferUsages::VERTEX),
                            index: make_buffer(&self.device, &self.queue,
                                bytemuck::cast_slice(&idx),
                                wgpu::BufferUsages::INDEX),
                            index_n: idx.len() as u32,
                            last_frame: self.frame, bytes };
                        let n = gm.index_n;
                        self.mesh_cache.insert(mesh.id, gm);
                        prepared.push(Prepared { tex: key, uniform,
                            mesh: Some(mesh.id), index_start: 0, index_end: n });
                    } else {
                        self.seen_mesh.insert(mesh.id, self.frame);
                        let verts = mesh_gpu_verts(&mesh);
                        let base = dyn_verts.len() as u32;
                        let start = dyn_idx.len() as u32;
                        dyn_verts.extend_from_slice(&verts);
                        dyn_idx.extend(mesh.indices.iter()
                            .map(|i| *i as u32 + base));
                        prepared.push(Prepared { tex: key, uniform,
                            mesh: Some(u64::MAX), // dinamis tapi 3D
                            index_start: start,
                            index_end: dyn_idx.len() as u32 });
                    }
                }
            }
        }
        // prune: seen basi + cache mesh lama / terlalu besar
        let frame = self.frame;
        self.seen_mesh.retain(|_, f| frame - *f <= 2);
        let cache_bytes: usize = self.mesh_cache.values().map(|m| m.bytes).sum();
        if cache_bytes > 256 * 1024 * 1024 {
            self.mesh_cache.retain(|_, m| frame - m.last_frame <= 60);
        } else {
            self.mesh_cache.retain(|_, m| frame - m.last_frame <= 900);
        }
        // upload dinamis + uniform
        let vbytes: &[u8] = bytemuck::cast_slice(&dyn_verts);
        self.dyn_v.write(&self.device, &self.queue, vbytes,
                         wgpu::BufferUsages::VERTEX);
        let ibytes: &[u8] = bytemuck::cast_slice(&dyn_idx);
        self.dyn_i.write(&self.device, &self.queue, ibytes,
                         wgpu::BufferUsages::INDEX);
        if !uniforms.is_empty() {
            self.ensure_uniform_cap(uniforms.len());
            let mut packed = vec![0u8; uniforms.len() * UNIFORM_STRIDE];
            for (i, u) in uniforms.iter().enumerate() {
                packed[i * UNIFORM_STRIDE..i * UNIFORM_STRIDE + UNIFORM_SIZE]
                    .copy_from_slice(u);
            }
            self.queue.write_buffer(&self.uniform, 0, &packed);
        }
        if self.depth.as_ref().map(|d| (d.0, d.1)) != Some((w, h)) {
            let t = self.device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1, sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth24Plus,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[], texture_binding_view_dimension: None });
            self.depth = Some((w, h, t.create_view(&Default::default())));
        }
        let conv = |c: f32| if self.srgb() {
            c.clamp(0.0, 1.0).powf(2.2) as f64
        } else { c.clamp(0.0, 1.0) as f64 };
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view, depth_slice: None, resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: conv(clear.r), g: conv(clear.g),
                            b: conv(clear.b), a: clear.a.clamp(0.0, 1.0) as f64 }),
                        store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: Some(
                    wgpu::RenderPassDepthStencilAttachment {
                        view: &self.depth.as_ref().unwrap().2,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store }),
                        stencil_ops: None }),
                timestamp_writes: None, occlusion_query_set: None,
                multiview_mask: None });
            let mut cur_pipe3d: Option<bool> = None;
            for p in &prepared {
                if p.index_start >= p.index_end { continue; }
                let is3d = p.mesh.is_some();
                if cur_pipe3d != Some(is3d) {
                    pass.set_pipeline(if is3d { &self.pipe3d } else { &self.pipe2d });
                    cur_pipe3d = Some(is3d);
                }
                let bind = match p.tex {
                    TexKey::White => &self.white_bind,
                    TexKey::Font => &self.font_bind,
                    TexKey::Id(id) => self.tex_cache.get(&id)
                        .map_or(&self.white_bind, |t| &t.2),
                };
                pass.set_bind_group(0, bind,
                    &[p.uniform * UNIFORM_STRIDE as u32]);
                match p.mesh {
                    Some(id) if id != u64::MAX => {
                        let gm = &self.mesh_cache[&id];
                        pass.set_vertex_buffer(0, gm.vertex.slice(..));
                        pass.set_index_buffer(gm.index.slice(..),
                                              wgpu::IndexFormat::Uint32);
                    }
                    _ => {
                        pass.set_vertex_buffer(0, self.dyn_v.buf.slice(..));
                        pass.set_index_buffer(self.dyn_i.buf.slice(..),
                                              wgpu::IndexFormat::Uint32);
                    }
                }
                pass.draw_indexed(p.index_start..p.index_end, 0, 0..1);
            }
        }
        self.queue.submit([enc.finish()]);
    }
}
// Adapter headless (preview/bukti pipeline): Vulkan dulu, GLES.
pub(crate) fn create_headless() -> Result<Renderer, String> {
    let mut errors = Vec::new();
    for backends in [wgpu::Backends::VULKAN, wgpu::Backends::GL] {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends, ..wgpu::InstanceDescriptor::new_without_display_handle() });
        let adapter = match pollster::block_on(instance.request_adapter(
            &wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: None, ..Default::default() })) {
            Ok(a) => a,
            Err(e) => { errors.push(format!("{backends:?}: {e}")); continue; }
        };
        let info = adapter.get_info();
        match pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor { label: Some("muse-n-one"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::downlevel_defaults()
                    .using_resolution(adapter.limits()),
                ..Default::default() })) {
            Ok((device, queue)) => return Ok(Renderer::new(
                device, queue, wgpu::TextureFormat::Rgba8Unorm,
                format!("{:?} {}", info.backend, info.name))),
            Err(e) => errors.push(format!("{backends:?} device: {e}")),
        }
    }
    Err(errors.join("; "))
}
pub(crate) fn render_headless_ppm(renderer: &mut Renderer, w: u32, h: u32,
                                  clear: Color, draws: Vec<DrawCmd>,
                                  path: &str) -> Result<(), String> {
    let tex = renderer.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1, sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[], texture_binding_view_dimension: None });
    let view = tex.create_view(&Default::default());
    renderer.render(&view, w, h, clear, draws);
    let bytes_per_row = (w * 4 + 255) & !255;
    let buf = renderer.device.create_buffer(&wgpu::BufferDescriptor {
        label: None, size: (bytes_per_row * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false });
    let mut enc = renderer.device.create_command_encoder(&Default::default());
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { texture: &tex, mip_level: 0,
            origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        wgpu::TexelCopyBufferInfo { buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout { offset: 0,
                bytes_per_row: Some(bytes_per_row), rows_per_image: Some(h) } },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 });
    renderer.queue.submit([enc.finish()]);
    let slice = buf.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    renderer.device.poll(wgpu::PollType::wait_indefinitely())
        .map_err(|e| e.to_string())?;
    let data = slice.get_mapped_range().map_err(|e| e.to_string())?;
    let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
    for row in 0..h {
        let start = (row * bytes_per_row) as usize;
        for col in 0..w {
            let i = start + (col * 4) as usize;
            ppm.extend_from_slice(&data[i..i + 3]);
        }
    }
    drop(data);
    buf.unmap();
    std::fs::write(path, ppm).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mvp_near_far_dan_tengah() {
        let cam = Camera3D { position: vec3(0.0, 0.0, 0.0),
            target: vec3(0.0, 0.0, -1.0), up: Vec3::Y,
            fovy: 90.0f32.to_radians(), z_near: 0.1, z_far: 100.0,
            ..Default::default() };
        let m = camera_mvp(&cam, 1.0);
        let apply = |p: Vec3| {
            let v = [p.x, p.y, p.z, 1.0];
            let mut o = [0.0f32; 4];
            for r in 0..4 {
                o[r] = (0..4).map(|c| m[c * 4 + r] * v[c]).sum();
            }
            [o[0] / o[3], o[1] / o[3], o[2] / o[3]]
        };
        assert!(apply(vec3(0.0, 0.0, -0.1))[2].abs() < 1e-4);
        assert!((apply(vec3(0.0, 0.0, -100.0))[2] - 1.0).abs() < 1e-4);
        let c = apply(vec3(0.0, 0.0, -10.0));
        assert!(c[0].abs() < 1e-5 && c[1].abs() < 1e-5);
        assert!(apply(vec3(10.0, 0.0, -10.0))[0] > 0.99);
        assert!(apply(vec3(0.0, 10.0, -10.0))[1] > 0.99);
    }
    #[test]
    fn wgpu_shader_fog_guard_dan_font_atlas_reset() {
        assert!(SHADER.contains("max(u.fog_far - u.fog_near"));
        platform_set_size(1280, 720);
        let _ = draw_text("Muse", 10.0, 20.0, 16.0, WHITE);
        let _ = platform_take_draws();
        font_atlas_invalidate();
        assert!(font_atlas_dirty().is_some());
        platform_end_frame();
    }
    #[test]
    fn uniform_tumbuh_melewati_kapasitas_awal() {
        let mut uniforms = Vec::new();
        for i in 0..80u32 {
            let mut b = [0u8; UNIFORM_SIZE];
            b[..4].copy_from_slice(&i.to_le_bytes());
            assert_eq!(push_uniform(&mut uniforms, b), i);
        }
        assert_eq!(next_uniform_cap(INIT_UNIFORMS, uniforms.len()), 128);
    }
}
