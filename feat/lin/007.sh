# limit=240
T 'Allow$' 1 1.5; T "Not now" 1 1; T "Skip" 1 1; T "BRB" 1 1.5; T "Controls" 1 1.5; P controls; W | sed -n '8,60p'; T "Replay buffer" 1 1.5; P replay; T "Last scene" 1 1.5; P last; T "Save a clip" 1 2; P clip; ls -la ~/vid; Obs GetReplayBufferStatus '{}' GetCurrentProgramScene '{}'; KS pc
