use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct VideoVariant {
    pub label: String,
    pub url: String,
}

#[derive(Clone, Serialize)]
pub struct VideoItem {
    pub id: u64,
    pub kind: String,
    pub url: String,
    pub page: String,
    pub quality: Option<String>,
    /// Warianty jakości HLS (osobne playlisty) — do wyboru przy pobieraniu.
    pub variants: Vec<VideoVariant>,
    /// Rozmiar pliku w bajtach (jeśli znany — tylko dla plików MP4/WebM).
    pub size: Option<u64>,
}

/// Skrypt wstrzykiwany do każdej strony: skanuje DOM i zasoby sieciowe.
pub const SCAN_JS: &str = r#"
(() => {
  if (window.__gitsurfScan) return;
  window.__gitsurfScan = true;
  const seen = new Set();
  const KIND = [
    [/\.m3u8(\?|#|$)/i, 'HLS'],
    [/\.mpd(\?|#|$)/i, 'DASH'],
    [/\.(mp4|mov|m4v)(\?|#|$)/i, 'MP4'],
    [/\.webm(\?|#|$)/i, 'WebM'],
    [/\.(mkv|avi)(\?|#|$)/i, 'Wideo']
  ];
  function kindOf(u) {
    if (u.startsWith('blob:')) return 'MSE';
    for (const [re, k] of KIND) if (re.test(u)) return k;
    return 'Wideo';
  }
  // Klasyfikacja po Content-Type — łapie media na podpisanych URL-ach
  // bez rozszerzenia (stream.vider.info, CDN-y, MSE/hls.js).
  function kindFromType(ct) {
    if (!ct) return null;
    ct = ct.toLowerCase();
    if (ct.indexOf('mpegurl') !== -1) return 'HLS';
    if (ct.indexOf('dash+xml') !== -1) return 'DASH';
    if (ct.indexOf('video/mp2t') === 0) return null; // segmenty HLS — nie playlisty
    if (ct.indexOf('video/mp4') !== -1 || ct.indexOf('video/x-m4v') !== -1 || ct.indexOf('application/mp4') !== -1) return 'MP4';
    if (ct.indexOf('video/webm') !== -1) return 'WebM';
    if (ct.indexOf('video/quicktime') !== -1) return 'MP4';
    if (ct.indexOf('video/x-matroska') !== -1 || ct.indexOf('video/x-msvideo') !== -1 || ct.indexOf('video/avi') !== -1 || ct.indexOf('video/x-ms-wmv') !== -1) return 'Wideo';
    if (ct.indexOf('video/') === 0) return 'Wideo';
    return null;
  }
  function absUrl(u) {
    try { return new URL(u, location.href).href; } catch (e) { return null; }
  }
  // Hook fetch: czyta Content-Type odpowiedzi (headers dostępne bez
  // konsumowania body — nie psuje odtwarzania).
  const _fetch = window.fetch;
  if (_fetch) {
    window.fetch = function() {
      const args = arguments;
      return _fetch.apply(this, args).then(function(res) {
        try {
          if (res && res.ok !== false) {
            const k = kindFromType(res.headers && res.headers.get('content-type'));
            if (k) {
              const u = typeof args[0] === 'string' ? args[0] : (args[0] && args[0].url);
              const abs = u && absUrl(u);
              if (abs) send(k, abs);
            }
          }
        } catch (e) {}
        return res;
      });
    };
  }
  // Hook XHR: URL z open(), Content-Type z getResponseHeader po load.
  const _open = XMLHttpRequest.prototype.open;
  const _send = XMLHttpRequest.prototype.send;
  XMLHttpRequest.prototype.open = function(m, u) {
    this.__gsUrl = u;
    return _open.apply(this, arguments);
  };
  XMLHttpRequest.prototype.send = function() {
    const self = this;
    this.addEventListener('load', function() {
      try {
        const k = kindFromType(self.getResponseHeader('content-type'));
        const abs = self.__gsUrl && absUrl(self.__gsUrl);
        if (k && abs) send(k, abs);
      } catch (e) {}
    });
    return _send.apply(this, arguments);
  };
  function qualityOf(v) {
    const h = v.videoHeight || (v.getVideoPlaybackQuality && 0);
    return h ? h + 'p' : null;
  }
  function send(kind, url, quality) {
    if (!url || url.startsWith('data:') || seen.has(url)) return;
    seen.add(url);
    try { window.ipc.postMessage(JSON.stringify({ action: 'video', kind: kind, url: url, quality: quality || null })); } catch (e) {}
  }
  // Niektóre playery (Vider/Webshark i podobne) trzymają zaszyfrowany
  // URL w atrybucie data-video-url: reverse → base64 → XOR 7 → strip 5.
  function decodeObfuscated(u) {
    try {
      const rev = u.split('').reverse().join('');
      const masked = atob(rev);
      let payload = '';
      for (let i = 0; i < masked.length; i++) payload += String.fromCharCode(masked.charCodeAt(i) ^ 7);
      return payload.substring(5, payload.length - 5);
    } catch (e) { return null; }
  }
  // Głębokie querySelectorAll — przebija shadow DOM (web components).
  function deepQuery(sel, root, out) {
    root = root || document;
    out = out || [];
    try {
      root.querySelectorAll(sel).forEach(el => out.push(el));
      root.querySelectorAll('*').forEach(el => {
        if (el.shadowRoot) deepQuery(sel, el.shadowRoot, out);
      });
    } catch (e) {}
    return out;
  }
  // URL-e mediów osadzone w HTML/JSON strony (konfiguracje playerów,
  // schema.org VideoObject, __NEXT_DATA__, window.__STATE itp.).
  function scanHtml() {
    try {
      const html = document.documentElement.innerHTML;
      const re = /https?:\/\/[^\s"'<>\\]+?\.(?:mp4|webm|m3u8|mpd|mov|m4v|ts|mkv|avi)(?:\?[^\s"'<>\\]*)?/gi;
      let m, n = 0;
      while ((m = re.exec(html)) && n < 300) {
        n++;
        send(kindOf(m[0].replace(/&amp;/g, '&')), m[0].replace(/&amp;/g, '&'));
      }
    } catch (e) {}
  }
  function pick(sel, deep) {
    return deep ? deepQuery(sel) : Array.from(document.querySelectorAll(sel));
  }
  function scan(deep) {
    pick('video', deep).forEach(v => {
      const q = qualityOf(v);
      const urls = [v.src, v.currentSrc];
      v.querySelectorAll('source').forEach(s => urls.push(s.src));
      urls.forEach(u => u && send(kindOf(u), u, q));
    });
    pick('source[src]', deep).forEach(s => send(kindOf(s.src), s.src));
    pick('a[href]', deep).forEach(a => {
      const h = a.href;
      if (/\.(mp4|webm|m3u8|mpd|mov|m4v|mkv|avi)(\?|#|$)/i.test(h)) send(kindOf(h), h);
    });
    // Zaszyfrowane URL-e w data-* atrybutach (player Vider/Webshark).
    pick('[data-video-url]', deep).forEach(el => {
      const raw = el.getAttribute('data-video-url');
      if (!raw) return;
      const dec = decodeObfuscated(raw);
      if (dec && /^https?:\/\//i.test(dec)) send(kindOf(dec), dec);
    });
    // Osadzone odtwarzacze i leniwe atrybuty z URL-em wideo.
    pick('iframe[src],embed[src],object[data]', deep).forEach(el => {
      const u = el.src || el.data;
      if (u && /\.(mp4|webm|m3u8|mpd|mov|m4v|mkv|avi)(\?|#|$)/i.test(u)) send(kindOf(u), u);
    });
    pick('[data-src],[data-url],[data-video],[data-file]', deep).forEach(el => {
      for (const attr of ['data-src', 'data-url', 'data-video', 'data-file']) {
        const u = el.getAttribute(attr);
        if (u && /^https?:\/\//i.test(u) && /\.(mp4|webm|m3u8|mpd|mov|m4v|mkv|avi)(\?|#|$)/i.test(u)) {
          send(kindOf(u), u);
        }
      }
    });
    if (deep) scanHtml();
    try {
      performance.getEntriesByType('resource').forEach(r => {
        const n = r.name;
        if (/\.(mp4|webm|m3u8|mpd|mov|m4v|mkv|avi)(\?|#|$)/i.test(n)) send(kindOf(n), n);
      });
    } catch (e) {}
  }
  function favicon() {
    const l = document.querySelector('link[rel~="icon"],link[rel="shortcut icon"],link[rel="apple-touch-icon"]');
    if (l && l.href) {
      try { window.ipc.postMessage(JSON.stringify({ action: 'favicon', url: new URL(l.href, location.href).href })); } catch (e) {}
    }
  }
  function shortcuts() {
    document.addEventListener('keydown', e => {
      if (e.ctrlKey && !e.altKey) {
        const k = e.key.toLowerCase();
        try {
          if (e.shiftKey && k === 't') {
            e.preventDefault();
            window.ipc.postMessage(JSON.stringify({ action: 'shortcut', value: 'restore' }));
          } else if (e.key === 'Tab') {
            e.preventDefault();
            window.ipc.postMessage(JSON.stringify({ action: 'shortcut', value: e.shiftKey ? 'prev_tab' : 'next_tab' }));
          } else if (!e.shiftKey && ['t','w','l','r','n'].includes(k)) {
            e.preventDefault();
            window.ipc.postMessage(JSON.stringify({ action: 'shortcut', value: k }));
          }
        } catch (err) {}
      }
    }, true);
  }
  function boot() {
    scan(true); favicon(); shortcuts();
    new MutationObserver(() => scan(false)).observe(document.documentElement, { childList: true, subtree: true });
    setInterval(() => { scan(true); favicon(); }, 4000);
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot);
  else boot();
})();
"#;

/// DASH: szuka rozdzielczości w MPD.
pub async fn dash_quality(client: &reqwest::Client, url: &str) -> Option<String> {
    let text = client.get(url).timeout(std::time::Duration::from_secs(10)).send().await.ok()?.text().await.ok()?;
    let mut quals: Vec<String> = Vec::new();
    let mut rest = text.as_str();
    while let Some(pos) = rest.find("width=\"") {
        let after = &rest[pos + 7..];
        if let Some(end) = after.find('"') {
            let w = &after[..end];
            let h = after[end + 1..].find("height=\"").and_then(|p| {
                let a2 = &after[end + 1 + p + 8..];
                a2.find('"').map(|e2| &a2[..e2])
            });
            if let Some(h) = h {
                let label = format!("{h}p");
                if !quals.contains(&label) {
                    quals.push(label);
                }
            }
            let _ = w;
        }
        rest = &rest[pos + 7..];
        if quals.len() >= 8 {
            break;
        }
    }
    if quals.is_empty() {
        let reps = text.matches("<Representation").count();
        if reps > 0 {
            return Some(format!("{reps} wariantów"));
        }
        None
    } else {
        Some(quals.join(", "))
    }
}

fn extract_attr(line: &str, key: &str) -> Option<String> {
    let pat = format!("{key}=");
    let pos = line.find(&pat)? + pat.len();
    let rest = &line[pos..];
    if rest.starts_with('"') {
        let end = rest[1..].find('"')? + 1;
        Some(rest[1..end].to_string())
    } else {
        let end = rest.find(|c: char| c == ',' || c.is_whitespace()).unwrap_or(rest.len());
        Some(rest[..end].to_string())
    }
}

/// Parsuje playlistę HLS i zwraca warianty jakości z URL-ami playlist.
/// Dla playlisty medialnej (pojedyncza jakość) zwraca jeden wariant.
pub async fn hls_variants(client: &reqwest::Client, url: &str) -> Vec<VideoVariant> {
    let text = match client
        .get(url)
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
    {
        Ok(r) => match r.text().await {
            Ok(t) => t,
            Err(_) => return Vec::new(),
        },
        Err(_) => return Vec::new(),
    };
    let base = url::Url::parse(url).ok();
    let resolve = |u: &str| -> String {
        match &base {
            Some(b) => b.join(u).map(|x| x.to_string()).unwrap_or_else(|_| u.to_string()),
            None => u.to_string(),
        }
    };
    let mut out: Vec<VideoVariant> = Vec::new();
    let mut pending_label: Option<String> = None;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with("#EXT-X-STREAM-INF") {
            let res = extract_attr(line, "RESOLUTION");
            let bw = extract_attr(line, "BANDWIDTH");
            pending_label = if let Some(r) = res {
                let h = r.split('x').nth(1).unwrap_or("");
                Some(format!("{h}p"))
            } else if let Some(b) = bw {
                Some(format!("{} Mb/s", b.parse::<u64>().unwrap_or(0) / 1_000_000))
            } else {
                Some("auto".to_string())
            };
        } else if !line.is_empty() && !line.starts_with('#') {
            if let Some(label) = pending_label.take() {
                let u = resolve(line);
                if !out.iter().any(|v| v.url == u) {
                    out.push(VideoVariant { label, url: u });
                }
            }
        }
    }
    if out.is_empty() && (text.contains("#EXT-X-TARGETDURATION") || text.contains("#EXTINF")) {
        out.push(VideoVariant {
            label: "VOD".to_string(),
            url: url.to_string(),
        });
    }
    out
}

/// Informacje o playliście medialnej HLS: lista segmentów (URL-e
/// absolutne), czy to fMP4 (EXT-X-MAP / .m4s/.mp4) i czy jest szyfrowana.
pub struct HlsMedia {
    pub segments: Vec<String>,
    pub fmp4: bool,
    pub encrypted: bool,
}

pub async fn hls_media_info(client: &reqwest::Client, playlist_url: &str) -> Result<HlsMedia, String> {
    let text = client
        .get(playlist_url)
        .timeout(std::time::Duration::from_secs(15))
        .send()
        .await
        .map_err(|e| format!("Sieć: {e}"))?
        .text()
        .await
        .map_err(|e| format!("Odczyt: {e}"))?;
    if text.contains("#EXT-X-STREAM-INF") {
        return Err("To playlista główna — wybierz jakość".to_string());
    }
    let base = url::Url::parse(playlist_url).map_err(|_| "Zły URL playlisty".to_string())?;
    let mut segments = Vec::new();
    let mut fmp4 = false;
    let mut encrypted = false;
    let mut map_uri: Option<String> = None;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with("#EXT-X-KEY") {
            if !line.contains("METHOD=NONE") {
                encrypted = true;
            }
        } else if line.starts_with("#EXT-X-MAP") {
            if let Some(u) = extract_attr(line, "URI") {
                map_uri = Some(u.trim_matches('"').to_string());
                fmp4 = true;
            }
        } else if !line.is_empty() && !line.starts_with('#') {
            let abs = base.join(line).map(|u| u.to_string()).unwrap_or_else(|_| line.to_string());
            let low = abs.to_lowercase();
            if low.contains(".m4s") || low.contains(".mp4") || low.contains(".cmfv") {
                fmp4 = true;
            }
            segments.push(abs);
        }
    }
    if let Some(m) = map_uri {
        if let Ok(abs) = base.join(&m) {
            segments.insert(0, abs.to_string());
        }
    }
    if segments.is_empty() {
        return Err("Pusta playlista".to_string());
    }
    Ok(HlsMedia { segments, fmp4, encrypted })
}
