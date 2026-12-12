use crate::database::Db;

/// Zapisywanie i odczyt sesji przeglądania (karty) ze SQLite.

#[derive(Clone)]
pub struct SessionTab {
    pub url: String,
    pub title: String,
    pub pinned: bool,
}

/// Zapisuje sesję. Pomija wewnętrzne strony GitSurf (gitsurf://…).
pub fn save(db: &Db, tabs: &[SessionTab], active_pos: usize) {
    let filtered: Vec<(String, String, bool)> = tabs
        .iter()
        .filter(|t| !t.url.starts_with("gitsurf://"))
        .map(|t| (t.url.clone(), t.title.clone(), t.pinned))
        .collect();
    if filtered.is_empty() {
        return;
    }
    let active = active_pos.min(filtered.len().saturating_sub(1)) as i64;
    db.session_save(active, &filtered);
}

/// Ładuje sesję: (pozycja aktywnej karty, karty).
pub fn load(db: &Db) -> Option<(usize, Vec<SessionTab>)> {
    let (active, tabs) = db.session_load()?;
    let tabs: Vec<SessionTab> = tabs
        .into_iter()
        .filter(|(url, _, _)| !url.starts_with("gitsurf://"))
        .map(|(url, title, pinned)| SessionTab { url, title, pinned })
        .collect();
    if tabs.is_empty() {
        return None;
    }
    Some((active.max(0) as usize, tabs))
}
