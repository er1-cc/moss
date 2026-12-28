use crate::models::Game;
use std::fs;
use std::path::PathBuf;

fn application_dirs() -> Vec<PathBuf> {
    let mut dirs_out = Vec::new();
    if let Some(home) = dirs::home_dir() {
        dirs_out.push(home.join(".local/share/applications"));
        dirs_out.push(home.join(".local/share/flatpak/exports/share/applications"));
    }
    dirs_out.push(PathBuf::from("/usr/share/applications"));
    dirs_out.push(PathBuf::from("/var/lib/flatpak/exports/share/applications"));
    dirs_out.retain(|p| p.exists());
    dirs_out
}

struct Entry {
    name: String,
    exec: String,
    categories: String,
    kind: String,
    no_display: bool,
    hidden: bool,
}

fn parse_entry(content: &str) -> Option<Entry> {
    let mut in_desktop = false;
    let mut seen_section = false;
    let mut name = String::new();
    let mut exec = String::new();
    let mut categories = String::new();
    let mut kind = String::new();
    let mut no_display = false;
    let mut hidden = false;

    for line in content.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_desktop = line == "[Desktop Entry]";
            if in_desktop {
                seen_section = true;
            }
            continue;
        }
        if !in_desktop {
            continue;
        }
        let (key, value) = match line.split_once('=') {
            Some((k, v)) => (k.trim(), v.trim()),
            None => continue,
        };
        match key {
            "Name" if name.is_empty() => name = value.to_string(),
            "Exec" => exec = value.to_string(),
            "Categories" => categories = value.to_string(),
            "Type" => kind = value.to_string(),
            "NoDisplay" => no_display = value == "true",
            "Hidden" => hidden = value == "true",
            _ => {}
        }
    }
    if !seen_section {
        return None;
    }
    Some(Entry { name, exec, categories, kind, no_display, hidden })
}

fn clean_exec(exec: &str) -> String {
    let codes = ["%u", "%U", "%f", "%F", "%i", "%c", "%k", "%d", "%D", "%n", "%N", "%v", "%m"];
    let mut s = exec.to_string();
    for c in codes {
        s = s.replace(c, "");
    }
    s = s.replace("%%", "%");
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn detect() -> Vec<Game> {
    let mut out = Vec::new();
    for dir in application_dirs() {
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for file in entries.flatten() {
            let path = file.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let content = match fs::read_to_string(&path) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let entry = match parse_entry(&content) {
                Some(e) => e,
                None => continue,
            };
            if entry.kind != "Application" || entry.no_display || entry.hidden || entry.name.is_empty() || entry.exec.is_empty() {
                continue;
            }
            let is_game = entry.categories.split(';').any(|c| c.trim() == "Game" || c.trim() == "Games");
            if !is_game {
                continue;
            }
            let app_id = path.file_stem().and_then(|s| s.to_str()).unwrap_or("unknown").to_string();
            let launch_cmd = clean_exec(&entry.exec);
            out.push(Game::new("desktop", &app_id, &entry.name, "", &launch_cmd, None));
        }
    }
    out
}
