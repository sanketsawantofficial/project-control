import json

import pytest

from project_control.link import protocol
from project_control.link.protocol import PhoneLink, Refused, new_secret, seal

PHONE = "phone-1"


class Clock:
    def __init__(self) -> None:
        self.now = 100.0

    def __call__(self) -> float:
        return self.now


@pytest.fixture
def secret() -> str:
    return new_secret()


@pytest.fixture
def clock() -> Clock:
    return Clock()


@pytest.fixture
def link(secret: str, clock: Clock) -> PhoneLink:
    return PhoneLink({PHONE: secret}.get, clock=clock)


def join(link: PhoneLink, secret: str, n: int = 1) -> dict:
    return link.open(
        seal(secret, {"v": 1, "type": "join", "phone": PHONE, "n": n, "c": link.challenge})
    )


def press(link: PhoneLink, secret: str, n: int, **extra) -> dict:
    message = {"v": 1, "type": "press", "n": n, "c": link.challenge, "key": "main.1", **extra}
    return link.open(seal(secret, message))


def refused(call) -> Refused:
    with pytest.raises(Refused) as caught:
        call()
    return caught.value


def test_hello_carries_a_fresh_challenge(link: PhoneLink, secret: str):
    other = PhoneLink({PHONE: secret}.get)
    assert link.hello() == {"v": 1, "type": "hello", "challenge": link.challenge}
    assert len(link.challenge) >= 20
    assert other.challenge != link.challenge


def test_a_paired_phone_joins_and_presses(link: PhoneLink, secret: str):
    assert join(link, secret)["type"] == "join"
    assert link.phone_id == PHONE
    assert press(link, secret, 2)["key"] == "main.1"
    assert press(link, secret, 7)["n"] == 7  # gaps are fine; only going back isn't


def test_the_first_message_must_be_a_join(link: PhoneLink, secret: str):
    error = refused(lambda: press(link, secret, 1))
    assert error.kind == "not_joined" and error.fatal


def test_an_unknown_phone_is_told_to_scan_again(link: PhoneLink, secret: str):
    message = {"v": 1, "type": "join", "phone": "stranger", "n": 1, "c": link.challenge}
    error = refused(lambda: link.open(seal(secret, message)))
    assert error.kind == "unknown_phone"
    assert "QR code" in error.reason


def test_the_wrong_secret_is_refused(link: PhoneLink, secret: str):
    error = refused(lambda: join(link, new_secret()))
    assert error.kind == "bad_signature" and error.fatal
    assert link.phone_id is None


def test_a_changed_message_is_refused(link: PhoneLink, secret: str):
    join(link, secret)
    envelope = json.loads(
        seal(secret, {"v": 1, "type": "press", "n": 2, "c": link.challenge, "key": "main.1"})
    )
    envelope["m"] = envelope["m"].replace("main.1", "main.9")
    assert refused(lambda: link.open(json.dumps(envelope))).kind == "bad_signature"


def test_after_joining_the_phone_cant_switch_secrets(link: PhoneLink, secret: str):
    join(link, secret)
    assert refused(lambda: press(link, new_secret(), 2)).kind == "bad_signature"


def test_a_replayed_message_is_refused(link: PhoneLink, secret: str):
    join(link, secret)
    sealed = seal(secret, {"v": 1, "type": "press", "n": 2, "c": link.challenge, "key": "main.1"})
    link.open(sealed)
    assert refused(lambda: link.open(sealed)).kind == "replay"
    assert refused(lambda: press(link, secret, 2)).kind == "replay"
    assert refused(lambda: press(link, secret, 1)).kind == "replay"


def test_a_message_from_another_connection_is_refused(secret: str):
    first = PhoneLink({PHONE: secret}.get)
    join(first, secret)
    recorded = seal(
        secret, {"v": 1, "type": "press", "n": 2, "c": first.challenge, "key": "main.1"}
    )
    second = PhoneLink({PHONE: secret}.get)
    join(second, secret)
    assert refused(lambda: second.open(recorded)).kind == "replay"


@pytest.mark.parametrize("n", ["2", 2.5, True, None, -1, 0])
def test_n_must_be_a_rising_whole_number(link: PhoneLink, secret: str, n):
    join(link, secret)
    message = {"v": 1, "type": "press", "c": link.challenge, "key": "main.1"}
    if n is not None:
        message["n"] = n
    assert refused(lambda: link.open(seal(secret, message))).kind == "replay"


def test_a_second_join_is_refused_without_closing(link: PhoneLink, secret: str):
    join(link, secret)
    error = refused(lambda: join(link, secret, n=2))
    assert error.kind == "joined"


@pytest.mark.parametrize(("version", "reason"), [(2, "Update your laptop app."), (0, "Reload")])
def test_a_version_mismatch_says_what_to_update(link: PhoneLink, secret: str, version, reason):
    message = {"v": version, "type": "join", "phone": PHONE, "n": 1, "c": link.challenge}
    error = refused(lambda: link.open(seal(secret, message)))
    assert error.kind == "version"
    assert error.reason.startswith(reason)


def test_presses_are_capped_at_twenty_a_second(link: PhoneLink, secret: str, clock: Clock):
    join(link, secret)
    for n in range(2, 22):
        press(link, secret, n)
        clock.now += 0.01
    error = refused(lambda: press(link, secret, 22))
    assert error.kind == "too_fast" and not error.fatal
    assert error.message() == {
        "v": 1,
        "type": "refused",
        "kind": "too_fast",
        "text": error.reason,
        "n": 22,
    }
    clock.now += 1.0
    assert press(link, secret, 23)["n"] == 23


def test_other_messages_dont_count_as_presses(link: PhoneLink, secret: str):
    join(link, secret)
    for n in range(2, 40):
        message = {"v": 1, "type": "opened", "n": n, "c": link.challenge}
        link.open(seal(secret, message))


@pytest.mark.parametrize(
    "raw",
    [
        "not json",
        "[]",
        '"text"',
        b"\xff\xfe",
        json.dumps({"m": "{}", "sig": "x"}),
        json.dumps({"m": "[1]", "sig": "x"}),
        json.dumps({"m": "nope", "sig": "x"}),
    ],
)
def test_unreadable_messages_are_refused(link: PhoneLink, raw):
    assert refused(lambda: link.open(raw)).kind == "malformed"


@pytest.mark.parametrize("envelope", [{"m": 1, "sig": "x"}, {"m": "{}"}, {"sig": "x"}])
def test_an_unsigned_envelope_is_refused(link: PhoneLink, envelope):
    assert refused(lambda: link.open(json.dumps(envelope))).kind == "bad_signature"


def test_a_huge_message_is_refused_before_it_is_read(link: PhoneLink, secret: str):
    join(link, secret)
    big = "x" * protocol.MAX_MESSAGE_BYTES
    assert refused(lambda: press(link, secret, 2, label=big)).kind == "malformed"


def test_text_in_any_language_signs_and_checks(link: PhoneLink, secret: str):
    join(link, secret)
    assert press(link, secret, 2, label="गेमप्ले 🎮")["label"] == "गेमप्ले 🎮"


def test_secrets_are_long_and_url_safe():
    secret = new_secret()
    assert len(protocol._unb64(secret)) == 32
    assert set(secret) <= set("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_")
    assert new_secret() != secret
