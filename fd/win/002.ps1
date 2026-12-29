# limit=290
"=== the new app: Meet's chat key, old and new, three times, and the app's own shortcut after"
$d="$DATA\pc"; node C:\t\mkdeck.cjs $d "https://raw.githubusercontent.com/sanketsawantofficial/project-control/test/calls-and-loud-mic/fd/cal.ics"
Start-Process C:\t\new\deck-app.exe; Zz 12; $null=Tap "Got it"; Tap "Deck"; Zz 1.2; $null=Tap "Got it"; WinShot deck
Open-Call "chrome" "Meet - abc-defg-hij - Google Chrome"
"windows before: $((Wins (App).Id | % { $_.Current.Name }) -join ' || ')"
Press-Key "C mute" "chrome"
1..3 | % { Press-Key "C chat" "chrome"; Press-Key "M chat" "chrome" }
"front now: $(FrontName)"; "windows after: $((Wins (App).Id | % { $_.Current.Name }) -join ' || ')"; Shot new-after-chat
"--- Ctrl+Alt+C pressed by hand, the app's own"
Chord 0x11 0x12 0x43; Zz 1.5; "chrome got: $(Got chrome)"; "windows: $((Wins (App).Id | % { $_.Current.Name }) -join ' || ')"; Shot own-shortcut-on
Chord 0x11 0x12 0x43; Zz 1.5; "windows: $((Wins (App).Id | % { $_.Current.Name }) -join ' || ')"
"--- a plain key for ctrl+alt+c still reaches this app"
Press-Key "Plain" "chrome"; Zz 1; "windows: $((Wins (App).Id | % { $_.Current.Name }) -join ' || ')"
Chord 0x11 0x12 0x43; Zz 1; Close-Call "chrome"
