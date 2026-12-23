T "Settings" 1 1.5; P set; T "Large" 1 1; P setl; adb shell input keyevent BACK; sleep 1; P large; W | sed -n 4,30p; T "Settings" 1 1; T "Medium" 1 1; adb shell input keyevent BACK; sleep 1
Obs StartStream '{}' ; sleep 2; P live; pgrep -x obs >/dev/null && pkill -TERM -x obs; sleep 4; P obsclosed; W | sed -n 1,20p
