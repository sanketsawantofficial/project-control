# limit=280
$s="C:\second"; $u = git -C $env:GITHUB_WORKSPACE remote get-url origin; if(!$u){ $u="https://github.com/sanketsawantofficial/project-control" }
git clone -q --depth 1 -b feature/second-round $u $s 2>&1 | Select -Last 3; git -C $s log --oneline -1
Get-Content $s\.github\workflows\apps.yml | Select-String "cargo|rustup|LIBCLANG|env:|link" | Select -First 30
cmd /c "cargo --version & rustc --version"; Get-PSDrive C | % { [int]($_.Free/1GB) }
Start-Process -WindowStyle Hidden cmd "/c cd /d $s\pc && cargo build --release --locked -p deck-app > C:\build.txt 2>&1 & echo done >> C:\build.txt"
Zz 60; Get-Content C:\build.txt -Tail 5
