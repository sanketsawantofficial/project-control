"""Which build this is. GitHub Actions writes build_info.json next to this file before
packing the downloads; a copy run from the code has none and says "dev"."""

import json
from pathlib import Path

FILE = Path(__file__).resolve().parent / "build_info.json"


def build_info() -> dict[str, str]:
    try:
        data = json.loads(FILE.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {"build": "dev", "commit": "", "date": ""}
    return {
        "build": str(data.get("build", "dev")),
        "commit": str(data.get("commit", ""))[:7],
        "date": str(data.get("date", "")),
    }


def build_label() -> str:
    info = build_info()
    return "from the code" if info["build"] == "dev" else f"build {info['build']}"
