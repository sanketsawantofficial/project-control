# limit=1500
$t=Get-Date; while(((Get-Date)-$t).TotalSeconds -lt 1450 -and !(Select-String C:\t\b46.txt -Pattern '^exit ' -Quiet)){ Zz 5 }
Get-Content C:\t\b46.txt | Select -First 1; Get-Content C:\t\b46.txt | Select -Last 2
Get-Process deck-app -EA 0 | Stop-Process -Force; Zz 2; Copy-Item "$env:GITHUB_WORKSPACE\app\pc\target\release\deck-app.exe" C:\t\rel\ -Force
node "$env:GITHUB_WORKSPACE\feat\mkdeck.cjs" "$DATA\pc"; Start-Process C:\t\rel\deck-app.exe; Zz 9; "$((App).Id) runs"
