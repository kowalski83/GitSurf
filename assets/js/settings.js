let state={settings:{},shield:{},history:[],notice:null};
const $=id=>document.getElementById(id);
function applyTheme(){
  const th=(state.settings&&state.settings.theme)||'dark';
  let dark=th==='dark';
  if(th==='light')dark=false;
  else if(th==='system')dark=!(window.matchMedia&&matchMedia('(prefers-color-scheme: light)').matches);
  document.documentElement.dataset.theme=dark?'dark':'light';
}
function send(action,value){window.ipc.postMessage(JSON.stringify({action,value:value==null?null:String(value)}))}
function esc(s){return String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]))}
function setSetting(k,v){send('set_setting',JSON.stringify({key:k,value:String(v)}))}
function addShieldRule(){const i=document.getElementById('shieldRule');if(i&&i.value.trim()){send('add_shield_rule',i.value.trim());i.value=''}}

function noticeHtml(){return state.notice?`<div class="notice">${esc(trNotice(state.notice))}</div>`:''}

function renderSettings(){
  const s=state.settings||{},sh=state.shield||{};
  const tog=(k,v)=>`<button class="toggle ${v?'on':''}" onclick="setSetting('${k}',${v?'false':'true'})"></button>`;
  const profs=state.profiles||[];
  const profRows=profs.map(p=>`<div class="setrow"><div><div class="lab">${esc(p.name)}${p.current?` <span style="color:var(--accent);font-size:10px">${t('set_current')}</span>`:''}</div><div class="desc">${t('set_prof_desc')}</div></div>
    <span style="display:flex;gap:7px"><button class="btn small" onclick="send('new_window_profile','${p.id}')">${t('set_new_window')}</button>${p.id!==0?`<button class="btn small" onclick="if(confirm('${t('set_delete_prof').replace('{n}',esc(p.name).replace(/'/g,"\\'").replace(/"/g,'&quot;'))}'))send('delete_profile','${p.id}')">${t('set_delete')}</button>`:''}</span></div>`).join('');
  return `${noticeHtml()}
  <div class="item" style="display:block">
    <div class="lab" style="margin-bottom:8px">${t('set_profiles')}</div>
    ${profRows}
    <div class="setrow"><div><div class="lab">${t('set_new_prof')}</div><div class="desc">${t('set_new_prof_desc')}</div></div>
      <button class="btn small" onclick="gitsurfPrompt('${t('new_profile_ph')}','',v=>{if(v&&v.trim()){send('create_profile',v.trim());setTimeout(()=>send('refresh_state'),300)}})">${t('set_create')}</button></div>
  </div>
  <div class="item" style="display:block">
    <div class="setrow"><div><div class="lab">${t('set_theme')}</div><div class="desc">${t('set_theme_desc')}</div></div>
      <select onchange="setSetting('theme',this.value)"><option value="dark" ${s.theme==='dark'?'selected':''}>${t('set_theme_dark')}</option><option value="light" ${s.theme==='light'?'selected':''}>${t('set_theme_light')}</option><option value="system" ${s.theme==='system'?'selected':''}>${t('set_theme_sys')}</option></select></div>
    <div class="setrow"><div><div class="lab">${t('set_lang')}</div><div class="desc">${t('set_lang_desc')}</div></div>
      <select onchange="setSetting('language',this.value)"><option value="pl" ${(s.language||'pl')==='pl'?'selected':''}>${t('set_lang_pl')}</option><option value="en" ${s.language==='en'?'selected':''}>${t('set_lang_en')}</option><option value="de" ${s.language==='de'?'selected':''}>${t('set_lang_de')}</option></select></div>
    <div class="setrow"><div><div class="lab">${t('set_search')}</div><div class="desc">${t('set_search_desc')}</div></div>
      <select onchange="setSetting('search_engine',this.value)">
        <option value="google" ${s.search_engine==='google'?'selected':''}>Google</option>
        <option value="bing" ${s.search_engine==='bing'?'selected':''}>Bing</option>
        <option value="duckduckgo" ${s.search_engine==='duckduckgo'?'selected':''}>DuckDuckGo</option></select></div>
    <div class="setrow"><div><div class="lab">${t('set_home')}</div><div class="desc">${t('set_home_desc')}</div></div>
      <input type="text" class="set" style="width:180px" placeholder="https://…" value="${esc(s.homepage||'')}" onchange="setSetting('homepage',this.value)"></div>
    <div class="setrow"><div><div class="lab">${t('set_accent')}</div><div class="desc">${t('set_accent_desc')}</div></div>
      <select onchange="setSetting('accent',this.value)">
        <option value="" ${!s.accent?'selected':''}>${t('set_accent_def')}</option>
        <option value="#4f8cff" ${s.accent==='#4f8cff'?'selected':''}>${t('set_blue')}</option>
        <option value="#22c55e" ${s.accent==='#22c55e'?'selected':''}>${t('set_green')}</option>
        <option value="#f59e0b" ${s.accent==='#f59e0b'?'selected':''}>${t('set_amber')}</option>
        <option value="#ec4899" ${s.accent==='#ec4899'?'selected':''}>${t('set_pink')}</option></select></div>
    <div class="setrow"><div><div class="lab">${t('set_dl_dir')}</div><div class="desc">${esc(s.download_dir||'')}</div></div>
      <button class="btn small" onclick="send('pick_download_dir')">${t('set_change')}</button></div>
    <div class="setrow"><div><div class="lab">${t('set_auto_open')}</div><div class="desc">${t('set_auto_open_desc')}</div></div>${tog('auto_open_download',s.auto_open_download)}</div>
    <div class="setrow"><div><div class="lab">${t('set_shield')}</div><div class="desc">${t('set_shield_rules',{r:sh.rules||0,b:sh.blocked||0,c:sh.custom_rules||0,l:sh.last_refresh||t('set_filters_none')})}</div></div>
      <span style="display:flex;gap:8px;align-items:center"><button class="toggle ${sh.enabled?'on':''}" onclick="send('toggle_shield')"></button><button class="btn small" onclick="send('refresh_filters')">${t('set_refresh_filters')}</button></span></div>
    <div class="setrow" style="display:block"><div class="lab" style="margin-bottom:6px">${t('set_custom_rules')}</div>
      <div style="display:flex;gap:7px"><input type="text" class="set" id="shieldRule" placeholder="${t('set_rule_ph')}" style="flex:1" onkeydown="if(event.key==='Enter')addShieldRule()"><button class="btn small" onclick="addShieldRule()">${t('set_rule_add')}</button></div>
      <div class="desc" style="margin-top:5px">${t('set_rule_desc')}</div></div>
    <div class="setrow"><div><div class="lab">${t('set_startup')}</div><div class="desc">${t('set_startup_desc')}</div></div>${tog('launch_at_startup',s.launch_at_startup)}</div>
    <div class="setrow"><div><div class="lab">${t('set_clear_hist')}</div><div class="desc">${t('set_clear_hist_desc')}</div></div>${tog('clear_history_on_exit',s.clear_history_on_exit)}</div>
    <div class="setrow"><div><div class="lab">${t('set_history')}</div><div class="desc">${t('set_history_n',{n:state.history.length})}</div></div>
      <button class="btn small" onclick="send('clear_history')">${t('set_clear')}</button></div>
    <div class="setrow"><div><div class="lab">${t('set_backup')}</div><div class="desc">${t('set_backup_desc')}</div></div>
      <span style="display:flex;gap:7px"><button class="btn small" onclick="send('export_settings')">${t('set_export')}</button><button class="btn small" onclick="send('import_settings')">${t('set_import')}</button></span></div>
    <div class="setrow"><div><div class="lab">${t('set_priv_data')}</div><div class="desc">${t('set_priv_data_desc')}</div></div>
      <button class="btn small" onclick="if(confirm('${t('set_clear_data_confirm')}'))send('clear_browsing_data')">${t('set_clear_data')}</button></div>
    <div class="setrow" style="display:block;margin-top:10px"><div class="lab" style="margin-bottom:6px">${t('set_priv')}</div>
      <div class="setrow"><div><div class="lab">${t('set_remember')}</div><div class="desc">${t('set_remember_desc')}</div></div>${tog('remember_history',s.remember_history)}</div>
      <div class="setrow"><div><div class="lab">${t('set_save_pw')}</div><div class="desc">${t('set_save_pw_desc')}</div></div>${tog('save_passwords',s.save_passwords)}</div>
      <div class="setrow"><div><div class="lab">${t('set_offer_pw')}</div><div class="desc">${t('set_offer_pw_desc')}</div></div>${tog('offer_save_password',s.offer_save_password)}</div>
      <div class="setrow"><div><div class="lab">${t('set_autofill')}</div><div class="desc">${t('set_autofill_desc')}</div></div>${tog('autofill_logins',s.autofill_logins)}</div>
      <div class="setrow"><div><div class="lab">${t('set_persist')}</div><div class="desc">${t('set_persist_desc')}</div></div>${tog('persist_logins',s.persist_logins)}</div>
      <div class="setrow"><div><div class="lab">${t('set_restore')}</div><div class="desc">${t('set_restore_desc')}</div></div>${tog('restore_session',s.restore_session)}</div>
      <div class="setrow"><div><div class="lab">${t('set_ask_close')}</div><div class="desc">${t('set_ask_close_desc')}</div></div>${tog('ask_before_closing_tabs',s.ask_before_closing_tabs)}</div>
      <div class="setrow"><div><div class="lab">${t('set_bm_bar')}</div><div class="desc">${t('set_bm_bar_desc')}</div></div>${tog('show_bookmark_bar',s.show_bookmark_bar)}</div>
      <div class="setrow"><div><div class="lab">${t('set_clear_exit')}</div><div class="desc">${t('set_clear_exit_desc')}</div></div>${tog('clear_data_on_exit',s.clear_data_on_exit)}</div>
    </div>
  </div>`;
}

function render(){
  if(state.settings&&state.settings.accent){
    document.documentElement.style.setProperty('--accent',state.settings.accent);
  }
  syncLang();
  applyTheme();
  $('content').innerHTML=renderSettings();
}

window.__gitsurfSetState=function(s){state=Object.assign(state,s||{});render()};
syncLang();
send('refresh_state');
