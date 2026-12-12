use crate::database::{Bookmark, Db};

pub fn add_with_folder(db: &Db, url: &str, title: &str, folder: &str) -> bool {
    db.bookmark_add(url, title, folder)
}

pub fn update(db: &Db, id: i64, title: &str, folder: &str) {
    db.bookmark_update(id, title, folder);
}

pub fn remove(db: &Db, id: i64) {
    db.bookmark_remove(id);
}

pub fn all(db: &Db) -> Vec<Bookmark> {
    db.bookmarks_all()
}

/// Importuje zakładki z formatu Netscape (HTML) lub JSON [{url,title}].
pub fn import(db: &Db, text: &str) -> usize {
    let mut count = 0;
    if text.trim_start().starts_with('[') {
        if let Ok(items) = serde_json::from_str::<Vec<serde_json::Value>>(text) {
            for it in items {
                let url = it.get("url").and_then(|v| v.as_str()).unwrap_or("");
                let title = it.get("title").and_then(|v| v.as_str()).unwrap_or("");
                if url.starts_with("http") && db.bookmark_add(url, title, "import") {
                    count += 1;
                }
            }
        }
    } else {
        for line in text.lines() {
            if let Some(start) = line.find("HREF=\"") {
                let rest = &line[start + 6..];
                if let Some(end) = rest.find('"') {
                    let url = &rest[..end];
                    let title = extract_title(line);
                    if url.starts_with("http") && db.bookmark_add(url, &title, "import") {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn extract_title(line: &str) -> String {
    if let Some(gt) = line.rfind('>') {
        let after = &line[gt + 1..];
        if let Some(lt) = after.find("</A>") {
            return after[..lt].to_string();
        }
    }
    String::new()
}
