let state={profiles:[],settings:{}};
function send(action,value){window.ipc.postMessage(JSON.stringify({action,value:value==null?null:String(value)}))}
function mi(icon,label,fn){return `<button class="mi" onclick="${fn}"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${icon}</svg>${label}</button>`}
function head(label){return `<div class="mi-head">${label}</div>`}
function esc(s){return String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]))}
const close="send('toggle_menu')";
const act=(a,v)=>v?`send('${a}','${v}')`:`send('${a}')`;
let lastLang='';
function newProfile(){gitsurfPrompt(t('new_profile_ph'),'',v=>{if(v&&v.trim())send('create_profile',v.trim())})}
function renderProfiles(){
  const el=document.getElementById('mprof');if(!el)return;
  const profs=state.profiles||[];
  el.innerHTML=head(t('profiles'))+profs.map(p=>mi('<circle cx="12" cy="8" r="4"/><path d="M4 21c0-4 3.6-6 8-6s8 2 8 6"/>',esc(p.name)+(p.current?t('profile_cur'):''),`send('new_window_profile','${p.id}');${close}`)).join('')+mi('<path d="M12 5v14M5 12h14"/>',t('new_profile'),`newProfile();${close}`);
}
function renderMenu(){
  document.getElementById('m').innerHTML=[
    head(t('nav')),
    mi('<path d="M12 5v14M5 12h14"/>',t('new_tab'),`${act('new_tab')};${close}`),
    mi('<rect x="4" y="4" width="16" height="16" rx="2"/><path d="M4 9h16"/>',t('new_window'),`${act('new_window')};${close}`),
    mi('<path d="M12 3l8 4v5c0 5-3.5 8-8 9-4.5-1-8-4-8-9V7l8-4z"/><path d="M9 12l2 2 4-4"/>',t('new_window_private'),`${act('new_window_private')};${close}`),
    mi('<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a15 15 0 0 1 0 18M12 3a15 15 0 0 0 0 18"/>',t('default_browser'),`${act('open_default_apps')};${close}`),
    '<div id="mprof"></div>',
    mi('<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 3"/>',t('history'),`${act('open_panel','history')};${close}`),
    mi('<path d="M6 3h12v18l-6-4-6 4V3z"/>',t('bookmarks'),`${act('open_panel','bookmarks')};${close}`),
    mi('<rect x="4" y="10" width="16" height="11" rx="2"/><path d="M8 10V7a4 4 0 0 1 8 0v3"/>',t('passwords'),`${act('open_panel','passwords')};${close}`),
    mi('<path d="M12 4v11m0 0l-4-4m4 4l4-4"/><path d="M4 19h16"/>',t('downloads'),`${act('downloads_tab')};${close}`),
    mi('<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M10 9l5 3-5 3V9z"/>',t('videos_dl'),`${act('open_panel','videos_dl')};${close}`),
    '<div class="mi-sep"></div>',
    head(t('security')),
    mi('<path d="M12 3l8 4v5c0 5-3.5 8-8 9-4.5-1-8-4-8-9V7l8-4z"/>','GitSurf Shield',`${act('open_panel','shield')};${close}`),
    mi('<path d="M14 7l3 3-8 8H6v-3l8-8z"/><path d="M12 5l7 7"/>',t('extensions'),`${act('open_panel','extensions')};${close}`),
    mi('<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 3"/><path d="M10 2h4"/>',t('video_detector'),`${act('open_panel','videos')};${close}`),
    mi('<circle cx="12" cy="12" r="3"/><path d="M19 12a7 7 0 0 0-.1-1.2l2-1.6-2-3.4-2.4 1a7 7 0 0 0-2-1.2L14 3h-4l-.5 2.6a7 7 0 0 0-2 1.2l-2.4-1-2 3.4 2 1.6A7 7 0 0 0 5 12c0 .4 0 .8.1 1.2l-2 1.6 2 3.4 2.4-1a7 7 0 0 0 2 1.2L10 21h4l.5-2.6a7 7 0 0 0 2-1.2l2.4 1 2-3.4-2-1.6c.07-.4.1-.8.1-1.2z"/>',t('settings'),`${act('open_panel','settings')};${close}`),
    '<div class="mi-sep"></div>',
    head(t('info')),
    mi('<circle cx="12" cy="12" r="9"/><path d="M9.5 9a2.5 2.5 0 0 1 5 .3c0 1.7-2.5 2-2.5 3.7"/><path d="M12 17h.01"/>',t('help'),`${act('open_panel','help')};${close}`),
    mi('<circle cx="12" cy="12" r="9"/><path d="M12 8h.01M11 12h1v4h1"/>',t('about'),`${act('open_panel','about')};${close}`),
  ].join('');
  renderProfiles();
}
renderMenu();
window.__gitsurfSetState=function(s){
  state=Object.assign(state,s||{});
  syncLang();
  if(lang()!==lastLang){lastLang=lang();renderMenu()}
  else renderProfiles();
};
syncLang();lastLang=lang();
send('refresh_state');
