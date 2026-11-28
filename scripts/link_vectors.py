"""Write tests/vectors/pairing.json: worked examples of the new link's pairing number and
sign-in proof (docs/rebuild-architecture.md, "The link"), from the spec alone.

    python scripts/link_vectors.py

Python's own hashlib and hmac compute them, so the Rust PC app and the Kotlin phone app
are each checked against an implementation that isn't theirs. tests/test_new_apps.py
fails if the file and this script disagree.
"""

import base64
import hashlib
import hmac
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VECTORS = ROOT / "tests" / "vectors" / "pairing.json"

COMMIT_LABEL = b"deck-pair-commit/1"
CODE_LABEL = b"deck-pair-code/1"
AUTH_LABEL = "deck-auth/1"


def b64(data: bytes) -> str:
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode("ascii")


def unb64(text: str) -> bytes:
    return base64.urlsafe_b64decode(text + "=" * (-len(text) % 4))


def commit(phone_nonce: bytes) -> str:
    """What the phone sends before it sees the PC's nonce."""
    return b64(hashlib.sha256(COMMIT_LABEL + phone_nonce).digest())


def code(fingerprint: bytes, phone_nonce: bytes, pc_nonce: bytes) -> str:
    """The six digits both screens show."""
    digest = hashlib.sha256(CODE_LABEL + fingerprint + phone_nonce + pc_nonce).digest()
    return f"{int.from_bytes(digest[:4], 'big') % 1_000_000:06d}"


def proof(secret: str, challenge: str, fingerprint: str) -> str:
    """How a paired phone signs in: the PC's challenge, signed with its secret."""
    text = f"{AUTH_LABEL}\n{challenge}\n{fingerprint}"
    return b64(hmac.new(unb64(secret), text.encode("utf-8"), hashlib.sha256).digest())


def _bytes(seed: int, count: int) -> bytes:
    """Fixed bytes for an example: easy to retype, never random."""
    return bytes((seed * 37 + i * 11) % 256 for i in range(count))


def vectors() -> dict:
    pairing = []
    for seed in range(1, 9):
        fingerprint = _bytes(seed, 32)
        phone_nonce = _bytes(seed + 50, 16)
        pc_nonce = _bytes(seed + 100, 16)
        pairing.append(
            {
                "fingerprint": b64(fingerprint),
                "phoneNonce": b64(phone_nonce),
                "pcNonce": b64(pc_nonce),
                "commit": commit(phone_nonce),
                "code": code(fingerprint, phone_nonce, pc_nonce),
            }
        )
    signing_in = []
    for seed in range(1, 5):
        secret = b64(_bytes(seed + 150, 32))
        challenge = b64(_bytes(seed + 200, 16))
        fingerprint = b64(_bytes(seed, 32))
        signing_in.append(
            {
                "secret": secret,
                "challenge": challenge,
                "fingerprint": fingerprint,
                "proof": proof(secret, challenge, fingerprint),
            }
        )
    return {
        "about": (
            "The new link's pairing number and sign-in proof, worked out by "
            "scripts/link_vectors.py from the spec in docs/rebuild-architecture.md. "
            "All values are base64url without padding."
        ),
        "pairing": pairing,
        "signIn": signing_in,
    }


def text() -> str:
    return json.dumps(vectors(), indent=2) + "\n"


if __name__ == "__main__":
    VECTORS.write_text(text(), encoding="utf-8", newline="\n")
    print(f"Wrote {VECTORS.relative_to(ROOT)}")
