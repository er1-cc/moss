use crate::models::{Achievement, Game};
use crate::services::{as_bool, as_i64, best_name_match, http, url_encode};
use chrono::NaiveDateTime;
use serde_json::Value;
use std::path::Path;

const RA_BASE: &str = "https://retroachievements.org/API";

fn console_id(game: &Game) -> Option<i64> {
    let path = Path::new(&game.app_id);
    let ext = path.extension()?.to_str()?.to_lowercase();
    Some(match ext.as_str() {
        "nes" => 7,
        "snes" | "sfc" => 3,
        "gb" => 4,
        "gbc" => 6,
        "gba" => 5,
        "n64" | "z64" | "v64" => 2,
        "nds" => 18,
        "md" | "gen" | "smd" => 1,
        "gg" => 15,
        "sms" => 11,
        "pce" => 8,
        "32x" => 10,
        "cue" | "chd" | "pbp" | "iso" => 12,
        _ => return None,
    })
}

fn parse_ra_date(s: &str) -> Option<i64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    for fmt in ["%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M:%S", "%Y-%m-%d"] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(s, fmt) {
            return Some(dt.and_utc().timestamp());
        }
    }
    None
}

fn get_json(agent: &ureq::Agent, url: &str) -> Result<Value, String> {
    match http::get_json(agent, url, &[]) {
        Ok(v) => Ok(v),
        Err(e) if e.contains("401") || e.contains("403") => {
            Err("RetroAchievements rejected the username or API key".to_string())
        }
        Err(e) => Err(format!("RetroAchievements request failed: {}", e)),
    }
}

fn find_game_id(agent: &ureq::Agent, user: &str, key: &str, console: i64, name: &str) -> Result<Option<i64>, String> {
    let url = format!(
        "{}/API_GetGameList.php?z={}&y={}&i={}&f=1",
        RA_BASE,
        url_encode(user),
        url_encode(key),
        console
    );
    let v = get_json(agent, &url)?;
    let arr = match v.as_array() {
        Some(a) => a,
        None => return Ok(None),
    };
    let candidates: Vec<(String, i64)> = arr
        .iter()
        .filter_map(|g| {
            let id = as_i64(g.get("ID"))?;
            let title = g.get("Title").and_then(|x| x.as_str())?.to_string();
            Some((title, id))
        })
        .collect();
    Ok(best_name_match(name, &candidates).copied())
}

fn fetch_progress(
    agent: &ureq::Agent,
    user: &str,
    key: &str,
    game_id: i64,
) -> Result<Vec<Achievement>, String> {
    let url = format!(
        "{}/API_GetGameInfoAndUserProgress.php?z={}&y={}&g={}&u={}",
        RA_BASE,
        url_encode(user),
        url_encode(key),
        game_id,
        url_encode(user)
    );
    let v = get_json(agent, &url)?;
    let map = match v.get("Achievements").and_then(|a| a.as_object()) {
        Some(m) => m,
        None => return Ok(Vec::new()),
    };
    let mut out = Vec::new();
    for (_, a) in map {
        let id = as_i64(a.get("ID")).unwrap_or(0);
        let title = a
            .get("Title")
            .and_then(|x| x.as_str())
            .unwrap_or("Achievement")
            .to_string();
        let description = a
            .get("Description")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let badge = a
            .get("BadgeName")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .trim();
        let icon = if badge.is_empty() {
            String::new()
        } else {
            format!("https://media.retroachievements.org/Badge/{}.png", badge)
        };
        let icon_gray = if badge.is_empty() {
            String::new()
        } else {
            format!("https://media.retroachievements.org/Badge/{}_lock.png", badge)
        };
        let earned = a
            .get("DateEarned")
            .and_then(|x| x.as_str())
            .unwrap_or("");
        let earned_hardcore = a
            .get("DateEarnedHardcore")
            .and_then(|x| x.as_str())
            .unwrap_or("");
        let unlocked_at = parse_ra_date(earned).or_else(|| parse_ra_date(earned_hardcore));
        let unlocked = unlocked_at.is_some();
        let hidden = as_bool(a.get("Hidden")) || a.get("type").and_then(|x| x.as_str()) == Some("missable") || a.get("Type").and_then(|x| x.as_str()) == Some("missable");
        out.push(Achievement {
            apiname: format!("ra_{}", id),
            name: title,
            description,
            hidden,
            icon_url: icon.clone(),
            icon_gray,
            global_percent: None,
            unlocked,
            unlocked_at,
        });
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(out)
}

/// Sync real RetroAchievements data for one emulator game.
/// Returns None when the game has no RetroAchievements entry.
pub fn fetch_for_game(
    agent: &ureq::Agent,
    user: &str,
    key: &str,
    game: &Game,
) -> Result<Option<Vec<Achievement>>, String> {
    if game.store != "emulator" {
        return Ok(None);
    }
    let console = match console_id(game) {
        Some(c) => c,
        None => return Ok(None),
    };
    let user = user.trim();
    let key = key.trim();
    if user.is_empty() || key.is_empty() {
        return Ok(None);
    }
    let game_id = match find_game_id(agent, user, key, console, &game.name)? {
        Some(id) => id,
        None => return Ok(None),
    };
    let list = fetch_progress(agent, user, key, game_id)?;
    Ok(Some(list))
}
