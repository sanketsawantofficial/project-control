# limit=300
(cd $R0 && git fetch -q --depth 1 origin feature/better-keys && git reset -q --hard FETCH_HEAD && git log -1 --format=%h)
(cd $R0/pc && setsid nohup cargo build --release --locked -p deck-app > /tmp/build19.txt 2>&1 < /dev/null &)
adb devices | tail -2; pgrep -x deck-app; go 4; P deck
C 84 480 1 1.5; KS routines
# Every hour, remind me: Try it now, and look at the phone
C 653 316 1 1.2; KS tried; P message; W | head -20
