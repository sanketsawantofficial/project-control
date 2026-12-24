# limit=110
App | Stop-Process; Zz 1; if(Test-Path "$DATA.keep"){ if(Test-Path $DATA){ Rename-Item $DATA "$DATA.big" }; Copy-Item "$DATA.keep" $DATA -Recurse }
$f = Get-ChildItem $DATA -Filter deck.json -Recurse | select -First 1; $t = Get-Content $f.FullName -Raw; if($t -notmatch '"textSize"'){ $t = $t -replace '^\{','{"textSize": 150,'; [IO.File]::WriteAllText($f.FullName,$t) }
Start-Process C:\second\pc\target\release\deck-app.exe; Zz 8; Front; Keys "^1"; Zz 1; Shot home; Keys "^2"; Zz 1; Shot deck; Keys "^4"; Zz 1; Shot stats; Keys "^k"; Zz .6; Keys "text size{ENTER}"; Zz 1; Shot size
