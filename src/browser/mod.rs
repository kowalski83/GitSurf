use crate::adblock::Shield;
use crate::database::{CredentialMeta, Db};
use crate::downloads::{DownloadItem, DownloadUpdate, Manager};
use crate::settings::Settings;
use crate::video_detector::{VideoItem, VideoVariant};
use serde::Serialize;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::{WebContext, WebView};

pub mod tabs;

pub const CHROME_HEIGHT: u32 = 100;
pub const PANEL_WIDTH: u32 = 400;

#[derive(Debug)]
pub enum UiEvent {
    Download(DownloadUpdate),
    VideoQuality { url: String, quality: String },
    VideoVariants { url: String, variants: Vec<VideoVariant> },
    VideoSize { url: String, size: Option<u64> },
    /// HLS: format playlisty znany — wątek UI ustala finalną ścieżkę pliku.
    HlsExt { id: u64, fmp4: bool },
    FiltersReady {
        css: String,
        count: usize,
        net: crate::adblock::NetworkFilter,
    },
    FiltersFailed(String),
    NewTab(Option<String>),
    RestoreTab,
    DownloadsTab,
    SettingsTab,
    LibraryTab(String),
    CredPrompt,
    ToggleMenu,
}

#[derive(serde::Deserialize)]
pub struct UiMessage {
    pub action: String,
    pub value: Option<String>,
    pub kind: Option<String>,
    pub url: Option<String>,
    pub origin: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub quality: Option<String>,
}

/// Oczekujące potwierdzenie zapisu hasła (hasło tylko w pamięci, nie w bazie).
pub struct CredentialPrompt {
    pub origin: String,
    pub username: String,
    pub password: String,
}

#[derive(Serialize, Clone)]
struct CredentialPromptView {
    origin: String,
    username: String,
}

pub struct BrowserShared {
    pub db: Db,
    pub settings: RefCell<Settings>,
    pub tabs: RefCell<Vec<tabs::Tab>>,
    pub closed_tabs: RefCell<Vec<tabs::ClosedTab>>,
    pub active_tab: Cell<usize>,
    pub next_id: Cell<u64>,
    pub downloads: RefCell<Vec<DownloadItem>>,
    pub videos: RefCell<Vec<VideoItem>>,
    pub chrome: RefCell<Option<WebView>>,
    pub panel: RefCell<Option<WebView>>,
    pub menu_wv: RefCell<Option<WebView>>,
    pub menu_open: Cell<bool>,
    pub about_wv: RefCell<Option<WebView>>,
    pub about_open: Cell<bool>,
    pub chrome_height: Cell<u32>,
    pub downloads_tab_id: Cell<Option<u64>>,
    pub settings_tab_id: Cell<Option<u64>>,
    pub library_tab_id: Cell<Option<u64>>,
    pub panel_open: Cell<bool>,
    pub panel_section: RefCell<String>,
    pub notice: RefCell<Option<String>>,
    pub shield: Arc<Shield>,
    pub downloads_mgr: Arc<Manager>,
    pub http: reqwest::Client,
    pub rt: tokio::runtime::Handle,
    pub proxy: EventLoopProxy<UiEvent>,
    pub window: RefCell<Option<Window>>,
    /// Wspólny, trwały profil WebView2 (cookies, localStorage, cache).
    pub web_context: RefCell<WebContext>,
    /// Oczekujące potwierdzenie zapisu hasła.
    pub credential_prompt: RefCell<Option<CredentialPrompt>>,
    /// Overlay powiadomienia o zapisie hasła (pływająca karta).
    pub cred_wv: RefCell<Option<WebView>>,
    /// Sesja wymaga zapisu (zmiana kart/nawigacji).
    pub session_dirty: Cell<bool>,
    pub last_session_save: Cell<Option<Instant>>,
    /// Okno prywatne (--inprivate): brak trwałego profilu, historii,
    /// sesji i menedżera haseł.
    pub inprivate: bool,
    /// Id profilu przeglądarki (0 = Domyślny).
    pub profile_id: u32,
}

#[derive(Serialize)]
struct StateView<'a> {
    tabs: Vec<TabView<'a>>,
    active_tab: u64,
    downloads: &'a [DownloadItem],
    videos: &'a [VideoItem],
    history: Vec<crate::database::HistoryItem>,
    bookmarks: Vec<crate::database::Bookmark>,
    settings: &'a Settings,
    shield: crate::adblock::ShieldStatus,
    panel_open: bool,
    panel_section: &'a str,
    notice: Option<String>,
    credentials: Vec<CredentialMeta>,
    credential_prompt: Option<CredentialPromptView>,
    profiles: Vec<ProfileView>,
}

#[derive(Serialize)]
struct ProfileView {
    id: u32,
    name: String,
    current: bool,
}

#[derive(Serialize)]
struct TabView<'a> {
    id: u64,
    title: String,
    url: String,
    favicon: Option<&'a str>,
    pinned: bool,
    loading: bool,
    active: bool,
}

impl BrowserShared {
    pub fn alloc_id(&self) -> u64 {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        id
    }

    pub fn active_tab_id(&self) -> Option<u64> {
        self.tabs
            .borrow()
            .get(self.active_tab.get())
            .map(|t| t.id)
    }

    pub fn push_state(self: &Rc<Self>) {
        crate::utils::ipc_log("[push_state] enter");
        let json = {
            let tabs = self.tabs.borrow();
            let downloads = self.downloads.borrow();
            let videos = self.videos.borrow();
            let settings = self.settings.borrow();
            let panel_section = self.panel_section.borrow();
            let active_idx = self.active_tab.get();
            crate::utils::ipc_log(&format!("[push_state] borrows ok, tabs={}", tabs.len()));
            let tab_views: Vec<TabView> = tabs
                .iter()
                .enumerate()
                .map(|(i, t)| TabView {
                    id: t.id,
                    title: if t.title.is_empty() { t.url.clone() } else { t.title.clone() },
                    url: t.url.clone(),
                    favicon: t.favicon.as_deref(),
                    pinned: t.pinned,
                    loading: t.loading,
                    active: i == active_idx,
                })
                .collect();
            let active_id = tabs.get(active_idx).map(|t| t.id).unwrap_or(0);
            crate::utils::ipc_log("[push_state] tab_views ok");
            let history = crate::history::recent(&self.db, 150);
            crate::utils::ipc_log(&format!("[push_state] history ok n={}", history.len()));
            let bookmarks = crate::bookmarks::all(&self.db);
            crate::utils::ipc_log(&format!("[push_state] bookmarks ok n={}", bookmarks.len()));
            let shield_status = self.shield.status();
            crate::utils::ipc_log("[push_state] shield ok");
            let credentials = self.db.credential_all_meta();
            let credential_prompt = self
                .credential_prompt
                .borrow()
                .as_ref()
                .map(|p| CredentialPromptView {
                    origin: p.origin.clone(),
                    username: p.username.clone(),
                });
            let profiles = crate::profiles::list()
                .into_iter()
                .map(|p| ProfileView {
                    id: p.id,
                    name: p.name,
                    current: p.id == self.profile_id,
                })
                .collect();
            let state = StateView {
                tabs: tab_views,
                active_tab: active_id,
                downloads: &downloads,
                videos: &videos,
                history,
                bookmarks,
                settings: &settings,
                shield: shield_status,
                panel_open: self.panel_open.get(),
                panel_section: &panel_section,
                notice: self.notice.borrow().clone(),
                credentials,
                credential_prompt,
                profiles,
            };
            let out = serde_json::to_string(&state)
                .unwrap_or_else(|_| "{\"tabs\":[],\"downloads\":[],\"videos\":[]}".to_string());
            crate::utils::ipc_log(&format!("[push_state] serialized len={}", out.len()));
            out
        };
        let json = json.replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
        let js = format!("window.__gitsurfSetState&&window.__gitsurfSetState({json})");
        crate::utils::ipc_log(&format!("[push_state] json_len={}", json.len()));
        if let Some(chrome) = self.chrome.borrow().as_ref() {
            let r = chrome.evaluate_script(&js);
            crate::utils::ipc_log(&format!("[push_state] chrome eval: {:?}", r.is_ok()));
        }
        if let Some(panel) = self.panel.borrow().as_ref() {
            let _ = panel.evaluate_script(&js);
        }
        if let Some(did) = self.downloads_tab_id.get() {
            let tabs = self.tabs.borrow();
            if let Some(tab) = tabs.iter().find(|t| t.id == did) {
                let _ = tab.webview.evaluate_script(&js);
            }
        }
        if let Some(sid) = self.settings_tab_id.get() {
            let tabs = self.tabs.borrow();
            if let Some(tab) = tabs.iter().find(|t| t.id == sid) {
                let _ = tab.webview.evaluate_script(&js);
            }
        }
        if let Some(lid) = self.library_tab_id.get() {
            let tabs = self.tabs.borrow();
            if let Some(tab) = tabs.iter().find(|t| t.id == lid) {
                let _ = tab.webview.evaluate_script(&js);
            }
        }
        if let Some(cw) = self.cred_wv.borrow().as_ref() {
            let _ = cw.evaluate_script(&js);
        }
        if let Some(mw) = self.menu_wv.borrow().as_ref() {
            let _ = mw.evaluate_script(&js);
        }
        self.maybe_save_session();
    }

    /// Oznacza sesję jako zmienioną — zapis nastąpi throttlowo w push_state.
    pub fn mark_session_dirty(&self) {
        self.session_dirty.set(true);
    }

    /// Zapis sesji z throttle 2 s (wywoływane z push_state).
    fn maybe_save_session(self: &Rc<Self>) {
        if !self.session_dirty.get() {
            return;
        }
        let now = Instant::now();
        let due = self
            .last_session_save
            .get()
            .map(|t| now.duration_since(t) > Duration::from_secs(2))
            .unwrap_or(true);
        if !due {
            return;
        }
        self.last_session_save.set(Some(now));
        self.session_dirty.set(false);
        self.save_session();
    }

    /// Natychmiastowy zapis sesji (np. przy zamykaniu aplikacji).
    pub fn save_session(self: &Rc<Self>) {
        if self.inprivate {
            return; // prywatne okno nie nadpisuje zapisanej sesji
        }
        let tabs: Vec<crate::sessions::SessionTab> = self
            .tabs
            .borrow()
            .iter()
            .map(|t| crate::sessions::SessionTab {
                url: t.url.clone(),
                title: t.title.clone(),
                pinned: t.pinned,
            })
            .collect();
        crate::sessions::save(&self.db, &tabs, self.active_tab.get());
    }

    /// Wysokość chrome = pasek (100) + pasek zakładek (30).
    /// Powiadomienie o haśle to overlay — nie wpływa na layout.
    pub fn update_chrome_height(self: &Rc<Self>) {
        let mut h = crate::browser::CHROME_HEIGHT;
        if self.settings.borrow().show_bookmark_bar {
            h += 30;
        }
        self.chrome_height.set(h);
        self.relayout();
    }

    /// Ustawia/usuwa prompt zapisu hasła. Powiadomienie to overlay
    /// webview — nie zmienia wysokości chrome ani layoutu stron.
    pub fn set_credential_prompt(self: &Rc<Self>, prompt: Option<CredentialPrompt>) {
        let show = prompt.is_some();
        *self.credential_prompt.borrow_mut() = prompt;
        if show {
            // Odtworzenie overlayu przez pętlę zdarzeń — tworzenie
            // WebView2 w callbacku IPC by się deadlockowało.
            let _ = self.proxy.send_event(UiEvent::CredPrompt);
        }
        self.layout_panel();
        self.push_state();
    }

    pub fn set_notice(self: &Rc<Self>, msg: &str) {
        *self.notice.borrow_mut() = Some(msg.to_string());
        self.push_state();
    }

    pub fn add_video(
        self: &Rc<Self>,
        kind: String,
        url: String,
        page: String,
        quality: Option<String>,
    ) {
        {
            let mut videos = self.videos.borrow_mut();
            if videos.iter().any(|v| v.url == url) {
                return;
            }
            let id = self.alloc_id();
            videos.push(VideoItem {
                id,
                kind: kind.clone(),
                url: url.clone(),
                page,
                quality: quality.clone(),
                variants: Vec::new(),
                size: None,
            });
        }
        self.push_state();

        // Pobierz warianty jakości HLS asynchronicznie (osobne playlisty
        // na każdą rozdzielczość — do wyboru przy pobieraniu).
        if kind == "HLS" {
            let client = self.http.clone();
            let proxy = self.proxy.clone();
            let url2 = url.clone();
            self.rt.spawn(async move {
                let variants = crate::video_detector::hls_variants(&client, &url2).await;
                if !variants.is_empty() {
                    let labels: Vec<String> =
                        variants.iter().map(|v| v.label.clone()).collect();
                    let _ = proxy.send_event(UiEvent::VideoVariants {
                        url: url2.clone(),
                        variants,
                    });
                    let _ = proxy.send_event(UiEvent::VideoQuality {
                        url: url2,
                        quality: labels.join(", "),
                    });
                }
            });
        } else if kind == "DASH" {
            let client = self.http.clone();
            let proxy = self.proxy.clone();
            let url2 = url.clone();
            self.rt.spawn(async move {
                let quality = crate::video_detector::dash_quality(&client, &url2).await;
                if let Some(q) = quality {
                    let _ = proxy.send_event(UiEvent::VideoQuality { url: url2, quality: q });
                }
            });
        }

        // Rozmiar pliku dla bezpośrednich plików wideo (HEAD).
        if matches!(kind.as_str(), "MP4" | "WebM" | "Wideo") {
            let client = self.http.clone();
            let proxy = self.proxy.clone();
            let url2 = url.clone();
            self.rt.spawn(async move {
                let size = probe_content_length(&client, &url2).await;
                if size.is_some() {
                    let _ = proxy.send_event(UiEvent::VideoSize { url: url2, size });
                }
            });
        }
    }

    /// Czyści cookies, pamięć podręczną i inne dane przeglądania WebView2
    /// (ICoreWebView2Profile2::ClearBrowsingDataAll) we wszystkich webviewach.
    pub fn clear_browsing_data(self: &Rc<Self>) {
        for tab in self.tabs.borrow().iter() {
            let _ = tab.webview.clear_all_browsing_data();
        }
        if let Some(c) = self.chrome.borrow().as_ref() {
            let _ = c.clear_all_browsing_data();
        }
        if let Some(p) = self.panel.borrow().as_ref() {
            let _ = p.clear_all_browsing_data();
        }
        if let Some(m) = self.menu_wv.borrow().as_ref() {
            let _ = m.clear_all_browsing_data();
        }
        if let Some(a) = self.about_wv.borrow().as_ref() {
            let _ = a.clear_all_browsing_data();
        }
    }

    pub fn apply_shield_to_tabs(self: &Rc<Self>) {
        let enabled = self.shield.enabled.load(std::sync::atomic::Ordering::Relaxed);
        let script = if enabled {
            self.shield.inject_script()
        } else {
            crate::adblock::Shield::remove_script().to_string()
        };
        if script.is_empty() {
            return;
        }
        for tab in self.tabs.borrow().iter() {
            let _ = tab.webview.evaluate_script(&script);
        }
    }

    /// Strona zgłasza wypełniony formularz logowania (przez IPC karty).
    /// Nigdy nie logujemy hasła.
    pub fn handle_credential_detected(
        self: &Rc<Self>,
        origin: String,
        username: String,
        password: String,
    ) {
        if self.inprivate {
            return; // w trybie prywatnym nie zapisujemy haseł
        }
        if origin.is_empty() || username.is_empty() || password.is_empty() {
            return;
        }
        {
            let s = self.settings.borrow();
            if !s.save_passwords || !s.offer_save_password {
                return;
            }
            if s.blocked_login_origins.iter().any(|o| o == &origin) {
                return;
            }
        }
        // Jeśli wpis już istnieje — po prostu zaktualizuj hasło (bez pytania).
        if let Some((id, _)) = self.db.credential_find_exact(&origin, &username) {
            if let Some(blob) = crate::passwords::encrypt(&password) {
                self.db.credential_update_password(id, &blob);
            }
            return;
        }
        // Nie nadpisuj widocznego promptu innym bez akcji użytkownika.
        if self.credential_prompt.borrow().is_some() {
            return;
        }
        self.set_credential_prompt(Some(CredentialPrompt {
            origin,
            username,
            password,
        }));
    }

    /// Strona prosi o autouzupełnienie — wysyła listę zapisanych logowań
    /// dla originu (z fallbackiem na domeny nadrzędne) do konkretnej karty.
    /// Strona pokazuje je jako dropdown pod polem logowania.
    pub fn handle_credential_lookup(self: &Rc<Self>, tab_id: u64, origin: String) {
        if self.inprivate {
            return;
        }
        {
            let s = self.settings.borrow();
            if !s.autofill_logins || !s.save_passwords {
                return;
            }
        }
        let creds = crate::passwords::all_for_origin(&self.db, &origin);
        if creds.is_empty() {
            return;
        }
        let list: Vec<serde_json::Value> = creds
            .iter()
            .map(|(u, p)| serde_json::json!({ "username": u, "password": p }))
            .collect();
        let json = serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_string());
        let tabs = self.tabs.borrow();
        if let Some(tab) = tabs.iter().find(|t| t.id == tab_id) {
            let _ = tab.webview.evaluate_script(&format!(
                "window.__gitsurfSetCredentials&&window.__gitsurfSetCredentials({json})"
            ));
        }
    }
}

pub fn ui_ipc_handler(shared: Rc<BrowserShared>) -> impl Fn(wry::http::Request<String>) {
    move |request| {
        let body = request.body().clone();
        crate::utils::ipc_log(&body);
        if let Ok(msg) = serde_json::from_str::<UiMessage>(&body) {
            handle_ui_message(&shared, msg);
        }
    }
}

pub(crate) fn handle_ui_message(shared: &Rc<BrowserShared>, msg: UiMessage) {
    crate::utils::ipc_log(&format!("[handle] action={}", msg.action));
    match msg.action.as_str() {
        "navigate" => {
            if let Some(raw) = msg.value {
                let url = tabs::normalize_tab_url(&raw, &shared.settings.borrow());
                let tabs = shared.tabs.borrow();
                if let Some(tab) = tabs.get(shared.active_tab.get()) {
                    let _ = tab.webview.load_url(&url);
                }
            }
        }
        "back" | "forward" | "reload" => {
            let script = match msg.action.as_str() {
                "back" => "history.back()",
                "forward" => "history.forward()",
                _ => "location.reload()",
            };
            let tabs = shared.tabs.borrow();
            if let Some(tab) = tabs.get(shared.active_tab.get()) {
                let _ = tab.webview.evaluate_script(script);
            }
        }
        "new_tab" => {
            // Tworzenie WebView2 wewnątrz callbacku IPC się deadlockuje —
            // delegujemy do pętli zdarzeń.
            let _ = shared.proxy.send_event(UiEvent::NewTab(msg.value));
        }
        "close_tab" => {
            if let Some(id) = msg.value.and_then(|v| v.parse::<u64>().ok()) {
                shared.close_tab(id);
            }
        }
        "switch_tab" => {
            if let Some(id) = msg.value.and_then(|v| v.parse::<u64>().ok()) {
                shared.switch_tab(id);
            }
        }
        "toggle_pin" => {
            if let Some(id) = msg.value.and_then(|v| v.parse::<u64>().ok()) {
                shared.toggle_pin(id);
            }
        }
        "reorder_tab" => {
            if let Some(v) = msg.value {
                let mut it = v.split(',');
                if let (Some(a), Some(b)) = (it.next(), it.next()) {
                    if let (Ok(from), Ok(to)) = (a.parse::<u64>(), b.parse::<u64>()) {
                        shared.reorder_tab(from, to);
                    }
                }
            }
        }
        "go_home" => {
            let home = shared.settings.borrow().homepage.clone();
            let url = if home.trim().is_empty() {
                "https://www.google.com".to_string()
            } else {
                home
            };
            let tabs = shared.tabs.borrow();
            if let Some(tab) = tabs.get(shared.active_tab.get()) {
                let _ = tab.webview.load_url(&url);
            }
        }
        "delete_history" => {
            if let Some(id) = msg.value.and_then(|v| v.parse::<i64>().ok()) {
                shared.db.history_delete(id);
                shared.push_state();
            }
        }
        "export_bookmarks" => {
            let html = crate::bookmarks::export_html(&shared.db);
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Zakładki HTML", &["html"])
                .set_file_name("gitsurf-bookmarks.html")
                .save_file()
            {
                if std::fs::write(&path, html).is_ok() {
                    shared.set_notice("Wyeksportowano zakładki (HTML)");
                }
            }
        }
        "add_shield_rule" => {
            if let Some(rule) = msg.value {
                let rule = rule.trim().to_string();
                if !rule.is_empty() {
                    shared.shield.add_custom_rule(&rule);
                    let all: Vec<String> =
                        shared.shield.custom_rules.lock().unwrap().clone();
                    shared.db.setting_set("shield_custom", &all.join("\n"));
                    shared.apply_shield_to_tabs();
                    shared.push_state();
                }
            }
        }
        "remove_shield_rule" => {
            if let Some(rule) = msg.value {
                let rule = rule.trim().to_string();
                if !rule.is_empty() {
                    shared.shield.remove_custom_rule(&rule);
                    let all: Vec<String> =
                        shared.shield.custom_rules.lock().unwrap().clone();
                    shared.db.setting_set("shield_custom", &all.join("\n"));
                    shared.apply_shield_to_tabs();
                    shared.push_state();
                }
            }
        }
        "export_settings" => {
            match shared.settings.borrow().export_json() {
                Ok(text) => {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Ustawienia GitSurf", &["json"])
                        .set_file_name("gitsurf-settings.json")
                        .save_file()
                    {
                        if std::fs::write(&path, text).is_ok() {
                            shared.set_notice("Ustawienia wyeksportowane");
                        }
                    }
                }
                Err(e) => shared.set_notice(&format!("Błąd eksportu: {e}")),
            }
        }
        "import_settings" => {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Ustawienia GitSurf", &["json"])
                .pick_file()
            {
                match std::fs::read_to_string(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|text| {
                        crate::settings::Settings::import_json(&shared.db, &text)
                    }) {
                    Ok(s) => {
                        *shared.settings.borrow_mut() = s;
                        shared.set_notice("Ustawienia zaimportowane");
                    }
                    Err(e) => shared.set_notice(&format!("Błąd importu: {e}")),
                }
            }
        }
        "shortcut" => {
            if let Some(key) = msg.value {
                shared.handle_shortcut(&key);
            }
        }
        "new_window" => {
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe).spawn();
            }
        }
        "new_window_profile" => {
            // Otwarcie nowego okna z wybranym profilem (--profile <id>).
            if let Some(id) = msg.value.and_then(|v| v.parse::<u32>().ok()) {
                if let Ok(exe) = std::env::current_exe() {
                    let _ = std::process::Command::new(exe)
                        .arg("--profile")
                        .arg(id.to_string())
                        .spawn();
                }
            }
        }
        "create_profile" => {
            if let Some(name) = msg.value {
                let id = crate::profiles::create(&name);
                shared.set_notice(&format!("Utworzono profil: {}", crate::profiles::name_of(id)));
                shared.push_state();
            }
        }
        "delete_profile" => {
            if let Some(id) = msg.value.and_then(|v| v.parse::<u32>().ok()) {
                if crate::profiles::remove(id) {
                    shared.set_notice("Profil usunięty");
                } else {
                    shared.set_notice("Nie można usunąć tego profilu");
                }
                shared.push_state();
            }
        }
        "new_window_private" => {
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe).arg("--inprivate").spawn();
            }
        }
        "open_default_apps" => {
            // Windows nie pozwala ustawić domyślnej przeglądarki
            // programowo — otwieramy ustawienia dla użytkownika.
            let mut c = std::process::Command::new("cmd");
            c.args(["/c", "start", "ms-settings:defaultapps"]);
            no_console(&mut c);
            let _ = c.spawn();
        }
        "open_panel" => {
            let section = msg.value.unwrap_or_else(|| "videos".to_string());
            match section.as_str() {
                "downloads" => {
                    let _ = shared.proxy.send_event(UiEvent::DownloadsTab);
                }
                "settings" => {
                    let _ = shared.proxy.send_event(UiEvent::SettingsTab);
                }
                // Sekcje biblioteczne otwierają się jako pełne karty
                // (tworzenie WebView2 w callbacku IPC się deadlockuje —
                // delegujemy do pętli zdarzeń).
                "history" | "bookmarks" | "passwords" | "shield" | "videos"
                | "videos_dl" | "extensions" | "help" => {
                    let _ = shared
                        .proxy
                        .send_event(UiEvent::LibraryTab(section));
                }
                // „O programie” też jako karta Biblioteki (jak pozostałe
                // pozycje) — overlay about_wv pozostaje nieużywany.
                "about" => {
                    let _ = shared
                        .proxy
                        .send_event(UiEvent::LibraryTab(section));
                }
                _ => shared.open_panel(section),
            }
        }
        "toggle_panel" => shared.toggle_panel(None),
        "toggle_menu" => {
            let _ = shared.proxy.send_event(UiEvent::ToggleMenu);
        }
        "refresh_state" => shared.push_state(),
        "downloads_tab" => {
            let _ = shared.proxy.send_event(UiEvent::DownloadsTab);
        }
        "set_chrome_height" => {
            if let Some(h) = msg.value.and_then(|v| v.parse::<u32>().ok()) {
                shared.chrome_height.set(h.clamp(100, 600));
                shared.relayout();
            }
        }
        "clear_history" => {
            crate::history::clear(&shared.db);
            shared.push_state();
        }
        "clear_browsing_data" => {
            shared.clear_browsing_data();
            shared.set_notice("Wyczyszczono cookies i pamięć podręczną WebView2");
        }
        "add_bookmark" => {
            let folder = msg
                .value
                .as_deref()
                .map(|v| {
                    serde_json::from_str::<serde_json::Value>(v)
                        .ok()
                        .and_then(|j| j.get("folder").and_then(|f| f.as_str()).map(|s| s.to_string()))
                        .unwrap_or_else(|| v.to_string())
                })
                .unwrap_or_default();
            let tabs = shared.tabs.borrow();
            if let Some(tab) = tabs.get(shared.active_tab.get()) {
                let title = if tab.title.is_empty() { &tab.url } else { &tab.title };
                let fav = tab.favicon.clone().unwrap_or_default();
                crate::bookmarks::add_with_folder(&shared.db, &tab.url, title, &folder, &fav);
                shared.set_notice("Dodano do zakładek");
            }
        }
        "toggle_bookmark" => {
            let tabs = shared.tabs.borrow();
            if let Some(tab) = tabs.get(shared.active_tab.get()) {
                let url = tab.url.clone();
                let title = if tab.title.is_empty() { url.clone() } else { tab.title.clone() };
                let fav = tab.favicon.clone().unwrap_or_default();
                drop(tabs);
                if shared.db.bookmark_find_id(&url).is_some() {
                    shared.db.bookmark_remove_url(&url);
                    shared.set_notice("Usunięto z zakładek");
                } else {
                    crate::bookmarks::add_with_folder(&shared.db, &url, &title, "", &fav);
                    shared.set_notice("Dodano do zakładek");
                }
            }
        }
        "move_bookmark" => {
            // format: "<id>,<up|down>"
            if let Some(raw) = msg.value {
                let mut it = raw.split(',');
                if let (Some(a), Some(d)) = (it.next(), it.next()) {
                    if let Ok(id) = a.parse::<i64>() {
                        let dir = if d == "up" { -1 } else { 1 };
                        crate::bookmarks::move_by(&shared.db, id, dir);
                        shared.push_state();
                    }
                }
            }
        }
        "credential_save" => {
            let prompt = shared.credential_prompt.borrow_mut().take();
            if let Some(p) = prompt {
                if crate::passwords::save(&shared.db, &p.origin, &p.username, &p.password) {
                    shared.set_notice(&format!("Zapisano hasło dla {}", p.origin));
                } else {
                    shared.set_notice("Błąd szyfrowania hasła (DPAPI)");
                }
            }
            shared.set_credential_prompt(None);
        }
        "credential_never" => {
            let prompt = shared.credential_prompt.borrow_mut().take();
            if let Some(p) = prompt {
                let mut s = shared.settings.borrow_mut();
                if !s.blocked_login_origins.iter().any(|o| o == &p.origin) {
                    s.blocked_login_origins.push(p.origin.clone());
                }
                s.save(&shared.db);
                drop(s);
                shared.set_notice(&format!("Nie będziemy pytać o hasło dla {}", p.origin));
            }
            shared.set_credential_prompt(None);
        }
        "credential_dismiss" => {
            shared.set_credential_prompt(None);
        }
        "delete_credential" => {
            if let Some(id) = msg.value.and_then(|v| v.parse::<i64>().ok()) {
                shared.db.credential_delete(id);
                shared.push_state();
            }
        }
        "update_credential" => {
            if let Some(raw) = msg.value {
                if let Ok(kv) = serde_json::from_str::<serde_json::Value>(&raw) {
                    let id = kv.get("id").and_then(|v| v.as_i64());
                    let username = kv.get("username").and_then(|v| v.as_str()).unwrap_or("");
                    if let Some(id) = id {
                        if !username.is_empty() {
                            shared.db.credential_update_username(id, username);
                            shared.push_state();
                        }
                    }
                }
            }
        }
        "reveal_credential" => {
            if let Some(id) = msg.value.and_then(|v| v.parse::<i64>().ok()) {
                // Odszyfruj i przekaż WYŁĄCZNIE do panelu haseł przez evaluate_script —
                // hasło nie trafia do stanu JSON ani logów.
                let found = shared
                    .db
                    .credential_all_with_blob()
                    .into_iter()
                    .find(|(cid, _, _, _, _)| *cid == id);
                if let Some((cid, origin, username, blob, created)) = found {
                    if let Some(password) = crate::passwords::decrypt(&blob) {
                        let payload = serde_json::json!({
                            "id": cid, "origin": origin, "username": username,
                            "password": password, "created_at": created,
                        });
                        let js = format!(
                            "window.__gitsurfShowCredential&&window.__gitsurfShowCredential({})",
                            serde_json::to_string(&payload).unwrap_or_else(|_| "null".into())
                        );
                        if let Some(panel) = shared.panel.borrow().as_ref() {
                            let _ = panel.evaluate_script(&js);
                        }
                    } else {
                        shared.set_notice("Nie można odszyfrować hasła (DPAPI)");
                    }
                }
            }
        }
        "export_passwords" => {
            let items = shared.db.credential_all_with_blob();
            if items.is_empty() {
                shared.set_notice("Brak zapisanych haseł");
            } else if let Some(path) = rfd::FileDialog::new()
                .add_filter("Hasła GitSurf (JSON — wrażliwe!)", &["json"])
                .set_file_name("gitsurf-passwords.json")
                .save_file()
            {
                let mut out = Vec::new();
                for (_, origin, username, blob, created) in &items {
                    if let Some(password) = crate::passwords::decrypt(blob) {
                        out.push(serde_json::json!({
                            "origin": origin, "username": username,
                            "password": password, "created_at": created,
                        }));
                    }
                }
                match serde_json::to_string_pretty(&out) {
                    Ok(text) => {
                        if std::fs::write(&path, text).is_ok() {
                            shared.set_notice(&format!("Wyeksportowano {} haseł — plik zawiera hasła w postaci jawnej!", out.len()));
                        }
                    }
                    Err(e) => shared.set_notice(&format!("Błąd eksportu: {e}")),
                }
            }
        }
        "list_browser_passwords" => {
            // Wykryj przeglądarki Chromium z liczbą haseł i wyślij listę
            // do panelu (wybór przed importem).
            let list: Vec<serde_json::Value> = crate::passwords::browser_import::list_browsers()
                .into_iter()
                .map(|b| serde_json::json!({ "name": b.name, "count": b.count }))
                .collect();
            let js = format!(
                "window.__gitsurfBrowserList&&window.__gitsurfBrowserList({})",
                serde_json::to_string(&list).unwrap_or_else(|_| "[]".into())
            );
            if let Some(panel) = shared.panel.borrow().as_ref() {
                let _ = panel.evaluate_script(&js);
            }
            if let Some(lid) = shared.library_tab_id.get() {
                let tabs = shared.tabs.borrow();
                if let Some(tab) = tabs.iter().find(|t| t.id == lid) {
                    let _ = tab.webview.evaluate_script(&js);
                }
            }
        }
        "import_browser_passwords" => {
            // Import z Chrome/Edge/Brave/Vivaldi/Chromium/Opera (Chromium).
            // value = nazwa przeglądarki lub "all"/pusty = wszystkie.
            // Firefox nie jest obsługiwany (szyfrowanie NSS).
            let pick = msg.value.clone().unwrap_or_default();
            let results: Vec<crate::passwords::browser_import::BrowserImportResult> =
                if pick.is_empty() || pick == "all" {
                    crate::passwords::browser_import::import_from_browsers(&shared.db)
                } else {
                    crate::passwords::browser_import::import_browser(&shared.db, &pick)
                        .into_iter()
                        .collect()
                };
            if results.is_empty() {
                shared.set_notice("Nie znaleziono przeglądarek Chromium z zapisanymi hasłami");
            } else {
                let mut parts = Vec::new();
                let mut total = 0usize;
                for r in &results {
                    total += r.imported;
                    if let Some(e) = &r.error {
                        parts.push(format!("{}: błąd ({e})", r.name));
                    } else if r.imported > 0 || r.skipped > 0 {
                        parts.push(format!("{}: {} nowych", r.name, r.imported));
                    }
                }
                if total == 0 && parts.is_empty() {
                    shared.set_notice("Nie znaleziono haseł do zaimportowania");
                } else {
                    let detail = if parts.is_empty() {
                        String::new()
                    } else {
                        format!(" — {}", parts.join(", "))
                    };
                    shared.set_notice(&format!("Zaimportowano {total} haseł z przeglądarek{detail}"));
                }
                shared.push_state();
            }
            // Wyczyść chooser w panelu.
            let clear = "window.__gitsurfBrowserList&&window.__gitsurfBrowserList([])";
            if let Some(panel) = shared.panel.borrow().as_ref() {
                let _ = panel.evaluate_script(clear);
            }
            if let Some(lid) = shared.library_tab_id.get() {
                let tabs = shared.tabs.borrow();
                if let Some(tab) = tabs.iter().find(|t| t.id == lid) {
                    let _ = tab.webview.evaluate_script(clear);
                }
            }
        }
        "import_passwords" => {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Hasła (JSON/CSV)", &["json", "csv", "txt"])
                .pick_file()
            {
                match std::fs::read_to_string(&path) {
                    Ok(text) => {
                        let (n, skip) = crate::passwords::import(&shared.db, &text);
                        let extra = if skip > 0 {
                            format!(" (pominięto {skip})")
                        } else {
                            String::new()
                        };
                        shared.set_notice(&format!("Zaimportowano {n} haseł{extra}"));
                        shared.push_state();
                    }
                    Err(e) => shared.set_notice(&format!("Błąd odczytu pliku: {e}")),
                }
            }
        }
        "update_bookmark" => {
            if let Some(raw) = msg.value {
                if let Ok(kv) = serde_json::from_str::<serde_json::Value>(&raw) {
                    let id = kv.get("id").and_then(|v| v.as_i64());
                    let title = kv.get("title").and_then(|v| v.as_str()).unwrap_or("");
                    let folder = kv.get("folder").and_then(|v| v.as_str()).unwrap_or("");
                    if let Some(id) = id {
                        crate::bookmarks::update(&shared.db, id, title, folder);
                        shared.push_state();
                    }
                }
            }
        }
        "remove_bookmark" => {
            if let Some(id) = msg.value.and_then(|v| v.parse::<i64>().ok()) {
                crate::bookmarks::remove(&shared.db, id);
                shared.push_state();
            }
        }
        "import_bookmarks" => {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Zakładki", &["html", "htm", "json", "txt"])
                .pick_file()
            {
                if let Ok(text) = std::fs::read_to_string(&path) {
                    let n = crate::bookmarks::import(&shared.db, &text);
                    shared.set_notice(&format!("Zaimportowano {n} zakładek"));
                }
            }
        }
        "pick_download_dir" => {
            if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                let mut s = shared.settings.borrow_mut();
                s.download_dir = dir.to_string_lossy().to_string();
                s.save(&shared.db);
                drop(s);
                shared.push_state();
            }
        }
        "set_setting" => {
            if let Some(raw) = msg.value {
                if let Ok(kv) = serde_json::from_str::<serde_json::Value>(&raw) {
                    let key = kv.get("key").and_then(|v| v.as_str()).unwrap_or("");
                    let value = kv.get("value").and_then(|v| v.as_str()).unwrap_or("");
                    apply_setting(shared, key, value);
                }
            }
        }
        "toggle_shield" => {
            let enabled = !shared.shield.enabled.load(std::sync::atomic::Ordering::Relaxed);
            shared.shield.enabled.store(enabled, std::sync::atomic::Ordering::Relaxed);
            shared.settings.borrow_mut().shield_enabled = enabled;
            shared.settings.borrow().save(&shared.db);
            shared.apply_shield_to_tabs();
            shared.push_state();
        }
        "toggle_shield_list" => {
            if let Some(name) = msg.value {
                if shared.shield.toggle_list(&name).is_some() {
                    // Zapisz włączone listy i odbuduj filtr z cache.
                    let names = shared.shield.enabled_list_names().join(",");
                    shared.db.setting_set("shield_lists", &names);
                    let cache = crate::database::data_dir().join("filters");
                    shared.shield.rebuild_net_from_cache(&cache);
                    shared.push_state();
                }
            }
        }
        "refresh_filters" => {
            let client = shared.http.clone();
            let rt = shared.rt.clone();
            let proxy = shared.proxy.clone();
            let cache = crate::database::data_dir().join("filters");
            let lists = shared.shield.lists.lock().unwrap().clone();
            rt.spawn(async move {
                match crate::adblock::refresh_filters(&client, &cache, &lists).await {
                    Ok((css, count, net)) => {
                        let _ = proxy.send_event(UiEvent::FiltersReady { css, count, net });
                    }
                    Err(e) => {
                        let _ = proxy.send_event(UiEvent::FiltersFailed(e));
                    }
                }
            });
        }
        "pause_download" => {
            if let Some(id) = msg.value.and_then(|v| v.parse::<u64>().ok()) {
                shared.downloads_mgr.pause(shared, id);
            }
        }
        "resume_download" => {
            if let Some(id) = msg.value.and_then(|v| v.parse::<u64>().ok()) {
                shared.downloads_mgr.resume(shared, id);
            }
        }
        "cancel_download" => {
            if let Some(id) = msg.value.and_then(|v| v.parse::<u64>().ok()) {
                shared.downloads_mgr.cancel(shared, id);
            }
        }
        "retry_download" => {
            if let Some(id) = msg.value.and_then(|v| v.parse::<u64>().ok()) {
                shared.downloads_mgr.retry(shared, id);
            }
        }
        "reveal_download" => {
            if let Some(id) = msg.value.and_then(|v| v.parse::<u64>().ok()) {
                let path = shared
                    .downloads
                    .borrow()
                    .iter()
                    .find(|d| d.id == id)
                    .map(|d| d.path.clone());
                if let Some(p) = path {
                    let _ = std::process::Command::new("explorer")
                        .arg(format!("/select,{p}"))
                        .spawn();
                }
            }
        }
        "open_download_file" => {
            if let Some(id) = msg.value.and_then(|v| v.parse::<u64>().ok()) {
                let path = shared
                    .downloads
                    .borrow()
                    .iter()
                    .find(|d| d.id == id)
                    .map(|d| d.path.clone());
                if let Some(p) = path {
                    let mut c = std::process::Command::new("cmd");
                    c.args(["/c", "start", "", &p]);
                    no_console(&mut c);
                    let _ = c.spawn();
                }
            }
        }
        "open_downloads_folder" => {
            let dir = shared.settings.borrow().download_dir.clone();
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::process::Command::new("explorer").arg(dir).spawn();
        }
        "clear_downloads" => {
            shared.downloads.borrow_mut().clear();
            shared.push_state();
        }
        "clear_videos" => {
            shared.videos.borrow_mut().clear();
            shared.push_state();
        }
        "video_download" => {
            // Format: "<id>" lub "<id>:<idx>" (idx = wariant jakości HLS).
            if let Some(raw) = msg.value {
                let (id_str, variant_idx) = match raw.split_once(':') {
                    Some((a, b)) => (a, b.parse::<usize>().ok()),
                    None => (raw.as_str(), None),
                };
                if let Ok(id) = id_str.parse::<u64>() {
                    let video = shared.videos.borrow().iter().find(|v| v.id == id).cloned();
                    if let Some(v) = video {
                        if let Some(idx) = variant_idx {
                            if let Some(var) = v.variants.get(idx) {
                                let name = format!("{}_{}.ts", var.label, v.id);
                                shared.downloads_mgr.begin_hls(
                                    shared,
                                    &var.url,
                                    Some(&name),
                                    if v.page.is_empty() { None } else { Some(v.page.clone()) },
                                );
                                return;
                            }
                        }
                        // MP4/WebM — plik wideo; HLS/DASH — playlist (.m3u8/.mpd),
                        // legalnie dostępna jako zwykły plik tekstowy.
                        let name = v
                            .url
                            .rsplit('/')
                            .next()
                            .filter(|s| !s.is_empty())
                            .map(|s| s.to_string());
                        shared.downloads_mgr.begin_ex(
                            shared,
                            &v.url,
                            name.as_deref(),
                            None,
                            if v.page.is_empty() { None } else { Some(v.page.clone()) },
                        );
                    }
                }
            }
        }
        _ => {}
    }
}

fn apply_setting(shared: &Rc<BrowserShared>, key: &str, value: &str) {
    match key {
        "theme" => shared.settings.borrow_mut().theme = value.to_string(),
        "search_engine" => shared.settings.borrow_mut().search_engine = value.to_string(),
        "download_dir" => shared.settings.borrow_mut().download_dir = value.to_string(),
        "homepage" => shared.settings.borrow_mut().homepage = value.to_string(),
        "accent" => shared.settings.borrow_mut().accent = value.to_string(),
        "language" => {
            let l = if ["pl", "en", "de"].contains(&value) { value } else { "pl" };
            shared.settings.borrow_mut().language = l.to_string();
        }
        "launch_at_startup" => {
            let on = value == "true" || value == "1";
            shared.settings.borrow_mut().launch_at_startup = on;
            set_launch_at_startup(on);
        }
        "clear_history_on_exit" => {
            shared.settings.borrow_mut().clear_history_on_exit =
                value == "true" || value == "1";
        }
        "auto_open_download" => {
            shared.settings.borrow_mut().auto_open_download =
                value == "true" || value == "1";
        }
        "remember_history" => {
            shared.settings.borrow_mut().remember_history = value == "true" || value == "1";
        }
        "save_passwords" => {
            shared.settings.borrow_mut().save_passwords = value == "true" || value == "1";
        }
        "offer_save_password" => {
            shared.settings.borrow_mut().offer_save_password = value == "true" || value == "1";
        }
        "autofill_logins" => {
            shared.settings.borrow_mut().autofill_logins = value == "true" || value == "1";
        }
        "persist_logins" => {
            shared.settings.borrow_mut().persist_logins = value == "true" || value == "1";
        }
        "restore_session" => {
            shared.settings.borrow_mut().restore_session = value == "true" || value == "1";
        }
        "ask_before_closing_tabs" => {
            shared.settings.borrow_mut().ask_before_closing_tabs = value == "true" || value == "1";
        }
        "clear_data_on_exit" => {
            shared.settings.borrow_mut().clear_data_on_exit = value == "true" || value == "1";
        }
        "show_bookmark_bar" => {
            shared.settings.borrow_mut().show_bookmark_bar = value == "true" || value == "1";
        }
        _ => return,
    }
    shared.settings.borrow().save(&shared.db);
    shared.update_chrome_height();
    shared.push_state();
}

/// HEAD request → Content-Length (rozmiar pliku wideo, jeśli serwer go podaje).
async fn probe_content_length(client: &reqwest::Client, url: &str) -> Option<u64> {
    let resp = client
        .head(url)
        .timeout(Duration::from_secs(8))
        .send()
        .await
        .ok()?;
    resp.headers()
        .get(reqwest::header::CONTENT_LENGTH)?
        .to_str()
        .ok()?
        .parse()
        .ok()
}

/// CREATE_NO_WINDOW — procesy konsolowe (reg.exe, cmd.exe) nie mrugają
/// okienkiem terminala.
#[cfg(windows)]
fn no_console(cmd: &mut std::process::Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x08000000);
}
#[cfg(not(windows))]
fn no_console(_cmd: &mut std::process::Command) {}

fn set_launch_at_startup(enabled: bool) {
    #[cfg(windows)]
    if is_msix_packaged() {
        set_launch_at_startup_msix(enabled);
        return;
    }
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => return,
    };
    let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    if enabled {
        let mut c = std::process::Command::new("reg");
        c.args([
            "add", key, "/v", "GitSurf", "/t", "REG_SZ", "/d",
            &format!("\"{}\"", exe.display()), "/f",
        ]);
        no_console(&mut c);
        let _ = c.output();
    } else {
        let mut c = std::process::Command::new("reg");
        c.args(["delete", key, "/v", "GitSurf", "/f"]);
        no_console(&mut c);
        let _ = c.output();
    }
}

/// Czy aplikacja działa jako pakiet MSIX (a nie zwykły exe).
#[cfg(windows)]
fn is_msix_packaged() -> bool {
    use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
    unsafe {
        let mut len = 0u32;
        // ERROR_INSUFFICIENT_BUFFER (122) = spakowane; APPMODEL_ERROR_NO_PACKAGE = nie
        let code = GetCurrentPackageFullName(&mut len, None);
        code.0 == 122 || code.0 == 0
    }
}

/// Autostart w wersji MSIX przez StartupTask (HKCU Run jest wirtualizowany).
#[cfg(windows)]
fn set_launch_at_startup_msix(enabled: bool) {
    use windows::core::HSTRING;
    use windows::ApplicationModel::StartupTask;
    let task_id = HSTRING::from("GitSurfStartup");
    let Ok(op) = StartupTask::GetAsync(&task_id) else { return };
    let Ok(task) = op.get() else { return };
    if enabled {
        if let Ok(req) = task.RequestEnableAsync() {
            let _ = req.get();
        }
    } else {
        let _ = task.Disable();
    }
}
