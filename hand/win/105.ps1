# limit=300
Front; Tap "Get started" 1 Button; Zz .8; WinShot s2; foreach($i in 1..6){ if(Find "Next" 1 Button){Tap "Next" 1 Button}elseif(Find "Continue" 1 Button){Tap "Continue" 1 Button}else{break}; Zz 1.2; WinShot "n$i" }; Words | sls "^Button"
