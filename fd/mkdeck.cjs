// A deck made with the old call keys (as beta.12's ready decks Zoom, Teams, Google Meet and
// PowerPoint made them), and one with the Call keys.
const fs=require("fs"),path=require("path");const dir=process.argv[2];fs.mkdirSync(dir,{recursive:true});
const k=(label,id,f={})=>({label,action:{do:id,...f}});
const p=(name,...keys)=>({name,keys});
const deck={version:2,activeProfile:"Calls",welcomed:true,checkUpdates:false,...(process.argv[3]?{calendarLink:process.argv[3]}:{}),me:{name:"Sam",color:"teal"},profiles:[
{name:"Calls",pages:[p("Calls",k("C mute","call.mute"),k("C chat","call.chat"),k("M chat","meet.chat"),...(process.argv[4]?[]:[k("Join","calendar.join")]),k("Plain","hotkey",{keys:"ctrl+alt+c"}))]}]};
fs.writeFileSync(path.join(dir,"deck.json"),JSON.stringify(deck,null,1));console.log("deck written",dir);
