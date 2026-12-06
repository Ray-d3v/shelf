use std::path::PathBuf;

use rune::tok::motion;
use rune::{
    ClipboardContent, Color, Cursor, Cx, DragItem, El, FileDialogOptions, Icon, PointerPress,
    PopupItem, PopupMenu, ScrollSpec, Shadow, SurfaceFit, TextStyle, Tx, col, el, icon, oklch, row,
    text, text_input,
};

use crate::icons;
use crate::model::{Category, Filter, ItemKind, ShelfItem, State};
use crate::storage;

#[derive(Clone, Copy)]
struct Palette {
    dark: bool,
    bg_top: Color,
    bg_bot: Color,
    card_top: Color,
    card_bot: Color,
    card_hover: Color,
    card_back: Color,
    track: Color,
    pill_active: Color,
    dock_bg: Color,
    border: Color,
    border_strong: Color,
    text: Color,
    text_muted: Color,
    text_subtle: Color,
    accent: Color,
    accent_bot: Color,
    danger: Color,
    shadow_ambient: Color,
    shadow_contact: Color,
}

impl Palette {
    fn for_theme(dark: bool, accent: Color) -> Self {
        let accent_bot = Color {
            r: (accent.r * 0.80).clamp(0.0, 1.0),
            g: (accent.g * 0.80).clamp(0.0, 1.0),
            b: (accent.b * 0.88).clamp(0.0, 1.0),
            a: 1.0,
        };
        if dark {
            Self {
                dark: true,
                bg_top: oklch(0.155, 0.010, 265.0),
                bg_bot: oklch(0.118, 0.008, 260.0),
                card_top: oklch(0.222, 0.010, 262.0),
                card_bot: oklch(0.196, 0.009, 262.0),
                card_hover: oklch(0.248, 0.011, 262.0),
                card_back: oklch(0.175, 0.009, 262.0),
                track: Color::BLACK.alpha(0.28),
                pill_active: oklch(0.275, 0.011, 262.0),
                dock_bg: oklch(0.19, 0.010, 262.0).alpha(0.86),
                border: Color::WHITE.alpha(0.085),
                border_strong: Color::WHITE.alpha(0.16),
                text: oklch(0.96, 0.003, 260.0),
                text_muted: oklch(0.68, 0.008, 260.0),
                text_subtle: oklch(0.52, 0.008, 260.0),
                accent,
                accent_bot,
                danger: oklch(0.68, 0.19, 25.0),
                shadow_ambient: Color::BLACK.alpha(0.36),
                shadow_contact: Color::BLACK.alpha(0.45),
            }
        } else {
            Self {
                dark: false,
                bg_top: oklch(0.968, 0.004, 255.0),
                bg_bot: oklch(0.938, 0.006, 255.0),
                card_top: Color::WHITE,
                card_bot: oklch(0.988, 0.003, 255.0),
                card_hover: Color::WHITE,
                card_back: oklch(0.955, 0.004, 255.0),
                track: Color::BLACK.alpha(0.055),
                pill_active: Color::WHITE,
                dock_bg: Color::WHITE.alpha(0.84),
                border: Color::BLACK.alpha(0.075),
                border_strong: Color::BLACK.alpha(0.14),
                text: oklch(0.17, 0.010, 260.0),
                text_muted: oklch(0.46, 0.010, 260.0),
                text_subtle: oklch(0.60, 0.010, 260.0),
                accent,
                accent_bot,
                danger: oklch(0.56, 0.21, 25.0),
                shadow_ambient: Color::BLACK.alpha(0.08),
                shadow_contact: Color::BLACK.alpha(0.10),
            }
        }
    }
}

fn category_icon(cat: Category) -> &'static Icon {
    match cat {
        Category::Image => &icons::CAT_IMAGE,
        Category::Doc => &icons::CAT_DOC,
        Category::Code => &icons::CAT_CODE,
        Category::Archive => &icons::CAT_ARCHIVE,
        Category::Media => &icons::CAT_MEDIA,
        Category::Folder => &icons::FOLDER,
        Category::Stack => &icons::CAT_STACK,
        Category::Link => &icons::CAT_LINK,
        Category::Text => &icons::CAT_TEXT,
        Category::Other => &icons::CAT_DOC,
    }
}

fn open_file_picker(tx: &mut Tx) {
    let options = FileDialogOptions {
        title: "Add files to Shelf".into(),
        ..Default::default()
    };
    tx.open_files(options, |s: &mut State, result, _| {
        if let Ok(Some(files)) = result {
            s.add_files(&files);
        }
    });
}

pub fn paste_clipboard_to_shelf(tx: &mut Tx) {
    tx.read_clipboard(|s: &mut State, content, _| {
        s.add_text(content.text().to_owned());
    });
}

fn ghost_icon_btn(
    key: impl Into<String>,
    ic: &'static Icon,
    label: impl Into<String>,
    active: bool,
    p: Palette,
    on_press: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let label = label.into();
    let fg = if active { p.accent } else { p.text_muted };
    let fill = if active { p.accent.alpha(0.15) } else { Color::TRANSPARENT };
    let hover = if active { p.accent.alpha(0.22) } else { p.border };
    row()
        .key(key)
        .role("button")
        .label(label.clone())
        .help(label)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .size(30.0, 30.0)
        .center()
        .radius(9.0)
        .continuous_corners()
        .fill(fill)
        .hover(hover)
        .motion(motion::SNAPPY)
        .child(icon(ic, 15.0).color(fg))
        .on_press_tx(on_press)
}

fn header(s: &State, p: Palette) -> El {
    let count = s.items.len();

    row()
        .key("header")
        .w_full()
        .h(50.0)
        .px(14.0)
        .gap(6.0)
        .center_y()
        .child(
            row()
                .gap(9.0)
                .h_full()
                .center_y()
                .window_drag()
                .child(
                    row()
                        .size(26.0, 26.0)
                        .center()
                        .radius(8.0)
                        .continuous_corners()
                        .gradient(p.accent, p.accent_bot)
                        .border(1.0, Color::WHITE.alpha(0.22))
                        .box_shadow(Shadow::core_animation(0.0, 2.0, 6.0, p.accent.alpha(0.32)))
                        .child(icon(&icons::SHELF, 14.0).color(Color::WHITE)),
                )
                .child(
                    col()
                        .gap(0.0)
                        .child(
                            row()
                                .gap(6.0)
                                .center_y()
                                .child(
                                    text("Shelf")
                                        .font(TextStyle::new(14.5, 680.0))
                                        .color(p.text),
                                )
                                .children((count > 0).then(|| {
                                    text(format!("{count}"))
                                        .key("header-count")
                                        .font(TextStyle::new(12.0, 550.0))
                                        .color(p.text_subtle)
                                })),
                        ),
                ),
        )
        .child(el().grow(1.0).h_full().window_drag())
        .child(ghost_icon_btn(
            "btn-view-mode",
            if s.settings.grid_view { &icons::LIST } else { &icons::GRID },
            if s.settings.grid_view { "Switch to list view" } else { "Switch to grid view" },
            s.settings.grid_view,
            p,
            |s, _| s.toggle_grid_view(),
        ))
        .child(ghost_icon_btn(
            "btn-search",
            &icons::SEARCH,
            "Search (Ctrl+F)",
            s.search_open || !s.search.text.is_empty(),
            p,
            |s, _| {
                s.search_open = !s.search_open;
                s.search.focused = s.search_open;
                if !s.search_open {
                    s.search.clear();
                }
            },
        ))
        .child(ghost_icon_btn(
            "btn-top",
            &icons::PIN,
            "Always on top",
            s.settings.always_on_top,
            p,
            |s, _| s.toggle_always_on_top(),
        ))
        .child(ghost_icon_btn(
            "btn-settings",
            &icons::SETTINGS,
            "Preferences",
            s.settings_open,
            p,
            |s, _| s.settings_open = !s.settings_open,
        ))
        .child(ghost_icon_btn(
            "btn-hide",
            &icons::CLOSE,
            "Hide to tray (Ctrl+W)",
            false,
            p,
            |_, tx| tx.close_window(),
        ))
}

fn segmented_filters(s: &State, p: Palette) -> El {
    let mut track = row()
        .key("filter-bar")
        .w_full()
        .h(32.0)
        .padding(3.0)
        .gap(2.0)
        .radius(11.0)
        .continuous_corners()
        .fill(p.track)
        .border(1.0, p.border);

    for &f in Filter::ALL {
        let active = s.filter == f;
        let mut seg = row()
            .key(format!("filter-{}", f.label().to_ascii_lowercase()))
            .role("tab")
            .label(f.label())
            .focusable(true)
            .cursor(Cursor::Pointer)
            .grow(1.0)
            .h_full()
            .center()
            .radius(8.5)
            .continuous_corners()
            .fill(if active { p.pill_active } else { Color::TRANSPARENT })
            .hover(if active { p.pill_active } else { p.border })
            .motion(motion::SNAPPY)
            .child(
                text(f.label())
                    .font(TextStyle::new(11.5, if active { 620.0 } else { 500.0 }))
                    .color(if active { p.text } else { p.text_muted }),
            )
            .on_press(move |s: &mut State| s.filter = f);
        if active {
            seg = seg
                .border(1.0, p.border_strong)
                .box_shadow(Shadow::core_animation(0.0, 1.0, 3.0, p.shadow_contact));
        }
        track = track.child(seg);
    }

    el().w_full().px(14.0).pb(4.0).child(track)
}

fn search_bar(s: &State, p: Palette) -> El {
    el().key("search-bar").w_full().px(14.0).pb(8.0).child(
        row()
            .w_full()
            .h(34.0)
            .px(10.0)
            .gap(8.0)
            .center_y()
            .radius(11.0)
            .continuous_corners()
            .fill(p.track)
            .border(1.0, p.border_strong)
            .child(icon(&icons::SEARCH, 14.0).color(p.text_subtle))
            .child(
                text_input(&s.search, TextStyle::new(12.5, 450.0))
                    .key("search-input")
                    .label("Search shelf")
                    .placeholder("Filter by name or text…", p.text_subtle)
                    .color(p.text)
                    .grow(1.0)
                    .min_w(0.0)
                    .on_edit(|s: &mut State| &mut s.search),
            )
            .children((!s.search.text.is_empty()).then(|| {
                row()
                    .key("search-clear")
                    .role("button")
                    .label("Clear search")
                    .cursor(Cursor::Pointer)
                    .size(20.0, 20.0)
                    .center()
                    .radius(10.0)
                    .fill(p.border)
                    .child(icon(&icons::CLOSE, 11.0).color(p.text_muted))
                    .on_press(|s: &mut State| s.search.clear())
            })),
    )
}

fn toggle_row(
    key: &'static str,
    label: &'static str,
    checked: bool,
    p: Palette,
    on_toggle: impl Fn(&mut State) + 'static,
) -> El {
    let knob = el()
        .key(format!("{key}-knob"))
        .size(15.0, 15.0)
        .radius(7.5)
        .fill(Color::WHITE)
        .box_shadow(Shadow::core_animation(0.0, 1.0, 2.0, Color::BLACK.alpha(0.25)))
        .absolute(if checked { 17.0 } else { 2.0 }, 2.0)
        .motion(motion::SNAPPY);
    let switch = el()
        .key(key)
        .role("switch")
        .label(label)
        .checked(checked)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .size(34.0, 19.0)
        .radius(9.5)
        .fill(if checked { p.accent } else { p.border_strong })
        .motion(motion::SNAPPY)
        .on_press(on_toggle)
        .child(knob);

    row()
        .w_full()
        .h(30.0)
        .center_y()
        .child(
            text(label)
                .font(TextStyle::new(12.0, 500.0))
                .color(p.text)
                .grow(1.0),
        )
        .child(switch)
}

fn settings_panel(s: &State, p: Palette) -> El {
    let theme_btn = row()
        .key("setting-theme")
        .role("button")
        .label(format!("Appearance: {}", s.settings.theme.label()))
        .focusable(true)
        .cursor(Cursor::Pointer)
        .px(10.0)
        .h(24.0)
        .center()
        .radius(7.0)
        .fill(p.track)
        .border(1.0, p.border)
        .hover(p.border_strong)
        .child(
            text(s.settings.theme.label())
                .font(TextStyle::new(11.5, 580.0))
                .color(p.text),
        )
        .on_press(|s: &mut State| {
            s.settings.theme = s.settings.theme.cycle();
            s.save_if_enabled();
        });

    el().key("settings-panel").w_full().px(14.0).pb(8.0).child(
        col()
            .w_full()
            .px(14.0)
            .py(10.0)
            .gap(4.0)
            .radius(14.0)
            .continuous_corners()
            .gradient(p.card_top, p.card_bot)
            .border(1.0, p.border_strong)
            .box_shadow(Shadow::core_animation(0.0, 6.0, 18.0, p.shadow_ambient))
            .child(toggle_row(
                "setting-top",
                "Float above windows",
                s.settings.always_on_top,
                p,
                |s| s.toggle_always_on_top(),
            ))
            .child(toggle_row(
                "setting-auto-remove",
                "Clear after drag-out",
                s.settings.auto_remove_on_drag,
                p,
                |s| {
                    s.settings.auto_remove_on_drag = !s.settings.auto_remove_on_drag;
                    s.save_if_enabled();
                },
            ))
            .child(toggle_row(
                "setting-auto-stack",
                "Stack multi-file drops",
                s.settings.auto_stack_drops,
                p,
                |s| {
                    s.settings.auto_stack_drops = !s.settings.auto_stack_drops;
                    s.save_if_enabled();
                },
            ))
            .child(toggle_row(
                "setting-grid",
                "Visual grid layout",
                s.settings.grid_view,
                p,
                |s| s.toggle_grid_view(),
            ))
            .child(
                row()
                    .w_full()
                    .h(30.0)
                    .center_y()
                    .child(
                        text("Appearance")
                            .font(TextStyle::new(12.0, 500.0))
                            .color(p.text)
                            .grow(1.0),
                    )
                    .child(theme_btn),
            ),
    )
}

fn open_item_context_menu(item: &ShelfItem, press: PointerPress, tx: &mut Tx) {
    let id = item.id;
    let is_file = item.primary_path().is_some();
    let is_stack = matches!(item.kind, ItemKind::Stack { .. });
    let copy_label = if is_file { "Copy Path" } else { "Copy Text" };
    let pin_label = if item.pinned { "Unpin" } else { "Pin to Top" };

    let mut menu = PopupMenu::new();
    if is_file {
        menu = menu
            .item(PopupItem::new("open", "Open"))
            .item(PopupItem::new("reveal", "Reveal in Folder"))
            .separator();
    }
    menu = menu
        .item(PopupItem::new("copy", copy_label))
        .item(PopupItem::new("pin", pin_label));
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
            s.status = Some("Copied".into());
        }
        Some("pin") => s.toggle_pin(id),
        Some("split") => s.split_stack(id),
        Some("remove") => s.remove_item(id),
        _ => {}
    });
}

/// Renders either a real decoded image thumbnail or a luminous OKLab gradient squircle icon tile.
fn item_visual(s: &State, item: &ShelfItem, size: f32, p: Palette) -> El {
    let r = (size * 0.27).round();
    let thumb = match &item.kind {
        ItemKind::File { path, .. } => s.thumbnail_for(path),
        ItemKind::Stack { paths, .. } => paths.iter().find_map(|path| s.thumbnail_for(path)),
        ItemKind::Text { .. } => None,
    };

    let base = if let Some(img) = thumb {
        el().size(size, size)
            .radius(r)
            .continuous_corners()
            .clip_rounded(r)
            .pixels_fit(img.pixels(), SurfaceFit::Fill)
            .border(1.0, Color::WHITE.alpha(if p.dark { 0.16 } else { 0.35 }))
            .box_shadow(Shadow::core_animation(0.0, 2.0, 6.0, p.shadow_contact))
    } else {
        let cat = item.category();
        let (top, bot) = cat.tile_gradient(p.dark);
        row()
            .size(size, size)
            .center()
            .radius(r)
            .continuous_corners()
            .gradient(top, bot)
            .border(1.0, Color::WHITE.alpha(0.22))
            .box_shadow(Shadow::core_animation(0.0, 2.5, 8.0, bot.alpha(if p.dark { 0.36 } else { 0.28 })))
            .child(icon(category_icon(cat), (size * 0.48).round()).color(Color::WHITE.alpha(0.95)))
    };

    // For Stacks, overlay a crisp luminous count badge on the top-right corner of the icon!
    if let ItemKind::Stack { paths, .. } = &item.kind {
        el().size(size, size)
            .child(base)
            .child(
                row()
                    .absolute(size - 16.0, -4.0)
                    .min_w(18.0)
                    .h(18.0)
                    .px(4.5)
                    .center()
                    .radius(9.0)
                    .fill(if p.dark { oklch(0.95, 0.0, 0.0) } else { oklch(0.18, 0.01, 260.0) })
                    .box_shadow(Shadow::core_animation(0.0, 1.5, 4.0, Color::BLACK.alpha(0.35)))
                    .child(
                        text(paths.len().to_string())
                            .font(TextStyle::new(10.0, 750.0))
                            .color(if p.dark { oklch(0.15, 0.01, 260.0) } else { Color::WHITE }),
                    ),
            )
    } else {
        base
    }
}

fn list_card(s: &State, item: &ShelfItem, p: Palette) -> El {
    let id = item.id;
    let selected = s.selected.contains(&id);
    let dragging = s.dragging_id == Some(id);
    let is_stack = matches!(item.kind, ItemKind::Stack { .. });
    let is_expanded = matches!(item.kind, ItemKind::Stack { expanded: true, .. });
    let drag_bg = p.bg_top;
    let item_for_menu = item.clone();

    let title_row = row()
        .w_full()
        .gap(6.0)
        .center_y()
        .child(
            text(item.title())
                .font(TextStyle::new(13.0, 600.0))
                .color(p.text)
                .truncate()
                .grow(1.0)
                .min_w(0.0),
        )
        .children(item.pinned.then(|| {
            el().size(6.0, 6.0)
                .radius(3.0)
                .fill(p.accent)
                .box_shadow(Shadow::core_animation(0.0, 0.0, 6.0, p.accent.alpha(0.75)))
        }));

    let meta = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.5)
        .child(title_row)
        .child(
            text(item.subtitle())
                .font(TextStyle::new(11.0, 460.0))
                .color(p.text_muted)
                .truncate()
                .w_full(),
        );

    let mut trailing = row().gap(2.0).center_y();
    if is_stack {
        trailing = trailing.child(
            row()
                .key(format!("expand-{id}"))
                .role("button")
                .label(if is_expanded { "Collapse stack" } else { "Expand stack" })
                .cursor(Cursor::Pointer)
                .size(26.0, 26.0)
                .center()
                .radius(7.0)
                .hover(p.border)
                .child(
                    icon(
                        if is_expanded { &icons::CHEVRON_DOWN } else { &icons::CHEVRON_RIGHT },
                        14.0,
                    )
                    .color(p.text_muted),
                )
                .on_press(move |s: &mut State| s.toggle_stack_expand(id)),
        );
    }
    trailing = trailing.child(
        row()
            .key(format!("remove-{id}"))
            .role("button")
            .label("Remove")
            .help("Remove from Shelf")
            .cursor(Cursor::Pointer)
            .size(24.0, 24.0)
            .center()
            .radius(7.0)
            .hover(p.danger.alpha(0.18))
            .child(icon(&icons::CLOSE, 12.0).color(p.text_subtle))
            .on_press(move |s: &mut State| s.remove_item(id)),
    );

    let mut card = col()
        .key(format!("item-{id}"))
        .w_full()
        .px(11.0)
        .py(10.0)
        .gap(8.0)
        .radius(14.0)
        .continuous_corners()
        .border(
            if selected { 1.5 } else { 1.0 },
            if selected { p.accent } else { p.border },
        )
        .opacity(if dragging { 0.32 } else { 1.0 })
        .cursor(Cursor::Grab)
        .motion(motion::SNAPPY)
        .box_shadow(Shadow::core_animation(0.0, 1.0, 2.0, p.shadow_contact))
        .box_shadow(Shadow::core_animation(0.0, 4.0, 12.0, p.shadow_ambient))
        .drag_out(move |s: &State| s.build_drag_item(id, drag_bg))
        .on_drag_start(move |s: &mut State, _| s.dragging_id = Some(id))
        .on_drag_end(move |s: &mut State, outcome, _| s.finish_drag(id, outcome))
        .on_press(move |s: &mut State| s.toggle_select(id))
        .on_secondary_press(move |_: &mut State, press, tx| {
            open_item_context_menu(&item_for_menu, press, tx);
        })
        .child(
            row()
                .w_full()
                .gap(11.0)
                .center_y()
                .child(item_visual(s, item, 42.0, p))
                .child(meta)
                .child(trailing),
        );

    card = if selected {
        card.fill(p.accent.alpha(if p.dark { 0.16 } else { 0.09 }))
    } else {
        card.gradient(p.card_top, p.card_bot).hover(p.card_hover)
    };

    if let ItemKind::Stack { paths, expanded: true, .. } = &item.kind {
        let mut children = col()
            .key(format!("stack-children-{id}"))
            .w_full()
            .pt(4.0)
            .gap(3.0)
            .child(el().w_full().h(1.0).fill(p.border));
        for (idx, path) in paths.iter().enumerate() {
            let name = storage::file_name(path);
            let p_drag = path.clone();
            let p_open = path.clone();
            children = children.child(
                row()
                    .key(format!("stack-{id}-{idx}"))
                    .w_full()
                    .h(26.0)
                    .px(8.0)
                    .gap(8.0)
                    .center_y()
                    .radius(8.0)
                    .hover(p.track)
                    .cursor(Cursor::Grab)
                    .drag_out(move |_: &State| {
                        Some(DragItem::new().file(&p_drag).allow_move().opaque(drag_bg))
                    })
                    .child(
                        text(name)
                            .font(TextStyle::new(11.5, 480.0))
                            .color(p.text_muted)
                            .truncate()
                            .grow(1.0)
                            .min_w(0.0),
                    )
                    .child(
                        row()
                            .key(format!("stack-open-{id}-{idx}"))
                            .role("button")
                            .label("Open")
                            .cursor(Cursor::Pointer)
                            .size(22.0, 22.0)
                            .center()
                            .radius(6.0)
                            .hover(p.border)
                            .child(icon(&icons::OPEN, 12.0).color(p.text_subtle))
                            .on_press_tx(move |_: &mut State, tx| {
                                let _ = tx.open_path(&p_open);
                            }),
                    ),
            );
        }
        children = children.child(
            row()
                .w_full()
                .pt(4.0)
                .child(el().grow(1.0))
                .child(
                    row()
                        .key(format!("split-{id}"))
                        .role("button")
                        .label("Split stack")
                        .cursor(Cursor::Pointer)
                        .px(9.0)
                        .h(23.0)
                        .center()
                        .radius(7.0)
                        .fill(p.track)
                        .hover(p.border_strong)
                        .child(
                            text("Split stack")
                                .font(TextStyle::new(11.0, 560.0))
                                .color(p.text_muted),
                        )
                        .on_press(move |s: &mut State| s.split_stack(id)),
                ),
        );
        card = card.child(children);
    }

    // Physical stacked-card back-layer peeking underneath collapsed Stacks!
    if is_stack && !is_expanded {
        col()
            .key(format!("stack-wrap-{id}"))
            .w_full()
            .child(card)
            .child(
                el().w_full()
                    .px(12.0)
                    .child(
                        el().w_full()
                            .h(5.0)
                            .radius(6.0)
                            .fill(p.card_back)
                            .border(1.0, p.border)
                            .box_shadow(Shadow::core_animation(0.0, 2.0, 6.0, p.shadow_ambient)),
                    ),
            )
    } else {
        card
    }
}

fn grid_tile(s: &State, item: &ShelfItem, p: Palette) -> El {
    let id = item.id;
    let selected = s.selected.contains(&id);
    let dragging = s.dragging_id == Some(id);
    let drag_bg = p.bg_top;
    let item_for_menu = item.clone();

    let mut tile = col()
        .key(format!("item-{id}"))
        .grow(1.0)
        .min_w(0.0)
        .px(10.0)
        .py(14.0)
        .gap(9.0)
        .center()
        .radius(16.0)
        .continuous_corners()
        .border(
            if selected { 1.5 } else { 1.0 },
            if selected { p.accent } else { p.border },
        )
        .opacity(if dragging { 0.32 } else { 1.0 })
        .cursor(Cursor::Grab)
        .motion(motion::SNAPPY)
        .box_shadow(Shadow::core_animation(0.0, 1.0, 2.0, p.shadow_contact))
        .box_shadow(Shadow::core_animation(0.0, 5.0, 14.0, p.shadow_ambient))
        .drag_out(move |s: &State| s.build_drag_item(id, drag_bg))
        .on_drag_start(move |s: &mut State, _| s.dragging_id = Some(id))
        .on_drag_end(move |s: &mut State, outcome, _| s.finish_drag(id, outcome))
        .on_press(move |s: &mut State| s.toggle_select(id))
        .on_secondary_press(move |_: &mut State, press, tx| {
            open_item_context_menu(&item_for_menu, press, tx);
        })
        .children(item.pinned.then(|| {
            el().absolute(10.0, 10.0)
                .size(6.0, 6.0)
                .radius(3.0)
                .fill(p.accent)
                .box_shadow(Shadow::core_animation(0.0, 0.0, 6.0, p.accent.alpha(0.75)))
        }))
        .child(item_visual(s, item, 50.0, p))
        .child(
            col()
                .w_full()
                .gap(2.0)
                .center()
                .child(
                    text(item.title())
                        .font(TextStyle::new(12.0, 600.0))
                        .color(p.text)
                        .truncate()
                        .w_full()
                        .center(),
                )
                .child(
                    text(item.subtitle())
                        .font(TextStyle::new(10.5, 450.0))
                        .color(p.text_muted)
                        .truncate()
                        .w_full()
                        .center(),
                ),
        );

    tile = if selected {
        tile.fill(p.accent.alpha(if p.dark { 0.16 } else { 0.09 }))
    } else {
        tile.gradient(p.card_top, p.card_bot).hover(p.card_hover)
    };
    tile
}

fn empty_state(s: &State, p: Palette) -> El {
    let is_filtered = !s.items.is_empty();
    let title = if is_filtered {
        "Nothing matches"
    } else {
        "Drop anything here"
    };
    let subtitle = if is_filtered {
        "Try another filter or search"
    } else {
        "Files, folders & snippets stay ready"
    };

    // Sculptural layered card silhouette + luminous upload badge
    let artwork = el()
        .size(92.0, 74.0)
        .child(
            el().absolute(10.0, 6.0)
                .size(56.0, 44.0)
                .radius(12.0)
                .continuous_corners()
                .fill(p.card_back)
                .border(1.0, p.border),
        )
        .child(
            el().absolute(24.0, 16.0)
                .size(58.0, 46.0)
                .radius(13.0)
                .continuous_corners()
                .gradient(p.card_top, p.card_bot)
                .border(1.0, p.border_strong)
                .box_shadow(Shadow::core_animation(0.0, 6.0, 16.0, p.shadow_ambient)),
        )
        .child(
            row()
                .absolute(35.0, 21.0)
                .size(36.0, 36.0)
                .center()
                .radius(11.0)
                .continuous_corners()
                .gradient(p.accent, p.accent_bot)
                .border(1.0, Color::WHITE.alpha(0.28))
                .box_shadow(Shadow::core_animation(0.0, 4.0, 12.0, p.accent.alpha(0.40)))
                .child(icon(&icons::UPLOAD, 17.0).color(Color::WHITE)),
        );

    col()
        .key("empty-state")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(16.0)
        .pt(8.0)
        .pb(74.0)
        .center()
        .child(
            col()
                .w_full()
                .grow(1.0)
                .center()
                .px(20.0)
                .gap(10.0)
                .radius(20.0)
                .continuous_corners()
                .fill(if s.drop_over {
                    p.accent.alpha(0.10)
                } else {
                    p.track.alpha(if p.dark { 0.45 } else { 0.50 })
                })
                .border(
                    if s.drop_over { 1.5 } else { 1.2 },
                    if s.drop_over { p.accent } else { p.border_strong },
                )
                .border_dash(6.0, 5.0)
                .motion(motion::SNAPPY)
                .child(artwork)
                .child(
                    text(title)
                        .font(TextStyle::new(15.0, 650.0))
                        .color(p.text),
                )
                .child(
                    text(subtitle)
                        .font(TextStyle::new(12.0, 450.0))
                        .color(p.text_muted),
                )
                .children((!is_filtered).then(|| {
                    row()
                        .pt(6.0)
                        .gap(6.0)
                        .child(kbd_chip("Ctrl+V", "Paste", p))
                        .child(kbd_chip("Alt+Shift+Y", "Toggle", p))
                })),
        )
}

fn kbd_chip(keys: &str, label: &str, p: Palette) -> El {
    row()
        .px(8.0)
        .h(22.0)
        .gap(5.0)
        .center()
        .radius(7.0)
        .fill(p.card_top.alpha(if p.dark { 0.7 } else { 0.85 }))
        .border(1.0, p.border)
        .child(
            text(keys)
                .font(TextStyle::new(10.0, 650.0))
                .color(p.text_muted),
        )
        .child(
            text(label)
                .font(TextStyle::new(10.5, 450.0))
                .color(p.text_subtle),
        )
}

fn drop_overlay(s: &State, p: Palette) -> El {
    let label = if s.incoming_paths.len() > 1 {
        format!("Drop {} files to stack", s.incoming_paths.len())
    } else if let Some(first) = s.incoming_paths.first() {
        format!("Drop {}", storage::file_name(first))
    } else {
        "Drop onto Shelf".into()
    };

    el().key("drop-banner")
        .pin(Some(52.0), Some(14.0), None, Some(14.0))
        .child(
            row()
                .w_full()
                .h(38.0)
                .px(14.0)
                .gap(8.0)
                .center()
                .radius(13.0)
                .continuous_corners()
                .gradient(p.accent, p.accent_bot)
                .border(1.0, Color::WHITE.alpha(0.3))
                .box_shadow(Shadow::core_animation(0.0, 8.0, 24.0, p.accent.alpha(0.45)))
                .child(icon(&icons::UPLOAD, 15.0).color(Color::WHITE))
                .child(
                    text(label)
                        .font(TextStyle::new(12.5, 650.0))
                        .color(Color::WHITE)
                        .truncate(),
                ),
        )
}

fn dock_pill_btn(
    key: &'static str,
    ic: &'static Icon,
    label: &'static str,
    primary: bool,
    danger: bool,
    p: Palette,
    on_press: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let fg = if primary {
        Color::WHITE
    } else if danger {
        p.danger
    } else {
        p.text
    };
    let mut btn = row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .h(30.0)
        .px(11.0)
        .gap(5.5)
        .center()
        .radius(10.0)
        .continuous_corners()
        .motion(motion::SNAPPY)
        .child(icon(ic, 13.5).color(fg))
        .child(
            text(label)
                .font(TextStyle::new(11.5, 600.0))
                .color(fg),
        )
        .on_press_tx(on_press);

    if primary {
        btn = btn
            .gradient(p.accent, p.accent_bot)
            .border(1.0, Color::WHITE.alpha(0.22))
            .box_shadow(Shadow::core_animation(0.0, 2.0, 8.0, p.accent.alpha(0.35)));
    } else {
        btn = btn
            .fill(if danger { p.danger.alpha(0.12) } else { p.border })
            .hover(if danger { p.danger.alpha(0.20) } else { p.border_strong });
    }
    btn
}

fn floating_dock(s: &State, p: Palette) -> El {
    let sel_count = s.selected.len();
    let unlocked = s.items.iter().filter(|i| !i.pinned).count();

    let inner = if sel_count > 0 {
        let stackable = s
            .items
            .iter()
            .filter(|i| s.selected.contains(&i.id) && !matches!(i.kind, ItemKind::Text { .. }))
            .count()
            >= 2;
        row()
            .key("selection-bar")
            .w_full()
            .h(46.0)
            .px(8.0)
            .gap(6.0)
            .center_y()
            .child(
                text(format!("{sel_count} selected"))
                    .font(TextStyle::new(12.0, 620.0))
                    .color(p.accent)
                    .px(6.0),
            )
            .child(el().grow(1.0))
            .children(stackable.then(|| {
                dock_pill_btn("sel-stack", &icons::CAT_STACK, "Stack", true, false, p, |s, _| {
                    s.combine_selected_into_stack();
                })
            }))
            .child(ghost_icon_btn("sel-pin", &icons::PIN, "Pin selected", false, p, |s, _| {
                s.toggle_pin_selected();
            }))
            .child(ghost_icon_btn(
                "sel-remove",
                &icons::TRASH,
                "Remove selected",
                false,
                p,
                |s, _| s.remove_selected(),
            ))
            .child(ghost_icon_btn(
                "sel-clear",
                &icons::CLOSE,
                "Clear selection",
                false,
                p,
                |s, _| s.selected.clear(),
            ))
    } else {
        row()
            .key("dock-normal")
            .w_full()
            .h(46.0)
            .px(8.0)
            .gap(6.0)
            .center_y()
            .child(dock_pill_btn(
                "btn-add",
                &icons::PLUS,
                "Add",
                true,
                false,
                p,
                |_, tx| open_file_picker(tx),
            ))
            .child(dock_pill_btn(
                "btn-paste",
                &icons::CLIPBOARD,
                "Paste",
                false,
                false,
                p,
                |_, tx| paste_clipboard_to_shelf(tx),
            ))
            .child(el().grow(1.0))
            .children((!s.undo_stack.is_empty()).then(|| {
                ghost_icon_btn("btn-undo", &icons::UNDO, "Undo (Ctrl+Z)", false, p, |s, _| {
                    s.undo();
                })
            }))
            .children((unlocked > 0).then(|| {
                row()
                    .key("btn-clear")
                    .role("button")
                    .label("Clear unlocked")
                    .help("Clear all unpinned items")
                    .focusable(true)
                    .cursor(Cursor::Pointer)
                    .h(30.0)
                    .px(10.0)
                    .gap(5.0)
                    .center()
                    .radius(10.0)
                    .continuous_corners()
                    .hover(p.danger.alpha(0.14))
                    .child(icon(&icons::TRASH, 13.0).color(p.text_muted))
                    .child(
                        text("Clear")
                            .font(TextStyle::new(11.5, 550.0))
                            .color(p.text_muted),
                    )
                    .on_press(|s: &mut State| s.clear_unlocked())
            }))
    };

    el().key("floating-dock")
        .pin(None, Some(14.0), Some(12.0), Some(14.0))
        .radius(16.0)
        .continuous_corners()
        .backdrop_blur(18.0)
        .fill(p.dock_bg)
        .border(1.0, p.border_strong)
        .box_shadow(Shadow::core_animation(0.0, 2.0, 6.0, p.shadow_contact))
        .box_shadow(Shadow::core_animation(0.0, 10.0, 28.0, p.shadow_ambient))
        .child(inner)
}

fn status_toast(status: &str, p: Palette) -> El {
    row()
        .key("status-toast")
        .pin(None, Some(0.0), Some(66.0), Some(0.0))
        .center()
        .child(
            row()
                .px(12.0)
                .h(26.0)
                .center()
                .radius(999.0)
                .fill(if p.dark { oklch(0.26, 0.01, 260.0).alpha(0.92) } else { oklch(0.20, 0.01, 260.0).alpha(0.88) })
                .border(1.0, Color::WHITE.alpha(0.12))
                .box_shadow(Shadow::core_animation(0.0, 4.0, 14.0, Color::BLACK.alpha(0.28)))
                .child(
                    text(status)
                        .key("status-text")
                        .role("status")
                        .font(TextStyle::new(11.0, 560.0))
                        .color(Color::WHITE.alpha(0.95)),
                ),
        )
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = s.settings.theme.is_dark(cx.system_dark());
    let p = Palette::for_theme(dark, cx.accent());
    let visible = s.visible_items();

    let mut content = col()
        .key("shelf-content")
        .w_full()
        .h_full()
        .child(header(s, p));

    if s.search_open {
        content = content.child(search_bar(s, p));
    }
    if s.settings_open {
        content = content.child(settings_panel(s, p));
    }
    if !s.items.is_empty() {
        content = content.child(segmented_filters(s, p));
    }

    if visible.is_empty() {
        content = content.child(empty_state(s, p));
    } else if s.settings.grid_view {
        let mut grid = col()
            .key("item-list")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .px(14.0)
            .pt(8.0)
            .pb(76.0)
            .gap(10.0)
            .scroll(ScrollSpec::default());
        for pair in visible.chunks(2) {
            let mut r = row().w_full().gap(10.0).child(grid_tile(s, pair[0], p));
            if let Some(second) = pair.get(1) {
                r = r.child(grid_tile(s, second, p));
            } else {
                r = r.child(el().grow(1.0).min_w(0.0));
            }
            grid = grid.child(r);
        }
        content = content.child(grid);
    } else {
        let mut list = col()
            .key("item-list")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .px(14.0)
            .pt(8.0)
            .pb(76.0)
            .gap(10.0)
            .scroll(ScrollSpec::default());
        for item in visible {
            list = list.child(list_card(s, item, p));
        }
        content = content.child(list);
    }

    let mut panel = el()
        .key("shelf-panel")
        .w_full()
        .h_full()
        .radius(22.0)
        .continuous_corners()
        .clip_rounded(22.0)
        .gradient(p.bg_top, p.bg_bot)
        .border(
            if s.drop_over { 2.0 } else { 1.0 },
            if s.drop_over { p.accent } else { p.border_strong },
        )
        .box_shadow(Shadow::core_animation(0.0, 2.0, 6.0, p.shadow_contact))
        .box_shadow(Shadow::core_animation(0.0, 12.0, 28.0, p.shadow_ambient))
        .child(content)
        .child(floating_dock(s, p));

    if let Some(msg) = &s.status {
        panel = panel.child(status_toast(msg, p));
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
