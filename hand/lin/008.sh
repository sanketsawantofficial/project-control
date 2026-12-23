T "Starting soon"; P k1; W | head -30; T "Panic"; P panic; W | tail -8; T "Mic" ; P mic; T "Clip"; P clip; adb shell input swipe 540 1133 540 1133 1200; sleep 1; P hold; W | tail -12
