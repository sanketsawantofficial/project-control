# limit=290
for i in 1 2; do adb shell input swipe 540 2000 540 500 300; sleep 1; done; T "Advanced settings" 1 2; adb shell input swipe 540 2000 540 500 300; sleep 1; T "Developer settings" 1 2; W | head -30; T "Display speech output" 1 1.5; T "Display speech" 1 1; W | grep -i speech; P dev
