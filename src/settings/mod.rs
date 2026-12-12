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
    pub auto_open_download: bool,
    // --- Prywatność i dane (0.4) ---
    pub remember_history: bool,
    pub save_passwords: bool,
    pub offer_save_password: bool,
    pub autofill_logins: bool,
    pub persist_logins: bool,
    pub restore_session: bool,
    pub ask_before_closing_tabs: bool,
    pub clear_data_on_exit: bool,
    pub show_bookmark_bar: bool,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub blocked_login_origins: Vec<String>,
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
            auto_open_download: false,
            remember_history: true,
            save_passwords: true,
            offer_save_password: true,
            autofill_logins: true,
            persist_logins: true,
            restore_session: true,
            ask_before_closing_tabs: false,
            clear_data_on_exit: false,
            show_bookmark_bar: true,
            language: "pl".to_string(),
            blocked_login_origins: Vec::new(),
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

    pub fn export_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| e.to_string())
    }

    pub fn import_json(db: &Db, text: &str) -> Result<Settings, String> {
        let parsed: Settings =
            serde_json::from_str(text).map_err(|e| format!("Nieprawidłowy plik ustawień: {e}"))?;
        parsed.save(db);
        Ok(parsed)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urlencoding_escapes_spaces_and_unicode() {
        assert_eq!(urlencoding("hello world"), "hello%20world");
        assert_eq!(urlencoding("a+b"), "a%2Bb");
        assert_eq!(urlencoding("zażółć"), "za%C5%BC%C3%B3%C5%82%C4%87");
        assert_eq!(urlencoding("-_.~"), "-_.~");
    }

    #[test]
    fn search_url_engines() {
        let mut s = Settings::default();
        s.search_engine = "google".to_string();
        assert!(s.search_url("test").starts_with("https://www.google.com/search?q=test"));
        s.search_engine = "bing".to_string();
        assert!(s.search_url("test").starts_with("https://www.bing.com/search?q=test"));
        s.search_engine = "duckduckgo".to_string();
        assert!(s.search_url("test").starts_with("https://duckduckgo.com/?q=test"));
    }

    #[test]
    fn settings_roundtrip_json() {
        let s = Settings::default();
        let json = s.export_json().unwrap();
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.theme, s.theme);
        assert_eq!(back.search_engine, s.search_engine);
        assert_eq!(back.auto_open_download, s.auto_open_download);
    }
}
