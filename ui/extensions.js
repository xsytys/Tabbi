// Adapter versions refer to the Tabbi settings format, never the upstream DLL.
const adapters=[
 {name:'HawkuFilters',version:'0.3.1.0',keys:['Hawku','HawkuV1'],owner:'OpenTabletDriver'},
 {name:'DevocubFilters',version:'0.3.1.0',keys:['Devocub'],owner:'OpenTabletDriver'},
 {name:"Kuuube's CHATTER EXTERMINATOR",version:'1.1.1.0',keys:['KuuubeRaw','KuuubeSmooth'],owner:'Kuuuube'}
];
const adapterFor=m=>adapters.find(a=>a.owner===m.owner&&a.version===m.version&&a.name===m.name);
const filterDefaults={smooth:25,interpolate:25,deadzone:5,chatter:5,smooth_ms:3,Hawku:2,HawkuV1:2/-Math.log(.37),Devocub:2,KuuubeRaw:2,KuuubeSmooth:6};
const adaptive=[3,1,0,1];
const makeStage=(kind,enabled=false,scope='both')=>({kind,enabled,scope,value:filterDefaults[kind],...(kind==='Devocub'?{adaptive:adaptive.slice()}:{})});
function blocked(f,p=profile()){
 return p.mode==='relative'&&f.kind.startsWith('Kuuube');
}
function filterPolicy(p){
 const conflict=p.filters.find(f=>f.enabled&&blocked(f,p));
 if(conflict){notify(t('blocked')+' · '+(conflict.type||conflict.kind));return false}
 return true;
}
const pkgState={q:'',which:'supported',order:'name'};
function extensionBrowser(){
 const choices=(id,arr,sel)=>'<select aria-label="'+esc(t(id))+'" id="'+id+'">'+arr.map(k=>option(k,t(k),sel)).join('')+'</select>';
 dialog(t('plugins'),'OpenTabletDriver · '+pluginIndex.items.length+' · '+esc(pluginIndex.revision.slice(0,8))+
 '<small>'+t('catalogHint')+'</small><div class="stack"><input type="search" id="pkgSearch" aria-label="'+esc(t('search'))+'" placeholder="'+esc(t('search'))+'" value="'+esc(pkgState.q)+'"><div class="grid">'+
 choices('compatibility',['supported','installed','all','unknown'],'supported'===pkgState.which?'supported':pkgState.which)+choices('order',['name','author'],pkgState.order)+'</div><div class="stack" id="pkgList"></div></div>');
 byId('pkgSearch').oninput=e=>{
  pkgState.q=e.target.value;
  if(pkgState.q&&pkgState.which==='supported'){pkgState.which='all';byId('compatibility').value='all'}
  refreshCatalog()
 };
 byId('compatibility').onchange=e=>{pkgState.which=e.target.value;refreshCatalog()};
 byId('order').onchange=e=>{pkgState.order=e.target.value;refreshCatalog()};
 refreshCatalog();
}
function refreshCatalog(){
 const {q,which,order}=pkgState,list=profile().filters;
 const rows=pluginIndex.items.map((m,i)=>({m,i,a:adapterFor(m)}))
 .filter(({m,a})=>(which==='all'||(which==='installed'?a?.keys.some(k=>list.some(f=>f.kind===k)):which==='unknown'?!a:!!a))&&
  [m.name,m.author,m.owner,m.version,...a?.keys||[]].join(' ').toLowerCase().includes(q.trim().toLowerCase()))
 .sort((l,r)=>l.m[order].localeCompare(r.m[order],lang));
 byId('pkgList').innerHTML=rows.map(({m,i,a})=>{
  const risk=pluginAdvice.find(x=>x.owner===m.owner&&x.name===m.name&&x.version===m.version);
  const versions=a?.keys.map(k=>{
   const ix=list.findIndex(f=>f.kind===k);
   const v=k==='Hawku'?2:1;
   const update=k==='Hawku'&&list.some(f=>f.kind==='HawkuV1');
   return '<div class="stack"><div class="split"><b>'+t(k)+' · Tabbi v'+v+'</b>'+
    (ix>=0?button('uninstall:'+ix,'delete','danger'):button('install:'+k,update?'update':'install','','add',!update&&list.length>=12))+'</div>'+
    '<small>'+t(helpKey(k))+'</small>'+(blocked(makeStage(k))?'<strong class="danger">'+t('blocked')+'</strong>':'')+'</div>';
  }).join('')||'';
  return card('<b>'+esc(m.name)+'</b><small>'+esc(m.author)+' · v'+esc(m.version)+' · OTD ≥ '+esc(m.min)+(m.max?' ≤ '+esc(m.max):'')+' · '+esc(m.license||'—')+'</small>'+
   '<div class="split"><strong>'+(a?t('supported'):'DLL · '+t('unknown'))+'</strong>'+button('source:'+i,'GitHub','flat','')+'</div>'+
   (risk?'<small class="danger">'+t(risk.message)+' '+t('risk')+'</small>':'')+versions);
 }).join('')||t('none');
}
function modifyAdapter(key,index){
 const list=profile().filters;
 if(!key){edit(()=>list.splice(index,1));refreshCatalog();return}
 if(!pluginIndex.items.some(m=>adapterFor(m)?.keys.includes(key))||list.some(f=>f.kind===key))return;
 const prev=key==='Hawku'&&list.find(f=>f.kind==='HawkuV1');
 if(!prev&&list.length>=12)return;
 if(prev&&prev.value*-Math.log(.37)>1000)return notify(t('invalid'));
 edit(()=>{
  if(prev)Object.assign(prev,{kind:key,value:prev.value*-Math.log(.37)});
  else list.push(makeStage(key));
 });
 refreshCatalog();
}
const helpKey=k=>({
 smooth:'ease',interpolate:'ease',smooth_ms:'timeHelp',Hawku:'timeHelp',HawkuV1:'timeHelp',Devocub:'adaptiveHelp',
 deadzone:'stopHelp',chatter:'radiusHelp',KuuubeRaw:'kuuHelp',KuuubeSmooth:'kuuHelp'
})[k]||'sdkHelp';
function params(f){
 const k=f.kind,mm=['chatter','deadzone'].includes(k),ms=['smooth_ms','Hawku','HawkuV1','Devocub'].includes(k);
 const max=ms?(['smooth_ms','HawkuV1'].includes(k)?1100:1000):100;
 const unit=ms?t('ms'):mm?t('mm'):k==='KuuubeRaw'?t('px'):k==='KuuubeSmooth'?t('lines'):'%';
 const rows=[['value',t(k),helpKey(k),0,max,filterDefaults[k]??100,unit,mm?100:1]];
 if(f.adaptive)for(const [i,name] of ['powerN','gainN','offsetX','offsetY'].entries())
  rows.push(['adaptive.'+i,t(name),name+'Help',i===3?-100:0,[50,10000,100,100][i],adaptive[i],i===2?t('mm'):'×',1]);
 return rows;
}
function stageHelp(f,i){
 const k=f.kind;
 const formula={
  smooth:'α = 1 − 0.98 · v/100',interpolate:'α = 1 − 0.5 · v/100',smooth_ms:'α = 1 − exp(−Δt/τ)',
  Hawku:'α = 1 − 0.37^(Δt/L)',HawkuV1:'α = 1 − exp(−Δt/τ)',
  Devocub:'A = Y + G/(d + X)ⁿ · α = min(1, (1 − 0.1^(Δt/L))/A)  (A > 0)',
  deadzone:'d < r → Δ = 0',chatter:'|Δ| = max(0, d − r)',
  KuuubeRaw:'α = 0.9 / max(0.9, 30 + ((v − d − 1.7)/1.96)¹⁹) · px',
  KuuubeSmooth:'α = 0.9 / max(0.9, 30 + ((v − d − 1.7)/1.96)¹⁹) · '+t('lines')
 }[k];
 const fields=params(f).map(([field,label,help,min,max,base,unit,div],j)=>{
  const v=j?f.adaptive[j-1]:f.value;
  const path='p.filters.'+i+'.'+field;
  return '<div class="stack param" title="'+esc(t(help))+'">'+slider(label,path,v,min,max,.01,unit,div)+
    '<input aria-label="'+esc(label+' · '+unit)+'" type="number" step="any" min="'+min/div+'" max="'+max/div+'" required data-scalar="'+div+'" value="'+precise(v/div)+'">'+
    '<div class="split"><small>'+number(min/div)+' … '+number(max/div)+' '+unit+' · '+t('defaultVal')+' '+number(base/div)+'</small>'+
    button('param:'+i+'-'+j,'reset','flat','')+'</div>'+(j?'<small>'+t(help)+'</small>':'')+'</div>';
 }).join('');
 const details=f.plugin?'<pre>'+esc(JSON.stringify(f.plugin.steps,null,2))+'</pre>':'<code>'+esc(formula)+'</code>';
 return '<small>'+t(helpKey(k))+'</small><details><summary>'+t('details')+'</summary><div class="stack">'+details+
 '<small>'+t('tuneHelp')+'</small><small>'+t('scopeHelp')+'</small></div></details>'+fields+button('stageReset:'+i,'reset','flat','');
}
function resetStage(index,j){
 const f=profile().filters[index];
 if(!f)return;
 edit(()=>{
  for(const [a,row] of params(f).entries()){
   if(j!==undefined&&a!==j)continue;
   if(a)f.adaptive[a-1]=row[5];else f.value=row[5];
  }
  if(j===undefined)f.scope='both';
 });
}
let planMode='minimal',playStyle='hover';
const comparisons=new Map();
function assistantPlan(){
 const d=device(), a=analysis;
 const windowOK=d&&a?.name===d.name&&(playStyle==='both'||a.samples.at(-1)?.[7]===playStyle)&&a.profile===profile().name&&a.noise_mm?.n>=32&&a.age_ms<1000&&monitoring;
 const measured=windowOK&&a.noise_mm.peak<=.5&&a.noise_mm.rms;
 const choice=planMode==='custom'?null:planMode==='minimal'?[]:
  planMode==='fluid'?[{...makeStage('smooth_ms',true,playStyle),value:4}]:
  planMode==='balanced'?[{...makeStage('smooth_ms',true,playStyle),value:2}]:
  [{...makeStage('chatter',true,playStyle),value:measured?clamp(Math.round(measured*100),1,10):3}];
 return {choice,measured};
}
function helper(){
 const d=device();
 if(d?.max_pressure===1)playStyle='both';
 const choice=(id,key,value,items)=>wrap(t(key),'<select id="'+id+'">'+items.map(k=>option(k,t(k),value)).join('')+'</select>');
 return card(heading(t('guide'))+(d?'<small>'+esc(d.name)+' · '+dim(d.width,d.height,'mm')+' · '+number(d.hz)+' '+t('hz')+' · '+t('pressure')+' '+number(d.max_pressure)+'</small>':'<small>'+t('no')+'</small>')+
 '<div class="grid">'+choice('goal','mode',planMode,['minimal','quiet','fluid','balanced','custom'])+choice('styleChoice','scope',playStyle,d?.max_pressure===1?['both']:['hover','drag','both'])+'</div>'+
 '<small>'+t('steadyHint')+'</small><div id="proposal"></div><div class="buttons">'+
 button('suggest','previewPlan')+['A','B'].map(k=>button('bank:'+k,k,'','add')+button('recall:'+k,k,'flat','',!comparisons.has(profile().name+k))).join('')+'</div><small>'+t('abHelp')+'</small>');
}
function propose(){
 const {choice,measured}=assistantPlan();
 const f=choice?.[0];
 byId('proposal').innerHTML='<div class="stack">'+(measured?'RMS '+number(measured*1000)+' μm':'')+
 '<b>'+(f?t(f.kind)+' · '+(f.kind==='chatter'?number(f.value/100)+' '+t('mm'):number(f.value)+' '+t('ms'))+' · '+t(f.scope):t(choice?'bypass':'custom'))+'</b>'+
 '<small>'+t(f?helpKey(f.kind):'filterHelp')+'</small>'+(choice?button('usePlan','usePlan','primary',''):'')+'</div>';
 pendingPlan={choice,name:profile().name,device:device()?.name};
}
let pendingPlan;
function compareChain(k,storeOnly){
 const p=profile(),key=p.name+k;
 if(storeOnly){if(comparisons.size>=128&&!comparisons.has(key))comparisons.delete(comparisons.keys().next().value);comparisons.set(key,clone({filters:p.filters,bypass:p.bypass}));render();return}
 if(comparisons.has(key)){
  const apply=!dirty;
  if(!filterPolicy({...p,...comparisons.get(key)}))return;
  edit(()=>Object.assign(p,clone(comparisons.get(key))));
  if(apply&&dirty)save();
 }
}
function journalCard(){
 return card(heading(t('logs'))+select('level','log_level',config.log_level||'info',['off','error','info','debug'].map(k=>[k,t(k)]))+
 '<div class="grid"><input aria-label="'+esc(t('search'))+'" type="search" id="logSearch" placeholder="'+esc(t('search'))+'"><select id="logSeverity" aria-label="'+esc(t('level'))+'">'+['all','error','info','debug'].map(k=>option(k,t(k),'all')).join('')+'</select></div><small id="dropped"></small><pre id="log"></pre>'+button('exportLogs','export','','export'));
}
function refreshLogs(){
 const q=byId('logSearch').value.toLowerCase(),level=byId('logSeverity').value;
 const lines=statusData.logs.map(s=>s.replace(/^(\d{10,}) /,(_,n)=>new Date(Number(n)).toLocaleString(lang)+' ')).filter(s=>(level==='all'||s.toLowerCase().includes(' '+level+' '))&&s.toLowerCase().includes(q));
 byId('log').textContent=lines.join('\n')||'—';
 byId('dropped').textContent=t('lostLogs')+' · '+(statusData.log_dropped||0);
 return lines;
}
