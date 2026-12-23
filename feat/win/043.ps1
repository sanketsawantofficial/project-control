# limit=280
Get-CimInstance Win32_Process -Filter "Name='msedge.exe'" | ? { $_.CommandLine -like '*C:\t\edge2*' } | % { Stop-Process -Id $_.ProcessId -Force -EA SilentlyContinue }
function Poke([string]$n){ foreach($e in All (App).Id){ if($e.Current.Name.StartsWith($n)){ $p=$null; if($e.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern,[ref]$p)){ $p.Invoke(); "poked: $($e.Current.Name)"; return } else {"no invoke on $n ($($e.Current.ControlType.ProgrammaticName))"} } }; "nothing called $n" }
Front; Zz .5
if(!(Find "QR code")){ Tap "Phones" 1 TabItem; Zz 1; Tap "Add a phone" 1 Button; Zz 1.2 }
Hover 1380 700; Zz .2; Wheel 1381 701 -15; Zz .6; WinShot web1
Tap "Use a web browser"; Zz 1.5; Hover 1380 700; Wheel 1381 701 -15; Zz .5; WinShot web2; Words | Select -Last 25 | % { $_ -replace 'https?://\S+','(address)' }
Tap "Copy address"; Zz .6
$a="$(Get-Clipboard)"; "address copied: $($a.Length) letters, https: $($a.StartsWith('https://'))"
if($a.StartsWith('https://')){
Start-Process msedge -ArgumentList "--no-first-run","--no-default-browser-check","--ignore-certificate-errors","--force-renderer-accessibility","--user-data-dir=C:\t\edge2","--window-position=0,0","--window-size=900,900","--app=$a"; Zz 12; Shot browser
foreach($p in Get-Process msedge | ? { $_.MainWindowHandle -ne 0 }){ Words $p.Id | Select -First 60 | % { $_ -replace 'https://\S+','(address)' } } }
