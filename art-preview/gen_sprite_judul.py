#!/usr/bin/env python3
# Preview sprite judul dense (Codixel): frame idle depan Muse/Hana
# 48x64 di-refine ke grid 96x128 (EPX cluster + rim kiri-atas +
# outline selektif 1px + bayangan bawah), dibandingkan frame lama
# pada latar langit/rumput judul. Cermin persis decode_title_atlas
# di src/sprites.rs.
import re, struct, zlib, pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
src = (ROOT / "src/sprites.rs").read_text()
pal = {}
for ch, nums in re.findall(r"\(b'(.)', \[([\d, ]+)\]\)", src):
    pal[ch] = tuple(int(n) for n in nums.split(","))
frames = re.findall(r'"([0-9A-Za-z./]+)", // (\w+)', src)
by_name = dict((name, data) for data, name in frames)

def decode(data, w=48, h=64):
    px = [(0, 0, 0, 0)] * (w * h)
    for y, row in enumerate(data.split("/")):
        if y >= h: break
        x = num = 0
        for c in row:
            if c.isdigit():
                num = num * 10 + int(c)
            else:
                if c != "." and c in pal:
                    for k in range(min(num, w - x)):
                        px[y * w + x + k] = pal[c]
                x = min(w, x + num); num = 0
    return px

def refine(px, w=48, h=64):
    # EPX/Scale2x: tiap piksel -> 2x2, sudut diagonal dihaluskan
    # hanya bila tetangga ortogonal cocok (cluster tetap tegas).
    def at(x, y):
        x = min(max(x, 0), w - 1); y = min(max(y, 0), h - 1)
        return px[y * w + x]
    dw, dh = w * 2, h * 2
    out = [(0, 0, 0, 0)] * (dw * dh)
    for y in range(h):
        for x in range(w):
            p, a, b, c, d = at(x, y), at(x, y - 1), at(x + 1, y), at(x - 1, y), at(x, y + 1)
            e = [p, p, p, p]
            if c == a and c != d and a != b: e[0] = a
            if a == b and a != c and b != d: e[1] = b
            if d == c and d != b and c != a: e[2] = c
            if b == d and b != a and d != c: e[3] = d
            for i, col in enumerate(e):
                out[(2 * y + i // 2) * dw + 2 * x + i % 2] = col
    # poles Codixel grid dense: rim hangat tepi atas/kiri,
    # bayangan ungu-biru tepi bawah, outline selektif 1px dense
    src2 = list(out)
    def at2(x, y):
        if x < 0 or y < 0 or x >= dw or y >= dh: return (0, 0, 0, 0)
        return src2[y * dw + x]
    for y in range(dh):
        for x in range(dw):
            p = at2(x, y)
            if p[3] == 0:
                if any(at2(x + dx, y + dy)[3] for dx, dy in
                       ((1, 0), (-1, 0), (0, 1), (0, -1))):
                    out[y * dw + x] = (24, 20, 38, 255)
                continue
            if at2(x, y - 1)[3] == 0 or at2(x - 1, y)[3] == 0:
                out[y * dw + x] = (min(255, int(p[0] * 1.14) + 8),
                                   min(255, int(p[1] * 1.10) + 4),
                                   min(255, int(p[2] * 1.02)), 255)
            elif at2(x, y + 1)[3] == 0:
                out[y * dw + x] = (int(p[0] * 0.78), int(p[1] * 0.76),
                                   min(255, int(p[2] * 0.92) + 10), 255)
    return out, dw, dh

def png(path, w, h, px):
    raw = b"".join(b"\x00" + b"".join(struct.pack("4B", *px[y * w + x])
                   for x in range(w)) for y in range(h))
    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(
            ">I", zlib.crc32(t + d) & 0xffffffff)
    data = (b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b""))
    pathlib.Path(path).write_bytes(data)

# lembar preview: lama 2x | dense 2x per hero, latar judul
heroes = [decode(by_name["muse_front_idle"]), decode(by_name["hana_front_idle"])]
dense = [refine(p) for p in heroes]
W, H = 2 * (96 + 192) + 50, 256 + 20
sheet = [(0, 0, 0, 255)] * (W * H)
for y in range(H):
    f = y / H
    col = (int(90 + 90 * f), int(140 + 40 * f), int(220 - 60 * f), 255) \
        if f < 0.82 else (61, 148, 66, 255)
    for x in range(W):
        sheet[y * W + x] = col
def blit(px, w, h, ox, oy, scale):
    for y in range(h):
        for x in range(w):
            p = px[y * w + x]
            if p[3] == 0: continue
            for dy in range(scale):
                for dx in range(scale):
                    sheet[(oy + y * scale + dy) * W + ox + x * scale + dx] = p
blit(heroes[0], 48, 64, 10, 138, 2)
blit(dense[0][0], 96, 128, 116, 10, 2)
blit(heroes[1], 48, 64, 318, 138, 2)
blit(dense[1][0], 96, 128, 424, 10, 2)
png(ROOT / "art-preview/sprite-judul.png", W, H, sheet)
for name, (px, dw, dh) in zip(("muse", "hana"), dense):
    cols = {p for p in px if p[3]}
    print(name, dw, dh, "warna", len(cols), "piksel isi",
          sum(1 for p in px if p[3]))
print("preview", W, H)
