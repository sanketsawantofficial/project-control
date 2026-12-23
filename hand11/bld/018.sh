# limit=2400
pkill -9 -f new-deck-app; Get; cd $W/pc; (time cargo build --locked -p deck-app --example shots --bin deck-app) 2>&1 | grep -v "deck-app@" | grep -v "^ *Compiling" | tail -20; cp target/debug/deck-app /tmp/new-deck-app; xz -T4 -1 -k -c /tmp/new-deck-app > $OUT/deck-app.xz
export HOME=/tmp/kbhome6 XDG_CONFIG_HOME=/tmp/kbhome6/.config; mkdir -p $HOME
setsid nohup /tmp/new-deck-app > /tmp/app.log 2>&1 < /dev/null & sleep 6
S=0; K() { S=$((S+1)); import -window root $OUT/$STEP-$(printf %02d $S)-$1.png; }
k() { for x in "$@"; do xdotool key --clearmodifiers $x; sleep .25; done; sleep .5; }
xdotool windowactivate $(xdotool search --name '^KreZ Control$' | head -1); sleep .5
K start; k Return; K uses; k Tab; K u1; k space; k Tab Tab; K u3; k space; K picked; k Tab Tab Tab Tab Tab Tab; K next; k Return; K apps; k Tab Tab Tab Tab Tab Tab; K appsn; for i in 1 2 3 4; do k Return; K r$i; done; k ctrl+k; K palette
