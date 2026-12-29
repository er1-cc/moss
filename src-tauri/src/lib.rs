mod background;
mod commands;
mod db;
mod features;
mod launcher;
mod models;
mod recap;
mod services;
mod sources;
mod state;
mod store_search;
mod store_install;
mod vpad;

pub fn run_vpad(args: &[String]) -> i32 {
    vpad::run_cli(args)
}

use services::artwork::IgdbToken;
use services::hltb::HltbAuth;
use state::AppState;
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
            let keys_path = base.join("keys.json");
            let conn = db::open(&db_path)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            app.manage(AppState {
                db: Mutex::new(conn),
                db_path,
                keys_path,
                agent: services::http::agent(),
                hltb_auth: Mutex::new(HltbAuth::default()),
                igdb_token: Mutex::new(IgdbToken::default()),
                vpad: Mutex::new(None),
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
            commands::get_recap,
            recap::get_recap_ext,
            store_search::search_store_games,
            store_install::get_store_tools,
            store_install::install_store_game,
            store_install::refresh_store_libraries,
            background::list_image_files,
            background::read_background_image,
            commands::get_game_meta,
            commands::refresh_library_data,
            commands::refresh_game_data,
            commands::get_achievements,
            commands::get_achievements_summary,
            commands::get_data_status,
            commands::save_data_keys,
            commands::clear_data_keys,
            features::get_proton_status,
            features::install_proton_ge,
            features::get_game_profile,
            features::save_game_profile,
            features::open_prefix,
            features::run_winecfg,
            features::install_dll,
            features::get_overlay_config,
            features::save_overlay_config,
            features::list_plugins,
            features::set_plugin_enabled,
            features::open_plugins_folder,
            features::get_controllers,
            features::backup_saves,
            features::list_backups,
            features::restore_backup,
            features::delete_backup,
            features::search_cover_options,
            features::set_game_cover,
            features::get_launch_preview,
            features::get_collections,
            features::create_collection,
            features::delete_collection,
            features::set_collection_game,
            features::get_game_tags,
            features::save_game_tags,
            features::export_library_json,
            features::import_library_json,
            features::get_cloud_status,
            features::cloud_push,
            features::cloud_pull,
            features::check_for_update,
            features::install_update,
            features::run_plugin_action,
            features::get_virtual_pad_status,
            features::start_virtual_pad,
            features::stop_virtual_pad,
            features::list_screenshots,
            features::take_screenshot,
            features::delete_screenshot,
            features::list_mods,
            features::import_mod,
            features::set_mod_enabled,
            features::delete_mod,
            features::export_collection_json,
            features::import_collection_json,
            features::list_themes,
            features::get_custom_theme,
            features::open_themes_folder,
            features::get_player_history,
            features::test_cloud
        ])
        .run(tauri::generate_context!())
        .expect("error while running Moss");
}
