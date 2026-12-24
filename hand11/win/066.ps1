# limit=150
$d="$DATA\pc\deck.json"
Front; Keys "^k"; Zz 1; Keys "text size{ENTER}"; Zz 1.5; Keys "{TAB}"; Zz .3; Keys "{TAB}"; Zz .3; Keys "{LEFT}{LEFT}{LEFT}"; Zz 1.5; ([regex]::Match((Get-Content $d -Raw),'"textSize": *\d+').Value)
Keys "^k"; Zz .8; Keys "routines{ENTER}"; Zz 1.5; Shot routines; Words | select -First 60
