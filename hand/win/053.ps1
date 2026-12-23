Get-Process deck-app,msedge,chrome -EA SilentlyContinue | ft Name,Id,StartTime,MainWindowTitle; if(App){Words | Select -First 20}
gci $DATA -Recurse -File | sort LastWriteTime | select -Last 12 | % { "$($_.LastWriteTime) $($_.Length) $($_.FullName)" }
Get-WinEvent -FilterHashtable @{LogName='Application';StartTime=(Get-Date).AddMinutes(-12)} -EA SilentlyContinue | select -First 5 | % { "$($_.TimeCreated) $($_.ProviderName) $($_.Message.Substring(0,[math]::Min(500,$_.Message.Length)))" }
