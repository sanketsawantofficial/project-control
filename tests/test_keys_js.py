"""How a key shows a tap while the PC answers (phone/keys.js, docs/design/build-guide.md 5).

Runs keys.js in Node with a fake clock, so every timer is checked to the millisecond:
"Switching…" after 150 ms, "Didn't work" 2 s later, back to what OBS confirmed 3 s after
that. Skipped where Node isn't installed; GitHub's runners have it.
"""

import json
import shutil
import subprocess
from pathlib import Path

import pytest

KEYS_JS = Path(__file__).resolve().parent.parent / "project_control" / "ui" / "phone" / "keys.js"
NODE = shutil.which("node")

pytestmark = pytest.mark.skipif(NODE is None, reason="Node isn't installed")

# A fake clock: later() and cancel() like setTimeout, and tick(ms) to move time on.
# draw() and noAnswer() write down what the page would have been asked to do, and when.
HARNESS = """
const KeyWaits = require(%s);
let now = 0, last = 0;
const timers = new Map();
const later = (fn, ms) => { last += 1; timers.set(last, {at: now + ms, fn}); return last; };
const cancel = (id) => { timers.delete(id); };
function tick(ms) {
  const end = now + ms;
  for (;;) {
    let first = null;
    for (const [id, t] of timers) {
      if (t.at <= end && (first === null || t.at < first[1].at)) { first = [id, t]; }
    }
    if (first === null) { break; }
    timers.delete(first[0]);
    now = first[1].at;
    first[1].fn();
  }
  now = end;
}
const drawn = [];
const told = [];
const waits = KeyWaits.create({
  draw: (el, look, words) => drawn.push([now, el.name, look, words]),
  noAnswer: (el, key) => told.push([now, el.name, key ? key.kind : null]),
  later, cancel,
});
const key = (name) => ({name});
const out = {};
%s
process.stdout.write(JSON.stringify({drawn, told, timers: timers.size, out}));
"""


def run(scenario: str) -> dict:
    script = HARNESS % (json.dumps(str(KEYS_JS)), scenario)
    result = subprocess.run(
        [NODE, "-e", script],
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=True,
        timeout=30,
    )
    return json.loads(result.stdout)


SCENE = "{kind: 'scene', scene: 'Gameplay'}"


def test_an_answer_within_150_ms_shows_no_waiting_word():
    got = run(f"""
        const k = key('Gameplay');
        waits.start(1, k, {SCENE}, {{}});
        tick(149);
        waits.answer(1, true);
        tick(10000);
    """)
    assert got["drawn"] == [[149, "Gameplay", "done", ""]]
    assert got["told"] == []
    assert got["timers"] == 0


def test_after_150_ms_the_key_says_what_it_is_doing():
    got = run(f"""
        const k = key('Gameplay');
        waits.start(1, k, {SCENE}, {{}});
        tick(149);
        out.before = waits.showing(k);
        tick(1);
        out.after = waits.showing(k);
        tick(250);
        waits.answer(1, true);
        out.end = waits.showing(k);
    """)
    assert got["drawn"] == [
        [150, "Gameplay", "pending", "Switching…"],
        [400, "Gameplay", "done", ""],
    ]
    assert got["out"] == {"before": "", "after": "pending", "end": ""}


def test_no_answer_says_didnt_work_then_goes_back_to_what_obs_confirmed():
    got = run(f"""
        waits.start(1, key('Gameplay'), {SCENE}, {{}});
        tick(20000);
    """)
    assert got["drawn"] == [
        [150, "Gameplay", "pending", "Switching…"],
        [2150, "Gameplay", "failed", "Didn't work"],
        [5150, "Gameplay", "rest", ""],
    ]
    assert got["told"] == [[2150, "Gameplay", "scene"]]  # the page says why, once
    assert got["timers"] == 0


def test_a_refusal_says_didnt_work_at_once_and_goes_back_3_s_later():
    got = run(f"""
        waits.start(1, key('Gameplay'), {SCENE}, {{}});
        tick(300);
        out.mine = waits.answer(1, false);
        tick(20000);
    """)
    assert got["drawn"] == [
        [150, "Gameplay", "pending", "Switching…"],
        [300, "Gameplay", "failed", "Didn't work"],
        [3300, "Gameplay", "rest", ""],
    ]
    assert got["told"] == []  # the laptop's answer says why, not this file
    assert got["out"]["mine"] is True


def test_a_late_yes_after_didnt_work_is_believed_at_once():
    got = run(f"""
        waits.start(1, key('Gameplay'), {SCENE}, {{}});
        tick(2500);
        waits.answer(1, true);
        tick(20000);
    """)
    assert got["drawn"][-1] == [2500, "Gameplay", "done", ""]
    assert len(got["drawn"]) == 3
    assert got["timers"] == 0


def test_a_late_no_after_didnt_work_changes_nothing():
    got = run(f"""
        waits.start(1, key('Gameplay'), {SCENE}, {{}});
        tick(2500);
        waits.answer(1, false);
        tick(20000);
    """)
    assert [d[2] for d in got["drawn"]] == ["pending", "failed", "rest"]
    assert got["drawn"][-1][0] == 5150  # still 3 s after the first "Didn't work"


def test_an_answer_to_another_tap_is_not_a_keys():
    got = run(f"""
        waits.start(1, key('Gameplay'), {SCENE}, {{}});
        out.other = waits.answer(7, true);
        out.mine = waits.answer(1, true);
        out.again = waits.answer(1, true);
    """)
    assert got["out"] == {"other": False, "mine": True, "again": False}


@pytest.mark.parametrize(
    ("kind", "words"),
    [
        ("scene", "Switching…"),
        ("vertical.scene", "Switching…"),
        ("mute", "Muting…"),
        ("unmute", "Unmuting…"),
        ("hide", "Hiding…"),
        ("show", "Showing…"),
        ("stream.start", "Going live…"),
        ("stream.stop", "Ending…"),
        ("replay.save", "Saving…"),
        ("app", "Opening…"),
        ("sound", "Playing…"),
        ("show.toggle", "Switching…"),
        ("hotkey", "Switching…"),
        ("steps", "Switching…"),
    ],
)
def test_each_kind_of_key_says_its_own_word(kind: str, words: str):
    got = run(f"out.words = KeyWaits.doingWords({{kind: {json.dumps(kind)}}}, {{}});")
    assert got["out"]["words"] == words


def test_the_mic_key_says_which_way_it_goes_only_when_obs_said_where_it_is():
    got = run("""
        const mic = {kind: 'mute.toggle', source: 'Mic/Aux'};
        out.muted = KeyWaits.doingWords(mic, {mic: 'muted', micName: 'Mic/Aux'});
        out.on = KeyWaits.doingWords(mic, {mic: 'on', micName: 'Mic/Aux'});
        out.unknown = KeyWaits.doingWords(mic, {mic: 'none', micName: 'Mic/Aux'});
        out.other = KeyWaits.doingWords(mic, {mic: 'muted', micName: 'Desk mic'});
        out.nothing = KeyWaits.doingWords(null, null);
    """)
    assert got["out"] == {
        "muted": "Unmuting…",
        "on": "Muting…",
        "unknown": "Switching…",
        "other": "Switching…",
        "nothing": "Switching…",
    }


def test_a_key_with_steps_says_which_step_and_a_wait_is_not_late():
    got = run("""
        waits.start(1, key('Go live'), {kind: 'steps', steps: 3}, {});
        tick(50);
        waits.step(1, 1, 3, 0);
        tick(1000);
        waits.step(1, 2, 3, 5);
        tick(7149);
        out.drawnBefore = drawn.length;
        tick(1);
        tick(20000);
    """)
    assert got["drawn"][:2] == [
        [50, "Go live", "step", "Step 1 of 3"],
        [1050, "Go live", "step", "Step 2 of 3 · waiting"],
    ]
    assert got["out"]["drawnBefore"] == 2  # 5 s wait + 2.15 s: not late yet at 8199 ms
    assert got["drawn"][2] == [8200, "Go live", "failed", "Didn't work"]
    assert got["told"] == [[8200, "Go live", "steps"]]


def test_a_step_ends_with_the_answer():
    got = run("""
        waits.start(1, key('Go live'), {kind: 'steps', steps: 2}, {});
        waits.step(1, 1, 2, 0);
        tick(400);
        waits.step(1, 2, 2, 0);
        tick(400);
        waits.answer(1, true);
        tick(20000);
    """)
    assert [d[2:] for d in got["drawn"]] == [
        ["step", "Step 1 of 2"],
        ["step", "Step 2 of 2"],
        ["done", ""],
    ]
    assert got["timers"] == 0


def test_a_step_for_a_tap_that_is_not_a_keys_is_ignored():
    got = run("out.mine = waits.step(9, 1, 2, 0);")
    assert got["out"]["mine"] is False
    assert got["drawn"] == []


def test_losing_the_link_drops_every_wait_and_draws_nothing_more():
    got = run(f"""
        waits.start(1, key('Gameplay'), {SCENE}, {{}});
        waits.start(2, key('BRB'), {SCENE}, {{}});
        tick(200);
        out.dropped = waits.lost();
        tick(20000);
        out.late = waits.answer(1, true);
    """)
    assert [d[1:3] for d in got["drawn"]] == [["Gameplay", "pending"], ["BRB", "pending"]]
    assert got["out"] == {"dropped": 2, "late": False}
    assert got["told"] == []
    assert got["timers"] == 0


def test_a_second_tap_takes_over_without_a_flicker():
    got = run(f"""
        const k = key('Gameplay');
        waits.start(1, k, {SCENE}, {{}});
        tick(200);
        waits.start(2, k, {SCENE}, {{}});
        out.showing = waits.showing(k);
        out.first = waits.answer(1, true);
        tick(100);
        waits.answer(2, true);
        tick(20000);
    """)
    assert got["drawn"] == [
        [150, "Gameplay", "pending", "Switching…"],
        [200, "Gameplay", "pending", "Switching…"],  # still says it, straight away
        [300, "Gameplay", "done", ""],
    ]
    assert got["out"] == {"showing": "pending", "first": False}


def test_a_second_tap_on_a_quiet_key_waits_its_own_150_ms():
    got = run(f"""
        const k = key('Gameplay');
        waits.start(1, k, {SCENE}, {{}});
        tick(100);
        waits.start(2, k, {SCENE}, {{}});
        tick(149);
        out.drawn = drawn.length;
        tick(1);
    """)
    assert got["out"]["drawn"] == 0
    assert got["drawn"] == [[250, "Gameplay", "pending", "Switching…"]]


def test_this_file_never_claims_a_state_only_obs_can_confirm():
    got = run(f"""
        const a = key('A'), b = key('B'), c = key('C');
        waits.start(1, a, {SCENE}, {{}});
        waits.start(2, b, {{kind: 'mute.toggle', source: 'Mic'}}, {{mic: 'on', micName: 'Mic'}});
        waits.start(3, c, {{kind: 'steps'}}, {{}});
        waits.step(3, 1, 2, 1);
        tick(500);
        waits.answer(2, false);
        tick(3000);
        waits.answer(1, true);
        tick(20000);
    """)
    looks = {d[2] for d in got["drawn"]}
    assert looks <= {"pending", "step", "failed", "done", "rest"}
    words = {d[3] for d in got["drawn"]}
    assert not words & {"On", "On air", "Showing", "Muted", "Done"}


def test_the_timers_match_the_build_guide():
    got = run("out.t = [KeyWaits.PENDING_MS, KeyWaits.FAIL_MS, KeyWaits.BACK_MS];")
    assert got["out"]["t"] == [150, 2000, 3000]


def test_it_works_on_the_real_clock_too():
    """No clock passed in: setTimeout, as on the phone."""
    script = f"""
        const KeyWaits = require({json.dumps(str(KEYS_JS))});
        const drawn = [];
        const waits = KeyWaits.create({{draw: (el, look, words) => drawn.push([look, words])}});
        waits.start(1, {{}}, {{kind: 'hide'}}, {{}});
        setTimeout(() => {{
          waits.answer(1, true);
          process.stdout.write(JSON.stringify(drawn));
        }}, 400);
    """
    result = subprocess.run(
        [NODE, "-e", script], capture_output=True, text=True, check=True, timeout=30
    )
    assert json.loads(result.stdout) == [["pending", "Hiding…"], ["done", ""]]
