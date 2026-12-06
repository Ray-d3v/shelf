use rune::Icon;

pub static SHELF: Icon = Icon {
    name: "shelf",
    view: 24.0,
    body: r#"<rect x="3.5" y="4.5" width="17" height="15" rx="3.5" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M3.5 13.5h17M9.5 16.5h5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

pub static PLUS: Icon = Icon {
    name: "plus",
    view: 24.0,
    body: r#"<path d="M12 5v14M5 12h14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
};

pub static CLIPBOARD: Icon = Icon {
    name: "clipboard",
    view: 24.0,
    body: r#"<rect x="8.5" y="3" width="7" height="3.5" rx="1" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M15.5 4.75H18a2 2 0 0 1 2 2v12.25a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6.75a2 2 0 0 1 2-2h2.5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#,
};

pub static PIN: Icon = Icon {
    name: "pin",
    view: 24.0,
    body: r#"<path d="M12 17v5M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static SEARCH: Icon = Icon {
    name: "search",
    view: 24.0,
    body: r#"<circle cx="11" cy="11" r="6.8" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="m19.5 19.5-3.4-3.4" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

pub static SETTINGS: Icon = Icon {
    name: "settings",
    view: 24.0,
    body: r#"<path d="M4 7h4M12 7h8M4 17h10M18 17h2" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/><circle cx="10" cy="7" r="2.2" fill="none" stroke="currentColor" stroke-width="1.8"/><circle cx="16" cy="17" r="2.2" fill="none" stroke="currentColor" stroke-width="1.8"/>"#,
};

pub static GRID: Icon = Icon {
    name: "grid",
    view: 24.0,
    body: r#"<rect x="4" y="4" width="6.5" height="6.5" rx="1.8" fill="none" stroke="currentColor" stroke-width="1.8"/><rect x="13.5" y="4" width="6.5" height="6.5" rx="1.8" fill="none" stroke="currentColor" stroke-width="1.8"/><rect x="4" y="13.5" width="6.5" height="6.5" rx="1.8" fill="none" stroke="currentColor" stroke-width="1.8"/><rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.8" fill="none" stroke="currentColor" stroke-width="1.8"/>"#,
};

pub static LIST: Icon = Icon {
    name: "list",
    view: 24.0,
    body: r#"<path d="M4.5 7h15M4.5 12h15M4.5 17h10" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
};

pub static TRASH: Icon = Icon {
    name: "trash",
    view: 24.0,
    body: r#"<path d="M3.5 6h17M8.5 6V4.5a1 1 0 0 1 1-1h5a1 1 0 0 1 1 1V6M18.5 6l-.9 13.2a2 2 0 0 1-2 1.8H8.4a2 2 0 0 1-2-1.8L5.5 6" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static UNDO: Icon = Icon {
    name: "undo",
    view: 24.0,
    body: r#"<path d="M9 14 4.5 9.5 9 5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path d="M4.5 9.5H14a5 5 0 0 1 0 10h-3" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

pub static FOLDER: Icon = Icon {
    name: "folder",
    view: 24.0,
    body: r#"<path d="M3.5 7.5A2 2 0 0 1 5.5 5.5h4.2a2 2 0 0 1 1.4.6l1.3 1.3a2 2 0 0 0 1.4.6h4.7a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2v-9.5Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/>"#,
};

pub static OPEN: Icon = Icon {
    name: "open",
    view: 24.0,
    body: r#"<path d="M14 5h5v5M10 14 19 5M19 14v3.5a2 2 0 0 1-2 2H6.5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2H10" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static CLOSE: Icon = Icon {
    name: "close",
    view: 24.0,
    body: r#"<path d="M17.5 6.5 6.5 17.5M6.5 6.5l11 11" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
};

pub static CHEVRON_DOWN: Icon = Icon {
    name: "chevron-down",
    view: 24.0,
    body: r#"<path d="m6.5 9.5 5.5 5.5 5.5-5.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static CHEVRON_RIGHT: Icon = Icon {
    name: "chevron-right",
    view: 24.0,
    body: r#"<path d="m9.5 6.5 5.5 5.5-5.5 5.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static UPLOAD: Icon = Icon {
    name: "upload",
    view: 24.0,
    body: r#"<path d="M12 15.5V4.5m0 0-4 4m4-4 4 4M4.5 16v1.5a2 2 0 0 0 2 2h11a2 2 0 0 0 2-2V16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

// Rich category icons for tactile file cards
pub static CAT_IMAGE: Icon = Icon {
    name: "cat-image",
    view: 24.0,
    body: r#"<rect x="3.5" y="4.5" width="17" height="15" rx="3" fill="none" stroke="currentColor" stroke-width="1.75"/><circle cx="9" cy="9.5" r="1.5" fill="currentColor"/><path d="m5 17 4.5-4.5a1.5 1.5 0 0 1 2.1 0l2.2 2.2 1.6-1.6a1.5 1.5 0 0 1 2.1 0L20 15.6" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static CAT_DOC: Icon = Icon {
    name: "cat-doc",
    view: 24.0,
    body: r#"<path d="M6.5 3.5h7l4 4v13a1.5 1.5 0 0 1-1.5 1.5h-9.5A1.5 1.5 0 0 1 5 20.5V5A1.5 1.5 0 0 1 6.5 3.5Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/><path d="M13.5 3.5v4h4M8.5 12h7M8.5 15.5h5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static CAT_CODE: Icon = Icon {
    name: "cat-code",
    view: 24.0,
    body: r#"<path d="m8.5 8-4 4 4 4M15.5 8l4 4-4 4M13.5 6l-3 12" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static CAT_ARCHIVE: Icon = Icon {
    name: "cat-archive",
    view: 24.0,
    body: r#"<rect x="4" y="4.5" width="16" height="4.5" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M5.5 9v9.5a2 2 0 0 0 2 2h9a2 2 0 0 0 2-2V9M10 13.5h4" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#,
};

pub static CAT_MEDIA: Icon = Icon {
    name: "cat-media",
    view: 24.0,
    body: r#"<rect x="3.5" y="5" width="17" height="14" rx="3" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="m10 9.5 5 2.5-5 2.5v-5Z" fill="currentColor" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round"/>"#,
};

pub static CAT_STACK: Icon = Icon {
    name: "cat-stack",
    view: 24.0,
    body: r#"<path d="m12 4 8.5 4.25L12 12.5 3.5 8.25 12 4Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/><path d="m3.5 12.25 8.5 4.25 8.5-4.25M3.5 16.25 12 20.5l8.5-4.25" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static CAT_TEXT: Icon = Icon {
    name: "cat-text",
    view: 24.0,
    body: r#"<path d="M5 6.5h14M5 11.5h14M5 16.5h9" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round"/>"#,
};

pub static CAT_LINK: Icon = Icon {
    name: "cat-link",
    view: 24.0,
    body: r#"<path d="M10 14a3.5 3.5 0 0 0 5 0l2.5-2.5a3.5 3.5 0 0 0-5-5L11 8M14 10a3.5 3.5 0 0 0-5 0L6.5 12.5a3.5 3.5 0 0 0 5 5L13 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};
