use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const MAX_IMAGE_BYTES: u64 = 30 * 1024 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ImageEntry {
    pub name: String,
    pub path: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ImageBrowser {
    pub path: String,
    pub parent: Option<String>,
    pub dirs: Vec<ImageEntry>,
    pub images: Vec<ImageEntry>,
}

fn image_mime(ext: &str) -> Option<&'static str> {
    match ext.to_lowercase().as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        "bmp" => Some("image/bmp"),
        "avif" => Some("image/avif"),
        _ => None,
    }
}

fn expand(path: &str) -> PathBuf {
    let trimmed = path.trim();
    if trimmed == "~" {
        if let Some(home) = dirs::home_dir() {
            return home;
        }
    }
    if let Some(rest) = trimmed.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(trimmed)
}

fn start_dir(dir: Option<String>) -> PathBuf {
    if let Some(raw) = dir {
        if !raw.trim().is_empty() {
            let p = expand(&raw);
            if p.is_dir() {
                return p;
            }
        }
    }
    for candidate in [
        dirs::picture_dir(),
        dirs::home_dir().map(|h| h.join("Pictures")),
    ]
    .into_iter()
    .flatten()
    {
        if candidate.is_dir() {
            return candidate;
        }
    }
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"))
}

#[tauri::command]
pub fn list_image_files(dir: Option<String>) -> Result<ImageBrowser, String> {
    let path = start_dir(dir);
    let entries = fs::read_dir(&path).map_err(|e| format!("Could not read folder: {}", e))?;
    let mut dirs: Vec<ImageEntry> = Vec::new();
    let mut images: Vec<ImageEntry> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let p = entry.path();
        if p.is_dir() {
            dirs.push(ImageEntry {
                name,
                path: p.to_string_lossy().to_string(),
            });
        } else if p.is_file() {
            let is_image = p
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| image_mime(e).is_some())
                .unwrap_or(false);
            if is_image {
                images.push(ImageEntry {
                    name,
                    path: p.to_string_lossy().to_string(),
                });
            }
        }
    }
    dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    images.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(ImageBrowser {
        path: path.to_string_lossy().to_string(),
        parent: path
            .parent()
            .filter(|p| p != &Path::new(""))
            .map(|p| p.to_string_lossy().to_string()),
        dirs,
        images,
    })
}

#[tauri::command]
pub fn read_background_image(path: String) -> Result<String, String> {
    let p = expand(&path);
    if !p.is_file() {
        return Err("Image file not found.".to_string());
    }
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();
    let mime = image_mime(ext)
        .ok_or_else(|| "This file type is not a supported image.".to_string())?;
    let meta = fs::metadata(&p).map_err(|e| format!("Could not read image: {}", e))?;
    if meta.len() > MAX_IMAGE_BYTES {
        return Err("The image is larger than 30 MB.".to_string());
    }
    let bytes = fs::read(&p).map_err(|e| format!("Could not read image: {}", e))?;
    Ok(format!("data:{};base64,{}", mime, B64.encode(bytes)))
}
