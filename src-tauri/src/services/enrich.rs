use crate::db;
use crate::models::{Game, GameMeta, RefreshReport};
use crate::services::{achievements, artwork, hltb, keys, now_secs, steam};
use crate::state::AppState;
use std::time::Duration;

const HLTB_HIT_TTL: i64 = 30 * 86400;
const HLTB_MISS_TTL: i64 = 7 * 86400;
const STATS_TTL: i64 = 6 * 3600;
const ART_TTL: i64 = 30 * 86400;
const ACH_TTL: i64 = 15 * 60;

pub fn refresh(state: &AppState, only_id: Option<&str>, force: bool) -> Result<RefreshReport, String> {
    let cfg = keys::load(&state.keys_path);
    let steam_id = keys::effective_steam_id(&cfg);

    let (games, meta) = {
        let conn = state.db.lock().map_err(|_| "Database is locked".to_string())?;
        let games = match only_id {
            Some(id) => vec![db::get_game(&conn, id)?],
            None => db::list_games(&conn)?,
        };
        (games, db::list_meta(&conn)?)
    };

    let mut report = RefreshReport {
        checked: games.len(),
        ..Default::default()
    };

    for game in games {
        let m = meta.get(&game.id).cloned().unwrap_or_default();
        refresh_hltb(state, &game, &m, force, &mut report);
        refresh_stats(state, &game, &m, force, &mut report);
        refresh_artwork(state, &game, &m, &cfg, force, &mut report);
        refresh_achievements(state, &game, &cfg, steam_id.as_deref(), force, &mut report);
    }
    Ok(report)
}

fn refresh_hltb(state: &AppState, game: &Game, m: &GameMeta, force: bool, report: &mut RefreshReport) {
    let now = now_secs();
    let ttl = if m.hltb.is_some() { HLTB_HIT_TTL } else { HLTB_MISS_TTL };
    let stale = !m.hltb_checked || force || m.hltb_fetched_at.map_or(true, |t| now - t > ttl);
    if !stale {
        return;
    }
    match hltb::lookup(&state.agent, &state.hltb_auth, &game.name) {
        Ok(found) => {
            if found.is_some() {
                report.hltb_found += 1;
            }
            let at = now_secs();
            if let Ok(conn) = state.db.lock() {
                if let Err(e) = db::upsert_hltb(&conn, &game.id, found.as_ref(), at) {
                    report.errors.push(format!("HowLongToBeat cache ({}): {}", game.name, e));
                }
            }
        }
        Err(e) => report.errors.push(format!("HowLongToBeat ({}): {}", game.name, e)),
    }
    // Be gentle with HowLongToBeat: one search at a time, with a short gap.
    std::thread::sleep(Duration::from_millis(250));
}

fn refresh_stats(state: &AppState, game: &Game, m: &GameMeta, force: bool, report: &mut RefreshReport) {
    if game.store != "steam" || game.app_id.is_empty() || !game.app_id.chars().all(|c| c.is_ascii_digit()) {
        return;
    }
    let now = now_secs();
    let stale = !m.stats_checked || force || m.stats_fetched_at.map_or(true, |t| now - t > STATS_TTL);
    if !stale {
        return;
    }
    match steam::fetch_stats(&state.agent, &game.app_id) {
        Ok(stats) => {
            report.stats_found += 1;
            if let Ok(conn) = state.db.lock() {
                if let Err(e) = db::upsert_stats(&conn, &game.id, &stats) {
                    report.errors.push(format!("Steam stats cache ({}): {}", game.name, e));
                }
                if let Some(players) = stats.current_players {
                    let _ = db::add_player_point(&conn, &game.id, stats.fetched_at, players);
                }
            }
        }
        Err(e) => report.errors.push(format!("Steam stats ({}): {}", game.name, e)),
    }
}

fn refresh_artwork(
    state: &AppState,
    game: &Game,
    m: &GameMeta,
    cfg: &keys::Keys,
    force: bool,
    report: &mut RefreshReport,
) {
    let have_keys = !cfg.steamgriddb_api_key.trim().is_empty() || keys::igdb_configured(cfg);
    if !have_keys {
        return;
    }
    let now = now_secs();
    let stale = force || m.cover_fetched_at.map_or(true, |t| now - t > ART_TTL);
    if !stale {
        return;
    }
    match artwork::fetch_artwork(
        &state.agent,
        cfg,
        &state.igdb_token,
        &game.store,
        &game.app_id,
        &game.name,
    ) {
        Ok(found) => {
            if found.is_some() {
                report.covers_found += 1;
            }
            let (url, source) = match &found {
                Some((u, s)) => (Some(u.as_str()), s.as_str()),
                None => (None, ""),
            };
            let at = now_secs();
            if let Ok(conn) = state.db.lock() {
                if let Err(e) = db::set_artwork(&conn, &game.id, url, source, at) {
                    report.errors.push(format!("Cover art cache ({}): {}", game.name, e));
                }
            }
        }
        Err(e) => report.errors.push(format!("Cover art ({}): {}", game.name, e)),
    }
}

fn refresh_achievements(
    state: &AppState,
    game: &Game,
    cfg: &keys::Keys,
    steam_id: Option<&str>,
    force: bool,
    report: &mut RefreshReport,
) {
    if game.store == "emulator" {
        refresh_emulator_achievements(state, game, cfg, force, report);
        return;
    }
    if game.store != "steam" || game.app_id.is_empty() || !game.app_id.chars().all(|c| c.is_ascii_digit()) {
        return;
    }
    let existing = match state.db.lock() {
        Ok(conn) => db::get_achievement_sync(&conn, &game.id).ok().flatten(),
        Err(_) => return,
    };
    let now = now_secs();
    let has_key = !cfg.steam_api_key.trim().is_empty() && steam_id.is_some();
    let online_fresh = existing.as_ref().map_or(false, |s| {
        s.source == "Steam API" && now - s.fetched_at < ACH_TTL && s.status != "error"
    });
    let should_online = has_key && (force || !online_fresh);
    let existing_good = existing
        .as_ref()
        .map_or(false, |s| s.total > 0 && s.status == "ok");
    let mut settled = false;
    let mut online_err: Option<String> = None;

    if should_online {
        let key = cfg.steam_api_key.trim();
        let sid = steam_id.unwrap_or("");
        match achievements::fetch_online(&state.agent, &game.app_id, key, sid) {
            Ok(list) => {
                let status = if list.is_empty() { "none" } else { "ok" };
                let at = now_secs();
                let saved = match state.db.lock() {
                    Ok(conn) => db::save_achievements(&conn, &game.id, &list, status, None, "Steam API", at),
                    Err(_) => Err("Database is locked".to_string()),
                };
                match saved {
                    Ok(()) => {
                        report.achievements_synced += 1;
                        settled = true;
                    }
                    Err(e) => report
                        .errors
                        .push(format!("Steam achievements cache ({}): {}", game.name, e)),
                }
            }
            Err(e) => {
                let msg = format!("Steam achievements ({}): {}", game.name, e);
                report.errors.push(msg);
                online_err = Some(e);
                // Keep working existing data instead of replacing it with an error.
                if existing_good {
                    settled = true;
                }
            }
        }
    }

    if settled {
        return;
    }
    if !should_online && has_key && online_fresh {
        return;
    }
    if existing_good && existing.as_ref().map_or(false, |s| s.source == "Steam API") {
        return;
    }

    // Local Steam achievement cache: real data, no API key needed.
    match achievements::read_local(&game.app_id, steam_id) {
        Ok(Some(local)) => {
            let status = if local.achievements.is_empty() { "none" } else { "ok" };
            let unlocked = local.achievements.iter().filter(|a| a.unlocked).count() as i64;
            let same = existing.as_ref().map_or(false, |s| {
                s.source == "Steam local cache"
                    && s.status == status
                    && s.fetched_at == local.fetched_at
                    && s.total == local.achievements.len() as i64
                    && s.unlocked == unlocked
            });
            if same {
                return;
            }
            let saved = match state.db.lock() {
                Ok(conn) => db::save_achievements(
                    &conn,
                    &game.id,
                    &local.achievements,
                    status,
                    None,
                    "Steam local cache",
                    local.fetched_at,
                ),
                Err(_) => Err("Database is locked".to_string()),
            };
            match saved {
                Ok(()) => report.achievements_synced += 1,
                Err(e) => report
                    .errors
                    .push(format!("Steam achievements cache ({}): {}", game.name, e)),
            }
        }
        Ok(None) => {
            if let Some(err) = online_err {
                if let Ok(conn) = state.db.lock() {
                    let _ = db::save_achievement_error(&conn, &game.id, &err, now_secs());
                }
            }
        }
        Err(e) => report
            .errors
            .push(format!("Steam local achievements ({}): {}", game.name, e)),
    }
}

fn refresh_emulator_achievements(
    state: &AppState,
    game: &Game,
    cfg: &keys::Keys,
    force: bool,
    report: &mut RefreshReport,
) {
    if !keys::retroachievements_configured(cfg) {
        return;
    }
    let existing = match state.db.lock() {
        Ok(conn) => db::get_achievement_sync(&conn, &game.id).ok().flatten(),
        Err(_) => return,
    };
    let now = now_secs();
    let fresh = existing.as_ref().map_or(false, |s| {
        s.source == "RetroAchievements" && now - s.fetched_at < ACH_TTL && s.status != "error"
    });
    if !force && fresh {
        return;
    }
    match crate::services::retroachievements::fetch_for_game(
        &state.agent,
        &cfg.ra_username,
        &cfg.ra_api_key,
        game,
    ) {
        Ok(found) => {
            let list = found.unwrap_or_default();
            let status = if list.is_empty() { "none" } else { "ok" };
            let at = now_secs();
            let saved = match state.db.lock() {
                Ok(conn) => db::save_achievements(
                    &conn,
                    &game.id,
                    &list,
                    status,
                    None,
                    "RetroAchievements",
                    at,
                ),
                Err(_) => Err("Database is locked".to_string()),
            };
            match saved {
                Ok(()) => {
                    if status == "ok" {
                        report.achievements_synced += 1;
                    }
                }
                Err(e) => report
                    .errors
                    .push(format!("RetroAchievements cache ({}): {}", game.name, e)),
            }
        }
        Err(e) => report
            .errors
            .push(format!("RetroAchievements ({}): {}", game.name, e)),
    }
}
