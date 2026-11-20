/* The phone's deck. Plain ES5 for Chrome 95 and older.

   It holds no settings and does no work: it signs and sends taps, and shows only what
   the laptop says OBS confirmed. Every label is set with textContent, never as HTML. */
(function () {
  'use strict';

  var VERSION = 1;
  var STORE = 'deck.pairing';
  var HOLD_MS = 1500; // hold-to-end stream
  var SLOW_MS = 1200; // after this, a waiting key says "Still trying…"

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
      var label = document.createElement('span');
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
    if (ack.ok && navigator.vibrate) {
      navigator.vibrate(15);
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

    var buttons = $('keys').querySelectorAll('.key');
    for (var i = 0; i < buttons.length; i++) {
      drawKey(buttons[i], connected);
    }

    var mic = $('mic');
    mic.disabled = !connected || state.mic === 'none';
    mic.classList.toggle('muted', state.mic === 'muted');
    mic.textContent = state.mic === 'muted' ? 'Mic muted' : (state.mic === 'on' ? 'Mic on' : 'No mic');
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
      if (navigator.vibrate) {
        navigator.vibrate([400, 200, 400, 200, 400]);
      }
    } else {
      showBanner(message.text, false);
      if (navigator.vibrate) {
        navigator.vibrate(200);
      }
    }
  }

  function clearAlert(kind) {
    if (kind === 'mic_guard' && alertKind === kind) {
      $('alert').hidden = true;
      alertKind = '';
    } else if (kind !== 'mic_guard') {
      hideBanner();
      render();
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

  connect();
}());
