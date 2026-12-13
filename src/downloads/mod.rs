use crate::browser::{BrowserShared, UiEvent};
use crate::database::default_downloads_dir;
use futures_util::StreamExt;
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::io::AsyncWriteExt;

#[derive(Clone, Serialize)]
pub struct DownloadItem {
    pub id: u64,
    pub name: String,
    pub url: String,
    pub path: String,
    pub status: String,
    pub total: Option<u64>,
    pub downloaded: u64,
    pub speed: u64,
    pub error: Option<String>,
    /// true = pobiera sam WebView2 (natywnie, z cookies sesji) —
    /// brak postępu/pauzy/anulowania, ale linki wymagające logowania działają.
    pub native: bool,
}

#[derive(Clone, Serialize, Debug)]
pub struct DownloadUpdate {
    pub id: u64,
    pub status: String,
    pub total: Option<u64>,
    pub downloaded: u64,
    pub speed: u64,
    pub error: Option<String>,
}

struct Control {
    paused: AtomicBool,
    cancel: AtomicBool,
}

pub struct Manager {
    pub runtime: tokio::runtime::Runtime,
    pub client: reqwest::Client,
    controls: Arc<Mutex<HashMap<u64, Arc<Control>>>>,
    /// Oczekujące ścieżki plików HLS — wątek UI odsyła finalny PathBuf
    /// po dopasowaniu rozszerzenia (.ts/.mp4).
    hls_paths: Arc<Mutex<HashMap<u64, tokio::sync::oneshot::Sender<PathBuf>>>>,
}

impl Manager {
    pub fn new() -> Self {
        Self {
            runtime: tokio::runtime::Runtime::new().expect("Nie można uruchomić runtime Tokio"),
            client: reqwest::Client::builder()
                .user_agent("GitSurf/0.2")
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
            controls: Arc::new(Mutex::new(HashMap::new())),
            hls_paths: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Rozpoczyna pobieranie. Jeśli `id` jest Some, ponawia istniejące (retry).
    pub fn begin(
        self: &Arc<Self>,
        shared: &Rc<BrowserShared>,
        url: &str,
        suggested_name: Option<&str>,
        id: Option<u64>,
    ) -> u64 {
        self.begin_ex(shared, url, suggested_name, id, None)
    }

    /// Jak `begin`, ale z opcjonalnym nagłówkiem Referer (np. strona,
    /// z której pochodzi plik wideo — niektóre CDN-y go wymagają).
    pub fn begin_ex(
        self: &Arc<Self>,
        shared: &Rc<BrowserShared>,
        url: &str,
        suggested_name: Option<&str>,
        id: Option<u64>,
        referer: Option<String>,
    ) -> u64 {
        let item_id = id.unwrap_or_else(|| shared.alloc_id());
        // Pusty/nieprawidłowy folder → domyślny (inaczej plik trafiłby
        // do katalogu roboczego procesu i „zginął”).
        let dir_setting = shared.settings.borrow().download_dir.clone();
        let dir = if dir_setting.trim().is_empty() {
            default_downloads_dir()
        } else {
            PathBuf::from(&dir_setting)
        };
        let _ = std::fs::create_dir_all(&dir);

        let name = suggested_name
            .map(|s| s.to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| {
                url::Url::parse(url)
                    .ok()
                    .and_then(|u| {
                        u.path_segments()
                            .and_then(|s| s.last())
                            .map(|s| s.to_string())
                    })
                    .filter(|s| !s.is_empty() && s != "/")
            })
            .unwrap_or_else(|| "pobieranie".to_string());
        // Nazwa pliku z URL-a może zawierać query/fragment i znaki
        // niedozwolone w Windows — sanityzujemy.
        let name = sanitize_filename(&name);

        let dest = unique_path(&dir, &name);
        let resume_from = std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);

        {
            let mut dl = shared.downloads.borrow_mut();
            if let Some(existing) = dl.iter_mut().find(|d| d.id == item_id) {
                existing.name = name;
                existing.url = url.to_string();
                existing.path = dest.to_string_lossy().to_string();
                existing.status = "pobieranie".to_string();
                existing.error = None;
                existing.speed = 0;
                existing.total = None;
            } else {
                dl.push(DownloadItem {
                    id: item_id,
                    name,
                    url: url.to_string(),
                    path: dest.to_string_lossy().to_string(),
                    status: "pobieranie".to_string(),
                    total: None,
                    downloaded: resume_from,
                    speed: 0,
                    error: None,
                    native: false,
                });
            }
        }
        shared.push_state();

        let control = Arc::new(Control {
            paused: AtomicBool::new(false),
            cancel: AtomicBool::new(false),
        });
        self.controls.lock().unwrap().insert(item_id, control.clone());

        let client = self.client.clone();
        let proxy = shared.proxy.clone();
        let controls = self.controls.clone();
        let dest = dest.clone();
        let url = url.to_string();

        self.runtime.spawn(async move {
            let result = run_download(
                client,
                control.clone(),
                proxy.clone(),
                item_id,
                url,
                dest,
                resume_from,
                referer,
            )
            .await;
            controls.lock().unwrap().remove(&item_id);
            match result {
                Ok((downloaded, total)) => send_update(
                    &proxy, item_id, "ukończono", total, downloaded, 0, None,
                ),
                Err((DownloadError::Canceled, downloaded, total)) => send_update(
                    &proxy, item_id, "anulowane", total, downloaded, 0, None,
                ),
                Err((DownloadError::Failed(msg), downloaded, total)) => send_update(
                    &proxy, item_id, "błąd", total, downloaded, 0, Some(msg),
                ),
            }
        });

        item_id
    }

    /// Pobieranie inicjowane przez WebView2 (kliknięcie linku na stronie).
    /// WebView2 pobiera NATYWNIE — z cookies sesji, redirectami itp. —
    /// do podanej ścieżki. Zwraca docelową ścieżkę do ustawienia jako
    /// ResultFilePath. Zwraca None, gdy nie udało się zarejestrować.
    pub fn native_begin(
        &self,
        shared: &Rc<BrowserShared>,
        url: &str,
        suggested_name: Option<&str>,
    ) -> Option<PathBuf> {
        let dir_setting = shared.settings.borrow().download_dir.clone();
        let dir = if dir_setting.trim().is_empty() {
            default_downloads_dir()
        } else {
            PathBuf::from(&dir_setting)
        };
        let _ = std::fs::create_dir_all(&dir);
        let name = suggested_name
            .map(sanitize_filename)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "pobieranie".to_string());
        let dest = unique_path(&dir, &name);
        let id = shared.alloc_id();
        {
            let mut dl = shared.downloads.borrow_mut();
            dl.push(DownloadItem {
                id,
                name,
                url: url.to_string(),
                path: dest.to_string_lossy().to_string(),
                status: "pobieranie".to_string(),
                total: None,
                downloaded: 0,
                speed: 0,
                error: None,
                native: true,
            });
        }
        shared.push_state();
        Some(dest)
    }

    /// Pobiera film HLS (playlistę medialną) segment po segmencie do
    /// jednego pliku .ts (lub .mp4 dla fMP4). `playlist_url` to URL
    /// konkretnej jakości z wariantów master playlisty.
    pub fn begin_hls(
        self: &Arc<Self>,
        shared: &Rc<BrowserShared>,
        playlist_url: &str,
        suggested_name: Option<&str>,
        referer: Option<String>,
    ) -> u64 {
        let item_id = shared.alloc_id();
        let dir_setting = shared.settings.borrow().download_dir.clone();
        let dir = if dir_setting.trim().is_empty() {
            default_downloads_dir()
        } else {
            PathBuf::from(&dir_setting)
        };
        let _ = std::fs::create_dir_all(&dir);

        let name = suggested_name
            .map(sanitize_filename)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "wideo.ts".to_string());
        let dest = unique_path(&dir, &name);

        {
            let mut dl = shared.downloads.borrow_mut();
            dl.push(DownloadItem {
                id: item_id,
                name,
                url: playlist_url.to_string(),
                path: dest.to_string_lossy().to_string(),
                status: "pobieranie".to_string(),
                total: None,
                downloaded: 0,
                speed: 0,
                error: None,
                native: false,
            });
        }
        shared.push_state();

        let control = Arc::new(Control {
            paused: AtomicBool::new(false),
            cancel: AtomicBool::new(false),
        });
        self.controls.lock().unwrap().insert(item_id, control.clone());

        // Ścieżka finalna zostanie ustalona na wątku UI (ext .ts/.mp4
        // zależy od formatu playlisty — fMP4 vs TS).
        let (tx, rx) = tokio::sync::oneshot::channel::<PathBuf>();
        self.hls_paths.lock().unwrap().insert(item_id, tx);

        let client = self.client.clone();
        let proxy = shared.proxy.clone();
        let controls = self.controls.clone();
        let waiters = self.hls_paths.clone();
        let playlist_url = playlist_url.to_string();

        self.runtime.spawn(async move {
            let result = run_hls_download(
                client,
                control.clone(),
                proxy.clone(),
                waiters,
                item_id,
                playlist_url,
                referer,
                rx,
            )
            .await;
            controls.lock().unwrap().remove(&item_id);
            match result {
                Ok(downloaded) => send_update(
                    &proxy, item_id, "ukończono", None, downloaded, 0, None,
                ),
                Err((DownloadError::Canceled, downloaded, _)) => send_update(
                    &proxy, item_id, "anulowane", None, downloaded, 0, None,
                ),
                Err((DownloadError::Failed(msg), downloaded, _)) => send_update(
                    &proxy, item_id, "błąd", None, downloaded, 0, Some(msg),
                ),
            }
        });

        item_id
    }

    /// Obsługa UiEvent::HlsExt na wątku UI: dopasowuje rozszerzenie pliku
    /// (.mp4 dla fMP4, .ts dla MPEG-TS) i odsyła finalną ścieżkę do taska.
    pub fn resolve_hls_path(
        &self,
        shared: &Rc<BrowserShared>,
        id: u64,
        fmp4: bool,
    ) {
        let sender = self.hls_paths.lock().unwrap().remove(&id);
        let Some(sender) = sender else { return };
        let new_path = {
            let mut dl = shared.downloads.borrow_mut();
            if let Some(item) = dl.iter_mut().find(|d| d.id == id) {
                let cur = PathBuf::from(&item.path);
                let is_mp4 = cur.extension().map(|e| e == "mp4").unwrap_or(false);
                if fmp4 != is_mp4 {
                    let stem = cur
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| "wideo".to_string());
                    let dir = cur.parent().map(|p| p.to_path_buf()).unwrap_or_default();
                    let new_name = if fmp4 {
                        format!("{stem}.mp4")
                    } else {
                        format!("{stem}.ts")
                    };
                    let p = unique_path(&dir, &new_name);
                    item.name = new_name;
                    item.path = p.to_string_lossy().to_string();
                    p
                } else {
                    cur
                }
            } else {
                PathBuf::new()
            }
        };
        shared.push_state();
        let _ = sender.send(new_path);
    }

    /// Zakończenie natywnego pobierania WebView2 (download_completed_handler).
    pub fn native_finish(&self, shared: &Rc<BrowserShared>, path: Option<&PathBuf>, success: bool) {
        let found = {
            let dl = shared.downloads.borrow();
            dl.iter()
                .find(|d| {
                    d.native
                        && path
                            .map(|p| d.path == p.to_string_lossy())
                            .unwrap_or(false)
                })
                .map(|d| (d.id, d.path.clone()))
        };
        if let Some((id, file_path)) = found {
            let size = std::fs::metadata(&file_path).map(|m| m.len()).unwrap_or(0);
            {
                let mut dl = shared.downloads.borrow_mut();
                if let Some(it) = dl.iter_mut().find(|d| d.id == id) {
                    if success && size > 0 {
                        it.status = "ukończono".to_string();
                        it.downloaded = size;
                        it.error = None;
                    } else if success {
                        it.status = "błąd".to_string();
                        it.error = Some("Pusty plik".to_string());
                    } else {
                        it.status = "błąd".to_string();
                        it.error = Some("Pobieranie przerwane".to_string());
                    }
                }
            }
            if success && size > 0 && shared.settings.borrow().auto_open_download {
                let mut c = std::process::Command::new("cmd");
                c.args(["/c", "start", "", &file_path]);
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    c.creation_flags(0x08000000);
                }
                let _ = c.spawn();
            }
            shared.push_state();
        }
    }

    pub fn pause(self: &Arc<Self>, shared: &Rc<BrowserShared>, id: u64) {
        if let Some(c) = self.controls.lock().unwrap().get(&id) {
            c.paused.store(true, Ordering::Relaxed);
        }
        if let Some(item) = shared.downloads.borrow_mut().iter_mut().find(|d| d.id == id) {
            if item.status == "pobieranie" && !item.native {
                item.status = "wstrzymane".to_string();
            }
        }
        shared.push_state();
    }

    pub fn resume(self: &Arc<Self>, shared: &Rc<BrowserShared>, id: u64) {
        if let Some(c) = self.controls.lock().unwrap().get(&id) {
            c.paused.store(false, Ordering::Relaxed);
        }
        if let Some(item) = shared.downloads.borrow_mut().iter_mut().find(|d| d.id == id) {
            if item.status == "wstrzymane" && !item.native {
                item.status = "pobieranie".to_string();
            }
        }
        shared.push_state();
    }

    pub fn cancel(self: &Arc<Self>, shared: &Rc<BrowserShared>, id: u64) {
        if let Some(c) = self.controls.lock().unwrap().get(&id) {
            c.cancel.store(true, Ordering::Relaxed);
        }
        if let Some(item) = shared.downloads.borrow_mut().iter_mut().find(|d| d.id == id) {
            if !item.native {
                item.status = "anulowane".to_string();
            }
        }
        shared.push_state();
    }

    pub fn retry(self: &Arc<Self>, shared: &Rc<BrowserShared>, id: u64) {
        let item = shared.downloads.borrow().iter().find(|d| d.id == id).cloned();
        if let Some(item) = item {
            if !item.native
                && matches!(item.status.as_str(), "błąd" | "anulowane" | "wstrzymane")
            {
                self.begin(shared, &item.url, Some(&item.name), Some(id));
            }
        }
    }
}

enum DownloadError {
    Canceled,
    Failed(String),
}

async fn run_download(
    client: reqwest::Client,
    control: Arc<Control>,
    proxy: tao::event_loop::EventLoopProxy<UiEvent>,
    id: u64,
    url: String,
    dest: PathBuf,
    resume_from: u64,
    referer: Option<String>,
) -> Result<(u64, Option<u64>), (DownloadError, u64, Option<u64>)> {
    let mut downloaded = resume_from;
    let mut total: Option<u64> = None;
    macro_rules! fail {
        ($e:expr) => {
            return Err(($e, downloaded, total))
        };
    }
    let mut file = match tokio::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(resume_from > 0)
        .truncate(resume_from == 0)
        .open(&dest)
        .await
    {
        Ok(f) => f,
        Err(e) => fail!(DownloadError::Failed(format!("Plik: {e}"))),
    };

    let mut request = client
        .get(&url)
        // User-Agent przeglądarki — część CDN-ów odrzuca nietypowe UA.
        .header(
            reqwest::header::USER_AGENT,
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
        );
    if let Some(r) = referer {
        request = request.header(reqwest::header::REFERER, r);
    }
    if resume_from > 0 {
        request = request.header(reqwest::header::RANGE, format!("bytes={resume_from}-"));
    }
    let response = match request.send().await {
        Ok(r) => r,
        Err(e) => fail!(DownloadError::Failed(format!("Sieć: {e}"))),
    };

    let mut offset = resume_from;
    if resume_from > 0 && response.status() == reqwest::StatusCode::OK {
        // Serwer nie obsługuje Range — zaczynamy od nowa.
        file = match tokio::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&dest)
            .await
        {
            Ok(f) => f,
            Err(e) => fail!(DownloadError::Failed(format!("Plik: {e}"))),
        };
        offset = 0;
        downloaded = 0;
    }
    if !response.status().is_success() {
        fail!(DownloadError::Failed(format!("HTTP {}", response.status())));
    }

    // Klasyczny objaw „pobrania bez logowania”: serwer zwraca 200 z
    // stroną HTML (logowanie/błąd) zamiast pliku. Jeśli nazwa pliku
    // nie kończy się na .html, traktujemy to jako błąd — inaczej
    // użytkownik dostałby „ukończono” z plikiem HTML.
    let is_html = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.to_lowercase().contains("text/html"))
        .unwrap_or(false);
    let name_lower = dest
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let expects_html = name_lower.ends_with(".html") || name_lower.ends_with(".htm");
    if is_html && !expects_html {
        fail!(DownloadError::Failed(
            "Serwer zwrócił stronę HTML zamiast pliku (wymagane logowanie lub zły link)".to_string(),
        ));
    }

    total = response.content_length().map(|l| l + offset);
    let mut stream = response.bytes_stream();
    let mut window_bytes: u64 = 0;
    let mut window_start = std::time::Instant::now();

    while let Some(chunk) = stream.next().await {
        if control.cancel.load(Ordering::Relaxed) {
            fail!(DownloadError::Canceled);
        }
        while control.paused.load(Ordering::Relaxed) {
            if control.cancel.load(Ordering::Relaxed) {
                fail!(DownloadError::Canceled);
            }
            tokio::time::sleep(std::time::Duration::from_millis(120)).await;
        }
        let chunk = match chunk {
            Ok(c) => c,
            Err(e) => fail!(DownloadError::Failed(format!("Odczyt: {e}"))),
        };
        if let Err(e) = file.write_all(&chunk).await {
            fail!(DownloadError::Failed(format!("Zapis: {e}")));
        }
        downloaded += chunk.len() as u64;
        window_bytes += chunk.len() as u64;

        if window_start.elapsed() >= std::time::Duration::from_millis(300) {
            let secs = window_start.elapsed().as_secs_f64().max(0.001);
            let speed = (window_bytes as f64 / secs) as u64;
            send_update(&proxy, id, "pobieranie", total, downloaded, speed, None);
            window_bytes = 0;
            window_start = std::time::Instant::now();
        }
    }
    file.flush().await.ok();
    drop(file);
    // Weryfikacja: plik musi istnieć i mieć treść. Pusty plik po
    // „ukończono” to zwykle objaw błędu po stronie serwera.
    let size = std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
    if size == 0 {
        fail!(DownloadError::Failed(
            "Serwer zwrócił pusty plik (może wymagać logowania)".to_string(),
        ));
    }
    Ok((downloaded, total))
}

/// Pobiera wszystkie segmenty playlisty HLS do jednego pliku.
/// Zwraca łączną liczbę pobranych bajtów.
async fn run_hls_download(
    client: reqwest::Client,
    control: Arc<Control>,
    proxy: tao::event_loop::EventLoopProxy<UiEvent>,
    waiters: Arc<Mutex<HashMap<u64, tokio::sync::oneshot::Sender<PathBuf>>>>,
    id: u64,
    playlist_url: String,
    referer: Option<String>,
    path_rx: tokio::sync::oneshot::Receiver<PathBuf>,
) -> Result<u64, (DownloadError, u64, Option<u64>)> {
    let mut downloaded: u64 = 0;
    macro_rules! fail {
        ($e:expr) => {{
            waiters.lock().unwrap().remove(&id);
            return Err(($e, downloaded, None))
        }};
    }

    let media = match crate::video_detector::hls_media_info(&client, &playlist_url).await {
        Ok(m) => m,
        Err(e) => fail!(DownloadError::Failed(e)),
    };
    if media.encrypted {
        fail!(DownloadError::Failed(
            "HLS szyfrowany (EXT-X-KEY) — pobieranie nieobsługiwane".to_string(),
        ));
    }

    // Poproś wątek UI o finalną ścieżkę (odpowiednie rozszerzenie).
    let _ = proxy.send_event(UiEvent::HlsExt { id, fmp4: media.fmp4 });
    let dest = match path_rx.await {
        Ok(p) => p,
        Err(_) => fail!(DownloadError::Failed("Utracono ścieżkę pliku".to_string())),
    };

    let mut file = match tokio::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&dest)
        .await
    {
        Ok(f) => f,
        Err(e) => fail!(DownloadError::Failed(format!("Plik: {e}"))),
    };

    let total_segments = media.segments.len();
    for (idx, seg_url) in media.segments.iter().enumerate() {
        if control.cancel.load(Ordering::Relaxed) {
            fail!(DownloadError::Canceled);
        }
        while control.paused.load(Ordering::Relaxed) {
            if control.cancel.load(Ordering::Relaxed) {
                fail!(DownloadError::Canceled);
            }
            tokio::time::sleep(std::time::Duration::from_millis(120)).await;
        }

        let mut req = client
            .get(seg_url)
            .header(
                reqwest::header::USER_AGENT,
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
            );
        if let Some(r) = &referer {
            req = req.header(reqwest::header::REFERER, r.clone());
        }
        let response = match req.send().await {
            Ok(r) => r,
            Err(e) => fail!(DownloadError::Failed(format!("Segment {}/{}: {e}", idx + 1, total_segments))),
        };
        if !response.status().is_success() {
            fail!(DownloadError::Failed(format!(
                "Segment {}/{}: HTTP {}",
                idx + 1,
                total_segments,
                response.status()
            )));
        }
        let mut stream = response.bytes_stream();
        while let Some(chunk) = stream.next().await {
            if control.cancel.load(Ordering::Relaxed) {
                fail!(DownloadError::Canceled);
            }
            let chunk = match chunk {
                Ok(c) => c,
                Err(e) => fail!(DownloadError::Failed(format!("Odczyt: {e}"))),
            };
            if let Err(e) = file.write_all(&chunk).await {
                fail!(DownloadError::Failed(format!("Zapis: {e}")));
            }
            downloaded += chunk.len() as u64;
        }
        send_update(&proxy, id, "pobieranie", None, downloaded, 0, None);
    }
    file.flush().await.ok();
    drop(file);

    let size = std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
    if size == 0 {
        fail!(DownloadError::Failed("Pusty plik po pobraniu".to_string()));
    }
    Ok(downloaded)
}

fn send_update(
    proxy: &tao::event_loop::EventLoopProxy<UiEvent>,
    id: u64,
    status: &str,
    total: Option<u64>,
    downloaded: u64,
    speed: u64,
    error: Option<String>,
) {
    let _ = proxy.send_event(UiEvent::Download(DownloadUpdate {
        id,
        status: status.to_string(),
        total,
        downloaded,
        speed,
        error,
    }));
}

/// Usuwa znaki niedozwolone w nazwach plików Windows i query/fragment
/// z końcówki nazwy (np. `video.mp4?token=abc` → `video.mp4`).
pub fn sanitize_filename(name: &str) -> String {
    // Odetnij query/fragment, jeśli ktoś podał pełny URL jako nazwę.
    let base = name.split(['?', '#']).next().unwrap_or(name);
    let cleaned: String = base
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let cleaned = cleaned.trim().trim_end_matches('.').trim().to_string();
    if cleaned.is_empty() {
        "pobieranie".to_string()
    } else {
        cleaned
    }
}

pub fn unique_path(dir: &PathBuf, name: &str) -> PathBuf {
    let candidate = dir.join(name);
    if !candidate.exists() {
        return candidate;
    }
    let stem = candidate
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let ext = candidate
        .extension()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    for i in 1..1000 {
        let next = if ext.is_empty() {
            dir.join(format!("{stem} ({i})"))
        } else {
            dir.join(format!("{stem} ({i}).{ext}"))
        };
        if !next.exists() {
            return next;
        }
    }
    candidate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique_path_avoids_overwrite() {
        let dir = std::env::temp_dir().join(format!("gitsurf-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let first = unique_path(&dir, "plik.txt");
        std::fs::write(&first, b"x").unwrap();
        let second = unique_path(&dir, "plik.txt");
        assert_ne!(first, second);
        assert!(second.to_string_lossy().contains("(1)"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unique_path_no_ext() {
        let dir = std::env::temp_dir().join(format!("gitsurf-test2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = unique_path(&dir, "README");
        assert_eq!(p.file_name().unwrap(), "README");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sanitize_filename_strips_invalid() {
        assert_eq!(sanitize_filename("video.mp4?token=abc"), "video.mp4");
        assert_eq!(sanitize_filename("a/b\\c:d*e\"f<g>h|i"), "a_b_c_d_e_f_g_h_i");
        assert_eq!(sanitize_filename("plik."), "plik");
        assert_eq!(sanitize_filename("   "), "pobieranie");
        assert_eq!(sanitize_filename("normalne-nazwa_1.zip"), "normalne-nazwa_1.zip");
    }
}
