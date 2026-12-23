# limit=1500
sudo apt-get update -qq; sudo apt-get install -y -qq libfontconfig1-dev libasound2-dev libxkbcommon-dev libdbus-1-dev libudev-dev libxkbcommon-x11-0 > /dev/null 2>&1; [ -e /swap20 ] || { sudo fallocate -l 16G /swap20 && sudo chmod 600 /swap20 && sudo mkswap /swap20 > /dev/null && sudo swapon /swap20; }
Get; cd $N/pc; (time cargo clippy --locked -p deck-app --all-targets -- -D warnings) 2>&1 | grep -v "^ *Compiling\|^ *Checking" | grep -v "deck-app@" | head -80
