let state={downloads:[],videos:[],notice:null};
const $=id=>document.getElementById(id);
function send(action,value){window.ipc.postMessage(JSON.stringify({action,value:value==null?null:String(value)}))}
function esc(s){return String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]))}
function fmtSize(b){if(b==null)return'';if(b>1e9)return(b/1e9).toFixed(1)+' GB';if(b>1e6)return(b/1e6).toFixed(1)+' MB';if(b>1e3)return(b/1e3).toFixed(0)+' KB';return b+' B'}
function fmtSpeed(b){return b?fmtSize(b)+'/s':''}
function shortUrl(u){u=String(u||'');return u.length>70?u.slice(0,67)+'…':u}

function renderDownloads(){
  const list=state.downloads||[];
  $('dlSub').textContent=`${list.length} pozycji · folder: pobieranie GitSurf`;
  $('dlList').innerHTML=list.length?list.map(d=>{
    const pct=d.total?Math.min(100,Math.round(d.downloaded*100/d.total)):0;
    const acts=[];
    if(d.status==='running')acts.push(`<button onclick="send('pause_download','${d.id}')">Pauza</button>`);
    if(d.status==='paused')acts.push(`<button onclick="send('resume_download','${d.id}')">Wznów</button>`);
    if(d.status==='running'||d.status==='pending'||d.status==='paused')acts.push(`<button onclick="send('cancel_download','${d.id}')">Anuluj</button>`);
    if(d.status==='failed'||d.status==='cancelled')acts.push(`<button onclick="send('retry_download','${d.id}')">Ponów</button>`);
    if(d.status==='done')acts.push(`<button onclick="send('open_file','${d.id}')">Otwórz</button><button onclick="send('open_folder','${d.id}')">Folder</button>`);
    return `<div class="dl-item">
      <div class="r1"><span class="st ${esc(d.status)}">${esc(d.status)}</span><span class="name" title="${esc(d.filename)}">${esc(d.filename)}</span></div>
      <div class="meta">${fmtSize(d.downloaded)}${d.total?' / '+fmtSize(d.total):''} ${d.speed?('· '+fmtSpeed(d.speed)):''} · ${esc(d.content_type||'')} · ${esc(shortUrl(d.url))}</div>
      ${d.status==='running'||d.status==='pending'?`<div class="bar"><i style="width:${pct}%"></i></div>`:''}
      ${acts.length?`<div class="acts mini-btns">${acts.join('')}</div>`:''}
    </div>`;
  }).join(''):'<div class="empty">Brak pobierań.<br>Rozpocznij pobieranie z dowolnej strony.</div>';
}

function renderVideos(){
  const list=state.videos||[];
  $('vList').innerHTML=list.length?list.map(v=>{
    const canDl=v.kind==='mp4'||v.kind==='webm';
    return `<div class="v-item">
      <div class="r1"><span class="kind ${esc(v.kind)}">${esc(v.kind)}</span><span class="name" title="${esc(v.url)}">${esc(shortUrl(v.url))}</span></div>
      <div class="meta">${esc(v.page||'')} ${v.quality?'· jakość: '+esc(v.quality):''}</div>
      <div class="acts mini-btns"><button onclick="navigator.clipboard.writeText('${esc(v.url).replace(/'/g,"\\'")}')">Kopiuj</button>
      <button ${canDl?'':'disabled title="HLS/DASH: wymaga ffmpeg"'} onclick="send('video_download','${v.id}')">Pobierz</button></div>
    </div>`;
  }).join(''):'<div class="empty">Brak wykrytych wideo.</div>';
}

function render(){renderDownloads();renderVideos()}
window.__gitsurfSetState=s=>{state=s;render()};
send('refresh_state');
</script>
