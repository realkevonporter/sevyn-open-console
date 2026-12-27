//! Print profiles + economics. Usage: cargo run --example report
use sevyn_open_console::*;

fn main() {
    for p in ConsoleProfile::all() {
        println!(
            "== {} ({:?}) {}x{}@{}",
            p.name, p.form_factor, p.width, p.height, p.fps_target
        );
        println!(
            "   needs ~{:.0} GB/s of {:.0} declared, ~{:.0} Gpix/s of {:.0}",
            p.required_bandwidth_gb_s(),
            p.bandwidth_gb_s,
            p.required_fill_gpix_s(),
            p.fill_gpix_s
        );
        println!("   validation: {:?}", p.validate());
    }
    println!("\n{}", Economics::default().report());
}
