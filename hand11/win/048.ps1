# limit=295
App | Stop-Process; 1..28 | % { if((Get-Content C:\build.txt -Tail 1) -match "done"){ return }; Zz 10 }; Get-Content C:\build.txt | sls "error|Finished|denied"; Get-Content C:\build.txt -Tail 1
