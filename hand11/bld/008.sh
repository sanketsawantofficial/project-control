# limit=280
S=0; K() { S=$((S+1)); import -window root $OUT/$STEP-$(printf %02d $S)-$1.png; }
k() { for x in "$@"; do xdotool key --clearmodifiers $x; sleep .2; done; sleep .5; }
k shift+Tab Return; K uses; k Tab Tab Tab; K a; k space; K b; k Tab space; K c
k Tab Tab Tab Tab Tab; K d; k Return; K e
k Tab Tab Tab; K f
