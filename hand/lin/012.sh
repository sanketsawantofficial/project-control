C 1070 747 1 .6; C 926 240 1 1.2; Obs GetCurrentProgramScene '{}' | cut -c1-80; KS undone; sleep 1; P after; W | head -12
T "Keep it hidden" 1 1; T "Done" 1 1; P after2; W | sed -n 4,22p; xdotool key ctrl+alt+p; sleep 1.5; Obs GetCurrentProgramScene '{}' | cut -c1-80; P hot; KS hot
