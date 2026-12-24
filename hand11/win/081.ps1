# limit=150
Get-Content C:\build.txt | sls "error|Finished|denied"; Start-Process C:\second\pc\target\release\deck-app.exe; Zz 8; Front; Keys "^k"; Zz .8; Keys "show plan{ENTER}"; Zz 1.5; Shot before
Tap "Start the show"; Zz 1.5; Obs GetCurrentProgramScene; Shot started; Tap "Next part"; Zz 1.5; Obs GetCurrentProgramScene; Tap "Stop the plan"; Zz 1.2; Shot stopped
Words | ? { $_ -match "Remove part|Start the show" }
Keys "^k"; Zz .8; Keys "routines{ENTER}"; Zz 1.5; Shot routines
