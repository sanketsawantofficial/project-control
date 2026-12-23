# Runs each new step feat/win/NNN.ps1 once, in its own process, and pushes what it made
$in = (Get-Location).Path
$out = "C:\t\out"; New-Item -ItemType Directory -Force $out | Out-Null
$auth = git config --get-regexp 'http.*extraheader'
$url = git remote get-url origin
git -C $out init -q -b walk-results/feat-win
git -C $out remote add origin $url
git config --get http.https://github.com/.extraheader | ForEach-Object { git -C $out config http.https://github.com/.extraheader $_ }
# checkout@v5+ may keep the header in an included file
git config --get-all --includes http.https://github.com/.extraheader | Select-Object -First 1 | ForEach-Object { git -C $out config http.https://github.com/.extraheader $_ }
git -C $out config user.name walk; git -C $out config user.email walk@users.noreply.github.com
$env:OUT = $out
$first = $true
function Push-Out($msg) {
  git -C $out add -A; git -C $out commit -qm $msg --allow-empty
  if ($script:first) { git -C $out push -q -f origin HEAD:walk-results/feat-win } else { git -C $out push -q origin HEAD:walk-results/feat-win }
  $script:first = $false
}
"ready" | Set-Content "$out/ready.txt"; Push-Out "ready"
$done = @{}
$clock = [Diagnostics.Stopwatch]::StartNew()
while ($clock.Elapsed.TotalMinutes -lt 335) {
  git fetch -q --depth 1 origin test/features 2>$null; git reset -q --hard FETCH_HEAD 2>$null
  if (Test-Path "$in/feat/win/stop") { break }
  foreach ($f in Get-ChildItem "$in/feat/win" -Filter "*.ps1" | Sort-Object Name) {
    if ($f.Name -eq "lib.ps1" -or $done[$f.Name]) { continue }
    $done[$f.Name] = $true
    $n = $f.BaseName; $env:STEP = $n
    Copy-Item $f.FullName "C:\t\step.ps1" -Force; Copy-Item "$in/feat/win/lib.ps1" "C:\t\lib.ps1" -Force; Copy-Item "$in/feat/win/obs.js" "C:\t\obs.js" -Force; Copy-Item "$in/feat/mkdeck.cjs" "C:\t\mkdeck.cjs" -Force
    $limit = 240; if ((Get-Content $f.FullName -First 1) -match 'limit=(\d+)') { $limit = [int]$Matches[1] }
    $p = Start-Process pwsh -ArgumentList "-NoProfile","-Command",". C:\t\lib.ps1; . C:\t\step.ps1" -PassThru -NoNewWindow -RedirectStandardOutput "$out/$n.txt" -RedirectStandardError "$out/$n.err.txt" -WorkingDirectory C:\t
    if (-not $p.WaitForExit($limit * 1000)) { $p.Kill(); Add-Content "$out/$n.txt" "STEP TIMED OUT after $limit s" }
    Start-Sleep -Milliseconds 200
    if ((Get-Item "$out/$n.err.txt" -ErrorAction SilentlyContinue).Length -eq 0) { Remove-Item "$out/$n.err.txt" -ErrorAction SilentlyContinue }
    "done" | Set-Content "$out/$n.done"
    Push-Out "step $n"
  }
  Start-Sleep -Seconds 2
}
exit 0
