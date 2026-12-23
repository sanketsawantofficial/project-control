web <<'J'
const w=require('/tmp/pw/w.js');
(async()=>{ const r=await w.open(); const p=r.page||r; 
for (const [n,W,H] of [['tab',820,1180],['tabl',1180,820],['tiny',320,568],['wide',2560,1300]]) { await p.setViewportSize({width:W,height:H}); await p.goto(w.SITE,{waitUntil:'load'}); await p.waitForTimeout(1500); await w.shot(p,n); console.log(n, await p.evaluate(()=>document.documentElement.scrollWidth-innerWidth)); }
const c=p.context(); console.log('sw', await p.evaluate(async()=>{const x=await navigator.serviceWorker?.getRegistration(); return !!x})); console.log('manifest', await p.evaluate(()=>document.querySelector('link[rel=manifest]')?.href||'none'));
await c.setOffline(true); try{ await p.reload({timeout:8000}); console.log('offline title', await p.title()); await w.shot(p,'offline')}catch(e){console.log('offline fails', e.message.split('\n')[0])}
process.exit(0)})()
J
