use crate::db;
use crate::models::{
    BackupInfo, CloudStatus, Collection, ControllerDevice, CoverOption, Game, GameProfile,
    LaunchPreview, OverlayConfig, PluginInfo, ProtonStatus, ProtonTool, Settings, UpdateInfo,
};
use crate::services::{artwork, keys, now_secs};
use crate::state::AppState;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tauri::State;

fn which(bin: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    for dir in env::split_paths(&path) {
        let p = dir.join(bin);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn moss_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("moss")
}

fn sanitize(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    if s.is_empty() {
        "game".to_string()
    } else {
        s
    }
}

fn lock<'a>(state: &'a State<'_, AppState>) -> Result<std::sync::MutexGuard<'a, Connection>, String> {
    state.db.lock().map_err(|_| "Database is locked".to_string())
}

fn expand_tilde(path: &str) -> PathBuf {
    let p = path.trim();
    if p == "~" {
        return dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"));
    }
    if let Some(rest) = p.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(p)
}

// ---------- Proton / tools ----------

fn steam_root() -> PathBuf {
    keys::steam_roots()
        .into_iter()
        .next()
        .or_else(|| dirs::home_dir().map(|h| h.join(".local/share/Steam")))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn detect_proton_tools() -> Vec<ProtonTool> {
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => return Vec::new(),
    };
    let mut dirs_to_scan = vec![
        home.join(".local/share/Steam/compatibilitytools.d"),
        home.join(".steam/steam/compatibilitytools.d"),
        home.join(".steam/root/compatibilitytools.d"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam/compatibilitytools.d"),
    ];
    for root in keys::steam_roots() {
        dirs_to_scan.push(root.join("compatibilitytools.d"));
        let common = root.join("steamapps/common");
        if let Ok(entries) = fs::read_dir(&common) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.to_lowercase().starts_with("proton") {
                    dirs_to_scan.push(common.join(&name));
                }
            }
        }
    }
    let mut out: Vec<ProtonTool> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for dir in dirs_to_scan {
        let proton = dir.join("proton");
        if !proton.is_file() {
            continue;
        }
        let name = dir
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Proton".to_string());
        if seen.insert(name.clone()) {
            out.push(ProtonTool {
                name,
                path: proton.to_string_lossy().to_string(),
            });
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

fn proton_status() -> ProtonStatus {
    ProtonStatus {
        tools: detect_proton_tools(),
        umu: which("umu-run").is_some(),
        protontricks: which("protontricks").is_some(),
        wine: which("wine").is_some(),
        mangohud: which("mangohud").is_some(),
        gamemoderun: which("gamemoderun").is_some(),
        rclone: which("rclone").is_some(),
        retroarch: which("retroarch").is_some(),
    }
}

#[tauri::command]
pub fn get_proton_status() -> ProtonStatus {
    proton_status()
}

#[tauri::command]
pub async fn install_proton_ge(state: State<'_, AppState>) -> Result<ProtonTool, String> {
    let agent = state.agent.clone();
    let home = dirs::home_dir().ok_or_else(|| "No home folder".to_string())?;
    let mut dest = steam_root().join("compatibilitytools.d");
    if !dest.parent().map_or(false, |p| p.exists()) {
        dest = home.join(".local/share/Steam/compatibilitytools.d");
    }
    fs::create_dir_all(&dest).map_err(|e| format!("Could not create {}: {}", dest.display(), e))?;

    let release = agent
        .get("https://api.github.com/repos/GloriousEggroll/proton-ge-custom/releases/latest")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Could not read Proton-GE releases: {}", crate::services::http::error_text(e)))?;
    let json = release
        .into_json::<serde_json::Value>()
        .map_err(|e| format!("Bad release data: {}", e))?;
    let assets = json
        .get("assets")
        .and_then(|a| a.as_array())
        .ok_or_else(|| "No Proton-GE release assets found".to_string())?;
    let asset = assets
        .iter()
        .find(|a| {
            a.get("name")
                .and_then(|n| n.as_str())
                .map(|n| n.ends_with(".tar.gz"))
                .unwrap_or(false)
        })
        .ok_or_else(|| "No Proton-GE .tar.gz asset found".to_string())?;
    let name = asset
        .get("name")
        .and_then(|n| n.as_str())
        .unwrap_or("Proton-GE.tar.gz");
    let url = asset
        .get("browser_download_url")
        .and_then(|u| u.as_str())
        .ok_or_else(|| "No Proton-GE download link".to_string())?;

    let archive = dest.join(format!(".download-{}.tar.gz", name));
    let resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("Download failed: {}", crate::services::http::error_text(e)))?;
    {
        let mut reader = resp.into_reader();
        let mut file = fs::File::create(&archive)
            .map_err(|e| format!("Could not write {}: {}", archive.display(), e))?;
        std::io::copy(&mut reader, &mut file).map_err(|e| format!("Download failed: {}", e))?;
    }
    let status = Command::new("tar")
        .arg("-xzf")
        .arg(&archive)
        .arg("-C")
        .arg(&dest)
        .status()
        .map_err(|e| format!("Could not run tar: {}", e))?;
    let _ = fs::remove_file(&archive);
    if !status.success() {
        return Err("Could not extract the Proton-GE archive".to_string());
    }
    let installed = name.trim_end_matches(".tar.gz").to_string();
    let proton = dest.join(&installed).join("proton");
    if !proton.is_file() {
        return Err(format!("Proton-GE extracted, but {} was not found", proton.display()));
    }
    Ok(ProtonTool {
        name: installed,
        path: proton.to_string_lossy().to_string(),
    })
}

#[tauri::command]
pub fn get_game_profile(state: State<'_, AppState>, id: String) -> Result<GameProfile, String> {
    let conn = lock(&state)?;
    db::get_profile(&conn, &id)
}

#[tauri::command]
pub fn save_game_profile(state: State<'_, AppState>, profile: GameProfile) -> Result<GameProfile, String> {
    let mut p = profile;
    p.controller_deadzone = p.controller_deadzone.clamp(0, 50);
    p.fps_limit = p.fps_limit.clamp(0, 1000);
    let conn = lock(&state)?;
    db::save_profile(&conn, &p)?;
    Ok(p)
}

fn prefix_dir(game_id: &str) -> PathBuf {
    moss_dir().join("prefixes").join(sanitize(game_id))
}

fn selected_tool(profile: &GameProfile) -> Result<ProtonTool, String> {
    if profile.proton_name.trim().is_empty() {
        return Err("Select a Proton version for this game first.".to_string());
    }
    detect_proton_tools()
        .into_iter()
        .find(|t| t.name == profile.proton_name)
        .ok_or_else(|| format!("Proton version '{}' was not found", profile.proton_name))
}

fn prefix_command(game: &Game, profile: &GameProfile, program: &str, args: &[String]) -> Result<Command, String> {
    let tool = selected_tool(profile)?;
    let pfx = prefix_dir(&game.id);
    fs::create_dir_all(&pfx).map_err(|e| format!("Could not create prefix folder: {}", e))?;
    let root = steam_root();
    let mut cmd = Command::new(&tool.path);
    cmd.arg("run").arg(program);
    for a in args {
        cmd.arg(a);
    }
    cmd.env("STEAM_COMPAT_DATA_PATH", &pfx)
        .env("STEAM_COMPAT_CLIENT_INSTALL_PATH", &root)
        .env("WINEDLLOVERRIDES", "winemenubuilder.exe=d");
    Ok(cmd)
}

#[tauri::command]
pub fn open_prefix(state: State<'_, AppState>, id: String) -> Result<String, String> {
    let game = {
        let conn = lock(&state)?;
        db::get_game(&conn, &id)?
    };
    let pfx = prefix_dir(&game.id);
    let cdrive = pfx.join("pfx/drive_c");
    let target = if cdrive.exists() { cdrive } else { pfx.clone() };
    fs::create_dir_all(&target).map_err(|e| e.to_string())?;
    Command::new("xdg-open")
        .arg(&target)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Could not open folder: {}", e))?;
    Ok(target.to_string_lossy().to_string())
}

#[tauri::command]
pub fn run_winecfg(state: State<'_, AppState>, id: String) -> Result<String, String> {
    let conn = lock(&state)?;
    let game = db::get_game(&conn, &id)?;
    let profile = db::get_profile(&conn, &id)?;
    drop(conn);
    let mut cmd = prefix_command(&game, &profile, "winecfg", &[])?;
    cmd.stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| format!("Could not start winecfg: {}", e))?;
    Ok("Started winecfg. Proton prepares the prefix on first run.".to_string())
}

#[tauri::command]
pub fn install_dll(state: State<'_, AppState>, id: String, dll_path: String) -> Result<String, String> {
    let src = expand_tilde(&dll_path);
    if !src.is_file() {
        return Err(format!("DLL file not found: {}", src.display()));
    }
    let is_dll = src
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("dll"))
        .unwrap_or(false);
    if !is_dll {
        return Err("Choose a .dll file".to_string());
    }
    let name = src.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
    if name.is_empty() {
        return Err("Bad DLL file name".to_string());
    }
    let conn = lock(&state)?;
    let game = db::get_game(&conn, &id)?;
    let profile = db::get_profile(&conn, &id)?;
    drop(conn);
    let sys32 = prefix_dir(&game.id).join("pfx/drive_c/windows/system32");
    fs::create_dir_all(&sys32).map_err(|e| format!("Could not create system32 folder: {}", e))?;
    fs::copy(&src, sys32.join(&name)).map_err(|e| format!("Could not copy DLL: {}", e))?;
    let mut cmd = prefix_command(&game, &profile, "regsvr32", &["/s".to_string(), name.clone()])?;
    let output = cmd.output().map_err(|e| format!("Could not run regsvr32: {}", e))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let out = String::from_utf8_lossy(&output.stdout);
        let text = format!("{}{}", out.trim(), err.trim());
        return Err(format!(
            "Copied {} to system32, but regsvr32 failed. Enable the DLL in winecfg or run it again. {}",
            name,
            text.lines().last().unwrap_or("")
        ));
    }
    Ok(format!("Installed {} into the prefix.", name))
}

// ---------- Overlay ----------

pub fn overlay_conf_path() -> PathBuf {
    moss_dir().join("mangohud.conf")
}

fn write_overlay_conf(o: &OverlayConfig) -> Result<PathBuf, String> {
    let path = overlay_conf_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut lines: Vec<String> = Vec::new();
    if o.fps {
        lines.push("fps".to_string());
    }
    if o.frametime {
        lines.push("frametime".to_string());
    }
    if o.cpu {
        lines.push("cpu_stats".to_string());
    }
    if o.gpu {
        lines.push("gpu_stats".to_string());
    }
    if o.temps {
        lines.push("gpu_temp".to_string());
        lines.push("cpu_temp".to_string());
    }
    if o.vram {
        lines.push("vram".to_string());
    }
    if o.clock {
        lines.push("gpu_core_clock".to_string());
        lines.push("gpu_mem_clock".to_string());
    }
    if o.battery {
        lines.push("battery".to_string());
    }
    let pos = match o.position.as_str() {
        "top-right" | "bottom-left" | "bottom-right" => o.position.as_str(),
        _ => "top-left",
    };
    lines.push(format!("position={}", pos));
    lines.push(format!("font_scale={:.2}", o.scale.clamp(0.5, 3.0)));
    lines.push(format!("background_alpha={:.2}", o.opacity.clamp(0.0, 1.0)));
    let accent = o.accent.trim().trim_start_matches('#');
    if accent.len() == 6 && accent.chars().all(|c| c.is_ascii_hexdigit()) {
        lines.push(format!("text_color={}", accent.to_uppercase()));
    }
    let font = o.font.trim();
    if !font.is_empty() {
        lines.push(format!("font_file={}", font));
    }
    lines.push("toggle_hud=Shift_R+F12".to_string());
    let mut file = fs::File::create(&path).map_err(|e| format!("Could not write overlay config: {}", e))?;
    file.write_all(lines.join("\n").as_bytes())
        .and_then(|_| file.write_all(b"\n"))
        .map_err(|e| format!("Could not write overlay config: {}", e))?;
    Ok(path)
}

#[tauri::command]
pub fn get_overlay_config(state: State<'_, AppState>) -> Result<OverlayConfig, String> {
    let conn = lock(&state)?;
    Ok(db::get_overlay(&conn))
}

#[tauri::command]
pub fn save_overlay_config(state: State<'_, AppState>, config: OverlayConfig) -> Result<OverlayConfig, String> {
    let mut c = config;
    c.scale = c.scale.clamp(0.5, 3.0);
    c.opacity = c.opacity.clamp(0.0, 1.0);
    if !matches!(c.position.as_str(), "top-left" | "top-right" | "bottom-left" | "bottom-right") {
        c.position = "top-left".to_string();
    }
    write_overlay_conf(&c)?;
    let conn = lock(&state)?;
    db::save_overlay(&conn, &c)?;
    Ok(c)
}

// ---------- Plugins ----------

#[derive(Deserialize)]
struct PluginManifest {
    #[serde(default)]
    name: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    env: HashMap<String, String>,
}

fn plugins_dir() -> PathBuf {
    moss_dir().join("plugins")
}

fn read_plugins(conn: Option<&Connection>) -> Vec<PluginInfo> {
    let dir = plugins_dir();
    let entries = match fs::read_dir(&dir) {
        Ok(e) => e,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    for e in entries.flatten() {
        let p = e.path();
        if !p.is_dir() {
            continue;
        }
        let manifest_path = p.join("plugin.json");
        let manifest: PluginManifest = match fs::read_to_string(&manifest_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
        {
            Some(m) => m,
            None => continue,
        };
        let folder = e.file_name().to_string_lossy().to_string();
        let name = if manifest.name.trim().is_empty() {
            folder.clone()
        } else {
            manifest.name.trim().to_string()
        };
        let enabled = conn.map(|c| db::plugin_enabled(c, &name)).unwrap_or(true);
        out.push(PluginInfo {
            name,
            version: manifest.version,
            description: manifest.description,
            enabled,
            env_count: manifest.env.len(),
        });
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

fn plugin_env(conn: &Connection) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let dir = plugins_dir();
    let entries = match fs::read_dir(&dir) {
        Ok(e) => e,
        Err(_) => return out,
    };
    for e in entries.flatten() {
        let p = e.path();
        let manifest: PluginManifest = match fs::read_to_string(p.join("plugin.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
        {
            Some(m) => m,
            None => continue,
        };
        let folder = e.file_name().to_string_lossy().to_string();
        let name = if manifest.name.trim().is_empty() { folder } else { manifest.name.trim().to_string() };
        if !db::plugin_enabled(conn, &name) {
            continue;
        }
        for (k, v) in manifest.env {
            let valid_key = !k.is_empty()
                && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                && !v.contains('\0');
            if valid_key {
                out.push((k, v));
            }
        }
    }
    out
}

#[tauri::command]
pub fn list_plugins(state: State<'_, AppState>) -> Result<Vec<PluginInfo>, String> {
    let conn = lock(&state)?;
    Ok(read_plugins(Some(&conn)))
}

#[tauri::command]
pub fn set_plugin_enabled(state: State<'_, AppState>, name: String, enabled: bool) -> Result<(), String> {
    let conn = lock(&state)?;
    db::set_plugin_enabled(&conn, &name, enabled)
}

#[tauri::command]
pub fn open_plugins_folder() -> Result<String, String> {
    let dir = plugins_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Command::new("xdg-open")
        .arg(&dir)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Could not open plugins folder: {}", e))?;
    Ok(dir.to_string_lossy().to_string())
}

// ---------- Controllers ----------

fn list_controllers() -> Vec<ControllerDevice> {
    let text = match fs::read_to_string("/proc/bus/input/devices") {
        Ok(t) => t,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for block in text.split("\n\n") {
        let mut name = String::new();
        let mut handlers = String::new();
        for line in block.lines() {
            if let Some(rest) = line.strip_prefix("N: Name=") {
                name = rest.trim().trim_matches('"').to_string();
            } else if let Some(rest) = line.strip_prefix("H: Handlers=") {
                handlers = rest.trim().to_string();
            }
        }
        let lower = name.to_lowercase();
        let looks_like_pad = handlers.split_whitespace().any(|h| h.starts_with("js"))
            || ["xbox", "dualsense", "dualshock", "controller", "gamepad", "joystick", "8bitdo", "switch pro", "stadia"]
                .iter()
                .any(|k| lower.contains(k));
        if !looks_like_pad || name.is_empty() {
            continue;
        }
        let event = handlers
            .split_whitespace()
            .find(|h| h.starts_with("event"))
            .map(|h| format!("/dev/input/{}", h));
        let js = handlers
            .split_whitespace()
            .find(|h| h.starts_with("js"))
            .map(|h| format!("/dev/input/{}", h));
        let path = event.or(js).unwrap_or_default();
        if seen.insert(format!("{}|{}", name, path)) {
            out.push(ControllerDevice { name, path });
        }
    }
    out
}

#[tauri::command]
pub fn get_controllers() -> Vec<ControllerDevice> {
    list_controllers()
}

// ---------- Backups ----------

#[derive(Serialize, Deserialize, Default)]
struct BackupEntry {
    original: String,
    stored: String,
}

#[derive(Serialize, Deserialize, Default)]
struct BackupManifest {
    created_at: i64,
    files: i64,
    bytes: i64,
    entries: Vec<BackupEntry>,
}

fn backups_root() -> PathBuf {
    moss_dir().join("backups")
}

fn copy_path(src: &Path, dst: &Path) -> Result<(i64, i64), String> {
    let meta = fs::metadata(src).map_err(|e| format!("Could not read {}: {}", src.display(), e))?;
    if meta.is_dir() {
        fs::create_dir_all(dst).map_err(|e| e.to_string())?;
        let mut files = 0i64;
        let mut bytes = 0i64;
        for entry in fs::read_dir(src).map_err(|e| e.to_string())?.flatten() {
            let child_src = entry.path();
            let child_dst = dst.join(entry.file_name());
            let (f, b) = copy_path(&child_src, &child_dst)?;
            files += f;
            bytes += b;
        }
        Ok((files, bytes))
    } else if meta.is_file() {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::copy(src, dst).map_err(|e| format!("Could not copy {}: {}", src.display(), e))?;
        Ok((1, meta.len() as i64))
    } else {
        Ok((0, 0))
    }
}

fn read_manifest(path: &Path) -> Option<BackupManifest> {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
}

fn valid_backup_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

#[tauri::command]
pub fn backup_saves(state: State<'_, AppState>, id: String) -> Result<BackupInfo, String> {
    let (game, profile) = {
        let conn = lock(&state)?;
        (db::get_game(&conn, &id)?, db::get_profile(&conn, &id)?)
    };
    let paths: Vec<PathBuf> = profile
        .save_paths
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(expand_tilde)
        .filter(|p| p.exists())
        .collect();
    if paths.is_empty() {
        return Err("Add at least one existing save folder or file first.".to_string());
    }
    let name = now_secs().to_string();
    let dir = backups_root().join(sanitize(&game.id)).join(&name);
    fs::create_dir_all(&dir).map_err(|e| format!("Could not create backup folder: {}", e))?;
    let mut manifest = BackupManifest {
        created_at: now_secs(),
        ..Default::default()
    };
    for (i, src) in paths.iter().enumerate() {
        let base = src
            .file_name()
            .and_then(|n| n.to_str())
            .map(sanitize)
            .unwrap_or_else(|| "save".to_string());
        let stored = format!("{}-{}", i, base);
        let (files, bytes) = copy_path(src, &dir.join(&stored))?;
        manifest.files += files;
        manifest.bytes += bytes;
        manifest.entries.push(BackupEntry {
            original: src.to_string_lossy().to_string(),
            stored,
        });
    }
    let json = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    fs::write(dir.join("manifest.json"), json).map_err(|e| e.to_string())?;
    if manifest.files == 0 {
        let _ = fs::remove_dir_all(&dir);
        return Err("The save folders are empty. Nothing was backed up.".to_string());
    }
    Ok(BackupInfo {
        name,
        created_at: manifest.created_at,
        files: manifest.files,
        bytes: manifest.bytes,
    })
}

#[tauri::command]
pub fn list_backups(state: State<'_, AppState>, id: String) -> Result<Vec<BackupInfo>, String> {
    let _ = (&state, id.clone());
    let dir = backups_root().join(sanitize(&id));
    let entries = match fs::read_dir(&dir) {
        Ok(e) => e,
        Err(_) => return Ok(Vec::new()),
    };
    let mut out = Vec::new();
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !e.path().is_dir() || !valid_backup_name(&name) {
            continue;
        }
        if let Some(m) = read_manifest(&e.path().join("manifest.json")) {
            out.push(BackupInfo {
                name,
                created_at: m.created_at,
                files: m.files,
                bytes: m.bytes,
            });
        }
    }
    out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(out)
}

#[tauri::command]
pub fn restore_backup(state: State<'_, AppState>, id: String, name: String) -> Result<String, String> {
    let _ = &state;
    if !valid_backup_name(&name) {
        return Err("Bad backup name".to_string());
    }
    let dir = backups_root().join(sanitize(&id)).join(&name);
    let manifest = read_manifest(&dir.join("manifest.json")).ok_or_else(|| "Backup not found".to_string())?;
    let mut files = 0i64;
    for entry in &manifest.entries {
        let original = PathBuf::from(&entry.original);
        let stored = dir.join(&entry.stored);
        if !stored.exists() {
            continue;
        }
        if original.exists() && original.is_dir() {
            // Keep the existing save folder and overwrite matching files.
        }
        let (f, _) = copy_path(&stored, &original)?;
        files += f;
    }
    Ok(format!("Restored {} files from backup {}.", files, name))
}

#[tauri::command]
pub fn delete_backup(state: State<'_, AppState>, id: String, name: String) -> Result<(), String> {
    let _ = &state;
    if !valid_backup_name(&name) {
        return Err("Bad backup name".to_string());
    }
    let dir = backups_root().join(sanitize(&id)).join(&name);
    if dir.is_dir() {
        fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    Ok(())
}

// ---------- Cover picker ----------

#[tauri::command]
pub fn search_cover_options(state: State<'_, AppState>, id: String) -> Result<Vec<CoverOption>, String> {
    let game = {
        let conn = lock(&state)?;
        db::get_game(&conn, &id)?
    };
    let cfg = keys::load(&state.keys_path);
    if cfg.steamgriddb_api_key.trim().is_empty() && !keys::igdb_configured(&cfg) {
        return Err("Add a SteamGridDB key or IGDB credentials in Settings first.".to_string());
    }
    let options = artwork::search_covers(
        &state.agent,
        &cfg,
        &state.igdb_token,
        &game.store,
        &game.app_id,
        &game.name,
    )?;
    if options.is_empty() {
        return Err("No other covers found for this game.".to_string());
    }
    Ok(options)
}

#[tauri::command]
pub fn set_game_cover(state: State<'_, AppState>, id: String, url: Option<String>, source: Option<String>) -> Result<(), String> {
    let conn = lock(&state)?;
    let _ = db::get_game(&conn, &id)?;
    match url {
        Some(u) if !u.trim().is_empty() => {
            db::set_artwork(&conn, &id, Some(u.trim()), source.as_deref().unwrap_or("Custom"), now_secs())
        }
        _ => {
            conn.execute("DELETE FROM artwork_cache WHERE game_id = ?1", rusqlite::params![id])
                .map(|_| ())
                .map_err(|e| e.to_string())
        }
    }
}

// ---------- Launch planning ----------

pub fn build_launch(conn: &Connection, game: &Game) -> (String, Vec<(String, String)>) {
    let profile = db::get_profile(conn, &game.id).unwrap_or_default();
    let overlay = db::get_overlay(conn);
    let mut env: Vec<(String, String)> = Vec::new();
    let mut cmd = String::new();
    if profile.gamemode && which("gamemoderun").is_some() {
        cmd.push_str("gamemoderun ");
    }
    if overlay.enabled {
        if let Ok(path) = write_overlay_conf(&overlay) {
            env.push(("MANGOHUD".to_string(), "1".to_string()));
            env.push(("MANGOHUD_CONFIGFILE".to_string(), path.to_string_lossy().to_string()));
            if which("mangohud").is_some() {
                cmd.push_str("mangohud ");
            }
        }
    }
    if profile.hdr {
        env.push(("DXVK_HDR".to_string(), "1".to_string()));
    }
    if profile.fps_limit > 0 {
        env.push(("DXVK_FRAME_RATE".to_string(), profile.fps_limit.to_string()));
        env.push(("MANGOHUD_FPS_LIMIT".to_string(), profile.fps_limit.to_string()));
    }
    let opts = profile.launch_options.trim();
    if !opts.is_empty() {
        cmd.push_str(opts);
        cmd.push(' ');
    }
    cmd.push_str(&game.launch_cmd);
    for (k, v) in plugin_env(conn) {
        env.push((k, v));
    }
    (cmd, env)
}

#[tauri::command]
pub fn get_launch_preview(state: State<'_, AppState>, id: String) -> Result<LaunchPreview, String> {
    let conn = lock(&state)?;
    let game = db::get_game(&conn, &id)?;
    let (command, env) = build_launch(&conn, &game);
    Ok(LaunchPreview {
        command,
        env: env.into_iter().map(|(k, v)| format!("{}={}", k, v)).collect(),
    })
}

// ---------- Collections and tags ----------

#[tauri::command]
pub fn get_collections(state: State<'_, AppState>) -> Result<Vec<Collection>, String> {
    let conn = lock(&state)?;
    db::list_collections(&conn)
}

#[tauri::command]
pub fn create_collection(state: State<'_, AppState>, name: String) -> Result<Collection, String> {
    let conn = lock(&state)?;
    db::create_collection(&conn, &name)
}

#[tauri::command]
pub fn delete_collection(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    let conn = lock(&state)?;
    db::delete_collection(&conn, id)
}

#[tauri::command]
pub fn set_collection_game(state: State<'_, AppState>, collection_id: i64, game_id: String, on: bool) -> Result<(), String> {
    let conn = lock(&state)?;
    db::set_collection_game(&conn, collection_id, &game_id, on)
}

#[tauri::command]
pub fn get_game_tags(state: State<'_, AppState>) -> Result<HashMap<String, Vec<String>>, String> {
    let conn = lock(&state)?;
    db::all_tags(&conn)
}

#[tauri::command]
pub fn save_game_tags(state: State<'_, AppState>, game_id: String, tags: Vec<String>) -> Result<Vec<String>, String> {
    let conn = lock(&state)?;
    db::set_tags(&conn, &game_id, &tags)?;
    Ok(db::all_tags(&conn)?.remove(&game_id).unwrap_or_default())
}

// ---------- Export / import ----------

#[derive(Serialize, Deserialize)]
struct LibraryExport {
    version: u32,
    #[serde(default)]
    settings: Settings,
    #[serde(default)]
    overlay: Option<OverlayConfig>,
    #[serde(default)]
    games: Vec<Game>,
    #[serde(default)]
    profiles: Vec<GameProfile>,
    #[serde(default)]
    collections: Vec<Collection>,
    #[serde(default)]
    tags: HashMap<String, Vec<String>>,
}

fn make_export(conn: &Connection) -> Result<LibraryExport, String> {
    let games = db::list_games(conn)?;
    let mut profiles = Vec::new();
    for g in &games {
        profiles.push(db::get_profile(conn, &g.id)?);
    }
    Ok(LibraryExport {
        version: 1,
        settings: db::get_settings(conn),
        overlay: Some(db::get_overlay(conn)),
        games,
        profiles,
        collections: db::list_collections(conn)?,
        tags: db::all_tags(conn)?,
    })
}

#[tauri::command]
pub fn export_library_json(state: State<'_, AppState>) -> Result<String, String> {
    let conn = lock(&state)?;
    let export = make_export(&conn)?;
    serde_json::to_string_pretty(&export).map_err(|e| e.to_string())
}

fn apply_export(conn: &Connection, export: LibraryExport) -> Result<(), String> {
    if export.version != 1 {
        return Err(format!("Unsupported export version {}", export.version));
    }
    db::replace_games(conn, &export.games)?;
    db::save_settings(conn, &export.settings)?;
    if let Some(o) = &export.overlay {
        db::save_overlay(conn, o)?;
    }
    for g in &export.games {
        db::set_flag(conn, "hidden_games", &g.id, g.hidden)?;
        db::set_flag(conn, "favourites", &g.id, g.favourite)?;
    }
    for p in &export.profiles {
        db::save_profile(conn, p)?;
    }
    conn.execute("DELETE FROM collection_games", []).map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM collections", []).map_err(|e| e.to_string())?;
    for c in &export.collections {
        let created = db::create_collection(conn, &c.name)?;
        for gid in &c.game_ids {
            db::set_collection_game(conn, created.id, gid, true)?;
        }
    }
    conn.execute("DELETE FROM game_tags", []).map_err(|e| e.to_string())?;
    for (gid, tags) in &export.tags {
        db::set_tags(conn, gid, tags)?;
    }
    Ok(())
}

#[tauri::command]
pub fn import_library_json(state: State<'_, AppState>, json: String) -> Result<String, String> {
    let export: LibraryExport =
        serde_json::from_str(&json).map_err(|e| format!("This is not a Moss library file: {}", e))?;
    let count = export.games.len();
    {
        let conn = lock(&state)?;
        apply_export(&conn, export)?;
    }
    Ok(format!("Imported {} games, collections and settings.", count))
}

// ---------- Cloud sync (rclone) ----------

fn rclone_remotes() -> Result<Vec<String>, String> {
    if which("rclone").is_none() {
        return Ok(Vec::new());
    }
    let out = Command::new("rclone")
        .arg("listremotes")
        .output()
        .map_err(|e| format!("Could not run rclone: {}", e))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.trim().trim_end_matches(':').to_string())
        .filter(|l| !l.is_empty())
        .collect())
}

#[tauri::command]
pub fn get_cloud_status() -> CloudStatus {
    let remotes = rclone_remotes().unwrap_or_default();
    CloudStatus {
        rclone: which("rclone").is_some(),
        remotes,
    }
}

fn remote_arg(remote: &str, folder: &str) -> Result<String, String> {
    let r = remote.trim();
    if r.is_empty() || !r.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.') {
        return Err("Pick a valid rclone remote".to_string());
    }
    let f = folder.trim().trim_matches('/');
    let f = if f.is_empty() { "moss" } else { f };
    if f.contains("..") {
        return Err("Bad cloud folder".to_string());
    }
    Ok(format!("{}:{}", r, f))
}

fn run_rclone(args: &[String]) -> Result<String, String> {
    let out = Command::new("rclone")
        .args(args)
        .output()
        .map_err(|e| format!("Could not run rclone: {}", e))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let text = err.lines().last().unwrap_or("rclone failed").trim();
        return Err(format!("rclone failed: {}", text));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[tauri::command]
pub fn cloud_push(state: State<'_, AppState>, remote: String, folder: String) -> Result<String, String> {
    if which("rclone").is_none() {
        return Err("rclone is not installed. Install rclone and run 'rclone config' first.".to_string());
    }
    let target = remote_arg(&remote, &folder)?;
    let sync_dir = moss_dir().join("sync");
    fs::create_dir_all(&sync_dir).map_err(|e| e.to_string())?;
    let export_json = {
        let conn = lock(&state)?;
        serde_json::to_string_pretty(&make_export(&conn)?).map_err(|e| e.to_string())?
    };
    fs::write(sync_dir.join("library.json"), export_json).map_err(|e| e.to_string())?;
    let backups = backups_root();
    fs::create_dir_all(&backups).map_err(|e| e.to_string())?;
    run_rclone(&[
        "sync".to_string(),
        sync_dir.to_string_lossy().to_string(),
        format!("{}/library", target),
        "--fast-list".to_string(),
    ])?;
    run_rclone(&[
        "sync".to_string(),
        backups.to_string_lossy().to_string(),
        format!("{}/backups", target),
        "--fast-list".to_string(),
    ])?;
    Ok(format!("Uploaded library data and save backups to {}.", target))
}

#[tauri::command]
pub fn cloud_pull(state: State<'_, AppState>, remote: String, folder: String) -> Result<String, String> {
    if which("rclone").is_none() {
        return Err("rclone is not installed. Install rclone and run 'rclone config' first.".to_string());
    }
    let source = remote_arg(&remote, &folder)?;
    let sync_dir = moss_dir().join("sync");
    let backups = backups_root();
    fs::create_dir_all(&sync_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&backups).map_err(|e| e.to_string())?;
    run_rclone(&[
        "sync".to_string(),
        format!("{}/library", source),
        sync_dir.to_string_lossy().to_string(),
        "--fast-list".to_string(),
    ])?;
    run_rclone(&[
        "sync".to_string(),
        format!("{}/backups", source),
        backups.to_string_lossy().to_string(),
        "--fast-list".to_string(),
    ])?;
    let library_file = sync_dir.join("library.json");
    let mut message = format!("Downloaded library data and save backups from {}.", source);
    if library_file.is_file() {
        if let Ok(text) = fs::read_to_string(&library_file) {
            if let Ok(export) = serde_json::from_str::<LibraryExport>(&text) {
                let conn = lock(&state)?;
                apply_export(&conn, export)?;
                message.push_str(" Library was imported.");
            }
        }
    }
    Ok(message)
}

// ---------- Update check ----------

fn version_parts(v: &str) -> Vec<u64> {
    v.trim_start_matches('v')
        .split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty())
        .filter_map(|p| p.parse::<u64>().ok())
        .collect()
}

#[tauri::command]
pub fn check_for_update(state: State<'_, AppState>) -> Result<UpdateInfo, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let url_api = "https://api.github.com/repos/er1-cc/moss/releases/latest";
    let resp = state
        .agent
        .get(url_api)
        .set("Accept", "application/vnd.github+json")
        .call();
    let json = match resp {
        Ok(r) => r.into_json::<serde_json::Value>().map_err(|e| e.to_string())?,
        Err(ureq::Error::Status(404, _)) => {
            return Ok(UpdateInfo {
                current: current.clone(),
                latest: current,
                url: "https://github.com/er1-cc/moss/releases".to_string(),
                available: false,
                notes: "No published GitHub release yet.".to_string(),
            });
        }
        Err(e) => return Err(format!("Update check failed: {}", crate::services::http::error_text(e))),
    };
    let latest = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let latest_clean = latest.trim_start_matches('v').to_string();
    let available = !latest_clean.is_empty() && version_parts(&latest_clean) > version_parts(&current);
    Ok(UpdateInfo {
        current: current.clone(),
        latest: if latest_clean.is_empty() { current } else { latest_clean },
        url: json
            .get("html_url")
            .and_then(|v| v.as_str())
            .unwrap_or("https://github.com/er1-cc/moss/releases")
            .to_string(),
        available,
        notes: json
            .get("body")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .chars()
            .take(400)
            .collect(),
    })
}
