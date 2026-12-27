// Run with Node.js. Pass --browser for the isolated Playwright + Edge suite.
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const read=file=>fs.readFileSync(path.join(__dirname,file),'utf8');
const codes=['en','ru','de','es','fr','pt-BR','zh-CN','ja','ko','vi'];
const languages=Object.fromEntries(codes.map(k=>[k,JSON.parse(read('locales/'+k+'.json'))]));
const en=Object.keys(languages.en).sort();
for(const [lang,dictionary] of Object.entries(languages)){
 assert.deepEqual(Object.keys(dictionary).sort(),en,lang);
 for(const value of Object.values(dictionary))assert.ok(typeof value==='string'&&value.trim().length,lang);
}
const js='const auditIndex='+read('audit.json')+';const pluginIndex='+read('catalog.json').replaceAll('<','\\u003c')+';\n'+read('extensions.js')+'\n'+read('tools.js')+'\n'+read('workbench.js')+'\n'+read('app.js');
for(const [_,key] of js.matchAll(/\bt\('([^']+)'\)/g))assert.ok(en.includes(key),key);
new Function('languages',js);
const html=read('index.html').replaceAll('__TABBI_NONCE__','dGFiYmkxMjM=').replace('/*STYLE*/',()=>read('style.css')).replace('/*I18N*/',()=>JSON.stringify(languages)).replace('/*APP*/',()=>js);
assert.ok(Buffer.byteLength(html)<1024*1024);
console.log(codes.length+' locales, '+en.length+' keys, '+Buffer.byteLength(html)+' bytes');
if(process.argv.includes('--browser'))run().catch(e=>{console.error(e);process.exitCode=1});
async function run(){
 const {chromium}=require('playwright');
 const browser=await chromium.launch({channel:'msedge',headless:true});
 const errors=[];
 try{
  const page=await browser.newPage({locale:'ru-RU',viewport:{width:1080,height:740}});
  page.setDefaultTimeout(4000);
  page.on('pageerror',e=>errors.push(e.message));
  page.on('console',e=>{if(e.type()==='error')errors.push(e.text())});
  await page.evaluate(()=>{
   const p={name:'Desktop',app:'',device:'',mode:'absolute',monitor:'',tablet:{w:0,h:0,x:0,y:0},display:{w:0,h:0,x:0,y:0},rotation:0,lock_aspect:false,limit:false,sensitivity_x:10,sensitivity_y:10,reset_ms:100,threshold:1,curve:[0,.25,.5,.75,1],tip:'left',buttons:['right','middle'],aux:[],filters:[]};
   const fixture={running:true,version:'1.0.1-beta.1',revision:1,devices:[],hid_count:12,models:361,logs:[],startup:false,monitors:[{x:0,y:0,w:1920,h:1080,name:'DISPLAY1',primary:true},{x:-1280,y:0,w:1280,h:720,name:'DISPLAY2',primary:false}],config:{language:'auto',theme:'system',advanced:false,auto_profile:false,updates:{repo:'local/example',beta:false,auto:true,sync:true,notifications:true},active:p.name,enabled:false,welcome:true,favorites:[],profiles:[p]}};
   window.fixture=fixture;
   let callback;
   window.commands=[];
   window.chrome.webview={
    addEventListener(type,cb){callback=cb},
    postMessage(text){
     const request=JSON.parse(text);
     const {cmd}=request;
     commands.push(request);
     if(cmd==='dirty'||cmd==='unload')return;
     if(cmd==='save'){fixture.config=request.config;fixture.revision++}
     if(cmd==='profile'){fixture.config.active=request.name;fixture.revision++}
     if(cmd==='startup')fixture.startup=request.enabled;
     if(cmd==='service'){
      const {op}=request, id='A'.repeat(64);
      const data=op==='report-info'?{host:window.testHost||'',version:fixture.version}:op==='send-report'?{sent:true}:op==='check'?{available:['app','core','host','plugins'],repo:'local/example',checked:Date.now(),sizes:{app:3145728},version:'1.0.1',notes:'<img id=unsafe>',channel:'stable'}:
        op==='fetch'?{downloaded:'app'}:op==='apply'?{restarting:true}:
        op==='stress'?{case:'test',version:'1.0.0',batch:128,reports:524288,digest:'abc',mean:50,p50:49,p95:55,p99:60,max:100}:
        op==='inspect'?[{name:'Example',type:'Sample.Filter',kind:'filter',properties:[{name:'K',value:1,type:'Single'}]}]:
        {fallback:op==='packages',catalog:[{Name:'HawkuFilters',Owner:'OTD',SHA256:id,PluginVersion:'1.0',SupportedDriverVersion:'0.6.1',Eligible:true},{Name:'Legacy',Owner:'Legacy',SHA256:'B'.repeat(64),PluginVersion:'1.0',SupportedDriverVersion:'1.0.0',Eligible:false}],installed:[{name:'Offline',id,refs:['0.6.1'],eligible:true,intact:true,approved:op==='trust'}]};
      setTimeout(()=>callback({data:{cmd,op,ok:true,data}}),1);return
     }
     if(cmd==='safe-mode'||cmd==='previous'){fixture.safe=cmd==='safe-mode';fixture.config.enabled=false;fixture.revision++}
     if(cmd==='preview-import'){setTimeout(()=>callback({data:{cmd,ok:true,data:{count:1,revision:fixture.revision,skipped:['<img id=unsafe>']}}}),1);return}
     const data=cmd==='conflicts'?[]:cmd==='validate-profile'?request.profile:cmd==='analyze'?request.action==='stop'?true:{...structuredClone(window.testMeasurement),finished:request.action==='finish'}:structuredClone(fixture);
     if(cmd==='status'&&request.revision===data.revision)delete data.config;
     setTimeout(()=>callback({data:{cmd,ok:true,data}}),1);
    }
   };
  });
  const click=key=>page.locator('dialog[open] [data-act="'+key+'"],body:not(:has(dialog[open])) [data-act="'+key+'"]').first().click();
  const field=key=>page.locator('main [data-path="'+key+'"]');
  const screenshot=async name=>{if(process.argv.includes('--screens'))await page.screenshot({path:path.join(__dirname,'..','build','publication','screens',name+'.png')})};
  await page.setContent(html);
  await page.waitForSelector('dialog[open]');
  const blocked = await page.evaluate(async () => {
    const seen = new Promise(resolve=>document.addEventListener('securitypolicyviolation',e=>resolve(e.effectiveDirective),{once:true}));
    const probe=document.createElement('script');
    probe.textContent='window.untrustedRan=true';document.body.append(probe);
    return (await Promise.race([seen,new Promise(resolve=>setTimeout(resolve,1500))]))==='script-src-elem' && !window.untrustedRan;
  });
  if(!blocked)throw Error('Inline JS policy');
  const violation=errors.findIndex(e=>e.includes('script-src')&&e.includes('inline'));
  if(violation>=0)errors.splice(violation,1);
  await screenshot('wizard');
  await click('wizard:2');await click('wizard:3');
  await page.evaluate(()=>{
   automatic=['sync'];automaticCheck();
   if(commands.some(c=>c.auto))throw Error('Network before first setup');
   automatic=[];
  });
  for(const key of ['auto','sync'])await page.locator('dialog input[data-path="updates.'+key+'"]').uncheck();
  await click('finish');
  await page.waitForFunction(()=>!document.querySelector('#shell').inert&&!baseline.welcome);
  assert.equal(await page.evaluate(()=>fixture.config.updates.auto||fixture.config.updates.sync),false);
  if(process.argv.includes('--screens')){
   await page.waitForSelector('#toast',{state:'hidden',timeout:8000});
   for(const lang of ['en','ru']){
    await page.evaluate(code=>{config.language=code;render()},lang);
    await screenshot('home-'+lang);
    await click('go:area');await screenshot('area-'+lang);await click('go:home')
   }
   await page.evaluate(()=>{config.language='auto';render()});
  }
  await click('go:filters');
  assert.equal(await page.locator('[data-act=dllManager]').count(),1);
  await click('go:settings');await field('level').selectOption('advanced');
  await click('go:filters');await click('dllManager');
  await page.waitForSelector('#dllSearch');
  assert.ok(await page.evaluate(()=>byId('dllList').textContent.includes(t('catalogFallback'))));
  await page.evaluate(()=>{
   const value='"><i id=unsafe>';
   dllSearch=sourceFile=value;dllDialog();
   if(byId('unsafe')||byId('dllPath').value!==value||byId('dllSearch').value!==value)throw Error('Plugin field roundtrip');
   sourceFile='';
  });
  await page.locator('#dllSearch').fill('legacy');
  assert.equal(await page.locator('#dllRemote option').count(),1);
  assert.equal(await page.locator('[data-act=dllInstall]').isDisabled(),true);
  await page.locator('#dllSearch').fill('Hawku');
  assert.equal(await page.locator('#dllRemote option').count(),1);
  await click('dllTrust:0');await click('confirmed');
  await click('dllInspect:0');await click('dllAdd:0');
  await click('dllAccept');assert.equal(await page.evaluate(()=>profile().extensions[0].settings.K),1);
  await click('go:profiles');await field('p.competitive').check();await click('go:filters');
  assert.equal(await field('p.extensions.0.enabled').isChecked(),true);
  assert.equal(await field('p.extensions.0.enabled').isDisabled(),false);
  await field('p.extensions.0.enabled').uncheck();
  await click('dllEdit:0');
  await page.locator('#dllFields input').fill('3');
  await click('dllAccept');
  assert.equal(await page.evaluate(()=>profile().extensions[0].enabled),false);
  assert.equal(await page.evaluate(()=>profile().extensions[0].settings.K),3);
  assert.equal(await page.evaluate(()=>pluginAdvice.every(x=>!!adviceFor(x.id,x.type))),true);
  await click('dllRemove:0');await click('go:profiles');await field('p.competitive').uncheck();await click('apply');await page.waitForFunction(()=>!busy);
  await click('go:profiles');
  await page.locator('#file').setInputFiles({name:'settings.json',mimeType:'application/json',buffer:Buffer.from('{"Profiles":[]}')});
  await page.waitForSelector('dialog[open] [data-act=confirm]');assert.equal(await page.locator('#unsafe').count(),0);
  await click('confirm');
  await page.waitForFunction(()=>!busy&&commands.some(c=>c.cmd==='import'&&c.revision===fixture.revision));
  await click('go:settings');
  await page.evaluate(()=>{hasPublisher=true;config.updates.repo='local/example';render()});
  await page.evaluate(()=>{
   baseline.updates.repo='local/example';
   baseline.updates.auto=true;
   service('check',{auto:true})
  });
  await page.waitForSelector('#updateNotice:not([hidden])');
  assert.equal(await page.locator('#unsafe').count(),0);
  await click('updateLater');
  assert.equal(await page.locator('#updateNotice').isVisible(),false);
  await page.evaluate(()=>{showUpdate(releaseInfo)});
  assert.equal(await page.locator('#updateNotice').isVisible(),false);
  await page.evaluate(()=>{laterVersion='';showUpdate(releaseInfo)});
  await click('skipVersion');
  await page.waitForFunction(()=>commands.some(c=>c.op==='skip-version'&&c.version==='1.0.1')&&!serviceBusy);
  await page.evaluate(()=>{
   showUpdate({...releaseInfo,skipped:true});
   if(!byId('updateNotice').hidden)throw Error('Skipped release');
   baseline.updates.notifications=false;showUpdate(releaseInfo);
   if(!byId('updateNotice').hidden)throw Error('Muted notice');
   baseline.updates.notifications=true;showUpdate(releaseInfo)
  });
  await click('updateNow');await page.waitForFunction(()=>!serviceBusy&&downloaded==='app');
  assert.equal(await page.evaluate(()=>commands.some(c=>c.op==='apply')),false);
  await click('checkUpdates');await page.waitForSelector('[data-act="getPack:host"]');assert.equal(await page.locator('#unsafe').count(),0);await click('getPack:app');await click('applyPack:app');
  assert.equal(await page.evaluate(()=>commands.some(c=>c.op==='apply')),false);
  await click('confirmed');await page.waitForFunction(()=>commands.some(c=>c.op==='apply'&&c.confirm)&&!serviceBusy);
  await page.evaluate(()=>{
   const v={repo:'local/example',channel:'stable',version:'1.0.2',available:['app'],notes:''};
   const u=baseline.updates;u.repo=v.repo;u.beta=false;
   backgroundTask=true;handleService('check',true,v);
   if(!releaseInfo)throw Error('Valid release dropped');
   u.beta=true;accept({config:baseline,revision});
   if(releaseInfo||!byId('updateNotice').hidden)throw Error('Stale channel');
   handleService('check',true,v);
   if(releaseInfo)throw Error('Late response from old channel');
   u.beta=false;accept({config:baseline,revision});
   handleService('check',false,null,'Channel manifest not found');
   if(serviceError)throw Error('Background error leaked');
   backgroundTask=false;handleService('check',false,null,'Channel manifest not found');
   if(serviceError!==t('noChannel'))throw Error('Missing channel');
   serviceError='';handleService('apply',true,{installed:'locales'});
   if(serviceNotice!==t('dataUpdated')||!commands.some(c=>c.cmd==='status'&&c.revision===null))throw Error('Live pack refresh');
   handleService('apply',true,{installed:'catalog'});
   if(serviceNotice!==t('restartCatalog'))throw Error('Missing restart hint');
   handleService('apply',false,null,'IPC busy');
   if(busy||serviceBusy||byId('shell').inert)throw Error('Locked after failure');
  });
  await click('safeNow');await click('confirmed');await page.waitForFunction(()=>statusData.safe&&!busy);
  await click('restoreLast');await click('confirmed');await page.waitForFunction(()=>!statusData.safe&&!busy);
  await click('go:home');
  assert.equal(await page.locator('h1').innerText(),'Обзор');
  await click('go:area');
  await screenshot('mapping');
  await field('p.display.w').fill('1400');await page.keyboard.press('Tab');
  await click('undo');await click('redo');await click('apply');
  await page.waitForFunction(()=>fixture.config.profiles[0].display.w===1400);
  await page.evaluate(()=>{
   fixture.devices=[{name:'Device <img onerror=alert()>',width:152,height:95,max_x:15200,max_y:9500,max_pressure:2047,pen_buttons:2,aux_buttons:4,parser:'Test',active:true,error:'',packets:100,rejected:0,hz:120,x:.1,y:.3,pressure:.4,tilt_x:0,tilt_y:0,buttons:0,aux:0,profile:'Desktop'}];
   fixture.logs=['<img id="unsafe" onerror="alert()">'];
  });
  await click('detect');await page.waitForSelector('#view-tablet .corner');
  await page.waitForFunction(()=>!busy&&statusData.devices.length===1);
  const handle=page.locator('#view-tablet .corner');
  await handle.hover();
  const corner=await handle.boundingBox();
  await page.mouse.down();await page.mouse.move(corner.x-60,corner.y-25,{steps:4});await page.mouse.up();
  await page.waitForFunction(()=>!drag&&dirty&&profile().tablet.w>0&&profile().tablet.w<152);
  assert.equal(+await field('p.tablet.w').inputValue(),await page.evaluate(()=>+precise(profile().tablet.w)));
  await click('raw');await page.locator('#rawUnits').selectOption('pct');await page.locator('#raw-X2').fill('50');
  await page.locator('#raw-X1').fill('0');await click('convert');assert.equal(await field('p.tablet.w').inputValue(),'76');await click('undo');
  await click('raw');await page.locator('#raw-X2').fill('12000');await click('convert');
  assert.equal(await field('p.tablet.w').inputValue(),'120');
  assert.equal(await field('p.tablet.x').inputValue(),'60');
  await click('raw');
  assert.equal(await page.locator('#raw-X2').inputValue(),'12000');
  await page.locator('#raw-X1').fill('12000');
  assert.equal(await page.locator('[data-act=convert]').isDisabled(),true);
  await click('close');
  await click('centre:tablet');
  assert.equal(await field('p.tablet.x').inputValue(),'76');
  await field('p.tablet_ratio').check();
  await field('p.tablet.w').fill('60.125');await page.keyboard.press('Tab');
  assert.equal(await field('p.tablet.x').inputValue(),'76');
  await field('p.tablet_ratio').uncheck();
  await click('in:tablet');await click('out:tablet');
  await field('p.display_rotation').fill('23.5');await page.keyboard.press('Tab');
  assert.match(await page.locator('#view-display g').getAttribute('transform'),/rotate\(23.5 /);
  await click('undo');
  assert.equal(await field('p.display_rotation').inputValue(),'0');
  await click('calibrate');
  await page.evaluate(()=>fixture.devices[0].packets++);
  await page.waitForFunction(()=>calibration.last===101);
  await page.evaluate(()=>Object.assign(fixture.devices[0],{x:.9,y:.8,packets:102}));
  await click('bounds');
  assert.equal(await field('p.tablet.w').inputValue(),'121.6');
  await click('go:pen');await screenshot('pen');
  await field('p.aux.3').selectOption('capture');await page.keyboard.press('A');
  assert.equal(await field('p.aux.3').inputValue(),'key:65');
  await click('go:filters');await click('add:smooth');await click('add:deadzone');await click('up:1');
  await page.locator('#pluginFile').setInputFiles(path.join(__dirname,'../examples/steady.json'));
  await page.waitForSelector('[data-path="p.filters.2.enabled"]');
  assert.equal(await field('p.filters.2.enabled').isChecked(),false);
  await field('p.filters.2.enabled').check();
  await page.evaluate(async()=>{const old=profile().filters[2].plugin;await loadPlugin(new File([JSON.stringify({...old,version:old.version+1})],'steady.json'))});
  assert.equal(await field('p.filters.2.enabled').isChecked(),true);
  await click('go:profiles');
  await field('p.competitive').click();
  assert.equal(await field('p.competitive').isChecked(),true);
  assert.equal(await page.evaluate(()=>profile().filters[2].enabled),true);
  await click('go:filters');await field('p.filters.2.enabled').uncheck();await click('go:profiles');
  await field('p.competitive').check();
  await page.waitForSelector('#main strong');
  await page.evaluate(()=>command('status'));
  await page.waitForFunction(()=>statusPending===0&&dirty&&statusData.config.profiles.length===1);
  assert.equal(await field('p.competitive').isChecked(),true);
  await click('duplicate');
  await field('p.name').fill('Profile 2');await page.keyboard.press('Tab');await click('apply');
  await page.waitForFunction(()=>!busy&&fixture.config.profiles.length===2);
  assert.deepEqual(await page.evaluate(()=>fixture.config.profiles[0].aux),['','','','key:65']);
  assert.equal(await page.evaluate(()=>fixture.config.profiles[1].competitive),true);
  assert.equal(await page.evaluate(()=>fixture.config.profiles[1].filters[0].kind),'deadzone');
  assert.equal(await page.evaluate(()=>fixture.config.profiles[1].filters[2].plugin.id),'steady');
  assert.equal(await page.evaluate(()=>fixture.config.profiles[1].name),'Profile 2');
  assert.equal(await page.evaluate(()=>fixture.config.profiles[0].name),'Desktop');
  await page.keyboard.press('Control+1');
  await page.waitForFunction(()=>!busy&&config.active==='Desktop'&&fixture.config.active==='Desktop');
  await page.keyboard.press('Control+2');
  await page.waitForFunction(()=>!busy&&config.active==='Profile 2'&&fixture.config.active==='Profile 2');
  await click('go:area');
  await field('p.monitor').selectOption('DISPLAY1');
  await click('keep:A');
  await click('calc');
  await page.locator('#frame').selectOption('field');
  await page.locator('#gamew').fill('1280');await page.locator('#gameh').fill('720');
  await click('convertArea');
  assert.equal(await field('p.display.w').inputValue(),'1440');
  assert.equal(await field('p.display.x').inputValue(),'960');
  await click('keep:B');
  await click('use:A');
  await click('use:B');
  assert.equal(await field('p.display.w').inputValue(),'1440');
  await page.locator('#areaName').fill('test <img id=unsafe>');
  await click('storeArea');await click('favArea:0');await click('pickArea:0');
  assert.equal(await page.evaluate(()=>config.areas[0].favorite),true);
  assert.deepEqual(await page.evaluate(()=>transferArea({w:40,h:30,x:30,y:10},{w:100,h:50},{w:200,h:100},{w:1920,h:1080},{w:3840,h:2160},'pixels')),{x:60,y:20,w:80,h:60});
  assert.deepEqual(await page.evaluate(()=>gameRect({x:-1920,y:0,w:1920,h:1080},{w:1280,h:1024},'bars')),{x:-1635,y:0,w:1350,h:1080});
  await click('go:filters');await click('add:chatter');await field('p.filters.3.scope').selectOption('hover');
  await click('add:smooth_ms');await field('p.filters.4.scope').selectOption('drag');await field('p.bypass').check();
  await click('go:profiles');await click('share');
  assert.match(await page.locator('#code').inputValue(),/^TB1\./);
  await click('readCode');await click('acceptCode');
  assert.deepEqual(await page.evaluate(()=>profile().filters.map(f=>f.scope).slice(-2)),['hover','drag']);
  assert.equal(await page.evaluate(()=>config.enabled),false);
  await click('copyProfile');
  await click('discard');
  await page.evaluate(()=>{
   window.testMeasurement={count:2,hz:200,name:'<img id=unsafe>',profile:'Desktop',samples:[[0,1,1000,[10,20],[10,20],3,[1,1,1920,1080]],[5000,2,900,[11,21],[10,20],4,[960,540,1920,1080]]],stage_ns:[],interval_ms:{p50:5},processing_ns:{p50:950},age_ms:0,output:false,monitor_missed:0,filters:[]};
  });
  await click('go:diagnostics');await click('reportInfo');
  await page.waitForSelector('#reportPreview');
  assert.equal(await page.locator('#reportConsent').count(),0);
  assert(await page.locator('#sendReport').isDisabled());
  await click('close');
  await page.evaluate(()=>window.testHost='reports.invalid');
  await click('reportInfo');await page.waitForSelector('#reportConsent');
  assert(await page.locator('#sendReport').isDisabled());
  const preview=JSON.parse(await page.locator('#reportPreview').textContent());
  assert.deepEqual(Object.keys(preview),['schema','version','tablet','reader','rejected','multiDisplay','logOverflow','safeMode']);
  await page.check('#reportConsent');await page.click('#sendReport');
  await page.waitForFunction(()=>!serviceBusy&&!modal.open);
  const sent=await page.evaluate(()=>commands.filter(c=>c.op==='send-report'));
  assert.equal(sent.length,1);assert.equal(sent[0].confirm,true);
  assert.deepEqual({schema:1,version:preview.version,...sent[0].report},preview);
  await click('reportInfo');await page.waitForSelector('#reportConsent');
  assert(!await page.isChecked('#reportConsent'));await click('close');
  await page.evaluate(()=>delete window.testHost);
  await click('openDiag');await click('runBench');await page.waitForSelector('main table');
  await page.evaluate(async()=>{
   const version='<i id=unsafe>1.0</i>';
   await loadBench(new Blob([JSON.stringify({...stressNow,version})]));
   if(byId('unsafe')||byId('comparisonVersion')?.textContent!==version)throw Error('Benchmark label');
  });
  await click('probe');
  await page.waitForSelector('#metrics .trace');
  await page.locator('#aim summary').click();await page.keyboard.press('Space');
  await page.waitForFunction(()=>accuracy.length===1);
  assert.equal(await page.evaluate(()=>accuracy[0]),0);
  await page.evaluate(()=>{
   const empty={count:0,hz:null,processing_ns:null};
   window.testMeasurement={...testMeasurement,schema:2,count:512,pen_count:0,version:'1.0.0',hz:null,hid_hz:20,pause_ms:100,parser:'IntuosReportParser',
    samples:[[0,1,530,null,null,null,null,'other_hid',3,10,null,[3,0],null]],
    session:{recorded:600,parsed:88,rejected:0,kinds:{other_hid:512},pen:{...empty,count:88,hz:125},hover:empty,drag:empty,duration_ms:30000,report_ids:{3:512},stage_ns:[],pauses_ms:{n:2,max:5050}}};
  });
  await click('probe');
  await page.waitForFunction(()=>analysis?.finished===true);
  assert.match(await page.locator('#metrics').innerText(),/HID 20/);
  assert.match(await page.locator('#metrics .session').innerText(),/600/);
  assert.equal(await page.locator('#metrics .danger').count(),1);
  assert.equal(await page.locator('#metrics .trace').count(),0);
  assert.equal(await page.locator('[data-act=probeFile]').isDisabled(),false);
  await page.evaluate(()=>{
    let result;
    const old=exportData;
    try{exportData=(_,s)=>result=JSON.parse(s);dispatch('probeFile')}finally{exportData=old}
    if(result.session.recorded!==600||result.accuracy_px[0]!==0||!result.finished)throw Error('Stale metrics export');
  });
  await click('go:filters');
  assert.equal(await field('p.filters.2.enabled').isDisabled(),false);
  assert.equal(await field('p.filters.2.enabled').isChecked(),false);
  await click('catalog');
  assert.equal(await page.locator('#pkgList section').count(),3);
  await page.locator('#pkgSearch').fill('ScriptRunner');
  assert.equal(await page.locator('#pkgList [data-act^="install"]').count(),0);
  assert.equal(await page.locator('#pkgList .danger').count(),1);
  await page.locator('#pkgSearch').fill('');
  await page.locator('#order').selectOption('author');
  assert.equal(await page.locator('#pkgList section').count(),59);
  await page.locator('#compatibility').selectOption('supported');
  await click('install:HawkuV1');await click('install:Hawku');
  await click('install:Devocub');await click('install:KuuubeRaw');
  await page.locator('#compatibility').selectOption('installed');
  assert.equal(await page.locator('#pkgList section').count(),3);
  await click('uninstall:5');await click('close');
  assert.equal(await field('p.filters.4.enabled').isDisabled(),false);
  assert.equal(await page.evaluate(()=>profile().filters[3].kind),'Hawku');
  const offset=page.locator('.param:has([data-path="p.filters.4.adaptive.2"]) [data-scalar]');
  await offset.fill('1.125');await page.keyboard.press('Tab');
  assert.equal(await page.evaluate(()=>profile().filters[4].adaptive[2]),1.125);
  await field('p.filters.4.adaptive.0').fill('8');await click('param:4-1');
  assert.equal(await field('p.filters.4.adaptive.0').inputValue(),'3');
  await field('p.filters.3.scope').selectOption('drag');await click('stageReset:3');
  assert.equal(await field('p.filters.3.scope').inputValue(),'both');
  await click('bank:A');
  await page.locator('#goal').selectOption('quiet');
  assert.equal(await page.evaluate(()=>profile().filters.length),5);
  await click('usePlan');assert.equal(await page.evaluate(()=>profile().filters.at(-1).kind),'chatter');
  await click('bank:B');await click('recall:A');
  assert.equal(await page.evaluate(()=>profile().filters.length),5);
  await click('recall:B');await click('undo');
  assert.equal(await page.evaluate(()=>profile().filters.length),5);
  await click('go:profiles');assert.equal(await page.locator('[data-act="fair"]').count(),0);
  await click('go:diagnostics');
  await page.evaluate(()=>{fixture.logs=statusData.logs=['1000000000000 Info hello','1000000000001 Error test'];refreshLogs()});
  await page.locator('#logSeverity').selectOption('error');
  await page.evaluate(()=>{fixture.logs=statusData.logs=['1000000000000 Info hello','1000000000001 Error test'];refreshLogs()});
  assert.equal(await page.evaluate(()=>{byId('logSearch').value='test';return refreshLogs().length}),1);
  await click('go:settings');await field('theme').selectOption('dark');
  await page.evaluate(()=>{fixture.config.enabled=true;fixture.revision++;command('status')});
  await page.waitForFunction(()=>statusData.revision===fixture.revision);
  assert.equal(await field('theme').inputValue(),'dark');
  assert.equal(await page.locator('[data-act=apply]').isDisabled(),true);
  await click('discard');
  assert.equal(await field('theme').inputValue(),'system');
  await field('theme').selectOption('dark');
  await page.keyboard.press('Control+k');await click('star:settings');await click('close');
  await click('go:diagnostics');await screenshot('dark');
  assert.equal(await page.locator('#unsafe,img').count(),0);
  await click('go:home');await screenshot('device');
  for(const [width,height] of [[1080,740],[675,500],[490,510]]){
   await page.setViewportSize({width,height});
   for(const code of codes){
    await page.evaluate(code=>{
     config.language=code;
     for(const route of routes){
      navigate(route);
      for(const el of document.querySelectorAll('main,aside,header,#actions,.card')){
       if(el.scrollWidth>el.clientWidth+1)throw Error([code,innerWidth,route,el.className,el.scrollWidth,el.clientWidth].join(' '));
      }
     }
     for(const step of [1,2,3]){
      wizard(step);
      if(modal.scrollWidth>modal.clientWidth+1)throw Error('Wizard overflow '+code+' '+step);
     }
     modal.close();
    },code);
   }
  }
  assert.deepEqual(errors,[]);
  console.log('Edge UI tests passed');
 }finally{await browser.close()}
}
