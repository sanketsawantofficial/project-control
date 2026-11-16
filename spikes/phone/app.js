/* The phone side of the tap test. Plain JavaScript on purpose: it has to run on old
   phones, so nothing here is newer than Chrome 95, and there is no build step.

   Two rules from the plan are already followed here:
   - Never guess: the LIVE mark moves only when the laptop says OBS has switched.
   - Every tap answers: a toast within 300 ms, even if the answer is "still trying". */
(function () {
  'use strict';

  var VERSION = 1;
  var MAX_KEYS = 8;

  var statusEl = document.getElementById('status');
  var progressEl = document.getElementById('progress');
  var hintEl = document.getElementById('hint');
  var keysEl = document.getElementById('keys');
  var toastEl = document.getElementById('toast');
  var smallEl = document.getElementById('small');
  var codeForm = document.getElementById('codeForm');
  var codeInput = document.getElementById('code');
  var video = document.getElementById('awakeVideo');
  var awakeStateEl = document.getElementById('awakeState');

  var token = takeToken();
  var typedCode = null;
  var socket = null;
  var pressNumber = 0;
  var waiting = {};
  var scenes = [];
  var liveScene = null;
  var finished = false;
  var openedMs = null;
  var openedSent = false;
  var awakeWay = null;
  var canvasTimer = null;

  var pressEvent = window.PointerEvent ? 'pointerdown' : ('ontouchstart' in window ? 'touchstart' : 'mousedown');

  /* The QR code carries a one-time token after the # sign. That part of an address is
     never sent over the network when the page loads. Keep it for this tab only. */
  function takeToken() {
    var found = /[#&]t=([^&]+)/.exec(location.hash);
    var value = found ? decodeURIComponent(found[1]) : null;
    try {
      if (value) {
        sessionStorage.setItem('token', value);
        history.replaceState(null, '', location.pathname);
      } else {
        value = sessionStorage.getItem('token');
      }
    } catch (error) { /* private mode: carry on without remembering */ }
    return value;
  }

  function setStatus(connected, text) {
    statusEl.className = 'status ' + (connected ? 'on' : 'off');
    statusEl.textContent = text;
  }

  function toast(text, bad) {
    toastEl.className = 'toast show' + (bad ? ' bad' : '');
    toastEl.textContent = text;
  }

  function send(message) {
    if (!socket || socket.readyState !== 1) { return false; }
    message.v = VERSION;
    socket.send(JSON.stringify(message));
    return true;
  }

  function sendOpened() {
    if (openedMs !== null && !openedSent && send({type: 'opened', ms: openedMs})) {
      openedSent = true;
    }
  }

  function connect() {
    if (!token && !typedCode) {
      setStatus(false, 'Not connected yet');
      codeForm.hidden = false;
      hintEl.hidden = true;
      return;
    }
    var scheme = location.protocol === 'https:' ? 'wss://' : 'ws://';
    var opening = new WebSocket(scheme + location.host + '/live');
    socket = opening;
    opening.onopen = function () {
      var hello = {type: 'hello', ua: navigator.userAgent, screen: screen.width + 'x' + screen.height};
      if (token) { hello.token = token; } else { hello.code = typedCode; }
      send(hello);
      sendOpened();
    };
    opening.onmessage = function (event) {
      var message;
      try { message = JSON.parse(event.data); } catch (error) { return; }
      handle(message);
    };
    opening.onclose = function () {
      if (socket === opening) { socket = null; }
      if (finished) { return; }
      if (!token && !typedCode) { connect(); return; }
      setStatus(false, 'Lost the laptop. Reconnecting…');
      setTimeout(connect, 1000);
    };
  }

  function handle(message) {
    if (message.type === 'state') {
      scenes = message.scenes || [];
      liveScene = message.scene || null;
      if (message.token) {
        /* A typed code was accepted: the laptop hands over the token for reconnecting. */
        token = message.token;
        typedCode = null;
        try { sessionStorage.setItem('token', token); } catch (error) { /* ignore */ }
      }
      document.title = (message.app || '') + ' tap test';
      codeForm.hidden = true;
      hintEl.hidden = false;
      setStatus(true, 'Connected to the laptop');
      showProgress(message.count, message.goal);
      render();
    } else if (message.type === 'ack') {
      acknowledged(message);
    } else if (message.type === 'done') {
      finished = true;
      document.body.className = 'done';
      setStatus(true, 'Test finished');
      toast(message.text, false);
    } else if (message.type === 'refused' || message.type === 'update') {
      token = null;
      typedCode = null;
      try { sessionStorage.removeItem('token'); } catch (error) { /* ignore */ }
      toast(message.text, true);
    }
  }

  function showProgress(count, goal) {
    if (typeof count === 'number' && typeof goal === 'number') {
      progressEl.textContent = 'Tap ' + count + ' of ' + goal;
    }
  }

  function render() {
    keysEl.textContent = '';
    scenes.slice(0, MAX_KEYS).forEach(function (name) {
      var key = document.createElement('button');
      key.type = 'button';
      key.className = 'key' + (name === liveScene ? ' live' : '');
      if (name === liveScene) {
        var tag = document.createElement('span');
        tag.className = 'tag';
        tag.textContent = 'LIVE';
        key.appendChild(tag);
      }
      var label = document.createElement('span');
      label.textContent = name;  /* always plain text, never HTML */
      key.appendChild(label);
      key.addEventListener(pressEvent, function (event) {
        event.preventDefault();
        press(name, key, event);
      });
      keysEl.appendChild(key);
    });
  }

  /* The moment the finger went down. Chrome stamps the event itself, which is a
     little earlier and more honest than the time our code starts running. */
  function fingerDown(event) {
    var now = performance.now();
    var stamp = event && event.timeStamp;
    return (typeof stamp === 'number' && stamp > 0 && stamp <= now && now - stamp < 1000) ? stamp : now;
  }

  function press(name, key, event) {
    var started = fingerDown(event);
    if (finished) { return; }
    pressNumber += 1;
    var n = pressNumber;
    if (!send({type: 'press', n: n, key: 'scene:' + name})) {
      toast('Lost the laptop. Reconnecting…', true);
      return;
    }
    key.className += ' sent';
    var entry = {started: started, key: key};
    entry.slow = setTimeout(function () { toast('Still trying…', false); }, 300);
    entry.lost = setTimeout(function () {
      delete waiting[n];
      key.className = key.className.replace(' sent', '');
      toast('No answer from the laptop.', true);
    }, 3000);
    waiting[n] = entry;
    if (navigator.vibrate) { try { navigator.vibrate(10); } catch (error) { /* ignore */ } }
  }

  function acknowledged(message) {
    var entry = waiting[message.n];
    if (!entry) { return; }
    delete waiting[message.n];
    clearTimeout(entry.slow);
    clearTimeout(entry.lost);
    entry.key.className = entry.key.className.replace(' sent', '');
    var roundTrip = performance.now() - entry.started;
    send({type: 'report', n: message.n, ms: Math.round(roundTrip * 10) / 10});
    toast(message.toast + ' · ' + Math.round(roundTrip) + ' ms', !message.ok);
    showProgress(message.count, message.goal);
  }

  /* Keep-screen-on experiment. A plain web page isn't allowed to ask for this, but a
     small playing video sometimes does it. Way A plays a silent 3-second film in a
     loop. Way B plays a drawing made on the spot. We want to know if either works. */
  function stopAwake() {
    if (canvasTimer) { clearInterval(canvasTimer); canvasTimer = null; }
    try { video.pause(); } catch (error) { /* ignore */ }
    video.removeAttribute('src');
    try { video.srcObject = null; } catch (error) { /* ignore */ }
    video.className = 'awake-video';
    awakeWay = null;
    awakeStateEl.textContent = 'off';
  }

  function startAwake(way) {
    stopAwake();
    if (way === 'A') {
      video.muted = false;
      video.volume = 1;
      video.src = video.canPlayType('video/webm; codecs="vp8, vorbis"') ? '/awake.webm' : '/awake.mp4';
    } else {
      var canvas = document.createElement('canvas');
      if (!canvas.captureStream) {
        awakeStateEl.textContent = 'way B is not possible in this browser';
        send({type: 'awake', way: 'B', on: false, note: 'not possible'});
        return;
      }
      canvas.width = 64;
      canvas.height = 64;
      var context = canvas.getContext('2d');
      var tick = 0;
      var draw = function () {
        tick += 1;
        context.fillStyle = tick % 2 ? '#0E0E0F' : '#101011';
        context.fillRect(0, 0, 64, 64);
      };
      draw();
      canvasTimer = setInterval(draw, 1000);
      video.muted = true;
      video.srcObject = canvas.captureStream(1);
    }
    video.className = 'awake-video on';
    awakeWay = way;
    awakeStateEl.textContent = 'way ' + way + ' is on. Now leave the phone alone.';
    send({type: 'awake', way: way, on: true});
    var playing = video.play();
    if (playing && playing.catch) {
      playing.catch(function () {
        stopAwake();
        awakeStateEl.textContent = 'the browser refused way ' + way;
        send({type: 'awake', way: way, on: false, note: 'refused'});
      });
    }
  }

  function awakeButton(way) {
    document.getElementById('awake' + way).addEventListener('click', function () {
      if (awakeWay === way) {
        stopAwake();
        send({type: 'awake', way: way, on: false});
      } else {
        startAwake(way);
      }
    });
  }

  codeForm.addEventListener('submit', function (event) {
    event.preventDefault();
    var value = codeInput.value.replace(/\D/g, '');
    if (value.length !== 6) {
      toast('The code has 6 digits.', true);
      return;
    }
    typedCode = value;
    connect();
  });

  awakeButton('A');
  awakeButton('B');

  window.addEventListener('load', function () {
    openedMs = Math.round(performance.now());
    smallEl.textContent = 'Page opened in ' + (openedMs / 1000).toFixed(1) + ' s';
    sendOpened();
  });

  connect();
}());
