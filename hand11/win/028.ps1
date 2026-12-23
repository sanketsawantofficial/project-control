# limit=290
Tap "Phone can't find this PC?" 1 "Button"; Zz 1; Wheel 1380 600 -12; Zz 1; Shot a; Words -all | sls "browser|phone's page|address" ; $b=(Words | sls "Button.*browser" | select -First 1); "$b"; if($b){ $n=($b -split ' \| ')[1]; Tap $n; Zz 2; Wheel 1380 600 -12; Zz .5; Shot b; Words | select -Last 26 }
