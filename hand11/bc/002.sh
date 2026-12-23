# limit=1500
export JAVA_HOME=$JAVA_HOME_21_X64; cd $W; python3 - <<'P'
import glob,re
for f in sorted(glob.glob('phone/shared/build/test-results/jvmTest/*.xml'))[:5]:
    s=open(f).read()
    m=re.findall(r'<failure message="(.{0,400})',s,re.S); print(f.split('/')[-1], m[:1]); 
    i=s.find('Caused by'); print(s[i:i+500] if i>0 else '')
P
sudo apt-get install -y -q libfontconfig1 fonts-dejavu-core libgl1 libegl1 | tail -1
(cd pc && cargo build -q --locked -p deck-link --example stand_in_pc)
(time npm run -s phone-shots) 2>&1 | grep -v "^$" | tail -12; git status --short | grep -v "docs/design/pc\|img/pc" > $OUT/phoneshots.txt; tar cf $OUT/phoneshots.tar $(git status --short | awk '$1!="D"{print $2}' | grep -v "docs/design/pc\|img/pc"); ls -la $OUT/phoneshots.tar
