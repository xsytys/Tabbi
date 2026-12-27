'use strict';
let sessionDiagnostics=false,serviceBusy='',serviceError='',releaseInfo,downloaded='',packageData,managedTypes=[],inspected='',imports=[],otdProfiles=[],stressNow,stressBefore,automatic=[],sourceFile='',serviceNotice='';
let packs={filters:[]},hasPublisher=false,hasRollback=false;
let backgroundTask=false,laterVersion='',taskPhase='',releaseHistory=[];
function hideUpdate(){byId('updateNotice').hidden=true}
function matchesRelease(r,u){return !!r&&r.repo===u.repo&&r.channel===(u.beta?'beta':'stable')}
function clearRelease(){releaseInfo=null;downloaded='';hideUpdate()}
function showUpdate(r){
 const notice=byId('updateNotice');
 hideUpdate();
 if(!matchesRelease(r,baseline.updates)||!matchesRelease(r,config.updates)||!r.available.includes('app')||r.skipped||laterVersion===r.channel+r.version||baseline.updates.notifications===false)return;
 notice.innerHTML='<strong>Tabbi '+esc(r.version)+' · '+esc(r.channel)+'</strong><p>'+esc(r.notes)+'</p><div class="buttons">'+
  button('updateNow','update','primary','download')+button('updateLater','later','','')+button('skipVersion','skipVersion','','')+'</div>';
 notice.hidden=false;
}
let dllSearch='',editPending=-1;
const typeCache=new Map();
const inUse=id=>[...config.profiles,...(baseline.profiles||[])].some(p=>p.extensions?.some(e=>e.id===id));
function service(op,options={}){
 if(serviceBusy)return notify(t('wait'));
 if(['fetch','apply','skip-version'].includes(op)&&!matchesRelease(releaseInfo,baseline.updates))return notify(t('conflict'));
 if(['fetch','apply','skip-version','rollback'].includes(op)&&dirty)return notify(t('saveFirst'));
 if(['revoke','uninstall','apply','rollback'].includes(op)&&statusData.config.enabled)return notify(t('pauseOutput'));
 if(op==='apply'||op==='rollback'){busy=true;byId('shell').inert=true;document.querySelector('aside').inert=true}
 backgroundTask=!!options.auto;taskPhase='';
 if(['fetch','apply'].includes(op))options.version=releaseInfo?.version;
 serviceBusy=op;serviceError='';serviceNotice='';
 command('service',{op,...options});
 progress(0,0);
}
function progress(done,total,phase){
 if(phase)taskPhase=phase;
 const el=byId('taskProgress');
 if(el)el.innerHTML=serviceBusy?'<progress '+(total?'max="'+Number(total)+'" value="'+Number(done)+'"':'')+'></progress> '+(done?number(done/1048576)+(total?' / '+number(total/1048576):'')+' MiB':esc(t(taskPhase||'wait'))):'';
}
function taskStatus(){
 return '<div role="status" id="taskProgress"></div>'+(serviceError?'<small class="danger">'+esc(serviceError)+'</small>':'')+(serviceNotice?'<small>'+esc(serviceNotice)+'</small>':'');
}
function networkOptions(u){
 return toggle('automatic','updates.auto',!!u.auto)+toggle('sync','updates.sync',!!u.sync);
}
function automaticCheck(){
 if(serviceBusy||!automatic.length||document.hidden||baseline.welcome)return;
 const op=automatic.shift();
 if(op==='check'&&!baseline.updates?.auto||op==='sync'&&!baseline.updates?.sync)return automaticCheck();
 service(op,{auto:true});
}
function startExtras(data,first){
 if(data.packs){
  packs=data.packs;hasPublisher=data.publisher;hasRollback=data.rollback;
  for(const [code,dict] of Object.entries(packs.locales||{}))if(Object.hasOwn(languages,code)){
   for(const [key,value] of Object.entries(dict))if(Object.hasOwn(languages[code],key))languages[code][key]=value;
  }
 }
 if(data.releaseHistory)releaseHistory=data.releaseHistory;
 if(!first&&!(baseline.welcome&&!data.config.welcome))return;
 const schedule=()=>{
  if(baseline.welcome)return;
  const u=baseline.updates;
  if(u?.auto&&u.repo&&hasPublisher&&!automatic.includes('check'))automatic.push('check');
  if(u?.sync&&!automatic.includes('sync'))automatic.push('sync');
  automaticCheck();
 };
 if(!data.config.welcome)setTimeout(schedule,3200);
 if(first)setInterval(schedule,86400000);
}
document.addEventListener('visibilitychange',()=>{if(!document.hidden)automaticCheck()});
function handleService(op,ok,data,error){
 serviceBusy='';progress(0,0);
 if(op==='apply'||op==='rollback'){busy=false;byId('shell').inert=false;document.querySelector('aside').inert=false}
 if(!ok){
  editPending=-1;
  if(op==='check')clearRelease();
  if(!backgroundTask){
   serviceError=error==='Channel manifest not found'?t('noChannel'):String(error).slice(0,520);
   notify(t('error')+' · '+serviceError);
  }
 }
 else if(!data.skip){
  switch(op){
   case 'report-info':if(route==='diagnostics'&&!modal.open)reportDialog(data);break;
   case 'send-report':if(data.sent)notify(t('reportSent'));break;
   case 'stress':stressBefore=stressNow||stressBefore;stressNow=data;break;
   case 'check':
    if(!matchesRelease(data,baseline.updates))break;
    releaseInfo=data;downloaded='';releaseHistory=data.history||releaseHistory;
    if(backgroundTask)showUpdate(data);
    else hideUpdate();
    break;
   case 'skip-version':hideUpdate();break;
   case 'fetch':if(releaseInfo)downloaded=data.downloaded;break;
   case 'apply':case 'rollback':
    clearRelease();
    serviceNotice=t(data.restarting?'restart':data.installed==='catalog'?'restartCatalog':'dataUpdated');
    if(data.installed==='plugins')packageData=null;
    if(data.installed==='filters'||data.installed==='locales')command('status',{revision:null});
    notify(serviceNotice,!!data.restarting);break;
   case 'inspect':{
    managedTypes=data;typeCache.set(inspected,data);
    if(editPending>=0){
     const n=editPending;editPending=-1;
     const e=profile().extensions?.[n],v=data.find(t=>t.type===e?.type);
     if(v&&e.id===inspected)return typeEditor(v,inspected,n);
    }
    break;
   }
   case 'scan':imports=data;break;
   case 'otd-settings':otdProfiles=data;break;
   default:packageData=data;
  }
 }
 if(!modal.open&&['settings','diagnostics','filters'].includes(route)&&!drag&&!document.activeElement?.matches('input,textarea'))render();
 if(modal.open&&byId('dllList'))dllDialog();
 setTimeout(automaticCheck,400);
}
function reportDialog({host,version}){
 const s=statusData,report={tablet:s.devices.length>0,reader:s.devices.some(d=>d.active===true),
  rejected:s.devices.some(d=>d.rejected>0),multiDisplay:s.monitors.length>1,logOverflow:s.log_dropped>0,safeMode:!!s.safe};
 dialog(t('shareReport'),'<p>'+esc(t('reportScope'))+'</p><pre id="reportPreview"></pre>'+
  (host?'<label><input id="reportConsent" type="checkbox"> '+esc(t('reportConsent'))+' <b id="reportHost"></b></label>':
  '<p>'+esc(t('reportDisabled'))+'</p>')+
  '<button type="button" class="primary" id="sendReport" disabled>'+esc(t('reportSend'))+'</button>');
 byId('reportPreview').textContent=JSON.stringify({schema:1,version,...report},null,2);
 if(!host)return;
 byId('reportHost').textContent=host;
 const consent=byId('reportConsent'),send=byId('sendReport');
 consent.onchange=()=>{send.disabled=!consent.checked};
 send.onclick=()=>{
  if(!modal.open||!consent.checked||serviceBusy)return;
  send.disabled=true;consent.checked=false;modal.close();
  service('send-report',{host,report,confirm:true});
 };
}
function updateCard(){
 const u=config.updates||{};
 const off=dirty||!!serviceBusy;
 const release=matchesRelease(releaseInfo,u)?releaseInfo:null;
 const assets=release?.available?.map(k=>'<div class="split"><b>'+esc({app:'Tabbi',core:'Rust',host:'OTD · .NET',catalog:'HID',plugins:t('plugins'),filters:t('filters'),locales:t('language')}[k])+(release.sizes?.[k]?' · '+number(release.sizes[k]/1048576)+' MiB':'')+'</b>'+
  (downloaded===k?button('applyPack:'+k,'install','primary','',off):button('getPack:'+k,'download','','',off))+'</div>').join('');
 return card(heading(t('updates'),button('checkUpdates','check','primary','rescan',off||!hasPublisher||!u.repo))+
  '<div class="split"><span>Tabbi '+esc(statusData.version)+' · x64</span>'+select('channel','updates.beta',String(!!u.beta),[['false','Stable'],['true','Beta']])+'</div>'+
  networkOptions(u)+toggle('notifications','updates.notifications',u.notifications!==false)+
  '<details><summary>'+t('changelog')+'</summary><div class="stack">'+(releaseHistory.filter(x=>x?.repo===u.repo).slice(0,8).map(x=>'<strong>Tabbi '+esc(x.version)+'</strong><small class="notes">'+esc(x.notes)+'</small>').join('')||t('noHistory'))+'</div></details>'+
  '<details '+(!u.repo?'open':'')+'><summary>GitHub Releases</summary>'+textBox('GitHub','updates.repo',u.repo||'','owner/repository')+
  '<small>'+esc(hasPublisher?'✓ publisher.cer':t('noPublisher'))+'</small></details>'+
  (dirty?'<small>'+t('saveFirst')+'</small>':'')+taskStatus()+
  (release?'<div class="stack"><small>'+t('checkedAt')+' '+esc(new Date(release.checked).toLocaleString(lang))+'</small><b>'+t('latestVersion')+' '+esc(release.version)+' · '+esc(release.channel)+'</b><small class="notes">'+esc(release.notes)+'</small>'+(assets||t('current'))+'</div>':'')+
  (hasRollback?button('rollBack','rollback','','undo',off):''));
}
function recoveryCard(){
 return card(heading(t('recovery'))+'<small>'+t('safeHint')+'</small><div class="buttons">'+
  button('safeNow','safe','','',dirty)+button('restoreLast','previous','','undo',dirty)+button('history','history','','',dirty)+'</div>');
}
function detailsFor(a){
 const s=a.session;
 if(!s?.latency_ns)return '';
 const b=s.tester.bounds;
 const cost=s.latency_ns;
 const row=(key,v)=>'<div class="split"><span>'+esc(key)+'</span><b>'+metric(v?.mean)+' ns</b></div>';
 return '<div class="grid"><div class="stack inset"><b>'+t('breakdown')+' · μ</b>'+row('HID',cost.parse)+row(t('area')+' + '+t('filters'),cost.mapping_with_filters)+
 (cost.otd?.max?row('OTD DLL',cost.otd):'')+row(t('outputCost'),cost.output_and_bookkeeping)+'</div>'+
 '<div class="stack inset"><b>'+t('integrity')+'</b><div>HID · '+metric(s.active_hid_hz)+' '+t('hz')+' · σ '+metric(s.active_hid_interval_ms?.sd)+' '+t('ms')+'</div><small>'+t('intervalHint')+'</small>'+
 '<div>'+t('repeats')+' · '+number(s.integrity.repeated_pen_state)+'<br>'+t('gaps')+' · '+number(s.integrity.discontinuities)+'</div></div></div>'+
 (b?'<div><b>'+t('tester')+'</b><small>'+['X','Y',t('pressure')].map((k,i)=>k+' '+b[0][i]+'–'+b[1][i]).join(' · ')+' · '+t('buttons')+' 0x'+s.tester.buttons.toString(16)+' · AUX '+s.tester.aux+' · Tilt '+(s.tester.tilt?'✓':'—')+' · Eraser '+(s.tester.eraser?'✓':'—')+'</small></div>':'');
}
function stressCard(){
 const a=stressNow,b=stressBefore;
 const results=a?'<small>'+esc(a.case)+' · '+number(a.reports)+' · ns</small><table><thead><tr><th></th><th>'+esc(a.version)+'</th>'+
 (b?'<th id="comparisonVersion"></th><th>Δ %</th>':'')+'</tr></thead><tbody>'+['mean','p50','p95','p99','max'].map(k=>'<tr><td>'+k+'</td><td>'+metric(a[k])+'</td>'+
  (b?'<td>'+metric(b[k])+'</td><td>'+(a.digest===b.digest&&b[k]?metric(100*(a[k]/b[k]-1)):'—')+'</td>':'')+'</tr>').join('')+'</tbody></table>'+
 (b&&a.digest!==b.digest?'<strong class="danger">Δ '+t('invalid')+' · checksum</strong>':''):'';
 return card(heading(t('stress'),button('runBench','startBench','primary','',!!serviceBusy||monitoring||statusData.config.enabled))+
 '<small>'+t('stressHint')+'</small>'+taskStatus()+results+'<input type="file" id="benchFile" hidden accept=".json"><div class="buttons">'+
 button('benchExport','export','','export',!a)+button('benchImport','compare','','import',!a)+'</div>');
}
async function loadBench(file){
 if(!file)return;
 try{
  if(file.size>16384)throw Error();
  const b=JSON.parse(await file.text());
  if(!stressNow||b.case!==stressNow.case||b.batch!==stressNow.batch||b.reports!==stressNow.reports||typeof b.version!=='string'||b.version.length>64||!['mean','p50','p95','p99','max'].every(k=>Number.isFinite(b[k])&&b[k]>=0))throw Error();
  stressBefore=b;render();
 }catch{notify(t('invalid'))}
}
const pluginAdvice=[
 {
  "owner": "Ashesh3",
  "name": "Cycle Keybind",
  "version": "0.1.0.0",
  "id": "7DDFB5DD4080C0B23629047639F8C398F4FE1B38897B369A680BE68A8A97EABC",
  "type": "CycleBind.CycleBind",
  "message": "cycleAdvice"
 },
 {
  "owner": "Kuuuube",
  "name": "DualActionBinds",
  "version": "1.1.2",
  "id": "1635C130338ADC189CE833290EEB4DC8970547DFB92660828821144D15C4A281",
  "type": "OpenTabletDriver.Desktop.Binding.DualActionBinds",
  "message": "dualAdvice"
 },
 {
  "owner": "Kuuuube",
  "name": "ScriptRunner",
  "version": "0.5.0",
  "id": "FB11BE1D56CBA11D5532B43C7BD8DEE75032B3AD68CC9D7B9876D02B69E06524",
  "type": "VoiDPlugins.Binding.ScriptRunner.ScriptRunner",
  "message": "scriptAdvice"
 }
];
function adviceFor(id,type){
 const risk=pluginAdvice.find(x=>x.id===id&&(!type||x.type===type));
 return risk?' · '+t(risk.message)+' '+t('risk'):'';
}
function hostCard(){
 const p=profile(),list=p.extensions||[];
 return card(heading('OTD · .NET 10',button('dllManager','plugins'))+
  '<small>'+t('dllWarning')+'</small>'+
  list.map((e,i)=>'<div class="split"><label class="check"><input type="checkbox" aria-label="'+esc(e.type)+'" data-path="p.extensions.'+i+'.enabled" '+(e.enabled!==false?'checked':'')+'></label><div>'+esc(e.type)+'<small>'+esc(e.id.slice(0,12)+adviceFor(e.id,e.type))+'</small></div><div class="buttons">'+button('dllEdit:'+i,'settings','flat','settings')+tool('dllUp:'+i,'up',!i)+tool('dllDown:'+i,'down',i===list.length-1)+tool('dllRemove:'+i,'delete')+'</div></div>').join('')+
  (packs.filters||[]).map((f,i)=>'<div class="split">'+esc(f.id)+' v'+f.version+button('packFilter:'+i,'install','','add')+'</div>').join(''));
}
function dllDialog(){
 const items=packageData?.installed||[],catalog=packageData?.catalog||[];
 const checks=new Map(auditIndex.map(r=>[r.SHA256.toUpperCase(),r]));
 const newer=p=>{
  const j=catalog.findIndex(m=>p.upstream&&m.Eligible&&m.Name===p.name);
  return j>=0&&!items.some(e=>e.id===catalog[j].SHA256.toUpperCase())&&
   catalog[j].PluginVersion.localeCompare(p.version,'en',{numeric:true})>0?button('dllUpdate:'+j,'update','','',!!serviceBusy):'';
 };
 const rows=items.map((p,i)=>'<section class="inset stack"><b>'+esc(p.name)+' · '+esc(p.version)+'</b><small class="digest">'+esc(p.id)+'</small><small>'+esc(p.error||('API '+(p.refs||[]).join(', ')+' · '+(p.intact?'SHA-256 ✓':t('invalid'))+' · '+(p.upstream?'OTD':'Local')+' · '+(checks.get(p.id)?.state||t('unknown'))))+'</small>'+
  '<div class="buttons">'+(p.approved?button('dllInspect:'+i,'inspect','','',!p.intact)+button('dllRevoke:'+i,'revoke','danger',''):button('dllTrust:'+i,'trust','','',!p.eligible||!p.intact))+newer(p)+button('dllUninstall:'+i,'delete','danger','',inUse(p.id)||!!serviceBusy)+'</div>'+
  (checks.get(p.id)?.tests?'<small>'+esc(checks.get(p.id).tests)+'</small>':'')+
  (p.id===inspected?managedTypes.map((v,j)=>'<div class="split"><span>'+esc(v.name)+'<small>'+esc(v.kind)+' · '+v.properties.length+adviceFor(p.id,v.type)+'</small></span>'+button('dllAdd:'+j,'add','','add')+'</div>').join(''):'')+'</section>').join('');
 const local='<details '+(imports.length||otdProfiles.length?'open':'')+'><summary>'+t('import')+' · DLL / ZIP / OTD</summary><div class="stack"><input id="dllPath" placeholder="C:\\…\\Plugin.dll" ><div class="buttons">'+button('dllImport','import')+button('dllScan','scanOtd')+button('dllSettings','otdSettings')+'</div>'+
 imports.map((f,i)=>'<div class="split"><small>'+esc(f)+'</small>'+button('dllFolder:'+i,'import')+'</div>').join('')+'<small>'+t('otdSettings')+' · '+otdProfiles.length+'</small></div></details>';
 dialog('OTD · Plugin API 0.6.8.1','<div class="stack" id="dllList"><small>'+t('dllWarning')+'</small>'+taskStatus()+
 (packageData?.fallback?'<small role="status">'+esc(t('catalogFallback'))+'</small>':'')+
 '<div class="buttons">'+button('dllSync','sync','','rescan',!!serviceBusy)+'<span>'+catalog.filter(p=>p.Eligible).length+' / '+catalog.length+'</span></div>'+
 (catalog.length?'<input type="search" id="dllSearch" aria-label="'+esc(t('search'))+'" placeholder="'+esc(t('search'))+'" ><select id="dllRemote" size="6"></select><small id="dllInfo"></small>'+button('dllInstall','install','primary','',!!serviceBusy):'')+local+rows+'</div>');
 byId('dllPath').value=sourceFile;
 if(!catalog.length)return;
 byId('dllSearch').value=dllSearch;
 const remote=byId('dllRemote'),install=modal.querySelector('[data-act="dllInstall"]');
 const info=()=>{
  const m=catalog[remote.value];
  install.disabled=!!serviceBusy||!m?.Eligible||items.some(e=>e.id===m.SHA256.toUpperCase()&&e.intact);
  byId('dllInfo').textContent=m?[m.Owner,'OTD '+m.SupportedDriverVersion+' – '+(m.MaxSupportedDriverVersion||'…'),m.Eligible?(checks.get(m.SHA256.toUpperCase())?.state||t('unknown')):t('blocked'),m.LicenseIdentifier].join(' · ')+adviceFor(m.SHA256.toUpperCase()):'0';
 };
 function search(){
  const q=dllSearch.trim().toLowerCase();
  remote.innerHTML=catalog.map((p,i)=>[p.Name,p.Owner,p.PluginVersion,...(checks.get(p.SHA256.toUpperCase())?.types||[])].join(' ').toLowerCase().includes(q)?
   option(String(i),p.Name+' · '+p.PluginVersion+(p.Eligible?'':' · ⊘ OTD '+p.SupportedDriverVersion),null):'').join('');
  remote.selectedIndex=0;info();
 }
 byId('dllSearch').oninput=e=>{dllSearch=e.target.value;search()};
 remote.onchange=info;search();
}
function dllFields(v,settings){
 const form=byId('dllFields'),json=byId('dllConfig');
 form.replaceChildren();
 const map=Array.isArray(settings)?Object.fromEntries(settings.map(s=>[s.Property,s.Value])):settings;
 for(const p of v.properties||[]){
  const value=map[p.name]??p.value;
  const label=document.createElement('label');
  label.textContent=(p.label||p.name)+(p.unit?' · '+p.unit:'');
  label.title=p.hint||p.name;
  const input=document.createElement(p.choices?.length?'select':'input');
  if(p.choices?.length){
   input.add(new Option('—',''));for(const x of p.choices)input.add(new Option(x,x));
  }else if(p.type==='Boolean')input.type='checkbox';
  else if(/^(Single|Double|Decimal|U?Int(16|32|64)|Byte)$/.test(p.type)){
   input.type='number';input.step=/^U?Int|Byte/.test(p.type)?'1':'any';
   if(p.min!=null)input.min=p.min;if(p.max!=null)input.max=p.max;
  }
  if(input.type==='checkbox')input.checked=value===true;
  else input.value=value!=null&&typeof value==='object'?JSON.stringify(value):value??'';
  input.oninput=()=>{
   try{
    const doc=JSON.parse(json.value);
    const val=input.type==='checkbox'?input.checked:input.type==='number'?(input.value===''?null:input.valueAsNumber):
     value!=null&&typeof value==='object'?JSON.parse(input.value):input.value;
    if(Array.isArray(doc)){
     const pair=doc.find(x=>x.Property===p.name);
     if(pair)pair.Value=val;else doc.push({Property:p.name,Value:val});
    }else Object.defineProperty(doc,p.name,{value:val,enumerable:true,configurable:true});
    json.value=JSON.stringify(doc,null,2);input.setCustomValidity('');
   }catch{input.setCustomValidity(t('invalid'))}
  };
  label.append(input);form.append(label);
 }
}
function typeEditor(v,id,index=-1){
 const entry=profile().extensions?.[index];
 const props=Object.fromEntries((v.properties||[]).filter(p=>p.value!=null).map(p=>[p.name,p.value]));
 const matches=otdProfiles.flatMap(p=>(p.stores||[...(p.filters||[]),p.output]).filter(f=>f?.Path===v.type).map(f=>({name:p.device,settings:f.Settings})));
 const previous=profile().extensions?.find(e=>e.type===v.type);
 const settings=entry?.settings??matches[0]?.settings??previous?.settings??props;
 dialog(v.name||v.type,'<div class="stack"><small>'+esc(v.type)+' · '+t('settings')+' JSON</small>'+
  (matches.length?'<select id="dllPreset">'+matches.map((m,i)=>option(i,m.name,i===0?i:-1)).join('')+'</select>':'')+
  '<div id="dllFields" class="grid"></div><details><summary>JSON</summary><textarea id="dllConfig"  rows="8" spellcheck="false">'+esc(JSON.stringify(settings,null,2))+'</textarea></details>'+
  (v.binding||v.kind==='binding'?'<label>'+t('buttons')+' · 0 = '+t('tip')+'<input id="dllKey" type="number" min="0" max="32" value="'+(entry?.button||0)+'"></label>':'')+
  button('dllAccept','done','primary','apply')+'</div>');
 dllFields(v,settings);
 byId('dllConfig').onchange=e=>{try{dllFields(v,JSON.parse(e.target.value))}catch{notify(t('invalid'))}};
 if(byId('dllPreset'))byId('dllPreset').onchange=e=>{
  const next=matches[e.target.value].settings;byId('dllConfig').value=JSON.stringify(next,null,2);dllFields(v,next);
 };
 modal.dllDraft={id,type:v.type,index};
}
function ask(action,key){
 dialog(t(key),'<p>'+t(key==='delete'?'delete':key==='trust'?'dllWarning':key==='safe'||key==='previous'?'safeHint':'confirmInstall')+'</p><div class="buttons">'+button('close','cancel')+button('confirmed',key,'primary','apply')+'</div>');
 modal.onConfirm=action;
}
function workAction(cmd,arg,i){
 const p=profile(),e=packageData?.installed?.[i];
 const target=byId('dllPath');if(target)sourceFile=target.value.trim();
 switch(cmd){
  case 'confirmed':{const act=modal.onConfirm;modal.onConfirm=null;modal.close();act?.();return}
  case 'updateLater':laterVersion=releaseInfo.channel+releaseInfo.version;return hideUpdate();
  case 'skipVersion':return service('skip-version',{version:releaseInfo.version,confirm:true});
  case 'updateNow':
   if(dirty)return notify(t('saveFirst'));
   if(serviceBusy)return notify(t('wait'));
   hideUpdate();navigate('settings');service('fetch',{component:'app'});
   byId('taskProgress')?.scrollIntoView({block:'center'});return;
  case 'checkUpdates':return service('check');
  case 'getPack':return service('fetch',{component:arg});
  case 'applyPack':case 'rollBack':return ask(()=>service(cmd==='rollBack'?'rollback':'apply',{confirm:true,component:arg}),cmd==='rollBack'?'rollback':'install');
  case 'safeNow':case 'restoreLast':return ask(()=>command(cmd==='safeNow'?'safe-mode':'previous',{revision}),cmd==='safeNow'?'safe':'previous');
  case 'runBench':return service('stress');
  case 'benchExport':return exportData('benchmark',JSON.stringify(stressNow));
  case 'benchImport':return byId('benchFile').click();
  case 'packFilter':return loadPlugin(new Blob([JSON.stringify(packs.filters[i])]));
  case 'dllManager':dllDialog();return service('packages');
  case 'dllSync':return service('sync');
  case 'dllUninstall':if(inUse(e.id))return notify(t('saveFirst'));return ask(()=>{dllDialog();service('uninstall',{id:e.id,confirm:true})},'delete');
  case 'dllUpdate':return service('install',{id:packageData.catalog[i].SHA256,confirm:true});
  case 'dllInstall':return service('install',{id:packageData.catalog[byId('dllRemote').value].SHA256,confirm:true});
  case 'dllScan':return service('scan',{file:sourceFile});
  case 'dllSettings':return service('otd-settings',{file:sourceFile});
  case 'dllFolder':case 'dllImport':return service('import',{file:cmd==='dllImport'?sourceFile:imports[i],confirm:true});
  case 'dllRevoke':managedTypes=[];inspected='';return service('revoke',{id:e.id,confirm:true});
  case 'dllTrust':return ask(()=>{dllDialog();service('trust',{id:e.id,confirm:true})},'trust');
  case 'dllInspect':managedTypes=[];inspected=e.id;return service('inspect',{id:e.id});
  case 'dllAdd':return typeEditor(managedTypes[i],inspected);
  case 'dllEdit':{
   const ext=p.extensions[i],v=typeCache.get(ext.id)?.find(v=>v.type===ext.type);
   if(v)return typeEditor(v,ext.id,i);
   if(serviceBusy)return notify(t('wait'));
   inspected=ext.id;editPending=i;return service('inspect',{id:ext.id});
  }
  case 'dllDown':return edit(()=>{const a=p.extensions;[a[i],a[i+1]]=[a[i+1],a[i]]});
  case 'dllUp':return edit(()=>{const a=p.extensions;[a[i-1],a[i]]=[a[i],a[i-1]]});
  case 'dllRemove':return edit(()=>p.extensions.splice(i,1));
  case 'dllAccept':{
   const {id,type,index}=modal.dllDraft;
   if(index<0&&p.extensions?.length>=8&&!p.extensions.some(e=>e.type===type))return notify(t('blocked'));
   try{
    const settings=JSON.parse(byId('dllConfig').value),button=byId('dllKey')?.valueAsNumber||0;
    if(!settings||typeof settings!=='object'||!Number.isInteger(button)||button<0||button>32)throw Error();
    const field=byId('dllFields').querySelector(':invalid');if(field)return field.reportValidity();
    const enabled=(p.extensions?.[index]??p.extensions?.find(e=>e.type===type))?.enabled!==false;
    modal.close();edit(()=>{p.extensions??=[];const old=index<0?p.extensions.findIndex(item=>item.type===type):index;p.extensions[old<0?p.extensions.length:old]={id,type,settings,button,enabled}});
   }catch{notify(t('invalid'))}
   return
  }
  default:return false;
 }
}

function diagnosticExport(data){
 const report=JSON.parse(data);
 if(analysis)report.measurement={parser:analysis.parser,session:analysis.session,monitor_missed:analysis.monitor_missed,finished:analysis.finished};
 if(stressNow)report.benchmark=stressNow;
 return JSON.stringify(report,null,2);
}
