// Własny modal prompt — window.prompt() jest ucięty/nieobsługiwany w WebView2.
// Użycie: gitsurfPrompt('Tekst:', 'wartość domyślna', function(wartość){ ... })
// Anulowanie wywołuje callback z null.
window.gitsurfPrompt=function(message,def,cb){
  const old=document.getElementById('gsp-modal');if(old)old.remove();
  const wrap=document.createElement('div');
  wrap.id='gsp-modal';
  wrap.style.cssText='position:fixed;inset:0;z-index:99999;display:flex;align-items:center;justify-content:center;background:#00000066;backdrop-filter:blur(3px)';
  wrap.innerHTML=`<div style="background:var(--bg,#12151f);border:1px solid var(--line,#ffffff1c);border-radius:14px;padding:18px 20px;width:340px;box-shadow:0 18px 50px #000a;font-family:inherit">
    <div style="font-size:13px;font-weight:700;color:var(--text,#e8eaf2);margin-bottom:10px">${String(message||'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]))}</div>
    <input id="gsp-in" type="text" value="${String(def||'').replace(/"/g,'&quot;')}" style="width:100%;box-sizing:border-box;background:var(--input,#1b1f2e);border:1px solid var(--line,#ffffff1c);border-radius:9px;color:var(--text,#e8eaf2);padding:9px 11px;font-size:13px;outline:none">
    <div style="display:flex;gap:8px;justify-content:flex-end;margin-top:14px">
      <button id="gsp-no" class="btn small">${typeof t==='function'?t('prompt_cancel'):'Anuluj'}</button>
      <button id="gsp-ok" class="btn primary small">${typeof t==='function'?t('prompt_ok'):'OK'}</button>
    </div></div>`;
  document.body.appendChild(wrap);
  const inp=wrap.querySelector('#gsp-in');
  inp.focus();inp.select();
  const done=v=>{wrap.remove();if(cb)cb(v)};
  wrap.querySelector('#gsp-ok').onclick=()=>done(inp.value);
  wrap.querySelector('#gsp-no').onclick=()=>done(null);
  inp.onkeydown=e=>{if(e.key==='Enter')done(inp.value);if(e.key==='Escape')done(null)};
  wrap.addEventListener('mousedown',e=>{if(e.target===wrap)done(null)});
};
