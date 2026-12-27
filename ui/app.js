'use strict';
const byId=id=>document.getElementById(id);
const main=byId('main'),modal=byId('modal'),host=window.chrome?.webview;
const appearance=matchMedia('(prefers-color-scheme: dark)');
const localeNames={en:'English',ru:'Русский',de:'Deutsch',es:'Español',fr:'Français','pt-BR':'Português (Brasil)','zh-CN':'简体中文',ja:'日本語',ko:'한국어',vi:'Tiếng Việt'};
const autoLanguage=Object.keys(localeNames).find(l=>l.split('-')[0]===navigator.language.split('-')[0])||'en';
const routes=['home','area','pen','filters','profiles','diagnostics','settings'];
const keywords={
 area:['tablet','display','sensitivity','rotate','limit','lock','timeout'],
 pen:['curve','buttons','tip','threshold','aux','test','pressure'],
 profiles:['switch','app','import','export'],diagnostics:['breakdown','stress','tester','integrity','logs','packets','hz','models'],
 settings:['updates','safe','channel','previous','automatic','theme','language','startup','advanced'],home:['enabled','mode','connect','rescan'],
 filters:['plugins','sync','smooth','deadzone','interpolate']
};
const icons={
 home:'M3 10 12 3 21 10V20H15V14H9V20H3Z',
 area:'M3 9V4H8 M16 4H21V9 M3 15V20H8 M16 20H21V15 M8 8H16V16H8Z',
 pen:'M4 20 5 15 17 3Q18 2 19 3L21 5Q22 6 21 7L9 19Z M15 5 19 9 M5 15 9 19',
 profiles:'M3 5H10L12 8H21V20H3Z M3 11H21',
 filters:'M3 6H7 M11 6H21 M3 12H13 M17 12H21 M3 18H7 M11 18H21 M7 6a2 2 0 1 0 4 0a2 2 0 1 0-4 0 M13 12a2 2 0 1 0 4 0a2 2 0 1 0-4 0 M7 18a2 2 0 1 0 4 0a2 2 0 1 0-4 0',
 diagnostics:'M2 12H7L10 4 14 20 17 12H22',
 settings:'M9 5 10 2H14L15 5 17 6 20 6 22 10 20 12 20 14 21 17 18 20 15 19 13 22H10L9 19 7 18 4 18 2 14 4 12 4 10 3 7 6 4Z M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0',
 search:'M3 10a7 7 0 1 0 14 0a7 7 0 1 0-14 0 M15 15 21 21',
 rescan:'M4 10A8 8 0 0 1 18 7L21 10 M21 4V10H15 M20 14A8 8 0 0 1 6 17L3 14 M3 20V14H9',
 favorite:'M12 3 15 9 22 10 17 15 18 22 12 18 6 22 7 15 2 10 9 9Z',
 undo:'M9 4 3 10 9 16 M4 10H15Q21 10 21 16V19',
 redo:'M15 4 21 10 15 16 M20 10H9Q3 10 3 16V19',
 cancel:'M5 5 19 19 M5 19 19 5',
 apply:'M4 12 10 18 20 6',
 next:'M5 12H19 M13 6 19 12 13 18',
 up:'M6 15 12 9 18 15',down:'M6 9 12 15 18 9',
 delete:'M4 6H20 M9 6V3H15V6 M6 6 7 21H17L18 6 M10 10V17 M14 10V17',
 duplicate:'M8 8H20V20H8Z M4 16V4H16',
 import:'M12 3V16 M6 10 12 16 18 10 M4 17V21H20V17',
 export:'M12 16V3 M6 9 12 3 18 9 M4 17V21H20V17',
 absolute:'M12 3V7 M12 17V21 M3 12H7 M17 12H21 M5 12A7 7 0 1 0 19 12A7 7 0 1 0 5 12 M11 12H13',
 relative:'M3 12H21 M16 7 21 12 16 17 M8 7 3 12 8 17',
 add:'M5 12H19 M12 5V19'
};
icons.ink=icons.pen;
const icon=id=>icons[id]?'<svg aria-hidden="true" class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="'+icons[id]+'"/></svg>':'';
const esc=s=>String(s??'').replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;').replaceAll("'","&#39;");
const clone=x=>JSON.parse(JSON.stringify(x));
const clamp=(v,min,max)=>Math.min(max,Math.max(min,v));
const round=v=>Math.round(v*100)/100;
let statusData,config,baseline,revision,lang=autoLanguage,route='home',dirty=false,historyBack=[],historyNext=[],drag=null,busy=false;
let noticeTimer,statusPending=0,selected=0,lastLayout;
const t=k=>languages[lang][k]??languages.en[k]??k;
const number=n=>(+n).toLocaleString(lang,{maximumFractionDigits:2});
const countDevices=n=>number(n)+' '+t(new Intl.PluralRules(lang).select(n));
const profile=()=>config.profiles.find(p=>p.name===config.active)||config.profiles[0];
function device(){
 const list=statusData.devices;
 return list[selected]?.name===profile().device?list[selected]:list.find(d=>d.name===profile().device)||(profile().device?null:list[selected]||list[0]);
}
function appearanceChange(){
 const theme=config?.theme||'system';
 document.documentElement.classList.toggle('dark',theme==='dark'||(theme==='system'&&appearance.matches));
}
appearance.addEventListener('change',appearanceChange);
function notify(message,persistent=false){
 const target=byId('toast');
 target.textContent=message;
 target.hidden=false;
 clearTimeout(noticeTimer);
 if(!persistent)noticeTimer=setTimeout(()=>target.hidden=true,2400);
}
const configWrites=['save','import','profile','restore','previous','safe-mode'];
function command(cmd,args={}){
 if(!host)return notify(t('offline'),true);
 if(cmd==='status'){
  statusPending=Date.now();
  if(statusData&&!Object.hasOwn(args,'revision'))args.revision=statusData.revision;
 }
 if(configWrites.includes(cmd)){
  if(busy)return;
  busy=true;
  byId('shell').inert=true;
  document.querySelector('aside').inert=true;
 }
 host.postMessage(JSON.stringify({cmd,...args}));
}
function accept(data){
 baseline=data.config;
 if(!matchesRelease(releaseInfo,baseline.updates))clearRelease();
 else if(baseline.updates.notifications===false)hideUpdate();
 config=clone(baseline);
 revision=data.revision;
 historyBack=[];historyNext=[];dirty=false;command('dirty',{value:false});
}
function checkpoint(){
 historyBack.push(clone(config));
 if(historyBack.length>50)historyBack.shift();
 historyNext=[];
}
function modified(){
 const old=dirty;
 dirty=JSON.stringify(config)!==JSON.stringify(baseline);
 if(dirty!==old)command('dirty',{value:dirty});
 actions();
}
function edit(fn){
 checkpoint();fn();modified();render();
}
function save(){
 if(revision!==statusData.revision)return notify(t('conflict'));
 command('save',{revision,config});
}
function layoutFingerprint(s){
 return JSON.stringify([s.running,s.safe,s.locked,s.shortcut_error,s.startup,s.hid_count,s.monitors,s.devices.map(d=>[d.name,d.active,d.error,d.profile])]);
}
function receive({ok,cmd,data,error,op}){
 if(cmd==='progress')return progress(data.progress,data.total,data.phase);
 if(cmd==='service')return handleService(op,ok,data,error);
 if(cmd==='status')statusPending=0;
 if(configWrites.includes(cmd)){
  busy=false;
  byId('shell').inert=false;
  document.querySelector('aside').inert=false;
 }
 if(!ok){
  if(cmd==='analyze'){stopProbe();render()}
  if(error==='Game locked')return notify(t('lockGame'));
  if(error==='Session ended')return notify(t('noInput'));
  if(modal.open&&byId('deviceError')){byId('deviceError').textContent=t('error')+' · '+error;return}
  if(!statusData)main.textContent=t('offline');
  if(cmd==='startup')render();
  return notify(t('error')+' · '+error);
 }
 if(cmd==='preview-import'&&(!importFile||dirty||data.revision!==importFile.revision)){
  importFile=null;return notify(t('conflict'));
 }
 if(['analyze','conflicts','closing','validate-profile','history','preview-import'].includes(cmd))return handleTools(cmd,data);
 if(cmd==='record'){
  notify(t('capture'));
  const index=data.device;
  setTimeout(()=>command('capture',{device:index,model:data.model}),2000);return
 }
 if(cmd==='add-device'){modal.close();notify(t('saved'))}
 if(cmd==='capture')data=JSON.stringify(data);
 if(cmd==='diagnostics')data=diagnosticExport(data);
 if(cmd==='export'||cmd==='diagnostics'||cmd==='capture'){
  return exportData(cmd,data);
 }
 if(cmd==='status'&&!data.config){
  if(!statusData||data.revision!==statusData.revision)return;
  data.config=statusData.config;
 }
 data.config.updates??={repo:'',beta:false,auto:false,sync:false};
 const first=!statusData;
 startExtras(data,first);
 const layout=layoutFingerprint(data);
 const refresh=first||layout!==lastLayout||!!data.packs;
 lastLayout=layout;
 const changed=!first&&data.revision!==statusData.revision;
 statusData=data;
 if(first||configWrites.includes(cmd)||(changed&&!dirty&&!drag)){
  accept(data);render();
  if(cmd==='save'||cmd==='import')notify(t('saved'));
 }else{
  if(changed)notify(t('conflict'));
  if(!drag&&(refresh||cmd==='detect'||changed))render();
  else live();
 }
 if(first||cmd==='detect')command('conflicts');
 if(first&&config.welcome)wizard(1);
 if(modal.open&&byId('wizard-status'))byId('wizard-status').innerHTML=wizardStatus();
 if(cmd==='detect')notify(t(statusData.devices.length?'connected':'no'));
 if(calibration)collectBounds();
}
function button(action,key,cls='',img=key,disabled=false){
 const active=cls.includes('active');
 const current=action.startsWith('go:')&&active?' aria-current="page"':'';
 const pressed=/^(mode|star):/.test(action)?' aria-pressed="'+active+'"':'';
 const hint=action.startsWith('mode:')?t(key+'Help'):t(key)+({search:' · Ctrl+K',apply:' · Ctrl+S',undo:' · Ctrl+Z',redo:' · Ctrl+Y'}[action]||'');
 return '<button data-act="'+action+'" class="'+cls+'" '+(disabled?'disabled':'')+current+pressed+' title="'+esc(hint)+'" aria-label="'+esc(t(key))+'">'+icon(img)+(cls.includes('icon')?'':'<span>'+esc(t(key))+'</span>')+'</button>';
}
const tool=(a,k,off)=>button(a,k,'flat icon',k,off);
const wrap=(label,content)=>'<label>'+esc(label)+content+'</label>';
const option=(v,label,chosen)=>'<option value="'+esc(v)+'" '+(chosen===v?'selected':'')+'>'+esc(label)+'</option>';
const select=(key,path,value,options)=>wrap(t(key),'<select data-path="'+path+'">'+options.map(o=>option(o[0],o[1],value)).join('')+'</select>');
const toggle=(key,path,value)=>'<label class="check"><span>'+esc(t(key))+'</span><input type="checkbox" data-path="'+path+'" '+(value?'checked':'')+'></label>';
const numeric=(label,path,value,min,max,step='any')=>wrap(label,'<input type="number" step="'+step+'" min="'+min+'" max="'+max+'" required data-path="'+path+'" value="'+value+'">');
const textBox=(key,path,value,placeholder='')=>wrap(t(key),'<input type="text" maxlength="80" data-path="'+path+'" value="'+esc(value)+'" placeholder="'+esc(placeholder)+'">');
const card=(content,cls='')=>'<section class="card stack '+cls+'">'+content+'</section>';
const statusDot=active=>'<i class="dot '+(active?'on':'')+'"></i>';
const dim=(w,h,unit)=>number(w)+' × '+number(h)+' '+t(unit);
const heading=(label,extra='')=>'<div class="heading"><h2>'+esc(label)+'</h2>'+extra+'</div>';
function chooseProfile(){
 return select('profile','active',config.active,config.profiles.map(p=>[p.name,p.name]));
}
function modeOptions(){
 return '<div class="row mode">'+['absolute','relative','ink'].map(m=>button('mode:'+m,m,profile().mode===m?'active':'')).join('')+'</div>';
}
function render(){
 if(!config)return;
 const focusPath=document.activeElement?.dataset.path,focusAction=document.activeElement?.dataset.act;
 const focusArea=document.activeElement?.closest('main,nav,header,#actions');
 const ui=config.language;
 lang=Object.hasOwn(languages,ui)?ui:autoLanguage;
 document.documentElement.lang=lang;
 appearanceChange();
 byId('menu').innerHTML=routes.map(page=>(page==='diagnostics'?'<hr>':'')+button('go:'+page,page,'flat '+(page===route?'active':''))).join('');
 byId('foot').innerHTML='<div>'+statusDot(statusData.running)+'<span>'+t(statusData.running?'online':'offline')+'</span></div><small>Tabbi '+esc(statusData.version)+'</small>';
 byId('head').innerHTML='<h1>'+t(route)+'</h1><div class="row">'+(isProfileRoute()?'<button class="pill hide-sm" data-act="go:profiles">'+esc(profile().name)+'</button>':'')+
 button('search','search','flat icon')+tool('detect','rescan')+'</div>';
 main.innerHTML=(statusData.safe?card('<strong>'+t('safe')+'</strong><small>'+t('safeHint')+'</small>'+button('restoreLast','previous','','undo',dirty)):'')+(statusData.locked?card(t('lockGame')):'')+(statusData.shortcut_error?card(t('keyBusy')):'')+({home,area,pen,filters,profiles,settings,diagnostics})[route]();
 const comparison=byId('comparisonVersion');
 if(comparison)comparison.textContent=stressBefore.version;
 actions();live();progress(0,0);
 if(focusArea&&(focusPath||focusAction)){
  const selector=focusPath?'[data-path="'+CSS.escape(focusPath)+'"]':'[data-act="'+CSS.escape(focusAction)+'"]';
  focusArea.querySelector(selector)?.focus({preventScroll:true});
 }
}
const isProfileRoute=()=>['area','pen','filters'].includes(route);
function actions(){
 byId('actions').innerHTML=dirty||historyNext.length?'<div class="split"><div class="buttons">'+tool('undo','undo',!historyBack.length)+tool('redo','redo',!historyNext.length)+'</div><div class="buttons">'+button('discard','discard','flat')+button('apply','apply','primary','apply',!dirty||revision!==statusData.revision)+'</div></div>':'';
}
function home(){
 const d=statusData.devices[selected]||statusData.devices[0],ok=d?.active;
 const hero='<div class="card hero"><div class="stack"><div class="tag">'+statusDot(ok)+t(d?ok?'connected':'error':'no')+'</div><h2>'+esc(d?.name||t('connect'))+'</h2><p>'+
 (d?esc(d.error||dim(d.width,d.height,'mm')+' · '+t('profile')+' '+d.profile):t('help'))+'</p>'+
 (d?button('go:diagnostics','diagnostics','primary'):button('detect','rescan','primary'))+'</div>'+byId('tablet-art').innerHTML+'</div>';
 const shortcuts=[
  ['area',profile().monitor||t('display')+' · '+t('all')],
  ['pen',t('threshold')+' · '+number(profile().threshold)+'%'],
  ['filters',profile().bypass?t('off'):profile().filters.filter(f=>f.enabled).map(f=>t(f.kind)).join(' · ')||t('off')]
 ];
 return conflictCard()+deviceChoice()+hero+card('<div class="split"><h2>'+t('mode')+'</h2>'+toggle('enabled','enabled',config.enabled)+'</div>'+modeOptions()+
 '<div class="split"><div class="grow">'+chooseProfile()+'</div><div style="align-self:end">'+button('go:profiles','profiles','flat')+'</div></div>'+competitiveInfo(profile()))+
 '<div class="grid3">'+shortcuts.map(([key,sub])=>'<button class="card tile" data-act="go:'+key+'"><span class="split">'+icon(key)+icon('next')+'</span><h3>'+t(key)+'</h3><small>'+esc(sub)+'</small></button>').join('')+'</div>';
}

function monitorChoice(){
 const opts=statusData.monitors.map(m=>[m.name,m.name+' · '+dim(m.w,m.h,'px')]);
 const name=profile().monitor;
 if(name&&!opts.some(o=>o[0]===name))opts.push([name,name]);
 return select('display','p.monitor',name,[['',t('all')],...opts]);
}
function deviceChoice(){
 const opts=statusData.devices.map((d,i)=>[i.toString(),d.name]);
 return opts.length>1?select('device','selected',String(selected),opts):'';
}
function extent(type){
 if(type==='tablet'){
  const d=device();
  return d?{x:0,y:0,w:d.width,h:d.height}:null;
 }
 const list=statusData.monitors;
 const single=list.find(m=>m.name===profile().monitor);
 if(single)return single;
 if(profile().monitor&&list.some(m=>m.primary))return list.find(m=>m.primary);
 if(!list.length)return null;
 const x=Math.min(...list.map(m=>m.x)),y=Math.min(...list.map(m=>m.y));
 return {x,y,w:Math.max(...list.map(m=>m.x+m.w))-x,h:Math.max(...list.map(m=>m.y+m.h))-y};
}
function region(type){
 const bounds=extent(type);
 const current=profile()[type];
 const f=profile().anchor;
 if(type==='display'&&bounds&&f?.w&&current.w){
  return {x:bounds.x+(current.x-f.x)*bounds.w/f.w,y:bounds.y+(current.y-f.y)*bounds.h/f.h,w:current.w*bounds.w/f.w,h:current.h*bounds.h/f.h};
 }
 return current.w&&current.h?current:bounds||current;
}
const previewW=330,previewH=190;
const zoom={tablet:1,display:1};
const anglePath=type=>type==='tablet'?'rotation':'display_rotation';
const angleOf=type=>profile()[anglePath(type)]||0;
const linked=type=>profile()[type+'_ratio']||profile().lock_aspect;
const precise=v=>Math.round(v*1e6)/1e6;
const centre=(r,key)=>r[key]+r[key==='x'?'w':'h']/2;
const shown=(r,key)=>precise(key==='x'||key==='y'?centre(r,key):r[key]);
function numericArea(type,key,v){
 const a={...region(type)},cx=centre(a,'x'),cy=centre(a,'y');
 if(key==='x'||key==='y')a[key]=v-a[key==='x'?'w':'h']/2;
 else{
  if(!v)return {x:0,y:0,w:0,h:0};
  if(linked(type)&&a.w&&a.h){
   if(key==='w')a.h*=v/a.w;else a.w*=v/a.h;
  }
  a[key]=v;
  if(!a.h)a.h=a.w;
  if(!a.w)a.w=a.h;
  a.x=cx-a.w/2;a.y=cy-a.h/2;
 }
 if(type==='tablet'){a.x=Math.max(0,a.x);a.y=Math.max(0,a.y)}
 return {x:a.x,y:a.y,w:a.w,h:a.h};
}
function view(type,a=region(type),angle=angleOf(type)){
 const bounds=extent(type);
 if(!bounds?.w||!bounds.h)return '<div class="standby">'+icon('area')+'<p>'+t(type==='tablet'?'no':'auto')+'</p></div>';
 const s=Math.min((previewW-46)/bounds.w,(previewH-46)/bounds.h)*zoom[type];
 const cx=centre(a,'x'),cy=centre(a,'y');
 const focus=zoom[type]>1?(drag?.type===type?drag.start:a):bounds;
 const ox=previewW/2-centre(focus,'x')*s,oy=previewH/2-centre(focus,'y')*s;
 const box=r=>'x="'+(ox+r.x*s)+'" y="'+(oy+r.y*s)+'" width="'+(s*r.w)+'" height="'+(s*r.h)+'"';
 const surfaces=type==='tablet'||profile().monitor?[bounds]:statusData.monitors;
 const x=ox+cx*s,y=oy+cy*s,w=a.w*s/2,h=a.h*s/2;
 let crop='';
 if(profile().lock_aspect&&type==='tablet'){
  const b=region('display');
  if(b.w&&b.h){
   const w=Math.min(a.w,a.h*b.w/b.h),h=Math.min(a.h,a.w*b.h/b.w);
   crop='<rect '+box({x:cx-w/2,y:cy-h/2,w,h})+' fill="currentColor" fill-opacity=".12" stroke="currentColor" stroke-dasharray="4 3" pointer-events="none"/>';
  }
 }
 const grips=[[1,1],[-1,-1],[-1,1],[1,-1],[0,1],[0,-1],[1,0],[-1,0]].map(([i,j],n)=>
 '<circle class="'+(n?'grip':'corner')+'" data-handle="'+i+','+j+'" cx="'+(x+i*w)+'" cy="'+(y+j*h)+'" r="4.3" stroke="var(--paper)" stroke-width="1.5" fill="currentColor"/>').join('');
 return '<svg class="preview" aria-label="'+t(type)+'" data-type="'+type+'" data-ratio="'+s+'" viewBox="0 0 '+previewW+' '+previewH+'">'+
 surfaces.map(r=>'<rect '+box(r)+' rx="3" fill="var(--paper)" stroke="var(--sub)" stroke-opacity=".6"><title>'+esc(r.name||device()?.name)+'</title></rect>').join('')+
 '<g transform="rotate('+angle+' '+x+' '+y+')"><rect class="area" '+box(a)+' rx="2" stroke="currentColor" stroke-width="1.5" fill="currentColor" fill-opacity=".17"/>'+crop+
 '<path d="M'+x+' '+(y-h)+'v-14" stroke="currentColor"/><circle class="turn" cx="'+x+'" cy="'+(y-h-14)+'" r="5" stroke="currentColor" stroke-width="2" fill="var(--paper)"/>'+grips+'</g>'+
 (type==='tablet'?'<circle id="live-pen" data-x="'+ox+'" data-y="'+oy+'" data-s="'+s+'" r="3" fill="var(--green)" stroke="var(--paper)" pointer-events="none" opacity="0"/>':'')+'</svg>';
}
function penPosition(){
 const pt=byId('live-pen'),d=device();
 if(!pt)return;
 pt.setAttribute('opacity',d?.active&&d.packets?'1':'0');
 if(d){pt.setAttribute('cx',+pt.dataset.x+d.width*d.x*pt.dataset.s);pt.setAttribute('cy',+pt.dataset.y+d.height*d.y*pt.dataset.s)}
}
function regionCard(type){
 const tablet=type==='tablet',a=region(type),unit=tablet?'mm':'px',p=profile(),d=device();
 const xMax=tablet?5000:100000,min=tablet?0:-100000;
 const path='p.'+type+'.';
 return card(heading(t(type)+' · '+t(unit),button('reset:'+type,'reset','flat',''))+
 (tablet&&d?'<small>'+esc(d.name)+' · '+dim(d.width,d.height,unit)+'</small>':tablet?'':monitorChoice())+
 '<div id="view-'+type+'">'+view(type)+'</div><div class="buttons">'+button('centre:'+type,'centre','','',!extent(type))+
 button('out:'+type,'−','flat','',zoom[type]<=.5)+number(zoom[type])+'×'+button('in:'+type,'+','flat','',zoom[type]>=8)+'</div><div class="grid4">'+
 numeric(t('width'),path+'w',shown(a,'w'),0,xMax)+numeric(t('height'),path+'h',shown(a,'h'),0,xMax)+numeric('X',path+'x',shown(a,'x'),min,xMax)+numeric('Y',path+'y',shown(a,'y'),min,xMax)+'</div><small>'+t('centres')+'</small>'+
 numeric(t('rotate')+' °','p.'+anglePath(type),angleOf(type),-360,360)+toggle('lock','p.'+type+'_ratio',!!p[type+'_ratio']));
}
function area(){
 const p=profile();
 const unit=t('px')+'/'+t('mm');
 if(p.mode==='relative')return card(heading(t('sensitivity'))+
 '<div class="grid">'+numeric('X · '+unit,'p.sensitivity_x',p.sensitivity_x,.01,1000)+numeric('Y · '+unit,'p.sensitivity_y',p.sensitivity_y,.01,1000)+
 numeric(t('rotate')+' °','p.rotation',p.rotation,-360,360)+numeric(t('timeout')+' · '+t('ms'),'p.reset_ms',p.reset_ms,1,10000,1)+'</div>');
 return deviceChoice()+'<div class="grid">'+regionCard('tablet')+regionCard('display')+'</div>'+
 card(toggle('fitDisplay','p.lock_aspect',p.lock_aspect)+toggle('limit','p.limit',p.limit)+
 toggle('clip','p.clip',p.clip!==false)+(device()?'<div class="buttons">'+button('calibrate','calibrate','','area',!device().active)+(device().max_x&&device().max_y?button('raw',/wacom/i.test(device().name)?'Wacom ↔ mm':'raw','',''):'')+'</div>':''))+library();
}
function updatePreview(type){
 byId('view-'+type).innerHTML=view(type);
 if(type==='display'&&profile().lock_aspect)byId('view-tablet').innerHTML=view('tablet');
 const r=region(type);
 for(const k of ['x','y','w','h'])main.querySelector('[data-path="p.'+type+'.'+k+'"]').value=shown(r,k);
 main.querySelector('[data-path="p.'+anglePath(type)+'"]').value=angleOf(type);
 penPosition();
}
function dragBegin(e){
 const svg=e.target.closest('svg.preview');
 if(!svg||e.button!==0||!e.target.matches('.area,.corner,.turn,.grip'))return;
 const type=svg.dataset.type,start=region(type);
 const box=svg.getBoundingClientRect(),ratio=previewW/box.width/Number(svg.dataset.ratio);
 const c=svg.querySelector('.area').getBoundingClientRect();
 const cx=c.x+c.width/2,cy=c.y+c.height/2;
 const angle=angleOf(type);
 drag={type,start,angle,cx,cy,turn:e.target.matches('.turn'),initial:Math.atan2(e.clientY-cy,e.clientX-cx),
 handle:e.target.dataset.handle?.split(',').map(Number),x:e.clientX,y:e.clientY,ratio,changed:false,id:e.pointerId};
 main.setPointerCapture(e.pointerId);
 e.preventDefault();
}
function dragMove(e){
 if(!drag||drag.id!==e.pointerId)return;
 const {type,start,ratio,angle,handle}=drag,bounds=extent(type);
 if(!bounds)return;
 const dx=(e.clientX-drag.x)*ratio,dy=(e.clientY-drag.y)*ratio;
 const {x,y,w,h}=start;
 const r={x,y,w,h};
 if(!drag.changed)checkpoint();
 drag.changed=true;
 if(drag.turn){
  const turn=Math.atan2(e.clientY-drag.cy,e.clientX-drag.cx)-drag.initial;
  profile()[anglePath(type)]=precise(((angle+turn*180/Math.PI)%360+540)%360-180);
 }else{
  if(handle){
   const [u,v]=handle,theta=angle*Math.PI/180,c=Math.cos(theta),s=Math.sin(theta);
   r.w=Math.max(.001,w+u*(dx*c+dy*s));r.h=Math.max(.001,h+v*(dy*c-dx*s));
   if(linked(type)){
    const factor=Math.max(.001/Math.min(w,h),!u||v&&Math.abs(r.h/h-1)>Math.abs(r.w/w-1)?r.h/h:r.w/w);
    r.w=w*factor;r.h=h*factor;
   }
   const a=u*(r.w-w)/2,b=v*(r.h-h)/2;
   r.x=x+(w-r.w)/2+a*c-b*s;r.y=y+(h-r.h)/2+a*s+b*c;
  }else{r.x+=dx;r.y+=dy}
  if(r.w>bounds.w+.000001||r.h>bounds.h+.000001)return;
  r.x=clamp(r.x,bounds.x,bounds.x+Math.max(0,bounds.w-r.w));
  r.y=clamp(r.y,bounds.y,bounds.y+Math.max(0,bounds.h-r.h));
  profile()[type]=r;
  if(type==='display')profile().anchor=screenAnchor();
 }
 updatePreview(type);
}
main.addEventListener('pointerdown',dragBegin);
main.addEventListener('pointermove',dragMove);
main.addEventListener('lostpointercapture',()=>{
 if(!drag)return;
 const changed=drag.changed;drag=null;
 if(changed)modified();
 render();
});
function slider(label,path,value,min=0,max=100,step=1,unit='%',div=1){
 return '<label><span class="split"><span>'+esc(label)+'</span><span class="value" data-unit="'+esc(unit)+'" data-div="'+div+'">'+number(value/div)+unit+'</span></span><input type="range" min="'+min+'" max="'+max+'" step="'+step+'" value="'+value+'" data-path="'+path+'"></label>';
}
function curvePlot(curve){
 const x=i=>20+i*65,y=v=>148-v*132;
 return '<svg class="chart" viewBox="0 0 300 164"><path d="M20 148V16M85 148V16M150 148V16M215 148V16M280 148V16M20 16H280M20 49H280M20 82H280M20 115H280M20 148H280" stroke="var(--line)"/><path d="M20 148 280 16" stroke="var(--sub)" stroke-dasharray="4 5" opacity=".6"/><polyline fill="none" stroke="currentColor" stroke-width="3" points="'+curve.map((v,i)=>x(i)+','+y(v)).join(' ')+'"/>'+
 curve.map((v,i)=>'<circle cx="'+x(i)+'" cy="'+y(v)+'" r="5" fill="currentColor"/>').join('')+'<circle id="pressure-dot" r="6" fill="var(--green)" stroke="var(--paper)" stroke-width="2" opacity="0"/></svg>';
}
function vkLabel(value){
 const vk=Number(value.slice(4));
 if((vk>=48&&vk<=57)||(vk>=65&&vk<=90))return String.fromCharCode(vk);
 if(vk>=112&&vk<=135)return 'F'+(vk-111);
 return ({8:'⌫',9:'⇥',13:'↵',16:'Shift',17:'Ctrl',18:'Alt',32:'␣',37:'←',38:'↑',39:'→',40:'↓'})[vk]||'VK '+vk;
}
function binding(key,path,value=''){
 const values=['','left','right','middle','back','forward'];
 const choices=values.map(v=>[v,t(v||'none')]);
 if(value.startsWith('key:'))choices.push([value,vkLabel(value)]);
 choices.push(['capture',t('key')+'…']);
 return select(key,path,value,choices);
}
function pen(){
 const p=profile(),d=device();
 const curve=d?.max_pressure===1?'':card(heading(t('curve'),button('reset:curve','reset','flat',''))+'<div id="plot">'+curvePlot(p.curve)+'</div>'+
 [1,2,3].map(i=>slider(number(i*25)+'%','p.curve.'+i,round(100*p.curve[i]))).join(''));
 const test=card(heading(t('test'))+'<div id="live"></div>'+slider(t('threshold'),'p.threshold',p.threshold,0,100,.1)+binding('tip','p.tip',p.tip));
 const bindGroup=(key,count)=>count?card(heading(t(key))+'<div class="grid3">'+Array.from({length:count},(_,i)=>binding('#'+(i+1),'p.'+key+'.'+i,p[key][i])).join('')+'</div>'):'';
 return deviceChoice()+'<div class="grid">'+curve+test+'</div>'+bindGroup('buttons',d?d.pen_buttons:p.buttons.length)+bindGroup('aux',d?d.aux_buttons:p.aux.length);
}
function filters(){
 const p=profile(),list=p.filters;
 return deviceChoice()+(config.advanced?helper():'')+card(toggle('bypass','p.bypass',!!p.bypass)+'<small>'+t('filterHelp')+'</small>'+(!p.bypass&&(p.filters.some(f=>f.enabled)||p.extensions?.some(e=>e.enabled!==false))?'<strong>'+t('filtersOn')+'</strong>':''))+
 list.map((f,i)=>{
  const path='p.filters.'+i+'.';
  const locked=blocked(f,p);
  return card('<div class="split">'+toggle(f.kind,path+'enabled',f.enabled).replace('<input',locked?'<input disabled':'<input')+
   '<div class="buttons">'+(config.advanced?tool('up:'+i,'up',!i)+tool('down:'+i,'down',i===list.length-1):'')+tool('remove:'+i,'delete')+'</div></div>'+
   (locked?'<strong class="danger">'+t('blocked')+'</strong>':'')+(f.plugin?'<small>'+t('unknown')+' · v'+f.plugin.version+'</small>':'')+
   (config.advanced?select('scope',path+'scope',f.scope||'both',['both','hover','drag'].map(k=>[k,t(k)])):'')+stageHelp(f,i));
 }).join('')+
 card(heading(t('add'))+'<div class="buttons">'+['smooth','smooth_ms','deadzone','chatter','interpolate'].map(key=>button('add:'+key,key,'','add',list.length>=12)).join('')+'</div>')+
 (config.advanced?card(heading(t('plugins'),button('catalog','catalog','primary',''))+'<small>'+t('catalogHint')+'</small>'+'<input type="file" id="pluginFile" accept=".json" hidden>'+button('pluginFile','import','','import')+' <small>Tabbi SDK v1 · JSON</small>'):card(button('go:settings','advanced','','settings')))+hostCard()+button('go:diagnostics','analyzer','','diagnostics');
}
function competitiveInfo(p){
 return p.competitive?'<p>'+t('competitiveHelp')+(!p.bypass&&(p.filters.some(f=>f.enabled)||p.extensions?.some(e=>e.enabled!==false))?' <strong>'+t('filtersOn')+'</strong>':'')+'</p>':'';
}
function profiles(){
 const p=profile();
 const options=[...new Set([p.device,...statusData.devices.map(d=>d.name)].filter(Boolean))].map(v=>[v,v]);
 const editing=card(chooseProfile()+'<small>'+t('choose')+' · Ctrl + 1–9</small><div class="grid">'+textBox('name','p.name',p.name)+
 (select('device','p.device',p.device,[['',t('all')],...options])+'</div>'+
 (config.advanced?textBox('app','p.app',p.app,'.exe')+toggle('switch','auto_profile',config.auto_profile):'')+
 toggle('competitive','p.competitive',!!p.competitive))+competitiveInfo(p)+
 '<div class="buttons">'+button('duplicate','duplicate','','duplicate',config.profiles.length>=64)+
 button('delete','delete','danger','delete',config.profiles.length===1)+'</div>');
 const others=config.profiles.map((v,i)=>v===p?'':option(i,v.name,-1)).join('');
 return editing+(others?card(heading(t('copyProfile'))+'<select id="copyFrom">'+others+'</select>'+button('copyProfile','copy')):'')+
 card('<div class="buttons">'+button('share','share')+button('history','history','','',dirty)+'</div>')+card(heading('Tabbi · OpenTabletDriver')+'<input id="file" type="file" accept=".json,application/json" hidden><div class="buttons">'+button('import','import','','import',dirty)+button('export','export','','export',dirty)+'</div>'+(dirty?'<p>'+t('saveFirst')+'</p>':''));
}
function settings(){
 return card('<div class="grid">'+select('language','language',config.language,[['auto',t('auto')],...Object.entries(localeNames)])+
 select('theme','theme',config.theme,['system','light','dark'].map(k=>[k,t(k)]))+'</div><hr>'+
 select('access','level',config.diagnostic?'diagnostic':config.advanced?'advanced':'basic',[['basic',t('basic')],['advanced',t('advanced')],['diagnostic',t('diagnostics')]])+
 (config.advanced?toggle('lockGame','lock_game',!!config.lock_game)+toggle('hotkeys','hotkeys',!!config.hotkeys)+'<small>Ctrl + Alt + 1–9 · '+t('profiles')+'　Ctrl + Alt + P · '+t('tray_pause')+'</small>':'')+toggle('startup','startup',statusData.startup))+
 updateCard()+recoveryCard()+card('<div class="split"><h2>Tabbi '+esc(statusData.version)+'</h2>'+button('setup','start','', 'next')+'</div>');
}
function diagnostics(){
 const actions=button('diagnostics','export','','export')+button('reportInfo','shareReport','','diagnostics',!!serviceBusy);
 if(!config.diagnostic&&!sessionDiagnostics)return card(heading(t('diagnostics'))+'<small>'+t('measureHelp')+'</small><div class="buttons">'+button('openDiag','analyzer','primary','diagnostics')+actions+'</div>');
 return deviceChoice()+conflictCard()+card(heading(t('diagnostics'))+'<div class="buttons">'+actions+'</div>'+
 '<div class="grid3"><div>HID · '+countDevices(statusData.hid_count)+'</div><div>'+t('models')+' · '+number(statusData.models)+'</div><div>'+t('display')+' · '+number(statusData.monitors.length)+'</div></div>'+button('scan','drivers'))+probeCard()+
 (!statusData.devices.length?card(heading(t('no'),button('detect','rescan'))+'<p>'+t('hint')+'</p>'):'')+
 (card(heading('HID · JSON')+'<div class="buttons">'+button('editor','editor','','add',statusData.config.enabled)+button('record','capture','','export',!device())+'</div>'+(statusData.config.enabled?'<p>'+t('disable')+'</p>':'')))+stressCard()+
 '<div id="live" class="stack"></div>'+journalCard();
}
function live(){
 if(route==='area')penPosition();
 const liveView=byId('live');
 if(!liveView)return;
 if(route==='diagnostics'){
  liveView.innerHTML=statusData.devices.map(d=>card(heading(d.name,'<div class="tag">'+statusDot(d.active)+t(d.active?'connected':'error')+'</div>')+
   (d.error?'<p class="danger">'+esc(d.error)+'</p><small>'+t(/SendInput|Inject/.test(d.error)?'outputHelp':'deviceHelp')+'</small>':'')+
   '<div class="row num"><span class="pill">'+number(d.hz)+' '+t('hz')+'</span><span>'+t('packets')+' · '+number(d.packets)+'</span><span>'+t('rejected')+' · '+number(d.rejected)+'</span></div>'+
   (config.advanced?'<small>'+esc(d.parser)+' · '+dim(d.width,d.height,'mm')+' · '+t('pressure')+' '+number(d.max_pressure)+'</small>':''))).join('');
  refreshLogs();
 }else{
  const d=device();
  if(!d){liveView.innerHTML='<p>'+t('no')+'</p>';return;}
  const value=clamp(d.pressure,0,1),i=Math.min(3,Math.floor(value*4)),c=profile().curve;
  const dot=byId('pressure-dot');
  dot?.setAttribute('cx',String(20+260*value));
  dot?.setAttribute('cy',String(148-132*(c[i]+(c[i+1]-c[i])*(4*value-i))));
  dot?.setAttribute('opacity',d.active?'1':'0');
  liveView.innerHTML='<div class="stack num"><p>'+esc(d.name)+'</p><div>'+t('pressure')+' · '+number(value*100)+'%<meter min="0" max="1" value="'+value+'"></meter></div>'+
   '<div>X · '+number(d.x*d.width)+' '+t('mm')+'　Y · '+number(d.y*d.height)+' '+t('mm')+'</div>'+
   (d.has_tilt?'<div>'+t('tilt')+' · '+number(d.tilt_x)+'° / '+number(d.tilt_y)+'°</div>':'')+
   (config.advanced?'<small>'+t('buttons')+' · '+d.buttons+'　'+t('aux')+' · '+d.aux+'</small>':'')+'</div>';
 }
}

let capturePath='',importFile=null,calibration=null;
function dialog(title,content){
 modal.innerHTML='<div class="stack">'+heading(title,tool('close','cancel'))+content+'</div>';
 if(!modal.open)modal.showModal();
}
modal.addEventListener('close',()=>{capturePath='';importFile=null;calibration=null});
function wizardStatus(){
 const d=statusData.devices[0];
 return '<div class="tag">'+statusDot(d?.active)+esc(d?.name||t('no'))+'</div>';
}
function calibrationDialog(){
 if(statusData.config.enabled)return dialog(t('calibrate'),'<p>'+t('disable')+'</p>');
 const d=device();
 if(!d?.active)return;
 calibration={name:d.name,last:d.packets,changed:Date.now(),x0:1,y0:1,x1:0,y1:0};
 dialog(t('calibrate'),'<p>'+t('trace')+'</p><div id="sample" class="standby"></div><small id="sample-note" hidden>'+t('noInput')+'</small>'+button('bounds','done','primary','apply',true));
 collectBounds();
}
function collectBounds(){
 const c=calibration,d=device(),sample=byId('sample');
 if(!sample||!modal.open)return;
 if(!d?.active||d.name!==c.name||statusData.config.enabled){
  calibration=null;modal.close();notify(t('cancel'));return;
 }
 if(d.pressure>0&&d.packets!==c.last){
  const x=clamp(d.x,0,1),y=clamp(d.y,0,1);
  c.x0=Math.min(c.x0,x);c.y0=Math.min(c.y0,y);
  c.x1=Math.max(c.x1,x);c.y1=Math.max(c.y1,y);
 }
 if(c.last!==d.packets)c.changed=Date.now();
 byId('sample-note').hidden=Date.now()-c.changed<4500;
 c.last=d.packets;
 const w=Math.max(0,c.x1-c.x0),h=Math.max(0,c.y1-c.y0);
 const a={x:round(c.x0*d.width),y:round(c.y0*d.height),w:round(w*d.width),h:round(h*d.height)};
 sample.innerHTML='<svg viewBox="0 0 200 112" height="128"><rect width="200" height="112" rx="6" fill="var(--paper)"/><rect x="'+(200*c.x0)+'" y="'+(112*c.y0)+'" width="'+(200*w)+'" height="'+(112*h)+'" fill="currentColor" fill-opacity=".2" stroke="currentColor"/><circle cx="'+(200*d.x)+'" cy="'+(112*d.y)+'" r="3" fill="currentColor"/></svg><strong>'+dim(a.w,a.h,'mm')+'</strong>';
 c.rect=a;
 modal.querySelector('[data-act=bounds]').disabled=a.w<1||a.h<1;
}
function rawDialog(){
 const d=device(),r=region('tablet');
 if(!d?.max_x||!d.max_y)return;
 const field=(k,v,max)=>wrap(k,'<input type="number" id="raw-'+k+'" min="0" max="'+max+'" step="any" value="'+Math.round(v*max)+'" required>');
 dialog((/wacom/i.test(d.name)?'Wacom · ':'')+t('raw')+' · '+d.name,
  '<select id="rawUnits"><option value="device">'+esc(d.name)+' · '+t('lines')+'</option><option value="pct">Huion / XP-Pen · %</option><option value="custom">'+t('raw')+' · X / Y</option></select><div class="grid" id="sourceScale"><label>Max X<input type="number" id="scaleX" value="'+d.max_x+'"></label><label>Max Y<input type="number" id="scaleY" value="'+d.max_y+'"></label></div>'+
  '<small>'+t('lines')+' · X '+number(25.4*d.max_x/d.width)+' LPI · Y '+number(25.4*d.max_y/d.height)+' LPI</small>'+
  '<div class="stack">'+t('horizontal')+'<div class="grid">'+field('X1',r.x/d.width,d.max_x)+field('X2',(r.x+r.w)/d.width,d.max_x)+'</div>'+
  t('vertical')+'<div class="grid">'+field('Y1',r.y/d.height,d.max_y)+field('Y2',(r.y+r.h)/d.height,d.max_y)+'</div><small>'+t('lineHint')+'</small><p id="unit-error"></p></div>'+
  button('convert','done','primary','apply'));
 modal.dataset.device=JSON.stringify([d.name,d.width,d.height,d.max_x,d.max_y]);
 byId('rawUnits').onchange=()=>{
   const unit=byId('rawUnits').value;
   for(const axis of ['X','Y']){
    const el=byId('scale'+axis),prev=+el.value;
    el.value=unit==='pct'?100:axis==='X'?d.max_x:d.max_y;
    el.disabled=unit!=='custom';
    for(const n of [1,2]){const field=byId('raw-'+axis+n);field.value=Number((+field.value*el.value/prev).toFixed(6))}
   }
   convert(false)
 };
 for(const axis of ['X','Y']){byId('scale'+axis).disabled=true;byId('scale'+axis).oninput=()=>convert(false)}
 convert(false);
}
function convert(commit=true){
 const d=device();
 if(!d||JSON.stringify([d.name,d.width,d.height,d.max_x,d.max_y])!==modal.dataset.device){modal.close();return}
 const mx=+byId('scaleX').value,my=+byId('scaleY').value;
 for(const n of [1,2]){byId('raw-X'+n).max=mx;byId('raw-Y'+n).max=my}
 const [x,x2,y,y2]=[...modal.querySelectorAll('[id^="raw-"]')].map(el=>el.validity.valid?el.valueAsNumber:NaN);
 const valid=mx>0&&my>0&&mx<=1e9&&my<=1e9&&x<x2&&y<y2;
 modal.querySelector('[data-act="convert"]').disabled=!valid;
 if(!valid){byId('unit-error').textContent=t('invalid');return}
 const r={x:x*d.width/mx,y:y*d.height/my,w:(x2-x)*d.width/mx,h:(y2-y)*d.height/my};
 byId('unit-error').textContent=precise(r.w)+' × '+precise(r.h)+' '+t('mm')+' · X '+shown(r,'x')+' Y '+shown(r,'y');
 if(commit){modal.close();edit(()=>{profile().tablet=r;profile().lock_aspect=false})}
}
function wizard(step){
 const body=step===1?'<div class="wizard-art">'+byId('tablet-art').innerHTML.replace(/\b(edge|body|screen|pen|ink|shade)\b/g,'wizard-$1')+'</div><div id="wizard-status">'+wizardStatus()+'</div><p>'+t('help')+'</p>':step===2?chooseProfile()+modeOptions()+monitorChoice():
 '<p>'+esc(profile().name)+' · '+t(profile().mode)+'</p><p>'+t('hint')+'</p>'+toggle('enabled','enabled',config.enabled)+
  '<hr><small>'+esc(t('githubChecks'))+'</small>'+networkOptions(config.updates);
 dialog(t('start')+' · '+step+'/3','<div class="progress"><div style="width:'+step*100/3+'%"></div></div>'+body+
 '<div class="split">'+(step===1?button('detect','rescan'):button('wizard:'+(step-1),'back','flat'))+
 (step===3?button('finish','done','primary','apply'):button('wizard:'+(step+1),'next','primary'))+'</div>');
}
function searchResults(q){
 const results=routes.filter(r=>[r,...keywords[r]].some(k=>t(k).toLocaleLowerCase(lang).includes(q.toLocaleLowerCase(lang))));
 results.sort((a,b)=>Number(config.favorites.includes(b))-Number(config.favorites.includes(a)));
 byId('results').innerHTML=results.map(r=>'<div>'+button('go:'+r,r,'flat grow')+
 button('star:'+r,'favorite','icon flat '+(config.favorites.includes(r)?'active':''))+'</div>').join('');
}
function search(){
 dialog(t('search'),'<input type="text" id="query" aria-label="'+t('search')+'" autocomplete="off"><div class="search" id="results"></div>');
 searchResults('');
 byId('query').focus();
}
function navigate(page){
 if(page!=='diagnostics'&&monitoring)stopProbe();
 if(modal.open)modal.close();
 route=page;
 byId('shell').scrollTop=0;render();
}
function undo(redo=false){
 const from=redo?historyNext:historyBack,to=redo?historyBack:historyNext;
 if(!from.length)return;
 to.push(clone(config));config=from.pop();
 modified();render();
}
function dispatch(action){
 const [cmd,arg]=action.split(':'),p=profile(),i=Number(arg),list=p.filters;
 if(workAction(cmd,arg,i)!==false)return;
 switch(cmd){
  case 'go':return navigate(arg);
  case 'openDiag':sessionDiagnostics=true;render();return;
  case 'undo':return undo();
  case 'redo':return undo(true);
  case 'discard':accept(statusData);render();return;
  case 'apply':return save();
  case 'detect':case 'diagnostics':case 'export':return command(cmd);
  case 'search':return search();
  case 'close':modal.close();render();return;
  case 'calibrate':return calibrationDialog();
  case 'bounds':{
   const rect=calibration?.rect;
   modal.close();
   if(rect&&rect.w>=1&&rect.h>=1)edit(()=>p.tablet=rect);
   return;
  }
  case 'centre':{
   const b=extent(arg),{w,h}=region(arg);
   if(b)return edit(()=>{p[arg]={x:b.x+(b.w-w)/2,y:b.y+(b.h-h)/2,w,h};if(arg==='display')p.anchor=screenAnchor()});
   return;
  }
  case 'in':case 'out':zoom[arg]=clamp(zoom[arg]*(cmd==='in'?2:.5),.5,8);return render();
  case 'raw':return rawDialog();
  case 'convert':return convert();
  case 'setup':return wizard(1);
  case 'wizard':return wizard(i);
  case 'finish':
   modal.close();
   if(config.welcome)edit(()=>config.welcome=false);
   return save();
  case 'star':{
   const found=config.favorites.includes(arg);
   edit(()=>config.favorites=found?config.favorites.filter(v=>v!==arg):config.favorites.concat(arg));
   searchResults(byId('query').value);return;
  }
  case 'mode':if(!filterPolicy({...p,mode:arg}))return;edit(()=>{p.mode=arg});if(modal.open)wizard(2);return;
  case 'record':return command('record',{seconds:2,device:statusData.devices.indexOf(device()),model:device()?.name});
  case 'editor':return dialog(t('editor'),'<textarea id="deviceText" spellcheck="false" aria-label="JSON" placeholder="OpenTabletDriver · JSON"></textarea><p id="deviceError"></p><div class="buttons"><input type="file" id="deviceFile" accept=".json" hidden>'+button('deviceFile','import','','import')+button('deviceSave','add','primary','add')+'</div>');
  case 'deviceFile':byId('deviceFile').click();return;
  case 'deviceSave':return command('add-device',{text:byId('deviceText').value});
  case 'pluginFile':byId('pluginFile').click();return;
  case 'catalog':return extensionBrowser();
  case 'install':return modifyAdapter(arg);
  case 'uninstall':return modifyAdapter(null,i);
  case 'source':return command('plugin-source',{index:i});
  case 'param':return resetStage(...arg.split('-').map(Number));
  case 'stageReset':return resetStage(i);
  case 'bank':case 'recall':return compareChain(arg,cmd==='bank');
  case 'exportLogs':return exportData('logs',JSON.stringify({version:statusData.version,dropped:statusData.log_dropped,lines:refreshLogs()},null,2));
  case 'suggest':return propose();
  case 'usePlan':{
   if(pendingPlan?.name!==p.name||pendingPlan.device!==device()?.name)return;
   const choice=pendingPlan.choice;
   if(!choice)return;
   if(choice.length&&p.filters.length>=12)return notify(t('invalid')+' · 12');
   return edit(()=>{
    p.bypass=!choice.length;
    if(choice.length){for(const f of p.filters)f.enabled=false;p.filters.push(...clone(choice))}
   });
  }
  case 'add':return edit(()=>list.push(makeStage(arg,true)));
  case 'remove':return edit(()=>list.splice(i,1));
  case 'up':case 'down':{
   const j=i+(cmd==='up'?-1:1);
   return edit(()=>[list[i],list[j]]=[list[j],list[i]]);
  }
  case 'reset':return edit(()=>p[arg]=arg==='curve'?[0,.25,.5,.75,1]:{w:0,h:0,x:0,y:0});
  case 'duplicate':return edit(()=>{
   let n=2,name;
   do{name=Array.from(p.name).slice(0,74).join('')+' ('+n+')';n++}while(config.profiles.some(it=>it.name===name));
   config.profiles.push({...clone(p),name});config.active=name;
  });
  case 'delete':return edit(()=>{
   config.profiles.splice(config.profiles.indexOf(p),1);
   config.active=config.profiles[0].name;
  });
  case 'import':if(dirty)return notify(t('saveFirst'));byId('file').click();return;
  case 'confirm':{
   const preview=importFile;
   modal.close();if(preview)command('import',preview);return;
  }
  default:return toolAction(cmd,arg,i);
 }
}
document.addEventListener('click',e=>{
 const action=e.target.closest('button')?.dataset.act;
 if(action&&!busy)dispatch(action);
});
function setValue(path,value){
 const keys=path.split('.');
 let target=config;
 if(keys[0]==='p'){target=profile();keys.shift()}
 const field=keys.pop();
 for(const key of keys)target=target[key];
 if(Array.isArray(target))while(target.length<Number(field))target.push('');
 target[field]=value;
}
async function loadPlugin(file){
 if(!file)return;
 try{
  if(file.size>16384)throw Error();
  const plugin=JSON.parse(await file.text());
  const limits={snap:[0,2],damp:[0,.98],limit:[.01,100],power:[.25,4]};
  if(plugin.api!==1||typeof plugin.id!=='string'||!/^[a-zA-Z0-9._-]{1,48}$/.test(plugin.id)||!Number.isInteger(plugin.version)||plugin.version<1||plugin.version>4294967295||!Array.isArray(plugin.steps)||!plugin.steps.length||plugin.steps.length>8||Object.keys(plugin).length!==4)throw Error();
  for(const step of plugin.steps){
   const keys=Object.keys(step),key=keys[0];
   if(keys.length!==1||!Object.hasOwn(limits,key)||!Number.isFinite(step[key])||step[key]<limits[key][0]||step[key]>limits[key][1])throw Error();
  }
  const filters=profile().filters,kind='@'+plugin.id,old=filters.find(f=>f.kind===kind);
  if(old&&old.plugin.version>=plugin.version||!old&&filters.length>=12)throw Error();
  edit(()=>{if(old){old.plugin=plugin}else filters.push({kind,plugin,value:100,enabled:false})});
 }catch{notify(t('invalid')+' · Tabbi SDK v1')}
}
async function loadFile(file){
 if(!file)return;
 try{
  if(!file.size||file.size>512*1024)throw Error('512 KiB');
  const text=await file.text();JSON.parse(text);
  importFile={text,revision};
  command('preview-import',{text});
 }catch{notify(t('invalid')+' · JSON ≤ 512 KiB')}
}
document.addEventListener('input',e=>{
 const el=e.target;
 if(el.id==='logSearch'||el.id==='logSeverity')return refreshLogs();
 if(el.id.startsWith('raw-'))return convert(false);
 const key=el.dataset.path||'';
 if(route==='area'&&el.type==='number'&&el.validity.valid){
  if(/^p\.(display|tablet)\./.test(key)){
   const [,type,prop]=key.split('.');
   const r=numericArea(type,prop,el.valueAsNumber);
   byId('view-'+type).innerHTML=view(type,r.w?r:extent(type)||r);
   penPosition();
  }else if(key==='p.rotation'||key==='p.display_rotation'){
   const type=key==='p.rotation'?'tablet':'display';
   if(byId('view-'+type))byId('view-'+type).innerHTML=view(type,region(type),el.valueAsNumber);
  }
 }
 if(el.dataset.scalar&&el.validity.valid){
  const range=el.closest('.param').querySelector('[type=range]');
  range.value=el.valueAsNumber*Number(el.dataset.scalar);
  const badge=range.parentElement.querySelector('.value');
  badge.textContent=precise(el.valueAsNumber)+badge.dataset.unit;
  return
 }
 if(el.id==='query')return searchResults(el.value);
 if(el.type!=='range')return;
 const value=el.parentElement.querySelector('.value');
 value.textContent=number(el.valueAsNumber/Number(value.dataset.div))+value.dataset.unit;
 const scalar=el.closest('.param')?.querySelector('[data-scalar]');
 if(scalar)scalar.value=precise(el.valueAsNumber/Number(value.dataset.div));
 if(el.dataset.path.startsWith('p.curve.')){
  const tmp=[...profile().curve];tmp[Number(el.dataset.path.split('.').pop())]=el.valueAsNumber/100;
  byId('plot').innerHTML=curvePlot(tmp);
 }
});
document.addEventListener('change',e=>{
 const el=e.target,path=el.dataset.path;
 if(el.id==='deviceFile'){
  const file=el.files[0];if(!file)return;
  if(file.size>131072)byId('deviceError').textContent='128 KiB';
  else file.text().then(text=>{if(byId('deviceText'))byId('deviceText').value=text});
  return
 }
 if(el.id==='benchFile'){loadBench(el.files[0]);el.value='';return}
 if(el.id==='pluginFile'){loadPlugin(el.files[0]);el.value='';return}
 if(el.id==='file'){loadFile(el.files[0]);el.value='';return}
 if(el.dataset.scalar){
  if(!el.validity.valid){notify(t('invalid'));render();return}
  const range=el.closest('.param').querySelector('[type=range]');
  checkpoint();setValue(range.dataset.path,el.valueAsNumber*Number(el.dataset.scalar));modified();return
 }
 if(el.id==='goal'||el.id==='styleChoice'){
  planMode=byId('goal').value;playStyle=byId('styleChoice').value;propose();return
 }
 if(!path)return;
 const p=profile();
 let value=el.type==='checkbox'?el.checked:el.value;
 if(el.type==='range'||el.type==='number'){
  if(!el.validity.valid){notify(t('invalid'));render();return}
  value=el.valueAsNumber;
  if(path.startsWith('p.curve.'))value/=100;
 }
 if(path==='level'){sessionDiagnostics=false;return edit(()=>{config.diagnostic=value==='diagnostic';config.advanced=value!=='basic'})}
 if(path==='updates.beta')value=value==='true';
 if(path==='updates.repo'||path==='updates.beta')clearRelease();
 if(path==='updates.notifications'&&!value)hideUpdate();
 if(path==='startup')return command('startup',{enabled:value});
 if(path==='selected'){stopProbe();analysis=null;selected=Number(value);render();return}
 if(path==='p.name'){
  value=value.trim();
  if(!value||config.profiles.some(it=>it!==p&&it.name===value)){notify(t('invalid'));render();return}
 }
 if(value==='capture'&&/^p\.(tip|buttons|aux)/.test(path)){
  capturePath=path;dialog(t('key'),'<p>Esc · '+t('cancel')+'</p>');return;
 }
 checkpoint();
 if(/^p\.(display|tablet)\./.test(path)){
  const [,type,key]=path.split('.');
  p[type]=numericArea(type,key,value);
  if(type==="display")p.anchor=screenAnchor();
  updatePreview(type);
 }else{
  if(path==='p.monitor'){p.display={w:0,h:0,x:0,y:0};p.anchor={...p.display}}
  setValue(path,value);
  if(path==='p.name')config.active=value;
  if(path==='p.lock_aspect'&&byId('view-tablet'))updatePreview('tablet');
  if(path==='p.display_rotation'&&byId('view-display'))updatePreview('display');
  if(path==='p.rotation'&&byId('view-tablet'))updatePreview('tablet');
 }
 modified();
 if(route==='profiles'&&dirty){
  for(const a of ['import','export','history'])main.querySelector('[data-act="'+a+'"]').disabled=true;
 }
 if(modal.open&&path.startsWith('updates.'))return;
 if(path.startsWith('updates.')||['language','theme','active','p.device','p.monitor','p.name','p.competitive','advanced','auto_profile','p.app'].includes(path)){
  render();
  if(modal.open)wizard(2);
 }
});
document.addEventListener('keydown',e=>{
 if(busy||!config)return;
 if(modal.open){
  if(capturePath){
   if(e.key==='Escape'){modal.close();render();return}
   e.preventDefault();
   const vk=e.keyCode;
   if(vk>=8&&vk<=254&&vk!==229){
    edit(()=>setValue(capturePath,'key:'+vk));modal.close();
   }
  }else if(e.key==='Enter'&&e.target.id==='query')byId('results').querySelector('button')?.click();
  return;
 }
 if(e.code==='Space'&&byId('aim')?.open&&!e.repeat&&!['INPUT','SELECT','TEXTAREA'].includes(e.target.tagName)){e.preventDefault();return dispatch('mark')}
 if(!e.ctrlKey)return;
 const key=e.code;
 if(/^Digit[1-9]$/.test(key)&&!e.altKey&&!e.shiftKey){
  e.preventDefault();
  const p=config.profiles[Number(key.slice(-1))-1];
  if(p){
   if(dirty)notify(t('apply')+' / '+t('discard'));
   else command('profile',{name:p.name});
  }
  return;
 }
 if(key==='KeyK'){e.preventDefault();search();return}
 if(key==='KeyS'){e.preventDefault();e.target.blur();if(dirty)save();return}
 if(['INPUT','SELECT'].includes(e.target.tagName))return;
 if(key==='KeyZ'||key==='KeyY'){e.preventDefault();undo(key==='KeyY'||e.shiftKey)}
});
appearanceChange();
byId('head').textContent=t('wait');
if(host){
 host.addEventListener('message',e=>receive(e.data));
 command('status');
 let timer;
 function poll(){
  clearTimeout(timer);
  if(document.hidden)return;
  const now=Date.now();
  if(!busy&&now-statusPending>=2500)command('status');
  timer=setTimeout(poll,route==='pen'||calibration||route==='area'&&device()?.active?100:1000);
 }
 document.addEventListener('visibilitychange',poll);
 timer=setTimeout(poll,1000);
}else byId('head').textContent=t('offline');

