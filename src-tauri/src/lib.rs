mod commands;
mod db;
mod launcher;
mod models;
mod sources;

use commands::AppState;
use std::sync::Mutex;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let base = dirs::data_dir()
                .unwrap_or_else(|| std::path::PathBuf::from("."))
                .join("moss");
            std::fs::create_dir_all(&base)?;
            let db_path = base.join("moss.db");
            let conn = db::open(&db_path)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            app.manage(AppState {
                db: Mutex::new(conn),
                db_path,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::scan_games,
            commands::list_games,
            commands::launch_game,
            commands::set_hidden,
            commands::set_favourite,
            commands::get_settings,
            commands::save_settings,
            commands::get_recap
        ])
        .run(tauri::generate_context!())
        .expect("error while running Moss");
}
