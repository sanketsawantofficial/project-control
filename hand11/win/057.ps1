# limit=60
$s="C:\second"; git -C $s fetch -q --depth 1 origin feature/after-beta11; git -C $s reset -q --hard FETCH_HEAD; git -C $s log --oneline -1
App | Stop-Process; Zz 1; Set-ItemProperty HKCU:\Software\Microsoft\Accessibility TextScaleFactor 100 -Type DWord
Start-Process -WindowStyle Hidden cmd "/c cd /d $s\pc && cargo build --release --locked -p deck-app --config profile.release.lto=false --config profile.release.codegen-units=16 > C:\build.txt 2>&1 & echo done >> C:\build.txt"
