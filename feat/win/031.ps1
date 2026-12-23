# limit=150
Get-Process narrator,msedge,magnify,SnippingTool -EA 0 | Stop-Process -Force; Keys "{ESC}"; Zz 1; Front; Zz .5; Shot clean; $null=Tap "Apps" 1 TabItem; Zz .8; WinShot apps
"Next tab","Call mute","Code run","Clip game","Random sound","Stop sounds" | % { Try-Key $_ }
Start-Process msedge -ArgumentList "--no-first-run","--no-default-browser-check","file:///C:/t/one.html","file:///C:/t/two.html"; Zz 7
Front; Zz .5; Try-Key "Next tab" 2; "front: $(FrontName)"; Front; Try-Key "Next tab" 2; "front: $(FrontName)"; Front; Try-Key "Reload" 2; "front: $(FrontName)"; Front; Try-Key "YT play" 2; "front: $(FrontName)"; Shot yt
