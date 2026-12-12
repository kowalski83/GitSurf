//! Import haseł bezpośrednio z innych przeglądarek (Chromium).
//!
//! Chrome, Edge, Brave, Vivaldi, Chromium i Opera przechowują hasła w
//! `%LOCALAPPDATA%\<Przeglądarka>\User Data\<Profil>\Login Data` (SQLite)
//! z kluczem AES-256 w `Local State` (os_crypt.encrypted_key, chroniony
//! DPAPI). Hasła w bazie są szyfrowane AES-256-GCM (prefiks `v10`/`v11`).
//!
//! Firefox NIE jest obsługiwany — jego hasła używają szyfrowania NSS
//! (key4.db + 3DES), którego nie da się wiarygodnie odszyfrować bez
//! bibliotek Mozilla NSS.
//!
//! Uwaga: Chrome 127+ (lipiec 2024) wprowadził „app-bound encryption"
//! (prefiks `v20`) — te wpisy są pomijane, bo wymagają uprawnień
//! procesowych samej przeglądarki.

use std::path::{Path, PathBuf};

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine;

use crate::database::Db;
use crate::passwords::{normalize_origin, save};

/// Wynik importu z jednej przeglądarki.
pub struct BrowserImportResult {
    pub name: String,
    pub imported: usize,
    pub skipped: usize,
    /// Komunikat o błędzie lub None przy sukcesie.
    pub error: Option<String>,
}

/// Wykryta przeglądarka do wyboru w UI (z liczbą zapisanych haseł).
pub struct BrowserInfo {
    pub name: String,
    pub count: usize,
}

pub struct ChromiumBrowser {
    pub name: &'static str,
    pub user_data: PathBuf,
}

fn local_appdata() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
}

fn roaming_appdata() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(PathBuf::from)
}

/// Wykrywa zainstalowane przeglądarki oparte na Chromium.
pub fn detect_browsers() -> Vec<ChromiumBrowser> {
    let mut out = Vec::new();
    if let Some(la) = local_appdata() {
        let candidates = [
            ("Google Chrome", la.join("Google\\Chrome\\User Data")),
            ("Microsoft Edge", la.join("Microsoft\\Edge\\User Data")),
            ("Brave", la.join("BraveSoftware\\Brave-Browser\\User Data")),
            ("Vivaldi", la.join("Vivaldi\\User Data")),
            ("Chromium", la.join("Chromium\\User Data")),
        ];
        for (name, dir) in candidates {
            if dir.join("Local State").exists() {
                out.push(ChromiumBrowser { name, user_data: dir });
            }
        }
    }
    if let Some(ra) = roaming_appdata() {
        let opera = ra.join("Opera Software\\Opera Stable");
        if opera.join("Local State").exists() {
            out.push(ChromiumBrowser {
                name: "Opera",
                user_data: opera,
            });
        }
        let opera_gx = ra.join("Opera Software\\Opera GX Stable");
        if opera_gx.join("Local State").exists() {
            out.push(ChromiumBrowser {
                name: "Opera GX",
                user_data: opera_gx,
            });
        }
    }
    out
}

/// Odczytuje klucz AES-256 z `Local State` → os_crypt.encrypted_key.
/// Format: base64("DPAPI" + blob DPAPI) → po odchronieniu 32 bajty klucza.
fn load_aes_key(user_data: &Path) -> Option<[u8; 32]> {
    let text = std::fs::read_to_string(user_data.join("Local State")).ok()?;
    let json: serde_json::Value = serde_json::from_str(&text).ok()?;
    let b64 = json
        .get("os_crypt")?
        .get("encrypted_key")?
        .as_str()?;
    let raw = base64::engine::general_purpose::STANDARD.decode(b64).ok()?;
    // Prefiks „DPAPI” (5 bajtów) — reszta to blob ChronProtectData.
    let blob = raw.strip_prefix(b"DPAPI").unwrap_or(&raw);
    let key = dpapi_unprotect(blob)?;
    if key.len() != 32 {
        return None;
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(&key);
    Some(out)
}

#[cfg(windows)]
fn dpapi_unprotect(data: &[u8]) -> Option<Vec<u8>> {
    crate::passwords::dpapi::unprotect(data)
}

#[cfg(not(windows))]
fn dpapi_unprotect(_data: &[u8]) -> Option<Vec<u8>> {
    None
}

/// Odszyfrowuje hasło z `password_value` (BLOB z tabeli logins).
/// Zwraca None dla v20 (app-bound), uszkodzonych danych i błędów DPAPI.
fn decrypt_chromium_password(blob: &[u8], key: &[u8; 32]) -> Option<String> {
    if blob.len() < 3 {
        return None;
    }
    let prefix = &blob[..3];
    if prefix == b"v20" {
        // App-bound encryption (Chrome 127+) — poza zasięgiem.
        return None;
    }
    if prefix == b"v10" || prefix == b"v11" {
        // AES-256-GCM: nonce 12 B po prefiksie, potem ciphertext+tag.
        if blob.len() < 3 + 12 + 16 {
            return None;
        }
        let nonce = Nonce::from_slice(&blob[3..15]);
        let ciphertext = &blob[15..];
        let cipher = Aes256Gcm::new_from_slice(key).ok()?;
        let plain = cipher
            .decrypt(nonce, Payload { msg: ciphertext, aad: &[] })
            .ok()?;
        return String::from_utf8(plain).ok();
    }
    // Bardzo stare Chrome: hasło to bezpośredni blob DPAPI.
    let plain = dpapi_unprotect(blob)?;
    String::from_utf8(plain).ok()
}

/// Importuje hasła z jednego profilu Chromium.
/// Zwraca (imported, skipped).
fn import_profile(db: &Db, profile_dir: &Path, key: &[u8; 32]) -> (usize, usize) {
    let login_data = profile_dir.join("Login Data");
    if !login_data.exists() {
        return (0, 0);
    }
    // SQLite jest zablokowane, gdy przeglądarka działa — kopiujemy do temp.
    let tmp = std::env::temp_dir().join(format!(
        "gitsurf-import-{}-LoginData",
        profile_dir.file_name().unwrap_or_default().to_string_lossy()
    ));
    if std::fs::copy(&login_data, &tmp).is_err() {
        return (0, 0);
    }
    let result = (|| {
        let conn = rusqlite::Connection::open_with_flags(
            &tmp,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .ok()?;
        let mut stmt = conn
            .prepare(
                "SELECT origin_url, username_value, password_value
                 FROM logins
                 WHERE password_value IS NOT NULL
                   AND password_value != ''
                   AND COALESCE(blacklisted_by_user, 0) = 0",
            )
            .ok()?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Vec<u8>>(2)?,
                ))
            })
            .ok()?;
        let mut imported = 0usize;
        let mut skipped = 0usize;
        for row in rows.flatten() {
            let (origin_raw, username, blob) = row;
            let origin = normalize_origin(&origin_raw);
            if origin.is_empty() || username.trim().is_empty() {
                skipped += 1;
                continue;
            }
            match decrypt_chromium_password(&blob, key) {
                Some(password) if !password.is_empty() => {
                    if save(db, &origin, username.trim(), &password) {
                        imported += 1;
                    } else {
                        skipped += 1;
                    }
                }
                _ => skipped += 1,
            }
        }
        Some((imported, skipped))
    })();
    let _ = std::fs::remove_file(&tmp);
    result.unwrap_or((0, 0))
}

/// Liczy hasła w profilu (bez odszyfrowywania) — do podglądu w UI.
fn count_profile_logins(profile_dir: &Path) -> usize {
    let login_data = profile_dir.join("Login Data");
    if !login_data.exists() {
        return 0;
    }
    let tmp = std::env::temp_dir().join(format!(
        "gitsurf-count-{}-LoginData",
        profile_dir.file_name().unwrap_or_default().to_string_lossy()
    ));
    if std::fs::copy(&login_data, &tmp).is_err() {
        return 0;
    }
    let count = rusqlite::Connection::open_with_flags(
        &tmp,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .ok()
    .and_then(|conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM logins
             WHERE password_value IS NOT NULL
               AND password_value != ''
               AND COALESCE(blacklisted_by_user, 0) = 0",
            [],
            |r| r.get::<_, i64>(0),
        )
        .ok()
    })
    .unwrap_or(0) as usize;
    let _ = std::fs::remove_file(&tmp);
    count
}

/// Lista wykrytych przeglądarek z liczbą zapisanych haseł (do wyboru w UI).
pub fn list_browsers() -> Vec<BrowserInfo> {
    detect_browsers()
        .into_iter()
        .map(|b| {
            let count = std::fs::read_dir(&b.user_data)
                .map(|entries| {
                    entries
                        .flatten()
                        .filter(|e| e.path().is_dir() && e.path().join("Login Data").exists())
                        .map(|e| count_profile_logins(&e.path()))
                        .sum()
                })
                .unwrap_or(0);
            BrowserInfo {
                name: b.name.to_string(),
                count,
            }
        })
        .collect()
}

/// Importuje hasła z jednej przeglądarki (po nazwie z `detect_browsers`).
pub fn import_browser(db: &Db, name: &str) -> Option<BrowserImportResult> {
    let browser = detect_browsers().into_iter().find(|b| b.name == name)?;
    Some(import_one(db, &browser))
}

fn import_one(db: &Db, browser: &ChromiumBrowser) -> BrowserImportResult {
    let name = browser.name.to_string();
    let key = match load_aes_key(&browser.user_data) {
        Some(k) => k,
        None => {
            return BrowserImportResult {
                name,
                imported: 0,
                skipped: 0,
                error: Some("brak klucza (Local State)".to_string()),
            };
        }
    };
    // Profile: Default, Profile 1, Profile 2, ... — każdy z Login Data.
    let mut imported = 0usize;
    let mut skipped = 0usize;
    if let Ok(entries) = std::fs::read_dir(&browser.user_data) {
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.is_dir() || !dir.join("Login Data").exists() {
                continue;
            }
            let (i, s) = import_profile(db, &dir, &key);
            imported += i;
            skipped += s;
        }
    }
    BrowserImportResult {
        name,
        imported,
        skipped,
        error: None,
    }
}

/// Importuje hasła ze wszystkich wykrytych przeglądarek Chromium.
/// Zwraca wyniki per przeglądarka (także te bez znalezionych haseł).
pub fn import_from_browsers(db: &Db) -> Vec<BrowserImportResult> {
    detect_browsers()
        .iter()
        .map(|b| import_one(db, b))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_origin_variants() {
        assert_eq!(
            normalize_origin("https://github.com/login?next=1"),
            "https://github.com"
        );
        assert_eq!(normalize_origin("example.com/path"), "https://example.com");
        assert_eq!(
            normalize_origin("http://localhost:8080/app"),
            "http://localhost:8080"
        );
        assert_eq!(normalize_origin(""), "");
        assert_eq!(normalize_origin("   "), "");
    }

    #[test]
    fn v20_is_skipped() {
        let key = [0u8; 32];
        assert!(decrypt_chromium_password(b"v20xxxx", &key).is_none());
        assert!(decrypt_chromium_password(b"v1", &key).is_none());
        assert!(decrypt_chromium_password(b"", &key).is_none());
    }
}
