fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match spike_wgpu::parse_cli(&args) {
        Ok(None) => spike_wgpu::run_windowed(),
        Ok(Some((frames, ppm))) => match spike_wgpu::headless(frames, &ppm) {
            Ok(line) => println!("{line}"),
            Err(e) => { eprintln!("headless gagal: {e}"); std::process::exit(1); }
        },
        Err(e) => { eprintln!("{e}"); std::process::exit(2); }
    }
}
