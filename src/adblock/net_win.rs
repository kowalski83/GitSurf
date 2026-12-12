//! GitSurf Shield — natywna integracja z WebView2 (ICoreWebView2).
//!
//! wry 0.53 nie udostępnia publicznego API dla zdarzenia
//! `WebResourceRequested`, ale `WebViewExtWindows` daje dostęp do
//! `ICoreWebView2`/`ICoreWebView2Environment`. Dzięki temu podpinamy
//! filtr `AddWebResourceRequestedFilter` + obsługę zdarzenia bezpośrednio
//! przez `webview2-com` — bez modyfikacji wry.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use webview2_com::take_pwstr;
use webview2_com::WebResourceRequestedEventHandler;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
    ICoreWebView2Environment, ICoreWebView2WebResourceRequest,
    ICoreWebView2WebResourceRequestedEventArgs,
};
use windows::core::{HSTRING, PCWSTR, PWSTR};
use wry::WebViewExtWindows;

use super::{is_third_party, Shield};

/// Mapuje COREWEBVIEW2_WEB_RESOURCE_CONTEXT na bitmaskę CT_*.
fn context_bit(ctx: i32) -> u32 {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT.0 {
        super::CT_DOCUMENT
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET.0 {
        super::CT_STYLESHEET
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE.0 {
        super::CT_IMAGE
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA.0 {
        super::CT_MEDIA
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT.0 {
        super::CT_FONT
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT.0 {
        super::CT_SCRIPT
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST.0
        || ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH.0
        || ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_EVENT_SOURCE.0
    {
        super::CT_XHR
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET.0 {
        super::CT_WEBSOCKET
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING.0 {
        super::CT_PING
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MANIFEST.0 {
        super::CT_MANIFEST
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_TEXT_TRACK.0 {
        super::CT_TEXTTRACK
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_CSP_VIOLATION_REPORT.0 {
        super::CT_CSP
    } else if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SIGNED_EXCHANGE.0 {
        super::CT_SXG
    } else {
        super::CT_OTHER
    }
}

/// Pobiera nagłówek Referer z żądania (do detekcji third-party).
fn referer_of(request: &ICoreWebView2WebResourceRequest) -> Option<String> {
    unsafe {
        let headers = request.Headers().ok()?;
        let name = HSTRING::from("Referer");
        let mut value = PWSTR::null();
        headers
            .GetHeader(PCWSTR(name.as_ptr()), &mut value)
            .ok()?;
        if value.is_null() {
            return None;
        }
        let s = take_pwstr(value);
        if s.is_empty() {
            None
        } else {
            Some(s)
        }
    }
}

fn handle_request(
    shield: &Arc<Shield>,
    env: &ICoreWebView2Environment,
    args: Option<ICoreWebView2WebResourceRequestedEventArgs>,
) {
    if !shield.enabled.load(Ordering::Relaxed) {
        return;
    }
    let Some(args) = args else { return };
    let request = unsafe {
        match args.Request() {
            Ok(r) => r,
            Err(_) => return,
        }
    };
    let url = unsafe {
        let mut uri = PWSTR::null();
        if request.Uri(&mut uri).is_err() {
            return;
        }
        take_pwstr(uri)
    };
    if url.is_empty() || !(url.starts_with("http://") || url.starts_with("https://")) {
        return;
    }
    let ctx = unsafe {
        let mut c = COREWEBVIEW2_WEB_RESOURCE_CONTEXT(0);
        match args.ResourceContext(&mut c) {
            Ok(()) => c.0,
            Err(_) => -1,
        }
    };
    let kind = context_bit(ctx);
    let referer = referer_of(&request);
    let third_party = is_third_party(&url, referer.as_deref());
    // Host strony wywołującej (referer) — do opcji $domain=.
    let page_host = referer
        .as_deref()
        .map(super::url_host_pub)
        .unwrap_or("")
        .to_string();

    let blocked = {
        let net = shield.net.read().unwrap();
        net.is_blocked(&url, kind, third_party, &page_host)
    };
    if !blocked {
        return;
    }
    shield.net_blocked.fetch_add(1, Ordering::Relaxed);

    // Zablokuj żądanie pustą odpowiedzią 204 (bezpieczne dla skryptów,
    // obrazów, styli i XHR — nie przerywa parsowania dokumentu).
    let response = unsafe {
        env.CreateWebResourceResponse(
            None,
            204,
            &HSTRING::from("No Content"),
            &HSTRING::from("Content-Length: 0\r\n"),
        )
    };
    if let Ok(resp) = response {
        unsafe {
            let _ = args.SetResponse(&resp);
        }
    }
}

/// Podłącza filtr żądań sieciowych do istniejącego WebView2.
/// Wywoływać po zbudowaniu WebView (na wątku UI).
pub fn attach_net_filter(
    webview: &wry::WebView,
    shield: Arc<Shield>,
) -> std::result::Result<(), String> {
    let wv = webview.webview();
    let env = webview.environment();

    // Filtry URI dla wszystkich żądań http(s).
    for uri in ["http://*", "https://*"] {
        unsafe {
            wv.AddWebResourceRequestedFilter(
                &HSTRING::from(uri),
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            )
        }
        .map_err(|e| format!("AddWebResourceRequestedFilter: {e}"))?;
    }

    let env_handler = env.clone();
    let shield_handler = shield.clone();
    let mut token: i64 = 0;
    unsafe {
        wv.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |_sender, args| {
                handle_request(&shield_handler, &env_handler, args);
                Ok(())
            })),
            &mut token,
        )
    }
    .map_err(|e| format!("add_WebResourceRequested: {e}"))?;

    Ok(())
}
