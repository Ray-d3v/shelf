#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod icons;
mod model;
mod storage;
mod ui;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use rune::{
    App, AppHandle, AppSpec, Key, KeyEvent, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec, Tx,
    WindowOptions,
};

use model::{State, ThemeMode};

fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    match ev.key {
        Key::Command('v') => {
            ui::paste_clipboard_to_shelf(tx);
            true
        }
        Key::Command('f') => {
            s.search_open = true;
            s.search.focused = true;
            true
        }
        Key::Command('z') => {
            s.undo();
            true
        }
        Key::Command('a') => {
            s.select_all_visible();
            true
        }
        Key::Command('w') => {
            tx.close_window();
            true
        }
        Key::Command('q') => {
            tx.quit();
            true
        }
        Key::Escape => {
            if s.search_open {
                s.search_open = false;
                s.search.focused = false;
                s.search.clear();
                true
            } else if s.settings_open {
                s.settings_open = false;
                true
            } else if !s.selected.is_empty() {
                s.selected.clear();
                true
            } else {
                false
            }
        }
        Key::Backspace | Key::Delete if !s.selected.is_empty() => {
            s.remove_selected();
            true
        }
        _ => false,
    }
}

fn is_headless() -> bool {
    std::env::args().any(|a| {
        matches!(
            a.as_str(),
            "--snap"
                | "--tree"
                | "--script"
                | "--list-scenes"
                | "--list-windows"
                | "--trace"
                | "--strip"
                | "--video"
                | "--html"
                | "--desktop"
        )
    })
}

fn toggle_window(handle: &AppHandle<State>) {
    if handle.is_visible() {
        handle.hide();
    } else {
        handle.open();
        handle.focus();
    }
}

/// Crisp 44×44 (2× for 22pt) rounded shelf tray glyph.
fn tray_icon() -> TrayIcon {
    const SIZE: u32 = 44;
    let mut pixels = vec![0u8; (SIZE * SIZE * 4) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let fx = x as f32;
            let fy = y as f32;
            // Rounded outer frame [6..38, 8..36] with 2.5px stroke + shelf bar at y=25..28
            let in_outer = (6.0..=38.0).contains(&fx) && (8.0..=36.0).contains(&fy);
            let in_inner = (9.0..=35.0).contains(&fx) && (11.0..=33.0).contains(&fy);
            let corner_cut = (fx < 9.0 && fy < 11.0)
                || (fx > 35.0 && fy < 11.0)
                || (fx < 9.0 && fy > 33.0)
                || (fx > 35.0 && fy > 33.0);
            let on_frame = in_outer && !in_inner && !corner_cut;
            let on_shelf = (9.0..=35.0).contains(&fx) && (24.0..=26.5).contains(&fy);
            let on_handle = (17.0..=27.0).contains(&fx) && (29.5..=31.5).contains(&fy);
            let alpha = if on_frame || on_shelf || on_handle { 240u8 } else { 0u8 };
            let idx = ((y * SIZE + x) * 4) as usize;
            pixels[idx..idx + 4].copy_from_slice(&[240, 244, 250, alpha]);
        }
    }
    TrayIcon::rgba(SIZE, SIZE, pixels).template(true)
}

fn tray_menu() -> Vec<TrayItem> {
    vec![
        TrayItem::action("toggle", "Show / Hide Shelf"),
        TrayItem::action("paste", "Paste Clipboard to Shelf"),
        TrayItem::action("top", "Toggle Always on Top"),
        TrayItem::action("clear", "Clear Unlocked Items"),
        TrayItem::Separator,
        TrayItem::action("quit", "Quit Shelf"),
    ]
}

fn init_state() -> State {
    if is_headless() {
        State::new_in_memory()
    } else {
        State::load_persisted()
    }
}

fn main() {
    #[cfg(target_os = "macos")]
    rune::prewarm_gpu();

    let headless = is_headless();
    let spec = AppSpec::<State> {
        setup: Some(|s, waker| s.init_image_cache(waker)),
        on_key: Some(on_key),
        scenes: &[
            ("empty", |s| {
                s.persist = false;
                s.items.clear();
            }),
            ("populated", |s| {
                s.persist = false;
                s.settings.theme = ThemeMode::Dark;
                s.populate_demo_scene();
            }),
            ("grid", |s| {
                s.persist = false;
                s.settings.theme = ThemeMode::Dark;
                s.settings.grid_view = true;
                s.populate_demo_scene();
            }),
            ("light", |s| {
                s.persist = false;
                s.settings.theme = ThemeMode::Light;
                s.populate_demo_scene();
            }),
            ("dragging", |s| {
                s.persist = false;
                s.settings.theme = ThemeMode::Dark;
                s.populate_demo_scene();
                s.drop_over = true;
                s.incoming_paths = vec![
                    PathBuf::from("Deck-v2.pdf"),
                    PathBuf::from("Hero.png"),
                    PathBuf::from("Notes.md"),
                ];
            }),
            ("settings", |s| {
                s.persist = false;
                s.settings.theme = ThemeMode::Dark;
                s.populate_demo_scene();
                s.settings_open = true;
            }),
        ],
        ..AppSpec::new("Shelf", (384.0, 568.0), init_state, ui::view)
    };

    let mut app = App::new(spec)
        .window_options(WindowOptions {
            borderless: true,
            transparent: true,
            always_on_top: true,
            min_size: Some((308.0, 360.0)),
            ..Default::default()
        })
        .keep_running()
        .on_open_files(|s, files, _| s.add_files(files));

    let handle_for_win = app.handle();
    app = app.on_window(move |win| {
        let win = win.clone();
        handle_for_win.update(move |s, _| {
            win.set_always_on_top(s.settings.always_on_top);
            s.window = Some(win);
        });
    });

    if !headless {
        let handle_for_shortcut = app.handle();
        let _ = app.handle().register_shortcut_named(
            "alt+shift+y".parse().expect("valid shortcut"),
            "toggle-shelf",
            "Show or hide Shelf",
            move |_, _| toggle_window(&handle_for_shortcut),
        );
    }

    let tray_slot: Arc<Mutex<Option<Tray>>> = Arc::new(Mutex::new(None));
    if !headless {
        let tray_handle = app.handle();
        let spec = TraySpec::new("dev.rayd3v.shelf", "Shelf", tray_icon())
            .tooltip("Shelf — Floating File & Snippet Holder")
            .menu(tray_menu());
        if let Ok(tray) = Tray::new(spec, move |event| match event {
            TrayEvent::Activate { .. } => toggle_window(&tray_handle),
            TrayEvent::Menu(id) => match id.as_str() {
                "toggle" => toggle_window(&tray_handle),
                "paste" => {
                    tray_handle.open();
                    tray_handle.update(|_, tx| ui::paste_clipboard_to_shelf(tx));
                }
                "top" => tray_handle.update(|s, _| s.toggle_always_on_top()),
                "clear" => tray_handle.update(|s, _| s.clear_unlocked()),
                "quit" => tray_handle.quit(),
                _ => {}
            },
            _ => {}
        }) {
            *tray_slot.lock().unwrap_or_else(|e| e.into_inner()) = Some(tray);
        }
    }

    app.run();
    drop(tray_slot.lock().unwrap_or_else(|e| e.into_inner()).take());
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{ClipboardContent, DragOutcome, Env, Runtime, clipboard};

    fn run() -> Runtime<State> {
        let mut rt = Runtime::new(
            State::new_in_memory(),
            ui::view,
            (340.0, 500.0),
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        rt
    }

    #[test]
    fn dropping_single_and_multiple_files_stacks_and_splits() {
        let mut rt = run();
        assert!(rt.find("empty-state").is_some());

        // Single file drop
        rt.drop_files(vec!["/docs/report.pdf".into()], None);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.items.len(), 1);
        assert!(rt.find("empty-state").is_none());

        // Multi-file drop auto-stacks
        rt.drop_files(vec!["/img/a.png".into(), "/img/b.png".into()], None);
        rt.frame(2.0 / 60.0);
        assert_eq!(rt.state.items.len(), 2);
        let stack_id = rt.state.items[0].id;
        assert!(matches!(rt.state.items[0].kind, model::ItemKind::Stack { .. }));

        // Split stack into 2 individual items
        rt.update(|s, _| s.split_stack(stack_id));
        rt.frame(3.0 / 60.0);
        assert_eq!(rt.state.items.len(), 3);
    }

    #[test]
    fn pin_protects_items_from_clear_and_drag_auto_remove() {
        let mut rt = run();
        rt.drop_files(vec!["/a/keep.png".into()], None);
        rt.drop_files(vec!["/a/temp.txt".into()], None);
        rt.frame(1.0 / 60.0);
        let keep_id = rt.state.items[1].id;
        let temp_id = rt.state.items[0].id;

        rt.update(|s, _| s.toggle_pin(keep_id));
        rt.frame(2.0 / 60.0);

        // Dragging out temp removes it; dragging out pinned keep keeps it.
        rt.update(|s, _| s.finish_drag(temp_id, DragOutcome::Copied));
        assert_eq!(rt.state.items.len(), 1);
        rt.update(|s, _| s.finish_drag(keep_id, DragOutcome::Copied));
        assert_eq!(rt.state.items.len(), 1);

        // Undo brings temp back
        rt.update(|s, _| s.undo());
        assert_eq!(rt.state.items.len(), 2);

        // Clear unlocked keeps pinned item
        rt.update(|s, _| s.clear_unlocked());
        assert_eq!(rt.state.items.len(), 1);
        assert_eq!(rt.state.items[0].id, keep_id);
    }

    #[test]
    fn paste_clipboard_creates_snippet_and_filters_work() {
        let board = clipboard::memory();
        board.set_content(ClipboardContent::new("https://github.com/anomalyco/rune"));
        let mut rt = run();
        rt.use_clipboard(&board);
        rt.frame(0.0);

        let (px, py) = rt.find("btn-paste").expect("paste button");
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        rt.frame(1.0 / 60.0);
        rt.frame(2.0 / 60.0);
        assert_eq!(rt.state.items.len(), 1);
        assert!(matches!(rt.state.items[0].kind, model::ItemKind::Text { .. }));

        // Filter to Files hides the snippet
        rt.update(|s, _| s.filter = model::Filter::Files);
        rt.frame(3.0 / 60.0);
        assert!(rt.find("empty-state").is_some());
    }
}
