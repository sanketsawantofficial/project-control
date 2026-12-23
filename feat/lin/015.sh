# limit=1700
S0=$SECONDS; (cd $R0/pc && cargo build --release --locked -p deck-app 2>&1 | tail -2); echo built $((SECONDS-S0)) s; pkill -x deck-app; sleep 1; Pc; sleep 6; xdotool windowmove $(K) 0 0; sleep 1; KS new
