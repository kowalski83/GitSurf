# GitSurf Browser — Rust + WebView2 GUI

Natywna przeglądarka internetowa na Windows. Silnikiem stron jest Microsoft Edge WebView2 (przez `wry`), interfejs to lokalne HTML/CSS/JS w dwóch dodatkowych WebView2 (pasek narzędzi + panel boczny). Logika w Rust, dane w SQLite.

## Wymagania Windows
- Windows 10/11
- Microsoft Edge WebView2 Runtime (standard w Windows 11)
- Rust stable + Visual Studio Build Tools (MSVC, workload C++)

## Uruchomienie
```powershell
cargo run
# lub gotowy build:
target\release\gitsurf.exe
# z adresem startowym:
gitsurf.exe --url https://przyklad.pl
```

## Budowanie
```powershell
cargo build --release
```
Wynik: `target\release\gitsurf.exe`.

## Instalator MSI/EXE
Gotowy skrypt Inno Setup 6: `installer.iss` (sprawdza WebView2 Runtime, skróty, deinstalator).

```powershell
# 1. zbuduj aplikację
cargo build --release
# 2. skompiluj instalator (wymaga Inno Setup 6)
iscc installer.iss
# wynik: installer\GitSurf-Setup-0.2.0.exe
```

Alternatywnie WiX Toolset (`candle`/`light`) dla MSI.

## Co jest zaimplementowane
- **Karty** — wiele WebView2, dodawanie/zamykanie/przełączanie/przypinanie, zmiana kolejności (przeciągnij), tytuły, favikony, wskaźnik ładowania, Ctrl+T/W/L/R/N, **Ctrl+Shift+T** (przywróć), **Ctrl+Tab / Ctrl+Shift+Tab** (następna/poprzednia).
- **Nawigacja** — wstecz/dalej/odśwież, strona główna (konfigurowalna), wskaźnik HTTPS, kopiowanie adresu, wyszukiwarki Google/Bing/DuckDuckGo.
- **Nowe okno** — osobny proces `gitsurf.exe`.
- **Download Manager** — własny downloader (reqwest+tokio): nazwa, rozmiar, typ, pasek postępu, prędkość, pauza/wznowienie (HTTP Range), anulowanie, ponawianie, wybór folderu, otwieranie pliku/folderu. Pliki lądują w `%USERPROFILE%\Downloads\GitSurf`.
- **Video Detector** — skanowanie DOM i `performance` resources: MP4, WebM, HLS (.m3u8), DASH (.mpd); jakość HLS/DASH pobierana z playlist; przycisk pobierania dla plików bezpośrednich.
- **Historia i zakładki** — SQLite (`%APPDATA%\GitSurf\gitsurf.db`), wyszukiwanie i usuwanie wpisów historii, import (Netscape HTML / JSON) i eksport zakładek.
- **Ustawienia** — motyw, wyszukiwarka, strona główna, kolor akcentu, folder pobierania, uruchamianie z systemem (rejestr Run), czyszczenie historii przy zamknięciu.
- **GitSurf Shield** — blokada popupów (licznik zablokowanych), filtry kosmetyczne EasyList/EasyPrivacy z cache i ręczną aktualizacją, **własne reguły CSS** zapisywane w SQLite.

## Ograniczenia (uczciwie)
- **Blokada żądań sieciowych** (EasyList rules) wymaga WebView2 `WebResourceRequested`, którego `wry 0.53` nie eksponuje — Shield blokuje popupy i ukrywa elementy, ale nie filtruje requestów.
- **Rozszerzenia Chrome/Edge** — WebView2 ich nie obsługuje.
- **Pobieranie HLS/DASH** — wymaga ffmpeg; przycisk jest celowo wyłączony dla strumieni.
- **Pauza pobierania** — serwer musi obsługiwać HTTP Range; w przeciwnym razie wznowienie zaczyna od nowa.

## Struktura
```
src/
  main.rs            — event loop, okno, routing UiEvent
  browser/mod.rs     — stan współdzielony, IPC, push_state
  browser/tabs/      — karty WebView2
  downloads/         — menedżer pobierania (tokio/reqwest)
  video_detector/    — skrypt skanujący + jakość HLS/DASH
  adblock/           — GitSurf Shield
  history/ bookmarks/ settings/ database/
assets/
  index.html  panel.html  css/app.css  js/chrome.js  js/panel.js  logo.svg
```
