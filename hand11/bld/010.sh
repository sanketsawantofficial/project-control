# limit=280
export HOME=/tmp/kbhome2; rm -rf $HOME; mkdir -p $HOME
setsid nohup /tmp/new-deck-app > /tmp/app.log 2>&1 < /dev/null & sleep 5
S=0; K() { S=$((S+1)); import -window root $OUT/$STEP-$(printf %02d $S)-$1.png; }
k() { for x in "$@"; do xdotool key --clearmodifiers $x; sleep .2; done; sleep .5; }
xdotool windowactivate $(xdotool search --name '^KreZ Control$' | head -1); sleep .5
k Tab Tab Tab Return; k Tab; K uses; k space; K ticked; k Tab space; K second; k Tab Tab Tab Tab Tab; K before; k Tab Tab; K next; k Return; K apps; k Tab Tab Tab Tab Tab; K apps2
