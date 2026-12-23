# limit=300
Front; foreach($s in "Giveaway","Chapters","Stats","Routines","Phones"){ Tap $s 1 Button; Zz .8; WinShot $s; "=== $s"; Words | Select -Skip 40 }
