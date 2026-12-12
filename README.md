# GitSurf Browser — Rust + WebView2 GUI

Natywna przeglądarka internetowa na Windows. Silnikiem stron jest Microsoft Edge WebView2 (przez `wry`), interfejs to lokalne HTML/CSS/JS w kilku WebView2 (pasek narzędzi + panel boczny + menu). Logika w Rust, dane w SQLite.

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
cargo test
```
Wynik: `target\release\gitsurf.exe`.

## Instalator EXE
Gotowy skrypt Inno Setup 6: `installer.iss` (sprawdza WebView2 Runtime, skróty na pulpicie i w menu Start, deinstalator).

```powershell
# 1. zbuduj aplikację
cargo build --release
# 2. skompiluj instalator (wymaga Inno Setup 6)
iscc installer.iss
# wynik: installer\GitSurf-Setup-0.3.0.exe
```

## Co jest zaimplementowane
- **Karty** — wiele WebView2, dodawanie/zamykanie/przełączanie/przypinanie, zmiana kolejności (przeciągnij), tytuły, favikony, wskaźnik ładowania, Ctrl+T/W/L/R/N, **Ctrl+Shift+T** (przywróć), **Ctrl+Tab / Ctrl+Shift+Tab** (następna/poprzednia) — skróty działają zarówno w pasku narzędzi, jak i na stronach.
- **Nawigacja** — wstecz/dalej/odśwież, strona główna (konfigurowalna), wskaźnik HTTPS, kopiowanie adresu, wyszukiwarki Google/Bing/DuckDuckGo.
- **Nowe okno** — osobny proces `gitsurf.exe`.
- **Menu ☰** — Nowa karta, Nowe okno, Pobrane pliki, Pobrane filmy, Video Detector, Historia, Zakładki, GitSurf Shield, Rozszerzenia, Ustawienia, O programie.
- **Download Manager** — własny downloader (reqwest+tokio): nazwa, rozmiar, typ, pasek postępu, prędkość, pauza/wznowienie (HTTP Range), anulowanie, ponawianie, wybór folderu, otwieranie pliku/folderu, opcja auto-otwierania po pobraniu. Pliki lądują w `%USERPROFILE%\Downloads\GitSurf`.
- **Pobrane filmy** — filtr pobrań po rozszerzeniach wideo (MP4/WebM/MKV/AVI/MOV/HLS/DASH).
- **Video Detector** — skanowanie DOM i `performance` resources: MP4, WebM, HLS (.m3u8), DASH (.mpd); jakość HLS/DASH pobierana z playlist; przycisk pobierania dla plików bezpośrednich.
- **Historia** — SQLite (`%APPDATA%\GitSurf\gitsurf.db`), wyszukiwanie, usuwanie wpisów, filtrowanie po dacie (dzisiaj/tydzień/miesiąc), czyszczenie.
- **Zakładki** — dodawanie z folderem, edycja tytułu i folderu, grupowanie po folderach, usuwanie, import (Netscape HTML / JSON) i eksport.
- **Ustawienia** — motyw ciemny/jasny/systemowy, wyszukiwarka, strona główna, kolor akcentu, folder pobierania, auto-otwieranie pobrań, uruchamianie z systemem (rejestr Run), czyszczenie historii przy zamknięciu, **eksport/import ustawień (JSON)**.
- **GitSurf Shield** — blokada popupów (licznik zablokowanych), filtry kosmetyczne EasyList/EasyPrivacy/AdGuard Base/AdGuard Tracking Protection z cache i ręczną aktualizacją, własne reguły CSS zapisywane w SQLite z możliwością usuwania, dedykowany panel z statystykami.
- **Prywatność** — czyszczenie cookies, pamięci podręcznej i danych przeglądania WebView2 (`ClearBrowsingDataAll`) dla wszystkich kart z poziomu Ustawień.

## Ograniczenia (uczciwie)
- **Blokada żądań sieciowych** (EasyList network rules) wymaga WebView2 `WebResourceRequested`, którego `wry 0.53` nie eksponuje — Shield blokuje popupy i aplikuje filtry kosmetyczne (CSS), ale nie filtruje requestów.
- **Rozszerzenia Chrome/Edge** — WebView2 ich nie obsługuje (panel Rozszerzenia informuje o tym).
- **Pobieranie HLS/DASH** — wymaga ffmpeg; przycisk jest celowo wyłączony dla strumieni.
- **Pauza pobierania** — serwer musi obsługiwać HTTP Range; w przeciwnym razie wznowienie zaczyna od nowa.
- **Czyszczenie danych** — dostępne przez `WebView::clear_all_browsing_data()` (WebView2 `ClearBrowsingDataAll`); czyści cookies, cache, dane formularzy itp. dla wszystkich webviewów.
- **Przechwytywanie pobierań ze stron** — WebView2 nie udostępnia zdarzenia download przez wry; pobrania obsługuje menedżer GitSurf.

## Struktura
```
src/
  main.rs            — event loop, okno, routing UiEvent
  browser/mod.rs     — stan współdzielony, IPC, push_state
  browser/tabs/      — karty WebView2, skróty, nawigacja
  downloads/         — menedżer pobierania (tokio/reqwest)
  video_detector/    — skrypt skanujący + jakość HLS/DASH
  adblock/           — GitSurf Shield
  history/ bookmarks/ settings/ database/ utils/
assets/
  index.html  panel.html  menu.html  downloads.html  settings.html  about.html
  css/app.css  js/chrome.js  js/panel.js  js/menu.js  js/downloads.js  js/settings.js  logo.svg
```
