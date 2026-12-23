# limit=280
# CPU and memory of the release build: hidden, on Home, and with Stats open; 30 s each
$n=[Environment]::ProcessorCount
function Use([string]$what){ $p=App; $a=$p.TotalProcessorTime.TotalMilliseconds; Zz 30; $p.Refresh(); $b=$p.TotalProcessorTime.TotalMilliseconds; "{0}: {1:N2}% of one core, {2:N2}% of the PC ({3} cores), {4} MB working set, {5} MB private" -f $what,(($b-$a)/300),(($b-$a)/300/$n),$n,[int]($p.WorkingSet64/1MB),[int]($p.PrivateMemorySize64/1MB) }
Front; Keys "^1"; Zz 1; Shot home; Use "Home open"; Keys "^4"; Zz 1; Shot stats; Use "Stats open"; [U]::ShowWindow((App).MainWindowHandle,6)|Out-Null; Use "Minimised"; Front
