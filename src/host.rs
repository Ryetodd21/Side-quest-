// Host winit: window/event loop Android (NativeActivity) +
// Linux, permukaan wgpu Vulkan->GLES, input diteruskan ke
// platform.rs, satu Game::frame() sinkron per redraw.
use crate::platform::{
    platform_begin_frame, platform_char, platform_clear_input,
    platform_end_frame, platform_key, platform_mouse,
    platform_mouse_button, platform_set_size, platform_take_draws,
    platform_take_fullscreen, platform_touch,
    KeyCode as GKey, MouseButton as GMouse, TouchPhase as GPhase,
};
use crate::wgpu_render::{create_headless, pick_shadow_format,
    render_headless_ppm, Renderer};
use std::sync::Arc;
use std::time::Instant;

fn map_key(code: winit::keyboard::KeyCode) -> Option<GKey> {
    use winit::keyboard::KeyCode as W;
    Some(match code {
        W::KeyA => GKey::A, W::KeyB => GKey::B, W::KeyC => GKey::C,
        W::KeyD => GKey::D, W::KeyE => GKey::E, W::KeyF => GKey::F,
        W::KeyG => GKey::G, W::KeyH => GKey::H, W::KeyI => GKey::I,
        W::KeyJ => GKey::J, W::KeyK => GKey::K, W::KeyL => GKey::L,
        W::KeyM => GKey::M, W::KeyN => GKey::N, W::KeyO => GKey::O,
        W::KeyP => GKey::P, W::KeyQ => GKey::Q, W::KeyR => GKey::R,
        W::KeyS => GKey::S, W::KeyT => GKey::T, W::KeyU => GKey::U,
        W::KeyV => GKey::V, W::KeyW => GKey::W, W::KeyX => GKey::X,
        W::KeyY => GKey::Y, W::KeyZ => GKey::Z,
        W::Digit0 => GKey::Key0, W::Digit1 => GKey::Key1,
        W::Digit2 => GKey::Key2, W::Digit3 => GKey::Key3,
        W::Digit4 => GKey::Key4, W::Digit5 => GKey::Key5,
        W::Digit6 => GKey::Key6, W::Digit7 => GKey::Key7,
        W::Digit8 => GKey::Key8, W::Digit9 => GKey::Key9,
        W::Space => GKey::Space, W::Enter => GKey::Enter,
        W::Escape => GKey::Escape, W::Tab => GKey::Tab,
        W::Backspace => GKey::Backspace, W::Insert => GKey::Insert,
        W::Delete => GKey::Delete, W::ArrowUp => GKey::Up,
        W::ArrowDown => GKey::Down, W::ArrowLeft => GKey::Left,
        W::ArrowRight => GKey::Right, W::PageUp => GKey::PageUp,
        W::PageDown => GKey::PageDown, W::Home => GKey::Home,
        W::End => GKey::End, W::CapsLock => GKey::CapsLock,
        W::ScrollLock => GKey::ScrollLock, W::NumLock => GKey::NumLock,
        W::PrintScreen => GKey::PrintScreen, W::Pause => GKey::Pause,
        W::F1 => GKey::F1, W::F2 => GKey::F2, W::F3 => GKey::F3,
        W::F4 => GKey::F4, W::F5 => GKey::F5, W::F6 => GKey::F6,
        W::F7 => GKey::F7, W::F8 => GKey::F8, W::F9 => GKey::F9,
        W::F10 => GKey::F10, W::F11 => GKey::F11, W::F12 => GKey::F12,
        W::F13 => GKey::F13, W::F14 => GKey::F14, W::F15 => GKey::F15,
        W::F16 => GKey::F16, W::F17 => GKey::F17, W::F18 => GKey::F18,
        W::F19 => GKey::F19, W::F20 => GKey::F20, W::F21 => GKey::F21,
        W::F22 => GKey::F22, W::F23 => GKey::F23, W::F24 => GKey::F24,
        W::F25 => GKey::F25,
        W::Numpad0 => GKey::Kp0, W::Numpad1 => GKey::Kp1,
        W::Numpad2 => GKey::Kp2, W::Numpad3 => GKey::Kp3,
        W::Numpad4 => GKey::Kp4, W::Numpad5 => GKey::Kp5,
        W::Numpad6 => GKey::Kp6, W::Numpad7 => GKey::Kp7,
        W::Numpad8 => GKey::Kp8, W::Numpad9 => GKey::Kp9,
        W::NumpadDecimal => GKey::KpDecimal,
        W::NumpadDivide => GKey::KpDivide,
        W::NumpadMultiply => GKey::KpMultiply,
        W::NumpadSubtract => GKey::KpSubtract,
        W::NumpadAdd => GKey::KpAdd, W::NumpadEnter => GKey::KpEnter,
        W::NumpadEqual => GKey::KpEqual,
        W::ShiftLeft => GKey::LeftShift, W::ShiftRight => GKey::RightShift,
        W::ControlLeft => GKey::LeftControl,
        W::ControlRight => GKey::RightControl,
        W::AltLeft => GKey::LeftAlt, W::AltRight => GKey::RightAlt,
        W::SuperLeft => GKey::LeftSuper, W::SuperRight => GKey::RightSuper,
        W::ContextMenu => GKey::Menu,
        W::Quote => GKey::Apostrophe, W::Comma => GKey::Comma,
        W::Minus => GKey::Minus, W::Period => GKey::Period,
        W::Slash => GKey::Slash, W::Semicolon => GKey::Semicolon,
        W::Equal => GKey::Equal, W::BracketLeft => GKey::LeftBracket,
        W::Backslash => GKey::Backslash, W::BracketRight => GKey::RightBracket,
        W::Backquote => GKey::GraveAccent,
        _ => return None,
    })
}
// Android native keycode -> tombol game: Back + gamepad
// sentinel F13..F24 (pola lama patch miniquad). Sumbu analog
// pad Android tidak diekspos winit 0.30 (dinyatakan jujur).
fn map_android_native(code: u32) -> Option<GKey> {
    Some(match code {
        4 => GKey::Back,        // AKEYCODE_BACK
        96 => GKey::F13,        // BUTTON_A
        97 => GKey::F14,        // BUTTON_B
        99 => GKey::F15,        // BUTTON_X
        100 => GKey::F16,       // BUTTON_Y
        102 => GKey::F17,       // BUTTON_L1
        103 => GKey::F18,       // BUTTON_R1
        104 => GKey::F19,       // BUTTON_L2
        105 => GKey::F20,       // BUTTON_R2
        109 => GKey::F21,       // BUTTON_SELECT
        108 => GKey::F22,       // BUTTON_START
        106 => GKey::F23,       // BUTTON_THUMBL
        107 => GKey::F24,       // BUTTON_THUMBR
        23 => GKey::Enter,      // DPAD_CENTER
        82 => GKey::Menu,       // MENU
        19 => GKey::Up, 20 => GKey::Down,
        21 => GKey::Left, 22 => GKey::Right, // DPAD
        _ => return None,
    })
}

struct App {
    window: Option<Arc<winit::window::Window>>,
    instance: Option<wgpu::Instance>,
    surface: Option<wgpu::Surface<'static>>,
    renderer: Option<Renderer>,
    config: Option<wgpu::SurfaceConfiguration>,
    game: Option<crate::Game>,
    audio: Option<crate::audio_backend::AudioStream>,
    audio_retry: Option<Instant>,
    last_frame: Instant,
}
impl App {
    fn new() -> App {
        App { window: None, instance: None, surface: None,
              renderer: None, config: None, game: None,
              audio: None, audio_retry: None,
              last_frame: Instant::now() }
    }
    fn start_audio(&mut self) {
        if crate::audio_backend::AUDIO_ERROR
            .swap(false, std::sync::atomic::Ordering::Relaxed) {
            self.audio = None; // stream mati: coba lagi
            self.audio_retry = None;
        }
        if self.audio.is_some() { return; }
        if self.audio_retry.is_some_and(|t| t.elapsed().as_secs_f32() < 1.0) {
            return;
        }
        self.audio_retry = Some(Instant::now());
        match crate::audio_backend::start_audio() {
            Ok(stream) => {
                self.audio = Some(stream);
                self.audio_retry = None;
            }
            Err(e) => eprintln!("Muse N One audio gagal: {e}"),
        }
    }
    fn sync_config_to_window(&mut self) -> Option<wgpu::SurfaceConfiguration> {
        let size = self.window.as_ref()?.inner_size();
        if size.width == 0 || size.height == 0 { return None; }
        let max_dim = self.renderer.as_ref()?.device.limits()
            .max_texture_dimension_2d.max(1);
        let (w, h) = (size.width.min(max_dim), size.height.min(max_dim));
        if let Some(cfg) = &mut self.config {
            cfg.width = w;
            cfg.height = h;
            platform_set_size(w, h);
            Some(cfg.clone())
        } else { None }
    }
    fn recreate_surface(&mut self) -> bool {
        let Some(config) = self.sync_config_to_window() else { return false; };
        let (Some(instance), Some(window), Some(renderer)) =
            (&self.instance, &self.window, &self.renderer)
            else { return false };
        match instance.create_surface(window.clone()) {
            Ok(surface) => {
                surface.configure(&renderer.device, &config);
                self.surface = Some(surface);
                true
            }
            Err(e) => {
                eprintln!("Muse N One surface gagal dibuat ulang: {e}");
                self.surface = None;
                false
            }
        }
    }
    fn save_and_clear(&mut self) {
        if let Some(game) = &mut self.game { game.autosave(); }
        platform_clear_input();
    }
}
impl winit::application::ApplicationHandler for App {
    fn resumed(&mut self, el: &winit::event_loop::ActiveEventLoop) {
        self.last_frame = Instant::now();
        self.start_audio();
        if self.window.is_some() {
            if self.surface.is_none() && self.recreate_surface() {
                if let Some(w) = &self.window { w.request_redraw(); }
            }
            return;
        }
        let attrs = winit::window::Window::default_attributes()
            .with_title("Muse N One")
            .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 720.0));
        let window = Arc::new(el.create_window(attrs).expect("window"));
        // Vulkan dulu, GLES fallback; instance+surface dibuat
        // ulang per backend, satu request adapter per percobaan.
        let mut chosen = None;
        let mut errors: Vec<String> = Vec::new();
        for backends in [wgpu::Backends::VULKAN, wgpu::Backends::GL] {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
                backends,
                ..wgpu::InstanceDescriptor::new_with_display_handle(
                    Box::new(el.owned_display_handle())) });
            let surface = match instance.create_surface(window.clone()) {
                Ok(s) => s,
                Err(e) => { errors.push(format!("{backends:?} surface: {e}")); continue; }
            };
            let adapter = match pollster::block_on(instance.request_adapter(
                &wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: Some(&surface),
                    ..Default::default() })) {
                Ok(a) => a,
                Err(e) => { errors.push(format!("{backends:?} adapter: {e}")); continue; }
            };
            let caps = surface.get_capabilities(&adapter);
            if caps.formats.is_empty() || caps.alpha_modes.is_empty() {
                errors.push(format!("{backends:?} caps kosong"));
                continue;
            }
            // Unorm diutamakan: warna mentah sama seperti lama.
            let format = caps.formats.iter().copied()
                .find(|f| matches!(f, wgpu::TextureFormat::Bgra8Unorm
                    | wgpu::TextureFormat::Rgba8Unorm))
                .or_else(|| caps.formats.iter().copied()
                    .find(|f| matches!(f, wgpu::TextureFormat::Bgra8UnormSrgb
                        | wgpu::TextureFormat::Rgba8UnormSrgb)))
                .unwrap_or(caps.formats[0]);
            let info = adapter.get_info();
            match pollster::block_on(adapter.request_device(
                &wgpu::DeviceDescriptor { label: Some("muse-n-one"),
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::downlevel_defaults()
                        .using_resolution(adapter.limits()),
                    ..Default::default() })) {
                Ok((device, queue)) => {
                    let (sf, sup) = pick_shadow_format(&adapter);
                    let renderer = Renderer::new(device, queue, format,
                        format!("{:?} {}", info.backend, info.name),
                        sf, sup);
                    chosen = Some((instance, surface, renderer, format,
                                   caps.alpha_modes[0]));
                    break;
                }
                Err(e) => errors.push(format!("{backends:?} device: {e}")),
            }
        }
        let (instance, surface, renderer, format, alpha_mode) = chosen
            .unwrap_or_else(|| panic!(
                "tidak ada adapter Vulkan/GLES: {}", errors.join("; ")));
        eprintln!("Muse N One backend={} format={format:?}", renderer.backend);
        let size = window.inner_size();
        let max_dim = renderer.device.limits().max_texture_dimension_2d.max(1);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format, color_space: wgpu::SurfaceColorSpace::Auto,
            width: size.width.clamp(1, max_dim),
            height: size.height.clamp(1, max_dim),
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode, view_formats: vec![] };
        surface.configure(&renderer.device, &config);
        platform_set_size(config.width, config.height);
        self.window = Some(window);
        self.instance = Some(instance);
        self.surface = Some(surface);
        self.renderer = Some(renderer);
        self.config = Some(config);
        if self.game.is_none() {
            self.game = Some(crate::Game::new());
        }
        self.last_frame = Instant::now();
        self.window.as_ref().unwrap().request_redraw();
    }
    fn suspended(&mut self, _el: &winit::event_loop::ActiveEventLoop) {
        self.save_and_clear();
        self.audio = None;
        self.audio_retry = None;
        self.surface = None;
        self.instance = None;
        self.window = None;
        self.renderer = None;
        self.config = None;
        self.last_frame = Instant::now();
    }
    fn window_event(&mut self, el: &winit::event_loop::ActiveEventLoop,
                    _id: winit::window::WindowId,
                    event: winit::event::WindowEvent) {
        use winit::event::{ElementState, MouseButton, TouchPhase, WindowEvent};
        use winit::keyboard::PhysicalKey;
        match event {
            WindowEvent::CloseRequested => {
                self.save_and_clear();
                el.exit();
            }
            WindowEvent::Occluded(false) | WindowEvent::Focused(true) => {
                self.last_frame = Instant::now();
                if let Some(w) = &self.window { w.request_redraw(); }
            }
            WindowEvent::Focused(false) => platform_clear_input(),
            WindowEvent::Resized(_) => {
                if let Some(cfg) = self.sync_config_to_window() {
                    if let (Some(s), Some(r)) = (&self.surface, &self.renderer) {
                        s.configure(&r.device, &cfg);
                    }
                    if let Some(w) = &self.window { w.request_redraw(); }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state == ElementState::Pressed;
                let key = match event.physical_key {
                    PhysicalKey::Code(code) => map_key(code),
                    PhysicalKey::Unidentified(
                        winit::keyboard::NativeKeyCode::Android(code)) =>
                        map_android_native(code),
                    _ => None,
                };
                if let Some(k) = key {
                    platform_key(k, pressed, event.repeat);
                }
                if pressed {
                    if let Some(text) = &event.text {
                        for c in text.chars() { platform_char(c); }
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                platform_mouse(position.x as f32, position.y as f32);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let b = match button {
                    MouseButton::Left => GMouse::Left,
                    MouseButton::Right => GMouse::Right,
                    MouseButton::Middle => GMouse::Middle,
                    _ => GMouse::Unknown,
                };
                platform_mouse_button(b, state == ElementState::Pressed);
            }
            WindowEvent::Touch(touch) => {
                let phase = match touch.phase {
                    TouchPhase::Started => GPhase::Started,
                    TouchPhase::Moved => GPhase::Moved,
                    TouchPhase::Ended => GPhase::Ended,
                    TouchPhase::Cancelled => GPhase::Cancelled,
                };
                platform_touch(touch.id, phase,
                               touch.location.x as f32,
                               touch.location.y as f32);
            }
            WindowEvent::RedrawRequested => {
                let Some(window) = self.window.clone() else { return };
                self.start_audio();
                if self.surface.is_none() {
                    if !self.recreate_surface() {
                        window.request_redraw();
                    }
                    return;
                }
                let Some(surface) = self.surface.take() else { return };
                let (frame, suboptimal) = match surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(f) => (f, false),
                    wgpu::CurrentSurfaceTexture::Suboptimal(f) => (f, true),
                    wgpu::CurrentSurfaceTexture::Outdated => {
                        if let Some(cfg) = self.sync_config_to_window() {
                            if let Some(r) = &self.renderer {
                                surface.configure(&r.device, &cfg);
                            }
                        }
                        self.surface = Some(surface);
                        window.request_redraw();
                        return;
                    }
                    wgpu::CurrentSurfaceTexture::Lost => {
                        drop(surface);
                        if self.recreate_surface() { window.request_redraw(); }
                        return;
                    }
                    wgpu::CurrentSurfaceTexture::Timeout => {
                        self.surface = Some(surface);
                        window.request_redraw();
                        return;
                    }
                    wgpu::CurrentSurfaceTexture::Occluded => {
                        self.surface = Some(surface);
                        return;
                    }
                    wgpu::CurrentSurfaceTexture::Validation => {
                        eprintln!("Muse N One surface validation error");
                        drop(surface);
                        if self.recreate_surface() {
                            window.request_redraw();
                        }
                        return;
                    }
                };
                let dt = self.last_frame.elapsed().as_secs_f32().clamp(0.0, 0.1);
                self.last_frame = Instant::now();
                let (fw, fh) = (frame.texture.width(),
                                frame.texture.height());
                platform_set_size(fw, fh);
                platform_begin_frame(dt);
                if let Some(game) = &mut self.game { game.frame(); }
                let (clear, draws) = platform_take_draws();
                if let Some(full) = platform_take_fullscreen() {
                    window.set_fullscreen(if full {
                        Some(winit::window::Fullscreen::Borderless(None))
                    } else { None });
                }
                let view = frame.texture.create_view(&Default::default());
                if let Some(renderer) = &mut self.renderer {
                    renderer.render(&view, fw, fh, clear, draws);
                    renderer.queue.present(frame);
                }
                if suboptimal {
                    if let Some(cfg) = self.sync_config_to_window() {
                        if let Some(r) = &self.renderer {
                            surface.configure(&r.device, &cfg);
                        }
                    }
                }
                platform_end_frame();
                self.surface = Some(surface);
                window.request_redraw();
            }
            _ => {}
        }
    }
}
pub(crate) fn run_windowed() {
    crate::install_panic_hook();
    let el = winit::event_loop::EventLoop::new().expect("event loop");
    let mut app = App::new();
    el.run_app(&mut app).expect("run");
}
// winit EventLoop hanya bisa dibuat sekali per proses.
// Activity yang dibuat ulang di proses lama (relaunch sesudah
// exit/Back, config change) memanggil android_main lagi:
// jangan panic RecreationAttempt, keluar bersih supaya
// peluncuran berikutnya mulai proses segar.
fn loop_sudah_dibuat() -> bool {
    static SUDAH: std::sync::atomic::AtomicBool =
        std::sync::atomic::AtomicBool::new(false);
    SUDAH.swap(true, std::sync::atomic::Ordering::SeqCst)
}
#[cfg(target_os = "android")]
pub(crate) fn run_android(app: android_activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    if loop_sudah_dibuat() {
        eprintln!("Muse N One android_main kedua di proses lama; \
                   keluar untuk restart bersih");
        std::process::exit(0);
    }
    crate::panic::set_android_data_dir(app.internal_data_path());
    crate::install_panic_hook();
    let el = match winit::event_loop::EventLoop::builder()
        .with_android_app(app).build() {
        Ok(el) => el,
        Err(e) => {
            eprintln!("Muse N One event loop gagal ({e}); \
                       keluar untuk restart bersih");
            std::process::exit(0);
        }
    };
    let mut a = App::new();
    let _ = el.run_app(&mut a);
    // Loop selesai (exit/Back): akhiri proses, jangan tinggalkan
    // proses basi yang membuat relaunch kena RecreationAttempt.
    std::process::exit(0);
}
#[cfg(test)]
mod tes_host {
    #[test]
    fn event_loop_kedua_terdeteksi() {
        // Panggilan pertama bebas, kedua harus terdeteksi agar
        // run_android keluar bersih, bukan panic.
        let _ = super::loop_sudah_dibuat();
        assert!(super::loop_sudah_dibuat());
    }
    #[test]
    fn ondestroy_bunuh_proses_sebelum_super() {
        // Regresi relaunch: guard android_main kedua saja tidak
        // cukup (relaunch pertama keluar sekali). Activity mati
        // harus membunuh proses sebelum super.onDestroy()
        // menunggu thread native yang loop-nya tak pernah keluar.
        let java = include_str!("../tools/android/MainActivity.java");
        let kill = java.find("killProcess").expect("killProcess ada");
        let sup = java.find("super.onDestroy()").expect("super ada");
        assert!(kill < sup, "killProcess harus sebelum super.onDestroy");
    }
}
// Headless: jalankan N frame game asli (dt tetap 1/60) lalu
// render frame terakhir offscreen ke PPM. Bukti pipeline +
// preview; angka host bukan FPS HP. `play` = langsung masuk
// dunia seed bawaan tanpa menulis save.
thread_local! {
    // override kategori terpisah + panel Pengaturan untuk
    // benchmark/preview headless (bukan jalur gameplay)
    pub(crate) static HEADLESS_GFX:
        std::cell::Cell<Option<crate::GfxSettings>> =
        const { std::cell::Cell::new(None) };
    pub(crate) static HEADLESS_SETTINGS:
        std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
pub(crate) fn run_headless(frames: u32, path: &str, play: bool,
                           hour: f32, interior: bool, quality: u8,
                           torch: bool)
    -> Result<String, String> {
    crate::install_panic_hook();
    crate::save::NO_SAVE.store(true,
        std::sync::atomic::Ordering::Relaxed);
    platform_set_size(1280, 720);
    let mut game = crate::Game::new();
    if play {
        game.start_new_game(crate::DEFAULT_SEED, false);
        game.headless_scene_torch(hour, interior, quality, torch);
    }
    let mut renderer = create_headless()?;
    let backend = renderer.backend.clone();
    // Render tiap frame: shadow cache/update-rate + animasi
    // HUD terukur apa adanya (frame terakhir = PPM).
    for _ in 0..frames.max(1) {
        platform_begin_frame(1.0 / 60.0);
        game.frame();
        let (clear, draws) = platform_take_draws();
        render_headless_ppm(&mut renderer, 1280, 720,
                            clear, draws, path)?;
        platform_end_frame();
    }
    let (draws_n, tri, sh_draws, sh_tri, sh_res, sh_casc,
         sh_bytes) = renderer.last_stats;
    Ok(format!("headless {frames} frame backend={backend}         draw={draws_n} tri={tri} shadow_draw={sh_draws}         shadow_tri_submitted={sh_tri} shadow_tile={sh_res}         cascades={sh_casc} shadow_kib={} -> {path}",
        sh_bytes / 1024))
}
