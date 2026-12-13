# GitSurf Browser — Microsoft Store listing

## Assety (wymagane wymiary)

| Plik | Wymiary | Przeznaczenie |
|---|---|---|
| `StoreLogo-50x50.png` | 50×50 PNG | Logo sklepu (StoreLogo) |
| `AppIcon-300x300.png` | 300×300 PNG | Ikona aplikacji na stronie produktu |
| `screenshot-1-shield.png` | 1920×1080 PNG | Zrzut ekranu (min. 1366×768) |
| `screenshot-2-video.png` | 1920×1080 PNG | Zrzut ekranu |
| `screenshot-3-downloads.png` | 1920×1080 PNG | Zrzut ekranu |

Tile'e MSIX (Square44/150/310, Wide310x150, SplashScreen) są już w `msix/assets/`.

## Krótki opis (≤250 znaków)

**EN:**
> GitSurf Browser — fast, privacy-first browser built in Rust. Built-in ad & tracker blocker, video detector, download manager, bookmarks, history and encrypted password vault. Lightweight, fast. Does not collect or use personal data — no telemetry, no accounts.

**PL:**
> GitSurf Browser — szybka, dbająca o prywatność przeglądarka napisana w Rust. Wbudowany bloker reklam i trackerów, detektor wideo, menedżer pobierania, zakładki, historia i szyfrowany sejf haseł. Lekka, szybka. Nie zbiera ani nie wykorzystuje danych osobowych — bez telemetrii, bez kont.

## Pełny opis

**EN:**
> GitSurf Browser is a lightweight, privacy-focused web browser built with Rust and Microsoft Edge WebView2.
>
> **GitSurf Shield** — blocks ads, pop-ups and trackers with cosmetic and network filters (EasyList family). See live stats on blocked popups and requests.
>
> **Video Detector** — detects MP4, WebM, HLS (.m3u8) and DASH (.mpd) streams on any page in real time. Copy URLs or download videos directly.
>
> **Download Manager** — pause, resume, retry and cancel downloads with progress, speed and ETA. Native WebView2 downloads keep your cookies and sessions.
>
> **Password Manager** — passwords encrypted with Windows DPAPI, stored only on your PC. Autofill on known sites, import from Chromium browsers.
>
> **More:** bookmarks with folders, full history search, browser profiles, session restore, private windows, 3 UI languages (PL/EN/DE), accent colors, startup options.
>
> Fast, minimal. Does not collect or use personal data — no telemetry, no accounts, no analytics. Your data stays on your PC.

**PL:**
> GitSurf Browser to lekka, dbająca o prywatność przeglądarka internetowa napisana w Rust na silniku Microsoft Edge WebView2.
>
> **GitSurf Shield** — blokuje reklamy, popupy i trackery filtrami kosmetycznymi i sieciowymi (rodzina EasyList). Statystyki blokad na żywo.
>
> **Video Detector** — wykrywa strumienie MP4, WebM, HLS (.m3u8) i DASH (.mpd) na każdej stronie w czasie rzeczywistym. Kopiuj URL-e lub pobieraj wideo bezpośrednio.
>
> **Menedżer pobierania** — pauza, wznowienie, ponawianie i anulowanie pobierań z postępem, prędkością i ETA. Natywne pobierania WebView2 zachowują cookies i sesje.
>
> **Menedżer haseł** — hasła szyfrowane Windows DPAPI, przechowywane wyłącznie na Twoim komputerze. Autouzupełnianie na znanych stronach, import z przeglądarek Chromium.
>
> **Więcej:** zakładki z folderami, wyszukiwanie historii, profile przeglądarki, przywracanie sesji, okna prywatne, 3 języki interfejsu (PL/EN/DE), kolory akcentu, opcje autostartu.
>
> Szybka, minimalistyczna. Nie zbiera ani nie wykorzystuje danych osobowych — bez telemetrii, bez kont, bez analityki. Twoje dane zostają na Twoim komputerze.

## Słowa kluczowe (keywords, max ~30)

browser, web browser, privacy, ad blocker, video downloader, download manager, password manager, rust, lightweight, fast browser, gitsurf

## Kategorie i rating

- **Category:** Utilities & tools (lub Productivity)
- **Age rating:** Everyone / 3+ (brak treści dla dorosłych; treści pochodzą ze stron użytkownika)
- **Cena:** Free

## Uwagi do deklaracji prywatności (Partner Center)

- Aplikacja **nie zbiera ani nie wykorzystuje danych osobowych** — brak konta, brak telemetrii, brak analytics, brak śledzenia.
- Dane (historia, zakładki, sesje, ustawienia) przechowywane **lokalnie** w `%APPDATA%\GitSurf\gitsurf.db` — zwykły plik SQLite, **niezaszyfrowany** (jak w większości przeglądarek; dostęp wymaga uprawnień do konta użytkownika).
- **Hasła** szyfrowane Windows DPAPI (kolumna `password_blob`) — nie są wysyłane nigdzie i nie są czytelne jako plaintext w bazie.
- Filtry Shield pobierane z publicznych list (EasyList) — standardowe GET, bez danych osobowych.
- W polu „Data usage" deklaruj: **brak zbieranych danych** (no data collected) — najbezpieczniejsza opcja dla Store.
