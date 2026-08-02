use crate::config::load_config;
use crate::logger;
use crate::models::{Config, WindowInfo};
use crate::windows::is_window_alive;
use windows::Win32::Foundation::HWND;

/// Maximum number of windows the quick access list can hold.
pub const QUICK_LIST_MAX: usize = 10;

/// The core matching engine.  Holds the user config plus a snapshot of
/// visible windows refreshed on every hotkey press.  Also owns the
/// ephemeral quick access list — a runtime, ordered set of pinned
/// windows that takes precedence over config projects for digit keys.
pub struct Switcher {
    config: Config,
    cache: Vec<WindowInfo>,
    quick_list: Vec<WindowInfo>,
}

impl Switcher {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            cache: Vec::new(),
            quick_list: Vec::new(),
        }
    }

    /// Re-scan the desktop for visible windows.  We do this every time
    /// the hotkey is pressed so newly opened or closed windows are reflected
    /// immediately without restarting the app.
    pub fn refresh(&mut self) {
        self.cache = crate::windows::enumerate_visible_windows();
    }

    /// Returns the list of projects whose `match` pattern is found in any
    /// currently visible window title.  Each entry is:
    ///   (shortcut_key, window_title, hwnd)
    ///
    /// The result is sorted by key so the overlay always shows items in
    /// a stable, predictable order.
    pub fn matches(&self) -> Vec<(&str, &str, HWND)> {
        let mut results = Vec::new();
        for (_name, proj) in &self.config.projects {
            for win in &self.cache {
                if win.title.contains(&proj.r#match) {
                    results.push((proj.key.as_str(), &win.title[..], win.hwnd));
                    break; // first match wins for this project
                }
            }
        }
        results.sort_by_key(|(key, _, _)| *key);
        results
    }

    /// Looks up the HWND associated with a pressed key, but does NOT
    /// call any Win32 activation API.  This is intentionally split from
    /// the actual activation so callers can drop the RefCell borrow
    /// before SetForegroundWindow re-enters the window proc.
    pub fn find_hwnd_by_key(&self, key: char) -> Option<HWND> {
        let key_str = key.to_string();
        for (_name, proj) in &self.config.projects {
            if proj.key.eq_ignore_ascii_case(&key_str) {
                for win in &self.cache {
                    if win.title.contains(&proj.r#match) {
                        return Some(win.hwnd);
                    }
                }
            }
        }
        None
    }

    pub fn get_config(&self) -> &Config {
        &self.config
    }

    /// Re-reads config.toml from disk and replaces the in-memory config.
    /// Returns true on success, false if the file is missing or malformed.
    /// The caller must hold a mutable borrow (via RefCell::borrow_mut).
    ///
    /// Note: the quick access list is runtime state and is intentionally
    /// NOT cleared on reload — it represents the user's current working set.
    pub fn reload_config(&mut self) -> bool {
        match load_config() {
            Ok(new_config) => {
                self.config = new_config;
                true
            }
            Err(e) => {
                crate::logger::error(&format!("Config reload failed: {}", e));
                false
            }
        }
    }

    // ── Quick access list ────────────────────────────────────────────

    /// Returns a view of the current quick access list, in slot order.
    pub fn quick_list(&self) -> &[WindowInfo] {
        &self.quick_list
    }

    /// Adds a window to the end of the quick list (next free slot).
    /// Returns `true` if added, `false` if the list is full or the window
    /// is already pinned (duplicate HWND is a no-op).
    pub fn add_to_quick_list(&mut self, win: WindowInfo) -> bool {
        if self.quick_list.iter().any(|w| w.hwnd == win.hwnd) {
            logger::info(&format!(
                "Quick Access: window already pinned (hwnd={:?}, title='{}') — skipping.",
                win.hwnd, win.title
            ));
            return false;
        }
        if self.quick_list.len() >= QUICK_LIST_MAX {
            logger::info(&format!(
                "Quick Access: quick list full ({} slots) — cannot add '{}'.",
                QUICK_LIST_MAX, win.title
            ));
            return false;
        }
        let slot = self.quick_list.len() + 1;
        self.quick_list.push(win.clone());
        logger::info(&format!(
            "Quick Access: added '{}' to slot {} (hwnd={:?}).",
            win.title, slot, win.hwnd
        ));
        true
    }

    /// Looks up the HWND for a 0-based slot index, pruning the entry if
    /// the underlying window has been closed.  Returns `None` if the slot
    /// is empty or stale.
    pub fn quick_list_slot(&mut self, slot_index: usize) -> Option<HWND> {
        if slot_index >= self.quick_list.len() {
            return None;
        }
        let win = &self.quick_list[slot_index];
        if !is_window_alive(win.hwnd) {
            logger::info(&format!(
                "Quick Access: slot {} is stale (hwnd={:?}, title='{}') — removing.",
                slot_index + 1,
                win.hwnd,
                win.title
            ));
            self.quick_list.remove(slot_index);
            return None;
        }
        Some(self.quick_list[slot_index].hwnd)
    }

    /// Removes the entry at the given 0-based index and compacts the list
    /// so remaining slots keep their 1..N numbering.
    pub fn remove_from_quick_list(&mut self, slot_index: usize) {
        if slot_index < self.quick_list.len() {
            let removed = self.quick_list.remove(slot_index);
            logger::info(&format!(
                "Quick Access: removed slot {} ('{}', hwnd={:?}).",
                slot_index + 1, removed.title, removed.hwnd
            ));
        }
    }

    /// Clears the entire quick access list.
    pub fn clear_quick_list(&mut self) {
        let n = self.quick_list.len();
        self.quick_list.clear();
        logger::info(&format!("Quick Access: cleared quick list ({} items).", n));
    }

    /// Drops any entries whose underlying window no longer exists.
    pub fn prune_dead(&mut self) {
        let before = self.quick_list.len();
        self.quick_list.retain(|w| is_window_alive(w.hwnd));
        let pruned = before - self.quick_list.len();
        if pruned > 0 {
            logger::info(&format!("Quick Access: pruned {} dead slot(s).", pruned));
        }
    }
}
