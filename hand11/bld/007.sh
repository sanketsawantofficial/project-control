# limit=280
pgrep Xvfb || { setsid nohup Xvfb :7 -screen 0 1280x800x24 > /dev/null 2>&1 < /dev/null & sleep 2; }
DISPLAY=:7 setsid nohup openbox > /dev/null 2>&1 < /dev/null & sleep 1
export HOME=/tmp/kbhome; rm -rf /tmp/kbhome; mkdir -p $HOME
setsid nohup /tmp/new-deck-app > /tmp/app.log 2>&1 < /dev/null & sleep 5
S=0; K() { S=$((S+1)); import -window root $OUT/$STEP-$(printf %02d $S)-$1.png; }
k() { for x in "$@"; do xdotool key --clearmodifiers $x; sleep .25; done; sleep .5; }
WID=$(xdotool search --name '^KreZ Control$' | head -1); xdotool windowactivate $WID; sleep .5; K start
k Tab; K tab1; k Tab; K tab2; k Tab; K tab3; k Tab Return; K after4
tail -3 /tmp/app.log
