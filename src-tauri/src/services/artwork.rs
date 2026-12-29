use crate::models::CoverOption;
use crate::services::keys::{self, Keys};
use crate::services::{as_i64, best_name_match, http, normalize_name, now_secs, url_encode};
use serde_json::Value;
use std::sync::Mutex;

#[derive(Default)]
pub struct IgdbToken {
    pub token: Option<String>,
    pub expires_at: i64,
}

const SGDB_BASE: &str = "https://www.steamgriddb.com/api/v2";

fn sgdb_best_game_id(agent: &ureq::Agent, key: &str, store: &str, app_id: &str, name: &str) -> Result<Option<i64>, String> {
    let auth = format!("Bearer {}", key);
    if store == "steam" && !app_id.is_empty() && app_id.chars().all(|c| c.is_ascii_digit()) {
        let url = format!("{}/games/steam/{}", SGDB_BASE, app_id);
        match http::get_json(agent, &url, &[("Authorization", &auth)]) {
            Ok(v) => {
                if let Some(id) = as_i64(v.pointer("/data/id")) {
                    return Ok(Some(id));
                }
            }
            Err(e) if e.contains("401") => return Err("SteamGridDB rejected the API key".to_string()),
            Err(e) if e.contains("404") => {}
            Err(e) => return Err(format!("SteamGridDB game lookup: {}", e)),
        }
    }
    let url = format!("{}/search/autocomplete/{}", SGDB_BASE, url_encode(name));
    let v = match http::get_json(agent, &url, &[("Authorization", &auth)]) {
        Ok(v) => v,
        Err(e) if e.contains("401") => return Err("SteamGridDB rejected the API key".to_string()),
        Err(e) => return Err(format!("SteamGridDB search: {}", e)),
    };
    let arr = match v.get("data").and_then(|d| d.as_array()) {
        Some(a) => a,
        None => return Ok(None),
    };
    let candidates: Vec<(String, i64)> = arr
        .iter()
        .filter_map(|g| {
            let id = as_i64(g.get("id"))?;
            let name = g.get("name").and_then(|n| n.as_str())?.to_string();
            Some((name, id))
        })
        .collect();
    Ok(best_name_match(name, &candidates).copied())
}

fn sgdb_cover(agent: &ureq::Agent, key: &str, game_id: i64) -> Result<Option<String>, String> {
    let auth = format!("Bearer {}", key);
    let url = format!(
        "{}/grids/game/{}?dimensions=600x900&mimes=image/png,image/jpeg&types=static&limit=10",
        SGDB_BASE, game_id
    );
    let v = match http::get_json(agent, &url, &[("Authorization", &auth)]) {
        Ok(v) => v,
        Err(e) if e.contains("401") => return Err("SteamGridDB rejected the API key".to_string()),
        Err(e) => return Err(format!("SteamGridDB grid lookup: {}", e)),
    };
    let arr = match v.get("data").and_then(|d| d.as_array()) {
        Some(a) => a,
        None => return Ok(None),
    };
    for g in arr {
        if let Some(u) = g.get("url").and_then(|x| x.as_str()) {
            if !u.is_empty() {
                return Ok(Some(u.to_string()));
            }
        }
    }
    Ok(None)
}

pub(crate) fn igdb_access_token(
    agent: &ureq::Agent,
    cfg: &Keys,
    cache: &Mutex<IgdbToken>,
) -> Result<String, String> {
    {
        let guard = cache.lock().map_err(|_| "IGDB token lock failed".to_string())?;
        if let Some(t) = &guard.token {
            if now_secs() < guard.expires_at - 60 {
                return Ok(t.clone());
            }
        }
    }
    let url = format!(
        "https://id.twitch.tv/oauth2/token?client_id={}&client_secret={}&grant_type=client_credentials",
        url_encode(cfg.igdb_client_id.trim()),
        url_encode(cfg.igdb_client_secret.trim())
    );
    let resp = agent.post(&url).call().map_err(|e| match e {
        ureq::Error::Status(400 | 401 | 403, _) => "IGDB rejected the Client ID or Client Secret".to_string(),
        other => format!("IGDB token: {}", http::error_text(other)),
    })?;
    let v = resp.into_json::<Value>().map_err(|e| format!("IGDB token: bad JSON: {}", e))?;
    let token = v
        .get("access_token")
        .and_then(|x| x.as_str())
        .ok_or_else(|| "IGDB did not return an access token".to_string())?
        .to_string();
    let expires = as_i64(v.get("expires_in")).unwrap_or(3600);
    let mut guard = cache.lock().map_err(|_| "IGDB token lock failed".to_string())?;
    guard.token = Some(token.clone());
    guard.expires_at = now_secs() + expires;
    Ok(token)
}

pub(crate) fn clear_igdb_token(cache: &Mutex<IgdbToken>) {
    if let Ok(mut guard) = cache.lock() {
        guard.token = None;
        guard.expires_at = 0;
    }
}

fn igdb_cover(
    agent: &ureq::Agent,
    cfg: &Keys,
    cache: &Mutex<IgdbToken>,
    name: &str,
) -> Result<Option<String>, String> {
    let escaped = name.replace('\\', "\\\\").replace('"', "\\\"");
    let body = format!(
        "search \"{}\"; fields name,cover.url; where version_parent = null; limit 10;",
        escaped
    );
    for attempt in 0..2 {
        let token = igdb_access_token(agent, cfg, cache)?;
        let result = agent
            .post("https://api.igdb.com/v4/games")
            .set("Client-ID", cfg.igdb_client_id.trim())
            .set("Authorization", &format!("Bearer {}", token))
            .set("Accept", "application/json")
            .set("Content-Type", "text/plain")
            .send_string(&body);
        match result {
            Ok(resp) => {
                let v = resp.into_json::<Value>().map_err(|e| format!("IGDB bad JSON: {}", e))?;
                let arr = match v.as_array() {
                    Some(a) => a,
                    None => return Ok(None),
                };
                let candidates: Vec<(String, String)> = arr
                    .iter()
                    .filter_map(|g| {
                        let n = g.get("name").and_then(|x| x.as_str())?.to_string();
                        let url = g.pointer("/cover/url").and_then(|x| x.as_str())?.to_string();
                        Some((n, url))
                    })
                    .collect();
                let picked = match best_name_match(name, &candidates) {
                    Some(u) => u,
                    None => return Ok(None),
                };
                let mut url = picked.replace("t_thumb", "t_cover_big");
                if let Some(rest) = url.strip_prefix("//") {
                    url = format!("https://{}", rest);
                } else if let Some(rest) = url.strip_prefix("http://") {
                    url = format!("https://{}", rest);
                }
                return Ok(Some(url));
            }
            Err(ureq::Error::Status(401, _)) if attempt == 0 => {
                clear_igdb_token(cache);
            }
            Err(e) => return Err(format!("IGDB: {}", http::error_text(e))),
        }
    }
    Err("IGDB request failed".to_string())
}

/// Find a cover image from SteamGridDB or IGDB. No key means no lookup.
pub fn fetch_artwork(
    agent: &ureq::Agent,
    cfg: &Keys,
    igdb_cache: &Mutex<IgdbToken>,
    store: &str,
    app_id: &str,
    name: &str,
) -> Result<Option<(String, String)>, String> {
    let mut errors: Vec<String> = Vec::new();
    let sgdb_key = cfg.steamgriddb_api_key.trim();
    if !sgdb_key.is_empty() {
        match sgdb_best_game_id(agent, sgdb_key, store, app_id, name) {
            Ok(Some(gid)) => match sgdb_cover(agent, sgdb_key, gid) {
                Ok(Some(url)) => return Ok(Some((url, "SteamGridDB".to_string()))),
                Ok(None) => {}
                Err(e) => errors.push(e),
            },
            Ok(None) => {}
            Err(e) => errors.push(e),
        }
    }
    if keys::igdb_configured(cfg) {
        match igdb_cover(agent, cfg, igdb_cache, name) {
            Ok(Some(url)) => return Ok(Some((url, "IGDB".to_string()))),
            Ok(None) => {}
            Err(e) => errors.push(e),
        }
    }
    if errors.is_empty() {
        Ok(None)
    } else {
        Err(errors.join("; "))
    }
}

fn sgdb_grid_urls(agent: &ureq::Agent, key: &str, game_id: i64) -> Result<Vec<String>, String> {
    let auth = format!("Bearer {}", key);
    let url = format!(
        "{}/grids/game/{}?dimensions=600x900,342x482,460x215,920x430&mimes=image/png,image/jpeg&types=static&limit=12",
        SGDB_BASE, game_id
    );
    let v = match http::get_json(agent, &url, &[("Authorization", &auth)]) {
        Ok(v) => v,
        Err(e) if e.contains("401") => return Err("SteamGridDB rejected the API key".to_string()),
        Err(e) => return Err(format!("SteamGridDB grid lookup: {}", e)),
    };
    let mut out = Vec::new();
    if let Some(arr) = v.get("data").and_then(|d| d.as_array()) {
        for g in arr {
            if let Some(u) = g.get("url").and_then(|x| x.as_str()) {
                if !u.is_empty() {
                    out.push(u.to_string());
                }
            }
        }
    }
    Ok(out)
}

fn igdb_cover_urls(
    agent: &ureq::Agent,
    cfg: &Keys,
    cache: &Mutex<IgdbToken>,
    name: &str,
) -> Result<Vec<String>, String> {
    let escaped = name.replace('\\', "\\\\").replace('"', "\\\"");
    let body = format!(
        "search \"{}\"; fields name,cover.url; where version_parent = null; limit 10;",
        escaped
    );
    for attempt in 0..2 {
        let token = igdb_access_token(agent, cfg, cache)?;
        let result = agent
            .post("https://api.igdb.com/v4/games")
            .set("Client-ID", cfg.igdb_client_id.trim())
            .set("Authorization", &format!("Bearer {}", token))
            .set("Accept", "application/json")
            .set("Content-Type", "text/plain")
            .send_string(&body);
        match result {
            Ok(resp) => {
                let v = resp.into_json::<Value>().map_err(|e| format!("IGDB bad JSON: {}", e))?;
                let arr = match v.as_array() {
                    Some(a) => a,
                    None => return Ok(Vec::new()),
                };
                let candidates: Vec<(String, String)> = arr
                    .iter()
                    .filter_map(|g| {
                        let n = g.get("name").and_then(|x| x.as_str())?.to_string();
                        let url = g.pointer("/cover/url").and_then(|x| x.as_str())?.to_string();
                        Some((n, url))
                    })
                    .collect();
                let picked_name = match best_name_match(name, &candidates) {
                    Some(u) => normalize_name(u),
                    None => return Ok(Vec::new()),
                };
                let mut out = Vec::new();
                for (n, u) in &candidates {
                    if normalize_name(n) != picked_name {
                        continue;
                    }
                    let mut url = u.replace("t_thumb", "t_cover_big");
                    if let Some(rest) = url.strip_prefix("//") {
                        url = format!("https://{}", rest);
                    } else if let Some(rest) = url.strip_prefix("http://") {
                        url = format!("https://{}", rest);
                    }
                    if !out.contains(&url) {
                        out.push(url);
                    }
                }
                return Ok(out);
            }
            Err(ureq::Error::Status(401, _)) if attempt == 0 => clear_igdb_token(cache),
            Err(e) => return Err(format!("IGDB: {}", http::error_text(e))),
        }
    }
    Err("IGDB request failed".to_string())
}

/// List replacement covers from SteamGridDB and IGDB for the "Fix cover" picker.
pub fn search_covers(
    agent: &ureq::Agent,
    cfg: &Keys,
    igdb_cache: &Mutex<IgdbToken>,
    store: &str,
    app_id: &str,
    name: &str,
) -> Result<Vec<CoverOption>, String> {
    let mut out: Vec<CoverOption> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    let sgdb_key = cfg.steamgriddb_api_key.trim();
    if !sgdb_key.is_empty() {
        match sgdb_best_game_id(agent, sgdb_key, store, app_id, name) {
            Ok(Some(gid)) => match sgdb_grid_urls(agent, sgdb_key, gid) {
                Ok(urls) => {
                    for url in urls {
                        if !out.iter().any(|o| o.url == url) {
                            out.push(CoverOption { url, source: "SteamGridDB".to_string() });
                        }
                    }
                }
                Err(e) => errors.push(e),
            },
            Ok(None) => {}
            Err(e) => errors.push(e),
        }
    }
    if keys::igdb_configured(cfg) {
        match igdb_cover_urls(agent, cfg, igdb_cache, name) {
            Ok(urls) => {
                for url in urls {
                    if !out.iter().any(|o| o.url == url) {
                        out.push(CoverOption { url, source: "IGDB".to_string() });
                    }
                }
            }
            Err(e) => errors.push(e),
        }
    }
    if out.is_empty() && !errors.is_empty() {
        Err(errors.join("; "))
    } else {
        Ok(out)
    }
}
