// node obs.js Request '{"json":1}' ...pairs : talks to OBS on this PC
const fs=require('fs'),cr=require('crypto');const c=JSON.parse(fs.readFileSync(process.env.HOME+"/.config/obs-studio/plugin_config/obs-websocket/config.json"));
const h=s=>cr.createHash('sha256').update(s).digest('base64');const a=process.argv.slice(2);const q=[];for(let i=0;i<a.length;i+=2)q.push([a[i],a[i+1]?JSON.parse(a[i+1]):{}]);
const ws=new WebSocket('ws://127.0.0.1:'+c.server_port);let i=0;const next=()=>{if(i>=q.length){ws.close();return}const [t,d]=q[i];if(t==='sleep'){i++;setTimeout(next,d);return}ws.send(JSON.stringify({op:6,d:{requestType:t,requestId:''+i,requestData:d}}))};
ws.onmessage=m=>{const x=JSON.parse(m.data);if(x.op===0){const u=x.d.authentication;ws.send(JSON.stringify({op:1,d:{rpcVersion:1,eventSubscriptions:0,authentication:u?h(h(c.server_password+u.salt)+u.challenge):undefined}}))}else if(x.op===2)next();else if(x.op===7){console.log(x.d.requestType,x.d.requestStatus.result?JSON.stringify(x.d.responseData||{}).slice(0,1200):'FAILED '+x.d.requestStatus.comment);i++;next()}};
ws.onerror=e=>{console.log('OBS not reachable');process.exit(1)};
