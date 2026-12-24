# limit=1500
Get; cd $W; python3 -I - <<'P'
import os
p=os.environ.get('W','.')+'/pc/app/examples/shots.rs' if os.environ.get('W') else 'pc/app/examples/shots.rs'
s=open(p).read()
a='''        ui::draw_whole();
        ui::show(&self.window, view);
'''
assert s.count(a)==1
s=s.replace(a,'''        ui::draw_whole();
        let mut view = view.clone();
        if let Ok(size) = std::env::var("DECK_TEXT") {
            std::sync::Arc::make_mut(&mut view.settings).text_size = size.parse().unwrap();
        }
        let view = &view;
        ui::show(&self.window, view);
''')
open(p,'w').write(s)
P
cd pc; (time xvfb-run -a cargo build --locked -p deck-app --example shots) 2>&1 | grep -E "^error|real" -A6 | head -30
for t in 135 150; do mkdir -p /tmp/t$t; DECK_TEXT=$t xvfb-run -a ./target/debug/examples/shots /tmp/t$t > /tmp/t$t.txt 2>&1 & done; wait; tail -2 /tmp/t135.txt /tmp/t150.txt
python3 -c "import PIL" 2>/dev/null || pip install -q pillow
for t in 135 150; do mkdir -p /tmp/j$t; for f in /tmp/t$t/*.png; do echo $f; done | xargs -P4 -I{} sh -c 'convert {} -quality 72 /tmp/j'$t'/$(basename {} .png).jpg'; tar cf $OUT/text$t.tar -C /tmp/j$t .; done; ls -la $OUT/text*.tar
cd $W; git checkout -q pc/app/examples/shots.rs
