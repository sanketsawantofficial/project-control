"""The laptop's microphone for every app at once (Windows' own mute, the one in Sound
settings), through pycaw. Calls, games and OBS all hear the same: nothing.

Only the mute switch is read or changed: never a sound level, never any audio.
Not tested in the cloud (no Windows there). The owner's steps cover it.
"""

from ctypes import POINTER, cast

CHANGES = ("toggle", "mute", "unmute")


def _endpoint(device):  # noqa: ANN001, ANN202 - a COM object
    """The mute switch of a device, as old and new pycaw hand it over."""
    from comtypes import CLSCTX_ALL
    from pycaw.pycaw import IAudioEndpointVolume

    if hasattr(device, "EndpointVolume"):  # newer pycaw wraps the device
        return device.EndpointVolume
    raw = getattr(device, "_dev", device)
    interface = raw.Activate(IAudioEndpointVolume._iid_, CLSCTX_ALL, None)
    return cast(interface, POINTER(IAudioEndpointVolume))


def microphone(change: str) -> bool | None:
    """Mute, unmute or flip Windows' default microphone. Returns whether it is muted now,
    as Windows reads it back afterwards, or None if this laptop has no microphone."""
    if change not in CHANGES:
        raise ValueError(change)
    import comtypes
    from pycaw.pycaw import AudioUtilities

    comtypes.CoInitialize()
    try:
        device = AudioUtilities.GetMicrophone()
        if device is None:
            return None
        volume = _endpoint(device)
        now = bool(volume.GetMute())
        want = {"toggle": not now, "mute": True, "unmute": False}[change]
        if want != now:
            volume.SetMute(int(want), None)
        return bool(volume.GetMute())
    finally:
        comtypes.CoUninitialize()
