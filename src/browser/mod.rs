use crate::adblock::Shield;
use crate::database::Db;
use crate::downloads::{DownloadItem, DownloadUpdate, Manager};
use crate::settings::Settings;
use crate::video_detector::VideoItem;
use serde::Serialize;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::WebView;

pub mod tabs;

pub const CHROME_HEIGHT: u32 = 100;
pub const PANEL_WIDTH: u32 = 400;

#[derive(Debug)]
pub enum UiEvent {
    Download(DownloadUpdate),
    VideoQuality { url: String, quality: String },
    FiltersReady { css: String, count: usize },
    FiltersFailed(String),
    NewTab(Option<String>),
    RestoreTab,
    DownloadsTab,
    SettingsTab,
    ToggleMenu,
}

#[derive(serde::Deserialize)]
pub struct UiMessage {
    pub action: String,
    pub value: Option<String>,
    pub kind: Option<String>,
    pub url: Option<String>,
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
    pub panel_open: Cell<bool>,
    pub panel_section: RefCell<String>,
    pub notice: RefCell<Option<String>>,
    pub shield: Arc<Shield>,
    pub downloads_mgr: Arc<Manager>,
    pub http: reqwest::Client,
    pub rt: tokio::runtime::Handle,
    pub proxy: EventLoopProxy<UiEvent>,
    pub window: RefCell<Option<Window>>,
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
        {
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(crate::database::data_dir().join("ipc.log"))
                .unwrap();
            use std::io::Write;
            let _ = writeln!(f, "[push_state] enter");
        }
        let json = {
            let tabs = self.tabs.borrow();
            let downloads = self.downloads.borrow();
            let videos = self.videos.borrow();
            let settings = self.settings.borrow();
            let panel_section = self.panel_section.borrow();
            let active_idx = self.active_tab.get();
            {
                let mut f = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(crate::database::data_dir().join("ipc.log"))
                    .unwrap();
                use std::io::Write;
                let _ = writeln!(f, "[push_state] borrows ok, tabs={}", tabs.len());
            }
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
            {
                let mut f = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(crate::database::data_dir().join("ipc.log"))
                    .unwrap();
                use std::io::Write;
                let _ = writeln!(f, "[push_state] tab_views ok");
            }
            let history = crate::history::recent(&self.db, 150);
            {
                let mut f = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(crate::database::data_dir().join("ipc.log"))
                    .unwrap();
                use std::io::Write;
                let _ = writeln!(f, "[push_state] history ok n={}", history.len());
            }
            let bookmarks = crate::bookmarks::all(&self.db);
            {
                let mut f = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(crate::database::data_dir().join("ipc.log"))
                    .unwrap();
                use std::io::Write;
                let _ = writeln!(f, "[push_state] bookmarks ok n={}", bookmarks.len());
            }
            let shield_status = self.shield.status();
            {
                let mut f = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(crate::database::data_dir().join("ipc.log"))
                    .unwrap();
                use std::io::Write;
                let _ = writeln!(f, "[push_state] shield ok");
            }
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
            };
            let out = serde_json::to_string(&state)
                .unwrap_or_else(|_| "{\"tabs\":[],\"downloads\":[],\"videos\":[]}".to_string());
            {
                let mut f = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(crate::database::data_dir().join("ipc.log"))
                    .unwrap();
                use std::io::Write;
                let _ = writeln!(f, "[push_state] serialized len={}", out.len());
            }
            out
        };
        let json = json.replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
        let js = format!("window.__gitsurfSetState&&window.__gitsurfSetState({json})");
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(crate::database::data_dir().join("ipc.log"))
        {
            use std::io::Write;
            let _ = writeln!(f, "[push_state] json_len={}", json.len());
        }
        if let Some(chrome) = self.chrome.borrow().as_ref() {
            let r = chrome.evaluate_script(&js);
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(crate::database::data_dir().join("ipc.log"))
            {
                use std::io::Write;
                let _ = writeln!(f, "[push_state] chrome eval: {:?}", r.is_ok());
            }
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
    }

    pub fn set_notice(self: &Rc<Self>, msg: &str) {
        *self.notice.borrow_mut() = Some(msg.to_string());
        self.push_state();
    }

    pub fn add_video(self: &Rc<Self>, kind: String, url: String, page: String) {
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
                quality: None,
            });
        }
        self.push_state();

        // Pobierz jakość dla HLS/DASH asynchronicznie.
        if kind == "HLS" || kind == "DASH" {
            let client = self.http.clone();
            let proxy = self.proxy.clone();
            let url2 = url.clone();
            self.rt.spawn(async move {
                let quality = if kind == "HLS" {
                    crate::video_detector::hls_quality(&client, &url2).await
                } else {
                    crate::video_detector::dash_quality(&client, &url2).await
                };
                if let Some(q) = quality {
                    let _ = proxy.send_event(UiEvent::VideoQuality { url: url2, quality: q });
                }
            });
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
}

pub fn ui_ipc_handler(shared: Rc<BrowserShared>) -> impl Fn(wry::http::Request<String>) {
    move |request| {
        let body = request.body().clone();
        if let Ok(mut log) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(crate::database::data_dir().join("ipc.log"))
        {
            use std::io::Write;
            let _ = writeln!(log, "{}", body);
        }
        if let Ok(msg) = serde_json::from_str::<UiMessage>(&body) {
            handle_ui_message(&shared, msg);
        }
    }
}

pub(crate) fn handle_ui_message(shared: &Rc<BrowserShared>, msg: UiMessage) {
    {
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(crate::database::data_dir().join("ipc.log"))
            .unwrap();
        use std::io::Write;
        let _ = writeln!(f, "[handle] action={}", msg.action);
    }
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
            let marks = crate::bookmarks::all(&shared.db);
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("JSON", &["json"])
                .set_file_name("gitsurf-bookmarks.json")
                .save_file()
            {
                let data: Vec<serde_json::Value> = marks
                    .iter()
                    .map(|b| serde_json::json!({"url": b.url, "title": b.title}))
                    .collect();
                if let Ok(text) = serde_json::to_string_pretty(&data) {
                    if std::fs::write(&path, text).is_ok() {
                        shared.set_notice(&format!("Wyeksportowano {} zakładek", marks.len()));
                    }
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
        "open_panel" => {
            let section = msg.value.unwrap_or_else(|| "videos".to_string());
            match section.as_str() {
                "downloads" => {
                    let _ = shared.proxy.send_event(UiEvent::DownloadsTab);
                }
                "settings" => {
                    let _ = shared.proxy.send_event(UiEvent::SettingsTab);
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
                crate::bookmarks::add_with_folder(&shared.db, &tab.url, title, &folder);
                shared.set_notice("Dodano do zakładek");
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
        "refresh_filters" => {
            let client = shared.http.clone();
            let rt = shared.rt.clone();
            let proxy = shared.proxy.clone();
            let cache = crate::database::data_dir().join("filters");
            rt.spawn(async move {
                match crate::adblock::refresh_filters(&client, &cache).await {
                    Ok((css, count)) => {
                        let _ = proxy.send_event(UiEvent::FiltersReady { css, count });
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
                    let _ = std::process::Command::new("cmd")
                        .args(["/c", "start", "", &p])
                        .spawn();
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
            if let Some(id) = msg.value.and_then(|v| v.parse::<u64>().ok()) {
                let video = shared.videos.borrow().iter().find(|v| v.id == id).cloned();
                if let Some(v) = video {
                    if v.kind == "MP4" || v.kind == "WebM" || v.kind == "Wideo" {
                        let name = v
                            .url
                            .rsplit('/')
                            .next()
                            .filter(|s| !s.is_empty())
                            .map(|s| s.to_string());
                        shared
                            .downloads_mgr
                            .begin(shared, &v.url, name.as_deref(), None);
                    } else {
                        shared.set_notice(
                            "HLS/DASH to strumienie — pobranie wymaga ffmpeg. Niedostępne.",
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
        _ => return,
    }
    shared.settings.borrow().save(&shared.db);
    shared.push_state();
}

fn set_launch_at_startup(enabled: bool) {
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => return,
    };
    let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    if enabled {
        let _ = std::process::Command::new("reg")
            .args([
                "add", key, "/v", "GitSurf", "/t", "REG_SZ", "/d",
                &format!("\"{}\"", exe.display()), "/f",
            ])
            .output();
    } else {
        let _ = std::process::Command::new("reg")
            .args(["delete", key, "/v", "GitSurf", "/f"])
            .output();
    }
}
