# limit=200
cd ~/work/project-control/project-control/pc && cargo build --release --locked -p deck-app 2>&1 | grep -E "error|pkg-config|\.pc|not found" | head; grep -n "apt-get" -r ../.github ../scripts | head
