# limit=120
$d="$DATA\deck.json"; Start-Process C:\second\pc\target\release\deck-app.exe; Zz 8; Front; "size at the start: " + ([regex]::Match((Get-Content $d -Raw),'"textSize": *\d+').Value)
Keys "^2"; Zz 1; Words | ? { $_ -match "Edit deck" } | select -First 3; $e = Words | ? { $_ -match "Button .*\| Edit deck" } | select -First 1; if($e -match " (\d+),(\d+) "){ Click $Matches[1] $Matches[2] }; Zz 1.5; Shot edit
Keys "^k"; Zz .6; Keys "text size{ENTER}"; Zz 1; Keys "{TAB}"; Keys "{LEFT}"; Zz .8; Shot size; "after Settings: " + ([regex]::Match((Get-Content $d -Raw),'"textSize": *\d+').Value)
Keys "^2"; Zz 1; Shot back
