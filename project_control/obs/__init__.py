"""Talking to OBS Studio: the client, where OBS keeps its settings, and a stand-in for tests."""

from project_control.obs.client import (
    Events,
    ObsAuthError,
    ObsClient,
    ObsClosed,
    ObsError,
    ObsNotReachable,
    ObsRequestError,
)
from project_control.obs.find import ObsRemoteSettings, find_obs_settings

__all__ = [
    "Events",
    "ObsAuthError",
    "ObsClient",
    "ObsClosed",
    "ObsError",
    "ObsNotReachable",
    "ObsRemoteSettings",
    "ObsRequestError",
    "find_obs_settings",
]
