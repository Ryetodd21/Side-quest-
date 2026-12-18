// Culling lengkap (skill performance-optimization: jangan
// kirim ke GPU yang tidak terlihat). Empat lapis:
// frustum (AABB/bola vs 6 bidang kamera), occlusion
// (raycast heightfield + AABB bangunan, konservatif:
// ragu = terlihat), small-object (diameter layar < 2 px),
// backface (pipeline wgpu, winding keluar di builder).
// Modul murni tanpa state supaya bisa dites regresi:
// objek yang salah hilang = bug visual, bukan optimasi.
use crate::platform::{vec3, Vec3};

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CullStats {
    pub(crate) frustum: usize,   // instance/range dibuang frustum
    pub(crate) occlusion: usize, // chunk/HLOD teroklusi gunung/bangunan
    pub(crate) small: usize,     // instance < 2 px di layar
    pub(crate) backface_tri: usize, // estimasi tri backface entitas
}

pub(crate) struct Frustum {
    // bidang (normal masuk, d): di dalam bila n.p + d >= 0
    planes: [(Vec3, f32); 6],
    pub(crate) pos: Vec3,
    pub(crate) fovy: f32, // radian
}

impl Frustum {
    pub(crate) fn new(pos: Vec3, target: Vec3, up: Vec3,
                      fovy: f32, aspect: f32,
                      z_near: f32, z_far: f32) -> Frustum {
        let fwd = (target - pos).normalize_or_zero();
        let right = fwd.cross(up).normalize_or_zero();
        let up2 = right.cross(fwd);
        let half_v = (fovy.max(0.01) / 2.0).min(1.5);
        let half_h = (half_v.tan() * aspect.max(0.1)).atan();
        let (sv, cv) = half_v.sin_cos();
        let (sh, ch) = half_h.sin_cos();
        // normal masuk tiap bidang sisi
        let side = [
            fwd * sh - right * ch, // kanan
            fwd * sh + right * ch, // kiri
            fwd * sv - up2 * cv,   // atas
            fwd * sv + up2 * cv,   // bawah
        ];
        let mut planes = [(Vec3::ZERO, 0.0); 6];
        for (i, n) in side.iter().enumerate() {
            planes[i] = (*n, -n.dot(pos));
        }
        planes[4] = (fwd, -fwd.dot(pos + fwd * z_near.max(0.0)));
        planes[5] = (-fwd, fwd.dot(pos + fwd * z_far.max(z_near)));
        Frustum { planes, pos, fovy }
    }

    // AABB terlihat bila sudut terjauh searah normal
    // (p-vertex) masih di dalam semua bidang + margin.
    pub(crate) fn aabb_visible(&self, lo: Vec3, hi: Vec3,
                               margin: f32) -> bool {
        if lo.x > hi.x || lo.y > hi.y || lo.z > hi.z {
            return false;
        }
        self.planes.iter().all(|&(n, d)| {
            let p = vec3(if n.x >= 0.0 { hi.x } else { lo.x },
                         if n.y >= 0.0 { hi.y } else { lo.y },
                         if n.z >= 0.0 { hi.z } else { lo.z });
            n.dot(p) + d >= -margin
        })
    }

    pub(crate) fn sphere_visible(&self, c: Vec3, r: f32,
                                 margin: f32) -> bool {
        self.planes.iter()
            .all(|&(n, d)| n.dot(c) + d >= -r - margin)
    }
}

/// Diameter objek di layar (px) dari jari-jari bola
/// pembungkus + jarak kamera. < 2 px = tidak terbaca
/// sebagai apa pun selain noise satu piksel.
pub(crate) fn screen_diameter_px(radius: f32, dist: f32,
                                 fovy: f32, height_px: f32) -> f32 {
    let d = dist.max(0.1);
    let half_h_world = d * (fovy.max(0.01) / 2.0).tan();
    (radius.max(0.0) / half_h_world) * height_px.max(1.0)
}

pub(crate) fn small_object(radius: f32, dist: f32, fovy: f32,
                           height_px: f32) -> bool {
    // dekat kamera tidak pernah dibuang: FX kecil di tangan
    // pemain (percik, gem) tetap tampil walau radius mungil
    dist > 12.0
        && screen_diameter_px(radius, dist, fovy, height_px) < 2.0
}

fn ray_aabb(cam: Vec3, dir: Vec3, lo: Vec3, hi: Vec3)
    -> Option<(f32, f32)> {
    let (mut t0, mut t1) = (0.0f32, f32::MAX);
    for (c, d, a, b) in [(cam.x, dir.x, lo.x, hi.x),
                         (cam.y, dir.y, lo.y, hi.y),
                         (cam.z, dir.z, lo.z, hi.z)] {
        if d.abs() < 1e-6 {
            if c < a || c > b { return None; }
        } else {
            let (mut ta, mut tb) = ((a - c) / d, (b - c) / d);
            if ta > tb { std::mem::swap(&mut ta, &mut tb); }
            t0 = t0.max(ta);
            t1 = t1.min(tb);
            if t0 > t1 { return None; }
        }
    }
    Some((t0, t1))
}

/// AABB target teroklusi penuh dari kamera? Semua titik
/// sampel atas target harus terhalang terrain (height_fn
/// None = tidak diketahui = tidak terhalang) atau AABB
/// bangunan. Konservatif: satu titik terlihat saja cukup
/// untuk menggambar. Target dekat (< 40 m) tidak pernah
/// dioklusi supaya tidak pop di sekitar pemain.
pub(crate) fn occluded(cam: Vec3, lo: Vec3, hi: Vec3,
                       height_fn: &dyn Fn(f32, f32) -> Option<f32>,
                       occluders: &[(Vec3, Vec3)]) -> bool {
    let center = (lo + hi) * 0.5;
    if (center - cam).length() < 40.0 { return false; }
    // 9 titik: sudut+tepi+tengah bidang atas, inset 10%
    let (ix, iz) = ((hi.x - lo.x) * 0.1, (hi.z - lo.z) * 0.1);
    let mut targets = [Vec3::ZERO; 9];
    let mut k = 0;
    for fz in [0.0f32, 0.5, 1.0] {
        for fx in [0.0f32, 0.5, 1.0] {
            targets[k] = vec3(
                lo.x + ix + (hi.x - lo.x - 2.0 * ix) * fx,
                hi.y,
                lo.z + iz + (hi.z - lo.z - 2.0 * iz) * fz);
            k += 1;
        }
    }
    targets.iter().all(|&t| {
        let to = t - cam;
        let dist = to.length();
        if dist < 1.0 { return false; }
        let dir = to / dist;
        // bangunan penghalang di antara kamera dan target
        for &(olo, ohi) in occluders {
            // bangunan yang memuat target bukan penghalang
            if t.x >= olo.x && t.x <= ohi.x
                && t.z >= olo.z && t.z <= ohi.z { continue; }
            if let Some((t0, _)) = ray_aabb(cam, dir, olo, ohi) {
                if t0 > 2.0 && t0 < dist - 4.0 { return true; }
            }
        }
        // terrain HZB-style: langkah march hierarkis
        // membesar 2->16 m seiring jarak (piramida kasar:
        // segmen jauh cukup sampel tengahnya; punggung
        // sempit yang terlewat = terlihat, konservatif).
        // Lewati 15% awal, berhenti 4 m sebelum target.
        let mut s = (dist * 0.15).max(4.0);
        while s < dist - 4.0 {
            let step = (s * 0.08).clamp(2.0, 16.0)
                .min(dist - 4.0 - s);
            let p = cam + dir * (s + step * 0.5);
            match height_fn(p.x, p.z) {
                Some(h) if h > p.y + 0.5 => return true,
                Some(_) => {}
                None => return false, // ragu = terlihat
            }
            s += step;
        }
        false
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cam() -> Frustum {
        Frustum::new(vec3(0.0, 2.0, 0.0), vec3(0.0, 2.0, 10.0),
                     Vec3::Y, 58.0f32.to_radians(), 16.0 / 9.0,
                     0.1, 200.0)
    }
    #[test]
    fn frustum_depan_terlihat_belakang_samping_jauh_hilang() {
        let f = cam();
        assert!(f.aabb_visible(vec3(-1.0, 0.0, 9.0),
                               vec3(1.0, 3.0, 11.0), 0.0));
        assert!(!f.aabb_visible(vec3(-1.0, 0.0, -11.0),
                                vec3(1.0, 3.0, -9.0), 0.0));
        assert!(!f.aabb_visible(vec3(90.0, 0.0, 9.0),
                                vec3(92.0, 3.0, 11.0), 0.0));
        assert!(!f.aabb_visible(vec3(-1.0, 0.0, 290.0),
                                vec3(1.0, 3.0, 310.0), 0.0));
        // AABB besar memotong frustum tetap terlihat
        assert!(f.aabb_visible(vec3(-50.0, -5.0, -50.0),
                               vec3(50.0, 30.0, 50.0), 0.0));
        assert!(f.sphere_visible(vec3(0.0, 2.0, 20.0), 1.0, 0.0));
        assert!(!f.sphere_visible(vec3(0.0, 2.0, -20.0), 1.0, 0.0));
    }
    #[test]
    fn small_object_hanya_jauh_dan_mungil() {
        let fovy = 58.0f32.to_radians();
        // kubus FX 0,1 m di 60 m: < 2 px pada 720p
        assert!(small_object(0.05, 60.0, fovy, 720.0));
        // orang 1,82 m di 60 m tetap terbaca
        assert!(!small_object(0.91, 60.0, fovy, 720.0));
        // dekat kamera tidak pernah dibuang
        assert!(!small_object(0.01, 5.0, fovy, 720.0));
        assert!(screen_diameter_px(0.91, 10.0, fovy, 720.0) > 50.0);
    }
    #[test]
    fn occlusion_gunung_dan_bangunan_konservatif() {
        let cam = vec3(0.0, 3.0, 0.0);
        let (lo, hi) = (vec3(-4.0, 0.0, 96.0), vec3(4.0, 4.0, 104.0));
        // datar: terlihat
        assert!(!occluded(cam, lo, hi, &|_, _| Some(0.0), &[]));
        // punggung gunung 30 m di tengah: teroklusi
        let hill = |_x: f32, z: f32| {
            Some(if (40.0..60.0).contains(&z) { 30.0 } else { 0.0 })
        };
        assert!(occluded(cam, lo, hi, &hill, &[]));
        // height tidak diketahui: konservatif terlihat
        assert!(!occluded(cam, lo, hi, &|_, _| None, &[]));
        // bangunan besar di depan target: teroklusi
        let occ = [(vec3(-10.0, 0.0, 40.0), vec3(10.0, 20.0, 50.0))];
        assert!(occluded(cam, lo, hi, &|_, _| Some(0.0), &occ));
        // bangunan kecil tidak menutup semua titik sampel
        let small = [(vec3(-1.0, 0.0, 40.0), vec3(1.0, 3.0, 42.0))];
        assert!(!occluded(cam, lo, hi, &|_, _| Some(0.0), &small));
        // HZB: query height jauh lebih sedikit dari march 2 m
        let n = std::cell::Cell::new(0usize);
        let flat = |_: f32, _: f32| { n.set(n.get() + 1); Some(0.0) };
        assert!(!occluded(cam, lo, hi, &flat, &[]));
        // march lama: 9 titik x ~40 langkah = ~360 query
        assert!(n.get() < 120, "query HZB {}", n.get());
        // target dekat tidak pernah dioklusi
        assert!(!occluded(cam, vec3(-4.0, 0.0, 16.0),
                          vec3(4.0, 4.0, 24.0), &hill, &occ));
    }
}
