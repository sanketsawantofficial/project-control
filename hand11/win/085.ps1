# limit=295
1..28 | % { if((Get-Content C:\walk.txt -Tail 1) -match "done"){ return }; Zz 10 }; Get-Content C:\walk.txt -Tail 3
