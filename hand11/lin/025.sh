# limit=290
pkill -f soak.sh; Take walk-results/web phone-new.apk /tmp/phone-new.apk; adb install -r /tmp/phone-new.apk | tail -1; go 4; up && echo UP; P now
adb shell input keyevent HOME; sleep 2; echo "link after home: $(up && echo up || echo closed)"
adb shell cmd statusbar expand-settings; sleep 4; P tiles; W | head -40
for t in MuteTile NextSongTile ClipTile; do echo "== $t"; adb shell cmd statusbar click-tile $PKG/dev.projectcontrol.deck.$t; till up 9; sleep 1; P $t; done
sleep 31; echo "half a minute later: $(up && echo up || echo closed)"
echo "== Panic"; adb shell cmd statusbar click-tile $PKG/dev.projectcontrol.deck.PanicTile; sleep 5; P panic; W | head -20
