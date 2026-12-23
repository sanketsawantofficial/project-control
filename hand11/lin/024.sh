# limit=290
# Beta-free: the newest phone app; widgets and tiles with the app closed
cat /tmp/soak.txt | tail -5
for t in PanicTile ClipTile MuteTile FocusTile SignTile MarkTile NextSongTile; do adb shell cmd statusbar add-tile $PKG/dev.projectcontrol.deck.$t; done
adb shell input keyevent HOME; sleep 2; echo "link after home: $(up && echo up || echo closed)"
adb shell cmd statusbar expand-settings; sleep 2; P tiles; W | grep -iE "panic|clip|mute|focus|sign|mark|song|krez" | head -20
adb shell cmd statusbar collapse; sleep 1
