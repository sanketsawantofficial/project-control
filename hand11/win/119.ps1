# limit=40
Wins (App).Id | ? { $_.Current.Name -eq "Save As" } | % { [U]::SetForegroundWindow([IntPtr]$_.Current.NativeWindowHandle)|Out-Null }; Zz .3; Keys "{ESC}"; Zz 1; "open windows:"; Wins (App).Id | % { $_.Current.Name }
