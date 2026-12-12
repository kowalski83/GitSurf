use crate::database::{default_downloads_dir, Db};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
    pub search_engine: String,
    pub download_dir: String,
    pub homepage: String,
    pub accent: String,
    pub shield_enabled: bool,
    pub launch_at_startup: bool,
    pub clear_history_on_exit: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            search_engine: "google".to_string(),
            download_dir: default_downloads_dir().to_string_lossy().to_string(),
            homepage: String::new(),
            accent: String::new(),
            shield_enabled: true,
            launch_at_startup: false,
            clear_history_on_exit: false,
        }
    }
}

impl Settings {
    pub fn load(db: &Db) -> Self {
        let mut s = Settings::default();
        if let Some(raw) = db.setting_get("settings") {
            if let Ok(parsed) = serde_json::from_str::<Settings>(&raw) {
                s = parsed;
            }
        }
        if s.download_dir.is_empty() {
            s.download_dir = default_downloads_dir().to_string_lossy().to_string();
        }
        s
    }

    pub fn save(&self, db: &Db) {
        if let Ok(raw) = serde_json::to_string(self) {
            db.setting_set("settings", &raw);
        }
    }

    pub fn search_url(&self, query: &str) -> String {
        let q = urlencoding(query);
        match self.search_engine.as_str() {
            "bing" => format!("https://www.bing.com/search?q={q}"),
            "duckduckgo" => format!("https://duckduckgo.com/?q={q}"),
            _ => format!("https://www.google.com/search?q={q}"),
        }
    }
}

pub fn urlencoding(value: &str) -> String {
    value
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}
