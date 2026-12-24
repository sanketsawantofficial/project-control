# limit=60
$s="C:\second"; App | Stop-Process; git -C $s fetch -q --depth 1 origin feature/after-beta11; git -C $s reset -q --hard FETCH_HEAD; git -C $s log --oneline -1
Copy-Item D:\a\project-control\project-control\hand11\win\dump.py C:\t\dump.py -Force; Push-Location $s\pc; python C:\t\dump.py; Pop-Location; git -C $s status --short | select -First 5
Start-Process -WindowStyle Hidden cmd "/c cd /d $s\pc && cargo test --no-run --locked -p deck-app --test walk --target-dir C:\walk > C:\walk.txt 2>&1 & echo done >> C:\walk.txt"
