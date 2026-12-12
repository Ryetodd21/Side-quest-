#!/usr/bin/env python3
"""Regenerasi src/sfx_data.rs dari assets/sfx/sndNN.ogg.

Suara rekaman asli (CC0/CC-BY, kredit di SOUNDS.md) disimpan
sebagai base64 teks di source supaya repo bisa di-push lewat
snapshot teks (push menolak file biner) dan clone segar tetap
compile tanpa folder assets/. Folder assets/ sendiri lokal
saja (di-gitignore): taruh OGG hasil proses di assets/sfx/
dengan nama snd<indeks>.ogg, jalankan script ini, selesai.

    python3 tools/gen-sfx-data.py
"""
import base64
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT / "assets" / "sfx"
OUT = ROOT / "src" / "sfx_data.rs"


def fnv1a64(data: bytes) -> int:
    h = 0xCBF29CE484222325
    for b in data:
        h = ((h ^ b) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return h


def main() -> int:
    files = []
    for p in SRC.glob("snd*.ogg"):
        m = re.fullmatch(r"snd(\d+)\.ogg", p.name)
        if m:
            files.append((int(m.group(1)), p))
    if not files:
        print(f"tidak ada sndNN.ogg di {SRC}", file=sys.stderr)
        return 1
    files.sort()
    lines = [
        "// @generated oleh tools/gen-sfx-data.py — jangan edit tangan.",
        "// Suara rekaman asli CC0/CC-BY (kredit lengkap di SOUNDS.md)",
        "// sebagai base64 teks: repo snapshot teks menolak biner, dan",
        "// clone segar harus compile tanpa folder assets/. Regenerasi:",
        "// taruh OGG di assets/sfx/snd<indeks>.ogg lalu jalankan",
        "// `python3 tools/gen-sfx-data.py`. Kolom: (indeks suara,",
        "// checksum FNV-1a64 byte OGG asli, base64). Tes memverifikasi",
        "// hasil decode cocok checksum-nya.",
        "pub(crate) const SFX_B64: &[(usize, u64, &str)] = &[",
    ]
    total = 0
    for idx, path in files:
        data = path.read_bytes()
        total += len(data)
        b64 = base64.b64encode(data).decode()
        assert base64.b64decode(b64) == data
        chunks = [b64[i:i + 100] for i in range(0, len(b64), 100)]
        lines.append(f"    ({idx}, 0x{fnv1a64(data):016x}, concat!(")
        lines += [f'        "{c}",' for c in chunks]
        lines.append("    )),")
    lines.append("];")
    OUT.write_text("\n".join(lines) + "\n")
    print(f"{OUT}: {len(files)} suara, {total} byte OGG")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
