use crate::models::Game;
use std::fs;
use std::path::PathBuf;

fn yaml_value(content: &str, key: &str) -> Option<String> {
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix(&format!("{}:", key)) {
            let v = rest.trim().trim_matches('"').trim_matches('\'').to_string();
            if !v.is_empty() {
                return Some(v);
            }
        }
    }
    None
}

fn lutris_dirs() -> Vec<PathBuf> {
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => return Vec::new(),
    };
    let mut out = vec![
        home.join(".config/lutris/games"),
        home.join(".var/app/net.lutris.Lutris/config/lutris/games"),
    ];
    out.retain(|p| p.exists());
    out
}

pub fn detect() -> Vec<Game> {
    let mut out = Vec::new();
    for dir in lutris_dirs() {
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if ext != "yml" && ext != "yaml" {
                continue;
            }
            let content = match fs::read_to_string(&path) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            if stem.is_empty() {
                continue;
            }
            let name = yaml_value(&content, "name").unwrap_or_else(|| stem.to_string());
            let id = stem.rsplit('-').next().unwrap_or(stem);
            let app_id = if !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()) {
                id.to_string()
            } else {
                stem.to_string()
            };
            let install_dir = yaml_value(&content, "directory").unwrap_or_default();
            let launch_cmd = format!("lutris lutris:rungameid/{}", app_id);
            out.push(Game::new("lutris", &app_id, &name, &install_dir, &launch_cmd, None));
        }
    }
    out
}
