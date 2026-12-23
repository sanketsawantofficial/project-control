web <<'J'
const w=require('/tmp/pw/w.js');(async()=>{
const {b,p}=await w.open({colorScheme:'light'});await p.goto(w.SITE+'/',{waitUntil:'load'});await p.waitForTimeout(2500);await w.shot(p,'light-system');
await p.getByRole('button',{name:/Use the dark look/}).click();await p.waitForTimeout(600);await w.shot(p,'dark-pressed');await p.reload();await p.waitForTimeout(800);console.log('after reload',await p.evaluate(()=>document.documentElement.outerHTML.slice(0,200)));
await p.getByRole('button',{name:/Use the light look/}).click();
// pictures
for(const n of ['Home, while live','Edit deck','Routines']){const x=p.getByRole('button',{name:n,exact:true});await x.scrollIntoViewIfNeeded();await x.click();await p.waitForTimeout(700);const im=p.locator('img[alt*="PC app"]').first();await p.evaluate(()=>{const e=document.querySelector('[aria-label="Choose a picture"]')||[...document.querySelectorAll('h2')].find(h=>/real app/.test(h.textContent));e.scrollIntoView();scrollBy(0,-80)});await p.waitForTimeout(500);await w.shot(p,'pic-'+n.slice(0,4))}
// tiles
await p.getByRole('button',{name:'Pretend to talk'}).scrollIntoViewIfNeeded();await p.getByRole('button',{name:'Pretend to talk'}).click();await p.waitForTimeout(1500);await w.shot(p,'talk');console.log(await p.evaluate(()=>[...document.querySelectorAll('article button')].slice(0,4).map(b=>b.innerText).join('|')));await p.waitForTimeout(4000);await w.shot(p,'talk-later');
const pn=p.locator('article').filter({hasText:'Something private'}).getByRole('button');await pn.scrollIntoViewIfNeeded();await pn.click();await p.waitForTimeout(900);await w.shot(p,'panic-tile');console.log('panic tile says',await pn.innerText());
const inp=p.getByLabel('Name on the key');await inp.scrollIntoViewIfNeeded();await inp.fill('A very long name for a key that never ends <b>x</b>');await p.waitForTimeout(400);console.log('value',await inp.inputValue(),await inp.getAttribute('maxlength'));await p.locator('input[aria-label=Pink],input[value=pink]').first().check({force:true}).catch(e=>console.log('pink',e.message.slice(0,80)));await p.waitForTimeout(400);await w.shot(p,'editor-long');await inp.fill('');await p.waitForTimeout(400);await w.shot(p,'editor-empty');
const s=p.getByRole('slider',{name:'Lamp level'});await s.focus();for(let i=0;i<30;i++)await s.press('ArrowDown');await p.waitForTimeout(400);console.log('lamp',await s.inputValue().catch(()=>s.getAttribute('aria-valuenow')));
await b.close()})()
J
