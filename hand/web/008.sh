web <<'J'
const w=require('/tmp/pw/w.js');const pages=['/','/decks','/guide','/docs/','/docs/connect-phone','/whats-new','/privacy','/terms','/licenses','/lite','/nothing-here'];
(async()=>{const {b}=await w.open();
await Promise.all([[360,780],[390,844],[820,1180],[1440,900]].map(async([W,H])=>{const c=await b.newContext({viewport:{width:W,height:H},isMobile:W<900,hasTouch:W<900,colorScheme:'dark',userAgent:W<900?'Mozilla/5.0 (Linux; Android 11; ASUS_X01BDA) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0 Mobile Safari/537.36':undefined});const p=await c.newPage();
for(const u of pages){await p.goto(w.SITE+u,{waitUntil:'load'});await p.waitForTimeout(500);const o=await w.over(p);if(o.sw>o.w||o.bad.length)console.log('WIDE',W,u,JSON.stringify(o));
 if(W==390||W==820||(W==1440&&u!='/'))await w.shot(p,W+u.replace(/\W/g,'_'));}
if(W==390){await p.goto(w.SITE+'/');await p.getByText('Menu',{exact:true}).first().click();await p.waitForTimeout(400);await w.shot(p,'menu390')}
await c.close()}));await b.close()})()
J
