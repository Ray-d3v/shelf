use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::model::{Settings, ShelfItem};

#[derive(Serialize, Deserialize)]
struct PersistedShelf {
    version: u32,
    settings: Settings,
    items: Vec<ShelfItem>,
}

/// Platform-native app data path (`%APPDATA%\Shelf\shelf.json` on Windows,
/// `~/Library/Application Support/Shelf/shelf.json` on macOS, `$XDG_DATA_HOME/shelf/shelf.json` on Linux).
pub fn data_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("Shelf").join("shelf.json"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|p| {
            PathBuf::from(p)
                .join("Library")
                .join("Application Support")
                .join("Shelf")
                .join("shelf.json")
        })
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share")))
            .map(|p| p.join("shelf").join("shelf.json"))
    }
}

pub fn load() -> Option<(Settings, Vec<ShelfItem>)> {
    let path = data_path()?;
    let raw = fs::read_to_string(path).ok()?;
    let data: PersistedShelf = serde_json::from_str(&raw).ok()?;
    Some((data.settings, data.items))
}

pub fn save(settings: &Settings, items: &[ShelfItem]) {
    let Some(path) = data_path() else { return };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let payload = PersistedShelf {
        version: 1,
        settings: settings.clone(),
        items: items.to_vec(),
    };
    if let Ok(json) = serde_json::to_string_pretty(&payload) {
        let _ = fs::write(path, json);
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn inspect_path(path: &Path) -> (Option<u64>, bool, bool) {
    match fs::metadata(path) {
        Ok(meta) => {
            let is_dir = meta.is_dir();
            let size = if is_dir { None } else { Some(meta.len()) };
            (size, is_dir, true)
        }
        Err(_) => (None, false, false),
    }
}

pub fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned())
}

pub fn parent_hint(path: &Path) -> String {
    path.parent()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}
