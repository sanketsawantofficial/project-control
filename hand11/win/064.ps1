# limit=110
$d="$DATA\pc\deck.json"; function Sz { ([regex]::Match((Get-Content $d -Raw),'"textSize": *\d+').Value) }
Front; Keys "^k"; Zz 1; Keys "text size{ENTER}"; Zz 4.5; Keys "^2"; Zz 1.5; Shot edit
Keys "^k"; Zz 1; Keys "text size{ENTER}"; Zz 1.2; Keys "{TAB}"; Zz .4; Keys "{TAB}"; Zz .4; Keys "{LEFT}"; Zz 1.2; Shot size; "after Settings: $(Sz)"
Zz 3; Keys "^2"; Zz 1.5; Shot back; "back in the deck: $(Sz)"
Words | ? { $_ -match "Button .*BRB|Button .*Mix" } | select -First 3
