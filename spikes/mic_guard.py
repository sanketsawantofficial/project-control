"""Stage 1, test 3: can Mic Guard tell that you are talking while your mic is muted?

Run it on the streaming laptop with OBS open, while you are NOT streaming:

    python -m spikes.mic_guard

It reads the level meter that OBS already has. It never opens your microphone and it
records nothing. It mutes your mic in OBS for the test and puts it back at the end.

Afterwards, for the noise test (no talking, just fan and keyboard for 20 minutes):

    python -m spikes.mic_guard --noise 20
"""

import argparse
import asyncio
import time
from collections.abc import Callable
from typing import Any

from project_control import APP_NAME
from project_control.core.micguard import (
    Calibration,
    MicGuard,
    TalkDetector,
    calibrate,
    input_peak_db,
)
from project_control.obs import Events, ObsClient
from project_control.obs.fake import FakeObs
from spikes._common import (
    Ask,
    Effort,
    Results,
    Say,
    Stop,
    add_obs_options,
    ask,
    middle,
    open_obs,
    run_script,
)

TARGET_SECONDS = 4.0


class Meter:
    """Listens to OBS's meter for one input and remembers the recent readings."""

    def __init__(self, obs: ObsClient, input_name: str):
        self.input_name = input_name
        self.readings: list[tuple[float, float]] = []  # (when, level in dB)
        self.listener: Callable[[float, float], None] | None = None
        self.muted: bool | None = None
        self._first = asyncio.Event()
        obs.on("InputVolumeMeters", self._on_meters)
        obs.on("InputMuteStateChanged", self._on_mute)

    def _on_meters(self, data: dict[str, Any]) -> None:
        for entry in data.get("inputs") or []:
            if entry.get("inputName") == self.input_name:
                level = input_peak_db(entry)
                if level is None:
                    return
                now = time.monotonic()
                self.readings.append((now, level))
                self._first.set()
                if self.listener is not None:
                    self.listener(now, level)
                return

    def _on_mute(self, data: dict[str, Any]) -> None:
        if data.get("inputName") == self.input_name:
            self.muted = bool(data.get("inputMuted"))

    async def wait_for_a_reading(self, timeout: float) -> bool:
        try:
            async with asyncio.timeout(timeout):
                await self._first.wait()
        except TimeoutError:
            return False
        return True

    async def listen_for(self, seconds: float) -> list[float]:
        """The levels heard during the next `seconds`."""
        start = len(self.readings)
        await asyncio.sleep(seconds)
        return [level for _, level in self.readings[start:]]

    def per_second(self) -> float:
        if len(self.readings) < 2:
            return 0.0
        span = self.readings[-1][0] - self.readings[0][0]
        return (len(self.readings) - 1) / span if span > 0 else 0.0


class Pretender:
    """With the stand-in OBS nobody is really talking, so this plays the streamer."""

    ROOM = 0.002  # about -54 dB: a quiet room with a fan
    VOICE = 0.1  # about -20 dB

    def __init__(self, fake: FakeObs, input_name: str, tick: float = 0.05):
        self.fake = fake
        self.input_name = input_name
        self.tick = tick
        self.mode = "quiet"
        self._task = asyncio.create_task(self._run(), name="pretender")

    async def _run(self) -> None:
        count = 0
        while True:
            count += 1
            if self.mode == "talking":
                loud = count % 8 < 6  # words with short gaps
            elif self.mode == "typing":
                loud = count % 4 == 0  # short clicks
            else:
                loud = False
            self.fake.levels[self.input_name] = self.VOICE if loud else self.ROOM
            await self.fake.send_meters()
            await asyncio.sleep(self.tick)

    def stop(self) -> None:
        self._task.cancel()


async def choose_mic(obs: ObsClient, wanted: str | None, ask_: Ask, say: Say) -> str:
    """The mic input in OBS: the one named, OBS's main Mic/Aux, or the one the user picks."""
    inputs = [entry["inputName"] for entry in (await obs.call("GetInputList"))["inputs"]]
    if wanted:
        if wanted not in inputs:
            raise Stop(f'OBS has no input called "{wanted}". It has: {", ".join(inputs)}')
        return wanted
    special = await obs.call("GetSpecialInputs")
    if special.get("mic1"):
        return special["mic1"]
    if not inputs:
        raise Stop("OBS has no inputs at all. Add your microphone in OBS first.")
    say("Which of these is your microphone in OBS?")
    for number, name in enumerate(inputs, start=1):
        say(f"  {number}. {name}")
    answer = (await ask_("Type its number and press Enter: ")).strip()
    if not answer.isdigit() or not 1 <= int(answer) <= len(inputs):
        raise Stop("That wasn't one of the numbers. Run this again.")
    return inputs[int(answer) - 1]


def parse_arguments(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--input", help="the microphone's name in OBS, if the guess is wrong")
    parser.add_argument("--tries", type=int, default=20, help="talking tries to run (20)")
    parser.add_argument(
        "--noise",
        type=float,
        default=0,
        metavar="MINUTES",
        help="run the noise test instead: no talking, count false alarms for this long",
    )
    parser.add_argument("--talk-seconds", type=float, default=5.0, help=argparse.SUPPRESS)
    parser.add_argument("--quiet-seconds", type=float, default=4.0, help=argparse.SUPPRESS)
    parser.add_argument("--calibrate-seconds", type=float, default=5.0, help=argparse.SUPPRESS)
    parser.add_argument("--window", type=float, default=3.0, help=argparse.SUPPRESS)
    parser.add_argument("--needed", type=float, default=1.5, help=argparse.SUPPRESS)
    add_obs_options(parser)
    return parser.parse_args(argv)


async def run(args: argparse.Namespace, ask_: Ask = ask, say: Say = print) -> Results:
    say(f"{APP_NAME}, stage 1, test 3: Mic Guard")
    say("")
    say("This reads OBS's own level meter. It never opens your microphone and records nothing.")
    say("Don't run it while you are streaming: it mutes your mic in OBS for a few minutes.")
    say("")
    link = await open_obs(args, Events.INPUTS | Events.INPUT_VOLUME_METERS, say)
    results = Results("test 3: Mic Guard")
    effort = Effort()
    pretender: Pretender | None = None
    try:
        obs = link.client
        mic = await choose_mic(obs, args.input, ask_, say)
        say(f'Your microphone in OBS: "{mic}"')
        results.add("Microphone in OBS", mic)
        was_muted = bool((await obs.call("GetInputMute", {"inputName": mic}))["inputMuted"])
        meter = Meter(obs, mic)
        if link.fake is not None:
            pretender = Pretender(link.fake, mic)

        def act(mode: str) -> None:
            if pretender is not None:
                pretender.mode = mode

        if not await meter.wait_for_a_reading(timeout=5):
            raise Stop(
                f'OBS isn\'t sending a level for "{mic}".\n'
                "Check that it shows in OBS's Audio Mixer and that its bar moves when you talk."
            )

        say("")
        say("Muting your mic in OBS for the test. It goes back to how it was at the end.")
        await obs.call("SetInputMute", {"inputName": mic, "inputMuted": True})
        try:
            calibration = await learn_the_room(args, meter, act, say)
            results.add(
                "OBS's meter shows a level while the mic is muted",
                "yes" if calibration.talk_db > -99 else "no",
            )
            results.add(
                "Level in a quiet room, and while talking",
                f"{calibration.quiet_db:.0f} dB quiet, {calibration.talk_db:.0f} dB talking",
            )
            if not calibration.usable:
                say("")
                say(f"Mic Guard can't work from this: {calibration.reason}")
                results.add("Mic Guard can use this", f"no: {calibration.reason}")
            else:
                results.add("Alert level chosen", f"{calibration.threshold_db:.0f} dB")
                guard = MicGuard(
                    TalkDetector(calibration.threshold_db, window=args.window, needed=args.needed),
                    muted=True,
                )
                if args.noise > 0:
                    await noise_test(args, meter, guard, act, say, results)
                else:
                    await talking_tries(args, meter, guard, act, say, results)
        finally:
            meter.listener = None
            try:
                await obs.call("SetInputMute", {"inputName": mic, "inputMuted": was_muted})
                say("")
                state = "muted" if was_muted else "not muted"
                say(f"Your mic in OBS is back to how it was ({state}).")
            except Exception:
                say("")
                say("I couldn't put your mic back. Check the mute button in OBS's Audio Mixer.")
        results.add("Readings a second from OBS", f"{meter.per_second():.0f}")
        results.add("This script's CPU", f"{effort.cpu_percent():.1f}% of the whole CPU")
    finally:
        if pretender is not None:
            pretender.stop()
        await link.close()
    results.show(say, save=not args.fake_obs)
    return results


async def learn_the_room(
    args: argparse.Namespace, meter: Meter, act: Callable[[str], None], say: Say
) -> Calibration:
    seconds = args.calibrate_seconds
    say("")
    say(f"Step 1: stay QUIET for {seconds:.0f} seconds. Don't talk and don't type.")
    act("quiet")
    quiet = await meter.listen_for(seconds)
    say(f"Step 2: now TALK in your normal streaming voice for {seconds:.0f} seconds.")
    say("        Count out loud: one, two, three...")
    act("talking")
    talking = await meter.listen_for(seconds)
    act("quiet")
    calibration = calibrate(quiet, talking)
    say(
        f"        Quiet room: {calibration.quiet_db:.0f} dB. "
        f"Your voice: {calibration.talk_db:.0f} dB."
    )
    return calibration


async def talking_tries(
    args: argparse.Namespace,
    meter: Meter,
    guard: MicGuard,
    act: Callable[[str], None],
    say: Say,
    results: Results,
) -> None:
    say("")
    say(f"Step 3: {args.tries} tries. When it says TALK, talk for {args.talk_seconds:.0f} seconds.")
    say("        When it says QUIET, stop talking.")
    await asyncio.sleep(min(args.quiet_seconds, 3.0))
    delays: list[float] = []
    for number in range(1, args.tries + 1):
        guard.reset()
        caught: list[float] = []

        def feed(now: float, level: float, caught: list[float] = caught) -> None:
            alert = guard.feed(now, level)
            if alert is not None and not caught:
                caught.append(alert.seconds_to_notice)

        meter.listener = feed
        say(f"  Try {number} of {args.tries}: TALK")
        act("talking")
        await asyncio.sleep(args.talk_seconds)
        meter.listener = None
        act("quiet")
        if caught:
            delays.append(caught[0])
            say(f"      caught after {caught[0]:.1f} s of talking. QUIET now.")
        else:
            say("      NOT caught. QUIET now.")
        await asyncio.sleep(args.quiet_seconds)

    results.add("Tries of talking while muted that were caught", f"{len(delays)} of {args.tries}")
    if delays:
        results.add(
            "Seconds from starting to talk to the warning",
            f"middle {middle(delays):.1f} s, slowest {max(delays):.1f} s",
        )
    met = len(delays) == args.tries and max(delays) <= TARGET_SECONDS
    results.add(
        f"Target (all caught, each within {TARGET_SECONDS:.0f} s)", "met" if met else "NOT met"
    )


async def noise_test(
    args: argparse.Namespace,
    meter: Meter,
    guard: MicGuard,
    act: Callable[[str], None],
    say: Say,
    results: Results,
) -> None:
    minutes = args.noise
    say("")
    say(f"Step 3: the noise test, {minutes:g} minutes. Do NOT talk.")
    say("        Type, click, move things on the desk and let the fan run, as on a stream.")
    alarms: list[float] = []
    started = time.monotonic()

    def feed(now: float, level: float) -> None:
        if guard.feed(now, level) is not None:
            alarms.append(now - started)
            say(f"      false alarm at {(now - started) / 60:.1f} min")

    act("typing")
    meter.listener = feed
    whole_minutes = int(minutes)
    for minute in range(whole_minutes):
        await asyncio.sleep(60)
        say(f"      {minute + 1} of {minutes:g} minutes, {len(alarms)} false alarms so far")
    await asyncio.sleep((minutes - whole_minutes) * 60)
    meter.listener = None
    act("quiet")
    results.add(f"False alarms in {minutes:g} minutes of noise", len(alarms))
    results.add("Target (no false alarms)", "met" if not alarms else "NOT met")


def main() -> None:
    run_script(lambda: run(parse_arguments()))


if __name__ == "__main__":
    main()
