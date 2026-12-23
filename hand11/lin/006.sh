# limit=120
go 4; W | head -12; T "Get started"; P hand; T "Continue" 1 2; P pair; W | tail -12; T "Pair without" 1 6; P list; W | tail -8
adb logcat -d -t 300 | grep -i "nsd\|mdns" | tail -5; KS pc
