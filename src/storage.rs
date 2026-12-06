use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::model::{ClipboardEntry, Settings, ShelfItem};

#[derive(Serialize, Deserialize)]
struct PersistedShelf {
    version: u32,
    settings: Settings,
    items: Vec<ShelfItem>,
    #[serde(default)]
    clipboard: Vec<ClipboardEntry>,
}

/// Portable-first storage path:
/// Uses `shelf-data.json` beside the executable when that folder is writable (portable mode),
/// falling back to the OS app-data directory when installed in a read-only location.
pub fn data_path() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let portable = dir.join("shelf-data.json");
        if portable.exists() || is_dir_writable(dir) {
            return Some(portable);
        }
    }
    os_data_path()
}

fn is_dir_writable(dir: &Path) -> bool {
    let probe = dir.join(".shelf-write-probe");
    if fs::write(&probe, b"").is_ok() {
        let _ = fs::remove_file(&probe);
        true
    } else {
        false
    }
}

fn os_data_path() -> Option<PathBuf> {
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

pub fn load() -> Option<(Settings, Vec<ShelfItem>, Vec<ClipboardEntry>)> {
    let path = data_path()?;
    let raw = fs::read_to_string(path).ok()?;
    let data: PersistedShelf = serde_json::from_str(&raw).ok()?;
    Some((data.settings, data.items, data.clipboard))
}

pub fn save(settings: &Settings, items: &[ShelfItem], clipboard: &[ClipboardEntry]) {
    let Some(path) = data_path() else { return };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let payload = PersistedShelf {
        version: 2,
        settings: settings.clone(),
        items: items.to_vec(),
        clipboard: clipboard.to_vec(),
    };
    if let Ok(json) = serde_json::to_string_pretty(&payload) {
        let _ = fs::write(path, json);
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
