# Stats

**Stats** in the PC app's side menu answers one question: is the stream healthy, and if not, why? Every figure is what OBS says, read every 2 seconds while the page is open or while you're live. Nothing is guessed.

Its tabs are **Streaming**, **Editing**, **Meetings** and **This PC**. It opens on what you're doing now: Streaming while you're live, Editing when an editing app such as DaVinci Resolve is open, Meetings when a call app such as Teams or Zoom is open, and Streaming otherwise. A tab you pick stays until you leave the page.

## The figures

- **Frames per second**: how many frames OBS draws now, of the number set in OBS's Video settings.
- **Bitrate**: how fast the stream is sent, and what it usually is this stream. It shows while you're live.
- **Dropped frames**: frames lost on the way to the streaming site, usually because the network is busy.
- **Missed by OBS**: frames OBS couldn't draw in time, because the PC or the graphics card is too busy.
- **Skipped by encoder**: frames the encoder couldn't keep up with.

A green dot means the figure is fine; an amber one means it needs a look.

## The chart

**Bitrate, last 30 minutes** draws the sending speed through the stream, with a dashed line at its usual speed. When the speed fell under half the usual, the line under the chart says when and for how long. The chart starts again with each stream.

## OBS on this PC

What OBS itself uses: its share of the processor, its memory, and the free space where it records.

## Editing, Meetings and This PC

These tabs show the whole PC as Windows reports it, every 2 seconds while Stats is open: the **processor**, the **graphics card**, **memory** and **free space** on the Windows drive, with the processor and graphics card over the last 10 minutes. Only program names are read, to know which editing or call app is open; never a window's title or anything on the screen.

- **Editing** says which editing app is open. **Playback**, **Export** and the **Render queue** say "Not shared by" the editor: today's editors don't share them, so nothing is guessed. Free space under 20 GB turns amber.
- **Meetings** says which call app is open, and whether Windows has your **mic** muted. A call in a web browser can't be told apart from browsing, and who's speaking or the call's quality aren't shared by the call app.
- **This PC** has the four figures, and what OBS uses.

Each tab has one thing to try, from its figures, and its own **Copy a report**.

## A tip, and a report

One tip says the first thing the figures show, such as "The encoder is close to its limit". **Copy a report** puts every figure on the clipboard, to paste wherever you ask for help.

When OBS is closed, its figures show a dash until it opens again.

## On your phone

The phone has **Stats** too, among its tools on the row of tabs (or in the dock, if you put it there in the phone's Look): frames per second, the bitrate, dropped frames and frames missed by OBS, big enough to read at arm's length, with the bitrate since you opened it. The phone asks the PC for them every 2 seconds, only while Stats is open. If the phone loses the PC, the figures grey out and say how long ago they were last seen.

**Show on phones** on the PC's Stats page puts the phone's Stats on every deck, or takes it off them all; in **Edit deck** its tab can also be moved or hidden on one deck.
