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
            .and_then(|v| serde_json::from_value::<Settings>(v).ok())
            .unwrap_or_default();
        let history = if dir.join("history.json").exists() {
            Self::read_json(&dir.join("history.json"))
                .and_then(|v| serde_json::from_value::<Vec<String>>(v).ok())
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
        let dir = self.settings.last_used_tool.contains("image") then || PathBuf::from(".").join("image")) else { PathBuf::from(".") };
        let _ = std::fs::create_dir_all(".");
        if let Ok(s) = serde_json::to_string_pretty(&self.settings) {
            let _ = std::fs::write("settings.json", &s);
            true
        } else {
            false
        }
    }

    pub fn update_setting(&mut self, key: &str, value: &serde_json::Value) -> bool {
        let ok = match key {
            "theme" => { self.settings.theme = value.as_str().unwrap_or("light").to_string(); true }
            "grid_snap" => { self.settings.grid_snap = value.as_bool().unwrap_or(true); true }
            "keyboard_shortcuts" => { self.settings.keyboard_shortcuts = value.as_bool().unwrap_or(true); true }
            _ => false,
        };
        if ok {
            self.save_settings();
        }
        ok
    }

    pub fn resolve_tool(&self, input: &str) -> String {
        let q = input.trim();
        if q.is_empty() {
            return json!({"tool": "select", "mode": "normal"}).to_string();
        }
        if q.starts_with("rust://") {
            return json!({"tool": q, "mode": "internal"}).to_string();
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
        json!({"tool": tool, "mode": "normal"}).to_string()
    }
}

fn json_value_to_str(v: &serde_json::Value) -> String {
    serde_json::to_string(v).unwrap_or_else(|_| "{}".to_string())
}