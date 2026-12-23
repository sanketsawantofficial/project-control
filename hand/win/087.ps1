# limit=300
function Dn { Tap "Done" 1 Button; Zz .4 }
Front; Dn; WinShot now; Tap "Edit deck" 1 Button; Zz .7; Tap "Blank" 1 TabItem; Zz .7; WinShot blank; Tap "Options for the deck Blank"; Zz .6; WinShot dmenu; Words | select -last 16 
