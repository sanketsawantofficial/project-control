# limit=60
Shot now 0 0 0 0; Get-Process deck-app | % { "$($_.Responding) $($_.MainWindowTitle)" }; Wins (App).Id | % { $r=$_.Current.BoundingRectangle; "$($_.Current.Name) | $($_.Current.ClassName) $($r.X) $($r.Y) $($r.Width) $($r.Height)" }; Click 400 236; Zz 1; Shot click
