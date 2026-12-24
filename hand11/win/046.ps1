# limit=295
1..29 | % { if((Get-Content C:\build.txt -Tail 1) -match "done"){ return }; Zz 10 }; Get-Content C:\build.txt -Tail 2
