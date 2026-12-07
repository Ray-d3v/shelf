use std::path::PathBuf;

use rune::color::hex;
use rune::tok::motion;
use rune::{
    ClipboardContent, Color, Cursor, Cx, DragItem, El, FileDialogOptions, Icon, PointerPress,
    PopupItem, PopupMenu, ScrollSpec, Shadow, SurfaceFit, TextStyle, Tx, col, el, icon, row, text,
};

use crate::icons;
use crate::model::{ClipboardEntry, ItemKind, ShelfItem, State, Tab};
use crate::storage;
use crate::updater::{self, UpdateStatus};

#[derive(Clone, Copy)]
struct Palette {
    panel: Color,
    plate: Color,
    plate_2: Color,
    plate_3: Color,
    hover: Color,
    text: Color,
    text_2: Color,
    icon: Color,
    icon_on: Color,
    shadow_ambient: Color,
    shadow_contact: Color,
}

fn c(code: &str) -> Color {
    hex(code).unwrap_or(Color::BLACK)
}

impl Palette {
    fn for_theme(dark: bool) -> Self {
        if dark {
            Self {
                panel: c("#171719"),
                plate: c("#202023"),
                plate_2: c("#1c1c1f"),
                plate_3: c("#19191c"),
                hover: Color::WHITE.alpha(0.055),
                text: c("#ececee"),
                text_2: c("#7e7e85"),
                icon: c("#68686f"),
                icon_on: c("#ececee"),
                shadow_ambient: Color::BLACK.alpha(0.62),
                shadow_contact: Color::BLACK.alpha(0.38),
            }
        } else {
            Self {
                panel: c("#f5f5f7"),
                plate: Color::WHITE,
                plate_2: c("#ececef"),
                plate_3: c("#e4e4e8"),
                hover: Color::BLACK.alpha(0.045),
                text: c("#161618"),
                text_2: c("#76767e"),
                icon: c("#8a8a93"),
                icon_on: c("#161618"),
                shadow_ambient: Color::BLACK.alpha(0.14),
                shadow_contact: Color::BLACK.alpha(0.07),
            }
        }
    }
}

pub fn paste_clipboard_to_shelf(tx: &mut Tx) {
    tx.read_clipboard(|s: &mut State, content, _| {
        s.add_text(content.text().to_owned());
    });
}

pub fn open_file_picker(tx: &mut Tx) {
    let options = FileDialogOptions {
        title: "Add files".into(),
        ..Default::default()
    };
    tx.open_files(options, |s: &mut State, result, _| {
        if let Ok(Some(files)) = result {
            s.add_files(&files);
        }
    });
}

fn top_icon(
    key: &'static str,
    ic: &'static Icon,
    size: f32,
    label: &'static str,
    active: bool,
    p: Palette,
    on_press: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let fg = if active { p.icon_on } else { p.icon };
    let mut btn = el()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .size(26.0, 26.0)
        .center()
        .radius(7.0)
        .continuous_corners()
        .fill(Color::TRANSPARENT)
        .hover(p.hover)
        .motion(motion::SNAPPY)
        .child(icon(ic, size).color(fg))
        .on_press_tx(on_press);

    if active {
        btn = btn.child(
            el().absolute(11.5, 21.0)
                .size(3.0, 3.0)
                .radius(1.5)
                .fill(p.icon_on),
        );
    }
    btn
}

fn top_strip(s: &State, p: Palette) -> El {
    row()
        .key("top-strip")
        .w_full()
        .px(2.0)
        .center_y()
        .child(
            row()
                .gap(4.0)
                .center_y()
                .child(top_icon(
                    "tab-shelf",
                    &icons::SHELF,
                    15.0,
                    "Shelf",
                    s.tab == Tab::Shelf,
                    p,
                    |s, _| {
                        s.tab = Tab::Shelf;
                        s.preview_id = None;
                    },
                ))
                .child(top_icon(
                    "tab-clipboard",
                    &icons::CLIPBOARD,
                    15.0,
                    "Clipboard",
                    s.tab == Tab::Clipboard,
                    p,
                    |s, _| {
                        s.tab = Tab::Clipboard;
                        s.preview_id = None;
                    },
                )),
        )
        .child(el().grow(1.0).h(26.0).window_drag())
        .child({
            let mut right = row().gap(4.0).center_y();
            if s.update.available_release().is_some() {
                let downloading = s.update.is_downloading();
                right = right.child(top_icon(
                    "btn-update",
                    &icons::UPDATE,
                    13.0,
                    if downloading {
                        "Updating"
                    } else {
                        "Install update"
                    },
                    !downloading,
                    p,
                    |s, _| {
                        let UpdateStatus::Available(info) = s.update.clone() else {
                            return;
                        };
                        let Some(handle) = s.app_handle.clone() else {
                            return;
                        };
                        updater::spawn_download_and_apply(handle, info);
                    },
                ));
            }
            right.child(top_icon(
                "btn-pin",
                &icons::PIN,
                13.0,
                "Keep open",
                s.settings.keep_open,
                p,
                |s, _| s.toggle_keep_open(),
            ))
        })
}

fn open_context_menu(item: &ShelfItem, press: PointerPress, tx: &mut Tx) {
    let id = item.id;
    let is_file = item.primary_path().is_some();
    let is_stack = matches!(item.kind, ItemKind::Stack { .. });
    let mut menu = PopupMenu::new();
    if is_file {
        menu = menu
            .item(PopupItem::new("open", "Open"))
            .item(PopupItem::new("reveal", "Reveal in Folder"))
            .separator();
    }
    menu = menu
        .item(PopupItem::new("copy", if is_file { "Copy Path" } else { "Copy" }))
        .item(PopupItem::new("pin", if item.pinned { "Unpin" } else { "Pin" }));
    if is_stack {
        menu = menu.item(PopupItem::new("split", "Split Stack"));
    }
    menu = menu.separator().item(PopupItem::new("remove", "Remove"));

    let primary = item.primary_path().map(PathBuf::from);
    let copy_val = item.copy_value();

    tx.popup_menu(menu, press, move |s: &mut State, picked, tx| match picked {
        Some("open") => {
            if let Some(p) = &primary {
                let _ = tx.open_path(p);
            }
        }
        Some("reveal") => {
            if let Some(p) = &primary {
                let _ = tx.reveal_path(p);
            }
        }
        Some("copy") => {
            tx.copy_rich(ClipboardContent::new(copy_val.clone()));
        }
        Some("pin") => s.toggle_pin(id),
        Some("split") => s.split_stack(id),
        Some("remove") => s.remove_item(id),
        _ => {}
    });
}

fn image_item(s: &State, item: &ShelfItem, p: Palette) -> El {
    let id = item.id;
    let dragging = s.dragging_id == Some(id);
    let drag_bg = p.panel;
    let item_for_menu = item.clone();

    let thumb = item
        .primary_path()
        .and_then(|path| s.thumbnail_for(path));

    let visual = if let Some(img) = thumb {
        el().w_full()
            .h(124.0)
            .radius(9.0)
            .continuous_corners()
            .clip_rounded(9.0)
            .pixels_fit(img.pixels(), SurfaceFit::Fill)
    } else {
        row()
            .w_full()
            .h(124.0)
            .center()
            .radius(9.0)
            .continuous_corners()
            .fill(p.plate)
            .child(icon(&icons::IMAGE, 24.0).color(p.icon))
    };

    el().key(format!("item-{id}"))
        .w_full()
        .h(124.0)
        .radius(9.0)
        .continuous_corners()
        .clip_rounded(9.0)
        .opacity(if dragging { 0.3 } else { 1.0 })
        .cursor(Cursor::Grab)
        .motion(motion::SNAPPY)
        .drag_out(move |s: &State| s.build_drag_item(id, drag_bg))
        .on_drag_start(move |s: &mut State, _| s.dragging_id = Some(id))
        .on_drag_end(move |s: &mut State, outcome, _| s.finish_drag(id, outcome))
        .on_press(move |s: &mut State| s.toggle_preview(id))
        .on_secondary_press(move |_: &mut State, press, tx| {
            open_context_menu(&item_for_menu, press, tx);
        })
        .child(visual)
        .children(item.pinned.then(|| {
            el().absolute(8.0, 8.0)
                .size(5.0, 5.0)
                .radius(2.5)
                .fill(Color::WHITE.alpha(0.85))
        }))
}

fn stack_item(s: &State, item: &ShelfItem, p: Palette) -> El {
    let id = item.id;
    let dragging = s.dragging_id == Some(id);
    let drag_bg = p.panel;
    let item_for_menu = item.clone();
    let (paths, expanded) = match &item.kind {
        ItemKind::Stack { paths, expanded, .. } => (paths.as_slice(), *expanded),
        _ => (&[][..], false),
    };

    let mut pips = row().gap(3.0).center_y();
    for _ in 0..paths.len().min(5) {
        pips = pips.child(el().size(3.5, 3.5).radius(1.75).fill(p.icon));
    }

    let face = row()
        .key(format!("item-{id}"))
        .w_full()
        .h(40.0)
        .px(10.0)
        .gap(9.0)
        .center_y()
        .radius(9.0)
        .continuous_corners()
        .fill(p.plate)
        .hover(p.hover)
        .opacity(if dragging { 0.3 } else { 1.0 })
        .cursor(Cursor::Grab)
        .motion(motion::SNAPPY)
        .drag_out(move |s: &State| s.build_drag_item(id, drag_bg))
        .on_drag_start(move |s: &mut State, _| s.dragging_id = Some(id))
        .on_drag_end(move |s: &mut State, outcome, _| s.finish_drag(id, outcome))
        .on_press(move |s: &mut State| s.toggle_stack_expand(id))
        .on_secondary_press(move |_: &mut State, press, tx| {
            open_context_menu(&item_for_menu, press, tx);
        })
        .child(icon(&icons::STACK, 15.0).color(p.icon))
        .child(
            text(item.title())
                .font(TextStyle::new(12.0, 460.0))
                .color(p.text)
                .truncate()
                .grow(1.0)
                .min_w(0.0),
        )
        .child(pips);

    let mut wrap = col().key(format!("stack-{id}")).w_full().child(face);

    if !expanded {
        // Pure luminance-layered physical stack silhouette (zero borders)
        wrap = wrap
            .child(
                el().w_full()
                    .px(8.0)
                    .child(el().w_full().h(5.0).radius(6.0).fill(p.plate_2)),
            )
            .child(
                el().w_full()
                    .px(16.0)
                    .child(el().w_full().h(4.0).radius(5.0).fill(p.plate_3)),
            );
    } else {
        // Expanded children: pure indentation spacing, zero vertical lines
        let mut list = col().w_full().pl(14.0).pt(6.0).gap(2.0);
        for (idx, path) in paths.iter().enumerate() {
            let name = storage::file_name(path);
            let p_drag = path.clone();
            let p_open = path.clone();
            list = list.child(
                row()
                    .key(format!("stack-{id}-{idx}"))
                    .w_full()
                    .h(28.0)
                    .px(8.0)
                    .center_y()
                    .radius(6.0)
                    .hover(p.hover)
                    .cursor(Cursor::Grab)
                    .drag_out(move |_: &State| {
                        Some(DragItem::new().file(&p_drag).allow_move().opaque(drag_bg))
                    })
                    .on_press_tx(move |_: &mut State, tx| {
                        let _ = tx.open_path(&p_open);
                    })
                    .child(
                        text(name)
                            .font(TextStyle::new(11.5, 450.0))
                            .color(p.text_2)
                            .truncate()
                            .grow(1.0)
                            .min_w(0.0),
                    ),
            );
        }
        wrap = wrap.child(list);
    }

    wrap
}

fn plain_row(s: &State, item: &ShelfItem, p: Palette) -> El {
    let id = item.id;
    let dragging = s.dragging_id == Some(id);
    let selected = s.selected.contains(&id);
    let drag_bg = p.panel;
    let item_for_menu = item.clone();

    let ic = match &item.kind {
        ItemKind::File { is_dir: true, .. } => &icons::FOLDER,
        ItemKind::File { .. } => &icons::FILE,
        ItemKind::Text { .. } if item.is_url() => &icons::LINK,
        ItemKind::Text { .. } => &icons::TEXT,
        ItemKind::Stack { .. } => &icons::STACK,
    };

    row()
        .key(format!("item-{id}"))
        .w_full()
        .h(32.0)
        .px(8.0)
        .gap(9.0)
        .center_y()
        .radius(7.0)
        .fill(if selected { p.plate } else { Color::TRANSPARENT })
        .hover(p.hover)
        .opacity(if dragging { 0.3 } else { 1.0 })
        .cursor(Cursor::Grab)
        .motion(motion::SNAPPY)
        .drag_out(move |s: &State| s.build_drag_item(id, drag_bg))
        .on_drag_start(move |s: &mut State, _| s.dragging_id = Some(id))
        .on_drag_end(move |s: &mut State, outcome, _| s.finish_drag(id, outcome))
        .on_press(move |s: &mut State| s.toggle_select(id))
        .on_secondary_press(move |_: &mut State, press, tx| {
            open_context_menu(&item_for_menu, press, tx);
        })
        .child(icon(ic, 14.0).color(p.icon))
        .child(
            text(item.title())
                .font(TextStyle::new(12.0, 450.0))
                .color(p.text)
                .truncate()
                .grow(1.0)
                .min_w(0.0),
        )
        .children(item.pinned.then(|| {
            el().size(4.0, 4.0).radius(2.0).fill(p.text_2)
        }))
}

fn clipboard_row(entry: &ClipboardEntry, p: Palette) -> El {
    let content_drag = entry.content.clone();
    let content_copy = entry.content.clone();
    let drag_bg = p.panel;
    let ic = if entry.is_url { &icons::LINK } else { &icons::TEXT };

    row()
        .key(format!("clip-{}", entry.id))
        .w_full()
        .h(32.0)
        .px(8.0)
        .gap(9.0)
        .center_y()
        .radius(7.0)
        .hover(p.hover)
        .cursor(Cursor::Grab)
        .drag_out(move |_: &State| Some(DragItem::new().text(content_drag.clone()).opaque(drag_bg)))
        .on_press_tx(move |_: &mut State, tx| {
            tx.copy_rich(ClipboardContent::new(content_copy.clone()));
        })
        .child(icon(ic, 14.0).color(p.icon))
        .child(
            text(entry.display_label())
                .font(TextStyle::new(12.0, 450.0))
                .color(p.text)
                .truncate()
                .grow(1.0)
                .min_w(0.0),
        )
}

fn empty_well(p: Palette) -> El {
    row()
        .key("empty-state")
        .w_full()
        .grow(1.0)
        .min_h(160.0)
        .center()
        .radius(10.0)
        .continuous_corners()
        .fill(p.plate_2)
        .cursor(Cursor::Pointer)
        .on_press_tx(|_: &mut State, tx| open_file_picker(tx))
        .child(
            row()
                .size(44.0, 44.0)
                .center()
                .radius(13.0)
                .continuous_corners()
                .fill(p.panel)
                .child(icon(&icons::DROP_IN, 19.0).color(p.icon)),
        )
}

fn drop_overlay(s: &State, p: Palette) -> El {
    let count = s.incoming_paths.len().clamp(1, 5);
    let mut pips = row().gap(5.0).center();
    for _ in 0..count {
        pips = pips.child(el().size(5.0, 5.0).radius(2.5).fill(p.icon_on));
    }
    col()
        .key("drop-overlay")
        .pin(Some(12.0), Some(12.0), Some(12.0), Some(12.0))
        .center()
        .gap(10.0)
        .radius(10.0)
        .continuous_corners()
        .fill(p.plate)
        .child(
            row()
                .size(48.0, 48.0)
                .center()
                .radius(14.0)
                .continuous_corners()
                .fill(p.panel)
                .child(icon(&icons::DROP_IN, 20.0).color(p.icon_on)),
        )
        .child(pips)
}

fn preview_overlay(s: &State, item: &ShelfItem, p: Palette) -> El {
    let primary = item.primary_path().map(PathBuf::from);
    let copy_val = item.copy_value();

    let body = if let Some(img) = primary.as_deref().and_then(|path| s.thumbnail_for(path)) {
        el().w_full()
            .grow(1.0)
            .min_h(0.0)
            .radius(9.0)
            .continuous_corners()
            .clip_rounded(9.0)
            .pixels_fit(img.pixels(), SurfaceFit::Fit)
    } else {
        col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .padding(12.0)
            .radius(9.0)
            .fill(p.plate)
            .scroll(ScrollSpec::default())
            .child(
                text(item.copy_value())
                    .font(TextStyle::new(11.5, 450.0))
                    .color(p.text)
                    .w_full()
                    .wrap(),
            )
    };

    let mut actions = row()
        .gap(4.0)
        .padding(4.0)
        .radius(9.0)
        .fill(p.panel.alpha(0.86));

    if let Some(path) = primary {
        actions = actions.child(
            row()
                .key("preview-open")
                .role("button")
                .label("Open")
                .size(26.0, 26.0)
                .center()
                .radius(6.0)
                .hover(p.hover)
                .cursor(Cursor::Pointer)
                .child(icon(&icons::OPEN, 13.0).color(p.icon_on))
                .on_press_tx(move |_: &mut State, tx| {
                    let _ = tx.open_path(&path);
                }),
        );
    }
    actions = actions
        .child(
            row()
                .key("preview-copy")
                .role("button")
                .label("Copy")
                .size(26.0, 26.0)
                .center()
                .radius(6.0)
                .hover(p.hover)
                .cursor(Cursor::Pointer)
                .child(icon(&icons::COPY, 13.0).color(p.icon_on))
                .on_press_tx(move |_: &mut State, tx| {
                    tx.copy_rich(ClipboardContent::new(copy_val.clone()));
                }),
        )
        .child(
            row()
                .key("preview-close")
                .role("button")
                .label("Close preview")
                .size(26.0, 26.0)
                .center()
                .radius(6.0)
                .hover(p.hover)
                .cursor(Cursor::Pointer)
                .child(icon(&icons::CLOSE, 13.0).color(p.icon_on))
                .on_press(|s: &mut State| s.preview_id = None),
        );

    el().key("preview-overlay")
        .pin(Some(44.0), Some(12.0), Some(12.0), Some(12.0))
        .radius(10.0)
        .continuous_corners()
        .fill(p.panel)
        .child(col().w_full().h_full().child(body))
        .child(
            el().pin(None, Some(8.0), Some(8.0), None)
                .child(actions),
        )
}

fn update_strip(s: &State, p: Palette) -> Option<El> {
    let (ic, label, progress): (&'static Icon, String, Option<f32>) = match &s.update {
        UpdateStatus::Checking => (&icons::UPDATE, "Checking…".into(), Some(0.28)),
        UpdateStatus::Downloading { info, progress } => {
            let pct = progress
                .map(|v| format!("{}%", (v * 100.0).round() as u32))
                .unwrap_or_else(|| "…".into());
            (&icons::UPDATE, format!("{} · {pct}", info.version), *progress)
        }
        UpdateStatus::Applying(info) => (
            &icons::UPDATE,
            format!("{} · Restarting", info.version),
            Some(1.0),
        ),
        UpdateStatus::UpToDate => (
            &icons::CHECK,
            format!("v{} · Latest", updater::CURRENT_VERSION),
            None,
        ),
        UpdateStatus::Failed => (&icons::UPDATE, "Check failed".into(), None),
        UpdateStatus::Idle | UpdateStatus::Available(_) => return None,
    };

    let mut card = col()
        .key("update-strip")
        .w_full()
        .px(10.0)
        .py(8.0)
        .gap(6.0)
        .radius(9.0)
        .continuous_corners()
        .fill(p.plate)
        .child(
            row()
                .w_full()
                .gap(7.0)
                .center_y()
                .child(icon(ic, 12.0).color(p.icon_on))
                .child(
                    text(&label)
                        .font(TextStyle::new(11.0, 500.0))
                        .color(p.text),
                ),
        );

    if let Some(frac) = progress {
        let track_w = 192.0;
        let fill_w = (track_w * frac.clamp(0.0, 1.0)).max(12.0);
        card = card.child(
            el().w(track_w)
                .h(3.0)
                .radius(1.5)
                .fill(p.plate_3)
                .child(
                    el().w(fill_w)
                        .h(3.0)
                        .radius(1.5)
                        .fill(p.icon_on)
                        .motion(motion::SNAPPY),
                ),
        );
    }

    Some(card)
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = s.settings.theme.is_dark(cx.system_dark());
    let p = Palette::for_theme(dark);

    let body = match s.tab {
        Tab::Shelf => {
            if s.items.is_empty() {
                empty_well(p)
            } else {
                let mut list = col()
                    .key("shelf-list")
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .gap(10.0)
                    .scroll(ScrollSpec::default());
                let mut plain_group: Vec<El> = Vec::new();
                for item in &s.items {
                    if item.is_image() {
                        if !plain_group.is_empty() {
                            let mut g = col().w_full().gap(2.0);
                            for r in plain_group.drain(..) {
                                g = g.child(r);
                            }
                            list = list.child(g);
                        }
                        list = list.child(image_item(s, item, p));
                    } else if matches!(item.kind, ItemKind::Stack { .. }) {
                        if !plain_group.is_empty() {
                            let mut g = col().w_full().gap(2.0);
                            for r in plain_group.drain(..) {
                                g = g.child(r);
                            }
                            list = list.child(g);
                        }
                        list = list.child(stack_item(s, item, p));
                    } else {
                        plain_group.push(plain_row(s, item, p));
                    }
                }
                if !plain_group.is_empty() {
                    let mut g = col().w_full().gap(2.0);
                    for r in plain_group {
                        g = g.child(r);
                    }
                    list = list.child(g);
                }
                list
            }
        }
        Tab::Clipboard => {
            if s.clipboard.is_empty() {
                empty_well(p)
            } else {
                let mut list = col()
                    .key("clipboard-list")
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .gap(2.0)
                    .scroll(ScrollSpec::default());
                for entry in &s.clipboard {
                    list = list.child(clipboard_row(entry, p));
                }
                list
            }
        }
    };

    let mut content = col()
        .w_full()
        .h_full()
        .padding(12.0)
        .gap(12.0)
        .opacity(if s.drop_over { 0.16 } else { 1.0 })
        .child(top_strip(s, p));
    if let Some(strip) = update_strip(s, p) {
        content = content.child(strip);
    }
    content = content.child(body);

    let mut panel = el()
        .key("shelf-panel")
        .w_full()
        .h_full()
        .radius(14.0)
        .continuous_corners()
        .clip_rounded(14.0)
        .fill(p.panel)
        .box_shadow(Shadow::core_animation(0.0, 2.0, 8.0, p.shadow_contact))
        .box_shadow(Shadow::core_animation(0.0, 14.0, 32.0, p.shadow_ambient))
        .child(content);

    if let Some(pid) = s.preview_id
        && let Some(item) = s.items.iter().find(|i| i.id == pid)
    {
        panel = panel.child(preview_overlay(s, item, p));
    }
    if s.drop_over {
        panel = panel.child(drop_overlay(s, p));
    }

    el().key("shelf-root")
        .w_full()
        .h_full()
        .padding(14.0)
        .on_drop_hover_within(|s: &mut State, over, tx| {
            s.drop_over = over;
            if over {
                s.incoming_paths = tx.drag_paths().map(<[PathBuf]>::to_vec).unwrap_or_default();
            } else {
                s.incoming_paths.clear();
            }
        })
        .on_drop_files(|s: &mut State, files, _| {
            s.drop_over = false;
            s.incoming_paths.clear();
            s.add_files(files);
        })
        .child(panel)
}
