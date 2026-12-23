// node mkdeck.cjs <folder> : a deck that holds the new keys, for trying each by hand
const fs=require("fs"),path=require("path");const dir=process.argv[2];fs.mkdirSync(dir,{recursive:true});
const k=(label,id,f={})=>({label,action:{do:id,...f}});
const p=(name,...keys)=>({name,keys});
const deck={version:2,activeProfile:"Check",welcomed:true,checkUpdates:false,soundsOnLaptop:true,me:{name:"Sam",color:"teal"},profiles:[
{name:"Check",pages:[
 p("OBS",k("Gameplay","scene",{name:"Gameplay"}),k("BRB","scene",{name:"BRB"}),k("Last scene","scene.back"),k("Replay buffer","replay.toggle"),k("Save a clip","replay.save"),k("Mic at 30","volume.set",{source:"Mic",level:"30"}),k("Use Cut","transition.set",{name:"Cut"}),k("Use Fade","transition.set",{name:"Fade"}),k("Refresh alerts","source.refresh",{source:"Alerts"}),k("Add a round","value.add",{name:"Round"}),k("Round on stream","source.text",{source:"Score",text:"Round {Round}"}),k("Picture","stream.picture")),
 p("PC",k("PC at 40","pc.volume.set",{level:"40"}),k("PC at 80","pc.volume.set",{level:"80"}),k("Edge at 20","app.volume.set",{program:"msedge.exe",level:"20"}),k("Message","message.show",{text:"Drink some water"}),k("Other deck","deck.open",{name:"Second"}),k("Clock","clock.now"),k("Dice","value.random",{from:"1 to 6"}),k("Who starts","value.random",{from:"Asha, Ben, Chen"}),k("Hold Ctrl","hotkey.hold",{keys:"ctrl+f9"}),k("Shut down","pc.shutdown"),k("Restart","pc.restart"),k("Stop music","media",{key:"stop"})),
 p("Windows",k("Bigger","work.magnify"),k("Smaller","work.magnify_less"),k("Magnifier off","work.magnify_off"),k("Quick settings","work.quick_settings"),k("Notifications","work.notifications"),k("Task Manager","work.task_manager"),k("Second screen","work.second_screen"),k("Record screen","work.record_screen"),k("Screenshot","work.screenshot"),k("Captions","work.live_captions"),k("Voice typing","work.voice_typing"),k("Narrator","work.narrator")),
 p("Apps",k("Next tab","browser.next_tab"),k("Reload","browser.reload"),k("Browser back","browser.back"),k("YT play","youtube.play"),k("Call mute","call.mute"),k("Call hand","call.hand"),k("Code run","code.run"),k("Clip game","gamebar.clip"),k("Random sound","board.random"),k("Stop sounds","board.stop")),
]},
{name:"Second",switchWhen:{apps:["notepad.exe"]},pages:[p("Main",k("Back to Check","deck.open",{name:"Check"}))]},
]};
fs.writeFileSync(path.join(dir,"deck.json"),JSON.stringify(deck,null,1));console.log("deck written",dir);
