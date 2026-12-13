# GitSurf Browser — Polityka prywatności

*Ostatnia aktualizacja: grudzień 2026 · Developer: [GitFun.pl](https://gitfun.pl)*

## 1. Zbieranie danych

GitSurf Browser **nie zbiera, nie przetwarza i nie przesyła żadnych danych osobowych**. Aplikacja nie posiada kont użytkownika, nie zawiera telemetrii, analityki ani reklam. Nie ma serwerów dewelopera, do których aplikacja by się łączyła.

## 2. Dane przechowywane lokalnie

Wszystkie dane pozostają na Twoim komputerze:

- historia, zakładki, sesje i ustawienia — w lokalnej bazie SQLite (`%APPDATA%\GitSurf\gitsurf.db`),
- profil przeglądania WebView2 (cookies, localStorage) — w `%LOCALAPPDATA%\GitSurf\EBWebView`,
- pobrane pliki — w folderze `%USERPROFILE%\Downloads\GitSurf`.

Dostęp do tych danych wymaga uprawnień do Twojego konta Windows. Aplikacja nie wysyła ich nigdzie.

## 3. Hasła

Hasła zapisane w menedżerze haseł są szyfrowane przy użyciu **Windows DPAPI** (CryptProtectData) i powiązane z Twoim kontem użytkownika. Nie są przechowywane w postaci jawnej i nie są nigdy transmitowane.

## 4. Filtry reklam (GitSurf Shield)

Moduł Shield pobiera publiczne listy filtrów (EasyList i podobne) z ich oficjalnych źródeł. Pobieranie to standardowe żądania GET bez żadnych danych osobowych. Treści stron, które przeglądasz, nie są do nas przesyłane.

## 5. Podmioty trzecie

Przeglądarka wyświetla strony internetowe — te witryny mogą mieć własne polityki prywatności i zbierać dane zgodnie z nimi. GitSurf nie odpowiada za dane zbierane przez strony trzecie.

## 6. Twoje prawa

Ponieważ nie zbieramy danych osobowych, nie ma czego „usunąć po stronie serwera”. Wszystkie dane lokalne możesz usunąć w każdej chwili przez Ustawienia → Prywatność i dane lub usuwając foldery aplikacji.

## 7. Kontakt

Pytania dotyczące prywatności: [kontakt@gitfun.pl](mailto:kontakt@gitfun.pl) · [gitfun.pl](https://gitfun.pl)

---

# GitSurf Browser — Privacy Policy

*Last updated: December 2026 · Developer: [GitFun.pl](https://gitfun.pl)*

## 1. Data collection

GitSurf Browser **does not collect, process or transmit any personal data**. The app has no user accounts, no telemetry, no analytics and no advertising. There are no developer servers the app connects to.

## 2. Locally stored data

All data stays on your computer:

- history, bookmarks, sessions and settings — in a local SQLite database (`%APPDATA%\GitSurf\gitsurf.db`),
- WebView2 browsing profile (cookies, localStorage) — in `%LOCALAPPDATA%\GitSurf\EBWebView`,
- downloaded files — in `%USERPROFILE%\Downloads\GitSurf`.

Access to this data requires permissions to your Windows account. The app never sends it anywhere.

## 3. Passwords

Passwords saved in the password manager are encrypted using **Windows DPAPI** (CryptProtectData) and bound to your user account. They are never stored in plaintext and never transmitted.

## 4. Ad filters (GitSurf Shield)

The Shield module downloads public filter lists (EasyList and similar) from their official sources. These are plain GET requests with no personal data. The content of pages you browse is never sent to us.

## 5. Third parties

The browser displays web pages — those sites may have their own privacy policies and collect data accordingly. GitSurf is not responsible for data collected by third-party sites.

## 6. Your rights

Since we collect no personal data, there is nothing to "delete on the server". You can delete all local data at any time via Settings → Privacy and data, or by removing the app folders.

## 7. Contact

Privacy questions: [kontakt@gitfun.pl](mailto:kontakt@gitfun.pl) · [gitfun.pl](https://gitfun.pl)
