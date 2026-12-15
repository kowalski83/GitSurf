use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use wry::{NewWindowFeatures, NewWindowResponse};

#[cfg(windows)]
mod net_win;
#[cfg(windows)]
pub use net_win::attach_net_filter;
#[cfg(not(windows))]
pub fn attach_net_filter(_webview: &wry::WebView, _shield: Arc<Shield>) -> Result<(), String> {
    Ok(())
}

/// GitSurf Shield — stan filtra kosmetycznego (reguły CSS element-hiding)
/// oraz filtra żądań sieciowych (WebResourceRequested WebView2).
pub struct Shield {
    pub enabled: AtomicBool,
    pub css: Mutex<String>,
    pub rules_count: AtomicUsize,
    pub blocked: AtomicUsize,
    pub custom_rules: Mutex<Vec<String>>,
    pub last_refresh: Mutex<Option<String>>,
    /// Skompilowany filtr reguł sieciowych (EasyList/EasyPrivacy/AdGuard).
    pub net: RwLock<NetworkFilter>,
    /// Licznik zablokowanych żądań sieciowych.
    pub net_blocked: AtomicUsize,
    /// Dostępne listy filtrów i ich stan.
    pub lists: Mutex<Vec<FilterList>>,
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
            net: RwLock::new(NetworkFilter::empty()),
            net_blocked: AtomicUsize::new(0),
            lists: Mutex::new(default_filter_lists()),
        }
    }

    /// Włącza/wyłącza listę filtrów po nazwie. Zwraca nowy stan.
    pub fn toggle_list(&self, name: &str) -> Option<bool> {
        let mut lists = self.lists.lock().unwrap();
        let list = lists.iter_mut().find(|l| l.name == name)?;
        list.enabled = !list.enabled;
        Some(list.enabled)
    }

    /// Nazwy włączonych list (do zapisu w ustawieniach).
    pub fn enabled_list_names(&self) -> Vec<String> {
        self.lists
            .lock()
            .unwrap()
            .iter()
            .filter(|l| l.enabled)
            .map(|l| l.name.clone())
            .collect()
    }

    /// Odtwarza filtr sieciowy z cache na dysku (po zmianie list).
    pub fn rebuild_net_from_cache(&self, cache_dir: &std::path::Path) {
        let enabled: Vec<String> = self.enabled_list_names();
        let filter = load_net_filter(cache_dir, &enabled);
        *self.net.write().unwrap() = filter;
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
#[allow(dead_code)]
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
    pub net_rules: usize,
    pub net_blocked: usize,
    pub lists: Vec<FilterList>,
    pub note: String,
}

impl Shield {
    pub fn status(&self) -> ShieldStatus {
        crate::utils::ipc_log("[shield.status] enter");
        let enabled = self.enabled.load(Ordering::Relaxed);
        let rules = self.rules_count.load(Ordering::Relaxed);
        let blocked = self.blocked.load(Ordering::Relaxed);
        let custom_len = self.custom_rules.lock().unwrap().len();
        let rules_list = self.custom_rules.lock().unwrap().clone();
        let last_refresh = self.last_refresh.lock().unwrap().clone();
        let net_rules = self.net.read().unwrap().count;
        let net_blocked = self.net_blocked.load(Ordering::Relaxed);
        let lists = self.lists.lock().unwrap().clone();
        ShieldStatus {
            enabled,
            rules,
            blocked,
            custom_rules: custom_len,
            rules_list,
            last_refresh,
            net_rules,
            net_blocked,
            lists,
            note: "Blokada popupów, filtrów kosmetycznych i żądań sieciowych (WebView2 WebResourceRequested). Obsługiwany podzbiór składni ABP: ||, |, ^, *, @@, $domain, $third-party, $important, $match-case i typy zasobów (script, image, stylesheet, font, media, document, xmlhttprequest, websocket, ping, csp, object, subdocument, popup)."
                .to_string(),
        }
    }
}

/// Lista filtrów Shield (nazwa, klucz pliku cache, URL).
pub const FILTER_LISTS: &[(&str, &str, &str)] = &[
    ("EasyList", "easylist", "https://easylist.to/easylist/easylist.txt"),
    ("EasyPrivacy", "easyprivacy", "https://easylist.to/easylist/easyprivacy.txt"),
    ("AdGuard Base", "adguard_base", "https://filters.adtidy.org/extension/ublock/filters/2_without_easylist.txt"),
    ("AdGuard Tracking Protection", "adguard_tp", "https://filters.adtidy.org/extension/ublock/filters/3.txt"),
];

#[derive(Clone, Serialize)]
pub struct FilterList {
    pub name: String,
    pub key: String,
    pub url: String,
    pub enabled: bool,
    pub rules: usize,
}

pub fn default_filter_lists() -> Vec<FilterList> {
    FILTER_LISTS
        .iter()
        .map(|(name, key, url)| FilterList {
            name: name.to_string(),
            key: key.to_string(),
            url: url.to_string(),
            enabled: true,
            rules: 0,
        })
        .collect()
}

/// Odtwarza stan list z zapisanego ustawienia (lista nazw rozdzielonych przecinkami).
/// Gdy brak zapisu — wszystkie włączone.
pub fn lists_from_setting(saved: Option<String>) -> Vec<FilterList> {
    let mut lists = default_filter_lists();
    if let Some(raw) = saved {
        let enabled: Vec<&str> = raw.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
        if !enabled.is_empty() {
            for l in lists.iter_mut() {
                l.enabled = enabled.iter().any(|n| *n == l.name);
            }
        }
    }
    lists
}

/// Pobiera włączone listy filtrów i buduje CSS (reguły ##) oraz filtr
/// żądań sieciowych. Zwraca (css, liczba reguł kosmetycznych, NetworkFilter).
pub async fn refresh_filters(
    client: &reqwest::Client,
    cache_dir: &std::path::Path,
    lists: &[FilterList],
) -> Result<(String, usize, NetworkFilter), String> {
    let _ = std::fs::create_dir_all(cache_dir);
    let mut selectors: Vec<String> = Vec::new();
    let mut net_rules: Vec<NetRule> = Vec::new();
    let mut per_list_counts: Vec<(String, usize)> = Vec::new();

    for list in lists.iter().filter(|l| l.enabled) {
        let text = client
            .get(&list.url)
            .timeout(std::time::Duration::from_secs(30))
            .send()
            .await
            .map_err(|e| format!("Pobieranie {} ({}): {e}", list.name, list.url))?
            .text()
            .await
            .map_err(|e| e.to_string())?;
        let mut net_lines: Vec<String> = Vec::new();
        let mut list_net = 0usize;
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('!') || line.starts_with("[Adblock") {
                continue;
            }
            if let Some(pos) = line.find("##") {
                let sel = line[pos + 2..].trim();
                if is_valid_cosmetic(sel) {
                    selectors.push(sel.to_string());
                }
                continue;
            }
            if let Some(rule) = parse_network_rule(line) {
                net_lines.push(line.to_string());
                net_rules.push(rule);
                list_net += 1;
            }
        }
        // Cache reguł sieciowych per lista (do odbudowy po przełączeniu).
        let _ = std::fs::write(
            cache_dir.join(format!("{}.net", list.key)),
            net_lines.join("\n"),
        );
        per_list_counts.push((list.key.clone(), list_net));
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
    // Zapisz liczniki reguł per lista do pliku meta (odczytywane przy starcie).
    let meta = per_list_counts
        .iter()
        .map(|(k, n)| format!("{k}={n}"))
        .collect::<Vec<_>>()
        .join("\n");
    let _ = std::fs::write(cache_dir.join("shield.netmeta"), meta);

    let filter = NetworkFilter::build(net_rules);
    Ok((css, count, filter))
}

/// Ładuje filtr sieciowy z cache per-list (.net) dla włączonych list.
pub fn load_net_filter(cache_dir: &std::path::Path, enabled_names: &[String]) -> NetworkFilter {
    let enabled: Vec<&str> = enabled_names.iter().map(|s| s.as_str()).collect();
    let mut rules: Vec<NetRule> = Vec::new();
    for (name, key, _) in FILTER_LISTS {
        if !enabled.iter().any(|e| *e == *name) {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(cache_dir.join(format!("{key}.net"))) {
            for line in text.lines() {
                if let Some(rule) = parse_network_rule(line.trim()) {
                    rules.push(rule);
                }
            }
        }
    }
    NetworkFilter::build(rules)
}

/// Liczniki reguł sieciowych per lista z ostatniego refreshu (shield.netmeta).
pub fn load_net_counts(cache_dir: &std::path::Path) -> HashMap<String, usize> {
    let mut out = HashMap::new();
    if let Ok(text) = std::fs::read_to_string(cache_dir.join("shield.netmeta")) {
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=') {
                if let Ok(n) = v.parse::<usize>() {
                    out.insert(k.to_string(), n);
                }
            }
        }
    }
    out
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

// ===================== Filtr żądań sieciowych (ABP subset) =====================

/// Typy kontekstów zasobów (odpowiednik COREWEBVIEW2_WEB_RESOURCE_CONTEXT).
pub const CT_DOCUMENT: u32 = 1 << 0;
pub const CT_STYLESHEET: u32 = 1 << 1;
pub const CT_IMAGE: u32 = 1 << 2;
pub const CT_MEDIA: u32 = 1 << 3;
pub const CT_FONT: u32 = 1 << 4;
pub const CT_SCRIPT: u32 = 1 << 5;
pub const CT_XHR: u32 = 1 << 6;
pub const CT_WEBSOCKET: u32 = 1 << 7;
pub const CT_PING: u32 = 1 << 8;
pub const CT_OBJECT: u32 = 1 << 9;
pub const CT_MANIFEST: u32 = 1 << 11;
pub const CT_TEXTTRACK: u32 = 1 << 12;
pub const CT_CSP: u32 = 1 << 13;
pub const CT_SXG: u32 = 1 << 14;
pub const CT_OTHER: u32 = 1 << 15;
pub const CT_ALL: u32 = u32::MAX;

/// Pojedyncza reguła sieciowa (podzbiór składni Adblock Plus / EasyList).
#[derive(Clone, Debug)]
pub struct NetRule {
    pub exception: bool,
    /// Wzorzec po normalizacji (bez @@ i opcji; zmałe litery gdy !match_case).
    pub pattern: String,
    /// Bitmask typów zasobów, których dotyczy reguła.
    pub kinds: u32,
    /// $third-party: Some(true)=tylko 3rd party, Some(false)=tylko 1st party.
    pub third_party: Option<bool>,
    /// $domain=host1|~host2 — dozwolone/wykluczone hosty strony.
    pub domains: Vec<(String, bool)>,
    pub important: bool,
    pub match_case: bool,
    /// Najdłuższy literał w wzorcu (musi wystąpić w URL) — prefiltr.
    literal: String,
}

/// Skompilowany filtr: reguły z `||` indeksowane po domenie + reguły generyczne.
#[derive(Debug)]
pub struct NetworkFilter {
    domain_rules: HashMap<String, Vec<NetRule>>,
    domain_exceptions: HashMap<String, Vec<NetRule>>,
    generic: Vec<NetRule>,
    generic_exceptions: Vec<NetRule>,
    pub count: usize,
}

impl NetworkFilter {
    pub fn empty() -> Self {
        Self {
            domain_rules: HashMap::new(),
            domain_exceptions: HashMap::new(),
            generic: Vec::new(),
            generic_exceptions: Vec::new(),
            count: 0,
        }
    }

    pub fn build(rules: Vec<NetRule>) -> Self {
        let mut f = Self::empty();
        f.count = rules.len();
        for rule in rules {
            let map = if rule.exception {
                &mut f.domain_exceptions
            } else {
                &mut f.domain_rules
            };
            let generic = if rule.exception {
                &mut f.generic_exceptions
            } else {
                &mut f.generic
            };
            match domain_key(&rule.pattern) {
                Some(key) => map.entry(key).or_default().push(rule),
                None => generic.push(rule),
            }
        }
        f
    }

    /// Czy żądanie `url` (kontekst `context` = jeden bit CT_*) ma być zablokowane.
    /// `third_party` — czy żądanie pochodzi z innej strony (wg referera).
    /// `page_host` — host strony wywołującej (do opcji `$domain=`).
    pub fn is_blocked(
        &self,
        url: &str,
        context: u32,
        third_party: bool,
        page_host: &str,
    ) -> bool {
        if self.count == 0 {
            return false;
        }
        let url_lc = url.to_lowercase();
        let host = url_host(&url_lc).to_string();
        let mut exc = false;
        let mut exc_imp = false;
        let mut blk = false;
        let mut blk_imp = false;

        let mut check = |rule: &NetRule| {
            if rule.kinds & context == 0 {
                return;
            }
            if let Some(tp) = rule.third_party {
                if tp != third_party {
                    return;
                }
            }
            if !rule.domains.is_empty() && !domain_option_match(&rule.domains, page_host) {
                return;
            }
            if !rule_matches(rule, url, &url_lc) {
                return;
            }
            if rule.exception {
                if rule.important {
                    exc_imp = true;
                } else {
                    exc = true;
                }
            } else if rule.important {
                blk_imp = true;
            } else {
                blk = true;
            }
        };

        for rule in self.generic.iter().chain(self.generic_exceptions.iter()) {
            check(rule);
        }
        for suffix in host_suffixes(&host) {
            if let Some(v) = self.domain_rules.get(&suffix) {
                for rule in v {
                    check(rule);
                }
            }
            if let Some(v) = self.domain_exceptions.get(&suffix) {
                for rule in v {
                    check(rule);
                }
            }
        }

        // Semantyka ABP: wyjątek $important > reguła $important > wyjątek > reguła.
        if exc_imp {
            return false;
        }
        if blk_imp {
            return true;
        }
        if exc {
            return false;
        }
        blk
    }
}

/// Klucz indeksu domeny dla reguł `||domena...` — literał po `||` do pierwszego
/// znaku składni (`*^/?&#=:%|`).
fn domain_key(pattern: &str) -> Option<String> {
    let body = pattern.strip_prefix("||")?;
    let end = body
        .find(|c: char| matches!(c, '*' | '^' | '/' | '?' | '&' | '=' | '#' | ':' | '%'))
        .unwrap_or(body.len());
    let key = &body[..end];
    if key.is_empty() || key.len() > 253 {
        return None;
    }
    Some(key.to_lowercase())
}

/// Wszystkie sufiksy hosta: `a.b.example.com` → [`a.b.example.com`, `b.example.com`, `example.com`, `com`].
fn host_suffixes(host: &str) -> Vec<String> {
    let parts: Vec<&str> = host.split('.').collect();
    let mut out = Vec::with_capacity(parts.len());
    for i in 0..parts.len() {
        out.push(parts[i..].join("."));
    }
    out
}

fn url_host(url: &str) -> &str {
    let after = match url.find("://") {
        Some(i) => &url[i + 3..],
        None => url,
    };
    let end = after
        .find(|c| c == '/' || c == '?' || c == '#' || c == ':')
        .unwrap_or(after.len());
    &after[..end]
}

/// Publiczny dostęp do `url_host` (moduł net_win).
pub fn url_host_pub(url: &str) -> &str {
    url_host(url)
}

/// Przybliżenie "third-party": inny host i żaden nie jest subdomeną drugiego.
/// Brak referera → first-party (konserwatywnie).
pub fn is_third_party(url: &str, referer: Option<&str>) -> bool {
    let Some(r) = referer else { return false };
    let h1 = url_host(url);
    let h2 = url_host(r);
    if h1.is_empty() || h2.is_empty() || h1 == h2 {
        return false;
    }
    !h1.ends_with(&format!(".{h2}")) && !h2.ends_with(&format!(".{h1}"))
}

fn domain_option_match(domains: &[(String, bool)], host: &str) -> bool {
    let mut has_positive = false;
    let mut positive_ok = false;
    for (d, is_allowed) in domains {
        let m = host == d.as_str() || host.ends_with(&format!(".{d}"));
        if *is_allowed {
            has_positive = true;
            if m {
                positive_ok = true;
            }
        } else if m {
            return false; // negowany host — zawsze blokuje dopasowanie
        }
    }
    !has_positive || positive_ok
}

fn rule_matches(rule: &NetRule, url: &str, url_lc: &str) -> bool {
    if !rule.literal.is_empty() {
        let text = if rule.match_case { url } else { url_lc };
        if !text.contains(&rule.literal) {
            return false;
        }
    }
    let text = if rule.match_case { url } else { url_lc };
    pattern_match(&rule.pattern, text)
}

/// Dopasowanie wzorca ABP do URL (niezakotwiczone dopasowanie podciągu).
/// `||` = kotwica domeny, `|` = kotwica początku/końca, `*` = dowolny ciąg,
/// `^` = separator (nie-alfanumeryczny poza _-.% lub koniec stringa).
fn pattern_match(pattern: &str, text: &str) -> bool {
    if let Some(body) = pattern.strip_prefix("||") {
        // Kotwica domeny: host musi być domeną z wzorca lub jej subdomeną.
        let end = body
            .find(|c: char| matches!(c, '*' | '^' | '/' | '?' | '&' | '=' | '#' | ':' | '%'))
            .unwrap_or(body.len());
        let anchor = &body[..end];
        if anchor.is_empty() {
            return false;
        }
        let host = url_host(text);
        if !(host == anchor || host.ends_with(&format!(".{anchor}"))) {
            return false;
        }
        // Reszta wzorca (w tym domena) dopasowywana jako zwykły glob.
        return glob_match(body, text, false, false);
    }
    let (start_anchor, body) = match pattern.strip_prefix('|') {
        Some(b) => (true, b),
        None => (false, pattern),
    };
    let (body, end_anchor) = match body.strip_suffix('|') {
        Some(b) if !b.is_empty() => (b, true),
        _ => (body, false),
    };
    if body.is_empty() {
        return false;
    }
    glob_match(body, text, start_anchor, end_anchor)
}

fn is_separator(c: char) -> bool {
    !(c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.' || c == '%')
}

/// Glob z `*` (dowolny ciąg) i `^` (separator lub koniec). Gdy `start_anchor`,
/// dopasowanie musi zaczynać się od początku tekstu; `end_anchor` — od końca.
fn glob_match(pattern: &str, text: &str, start_anchor: bool, end_anchor: bool) -> bool {
    let pat: Vec<char> = pattern.chars().collect();
    let txt: Vec<char> = text.chars().collect();
    if start_anchor {
        return glob_at(&pat, &txt, end_anchor);
    }
    // Niezakotwiczone: spróbuj każdy początek. Prefiltr literalny już odciął
    // większość reguł, więc koszt jest akceptowalny.
    for i in 0..=txt.len() {
        if glob_at(&pat, &txt[i..], end_anchor) {
            return true;
        }
    }
    false
}

fn glob_at(pat: &[char], text: &[char], end_anchor: bool) -> bool {
    let (mut p, mut t) = (0usize, 0usize);
    let (mut star_p, mut star_t) = (usize::MAX, 0usize);
    while t < text.len() {
        if p < pat.len() {
            let pc = pat[p];
            if pc == '*' {
                star_p = p;
                star_t = t;
                p += 1;
                continue;
            }
            if pc == '^' {
                if is_separator(text[t]) {
                    p += 1;
                    t += 1;
                    continue;
                }
            } else if pc == text[t] {
                p += 1;
                t += 1;
                continue;
            }
        } else {
            // Wzorzec skonsumowany — podciąg dopasowany. Z `end_anchor`
            // dozwolone tylko jeśli `*` może pochłonąć resztę tekstu.
            return !end_anchor || star_p != usize::MAX;
        }
        if star_p != usize::MAX {
            p = star_p + 1;
            star_t += 1;
            t = star_t;
            continue;
        }
        return false;
    }
    // Tekst wyczerpany — `*` i `^` mogą dopasować "koniec".
    while p < pat.len() && (pat[p] == '*' || pat[p] == '^') {
        p += 1;
    }
    p == pat.len()
}

/// Opcje reguły, których Shield nie obsługuje — reguła jest pomijana
/// (bezpieczniej niż nadmierne blokowanie).
fn option_supported(opt: &str) -> bool {
    matches!(
        opt,
        "third-party" | "~third-party" | "important" | "match-case"
            | "document" | "~document" | "subdocument" | "~subdocument"
            | "popup" | "~popup" | "stylesheet" | "~stylesheet"
            | "script" | "~script" | "image" | "~image" | "media" | "~media"
            | "font" | "~font" | "websocket" | "~websocket"
            | "xmlhttprequest" | "~xmlhttprequest" | "object" | "~object"
            | "ping" | "~ping" | "csp" | "~csp" | "all" | "~all"
    ) || opt.starts_with("domain=")
}

fn type_bit(opt: &str) -> Option<u32> {
    Some(match opt {
        "document" | "subdocument" | "popup" => CT_DOCUMENT,
        "stylesheet" => CT_STYLESHEET,
        "image" => CT_IMAGE,
        "media" => CT_MEDIA,
        "font" => CT_FONT,
        "script" => CT_SCRIPT,
        "xmlhttprequest" => CT_XHR,
        "websocket" => CT_WEBSOCKET,
        "ping" => CT_PING,
        "object" => CT_OBJECT,
        "csp" => CT_CSP,
        "all" => CT_ALL,
        _ => return None,
    })
}

/// Parsuje linię z listy filtrów na regułę sieciową.
/// Zwraca None dla komentarzy, reguł kosmetycznych i nieobsługiwanych opcji.
pub fn parse_network_rule(line: &str) -> Option<NetRule> {
    let line = line.trim();
    if line.len() < 2 || line.starts_with('!') || line.starts_with('[') {
        return None;
    }
    // Reguły kosmetyczne i ich wyjątki — obsługiwane osobno (CSS).
    if line.contains("##")
        || line.contains("#@#")
        || line.contains("#?#")
        || line.contains("#$#")
        || line.contains("#%#")
    {
        return None;
    }
    let (exception, rest) = match line.strip_prefix("@@") {
        Some(r) => (true, r),
        None => (false, line),
    };
    let (pat_raw, opts_raw) = match rest.find('$') {
        Some(i) => (&rest[..i], Some(&rest[i + 1..])),
        None => (rest, None),
    };
    let pat_raw = pat_raw.trim();
    if pat_raw.is_empty() || pat_raw == "*" || pat_raw == "||" {
        return None;
    }

    let mut kinds_pos: u32 = 0;
    let mut kinds_neg: u32 = 0;
    let mut any_pos = false;
    let mut third_party = None;
    let mut domains = Vec::new();
    let mut important = false;
    let mut match_case = false;

    if let Some(opts) = opts_raw {
        for opt in opts.split(',') {
            let opt = opt.trim();
            if opt.is_empty() {
                continue;
            }
            if let Some(dom) = opt.strip_prefix("domain=") {
                for d in dom.split('|') {
                    let d = d.trim();
                    if d.is_empty() {
                        continue;
                    }
                    if let Some(neg) = d.strip_prefix('~') {
                        domains.push((neg.to_lowercase(), false));
                    } else {
                        domains.push((d.to_lowercase(), true));
                    }
                }
                continue;
            }
            if !option_supported(opt) {
                // Nieobsługiwana opcja (replace=, csp= w nietypowej formie,
                // webrtc, webbundle, method=, itp.) — pomiń regułę.
                return None;
            }
            match opt {
                "third-party" => third_party = Some(true),
                "~third-party" => third_party = Some(false),
                "important" => important = true,
                "match-case" => match_case = true,
                _ => {
                    let (neg, name) = match opt.strip_prefix('~') {
                        Some(n) => (true, n),
                        None => (false, opt),
                    };
                    if let Some(bit) = type_bit(name) {
                        if neg {
                            kinds_neg |= bit;
                        } else {
                            kinds_pos |= bit;
                            any_pos = true;
                        }
                    }
                }
            }
        }
    }

    let kinds = if any_pos {
        kinds_pos & !kinds_neg
    } else {
        CT_ALL & !kinds_neg
    };
    if kinds == 0 {
        return None; // reguła nie dotyczy żadnego obsługiwanego kontekstu
    }

    let pattern = if match_case {
        pat_raw.to_string()
    } else {
        pat_raw.to_lowercase()
    };
    let literal = longest_literal(&pattern);
    Some(NetRule {
        exception,
        pattern,
        kinds,
        third_party,
        domains,
        important,
        match_case,
        literal,
    })
}

/// Najdłuższy ciągły literał we wzorcu (bez `*` i `^`) — musi wystąpić
/// w URL jako podciąg, więc służy jako szybki prefiltr.
fn longest_literal(pattern: &str) -> String {
    let mut best = String::new();
    let mut cur = String::new();
    for c in pattern.chars() {
        if c == '*' || c == '^' || c == '|' {
            if cur.len() > best.len() {
                best = cur.clone();
            }
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    if cur.len() > best.len() {
        best = cur;
    }
    best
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

    fn net_filter(lines: &[&str]) -> NetworkFilter {
        let rules: Vec<NetRule> = lines
            .iter()
            .filter_map(|l| parse_network_rule(l))
            .collect();
        NetworkFilter::build(rules)
    }

    /// Skrót: żądanie bez kontekstu strony (page_host="").
    fn blk(f: &NetworkFilter, url: &str, ctx: u32, tp: bool) -> bool {
        f.is_blocked(url, ctx, tp, "")
    }

    #[test]
    fn net_parse_basic() {
        assert!(parse_network_rule("! comment").is_none());
        assert!(parse_network_rule("example.com##.ad").is_none());
        let r = parse_network_rule("||ads.example.com^").unwrap();
        assert!(!r.exception);
        assert_eq!(r.pattern, "||ads.example.com^");
        let r = parse_network_rule("@@||example.com^$document").unwrap();
        assert!(r.exception);
        assert!(r.kinds & CT_DOCUMENT != 0);
        // Nieobsługiwana opcja → reguła pominięta.
        assert!(parse_network_rule("||x.com^$replace=foo").is_none());
    }

    #[test]
    fn net_block_domain_anchor() {
        let f = net_filter(&["||ads.example.com^"]);
        assert!(blk(&f, "https://ads.example.com/banner.js", CT_SCRIPT, false));
        assert!(blk(&f, "https://sub.ads.example.com/x.png", CT_IMAGE, true));
        assert!(!blk(&f, "https://example.com/page", CT_DOCUMENT, false));
        // Nie może dopasować "notads.example.com" — kotwica domeny.
        assert!(!blk(&f, "https://notads.example.com/x.js", CT_SCRIPT, false));
    }

    #[test]
    fn net_exception_and_important() {
        let f = net_filter(&[
            "||example.com^",
            "@@||example.com^$document",
            "||ads.com^$important",
            "@@||ads.com^$document",
            "||ads2.com^$important",
            "@@||ads2.com^$important",
        ]);
        // Reguła $important blokuje; zwykły wyjątek dokumentu jej nie pokonuje.
        assert!(blk(&f, "https://ads.com/x.js", CT_SCRIPT, false));
        assert!(blk(&f, "https://ads.com/", CT_DOCUMENT, false));
        // Wyjątek $important pokonuje regułę $important.
        assert!(!blk(&f, "https://ads2.com/x.js", CT_SCRIPT, false));
        // Zwykły wyjątek dokumentu.
        assert!(!blk(&f, "https://example.com/", CT_DOCUMENT, false));
        assert!(blk(&f, "https://example.com/app.js", CT_SCRIPT, false));
    }

    #[test]
    fn net_third_party_and_domain_option() {
        let f = net_filter(&[
            "||tracker.com^$third-party",
            "||cdn.com^$domain=example.com|~blocked.com",
        ]);
        assert!(blk(&f, "https://tracker.com/t.js", CT_SCRIPT, true));
        assert!(!blk(&f, "https://tracker.com/t.js", CT_SCRIPT, false));
        // $domain= dotyczy hosta STRONY, nie żądania.
        assert!(f.is_blocked("https://cdn.com/lib.js", CT_SCRIPT, false, "example.com"));
        assert!(f.is_blocked("https://cdn.com/lib.js", CT_SCRIPT, false, "sub.example.com"));
        assert!(!f.is_blocked("https://cdn.com/lib.js", CT_SCRIPT, false, "other.com"));
        assert!(!f.is_blocked("https://cdn.com/lib.js", CT_SCRIPT, false, "blocked.com"));
    }

    #[test]
    fn net_type_options() {
        let f = net_filter(&["||ads.com^$script", "||img.com^$image,~third-party"]);
        assert!(blk(&f, "https://ads.com/a.js", CT_SCRIPT, false));
        assert!(!blk(&f, "https://ads.com/a.css", CT_STYLESHEET, false));
        assert!(blk(&f, "https://img.com/i.png", CT_IMAGE, false));
        assert!(!blk(&f, "https://img.com/i.png", CT_IMAGE, true));
    }

    #[test]
    fn net_glob_wildcard_and_separator() {
        let f = net_filter(&["/ads/*.js", "||example.com/banner^"]);
        assert!(blk(&f, "https://site.com/ads/foo.js", CT_SCRIPT, false));
        assert!(!blk(&f, "https://site.com/ads/foo.css", CT_STYLESHEET, false));
        // `^` = separator: bannerX nie pasuje; `/` i koniec URL pasują,
        // ale `.` NIE jest separatorem (zgodnie ze specyfikacją ABP).
        assert!(blk(&f, "https://example.com/banner/x.js", CT_SCRIPT, false));
        assert!(blk(&f, "https://example.com/banner", CT_SCRIPT, false));
        assert!(!blk(&f, "https://example.com/bannerX.js", CT_SCRIPT, false));
        assert!(!blk(&f, "https://example.com/banner.js", CT_SCRIPT, false));
    }

    #[test]
    fn net_third_party_detection() {
        assert!(is_third_party(
            "https://ads.com/x.js",
            Some("https://site.com/page")
        ));
        assert!(!is_third_party(
            "https://cdn.site.com/x.js",
            Some("https://site.com/page")
        ));
        assert!(!is_third_party(
            "https://site.com/x.js",
            Some("https://site.com/page")
        ));
        assert!(!is_third_party("https://ads.com/x.js", None));
    }
}
