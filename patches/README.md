# Patch lokal

`miniquad/` adalah salinan crate miniquad 0.4.11 dengan patch Muse N One
(2026-12-12), di-wire lewat `[patch.crates-io]` di Cargo.toml root supaya
ikut repo (vendor/ tidak ikut push).

Patch-nya: `send_message` di `src/native/android.rs` tidak panic saat
sender belum ada / receiver thread render sudah mati. Panic di callback
JNI `extern "C"` (surfaceOnTouch) memicu abort proses di HP; pesan kini
dibuang. Fase sentuh asing juga diabaikan. `src/lib.rs` menambah
`#![allow(...)]` untuk warning upstream yang muncul karena path dep.

Upgrade miniquad: salin ulang crate versi baru ke sini, terapkan ulang
patch send_message, sesuaikan versi di Cargo.toml patch bila perlu.
