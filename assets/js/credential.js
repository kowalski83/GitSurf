let p=null;
function send(action,value){window.ipc.postMessage(JSON.stringify({action,value:value==null?null:String(value)}))}
function esc(s){return String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]))}
function applyTheme(){
  const t=(p&&p.theme)||'dark';
  let dark=t==='dark';
  if(t==='light')dark=false;
  else if(t==='system')dark=!(window.matchMedia&&matchMedia('(prefers-color-scheme: light)').matches);
  document.documentElement.dataset.theme=dark?'dark':'light';
}
function render(){
  applyTheme();
  const el=document.getElementById('cp');if(!el)return;
  if(!p){el.innerHTML='';return}
  el.innerHTML=`<div class="cp-card">
    <div class="cp-title">Zapisać hasło?</div>
    <div class="cp-sub">${esc(p.origin)} · użytkownik: ${esc(p.username)}</div>
    <div class="cp-btns">
      <button class="btn primary small" onclick="send('credential_save')">Zapisz</button>
      <button class="btn small" onclick="send('credential_never')">Nigdy dla tej strony</button>
      <button class="btn small" onclick="send('credential_dismiss')">Nie teraz</button>
    </div></div>`;
}
window.__gitsurfSetState=function(s){
  p=(s&&s.credential_prompt)||null;
  if(s&&s.settings)p.theme=s.settings.theme;
  render();
};
send('refresh_state');