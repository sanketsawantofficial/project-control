C 484 405 1 1; C 948 209 1 .8; KS panic; C 1227 767 1 .5; P now; T "Just chatting" 1 .4; P t1; sleep 1; P t2; Obs GetCurrentProgramScene '{}' | cut -c1-80
T "Panic" 1 .5; P pan; sleep 1.5; P pan2; W | tail -22; Obs GetCurrentProgramScene '{}' | cut -c1-80; KS pcp
