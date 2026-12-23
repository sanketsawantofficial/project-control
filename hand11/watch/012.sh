# limit=1200
Get; cd $N/phone; ls; java -version 2>&1 | head -1; (time ./gradlew --no-daemon -q :androidApp:assembleRelease) 2>&1 | tail -15; f=$(ls androidApp/build/outputs/apk/release/*.apk | head -1); ls -la $f; cp $f $OUT/phone-new.apk; cp $f /tmp/new/phone-new.apk
