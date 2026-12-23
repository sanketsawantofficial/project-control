Get-CimInstance Win32_Process -Filter "Name='msedge.exe'" | ? { $_.CommandLine -match 'http' -and $_.CommandLine -notmatch '--type' } | % { ($_.CommandLine -replace '.*(https?://\S+).*','$1') }
Zz 1; Shot all
