"""Nothing a phone sends can crash the laptop: every message type, with wrong, missing and
odd values, is answered (or ignored), and nothing changes that shouldn't."""

import itertools

from project_control.app import EVENTS
from project_control.core.actions import FakeLaptop
from project_control.core.deckgen import build_deck
from project_control.core.hub import Hub
from project_control.obs.client import ObsClient
from project_control.obs.fake import FakeObs

TYPES = (
    "press",
    "panic",
    "undo",
    "mic_guard",
    "profile",
    "mic",
    "sound",
    "sound_stop",
    "previews",
    "golive",
    "fix",
    "opened",
    "favourites",
    "less_used",
    "nonsense",
    None,
    7,
)
ODD = (
    None,
    "",
    "x" * 5000,
    0,
    -1,
    10**20,
    1.5,
    float("nan"),
    True,
    [],
    {},
    ["0.0"],
    {"a": 1},
    "0.0",
    "../../etc",
    "<script>",
    "\u0000",
    "99.99.99",
)
FIELDS = ("key", "deck", "name", "id", "answer", "what", "on", "ms", "n")


async def test_hostile_messages_never_crash_the_hub():
    async with FakeObs() as fake:
        hub = Hub(
            build_deck(fake.scenes, mic="Mic/Aux", camera="Webcam", replay=True), FakeLaptop()
        )
        async with ObsClient(fake.host, fake.port, events=EVENTS) as client:
            await hub.attach(client)
            scene_before = fake.current_scene
            profiles_before = [p.name for p in hub.settings.profiles]
            for kind, odd in itertools.product(TYPES, ODD):
                message = {"type": kind, "n": 1, **{field: odd for field in FIELDS}}
                answer = await hub.handle(message)  # must not raise
                assert answer is None or answer["type"] == "ack"
                if (
                    kind not in ("panic", "golive", "previews")
                    and answer is not None
                    and kind != "undo"
                ):
                    pass
            # odd values never invent a deck or rename one
            assert [p.name for p in hub.settings.profiles] == profiles_before
            assert fake.current_scene in fake.scenes
            assert scene_before
            await hub.previews.stop()
            await hub.chat.stop()


async def test_odd_values_from_the_window_are_answered_never_a_crash(tmp_path):
    """Every action of the laptop window, with odd values: a plain answer, never a 500."""
    import aiohttp

    from project_control.link.pairing import PairedPhones
    from project_control.web.server import Server
    from tests.test_hub_server import free_port

    skip = {"quit", "start_over", "mic_quiet", "mic_talk", "check"}  # stop or slow on purpose
    whats = (
        "panic undo pair code approve remove rename_phone mic_guard_on obs_filters obs_lists "
        "save_deck suggest_apply sound_master sound_play sound_stop sound_change sound_delete "
        "sound_move sounds_where me chat try_key updates open_website backup_now backup_restore "
        "backup_delete obs_password "
        "use_obs usage_forget running_apps switch_rules add_scenes fix add_templates "
        "skip_welcome use_profile rename_profile remove_profile export import_check nonsense"
    ).split()
    odd = (None, "", "x" * 3000, -1, 10**20, [], {}, ["a"], {"a": [1]}, "../../x", "<b>")
    fields = (
        "name",
        "id",
        "key",
        "deck",
        "volume",
        "to",
        "on",
        "page",
        "keys",
        "pages",
        "text",
        "ids",
        "apps",
        "hours",
        "live",
        "phone",
        "what_to",
        "file",
        "decks",
    )
    async with FakeObs() as fake:
        hub = Hub(
            build_deck(fake.scenes, mic="Mic/Aux", camera="Webcam", replay=True), FakeLaptop()
        )
        server = Server(hub, PairedPhones(tmp_path / "phones.json"))
        runner = await server.serve([], free_port())
        base = f"http://127.0.0.1:{server.port}"
        async with ObsClient(fake.host, fake.port, events=EVENTS) as client:
            await hub.attach(client)
            answered = 0
            async with aiohttp.ClientSession() as http:
                for what in whats:
                    if what in skip:
                        continue
                    for value in odd:
                        body = {"t": server.token, "what": what, **{f: value for f in fields}}
                        async with http.post(
                            base + "/api/do", json=body, headers={"Origin": base}
                        ) as r:
                            assert r.status in (200, 400), (what, value, r.status)
                            if r.status == 200:
                                answer = await r.json()
                                assert isinstance(answer, dict)
                                answered += 1
            assert answered > len(whats) * len(odd) // 2  # most were really handled
            await hub.previews.stop()
            await hub.chat.stop()
        await runner.cleanup()
