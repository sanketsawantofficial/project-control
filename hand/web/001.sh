mkdir -p /tmp/pw && cd /tmp/pw && npm init -y >/dev/null && npm i --ignore-scripts --no-audit --no-fund playwright-core@1.63.0 axe-core@4 2>&1 | tail -2
google-chrome --version
sudo apt-get install -y -qq xvfb fonts-noto-core >/dev/null 2>&1; which xvfb-run
cat > /tmp/pw/w.js <<'J'
const { chromium } = require('playwright-core');
const OUT=process.env.OUT, STEP=process.env.STEP, SITE='https://krez-control.netlify.app';
let n=0;
exports.SITE=SITE;
exports.open=async(o={})=>{const b=await chromium.launch({channel:'chrome',headless:true});const c=await b.newContext({viewport:{width:1440,height:900},colorScheme:'dark',acceptDownloads:true,...o});const p=await c.newPage();
 p.log=[];p.on('console',m=>{if(['error','warning'].includes(m.type()))p.log.push(m.type()+': '+m.text().slice(0,250))});p.on('pageerror',e=>p.log.push('PAGEERROR '+e.message));p.on('response',r=>{if(r.status()>=400)p.log.push(r.status()+' '+r.url())});p.on('requestfailed',r=>p.log.push('FAILED '+r.url()+' '+r.failure()?.errorText));return {b,c,p}};
exports.shot=async(p,w,o={})=>{const f=`${STEP}-${String(++n).padStart(2,'0')}-${w}.jpg`;await p.screenshot({path:`${OUT}/${f}`,type:'jpeg',quality:80,...o});console.log('shot',f)};
exports.over=p=>p.evaluate(()=>{const w=document.documentElement.clientWidth;const bad=[];for(const e of document.querySelectorAll('body *')){const r=e.getBoundingClientRect();if(r.width&&r.right>w+1&&getComputedStyle(e).position!=='fixed'){let a=e.parentElement,h=false;while(a&&a!==document.body){if(/hidden|auto|scroll|clip/.test(getComputedStyle(a).overflowX)){h=true;break}a=a.parentElement}if(!h)bad.push(e.tagName+'.'+e.className+' '+Math.round(r.right))}}return {sw:document.documentElement.scrollWidth,w,bad:bad.slice(0,5)}});
J
echo ok
