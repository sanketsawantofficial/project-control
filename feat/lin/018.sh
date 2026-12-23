# limit=1700
(cd $R0 && git fetch -q --depth 1 origin feature/better-keys && git reset -q --hard FETCH_HEAD && git log -1 --format=%h)
S0=$SECONDS; (cd $R0/pc && cargo build --release --locked -p deck-app 2>&1 | tail -1); echo built $((SECONDS-S0)) s; pkill -x deck-app; sleep 1; Pc; sleep 6; xdotool windowmove $(K) 0 0; sleep 1; C 84 480 1 1.5; KS routines; C 1170 110 1 1.5; KS new
