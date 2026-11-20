/* The phone's deck. Plain ES5 for Chrome 95 and older.

   It holds no settings and does no work: it signs and sends taps, and shows only what
   the laptop says OBS confirmed. Every label is set with textContent, never as HTML. */
(function () {
  'use strict';

  var VERSION = 1;
  var STORE = 'deck.pairing';
  var HOLD_MS = 1500; // hold-to-end stream
  var SLOW_MS = 1200; // after this, a waiting key says "Still trying…"

  // Outline icons, drawn for this app in a 24-unit box (docs/brand.md: 1.8 px lines).
  var ICONS = {
    scene: 'M3 5h18v12H3z M8 21h8 M12 17v4',
    mic: 'M12 3a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3z M5 11a7 7 0 0 0 14 0 M12 18v3',
    micOff: 'M12 3a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3z M5 11a7 7 0 0 0 14 0 M12 18v3 M3 3l18 18',
    camera: 'M3 7h12v10H3z M15 10l6-3v10l-6-3',
    eye: 'M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0',
    scissors: 'M3 6a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M3 18a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M8.6 7.6L20 18 M8.6 16.4L20 6',
    sound: 'M4 9h4l5-4v14l-5-4H4z M16 9a4 4 0 0 1 0 6 M18.5 6.5a8 8 0 0 1 0 11',
    music: 'M9 18V5l12-2v13 M3 18a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M15 16a3 3 0 1 0 6 0a3 3 0 1 0-6 0',
    keyboard: 'M2 6h20v12H2z M6 10h1 M10 10h1 M14 10h1 M18 10h1 M7 14h10',
    app: 'M4 4h16v16H4z M4 9h16',
    globe: 'M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0 M3 12h18 M12 3c3 3 3 15 0 18 M12 3c-3 3-3 15 0 18',
    stream: 'M10 12a2 2 0 1 0 4 0a2 2 0 1 0-4 0 M7.8 7.8a6 6 0 0 0 0 8.4 M16.2 7.8a6 6 0 0 1 0 8.4 M4.9 4.9a10 10 0 0 0 0 14.2 M19.1 4.9a10 10 0 0 1 0 14.2',
    record: 'M5 12a7 7 0 1 0 14 0a7 7 0 1 0-14 0 M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0',
    shield: 'M12 3l8 3v6c0 5-3.5 8-8 9c-4.5-1-8-4-8-9V6z',
    undo: 'M9 14L4 9l5-5 M4 9h11a5 5 0 0 1 0 10h-3'
  };
  var KIND_ICONS = {
    scene: 'scene', mute: 'mic', unmute: 'mic', 'mute.toggle': 'mic',
    hide: 'eye', show: 'eye', 'show.toggle': 'eye',
    'stream.start': 'stream', 'stream.stop': 'stream',
    'record.start': 'record', 'record.stop': 'record', 'record.toggle': 'record',
    'replay.save': 'scissors', sound: 'sound', media: 'music',
    hotkey: 'keyboard', app: 'app', website: 'globe'
  };

  function icon(name) {
    var ns = 'http://www.w3.org/2000/svg';
    var svg = document.createElementNS(ns, 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('class', 'icon');
    svg.setAttribute('aria-hidden', 'true');
    var path = document.createElementNS(ns, 'path');
    path.setAttribute('d', ICONS[name] || ICONS.app);
    svg.appendChild(path);
    return svg;
  }

  function setBar(id, iconName, words) {
    var button = $(id);
    button.textContent = '';
    button.appendChild(icon(iconName));
    var label = document.createElement('span');
    label.className = 'bar-label';
    label.textContent = words;
    button.appendChild(label);
  }

  var socket = null;
  var challenge = '';
  var n = 0;
  var joined = false;
  var deck = null;
  var state = {obs: 'closed'};
  var page = 0;
  var pending = {}; // n -> {el, timer}
  var clockOffset = 0; // laptop clock minus phone clock, in seconds
  var openedAt = Math.round(performance.now());
  var retry = null;

  function $(id) {
    return document.getElementById(id);
  }

  // Pairing details: from the QR code's "#" part once, then from this phone's storage.

  function readPairing() {
    var hash = location.hash.replace(/^#/, '');
    if (hash) {
      var found = {};
      hash.split('&').forEach(function (part) {
        var bits = part.split('=');
        found[bits[0]] = decodeURIComponent(bits[1] || '');
      });
      if (found.p && found.s) {
        savePairing(found.p, found.s);
      }
      history.replaceState(null, '', location.pathname); // the secret leaves the address bar
    }
    try {
      return JSON.parse(localStorage.getItem(STORE) || 'null');
    } catch (e) {
      return null;
    }
  }

  function savePairing(phone, secret) {
    try {
      localStorage.setItem(STORE, JSON.stringify({phone: phone, secret: secret}));
    } catch (e) {
      /* private mode: pairing lasts until the page closes */
    }
    memoryPairing = {phone: phone, secret: secret};
  }

  function forgetPairing() {
    try {
      localStorage.removeItem(STORE);
    } catch (e) {}
    memoryPairing = null;
  }

  var memoryPairing = null;
  var pairing = null;

  // The live link

  function connect() {
    clearTimeout(retry);
    pairing = readPairing() || memoryPairing;
    socket = new WebSocket('ws://' + location.host + '/live');
    joined = false;
    socket.onmessage = function (event) {
      var message;
      try {
        message = JSON.parse(event.data);
      } catch (e) {
        return;
      }
      receive(message);
    };
    socket.onclose = function () {
      joined = false;
      failPending('Lost the laptop');
      showBanner('Lost the laptop. Reconnecting…', true);
      retry = setTimeout(connect, 2000);
    };
  }

  function send(message) {
    if (!socket || socket.readyState !== 1 || !pairing) {
      return 0;
    }
    n += 1;
    message.v = VERSION;
    message.n = n;
    message.c = challenge;
    socket.send(PhoneSign.seal(pairing.secret, message));
    return n;
  }

  function receive(message) {
    switch (message.type) {
      case 'hello':
        challenge = message.challenge;
        n = 0;
        if (message.app) {
          document.title = message.app;
        }
        hideBanner();
        if (pairing) {
          send({type: 'join', phone: pairing.phone});
        } else {
          showPair('');
        }
        break;
      case 'deck':
        joined = true;
        deck = message;
        if (page >= deck.pages.length) {
          page = 0;
        }
        showDeck();
        send({type: 'opened', ms: openedAt});
        break;
      case 'state':
        state = message;
        if (typeof message.now === 'number') {
          clockOffset = message.now - Date.now() / 1000;
        }
        render();
        break;
      case 'ack':
        settle(message);
        break;
      case 'alert':
        showAlert(message);
        break;
      case 'alert_clear':
        clearAlert(message.kind);
        break;
      case 'pair_wait':
        $('pairNote').textContent = message.text;
        break;
      case 'paired':
        savePairing(message.phone, message.secret);
        pairing = memoryPairing;
        $('pairNote').textContent = 'Paired.';
        send({type: 'join', phone: pairing.phone});
        break;
      case 'refused':
        refused(message);
        break;
    }
  }

  function refused(message) {
    if (message.kind === 'unknown_phone' || message.kind === 'bad_signature') {
      forgetPairing();
      pairing = null;
      showPair(message.text);
    } else if (message.kind === 'code') {
      $('pairNote').textContent = message.text;
    } else if (message.kind === 'version') {
      showBanner(message.text, true);
    } else if (message.n && pending[message.n]) {
      settle({n: message.n, ok: false, toast: message.text});
    } else {
      toast(message.text, true);
    }
  }

  // Screens

  function showPair(note) {
    $('pair').hidden = false;
    $('deck').hidden = true;
    $('bar').hidden = true;
    $('pairNote').textContent = note || '';
    $('tally').textContent = 'Not paired';
  }

  function showDeck() {
    $('pair').hidden = true;
    $('deck').hidden = false;
    $('bar').hidden = false;
    buildPages();
    buildKeys();
    render();
  }

  function buildPages() {
    var nav = $('pages');
    nav.textContent = '';
    nav.hidden = deck.pages.length < 2;
    deck.pages.forEach(function (p, index) {
      var button = document.createElement('button');
      button.type = 'button';
      button.textContent = p.name;
      if (index === page) {
        button.setAttribute('aria-current', 'page');
      }
      button.addEventListener('click', function () {
        page = index;
        buildPages();
        buildKeys();
        render();
      });
      nav.appendChild(button);
    });
  }

  function buildKeys() {
    var holder = $('keys');
    holder.textContent = '';
    var keys = deck.pages[page] ? deck.pages[page].keys : [];
    keys.forEach(function (key, index) {
      var button = document.createElement('button');
      button.type = 'button';
      button.className = 'key';
      button.setAttribute('data-key', page + '.' + index);
      button.appendChild(icon(ICONS[key.icon] ? key.icon : KIND_ICONS[key.kind]));
      var label = document.createElement('span');
      label.className = 'label';
      label.textContent = key.label;
      var line = document.createElement('span');
      line.className = 'state';
      button.appendChild(label);
      button.appendChild(line);
      button.keyInfo = key;
      if (key.kind === 'stream.stop') {
        holdToPress(button);
        line.textContent = 'Hold to end';
      } else {
        button.addEventListener('click', function () {
          press(button);
        });
      }
      holder.appendChild(button);
    });
  }

  function holdToPress(button) {
    var timer = null;
    function start(event) {
      event.preventDefault();
      button.querySelector('.state').textContent = 'Keep holding…';
      timer = setTimeout(function () {
        timer = null;
        press(button);
      }, HOLD_MS);
    }
    function stop() {
      if (timer) {
        clearTimeout(timer);
        timer = null;
        button.querySelector('.state').textContent = 'Hold to end';
        toast('Hold the key to end the stream', false);
      }
    }
    button.addEventListener('touchstart', start);
    button.addEventListener('mousedown', start);
    button.addEventListener('touchend', stop);
    button.addEventListener('mouseup', stop);
    button.addEventListener('touchcancel', stop);
  }

  function press(button) {
    var sent = send({type: 'press', key: button.getAttribute('data-key'), deck: deck.id});
    if (sent) {
      wait(sent, button);
    }
  }

  function wait(sent, el) {
    if (el) {
      el.classList.add('busy');
    }
    pending[sent] = {
      el: el,
      timer: setTimeout(function () {
        toast('Still trying…', false);
      }, SLOW_MS)
    };
  }

  function settle(ack) {
    var waiting = pending[ack.n];
    if (waiting) {
      clearTimeout(waiting.timer);
      if (waiting.el) {
        waiting.el.classList.remove('busy');
      }
      delete pending[ack.n];
    }
    if (ack.toast) {
      toast(ack.toast, !ack.ok);
    }
    if (ack.ok) {
      buzz([15]);
    }
    render();
  }

  function failPending(text) {
    Object.keys(pending).forEach(function (key) {
      settle({n: Number(key), ok: false, toast: text});
    });
  }

  // Drawing what OBS confirmed

  function render() {
    var connected = state.obs === 'connected';
    var tally = $('tally');
    if (!joined) {
      return;
    }
    if (!connected) {
      tally.className = 'tally off';
      tally.textContent = 'OBS is closed';
      $('scene').textContent = '';
      showBanner(state.text || 'OBS is closed', false);
    } else {
      hideBanner();
      tally.className = 'tally' + (state.live ? ' live' : ' off');
      tally.textContent = streamWords();
      $('scene').textContent = state.scene || '';
    }
    $('rec').hidden = !(connected && state.recording);
    // The safety net: streaming with the replay buffer off means "Clip" saves nothing.
    $('replayWarn').hidden = !(connected && state.live && state.replay === false);
    $('practice').hidden = !state.practice;

    var buttons = $('keys').querySelectorAll('.key');
    for (var i = 0; i < buttons.length; i++) {
      drawKey(buttons[i], connected);
    }

    var mic = $('mic');
    mic.disabled = !connected || state.mic === 'none';
    mic.classList.toggle('muted', state.mic === 'muted');
    setBar('mic', state.mic === 'muted' ? 'micOff' : 'mic',
      state.mic === 'muted' ? 'Mic muted' : (state.mic === 'on' ? 'Mic on' : 'No mic'));
    $('undo').disabled = !state.canUndo;
    $('panic').disabled = !connected || !deck || !deck.panic;
  }

  function streamWords() {
    if (state.stream === 'live' && state.liveSince) {
      return 'Live ' + clock(Date.now() / 1000 + clockOffset - state.liveSince);
    }
    return {
      starting: 'Going live…',
      stopping: 'Ending…',
      reconnecting: 'Reconnecting stream…'
    }[state.stream] || 'Off air';
  }

  function clock(seconds) {
    seconds = Math.max(0, Math.floor(seconds));
    var h = Math.floor(seconds / 3600);
    var m = Math.floor(seconds / 60) % 60;
    var s = seconds % 60;
    return (h ? h + ':' : '') + (m < 10 && h ? '0' : '') + m + ':' + (s < 10 ? '0' : '') + s;
  }

  function drawKey(button, connected) {
    var key = button.keyInfo;
    var line = button.querySelector('.state');
    var needsObs = ['sound', 'media', 'hotkey', 'app', 'website'].indexOf(key.kind) < 0;
    button.disabled = needsObs && !connected;
    button.classList.remove('on', 'muted');
    if (key.kind === 'stream.stop') {
      return;
    }
    var words = '';
    if (connected && key.scene && key.scene === state.scene) {
      button.classList.add('on');
      words = 'On air';
    } else if (connected && key.source && key.source === state.micName) {
      button.classList.add(state.mic === 'muted' ? 'muted' : 'on');
      words = state.mic === 'muted' ? 'Muted' : 'On';
    } else if (!connected && needsObs) {
      words = 'OBS is closed';
    }
    line.textContent = words;
  }

  // Messages to the streamer

  // The Android app offers a bridge that buzzes even where the browser can't.
  function buzz(pattern) {
    if (window.AppBridge && window.AppBridge.vibrate) {
      window.AppBridge.vibrate(pattern.join(','));
    } else if (navigator.vibrate) {
      navigator.vibrate(pattern);
    }
  }

  var toastTimer = null;
  function toast(text, bad) {
    var el = $('toast');
    el.textContent = text;
    el.className = 'toast show' + (bad ? ' bad' : '');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(function () {
      el.className = 'toast';
    }, bad ? 4000 : 2000);
  }

  function showBanner(text, bad) {
    var el = $('banner');
    el.textContent = text;
    el.className = 'banner' + (bad ? ' bad' : '');
    el.hidden = false;
  }

  function hideBanner() {
    $('banner').hidden = true;
  }

  var alertKind = '';
  function showAlert(message) {
    if (message.kind === 'mic_guard') {
      alertKind = message.kind;
      $('alertText').textContent = message.text;
      $('alert').hidden = false;
      buzz([400, 200, 400, 200, 400]);
    } else {
      $('notice').textContent = message.text;
      $('notice').hidden = false;
      buzz([200]);
    }
  }

  function clearAlert(kind) {
    if (kind === 'mic_guard' && alertKind === kind) {
      $('alert').hidden = true;
      alertKind = '';
    } else if (kind !== 'mic_guard') {
      $('notice').hidden = true;
    }
  }

  // The fixed bar and the alert's buttons

  $('mic').addEventListener('click', function () {
    var sent = send({type: 'mic'});
    if (sent) {
      wait(sent, $('mic'));
    }
  });
  $('panic').addEventListener('click', function () {
    var sent = send({type: 'panic'});
    if (sent) {
      wait(sent, $('panic'));
    }
  });
  $('undo').addEventListener('click', function () {
    var sent = send({type: 'undo'});
    if (sent) {
      wait(sent, $('undo'));
    }
  });
  $('unmuteNow').addEventListener('click', function () {
    send({type: 'mic_guard', answer: 'unmute'});
  });
  $('meantIt').addEventListener('click', function () {
    send({type: 'mic_guard', answer: 'meant_it'});
    $('alert').hidden = true;
  });

  $('codeForm').addEventListener('submit', function (event) {
    event.preventDefault();
    var code = $('code').value.replace(/\D/g, '');
    if (code.length !== 6) {
      $('pairNote').textContent = 'The code has 6 digits.';
      return;
    }
    if (socket && socket.readyState === 1) {
      socket.send(JSON.stringify({v: VERSION, type: 'pair', code: code, name: 'Phone'}));
    }
  });

  // The live clock ticks on the phone; nothing is sent every second.
  setInterval(function () {
    if (joined && state.stream === 'live') {
      $('tally').textContent = streamWords();
    }
  }, 1000);

  if (window.AppBridge && window.AppBridge.changeLaptop) {
    $('changeLaptop').hidden = false;
    $('changeLaptop').addEventListener('click', function () {
      window.AppBridge.changeLaptop();
    });
  }

  setBar('undo', 'undo', 'Undo');
  setBar('panic', 'shield', 'Panic');
  connect();
}());
