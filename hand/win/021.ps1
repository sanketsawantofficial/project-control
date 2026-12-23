Front; Shot qr 80 205 176 176; $f="$env:OUT/$env:STEP-01-qr.png"; $f=(Get-ChildItem "$env:OUT/$env:STEP-*-qr.png")[0].FullName
$b=[System.Drawing.Image]::FromFile($f); $n=New-Object System.Drawing.Bitmap 900,900; $g=[System.Drawing.Graphics]::FromImage($n); $g.InterpolationMode="NearestNeighbor"; $g.Clear([System.Drawing.Color]::White); $g.DrawImage($b,100,100,700,700); $n.Save("C:\t\qr.png"); $n.Dispose(); $b.Dispose()
& $adb shell input tap 888 1360; Zz .7
& $adb shell pm grant com.imarjja.krezcontrol android.permission.CAMERA
& $adb emu virtualscene-image wall C:\t\qr.png; & $adb emu virtualscene-image table C:\t\qr.png
PTap "Scan the QR code"; Zz 5; PShot scan; Zz 2; PShot scan2; PWords
