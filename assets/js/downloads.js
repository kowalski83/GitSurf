let state={downloads:[],videos:[],settings:{},notice:null};
const $=id=>document.getElementById(id);
function send(action,value){window.ipc.postMessage(JSON.stringify({action,value:value==null?null:String(value)}))}
function esc(s){return String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]))}
function fmtSize(b){if(b==null)return'';if(b>1e9)return(b/1e9).toFixed(1)+' GB';if(b>1e6)return(b/1e6).toFixed(1)+' MB';if(b>1e3)return(b/1e3).toFixed(0)+' KB';return b+' B'}
function fmtSpeed(b){return b?fmtSize(b)+'/s':''}
function shortUrl(u){u=String(u||'');return u.length>70?u.slice(0,67)+'…':u}
function applyTheme(){
  const t=(state.settings&&state.settings.theme)||'dark';
  let dark=t==='dark';
  if(t==='light')dark=false;
  else if(t==='system')dark=!(window.matchMedia&&matchMedia('(prefers-color-scheme: light)').matches);
  document.documentElement.dataset.theme=dark?'dark':'light';
}

function statusLabel(s){
  return {pobieranie:t('st_dl'),wstrzymane:t('st_pause'),ukończono:t('st_done'),błąd:t('st_err'),anulowane:t('st_cancel')}[s]||s;
}

function renderDownloads(){
  const list=(state.downloads||[]).slice().reverse();
  $('dlSub').textContent=t('dl_items',{n:list.length,dir:(state.settings&&state.settings.download_dir)||'GitSurf'});
  $('dlList').innerHTML=list.length?list.map(d=>{
    const pct=d.total?Math.min(100,Math.round(d.downloaded*100/d.total)):0;
    const acts=[];
    if(!d.native){
      if(d.status==='pobieranie')acts.push(`<button onclick="send('pause_download','${d.id}')">${t('pause')}</button>`);
      if(d.status==='wstrzymane')acts.push(`<button onclick="send('resume_download','${d.id}')">${t('resume')}</button>`);
      if(d.status==='pobieranie'||d.status==='wstrzymane')acts.push(`<button onclick="send('cancel_download','${d.id}')">${t('cancel')}</button>`);
      if(d.status==='błąd'||d.status==='anulowane')acts.push(`<button onclick="send('retry_download','${d.id}')">${t('retry')}</button>`);
    }
    if(d.status==='ukończono')acts.push(`<button onclick="send('open_download_file','${d.id}')">${t('open')}</button><button onclick="send('reveal_download','${d.id}')">${t('folder')}</button>`);
    return `<div class="dl-item">
      <div class="r1"><span class="st ${esc(d.status)}">${esc(statusLabel(d.status))}</span><span class="name" title="${esc(d.path||d.name)}">${esc(d.name)}</span></div>
      <div class="meta">${fmtSize(d.downloaded)}${d.total?' / '+fmtSize(d.total):''} ${d.speed?('· '+fmtSpeed(d.speed)):''} · ${esc(shortUrl(d.url))}${d.error?' · '+esc(trError(d.error)):''}</div>
      ${d.status==='pobieranie'?`<div class="bar"><i style="width:${pct}%"></i></div>`:''}
      ${acts.length?`<div class="acts mini-btns">${acts.join('')}</div>`:''}
    </div>`;
  }).join(''):'<div class="empty">'+t('dl_empty2')+'</div>';
}

function renderVideos(){
  const list=state.videos||[];
  $('vList').innerHTML=list.length?list.map(v=>{
    const canDl=v.kind==='MP4'||v.kind==='WebM'||v.kind==='Wideo';
    return `<div class="v-item">
      <div class="r1"><span class="kind ${esc(v.kind)}">${esc(v.kind)}</span><span class="name" title="${esc(v.url)}">${esc(shortUrl(v.url))}</span></div>
      <div class="meta">${esc(v.page||'')} ${v.quality?'· '+t('v_quality')+': '+esc(v.quality):''}</div>
      <div class="acts mini-btns"><button onclick="navigator.clipboard.writeText('${esc(v.url).replace(/'/g,"\\'")}')">${t('copy')}</button>
      <button ${canDl?'':'disabled title="'+t('v_mse')+'"'} onclick="send('video_download','${v.id}')">${t('v_dl')}</button></div>
    </div>`;
  }).join(''):'<div class="empty">'+t('v_empty')+'</div>';
}

function render(){syncLang();applyTheme();renderDownloads();renderVideos()}
window.__gitsurfSetState=s=>{state=Object.assign(state,s||{});render()};
syncLang();
send('refresh_state');
