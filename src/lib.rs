// Target cdylib Android: isi game sama persis dengan bin (src/main.rs).
// Di host Linux lib tidak punya entry (android_main cfg Android),
// jadi dead-code di target ini bukan temuan.
#![allow(dead_code)]
include!("main.rs");
