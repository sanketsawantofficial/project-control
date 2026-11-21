"""A small client for the remote control built into OBS Studio (obs-websocket v5).

It does only what the app needs: connect, log in, send requests and batches, and
receive events. The protocol is described at
https://github.com/obsproject/obs-websocket/blob/master/docs/generated/protocol.md
"""

import asyncio
import base64
import hashlib
import itertools
import json
import logging
from collections.abc import Callable
from enum import IntFlag
from typing import Any

import aiohttp

log = logging.getLogger(__name__)

RPC_VERSION = 1

OP_HELLO = 0
OP_IDENTIFY = 1
OP_IDENTIFIED = 2
OP_EVENT = 5
OP_REQUEST = 6
OP_REQUEST_RESPONSE = 7
OP_REQUEST_BATCH = 8
OP_REQUEST_BATCH_RESPONSE = 9

CLOSE_NOT_IDENTIFIED = 4007
CLOSE_AUTHENTICATION_FAILED = 4009
CLOSE_UNSUPPORTED_RPC_VERSION = 4010
CLOSE_SESSION_INVALIDATED = 4011

STATUS_SUCCESS = 100
STATUS_UNKNOWN_REQUEST_TYPE = 204
STATUS_MISSING_REQUEST_FIELD = 300
STATUS_OUTPUT_RUNNING = 500
STATUS_OUTPUT_NOT_RUNNING = 501
STATUS_STUDIO_MODE_NOT_ACTIVE = 506
STATUS_INVALID_RESOURCE_STATE = 604
STATUS_RESOURCE_NOT_FOUND = 600
STATUS_RESOURCE_ALREADY_EXISTS = 601

EventHandler = Callable[[dict[str, Any]], None]


class Events(IntFlag):
    """What OBS should tell us about. Ask only for what is needed."""

    NONE = 0
    GENERAL = 1 << 0
    CONFIG = 1 << 1
    SCENES = 1 << 2
    INPUTS = 1 << 3
    TRANSITIONS = 1 << 4
    FILTERS = 1 << 5
    OUTPUTS = 1 << 6
    SCENE_ITEMS = 1 << 7
    MEDIA_INPUTS = 1 << 8
    VENDORS = 1 << 9
    UI = 1 << 10
    # High-volume events. OBS sends these only when asked for by name.
    INPUT_VOLUME_METERS = 1 << 16
    INPUT_ACTIVE_STATE_CHANGED = 1 << 17
    INPUT_SHOW_STATE_CHANGED = 1 << 18
    SCENE_ITEM_TRANSFORM_CHANGED = 1 << 19


class ObsError(Exception):
    """Something went wrong between us and OBS."""


class ObsNotReachable(ObsError):
    """OBS isn't running, or its WebSocket server is switched off."""


class ObsAuthError(ObsError):
    """OBS wants a password we don't have, or refused the one we sent."""


class ObsClosed(ObsError):
    """The connection to OBS has ended."""

    def __init__(self, message: str, code: int | None = None):
        super().__init__(message)
        self.code = code


class ObsRequestError(ObsError):
    """OBS understood the request and said no."""

    def __init__(self, request_type: str, code: int, comment: str | None):
        detail = f": {comment}" if comment else ""
        super().__init__(f"OBS refused {request_type} (code {code}){detail}")
        self.request_type = request_type
        self.code = code
        self.comment = comment


def auth_string(password: str, salt: str, challenge: str) -> str:
    """The answer to OBS's password challenge. The password itself is never sent."""
    secret = base64.b64encode(hashlib.sha256((password + salt).encode()).digest())
    return base64.b64encode(hashlib.sha256(secret + challenge.encode()).digest()).decode()


class ObsClient:
    """One connection to OBS.

    Use it as ``async with ObsClient(...) as obs:`` or call connect() and close().
    """

    def __init__(
        self,
        host: str = "127.0.0.1",
        port: int = 4455,
        password: str = "",
        *,
        events: Events = Events.GENERAL | Events.SCENES | Events.INPUTS | Events.OUTPUTS,
        connect_timeout: float = 5.0,
    ):
        self.host = host
        self.port = port
        self.events = events
        self.obs_version = ""
        self.websocket_version = ""
        self._password = password
        self._connect_timeout = connect_timeout
        self._session: aiohttp.ClientSession | None = None
        self._ws: aiohttp.ClientWebSocketResponse | None = None
        self._reader: asyncio.Task[None] | None = None
        self._ids = itertools.count(1)
        self._pending: dict[str, asyncio.Future[dict[str, Any]]] = {}
        self._handlers: dict[str, list[EventHandler]] = {}
        self._close_handlers: list[Callable[[ObsError], None]] = []
        self._close_error: ObsError | None = None
        self._closed = asyncio.Event()

    @property
    def url(self) -> str:
        return f"ws://{self.host}:{self.port}"

    @property
    def connected(self) -> bool:
        return self._reader is not None and self._close_error is None

    async def __aenter__(self) -> "ObsClient":
        await self.connect()
        return self

    async def __aexit__(self, *_: object) -> None:
        await self.close()

    # Connecting

    async def connect(self) -> None:
        """Connect and log in. Raises ObsNotReachable or ObsAuthError with a plain reason."""
        if self._session is not None:
            raise RuntimeError("This client has already been used. Make a new one to reconnect.")
        self._session = aiohttp.ClientSession()
        try:
            async with asyncio.timeout(self._connect_timeout):
                self._ws = await self._session.ws_connect(
                    self.url, protocols=("obswebsocket.json",), max_msg_size=8 * 1024 * 1024
                )
                hello = await self._receive(OP_HELLO)
                identify: dict[str, Any] = {
                    "rpcVersion": RPC_VERSION,
                    "eventSubscriptions": int(self.events),
                }
                challenge = hello.get("authentication")
                if challenge:
                    if not self._password:
                        raise ObsAuthError("OBS asks for a password, and we don't have one.")
                    identify["authentication"] = auth_string(
                        self._password, challenge["salt"], challenge["challenge"]
                    )
                await self._send(OP_IDENTIFY, identify)
                await self._receive(OP_IDENTIFIED)
        except ObsError:
            await self._release()
            raise
        except TimeoutError as error:
            await self._release()
            raise ObsNotReachable(f"OBS didn't answer at {self.url} in time.") from error
        except (aiohttp.ClientError, OSError) as error:
            await self._release()
            raise ObsNotReachable(
                f"Nothing answered at {self.url}. Is OBS open, with its WebSocket server on?"
            ) from error
        self.obs_version = hello.get("obsStudioVersion", "")
        self.websocket_version = hello.get("obsWebSocketVersion", "")
        self._reader = asyncio.create_task(self._read_loop(), name="obs-reader")

    async def close(self) -> None:
        """End the connection. Safe to call more than once."""
        if self._reader is not None:
            self._reader.cancel()
            try:
                await self._reader
            except asyncio.CancelledError:
                pass
        await self._release()
        self._finish(ObsClosed("We closed the connection to OBS."))

    async def wait_closed(self) -> ObsError:
        """Wait until the connection ends, and say why."""
        await self._closed.wait()
        assert self._close_error is not None
        return self._close_error

    def on_close(self, handler: Callable[[ObsError], None]) -> None:
        """Call handler(reason) once, when the connection ends for any reason."""
        self._close_handlers.append(handler)

    # Requests

    async def call(
        self, request_type: str, data: dict[str, Any] | None = None, *, timeout: float = 5.0
    ) -> dict[str, Any]:
        """Send one request and return OBS's answer. Raises ObsRequestError if OBS says no."""
        request: dict[str, Any] = {"requestType": request_type}
        if data:
            request["requestData"] = data
        response = await self._round_trip(OP_REQUEST, request, timeout)
        status = response.get("requestStatus") or {}
        if not status.get("result"):
            raise ObsRequestError(request_type, status.get("code", 0), status.get("comment"))
        return response.get("responseData") or {}

    async def vendor(
        self,
        vendor_name: str,
        request_type: str,
        data: dict[str, Any] | None = None,
        *,
        timeout: float = 5.0,
    ) -> dict[str, Any]:
        """A request to a plugin that answers through obs-websocket (CallVendorRequest).
        Returns the plugin's own answer. Raises ObsRequestError if the plugin isn't there."""
        answer = await self.call(
            "CallVendorRequest",
            {"vendorName": vendor_name, "requestType": request_type, "requestData": data or {}},
            timeout=timeout,
        )
        return answer.get("responseData") or {}

    async def batch(
        self,
        requests: list[tuple[str, dict[str, Any] | None]],
        *,
        halt_on_failure: bool = False,
        timeout: float = 5.0,
    ) -> list[dict[str, Any]]:
        """Send several requests that OBS runs together, in order. Returns one result each.

        Unlike call(), a failed step doesn't raise: check each result's "requestStatus".
        """
        payload = {
            "haltOnFailure": halt_on_failure,
            "requests": [
                {"requestType": name, **({"requestData": data} if data else {})}
                for name, data in requests
            ],
        }
        response = await self._round_trip(OP_REQUEST_BATCH, payload, timeout)
        return response.get("results") or []

    async def scene_list(self) -> tuple[list[str], str | None]:
        """Scene names from top to bottom as the OBS window shows them, and the live one."""
        data = await self.call("GetSceneList")
        # OBS sends the list bottom-up; its sceneIndex counts from the bottom.
        scenes = sorted(data.get("scenes") or [], key=lambda s: s.get("sceneIndex", 0))
        return [s["sceneName"] for s in reversed(scenes)], data.get("currentProgramSceneName")

    # Events

    def on(self, event_type: str, handler: EventHandler) -> None:
        """Call handler(event_data) for every event of this type. Handlers must be quick."""
        self._handlers.setdefault(event_type, []).append(handler)

    def off(self, event_type: str, handler: EventHandler) -> None:
        handlers = self._handlers.get(event_type, [])
        if handler in handlers:
            handlers.remove(handler)

    async def wait_for_event(
        self,
        event_type: str,
        matches: Callable[[dict[str, Any]], bool] | None = None,
        *,
        timeout: float = 5.0,
    ) -> dict[str, Any]:
        """Wait for the next event of this type (that matches). Raises TimeoutError."""
        future: asyncio.Future[dict[str, Any]] = asyncio.get_running_loop().create_future()

        def handler(data: dict[str, Any]) -> None:
            if not future.done() and (matches is None or matches(data)):
                future.set_result(data)

        self.on(event_type, handler)
        try:
            async with asyncio.timeout(timeout):
                return await future
        finally:
            self.off(event_type, handler)

    # Inner workings

    async def _round_trip(self, op: int, payload: dict[str, Any], timeout: float) -> dict[str, Any]:
        if self._close_error is not None:
            raise self._close_error
        if self._reader is None:
            raise ObsClosed("Not connected to OBS yet.")
        request_id = str(next(self._ids))
        future: asyncio.Future[dict[str, Any]] = asyncio.get_running_loop().create_future()
        self._pending[request_id] = future
        try:
            await self._send(op, {**payload, "requestId": request_id})
            async with asyncio.timeout(timeout):
                return await future
        except (aiohttp.ClientError, ConnectionError) as error:
            raise ObsClosed(f"The connection to OBS broke: {error}") from error
        finally:
            self._pending.pop(request_id, None)

    async def _send(self, op: int, data: dict[str, Any]) -> None:
        assert self._ws is not None
        await self._ws.send_str(json.dumps({"op": op, "d": data}, separators=(",", ":")))

    async def _receive(self, expected_op: int) -> dict[str, Any]:
        """Used only while connecting, before the reader task starts."""
        assert self._ws is not None
        message = await self._ws.receive()
        if message.type is not aiohttp.WSMsgType.TEXT:
            raise self._why_closed()
        payload = json.loads(message.data)
        if payload.get("op") != expected_op:
            raise ObsError(f"OBS sent something unexpected while connecting: {payload.get('op')}")
        return payload.get("d") or {}

    async def _read_loop(self) -> None:
        assert self._ws is not None
        try:
            while True:
                message = await self._ws.receive()
                if message.type is aiohttp.WSMsgType.TEXT:
                    self._dispatch(json.loads(message.data))
                elif message.type is not aiohttp.WSMsgType.BINARY:
                    break  # closed, closing or broken
        except asyncio.CancelledError:
            raise
        except Exception:
            log.exception("Reading from OBS failed")
        self._finish(self._why_closed())

    def _dispatch(self, payload: dict[str, Any]) -> None:
        op = payload.get("op")
        data = payload.get("d") or {}
        if op == OP_EVENT:
            event_data = data.get("eventData") or {}
            for handler in list(self._handlers.get(data.get("eventType", ""), ())):
                try:
                    handler(event_data)
                except Exception:
                    log.exception("A handler for %s failed", data.get("eventType"))
        elif op in (OP_REQUEST_RESPONSE, OP_REQUEST_BATCH_RESPONSE):
            future = self._pending.get(data.get("requestId", ""))
            if future is not None and not future.done():
                future.set_result(data)

    def _why_closed(self) -> ObsError:
        code = self._ws.close_code if self._ws is not None else None
        if code == CLOSE_AUTHENTICATION_FAILED:
            return ObsAuthError("OBS refused the password.")
        if code == CLOSE_UNSUPPORTED_RPC_VERSION:
            return ObsClosed("This OBS is too old or too new for us to talk to.", code)
        if code == CLOSE_SESSION_INVALIDATED:
            return ObsClosed("OBS ended this connection from its own settings window.", code)
        return ObsClosed("OBS closed the connection. It may have been shut down.", code)

    def _finish(self, error: ObsError) -> None:
        if self._close_error is not None:
            return
        self._close_error = error
        for future in self._pending.values():
            if not future.done():
                future.set_exception(error)
        self._closed.set()
        for handler in self._close_handlers:
            try:
                handler(error)
            except Exception:
                log.exception("A close handler failed")

    async def _release(self) -> None:
        if self._ws is not None and not self._ws.closed:
            await self._ws.close()
        if self._session is not None and not self._session.closed:
            await self._session.close()
