# limit=200
Set-Location C:\second\pc\app; $x=(Get-ChildItem C:\walk\debug\deps\walk-*.exe | select -First 1).FullName; $x
1..4 | % { $i=$_; Start-Process -FilePath $x -ArgumentList "--nocapture" -NoNewWindow -RedirectStandardError "C:\w$i.err" -RedirectStandardOutput "C:\w$i.out" -PassThru } | % { $_.WaitForExit(170000) | Out-Null }
1..4 | % { "run $_"; Get-Content "C:\w$_.err" | sls "DUMP|^page|panicked|nothing on" | % { "$_".Substring(0,[math]::Min(700,"$_".Length)) }; Get-Content "C:\w$_.out" | sls "^test " }
