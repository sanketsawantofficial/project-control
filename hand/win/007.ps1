# limit=300
$ProgressPreference="SilentlyContinue"; mkdir C:\t\b11 -Force | Out-Null; $p=(Invoke-WebRequest https://krez-control.netlify.app/ -UseBasicParsing).Content
[regex]::Matches($p,'https://github\.com/[^"]+?\.(exe|apk)') | % Value | Sort -Unique | % { $f="C:\t\b11\"+($_ -split '/')[-1]; Invoke-WebRequest $_ -OutFile $f -UseBasicParsing; "$_`n  $((Get-Item $f).Length) $((Get-FileHash $f).Hash.ToLower())" }
(Get-Item C:\t\b11\*setup*.exe).VersionInfo | % { "$($_.ProductName) $($_.ProductVersion)" }
