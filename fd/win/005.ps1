# limit=200
"=== the app's own Ctrl+Alt+C, pressed by hand, after Meet's chat key"
$w={ "windows: $((Wins (App).Id | % { $_.Current.Name }) -join ' || ')" }
Get-Process chrome -EA SilentlyContinue | Stop-Process -Force; Zz 1
Stop-Process -Name deck-app -Force; Zz 1; $d="$DATA\pc"; node C:\t\mkdeck.cjs $d "https://raw.githubusercontent.com/sanketsawantofficial/project-control/test/calls-and-loud-mic/fd/cal.ics"
Start-Process C:\t\new\deck-app.exe; Zz 10; $null=Tap "Got it"; Tap "Deck"; Zz 1.2; $null=Tap "Got it"
Open-Call "chrome" "Meet - abc-defg-hij - Google Chrome"; & $w
Press-Key "C chat" "chrome"; & $w
Chord 0x11,0x12,0x43; Zz 1.5; "by hand: chrome got $(Got chrome)"; & $w; Shot own-on
Chord 0x11,0x12,0x43; Zz 1.5; "by hand again: chrome got $(Got chrome)"; & $w
Press-Key "C chat" "chrome"; & $w; Chord 0x11,0x12,0x43; Zz 1.5; & $w; Chord 0x11,0x12,0x43; Zz 1; & $w; Close-Call "chrome"
"=== settings"; Front; $null=Tap "Settings"; Zz 1.5; Words | Select -First 70; WinShot settings
