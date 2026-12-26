// Render the in-app vector artwork at GitHub's social preview size.
const fs=require('node:fs');
const {chromium}=require('playwright');
const mark=fs.readFileSync('ui/tabbi.svg','utf8').replace('<svg ','<svg x="0" y="0" width="82" height="82" ');
const tablet=fs.readFileSync('ui/index.html','utf8').split('<template id="tablet-art">')[1].split('</template>')[0].replace('<svg ','<svg x="648" y="44" width="590" height="384" ');
const header='<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="460" viewBox="0 0 1280 460" role="img" aria-label="Tabbi, a pen tablet driver for Windows">';
const content='' +
 '<defs><linearGradient id="lilac" x2="1" y2=".6"><stop stop-color="#f8f9ff"/><stop offset="1" stop-color="#d8d1ff"/></linearGradient></defs>'+
 '<rect width="1280" height="460" rx="32" fill="url(#lilac)"/>'+
 '<g transform="translate(82 102)" font-family="Segoe UI,Arial,sans-serif" fill="#1d2032">'+mark+
 '<text x="106" y="69" font-size="80" font-weight="700" letter-spacing="-3">Tabbi</text>'+
 '<text y="171" font-size="44" font-weight="600" letter-spacing="-1">Your pen, your workspace.</text>'+
 '<text y="234" font-size="28" fill="#504977">Pen tablet driver for Windows 10 &amp; 11</text></g>'+tablet;
fs.mkdirSync('docs/images',{recursive:true});
fs.writeFileSync('docs/images/banner.svg',header+content+'</svg>\n');
(async()=>{
 const browser=await chromium.launch({channel:'msedge',headless:true});
 try {
  const page=await browser.newPage({viewport:{width:1280,height:640}});
  await page.setContent('<style>body{margin:0;background:#e8e4ff}svg{display:block}</style>'+header.replaceAll('460','640')+'<g transform="translate(0 90)">'+content+'</g></svg>');
  await page.screenshot({path:'docs/images/social-preview.png'});
 } finally {await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
