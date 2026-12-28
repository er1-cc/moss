use crate::models::Game;
use rusqlite::{params, Connection};
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn launch(db_path: &Path, conn: &Connection, game: &Game) -> Result<(), String> {
    let started = now();
    conn.execute(
        "INSERT INTO sessions(game_id, started_at) VALUES (?1, ?2)",
        params![game.id, started],
    )
    .map_err(|e| e.to_string())?;
    let session_id = conn.last_insert_rowid();

    let child = match Command::new("sh").arg("-c").arg(&game.launch_cmd).spawn() {
        Ok(c) => c,
        Err(e) => {
            let _ = conn.execute("DELETE FROM sessions WHERE id = ?1", params![session_id]);
            return Err(format!("Could not start '{}': {}", game.launch_cmd, e));
        }
    };

    let path = db_path.to_path_buf();
    std::thread::spawn(move || {
        let mut child = child;
        let _ = child.wait();
        let ended = now();
        if let Ok(c) = Connection::open(&path) {
            let _ = c.execute(
                "UPDATE sessions SET ended_at = ?1 WHERE id = ?2",
                params![ended, session_id],
            );
        }
    });
    Ok(())
}
