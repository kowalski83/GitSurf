#[cfg(debug_assertions)]
use std::io::Write;

/// Log debugowy do `%APPDATA%\GitSurf\ipc.log` — tylko w buildach debug.
/// W release kompiluje się do no-op, więc nie ma narzutu I/O w gorących
/// ścieżkach (np. push_state wołane przy każdym zdarzeniu UI).
pub fn ipc_log(msg: &str) {
    #[cfg(debug_assertions)]
    {
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(crate::database::data_dir().join("ipc.log"))
        {
            let _ = writeln!(f, "{msg}");
        }
    }
    #[cfg(not(debug_assertions))]
    let _ = msg;
}
