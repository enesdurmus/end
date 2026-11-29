use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::translate::Provider;

pub const DEFAULT_HISTORY_LIMIT: usize = 200;
fn default_history_limit() -> usize {
    DEFAULT_HISTORY_LIMIT
}

/// Screenshots cost megabytes each, so they get a much smaller budget.
pub const DEFAULT_IMAGE_LIMIT: usize = 50;
fn default_image_limit() -> usize {
    DEFAULT_IMAGE_LIMIT
}

#[cfg(not(target_os = "windows"))]
const DEFAULT_TOGGLE_SHORTCUT: &str = "Super+Space";
#[cfg(target_os = "windows")]
const DEFAULT_TOGGLE_SHORTCUT: &str = "Control+Alt+Space";

#[cfg(not(target_os = "windows"))]
const DEFAULT_CLIPBOARD_SHORTCUT: &str = "Super+Shift+KeyV";
#[cfg(target_os = "windows")]
const DEFAULT_CLIPBOARD_SHORTCUT: &str = "Alt+Shift+KeyV";

fn default_screenshot_shortcut() -> String {
    "Alt+Shift+KeyS".into()
}

fn default_translate_target() -> String {
    "en".into()
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Preferences {
    pub toggle_shortcut: String,
    pub clipboard_shortcut: String,
    #[serde(default = "default_screenshot_shortcut")]
    pub screenshot_shortcut: String,
    /// Window snapping shortcuts (see `snap`).
    #[serde(default)]
    pub window_management: bool,
    #[serde(default = "default_history_limit")]
    pub history_limit: usize,
    #[serde(default = "default_image_limit")]
    pub image_limit: usize,
    #[serde(default = "default_translate_target")]
    pub translate_target: String,
    #[serde(default)]
    pub translate_provider: Provider,
    /// Empty falls back to `gifs::KLIPY_KEY`.
    #[serde(default)]
    pub klipy_api_key: String,
    /// Empty falls back to `<app_config_dir>/gifs`.
    #[serde(default)]
    pub gif_dir: String,
}

impl Default for Preferences {
    fn default() -> Self {
        Preferences {
            toggle_shortcut: DEFAULT_TOGGLE_SHORTCUT.into(),
            clipboard_shortcut: DEFAULT_CLIPBOARD_SHORTCUT.into(),
            screenshot_shortcut: default_screenshot_shortcut(),
            window_management: false,
            history_limit: DEFAULT_HISTORY_LIMIT,
            image_limit: DEFAULT_IMAGE_LIMIT,
            translate_target: default_translate_target(),
            translate_provider: Provider::default(),
            klipy_api_key: String::new(),
            gif_dir: String::new(),
        }
    }
}

fn path(dir: &Path) -> PathBuf {
    dir.join("preferences.json")
}

pub fn load(dir: &Path) -> Preferences {
    std::fs::read_to_string(path(dir)).ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(dir: &Path, prefs: &Preferences) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let s = serde_json::to_string_pretty(prefs).map_err(|e| e.to_string())?;
    std::fs::write(path(dir), s).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_preferences_file_without_translate_fields_still_parses() {
        let json = r#"{"toggle_shortcut":"Super+Space","clipboard_shortcut":"Super+Shift+KeyV","history_limit":200}"#;
        let p: Preferences = serde_json::from_str(json).unwrap();
        assert_eq!(p.translate_target, "en");
        assert_eq!(p.translate_provider, crate::translate::Provider::Google);
    }

    #[test]
    fn old_preferences_file_without_gif_fields_still_parses() {
        let json = r#"{"toggle_shortcut":"Super+Space","clipboard_shortcut":"Super+Shift+KeyV","history_limit":200}"#;
        let p: Preferences = serde_json::from_str(json).unwrap();
        assert_eq!(p.klipy_api_key, "");
        assert_eq!(p.gif_dir, "");
    }

    #[test]
    fn old_preferences_file_without_an_image_limit_still_parses() {
        let json = r#"{"toggle_shortcut":"Super+Space","clipboard_shortcut":"Super+Shift+KeyV","history_limit":200}"#;
        let p: Preferences = serde_json::from_str(json).unwrap();
        assert_eq!(p.image_limit, DEFAULT_IMAGE_LIMIT);
    }

    #[test]
    fn old_preferences_file_without_a_screenshot_shortcut_gets_the_default() {
        let json = r#"{"toggle_shortcut":"Super+Space","clipboard_shortcut":"Super+Shift+KeyV"}"#;
        let p: Preferences = serde_json::from_str(json).unwrap();
        assert_eq!(p.screenshot_shortcut, "Alt+Shift+KeyS");
    }

    #[test]
    fn old_preferences_file_has_window_management_off() {
        let json = r#"{"toggle_shortcut":"Super+Space","clipboard_shortcut":"Super+Shift+KeyV"}"#;
        let p: Preferences = serde_json::from_str(json).unwrap();
        assert!(!p.window_management);
    }

    #[test]
    fn default_shortcuts_parse() {
        use std::str::FromStr;
        let p = Preferences::default();
        for s in [&p.toggle_shortcut, &p.clipboard_shortcut, &p.screenshot_shortcut] {
            tauri_plugin_global_shortcut::Shortcut::from_str(s).expect(s);
        }
    }

    #[test]
    fn provider_round_trips_as_lowercase() {
        let p = Preferences::default();
        let s = serde_json::to_string(&p).unwrap();
        assert!(s.contains(r#""translate_provider":"google""#), "got {s}");
    }
}
