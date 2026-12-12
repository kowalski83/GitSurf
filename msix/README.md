# GitSurf Browser — pakiet MSIX

Gotowy pakiet: `installer\GitSurf-0.4.2.msix` — **niepodpisany**
(Microsoft Store podpisze go przy publikacji).

## Zawartość `msix/`

- `AppxManifest.xml` — manifest z tożsamością sklepową (Name/Publisher/PFN)
- `gitsurf.exe`, `icon.ico` — binarka + ikona (używana przez pasek tytułu okna)
- `Assets/` — logo w wymaganych rozmiarach (Square44/150/310, StoreLogo,
  SplashScreen 620×300, Wide310×150)

## Ponowna kompilacja pakietu

```powershell
cargo build --release
Copy-Item target\release\gitsurf.exe msix\gitsurf.exe -Force
Copy-Item assets\icon.ico msix\icon.ico -Force
# makeappx/signtool: %TEMP%\winsdk_buildtools\bin\10.0.26100.0\x64\
makeappx pack /d msix /p installer\GitSurf-0.4.2.msix /o /nv
# NIE podpisujemy — Store podpisze przy publikacji
```

Przed zmianą wersji zaktualizuj `Version="x.y.z.0"` w `AppxManifest.xml`
(musi być 4-częściowa i rosnąca).

## Wgrywanie do Microsoft Store (Partner Center)

1. Zaloguj się do [Partner Center](https://partner.microsoft.com/dashboard)
   kontem deweloperskim powiązanym z `GitFun.pl`.
2. W produkcie **GitSurf Browser** (ID `9N3HM5M7SMPH`) → *Pakiety* →
   prześlij `GitSurf-0.4.2.msix`.
3. Microsoft **podpisze pakiet** certyfikatem Store — przesyłamy wersję niepodpisaną.

## Instalacja ręczna (sideloading)

Niepodpisany MSIX **nie zainstaluje się** przez sideloading —
ta wersja jest tylko dla Microsoft Store. Do testów lokalnych
można podpisać samodzielnie (signtool + cert self-signed z CN
`6E9FC423-74B0-454E-8453-C7C3811471FD`) i zainstalować cert do zaufanych.

## Ograniczenia wersji MSIX

- `%LOCALAPPDATA%`/`%APPDATA%` są **wirtualizowane** per pakiet — baza,
  profil WebView2 i pobrania lądują w prywatnym katalogu pakietu
  (`Packages\GitFun.pl.GitSurf_...\LocalCache`). To celowe (izolacja),
  ale dane nie są współdzielone z wersją portable.
- **Autostart** — w MSIX działa przez `StartupTask` (manifest
  `desktop:Extension windows.startupTask` + API `StartupTask` w kodzie);
  w wersji EXE przez rejestr `HKCU\...\Run`. Włączanie/wyłączanie
  z Ustawień działa w obu wariantach.
- **Domyślna przeglądarka** — manifest deklaruje protokoły `http`/`https`,
  więc GitSurf pojawia się na liście domyślnych aplikacji; menu
  „Ustaw jako domyślną przeglądarkę” otwiera `ms-settings:defaultapps`.
  Windows uruchamia wtedy exe z URL-em jako argumentem — obsługiwane.
- **PDF** — WebView2 nie renderuje PDF; linki `.pdf` otwierają się
  w viewerze pdf.js (nowa karta) zamiast pobierać plik.
- Nowe okna/instancje (`current_exe`) działają — `runFullTrust`.
