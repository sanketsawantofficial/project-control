web <<'J'
const w=require('/tmp/pw/w.js');const {AxeBuilder}={};const axe=require('fs').readFileSync('/tmp/pw/node_modules/axe-core/axe.min.js','utf8');(async()=>{
const {b}=await w.open();
await Promise.all(['dark','light'].map(async sch=>{const c=await b.newContext({viewport:{width:1280,height:900},colorScheme:sch,bypassCSP:true,reducedMotion:'reduce'});const p=await c.newPage();
for(const u of ['/','/decks','/guide','/docs/','/docs/connect-phone','/whats-new','/privacy','/lite']){await p.goto(w.SITE+u);await p.waitForTimeout(700);await p.evaluate(axe);const r=await p.evaluate(()=>axe.run(document,{exclude:[['iframe']],runOnly:['wcag2a','wcag2aa','wcag21aa','wcag22aa','best-practice']}).catch(e=>({violations:[],e:''+e})));console.log(sch,u,r.e||'',r.violations.map(v=>v.id+'('+v.impact+' x'+v.nodes.length+'): '+v.nodes.slice(0,2).map(n=>n.target+' '+(n.any[0]?.message||'').slice(0,130)).join(' ;; ')).join('\n   '))}}));
await b.close()})()
J
