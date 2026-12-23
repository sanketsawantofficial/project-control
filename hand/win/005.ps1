# limit=230
# long name, Delete key
Front; if(Find "Done" 1 Button){$null=Tap "Done" 1 Button}; Zz .5; Tap "Deck" 1 TabItem; Zz .7; Tap "Edit deck"; Zz 1; WinShot edit; Tap "Just chatting" 1 Button; Zz .8; WinShot picked; Words | Select -Last 22
$e=(All (App).Id | ? { $_.Current.ControlType.ProgrammaticName -like "*Edit" -and !$_.Current.IsOffscreen } | % { "$($_.Current.Name) $($_.Current.BoundingRectangle)" }); $e
