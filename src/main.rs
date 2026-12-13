#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adblock;
mod bookmarks;
mod browser;
mod database;
mod downloads;
mod history;
mod passwords;
mod profiles;
mod sessions;
mod settings;
mod utils;
mod video_detector;

use browser::{BrowserShared, UiEvent};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use wry::WebViewBuilder;

fn main() -> wry::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let start_url = args
        .iter()
        .position(|a| a == "--url")
        .and_then(|i| args.get(i + 1))
        .cloned()
        // Domyślna przeglądarka: Windows uruchamia exe z URL-em jako argumentem;
        // asocjacje plików — ze ścieżką pliku lub file:// URL-em.
        .or_else(|| {
            args.iter()
                .skip(1)
                .find(|a| {
                    a.starts_with("http://")
                        || a.starts_with("https://")
                        || a.starts_with("file://")
                        || std::path::Path::new(a.as_str()).is_file()
                })
                .cloned()
        });
    // Okno prywatne: brak trwałego profilu WebView2, historii, sesji i haseł.
    let inprivate = args.iter().any(|a| a == "--inprivate");
    // Profil przeglądarki: --profile <id> (0 = Domyślny).
    let profile_id = args
        .iter()
        .position(|a| a == "--profile")
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(0);
    let profile_name = profiles::name_of(profile_id);

    let event_loop = EventLoopBuilder::<UiEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title(if profile_id == 0 {
            "GitSurf Browser".to_string()
        } else {
            format!("GitSurf — {profile_name}")
        })
        .with_inner_size(LogicalSize::new(1440.0, 900.0))
        .with_min_inner_size(LogicalSize::new(960.0, 640.0))
        .build(&event_loop)
        .expect("Nie można utworzyć okna GitSurf");

    let size = window.inner_size();
    set_window_icon(&window);
    set_dark_chrome(&window);
    // Rejestracja protokołów http/https — w tle, by nie blokować UI
    // (14 procesów reg.exe synchronicznie dało białe okno na kilka sekund).
    std::thread::spawn(register_url_protocols);

    let db = database::Db::open_in(&profiles::data_dir_for(profile_id));
    let settings = settings::Settings::load(&db);
    let shield_enabled = settings.shield_enabled;

    let shield = Arc::new(adblock::Shield::new(shield_enabled));
    if let Some(raw) = db.setting_get("shield_custom") {
        let rules: Vec<String> = raw
            .lines()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        shield.load_custom_rules(&rules);
    }
    let cache_dir = database::data_dir().join("filters");
    // Listy filtrów Shield — stan z ustawień (domyślnie wszystkie włączone).
    let saved_lists = db.setting_get("shield_lists");
    *shield.lists.lock().unwrap() = adblock::lists_from_setting(saved_lists);
    // Liczniki reguł sieciowych per lista z ostatniego refreshu.
    {
        let counts = adblock::load_net_counts(&cache_dir);
        let mut lists = shield.lists.lock().unwrap();
        for l in lists.iter_mut() {
            l.rules = counts.get(&l.key).copied().unwrap_or(0);
        }
    }
    let mut have_filters = false;
    if let Some((css, count)) = adblock::load_cached(&cache_dir) {
        *shield.css.lock().unwrap() = css;
        shield
            .rules_count
            .store(count, std::sync::atomic::Ordering::Relaxed);
        have_filters = true;
    }
    // Filtr żądań sieciowych z cache per-list.
    {
        let enabled = shield.enabled_list_names();
        let net = adblock::load_net_filter(&cache_dir, &enabled);
        *shield.net.write().unwrap() = net;
    }

    let mgr = Arc::new(downloads::Manager::new());
    let rt = mgr.runtime.handle().clone();
    let http = mgr.client.clone();
    let show_bm_bar = settings.show_bookmark_bar;

    let shared = Rc::new(BrowserShared {
        db,
        settings: RefCell::new(settings),
        tabs: RefCell::new(Vec::new()),
        closed_tabs: RefCell::new(Vec::new()),
        active_tab: Cell::new(0),
        next_id: Cell::new(1),
        downloads: RefCell::new(Vec::new()),
        videos: RefCell::new(Vec::new()),
        chrome: RefCell::new(None),
        panel: RefCell::new(None),
        menu_wv: RefCell::new(None),
        menu_open: Cell::new(false),
        about_wv: RefCell::new(None),
        about_open: Cell::new(false),
        chrome_height: Cell::new(browser::CHROME_HEIGHT + if show_bm_bar { 30 } else { 0 }),
        downloads_tab_id: Cell::new(None),
        settings_tab_id: Cell::new(None),
        library_tab_id: Cell::new(None),
        panel_open: Cell::new(false),
        panel_section: RefCell::new("videos".to_string()),
        notice: RefCell::new(None),
        shield,
        downloads_mgr: mgr,
        http,
        rt,
        proxy,
        window: RefCell::new(Some(window)),
        web_context: RefCell::new(wry::WebContext::new(if inprivate {
            None // profil w pamięci — nic nie jest zapisywane na dysk
        } else {
            Some(profiles::webview_dir_for(profile_id))
        })),
        profile_id,
        credential_prompt: RefCell::new(None),
        cred_wv: RefCell::new(None),
        session_dirty: Cell::new(false),
        last_session_save: Cell::new(None),
        inprivate,
    });

    // --- pasek narzędzi (góra) ---
    let chrome_html = include_str!("../assets/index.html")
        .replace("<!--CSS-->", include_str!("../assets/css/app.css"))
        .replace("<!--I18N-->", include_str!("../assets/js/i18n.js"))
        .replace("<!--JS-->", include_str!("../assets/js/chrome.js"));
    let shared_chrome = shared.clone();
    let chrome = {
        let mut web_ctx = shared.web_context.borrow_mut();
        WebViewBuilder::new_with_web_context(&mut web_ctx)
        .with_bounds(wry::Rect {
            position: tao::dpi::PhysicalPosition { x: 0, y: 0 }.into(),
            size: tao::dpi::PhysicalSize {
                width: size.width,
                height: browser::CHROME_HEIGHT,
            }
            .into(),
        })
        .with_html(chrome_html)
        .with_ipc_handler(browser::ui_ipc_handler(shared_chrome))
        .build_as_child(
            shared
                .window
                .borrow()
                .as_ref()
                .expect("Okno nie jest dostępne"),
        )?
    };
    *shared.chrome.borrow_mut() = Some(chrome);

    // --- panel boczny (wysuwany) ---
    let panel_html = include_str!("../assets/panel.html")
        .replace("<!--CSS-->", include_str!("../assets/css/app.css"))
        .replace("<!--PROMPT-->", include_str!("../assets/js/prompt.js"))
        .replace("<!--I18N-->", include_str!("../assets/js/i18n.js"))
        .replace("<!--JS-->", include_str!("../assets/js/panel.js"));
    let shared_panel = shared.clone();
    let panel = {
        let mut web_ctx = shared.web_context.borrow_mut();
        WebViewBuilder::new_with_web_context(&mut web_ctx)
        .with_bounds(browser::tabs::hidden_rect())
        .with_html(panel_html)
        .with_ipc_handler(browser::ui_ipc_handler(shared_panel))
        .build_as_child(
            shared
                .window
                .borrow()
                .as_ref()
                .expect("Okno nie jest dostępne"),
        )?
    };
    *shared.panel.borrow_mut() = Some(panel);

    // Przywróć poprzednią sesję (jeśli włączone, nie prywatne i bez --url).
    let restored = !inprivate
        && start_url.is_none()
        && shared.settings.borrow().restore_session
        && shared.restore_session();
    if !restored {
        shared.new_tab(start_url);
    }
    crate::utils::ipc_log("[main] after new_tab/restore_session");
    shared.push_state();

    // Pierwsze uruchomienie bez cache filtrów — pobierz Shield w tle.
    if !have_filters {
        let client = shared.http.clone();
        let rt = shared.rt.clone();
        let proxy = shared.proxy.clone();
        let cache = cache_dir.clone();
        let lists = shared.shield.lists.lock().unwrap().clone();
        rt.spawn(async move {
            if let Ok((css, count, net)) =
                crate::adblock::refresh_filters(&client, &cache, &lists).await
            {
                let _ = proxy.send_event(UiEvent::FiltersReady { css, count, net });
            }
        });
    }

    let shared_loop = shared.clone();
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(UiEvent::Download(u)) => {
                let finished_path = {
                    let mut dl = shared_loop.downloads.borrow_mut();
                    if let Some(item) = dl.iter_mut().find(|d| d.id == u.id) {
                        let keep_progress = u.downloaded == 0
                            && u.total.is_none()
                            && matches!(u.status.as_str(), "błąd" | "anulowane");
                        if !keep_progress {
                            item.downloaded = u.downloaded;
                            item.total = u.total;
                        }
                        item.speed = u.speed;
                        item.status = u.status.clone();
                        item.error = u.error;
                        if u.status == "ukończono" {
                            Some(item.path.clone())
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                };
                if let Some(path) = finished_path {
                    if shared_loop.settings.borrow().auto_open_download {
                        let mut c = std::process::Command::new("cmd");
                        c.args(["/c", "start", "", &path]);
                        #[cfg(windows)]
                        {
                            use std::os::windows::process::CommandExt;
                            c.creation_flags(0x08000000);
                        }
                        let _ = c.spawn();
                    }
                }
                shared_loop.push_state();
            }
            Event::UserEvent(UiEvent::VideoQuality { url, quality }) => {
                if let Some(v) = shared_loop
                    .videos
                    .borrow_mut()
                    .iter_mut()
                    .find(|v| v.url == url)
                {
                    v.quality = Some(quality);
                }
                shared_loop.push_state();
            }
            Event::UserEvent(UiEvent::VideoVariants { url, variants }) => {
                if let Some(v) = shared_loop
                    .videos
                    .borrow_mut()
                    .iter_mut()
                    .find(|v| v.url == url)
                {
                    v.variants = variants;
                }
                shared_loop.push_state();
            }
            Event::UserEvent(UiEvent::HlsExt { id, fmp4 }) => {
                shared_loop.downloads_mgr.resolve_hls_path(&shared_loop, id, fmp4);
            }
            Event::UserEvent(UiEvent::VideoSize { url, size }) => {
                if let Some(v) = shared_loop
                    .videos
                    .borrow_mut()
                    .iter_mut()
                    .find(|v| v.url == url)
                {
                    v.size = size;
                }
                shared_loop.push_state();
            }
            Event::UserEvent(UiEvent::FiltersReady { css, count, net }) => {
                *shared_loop.shield.css.lock().unwrap() = css;
                shared_loop
                    .shield
                    .rules_count
                    .store(count, std::sync::atomic::Ordering::Relaxed);
                *shared_loop.shield.net.write().unwrap() = net;
                // Zaktualizuj liczniki reguł per lista.
                let counts = crate::adblock::load_net_counts(&cache_dir);
                let mut lists = shared_loop.shield.lists.lock().unwrap();
                for l in lists.iter_mut() {
                    l.rules = counts.get(&l.key).copied().unwrap_or(0);
                }
                *shared_loop.shield.last_refresh.lock().unwrap() =
                    Some("przed chwilą".to_string());
                shared_loop.apply_shield_to_tabs();
                shared_loop.set_notice(&format!(
                    "Filtry GitSurf Shield zaktualizowane: {count} reguł kosmetycznych, {} reguł sieciowych",
                    shared_loop.shield.net.read().unwrap().count
                ));
            }
            Event::UserEvent(UiEvent::NewTab(url)) => {
                shared_loop.new_tab(url);
            }
            Event::UserEvent(UiEvent::RestoreTab) => {
                shared_loop.restore_closed_tab();
            }
            Event::UserEvent(UiEvent::DownloadsTab) => {
                shared_loop.new_downloads_tab();
            }
            Event::UserEvent(UiEvent::SettingsTab) => {
                shared_loop.new_settings_tab();
            }
            Event::UserEvent(UiEvent::LibraryTab(section)) => {
                shared_loop.open_library(section);
            }
            Event::UserEvent(UiEvent::CredPrompt) => {
                shared_loop.refresh_cred_overlay();
            }
            Event::UserEvent(UiEvent::ToggleMenu) => {
                shared_loop.toggle_menu_overlay();
            }
            Event::UserEvent(UiEvent::FiltersFailed(e)) => {
                shared_loop.set_notice(&format!("Błąd aktualizacji filtrów: {e}"));
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                // Zapisz sesję PRZED pytaniem/zamknięciem — awaria nie
                // może spowodować utraty kart.
                shared_loop.save_session();
                let (ask, clear_data, clear_history) = {
                    let s = shared_loop.settings.borrow();
                    (
                        s.ask_before_closing_tabs,
                        s.clear_data_on_exit,
                        s.clear_history_on_exit,
                    )
                };
                if ask && shared_loop.tabs.borrow().len() > 1 {
                    let result = rfd::MessageDialog::new()
                        .set_title("GitSurf Browser")
                        .set_description("Zamknąć przeglądarkę i wszystkie otwarte karty?")
                        .set_buttons(rfd::MessageButtons::YesNo)
                        .show();
                    if result != rfd::MessageDialogResult::Yes {
                        *control_flow = ControlFlow::Wait;
                        return;
                    }
                }
                if clear_data {
                    shared_loop.clear_browsing_data();
                }
                if clear_history {
                    history::clear(&shared_loop.db);
                }
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            }
            | Event::WindowEvent {
                event: WindowEvent::ScaleFactorChanged { .. },
                ..
            } => {
                shared_loop.relayout();
            }
            _ => {}
        }
    });
}

/// Ustawia ikonę okna (pasek tytułu Windows) z icon.ico —
/// obok exe (instalator) lub w assets/ (dev).
#[cfg(windows)]
fn set_window_icon(window: &tao::window::Window) {
    use tao::platform::windows::WindowExtWindows;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        LoadImageW, SendMessageW, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_LOADFROMFILE, WM_SETICON,
    };

    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let path = [
        exe_dir.map(|d| d.join("icon.ico")),
        Some(std::path::PathBuf::from("assets/icon.ico")),
    ]
    .into_iter()
    .flatten()
    .find(|p| p.exists());
    let Some(path) = path else { return };

    let wide: Vec<u16> = path
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let hwnd = HWND(window.hwnd() as *mut std::ffi::c_void);
    unsafe {
        for (px, icon_id) in [(16i32, ICON_SMALL), (32, ICON_BIG)] {
            if let Ok(h) = LoadImageW(
                None,
                PCWSTR(wide.as_ptr()),
                IMAGE_ICON,
                px,
                px,
                LR_LOADFROMFILE,
            ) {
                SendMessageW(
                    hwnd,
                    WM_SETICON,
                    Some(WPARAM(icon_id as usize)),
                    Some(LPARAM(h.0 as isize)),
                );
            }
        }
    }
}

#[cfg(not(windows))]
fn set_window_icon(_window: &tao::window::Window) {}

/// Ciemne tło okna zanim WebView2 się pomaluje (bez białego flasha)
/// + ciemny pasek tytułu (DWM immersive dark mode).
#[cfg(windows)]
fn set_dark_chrome(window: &tao::window::Window) {
    use tao::platform::windows::WindowExtWindows;
    use windows::Win32::Foundation::{COLORREF, HWND};
    use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
    use windows::Win32::Graphics::Gdi::{CreateSolidBrush, DeleteObject, HGDIOBJ};
    use windows::Win32::UI::WindowsAndMessaging::{SetClassLongPtrW, GCLP_HBRBACKGROUND};

    let hwnd = HWND(window.hwnd() as *mut std::ffi::c_void);
    unsafe {
        // Tło klienta: domyślny biały pędzel klasy → ciemny (26,26,46).
        // COLORREF = 0x00BBGGRR.
        let brush = CreateSolidBrush(COLORREF(0x002E1A1A));
        let old = SetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND, brush.0 as isize);
        if old != 0 {
            let _ = DeleteObject(HGDIOBJ(old as *mut std::ffi::c_void));
        }
        // Ciemny pasek tytułu w Windows 10/11.
        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const i32 as *const std::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        );
    }
}

#[cfg(not(windows))]
fn set_dark_chrome(_window: &tao::window::Window) {}

/// Rejestruje GitSurf jako kandydata na domyślną przeglądarkę
/// (protokoły http/https) — wzorzec Chrome/Firefox, klucze HKCU.
/// Wersja MSIX ma to w manifeście; tu wpisy idą do prywatnego hive
/// pakietu i są nieszkodliwe.
#[cfg(windows)]
fn register_url_protocols() {
    use std::os::windows::process::CommandExt;
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => return,
    };
    let exe = format!("\"{}\"", exe.display());
    let icon = format!("{},0", exe);
    let open_cmd = format!("{exe} \"%1\"");
    let cmds: Vec<Vec<&str>> = vec![
        vec!["add", r"HKCU\Software\Classes\GitSurf", "/ve", "/d", "URL:GitSurf Protocol", "/f"],
        vec!["add", r"HKCU\Software\Classes\GitSurf", "/v", "URL Protocol", "/d", "", "/f"],
        vec!["add", r"HKCU\Software\Classes\GitSurf", "/v", "DisplayName", "/d", "GitSurf Browser", "/f"],
        vec!["add", r"HKCU\Software\Classes\GitSurf", "/v", "DefaultIcon", "/d", icon.as_str(), "/f"],
        vec!["add", r"HKCU\Software\Classes\GitSurf\shell\open\command", "/ve", "/d", open_cmd.as_str(), "/f"],
        vec!["add", r"HKCU\Software\Classes\GitSurfHTML", "/ve", "/d", "GitSurfHTML Document", "/f"],
        vec!["add", r"HKCU\Software\Classes\GitSurfHTML", "/v", "FriendlyTypeName", "/d", "GitSurf HTML Document", "/f"],
        vec!["add", r"HKCU\Software\Classes\GitSurfHTML", "/v", "DefaultIcon", "/d", icon.as_str(), "/f"],
        vec!["add", r"HKCU\Software\Classes\GitSurfHTML\shell\open\command", "/ve", "/d", open_cmd.as_str(), "/f"],
        // Wzorzec Default Programs (Win10/11): Software\<App>\Capabilities
        // + UrlAssociations — bez tego Settings nie pokazuje aplikacji na liście.
        vec!["add", r"HKCU\Software\GitSurf\Capabilities", "/v", "ApplicationName", "/d", "GitSurf Browser", "/f"],
        vec!["add", r"HKCU\Software\GitSurf\Capabilities", "/v", "ApplicationDescription", "/d", "Przeglądarka internetowa GitSurf", "/f"],
        vec!["add", r"HKCU\Software\GitSurf\Capabilities\UrlAssociations", "/v", "http", "/d", "GitSurfHTML", "/f"],
        vec!["add", r"HKCU\Software\GitSurf\Capabilities\UrlAssociations", "/v", "https", "/d", "GitSurfHTML", "/f"],
        vec!["add", r"HKCU\Software\GitSurf\Capabilities\FileAssociations", "/v", ".htm", "/d", "GitSurfHTML", "/f"],
        vec!["add", r"HKCU\Software\GitSurf\Capabilities\FileAssociations", "/v", ".html", "/d", "GitSurfHTML", "/f"],
        vec!["add", r"HKCU\Software\GitSurf\Capabilities\FileAssociations", "/v", ".shtml", "/d", "GitSurfHTML", "/f"],
        vec!["add", r"HKCU\Software\GitSurf\Capabilities\FileAssociations", "/v", ".xhtml", "/d", "GitSurfHTML", "/f"],
        vec!["add", r"HKCU\Software\GitSurf\Capabilities\FileAssociations", "/v", ".pdf", "/d", "GitSurfHTML", "/f"],
        vec!["add", r"HKCU\Software\GitSurf\Capabilities\FileAssociations", "/v", ".txt", "/d", "GitSurfHTML", "/f"],
        vec!["add", r"HKCU\Software\GitSurf\Capabilities\FileAssociations", "/v", ".svg", "/d", "GitSurfHTML", "/f"],
        vec!["add", r"HKCU\Software\GitSurf\Capabilities\FileAssociations", "/v", ".md", "/d", "GitSurfHTML", "/f"],
        vec!["add", r"HKCU\Software\GitSurf\Capabilities\FileAssociations", "/v", ".json", "/d", "GitSurfHTML", "/f"],
        vec!["add", r"HKCU\Software\GitSurf\Capabilities\Startmenu", "/v", "StartMenuInternet", "/d", "gitsurf.exe", "/f"],
        // Stary wzorzec (StartMenuInternet) — zostaje dla "Otwórz za pomocą".
        vec!["add", r"HKCU\Software\Clients\StartMenuInternet\GitSurf", "/ve", "/d", "GitSurf Browser", "/f"],
        vec!["add", r"HKCU\Software\Clients\StartMenuInternet\GitSurf\Capabilities", "/v", "ApplicationName", "/d", "GitSurf Browser", "/f"],
        vec!["add", r"HKCU\Software\Clients\StartMenuInternet\GitSurf\Capabilities", "/v", "ApplicationDescription", "/d", "Przeglądarka internetowa GitSurf", "/f"],
        vec!["add", r"HKCU\Software\Clients\StartMenuInternet\GitSurf\Capabilities\URL Protocols", "/v", "http", "/d", "GitSurfHTML", "/f"],
        vec!["add", r"HKCU\Software\Clients\StartMenuInternet\GitSurf\Capabilities\URL Protocols", "/v", "https", "/d", "GitSurfHTML", "/f"],
        vec!["add", r"HKCU\Software\RegisteredApplications", "/v", "GitSurf", "/d", r"Software\GitSurf\Capabilities", "/f"],
    ];
    for args in cmds {
        let mut c = std::process::Command::new("reg");
        c.args(&args);
        c.creation_flags(0x08000000); // CREATE_NO_WINDOW — bez mrugania konsoli
        let _ = c.output();
    }
}

#[cfg(not(windows))]
fn register_url_protocols() {}
