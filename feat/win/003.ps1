# limit=240
# The PC page
Front; Zz .3; $null=Tap "PC" 1; Zz .8; WinShot pc
Try-Key "PC at 40"; Try-Key "PC at 80"; Try-Key "Dice"; Try-Key "Dice"; Try-Key "Who starts"; Try-Key "Message" 2; Shot message
Try-Key "Edge at 20"; Try-Key "Hold Ctrl"; Try-Key "Stop music"
"== shut down by a tap"; Try-Key "Shut down"; Shot down; Try-Key "Shut down"; "leftover: $(shutdown /a 2>&1)"
Get-Process | ? MainWindowTitle | % { "$($_.Name) | $($_.MainWindowTitle)" }
"== other deck"; Try-Key "Other deck" 2; WinShot other; Try-Key "Back to Check" 2; WinShot back
