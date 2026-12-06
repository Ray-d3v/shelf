use std::collections::HashMap;
use std::path::{Path, PathBuf};

use rune::{Color, DragItem, DragOutcome, Image, ImageCache, TextEdit, Waker, WindowHandle, oklch};
use serde::{Deserialize, Serialize};

use crate::storage;

const MAX_UNDO: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    System,
    Dark,
    Light,
}

impl ThemeMode {
    pub fn cycle(self) -> Self {
        match self {
            Self::System => Self::Dark,
            Self::Dark => Self::Light,
            Self::Light => Self::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Auto",
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }

    pub fn is_dark(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Dark => true,
            Self::Light => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub always_on_top: bool,
    pub auto_remove_on_drag: bool,
    pub auto_stack_drops: bool,
    #[serde(default)]
    pub grid_view: bool,
    pub compact: bool,
    pub theme: ThemeMode,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            always_on_top: true,
            auto_remove_on_drag: true,
            auto_stack_drops: true,
            grid_view: false,
            compact: false,
            theme: ThemeMode::System,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    All,
    Files,
    Text,
    Pinned,
}

impl Filter {
    pub const ALL: &'static [Self] = &[Self::All, Self::Files, Self::Text, Self::Pinned];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Files => "Files",
            Self::Text => "Snippets",
            Self::Pinned => "Pinned",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Image,
    Doc,
    Code,
    Archive,
    Media,
    Folder,
    Stack,
    Link,
    Text,
    Other,
}

impl Category {
    pub fn from_path(path: &Path, is_dir: bool) -> Self {
        if is_dir {
            return Self::Folder;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase);
        match ext.as_deref() {
            Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "heic" | "avif" | "bmp" | "ico") => Self::Image,
            Some("pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "md" | "txt" | "rtf" | "csv" | "pages") => Self::Doc,
            Some("rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go" | "c" | "cpp" | "h" | "json" | "toml" | "yaml" | "yml" | "html" | "css" | "sh" | "ps1" | "sql") => Self::Code,
            Some("zip" | "tar" | "gz" | "7z" | "rar" | "dmg" | "iso" | "xz") => Self::Archive,
            Some("mp4" | "mov" | "mkv" | "webm" | "mp3" | "wav" | "flac" | "m4a" | "ogg") => Self::Media,
            _ => Self::Other,
        }
    }

    pub fn is_image_path(path: &Path) -> bool {
        Self::from_path(path, false) == Self::Image
    }

    /// Luminous OKLab top/bottom gradient pair for tactile squircle icon tiles.
    pub fn tile_gradient(self, dark: bool) -> (Color, Color) {
        let (lt, lb, c) = if dark {
            (0.62, 0.44, 0.17)
        } else {
            (0.68, 0.52, 0.16)
        };
        match self {
            Self::Image => (oklch(lt, c, 305.0), oklch(lb, c, 275.0)),      // Iris / Violet
            Self::Doc => (oklch(lt, c, 28.0), oklch(lb, c, 12.0)),          // Coral / Crimson
            Self::Code => (oklch(lt, c, 240.0), oklch(lb, c, 260.0)),       // Cobalt
            Self::Archive => (oklch(lt, 0.15, 78.0), oklch(lb, 0.15, 58.0)),// Warm Amber
            Self::Media => (oklch(lt, c, 350.0), oklch(lb, c, 328.0)),      // Rose
            Self::Folder => (oklch(lt, 0.14, 222.0), oklch(lb, 0.14, 238.0)),// Sky
            Self::Stack => (oklch(lt, 0.15, 168.0), oklch(lb, 0.15, 192.0)), // Emerald / Teal
            Self::Link => (oklch(lt, 0.15, 208.0), oklch(lb, 0.15, 232.0)),  // Cerulean
            Self::Text => (oklch(lt, 0.13, 152.0), oklch(lb, 0.13, 172.0)),  // Sage / Mint
            Self::Other => (oklch(0.54, 0.02, 260.0), oklch(0.40, 0.02, 260.0)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemKind {
    File {
        path: PathBuf,
        size: Option<u64>,
        is_dir: bool,
        exists: bool,
    },
    Stack {
        title: String,
        paths: Vec<PathBuf>,
        total_size: u64,
        #[serde(default)]
        expanded: bool,
    },
    Text {
        content: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShelfItem {
    pub id: u64,
    pub pinned: bool,
    pub kind: ItemKind,
}

impl ShelfItem {
    pub fn category(&self) -> Category {
        match &self.kind {
            ItemKind::File { path, is_dir, .. } => Category::from_path(path, *is_dir),
            ItemKind::Stack { .. } => Category::Stack,
            ItemKind::Text { content } => {
                let t = content.trim();
                if t.starts_with("http://") || t.starts_with("https://") {
                    Category::Link
                } else {
                    Category::Text
                }
            }
        }
    }

    pub fn title(&self) -> String {
        match &self.kind {
            ItemKind::File { path, .. } => storage::file_name(path),
            ItemKind::Stack { title, .. } => title.clone(),
            ItemKind::Text { content } => {
                let first = content.lines().find(|l| !l.trim().is_empty()).unwrap_or(content);
                let trimmed = first.trim();
                let clean = trimmed
                    .strip_prefix("https://")
                    .or_else(|| trimmed.strip_prefix("http://"))
                    .unwrap_or(trimmed);
                let mut chars = clean.chars();
                let preview: String = chars.by_ref().take(46).collect();
                if chars.next().is_some() {
                    format!("{preview}…")
                } else {
                    preview
                }
            }
        }
    }

    pub fn subtitle(&self) -> String {
        match &self.kind {
            ItemKind::File { path, size, is_dir, exists } => {
                let mut parts = Vec::new();
                if !exists {
                    parts.push("Missing".to_string());
                } else if *is_dir {
                    parts.push("Folder".to_string());
                } else if let Some(b) = size {
                    parts.push(storage::format_bytes(*b));
                }
                if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    let up = ext.to_ascii_uppercase();
                    if !up.is_empty() && up.len() <= 5 {
                        parts.push(up);
                    }
                }
                let parent = storage::parent_hint(path);
                if !parent.is_empty() {
                    parts.push(parent);
                }
                parts.join(" · ")
            }
            ItemKind::Stack { paths, total_size, .. } => {
                if *total_size > 0 {
                    format!("{} files · {}", paths.len(), storage::format_bytes(*total_size))
                } else {
                    format!("{} files", paths.len())
                }
            }
            ItemKind::Text { content } => {
                if self.category() == Category::Link {
                    "Web link".into()
                } else {
                    let lines = content.lines().count().max(1);
                    let chars = content.chars().count();
                    if lines > 1 {
                        format!("{lines} lines · {chars} chars")
                    } else {
                        format!("Snippet · {chars} chars")
                    }
                }
            }
        }
    }

    pub fn primary_path(&self) -> Option<&Path> {
        match &self.kind {
            ItemKind::File { path, .. } => Some(path.as_path()),
            ItemKind::Stack { paths, .. } => paths.first().map(PathBuf::as_path),
            ItemKind::Text { .. } => None,
        }
    }

    pub fn copy_value(&self) -> String {
        match &self.kind {
            ItemKind::File { path, .. } => path.display().to_string(),
            ItemKind::Stack { paths, .. } => paths
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join("\n"),
            ItemKind::Text { content } => content.clone(),
        }
    }

    pub fn matches_filter(&self, filter: Filter) -> bool {
        match filter {
            Filter::All => true,
            Filter::Pinned => self.pinned,
            Filter::Text => matches!(self.kind, ItemKind::Text { .. }),
            Filter::Files => matches!(self.kind, ItemKind::File { .. } | ItemKind::Stack { .. }),
        }
    }

    pub fn matches_query(&self, query: &str) -> bool {
        if query.is_empty() {
            return true;
        }
        let q = query.to_ascii_lowercase();
        match &self.kind {
            ItemKind::File { path, .. } => {
                storage::file_name(path).to_ascii_lowercase().contains(&q)
                    || path.to_string_lossy().to_ascii_lowercase().contains(&q)
            }
            ItemKind::Stack { title, paths, .. } => {
                title.to_ascii_lowercase().contains(&q)
                    || paths.iter().any(|p| storage::file_name(p).to_ascii_lowercase().contains(&q))
            }
            ItemKind::Text { content } => content.to_ascii_lowercase().contains(&q),
        }
    }
}

pub struct State {
    pub items: Vec<ShelfItem>,
    pub undo_stack: Vec<Vec<ShelfItem>>,
    pub selected: Vec<u64>,
    pub dragging_id: Option<u64>,
    pub drop_over: bool,
    pub incoming_paths: Vec<PathBuf>,
    pub search: TextEdit,
    pub search_open: bool,
    pub settings_open: bool,
    pub filter: Filter,
    pub settings: Settings,
    pub status: Option<String>,
    pub next_id: u64,
    pub persist: bool,
    pub window: Option<WindowHandle>,
    pub image_cache: Option<ImageCache>,
    pub thumbs: HashMap<PathBuf, Image>,
}

impl Default for State {
    fn default() -> Self {
        Self::new_in_memory()
    }
}

impl State {
    pub fn new_in_memory() -> Self {
        Self {
            items: Vec::new(),
            undo_stack: Vec::new(),
            selected: Vec::new(),
            dragging_id: None,
            drop_over: false,
            incoming_paths: Vec::new(),
            search: TextEdit::new(""),
            search_open: false,
            settings_open: false,
            filter: Filter::All,
            settings: Settings::default(),
            status: None,
            next_id: 1,
            persist: false,
            window: None,
            image_cache: None,
            thumbs: HashMap::new(),
        }
    }

    pub fn load_persisted() -> Self {
        let mut s = Self::new_in_memory();
        s.persist = true;
        if let Some((settings, mut items)) = storage::load() {
            s.settings = settings;
            let mut max_id = 0u64;
            for item in &mut items {
                max_id = max_id.max(item.id);
                if let ItemKind::File { path, size, is_dir, exists } = &mut item.kind {
                    let (sz, dir, ex) = storage::inspect_path(path);
                    *size = sz;
                    *is_dir = dir;
                    *exists = ex;
                }
            }
            s.items = items;
            s.next_id = max_id + 1;
        }
        s
    }

    pub fn init_image_cache(&mut self, waker: Waker) {
        if self.image_cache.is_none() {
            self.image_cache = Some(ImageCache::new(waker));
        }
        self.warm_thumbnails();
    }

    pub fn warm_thumbnails(&mut self) {
        let Some(cache) = &self.image_cache else { return };
        for item in &self.items {
            match &item.kind {
                ItemKind::File { path, exists: true, .. } if Category::is_image_path(path) => {
                    self.thumbs
                        .entry(path.clone())
                        .or_insert_with(|| cache.file(path, 96.0, 2.0));
                }
                ItemKind::Stack { paths, .. } => {
                    if let Some(first) = paths.iter().find(|p| Category::is_image_path(p) && p.exists()) {
                        self.thumbs
                            .entry(first.clone())
                            .or_insert_with(|| cache.file(first, 96.0, 2.0));
                    }
                }
                _ => {}
            }
        }
    }

    pub fn thumbnail_for(&self, path: &Path) -> Option<&Image> {
        self.thumbs.get(path).filter(|img| img.size().is_some())
    }

    pub fn save_if_enabled(&self) {
        if self.persist {
            storage::save(&self.settings, &self.items);
        }
    }

    fn push_undo(&mut self) {
        self.undo_stack.push(self.items.clone());
        if self.undo_stack.len() > MAX_UNDO {
            self.undo_stack.remove(0);
        }
    }

    pub fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn sort_pinned_first(&mut self) {
        self.items.sort_by_key(|item| !item.pinned);
    }

    pub fn add_files(&mut self, paths: &[PathBuf]) {
        if paths.is_empty() {
            return;
        }
        self.push_undo();
        if self.settings.auto_stack_drops && paths.len() >= 2 {
            let mut total_size = 0u64;
            for p in paths {
                if let (Some(sz), _, true) = storage::inspect_path(p) {
                    total_size = total_size.saturating_add(sz);
                }
            }
            let first_name = storage::file_name(&paths[0]);
            let title = format!("{first_name} + {}", paths.len() - 1);
            let id = self.alloc_id();
            self.items.insert(
                0,
                ShelfItem {
                    id,
                    pinned: false,
                    kind: ItemKind::Stack {
                        title,
                        paths: paths.to_vec(),
                        total_size,
                        expanded: false,
                    },
                },
            );
            self.sort_pinned_first();
            self.status = Some(format!("Stacked {} files", paths.len()));
        } else {
            let mut added = 0usize;
            for path in paths {
                let already = self.items.iter().any(|i| {
                    matches!(&i.kind, ItemKind::File { path: p, .. } if p == path)
                });
                if already {
                    continue;
                }
                let (size, is_dir, exists) = storage::inspect_path(path);
                let id = self.alloc_id();
                self.items.insert(
                    0,
                    ShelfItem {
                        id,
                        pinned: false,
                        kind: ItemKind::File {
                            path: path.clone(),
                            size,
                            is_dir,
                            exists,
                        },
                    },
                );
                added += 1;
            }
            self.sort_pinned_first();
            if added == 1 {
                self.status = Some(format!("Added {}", storage::file_name(&paths[0])));
            } else if added > 1 {
                self.status = Some(format!("Added {added} files"));
            } else {
                self.status = Some("Already on shelf".into());
            }
        }
        self.warm_thumbnails();
        self.save_if_enabled();
    }

    pub fn add_text(&mut self, text: String) {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            self.status = Some("Clipboard has no text".into());
            return;
        }
        self.push_undo();
        let id = self.alloc_id();
        self.items.insert(
            0,
            ShelfItem {
                id,
                pinned: false,
                kind: ItemKind::Text { content: text },
            },
        );
        self.sort_pinned_first();
        self.status = Some("Saved snippet".into());
        self.save_if_enabled();
    }

    pub fn remove_item(&mut self, id: u64) {
        if let Some(pos) = self.items.iter().position(|i| i.id == id) {
            self.push_undo();
            let removed = self.items.remove(pos);
            self.selected.retain(|&s| s != id);
            self.status = Some(format!("Removed {}", removed.title()));
            self.save_if_enabled();
        }
    }

    pub fn remove_selected(&mut self) {
        if self.selected.is_empty() {
            return;
        }
        self.push_undo();
        let count = self.selected.len();
        let ids = std::mem::take(&mut self.selected);
        self.items.retain(|i| !ids.contains(&i.id));
        self.status = Some(format!("Removed {count} items"));
        self.save_if_enabled();
    }

    pub fn toggle_pin(&mut self, id: u64) {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            item.pinned = !item.pinned;
            let label = if item.pinned { "Pinned" } else { "Unpinned" };
            let title = item.title();
            self.sort_pinned_first();
            self.status = Some(format!("{label} {title}"));
            self.save_if_enabled();
        }
    }

    pub fn toggle_pin_selected(&mut self) {
        if self.selected.is_empty() {
            return;
        }
        let all_pinned = self
            .items
            .iter()
            .filter(|i| self.selected.contains(&i.id))
            .all(|i| i.pinned);
        for item in &mut self.items {
            if self.selected.contains(&item.id) {
                item.pinned = !all_pinned;
            }
        }
        self.sort_pinned_first();
        self.status = Some(if all_pinned { "Unpinned selected".into() } else { "Pinned selected".into() });
        self.save_if_enabled();
    }

    pub fn toggle_stack_expand(&mut self, id: u64) {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id)
            && let ItemKind::Stack { expanded, .. } = &mut item.kind
        {
            *expanded = !*expanded;
        }
    }

    pub fn split_stack(&mut self, id: u64) {
        let Some(pos) = self.items.iter().position(|i| i.id == id) else { return };
        let ItemKind::Stack { paths, .. } = &self.items[pos].kind else { return };
        let paths = paths.clone();
        let pinned = self.items[pos].pinned;
        self.push_undo();
        self.items.remove(pos);
        self.selected.retain(|&s| s != id);
        for (offset, path) in paths.iter().enumerate() {
            let (size, is_dir, exists) = storage::inspect_path(path);
            let new_id = self.alloc_id();
            self.items.insert(
                pos + offset,
                ShelfItem {
                    id: new_id,
                    pinned,
                    kind: ItemKind::File {
                        path: path.clone(),
                        size,
                        is_dir,
                        exists,
                    },
                },
            );
        }
        self.warm_thumbnails();
        self.status = Some(format!("Split into {} items", paths.len()));
        self.save_if_enabled();
    }

    pub fn combine_selected_into_stack(&mut self) {
        let mut paths = Vec::new();
        let mut to_remove = Vec::new();
        for item in &self.items {
            if !self.selected.contains(&item.id) {
                continue;
            }
            match &item.kind {
                ItemKind::File { path, .. } => {
                    paths.push(path.clone());
                    to_remove.push(item.id);
                }
                ItemKind::Stack { paths: sp, .. } => {
                    paths.extend(sp.iter().cloned());
                    to_remove.push(item.id);
                }
                ItemKind::Text { .. } => {}
            }
        }
        if paths.len() < 2 {
            return;
        }
        self.push_undo();
        self.items.retain(|i| !to_remove.contains(&i.id));
        self.selected.clear();
        let mut total_size = 0u64;
        for p in &paths {
            if let (Some(sz), _, true) = storage::inspect_path(p) {
                total_size = total_size.saturating_add(sz);
            }
        }
        let title = format!("{} + {}", storage::file_name(&paths[0]), paths.len() - 1);
        let id = self.alloc_id();
        self.items.insert(
            0,
            ShelfItem {
                id,
                pinned: false,
                kind: ItemKind::Stack {
                    title,
                    paths,
                    total_size,
                    expanded: false,
                },
            },
        );
        self.sort_pinned_first();
        self.status = Some("Combined into stack".into());
        self.save_if_enabled();
    }

    pub fn toggle_select(&mut self, id: u64) {
        if let Some(pos) = self.selected.iter().position(|&s| s == id) {
            self.selected.remove(pos);
        } else {
            self.selected.push(id);
        }
    }

    pub fn select_all_visible(&mut self) {
        let visible: Vec<u64> = self.visible_items().iter().map(|i| i.id).collect();
        if !visible.is_empty() && visible.iter().all(|id| self.selected.contains(id)) {
            self.selected.clear();
        } else {
            self.selected = visible;
        }
    }

    pub fn clear_unlocked(&mut self) {
        let before = self.items.len();
        let unlocked = self.items.iter().filter(|i| !i.pinned).count();
        if unlocked == 0 {
            self.status = Some("No unlocked items".into());
            return;
        }
        self.push_undo();
        self.items.retain(|i| i.pinned);
        self.selected.retain(|id| self.items.iter().any(|i| i.id == *id));
        let cleared = before - self.items.len();
        self.status = Some(format!("Cleared {cleared} items"));
        self.save_if_enabled();
    }

    pub fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.items = prev;
            self.selected.clear();
            self.status = Some("Restored".into());
            self.save_if_enabled();
        }
    }

    pub fn toggle_always_on_top(&mut self) {
        self.settings.always_on_top = !self.settings.always_on_top;
        if let Some(win) = &self.window {
            win.set_always_on_top(self.settings.always_on_top);
        }
        self.status = Some(if self.settings.always_on_top {
            "Pinned above windows".into()
        } else {
            "Floating normally".into()
        });
        self.save_if_enabled();
    }

    pub fn toggle_grid_view(&mut self) {
        self.settings.grid_view = !self.settings.grid_view;
        self.save_if_enabled();
    }

    pub fn build_drag_item(&self, id: u64, bg: Color) -> Option<DragItem> {
        let ids: Vec<u64> = if self.selected.len() > 1 && self.selected.contains(&id) {
            self.selected.clone()
        } else {
            vec![id]
        };

        let mut item = DragItem::new().allow_move().opaque(bg);
        let mut text_parts = Vec::new();
        let mut has_any = false;

        for target_id in ids {
            let Some(entry) = self.items.iter().find(|i| i.id == target_id) else { continue };
            match &entry.kind {
                ItemKind::File { path, .. } => {
                    item = item.file(path);
                    has_any = true;
                }
                ItemKind::Stack { paths, .. } => {
                    for p in paths {
                        item = item.file(p);
                        has_any = true;
                    }
                }
                ItemKind::Text { content } => {
                    text_parts.push(content.as_str());
                    has_any = true;
                }
            }
        }

        if !text_parts.is_empty() {
            item = item.text(text_parts.join("\n"));
        }
        has_any.then_some(item)
    }

    pub fn finish_drag(&mut self, id: u64, outcome: DragOutcome) {
        self.dragging_id = None;
        let delivered = matches!(
            outcome,
            DragOutcome::Copied | DragOutcome::Moved | DragOutcome::Linked
        );
        if !delivered {
            return;
        }
        if !self.settings.auto_remove_on_drag {
            self.status = Some("Dragged out".into());
            return;
        }
        let ids: Vec<u64> = if self.selected.len() > 1 && self.selected.contains(&id) {
            self.selected.clone()
        } else {
            vec![id]
        };
        let removable: Vec<u64> = ids
            .into_iter()
            .filter(|rid| self.items.iter().any(|i| i.id == *rid && !i.pinned))
            .collect();
        if !removable.is_empty() {
            self.push_undo();
            let count = removable.len();
            self.items.retain(|i| !removable.contains(&i.id));
            self.selected.retain(|s| !removable.contains(s));
            self.status = Some(if count == 1 {
                "Delivered & cleared".into()
            } else {
                format!("Delivered {count} items")
            });
            self.save_if_enabled();
        }
    }

    pub fn visible_items(&self) -> Vec<&ShelfItem> {
        let query = self.search.text.trim();
        self.items
            .iter()
            .filter(|item| item.matches_filter(self.filter) && item.matches_query(query))
            .collect()
    }

    pub fn populate_demo_scene(&mut self) {
        self.items.clear();
        self.next_id = 1;
        let entries = vec![
            (
                true,
                ItemKind::File {
                    path: PathBuf::from("Design/AppIcon-Final.png"),
                    size: Some(2_480_120),
                    is_dir: false,
                    exists: true,
                },
            ),
            (
                false,
                ItemKind::Stack {
                    title: "Q4-Deck.pdf + 3".into(),
                    paths: vec![
                        PathBuf::from("Docs/Q4-Deck.pdf"),
                        PathBuf::from("Docs/Budget-2026.xlsx"),
                        PathBuf::from("Docs/Notes.md"),
                        PathBuf::from("Docs/Roadmap.png"),
                    ],
                    total_size: 14_820_000,
                    expanded: false,
                },
            ),
            (
                true,
                ItemKind::Text {
                    content: "https://github.com/anomalyco/rune".into(),
                },
            ),
            (
                false,
                ItemKind::File {
                    path: PathBuf::from("src/main.rs"),
                    size: Some(18_432),
                    is_dir: false,
                    exists: true,
                },
            ),
            (
                false,
                ItemKind::File {
                    path: PathBuf::from("Releases/shelf-v0.2.0.zip"),
                    size: Some(4_910_000),
                    is_dir: false,
                    exists: true,
                },
            ),
            (
                false,
                ItemKind::Text {
                    content: "cargo build --release --locked".into(),
                },
            ),
        ];
        for (pinned, kind) in entries {
            let id = self.alloc_id();
            self.items.push(ShelfItem { id, pinned, kind });
        }
    }
}
