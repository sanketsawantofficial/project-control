web <<'J'
const w=require('/tmp/pw/w.js');(async()=>{
const {b,p}=await w.open();p.setDefaultTimeout(4000);
await p.goto(w.SITE+'/docs/');const s=p.getByPlaceholder('Search the docs');
for(const q of ['panic','qr','obs password','hindi','zzzz','<b>x</b>','firewal','tablet']){await s.fill(q);await p.waitForTimeout(700);const t=await p.evaluate(()=>{const e=document.querySelector('[role=listbox],#results,.results,[class*=result]');return e?e.innerText.slice(0,350):'(none)'});console.log('Q',q,'=>',t.replace(/\n+/g,' | '));}
await s.fill('panic');await p.waitForTimeout(500);await w.shot(p,'search');await s.press('ArrowDown');await s.press('Enter');await p.waitForTimeout(900);console.log('enter ->',p.url());
await p.goto(w.SITE+'/docs/');await p.getByText('All pages').first().click();await p.waitForTimeout(400);await w.shot(p,'allpages');
await p.goto(w.SITE+'/decks');for(const n of ['Editing','Gaming','Presenting']){await p.getByRole('button',{name:n,exact:true}).or(p.getByRole('link',{name:n,exact:true})).first().click();await p.waitForTimeout(500);await w.shot(p,'decks-'+n)}
await w.shot(p,'decks-full',{fullPage:true});console.log(p.url());
await p.goto(w.SITE+'/guide');await w.shot(p,'guide-full',{fullPage:true});
await p.goto(w.SITE+'/docs/getting-started');await w.shot(p,'gs-full',{fullPage:true});
await p.goto(w.SITE+'/lite');await w.shot(p,'lite-full',{fullPage:true});await p.getByText('Full site').click();await p.waitForTimeout(800);console.log('full',p.url());
await b.close()})()
J
