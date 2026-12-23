# limit=200
adb logcat -d -v brief | grep -E "AndroidRuntime|FATAL|ActivityManager.*(krez|died|crash)|lowmemory|Force" | cut -c1-240 | tail -40
go 5; P again; W | cut -c1-120; adb logcat -c; T "Get started" 1 3; P s2; W | cut -c1-120; adb logcat -d -v brief | grep -E "AndroidRuntime|FATAL|died" | cut -c1-240 | head -30
