use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct VideoItem {
    pub id: u64,
    pub kind: String,
    pub url: String,
    pub page: String,
    pub quality: Option<String>,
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
    [/\.mp4(\?|#|$)/i, 'MP4'],
    [/\.webm(\?|#|$)/i, 'WebM']
  ];
  function kindOf(u) {
    if (u.startsWith('blob:')) return 'MSE';
    for (const [re, k] of KIND) if (re.test(u)) return k;
    return 'Wideo';
  }
  function qualityOf(v) {
    const h = v.videoHeight || (v.getVideoPlaybackQuality && 0);
    return h ? h + 'p' : null;
  }
  function send(kind, url, quality) {
    if (!url || url.startsWith('data:') || seen.has(url)) return;
    seen.add(url);
    try { window.ipc.postMessage(JSON.stringify({ action: 'video', kind: kind, url: url, quality: quality || null })); } catch (e) {}
  }
  function scan() {
    document.querySelectorAll('video').forEach(v => {
      const q = qualityOf(v);
      const urls = [v.src, v.currentSrc];
      v.querySelectorAll('source').forEach(s => urls.push(s.src));
      urls.forEach(u => u && send(kindOf(u), u, q));
    });
    document.querySelectorAll('source[src]').forEach(s => send(kindOf(s.src), s.src));
    document.querySelectorAll('a[href]').forEach(a => {
      const h = a.href;
      if (/\.(mp4|webm|m3u8|mpd)(\?|#|$)/i.test(h)) send(kindOf(h), h);
    });
    try {
      performance.getEntriesByType('resource').forEach(r => {
        const n = r.name;
        if (/\.(mp4|webm|m3u8|mpd)(\?|#|$)/i.test(n)) send(kindOf(n), n);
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
    scan(); favicon(); shortcuts();
    new MutationObserver(scan).observe(document.documentElement, { childList: true, subtree: true });
    setInterval(() => { scan(); favicon(); }, 4000);
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot);
  else boot();
})();
"#;

/// Pobiera playlistę HLS i wyciąga dostępne jakości (rozdzielczość/pasmo).
pub async fn hls_quality(client: &reqwest::Client, url: &str) -> Option<String> {
    let text = client.get(url).timeout(std::time::Duration::from_secs(10)).send().await.ok()?.text().await.ok()?;
    if text.contains("#EXT-X-STREAM-INF") {
        let mut quals: Vec<String> = Vec::new();
        for line in text.lines() {
            if line.starts_with("#EXT-X-STREAM-INF") {
                let res = extract_attr(line, "RESOLUTION");
                let bw = extract_attr(line, "BANDWIDTH");
                let label = if let Some(r) = res {
                    let h = r.split('x').nth(1).unwrap_or("");
                    format!("{h}p")
                } else if let Some(b) = bw {
                    format!("{} Mb/s", b.parse::<u64>().unwrap_or(0) / 1_000_000)
                } else {
                    continue;
                };
                if !quals.contains(&label) {
                    quals.push(label);
                }
            }
        }
        if !quals.is_empty() {
            return Some(quals.join(", "));
        }
    }
    if text.contains("#EXT-X-TARGETDURATION") || text.contains("#EXTINF") {
        return Some("VOD".to_string());
    }
    None
}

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
