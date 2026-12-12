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
# wynik: installer\GitSurf-Setup-0.4.2.exe

# 3. (opcjonalnie) pakiet MSIX dla Microsoft Store — patrz msix\README.md
# wynik: installer\GitSurf-0.4.2.msix
```

## Co jest zaimplementowane
- **Karty** — wiele WebView2, dodawanie/zamykanie/przełączanie/przypinanie, zmiana kolejności (przeciągnij), tytuły, favikony, wskaźnik ładowania, Ctrl+T/W/L/R/N, **Ctrl+Shift+T** (przywróć), **Ctrl+Tab / Ctrl+Shift+Tab** (następna/poprzednia) — skróty działają zarówno w pasku narzędzi, jak i na stronach.
- **Nawigacja** — wstecz/dalej/odśwież, strona główna (konfigurowalna), wskaźnik HTTPS, kopiowanie adresu, wyszukiwarki Google/Bing/DuckDuckGo.
- **Nowe okno** — osobny proces `gitsurf.exe`.
- **Menu ☰** — Nowa karta, Nowe okno, Pobrane pliki, Pobrane filmy, Video Detector, Historia, Zakładki, Hasła, GitSurf Shield, Rozszerzenia, Ustawienia, O programie.
- **Download Manager** — pobrania inicjowane ze stron robi **sam WebView2** (natywnie, z cookies sesji, redirectami i podpisanymi URL-e CDN — linki wymagające logowania działają), z zapisem do folderu GitSurf i statusami w UI; pobrania z Video Detectora idą przez własny downloader (reqwest+tokio): nazwa, rozmiar, typ, pasek postępu, prędkość, pauza/wznowienie (HTTP Range), anulowanie, ponawianie, wybór folderu, otwieranie pliku/folderu, opcja auto-otwierania po pobraniu. Pliki lądują w `%USERPROFILE%\Downloads\GitSurf`. Wykrywanie strony HTML zwróconej zamiast pliku i pustych plików (błąd z wyjaśnieniem zamiast fałszywego „ukończono”).
- **Pobrane filmy** — filtr pobrań po rozszerzeniach wideo (MP4/WebM/MKV/AVI/MOV/HLS/DASH).
- **Video Detector** — skanowanie DOM i `performance` resources: MP4, WebM, HLS (.m3u8), DASH (.mpd), strumienie MSE (blob:); jakość HLS/DASH pobierana z playlist, rozmiar plików MP4/WebM przez HEAD; pobieranie plików wideo i playlist HLS/DASH (jako pliki tekstowe).
- **Historia** — SQLite (`%APPDATA%\GitSurf\gitsurf.db`): URL, tytuł, data/godzina, favicon; deduplikacja kolejnych wpisów; wyszukiwanie, filtrowanie po dacie (dzisiaj/tydzień/miesiąc), usuwanie wpisów, czyszczenie. Zapisywana przy każdym załadowaniu strony (wyłączane w Ustawieniach).
- **Zakładki** — gwiazdka ★ w pasku adresu (dodaj/usuń, stan zapisu), pasek zakładek pod adresem (włączany w Ustawieniach), panel z favicon/datą dodania/folderem, wyszukiwanie, edycja tytułu i folderu, grupowanie, zmiana kolejności (↑↓), usuwanie, import (Netscape HTML / JSON) i **eksport HTML**.
- **Sesja** — automatyczny zapis otwartych kart (URL, tytuł, przypięcie, kolejność, aktywna) do SQLite `browser_sessions`/`session_tabs` — throttlowany co ~2 s i przy każdej zmianie, oraz natychmiast przy zamykaniu. Przy starcie odtwarza wszystkie karty jako prawdziwe WebView2 (ustawienie „Przywracaj poprzednią sesję”). Opcja pytania przed zamknięciem wielu kart.
- **Trwały profil WebView2** — wspólny `WebContext` z jawnym User Data Folder (`%LOCALAPPDATA%\GitSurf\EBWebView`) dla wszystkich webviewów: cookies, localStorage i zalogowania przetrzymują restart (o ile witryna sama nie unieważnia sesji).
- **Menadżer haseł** — wykrywanie formularzy logowania wstrzykniętym skryptem, propozycja zapisu (Zapisz / Nigdy dla tej strony / Nie teraz), hasła szyfrowane **Windows DPAPI** (CryptProtectData) — w SQLite tylko blob, nigdy plaintext; panel Hasła z wyszukiwaniem, edycją loginu, usuwaniem, pokazywaniem/ kopiowaniem hasła (odszyfrowanie tylko do panelu, auto-czyszczenie po 30 s) i eksportem z ostrzeżeniem. Autouzupełnianie po domenie z fallbackiem na domeny nadrzędne; hasła nie trafiają do logów ani stanu JSON. Zwykłe strony nie mogą wołać uprzywilejowanych akcji IPC (whitelist).
- **Import haseł z przeglądarek** — przycisk „Z przeglądarki…” w panelu Hasła importuje hasła bezpośrednio z **Chrome, Edge, Brave, Vivaldi, Chromium i Opery** (wszystkie profile): czyta `Login Data` (SQLite, kopiowane do temp, bo przeglądarka blokuje plik), klucz AES-256 z `Local State` (DPAPI) i odszyfrowuje hasła AES-256-GCM (`v10`/`v11`). Originy normalizowane do `scheme://host`. **Firefox nie jest obsługiwany** (szyfrowanie NSS/key4.db); wpisy Chrome 127+ z „app-bound encryption” (`v20`) są pomijane.
- **Import haseł z pliku** — JSON (eksport GitSurf; akceptowane aliasy `url`/`login`/`pass`/`pwd`/`email`) i CSV z auto-detekcją kolumn: format Chrome (`name,url,username,password,note`), format GitSurf (`origin,login,hasło`), pola w cudzysłowach, separatory `,`/`;`.
- **Ustawienia** — motyw ciemny/jasny/systemowy, wyszukiwarka, strona główna, kolor akcentu, folder pobierania, auto-otwieranie pobrań, uruchamianie z systemem (rejestr Run), czyszczenie historii przy zamknięciu, **eksport/import ustawień (JSON)**, sekcja Prywatność i dane (historia, hasła, autouzupełnianie, sesja, pasek zakładek, czyszczenie przy zamykaniu).
- **GitSurf Shield** — blokada popupów (licznik zablokowanych), **filtr żądań sieciowych** przez natywne WebView2 `WebResourceRequested` (własna warstwa COM `webview2-com`, bez modyfikacji wry): reguły EasyList/EasyPrivacy/AdGuard Base/AdGuard Tracking Protection z cache per-lista i ręczną aktualizacją, własne reguły, statystyki zablokowanych żądań. Obsługiwany podzbiór składni ABP: `||`, `|`, `^`, `*`, `@@`, `$domain`, `$third-party`, `$important`, `$match-case` i typy zasobów (script, image, stylesheet, font, media, document, xmlhttprequest, websocket, ping, csp, object, subdocument, popup) — reguły z nieobsługiwanymi opcjami (np. `$replace`, `$csp=`, `$webrtc`) są pomijane. Filtry kosmetyczne CSS (element hiding) z tych samych list, dedykowany panel z listami filtrów i statystykami.
- **Prywatność** — czyszczenie cookies, pamięci podręcznej i danych przeglądania WebView2 (`ClearBrowsingDataAll`) dla wszystkich kart z poziomu Ustawień.
- **Oszczędzanie RAM** — nieaktywne karty dostają `MemoryUsageLevel::Low` (WebView2 sam przycina pamięć; stan stron zostaje zachowany).

## Ograniczenia (uczciwie)
- **Składnia ABP to podzbiór** — obsługiwane są reguły blokujące/wyjątkowe z podstawowymi opcjami; reguły z opcjami takimi jak `$replace`, `$csp=`, `$webrtc`, `$method`, `$to`/`$from` są pomijane (nie nadmiernie blokują). Detekcja third-party opiera się na nagłówku Referer (przybliżenie).
- **Rozszerzenia Chrome/Edge** — WebView2 ich nie obsługuje (panel Rozszerzenia informuje o tym).
- **Pobieranie HLS/DASH** — pobierany jest plik playlisty (.m3u8/.mpd), nie scalony film; do pełnego pobrania strumienia potrzebny jest zewnętrzny ffmpeg.
- **Pauza pobierania** — serwer musi obsługiwać HTTP Range; w przeciwnym razie wznowienie zaczyna od nowa.
- **Autouzupełnianie haseł** — przy wielu kontach na jednej domenie wypełniane jest ostatnio używane; wybór konta odbywa się w panelu Hasła. Logowania nie są gwarantowane na stronach unieważniających sesję (np. część banków).
- **Eksport haseł** — plik JSON zawiera hasła w postaci jawnej (za potwierdzeniem); trzymaj go bezpiecznie.
- **Import z Firefox** — hasła Firefoksa używają szyfrowania NSS (key4.db), którego nie da się wiarygodnie odszyfrować bez bibliotek Mozilla; import z Firefoksa nie jest obsługiwany. Chrome 127+ z „app-bound encryption” (`v20`) — wpisy pomijane.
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
  adblock/           — GitSurf Shield (filtry CSS + sieciowe, net_win.rs = WebView2 COM)
  history/ bookmarks/ settings/ database/ utils/
  passwords/         — DPAPI, wykrywanie logowania, autouzupełnianie, import z przeglądarek (browser_import.rs)
  sessions/          — zapis/odczyt sesji kart
assets/
  index.html  panel.html  menu.html  downloads.html  settings.html  about.html
  css/app.css  js/chrome.js  js/panel.js  js/menu.js  js/downloads.js  js/settings.js  logo.svg
```
