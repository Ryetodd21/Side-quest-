// Lapisan platform wgpu/winit: tipe + API gambar/input/waktu
// yang dulu disediakan macroquad, kini milik game sendiri.
// Gameplay menggambar ke antrean perintah berurutan; renderer
// wgpu (wgpu_render.rs) mengeksekusinya dalam urutan yang sama
// (langit 2D -> dunia 3D -> HUD 2D). Tidak ada trait backend:
// satu-satunya backend sekarang wgpu.
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

// ---------- vektor ----------
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Vec2 { pub(crate) x: f32, pub(crate) y: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Vec3 { pub(crate) x: f32, pub(crate) y: f32, pub(crate) z: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Vec4 { pub(crate) x: f32, pub(crate) y: f32, pub(crate) z: f32, pub(crate) w: f32 }
pub(crate) const fn vec2(x: f32, y: f32) -> Vec2 { Vec2 { x, y } }
pub(crate) const fn vec3(x: f32, y: f32, z: f32) -> Vec3 { Vec3 { x, y, z } }
pub(crate) const fn vec4(x: f32, y: f32, z: f32, w: f32) -> Vec4 { Vec4 { x, y, z, w } }
impl Vec2 {
    pub(crate) const ZERO: Vec2 = vec2(0.0, 0.0);
    pub(crate) fn new(x: f32, y: f32) -> Vec2 { vec2(x, y) }
    pub(crate) fn length(self) -> f32 { self.length_squared().sqrt() }
    pub(crate) fn length_squared(self) -> f32 { self.x * self.x + self.y * self.y }
    pub(crate) fn normalize(self) -> Vec2 { let l = self.length(); self / l }
    pub(crate) fn normalize_or_zero(self) -> Vec2 {
        let l = self.length();
        if l > 1e-6 { self / l } else { Vec2::ZERO }
    }
    pub(crate) fn dot(self, o: Vec2) -> f32 { self.x * o.x + self.y * o.y }
    pub(crate) fn cross(self, o: Vec2) -> f32 { self.x * o.y - self.y * o.x }
    pub(crate) fn perp(self) -> Vec2 { vec2(-self.y, self.x) }
    pub(crate) fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() }
    pub(crate) fn clamp_length_max(self, max: f32) -> Vec2 {
        let l = self.length();
        if l > max && l > 0.0 { self * (max / l) } else { self }
    }
}
impl Vec3 {
    pub(crate) const ZERO: Vec3 = vec3(0.0, 0.0, 0.0);
    pub(crate) const Y: Vec3 = vec3(0.0, 1.0, 0.0);
    pub(crate) fn new(x: f32, y: f32, z: f32) -> Vec3 { vec3(x, y, z) }
    pub(crate) fn length(self) -> f32 { self.length_squared().sqrt() }
    pub(crate) fn length_squared(self) -> f32 { self.dot(self) }
    pub(crate) fn normalize(self) -> Vec3 { let l = self.length(); self / l }
    pub(crate) fn normalize_or_zero(self) -> Vec3 {
        let l = self.length();
        if l > 1e-6 { self / l } else { Vec3::ZERO }
    }
    pub(crate) fn dot(self, o: Vec3) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub(crate) fn cross(self, o: Vec3) -> Vec3 {
        vec3(self.y * o.z - self.z * o.y,
             self.z * o.x - self.x * o.z,
             self.x * o.y - self.y * o.x)
    }
}
impl Vec4 {
    pub(crate) const ZERO: Vec4 = vec4(0.0, 0.0, 0.0, 0.0);
    pub(crate) fn new(x: f32, y: f32, z: f32, w: f32) -> Vec4 { vec4(x, y, z, w) }
    pub(crate) fn truncate(self) -> Vec3 { vec3(self.x, self.y, self.z) }
}
macro_rules! vec_ops {
    ($t:ty, $($f:ident),+) => {
        impl Add for $t { type Output = $t;
            fn add(self, o: $t) -> $t { <$t>::new($(self.$f + o.$f),+) } }
        impl Sub for $t { type Output = $t;
            fn sub(self, o: $t) -> $t { <$t>::new($(self.$f - o.$f),+) } }
        impl Mul<f32> for $t { type Output = $t;
            fn mul(self, s: f32) -> $t { <$t>::new($(self.$f * s),+) } }
        impl Div<f32> for $t { type Output = $t;
            fn div(self, s: f32) -> $t { <$t>::new($(self.$f / s),+) } }
        impl Neg for $t { type Output = $t;
            fn neg(self) -> $t { <$t>::new($(-self.$f),+) } }
        impl AddAssign for $t {
            fn add_assign(&mut self, o: $t) { $(self.$f += o.$f;)+ } }
        impl SubAssign for $t {
            fn sub_assign(&mut self, o: $t) { $(self.$f -= o.$f;)+ } }
        impl MulAssign<f32> for $t {
            fn mul_assign(&mut self, s: f32) { $(self.$f *= s;)+ } }
        impl DivAssign<f32> for $t {
            fn div_assign(&mut self, s: f32) { $(self.$f /= s;)+ } }
    };
}
vec_ops!(Vec2, x, y);
vec_ops!(Vec3, x, y, z);
vec_ops!(Vec4, x, y, z, w);
impl Mul<Vec2> for f32 { type Output = Vec2; fn mul(self, v: Vec2) -> Vec2 { v * self } }
impl Mul<Vec3> for f32 { type Output = Vec3; fn mul(self, v: Vec3) -> Vec3 { v * self } }

// ---------- warna ----------
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Color { pub(crate) r: f32, pub(crate) g: f32, pub(crate) b: f32, pub(crate) a: f32 }
impl Color {
    pub(crate) const fn new(r: f32, g: f32, b: f32, a: f32) -> Color { Color { r, g, b, a } }
}
pub(crate) const WHITE: Color = Color::new(1.0, 1.0, 1.0, 1.0);
pub(crate) const BLACK: Color = Color::new(0.0, 0.0, 0.0, 1.0);
pub(crate) const RED: Color = Color::new(0.90, 0.16, 0.22, 1.0);
pub(crate) const PURPLE: Color = Color::new(0.78, 0.48, 1.0, 1.0);
pub(crate) const LIME: Color = Color::new(0.0, 0.62, 0.18, 1.0);

// ---------- rect / tekstur ----------
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Rect { pub(crate) x: f32, pub(crate) y: f32, pub(crate) w: f32, pub(crate) h: f32 }
impl Rect {
    pub(crate) fn new(x: f32, y: f32, w: f32, h: f32) -> Rect { Rect { x, y, w, h } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FilterMode { Nearest, Linear }
pub(crate) struct Image { pub(crate) bytes: Vec<u8>, pub(crate) width: u16, pub(crate) height: u16 }

pub(crate) struct TextureData {
    pub(crate) width: u32, pub(crate) height: u32,
    pub(crate) rgba: Vec<u8>, pub(crate) filter: FilterMode,
}
#[derive(Clone)]
pub(crate) struct Texture2D {
    pub(crate) id: u32, width: u32, height: u32,
    pub(crate) data: Arc<std::sync::Mutex<TextureData>>,
}
impl std::fmt::Debug for Texture2D {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Texture2D({} {}x{})", self.id, self.width, self.height)
    }
}
impl Texture2D {
    pub(crate) fn from_rgba8(width: u16, height: u16, bytes: &[u8]) -> Texture2D {
        register_texture(width as u32, height as u32, bytes.to_vec())
    }
    pub(crate) fn from_image(img: &Image) -> Texture2D {
        register_texture(img.width as u32, img.height as u32, img.bytes.clone())
    }
    pub(crate) fn set_filter(&self, filter: FilterMode) {
        self.data.lock().unwrap().filter = filter;
    }
    pub(crate) fn width(&self) -> f32 { self.width as f32 }
    pub(crate) fn height(&self) -> f32 { self.height as f32 }
}
fn register_texture(width: u32, height: u32, mut rgba: Vec<u8>) -> Texture2D {
    rgba.resize((width * height * 4) as usize, 0);
    let data = Arc::new(std::sync::Mutex::new(TextureData {
        width, height, rgba, filter: FilterMode::Nearest }));
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.next_tex += 1;
        let id = st.next_tex;
        // registry Weak: tekstur lama (minimap per seed) bebas
        // saat handle terakhir dibuang, tidak bocor per seed.
        st.textures.retain(|_, w| w.strong_count() > 0);
        st.textures.insert(id, Arc::downgrade(&data));
        Texture2D { id, width, height, data }
    })
}
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct DrawTextureParams {
    pub(crate) dest_size: Option<Vec2>,
    pub(crate) source: Option<Rect>,
    pub(crate) rotation: f32,
    pub(crate) flip_x: bool,
    pub(crate) flip_y: bool,
    pub(crate) pivot: Option<Vec2>,
}

// ---------- mesh 3D ----------
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Vertex {
    pub(crate) position: Vec3,
    pub(crate) uv: Vec2,
    // HDR f32: tint pijar/api >1 harus sampai shader
    // sebelum tonemap. Dulu u8 meng-clamp semua tint
    // 1,45..2,55 jadi 1,0, jadi sumber cahaya tidak
    // pernah lebih terang dari permukaan biasa dan
    // hanya pool tanahnya yang terlihat (screenshot
    // fajar FPS33). Alpha tetap 0..1.
    pub(crate) color: [f32; 4],
    pub(crate) normal: Vec4,
}
impl Vertex {
    pub(crate) fn new(x: f32, y: f32, z: f32, u: f32, v: f32, color: Color) -> Vertex {
        Vertex::new2(vec3(x, y, z), vec2(u, v), color)
    }
    pub(crate) fn new2(position: Vec3, uv: Vec2, color: Color) -> Vertex {
        Vertex { position, uv, color: hdr_color(color),
                 normal: vec4(0.0, 1.0, 0.0, 0.0) }
    }
}
/// Warna vertex/instance aman HDR: rgb 0..4 (inti pijar),
/// alpha 0..1, NaN/inf jadi 0 (tidak meracuni frame).
pub(crate) fn hdr_color(c: Color) -> [f32; 4] {
    let q = |v: f32, hi: f32| if v.is_finite() {
        v.clamp(0.0, hi) } else { 0.0 };
    [q(c.r, 4.0), q(c.g, 4.0), q(c.b, 4.0), q(c.a, 1.0)]
}
static NEXT_MESH: AtomicU64 = AtomicU64::new(1);
pub(crate) struct MeshInner {
    pub(crate) vertices: Vec<Vertex>,
    pub(crate) indices: Vec<u16>,
    // tier LOD per segitiga (render3d MeshData); kosong =
    // semua base. 0 base, 1 detail dekat, 2 sederhana jauh.
    pub(crate) tri_tier: Vec<u8>,
    pub(crate) texture: Option<Texture2D>,
}
// Mesh = handle Arc: clone murah untuk antrean perintah, id
// stabil untuk cache buffer GPU chunk/room antar-frame.
#[derive(Clone)]
pub(crate) struct Mesh {
    pub(crate) id: u64,
    inner: Arc<MeshInner>,
}
impl Mesh {
    pub(crate) fn new(vertices: Vec<Vertex>, indices: Vec<u16>,
                      texture: Option<Texture2D>) -> Mesh {
        Mesh::with_tiers(vertices, indices, Vec::new(), texture)
    }
    pub(crate) fn with_tiers(vertices: Vec<Vertex>,
            indices: Vec<u16>, tri_tier: Vec<u8>,
            texture: Option<Texture2D>) -> Mesh {
        Mesh { id: NEXT_MESH.fetch_add(1, Ordering::Relaxed),
               inner: Arc::new(MeshInner { vertices, indices,
                                           tri_tier, texture }) }
    }
    // vertex yang benar-benar digambar pada tier ini
    // (overlay titik jujur: detail jauh tidak terkirim)
    pub(crate) fn drawn_verts(&self, lod_far: bool) -> usize {
        if self.tri_tier.is_empty() { return self.vertices.len(); }
        let want = if lod_far { 2 } else { 1 };
        self.tri_tier.iter()
            .filter(|&&t| t == 0 || t == want
                || (!lod_far && t == 3)).count() * 2
    }
    // ambil kembali buffer builder bila handle ini satu-satunya
    // (skirt/entitas per-frame); bila masih di antrean, clone.
    pub(crate) fn into_buffers(self) -> (Vec<Vertex>, Vec<u16>) {
        match Arc::try_unwrap(self.inner) {
            Ok(m) => (m.vertices, m.indices),
            Err(m) => (m.vertices.clone(), m.indices.clone()),
        }
    }
}
impl std::ops::Deref for Mesh {
    type Target = MeshInner;
    fn deref(&self) -> &MeshInner { &self.inner }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Camera3D {
    pub(crate) position: Vec3,
    pub(crate) target: Vec3,
    pub(crate) up: Vec3,
    pub(crate) fovy: f32,
    pub(crate) aspect: Option<f32>,
    pub(crate) z_near: f32,
    pub(crate) z_far: f32,
}
impl Default for Camera3D {
    fn default() -> Self {
        Camera3D { position: vec3(0.0, 1.0, 0.0), target: Vec3::ZERO,
                   up: Vec3::Y, fovy: 45.0f32.to_radians(),
                   aspect: None, z_near: 0.01, z_far: 1000.0 }
    }
}
// Material fog: uniform saja (shader WGSL tetap di renderer).
// Handle Arc<Mutex<..>>: set_uniform(&self) dipanggil SEBELUM
// gl_use_material di render3d, jadi nilai harus menempel di
// handle-nya, bukan di keadaan platform.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MaterialUniforms {
    pub(crate) cam_pos: [f32; 3],
    pub(crate) fog_color: [f32; 3],
    pub(crate) fog_range: [f32; 2],
    // Rig cahaya eksplisit (lighting.rs, adaptasi Bevy):
    // directional + ambient hemisphere + 4 point + 1 spot,
    // pusat cascade, parameter shadow (kekuatan, radius m,
    // resolusi per cascade, tap PCF/sisi) dan cascade
    // (jumlah, overlap, bias depth, bias normal).
    // Default nol = tanpa lighting (jalur lama tetap aman).
    pub(crate) light: Option<crate::lighting::LightRig>,
    pub(crate) shadow_center: [f32; 3],
    pub(crate) shadow_params: [f32; 4],
    pub(crate) cascade_params: [f32; 4],
    pub(crate) time: f32,
    pub(crate) night: f32,
    // skala emissive kategori Cahaya (0 = belum diset = 1)
    pub(crate) emissive_scale: f32,
    // shadow lokal spot/point dari kategori Shadow
    pub(crate) local_shadow: [bool; 2],
}
#[derive(Clone, Debug, Default)]
pub(crate) struct Material {
    inner: Arc<std::sync::Mutex<MaterialUniforms>>,
}
impl Material {
    pub(crate) fn set_uniform<T: UniformValue>(&self, name: &str, value: T) {
        value.apply(name, &mut self.inner.lock().unwrap());
    }
    pub(crate) fn uniforms(&self) -> MaterialUniforms {
        *self.inner.lock().unwrap()
    }
    pub(crate) fn set_light_rig(&self,
                                rig: crate::lighting::LightRig) {
        self.inner.lock().unwrap().light = Some(rig);
    }
}
pub(crate) trait UniformValue { fn apply(self, name: &str, m: &mut MaterialUniforms); }
impl UniformValue for [f32; 3] {
    fn apply(self, name: &str, m: &mut MaterialUniforms) {
        match name { "cam_pos" => m.cam_pos = self,
                     "fog_color" => m.fog_color = self,
                     "shadow_center" => m.shadow_center = self,
                     "emissive" => m.emissive_scale = self[0],
                     "local_shadow" => m.local_shadow =
                         [self[0] > 0.5, self[1] > 0.5],
                     _ => {} }
    }
}
impl UniformValue for [f32; 2] {
    fn apply(self, name: &str, m: &mut MaterialUniforms) {
        match name { "fog_range" => m.fog_range = self,
                     "time" => { m.time = self[0]; m.night = self[1]; } _ => {} }
    }
}
impl UniformValue for [f32; 4] {
    fn apply(self, name: &str, m: &mut MaterialUniforms) {
        match name { "shadow_params" => m.shadow_params = self,
                     "cascade_params" => m.cascade_params = self,
                     _ => {} }
    }
}
pub(crate) fn gl_use_material(m: &Material) {
    STATE.with(|s| s.borrow_mut().material = Some(m.clone()));
}
pub(crate) fn gl_use_default_material() {
    STATE.with(|s| s.borrow_mut().material = None);
}
pub(crate) fn set_camera(cam: &Camera3D) {
    STATE.with(|s| s.borrow_mut().camera = Some(*cam));
}
pub(crate) fn set_default_camera() {
    STATE.with(|s| s.borrow_mut().camera = None);
}
thread_local! {
    static CULL_STATS: std::cell::Cell<crate::culling::CullStats>
        = const { std::cell::Cell::new(crate::culling::CullStats {
            frustum: 0, occlusion: 0, small: 0, backface_tri: 0 }) };
}
pub(crate) fn set_cull_stats(v: crate::culling::CullStats) {
    CULL_STATS.with(|c| c.set(v));
}
pub(crate) fn cull_stats() -> crate::culling::CullStats {
    CULL_STATS.with(|c| c.get())
}
pub(crate) fn draw_mesh(mesh: &Mesh) { draw_mesh_cast(mesh, true, false); }
// Mesh bervolume winding keluar konsisten (chunk,
// interior, entitas dinamis obox/box8/quad_both): rentang
// opak di-backface-cull pass utama + shadow; ekor
// alpha/FX/bidang tunggal tetap dua sisi di renderer.
pub(crate) fn draw_mesh_cull(mesh: &Mesh) {
    draw_mesh_cast(mesh, true, true);
}
// Chunk LOD jauh: tier detail (scatter/cakram/prop/pohon
// penuh) tidak masuk draw sama sekali, diganti tier
// sederhana; bukan dither shader saja.
pub(crate) fn draw_mesh_cull_lod(mesh: &Mesh, lod_far: bool) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        let camera = st.camera.unwrap_or_default();
        let material = st.material.as_ref().map(|m| m.uniforms());
        st.draws.push(DrawCmd::Mesh { mesh: mesh.clone(), camera,
                                      material, cast: true,
                                      cast_only: false,
                                      cull_back: true, lod_far, additive: false });
    });
}
// Mesh yang tidak boleh masuk shadow map (skirt horizon,
// VFX): tetap menerima lighting per-vertex flag-nya.
pub(crate) fn draw_mesh_no_cast(mesh: &Mesh) {
    draw_mesh_cast(mesh, false, false);
}
// Hanya masuk shadow pass (caster di luar frustum kamera
// yang shadow-nya masuk area terlihat).
pub(crate) fn draw_mesh_cast_only(mesh: &Mesh, lod_far: bool) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        let camera = st.camera.unwrap_or_default();
        let material = st.material.as_ref().map(|m| m.uniforms());
        st.draws.push(DrawCmd::Mesh { mesh: mesh.clone(), camera,
                                      material, cast: true,
                                      cast_only: true,
                                      cull_back: true, lod_far, additive: false });
    });
}
// Mesh halo pijar: blend additive, depth-test nyala,
// depth-write mati, tidak cast shadow (renderer).
pub(crate) fn draw_mesh_additive(mesh: &Mesh) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        let camera = st.camera.unwrap_or_default();
        let material = st.material.as_ref().map(|m| m.uniforms());
        st.draws.push(DrawCmd::Mesh { mesh: mesh.clone(), camera,
                                      material, cast: false,
                                      cast_only: false,
                                      cull_back: false,
                                      lod_far: false,
                                      additive: true });
    });
}
fn draw_mesh_cast(mesh: &Mesh, cast: bool, cull_back: bool) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        let camera = st.camera.unwrap_or_default();
        let material = st.material.as_ref().map(|m| m.uniforms());
        st.draws.push(DrawCmd::Mesh { mesh: mesh.clone(), camera,
                                      material, cast,
                                      cast_only: false, cull_back,
                                      lod_far: false, additive: false });
    });
}

// ---------- input ----------
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum KeyCode {
    Space, Apostrophe, Comma, Minus, Period, Slash,
    Key0, Key1, Key2, Key3, Key4, Key5, Key6, Key7, Key8, Key9,
    Semicolon, Equal,
    A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    LeftBracket, Backslash, RightBracket, GraveAccent,
    World1, World2, Escape, Enter, Tab, Backspace, Insert, Delete,
    Right, Left, Down, Up, PageUp, PageDown, Home, End,
    CapsLock, ScrollLock, NumLock, PrintScreen, Pause,
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
    F13, F14, F15, F16, F17, F18, F19, F20, F21, F22, F23, F24, F25,
    Kp0, Kp1, Kp2, Kp3, Kp4, Kp5, Kp6, Kp7, Kp8, Kp9,
    KpDecimal, KpDivide, KpMultiply, KpSubtract, KpAdd, KpEnter, KpEqual,
    LeftShift, LeftControl, LeftAlt, LeftSuper,
    RightShift, RightControl, RightAlt, RightSuper,
    Menu, Back, Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum MouseButton { Left, Right, Middle, Unknown }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TouchPhase { Started, Moved, Stationary, Ended, Cancelled }
#[derive(Clone, Copy, Debug)]
pub(crate) struct Touch { pub(crate) id: u64, pub(crate) position: Vec2, pub(crate) phase: TouchPhase }

pub(crate) fn is_key_down(k: KeyCode) -> bool {
    STATE.with(|s| s.borrow().keys_down.contains(&k))
}
pub(crate) fn is_key_pressed(k: KeyCode) -> bool {
    STATE.with(|s| s.borrow().keys_pressed.contains(&k))
}
pub(crate) fn get_last_key_pressed() -> Option<KeyCode> {
    STATE.with(|s| s.borrow().last_key)
}
pub(crate) fn get_char_pressed() -> Option<char> {
    STATE.with(|s| s.borrow_mut().chars.pop_front())
}
pub(crate) fn mouse_position() -> (f32, f32) {
    STATE.with(|s| { let m = s.borrow().mouse; (m.x, m.y) })
}
pub(crate) fn is_mouse_button_down(b: MouseButton) -> bool {
    STATE.with(|s| s.borrow().mouse_down.contains(&b))
}
pub(crate) fn is_mouse_button_pressed(b: MouseButton) -> bool {
    STATE.with(|s| s.borrow().mouse_pressed.contains(&b))
}
pub(crate) fn touches() -> Vec<Touch> {
    STATE.with(|s| s.borrow().touches.clone())
}
pub(crate) fn screen_width() -> f32 { STATE.with(|s| s.borrow().width) }
pub(crate) fn screen_height() -> f32 { STATE.with(|s| s.borrow().height) }
pub(crate) fn get_time() -> f64 {
    STATE.with(|s| s.borrow().started.elapsed().as_secs_f64())
}
pub(crate) fn get_frame_time() -> f32 { STATE.with(|s| s.borrow().frame_time) }
pub(crate) fn set_fullscreen(full: bool) {
    STATE.with(|s| s.borrow_mut().fullscreen_req = Some(full));
}
pub(crate) mod rand {
    pub(crate) trait GenRange: Copy {
        fn make(lo: Self, hi: Self, unit: f64) -> Self;
    }
    macro_rules! gen_int { ($($t:ty),+) => { $(impl GenRange for $t {
        fn make(lo: Self, hi: Self, unit: f64) -> Self {
            if hi <= lo { return lo; }
            lo + ((hi - lo) as f64 * unit) as Self
        } })+ } }
    gen_int!(i32, i64, u32, u64, usize, isize);
    impl GenRange for f32 {
        fn make(lo: f32, hi: f32, unit: f64) -> f32 {
            lo + (hi - lo) * unit as f32
        }
    }
    impl GenRange for f64 {
        fn make(lo: f64, hi: f64, unit: f64) -> f64 { lo + (hi - lo) * unit }
    }
    pub(crate) fn gen_range<T: GenRange>(lo: T, hi: T) -> T {
        let unit = super::STATE.with(|s| {
            let mut st = s.borrow_mut();
            // SplitMix64: deterministik per proses, cukup untuk
            // variasi gameplay (bukan kriptografi).
            st.rng = st.rng.wrapping_add(0x9E3779B97F4A7C15);
            let mut z = st.rng;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
            z ^= z >> 31;
            (z >> 11) as f64 / (1u64 << 53) as f64
        });
        T::make(lo, hi, unit)
    }
    #[cfg(test)]
    pub(crate) fn srand(seed: u64) {
        super::STATE.with(|s| s.borrow_mut().rng = seed);
    }
}

// ---------- antrean gambar 2D ----------
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub(crate) struct GpuVertex {
    pub(crate) pos: [f32; 3],
    pub(crate) uv: [f32; 2],
    pub(crate) color: [f32; 4],
    // xyz = normal dunia; w = flag material: 0 unlit/tidak
    // cast, 1 lit+cast, 2 lit+cast+specular, 3 lit tanpa
    // cast (air/skirt). Vertex 2D selalu 0.
    pub(crate) normal: [f32; 4],
}
pub(crate) enum TexRef { Font, Tex(Texture2D) }
// Satu kubus dinamis ter-instance: template kubus unit
// 20 vertex di GPU, per instance hanya 64 byte (dulu
// 20 vertex x 52 B + 30 indeks di-upload tiap frame).
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub(crate) struct CubeInstance {
    pub(crate) center_flag: [f32; 4], // xyz pusat, w flag material
    pub(crate) scale: [f32; 4],       // xyz ukuran, w kosong
    pub(crate) uv: [f32; 4],          // rect sel atlas
    pub(crate) color: [f32; 4],
}
pub(crate) fn draw_instanced_cubes(tex: &Texture2D,
                                   instances: Vec<CubeInstance>) {
    if instances.is_empty() { return; }
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        let camera = st.camera.unwrap_or_default();
        let material = st.material.as_ref().map(|m| m.uniforms());
        st.draws.push(DrawCmd::Instanced {
            tex: tex.clone(), instances, camera, material });
    });
}
pub(crate) enum DrawCmd {
    // segitiga 2D piksel layar; tex None = putih polos.
    Tri2 { tex: Option<TexRef>, verts: Vec<GpuVertex>, indices: Vec<u32> },
    Mesh { mesh: Mesh, camera: Camera3D, material: Option<MaterialUniforms>, cast: bool, cast_only: bool, cull_back: bool, lod_far: bool, additive: bool },
    Instanced { tex: Texture2D, instances: Vec<CubeInstance>, camera: Camera3D, material: Option<MaterialUniforms> },
}
fn push_tri2(tex: Option<TexRef>, verts: Vec<GpuVertex>, indices: Vec<u32>) {
    if indices.is_empty() { return; }
    STATE.with(|s| s.borrow_mut().draws.push(DrawCmd::Tri2 { tex, verts, indices }));
}
thread_local! {
    static UI_XFORM: std::cell::Cell<(f32, f32, f32)> =
        const { std::cell::Cell::new((0.0, 0.0, 1.0)) };
}
fn gv(x: f32, y: f32, u: f32, v: f32, c: Color) -> GpuVertex {
    let (dx, dy, a) = UI_XFORM.with(|t| t.get());
    GpuVertex { pos: [x + dx, y + dy, 0.0], uv: [u, v],
        color: [c.r, c.g, c.b, c.a * a], normal: [0.0; 4] }
}
pub(crate) fn ui_transform(dx: f32, dy: f32, alpha: f32) {
    UI_XFORM.with(|t| t.set((dx, dy, alpha.clamp(0.0, 1.0))));
}
pub(crate) fn ui_transform_reset() { ui_transform(0.0, 0.0, 1.0); }
fn quad2(tex: Option<TexRef>, pts: [(f32, f32); 4], uvs: [(f32, f32); 4], c: Color) {
    let verts = (0..4).map(|i| gv(pts[i].0, pts[i].1, uvs[i].0, uvs[i].1, c)).collect();
    push_tri2(tex, verts, vec![0, 1, 2, 0, 2, 3]);
}
pub(crate) fn clear_background(c: Color) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.clear = c;
        st.draws.clear();
        UI_XFORM.with(|t| t.set((0.0, 0.0, 1.0)));
    });
}
pub(crate) fn draw_rectangle(x: f32, y: f32, w: f32, h: f32, c: Color) {
    quad2(None, [(x, y), (x + w, y), (x + w, y + h), (x, y + h)],
          [(0.0, 0.0); 4], c);
}
pub(crate) fn draw_rectangle_lines(x: f32, y: f32, w: f32, h: f32, t: f32, c: Color) {
    // ring tunggal inset t/2 seperti macroquad lama: tebal
    // terlihat t/2, sudut tidak dobel-alpha.
    let i = t / 2.0;
    let (x0, y0, x1, y1) = (x - i, y - i, x + w + i, y + h + i);
    let (ix0, iy0, ix1, iy1) = (x + i, y + i, x + w - i, y + h - i);
    let pts = [(x0, y0), (x1, y0), (x1, y1), (x0, y1),
               (ix0, iy0), (ix1, iy0), (ix1, iy1), (ix0, iy1)];
    let verts: Vec<GpuVertex> = pts.iter()
        .map(|&(px, py)| gv(px, py, 0.0, 0.0, c)).collect();
    let idx = vec![0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5,
                   2, 3, 7, 2, 7, 6, 3, 0, 4, 3, 4, 7];
    push_tri2(None, verts, idx);
}
pub(crate) fn draw_line(x1: f32, y1: f32, x2: f32, y2: f32, t: f32, c: Color) {
    let d = vec2(x2 - x1, y2 - y1);
    let n = d.normalize_or_zero().perp() * (t / 2.0);
    quad2(None, [(x1 - n.x, y1 - n.y), (x2 - n.x, y2 - n.y),
                 (x2 + n.x, y2 + n.y), (x1 + n.x, y1 + n.y)],
          [(0.0, 0.0); 4], c);
}
pub(crate) fn draw_triangle(a: Vec2, b: Vec2, c3: Vec2, c: Color) {
    push_tri2(None,
        vec![gv(a.x, a.y, 0.0, 0.0, c), gv(b.x, b.y, 0.0, 0.0, c),
             gv(c3.x, c3.y, 0.0, 0.0, c)],
        vec![0, 1, 2]);
}
fn ellipse_verts(cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, c: Color)
    -> Vec<GpuVertex> {
    let seg = 28usize;
    let (sr, cr) = rot.to_radians().sin_cos(); // rot derajat, paritas lama
    let mut verts = vec![gv(cx, cy, 0.0, 0.0, c)];
    for i in 0..=seg {
        let a = i as f32 / seg as f32 * std::f32::consts::TAU;
        let (ex, ey) = (a.cos() * rx, a.sin() * ry);
        verts.push(gv(cx + ex * cr - ey * sr, cy + ex * sr + ey * cr, 0.0, 0.0, c));
    }
    verts
}
pub(crate) fn draw_triangle_lines(a: Vec2, b: Vec2, c3: Vec2, t: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, t, c);
    draw_line(b.x, b.y, c3.x, c3.y, t, c);
    draw_line(c3.x, c3.y, a.x, a.y, t, c);
}
pub(crate) fn draw_ellipse(cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, c: Color) {
    let verts = ellipse_verts(cx, cy, rx, ry, rot, c);
    let idx: Vec<u32> = (1..verts.len() as u32 - 1)
        .flat_map(|i| [0, i, i + 1]).collect();
    push_tri2(None, verts, idx);
}
pub(crate) fn draw_circle(cx: f32, cy: f32, r: f32, c: Color) {
    draw_ellipse(cx, cy, r, r, 0.0, c);
}
pub(crate) fn draw_ellipse_lines(cx: f32, cy: f32, rx: f32, ry: f32, rot: f32,
                                 t: f32, c: Color) {
    let seg = 28usize;
    let (sr, cr) = rot.to_radians().sin_cos();
    let pt = |a: f32, s: f32| {
        let (ex, ey) = (a.cos() * rx * s, a.sin() * ry * s);
        (cx + ex * cr - ey * sr, cy + ex * sr + ey * cr)
    };
    let inner = if rx.max(ry) > 0.0 {
        (1.0 - t / rx.max(ry)).max(0.0)
    } else { 0.0 };
    let mut verts = Vec::new();
    let mut idx = Vec::new();
    for i in 0..=seg {
        let a = i as f32 / seg as f32 * std::f32::consts::TAU;
        let (ox, oy) = pt(a, 1.0);
        let (ix, iy) = pt(a, inner);
        verts.push(gv(ox, oy, 0.0, 0.0, c));
        verts.push(gv(ix, iy, 0.0, 0.0, c));
        if i < seg {
            let b = (i * 2) as u32;
            idx.extend_from_slice(&[b, b + 1, b + 2, b + 1, b + 3, b + 2]);
        }
    }
    push_tri2(None, verts, idx);
}
pub(crate) fn draw_circle_lines(cx: f32, cy: f32, r: f32, t: f32, c: Color) {
    draw_ellipse_lines(cx, cy, r, r, 0.0, t, c);
}

// Primitif HUD smooth: rounded/arc vector-like di pass
// native, anti-alias dari resolusi + fringe alpha 1px.
fn rounded_pts(x: f32, y: f32, w: f32, h: f32, r: f32)
    -> Vec<(f32, f32)> {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    let centers = [(x + w - r, y + r), (x + w - r, y + h - r),
                   (x + r, y + h - r), (x + r, y + r)];
    let mut pts = Vec::with_capacity(36);
    for (ci, (cx, cy)) in centers.iter().enumerate() {
        for i in 0..=6 {
            let a = (ci as f32 + i as f32 / 6.0)
                * std::f32::consts::FRAC_PI_2
                - std::f32::consts::FRAC_PI_2;
            pts.push((cx + a.cos() * r, cy + a.sin() * r));
        }
    }
    pts
}
pub(crate) fn draw_rounded_rectangle(x: f32, y: f32, w: f32,
    h: f32, r: f32, c: Color) {
    draw_rounded_gradient(x, y, w, h, r, c, c);
}
pub(crate) fn draw_rounded_gradient(x: f32, y: f32, w: f32,
    h: f32, r: f32, top: Color, bottom: Color) {
    if w <= 0.0 || h <= 0.0 { return; }
    // Strip horizontal: warna hanya fungsi y (gradient vertikal
    // sejati). Fan dari pusat lama membuat segitiga envelope.
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    let mut ys = vec![y, y + h];
    if r > 0.5 {
        for i in 1..4 {
            ys.push(y + r * i as f32 / 4.0);
            ys.push(y + h - r * i as f32 / 4.0);
        }
        ys.push(y + r); ys.push(y + h - r);
    }
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
    ys.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    let mut verts = Vec::with_capacity(ys.len() * 2);
    let mut idx = Vec::with_capacity(ys.len() * 6);
    for &py in &ys {
        let dy = if py < y + r { y + r - py }
                 else if py > y + h - r { py - (y + h - r) }
                 else { 0.0 };
        let inset = if r > 0.0 {
            r - (r * r - dy * dy).max(0.0).sqrt()
        } else { 0.0 };
        let t = ((py - y) / h).clamp(0.0, 1.0);
        let c = Color::new(top.r + (bottom.r - top.r) * t,
            top.g + (bottom.g - top.g) * t,
            top.b + (bottom.b - top.b) * t,
            top.a + (bottom.a - top.a) * t);
        verts.push(gv(x + inset, py, 0.0, 0.0, c));
        verts.push(gv(x + w - inset, py, 0.0, 0.0, c));
        if verts.len() > 2 {
            let b = (verts.len() - 4) as u32;
            idx.extend_from_slice(&[b, b + 1, b + 2,
                                    b + 1, b + 3, b + 2]);
        }
    }
    push_tri2(None, verts, idx);
}
pub(crate) fn draw_rounded_lines(x: f32, y: f32, w: f32,
    h: f32, r: f32, t: f32, c: Color) {
    let outer = rounded_pts(x, y, w, h, r);
    let inner = rounded_pts(x + t, y + t, (w - 2.0 * t).max(0.0),
                            (h - 2.0 * t).max(0.0), (r - t).max(0.0));
    let mut verts = Vec::new();
    let mut idx = Vec::new();
    for i in 0..outer.len() {
        verts.push(gv(outer[i].0, outer[i].1, 0.0, 0.0, c));
        verts.push(gv(inner[i].0, inner[i].1, 0.0, 0.0, c));
        let n = (i + 1) % outer.len();
        let b = (i * 2) as u32;
        idx.extend_from_slice(&[b, b + 1, (n * 2) as u32,
            b + 1, (n * 2 + 1) as u32, (n * 2) as u32]);
    }
    push_tri2(None, verts, idx);
}
// Busur cincin smooth untuk cooldown radial/lock pulse.
// frac 0..1 dari atas searah jarum jam.
pub(crate) fn draw_arc(cx: f32, cy: f32, r: f32, t: f32,
                       frac: f32, c: Color) {
    let frac = frac.clamp(0.0, 1.0);
    if frac <= 0.0 || r <= 0.0 { return; }
    let seg = ((frac * 48.0).ceil() as usize).max(2);
    let mut verts = Vec::new();
    let mut idx = Vec::new();
    for i in 0..=seg {
        let a = -std::f32::consts::FRAC_PI_2
            + frac * std::f32::consts::TAU * i as f32 / seg as f32;
        verts.push(gv(cx + a.cos() * r, cy + a.sin() * r, 0.0, 0.0, c));
        verts.push(gv(cx + a.cos() * (r - t),
                      cy + a.sin() * (r - t), 0.0, 0.0, c));
        if i < seg {
            let b = (i * 2) as u32;
            idx.extend_from_slice(&[b, b + 1, b + 2, b + 1, b + 3, b + 2]);
        }
    }
    push_tri2(None, verts, idx);
}
pub(crate) fn draw_smooth_line(a: Vec2, b: Vec2, t: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, t, c);
    draw_circle(a.x, a.y, t * 0.5, c);
    draw_circle(b.x, b.y, t * 0.5, c);
}
pub(crate) fn draw_texture_ex(tex: &Texture2D, x: f32, y: f32, tint: Color,
                              params: DrawTextureParams) {
    let (tw, th) = (tex.width(), tex.height());
    let src = params.source.unwrap_or(Rect::new(0.0, 0.0, tw, th));
    let dest = params.dest_size.unwrap_or(vec2(src.w, src.h));
    let (mut u0, mut u1) = (src.x / tw, (src.x + src.w) / tw);
    let (mut v0, mut v1) = (src.y / th, (src.y + src.h) / th);
    if params.flip_x { std::mem::swap(&mut u0, &mut u1); }
    if params.flip_y { std::mem::swap(&mut v0, &mut v1); }
    let pivot = params.pivot.unwrap_or(vec2(x + dest.x / 2.0, y + dest.y / 2.0));
    let (sr, cr) = params.rotation.sin_cos();
    let rot = |px: f32, py: f32| {
        let (dx, dy) = (px - pivot.x, py - pivot.y);
        (pivot.x + dx * cr - dy * sr, pivot.y + dx * sr + dy * cr)
    };
    quad2(Some(TexRef::Tex(tex.clone())),
          [rot(x, y), rot(x + dest.x, y), rot(x + dest.x, y + dest.y), rot(x, y + dest.y)],
          [(u0, v0), (u1, v0), (u1, v1), (u0, v1)], tint);
}

// ---------- font smooth HUD (Liberation Sans subset + fontdue) ----------
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct TextDimensions {
    pub(crate) width: f32, pub(crate) height: f32, pub(crate) offset_y: f32,
}
pub(crate) struct Font;
pub(crate) const FONT_ATLAS: u32 = 2048;
#[derive(Clone, Copy)]
struct Glyph {
    x: u32, y: u32, w: u32, h: u32,
    xmin: i32, ymin: i32, advance: f32,
}
struct FontState {
    font: fontdue::Font,
    glyphs: HashMap<(char, u16), Glyph>,
    measure_cache: HashMap<(String, u16), TextDimensions>,
    atlas: Vec<u8>, // RGBA putih, alpha = coverage
    shelf_x: u32, shelf_y: u32, shelf_h: u32,
    dirty: Option<(u32, u32, u32, u32)>,
    atlas_full: bool, // x,y,w,h
}
pub(crate) fn b64_decode(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut nbits) = (0u32, 0u32);
    for &c in s.as_bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue, // padding '=' dan whitespace
        } as u32;
        acc = (acc << 6) | v;
        nbits += 6;
        if nbits >= 8 {
            nbits -= 8;
            out.push((acc >> nbits) as u8);
        }
    }
    out
}
impl FontState {
    fn new() -> FontState {
        let bytes = b64_decode(crate::font_data::FONT_B64);
        let font = fontdue::Font::from_bytes(bytes,
            fontdue::FontSettings::default())
            .expect("font smooth HUD ter-embed rusak");
        FontState { font, glyphs: HashMap::new(),
                    measure_cache: HashMap::new(),
                    atlas: vec![0; (FONT_ATLAS * FONT_ATLAS * 4) as usize],
                    shelf_x: 1, shelf_y: 1, shelf_h: 0, dirty: None, atlas_full: false }
    }
    fn glyph(&mut self, ch: char, size: u16) -> Glyph {
        if let Some(g) = self.glyphs.get(&(ch, size)) { return *g; }
        let (m, bitmap) = self.font.rasterize(ch, size as f32);
        let (w, h) = (m.width as u32, m.height as u32);
        let mut g = Glyph { x: 0, y: 0, w, h, xmin: m.xmin,
                            ymin: m.ymin, advance: m.advance_width };
        if w > 0 && h > 0 {
            if self.shelf_x + w + 1 > FONT_ATLAS {
                self.shelf_x = 1;
                self.shelf_y += self.shelf_h + 1;
                self.shelf_h = 0;
            }
            if self.shelf_y + h + 1 <= FONT_ATLAS {
                g.x = self.shelf_x; g.y = self.shelf_y;
                for row in 0..h {
                    for col in 0..w {
                        let cov = bitmap[(row * w + col) as usize];
                        let i = (((g.y + row) * FONT_ATLAS + g.x + col) * 4) as usize;
                        self.atlas[i] = 255;
                        self.atlas[i + 1] = 255;
                        self.atlas[i + 2] = 255;
                        self.atlas[i + 3] = cov;
                    }
                }
                self.dirty = Some(match self.dirty {
                    None => (g.x, g.y, w, h),
                    Some((dx, dy, dw, dh)) => {
                        let (x0, y0) = (dx.min(g.x), dy.min(g.y));
                        let (x1, y1) = ((dx + dw).max(g.x + w),
                                        (dy + dh).max(g.y + h));
                        (x0, y0, x1 - x0, y1 - y0)
                    }
                });
                self.shelf_x += w + 1;
                self.shelf_h = self.shelf_h.max(h);
            } else {
                // atlas penuh: glyph dilewati gambarnya frame
                // ini, reset di platform_end_frame.
                g.w = 0; g.h = 0;
                self.atlas_full = true;
            }
        }
        self.glyphs.insert((ch, size), g);
        g
    }
    fn kern(&self, a: char, b: char, size: u16) -> f32 {
        self.font.horizontal_kern(a, b, size as f32).unwrap_or(0.0)
    }
}
pub(crate) fn measure_text(text: &str, _font: Option<&Font>, size: u16,
                           scale: f32) -> TextDimensions {
    if text.is_empty() { return TextDimensions::default(); }
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        let size = size.max(1);
        // Cache ukuran teks: label HUD/panel yang sama diukur
        // tiap frame; tanpa ini ui lewat budget di HP.
        if let Some(d) = st.font.measure_cache
            .get(&(text.to_string(), size)) {
            let d = *d;
            return TextDimensions { width: d.width * scale,
                height: d.height * scale, offset_y: d.offset_y * scale };
        }
        let (mut width, mut min_y, mut max_y) = (0.0f32, f32::MAX, f32::MIN);
        let mut prev: Option<char> = None;
        for ch in text.chars() {
            let kern = prev.map(|p| st.font.kern(p, ch, size)).unwrap_or(0.0);
            prev = Some(ch);
            let g = st.font.glyph(ch, size);
            width += g.advance + kern;
            min_y = min_y.min(g.ymin as f32);
            max_y = max_y.max(g.h as f32 + g.ymin as f32);
        }
        let d = TextDimensions { width, height: max_y - min_y,
                                 offset_y: max_y };
        if st.font.measure_cache.len() > 512 {
            st.font.measure_cache.clear();
        }
        st.font.measure_cache.insert((text.to_string(), size), d);
        TextDimensions { width: d.width * scale,
            height: d.height * scale, offset_y: d.offset_y * scale }
    })
}
pub(crate) fn draw_text(text: &str, x: f32, y: f32, size: f32,
                        color: Color) -> TextDimensions {
    // ukuran raster = trunc(size) seperti macroquad lama.
    let px = (size as u16).max(1);
    let (mut verts, mut idx) = (Vec::with_capacity(text.len() * 4),
        Vec::with_capacity(text.len() * 6));
    let dims = STATE.with(|s| {
        let mut st = s.borrow_mut();
        let (mut total, mut min_y, mut max_y) = (0.0f32, f32::MAX, f32::MIN);
        let mut prev: Option<char> = None;
        for ch in text.chars() {
            let kern = prev.map(|p| st.font.kern(p, ch, px)).unwrap_or(0.0);
            prev = Some(ch);
            let g = st.font.glyph(ch, px);
            min_y = min_y.min(g.ymin as f32);
            max_y = max_y.max(g.h as f32 + g.ymin as f32);
            if g.w > 0 && g.h > 0 {
                let dx = x + g.xmin as f32 + total + kern;
                let dy = y - g.h as f32 - g.ymin as f32;
                let (u0, v0) = (g.x as f32 / FONT_ATLAS as f32,
                                g.y as f32 / FONT_ATLAS as f32);
                let (u1, v1) = ((g.x + g.w) as f32 / FONT_ATLAS as f32,
                                (g.y + g.h) as f32 / FONT_ATLAS as f32);
                let b = verts.len() as u32;
                verts.push(gv(dx, dy, u0, v0, color));
                verts.push(gv(dx + g.w as f32, dy, u1, v0, color));
                verts.push(gv(dx + g.w as f32, dy + g.h as f32, u1, v1, color));
                verts.push(gv(dx, dy + g.h as f32, u0, v1, color));
                idx.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
            }
            total += g.advance + kern;
        }
        if text.is_empty() { TextDimensions::default() } else {
            TextDimensions { width: total, height: max_y - min_y, offset_y: max_y }
        }
    });
    push_tri2(Some(TexRef::Font), verts, idx);
    dims
}
// wilayah atlas glyph yang berubah sejak render terakhir:
// (x, y, w, h, rgba wilayah) untuk upload parsial wgpu.
pub(crate) fn font_atlas_dirty() -> Option<(u32, u32, u32, u32, Vec<u8>)> {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        let (x, y, w, h) = st.font.dirty.take()?;
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for row in 0..h {
            let start = (((y + row) * FONT_ATLAS + x) * 4) as usize;
            out.extend_from_slice(&st.font.atlas[start..start + (w * 4) as usize]);
        }
        Some((x, y, w, h, out))
    })
}

// ---------- keadaan platform + API host (winit) ----------
struct Platform {
    width: f32, height: f32,
    started: Instant, frame_time: f32,
    keys_down: HashSet<KeyCode>,
    keys_pressed: HashSet<KeyCode>,
    last_key: Option<KeyCode>,
    chars: VecDeque<char>,
    mouse: Vec2,
    mouse_down: HashSet<MouseButton>,
    mouse_pressed: HashSet<MouseButton>,
    touches: Vec<Touch>,
    draws: Vec<DrawCmd>,
    ui_offset: (f32, f32), ui_alpha: f32,
    camera: Option<Camera3D>,
    material: Option<Material>,
    clear: Color,
    fullscreen_req: Option<bool>,
    rng: u64,
    textures: HashMap<u32, std::sync::Weak<std::sync::Mutex<TextureData>>>,
    next_tex: u32,
    font: FontState,
}
thread_local! {
    static STATE: RefCell<Platform> = RefCell::new(Platform {
        width: 1280.0, height: 720.0,
        started: Instant::now(), frame_time: 1.0 / 60.0,
        keys_down: HashSet::new(), keys_pressed: HashSet::new(),
        last_key: None,
        chars: VecDeque::new(), mouse: Vec2::ZERO,
        mouse_down: HashSet::new(), mouse_pressed: HashSet::new(),
        touches: Vec::new(), draws: Vec::new(),
        ui_offset: (0.0, 0.0), ui_alpha: 1.0,
        camera: None, material: None, clear: BLACK,
        fullscreen_req: None,
        rng: 0x2545F4914F6CDD1D
            ^ (std::process::id() as u64).wrapping_mul(0x9E3779B97F4A7C15),
        textures: HashMap::new(), next_tex: 0,
        font: FontState::new(),
    });
}
// Skala render internal preset kualitas: game menulis
// tiap frame, host/renderer membaca saat present.
// Koordinat logis (HUD/sentuh) tidak berubah.
static RENDER_SCALE_BITS: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(0x3F80_0000); // 1.0
pub(crate) fn platform_set_render_scale(s: f32) {
    let s = if s.is_finite() { s.clamp(0.5, 1.0) } else { 1.0 };
    RENDER_SCALE_BITS.store(s.to_bits(),
        std::sync::atomic::Ordering::Relaxed);
}
pub(crate) fn platform_render_scale() -> f32 {
    f32::from_bits(RENDER_SCALE_BITS.load(
        std::sync::atomic::Ordering::Relaxed))
}
// Shadow kategori Mati: bayangan kontak palsu juga mati
// (bukan hanya shadow map), ditulis tiap frame dari draw.
static SHADOW_ON: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);
pub(crate) fn platform_set_shadow_on(on: bool) {
    SHADOW_ON.store(on, std::sync::atomic::Ordering::Relaxed);
}
pub(crate) fn platform_shadow_on() -> bool {
    SHADOW_ON.load(std::sync::atomic::Ordering::Relaxed)
}
pub(crate) fn platform_set_size(w: u32, h: u32) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.width = w.max(1) as f32;
        st.height = h.max(1) as f32;
    });
}
pub(crate) fn platform_begin_frame(dt: f32) {
    STATE.with(|s| s.borrow_mut().frame_time = dt);
}
pub(crate) fn platform_end_frame() {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.keys_pressed.clear();
        st.mouse_pressed.clear();
        let mut i = 0;
        while i < st.touches.len() {
            let id = st.touches[i].id;
            let dead = st.touches.iter().any(|t|
                t.id == id && matches!(t.phase,
                    TouchPhase::Ended | TouchPhase::Cancelled));
            let superseded = st.touches[i].phase == TouchPhase::Started
                && st.touches[i + 1..].iter().any(|t| t.id == id);
            if dead || superseded {
                st.touches.remove(i);
            } else {
                i += 1;
            }
        }
        for t in &mut st.touches {
            if t.phase == TouchPhase::Started {
                t.phase = TouchPhase::Stationary;
            }
        }
        if st.font.atlas_full {
            // atlas glyph penuh (resize Linux banyak ukuran):
            // nolkan piksel lama agar tidak jadi ghost pixel lalu upload ulang.
            st.font.glyphs.clear();
            st.font.atlas.fill(0);
            st.font.shelf_x = 1;
            st.font.shelf_y = 1;
            st.font.shelf_h = 0;
            st.font.dirty = Some((0, 0, FONT_ATLAS, FONT_ATLAS));
            st.font.atlas_full = false;
        }
        st.chars.clear();
        st.last_key = None;
        st.draws.clear();
        st.camera = None;
        st.material = None;
    });
}
pub(crate) fn platform_key(k: KeyCode, pressed: bool, repeat: bool) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        if pressed {
            st.keys_down.insert(k);
            if !repeat {
                st.keys_pressed.insert(k);
                st.last_key = Some(k);
            }
        } else {
            st.keys_down.remove(&k);
        }
    });
}
pub(crate) fn platform_char(c: char) {
    if !c.is_control() {
        STATE.with(|s| s.borrow_mut().chars.push_back(c));
    }
}
pub(crate) fn platform_mouse(x: f32, y: f32) {
    STATE.with(|s| s.borrow_mut().mouse = vec2(x, y));
}
pub(crate) fn platform_mouse_button(b: MouseButton, pressed: bool) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        if pressed {
            st.mouse_down.insert(b);
            st.mouse_pressed.insert(b);
        } else {
            st.mouse_down.remove(&b);
        }
    });
}
pub(crate) fn platform_touch(id: u64, phase: TouchPhase, x: f32, y: f32) {
    // Peta sentuhan aktif: Started dalam frame dipertahankan meski
    // Ended/Moved menyusul sebelum frame tergambar, jadi ketuk cepat tak hilang.
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        let keep_started = phase != TouchPhase::Started
            && st.touches.iter().any(|t|
                t.id == id && t.phase == TouchPhase::Started);
        if keep_started {
            st.touches.retain(|t|
                !(t.id == id && t.phase != TouchPhase::Started));
        } else {
            st.touches.retain(|t| t.id != id);
        }
        st.touches.push(Touch { id, position: vec2(x, y), phase });
    });
}
pub(crate) fn platform_clear_input() {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.keys_down.clear();
        st.keys_pressed.clear();
        st.mouse_down.clear();
        st.mouse_pressed.clear();
        st.touches.clear();
    });
}
pub(crate) fn platform_take_draws() -> (Color, Vec<DrawCmd>) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        (st.clear, std::mem::take(&mut st.draws))
    })
}
pub(crate) fn platform_take_fullscreen() -> Option<bool> {
    STATE.with(|s| s.borrow_mut().fullscreen_req.take())
}
pub(crate) fn platform_texture(id: u32)
    -> Option<Arc<std::sync::Mutex<TextureData>>> {
    STATE.with(|s| s.borrow().textures.get(&id).and_then(|w| w.upgrade()))
}
// Renderer baru (resume Android): atlas glyph GPU kosong lagi,
// tandai wilayah terpakai kotor supaya di-upload ulang.
pub(crate) fn font_atlas_invalidate() {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        let h = (st.font.shelf_y + st.font.shelf_h).min(FONT_ATLAS);
        if h > 0 { st.font.dirty = Some((0, 0, FONT_ATLAS, h)); }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vektor_dan_warna() {
        assert_eq!(vec2(3.0, 4.0).length(), 5.0);
        assert_eq!(vec3(1.0, 0.0, 0.0).cross(vec3(0.0, 1.0, 0.0)),
                   vec3(0.0, 0.0, 1.0));
        // HDR >1 lolos ke shader (inti pijar), negatif/
        // alpha ter-clamp, NaN jadi 0
        assert_eq!(Vertex::new2(Vec3::ZERO, Vec2::ZERO,
                   Color::new(2.0, 0.5, -1.0, 1.0)).color,
                   [2.0, 0.5, 0.0, 1.0]);
        assert_eq!(hdr_color(Color::new(f32::NAN, 9.0,
                   f32::INFINITY, 2.0)), [0.0, 4.0, 0.0, 1.0]);
    }
    #[test]
    fn rand_dalam_rentang() {
        rand::srand(42);
        for _ in 0..1000 {
            let v = rand::gen_range(0u32, 10);
            assert!(v < 10);
            let f = rand::gen_range(-1.0f32, 1.0);
            assert!((-1.0..1.0).contains(&f));
        }
    }
    #[test]
    fn teks_terukur_dan_terantre() {
        platform_set_size(1280, 720);
        let d = measure_text("Muse N One", None, 24, 1.0);
        assert!(d.width > 50.0 && d.height > 0.0, "{d:?}");
        draw_text("Muse", 10.0, 30.0, 24.0, WHITE);
        let (_, draws) = platform_take_draws();
        assert_eq!(draws.len(), 1);
        assert!(font_atlas_dirty().is_some());
        platform_end_frame();
    }
    #[test]
    fn tepi_tombol_satu_frame() {
        platform_key(KeyCode::F, true, false);
        assert!(is_key_down(KeyCode::F) && is_key_pressed(KeyCode::F));
        platform_end_frame();
        assert!(is_key_down(KeyCode::F) && !is_key_pressed(KeyCode::F));
        platform_key(KeyCode::F, false, false);
        assert!(!is_key_down(KeyCode::F));
        platform_end_frame();
    }
    #[test]
    fn material_set_uniform_sebelum_use_sampai_ke_draw() {
        platform_begin_frame(0.016);
        let m = Material::default();
        m.set_uniform("fog_range", [52.0, 68.0]);
        m.set_uniform("cam_pos", [1.0, 2.0, 3.0]);
        gl_use_material(&m);
        set_camera(&Camera3D::default());
        draw_mesh(&Mesh::new(vec![], vec![], None));
        m.set_uniform("fog_range", [1.0, 2.0]);
        let (_, draws) = platform_take_draws();
        match &draws[0] {
            DrawCmd::Mesh { material, .. } => {
                let u = material.unwrap();
                assert_eq!(u.fog_range, [52.0, 68.0]);
                assert_eq!(u.cam_pos, [1.0, 2.0, 3.0]);
            }
            _ => panic!("bukan mesh"),
        }
        platform_end_frame();
    }
    #[test]
    fn sentuhan_diam_tetap_aktif_sampai_ended() {
        platform_touch(7, TouchPhase::Started, 10.0, 10.0);
        assert_eq!(touches()[0].phase, TouchPhase::Started);
        platform_end_frame();
        // jari diam: tetap ada sebagai Stationary dua frame
        assert_eq!(touches().len(), 1);
        assert_eq!(touches()[0].phase, TouchPhase::Stationary);
        platform_end_frame();
        assert_eq!(touches().len(), 1);
        platform_touch(7, TouchPhase::Ended, 10.0, 10.0);
        assert_eq!(touches()[0].phase, TouchPhase::Ended);
        platform_end_frame();
        assert!(touches().is_empty());
    }
    #[test]
    fn sentuhan_cepat_satu_frame_tetap_terbaca() {
        platform_clear_input();
        platform_touch(11, TouchPhase::Started, 20.0, 30.0);
        platform_touch(11, TouchPhase::Ended, 21.0, 31.0);
        let t1 = touches();
        assert!(t1.iter().any(|t| t.id == 11 && t.phase == TouchPhase::Started));
        assert!(t1.iter().any(|t| t.id == 11 && t.phase == TouchPhase::Ended));
        platform_end_frame();
        assert!(touches().is_empty());

        platform_touch(12, TouchPhase::Started, 40.0, 50.0);
        platform_touch(12, TouchPhase::Moved, 45.0, 55.0);
        let t2 = touches();
        assert!(t2.iter().any(|t| t.id == 12 && t.phase == TouchPhase::Started));
        assert!(t2.iter().any(|t| t.id == 12 && t.phase == TouchPhase::Moved));
        platform_end_frame();
        let t3 = touches();
        assert_eq!(t3.len(), 1);
        assert_eq!(t3[0].id, 12);
        assert_eq!(t3[0].phase, TouchPhase::Moved);
        platform_clear_input();
        platform_end_frame();
    }
}
