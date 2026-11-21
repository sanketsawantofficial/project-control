"""The list of paired phones and their secrets.

It lives in its own file, apart from the deck layout, so a layout that is shared or
backed up never carries a secret. Saving writes a new file and swaps it in, so a crash
or power cut can't leave half a file.
"""

import json
import re
import time
from dataclasses import asdict, dataclass, replace
from pathlib import Path

from project_control.link.protocol import new_phone_id, new_secret
from project_control.utils.files import write_whole_file

FILE_VERSION = 1
DEFAULT_NAME = "Phone"
DEFAULT_NAMES = re.compile(r"Phone( \d+)?")  # names nobody chose
MAX_NAME = 40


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
        """Pair a new phone and save. The secret goes to the phone only inside the QR code.
        Two phones never share a name: the second "Phone" is "Phone 2"."""
        phone = Phone(new_phone_id(), self.free_name(name), new_secret(), int(time.time()))
        self._phones[phone.id] = phone
        self._save()
        return phone

    def free_name(self, name: str, phone_id: str = "") -> str:
        """The name, or the name with the first free number after it."""
        name = " ".join(name.split())[:MAX_NAME] or DEFAULT_NAME
        taken = {p.name.lower() for p in self._phones.values() if p.id != phone_id}
        if name.lower() not in taken:
            return name
        number = 2
        while f"{name[: MAX_NAME - 4]} {number}".lower() in taken:
            number += 1
        return f"{name[: MAX_NAME - 4]} {number}"

    def rename(self, phone_id: str, name: str) -> Phone | None:
        phone = self._phones.get(phone_id)
        if phone is None or not name.strip():
            return None
        phone = replace(phone, name=self.free_name(name, phone_id))
        self._phones[phone_id] = phone
        self._save()
        return phone

    def use_device_name(self, phone_id: str, device: str, model: str = "") -> Phone | None:
        """The phone's own name ("Sanket's phone", or its model), told when it joins,
        replaces a name nobody chose: "Phone", "Phone 2", or the model it was given before
        the Android app could tell its owner's name. A name typed on the laptop stays."""
        phone = self._phones.get(phone_id)
        device = " ".join(str(device).split())[:MAX_NAME]
        model = " ".join(str(model).split())[:MAX_NAME]
        if phone is None or not device or phone.name == device:
            return None
        given = DEFAULT_NAMES.fullmatch(phone.name) or (
            model and re.fullmatch(re.escape(model) + r"( \d+)?", phone.name)
        )
        if not given:
            return None
        return self.rename(phone_id, device)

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
