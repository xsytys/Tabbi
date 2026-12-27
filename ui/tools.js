'use strict';
let conflicts=[],analysis=null,monitoring=false,finishing=false,pollTimer,accuracy=[],shareCandidate;
const targets=[[.5,.5],[.15,.15],[.85,.85],[.85,.15],[.15,.85]];
function metric(v){return Number.isFinite(v)?number(v):'—'}
function scheduleProbe(){
 clearTimeout(pollTimer);
 if(monitoring)pollTimer=setTimeout(()=>{
  if(!monitoring||document.hidden||!device()?.active)return stopProbe();
  command('analyze',{action:'poll',device:statusData.devices.indexOf(device())});
 },250);
}
function stopProbe(){
 clearTimeout(pollTimer);
 if(monitoring||finishing)command('analyze',{action:'stop'});
 monitoring=false;finishing=false;
}
document.addEventListener('visibilitychange',()=>{if(document.hidden)stopProbe()});
function spark(values){
 if(values.length<2)return '';
 const high=Math.max(...values)||1;
 return '<svg class="trace" viewBox="0 0 360 70" preserveAspectRatio="none"><polyline fill="none" stroke="currentColor" stroke-width="1.5" points="'+values.map((v,i)=>[round(i*360/(values.length-1)),round(67-64*v/high)].join(',')).join(' ')+'"/></svg>';
}
function trajectory(samples){
 const a=samples.filter(s=>s[3]&&s[4]&&(!s[7]||s[7]==='hover'||s[7]==='drag')).slice(-180);
 if(a.length<2)return '';
 const xy=a.flatMap(s=>s.slice(3,5)),xs=xy.map(v=>v[0]),ys=xy.map(v=>v[1]);
 const x=Math.min(...xs),y=Math.min(...ys);
 const k=Math.min(340/Math.max(.01,Math.max(...xs)-x),130/Math.max(.01,Math.max(...ys)-y));
 const line=col=>a.map((s,i)=>{
  const segment=i&&a[i-1][1]+1===s[1]&&(s.length<13||Number.isFinite(s[12]));
  return (segment?'L':'M')+round(10+(s[col][0]-x)*k)+' '+round(10+(s[col][1]-y)*k);
 }).join(' ');
 return '<small>'+esc(t('without'))+' / <b class="accent">'+esc(t('filters'))+'</b> · '+t('mm')+'</small><svg class="pathplot" viewBox="0 0 360 150">'+[3,4].map(i=>'<path stroke="'+(i===3?'var(--sub)':'currentColor')+'" stroke-width="'+(i===3?3:1.6)+'" fill="none" d="'+line(i)+'"/>').join('')+'</svg>';
}
function accuracyPlot(a){
 const m=a.samples.at(-1)?.[6];
 if(a.output||!m)return '';
 const i=accuracy.length;
 const target=targets[i];
 const err=i?Math.sqrt(accuracy.reduce((sum,v)=>sum+v*v,0)/i):null;
 const w=340,h=Math.max(1,w*m[3]/m[2]);
 const dot=(x,y,r,style)=>'<circle cx="'+round(x*w+10)+'" cy="'+round(y*h+10)+'" r="'+r+'" '+style+'/>';
 return '<details id="aim" '+(byId('aim')?.open?'open':'')+'><summary>'+t('accuracy')+' · '+i+'/5 · RMS '+metric(err)+' '+t('px')+'</summary><p>'+t('targetHelp')+'</p>'+
 (target?'<svg class="pathplot" viewBox="0 0 360 '+(h+20)+'">'+dot(...target,8,'fill="none" stroke="currentColor" stroke-width="2"')+dot(m[0]/m[2],m[1]/m[3],3,'fill="currentColor"')+'</svg>':'')+
 '<div class="buttons">'+button('mark','mark','','',!target||!monitoring||a.age_ms>500)+button('clearAim','reset')+'</div></details>';
}
function sessionReadout(a){
 const s=a.session;
 if(!s)return '';
 const counts=s.kinds;
 const details=[['out','lifted'],['aux','aux'],['other_hid','hidOther'],['unparsed','unparsed'],
  ['position_range','positionRange'],['pressure_range','pressureRange'],['outside_area','outsideArea']];
 const rows=details.filter(([k])=>counts[k]).map(([k,key])=>t(key)+' '+number(counts[k])).join(' · ');
 const activity=(name,m)=>'<div><b>'+t(name)+'</b> · '+number(m.count)+' · '+metric(m.hz)+' '+t('hz')+' · μ '+metric(m.processing_ns?.mean)+' ns</div>';
 const costs=s.stage_ns.flatMap((m,i)=>m?['<div>'+esc(t(a.filters[i]?.kind||'filters'))+' #'+(i+1)+' · μ '+metric(m.mean)+' ns · n '+m.n+'</div>']:[]).join('');
 return '<div class="stack session"><strong>'+t('session')+' · '+number(s.duration_ms/1000)+' s · '+number(s.recorded)+' '+t('packets')+'</strong>'+
 '<div>'+t('parsed')+' '+number(s.parsed)+' · '+t('rejected')+' '+number(s.rejected)+' · '+t('penRate')+' '+number(s.pen.count)+' · '+metric(s.pen.hz)+' '+t('hz')+'</div>'+
 '<div class="grid">'+activity('hover',s.hover)+activity('drag',s.drag)+'</div>'+
 (rows?'<small>'+rows+'</small>':'')+
 '<small>'+t('pauses')+' ≥ '+a.pause_ms+' '+t('ms')+' · '+(s.pauses_ms?.n||0)+' · max '+metric(s.pauses_ms?.max)+' '+t('ms')+' · '+t('missed')+' '+number(a.monitor_missed)+'</small>'+
 (costs?'<small>'+t('cost')+' · μ '+metric(s.filter_ns?.mean)+' ns'+costs+'</small>':'')+
 '<small>'+esc(a.parser)+' · HID ID '+Object.entries(s.report_ids).map(([id,n])=>'0x'+Number(id).toString(16).padStart(2,'0')+' × '+number(n)).join(' · ')+'</small></div>';
}
function readout(a){
 if(!a?.count)return '<small>'+t('noInput')+'</small>';
 const group=(key,s,unit,values)=>'<div class="card"><strong>'+t(key)+' · '+unit+'</strong>'+spark(values)+
 '<small>p50 '+metric(s?.p50)+' · p95 '+metric(s?.p95)+' · p99 '+metric(s?.p99)+' · σ '+metric(s?.sd)+' · max '+metric(s?.max)+'</small></div>';
 const last=a.samples.slice(-180);
 const times=last.flatMap((f,i)=>Number.isFinite(f[12])?[f[12]]:a.schema!==2&&i&&f[1]===last[i-1][1]+1?[(f[0]-last[i-1][0])/1000]:[]);
 const pen=last.filter(s=>s[7]==='drag'||s[7]==='hover'||(!s[7]&&s[3]));
 const costs=a.stage_ns.flatMap((s,i)=>s?['<div>'+esc(t(a.filters[i]?.kind||'filters'))+' #'+(i+1)+' · μ '+metric(s.mean)+' ns · p95 '+metric(s.p95)+' ns · n '+s.n+'</div>']:[]).join('');
 return '<div class="split"><b>'+esc(a.name)+' · '+esc(a.profile)+'</b><span>Tabbi '+esc(a.version)+'</span></div>'+
 sessionReadout(a)+detailsFor(a)+
 '<div class="split"><b>'+t('windowStats')+' · '+a.count+' '+t('packets')+'</b><span>HID '+metric(a.hid_hz)+' '+t('hz')+' · '+t('penRate')+' '+metric(a.hz)+' '+t('hz')+'</span></div>'+
 (a.pen_count===0?'<p class="danger">'+t('noPositions')+'</p>':
 '<div class="grid">'+group('penInterval',a.interval_ms,t('ms'),times)+group('processing',a.processing_ns,'ns',pen.map(s=>s[2]))+'</div>'+
 '<small>'+t('gaps')+' (>1.8 × p50) · '+metric(a.long_intervals)+'　'+t('spikes')+' (>3 × p50) · '+metric(a.spikes)+'</small>')+
 (costs?'<div class="num"><b>'+t('cost')+'</b> · Σ p50 '+metric(a.filter_ns?.p50)+' ns · p95 '+metric(a.filter_ns?.p95)+' ns'+costs+'</div>':'')+trajectory(last)+
 (a.noise_mm?'<div>'+t('noise')+' · RMS '+metric(a.noise_mm.rms*1000)+' μm · max '+metric(a.noise_mm.peak*1000)+' μm</div>':'')+
 (a.hover_units?'<div>'+t('hover')+' · '+t('raw')+' · p50 '+metric(a.hover_units.p50)+' · max '+metric(a.hover_units.max)+'</div>':'')+accuracyPlot(a);
}
function probeCard(){
 return card(heading(t('analyzer'))+'<small>'+t('measureHelp')+'</small><div class="buttons">'+button('probe',monitoring?'stop':'measure','primary','',finishing||!monitoring&&!device()?.active)+
 button('probeFile','export','','export',finishing||!analysis?.count)+'</div><div class="stack" id="metrics">'+(analysis?readout(analysis):'')+'</div>');
}
function conflictCard(){
 return conflicts.length?card('<strong class="danger">'+t('drivers')+' · '+esc(conflicts.join(', '))+'</strong><p>'+t('driverHelp')+'</p>'):'';
}
function exportData(cmd,data){
 const url=URL.createObjectURL(new Blob([data],{type:'application/json'}));
 const link=document.createElement('a');link.href=url;link.download='Tabbi-'+cmd+'.json';link.click();setTimeout(()=>URL.revokeObjectURL(url),20000);
}
function screenAnchor(){
 const {x,y,w,h}=extent('display')||{x:0,y:0,w:0,h:0};return {x,y,w,h};
}
function captureArea(){
 const p=profile();
 return clone({tablet:p.tablet,anchor:p.anchor||screenAnchor(),display:p.display,monitor:p.monitor,rotation:p.rotation,lock_aspect:p.lock_aspect,tablet_ratio:!!p.tablet_ratio,display_ratio:!!p.display_ratio,display_rotation:p.display_rotation||0});
}
function useArea(a,apply=false){
 const {tablet,display,anchor,rotation,monitor,lock_aspect,tablet_ratio=false,display_ratio=false,display_rotation=0}=a;
 edit(()=>Object.assign(profile(),clone({tablet,display,anchor,rotation,monitor,lock_aspect,tablet_ratio,display_ratio,display_rotation})));
 if(apply&&dirty)save();
}
const slots={};
function library(){
 const areas=config.areas||[];
 const entries=areas.map((a,i)=>({a,i})).sort((l,r)=>Number(r.a.favorite)-Number(l.a.favorite));
 return card(heading(t('library'),button('calc','calculator','','area'))+
 '<div class="buttons">'+['A','B'].map(k=>button('keep:'+k,k,'','add')+button('use:'+k,k,'flat','',!slots[k])).join('')+'</div><small>'+t('abHelp')+'</small>'+
 '<div class="split"><input id="areaName" maxlength="80" aria-label="'+esc(t('name'))+'" placeholder="'+esc(t('name'))+'">'+button('storeArea','add','','add',areas.length>=64)+'</div>'+
 entries.map(({a,i})=>'<div class="split"><span>'+esc(a.name)+' · '+(a.tablet.w?dim(a.tablet.w,a.tablet.h,'mm'):t('auto'))+'</span><div class="buttons">'+button('pickArea:'+i,'area','flat')+button('favArea:'+i,a.favorite?'★':'☆','flat','')+tool('delArea:'+i,'delete')+'</div></div>').join(''));
}
function fit(r,ratio){
 const w=Math.min(r.w,r.h*ratio),h=Math.min(r.h,r.w/ratio);
 return {x:r.x+(r.w-w)/2,y:r.y+(r.h-h)/2,w,h};
}
function gameRect(bounds,res,mode){
 const frame=fit(bounds,res.w/res.h);
 return mode==='field'?fit(frame,4/3):mode==='bars'?frame:{x:bounds.x,y:bounds.y,w:bounds.w,h:bounds.h};
}
function transferArea(a,oldTab,newTab,oldView,newView,mode){
 const size=(k)=>a[k]*(mode==='fraction'?newTab[k]/oldTab[k]:mode==='pixels'?newView[k]/oldView[k]:1);
 const w=size('w'),h=size('h');
 if(w>newTab.w+1e-8||h>newTab.h+1e-8||w<.001||h<.001)throw Error();
 return {w,h,x:clamp((a.x+a.w/2)*newTab.w/oldTab.w-w/2,0,Math.max(0,newTab.w-w)),y:clamp((a.y+a.h/2)*newTab.h/oldTab.h-h/2,0,Math.max(0,newTab.h-h))};
}
function calculator(){
 const view=extent('display'),pad=extent('tablet');
 if(!view)return notify(t('invalid'));
 const pair=(id,key,data,unit)=>'<div><small>'+esc(key)+' · '+t(unit)+'</small><div class="grid">'+['w','h'].map((k,i)=>wrap(t(i?'height':'width'),'<input type="number" step="any" min="0.001" max="'+(unit==='mm'?5000:100000)+'" id="'+id+k+'" value="'+(data?.[k]||'')+'" required>')).join('')+'</div></div>';
 const choice=(id,keys)=>'<select id="'+id+'">'+keys.map(k=>option(k,t(k),keys[0])).join('')+'</select>';
 dialog(t('calculator'),'<div id="calc" class="stack">'+pair('source',t('source')+' · '+t('tablet'),pad,'mm')+
 pair('size',t('area'),region('tablet'),'mm')+pair('dest',t('tablet'),pad,'mm')+
 pair('old',t('source')+' · '+t('display'),region('display'),'px')+pair('game','osu!',view,'px')+
 choice('frame',['fullScreen','bars','field'])+choice('scale',['actual','fraction','pixels'])+
 '<small>'+t('calcHelp')+'</small><b id="result"></b>'+button('convertArea','done','primary')+'</div>');
 const calc=byId('calc');
 calc.oninput=()=>calculate(false);
 calculate(false);
}
function calculate(commit){
 const result=byId('result');
 try{
  if(![...byId('calc').querySelectorAll('input')].every(el=>el.validity.valid))throw Error();
  const pair=id=>({w:byId(id+'w').valueAsNumber,h:byId(id+'h').valueAsNumber});
  const old=pair('source'),area=pair('size'),target=pair('dest'),b=extent('display');
  const current=region('tablet');
  area.x=current.w?current.x:(old.w-area.w)/2;
  area.y=current.h?current.y:(old.h-area.h)/2;
  if(area.w>old.w||area.h>old.h)throw Error();
  const display=gameRect(b,pair('game'),byId('frame').value);
  const tablet=transferArea(area,old,target,pair('old'),display,byId('scale').value);
  if(!Number.isFinite(tablet.x+tablet.y+tablet.w+tablet.h)||display.w<1||display.h<1)throw Error();
  result.textContent=dim(tablet.w,tablet.h,'mm')+' → '+dim(display.w,display.h,'px')+' · X '+number(centre(display,'x'))+' Y '+number(centre(display,'y'));
  if(commit){modal.close();useArea({...captureArea(),tablet,display,anchor:screenAnchor(),lock_aspect:false})}
 }catch{result.textContent=t('invalid')}
}
async function codeDialog(){
 try{
  const p=clone(profile());p.app='';p.device='';delete p.extensions;
  const stream=new Blob([JSON.stringify(p)]).stream().pipeThrough(new CompressionStream('deflate-raw'));
  const bytes=new Uint8Array(await new Response(stream).arrayBuffer());
  const code='TB1.'+btoa(String.fromCharCode(...bytes)).replaceAll('+','-').replaceAll('/','_').replace(/=+$/,'');
  dialog(t('share'),'<small>'+t('shareHelp')+'</small><textarea spellcheck="false" id="code" maxlength="32768">'+esc(code)+'</textarea><div class="buttons">'+button('selectCode','copy')+button('readCode','import')+'</div>');
  byId('code').select();
 }catch{notify(t('invalid'))}
}
async function readCode(){
 try{
  const text=byId('code').value.trim();
  if(!/^TB1\.[a-zA-Z0-9_-]{1,32764}$/.test(text))throw Error();
  const bytes=Uint8Array.from(atob(text.slice(4).replaceAll('-','+').replaceAll('_','/')),c=>c.charCodeAt(0));
  const reader=new Blob([bytes]).stream().pipeThrough(new DecompressionStream('deflate-raw')).getReader();
  const chunks=[];let size=0;
  for(;;){
   const {done,value}=await reader.read();if(done)break;
   size+=value.length;if(size>32768){await reader.cancel();throw Error()}
   chunks.push(value);
  }
  command('validate-profile',{profile:JSON.parse(await new Blob(chunks).text())});
 }catch{notify(t('invalid'))}
}
function handleTools(cmd,data){
 switch(cmd){
  case 'closing':return dialog(t('discard'),'<p>'+t('saveFirst')+'</p>'+button('unload','discard','danger'));
  case 'conflicts':conflicts=data;if(!conflicts.length&&route==='diagnostics')notify(t('drivers')+' · '+t('none'));if(!drag&&['home','diagnostics'].includes(route))render();return;
  case 'analyze':
   if(data?.finished){
    if(finishing){finishing=false;analysis=data;render()}
    return
   }
   if(!monitoring||data===true)return;
   analysis=data;
   if(byId('metrics')){byId('metrics').innerHTML=readout(data);main.querySelector('[data-act="probeFile"]').disabled=!data.count}
   scheduleProbe();return;
  case 'history':return dialog(t('history'),'<p>'+t('importWarn')+'</p>'+(data.map(n=>'<div class="split">'+esc(new Date(n/1000).toLocaleString(lang))+button('restore:'+n,'restore')+'</div>').join('')||t('none')));
  case 'validate-profile':
   shareCandidate=data;
   return dialog(t('share'),'<p>'+esc(data.name)+' · '+esc(t(data.mode))+' · '+data.filters.length+' '+t('filters')+'</p><p>'+t('shareHelp')+'</p>'+button('acceptCode','import','primary','',config.profiles.length>=64));
  case 'preview-import':
   return dialog(t('import'),'<p>'+t('importWarn')+'</p><p>'+t('profiles')+' · '+data.count+'</p>'+(data.skipped.length?'<p>'+t('unmapped')+'</p><pre>'+esc(data.skipped.join('\n'))+'</pre>':'')+button('confirm','import','primary'));
 }
}
function toolAction(cmd,arg,i){
 const p=profile();
 switch(cmd){
  case 'reportInfo':return service('report-info');
  case 'unload':return command('unload');
  case 'calc':return calculator();
  case 'convertArea':return calculate(true);
  case 'keep':slots[arg]=captureArea();render();return;
  case 'use':return useArea(slots[arg],!dirty);
  case 'storeArea':{
   const name=byId('areaName').value.trim();
   if(!name||config.areas?.some(a=>a.name===name))return notify(t('invalid'));
   return edit(()=>{(config.areas??=[]).push({...captureArea(),name,favorite:false})});
  }
  case 'pickArea':return useArea(config.areas[i]);
  case 'favArea':return edit(()=>config.areas[i].favorite=!config.areas[i].favorite);
  case 'delArea':return edit(()=>config.areas.splice(i,1));
  case 'copyProfile':{
   const source=config.profiles[Number(byId('copyFrom').value)];
   if(source)return edit(()=>{
    const {name,device,app,competitive}=p;
    const replacement={...clone(source),name,device,app,competitive,extensions:clone(source.extensions||[])};
    if(filterPolicy(replacement))Object.assign(p,replacement)
   });
   return;
  }
  case 'history':return command('history');
  case 'restore':modal.close();return command('restore',{id:i,revision});
  case 'share':return codeDialog();
  case 'readCode':return readCode();
  case 'selectCode':byId('code').select();if(!document.execCommand('copy'))notify('Ctrl+C');return;
  case 'acceptCode':{
   if(!shareCandidate)return;
   const candidate=shareCandidate;shareCandidate=null;modal.close();
   let n=1,name=candidate.name;
   while(config.profiles.some(q=>q.name===name))name=Array.from(candidate.name).slice(0,72).join('')+' ('+(++n)+')';
   return edit(()=>{config.profiles.push({...candidate,name});config.active=name;config.enabled=false});
  }
  case 'scan':return command('conflicts');
  case 'probe':
   if(finishing)return;
   if(monitoring){
    clearTimeout(pollTimer);monitoring=false;finishing=true;
    command('analyze',{action:'finish',device:statusData.devices.indexOf(device())});
    render();return
   }
   accuracy=[];analysis=null;monitoring=true;render();
   return command('analyze',{action:'start',device:statusData.devices.indexOf(device())});
  case 'probeFile':return exportData('metrics',JSON.stringify({...analysis,accuracy_px:accuracy}));
  case 'clearAim':accuracy=[];render();return;
  case 'mark':{
   const m=analysis?.samples.at(-1)?.[6],a=targets[accuracy.length];
   if(m&&a&&monitoring&&analysis.age_ms<=500)accuracy.push(Math.hypot(m[0]-m[2]*a[0],m[1]-m[3]*a[1]));
   if(byId('metrics'))byId('metrics').innerHTML=readout(analysis);
   return;
  }
 }
}
