"""Mic Guard's thinking, fed with made-up level readings."""

import pytest

from project_control.core.micguard import (
    SILENCE_DB,
    MicGuard,
    TalkDetector,
    calibrate,
    input_peak_db,
    to_db,
)

FRAME = 0.05
ROOM = -55.0  # a quiet room with a laptop fan
VOICE = -20.0
THRESHOLD = -40.0


def readings(pattern: str, seconds: float, start: float = 0.0):
    """Level readings 20 times a second.

    pattern: "quiet", "talking" (words with short gaps), "typing" (one loud click five
    times a second) or "cough" (half a second of noise, then quiet).
    """
    count = round(seconds / FRAME)
    for i in range(count):
        now = start + i * FRAME
        if pattern == "talking":
            loud = i % 8 < 6  # 0.3 s of voice, 0.1 s of gap
        elif pattern == "typing":
            loud = i % 4 == 0
        elif pattern == "cough":
            loud = i < 10
        else:
            loud = False
        yield now, VOICE if loud else ROOM


def first_talking(detector: TalkDetector, stream) -> float | None:
    for now, level in stream:
        if detector.feed(now, level):
            return now
    return None


def test_levels_become_decibels():
    assert to_db(1.0) == 0.0
    assert to_db(0.1) == pytest.approx(-20.0)
    assert to_db(0.0) == SILENCE_DB
    assert to_db(-1.0) == SILENCE_DB


def test_the_real_level_of_a_muted_input_is_the_third_number():
    muted_meter = {"inputName": "Mic/Aux", "inputLevelsMul": [[0.0, 0.0, 0.1], [0.0, 0.0, 0.05]]}
    assert input_peak_db(muted_meter) == pytest.approx(-20.0)
    assert input_peak_db({"inputName": "Mic/Aux", "inputLevelsMul": []}) is None
    assert input_peak_db({"inputName": "Mic/Aux"}) is None


def test_a_quiet_room_is_not_talking():
    assert first_talking(TalkDetector(THRESHOLD), readings("quiet", 30)) is None


def test_steady_talking_is_noticed_in_about_two_seconds():
    detector = TalkDetector(THRESHOLD)
    noticed = first_talking(detector, readings("talking", 10))
    assert noticed is not None and 1.5 <= noticed <= 3.0
    assert detector.started_at == pytest.approx(0.0)


def test_typing_is_not_talking():
    assert first_talking(TalkDetector(THRESHOLD), readings("typing", 60)) is None


def test_a_cough_is_not_talking():
    assert first_talking(TalkDetector(THRESHOLD), readings("cough", 10)) is None


def test_talking_ends_a_few_seconds_after_the_voice_stops():
    detector = TalkDetector(THRESHOLD)
    while_talking = [detector.feed(now, level) for now, level in readings("talking", 5)]
    assert while_talking[-1] is True
    afterwards = [detector.feed(now, level) for now, level in readings("quiet", 4, start=5.0)]
    assert afterwards[0] is True  # the last words are still within the window
    assert afterwards[-1] is False
    assert detector.started_at is None


def test_a_gap_in_the_readings_starts_over():
    detector = TalkDetector(THRESHOLD)
    for now, level in readings("talking", 1.4):
        assert detector.feed(now, level) is False
    # OBS stops sending for a while (the input went inactive), then talking resumes.
    noticed = first_talking(detector, readings("talking", 5, start=10.0))
    assert noticed is not None and noticed >= 11.5


def test_no_alert_while_the_mic_is_live():
    guard = MicGuard(TalkDetector(THRESHOLD), muted=False)
    assert all(guard.feed(now, level) is None for now, level in readings("talking", 10))


def test_one_alert_per_stretch_of_talking_while_muted():
    guard = MicGuard(TalkDetector(THRESHOLD), muted=True)
    alerts = [a for now, level in readings("talking", 10) if (a := guard.feed(now, level))]
    assert len(alerts) == 1
    assert alerts[0].started_at == pytest.approx(0.0)
    assert 1.5 <= alerts[0].seconds_to_notice <= 3.0


def test_it_alerts_again_after_a_pause():
    guard = MicGuard(TalkDetector(THRESHOLD), muted=True)
    alerts = []
    for start, pattern in ((0, "talking"), (6, "quiet"), (12, "talking")):
        for now, level in readings(pattern, 6, start=start):
            if alert := guard.feed(now, level):
                alerts.append(alert)
    assert len(alerts) == 2
    assert alerts[1].started_at == pytest.approx(12.0)


def test_only_talking_after_the_mute_counts():
    guard = MicGuard(TalkDetector(THRESHOLD), muted=False)
    for now, level in readings("talking", 5):
        assert guard.feed(now, level) is None
    guard.set_muted(True)  # muted in the middle of a sentence
    alerts = [
        a for now, level in readings("talking", 5, start=5.0) if (a := guard.feed(now, level))
    ]
    assert len(alerts) == 1
    assert alerts[0].started_at >= 5.0


def test_meant_it_keeps_quiet_until_the_next_mute():
    guard = MicGuard(TalkDetector(THRESHOLD), muted=True)
    guard.meant_it()
    assert all(guard.feed(now, level) is None for now, level in readings("talking", 6))
    guard.set_muted(False)
    guard.set_muted(True)
    alerts = [
        a for now, level in readings("talking", 6, start=6.0) if (a := guard.feed(now, level))
    ]
    assert len(alerts) == 1


def test_calibration_sits_between_the_room_and_the_voice():
    quiet = [ROOM + (i % 5) for i in range(100)]
    talking = [VOICE - (i % 10) for i in range(100)]
    result = calibrate(quiet, talking)
    assert result.usable
    assert result.quiet_db < result.threshold_db < result.talk_db


def test_calibration_refuses_a_voice_it_cannot_tell_from_the_room():
    result = calibrate([-30.0] * 100, [-25.0] * 100)
    assert not result.usable
    assert "above the room" in result.reason


def test_calibration_says_when_the_meter_shows_nothing():
    result = calibrate([SILENCE_DB] * 100, [SILENCE_DB] * 100)
    assert not result.usable
    assert "zero" in result.reason
    assert not calibrate([], []).usable


def test_a_noise_gate_does_not_drag_the_threshold_to_the_floor():
    # With a noise gate in OBS, a quiet room reads as total silence.
    result = calibrate([SILENCE_DB] * 100, [VOICE] * 100)
    assert result.usable
    assert result.threshold_db == pytest.approx(VOICE - 25.0)
