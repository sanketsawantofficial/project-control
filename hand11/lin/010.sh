# limit=200
T "Got it" 1 2; W | head -20; T "OK" 1 2;  T "Not now" 1 2; T "Next" 1 1; T "Next" 1 1; T "Done" 1 2; T 'Allow$' 1 2; P deck; W | head -40; KS pc
ss -Htn state established "sport = :8780"; ss -Htn state established "dport = :4455"; tail -5 /tmp/app.log; ls -la ~/.config/*rez* ~/.local/share/*rez* 2>/dev/null | head -20
