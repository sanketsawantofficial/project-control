# limit=1700
Get-Process deck-app -EA 0 | Stop-Process -Force
cd "$env:GITHUB_WORKSPACE\app"; git fetch -q --depth 1 origin feature/better-keys; git reset -q --hard FETCH_HEAD; git log -1 --format=%h
cd pc; $t=Get-Date; cargo build --release --locked -p deck-app 2>&1 | select -Last 3; "built in $([int]((Get-Date)-$t).TotalSeconds) s"; Copy-Item target\release\deck-app.exe C:\t\rel\ -Force
node "$env:GITHUB_WORKSPACE\feat\mkdeck.cjs" "$DATA\pc"; Start-Process C:\t\rel\deck-app.exe; Zz 7; "$((App).Id) runs"
