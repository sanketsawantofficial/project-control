# limit=300
function Up { if(!(App)){ $s=(gc $DATA\pc\crash.txt -EA SilentlyContinue | select -Skip 2) -join ' '; "   >>> CRASHED: $s"; Start-Process "$APPDIR\deck-app.exe"; Zz 5; Front; Zz .5; $null=Tap "Not now"; Zz .4 } else {"   >>> still running"} }
Front; Click 1354 559; Zz 2; if(App){WinShot intomic; Words | Select -Last 14}; Up
$null=Tap "Settings"; Zz .5; $null=Tap "Starting and updates" 1 Button; Zz .5; Words | sls "Start with Windows"
$null=Tap "About" 1 Button; Zz .5; Tap "Report a problem"; Zz 1; if(App){WinShot report; Words | Select -Last 30}; Up
New-Item -ItemType Directory C:\t\snd -Force | Out-Null
function Wav($f,$sec,$hz){ $n=[int](22050*$sec); $m=New-Object IO.MemoryStream; $w=New-Object IO.BinaryWriter $m; $w.Write([Text.Encoding]::ASCII.GetBytes("RIFF")); $w.Write([int](36+2*$n)); $w.Write([Text.Encoding]::ASCII.GetBytes("WAVEfmt ")); $w.Write(16);$w.Write([int16]1);$w.Write([int16]1);$w.Write(22050);$w.Write(44100);$w.Write([int16]2);$w.Write([int16]16);$w.Write([Text.Encoding]::ASCII.GetBytes("data"));$w.Write([int](2*$n)); $b=New-Object byte[] (2*$n); for($i=0;$i -lt $n;$i+=1){$v=[int16](8000*[math]::Sin(6.2832*$hz*$i/22050)); $b[2*$i]=$v -band 255; $b[2*$i+1]=($v -shr 8) -band 255}; $w.Write($b); [IO.File]::WriteAllBytes($f,$m.ToArray()) }
Wav C:\t\snd\airhorn.wav 2 440; Wav "C:\t\snd\A very very long sound name that a person downloaded from the internet (1) final FINAL.wav" 1 660; Wav C:\t\snd\drums.wav 6 220; "not a sound" | Set-Content C:\t\snd\broken.mp3; fsutil file createnew C:\t\snd\big.wav 20000000 | Out-Null; gci C:\t\snd | % Name
