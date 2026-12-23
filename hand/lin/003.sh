# limit=1500
sudo apt-get install -y -qq libfontconfig1-dev libasound2-dev libxkbcommon-dev libdbus-1-dev libudev-dev >/dev/null 2>&1
cd ~/work/project-control/project-control/pc && cargo build --release --locked -p deck-app 2>&1 | tail -3
ls -l target/release/deck-app
