# limit=290
Take walk-results/web phone-new.apk /tmp/phone-new.apk; adb install -r /tmp/phone-new.apk 2>&1 | tail -1
adb shell pm list packages | grep -iE "talkback|marvin|tts"
TB=com.google.android.marvin.talkback
adb shell am start -n $TB/com.android.talkback.TalkBackPreferencesActivity 2>&1 | tail -1; sleep 2; P tbprefs; W | head -40
