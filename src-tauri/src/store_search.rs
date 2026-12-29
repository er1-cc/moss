use crate::db;
use crate::models::{StoreMatch, StoreSearchResult};
use crate::services::artwork::{clear_igdb_token, igdb_access_token};
use crate::services::{as_f64, as_i64, hltb, http, keys, normalize_name, url_encode};
use crate::state::AppState;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::time::Duration;
use tauri::State;

const CHEAPSHARK_BASE: &str = "https://www.cheapshark.com/api/1.0";

fn clean_query(query: &str) -> String {
    query.trim().chars().take(100).collect::<String>().trim().to_string()
}

fn norm(s: &str) -> String {
    normalize_name(s)
}

fn push_unique(list: &mut Vec<String>, value: String) {
    let value = value.trim().to_string();
    if value.is_empty() {
        return;
    }
    if !list.iter().any(|v| v.eq_ignore_ascii_case(&value)) {
        list.push(value);
    }
}

fn parse_price(s: &str) -> Option<f64> {
    s.trim().parse::<f64>().ok()
}

fn date_from_unix(ts: Option<i64>) -> Option<String> {
    let ts = ts?;
    chrono::DateTime::from_timestamp(ts, 0).map(|d| d.format("%Y-%m-%d").to_string())
}

fn steam_platforms(agent: &ureq::Agent, appid: &str) -> Vec<String> {
    if appid.is_empty() || !appid.chars().all(|c| c.is_ascii_digit()) {
        return Vec::new();
    }
    let url = format!(
        "https://store.steampowered.com/api/appdetails?appids={}&cc=US&l=en",
        appid
    );
    let v = match http::get_json(agent, &url, &[]) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let data = match v.get(appid).and_then(|x| x.get("data")) {
        Some(d) => d,
        None => return Vec::new(),
    };
    let mut out = Vec::new();
    if data
        .get("platforms")
        .and_then(|p| p.get("windows"))
        .and_then(|x| x.as_bool())
        .unwrap_or(false)
    {
        push_unique(&mut out, "Windows".to_string());
    }
    if data
        .get("platforms")
        .and_then(|p| p.get("mac"))
        .and_then(|x| x.as_bool())
        .unwrap_or(false)
    {
        push_unique(&mut out, "macOS".to_string());
    }
    if data
        .get("platforms")
        .and_then(|p| p.get("linux"))
        .and_then(|x| x.as_bool())
        .unwrap_or(false)
    {
        push_unique(&mut out, "Linux".to_string());
    }
    out
}

fn igdb_search(
    agent: &ureq::Agent,
    cfg: &keys::Keys,
    cache: &std::sync::Mutex<crate::services::artwork::IgdbToken>,
    query: &str,
) -> Result<Vec<StoreSearchResult>, String> {
    if !keys::igdb_configured(cfg) {
        return Ok(Vec::new());
    }
    let escaped = query.replace('\\', "\\\\").replace('"', "\\\"");
    let body = format!(
        "search \"{}\"; fields name,first_release_date,rating,rating_count,total_rating,total_rating_count,aggregated_rating,aggregated_rating_count,summary,cover.url,platforms.name,websites.url,game_time_to_beats.normally,game_time_to_beats.completely,game_time_to_beats.hastily; where version_parent = null; limit 20;",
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
                let mut out = Vec::new();
                for game in arr {
                    let name = game.get("name").and_then(|x| x.as_str()).unwrap_or("").trim();
                    if name.is_empty() {
                        continue;
                    }
                    let id = as_i64(game.get("id")).unwrap_or(0);
                    let mut platforms = Vec::new();
                    if let Some(items) = game.get("platforms").and_then(|p| p.as_array()) {
                        for p in items {
                            if let Some(n) = p.get("name").and_then(|x| x.as_str()) {
                                push_unique(&mut platforms, n.to_string());
                            }
                        }
                    }
                    let mut image_url: Option<String> = None;
                    if let Some(u) = game.pointer("/cover/url").and_then(|x| x.as_str()) {
                        let mut url = u.replace("t_thumb", "t_cover_big");
                        if let Some(rest) = url.strip_prefix("//") {
                            url = format!("https://{}", rest);
                        } else if let Some(rest) = url.strip_prefix("http://") {
                            url = format!("https://{}", rest);
                        }
                        if !url.is_empty() {
                            image_url = Some(url);
                        }
                    }
                    let mut store_url: Option<String> = None;
                    if let Some(items) = game.get("websites").and_then(|w| w.as_array()) {
                        for w in items {
                            if let Some(u) = w.get("url").and_then(|x| x.as_str()) {
                                if u.contains("store.steampowered.com") {
                                    store_url = Some(u.to_string());
                                    break;
                                }
                                if store_url.is_none() {
                                    store_url = Some(u.to_string());
                                }
                            }
                        }
                    }
                    let rating = as_f64(game.get("total_rating"))
                        .or_else(|| as_f64(game.get("rating")))
                        .or_else(|| as_f64(game.get("aggregated_rating")))
                        .filter(|n| *n > 0.0);
                    let review_count = as_i64(game.get("total_rating_count"))
                        .or_else(|| as_i64(game.get("rating_count")))
                        .or_else(|| as_i64(game.get("aggregated_rating_count")))
                        .filter(|n| *n > 0);
                    let mut hltb_seconds: Option<i64> = None;
                    if let Some(beats) = game.get("game_time_to_beats").and_then(|b| b.as_array()) {
                        if let Some(first) = beats.first() {
                            hltb_seconds = as_i64(first.get("normally"))
                                .filter(|n| *n > 0)
                                .or_else(|| as_i64(first.get("completely")).filter(|n| *n > 0))
                                .or_else(|| as_i64(first.get("hastily")).filter(|n| *n > 0));
                        }
                    }
                    out.push(StoreSearchResult {
                        id: format!("igdb:{}", id),
                        title: name.to_string(),
                        summary: game.get("summary").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                        platforms,
                        image_url,
                        release_date: date_from_unix(as_i64(game.get("first_release_date"))),
                        rating,
                        review_text: None,
                        review_count,
                        lowest_price: None,
                        lowest_price_store: None,
                        deal_url: None,
                        store_url,
                        hltb_main_seconds: hltb_seconds,
                        hltb_url: None,
                        owned: false,
                        source: "IGDB".to_string(),
                        store_matches: Vec::new(),
                    });
                }
                return Ok(out);
            }
            Err(ureq::Error::Status(401, _)) if attempt == 0 => clear_igdb_token(cache),
            Err(e) => return Err(format!("IGDB: {}", http::error_text(e))),
        }
    }
    Err("IGDB request failed".to_string())
}

fn cheap_store_names(agent: &ureq::Agent) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let url = format!("{}/stores", CHEAPSHARK_BASE);
    if let Ok(v) = http::get_json(agent, &url, &[]) {
        if let Some(items) = v.as_array() {
            for item in items {
                if let (Some(id), Some(name)) = (
                    item.get("storeID").and_then(|x| x.as_str()),
                    item.get("storeName").and_then(|x| x.as_str()),
                ) {
                    map.insert(id.to_string(), name.to_string());
                }
            }
        }
    }
    map
}

fn cheap_search(agent: &ureq::Agent, query: &str) -> Result<Vec<StoreSearchResult>, String> {
    let url = format!("{}/games?title={}&exact=0", CHEAPSHARK_BASE, url_encode(query));
    let v = http::get_json(agent, &url, &[])?;
    let items = match v.as_array() {
        Some(a) => a,
        None => return Ok(Vec::new()),
    };
    let stores = cheap_store_names(agent);
    let mut out = Vec::new();
    for item in items.iter().take(8) {
        let game_id = item.get("gameID").and_then(|x| x.as_str()).unwrap_or("").trim();
        if game_id.is_empty() {
            continue;
        }
        let title = item
            .get("external")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if title.is_empty() {
            continue;
        }
        let mut result = StoreSearchResult {
            id: format!("cheapshark:{}", game_id),
            title: title.clone(),
            summary: String::new(),
            platforms: Vec::new(),
            image_url: item.get("thumb").and_then(|x| x.as_str()).filter(|s| !s.is_empty()).map(|s| s.to_string()),
            release_date: None,
            rating: None,
            review_text: None,
            review_count: None,
            lowest_price: None,
            lowest_price_store: None,
            deal_url: None,
            store_url: None,
            hltb_main_seconds: None,
            hltb_url: None,
            owned: false,
            source: "CheapShark".to_string(),
            store_matches: Vec::new(),
        };
        let detail_url = format!("{}/games?id={}", CHEAPSHARK_BASE, url_encode(game_id));
        if let Ok(detail) = http::get_json(agent, &detail_url, &[]) {
            if let Some(info) = detail.get("info") {
                if let Some(t) = info.get("title").and_then(|x| x.as_str()) {
                    if !t.trim().is_empty() {
                        result.title = t.trim().to_string();
                    }
                }
                if let Some(u) = info.get("thumb").and_then(|x| x.as_str()) {
                    if !u.is_empty() {
                        result.image_url = Some(u.to_string());
                    }
                }
                if let Some(appid) = info.get("steamAppID").and_then(|x| x.as_str()) {
                    if !appid.is_empty() {
                        result.store_url = Some(format!("https://store.steampowered.com/app/{}/", appid));
                        result.platforms = steam_platforms(agent, appid);
                    }
                }
            }
            let mut best: Option<(f64, String, String)> = None;
            if let Some(deals) = detail.get("deals").and_then(|d| d.as_array()) {
                for deal in deals {
                    let price = deal.get("price").and_then(|x| x.as_str()).unwrap_or("");
                    if let Some(p) = parse_price(price) {
                        let store = deal.get("storeID").and_then(|x| x.as_str()).unwrap_or("").to_string();
                        let deal_id = deal.get("dealID").and_then(|x| x.as_str()).unwrap_or("").to_string();
                        if best.as_ref().map_or(true, |(bp, _, _)| p < *bp) {
                            best = Some((p, store, deal_id));
                        }
                    }
                }
            }
            if let Some((_, store_id, deal_id)) = best {
                if !deal_id.is_empty() {
                    result.lowest_price_store = Some(
                        stores
                            .get(&store_id)
                            .cloned()
                            .unwrap_or_else(|| format!("Store {}", store_id)),
                    );
                    result.deal_url = Some(format!(
                        "https://www.cheapshark.com/redirect?dealID={}",
                        url_encode(&deal_id)
                    ));
                    let deal_url = format!("{}/deals?id={}", CHEAPSHARK_BASE, url_encode(&deal_id));
                    if let Ok(deal) = http::get_json(agent, &deal_url, &[]) {
                        if let Some(info) = deal.get("gameInfo") {
                            if let Some(price) = info.get("salePrice").and_then(|x| x.as_str()) {
                                if !price.is_empty() {
                                    result.lowest_price = Some(price.to_string());
                                }
                            }
                            if result.lowest_price.is_none() {
                                if let Some(price) = item.get("cheapest").and_then(|x| x.as_str()) {
                                    if !price.is_empty() {
                                        result.lowest_price = Some(price.to_string());
                                    }
                                }
                            }
                            result.rating = as_f64(info.get("steamRatingPercent"))
                                .or_else(|| as_f64(info.get("metacriticScore")))
                                .filter(|n| *n > 0.0);
                            result.review_text = info
                                .get("steamRatingText")
                                .and_then(|x| x.as_str())
                                .filter(|s| !s.is_empty())
                                .map(|s| s.to_string());
                            result.review_count = as_i64(info.get("steamRatingCount")).filter(|n| *n > 0);
                            result.release_date = date_from_unix(as_i64(info.get("releaseDate")));
                            if let Some(u) = info.get("thumb").and_then(|x| x.as_str()) {
                                if !u.is_empty() {
                                    result.image_url = Some(u.to_string());
                                }
                            }
                        }
                    }
                }
            }
            if result.lowest_price.is_none() {
                if let Some(price) = item.get("cheapest").and_then(|x| x.as_str()) {
                    if !price.is_empty() {
                        result.lowest_price = Some(price.to_string());
                    }
                }
            }
        }
        if result.lowest_price.is_none() {
            if let Some(price) = item.get("cheapest").and_then(|x| x.as_str()) {
                if !price.is_empty() {
                    result.lowest_price = Some(price.to_string());
                }
            }
        }
        if result.platforms.is_empty() {
            push_unique(&mut result.platforms, "PC".to_string());
        }
        out.push(result);
    }
    Ok(out)
}

fn merge_into(results: &mut Vec<StoreSearchResult>, item: StoreSearchResult) {
    let key = norm(&item.title);
    if key.is_empty() {
        return;
    }
    if let Some(existing) = results.iter_mut().find(|r| norm(&r.title) == key) {
        if existing.summary.is_empty() {
            existing.summary = item.summary;
        }
        for p in item.platforms {
            push_unique(&mut existing.platforms, p);
        }
        if existing.image_url.is_none() {
            existing.image_url = item.image_url;
        }
        if existing.release_date.is_none() {
            existing.release_date = item.release_date;
        }
        if existing.rating.is_none() {
            existing.rating = item.rating;
        }
        if existing.review_text.is_none() {
            existing.review_text = item.review_text;
        }
        if existing.review_count.is_none() {
            existing.review_count = item.review_count;
        }
        if existing.lowest_price.is_none() {
            existing.lowest_price = item.lowest_price;
        }
        if existing.lowest_price_store.is_none() {
            existing.lowest_price_store = item.lowest_price_store;
        }
        if existing.deal_url.is_none() {
            existing.deal_url = item.deal_url;
        }
        if existing.store_url.is_none() {
            existing.store_url = item.store_url;
        }
        if existing.hltb_main_seconds.is_none() {
            existing.hltb_main_seconds = item.hltb_main_seconds;
        }
        if existing.hltb_url.is_none() {
            existing.hltb_url = item.hltb_url;
        }
        return;
    }
    results.push(item);
}

fn owned_titles(state: &AppState) -> HashSet<String> {
    let mut out = HashSet::new();
    if let Ok(conn) = state.db.lock() {
        if let Ok(games) = db::list_games(&conn) {
            for g in games {
                let n = norm(&g.name);
                if !n.is_empty() {
                    out.insert(n);
                }
            }
        }
    }
    out
}

fn match_in_library(title: &str, items: &[(String, String)]) -> Option<(String, String)> {
    let q = norm(title);
    if q.is_empty() || items.is_empty() {
        return None;
    }
    if let Some(exact) = items.iter().find(|(_, t)| norm(t) == q) {
        return Some(exact.clone());
    }
    let named: Vec<(String, usize)> = items
        .iter()
        .enumerate()
        .map(|(i, (_, t))| (t.clone(), i))
        .collect();
    crate::services::best_name_match(title, &named).map(|idx| items[*idx].clone())
}

fn owned_store_matches(title: &str, owned: &crate::store_install::OwnedLibrary) -> Vec<StoreMatch> {
    let mut out = Vec::new();
    for (store, items) in [
        ("epic", &owned.epic),
        ("gog", &owned.gog),
        ("amazon", &owned.amazon),
    ] {
        if let Some((id, lib_title)) = match_in_library(title, items) {
            out.push(StoreMatch {
                store: store.to_string(),
                id,
                title: lib_title,
            });
        }
    }
    out
}

#[tauri::command]
pub async fn search_store_games(state: State<'_, AppState>, query: String) -> Result<Vec<StoreSearchResult>, String> {
    let query = clean_query(&query);
    if query.chars().count() < 2 {
        return Err("Type at least 2 letters to search.".to_string());
    }
    let agent = state.agent.clone();
    let cfg = keys::load(&state.keys_path);
    let mut results: Vec<StoreSearchResult> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    match igdb_search(&agent, &cfg, &state.igdb_token, &query) {
        Ok(items) => {
            for item in items {
                merge_into(&mut results, item);
            }
        }
        Err(e) => errors.push(e),
    }

    match cheap_search(&agent, &query) {
        Ok(items) => {
            for item in items {
                merge_into(&mut results, item);
            }
        }
        Err(e) => errors.push(e),
    }

    if results.is_empty() && !errors.is_empty() {
        return Err(errors.join("; "));
    }

    let owned = owned_titles(&state);
    let store_libs = crate::store_install::stored_owned_library()
        .unwrap_or_else(crate::store_install::owned_library);
    for r in &mut results {
        r.owned = owned.contains(&norm(&r.title));
        r.store_matches = owned_store_matches(&r.title, &store_libs);
    }

    let mut hltb_checked = 0;
    for r in results.iter_mut().take(5) {
        if r.hltb_main_seconds.is_some() {
            continue;
        }
        hltb_checked += 1;
        if let Ok(Some(found)) = hltb::lookup(&agent, &state.hltb_auth, &r.title) {
            r.hltb_main_seconds = Some(found.main_seconds);
            r.hltb_url = Some(found.url);
        }
        if hltb_checked > 0 {
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    results.truncate(20);
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store_install::OwnedLibrary;

    fn lib() -> OwnedLibrary {
        OwnedLibrary {
            epic: vec![("epic1".to_string(), "Control".to_string())],
            gog: vec![("gog1".to_string(), "The Witcher 3: Wild Hunt".to_string())],
            amazon: vec![("amz1".to_string(), "Fallout New Vegas".to_string())],
        }
    }

    #[test]
    fn exact_match_ignores_case_and_punctuation() {
        let items = vec![("e1".to_string(), "Half-Life 2".to_string())];
        let m = match_in_library("half life 2", &items).unwrap();
        assert_eq!(m.0, "e1");
        assert!(match_in_library("", &items).is_none());
        assert!(match_in_library("Completely Different", &items).is_none());
    }

    #[test]
    fn matches_owned_games_on_each_store() {
        let lib = lib();
        let epic = owned_store_matches("Control", &lib);
        assert_eq!(epic.len(), 1);
        assert_eq!(epic[0].store, "epic");
        assert_eq!(epic[0].id, "epic1");

        let gog = owned_store_matches("The Witcher 3 - Wild Hunt", &lib);
        assert!(gog.iter().any(|m| m.store == "gog" && m.id == "gog1"));

        let amazon = owned_store_matches("Fallout: New Vegas", &lib);
        assert!(amazon.iter().any(|m| m.store == "amazon" && m.id == "amz1"));
    }

    #[test]
    fn finds_copy_on_more_than_one_store() {
        let mut lib = lib();
        lib.gog.push(("gog2".to_string(), "Control".to_string()));
        let matches = owned_store_matches("Control", &lib);
        assert_eq!(matches.len(), 2);
        assert!(matches.iter().any(|m| m.store == "epic"));
        assert!(matches.iter().any(|m| m.store == "gog" && m.id == "gog2"));
    }

    #[test]
    fn unowned_game_has_no_matches() {
        assert!(owned_store_matches("A Game I Do Not Own", &lib()).is_empty());
    }
}
