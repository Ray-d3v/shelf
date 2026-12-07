# Shelf

A silent, borderless, ultra-lightweight floating file & clipboard shelf inspired by macOS's **Yoink**, built in pure Rust with [Rune](https://github.com/anomalyco/rune).

Zero Electron. Zero OS titlebar. Zero borders or UI text clutter. 0 frames drawn at rest.

<p align="center">
  <img src="assets/preview-dark.png" alt="Shelf Dark" width="23%" />
  <img src="assets/preview-light.png" alt="Shelf Light" width="23%" />
  <img src="assets/preview-drag.png" alt="Shelf Drop" width="23%" />
  <img src="assets/preview-empty.png" alt="Shelf Empty" width="23%" />
</p>

## Portable Download (Windows)

Download **`shelf-portable-win64.exe`** from [Releases](https://github.com/Ray-d3v/shelf/releases/latest) — single standalone executable with statically linked CRT (`+crt-static`). No installer, no VC++ Redistributable required. Stores `shelf-data.json` beside the `.exe` automatically when the folder is writable.

## Features

- **Borderless Transparent Floating Shelf** — Floats cleanly above every window with zero OS titlebar; drag anywhere on the top strip to reposition.
- **Drag & Drop In / Out** — Drop files or folders onto the shelf and drag them straight out into any app, browser, or Explorer/Finder.
- **Physical Layered Stacks** — Multi-file drops auto-stack with layered depth and visual pip counts; click to expand inline and drag individual files, or right-click to split.
- **Real Async Image Thumbnails & Quick Preview** — Full-bleed thumbnails for image files; press `Space` (or click an image) for borderless preview with Open / Copy actions.
- **Clipboard History** — Switch to the Clipboard tab (`Tab` or top icon) to drag or re-copy saved snippets and URLs.
- **Pin, Auto-Remove & Undo** — Dragged-out unlocked items auto-clear (`Ctrl+Z` to undo); pinned items stay protected.
- **Drag-to-Appear & Auto-Hide** — Completely hidden at rest (never in the taskbar or `Alt+Tab`). Appears automatically at the screen edge the moment you start dragging a file, without stealing focus; hides automatically when dropped elsewhere or once the last item is dragged out. No close button needed.
- **GitHub Releases Auto-Update** — Quietly checks GitHub Releases on launch and every 6 hours (or manually via the tray menu). When a new version is available, a subtle update icon appears in the top strip; clicking it downloads, swaps the portable `.exe`, and restarts automatically.

## Shortcuts

| Shortcut | Action |
| --- | --- |
| `Space` | Quick preview selected item |
| `Tab` | Switch Shelf / Clipboard |
| `Ctrl+V` | Paste clipboard to Shelf |
| `Ctrl+Z` | Undo |
| `Ctrl+A` | Select all |
| `Ctrl+T` | Cycle theme (System / Dark / Light) |
| `Delete` / `Backspace` | Remove selected |
| `Esc` | Close preview or clear selection |
| `Ctrl+Q` | Quit |

## Build from Source

```sh
cargo test
cargo build --release
```

## License

MIT
