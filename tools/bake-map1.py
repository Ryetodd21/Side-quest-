#!/usr/bin/env python3
"""Fase 2 pipeline OSM/DEM -> src/map1_data.rs (bake sector).
Sumber: OSM Overpass bbox Fase0 (ODbL, (c) OpenStreetMap
contributors) + Copernicus DEM GLO-30 tile N00 E122/E123
(atribusi DLR/Airbus/Copernicus). Input di /tmp/map1:
osm.json + Copernicus_DSM_COG_10_N00_00_E12{2,3}_00_DEM.tif
Output: height grid 16m, class grid 2m (jalan/air),
bangunan AABB terurut sector, laporan validator JSON,
preview perbandingan. Jalankan manual saat data diperbarui;
hasil bake ikut repo (database turunan OSM: ODbL)."""
import base64, json, math, os
from PIL import Image, ImageDraw
import numpy as np

ROOT = os.path.join(os.path.dirname(__file__), "..")
SRC = os.environ.get("MAP1_SRC", "/tmp/map1")
W, H = 12000, 9000
X_MIN, Y_MIN = -6894, -4326
# tile -> lon/lat: origin dermaga (0.6175,123.0), 1 tile=1m
def lonlat(x, y):
    return 123.0 + x / 111195.0, 0.6175 - y / 110574.0
def tile(lon, lat):
    return (lon - 123.0) * 111195.0, (0.6175 - lat) * 110574.0

osm = json.load(open(os.path.join(SRC, "osm.json")))
els = osm["elements"]
print("osm timestamp", osm["osm3s"]["timestamp_osm_base"], "elements", len(els))

# --- class grid 2m: 0 kosong 1 trunk 2 jalan 3 gang 4 air
CW, CH = W // 2, H // 2
cls = Image.new("L", (CW, CH), 0)
dc = ImageDraw.Draw(cls)
def cpt(lon, lat):
    x, y = tile(lon, lat)
    return ((x - X_MIN) / 2.0, (y - Y_MIN) / 2.0)
# air dulu (jalan di atasnya = jembatan)
n_water = 0
for e in els:
    t = e.get("tags", {})
    if e["type"] == "relation" and t.get("natural") == "water":
        # outer = segmen way terbuka: jahit ujung-ke-ujung
        # jadi ring tertutup dulu, baru fill; inner sesudahnya
        segs = []
        for m in e.get("members", []):
            g = m.get("geometry") or []
            if m.get("role") != "inner" and len(g) > 1:
                segs.append([cpt(p["lon"], p["lat"]) for p in g])
        while segs:
            ring = segs.pop()
            grew = True
            while grew and ring[0] != ring[-1]:
                grew = False
                for i, seg in enumerate(segs):
                    if seg[0] == ring[-1]:
                        ring += seg[1:]; segs.pop(i); grew = True; break
                    if seg[-1] == ring[-1]:
                        ring += seg[-2::-1]; segs.pop(i); grew = True; break
            if len(ring) > 2:
                dc.polygon(ring, fill=4); n_water += 1
        for m in e.get("members", []):
            g = m.get("geometry") or []
            if m.get("role") == "inner" and len(g) > 2:
                dc.polygon([cpt(p["lon"], p["lat"]) for p in g], fill=0)
                n_water += 1
    elif e["type"] == "way" and t.get("natural") in ("water", "wetland"):
        g = e.get("geometry") or []
        if len(g) > 2:
            dc.polygon([cpt(p["lon"], p["lat"]) for p in g], fill=4); n_water += 1
    elif e["type"] == "way" and "waterway" in t:
        g = e.get("geometry") or []
        if len(g) > 1:
            wdt = 5 if t["waterway"] == "river" else 3  # 10m/6m di grid 2m
            dc.line([cpt(p["lon"], p["lat"]) for p in g], fill=4, width=wdt)
            n_water += 1
ROAD = {"trunk": (1, 4), "trunk_link": (1, 3), "primary": (1, 4),
        "secondary": (2, 3), "tertiary": (2, 3), "residential": (2, 2),
        "unclassified": (2, 2), "service": (3, 1), "living_street": (3, 1),
        "track": (3, 1), "path": (3, 1), "footway": (3, 1),
        "construction": (3, 1)}
n_road = 0; road_km = 0.0
for e in els:
    t = e.get("tags", {})
    if e["type"] != "way" or "highway" not in t:
        continue
    g = e.get("geometry") or []
    if len(g) < 2:
        continue
    code, wdt = ROAD.get(t["highway"], (3, 1))
    pts = [cpt(p["lon"], p["lat"]) for p in g]
    dc.line(pts, fill=code, width=wdt); n_road += 1
    for a, b in zip(g, g[1:]):
        road_km += math.hypot((b["lon"] - a["lon"]) * 111.195,
                              (b["lat"] - a["lat"]) * 110.574)
cls_a = np.array(cls)

# --- bangunan AABB terurut sector 256m
buildings = []
for e in els:
    t = e.get("tags", {})
    if e["type"] != "way" or "building" not in t:
        continue
    g = e.get("geometry") or []
    if len(g) < 3:
        continue
    pts = [tile(p["lon"], p["lat"]) for p in g]
    xs = [p[0] for p in pts]; ys = [p[1] for p in pts]
    x0, y0 = int(min(xs)), int(min(ys))
    w = max(3, min(40, int(max(xs)) - x0)); h = max(3, min(40, int(max(ys)) - y0))
    if not (X_MIN <= x0 < X_MIN + W and Y_MIN <= y0 < Y_MIN + H):
        continue
    kind = 6 if t["building"] in ("mosque", "school", "hospital",
           "government", "university") else 5  # TK_LANDMARK/TK_HOUSE
    buildings.append((x0, y0, w, h, kind))
def sector_id(x, y):
    return ((y - Y_MIN) // 256) * 47 + (x - X_MIN) // 256
buildings.sort(key=lambda b: (sector_id(b[0], b[1]), b[1], b[0]))

# --- DEM Copernicus GLO-30: grid tinggi 16m, median 5x5 (DSM kota)
dems = {}
for lon0 in (122, 123):
    im = Image.open(os.path.join(
        SRC, f"Copernicus_DSM_COG_10_N00_00_E{lon0}_00_DEM.tif"))
    dems[lon0] = np.array(im)
def dem_at(lon, lat):
    lon0 = 122 if lon < 123 else 123
    a = dems[lon0]
    px = int((lon - lon0) * 3600); py = int((1.0 - lat) * 3600)
    px = max(0, min(3599, px)); py = max(0, min(3599, py))
    patch = a[max(0, py - 2):py + 3, max(0, px - 2):px + 3]
    v = float(np.median(patch))
    return v if math.isfinite(v) else 0.0
STEP = 16
HW, HH = W // STEP + 1, H // STEP + 1
height = np.zeros((HH, HW), dtype=np.int16)
for gy in range(HH):
    for gx in range(HW):
        x = X_MIN + gx * STEP; y = Y_MIN + gy * STEP
        lon, lat = lonlat(x, y)
        m = dem_at(lon, lat)
        # danau: permukaan 0; DSM di atas air dibuang
        cx = min(CW - 1, max(0, (x - X_MIN) // 2))
        cy = min(CH - 1, max(0, (y - Y_MIN) // 2))
        if cls_a[cy, cx] == 4:
            m = min(m, 0.0)
        height[gy, gx] = int(round(max(-2.0, min(600.0, m)) / 0.45))

# --- encode: varint delta height, RLE class, biner bangunan
def varint(n):
    out = bytearray()
    while True:
        b = n & 0x7f; n >>= 7
        if n:
            out.append(b | 0x80)
        else:
            out.append(b); return bytes(out)
def lz(data):
    # LZ77 token varint: genap=literal run, ganjil=match
    # (len-4, offset). Decoder: pcg::lz_decode.
    out = bytearray(); i = 0; lit = 0; table = {}
    def flush(end):
        nonlocal lit
        if end > lit:
            out.extend(varint((end - lit) << 1))
            out.extend(data[lit:end])
    while i < len(data) - 2:
        key = data[i:i + 3]; best = (0, 0)
        for j in table.get(key, [])[-4:]:
            if i - j > 65535:
                continue
            l = 0
            while i + l < len(data) and data[j + l] == data[i + l] and l < 258:
                l += 1
            if l > best[0]:
                best = (l, j)
        table.setdefault(key, []).append(i)
        if best[0] >= 4:
            flush(i); l, j = best
            out.extend(varint(((l - 4) << 1) | 1))
            out.extend(varint(i - j))
            i += l; lit = i
        else:
            i += 1
    flush(len(data)); return bytes(out)
def zig(n):
    return (n << 1) ^ (n >> 63) if n >= 0 else ((-n << 1) - 1)
hb = bytearray(); prev = 0
for v in height.ravel():
    hb += varint(zig(int(v) - prev)); prev = int(v)
cb = bytearray(); flat = cls_a.ravel()
run = 1
for i in range(1, len(flat) + 1):
    if i < len(flat) and flat[i] == flat[i - 1] and run < 100000:
        run += 1
    else:
        cb += varint(run); cb.append(int(flat[i - 1])); run = 1
bb = bytearray()
for x, y, w, h, k in buildings:
    bb += (x - X_MIN).to_bytes(2, "little")
    bb += (y - Y_MIN).to_bytes(2, "little")
    bb += bytes([w, h, k])
def b64_lines(data):
    s = base64.b64encode(bytes(data)).decode()
    return ",\n".join('    "%s"' % s[i:i + 100] for i in range(0, len(s), 100))

# --- validator
from collections import deque
# BFS jalan/air-darat di grid class 2m dari dermaga (0,0)
sx, sy = (0 - X_MIN) // 2, (0 - Y_MIN) // 2
# cari sel jalan terdekat dermaga
best = None
for r in range(0, 800):
    for dy in range(-r, r + 1):
        for dx in (-r, r):
            x, y = sx + dx, sy + dy
            if 0 <= x < CW and 0 <= y < CH and cls_a[y, x] in (1, 2, 3):
                best = (x, y); break
        if best: break
    if best: break
seen = np.zeros((CH, CW), bool); dq = deque([best]); seen[best[1], best[0]] = True
while dq:
    x, y = dq.popleft()
    for dx, dy in ((1,0),(-1,0),(0,1),(0,-1),(1,1),(1,-1),(-1,1),(-1,-1)):
        nx, ny = x + dx, y + dy
        if 0 <= nx < CW and 0 <= ny < CH and not seen[ny, nx] \
                and cls_a[ny, nx] in (1, 2, 3):
            seen[ny, nx] = True; dq.append((nx, ny))
road_cells = int(np.isin(cls_a, [1, 2, 3]).sum())
reach = int(seen.sum())
nodes = {"Limboto": (-2626, -1072), "Kayubulan": (-2295, -648),
         "PentadioBarat": (1002, -181), "TelagaBiru": (3240, 1252)}
node_reach = {}
for name, (x, y) in nodes.items():
    cx, cy = (x - X_MIN) // 2, (y - Y_MIN) // 2
    node_reach[name] = bool(seen[max(0, cy - 60):cy + 61,
                                 max(0, cx - 60):cx + 61].any())
report = {
    "osm_timestamp": osm["osm3s"]["timestamp_osm_base"],
    "bbox": [0.5750, 122.9380, 0.6564, 123.0460],
    "roads_way": n_road, "road_km": round(road_km, 1),
    "water_elem": n_water, "buildings": len(buildings),
    "height_grid": [HW, HH], "height_m_min": float(height.min() * 0.45),
    "height_m_max": float(height.max() * 0.45),
    "class_cells": {str(k): int((cls_a == k).sum()) for k in range(5)},
    "road_reachable_frac": round(reach / max(road_cells, 1), 4),
    "node_reachable": node_reach,
    "bytes": {"height_lz": len(lz(bytes(hb))), "class_lz": len(lz(bytes(cb))), "buildings": len(bb)},
    "attribution": "(c) OpenStreetMap contributors (ODbL 1.0); "
                   "Copernicus DEM GLO-30 (DLR/Airbus/Copernicus)",
}
assert len(buildings) > 30000, buildings
assert road_km > 500
assert all(node_reach.values()), node_reach
json.dump(report, open(os.path.join(ROOT, "map-reference",
          "bake-map1-report.json"), "w"), indent=1)
print(json.dumps(report, indent=1))

out = f'''// @generated tools/bake-map1.py -- JANGAN edit manual.
// Bake Fase 2: OSM (c) OpenStreetMap contributors, ODbL 1.0
// (database turunan ini ODbL) + Copernicus DEM GLO-30
// (DLR/Airbus/Copernicus). Bbox Fase0 12x9 km, 1 tile=1 m.
// Height grid 16 m (level 0,45 m, delta-varint), class grid
// 2 m RLE (0 kosong 1 trunk 2 jalan 3 gang 4 air), bangunan
// AABB 7 B/buah terurut sector 256 m (index biner).
pub(crate) const MAP1_BAKE_OSM_TS: &str = "{report["osm_timestamp"]}";
pub(crate) const MAP1_HEIGHT_W: usize = {HW};
pub(crate) const MAP1_CLASS_W: usize = {CW};
pub(crate) const MAP1_BUILDINGS: usize = {len(buildings)};
pub(crate) const MAP1_HEIGHT_B64: &str = concat!(
{b64_lines(lz(bytes(hb)))});
pub(crate) const MAP1_CLASS_B64: &str = concat!(
{b64_lines(lz(bytes(cb)))});
pub(crate) const MAP1_BUILDINGS_B64: &str = concat!(
{b64_lines(bb)});
'''
open(os.path.join(ROOT, "src", "map1_data.rs"), "w").write(out)
print("wrote src/map1_data.rs", len(out))

# preview perbandingan: kiri analitik skematik, kanan bake nyata
prev = Image.new("RGB", (1280, 560), (18, 24, 30))
dp = ImageDraw.Draw(prev)
try:
    from PIL import ImageFont
    F = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 24)
    f = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 16)
except Exception:
    F = f = None
dp.text((30, 16), "FASE 1 ANALITIK (aproksimasi)", font=F, fill=(232, 200, 120))
dp.text((660, 16), "FASE 2 BAKE OSM/DEM NYATA", font=F, fill=(140, 230, 170))
# analitik: elips danau + jalan lurus node
def ax(x, y):
    return (30 + (x - X_MIN) / W * 590, 60 + (y - Y_MIN) / H * 440)
dp.rectangle([30, 60, 620, 500], fill=(38, 74, 46))
lx0, ly0 = ax(-3750, 90); lx1, ly1 = ax(1480, 4674)
dp.ellipse([lx0, ly0, lx1, ly1], fill=(50, 110, 170))
for a, b in [((-6894, -900), (-2626, -1072)), ((-2626, -1072), (1002, -181)),
             ((1002, -181), (3240, 1252)), ((-2626, -1072), (-3600, -4326)),
             ((1002, -181), (1750, -1550)), ((1750, -1550), (3600, -2400))]:
    dp.line([ax(*a), ax(*b)], fill=(230, 220, 190), width=3)
for name, (x, y) in nodes.items():
    px, py = ax(x, y)
    dp.ellipse([px - 5, py - 5, px + 5, py + 5], fill=(255, 220, 130))
    dp.text((px + 8, py - 8), name, font=f, fill=(255, 240, 200))
# bake: class + height shading
small = cls.resize((590, 440), Image.NEAREST)
pal = {0: (38, 74, 46), 1: (245, 240, 220), 2: (215, 205, 180),
       3: (170, 160, 140), 4: (50, 110, 170)}
arr = np.array(small)
rgb = np.zeros((440, 590, 3), np.uint8)
for k, c in pal.items():
    rgb[arr == k] = c
prev.paste(Image.fromarray(rgb), (660, 60))
for name, (x, y) in nodes.items():
    px = 660 + (x - X_MIN) / W * 590; py = 60 + (y - Y_MIN) / H * 440
    dp.ellipse([px - 5, py - 5, px + 5, py + 5], fill=(255, 220, 130))
    dp.text((px + 8, py - 8), name, font=f, fill=(255, 240, 200))
dp.text((30, 516), "Jalan lurus antar-node, danau elips, bukit noise",
        font=f, fill=(200, 215, 235))
dp.text((660, 516), f"{n_road} way jalan {road_km:.0f} km, {len(buildings)} bangunan, DEM GLO-30",
        font=f, fill=(200, 235, 210))
prev.save(os.path.join(ROOT, "art-preview", "fase2-bake-osm-dem-preview.png"))
print("preview saved")
