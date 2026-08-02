use crate::logger;
use crate::vk::*;
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        UI::Input::KeyboardAndMouse::{
            RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS,
        },
    },
};

/// Arbitrary ID we assign to our global hotkey.  Used both when registering
/// and when checking WM_HOTKEY messages later.
pub const HOTKEY_ID: i32 = 1;

/// ID for the optional second global hotkey that opens the same overlay as
/// the main hotkey but is driven by `quick_access_prefix`.  Distinct from the
/// tray menu IDs (1001-1005) and `HOTKEY_ID`.
pub const QUICK_ACCESS_HOTKEY_ID: i32 = 2;

/// Parses a human-readable hotkey string (e.g. "Ctrl+Alt+W") into
/// (modifier flags, virtual-key code).  Returns `None` if no key token
/// is found.
///
/// Supported tokens:
///   Modifiers: Alt, Ctrl/Control, Shift, Win/Windows/Super
///   Special keys: Space, Tab, Enter/Return, Esc/Escape, F1-F12
///   Any single letter or digit is treated as its VK code.
fn parse_hotkey_str(hotkey_str: &str) -> Option<(HOT_KEY_MODIFIERS, u32)> {
    let parts: Vec<&str> = hotkey_str.split('+').map(|s| s.trim()).collect();
    let mut modifiers = HOT_KEY_MODIFIERS(0);
    let mut key_vk: u32 = 0;

    for part in &parts {
        match *part {
            "Alt" => modifiers = HOT_KEY_MODIFIERS(modifiers.0 | MOD_ALT),
            "Ctrl" | "Control" => modifiers = HOT_KEY_MODIFIERS(modifiers.0 | MOD_CONTROL),
            "Shift" => modifiers = HOT_KEY_MODIFIERS(modifiers.0 | MOD_SHIFT),
            "Win" | "Windows" | "Super" => modifiers = HOT_KEY_MODIFIERS(modifiers.0 | MOD_WIN),
            k if k.len() == 1 => {
                let c = k.chars().next().unwrap();
                key_vk = c.to_ascii_uppercase() as u32;
            }
            "Space" => key_vk = VK_SPACE,
            "Tab" => key_vk = VK_TAB,
            "Enter" | "Return" => key_vk = VK_RETURN,
            "Esc" | "Escape" => key_vk = VK_ESCAPE,
            "F1" => key_vk = VK_F1,
            "F2" => key_vk = VK_F2,
            "F3" => key_vk = VK_F3,
            "F4" => key_vk = VK_F4,
            "F5" => key_vk = VK_F5,
            "F6" => key_vk = VK_F6,
            "F7" => key_vk = VK_F7,
            "F8" => key_vk = VK_F8,
            "F9" => key_vk = VK_F9,
            "F10" => key_vk = VK_F10,
            "F11" => key_vk = VK_F11,
            "F12" => key_vk = VK_F12,
            _ => logger::error(&format!("Warning: unknown hotkey part '{}'", part)),
        }
    }

    if key_vk == 0 {
        None
    } else {
        Some((modifiers, key_vk))
    }
}

/// Parses a human-readable hotkey string (e.g. "Ctrl+Alt+W") and registers
/// it as a system-wide hotkey via RegisterHotKey.
///
/// If parsing fails entirely, we fall back to a safe default so the app
/// doesn't silently fail to register any hotkey.
pub fn parse_and_register(hwnd: HWND, hotkey_str: &str) {
    let (modifiers, key_vk) = match parse_hotkey_str(hotkey_str) {
        Some(v) => v,
        None => {
            logger::error(&format!(
                "Warning: could not parse hotkey '{}', defaulting to 'Ctrl+Shift+W'",
                hotkey_str
            ));
            (HOT_KEY_MODIFIERS(MOD_CONTROL | MOD_SHIFT), 'W' as u32)
        }
    };

    logger::info(&format!(
        "Registering global hotkey: {} (vk=0x{:02X}, mods=0x{:04X})",
        hotkey_str, key_vk, modifiers.0
    ));

    unsafe {
        let result = RegisterHotKey(Some(hwnd), HOTKEY_ID, modifiers, key_vk);
        if result.is_err() {
            logger::error(&format!("Failed to register hotkey: {:?}", result));
        }
    }
}

/// Registers an optional second global hotkey (driven by `quick_access_prefix`)
/// that opens the same overlay as the main hotkey.
///
/// Returns `true` if a registration was attempted (i.e. `prefix_str` is
/// non-empty and parsed successfully), `false` otherwise.  When
/// `prefix_str` is empty the main `hotkey` is the sole entry point and no
/// extra registration happens.
pub fn register_quick_access_hotkey(hwnd: HWND, prefix_str: &str) -> bool {
    if prefix_str.trim().is_empty() {
        logger::info("quick_access_prefix is empty — reusing main hotkey as the single entry point.");
        return false;
    }
    let (modifiers, key_vk) = match parse_hotkey_str(prefix_str) {
        Some(v) => v,
        None => {
            logger::error(&format!(
                "Warning: could not parse quick_access_prefix '{}', skipping registration.",
                prefix_str
            ));
            return false;
        }
    };

    logger::info(&format!(
        "Registering quick access hotkey: {} (vk=0x{:02X}, mods=0x{:04X})",
        prefix_str, key_vk, modifiers.0
    ));

    unsafe {
        let result = RegisterHotKey(Some(hwnd), QUICK_ACCESS_HOTKEY_ID, modifiers, key_vk);
        if result.is_err() {
            logger::error(&format!("Failed to register quick access hotkey: {:?}", result));
            return false;
        }
    }
    true
}

/// Clean up the main hotkey registration on shutdown so Windows doesn't keep
/// the shortcut bound to a dead process.
pub fn unregister(hwnd: HWND) {
    unsafe {
        let _ = UnregisterHotKey(Some(hwnd), HOTKEY_ID);
    }
}

/// Clean up the optional quick access hotkey registration on shutdown.
pub fn unregister_quick_access(hwnd: HWND) {
    unsafe {
        let _ = UnregisterHotKey(Some(hwnd), QUICK_ACCESS_HOTKEY_ID);
    }
}

/// Checks whether a WM_HOTKEY message was triggered by *our* main hotkey.
pub fn is_hotkey_msg(wparam: WPARAM, _lparam: LPARAM) -> bool {
    wparam.0 == HOTKEY_ID as usize
}

/// Checks whether a WM_HOTKEY message was triggered by the optional
/// quick access prefix hotkey.
pub fn is_quick_access_hotkey_msg(wparam: WPARAM, _lparam: LPARAM) -> bool {
    wparam.0 == QUICK_ACCESS_HOTKEY_ID as usize
}
