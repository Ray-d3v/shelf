use std::path::PathBuf;

use rune::tok::motion;
use rune::{
    ClipboardContent, Color, Cursor, Cx, DragItem, El, FileDialogOptions, Icon, PointerPress,
    PopupItem, PopupMenu, ScrollSpec, Shadow, TextStyle, Tx, col, el, icon, oklch, row, text,
    text_input,
};

use crate::icons;
use crate::model::{Filter, ItemKind, ShelfItem, State};
use crate::storage;

#[derive(Clone, Copy)]
struct Palette {
    dark: bool,
    bg: Color,
    surface: Color,
    surface_hover: Color,
    surface_press: Color,
    surface_subtle: Color,
    border: Color,
    border_strong: Color,
    text: Color,
    text_muted: Color,
    text_subtle: Color,
    accent: Color,
    danger: Color,
}

impl Palette {
    fn for_theme(dark: bool, accent: Color) -> Self {
        if dark {
            Self {
                dark: true,
                bg: oklch(0.155, 0.008, 260.0),
                surface: oklch(0.205, 0.009, 260.0),
                surface_hover: oklch(0.24, 0.01, 260.0),
                surface_press: oklch(0.27, 0.01, 260.0),
                surface_subtle: oklch(0.185, 0.008, 260.0),
                border: Color::WHITE.alpha(0.08),
                border_strong: Color::WHITE.alpha(0.16),
                text: oklch(0.95, 0.004, 260.0),
                text_muted: oklch(0.66, 0.008, 260.0),
                text_subtle: oklch(0.50, 0.008, 260.0),
                accent,
                danger: oklch(0.68, 0.19, 25.0),
            }
        } else {
            Self {
                dark: false,
                bg: oklch(0.962, 0.004, 260.0),
                surface: Color::WHITE,
                surface_hover: oklch(0.985, 0.003, 260.0),
                surface_press: oklch(0.94, 0.005, 260.0),
                surface_subtle: oklch(0.935, 0.005, 260.0),
                border: Color::BLACK.alpha(0.075),
                border_strong: Color::BLACK.alpha(0.15),
                text: oklch(0.18, 0.01, 260.0),
                text_muted: oklch(0.46, 0.01, 260.0),
                text_subtle: oklch(0.60, 0.01, 260.0),
                accent,
                danger: oklch(0.56, 0.21, 25.0),
            }
        }
    }
}

fn icon_btn(
    key: impl Into<String>,
    ic: &'static Icon,
    label: impl Into<String>,
    active: bool,
    p: Palette,
    on_press: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let label = label.into();
    let fg = if active { p.accent } else { p.text_muted };
    let fill = if active { p.accent.alpha(0.14) } else { Color::TRANSPARENT };
    let hover = if active { p.accent.alpha(0.22) } else { p.surface_hover };
    row()
        .key(key)
        .role("button")
        .label(label.clone())
        .help(label)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .size(28.0, 28.0)
        .center()
        .radius(8.0)
        .continuous_corners()
        .fill(fill)
        .hover(hover)
        .press(p.surface_press)
        .motion(motion::SNAPPY)
        .child(icon(ic, 15.0).color(fg))
        .on_press_tx(on_press)
}

fn small_action_btn(
    key: String,
    ic: &'static Icon,
    label: String,
    fg: Color,
    hover_bg: Color,
    on_press: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label.clone())
        .help(label)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .size(24.0, 24.0)
        .center()
        .radius(6.0)
        .fill(Color::TRANSPARENT)
        .hover(hover_bg)
        .child(icon(ic, 13.0).color(fg))
        .on_press_tx(on_press)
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

fn header(s: &State, p: Palette) -> El {
    let count = s.items.len();
    let count_pill = el()
        .key("header-count")
        .px(6.0)
        .py(1.5)
        .radius(999.0)
        .fill(p.surface_subtle)
        .border(1.0, p.border)
        .child(
            text(count.to_string())
                .font(TextStyle::new(11.0, 600.0))
                .color(p.text_muted),
        );

    col()
        .key("header-wrap")
        .w_full()
        .child(
            row()
                .key("header")
                .w_full()
                .h(44.0)
                .px(12.0)
                .gap(6.0)
                .center_y()
        .child(
            row()
                .gap(7.0)
                .h_full()
                .center_y()
                .window_drag()
                .child(
                    row()
                        .size(22.0, 22.0)
                        .center()
                        .radius(6.0)
                        .continuous_corners()
                        .fill(p.accent.alpha(0.15))
                        .child(icon(&icons::SHELF, 13.5).color(p.accent)),
                )
                .child(
                    text("Shelf")
                        .font(TextStyle::new(13.5, 650.0))
                        .color(p.text),
                )
                .children((count > 0).then_some(count_pill)),
        )
        .child(el().grow(1.0).h_full().window_drag())
        .child(icon_btn("btn-add", &icons::PLUS, "Add files", false, p, |_, tx| {
            open_file_picker(tx);
        }))
        .child(icon_btn(
            "btn-paste",
            &icons::CLIPBOARD,
            "Paste clipboard (Ctrl+V)",
            false,
            p,
            |_, tx| paste_clipboard_to_shelf(tx),
        ))
        .child(icon_btn(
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
        .child(icon_btn(
            "btn-top",
            &icons::PIN,
            "Toggle always on top",
            s.settings.always_on_top,
            p,
            |s, _| s.toggle_always_on_top(),
        ))
        .child(icon_btn(
            "btn-settings",
            &icons::SETTINGS,
            "Preferences",
            s.settings_open,
            p,
            |s, _| s.settings_open = !s.settings_open,
        )),
        )
        .child(el().w_full().h(1.0).fill(p.border))
}

fn search_bar(s: &State, p: Palette) -> El {
    row()
        .key("search-bar")
        .w_full()
        .px(10.0)
        .pt(8.0)
        .child(
            row()
                .w_full()
                .h(32.0)
                .px(9.0)
                .gap(7.0)
                .center_y()
                .radius(9.0)
                .continuous_corners()
                .fill(p.surface)
                .border(1.0, p.border_strong)
                .child(icon(&icons::SEARCH, 13.5).color(p.text_subtle))
                .child(
                    text_input(&s.search, TextStyle::new(12.5, 450.0))
                        .key("search-input")
                        .label("Search shelf")
                        .placeholder("Search files & snippets…", p.text_subtle)
                        .color(p.text)
                        .grow(1.0)
                        .min_w(0.0)
                        .on_edit(|s: &mut State| &mut s.search),
                )
                .children((!s.search.text.is_empty()).then(|| {
                    small_action_btn(
                        "search-clear".into(),
                        &icons::CLOSE,
                        "Clear search".into(),
                        p.text_muted,
                        p.surface_hover,
                        |s, _| s.search.clear(),
                    )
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
        .size(14.0, 14.0)
        .radius(7.0)
        .fill(Color::WHITE)
        .absolute(if checked { 16.0 } else { 2.0 }, 2.0)
        .motion(motion::SNAPPY);
    let switch = el()
        .key(key)
        .role("switch")
        .label(label)
        .checked(checked)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .size(32.0, 18.0)
        .radius(9.0)
        .fill(if checked { p.accent } else { p.border_strong })
        .motion(motion::SNAPPY)
        .on_press(on_toggle)
        .child(knob);

    row()
        .w_full()
        .h(28.0)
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
        .label(format!("Theme: {}", s.settings.theme.label()))
        .focusable(true)
        .cursor(Cursor::Pointer)
        .px(9.0)
        .h(24.0)
        .center()
        .radius(7.0)
        .fill(p.surface_subtle)
        .border(1.0, p.border)
        .hover(p.surface_hover)
        .child(
            text(s.settings.theme.label())
                .font(TextStyle::new(11.5, 550.0))
                .color(p.text),
        )
        .on_press(|s: &mut State| {
            s.settings.theme = s.settings.theme.cycle();
            s.save_if_enabled();
        });

    el().key("settings-panel").w_full().px(10.0).pt(8.0).child(
        col()
            .w_full()
            .px(12.0)
            .py(8.0)
            .gap(4.0)
            .radius(12.0)
            .continuous_corners()
            .fill(p.surface)
            .border(1.0, p.border)
            .child(toggle_row(
                "setting-top",
                "Always on top",
                s.settings.always_on_top,
                p,
                |s| s.toggle_always_on_top(),
            ))
            .child(toggle_row(
                "setting-auto-remove",
                "Remove after drag-out",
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
                "setting-compact",
                "Compact cards",
                s.settings.compact,
                p,
                |s| {
                    s.settings.compact = !s.settings.compact;
                    s.save_if_enabled();
                },
            ))
            .child(
                row()
                    .w_full()
                    .h(28.0)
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

fn filter_bar(s: &State, p: Palette) -> El {
    let mut strip = row()
        .key("filter-bar")
        .w_full()
        .px(10.0)
        .pt(8.0)
        .gap(3.0)
        .scroll_x();
    for &f in Filter::ALL {
        let active = s.filter == f;
        let pill = row()
            .key(format!("filter-{}", f.label().to_ascii_lowercase()))
            .role("tab")
            .label(f.label())
            .focusable(true)
            .cursor(Cursor::Pointer)
            .px(7.5)
            .h(23.0)
            .center()
            .radius(999.0)
            .fill(if active { p.accent.alpha(0.16) } else { Color::TRANSPARENT })
            .border(1.0, if active { p.accent.alpha(0.35) } else { Color::TRANSPARENT })
            .hover(if active { p.accent.alpha(0.22) } else { p.surface_hover })
            .motion(motion::SNAPPY)
            .child(
                text(f.label())
                    .font(TextStyle::new(11.0, if active { 600.0 } else { 500.0 }))
                    .color(if active { p.accent } else { p.text_muted }),
            )
            .on_press(move |s: &mut State| s.filter = f);
        strip = strip.child(pill);
    }
    strip
}

fn selection_bar(s: &State, p: Palette) -> El {
    let count = s.selected.len();
    let stackable = s
        .items
        .iter()
        .filter(|i| s.selected.contains(&i.id) && !matches!(i.kind, ItemKind::Text { .. }))
        .count()
        >= 2;

    row()
        .key("selection-bar")
        .w_full()
        .px(10.0)
        .pt(6.0)
        .child(
            row()
                .w_full()
                .h(30.0)
                .px(10.0)
                .gap(6.0)
                .center_y()
                .radius(9.0)
                .fill(p.accent.alpha(0.12))
                .border(1.0, p.accent.alpha(0.3))
                .child(
                    text(format!("{count} selected · drag any to move all"))
                        .font(TextStyle::new(11.5, 550.0))
                        .color(p.accent)
                        .truncate()
                        .grow(1.0)
                        .min_w(0.0),
                )
                .children(stackable.then(|| {
                    row()
                        .key("sel-stack")
                        .role("button")
                        .label("Stack selected")
                        .cursor(Cursor::Pointer)
                        .px(8.0)
                        .h(20.0)
                        .center()
                        .radius(6.0)
                        .fill(p.accent)
                        .child(
                            text("Stack")
                                .font(TextStyle::new(11.0, 600.0))
                                .color(Color::WHITE),
                        )
                        .on_press(|s: &mut State| s.combine_selected_into_stack())
                }))
                .child(
                    row()
                        .key("sel-clear")
                        .role("button")
                        .label("Clear selection")
                        .cursor(Cursor::Pointer)
                        .px(6.0)
                        .h(20.0)
                        .center()
                        .radius(6.0)
                        .hover(p.accent.alpha(0.18))
                        .child(
                            text("Done")
                                .font(TextStyle::new(11.0, 550.0))
                                .color(p.accent),
                        )
                        .on_press(|s: &mut State| s.selected.clear()),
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

    tx.popup_menu(menu, press, move |s: &mut State, picked, tx| {
        match picked {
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
                s.status = Some("Copied to clipboard".into());
            }
            Some("pin") => s.toggle_pin(id),
            Some("split") => s.split_stack(id),
            Some("remove") => s.remove_item(id),
            _ => {}
        }
    });
}

fn item_card(s: &State, item: &ShelfItem, p: Palette) -> El {
    let id = item.id;
    let selected = s.selected.contains(&id);
    let dragging = s.dragging_id == Some(id);
    let cat = item.category();
    let tint = cat.tint(p.dark);
    let compact = s.settings.compact;
    let badge_sz = if compact { 28.0 } else { 34.0 };
    let pad_y = if compact { 6.0 } else { 9.0 };

    let badge = row()
        .size(badge_sz, badge_sz)
        .center()
        .radius(if compact { 7.0 } else { 9.0 })
        .continuous_corners()
        .fill(tint.alpha(if p.dark { 0.18 } else { 0.13 }))
        .border(1.0, tint.alpha(0.28))
        .child(
            text(item.badge())
                .font(TextStyle::new(if compact { 9.5 } else { 10.5 }, 700.0))
                .color(tint),
        );

    let title_row = row()
        .w_full()
        .gap(5.0)
        .center_y()
        .child(
            text(item.title())
                .font(TextStyle::new(if compact { 12.0 } else { 12.5 }, 560.0))
                .color(p.text)
                .truncate()
                .grow(1.0)
                .min_w(0.0),
        )
        .children(item.pinned.then(|| {
            el().size(6.0, 6.0)
                .radius(3.0)
                .fill(p.accent)
        }));

    let meta = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(if compact { 1.0 } else { 2.0 })
        .child(title_row)
        .child(
            text(item.subtitle())
                .font(TextStyle::new(11.0, 450.0))
                .color(p.text_muted)
                .truncate()
                .w_full(),
        );

    let mut actions = row().gap(2.0).center_y();
    if let ItemKind::Stack { expanded, .. } = &item.kind {
        actions = actions.child(small_action_btn(
            format!("expand-{id}"),
            if *expanded { &icons::CHEVRON_DOWN } else { &icons::CHEVRON_RIGHT },
            if *expanded { "Collapse stack".into() } else { "Expand stack".into() },
            p.text_muted,
            p.surface_hover,
            move |s, _| s.toggle_stack_expand(id),
        ));
    }

    actions = actions.child(small_action_btn(
        format!("pin-{id}"),
        &icons::PIN,
        if item.pinned { "Unpin".into() } else { "Pin".into() },
        if item.pinned { p.accent } else { p.text_subtle },
        p.surface_hover,
        move |s, _| s.toggle_pin(id),
    ));

    if let Some(primary) = item.primary_path().map(PathBuf::from) {
        actions = actions.child(small_action_btn(
            format!("reveal-{id}"),
            &icons::FOLDER,
            "Reveal in folder".into(),
            p.text_subtle,
            p.surface_hover,
            move |s, tx| {
                if let Err(e) = tx.reveal_path(&primary) {
                    s.status = Some(format!("Reveal failed: {e}"));
                }
            },
        ));
    } else {
        let val = item.copy_value();
        actions = actions.child(small_action_btn(
            format!("copy-{id}"),
            &icons::COPY,
            "Copy snippet".into(),
            p.text_subtle,
            p.surface_hover,
            move |s, tx| {
                tx.copy_rich(ClipboardContent::new(val.clone()));
                s.status = Some("Copied snippet".into());
            },
        ));
    }

    actions = actions.child(small_action_btn(
        format!("remove-{id}"),
        &icons::CLOSE,
        "Remove item".into(),
        p.text_subtle,
        p.danger.alpha(0.16),
        move |s, _| s.remove_item(id),
    ));

    let bg = if selected {
        p.accent.alpha(if p.dark { 0.16 } else { 0.10 })
    } else {
        p.surface
    };
    let border = if selected { p.accent.alpha(0.55) } else { p.border };
    let item_for_menu = item.clone();
    let drag_bg = p.bg;

    let mut card = col()
        .key(format!("item-{id}"))
        .w_full()
        .px(10.0)
        .py(pad_y)
        .gap(6.0)
        .radius(12.0)
        .continuous_corners()
        .fill(bg)
        .border(1.0, border)
        .hover(if selected { p.accent.alpha(0.20) } else { p.surface_hover })
        .opacity(if dragging { 0.35 } else { 1.0 })
        .cursor(Cursor::Grab)
        .motion(motion::SNAPPY)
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
                .gap(9.0)
                .center_y()
                .child(badge)
                .child(meta)
                .child(actions),
        );

    if !p.dark {
        card = card.box_shadow(Shadow::core_animation(0.0, 1.0, 3.0, Color::BLACK.alpha(0.05)));
    }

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
                    .h(24.0)
                    .px(6.0)
                    .gap(6.0)
                    .center_y()
                    .radius(6.0)
                    .hover(p.surface_subtle)
                    .cursor(Cursor::Grab)
                    .drag_out(move |_: &State| Some(DragItem::new().file(&p_drag).allow_move().opaque(drag_bg)))
                    .child(
                        text(name)
                            .font(TextStyle::new(11.5, 450.0))
                            .color(p.text_muted)
                            .truncate()
                            .grow(1.0)
                            .min_w(0.0),
                    )
                    .child(small_action_btn(
                        format!("stack-open-{id}-{idx}"),
                        &icons::OPEN,
                        "Open file".into(),
                        p.text_subtle,
                        p.surface_hover,
                        move |_, tx| {
                            let _ = tx.open_path(&p_open);
                        },
                    )),
            );
        }
        children = children.child(
            row()
                .w_full()
                .pt(3.0)
                .child(el().grow(1.0))
                .child(
                    row()
                        .key(format!("split-{id}"))
                        .role("button")
                        .label("Split stack")
                        .cursor(Cursor::Pointer)
                        .px(8.0)
                        .h(22.0)
                        .center()
                        .radius(6.0)
                        .fill(p.surface_subtle)
                        .hover(p.surface_hover)
                        .child(
                            text("Split stack")
                                .font(TextStyle::new(11.0, 550.0))
                                .color(p.text_muted),
                        )
                        .on_press(move |s: &mut State| s.split_stack(id)),
                ),
        );
        card = card.child(children);
    }

    card
}

fn empty_state(s: &State, p: Palette) -> El {
    let is_filtered = !s.items.is_empty();
    let title = if is_filtered {
        "No matching items"
    } else {
        "Drop files or paste text"
    };
    let subtitle = if is_filtered {
        "Try clearing your search or filter"
    } else {
        "Hold files & snippets across apps"
    };

    col()
        .key("empty-state")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(16.0)
        .center()
        .child(
            col()
                .w_full()
                .grow(1.0)
                .center()
                .px(20.0)
                .gap(10.0)
                .radius(16.0)
                .continuous_corners()
                .fill(if s.drop_over { p.accent.alpha(0.10) } else { p.surface.alpha(0.55) })
                .border(
                    if s.drop_over { 1.5 } else { 1.0 },
                    if s.drop_over { p.accent } else { p.border_strong },
                )
                .motion(motion::SNAPPY)
                .child(
                    row()
                        .size(44.0, 44.0)
                        .center()
                        .radius(13.0)
                        .continuous_corners()
                        .fill(p.accent.alpha(0.13))
                        .child(icon(&icons::UPLOAD, 20.0).color(p.accent)),
                )
                .child(
                    text(title)
                        .font(TextStyle::new(13.5, 600.0))
                        .color(p.text),
                )
                .child(
                    text(subtitle)
                        .font(TextStyle::new(11.5, 450.0))
                        .color(p.text_muted)
                        .w_full()
                        .wrap()
                        .center(),
                )
                .children((!is_filtered).then(|| {
                    row()
                        .pt(4.0)
                        .gap(8.0)
                        .child(
                            row()
                                .key("empty-add")
                                .role("button")
                                .label("Add Files")
                                .focusable(true)
                                .cursor(Cursor::Pointer)
                                .px(12.0)
                                .h(28.0)
                                .gap(5.0)
                                .center()
                                .radius(8.0)
                                .continuous_corners()
                                .fill(p.accent)
                                .child(icon(&icons::PLUS, 13.0).color(Color::WHITE))
                                .child(
                                    text("Add Files")
                                        .font(TextStyle::new(11.5, 600.0))
                                        .color(Color::WHITE),
                                )
                                .on_press_tx(|_: &mut State, tx| open_file_picker(tx)),
                        )
                        .child(
                            row()
                                .key("empty-paste")
                                .role("button")
                                .label("Paste")
                                .focusable(true)
                                .cursor(Cursor::Pointer)
                                .px(12.0)
                                .h(28.0)
                                .gap(5.0)
                                .center()
                                .radius(8.0)
                                .continuous_corners()
                                .fill(p.surface)
                                .border(1.0, p.border_strong)
                                .hover(p.surface_hover)
                                .child(icon(&icons::CLIPBOARD, 13.0).color(p.text_muted))
                                .child(
                                    text("Paste")
                                        .font(TextStyle::new(11.5, 550.0))
                                        .color(p.text),
                                )
                                .on_press_tx(|_: &mut State, tx| paste_clipboard_to_shelf(tx)),
                        )
                })),
        )
}

fn drop_banner(s: &State, p: Palette) -> El {
    let label = if s.incoming_paths.len() > 1 {
        format!("Drop {} files onto Shelf", s.incoming_paths.len())
    } else if let Some(first) = s.incoming_paths.first() {
        format!("Drop {}", storage::file_name(first))
    } else {
        "Drop to add to Shelf".into()
    };
    el().key("drop-banner").w_full().px(10.0).pt(8.0).child(
        row()
            .w_full()
            .h(32.0)
            .px(12.0)
            .gap(8.0)
            .center()
            .radius(10.0)
            .continuous_corners()
            .fill(p.accent.alpha(0.16))
            .border(1.5, p.accent)
            .child(icon(&icons::UPLOAD, 14.0).color(p.accent))
            .child(
                text(label)
                    .font(TextStyle::new(12.0, 600.0))
                    .color(p.accent)
                    .truncate(),
            ),
    )
}

fn footer(s: &State, p: Palette) -> El {
    let unlocked = s.items.iter().filter(|i| !i.pinned).count();
    let status = s
        .status
        .as_deref()
        .unwrap_or("Alt+Shift+Y toggle · Ctrl+V paste");

    col()
        .key("footer-wrap")
        .w_full()
        .child(el().w_full().h(1.0).fill(p.border))
        .child(
            row()
                .key("footer")
                .w_full()
                .h(34.0)
                .px(12.0)
                .gap(6.0)
                .center_y()
        .child(
            text(status)
                .key("status-text")
                .role("status")
                .font(TextStyle::new(11.0, 450.0))
                .color(p.text_subtle)
                .truncate()
                .grow(1.0)
                .min_w(0.0),
        )
        .children((!s.undo_stack.is_empty()).then(|| {
            small_action_btn(
                "btn-undo".into(),
                &icons::UNDO,
                "Undo (Ctrl+Z)".into(),
                p.text_muted,
                p.surface_hover,
                |s, _| s.undo(),
            )
        }))
        .children((unlocked > 0).then(|| {
            row()
                .key("btn-clear")
                .role("button")
                .label("Clear unlocked")
                .help("Clear all unpinned items")
                .focusable(true)
                .cursor(Cursor::Pointer)
                .px(8.0)
                .h(22.0)
                .gap(4.0)
                .center()
                .radius(6.0)
                .hover(p.danger.alpha(0.14))
                .child(icon(&icons::TRASH, 12.0).color(p.text_muted))
                .child(
                    text("Clear")
                        .font(TextStyle::new(11.0, 550.0))
                        .color(p.text_muted),
                )
                .on_press(|s: &mut State| s.clear_unlocked())
        })),
        )
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = s.settings.theme.is_dark(cx.system_dark());
    let p = Palette::for_theme(dark, cx.accent());
    let visible = s.visible_items();

    let mut root = col()
        .key("shelf-root")
        .w_full()
        .h_full()
        .fill(p.bg)
        .border(
            if s.drop_over { 2.0 } else { 0.0 },
            if s.drop_over { p.accent } else { Color::TRANSPARENT },
        )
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
        .child(header(s, p));

    if s.drop_over {
        root = root.child(drop_banner(s, p));
    }
    if s.search_open {
        root = root.child(search_bar(s, p));
    }
    if s.settings_open {
        root = root.child(settings_panel(s, p));
    }
    if !s.items.is_empty() {
        root = root.child(filter_bar(s, p));
    }
    if !s.selected.is_empty() {
        root = root.child(selection_bar(s, p));
    }

    if visible.is_empty() {
        root = root.child(empty_state(s, p));
    } else {
        let mut list = col()
            .key("item-list")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .px(10.0)
            .py(8.0)
            .gap(if s.settings.compact { 5.0 } else { 7.0 })
            .scroll(ScrollSpec::default());
        for item in visible {
            list = list.child(item_card(s, item, p));
        }
        root = root.child(list);
    }

    root.child(footer(s, p))
}
