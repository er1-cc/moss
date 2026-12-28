use crate::models::SteamStats;
use crate::services::{as_f64, as_i64, http, now_secs};

fn fetch_steamraw(agent: &ureq::Agent, appid: &str) -> Result<SteamStats, String> {
    let url = format!("https://steamraw.com/api/app/{}", appid);
    let v = http::get_json(agent, &url, &[])?;
    let peak = as_i64(v.get("players_peak_all")).filter(|n| *n > 0);
    let current = as_i64(v.get("players_now")).filter(|n| *n >= 0);
    let review_percent = as_f64(v.get("review_pct"));
    let positive = as_i64(v.get("review_positive")).filter(|n| *n > 0);
    let negative = as_i64(v.get("review_negative")).filter(|n| *n > 0);
    let mut total = as_i64(v.get("review_total")).filter(|n| *n > 0);
    if let (Some(p), Some(n)) = (positive, negative) {
        if total.map_or(true, |t| t < p) {
            total = Some(p + n);
        }
    }
    if peak.is_none() && review_percent.is_none() && positive.is_none() {
        return Err("SteamRaw returned no stats".to_string());
    }
    Ok(SteamStats {
        app_id: appid.to_string(),
        current_players: current,
        peak_players: peak,
        peak_scope: if peak.is_some() { "all-time".to_string() } else { String::new() },
        review_percent,
        review_positive: positive,
        review_total: total,
        review_label: v.get("review_label").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        source: "SteamRaw".to_string(),
        fetched_at: now_secs(),
    })
}

fn fetch_open_steamdb(agent: &ureq::Agent, appid: &str) -> Result<SteamStats, String> {
    let url = format!("https://steam.catjuly.dev/v1/apps/{}", appid);
    let v = http::get_json(agent, &url, &[])?;
    let reviews = v.get("reviews");
    let positive = as_i64(reviews.and_then(|r| r.get("positive"))).filter(|n| *n > 0);
    let total = as_i64(reviews.and_then(|r| r.get("total"))).filter(|n| *n > 0);
    let percent = as_f64(reviews.and_then(|r| r.get("positive_percent")));
    let label = reviews
        .and_then(|r| r.get("description"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();

    let current = http::get_json(
        agent,
        &format!(
            "https://api.steampowered.com/ISteamUserStats/GetNumberOfCurrentPlayers/v1/?appid={}",
            appid
        ),
        &[],
    )
    .ok()
    .and_then(|c| as_i64(c.get("response").and_then(|r| r.get("player_count"))))
    .filter(|n| *n >= 0);

    let mut peak: Option<i64> = None;
    if let Ok(p) = http::get_json(agent, &format!("https://steam.catjuly.dev/v1/players/{}", appid), &[]) {
        if let Some(samples) = p.get("samples").and_then(|s| s.as_array()) {
            for s in samples {
                if let Some(n) = as_i64(s.get("players")) {
                    peak = Some(peak.map_or(n, |m: i64| m.max(n)));
                }
            }
        }
    }
    if positive.is_none() && current.is_none() && peak.is_none() {
        return Err("No Steam stats found".to_string());
    }
    let scope = if peak.is_some() { "today" } else { "" };
    if let Some(t) = total {
        let calc = percent.map(|p| (p / 100.0) * t as f64);
        let _ = calc;
    }
    Ok(SteamStats {
        app_id: appid.to_string(),
        current_players: current,
        peak_players: peak,
        peak_scope: scope.to_string(),
        review_percent: percent,
        review_positive: positive,
        review_total: total,
        review_label: label,
        source: "Steam / Open-SteamDB".to_string(),
        fetched_at: now_secs(),
    })
}

/// Steam chart stats: all-time peak players and review score.
/// SteamDB has no public API and blocks page reads, so SteamRaw is the first
/// source, with Open-SteamDB + Steam Web API as a fallback.
pub fn fetch_stats(agent: &ureq::Agent, appid: &str) -> Result<SteamStats, String> {
    if appid.is_empty() || !appid.chars().all(|c| c.is_ascii_digit()) {
        return Err("not a Steam app ID".to_string());
    }
    match fetch_steamraw(agent, appid) {
        Ok(s) => Ok(s),
        Err(first) => fetch_open_steamdb(agent, appid).map_err(|second| format!("{}; fallback: {}", first, second)),
    }
}
