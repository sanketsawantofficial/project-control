# limit=290
xdotool windowactivate $(K); xdotool key --clearmodifiers ctrl+1; sleep 1.2; KS home; xdotool key --clearmodifiers Next; sleep 1; KS homedown; tail -3 /tmp/soak2.txt
