"""The messages between the phone and the laptop, and the checks on every one the phone sends.

The phone signs each message with the secret it got at pairing and numbers it. The
laptop refuses anything unsigned, signed with the wrong secret, copied from an earlier
connection, replayed, or sent faster than a person can tap.

On the wire, a phone message is an envelope holding the message as text:

    {"m": "{\"v\":1,\"type\":\"press\",\"n\":41,\"c\":\"…\",\"key\":\"main.4\"}", "sig": "…"}

`sig` is HMAC-SHA256 of `m`'s exact characters (UTF-8), in base64url. Signing the text
rather than the parsed fields means the phone's JavaScript and this Python never have
to agree on key order or number formatting. The phone side is `phone/sign.js`.

Each connection starts with the laptop sending a fresh random `challenge`. Every phone
message carries it as `c`, and `n` must rise within the connection, so a message
recorded on the Wi-Fi is useless both later in the same connection and in any other.
Messages from the laptop to the phone are not signed: see "Honest limit" in
docs/architecture.md.
"""

import base64
import binascii
import hashlib
import hmac
import json
import secrets
import time
from collections import deque
from collections.abc import Callable
from typing import Any

VERSION = 1
MAX_MESSAGE_BYTES = 4096  # a press is under 200; anything this big is not from our page
MAX_PRESSES_PER_SECOND = 20
SECRET_BYTES = 32


def new_secret() -> str:
    """A pairing secret, as base64url text. It reaches the phone only inside the QR code."""
    return _b64(secrets.token_bytes(SECRET_BYTES))


def new_phone_id() -> str:
    """A short name for one paired phone. Not secret."""
    return secrets.token_urlsafe(9)


def new_challenge() -> str:
    return secrets.token_urlsafe(18)


def sign(secret: str, text: str) -> str:
    """The signature the phone puts on a message's text."""
    digest = hmac.new(_unb64(secret), text.encode("utf-8"), hashlib.sha256).digest()
    return _b64(digest)


def seal(secret: str, message: dict[str, Any]) -> str:
    """Wrap and sign a message the way the phone does. Used by tests and the stand-in phone."""
    text = json.dumps(message, separators=(",", ":"), ensure_ascii=False)
    return json.dumps({"m": text, "sig": sign(secret, text)}, ensure_ascii=False)


class Refused(Exception):
    """A phone message we won't act on. `reason` is plain English for the phone to show.

    `fatal` means close the connection: the sender is not a phone we trust, or not our page.
    """

    def __init__(self, kind: str, reason: str, *, fatal: bool = True, n: int | None = None):
        super().__init__(reason)
        self.kind = kind
        self.reason = reason
        self.fatal = fatal
        self.n = n

    def message(self) -> dict[str, Any]:
        """What to send back to the phone."""
        reply: dict[str, Any] = {"v": VERSION, "type": "refused", "kind": self.kind}
        reply["text"] = self.reason
        if self.n is not None:
            reply["n"] = self.n
        return reply


SecretLookup = Callable[[str], str | None]


class PhoneLink:
    """The laptop's side of one WebSocket connection with one phone.

    Send `hello()` when the connection opens, then pass every text the phone sends to
    `open()`. It returns the checked message, or raises Refused.
    """

    def __init__(
        self,
        secret_for: SecretLookup,
        *,
        clock: Callable[[], float] = time.monotonic,
        max_per_second: int = MAX_PRESSES_PER_SECOND,
    ):
        self._secret_for = secret_for
        self._clock = clock
        self._max_per_second = max_per_second
        self.challenge = new_challenge()
        self.phone_id: str | None = None
        self._secret: str | None = None
        self._last_n = 0
        self._presses: deque[float] = deque()

    def hello(self) -> dict[str, Any]:
        return {"v": VERSION, "type": "hello", "challenge": self.challenge}

    def open(self, raw: str | bytes) -> dict[str, Any]:
        """Check one message from the phone and return it. Raises Refused."""
        text, signature = _unwrap(raw)
        message = _parse_inner(text)

        if self._secret is None:
            phone_id = message.get("phone")
            if message.get("type") != "join" or not isinstance(phone_id, str):
                raise Refused("not_joined", "Pair this phone with the laptop first.")
            secret = self._secret_for(phone_id)
            if secret is None:
                raise Refused(
                    "unknown_phone",
                    "The laptop doesn't know this phone any more. Scan the QR code again.",
                )
        else:
            secret = self._secret

        if not hmac.compare_digest(sign(secret, text), signature):
            raise Refused("bad_signature", "This message wasn't signed by a paired phone.")

        version = message.get("v")
        if version != VERSION:
            newer = isinstance(version, int) and version > VERSION
            raise Refused(
                "version",
                "Update your laptop app." if newer else "Reload the page, or update the app.",
            )
        if message.get("c") != self.challenge:
            raise Refused("replay", "This message belongs to an earlier connection.")
        n = message.get("n")
        if not isinstance(n, int) or isinstance(n, bool) or n <= self._last_n:
            raise Refused("replay", "This message was already used.")
        self._last_n = n

        if self._secret is None:
            self._secret = secret
            self.phone_id = message["phone"]
            return message

        if message.get("type") == "join":
            raise Refused("joined", "This phone is already connected.", n=n)
        if message.get("type") == "press":
            self._count_press(n)
        return message

    def _count_press(self, n: int) -> None:
        now = self._clock()
        while self._presses and self._presses[0] <= now - 1.0:
            self._presses.popleft()
        if len(self._presses) >= self._max_per_second:
            raise Refused("too_fast", "Too many taps at once. Try again.", fatal=False, n=n)
        self._presses.append(now)


def _unwrap(raw: str | bytes) -> tuple[str, str]:
    if isinstance(raw, bytes):
        try:
            raw = raw.decode("utf-8")
        except UnicodeDecodeError as error:
            raise Refused("malformed", "The laptop couldn't read that message.") from error
    if len(raw.encode("utf-8")) > MAX_MESSAGE_BYTES:
        raise Refused("malformed", "That message was too big.")
    try:
        envelope = json.loads(raw)
    except ValueError as error:
        raise Refused("malformed", "The laptop couldn't read that message.") from error
    if not isinstance(envelope, dict):
        raise Refused("malformed", "The laptop couldn't read that message.")
    text, signature = envelope.get("m"), envelope.get("sig")
    if not isinstance(text, str) or not isinstance(signature, str):
        raise Refused("bad_signature", "This message wasn't signed by a paired phone.")
    return text, signature


def _parse_inner(text: str) -> dict[str, Any]:
    try:
        message = json.loads(text)
    except ValueError as error:
        raise Refused("malformed", "The laptop couldn't read that message.") from error
    if not isinstance(message, dict) or not isinstance(message.get("type"), str):
        raise Refused("malformed", "The laptop couldn't read that message.")
    return message


def _b64(data: bytes) -> str:
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode("ascii")


def _unb64(text: str) -> bytes:
    try:
        return base64.urlsafe_b64decode(text + "=" * (-len(text) % 4))
    except (binascii.Error, ValueError) as error:
        raise ValueError("A pairing secret must be base64url text.") from error
