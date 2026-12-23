"running: $([bool](App))"; if(!(App)){Start-Process "$APPDIR\deck-app.exe" -WorkingDirectory $APPDIR; Zz 5}
Front; Zz 1; Shot updated; Words | sls "Version|What's new|updated|Update"; Tap "What's new" 1 Button; Zz 3; Shot wn; "app running after What's new on the card: $([bool](App))"; gc $DATA\pc\crash.txt -EA SilentlyContinue
