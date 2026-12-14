fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--headless") {
        let frames: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(120);
        let ppm = args.get(3).map(String::as_str).unwrap_or("spike-wgpu.ppm");
        match spike_wgpu::headless(frames, ppm) {
            Ok(line) => println!("{line}"),
            Err(e) => { eprintln!("headless gagal: {e}"); std::process::exit(1); }
        }
    } else {
        spike_wgpu::run_windowed();
    }
}
