// Renderer wgpu: mengeksekusi antrean perintah platform.rs
// dalam urutan gambar yang sama seperti macroquad lama
// (langit 2D -> mesh 3D fog/alpha-test -> HUD 2D), satu pass,
// depth LessEqual untuk 3D dan Always tanpa tulis untuk 2D.
// Warna dipertahankan mentah (format Unorm, bukan sRGB) supaya
// tampilan pixel tidak berubah dari framebuffer lama; bila
// surface hanya menyediakan sRGB, shader mengonversi balik.
use crate::lighting::*;
use crate::platform::*;
use std::collections::HashMap;

pub(crate) const SHADER: &str = r#"
struct U {
    mvp: mat4x4<f32>,
    cam_pos: vec3<f32>, fog_near: f32,
    fog_color: vec3<f32>, fog_far: f32,
    screen: vec2<f32>, mode: f32, srgb: f32,
    light_dir: vec3<f32>, shadow_radius: f32,
    light_color: vec3<f32>, shadow_res: f32,
    ambient_sky: vec3<f32>, shadow_pcf: f32,
    ambient_ground: vec3<f32>, exposure: f32,
    shadow_center: vec3<f32>, shadow_strength: f32,
    cascade_params: vec4<f32>,
    cascade_bounds: vec4<f32>,
    cascade_mvp: array<mat4x4<f32>, 4>,
    point_pos: array<vec4<f32>, 4>,
    point_color: array<vec4<f32>, 4>,
    spot_pos: vec4<f32>,
    spot_dir: vec4<f32>,
    spot_color: vec4<f32>,
    time: f32, pad_t: vec3<f32>,
    local_mvp: array<mat4x4<f32>, 7>,
    local_params: vec4<f32>,
    // floating origin: vertex dunia dikurangi origin
    // (snap 256 m dekat kamera) sebelum MVP; cam_pos/
    // shadow/point/spot/cascade semua relatif origin.
    // Save/sim tetap koordinat dunia penuh.
    origin: vec3<f32>, origin_pad: f32,
}
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;
@group(0) @binding(3) var shadow_tex: texture_depth_2d;
@group(0) @binding(4) var local_shadow_tex: texture_depth_2d;
struct Vs {
    @builtin(position) p: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) col: vec4<f32>,
    @location(2) fog_f: f32,
    @location(3) world: vec3<f32>,
    @location(4) normal: vec4<f32>,
}
// Greedy meshing: normal.w >= 16 mengemas
// 16 + flag_material*128 + sel_atlas; uv dalam satuan
// tile diulang per meter (fract) ke sel itu. Baris atlas
// diturunkan dari dimensi tekstur (publik 11, pribadi 12),
// kolom tetap 8 (atlas.rs ATLAS_COLS).
fn mat_flag(flag: f32) -> f32 {
    if (flag > 15.5) { return floor((flag - 16.0) / 128.0); }
    return flag;
}
fn greedy_uv(uv: vec2<f32>, flag: f32) -> vec2<f32> {
    if (flag < 15.5) { return uv; }
    let t = flag - 16.0;
    let cell = t - floor(t / 128.0) * 128.0;
    let cx = cell - floor(cell / 8.0) * 8.0;
    let cy = floor(cell / 8.0);
    let rows = __ATLAS_ROWS__.0;
    var f = fract(uv);
    // tepi luar persegi (uv bulat > 0) = ujung sel, bukan awal
    f = select(f, vec2<f32>(1.0),
               vec2<bool>(uv.x > 0.0 && f.x == 0.0,
                          uv.y > 0.0 && f.y == 0.0));
    // inset setengah texel sel 32 (aman juga di 16: seperempat
    // texel, nearest tetap texel tepi yang benar)
    let local = mix(vec2<f32>(0.015625),
                    vec2<f32>(0.984375), f);
    return vec2<f32>((cx + local.x) / 8.0,
                     (cy + local.y) / rows);
}
@vertex fn vs(@location(0) pos: vec3<f32>,
              @location(1) uv: vec2<f32>,
              @location(2) col: vec4<f32>,
              @location(3) normal: vec4<f32>) -> Vs {
    var o: Vs;
    o.uv = uv; o.col = col; o.fog_f = 0.0;
    o.world = pos - u.origin; o.normal = normal;
    // daun/semak/bunga (flag 5) bergoyang angin; fase dari
    // posisi dunia supaya kanopi bergerak bersama, amplitudo
    // kecil agar siluet pixel tetap terbaca. Pass shadow
    // memakai waktu yang sama: shadow ikut bergoyang.
    var wpos = pos - u.origin;
    let mflag = mat_flag(normal.w);
    var veg_collapse = false;
    if (u.mode > 0.5 && mflag > 7.5 && mflag < 8.5) {
        // scatter: alpha = hash tanaman*0,5 + bit bidang.
        // Tanaman gugur LOD di-collapse jadi titik degenerat
        // di vertex shader: nol raster/overdraw (dither
        // piksel lama tetap meraster semua quad). Keep =
        // scatter_lod_keep: dekat penuh patokan, jauh turun.
        let d = distance(pos - u.origin, u.cam_pos);
        var keep = 1.0;
        if (d > 7.0) {
            keep = 7.0 / d;
            if (d > 38.0) {
                keep *= clamp((52.0 - d) / 14.0, 0.0, 1.0);
            }
        }
        let plant = fract(col.a * 2.0);
        if (plant >= keep) { veg_collapse = true; }
        // bidang cross yang nyaris edge-on (>14 m) tidak
        // menyumbang piksel: collapse bidang itu saja,
        // bidang menghadap kamera tetap (card tunggal jauh)
        if (d > 14.0) {
            let view = normalize(u.cam_pos - (pos - u.origin));
            let plane_n = select(vec3<f32>(0.0, 0.0, 1.0),
                                 vec3<f32>(1.0, 0.0, 0.0),
                                 col.a >= 0.5);
            if (abs(dot(view, plane_n)) < 0.30) {
                veg_collapse = true;
            }
        }
    }
    if (u.mode > 0.5 && ((mflag > 4.5 && mflag < 5.5)
        || (mflag > 7.5 && mflag < 8.5))) {
        // wind vertex murah berakar: bobot kuadrat fraksi
        // tinggi dalam sel atlas (akar uv bawah = 0 diam,
        // ujung = 1); fase posisi dunia, tanpa tekstur noise
        let rows = __ATLAS_ROWS__.0;
        let hfrac = clamp(1.0 - fract(uv.y * rows), 0.0, 1.0);
        let wgt = hfrac * hfrac;
        let ph = u.time * 1.7 + pos.x * 0.35 + pos.z * 0.27;
        let amp = select(0.020, 0.030, mflag < 5.5);
        wpos.x += sin(ph) * amp * wgt;
        wpos.z += cos(ph * 0.83) * amp * 0.67 * wgt;
        o.world = wpos;
    }
    if (u.mode < 0.5) {
        o.p = vec4<f32>(pos.x * 2.0 / u.screen.x - 1.0,
                        1.0 - pos.y * 2.0 / u.screen.y, 0.0, 1.0);
    } else {
        o.p = u.mvp * vec4<f32>(wpos, 1.0);
        if (veg_collapse) {
            o.p = vec4<f32>(2.0, 2.0, 2.0, 1.0);
        }
        let d = distance(wpos, u.cam_pos);
        let span = max(u.fog_far - u.fog_near, 0.0001);
        o.fog_f = clamp((d - u.fog_near) / span, 0.0, 1.0);
    }
    return o;
}
// Instancing kubus dinamis: template kubus unit (pos
// -0,5..0,5, uv sudut, arsiran sisi di col, normal sisi)
// + instance 64 B. Visual persis bx() lama.
@vertex fn vs_inst(@location(0) pos: vec3<f32>,
              @location(1) uv: vec2<f32>,
              @location(2) col: vec4<f32>,
              @location(3) normal: vec4<f32>,
              @location(4) i_center: vec4<f32>,
              @location(5) i_scale: vec4<f32>,
              @location(6) i_uv: vec4<f32>,
              @location(7) i_col: vec4<f32>) -> Vs {
    var o: Vs;
    let wpos0 = i_center.xyz + pos * i_scale.xyz - u.origin;
    o.uv = vec2<f32>(mix(i_uv.x, i_uv.z, uv.x),
                     mix(i_uv.y, i_uv.w, uv.y));
    o.col = col * i_col;
    o.fog_f = 0.0;
    o.world = wpos0;
    o.normal = vec4<f32>(normal.xyz, i_center.w);
    var wpos = wpos0;
    if (u.mode > 0.5 && mat_flag(i_center.w) > 4.5
        && mat_flag(i_center.w) < 5.5) {
        // berakar: pos.y lokal -0,5..0,5 -> bobot kuadrat
        let hfrac = clamp(pos.y + 0.5, 0.0, 1.0);
        let wgt = hfrac * hfrac;
        let ph = u.time * 1.7 + (wpos0.x + u.origin.x) * 0.35
            + (wpos0.z + u.origin.z) * 0.27;
        wpos.x += sin(ph) * 0.030 * wgt;
        wpos.z += cos(ph * 0.83) * 0.020 * wgt;
        o.world = wpos;
    }
    o.p = u.mvp * vec4<f32>(wpos, 1.0);
    let d = distance(wpos, u.cam_pos);
    let span = max(u.fog_far - u.fog_near, 0.0001);
    o.fog_f = clamp((d - u.fog_near) / span, 0.0, 1.0);
    return o;
}
// Cascaded shadow map adaptasi Bevy: cascade dipilih dari
// jarak kamera, blend di zona overlap, bias normal =
// 1.8 x texel cascade + bias depth 0.02 m sepanjang arah
// cahaya (default Bevy directional). PCF manual
// textureLoad berbobot Gaussian (tanpa comparison sampler:
// aman GLES/API24). Atlas: cascade berjajar horizontal.
// Return -1 bila di luar volume cascade (coba cascade
// lebih besar), selain itu visibilitas 0..1.
fn sample_cascade(idx: i32, world: vec3<f32>, n: vec3<f32>,
                  ldir: vec3<f32>) -> f32 {
    let count = max(i32(u.cascade_params.x), 1);
    let radius = u.cascade_bounds[idx];
    let texel_m = 2.0 * radius / max(u.shadow_res, 1.0);
    let offset = n * (u.cascade_params.w * texel_m)
        + ldir * u.cascade_params.z;
    let clip = u.cascade_mvp[idx]
        * vec4<f32>(world + offset, 1.0);
    if (clip.w <= 0.0) { return -1.0; }
    let ndc = clip.xyz / clip.w;
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5,
                       0.5 - ndc.y * 0.5);
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0
        || uv.y > 1.0 || ndc.z < 0.0 || ndc.z > 1.0) {
        return -1.0;
    }
    let dims = vec2<f32>(textureDimensions(shadow_tex));
    let tile = u.shadow_res;
    // Tap PCF hemat (bukti HP GPU-bound): Rendah 4 tap
    // 2x2, Sedang 4 tap diagonal lebar (jejak ~3 texel,
    // bukan 3x3=9), Tinggi 8 tap (jejak ~4 texel, bukan
    // 4x4=16). Zona overlap cascade tetap blend dua
    // cascade, jadi tap/piksel terburuk 8/8/16.
    let pcf = clamp(u.shadow_pcf, 1.0, 4.0);
    let spread = select(0.5, 0.75, pcf > 2.5);
    var offs = array<vec2<f32>, 8>(
        vec2<f32>(-spread, -spread),
        vec2<f32>(spread, -spread),
        vec2<f32>(-spread, spread),
        vec2<f32>(spread, spread),
        vec2<f32>(-1.5, 0.0), vec2<f32>(1.5, 0.0),
        vec2<f32>(0.0, -1.5), vec2<f32>(0.0, 1.5));
    let taps = select(4, 8, pcf > 3.5);
    var lit = 0.0;
    var wsum = 0.0;
    for (var i = 0; i < 8; i++) {
        if (i >= taps) { break; }
        let o = offs[i];
        let local = clamp(floor(uv * tile + o),
                          vec2<f32>(0.0),
                          vec2<f32>(tile - 1.0));
        let c = vec2<i32>(vec2<f32>(
            f32(idx) * tile, 0.0) + local);
        let cc = clamp(c, vec2<i32>(0),
                       vec2<i32>(dims) - vec2<i32>(1));
        let d = textureLoad(shadow_tex, cc, 0);
        let w = 1.0 / (1.0 + dot(o, o));
        lit += w * select(0.0, 1.0, ndc.z - 0.0002 <= d);
        wsum += w;
    }
    _ = count;
    return lit / max(wsum, 0.001);
}
fn shadow_visibility(world: vec3<f32>, n: vec3<f32>,
                     ldir: vec3<f32>) -> f32 {
    if (u.shadow_strength < 0.05 || u.shadow_radius < 0.5
        || u.shadow_res < 128.0) {
        return 1.0;
    }
    // satu metrik: jarak ke pusat cascade (volume + fade
    // memakai metrik yang sama, bukan jarak kamera)
    let dist_c = distance(world.xz, u.shadow_center.xz);
    if (dist_c > u.shadow_radius) { return 1.0; }
    let count = clamp(i32(u.cascade_params.x), 1, 4);
    let dist_cam = dist_c;
    var idx = count;
    for (var i = 0; i < 4; i++) {
        if (i >= count) { break; }
        if (dist_cam < u.cascade_bounds[i]) { idx = i; break; }
    }
    if (idx >= count) { return 1.0; }
    var vis = sample_cascade(idx, world, n, ldir);
    // di luar volume cascade ini: naik ke cascade besar
    var j = idx;
    while (vis < 0.0 && j + 1 < count) {
        j += 1;
        vis = sample_cascade(j, world, n, ldir);
    }
    if (vis < 0.0) { return 1.0; }
    // blend overlap dengan cascade berikutnya (Bevy)
    if (j == idx && idx + 1 < count) {
        let far_b = u.cascade_bounds[idx];
        let near_b = far_b * (1.0 - u.cascade_params.y);
        if (dist_cam >= near_b) {
            let nv = sample_cascade(idx + 1, world, n, ldir);
            if (nv >= 0.0) {
                vis = mix(vis, nv,
                    clamp((dist_cam - near_b)
                          / max(far_b - near_b, 0.001),
                          0.0, 1.0));
            }
        }
    }
    let fade = 1.0 - smoothstep(u.shadow_radius * 0.82,
                                u.shadow_radius, dist_c);
    return 1.0 - u.shadow_strength * fade * (1.0 - vis);
}

fn local_visibility(idx: i32, world: vec3<f32>, n: vec3<f32>,
                    to_light: vec3<f32>, xoff: f32, res: f32) -> f32 {
    if (res < 32.0) { return 1.0; }
    let offset = n * 0.035 + normalize(to_light + vec3<f32>(0.0, 0.0001, 0.0)) * 0.02;
    let clip = u.local_mvp[idx] * vec4<f32>(world + offset, 1.0);
    if (clip.w <= 0.0) { return 1.0; }
    let ndc = clip.xyz / clip.w;
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0
        || ndc.z < 0.0 || ndc.z > 1.0) { return 1.0; }
    var lit = 0.0;
    for (var i = 0; i < 4; i++) {
        let o = vec2<f32>(select(-0.75, 0.75, i % 2 == 1),
                          select(-0.75, 0.75, i >= 2));
        let local = clamp(floor(uv * res) + o, vec2<f32>(0.0),
                          vec2<f32>(res - 1.0));
        let d = textureLoad(local_shadow_tex,
            vec2<i32>(vec2<f32>(xoff, 0.0) + local), 0);
        lit += select(0.0, 1.0, ndc.z - 0.0015 <= d);
    }
    return 0.18 + 0.82 * (lit * 0.25);
}
// Atenuasi linear mulus (perintah user): 1 di sumber,
// turun linear ke 0 di range, ujung dihaluskan smoothstep
// tipis supaya tidak ada tepi keras/banding/petak.
fn range_attenuation(d2: f32, range: f32) -> f32 {
    if (range <= 0.1) { return 0.0; }
    let d = sqrt(max(d2, 0.0));
    let lin = clamp(1.0 - d / range, 0.0, 1.0);
    return lin * lin * (3.0 - 2.0 * lin);
}
@fragment fn fs(v: Vs) -> @location(0) vec4<f32> {
    // LOD scatter (flag 8) sudah collapse per tanaman di
    // vertex shader; fragment tinggal alpha-test tekstur
    // (tanpa sorting, depth write nyala seperti opak).
    // Halo pijar (flag 9): billboard radial additive,
    // uv 0..1 quad, tanpa sample tekstur (murah, tidak
    // ikut atlas 16/32). Warna vertex = intensitas HDR
    // premultiplied; pipeline blend One/One, depth-test
    // nyala + depth-write mati, jadi dinding menghalangi
    // inti halo tapi tepinya tetap tumpah di siluet.
    // Fog memudarkan halo jauh seperti sumbernya.
    if (u.mode > 0.5 && mat_flag(v.normal.w) > 8.5) {
        let d = length(v.uv - vec2<f32>(0.5)) * 2.0;
        let fall = pow(clamp(1.0 - d, 0.0, 1.0), 1.6) * 0.72
            + pow(clamp(1.0 - d * 2.3, 0.0, 1.0), 2.0) * 0.90;
        var rgb = v.col.rgb * (fall * v.col.a)
            * (1.0 - v.fog_f * v.fog_f);
        if (u.srgb > 0.5) {
            rgb = pow(clamp(rgb, vec3<f32>(0.0),
                            vec3<f32>(1.0)),
                      vec3<f32>(2.2));
        }
        return vec4<f32>(rgb, 0.0);
    }
    var c = textureSample(tex, samp,
        greedy_uv(v.uv, v.normal.w));
    if (u.mode > 0.5 && mat_flag(v.normal.w) > 7.5
        && mat_flag(v.normal.w) < 8.5) {
        // alpha vertex = hash tanaman, bukan alpha tekstur
        c = vec4<f32>(c.rgb * v.col.rgb, c.a);
    } else {
        c = c * v.col;
    }
    if (u.mode > 0.5) {
        let flag = mat_flag(v.normal.w);
        // flag 0 = FX alpha lembut (pool radial linear,
        // bayangan kontak): jangan discard, alpha rendah
        // memang gradasi mulus ke tepi.
        if (flag > 0.5 && c.a < 0.45) { discard; }
        var rgb = c.rgb;
        if (flag > 0.5) {
            var n = v.normal.xyz;
            if (dot(n, n) < 0.01) { n = vec3<f32>(0.0, 1.0, 0.0); }
            n = normalize(n);
            // air (flag 4): normal diganggu gelombang waktu
            // supaya kilau specular bergerak (fancier water
            // padanan orisinal, tanpa tekstur tambahan)
            if (flag > 3.5 && flag < 4.5 && u.shadow_pcf > 2.5) {
                n = normalize(n + vec3<f32>(
                    sin((v.world.x + u.origin.x) * 2.1 + u.time * 1.3) * 0.08,
                    0.0,
                    cos((v.world.z + u.origin.z) * 1.7 - u.time * 1.1) * 0.08));
            }
            let hemi = mix(u.ambient_ground, u.ambient_sky,
                           n.y * 0.5 + 0.5);
            let ldir = normalize(u.light_dir
                + vec3<f32>(0.0, 0.0001, 0.0));
            // wrap diffuse: terminator bergradasi, dinding
            // samping tidak flat ambient saja (bukti screenshot
            // malam cahaya flat); menghadap cahaya tetap 1.
            let wrap = clamp((dot(n, ldir) + 0.30) / 1.30,
                             0.0, 1.0);
            let ndl = wrap * (0.65 + 0.35 * wrap);
            // permukaan membelakangi cahaya tidak membayar PCF
            // (specular flag tetap butuh visibilitas)
            let spec_flag = (flag > 1.5 && flag < 2.5)
                || (flag > 3.5 && flag < 4.5);
            var vis = 1.0;
            if (ndl > 0.0 || spec_flag) {
                // fade terminator: skip PCF permukaan gelap
                // tanpa garis lompatan visibilitas
                let raw = shadow_visibility(v.world, n, ldir);
                vis = mix(1.0, raw,
                    select(smoothstep(0.0, 0.08, ndl), 1.0,
                           spec_flag));
            }
            var light = hemi + u.light_color * (ndl * vis);
            // PointLight x4 (obor/lentera/lampu): atenuasi
            // fisik + diffuse normal, wrap kecil supaya
            // sisi belakang tidak hitam pekat.
            for (var i = 0; i < 4; i++) {
                let pp = u.point_pos[i];
                if (pp.w > 0.1) {
                    let pd = pp.xyz - v.world;
                    let d2 = dot(pd, pd);
                    // di luar range: nol persis, lewati
                    // atenuasi + normalisasi per piksel
                    if (d2 >= pp.w * pp.w) { continue; }
                    let dist = sqrt(d2);
                    let att = range_attenuation(d2, pp.w);
                    let pdl = max(dot(n, pd
                        / max(dist, 0.001)), 0.0);
                    var pvis = 1.0;
                    if (i == 0 && u.local_params.w > 0.5) {
                        let rel = v.world - pp.xyz;
                        let ar = abs(rel);
                        var face = 0;
                        if (ar.x >= ar.y && ar.x >= ar.z) {
                            face = select(1, 0, rel.x > 0.0);
                        } else if (ar.y >= ar.z) {
                            face = select(3, 2, rel.y > 0.0);
                        } else {
                            face = select(5, 4, rel.z > 0.0);
                        }
                        pvis = local_visibility(1 + face, v.world, n,
                            pd, 256.0 + f32(face) * 128.0,
                            u.local_params.y);
                    }
                    light += u.point_color[i].rgb
                        * (u.point_color[i].w * att * pvis
                           * (0.12 + 0.88 * pdl * pdl));
                }
            }
            // SpotLight sorot obor: kerucut inner/outer.
            if (u.spot_pos.w > 0.1) {
                let pd = u.spot_pos.xyz - v.world;
                let d2 = dot(pd, pd);
                let dist = sqrt(d2);
                let att = select(0.0,
                    range_attenuation(d2, u.spot_pos.w),
                    d2 < u.spot_pos.w * u.spot_pos.w);
                let cos_a = dot(-pd / max(dist, 0.001),
                                normalize(u.spot_dir.xyz));
                let cone = smoothstep(u.spot_dir.w,
                                      u.spot_color.w, cos_a);
                let pdl = max(dot(n, pd / max(dist, 0.001)),
                              0.0);
                var svis = 1.0;
                if (u.local_params.z > 0.5 && cone > 0.0) {
                    svis = local_visibility(0, v.world, n, pd, 0.0,
                                            u.local_params.x);
                }
                light += u.spot_color.rgb
                    * (att * cone * svis * (0.10 + 0.90 * pdl * pdl));
            }
            rgb = c.rgb * light;
            // jendela/lampu (flag 6): emissive naik saat
            // ambient gelap (malam), hampir mati siang hari
            if (flag > 5.5 && flag < 6.5) {
                let amb_lum = dot(hemi,
                    vec3<f32>(0.299, 0.587, 0.114));
                // pad_t.z = skala emissive kategori Cahaya
                // (0 = belum diset = penuh)
                let ek = select(1.0, u.pad_t.z, u.pad_t.z > 0.01);
                // inti pijar hangat HDR (cermin
                // lighting::emissive_core): masker luminans
                // kaca terang, kusen gelap tidak menyala;
                // kaca biru 16px pun jadi hangat >1 malam.
                let es = ek * max(
                    clamp((0.35 - amb_lum) * 3.0, 0.0, 0.9),
                    u.pad_t.x * 0.8);
                let lum = dot(c.rgb,
                    vec3<f32>(0.299, 0.587, 0.114));
                let mk = clamp((lum - 0.28) / 0.34, 0.0, 1.0);
                let mask = mk * mk * (3.0 - 2.0 * mk);
                rgb += vec3<f32>(1.45, 0.88, 0.40)
                    * (es * mask * 1.70);
            }
            // specular hemat: hanya flag 2 (air/metal/gem)
            if (spec_flag) {
                let view = normalize(u.cam_pos - v.world);
                let halfv = normalize(ldir + view);
                let spec = pow(max(dot(n, halfv), 0.0), 42.0);
                rgb += u.light_color * (spec * vis * 0.50);
            }
        }
        // Exposure EV100 + tonemapping ACES ringan dicampur
        // 35%: highlight tidak meledak, palet pixel dan
        // nearest-neighbor tetap terbaca (bukan HDR penuh).
        let expo = select(1.0, u.exposure, u.exposure > 0.01);
        let hdr = rgb * expo;
        let aces = clamp(hdr * (2.51 * hdr + 0.03)
            / (hdr * (2.43 * hdr + 0.59) + 0.14),
            vec3<f32>(0.0), vec3<f32>(1.0));
        let over = max(hdr - vec3<f32>(1.0), vec3<f32>(0.0));
        let bloom = dot(over, vec3<f32>(0.299, 0.587, 0.114)) * 0.18;
        rgb = mix(clamp(hdr, vec3<f32>(0.0), vec3<f32>(1.0)),
                  aces, 0.35) + vec3<f32>(bloom);
        let lum = dot(rgb, vec3<f32>(0.299, 0.587, 0.114));
        let sh_w = (1.0 - smoothstep(0.0, 0.42, lum)) * 0.075;
        let hi_w = smoothstep(0.58, 1.0, lum) * 0.06;
        rgb = mix(rgb, rgb * vec3<f32>(0.88, 0.93, 1.12), sh_w);
        rgb = mix(rgb, rgb * vec3<f32>(1.07, 1.03, 0.95), hi_w);
        let fog_k = clamp(mix(v.fog_f * 0.18, v.fog_f * v.fog_f, v.fog_f), 0.0, 1.0);
        rgb = mix(rgb, u.fog_color, fog_k);
        let sc = v.p.xy / max(u.screen * max(u.pad_t.y, 0.25),
                              vec2<f32>(1.0)) - vec2<f32>(0.5);
        let vig = 1.0 - smoothstep(0.30, 0.85, dot(sc, sc) * 2.35) * 0.22;
        c = vec4<f32>(rgb * vig, c.a);
    }
    if (u.srgb > 0.5) {
        c = vec4<f32>(pow(clamp(c.rgb, vec3<f32>(0.0), vec3<f32>(1.0)),
                           vec3<f32>(2.2)), c.a);
    }
    return c;
}
// Pass shadow: hanya kedalaman. Flag 0 (FX/glow) dan 3
// (air/skirt) tidak cast; flag 4 air specular; alpha-test daun/pagar tetap
// berbentuk, bukan kotak penuh.
@fragment fn fs_shadow(v: Vs) {
    let flag = mat_flag(v.normal.w);
    if (flag < 0.5 || (flag > 2.5 && flag < 4.5) || flag > 7.5) { discard; }
    // alpha-test hanya daun/semak (5) + awning (7);
    // caster opak tidak membayar sample tekstur.
    // Jalur utama caster opak memakai pipeline tanpa
    // fragment sama sekali (early-depth tile GPU).
    if ((flag > 4.5 && flag < 5.5) || (flag > 6.5 && flag < 7.5)) {
        let c = textureSample(tex, samp,
            greedy_uv(v.uv, v.normal.w)) * v.col;
        if (c.a < 0.45) { discard; }
    }
}
// Blit upscale render-scale: segitiga layar penuh,
// nearest (pixel tegas). u.srgb: target sRGB meng-encode
// ulang, jadi keluarkan akar gamma supaya warna akhir
// sama dengan jalur langsung.
struct BlitVs {
    @builtin(position) p: vec4<f32>,
    @location(0) uv: vec2<f32>,
}
@vertex fn vs_blit(@builtin(vertex_index) i: u32) -> BlitVs {
    var o: BlitVs;
    let x = f32(i32(i & 1u) * 4 - 1);
    let y = f32(i32(i >> 1u) * 4 - 1);
    o.p = vec4<f32>(x, y, 0.0, 1.0);
    o.uv = vec2<f32>((x + 1.0) * 0.5, 1.0 - (y + 1.0) * 0.5);
    return o;
}
@vertex fn vs_clear(@builtin(vertex_index) i: u32) -> BlitVs {
    var o: BlitVs;
    let x = f32(i32(i & 1u) * 4 - 1);
    let y = f32(i32(i >> 1u) * 4 - 1);
    o.p = vec4<f32>(x, y, 1.0, 1.0);
    o.uv = vec2<f32>(0.0);
    return o;
}
@fragment fn fs_blit(v: BlitVs) -> @location(0) vec4<f32> {
    var c = textureSample(tex, samp, v.uv);
    if (u.srgb > 0.5) {
        c = vec4<f32>(pow(clamp(c.rgb, vec3<f32>(0.0),
            vec3<f32>(1.0)), vec3<f32>(1.0 / 2.2)), c.a);
    }
    return c;
}
"#;
/// WGSL final: baris atlas konstan compile-time (publik 11,
/// pribadi 12) menggantikan textureDimensions(tex) per
/// vertex vegetasi/greedy di GPU kentang.
pub(crate) fn shader_source() -> String {
    SHADER.replace("__ATLAS_ROWS__",
        &crate::atlas::ATLAS_ROWS.to_string())
}
// Visibility per binding = satu sumber kebenaran layout +
// tes naga. Binding 1 tetap VERTEX|FRAGMENT (aman bila
// wind vegetasi kembali membaca tekstur di vertex) di layout
// utama DAN shadow (pipeline shadow memakai vs yang sama);
// FRAGMENT saja = validation error create_render_pipeline
// di HP (log 2026-12-19).
pub(crate) const BINDING_VIS: [wgpu::ShaderStages; 5] = [
    wgpu::ShaderStages::VERTEX.union(wgpu::ShaderStages::FRAGMENT),
    wgpu::ShaderStages::VERTEX.union(wgpu::ShaderStages::FRAGMENT),
    wgpu::ShaderStages::FRAGMENT,
    wgpu::ShaderStages::FRAGMENT,
    wgpu::ShaderStages::FRAGMENT,
];
// Layout shadow hanya binding 0..2 (3/4 sedang ditulis).
pub(crate) const BINDING_VIS_SHADOW: [wgpu::ShaderStages; 3] = [
    BINDING_VIS[0], BINDING_VIS[1], BINDING_VIS[2],
];
const UNIFORM_SIZE: usize = 1168;
// Offset member struct U dalam indeks f32 (layout uniform
// WGSL: vec3/mat align 16 B, jadi pad_t sesudah time TIDAK
// rapat: time 164, pad_t 168, local_mvp 172, local_params
// 284, origin 288). Dites persis lawan offset Naga semua
// member; penulisan vals wajib lewat tabel ini.
const U_OFFSETS: &[(&str, usize)] = &[
    ("mvp", 0), ("cam_pos", 16), ("fog_near", 19),
    ("fog_color", 20), ("fog_far", 23), ("screen", 24),
    ("mode", 26), ("srgb", 27), ("light_dir", 28),
    ("shadow_radius", 31), ("light_color", 32),
    ("shadow_res", 35), ("ambient_sky", 36),
    ("shadow_pcf", 39), ("ambient_ground", 40),
    ("exposure", 43), ("shadow_center", 44),
    ("shadow_strength", 47), ("cascade_params", 48),
    ("cascade_bounds", 52), ("cascade_mvp", 56),
    ("point_pos", 120), ("point_color", 136),
    ("spot_pos", 152), ("spot_dir", 156),
    ("spot_color", 160), ("time", 164), ("pad_t", 168),
    ("local_mvp", 172), ("local_params", 284),
    ("origin", 288), ("origin_pad", 291),
];
const UNIFORM_STRIDE: usize = 1280;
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
                   sampler: &wgpu::Sampler,
                   shadow_view: &wgpu::TextureView,
                   local_view: &wgpu::TextureView) -> wgpu::BindGroup {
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
            wgpu::BindGroupEntry { binding: 3, resource:
                wgpu::BindingResource::TextureView(shadow_view) },
            wgpu::BindGroupEntry { binding: 4, resource:
                wgpu::BindingResource::TextureView(local_view) },
        ]})
}

// Bind group pass shadow: TANPA binding 3 (shadow_tex),
// karena tekstur yang sama sedang ditulis sebagai depth
// attachment; mengikatnya juga sebagai sampled adalah
// konflik usage wgpu/Vulkan (validation error).
fn make_bind_group_shadow(device: &wgpu::Device,
                   layout: &wgpu::BindGroupLayout,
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
    // Partisi indeks mesh 3D per kelas caster x kuadran
    // XZ bounds: rentang 0..4 opak, 4..8 alpha-test,
    // sisanya non-cast (FX/air). Pass utama menggambar
    // utuh sekali; shadow menggambar rentang yang
    // kuadrannya masuk volume cascade saja, jadi chunk
    // 32 m yang cuma menyentuh tepi cascade tidak
    // membayar vertex seluruh chunk.
    // per tier LOD (0 base, 1 detail dekat, 2 sederhana
    // jauh) x 8 rentang caster di atas
    shadow_ranges: [(u32, u32); 32],
    shadow_bounds: [(Vec3, Vec3); 32],
    // ekor non-cast per tier LOD x kuadran (tier 3 =
    // scatter flag-8, digerbang jarak kamera 52 m)
    tails: [(u32, u32); 16],
    tail_bounds: [(Vec3, Vec3); 16],
    cam_pos: Vec3,
    lod_far: bool,
    // instancing kubus: (awal, jumlah) di buffer instance
    // dinamis + fase pass utama (0 opak, 1 alpha/FX)
    inst: Option<(u32, u32, u8)>,
    cast: bool, // masuk shadow pass
    additive: bool, // halo: pipeline additive fase 1
    cast_only: bool, // tidak ke pass utama
    // rentang opak backface-cull (chunk/interior saja;
    // winding keluar konsisten, bidang dua sisi sudah
    // dipasangkan/dibalik di builder)
    cull_back: bool,
    bounds: (Vec3, Vec3), // AABB caster (lo, hi)
}
struct GpuMesh {
    vertex: wgpu::Buffer, index: wgpu::Buffer, index_n: u32,
    shadow_ranges: [(u32, u32); 32],
    shadow_bounds: [(Vec3, Vec3); 32],
    tails: [(u32, u32); 16],
    tail_bounds: [(Vec3, Vec3); 16],
    last_frame: u64, bytes: usize,
}
// Kelas caster satu segitiga dari flag material vertex
// pertama (quad builder: semua vertex se-flag).
// 0 opak cast (1/2/6), 1 alpha cast (5 daun, 7 awning),
// 2 non-cast (0 FX, 3, 4 air).
fn caster_class(flag: f32) -> usize {
    // greedy: 16 + flag_material*128 + sel (render3d quad_tiled)
    let flag = if flag > 15.5 { ((flag - 16.0) / 128.0).floor() }
               else { flag };
    if (flag > 0.5 && flag < 2.5)
        || (flag > 5.5 && flag < 6.5) { 0 }
    else if (flag > 4.5 && flag < 5.5) || (flag > 6.5 && flag < 7.5) { 1 }
    else { 2 }
}
/// Tulis indeks mesh terpartisi (kelas caster x kuadran
/// XZ terhadap tengah `bounds`) ke `out` (offset vertex
/// `base`); non-cast di ekor. Return 8 rentang absolut
/// di `out`: 0..4 opak, 4..8 alpha-test. Urutan dalam
/// rentang dipertahankan.
/// Kuadran scatter masih punya piksel tampil? Jarak
/// titik terdekat AABB kuadran ke kamera <= 52 m
/// (scatter_lod_keep = 0 sesudahnya). AABB kosong = tidak.
pub(crate) fn scatter_quad_visible(b: (Vec3, Vec3),
                                   cam: Vec3) -> bool {
    if b.0.x > b.1.x { return false; }
    let dx = (b.0.x - cam.x).max(cam.x - b.1.x).max(0.0);
    let dz = (b.0.z - cam.z).max(cam.z - b.1.z).max(0.0);
    dx.hypot(dz) <= 52.0
}
fn partition_indices(mesh: &Mesh, base: u32, bounds: (Vec3, Vec3),
                     out: &mut Vec<u32>)
    -> ([(u32, u32); 32], [(Vec3, Vec3); 32],
        [(u32, u32); 16], [(Vec3, Vec3); 16]) {
    let mid_x = (bounds.0.x + bounds.1.x) * 0.5;
    let mid_z = (bounds.0.z + bounds.1.z) * 0.5;
    // bucket per tier: 0..8 caster, 8..12 ekor non-cast
    // per kuadran (scatter tier 3 digerbang per kuadran)
    let bucket = |ti: usize, tri: &[u16]| -> usize {
        let tier = mesh.tri_tier.get(ti).copied()
            .unwrap_or(0).min(3) as usize;
        let f = mesh.vertices.get(tri[0] as usize)
            .map_or(0.0, |v| v.normal.w);
        let class = caster_class(f);
        let (mut cx, mut cz) = (0.0f32, 0.0f32);
        for &i in tri {
            if let Some(v) = mesh.vertices.get(i as usize) {
                cx += v.position.x; cz += v.position.z;
            }
        }
        let q = (cx / 3.0 >= mid_x) as usize
            + 2 * (cz / 3.0 >= mid_z) as usize;
        if class == 2 { tier * 12 + 8 + q }
        else { tier * 12 + class * 4 + q }
    };
    let mut counts = [0u32; 48];
    let mut rb = [(vec3(f32::MAX, f32::MAX, f32::MAX),
                   vec3(f32::MIN, f32::MIN, f32::MIN)); 32];
    let mut tb = [(vec3(f32::MAX, f32::MAX, f32::MAX),
                   vec3(f32::MIN, f32::MIN, f32::MIN)); 16];
    for (ti, tri) in mesh.indices.chunks_exact(3).enumerate() {
        let k = bucket(ti, tri);
        counts[k] += 3;
        let slot = if k % 12 < 8 { Some((k / 12) * 8 + k % 12) }
            else { None };
        for &i in tri {
            if let Some(v) = mesh.vertices.get(i as usize) {
                let q = v.position;
                let b = match slot {
                    Some(r) => &mut rb[r],
                    None => &mut tb[(k / 12) * 4 + k % 12 - 8],
                };
                b.0 = vec3(b.0.x.min(q.x), b.0.y.min(q.y),
                           b.0.z.min(q.z));
                b.1 = vec3(b.1.x.max(q.x), b.1.y.max(q.y),
                           b.1.z.max(q.z));
            }
        }
    }
    let start = out.len() as u32;
    out.resize(out.len() + mesh.indices.len(), 0);
    let mut cur = [0u32; 48];
    let mut acc = start;
    for k in 0..48 { cur[k] = acc; acc += counts[k]; }
    let mut ranges = [(0u32, 0u32); 32];
    let mut tails = [(0u32, 0u32); 16];
    for t in 0..4 {
        for k in 0..8 {
            ranges[t * 8 + k] = (cur[t * 12 + k],
                                 cur[t * 12 + k] + counts[t * 12 + k]);
        }
        for q in 0..4 {
            tails[t * 4 + q] = (cur[t * 12 + 8 + q],
                cur[t * 12 + 8 + q] + counts[t * 12 + 8 + q]);
        }
    }
    for (ti, tri) in mesh.indices.chunks_exact(3).enumerate() {
        let k = bucket(ti, tri);
        for &i in tri {
            out[cur[k] as usize] = i as u32 + base;
            cur[k] += 1;
        }
    }
    let rem = mesh.indices.len() % 3;
    if rem > 0 {
        let tail = &mesh.indices[mesh.indices.len() - rem..];
        for (j, &i) in tail.iter().enumerate() {
            out[(start as usize) + mesh.indices.len() - rem + j] =
                i as u32 + base;
        }
    }
    (ranges, rb, tails, tb)
}
/// Caster terlihat volume cascade? Kotak ortho setengah
/// sisi `radius` di bidang cahaya (right/up) sekitar
/// `center`, kedalaman eye center+ldir*(radius+35) far
/// radius*2+80 (sama cascade_mvp). AABB diproyeksikan
/// eksak-konservatif, bukan bola radius diagonal chunk
/// (23 m) yang meloloskan hampir semua chunk ke semua
/// cascade. Margin 1 m untuk snap texel + PCF.
pub(crate) fn cascade_caster_visible(lo: Vec3, hi: Vec3,
    center: Vec3, ldir: Vec3, radius: f32) -> bool {
    let ldir = ldir.normalize_or_zero();
    if ldir.length_squared() < 0.5 || !(radius > 0.5) {
        return true;
    }
    let up_hint = if ldir.y.abs() > 0.92 { vec3(0.0, 0.0, 1.0) }
                  else { Vec3::Y };
    let right = ldir.cross(up_hint).normalize_or_zero();
    let up = right.cross(ldir);
    let c = (lo + hi) * 0.5 - center;
    let half = vec3((hi.x - lo.x).abs() * 0.5,
                    (hi.y - lo.y).abs() * 0.5,
                    (hi.z - lo.z).abs() * 0.5);
    let ext = |a: Vec3| half.x * a.x.abs() + half.y * a.y.abs()
        + half.z * a.z.abs();
    c.dot(right).abs() <= radius + ext(right) + 1.0
        && c.dot(up).abs() <= radius + ext(up) + 1.0
        && c.dot(ldir) <= radius + 35.0 + ext(ldir)
        && c.dot(ldir) >= -(radius + 45.0 + ext(ldir))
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
    pipe_shadow: wgpu::RenderPipeline,
    // caster opak: tanpa fragment (early-depth tile GPU,
    // tanpa sample/discard); alpha-test tetap pipe_shadow
    pipe_shadow_opaque: wgpu::RenderPipeline,
    // caster opak chunk/interior: backface-cull, depth
    // permukaan depan sama persis (nearest menang)
    pipe_shadow_opaque_cull: wgpu::RenderPipeline,
    pipe_shadow_clear: wgpu::RenderPipeline,
    pipe3d_cull: wgpu::RenderPipeline,
    // halo pijar: additive One/One, depth-test, no depth-write
    pipe3d_add: wgpu::RenderPipeline,
    pipe3d_inst: wgpu::RenderPipeline,
    pipe3d_inst_cull: wgpu::RenderPipeline,
    pipe_shadow_inst: wgpu::RenderPipeline,
    pipe_shadow_inst_cull: wgpu::RenderPipeline,
    pub(crate) cull_stats: crate::culling::CullStats,
    cube_v: wgpu::Buffer,
    cube_i: wgpu::Buffer,
    dyn_inst: DynBuf,
    local_view: wgpu::TextureView,
    cascade_last: [u64; 4],
    cascade_key: [u64; 4],
    local_last: u64,
    local_key: u64,
    pipe_blit: wgpu::RenderPipeline,
    // target render-scale + bind blit-nya (dibuat ulang
    // hanya saat ukuran/skala berubah)
    offscreen: Option<(u32, u32, wgpu::TextureView)>,
    // scratch per-frame dipakai ulang (tanpa alokasi
    // Vec baru tiap frame di jalur submit)
    scratch_dyn_v: Vec<GpuVertex>,
    scratch_dyn_i: Vec<u32>,
    scratch_uniforms: Vec<[u8; UNIFORM_SIZE]>,
    scratch_prepared: Vec<Prepared>,
    scratch_inst2: Vec<CubeInstance>,
    scratch_packed: Vec<u8>,
    cur_scale: f32,
    dyn_factor: f32, // dynamic resolution adaptif
    frame_ema_ms: f32,
    last_instant: Option<std::time::Instant>,
    blit_bind: Option<(u32, u32, wgpu::BindGroup)>,
    shadow_tex: Option<(u32, u32, wgpu::TextureView)>, // tile, cascades, view atlas
    shadow_tile: u32,
    // statistik frame terakhir (draw/tri/pass shadow) untuk
    // laporan host; bukan klaim FPS HP.
    pub(crate) last_stats: (usize, usize, usize, usize, u32, u32, usize),
    layout: wgpu::BindGroupLayout,
    sampler_nearest: wgpu::Sampler,
    sampler_linear: wgpu::Sampler,
    uniform: wgpu::Buffer,
    uniform_cap: usize,
    white_view: wgpu::TextureView,
    white_bind: wgpu::BindGroup,
    layout_shadow: wgpu::BindGroupLayout,
    white_shadow_bind: wgpu::BindGroup,
    font_shadow_bind: wgpu::BindGroup,
    font_tex: wgpu::Texture,
    font_view: wgpu::TextureView,
    font_bind: wgpu::BindGroup,
    tex_cache: HashMap<u32, (wgpu::TextureView, bool, wgpu::BindGroup, wgpu::BindGroup, usize, u64)>,
    mesh_cache: HashMap<u64, GpuMesh>,
    seen_mesh: HashMap<u64, u64>,
    bounds_cache: HashMap<u64, (Vec3, Vec3)>,
    shadow_format: wgpu::TextureFormat,
    shadow_supported: bool,
    shadow_cascades_actual: u32,
    dyn_v: DynBuf, dyn_i: DynBuf,
    depth: Option<(u32, u32, wgpu::TextureView)>,
    depth_hud: Option<(u32, u32, wgpu::TextureView)>,
    frame: u64,
}
pub(crate) const TEX_CACHE_BUDGET: usize = 24 * 1024 * 1024;
/// Level mip aman atlas: berhenti saat sisi terkecil
/// < 64 (sel 16/32px jadi >=4px, tanpa bleed), maks 4.
pub(crate) fn mip_levels(w: u32, h: u32) -> u32 {
    let mut levels = 1;
    let (mut w, mut h) = (w, h);
    while levels < 4 && w.min(h) > 64 {
        w /= 2; h /= 2; levels += 1;
    }
    levels
}
pub(crate) fn downsample_rgba(src: &[u8], w: u32, h: u32)
    -> (u32, u32, Vec<u8>) {
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let mut out = vec![0u8; (nw * nh * 4) as usize];
    for y in 0..nh {
        for x in 0..nw {
            let mut acc = [0u32; 4];
            for dy in 0..2 {
                for dx in 0..2 {
                    let sx = (x * 2 + dx).min(w - 1);
                    let sy = (y * 2 + dy).min(h - 1);
                    let i = ((sy * w + sx) * 4) as usize;
                    for c in 0..4 {
                        acc[c] += src.get(i + c).copied()
                            .unwrap_or(0) as u32;
                    }
                }
            }
            let o = ((y * nw + x) * 4) as usize;
            for c in 0..4 { out[o + c] = (acc[c] / 4) as u8; }
        }
    }
    (nw, nh, out)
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
        color: v.color,
        normal: [v.normal.x, v.normal.y, v.normal.z, v.normal.w],
    }).collect()
}
fn mesh_bounds(mesh: &Mesh) -> (Vec3, Vec3) {
    let (mut lo, mut hi) = (vec3(f32::MAX, f32::MAX, f32::MAX),
                            vec3(f32::MIN, f32::MIN, f32::MIN));
    for v in &mesh.vertices {
        lo = vec3(lo.x.min(v.position.x), lo.y.min(v.position.y),
                  lo.z.min(v.position.z));
        hi = vec3(hi.x.max(v.position.x), hi.y.max(v.position.y),
                  hi.z.max(v.position.z));
    }
    if lo.x > hi.x { return (Vec3::ZERO, Vec3::ZERO); }
    (lo, hi)
}
// Floating origin render: snap 256 m (grid sector) dekat
// kamera. Map 12x9 km: koordinat render meter maks
// |6894| f32 eps ~0,5 mm dan MVP membatalkan ~1e4;
// relatif origin nilai maks ~256+far, eps <0,03 mm.
// Sim/save/fast-travel tetap koordinat dunia.
pub(crate) fn render_origin(cam: Vec3) -> Vec3 {
    vec3((cam.x / 256.0).floor() * 256.0, 0.0,
         (cam.z / 256.0).floor() * 256.0)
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
fn mat_mul(a: [[f32; 4]; 4], b: [[f32; 4]; 4]) -> [f32; 16] {
    let mut m = [[0.0f32; 4]; 4];
    for r in 0..4 { for c in 0..4 {
        m[r][c] = (0..4).map(|k| a[r][k] * b[k][c]).sum();
    } }
    let mut out = [0.0f32; 16];
    for c in 0..4 { for r in 0..4 { out[c * 4 + r] = m[r][c]; } }
    out
}
// Matriks ortho satu cascade directional. Pusat di-snap
// ke grid texel cascade di bidang cahaya (anti-shimmer,
// pola Bevy calculate_cascade). Adaptasi hemat Android:
// volume bola di sekitar fokus, bukan fit frustum kamera
// penuh seperti Bevy; bounds eksponensial + overlap blend
// tetap. Nilai rusak -> identitas aman.
pub(crate) fn cascade_mvp(m: &MaterialUniforms, idx: usize,
                          tile_res: u32, count: usize,
                          origin: Vec3) -> [f32; 16] {
    let count = count.clamp(1, MAX_CASCADES);
    let bounds = cascade_bounds(count, m.shadow_params[1]);
    let radius = bounds[idx.min(MAX_CASCADES - 1)];
    let res = (tile_res.max(1)) as f32;
    let dir = m.light.as_ref()
        .map(|r| r.directional.direction_to_light)
        .unwrap_or([0.0; 3]);
    let ldir = vec3(dir[0], dir[1], dir[2]).normalize_or_zero();
    if !(radius > 0.5) || ldir.length_squared() < 0.5 {
        let mut id = [0.0f32; 16];
        id[0] = 1.0; id[5] = 1.0; id[10] = 1.0; id[15] = 1.0;
        return id;
    }
    let center = vec3(m.shadow_center[0], m.shadow_center[1],
                      m.shadow_center[2]);
    let up_hint = if ldir.y.abs() > 0.92 { vec3(0.0, 0.0, 1.0) }
                  else { Vec3::Y };
    let right = ldir.cross(up_hint).normalize_or_zero();
    let up = right.cross(ldir);
    let texel = 2.0 * radius / res;
    let snap = |v: f32| (v / texel).round() * texel;
    // snap grid texel di koordinat dunia (center relatif
    // origin + origin), lalu kembali relatif: fase grid
    // tidak melompat saat floating origin pindah sel
    let world = center + origin;
    let cx = snap(world.dot(right));
    let cy = snap(world.dot(up));
    let snapped = right * cx + up * cy
        + ldir * world.dot(ldir) - origin;
    let eye = snapped + ldir * (radius + 35.0);
    let fwd = ldir * -1.0;
    let view = [
        [right.x, right.y, right.z, -right.dot(eye)],
        [up.x, up.y, up.z, -up.dot(eye)],
        [-fwd.x, -fwd.y, -fwd.z, fwd.dot(eye)],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let (near, far) = (1.0f32, radius * 2.0 + 80.0);
    let ortho = [
        [1.0 / radius, 0.0, 0.0, 0.0],
        [0.0, 1.0 / radius, 0.0, 0.0],
        [0.0, 0.0, 1.0 / (near - far), near / (near - far)],
        [0.0, 0.0, 0.0, 1.0],
    ];
    mat_mul(ortho, view)
}

pub(crate) fn perspective_mvp(pos: Vec3, dir: Vec3, fovy: f32,
                              far: f32) -> [f32; 16] {
    let cam = Camera3D { position: pos, target: pos + dir,
        up: if dir.y.abs() > 0.92 { vec3(0.0, 0.0, 1.0) }
            else { Vec3::Y },
        fovy: fovy.clamp(0.05, 3.0), aspect: Some(1.0),
        z_near: 0.08, z_far: far.max(1.0) };
    camera_mvp(&cam, 1.0)
}
fn hash_f32(mut h: u64, v: f32) -> u64 {
    h ^= (v * 64.0).round() as i64 as u64;
    h.wrapping_mul(1099511628211)
}
pub(crate) fn cascade_cache_key(m: &MaterialUniforms, idx: usize,
                                tile: u32, count: usize) -> u64 {
    let bounds = cascade_bounds(count, m.shadow_params[1]);
    let radius = bounds[idx.min(3)];
    let texel = 2.0 * radius / tile.max(1) as f32;
    let mut h = 1469598103934665603u64 ^ tile as u64
        ^ ((idx as u64) << 40) ^ ((count as u64) << 48);
    for v in m.shadow_center { h = hash_f32(h, (v / texel).round() * texel); }
    if let Some(r) = &m.light {
        for v in r.directional.direction_to_light {
            h = hash_f32(h, v * 16.0);
        }
    }
    hash_f32(h, m.shadow_params[1])
}
pub(crate) fn cascade_interval(tile: u32, idx: usize) -> u64 {
    // Rendah hemat agresif, Tinggi cascade dekat tiap frame.
    match (tile, idx) {
        (0..=511, 0) => 2, (0..=511, _) => 6,
        (512..=703, 0) => 1, (512..=703, 1) => 3,
        (512..=703, _) => 8,
        (_, 0) => 1, (_, 1) => 2, (_, 2) => 4, _ => 8,
    }
}
/// Clamp atlas ke batas device: kurangi cascade dulu
/// sebelum tile turun di bawah 512 (Tinggi 768x4 di
/// max_dim 2048 jadi 3x768, bukan 4x512 buram).
pub(crate) fn shadow_tile_clamp(want_tile: u32, cascades: u32,
                                max_dim: u32) -> (u32, u32) {
    let mut cascades = cascades.clamp(1, MAX_CASCADES as u32);
    let max_dim = max_dim.max(1);
    while cascades > 1 && want_tile >= 512
        && want_tile.min(max_dim / cascades) < 512 {
        cascades -= 1;
    }
    (want_tile.min(max_dim / cascades).min(max_dim).max(1),
     cascades)
}
/// Template kubus unit 5 sisi (tanpa bawah, persis bx):
/// 20 vertex, 30 indeks, arsiran sisi di color.
pub(crate) fn cube_template() -> (Vec<GpuVertex>, Vec<u32>) {
    // (sudut quad, normal, arsiran) urutan bx_faces
    let faces: [([Vec3; 4], Vec3, f32); 5] = [
        ([vec3(-0.5,0.5,0.5),vec3(0.5,0.5,0.5),vec3(0.5,0.5,-0.5),vec3(-0.5,0.5,-0.5)], vec3(0.0,1.0,0.0), 1.0),
        ([vec3(-0.5,-0.5,0.5),vec3(0.5,-0.5,0.5),vec3(0.5,0.5,0.5),vec3(-0.5,0.5,0.5)], vec3(0.0,0.0,1.0), 0.97),
        ([vec3(0.5,-0.5,-0.5),vec3(-0.5,-0.5,-0.5),vec3(-0.5,0.5,-0.5),vec3(0.5,0.5,-0.5)], vec3(0.0,0.0,-1.0), 0.88),
        ([vec3(0.5,-0.5,0.5),vec3(0.5,-0.5,-0.5),vec3(0.5,0.5,-0.5),vec3(0.5,0.5,0.5)], vec3(1.0,0.0,0.0), 0.93),
        ([vec3(-0.5,-0.5,-0.5),vec3(-0.5,-0.5,0.5),vec3(-0.5,0.5,0.5),vec3(-0.5,0.5,-0.5)], vec3(-1.0,0.0,0.0), 0.90),
    ];
    let uvs = [(0.0f32,1.0f32),(1.0,1.0),(1.0,0.0),(0.0,0.0)];
    let (mut verts, mut idx) = (Vec::new(), Vec::new());
    for (corners, n, sh) in faces {
        let base = verts.len() as u32;
        for k in 0..4 {
            verts.push(GpuVertex {
                pos: [corners[k].x, corners[k].y, corners[k].z],
                uv: [uvs[k].0, uvs[k].1],
                color: [sh, sh, sh, 1.0],
                normal: [n.x, n.y, n.z, 0.0] });
        }
        idx.extend_from_slice(&[base, base+1, base+2,
                                base, base+2, base+3]);
    }
    (verts, idx)
}
impl Renderer {
    pub(crate) fn new(device: wgpu::Device, queue: wgpu::Queue,
                      format: wgpu::TextureFormat, backend: String,
                      shadow_format: wgpu::TextureFormat,
                      shadow_supported: bool) -> Renderer {
        let layout = device.create_bind_group_layout(
            &wgpu::BindGroupLayoutDescriptor { label: None, entries: &[
                wgpu::BindGroupLayoutEntry { binding: 0,
                    visibility: BINDING_VIS[0],
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: wgpu::BufferSize::new(UNIFORM_SIZE as u64) },
                    count: None },
                wgpu::BindGroupLayoutEntry { binding: 1,
                    visibility: BINDING_VIS[1],
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false },
                    count: None },
                wgpu::BindGroupLayoutEntry { binding: 2,
                    visibility: BINDING_VIS[2],
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None },
                wgpu::BindGroupLayoutEntry { binding: 3,
                    visibility: BINDING_VIS[3],
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false },
                    count: None },
                wgpu::BindGroupLayoutEntry { binding: 4,
                    visibility: BINDING_VIS[4],
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false },
                    count: None },
            ]});
        let layout_shadow = device.create_bind_group_layout(
            &wgpu::BindGroupLayoutDescriptor { label: None, entries: &[
                wgpu::BindGroupLayoutEntry { binding: 0,
                    visibility: BINDING_VIS_SHADOW[0],
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: wgpu::BufferSize::new(UNIFORM_SIZE as u64) },
                    count: None },
                wgpu::BindGroupLayoutEntry { binding: 1,
                    visibility: BINDING_VIS_SHADOW[1],
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false },
                    count: None },
                wgpu::BindGroupLayoutEntry { binding: 2,
                    visibility: BINDING_VIS_SHADOW[2],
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
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            lod_max_clamp: 3.0,
            ..Default::default() });
        let sampler_linear = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            lod_max_clamp: 3.0,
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
        // shadow map awal 512; diganti mengikuti preset saat
        // render pertama yang memintanya. Depth32Float bisa
        // di-sample textureLoad di Vulkan + GLES3.
        let shadow0 = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: 512, height: 512,
                                   depth_or_array_layers: 1 },
            mip_level_count: 1, sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: shadow_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[], texture_binding_view_dimension: None });
        let shadow_view0 = shadow0.create_view(&Default::default());
        // Atlas shadow lokal 1024x256: spot 256 + 6 wajah
        // point 128. Selalu ada supaya binding valid walau
        // preset Rendah tidak mengaktifkannya di shader.
        let local0 = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: 1024, height: 256,
                                   depth_or_array_layers: 1 },
            mip_level_count: 1, sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: shadow_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[], texture_binding_view_dimension: None });
        let local_view = local0.create_view(&Default::default());
        let white_bind = make_bind_group(
            &device, &layout, &uniform, &white_view, &sampler_nearest,
            &shadow_view0, &local_view);
        let font_tex = mk_tex(FONT_ATLAS, FONT_ATLAS);
        let font_view = font_tex.create_view(&Default::default());
        let font_bind = make_bind_group(
            &device, &layout, &uniform, &font_view, &sampler_linear,
            &shadow_view0, &local_view);
        let white_shadow_bind = make_bind_group_shadow(
            &device, &layout_shadow, &uniform, &white_view,
            &sampler_nearest);
        let font_shadow_bind = make_bind_group_shadow(
            &device, &layout_shadow, &uniform, &font_view,
            &sampler_linear);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None, source: wgpu::ShaderSource::Wgsl(shader_source().into()) });
        let pl_layout = device.create_pipeline_layout(
            &wgpu::PipelineLayoutDescriptor { label: None,
                bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let pl_layout_shadow = device.create_pipeline_layout(
            &wgpu::PipelineLayoutDescriptor { label: None,
                bind_group_layouts: &[Some(&layout_shadow)],
                immediate_size: 0 });
        let mk_pipe = |depth_write: bool, depth_compare: wgpu::CompareFunction, cull: Option<wgpu::Face>, additive: bool| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: None, layout: Some(&pl_layout),
                vertex: wgpu::VertexState { module: &shader,
                    entry_point: Some("vs"), compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: 52, step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[
                            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 },
                            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 12, shader_location: 1 },
                            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 20, shader_location: 2 },
                            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 36, shader_location: 3 },
                        ] })] },
                fragment: Some(wgpu::FragmentState { module: &shader,
                    entry_point: Some("fs"), compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format,
                        blend: Some(if additive {
                            wgpu::BlendState {
                                color: wgpu::BlendComponent {
                                    src_factor: wgpu::BlendFactor::One,
                                    dst_factor: wgpu::BlendFactor::One,
                                    operation: wgpu::BlendOperation::Add },
                                alpha: wgpu::BlendComponent {
                                    src_factor: wgpu::BlendFactor::One,
                                    dst_factor: wgpu::BlendFactor::One,
                                    operation: wgpu::BlendOperation::Add } }
                        } else {
                            wgpu::BlendState::ALPHA_BLENDING }),
                        write_mask: wgpu::ColorWrites::ALL })] }),
                primitive: wgpu::PrimitiveState { cull_mode: cull,
                    ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth24Plus,
                    depth_write_enabled: Some(depth_write),
                    depth_compare: Some(depth_compare),
                    stencil: Default::default(), bias: Default::default() }),
                multisample: Default::default(), multiview_mask: None, cache: None })
        };
        let pipe2d = mk_pipe(false, wgpu::CompareFunction::Always, None, false);
        let pipe3d = mk_pipe(true, wgpu::CompareFunction::LessEqual, None, false);
        // Backface culling hanya rentang opak voxel (winding
        // keluar konsisten); alpha/billboard tetap dua sisi.
        let pipe3d_cull = mk_pipe(true, wgpu::CompareFunction::LessEqual,
                                  Some(wgpu::Face::Back), false);
        let pipe3d_add = mk_pipe(false,
            wgpu::CompareFunction::LessEqual, None, true);
        // Instancing: layout vertex template + instance.
        let inst_buffers: [Option<wgpu::VertexBufferLayout>; 2] = [
            Some(wgpu::VertexBufferLayout {
                array_stride: 52, step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &[
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 },
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 12, shader_location: 1 },
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 20, shader_location: 2 },
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 36, shader_location: 3 },
                ] }),
            Some(wgpu::VertexBufferLayout {
                array_stride: 64, step_mode: wgpu::VertexStepMode::Instance,
                attributes: &[
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 0, shader_location: 4 },
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 5 },
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 32, shader_location: 6 },
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 48, shader_location: 7 },
                ] }),
        ];
        let pipe3d_inst = device.create_render_pipeline(
            &wgpu::RenderPipelineDescriptor {
                label: None, layout: Some(&pl_layout),
                vertex: wgpu::VertexState { module: &shader,
                    entry_point: Some("vs_inst"),
                    compilation_options: Default::default(),
                    buffers: &inst_buffers },
                fragment: Some(wgpu::FragmentState { module: &shader,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL })] }),
                primitive: Default::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth24Plus,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(), bias: Default::default() }),
                multisample: Default::default(),
                multiview_mask: None, cache: None });
        // varian backface-cull instancing: template kubus
        // winding keluar (cube_template), hanya instance
        // skala positif fase opak yang memakainya
        let pipe3d_inst_cull = device.create_render_pipeline(
            &wgpu::RenderPipelineDescriptor {
                label: None, layout: Some(&pl_layout),
                vertex: wgpu::VertexState { module: &shader,
                    entry_point: Some("vs_inst"),
                    compilation_options: Default::default(),
                    buffers: &inst_buffers },
                fragment: Some(wgpu::FragmentState { module: &shader,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL })] }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: Some(wgpu::Face::Back),
                    ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth24Plus,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(), bias: Default::default() }),
                multisample: Default::default(),
                multiview_mask: None, cache: None });
        // pipeline shadow: tanpa target warna, depth saja,
        // bias hardware kecil + bias normal di shader.
        // Varian opak tanpa fragment sama sekali: tile GPU
        // bisa early-depth/HSR dan tidak membayar sample
        // tekstur per fragmen caster (mayoritas tri chunk).
        let mk_shadow_pipe = |alpha: bool, cull: bool| {
            device.create_render_pipeline(
            &wgpu::RenderPipelineDescriptor {
                label: None, layout: Some(&pl_layout_shadow),
                vertex: wgpu::VertexState { module: &shader,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: 52,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[
                            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 },
                            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 12, shader_location: 1 },
                            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 20, shader_location: 2 },
                            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 36, shader_location: 3 },
                        ] })] },
                fragment: if alpha {
                    Some(wgpu::FragmentState { module: &shader,
                        entry_point: Some("fs_shadow"),
                        compilation_options: Default::default(),
                        targets: &[] })
                } else { None },
                primitive: wgpu::PrimitiveState {
                    cull_mode: if cull { Some(wgpu::Face::Back) }
                               else { None },
                    ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: shadow_format,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: wgpu::DepthBiasState::default() }),
                multisample: Default::default(),
                multiview_mask: None, cache: None })
        };
        let pipe_shadow_inst = device.create_render_pipeline(
            &wgpu::RenderPipelineDescriptor {
                label: None, layout: Some(&pl_layout_shadow),
                vertex: wgpu::VertexState { module: &shader,
                    entry_point: Some("vs_inst"),
                    compilation_options: Default::default(),
                    buffers: &inst_buffers },
                fragment: Some(wgpu::FragmentState { module: &shader,
                    entry_point: Some("fs_shadow"),
                    compilation_options: Default::default(),
                    targets: &[] }),
                primitive: Default::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: shadow_format,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: wgpu::DepthBiasState::default() }),
                multisample: Default::default(),
                multiview_mask: None, cache: None });
        let pipe_shadow_inst_cull = device.create_render_pipeline(
            &wgpu::RenderPipelineDescriptor {
                label: None, layout: Some(&pl_layout_shadow),
                vertex: wgpu::VertexState { module: &shader,
                    entry_point: Some("vs_inst"),
                    compilation_options: Default::default(),
                    buffers: &inst_buffers },
                fragment: Some(wgpu::FragmentState { module: &shader,
                    entry_point: Some("fs_shadow"),
                    compilation_options: Default::default(),
                    targets: &[] }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: Some(wgpu::Face::Back),
                    ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: shadow_format,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: wgpu::DepthBiasState::default() }),
                multisample: Default::default(),
                multiview_mask: None, cache: None });
        let pipe_shadow = mk_shadow_pipe(true, false);
        let pipe_shadow_opaque = mk_shadow_pipe(false, false);
        let pipe_shadow_opaque_cull = mk_shadow_pipe(false, true);
        let pipe_shadow_clear = device.create_render_pipeline(
            &wgpu::RenderPipelineDescriptor {
                label: None, layout: None,
                vertex: wgpu::VertexState { module: &shader,
                    entry_point: Some("vs_clear"),
                    compilation_options: Default::default(),
                    buffers: &[] },
                fragment: None,
                primitive: Default::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: shadow_format,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Always),
                    stencil: Default::default(),
                    bias: Default::default() }),
                multisample: Default::default(),
                multiview_mask: None, cache: None });
        // blit upscale render-scale ke surface (nearest)
        let pipe_blit = device.create_render_pipeline(
            &wgpu::RenderPipelineDescriptor {
                label: None, layout: Some(&pl_layout),
                vertex: wgpu::VertexState { module: &shader,
                    entry_point: Some("vs_blit"),
                    compilation_options: Default::default(),
                    buffers: &[] },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_blit"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format, blend: None,
                        write_mask: wgpu::ColorWrites::ALL })] }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None, cache: None });
        font_atlas_invalidate();
        let (cube_verts, cube_idx) = cube_template();
        let cube_v = make_buffer(&device, &queue,
            bytemuck::cast_slice(&cube_verts),
            wgpu::BufferUsages::VERTEX);
        let cube_i = make_buffer(&device, &queue,
            bytemuck::cast_slice(&cube_idx),
            wgpu::BufferUsages::INDEX);
        let dyn_inst = DynBuf::new(&device, wgpu::BufferUsages::VERTEX);
        let dyn_v = DynBuf::new(&device, wgpu::BufferUsages::VERTEX);
        let dyn_i = DynBuf::new(&device, wgpu::BufferUsages::INDEX);
        Renderer { device, queue, backend, format, pipe2d, pipe3d,
                   pipe_shadow, pipe_shadow_opaque,
                   pipe_shadow_opaque_cull, pipe_shadow_clear,
                   pipe3d_cull, pipe3d_add, pipe3d_inst, pipe3d_inst_cull,
                   pipe_shadow_inst, pipe_shadow_inst_cull,
                   cull_stats: Default::default(),
                   cube_v, cube_i, dyn_inst, local_view, cascade_last: [0; 4],
                   cascade_key: [0; 4], local_last: 0, local_key: 0,
                   pipe_blit,
                   offscreen: None,
                   scratch_dyn_v: Vec::new(),
                   scratch_dyn_i: Vec::new(),
                   scratch_uniforms: Vec::new(),
                   scratch_prepared: Vec::new(),
                   scratch_inst2: Vec::new(),
                   scratch_packed: Vec::new(), cur_scale: 1.0, dyn_factor: 1.0,
            frame_ema_ms: 16.0, last_instant: None, blit_bind: None,
                   shadow_tex: Some((512, 1, shadow_view0)),
                   shadow_tile: 512,
                   last_stats: (0, 0, 0, 0, 0, 0, 0), layout,
                   sampler_nearest, sampler_linear, uniform, uniform_cap,
                   white_view, white_bind, layout_shadow,
                   white_shadow_bind, font_shadow_bind,
                   font_tex, font_view, font_bind,
                   tex_cache: HashMap::new(), mesh_cache: HashMap::new(),
                   seen_mesh: HashMap::new(), bounds_cache: HashMap::new(),
                   shadow_format, shadow_supported,
                   shadow_cascades_actual: 1, dyn_v, dyn_i,
                   depth: None, depth_hud: None, frame: 0 }
    }
    fn ensure_uniform_cap(&mut self, need: usize) {
        if need <= self.uniform_cap { return; }
        self.uniform_cap = next_uniform_cap(self.uniform_cap, need);
        self.uniform = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None, size: (UNIFORM_STRIDE * self.uniform_cap) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false });
        self.rebuild_binds();
    }
    fn rebuild_binds(&mut self) {
        let shadow_view = &self.shadow_tex.as_ref().unwrap().2;
        self.white_bind = make_bind_group(&self.device, &self.layout,
            &self.uniform, &self.white_view, &self.sampler_nearest,
            shadow_view, &self.local_view);
        self.font_bind = make_bind_group(&self.device, &self.layout,
            &self.uniform, &self.font_view, &self.sampler_linear,
            shadow_view, &self.local_view);
        self.white_shadow_bind = make_bind_group_shadow(
            &self.device, &self.layout_shadow, &self.uniform,
            &self.white_view, &self.sampler_nearest);
        self.font_shadow_bind = make_bind_group_shadow(
            &self.device, &self.layout_shadow, &self.uniform,
            &self.font_view, &self.sampler_linear);
        for (_, (view, linear, bind, sbind, _, _)) in &mut self.tex_cache {
            let samp = if *linear { &self.sampler_linear }
                       else { &self.sampler_nearest };
            *bind = make_bind_group(
                &self.device, &self.layout, &self.uniform, view, samp,
                shadow_view, &self.local_view);
            *sbind = make_bind_group_shadow(
                &self.device, &self.layout_shadow, &self.uniform,
                view, samp);
        }
    }
    // Atlas cascade: lebar tile*cascades, tinggi tile.
    // Tile di-clamp batas device (GLES lemah max 2048):
    // cascade menyusut resolusi, bukan gagal. Di bawah
    // tile 128 shadow dimatikan di shader (res<128).
    fn ensure_shadow(&mut self, want_tile: u32, cascades: u32) {
        let max_dim = self.device.limits()
            .max_texture_dimension_2d.max(1);
        let (tile, cascades) = shadow_tile_clamp(
            want_tile, cascades, max_dim);
        self.shadow_cascades_actual = cascades;
        self.shadow_tile = tile;
        if self.shadow_tex.as_ref().map(|s| (s.0, s.1))
            == Some((tile, cascades)) {
            return;
        }
        // Atlas baru kosong: paksa semua cascade digambar.
        self.cascade_key = [0; 4];
        self.cascade_last = [0; 4];
        self.local_key = 0;
        self.local_last = 0;
        let t = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: tile * cascades,
                                   height: tile,
                                   depth_or_array_layers: 1 },
            mip_level_count: 1, sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.shadow_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[], texture_binding_view_dimension: None });
        self.shadow_tex = Some((tile, cascades,
                                t.create_view(&Default::default())));
        self.rebuild_binds();
    }
    fn srgb(&self) -> bool {
        matches!(self.format, wgpu::TextureFormat::Bgra8UnormSrgb
            | wgpu::TextureFormat::Rgba8UnormSrgb)
    }
    fn ensure_texture(&mut self, tex: &Texture2D) -> TexKey {
        let id = tex.id;
        if let Some(e) = self.tex_cache.get_mut(&id) {
            e.5 = self.frame; return TexKey::Id(id);
        }
        let data = tex.data.lock().unwrap();
        // Texture streaming: budget VRAM cache 24 MiB,
        // evict LRU yang tidak dipakai frame ini.
        let need = (data.width * data.height * 4) as usize * 4 / 3;
        let mut total: usize = self.tex_cache.values()
            .map(|e| e.4).sum();
        if total + need > TEX_CACHE_BUDGET {
            let mut lru: Vec<(u64, u32)> = self.tex_cache.iter()
                .filter(|(_, e)| e.5 < self.frame)
                .map(|(k, e)| (e.5, *k)).collect();
            lru.sort_unstable();
            for (_, k) in lru {
                if total + need <= TEX_CACHE_BUDGET { break; }
                if let Some(e) = self.tex_cache.remove(&k) {
                    total -= e.4;
                }
            }
        }
        let mips = mip_levels(data.width, data.height);
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: data.width, height: data.height,
                                   depth_or_array_layers: 1 },
            mip_level_count: mips, sample_count: 1,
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
        // Mipmap CPU box-downsample (atlas sel >=4px di
        // level terakhir: tidak bleed antar sel), jauh
        // sample level kecil = bandwidth/shimmer turun.
        let (mut mw, mut mh, mut mdata) =
            (data.width, data.height, data.rgba.clone());
        for level in 1..mips {
            let (nw, nh, nd) = downsample_rgba(&mdata, mw, mh);
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &tex,
                    mip_level: level, origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All },
                &nd,
                wgpu::TexelCopyBufferLayout { offset: 0,
                    bytes_per_row: Some(nw * 4),
                    rows_per_image: Some(nh) },
                wgpu::Extent3d { width: nw, height: nh,
                                 depth_or_array_layers: 1 });
            mw = nw; mh = nh; mdata = nd;
        }
        let linear = data.filter == FilterMode::Linear;
        let sampler = if linear {
            &self.sampler_linear
        } else { &self.sampler_nearest };
        let view = tex.create_view(&Default::default());
        let bind = make_bind_group(
            &self.device, &self.layout, &self.uniform, &view, sampler,
            &self.shadow_tex.as_ref().unwrap().2, &self.local_view);
        let sbind = make_bind_group_shadow(
            &self.device, &self.layout_shadow, &self.uniform,
            &view, sampler);
        self.tex_cache.insert(id, (view, linear, bind, sbind, need, self.frame));
        TexKey::Id(id)
    }
    fn uniform_bytes(&self, w: u32, h: u32, mode: f32,
                     cam: Option<(&Camera3D, &Option<MaterialUniforms>)>)
        -> [u8; UNIFORM_SIZE] {
        self.uniform_bytes_shadow(w, h, mode, cam, None)
    }
    // cascade=Some(i): mvp diganti matriks cascade i
    // (mode 2), uniform lighting lain sama supaya
    // fs_shadow membaca flag/alpha yang sama.
    fn uniform_bytes_shadow(&self, w: u32, h: u32, mode: f32,
                     cam: Option<(&Camera3D, &Option<MaterialUniforms>)>,
                     cascade: Option<usize>) -> [u8; UNIFORM_SIZE] {
        let mut vals = [0.0f32; UNIFORM_SIZE / 4];
        match cam {
            Some((c, mat)) => {
                let origin = render_origin(c.position);
                vals[288] = origin.x; vals[290] = origin.z;
                let rel_cam = Camera3D {
                    position: c.position - origin,
                    target: c.target - origin, ..*c };
                vals[..16].copy_from_slice(&camera_mvp(
                    &rel_cam, w as f32 / h.max(1) as f32));
                vals[16] = rel_cam.position.x;
                vals[17] = rel_cam.position.y;
                vals[18] = rel_cam.position.z;
                let (fog_color, fog_range) = match mat {
                    Some(m) => (m.fog_color, m.fog_range),
                    None => ([0.0; 3], [1.0e9, 1.0e9 + 1.0]),
                };
                vals[19] = fog_range[0];
                vals[20] = fog_color[0]; vals[21] = fog_color[1];
                vals[22] = fog_color[2];
                vals[23] = fog_range[1];
                if let Some(m) = mat {
                    // salinan relatif origin untuk cascade/
                    // shadow_center/point/spot di bawah
                    let mut m_rel = *m;
                    m_rel.shadow_center[0] -= origin.x;
                    m_rel.shadow_center[2] -= origin.z;
                    if let Some(rig) = &mut m_rel.light {
                        for pt in rig.points.iter_mut() {
                            pt.position[0] -= origin.x;
                            pt.position[2] -= origin.z;
                        }
                        rig.spot.position[0] -= origin.x;
                        rig.spot.position[2] -= origin.z;
                    }
                    let m = &m_rel;
                    let tile = self.shadow_tile;
                    vals[31] = m.shadow_params[1];
                    // shadow Mati (res/strength 0): shader
                    // tidak men-sample atlas basi sama sekali
                    vals[35] = if self.shadow_supported
                        && m.shadow_params[0] > 0.05
                        && m.shadow_params[2] >= 128.0 {
                        tile as f32 } else { 0.0 };
                    vals[39] = m.shadow_params[3];
                    vals[44..47].copy_from_slice(&m.shadow_center);
                    vals[47] = if self.shadow_supported {
                        m.shadow_params[0] } else { 0.0 };
                    vals[164] = m.time.rem_euclid(6283.185);
                    vals[168] = m.night; // pad_t.x
                    vals[170] = m.emissive_scale; // pad_t.z
                    vals[48..52].copy_from_slice(&m.cascade_params);
                    let count = (m.cascade_params[0] as usize)
                        .clamp(1, MAX_CASCADES)
                        .min(self.shadow_cascades_actual as usize)
                        .max(1);
                    vals[48] = count as f32;
                    vals[52..56].copy_from_slice(
                        &cascade_bounds(count, m.shadow_params[1]));
                    for i in 0..count {
                        let cm = cascade_mvp(m, i, tile, count, origin);
                        vals[56 + i * 16..72 + i * 16]
                            .copy_from_slice(&cm);
                    }
                    if let Some(rig) = &m.light {
                        let d = &rig.directional;
                        vals[28..31].copy_from_slice(
                            &d.direction_to_light);
                        for c in 0..3 {
                            vals[32 + c] = d.color[c]
                                * d.illuminance;
                        }
                        for c in 0..3 {
                            vals[36 + c] = rig.ambient.sky_color[c]
                                * rig.ambient.brightness;
                            vals[40 + c] =
                                rig.ambient.ground_color[c]
                                * rig.ambient.brightness;
                        }
                        vals[43] = rig.exposure;
                        for (i, pt) in rig.points.iter().enumerate() {
                            vals[120 + i * 4..123 + i * 4]
                                .copy_from_slice(&pt.position);
                            vals[123 + i * 4] = pt.range;
                            for c in 0..3 {
                                vals[136 + i * 4 + c] =
                                    pt.color[c];
                            }
                            vals[139 + i * 4] = if pt.range > 0.1 {
                                pt.intensity * 2.0
                                    / (pt.range * pt.range)
                            } else { 0.0 };
                        }
                        let sp = &rig.spot;
                        vals[152..155].copy_from_slice(&sp.position);
                        vals[155] = sp.range;
                        vals[156..159].copy_from_slice(&sp.direction);
                        vals[159] = sp.outer_angle.cos();
                        for c in 0..3 {
                            vals[160 + c] = sp.color[c]
                                * if sp.range > 0.1 {
                                    sp.intensity * 2.0
                                        / (sp.range * sp.range)
                                } else { 0.0 };
                        }
                        vals[163] = sp.inner_angle.cos();
                    }
                    if let Some(rig) = &m.light {
                        // gerbang eksplisit kategori Shadow
                        // (bukan lagi tebakan ukuran tile)
                        let spot_on = self.shadow_supported
                            && m.local_shadow[0]
                            && rig.spot.range > 0.1
                            && rig.spot.shadow_enabled;
                        let point_on = self.shadow_supported
                            && m.local_shadow[1]
                            && rig.points[0].range > 0.1
                            && rig.points[0].shadow_enabled;
                        vals[284] = 256.0; vals[285] = 128.0;
                        vals[286] = if spot_on { 1.0 } else { 0.0 };
                        vals[287] = if point_on { 1.0 } else { 0.0 };
                        let sp = &rig.spot;
                        let sm = perspective_mvp(
                            vec3(sp.position[0], sp.position[1], sp.position[2]),
                            vec3(sp.direction[0], sp.direction[1], sp.direction[2]),
                            sp.outer_angle * 2.0, sp.range);
                        vals[172..188].copy_from_slice(&sm);
                        let pt = &rig.points[0];
                        let dirs = [vec3(1.0,0.0,0.0), vec3(-1.0,0.0,0.0),
                            vec3(0.0,1.0,0.0), vec3(0.0,-1.0,0.0),
                            vec3(0.0,0.0,1.0), vec3(0.0,0.0,-1.0)];
                        for (i, d) in dirs.iter().enumerate() {
                            let pm = perspective_mvp(
                                vec3(pt.position[0], pt.position[1], pt.position[2]),
                                *d, std::f32::consts::FRAC_PI_2, pt.range);
                            vals[188 + i * 16..204 + i * 16]
                                .copy_from_slice(&pm);
                        }
                    }
                    if let Some(i) = cascade {
                        if i >= 10 {
                            let li = (i - 10).min(6);
                            let mut lm = [0.0f32; 16];
                            lm.copy_from_slice(
                                &vals[172 + li * 16..188 + li * 16]);
                            vals[..16].copy_from_slice(&lm);
                        } else {
                        let cm = cascade_mvp(m, i, tile, count, origin);
                        vals[..16].copy_from_slice(&cm);
                        }
                    }
                }
            }
            None => { vals[0] = 1.0; vals[5] = 1.0; vals[10] = 1.0;
                      vals[15] = 1.0; }
        }
        vals[169] = self.cur_scale; // pad_t.y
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
        self.frame += 1; // sekali per frame nyata (dunia+HUD)
        let max_dim = self.device.limits().max_texture_dimension_2d.max(1);
        let (w, h) = (w.min(max_dim), h.min(max_dim));
        // Render-scale preset: gambar ke target kecil lalu
        // upscale nearest. Koordinat logis (HUD/sentuh)
        // tetap w x h; hanya piksel GPU yang menyusut.
        // dynamic resolution: EMA frame nyata, faktor
        // disesuaikan tiap 30 frame (optim::dyn_res_step)
        let now = std::time::Instant::now();
        if let Some(prev) = self.last_instant {
            let ms = now.duration_since(prev).as_secs_f32()
                * 1000.0;
            if ms > 0.0 && ms < 250.0 {
                self.frame_ema_ms = self.frame_ema_ms * 0.92
                    + ms * 0.08;
            }
        }
        self.last_instant = Some(now);
        if self.frame % 30 == 0 {
            self.dyn_factor = crate::optim::dyn_res_step(
                self.dyn_factor, self.frame_ema_ms);
        }
        let scale = platform_render_scale() * self.dyn_factor;
        // HUD/UI sesudah mesh terakhir = pass native smooth;
        // dunia + langit sebelum mesh tetap render-scale pixel.
        let split = draws.iter().rposition(|d|
            matches!(d, DrawCmd::Mesh { .. }
                        | DrawCmd::Instanced { .. }))
            .map_or(0, |i| i + 1);
        let mut draws = draws;
        let hud_draws: Vec<DrawCmd> = draws.split_off(split);
        if scale < 0.999 {
            let (sw, sh) = (((w as f32 * scale) as u32).max(1),
                            ((h as f32 * scale) as u32).max(1));
            if self.offscreen.as_ref().map(|o| (o.0, o.1))
                != Some((sw, sh)) {
                let t = self.device.create_texture(
                    &wgpu::TextureDescriptor {
                        label: None,
                        size: wgpu::Extent3d { width: sw, height: sh,
                            depth_or_array_layers: 1 },
                        mip_level_count: 1, sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: self.format,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                            | wgpu::TextureUsages::TEXTURE_BINDING,
                        view_formats: &[],
                        texture_binding_view_dimension: None });
                self.offscreen = Some((sw, sh,
                    t.create_view(&Default::default())));
            }
            let oview = self.offscreen.as_ref().unwrap().2.clone();
            self.render_inner(&oview, sw, sh, w, h, scale,
                              clear, draws, false);
            // blit: uniform slot 0 ditulis ulang (srgb flag)
            let ub = self.uniform_bytes(w, h, 0.0, None);
            self.queue.write_buffer(&self.uniform, 0, &ub);
            // bind group blit di-cache per ukuran offscreen
            // (dulu dibuat ulang tiap frame)
            if self.blit_bind.as_ref().map(|b| (b.0, b.1))
                != Some((sw, sh)) {
                self.blit_bind = Some((sw, sh,
                    make_bind_group(&self.device, &self.layout,
                        &self.uniform, &oview,
                        &self.sampler_nearest,
                        &self.shadow_tex.as_ref().unwrap().2,
                        &self.local_view)));
            }
            let bind = &self.blit_bind.as_ref().unwrap().2;
            let mut enc = self.device
                .create_command_encoder(&Default::default());
            {
                let mut pass = enc.begin_render_pass(
                    &wgpu::RenderPassDescriptor {
                        label: None,
                        color_attachments: &[Some(
                            wgpu::RenderPassColorAttachment {
                                view, depth_slice: None,
                                resolve_target: None,
                                ops: wgpu::Operations {
                                    load: wgpu::LoadOp::Clear(
                                        wgpu::Color::BLACK),
                                    store: wgpu::StoreOp::Store } })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                        multiview_mask: None });
                pass.set_pipeline(&self.pipe_blit);
                pass.set_bind_group(0, bind, &[0]);
                pass.draw(0..3, 0..1);
            }
            self.queue.submit([enc.finish()]);
            if !hud_draws.is_empty() {
                self.render_inner(view, w, h, w, h, 1.0,
                                  clear, hud_draws, true);
            }
            return;
        }
        self.render_inner(view, w, h, w, h, 1.0, clear, draws, false);
        if !hud_draws.is_empty() {
            self.render_inner(view, w, h, w, h, 1.0,
                              clear, hud_draws, true);
        }
    }
    // tw/th = ukuran target nyata, w/h = ukuran logis
    // (uniform screen + koordinat 2D), scale = tw/w.
    fn render_inner(&mut self, view: &wgpu::TextureView,
                    tw: u32, th: u32, w: u32, h: u32, scale: f32,
                    clear: Color, draws: Vec<DrawCmd>,
                    overlay: bool) {
        if !overlay { self.cull_stats = Default::default(); }
        self.cur_scale = scale;
        // retain cache tekstur cukup tiap 60 frame
        // (dulu 2x/frame dunia+HUD dengan lookup per entri)
        if self.frame % 60 == 0 {
            self.tex_cache.retain(|id, _|
                platform_texture(*id).is_some());
        }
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
        // atlas cascade dipastikan sebelum uniform dibangun
        // supaya tile nyata (clamp device) masuk shader.
        for cmd in &draws {
            if let DrawCmd::Mesh { material: Some(m), .. } = cmd {
                if m.shadow_params[0] > 0.05
                    && m.shadow_params[1] > 0.5
                    && self.shadow_supported
                    && m.light.as_ref().map_or(false,
                        |r| r.directional.shadow_enabled)
                    && m.shadow_params[2] >= 256.0 {
                    self.ensure_shadow(
                        m.shadow_params[2] as u32,
                        m.cascade_params[0] as u32);
                    break;
                }
            }
        }
        let mut dyn_verts = std::mem::take(&mut self.scratch_dyn_v);
        let mut dyn_idx = std::mem::take(&mut self.scratch_dyn_i);
        let mut uniforms = std::mem::take(&mut self.scratch_uniforms);
        let mut prepared = std::mem::take(&mut self.scratch_prepared);
        let mut inst_all = std::mem::take(&mut self.scratch_inst2);
        dyn_verts.clear(); dyn_idx.clear();
        uniforms.clear(); prepared.clear(); inst_all.clear();
        // material 3D pertama dengan shadow aktif menentukan
        // shadow pass frame ini (satu matahari/bulan).
        let mut shadow_mat: Option<(Camera3D, MaterialUniforms)> = None;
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
                    let end = dyn_idx.len() as u32;
                    prepared.push(Prepared { tex: key, uniform, mesh: None, cast: false, cast_only: false, cull_back: false, bounds: (Vec3::ZERO, Vec3::ZERO),
                        index_start: start, index_end: end,
                        shadow_ranges: [(end, end); 32],
                        shadow_bounds: [(Vec3::ZERO, Vec3::ZERO); 32],
                        tails: [(end, end); 16],
                        tail_bounds: [(Vec3::ZERO, Vec3::ZERO); 16],
                        cam_pos: Vec3::ZERO, lod_far: false, inst: None, additive: false });
                }
                DrawCmd::Instanced { tex, instances, camera, material } => {
                    let key = self.ensure_texture(&tex);
                    if shadow_mat.is_none() {
                        if let Some(m) = &material {
                            if self.shadow_supported && m.light.is_some()
                                && ((m.shadow_params[0] > 0.05
                                    && m.shadow_params[1] > 0.5)
                                    || m.local_shadow[0]
                                    || m.local_shadow[1]) {
                                shadow_mat = Some((camera, *m));
                            }
                        }
                    }
                    let ub = self.uniform_bytes(w, h, 1.0,
                                                 Some((&camera, &material)));
                    let uniform = push_uniform(&mut uniforms, ub);
                    // dua kelompok: opak fase 0, alpha/FX fase 1
                    // (urutan depth sama mesh entitas lama)
                    // fase 0 dipecah kuadran XZ kamera supaya
                    // culling cascade per kuadran tetap jalan;
                    // fase 1 alpha/FX tidak cast shadow
                    // frustum + small-object per instance:
                    // kubus di luar kamera / <2 px tidak
                    // masuk buffer GPU sama sekali (main +
                    // shadow). Margin 2 m anti pop tepi.
                    let frustum = crate::culling::Frustum::new(
                        camera.position, camera.target, camera.up,
                        camera.fovy,
                        camera.aspect.unwrap_or(w as f32
                            / h.max(1) as f32),
                        camera.z_near, camera.z_far);
                    for (phase, quad, cast_only) in [(0u8,0usize,false),(0,1,false),(0,2,false),(0,3,false),(0,4,false),(0,5,false),(0,6,false),(0,7,false),
                        (0,0,true),(0,1,true),(0,2,true),(0,3,true),(0,4,true),(0,5,true),(0,6,true),(0,7,true),(1,0,false)] {
                        let start = inst_all.len() as u32;
                        let (mut lo, mut hi) = (
                            vec3(f32::MAX, f32::MAX, f32::MAX),
                            vec3(f32::MIN, f32::MIN, f32::MIN));
                        for inst in &instances {
                            let opaque = caster_class(
                                inst.center_flag[3]) != 2;
                            if opaque != (phase == 0) { continue; }
                            if phase == 0 {
                                // kuadran 0..4 skala positif
                                // (backface-cull), 4..8 skala
                                // negatif (winding terbalik,
                                // tetap dua sisi)
                                let neg = inst.scale[0] < 0.0
                                    || inst.scale[1] < 0.0
                                    || inst.scale[2] < 0.0;
                                let q = (inst.center_flag[0]
                                        >= camera.position.x) as usize
                                    + 2 * (inst.center_flag[2]
                                        >= camera.position.z) as usize
                                    + if neg { 4 } else { 0 };
                                if q != quad { continue; }
                            }
                            {
                                let c = vec3(inst.center_flag[0],
                                    inst.center_flag[1],
                                    inst.center_flag[2]);
                                let half = vec3(
                                    inst.scale[0].abs(),
                                    inst.scale[1].abs(),
                                    inst.scale[2].abs()) * 0.5;
                                let dist = (c - camera.position)
                                    .length();
                                // di luar frustum tapi dekat:
                                // cast-only (shadow-nya masih
                                // bisa masuk layar), jauh: buang
                                let vis = frustum.aabb_visible(
                                    c - half, c + half, 2.0);
                                if vis == cast_only {
                                    if !vis && dist >= 48.0 {
                                        self.cull_stats.frustum += 1;
                                    }
                                    continue;
                                }
                                if !vis && dist >= 48.0 {
                                    self.cull_stats.frustum += 1;
                                    continue;
                                }
                                if !cast_only && crate::culling::small_object(
                                    half.length(), dist,
                                    camera.fovy, h as f32) {
                                    self.cull_stats.small += 1;
                                    continue;
                                }
                            }
                            let c = vec3(inst.center_flag[0],
                                inst.center_flag[1], inst.center_flag[2]);
                            let half = vec3(inst.scale[0].abs(),
                                inst.scale[1].abs(),
                                inst.scale[2].abs()) * 0.5;
                            lo = vec3(lo.x.min(c.x-half.x),
                                lo.y.min(c.y-half.y),
                                lo.z.min(c.z-half.z));
                            hi = vec3(hi.x.max(c.x+half.x),
                                hi.y.max(c.y+half.y),
                                hi.z.max(c.z+half.z));
                            inst_all.push(*inst);
                        }
                        let count = inst_all.len() as u32 - start;
                        if count == 0 { continue; }
                        if phase == 0 && quad < 4 && !cast_only {
                            // kubus tertutup: ~separuh tri
                            // membelakangi kamera
                            self.cull_stats.backface_tri +=
                                count as usize * 5;
                        }
                        prepared.push(Prepared { tex: key, uniform,
                            mesh: Some(u64::MAX),
                            index_start: 0, index_end: 30,
                            shadow_ranges: [(0, 0); 32],
                            shadow_bounds: [(lo, hi); 32],
                            tails: [(0, 0); 16],
                            tail_bounds: [(lo, hi); 16],
                            cam_pos: camera.position, lod_far: false,
                            cast: phase == 0, cast_only, additive: false,
                            cull_back: phase == 0 && quad < 4,
                            bounds: (lo, hi),
                            inst: Some((start, count, phase)) });
                    }
                }
                DrawCmd::Mesh { mesh, camera, material, cast, cast_only, cull_back, lod_far, additive } => {
                    if mesh.indices.is_empty() { continue; }
                    let key = match &mesh.texture {
                        Some(t) => self.ensure_texture(t),
                        None => TexKey::White,
                    };
                    if shadow_mat.is_none() {
                        if let Some(m) = &material {
                            if self.shadow_supported
                                && m.light.is_some()
                                && ((m.shadow_params[0] > 0.05
                                    && m.shadow_params[1] > 0.5
                                    && m.light.as_ref().map_or(
                                        false, |r| r.directional
                                            .shadow_enabled))
                                    // shadow lokal interior jalan
                                    // walau directional mati
                                    || m.local_shadow[0]
                                    || m.local_shadow[1]) {
                                shadow_mat = Some((camera, *m));
                            }
                        }
                    }
                    let bounds = if !cast {
                        (Vec3::ZERO, Vec3::ZERO)
                    } else if self.mesh_cache.contains_key(&mesh.id) {
                        if self.bounds_cache.len() > 1024 {
                            self.bounds_cache.clear();
                        }
                        *self.bounds_cache.entry(mesh.id)
                            .or_insert_with(|| mesh_bounds(&mesh))
                    } else {
                        mesh_bounds(&mesh)
                    };
                    let ub = self.uniform_bytes(w, h, 1.0,
                                                 Some((&camera, &material)));
                    let uniform = push_uniform(&mut uniforms, ub);
                    if let Some(gm) = self.mesh_cache.get_mut(&mesh.id) {
                        gm.last_frame = self.frame;
                        prepared.push(Prepared { tex: key, uniform,
                            mesh: Some(mesh.id), index_start: 0,
                            index_end: gm.index_n,
                            shadow_ranges: gm.shadow_ranges,
                            shadow_bounds: gm.shadow_bounds,
                            tails: gm.tails,
                            tail_bounds: gm.tail_bounds,
                            cam_pos: camera.position, lod_far,
                            cast, cast_only, cull_back, bounds, inst: None, additive });
                    } else if self.seen_mesh.contains_key(&mesh.id) {
                        // mesh yang sama tampil lagi (chunk/room):
                        // cache buffer GPU-nya sekali.
                        let verts = mesh_gpu_verts(&mesh);
                        let mut idx: Vec<u32> = Vec::new();
                        let (shadow_ranges, shadow_bounds, tails,
                             tail_bounds) =
                            partition_indices(&mesh, 0, bounds, &mut idx);
                        let bytes = verts.len() * 52 + idx.len() * 4;
                        let gm = GpuMesh {
                            vertex: make_buffer(&self.device, &self.queue,
                                bytemuck::cast_slice(&verts),
                                wgpu::BufferUsages::VERTEX),
                            index: make_buffer(&self.device, &self.queue,
                                bytemuck::cast_slice(&idx),
                                wgpu::BufferUsages::INDEX),
                            index_n: idx.len() as u32,
                            shadow_ranges, shadow_bounds, tails,
                            tail_bounds, last_frame: self.frame, bytes };
                        let n = gm.index_n;
                        self.mesh_cache.insert(mesh.id, gm);
                        prepared.push(Prepared { tex: key, uniform,
                            mesh: Some(mesh.id), index_start: 0,
                            index_end: n, shadow_ranges,
                            shadow_bounds, tails, tail_bounds,
                            cam_pos: camera.position, lod_far,
                            cast, cast_only, cull_back, bounds, inst: None, additive });
                    } else {
                        self.seen_mesh.insert(mesh.id, self.frame);
                        let verts = mesh_gpu_verts(&mesh);
                        let base = dyn_verts.len() as u32;
                        let start = dyn_idx.len() as u32;
                        dyn_verts.extend_from_slice(&verts);
                        let (shadow_ranges, shadow_bounds, tails,
                             tail_bounds) =
                            partition_indices(&mesh, base, bounds,
                                              &mut dyn_idx);
                        prepared.push(Prepared { tex: key, uniform,
                            mesh: Some(u64::MAX), // dinamis tapi 3D
                            index_start: start,
                            index_end: dyn_idx.len() as u32,
                            shadow_ranges, shadow_bounds, tails, tail_bounds,
                            cam_pos: camera.position, lod_far,
                            cast, cast_only, cull_back, bounds, inst: None, additive });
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
        // shadow pass CSM: satu uniform per cascade,
        // caster yang sama digambar ke tiap tile atlas.
        let mut shadow_uniforms: Vec<(usize, u32)> = Vec::new();
        let mut local_uniforms: Vec<(usize, u32)> = Vec::new();
        let mut shadow_res = 0u32;
        let mut shadow_cascades = 0u32;
        if let Some((cam, mat)) = &shadow_mat {
            let want = mat.shadow_params[2] as u32;
            if want >= 256 && self.shadow_tile >= 128 {
                shadow_res = self.shadow_tile;
                shadow_cascades = self.shadow_cascades_actual;
                for i in 0..shadow_cascades as usize {
                    let key = cascade_cache_key(mat, i,
                        shadow_res, shadow_cascades as usize);
                    let due = self.cascade_key[i] != key
                        || self.frame - self.cascade_last[i]
                            >= cascade_interval(shadow_res, i);
                    if due {
                        self.cascade_key[i] = key;
                        self.cascade_last[i] = self.frame;
                        let ub = self.uniform_bytes_shadow(
                            shadow_res, shadow_res, 2.0,
                            Some((cam, &Some(*mat))), Some(i));
                        shadow_uniforms.push((i,
                            push_uniform(&mut uniforms, ub)));
                    }
                }
            }
            // Shadow lokal spot/point: di luar gerbang cascade
            // (interior directional mati, lokal tetap jalan);
            // update berkala atau
                // saat lampu pindah berarti; tekstur persisten.
                if let Some(rig) = &mat.light {
                    let spot_on = mat.local_shadow[0]
                        && rig.spot.range > 0.1
                        && rig.spot.shadow_enabled;
                    let point_on = mat.local_shadow[1]
                        && rig.points[0].range > 0.1
                        && rig.points[0].shadow_enabled;
                    if spot_on || point_on {
                        let mut key = shadow_res as u64
                            ^ (spot_on as u64) << 60
                            ^ (point_on as u64) << 61;
                        for v in rig.spot.position { key = hash_f32(key, v * 4.0); }
                        for v in rig.spot.direction { key = hash_f32(key, v * 8.0); }
                        for v in rig.points[0].position { key = hash_f32(key, v * 4.0); }
                        let interval = if point_on { 3 } else { 4 };
                        if key != self.local_key
                            || self.frame - self.local_last >= interval {
                            self.local_key = key;
                            self.local_last = self.frame;
                            let n = if point_on { 7 } else { 1 };
                            for i in 0..n {
                                let ub = self.uniform_bytes_shadow(
                                    256, 256, 2.0,
                                    Some((cam, &Some(*mat))),
                                    Some(10 + i));
                                local_uniforms.push((i,
                                    push_uniform(&mut uniforms, ub)));
                            }
                        }
                    }
                }
        }
        // upload dinamis + uniform
        let vbytes: &[u8] = bytemuck::cast_slice(&dyn_verts);
        self.dyn_v.write(&self.device, &self.queue, vbytes,
                         wgpu::BufferUsages::VERTEX);
        let inst_bytes: &[u8] = bytemuck::cast_slice(&inst_all);
        self.dyn_inst.write(&self.device, &self.queue, inst_bytes,
                            wgpu::BufferUsages::VERTEX);
        let ibytes: &[u8] = bytemuck::cast_slice(&dyn_idx);
        self.dyn_i.write(&self.device, &self.queue, ibytes,
                         wgpu::BufferUsages::INDEX);
        if !uniforms.is_empty() {
            self.ensure_uniform_cap(uniforms.len());
            let mut packed = std::mem::take(&mut self.scratch_packed);
            packed.clear();
            packed.resize(uniforms.len() * UNIFORM_STRIDE, 0);
            for (i, u) in uniforms.iter().enumerate() {
                packed[i * UNIFORM_STRIDE..i * UNIFORM_STRIDE + UNIFORM_SIZE]
                    .copy_from_slice(u);
            }
            self.queue.write_buffer(&self.uniform, 0, &packed);
            self.scratch_packed = packed;
        }
        let depth_slot = if overlay { &mut self.depth_hud }
            else { &mut self.depth };
        if depth_slot.as_ref().map(|d| (d.0, d.1)) != Some((tw, th)) {
            let t = self.device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: tw, height: th, depth_or_array_layers: 1 },
                mip_level_count: 1, sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth24Plus,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[], texture_binding_view_dimension: None });
            *depth_slot = Some((tw, th, t.create_view(&Default::default())));
        }
        let srgb = self.srgb();
        let conv = |c: f32| if srgb {
            c.clamp(0.0, 1.0).powf(2.2) as f64
        } else { c.clamp(0.0, 1.0) as f64 };
        let mut enc = self.device.create_command_encoder(&Default::default());
        // statistik host: draw/tri utama + shadow.
        // tri terkirim jujur: mesh bertier hanya tier
        // terpilih (rentang+tails), sisanya utuh
        let tri = |p: &Prepared| {
            if let Some((_, count, _)) = p.inst {
                return count as usize * 10;
            }
            if p.mesh.is_none() || !p.cast {
                return (p.index_end - p.index_start) as usize / 3;
            }
            let want = if p.lod_far { 2 } else { 1 };
            let mut n = 0usize;
            for t in [0usize, want] {
                for &(rs, re) in &p.shadow_ranges[t * 8..t * 8 + 8] {
                    n += (re - rs) as usize;
                }
                for q in 0..4 {
                    let (ts, te) = p.tails[t * 4 + q];
                    n += (te - ts) as usize;
                }
            }
            if !p.lod_far {
                for q in 0..4 {
                    if scatter_quad_visible(p.tail_bounds[12 + q],
                                            p.cam_pos) {
                        let (ts, te) = p.tails[12 + q];
                        n += (te - ts) as usize;
                    }
                }
            }
            n / 3
        };
        let main_tri: usize = prepared.iter()
            .filter(|p| !p.cast_only).map(tri).sum();
        let main_draws = prepared.iter()
            .filter(|p| !p.cast_only).count();
        let (mut sh_draws, mut sh_tri) = (0usize, 0usize);
        if let Some((_, _, sview)) = &self.shadow_tex {
          if !shadow_uniforms.is_empty() {
            let mut pass = enc.begin_render_pass(
                &wgpu::RenderPassDescriptor {
                    label: None, color_attachments: &[],
                    depth_stencil_attachment: Some(
                        wgpu::RenderPassDepthStencilAttachment {
                            view: sview,
                            depth_ops: Some(wgpu::Operations {
                                load: wgpu::LoadOp::Load,
                                store: wgpu::StoreOp::Store }),
                            stencil_ops: None }),
                    timestamp_writes: None,
                    occlusion_query_set: None, multiview_mask: None });
            for &(ci, su) in shadow_uniforms.iter() {
            pass.set_viewport(
                (ci as u32 * shadow_res) as f32, 0.0,
                shadow_res as f32, shadow_res as f32, 0.0, 1.0);
            pass.set_scissor_rect(ci as u32 * shadow_res, 0,
                                  shadow_res, shadow_res);
            pass.set_pipeline(&self.pipe_shadow_clear);
            pass.draw(0..3, 0..1);
            let cbounds = cascade_bounds(
                shadow_cascades as usize,
                shadow_mat.as_ref().map_or(38.0,
                    |(_, m)| m.shadow_params[1]));
            let center = shadow_mat.as_ref().map_or(
                Vec3::ZERO, |(_, m)| vec3(m.shadow_center[0],
                    m.shadow_center[1], m.shadow_center[2]));
            let ldir = shadow_mat.as_ref()
                .and_then(|(_, m)| m.light.as_ref())
                .map_or(Vec3::Y, |r| vec3(
                    r.directional.direction_to_light[0],
                    r.directional.direction_to_light[1],
                    r.directional.direction_to_light[2]));
            for p in &prepared {
                if !p.cast { continue; }
                let bind = match p.tex {
                    TexKey::White => &self.white_shadow_bind,
                    TexKey::Font => &self.font_shadow_bind,
                    TexKey::Id(id) => self.tex_cache.get(&id)
                        .map_or(&self.white_shadow_bind, |t| &t.3),
                };
                pass.set_bind_group(0, bind,
                    &[su * UNIFORM_STRIDE as u32]);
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
                if let Some((start, count, _)) = p.inst {
                    if cascade_caster_visible(p.bounds.0, p.bounds.1,
                            center, ldir, cbounds[ci]) {
                        pass.set_pipeline(if p.cull_back {
                            &self.pipe_shadow_inst_cull
                        } else { &self.pipe_shadow_inst });
                        pass.set_vertex_buffer(0, self.cube_v.slice(..));
                        pass.set_vertex_buffer(1, self.dyn_inst.buf
                            .slice(start as u64 * 64
                                ..(start + count) as u64 * 64));
                        pass.set_index_buffer(self.cube_i.slice(..),
                            wgpu::IndexFormat::Uint32);
                        pass.draw_indexed(0..30, 0, 0..count);
                        sh_draws += 1;
                        sh_tri += count as usize * 10;
                    }
                    continue;
                }
                // rentang per kuadran yang masuk volume
                // cascade: opak tanpa fragment, alpha-test
                // dengan fragment; non-cast tidak masuk
                for (ri, &(rs, re)) in
                    p.shadow_ranges.iter().enumerate() {
                    if rs >= re { continue; }
                    // tier LOD tak terpilih tidak terkirim
                    if ri / 8 != 0
                        && ri / 8 != if p.lod_far { 2 } else { 1 } {
                        continue;
                    }
                    let qb = p.shadow_bounds[ri];
                    if !cascade_caster_visible(qb.0, qb.1,
                            center, ldir, cbounds[ci]) {
                        continue;
                    }
                    pass.set_pipeline(if ri % 8 < 4 && p.cull_back {
                        &self.pipe_shadow_opaque_cull
                    } else if ri % 8 < 4 {
                        &self.pipe_shadow_opaque
                    } else { &self.pipe_shadow });
                    pass.draw_indexed(rs..re, 0, 0..1);
                    sh_draws += 1;
                    sh_tri += (re - rs) as usize / 3;
                }
            }
            }
          }
        }

        if !local_uniforms.is_empty() {
            if let Some((_, mat)) = &shadow_mat {
                if let Some(rig) = &mat.light {
                    let mut pass = enc.begin_render_pass(
                        &wgpu::RenderPassDescriptor {
                            label: None, color_attachments: &[],
                            depth_stencil_attachment: Some(
                                wgpu::RenderPassDepthStencilAttachment {
                                    view: &self.local_view,
                                    depth_ops: Some(wgpu::Operations {
                                        load: wgpu::LoadOp::Load,
                                        store: wgpu::StoreOp::Store }),
                                    stencil_ops: None }),
                            timestamp_writes: None,
                            occlusion_query_set: None,
                            multiview_mask: None });
                    for &(li, su) in local_uniforms.iter() {
                        let (vx, vres, lpos, lrange) = if li == 0 {
                            (0u32, 256u32, rig.spot.position, rig.spot.range)
                        } else {
                            (256 + (li as u32 - 1) * 128, 128u32,
                             rig.points[0].position, rig.points[0].range)
                        };
                        pass.set_viewport(vx as f32, 0.0,
                            vres as f32, vres as f32, 0.0, 1.0);
                        pass.set_scissor_rect(vx, 0, vres, vres);
                        pass.set_pipeline(&self.pipe_shadow_clear);
                        pass.draw(0..3, 0..1);
                        let lp = vec3(lpos[0], lpos[1], lpos[2]);
                        for p in &prepared {
                            if !p.cast { continue; }
                            let c = (p.bounds.0 + p.bounds.1) * 0.5;
                            let rad = (p.bounds.1 - p.bounds.0).length() * 0.5;
                            if (c - lp).length() > lrange + rad { continue; }
                            let bind = match p.tex {
                                TexKey::White => &self.white_shadow_bind,
                                TexKey::Font => &self.font_shadow_bind,
                                TexKey::Id(id) => self.tex_cache.get(&id)
                                    .map_or(&self.white_shadow_bind, |t| &t.3),
                            };
                            pass.set_bind_group(0, bind,
                                &[su * UNIFORM_STRIDE as u32]);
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
                            if let Some((start, count, _)) = p.inst {
                                pass.set_pipeline(if p.cull_back {
                            &self.pipe_shadow_inst_cull
                        } else { &self.pipe_shadow_inst });
                                pass.set_vertex_buffer(0,
                                    self.cube_v.slice(..));
                                pass.set_vertex_buffer(1,
                                    self.dyn_inst.buf.slice(
                                        start as u64 * 64
                                        ..(start + count) as u64 * 64));
                                pass.set_index_buffer(
                                    self.cube_i.slice(..),
                                    wgpu::IndexFormat::Uint32);
                                pass.draw_indexed(0..30, 0, 0..count);
                                sh_draws += 1;
                                sh_tri += count as usize * 10;
                                continue;
                            }
                            for (ri, &(rs, re)) in
                                p.shadow_ranges.iter().enumerate() {
                                if rs >= re { continue; }
                                if ri / 8 != 0 && ri / 8
                                    != if p.lod_far { 2 } else { 1 } {
                                    continue;
                                }
                                pass.set_pipeline(
                                    if ri % 8 < 4 && p.cull_back {
                                    &self.pipe_shadow_opaque_cull
                                } else if ri % 8 < 4 {
                                    &self.pipe_shadow_opaque
                                } else { &self.pipe_shadow });
                                pass.draw_indexed(rs..re, 0, 0..1);
                                sh_draws += 1;
                                sh_tri += (re - rs) as usize / 3;
                            }
                        }
                    }
                }
            }
        }
        if !overlay {
            crate::platform::set_cull_stats(self.cull_stats);
            self.last_stats = (main_draws, main_tri, sh_draws,
                           sh_tri, shadow_res, shadow_cascades,
                           (shadow_res * shadow_cascades
                            * shadow_res * 4) as usize);
        }
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view, depth_slice: None, resolve_target: None,
                    ops: wgpu::Operations {
                        load: if overlay { wgpu::LoadOp::Load }
                        else { wgpu::LoadOp::Clear(wgpu::Color {
                            r: conv(clear.r), g: conv(clear.g),
                            b: conv(clear.b), a: clear.a.clamp(0.0, 1.0) as f64 }) },
                        store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: Some(
                    wgpu::RenderPassDepthStencilAttachment {
                        view: if overlay {
                            &self.depth_hud.as_ref().unwrap().2
                        } else {
                            &self.depth.as_ref().unwrap().2
                        },
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store }),
                        stencil_ops: None }),
                timestamp_writes: None, occlusion_query_set: None,
                multiview_mask: None });
            // Opak dulu (early-z, pengganti depth prepass yang
            // menggandakan vertex) + backface culling; alpha/
            // billboard/FX dua sisi sesudahnya. Urutan 2D sky
            // sebelum mesh dan HUD sesudah mesh dipertahankan
            // oleh dua fase ini.
            let first_mesh = prepared.iter().position(|p| p.mesh.is_some())
                .unwrap_or(usize::MAX);
            for phase in 0..2 {
            for (pi, p) in prepared.iter().enumerate() {
                if p.cast_only || p.index_start >= p.index_end {
                    continue;
                }
                let is3d = p.mesh.is_some();
                if let Some((start, count, iphase)) = p.inst {
                    if phase != iphase as usize { continue; }
                    pass.set_pipeline(if p.cull_back {
                        &self.pipe3d_inst_cull
                    } else { &self.pipe3d_inst });
                    let bind = match p.tex {
                        TexKey::White => &self.white_bind,
                        TexKey::Font => &self.font_bind,
                        TexKey::Id(id) => self.tex_cache.get(&id)
                            .map_or(&self.white_bind, |t| &t.2),
                    };
                    pass.set_bind_group(0, bind,
                        &[p.uniform * UNIFORM_STRIDE as u32]);
                    pass.set_vertex_buffer(0, self.cube_v.slice(..));
                    pass.set_vertex_buffer(1, self.dyn_inst.buf
                        .slice(start as u64 * 64
                            ..(start + count) as u64 * 64));
                    pass.set_index_buffer(self.cube_i.slice(..),
                        wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(0..30, 0, 0..count);
                    continue;
                }
                if phase == 0 && is3d && !p.cast { continue; }
                // fase 1 tetap menggambar alpha + ekor tier
                // terpilih di bawah
                // Face culling: hanya rentang opak (fase 0)
                // mesh chunk/interior yang winding-nya
                // keluar konsisten (strip CW dibalik di
                // builder, bidang dua sisi dipasangkan).
                // Alpha/billboard/FX/entitas tetap dua sisi.
                pass.set_pipeline(if !is3d { &self.pipe2d }
                    else if p.additive { &self.pipe3d_add }
                    else if phase == 0 && p.cull_back {
                        &self.pipe3d_cull
                    } else { &self.pipe3d });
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
                if !is3d {
                    let want = if pi < first_mesh { 0 } else { 1 };
                    if phase == want { pass.draw_indexed(
                        p.index_start..p.index_end, 0, 0..1); }
                } else if phase == 0 {
                    // opak tier base + tier terpilih saja:
                    // detail jauh tidak terkirim ke GPU
                    let want = if p.lod_far { 2 } else { 1 };
                    for t in [0usize, want] {
                        for &(rs, re) in
                            &p.shadow_ranges[t * 8..t * 8 + 4] {
                            if rs < re {
                                pass.draw_indexed(rs..re, 0, 0..1);
                            }
                        }
                    }
                } else if !p.cast {
                    // non-cast (skirt/air/FX) utuh fase 1 saja:
                    // rentang/ekor tidak digambar lagi (dobel)
                    pass.draw_indexed(
                        p.index_start..p.index_end, 0, 0..1);
                } else {
                    let want = if p.lod_far { 2 } else { 1 };
                    for t in [0usize, want] {
                        for &(rs, re) in
                            &p.shadow_ranges[t * 8 + 4..t * 8 + 8] {
                            if rs < re {
                                pass.draw_indexed(rs..re, 0, 0..1);
                            }
                        }
                        for q in 0..4 {
                            let (ts, te) = p.tails[t * 4 + q];
                            if ts < te {
                                pass.draw_indexed(ts..te, 0, 0..1);
                            }
                        }
                    }
                    // scatter tier 3: kuadran yang titik
                    // terdekatnya >52 m (keep dither = 0)
                    // tidak dikirim ke GPU sama sekali
                    if !p.lod_far {
                        for q in 0..4 {
                            let (ts, te) = p.tails[12 + q];
                            if ts < te && scatter_quad_visible(
                                p.tail_bounds[12 + q], p.cam_pos) {
                                pass.draw_indexed(ts..te, 0, 0..1);
                            }
                        }
                    }
                }
            }
            }
        }
        self.queue.submit([enc.finish()]);
        self.scratch_dyn_v = dyn_verts;
        self.scratch_dyn_i = dyn_idx;
        self.scratch_uniforms = uniforms;
        self.scratch_prepared = prepared;
        self.scratch_inst2 = inst_all;
    }
}
/// Format shadow dari dukungan adapter nyata: Depth32Float
/// bila bisa render+sample (GLES butuh EXT_depth_buffer_float
/// untuk FBO), selain itu Depth24Plus, selain itu shadow
/// dimatikan (shader aman res<128) bukan crash.
pub(crate) fn pick_shadow_format(adapter: &wgpu::Adapter)
    -> (wgpu::TextureFormat, bool) {
    for f in [wgpu::TextureFormat::Depth32Float,
              wgpu::TextureFormat::Depth24Plus] {
        let feats = adapter.get_texture_format_features(f);
        if feats.allowed_usages.contains(
            wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING) {
            return (f, true);
        }
    }
    (wgpu::TextureFormat::Depth24Plus, false)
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
            Ok((device, queue)) => {
                let (sf, sup) = pick_shadow_format(&adapter);
                return Ok(Renderer::new(
                    device, queue, wgpu::TextureFormat::Rgba8Unorm,
                    format!("{:?} {}", info.backend, info.name),
                    sf, sup));
            }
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
    fn floating_origin_tepi_map_stabil() {
        // empat tepi map 12x9 km (tile -6894..5106,
        // -4326..4674): origin snap 256 dekat kamera,
        // MVP relatif == MVP dunia (toleransi mm), dan
        // koordinat relatif kecil (presisi f32 naik)
        for cam_pos in [vec3(-6890.0, 2.0, 0.0),
                        vec3(5100.0, 2.0, 0.0),
                        vec3(0.0, 2.0, -4320.0),
                        vec3(0.0, 2.0, 4670.0)] {
            let origin = render_origin(cam_pos);
            assert_eq!(origin.y, 0.0);
            assert!((cam_pos.x - origin.x) >= 0.0
                && (cam_pos.x - origin.x) < 256.0);
            assert!((cam_pos.z - origin.z) >= 0.0
                && (cam_pos.z - origin.z) < 256.0);
            let cam = Camera3D { position: cam_pos,
                target: cam_pos + vec3(0.3, -0.2, 1.0),
                up: Vec3::Y, fovy: 1.1, z_near: 0.08,
                z_far: 900.0, ..Default::default() };
            let rel = Camera3D {
                position: cam.position - origin,
                target: cam.target - origin, ..cam };
            let (mw, mr) = (camera_mvp(&cam, 1.8),
                            camera_mvp(&rel, 1.8));
            let pt = cam_pos + vec3(1.25, 0.5, 6.0);
            let apply = |m: [f32; 16], p: Vec3| {
                let v = [p.x, p.y, p.z, 1.0];
                let mut o = [0.0f32; 4];
                for r in 0..4 { o[r] = (0..4)
                    .map(|c| m[c * 4 + r] * v[c]).sum(); }
                [o[0] / o[3], o[1] / o[3], o[2] / o[3]]
            };
            let (a, b) = (apply(mw, pt), apply(mr, pt - origin));
            for i in 0..3 {
                assert!((a[i] - b[i]).abs() < 0.002,
                    "tepi {cam_pos:?} sumbu {i}: {a:?} {b:?}");
            }
        }
        // shader benar-benar mengurangi origin + uniform
        // layout memuatnya (binding tidak berubah)
        assert!(SHADER.contains("origin: vec3<f32>"));
        assert!(SHADER.contains("pos - u.origin"));
        assert_eq!(UNIFORM_SIZE, 1168);
    }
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
    fn partisi_tier_lod_rentang_dan_tails() {
        // 3 tier x kelas opak/alpha/non-cast: rentang +
        // tails disjoint, union = semua indeks persis
        let mk = |flag: f32| Vertex {
            position: vec3(1.0, 0.0, 1.0), uv: vec2(0.0, 0.0),
            color: [1.0; 4], normal: vec4(0.0, 1.0, 0.0, flag) };
        let mut verts = Vec::new();
        let mut idx = Vec::new();
        let mut tiers = Vec::new();
        for t in 0..4u8 {
            for flag in [1.0f32, 5.0, 0.0] {
                let base = verts.len() as u16;
                verts.extend([mk(flag), mk(flag), mk(flag)]);
                idx.extend([base, base + 1, base + 2]);
                tiers.push(t);
            }
        }
        let mesh = Mesh::with_tiers(verts, idx, tiers, None);
        let mut out = Vec::new();
        let (ranges, _rb, tails, _tb) = partition_indices(&mesh, 0,
            (vec3(0.0, 0.0, 0.0), vec3(32.0, 2.0, 32.0)),
            &mut out);
        let mut seen: Vec<u32> = Vec::new();
        for t in 0..4 {
            // opak + alpha di rentang tier, non-cast di tail
            assert_eq!(ranges[t * 8].1 - ranges[t * 8].0, 3);
            assert_eq!(ranges[t * 8 + 4].1
                       - ranges[t * 8 + 4].0, 3);
            assert_eq!((0..4).map(|q| tails[t*4+q].1
                - tails[t*4+q].0).sum::<u32>(), 3);
            for &(rs, re) in &ranges[t * 8..t * 8 + 8] {
                seen.extend_from_slice(&out[rs as usize..re as usize]);
            }
            for q in 0..4 {
                seen.extend_from_slice(&out[tails[t*4+q].0
                    as usize..tails[t*4+q].1 as usize]);
            }
        }
        seen.sort_unstable();
        assert_eq!(seen, (0..36).collect::<Vec<u32>>());
    }
    #[test]
    fn scatter_kuadran_lewat_52_tidak_terkirim() {
        let b = (vec3(60.0, 0.0, 0.0), vec3(76.0, 1.0, 16.0));
        assert!(!scatter_quad_visible(b, Vec3::ZERO));
        assert!(scatter_quad_visible(b, vec3(10.0, 0.0, 8.0)));
        assert!(!scatter_quad_visible(
            (vec3(f32::MAX, 0.0, 0.0), vec3(f32::MIN, 0.0, 0.0)),
            Vec3::ZERO));
    }
    #[test]
    fn partisi_caster_kuadran_dan_cull_cascade() {
        // mesh 4 segitiga: opak barat, daun timur,
        // FX selatan, air utara; bounds 32x32
        let mk = |x: f32, z: f32, flag: f32| Vertex {
            position: vec3(x, 0.0, z), uv: Vec2::ZERO,
            color: [1.0; 4], normal: vec4(0.0, 1.0, 0.0, flag) };
        let verts = vec![
            mk(-10.0, -10.0, 1.0), mk(-9.0, -10.0, 1.0),
            mk(-10.0, -9.0, 1.0),
            mk(10.0, -10.0, 5.0), mk(11.0, -10.0, 5.0),
            mk(10.0, -9.0, 5.0),
            mk(-10.0, 10.0, 0.0), mk(-9.0, 10.0, 0.0),
            mk(-10.0, 11.0, 0.0),
            mk(10.0, 10.0, 4.0), mk(11.0, 10.0, 4.0),
            mk(10.0, 11.0, 4.0)];
        let mesh = Mesh::new(verts,
            (0..12u16).collect(), None);
        let bounds = (vec3(-16.0, 0.0, -16.0),
                      vec3(16.0, 4.0, 16.0));
        let mut out = Vec::new();
        let (ranges, rb, _tails, _tb) = partition_indices(&mesh, 100, bounds,
                                       &mut out);
        assert_eq!(out.len(), 12);
        // opak kuadran 0 (barat-utara), daun kuadran 1
        // (timur-utara) di rentang 4+1; FX+air ekor
        assert_eq!(ranges[0], (0, 3));
        assert_eq!(ranges[5], (3, 6));
        assert!(ranges.iter().enumerate()
            .all(|(i, r)| i == 0 || i == 5 || r.0 == r.1));
        assert_eq!(&out[0..3], &[100, 101, 102]);
        assert_eq!(&out[3..6], &[103, 104, 105]);
        // AABB rentang = segitiga nyata anggotanya
        assert_eq!(rb[0], (vec3(-10.0, 0.0, -10.0),
                           vec3(-9.0, 0.0, -9.0)));
        // segitiga greedy sebesar chunk: AABB rentangnya
        // menutupi chunk walau centroid di satu kuadran,
        // jadi cull cascade di sudut mana pun tidak
        // membuang caster tanah fokus
        let big = Mesh::new(vec![
            mk(0.0, 0.0, 16.0 + 128.0 + 6.0),
            mk(32.0, 0.0, 16.0 + 128.0 + 6.0),
            mk(0.0, 32.0, 16.0 + 128.0 + 6.0)],
            vec![0, 1, 2], None);
        let mut out2 = Vec::new();
        let (r2, rb2, _t2, _tb2) = partition_indices(&big, 0,
            (vec3(0.0, 0.0, 0.0), vec3(32.0, 2.0, 32.0)),
            &mut out2);
        let ri = r2.iter().position(|r| r.1 > r.0).unwrap();
        assert_eq!(rb2[ri], (vec3(0.0, 0.0, 0.0),
                             vec3(32.0, 0.0, 32.0)));
        assert!(cascade_caster_visible(rb2[ri].0, rb2[ri].1,
            vec3(2.0, 0.0, 30.0), vec3(0.0, 0.955, -0.298), 7.92));
        // kelas caster flag terkemas greedy
        assert_eq!(caster_class(16.0 + 128.0 + 6.0), 0);
        assert_eq!(caster_class(16.0 + 4.0 * 128.0 + 6.0), 2);
        assert_eq!(caster_class(16.0 + 5.0 * 128.0 + 6.0), 1);
        assert_eq!(caster_class(16.0 + 8.0 * 128.0 + 6.0), 2);
        // cull: kuadran jauh di luar cascade kecil,
        // kuadran pusat masuk; ldir rusak = terlihat
        let center = Vec3::ZERO;
        let ldir = vec3(0.5, 0.8, -0.3);
        assert!(cascade_caster_visible(
            vec3(-4.0, 0.0, -4.0), vec3(4.0, 4.0, 4.0),
            center, ldir, 11.0));
        assert!(!cascade_caster_visible(
            vec3(60.0, 0.0, 60.0), vec3(76.0, 4.0, 76.0),
            center, ldir, 11.0));
        assert!(cascade_caster_visible(
            vec3(60.0, 0.0, 60.0), vec3(76.0, 4.0, 76.0),
            center, Vec3::ZERO, 11.0));
        // shader: tap PCF hemat + alpha shadow flag 5/7
        assert!(SHADER.contains("let taps = select(4, 8"));
        assert!(SHADER.contains("flag > 6.5"));
        assert!(SHADER.contains("vs_blit"));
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

    #[test]
    fn binding_visibility_cocok_wgsl_semua_pipeline() {
        // Regresi log HP 2026-12-19: vs memakai
        // textureDimensions(tex) binding 1, layout lama
        // FRAGMENT saja -> create_render_pipeline panic.
        // Naga memvalidasi WGSL + memberi global yang
        // benar-benar dipakai tiap entry point; cocokkan
        // ke visibility layout utama dan shadow.
        let module = naga::front::wgsl::parse_str(&shader_source())
            .expect("WGSL parse");
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all())
            .validate(&module).expect("WGSL valid");
        // Regresi log HP 2026-12-19: struct U tumbuh
        // (origin floating origin) tetapi UNIFORM_SIZE/
        // min_binding_size tertinggal -> validation
        // create_render_pipeline "structure 1168 >
        // min_binding_size 1152". Ukuran Naga harus
        // persis UNIFORM_SIZE (semua layout/bind group
        // memakai konstanta yang sama).
        let u_ty = module.global_variables.iter()
            .find(|(_, v)| v.binding.as_ref()
                .is_some_and(|b| b.group == 0 && b.binding == 0))
            .map(|(_, v)| v.ty).expect("uniform binding 0");
        let (span, members) = match &module.types[u_ty].inner {
            naga::TypeInner::Struct { span, members } =>
                (*span, members),
            other => panic!("uniform bukan struct: {other:?}"),
        };
        assert_eq!(span as usize, UNIFORM_SIZE,
            "ukuran struct WGSL != UNIFORM_SIZE: {:?}",
            members.iter().map(|m| (m.name.clone(), m.offset))
                .collect::<Vec<_>>());
        // SEMUA member: offset Naga persis tabel offset
        // Rust U_OFFSETS (indeks f32 penulisan vals).
        // Regresi review: pad_t/local_mvp/local_params
        // dulu ditulis 3-4 float terlalu awal karena
        // align vec3 diabaikan.
        assert_eq!(members.len(), U_OFFSETS.len(),
            "jumlah member U berubah, perbarui U_OFFSETS");
        for (m, &(name, idx)) in members.iter().zip(U_OFFSETS) {
            assert_eq!(m.name.as_deref(), Some(name),
                "urutan member U berubah");
            assert_eq!(m.offset as usize, idx * 4,
                "offset {name} WGSL != vals[{idx}]");
        }
        let stage_of = |st: naga::ShaderStage| match st {
            naga::ShaderStage::Vertex =>
                wgpu::ShaderStages::VERTEX,
            naga::ShaderStage::Fragment =>
                wgpu::ShaderStages::FRAGMENT,
            naga::ShaderStage::Compute =>
                wgpu::ShaderStages::COMPUTE,
            _ => wgpu::ShaderStages::empty(),
        };
        // pipeline shadow: vs/vs_inst + fs_shadow/tanpa
        // fragment; sisanya layout utama.
        let shadow_eps = ["vs", "vs_inst", "fs_shadow"];
        for (i, ep) in module.entry_points.iter().enumerate() {
            let uses = &info.get_entry_point(i).global_uses;
            for (handle, var) in module.global_variables.iter() {
                if uses[handle.index()].is_empty() { continue; }
                let Some(rb) = &var.binding else { continue };
                assert_eq!(rb.group, 0, "{} group", ep.name);
                let vis = BINDING_VIS[rb.binding as usize];
                assert!(vis.contains(stage_of(ep.stage)),
                    "{} binding {} butuh {:?}, layout {:?}",
                    ep.name, rb.binding, ep.stage, vis);
                if shadow_eps.contains(&ep.name.as_str()) {
                    let svis = BINDING_VIS_SHADOW
                        .get(rb.binding as usize);
                    assert!(svis.is_some_and(
                        |v| v.contains(stage_of(ep.stage))),
                        "shadow {} binding {} di luar layout",
                        ep.name, rb.binding);
                }
            }
        }
    }
}
