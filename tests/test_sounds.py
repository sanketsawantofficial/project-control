"""The sound board: the person's own sounds, kept on the laptop, played into OBS."""

from project_control.core.actions import FakeLaptop
from project_control.core.hub import Hub
from project_control.core.settings import Settings
from project_control.core.sounds import (
    MONITOR_AND_OUTPUT,
    RESTART,
    SOURCE_NAME,
    SoundLibrary,
)
from project_control.obs.client import ObsClient
from project_control.obs.fake import FakeObs

WAV = b"RIFF....WAVEfmt "


def test_the_library_keeps_files_on_this_laptop(tmp_path):
    library = SoundLibrary(tmp_path / "sounds")
    horn = library.add("", "air_horn.mp3", b"ID3 horn")
    assert horn.name == "air horn" and horn.file.endswith(".mp3")
    assert (tmp_path / "sounds" / horn.file).read_bytes() == b"ID3 horn"
    laugh = library.add("Laugh", "laugh.wav", WAV)
    assert library.change(laugh.id, name="Big laugh", volume=150).volume == 100
    assert library.move(laugh.id, 0) and [s.name for s in library.sounds] == [
        "Big laugh",
        "air horn",
    ]
    again = SoundLibrary(tmp_path / "sounds")
    assert [(s.name, s.volume) for s in again.sounds] == [("Big laugh", 100), ("air horn", 100)]
    assert library.delete(horn.id) and not (tmp_path / "sounds" / horn.file).exists()
    assert horn.info() == {"id": horn.id, "name": "air horn"}  # never a path for a phone


def test_only_sound_files_and_not_too_big(tmp_path):
    library = SoundLibrary(tmp_path / "sounds")
    for name, data, words in (
        ("virus.exe", b"MZ", "MP3"),
        ("empty.mp3", b"", "empty"),
        ("huge.mp3", b"x" * (15 * 1024 * 1024 + 1), "too big"),
    ):
        try:
            library.add("", name, data)
        except ValueError as error:
            assert words in str(error)
        else:
            raise AssertionError(name)


async def test_a_sound_plays_into_obs_in_the_scene_on_air(tmp_path):
    from project_control.app import EVENTS

    hub = Hub(Settings(), FakeLaptop())
    hub.use_sound_library(SoundLibrary(tmp_path / "sounds"))
    horn = hub.sounds.add("Horn", "horn.mp3", b"ID3")
    async with FakeObs() as fake:
        async with ObsClient(fake.host, fake.port, events=EVENTS) as client:
            await hub.attach(client)
            assert (await hub.play_sound(horn.id)).text == "Playing Horn"
            scene = fake.current_scene
            assert SOURCE_NAME in fake.items[scene]  # made once, in the scene on air
            assert fake.monitor_types[SOURCE_NAME] == MONITOR_AND_OUTPUT  # you hear it too
            assert fake.media_actions[-1] == (SOURCE_NAME, str(hub.sounds.path(horn)), RESTART)
            other = next(s for s in fake.scenes if s != scene)
            await fake.set_scene(other)
            hub.sounds.change(horn.id, volume=50)
            assert (await hub.play_sound(horn.id)).ok
            assert SOURCE_NAME in fake.items[other]  # follows you to the next scene
            assert round(fake.volumes[SOURCE_NAME]) == -6  # half volume
            assert (await hub.sound_player.stop()).text == "Sounds stopped"
    assert hub.laptop.calls == []  # never on the speakers while OBS can play it


async def test_without_obs_or_by_choice_it_plays_on_the_laptop(tmp_path):
    from dataclasses import replace

    hub = Hub(Settings(), FakeLaptop())
    hub.use_sound_library(SoundLibrary(tmp_path / "sounds"))
    horn = hub.sounds.add("Horn", "horn.mp3", b"ID3")
    outcome = await hub.play_sound(horn.id)
    assert outcome.text == "Playing Horn on this laptop"
    assert hub.laptop.calls == [("play_sound", str(hub.sounds.path(horn)))]
    hub.change_settings(replace(hub.settings, sounds_on_laptop=True))
    assert hub.settings.to_dict()["soundsOnLaptop"] is True
    assert not (await hub.play_sound("gone")).ok


async def test_phones_get_the_list_and_play_by_id(tmp_path):
    hub = Hub(Settings(), FakeLaptop())
    hub.use_sound_library(SoundLibrary(tmp_path / "sounds"))
    horn = hub.sounds.add("Horn", "horn.mp3", b"ID3")
    assert hub.deck_message()["sounds"] == [{"id": horn.id, "name": "Horn"}]
    answer = await hub.handle({"type": "sound", "n": 1, "id": horn.id})
    assert answer["ok"] and answer["toast"] == "Playing Horn on this laptop"


def test_volumes_move_in_steps_of_five_and_the_master_is_kept(tmp_path):
    library = SoundLibrary(tmp_path / "sounds")
    horn = library.add("Horn", "horn.mp3", b"ID3")
    assert library.change(horn.id, volume=72).volume == 70
    assert library.change(horn.id, volume=-3).volume == 0
    assert library.change(horn.id, volume="nope").volume == 0  # left as it was
    assert library.set_master(83) == 85 and library.set_master("loud") is None
    library.change(horn.id, volume=80)
    assert abs(library.loudness(library.get(horn.id)) - 0.8 * 0.85) < 1e-9
    again = SoundLibrary(tmp_path / "sounds")
    assert again.master == 85 and again.sounds[0].volume == 80


async def test_the_master_changes_a_sound_playing_in_obs_at_once(tmp_path):
    from project_control.app import EVENTS

    hub = Hub(Settings(), FakeLaptop())
    hub.use_sound_library(SoundLibrary(tmp_path / "sounds"))
    horn = hub.sounds.add("Horn", "horn.mp3", b"ID3")
    async with FakeObs() as fake:
        async with ObsClient(fake.host, fake.port, events=EVENTS) as client:
            await hub.attach(client)
            await hub.sound_player.master_changed()  # nothing played yet: nothing to do
            assert (await hub.play_sound(horn.id)).ok
            assert round(fake.volumes[SOURCE_NAME]) == 0  # 100% of 100%
            hub.sounds.set_master(50)
            await hub.sound_player.master_changed()
            assert round(fake.volumes[SOURCE_NAME]) == -6  # half


async def test_a_finished_sound_never_plays_again_when_obs_starts(tmp_path):
    import asyncio

    from project_control.app import EVENTS
    from project_control.obs.client import Events

    hub = Hub(Settings(), FakeLaptop())
    hub.use_sound_library(SoundLibrary(tmp_path / "sounds"))
    horn = hub.sounds.add("Horn", "horn.mp3", b"ID3")
    async with FakeObs() as fake:
        async with ObsClient(fake.host, fake.port, events=EVENTS) as client:
            await hub.attach(client)
            assert (await hub.play_sound(horn.id)).ok
            assert fake.input_settings[SOURCE_NAME]["local_file"]  # playing now
            await fake.end_media(SOURCE_NAME)
            for _ in range(50):
                await asyncio.sleep(0.01)
                if not fake.input_settings[SOURCE_NAME]["local_file"]:
                    break
            assert fake.input_settings[SOURCE_NAME]["local_file"] == ""  # OBS loads nothing
            assert (await hub.play_sound(horn.id)).ok  # and the next tap still plays
            assert fake.input_settings[SOURCE_NAME]["local_file"] == str(hub.sounds.path(horn))
            # An old sound's "ended" arriving after a new tap never cuts the new sound
            await fake.emit(
                "MediaInputPlaybackEnded", {"inputName": SOURCE_NAME}, Events.MEDIA_INPUTS
            )
            await asyncio.sleep(0.1)
            assert fake.input_settings[SOURCE_NAME]["local_file"] == str(hub.sounds.path(horn))
            assert (await hub.sound_player.stop()).ok
            assert fake.input_settings[SOURCE_NAME]["local_file"] == ""  # Stop empties it too
