#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adblock;
mod bookmarks;
mod browser;
mod database;
mod downloads;
mod history;
mod settings;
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
        .cloned();

    let event_loop = EventLoopBuilder::<UiEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("GitSurf Browser")
        .with_inner_size(LogicalSize::new(1440.0, 900.0))
        .with_min_inner_size(LogicalSize::new(960.0, 640.0))
        .build(&event_loop)
        .expect("Nie można utworzyć okna GitSurf");

    let size = window.inner_size();

    let db = database::Db::open();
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
    let mut have_filters = false;
    if let Some((css, count)) = adblock::load_cached(&cache_dir) {
        *shield.css.lock().unwrap() = css;
        shield
            .rules_count
            .store(count, std::sync::atomic::Ordering::Relaxed);
        have_filters = true;
    }

    let mgr = Arc::new(downloads::Manager::new());
    let rt = mgr.runtime.handle().clone();
    let http = mgr.client.clone();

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
        chrome_height: Cell::new(browser::CHROME_HEIGHT),
        downloads_tab_id: Cell::new(None),
        settings_tab_id: Cell::new(None),
        panel_open: Cell::new(false),
        panel_section: RefCell::new("videos".to_string()),
        notice: RefCell::new(None),
        shield,
        downloads_mgr: mgr,
        http,
        rt,
        proxy,
        window: RefCell::new(Some(window)),
    });

    // --- pasek narzędzi (góra) ---
    let chrome_html = include_str!("../assets/index.html")
        .replace("<!--CSS-->", include_str!("../assets/css/app.css"))
        .replace("<!--JS-->", include_str!("../assets/js/chrome.js"));
    let shared_chrome = shared.clone();
    let chrome = WebViewBuilder::new()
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
        )?;
    *shared.chrome.borrow_mut() = Some(chrome);

    // --- panel boczny (wysuwany) ---
    let panel_html = include_str!("../assets/panel.html")
        .replace("<!--CSS-->", include_str!("../assets/css/app.css"))
        .replace("<!--JS-->", include_str!("../assets/js/panel.js"));
    let shared_panel = shared.clone();
    let panel = WebViewBuilder::new()
        .with_bounds(browser::tabs::hidden_rect())
        .with_html(panel_html)
        .with_ipc_handler(browser::ui_ipc_handler(shared_panel))
        .build_as_child(
            shared
                .window
                .borrow()
                .as_ref()
                .expect("Okno nie jest dostępne"),
        )?;
    *shared.panel.borrow_mut() = Some(panel);

    {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(database::data_dir().join("ipc.log"))
        {
            let _ = writeln!(f, "[main] before new_tab");
        }
    }
    shared.new_tab(start_url);
    {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(database::data_dir().join("ipc.log"))
        {
            let _ = writeln!(f, "[main] after new_tab");
        }
    }
    shared.push_state();

    // Pierwsze uruchomienie bez cache filtrów — pobierz Shield w tle.
    if !have_filters {
        let client = shared.http.clone();
        let rt = shared.rt.clone();
        let proxy = shared.proxy.clone();
        let cache = cache_dir.clone();
        rt.spawn(async move {
            if let Ok((css, count)) = crate::adblock::refresh_filters(&client, &cache).await {
                let _ = proxy.send_event(UiEvent::FiltersReady { css, count });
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
                        let _ = std::process::Command::new("cmd")
                            .args(["/c", "start", "", &path])
                            .spawn();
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
            Event::UserEvent(UiEvent::FiltersReady { css, count }) => {
                *shared_loop.shield.css.lock().unwrap() = css;
                shared_loop
                    .shield
                    .rules_count
                    .store(count, std::sync::atomic::Ordering::Relaxed);
                *shared_loop.shield.last_refresh.lock().unwrap() =
                    Some("przed chwilą".to_string());
                shared_loop.apply_shield_to_tabs();
                shared_loop.set_notice(&format!(
                    "Filtry GitSurf Shield zaktualizowane: {count} reguł"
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
                if shared_loop.settings.borrow().clear_history_on_exit {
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
