# limit=290
foreach($n in "processor","graphics","memory"){ Tap "Add a key"; Zz 1.2; Type $n; Zz 1.2; Shot "f-$n"; Keys "{ENTER}"; Zz 1.2; Shot "a-$n" }; Words | select -First 60
