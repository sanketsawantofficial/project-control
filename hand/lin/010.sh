T "Not now" 1 .5; T "Levels" 1 1.2; P levels; W | sed -n 4,30p; T "Scenes" 1 1; P back; T "Panic" 1 .7; P pan; sleep 1; P pan2; W | tail -24; Obs GetCurrentProgramScene '{}' | cut -c1-80; KS pcp
