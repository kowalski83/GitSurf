use crate::browser::{BrowserShared, UiEvent};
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
        let item_id = id.unwrap_or_else(|| shared.alloc_id());
        let dir = PathBuf::from(&shared.settings.borrow().download_dir);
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

    pub fn pause(self: &Arc<Self>, shared: &Rc<BrowserShared>, id: u64) {
        if let Some(c) = self.controls.lock().unwrap().get(&id) {
            c.paused.store(true, Ordering::Relaxed);
        }
        if let Some(item) = shared.downloads.borrow_mut().iter_mut().find(|d| d.id == id) {
            if item.status == "pobieranie" {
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
            if item.status == "wstrzymane" {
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
            item.status = "anulowane".to_string();
        }
        shared.push_state();
    }

    pub fn retry(self: &Arc<Self>, shared: &Rc<BrowserShared>, id: u64) {
        let item = shared.downloads.borrow().iter().find(|d| d.id == id).cloned();
        if let Some(item) = item {
            if matches!(item.status.as_str(), "błąd" | "anulowane" | "wstrzymane") {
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

    let mut request = client.get(&url);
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
    Ok((downloaded, total))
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
}
