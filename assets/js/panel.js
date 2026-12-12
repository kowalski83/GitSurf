let state={tabs:[],active_tab:0,downloads:[],videos:[],history:[],bookmarks:[],settings:{},shield:{},panel_open:false,panel_section:'downloads',notice:null,credentials:[],credential_prompt:null};
// Tryb pełnoekranowy (karta „Biblioteka”): wymuszona sekcja, nawigacja lokalna.
const FORCED=window.__gitsurfForceSection||null;
let section=FORCED||state.panel_section||'downloads';
const $=id=>document.getElementById(id);
const VIDEO_EXT=/\.(mp4|webm|mkv|avi|mov|m4v|ts|m3u8|mpd)(\?|#|$)/i;
function applyTheme(){
  const t=(state.settings&&state.settings.theme)||'dark';
  let dark=t==='dark';
  if(t==='light')dark=false;
  else if(t==='system')dark=!(window.matchMedia&&matchMedia('(prefers-color-scheme: light)').matches);
  document.documentElement.dataset.theme=dark?'dark':'light';
}
const ICONS={
 downloads:'<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M12 4v11m0 0l-4-4m4 4l4-4"/><path d="M4 19h16"/></svg>',
 videos:'<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="3" y="5" width="18" height="14" rx="3"/><path d="M10 9l5 3-5 3V9z"/></svg>',
 history:'<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 3"/></svg>',
 bookmarks:'<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M6 3h12v18l-6-4-6 4V3z"/></svg>',
 settings:'<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="3"/><path d="M12 2v3m0 14v3M2 12h3m14 0h3M4.9 4.9l2.1 2.1m10 10l2.1 2.1m0-14.2l-2.1 2.1m-10 10l-2.1 2.1"/></svg>',
 about:'<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><path d="M12 8h.01M11 12h1v4h1"/></svg>',
 extensions:'<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M14 7l3 3-8 8H6v-3l8-8z"/></svg>',
 videos_dl:'<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="3" y="4" width="18" height="16" rx="3"/><path d="M10 9l5 3-5 3V9z"/></svg>',
 shield:'<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M12 3l8 4v5c0 5-3.5 8-8 9-4.5-1-8-4-8-9V7l8-4z"/></svg>',
 passwords:'<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="4" y="10" width="16" height="11" rx="2"/><path d="M8 10V7a4 4 0 0 1 8 0v3"/></svg>',
 help:'<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><path d="M9.5 9a2.5 2.5 0 0 1 5 .3c0 1.7-2.5 2-2.5 3.7"/><path d="M12 17h.01"/></svg>'
};
const SECTIONS=[['videos','Video Detector'],['videos_dl','Pobrane filmy'],['history','Historia'],['bookmarks','Zakładki'],['passwords','Hasła'],['shield','GitSurf Shield'],['settings','Ustawienia'],['extensions','Rozszerzenia'],['about','O programie'],['help','Pomoc']];

function send(action,value){window.ipc.postMessage(JSON.stringify({action,value:value==null?null:String(value)}))}
function esc(s){return String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]))}
function shortUrl(u){u=String(u||'');return u.length>60?u.slice(0,57)+'…':u}
function fmtDate(ts){if(!ts)return'';const d=new Date(ts*1000);return d.toLocaleDateString('pl-PL')+' '+d.toLocaleTimeString('pl-PL',{hour:'2-digit',minute:'2-digit'})}
function favImg(fav,cls){return fav?`<img class="${cls||'fav'}" src="${esc(fav)}" onerror="this.remove()">`:'<span class="fav fav-ph">◉</span>'}
function fmtSize(b){if(b==null)return'';if(b>1e9)return(b/1e9).toFixed(1)+' GB';if(b>1e6)return(b/1e6).toFixed(1)+' MB';if(b>1e3)return(b/1e3).toFixed(0)+' KB';return b+' B'}
function fmtSpeed(b){return b?fmtSize(b)+'/s':''}
function hostOf(u){try{return new URL(u).hostname}catch(e){return u}}

function renderNav(){
  const navSecs=FORCED?SECTIONS.filter(s=>s[0]!=='settings'):SECTIONS;
  $('pnav').innerHTML=navSecs.map(([id,label])=>{
    const cnt=id==='downloads'?state.downloads.length:id==='videos'?state.videos.length:id==='videos_dl'?state.downloads.filter(d=>VIDEO_EXT.test(d.name)||VIDEO_EXT.test(d.url)).length:id==='history'?state.history.length:id==='bookmarks'?state.bookmarks.length:0;
    return `<button class="${section===id?'active':''}" data-sec="${id}">${ICONS[id]}${label}${cnt?`<span class="cnt">${cnt}</span>`:''}</button>`;
  }).join('');
  $('pnav').querySelectorAll('button[data-sec]').forEach(b=>b.addEventListener('click',()=>{
    if(FORCED){section=b.dataset.sec;render()}
    else send('open_panel',b.dataset.sec);
  }));
  const x=document.createElement('button');
  x.className='pnav-x';x.title=FORCED?'Zamknij kartę':'Zamknij panel';x.textContent='✕';
  x.addEventListener('click',()=>{if(FORCED)send('shortcut','w');else send('toggle_panel')});
  $('pnav').appendChild(x);
}
// Rust może przełączyć sekcję w istniejącej karcie Biblioteki.
window.__gitsurfSetSection=function(s){if(FORCED&&s){section=s;render()}};

function noticeHtml(){return state.notice?`<div class="notice">${esc(state.notice)}</div>`:''}

function statusHtml(s){
  if(s==='ukończono')return'<span class="st st-ok">ukończono</span>';
  if(s==='błąd')return'<span class="st st-bad">błąd</span>';
  if(s==='anulowane')return'<span class="st st-idle">anulowane</span>';
  if(s==='wstrzymane')return'<span class="st st-idle">wstrzymane</span>';
  return'<span class="st st-run">pobieranie…</span>';
}

function dlActions(d){
  const id=d.id,st=d.status;
  // Pobrania natywne WebView2 (ze stron) — bez postępu/pauzy/anulowania.
  if(d.native){
    if(st==='ukończono')return`<span class="mini-btns"><button onclick="send('open_download_file','${id}')">Otwórz</button><button onclick="send('reveal_download','${id}')">Folder</button></span>`;
    return'<span class="mini-btns"></span>';
  }
  let h='';
  if(st==='pobieranie')h+=`<button onclick="send('pause_download','${id}')">Pauza</button>`;
  if(st==='wstrzymane')h+=`<button onclick="send('resume_download','${id}')">Wznów</button>`;
  if(st==='błąd'||st==='anulowane')h+=`<button onclick="send('retry_download','${id}')">Ponów</button>`;
  if(st==='pobieranie'||st==='wstrzymane')h+=`<button onclick="send('cancel_download','${id}')">Anuluj</button>`;
  if(st==='ukończono'){h+=`<button onclick="send('open_download_file','${id}')">Otwórz</button><button onclick="send('reveal_download','${id}')">Folder</button>`}
  return `<span class="mini-btns">${h}</span>`;
}

function renderDownloads(){
  const list=state.downloads.slice().reverse();
  const body=list.length?list.map(d=>{
    const pct=d.total?Math.min(100,Math.round(d.downloaded/d.total*100)):null;
    return `<div class="item">
      <div class="r1"><span class="name" title="${esc(d.path)}">${esc(d.name)}</span></div>
      <div class="r2">${esc(shortUrl(d.url))} · ${fmtSize(d.downloaded)}${d.total?' / '+fmtSize(d.total):''} ${fmtSpeed(d.speed)}</div>
      ${pct!=null?`<div class="bar"><i style="width:${pct}%"></i></div>`:''}
      <div class="r3">${statusHtml(d.status)}${d.error?`<span class="st st-bad">${esc(d.error)}</span>`:''}${dlActions(d)}</div>
    </div>`;
  }).join(''):'<div class="empty">Brak pobrań.<br>Pliki zapisują się w folderze GitSurf w Downloads.</div>';
  return `<div class="phead"><div><h2>Pobrane pliki</h2><div class="sub">${esc(state.settings.download_dir||'')}</div></div>
    <div class="pactions"><button class="btn small" onclick="send('pick_download_dir')">Folder…</button><button class="btn small" onclick="send('open_downloads_folder')">Otwórz</button><button class="btn small" onclick="send('clear_downloads')">Wyczyść</button></div></div>${noticeHtml()}${body}`;
}

function renderVideos(){
  const list=state.videos.slice().reverse();
  const body=list.length?list.map(v=>{
    const canDl=v.kind!=='MSE';
    const meta=[v.quality,fmtSize(v.size)].filter(Boolean).join(' · ');
    return `<div class="item">
      <div class="r1"><span class="kind ${esc(v.kind)}">${esc(v.kind)}</span><span class="name" title="${esc(v.url)}">${esc(shortUrl(v.url))}</span></div>
      <div class="r2">${esc(v.page||'')}${meta?' · '+esc(meta):''}</div>
      <div class="r3"><span class="mini-btns"><button title="Kopiuj URL" onclick="navigator.clipboard.writeText('${esc(v.url).replace(/'/g,"\\'")}')">Kopiuj</button>
      ${v.page?`<button title="Otwórz stronę w nowej karcie" onclick="send('new_tab','${esc(v.page).replace(/'/g,"\\'")}')">Otwórz</button>`:''}
      <button ${canDl?'':'disabled title="Strumień MSE (blob:) — pobranie wymaga przechwycenia segmentów"'} onclick="send('video_download','${v.id}')">Pobierz</button></span></div>
    </div>`;
  }).join(''):'<div class="empty">Brak wykrytych wideo.<br>Otwórz stronę z filmem, playlistą HLS (.m3u8) lub DASH (.mpd).</div>';
  return `<div class="phead"><div><h2>Video Detector</h2><div class="sub">MP4 · WebM · HLS · DASH · MSE — wykrywanie w locie</div></div>
    <div class="pactions"><button class="btn small" onclick="send('clear_videos')">Wyczyść</button></div></div>${noticeHtml()}${body}`;
}

function renderVideosDl(){
  const list=state.downloads.filter(d=>VIDEO_EXT.test(d.name)||VIDEO_EXT.test(d.url)).slice().reverse();
  const body=list.length?list.map(d=>{
    const pct=d.total?Math.min(100,Math.round(d.downloaded/d.total*100)):null;
    return `<div class="item">
      <div class="r1"><span class="kind MP4">Wideo</span><span class="name" title="${esc(d.path)}">${esc(d.name)}</span></div>
      <div class="r2">${esc(shortUrl(d.url))} · ${fmtSize(d.downloaded)}${d.total?' / '+fmtSize(d.total):''} ${fmtSpeed(d.speed)}</div>
      ${pct!=null?`<div class="bar"><i style="width:${pct}%"></i></div>`:''}
      <div class="r3">${statusHtml(d.status)}${d.error?`<span class="st st-bad">${esc(d.error)}</span>`:''}${dlActions(d)}</div>
    </div>`;
  }).join(''):'<div class="empty">Brak pobranych plików wideo.<br>Filmy MP4/WebM/MKV i strumienie HLS/DASH pojawią się tutaj.</div>';
  return `<div class="phead"><div><h2>Pobrane filmy</h2><div class="sub">Pliki wideo z menedżera pobierania</div></div></div>${noticeHtml()}${body}`;
}

function renderShield(){
  const sh=state.shield||{};
  const rules=sh.rules_list||[];
  const lists=sh.lists||[];
  const listsHtml=lists.length?`<div class="item" style="display:block">
      <div class="lab" style="margin-bottom:8px">Listy filtrów</div>
      ${lists.map(l=>`<div class="setrow"><div><div class="lab" style="font-size:12px">${esc(l.name)}</div><div class="desc">${l.rules||0} reguł sieciowych</div></div>
        <button class="toggle ${l.enabled?'on':''}" onclick="send('toggle_shield_list','${esc(l.name)}')"></button></div>`).join('')}
    </div>`:'';
  const body=`
    <div class="item" style="display:block">
      <div class="setrow"><div><div class="lab">Ochrona GitSurf Shield</div><div class="desc">${sh.enabled?'Włączona':'Wyłączona'} · ${sh.rules||0} reguł kosmetycznych · ${sh.net_rules||0} reguł sieciowych · zablokowano: ${sh.blocked||0} popupów, ${sh.net_blocked||0} żądań</div></div>
        <span style="display:flex;gap:8px;align-items:center"><button class="toggle ${sh.enabled?'on':''}" onclick="send('toggle_shield')"></button><button class="btn small" onclick="send('refresh_filters')">Odśwież filtry</button></span></div>
      <div class="setrow"><div><div class="lab">Ostatnia aktualizacja</div><div class="desc">${esc(sh.last_refresh||'filtry niepobrane')}</div></div></div>
      <div class="setrow"><div><div class="lab">Zakres ochrony</div><div class="desc">${esc(sh.note||'')}</div></div></div>
    </div>
    ${listsHtml}
    <div class="item" style="display:block">
      <div class="lab" style="margin-bottom:8px">Własne reguły (${rules.length})</div>
      <div style="display:flex;gap:7px;margin-bottom:10px"><input type="text" class="set" id="shieldRule2" placeholder="np. .reklama, #ads" style="flex:1" onkeydown="if(event.key==='Enter')addShieldRule2()"><button class="btn small" onclick="addShieldRule2()">Dodaj</button></div>
      ${rules.length?rules.map(r=>`<div class="hist-item"><div style="flex:1;min-width:0;font-family:monospace;font-size:11px;overflow:hidden;text-overflow:ellipsis">${esc(r)}</div><button class="btn small" onclick="send('remove_shield_rule','${esc(r).replace(/'/g,"\\'")}')">Usuń</button></div>`).join(''):'<div class="desc">Brak własnych reguł.</div>'}
    </div>`;
  return `<div class="phead"><div><h2>GitSurf Shield</h2><div class="sub">Blokada reklam i trackerów</div></div></div>${noticeHtml()}${body}`;
}
function addShieldRule2(){const i=document.getElementById('shieldRule2');if(i&&i.value.trim()){send('add_shield_rule',i.value.trim());i.value=''}}

let histQuery='';
let histRange='all';
function renderHistory(){
  const q=histQuery.toLowerCase();
  const now=Math.floor(Date.now()/1000);
  const cut=histRange==='today'?now-86400:histRange==='week'?now-7*86400:histRange==='month'?now-30*86400:0;
  const list=state.history.filter(h=>(!cut||h.visited_at>=cut)&&(!q||h.url.toLowerCase().includes(q)||(h.title||'').toLowerCase().includes(q)));
  const body=list.length?list.map(h=>`<div class="hist-item" onclick="send('new_tab','${esc(h.url).replace(/'/g,"\\'")}')">
      ${favImg(h.favicon)}
      <div style="flex:1;min-width:0"><div class="h-title">${esc(h.title||h.url)}</div><div class="h-url">${esc(h.url)}</div><div class="h-date">${fmtDate(h.visited_at)}</div></div>
      <button class="btn small" onclick="event.stopPropagation();send('new_tab','${esc(h.url).replace(/'/g,"\\'")}')">Otwórz</button>
      <button class="btn small" onclick="event.stopPropagation();send('delete_history','${h.id}')">Usuń</button>
    </div>`).join(''):'<div class="empty">Historia jest pusta.</div>';
  return `<div class="phead"><div><h2>Historia</h2><div class="sub">${list.length} z ${state.history.length} wpisów</div></div>
    <div class="pactions"><select onchange="histRange=this.value;render()"><option value="all" ${histRange==='all'?'selected':''}>Cały okres</option><option value="today" ${histRange==='today'?'selected':''}>Dzisiaj</option><option value="week" ${histRange==='week'?'selected':''}>Ostatni tydzień</option><option value="month" ${histRange==='month'?'selected':''}>Ostatni miesiąc</option></select><input type="text" class="set" style="width:110px" placeholder="Szukaj…" value="${esc(histQuery)}" oninput="histQuery=this.value;render()"><button class="btn small" onclick="send('clear_history')">Wyczyść</button></div></div>${body}`;
}

let bmEdit=null;
let bmFolder='';
let bmQuery='';
function saveBookmark(b){
  send('update_bookmark',JSON.stringify({id:b.id,title:b._t!==undefined?b._t:b.title,folder:b._f!==undefined?b._f:(b.folder||'')}));
  bmEdit=null;
}
function renderBookmarks(){
  const q=bmQuery.toLowerCase();
  const list=state.bookmarks.filter(b=>!q||(b.title||'').toLowerCase().includes(q)||b.url.toLowerCase().includes(q)||(b.folder||'').toLowerCase().includes(q))
    .sort((a,b)=>(a.sort_order-b.sort_order)||((a.title||a.url).localeCompare(b.title||b.url)));
  let lastFolder=null,body='';
  if(!list.length)body='<div class="empty">Brak zakładek.<br>Dodaj bieżącą stronę gwiazdką ★ lub zaimportuj plik.</div>';
  for(const b of list){
    const f=b.folder||'';
    if(f!==lastFolder){lastFolder=f;body+=`<div style="margin:12px 0 4px;font-size:10.5px;font-weight:800;letter-spacing:.8px;color:var(--muted);text-transform:uppercase">📁 ${esc(f||'Bez folderu')}</div>`}
    if(bmEdit===b.id){
      body+=`<div class="item" style="display:block">
        <input type="text" class="set" style="width:100%;margin-bottom:7px" placeholder="Tytuł" value="${esc(b.title||'')}" oninput="state.bookmarks.find(x=>x.id===${b.id})._t=this.value">
        <input type="text" class="set" style="width:100%;margin-bottom:8px" placeholder="Folder" value="${esc(f)}" oninput="state.bookmarks.find(x=>x.id===${b.id})._f=this.value">
        <div class="mini-btns" style="margin-left:0"><button class="btn small primary" onclick='saveBookmark(state.bookmarks.find(x=>x.id===${b.id}))'>Zapisz</button><button class="btn small" onclick="bmEdit=null;render()">Anuluj</button></div>
      </div>`;
    }else{
      body+=`<div class="hist-item" onclick="send('new_tab','${esc(b.url).replace(/'/g,"\\'")}')">
        ${favImg(b.favicon)}
        <div style="flex:1;min-width:0"><div class="h-title">${esc(b.title||b.url)}</div><div class="h-url">${esc(b.url)}</div><div class="h-date">${b.created_at?fmtDate(b.created_at):''}${f?' · 📁 '+esc(f):''}</div></div>
        <span class="mini-btns" style="flex-direction:column;gap:2px">
        <button class="btn small" title="W górę" onclick="event.stopPropagation();send('move_bookmark','${b.id},up')">↑</button>
        <button class="btn small" title="W dół" onclick="event.stopPropagation();send('move_bookmark','${b.id},down')">↓</button></span>
        <button class="btn small" onclick="event.stopPropagation();bmEdit=${b.id};render()">Edytuj</button>
        <button class="btn small" onclick="event.stopPropagation();send('remove_bookmark','${b.id}')">Usuń</button>
      </div>`;
    }
  }
  return `<div class="phead"><div><h2>Zakładki</h2><div class="sub">${list.length} z ${state.bookmarks.length} zapisanych</div></div>
    <div class="pactions"><input type="text" class="set" style="width:100px" placeholder="Szukaj…" value="${esc(bmQuery)}" oninput="bmQuery=this.value;render()"><input type="text" class="set" style="width:80px" placeholder="Folder…" value="${esc(bmFolder)}" oninput="bmFolder=this.value"><button class="btn small primary" onclick="send('add_bookmark',JSON.stringify({folder:bmFolder}))">+ Bieżąca</button><button class="btn small" onclick="send('import_bookmarks')">Import…</button><button class="btn small" onclick="send('export_bookmarks')">Eksport HTML…</button></div></div>${noticeHtml()}${body}`;
}

let pwQuery='';
let pwShown={};
let pwBrowsers=null; // null = chooser ukryty, [] = brak przeglądarek
window.__gitsurfBrowserList=function(list){pwBrowsers=list||[];render()};
function renderPasswords(){
  const q=pwQuery.toLowerCase();
  const list=(state.credentials||[]).filter(c=>!q||c.origin.toLowerCase().includes(q)||c.username.toLowerCase().includes(q));
  const body=list.length?list.map(c=>{
    const shown=pwShown[c.id];
    return `<div class="item">
      <div class="r1"><span class="name" title="${esc(c.origin)}">${esc(c.origin)}</span></div>
      <div class="r2">użytkownik: ${esc(c.username)} · zapisano: ${fmtDate(c.created_at)}</div>
      <div class="r3" id="pw-${c.id}">${shown?`<span class="pw-val">${esc(shown)}</span>`:''}
        <span class="mini-btns">
          <button onclick="send('reveal_credential','${c.id}')">${shown?'Odśwież':'Pokaż hasło'}</button>
          <button onclick="navigator.clipboard.writeText('${esc(c.username).replace(/'/g,"\\'")}')">Kopiuj login</button>
          <button onclick="editCred(${c.id},'${esc(c.username).replace(/'/g,"\\'")}')">Edytuj</button>
          <button onclick="send('delete_credential','${c.id}')">Usuń</button>
        </span></div>
    </div>`;
  }).join(''):'<div class="empty">Brak zapisanych haseł.<br>Hasła zapisują się po Twojej zgodzie na stronach z formularzem logowania.</div>';
  let chooser='';
  if(pwBrowsers){
    if(pwBrowsers.length){
      chooser=`<div class="item" style="display:block;border-color:var(--accent)">
        <div class="lab" style="margin-bottom:8px">Wybierz przeglądarkę do importu:</div>
        <div class="mini-btns" style="margin-left:0;flex-wrap:wrap">
          ${pwBrowsers.map(b=>`<button class="btn small" onclick="pwBrowsers=null;send('import_browser_passwords','${esc(b.name).replace(/'/g,"\\'")}')">${esc(b.name)} (${b.count})</button>`).join('')}
          <button class="btn small primary" onclick="pwBrowsers=null;send('import_browser_passwords','all')">Wszystkie</button>
          <button class="btn small" onclick="pwBrowsers=null;render()">Anuluj</button>
        </div>
        <div class="desc" style="margin-top:8px">Firefox nie jest obsługiwany (szyfrowanie NSS). Wpisy Chrome 127+ z app-bound encryption są pomijane.</div>
      </div>`;
    }else{
      chooser='<div class="notice">Nie znaleziono zainstalowanych przeglądarek Chromium.</div>';
      pwBrowsers=null;
    }
  }
  return `<div class="phead"><div><h2>Menadżer haseł</h2><div class="sub">${list.length} zapisanych logowań · szyfrowane DPAPI</div></div>
    <div class="pactions"><input type="text" class="set" style="width:120px" placeholder="Szukaj…" value="${esc(pwQuery)}" oninput="pwQuery=this.value;render()"><button class="btn small" onclick="send('list_browser_passwords')">Z przeglądarki…</button><button class="btn small" onclick="send('import_passwords')">Importuj plik…</button><button class="btn small" onclick="if(confirm('Eksport zawiera hasła w postaci JAWNEJ. Kontynuować?'))send('export_passwords')">Eksport…</button></div></div>
    ${noticeHtml()}${chooser}${body}
    <div class="desc" style="padding:8px 4px">Hasła są szyfrowane Windows DPAPI i nie są nigdzie logowane. Kopiowanie do schowka jest Twoją odpowiedzialnością — wyczyść schowek po użyciu.</div>`;
}
function editCred(id,user){
  gitsurfPrompt('Nowa nazwa użytkownika:',user,v=>{
    if(v&&v.trim()&&v.trim()!==user)send('update_credential',JSON.stringify({id:id,username:v.trim()}));
  });
}
let pwClearTimer=null;
window.__gitsurfShowCredential=function(c){
  if(!c)return;
  pwShown[c.id]=c.password;
  render();
  // Schowek: kopiuj hasło i wyczyść po 30 s.
  try{navigator.clipboard.writeText(c.password)}catch(e){}
  const el=document.getElementById('pw-'+c.id);
  if(el){const b=el.querySelector('button');if(b)b.textContent='Skopiowano ✓'}
  clearTimeout(pwClearTimer);
  pwClearTimer=setTimeout(()=>{pwShown={};try{navigator.clipboard.writeText('')}catch(e){}render()},30000);
};

function renderExtensions(){
  return `<div class="phead"><div><h2>Rozszerzenia</h2><div class="sub">WebView2</div></div></div>
  <div class="empty" style="text-align:left;line-height:1.7">
    <b>Microsoft Edge WebView2</b> nie obsługuje rozszerzeń Chrome/Edge (.crx/.zip).<br><br>
    Zamiast rozszerzeń GitSurf ma wbudowane moduły:<br>
    · <b>GitSurf Shield</b> — blokada popupów i filtrów kosmetycznych<br>
    · <b>Video Detector</b> — wykrywanie MP4/WebM/HLS/DASH<br>
    · <b>Download Manager</b> — postęp, pauza, wznowienie, anulowanie<br><br>
    Pełna blokada żądań sieciowych (EasyList network rules) wymaga natywnego API
    <code>WebResourceRequested</code>, niedostępnego przez wry 0.53.
  </div>`;
}

function renderAbout(){
  return `<div class="about-card">
    <svg viewBox="0 0 64 64" xmlns="http://www.w3.org/2000/svg"><defs><linearGradient id="g2" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#7c6cf6"/><stop offset="1" stop-color="#4f8cff"/></linearGradient></defs><rect x="4" y="4" width="56" height="56" rx="16" fill="url(#g2)"/><path d="M20 44c0-9 5-16 12-19 4-1.6 8-2 12-1.4-1.5 4-2 8-1.4 12 .7 4.6 3 8.6 6.4 11.4" fill="none" stroke="#fff" stroke-width="4.5" stroke-linecap="round"/><circle cx="46" cy="18" r="4" fill="#fff"/></svg>
    <h1>GitSurf Browser</h1><div class="ver">wersja 0.4.2 · Rust + WebView2</div>
    <div class="tech"><span>Rust</span><span>Wry + Tao</span><span>WebView2</span><span>SQLite</span><span>Tokio</span><span>Reqwest</span></div>
  </div>`;
}

function renderHelp(){
  return `<div class="phead"><div><h2>Pomoc</h2><div class="sub">GitSurf Browser 0.4.2</div></div></div>
  <div class="item" style="display:block;line-height:1.8">
    <div class="lab" style="margin-bottom:6px">Skróty klawiszowe</div>
    <div class="desc">Ctrl+T nowa karta · Ctrl+W zamknij kartę · Ctrl+L adres · Ctrl+R odśwież · Ctrl+N nowa karta · Ctrl+Shift+T przywróć kartę · Ctrl+Tab / Ctrl+Shift+Tab następna/poprzednia karta</div>
  </div>
  <div class="item" style="display:block;line-height:1.8">
    <div class="lab" style="margin-bottom:6px">Moduły</div>
    <div class="desc">Historia i zakładki — kliknięcie otwiera stronę w <b>nowej karcie</b>. Menedżer haseł — hasła szyfrowane Windows DPAPI, autouzupełnianie na znanych stronach. GitSurf Shield — blokada popupów i filtry kosmetyczne. Video Detector — MP4/WebM/HLS/DASH. Download Manager — postęp, pauza, wznowienie.</div>
  </div>
  <div class="item" style="display:block;line-height:1.8">
    <div class="lab" style="margin-bottom:6px">Prywatność</div>
    <div class="desc">Menu → Nowe okno prywatne otwiera okno bez zapisywania cookies, historii, sesji i haseł. Sesja kart przywraca się automatycznie po restarcie (Ustawienia → Przywracaj poprzednią sesję).</div>
  </div>
  <div class="item" style="display:block;line-height:1.8">
    <div class="lab" style="margin-bottom:6px">Dane</div>
    <div class="desc">Baza SQLite: %APPDATA%\\GitSurf\\gitsurf.db · Profil WebView2: %LOCALAPPDATA%\\GitSurf\\EBWebView · Pobrania: %USERPROFILE%\\Downloads\\GitSurf</div>
  </div>`;
}

function menuItem(icon,label,fn){return `<button class="mi" onclick="${fn}"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${icon}</svg>${label}</button>`}
function menuHead(label){return `<div class="mi-head">${label}</div>`}
function renderMenu(){
  const act=(a,v)=>v?`send('${a}','${v}')`:`send('${a}')`;
  const close="send('toggle_panel')";
  const items=[
    menuHead('Nawigacja'),
    menuItem('<path d="M12 5v14M5 12h14"/>','Nowa karta',`${act('new_tab')};${close}`),
    menuItem('<rect x="4" y="4" width="16" height="16" rx="2"/><path d="M4 9h16"/>','Nowe okno',`${act('new_window')};${close}`),
    menuItem('<path d="M12 3l8 4v5c0 5-3.5 8-8 9-4.5-1-8-4-8-9V7l8-4z"/><path d="M9 12l2 2 4-4"/>','Nowe okno prywatne',`${act('new_window_private')};${close}`),
    menuItem('<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a15 15 0 0 1 0 18M12 3a15 15 0 0 0 0 18"/>','Ustaw jako domyślną przeglądarkę',`${act('open_default_apps')};${close}`),
    menuItem('<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 3"/>','Historia',act('open_panel','history')),
    menuItem('<path d="M6 3h12v18l-6-4-6 4V3z"/>','Zakładki',act('open_panel','bookmarks')),
    menuItem('<rect x="4" y="10" width="16" height="11" rx="2"/><path d="M8 10V7a4 4 0 0 1 8 0v3"/>','Menedżer haseł',act('open_panel','passwords')),
    menuItem('<path d="M12 4v11m0 0l-4-4m4 4l4-4"/><path d="M4 19h16"/>','Pobrane pliki',`${act('downloads_tab')};${close}`),
    menuItem('<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M10 9l5 3-5 3V9z"/>','Pobrane filmy',act('open_panel','videos_dl')),
    '<div class="mi-sep"></div>',
    menuHead('Bezpieczeństwo i narzędzia'),
    menuItem('<path d="M12 3l8 4v5c0 5-3.5 8-8 9-4.5-1-8-4-8-9V7l8-4z"/>','GitSurf Shield',act('open_panel','shield')),
    menuItem('<path d="M14 7l3 3-8 8H6v-3l8-8z"/><path d="M12 5l7 7"/>','Rozszerzenia',act('open_panel','extensions')),
    menuItem('<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 3"/><path d="M10 2h4"/>','Video Detector',act('open_panel','videos')),
    menuItem('<circle cx="12" cy="12" r="3"/><path d="M19 12a7 7 0 0 0-.1-1.2l2-1.6-2-3.4-2.4 1a7 7 0 0 0-2-1.2L14 3h-4l-.5 2.6a7 7 0 0 0-2 1.2l-2.4-1-2 3.4 2 1.6A7 7 0 0 0 5 12c0 .4 0 .8.1 1.2l-2 1.6 2 3.4 2.4-1a7 7 0 0 0 2 1.2L10 21h4l.5-2.6a7 7 0 0 0 2-1.2l2.4 1 2-3.4-2-1.6c.07-.4.1-.8.1-1.2z"/>','Ustawienia',`${act('open_panel','settings')};${close}`),
    '<div class="mi-sep"></div>',
    menuHead('Informacje'),
    menuItem('<circle cx="12" cy="12" r="9"/><path d="M9.5 9a2.5 2.5 0 0 1 5 .3c0 1.7-2.5 2-2.5 3.7"/><path d="M12 17h.01"/>','Pomoc',act('open_panel','help')),
    menuItem('<circle cx="12" cy="12" r="9"/><path d="M12 8h.01M11 12h1v4h1"/>','Informacje o GitSurf',act('open_panel','about')),
  ];
  return `<div class="pmenu">${items.join('')}</div>`;
}

function render(){
  if(state.settings&&state.settings.accent){
    document.documentElement.style.setProperty('--accent',state.settings.accent);
  }
  applyTheme();
  if(!FORCED&&state.panel_section&&state.panel_section!==section){section=state.panel_section}
  if(section==='downloads')section='videos';
  document.body.classList.toggle('about-mode',section==='about'&&!FORCED);
  document.body.classList.toggle('menu-mode',section==='menu');
  renderNav();
  const body=$('pbody');
  if(section==='menu')body.innerHTML=renderMenu();
  else if(section==='downloads')body.innerHTML=renderDownloads();
  else if(section==='videos')body.innerHTML=renderVideos();
  else if(section==='videos_dl')body.innerHTML=renderVideosDl();
  else if(section==='shield')body.innerHTML=renderShield();
  else if(section==='history')body.innerHTML=renderHistory();
  else if(section==='bookmarks')body.innerHTML=renderBookmarks();
  else if(section==='passwords')body.innerHTML=renderPasswords();
  else if(section==='extensions')body.innerHTML=renderExtensions();
  else if(section==='help')body.innerHTML=renderHelp();
  else body.innerHTML=renderAbout();
}

window.__gitsurfSetState=function(s){state=Object.assign(state,s||{});render()};
send('refresh_state');
