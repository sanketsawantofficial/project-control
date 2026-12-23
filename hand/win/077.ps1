# limit=300
function Ty([string]$t){ Set-Clipboard $t; Keys "^v" }
Front; Click 1412 324; Keys "^a"; Ty "Gameplay with my best friends on Friday night, a really long name 😀 हिन्दी नाम"; Zz .6; WinShot long; Tap "Change" 1 Button; Zz .8; WinShot change; Words | Select -Last 40; Keys "{ESC}"; Zz .5; WinShot aftersc
