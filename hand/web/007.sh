web <<'J'
const w=require('/tmp/pw/w.js');(async()=>{
const {b,p}=await w.open();p.setDefaultTimeout(5000);await p.goto(w.SITE+'/',{waitUntil:'load'});
const s=p.getByRole('slider',{name:'Lamp level'});await s.scrollIntoViewIfNeeded();const v=async()=>s.inputValue();
for(let i=0;i<6;i++){console.log('idle',await v());await p.waitForTimeout(700)}
await s.focus();console.log('focus',await v());for(const k of ['ArrowDown','ArrowDown','ArrowUp','Home','End','ArrowLeft','PageDown']){await s.press(k);await p.waitForTimeout(150);console.log(k,await v())}
await p.waitForTimeout(3000);console.log('3s later',await v());
console.log(await s.evaluate(e=>e.outerHTML+getComputedStyle(e).writingMode+getComputedStyle(e).direction));
const bb=await s.boundingBox();await p.mouse.move(bb.x+bb.width/2,bb.y+bb.height*0.9);await p.mouse.down();await p.mouse.move(bb.x+bb.width/2,bb.y+bb.height*0.2,{steps:8});await p.mouse.up();console.log('drag to 20% from top',await v());
// kbd focus order & visible outline first 14
await p.goto(w.SITE+'/');for(let i=0;i<16;i++){await p.keyboard.press('Tab');console.log('tab',await p.evaluate(()=>{const e=document.activeElement,c=getComputedStyle(e);return (e.innerText||e.getAttribute('aria-label')||e.tagName).trim().slice(0,30)+' | '+c.outlineStyle+' '+c.outlineWidth+' '+c.outlineColor}))}
await b.close()})()
J
