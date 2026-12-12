use crate::database::{Bookmark, Db};

pub fn add_with_folder(db: &Db, url: &str, title: &str, folder: &str, favicon: &str) -> bool {
    db.bookmark_add(url, title, folder, favicon)
}

pub fn update(db: &Db, id: i64, title: &str, folder: &str) {
    db.bookmark_update(id, title, folder);
}

pub fn remove(db: &Db, id: i64) {
    db.bookmark_remove(id);
}

pub fn move_by(db: &Db, id: i64, dir: i64) {
    db.bookmark_move(id, dir);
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
                if url.starts_with("http") && db.bookmark_add(url, title, "import", "") {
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
                    if url.starts_with("http") && db.bookmark_add(url, &title, "import", "") {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

/// Eksport do formatu Netscape Bookmark File (HTML) — standard importu
/// w większości przeglądarek.
pub fn export_html(db: &Db) -> String {
    let marks = db.bookmarks_all();
    let mut out = String::from(
        "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n\
         <!-- This is an automatically generated file.\n     \
         It will be read and overwritten.\n     \
         DO NOT EDIT! -->\n\
         <META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n\
         <TITLE>Zakładki GitSurf</TITLE>\n\
         <H1>Zakładki GitSurf</H1>\n\
         <DL><p>\n",
    );
    let mut last_folder = String::new();
    for b in &marks {
        let folder = if b.folder.is_empty() { "Bez folderu" } else { b.folder.as_str() };
        if folder != last_folder {
            if !last_folder.is_empty() {
                out.push_str("</DL><p>\n");
            }
            out.push_str(&format!("<DT><H3>{}</H3>\n<DL><p>\n", escape_html(folder)));
            last_folder = folder.to_string();
        }
        let title = if b.title.is_empty() { b.url.as_str() } else { b.title.as_str() };
        out.push_str(&format!(
            "<DT><A HREF=\"{}\">{}</A>\n",
            escape_html(&b.url),
            escape_html(title)
        ));
    }
    out.push_str("</DL><p>\n</DL><p>\n");
    out
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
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
