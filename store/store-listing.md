# GitSurf Browser — Microsoft Store listing

## Assety (wymagane wymiary)

| Plik | Wymiary | Przeznaczenie |
|---|---|---|
| `StoreLogo-50x50.png` | 50×50 PNG | Logo sklepu (StoreLogo) |
| `AppIcon-300x300.png` | 300×300 PNG | Ikona aplikacji na stronie produktu |
| `tile-300.png` / `tile-150.png` / `tile-71.png` | 1:1 | Ikony kafelka w Store (opcjonalne, domyślnie z pakietu) |
| `poster-1440x2160.png` | 1440×2160 PNG (9:16) | Grafika plakatu — **zalecana** (główne logo w Store) |
| `cover-1080x1080.png` | 1080×1080 PNG (1:1) | Grafika okładki — **zalecana** |
| `screenshot-1-shield.png` | ≥1366×768 PNG | Zrzut ekranu — **wymagany min. 1** |
| `screenshot-2-panel.png` | ≥1366×768 PNG | Zrzut ekranu (panel: pobrania/historia/zakładki) |
| `screenshot-3-settings.png` | ≥1366×768 PNG | Zrzut ekranu (ustawienia/hasła) |

Tile'e MSIX (Square44/150/310, Wide310x150, SplashScreen) są już w `msix/Assets/`.
Grafiki `tile-*`, `poster-*`, `cover-*` generuje `store/make_store_graphics.ps1` z `AppIcon-300x300.png`.

## Krótki opis (≤250 znaków)

EN:
GitSurf Browser — fast, privacy-first browser in Rust. Ad & tracker blocker, download manager, bookmarks, history, encrypted passwords. 4 MB installer, ~250 MB RAM. No telemetry, no accounts.

PL:
GitSurf Browser — szybka, dbająca o prywatność przeglądarka w Rust. Bloker reklam i trackerów, menedżer pobierania, zakładki, historia, szyfrowane hasła. Instalator 4 MB, ~250 MB RAM. Bez telemetrii, bez kont.

## Pełny opis

EN:
GitSurf Browser is a lightweight, privacy-focused web browser built with Rust and Microsoft Edge WebView2.
GitSurf Shield — blocks ads, pop-ups and trackers with cosmetic and network filters (EasyList family). See live stats on blocked popups and requests.
Download Manager — pause, resume, retry and cancel downloads with progress, speed and ETA. Native WebView2 downloads keep your cookies and sessions.
Password Manager — passwords encrypted with Windows DPAPI, stored only on your PC. Autofill on known sites, import from Chromium browsers.
More: bookmarks with folders, full history search, browser profiles, session restore, private windows, 3 UI languages (PL/EN/DE), accent colors, startup options.
Tiny footprint: ~4 MB installer, ~250 MB RAM with several tabs open.
Fast, minimal. Does not collect or use personal data — no telemetry, no accounts, no analytics. Your data stays on your PC.

PL:
GitSurf Browser to lekka, dbająca o prywatność przeglądarka internetowa napisana w Rust na silniku Microsoft Edge WebView2.
GitSurf Shield — blokuje reklamy, popupy i trackery filtrami kosmetycznymi i sieciowymi (rodzina EasyList). Statystyki blokad na żywo.
Menedżer pobierania — pauza, wznowienie, ponawianie i anulowanie pobierań z postępem, prędkością i ETA. Natywne pobierania WebView2 zachowują cookies i sesje.
Menedżer haseł — hasła szyfrowane Windows DPAPI, przechowywane wyłącznie na Twoim komputerze. Autouzupełnianie na znanych stronach, import z przeglądarek Chromium.
Więcej: zakładki z folderami, wyszukiwanie historii, profile przeglądarki, przywracanie sesji, okna prywatne, 3 języki interfejsu (PL/EN/DE), kolory akcentu, opcje autostartu.
Mały rozmiar: instalator ~4 MB, ~250 MB RAM przy kilku otwartych kartach.
Szybka, minimalistyczna. Nie zbiera ani nie wykorzystuje danych osobowych — bez telemetrii, bez kont, bez analityki. Twoje dane zostają na Twoim komputerze.

## Słowa kluczowe (keywords, max ~30)

browser, web browser, privacy, ad blocker, video downloader, download manager, password manager, rust, lightweight, fast browser, gitsurf

## Deweloper / wydawca

- Developer name: GitFun.pl
- Website: https://gitfun.pl
- Support contact: kontakt@gitfun.pl (lub formularz na https://gitfun.pl)
- Wsparcie / „Postaw kawę”: https://cuplink.to/gitfun.pl (link + kod QR w sekcji „O programie”)
- Publisher w Partner Center: GitFun.pl (musi zgadzać się z danymi konta deweloperskiego)

## Postanowienia licencyjne (License terms w Partner Center)

**PL:**

 GitSurf Browser jest udostępniany bezpłatnie na zasadach licencji własnościowej (proprietary). Użytkownik może instalować i używać aplikacji na dowolnej liczbie komputerów z systemem Windows na własny użytek osobisty i komercyjny.

 Aplikacja dostarczana jest „tak jak jest” (as is), bez jakichkolwiek gwarancji, wyraźnych lub dorozumianych, w tym gwarancji przydatności handlowej i przydatności do określonego celu. Autor ani GitFun.pl nie ponoszą odpowiedzialności za szkody wynikłe z korzystania z aplikacji, w tym za utratę danych, hasła lub treści.

 Zabronione jest deasemblowanie, dekompilacja, modyfikacja lub redystrybucja aplikacji bez pisemnej zgody wydawcy. Nazwa „GitSurf” i logo są znakami towarowymi GitFun.pl.

 Korzystanie z aplikacji oznacza akceptację tych warunków. W sprawach licencyjnych: kontakt@gitfun.pl.

**EN:**

 GitSurf Browser is provided free of charge under a proprietary license. The user may install and use the application on any number of Windows computers for personal and commercial use.

 The application is provided "as is", without warranties of any kind, express or implied, including warranties of merchantability and fitness for a particular purpose. The author and GitFun.pl shall not be liable for any damages arising from the use of the application, including loss of data, passwords or content.

 Reverse engineering, decompilation, modification or redistribution of the application without written permission of the publisher is prohibited. The names "GitSurf" and the logo are trademarks of GitFun.pl.

 By using the application you accept these terms. For licensing inquiries: kontakt@gitfun.pl.

## Kategorie i rating

- Category: Utilities & tools (lub Productivity)
- Age rating: Everyone / 3+ (brak treści dla dorosłych; treści pochodzą ze stron użytkownika)
- Cena: Free

## Uwagi do deklaracji prywatności (Partner Center)

- Privacy policy URL (wymagane): hostuj `store/privacy-policy.md` (np. gitfun.pl/privacy.md, GitHub Pages lub gist) i wklej URL w Partner Center — *Product management → Properties → Privacy policy* (lub pole w formularzu zgłoszenia).
- Aplikacja nie zbiera ani nie wykorzystuje danych osobowych — brak konta, brak telemetrii, brak analytics, brak śledzenia.
- Dane (historia, zakładki, sesje, ustawienia) przechowywane lokalnie w `%APPDATA%\GitSurf\gitsurf.db` — zwykły plik SQLite, niezaszyfrowany (jak w większości przeglądarek; dostęp wymaga uprawnień do konta użytkownika).
- Hasła szyfrowane Windows DPAPI (kolumna `password_blob`) — nie są wysyłane nigdzie i nie są czytelne jako plaintext w bazie.
- Filtry Shield pobierane z publicznych list (EasyList) — standardowe GET, bez danych osobowych.
- W polu „Data usage" deklaruj: brak zbieranych danych (no data collected) — najbezpieczniejsza opcja dla Store.
