# limit=300
Front; Tap "Streaming" 2; Zz .6; Tap "Streaming" 1 TabItem; Zz .6; WinShot back; Tap "Edit deck"; Zz .8; WinShot e1; Drag 1172 442 780 442 0.8; Zz .6; WinShot drag1; $e=Find "Starting soon"; if($e){$r=$e.Current.BoundingRectangle; Drag ([int]($r.X+60)) ([int]($r.Y+60)) 700 263 0.8; Zz .8; WinShot dragtab}
Click 1040 442 r; Zz .7; WinShot ctx; Words | Select -Last 24; Keys "{ESC}"
