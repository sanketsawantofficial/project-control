web <<'J'
const w=require('/tmp/pw/w.js');(async()=>{const {b}=await w.open();const c=await b.newContext();const p=await c.newPage();
for(const [n,W,H] of [['tab',820,1180],['tabl',1180,820],['tiny',320,568],['wide',2560,1300]]){await p.setViewportSize({width:W,height:H});await p.goto(w.SITE);await p.waitForTimeout(1200);await w.shot(p,n);console.log(n,'sideways',await p.evaluate(()=>document.documentElement.scrollWidth-innerWidth))}
console.log('sw',await p.evaluate(async()=>!!(await navigator.serviceWorker?.getRegistration())),'manifest',await p.evaluate(()=>document.querySelector('link[rel=manifest]')?.href||'none'));
await c.setOffline(true);try{await p.reload({timeout:8000});console.log('offline',await p.title());await w.shot(p,'offline')}catch(e){console.log('offline: no page',e.message.split('\n')[0])}await c.setOffline(false);
const s=await c.newCDPSession(p);await s.send('Network.emulateNetworkConditions',{offline:false,latency:400,downloadThroughput:50000,uploadThroughput:50000});const c0=Date.now();await p.setViewportSize({width:390,height:844});await s.send('Network.clearBrowserCache');await p.goto(w.SITE,{waitUntil:'commit'});await p.locator('h1').first().waitFor();console.log('slow 3G: title after',Date.now()-c0,'ms');await p.waitForTimeout(2000);await w.shot(p,'slow3s');await p.waitForLoadState('load',{timeout:60000}).catch(()=>{});console.log('all loaded',Date.now()-c0);
await b.close()})()
J
