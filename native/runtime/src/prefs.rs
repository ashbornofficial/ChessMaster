//! Persisted desktop user preferences stored atomically as `prefs.json`.
//! Corrupt or missing files fall back safely to defaults without blocking startup.

use serde_json::{json, Value};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preferences {
    pub monitor_index: Option<usize>,
    pub overlay_enabled: bool,
    pub adaptive_depth: bool,
    pub show_mini_board: bool,
    pub multipv: u32,
    pub blunder_threshold: i32,
    pub threat_radar: bool,
    pub voice_coach: bool,
    pub cloud_eval: bool,
    pub clipboard_watch: bool,
    pub capture_backend: String,
    pub syzygy_path: Option<String>,
    pub custom_hotkeys: [String; 3],
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            monitor_index: None,
            overlay_enabled: false,
            adaptive_depth: false,
            show_mini_board: true,
            multipv: 1,
            blunder_threshold: 300,
            threat_radar: false,
            voice_coach: false,
            cloud_eval: false,
            clipboard_watch: false,
            capture_backend: "gdi".into(),
            syzygy_path: None,
            custom_hotkeys: [
                "Alt+Shift+P".into(),
                "Alt+Shift+A".into(),
                "Alt+Shift+S".into(),
            ],
        }
    }
}

impl Preferences {
    pub fn to_json(&self) -> Value {
        json!({
            "monitor_index": self.monitor_index,
            "overlay_enabled": self.overlay_enabled,
            "adaptive_depth": self.adaptive_depth,
            "show_mini_board": self.show_mini_board,
            "multipv": self.multipv,
            "blunder_threshold": self.blunder_threshold,
            "threat_radar": self.threat_radar,
            "voice_coach": self.voice_coach,
            "cloud_eval": self.cloud_eval,
            "clipboard_watch": self.clipboard_watch,
            "capture_backend": self.capture_backend,
            "syzygy_path": self.syzygy_path,
            "custom_hotkeys": self.custom_hotkeys,
        })
    }

    pub fn from_json(value: &Value) -> Self {
        let mut prefs = Self::default();
        if let Some(v) = value.get("monitor_index") {
            prefs.monitor_index = if v.is_null() {
                None
            } else {
                v.as_u64().filter(|&n| n < 32).map(|n| n as usize)
            };
        }
        if let Some(v) = value.get("overlay_enabled").and_then(Value::as_bool) {
            prefs.overlay_enabled = v;
        }
        if let Some(v) = value.get("adaptive_depth").and_then(Value::as_bool) {
            prefs.adaptive_depth = v;
        }
        if let Some(v) = value.get("show_mini_board").and_then(Value::as_bool) {
            prefs.show_mini_board = v;
        }
        if let Some(v) = value.get("multipv").and_then(Value::as_u64) {
            prefs.multipv = v.clamp(1, 3) as u32;
        }
        if let Some(v) = value.get("blunder_threshold").and_then(Value::as_i64) {
            prefs.blunder_threshold = v.clamp(100, 600) as i32;
        }
        if let Some(v) = value.get("threat_radar").and_then(Value::as_bool) {
            prefs.threat_radar = v;
        }
        if let Some(v) = value.get("voice_coach").and_then(Value::as_bool) {
            prefs.voice_coach = v;
        }
        if let Some(v) = value.get("cloud_eval").and_then(Value::as_bool) {
            prefs.cloud_eval = v;
        }
        if let Some(v) = value.get("clipboard_watch").and_then(Value::as_bool) {
            prefs.clipboard_watch = v;
        }
        if let Some(v) = value.get("capture_backend").and_then(Value::as_str) {
            if matches!(v, "gdi" | "dxgi" | "wgc") {
                prefs.capture_backend = v.to_owned();
            }
        }
        if let Some(v) = value.get("syzygy_path") {
            prefs.syzygy_path = v.as_str().filter(|s| !s.is_empty()).map(str::to_owned);
        }
        if let Some(arr) = value.get("custom_hotkeys").and_then(Value::as_array) {
            if arr.len() == 3 {
                for (i, item) in arr.iter().enumerate() {
                    if let Some(text) = item.as_str().filter(|s| !s.is_empty() && s.len() <= 32) {
                        prefs.custom_hotkeys[i] = text.to_owned();
                    }
                }
            }
        }
        prefs
    }
}

pub fn prefs_path() -> Option<PathBuf> {
    if cfg!(windows) {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let portable = dir.join("prefs.json");
                if portable.is_file() {
                    return Some(portable);
                }
            }
        }
    }
    crate::resources::user_data_directory()
        .ok()
        .map(|d| d.join("prefs.json"))
}

pub fn load_from(path: &Path) -> Preferences {
    let Ok(bytes) = fs::read(path) else {
        return Preferences::default();
    };
    if bytes.len() > 64 * 1024 {
        return Preferences::default();
    }
    serde_json::from_slice::<Value>(&bytes)
        .map(|v| Preferences::from_json(&v))
        .unwrap_or_default()
}

pub fn save_to(path: &Path, prefs: &Preferences) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.part");
    let data = serde_json::to_vec_pretty(&prefs.to_json()).map_err(|e| e.to_string())?;
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&tmp)
        .map_err(|e| e.to_string())?;
    file.write_all(&data)
        .and_then(|_| file.sync_all())
        .map_err(|e| {
            let _ = fs::remove_file(&tmp);
            e.to_string()
        })?;
    drop(file);
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        e.to_string()
    })
}

pub fn load() -> Preferences {
    prefs_path().map(|p| load_from(&p)).unwrap_or_default()
}

pub fn save(prefs: &Preferences) -> Result<(), String> {
    let path = prefs_path().ok_or("No writable location for preferences")?;
    save_to(&path, prefs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_clamps_preferences() {
        let dir = std::env::temp_dir().join(format!("chesspilot-prefs-{}", std::process::id()));
        let path = dir.join("prefs.json");
        let prefs = Preferences {
            monitor_index: Some(1),
            overlay_enabled: true,
            adaptive_depth: true,
            show_mini_board: false,
            multipv: 3,
            blunder_threshold: 250,
            ..Preferences::default()
        };
        save_to(&path, &prefs).unwrap();
        assert_eq!(load_from(&path), prefs);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn clamps_out_of_range_values() {
        let parsed = Preferences::from_json(&json!({
            "multipv": 99,
            "blunder_threshold": 5000,
            "monitor_index": 99
        }));
        assert_eq!(parsed.multipv, 3);
        assert_eq!(parsed.blunder_threshold, 600);
        assert_eq!(parsed.monitor_index, None);
    }
}
