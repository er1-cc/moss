use crate::models::Game;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

const SKIP_APPIDS: &[&str] = &["228980"]; // Steamworks Common Redistributables

fn quoted(line: &str) -> Vec<&str> {
    line.split('"').skip(1).step_by(2).collect()
}

fn value_of(content: &str, key: &str) -> Option<String> {
    for line in content.lines() {
        let t = line.trim();
        if t.starts_with(&format!("\"{}\"", key)) {
            let rest = &t[key.len() + 2..];
            let q: Vec<&str> = rest.split('"').collect();
            if q.len() >= 2 && !q[1].trim().is_empty() {
                return Some(q[1].to_string());
            }
        }
    }
    None
}

fn library_folders(vdf: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(parent) = vdf.parent() {
        out.push(parent.to_path_buf());
    }
    if let Ok(content) = fs::read_to_string(vdf) {
        for line in content.lines() {
            let t = line.trim();
            if t.starts_with("\"path\"") {
                let vals = quoted(t);
                if vals.len() >= 2 {
                    out.push(PathBuf::from(vals[1]));
                }
            }
        }
    }
    out
}

fn scan_library(library: &Path, out: &mut Vec<Game>, seen: &mut HashSet<String>) {
    let steamapps = library.join("steamapps");
    let entries = match fs::read_dir(&steamapps) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let fname = entry.file_name().to_string_lossy().to_string();
        if !(fname.starts_with("appmanifest_") && fname.ends_with(".acf")) {
            continue;
        }
        let content = match fs::read_to_string(entry.path()) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let appid = value_of(&content, "appid")
            .or_else(|| {
                let id = fname.trim_start_matches("appmanifest_").trim_end_matches(".acf").to_string();
                if id.is_empty() { None } else { Some(id) }
            })
            .unwrap_or_default();
        let name = value_of(&content, "name").unwrap_or_default();
        if appid.is_empty() || name.is_empty() || SKIP_APPIDS.contains(&appid.as_str()) {
            continue;
        }
        if !seen.insert(appid.clone()) {
            continue;
        }
        let installdir = value_of(&content, "installdir").unwrap_or_default();
        let install_dir = steamapps.join("common").join(&installdir);
        let cover = format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{}/library_600x900.jpg", appid);
        let launch_cmd = format!("steam -applaunch {}", appid);
        out.push(Game::new("steam", &appid, &name, &install_dir.to_string_lossy(), &launch_cmd, Some(cover)));
    }
}

pub fn detect() -> Vec<Game> {
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => return Vec::new(),
    };
    let candidates = [
        home.join(".steam/steam/steamapps/libraryfolders.vdf"),
        home.join(".local/share/Steam/steamapps/libraryfolders.vdf"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/libraryfolders.vdf"),
    ];
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut libs: HashSet<PathBuf> = HashSet::new();
    for vdf in candidates {
        if vdf.exists() {
            for lib in library_folders(&vdf) {
                libs.insert(lib);
            }
        }
    }
    for lib in libs {
        scan_library(&lib, &mut out, &mut seen);
    }
    out
}
