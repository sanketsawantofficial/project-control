web <<'J'
const w=require('/tmp/pw/w.js');(async()=>{
const {b,p}=await w.open();await p.goto(w.SITE+'/',{waitUntil:'load'});await p.waitForTimeout(2500);
const scene=()=>p.evaluate(()=>{const v=document.querySelector('main > *');return [...document.querySelectorAll('main button[aria-pressed]')].slice(0,12).map(b=>b.textContent.trim().slice(0,14)+':'+b.getAttribute('aria-pressed')).join(' ')});
for(const k of ['Mute','Camera','Snap windows','Email sign-off','Go live','Just chatting','Save a clip','Lamp','Lock PC','Panic']){
 await p.getByRole('button',{name:k,exact:true}).first().click();await p.waitForTimeout(1100);await w.shot(p,'key-'+k.replace(/\W+/g,'-'),{clip:{x:600,y:60,width:830,height:830},scale:'css'});console.log(k,await scene())}
await p.getByRole('button',{name:'Panic',exact:true}).first().click();await p.waitForTimeout(700);
for(let i=0;i<12;i++)await p.getByRole('button',{name:'Go live',exact:true}).first().click({delay:5});await p.waitForTimeout(900);await w.shot(p,'golive-12x');
console.log('LOG',[...new Set(p.log)].join('\n'));await b.close()})()
J
