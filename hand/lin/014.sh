go 3; P now; T "Done" 1 1; W | sed -n 4,40p; P deck; T "Levels" 1 1.2; P levels; W | sed -n 4,30p; T "Controls" 1 1; P controls; T "Panic" 1 1.2; T "Done" 1 1; P afterpanic; W | tail -30
