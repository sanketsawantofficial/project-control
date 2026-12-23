$PSStyle.OutputRendering
function L($n){ "== $n"; Tap $n; Zz 1; WinShot $n.Substring(0,4); Words | Select -Skip 18 | sls -NotMatch "Step \d of 6:|^Text \d+,91 " }
Front; L "Pair later: your look"
