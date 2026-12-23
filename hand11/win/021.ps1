# limit=290
$w=App; Wins $w.Id | % { "$($_.Current.Name) $($_.Current.NativeWindowHandle) $($_.Current.BoundingRectangle)" }; "main $($w.MainWindowHandle)"
Start-Process C:\second\pc\target\release\deck-app.exe -WorkingDirectory C:\second\pc\target\release; Zz 4; "after opening it again:"; FrontName; Wins (App).Id | % { "$($_.Current.Name) $($_.Current.NativeWindowHandle) $($_.Current.BoundingRectangle)" }; Get-Process deck-app | % { $_.Id }; Shot again
