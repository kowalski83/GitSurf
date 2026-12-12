//! Profile przeglądarki: osobne katalogi danych (baza SQLite + profil
//! WebView2) dla każdego profilu. Profil 0 = „Domyślny” używa
//! istniejącego katalogu danych (zgodność wsteczna).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::database::{data_dir, webview_data_dir};

#[derive(Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: u32,
    pub name: String,
}

fn registry_path() -> PathBuf {
    data_dir().join("profiles.json")
}

/// Wszystkie profile — zawsze zaczyna się od Domyślnego (id=0).
pub fn list() -> Vec<Profile> {
    let mut v = vec![Profile {
        id: 0,
        name: "Domyślny".to_string(),
    }];
    if let Ok(text) = std::fs::read_to_string(registry_path()) {
        if let Ok(mut extra) = serde_json::from_str::<Vec<Profile>>(&text) {
            v.append(&mut extra);
        }
    }
    v
}

fn save(extra: &[Profile]) {
    let _ = std::fs::create_dir_all(data_dir());
    if let Ok(s) = serde_json::to_string_pretty(extra) {
        let _ = std::fs::write(registry_path(), s);
    }
}

/// Tworzy nowy profil, zwraca jego id.
pub fn create(name: &str) -> u32 {
    let name = if name.trim().is_empty() {
        "Profil".to_string()
    } else {
        name.trim().to_string()
    };
    let mut extra: Vec<Profile> = list().into_iter().filter(|p| p.id != 0).collect();
    let id = extra.iter().map(|p| p.id).max().unwrap_or(0) + 1;
    extra.push(Profile { id, name });
    save(&extra);
    id
}

/// Usuwa profil (id>0) i jego katalog danych. Zwraca false dla Domyślnego.
pub fn remove(id: u32) -> bool {
    if id == 0 {
        return false;
    }
    let mut extra: Vec<Profile> = list().into_iter().filter(|p| p.id != 0).collect();
    let before = extra.len();
    extra.retain(|p| p.id != id);
    if extra.len() == before {
        return false;
    }
    save(&extra);
    let _ = std::fs::remove_dir_all(data_dir_for(id));
    true
}

pub fn name_of(id: u32) -> String {
    list()
        .into_iter()
        .find(|p| p.id == id)
        .map(|p| p.name)
        .unwrap_or_else(|| "Domyślny".to_string())
}

/// Katalog danych profilu (wewnątrz leży gitsurf.db).
pub fn data_dir_for(id: u32) -> PathBuf {
    if id == 0 {
        data_dir()
    } else {
        data_dir().join("profiles").join(format!("p{id}"))
    }
}

/// Katalog User Data Folder WebView2 profilu (cookies, localStorage).
pub fn webview_dir_for(id: u32) -> PathBuf {
    if id == 0 {
        webview_data_dir()
    } else {
        data_dir_for(id).join("EBWebView")
    }
}
