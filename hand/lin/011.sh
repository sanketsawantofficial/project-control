# limit=300
T "Got it" 1 1; T "BRB" 1 1.5; P pressed; T "Skip" 1 1; T "Next" 1 1; T "Done" 1 1.5; sleep 1; P notif; W | grep -i allow; T 'Allow$' 1 1.5; P aftertour
