# limit=200
Remove-Item $DATA\pc\crash.txt -EA SilentlyContinue; Front; Tap "What's new" 1 Button; Zz 2; Shot wn; "app running: $([bool](App))"; gc $DATA\pc\crash.txt -EA SilentlyContinue
