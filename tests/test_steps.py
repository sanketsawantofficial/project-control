"""Keys with several steps: one tap runs them in order, with waits between."""

import asyncio

import pytest

from project_control.core.actions import ActionRunner, FakeLaptop
from project_control.core.hub import Hub
from project_control.core.settings import (
    Action,
    Key,
    Page,
    Settings,
    SettingsError,
    laptop_only_changes,
    parse,
)
from project_control.obs import ObsClient
from project_control.obs.fake import FakeObs

MIC = "Mic/Aux"
GO_LIVE = {
    "label": "Go live",
    "steps": [
        {"do": "scene", "name": "Starting soon"},
        {"do": "wait", "seconds": "0.2"},
        {"do": "unmute", "source": MIC},
        {"do": "stream.start"},
    ],
}


def settings_with(*keys: dict) -> Settings:
    return parse(
        {
            "version": 2,
            "profiles": [{"name": "Streaming", "pages": [{"name": "Main", "keys": list(keys)}]}],
        }
    )


# The settings file


def test_a_key_with_steps_reads_and_writes_back_the_same():
    settings = settings_with(GO_LIVE)
    key = settings.pages[0].keys[0]
    assert key.multi and [step.do for step in key.steps] == [
        "scene",
        "wait",
        "unmute",
        "stream.start",
    ]
    assert settings.to_dict()["profiles"][0]["pages"][0]["keys"][0]["steps"][1] == {
        "do": "wait",
        "seconds": "0.2",
    }
    assert parse(settings.to_dict()) == settings


def test_one_step_is_just_a_key():
    settings = settings_with({"label": "BRB", "steps": [{"do": "scene", "name": "BRB"}]})
    key = settings.pages[0].keys[0]
    assert not key.multi
    assert "action" in settings.to_dict()["profiles"][0]["pages"][0]["keys"][0]


def test_a_wait_typed_as_a_number_is_fine():
    key = (
        settings_with(
            {"label": "x", "steps": [{"do": "wait", "seconds": 2}, {"do": "record.start"}]}
        )
        .pages[0]
        .keys[0]
    )
    assert key.steps[0].fields["seconds"] == "2"


@pytest.mark.parametrize(
    "key, words",
    [
        ({"label": "x", "action": {"do": "wait", "seconds": "2"}}, "only be one of several"),
        ({"label": "x", "steps": [{"do": "wait", "seconds": "2"}]}, "does something"),
        ({"label": "x", "steps": []}, "at least one step"),
        (
            {"label": "x", "steps": [{"do": "wait", "seconds": "31"}, {"do": "record.start"}]},
            "0.1 to 30",
        ),
        (
            {"label": "x", "steps": [{"do": "wait", "seconds": "soon"}, {"do": "record.start"}]},
            "0.1 to 30",
        ),
        (
            {"label": "x", "steps": [{"do": "wait", "seconds": "30"}] * 3 + [{"do": "lock"}]},
            "60 seconds of waiting",
        ),
        ({"label": "x", "steps": [{"do": "lock"}] * 13}, "at most 12"),
        (
            {"label": "x", "action": {"do": "lock"}, "steps": [{"do": "lock"}]},
            "not both",
        ),
        ({"label": "x", "steps": [{"do": "lock"}, {"do": "nope"}]}, "unknown action"),
    ],
)
def test_keys_with_steps_that_cant_work_are_refused(key, words):
    with pytest.raises(SettingsError) as error:
        settings_with(key)
    assert words in str(error.value)


def test_a_phone_cant_slip_a_laptop_step_into_a_key():
    before = settings_with(GO_LIVE)
    sneaky = dict(GO_LIVE, steps=GO_LIVE["steps"] + [{"do": "app", "path": "C:/x.exe"}])
    assert laptop_only_changes(before, settings_with(sneaky)) == ["Go live"]
    assert laptop_only_changes(before, settings_with(GO_LIVE)) == []


# Running them


@pytest.fixture
async def obs():
    async with FakeObs() as fake:
        await fake.set_muted(MIC, True)
        async with ObsClient(fake.host, fake.port) as client:
            yield fake, client


async def test_steps_run_in_order_with_the_wait_between(obs):
    fake, client = obs
    runner = ActionRunner(client, FakeLaptop())
    seen = []
    key = settings_with(GO_LIVE).pages[0].keys[0]
    started = asyncio.get_running_loop().time()
    outcome = await runner.run_steps(key.label, key.steps, lambda *step: seen.append(step))
    assert outcome.ok and outcome.text == "Go live: done"
    assert asyncio.get_running_loop().time() - started >= 0.2
    assert fake.current_scene == "Starting soon" and not fake.muted[MIC] and fake.streaming
    assert seen == [(1, 4, 0.0), (2, 4, 0.2), (3, 4, 0.0), (4, 4, 0.0)]


async def test_a_failing_step_stops_the_rest_and_says_which(obs):
    fake, client = obs
    runner = ActionRunner(client, FakeLaptop(open_apps=()))
    steps = (Action("teams.mute"), Action("stream.start"))
    outcome = await runner.run_steps("Call", steps)
    assert not outcome.ok and outcome.text == "Step 1 of 2: Teams isn't open"
    assert not fake.streaming


async def test_panic_stops_a_key_that_is_still_running(obs):
    fake, client = obs
    runner = ActionRunner(client, FakeLaptop())
    steps = (
        Action("scene", {"name": "Gameplay"}),
        Action("wait", {"seconds": "5"}),
        Action("unmute", {"source": MIC}),
    )
    running = asyncio.create_task(runner.run_steps("Go live", steps))
    await asyncio.sleep(0.1)
    await runner.panic([Action("mute", {"source": MIC}), Action("scene", {"name": "BRB"})])
    outcome = await asyncio.wait_for(running, 1)
    assert not outcome.ok and "Stopped by Panic at step 2 of 3" in outcome.text
    assert fake.muted[MIC] and fake.current_scene == "BRB"  # the unmute never happened


async def test_one_key_runs_its_steps_at_a_time(obs):
    fake, client = obs
    runner = ActionRunner(client, FakeLaptop())
    slow = asyncio.create_task(runner.run_steps("Slow", (Action("wait", {"seconds": "0.3"}),)))
    await asyncio.sleep(0.05)
    outcome = await runner.run_steps("Other", (Action("record.start"),))
    assert not outcome.ok and outcome.text == "Slow is still running its steps"
    assert (await slow).ok
    assert (await runner.run_steps("Other", (Action("record.start"),))).ok


async def test_the_pressing_phone_hears_each_step(obs):
    fake, client = obs
    hub = Hub(settings_with(GO_LIVE), FakeLaptop())
    await hub.attach(client)
    heard = []
    message = {"type": "press", "n": 7, "deck": hub.deck_id, "key": "0.0"}
    reply = await hub.handle(message, heard.append)
    assert reply["ok"] and reply["toast"] == "Go live: done"
    progress = [m for m in heard if m["type"] == "progress"]
    assert [(m["n"], m["step"], m["of"]) for m in progress] == [
        (7, 1, 4),
        (7, 2, 4),
        (7, 3, 4),
        (7, 4, 4),
    ]
    assert progress[1]["wait"] == 0.2


def test_the_phone_sees_a_steps_key_without_what_it_runs():
    settings = settings_with(
        GO_LIVE,
        {"label": "Bye", "steps": [{"do": "scene", "name": "Ending"}, {"do": "stream.stop"}]},
        {"label": "Work", "steps": [{"do": "work.copy"}, {"do": "work.paste"}]},
    )
    keys = Hub(settings, FakeLaptop()).deck_message()["pages"][0]["keys"]
    assert keys[0]["kind"] == "steps" and keys[0]["steps"] == 4 and keys[0]["icon"] == "steps"
    assert keys[0]["needsObs"] and not keys[0]["hold"]
    assert keys[1]["hold"]  # ends the stream, so it must be held
    assert not keys[2]["needsObs"]
    assert "name" not in keys[0] and "scene" not in keys[0]


def test_a_key_made_in_code_keeps_its_steps():
    key = Key("Two", Action("lock"), then=(Action("wait", {"seconds": "1"}), Action("lock")))
    assert key.multi and len(key.steps) == 3
    page = Page("Main", (key,))
    assert parse(Settings.of((page,)).to_dict()).pages[0].keys[0] == key
