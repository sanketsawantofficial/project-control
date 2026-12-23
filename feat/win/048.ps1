# limit=200
"switchWhen in the file: $((Select-String -Path "$DATA\pc\deck.json" -Pattern 'switchWhen' -SimpleMatch | Measure-Object).Count)"
Get-Process deck-app -EA 0 | Stop-Process -Force; Zz 2
node "$env:GITHUB_WORKSPACE\feat\mkdeck.cjs" "$DATA\pc"; Start-Process C:\t\rel\deck-app.exe; Zz 9; "$((App).Id) runs"
"switchWhen in the file: $((Select-String -Path "$DATA\pc\deck.json" -Pattern 'switchWhen' -SimpleMatch | Measure-Object).Count)"
$e=Get-Process msedge | ? { $_.MainWindowTitle -like 'Check*' -or $_.MainWindowTitle -like 'Second*' } | Select -First 1
function Deck { (Words $e.Id | ? { $_ -like 'ComboBox*' }) -join ' ' }
"browser came back by itself: $(Deck)"
Start-Process notepad; Zz 4; "notepad in front: $(Deck)"; Shot notepad
[U]::keybd_event(0x12,0,0,[IntPtr]::Zero); [U]::keybd_event(0x12,0,2,[IntPtr]::Zero); [U]::SetForegroundWindow($e.MainWindowHandle)|Out-Null; Zz 7; "notepad behind, still open: $(Deck)"
Get-Process notepad -EA 0 | Stop-Process -Force; Zz 8; "notepad closed: $(Deck)"; Shot after
Get-Content C:\t\b46.txt | Select -Last 1
