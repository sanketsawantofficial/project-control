"""The panel inside OBS (Docks › Custom Browser Docks), on this laptop only.

Part of `Server` (web/server.py): a mixin that uses the server's shared state
(self.hub, self.phones, self.token, self.allowed_hosts, ...).
"""

import logging
from html import escape

from aiohttp import web

from project_control import APP_NAME

log = logging.getLogger(__name__)


class DockRoutes:
    """The panel inside OBS (Docks › Custom Browser Docks), on this laptop only."""

    @property
    def dock_url(self) -> str:
        return f"http://127.0.0.1:{self.port}/dock?t={self.token}"

    async def _dock_page(self, request: web.Request) -> web.StreamResponse:
        self._check_laptop(request, request.query.get("t"))
        html = f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{escape(APP_NAME)}</title>
<link rel="stylesheet" href="/design.css"><link rel="stylesheet" href="/app.css"></head>
<body class="dock">
<div class="dock-head"><img src="/logo.svg" alt="" width="20" height="20">
<span id="dockTally" class="tally off">Connecting…</span></div>
<p id="dockScene" class="note"></p>
<p id="dockMic"></p>
<p id="dockAlert" class="dock-alert" role="alert" hidden></p>
<div class="dock-buttons">
<button id="dockPanic" class="panic" type="button">Panic</button>
<button id="dockUndo" class="quiet" type="button" disabled>Undo</button></div>
<p id="dockNote" class="note" role="status"></p>
<script src="/dock.js"></script></body></html>"""
        return web.Response(text=html, content_type="text/html")

    async def _dock_state(self, request: web.Request) -> web.StreamResponse:
        self._check_laptop(request, request.query.get("t"))
        state = self.hub.state_message()
        alerts = list(self.hub.live.alerts.values()) if self.hub.live else []
        return web.json_response(
            {**state, "alerts": alerts, "phones": self.hub.phone_count, "app": APP_NAME}
        )

    async def _dock_do(self, request: web.Request) -> web.StreamResponse:
        origin = request.headers.get("Origin", "")
        if origin.removeprefix("http://") not in self.allowed_hosts:
            raise web.HTTPForbidden(text="Wrong origin.")
        try:
            body = await request.json()
        except ValueError as error:
            raise web.HTTPBadRequest(text="Not JSON.") from error
        if not isinstance(body, dict):
            raise web.HTTPBadRequest(text="Not an object.")
        self._check_laptop(request, body.get("t"))
        what = body.get("what")
        if what == "panic":
            outcome = await self.hub.panic()
        elif what == "undo":
            outcome = await self.hub.undo()
        else:
            raise web.HTTPBadRequest(text="Unknown.")
        return web.json_response({"ok": outcome.ok, "text": outcome.text})
