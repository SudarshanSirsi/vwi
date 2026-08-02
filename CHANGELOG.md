# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] - 2026-08-02

### Added

- **Quick access list** — pin windows at runtime and jump between them with numbered keys, no config editing required.
  - Press the prefix then `/` to pin the focused window to the next slot (1-9, then 0)
  - Press the prefix then `1`-`9`/`0` to switch to quick access slot N
  - Quick access slots take precedence over config projects with the same digit key
  - Press `H` inside the overlay to toggle quick access management mode (number=remove, `C`=clear all)
  - Optional `quick_access_prefix` config field for a dedicated second entry point (defaults to empty = reuse `hotkey`)
  - Quick list is ephemeral (in-memory, cleared on restart) and auto-prunes closed windows
- **Show Quick Access List** tray menu item to open the overlay in quick access management mode

## [0.2.0] - 2026-06-15

### Added

- **Window icons** in the overlay — each matched window now shows its own icon next to the title
- **Keyboard key badges** — project hotkeys are rendered as visually distinct boxed labels for faster scanning
- **Empty state message** — when no windows match, the overlay shows "No matching windows" with a hint to press `L` for list mode
- **Typography polish** — improved font rendering, consistent vertical centering for all text and icons

### Changed

- **Extracted `defaults.rs`** — all default values (colors, sizes, spacing) now live in one central module instead of being scattered across `models.rs`
- **Extracted `overlay_paint.rs`** — all WM_PAINT logic moved from the 800-line `overlay.rs` into a dedicated paint module, making the window proc a thin dispatcher
- **Extracted `vk.rs`** — Win32 virtual-key codes and modifier constants now live in a shared constants module, eliminating magic hex numbers across `overlay.rs` and `hotkey.rs`
- **Codebase restructured** for readability and future extensibility without losing any existing functionality

## [0.1.0] - 2026-06-13

### Added

- Global configurable hotkey to open the overlay (`Ctrl+Shift+Space` by default)
- Single-key project switching — no Enter key required
- TOML-based configuration with runtime reload (press F5 in overlay)
- Project matching by window title substring
- Borderless overlay with customizable UI (colors, fonts, padding, sizes)
- Overlay height capping via `max_height` config with scrollbar
- Mouse wheel and arrow key scrolling for capped overlay
- Diagnostic list mode (press `L`) showing all visible windows with titles
- Multi-monitor support — overlay appears on the active window's monitor
- System tray icon with right-click menu (Show Overlay, Reload Config, Open Config Folder, Quit)
- File logging to `%APPDATA%\vwi\vwi.log`
- Preserves window state on switch (maximized windows stay maximized)
- Single portable EXE — no installer or dependencies
