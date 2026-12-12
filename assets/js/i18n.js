// GitSurf i18n — pl / en / de. t('klucz') → tłumaczenie wg state.settings.language.
const I18N={
pl:{
// --- chrome / index.html ---
'menu':'Menu','back':'Wstecz','forward':'Dalej','reload':'Odśwież (Ctrl+R)','home':'Strona główna',
'go':'Przejdź','copy_addr':'Kopiuj adres','bookmark_add':'Dodaj do zakładek','bookmark_remove':'Usuń z zakładek',
'downloads_btn':'Pobrane pliki i wideo','shield':'GitSurf Shield','url_ph':'Wyszukaj lub wpisz adres...',
'tab_close':'Zamknij','new_tab_title':'Nowa karta (Ctrl+T)','lock_https':'Połączenie HTTPS','lock_no':'Brak HTTPS','bm_remove':'Usuń',
// --- menu ---
'nav':'Nawigacja','new_tab':'Nowa karta','new_window':'Nowe okno','new_window_private':'Nowe okno prywatne',
'default_browser':'Ustaw jako domyślną przeglądarkę','history':'Historia','bookmarks':'Zakładki','passwords':'Menedżer haseł',
'downloads':'Pobrane pliki','videos_dl':'Pobrane filmy','security':'Bezpieczeństwo i narzędzia','extensions':'Rozszerzenia',
'video_detector':'Video Detector','settings':'Ustawienia','info':'Informacje','help':'Pomoc','about':'Informacje o GitSurf',
'profiles':'Profile','profile_cur':' (bieżący)','new_profile':'Nowy profil…','new_profile_ph':'Nazwa profilu:',
// --- panel: nawigacja i wspólne ---
'close_panel':'Zamknij panel','close_tab':'Zamknij kartę','open':'Otwórz','folder':'Folder','pause':'Pauza','resume':'Wznów',
'retry':'Ponów','cancel':'Anuluj','clear':'Wyczyść','search_ph':'Szukaj…','delete':'Usuń','edit':'Edytuj','save':'Zapisz',
'st_done':'ukończono','st_err':'błąd','st_cancel':'anulowane','st_pause':'wstrzymane','st_dl':'pobieranie…',
// --- pobrania ---
'dl_title':'Pobrane pliki','dl_empty':'Brak pobrań.<br>Pliki zapisują się w folderze GitSurf w Downloads.',
'dl_folder':'Folder…','dl_open':'Otwórz','dl_sub':'{n} pozycji · folder: {dir}','dl_detected':'Wykryte wideo',
'v_copy_url':'Kopiuj URL','v_open_page':'Otwórz stronę w nowej karcie','v_dl':'Pobierz','v_clear':'Wyczyść','copy':'Kopiuj','v_quality':'jakość',
'v_empty':'Brak wykrytych wideo.<br>Otwórz stronę z filmem, playlistą HLS (.m3u8) lub DASH (.mpd).',
'v_sub':'MP4 · WebM · HLS · DASH · MSE — wykrywanie w locie','v_mse':'Strumień MSE (blob:) — pobranie wymaga przechwycenia segmentów',
'vdl_title':'Pobrane filmy','vdl_sub':'Pliki wideo z menedżera pobierania','vdl_empty':'Brak pobranych plików wideo.<br>Filmy MP4/WebM/MKV i strumienie HLS/DASH pojawią się tutaj.','vdl_kind':'Wideo',
// --- shield ---
'sh_title':'GitSurf Shield','sh_sub':'Blokada reklam i trackerów',
'sh_on':'Włączona','sh_off':'Wyłączona','sh_rules_cos':'{n} reguł kosmetycznych','sh_rules_net':'{n} reguł sieciowych',
'sh_blocked':'zablokowano: {p} popupów, {n} żądań','sh_refresh':'Odśwież filtry','sh_last':'Ostatnia aktualizacja',
'sh_filters_none':'filtry niepobrane','sh_scope':'Zakres ochrony','sh_lists':'Listy filtrów','sh_net_rules':'{n} reguł sieciowych',
'sh_custom':'Własne reguły ({n})','sh_custom_ph':'np. .reklama, #ads','sh_add':'Dodaj','sh_no_rules':'Brak własnych reguł.',
'sh_prot':'Ochrona GitSurf Shield','sh_note':'',
// --- historia ---
'hist_title':'Historia','hist_count':'{n} z {total} wpisów','hist_all':'Cały okres','hist_today':'Dzisiaj',
'hist_week':'Ostatni tydzień','hist_month':'Ostatni miesiąc','hist_empty':'Historia jest pusta.',
// --- zakładki ---
'bm_title':'Zakładki','bm_count':'{n} z {total} zapisanych','bm_empty':'Brak zakładek.<br>Dodaj bieżącą stronę gwiazdką ★ lub zaimportuj plik.',
'bm_nofolder':'Bez folderu','bm_title_ph':'Tytuł','bm_folder_ph':'Folder','bm_save':'Zapisz','bm_cancel':'Anuluj',
'bm_up':'W górę','bm_down':'W dół','bm_add_cur':'+ Bieżąca','bm_import':'Import…','bm_export':'Eksport HTML…',
// --- hasła ---
'pw_title':'Menadżer haseł','pw_count':'{n} zapisanych logowań · szyfrowane DPAPI','pw_empty':'Brak zapisanych haseł.<br>Hasła zapisują się po Twojej zgodzie na stronach z formularzem logowania.',
'pw_user':'użytkownik:','pw_saved':'zapisano:','pw_show':'Pokaż hasło','pw_refresh':'Odśwież','pw_copy_login':'Kopiuj login',
'pw_edit':'Edytuj','pw_del':'Usuń','pw_from_browser':'Z przeglądarki…','pw_import_file':'Importuj plik…','pw_export':'Eksport…',
'pw_choose':'Wybierz przeglądarkę do importu:','pw_all':'Wszystkie','pw_no_browsers':'Nie znaleziono zainstalowanych przeglądarek Chromium.',
'pw_ff_note':'Firefox nie jest obsługiwany (szyfrowanie NSS). Wpisy Chrome 127+ z app-bound encryption są pomijane.',
'pw_export_warn':'Eksport zawiera hasła w postaci JAWNEJ. Kontynuować?',
'pw_desc':'Hasła są szyfrowane Windows DPAPI i nie są nigdzie logowane. Kopiowanie do schowka jest Twoją odpowiedzialnością — wyczyść schowek po użyciu.',
'pw_new_user':'Nowa nazwa użytkownika:','pw_copied':'Skopiowano ✓',
// --- rozszerzenia ---
'ext_title':'Rozszerzenia','ext_sub':'WebView2',
'ext_body':'<b>Microsoft Edge WebView2</b> nie obsługuje rozszerzeń Chrome/Edge (.crx/.zip).<br><br>Zamiast rozszerzeń GitSurf ma wbudowane moduły:<br>· <b>GitSurf Shield</b> — blokada popupów i filtrów kosmetycznych<br>· <b>Video Detector</b> — wykrywanie MP4/WebM/HLS/DASH<br>· <b>Download Manager</b> — postęp, pauza, wznowienie, anulowanie<br><br>Pełna blokada żądań sieciowych (EasyList network rules) wymaga natywnego API <code>WebResourceRequested</code>, niedostępnego przez wry 0.53.',
// --- o programie ---
'about_ver':'wersja 0.4.2 · Rust + WebView2','about_close':'Zamknij',
// --- pomoc ---
'help_title':'Pomoc','help_sub':'GitSurf Browser 0.4.2','help_keys':'Skróty klawiszowe',
'help_keys_desc':'Ctrl+T nowa karta · Ctrl+W zamknij kartę · Ctrl+L adres · Ctrl+R odśwież · Ctrl+N nowa karta · Ctrl+Shift+T przywróć kartę · Ctrl+Tab / Ctrl+Shift+Tab następna/poprzednia karta',
'help_mods':'Moduły','help_priv':'Prywatność','help_data':'Dane',
'help_mods_desc':'Historia i zakładki — kliknięcie otwiera stronę w <b>nowej karcie</b>. Menedżer haseł — hasła szyfrowane Windows DPAPI, autouzupełnianie na znanych stronach. GitSurf Shield — blokada popupów i filtry kosmetyczne. Video Detector — MP4/WebM/HLS/DASH. Download Manager — postęp, pauza, wznowienie.',
'help_priv_desc':'Menu → Nowe okno prywatne otwiera okno bez zapisywania cookies, historii, sesji i haseł. Sesja kart przywraca się automatycznie po restarcie (Ustawienia → Przywracaj poprzednią sesję).',
'help_data_desc':'Baza SQLite: %APPDATA%\\GitSurf\\gitsurf.db · Profil WebView2: %LOCALAPPDATA%\\GitSurf\\EBWebView · Pobrania: %USERPROFILE%\\Downloads\\GitSurf',
// --- ustawienia ---
'set_profiles':'Profile przeglądarki','set_current':'● bieżący','set_prof_desc':'osobne karty, zakładki, historia, hasła i cookies',
'set_new_window':'Nowe okno','set_delete':'Usuń','set_delete_prof':'Usunąć profil „{n}” wraz z wszystkimi danymi?',
'set_new_prof':'Nowy profil','set_new_prof_desc':'Osobne dane przeglądania — otwiera się w nowym oknie','set_create':'＋ Utwórz…',
'set_theme':'Motyw','set_theme_desc':'Wygląd interfejsu GitSurf','set_theme_dark':'Ciemny','set_theme_light':'Jasny','set_theme_sys':'Systemowy',
'set_lang':'Język','set_lang_desc':'Język interfejsu GitSurf','set_lang_pl':'Polski','set_lang_en':'English','set_lang_de':'Deutsch',
'set_search':'Wyszukiwarka domyślna','set_search_desc':'Używana przy wpisaniu zapytania',
'set_home':'Strona główna','set_home_desc':'URL otwierany przy starcie i przycisku dom',
'set_accent':'Kolor akcentu','set_accent_desc':'Akcent interfejsu GitSurf','set_accent_def':'Fioletowy (domyślny)',
'set_blue':'Niebieski','set_green':'Zielony','set_amber':'Bursztynowy','set_pink':'Różowy',
'set_dl_dir':'Folder pobierania','set_change':'Zmień…','set_auto_open':'Otwieraj plik po pobraniu','set_auto_open_desc':'Automatycznie otwiera gotowy plik',
'set_shield':'GitSurf Shield','set_shield_rules':'{r} reguł · zablokowano: {b} · {c} własnych · {l}','set_filters_none':'filtry niepobrane',
'set_refresh_filters':'Odśwież filtry','set_custom_rules':'Własne reguły Shield','set_rule_ph':'np. .reklama-strony, #ads',
'set_rule_add':'Dodaj','set_rule_desc':'Selektor CSS ukrywający elementy (np. .banner-ad). Zapisuje się w SQLite.',
'set_startup':'Uruchamiaj z systemem','set_startup_desc':'GitSurf przy starcie Windows',
'set_clear_hist':'Czyść historię przy zamknięciu','set_clear_hist_desc':'Usuwa wpisy historii po wyjściu',
'set_history':'Historia','set_history_n':'{n} wpisów w SQLite','set_clear':'Wyczyść',
'set_backup':'Kopia ustawień','set_backup_desc':'Eksport/import konfiguracji GitSurf (JSON)','set_export':'Eksport…','set_import':'Import…',
'set_priv_data':'Prywatność — dane WebView2','set_priv_data_desc':'Czyści cookies, pamięć podręczną, dane formularzy i inne dane przeglądania (WebView2 ClearBrowsingDataAll)',
'set_clear_data':'Wyczyść dane…','set_clear_data_confirm':'Wyczyścić cookies i pamięć podręczną wszystkich kart?',
'set_priv':'Prywatność i dane',
'set_remember':'Zapamiętuj historię','set_remember_desc':'Automatyczny zapis odwiedzanych stron',
'set_save_pw':'Zapamiętuj hasła','set_save_pw_desc':'Zezwalaj na zapis logowań (DPAPI)',
'set_offer_pw':'Proponuj zapisywanie haseł','set_offer_pw_desc':'Pytaj przed zapisaniem nowego hasła',
'set_autofill':'Automatycznie uzupełniaj logowania','set_autofill_desc':'Wypełniaj zapisane formularze na znanych stronach',
'set_persist':'Zachowuj zalogowania na stronach','set_persist_desc':'Trwały profil WebView2 (cookies, localStorage)',
'set_restore':'Przywracaj poprzednią sesję','set_restore_desc':'Odtwarzaj otwarte karty po uruchomieniu',
'set_ask_close':'Pytaj przed zamknięciem wielu kart','set_ask_close_desc':'Potwierdzenie przy >1 otwartej karcie',
'set_bm_bar':'Pasek zakładek','set_bm_bar_desc':'Pokaż pasek zakładek pod paskiem adresu',
'set_clear_exit':'Czyść dane przy zamykaniu','set_clear_exit_desc':'Usuwa cookies i pamięć podręczną WebView2 przy wyjściu',
// --- pobrane pliki (downloads.html/js) ---
'dl_page_title':'Pobrane pliki','dl_page_sub':'GitSurf Download Manager','dl_detected_sec':'Wykryte wideo','dl_dl_sec':'Pobieranie',
'dl_empty2':'Brak pobrań.<br>Rozpocznij pobieranie z dowolnej strony.','dl_items':'{n} pozycji · folder: {dir}',
// --- credential ---
'cp_title':'Zapisać hasło?','cp_user':'użytkownik:','cp_save':'Zapisz','cp_never':'Nigdy dla tej strony','cp_later':'Nie teraz',
// --- prompt ---
'prompt_cancel':'Anuluj','prompt_ok':'OK',
// --- o programie (about.html) ---
'about_desc':'GitSurf Shield: blokada reklam i trackerów (filtry sieciowe + kosmetyczne), Video Detector, menedżer pobierania, zakładki, historia, hasła.',
// --- tytuły kart z Rust (mapowanie) ---
'tab_downloads':'Pobrane pliki','tab_settings':'Ustawienia','tab_history':'Historia','tab_bookmarks':'Zakładki',
'tab_passwords':'Hasła','tab_shield':'GitSurf Shield','tab_extensions':'Rozszerzenia','tab_videos':'Video Detector',
'tab_videos_dl':'Pobrane filmy','tab_help':'Pomoc','tab_about':'O programie','tab_library':'Biblioteka',
// --- błędy pobierania z Rust ---
'err_html':'Serwer zwrócił stronę HTML zamiast pliku (wymagane logowanie lub zły link)',
'err_empty':'Pusty plik','err_aborted':'Pobieranie przerwane',
'err_file':'Plik: ','err_net':'Sieć: ','err_read':'Odczyt: ','err_write':'Zapis: ',
// --- powiadomienia z Rust (mapowanie po prefiksie) ---
'n_restored':'Przywrócono: ','n_bm_export':'Wyeksportowano zakładki (HTML)','n_set_export':'Ustawienia wyeksportowane',
'n_set_import':'Ustawienia zaimportowane','n_prof_created':'Utworzono profil: ','n_prof_deleted':'Profil usunięty',
'n_prof_nodelete':'Nie można usunąć tego profilu','n_cleared':'Wyczyszczono cookies i pamięć podręczną WebView2',
'n_bm_added':'Dodano do zakładek','n_bm_removed':'Usunięto z zakładek','n_pw_saved':'Zapisano hasło dla ',
'n_pw_dpapi':'Błąd szyfrowania hasła (DPAPI)','n_pw_never':'Nie będziemy pytać o hasło dla ',
'n_pw_nodecrypt':'Nie można odszyfrować hasła (DPAPI)','n_pw_none':'Brak zapisanych haseł',
'n_pw_exported':'Wyeksportowano {n} haseł — plik zawiera hasła w postaci jawnej!',
'n_no_browsers':'Nie znaleziono przeglądarek Chromium z zapisanymi hasłami','n_no_pw_import':'Nie znaleziono haseł do zaimportowania',
'n_pw_imported':'Zaimportowano {n} haseł z przeglądarek','n_pw_imported_file':'Zaimportowano {n} haseł',
'n_bm_imported':'Zaimportowano {n} zakładek','n_filters_ok':'Filtry GitSurf Shield zaktualizowane: {c} reguł kosmetycznych, {n} reguł sieciowych',
'n_filters_fail':'Błąd aktualizacji filtrów: ','n_export_err':'Błąd eksportu: ','n_import_err':'Błąd importu: ','n_read_err':'Błąd odczytu pliku: ',
},
en:{
'menu':'Menu','back':'Back','forward':'Forward','reload':'Reload (Ctrl+R)','home':'Home','go':'Go',
'copy_addr':'Copy address','bookmark_add':'Add to bookmarks','bookmark_remove':'Remove from bookmarks',
'downloads_btn':'Downloads & video','shield':'GitSurf Shield','url_ph':'Search or enter address...',
'tab_close':'Close','new_tab_title':'New tab (Ctrl+T)','lock_https':'HTTPS connection','lock_no':'No HTTPS','bm_remove':'Remove',
'nav':'Navigation','new_tab':'New tab','new_window':'New window','new_window_private':'New private window',
'default_browser':'Set as default browser','history':'History','bookmarks':'Bookmarks','passwords':'Password manager',
'downloads':'Downloads','videos_dl':'Downloaded videos','security':'Security & tools','extensions':'Extensions',
'video_detector':'Video Detector','settings':'Settings','info':'About','help':'Help','about':'About GitSurf',
'profiles':'Profiles','profile_cur':' (current)','new_profile':'New profile…','new_profile_ph':'Profile name:',
'close_panel':'Close panel','close_tab':'Close tab','open':'Open','folder':'Folder','pause':'Pause','resume':'Resume',
'retry':'Retry','cancel':'Cancel','clear':'Clear','search_ph':'Search…','delete':'Delete','edit':'Edit','save':'Save',
'st_done':'done','st_err':'error','st_cancel':'cancelled','st_pause':'paused','st_dl':'downloading…',
'dl_title':'Downloads','dl_empty':'No downloads.<br>Files are saved to the GitSurf folder in Downloads.',
'dl_folder':'Folder…','dl_open':'Open','dl_sub':'{n} items · folder: {dir}','dl_detected':'Detected videos',
'v_copy_url':'Copy URL','v_open_page':'Open page in new tab','v_dl':'Download','v_clear':'Clear',
'v_empty':'No videos detected.<br>Open a page with a video, HLS playlist (.m3u8) or DASH (.mpd).',
'v_sub':'MP4 · WebM · HLS · DASH · MSE — live detection','v_mse':'MSE stream (blob:) — downloading requires capturing segments',
'vdl_title':'Downloaded videos','vdl_sub':'Video files from the download manager','vdl_empty':'No downloaded video files.<br>MP4/WebM/MKV videos and HLS/DASH streams will appear here.','vdl_kind':'Video',
'sh_title':'GitSurf Shield','sh_sub':'Ad & tracker blocking',
'sh_on':'On','sh_off':'Off','sh_rules_cos':'{n} cosmetic rules','sh_rules_net':'{n} network rules',
'sh_blocked':'blocked: {p} popups, {n} requests','sh_refresh':'Refresh filters','sh_last':'Last update',
'sh_filters_none':'filters not downloaded','sh_scope':'Protection scope','sh_lists':'Filter lists','sh_net_rules':'{n} network rules',
'sh_custom':'Custom rules ({n})','sh_custom_ph':'e.g. .ad-banner, #ads','sh_add':'Add','sh_no_rules':'No custom rules.',
'sh_prot':'GitSurf Shield protection','sh_note':'',
'hist_title':'History','hist_count':'{n} of {total} entries','hist_all':'All time','hist_today':'Today',
'hist_week':'Last week','hist_month':'Last month','hist_empty':'History is empty.',
'bm_title':'Bookmarks','bm_count':'{n} of {total} saved','bm_empty':'No bookmarks.<br>Add the current page with the ★ star or import a file.',
'bm_nofolder':'No folder','bm_title_ph':'Title','bm_folder_ph':'Folder','bm_save':'Save','bm_cancel':'Cancel',
'bm_up':'Up','bm_down':'Down','bm_add_cur':'+ Current','bm_import':'Import…','bm_export':'Export HTML…',
'pw_title':'Password manager','pw_count':'{n} saved logins · DPAPI encrypted','pw_empty':'No saved passwords.<br>Passwords are saved with your consent on sites with login forms.',
'pw_user':'user:','pw_saved':'saved:','pw_show':'Show password','pw_refresh':'Refresh','pw_copy_login':'Copy login',
'pw_edit':'Edit','pw_del':'Delete','pw_from_browser':'From browser…','pw_import_file':'Import file…','pw_export':'Export…',
'pw_choose':'Choose a browser to import from:','pw_all':'All','pw_no_browsers':'No Chromium browsers with saved passwords found.',
'pw_ff_note':'Firefox is not supported (NSS encryption). Chrome 127+ entries with app-bound encryption are skipped.',
'pw_export_warn':'Export contains passwords in PLAINTEXT. Continue?',
'pw_desc':'Passwords are encrypted with Windows DPAPI and never logged. Copying to clipboard is your responsibility — clear the clipboard after use.',
'pw_new_user':'New username:','pw_copied':'Copied ✓',
'ext_title':'Extensions','ext_sub':'WebView2',
'ext_body':'<b>Microsoft Edge WebView2</b> does not support Chrome/Edge extensions (.crx/.zip).<br><br>Instead of extensions, GitSurf has built-in modules:<br>· <b>GitSurf Shield</b> — popup blocking and cosmetic filters<br>· <b>Video Detector</b> — MP4/WebM/HLS/DASH detection<br>· <b>Download Manager</b> — progress, pause, resume, cancel<br><br>Full network request blocking (EasyList network rules) requires the native <code>WebResourceRequested</code> API, unavailable in wry 0.53.',
'about_ver':'version 0.4.2 · Rust + WebView2','about_close':'Close',
'help_title':'Help','help_sub':'GitSurf Browser 0.4.2','help_keys':'Keyboard shortcuts',
'help_keys_desc':'Ctrl+T new tab · Ctrl+W close tab · Ctrl+L address · Ctrl+R reload · Ctrl+N new tab · Ctrl+Shift+T restore tab · Ctrl+Tab / Ctrl+Shift+Tab next/previous tab',
'help_mods':'Modules','help_priv':'Privacy','help_data':'Data',
'help_mods_desc':'History and bookmarks — clicking opens the page in a <b>new tab</b>. Password manager — passwords encrypted with Windows DPAPI, autofill on known sites. GitSurf Shield — popup blocking and cosmetic filters. Video Detector — MP4/WebM/HLS/DASH. Download Manager — progress, pause, resume.',
'help_priv_desc':'Menu → New private window opens a window without saving cookies, history, session or passwords. The tab session is restored automatically after restart (Settings → Restore previous session).',
'help_data_desc':'SQLite database: %APPDATA%\\GitSurf\\gitsurf.db · WebView2 profile: %LOCALAPPDATA%\\GitSurf\\EBWebView · Downloads: %USERPROFILE%\\Downloads\\GitSurf',
'set_profiles':'Browser profiles','set_current':'● current','set_prof_desc':'separate tabs, bookmarks, history, passwords and cookies',
'set_new_window':'New window','set_delete':'Delete','set_delete_prof':'Delete profile “{n}” with all its data?',
'set_new_prof':'New profile','set_new_prof_desc':'Separate browsing data — opens in a new window','set_create':'＋ Create…',
'set_theme':'Theme','set_theme_desc':'GitSurf interface appearance','set_theme_dark':'Dark','set_theme_light':'Light','set_theme_sys':'System',
'set_lang':'Language','set_lang_desc':'GitSurf interface language','set_lang_pl':'Polski','set_lang_en':'English','set_lang_de':'Deutsch',
'set_search':'Default search engine','set_search_desc':'Used when typing a query',
'set_home':'Homepage','set_home_desc':'URL opened at startup and via the home button',
'set_accent':'Accent color','set_accent_desc':'GitSurf interface accent','set_accent_def':'Purple (default)',
'set_blue':'Blue','set_green':'Green','set_amber':'Amber','set_pink':'Pink',
'set_dl_dir':'Download folder','set_change':'Change…','set_auto_open':'Open file after download','set_auto_open_desc':'Automatically opens the finished file',
'set_shield':'GitSurf Shield','set_shield_rules':'{r} rules · blocked: {b} · {c} custom · {l}','set_filters_none':'filters not downloaded',
'set_refresh_filters':'Refresh filters','set_custom_rules':'Custom Shield rules','set_rule_ph':'e.g. .ad-banner, #ads',
'set_rule_add':'Add','set_rule_desc':'CSS selector hiding elements (e.g. .banner-ad). Saved to SQLite.',
'set_startup':'Launch at system startup','set_startup_desc':'GitSurf at Windows startup',
'set_clear_hist':'Clear history on exit','set_clear_hist_desc':'Removes history entries on exit',
'set_history':'History','set_history_n':'{n} entries in SQLite','set_clear':'Clear',
'set_backup':'Settings backup','set_backup_desc':'Export/import GitSurf configuration (JSON)','set_export':'Export…','set_import':'Import…',
'set_priv_data':'Privacy — WebView2 data','set_priv_data_desc':'Clears cookies, cache, form data and other browsing data (WebView2 ClearBrowsingDataAll)',
'set_clear_data':'Clear data…','set_clear_data_confirm':'Clear cookies and cache for all tabs?',
'set_priv':'Privacy & data',
'set_remember':'Remember history','set_remember_desc':'Automatically save visited pages',
'set_save_pw':'Save passwords','set_save_pw_desc':'Allow saving logins (DPAPI)',
'set_offer_pw':'Offer to save passwords','set_offer_pw_desc':'Ask before saving a new password',
'set_autofill':'Auto-fill logins','set_autofill_desc':'Fill saved forms on known sites',
'set_persist':'Keep site logins','set_persist_desc':'Persistent WebView2 profile (cookies, localStorage)',
'set_restore':'Restore previous session','set_restore_desc':'Reopen tabs after launch',
'set_ask_close':'Ask before closing many tabs','set_ask_close_desc':'Confirmation when >1 tab is open',
'set_bm_bar':'Bookmarks bar','set_bm_bar_desc':'Show bookmarks bar under the address bar',
'set_clear_exit':'Clear data on exit','set_clear_exit_desc':'Removes WebView2 cookies and cache on exit',
'dl_page_title':'Downloads','dl_page_sub':'GitSurf Download Manager','dl_detected_sec':'Detected videos','dl_dl_sec':'Downloading',
'dl_empty2':'No downloads.<br>Start a download from any page.','dl_items':'{n} items · folder: {dir}',
'cp_title':'Save password?','cp_user':'user:','cp_save':'Save','cp_never':'Never for this site','cp_later':'Not now',
'prompt_cancel':'Cancel','prompt_ok':'OK',
'about_desc':'GitSurf Shield: ad & tracker blocking (network + cosmetic filters), Video Detector, download manager, bookmarks, history, passwords.',
'tab_downloads':'Downloads','tab_settings':'Settings','tab_history':'History','tab_bookmarks':'Bookmarks',
'tab_passwords':'Passwords','tab_shield':'GitSurf Shield','tab_extensions':'Extensions','tab_videos':'Video Detector',
'tab_videos_dl':'Downloaded videos','tab_help':'Help','tab_about':'About','tab_library':'Library',
'err_html':'Server returned an HTML page instead of a file (login required or bad link)',
'err_empty':'Empty file','err_aborted':'Download aborted',
'err_file':'File: ','err_net':'Network: ','err_read':'Read: ','err_write':'Write: ',
'n_restored':'Restored: ','n_bm_export':'Bookmarks exported (HTML)','n_set_export':'Settings exported',
'n_set_import':'Settings imported','n_prof_created':'Profile created: ','n_prof_deleted':'Profile deleted',
'n_prof_nodelete':'Cannot delete this profile','n_cleared':'WebView2 cookies and cache cleared',
'n_bm_added':'Added to bookmarks','n_bm_removed':'Removed from bookmarks','n_pw_saved':'Password saved for ',
'n_pw_dpapi':'Password encryption error (DPAPI)','n_pw_never':'We will not ask for a password for ',
'n_pw_nodecrypt':'Cannot decrypt password (DPAPI)','n_pw_none':'No saved passwords',
'n_pw_exported':'Exported {n} passwords — file contains plaintext passwords!',
'n_no_browsers':'No Chromium browsers with saved passwords found','n_no_pw_import':'No passwords found to import',
'n_pw_imported':'Imported {n} passwords from browsers','n_pw_imported_file':'Imported {n} passwords',
'n_bm_imported':'Imported {n} bookmarks','n_filters_ok':'GitSurf Shield filters updated: {c} cosmetic rules, {n} network rules',
'n_filters_fail':'Filter update error: ','n_export_err':'Export error: ','n_import_err':'Import error: ','n_read_err':'File read error: ',
},
de:{
'menu':'Menü','back':'Zurück','forward':'Vorwärts','reload':'Neu laden (Strg+R)','home':'Startseite','go':'Los',
'copy_addr':'Adresse kopieren','bookmark_add':'Zu Lesezeichen hinzufügen','bookmark_remove':'Aus Lesezeichen entfernen',
'downloads_btn':'Downloads & Video','shield':'GitSurf Shield','url_ph':'Suchen oder Adresse eingeben...',
'tab_close':'Schließen','new_tab_title':'Neuer Tab (Strg+T)','lock_https':'HTTPS-Verbindung','lock_no':'Kein HTTPS','bm_remove':'Entfernen',
'nav':'Navigation','new_tab':'Neuer Tab','new_window':'Neues Fenster','new_window_private':'Neues privates Fenster',
'default_browser':'Als Standardbrowser festlegen','history':'Verlauf','bookmarks':'Lesezeichen','passwords':'Passwort-Manager',
'downloads':'Downloads','videos_dl':'Heruntergeladene Videos','security':'Sicherheit & Tools','extensions':'Erweiterungen',
'video_detector':'Video Detector','settings':'Einstellungen','info':'Info','help':'Hilfe','about':'Über GitSurf',
'profiles':'Profile','profile_cur':' (aktuell)','new_profile':'Neues Profil…','new_profile_ph':'Profilname:',
'close_panel':'Panel schließen','close_tab':'Tab schließen','open':'Öffnen','folder':'Ordner','pause':'Pause','resume':'Fortsetzen',
'retry':'Wiederholen','cancel':'Abbrechen','clear':'Leeren','search_ph':'Suchen…','delete':'Löschen','edit':'Bearbeiten','save':'Speichern',
'st_done':'fertig','st_err':'Fehler','st_cancel':'abgebrochen','st_pause':'pausiert','st_dl':'wird geladen…',
'dl_title':'Downloads','dl_empty':'Keine Downloads.<br>Dateien werden im GitSurf-Ordner in Downloads gespeichert.',
'dl_folder':'Ordner…','dl_open':'Öffnen','dl_sub':'{n} Einträge · Ordner: {dir}','dl_detected':'Erkannte Videos',
'v_copy_url':'URL kopieren','v_open_page':'Seite in neuem Tab öffnen','v_dl':'Herunterladen','v_clear':'Leeren','copy':'Kopieren','v_quality':'Qualität',
'v_empty':'Keine Videos erkannt.<br>Öffne eine Seite mit Video, HLS-Playlist (.m3u8) oder DASH (.mpd).',
'v_sub':'MP4 · WebM · HLS · DASH · MSE — Live-Erkennung','v_mse':'MSE-Stream (blob:) — Download erfordert das Abfangen von Segmenten',
'vdl_title':'Heruntergeladene Videos','vdl_sub':'Videodateien aus dem Download-Manager','vdl_empty':'Keine heruntergeladenen Videodateien.<br>MP4/WebM/MKV-Videos und HLS/DASH-Streams erscheinen hier.','vdl_kind':'Video',
'sh_title':'GitSurf Shield','sh_sub':'Werbe- & Tracker-Blockierung',
'sh_on':'Ein','sh_off':'Aus','sh_rules_cos':'{n} kosmetische Regeln','sh_rules_net':'{n} Netzwerkregeln',
'sh_blocked':'blockiert: {p} Pop-ups, {n} Anfragen','sh_refresh':'Filter aktualisieren','sh_last':'Letzte Aktualisierung',
'sh_filters_none':'Filter nicht heruntergeladen','sh_scope':'Schutzumfang','sh_lists':'Filterlisten','sh_net_rules':'{n} Netzwerkregeln',
'sh_custom':'Eigene Regeln ({n})','sh_custom_ph':'z. B. .werbung, #ads','sh_add':'Hinzufügen','sh_no_rules':'Keine eigenen Regeln.',
'sh_prot':'GitSurf-Shield-Schutz','sh_note':'',
'hist_title':'Verlauf','hist_count':'{n} von {total} Einträgen','hist_all':'Gesamter Zeitraum','hist_today':'Heute',
'hist_week':'Letzte Woche','hist_month':'Letzter Monat','hist_empty':'Der Verlauf ist leer.',
'bm_title':'Lesezeichen','bm_count':'{n} von {total} gespeichert','bm_empty':'Keine Lesezeichen.<br>Füge die aktuelle Seite mit ★ hinzu oder importiere eine Datei.',
'bm_nofolder':'Kein Ordner','bm_title_ph':'Titel','bm_folder_ph':'Ordner','bm_save':'Speichern','bm_cancel':'Abbrechen',
'bm_up':'Nach oben','bm_down':'Nach unten','bm_add_cur':'+ Aktuelle','bm_import':'Import…','bm_export':'HTML exportieren…',
'pw_title':'Passwort-Manager','pw_count':'{n} gespeicherte Logins · DPAPI-verschlüsselt','pw_empty':'Keine gespeicherten Passwörter.<br>Passwörter werden mit deiner Zustimmung auf Seiten mit Login-Formularen gespeichert.',
'pw_user':'Benutzer:','pw_saved':'gespeichert:','pw_show':'Passwort anzeigen','pw_refresh':'Aktualisieren','pw_copy_login':'Login kopieren',
'pw_edit':'Bearbeiten','pw_del':'Löschen','pw_from_browser':'Aus Browser…','pw_import_file':'Datei importieren…','pw_export':'Export…',
'pw_choose':'Browser zum Importieren wählen:','pw_all':'Alle','pw_no_browsers':'Keine Chromium-Browser mit gespeicherten Passwörtern gefunden.',
'pw_ff_note':'Firefox wird nicht unterstützt (NSS-Verschlüsselung). Chrome-127+-Einträge mit App-Bound-Encryption werden übersprungen.',
'pw_export_warn':'Der Export enthält Passwörter im KLARTEXT. Fortfahren?',
'pw_desc':'Passwörter sind mit Windows DPAPI verschlüsselt und werden nirgendwo protokolliert. Das Kopieren in die Zwischenablage liegt in deiner Verantwortung — leere die Zwischenablage nach Gebrauch.',
'pw_new_user':'Neuer Benutzername:','pw_copied':'Kopiert ✓',
'ext_title':'Erweiterungen','ext_sub':'WebView2',
'ext_body':'<b>Microsoft Edge WebView2</b> unterstützt keine Chrome/Edge-Erweiterungen (.crx/.zip).<br><br>Statt Erweiterungen hat GitSurf integrierte Module:<br>· <b>GitSurf Shield</b> — Pop-up-Blockierung und kosmetische Filter<br>· <b>Video Detector</b> — MP4/WebM/HLS/DASH-Erkennung<br>· <b>Download-Manager</b> — Fortschritt, Pause, Fortsetzen, Abbrechen<br><br>Vollständige Netzwerk-Anfrageblockierung (EasyList-Netzwerkregeln) erfordert die native <code>WebResourceRequested</code>-API, die in wry 0.53 nicht verfügbar ist.',
'about_ver':'Version 0.4.2 · Rust + WebView2','about_close':'Schließen',
'help_title':'Hilfe','help_sub':'GitSurf Browser 0.4.2','help_keys':'Tastaturkürzel',
'help_keys_desc':'Strg+T neuer Tab · Strg+W Tab schließen · Strg+L Adresse · Strg+R neu laden · Strg+N neuer Tab · Strg+Umschalt+T Tab wiederherstellen · Strg+Tab / Strg+Umschalt+Tab nächster/vorheriger Tab',
'help_mods':'Module','help_priv':'Privatsphäre','help_data':'Daten',
'help_mods_desc':'Verlauf und Lesezeichen — ein Klick öffnet die Seite in einem <b>neuen Tab</b>. Passwort-Manager — mit Windows DPAPI verschlüsselte Passwörter, Autofill auf bekannten Seiten. GitSurf Shield — Pop-up-Blockierung und kosmetische Filter. Video Detector — MP4/WebM/HLS/DASH. Download-Manager — Fortschritt, Pause, Fortsetzen.',
'help_priv_desc':'Menü → Neues privates Fenster öffnet ein Fenster ohne Speichern von Cookies, Verlauf, Sitzung oder Passwörtern. Die Tab-Sitzung wird nach dem Neustart automatisch wiederhergestellt (Einstellungen → Vorherige Sitzung wiederherstellen).',
'help_data_desc':'SQLite-Datenbank: %APPDATA%\\GitSurf\\gitsurf.db · WebView2-Profil: %LOCALAPPDATA%\\GitSurf\\EBWebView · Downloads: %USERPROFILE%\\Downloads\\GitSurf',
'set_profiles':'Browser-Profile','set_current':'● aktuell','set_prof_desc':'separate Tabs, Lesezeichen, Verlauf, Passwörter und Cookies',
'set_new_window':'Neues Fenster','set_delete':'Löschen','set_delete_prof':'Profil „{n}“ samt aller Daten löschen?',
'set_new_prof':'Neues Profil','set_new_prof_desc':'Separate Browserdaten — öffnet in neuem Fenster','set_create':'＋ Erstellen…',
'set_theme':'Design','set_theme_desc':'GitSurf-Oberfläche','set_theme_dark':'Dunkel','set_theme_light':'Hell','set_theme_sys':'System',
'set_lang':'Sprache','set_lang_desc':'Sprache der GitSurf-Oberfläche','set_lang_pl':'Polski','set_lang_en':'English','set_lang_de':'Deutsch',
'set_search':'Standard-Suchmaschine','set_search_desc':'Wird bei Eingabe einer Anfrage verwendet',
'set_home':'Startseite','set_home_desc':'URL beim Start und über die Startseite-Schaltfläche',
'set_accent':'Akzentfarbe','set_accent_desc':'Akzent der GitSurf-Oberfläche','set_accent_def':'Lila (Standard)',
'set_blue':'Blau','set_green':'Grün','set_amber':'Bernstein','set_pink':'Rosa',
'set_dl_dir':'Download-Ordner','set_change':'Ändern…','set_auto_open':'Datei nach Download öffnen','set_auto_open_desc':'Öffnet die fertige Datei automatisch',
'set_shield':'GitSurf Shield','set_shield_rules':'{r} Regeln · blockiert: {b} · {c} eigene · {l}','set_filters_none':'Filter nicht heruntergeladen',
'set_refresh_filters':'Filter aktualisieren','set_custom_rules':'Eigene Shield-Regeln','set_rule_ph':'z. B. .werbung, #ads',
'set_rule_add':'Hinzufügen','set_rule_desc':'CSS-Selektor, der Elemente ausblendet (z. B. .banner-ad). Wird in SQLite gespeichert.',
'set_startup':'Mit System starten','set_startup_desc':'GitSurf beim Windows-Start',
'set_clear_hist':'Verlauf beim Beenden löschen','set_clear_hist_desc':'Entfernt Verlaufseinträge beim Beenden',
'set_history':'Verlauf','set_history_n':'{n} Einträge in SQLite','set_clear':'Leeren',
'set_backup':'Einstellungs-Backup','set_backup_desc':'GitSurf-Konfiguration exportieren/importieren (JSON)','set_export':'Export…','set_import':'Import…',
'set_priv_data':'Privatsphäre — WebView2-Daten','set_priv_data_desc':'Löscht Cookies, Cache, Formulardaten und andere Browserdaten (WebView2 ClearBrowsingDataAll)',
'set_clear_data':'Daten löschen…','set_clear_data_confirm':'Cookies und Cache aller Tabs löschen?',
'set_priv':'Privatsphäre & Daten',
'set_remember':'Verlauf merken','set_remember_desc':'Besuchte Seiten automatisch speichern',
'set_save_pw':'Passwörter speichern','set_save_pw_desc':'Speichern von Logins erlauben (DPAPI)',
'set_offer_pw':'Passwörter zum Speichern anbieten','set_offer_pw_desc':'Vor dem Speichern eines neuen Passworts fragen',
'set_autofill':'Logins automatisch ausfüllen','set_autofill_desc':'Gespeicherte Formulare auf bekannten Seiten ausfüllen',
'set_persist':'Seiten-Logins behalten','set_persist_desc':'Persistentes WebView2-Profil (Cookies, localStorage)',
'set_restore':'Vorherige Sitzung wiederherstellen','set_restore_desc':'Offene Tabs nach dem Start wieder öffnen',
'set_ask_close':'Vor dem Schließen vieler Tabs fragen','set_ask_close_desc':'Bestätigung bei >1 offenem Tab',
'set_bm_bar':'Lesezeichenleiste','set_bm_bar_desc':'Lesezeichenleiste unter der Adressleiste anzeigen',
'set_clear_exit':'Daten beim Beenden löschen','set_clear_exit_desc':'Entfernt WebView2-Cookies und Cache beim Beenden',
'dl_page_title':'Downloads','dl_page_sub':'GitSurf Download-Manager','dl_detected_sec':'Erkannte Videos','dl_dl_sec':'Download',
'dl_empty2':'Keine Downloads.<br>Starte einen Download auf einer beliebigen Seite.','dl_items':'{n} Einträge · Ordner: {dir}',
'cp_title':'Passwort speichern?','cp_user':'Benutzer:','cp_save':'Speichern','cp_never':'Nie für diese Seite','cp_later':'Nicht jetzt',
'prompt_cancel':'Abbrechen','prompt_ok':'OK',
'about_desc':'GitSurf Shield: Werbe- & Tracker-Blockierung (Netzwerk- + kosmetische Filter), Video Detector, Download-Manager, Lesezeichen, Verlauf, Passwörter.',
'tab_downloads':'Downloads','tab_settings':'Einstellungen','tab_history':'Verlauf','tab_bookmarks':'Lesezeichen',
'tab_passwords':'Passwörter','tab_shield':'GitSurf Shield','tab_extensions':'Erweiterungen','tab_videos':'Video Detector',
'tab_videos_dl':'Heruntergeladene Videos','tab_help':'Hilfe','tab_about':'Info','tab_library':'Bibliothek',
'err_html':'Server hat statt einer Datei eine HTML-Seite zurückgegeben (Login erforderlich oder ungültiger Link)',
'err_empty':'Leere Datei','err_aborted':'Download abgebrochen',
'err_file':'Datei: ','err_net':'Netzwerk: ','err_read':'Lesen: ','err_write':'Schreiben: ',
'n_restored':'Wiederhergestellt: ','n_bm_export':'Lesezeichen exportiert (HTML)','n_set_export':'Einstellungen exportiert',
'n_set_import':'Einstellungen importiert','n_prof_created':'Profil erstellt: ','n_prof_deleted':'Profil gelöscht',
'n_prof_nodelete':'Dieses Profil kann nicht gelöscht werden','n_cleared':'WebView2-Cookies und Cache gelöscht',
'n_bm_added':'Zu Lesezeichen hinzugefügt','n_bm_removed':'Aus Lesezeichen entfernt','n_pw_saved':'Passwort gespeichert für ',
'n_pw_dpapi':'Fehler bei Passwortverschlüsselung (DPAPI)','n_pw_never':'Wir fragen nicht mehr nach einem Passwort für ',
'n_pw_nodecrypt':'Passwort kann nicht entschlüsselt werden (DPAPI)','n_pw_none':'Keine gespeicherten Passwörter',
'n_pw_exported':'{n} Passwörter exportiert — Datei enthält Klartext-Passwörter!',
'n_no_browsers':'Keine Chromium-Browser mit gespeicherten Passwörtern gefunden','n_no_pw_import':'Keine Passwörter zum Importieren gefunden',
'n_pw_imported':'{n} Passwörter aus Browsern importiert','n_pw_imported_file':'{n} Passwörter importiert',
'n_bm_imported':'{n} Lesezeichen importiert','n_filters_ok':'GitSurf-Shield-Filter aktualisiert: {c} kosmetische Regeln, {n} Netzwerkregeln',
'n_filters_fail':'Fehler beim Filter-Update: ','n_export_err':'Exportfehler: ','n_import_err':'Importfehler: ','n_read_err':'Dateilesefehler: ',
}};

let _lang='pl';
function setLang(l){_lang=I18N[l]?l:'pl'}
function lang(){return _lang}
function t(k,vars){
  let s=(I18N[_lang]&&I18N[_lang][k])??(I18N.pl[k])??k;
  if(vars)for(const n in vars)s=s.split('{'+n+'}').join(vars[n]);
  return s;
}
// Język z ustawień (state.settings.language) + atrybuty data-i18n w HTML.
function syncLang(){
  const l=(typeof state!=='undefined'&&state&&state.settings&&state.settings.language)||'pl';
  setLang(l);
  document.documentElement.lang=l;
  applyStatic();
}
function applyStatic(){
  document.querySelectorAll('[data-i18n]').forEach(el=>{el.textContent=t(el.dataset.i18n)});
  document.querySelectorAll('[data-i18n-title]').forEach(el=>{el.title=t(el.dataset.i18nTitle)});
  document.querySelectorAll('[data-i18n-ph]').forEach(el=>{el.placeholder=t(el.dataset.i18nPh)});
}
// Tłumaczenie dat: pl-PL / en-US / de-DE.
function dateLocale(){return {pl:'pl-PL',en:'en-US',de:'de-DE'}[_lang]||'pl-PL'}
// --- mapowanie stringów generowanych po stronie Rust ---
const TAB_TITLES={'Pobrane pliki':'tab_downloads','Ustawienia':'tab_settings','Historia':'tab_history','Zakładki':'tab_bookmarks','Hasła':'tab_passwords','GitSurf Shield':'tab_shield','Rozszerzenia':'tab_extensions','Video Detector':'tab_videos','Pobrane filmy':'tab_videos_dl','Pomoc':'tab_help','O programie':'tab_about','Biblioteka':'tab_library'};
function trTitle(s){return TAB_TITLES[s]?t(TAB_TITLES[s]):s}
const NOTICE_MAP=[
  ['Przywrócono: ','n_restored'],['Wyeksportowano zakładki (HTML)','n_bm_export'],['Ustawienia wyeksportowane','n_set_export'],
  ['Ustawienia zaimportowane','n_set_import'],['Utworzono profil: ','n_prof_created'],['Profil usunięty','n_prof_deleted'],
  ['Nie można usunąć tego profilu','n_prof_nodelete'],['Wyczyszczono cookies i pamięć podręczną WebView2','n_cleared'],
  ['Dodano do zakładek','n_bm_added'],['Usunięto z zakładek','n_bm_removed'],['Zapisano hasło dla ','n_pw_saved'],
  ['Błąd szyfrowania hasła (DPAPI)','n_pw_dpapi'],['Nie będziemy pytać o hasło dla ','n_pw_never'],
  ['Nie można odszyfrować hasła (DPAPI)','n_pw_nodecrypt'],['Brak zapisanych haseł','n_pw_none'],
  ['Nie znaleziono przeglądarek Chromium z zapisanymi hasłami','n_no_browsers'],['Nie znaleziono haseł do zaimportowania','n_no_pw_import'],
  ['Zaimportowano ','n_pw_imported_file'],['Zaimportowano {n} haseł z przeglądarek','n_pw_imported'],
  ['Zaimportowano {n} zakładek','n_bm_imported'],['Filtry GitSurf Shield zaktualizowane: ','n_filters_ok'],
  ['Błąd aktualizacji filtrów: ','n_filters_fail'],['Błąd eksportu: ','n_export_err'],['Błąd importu: ','n_import_err'],
  ['Błąd odczytu pliku: ','n_read_err'],
];
function trNotice(s){
  if(!s)return s;
  // „Zaimportowano N haseł — szczegóły” — specjalny przypadek.
  const m=s.match(/^Zaimportowano (\d+) haseł z przeglądarek(.*)$/);
  if(m)return t('n_pw_imported',{n:m[1]})+(m[2]||'');
  const m2=s.match(/^Zaimportowano (\d+) haseł(.*)$/);
  if(m2)return t('n_pw_imported_file',{n:m2[1]})+(m2[2]||'');
  const m3=s.match(/^Zaimportowano (\d+) zakładek$/);
  if(m3)return t('n_bm_imported',{n:m3[1]});
  const m4=s.match(/^Filtry GitSurf Shield zaktualizowane: (\d+) reguł kosmetycznych, (\d+) reguł sieciowych$/);
  if(m4)return t('n_filters_ok',{c:m4[1],n:m4[2]});
  const m5=s.match(/^Wyeksportowano (\d+) haseł — plik zawiera hasła w postaci jawnej!$/);
  if(m5)return t('n_pw_exported',{n:m5[1]});
  for(const [prefix,key] of NOTICE_MAP){
    if(s.startsWith(prefix))return t(key)+s.slice(prefix.length);
  }
  return s;
}
// Błędy pobierania z Rust.
function trError(s){
  if(!s)return s;
  if(s==='Serwer zwrócił stronę HTML zamiast pliku (wymagane logowanie lub zły link)')return t('err_html');
  if(s==='Pusty plik')return t('err_empty');
  if(s==='Pobieranie przerwane')return t('err_aborted');
  for(const [prefix,key] of [['Plik: ','err_file'],['Sieć: ','err_net'],['Odczyt: ','err_read'],['Zapis: ','err_write']]){
    if(s.startsWith(prefix))return t(key)+s.slice(prefix.length);
  }
  return s;
}
