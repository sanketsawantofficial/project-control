# limit=330
# The newest version builds behind while this one is tried
$b={ cd "$env:GITHUB_WORKSPACE\app"; git fetch -q --depth 1 origin feature/better-keys; git reset -q --hard FETCH_HEAD; git log -1 --format=%h | Out-File C:\t\b46.txt; cd pc; cargo build --release --locked -p deck-app *>> C:\t\b46.txt; "exit $LASTEXITCODE" | Out-File C:\t\b46.txt -Append }
Start-Process pwsh -ArgumentList "-NoProfile","-Command",$b.ToString() -WindowStyle Hidden
Get-CimInstance Win32_Process -Filter "Name='msedge.exe'" | ? { $_.CommandLine -like '*C:\t\edge2*' } | % { Stop-Process -Id $_.ProcessId -Force -EA SilentlyContinue }
"app: $((App).Id)"
Front; Zz .5; Tap "Phones" 1 TabItem; Zz 1; Tap "Add a phone" 1 Button; Zz 1.2
Hover 1380 700; Zz .2; Wheel 1381 701 -15; Zz .6; Tap "Use a web browser"; Zz 1.5; Hover 1380 700; Wheel 1381 701 -15; Zz .5; WinShot web; Tap "Copy address" 1; Zz .6
$a="$(Get-Clipboard)"; "address copied: $($a.Length) letters, https: $($a.StartsWith('https://'))"
if($a.StartsWith('https://')){ Start-Process msedge -ArgumentList "--no-first-run","--no-default-browser-check","--ignore-certificate-errors","--force-renderer-accessibility","--user-data-dir=C:\t\edge2","--window-position=0,0","--window-size=900,900","--app=$a"; Zz 14; Shot browser 0 0 900 900 }
