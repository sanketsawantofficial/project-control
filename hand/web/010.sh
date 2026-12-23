web <<'J'
const w=require('/tmp/pw/w.js');(async()=>{
const {b,p}=await w.open();p.setDefaultTimeout(4000);
await p.goto(w.SITE+'/docs/');const s=p.getByPlaceholder('Search the docs');
for(const q of ['panic','qr','obs password','hindi','zzzz','<b>x</b>','firewal','tablet','mute','connect']){await s.fill(q);await p.waitForTimeout(600);const t=await p.evaluate(()=>[...document.querySelectorAll('a[href^="/docs/"]')].filter(a=>a.offsetParent&&a.closest('details,nav,[id*=page],[class*=all]')).map(a=>a.innerText.trim()).slice(0,8).join(' | '));console.log('Q',q,'=>',await p.evaluate(()=>document.body.innerText.match(/(No|\d+) pages?[^\n]*|Nothing[^\n]*|No match[^\n]*/)?.[0]),'::',t);if(q=='zzzz')await w.shot(p,'none')}
await s.fill('panic');await s.press('Enter');await p.waitForTimeout(900);console.log('enter ->',p.url());await p.keyboard.press('Escape');await p.waitForTimeout(300);console.log('esc value',await s.inputValue());
await p.goto(w.SITE+'/docs/sounds');await p.waitForTimeout(500);await w.shot(p,'docpage');console.log('next/prev:',await p.evaluate(()=>[...document.querySelectorAll('main a')].slice(-4).map(a=>a.innerText).join(' | ')));
await b.close()})()
J
