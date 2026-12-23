# limit=1500
echo $PKG; ls /tmp/b10 /tmp/b9; ls -l /dev/kvm; nproc; free -g | head -2
sudo apt-get update -qq; sudo apt-get install -y -qq obs-studio xvfb xdotool openbox imagemagick ffmpeg x11-utils at-spi2-core bridge-utils dnsmasq-base libxkbcommon-x11-0 >/dev/null 2>&1; obs --version
yes | sdkmanager "system-images;android-34;google_apis;x86_64" "emulator" "platform-tools" >/dev/null 2>&1; emulator -version | head -1
avdmanager list device -c | tr '\n' ' '
(cd ~/work/project-control/project-control/pc && cargo build --release --locked -p deck-app 2>&1 | tail -3)
ls -l ~/work/project-control/project-control/pc/target/release/deck-app
