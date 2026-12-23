# limit=200
Remove-Item $DATA\pc\crash.txt -EA SilentlyContinue
"decks before: $(([regex]::Matches((gc $DATA\pc\deck.json -Raw),'"label"')).Count)"
Start-Process C:\t\new\new-setup.exe -ArgumentList "/SILENT","/NORESTART" -Wait; Zz 5; "running: $([bool](App))"; if(!(App)){Start-Process "$APPDIR\deck-app.exe" -WorkingDirectory $APPDIR; Zz 5}
Front; Zz 1; Shot updated; Words | sls "Version|What's new|updated|Update"; Tap "What's new" 1 Button; Zz 3; Shot wn; "app running after What's new on the card: $([bool](App))"; gc $DATA\pc\crash.txt -EA SilentlyContinue
