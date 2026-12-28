use crate::models::Game;
use rusqlite::{Connection, OpenFlags};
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

struct Roots {
    db: PathBuf,
    games_dir: PathBuf,
    flatpak: bool,
}

fn roots() -> Vec<Roots> {
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => return Vec::new(),
    };
    vec![
        Roots {
            db: home.join(".local/share/lutris/pga.db"),
            games_dir: home.join(".config/lutris/games"),
            flatpak: false,
        },
        Roots {
            db: home.join(".var/app/net.lutris.Lutris/data/lutris/pga.db"),
            games_dir: home.join(".var/app/net.lutris.Lutris/config/lutris/games"),
            flatpak: true,
        },
    ]
}

fn launch_cmd(flatpak: bool, app_id: &str) -> String {
    if flatpak {
        format!("flatpak run net.lutris.Lutris lutris:rungameid/{}", app_id)
    } else {
        format!("lutris lutris:rungameid/{}", app_id)
    }
}

/// Lutris keeps the real game ID and install folder in pga.db.
fn from_db(root: &Roots) -> Vec<Game> {
    let mut out = Vec::new();
    if !root.db.exists() {
        return out;
    }
    let conn = match Connection::open_with_flags(&root.db, OpenFlags::SQLITE_OPEN_READ_ONLY) {
        Ok(c) => c,
        Err(_) => return out,
    };
    let mut stmt = match conn.prepare("SELECT id, name, COALESCE(directory, '') FROM games WHERE installed = 1") {
        Ok(s) => s,
        Err(_) => return out,
    };
    let rows = match stmt.query_map([], |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
    }) {
        Ok(r) => r,
        Err(_) => return out,
    };
    for row in rows.flatten() {
        let (id, name, directory) = row;
        if name.trim().is_empty() {
            continue;
        }
        let app_id = id.to_string();
        out.push(Game::new(
            "lutris",
            &app_id,
            &name,
            &directory,
            &launch_cmd(root.flatpak, &app_id),
            None,
        ));
    }
    out
}

/// Fallback when pga.db cannot be read: scan the game YAML files.
fn from_yaml(root: &Roots) -> Vec<Game> {
    let mut out = Vec::new();
    let entries = match fs::read_dir(&root.games_dir) {
        Ok(e) => e,
        Err(_) => return out,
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
        let tail = stem.rsplit('-').next().unwrap_or(stem);
        let app_id = if !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit()) {
            tail.to_string()
        } else {
            stem.to_string()
        };
        let install_dir = yaml_value(&content, "directory").unwrap_or_default();
        out.push(Game::new(
            "lutris",
            &app_id,
            &name,
            &install_dir,
            &launch_cmd(root.flatpak, &app_id),
            None,
        ));
    }
    out
}

pub fn detect() -> Vec<Game> {
    let mut out = Vec::new();
    for root in roots() {
        let mut games = from_db(&root);
        if games.is_empty() {
            games = from_yaml(&root);
        }
        out.extend(games);
    }
    out
}
