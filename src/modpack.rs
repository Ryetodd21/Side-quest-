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

// --- Adaptasi format pack yang relevan, parser murni Rust ---
// Model JSON Minecraft (elements from/to + uv per muka),
// JEM OptiFine (models[].boxes + textureOffset), CTM/CIT
// properties, dan rect sprite GUI. Tanpa aset pack: parser
// ini memetakan data ke voxel/atlas game sendiri; geometri
// penuh Minecraft tidak dibangun (tidak ada sistem UV/rig
// Minecraft di game ini, siluet + UV saja yang relevan).

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ModelBox {
    pub(crate) from: [f32; 3], pub(crate) to: [f32; 3],
    pub(crate) uv: [f32; 4], // u0 v0 u1 v1 (0..16 gaya pack)
}
fn json_nums_after(text: &str, key: &str, n: usize) -> Vec<f32> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find(key) {
        let tail = &rest[i + key.len()..];
        let Some(b) = tail.find('[') else { break };
        let Some(e) = tail[b..].find(']') else { break };
        let nums: Vec<f32> = tail[b + 1..b + e].split(',')
            .filter_map(|t| t.trim().parse::<f32>().ok())
            .filter(|v| v.is_finite()).collect();
        if nums.len() >= n { out.extend_from_slice(&nums[..n]); }
        rest = &tail[b + e..];
    }
    out
}
/// Elemen model JSON -> kotak voxel ternormalisasi 0..1.
pub(crate) fn parse_model_json(text: &str) -> Vec<ModelBox> {
    let froms = json_nums_after(text, "\"from\"", 3);
    let tos = json_nums_after(text, "\"to\"", 3);
    let uvs = json_nums_after(text, "\"uv\"", 4);
    let n = (froms.len() / 3).min(tos.len() / 3).min(64);
    (0..n).map(|i| {
        let f = [froms[i * 3] / 16.0, froms[i * 3 + 1] / 16.0,
                 froms[i * 3 + 2] / 16.0];
        let t = [tos[i * 3] / 16.0, tos[i * 3 + 1] / 16.0,
                 tos[i * 3 + 2] / 16.0];
        let uv = if uvs.len() >= (i + 1) * 4 {
            [uvs[i * 4], uvs[i * 4 + 1], uvs[i * 4 + 2],
             uvs[i * 4 + 3]]
        } else { [0.0, 0.0, 16.0, 16.0] };
        ModelBox { from: f, to: t, uv }
    }).collect()
}
/// Kotak JEM: coordinates [x,y,z,w,h,d] + textureOffset.
pub(crate) fn parse_jem(text: &str) -> Vec<ModelBox> {
    let coords = json_nums_after(text, "\"coordinates\"", 6);
    let offs = json_nums_after(text, "\"textureOffset\"", 2);
    let n = (coords.len() / 6).min(64);
    (0..n).map(|i| {
        let c = &coords[i * 6..i * 6 + 6];
        let (u, v) = if offs.len() >= (i + 1) * 2 {
            (offs[i * 2], offs[i * 2 + 1])
        } else { (0.0, 0.0) };
        ModelBox {
            from: [c[0] / 16.0, c[1] / 16.0, c[2] / 16.0],
            to: [(c[0] + c[3]) / 16.0, (c[1] + c[4]) / 16.0,
                 (c[2] + c[5]) / 16.0],
            uv: [u, v, u + c[3].abs(), v + c[4].abs()],
        }
    }).collect()
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CtmRule {
    pub(crate) method: String, pub(crate) tiles: Vec<String>,
    pub(crate) connect: String,
}
pub(crate) fn parse_ctm(text: &str) -> Option<CtmRule> {
    let p = parse_properties(text);
    let tiles: Vec<String> = p.get("tiles")?
        .split_whitespace().map(str::to_string).collect();
    if tiles.is_empty() { return None; }
    Some(CtmRule {
        method: p.get("method").cloned()
            .unwrap_or_else(|| "ctm".into()),
        tiles,
        connect: p.get("connect").cloned()
            .unwrap_or_else(|| "block".into()),
    })
}
/// Indeks tile CTM random deterministik per posisi dunia:
/// variasi permukaan tanpa draw call tambahan.
pub(crate) fn ctm_random_index(x: i32, y: i32, n: usize) -> usize {
    if n <= 1 { return 0; }
    let mut h = (x as u32).wrapping_mul(0x9E3779B1)
        ^ (y as u32).wrapping_mul(0x85EBCA6B);
    h ^= h >> 13; h = h.wrapping_mul(0xC2B2AE35); h ^= h >> 16;
    (h as usize) % n
}
/// CIT: type=item + items=... + texture=... -> pasangan.
pub(crate) fn parse_cit(text: &str) -> Option<(String, String)> {
    let p = parse_properties(text);
    if p.get("type").map(String::as_str) != Some("item") {
        return None;
    }
    Some((p.get("items")?.clone(), p.get("texture")?.clone()))
}
/// Rect sprite GUI gaya pack (x,y,w,h dalam piksel sheet)
/// -> UV ternormalisasi; di luar sheet = None.
pub(crate) fn gui_sprite_uv(sheet: (f32, f32), rect: [f32; 4])
    -> Option<[f32; 4]> {
    let (sw, sh) = sheet;
    if sw <= 0.0 || sh <= 0.0 || rect[2] <= 0.0 || rect[3] <= 0.0
        || rect[0] < 0.0 || rect[1] < 0.0
        || rect[0] + rect[2] > sw || rect[1] + rect[3] > sh {
        return None;
    }
    Some([rect[0] / sw, rect[1] / sh,
          (rect[0] + rect[2]) / sw, (rect[1] + rect[3]) / sh])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parser_model_jem_ctm_cit_gui() {
        let m = parse_model_json(
            r#"{"elements":[{"from":[0,0,0],"to":[16,8,16],
               "faces":{"up":{"uv":[0,0,16,16]}}}]}"#);
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].to, [1.0, 0.5, 1.0]);
        let j = parse_jem(
            r#"{"models":[{"boxes":[{"coordinates":
               [-8,0,-8,16,14,16],"textureOffset":[0,19]}]}]}"#);
        assert_eq!(j.len(), 1);
        assert_eq!(j[0].uv, [0.0, 19.0, 16.0, 33.0]);
        let c = parse_ctm("method=random\ntiles=0 1 2\n").unwrap();
        assert_eq!(c.tiles.len(), 3);
        assert_eq!(ctm_random_index(3, 4, 3),
                   ctm_random_index(3, 4, 3));
        assert!(ctm_random_index(-5, 9, 4) < 4);
        assert_eq!(parse_cit("type=item\nitems=sword\ntexture=a/b\n"),
                   Some(("sword".into(), "a/b".into())));
        assert!(parse_cit("type=armor\nitems=x\ntexture=y\n").is_none());
        assert_eq!(gui_sprite_uv((256.0, 256.0),
                                  [0.0, 0.0, 128.0, 64.0]),
                   Some([0.0, 0.0, 0.5, 0.25]));
        assert!(gui_sprite_uv((256.0, 256.0),
                              [200.0, 0.0, 128.0, 64.0]).is_none());
        assert!(parse_model_json("rusak").is_empty());
    }
}
