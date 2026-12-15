// Backend audio Android FFI Rust murni: AAudio (API 26+,
// dlopen supaya minSdk 24 tetap bisa load) dengan fallback
// OpenSL ES buffer-queue (API 24-25). Tanpa cpal/Oboe/C++
// runtime: crash dlopen __cxa_pure_virtual 2026-12-16 berasal
// dari oboe-sys yang butuh libc++ tanpa provider di APK.
// Mixer/bus/mute/190 suara tetap di audio_backend.rs bersama.
// Callback real-time: hanya try_lock mixer + render ke buffer
// yang disediakan; tanpa alokasi dan tanpa lock berat.
use super::{mixer, Mixer, AUDIO_ERROR};
use std::ffi::{c_char, c_void, CStr};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

pub(crate) enum AudioStream {
    AAudio(AAudioStream),
    OpenSl(OpenSlStream),
}

pub(crate) fn start_audio() -> Result<AudioStream, String> {
    match AAudioStream::open() {
        Ok(s) => Ok(AudioStream::AAudio(s)),
        Err(e) => {
            // API 24-25 tidak punya libaaudio; perangkat API
            // 26+ yang gagal AAudio juga dicoba OpenSL ES.
            eprintln!("audio AAudio gagal ({e}), coba OpenSL ES");
            OpenSlStream::open().map(AudioStream::OpenSl)
        }
    }
}

struct CallbackCtx {
    mixer: Arc<Mutex<Mixer>>,
    channels: usize,
    rate: u32,
}
impl CallbackCtx {
    fn render_f32(&self, out: &mut [f32]) {
        match self.mixer.try_lock() {
            Ok(mut m) => m.render(out, self.channels, self.rate),
            Err(_) => out.fill(0.0),
        }
    }
}

// ---------------- AAudio via dlopen ----------------
type AResult = i32;
type DataCb = unsafe extern "C" fn(
    *mut c_void, *mut c_void, *mut c_void, i32) -> i32;
type ErrorCb = unsafe extern "C" fn(*mut c_void, *mut c_void, AResult);

unsafe extern "C" fn aaudio_data_cb(
    _stream: *mut c_void, user: *mut c_void,
    data: *mut c_void, frames: i32) -> i32 {
    if user.is_null() || data.is_null() || frames <= 0 { return 0; }
    let ctx = unsafe { &*(user as *const CallbackCtx) };
    let out = unsafe {
        std::slice::from_raw_parts_mut(
            data as *mut f32, frames as usize * ctx.channels)
    };
    ctx.render_f32(out);
    0 // AAUDIO_CALLBACK_RESULT_CONTINUE
}
unsafe extern "C" fn aaudio_error_cb(
    _stream: *mut c_void, _user: *mut c_void, _err: AResult) {
    // Disconnect/perubahan perangkat: host memeriksa flag ini
    // tiap redraw, membuang stream, dan membuka ulang.
    AUDIO_ERROR.store(true, Ordering::Relaxed);
}

struct AAudioLib {
    handle: *mut c_void,
    create_builder: unsafe extern "C" fn(*mut *mut c_void) -> AResult,
    builder_set_format: unsafe extern "C" fn(*mut c_void, i32),
    builder_set_channels: unsafe extern "C" fn(*mut c_void, i32),
    builder_set_rate: unsafe extern "C" fn(*mut c_void, i32),
    builder_set_sharing: unsafe extern "C" fn(*mut c_void, i32),
    builder_set_perf: unsafe extern "C" fn(*mut c_void, i32),
    builder_set_usage: Option<unsafe extern "C" fn(*mut c_void, i32)>,
    builder_set_data_cb: unsafe extern "C" fn(
        *mut c_void, DataCb, *mut c_void),
    builder_set_error_cb: unsafe extern "C" fn(
        *mut c_void, ErrorCb, *mut c_void),
    builder_open: unsafe extern "C" fn(
        *mut c_void, *mut *mut c_void) -> AResult,
    builder_delete: unsafe extern "C" fn(*mut c_void) -> AResult,
    get_rate: unsafe extern "C" fn(*mut c_void) -> i32,
    get_channels: unsafe extern "C" fn(*mut c_void) -> i32,
    get_format: unsafe extern "C" fn(*mut c_void) -> i32,
    get_burst: unsafe extern "C" fn(*mut c_void) -> i32,
    set_buffer_frames: unsafe extern "C" fn(*mut c_void, i32) -> i32,
    request_start: unsafe extern "C" fn(*mut c_void) -> AResult,
    request_stop: unsafe extern "C" fn(*mut c_void) -> AResult,
    close: unsafe extern "C" fn(*mut c_void) -> AResult,
}
unsafe impl Send for AAudioLib {}

unsafe extern "C" {
    fn dlopen(filename: *const c_char, flag: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> i32;
}

impl AAudioLib {
    fn load() -> Result<AAudioLib, String> {
        const RTLD_NOW: i32 = 2;
        let name = CStr::from_bytes_with_nul(b"libaaudio.so\0").unwrap();
        let handle = unsafe { dlopen(name.as_ptr(), RTLD_NOW) };
        if handle.is_null() {
            return Err("libaaudio.so tidak ada (API < 26)".into());
        }
        macro_rules! sym {
            ($n:literal) => {{
                let c = CStr::from_bytes_with_nul(
                    concat!($n, "\0").as_bytes()).unwrap();
                let p = unsafe { dlsym(handle, c.as_ptr()) };
                if p.is_null() {
                    unsafe { dlclose(handle) };
                    return Err(format!("simbol AAudio {} hilang", $n));
                }
                unsafe { std::mem::transmute(p) }
            }};
        }
        macro_rules! opt_sym {
            ($n:literal) => {{
                let c = CStr::from_bytes_with_nul(
                    concat!($n, "\0").as_bytes()).unwrap();
                let p = unsafe { dlsym(handle, c.as_ptr()) };
                if p.is_null() { None } else { Some(unsafe { std::mem::transmute(p) }) }
            }};
        }
        Ok(AAudioLib {
            handle,
            create_builder: sym!("AAudio_createStreamBuilder"),
            builder_set_format: sym!("AAudioStreamBuilder_setFormat"),
            builder_set_channels:
                sym!("AAudioStreamBuilder_setChannelCount"),
            builder_set_rate: sym!("AAudioStreamBuilder_setSampleRate"),
            builder_set_sharing: sym!("AAudioStreamBuilder_setSharingMode"),
            builder_set_perf:
                sym!("AAudioStreamBuilder_setPerformanceMode"),
            // API 28+: opsional agar API 26-27 (Android 8) tetap memakai AAudio.
            builder_set_usage: opt_sym!("AAudioStreamBuilder_setUsage"),
            builder_set_data_cb:
                sym!("AAudioStreamBuilder_setDataCallback"),
            builder_set_error_cb:
                sym!("AAudioStreamBuilder_setErrorCallback"),
            builder_open: sym!("AAudioStreamBuilder_openStream"),
            builder_delete: sym!("AAudioStreamBuilder_delete"),
            get_rate: sym!("AAudioStream_getSampleRate"),
            get_channels: sym!("AAudioStream_getChannelCount"),
            get_format: sym!("AAudioStream_getFormat"),
            get_burst: sym!("AAudioStream_getFramesPerBurst"),
            set_buffer_frames: sym!("AAudioStream_setBufferSizeInFrames"),
            request_start: sym!("AAudioStream_requestStart"),
            request_stop: sym!("AAudioStream_requestStop"),
            close: sym!("AAudioStream_close"),
        })
    }
}
impl Drop for AAudioLib {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe { dlclose(self.handle) };
        }
    }
}

pub(crate) struct AAudioStream {
    lib: AAudioLib,
    stream: *mut c_void,
    // ctx dibuang SESUDAH stop+close di Drop (urutan field
    // tidak diandalkan; Drop manual mengosongkan stream dulu).
    ctx: Option<Box<CallbackCtx>>,
}
unsafe impl Send for AAudioStream {}

impl AAudioStream {
    fn open() -> Result<AAudioStream, String> {
        let lib = AAudioLib::load()?;
        let mut builder: *mut c_void = std::ptr::null_mut();
        let r = unsafe { (lib.create_builder)(&mut builder) };
        if r != 0 || builder.is_null() {
            return Err(format!("AAudio builder gagal {r}"));
        }
        // PCM float stereo; rate 0 = bawaan perangkat (biasanya
        // 48 kHz), mixer me-resample tiap suara ke rate nyata.
        let ctx = Box::new(CallbackCtx {
            mixer: mixer().clone(), channels: 2, rate: 48000 });
        let user = &*ctx as *const CallbackCtx as *mut c_void;
        unsafe {
            (lib.builder_set_format)(builder, 2); // PCM_FLOAT
            (lib.builder_set_channels)(builder, 2);
            (lib.builder_set_rate)(builder, 0);
            (lib.builder_set_sharing)(builder, 1); // SHARED
            (lib.builder_set_perf)(builder, 12); // LOW_LATENCY
            if let Some(set_usage) = lib.builder_set_usage {
                set_usage(builder, 14); // USAGE_GAME
            }
            (lib.builder_set_data_cb)(builder, aaudio_data_cb, user);
            (lib.builder_set_error_cb)(builder, aaudio_error_cb, user);
        }
        let mut stream: *mut c_void = std::ptr::null_mut();
        let r = unsafe { (lib.builder_open)(builder, &mut stream) };
        unsafe { (lib.builder_delete)(builder) };
        if r != 0 || stream.is_null() {
            return Err(format!("AAudio openStream gagal {r}"));
        }
        let (rate, channels, format) = unsafe {
            ((lib.get_rate)(stream), (lib.get_channels)(stream),
             (lib.get_format)(stream))
        };
        if rate <= 0 || channels != 2 || format != 2 {
            unsafe { (lib.close)(stream) };
            return Err(format!(
                "AAudio format tak cocok rate={rate} ch={channels} fmt={format}"));
        }
        let mut ctx = ctx;
        ctx.rate = rate as u32;
        // Buffer 2x burst: latensi rendah tanpa underrun gampang.
        let burst = unsafe { (lib.get_burst)(stream) };
        if burst > 0 {
            unsafe { (lib.set_buffer_frames)(stream, burst * 2) };
        }
        let r = unsafe { (lib.request_start)(stream) };
        if r != 0 {
            unsafe { (lib.close)(stream) };
            return Err(format!("AAudio requestStart gagal {r}"));
        }
        Ok(AAudioStream { lib, stream, ctx: Some(ctx) })
    }
}
impl Drop for AAudioStream {
    fn drop(&mut self) {
        if !self.stream.is_null() {
            unsafe {
                (self.lib.request_stop)(self.stream);
                (self.lib.close)(self.stream);
            }
            self.stream = std::ptr::null_mut();
        }
        // Callback tidak lagi dipanggil sesudah close; ctx aman
        // dibuang sekarang (tanpa use-after-free).
        self.ctx = None;
    }
}

// ---------------- OpenSL ES fallback API 24-25 ----------------
// Vtable dipanggil lewat indeks sesuai header NDK
// SLES/OpenSLES.h + OpenSLES_Android.h.
type SlResult = u32;
type SlBoolean = u32;
type SlObject = *const *const usize;
const SL_OK: SlResult = 0;
const SL_BOOL_FALSE: SlBoolean = 0;
const SL_BOOL_TRUE: SlBoolean = 1;
// Indeks vtable dari header NDK SLES/OpenSLES.h & OpenSLES_Android.h.
const SL_OBJ_REALIZE: usize = 0;
const SL_OBJ_GET_INTERFACE: usize = 3;
const SL_OBJ_DESTROY: usize = 6;
const SL_ENG_CREATE_PLAYER: usize = 2;
const SL_ENG_CREATE_MIX: usize = 7;
const SL_PLAY_SET_STATE: usize = 0;
const SL_BQ_ENQUEUE: usize = 0;
const SL_BQ_REGISTER_CB: usize = 3;
const _: () = {
    assert!(std::mem::size_of::<SlBoolean>() == 4);
    assert!(SL_OBJ_REALIZE == 0 && SL_OBJ_GET_INTERFACE == 3 && SL_OBJ_DESTROY == 6);
    assert!(SL_ENG_CREATE_PLAYER == 2 && SL_ENG_CREATE_MIX == 7);
    assert!(SL_PLAY_SET_STATE == 0 && SL_BQ_ENQUEUE == 0 && SL_BQ_REGISTER_CB == 3);
};

#[link(name = "OpenSLES")]
unsafe extern "C" {
    fn slCreateEngine(
        engine: *mut SlObject, num_options: u32,
        options: *const c_void, num_interfaces: u32,
        ids: *const *const c_void,
        required: *const SlBoolean) -> SlResult;
    static SL_IID_ENGINE: *const c_void;
    static SL_IID_PLAY: *const c_void;
    static SL_IID_ANDROIDSIMPLEBUFFERQUEUE: *const c_void;
}

unsafe fn sl_fn<T>(obj: SlObject, idx: usize) -> T {
    let vtable = unsafe { *obj };
    unsafe { std::mem::transmute_copy(&*vtable.add(idx)) }
}
unsafe fn sl_realize(obj: SlObject) -> SlResult {
    let f: unsafe extern "C" fn(SlObject, SlBoolean) -> SlResult =
        unsafe { sl_fn(obj, SL_OBJ_REALIZE) };
    unsafe { f(obj, SL_BOOL_FALSE) }
}
unsafe fn sl_destroy(obj: SlObject) {
    if obj.is_null() { return; }
    let f: unsafe extern "C" fn(SlObject) = unsafe { sl_fn(obj, SL_OBJ_DESTROY) };
    unsafe { f(obj) }
}
unsafe fn sl_get_interface(
    obj: SlObject, iid: *const c_void, out: *mut SlObject) -> SlResult {
    let f: unsafe extern "C" fn(
        SlObject, *const c_void, *mut c_void) -> SlResult =
        unsafe { sl_fn(obj, SL_OBJ_GET_INTERFACE) };
    unsafe { f(obj, iid, out as *mut c_void) }
}

const SL_FRAMES: usize = 1024;
const SL_BUFFERS: usize = 4;
const SL_RATE: u32 = 48000;

struct SlCtx {
    cb: CallbackCtx,
    queue: SlObject,
    buffers: Vec<Vec<i16>>,
    scratch: Vec<f32>,
    next: usize,
}
unsafe impl Send for SlCtx {}

impl SlCtx {
    fn fill_enqueue(&mut self) {
        let idx = self.next;
        self.next = (self.next + 1) % SL_BUFFERS;
        self.cb.render_f32(&mut self.scratch);
        for (o, s) in self.buffers[idx].iter_mut().zip(&self.scratch) {
            *o = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        }
        let enqueue: unsafe extern "C" fn(
            SlObject, *const c_void, u32) -> SlResult =
            unsafe { sl_fn(self.queue, SL_BQ_ENQUEUE) };
        let r = unsafe {
            enqueue(self.queue,
                    self.buffers[idx].as_ptr() as *const c_void,
                    (SL_FRAMES * 2 * 2) as u32)
        };
        if r != SL_OK {
            AUDIO_ERROR.store(true, Ordering::Relaxed);
        }
    }
}
unsafe extern "C" fn sl_buffer_cb(_queue: SlObject, user: *mut c_void) {
    if user.is_null() { return; }
    let ctx = unsafe { &mut *(user as *mut SlCtx) };
    ctx.fill_enqueue();
}

pub(crate) struct OpenSlStream {
    engine: SlObject,
    mix: SlObject,
    player: SlObject,
    play: SlObject,
    ctx: Option<Box<SlCtx>>,
}
unsafe impl Send for OpenSlStream {}

#[repr(C)]
struct SlDataSource { locator: *mut c_void, format: *mut c_void }
#[repr(C)]
struct SlLocatorQueue { ty: u32, num_buffers: u32 }
#[repr(C)]
struct SlLocatorMix { ty: u32, mix: SlObject }
#[repr(C)]
struct SlFormatPcm {
    ty: u32, channels: u32, samples_per_sec_milli: u32,
    bits: u32, container: u32, channel_mask: u32, endianness: u32,
}

impl OpenSlStream {
    fn open() -> Result<OpenSlStream, String> {
        unsafe {
            let mut engine: SlObject = std::ptr::null();
            let ids = [SL_IID_ENGINE];
            let req = [SL_BOOL_TRUE];
            let r = slCreateEngine(&mut engine, 0, std::ptr::null(),
                                   1, ids.as_ptr(), req.as_ptr());
            if r != SL_OK || engine.is_null() {
                return Err(format!("OpenSL engine gagal {r}"));
            }
            let mut guard = OpenSlStream {
                engine, mix: std::ptr::null(),
                player: std::ptr::null(), play: std::ptr::null(),
                ctx: None };
            if sl_realize(engine) != SL_OK {
                return Err("OpenSL engine realize gagal".into());
            }
            let mut engine_itf: SlObject = std::ptr::null();
            if sl_get_interface(engine, SL_IID_ENGINE,
                                &mut engine_itf) != SL_OK {
                return Err("OpenSL engine interface gagal".into());
            }
            let create_mix: unsafe extern "C" fn(
                SlObject, *mut SlObject, u32,
                *const *const c_void, *const SlBoolean) -> SlResult =
                sl_fn(engine_itf, SL_ENG_CREATE_MIX);
            let mut mix: SlObject = std::ptr::null();
            if create_mix(engine_itf, &mut mix, 0,
                          std::ptr::null(), std::ptr::null()) != SL_OK {
                return Err("OpenSL output mix gagal".into());
            }
            guard.mix = mix;
            if sl_realize(mix) != SL_OK {
                return Err("OpenSL mix realize gagal".into());
            }
            let mut locator_q = SlLocatorQueue {
                ty: 0x800007BD, num_buffers: SL_BUFFERS as u32 };
            let mut format = SlFormatPcm {
                ty: 2, channels: 2,
                samples_per_sec_milli: SL_RATE * 1000,
                bits: 16, container: 16,
                channel_mask: 0x3, endianness: 2 };
            let mut src = SlDataSource {
                locator: &mut locator_q as *mut _ as *mut c_void,
                format: &mut format as *mut _ as *mut c_void };
            let mut locator_mix = SlLocatorMix { ty: 4, mix };
            let mut sink = SlDataSource {
                locator: &mut locator_mix as *mut _ as *mut c_void,
                format: std::ptr::null_mut() };
            let pids = [SL_IID_PLAY, SL_IID_ANDROIDSIMPLEBUFFERQUEUE];
            let preq = [SL_BOOL_TRUE, SL_BOOL_TRUE];
            let create_player: unsafe extern "C" fn(
                SlObject, *mut SlObject, *mut SlDataSource,
                *mut SlDataSource, u32,
                *const *const c_void, *const SlBoolean) -> SlResult =
                sl_fn(engine_itf, SL_ENG_CREATE_PLAYER);
            let mut player: SlObject = std::ptr::null();
            let r = create_player(engine_itf, &mut player,
                                  &mut src, &mut sink, 2,
                                  pids.as_ptr(), preq.as_ptr());
            if r != SL_OK || player.is_null() {
                return Err(format!("OpenSL player gagal {r}"));
            }
            guard.player = player;
            if sl_realize(player) != SL_OK {
                return Err("OpenSL player realize gagal".into());
            }
            let mut play: SlObject = std::ptr::null();
            let mut queue: SlObject = std::ptr::null();
            if sl_get_interface(player, SL_IID_PLAY, &mut play) != SL_OK
                || sl_get_interface(player,
                    SL_IID_ANDROIDSIMPLEBUFFERQUEUE,
                    &mut queue) != SL_OK {
                return Err("OpenSL play/queue interface gagal".into());
            }
            guard.play = play;
            let mut ctx = Box::new(SlCtx {
                cb: CallbackCtx { mixer: mixer().clone(),
                                  channels: 2, rate: SL_RATE },
                queue,
                buffers: vec![vec![0i16; SL_FRAMES * 2]; SL_BUFFERS],
                scratch: vec![0.0f32; SL_FRAMES * 2],
                next: 0,
            });
            let register: unsafe extern "C" fn(
                SlObject,
                unsafe extern "C" fn(SlObject, *mut c_void),
                *mut c_void) -> SlResult = sl_fn(queue, SL_BQ_REGISTER_CB);
            if register(queue, sl_buffer_cb,
                        &mut *ctx as *mut SlCtx as *mut c_void) != SL_OK {
                return Err("OpenSL register callback gagal".into());
            }
            for _ in 0..SL_BUFFERS { ctx.fill_enqueue(); }
            guard.ctx = Some(ctx);
            let set_state: unsafe extern "C" fn(
                SlObject, u32) -> SlResult = sl_fn(play, SL_PLAY_SET_STATE);
            if set_state(play, 3) != SL_OK {
                return Err("OpenSL play gagal".into());
            }
            Ok(guard)
        }
    }
}
impl Drop for OpenSlStream {
    fn drop(&mut self) {
        unsafe {
            if !self.play.is_null() {
                let set_state: unsafe extern "C" fn(
                    SlObject, u32) -> SlResult = sl_fn(self.play, SL_PLAY_SET_STATE);
                set_state(self.play, 1); // STOPPED
            }
            // Destroy player dulu: callback buffer tidak lagi
            // dipanggil sesudahnya, ctx aman dibuang.
            sl_destroy(self.player);
            self.player = std::ptr::null();
            self.play = std::ptr::null();
            self.ctx = None;
            sl_destroy(self.mix);
            sl_destroy(self.engine);
        }
    }
}
