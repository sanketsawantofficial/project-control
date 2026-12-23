# Connect your phone

Your phone is the deck. Install the [Android app](android-app.html) on it; the phone and PC must be on the same Wi-Fi.

The first time it opens, **Get started** asks which hand holds the phone (Panic and the mic go where your thumb rests), the key size, whether to buzz when a tap works, and whether to keep the screen on while live. **Skip** leaves right hand and medium keys. All of it is in the phone's Settings later.

## With the QR code

1. In the PC app, open **Phones** and press **Add a phone**. A QR code shows.
2. On the phone, open the app and tap **Scan the QR code**. Point it at the code. If you said no to the camera, the phone says how to allow it, and **Pair without the camera** works too.
3. Your deck appears.

![Phones, with the QR code](../img/pc/phones-pair.jpg)

Don't show the QR code on stream: anyone who scans it in the next 5 minutes can pair.

## No camera, or it can't read the code?

1. On the PC, open **Phones** and press **Add a phone**.
2. On the phone, tap **Pair without the camera**. It looks for your PC on the Wi-Fi; if it finds more than one, pick yours.
3. Both screens show the same six digits. Check they match, then press **Yes, pair it** on the PC. If they differ, press **No**: someone else may be asking.

If the phone says **No PC found**, check the PC is on with the app open and both are on the same Wi-Fi. Some routers hide devices from each other: then use the QR code.

## With a web browser (tablet, iPhone, second computer)

No app needed: any device with a browser on the same Wi-Fi can be the deck.

1. On the PC, open **Phones**, press **Add a phone**, then **Use a web browser**.
2. On the other device, scan that QR code with its camera, or press **Copy address** on the PC and open the address in the device's browser.

![Phones, pairing a web browser](../img/pc/phones-pair-browser.jpg)

3. The browser warns that it doesn't know the PC's certificate. That is expected: the certificate is the PC's own. Choose **Advanced**, then continue. Do this only on your own Wi-Fi.
4. Your deck appears. Next time, open the same page again (or keep it on the home screen) and it signs in by itself.

On an iPhone or iPad, four steps keep it on the home screen, with no App Store:

1. Scan the code with the camera and open it in Safari.
2. Tap **Share** (the square with an arrow).
3. Tap **Add to Home Screen**, then **Add**.
4. Open it from the home screen and press a key.

The deck shows these steps once, after it pairs, with **Got it**. From the home screen it opens full screen and signs in by itself. Safari can't buzz, so a key flashes when you press it.

The address works once, for 5 minutes. The browser shows under **Phones** as **Browser on iPad** (or iPhone, Windows PC and so on), and **Remove** takes it away like a phone. Keys, pages, folders, pictures, hold and push to talk, long press, double tap, profiles and **Panic** all work; Chat, Tally light and the other phone jobs need the Android app.

Above the keys, **Mic** mutes and unmutes your mic, and after Panic **Undo** puts everything back.

**Settings** at the top of the browser deck keeps its choices in that browser only: **Look** (Same as the PC, Light or Dark), **Feel** (key size, and whether a key flashes on tap, as Safari can't buzz), **Battery and speed** (Reduce motion, and Keep the screen on where the browser allows it) and **This iPhone** (its name on the PC, and **Forget this PC**, which signs the browser out until you scan the QR code again).

## Phone can't find the PC?

The PC's pairing panel helps: if Windows calls your Wi-Fi a public network, which hides the PC from phones, a yellow note says so. Press **Phone can't find this PC?** for the four causes, in order:

1. Both on the same Wi-Fi: your main one, not a guest Wi-Fi.
2. Windows asked to allow the app? Choose **Allow**. Missed it: Windows Security › Firewall & network protection › Allow an app through firewall › tick the app for **Private**.
3. The Wi-Fi set to **Private**: Windows Settings › Network & internet › Wi-Fi › your Wi-Fi's name › Private network.
4. Still nothing: some routers keep devices apart. Restart the router, or ask it to let devices see each other.

## Not ready yet?

Tap **Skip for now** to see an example deck first. Its keys do nothing and say so. **Pair with your PC** takes you back.

## Phone names

Each phone shows on the PC under its own name. The Android app uses the name you gave the phone (Settings › About phone, like **Riya's phone**); otherwise the phone says its model (**ASUS_X00TD**). Two phones never share a name: a second one with the same name gets **2** after it.

To pick your own name, press **Rename** next to the phone under **Phones**, or on the phone itself in **Look › This phone's name on the PC**. A name you chose stays, and the phone shows it too.

## Give a phone a job

With two phones, one can do something other than keys. Under **Phones**, a phone's **⋯ › Phone settings** shows **Opens on**, which picks what it shows: **Deck** (its keys), **Chat** (once a Twitch, YouTube or Kick name is in Settings), **Tally light** (pick the scene; the screen lights red while it's on air) or **Desk sign** (In a meeting, Focus, Free, Back soon; a **Set the desk sign** key or the focus timer can change it, see [Work](work.html)). The phone switches as soon as it's connected, or when it next connects if it was off, and its keys stay one tap away. Removing a phone removes its job too.

Two more jobs: **Clock** (the stream's time live from OBS, big, with the time left in the show plan's part under it) and **Helper** (Mic Guard's warning and your mic, as OBS says, with Panic one tap away; only warnings and Panic, so nothing else can be pressed by mistake; for a phone held by someone helping you). A third, **Talk timer**, is for presenting: pick how long your talk is, then **Start slideshow** (it starts PowerPoint's or Google Slides' show on the PC and the timer together) or **Start timer** without slides. A ring shows the time left, then the time over; under it, how many slides a minute you're going. **Previous**, **Next** and **Black screen** work the slides on the PC, and the phone buzzes at 5 minutes left and at the end. On a Clock, Helper or Talk timer phone, **Deck** goes back to the keys.

## Which phone is which

**Identify** (under **Phones**, in a connected phone's **⋯**) shows "The PC is pointing at" and that phone's name in big letters on its screen for 3 seconds, and buzzes it.

## How each phone is doing

While a phone is connected, **Phones** shows how it's doing, as the phone says it: its Android and app version, **Wi-Fi** or **Cable**, its **battery** (a warning under 20% when it isn't charging: plug it in before you go live) and how fast it **answers** the PC right now. Home's phone list says the same in one line. Nothing is guessed: a phone that hasn't said shows nothing.

**Battery and speed** (in a phone's **⋯ › Phone settings**) sets the phone's own Battery and speed from the PC: **Best look**, **Balanced** or **Saver**. With Balanced, the line under it says whether the phone is saving by itself (a slow phone or animations off).

## Remove a phone

Under **Phones**, press **Remove** next to it. It disconnects at once and needs pairing again to come back. From the phone: **Look › Unpair this phone**.

## Keep the screen on

While the deck is connected, the app keeps the phone's screen on. When the link drops, the phone's own screen timeout comes back. To keep it on only while you're live, or never, see **Look › Keep the screen on** in [Make it yours](make-it-yours.html).
