use crate::browser::BrowserShared;
use std::rc::Rc;
use tao::dpi::{PhysicalPosition, PhysicalSize};
use wry::{NewWindowFeatures, NewWindowResponse, Rect, WebView, WebViewBuilder};

/// Skrypt wstrzykiwany do każdej strony: przechwytuje prawoklik (PPM) na linku,
/// blokuje natywne menu przeglądarki, pokazuje własne menu kontekstowe z opcjami:
/// - Otwórz w nowej zakładce
/// - Otwórz w nowym oknie
/// - Kopiuj adres linku
/// i wysyła odpowiednie IPC do Rust.
pub const CONTEXT_MENU_JS: &str = r#"(function(){
  function showMenu(e, link){
    e.preventDefault();
    e.stopPropagation();
    var old = document.getElementById('gitsurf-context-menu');
    if(old) old.remove();
    var url = link.href;
    var text = link.textContent.trim();
    var menu = document.createElement('div');
    menu.id = 'gitsurf-context-menu';
    menu.style.cssText = 'position:fixed;left:' + e.clientX + 'px;top:' + e.clientY + 'px;background:#23232e;border:1px solid #444;padding:4px 0;min-width:220px;box-shadow:0 2px 12px rgba(0,0,0,0.5);z-index:2147483647;font-family:sans-serif;font-size:13px;border-radius:4px;user-select:none;';
    function addItem(label, action, value){
      var item = document.createElement('div');
      item.textContent = label;
      item.style.cssText = 'padding:8px 14px;color:#eee;cursor:pointer;white-space:nowrap;';
      item.onmouseover = function(){ this.style.background='#3a3a4a'; };
      item.onmouseout = function(){ this.style.background=''; };
      item.onclick = function(){
        try{ window.ipc.postMessage(JSON.stringify({action:action, value:value})); } catch(e){}
        hideMenu();
      };
      menu.appendChild(item);
      return item;
    }
    function addSeparator(){
      var sep = document.createElement('div');
      sep.style.cssText = 'height:1px;background:#444;margin:4px 0;';
      menu.appendChild(sep);
    }
    // Opcje menu
    addItem('Otwórz w nowej zakładce', 'open_link_new_tab', url);
    addItem('Otwórz w nowym oknie', 'open_link_new_window', url);
    addSeparator();
    addItem('Kopiuj adres linku', 'copy_link_address', url);
    if(text){
      addItem('Kopiuj tekst linku', 'copy_link_text', text);
      addSeparator();
    }
    addItem('Otwórz w karcie prywatnej', 'open_link_private_tab', url);
    document.body.appendChild(menu);
    function hideMenu(){
      menu.remove();
      document.removeEventListener('click', onClick, true);
      document.removeEventListener('contextmenu', onContext, true);
    }
    function onClick(ev){
      if(!menu.contains(ev.target)) hideMenu();
    }
    function onContext(ev){
      ev.preventDefault();
      ev.stopPropagation();
      hideMenu();
    }
    // Użyj capture=true by przechwycić kliknięcie przed innymi handlerami
    document.addEventListener('click', onClick, true);
    document.addEventListener('contextmenu', onContext, true);
  }
  document.addEventListener('contextmenu', function(e){
    var link = e.target.closest('a[href]');
    if(link){ showMenu(e, link); }
  }, true); // capture=true by przechwycić przed innymi listenerami
})();"#;

/// Handler `new_window_req`: zamiast otwierać osobne okno przeglądarki (lub blokować),
/// otwiera żądany URL w nowej karcie GitSurf i odrzuca wyskakujące okno.
pub fn new_window_handler(
    shared: &Rc<BrowserShared>,
) -> impl Fn(String, NewWindowFeatures) -> NewWindowResponse + Send + Sync {
    let proxy = shared.proxy.clone();
    move |url, _features| {
        let _ = proxy.send_event(crate::browser::UiEvent::NewTab(Some(url)));
        NewWindowResponse::Deny
    }
}

/// Śledzi natywne zmiany adresu WebView2, również `pushState`, `replaceState`,
/// `popstate` i `#hash`, których nie obejmuje `PageLoadEvent::Finished`.
/// Adres pochodzi z `ICoreWebView2::Source`, a nie z IPC strony, więc strona
/// nie może podszyć się pod inny URL w pasku adresu.
#[cfg(windows)]
fn attach_url_changed(
    webview: &WebView,
    shared: &Rc<BrowserShared>,
    tab_id: u64,
) -> Result<(), String> {
    use webview2_com::{take_pwstr, SourceChangedEventHandler};
    use windows::core::PWSTR;
    use wry::WebViewExtWindows;

    let shared = shared.clone();
    let mut token: i64 = 0;
    unsafe {
        webview.webview().add_SourceChanged(
            &SourceChangedEventHandler::create(Box::new(move |sender, _args| {
                let Some(sender) = sender else { return Ok(()) };
                let mut raw_url = PWSTR::null();
                if sender.Source(&mut raw_url).is_err() {
                    return Ok(());
                }
                let url = take_pwstr(raw_url);
                if url.is_empty() {
                    return Ok(());
                }
                let changed = {
                    let mut tabs = shared.tabs.borrow_mut();
                    match tabs.iter_mut().find(|tab| tab.id == tab_id) {
                        Some(tab) if tab.url != url => {
                            tab.url = url;
                            true
                        }
                        _ => false,
                    }
                };
                if changed {
                    shared.mark_session_dirty();
                    shared.push_state();
                }
                Ok(())
            })),
            &mut token,
        )
    }
    .map_err(|e| format!("add_SourceChanged: {e}"))
}

#[cfg(not(windows))]
fn attach_url_changed(
    _webview: &WebView,
    _shared: &Rc<BrowserShared>,
    _tab_id: u64,
) -> Result<(), String> {
    Ok(())
}

pub struct Tab {
    pub id: u64,
    pub webview: WebView,
    pub title: String,
    pub url: String,
    pub favicon: Option<String>,
    pub pinned: bool,
    pub loading: bool,
}

#[derive(Clone)]
pub struct ClosedTab {
    pub url: String,
    pub title: String,
}

pub fn content_rect(shared: &BrowserShared) -> Rect {
    let (w, h) = shared
        .window
        .borrow()
        .as_ref()
        .map(|win| {
            let s = win.inner_size();
            (s.width, s.height)
        })
        .unwrap_or((1280, 800));
    let top = shared.chrome_height.get() as u32;
    let side_panel = shared.panel_open.get()
        && !matches!(shared.panel_section.borrow().as_str(), "about" | "menu");
    let panel_w = if side_panel {
        crate::browser::PANEL_WIDTH
    } else {
        0
    };
    Rect {
        position: PhysicalPosition {
            x: 0,
            y: top as i32,
        }
        .into(),
        size: PhysicalSize {
            width: w.saturating_sub(panel_w),
            height: h.saturating_sub(top),
        }
        .into(),
    }
}

pub fn hidden_rect() -> Rect {
    Rect {
        position: PhysicalPosition { x: -32000, y: -32000 }.into(),
        size: PhysicalSize { width: 1, height: 1 }.into(),
    }
}

impl BrowserShared {
    pub fn new_tab(self: &Rc<Self>, url: Option<String>) {
        crate::utils::ipc_log("[new_tab] start");
        let id = self.alloc_id();
        let start_url = url
            .filter(|u| !u.trim().is_empty())
            .map(|u| normalize_tab_url(&u, &self.settings.borrow()))
            .unwrap_or_else(|| "https://www.google.com".to_string());

        let is_first = self.tabs.borrow().is_empty();
        let bounds = if is_first {
            content_rect(self)
        } else {
            hidden_rect()
        };

        let init_script = format!(
            "{}{}",
            crate::passwords::DETECT_JS,
            if self.shield.enabled.load(std::sync::atomic::Ordering::Relaxed) {
                self.shield.inject_script()
            } else {
                String::new()
            }
        );

        let webview = self.create_tab_webview(
            id,
            bounds,
            init_script,
            Some(start_url.clone()),
            None,
        );

        self.tabs.borrow_mut().push(Tab {
            id,
            webview,
            title: String::new(),
            url: start_url,
            favicon: None,
            pinned: false,
            loading: true,
        });
        self.mark_session_dirty();
        let len = self.tabs.borrow().len();
        self.active_tab.set(len - 1);
        self.relayout();
        self.push_state();
    }

    /// ZakĂ„Ä…Ă˘â‚¬Ĺˇadka Ä‚ËĂ˘â€šÂ¬ÄąÄľPobrane plikiÄ‚ËĂ˘â€šÂ¬ÄąÄ„ Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ wewnÄ‚â€žĂ˘â€žËtrzna strona GitSurf (nie http).
    pub fn new_downloads_tab(self: &Rc<Self>) {
        let id = self.alloc_id();
        let is_first = self.tabs.borrow().is_empty();
        let bounds = if is_first {
            content_rect(self)
        } else {
            hidden_rect()
        };
        let init_script = format!(
            "{}{}",
            crate::passwords::DETECT_JS,
            if self.shield.enabled.load(std::sync::atomic::Ordering::Relaxed) {
                self.shield.inject_script()
            } else {
                String::new()
            }
        );
        let html = include_str!("../../../assets/downloads.html")
            .replace("<!--CSS-->", include_str!("../../../assets/css/app.css"))
            .replace("<!--I18N-->", include_str!("../../../assets/js/i18n.js"))
            .replace("<!--JS-->", include_str!("../../../assets/js/downloads.js"));
        let webview = self.create_tab_webview(id, bounds, init_script, None, Some(html));

        self.tabs.borrow_mut().push(Tab {
            id,
            webview,
            title: "Pobrane pliki".to_string(),
            url: "gitsurf://downloads".to_string(),
            favicon: None,
            pinned: false,
            loading: false,
        });
        self.downloads_tab_id.set(Some(id));
        self.panel_open.set(false);
        self.layout_panel();
        self.mark_session_dirty();
        let len = self.tabs.borrow().len();
        self.active_tab.set(len - 1);
        self.relayout();
        self.push_state();
    }

    /// ZakĂ„Ä…Ă˘â‚¬Ĺˇadka Ä‚ËĂ˘â€šÂ¬ÄąÄľUstawieniaÄ‚ËĂ˘â€šÂ¬ÄąÄ„ Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ wewnÄ‚â€žĂ˘â€žËtrzna strona GitSurf (nie http).
    pub fn new_settings_tab(self: &Rc<Self>) {
        let id = self.alloc_id();
        let is_first = self.tabs.borrow().is_empty();
        let bounds = if is_first {
            content_rect(self)
        } else {
            hidden_rect()
        };
        let init_script = format!(
            "{}{}",
            crate::passwords::DETECT_JS,
            if self.shield.enabled.load(std::sync::atomic::Ordering::Relaxed) {
                self.shield.inject_script()
            } else {
                String::new()
            }
        );
        let html = include_str!("../../../assets/settings.html")
            .replace("<!--CSS-->", include_str!("../../../assets/css/app.css"))
            .replace("<!--PROMPT-->", include_str!("../../../assets/js/prompt.js"))
            .replace("<!--I18N-->", include_str!("../../../assets/js/i18n.js"))
            .replace("<!--JS-->", include_str!("../../../assets/js/settings.js"));
        let webview = self.create_tab_webview(id, bounds, init_script, None, Some(html));

        self.tabs.borrow_mut().push(Tab {
            id,
            webview,
            title: "Ustawienia".to_string(),
            url: "gitsurf://settings".to_string(),
            favicon: None,
            pinned: false,
            loading: false,
        });
        self.settings_tab_id.set(Some(id));
        self.panel_open.set(false);
        self.close_about();
        self.layout_panel();
        self.mark_session_dirty();
        let len = self.tabs.borrow().len();
        self.active_tab.set(len - 1);
        self.relayout();
        self.push_state();
    }

    /// Karta Ä‚ËĂ˘â€šÂ¬ÄąÄľBibliotekaÄ‚ËĂ˘â€šÂ¬ÄąÄ„ Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ peĂ„Ä…Ă˘â‚¬Ĺˇnoekranowy panel z lewym sidebarem
    /// (historia, zakĂ„Ä…Ă˘â‚¬Ĺˇadki, hasĂ„Ä…Ă˘â‚¬Ĺˇa, shield, video, rozszerzenia, pomoc).
    /// Jedna karta jest ponownie uĂ„Ä…Ă„Ëťywana Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ sekcja przeĂ„Ä…Ă˘â‚¬ĹˇÄ‚â€žĂ˘â‚¬Â¦czana przez JS.
    pub fn open_library(self: &Rc<Self>, section: String) {
        // IstniejÄ‚â€žĂ˘â‚¬Â¦ca karta Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ przeĂ„Ä…Ă˘â‚¬ĹˇÄ‚â€žĂ˘â‚¬Â¦cz sekcjÄ‚â€žĂ˘â€žË i aktywuj.
        if let Some(id) = self.library_tab_id.get() {
            let exists = self.tabs.borrow().iter().any(|t| t.id == id);
            if exists {
                {
                    let tabs = self.tabs.borrow();
                    if let Some(tab) = tabs.iter().find(|t| t.id == id) {
                        let s = serde_json::to_string(&section)
                            .unwrap_or_else(|_| "\"videos_dl\"".into());
                        let _ = tab.webview.evaluate_script(&format!(
                            "window.__gitsurfSetSection&&window.__gitsurfSetSection({s})"
                        ));
                    }
                }
                self.panel_open.set(false);
                self.close_about();
                if let Some(pos) = self.tabs.borrow().iter().position(|t| t.id == id) {
                    self.active_tab.set(pos);
                }
                self.relayout();
                self.push_state();
                return;
            }
            self.library_tab_id.set(None);
        }
        // Nowa karta.
        let id = self.alloc_id();
        let is_first = self.tabs.borrow().is_empty();
        let bounds = if is_first {
            content_rect(self)
        } else {
            hidden_rect()
        };
        let init_script = format!(
            "{}{}",
            crate::passwords::DETECT_JS,
            if self.shield.enabled.load(std::sync::atomic::Ordering::Relaxed) {
                self.shield.inject_script()
            } else {
                String::new()
            }
        );
        let html = include_str!("../../../assets/library.html")
            .replace("<!--CSS-->", include_str!("../../../assets/css/app.css"))
            .replace("<!--SECTION-->", &section)
            .replace("<!--PROMPT-->", include_str!("../../../assets/js/prompt.js"))
            .replace("<!--I18N-->", include_str!("../../../assets/js/i18n.js"))
            .replace("<!--JS-->", include_str!("../../../assets/js/panel.js"));
        let webview = self.create_tab_webview(id, bounds, init_script, None, Some(html));
        let title = match section.as_str() {
            "history" => "Historia",
            "bookmarks" => "ZakĂ„Ä…Ă˘â‚¬Ĺˇadki",
            "passwords" => "HasĂ„Ä…Ă˘â‚¬Ĺˇa",
            "shield" => "GitSurf Shield",
            "videos_dl" => "Pobrane filmy",
            "extensions" => "Rozszerzenia",
            "help" => "Pomoc",
            "about" => "O programie",
            _ => "Biblioteka",
        }
        .to_string();
        self.tabs.borrow_mut().push(Tab {
            id,
            webview,
            title,
            url: format!("gitsurf://library/{section}"),
            favicon: None,
            pinned: false,
            loading: false,
        });
        self.library_tab_id.set(Some(id));
        self.panel_open.set(false);
        self.close_about();
        self.mark_session_dirty();
        let len = self.tabs.borrow().len();
        self.active_tab.set(len - 1);
        self.relayout();
        self.push_state();
    }

    /// Przywraca poprzedniÄ‚â€žĂ˘â‚¬Â¦ sesjÄ‚â€žĂ˘â€žË z SQLite Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ tworzy prawdziwe instancje
    /// WebView2 dla kaĂ„Ä…Ă„Ëťdej zapisanej karty (ukryte oprĂ„â€šÄąâ€šcz aktywnej).
    /// Zwraca true, jeĂ„Ä…Ă˘â‚¬Ĺźli sesja zostaĂ„Ä…Ă˘â‚¬Ĺˇa przywrĂ„â€šÄąâ€šcona.
    pub fn restore_session(self: &Rc<Self>) -> bool {
        let Some((active_pos, mut saved)) = crate::sessions::load(&self.db) else {
            return false;
        };
        // WewnÄ‚â€žĂ˘â€žËtrzne strony GitSurf (gitsurf://) nie sÄ‚â€žĂ˘â‚¬Â¦ adresami http Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ
        // pomijamy je przy restore (sÄ‚â€žĂ˘â‚¬Â¦ odtwarzalne z menu).
        saved.retain(|t| !t.url.starts_with("gitsurf://"));
        if saved.is_empty() {
            return false;
        }
        if self.tabs.borrow().is_empty() == false {
            return false; // juĂ„Ä…Ă„Ëť sÄ‚â€žĂ˘â‚¬Â¦ karty Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ nie nadpisuj
        }
        let count = saved.len();
        for (i, st) in saved.iter().enumerate() {
            let id = self.alloc_id();
            let bounds = if i == active_pos { content_rect(self) } else { hidden_rect() };
            let init_script = format!(
                "{}{}",
                crate::passwords::DETECT_JS,
                if self.shield.enabled.load(std::sync::atomic::Ordering::Relaxed) {
                    self.shield.inject_script()
                } else {
                    String::new()
                }
            );
            let url = normalize_tab_url(&st.url, &self.settings.borrow());
            let webview = self.create_tab_webview(id, bounds, init_script, Some(url.clone()), None);
            self.tabs.borrow_mut().push(Tab {
                id,
                webview,
                title: st.title.clone(),
                url,
                favicon: None,
                pinned: st.pinned,
                loading: true,
            });
        }
        self.active_tab.set(active_pos.min(count.saturating_sub(1)));
        self.last_session_save.set(Some(std::time::Instant::now()));
        self.relayout();
        self.push_state();
        true
    }

    fn create_tab_webview(
        self: &Rc<Self>,
        id: u64,
        bounds: Rect,
        init_script: String,
        url: Option<String>,
        html: Option<String>,
    ) -> WebView {
        let shared_ipc = self.clone();
        let shared_title = self.clone();
        let shared_load = self.clone();
        let shared_dl_start = self.clone();
        let shield_net = self.shield.clone();
        let tab_id = id;
        // WewnÄ‚â€žĂ˘â€žËtrzne strony GitSurf (html=Some) mogÄ‚â€žĂ˘â‚¬Â¦ woĂ„Ä…Ă˘â‚¬ĹˇaÄ‚â€žĂ˘â‚¬Ë‡ peĂ„Ä…Ă˘â‚¬Ĺˇne API UI;
        // zwykĂ„Ä…Ă˘â‚¬Ĺˇe strony Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ tylko video/favicon/shortcut/credential_*.
        let is_internal = html.is_some();
        let mut init_script = init_script;
        init_script.push_str(CONTEXT_MENU_JS);
        let mut web_ctx = self.web_context.borrow_mut();

        let mut builder = WebViewBuilder::new_with_web_context(&mut web_ctx)
            .with_bounds(bounds)
            .with_initialization_script(init_script)
            .with_ipc_handler(move |request| {
                if let Ok(msg) = serde_json::from_str::<crate::browser::UiMessage>(request.body()) {
                    let action = msg.action.clone();
                    match action.as_str() {
                        "favicon" => {
                            if let Some(url) = msg.url {
                                if let Some(tab) = shared_ipc
                                    .tabs
                                    .borrow_mut()
                                    .iter_mut()
                                    .find(|t| t.id == tab_id)
                                {
                                    tab.favicon = Some(url);
                                }
                                shared_ipc.push_state();
                            }
                        }
                        "shortcut" => {
                            if let Some(key) = msg.value {
                                shared_ipc.handle_shortcut(&key);
                            }
                        }
                        "credential_detected" => {
                            if let (Some(o), Some(u), Some(p)) =
                                (msg.origin, msg.username, msg.password)
                            {
                                shared_ipc.handle_credential_detected(o, u, p);
                            }
                        }
                        "credential_lookup" => {
                            if let Some(o) = msg.origin {
                                shared_ipc.handle_credential_lookup(tab_id, o);
                            }
                        }
                        "open_link_new_tab" => {
                            if let Some(url) = msg.value {
                                // Tworzenie WebView2 wewnątrz callbacku IPC blokuje UI —
                                // nową kartę tworzy pętla zdarzeń, tak jak przy Ctrl+T.
                                let _ = shared_ipc.proxy.send_event(crate::browser::UiEvent::NewTab(Some(url)));
                            }
                        }
                        "open_link_new_window" => {
                            if let Some(url) = msg.value {
                                let _ = shared_ipc.proxy.send_event(crate::browser::UiEvent::NewWindow(Some(url)));
                            }
                        }
                        "copy_link_address" => {
                            if let Some(url) = msg.value {
                                // Użyj evaluate_script by skopiować do schowka w kontekście WebView2
                                let js = format!("navigator.clipboard.writeText({}).then(()=>{{}},()=>{{}});", serde_json::to_string(&url).unwrap_or_else(|_| "\"\"".to_string()));
                                if let Some(tab) = shared_ipc.tabs.borrow().iter().find(|t| t.id == tab_id) {
                                    let _ = tab.webview.evaluate_script(&js);
                                }
                            }
                        }
                        "copy_link_text" => {
                            if let Some(text) = msg.value {
                                let js = format!("navigator.clipboard.writeText({}).then(()=>{{}},()=>{{}});", serde_json::to_string(&text).unwrap_or_else(|_| "\"\"".to_string()));
                                if let Some(tab) = shared_ipc.tabs.borrow().iter().find(|t| t.id == tab_id) {
                                    let _ = tab.webview.evaluate_script(&js);
                                }
                            }
                        }
                        "open_link_private_tab" => {
                            if let Some(url) = msg.value {
                                let _ = shared_ipc.proxy.send_event(crate::browser::UiEvent::NewWindowPrivate(Some(url)));
                            }
                        }
                        _ => {
                            // Tylko wewnÄ‚â€žĂ˘â€žËtrzne strony GitSurf (pobrane pliki,
                            // ustawienia) mogÄ‚â€žĂ˘â‚¬Â¦ woĂ„Ä…Ă˘â‚¬ĹˇaÄ‚â€žĂ˘â‚¬Ë‡ uprzywilejowane akcje.
                            // ZwykĂ„Ä…Ă˘â‚¬Ĺˇa strona internetowa nie moĂ„Ä…Ă„Ëťe np. wywoĂ„Ä…Ă˘â‚¬ĹˇaÄ‚â€žĂ˘â‚¬Ë‡
                            // reveal_credential ani clear_browsing_data.
                            if is_internal {
                                crate::browser::handle_ui_message(&shared_ipc, msg);
                            }
                        }
                    }
                }
            })
            .with_document_title_changed_handler(move |title| {
                if let Some(tab) = shared_title
                    .tabs
                    .borrow_mut()
                    .iter_mut()
                    .find(|t| t.id == tab_id)
                {
                    tab.title = title;
                }
                shared_title.push_state();
            })
            .with_on_page_load_handler(move |event, url| {
                match event {
                    wry::PageLoadEvent::Started => {
                        if let Some(tab) = shared_load
                            .tabs
                            .borrow_mut()
                            .iter_mut()
                            .find(|t| t.id == tab_id)
                        {
                            tab.loading = true;
                        }
                        shared_load.push_state();
                    }
                    wry::PageLoadEvent::Finished => {
                        let (title, favicon) = shared_load
                            .tabs
                            .borrow()
                            .iter()
                            .find(|t| t.id == tab_id)
                            .map(|t| (t.title.clone(), t.favicon.clone().unwrap_or_default()))
                            .unwrap_or_default();
                        {
                            if let Some(tab) = shared_load
                                .tabs
                                .borrow_mut()
                                .iter_mut()
                                .find(|t| t.id == tab_id)
                            {
                                tab.url = url.clone();
                                tab.loading = false;
                            }
                        }
                        if shared_load.settings.borrow().remember_history
                            && !shared_load.inprivate
                            && (url.starts_with("http://") || url.starts_with("https://"))
                        {
                            crate::history::add(&shared_load.db, &url, &title, &favicon);
                        }
                        shared_load.mark_session_dirty();
                        shared_load.push_state();
                    }
                }
            })
            .with_new_window_req_handler(new_window_handler(self))
            .with_download_started_handler({
                let shared_dl = shared_dl_start.clone();
                move |url, path| {
                    // Pobieranie inicjowane ze strony robi SAM WebView2 Ă˘â‚¬â€ť
                    // ma cookies sesji, redirecty i podpisane URL-e CDN.
                    // Nasz reqwest nie ma cookies, wiĂ„â„˘c linki wymagajĂ„â€¦ce
                    // logowania zwracaÄąâ€šy stronĂ„â„˘ HTML zamiast pliku.
                    // Ustawiamy ResultFilePath na nasz folder pobierania.
                    if url.starts_with("http://") || url.starts_with("https://") {
                        // WebView2 nie renderuje PDF Ă˘â‚¬â€ť zamiast pobieraĂ„â€ˇ,
                        // otwieramy wbudowany viewer pdf.js w nowej karcie.
                        if is_pdf_url(&url) {
                            let encoded = url::form_urlencoded::byte_serialize(url.as_bytes())
                                .collect::<String>();
                            shared_dl.new_tab(Some(format!(
                                "https://mozilla.github.io/pdf.js/web/viewer.html?file={encoded}"
                            )));
                            return false;
                        }
                        let name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string());
                        if let Some(dest) = shared_dl
                            .downloads_mgr
                            .native_begin(&shared_dl, &url, name.as_deref())
                        {
                            *path = dest;
                        }
                    }
                    true
                }
            })
            .with_download_completed_handler({
                let shared_dl = shared_dl_start.clone();
                move |_url, path, success| {
                    shared_dl
                        .downloads_mgr
                        .native_finish(&shared_dl, path.as_ref(), success);
                }
            });
        if let Some(u) = url {
            builder = builder.with_url(&u);
        }
        if let Some(h) = html {
            builder = builder.with_html(h);
        }
        let webview = builder
            .build_as_child(
                self.window
                    .borrow()
                    .as_ref()
                    .expect("Okno nie jest dostÄ‚â€žĂ˘â€žËpne"),
            )
            .expect("Nie moĂ„Ä…Ă„Ëťna utworzyÄ‚â€žĂ˘â‚¬Ë‡ karty WebView2");
        // GitSurf Shield Ă˘â‚¬â€ť filtr ÄąÄ˝Ă„â€¦daÄąâ€ž sieciowych (WebResourceRequested).
        // Tylko dla stron http(s); strony wewnĂ„â„˘trzne GitSurf nie Äąâ€šadujĂ„â€¦
        // zasobÄ‚Ĺ‚w zewnĂ„â„˘trznych. Handler sam sprawdza shield.enabled.
        if let Err(e) = attach_url_changed(&webview, self, id) {
            crate::utils::ipc_log(&format!("[tabs] Nie można podłączyć SourceChanged: {e}"));
        }
        if !is_internal {
            let _ = crate::adblock::attach_net_filter(&webview, shield_net);
        }
        webview
    }

    pub fn close_tab(self: &Rc<Self>, id: u64) {
        let was_active = self.active_tab_id() == Some(id);
        if self.downloads_tab_id.get() == Some(id) {
            self.downloads_tab_id.set(None);
        }
        if self.settings_tab_id.get() == Some(id) {
            self.settings_tab_id.set(None);
        }
        if self.library_tab_id.get() == Some(id) {
            self.library_tab_id.set(None);
        }
        let removed_pos = {
            let mut tabs = self.tabs.borrow_mut();
            if let Some(pos) = tabs.iter().position(|t| t.id == id) {
                let tab = tabs.remove(pos);
                let mut closed = self.closed_tabs.borrow_mut();
                closed.insert(
                    0,
                    ClosedTab {
                        url: tab.url.clone(),
                        title: tab.title.clone(),
                    },
                );
                closed.truncate(10);
                Some(pos)
            } else {
                None
            }
        };
        if self.tabs.borrow().is_empty() {
            let _ = self.proxy.send_event(crate::browser::UiEvent::NewTab(None));
            return;
        }
        let len = self.tabs.borrow().len();
        if was_active {
            // ZamkniÄ‚â€žĂ˘â€žËto aktywnÄ‚â€žĂ˘â‚¬Â¦ Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ przeskocz na sÄ‚â€žĂ˘â‚¬Â¦siedniÄ‚â€žĂ˘â‚¬Â¦ (poprzedniÄ‚â€žĂ˘â‚¬Â¦
            // pozycjÄ‚â€žĂ˘â€žË, przyciÄ‚â€žĂ˘â€žËtÄ‚â€žĂ˘â‚¬Â¦ do zakresu).
            self.active_tab
                .set(len.saturating_sub(1).min(self.active_tab.get()));
        } else if let Some(pos) = removed_pos {
            // ZamkniÄ‚â€žĂ˘â€žËto kartÄ‚â€žĂ˘â€žË PRZED aktywnÄ‚â€žĂ˘â‚¬Â¦ Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ indeks aktywnej siÄ‚â€žĂ˘â€žË
            // przesuwa, inaczej wskazywaĂ„Ä…Ă˘â‚¬Ĺˇby poza zakres i Ă„Ä…Ă„Ëťadna karta
            // by siÄ‚â€žĂ˘â€žË nie pokazaĂ„Ä…Ă˘â‚¬Ĺˇa (biaĂ„Ä…Ă˘â‚¬Ĺˇe tĂ„Ä…Ă˘â‚¬Ĺˇo).
            let cur = self.active_tab.get();
            if pos < cur {
                self.active_tab.set(cur.saturating_sub(1).min(len.saturating_sub(1)));
            }
        }
        // Zawsze przytnij indeks do zakresu (bezpieczeĂ„Ä…Ă˘â‚¬Ĺľstwo).
        let cur = self.active_tab.get();
        if cur >= len {
            self.active_tab.set(len.saturating_sub(1));
        }
        self.mark_session_dirty();
        self.relayout();
        self.push_state();
    }

    pub fn restore_closed_tab(self: &Rc<Self>) {
        let closed = {
            let mut c = self.closed_tabs.borrow_mut();
            if c.is_empty() {
                None
            } else {
                Some(c.remove(0))
            }
        };
        if let Some(c) = closed {
            let label = if c.title.is_empty() { c.url.clone() } else { c.title.clone() };
            self.new_tab(Some(c.url));
            self.set_notice(&format!("PrzywrĂ„â€šÄąâ€šcono: {label}"));
        }
    }

    pub fn switch_tab(self: &Rc<Self>, id: u64) {
        if let Some(pos) = self.tabs.borrow().iter().position(|t| t.id == id) {
            self.active_tab.set(pos);
            self.mark_session_dirty();
            self.relayout();
            self.push_state();
        }
    }

    pub fn step_tab(self: &Rc<Self>, forward: bool) {
        let len = self.tabs.borrow().len();
        if len == 0 {
            return;
        }
        let cur = self.active_tab.get();
        let next = if forward {
            (cur + 1) % len
        } else {
            (cur + len - 1) % len
        };
        self.active_tab.set(next);
        self.mark_session_dirty();
        self.relayout();
        self.push_state();
    }

    pub fn reorder_tab(self: &Rc<Self>, from_id: u64, to_id: u64) {
        let mut tabs = self.tabs.borrow_mut();
        let from = match tabs.iter().position(|t| t.id == from_id) {
            Some(p) => p,
            None => return,
        };
        let to = match tabs.iter().position(|t| t.id == to_id) {
            Some(p) => p,
            None => return,
        };
        let active_id = tabs.get(self.active_tab.get()).map(|t| t.id);
        let tab = tabs.remove(from);
        let to = if from < to { to - 1 } else { to };
        tabs.insert(to, tab);
        drop(tabs);
        if let Some(aid) = active_id {
            if let Some(pos) = self.tabs.borrow().iter().position(|t| t.id == aid) {
                self.active_tab.set(pos);
            }
        }
        self.mark_session_dirty();
        self.relayout();
        self.push_state();
    }

    pub fn toggle_pin(self: &Rc<Self>, id: u64) {
        if let Some(tab) = self.tabs.borrow_mut().iter_mut().find(|t| t.id == id) {
            tab.pinned = !tab.pinned;
        }
        self.mark_session_dirty();
        self.push_state();
    }

    pub fn relayout(self: &Rc<Self>) {
        let rect = content_rect(self);
        let hidden = hidden_rect();
        let active = self.active_tab.get();
        for (i, tab) in self.tabs.borrow().iter().enumerate() {
            let _ = tab.webview.set_bounds(if i == active { rect } else { hidden });
            // OszczĂ„â„˘dzanie RAM: nieaktywne karty dostajĂ„â€¦ MemoryUsageLevel::Low
            // (WebView2 sam przycina pamiĂ„â„˘Ă„â€ˇ; stan strony pozostaje zachowany).
            #[cfg(windows)]
            {
                use wry::WebViewExtWindows;
                let level = if i == active {
                    wry::MemoryUsageLevel::Normal
                } else {
                    wry::MemoryUsageLevel::Low
                };
                let _ = tab.webview.set_memory_usage_level(level);
            }
        }
        if let Some(chrome) = self.chrome.borrow().as_ref() {
            let (w, _) = self
                .window
                .borrow()
                .as_ref()
                .map(|win| {
                    let s = win.inner_size();
                    (s.width, s.height)
                })
                .unwrap_or((1280, 800));
            let _ = chrome.set_bounds(Rect {
                position: PhysicalPosition { x: 0, y: 0 }.into(),
                size: PhysicalSize {
                    width: w,
                    height: self.chrome_height.get(),
                }
                .into(),
            });
        }
        self.layout_panel();
    }

    pub fn layout_panel(self: &Rc<Self>) {
        // Ä‚ËĂ˘â€šÂ¬ÄąÄľO programieÄ‚ËĂ˘â€šÂ¬ÄąÄ„ Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ osobny overlay tworzony po kartach (na wierzchu
        // w z-order), wyĂ„Ä…Ă˘â‚¬Ĺźrodkowany nad treĂ„Ä…Ă˘â‚¬ĹźciÄ‚â€žĂ˘â‚¬Â¦ strony.
        if let Some(wv) = self.about_wv.borrow().as_ref() {
            let bounds = if self.about_open.get() {
                let (w, h) = self
                    .window
                    .borrow()
                    .as_ref()
                    .map(|win| {
                        let s = win.inner_size();
                        (s.width, s.height)
                    })
                    .unwrap_or((1280, 800));
                let top = self.chrome_height.get();
                let area_h = h.saturating_sub(top);
                let pw = 460u32.min(w.saturating_sub(40));
                let ph = 400u32.min(area_h.saturating_sub(40));
                Rect {
                    position: PhysicalPosition {
                        x: ((w.saturating_sub(pw)) / 2) as i32,
                        y: (top as i32) + ((area_h.saturating_sub(ph)) / 2) as i32,
                    }
                    .into(),
                    size: PhysicalSize {
                        width: pw,
                        height: ph,
                    }
                    .into(),
                }
            } else {
                hidden_rect()
            };
            let _ = wv.set_bounds(bounds);
        }
        let open = self.panel_open.get();
        if let Some(panel) = self.panel.borrow().as_ref() {
            let section = self.panel_section.borrow().clone();
            let (win_w, win_h) = self
                .window
                .borrow()
                .as_ref()
                .map(|win| {
                    let s = win.inner_size();
                    (s.width, s.height)
                })
                .unwrap_or((1280, 800));
            let bounds = if open && section == "menu" {
                // Menu Ä‚ËĂ‚ÂĂ‚Â° Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ overlay pod paskiem narzÄ‚â€žĂ˘â€žËdzi, nad treĂ„Ä…Ă˘â‚¬ĹźciÄ‚â€žĂ˘â‚¬Â¦ strony.
                let top = crate::browser::CHROME_HEIGHT as i32 + 6;
                let avail = win_h.saturating_sub(top as u32 + 12);
                Rect {
                    position: PhysicalPosition { x: 14, y: top }.into(),
                    size: PhysicalSize {
                        width: 292,
                        height: avail.min(600),
                    }
                    .into(),
                }
            } else if open {
                let w = win_w;
                let h = win_h;
                let top = self.chrome_height.get() as i32;
                Rect {
                    position: PhysicalPosition {
                        x: w.saturating_sub(crate::browser::PANEL_WIDTH) as i32,
                        y: top,
                    }
                    .into(),
                    size: PhysicalSize {
                        width: crate::browser::PANEL_WIDTH,
                        height: h.saturating_sub(top as u32),
                    }
                    .into(),
                }
            } else {
                hidden_rect()
            };
            let _ = panel.set_bounds(bounds);
        }
        // Powiadomienie o zapisie hasĂ„Ä…Ă˘â‚¬Ĺˇa Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ pĂ„Ä…Ă˘â‚¬ĹˇywajÄ‚â€žĂ˘â‚¬Â¦ca karta w prawym
        // dolnym rogu treĂ„Ä…Ă˘â‚¬Ĺźci, bez wpĂ„Ä…Ă˘â‚¬Ĺˇywu na layout stron.
        if let Some(wv) = self.cred_wv.borrow().as_ref() {
            let bounds = if self.credential_prompt.borrow().is_some() {
                let (w, h) = self
                    .window
                    .borrow()
                    .as_ref()
                    .map(|win| {
                        let s = win.inner_size();
                        (s.width, s.height)
                    })
                    .unwrap_or((1280, 800));
                let pw = 400u32.min(w.saturating_sub(24));
                let ph = 150u32.min(h.saturating_sub(24));
                Rect {
                    position: PhysicalPosition {
                        x: w.saturating_sub(pw + 16) as i32,
                        y: h.saturating_sub(ph + 16) as i32,
                    }
                    .into(),
                    size: PhysicalSize {
                        width: pw,
                        height: ph,
                    }
                    .into(),
                }
            } else {
                hidden_rect()
            };
            let _ = wv.set_bounds(bounds);
        }
    }

    pub fn toggle_panel(self: &Rc<Self>, section: Option<String>) {
        if self.about_open.get() {
            self.close_about();
            self.relayout();
            self.push_state();
            return;
        }
        if self.panel_open.get() {
            self.panel_open.set(false);
        } else {
            self.panel_open.set(true);
            match section {
                Some(s) => *self.panel_section.borrow_mut() = s,
                None => {
                    if self.panel_section.borrow().as_str() == "about" {
                        *self.panel_section.borrow_mut() = "videos_dl".to_string();
                    }
                }
            }
        }
        // relayout (nie tylko layout_panel): karty muszÄ‚â€žĂ˘â‚¬Â¦ zmieniÄ‚â€žĂ˘â‚¬Ë‡ szerokoĂ„Ä…Ă˘â‚¬ĹźÄ‚â€žĂ˘â‚¬Ë‡
        // zgodnie z content_rect, inaczej zasĂ„Ä…Ă˘â‚¬ĹˇaniajÄ‚â€žĂ˘â‚¬Â¦ panel w z-order.
        self.relayout();
        self.push_state();
    }

    /// Ä‚ËĂ˘â€šÂ¬ÄąÄľO programieÄ‚ËĂ˘â€šÂ¬ÄąÄ„ Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ overlay tworzony leniwie (po kartach, wiÄ‚â€žĂ˘â€žËc jest
    /// na wierzchu w z-order i nie chowa siÄ‚â€žĂ˘â€žË pod treĂ„Ä…Ă˘â‚¬ĹźciÄ‚â€žĂ˘â‚¬Â¦ strony).
    pub fn open_about(self: &Rc<Self>) {
        // Ten sam problem z-order co menu Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ odtwarzaj webview przy
        // kaĂ„Ä…Ă„Ëťdym otwarciu, by overlay byĂ„Ä…Ă˘â‚¬Ĺˇ na wierzchu.
        self.about_wv.borrow_mut().take();
        let html = include_str!("../../../assets/about.html")
            .replace("<!--CSS-->", include_str!("../../../assets/css/app.css"))
            .replace("<!--I18N-->", include_str!("../../../assets/js/i18n.js"));
        let shared_ipc = self.clone();
        let mut web_ctx = self.web_context.borrow_mut();
        let wv = WebViewBuilder::new_with_web_context(&mut web_ctx)
            .with_bounds(hidden_rect())
            .with_html(html)
            .with_ipc_handler(crate::browser::ui_ipc_handler(shared_ipc))
            .build_as_child(
                self.window
                    .borrow()
                    .as_ref()
                    .expect("Okno nie jest dostÄ‚â€žĂ˘â€žËpne"),
            )
            .expect("Nie moĂ„Ä…Ă„Ëťna utworzyÄ‚â€žĂ˘â‚¬Ë‡ okna Ä‚ËĂ˘â€šÂ¬ÄąÄľO programieÄ‚ËĂ˘â€šÂ¬ÄąÄ„");
        *self.about_wv.borrow_mut() = Some(wv);
        self.about_open.set(true);
    }

    pub fn close_about(self: &Rc<Self>) {
        self.about_open.set(false);
    }

    /// Overlay powiadomienia o zapisie hasĂ„Ä…Ă˘â‚¬Ĺˇa Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ odtwarzany przy kaĂ„Ä…Ă„Ëťdym
    /// pokazaniu, by byĂ„Ä…Ă˘â‚¬Ĺˇ najwyĂ„Ä…Ă„Ëťej w z-order (ponad kartami).
    pub fn refresh_cred_overlay(self: &Rc<Self>) {
        self.cred_wv.borrow_mut().take();
        let html = include_str!("../../../assets/credential.html")
            .replace("<!--CSS-->", include_str!("../../../assets/css/app.css"))
            .replace("<!--I18N-->", include_str!("../../../assets/js/i18n.js"))
            .replace("<!--JS-->", include_str!("../../../assets/js/credential.js"));
        let shared_ipc = self.clone();
        let mut web_ctx = self.web_context.borrow_mut();
        let wv = WebViewBuilder::new_with_web_context(&mut web_ctx)
            .with_bounds(hidden_rect())
            .with_transparent(true)
            .with_html(html)
            .with_ipc_handler(crate::browser::ui_ipc_handler(shared_ipc))
            .build_as_child(
                self.window
                    .borrow()
                    .as_ref()
                    .expect("Okno nie jest dostÄ‚â€žĂ˘â€žËpne"),
            )
            .expect("Nie moĂ„Ä…Ă„Ëťna utworzyÄ‚â€žĂ˘â‚¬Ë‡ powiadomienia o haĂ„Ä…Ă˘â‚¬Ĺźle");
        *self.cred_wv.borrow_mut() = Some(wv);
        self.layout_panel();
    }

    /// Menu Ä‚ËĂ‚ÂĂ‚Â° Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ osobny overlay webview, tworzony leniwie (po kartach,
    /// wiÄ‚â€žĂ˘â€žËc jest na wierzchu w z-order).
    pub fn toggle_menu_overlay(self: &Rc<Self>) {
        if self.menu_open.get() {
            self.menu_open.set(false);
            if let Some(wv) = self.menu_wv.borrow().as_ref() {
                let _ = wv.set_bounds(hidden_rect());
            }
            return;
        }
        // Overlay musi byÄ‚â€žĂ˘â‚¬Ë‡ NAJWYĂ„Ä…Ă‚Â»SZY w z-order Ä‚ËĂ˘â€šÂ¬Ă˘â‚¬ĹĄ pozycje menu mogÄ‚â€žĂ˘â‚¬Â¦
        // tworzyÄ‚â€žĂ˘â‚¬Ë‡ karty (np. Ä‚ËĂ˘â€šÂ¬ÄąÄľNowa kartaÄ‚ËĂ˘â€šÂ¬ÄąÄ„), ktĂ„â€šÄąâ€šre przykryĂ„Ä…Ă˘â‚¬Ĺˇyby stary
        // menu_wv. Dlatego przy kaĂ„Ä…Ă„Ëťdym otwarciu tworzony jest nowy
        // webview (lekki, lokalny HTML).
        self.menu_wv.borrow_mut().take();
        let html = include_str!("../../../assets/menu.html")
            .replace("<!--CSS-->", include_str!("../../../assets/css/app.css"))
            .replace("<!--PROMPT-->", include_str!("../../../assets/js/prompt.js"))
            .replace("<!--I18N-->", include_str!("../../../assets/js/i18n.js"))
            .replace("<!--JS-->", include_str!("../../../assets/js/menu.js"));
        let shared_ipc = self.clone();
        let mut web_ctx = self.web_context.borrow_mut();
        let wv = WebViewBuilder::new_with_web_context(&mut web_ctx)
            .with_bounds(hidden_rect())
            .with_html(html)
            .with_ipc_handler(crate::browser::ui_ipc_handler(shared_ipc))
            .build_as_child(
                self.window
                    .borrow()
                    .as_ref()
                    .expect("Okno nie jest dostÄ‚â€žĂ˘â€žËpne"),
            )
            .expect("Nie moĂ„Ä…Ă„Ëťna utworzyÄ‚â€žĂ˘â‚¬Ë‡ menu WebView2");
        *self.menu_wv.borrow_mut() = Some(wv);
        self.menu_open.set(true);
        // Menu zaczyna siÄ‚â€žĂ˘â€žË tuĂ„Ä…Ă„Ëť pod przyciskiem Ä‚ËĂ‚ÂĂ‚Â° (koniec navrow),
        // niezaleĂ„Ä…Ă„Ëťnie od paska zakĂ„Ä…Ă˘â‚¬Ĺˇadek/dialogu haseĂ„Ä…Ă˘â‚¬Ĺˇ.
        let top = crate::browser::CHROME_HEIGHT as i32 + 6;
        let win_h = self
            .window
            .borrow()
            .as_ref()
            .map(|win| win.inner_size().height)
            .unwrap_or(800);
        let avail = win_h.saturating_sub(top as u32 + 12);
        if let Some(wv) = self.menu_wv.borrow().as_ref() {
            let _ = wv.set_bounds(Rect {
                position: PhysicalPosition { x: 14, y: top }.into(),
                size: PhysicalSize {
                    width: 292,
                    height: avail.min(600),
                }
                .into(),
            });
        }
    }

    pub fn open_panel(self: &Rc<Self>, section: String) {
        if section == "about" {
            self.panel_open.set(false);
            self.open_about();
        } else {
            self.close_about();
            self.panel_open.set(true);
            *self.panel_section.borrow_mut() = section;
        }
        self.relayout();
        self.push_state();
    }

    pub fn handle_shortcut(self: &Rc<Self>, key: &str) {
        match key {
            "t" | "n" => {
                let _ = self.proxy.send_event(crate::browser::UiEvent::NewTab(None));
            }
            "restore" => {
                let _ = self.proxy.send_event(crate::browser::UiEvent::RestoreTab);
            }
            "next_tab" => self.step_tab(true),
            "prev_tab" => self.step_tab(false),
            "w" => {
                if let Some(id) = self.active_tab_id() {
                    self.close_tab(id);
                }
            }
            "r" => {
                let tabs = self.tabs.borrow();
                if let Some(tab) = tabs.get(self.active_tab.get()) {
                    let _ = tab.webview.evaluate_script("location.reload()");
                }
            }
            "l" => {
                if let Some(chrome) = self.chrome.borrow().as_ref() {
                    let _ = chrome.evaluate_script(
                        "var i=document.getElementById('url');if(i){i.focus();i.select();}",
                    );
                }
            }
            _ => {}
        }
    }
}

/// Czy URL wskazuje na plik PDF (po rozszerzeniu w Äąâ€şcieÄąÄ˝ce).
fn is_pdf_url(url: &str) -> bool {
    url::Url::parse(url)
        .ok()
        .map(|u| {
            u.path()
                .rsplit('.')
                .next()
                .map(|e| e.eq_ignore_ascii_case("pdf"))
                .unwrap_or(false)
        })
        .unwrap_or(false)
}

pub fn normalize_tab_url(input: &str, settings: &crate::settings::Settings) -> String {
    let value = input.trim();
    if value.is_empty() {
        return "https://www.google.com".to_string();
    }
    // Asocjacja pliku / przeciĂ„â€¦gniĂ„â„˘cie pliku: Äąâ€şcieÄąÄ˝ka Windows Ă˘â€ â€™ file:/// URL.
    if !value.contains("://")
        && !value.starts_with("file:")
        && std::path::Path::new(value).is_file()
    {
        if let Ok(u) = url::Url::from_file_path(value) {
            return u.to_string();
        }
    }
    if value.starts_with("https://") || value.starts_with("http://") || value.starts_with("file://") {
        return value.to_string();
    }
    // BezpieczeÄąâ€žstwo: blokuj niebezpieczne schematy (javascript:, data:,
    // vbscript:, about:) Ă˘â‚¬â€ť WebView2 mÄ‚Ĺ‚gÄąâ€šby je wykonaĂ„â€ˇ w kontekÄąâ€şcie strony.
    // file: jest dozwolony Ă˘â‚¬â€ť pliki lokalne otwierane przez asocjacje.
    let lower = value.to_lowercase();
    if let Some(scheme) = lower.split(':').next() {
        if lower.contains(':')
            && matches!(scheme, "javascript" | "data" | "vbscript" | "about")
        {
            return "about:blank".to_string();
        }
    }
    if value.contains(' ') || !value.contains('.') {
        return settings.search_url(value);
    }
    format!("https://{value}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_empty_goes_to_google() {
        let s = crate::settings::Settings::default();
        assert_eq!(normalize_tab_url("", &s), "https://www.google.com");
        assert_eq!(normalize_tab_url("   ", &s), "https://www.google.com");
    }

    #[test]
    fn url_keeps_scheme() {
        let s = crate::settings::Settings::default();
        assert_eq!(
            normalize_tab_url("https://example.com/a?b=1", &s),
            "https://example.com/a?b=1"
        );
        assert_eq!(
            normalize_tab_url("http://example.com", &s),
            "http://example.com"
        );
    }

    #[test]
    fn url_bare_domain_gets_https() {
        let s = crate::settings::Settings::default();
        assert_eq!(normalize_tab_url("example.com", &s), "https://example.com");
        assert_eq!(normalize_tab_url("  wiki.rs  ", &s), "https://wiki.rs");
    }

    #[test]
    fn url_query_uses_search_engine() {
        let mut s = crate::settings::Settings::default();
        s.search_engine = "bing".to_string();
        let url = normalize_tab_url("hello world", &s);
        assert!(url.starts_with("https://www.bing.com/search?q="));
        assert!(url.contains("hello%20world"));
    }
}
