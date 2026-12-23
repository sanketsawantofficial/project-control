# limit=300
Front; if(Find "Got it"){Tap "Got it"; Zz .5}; Tap "Streaming keys"; Zz 1.5; WinShot k1; if(Find "Add"){Words | sls "Add"}; Tap "Music keys"; Zz 1.5; WinShot k2
gc $DATA\pc\deck.json -Raw | % { $_.Length; $_.Substring(0,[math]::Min(1500,$_.Length)) }
"app: $((App).Id)"
