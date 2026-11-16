"""Stage 1, test 1: can we reach OBS by ourselves and switch scenes?

Run it on the streaming laptop with OBS open:

    python -m spikes.obs_link

It finds OBS's own settings, reads the password from them (nothing to type), lists
your scenes and lets you switch between them from the keyboard.
"""

import argparse
import asyncio
import time

from project_control import APP_NAME
from project_control.obs import Events, ObsError
from spikes._common import (
    Ask,
    Results,
    Say,
    add_obs_options,
    ask,
    middle,
    open_obs,
    run_script,
    yes_or_no,
)


def parse_arguments(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    add_obs_options(parser)
    return parser.parse_args(argv)


async def run(args: argparse.Namespace, ask_: Ask = ask, say: Say = print) -> Results:
    say(f"{APP_NAME}, stage 1, test 1: the link to OBS")
    say("")
    link = await open_obs(args, Events.SCENES, say)
    results = Results("test 1: OBS link")
    results.add("Where OBS's settings file was found", link.settings_file)
    results.add("Password read without typing it", "yes" if link.password_read else "no")
    try:
        obs = link.client
        version = await obs.call("GetVersion")
        results.add("OBS version", version.get("obsVersion", "unknown"))
        results.add("OBS WebSocket version", version.get("obsWebSocketVersion", "unknown"))
        results.add("Laptop system", version.get("platformDescription", "unknown"))
        say(f"Connected to OBS {version.get('obsVersion')}.")
        say("")

        scenes, live = await obs.scene_list()
        live_now = {"name": live}
        obs.on("CurrentProgramSceneChanged", lambda d: live_now.update(name=d.get("sceneName")))
        say("Your scenes, top to bottom:")
        for number, name in enumerate(scenes, start=1):
            say(f"  {number}. {name}{'   <- live now' if name == live else ''}")
        say("")
        results.add("Scenes found", len(scenes))
        results.add(
            "Scenes listed correctly",
            await yes_or_no("Does this list match OBS, in the same order?", ask_),
        )

        timings: list[float] = []
        while True:
            answer = await ask_("Type a scene number and press Enter (Enter alone to finish): ")
            answer = answer.strip()
            if not answer:
                break
            if not answer.isdigit() or not 1 <= int(answer) <= len(scenes):
                say(f"  Type a number from 1 to {len(scenes)}.")
                continue
            name = scenes[int(answer) - 1]
            if name == live_now["name"]:
                say(f"  {name} is already live. Pick another one.")
                continue
            confirmed = asyncio.create_task(
                obs.wait_for_event(
                    "CurrentProgramSceneChanged",
                    lambda d, name=name: d.get("sceneName") == name,
                    timeout=3,
                )
            )
            started = time.perf_counter()
            try:
                await obs.call("SetCurrentProgramScene", {"sceneName": name})
            except (ObsError, TimeoutError) as error:
                confirmed.cancel()
                say(f"  OBS didn't switch: {error}")
                continue
            answered = (time.perf_counter() - started) * 1000
            try:
                await confirmed
                timings.append(answered)
                say(f"  OBS switched to {name} in {answered:.0f} ms.")
            except TimeoutError:
                say(f"  OBS said yes in {answered:.0f} ms, but never confirmed the switch.")

        results.add("Scene switches from the keyboard", len(timings))
        if timings:
            results.add("OBS answered in (middle value)", f"{middle(timings):.0f} ms")
            results.add(
                "Scene switched in OBS",
                await yes_or_no("Did you see OBS switch scenes each time?", ask_),
            )
    finally:
        await link.close()
    results.show(say, save=not args.fake_obs)
    return results


def main() -> None:
    run_script(lambda: run(parse_arguments()))


if __name__ == "__main__":
    main()
