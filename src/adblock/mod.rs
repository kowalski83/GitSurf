use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use wry::{NewWindowFeatures, NewWindowResponse};

/// GitSurf Shield — stan filtra kosmetycznego (reguły CSS element-hiding).
pub struct Shield {
    pub enabled: AtomicBool,
    pub css: Mutex<String>,
    pub rules_count: AtomicUsize,
    pub blocked: AtomicUsize,
    pub custom_rules: Mutex<Vec<String>>,
    pub last_refresh: Mutex<Option<String>>,
}

impl Shield {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled: AtomicBool::new(enabled),
            css: Mutex::new(String::new()),
            rules_count: AtomicUsize::new(0),
            blocked: AtomicUsize::new(0),
            custom_rules: Mutex::new(Vec::new()),
            last_refresh: Mutex::new(None),
        }
    }

    /// Ładuje własne reguły użytkownika (selector{display:none}).
    pub fn load_custom_rules(&self, rules: &[String]) {
        *self.custom_rules.lock().unwrap() = rules.to_vec();
    }

    pub fn add_custom_rule(&self, selector: &str) {
        let mut rules = self.custom_rules.lock().unwrap();
        if !rules.iter().any(|r| r == selector) {
            rules.push(selector.to_string());
        }
    }

    pub fn remove_custom_rule(&self, selector: &str) {
        let mut rules = self.custom_rules.lock().unwrap();
        rules.retain(|r| r != selector);
    }

    /// Skrypt wstrzykiwany do stron: dodaje <style> z regułami kosmetycznymi.
    pub fn inject_script(&self) -> String {
        let mut css = self.css.lock().unwrap().clone();
        for sel in self.custom_rules.lock().unwrap().iter() {
            css.push_str(sel);
            css.push_str("{display:none!important}\n");
        }
        if css.is_empty() {
            return String::new();
        }
        let css_json = serde_json::to_string(&css).unwrap_or_else(|_| "\"\"".to_string());
        format!(
            r#"(function(){{function inject(){{if(document.getElementById('gitsurf-shield'))return;var st=document.createElement('style');st.id='gitsurf-shield';st.textContent={css_json};(document.head||document.documentElement).appendChild(st);}}if(document.head||document.documentElement){{inject();}}else{{document.addEventListener('DOMContentLoaded',inject);}}}})();"#
        )
    }

    pub fn remove_script() -> &'static str {
        r#"(function(){var st=document.getElementById('gitsurf-shield');if(st)st.remove();})();"#
    }
}

/// Blokada popupów/nowych okien na poziomie WebView2 (new_window_req_handler).
pub fn popup_handler(shield: Arc<Shield>) -> impl Fn(String, NewWindowFeatures) -> NewWindowResponse + Send + Sync {
    move |_url, _features| {
        if shield.enabled.load(Ordering::Relaxed) {
            shield.blocked.fetch_add(1, Ordering::Relaxed);
            NewWindowResponse::Deny
        } else {
            NewWindowResponse::Allow
        }
    }
}

#[derive(Clone, Serialize)]
pub struct ShieldStatus {
    pub enabled: bool,
    pub rules: usize,
    pub blocked: usize,
    pub custom_rules: usize,
    pub rules_list: Vec<String>,
    pub last_refresh: Option<String>,
    pub note: String,
}

impl Shield {
    pub fn status(&self) -> ShieldStatus {
        fn log(msg: &str) {
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(crate::database::data_dir().join("ipc.log"))
            {
                use std::io::Write;
                let _ = writeln!(f, "[shield.status] {msg}");
            }
        }
        log("enter");
        let enabled = self.enabled.load(Ordering::Relaxed);
        let rules = self.rules_count.load(Ordering::Relaxed);
        let blocked = self.blocked.load(Ordering::Relaxed);
        log("atomics ok");
        let custom_len = self.custom_rules.lock().unwrap().len();
        log("custom len ok");
        let rules_list = self.custom_rules.lock().unwrap().clone();
        log("rules list ok");
        let last_refresh = self.last_refresh.lock().unwrap().clone();
        log("last refresh ok");
        ShieldStatus {
            enabled,
            rules,
            blocked,
            custom_rules: custom_len,
            rules_list,
            last_refresh,
            note: "Blokada popupów i filtrów kosmetycznych (EasyList). Blokada żądań sieciowych wymaga API WebView2 WebResourceRequested, niedostępnego w wry 0.53."
                .to_string(),
        }
    }
}

/// Pobiera EasyList + EasyPrivacy i buduje CSS z reguł element-hiding (##).
pub async fn refresh_filters(client: &reqwest::Client, cache_dir: &std::path::Path) -> Result<(String, usize), String> {
    let _ = std::fs::create_dir_all(cache_dir);
    let mut selectors: Vec<String> = Vec::new();

    for url in [
        "https://easylist.to/easylist/easylist.txt",
        "https://easylist.to/easylist/easyprivacy.txt",
    ] {
        let text = client
            .get(url)
            .timeout(std::time::Duration::from_secs(30))
            .send()
            .await
            .map_err(|e| format!("Pobieranie {url}: {e}"))?
            .text()
            .await
            .map_err(|e| e.to_string())?;
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('!') || line.starts_with("@@") {
                continue;
            }
            if let Some(pos) = line.find("##") {
                let sel = line[pos + 2..].trim();
                if is_valid_cosmetic(sel) {
                    selectors.push(sel.to_string());
                }
            }
        }
    }

    selectors.sort();
    selectors.dedup();
    let count = selectors.len();
    let mut css = String::with_capacity(count * 40);
    for sel in selectors.iter().take(6000) {
        css.push_str(sel);
        css.push_str("{display:none!important}\n");
    }

    let cache = cache_dir.join("shield.css");
    let _ = std::fs::write(&cache, &css);
    let _ = std::fs::write(cache_dir.join("shield.meta"), chrono_like_now());
    Ok((css, count))
}

pub fn load_cached(cache_dir: &std::path::Path) -> Option<(String, usize)> {
    let css = std::fs::read_to_string(cache_dir.join("shield.css")).ok()?;
    if css.is_empty() {
        return None;
    }
    let count = css.lines().count();
    Some((css, count))
}

fn is_valid_cosmetic(sel: &str) -> bool {
    if sel.is_empty() || sel.len() > 200 {
        return false;
    }
    if sel.contains("##") || sel.contains("://") || sel.contains("{") {
        return false;
    }
    let first = sel.chars().next().unwrap_or(' ');
    first == '.' || first == '#' || first == '[' || first.is_ascii_alphabetic()
}

fn chrono_like_now() -> String {
    // znacznik czasu bez zależności chrono
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cosmetic_valid_selectors() {
        assert!(is_valid_cosmetic(".ad-banner"));
        assert!(is_valid_cosmetic("#ads"));
        assert!(is_valid_cosmetic("div[class^='sponsored']"));
        assert!(is_valid_cosmetic("[data-ad]"));
    }

    #[test]
    fn cosmetic_rejects_invalid() {
        assert!(!is_valid_cosmetic(""));
        assert!(!is_valid_cosmetic("##.double"));
        assert!(!is_valid_cosmetic("https://example.com##.ad"));
        assert!(!is_valid_cosmetic("{bad}"));
        assert!(!is_valid_cosmetic(&"x".repeat(201)));
    }

    #[test]
    fn shield_custom_rules_add_remove() {
        let s = Shield::new(true);
        s.add_custom_rule(".moj-reklam");
        s.add_custom_rule(".moj-reklam"); // duplikat
        assert_eq!(s.custom_rules.lock().unwrap().len(), 1);
        s.remove_custom_rule(".moj-reklam");
        assert!(s.custom_rules.lock().unwrap().is_empty());
    }
}
