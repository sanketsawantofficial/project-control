# limit=300
xdotool key Return; sleep 2; Obs StartStream '{}'; sleep 6; Obs GetStreamStatus '{}'; for i in 1 2 3 4 5 6 7 8; do (timeout 60 sh -c 'while :; do :; done' &) ; done; sleep 30; xdotool windowactivate $(K); sleep .8; C 1206 758 1 .3; C 70 84 1 1.5; KS home; sleep 2; Obs GetStats '{}' StopStream '{}'; sleep 3; KS after
