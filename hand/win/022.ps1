# limit=230
Get-Process deck-app | Stop-Process -Force; Zz 1; $f="$DATA\pc\deck.json"; $j=gc $f -Raw | ConvertFrom-Json -AsHashtable; $j.miniDeck=$false; $j | ConvertTo-Json -Depth 40 -Compress | Set-Content $f -Encoding utf8NoBOM; Start-Process "$APPDIR\deck-app.exe"; Zz 6; Front
if(Find "Got it"){Tap "Got it"}; Tap "Deck" 1 TabItem; Zz .8; Tap "Edit deck" 1 Button; Zz 1
function Nm { ((All (App).Id | ? { $_.Current.ControlType.ProgrammaticName -like "*Edit" -and $_.Current.Name -like "Name on*" }) | Select -First 1).Current.BoundingRectangle }
foreach($p in @(@("Bea TimeRB","Tea Time"),@("Jhis name","This name is much longer than the forty letters that a key can hold"),@("Starting soon","Zoo"))){ Tap $p[0] 1 Button; Zz .8; $r=Nm; Click ([int]($r.X+$r.Width/2)) ([int]($r.Y+$r.Height/2)); Keys "^a"; Keys $p[1]; Zz 1.5; WinShot name; (gc $DATA\pc\deck.json -Raw | ConvertFrom-Json).profiles[0].pages[0].keys | % { "   $($_.label)" } }
