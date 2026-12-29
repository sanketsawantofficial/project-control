$PSStyle.OutputRendering="PlainText"
$ErrorActionPreference = "Continue"
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms, System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices; using System.Text;
public static class U {
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f,int dx,int dy,int d,IntPtr e);
  [DllImport("user32.dll")] public static extern void keybd_event(byte k,byte s,uint f,IntPtr e);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h,int c);
  [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h,int x,int y,int w,int e,bool r);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h,StringBuilder s,int n);
}
"@
[U]::SetProcessDPIAware() | Out-Null
$UIA = [System.Windows.Automation.AutomationElement]
$APPDIR = "$env:LOCALAPPDATA\Programs\KreZ Control\PC app"
$DATA = "$env:APPDATA\project-control"
$script:shotn = 0
function Zz([double]$s) { Start-Sleep -Milliseconds ([int]($s*1000)) }
function Shot([string]$what = "s", [int]$x=0,[int]$y=0,[int]$w=0,[int]$h=0) {
  $script:shotn++
  $b = [System.Windows.Forms.SystemInformation]::VirtualScreen
  if ($w -eq 0) { $x=$b.X;$y=$b.Y;$w=$b.Width;$h=$b.Height }
  $bmp = New-Object System.Drawing.Bitmap $w,$h; $g=[System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($x,$y,0,0,(New-Object System.Drawing.Size $w,$h))
  $f = "{0}/{1}-{2:D2}-{3}.png" -f $env:OUT,$env:STEP,$script:shotn,$what
  $bmp.Save($f); $g.Dispose(); $bmp.Dispose(); "shot: $(Split-Path $f -Leaf)"
}
function Click([int]$x,[int]$y,[string]$b="l",[int]$n=1) {
  [U]::SetCursorPos($x,$y)|Out-Null; Zz 0.08
  $d=2;$u=4; if($b -eq "r"){$d=8;$u=16}
  1..$n | % { [U]::mouse_event($d,0,0,0,[IntPtr]::Zero); Zz 0.05; [U]::mouse_event($u,0,0,0,[IntPtr]::Zero); Zz 0.08 }
}
function Hover([int]$x,[int]$y) { [U]::SetCursorPos($x-2,$y)|Out-Null; Zz 0.05; [U]::mouse_event(1,2,0,0,[IntPtr]::Zero) }
function Drag([int]$x,[int]$y,[int]$x2,[int]$y2,[double]$hold=0.3) {
  [U]::SetCursorPos($x,$y)|Out-Null; Zz 0.1; [U]::mouse_event(2,0,0,0,[IntPtr]::Zero); Zz $hold
  1..20 | % { [U]::SetCursorPos([int]($x+($x2-$x)*$_/20),[int]($y+($y2-$y)*$_/20))|Out-Null; [U]::mouse_event(1,0,0,0,[IntPtr]::Zero); Zz 0.03 }
  Zz 0.3; [U]::mouse_event(4,0,0,0,[IntPtr]::Zero)
}
function Wheel([int]$x,[int]$y,[int]$n) { [U]::SetCursorPos($x,$y)|Out-Null; Zz 0.05; 1..[math]::Abs($n) | % { [U]::mouse_event(0x800,0,0,(120*[math]::Sign($n)),[IntPtr]::Zero); Zz 0.04 } }
function Keys([string]$k) { [System.Windows.Forms.SendKeys]::SendWait($k); Zz 0.15 }
function Type([string]$t) { Set-Clipboard $t; Keys "^v" }
# Chord by virtual keys, for global shortcuts: Chord 0x11 0x12 0x50
function Chord([int[]]$ks) { foreach($k in $ks){[U]::keybd_event($k,0,0,[IntPtr]::Zero);Zz 0.04}; [array]::Reverse($ks); foreach($k in $ks){[U]::keybd_event($k,0,2,[IntPtr]::Zero);Zz 0.04} }
function App { Get-Process deck-app -ErrorAction SilentlyContinue | Select-Object -First 1 }
function Wins([int]$id) { @($UIA::RootElement.FindAll([System.Windows.Automation.TreeScope]::Children,(New-Object System.Windows.Automation.PropertyCondition($UIA::ProcessIdProperty,$id)))) }
function All([int]$id) { foreach($w in Wins $id){ $w; $w.FindAll([System.Windows.Automation.TreeScope]::Descendants,[System.Windows.Automation.Condition]::TrueCondition) } }
# Everything on screen: kind, words, centre
function Words([int]$id=0,[switch]$all) {
  if(!$id){$id=(App).Id}
  foreach($e in All $id){ $c=$e.Current; if($c.Name -and ($all -or -not $c.IsOffscreen)){ $r=$c.BoundingRectangle; $v=""; $p=$null
    if($e.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern,[ref]$p)){$v=" [$($p.Current.ToggleState)]"}
    elseif($e.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern,[ref]$p)){$v=" [=$($p.Current.Value)]"}
    "{0} {1},{2} {3}x{4} | {5}{6}{7}" -f ($c.ControlType.ProgrammaticName -replace 'ControlType.',''),[int]($r.X+$r.Width/2),[int]($r.Y+$r.Height/2),[int]$r.Width,[int]$r.Height,($c.Name -replace "`n"," / "),$v,$(if(!$c.IsEnabled){" (off)"}) } }
}
# Click on the thing with these words, with the real mouse
function Find([string]$label,[int]$nth=1,[string]$kind="") {
  $id=(App).Id; $hits=@(); foreach($e in All $id){ $c=$e.Current; if($c.Name -and !$c.IsOffscreen -and (!$kind -or $c.ControlType.ProgrammaticName -like "*$kind") -and ($c.Name -eq $label)){$hits+=$e} }
  if($hits.Count -lt $nth){ $hits=@(); foreach($e in All $id){ $c=$e.Current; if($c.Name -and !$c.IsOffscreen -and (!$kind -or $c.ControlType.ProgrammaticName -like "*$kind") -and $c.Name.StartsWith($label)){$hits+=$e} } }
  if($hits.Count -ge $nth){$hits[$nth-1]}
}
function Tap([string]$label,[int]$nth=1,[string]$kind="",[string]$b="l") {
  $e=Find $label $nth $kind
  if(!$e){"NOT FOUND: $label"; return}
  $r=$e.Current.BoundingRectangle; $x=[int]($r.X+$r.Width/2); $y=[int]($r.Y+$r.Height/2); Click $x $y $b
  "tapped: $($e.Current.Name -replace "`n",' / ') at $x,$y"
}
function Front { $w=(App); if($w){ [U]::ShowWindow($w.MainWindowHandle,9)|Out-Null; [U]::SetForegroundWindow($w.MainWindowHandle)|Out-Null } }
function FrontName { $s=New-Object System.Text.StringBuilder 300; [U]::GetWindowText([U]::GetForegroundWindow(),$s,300)|Out-Null; $s.ToString() }
function Obs { node C:\t\obs.js @args }
$adb="$env:ANDROID_HOME\platform-tools\adb.exe"
function PShot([string]$w="p") { $script:shotn++; $f="{0}/{1}-{2:D2}-{3}.png" -f $env:OUT,$env:STEP,$script:shotn,$w; & $adb shell screencap -p /sdcard/s.png | Out-Null; & $adb pull /sdcard/s.png $f 2>&1 | Out-Null; "phone shot: $(Split-Path $f -Leaf)" }
function PWords { & $adb shell rm -f /sdcard/u.xml; $m=''; foreach($i in 1..3){ $m="$(& $adb shell uiautomator dump /sdcard/u.xml 2>&1)"; if($m -like '*dumped*'){break} }; if($m -notlike '*dumped*'){"(no words: $m)"; return}; & $adb pull /sdcard/u.xml C:\t\u.xml 2>&1 | Out-Null; [xml]$x=Get-Content C:\t\u.xml -Raw -Encoding utf8; foreach($n in $x.SelectNodes("//node")){ $t=(@($n.text,$n.'content-desc')|?{$_}) -join " / "; if($t -or $n.clickable -eq "true"){ $b=[regex]::Matches($n.bounds,'\d+')|%{[int]$_.Value}; "{0},{1} {2}x{3}{4}{5}{6}{7} | {8}" -f [int](($b[0]+$b[2])/2),[int](($b[1]+$b[3])/2),($b[2]-$b[0]),($b[3]-$b[1]),$(if($n.clickable -eq 'true'){' tap'}),$(if($n.enabled -eq 'false'){' off'}),$(if($n.checked -eq 'true'){' [on]'}),$(if($n.selected -eq 'true'){' sel'}),($t -replace "`n"," / ") } } }
function PTap([string]$label,[int]$nth=1,[int]$ms=0) { $all=PWords; $h=@($all|?{ ($_ -split ' \| ',2)[1] -eq $label -or ($_ -split ' \| ',2)[1].Split(" / ")[0] -eq $label }); if($h.Count -lt $nth){$h=@($all|?{ ($_ -split ' \| ',2)[1].StartsWith($label)})}; if($h.Count -lt $nth){"PHONE NOT FOUND: $label"; return}; $xy=($h[$nth-1] -split ' ')[0] -split ','; if($ms){& $adb shell input swipe $xy[0] $xy[1] $xy[0] $xy[1] $ms}else{& $adb shell input tap $xy[0] $xy[1]}; "phone tapped $label at $xy" }
function Front { $w=(App); if($w){ [U]::keybd_event(0x12,0,0,[IntPtr]::Zero); [U]::keybd_event(0x12,0,2,[IntPtr]::Zero); [U]::ShowWindow($w.MainWindowHandle,9)|Out-Null; [U]::SetForegroundWindow($w.MainWindowHandle)|Out-Null; Zz .3; if((FrontName) -notlike "KreZ*"){"(front is $(FrontName))"} } }
function WinShot([string]$w="w") { $h=(App).MainWindowHandle; $r=(Wins (App).Id | ? { $_.Current.Name -like "KreZ*" } | Select -First 1).Current.BoundingRectangle; Shot $w ([math]::Max(0,[int]$r.X)) ([math]::Max(0,[int]$r.Y)) ([int]$r.Width) ([int]$r.Height) }
function QR { $e=Find "QR code"; if(!$e){"no QR on screen";return}; $r=$e.Current.BoundingRectangle; $w=[int]$r.Width; $s=New-Object System.Drawing.Bitmap $w,$w; $g=[System.Drawing.Graphics]::FromImage($s); $g.CopyFromScreen([int]$r.X,[int]$r.Y,0,0,(New-Object System.Drawing.Size $w,$w)); $n=New-Object System.Drawing.Bitmap 1920,1080; $h=[System.Drawing.Graphics]::FromImage($n); $h.Clear([System.Drawing.Color]::White); $h.InterpolationMode="NearestNeighbor"; $h.DrawImage($s,510,90,900,900); $f="C:/t/qr$(Get-Random).png"; $n.Save($f); Obs SetInputSettings "{`"inputName`":`"qrimg`",`"inputSettings`":{`"file`":`"$f`"}}" }
function PGo { & $adb shell monkey -p com.imarjja.krezcontrol -c android.intent.category.LAUNCHER 1 2>&1 | Out-Null; Zz 3 }
function Pg($n,$skip=0){ "=== $n"; Zz 1; WinShot ($n -replace '\W',''); Words | ? { $_ -notmatch '^(Text) .*' -or $true } | Select -Skip $skip }
function QRW { $e=Find "QR code"; if(!$e){"no QR on screen";return}; $r=$e.Current.BoundingRectangle; $w=[int]$r.Width; $s=New-Object System.Drawing.Bitmap $w,$w; $g=[System.Drawing.Graphics]::FromImage($s); $g.CopyFromScreen([int]$r.X,[int]$r.Y,0,0,(New-Object System.Drawing.Size $w,$w)); $n=New-Object System.Drawing.Bitmap 1000,1000; $h=[System.Drawing.Graphics]::FromImage($n); $h.Clear([System.Drawing.Color]::White); $h.InterpolationMode="NearestNeighbor"; $h.DrawImage($s,150,20,700,700); $f="C:\t\qr$(Get-Random).png"; $n.Save($f); & $adb emu virtualscene-image wall $f; & $adb emu virtualscene-image table $f }
$rx="C:\t\ring.txt"
# What holds the keyboard now, as Windows tells a screen reader
function Fo { $e=$UIA::FocusedElement; $c=$e.Current; $r=$c.BoundingRectangle; "focus: {0} '{1}' help='{2}' at {3},{4} {5}x{6}" -f ($c.ControlType.ProgrammaticName -replace 'ControlType.',''),($c.Name -replace "`n",' / '),$c.HelpText,[int]($r.X),[int]($r.Y),[int]$r.Width,[int]$r.Height }
function Tabs([int]$n) { 1..$n | % { Keys "{TAB}"; Zz .12; Fo } }

# Press a key on the Deck page and say what's new on the screen after it
function Try-Key([string]$label,[double]$wait=1.2) {
  $was=@{}; Words | % { $was[($_ -split ' \| ',2)[1]]=1 }
  $t=Tap $label 1 Button; Zz $wait
  $new=@(Words | % { ($_ -split ' \| ',2)[1] } | ? { !$was[$_] } | Select -Unique -First 6)
  "[$label] " + $(if($t -like "NOT*"){"NOT FOUND "}) + ($new -join '  ||  ')
}

# Stand-in call apps, and what each one was sent
function Open-Call([string]$name,[string]$title) { $log="C:\t\$name.log"; Remove-Item $log -EA SilentlyContinue; Start-Process "C:\t\apps\$name.exe" -ArgumentList "`"$title`"","$log"; Zz 1.5 }
function Close-Call([string]$name) { Get-Process $name -EA SilentlyContinue | ? { $_.Path -like 'C:\t\apps\*' } | Stop-Process -Force; Zz .5 }
function Got([string]$name) { $log="C:\t\$name.log"; if(Test-Path $log){ $t=(Get-Content $log) -join ' '; Remove-Item $log; $t } else { "(nothing)" } }
# Press a key of the Deck page with the mouse; a key that is held asks first
function Press-Key([string]$label,[string]$app) {
  Front; $t=Tap $label 1 Button; Zz .8
  if ($t -like "NOT*") { "$label : NOT FOUND"; return }
  $more=""; if ((Got-Peek $app) -eq "") { $w=@(Words | ? { $_ -like 'Button*' } | % { ($_ -split ' \| ',2)[1] }); $yes=$w | ? { $_ -match '^(Yes|Leave|Press it|Do it|Go on|Run it|Use it)' } | Select -First 1; if($yes){ $null=Tap $yes 1 Button; Zz .9; $more=" (asked first: $yes)" } }
  "$label -> $app got: $(Got $app)$more"
}
function Got-Peek([string]$name) { $log="C:\t\$name.log"; if(Test-Path $log){ (Get-Content $log) -join ' ' } else { "" } }
