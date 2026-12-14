# Patch lokal

`miniquad/` adalah salinan crate miniquad 0.4.11 dengan patch Muse N One
(2026-12-12), di-wire lewat `[patch.crates-io]` di Cargo.toml root supaya
ikut repo (vendor/ tidak ikut push).

Patch-nya: `send_message` di `src/native/android.rs` tidak panic saat
sender belum ada / receiver thread render sudah mati. Panic di callback
JNI `extern "C"` (surfaceOnTouch) memicu abort proses di HP; pesan kini
dibuang. Fase sentuh asing juga diabaikan. `src/lib.rs` menambah
`#![allow(...)]` untuk warning upstream yang muncul karena path dep.

Patch input Android: `BUTTON_*` gamepad dipetakan ke sentinel
F13..F24 (`keycodes.rs`), bukan tombol bawaan aksi, supaya game
menerjemahkannya ke bit gamepad sendiri (rebind keyboard tidak
menggeser aksi pad, capture bisa menolak tombol pad, B = kembali
di menu). `MainActivity.onKey` meneruskan `getRepeatCount() > 0`
sebagai flag repeat ke `surfaceOnKeyDown(keycode, repeat)`, dan
`onBackPressed` meneruskan KEYCODE_BACK ke native (batal/kembali
di game) alih-alih keluar aplikasi.

Upgrade miniquad: salin ulang crate versi baru ke sini, terapkan ulang
patch send_message + input Android di atas, sesuaikan versi di
Cargo.toml patch bila perlu.
