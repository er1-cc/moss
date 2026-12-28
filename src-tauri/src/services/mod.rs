pub mod achievements;
pub mod artwork;
pub mod enrich;
pub mod hltb;
pub mod http;
pub mod keys;
pub mod retroachievements;
pub mod steam;

use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

pub fn as_i64(v: Option<&serde_json::Value>) -> Option<i64> {
    let v = v?;
    v.as_i64()
        .or_else(|| v.as_u64().map(|n| n as i64))
        .or_else(|| v.as_f64().map(|n| n as i64))
        .or_else(|| v.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
}

pub fn as_f64(v: Option<&serde_json::Value>) -> Option<f64> {
    let v = v?;
    v.as_f64()
        .or_else(|| v.as_i64().map(|n| n as f64))
        .or_else(|| v.as_u64().map(|n| n as f64))
        .or_else(|| v.as_str().and_then(|s| s.trim().parse::<f64>().ok()))
}

pub fn as_bool(v: Option<&serde_json::Value>) -> bool {
    match v {
        Some(serde_json::Value::Bool(b)) => *b,
        Some(serde_json::Value::Number(n)) => n.as_i64().unwrap_or(0) != 0,
        Some(serde_json::Value::String(s)) => s == "1" || s.eq_ignore_ascii_case("true"),
        _ => false,
    }
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

pub fn normalize_name(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Pick the closest name match from a list of (name, item) pairs.
/// Returns None when nothing matches well enough, so Moss never shows wrong data.
pub fn best_name_match<'a, T>(query: &str, items: &'a [(String, T)]) -> Option<&'a T> {
    use std::collections::HashSet;
    let q = normalize_name(query);
    if q.is_empty() {
        return None;
    }
    let qw: HashSet<&str> = q.split(' ').collect();
    let mut best: Option<(f64, &T)> = None;
    for (name, item) in items {
        let n = normalize_name(name);
        if n.is_empty() {
            continue;
        }
        let score = if n == q {
            1000.0
        } else if n.starts_with(&q) || q.starts_with(&n) {
            800.0 - ((n.chars().count() as f64) - (q.chars().count() as f64)).abs() * 2.0
        } else {
            let nw: HashSet<&str> = n.split(' ').collect();
            let inter = qw.intersection(&nw).count() as f64;
            let union = qw.union(&nw).count() as f64;
            let cover = if qw.is_empty() { 0.0 } else { inter / qw.len() as f64 };
            let jaccard = if union > 0.0 { inter / union } else { 0.0 };
            cover * 500.0 + jaccard * 200.0
        };
        if score >= 450.0 && best.map_or(true, |(b, _)| score > b) {
            best = Some((score, item));
        }
    }
    best.map(|(_, item)| item)
}
