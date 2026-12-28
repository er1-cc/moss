use crate::{db, launcher, models::{Game, Recap, Settings}, sources};
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::State;

pub struct AppState {
    pub db: Mutex<Connection>,
    pub db_path: PathBuf,
}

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
    let conn = lock(&state)?;
    let game = db::get_game(&conn, &id)?;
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
