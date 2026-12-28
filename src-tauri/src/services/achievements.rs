use crate::models::Achievement;
use crate::services::{as_bool, as_f64, as_i64, http, keys, now_secs, url_encode};
use flate2::read::GzDecoder;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub struct LocalAchievements {
    pub achievements: Vec<Achievement>,
    pub fetched_at: i64,
}

fn read_gz_json(path: &Path) -> Result<Value, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut decoder = GzDecoder::new(file);
    let mut text = String::new();
    decoder.read_to_string(&mut text).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

fn file_time(path: &Path) -> i64 {
    fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn find_latest<F: Fn(&str) -> bool>(dir: &Path, matches: F) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    let mut best: Option<(i64, PathBuf)> = None;
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !matches(&name) {
            continue;
        }
        let path = e.path();
        let t = file_time(&path);
        if best.as_ref().map_or(true, |(bt, _)| t > *bt) {
            best = Some((t, path));
        }
    }
    best.map(|(_, p)| p)
}

fn candidate_userdata(steam_id: Option<&str>) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let preferred = steam_id.and_then(keys::steam_account_id);
    for root in keys::steam_roots() {
        let userdata = root.join("userdata");
        if let Some(acct) = preferred {
            let p = userdata.join(acct.to_string());
            if p.is_dir() && seen.insert(p.clone()) {
                out.push(p);
            }
        }
        if let Ok(entries) = fs::read_dir(&userdata) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.chars().all(|c| c.is_ascii_digit()) && !name.is_empty() {
                    let p = e.path();
                    if p.is_dir() && seen.insert(p.clone()) {
                        out.push(p);
                    }
                }
            }
        }
    }
    out
}

fn resolve_icon(appid: &str, raw: Option<&Value>) -> String {
    let s = raw.and_then(|v| v.as_str()).unwrap_or("").trim();
    if s.is_empty() {
        return String::new();
    }
    if let Some(rest) = s.strip_prefix("http://") {
        return format!("https://{}", rest);
    }
    if s.starts_with("https://") {
        return s.to_string();
    }
    format!(
        "https://shared.steamstatic.com/community_assets/images/apps/{}/{}",
        appid,
        s.trim_start_matches('/')
    )
}

fn parse_local_schema(appid: &str, schema: &Value) -> (Vec<Achievement>, HashMap<String, String>) {
    let mut out = Vec::new();
    let mut key_to_api: HashMap<String, String> = HashMap::new();
    let groups = schema
        .get("data")
        .and_then(|d| d.get("groups"))
        .and_then(|g| g.as_array());
    let groups = match groups {
        Some(g) => g,
        None => return (out, key_to_api),
    };
    let mut seen_api: HashSet<String> = HashSet::new();
    for group in groups {
        if as_bool(group.get("archived")) {
            continue;
        }
        let achievements = match group.get("achievements").and_then(|a| a.as_array()) {
            Some(a) => a,
            None => continue,
        };
        for a in achievements {
            if as_bool(a.get("archived")) {
                continue;
            }
            let api = a
                .get("api_name")
                .and_then(|v| v.as_str())
                .or_else(|| a.get("name").and_then(|v| v.as_str()))
                .unwrap_or("")
                .trim();
            if api.is_empty() || !seen_api.insert(api.to_string()) {
                continue;
            }
            let internal = as_i64(a.get("internal_key"))
                .map(|n| n.to_string())
                .unwrap_or_else(|| api.to_string());
            let icon = a
                .get("icon_achieved")
                .or_else(|| a.get("icon"))
                .or_else(|| a.get("icon_url"));
            let gray = a
                .get("icon_unachieved")
                .or_else(|| a.get("icongray"))
                .or_else(|| a.get("icon_gray"));
            let display = a
                .get("name")
                .or_else(|| a.get("displayName"))
                .and_then(|v| v.as_str())
                .unwrap_or(api);
            out.push(Achievement {
                apiname: api.to_string(),
                name: display.to_string(),
                description: a.get("description").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                hidden: as_bool(a.get("hidden")),
                icon_url: resolve_icon(appid, icon),
                icon_gray: resolve_icon(appid, gray),
                global_percent: None,
                unlocked: false,
                unlocked_at: None,
            });
            key_to_api.insert(internal, api.to_string());
        }
    }
    (out, key_to_api)
}

/// Read real achievement data from Steam's local cache (querycache/achievements).
/// Returns None when this game has no local achievement cache.
pub fn read_local(appid: &str, steam_id: Option<&str>) -> Result<Option<LocalAchievements>, String> {
    let schema_prefix = format!("achievements_{}_schema-", appid);
    let schema_v2_prefix = format!("achievements_{}_schema_v2-", appid);
    let user_prefix = format!("achievements_{}_user_achievements_", appid);
    let global_prefix = format!("achievements_{}_globalpercentages-", appid);

    for udir in candidate_userdata(steam_id) {
        let dir = udir.join("querycache/achievements");
        if !dir.is_dir() {
            continue;
        }
        let schema_path = find_latest(&dir, |n| n.starts_with(&schema_prefix) || n.starts_with(&schema_v2_prefix));
        let user_path = find_latest(&dir, |n| n.starts_with(&user_prefix));
        let (schema_path, user_path) = match (schema_path, user_path) {
            (Some(s), Some(u)) => (s, u),
            _ => continue,
        };
        let schema = read_gz_json(&schema_path)?;
        let user = read_gz_json(&user_path)?;
        let global = find_latest(&dir, |n| n.starts_with(&global_prefix))
            .and_then(|p| read_gz_json(&p).ok());

        let (mut list, key_to_api) = parse_local_schema(appid, &schema);

        // Unlock state by internal key, with an api_name fallback for older Steam builds.
        let mut unlocked_by_api: HashMap<String, (bool, Option<i64>)> = HashMap::new();
        if let Some(map) = user.get("data").and_then(|d| d.get("achievements")).and_then(|a| a.as_object()) {
            for (key, inner) in map {
                if !inner.is_object() {
                    continue;
                }
                let internal = as_i64(inner.get("internal_key"))
                    .map(|n| n.to_string())
                    .unwrap_or_else(|| key.clone());
                let api = key_to_api.get(&internal).cloned().unwrap_or_else(|| key.clone());
                let unlocked = as_bool(inner.get("unlocked"));
                let time = as_i64(inner.get("unlock_time")).filter(|t| *t > 0);
                let entry = unlocked_by_api.entry(api).or_insert((false, None));
                if unlocked {
                    entry.0 = true;
                    if entry.1.is_none() {
                        entry.1 = time;
                    }
                }
            }
        }

        let mut global_map: HashMap<String, f64> = HashMap::new();
        if let Some(g) = global.as_ref() {
            if let Some(map) = g.get("data").and_then(|d| d.get("percentages")).and_then(|p| p.as_object()) {
                for (key, val) in map {
                    if let Some(api) = key_to_api.get(key) {
                        if let Some(pct) = as_f64(Some(val)) {
                            global_map.insert(api.clone(), pct);
                        }
                    }
                }
            }
        }

        for a in &mut list {
            if let Some((unlocked, at)) = unlocked_by_api.get(&a.apiname) {
                a.unlocked = *unlocked;
                a.unlocked_at = *at;
            }
            if let Some(pct) = global_map.get(&a.apiname) {
                a.global_percent = Some(*pct);
            }
        }

        let mut fetched_at = file_time(&schema_path).max(file_time(&user_path));
        if fetched_at <= 0 {
            fetched_at = now_secs();
        }
        return Ok(Some(LocalAchievements { achievements: list, fetched_at }));
    }
    Ok(None)
}

/// Fetch fresh achievement data from the Steam Web API. Needs an API key + SteamID64.
pub fn fetch_online(
    agent: &ureq::Agent,
    appid: &str,
    api_key: &str,
    steam_id: &str,
) -> Result<Vec<Achievement>, String> {
    let schema_url = format!(
        "https://api.steampowered.com/ISteamUserStats/GetSchemaForGame/v2/?appid={}&l=english&key={}",
        appid,
        url_encode(api_key)
    );
    let schema = http::get_json(agent, &schema_url, &[])?;
    let schema_list = schema
        .pointer("/game/availableGameStats/achievements")
        .and_then(|a| a.as_array())
        .cloned()
        .unwrap_or_default();
    if schema_list.is_empty() {
        return Ok(Vec::new());
    }

    let mut list: Vec<Achievement> = Vec::new();
    let mut by_api: HashMap<String, usize> = HashMap::new();
    for a in &schema_list {
        let api = match a.get("name").and_then(|v| v.as_str()) {
            Some(s) if !s.is_empty() => s.to_string(),
            _ => continue,
        };
        if by_api.contains_key(&api) {
            continue;
        }
        let idx = list.len();
        by_api.insert(api.clone(), idx);
        list.push(Achievement {
            apiname: api,
            name: a
                .get("displayName")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            description: a.get("description").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            hidden: as_bool(a.get("hidden")),
            icon_url: resolve_icon(appid, a.get("icon")),
            icon_gray: resolve_icon(appid, a.get("icongray")),
            global_percent: None,
            unlocked: false,
            unlocked_at: None,
        });
    }

    // Global unlock percentages are public and do not need a key.
    if let Ok(global) = http::get_json(
        agent,
        &format!(
            "https://api.steampowered.com/ISteamUserStats/GetGlobalAchievementPercentagesForApp/v2/?gameid={}",
            appid
        ),
        &[],
    ) {
        if let Some(arr) = global
            .pointer("/achievementpercentages/achievements")
            .and_then(|a| a.as_array())
        {
            for g in arr {
                let name = g.get("name").and_then(|v| v.as_str()).unwrap_or("");
                if let Some(idx) = by_api.get(name) {
                    list[*idx].global_percent = as_f64(g.get("percent"));
                }
            }
        }
    }

    let player_url = format!(
        "https://api.steampowered.com/ISteamUserStats/GetPlayerAchievements/v0001/?appid={}&key={}&steamid={}&l=english",
        appid,
        url_encode(api_key),
        url_encode(steam_id)
    );
    let player = http::get_json(agent, &player_url, &[])?;
    let playerstats = player.get("playerstats");
    if let Some(err) = playerstats.and_then(|p| p.get("error")).and_then(|e| e.as_str()) {
        if err.to_lowercase().contains("no stats") {
            return Ok(list);
        }
        return Err(err.to_string());
    }
    let achievements = playerstats
        .and_then(|p| p.get("achievements"))
        .and_then(|a| a.as_array());
    if let Some(arr) = achievements {
        for p in arr {
            let api = match p.get("apiname").and_then(|v| v.as_str()) {
                Some(s) => s,
                None => continue,
            };
            if let Some(idx) = by_api.get(api) {
                list[*idx].unlocked = as_bool(p.get("achieved"));
                let t = as_i64(p.get("unlocktime")).filter(|n| *n > 0);
                list[*idx].unlocked_at = if list[*idx].unlocked { t } else { None };
            }
        }
    }
    Ok(list)
}
