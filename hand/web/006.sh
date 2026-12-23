web <<'J'
const w=require('/tmp/pw/w.js');(async()=>{
const {b,p}=await w.open({colorScheme:'light'});p.setDefaultTimeout(5000);await p.goto(w.SITE+'/',{waitUntil:'load'});await p.waitForTimeout(1000);
const pn=p.locator('article').filter({hasText:'everything hides'}).getByRole('button').first();await pn.scrollIntoViewIfNeeded();const box=p.locator('article').nth(3);console.log('before',(await box.innerText()).replace(/\n/g,'|'));await pn.click();await p.waitForTimeout(900);console.log('after',(await box.innerText()).replace(/\n/g,'|'));await box.getByRole('button').first().click();await p.waitForTimeout(700);console.log('again',(await box.innerText()).replace(/\n/g,'|'));
const inp=p.getByLabel('Name on the key');await inp.scrollIntoViewIfNeeded();await inp.fill('A very long name for a key that never ends <b>x</b>');await p.waitForTimeout(400);console.log('value',await inp.inputValue(),await inp.getAttribute('maxlength'));await p.getByRole('radio',{name:'Pink'}).check({force:true}).catch(e=>console.log('pink',e.message.slice(0,80)));await p.getByRole('radio',{name:'Gamepad'}).check({force:true}).catch(e=>console.log(e.message.slice(0,80)));await p.waitForTimeout(400);await w.shot(p,'editor-long');await inp.fill('');await p.waitForTimeout(400);await w.shot(p,'editor-empty');
const s=p.getByRole('slider',{name:'Lamp level'});await s.focus();for(let i=0;i<30;i++)await s.press('ArrowDown');await p.waitForTimeout(400);console.log('lamp',await s.inputValue().catch(()=>s.getAttribute('aria-valuenow')));await w.shot(p,'lamp');
// wall groups
for(const g of ['Editing','Streaming','Lights']){const x=p.getByRole('button',{name:new RegExp('^'+g)}).first();await x.scrollIntoViewIfNeeded();await x.click();await p.waitForTimeout(700);await w.shot(p,'wall-'+g);}
// faq
await p.goto(w.SITE+'/#help');await p.waitForTimeout(500);for(const s of await p.locator('details summary').all()){if(await s.isVisible())await s.click()}
console.log((await p.locator('#help').first().innerText().catch(()=>'')).slice(0,2500));
// footer
await p.evaluate(()=>scrollTo(0,1e6));await p.waitForTimeout(600);await w.shot(p,'foot');
for(const n of ['System','Light','Dark']){await p.getByRole('button',{name:n,exact:true}).click();console.log(n,await p.evaluate(()=>document.documentElement.dataset.theme))}
// downloads
for(const n of ['Download for Windows','Get the Android app']){await p.goto(w.SITE);const [d]=await Promise.all([p.waitForEvent('download',{timeout:15000}),p.getByRole('link',{name:n}).first().click()]);await p.waitForTimeout(1500);console.log(n,d.suggestedFilename());await w.shot(p,'dl-'+n.slice(0,3))}
await b.close()})()
J
