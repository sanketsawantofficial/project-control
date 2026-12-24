# limit=1500
Get feature/after-beta11; cd $W/pc; python3 - <<'P'
p='app/src/ui/settings.rs'; s=open(p).read()
a="    if let Err(problem) = engine.try_change(change) {\n"
assert s.count(a)==1
s=s.replace(a,"    let mut settings = LATEST.with(|latest| (*latest.borrow().settings).clone());\n    let saved = change(&mut settings).and_then(|()| engine.save_settings(settings));\n    if let Err(problem) = saved {\n")
open(p,'w').write(s)
P
cargo test --locked -p deck-app --test walk > /tmp/t.txt 2>&1; echo "as develop has it"; grep -E "panicked at|^test result|^error" -A3 /tmp/t.txt | head -12; git checkout -q -- app
