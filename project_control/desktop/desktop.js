/* The laptop app window. Asks the app what OBS confirmed once a second, while the
   window is open, and shows it. Labels and names are always set as text. */
(function () {
  'use strict';

  var token = (location.search.match(/[?&]t=([^&]+)/) || [])[1] || '';
  var data = null;
  var clockOffset = 0;
  var deckPage = 0;
  var busy = false;

  var ICONS = {
    scene: 'M3 5h18v12H3z M8 21h8 M12 17v4',
    mic: 'M12 3a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3z M5 11a7 7 0 0 0 14 0 M12 18v3',
    camera: 'M3 7h12v10H3z M15 10l6-3v10l-6-3',
    eye: 'M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0',
    scissors: 'M3 6a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M3 18a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M8.6 7.6L20 18 M8.6 16.4L20 6',
    sound: 'M4 9h4l5-4v14l-5-4H4z M16 9a4 4 0 0 1 0 6',
    music: 'M9 18V5l12-2v13 M3 18a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M15 16a3 3 0 1 0 6 0a3 3 0 1 0-6 0',
    keyboard: 'M2 6h20v12H2z M7 14h10',
    app: 'M4 4h16v16H4z M4 9h16',
    globe: 'M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0 M3 12h18',
    stream: 'M10 12a2 2 0 1 0 4 0a2 2 0 1 0-4 0 M7.8 7.8a6 6 0 0 0 0 8.4 M16.2 7.8a6 6 0 0 1 0 8.4',
    record: 'M5 12a7 7 0 1 0 14 0a7 7 0 1 0-14 0'
  };
  var KIND_ICONS = {
    scene: 'scene', mute: 'mic', unmute: 'mic', 'mute.toggle': 'mic',
    hide: 'eye', show: 'eye', 'show.toggle': 'eye',
    'stream.start': 'stream', 'stream.stop': 'stream',
    'record.start': 'record', 'record.stop': 'record', 'record.toggle': 'record',
    'replay.save': 'scissors', sound: 'sound', media: 'music',
    hotkey: 'keyboard', app: 'app', website: 'globe'
  };
  var KIND_WORDS = {
    scene: 'Switch scene', mute: 'Mute', unmute: 'Unmute', 'mute.toggle': 'Mute on/off',
    hide: 'Hide', show: 'Show', 'show.toggle': 'Show/hide',
    'stream.start': 'Go live', 'stream.stop': 'End stream (hold)',
    'record.start': 'Record', 'record.stop': 'Stop recording', 'record.toggle': 'Record on/off',
    'replay.save': 'Save clip', sound: 'Play sound', media: 'Music', hotkey: 'Shortcut',
    app: 'Open app', website: 'Open website'
  };

  function $(id) { return document.getElementById(id); }

  function icon(name) {
    var ns = 'http://www.w3.org/2000/svg';
    var svg = document.createElementNS(ns, 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    var path = document.createElementNS(ns, 'path');
    path.setAttribute('d', ICONS[name] || ICONS.app);
    svg.appendChild(path);
    return svg;
  }

  // Talking to the app

  function get() {
    return fetch('/api/state?t=' + token, {cache: 'no-store'}).then(function (r) {
      if (!r.ok) { throw new Error(r.status); }
      return r.json();
    });
  }

  function act(what, extra) {
    var body = {t: token, what: what};
    for (var key in extra || {}) { body[key] = extra[key]; }
    return fetch('/api/do', {
      method: 'POST',
      headers: {'Content-Type': 'application/json'},
      body: JSON.stringify(body)
    }).then(function (r) { return r.json(); });
  }

  function poll() {
    if (document.hidden) { return; }
    get().then(function (fresh) {
      data = fresh;
      if (typeof data.state.now === 'number') {
        clockOffset = data.state.now - Date.now() / 1000;
      }
      render();
    }).catch(function () {
      setConn('bad', 'App stopped');
    });
  }

  // Pages

  function showPage() {
    var page = (location.hash || '#home').slice(1);
    if (!$('page-' + page)) { page = 'home'; }
    var pages = document.querySelectorAll('.page');
    for (var i = 0; i < pages.length; i++) {
      pages[i].hidden = pages[i].id !== 'page-' + page;
    }
    var links = document.querySelectorAll('.nav a');
    for (var j = 0; j < links.length; j++) {
      links[j].classList.toggle('on', links[j].getAttribute('data-page') === page);
    }
  }

  function setConn(kind, words) {
    $('conn').className = 'conn ' + kind;
    $('connText').textContent = words;
  }

  function clock(seconds) {
    seconds = Math.max(0, Math.floor(seconds));
    var h = Math.floor(seconds / 3600);
    var m = Math.floor(seconds / 60) % 60;
    var s = seconds % 60;
    return (h ? h + ':' : '') + (h && m < 10 ? '0' : '') + m + ':' + (s < 10 ? '0' : '') + s;
  }

  function streamWords(state) {
    if (state.stream === 'live' && state.liveSince) {
      return 'Live ' + clock(Date.now() / 1000 + clockOffset - state.liveSince);
    }
    return {starting: 'Going live…', stopping: 'Ending…', reconnecting: 'Reconnecting stream…'}[state.stream] || 'Off air';
  }

  function render() {
    if (!data) { return; }
    var state = data.state;
    var connected = state.obs === 'connected';
    document.title = data.app;
    setConn(connected ? 'ok' : 'bad', connected ? 'Connected to OBS' : 'OBS is closed');

    // Alerts
    var alerts = data.alerts || [];
    var alert = $('alert');
    alert.hidden = alerts.length === 0;
    alert.textContent = alerts.map(function (a) { return a.text; }).join(' · ');
    alert.className = 'alert' + (alerts.length && alerts[0].kind !== 'mic_guard' ? ' calm' : '');

    // Home
    $('homeSub').textContent = connected ? 'Everything here is what OBS has confirmed.' : (state.text || 'Waiting for OBS.');
    $('tally').className = 'tally' + (state.live ? ' live' : '');
    $('tallyText').textContent = connected ? streamWords(state) : 'OBS is closed';
    $('scene').textContent = connected ? (state.scene || '—') : '—';
    document.querySelector('.status').classList.toggle('live', !!state.live);
    $('panic').disabled = !connected || !data.deck.panic;
    $('undo').disabled = !state.canUndo;

    var phones = data.phones.length;
    $('tilePhones').textContent = data.phonesConnected + ' connected';
    $('tilePhones').className = data.phonesConnected ? 'good' : '';
    $('tilePhonesNote').textContent = phones ? phones + ' paired' : 'None paired yet: connect one';
    $('navPhones').textContent = data.phonesConnected ? String(data.phonesConnected) : '';

    var mic = state.mic;
    $('tileMic').textContent = !connected ? '—' : (mic === 'muted' ? 'Muted' : (mic === 'on' ? 'On' : 'Not found'));
    $('tileMic').className = mic === 'muted' ? 'bad' : (mic === 'on' ? 'good' : '');
    $('tileMicNote').textContent = data.micGuard.on ? 'Mic Guard is on' : 'Mic Guard is off';

    $('tileRec').textContent = !connected ? '—' : (state.recording ? 'Recording' : 'Off');
    $('tileRec').className = state.recording ? 'bad' : '';
    var replay = state.replay;
    $('tileReplay').textContent = !connected ? '—' : (replay === true ? 'On' : (replay === false ? 'Off' : 'Not set up'));
    $('tileReplay').className = replay === true ? 'good' : (replay === false && state.live ? 'warnc' : '');
    $('tileReplayNote').textContent = replay === false ? 'Clips won’t save. Start it in OBS’s Controls.' : 'For the Clip key.';

    renderPhones();
    renderDeck(state);

    // Mic Guard
    $('mgOn').checked = !!data.micGuard.on;
    $('mgOnText').textContent = data.micGuard.on ? 'On' : 'Off';
    $('mgMic').textContent = 'Watching: ' + (data.micGuard.mic || 'no mic found in OBS');
    $('mgLevel').textContent = data.micGuard.thresholdDb + ' dB';

    // In OBS, About
    $('dockUrl').textContent = data.dockUrl;
    $('aboutName').textContent = data.app;
    $('aboutVersion').textContent = 'Version ' + data.version;
  }

  function renderPhones() {
    var list = $('phoneList');
    var ids = data.phones.map(function (p) { return p.id; }).join(',');
    if (list.getAttribute('data-ids') !== ids) {
      list.setAttribute('data-ids', ids);
      list.textContent = '';
      if (!data.phones.length) {
        var none = document.createElement('li');
        none.className = 'muted';
        none.textContent = 'None yet.';
        list.appendChild(none);
      }
      data.phones.forEach(function (phone) {
        var li = document.createElement('li');
        var name = document.createElement('span');
        name.textContent = phone.name;
        var remove = document.createElement('button');
        remove.className = 'btn quiet';
        remove.type = 'button';
        remove.textContent = 'Remove';
        remove.addEventListener('click', function () {
          act('remove', {id: phone.id}).then(function (r) { toast(r.text, !r.ok); poll(); });
        });
        li.appendChild(name);
        li.appendChild(remove);
        list.appendChild(li);
      });
    }
    $('phoneAddress').textContent = 'Phone address: ' + data.phoneAddress;

    var box = $('waiting');
    var wids = data.waiting.map(function (w) { return w.id; }).join(',');
    if (box.getAttribute('data-ids') !== wids) {
      box.setAttribute('data-ids', wids);
      box.textContent = '';
      box.hidden = data.waiting.length === 0;
      data.waiting.forEach(function (w) {
        var row = document.createElement('div');
        row.className = 'row';
        var words = document.createElement('span');
        words.textContent = 'A phone called "' + w.name + '" typed the code. Pair it?';
        var yes = document.createElement('button');
        yes.className = 'btn primary';
        yes.type = 'button';
        yes.textContent = 'Yes, pair it';
        var no = document.createElement('button');
        no.className = 'btn quiet';
        no.type = 'button';
        no.textContent = 'No';
        yes.addEventListener('click', function () { act('approve', {id: w.id, answer: 'yes'}).then(poll); });
        no.addEventListener('click', function () { act('approve', {id: w.id, answer: 'no'}).then(poll); });
        row.appendChild(words);
        row.appendChild(yes);
        row.appendChild(no);
        box.appendChild(row);
      });
      if (data.waiting.length) { location.hash = '#phones'; }
    }
  }

  function renderDeck(state) {
    var pages = data.deck.pages;
    if (deckPage >= pages.length) { deckPage = 0; }
    var tabs = $('deckTabs');
    tabs.textContent = '';
    tabs.hidden = pages.length < 2;
    pages.forEach(function (page, index) {
      var b = document.createElement('button');
      b.type = 'button';
      b.textContent = page.name;
      b.className = index === deckPage ? 'on' : '';
      b.addEventListener('click', function () { deckPage = index; render(); });
      tabs.appendChild(b);
    });
    var holder = $('deckKeys');
    holder.textContent = '';
    (pages[deckPage] ? pages[deckPage].keys : []).forEach(function (key) {
      var el = document.createElement('div');
      el.className = 'key' + (key.scene && key.scene === state.scene ? ' on' : '');
      el.appendChild(icon(ICONS[key.icon] ? key.icon : KIND_ICONS[key.kind]));
      var label = document.createElement('b');
      label.textContent = key.label;
      var kind = document.createElement('span');
      kind.textContent = KIND_WORDS[key.kind] || key.kind;
      el.appendChild(label);
      el.appendChild(kind);
      holder.appendChild(el);
    });
  }

  // Messages

  var toastTimer = null;
  function toast(text, bad) {
    var el = $('toast');
    el.textContent = text;
    el.className = 'toast show' + (bad ? ' bad' : '');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(function () { el.className = 'toast'; }, bad ? 4000 : 2200);
  }

  // Buttons

  $('panic').addEventListener('click', function () {
    act('panic').then(function (r) { toast(r.text, !r.ok); poll(); });
  });
  $('undo').addEventListener('click', function () {
    act('undo').then(function (r) { toast(r.text, !r.ok); poll(); });
  });

  $('showQr').addEventListener('click', function () {
    act('pair', {name: $('phoneName').value}).then(function (r) {
      $('qr').innerHTML = r.qr; // our own server's QR picture, never user text
      $('qrBox').hidden = false;
      $('codeBox').hidden = true;
      poll();
    });
  });
  $('hideQr').addEventListener('click', function () {
    $('qr').textContent = '';
    $('qrBox').hidden = true;
  });
  $('useCode').addEventListener('click', function () {
    act('code').then(function (r) {
      $('code').textContent = r.code.slice(0, 3) + ' ' + r.code.slice(3);
      $('codeAddress').textContent = r.address;
      $('codeBox').hidden = false;
      $('qrBox').hidden = true;
    });
  });

  $('mgOn').addEventListener('change', function () {
    act('mic_guard_on', {on: $('mgOn').checked}).then(poll);
  });

  function micStep(what, button, next) {
    if (busy) { return; }
    busy = true;
    $('mgQuiet').disabled = true;
    $('mgTalk').disabled = true;
    $('mgNote').className = 'note';
    $('mgNote').textContent = what === 'mic_quiet' ? 'Stay quiet…' : 'Talk the way you do on stream…';
    var bar = $('mgProgress');
    var fill = bar.firstElementChild;
    bar.hidden = false;
    var started = Date.now();
    var timer = setInterval(function () {
      fill.style.width = Math.min(100, (Date.now() - started) / 50) + '%';
    }, 100);
    act(what).then(function (r) {
      clearInterval(timer);
      bar.hidden = true;
      fill.style.width = '0';
      busy = false;
      $('mgNote').className = 'note ' + (r.ok ? 'good' : 'bad');
      $('mgNote').textContent = r.text;
      $('mgQuiet').disabled = false;
      $('mgTalk').disabled = !(r.ok && next);
      poll();
    });
  }
  $('mgQuiet').addEventListener('click', function () { micStep('mic_quiet', $('mgQuiet'), true); });
  $('mgTalk').addEventListener('click', function () { micStep('mic_talk', $('mgTalk'), false); });

  $('copyDock').addEventListener('click', function () {
    var text = $('dockUrl').textContent;
    var done = function () { toast('Copied. Paste it in OBS.', false); };
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(done, function () { selectDock(); });
    } else {
      selectDock();
    }
  });
  function selectDock() {
    var range = document.createRange();
    range.selectNodeContents($('dockUrl'));
    var selection = window.getSelection();
    selection.removeAllRanges();
    selection.addRange(range);
    toast('Selected. Press Ctrl+C to copy.', false);
  }

  window.addEventListener('hashchange', showPage);
  document.addEventListener('visibilitychange', poll);
  showPage();
  poll();
  setInterval(poll, 1000);
  setInterval(function () {
    if (data && data.state.stream === 'live') { $('tallyText').textContent = streamWords(data.state); }
  }, 1000);
}());
