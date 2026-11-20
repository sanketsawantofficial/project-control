"""The list of paired phones and their secrets.

It lives in its own file, apart from the deck layout, so a layout that is shared or
backed up never carries a secret. Saving writes a new file and swaps it in, so a crash
or power cut can't leave half a file.
"""

import json
import os
import tempfile
import time
from dataclasses import asdict, dataclass
from pathlib import Path

from project_control.protocol import new_phone_id, new_secret

FILE_VERSION = 1


@dataclass(frozen=True)
class Phone:
    id: str
    name: str
    secret: str
    paired_at: int  # seconds since 1970, for the tray menu's "paired on"


class PairedPhones:
    """Paired phones, read from and saved to one JSON file."""

    def __init__(self, path: Path):
        self.path = path
        self._phones: dict[str, Phone] = {}
        self._load()

    def __len__(self) -> int:
        return len(self._phones)

    def all(self) -> list[Phone]:
        return sorted(self._phones.values(), key=lambda phone: phone.paired_at)

    def secret_for(self, phone_id: str) -> str | None:
        """For PhoneLink: the secret of a paired phone, or None."""
        phone = self._phones.get(phone_id)
        return phone.secret if phone else None

    def add(self, name: str) -> Phone:
        """Pair a new phone and save. The secret goes to the phone only inside the QR code."""
        phone = Phone(new_phone_id(), name.strip() or "Phone", new_secret(), int(time.time()))
        self._phones[phone.id] = phone
        self._save()
        return phone

    def remove(self, phone_id: str) -> bool:
        """Forget a phone. It can't connect again without a new QR code."""
        if self._phones.pop(phone_id, None) is None:
            return False
        self._save()
        return True

    def _load(self) -> None:
        try:
            data = json.loads(self.path.read_text(encoding="utf-8"))
        except FileNotFoundError:
            return
        if not isinstance(data, dict) or data.get("version") != FILE_VERSION:
            raise ValueError(f"{self.path} isn't a paired-phones file this app can read.")
        for entry in data.get("phones") or []:
            phone = Phone(
                id=str(entry["id"]),
                name=str(entry["name"]),
                secret=str(entry["secret"]),
                paired_at=int(entry["paired_at"]),
            )
            self._phones[phone.id] = phone

    def _save(self) -> None:
        data = {"version": FILE_VERSION, "phones": [asdict(phone) for phone in self.all()]}
        write_whole_file(self.path, json.dumps(data, indent=2, ensure_ascii=False) + "\n")


def write_whole_file(path: Path, text: str) -> None:
    """Write a new file next to the old one, then swap it in, so no reader sees half."""
    path.parent.mkdir(parents=True, exist_ok=True)
    handle, temp_name = tempfile.mkstemp(dir=path.parent, prefix=path.name, suffix=".tmp")
    try:
        with os.fdopen(handle, "w", encoding="utf-8", newline="\n") as temp:
            temp.write(text)
            temp.flush()
            os.fsync(temp.fileno())
        os.replace(temp_name, path)
    except BaseException:
        Path(temp_name).unlink(missing_ok=True)
        raise
