# limit=300
function Ty([string]$t){ Set-Clipboard $t; Keys "^v" }
Front; Wheel 1072 700 -30; Zz .5; WinShot tpl; Wheel 1072 700 30; Zz .3; Tap "Blank" 1 Button; Zz 1; WinShot blank; Words | Select -Skip 40; Tap "Done" 1 Button; Zz .6; WinShot blankdeck; Words | Select -Skip 40
