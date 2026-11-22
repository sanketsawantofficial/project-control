"""The plain Setup page: a fallback for when the app window can't open.

Part of `Server` (web/server.py): a mixin that uses the server's shared state
(self.hub, self.phones, self.token, self.allowed_hosts, ...).
"""

import dataclasses
import logging
from html import escape

from aiohttp import web

from project_control import APP_NAME
from project_control.core.micguard import calibrate
from project_control.web.qr import qr_svg

log = logging.getLogger(__name__)


class SetupPageRoutes:
    """The plain Setup page: a fallback for when the app window can't open."""

    @property
    def setup_url(self) -> str:
        return f"http://127.0.0.1:{self.port}/setup?t={self.token}"

    async def _setup_page(self, request: web.Request) -> web.StreamResponse:
        self._check_laptop(request, request.query.get("t"))
        return self._page(self._setup_body())

    async def _setup_pair(self, request: web.Request) -> web.StreamResponse:
        values = await self._form(request)
        phone = self.phones.add(values.get("name", "") or "Phone")
        link = f"{self.phone_address}/#p={phone.id}&s={phone.secret}"
        body = f"""
<h1>Scan this with the phone's camera</h1>
<p class="warn">Don't show this window on stream: anyone who scans it can press your keys.</p>
<div class="qr">{qr_svg(link)}</div>
<p>The phone must be on the same Wi-Fi as this laptop.</p>
<p><a href="/setup?t={self.token}">Done</a></p>"""
        return self._page(body)

    async def _setup_code(self, request: web.Request) -> web.StreamResponse:
        await self._form(request)
        code = self.new_code()
        body = f"""
<h1>Type this on the phone</h1>
<p>On the phone, open <code>{escape(self.phone_address)}</code> and type</p>
<p class="code">{code[:3]} {code[3:]}</p>
<p>It works once, for 5 minutes. Then come back here to say yes.</p>
<p><a href="/setup?t={self.token}">Back to Setup</a></p>"""
        return self._page(body)

    async def _setup_approve(self, request: web.Request) -> web.StreamResponse:
        values = await self._form(request)
        waiting = self._waiting.get(values.get("id", ""))
        if waiting is not None and not waiting.approved.done():
            waiting.approved.set_result(values.get("answer") == "yes")
        raise web.HTTPSeeOther(f"/setup?t={self.token}")

    async def _setup_remove(self, request: web.Request) -> web.StreamResponse:
        values = await self._form(request)
        phone_id = values.get("id", "")
        if self.phones.remove(phone_id):
            self.close_phone(phone_id)
        raise web.HTTPSeeOther(f"/setup?t={self.token}")

    def _setup_body(self) -> str:
        t = escape(self.token)
        hidden = f'<input type="hidden" name="t" value="{t}">'
        state = self.hub.state_message()
        if state.get("obs") == "connected":
            scene = escape(str(state.get("scene", "")))
            obs = f'<p class="ok">Connected. Showing: <b>{scene}</b></p>'
        else:
            obs = f'<p class="bad">{escape(str(state.get("text", "")))}</p>'
        waiting = "".join(
            f"""<div class="row"><span>A phone called <b>{escape(w.name)}</b> typed the code.</span>
<form method="post" action="/setup/approve">{hidden}
<input type="hidden" name="id" value="{escape(w.id)}">
<button name="answer" value="yes">Yes, pair it</button>
<button name="answer" value="no" class="quiet">No</button></form></div>"""
            for w in self._waiting.values()
        )
        phones = (
            "".join(
                f"""<div class="row"><span>{escape(p.name)}</span>
<form method="post" action="/setup/remove">{hidden}
<input type="hidden" name="id" value="{escape(p.id)}">
<button class="quiet">Remove</button></form></div>"""
                for p in self.phones.all()
            )
            or '<p class="note">None yet.</p>'
        )
        dock = escape(self.dock_url)
        return f"""
<header class="brand"><img src="/logo.svg" alt="" width="40" height="40">
<h1>{escape(APP_NAME)}</h1><span class="note">stream controller</span></header>
{f'<section class="card attention"><h2>Waiting for you</h2>{waiting}</section>' if waiting else ""}
<section class="card"><h2>OBS</h2>{obs}
<p class="note">Phones connected now: {self.hub.phone_count}</p></section>
<section class="card"><h2>Pair a phone</h2>
<form method="post" action="/setup/pair" class="stack">{hidden}
<label>Phone name <input name="name" maxlength="40" value="Phone"></label>
<button>Show QR code</button></form>
<form method="post" action="/setup/code">{hidden}
<button class="quiet">Camera can't read it? Use a code</button></form></section>
<section class="card"><h2>Paired phones</h2>{phones}</section>
<section class="card"><h2>Mic Guard</h2>
<p>Warns on the phone when you talk while your mic is muted. Set it for your mic once.</p>
<p class="note">Warning level now: {self.hub.settings.mic_guard.threshold_db:g} dB</p>
<form method="post" action="/setup/mic">{hidden}<button>Check my mic</button></form></section>
<section class="card"><h2>Panic and Undo in OBS</h2>
<p>Add a panel to OBS with Panic, Undo and Mic Guard. No plugin needed:</p>
<ol><li>In OBS: <b>Docks</b> › <b>Custom Browser Docks…</b></li>
<li>Name: anything. URL: <code class="copy">{dock}</code></li>
<li>Press <b>Apply</b>, then place the panel where you like.</li></ol>
<p class="note">On this laptop, Ctrl+Alt+P is Panic and Ctrl+Alt+U is Undo, from any window.</p>
</section>
<p><a href="/setup?t={t}">Refresh</a></p>"""

    async def _setup_mic(self, request: web.Request) -> web.StreamResponse:
        values = await self._form(request)
        live = self.hub.live
        t = escape(self.token)
        hidden = f'<input type="hidden" name="t" value="{t}">'
        back = f'<p><a href="/setup?t={t}">Back to Setup</a></p>'
        if live is None or live.mic is None:
            return self._page(
                f"<h1>Check my mic</h1><p>Open OBS first, with your mic in it.</p>{back}"
            )
        step = values.get("step", "start")
        seconds = f"{self.mic_seconds:g}"
        if step == "start":
            body = f"""<h1>Check my mic</h1>
<p>Mic Guard learns how quiet your room is and how loud you talk, using
<b>{escape(live.mic)}</b> in OBS. Nothing is recorded: only the level is read.</p>
<form method="post" action="/setup/mic">{hidden}
<input type="hidden" name="step" value="quiet">
<button>Step 1: stay quiet for {seconds} seconds</button></form>{back}"""
            return self._page(body)
        if step == "quiet":
            self._quiet = await live.listen(self.mic_seconds)
            body = f"""<h1>Check my mic</h1><p class="ok">Got the quiet room.</p>
<form method="post" action="/setup/mic">{hidden}
<input type="hidden" name="step" value="talk">
<button>Step 2: talk normally for {seconds} seconds</button></form>
<p class="note">Press it, then talk the way you do on stream, until the page changes.</p>{back}"""
            return self._page(body)
        talking = await live.listen(self.mic_seconds)
        result = calibrate(self._quiet, talking)
        self._quiet = []
        if not result.usable:
            body = f"""<h1>Check my mic</h1><p class="bad">{escape(result.reason)}</p>
<p>Check the mic is the one OBS uses, move closer to it, and try again.</p>
<form method="post" action="/setup/mic">{hidden}
<input type="hidden" name="step" value="quiet">
<button>Try again</button></form>{back}"""
            return self._page(body)
        settings = self.hub.settings
        mic_guard = dataclasses.replace(
            settings.mic_guard, threshold_db=round(result.threshold_db, 1)
        )
        self.hub.change_settings(dataclasses.replace(settings, mic_guard=mic_guard))
        body = f"""<h1>Check my mic</h1>
<p class="ok">Done. Mic Guard is set for your mic and room.</p>
<p class="note">Quiet room {result.quiet_db:.0f} dB, your voice {result.talk_db:.0f} dB,
warning from {result.threshold_db:.0f} dB.</p>{back}"""
        return self._page(body)

    def _page(self, body: str) -> web.Response:
        html = f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{escape(APP_NAME)} Setup</title>
<link rel="stylesheet" href="/design.css"><link rel="stylesheet" href="/app.css"></head>
<body class="laptop">{body}</body></html>"""
        return web.Response(text=html, content_type="text/html")
