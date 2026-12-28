use crate::models::{DataStatus, KeysInput};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Keys {
    #[serde(default)]
    pub steam_id: String,
    #[serde(default)]
    pub steam_api_key: String,
    #[serde(default)]
    pub steamgriddb_api_key: String,
    #[serde(default)]
    pub igdb_client_id: String,
    #[serde(default)]
    pub igdb_client_secret: String,
    #[serde(default)]
    pub ra_username: String,
    #[serde(default)]
    pub ra_api_key: String,
}

pub fn load(path: &Path) -> Keys {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Keys>(&s).ok())
        .unwrap_or_default()
}

pub fn save(path: &Path, keys: &Keys) -> Result<(), String> {
    let json = serde_json::to_string_pretty(keys).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let mut f = fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .mode(0o600)
            .open(path)
            .map_err(|e| e.to_string())?;
        f.write_all(json.as_bytes()).map_err(|e| e.to_string())?;
        let _ = fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(0o600));
    }
    #[cfg(not(unix))]
    {
        fs::write(path, json).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn steam_roots() -> Vec<PathBuf> {
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => return Vec::new(),
    };
    let mut out = vec![
        home.join(".local/share/Steam"),
        home.join(".steam/steam"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
    ];
    out.retain(|p| p.exists());
    out
}

fn parse_loginusers(content: &str) -> Option<String> {
    let mut current: Option<String> = None;
    let mut first: Option<String> = None;
    let mut recent: Option<String> = None;
    let mut auto: Option<String> = None;
    let mut best_ts: (i64, Option<String>) = (-1, None);

    for line in content.lines() {
        let t = line.trim();
        if t.starts_with('"') && t.ends_with('"') && t.len() > 2 {
            let inner = &t[1..t.len() - 1];
            if inner.len() >= 17 && inner.chars().all(|c| c.is_ascii_digit()) {
                current = Some(inner.to_string());
                if first.is_none() {
                    first = Some(inner.to_string());
                }
                continue;
            }
        }
        if t.contains("\"MostRecent\"") && t.contains("\"1\"") {
            recent = current.clone();
        }
        if t.contains("\"AutoLogin\"") && t.contains("\"1\"") {
            auto = current.clone();
        }
        if t.contains("\"timestamp\"") {
            if let Some(v) = t.split('"').filter(|s| !s.trim().is_empty()).last() {
                if let Ok(ts) = v.trim().parse::<i64>() {
                    if ts > best_ts.0 {
                        best_ts = (ts, current.clone());
                    }
                }
            }
        }
    }
    recent.or(auto).or(best_ts.1).or(first)
}

/// Find the SteamID64 of the last Steam user on this computer.
pub fn detect_steam_id() -> Option<String> {
    for root in steam_roots() {
        let path = root.join("config/loginusers.vdf");
        if let Ok(content) = fs::read_to_string(&path) {
            if let Some(id) = parse_loginusers(&content) {
                return Some(id);
            }
        }
    }
    // Fallback: the account id is the numeric folder name under userdata.
    for root in steam_roots() {
        let dir = root.join("userdata");
        if let Ok(entries) = fs::read_dir(dir) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.chars().all(|c| c.is_ascii_digit()) && !name.is_empty() {
                    if let Ok(acct) = name.parse::<u64>() {
                        if acct > 0 {
                            return Some((76561197960265728u64 + acct).to_string());
                        }
                    }
                }
            }
        }
    }
    None
}

pub fn effective_steam_id(keys: &Keys) -> Option<String> {
    let id = keys.steam_id.trim();
    if !id.is_empty() {
        Some(id.to_string())
    } else {
        detect_steam_id()
    }
}

pub fn igdb_configured(keys: &Keys) -> bool {
    !keys.igdb_client_id.trim().is_empty() && !keys.igdb_client_secret.trim().is_empty()
}

pub fn retroachievements_configured(keys: &Keys) -> bool {
    !keys.ra_username.trim().is_empty() && !keys.ra_api_key.trim().is_empty()
}

pub fn status(path: &Path) -> DataStatus {
    let keys = load(path);
    DataStatus {
        steam_id: keys.steam_id,
        steam_id_detected: detect_steam_id(),
        has_steam_key: !keys.steam_api_key.trim().is_empty(),
        has_steamgriddb_key: !keys.steamgriddb_api_key.trim().is_empty(),
        igdb_client_id: keys.igdb_client_id,
        has_igdb_secret: !keys.igdb_client_secret.trim().is_empty(),
        ra_username: keys.ra_username,
        has_ra_key: !keys.ra_api_key.trim().is_empty(),
    }
}

pub fn apply_input(path: &Path, input: &KeysInput) -> Result<(), String> {
    let mut keys = load(path);
    keys.steam_id = input.steam_id.trim().to_string();
    if let Some(v) = &input.steam_api_key {
        let v = v.trim();
        if !v.is_empty() {
            keys.steam_api_key = v.to_string();
        }
    }
    if let Some(v) = &input.steamgriddb_api_key {
        let v = v.trim();
        if !v.is_empty() {
            keys.steamgriddb_api_key = v.to_string();
        }
    }
    if let Some(v) = &input.igdb_client_secret {
        let v = v.trim();
        if !v.is_empty() {
            keys.igdb_client_secret = v.to_string();
        }
    }
    keys.igdb_client_id = input.igdb_client_id.clone().unwrap_or_default().trim().to_string();
    if let Some(v) = &input.ra_username {
        keys.ra_username = v.trim().to_string();
    }
    if let Some(v) = &input.ra_api_key {
        let v = v.trim();
        if !v.is_empty() {
            keys.ra_api_key = v.to_string();
        }
    }
    save(path, &keys)
}

pub fn clear_keys(path: &Path) -> Result<(), String> {
    let mut keys = load(path);
    keys.steam_api_key.clear();
    keys.steamgriddb_api_key.clear();
    keys.igdb_client_id.clear();
    keys.igdb_client_secret.clear();
    keys.ra_username.clear();
    keys.ra_api_key.clear();
    save(path, &keys)
}

/// Steam account id used in `userdata/<id>` folders.
pub fn steam_account_id(steam_id: &str) -> Option<u64> {
    let id = steam_id.trim().parse::<u64>().ok()?;
    id.checked_sub(76561197960265728)
}
