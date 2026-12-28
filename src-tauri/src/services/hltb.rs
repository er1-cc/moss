use crate::models::Hltb;
use crate::services::{as_i64, best_name_match, http, normalize_name, now_millis, now_secs};
use serde_json::{json, Value};
use std::sync::Mutex;
use std::time::Duration;

#[derive(Default)]
pub struct HltbAuth {
    pub token: Option<String>,
    pub hp_key: Option<String>,
    pub hp_val: Option<String>,
    pub expires_at: i64,
}

const INIT_URL: &str = "https://howlongtobeat.com/api/search/site/init";
const SEARCH_URL: &str = "https://howlongtobeat.com/api/search/site";

fn get_token(agent: &ureq::Agent, auth: &Mutex<HltbAuth>) -> Result<(String, Option<String>, Option<String>), String> {
    {
        let guard = auth.lock().map_err(|_| "HLTB token lock failed".to_string())?;
        if let Some(t) = &guard.token {
            if now_secs() < guard.expires_at {
                return Ok((t.clone(), guard.hp_key.clone(), guard.hp_val.clone()));
            }
        }
    }
    let url = format!("{}?t={}", INIT_URL, now_millis());
    let v = http::get_json(
        agent,
        &url,
        &[
            ("Referer", "https://howlongtobeat.com/"),
            ("Origin", "https://howlongtobeat.com"),
            ("Accept", "application/json"),
        ],
    )?;
    let token = v
        .get("token")
        .and_then(|x| x.as_str())
        .ok_or_else(|| "HowLongToBeat did not return a token".to_string())?
        .to_string();
    let hp_key = v.get("hpKey").and_then(|x| x.as_str()).map(|s| s.to_string());
    let hp_val = v.get("hpVal").and_then(|x| x.as_str()).map(|s| s.to_string());
    let mut guard = auth.lock().map_err(|_| "HLTB token lock failed".to_string())?;
    guard.token = Some(token.clone());
    guard.hp_key = hp_key.clone();
    guard.hp_val = hp_val.clone();
    guard.expires_at = now_secs() + 1800;
    Ok((token, hp_key, hp_val))
}

fn clear_token(auth: &Mutex<HltbAuth>) {
    if let Ok(mut guard) = auth.lock() {
        guard.token = None;
        guard.expires_at = 0;
    }
}

fn search_body(query: &str, hp_key: Option<&str>, hp_val: Option<&str>) -> Value {
    let terms: Vec<String> = query.trim().split_whitespace().map(|s| s.to_string()).collect();
    let empty_filter = json!({"mode": "include", "values": []});
    let mut body = json!({
        "searchType": "games",
        "searchTerms": terms,
        "searchPage": 1,
        "size": 8,
        "searchOptions": {
            "games": {
                "userId": 0,
                "platform": empty_filter,
                "sortCategory": "popular",
                "rangeCategory": "main",
                "rangeTime": {"min": null, "max": null},
                "gameplay": {
                    "perspective": {"mode": "include", "values": []},
                    "flow": {"mode": "include", "values": []},
                    "genre": {"mode": "include", "values": []}
                },
                "year": {"mode": "include", "values": []},
                "modifier": ""
            },
            "users": {"sortCategory": "postcount"},
            "lists": {"sortCategory": "follows"},
            "filter": "",
            "sort": 0,
            "randomizer": 0
        },
        "useCache": true
    });
    if let (Some(k), Some(val)) = (hp_key, hp_val) {
        if let Some(obj) = body.as_object_mut() {
            obj.insert(k.to_string(), Value::String(val.to_string()));
        }
    }
    body
}

/// Search HowLongToBeat for a game name. Returns None when there is no good match.
pub fn lookup(agent: &ureq::Agent, auth: &Mutex<HltbAuth>, query: &str) -> Result<Option<Hltb>, String> {
    if query.trim().is_empty() {
        return Ok(None);
    }
    let mut last_err = String::new();
    for attempt in 0..2 {
        let (token, hp_key, hp_val) = get_token(agent, auth)?;
        let body = search_body(query, hp_key.as_deref(), hp_val.as_deref());
        let mut headers = vec![
            ("Referer", "https://howlongtobeat.com/"),
            ("Origin", "https://howlongtobeat.com"),
            ("Accept", "*/*"),
            ("Content-Type", "application/json"),
        ];
        let token_ref = token.as_str();
        headers.push(("x-auth-token", token_ref));
        let mut req = agent.post(SEARCH_URL);
        for (k, v) in &headers {
            req = req.set(k, v);
        }
        match req.send_json(body) {
            Ok(resp) => {
                let value = resp.into_json::<Value>().map_err(|e| format!("Bad JSON: {}", e))?;
                return parse_results(query, &value);
            }
            Err(ureq::Error::Status(code, _)) if (code == 401 || code == 403) && attempt == 0 => {
                clear_token(auth);
                last_err = format!("HTTP {}", code);
                std::thread::sleep(Duration::from_millis(300));
            }
            Err(e) => {
                last_err = http::error_text(e);
                break;
            }
        }
    }
    Err(last_err)
}

fn parse_results(query: &str, value: &Value) -> Result<Option<Hltb>, String> {
    // A soft error (for example "Access Denied") is not a real "no match" result.
    // Do not cache it as a miss; try again on the next refresh.
    if let Some(err) = value.get("error").and_then(|v| v.as_str()) {
        return Err(err.to_string());
    }
    let data = match value.get("data").and_then(|d| d.as_array()) {
        Some(d) => d,
        None => return Err("HowLongToBeat returned an unexpected response".to_string()),
    };
    if data.is_empty() {
        return Ok(None);
    }
    let qn = normalize_name(query);
    let candidates: Vec<(String, &Value)> = data
        .iter()
        .filter_map(|item| {
            let name = item.get("game_name").and_then(|v| v.as_str())?;
            Some((name.to_string(), item))
        })
        .collect();
    let picked = match best_name_match(query, &candidates) {
        Some(p) => p,
        None => return Ok(None),
    };
    let main = as_i64(picked.get("comp_main")).unwrap_or(0);
    let extra = as_i64(picked.get("comp_plus")).unwrap_or(0);
    let completionist = as_i64(picked.get("comp_100")).unwrap_or(0);
    let all_styles = as_i64(picked.get("comp_all")).unwrap_or(0);
    if main <= 0 && extra <= 0 && completionist <= 0 && all_styles <= 0 {
        return Ok(None);
    }
    let id = match as_i64(picked.get("game_id")) {
        Some(id) => id,
        None => return Ok(None),
    };
    let matched_name = picked.get("game_name").and_then(|v| v.as_str()).unwrap_or(query).to_string();
    // A near-exact name match is needed; HLTB search is fuzzy.
    let mn = normalize_name(&matched_name);
    let exact_or_similar = mn == qn || mn.starts_with(&qn) || qn.starts_with(&mn);
    if !exact_or_similar && qn.split(' ').count() > 1 {
        // Accept when all query words are in the matched name.
        let all_words = qn.split(' ').all(|w| mn.split(' ').any(|x| x == w));
        if !all_words {
            return Ok(None);
        }
    }
    Ok(Some(Hltb {
        id,
        matched_name,
        main_seconds: main.max(0),
        extra_seconds: extra.max(0),
        completionist_seconds: completionist.max(0),
        all_styles_seconds: all_styles.max(0),
        url: format!("https://howlongtobeat.com/game/{}", id),
        fetched_at: now_secs(),
    }))
}
