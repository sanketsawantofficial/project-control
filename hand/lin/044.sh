# limit=420
T "While live" 1 1; P live; W | tail -n +11; T Dock 1 1; P dock; W | tail -n +11;  T Screen 1 1; P screen;  W | tail -n +11; adb shell input swipe 540 1900 540 900 300; sleep .6; P screen2; W | tail -20
