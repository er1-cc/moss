use crate::models::Game;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

fn candidate_files() -> Vec<(PathBuf, &'static str)> {
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => return Vec::new(),
    };
    let roots = [
        home.join(".config/heroic"),
        home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic"),
        home.join("snap/heroic-games-launcher/current/.config/heroic"),
    ];
    let mut out = Vec::new();
    for root in roots {
        // Epic (Legendary)
        out.push((root.join("legendaryConfig/legendary/installed.json"), "legendary"));
        out.push((root.join("store/epic/installed.json"), "legendary"));
        out.push((root.join("epic_store/installed.json"), "legendary"));
        // GOG
        out.push((root.join("gog_store/installed.json"), "gog"));
        out.push((root.join("store/gog/installed.json"), "gog"));
        // Amazon
        out.push((root.join("nile_config/nile/installed.json"), "nile"));
        out.push((root.join("nile_store/installed.json"), "nile"));
        out.push((root.join("store/nile/installed.json"), "nile"));
        out.push((root.join("store/amazon/installed.json"), "nile"));
    }
    // Standalone Legendary (Heroic reads the same folder)
    out.push((home.join(".config/legendary/installed.json"), "legendary"));
    out.retain(|(p, _)| p.exists());
    out
}

fn as_str(v: Option<&Value>) -> Option<String> {
    v.and_then(|x| x.as_str()).map(|s| s.to_string())
}

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn binary_in_path(name: &str) -> bool {
    if let Ok(path) = std::env::var("PATH") {
        for dir in path.split(':') {
            let p = Path::new(dir).join(name);
            if p.is_file() {
                return true;
            }
        }
    }
    false
}

fn launch_command(runner: &str, app_name: &str) -> String {
    let url = format!("heroic://launch?appName={}&runner={}", url_encode(app_name), runner);
    let flatpak_dir = dirs::home_dir()
        .map(|h| h.join(".var/app/com.heroicgameslauncher.hgl").exists())
        .unwrap_or(false);
    if binary_in_path("heroic") {
        format!("heroic --no-gui --no-sandbox '{}'", url)
    } else if flatpak_dir || Path::new("/var/lib/flatpak/app/com.heroicgameslauncher.hgl").exists() {
        format!("flatpak run com.heroicgameslauncher.hgl --no-gui --no-sandbox '{}'", url)
    } else {
        // Last resort: protocol handler registered by Heroic.
        format!("xdg-open '{}'", url)
    }
}

fn collect_from_obj(key_hint: &str, map: &serde_json::Map<String, Value>, runner: &str, out: &mut Vec<Game>) {
    let app_name = as_str(map.get("app_name"))
        .or_else(|| as_str(map.get("appName")))
        .or_else(|| as_str(map.get("id")))
        .unwrap_or_else(|| key_hint.to_string());
    let title = as_str(map.get("title"))
        .or_else(|| as_str(map.get("name")))
        .unwrap_or_else(|| app_name.clone());
    if title.is_empty() || app_name.is_empty() {
        return;
    }
    let install_dir = as_str(map.get("install_path"))
        .or_else(|| as_str(map.get("installPath")))
        .or_else(|| as_str(map.get("folder_name")))
        .unwrap_or_default();
    let launch_cmd = launch_command(runner, &app_name);
    out.push(Game::new("heroic", &app_name, &title, &install_dir, &launch_cmd, None));
}

fn walk(value: &Value, key_hint: &str, runner: &str, out: &mut Vec<Game>) {
    match value {
        Value::Object(map) => {
            let is_game = map.contains_key("app_name")
                || map.contains_key("appName")
                || map.contains_key("title")
                || map.contains_key("install_path")
                || map.contains_key("installPath");
            if is_game {
                collect_from_obj(key_hint, map, runner, out);
            } else {
                for (k, v) in map {
                    walk(v, k, runner, out);
                }
            }
        }
        Value::Array(items) => {
            for v in items {
                walk(v, key_hint, runner, out);
            }
        }
        _ => {}
    }
}

fn gog_titles(root: &Path) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    for rel in ["store_cache/gog_library.json", "gog_store/library.json"] {
        let path = root.join(rel);
        let raw = match fs::read_to_string(&path) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let json: Value = match serde_json::from_str(&raw) {
            Ok(j) => j,
            Err(_) => continue,
        };
        let games = match &json {
            Value::Object(obj) => obj.get("games"),
            Value::Array(_) => Some(&json),
            _ => None,
        };
        if let Some(Value::Array(items)) = games {
            for item in items {
                let id = as_str(item.get("app_name"))
                    .or_else(|| as_str(item.get("appName")))
                    .or_else(|| as_str(item.get("id")))
                    .unwrap_or_default();
                let title = as_str(item.get("title"))
                    .or_else(|| as_str(item.get("name")))
                    .unwrap_or_default();
                if !id.is_empty() && !title.is_empty() {
                    map.insert(id, title);
                }
            }
        }
    }
    map
}

pub fn detect() -> Vec<Game> {
    let mut out = Vec::new();
    let mut titles = std::collections::HashMap::new();
    for root in [
        dirs::home_dir().map(|h| h.join(".config/heroic")),
        dirs::home_dir().map(|h| h.join(".var/app/com.heroicgameslauncher.hgl/config/heroic")),
    ]
    .into_iter()
    .flatten()
    {
        titles.extend(gog_titles(&root));
    }
    for (file, runner) in candidate_files() {
        let raw = match fs::read_to_string(&file) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let json: Value = match serde_json::from_str(&raw) {
            Ok(j) => j,
            Err(_) => continue,
        };
        match &json {
            Value::Object(map) => {
                for (k, v) in map {
                    walk(v, k, runner, &mut out);
                }
            }
            other => walk(other, "", runner, &mut out),
        }
    }
    for g in &mut out {
        if g.name == g.app_id {
            if let Some(t) = titles.get(&g.app_id) {
                g.name = t.clone();
            }
        }
    }
    out
}
