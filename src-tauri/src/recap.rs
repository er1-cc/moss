use chrono::{Datelike, Local, NaiveDate, TimeZone};
use rusqlite::{params, Connection};
use serde::Serialize;

#[derive(Serialize)]
pub struct RecapTop {
    pub id: String,
    pub name: String,
    pub seconds: i64,
}

#[derive(Serialize)]
pub struct RecapPoint {
    pub label: String,
    pub seconds: i64,
}

#[derive(Serialize)]
pub struct RecapUnlock {
    pub game_id: String,
    pub game_name: String,
    pub title: String,
    pub icon_url: String,
    pub unlocked_at: i64,
}

#[derive(Serialize)]
pub struct RecapDetail {
    pub period: String,
    pub offset: i64,
    pub year: i32,
    pub month: u32,
    pub label: String,
    pub available: bool,
    pub total_seconds: i64,
    pub prev_total_seconds: i64,
    pub games_played: i64,
    pub days_played: i64,
    pub achievements_unlocked: i64,
    pub new_games: i64,
    pub top: Vec<RecapTop>,
    pub chart: Vec<RecapPoint>,
    pub unlocks: Vec<RecapUnlock>,
}

fn shift_month(y: i32, m: u32, delta: i64) -> (i32, u32) {
    let idx = y as i64 * 12 + (m as i64 - 1) + delta;
    (idx.div_euclid(12) as i32, (idx.rem_euclid(12) + 1) as u32)
}

fn local_month_start(y: i32, m: u32) -> i64 {
    NaiveDate::from_ymd_opt(y, m, 1)
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .and_then(|n| Local.from_local_datetime(&n).single())
        .map(|d| d.timestamp())
        .unwrap_or(0)
}

fn local_date_start(d: NaiveDate) -> Option<i64> {
    d.and_hms_opt(0, 0, 0)
        .and_then(|n| Local.from_local_datetime(&n).single())
        .map(|d| d.timestamp())
}

fn month_name(m: u32) -> &'static str {
    match m {
        1 => "January", 2 => "February", 3 => "March", 4 => "April",
        5 => "May", 6 => "June", 7 => "July", 8 => "August",
        9 => "September", 10 => "October", 11 => "November", _ => "December",
    }
}

/// Remember when Moss saw each game in the library for the first time.
/// This is real local data: no invented dates.
pub fn sync_first_seen(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS game_first_seen(
           game_id TEXT PRIMARY KEY, first_seen INTEGER NOT NULL
         );
         INSERT OR IGNORE INTO game_first_seen(game_id, first_seen)
           SELECT id, CAST(strftime('%s','now') AS INTEGER) FROM games;",
    )
    .map_err(|e| e.to_string())
}

/// Recap covers only finished periods. offset 0 is the last full month or year; 1 is the one before.
fn period_bounds(period: &str, offset: i64) -> (i64, i64, i64, i64, String, i32, u32) {
    let now = Local::now();
    let y = now.year();
    let m = now.month();
    let off = offset.clamp(0, 1200);
    if period == "year" {
        let ty = y - 1 - off as i32;
        (
            local_month_start(ty, 1),
            local_month_start(ty + 1, 1),
            local_month_start(ty - 1, 1),
            local_month_start(ty, 1),
            format!("{}", ty),
            ty,
            0,
        )
    } else {
        let (ty, tm) = shift_month(y, m, -1 - off);
        let (ny, nm) = shift_month(ty, tm, 1);
        let (py, pm) = shift_month(ty, tm, -1);
        (
            local_month_start(ty, tm),
            local_month_start(ny, nm),
            local_month_start(py, pm),
            local_month_start(ty, tm),
            format!("{} {}", month_name(tm), ty),
            ty,
            tm,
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

/// One bar per day for a month, or one bar per month for a year.
fn period_chart(conn: &Connection, period: &str, year: i32, month: u32, to: i64) -> Result<Vec<RecapPoint>, String> {
    let mut out: Vec<RecapPoint> = Vec::new();
    if period == "year" {
        for m in 1..=12u32 {
            let a = local_month_start(year, m);
            let (ny, nm) = shift_month(year, m, 1);
            let b = local_month_start(ny, nm);
            out.push(RecapPoint { label: format!("{}", m), seconds: period_total(conn, a, b)? });
        }
        return Ok(out);
    }
    let first = match NaiveDate::from_ymd_opt(year, month, 1) {
        Some(d) => d,
        None => return Ok(out),
    };
    let (ny, nm) = shift_month(year, month, 1);
    let end = NaiveDate::from_ymd_opt(ny, nm, 1).unwrap_or(first);
    let mut d = first;
    while d < end {
        let next = d.succ_opt().unwrap_or(end);
        let a = local_date_start(d).unwrap_or(0);
        let b = local_date_start(next).unwrap_or(to);
        if a >= to {
            break;
        }
        out.push(RecapPoint { label: format!("{}", d.day()), seconds: period_total(conn, a, b)? });
        d = next;
    }
    Ok(out)
}

pub fn get_recap(conn: &Connection, period: &str, offset: i64) -> Result<RecapDetail, String> {
    sync_first_seen(conn)?;
    let off = offset.clamp(0, 1200);
    let (from, to, prev_from, prev_to, label, year, month) = period_bounds(period, off);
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
    let achievements_unlocked: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM achievements WHERE unlocked = 1 AND unlocked_at IS NOT NULL AND unlocked_at >= ?1 AND unlocked_at < ?2",
            params![from, to],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    let new_games: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM game_first_seen WHERE first_seen >= ?1 AND first_seen < ?2",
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
    let mut ustmt = conn
        .prepare("SELECT a.game_id, COALESCE(g.name, a.game_id), a.name, a.icon_url, a.unlocked_at FROM achievements a LEFT JOIN games g ON g.id = a.game_id WHERE a.unlocked = 1 AND a.unlocked_at IS NOT NULL AND a.unlocked_at >= ?1 AND a.unlocked_at < ?2 ORDER BY a.unlocked_at DESC LIMIT 8")
        .map_err(|e| e.to_string())?;
    let unlocks = ustmt
        .query_map(params![from, to], |r| {
            Ok(RecapUnlock {
                game_id: r.get(0)?,
                game_name: r.get(1)?,
                title: r.get(2)?,
                icon_url: r.get(3)?,
                unlocked_at: r.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    let chart = period_chart(conn, period, year, month, to)?;
    let available = games_played > 0 || total_seconds > 0 || achievements_unlocked > 0 || new_games > 0;
    Ok(RecapDetail {
        period: period.to_string(),
        offset: off,
        year,
        month,
        label,
        available,
        total_seconds,
        prev_total_seconds,
        games_played,
        days_played,
        achievements_unlocked,
        new_games,
        top,
        chart,
        unlocks,
    })
}

/// Recap with a period picker. offset 0 is the last finished month or year.
#[tauri::command]
pub fn get_recap_ext(
    state: tauri::State<'_, crate::state::AppState>,
    period: String,
    offset: Option<i64>,
) -> Result<RecapDetail, String> {
    let conn = state.db.lock().map_err(|_| "Database is locked".to_string())?;
    get_recap(&conn, &period, offset.unwrap_or(0))
}
