# limit=110
$p = App; "cpu before $($p.CPU)"; Front; Keys "^2"; Zz 1; Tap "Edit deck"; Zz 3; $a=(App).CPU; Zz 3; "cpu used in 3 s: $((App).CPU - $a); answers: $((App).Responding)"; Shot edit; Keys "^1"; Zz 1; Shot after; "answers: $((App).Responding)"
