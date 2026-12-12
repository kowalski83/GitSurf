use crate::database::Db;

pub mod browser_import;

/// Menedżer haseł GitSurf: wykrywanie formularzy logowania, DPAPI, autouzupełnianie.

// ---------- DPAPI (Windows CryptProtectData) ----------

#[cfg(windows)]
pub(crate) mod dpapi {
    use std::ffi::c_void;

    const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;

    #[repr(C)]
    struct DataBlob {
        cb_data: u32,
        pb_data: *mut u8,
    }

    #[link(name = "crypt32")]
    extern "system" {
        fn CryptProtectData(
            p_data_in: *const DataBlob,
            sz_data_descr: *const u16,
            p_optional_entropy: *const DataBlob,
            pv_reserved: *mut c_void,
            p_prompt_struct: *mut c_void,
            dw_flags: u32,
            p_data_out: *mut DataBlob,
        ) -> i32;
        fn CryptUnprotectData(
            p_data_in: *const DataBlob,
            ppsz_data_descr: *mut *mut u16,
            p_optional_entropy: *const DataBlob,
            pv_reserved: *mut c_void,
            p_prompt_struct: *mut c_void,
            dw_flags: u32,
            p_data_out: *mut DataBlob,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(h_mem: *mut c_void) -> *mut c_void;
    }

    pub fn protect(data: &[u8]) -> Option<Vec<u8>> {
        unsafe {
            let mut input = DataBlob {
                cb_data: data.len() as u32,
                pb_data: data.as_ptr() as *mut u8,
            };
            let mut output = DataBlob {
                cb_data: 0,
                pb_data: std::ptr::null_mut(),
            };
            let ok = CryptProtectData(
                &mut input,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            );
            if ok == 0 || output.pb_data.is_null() {
                return None;
            }
            let result = std::slice::from_raw_parts(output.pb_data, output.cb_data as usize).to_vec();
            LocalFree(output.pb_data as *mut c_void);
            Some(result)
        }
    }

    pub fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
        unsafe {
            let mut input = DataBlob {
                cb_data: data.len() as u32,
                pb_data: data.as_ptr() as *mut u8,
            };
            let mut output = DataBlob {
                cb_data: 0,
                pb_data: std::ptr::null_mut(),
            };
            let ok = CryptUnprotectData(
                &mut input,
                std::ptr::null_mut(),
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            );
            if ok == 0 || output.pb_data.is_null() {
                return None;
            }
            let result = std::slice::from_raw_parts(output.pb_data, output.cb_data as usize).to_vec();
            LocalFree(output.pb_data as *mut c_void);
            Some(result)
        }
    }
}

// ---------- Hex (bez dodatkowych zależności) ----------

pub fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

pub fn from_hex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

/// Szyfruje hasło: DPAPI → hex. Zwraca None poza Windows / przy błędzie DPAPI.
pub fn encrypt(password: &str) -> Option<String> {
    #[cfg(windows)]
    {
        dpapi::protect(password.as_bytes()).map(|b| to_hex(&b))
    }
    #[cfg(not(windows))]
    {
        let _ = password;
        None
    }
}

/// Odszyfrowuje blob z bazy. Zwraca None przy błędzie.
pub fn decrypt(blob_hex: &str) -> Option<String> {
    #[cfg(windows)]
    {
        let bytes = from_hex(blob_hex)?;
        dpapi::unprotect(&bytes).and_then(|b| String::from_utf8(b).ok())
    }
    #[cfg(not(windows))]
    {
        let _ = blob_hex;
        None
    }
}

// ---------- Dopasowanie domeny ----------

/// Zwraca kandydatów originów do sprawdzenia: dokładny origin, potem
/// kolejne domeny nadrzędne (accounts.google.com → google.com).
pub fn origin_candidates(origin: &str) -> Vec<String> {
    let mut out = vec![origin.to_string()];
    if let Ok(u) = url::Url::parse(origin) {
        if let Some(host) = u.host_str() {
            let parts: Vec<&str> = host.split('.').collect();
            for i in 1..parts.len().saturating_sub(1) {
                let parent = parts[i..].join(".");
                let port = u.port().map(|p| format!(":{p}")).unwrap_or_default();
                out.push(format!("{}://{}{}", u.scheme(), parent, port));
            }
        }
    }
    out
}

/// Wszystkie logowania dla originu (z fallbackiem na domeny nadrzędne)
/// → (username, plaintext_password). Biera wpisy z pierwszego originu,
/// który ma jakiekolwiek zapisane dane.
pub fn all_for_origin(db: &Db, origin: &str) -> Vec<(String, String)> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for cand in origin_candidates(origin) {
        for (_id, username, blob, _created) in db.credential_find_origin(&cand) {
            if !seen.insert(username.clone()) {
                continue;
            }
            if let Some(pw) = decrypt(&blob) {
                out.push((username, pw));
            }
        }
        if !out.is_empty() {
            break;
        }
    }
    out
}

/// Zapisuje hasło (szyfrowane DPAPI). Zwraca false przy błędzie szyfrowania.
pub fn save(db: &Db, origin: &str, username: &str, password: &str) -> bool {
    match encrypt(password) {
        Some(blob) => {
            db.credential_upsert(origin, username, &blob);
            true
        }
        None => false,
    }
}

/// Normalizuje „origin” z pliku importu: pełny URL → scheme://host[:port],
/// sama domena → https://domena. Zwraca pusty string przy niepowodzeniu.
pub fn normalize_origin(raw: &str) -> String {
    let raw = raw.trim();
    if raw.is_empty() {
        return String::new();
    }
    let with_scheme = if raw.contains("://") {
        raw.to_string()
    } else {
        format!("https://{raw}")
    };
    match url::Url::parse(&with_scheme) {
        Ok(u) => {
            let host = match u.host_str() {
                Some(h) => h,
                None => return String::new(),
            };
            let port = u.port().map(|p| format!(":{p}")).unwrap_or_default();
            format!("{}://{}{}", u.scheme(), host, port)
        }
        Err(_) => String::new(),
    }
}

fn json_str<'a>(item: &'a serde_json::Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .find_map(|k| item.get(*k).and_then(|v| v.as_str()))
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/// Prosty parser CSV z obsługą pól w cudzysłowach i separatorami , lub ;.
fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let sep = if text.lines().next().unwrap_or("").contains(';') {
        ';'
    } else {
        ','
    };
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
        } else if c == '"' {
            in_quotes = true;
        } else if c == sep {
            row.push(field.trim().to_string());
            field.clear();
        } else if c == '\n' || c == '\r' {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(field.trim().to_string());
            field.clear();
            if row.iter().any(|f| !f.is_empty()) {
                rows.push(std::mem::take(&mut row));
            } else {
                row.clear();
            }
        } else {
            field.push(c);
        }
    }
    if !field.trim().is_empty() || !row.is_empty() {
        row.push(field.trim().to_string());
        if row.iter().any(|f| !f.is_empty()) {
            rows.push(row);
        }
    }
    rows
}

/// Mapuje kolumny CSV po nagłówku (np. Chrome: name,url,username,password,note).
/// Zwraca (idx_origin, idx_user, idx_pass) albo None.
fn csv_header_map(header: &[String]) -> Option<(usize, usize, usize)> {
    let lower: Vec<String> = header.iter().map(|h| h.to_lowercase()).collect();
    let find = |names: &[&str]| {
        lower.iter().position(|h| names.iter().any(|n| h == n || h.contains(n)))
    };
    let o = find(&["url", "origin", "site", "website", "adres", "strona", "link"])?;
    let u = find(&["username", "login", "user", "email", "użytkownik", "konto"])?;
    let p = find(&["password", "pass", "pwd", "hasło", "haslo"])?;
    if o == u || o == p || u == p {
        return None;
    }
    Some((o, u, p))
}

/// Heurystyka dla CSV bez nagłówka: origin = pole z „://” lub http,
/// hasło = ostatnie niepuste pole, login = pole przed hasłem.
fn csv_guess_map(fields: &[String]) -> Option<(usize, usize, usize)> {
    let non_empty: Vec<usize> = (0..fields.len()).filter(|&i| !fields[i].is_empty()).collect();
    if non_empty.len() < 3 {
        return None;
    }
    let o = non_empty
        .iter()
        .copied()
        .find(|&i| fields[i].contains("://") || fields[i].starts_with("http"))
        .unwrap_or(non_empty[0]);
    let p = *non_empty.last()?;
    if p == o {
        return None;
    }
    // Login: niepuste pole tuż przed hasłem (pomijając origin).
    let u = non_empty
        .iter()
        .copied()
        .rev()
        .find(|&i| i != p && i != o)
        .unwrap_or_else(|| {
            // Chrome: name,url,user,pass — user jest zaraz po url.
            non_empty
                .iter()
                .copied()
                .find(|&i| i > o && i != p)
                .unwrap_or(o)
        });
    if u == o || u == p {
        return None;
    }
    Some((o, u, p))
}

fn looks_like_header(fields: &[String]) -> bool {
    // Nagłówek to same nazwy kolumn — bez URL-i i bez długich pól.
    if fields.iter().any(|f| f.contains("://") || f.len() > 24) {
        return false;
    }
    let joined = fields.join(" ").to_lowercase();
    (joined.contains("url") || joined.contains("origin") || joined.contains("site"))
        && (joined.contains("user")
            || joined.contains("login")
            || joined.contains("email")
            || joined.contains("hasło")
            || joined.contains("haslo")
            || joined.contains("password")
            || joined.contains("pass"))
}

/// Import haseł z pliku: JSON (format eksportu GitSurf — tablica
/// obiektów {origin, username, password}; akceptowane też aliasy
/// url/login/pass) lub CSV z auto-detekcją kolumn
/// (format Chrome: name,url,username,password,note;
///  format GitSurf: origin,login,hasło).
/// Zwraca (zaimportowane, pominięte).
pub fn import(db: &Db, text: &str) -> (usize, usize) {
    let mut imported = 0usize;
    let mut skipped = 0usize;
    let trimmed = text.trim();
    if trimmed.starts_with('[') {
        if let Ok(arr) = serde_json::from_str::<Vec<serde_json::Value>>(trimmed) {
            for item in &arr {
                let origin_raw = json_str(item, &["origin", "url", "site", "website"])
                    .unwrap_or("");
                let username = json_str(item, &["username", "login", "user", "email"])
                    .unwrap_or("");
                let password = json_str(item, &["password", "pass", "pwd", "hasło", "haslo"])
                    .unwrap_or("");
                let origin = normalize_origin(origin_raw);
                if origin.is_empty() || username.is_empty() || password.is_empty() {
                    skipped += 1;
                    continue;
                }
                if save(db, &origin, username, password) {
                    imported += 1;
                } else {
                    skipped += 1;
                }
            }
            return (imported, skipped);
        }
    }
    let rows = parse_csv(trimmed);
    if rows.is_empty() {
        return (0, 0);
    }
    // Nagłówek? (pierwszy wiersz z nazwami kolumn)
    let header_map = if looks_like_header(&rows[0]) {
        csv_header_map(&rows[0])
    } else {
        None
    };
    let start = if header_map.is_some() { 1 } else { 0 };
    for fields in rows.iter().skip(start) {
        let (o, u, p) = match header_map {
            Some(m) => m,
            None => match csv_guess_map(fields) {
                Some(m) => m,
                None => {
                    skipped += 1;
                    continue;
                }
            },
        };
        let get = |i: usize| fields.get(i).map(|s| s.as_str()).unwrap_or("");
        let origin = normalize_origin(get(o));
        let username = get(u).trim();
        let password = get(p).trim();
        if origin.is_empty() || username.is_empty() || password.is_empty() {
            skipped += 1;
            continue;
        }
        if save(db, &origin, username, password) {
            imported += 1;
        } else {
            skipped += 1;
        }
    }
    (imported, skipped)
}

// ---------- JavaScript ----------

/// Skrypt wstrzykiwany do każdej strony: wykrywa formularze logowania,
/// prosi Rust o zapis/autouzupełnienie. Hasła nie są logowane.
pub const DETECT_JS: &str = r#"
(() => {
  if (window.__gitsurfPw) return;
  window.__gitsurfPw = true;

  function post(obj) {
    try { window.ipc.postMessage(JSON.stringify(obj)); } catch (e) {}
  }

  function isVisible(el) {
    if (!el) return false;
    const r = el.getBoundingClientRect();
    return r.width > 0 && r.height > 0;
  }

  function findLogin() {
    const pw = Array.from(document.querySelectorAll('input[type=password]'))
      .find(isVisible);
    if (!pw) return null;
    const form = pw.form || pw.closest('form');
    const scope = form || document;
    let user = scope.querySelector(
      'input[type=email],input[autocomplete=username],input[autocomplete=email],' +
      'input[name*=user i],input[name*=login i],input[name*=mail i],input[name*=account i],input[id*=user i],input[id*=login i]'
    );
    if (!user || user === pw || user.type === 'password' || user.type === 'hidden') {
      user = null;
      const inputs = scope.querySelectorAll('input');
      for (const i of inputs) {
        if (i === pw) break;
        const t = (i.type || 'text').toLowerCase();
        if (['hidden','submit','button','checkbox','radio','password','file','image','reset'].includes(t)) continue;
        if (!isVisible(i)) continue;
        user = i;
        break;
      }
    }
    return { user, pw, form };
  }

  let lastSig = '';
  let lastSent = 0;
  function maybeReport() {
    const f = findLogin();
    if (!f || !f.user) return;
    const u = f.user.value || '';
    const p = f.pw.value || '';
    if (!u || !p) return;
    const sig = location.origin + '|' + u;
    const now = Date.now();
    if (sig === lastSig && now - lastSent < 30000) return;
    lastSig = sig; lastSent = now;
    post({ action: 'credential_detected', origin: location.origin, username: u, password: p });
  }

  document.addEventListener('submit', e => {
    setTimeout(maybeReport, 50);
  }, true);

  document.addEventListener('change', e => {
    if (e.target && e.target.type === 'password') setTimeout(maybeReport, 300);
  }, true);

  // Jednorazowe żądanie autouzupełnienia przy każdym załadowaniu strony.
  post({ action: 'credential_lookup', origin: location.origin });

  // Funkcja wołana z Rust przez evaluate_script — wypełnia formularz.
  window.__gitsurfAutofill = function (username, password) {
    const f = findLogin();
    if (!f) return;
    function setVal(el, v) {
      if (!el) return;
      el.value = v;
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    }
    setVal(f.user, username);
    setVal(f.pw, password);
  };

  // --- Lista zapisanych logowań: dropdown pod polem (jak w Chrome) ---
  let savedCreds = [];
  window.__gitsurfSetCredentials = function (list) { savedCreds = list || []; };

  function escHtml(s) {
    return String(s ?? '').replace(/[&<>"']/g, c => ({
      '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'
    }[c]));
  }

  function fillCred(c) {
    const f = findLogin();
    if (!f) return;
    function setVal(el, v) {
      if (!el) return;
      el.value = v;
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    }
    setVal(f.user, c.username);
    setVal(f.pw, c.password);
  }

  let pwDD = null;
  function getDD() {
    if (pwDD) return pwDD;
    pwDD = document.createElement('div');
    pwDD.style.cssText = 'position:fixed;z-index:2147483647;display:none;min-width:230px;max-width:340px;' +
      'background:#1b1f2e;border:1px solid #ffffff22;border-radius:10px;box-shadow:0 12px 32px #000a;' +
      'padding:6px;font-family:system-ui,-apple-system,sans-serif';
    document.documentElement.appendChild(pwDD);
    return pwDD;
  }
  function hideDD() { if (pwDD) pwDD.style.display = 'none'; }

  function showDD(anchor) {
    if (!savedCreds.length) return;
    const f = findLogin();
    if (!f) return;
    const el = anchor || f.user || f.pw;
    if (!el || !isVisible(el)) return;
    const r = el.getBoundingClientRect();
    const box = getDD();
    box.innerHTML = '';
    savedCreds.forEach(c => {
      const item = document.createElement('div');
      item.style.cssText = 'padding:8px 10px;border-radius:7px;cursor:pointer;color:#e8eaf2;font-size:13px;' +
        'display:flex;justify-content:space-between;align-items:center;gap:12px';
      item.innerHTML = '<span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap">' +
        escHtml(c.username) + '</span>' +
        '<span style="color:#8b93a7;font-size:11px;letter-spacing:2px">••••</span>';
      item.onmouseenter = () => { item.style.background = '#ffffff14'; };
      item.onmouseleave = () => { item.style.background = ''; };
      item.onmousedown = e => {
        e.preventDefault(); e.stopPropagation();
        fillCred(c);
        hideDD();
      };
      box.appendChild(item);
    });
    box.style.display = 'block';
    const bw = Math.max(230, Math.min(340, r.width));
    box.style.width = bw + 'px';
    box.style.left = Math.max(8, Math.min(r.left, window.innerWidth - bw - 8)) + 'px';
    // position:fixed → współrzędne względem viewport (bez scrollY).
    const below = r.bottom + 4;
    const top = (below + box.offsetHeight > window.innerHeight)
      ? r.top - box.offsetHeight - 4
      : below;
    box.style.top = Math.max(8, top) + 'px';
  }

  function looksLikeLoginField(el) {
    if (!el || el.tagName !== 'INPUT') return false;
    const type = (el.type || 'text').toLowerCase();
    if (type === 'password') return true;
    if (el.autocomplete === 'username' || el.autocomplete === 'email') return true;
    const hay = ((el.name || '') + ' ' + (el.id || '') + ' ' + (el.placeholder || '')).toLowerCase();
    return /user|login|mail|account|e-mail/.test(hay);
  }

  document.addEventListener('focusin', e => {
    if (looksLikeLoginField(e.target)) setTimeout(() => showDD(e.target), 0);
  }, true);
  document.addEventListener('focusout', () => setTimeout(hideDD, 160), true);
  document.addEventListener('keydown', e => { if (e.key === 'Escape') hideDD(); }, true);
  window.addEventListener('scroll', hideDD, true);
  window.addEventListener('resize', hideDD);
})();
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        let data = b"test haslo \x00\xff";
        let hex = to_hex(data);
        assert_eq!(from_hex(&hex).unwrap(), data);
        assert!(from_hex("abc").is_none());
        assert!(from_hex("zz").is_none());
    }

    #[test]
    fn origin_candidates_strips_subdomains() {
        let c = origin_candidates("https://accounts.google.com");
        assert_eq!(c[0], "https://accounts.google.com");
        assert!(c.contains(&"https://google.com".to_string()));
        let c2 = origin_candidates("https://example.com:8443");
        assert!(c2.contains(&"https://example.com:8443".to_string()));
    }

    #[cfg(windows)]
    #[test]
    fn dpapi_roundtrip() {
        let blob = dpapi::protect(b"sekretne haslo").expect("DPAPI protect");
        assert_ne!(blob, b"sekretne haslo");
        let plain = dpapi::unprotect(&blob).expect("DPAPI unprotect");
        assert_eq!(plain, b"sekretne haslo");
    }

    #[cfg(windows)]
    #[test]
    fn encrypt_decrypt_roundtrip() {
        let blob = encrypt("moje-haslo-123").expect("encrypt");
        assert!(!blob.contains("moje-haslo-123"));
        assert_eq!(decrypt(&blob).as_deref(), Some("moje-haslo-123"));
    }

    #[cfg(windows)]
    #[test]
    fn import_chrome_csv_with_header() {
        let db = Db::open_in_memory();
        let csv = "name,url,username,password,note\n\
                   GitHub,https://github.com/login,octo,sekret123,\n\
                   Google,https://accounts.google.com/,ja@poczta.pl,haslo456,\n";
        let (n, skip) = import(&db, csv);
        assert_eq!((n, skip), (2, 0));
        let creds = db.credential_all_meta();
        assert_eq!(creds.len(), 2);
        assert!(creds.iter().any(|c| c.origin == "https://github.com" && c.username == "octo"));
        assert!(creds.iter().any(|c| c.origin == "https://accounts.google.com" && c.username == "ja@poczta.pl"));
    }

    #[cfg(windows)]
    #[test]
    fn import_gitsurf_csv_no_header() {
        let db = Db::open_in_memory();
        let csv = "https://a.pl,jan,haslo1\nhttps://b.pl,ola,haslo2\n";
        let (n, skip) = import(&db, csv);
        assert_eq!((n, skip), (2, 0));
        let creds = db.credential_all_meta();
        assert_eq!(creds.len(), 2);
    }

    #[cfg(windows)]
    #[test]
    fn import_json_aliases() {
        let db = Db::open_in_memory();
        let json = r#"[
            {"url":"https://x.pl/login","login":"u1","pass":"p1"},
            {"origin":"https://y.pl","username":"u2","password":"p2"},
            {"site":"z.pl","email":"u3@x.pl","pwd":"p3"}
        ]"#;
        let (n, skip) = import(&db, json);
        assert_eq!((n, skip), (3, 0));
        let creds = db.credential_all_meta();
        assert!(creds.iter().any(|c| c.origin == "https://x.pl" && c.username == "u1"));
        assert!(creds.iter().any(|c| c.origin == "https://y.pl" && c.username == "u2"));
        assert!(creds.iter().any(|c| c.origin == "https://z.pl" && c.username == "u3@x.pl"));
    }

    #[cfg(windows)]
    #[test]
    fn import_csv_quoted_fields() {
        let db = Db::open_in_memory();
        let csv = "name,url,username,password\n\
                   \"Moje, konto\",https://q.pl,\"u,ser\",\"pa\"\"ss\"\n";
        let (n, skip) = import(&db, csv);
        assert_eq!((n, skip), (1, 0));
        let creds = db.credential_all_meta();
        assert_eq!(creds.len(), 1);
        assert_eq!(creds[0].username, "u,ser");
        // Hasło z cudzysłowem — sprawdź przez odszyfrowanie.
        let blob = db.credential_all_with_blob()[0].3.clone();
        assert_eq!(decrypt(&blob).as_deref(), Some("pa\"ss"));
    }
}
