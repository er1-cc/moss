use crate::models::{
    AchievementsView, AchievementSummaryView, DataStatus, Game, GameMeta, KeysInput, Recap, RefreshReport,
    Settings,
};
use crate::state::AppState;
use crate::services::{self, keys};
use crate::{db, launcher, sources};
use rusqlite::Connection;
use std::collections::HashMap;
use tauri::State;

fn lock<'a>(state: &'a State<'_, AppState>) -> Result<std::sync::MutexGuard<'a, Connection>, String> {
    state.db.lock().map_err(|_| "Database is locked".to_string())
}

#[tauri::command]
pub fn scan_games(state: State<'_, AppState>) -> Result<Vec<Game>, String> {
    let found = sources::detect_all();
    let conn = lock(&state)?;
    db::replace_games(&conn, &found)?;
    db::list_games(&conn)
}

#[tauri::command]
pub fn list_games(state: State<'_, AppState>) -> Result<Vec<Game>, String> {
    let conn = lock(&state)?;
    db::list_games(&conn)
}

#[tauri::command]
pub fn launch_game(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let game = {
        let conn = lock(&state)?;
        let game = db::get_game(&conn, &id)?;
        let _ = db::get_profile(&conn, &id);
        game
    };
    crate::features::ensure_virtual_pad(&state, &id);
    let conn = lock(&state)?;
    launcher::launch(&state.db_path, &conn, &game)
}

#[tauri::command]
pub fn set_hidden(state: State<'_, AppState>, id: String, hidden: bool) -> Result<(), String> {
    let conn = lock(&state)?;
    db::set_flag(&conn, "hidden_games", &id, hidden)
}

#[tauri::command]
pub fn set_favourite(state: State<'_, AppState>, id: String, favourite: bool) -> Result<(), String> {
    let conn = lock(&state)?;
    db::set_flag(&conn, "favourites", &id, favourite)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<Settings, String> {
    let conn = lock(&state)?;
    Ok(db::get_settings(&conn))
}

#[tauri::command]
pub fn save_settings(state: State<'_, AppState>, settings: Settings) -> Result<(), String> {
    let conn = lock(&state)?;
    db::save_settings(&conn, &settings)
}

#[tauri::command]
pub fn get_recap(state: State<'_, AppState>, period: String) -> Result<Recap, String> {
    let conn = lock(&state)?;
    db::get_recap(&conn, &period)
}

#[tauri::command]
pub fn get_game_meta(state: State<'_, AppState>) -> Result<HashMap<String, GameMeta>, String> {
    let conn = lock(&state)?;
    db::list_meta(&conn)
}

#[tauri::command]
pub async fn refresh_library_data(
    state: State<'_, AppState>,
    force: bool,
) -> Result<RefreshReport, String> {
    services::enrich::refresh(&state, None, force)
}

#[tauri::command]
pub async fn refresh_game_data(
    state: State<'_, AppState>,
    id: String,
    force: bool,
) -> Result<RefreshReport, String> {
    services::enrich::refresh(&state, Some(&id), force)
}

#[tauri::command]
pub fn get_achievements(state: State<'_, AppState>, id: String) -> Result<AchievementsView, String> {
    let conn = lock(&state)?;
    let game = db::get_game(&conn, &id)?;
    let sync = db::get_achievement_sync(&conn, &id)?;
    let achievements = db::get_achievements(&conn, &id)?;
    let cfg = keys::load(&state.keys_path);
    let steam_id = keys::effective_steam_id(&cfg);
    let is_steam = game.store == "steam";
    let is_emu = game.store == "emulator";
    Ok(AchievementsView {
        game_id: id,
        supported: is_steam || is_emu,
        has_key: if is_steam {
            !cfg.steam_api_key.trim().is_empty() && steam_id.is_some()
        } else if is_emu {
            keys::retroachievements_configured(&cfg)
        } else {
            false
        },
        steam_id,
        sync,
        achievements,
    })
}

#[tauri::command]
pub fn get_achievements_summary(state: State<'_, AppState>) -> Result<AchievementSummaryView, String> {
    let conn = lock(&state)?;
    let games = db::achievement_summary(&conn)?;
    let cfg = keys::load(&state.keys_path);
    let steam_id = keys::effective_steam_id(&cfg);
    let total_unlocked = games.iter().map(|g| g.unlocked).sum();
    let total_available = games.iter().map(|g| g.total).sum();
    Ok(AchievementSummaryView {
        has_key: !cfg.steam_api_key.trim().is_empty() && steam_id.is_some(),
        steam_id,
        total_unlocked,
        total_available,
        games,
    })
}

#[tauri::command]
pub fn get_data_status(state: State<'_, AppState>) -> DataStatus {
    keys::status(&state.keys_path)
}

#[tauri::command]
pub fn save_data_keys(state: State<'_, AppState>, input: KeysInput) -> Result<DataStatus, String> {
    keys::apply_input(&state.keys_path, &input)?;
    Ok(keys::status(&state.keys_path))
}

#[tauri::command]
pub fn clear_data_keys(state: State<'_, AppState>) -> Result<DataStatus, String> {
    keys::clear_keys(&state.keys_path)?;
    Ok(keys::status(&state.keys_path))
}
