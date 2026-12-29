use crate::db;
use crate::models::{Game, StoreToolsStatus};
use serde::{Deserialize, Serialize};
use crate::services::{best_name_match, normalize_name};
use crate::sources;
use crate::state::AppState;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tauri::State;

#[derive(Clone, Debug, Default)]
struct StoreContext {
    heroic_root: Option<PathBuf>,
    legendary_bin: Option<PathBuf>,
    gogdl_bin: Option<PathBuf>,
    nile_bin: Option<PathBuf>,
}

fn heroic_roots() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(home) = dirs::home_dir() {
        out.push(home.join(".config/heroic"));
        out.push(home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic"));
        out.push(home.join("snap/heroic-games-launcher/current/.config/heroic"));
    }
    out
}

fn heroic_bundled_bin_dirs() -> Vec<PathBuf> {
    let mut bases = vec![
        PathBuf::from("/usr/lib/heroic-games-launcher"),
        PathBuf::from("/usr/lib64/heroic-games-launcher"),
        PathBuf::from("/opt/Heroic"),
        PathBuf::from("/opt/heroic-games-launcher"),
    ];
    if let Some(home) = dirs::home_dir() {
        bases.push(home.join(".local/share/Heroic"));
        bases.push(home.join(".local/share/heroic-games-launcher"));
    }
    let mut out = Vec::new();
    for base in bases {
        for arch in ["x64", "arm64"] {
            out.push(base.join(format!(
                "resources/app.asar.unpacked/build/bin/{}/linux",
                arch
            )));
            out.push(base.join(format!(
                "app.asar.unpacked/build/bin/{}/linux",
                arch
            )));
        }
    }
    out
}

fn tool_in_dir(dir: &Path, name: &str) -> Option<PathBuf> {
    let p = dir.join(name);
    if p.is_file() {
        Some(p)
    } else {
        None
    }
}

fn find_tool(name: &str) -> Option<PathBuf> {
    if let Ok(path) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path) {
            if let Some(p) = tool_in_dir(&dir, name) {
                return Some(p);
            }
        }
    }
    let mut fallback_dirs = vec![PathBuf::from("/usr/bin"), PathBuf::from("/usr/local/bin")];
    if let Some(home) = dirs::home_dir() {
        fallback_dirs.push(home.join(".local/bin"));
    }
    for dir in fallback_dirs {
        if let Some(p) = tool_in_dir(&dir, name) {
            return Some(p);
        }
    }
    for dir in heroic_bundled_bin_dirs() {
        if let Some(p) = tool_in_dir(&dir, name) {
            return Some(p);
        }
    }
    None
}

impl StoreContext {
    fn discover() -> Self {
        let heroic_root = heroic_roots().into_iter().find(|p| p.is_dir());
        Self {
            heroic_root,
            legendary_bin: find_tool("legendary"),
            gogdl_bin: find_tool("gogdl"),
            nile_bin: find_tool("nile"),
        }
    }
}

fn expand_tilde(raw: &str) -> PathBuf {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(trimmed)
}

fn install_base_dir(ctx: &StoreContext) -> PathBuf {
    if let Some(root) = &ctx.heroic_root {
        let cfg = root.join("config.json");
        if let Ok(raw) = fs::read_to_string(&cfg) {
            if let Ok(json) = serde_json::from_str::<Value>(&raw) {
                if let Some(path) = json
                    .get("defaultSettings")
                    .and_then(|s| s.get("defaultInstallPath"))
                    .and_then(|v| v.as_str())
                {
                    if !path.trim().is_empty() {
                        return expand_tilde(path);
                    }
                }
            }
        }
    }
    dirs::home_dir()
        .map(|h| h.join("Games/Heroic"))
        .unwrap_or_else(|| PathBuf::from("Games/Heroic"))
}

#[derive(Clone, Debug, Default)]
pub struct OwnedLibrary {
    pub epic: Vec<(String, String)>,
    pub gog: Vec<(String, String)>,
    pub amazon: Vec<(String, String)>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct StoreLibraryInfo {
    pub epic: usize,
    pub gog: usize,
    pub amazon: usize,
    pub errors: Vec<String>,
    pub updated_at: i64,
}

#[tauri::command]
pub fn get_store_tools() -> StoreToolsStatus {
    let ctx = StoreContext::discover();
    StoreToolsStatus {
        epic: ctx.legendary_bin.is_some(),
        gog: ctx.gogdl_bin.is_some(),
        amazon: ctx.nile_bin.is_some(),
        heroic: ctx.heroic_root.is_some(),
    }
}

fn command_base(bin: &Path) -> Command {
    let mut cmd = Command::new(bin);
    cmd.stdin(Stdio::null());
    cmd.env("PYTHONUNBUFFERED", "1");
    cmd
}

fn output_text(output: &std::process::Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    format!("{}\n{}", stderr, stdout)
}

fn summarize_error(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with("INFO:") && !l.starts_with("WARNING:"))
        .collect();
    if lines.is_empty() {
        return String::new();
    }
    let start = lines.len().saturating_sub(4);
    lines[start..].join(" ")
}

fn error_needs_login(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.contains("no saved credentials")
        || lower.contains("not logged in")
        || lower.contains("no user credentials")
        || lower.contains("not authorized")
        || lower.contains("unauthorized")
        || lower.contains("no credentials")
        || lower.contains("authorization_required")
        || lower.contains("not authenticated")
        || lower.contains("invalid credentials")
}

fn run_tool(bin: &Path, args: &[String], envs: &[(String, String)], store_name: &str) -> Result<String, String> {
    let mut cmd = command_base(bin);
    cmd.args(args);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let output = cmd
        .output()
        .map_err(|e| format!("Could not start {}: {}", store_name, e))?;
    let text = output_text(&output);
    if output.status.success() {
        return Ok(text);
    }
    if error_needs_login(&text) {
        return Err(format!(
            "{} login not found. Log in to {} in Heroic first, then try again.",
            store_name, store_name
        ));
    }
    let summary = summarize_error(&text);
    if summary.is_empty() {
        Err(format!(
            "{} install failed (exit code {}).",
            store_name,
            output.status.code().unwrap_or(-1)
        ))
    } else {
        Err(format!("{} install failed: {}", store_name, summary))
    }
}

fn json_games_list(json: &Value) -> Vec<&Value> {
    match json {
        Value::Array(items) => items.iter().collect(),
        Value::Object(map) => {
            for key in ["games", "library", "installed", "items", "products"] {
                if let Some(Value::Array(items)) = map.get(key) {
                    return items.iter().collect();
                }
            }
            Vec::new()
        }
        _ => Vec::new(),
    }
}

fn item_id(item: &Value) -> String {
    let direct = item
        .get("app_name")
        .or_else(|| item.get("appName"))
        .or_else(|| item.get("id"))
        .or_else(|| item.get("product").and_then(|p| p.get("id")))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if !direct.is_empty() {
        return direct;
    }
    item.get("product")
        .and_then(|p| p.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string()
}

fn item_title(item: &Value) -> String {
    let direct = item
        .get("title")
        .or_else(|| item.get("name"))
        .or_else(|| item.get("metadata").and_then(|m| m.get("title")))
        .or_else(|| item.get("product").and_then(|p| p.get("title")))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    direct
}

fn parse_games_json(raw: &str) -> Vec<(String, String)> {
    let json: Value = match serde_json::from_str(raw) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let mut out: Vec<(String, String)> = Vec::new();
    for item in json_games_list(&json) {
        let id = item_id(item);
        let title = item_title(item);
        if id.is_empty() || title.is_empty() {
            continue;
        }
        if !out.iter().any(|(i, _)| i == &id) {
            out.push((id, title));
        }
    }
    out
}

fn read_cached_games(root: &Path, rel: &str) -> Vec<(String, String)> {
    match fs::read_to_string(root.join(rel)) {
        Ok(raw) => parse_games_json(&raw),
        Err(_) => Vec::new(),
    }
}

fn collect_cached(root: &Path, rels: &[&str]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for rel in rels {
        for (id, title) in read_cached_games(root, rel) {
            if !out.iter().any(|(i, _)| i.eq_ignore_ascii_case(&id)) {
                out.push((id, title));
            }
        }
    }
    out
}

fn run_json_list(bin: &Path, args: &[&str], envs: &[(String, String)]) -> Result<Vec<(String, String)>, String> {
    let mut cmd = command_base(bin);
    cmd.args(args);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let out = cmd.output().map_err(|e| format!("could not start tool: {}", e))?;
    if !out.status.success() {
        let summary = summarize_error(&output_text(&out));
        return Err(if summary.is_empty() {
            format!("exit code {}", out.status.code().unwrap_or(-1))
        } else {
            summary
        });
    }
    let games = parse_games_json(&String::from_utf8_lossy(&out.stdout));
    if games.is_empty() {
        return Err("the tool returned no games".to_string());
    }
    Ok(games)
}

fn merge_games(out: &mut Vec<(String, String)>, items: Vec<(String, String)>) {
    for (id, title) in items {
        if !out.iter().any(|(i, _)| i.eq_ignore_ascii_case(&id)) {
            out.push((id, title));
        }
    }
}

fn moss_data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("moss")
}

pub fn owned_snapshot_path() -> PathBuf {
    moss_data_dir().join("store_owned.json")
}

fn snapshot_rows(items: &[(String, String)]) -> Vec<Value> {
    items
        .iter()
        .map(|(id, title)| json!({ "id": id, "title": title }))
        .collect()
}

/// Save the owned store libraries as JSON so search does not need to call a tool each time.
pub fn snapshot_json(lib: &OwnedLibrary) -> String {
    json!({
        "epic": snapshot_rows(&lib.epic),
        "gog": snapshot_rows(&lib.gog),
        "amazon": snapshot_rows(&lib.amazon),
    })
    .to_string()
}

fn parse_snapshot_rows(v: Option<&Value>) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    if let Some(arr) = v.and_then(|x| x.as_array()) {
        for item in arr {
            let id = item.get("id").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            let title = item.get("title").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            if id.is_empty() || title.is_empty() {
                continue;
            }
            if !out.iter().any(|(i, _)| i == &id) {
                out.push((id, title));
            }
        }
    }
    out
}

pub fn parse_snapshot(raw: &str) -> Option<OwnedLibrary> {
    let v: Value = serde_json::from_str(raw).ok()?;
    Some(OwnedLibrary {
        epic: parse_snapshot_rows(v.get("epic")),
        gog: parse_snapshot_rows(v.get("gog")),
        amazon: parse_snapshot_rows(v.get("amazon")),
    })
}

/// Read the last saved store libraries from the Moss data folder.
pub fn stored_owned_library() -> Option<OwnedLibrary> {
    fs::read_to_string(owned_snapshot_path())
        .ok()
        .and_then(|raw| parse_snapshot(&raw))
}

fn short_error(msg: &str) -> String {
    let flat: String = msg.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() > 140 {
        format!("{}...", flat.chars().take(140).collect::<String>())
    } else {
        flat
    }
}

fn has_cached_file(root: Option<&PathBuf>, rels: &[&str]) -> bool {
    match root {
        Some(root) => rels.iter().any(|rel| root.join(rel).is_file()),
        None => false,
    }
}

/// Read the owned games from the Heroic libraries: cached files first, then the store tools.
/// The store tools run only when `ask_tools` is true (Refresh) or when no library file exists.
/// Returns the games per store and a list of short tool errors.
pub fn collect_owned_library(ask_tools: bool) -> (OwnedLibrary, Vec<String>) {
    let ctx = StoreContext::discover();
    let mut lib = OwnedLibrary::default();
    let mut errors: Vec<String> = Vec::new();
    let epic_files = [
        "store_cache/legendary_library.json",
        "store_cache/epic_library.json",
        "legendaryConfig/legendary/installed.json",
        "store/epic/installed.json",
        "epic_store/installed.json",
    ];
    let amazon_files = [
        "store_cache/nile_library.json",
        "store_cache/amazon_library.json",
        "nile_config/nile/installed.json",
        "nile_store/installed.json",
        "store/nile/installed.json",
        "store/amazon/installed.json",
    ];

    if let Some(root) = &ctx.heroic_root {
        merge_games(
            &mut lib.epic,
            collect_cached(
                root,
                &[
                    "store_cache/legendary_library.json",
                    "store_cache/epic_library.json",
                    "legendaryConfig/legendary/installed.json",
                    "store/epic/installed.json",
                    "epic_store/installed.json",
                ],
            ),
        );
        merge_games(
            &mut lib.gog,
            collect_cached(
                root,
                &["store_cache/gog_library.json", "gog_store/library.json", "gog_store/installed.json"],
            ),
        );
        merge_games(
            &mut lib.amazon,
            collect_cached(
                root,
                &[
                    "store_cache/nile_library.json",
                    "store_cache/amazon_library.json",
                    "nile_config/nile/installed.json",
                    "nile_store/installed.json",
                    "store/nile/installed.json",
                    "store/amazon/installed.json",
                ],
            ),
        );
    }
    if let Some(home) = dirs::home_dir() {
        if let Ok(raw) = fs::read_to_string(home.join(".config/legendary/installed.json")) {
            merge_games(&mut lib.epic, parse_games_json(&raw));
        }
        if let Ok(raw) = fs::read_to_string(home.join(".config/heroic/store_cache/nile_library.json")) {
            merge_games(&mut lib.amazon, parse_games_json(&raw));
        }
    }
    let ask_epic = ask_tools || !has_cached_file(ctx.heroic_root.as_ref(), &epic_files) && !has_epic_installed_file();
    if lib.epic.is_empty() && ask_epic {
        if let Some(bin) = &ctx.legendary_bin {
            let envs = envs_for_legendary(&ctx);
            match run_json_list(bin, &["list-games", "--json"], &envs) {
                Ok(games) => merge_games(&mut lib.epic, games),
                Err(e) => errors.push(format!("Epic: {}", short_error(&e))),
            }
        }
    }
    let ask_amazon = ask_tools || !has_cached_file(ctx.heroic_root.as_ref(), &amazon_files) && !has_amazon_cached_file();
    if lib.amazon.is_empty() && ask_amazon {
        if let Some(bin) = &ctx.nile_bin {
            let envs = nile_envs(&ctx);
            match run_json_list(bin, &["library", "list", "--json"], &envs) {
                Ok(games) => merge_games(&mut lib.amazon, games),
                Err(e) => errors.push(format!("Amazon: {}", short_error(&e))),
            }
        }
    }
    (lib, errors)
}

fn has_epic_installed_file() -> bool {
    dirs::home_dir()
        .map(|h| h.join(".config/legendary/installed.json").is_file())
        .unwrap_or(false)
}

fn has_amazon_cached_file() -> bool {
    dirs::home_dir()
        .map(|h| h.join(".config/heroic/store_cache/nile_library.json").is_file())
        .unwrap_or(false)
}

/// Read the owned games from the Heroic libraries, without error details.
pub fn owned_library() -> OwnedLibrary {
    collect_owned_library(false).0
}

#[tauri::command]
pub fn refresh_store_libraries() -> StoreLibraryInfo {
    let (lib, errors) = collect_owned_library(true);
    let dir = moss_data_dir();
    let _ = fs::create_dir_all(&dir);
    let _ = fs::write(owned_snapshot_path(), snapshot_json(&lib));
    StoreLibraryInfo {
        epic: lib.epic.len(),
        gog: lib.gog.len(),
        amazon: lib.amazon.len(),
        errors,
        updated_at: chrono::Utc::now().timestamp(),
    }
}

fn pick_match<'a>(query: &str, items: &'a [(String, String)]) -> Option<&'a (String, String)> {
    let q = normalize_name(query);
    if q.is_empty() {
        return None;
    }
    if let Some(exact) = items.iter().find(|(_, t)| normalize_name(t) == q) {
        return Some(exact);
    }
    let named: Vec<(String, usize)> = items
        .iter()
        .enumerate()
        .map(|(i, (_, t))| (t.clone(), i))
        .collect();
    best_name_match(query, &named).map(|idx| &items[*idx])
}

fn envs_for_legendary(ctx: &StoreContext) -> Vec<(String, String)> {
    let mut envs = Vec::new();
    if let Some(root) = &ctx.heroic_root {
        let cfg = root.join("legendaryConfig/legendary");
        if cfg.is_dir() {
            envs.push((
                "LEGENDARY_CONFIG_PATH".to_string(),
                cfg.to_string_lossy().to_string(),
            ));
        }
    }
    envs
}

fn resolve_epic_app(bin: &Path, envs: &[(String, String)], title: &str) -> String {
    let mut cmd = command_base(bin);
    cmd.args(["list-games", "--json"]);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    if let Ok(output) = cmd.output() {
        if output.status.success() {
            let raw = String::from_utf8_lossy(&output.stdout).to_string();
            if let Ok(json) = serde_json::from_str::<Value>(&raw) {
                let games: Vec<(String, String)> = json_games_list(&json)
                    .into_iter()
                    .filter_map(|item| {
                        let id = item_id(item);
                        let name = item_title(item);
                        if id.is_empty() || name.is_empty() {
                            None
                        } else {
                            Some((id, name))
                        }
                    })
                    .collect();
                if let Some((id, _)) = pick_match(title, &games) {
                    return id.clone();
                }
            }
        }
    }
    title.to_string()
}

fn install_epic(
    ctx: &StoreContext,
    title: &str,
    store_id: Option<&str>,
    base_dir: &Path,
) -> Result<String, String> {
    let bin = ctx
        .legendary_bin
        .as_ref()
        .ok_or_else(|| "Legendary not found. Install Heroic Games Launcher or Legendary first.".to_string())?;
    let envs = envs_for_legendary(ctx);
    let app = match store_id.map(|s| s.trim()).filter(|s| !s.is_empty()) {
        Some(id) => id.to_string(),
        None => resolve_epic_app(bin, &envs, title),
    };
    let args: Vec<String> = vec![
        "install".to_string(),
        app.clone(),
        "--platform".to_string(),
        "Windows".to_string(),
        "--base-path".to_string(),
        base_dir.to_string_lossy().to_string(),
        "--skip-dlcs".to_string(),
        "--skip-sdl".to_string(),
        "-y".to_string(),
    ];
    run_tool(bin, &args, &envs, "Epic Games")?;
    Ok(app)
}

fn gog_platform(item: &Value) -> String {
    for key in ["platform", "os"] {
        if let Some(p) = item.get(key).and_then(|v| v.as_str()) {
            let lower = p.to_lowercase();
            if lower == "linux" || lower == "osx" {
                return lower;
            }
        }
    }
    "windows".to_string()
}

fn find_gog_install_dir(base: &Path, id: &str) -> Option<PathBuf> {
    let marker = format!("goggame-{}.info", id);
    let entries = fs::read_dir(base).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() && path.join(&marker).is_file() {
            return Some(path);
        }
    }
    None
}

fn add_gog_installed(root: &Path, id: &str, install_path: &Path, platform: &str) -> Result<(), String> {
    let store_dir = root.join("gog_store");
    fs::create_dir_all(&store_dir).map_err(|e| format!("Could not create GOG store folder: {}", e))?;
    let file = store_dir.join("installed.json");
    let mut list: Vec<Value> = fs::read_to_string(&file)
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .map(|json| match &json {
            Value::Array(items) => items.clone(),
            Value::Object(map) => map
                .get("installed")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default(),
            _ => Vec::new(),
        })
        .unwrap_or_default();
    let already = list.iter().any(|entry| {
        entry.get("appName").and_then(|v| v.as_str()) == Some(id)
            || entry.get("id").and_then(|v| v.as_str()) == Some(id)
    });
    if !already {
        list.push(json!({
            "platform": platform,
            "executable": "",
            "install_path": install_path.to_string_lossy().to_string(),
            "install_size": 0,
            "install_size_bytes": 0,
            "is_dlc": false,
            "version": "",
            "appName": id,
            "installedDLCs": [],
            "language": "en",
            "versionEtag": "",
            "buildId": "",
            "pinnedVersion": false
        }));
    }
    let content = json!({ "installed": list });
    let text = serde_json::to_string_pretty(&content).map_err(|e| e.to_string())?;
    fs::write(&file, text).map_err(|e| format!("Could not update GOG installed list: {}", e))?;
    Ok(())
}

fn install_gog(
    ctx: &StoreContext,
    title: &str,
    gog_id: Option<&str>,
    base_dir: &Path,
) -> Result<String, String> {
    let bin = ctx
        .gogdl_bin
        .as_ref()
        .ok_or_else(|| "gogdl not found. Install Heroic Games Launcher first.".to_string())?;
    let root = ctx
        .heroic_root
        .as_ref()
        .ok_or_else(|| "Heroic config folder not found. Log in to GOG in Heroic first.".to_string())?;

    let mut resolved: Option<(String, String)> = None;
    let mut platform = "windows".to_string();

    if let Some(id) = gog_id.map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let mut name = title.to_string();
        for rel in ["store_cache/gog_library.json", "gog_store/library.json"] {
            if let Some((_, t)) = read_cached_games(root, rel)
                .into_iter()
                .find(|(i, _)| i.eq_ignore_ascii_case(id))
            {
                name = t;
                break;
            }
        }
        resolved = Some((id.to_string(), name));
    }

    if resolved.is_none() {
        let mut catalog: Vec<(String, String)> = Vec::new();
        for rel in ["store_cache/gog_library.json", "gog_store/library.json"] {
            for (id, name) in read_cached_games(root, rel) {
                if !catalog.iter().any(|(i, _)| i == &id) {
                    catalog.push((id, name));
                }
            }
        }
        if let Some((id, name)) = pick_match(title, &catalog) {
            resolved = Some((id.clone(), name.clone()));
        }
        if let Ok(raw) = fs::read_to_string(root.join("store_cache/gog_library.json")) {
            if let (Ok(json), Some((id, _))) = (serde_json::from_str::<Value>(&raw), &resolved) {
                if let Some(item) = json_games_list(&json)
                    .into_iter()
                    .find(|item| item_id(item).eq_ignore_ascii_case(id))
                {
                    platform = gog_platform(item);
                }
            }
        }
    }

    let (id, _name) = resolved.ok_or_else(|| {
        "GOG game not found in your Heroic library. Log in to GOG in Heroic and refresh the library there."
            .to_string()
    })?;

    let auth = root.join("gog_store/auth.json");
    if !auth.is_file() {
        return Err("GOG login not found. Log in to GOG in Heroic first, then try again.".to_string());
    }
    let gogdl_config = root.join("gogdlConfig");
    let envs = vec![(
        "GOGDL_CONFIG_PATH".to_string(),
        gogdl_config.to_string_lossy().to_string(),
    )];
    let args: Vec<String> = vec![
        "--auth-config-path".to_string(),
        auth.to_string_lossy().to_string(),
        "download".to_string(),
        id.clone(),
        "--platform".to_string(),
        platform.clone(),
        "--path".to_string(),
        base_dir.to_string_lossy().to_string(),
        "--skip-dlcs".to_string(),
    ];
    run_tool(bin, &args, &envs, "GOG")?;

    let install_path = find_gog_install_dir(base_dir, &id).unwrap_or_else(|| base_dir.join(&id));
    add_gog_installed(root, &id, &install_path, &platform)?;
    Ok(id)
}

fn nile_envs(ctx: &StoreContext) -> Vec<(String, String)> {
    let mut envs = Vec::new();
    if let Some(root) = &ctx.heroic_root {
        let cfg = root.join("nile_config");
        if cfg.is_dir() {
            envs.push((
                "NILE_CONFIG_PATH".to_string(),
                cfg.to_string_lossy().to_string(),
            ));
        }
    }
    envs
}

fn install_amazon(
    ctx: &StoreContext,
    title: &str,
    store_id: Option<&str>,
    base_dir: &Path,
) -> Result<String, String> {
    let bin = ctx
        .nile_bin
        .as_ref()
        .ok_or_else(|| "Nile not found. Install Heroic Games Launcher first.".to_string())?;
    let envs = nile_envs(ctx);

    let mut list_cmd = command_base(bin);
    list_cmd.args(["library", "list", "--json"]);
    for (k, v) in &envs {
        list_cmd.env(k, v);
    }
    let list_out = list_cmd
        .output()
        .map_err(|e| format!("Could not start Amazon Games: {}", e))?;
    if !list_out.status.success() {
        let text = output_text(&list_out);
        if error_needs_login(&text) || text.contains("NoneType") {
            return Err(
                "Amazon Games login not found. Log in to Amazon in Heroic first, then try again."
                    .to_string(),
            );
        }
        let summary = summarize_error(&text);
        return Err(format!(
            "Could not read Amazon Games library: {}",
            if summary.is_empty() {
                "unknown error".to_string()
            } else {
                summary
            }
        ));
    }
    let raw = String::from_utf8_lossy(&list_out.stdout).to_string();
    let json: Value = serde_json::from_str(raw.trim())
        .map_err(|_| "Could not read Amazon Games library.".to_string())?;
    let mut games: Vec<(String, String)> = Vec::new();
    for item in json_games_list(&json) {
        let id = item_id(item);
        let name = item_title(item);
        if id.is_empty() || name.is_empty() {
            continue;
        }
        if !games.iter().any(|(i, _)| i == &id) {
            games.push((id, name));
        }
    }
    let wanted = store_id.map(|s| s.trim()).filter(|s| !s.is_empty());
    let (id, _) = wanted
        .and_then(|sid| games.iter().find(|(i, _)| i.eq_ignore_ascii_case(sid)).cloned())
        .or_else(|| pick_match(title, &games).cloned())
        .ok_or_else(|| {
            "Amazon game not found in your Nile library. Log in to Amazon in Heroic and refresh the library there."
                .to_string()
        })?;

    let args: Vec<String> = vec![
        "install".to_string(),
        "--base-path".to_string(),
        base_dir.to_string_lossy().to_string(),
        id.clone(),
    ];
    run_tool(bin, &args, &envs, "Amazon Games")?;
    Ok(id)
}

fn find_installed_game(games: &[Game], app_id: &str, title: &str) -> Option<Game> {
    let q = normalize_name(title);
    let heroic_only = |g: &&Game| g.store == "heroic";
    if !app_id.is_empty() {
        if let Some(g) = games
            .iter()
            .filter(heroic_only)
            .find(|g| g.app_id.eq_ignore_ascii_case(app_id))
        {
            return Some(g.clone());
        }
    }
    if !q.is_empty() {
        if let Some(g) = games
            .iter()
            .filter(heroic_only)
            .find(|g| normalize_name(&g.name) == q)
        {
            return Some(g.clone());
        }
    }
    None
}

fn run_install(db_path: &Path, store: &str, title: &str, store_id: Option<&str>) -> Result<Game, String> {
    let title = title.trim().to_string();
    if title.len() < 2 {
        return Err("Game name is too short.".to_string());
    }
    let store = store.trim().to_lowercase();
    let ctx = StoreContext::discover();
    let base_dir = install_base_dir(&ctx);
    fs::create_dir_all(&base_dir)
        .map_err(|e| format!("Could not create install folder {}: {}", base_dir.display(), e))?;

    let app_id = match store.as_str() {
        "epic" => install_epic(&ctx, &title, store_id, &base_dir)?,
        "gog" => install_gog(&ctx, &title, store_id, &base_dir)?,
        "amazon" => install_amazon(&ctx, &title, store_id, &base_dir)?,
        _ => return Err("This store is not supported for install.".to_string()),
    };

    let found = sources::detect_all();
    let conn = db::open(db_path)?;
    db::replace_games(&conn, &found)?;
    let games = db::list_games(&conn)?;
    if let Some(g) = find_installed_game(&games, &app_id, &title) {
        return Ok(g);
    }
    Err("Install finished. Moss did not find the game in the library. Run a library scan.".to_string())
}

#[tauri::command]
pub async fn install_store_game(
    state: State<'_, AppState>,
    store: String,
    title: String,
    store_id: Option<String>,
) -> Result<Game, String> {
    let db_path = state.db_path.clone();
    tauri::async_runtime::spawn_blocking(move || run_install(&db_path, &store, &title, store_id.as_deref()))
        .await
        .map_err(|e| format!("Install task failed: {}", e))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_legendary_array() {
        let raw = r#"[{"app_name":"Sugar","title":"A Short Hike"},{"app_name":"Umbrella","title":"Control"}]"#;
        let games = parse_games_json(raw);
        assert_eq!(games.len(), 2);
        assert_eq!(games[0], ("Sugar".to_string(), "A Short Hike".to_string()));
    }

    #[test]
    fn parses_wrapped_object_and_dedupes() {
        let raw = r#"{"installed":[{"app_name":"A","title":"Game A"},{"app_name":"A","title":"Game A"},{"app_name":"","title":"No id"}]}"#;
        let games = parse_games_json(raw);
        assert_eq!(games, vec![("A".to_string(), "Game A".to_string())]);
    }

    #[test]
    fn parses_nile_product_and_gog_names() {
        let nile = r#"{"games":[{"id":"amzn1","product":{"id":"amzn1","title":"Nile Game"}}]}"#;
        let games = parse_games_json(nile);
        assert_eq!(games, vec![("amzn1".to_string(), "Nile Game".to_string())]);
        let gog = r#"[{"app_name":"123","title":"GOG Game"}]"#;
        assert_eq!(parse_games_json(gog), vec![("123".to_string(), "GOG Game".to_string())]);
        let broken = "not json";
        assert!(parse_games_json(broken).is_empty());
    }

    #[test]
    fn snapshot_round_trip() {
        let lib = OwnedLibrary {
            epic: vec![("epic1".to_string(), "Epic Game".to_string())],
            gog: vec![("gog1".to_string(), "GOG Game".to_string())],
            amazon: vec![("amz1".to_string(), "Amazon Game".to_string())],
        };
        let raw = snapshot_json(&lib);
        let back = parse_snapshot(&raw).expect("snapshot must parse");
        assert_eq!(back.epic, lib.epic);
        assert_eq!(back.gog, lib.gog);
        assert_eq!(back.amazon, lib.amazon);
    }

    #[test]
    fn snapshot_skips_empty_rows() {
        let raw = r#"{"epic":[{"id":"","title":"x"},{"id":"a","title":""},{"id":"b","title":"Good"}],"gog":[]}"#;
        let lib = parse_snapshot(raw).unwrap();
        assert_eq!(lib.epic, vec![("b".to_string(), "Good".to_string())]);
        assert!(lib.gog.is_empty());
        assert!(parse_snapshot("nope").is_none());
    }
}
