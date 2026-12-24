# limit=60
if(-not (App)){ $env:RUST_BACKTRACE="1"; Start-Process C:\second\pc\target\release\deck-app.exe -RedirectStandardError C:\t\err.txt -RedirectStandardOutput C:\t\out.txt; Zz 6 }; Front; Shot start; Keys "^k"; Zz .6; Keys "backup{ENTER}"; Zz 1.8; Shot backups; Tap "Every deck"; Zz 2; "running: $(@(App).Count)"; Shot d; Get-Content C:\t\err.txt,C:\t\out.txt -Tail 30
