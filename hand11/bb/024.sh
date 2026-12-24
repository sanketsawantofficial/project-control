# limit=1500
Get feature/after-beta11; cd $W/pc
python3 - <<'P'
p='app/tests/walk.rs'; s=open(p).read()
dump='''    eprintln!("DUMP {:?} scenes {:?}", engine.settings().profiles.iter().map(|d| (d.name.clone(), d.pages.iter().map(|p| (p.name.clone(), p.keys.len())).collect::<Vec<_>>())).collect::<Vec<_>>(), engine.snapshot().names.scenes);
    eprintln!("page {} keys {}", window.get_deck().page, window.get_deck().keys.row_count());
'''
a='''    // Six keys, enough for a row that runs under the panel
'''
assert s.count(a)==1
s=s.replace(a,dump+a)
b='''    press(&window, "New page");
'''
assert s.count(b)==1
s=s.replace(b,dump+b+dump)
open(p,'w').write(s)
P
for i in 1 2; do cargo test --locked -p deck-app --test walk -- --nocapture > /tmp/w$i.txt 2>&1; grep -E "DUMP|^page|panicked|nothing on|^test " /tmp/w$i.txt; done
git checkout -q -- app/tests; cd ..
