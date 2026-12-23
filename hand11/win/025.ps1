# limit=290
Keys "{ENTER}"; Zz 1.5; Shot added; foreach($n in "graphics card","number: PC's memory"){ Tap "Add a key"; Zz 1.2; Keys $n; Zz 1; Keys "{ENTER}"; Zz 1.2 }; Shot three
Words | ? { $_ -match "Processor|Graphics|Memory|%" }
