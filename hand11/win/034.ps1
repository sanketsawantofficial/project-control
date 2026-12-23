# limit=290
1..27 | % { if((Get-Content C:\build.txt -Tail 1) -match "done"){ return }; Zz 10 }; Get-Content C:\build.txt -Tail 3
