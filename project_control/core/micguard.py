"""Mic Guard's thinking, with no microphone and no OBS in sight.

It is fed one level reading at a time (OBS sends 20 a second) and decides whether a
person is talking. Nothing is recorded: a reading is a single number, and readings
older than a few seconds are thrown away. Everything here is plain arithmetic, so it
can be tested on any computer.
"""

import math
from collections import deque
from dataclasses import dataclass
from typing import Any

SILENCE_DB = -100.0
FRAME_SECONDS = 0.05  # how often OBS sends a level
MIN_GAP_DB = 10.0  # a voice must stand at least this far above the room's noise


def to_db(level: float) -> float:
    """OBS sends a level as a multiplier from 0 to 1. People think in decibels."""
    if level <= 0:
        return SILENCE_DB
    return max(SILENCE_DB, 20 * math.log10(level))


def input_peak_db(meter: dict[str, Any]) -> float | None:
    """The real level of one input in OBS's meter event, even while that input is muted.

    Each channel is [magnitude, peak, input peak]. The first two drop to zero when the
    input is muted; the third doesn't. None means OBS sent no channels for this input.
    """
    peaks = [
        channel[2]
        for channel in meter.get("inputLevelsMul") or []
        if isinstance(channel, list) and len(channel) >= 3
    ]
    if not peaks:
        return None
    return to_db(max(peaks))


def percentile(values: list[float], percent: float) -> float:
    """The value that `percent` of the readings sit at or below."""
    ordered = sorted(values)
    index = max(0, min(len(ordered) - 1, math.ceil(percent / 100 * len(ordered)) - 1))
    return ordered[index]


@dataclass(frozen=True)
class Calibration:
    """What a quiet room and a talking person look like on this mic."""

    quiet_db: float
    talk_db: float
    threshold_db: float
    usable: bool
    reason: str = ""


def calibrate(quiet: list[float], talking: list[float]) -> Calibration:
    """Pick the level that separates this room's noise from this person's voice."""
    if not quiet or not talking:
        return Calibration(SILENCE_DB, SILENCE_DB, 0.0, False, "OBS sent no level readings.")
    quiet_db = percentile(quiet, 95)  # about the noisiest the room gets by itself
    talk_db = percentile(talking, 75)  # a typical loud moment of speech
    if talk_db <= SILENCE_DB + 1:
        reason = "The meter stayed at zero while you talked."
        return Calibration(quiet_db, talk_db, 0.0, False, reason)
    gap = talk_db - quiet_db
    if gap < MIN_GAP_DB:
        reason = (
            f"Your voice was only {gap:.0f} dB above the room's noise; we need {MIN_GAP_DB:.0f}."
        )
        return Calibration(quiet_db, talk_db, 0.0, False, reason)
    # Sit 40% of the way from noise to voice, but never far below the voice itself:
    # a mic with a noise gate reads as total silence when nobody talks.
    threshold = max(quiet_db + max(6.0, gap * 0.4), talk_db - 25.0)
    return Calibration(quiet_db, talk_db, threshold, True)


class TalkDetector:
    """Says "talking" once enough steady sound has been heard recently.

    Steady means readings above the threshold in an unbroken run of at least `steady`
    seconds. A key press or a single cough is shorter than that, or doesn't add up to
    `needed` seconds inside the last `window` seconds.
    """

    def __init__(
        self,
        threshold_db: float,
        *,
        window: float = 3.0,
        needed: float = 1.5,
        steady: float = 0.15,
        frame: float = FRAME_SECONDS,
    ):
        self.threshold_db = threshold_db
        self.window = window
        self.needed = needed
        self.steady = steady
        self.frame = frame
        self.started_at: float | None = None  # when the talking we noticed began
        self._readings: deque[tuple[float, bool]] = deque()

    def reset(self) -> None:
        self._readings.clear()
        self.started_at = None

    def feed(self, now: float, level_db: float) -> bool:
        """Take one reading. Returns True while the person counts as talking."""
        if self._readings and now - self._readings[-1][0] > 10 * self.frame:
            self.reset()  # the readings stopped for a while; don't join the two halves
        self._readings.append((now, level_db >= self.threshold_db))
        while self._readings[0][0] < now - self.window:
            self._readings.popleft()

        heard = 0.0
        first_run_start: float | None = None
        run_start: float | None = None
        run_end = 0.0

        def close_run() -> None:
            nonlocal heard, first_run_start
            if run_start is not None:
                length = run_end - run_start + self.frame
                if length >= self.steady:
                    heard += length
                    if first_run_start is None:
                        first_run_start = run_start

        for moment, loud in self._readings:
            if loud:
                if run_start is None:
                    run_start = moment
                run_end = moment
            else:
                close_run()
                run_start = None
        close_run()

        talking = heard >= self.needed
        self.started_at = first_run_start if talking else None
        return talking


@dataclass(frozen=True)
class TalkingWhileMuted:
    """The one alert Mic Guard exists for."""

    started_at: float  # when the talking began
    noticed_at: float  # when we were sure

    @property
    def seconds_to_notice(self) -> float:
        return self.noticed_at - self.started_at


class MicGuard:
    """Turns level readings and mute changes into at most one alert per stretch of talking."""

    def __init__(self, detector: TalkDetector, *, muted: bool = False, rearm_after: float = 1.0):
        self.detector = detector
        self.muted = muted
        self.rearm_after = rearm_after
        self._alerted = False
        self._meant_it = False
        self._last_talk = 0.0

    def reset(self) -> None:
        """Forget what was heard, ready for a fresh alert."""
        self.detector.reset()
        self._alerted = False

    def set_muted(self, muted: bool) -> None:
        """Tell Mic Guard the mic was muted or unmuted in OBS."""
        if muted != self.muted:
            self.muted = muted
            self._meant_it = False
            self.reset()  # only talking after the mute counts

    def meant_it(self) -> None:
        """The streamer said the mute is on purpose: stay quiet until the mic is unmuted."""
        self._meant_it = True

    def feed(self, now: float, level_db: float) -> TalkingWhileMuted | None:
        """Take one reading. Returns an alert the moment one is due, else None."""
        talking = self.detector.feed(now, level_db)
        if not self.muted or self._meant_it:
            return None
        if talking:
            self._last_talk = now
            if not self._alerted:
                self._alerted = True
                started = self.detector.started_at
                return TalkingWhileMuted(now if started is None else started, now)
        elif self._alerted and now - self._last_talk >= self.rearm_after:
            self._alerted = False  # they went quiet; the next stretch of talking alerts again
        return None
