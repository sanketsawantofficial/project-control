# Stage 1: three tests on your laptop

These three small tests prove the risky parts on your real laptop and phone before we build the app. Together they take about an hour, plus 20 minutes for the noise test. You don't need to understand the code: run each command, follow what it says, and paste the RESULTS block it prints back to Claude.

Nothing here leaves your laptop. The tests talk to OBS on this computer and to your phone on your Wi-Fi, and to nothing else.

## Before you start (once)

1. Install Python 3.13. Open the Microsoft Store, search for **Python 3.13** and click Get. Use 3.13 or 3.14, not a newer one: one package we need isn't ready for newer versions yet.
2. Get the code. On the project's GitHub page, click the green **Code** button, then **Download ZIP**. Right-click the ZIP and choose **Extract All**.
3. Open a terminal in that folder. Open the extracted folder in File Explorer, click the address bar, type `cmd` and press Enter.
4. Install what the tests need:

```bash
python -m pip install -r requirements.txt
```

5. Open OBS. In the **Tools** menu choose **WebSocket Server Settings**, tick **Enable WebSocket server** and click OK. You don't need to copy the password.
6. Check that OBS has at least two scenes, and that your microphone shows in OBS's Audio Mixer.
7. Fill in "Your setup" at the top of [RESULTS.md](RESULTS.md), or just tell Claude the answers.

If `python` isn't recognised, close the terminal and open it again. If you installed Python from python.org instead of the Store, use `py` instead of `python` in every command.

## Test 1: the link to OBS (5 minutes)

```bash
python -m spikes.obs_link
```

It finds OBS, reads the password by itself and lists your scenes. Type a scene's number to switch to it. Check two things: the list matches OBS, and OBS really switches.

## Test 2: tap speed (20 minutes)

Put the phone on the same Wi-Fi as the laptop. Then:

```bash
python -m spikes.tap_speed
```

1. It asks which run this is. Type `1` the first time: only OBS open, laptop idle.
2. If Windows asks about the firewall, click **Allow**. Write down that it asked.
3. A page with a QR code opens on the laptop. Scan it with the phone's camera and open the link. If the camera can't read it, type the address and the 6-digit code shown on that page into the phone's browser.
4. On the phone, tap two keys in turn, back and forth, until it says the test is finished (50 taps).
5. Copy the RESULTS block.

Now do it again under load: start a game and start a recording in OBS, run the same command, and type `2` when it asks which run this is. This second run is the one that matters.

**Keep-screen-on experiment.** Set the phone's screen timeout to 30 seconds. On the test page tap **Try way A**, then don't touch the phone for a minute. Did the screen stay on? Tap **Try way A** again to stop it, and repeat with **Try way B**. Tell Claude which ways worked.

## Test 3: Mic Guard (15 minutes, then 20 minutes of noise)

Don't do this while streaming: the test mutes your mic in OBS for a few minutes and puts it back at the end.

```bash
python -m spikes.mic_guard
```

1. Stay quiet when it says QUIET, and talk in your normal streaming voice when it says TALK.
2. It runs 20 tries and says for each one whether it caught you talking while muted.
3. Copy the RESULTS block.

Then the noise test. Don't talk at all; type, click and let the fan run for 20 minutes, as you would on a stream:

```bash
python -m spikes.mic_guard --noise 20
```

Copy that RESULTS block too.

## If something goes wrong

| What you see | What to do |
| --- | --- |
| "I couldn't find OBS's settings" | Open OBS once and run the test again. For a portable OBS, add `--obs-settings` and the path to its `config.json` |
| "Remote control is switched off in OBS" | Do step 5 above |
| "OBS isn't answering" | Open OBS, then run the test again |
| The phone can't open the page | Same Wi-Fi? Did you click Allow on the firewall question? Is the Wi-Fi set to Private in Windows? Guest Wi-Fi often keeps devices apart |
| The camera can't read the QR code | Type the address and the 6-digit code instead |
| It picked the wrong microphone | Add `--input` and the mic's name as OBS shows it, in quotes |
| Anything else | Copy what the terminal shows and paste it to Claude |

Want to see a test without touching OBS? Add `--fake-obs` to any command: it uses a pretend OBS built into the project.

## What to send back

The three RESULTS blocks (four with the noise test), which keep-screen-on ways worked, whether the firewall asked, and anything that surprised you. A copy of each block is also saved in `spikes/out`.
