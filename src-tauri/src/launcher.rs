use crate::models::Game;
use rusqlite::{params, Connection};
use std::fs;
use std::path::Path;
use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// True if a running process belongs to the game.
/// Steam: looks for SteamAppId / SteamGameId in the process environment.
/// Other launchers: looks for a process whose executable is inside the install folder.
fn game_process_alive(appid: &str, install_dir: &str) -> bool {
    let entries = match fs::read_dir("/proc") {
        Ok(e) => e,
        Err(_) => return false,
    };
    let dir = install_dir.trim_end_matches('/');
    let check_dir = dir.len() > 1;
    let steam_a = if appid.is_empty() { String::new() } else { format!("SteamAppId={}", appid) };
    let steam_b = if appid.is_empty() { String::new() } else { format!("SteamGameId={}", appid) };

    for entry in entries.flatten() {
        let name = entry.file_name();
        let pid = name.to_string_lossy().to_string();
        if pid.is_empty() || !pid.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if !appid.is_empty() {
            if let Ok(env) = fs::read(format!("/proc/{}/environ", pid)) {
                let env = String::from_utf8_lossy(&env);
                for part in env.split('\0') {
                    if part == steam_a || part == steam_b {
                        return true;
                    }
                }
            }
        }
        if check_dir {
            if let Ok(exe) = fs::read_link(format!("/proc/{}/exe", pid)) {
                if exe.to_string_lossy().starts_with(dir) {
                    return true;
                }
            }
        }
    }
    false
}

fn wait_for_game(appid: &str, install_dir: &str, is_steam: bool, started: i64, child: &mut Child) -> i64 {
    let t0 = now();
    let mut seen = false;
    let mut misses = 0;
    loop {
        let _ = child.try_wait();
        let alive = game_process_alive(if is_steam { appid } else { "" }, install_dir);
        if alive {
            seen = true;
            misses = 0;
        } else if seen {
            misses += 1;
            if misses >= 2 {
                return now();
            }
        } else if now() - t0 > 25 {
            // Game process never appeared. Do not store made-up play time.
            return started;
        }
        thread::sleep(Duration::from_millis(1000));
    }
}

pub fn launch(db_path: &Path, conn: &Connection, game: &Game) -> Result<(), String> {
    let started = now();
    conn.execute(
        "INSERT INTO sessions(game_id, started_at) VALUES (?1, ?2)",
        params![game.id, started],
    )
    .map_err(|e| e.to_string())?;
    let session_id = conn.last_insert_rowid();

    let (launch_cmd, env) = crate::features::build_launch(conn, game);
    if let Err(e) = crate::features::run_pre_launch_actions(conn) {
        let _ = conn.execute("DELETE FROM sessions WHERE id = ?1", params![session_id]);
        return Err(e);
    }
    let mut child = match Command::new("sh")
        .arg("-c")
        .arg(&launch_cmd)
        .envs(env)
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            let _ = conn.execute("DELETE FROM sessions WHERE id = ?1", params![session_id]);
            return Err(format!("Could not start '{}': {}", launch_cmd, e));
        }
    };

    let path = db_path.to_path_buf();
    let appid = game.app_id.clone();
    let install = game.install_dir.clone();
    let tracked = game.store == "steam" || !game.install_dir.trim().is_empty();
    let is_steam = game.store == "steam";

    thread::spawn(move || {
        let ended = if tracked {
            wait_for_game(&appid, &install, is_steam, started, &mut child)
        } else {
            let _ = child.wait();
            now()
        };
        if let Ok(c) = Connection::open(&path) {
            let _ = c.execute(
                "UPDATE sessions SET ended_at = ?1 WHERE id = ?2",
                params![ended, session_id],
            );
        }
    });
    Ok(())
}
