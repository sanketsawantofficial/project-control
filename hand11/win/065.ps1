# limit=90
$d="$DATA\pc\deck.json"; function Sz { ([regex]::Match((Get-Content $d -Raw),'"textSize": *\d+').Value) }
Front; $was=(Get-Item $d).LastWriteTime; $len=(Get-Item $d).Length; Tap "A different bar on each page"; Zz 2.5; "saved again: $((Get-Item $d).LastWriteTime -gt $was), size $len to $((Get-Item $d).Length)"; "after the deck saved: $(Sz)"; Shot bar
Tap "Same on every page"; Zz 2; "at the end: $(Sz)"
