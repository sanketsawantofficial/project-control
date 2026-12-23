# limit=3000
Get-Process deck-app | Stop-Process -Force; $r=(Get-ChildItem D:\a -Recurse -Depth 3 -Directory -Filter pc | Select -First 1).FullName; $r; cd $r; cargo build --release --locked -p deck-app 2>&1 | Select -Last 2 | % { "$_" }; Copy-Item target\release\deck-app.exe "$APPDIR\deck-app.exe" -Force
Start-Process "$APPDIR\deck-app.exe"; Zz 6; Front; Shot mini; Click 1730 897; Zz 1; Shot after 1500 780 420 250
