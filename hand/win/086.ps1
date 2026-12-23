# limit=300
function N { @(Words | sls "Options for the deck").Count }
Front; Tap "New deck" 1 Button; Zz .8; $e=Find "Music" 1 Button; if(!$e){$e=Find "Blank" 1 Button}; $r=$e.Current.BoundingRectangle; $x=[int]($r.X+$r.Width/2);$y=[int]($r.Y+$r.Height/2); 1..8|%{Hover ($x-80+10*$_) ($y-30+4*$_); Zz .05}; Hover $x $y; Zz 1; "before $(N)"; Click $x $y; Zz 1.5; "slow human click: $(N)"; WinShot a; if(Find "Start empty"){Click $x $y; Zz 1.5; "2nd: $(N)"; WinShot b}
