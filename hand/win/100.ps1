# limit=300
Front; Tap "Use a web browser instead" 1 Button; Zz 1.2; WinShot browser; Words | select -last 16; $u=(Words | sls "https?://[^\s\]]+").Matches.Value | select -first 1; "url host only: $(if($u){([uri]$u).Host}else{'none'})"; Set-Content C:\t\url.txt "$u"
