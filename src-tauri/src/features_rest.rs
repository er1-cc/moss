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

// ---------- Virtual gamepad ----------

pub fn stop_vpad_child(state: &AppState) {
    if let Ok(mut guard) = state.vpad.lock() {
        if let Some(mut child) = guard.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn vpad_log_path() -> PathBuf {
    moss_dir().join("vpad.log")
}

fn start_vpad_process(state: &AppState, profile: &GameProfile) -> Result<(), String> {
    let device = profile.controller_device.trim();
    if device.is_empty() {
        return Err("Choose a connected controller first.".to_string());
    }
    if !Path::new(device).exists() {
        return Err(format!("Controller device not found: {}", device));
    }
    stop_vpad_child(state);
    let exe = env::current_exe().map_err(|e| format!("Could not find Moss binary: {}", e))?;
    let log_path = vpad_log_path();
    if let Some(parent) = log_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let log = fs::File::create(&log_path).map_err(|e| format!("Could not write virtual pad log: {}", e))?;
    let log_err = log.try_clone().map_err(|e| e.to_string())?;
    let dz = profile.controller_deadzone.clamp(0, 50).to_string();
    let mut child = Command::new(exe)
        .arg("--moss-vpad")
        .arg(device)
        .arg(if profile.controller_layout.trim().is_empty() { "xbox" } else { profile.controller_layout.trim() })
        .arg(if profile.controller_remap.trim().is_empty() { "standard" } else { profile.controller_remap.trim() })
        .arg(dz)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(log_err))
        .spawn()
        .map_err(|e| format!("Could not start virtual pad: {}", e))?;
    std::thread::sleep(Duration::from_millis(350));
    if let Ok(Some(status)) = child.try_wait() {
        let msg = fs::read_to_string(&log_path).unwrap_or_default();
        let line = msg.lines().last().unwrap_or("Virtual pad exited. Check /dev/uinput access.").trim().to_string();
        return Err(format!("Virtual pad could not start ({}): {}", status, line));
    }
    if let Ok(mut guard) = state.vpad.lock() {
        *guard = Some(child);
    }
    Ok(())
}

fn vpad_running(state: &AppState) -> bool {
    if let Ok(mut guard) = state.vpad.lock() {
        if let Some(child) = guard.as_mut() {
            match child.try_wait() {
                Ok(Some(_)) => {
                    *guard = None;
                    false
                }
                _ => true,
            }
        } else {
            false
        }
    } else {
        false
    }
}

pub fn ensure_virtual_pad(state: &AppState, game_id: &str) {
    let profile = {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return,
        };
        match db::get_profile(&conn, game_id) {
            Ok(p) => p,
            Err(_) => return,
        }
    };
    if profile.virtual_pad && !profile.controller_device.trim().is_empty() {
        if let Err(e) = start_vpad_process(state, &profile) {
            let _ = fs::write(vpad_log_path(), &e);
        }
    } else {
        stop_vpad_child(state);
    }
}

#[tauri::command]
pub fn get_virtual_pad_status(state: State<'_, AppState>) -> bool {
    vpad_running(&state)
}

#[tauri::command]
pub fn start_virtual_pad(state: State<'_, AppState>, id: String) -> Result<String, String> {
    let profile = {
        let conn = lock(&state)?;
        db::get_profile(&conn, &id)?
    };
    start_vpad_process(&state, &profile)?;
    Ok("Virtual gamepad started. Leave Moss open while you play. Press Stop virtual pad to end it.".to_string())
}

#[tauri::command]
pub fn stop_virtual_pad(state: State<'_, AppState>) -> Result<String, String> {
    stop_vpad_child(&state);
    Ok("Virtual gamepad stopped.".to_string())
}

// ---------- Screenshots ----------

fn screenshots_dir(game_id: &str) -> PathBuf {
    moss_dir().join("screenshots").join(sanitize(game_id))
}

fn png_data_url(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    Ok(format!("data:image/png;base64,{}", B64.encode(bytes)))
}

#[tauri::command]
pub fn list_screenshots(state: State<'_, AppState>, id: String) -> Result<Vec<ScreenshotInfo>, String> {
    {
        let conn = lock(&state)?;
        let _ = db::get_game(&conn, &id)?;
    }
    let dir = screenshots_dir(&id);
    let entries = match fs::read_dir(&dir) {
        Ok(e) => e,
        Err(_) => return Ok(Vec::new()),
    };
    let mut out: Vec<(i64, PathBuf, String, i64)> = Vec::new();
    for e in entries.flatten() {
        let path = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if !path.is_file() || !name.to_lowercase().ends_with(".png") {
            continue;
        }
        let meta = match fs::metadata(&path) {
            Ok(m) => m,
            Err(_) => continue,
        };
        let created = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        out.push((created, path, name, meta.len() as i64));
    }
    out.sort_by(|a, b| b.0.cmp(&a.0));
    out.truncate(60);
    let mut result = Vec::new();
    for (created, path, name, bytes) in out {
        if let Ok(data_url) = png_data_url(&path) {
            result.push(ScreenshotInfo { name, created_at: created, bytes, data_url });
        }
    }
    Ok(result)
}

fn capture_screenshot(game_id: &str) -> Result<PathBuf, String> {
    let dir = screenshots_dir(game_id);
    fs::create_dir_all(&dir).map_err(|e| format!("Could not create screenshot folder: {}", e))?;
    let mut ts = now_secs();
    let mut path = dir.join(format!("screenshot-{}.png", ts));
    while path.exists() {
        ts += 1;
        path = dir.join(format!("screenshot-{}.png", ts));
    }
    let mut tried = Vec::new();
    // Wayland: grim can write the image to stdout.
    if env::var("WAYLAND_DISPLAY").is_ok() || env::var("DISPLAY").is_ok() {
        if which("grim").is_some() {
            if let Ok(out) = Command::new("grim").arg("-").output() {
                if out.status.success() && !out.stdout.is_empty() {
                    fs::write(&path, &out.stdout).map_err(|e| format!("Could not save screenshot: {}", e))?;
                    return Ok(path);
                }
                tried.push("grim".to_string());
            }
        }
        let writers: Vec<(&str, Vec<String>)> = vec![
            ("spectacle", vec!["-b".into(), "-n".into(), "-o".into(), path.to_string_lossy().to_string()]),
            ("gnome-screenshot", vec!["-f".into(), path.to_string_lossy().to_string()]),
            ("scrot", vec!["-o".into(), path.to_string_lossy().to_string()]),
            ("import", vec!["-window".into(), "root".into(), path.to_string_lossy().to_string()]),
        ];
        for (tool, args) in writers {
            if which(tool).is_none() {
                continue;
            }
            let ok = Command::new(tool)
                .args(&args)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if ok && path.metadata().map(|m| m.len() > 0).unwrap_or(false) {
                return Ok(path);
            }
            tried.push(tool.to_string());
        }
    }
    let _ = fs::remove_file(&path);
    if tried.is_empty() {
        Err("No screenshot tool found. Install grim (Wayland), spectacle, gnome-screenshot, scrot or ImageMagick (import).".to_string())
    } else {
        Err(format!("Screenshot capture failed. Tried: {}. Make sure Moss can see the game screen.", tried.join(", ")))
    }
}

#[tauri::command]
pub fn take_screenshot(state: State<'_, AppState>, id: String) -> Result<String, String> {
    {
        let conn = lock(&state)?;
        let _ = db::get_game(&conn, &id)?;
    }
    let path = capture_screenshot(&id)?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn delete_screenshot(state: State<'_, AppState>, id: String, name: String) -> Result<(), String> {
    {
        let conn = lock(&state)?;
        let _ = db::get_game(&conn, &id)?;
    }
    if name.contains('/') || name.contains('\\') || !name.to_lowercase().ends_with(".png") {
        return Err("Bad screenshot name".to_string());
    }
    let path = screenshots_dir(&id).join(&name);
    if path.is_file() {
        fs::remove_file(&path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

// ---------- Mod manager ----------

fn mods_root(game_id: &str) -> PathBuf {
    moss_dir().join("mods").join(sanitize(game_id))
}

fn count_tree(path: &Path) -> (i64, i64) {
    let meta = match fs::metadata(path) {
        Ok(m) => m,
        Err(_) => return (0, 0),
    };
    if meta.is_file() {
        return (1, meta.len() as i64);
    }
    let mut files = 0i64;
    let mut bytes = 0i64;
    let entries = match fs::read_dir(path) {
        Ok(e) => e,
        Err(_) => return (0, 0),
    };
    for e in entries.flatten() {
        let (f, b) = count_tree(&e.path());
        files += f;
        bytes += b;
    }
    (files, bytes)
}

fn copy_tree(src: &Path, dst: &Path, base: &Path, rel_out: &mut Vec<String>) -> Result<(), String> {
    let meta = fs::metadata(src).map_err(|e| format!("Could not read {}: {}", src.display(), e))?;
    if meta.is_dir() {
        fs::create_dir_all(dst).map_err(|e| e.to_string())?;
        for e in fs::read_dir(src).map_err(|e| e.to_string())?.flatten() {
            copy_tree(&e.path(), &dst.join(e.file_name()), base, rel_out)?;
        }
    } else if meta.is_file() {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::copy(src, dst).map_err(|e| format!("Could not copy {}: {}", src.display(), e))?;
        if let Ok(rel) = src.strip_prefix(base) {
            rel_out.push(rel.to_string_lossy().to_string());
        }
    }
    Ok(())
}

fn valid_mod_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains('/') && !name.contains('\\')
}

fn list_mods_for(game_id: &str, conn: &Connection) -> Result<Vec<ModInfo>, String> {
    let dir = mods_root(game_id);
    let entries = match fs::read_dir(&dir) {
        Ok(e) => e,
        Err(_) => return Ok(Vec::new()),
    };
    let mut out = Vec::new();
    for e in entries.flatten() {
        let p = e.path();
        if !p.is_dir() {
            continue;
        }
        let folder = e.file_name().to_string_lossy().to_string();
        let (files, bytes) = count_tree(&p);
        out.push(ModInfo {
            folder: folder.clone(),
            files,
            bytes,
            enabled: db::mod_enabled(conn, game_id, &folder),
        });
    }
    out.sort_by(|a, b| a.folder.to_lowercase().cmp(&b.folder.to_lowercase()));
    Ok(out)
}

#[tauri::command]
pub fn list_mods(state: State<'_, AppState>, id: String) -> Result<Vec<ModInfo>, String> {
    let conn = lock(&state)?;
    let _ = db::get_game(&conn, &id)?;
    list_mods_for(&id, &conn)
}

#[tauri::command]
pub fn import_mod(state: State<'_, AppState>, id: String, source_path: String) -> Result<ModInfo, String> {
    let conn = lock(&state)?;
    let _ = db::get_game(&conn, &id)?;
    import_mod_inner(&id, &source_path)
}

fn import_mod_inner(id: &str, source_path: &str) -> Result<ModInfo, String> {
    let src = expand_tilde(source_path);
    if !src.is_dir() {
        return Err(format!("Mod folder not found: {}", src.display()));
    }
    let folder = src
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "Bad mod folder name".to_string())?
        .to_string();
    if !valid_mod_name(&folder) {
        return Err("Bad mod folder name".to_string());
    }
    let dest_root = mods_root(id);
    let dest = dest_root.join(&folder);
    if dest.exists() {
        return Err(format!("A mod named '{}' already exists for this game.", folder));
    }
    fs::create_dir_all(&dest_root).map_err(|e| format!("Could not create mods folder: {}", e))?;
    let mut rels = Vec::new();
    copy_tree(&src, &dest, &src, &mut rels)?;
    let (files, bytes) = count_tree(&dest);
    if files == 0 {
        let _ = fs::remove_dir_all(&dest);
        return Err("The mod folder is empty.".to_string());
    }
    Ok(ModInfo { folder, files, bytes, enabled: false })
}

fn set_mod_enabled_inner(conn: &Connection, game_id: &str, folder: &str, enabled: bool) -> Result<(), String> {
    if !valid_mod_name(folder) {
        return Err("Bad mod folder name".to_string());
    }
    let mod_dir = mods_root(game_id).join(folder);
    if !mod_dir.is_dir() {
        return Err("Mod not found".to_string());
    }
    let profile = db::get_profile(conn, game_id)?;
    let target = expand_tilde(&profile.mod_dir);
    if profile.mod_dir.trim().is_empty() {
        return Err("Set the game mod folder first, then enable the mod.".to_string());
    }
    if enabled {
        fs::create_dir_all(&target).map_err(|e| format!("Could not create game mod folder: {}", e))?;
        let mut rels = Vec::new();
        copy_tree(&mod_dir, &target, &mod_dir, &mut rels)?;
        db::add_mod_files(conn, game_id, folder, &rels)?;
        db::set_mod_enabled(conn, game_id, folder, true)
    } else {
        for rel in db::mod_files(conn, game_id, folder)? {
            let p = target.join(&rel);
            if p.is_file() {
                let _ = fs::remove_file(&p);
            }
            let mut parent = p.parent();
            while let Some(dir) = parent {
                if dir == target || !dir.starts_with(&target) {
                    break;
                }
                if fs::remove_dir(dir).is_err() {
                    break;
                }
                parent = dir.parent();
            }
        }
        db::clear_mod_files(conn, game_id, folder)?;
        db::set_mod_enabled(conn, game_id, folder, false)
    }
}

#[tauri::command]
pub fn set_mod_enabled(state: State<'_, AppState>, id: String, folder: String, enabled: bool) -> Result<String, String> {
    let conn = lock(&state)?;
    set_mod_enabled_inner(&conn, &id, &folder, enabled)?;
    if enabled {
        Ok(format!("Mod '{}' enabled and copied to the game mod folder.", folder))
    } else {
        Ok(format!("Mod '{}' disabled and its files removed from the game mod folder.", folder))
    }
}

#[tauri::command]
pub fn delete_mod(state: State<'_, AppState>, id: String, folder: String) -> Result<(), String> {
    let conn = lock(&state)?;
    if !valid_mod_name(&folder) {
        return Err("Bad mod folder name".to_string());
    }
    if db::mod_enabled(&conn, &id, &folder) {
        set_mod_enabled_inner(&conn, &id, &folder, false)?;
    }
    let dir = mods_root(&id).join(&folder);
    if dir.is_dir() {
        fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    db::delete_mod_state(&conn, &id, &folder)?;
    Ok(())
}

// ---------- Collection files ----------

fn export_collection_inner(conn: &Connection, id: i64) -> Result<String, String> {
    let list = db::list_collections(conn)?;
    let c = list.into_iter().find(|x| x.id == id).ok_or_else(|| "Collection not found".to_string())?;
    let file = CollectionFile { version: 1, name: c.name, game_ids: c.game_ids };
    serde_json::to_string_pretty(&file).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_collection_json(state: State<'_, AppState>, id: i64) -> Result<String, String> {
    let conn = lock(&state)?;
    export_collection_inner(&conn, id)
}

fn import_collection_inner(conn: &Connection, json: &str) -> Result<String, String> {
    let file: CollectionFile = serde_json::from_str(json).map_err(|e| format!("This is not a Moss collection file: {}", e))?;
    if file.version != 1 {
        return Err(format!("Unsupported collection file version {}", file.version));
    }
    let name = file.name.trim();
    if name.is_empty() {
        return Err("Collection name is empty".to_string());
    }
    let existing: HashSet<String> = db::list_games(conn)?.into_iter().map(|g| g.id).collect();
    let c = db::create_collection(conn, name)?;
    let mut added = 0usize;
    let mut missing = 0usize;
    for gid in &file.game_ids {
        if existing.contains(gid) {
            let was = db::list_collections(conn)?.into_iter().any(|x| x.id == c.id && x.game_ids.contains(gid));
            if !was {
                added += 1;
            }
            db::set_collection_game(conn, c.id, gid, true)?;
        } else {
            missing += 1;
        }
    }
    if missing > 0 {
        Ok(format!("Imported collection '{}': {} games added, {} not in this library.", c.name, added, missing))
    } else {
        Ok(format!("Imported collection '{}': {} games added.", c.name, added))
    }
}

#[tauri::command]
pub fn import_collection_json(state: State<'_, AppState>, json: String) -> Result<String, String> {
    let conn = lock(&state)?;
    import_collection_inner(&conn, &json)
}

// ---------- Theme files ----------

fn themes_dir() -> PathBuf {
    moss_dir().join("themes")
}

fn valid_theme_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn valid_theme_value(v: &str) -> bool {
    let t = v.trim();
    !t.is_empty()
        && t.len() <= 80
        && !t.contains(';')
        && !t.contains('{')
        && !t.contains('}')
        && !t.contains('<')
        && !t.contains('>')
        && !t.to_lowercase().contains("url(")
}

#[derive(Deserialize)]
struct ThemeFile {
    #[serde(default)]
    name: String,
    bg: String,
    #[serde(default)]
    bg_glow: String,
    panel: String,
    panel_strong: String,
    line: String,
    text: String,
    muted: String,
    #[serde(default)]
    accent_ink: String,
}

fn read_theme_file(path: &Path) -> Result<(String, ThemeVars), String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("Could not read theme file: {}", e))?;
    let f: ThemeFile = serde_json::from_str(&raw).map_err(|e| format!("Bad theme JSON: {}", e))?;
    let mut name = f.name.trim().to_string();
    if name.is_empty() {
        name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Theme").to_string();
    }
    let vars = ThemeVars {
        bg: f.bg.trim().to_string(),
        bg_glow: if f.bg_glow.trim().is_empty() { "transparent".to_string() } else { f.bg_glow.trim().to_string() },
        panel: f.panel.trim().to_string(),
        panel_strong: f.panel_strong.trim().to_string(),
        line: f.line.trim().to_string(),
        text: f.text.trim().to_string(),
        muted: f.muted.trim().to_string(),
        accent_ink: if f.accent_ink.trim().is_empty() { "#0a0a0a".to_string() } else { f.accent_ink.trim().to_string() },
    };
    for (label, v) in [
        ("bg", &vars.bg), ("panel", &vars.panel), ("panel_strong", &vars.panel_strong),
        ("line", &vars.line), ("text", &vars.text), ("muted", &vars.muted),
        ("bg_glow", &vars.bg_glow), ("accent_ink", &vars.accent_ink),
    ] {
        if !valid_theme_value(v) {
            return Err(format!("Theme value '{}' is empty or not allowed", label));
        }
    }
    Ok((name, vars))
}

#[tauri::command]
pub fn list_themes() -> Vec<ThemeInfo> {
    let mut out = vec![
        ThemeInfo { id: "mono".to_string(), name: "Mono".to_string(), custom: false },
        ThemeInfo { id: "light".to_string(), name: "Light".to_string(), custom: false },
        ThemeInfo { id: "nord".to_string(), name: "Nord".to_string(), custom: false },
        ThemeInfo { id: "sepia".to_string(), name: "Sepia".to_string(), custom: false },
    ];
    let dir = themes_dir();
    if let Ok(entries) = fs::read_dir(&dir) {
        let mut custom = Vec::new();
        for e in entries.flatten() {
            let path = e.path();
            let id = e.file_name().to_string_lossy().trim_end_matches(".json").to_string();
            if path.extension().and_then(|x| x.to_str()) != Some("json") || !valid_theme_id(&id) {
                continue;
            }
            if let Ok((name, _)) = read_theme_file(&path) {
                custom.push(ThemeInfo { id: format!("custom:{}", id), name, custom: true });
            }
        }
        custom.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        out.extend(custom);
    }
    out
}

#[tauri::command]
pub fn get_custom_theme(id: String) -> Result<ThemeVars, String> {
    let raw = id.trim_start_matches("custom:");
    if !valid_theme_id(raw) {
        return Err("Bad theme id".to_string());
    }
    let path = themes_dir().join(format!("{}.json", raw));
    if !path.is_file() {
        return Err("Theme file not found".to_string());
    }
    read_theme_file(&path).map(|(_, vars)| vars)
}

#[tauri::command]
pub fn open_themes_folder() -> Result<String, String> {
    let dir = themes_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let example = dir.join("example-theme.json.txt");
    if !example.exists() {
        let sample = "{\n  \"name\": \"Ocean\",\n  \"bg\": \"#0b1b26\",\n  \"bg_glow\": \"rgba(80,180,220,.12)\",\n  \"panel\": \"rgba(180,225,240,.08)\",\n  \"panel_strong\": \"rgba(180,225,240,.16)\",\n  \"line\": \"rgba(180,225,240,.2)\",\n  \"text\": \"#eef8fb\",\n  \"muted\": \"#95b5c2\",\n  \"accent_ink\": \"#08141b\"\n}\n";
        let _ = fs::write(&example, sample);
    }
    Command::new("xdg-open")
        .arg(&dir)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Could not open themes folder: {}", e))?;
    Ok(dir.to_string_lossy().to_string())
}

// ---------- Player history and cloud test ----------

#[tauri::command]
pub fn get_player_history(state: State<'_, AppState>, id: String) -> Result<Vec<PlayerPoint>, String> {
    let conn = lock(&state)?;
    let _ = db::get_game(&conn, &id)?;
    db::list_player_history(&conn, &id)
}

#[tauri::command]
pub fn test_cloud(remote: String) -> Result<String, String> {
    if which("rclone").is_none() {
        return Err("rclone is not installed. Install rclone and run 'rclone config' first.".to_string());
    }
    let r = remote.trim().trim_end_matches(':');
    if r.is_empty() || !r.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.') {
        return Err("Pick a valid rclone remote".to_string());
    }
    run_rclone(&["lsd".to_string(), format!("{}:", r)])?;
    Ok(format!("Connection to '{}' works.", r))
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

#[tauri::command]
pub async fn install_update(state: State<'_, AppState>) -> Result<String, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let release = state
        .agent
        .get("https://api.github.com/repos/er1-cc/moss/releases/latest")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(404, _) => "No published GitHub release yet.".to_string(),
            other => format!("Could not read the latest release: {}", crate::services::http::error_text(other)),
        })?;
    let json = release
        .into_json::<serde_json::Value>()
        .map_err(|e| format!("Bad release data: {}", e))?;
    let latest = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim_start_matches('v')
        .to_string();
    if latest.is_empty() || version_parts(&latest) <= version_parts(&current) {
        return Ok(format!("Moss is already up to date ({}).", current));
    }
    let assets = json
        .get("assets")
        .and_then(|a| a.as_array())
        .ok_or_else(|| "The latest release has no downloadable files.".to_string())?;
    let appimage = assets.iter().find(|a| {
        a.get("name")
            .and_then(|n| n.as_str())
            .map(|n| n.to_ascii_lowercase().ends_with(".appimage"))
            .unwrap_or(false)
    });
    let deb = assets.iter().find(|a| {
        a.get("name")
            .and_then(|n| n.as_str())
            .map(|n| n.ends_with(".deb"))
            .unwrap_or(false)
    });
    let asset = match appimage.or(deb) {
        Some(a) => a,
        None => return Err("The latest release has no AppImage or .deb file.".to_string()),
    };
    let name = asset
        .get("name")
        .and_then(|n| n.as_str())
        .unwrap_or("moss-update");
    let url = asset
        .get("browser_download_url")
        .and_then(|u| u.as_str())
        .ok_or_else(|| "The release file has no download link.".to_string())?;
    let is_appimage = name.to_ascii_lowercase().ends_with(".appimage");
    let updates = moss_dir().join("updates");
    fs::create_dir_all(&updates).map_err(|e| format!("Could not create updates folder: {}", e))?;
    let safe_name: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let dest = updates.join(&safe_name);
    let resp = state
        .agent
        .get(url)
        .call()
        .map_err(|e| format!("Download failed: {}", crate::services::http::error_text(e)))?;
    {
        let mut reader = resp.into_reader();
        let mut file = fs::File::create(&dest)
            .map_err(|e| format!("Could not write update file: {}", e))?;
        std::io::copy(&mut reader, &mut file).map_err(|e| format!("Download failed: {}", e))?;
    }
    if is_appimage {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&dest, fs::Permissions::from_mode(0o755));
        if cfg!(debug_assertions) {
            return Ok(format!(
                "Update {} downloaded to {}. Automatic install is off in a development build.",
                latest,
                dest.display()
            ));
        }
        let target = env::var("APPIMAGE")
            .ok()
            .filter(|p| !p.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| env::current_exe().unwrap_or_else(|_| dest.clone()));
        if let Some(parent) = target.parent() {
            let tmp = parent.join(format!(".{}.new", target.file_name().and_then(|n| n.to_str()).unwrap_or("moss")));
            if fs::copy(&dest, &tmp).is_ok() {
                let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755));
                if fs::rename(&tmp, &target).is_ok() {
                    return Ok(format!("Installed Moss {}. Restart Moss to use it.", latest));
                }
                let _ = fs::remove_file(&tmp);
            }
        }
        return Err(format!(
            "Downloaded {} to {}. Could not replace {}. Move the file there yourself, or install it as a new AppImage.",
            latest,
            dest.display(),
            target.display()
        ));
    }
    if which("pkexec").is_some() && which("dpkg").is_some() {
        let out = Command::new("pkexec")
            .arg("dpkg")
            .arg("-i")
            .arg(&dest)
            .output()
            .map_err(|e| format!("Could not start package install: {}", e))?;
        if out.status.success() {
            return Ok(format!("Installed Moss {}. Restart Moss to use it.", latest));
        }
        let err = String::from_utf8_lossy(&out.stderr);
        let line = err.lines().last().unwrap_or("package install failed").trim();
        return Err(format!(
            "Downloaded the .deb to {}. Install did not finish: {}. Run: sudo dpkg -i {}",
            dest.display(),
            line,
            dest.display()
        ));
    }
    Ok(format!(
        "Downloaded Moss {} to {}. Install it in a terminal with: sudo dpkg -i {}",
        latest,
        dest.display(),
        dest.display()
    ))
}

