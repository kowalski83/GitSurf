use crate::database::Db;

pub fn add(db: &Db, url: &str, title: &str, favicon: &str) {
    db.history_add(url, title, favicon);
}

pub fn recent(db: &Db, limit: usize) -> Vec<crate::database::HistoryItem> {
    db.history_recent(limit)
}

pub fn clear(db: &Db) {
    db.history_clear();
}
