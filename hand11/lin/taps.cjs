// A real tap on the phone, until OBS says the scene changed: node taps.cjs "BRB:211,255;Gameplay:80,385"
const fs=require('fs'),cr=require('crypto'),{execFile}=require('child_process');const c=JSON.parse(fs.readFileSync(process.env.HOME+"/.config/obs-studio/plugin_config/obs-websocket/config.json"));
const h=s=>cr.createHash('sha256').update(s).digest('base64');const q=process.argv[2].split(';').map(x=>{const [n,p]=x.split(':');return [n,...p.split(',')]});
const ws=new WebSocket('ws://127.0.0.1:'+c.server_port);let i=0,t0=0,timer;const out=[];
const next=()=>{if(i>=q.length){console.log(out.join(' '));ws.close();process.exit(0)}t0=Date.now();execFile('adb',['shell','input','tap',q[i][1],q[i][2]],()=>{});timer=setTimeout(()=>{out.push(q[i][0]+' LOST');i++;next()},8000)};
ws.onmessage=m=>{const x=JSON.parse(m.data);if(x.op===0){const u=x.d.authentication;ws.send(JSON.stringify({op:1,d:{rpcVersion:1,eventSubscriptions:4,authentication:u?h(h(c.server_password+u.salt)+u.challenge):undefined}}))}else if(x.op===2)next();else if(x.op===5&&x.d.eventType==='CurrentProgramSceneChanged'&&i<q.length&&x.d.eventData.sceneName===q[i][0]){clearTimeout(timer);out.push((Date.now()-t0)+'');i++;setTimeout(next,1500)}};
ws.onerror=()=>{console.log('OBS not reachable');process.exit(1)};
