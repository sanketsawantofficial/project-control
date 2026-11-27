"""Volumes as the phone's Levels sliders show them: 0 to 100, where OBS's own mixer fader
would sit, so the phone and OBS always agree on how far up a slider is.

OBS draws its faders on a logarithmic scale (libobs, obs-audio-controls.c: the "log"
fader, with a 96 dB range and a 6 dB offset). 100 is 0 dB, 0 is silence, and the middle
of the slider is about -19 dB, as in OBS.
"""

import math

RANGE_DB = 96.0
OFFSET_DB = 6.0
_SPAN = math.log10((RANGE_DB + OFFSET_DB) / OFFSET_DB)  # log10(17)


def fader_percent(db: float) -> int:
    """Where OBS's fader sits for this volume, 0 to 100."""
    if db >= 0:
        return 100
    if db <= -RANGE_DB:
        return 0
    position = math.log10((RANGE_DB + OFFSET_DB) / (OFFSET_DB - db)) / _SPAN
    return max(0, min(100, round(position * 100)))


def fader_db(percent: int) -> float:
    """The volume in dB for a fader position, 0 to 100 (0 is silence: -100 dB in OBS)."""
    if percent <= 0:
        return -100.0
    if percent >= 100:
        return 0.0
    return OFFSET_DB - (RANGE_DB + OFFSET_DB) * 10 ** (-_SPAN * percent / 100)
