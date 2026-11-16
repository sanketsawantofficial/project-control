"""Stage 1, test 2: the phone page's server, driven by a pretend phone."""

import asyncio
from dataclasses import dataclass

import aiohttp
import pytest
from aiohttp.test_utils import TestClient, TestServer

from project_control.obs import Events, ObsClient
from project_control.obs.fake import FakeObs
from spikes import tap_speed
from spikes.tap_speed import Tap, TapTest, build_app

PHONE_URL = "http://192.168.1.23:8765/#t=token"


@dataclass
class Rig:
    fake: FakeObs
    test: TapTest
    client: TestClient
    origin: str

    async def phone(self, hello: dict | None = None, origin: str | None = None):
        """Connect a pretend phone. By default it says hello with the right token."""
        socket = await self.client.ws_connect("/live", headers={"Origin": origin or self.origin})
        if hello is None:
            hello = {"v": 1, "type": "hello", "token": self.test.token, "ua": "pytest"}
        await socket.send_json(hello)
        return socket


@pytest.fixture
async def rig():
    async with FakeObs() as fake:
        async with ObsClient(fake.host, fake.port, events=Events.SCENES) as obs:
            scenes, live = await obs.scene_list()
            test = TapTest(obs, scenes, live, goal=3, label="pytest")
            app = build_app(test, lambda: PHONE_URL)
            client = TestClient(TestServer(app))
            await client.start_server()
            host = f"127.0.0.1:{client.port}"
            app[tap_speed.ALLOWED_HOSTS].add(host)
            yield Rig(fake, test, client, f"http://{host}")
            await client.close()


async def press(socket, n: int, scene: str) -> dict:
    """Press a key and return the laptop's answer, skipping state updates on the way."""
    await socket.send_json({"v": 1, "type": "press", "n": n, "key": f"scene:{scene}"})
    while True:
        message = await socket.receive_json(timeout=2)
        if message["type"] == "ack":
            return message


async def test_the_phone_page_is_served_with_safety_headers(rig):
    response = await rig.client.get("/")
    assert response.status == 200
    assert "Tap test" in await response.text()
    policy = response.headers["Content-Security-Policy"]
    assert "default-src 'self'" in policy
    assert response.headers["X-Content-Type-Options"] == "nosniff"
    for path in ("/app.js", "/app.css", "/awake.webm", "/awake.mp4"):
        assert (await rig.client.get(path)).status == 200


async def test_a_request_under_another_name_is_refused(rig):
    response = await rig.client.get("/", headers={"Host": "evil.example"})
    assert response.status == 403


async def test_another_website_cannot_open_the_live_link(rig):
    with pytest.raises(aiohttp.WSServerHandshakeError):
        await rig.phone(origin="http://evil.example")


async def test_the_right_token_gets_the_scenes(rig):
    socket = await rig.phone()
    state = await socket.receive_json(timeout=2)
    assert state["type"] == "state"
    assert state["v"] == 1
    assert state["scenes"][:2] == ["Starting soon", "Gameplay"]
    assert state["scene"] == "Starting soon"
    assert "token" not in state
    assert rig.test.user_agent == "pytest"


async def test_a_wrong_token_is_refused(rig):
    socket = await rig.phone({"v": 1, "type": "hello", "token": "guess"})
    refusal = await socket.receive_json(timeout=2)
    assert refusal["type"] == "refused"
    assert not rig.test.phones


async def test_an_old_page_is_told_to_update(rig):
    socket = await rig.phone({"v": 99, "type": "hello", "token": rig.test.token})
    assert (await socket.receive_json(timeout=2))["type"] == "update"


async def test_the_typed_code_works_and_hands_over_the_token(rig):
    socket = await rig.phone({"v": 1, "type": "hello", "code": rig.test.code})
    state = await socket.receive_json(timeout=2)
    assert state["type"] == "state"
    assert state["token"] == rig.test.token


async def test_guessing_the_code_locks_it(rig):
    wrong = "000000" if rig.test.code != "000000" else "111111"
    for _ in range(tap_speed.MAX_WRONG_CODES):
        socket = await rig.phone({"v": 1, "type": "hello", "code": wrong})
        assert (await socket.receive_json(timeout=2))["type"] == "refused"
    socket = await rig.phone({"v": 1, "type": "hello", "code": rig.test.code})
    refusal = await socket.receive_json(timeout=2)
    assert refusal["type"] == "refused"
    assert "Too many" in refusal["text"]
    # the QR code's token still works
    socket = await rig.phone()
    assert (await socket.receive_json(timeout=2))["type"] == "state"


async def test_a_press_switches_obs_and_only_then_moves_live(rig):
    socket = await rig.phone()
    await socket.receive_json(timeout=2)  # the first state
    await socket.send_json({"v": 1, "type": "press", "n": 1, "key": "scene:Gameplay"})
    messages = [await socket.receive_json(timeout=2), await socket.receive_json(timeout=2)]
    by_type = {message["type"]: message for message in messages}
    assert by_type["ack"]["ok"] is True
    assert by_type["ack"]["toast"] == "Gameplay is live"
    assert by_type["ack"]["count"] == 1
    assert by_type["state"]["scene"] == "Gameplay"
    assert rig.fake.current_scene == "Gameplay"


async def test_a_scene_changed_in_obs_itself_reaches_the_phone(rig):
    socket = await rig.phone()
    await socket.receive_json(timeout=2)
    await rig.fake.set_scene("BRB")
    assert (await socket.receive_json(timeout=2))["scene"] == "BRB"


async def test_the_test_finishes_when_enough_taps_are_measured(rig):
    socket = await rig.phone()
    await socket.receive_json(timeout=2)
    for n, scene in enumerate(["Gameplay", "BRB", "Gameplay"], start=1):
        assert (await press(socket, n, scene))["ok"]
        await socket.send_json({"v": 1, "type": "report", "n": n, "ms": 40.0 + n})
    await asyncio.wait_for(rig.test.finished.wait(), timeout=2)
    while (message := await socket.receive_json(timeout=2))["type"] != "done":
        pass
    assert "3 taps measured" in message["text"]
    late = await press(socket, 4, "BRB")
    assert late["ok"] is False

    results = rig.test.results(tap_speed.Effort())
    assert results.get("Taps measured") == "3 of 3"
    assert results.get("Run") == "pytest"
    assert results.get("Missed taps") == "0"
    assert "middle 42 ms" in results.get("Tap to the phone showing it (measured)")
    assert results.get("Target (middle under 150 ms, 95 of 100 under 300 ms)") == "met"


async def test_slow_taps_miss_the_target(rig):
    socket = await rig.phone()
    await socket.receive_json(timeout=2)
    for n, scene in enumerate(["Gameplay", "BRB", "Gameplay"], start=1):
        await press(socket, n, scene)
        await socket.send_json({"v": 1, "type": "report", "n": n, "ms": 900.0})
    await asyncio.wait_for(rig.test.finished.wait(), timeout=2)
    results = rig.test.results(tap_speed.Effort())
    assert results.get("Target (middle under 150 ms, 95 of 100 under 300 ms)") == "NOT met"


async def test_double_and_missed_taps_are_counted(rig):
    socket = await rig.phone()
    await socket.receive_json(timeout=2)
    await press(socket, 1, "Gameplay")
    await socket.send_json({"v": 1, "type": "press", "n": 1, "key": "scene:BRB"})  # again
    await press(socket, 4, "BRB")  # 2 and 3 never arrived
    assert rig.test.doubles == 1
    assert rig.test.missed == 2
    assert rig.fake.current_scene == "BRB"


async def test_a_stuck_screen_cannot_flood_obs(rig):
    socket = await rig.phone()
    await socket.receive_json(timeout=2)
    answers = [await press(socket, n, "Gameplay") for n in range(1, 31)]
    refused = [answer for answer in answers if not answer["ok"]]
    assert len(refused) == 30 - tap_speed.MAX_PRESSES_A_SECOND
    assert refused[0]["toast"].startswith("Too fast")


async def test_bad_presses_get_a_plain_no(rig):
    socket = await rig.phone()
    await socket.receive_json(timeout=2)
    assert (await press(socket, 1, "No such scene"))["toast"] == "That scene isn't in OBS."
    rig.fake.scenes.remove("Ending")  # deleted in OBS after we listed the scenes
    assert (await press(socket, 2, "Ending"))["toast"] == "OBS said no."


async def test_nonsense_messages_are_ignored_not_fatal(rig):
    socket = await rig.phone()
    await socket.receive_json(timeout=2)
    for nonsense in (
        {"v": 1, "type": "press", "n": "one", "key": "scene:BRB"},
        {"v": 1, "type": "press", "n": True, "key": "scene:BRB"},
        {"v": 1, "type": "press", "n": 1, "key": ["scene:BRB"]},
        {"v": 1, "type": "press", "n": 1, "key": "hotkey:ctrl+q"},
        {"v": 1, "type": "report", "n": [1], "ms": 5},
        {"v": 1, "type": "report", "n": 1, "ms": "fast"},
        {"v": 1, "type": "opened", "ms": -5},
        {"v": 2, "type": "press", "n": 1, "key": "scene:BRB"},
        {"v": 1, "type": "launch_missiles"},
    ):
        await socket.send_json(nonsense)
    await socket.send_str("not json at all")
    assert (await press(socket, 1, "BRB"))["ok"] is True
    assert rig.test.opened_ms is None


async def test_the_laptop_page_shows_the_code_but_only_to_the_laptop(rig, monkeypatch):
    page = await (await rig.client.get("/laptop")).text()
    assert "<svg" in page
    assert rig.test.code in page
    assert "192.168.1.23:8765" in page
    assert rig.test.token not in page  # the token is only inside the QR picture
    status = await (await rig.client.get("/laptop/status")).json()
    assert status == {"phones": 0, "count": 0, "goal": 3, "finished": False}

    monkeypatch.setattr(tap_speed, "is_this_computer", lambda _address: False)
    for path in ("/laptop", "/laptop/status", "/laptop.js"):
        assert (await rig.client.get(path)).status == 403


def test_the_estimate_splits_the_travel_time():
    assert Tap("BRB", True, obs_ms=10.0, round_trip_ms=50.0).tap_to_obs_ms == 30.0
    assert Tap("BRB", True, obs_ms=10.0, round_trip_ms=5.0).tap_to_obs_ms == 10.0  # clocks disagree
    assert Tap("BRB", True, obs_ms=10.0).tap_to_obs_ms is None


def test_qr_codes_are_small_enough_for_old_cameras():
    url = "http://192.168.100.123:8765/#t=" + "x" * 22
    assert tap_speed.qr_svg(url).startswith("<svg")
    assert len(tap_speed.qr_text(url).splitlines()) <= 25


async def test_the_whole_script_with_a_pretend_phone():
    """Run the script as the owner would, and tap from a pretend phone."""

    async def pretend_phone(token: str, port: int) -> None:
        origin = f"http://127.0.0.1:{port}"
        async with aiohttp.ClientSession() as session:
            async with session.ws_connect(f"{origin}/live", headers={"Origin": origin}) as socket:
                await socket.send_json({"v": 1, "type": "hello", "token": token, "ua": "pretend"})
                await socket.send_json({"v": 1, "type": "opened", "ms": 640})
                for n in range(1, 4):
                    scene = "Gameplay" if n % 2 else "BRB"
                    await press(socket, n, scene)
                    await socket.send_json({"v": 1, "type": "report", "n": n, "ms": 60.0})
                await asyncio.sleep(0.2)

    phones: list[asyncio.Task] = []

    def ready(test: TapTest, _url: str, port: int) -> None:
        phones.append(asyncio.ensure_future(pretend_phone(test.token, port)))

    said: list[str] = []
    args = tap_speed.parse_arguments(
        ["--fake-obs", "--taps", "3", "--label", "pytest", "--host", "127.0.0.1", "--port", "8931"]
    )
    opened: list[str] = []
    results = await tap_speed.run(args, say=said.append, open_browser=opened.append, ready=ready)
    await asyncio.gather(*phones)
    assert opened and opened[0].endswith("/laptop")
    assert results.get("Taps measured") == "3 of 3"
    assert results.get("Seconds for the page to open") == "0.6"
    assert results.get("Phone's browser") == "pretend"
    assert "Waiting for 3 taps" in "\n".join(said)
