use crate::models::{Game, Recap, RecapTop, Settings};
use chrono::{Datelike, Local, NaiveDate, TimeZone};
use rusqlite::{params, Connection, Row};
use std::path::Path;

pub fn open(path: &Path) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "PRAGMA journal_mode=WAL;
         CREATE TABLE IF NOT EXISTS games(
           id TEXT PRIMARY KEY, name TEXT NOT NULL, store TEXT NOT NULL, app_id TEXT NOT NULL,
           install_dir TEXT NOT NULL DEFAULT '', launch_cmd TEXT NOT NULL, cover_url TEXT
         );
         CREATE TABLE IF NOT EXISTS sessions(
           id INTEGER PRIMARY KEY AUTOINCREMENT, game_id TEXT NOT NULL,
           started_at INTEGER NOT NULL, ended_at INTEGER
         );
         CREATE TABLE IF NOT EXISTS settings(key TEXT PRIMARY KEY, value TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS hidden_games(game_id TEXT PRIMARY KEY);
         CREATE TABLE IF NOT EXISTS favourites(game_id TEXT PRIMARY KEY);",
    )
    .map_err(|e| e.to_string())?;
    Ok(conn)
}

const GAME_SELECT: &str = "SELECT g.id, g.name, g.store, g.app_id, g.install_dir, g.launch_cmd, g.cover_url,
  COALESCE((SELECT SUM(COALESCE(s.ended_at, s.started_at) - s.started_at) FROM sessions s
            WHERE s.game_id = g.id AND s.ended_at IS NOT NULL), 0),
  (SELECT MAX(s.started_at) FROM sessions s WHERE s.game_id = g.id),
  (SELECT COUNT(*) FROM hidden_games h WHERE h.game_id = g.id),
  (SELECT COUNT(*) FROM favourites f WHERE f.game_id = g.id)
  FROM games g";

fn row_to_game(r: &Row) -> rusqlite::Result<Game> {
    Ok(Game {
        id: r.get(0)?,
        name: r.get(1)?,
        store: r.get(2)?,
        app_id: r.get(3)?,
        install_dir: r.get(4)?,
        launch_cmd: r.get(5)?,
        cover_url: r.get(6)?,
        play_seconds: r.get(7)?,
        last_played: r.get(8)?,
        hidden: r.get::<_, i64>(9)? != 0,
        favourite: r.get::<_, i64>(10)? != 0,
    })
}

pub fn replace_games(conn: &Connection, games: &[Game]) -> Result<(), String> {
    conn.execute_batch("BEGIN; DELETE FROM games;").map_err(|e| e.to_string())?;
    let result = (|| -> Result<(), String> {
        let mut stmt = conn
            .prepare("INSERT OR REPLACE INTO games(id, name, store, app_id, install_dir, launch_cmd, cover_url) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)")
            .map_err(|e| e.to_string())?;
        for g in games {
            stmt.execute(params![g.id, g.name, g.store, g.app_id, g.install_dir, g.launch_cmd, g.cover_url])
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    })();
    match result {
        Ok(()) => conn.execute_batch("COMMIT;").map_err(|e| e.to_string()),
        Err(e) => {
            let _ = conn.execute_batch("ROLLBACK;");
            Err(e)
        }
    }
}

pub fn list_games(conn: &Connection) -> Result<Vec<Game>, String> {
    let sql = format!("{} ORDER BY g.name COLLATE NOCASE", GAME_SELECT);
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = stmt.query_map([], row_to_game).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

pub fn get_game(conn: &Connection, id: &str) -> Result<Game, String> {
    let sql = format!("{} WHERE g.id = ?1", GAME_SELECT);
    conn.query_row(&sql, params![id], row_to_game).map_err(|_| format!("No game with id {}", id))
}

pub fn set_flag(conn: &Connection, table: &str, id: &str, on: bool) -> Result<(), String> {
    let sql = if on {
        format!("INSERT OR IGNORE INTO {} (game_id) VALUES (?1)", table)
    } else {
        format!("DELETE FROM {} WHERE game_id = ?1", table)
    };
    conn.execute(&sql, params![id]).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn get_settings(conn: &Connection) -> Settings {
    let raw: Option<String> = conn.query_row("SELECT value FROM settings WHERE key = 'settings'", [], |r| r.get(0)).ok();
    raw.and_then(|s| serde_json::from_str::<Settings>(&s).ok()).unwrap_or_default()
}

pub fn save_settings(conn: &Connection, s: &Settings) -> Result<(), String> {
    let json = serde_json::to_string(s).map_err(|e| e.to_string())?;
    conn.execute("INSERT OR REPLACE INTO settings(key, value) VALUES ('settings', ?1)", params![json])
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn local_month_start(y: i32, m: u32) -> i64 {
    NaiveDate::from_ymd_opt(y, m, 1)
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .and_then(|n| Local.from_local_datetime(&n).single())
        .map(|d| d.timestamp())
        .unwrap_or(0)
}

fn month_name(m: u32) -> &'static str {
    match m {
        1 => "January", 2 => "February", 3 => "March", 4 => "April",
        5 => "May", 6 => "June", 7 => "July", 8 => "August",
        9 => "September", 10 => "October", 11 => "November", _ => "December",
    }
}

/// Recap covers only finished periods: last full month, or last full year.
fn period_bounds(period: &str) -> (i64, i64, i64, i64, String) {
    let now = Local::now();
    let y = now.year();
    let m = now.month();
    if period == "year" {
        (
            local_month_start(y - 1, 1),
            local_month_start(y, 1),
            local_month_start(y - 2, 1),
            local_month_start(y - 1, 1),
            format!("{}", y - 1),
        )
    } else {
        let (ly, lm) = if m == 1 { (y - 1, 12) } else { (y, m - 1) };
        let (py, pm) = if lm == 1 { (ly - 1, 12) } else { (ly, lm - 1) };
        (
            local_month_start(ly, lm),
            local_month_start(y, m),
            local_month_start(py, pm),
            local_month_start(ly, lm),
            format!("{} {}", month_name(lm), ly),
        )
    }
}

fn period_total(conn: &Connection, from: i64, to: i64) -> Result<i64, String> {
    conn.query_row(
        "SELECT COALESCE(SUM(COALESCE(ended_at, started_at) - started_at), 0) FROM sessions WHERE ended_at IS NOT NULL AND started_at >= ?1 AND started_at < ?2",
        params![from, to],
        |r| r.get(0),
    )
    .map_err(|e| e.to_string())
}

pub fn get_recap(conn: &Connection, period: &str) -> Result<Recap, String> {
    let (from, to, prev_from, prev_to, label) = period_bounds(period);
    let total_seconds = period_total(conn, from, to)?;
    let prev_total_seconds = period_total(conn, prev_from, prev_to)?;
    let games_played: i64 = conn
        .query_row(
            "SELECT COUNT(DISTINCT game_id) FROM sessions WHERE ended_at IS NOT NULL AND started_at >= ?1 AND started_at < ?2",
            params![from, to],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    let days_played: i64 = conn
        .query_row(
            "SELECT COUNT(DISTINCT date(started_at, 'unixepoch', 'localtime')) FROM sessions WHERE ended_at IS NOT NULL AND started_at >= ?1 AND started_at < ?2",
            params![from, to],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT g.id, g.name, SUM(COALESCE(s.ended_at, s.started_at) - s.started_at) AS secs FROM sessions s JOIN games g ON g.id = s.game_id WHERE s.ended_at IS NOT NULL AND s.started_at >= ?1 AND s.started_at < ?2 GROUP BY g.id ORDER BY secs DESC LIMIT 5")
        .map_err(|e| e.to_string())?;
    let top = stmt
        .query_map(params![from, to], |r| Ok(RecapTop { id: r.get(0)?, name: r.get(1)?, seconds: r.get(2)? }))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    let available = games_played > 0 || total_seconds > 0;
    Ok(Recap {
        period: period.to_string(),
        label,
        available,
        total_seconds,
        prev_total_seconds,
        games_played,
        days_played,
        top,
    })
}
