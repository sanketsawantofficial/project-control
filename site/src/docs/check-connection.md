# When something doesn't work

In the laptop app, open **Check connection**. It tests each link from your phone to OBS, in order. The first red line is what to fix.

| Line | If it's red |
| --- | --- |
| Your real OBS | You started **try without OBS** (practice mode). Press **Quit** at the foot of the sidebar and start the normal app |
| Remote control in OBS | In OBS: **Tools › WebSocket Server Settings**, tick **Enable WebSocket server** |
| Password | Close and reopen OBS |
| OBS answers | Open OBS; it's found within a few seconds |
| Home network | Connect the laptop to your Wi-Fi |
| Wi-Fi type | Windows: **Settings › Network & internet › Wi-Fi**, your network, choose **Private** |

**Copy details** copies a short report, without any password, to paste when asking for help.

## Other fixes

- **The phone can't connect:** same Wi-Fi, not mobile data. Guest or hotel Wi-Fi often keeps devices apart.
- **Windows Firewall was cancelled:** start the app again and press **Allow**.
- **Nothing happens in OBS, but keys light up:** you're in practice mode (yellow banner).
