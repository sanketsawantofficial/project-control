// A deck made with the old call keys (as beta.12's ready decks Zoom, Teams, Google Meet and
// PowerPoint made them), and one with the Call keys.
const fs=require("fs"),path=require("path");const dir=process.argv[2];fs.mkdirSync(dir,{recursive:true});
const k=(label,id,f={})=>({label,action:{do:id,...f}});
const p=(name,...keys)=>({name,keys});
const deck={version:2,activeProfile:"Old calls",welcomed:true,checkUpdates:false,me:{name:"Sam",color:"teal"},profiles:[
{name:"Old calls",pages:[
 p("Zoom",k("Z mute","zoom.mute"),k("Z camera","zoom.camera"),k("Z hand","zoom.hand"),k("Z share","zoom.share"),k("Z chat","zoom.chat"),k("Z leave","zoom.leave"),{label:"Z both",actions:[{do:"zoom.mute"},{do:"wait",seconds:"0.3"},{do:"zoom.camera"}]}),
 p("Teams",k("T mute","teams.mute"),k("T camera","teams.camera"),k("T hand","teams.hand"),k("T share","teams.share"),k("T leave","teams.leave")),
 p("Meet",k("M mute","meet.mute"),k("M camera","meet.camera"),k("M hand","meet.hand"),k("M chat","meet.chat"),k("M sign","sign.set",{sign:"In a meeting"})),
 p("Slides",k("Start","present.start"),k("Next","present.next")),
 p("Calls",k("C mute","call.mute"),k("C camera","call.camera"),k("C hand","call.hand"),k("C share","call.share"),k("C chat","call.chat"),k("C leave","call.leave")),
]}]};
fs.writeFileSync(path.join(dir,"deck.json"),JSON.stringify(deck,null,1));console.log("deck written",dir);
