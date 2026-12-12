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
  return `${noticeHtml()}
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
