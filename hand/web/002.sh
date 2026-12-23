web <<'J'
const w=require('/tmp/pw/w.js');(async()=>{
const {b,p}=await w.open();
const seen=new Set(['/']),q=['/'],ext=new Set(),ids={};const links=[];
while(q.length){const u=q.shift();const r=await p.goto(w.SITE+u,{waitUntil:'load'}).catch(e=>({status:()=>e.message}));
 const d=await p.evaluate(()=>({t:document.title,h1:[...document.querySelectorAll('h1')].map(e=>e.innerText),ids:[...document.querySelectorAll('[id]')].map(e=>e.id),a:[...document.querySelectorAll('a[href]')].map(e=>e.getAttribute('href')),noalt:[...document.images].filter(i=>!i.hasAttribute('alt')).length,broken:[...document.images].filter(i=>i.complete&&!i.naturalWidth&&i.loading!='lazy').map(i=>i.src)}));
 ids[u]=d.ids;console.log(u,r.status(),'|',d.t,'|',d.h1.join('/'),'| noalt',d.noalt,'broken',d.broken.join(' '));
 for(const h of d.a){links.push([u,h]);if(h.startsWith('http')){if(!h.startsWith(w.SITE))ext.add(h);continue}if(h.startsWith('#')||h.startsWith('mailto'))continue;const c=h.split('#')[0]||'/';if(!seen.has(c)){seen.add(c);q.push(c)}}}
for(const [u,h] of links){if(h.includes('#')&&!h.startsWith('http')){const [pp,i]=h.split('#');const t=ids[pp||u];if(t&&i&&!t.includes(decodeURIComponent(i)))console.log('BAD ANCHOR',u,h)}}
for(const e of ext){const r=await fetch(e,{method:'GET',redirect:'follow',headers:{Range:'bytes=0-10','user-agent':'Mozilla/5.0'}}).catch(x=>({status:x.message}));console.log('EXT',r.status,e)}
console.log('LOG',[...new Set(p.log)].join('\n'));await b.close()})()
J
