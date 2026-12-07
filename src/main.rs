#![deny(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod drag_watch;
mod icons;
mod model;
mod storage;
mod ui;
mod updater;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rune::{
    Align, App, AppHandle, AppSpec, DisplayTarget, Key, KeyEvent, OverlayPlacement, ScreenEdge,
    Tray, TrayEvent, TrayIcon, TrayItem, TraySpec, Tx, WindowOptions, WindowsWindowOptions,
};

use model::{State, Tab, ThemeMode};
use updater::{ReleaseInfo, UpdateStatus};

fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    match ev.key {
        Key::Command('v') => {
            ui::paste_clipboard_to_shelf(tx);
            true
        }
        Key::Command('z') => {
            s.undo();
            true
        }
        Key::Command('a') => {
            s.select_all();
            true
        }
        Key::Command('t') => {
            s.cycle_theme();
            true
        }
        Key::Command('q') => {
            tx.quit();
            true
        }
        Key::Tab => {
            s.tab = match s.tab {
                Tab::Shelf => Tab::Clipboard,
                Tab::Clipboard => Tab::Shelf,
            };
            s.preview_id = None;
            true
        }
        Key::Text(ref t) if t == " " => {
            if s.tab == Tab::Shelf {
                s.toggle_space_preview();
                true
            } else {
                false
            }
        }
        Key::Escape => {
            if s.preview_id.is_some() {
                s.preview_id = None;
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
        handle.show();
    }
}

/// Minimal 44×44 (2×) rounded shelf glyph for the system tray.
fn tray_icon() -> TrayIcon {
    const SIZE: u32 = 44;
    let mut pixels = vec![0u8; (SIZE * SIZE * 4) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let fx = x as f32;
            let fy = y as f32;
            let in_outer = (6.0..=38.0).contains(&fx) && (8.0..=36.0).contains(&fy);
            let in_inner = (9.0..=35.0).contains(&fx) && (11.0..=33.0).contains(&fy);
            let corner_cut = (fx < 9.0 && fy < 11.0)
                || (fx > 35.0 && fy < 11.0)
                || (fx < 9.0 && fy > 33.0)
                || (fx > 35.0 && fy > 33.0);
            let on_frame = in_outer && !in_inner && !corner_cut;
            let on_shelf = (9.0..=35.0).contains(&fx) && (24.0..=26.5).contains(&fy);
            let alpha = if on_frame || on_shelf { 235u8 } else { 0u8 };
            let idx = ((y * SIZE + x) * 4) as usize;
            pixels[idx..idx + 4].copy_from_slice(&[236, 236, 238, alpha]);
        }
    }
    TrayIcon::rgba(SIZE, SIZE, pixels).template(true)
}

fn tray_menu() -> Vec<TrayItem> {
    vec![
        TrayItem::action("paste", "Paste Clipboard"),
        TrayItem::action("theme", "Switch Theme"),
        TrayItem::action("clear", "Clear Unlocked"),
        TrayItem::Separator,
        TrayItem::action("update", "Check for Updates"),
        TrayItem::action("quit", "Quit"),
    ]
}

fn trigger_update_check(handle: AppHandle<State>, apply_if_found: bool) {
    if apply_if_found && !handle.is_visible() {
        handle.place(
            DisplayTarget::UnderPointer,
            OverlayPlacement::Edge {
                edge: ScreenEdge::Right,
                margin: 8.0,
                align: Align::Center,
                inset: 0.0,
            },
        );
        handle.show();
    }
    handle.update(|s, _| {
        if !s.update.is_busy() {
            s.update = UpdateStatus::Checking;
        }
    });
    std::thread::spawn(move || match updater::check_latest() {
        Ok(Some(info)) => {
            if apply_if_found {
                updater::spawn_download_and_apply(handle, info);
            } else {
                handle.update(move |s, _| {
                    if !s.update.is_downloading() {
                        s.update = UpdateStatus::Available(info);
                    }
                });
            }
        }
        Ok(None) => {
            if apply_if_found {
                handle.update(|s, _| {
                    if !s.update.is_downloading() {
                        s.update = UpdateStatus::UpToDate;
                    }
                });
                std::thread::sleep(Duration::from_millis(2200));
                handle.update(|s, _| {
                    if matches!(s.update, UpdateStatus::UpToDate) {
                        s.update = UpdateStatus::Idle;
                        s.auto_hide_if_empty();
                    }
                });
            } else {
                handle.update(|s, _| {
                    if !s.update.is_downloading() {
                        s.update = UpdateStatus::Idle;
                    }
                });
            }
        }
        Err(_) => {
            handle.update(|s, _| {
                if matches!(s.update, UpdateStatus::Checking) {
                    s.update = UpdateStatus::Failed;
                }
            });
            if apply_if_found {
                std::thread::sleep(Duration::from_secs(3));
                handle.update(|s, _| {
                    if matches!(s.update, UpdateStatus::Failed) {
                        s.update = UpdateStatus::Idle;
                        s.auto_hide_if_empty();
                    }
                });
            }
        }
    });
}

fn spawn_background_update_loop(handle: AppHandle<State>) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        loop {
            if let Ok(Some(info)) = updater::check_latest() {
                handle.update(move |s, _| {
                    if !s.update.is_downloading() {
                        s.update = UpdateStatus::Available(info);
                    }
                });
            }
            std::thread::sleep(Duration::from_secs(6 * 60 * 60));
        }
    });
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
    if !headless {
        updater::cleanup_old_binary();
    }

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
                    PathBuf::from("Q4-Deck.pdf"),
                    PathBuf::from("Budget-2026.xlsx"),
                    PathBuf::from("Notes.md"),
                ];
            }),
            ("clipboard", |s| {
                s.persist = false;
                s.settings.theme = ThemeMode::Dark;
                s.populate_demo_scene();
                s.tab = Tab::Clipboard;
            }),
            ("update", |s| {
                s.persist = false;
                s.settings.theme = ThemeMode::Dark;
                s.populate_demo_scene();
                s.update = UpdateStatus::Available(ReleaseInfo {
                    version: "v1.2.0".into(),
                    download_url: "https://github.com/Ray-d3v/shelf/releases/latest/download/shelf-portable-win64.exe".into(),
                    html_url: "https://github.com/Ray-d3v/shelf/releases/latest".into(),
                });
            }),
        ],
        ..AppSpec::new("Shelf", (264.0, 420.0), init_state, ui::view)
    };

    let mut app = App::new(spec)
        .window_options(WindowOptions {
            borderless: true,
            transparent: true,
            always_on_top: true,
            visible: false,
            min_size: Some((244.0, 260.0)),
            ..Default::default()
        })
        .windows_window(
            WindowsWindowOptions::default()
                .no_activate(true)
                .tool_window(true),
        )
        .keep_running()
        .on_open_files(|s, files, _| s.add_files(files));

    let handle_for_win = app.handle();
    app = app.on_window(move |win| {
        let win = win.clone();
        let state_handle = handle_for_win.clone();
        let show_handle = handle_for_win.clone();
        handle_for_win.update(move |s, _| {
            win.set_always_on_top(true);
            s.window = Some(win);
            s.app_handle = Some(state_handle);
            if !s.items.is_empty() || s.settings.keep_open {
                show_handle.show();
            }
        });
    });

    if !headless {
        drag_watch::spawn(app.handle());
        spawn_background_update_loop(app.handle());
    }

    let tray_slot: Arc<Mutex<Option<Tray>>> = Arc::new(Mutex::new(None));
    if !headless {
        let tray_handle = app.handle();
        let spec = TraySpec::new("dev.rayd3v.shelf", "Shelf", tray_icon())
            .tooltip("Shelf")
            .menu(tray_menu());
        if let Ok(tray) = Tray::new(spec, move |event| match event {
            TrayEvent::Activate { .. } => toggle_window(&tray_handle),
            TrayEvent::Menu(id) => match id.as_str() {
                "paste" => {
                    tray_handle.show();
                    tray_handle.update(|_, tx| ui::paste_clipboard_to_shelf(tx));
                }
                "theme" => tray_handle.update(|s, _| s.cycle_theme()),
                "clear" => tray_handle.update(|s, _| s.clear_unlocked()),
                "update" => trigger_update_check(tray_handle.clone(), true),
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
            (264.0, 420.0),
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        rt
    }

    #[test]
    fn dropping_files_stacks_and_splits() {
        let mut rt = run();
        assert!(rt.find("empty-state").is_some());

        rt.drop_files(vec!["/docs/report.pdf".into()], None);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.items.len(), 1);
        assert!(rt.find("empty-state").is_none());

        rt.drop_files(vec!["/img/a.png".into(), "/img/b.png".into()], None);
        rt.frame(2.0 / 60.0);
        assert_eq!(rt.state.items.len(), 2);
        let stack_id = rt.state.items[0].id;
        assert!(matches!(rt.state.items[0].kind, model::ItemKind::Stack { .. }));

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

        rt.update(|s, _| s.finish_drag(temp_id, DragOutcome::Copied));
        assert_eq!(rt.state.items.len(), 1);
        rt.update(|s, _| s.finish_drag(keep_id, DragOutcome::Copied));
        assert_eq!(rt.state.items.len(), 1);

        rt.update(|s, _| s.undo());
        assert_eq!(rt.state.items.len(), 2);

        rt.update(|s, _| s.clear_unlocked());
        assert_eq!(rt.state.items.len(), 1);
        assert_eq!(rt.state.items[0].id, keep_id);
    }

    #[test]
    fn paste_records_clipboard_history_and_tabs_switch() {
        let board = clipboard::memory();
        board.set_content(ClipboardContent::new("https://github.com/anomalyco/rune"));
        let mut rt = run();
        rt.use_clipboard(&board);
        rt.frame(0.0);

        rt.update(|_, tx| ui::paste_clipboard_to_shelf(tx));
        rt.frame(1.0 / 60.0);
        rt.frame(2.0 / 60.0);
        assert_eq!(rt.state.items.len(), 1);
        assert_eq!(rt.state.clipboard.len(), 1);

        let (cx, cy) = rt.find("tab-clipboard").expect("clipboard tab");
        rt.pointer_down(cx, cy);
        rt.pointer_up(cx, cy);
        rt.frame(3.0 / 60.0);
        assert_eq!(rt.state.tab, Tab::Clipboard);
        assert!(rt.find("clipboard-list").is_some());
    }

    #[test]
    fn update_icon_only_appears_when_release_is_available() {
        let mut rt = run();
        assert!(rt.find("btn-hide").is_none());
        assert!(rt.find("btn-update").is_none());
        assert!(rt.find("update-strip").is_none());

        let info = ReleaseInfo {
            version: "v1.3.0".into(),
            download_url: "https://example.com/shelf-portable-win64.exe".into(),
            html_url: "https://github.com/Ray-d3v/shelf/releases/tag/v1.3.0".into(),
        };
        rt.update({
            let info = info.clone();
            move |s, _| s.update = UpdateStatus::Available(info)
        });
        rt.frame(1.0 / 60.0);
        assert!(rt.find("btn-update").is_some());
        assert!(rt.find("update-strip").is_none());

        rt.update(move |s, _| {
            s.update = UpdateStatus::Downloading {
                info,
                progress: Some(0.64),
            };
        });
        rt.frame(2.0 / 60.0);
        assert!(rt.find("update-strip").is_some());
        assert!(!rt.state.should_auto_hide());
    }
}
