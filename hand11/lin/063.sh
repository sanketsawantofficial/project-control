# limit=290
xdotool windowactivate $(K); KS home; for k in ctrl+2 ctrl+3 ctrl+4 ctrl+5 ctrl+6 ctrl+7; do xdotool key --clearmodifiers $k; sleep 1.2; KS ${k/+/}; done; tail -3 /tmp/soak2.txt
