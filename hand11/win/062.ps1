# limit=110
$d="$DATA\pc\deck.json"; function Sz { ([regex]::Match((Get-Content $d -Raw),'"textSize": *\d+').Value) }
Front; Keys "^2"; Zz 1; Tap "Edit deck"; Zz 1.5; Shot edit
Keys "^k"; Zz .6; Keys "text size{ENTER}"; Zz 1; Keys "{TAB}{TAB}"; Keys "{LEFT}"; Zz 1; Shot size; "after Settings: $(Sz)"
Keys "^2"; Zz 1.2; Shot back; Words | ? { $_ -match "BRB" } | select -First 3
