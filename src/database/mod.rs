use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Clone, Serialize, Deserialize)]
pub struct HistoryItem {
    pub id: i64,
    pub url: String,
    pub title: String,
    pub visited_at: i64,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: i64,
    pub url: String,
    pub title: String,
    pub folder: String,
}

pub struct Db {
    conn: Mutex<Connection>,
}

impl Db {
    pub fn open() -> Self {
        let dir = data_dir();
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("gitsurf.db");
        let conn = Connection::open(&path).expect("Nie można otworzyć bazy GitSurf");
        let db = Self { conn: Mutex::new(conn) };
        db.init();
        db
    }

    fn init(&self) {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                url TEXT NOT NULL,
                title TEXT NOT NULL DEFAULT '',
                visited_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_history_time ON history(visited_at DESC);
            CREATE TABLE IF NOT EXISTS bookmarks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                url TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL DEFAULT '',
                folder TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );",
        )
        .expect("Błąd inicjalizacji bazy GitSurf");
    }

    pub fn history_add(&self, url: &str, title: &str) {
        let now = chrono_free_now();
        let conn = self.conn.lock().unwrap();
        // Nie duplikuj z rzędu tego samego URL (reload, redirect, powrót).
        let last_url: Option<String> = conn
            .query_row(
                "SELECT url FROM history ORDER BY visited_at DESC, id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .ok();
        if last_url.as_deref() == Some(url) {
            return;
        }
        let _ = conn.execute(
            "INSERT INTO history (url, title, visited_at) VALUES (?1, ?2, ?3)",
            params![url, title, now],
        );
    }

    pub fn history_recent(&self, limit: usize) -> Vec<HistoryItem> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, url, title, visited_at FROM history ORDER BY visited_at DESC LIMIT ?1")
            .unwrap();
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                Ok(HistoryItem {
                    id: r.get(0)?,
                    url: r.get(1)?,
                    title: r.get(2)?,
                    visited_at: r.get(3)?,
                })
            })
            .unwrap();
        rows.filter_map(|r| r.ok()).collect()
    }

    pub fn history_delete(&self, id: i64) {
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute("DELETE FROM history WHERE id = ?1", params![id]);
    }

    pub fn history_clear(&self) {
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute("DELETE FROM history", []);
    }

    pub fn bookmark_add(&self, url: &str, title: &str, folder: &str) -> bool {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR IGNORE INTO bookmarks (url, title, folder) VALUES (?1, ?2, ?3)",
            params![url, title, folder],
        )
        .is_ok()
    }

    pub fn bookmark_update(&self, id: i64, title: &str, folder: &str) {
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute(
            "UPDATE bookmarks SET title = ?1, folder = ?2 WHERE id = ?3",
            params![title, folder, id],
        );
    }

    pub fn bookmark_remove(&self, id: i64) {
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute("DELETE FROM bookmarks WHERE id = ?1", params![id]);
    }

    pub fn bookmarks_all(&self) -> Vec<Bookmark> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, url, title, folder FROM bookmarks ORDER BY title COLLATE NOCASE")
            .unwrap();
        let rows = stmt
            .query_map([], |r| {
                Ok(Bookmark {
                    id: r.get(0)?,
                    url: r.get(1)?,
                    title: r.get(2)?,
                    folder: r.get(3)?,
                })
            })
            .unwrap();
        rows.filter_map(|r| r.ok()).collect()
    }

    pub fn setting_get(&self, key: &str) -> Option<String> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |r| r.get(0),
        )
        .ok()
    }

    pub fn setting_set(&self, key: &str, value: &str) {
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        );
    }
}

pub fn data_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("GitSurf");
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("data")
}

pub fn default_downloads_dir() -> PathBuf {
    let base = std::env::var("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    base.join("Downloads").join("GitSurf")
}

fn chrono_free_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
