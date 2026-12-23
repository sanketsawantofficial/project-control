# limit=300
function Ty([string]$t){ Set-Clipboard $t; Keys "^v" }
Front; Tap "Got it"; Tap "Deck" 1 TabItem; Zz .6; Tap "Edit deck" 1 Button; Zz .8; WinShot e; Tap "New deck" 1 Button; Zz .8; Tap "Blank" 1 Button; Zz 2.5; WinShot blank2; (Words | sls "TabItem" | select -skip 10)
