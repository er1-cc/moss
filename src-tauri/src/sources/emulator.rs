use crate::models::Game;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn which(bin: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    for dir in env::split_paths(&path) {
        let p = dir.join(bin);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn retroarch_bin() -> Option<String> {
    if which("retroarch").is_some() {
        return Some("retroarch".to_string());
    }
    // Flatpak RetroArch is common on Steam Deck and desktop Linux.
    let status = std::process::Command::new("flatpak")
        .args(["info", "org.libretro.RetroArch"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .ok()?;
    if status.success() {
        Some("flatpak run org.libretro.RetroArch".to_string())
    } else {
        None
    }
}

fn core_names(ext: &str) -> &'static [&'static str] {
    match ext {
        "nes" => &["nestopia_libretro.so", "fceumm_libretro.so"],
        "snes" | "sfc" => &["snes9x_libretro.so", "bsnes_libretro.so"],
        "gb" | "gbc" => &["gambatte_libretro.so", "sameboy_libretro.so"],
        "gba" => &["mgba_libretro.so"],
        "n64" | "z64" | "v64" => &["mupen64plus_next_libretro.so", "parallel_n64_libretro.so"],
        "nds" => &["melonds_libretro.so", "desmume_libretro.so"],
        "md" | "gen" | "smd" => &["genesis_plus_gx_libretro.so"],
        "gg" | "sms" => &["genesis_plus_gx_libretro.so"],
        "pce" => &["mednafen_pce_libretro.so"],
        "32x" => &["picodrive_libretro.so"],
        "cue" | "chd" | "pbp" => &["pcsx_rearmed_libretro.so", "swanstation_libretro.so"],
        _ => &[],
    }
}

fn core_dirs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(home) = dirs::home_dir() {
        out.push(home.join(".config/retroarch/cores"));
        out.push(home.join(".var/app/org.libretro.RetroArch/config/retroarch/cores"));
    }
    out.push(PathBuf::from("/usr/lib/libretro"));
    out.push(PathBuf::from("/usr/lib/x86_64-linux-gnu/libretro"));
    out.push(PathBuf::from("/usr/lib64/libretro"));
    out
}

fn find_core(ext: &str) -> Option<PathBuf> {
    let names = core_names(ext);
    if names.is_empty() {
        return None;
    }
    for dir in core_dirs() {
        for name in names {
            let p = dir.join(name);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

fn rom_dirs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(home) = dirs::home_dir() {
        for rel in [
            "ROMs",
            "roms",
            "Emulation",
            "Emulation/roms",
            "Games/ROMs",
            "Games/roms",
            ".local/share/moss/roms",
        ] {
            let p = home.join(rel);
            if p.is_dir() {
                out.push(p);
            }
        }
    }
    out
}

fn pretty_name(stem: &str) -> String {
    let s = stem.replace(['_', '.'], " ");
    let mut out = String::new();
    for (i, word) in s.split_whitespace().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    if out.is_empty() {
        stem.to_string()
    } else {
        out
    }
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

fn walk(dir: &Path, depth: usize, seen: &mut HashSet<PathBuf>, out: &mut Vec<PathBuf>) {
    if depth > 3 || !seen.insert(dir.to_path_buf()) {
        return;
    }
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            walk(&path, depth + 1, seen, out);
        } else if path.is_file() {
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                let ext = ext.to_lowercase();
                if !core_names(&ext).is_empty() {
                    out.push(path);
                }
            }
        }
    }
}

/// Find ROMs in common folders and launch them with RetroArch.
pub fn detect() -> Vec<Game> {
    let retroarch = match retroarch_bin() {
        Some(r) => r,
        None => return Vec::new(),
    };
    let mut roms = Vec::new();
    let mut seen_dirs = HashSet::new();
    for dir in rom_dirs() {
        walk(&dir, 0, &mut seen_dirs, &mut roms);
    }
    roms.sort();
    let mut out = Vec::new();
    let mut seen_ids = HashSet::new();
    for rom in roms {
        let path_str = rom.to_string_lossy().to_string();
        let ext = rom
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();
        let stem = rom.file_stem().and_then(|s| s.to_str()).unwrap_or("Game");
        let app_id = path_str.clone();
        if !seen_ids.insert(app_id.clone()) {
            continue;
        }
        let mut launch_cmd = retroarch.clone();
        if let Some(core) = find_core(&ext) {
            launch_cmd.push_str(&format!(" -L {}", shell_quote(&core.to_string_lossy())));
        }
        launch_cmd.push(' ');
        launch_cmd.push_str(&shell_quote(&path_str));
        let name = pretty_name(stem);
        out.push(Game::new("emulator", &app_id, &name, "", &launch_cmd, None));
    }
    out
}
