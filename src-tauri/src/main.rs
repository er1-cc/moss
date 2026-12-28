#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(|a| a == "--moss-vpad").unwrap_or(false) {
        std::process::exit(moss_lib::run_vpad(&args));
    }
    moss_lib::run()
}
