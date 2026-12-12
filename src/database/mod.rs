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
    pub favicon: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: i64,
    pub url: String,
    pub title: String,
    pub folder: String,
    pub favicon: String,
    pub created_at: i64,
    pub sort_order: i64,
}

/// Metadane zapisanego logowania — BEZ hasła (hasło tylko w password_blob).
#[derive(Clone, Serialize, Deserialize)]
pub struct CredentialMeta {
    pub id: i64,
    pub origin: String,
    pub username: String,
    pub created_at: i64,
}

pub struct Db {
    conn: Mutex<Connection>,
}

impl Db {
    /// Otwiera bazę gitsurf.db w podanym katalogu (dla profili).
    pub fn open_in(dir: &std::path::Path) -> Self {
        let _ = std::fs::create_dir_all(dir);
        let path = dir.join("gitsurf.db");
        let conn = Connection::open(&path).expect("Nie można otworzyć bazy GitSurf");
        let db = Self { conn: Mutex::new(conn) };
        db.init();
        db
    }

    /// Baza w pamięci — tylko do testów.
    #[cfg(test)]
    pub fn open_in_memory() -> Self {
        let conn = Connection::open_in_memory().expect("Błąd bazy testowej");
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
            CREATE INDEX IF NOT EXISTS idx_history_url ON history(url);
            CREATE TABLE IF NOT EXISTS bookmarks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                url TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL DEFAULT '',
                folder TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS browser_sessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                saved_at INTEGER NOT NULL,
                active_tab INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS session_tabs (
                session_id INTEGER NOT NULL,
                position INTEGER NOT NULL,
                url TEXT NOT NULL,
                title TEXT NOT NULL DEFAULT '',
                pinned INTEGER NOT NULL DEFAULT 0,
                FOREIGN KEY(session_id) REFERENCES browser_sessions(id) ON DELETE CASCADE
            );
            CREATE INDEX IF NOT EXISTS idx_session_tabs_session ON session_tabs(session_id);
            CREATE TABLE IF NOT EXISTS saved_credentials (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                origin TEXT NOT NULL,
                username TEXT NOT NULL,
                password_blob TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                UNIQUE(origin, username)
            );
            CREATE INDEX IF NOT EXISTS idx_credentials_origin ON saved_credentials(origin);",
        )
        .expect("Błąd inicjalizacji bazy GitSurf");
        // Migracje: dodaj kolumny do istniejących tabel (ignoruj duplikaty).
        for (table, col, decl) in [
            ("history", "favicon", "TEXT NOT NULL DEFAULT ''"),
            ("bookmarks", "favicon", "TEXT NOT NULL DEFAULT ''"),
            ("bookmarks", "created_at", "INTEGER NOT NULL DEFAULT 0"),
            ("bookmarks", "sort_order", "INTEGER NOT NULL DEFAULT 0"),
        ] {
            let _ = conn.execute(
                &format!("ALTER TABLE {table} ADD COLUMN {col} {decl}"),
                [],
            );
        }
    }

    // ---------- Historia ----------

    pub fn history_add(&self, url: &str, title: &str, favicon: &str) {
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
            "INSERT INTO history (url, title, visited_at, favicon) VALUES (?1, ?2, ?3, ?4)",
            params![url, title, now, favicon],
        );
    }

    pub fn history_recent(&self, limit: usize) -> Vec<HistoryItem> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, url, title, visited_at, favicon FROM history ORDER BY visited_at DESC LIMIT ?1")
            .unwrap();
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                Ok(HistoryItem {
                    id: r.get(0)?,
                    url: r.get(1)?,
                    title: r.get(2)?,
                    visited_at: r.get(3)?,
                    favicon: r.get(4)?,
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

    // ---------- Zakładki ----------

    pub fn bookmark_add(&self, url: &str, title: &str, folder: &str, favicon: &str) -> bool {
        let now = chrono_free_now();
        let conn = self.conn.lock().unwrap();
        let next_order: i64 = conn
            .query_row("SELECT COALESCE(MAX(sort_order),0)+1 FROM bookmarks", [], |r| {
                r.get(0)
            })
            .unwrap_or(1);
        let exists: bool = conn
            .query_row(
                "SELECT 1 FROM bookmarks WHERE url = ?1",
                params![url],
                |_| Ok(true),
            )
            .unwrap_or(false);
        if exists {
            return false;
        }
        conn.execute(
            "INSERT INTO bookmarks (url, title, folder, favicon, created_at, sort_order) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![url, title, folder, favicon, now, next_order],
        )
        .is_ok()
    }

    /// Zwraca id zakładki o danym URL (jeśli istnieje).
    pub fn bookmark_find_id(&self, url: &str) -> Option<i64> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id FROM bookmarks WHERE url = ?1",
            params![url],
            |r| r.get(0),
        )
        .ok()
    }

    pub fn bookmark_remove_url(&self, url: &str) {
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute("DELETE FROM bookmarks WHERE url = ?1", params![url]);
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

    /// Przesuwa zakładkę w górę (dir=-1) lub w dół (dir=1) na liście.
    pub fn bookmark_move(&self, id: i64, dir: i64) {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, sort_order FROM bookmarks ORDER BY sort_order, title COLLATE NOCASE")
            .unwrap();
        let rows: Vec<(i64, i64)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();
        let pos = match rows.iter().position(|(rid, _)| *rid == id) {
            Some(p) => p,
            None => return,
        };
        let target = pos as i64 + dir;
        if target < 0 || target >= rows.len() as i64 {
            return;
        }
        let (id_a, ord_a) = rows[pos];
        let (id_b, ord_b) = rows[target as usize];
        let _ = conn.execute(
            "UPDATE bookmarks SET sort_order = ?1 WHERE id = ?2",
            params![ord_b, id_a],
        );
        let _ = conn.execute(
            "UPDATE bookmarks SET sort_order = ?1 WHERE id = ?2",
            params![ord_a, id_b],
        );
    }

    pub fn bookmarks_all(&self) -> Vec<Bookmark> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, url, title, folder, favicon, created_at, sort_order FROM bookmarks ORDER BY sort_order, title COLLATE NOCASE")
            .unwrap();
        let rows = stmt
            .query_map([], |r| {
                Ok(Bookmark {
                    id: r.get(0)?,
                    url: r.get(1)?,
                    title: r.get(2)?,
                    folder: r.get(3)?,
                    favicon: r.get(4)?,
                    created_at: r.get(5)?,
                    sort_order: r.get(6)?,
                })
            })
            .unwrap();
        rows.filter_map(|r| r.ok()).collect()
    }

    // ---------- Sesja ----------

    /// Zapisuje całą sesję (karty + aktywna pozycja). Zamienia poprzednią.
    pub fn session_save(&self, active_pos: i64, tabs: &[(String, String, bool)]) {
        let now = chrono_free_now();
        let mut conn = self.conn.lock().unwrap();
        let tx = match conn.transaction() {
            Ok(t) => t,
            Err(_) => return,
        };
        let _ = tx.execute("DELETE FROM session_tabs", []);
        let _ = tx.execute("DELETE FROM browser_sessions", []);
        if let Ok(sid) = tx.query_row(
            "INSERT INTO browser_sessions (saved_at, active_tab) VALUES (?1, ?2) RETURNING id",
            params![now, active_pos],
            |r| r.get::<_, i64>(0),
        ) {
            for (pos, (url, title, pinned)) in tabs.iter().enumerate() {
                let _ = tx.execute(
                    "INSERT INTO session_tabs (session_id, position, url, title, pinned) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![sid, pos as i64, url, title, *pinned as i64],
                );
            }
        }
        let _ = tx.commit();
    }

    /// Ładuje najnowszą sesję: (pozycja aktywnej karty, [(url, title, pinned)]).
    pub fn session_load(&self) -> Option<(i64, Vec<(String, String, bool)>)> {
        let conn = self.conn.lock().unwrap();
        let (sid, active): (i64, i64) = conn
            .query_row(
                "SELECT id, active_tab FROM browser_sessions ORDER BY id DESC LIMIT 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .ok()?;
        let mut stmt = conn
            .prepare("SELECT url, title, pinned FROM session_tabs WHERE session_id = ?1 ORDER BY position")
            .unwrap();
        let tabs: Vec<(String, String, bool)> = stmt
            .query_map(params![sid], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)? != 0,
                ))
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();
        if tabs.is_empty() {
            return None;
        }
        Some((active, tabs))
    }

    // ---------- Zapisane logowania ----------

    /// Wstawia lub aktualizuje hasło (blob = DPAPI+hex). Zwraca id wpisu.
    pub fn credential_upsert(&self, origin: &str, username: &str, blob: &str) -> i64 {
        let now = chrono_free_now();
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute(
            "INSERT INTO saved_credentials (origin, username, password_blob, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?4)
             ON CONFLICT(origin, username) DO UPDATE SET password_blob = excluded.password_blob, updated_at = excluded.updated_at",
            params![origin, username, blob, now],
        );
        conn.query_row(
            "SELECT id FROM saved_credentials WHERE origin = ?1 AND username = ?2",
            params![origin, username],
            |r| r.get(0),
        )
        .unwrap_or(0)
    }

    /// Wyszukuje dokładne dopasowanie (origin, username) → (id, blob).
    pub fn credential_find_exact(&self, origin: &str, username: &str) -> Option<(i64, String)> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, password_blob FROM saved_credentials WHERE origin = ?1 AND username = ?2",
            params![origin, username],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .ok()
    }

    /// Wszystkie logowania dla originu (dowolny użytkownik) → (id, username, blob, created_at).
    pub fn credential_find_origin(&self, origin: &str) -> Vec<(i64, String, String, i64)> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, username, password_blob, created_at FROM saved_credentials WHERE origin = ?1 ORDER BY updated_at DESC")
            .unwrap();
        stmt.query_map(params![origin], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect()
    }

    pub fn credential_update_password(&self, id: i64, blob: &str) {
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute(
            "UPDATE saved_credentials SET password_blob = ?1, updated_at = ?2 WHERE id = ?3",
            params![blob, chrono_free_now(), id],
        );
    }

    pub fn credential_update_username(&self, id: i64, username: &str) {
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute(
            "UPDATE saved_credentials SET username = ?1, updated_at = ?2 WHERE id = ?3",
            params![username, chrono_free_now(), id],
        );
    }

    pub fn credential_delete(&self, id: i64) {
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute("DELETE FROM saved_credentials WHERE id = ?1", params![id]);
    }

    /// Wszystkie wpisy (metadane + blob) do eksportu — hasła odszyfrowuje wywołujący.
    pub fn credential_all_with_blob(&self) -> Vec<(i64, String, String, String, i64)> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, origin, username, password_blob, created_at FROM saved_credentials ORDER BY origin, username")
            .unwrap();
        stmt.query_map([], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect()
    }

    pub fn credential_all_meta(&self) -> Vec<CredentialMeta> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, origin, username, created_at FROM saved_credentials ORDER BY origin, username")
            .unwrap();
        stmt.query_map([], |r| {
            Ok(CredentialMeta {
                id: r.get(0)?,
                origin: r.get(1)?,
                username: r.get(2)?,
                created_at: r.get(3)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect()
    }

    // ---------- Ustawienia ----------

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

/// Katalog User Data Folder WebView2 (trwały profil: cookies, localStorage).
pub fn webview_data_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        return PathBuf::from(local).join("GitSurf").join("EBWebView");
    }
    data_dir().join("EBWebView")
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_dedup_and_favicon() {
        let db = Db::open_in_memory();
        db.history_add("https://a.pl", "A", "https://a.pl/f.ico");
        db.history_add("https://a.pl", "A2", ""); // duplikat z rzędu — pomijany
        db.history_add("https://b.pl", "B", "");
        db.history_add("https://a.pl", "A3", ""); // inny URL pośrodku — dopuszczony
        let h = db.history_recent(10);
        assert_eq!(h.len(), 3);
        // visited_at ma sekundową rozdzielczość — kolejność remisowa.
        assert!(h.iter().any(|x| x.url == "https://a.pl" && x.favicon == "https://a.pl/f.ico"));
        assert!(h.iter().any(|x| x.url == "https://b.pl"));
    }

    #[test]
    fn bookmark_crud_and_move() {
        let db = Db::open_in_memory();
        assert!(db.bookmark_add("https://a.pl", "A", "", ""));
        assert!(db.bookmark_add("https://b.pl", "B", "", ""));
        assert!(db.bookmark_add("https://c.pl", "C", "", ""));
        assert!(!db.bookmark_add("https://a.pl", "A2", "", "")); // UNIQUE url
        let id_a = db.bookmark_find_id("https://a.pl").unwrap();
        db.bookmark_move(id_a, 1); // A w dół
        let all = db.bookmarks_all();
        assert_eq!(all[0].url, "https://b.pl");
        assert_eq!(all[1].url, "https://a.pl");
        db.bookmark_remove_url("https://b.pl");
        assert!(db.bookmark_find_id("https://b.pl").is_none());
    }

    #[test]
    fn session_roundtrip() {
        let db = Db::open_in_memory();
        let tabs = vec![
            ("https://a.pl".to_string(), "A".to_string(), true),
            ("https://b.pl".to_string(), "B".to_string(), false),
        ];
        db.session_save(1, &tabs);
        let (active, loaded) = db.session_load().unwrap();
        assert_eq!(active, 1);
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].0, "https://a.pl");
        assert!(loaded[0].2);
        // Drugi zapis zastępuje pierwszy
        db.session_save(0, &tabs[..1]);
        let (_, loaded2) = db.session_load().unwrap();
        assert_eq!(loaded2.len(), 1);
    }

    #[test]
    fn credentials_upsert_find_delete() {
        let db = Db::open_in_memory();
        let id = db.credential_upsert("https://a.pl", "user", "blob1");
        assert!(id > 0);
        let (id2, blob) = db.credential_find_exact("https://a.pl", "user").unwrap();
        assert_eq!(id2, id);
        assert_eq!(blob, "blob1");
        db.credential_update_password(id, "blob2");
        assert_eq!(db.credential_find_exact("https://a.pl", "user").unwrap().1, "blob2");
        assert_eq!(db.credential_find_origin("https://a.pl").len(), 1);
        assert!(db.credential_find_origin("https://b.pl").is_empty());
        db.credential_delete(id);
        assert!(db.credential_find_exact("https://a.pl", "user").is_none());
    }
}
