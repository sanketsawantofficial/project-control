# limit=300
function N { @(Words | sls "Options for the deck").Count }
Front; Tap "Done" 1 Button; Zz .5; WinShot a; "decks $(N)"; $e=Find "Everyday" 1 Button; $r=$e.Current.BoundingRectangle; "card $($r.X) $($r.Y) $($r.Width)x$($r.Height)"; Click ([int]($r.X+100)) ([int]($r.Y+60)); Zz 1.5; WinShot b; "after 1 click low-left: decks $(N)"
if(!(Find "New deck" 1 Button)){Keys "{ESC}"}; Tap "New deck" 1 Button; Zz .8;  $e=Find "Everyday" 1 Button; if($e){$r=$e.Current.BoundingRectangle; Click ([int]($r.X+$r.Width/2)) ([int]($r.Y+$r.Height/2)); Zz 1.5; WinShot c; "after 1 click centre: decks $(N)"; Click ([int]($r.X+$r.Width/2)) ([int]($r.Y+$r.Height/2)); Zz 1.5; WinShot d; "after 2nd click centre: decks $(N)"}
