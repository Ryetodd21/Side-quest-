// Loader data gaya resource pack, ditulis ulang di Rust:
// parser `.properties` (key=value, komentar #/!) seperti
// format OptiFine/Polytone yang dipakai pack Minecraft
// Java Edition, tanpa Java/JVM/runtime Minecraft dan
// tanpa aset/kode pack mana pun (lisensi pack sumber
// tidak disertakan, jadi tabel di bawah orisinal milik
// game ini). GLSL fsh/vsh pack diterjemahkan perilakunya
// ke WGSL engine sendiri (wgpu_render.rs): goyang daun,
// kilau air, emissive malam.
use std::collections::HashMap;
use std::sync::OnceLock;

/// Parse teks properties: baris kosong/komentar dilewati,
/// `key=value` atau `key:value`, spasi dirapikan, kunci
/// terakhir menang. Baris rusak dilewati, tidak panic.
pub(crate) fn parse_properties(text: &str)
    -> HashMap<String, String> {
    let mut out = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#')
            || line.starts_with('!') {
            continue;
        }
        let Some((k, v)) = line.split_once(['=', ':']) else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim());
        if !k.is_empty() {
            out.insert(k.to_string(), v.to_string());
        }
    }
    out
}

/// Tabel material orisinal format properties: nama sel
/// atlas -> flag shader (lihat render3d::material_flag).
const MATERIAL_PROPERTIES: &str = "\
# flag: 2 specular, 4 air, 5 goyang angin, 6 emissive
blade=2\ngem=2\nshield=2\ngoldtrim=2\nslime=2\n\
water=4\nfalls=4\n\
leaf=5\nleaf_light=5\nteak_leaf=5\npine_leaf=5\n\
mango_leaf=5\nbamboo_leaf=5\nbush=5\nflower=5\ntuft=5\n\
crop=5\nwindow=6\nwindow_shutter=6\nwindow_arch=6\nflame=0\nember=0\n";

pub(crate) fn material_flag_table()
    -> &'static HashMap<String, f32> {
    static TABLE: OnceLock<HashMap<String, f32>> =
        OnceLock::new();
    TABLE.get_or_init(|| parse_properties(MATERIAL_PROPERTIES)
        .into_iter()
        .filter_map(|(k, v)| v.parse::<f32>().ok()
            .filter(|f| f.is_finite() && (0.0..=6.0).contains(f))
            .map(|f| (k, f)))
        .collect())
}

pub(crate) fn flag_for_name(name: &str) -> Option<f32> {
    material_flag_table().get(name).copied()
}
