# Stats

**Stats** in the PC app's side menu answers one question: is the stream healthy, and if not, why? Every figure is what OBS says, read every 2 seconds while the page is open or while you're live. Nothing is guessed.

## The figures

- **Frames per second**: how many frames OBS draws now, of the number set in OBS's Video settings.
- **Bitrate**: how fast the stream is sent, and what it usually is this stream. It shows while you're live.
- **Dropped frames**: frames lost on the way to the streaming site, usually because the network is busy.
- **Missed by OBS**: frames OBS couldn't draw in time, because the PC or the graphics card is too busy.
- **Skipped by encoder**: frames the encoder couldn't keep up with.

A green dot means the figure is fine; an amber one means it needs a look.

## The chart

**Bitrate, last 30 minutes** draws the sending speed through the stream, with a dashed line at its usual speed. When the speed fell under half the usual, the line under the chart says when and for how long. The chart starts again with each stream.

## This PC

What OBS itself uses: its share of the processor, its memory, and the free space where it records. The app doesn't read other programs.

## A tip, and a report

One tip says the first thing the figures show, such as "The encoder is close to its limit". **Copy a report** puts every figure on the clipboard, to paste wherever you ask for help.

When OBS is closed, its figures show a dash until it opens again.
