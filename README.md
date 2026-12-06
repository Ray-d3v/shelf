# Shelf

A clean, lightweight, native floating file & snippet shelf inspired by macOS's **Yoink**, built in pure Rust with [Rune](https://github.com/anomalyco/rune).

Zero Electron, zero WebView, `#![forbid(unsafe_code)]`, GPU-rendered with 0 frames drawn at rest.

<p align="center">
  <img src="assets/shelf-demo.gif" alt="Shelf Real Capture Demo (Remotion)" width="100%" />
</p>

<details>
<summary>Floating Shelf UI Views (Dark List · Visual Grid · Light · Empty)</summary>
<p align="center">
  <img src="assets/preview-dark.png" alt="Shelf Dark List" width="24%" />
  <img src="assets/preview-grid.png" alt="Shelf Visual Grid" width="24%" />
  <img src="assets/preview-light.png" alt="Shelf Light Mode" width="24%" />
  <img src="assets/preview-empty.png" alt="Shelf Empty State" width="24%" />
</p>
</details>

## Features

- **Drag & Drop In / Out** — Drop files or folders from Explorer, Finder, or your desktop, then drag them straight out into any app, browser upload field, or folder.
- **List & Visual Grid Views** — Switch between a clean tactile list and a 2-column visual grid with real async image thumbnails (`ImageCache`).
- **Physical Stacks & Splitting** — Dropping multiple files at once groups them into an expandable layered **Stack** card. Drag the entire stack out together, expand to drag individual files, or split it apart.
- **Multi-Select Batch Drag** — Click items to select multiple cards (or `Ctrl/Cmd+A`) and drag any selected card to move/copy all of them in one batch, or combine selected files into a stack.
- **Clipboard Snippets** — Press `Ctrl/Cmd+V` (or click the clipboard icon) to hold text, URLs, or commands as draggable snippet cards.
- **Auto-Remove & Undo** — Optionally clears items automatically after you drag them out (classic Yoink workflow), with `Ctrl/Cmd+Z` undo history.
- **Pin / Lock** — Pin frequently used files or snippets to the top so they stay protected from auto-remove and "Clear".
- **Always on Top & System Tray** — Floats above other windows, minimizes cleanly to the system tray on close, and toggles from anywhere with `Alt+Shift+Y`.
- **Search, Filter & Native Context Menu** — Instant search (`Ctrl/Cmd+F`), category filter pills (`All`, `Files`, `Images`, `Docs`, `Snippets`, `Pinned`), compact mode, light/dark/system themes, and right-click native OS context menus.
- **Session Persistence** — Automatically remembers your shelf items and preferences across restarts.

## Shortcuts

| Shortcut | Action |
| --- | --- |
| `Alt+Shift+Y` | Global toggle (show / hide Shelf) |
| `Ctrl/Cmd+V` | Paste clipboard text as a snippet |
| `Ctrl/Cmd+F` | Search shelf |
| `Ctrl/Cmd+Z` | Undo last removal / clear |
| `Ctrl/Cmd+A` | Select / deselect all visible items |
| `Delete` / `Backspace` | Remove selected items |
| `Ctrl/Cmd+W` | Hide to system tray |
| `Ctrl/Cmd+Q` | Quit |

## Build & Run

Requires Rust (`rustup` / `cargo`, MSVC toolchain on Windows).

```sh
cargo run --release
```

### Headless tests & snapshots

```sh
cargo test
cargo run -- --scene populated --snap preview.png --settle --scale 2
```

## License

MIT
