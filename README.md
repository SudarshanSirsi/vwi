<p align="center">
  <img src="assets/vwi.png" alt="VWi Logo" width="200">
</p>

<h1 align="center">VWi (Window Wizard)</h1>

<p align="center">
  A lightweight, keyboard-driven window switcher for Windows. Switch between VS Code projects, browser windows, terminals, or any application instantly — without Alt+Tab, mouse, or taskbar hunting.
</p>

## Why VWi?

When you work with multiple VS Code windows across different repositories, switching becomes painful:
- **Alt+Tab** cycles through *every* window
- **Mouse** breaks keyboard flow
- **Taskbar** requires precision clicking

VWi gives each project a single-key shortcut. Press your global hotkey, see the list, press a key — done.

## Features

- **Global hotkey** — configurable, works from anywhere
- **Single-key switching** — no Enter needed; press a key and switch instantly
- **Quick access list** — pin windows at runtime and jump between them with numbered keys, no config editing (see below)
- **TOML config** — add projects without recompiling
- **Runtime reload** — edit config and press F5 in the overlay
- **Customizable UI** — colors, sizes, padding, max height, icons, and key badges via config
- **Window icons** — each item shows the application's native icon for faster visual scanning
- **Keyboard key badges** — shortcut keys rendered as bold text inside styled boxes
- **Scrollable overlay** — cap the overlay height with `max_height`; scroll via mouse wheel or arrow keys
- **Diagnostic list mode** — press `L` to see all visible windows with titles (useful for writing `match` patterns)
- **Empty state hint** — when no windows match, the overlay shows a helpful message
- **Multi-monitor aware** — overlay appears centered on the monitor of the currently focused window
- **System tray icon** — orange VWi icon in the system tray with right-click menu (Show Overlay, Show Quick Access List, Reload Config, Open Config Folder, Quit)
- **File logging** — writes to `%APPDATA%\vwi\vwi.log` for debugging
- **Preserves window state** — maximized windows stay maximized
- **Single EXE** — no installer, no dependencies

## Quick Start

### 1. Build

**Windows (PowerShell):**

```powershell
# Requires Rust (https://rustup.rs/)
.\build.ps1

# Optional: specify a custom output path
.\build.ps1 -OutputPath "C:\Tools\vwi.exe"
```

**Or manually:**

```bash
cargo build --release
# Binary: target\release\vwi.exe
```

### 2. Create Config

```powershell
mkdir "$env:APPDATA\vwi"
Copy-Item config.example.toml "$env:APPDATA\vwi\config.toml"
notepad "$env:APPDATA\vwi\config.toml"
```

### 3. Run

```powershell
.\vwi.exe
```

Press your configured hotkey (default: `Ctrl+Shift+Space`), then press a project key to switch.

The app runs silently in the background with a system tray icon. Right-click the icon for quick actions.

## System Tray

When VWi is running, an orange icon appears in your system tray. Right-click it for:

| Menu Item | Action |
|-----------|--------|
| **Show Overlay** | Opens the switcher overlay immediately |
| **Show Quick Access List** | Opens the overlay in quick access management mode |
| **Reload Config** | Reloads `config.toml` without restarting |
| **Open Config Folder** | Opens `%APPDATA%\vwi` in File Explorer |
| **Quit** | Exits VWi completely |

## Logging

VWi writes a log file to `%APPDATA%\vwi\vwi.log` (e.g. `C:\Users\<name>\AppData\Roaming\vwi\vwi.log`).

This is useful for:
- Verifying which windows are detected
- Checking config load success or parse errors
- Diagnosing hotkey registration failures

Logs are also mirrored to stdout/stderr, so you still see output when running from a terminal.

## Configuration

Config lives at `%APPDATA%\vwi\config.toml`.

### Example

```toml
hotkey = "Ctrl+Alt+W"

[projects.backend]
key = "b"
match = "myproject.backend"

[projects.frontend]
key = "f"
match = "myproject.frontend"

[projects.docs]
key = "d"
match = "myproject.docs"

[projects.main]
key = "m"
match = "myproject.main"
```

### Hotkey Format

Supported modifiers: `Alt`, `Ctrl`, `Shift`, `Win`  
Supported keys: `A-Z`, `0-9`, `Space`, `Tab`, `Enter`, `Esc`, `F1`-`F12`

Examples:
- `Alt+Space`
- `Ctrl+Shift+W`
- `Win+Q`
- `Ctrl+Alt+F1`

> **Note:** `Alt+Space` is reserved by Windows for the active window's system menu. It may not work reliably as a global hotkey.

### UI Customization (Optional)

```toml
[ui]
show_overlay = true         # set to false for silent mode (no popup)
max_height = 400            # cap overlay height; scrollbar if content exceeds (0 = auto-fit)
font_height = 18
line_height = 32
pad_x = 24
pad_y = 16
min_width = 560
key_color = 0xFFA500      # orange accent
text_color = 0xE0E0E0     # light gray
bg_color = 0x1A1A1A       # dark background
border_color = 0x333333   # subtle border
```

All fields have defaults. Uncomment only what you want to change.

#### Silent Mode

Set `show_overlay = false` to hide the popup entirely. The app still captures
your next keystroke and switches to the matching project, but nothing appears
on screen. Ideal once you've memorized all your key mappings.

### Matching Strategy

The `match` string is checked against the full window title. A window matches if:

```rust
title.contains(match_pattern)
```

This means VS Code windows like `myproject.backend - VS Code - main.rs` match `myproject.backend` regardless of the current file.

## Quick Access List

The quick access list is a runtime, ephemeral set of pinned windows. It's for the common case where you know you'll be switching between a handful of windows for the next 15 minutes (or an hour) and don't want to add permanent key mappings to `config.toml`.

### How it works

Press your prefix (e.g. `Shift+Space`) to open the overlay, then:

| Key | Action |
|-----|--------|
| `/` | Pin the window you were on to the next quick access slot (1-9, then 0), then close the overlay |
| `1`-`9`, `0` | Switch to quick access slot N (takes precedence over a config project with the same digit key) |
| `H` | Toggle quick access management mode |
| `C` | Clear all quick access slots (only in management mode) |

### Workflow example

Say you have 3 browser windows (`b1`, `b2`, `b3`), 1 terminal (`t1`), and 3 VS Code windows (`v1`, `v2`, `v3`), none configured in `config.toml`. For the next hour you'll be extensively switching between `b1`, `t1`, `v3`, `b2`:

1. Switch to `b1` manually, press `Shift+Space` then `/` → `b1` is pinned as slot 1.
2. Switch to `t1`, press `Shift+Space` then `/` → slot 2.
3. Switch to `v3`, press `Shift+Space` then `/` → slot 3.
4. Switch to `b2`, press `Shift+Space` then `/` → slot 4.
5. Now jump instantly: `Shift+Space` then `1` → `b1`, `2` → `t1`, `3` → `v3`, `4` → `b2`.
6. Done after an hour? Press `Shift+Space` then `H` to open the management view, press `C` to clear all slots, and start fresh.

The quick list is in-memory only — it's cleared when VWi restarts, by design. It never touches `config.toml`.

### Precedence

When you press a digit key (`1`-`0`) in the overlay, quick access slots are checked **first**. If slot N exists and its window is alive, you switch to it. If slot N is empty (or its window was closed), VWi falls through to any config project with `key = "N"`. So a quick-list pin always wins over a config mapping for the same digit.

### Optional separate prefix

By default the quick access commands share the same prefix as project switching (the `hotkey`). If you want a dedicated entry point, set `quick_access_prefix` in your config:

```toml
hotkey = "Shift+Space"
quick_access_prefix = "Ctrl+Alt"
```

Both prefixes open the same overlay with identical key handling. Leave `quick_access_prefix` empty (or omit it) to use a single prefix for everything.

> **Note:** On non-US keyboards `Ctrl+Alt` emulates AltGr, so `Ctrl+Alt+<key>` may not fire reliably. If you use a separate prefix, prefer combos like `Ctrl+Win` or `Shift+Win`.

### Reserved keys

`H` (quick access management) and `L` (diagnostic list) are reserved inside the overlay, like `Esc` and `F5`. A config project with `key = "h"` or `key = "l"` will not be reachable via the overlay — choose a different project key.

## Overlay Controls

| Key | Action |
|-----|--------|
| `a-z` | Switch to the matching config project |
| `0-9` | Switch to quick access slot N (precedence); fall through to config project if slot empty |
| `/` | Pin the focused window to the next quick access slot, then close the overlay |
| `H` | Toggle quick access management mode (shows only the quick list) |
| `C` | Clear all quick access slots (quick access management mode only) |
| `Esc` | Dismiss overlay without switching |
| `F5` | Reload config from disk |
| `L` | Toggle diagnostic list (shows all visible windows with titles) |
| `↑` / `↓` | Scroll the overlay when `max_height` is set |
| Mouse wheel | Scroll the overlay when `max_height` is set |
| Click outside | Dismiss overlay |

## Auto-Start on Login

To run VWi automatically when Windows starts:

1. Press `Win + R`, type `shell:startup`, press Enter
2. Create a shortcut to `vwi.exe` in that folder

## Architecture

| File | Responsibility |
|------|---------------|
| `main.rs` | Entry point |
| `app.rs` | Message loop orchestration |
| `config.rs` | TOML config loading from `%APPDATA%` |
| `models.rs` | Shared structs: `Config`, `WindowInfo`, `UiConfig` |
| `windows.rs` | Win32 `EnumWindows`, `SetForegroundWindow` |
| `switcher.rs` | Window matching logic and config reload |
| `hotkey.rs` | Global hotkey registration via `RegisterHotKey` |
| `overlay.rs` | Borderless popup, GDI rendering, keyboard input |

## Troubleshooting

### Overlay doesn't appear
- Check console output for "Registering global hotkey" — if it says the registration failed, the hotkey may be used by another app
- Try a different hotkey like `Ctrl+Alt+W`

### Config changes don't take effect
- Press F5 inside the overlay to reload
- Or restart the app
- Check console for parse errors

### Window switching doesn't work
- Ensure the window title contains your `match` string
- Run with `cargo run` to see debug output showing matched windows
- Check `%APPDATA%\vwi\vwi.log` for detailed logs

### Overlay appears on the wrong monitor
- The overlay is shown on the monitor of the currently focused window
- If no window has focus, it falls back to the primary monitor

## License

MIT
