"""The phone's signing code (JavaScript) must agree with the laptop's checks (Python).

Runs phone/sign.js in Node. Skipped where Node isn't installed; GitHub's runners have it.
"""

import hashlib
import json
import shutil
import subprocess
from pathlib import Path

import pytest

from project_control.link.protocol import PhoneLink, new_secret, sign

SIGN_JS = Path(__file__).resolve().parent.parent / "project_control" / "ui" / "phone" / "sign.js"
NODE = shutil.which("node")

pytestmark = pytest.mark.skipif(NODE is None, reason="Node isn't installed")


def run_js(expression: str, *args: object) -> object:
    """Evaluate `expression` with PhoneSign loaded and the JSON args as `args`. Returns its JSON."""
    script = (
        f"const PhoneSign = require({json.dumps(str(SIGN_JS))});"
        "const args = JSON.parse(require('fs').readFileSync(0, 'utf8'));"
        f"process.stdout.write(JSON.stringify({expression}));"
    )
    result = subprocess.run(
        [NODE, "-e", script],
        input=json.dumps(list(args)),
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=True,
        timeout=30,
    )
    return json.loads(result.stdout)


SHA_SAMPLES = ["", "abc", "a" * 55, "a" * 56, "a" * 64, "a" * 119, "b" * 1000, "दिल 🎮"]


def test_sha256_matches_python():
    got = run_js("args[0].map(PhoneSign.sha256Hex)", SHA_SAMPLES)
    assert got == [hashlib.sha256(s.encode()).hexdigest() for s in SHA_SAMPLES]


def test_signatures_match_python():
    secret = new_secret()
    texts = ['{"v":1}', "x" * 200, "मेरा माइक 🎙️", '  \\ " end']
    assert run_js("args[1].map(t => PhoneSign.sign(args[0], t))", secret, texts) == [
        sign(secret, t) for t in texts
    ]


def test_a_long_key_is_hashed_first_as_hmac_requires():
    long_secret = "A" * 120  # 90 bytes, more than SHA-256's 64-byte block
    assert run_js("PhoneSign.sign(args[0], 'hi')", long_secret) == sign(long_secret, "hi")


def test_the_laptop_accepts_what_the_phone_seals():
    secret = new_secret()
    link = PhoneLink({"p1": secret}.get)
    messages = [
        {"v": 1, "type": "join", "phone": "p1", "n": 1, "c": link.challenge},
        {"v": 1, "type": "press", "n": 2, "c": link.challenge, "key": "main.4", "how": "tap"},
        {"v": 1, "type": "press", "n": 3, "c": link.challenge, "key": "गेमप्ले 🎮", "t": 12.5},
    ]
    sealed = run_js("args[1].map(m => PhoneSign.seal(args[0], m))", secret, messages)
    for raw, sent in zip(sealed, messages, strict=True):
        assert link.open(raw) == sent
