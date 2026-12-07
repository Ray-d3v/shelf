use std::collections::HashMap;
use std::path::{Path, PathBuf};

use rune::{AppHandle, Color, DragItem, DragOutcome, Image, ImageCache, Waker, WindowHandle};
use serde::{Deserialize, Serialize};

use crate::storage;
use crate::updater::UpdateStatus;

const MAX_UNDO: usize = 20;
const MAX_CLIPBOARD: usize = 30;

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

    pub fn is_dark(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Dark => true,
            Self::Light => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Shelf,
    Clipboard,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub always_on_top: bool,
    pub auto_remove_on_drag: bool,
    pub auto_stack_drops: bool,
    #[serde(default)]
    pub keep_open: bool,
    pub theme: ThemeMode,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            always_on_top: true,
            auto_remove_on_drag: true,
            auto_stack_drops: true,
            keep_open: false,
            theme: ThemeMode::System,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClipboardEntry {
    pub id: u64,
    pub content: String,
    pub is_url: bool,
}

impl ClipboardEntry {
    pub fn display_label(&self) -> String {
        let first = self
            .content
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or(&self.content)
            .trim();
        let clean = first
            .strip_prefix("https://")
            .or_else(|| first.strip_prefix("http://"))
            .unwrap_or(first);
        let clean = clean.strip_prefix("github.com/").unwrap_or(clean);
        let mut chars = clean.chars();
        let out: String = chars.by_ref().take(36).collect();
        if chars.next().is_some() {
            format!("{out}…")
        } else {
            out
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
    pub fn is_image_path(path: &Path) -> bool {
        matches!(
            path.extension()
                .and_then(|e| e.to_str())
                .map(str::to_ascii_lowercase)
                .as_deref(),
            Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico" | "avif" | "heic")
        )
    }

    pub fn is_image(&self) -> bool {
        matches!(&self.kind, ItemKind::File { path, is_dir: false, .. } if Self::is_image_path(path))
    }

    pub fn is_url(&self) -> bool {
        matches!(&self.kind, ItemKind::Text { content } if {
            let t = content.trim();
            t.starts_with("http://") || t.starts_with("https://")
        })
    }

    pub fn title(&self) -> String {
        match &self.kind {
            ItemKind::File { path, .. } => storage::file_name(path),
            ItemKind::Stack { title, .. } => title.clone(),
            ItemKind::Text { content } => {
                let first = content.lines().find(|l| !l.trim().is_empty()).unwrap_or(content).trim();
                let clean = first
                    .strip_prefix("https://")
                    .or_else(|| first.strip_prefix("http://"))
                    .unwrap_or(first);
                let clean = clean.strip_prefix("github.com/").unwrap_or(clean);
                let mut chars = clean.chars();
                let preview: String = chars.by_ref().take(34).collect();
                if chars.next().is_some() {
                    format!("{preview}…")
                } else {
                    preview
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
}

pub struct State {
    pub items: Vec<ShelfItem>,
    pub clipboard: Vec<ClipboardEntry>,
    pub undo_stack: Vec<Vec<ShelfItem>>,
    pub selected: Vec<u64>,
    pub preview_id: Option<u64>,
    pub tab: Tab,
    pub dragging_id: Option<u64>,
    pub drop_over: bool,
    pub incoming_paths: Vec<PathBuf>,
    pub settings: Settings,
    pub next_id: u64,
    pub persist: bool,
    pub window: Option<WindowHandle>,
    pub app_handle: Option<AppHandle<State>>,
    pub update: UpdateStatus,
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
            clipboard: Vec::new(),
            undo_stack: Vec::new(),
            selected: Vec::new(),
            preview_id: None,
            tab: Tab::Shelf,
            dragging_id: None,
            drop_over: false,
            incoming_paths: Vec::new(),
            settings: Settings::default(),
            next_id: 1,
            persist: false,
            window: None,
            app_handle: None,
            update: UpdateStatus::Idle,
            image_cache: None,
            thumbs: HashMap::new(),
        }
    }

    pub fn load_persisted() -> Self {
        let mut s = Self::new_in_memory();
        s.persist = true;
        if let Some((settings, mut items, clipboard)) = storage::load() {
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
            for c in &clipboard {
                max_id = max_id.max(c.id);
            }
            s.items = items;
            s.clipboard = clipboard;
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
            if let ItemKind::File { path, exists: true, is_dir: false, .. } = &item.kind
                && ShelfItem::is_image_path(path)
            {
                self.thumbs
                    .entry(path.clone())
                    .or_insert_with(|| cache.file(path, 240.0, 2.0));
            }
        }
    }

    pub fn thumbnail_for(&self, path: &Path) -> Option<&Image> {
        self.thumbs.get(path).filter(|img| img.size().is_some())
    }

    pub fn save_if_enabled(&self) {
        if self.persist {
            storage::save(&self.settings, &self.items, &self.clipboard);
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
        self.tab = Tab::Shelf;
        self.push_undo();
        if self.settings.auto_stack_drops && paths.len() >= 2 {
            let title = storage::file_name(&paths[0]);
            let id = self.alloc_id();
            self.items.insert(
                0,
                ShelfItem {
                    id,
                    pinned: false,
                    kind: ItemKind::Stack {
                        title,
                        paths: paths.to_vec(),
                        expanded: false,
                    },
                },
            );
            self.sort_pinned_first();
        } else {
            for path in paths {
                let already = self
                    .items
                    .iter()
                    .any(|i| matches!(&i.kind, ItemKind::File { path: p, .. } if p == path));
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
            }
            self.sort_pinned_first();
        }
        self.warm_thumbnails();
        self.save_if_enabled();
    }

    pub fn record_clipboard(&mut self, text: String) {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return;
        }
        let is_url = trimmed.starts_with("http://") || trimmed.starts_with("https://");
        self.clipboard.retain(|c| c.content != text);
        let id = self.alloc_id();
        self.clipboard.insert(
            0,
            ClipboardEntry {
                id,
                content: text,
                is_url,
            },
        );
        self.clipboard.truncate(MAX_CLIPBOARD);
        self.save_if_enabled();
    }

    pub fn add_text(&mut self, text: String) {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return;
        }
        self.record_clipboard(text.clone());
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
        self.save_if_enabled();
    }

    pub fn remove_item(&mut self, id: u64) {
        if let Some(pos) = self.items.iter().position(|i| i.id == id) {
            self.push_undo();
            self.items.remove(pos);
            self.selected.retain(|&s| s != id);
            if self.preview_id == Some(id) {
                self.preview_id = None;
            }
            self.save_if_enabled();
            self.auto_hide_if_empty();
        }
    }

    pub fn remove_selected(&mut self) {
        if self.selected.is_empty() {
            return;
        }
        self.push_undo();
        let ids = std::mem::take(&mut self.selected);
        self.items.retain(|i| !ids.contains(&i.id));
        if self.preview_id.is_some_and(|p| ids.contains(&p)) {
            self.preview_id = None;
        }
        self.save_if_enabled();
        self.auto_hide_if_empty();
    }

    pub fn toggle_pin(&mut self, id: u64) {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            item.pinned = !item.pinned;
            self.sort_pinned_first();
            self.save_if_enabled();
        }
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
        self.save_if_enabled();
    }

    pub fn toggle_preview(&mut self, id: u64) {
        if self.preview_id == Some(id) {
            self.preview_id = None;
        } else {
            self.preview_id = Some(id);
        }
    }

    pub fn toggle_space_preview(&mut self) {
        if self.preview_id.is_some() {
            self.preview_id = None;
            return;
        }
        let target = self
            .selected
            .first()
            .copied()
            .or_else(|| self.items.first().map(|i| i.id));
        self.preview_id = target;
    }

    pub fn toggle_select(&mut self, id: u64) {
        if let Some(pos) = self.selected.iter().position(|&s| s == id) {
            self.selected.remove(pos);
        } else {
            self.selected.push(id);
        }
    }

    pub fn select_all(&mut self) {
        if self.selected.len() == self.items.len() {
            self.selected.clear();
        } else {
            self.selected = self.items.iter().map(|i| i.id).collect();
        }
    }

    pub fn clear_unlocked(&mut self) {
        if !self.items.iter().any(|i| !i.pinned) {
            return;
        }
        self.push_undo();
        self.items.retain(|i| i.pinned);
        self.selected.retain(|id| self.items.iter().any(|i| i.id == *id));
        if self.preview_id.is_some_and(|p| !self.items.iter().any(|i| i.id == p)) {
            self.preview_id = None;
        }
        self.save_if_enabled();
        self.auto_hide_if_empty();
    }

    pub fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.items = prev;
            self.selected.clear();
            self.save_if_enabled();
        }
    }

    pub fn should_auto_hide(&self) -> bool {
        self.items.is_empty()
            && !self.drop_over
            && !self.settings.keep_open
            && !self.update.is_banner_visible()
            && self.tab == Tab::Shelf
    }

    pub fn auto_hide_if_empty(&self) {
        if self.should_auto_hide()
            && let Some(handle) = &self.app_handle
        {
            handle.hide();
        }
    }

    pub fn toggle_keep_open(&mut self) {
        self.settings.keep_open = !self.settings.keep_open;
        self.save_if_enabled();
        self.auto_hide_if_empty();
    }

    pub fn cycle_theme(&mut self) {
        self.settings.theme = self.settings.theme.cycle();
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
        if !delivered || !self.settings.auto_remove_on_drag {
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
            self.items.retain(|i| !removable.contains(&i.id));
            self.selected.retain(|s| !removable.contains(s));
            if self.preview_id.is_some_and(|p| removable.contains(&p)) {
                self.preview_id = None;
            }
            self.save_if_enabled();
            self.auto_hide_if_empty();
        }
    }

    pub fn populate_demo_scene(&mut self) {
        self.items.clear();
        self.clipboard.clear();
        self.next_id = 1;
        let entries = vec![
            (
                true,
                ItemKind::File {
                    path: PathBuf::from("Design/studio-render-04.png"),
                    size: Some(2_480_120),
                    is_dir: false,
                    exists: true,
                },
            ),
            (
                false,
                ItemKind::Stack {
                    title: "Q4-Deck.pdf".into(),
                    paths: vec![
                        PathBuf::from("Docs/Q4-Deck.pdf"),
                        PathBuf::from("Docs/Budget-2026.xlsx"),
                        PathBuf::from("Docs/Notes.md"),
                    ],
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
        ];
        for (pinned, kind) in entries {
            let id = self.alloc_id();
            self.items.push(ShelfItem { id, pinned, kind });
        }
        self.record_clipboard("cargo build --release".into());
        self.record_clipboard("https://github.com/Ray-d3v/shelf".into());
    }
}
