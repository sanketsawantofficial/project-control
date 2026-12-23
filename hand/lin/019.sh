# limit=300
QR 948 231 230; T "Get started"; T "Continue" 1 2; T "Scan the QR code" 1 8; KS paired; P phone; W | head -5
T "Got it" 1 .7; T "Skip" 1 1; T "Not now" 1 1; T 'Allow$' 1 1; T "Controls" 1 1.5; P controls
T "Pause recording" 1 1.5; P pausenorec; T "Recording on" 1 3; P rec; T "Pause recording" 1 1; P pause; sleep 1.5; Obs GetRecordStatus '{}'; W | sed -n 1,8p; KS pcpause; T "Studio Mode" 1 1.5; P studio; T "Studio Mode" 1 1; T "Recording on" 1 2; P stopped
