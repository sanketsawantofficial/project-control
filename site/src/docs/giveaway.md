# Giveaways from chat

Run a giveaway on stream: viewers type a keyword in chat to enter, and {{APP_NAME}} draws a winner at random. No account, no bot in your chat, and the names stay on your PC.

## Before you start

- Add your channel in **Streaming › Chat**. Entries come from the chat your phone reads, so keep {{APP_NAME}} open on your phone while the giveaway runs.
- If **Giveaway** isn't under **Streaming** in the sidebar, turn it on in **Settings › Modules**. It sits inside **Chat**, so Chat has to be on too.

## Run a giveaway

1. Open **Streaming › Giveaway** in the sidebar.
2. Pick the **Keyword** (**!join** to start with), a **Time limit** (none, or 1 to 10 minutes) and which sites take entries.
3. **Tell chat:** press **Copy** and say or paste it in your chat. The app reads chat only and never writes in it. On Twitch the words say the giveaway isn't sponsored by Twitch.
4. Press **Start giveaway**. Anyone who types the keyword as the first word of a message is in, once, in any case: **!JOIN** counts.
5. Press **Spin the wheel**. The winner shows with their site, and what they say in chat after the draw shows under their name, so you can see they're there.
6. **Spin again** picks someone else: no one is drawn twice. Press **End** when you're done.

## Who wins

Pick it under **Wheel › Who wins**:

- **First name picked:** the first name the wheel lands on wins.
- **Last one left:** each spin knocks the name it lands on out, and the last one left wins. The first spin closes entries. Press **Spin: knock one out** for each spin, or **Spin to the end** to keep spinning until someone wins (**Stop** halts it after the spin under way).

Either way the pick is even and comes from your computer's own random numbers. The wheel shows up to 24 names; with more, it shows the name it lands on among others, and the pick is still over everyone.

## Show the wheel on stream

1. In **Streaming › Giveaway › Wheel**, press **Copy address**.
2. In OBS Studio, add a source: **Sources › + › Browser**. Paste the address, and set the size to 1920 by 1080.
3. For the tick sound, turn on **Control audio via OBS** in that source. **Tick sound** in the app turns it off.

The page is see-through: only the wheel shows, with the keyword and how many have entered while entries are open. It shows while a giveaway is on and for 5 minutes after, so the source can stay in your scene. **Preview** opens it in your browser. Keep the address to yourself: it carries a key to your wheel.

A deck key can do the same: **Start giveaway**, **Draw winner** (it spins the wheel) and **End giveaway**.

## Who can't win

- **Never pick** lists names that can't enter or win. Your own channels and common chat bots (Nightbot, StreamElements, Streamlabs, Moobot, Fossabot) are on it to start with. Add or remove names there.
- **Who entered** lists everyone in, newest first. **Find a name** searches it, and **Remove** takes someone out.

## On your phone

While a giveaway is open, the phone's **Chat** tab shows how many have entered and who won. **Hold Draw** to spin the wheel from the phone; a tap only says to hold, so a draw never happens by mistake. The phone never gets the list of names.

## Good to know

- The draw is even: everyone in has the same chance, from your computer's own random numbers.
- The last 20 giveaways are kept on your PC under **Past giveaways**. One that was open when the app closed opens again.
- Turning **Chat** or **Giveaway** off ends a giveaway that's open.
- Prizes and rules are yours. Twitch, YouTube and Kick each have their own rules for giveaways: read them before you run one.
