# limit=110
$d="$DATA\pc\deck.json"; function Sz { ([regex]::Match((Get-Content $d -Raw),'"textSize": *\d+').Value) }
Front; Keys "^2"; Zz 1.5; Shot edit
Keys "^k"; Zz 1.2; Keys "text size"; Zz 1.2; Shot found; Keys "{ENTER}"; Zz 1.8; Shot row; Keys "{TAB}"; Zz .4; Keys "{LEFT}"; Zz 1.2; Shot size; "after Settings: $(Sz)"
Keys "^2"; Zz 1.5; Shot back; "back in the deck: $(Sz)"
