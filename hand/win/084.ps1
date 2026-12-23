# limit=300
Front; if(Find "Close new deck"){ Keys "{ESC}"; Zz .4; if(Find "Close new deck"){Tap "Close new deck"; Zz .4} }; WinShot e; Tap "Options for the deck Blank"; Zz .6; WinShot dmenu; Words | select -last 16; Tap "Delete"; Zz .8; WinShot del; Words | select -last 10
