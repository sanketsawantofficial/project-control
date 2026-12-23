# limit=240
# The Apps page: with nothing open, then with Edge open on two tabs
Front; Zz .3; $null=Tap "Apps" 1; Zz .8; WinShot apps
"Next tab","Call mute","Code run","Clip game","Random sound","Stop sounds" | % { Try-Key $_ }
'<title>Page one</title>one' | Set-Content C:\t\one.html; '<title>Page two</title>two <script>addEventListener("keydown",e=>{document.title="key "+e.key})</script>' | Set-Content C:\t\two.html
Start-Process msedge -ArgumentList "--no-first-run","--no-default-browser-check","file:///C:/t/one.html","file:///C:/t/two.html"; Zz 8; Shot edge; Front; Zz .5
Try-Key "Next tab" 2; "front: $(FrontName)"; Front; Try-Key "Next tab" 2; "front: $(FrontName)"; Front; Try-Key "Reload" 2; "front: $(FrontName)"; Front; Try-Key "YT play" 2; "front: $(FrontName)"
Front; Try-Key "Browser back" 2; "front: $(FrontName)"; Shot end; Front; $null=Tap "PC" 1; Zz .6; Try-Key "Edge at 20"
