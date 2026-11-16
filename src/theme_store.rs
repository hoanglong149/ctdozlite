//! Obsidian-style community theme files for ctdozlite.
//!
//! Each theme is one JSON file in `themes/` (next to `app_settings.json`):
//! `{"name","version","author","dark","colors":{token:"#RRGGBB"},
//! "font_ui","font_body","furniture"}`.
//! Modeled on Obsidian community themes (`manifest.json` +
//! `theme.css` variables like `--background-primary`, `--interactive-accent`,
//! `--accent-h/s/l`): manifest identity up front, flat token map behind it.
//! Corrupt files are skipped by [`list`], never fatal.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Full on-disk theme file. `colors` keys are exactly [`crate::gui`] palette
/// field names (`bg_app`, `primary`, `bubble_out_bg`, ...); unknown keys and
/// unparsable hex values are ignored on load.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeFile {
    pub name: String,
    pub version: String,
    pub author: String,
    pub dark: bool,
    #[serde(default)]
    pub colors: BTreeMap<String, String>,
    #[serde(default = "default_font_ui")]
    pub font_ui: String,
    #[serde(default = "default_font_body")]
    pub font_body: String,
    /// Furniture style: `"zalo"` (default) or `"yahoo"` (YM! inline chat).
    #[serde(default = "default_furniture")]
    pub furniture: String,
}

fn default_font_ui() -> String {
    "default".into()
}
fn default_font_body() -> String {
    "default".into()
}
fn default_furniture() -> String {
    "zalo".into()
}

/// Lightweight directory listing entry (from a theme's manifest fields).
#[derive(Debug, Clone)]
pub struct ThemeManifest {
    pub name: String,
    pub version: String,
    pub author: String,
}

impl From<&ThemeFile> for ThemeManifest {
    fn from(f: &ThemeFile) -> Self {
        Self {
            name: f.name.clone(),
            version: f.version.clone(),
            author: f.author.clone(),
        }
    }
}
/// Obsidian-snippet style furniture toggles: each enables one YM! furniture
/// piece on ANY theme (not just full yahoo). Persisted beside settings.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FurnitureSnippets {
    #[serde(default)]
    pub tahoma_font: bool,
    #[serde(default)]
    pub inline_bubbles: bool,
    #[serde(default)]
    pub gradient_header: bool,
}

/// Path of the snippets sidecar, beside `app_settings.json`.
pub fn furniture_snippets_path() -> PathBuf {
    PathBuf::from("furniture_snippets.json")
}

/// Load toggles; missing/corrupt file means all off.
pub fn load_furniture_snippets() -> FurnitureSnippets {
    std::fs::read_to_string(furniture_snippets_path())
        .ok()
        .and_then(|s| serde_json::from_str::<FurnitureSnippets>(&s).ok())
        .unwrap_or_default()
}

/// Persist toggles (best effort).
pub fn save_furniture_snippets(sn: &FurnitureSnippets) {
    if let Ok(json) = serde_json::to_string_pretty(sn) {
        let _ = std::fs::write(furniture_snippets_path(), json);
    }
}

/// Built-in theme names. [`delete`] refuses these (case-insensitive).
pub const BUILTIN_THEMES: [&str; 3] = ["Dark", "Light", "Yahoo"];

/// Directory holding `*.json` theme files, beside `app_settings.json`.
pub fn themes_dir() -> PathBuf {
    PathBuf::from("themes")
}

fn is_builtin(name: &str) -> bool {
    BUILTIN_THEMES
        .iter()
        .any(|b| b.eq_ignore_ascii_case(name.trim()))
}

/// File stem is safe when it is non-empty and contains no path separators,
/// no `..`, and ends in `.json` only via our own suffix.
fn safe_stem(name: &str) -> Option<String> {
    let stem = name.strip_suffix(".json").unwrap_or(name).trim();
    if stem.is_empty()
        || stem.contains(['/', '\\', ':', '\0'])
        || stem.split('/').any(|p| p == "..")
        || stem.contains("..")
    {
        return None;
    }
    Some(stem.to_string())
}

fn theme_path(dir: &std::path::Path, name: &str) -> Option<PathBuf> {
    safe_stem(name).map(|stem| dir.join(format!("{stem}.json")))
}

fn ensure_builtins_in(dir: &std::path::Path) {
    let _ = std::fs::create_dir_all(dir);
    for name in BUILTIN_THEMES {
        let path = dir.join(format!("{name}.json"));
        if path.exists() {
            continue;
        }
        if let Some(file) = crate::gui::builtin_theme_file(name) {
            if let Ok(text) = serde_json::to_string_pretty(&file) {
                let _ = std::fs::write(&path, text);
            }
        }
    }
}

/// Create `themes/` plus `Dark.json`/`Light.json`/`Yahoo.json` from the
/// current built-in palettes on first launch. Existing files are kept.
/// Cheap synchronous file writes; call once at startup.
pub fn ensure_builtins() {
    ensure_builtins_in(&themes_dir());
}

/// All parseable themes in `themes/`, sorted by name. Broken files skipped.
pub fn list() -> Vec<ThemeManifest> {
    list_in(&themes_dir())
}

fn list_in(dir: &std::path::Path) -> Vec<ThemeManifest> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(raw) = std::fs::read_to_string(&path) else {
            continue;
        };
        if let Ok(file) = serde_json::from_str::<ThemeFile>(&raw) {
            if safe_stem(&file.name).is_some() {
                out.push(ThemeManifest::from(&file));
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Load one theme by display name (or file stem). `None` on missing,
/// unsafe name, or parse failure.
pub fn load(name: &str) -> Option<ThemeFile> {
    load_in(&themes_dir(), name)
}

fn load_in(dir: &std::path::Path, name: &str) -> Option<ThemeFile> {
    let path = theme_path(dir, name)?;
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<ThemeFile>(&raw).ok()
}

/// Save (create or overwrite) a theme file. `false` on unsafe name or IO error.
pub fn save(file: &ThemeFile) -> bool {
    save_in(&themes_dir(), file)
}

fn save_in(dir: &std::path::Path, file: &ThemeFile) -> bool {
    let Some(path) = theme_path(dir, &file.name) else {
        return false;
    };
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    match serde_json::to_string_pretty(file) {
        Ok(text) => std::fs::write(path, text).is_ok(),
        Err(_) => false,
    }
}

/// Delete a community theme file. Built-ins (`Dark`/`Light`/`Yahoo`) are
/// protected; returns `false` for those, unsafe names, or IO errors.
pub fn delete(name: &str) -> bool {
    delete_in(&themes_dir(), name)
}

fn delete_in(dir: &std::path::Path, name: &str) -> bool {
    if is_builtin(name) {
        return false;
    }
    let Some(path) = theme_path(dir, name) else {
        return false;
    };
    std::fs::remove_file(path).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

    fn scratch_dir(tag: &str) -> PathBuf {
        let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "ctdozlite-theme-store-test-{}-{}-{}",
            std::process::id(),
            id,
            tag
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    fn sample_file(name: &str) -> ThemeFile {
        ThemeFile {
            name: name.into(),
            version: "1.0.0".into(),
            author: "test".into(),
            dark: true,
            colors: BTreeMap::from([("primary".into(), "#FF0000".into())]),
            font_ui: "default".into(),
            font_body: "default".into(),
            furniture: "zalo".into(),
        }
    }

    #[test]
    fn test_roundtrip_save_load() {
        let dir = scratch_dir("roundtrip");
        let file = sample_file("MyTheme");
        assert!(save_in(&dir, &file));
        let back = load_in(&dir, "MyTheme").expect("saved theme loads");
        assert_eq!(back.name, "MyTheme");
        assert_eq!(back.version, "1.0.0");
        assert_eq!(back.colors.get("primary").map(String::as_str), Some("#FF0000"));
        assert!(list_in(&dir).iter().any(|m| m.name == "MyTheme"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_corrupt_file_skipped_not_fatal() {
        let dir = scratch_dir("corrupt");
        assert!(save_in(&dir, &sample_file("Good")));
        std::fs::write(dir.join("Broken.json"), "{ not valid json,,,")
            .expect("write corrupt file");
        std::fs::write(dir.join("notes.txt"), "not a theme").expect("write txt");
        let listed = list_in(&dir);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].name, "Good");
        assert!(load_in(&dir, "Broken").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_delete_protects_builtins() {
        let dir = scratch_dir("delete");
        assert!(save_in(&dir, &sample_file("Dark")));
        assert!(save_in(&dir, &sample_file("Custom")));
        assert!(!delete_in(&dir, "Dark"));
        assert!(!delete_in(&dir, "light"));
        assert!(!delete_in(&dir, "YAHOO"));
        assert!(dir.join("Dark.json").exists());
        assert!(delete_in(&dir, "Custom"));
        assert!(!dir.join("Custom.json").exists());
        assert!(!delete_in(&dir, "../evil"));
        assert!(!delete_in(&dir, ""));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_from_file_keeps_yahoo_and_wcag_aa() {
        use crate::gui::theme_palette_from_file_for_test;
        let mut yahoo = crate::gui::builtin_theme_file("Yahoo").expect("yahoo builtin");
        // Unknown keys + bad hex must be ignored, never panic.
        yahoo.colors.insert("no_such_token".into(), "#123456".into());
        yahoo.colors.insert("primary".into(), "not-a-color".into());
        let pal = theme_palette_from_file_for_test(&yahoo);
        assert!(pal.is_yahoo);
        assert!(!pal.is_dark);
        // WCAG AA matrix (copied from gui::theme tests): every pairing >= 4.5:1.
        use crate::gui::contrast_ratio_for_test;
        assert!(contrast_ratio_for_test(pal.primary_fg, pal.primary) >= 4.5);
        assert!(contrast_ratio_for_test(pal.text_primary, pal.bg_app) >= 4.5);
        assert!(contrast_ratio_for_test(pal.text_primary, pal.bg_elevated) >= 4.5);
        assert!(contrast_ratio_for_test(pal.text_secondary, pal.bg_chat_canvas) >= 4.5);
        assert!(contrast_ratio_for_test(pal.text_muted, pal.bg_chat_canvas) >= 4.5);
        assert!(contrast_ratio_for_test(pal.text_muted, pal.bg_elevated) >= 4.5);
        assert!(contrast_ratio_for_test(pal.accent_online, pal.bg_elevated) >= 4.5);
        assert!(contrast_ratio_for_test(pal.danger_text, pal.bg_elevated) >= 4.5);
        assert!(contrast_ratio_for_test(pal.warning, pal.bg_elevated) >= 4.5);
        assert!(contrast_ratio_for_test(pal.link_text, pal.bg_chat_canvas) >= 4.5);
        assert!(contrast_ratio_for_test(pal.bubble_out_text, pal.bubble_out_bg) >= 4.5);
        assert!(contrast_ratio_for_test(pal.bubble_out_meta, pal.bubble_out_bg) >= 4.5);
        assert!(contrast_ratio_for_test(pal.bubble_in_text, pal.bubble_in_bg) >= 4.5);
        assert!(contrast_ratio_for_test(pal.bubble_in_meta, pal.bubble_in_bg) >= 4.5);
    }

    #[test]
    fn test_builtins_generate_three_files() {
        let dir = scratch_dir("builtins");
        ensure_builtins_in(&dir);
        for name in ["Dark.json", "Light.json", "Yahoo.json"] {
            let raw = std::fs::read_to_string(dir.join(name)).expect("builtin exists");
            let file: ThemeFile = serde_json::from_str(&raw).expect("builtin parses");
            assert!(!file.colors.is_empty());
        }
        let dark: ThemeFile = serde_json::from_str(
            &std::fs::read_to_string(dir.join("Dark.json")).expect("dark"),
        )
        .expect("dark parses");
        assert!(dark.dark);
        let light: ThemeFile = serde_json::from_str(
            &std::fs::read_to_string(dir.join("Light.json")).expect("light"),
        )
        .expect("light parses");
        assert!(!light.dark);
        // Deleting a builtin file regenerates it on next ensure.
        std::fs::remove_file(dir.join("Dark.json")).expect("remove dark");
        ensure_builtins_in(&dir);
        assert!(dir.join("Dark.json").exists());
        // Existing community file is never overwritten.
        let custom = sample_file("Dark2");
        assert!(save_in(&dir, &custom));
        ensure_builtins_in(&dir);
        let kept = load_in(&dir, "Dark2").expect("custom kept");
        assert_eq!(kept.colors.get("primary").map(String::as_str), Some("#FF0000"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
