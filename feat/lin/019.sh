# limit=1700
(cd $R0 && git fetch -q --depth 1 origin feature/better-keys && git reset -q --hard FETCH_HEAD && git log -1 --format=%h)
S0=$SECONDS; (cd $R0/pc && cargo build --release --locked -p deck-app > /tmp/build19.txt 2>&1; echo built >> /tmp/build19.txt) &
sleep 1; echo "building behind"
