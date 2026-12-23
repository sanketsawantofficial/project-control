# limit=290
W | head -8; T "Cancel" 1 3; W | head -12; Pair; P paired; W | head -20; T 'Allow$' 1 1; T "Got it|OK" 1 1; T "Not now" 1 1; T "Next" 1 1; T "Next" 1 1; T "Done" 1 1; P deck; up && echo UP
for i in 1 2 3; do echo "== PC app closed and opened $i"; pkill -TERM -x deck-app; till down 10; [ $i = 1 ] && { sleep 3; P lost; }; sleep 4; Pc; till up 60; done
adb logcat -d -b crash | grep -c FATAL
