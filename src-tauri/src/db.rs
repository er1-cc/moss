use crate::models::{
    Achievement, AchievementSummary, AchievementSync, Collection, Game, GameMeta, GameProfile, Hltb,
    OverlayConfig, Recap, RecapTop, Settings, SteamStats,
};
use chrono::{Datelike, Local, NaiveDate, TimeZone};
use rusqlite::{params, Connection, OptionalExtension, Row};
use std::collections::HashMap;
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
         CREATE TABLE IF NOT EXISTS favourites(game_id TEXT PRIMARY KEY);
         CREATE TABLE IF NOT EXISTS hltb_cache(
           game_id TEXT PRIMARY KEY, found INTEGER NOT NULL DEFAULT 0, hltb_id INTEGER,
           matched_name TEXT, main_seconds INTEGER, extra_seconds INTEGER,
           completionist_seconds INTEGER, all_styles_seconds INTEGER, url TEXT,
           fetched_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS steam_stats(
           game_id TEXT PRIMARY KEY, app_id TEXT NOT NULL, current_players INTEGER,
           peak_players INTEGER, peak_scope TEXT NOT NULL DEFAULT '', review_percent REAL,
           review_positive INTEGER, review_total INTEGER, review_label TEXT NOT NULL DEFAULT '',
           source TEXT NOT NULL DEFAULT '', fetched_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS artwork_cache(
           game_id TEXT PRIMARY KEY, url TEXT, source TEXT NOT NULL DEFAULT '',
           fetched_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS achievements(
           game_id TEXT NOT NULL, apiname TEXT NOT NULL, name TEXT NOT NULL,
           description TEXT NOT NULL DEFAULT '', hidden INTEGER NOT NULL DEFAULT 0,
           icon_url TEXT NOT NULL DEFAULT '', icon_gray TEXT NOT NULL DEFAULT '',
           global_percent REAL, unlocked INTEGER NOT NULL DEFAULT 0, unlocked_at INTEGER,
           PRIMARY KEY(game_id, apiname)
         );
         CREATE TABLE IF NOT EXISTS achievement_sync(
           game_id TEXT PRIMARY KEY, total INTEGER NOT NULL DEFAULT 0,
           unlocked INTEGER NOT NULL DEFAULT 0, fetched_at INTEGER NOT NULL,
           status TEXT NOT NULL DEFAULT 'none', message TEXT,
           source TEXT NOT NULL DEFAULT ''
         );
         CREATE TABLE IF NOT EXISTS game_profiles(
           game_id TEXT PRIMARY KEY, proton_name TEXT NOT NULL DEFAULT '',
           launch_options TEXT NOT NULL DEFAULT '', gamemode INTEGER NOT NULL DEFAULT 0,
           hdr INTEGER NOT NULL DEFAULT 0, fps_limit INTEGER NOT NULL DEFAULT 0,
           save_paths TEXT NOT NULL DEFAULT '', controller_layout TEXT NOT NULL DEFAULT 'xbox',
           controller_deadzone INTEGER NOT NULL DEFAULT 15,
           controller_vibration INTEGER NOT NULL DEFAULT 1
         );
         CREATE TABLE IF NOT EXISTS collections(
           id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL UNIQUE COLLATE NOCASE
         );
         CREATE TABLE IF NOT EXISTS collection_games(
           collection_id INTEGER NOT NULL, game_id TEXT NOT NULL,
           PRIMARY KEY(collection_id, game_id)
         );
         CREATE TABLE IF NOT EXISTS game_tags(
           game_id TEXT NOT NULL, tag TEXT NOT NULL, PRIMARY KEY(game_id, tag)
         );
         CREATE TABLE IF NOT EXISTS plugin_state(
           name TEXT PRIMARY KEY, enabled INTEGER NOT NULL DEFAULT 1
         );
         CREATE TABLE IF NOT EXISTS mod_state(
           game_id TEXT NOT NULL, folder TEXT NOT NULL, enabled INTEGER NOT NULL DEFAULT 0,
           PRIMARY KEY(game_id, folder)
         );
         CREATE TABLE IF NOT EXISTS mod_files(
           game_id TEXT NOT NULL, folder TEXT NOT NULL, rel_path TEXT NOT NULL,
           PRIMARY KEY(game_id, folder, rel_path)
         );
         CREATE TABLE IF NOT EXISTS player_history(
           game_id TEXT NOT NULL, at INTEGER NOT NULL, players INTEGER NOT NULL,
           PRIMARY KEY(game_id, at)
         );",
    )
    .map_err(|e| e.to_string())?;
    migrate_profile_columns(&conn)?;
    Ok(conn)
}

fn migrate_profile_columns(conn: &Connection) -> Result<(), String> {
    let existing: Vec<String> = {
        let mut stmt = conn.prepare("PRAGMA table_info(game_profiles)").map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| r.get::<_, String>(1))
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| e.to_string())?);
        }
        out
    };
    let additions = [
        ("controller_remap", "TEXT NOT NULL DEFAULT 'standard'"),
        ("controller_device", "TEXT NOT NULL DEFAULT ''"),
        ("virtual_pad", "INTEGER NOT NULL DEFAULT 0"),
        ("mod_dir", "TEXT NOT NULL DEFAULT ''"),
        ("proton_exe", "TEXT NOT NULL DEFAULT ''"),
    ];
    for (name, def) in additions {
        if !existing.iter().any(|c| c == name) {
            conn.execute(&format!("ALTER TABLE game_profiles ADD COLUMN {} {}", name, def), [])
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

const GAME_SELECT: &str = "SELECT g.id, g.name, g.store, g.app_id, g.install_dir, g.launch_cmd,
  COALESCE(NULLIF((SELECT a.url FROM artwork_cache a WHERE a.game_id = g.id), ''), g.cover_url),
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
    let mut s = raw.and_then(|s| serde_json::from_str::<Settings>(&s).ok()).unwrap_or_default();
    if s.language.trim().is_empty() {
        s.language = "en".to_string();
    }
    s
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

// ---------- Phase 2 caches ----------

pub fn upsert_hltb(conn: &Connection, game_id: &str, hltb: Option<&Hltb>, now: i64) -> Result<(), String> {
    match hltb {
        Some(h) => conn.execute(
            "INSERT INTO hltb_cache(game_id, found, hltb_id, matched_name, main_seconds, extra_seconds,
                 completionist_seconds, all_styles_seconds, url, fetched_at)
             VALUES (?1, 1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(game_id) DO UPDATE SET
               found=1, hltb_id=excluded.hltb_id, matched_name=excluded.matched_name,
               main_seconds=excluded.main_seconds, extra_seconds=excluded.extra_seconds,
               completionist_seconds=excluded.completionist_seconds,
               all_styles_seconds=excluded.all_styles_seconds, url=excluded.url,
               fetched_at=excluded.fetched_at",
            params![
                game_id,
                h.id,
                h.matched_name,
                h.main_seconds,
                h.extra_seconds,
                h.completionist_seconds,
                h.all_styles_seconds,
                h.url,
                now
            ],
        )
        .map(|_| ())
        .map_err(|e| e.to_string()),
        None => conn
            .execute(
                "INSERT INTO hltb_cache(game_id, found, fetched_at) VALUES (?1, 0, ?2)
                 ON CONFLICT(game_id) DO UPDATE SET
                   found=0, hltb_id=NULL, matched_name=NULL, main_seconds=NULL, extra_seconds=NULL,
                   completionist_seconds=NULL, all_styles_seconds=NULL, url=NULL,
                   fetched_at=excluded.fetched_at",
                params![game_id, now],
            )
            .map(|_| ())
            .map_err(|e| e.to_string()),
    }
}

pub fn upsert_stats(conn: &Connection, game_id: &str, s: &SteamStats) -> Result<(), String> {
    conn.execute(
        "INSERT OR REPLACE INTO steam_stats(game_id, app_id, current_players, peak_players, peak_scope,
             review_percent, review_positive, review_total, review_label, source, fetched_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            game_id,
            s.app_id,
            s.current_players,
            s.peak_players,
            s.peak_scope,
            s.review_percent,
            s.review_positive,
            s.review_total,
            s.review_label,
            s.source,
            s.fetched_at
        ],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

pub fn set_artwork(conn: &Connection, game_id: &str, url: Option<&str>, source: &str, now: i64) -> Result<(), String> {
    conn.execute(
        "INSERT OR REPLACE INTO artwork_cache(game_id, url, source, fetched_at) VALUES (?1, ?2, ?3, ?4)",
        params![game_id, url, source, now],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

pub fn save_achievements(
    conn: &Connection,
    game_id: &str,
    achievements: &[Achievement],
    status: &str,
    message: Option<&str>,
    source: &str,
    now: i64,
) -> Result<(), String> {
    let total = achievements.len() as i64;
    let unlocked = achievements.iter().filter(|a| a.unlocked).count() as i64;
    conn.execute_batch("BEGIN;").map_err(|e| e.to_string())?;
    let result = (|| -> Result<(), String> {
        conn.execute("DELETE FROM achievements WHERE game_id = ?1", params![game_id])
            .map_err(|e| e.to_string())?;
        {
            let mut stmt = conn
                .prepare(
                    "INSERT INTO achievements(game_id, apiname, name, description, hidden, icon_url,
                       icon_gray, global_percent, unlocked, unlocked_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                )
                .map_err(|e| e.to_string())?;
            for a in achievements {
                stmt.execute(params![
                    game_id,
                    a.apiname,
                    a.name,
                    a.description,
                    if a.hidden { 1 } else { 0 },
                    a.icon_url,
                    a.icon_gray,
                    a.global_percent,
                    if a.unlocked { 1 } else { 0 },
                    a.unlocked_at
                ])
                .map_err(|e| e.to_string())?;
            }
        }
        conn.execute(
            "INSERT OR REPLACE INTO achievement_sync(game_id, total, unlocked, fetched_at, status, message, source)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![game_id, total, unlocked, now, status, message, source],
        )
        .map_err(|e| e.to_string())?;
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

pub fn save_achievement_error(conn: &Connection, game_id: &str, message: &str, now: i64) -> Result<(), String> {
    let existing: Option<String> = conn
        .query_row("SELECT status FROM achievement_sync WHERE game_id = ?1", params![game_id], |r| r.get(0))
        .optional()
        .map_err(|e| e.to_string())?;
    match existing {
        Some(status) if status == "ok" => Ok(()),
        Some(_) => conn
            .execute(
                "UPDATE achievement_sync SET message = ?1, fetched_at = ?2 WHERE game_id = ?3",
                params![message, now, game_id],
            )
            .map(|_| ())
            .map_err(|e| e.to_string()),
        None => conn
            .execute(
                "INSERT INTO achievement_sync(game_id, total, unlocked, fetched_at, status, message, source)
                 VALUES (?1, 0, 0, ?2, 'error', ?3, '')",
                params![game_id, now, message],
            )
            .map(|_| ())
            .map_err(|e| e.to_string()),
    }
}

pub fn get_achievement_sync(conn: &Connection, game_id: &str) -> Result<Option<AchievementSync>, String> {
    conn.query_row(
        "SELECT total, unlocked, fetched_at, status, message, source FROM achievement_sync WHERE game_id = ?1",
        params![game_id],
        |r| {
            Ok(AchievementSync {
                total: r.get(0)?,
                unlocked: r.get(1)?,
                fetched_at: r.get(2)?,
                status: r.get(3)?,
                message: r.get(4)?,
                source: r.get(5)?,
            })
        },
    )
    .optional()
    .map_err(|e| e.to_string())
}

pub fn get_achievements(conn: &Connection, game_id: &str) -> Result<Vec<Achievement>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT apiname, name, description, hidden, icon_url, icon_gray, global_percent,
                    unlocked, unlocked_at
             FROM achievements WHERE game_id = ?1
             ORDER BY unlocked DESC, COALESCE(unlocked_at, 0) DESC, name COLLATE NOCASE",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![game_id], |r| {
            Ok(Achievement {
                apiname: r.get(0)?,
                name: r.get(1)?,
                description: r.get(2)?,
                hidden: r.get::<_, i64>(3)? != 0,
                icon_url: r.get(4)?,
                icon_gray: r.get(5)?,
                global_percent: r.get(6)?,
                unlocked: r.get::<_, i64>(7)? != 0,
                unlocked_at: r.get(8)?,
            })
        })
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

pub fn list_meta(conn: &Connection) -> Result<HashMap<String, GameMeta>, String> {
    let mut map: HashMap<String, GameMeta> = HashMap::new();
    {
        let mut stmt = conn.prepare("SELECT id FROM games").map_err(|e| e.to_string())?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(|e| e.to_string())?;
        for r in rows {
            map.entry(r.map_err(|e| e.to_string())?).or_default();
        }
    }
    {
        let mut stmt = conn
            .prepare(
                "SELECT game_id, found, hltb_id, matched_name, main_seconds, extra_seconds,
                        completionist_seconds, all_styles_seconds, url, fetched_at FROM hltb_cache",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<i64>>(4)?,
                    r.get::<_, Option<i64>>(5)?,
                    r.get::<_, Option<i64>>(6)?,
                    r.get::<_, Option<i64>>(7)?,
                    r.get::<_, Option<String>>(8)?,
                    r.get::<_, i64>(9)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (id, found, hltb_id, matched, main, extra, comp, all, url, at) = row.map_err(|e| e.to_string())?;
            let m = map.entry(id).or_default();
            m.hltb_checked = true;
            m.hltb_fetched_at = Some(at);
            if found != 0 {
                m.hltb = Some(Hltb {
                    id: hltb_id.unwrap_or(0),
                    matched_name: matched.unwrap_or_default(),
                    main_seconds: main.unwrap_or(0),
                    extra_seconds: extra.unwrap_or(0),
                    completionist_seconds: comp.unwrap_or(0),
                    all_styles_seconds: all.unwrap_or(0),
                    url: url.unwrap_or_default(),
                    fetched_at: at,
                });
            }
        }
    }
    {
        let mut stmt = conn
            .prepare(
                "SELECT game_id, app_id, current_players, peak_players, peak_scope, review_percent,
                        review_positive, review_total, review_label, source, fetched_at FROM steam_stats",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    SteamStats {
                        app_id: r.get(1)?,
                        current_players: r.get(2)?,
                        peak_players: r.get(3)?,
                        peak_scope: r.get(4)?,
                        review_percent: r.get(5)?,
                        review_positive: r.get(6)?,
                        review_total: r.get(7)?,
                        review_label: r.get(8)?,
                        source: r.get(9)?,
                        fetched_at: r.get(10)?,
                    },
                ))
            })
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (id, stats) = row.map_err(|e| e.to_string())?;
            let m = map.entry(id).or_default();
            m.stats_checked = true;
            m.stats_fetched_at = Some(stats.fetched_at);
            m.stats = Some(stats);
        }
    }
    {
        let mut stmt = conn
            .prepare("SELECT game_id, source, fetched_at FROM artwork_cache")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?))
            })
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (id, source, at) = row.map_err(|e| e.to_string())?;
            let m = map.entry(id).or_default();
            m.cover_source = if source.is_empty() { None } else { Some(source) };
            m.cover_fetched_at = Some(at);
        }
    }
    {
        let mut stmt = conn
            .prepare("SELECT game_id, total, unlocked, source, fetched_at FROM achievement_sync")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, i64>(4)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (id, total, unlocked, source, at) = row.map_err(|e| e.to_string())?;
            let m = map.entry(id).or_default();
            m.achievements_total = total;
            m.achievements_unlocked = unlocked;
            m.achievements_source = if source.is_empty() { None } else { Some(source) };
            m.achievements_synced_at = Some(at);
        }
    }
    Ok(map)
}

// ---------- Phase 3 / 4 profiles, collections, overlay, plugins ----------

pub fn get_profile(conn: &Connection, game_id: &str) -> Result<GameProfile, String> {
    let found = conn
        .query_row(
            "SELECT proton_name, launch_options, gamemode, hdr, fps_limit, save_paths,
                    controller_layout, controller_deadzone, controller_vibration,
                    controller_remap, controller_device, virtual_pad, mod_dir, proton_exe
             FROM game_profiles WHERE game_id = ?1",
            params![game_id],
            |r| {
                Ok(GameProfile {
                    game_id: game_id.to_string(),
                    proton_name: r.get(0)?,
                    launch_options: r.get(1)?,
                    gamemode: r.get::<_, i64>(2)? != 0,
                    hdr: r.get::<_, i64>(3)? != 0,
                    fps_limit: r.get(4)?,
                    save_paths: r.get(5)?,
                    controller_layout: r.get(6)?,
                    controller_deadzone: r.get(7)?,
                    controller_vibration: r.get::<_, i64>(8)? != 0,
                    controller_remap: r.get(9)?,
                    controller_device: r.get(10)?,
                    virtual_pad: r.get::<_, i64>(11)? != 0,
                    mod_dir: r.get(12)?,
                    proton_exe: r.get(13)?,
                })
            },
        )
        .optional()
        .map_err(|e| e.to_string())?;
    Ok(normalize_profile(found.unwrap_or_else(|| GameProfile {
        game_id: game_id.to_string(),
        controller_layout: "xbox".to_string(),
        controller_deadzone: 15,
        controller_vibration: true,
        controller_remap: "standard".to_string(),
        ..Default::default()
    })))
}

fn normalize_profile(mut p: GameProfile) -> GameProfile {
    if p.controller_remap.trim().is_empty() {
        p.controller_remap = "standard".to_string();
    }
    if p.controller_layout.trim().is_empty() {
        p.controller_layout = "xbox".to_string();
    }
    p
}

pub fn save_profile(conn: &Connection, p: &GameProfile) -> Result<(), String> {
    conn.execute(
        "INSERT INTO game_profiles(game_id, proton_name, launch_options, gamemode, hdr, fps_limit,
             save_paths, controller_layout, controller_deadzone, controller_vibration,
             controller_remap, controller_device, virtual_pad, mod_dir, proton_exe)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
         ON CONFLICT(game_id) DO UPDATE SET
           proton_name=excluded.proton_name, launch_options=excluded.launch_options,
           gamemode=excluded.gamemode, hdr=excluded.hdr, fps_limit=excluded.fps_limit,
           save_paths=excluded.save_paths, controller_layout=excluded.controller_layout,
           controller_deadzone=excluded.controller_deadzone,
           controller_vibration=excluded.controller_vibration,
           controller_remap=excluded.controller_remap,
           controller_device=excluded.controller_device,
           virtual_pad=excluded.virtual_pad, mod_dir=excluded.mod_dir,
           proton_exe=excluded.proton_exe",
        params![
            p.game_id,
            p.proton_name,
            p.launch_options,
            if p.gamemode { 1 } else { 0 },
            if p.hdr { 1 } else { 0 },
            p.fps_limit,
            p.save_paths,
            p.controller_layout,
            p.controller_deadzone,
            if p.controller_vibration { 1 } else { 0 },
            p.controller_remap,
            p.controller_device,
            if p.virtual_pad { 1 } else { 0 },
            p.mod_dir,
            p.proton_exe
        ],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

fn collection_game_ids(conn: &Connection, collection_id: i64) -> Result<Vec<String>, String> {
    let mut stmt = conn
        .prepare("SELECT game_id FROM collection_games WHERE collection_id = ?1 ORDER BY game_id")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![collection_id], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

pub fn list_collections(conn: &Connection) -> Result<Vec<Collection>, String> {
    let mut stmt = conn
        .prepare("SELECT id, name FROM collections ORDER BY name COLLATE NOCASE")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for r in rows {
        let (id, name) = r.map_err(|e| e.to_string())?;
        let game_ids = collection_game_ids(conn, id)?;
        out.push(Collection { id, name, game_ids });
    }
    Ok(out)
}

pub fn create_collection(conn: &Connection, name: &str) -> Result<Collection, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Collection name is empty".to_string());
    }
    conn.execute("INSERT OR IGNORE INTO collections(name) VALUES (?1)", params![name])
        .map_err(|e| e.to_string())?;
    let id: i64 = conn
        .query_row("SELECT id FROM collections WHERE name = ?1 COLLATE NOCASE", params![name], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let stored: String = conn
        .query_row("SELECT name FROM collections WHERE id = ?1", params![id], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    Ok(Collection { id, name: stored, game_ids: collection_game_ids(conn, id)? })
}

pub fn delete_collection(conn: &Connection, id: i64) -> Result<(), String> {
    conn.execute("DELETE FROM collection_games WHERE collection_id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM collections WHERE id = ?1", params![id])
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn set_collection_game(conn: &Connection, collection_id: i64, game_id: &str, on: bool) -> Result<(), String> {
    if on {
        conn.execute(
            "INSERT OR IGNORE INTO collection_games(collection_id, game_id) VALUES (?1, ?2)",
            params![collection_id, game_id],
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
    } else {
        conn.execute(
            "DELETE FROM collection_games WHERE collection_id = ?1 AND game_id = ?2",
            params![collection_id, game_id],
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
    }
}

pub fn all_tags(conn: &Connection) -> Result<HashMap<String, Vec<String>>, String> {
    let mut stmt = conn
        .prepare("SELECT game_id, tag FROM game_tags ORDER BY tag COLLATE NOCASE")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(|e| e.to_string())?;
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    for r in rows {
        let (game_id, tag) = r.map_err(|e| e.to_string())?;
        map.entry(game_id).or_default().push(tag);
    }
    Ok(map)
}

pub fn set_tags(conn: &Connection, game_id: &str, tags: &[String]) -> Result<(), String> {
    conn.execute_batch("BEGIN;").map_err(|e| e.to_string())?;
    let result = (|| -> Result<(), String> {
        conn.execute("DELETE FROM game_tags WHERE game_id = ?1", params![game_id])
            .map_err(|e| e.to_string())?;
        for tag in tags {
            let t = tag.trim();
            if t.is_empty() {
                continue;
            }
            conn.execute(
                "INSERT OR IGNORE INTO game_tags(game_id, tag) VALUES (?1, ?2)",
                params![game_id, t],
            )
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

pub fn get_overlay(conn: &Connection) -> OverlayConfig {
    let raw: Option<String> = conn
        .query_row("SELECT value FROM settings WHERE key = 'overlay'", [], |r| r.get(0))
        .ok();
    raw.and_then(|s| serde_json::from_str::<OverlayConfig>(&s).ok())
        .unwrap_or_default()
}

pub fn save_overlay(conn: &Connection, o: &OverlayConfig) -> Result<(), String> {
    let json = serde_json::to_string(o).map_err(|e| e.to_string())?;
    conn.execute("INSERT OR REPLACE INTO settings(key, value) VALUES ('overlay', ?1)", params![json])
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn plugin_enabled(conn: &Connection, name: &str) -> bool {
    conn.query_row(
        "SELECT enabled FROM plugin_state WHERE name = ?1",
        params![name],
        |r| r.get::<_, i64>(0),
    )
    .map(|v| v != 0)
    .unwrap_or(true)
}

pub fn set_plugin_enabled(conn: &Connection, name: &str, enabled: bool) -> Result<(), String> {
    conn.execute(
        "INSERT OR REPLACE INTO plugin_state(name, enabled) VALUES (?1, ?2)",
        params![name, if enabled { 1 } else { 0 }],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

pub fn achievement_summary(conn: &Connection) -> Result<Vec<AchievementSummary>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT g.id, g.name,
                    COALESCE(NULLIF((SELECT a.url FROM artwork_cache a WHERE a.game_id = g.id), ''), g.cover_url),
                    s.total, s.unlocked, s.source, s.fetched_at,
                    (SELECT MAX(a.unlocked_at) FROM achievements a WHERE a.game_id = g.id AND a.unlocked = 1)
             FROM achievement_sync s JOIN games g ON g.id = s.game_id
             WHERE s.total > 0
             ORDER BY g.name COLLATE NOCASE",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(AchievementSummary {
                game_id: r.get(0)?,
                name: r.get(1)?,
                cover_url: r.get(2)?,
                total: r.get(3)?,
                unlocked: r.get(4)?,
                source: r.get(5)?,
                fetched_at: r.get(6)?,
                last_unlocked_at: r.get(7)?,
            })
        })
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

// ---------- Mods and player history ----------

pub fn mod_enabled(conn: &Connection, game_id: &str, folder: &str) -> bool {
    conn.query_row(
        "SELECT enabled FROM mod_state WHERE game_id = ?1 AND folder = ?2",
        params![game_id, folder],
        |r| r.get::<_, i64>(0),
    )
    .map(|v| v != 0)
    .unwrap_or(false)
}

pub fn set_mod_enabled(conn: &Connection, game_id: &str, folder: &str, enabled: bool) -> Result<(), String> {
    conn.execute(
        "INSERT OR REPLACE INTO mod_state(game_id, folder, enabled) VALUES (?1, ?2, ?3)",
        params![game_id, folder, if enabled { 1 } else { 0 }],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

pub fn delete_mod_state(conn: &Connection, game_id: &str, folder: &str) -> Result<(), String> {
    conn.execute(
        "DELETE FROM mod_state WHERE game_id = ?1 AND folder = ?2",
        params![game_id, folder],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM mod_files WHERE game_id = ?1 AND folder = ?2",
        params![game_id, folder],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

pub fn add_mod_files(conn: &Connection, game_id: &str, folder: &str, files: &[String]) -> Result<(), String> {
    for f in files {
        conn.execute(
            "INSERT OR IGNORE INTO mod_files(game_id, folder, rel_path) VALUES (?1, ?2, ?3)",
            params![game_id, folder, f],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn mod_files(conn: &Connection, game_id: &str, folder: &str) -> Result<Vec<String>, String> {
    let mut stmt = conn
        .prepare("SELECT rel_path FROM mod_files WHERE game_id = ?1 AND folder = ?2")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![game_id, folder], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

pub fn clear_mod_files(conn: &Connection, game_id: &str, folder: &str) -> Result<(), String> {
    conn.execute(
        "DELETE FROM mod_files WHERE game_id = ?1 AND folder = ?2",
        params![game_id, folder],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

pub fn add_player_point(conn: &Connection, game_id: &str, at: i64, players: i64) -> Result<(), String> {
    conn.execute(
        "INSERT OR REPLACE INTO player_history(game_id, at, players) VALUES (?1, ?2, ?3)",
        params![game_id, at, players],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM player_history WHERE game_id = ?1 AND at NOT IN (SELECT at FROM player_history WHERE game_id = ?1 ORDER BY at DESC LIMIT 400)",
        params![game_id],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

pub fn list_player_history(conn: &Connection, game_id: &str) -> Result<Vec<crate::models::PlayerPoint>, String> {
    let mut stmt = conn
        .prepare("SELECT at, players FROM player_history WHERE game_id = ?1 ORDER BY at ASC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![game_id], |r| {
            Ok(crate::models::PlayerPoint { at: r.get(0)?, players: r.get(1)? })
        })
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| e.to_string())?);
    }
    Ok(out)
}
