let state={tabs:[],active_tab:0,downloads:[],videos:[],history:[],bookmarks:[],settings:{},shield:{},panel_open:false,panel_section:'downloads',notice:null,credentials:[],credential_prompt:null};
const $=id=>document.getElementById(id);

function send(action,value){window.ipc.postMessage(JSON.stringify({action,value:value==null?null:String(value)}))}
function esc(s){return String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]))}
function shortUrl(u){u=String(u||'');return u.length>70?u.slice(0,67)+'…':u}
function fmtSize(b){if(b==null)return'';if(b>1e9)return(b/1e9).toFixed(1)+' GB';if(b>1e6)return(b/1e6).toFixed(1)+' MB';if(b>1e3)return(b/1e3).toFixed(0)+' KB';return b+' B'}
function fmtSpeed(b){return b?fmtSize(b)+'/s':''}
function hostOf(u){try{return new URL(u).hostname}catch(e){return u}}

function go(){const v=$('url').value.trim();if(v)send('navigate',v)}
function copyUrl(){const act=state.tabs.find(t=>t.id===state.active_tab);if(act)navigator.clipboard.writeText(act.url)}
$('url').addEventListener('keydown',e=>{if(e.key==='Enter')go()});

document.addEventListener('keydown',e=>{
  if(e.ctrlKey&&!e.altKey){
    const k=e.key.toLowerCase();
    if(e.shiftKey&&k==='t'){e.preventDefault();send('shortcut','restore')}
    else if(e.key==='Tab'){e.preventDefault();send('shortcut',e.shiftKey?'prev_tab':'next_tab')}
    else if(!e.shiftKey&&['t','w','l','r','n'].includes(k)){e.preventDefault();send('shortcut',k)}
  }
});

let dragId=null;
function renderTabs(){
  const el=$('tabs');
  el.innerHTML=state.tabs.map(t=>{
    const fav=t.favicon?`<img src="${esc(t.favicon)}" onerror="this.remove()">`:'<span style="width:14px;text-align:center">◉</span>';
    const spin=t.loading?'<span class="spin"></span>':fav;
    return `<div class="tab ${t.active?'active':''}" data-id="${t.id}" draggable="true">
      ${t.pinned?'<span class="pin">📌</span>':''}${spin}<span class="t">${esc(t.title||hostOf(t.url))}</span>
      <span class="x" data-close="${t.id}" title="Zamknij">×</span></div>`;
  }).join('')+`<button class="plus" id="newTabBtn" title="Nowa karta (Ctrl+T)">+</button>`;
  $('newTabBtn').addEventListener('click',()=>send('new_tab'));
  el.querySelectorAll('.tab').forEach(d=>{
    d.addEventListener('click',e=>{
      if(e.target.dataset.close){e.stopPropagation();send('close_tab',e.target.dataset.close)}
      else send('switch_tab',d.dataset.id);
    });
    d.addEventListener('contextmenu',e=>{e.preventDefault();send('toggle_pin',d.dataset.id)});
    d.addEventListener('dragstart',e=>{dragId=d.dataset.id;e.dataTransfer.effectAllowed='move'});
    d.addEventListener('dragover',e=>{e.preventDefault();d.classList.add('dragover')});
    d.addEventListener('dragleave',()=>d.classList.remove('dragover'));
    d.addEventListener('drop',e=>{
      e.preventDefault();d.classList.remove('dragover');
      if(dragId&&dragId!==d.dataset.id)send('reorder_tab',dragId+','+d.dataset.id);
      dragId=null;
    });
  });
  const act=state.tabs.find(t=>t.id===state.active_tab);
  if(act){
    const u=$('url');if(document.activeElement!==u)u.value=act.url;
    const secure=act.url.startsWith('https://');
    document.querySelector('.lock').style.color=secure?'#56c99b':'#8b91a7';
    document.querySelector('.lock').title=secure?'Połączenie HTTPS':'Brak HTTPS';
  }
  $('shieldBtn').classList.toggle('on',!!(state.shield&&state.shield.enabled));
  renderStar();
  renderBmBar();
  renderCredPrompt();
  if(state.settings&&state.settings.accent){
    document.documentElement.style.setProperty('--accent',state.settings.accent);
  }
}

function renderStar(){
  const btn=$('starBtn');if(!btn)return;
  const act=state.tabs.find(t=>t.id===state.active_tab);
  const saved=act&&state.bookmarks.some(b=>b.url===act.url);
  btn.classList.toggle('on',!!saved);
  btn.title=saved?'Usuń z zakładek':'Dodaj do zakładek';
}

function renderBmBar(){
  const el=$('bmbar');if(!el)return;
  const show=state.settings&&state.settings.show_bookmark_bar!==false;
  if(!show){el.style.display='none';el.innerHTML='';return}
  el.style.display='';
  const marks=(state.bookmarks||[]).slice(0,14);
  el.innerHTML=marks.map(b=>{
    const fav=b.favicon?`<img src="${esc(b.favicon)}" onerror="this.remove()">`:'<span class="bm-dot">★</span>';
    return `<div class="bm" data-url="${esc(b.url)}" title="${esc(b.url)}">${fav}<span>${esc(b.title||b.url)}</span><span class="bm-x" data-del="${b.id}" title="Usuń">×</span></div>`;
  }).join('');
  el.querySelectorAll('.bm').forEach(d=>{
    d.addEventListener('click',e=>{
      if(e.target.dataset.del){e.stopPropagation();send('remove_bookmark',e.target.dataset.del);return}
      send('navigate',d.dataset.url);
    });
  });
}

function renderCredPrompt(){
  const el=$('credprompt');if(!el)return;
  const p=state.credential_prompt;
  if(!p){el.style.display='none';el.innerHTML='';return}
  el.style.display='';
  el.innerHTML=`<div class="cp-card">
    <div class="cp-title">Zapisać hasło?</div>
    <div class="cp-sub">${esc(p.origin)} · użytkownik: ${esc(p.username)}</div>
    <div class="cp-btns">
      <button class="btn primary small" onclick="send('credential_save')">Zapisz</button>
      <button class="btn small" onclick="send('credential_never')">Nigdy dla tej strony</button>
      <button class="btn small" onclick="send('credential_dismiss')">Nie teraz</button>
    </div></div>`;
}

function applyTheme(){
  const t=(state.settings&&state.settings.theme)||'dark';
  let dark=t==='dark';
  if(t==='light')dark=false;
  else if(t==='system')dark=!(window.matchMedia&&matchMedia('(prefers-color-scheme: light)').matches);
  document.documentElement.dataset.theme=dark?'dark':'light';
}

window.__gitsurfSetState=function(s){state=Object.assign(state,s||{});applyTheme();renderTabs()};
send('refresh_state');
