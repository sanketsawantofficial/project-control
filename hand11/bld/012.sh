# limit=280
ps aux | grep -i deck-app | grep -v grep | head; pkill -9 -f new-deck-app; sleep 1; ps aux | grep -i deck-app | grep -v grep | head -3
export HOME=/tmp/kbhome4; rm -rf $HOME; mkdir -p $HOME
setsid nohup /tmp/new-deck-app > /tmp/app.log 2>&1 < /dev/null & sleep 5
S=0; K() { S=$((S+1)); import -window root $OUT/$STEP-$(printf %02d $S)-$1.png; }
k() { for x in "$@"; do xdotool key --clearmodifiers $x; sleep .2; done; sleep .4; }
xdotool windowactivate $(xdotool search --name '^KreZ Control$' | head -1); sleep .5
for i in 1 2 3; do k Tab; K w$i; done; k Return; K two
for i in 1 2 3 4 5 6 7 8 9 10 11; do k Tab; K u$i; done
