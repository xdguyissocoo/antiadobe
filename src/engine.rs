use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub theme: String,
    pub grid_snap: bool,
    pub keyboard_shortcuts: bool,
    pub last_used_tool: String,
    pub version: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "light".to_string(),
            grid_snap: true,
            keyboard_shortcuts: true,
            last_used_tool: "select".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }
}

pub struct CreativeEngine {
    pub settings: Settings,
    pub history: Vec<String>,
    pub tools_active: usize,
}

impl CreativeEngine {
    pub fn new(data_dir: &str) -> Self {
        let dir = PathBuf::from(data_dir);
        let settings = Self::read_json(&dir.join("settings.json"))
            .map(|s| serde_json::from_str::<Settings>(&s).unwrap_or_default())
            .unwrap_or_default();
        let history = if dir.join("history.json").exists() {
            Self::read_json(&dir.join("history.json"))
                .map(|s| serde_json::from_str::<Vec<String>>(&s).unwrap_or_default())
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        Self {
            settings,
            history,
            tools_active: 0,
        }
    }

    fn read_json(path: &PathBuf) -> Option<String> {
        std::fs::read_to_string(path).ok().filter(|s| !s.is_empty())
    }

    pub fn save_settings(&self) -> bool {
        let dir = std::env::temp_dir().join("antiadobe");
        if let Ok(s) = serde_json::to_string_pretty(&self.settings) {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(&dir.join("settings.json"), &s);
            true
        } else {
            false
        }
    }

    pub fn update_setting(&mut self, key: &str, value: &serde_json::Value) -> bool {
        let ok = match key {
            "theme" => {
                self.settings.theme = value.as_str().unwrap_or("light").to_string();
                true
            }
            "grid_snap" => {
                self.settings.grid_snap = value.as_bool().unwrap_or(true);
                true
            }
            "keyboard_shortcuts" => {
                self.settings.keyboard_shortcuts = value.as_bool().unwrap_or(true);
                true
            }
            _ => false,
        };
        if ok {
            self.save_settings();
        }
        ok
    }

    pub fn reset_settings(&mut self) {
        self.settings = Settings::default();
        self.save_settings();
    }

    pub fn resolve_tool(&self, input: &str) -> String {
        let q = input.trim();
        if q.is_empty() {
            return r#"{"tool": "select", "mode": "normal"}"#.to_string();
        }
        if q.starts_with("rust://") {
            return format!(r#"{{"tool": "{}", "mode": "internal"}}"#, q).to_string();
        }
        // Tool selection based on input
        let tool = if q.contains("brush") || q.contains("paint") || q.contains("pixel") {
            "brush"
        } else if q.contains("vector") || q.contains("shape") || q.contains("path") {
            "vector"
        } else if q.contains("video") || q.contains("clip") || q.contains("timeline") {
            "video"
        } else if q.contains("text") || q.contains("type") || q.contains("font") {
            "text"
        } else if q.contains("export") || q.contains("save") || q.contains("pdf") {
            "export"
        } else {
            "select"
        };
        format!(r#"{{"tool": "{}", "mode": "normal"}}"#, tool).to_string()
    }

    // Video timeline operations
    pub fn seek_to(&mut self, position_ms: u64) -> String {
        // Simulate seeking to position in video
        let pos = if position_ms > 3600000 { 3600000 } else { position_ms };
        self.settings.last_used_tool = "video".to_string();
        self.save_settings();
        format!(r#"{{"action": "seek", "position": {}"#, pos).to_string()
    }

    pub fn toggle_playpause(&mut self) -> String {
        self.settings.last_used_tool = "video".to_string();
        self.save_settings();
        r#"{"action": "toggle_play"}"#.to_string()
    }

    pub fn set_volume(&mut self, volume: f32) -> String {
        let v = if volume > 1.0 { 1.0 } else { volume.min(0.0) };
        self.settings.last_used_tool = "video".to_string();
        self.save_settings();
        format!(r#"{{"action": "set_volume", "volume": {}"#, v).to_string()
    }

    pub fn add_cut(&mut self, start_ms: u64, end_ms: u64) -> String {
        self.settings.last_used_tool = "video".to_string();
        self.save_settings();
        format!(r#"{{"action": "cut", "start": {}, "end": {}}}"#, start_ms, end_ms).to_string()
    }

    pub fn export_frame(&self, timestamp_ms: u64) -> String {
        format!(r#"{{"action": "export_frame", "timestamp": {}"#, timestamp_ms).to_string()
    }
}