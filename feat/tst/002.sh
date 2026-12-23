# limit=1700
Get; cd $W/pc; cargo check --locked -p deck-core -p deck-obs -p deck-system --tests --message-format short 2>&1 | grep -E "^error|error\[|warning: unused|^warning|Finished|could not" | head -60
rustup target add x86_64-pc-windows-msvc >/dev/null 2>&1; cargo check --locked -p deck-system --target x86_64-pc-windows-msvc --message-format short 2>&1 | tail -15
