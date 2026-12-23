web <<'J'
const w=require('/tmp/pw/w.js');(async()=>{
const {b}=await w.open();const c=await b.newContext({viewport:{width:390,height:844},isMobile:true,hasTouch:true,userAgent:'Mozilla/5.0 (Linux; Android 11; ASUS_X01BDA) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0 Mobile Safari/537.36'});const p=await c.newPage();
for(const u of ['/pair','/pair#v=2&h=10.1.0.37&p=8780&f=abc&t=def&n=PC']){const r=await p.goto(w.SITE+u);await p.waitForTimeout(700);console.log(u,r&&r.status(),p.url(),(await p.locator('main').innerText()).replace(/\n+/g,' | ').slice(0,300));await w.shot(p,'pair')}
await b.close()})()
J
