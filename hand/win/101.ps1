# limit=300
Front; Tap "Copy address" 1 Button; Zz .6; $u=Get-Clipboard; "got address: $(([uri]$u).Scheme) port $(([uri]$u).Port)"; Start-Process msedge "--ignore-certificate-errors --no-first-run --user-data-dir=C:\t\edge --window-size=900,900 --window-position=900,100 `"$u`""; Zz 7; Shot edge
