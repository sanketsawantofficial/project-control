# A person's first hour with the PC app on a clean Windows PC, run on GitHub's Windows
# computer (walk.yml): install from the Setup file, open it, look at every screen it
# shows through Windows' own accessibility tree (what Narrator reads), open it twice,
# close and reopen it, install over the running copy. Pictures and the words on screen
# go to $Out; each step's result is one line in $Out/walk.txt. A step that goes wrong
# is written down and the walk goes on, so one run shows every problem.
param(
  [Parameter(Mandatory)] [string] $Setup,
  [Parameter(Mandatory)] [string] $Out,
  [Parameter(Mandatory)] [string] $Name
)
$ErrorActionPreference = "Continue"
New-Item -ItemType Directory -Force $Out | Out-Null
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms, System.Drawing
$UIA = [System.Windows.Automation.AutomationElement]
$script:problems = 0
$script:shot = 0

function Note([string] $line) { Write-Host $line; Add-Content "$Out/walk.txt" $line }
function Problem([string] $line) { $script:problems++; Note "PROBLEM: $line" }

function Picture([string] $what) {
  $script:shot++
  $file = "$Out/{0:D2}-$what.png" -f $script:shot
  $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
  $bmp.Save($file); $g.Dispose(); $bmp.Dispose()
}

function Copies { @(Get-Process deck-app -ErrorAction SilentlyContinue) }

# Run Setup quietly and wait for Setup only: Start-Process -Wait would also wait for the
# app that Setup opens again after an update, and so never return
function Run-Setup([string[]] $more) {
  $p = Start-Process -FilePath $Setup -ArgumentList (@("/VERYSILENT","/SUPPRESSMSGBOXES","/NORESTART","/CURRENTUSER") + $more) -PassThru
  if (-not $p.WaitForExit(300000)) { Problem "Setup still running after 5 minutes"; return -1 }
  $p.ExitCode
}

# The app's windows, as Windows' accessibility tree sees them
function Windows-Of([int] $id) {
  $cond = New-Object System.Windows.Automation.PropertyCondition($UIA::ProcessIdProperty, $id)
  @($UIA::RootElement.FindAll([System.Windows.Automation.TreeScope]::Children, $cond))
}

# Every name on screen, in order: what a person (or Narrator) can read
function Words([int] $id, [string] $what) {
  $lines = @()
  foreach ($w in Windows-Of $id) {
    $lines += "WINDOW: $($w.Current.Name)"
    $all = $w.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
    foreach ($e in $all) {
      $n = $e.Current.Name
      if ($n) { $lines += "$($e.Current.ControlType.ProgrammaticName -replace 'ControlType.','')`t$n" }
    }
  }
  $lines | Set-Content ("$Out/{0:D2}-$what.txt" -f $script:shot)
  $lines
}

# Press the first button or item whose name starts with the words
function Press([int] $id, [string] $label) {
  foreach ($w in Windows-Of $id) {
    $all = $w.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
    foreach ($e in $all) {
      if ($e.Current.Name -and $e.Current.Name.StartsWith($label)) {
        try {
          $e.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
          Note "Pressed: $($e.Current.Name)"
          return $true
        } catch { }
      }
    }
  }
  Problem "No button '$label' to press"
  $false
}

# The same, quietly: false when no such button shows
function Try-Press([int] $id, [string] $label) {
  foreach ($w in Windows-Of $id) {
    $all = $w.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
    foreach ($e in $all) {
      if ($e.Current.Name -and $e.Current.Name.StartsWith($label)) {
        try {
          $e.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
          Note "Pressed: $($e.Current.Name)"
          return $true
        } catch { }
      }
    }
  }
  $false
}

function Close-Window([int] $id) {
  foreach ($w in Windows-Of $id) {
    try { $w.GetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern).Close(); return $true } catch { }
  }
  $false
}

# 1. Install, as a person does: for this user, no admin
Note "== Install"
$code = Run-Setup @()
Note "Setup exit code: $code"
if ($code -ne 0) { Problem "Setup failed" }
$dir = Join-Path $env:LOCALAPPDATA "Programs\$Name\PC app"
$menu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\$Name.lnk"
if (-not (Test-Path $menu)) { Problem "No Start menu shortcut" }
$data = Join-Path $env:APPDATA "project-control"
Note "Settings folder before the first start: $(Test-Path $data)"

# 2. First start, from the Start menu
Note "== First start"
Invoke-Item $menu
Start-Sleep -Seconds 10
$first = Copies
Note "Copies running: $($first.Count)"
if ($first.Count -ne 1) { Problem "Expected one copy after the first start" }
Picture "first-start"
$id = $first[0].Id
$seen = Words $id "first-start"
Note "Names on screen: $($seen.Count)"
if ($seen.Count -lt 5) { Problem "Windows' accessibility tree shows almost nothing (Narrator can't read the app)" }
# The whole window on the screen, above the taskbar: a small laptop sees every button
Add-Type -AssemblyName System.Windows.Forms
$work = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
foreach ($w in Windows-Of $id) {
  $r = $w.Current.BoundingRectangle
  Note "Window: $([int]$r.Width) x $([int]$r.Height) at $([int]$r.X),$([int]$r.Y); screen's room: $($work.Width) x $($work.Height)"
  if ($r.Right -gt $work.Right + 8 -or $r.Bottom -gt $work.Bottom + 8 -or $r.X -lt $work.X - 8 -or $r.Y -lt $work.Y - 8) {
    Problem "The window is bigger than the screen: part of it, and its buttons, can't be seen"
  }
}

# 2b. The first steps, as a person new to it: pick what it's for, no phone yet, a deck
Note "== The first steps"
# The first page only says what it is (22 Dec); the second asks what it's for
if (-not (Try-Press $id "Get started")) { Problem "No 'Get started' on the first page" }
Start-Sleep -Seconds 2
Picture "first-steps-uses"
if (-not (Try-Press $id "Everyday")) { Note "No 'Everyday' to tick" }
$done = $false
$deckPicked = $false
foreach ($step in 1..8) {
  Start-Sleep -Seconds 2
  Picture "first-steps-$step"
  if (Try-Press $id "Open my deck") { $done = $true; break }
  if (Try-Press $id "Pair later") { continue }
  if (Try-Press $id "OBS later") { continue }
  # Step 3 waits for a starting deck to be picked, as a person picks one
  if (-not $deckPicked -and (Try-Press $id "Everyday:")) { $deckPicked = $true; continue }
  if (Try-Press $id "Next") { continue }
  Words $id "first-steps-stuck" | Out-Null
  break
}
if (-not $done) { Problem "Couldn't get through the first steps to 'Open my deck'" }
Start-Sleep -Seconds 2

# 3. Each page from the side bar, as a person clicks through
foreach ($page in "Deck", "Phones", "Sounds", "Routines", "Settings", "Home") {
  # Sounds shows only when its module is on; the first steps above left it off
  if ($page -eq "Sounds") {
    if (Try-Press $id $page) { Start-Sleep -Seconds 2; Picture "page-$page"; Words $id "page-$page" | Out-Null }
    else { Note "Sounds isn't in the side bar: its module is off" }
    continue
  }
  if (Press $id $page) {
    Start-Sleep -Seconds 2
    Picture "page-$page"
    Words $id "page-$page" | Out-Null
  }
}

# 3b. The first key press (plan 8.23): a key on the deck page runs and says so in a
# short note at the bottom. Play/pause is in the Everyday deck and harmless on GitHub's PC.
# (Home's What happened lists OBS, Panic, Mic Guard and phones, not every key.)
Note "== The first key press"
if (Press $id "Deck") {
  Start-Sleep -Seconds 2
  # Play/pause is on the Everyday deck's Music page
  if (-not (Try-Press $id "Music")) { Note "No 'Music' page" }
  Start-Sleep -Seconds 1
  $before = @(Words $id "deck-before-key" | Where-Object { $_ -match "Play/pause" }).Count
  if (Press $id "Play/pause") {
    Start-Sleep -Milliseconds 700
    Picture "key-pressed"
    $after = @(Words $id "key-pressed" | Where-Object { $_ -match "Play/pause" }).Count
    if ($after -le $before) { Problem "Pressed Play/pause, but no note said it ran" }
    else { Note "The key ran, and a note said so" }
  }
  Press $id "Home" | Out-Null
  Start-Sleep -Seconds 2
}

# 4. The person opens it again from the Start menu, as people do when they can't see it
Note "== Open it a second time"
Invoke-Item $menu
Start-Sleep -Seconds 8
$now = Copies
Note "Copies running: $($now.Count)"
if ($now.Count -gt 1) { Problem "Opening the app again started a second copy ($($now.Count) running)" }
Picture "opened-twice"
$now | Where-Object { $_.Id -ne $id } | ForEach-Object { Words $_.Id "second-copy" | Out-Null; Stop-Process -Id $_.Id -Force }

# 5. The "try without OBS" shortcut while the app runs
$practice = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\$Name - try without OBS.lnk"
if (Test-Path $practice) {
  Note "== Try without OBS, while the app runs"
  Invoke-Item $practice
  Start-Sleep -Seconds 8
  $now = Copies
  Note "Copies running: $($now.Count)"
  if ($now.Count -gt 1) { Problem "'Try without OBS' started a second copy next to the running one" }
  Picture "practice-while-running"
  $now | Where-Object { $_.Id -ne $id } | ForEach-Object { Stop-Process -Id $_.Id -Force }
}

# 6. Close the window: the app asks whether to keep running
Note "== Close the window"
if (Close-Window $id) {
  Start-Sleep -Seconds 2
  Picture "closing"
  Words $id "closing" | Out-Null
}

# 7. Install the same version again over the running app (what an update does)
Note "== Install over the running app"
$code = Run-Setup @()
Note "Setup exit code over the running app: $code"
if ($code -ne 0) { Problem "Installing over the running app failed (exit $code)" }
Start-Sleep -Seconds 5
$after = (Copies).Count
Note "Copies running after setup: $after"
if ($after -ne 1) { Problem "After a quiet update the app should be running again, once (found $after)" }

# 8. Quit everything, start again: settings and deck still there
Get-Process deck-app -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Seconds 2
Note "== Start again"
Note "Settings folder: $(Get-ChildItem $data -Name -ErrorAction SilentlyContinue)"
Invoke-Item $menu
Start-Sleep -Seconds 10
$again = Copies
if ($again.Count -ne 1) { Problem "Expected one copy after starting again, found $($again.Count)" }
else { Picture "started-again"; Words $again[0].Id "started-again" | Out-Null }

# 9. Setup's "Start when Windows starts" and the app's own switch are the same thing
Note "== Setup with Start when Windows starts"
Get-Process deck-app -ErrorAction SilentlyContinue | Stop-Process -Force
$code = Run-Setup @("/TASKS=startup")
Note "Setup exit code: $code"
$run = (Get-ItemProperty "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -ErrorAction SilentlyContinue).$Name
$lnk = Test-Path (Join-Path ([Environment]::GetFolderPath("Startup")) "$Name.lnk")
Note "Run entry: $run; startup-folder shortcut: $lnk"
if ($lnk -and $run) { Problem "Two ways to start with Windows: two copies would start at sign-in" }
if (-not $run -and -not $lnk) { Problem "Setup's start-with-Windows choice did nothing" }

# 10. Uninstall leaves nothing that starts at sign-in
Note "== Uninstall"
$un = Join-Path $dir "unins000.exe"
if (Test-Path $un) {
  # The uninstaller hands over to a copy of itself and ends at once: wait for the app's file to go
  Start-Process -FilePath $un -ArgumentList "/VERYSILENT","/SUPPRESSMSGBOXES"
  for ($i = 0; $i -lt 60 -and (Test-Path (Join-Path $dir "deck-app.exe")); $i++) { Start-Sleep -Seconds 1 }
  Start-Sleep -Seconds 2
  $run = (Get-ItemProperty "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -ErrorAction SilentlyContinue).$Name
  if ($run) { Problem "Uninstall left the start-with-Windows entry behind: $run" }
  if (Test-Path (Join-Path $dir "deck-app.exe")) { Problem "Uninstall left the app behind" }
  Note "Copies running after uninstall: $((Copies).Count)"
}

Note "== Problems found: $script:problems"
