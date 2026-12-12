let state={settings:{},shield:{},history:[],notice:null};
const $=id=>document.getElementById(id);
function applyTheme(){
  const t=(state.settings&&state.settings.theme)||'dark';
  let dark=t==='dark';
  if(t==='light')dark=false;
  else if(t==='system')dark=!(window.matchMedia&&matchMedia('(prefers-color-scheme: light)').matches);
  document.documentElement.dataset.theme=dark?'dark':'light';
}
function send(action,value){window.ipc.postMessage(JSON.stringify({action,value:value==null?null:String(value)}))}
function esc(s){return String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]))}
function setSetting(k,v){send('set_setting',JSON.stringify({key:k,value:String(v)}))}
function addShieldRule(){const i=document.getElementById('shieldRule');if(i&&i.value.trim()){send('add_shield_rule',i.value.trim());i.value=''}}

function noticeHtml(){return state.notice?`<div class="notice">${esc(state.notice)}</div>`:''}

function renderSettings(){
  const s=state.settings||{},sh=state.shield||{};
  const tog=(k,v)=>`<button class="toggle ${v?'on':''}" onclick="setSetting('${k}',${v?'false':'true'})"></button>`;
  const profs=state.profiles||[];
  const profRows=profs.map(p=>`<div class="setrow"><div><div class="lab">${esc(p.name)}${p.current?' <span style="color:var(--accent);font-size:10px">● bieżący</span>':''}</div><div class="desc">osobne karty, zakładki, historia, hasła i cookies</div></div>
    <span style="display:flex;gap:7px"><button class="btn small" onclick="send('new_window_profile','${p.id}')">Nowe okno</button>${p.id!==0?`<button class="btn small" onclick="if(confirm('Usunąć profil „${esc(p.name).replace(/"/g,'&quot;')}” wraz z wszystkimi danymi?'))send('delete_profile','${p.id}')">Usuń</button>`:''}</span></div>`).join('');
  return `${noticeHtml()}
  <div class="item" style="display:block">
    <div class="lab" style="margin-bottom:8px">Profile przeglądarki</div>
    ${profRows}
    <div class="setrow"><div><div class="lab">Nowy profil</div><div class="desc">Osobne dane przeglądania — otwiera się w nowym oknie</div></div>
      <button class="btn small" onclick="gitsurfPrompt('Nazwa profilu:','',v=>{if(v&&v.trim()){send('create_profile',v.trim());setTimeout(()=>send('refresh_state'),300)}})">＋ Utwórz…</button></div>
  </div>
  <div class="item" style="display:block">
    <div class="setrow"><div><div class="lab">Motyw</div><div class="desc">Wygląd interfejsu GitSurf</div></div>
      <select onchange="setSetting('theme',this.value)"><option value="dark" ${s.theme==='dark'?'selected':''}>Ciemny</option><option value="light" ${s.theme==='light'?'selected':''}>Jasny</option><option value="system" ${s.theme==='system'?'selected':''}>Systemowy</option></select></div>
    <div class="setrow"><div><div class="lab">Wyszukiwarka domyślna</div><div class="desc">Używana przy wpisaniu zapytania</div></div>
      <select onchange="setSetting('search_engine',this.value)">
        <option value="google" ${s.search_engine==='google'?'selected':''}>Google</option>
        <option value="bing" ${s.search_engine==='bing'?'selected':''}>Bing</option>
        <option value="duckduckgo" ${s.search_engine==='duckduckgo'?'selected':''}>DuckDuckGo</option></select></div>
    <div class="setrow"><div><div class="lab">Strona główna</div><div class="desc">URL otwierany przy starcie i przycisku dom</div></div>
      <input type="text" class="set" style="width:180px" placeholder="https://…" value="${esc(s.homepage||'')}" onchange="setSetting('homepage',this.value)"></div>
    <div class="setrow"><div><div class="lab">Kolor akcentu</div><div class="desc">Akcent interfejsu GitSurf</div></div>
      <select onchange="setSetting('accent',this.value)">
        <option value="" ${!s.accent?'selected':''}>Fioletowy (domyślny)</option>
        <option value="#4f8cff" ${s.accent==='#4f8cff'?'selected':''}>Niebieski</option>
        <option value="#22c55e" ${s.accent==='#22c55e'?'selected':''}>Zielony</option>
        <option value="#f59e0b" ${s.accent==='#f59e0b'?'selected':''}>Bursztynowy</option>
        <option value="#ec4899" ${s.accent==='#ec4899'?'selected':''}>Różowy</option></select></div>
    <div class="setrow"><div><div class="lab">Folder pobierania</div><div class="desc">${esc(s.download_dir||'')}</div></div>
      <button class="btn small" onclick="send('pick_download_dir')">Zmień…</button></div>
    <div class="setrow"><div><div class="lab">Otwieraj plik po pobraniu</div><div class="desc">Automatycznie otwiera gotowy plik</div></div>${tog('auto_open_download',s.auto_open_download)}</div>
    <div class="setrow"><div><div class="lab">GitSurf Shield</div><div class="desc">${sh.rules||0} reguł · zablokowano: ${sh.blocked||0} · ${sh.custom_rules||0} własnych · ${esc(sh.last_refresh||'filtry niepobrane')}</div></div>
      <span style="display:flex;gap:8px;align-items:center"><button class="toggle ${sh.enabled?'on':''}" onclick="send('toggle_shield')"></button><button class="btn small" onclick="send('refresh_filters')">Odśwież filtry</button></span></div>
    <div class="setrow" style="display:block"><div class="lab" style="margin-bottom:6px">Własne reguły Shield</div>
      <div style="display:flex;gap:7px"><input type="text" class="set" id="shieldRule" placeholder="np. .reklama-strony, #ads" style="flex:1" onkeydown="if(event.key==='Enter')addShieldRule()"><button class="btn small" onclick="addShieldRule()">Dodaj</button></div>
      <div class="desc" style="margin-top:5px">Selektor CSS ukrywający elementy (np. .banner-ad). Zapisuje się w SQLite.</div></div>
    <div class="setrow"><div><div class="lab">Uruchamiaj z systemem</div><div class="desc">GitSurf przy starcie Windows</div></div>${tog('launch_at_startup',s.launch_at_startup)}</div>
    <div class="setrow"><div><div class="lab">Czyść historię przy zamknięciu</div><div class="desc">Usuwa wpisy historii po wyjściu</div></div>${tog('clear_history_on_exit',s.clear_history_on_exit)}</div>
    <div class="setrow"><div><div class="lab">Historia</div><div class="desc">${state.history.length} wpisów w SQLite</div></div>
      <button class="btn small" onclick="send('clear_history')">Wyczyść</button></div>
    <div class="setrow"><div><div class="lab">Kopia ustawień</div><div class="desc">Eksport/import konfiguracji GitSurf (JSON)</div></div>
      <span style="display:flex;gap:7px"><button class="btn small" onclick="send('export_settings')">Eksport…</button><button class="btn small" onclick="send('import_settings')">Import…</button></span></div>
    <div class="setrow"><div><div class="lab">Prywatność — dane WebView2</div><div class="desc">Czyści cookies, pamięć podręczną, dane formularzy i inne dane przeglądania (WebView2 ClearBrowsingDataAll)</div></div>
      <button class="btn small" onclick="if(confirm('Wyczyścić cookies i pamięć podręczną wszystkich kart?'))send('clear_browsing_data')">Wyczyść dane…</button></div>
    <div class="setrow" style="display:block;margin-top:10px"><div class="lab" style="margin-bottom:6px">Prywatność i dane</div>
      <div class="setrow"><div><div class="lab">Zapamiętuj historię</div><div class="desc">Automatyczny zapis odwiedzanych stron</div></div>${tog('remember_history',s.remember_history)}</div>
      <div class="setrow"><div><div class="lab">Zapamiętuj hasła</div><div class="desc">Zezwalaj na zapis logowań (DPAPI)</div></div>${tog('save_passwords',s.save_passwords)}</div>
      <div class="setrow"><div><div class="lab">Proponuj zapisywanie haseł</div><div class="desc">Pytaj przed zapisaniem nowego hasła</div></div>${tog('offer_save_password',s.offer_save_password)}</div>
      <div class="setrow"><div><div class="lab">Automatycznie uzupełniaj logowania</div><div class="desc">Wypełniaj zapisane formularze na znanych stronach</div></div>${tog('autofill_logins',s.autofill_logins)}</div>
      <div class="setrow"><div><div class="lab">Zachowuj zalogowania na stronach</div><div class="desc">Trwały profil WebView2 (cookies, localStorage)</div></div>${tog('persist_logins',s.persist_logins)}</div>
      <div class="setrow"><div><div class="lab">Przywracaj poprzednią sesję</div><div class="desc">Odtwarzaj otwarte karty po uruchomieniu</div></div>${tog('restore_session',s.restore_session)}</div>
      <div class="setrow"><div><div class="lab">Pytaj przed zamknięciem wielu kart</div><div class="desc">Potwierdzenie przy >1 otwartej karcie</div></div>${tog('ask_before_closing_tabs',s.ask_before_closing_tabs)}</div>
      <div class="setrow"><div><div class="lab">Pasek zakładek</div><div class="desc">Pokaż pasek zakładek pod paskiem adresu</div></div>${tog('show_bookmark_bar',s.show_bookmark_bar)}</div>
      <div class="setrow"><div><div class="lab">Czyść dane przy zamykaniu</div><div class="desc">Usuwa cookies i pamięć podręczną WebView2 przy wyjściu</div></div>${tog('clear_data_on_exit',s.clear_data_on_exit)}</div>
    </div>
  </div>`;
}

function render(){
  if(state.settings&&state.settings.accent){
    document.documentElement.style.setProperty('--accent',state.settings.accent);
  }
  applyTheme();
  $('content').innerHTML=renderSettings();
}

window.__gitsurfSetState=function(s){state=Object.assign(state,s||{});render()};
send('refresh_state');
