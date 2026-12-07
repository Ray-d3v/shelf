use rune::Icon;

pub static SHELF: Icon = Icon {
    name: "shelf",
    view: 24.0,
    body: r#"<rect x="3.5" y="4.5" width="17" height="15" rx="3.5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/><path d="M3.5 13.5h17" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#,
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

pub static CLOSE: Icon = Icon {
    name: "close",
    view: 24.0,
    body: r#"<path d="M18 6 6 18M6 6l12 12" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round"/>"#,
};

pub static DROP_IN: Icon = Icon {
    name: "drop-in",
    view: 24.0,
    body: r#"<path d="M12 5v12m0 0-4.5-4.5M12 17l4.5-4.5M5 19h14" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static STACK: Icon = Icon {
    name: "stack",
    view: 24.0,
    body: r#"<path d="m12 4 8.5 4.25L12 12.5 3.5 8.25 12 4Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><path d="m3.5 12.25 8.5 4.25 8.5-4.25M3.5 16.25 12 20.5l8.5-4.25" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static LINK: Icon = Icon {
    name: "link",
    view: 24.0,
    body: r#"<path d="M10 14a3.5 3.5 0 0 0 5 0l2.5-2.5a3.5 3.5 0 0 0-5-5L11 8M14 10a3.5 3.5 0 0 0-5 0L6.5 12.5a3.5 3.5 0 0 0 5 5L13 16" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static FILE: Icon = Icon {
    name: "file",
    view: 24.0,
    body: r#"<path d="M6.5 3.5h7l4 4v13a1.5 1.5 0 0 1-1.5 1.5h-9.5A1.5 1.5 0 0 1 5 20.5V5A1.5 1.5 0 0 1 6.5 3.5Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><path d="M13.5 3.5v4h4" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static FOLDER: Icon = Icon {
    name: "folder",
    view: 24.0,
    body: r#"<path d="M3.5 7.5A2 2 0 0 1 5.5 5.5h4.2a2 2 0 0 1 1.4.6l1.3 1.3a2 2 0 0 0 1.4.6h4.7a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2v-9.5Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>"#,
};

pub static IMAGE: Icon = Icon {
    name: "image",
    view: 24.0,
    body: r#"<rect x="3.5" y="4.5" width="17" height="15" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.7"/><circle cx="9" cy="9.5" r="1.4" fill="currentColor"/><path d="m5 17 4.5-4.5a1.5 1.5 0 0 1 2.1 0l2.2 2.2 1.6-1.6a1.5 1.5 0 0 1 2.1 0L20 15.6" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>"#,
};

pub static TEXT: Icon = Icon {
    name: "text",
    view: 24.0,
    body: r#"<path d="M5 7h14M5 12h14M5 17h9" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#,
};

pub static OPEN: Icon = Icon {
    name: "open",
    view: 24.0,
    body: r#"<path d="M14 5h5v5M10 14 19 5M19 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h4" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static COPY: Icon = Icon {
    name: "copy",
    view: 24.0,
    body: r#"<rect x="9" y="9" width="10.5" height="10.5" rx="2" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M5.5 15H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v.5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#,
};

pub static UPDATE: Icon = Icon {
    name: "update",
    view: 24.0,
    body: r#"<path d="M12 4.5v11m0 0-4-4m4 4 4-4M5.5 19h13" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static CHECK: Icon = Icon {
    name: "check",
    view: 24.0,
    body: r#"<path d="m5.5 12.5 4.2 4.2 8.8-9.2" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
