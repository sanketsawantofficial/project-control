web <<'J'
const w=require('/tmp/pw/w.js');(async()=>{
const {b,p}=await w.open();await p.goto(w.SITE+'/',{waitUntil:'load'});await p.waitForTimeout(1500);
// scroll as a person: wheel
const H=await p.evaluate(()=>document.documentElement.scrollHeight);console.log('height',H);
let i=0;for(let y=700;y<H;y+=700){await p.mouse.move(700,450);await p.mouse.wheel(0,700);await p.waitForTimeout(450);await w.shot(p,'y'+y)}
await b.close()})()
J
