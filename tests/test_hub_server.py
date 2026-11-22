"""The hub and the server, without a browser: the checks a phone page can't bypass."""

import asyncio
import json
import socket

import aiohttp
import pytest

from project_control.core.actions import FakeLaptop, LaptopActionError
from project_control.core.deckgen import build_deck, deck_from_obs, pick_brb
from project_control.core.hub import Hub
from project_control.core.settings import Action, Key, Page, Settings
from project_control.link.pairing import PairedPhones
from project_control.link.protocol import seal
from project_control.obs import ObsClient
from project_control.obs.fake import FakeObs
from project_control.system.laptop import OtherComputer, parse_keys
from project_control.web.server import Server

MIC = "Mic/Aux"


def free_port() -> int:
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


@pytest.fixture
async def fake():
    async with FakeObs() as server:
        yield server


@pytest.fixture
async def setup(fake: FakeObs, tmp_path):
    settings = build_deck(fake.scenes, mic=MIC, camera="Webcam", replay=True)
    hub = Hub(settings, FakeLaptop())
    phones = PairedPhones(tmp_path / "phones.json")
    server = Server(hub, phones)
    runner = await server.serve([], free_port())
    obs = ObsClient(fake.host, fake.port)
    await obs.connect()
    await hub.attach(obs)
    base = f"http://127.0.0.1:{server.port}"
    async with aiohttp.ClientSession() as http:
        yield hub, server, phones, http, base
    await obs.close()
    await runner.cleanup()


async def closed(ws) -> bool:
    """Read past any queued messages; True once the link closes."""
    while True:
        message = await ws.receive(timeout=3)
        if message.type in (aiohttp.WSMsgType.CLOSE, aiohttp.WSMsgType.CLOSED):
            return True


class Phone:
    """A pretend phone that signs like the real page."""

    def __init__(self, ws, secret: str):
        self.ws = ws
        self.secret = secret
        self.n = 0
        self.challenge = ""

    async def next_of(self, kind: str) -> dict:
        while True:
            message = await self.ws.receive_json(timeout=3)
            if message.get("type") == kind:
                return message

    async def send(self, **message) -> None:
        self.n += 1
        await self.ws.send_str(
            seal(self.secret, {"v": 1, "n": self.n, "c": self.challenge, **message})
        )


async def join(http, base, phones) -> Phone:
    phone = phones.add("Test")
    ws = await http.ws_connect(base + "/live", headers={"Origin": base})
    client = Phone(ws, phone.secret)
    client.challenge = (await client.next_of("hello"))["challenge"]
    await client.send(type="join", phone=phone.id)
    return client


# Hub through the live link


async def test_a_joined_phone_gets_deck_then_state(setup):
    hub, server, phones, http, base = setup
    phone = await join(http, base, phones)
    deck = await phone.next_of("deck")
    assert deck["app"] and deck["panic"] is True
    labels = [k["label"] for k in deck["pages"][0]["keys"]]
    assert labels[:2] == ["Starting soon", "Gameplay"]
    state = await phone.next_of("state")
    assert state["obs"] == "connected" and state["canUndo"] is False and "now" in state


async def test_the_deck_never_carries_what_a_laptop_key_runs(fake: FakeObs):
    settings = Settings.of((Page("P", (Key("Run", Action("app", {"path": "C:\\secret.exe"})),)),))
    message = Hub(settings, FakeLaptop()).deck_message()
    assert "secret.exe" not in json.dumps(message)


async def test_a_press_is_answered_with_its_number(setup, fake: FakeObs):
    hub, server, phones, http, base = setup
    phone = await join(http, base, phones)
    deck = await phone.next_of("deck")
    await phone.send(type="press", key="0.1", deck=deck["id"])
    ack = await phone.next_of("ack")
    assert ack == {"v": 1, "type": "ack", "n": 2, "ok": True, "toast": "Switched to Gameplay"}
    assert fake.current_scene == "Gameplay"


async def test_a_press_on_an_old_deck_is_refused(setup):
    hub, server, phones, http, base = setup
    phone = await join(http, base, phones)
    await phone.next_of("deck")
    await phone.send(type="press", key="0.1", deck="old")
    assert (await phone.next_of("ack"))["toast"] == "The deck changed. Try again."
    await phone.send(type="press", key="9.9", deck=hub.deck_id)
    assert (await phone.next_of("ack"))["toast"] == "That key isn't on the deck any more."


async def test_an_unsigned_press_closes_the_link(setup, fake: FakeObs):
    hub, server, phones, http, base = setup
    phone = await join(http, base, phones)
    await phone.next_of("deck")
    await phone.ws.send_str(json.dumps({"v": 1, "type": "press", "key": "0.1"}))
    refused = await phone.next_of("refused")
    assert refused["kind"] == "bad_signature"
    assert await closed(phone.ws)
    assert fake.current_scene == "Starting soon"


async def test_unknown_message_types_ask_for_an_update(setup):
    hub, server, phones, http, base = setup
    phone = await join(http, base, phones)
    await phone.send(type="teleport")
    assert "Update" in (await phone.next_of("ack"))["toast"]


async def test_mic_guard_answers(setup, fake: FakeObs):
    hub, server, phones, http, base = setup
    await fake.set_muted(MIC, True)
    phone = await join(http, base, phones)
    await phone.send(type="mic_guard", answer="unmute")
    assert (await phone.next_of("ack"))["ok"]
    assert not fake.muted[MIC]
    await phone.send(type="mic_guard", answer="meant_it")
    assert (await phone.next_of("ack"))["ok"]


async def test_laptop_keys_still_work_while_obs_is_closed(fake: FakeObs):
    settings = Settings.of((Page("P", (Key("Song", Action("media", {"key": "next"})),)),))
    laptop = FakeLaptop()
    hub = Hub(settings, laptop)
    assert (await hub.press(hub.deck_id, "0.0")).ok
    assert laptop.calls == [("media", "next")]
    assert (await hub.panic()).text.startswith("Panic has no steps")
    assert (await hub.mic()).text == "OBS is closed"


# Server walls


async def test_a_strange_host_name_is_refused(setup):
    hub, server, phones, http, base = setup
    async with http.get(base + "/", headers={"Host": "evil.example:80"}) as response:
        assert response.status == 403


async def test_a_web_page_from_elsewhere_cant_open_the_live_link(setup):
    hub, server, phones, http, base = setup
    with pytest.raises(aiohttp.WSServerHandshakeError):
        await http.ws_connect(base + "/live", headers={"Origin": "http://evil.example"})


async def test_pages_carry_strict_headers(setup):
    hub, server, phones, http, base = setup
    async with http.get(base + "/") as response:
        assert response.status == 200
        policy = response.headers["Content-Security-Policy"]
        assert "default-src 'self'" in policy and "frame-ancestors 'none'" in policy


async def test_setup_needs_the_token(setup):
    hub, server, phones, http, base = setup
    async with http.get(base + "/setup") as response:
        assert response.status == 403
    async with http.get(base + "/setup?t=wrong") as response:
        assert response.status == 403
    async with http.get(f"{base}/setup?t={server.token}") as response:
        assert response.status == 200
        assert "Pair a phone" in await response.text()


async def test_setup_forms_need_our_own_origin(setup):
    hub, server, phones, http, base = setup
    form = {"t": server.token, "name": "Sneaky"}
    async with http.post(
        base + "/setup/pair", data=form, headers={"Origin": "http://evil.example"}
    ) as r:
        assert r.status == 403
    assert phones.all() == []
    async with http.post(base + "/setup/pair", data=form, headers={"Origin": base}) as r:
        assert r.status == 200
        page = await r.text()
    assert "Don&#x27;t show this window on stream" in page or "Don't show" in page
    assert len(phones.all()) == 1


async def test_removing_a_phone_in_setup_closes_its_link(setup):
    hub, server, phones, http, base = setup
    phone = await join(http, base, phones)
    await phone.next_of("deck")
    phone_id = phones.all()[0].id
    form = {"t": server.token, "id": phone_id}
    async with http.post(
        base + "/setup/remove", data=form, headers={"Origin": base}, allow_redirects=False
    ) as r:
        assert r.status == 303
    assert await closed(phone.ws)
    assert phones.all() == []


async def test_typed_codes_lock_after_ten_wrong_tries(setup):
    hub, server, phones, http, base = setup
    code = server.new_code()
    wrong = "000000" if code != "000000" else "111111"
    for _ in range(10):
        assert server._code_matches(wrong) is not None
    assert "Too many" in server._code_matches(code)


async def test_a_code_works_once(setup):
    hub, server, phones, http, base = setup
    code = server.new_code()
    assert server._code_matches(code) is None
    assert server._code_matches(code) is not None


async def test_a_code_runs_out(fake: FakeObs, tmp_path):
    now = [0.0]
    server = Server(
        Hub(Settings(), FakeLaptop()), PairedPhones(tmp_path / "p.json"), clock=lambda: now[0]
    )
    code = server.new_code()
    now[0] = 301
    assert "no code" in server._code_matches(code)


# The first deck


async def test_the_first_deck_comes_from_obs(fake: FakeObs):
    async with ObsClient(fake.host, fake.port) as obs:
        settings = await deck_from_obs(obs)
    labels = [k.label for k in settings.pages[0].keys]
    assert labels == [
        "Starting soon",
        "Gameplay",
        "Just Chatting",
        "BRB",
        "Ending",
        "Cam",
    ]
    # Mic is always on the phone's bottom bar; Clip is pinned there.
    assert [k.label for k in settings.profile.bar] == ["Clip"]
    assert [s.do for s in settings.panic] == ["mute", "hide", "scene"]
    assert settings.panic[2].fields == {"name": "BRB", "transition": "cut"}


def test_brb_is_found_by_its_usual_names():
    assert pick_brb(["Game", "Be Right Back"]) == "Be Right Back"
    assert pick_brb(["Game", "Starting Soon"]) == "Starting Soon"
    assert pick_brb(["Game", "Chat"]) == ""


def test_a_deck_without_mic_cam_or_replay_has_scene_keys_only():
    settings = build_deck(["A", "B"], mic="", camera="", replay=False)
    assert [k.label for k in settings.pages[0].keys] == ["A", "B"]
    assert settings.panic == ()


def test_long_scene_names_are_shortened_for_the_label():
    settings = build_deck(["x" * 60], mic="", camera="", replay=False)
    key = settings.pages[0].keys[0]
    assert len(key.label) == 40 and key.action.fields["name"] == "x" * 60


# Shortcuts


@pytest.mark.parametrize(
    ("text", "codes"),
    [
        ("ctrl+shift+m", [0x11, 0x10, ord("M")]),
        ("Alt + F4", [0x12, 0x73]),
        ("f13", [0x7C]),
        ("ctrl+5", [0x11, ord("5")]),
        ("win+up", [0x5B, 0x26]),
    ],
)
def test_shortcuts_are_read(text, codes):
    assert parse_keys(text) == codes


@pytest.mark.parametrize("text", ["", "ctrl+", "ctrl+shift", "ctrl+ctrl+m", "ctrl+é", "hyper+m"])
def test_bad_shortcuts_are_explained(text):
    with pytest.raises(LaptopActionError):
        parse_keys(text)


async def test_other_computers_say_windows_only():
    with pytest.raises(LaptopActionError, match="Windows only"):
        await OtherComputer().play_sound("a.wav")
    with pytest.raises(LaptopActionError, match="https"):
        await OtherComputer().open_website("file:///etc/passwd")


def test_the_phone_page_stays_small():
    from project_control.web.server import PHONE_FILES, PHONE_PAGES

    total = sum((PHONE_FILES / name).stat().st_size for name, _ in PHONE_PAGES.values())
    assert total < 300_000, f"The phone page is {total} bytes; the limit is 300 KB"


async def test_the_app_starts_with_the_stand_in_and_keeps_its_deck_apart(tmp_path, monkeypatch):
    import asyncio

    from project_control import app

    monkeypatch.setattr(app, "data_folder", lambda: tmp_path)
    task = asyncio.create_task(
        app.main(
            [
                "--fake-obs",
                "--no-browser",
                "--no-shortcuts",
                "--host",
                "127.0.0.1",
                "--port",
                str(free_port()),
            ]
        )
    )
    settings = tmp_path / "stand-in" / "settings.json"
    for _ in range(100):
        if settings.exists():
            break
        await asyncio.sleep(0.05)
    task.cancel()
    try:
        await task
    except asyncio.CancelledError:
        pass
    assert settings.exists()
    assert not (tmp_path / "settings.json").exists()


# The OBS dock


async def test_the_dock_needs_the_key(setup):
    hub, server, phones, http, base = setup
    async with http.get(base + "/dock") as r:
        assert r.status == 403
    async with http.get(f"{base}/dock?t={server.token}") as r:
        assert r.status == 200 and "dockPanic" in await r.text()
    async with http.get(f"{base}/dock/state?t={server.token}") as r:
        state = await r.json()
    assert state["obs"] == "connected" and state["phones"] == 0 and state["alerts"] == []


async def test_dock_panic_and_undo(setup, fake: FakeObs):
    hub, server, phones, http, base = setup
    body = {"t": server.token, "what": "panic"}
    async with http.post(base + "/dock/do", json=body, headers={"Origin": base}) as r:
        assert (await r.json())["ok"]
    assert fake.muted[MIC] and fake.current_scene == "BRB"
    body["what"] = "undo"
    async with http.post(base + "/dock/do", json=body, headers={"Origin": base}) as r:
        assert (await r.json())["ok"]
    assert not fake.muted[MIC]


async def test_dock_actions_refuse_other_sites_and_wrong_keys(setup, fake: FakeObs):
    hub, server, phones, http, base = setup
    body = {"t": server.token, "what": "panic"}
    async with http.post(
        base + "/dock/do", json=body, headers={"Origin": "http://evil.example"}
    ) as r:
        assert r.status == 403
    async with http.post(base + "/dock/do", json={**body, "t": "x"}, headers={"Origin": base}) as r:
        assert r.status == 403
    assert not fake.muted[MIC]


def test_the_laptop_key_is_kept_between_runs(tmp_path):
    from project_control.app import laptop_token

    first = laptop_token(tmp_path)
    assert len(first) >= 20 and laptop_token(tmp_path) == first


def test_the_icon_file_is_a_real_ico():
    import struct

    from project_control.system.icon import ico_bytes

    data = ico_bytes((16, 32))
    reserved, kind, count = struct.unpack("<HHH", data[:6])
    assert (reserved, kind, count) == (0, 1, 2)
    width, height = data[6], data[7]
    assert (width, height) == (16, 16)


# The mic check


async def test_check_my_mic_sets_mic_guard_and_saves_it(fake: FakeObs, tmp_path):
    from project_control.app import EVENTS
    from project_control.core.settings import load, save

    path = tmp_path / "settings.json"
    hub = Hub(
        build_deck(fake.scenes, mic=MIC, camera="", replay=False),
        FakeLaptop(),
        save=lambda s: save(path, s),
    )
    server = Server(hub, PairedPhones(tmp_path / "p.json"))
    server.mic_seconds = 0.4
    runner = await server.serve([], free_port())
    base = f"http://127.0.0.1:{server.port}"
    obs = ObsClient(fake.host, fake.port, events=EVENTS)
    await obs.connect()
    await hub.attach(obs)
    fake.start_meters(0.02)
    try:
        async with aiohttp.ClientSession() as http:

            async def step(name: str) -> str:
                form = {"t": server.token, "step": name}
                async with http.post(base + "/setup/mic", data=form, headers={"Origin": base}) as r:
                    assert r.status == 200
                    return await r.text()

            assert "stay quiet" in await step("start")
            fake.levels[MIC] = 0.001  # -60 dB
            assert "Got the quiet room" in await step("quiet")
            fake.levels[MIC] = 0.3  # about -10 dB
            assert "Done" in await step("talk")
    finally:
        fake.stop_meters()
        await obs.close()
        await runner.cleanup()
    threshold = hub.settings.mic_guard.threshold_db
    assert -60 < threshold < -10
    assert hub.live.guard.detector.threshold_db == threshold
    assert load(path).settings.mic_guard.threshold_db == threshold


async def test_check_my_mic_says_when_the_voice_is_too_quiet(fake: FakeObs, tmp_path):
    from project_control.app import EVENTS

    hub = Hub(build_deck(fake.scenes, mic=MIC, camera="", replay=False), FakeLaptop())
    server = Server(hub, PairedPhones(tmp_path / "p.json"))
    server.mic_seconds = 0.3
    runner = await server.serve([], free_port())
    base = f"http://127.0.0.1:{server.port}"
    obs = ObsClient(fake.host, fake.port, events=EVENTS)
    await obs.connect()
    await hub.attach(obs)
    fake.levels[MIC] = 0.01
    fake.start_meters(0.02)
    try:
        async with aiohttp.ClientSession() as http:
            for name in ("quiet", "talk"):
                form = {"t": server.token, "step": name}
                async with http.post(base + "/setup/mic", data=form, headers={"Origin": base}) as r:
                    text = await r.text()
    finally:
        fake.stop_meters()
        await obs.close()
        await runner.cleanup()
    assert "only 0 dB above" in text and "Try again" in text
    assert hub.settings.mic_guard.threshold_db == -40.0


def test_a_second_start_sees_the_first(tmp_path):
    from project_control.app import claim_instance

    first = claim_instance(tmp_path)
    assert first is not None
    assert claim_instance(tmp_path) is None
    first.close()
    again = claim_instance(tmp_path)
    assert again is not None
    again.close()


async def test_a_second_start_opens_setup_and_stops(tmp_path, monkeypatch):
    from project_control import app

    opened = []
    monkeypatch.setattr("project_control.system.window.webbrowser.open", opened.append)
    (tmp_path / "window-url.txt").write_text("http://127.0.0.1:8765/app?t=abc\n")
    lock = app.claim_instance(tmp_path)
    await app.main(["--data", str(tmp_path), "--host", "127.0.0.1"])
    lock.close()
    assert opened == ["http://127.0.0.1:8765/app?t=abc"]


async def test_the_qr_code_uses_the_likeliest_wifi_address(tmp_path, monkeypatch):
    from aiohttp import web

    server = Server(Hub(Settings(), FakeLaptop()), PairedPhones(tmp_path / "p.json"))
    started = []

    async def fake_start(site):
        started.append(site._host)

    monkeypatch.setattr(web.TCPSite, "start", fake_start)
    runner = await server.serve(["192.168.1.23", "172.20.0.1"], free_port())
    assert server.phone_address.startswith("http://192.168.1.23:")
    assert started == ["127.0.0.1", "192.168.1.23", "172.20.0.1"]
    await runner.cleanup()


# The app window


async def test_the_app_window_needs_the_key_and_shows_the_name(setup):
    hub, server, phones, http, base = setup
    async with http.get(base + "/app") as r:
        assert r.status == 403
    async with http.get(f"{base}/app?t={server.token}") as r:
        page = await r.text()
    assert r.status == 200 and "{{APP_NAME}}" not in page and "desktop.js" in page
    for name in ("desktop.css", "desktop.js"):
        async with http.get(f"{base}/app/{name}") as r:
            assert r.status == 200
    async with http.get(f"{base}/app/../server.py") as r:
        assert r.status == 404
    async with http.get(base + "/favicon.ico") as r:
        assert r.status == 200 and (await r.read())[:4] == b"\x00\x00\x01\x00"


async def test_the_app_window_reads_everything_it_shows(setup):
    hub, server, phones, http, base = setup
    phones.add("Asus")
    async with http.get(f"{base}/api/state?t={server.token}") as r:
        data = await r.json()
    assert data["state"]["obs"] == "connected"
    assert [p["name"] for p in data["phones"]] == ["Asus"]
    assert data["deck"]["pages"][0]["keys"][0]["label"] == "Starting soon"
    assert data["micGuard"] == {"on": True, "thresholdDb": -40.0, "mic": MIC}
    assert data["dockUrl"].startswith("http://127.0.0.1:") and "secret" not in json.dumps(data)


async def test_the_app_window_buttons(setup, fake: FakeObs):
    hub, server, phones, http, base = setup

    async def do(**body):
        async with http.post(
            base + "/api/do", json={"t": server.token, **body}, headers={"Origin": base}
        ) as r:
            assert r.status == 200
            return await r.json()

    assert (await do(what="panic"))["ok"] and fake.muted[MIC]
    assert (await do(what="undo"))["ok"] and not fake.muted[MIC]
    paired = await do(what="pair", name="Asus")
    assert paired["qr"].startswith("<svg") or "<svg" in paired["qr"]
    assert len(phones.all()) == 1
    assert len((await do(what="code"))["code"]) == 6
    assert (await do(what="remove", id=phones.all()[0].id))["ok"] and phones.all() == []
    assert (await do(what="mic_guard_on", on=False))["ok"]
    assert hub.settings.mic_guard.on is False


async def test_the_app_window_refuses_other_sites(setup, fake: FakeObs):
    hub, server, phones, http, base = setup
    body = {"t": server.token, "what": "panic"}
    async with http.post(
        base + "/api/do", json=body, headers={"Origin": "http://evil.example"}
    ) as r:
        assert r.status == 403
    async with http.get(base + "/api/state?t=wrong") as r:
        assert r.status == 403
    assert not fake.muted[MIC]


def test_the_window_opens_edge_in_app_mode(tmp_path):
    from project_control.system.window import edge_command, find_edge

    edge_dir = tmp_path / "Microsoft" / "Edge" / "Application"
    edge_dir.mkdir(parents=True)
    (edge_dir / "msedge.exe").write_bytes(b"")
    found = find_edge({"ProgramFiles(x86)": str(tmp_path)})
    assert found == edge_dir / "msedge.exe"
    assert find_edge({}) is None
    command = edge_command(found, "http://127.0.0.1:8765/app?t=x", tmp_path / "window")
    assert "--app=http://127.0.0.1:8765/app?t=x" in command
    assert any(part.startswith("--user-data-dir=") for part in command)


async def test_start_over_keeps_a_copy_and_can_forget_phones(setup, tmp_path):
    hub, server, phones, http, base = setup
    server.data_folder = tmp_path / "data"
    phones.add("Asus")
    before = hub.settings
    async with http.post(
        base + "/api/do",
        json={"t": server.token, "what": "start_over", "phones": True, "counts": True},
        headers={"Origin": base},
    ) as r:
        answer = await r.json()
    assert answer["ok"] and "copy of your old settings" in answer["text"]
    assert hub.settings == Settings()  # a new install: the first question comes back
    assert phones.all() == []
    copies = list((tmp_path / "data" / "before-start-over").glob("settings *.json"))
    assert len(copies) == 1
    assert json.loads(copies[0].read_text())["profiles"] == before.to_dict()["profiles"]


async def test_obs_can_be_turned_off_for_a_work_only_deck(setup):
    hub, server, phones, http, base = setup
    async with http.post(
        base + "/api/do",
        json={"t": server.token, "what": "use_obs", "on": False},
        headers={"Origin": base},
    ) as r:
        assert (await r.json())["ok"]
    assert hub.settings.use_obs is False and hub.uses_obs is False
    async with http.get(f"{base}/api/state?t={server.token}") as r:
        data = await r.json()
    assert data["settings"]["useObs"] is False and data["deck"]["usesObs"] is False


async def test_a_key_is_tried_from_the_editor_before_saving():
    laptop = FakeLaptop()
    hub = Hub(Settings(), laptop)
    outcome = await hub.try_key({"label": "Next", "action": {"do": "media", "key": "next"}})
    assert outcome.ok and laptop.calls == [("media", "next")]
    assert not (await hub.try_key({"label": "X", "action": {"do": "nope"}})).ok
    folder = {"label": "F", "folder": [{"name": "In", "keys": []}]}
    assert "folder" in (await hub.try_key(folder)).text
    assert hub.usage.counts == {}  # trying isn't using


def test_your_name_and_colour_reach_every_phone():
    hub = Hub(Settings(), FakeLaptop())
    assert hub.set_me("  Sanket   Sawant ", "pink").text == "Hi, Sanket Sawant!"
    assert hub.deck_message()["me"] == {"name": "Sanket Sawant", "color": "pink"}
    from project_control.core.settings import parse

    again = parse(hub.settings.to_dict())
    assert (again.me_name, again.me_color) == ("Sanket Sawant", "pink")
    assert hub.set_me("", "pink").text == "Your name is cleared"
    assert "me" not in hub.settings.to_dict()
    hub.set_me("X", "rainbow")
    assert hub.settings.me_color == ""  # only the colours the app knows


# Errors never leave a tap or a click without an answer


async def test_a_bug_while_handling_a_tap_still_answers_the_phone(setup, monkeypatch):
    hub, server, phones, http, base = setup
    phone = await join(http, base, phones)
    await phone.next_of("deck")

    async def broken(*args, **kwargs):
        raise RuntimeError("a bug")

    monkeypatch.setattr(hub, "panic", broken)
    await phone.send(type="panic")
    ack = await phone.next_of("ack")
    assert ack["n"] == phone.n and ack["ok"] is False and "didn't work" in ack["toast"]
    # the link stays up: the next tap still works
    monkeypatch.undo()
    await phone.send(type="undo")
    assert (await phone.next_of("ack"))["n"] == phone.n


async def test_a_bug_behind_the_window_answers_with_words_not_silence(setup, monkeypatch):
    hub, server, phones, http, base = setup

    async def broken(*args, **kwargs):
        raise RuntimeError("a bug")

    monkeypatch.setattr(hub, "panic", broken)
    async with http.post(
        base + "/api/do", json={"t": server.token, "what": "panic"}, headers={"Origin": base}
    ) as r:
        answer = await r.json()
    assert r.status == 500 and answer["ok"] is False and "went wrong" in answer["text"]
    # the secret key is still required: a bug answer never skips the checks
    async with http.post(
        base + "/api/do", json={"t": "wrong", "what": "panic"}, headers={"Origin": base}
    ) as r:
        assert r.status == 403


async def test_a_flood_of_links_is_turned_away_and_real_phones_still_join(setup, monkeypatch):
    from project_control.web import phone_link

    hub, server, phones, http, base = setup
    monkeypatch.setattr(phone_link, "MAX_LINKS", 3)
    held = [await http.ws_connect(base + "/live", headers={"Origin": base}) for _ in range(3)]
    with pytest.raises(aiohttp.WSServerHandshakeError) as refused:
        await http.ws_connect(base + "/live", headers={"Origin": base})
    assert refused.value.status == 503
    for link in held:
        await link.close()
    await asyncio.sleep(0.05)
    phone = await join(http, base, phones)  # room again once they've gone
    assert (await phone.next_of("deck"))["type"] == "deck"
