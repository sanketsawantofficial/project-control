# limit=290
Tap "Clear Find an action"; Keys "PC's"; Zz 1; Shot pcs; Words | sls "Number" | select -First 10
foreach($n in "processor, This PC","PC's graphics card, This PC","PC's memory, This PC"){ $l = if($n -like "PC's*"){"Number: $n"}else{"Number: PC's $n"}; Tap $l; Zz 2; Tap "Add a key"; Zz 1.2; Tap "Clear Find an action"; Keys "PC's"; Zz 1 }
Shot three; Words | ? { $_ -match "Processor|Graphics|Memory|%" }
