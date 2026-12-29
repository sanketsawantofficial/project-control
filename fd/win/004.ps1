# limit=250
"=== real Chrome, a page called Meet that says which keys reached it"
@'
<!doctype html><title>Meet - abc-defg-hij</title><body style="font:40px sans-serif"><p id=p>Nothing yet<script>
let n=0;addEventListener('keydown',e=>{if(['Control','Alt','Shift'].includes(e.key))return;n++;
const s=(e.ctrlKey?'ctrl+':'')+(e.altKey?'alt+':'')+(e.shiftKey?'shift+':'')+e.code;p.textContent=n+': '+s;document.title='Meet - page got '+n+' '+s;e.preventDefault()})</script>
'@ | Set-Content C:\t\meet.html
$ch="$env:ProgramFiles\Google\Chrome\Application\chrome.exe"; "chrome there: $(Test-Path $ch)"
Start-Process $ch -ArgumentList "--no-first-run","--no-default-browser-check","--user-data-dir=C:\t\chr","--window-position=1100,50","--window-size=700,500","file:///C:/t/meet.html"; Zz 6
Front; Tap "Deck"; Zz 1
foreach($k in "C mute","C chat","M chat"){ Front; $null=Tap $k 1 Button; Zz 1.5; "$k -> front: $(FrontName)" }
"app windows: $((Wins (App).Id | % { $_.Current.Name }) -join ' || ')"; Shot real-chrome
