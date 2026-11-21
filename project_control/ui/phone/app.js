/* The phone's deck. Plain ES5 for Chrome 95 and older.

   It holds no settings and does no work: it signs and sends taps, and shows only what
   the laptop says OBS confirmed. Every label is set with textContent, never as HTML. */
(function () {
  'use strict';

  var VERSION = 1;
  var STORE = 'deck.pairing';
  var PAGE_STORE = 'deck.page'; // the page last shown, per deck, on this phone only
  var HOLD_MS = 1500; // keys that must be held: End stream, Leave call (matches app.css)
  var SLOW_MS = 1200; // after this, a waiting key says "Still trying…"
  var SHEET_MS = 230; // the deck sheet's slide (matches app.css)
  var REDUCED = !!(window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches);

  // Outline icons, drawn for this app in a 24-unit box (docs/brand.md: 1.8 px lines).
  var ICONS = window.DECK_ICONS || {};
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
  var folder = null; // the open folder: {address: 'page.index', key, from: the deck page}
  var pending = {}; // n -> {el, timer}
  var clockOffset = 0; // laptop clock minus phone clock, in seconds
  var openedAt = Math.round(performance.now());
  var openedSent = false;
  var retry = null;

  function $(id) {
    return document.getElementById(id);
  }

  // This phone's own name, so the laptop lists "ASUS_X00TD", not a second "Phone". The
  // Android app knows it; a browser tells it in its user agent (Chrome now often hides it).
  function deviceModel() {
    try {
      if (window.AppBridge && window.AppBridge.deviceModel) {
        return String(window.AppBridge.deviceModel()).slice(0, 40);
      }
    } catch (e) {}
    return '';
  }

  function deviceName() {
    try {
      if (window.AppBridge && window.AppBridge.deviceName) {
        return String(window.AppBridge.deviceName()).slice(0, 40);
      }
    } catch (e) {}
    var agent = navigator.userAgent;
    var android = /Android[^;)]*;\s*([^;)]+?)(?:\s+Build\/[^;)]*)?\)/.exec(agent);
    if (android && android[1] !== 'K' && !/^wv$/i.test(android[1])) {
      return android[1].trim().slice(0, 40);
    }
    if (/iPhone/.test(agent)) {
      return 'iPhone';
    }
    if (/iPad/.test(agent)) {
      return 'iPad';
    }
    return /Android/.test(agent) ? 'Android phone' : '';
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
      closeSheet();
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
          send({type: 'join', phone: pairing.phone, device: deviceName(), model: deviceModel()});
        } else {
          showPair('');
        }
        break;
      case 'deck':
        joined = true;
        if (!deck || deck.profile !== message.profile) {
          folder = null;
          page = savedPage(message.profile); // another deck: back to where you were in it
        }
        deck = message;
        showDeck();
        if (!openedSent) {
          openedSent = true;
          send({type: 'opened', ms: openedAt});
          askPictures();
          if (!tipsSeen()) {
            showTips();
          }
        }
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
      case 'progress':
        progress(message);
        break;
      case 'toast':
        toast(message.text, false); // something the laptop did by itself
        break;
      case 'chat':
        applyChat(message);
        break;
      case 'mixer':
        applyMixer(message.sources || []);
        break;
      case 'preview':
        applyPicture(message);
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
        send({type: 'join', phone: pairing.phone, device: deviceName(), model: deviceModel()});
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
    closeSheet();
    $('pair').hidden = false;
    $('deck').hidden = true;
    $('bar').hidden = true;
    $('deckChip').hidden = true;
    $('lookBtn').hidden = true;
    $('chat').hidden = true;
    $('pairNote').textContent = note || '';
    $('tally').className = 'tally off';
    $('tally').textContent = 'Not paired';
  }

  function showDeck() {
    $('pair').hidden = true;
    $('deck').hidden = false;
    $('deckChip').hidden = !(deck.profiles && deck.profiles.length > 1);
    $('lookBtn').hidden = false;
    $('deckName').textContent = deck.profile || '';
    drawMe();
    if (folder) {
      // The deck changed: stay in the folder if it's still there, as a folder.
      var still = keyAt(folder.address);
      if (still && still.pages) {
        folder.key = still;
      } else {
        page = folder.from;
        folder = null;
      }
    }
    if (page >= pageCount()) {
      page = 0;
    }
    buildPages();
    buildTrack();
    buildBar();
    goTo(page, false);
    render();
  }

  // Keys the deck pins to the bottom bar, after Mic: up to two, set on the laptop.
  function buildBar() {
    var old = $('bar').querySelectorAll('.key');
    for (var i = 0; i < old.length; i++) {
      old[i].parentNode.removeChild(old[i]);
    }
    var after = $('mic');
    (deck.bar || []).slice(0, 2).forEach(function (key, index) {
      var button = makeKey(key, 'b.' + index);
      button.className += ' pin';
      after.parentNode.insertBefore(button, after.nextSibling);
      after = button;
    });
    document.body.classList.toggle('pins', !!(deck.bar && deck.bar.length));
  }

  // The pages being shown: the deck's, or the open folder's.
  function pages() {
    return folder ? folder.key.pages : deck.pages;
  }

  // This phone's job (Look): everything, or only keys, chat or sounds, so two phones can
  // share the work (one reads chat, one holds the keys). A job with nothing to show (no
  // chat set up, no sounds) falls back to everything.
  function job() {
    if (look.job === 'chat' && !(chat.twitch || chat.youtube || chat.kick)) { return 'all'; }
    if (look.job === 'sounds' && !(deck && deck.sounds && deck.sounds.length)) { return 'all'; }
    return look.job || 'all';
  }

  function doing(what) {
    var mine = job();
    return mine === 'all' || mine === what;
  }

  // The deck's own pages, unless this phone has another job; a folder always shows.
  function shownPages() {
    return folder || doing('keys') ? pages() : [];
  }

  // Live chat is one more page to swipe to, after the deck's own (never inside a folder).
  function chatHere() {
    return !folder && doing('chat') && !!(chat.twitch || chat.youtube || chat.kick);
  }

  // Audio: OBS's sound sources with sliders, one more page after the keys while OBS is on.
  function audioHere() {
    return !folder && doing('keys') && mixer.length > 0 && look.audio !== 'off';
  }

  // The sound board: one more page, before Chat, when the laptop has sounds.
  function soundsHere() {
    return !folder && doing('sounds') && !!(deck && deck.sounds && deck.sounds.length);
  }

  function soundsIndex() {
    return shownPages().length + (audioHere() ? 1 : 0);
  }

  function chatIndex() {
    return soundsIndex() + (soundsHere() ? 1 : 0);
  }

  function pageCount() {
    return chatIndex() + (chatHere() ? 1 : 0);
  }

  function keyAt(address) {
    var bits = address.split('.');
    var p = deck.pages[Number(bits[0])];
    return p ? p.keys[Number(bits[1])] : null;
  }

  // Pages: named tabs at the top, a swipe between them, and dots for where you are.

  function buildPages() {
    var nav = $('pages');
    var list = shownPages();
    nav.textContent = '';
    var count = pageCount();
    nav.hidden = count < 2 && !folder; // inside a folder its name always shows
    var names = list.map(function (p) { return p.name; });
    if (audioHere()) { names.push('Audio'); }
    if (soundsHere()) { names.push('Sounds'); }
    if (chatHere()) { names.push('Chat'); }
    names.forEach(function (name, index) {
      var button = document.createElement('button');
      button.type = 'button';
      button.textContent = name;
      if (chatHere() && index === chatIndex()) {
        button.className = 'chat-tab';
        var badge = document.createElement('span');
        badge.id = 'chatBadge';
        badge.className = 'chat-badge';
        badge.hidden = true;
        button.appendChild(badge);
      }
      button.addEventListener('click', function () {
        goTo(index, true);
        savePage();
      });
      nav.appendChild(button);
    });
    var dots = $('dots');
    dots.textContent = '';
    dots.hidden = count < 2;
    for (var d = 0; d < count; d++) {
      dots.appendChild(document.createElement('span'));
    }
  }

  function buildTrack() {
    var track = $('track');
    var chatPanel = $('chat');
    if (chatPanel.parentNode !== document.body) {
      chatPanel.hidden = true;
      document.body.appendChild(chatPanel); // kept while the pages are rebuilt
    }
    track.textContent = '';
    shownPages().forEach(function (p, pageIndex) {
      var section = document.createElement('section');
      section.className = 'page';
      section.setAttribute('aria-label', p.name);
      var grid = document.createElement('div');
      grid.className = 'keys';
      if (folder) {
        grid.appendChild(backKey()); // first on every page of a folder
      } else if (!p.keys.length) {
        var empty = document.createElement('p');
        empty.className = 'empty';
        empty.textContent = 'No keys on this page yet. Add them in the app on your laptop.';
        section.appendChild(empty);
      }
      p.keys.forEach(function (key, index) {
        var address = (folder ? folder.address + '.' : '') + pageIndex + '.' + index;
        grid.appendChild(makeKey(key, address));
      });
      section.appendChild(grid);
      track.appendChild(section);
    });
    if (audioHere()) {
      track.appendChild(audioPage());
    }
    if (soundsHere()) {
      var soundPage = document.createElement('section');
      soundPage.className = 'page sounds-page';
      soundPage.setAttribute('aria-label', 'Sounds');
      var soundGrid = document.createElement('div');
      soundGrid.className = 'keys';
      deck.sounds.forEach(function (sound) {
        soundGrid.appendChild(soundKey(sound));
      });
      soundGrid.appendChild(soundStopKey());
      soundPage.appendChild(soundGrid);
      track.appendChild(soundPage);
    }
    if (chatHere()) {
      var chatPage = document.createElement('section');
      chatPage.className = 'page chat-page';
      chatPage.setAttribute('aria-label', 'Chat');
      chatPage.appendChild(chatPanel);
      chatPanel.hidden = false;
      track.appendChild(chatPage);
    }
  }

  // Folders: a key that opens its own pages, one level deep. Opening one sends nothing.

  function openFolder(address, key) {
    folder = {address: address, key: key, from: page};
    page = 0;
    try {
      history.pushState({deckFolder: true}, ''); // the phone's own Back closes it
    } catch (e) {}
    buildPages();
    buildTrack();
    goTo(0, false);
    render();
  }

  function closeFolder() {
    if (!folder) {
      return;
    }
    page = folder.from;
    folder = null;
    buildPages();
    buildTrack();
    goTo(page, false);
    render();
  }

  // The Back key, the browser's Back, or the Android app's Back button
  function leaveFolder() {
    if (history.state && history.state.deckFolder) {
      history.back(); // popstate closes it, so history stays tidy
    } else {
      closeFolder();
    }
  }

  window.addEventListener('popstate', function () {
    closeFolder();
  });

  // Asked by the Android app when its Back button is pressed: true if a folder closed.
  window.deckBack = function () {
    if (folder) {
      leaveFolder();
      return true;
    }
    return false;
  };

  function backKey() {
    var button = document.createElement('button');
    button.type = 'button';
    button.className = 'key back';
    button.appendChild(icon('previous'));
    var label = document.createElement('span');
    label.className = 'label';
    label.textContent = 'Back';
    var line = document.createElement('span');
    line.className = 'state';
    line.textContent = 'Out of ' + folder.key.label;
    button.appendChild(label);
    button.appendChild(line);
    button.addEventListener('click', leaveFolder);
    return button;
  }

  function makeKey(key, address) {
    var button = document.createElement('button');
    button.type = 'button';
    button.className = 'key' + (key.hold ? ' hold' : '') + (key.pages ? ' folder' : '');
    button.setAttribute('data-key', address);
    if (key.color) {
      button.setAttribute('data-color', key.color); // one of the names app.css knows
    }
    button.appendChild(icon(ICONS[key.icon] ? key.icon : 'app'));
    var label = document.createElement('span');
    label.className = 'label';
    label.textContent = key.label;
    var line = document.createElement('span');
    line.className = 'state';
    button.appendChild(label);
    button.appendChild(line);
    if (key.scene) { // a scene key: room for its picture, when pictures are on
      var picture = document.createElement('img');
      picture.className = 'key-pic';
      picture.alt = '';
      picture.setAttribute('data-scene', key.scene);
      picture.hidden = true;
      button.insertBefore(picture, button.firstChild);
      drawPicture(picture);
    }
    button.keyInfo = key;
    button.deckId = deck.id; // a key from an older deck is refused, never pressed by mistake
    line.textContent = idleWords(key);
    if (key.pages) {
      button.addEventListener('click', function () {
        openFolder(address, key);
      });
    } else if (key.hold) {
      holdToPress(button);
    } else {
      button.addEventListener('click', function () {
        press(button);
      });
    }
    return button;
  }

  // Scene pictures: off unless chosen in Look (an old laptop and phone stay light). While
  // on, this phone asks the laptop for them now and every 30 s while its screen is on; the
  // laptop stops making them when no phone has asked for a while.
  var pictures = {};
  var PICTURE = /^data:image\/(jpeg|png);base64,[A-Za-z0-9+\/=]+$/;

  function picturesOn() { return look.pictures === 'on'; }

  function drawPicture(img) {
    var src = picturesOn() ? pictures[img.getAttribute('data-scene')] : '';
    if (src) {
      if (img.getAttribute('src') !== src) { img.setAttribute('src', src); }
      img.hidden = false;
    } else {
      img.hidden = true;
      img.removeAttribute('src');
    }
  }

  function drawPictures() {
    var all = document.querySelectorAll('.key-pic');
    for (var i = 0; i < all.length; i++) { drawPicture(all[i]); }
  }

  function askPictures() {
    if (joined && picturesOn() && !document.hidden) { sendQuiet({type: 'previews', on: true}); }
  }

  function applyPicture(message) {
    if (typeof message.scene !== 'string' || !PICTURE.test(message.image || '')) { return; }
    pictures[message.scene] = message.image;
    if (picturesOn()) { drawPictures(); }
  }
  setInterval(askPictures, 30000);
  document.addEventListener('visibilitychange', askPictures);

  // A sound: plays on stream (into OBS), as the laptop decides. Its line says so.
  // The Audio page. A slider goes from silence to the source's own level (0 dB, never a
  // boost); the number under it is what OBS confirmed, never the slider's guess.
  var mixer = [];
  var quiet = {}; // message numbers whose answer needs no buzz or word
  var mixDragging = '';

  function dbToPosition(db) {
    if (db <= -99.9) { return 0; }
    return Math.max(1, Math.min(100, Math.round((db + 60) / 0.6)));
  }

  function positionToDb(position) {
    return position <= 0 ? -100 : Math.round((position * 0.6 - 60) * 10) / 10;
  }

  function dbWords(db) {
    return db <= -99.9 ? 'Silent' : (db === 0 ? '0 dB' : db.toFixed(1).replace('-', '\u2212') + ' dB');
  }

  function sendQuiet(message) {
    var sent = send(message);
    if (sent) { quiet[sent] = true; }
    return sent;
  }

  function audioPage() {
    var section = document.createElement('section');
    section.className = 'page audio-page';
    section.setAttribute('aria-label', 'Audio');
    var list = document.createElement('ul');
    list.className = 'mix';
    list.id = 'mixList';
    mixer.forEach(function (source) {
      list.appendChild(mixRow(source));
    });
    section.appendChild(list);
    return section;
  }

  function mixRow(source) {
    var row = document.createElement('li');
    row.className = 'mix-row';
    row.setAttribute('data-name', source.name);
    var top = document.createElement('div');
    top.className = 'mix-top';
    var name = document.createElement('span');
    name.className = 'mix-name';
    name.textContent = source.name;
    var mute = document.createElement('button');
    mute.type = 'button';
    mute.className = 'mix-mute';
    mute.addEventListener('click', function () {
      if (sendQuiet({type: 'mute_source', name: source.name})) { mute.classList.add('busy'); }
    });
    top.appendChild(name);
    top.appendChild(mute);
    var slider = document.createElement('input');
    slider.type = 'range';
    slider.min = '0';
    slider.max = '100';
    slider.step = '1';
    slider.setAttribute('aria-label', 'Volume of ' + source.name);
    var shown = document.createElement('span');
    shown.className = 'mix-db';
    var last = 0;
    var timer = null;
    function push(final) {
      var db = positionToDb(Number(slider.value));
      var now = Date.now();
      if (!final && now - last < 150) { // at most every 150 ms while dragging
        clearTimeout(timer);
        timer = setTimeout(function () { push(false); }, 150);
        return;
      }
      clearTimeout(timer);
      last = now;
      sendQuiet({type: 'volume', name: source.name, db: db});
    }
    slider.addEventListener('pointerdown', function () { mixDragging = source.name; });
    slider.addEventListener('input', function () { mixDragging = source.name; push(false); });
    slider.addEventListener('change', function () {
      push(true);
      setTimeout(function () { if (mixDragging === source.name) { mixDragging = ''; drawMixer(); } }, 400);
    });
    var bottom = document.createElement('div');
    bottom.className = 'mix-bottom';
    bottom.appendChild(slider);
    bottom.appendChild(shown);
    row.appendChild(top);
    row.appendChild(bottom);
    drawMixRow(row, source);
    return row;
  }

  function drawMixRow(row, source) {
    var mute = row.querySelector('.mix-mute');
    mute.classList.remove('busy');
    mute.textContent = source.muted ? 'Muted' : 'On';
    mute.classList.toggle('muted', !!source.muted);
    mute.setAttribute('aria-pressed', String(!!source.muted));
    mute.setAttribute('aria-label', (source.muted ? 'Unmute ' : 'Mute ') + source.name);
    row.classList.toggle('muted', !!source.muted);
    var slider = row.querySelector('input');
    if (mixDragging !== source.name) { slider.value = String(dbToPosition(source.db)); }
    row.querySelector('.mix-db').textContent = dbWords(source.db);
  }

  function drawMixer() {
    var list = $('mixList');
    if (!list) { return; }
    mixer.forEach(function (source) {
      var rows = list.querySelectorAll('.mix-row');
      for (var i = 0; i < rows.length; i++) {
        if (rows[i].getAttribute('data-name') === source.name) { drawMixRow(rows[i], source); }
      }
    });
  }

  function applyMixer(sources) {
    var before = audioHere();
    var names = mixer.map(function (s) { return s.name; }).join('\n');
    mixer = sources;
    var same = names === mixer.map(function (s) { return s.name; }).join('\n');
    if (deck && (before !== audioHere() || !same)) { // sources came or went: rebuild
      buildPages();
      buildTrack();
      goTo(Math.min(page, pageCount() - 1), false);
      render(); // the new keys show what OBS confirmed, as before
    } else {
      drawMixer();
    }
  }

  function soundKey(sound) {
    var button = document.createElement('button');
    button.type = 'button';
    button.className = 'key sound-key';
    button.appendChild(icon('sound'));
    var label = document.createElement('span');
    label.className = 'label';
    label.textContent = sound.name;
    var line = document.createElement('span');
    line.className = 'state';
    button.appendChild(label);
    button.appendChild(line);
    button.addEventListener('click', function () {
      var sent = send({type: 'sound', id: sound.id});
      if (sent) {
        wait(sent, button);
      }
    });
    return button;
  }

  function soundStopKey() {
    var button = document.createElement('button');
    button.type = 'button';
    button.className = 'key sound-key stop';
    button.appendChild(icon('blank'));
    var label = document.createElement('span');
    label.className = 'label';
    label.textContent = 'Stop';
    var line = document.createElement('span');
    line.className = 'state';
    line.textContent = 'All sounds';
    button.appendChild(label);
    button.appendChild(line);
    button.addEventListener('click', function () {
      var sent = send({type: 'sound_stop'});
      if (sent) {
        wait(sent, button);
      }
    });
    return button;
  }

  function goTo(index, smooth) {
    var track = $('track');
    page = index;
    var left = index * track.clientWidth;
    if (track.scrollTo) {
      track.scrollTo({left: left, behavior: smooth && !REDUCED ? 'smooth' : 'auto'});
    } else {
      track.scrollLeft = left;
    }
    markPage();
  }

  function markPage() {
    var nav = $('pages');
    var tabs = nav.children;
    for (var i = 0; i < tabs.length; i++) {
      if (i === page) {
        tabs[i].setAttribute('aria-current', 'page');
        // Keep the current tab in view when there are more than fit.
        nav.scrollLeft = tabs[i].offsetLeft - (nav.clientWidth - tabs[i].offsetWidth) / 2;
      } else {
        tabs[i].removeAttribute('aria-current');
      }
    }
    var dots = $('dots').children;
    for (var j = 0; j < dots.length; j++) {
      dots[j].className = j === page ? 'on' : '';
    }
    var onChat = chatHere() && page === chatIndex();
    if (onChat !== chatOpen) {
      chatOpen = onChat;
      if (onChat) {
        unread = 0;
        stickToEnd(false);
      }
      drawChat();
    }
  }

  // A swipe ends on a page (CSS scroll snap); the tabs and dots follow it.
  var scrollFrame = 0;
  $('track').addEventListener('scroll', function () {
    if (scrollFrame || !deck) {
      return;
    }
    scrollFrame = requestAnimationFrame(function () {
      scrollFrame = 0;
      var track = $('track');
      var index = Math.round(track.scrollLeft / (track.clientWidth || 1));
      if (index !== page && index >= 0 && index < pageCount()) {
        page = index;
        markPage();
        savePage();
      }
    });
  });
  window.addEventListener('resize', function () {
    if (deck && !$('deck').hidden) {
      goTo(page, false);
    }
  });

  function savedPage(profile) {
    try {
      var all = JSON.parse(localStorage.getItem(PAGE_STORE) || '{}');
      return typeof all[profile] === 'number' ? all[profile] : 0;
    } catch (e) {
      return 0;
    }
  }

  function savePage() {
    if (folder) {
      return; // the page remembered is the deck's own, not a folder's
    }
    try {
      var all = JSON.parse(localStorage.getItem(PAGE_STORE) || '{}');
      all[deck.profile] = page;
      localStorage.setItem(PAGE_STORE, JSON.stringify(all));
    } catch (e) {
      /* private mode: the page is remembered until the page closes */
    }
  }

  // Keys that must be held (End stream, Leave call): a slip of the thumb does nothing.

  function holdWords(key) {
    return key.kind === 'stream.stop' ? 'Hold to end' : 'Hold to use';
  }

  // What a key's line says when nothing is happening to it
  function idleWords(key) {
    if (key.hold) {
      return holdWords(key);
    }
    if (key.pages) {
      var count = 0;
      key.pages.forEach(function (p) {
        count += p.keys.length;
      });
      return count === 1 ? '1 key' : count + ' keys';
    }
    return key.steps ? key.steps + ' steps' : '';
  }

  function holdToPress(button) {
    var timer = null;
    var line = button.querySelector('.state');
    function begin(event) {
      if (button.disabled || timer || (event && event.button > 0)) {
        return;
      }
      button.classList.add('holding');
      line.textContent = 'Keep holding…';
      timer = setTimeout(function () {
        timer = null;
        button.classList.remove('holding');
        line.textContent = idleWords(button.keyInfo);
        press(button);
      }, HOLD_MS);
    }
    function end(early) {
      if (!timer) {
        return;
      }
      clearTimeout(timer);
      timer = null;
      button.classList.remove('holding');
      line.textContent = idleWords(button.keyInfo);
      if (early) {
        toast('Keep your finger on the key until the bar fills', false);
      }
    }
    if (window.PointerEvent) {
      // A swipe to the next page cancels the pointer, so it never counts as a hold.
      button.addEventListener('pointerdown', begin);
      button.addEventListener('pointerup', function () {
        end(true);
      });
      button.addEventListener('pointercancel', function () {
        end(false);
      });
      button.addEventListener('pointerleave', function () {
        end(false);
      });
    } else {
      button.addEventListener('touchstart', begin);
      button.addEventListener('touchend', function (event) {
        event.preventDefault(); // no copy of the tap as a mouse click
        end(true);
      });
      button.addEventListener('touchmove', function () {
        end(false);
      });
      button.addEventListener('touchcancel', function () {
        end(false);
      });
      button.addEventListener('mousedown', begin);
      button.addEventListener('mouseup', function () {
        end(true);
      });
      button.addEventListener('mouseleave', function () {
        end(false);
      });
    }
    button.addEventListener('contextmenu', function (event) {
      event.preventDefault(); // a long press is ours, not the browser's menu
    });
    button.addEventListener('click', function (event) {
      if (event.detail === 0) {
        toast('Hold this key down to use it', false); // Enter or Space can't hold
      }
    });
  }

  function press(button) {
    var sent = send({type: 'press', key: button.getAttribute('data-key'), deck: button.deckId});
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

  // A key with several steps says which one is running; a wait isn't "slow".
  function progress(message) {
    var waiting = pending[message.n];
    if (!waiting) {
      return;
    }
    if (waiting.el) {
      waiting.el.querySelector('.state').textContent = 'Step ' + message.step + ' of ' +
        message.of + (message.wait ? ' · waiting' : '');
    }
    clearTimeout(waiting.timer);
    waiting.timer = setTimeout(function () {
      toast('Still trying…', false);
    }, (message.wait || 0) * 1000 + SLOW_MS);
  }

  function settle(ack) {
    if (quiet[ack.n]) { // a slider's step: only a problem is worth a word
      delete quiet[ack.n];
      if (!ack.ok && ack.toast) { toast(ack.toast, true); }
      return;
    }
    var waiting = pending[ack.n];
    if (waiting) {
      clearTimeout(waiting.timer);
      if (waiting.el) {
        flash(waiting.el, ack.ok || !!ack.check); // held back for the check isn't a failure
      }
      delete pending[ack.n];
    }
    if (ack.check) {
      showCheck(ack.check); // the sheet says it better than a message
    } else if (ack.toast) {
      toast(ack.toast, !ack.ok);
    }
    if (ack.ok && look.buzz === 'on') {
      buzz([15]);
    }
    render();
  }

  // A short glow on the key that answered: the toast says what happened in words.
  function flash(el, ok) {
    el.classList.remove('busy');
    var mark = ok ? 'done' : 'failed';
    el.classList.add(mark);
    setTimeout(function () {
      el.classList.remove(mark);
    }, 450);
  }

  function failPending(text) {
    Object.keys(pending).forEach(function (key) {
      settle({n: Number(key), ok: false, toast: text});
    });
  }

  // Your decks: one per use (Streaming, Meetings, Work…). Switching is shared by every
  // phone, because the laptop holds which deck is in use. Decks are made on the laptop.

  function openSheet() {
    if (!deck || !deck.profiles) {
      return;
    }
    var list = $('sheetList');
    list.textContent = '';
    deck.profiles.forEach(function (name) {
      var current = name === deck.profile;
      var button = document.createElement('button');
      button.type = 'button';
      button.appendChild(icon(current ? 'check' : 'grid'));
      var label = document.createElement('span');
      label.className = 'sheet-name';
      label.textContent = name;
      button.appendChild(label);
      if (current) {
        button.setAttribute('aria-current', 'true');
        var tag = document.createElement('span');
        tag.className = 'sheet-tag';
        tag.textContent = 'In use';
        button.appendChild(tag);
      }
      button.addEventListener('click', function () {
        closeSheet();
        if (!current) {
          var sent = send({type: 'profile', name: name});
          if (sent) {
            wait(sent, null);
          }
        }
      });
      list.appendChild(button);
    });
    slideIn($('sheet'));
    $('deckChip').setAttribute('aria-expanded', 'true');
    var first = list.querySelector('[aria-current]') || list.querySelector('button');
    if (first) {
      first.focus();
    }
  }

  function slideIn(sheet) {
    sheet.hidden = false;
    void sheet.offsetWidth; // start the slide from below
    sheet.classList.add('open');
  }

  function slideOut(sheet) {
    if (sheet.hidden) {
      return;
    }
    sheet.classList.remove('open');
    setTimeout(function () {
      if (!sheet.classList.contains('open')) {
        sheet.hidden = true;
      }
    }, REDUCED ? 0 : SHEET_MS);
  }

  function closeSheet() {
    $('deckChip').setAttribute('aria-expanded', 'false');
    slideOut($('sheet'));
    slideOut($('look'));
    slideOut($('check'));
    if (!$('tips').hidden) {
      slideOut($('tips'));
      try {
        localStorage.setItem(TIPS_STORE, '1'); // shown once on this phone
      } catch (e) {}
    }
  }

  // How your deck works: a few lines, once per phone, the first time a deck shows.
  var TIPS_STORE = 'deck.tipsSeen';

  function tipsSeen() {
    try {
      return localStorage.getItem(TIPS_STORE) === '1';
    } catch (e) {
      return true;
    }
  }

  function showTips() {
    var list = $('tipsList');
    list.textContent = '';
    var tips = [];
    if (deck.pages.length > 1) {
      tips.push(['next', 'Swipe', ' left and right for more pages.']);
    }
    if (deck.profiles && deck.profiles.length > 1) {
      tips.push(['grid', 'Tap the deck\u2019s name', ' at the top to switch decks.']);
    }
    tips.push(['stream', 'Hold', ' keys like End stream until the bar fills.']);
    if (deck.usesObs !== false) {
      tips.push(['shield', 'Panic', ' hides everything at once; Undo brings it back.']);
    }
    tips.push(['sliders', 'The sliders button', ' changes key size, text and more.']);
    tips.forEach(function (tip) {
      var li = document.createElement('li');
      li.appendChild(icon(tip[0]));
      var words = document.createElement('span');
      var bold = document.createElement('b');
      bold.textContent = tip[1];
      words.appendChild(bold);
      words.appendChild(document.createTextNode(tip[2]));
      li.appendChild(words);
      list.appendChild(li);
    });
    slideIn($('tips'));
  }

  // Before you go live: what the laptop held the stream back for, with one-tap fixes.
  // Going live anyway is always the streamer's call.

  function showCheck(problems) {
    var list = $('checkList');
    list.textContent = '';
    problems.forEach(function (problem) {
      var li = document.createElement('li');
      li.appendChild(icon('shield'));
      var words = document.createElement('span');
      words.textContent = problem.words;
      li.appendChild(words);
      if (problem.fix) {
        var fix = document.createElement('button');
        fix.type = 'button';
        fix.textContent = problem.fixWords || 'Fix';
        fix.addEventListener('click', function () {
          var sent = send({type: 'fix', what: problem.fix});
          if (sent) {
            wait(sent, fix);
          }
        });
        li.appendChild(fix);
      }
      list.appendChild(li);
    });
    $('checkAll').hidden = problems.length > 0;
    $('goLive').textContent = problems.length ? 'Go live anyway' : 'Go live';
    if ($('check').hidden) {
      slideIn($('check'));
    }
  }

  $('goLive').addEventListener('click', function () {
    var sent = send({type: 'golive'});
    if (sent) {
      wait(sent, $('goLive'));
    }
    slideOut($('check'));
  });

  // Look on this phone: key size, text, which hand, contrast, buzz. Kept on the phone.

  var LOOK_STORE = 'deck.look';
  var LOOK_DEFAULT = {size: 'm', text: 'normal', hand: 'right', contrast: 'off', buzz: 'on', theme: 'dark', barText: 'words', audio: 'on', pictures: 'off', job: 'all', lang: 'en'};
  var look = readLook();

  function readLook() {
    var saved = {};
    try {
      saved = JSON.parse(localStorage.getItem(LOOK_STORE) || '{}') || {};
    } catch (e) {}
    var chosen = {};
    Object.keys(LOOK_DEFAULT).forEach(function (name) {
      chosen[name] = typeof saved[name] === 'string' ? saved[name] : LOOK_DEFAULT[name];
    });
    return chosen;
  }

  function applyLook() {
    var body = document.body.classList;
    body.toggle('size-s', look.size === 's');
    body.toggle('size-l', look.size === 'l');
    body.toggle('size-list', look.size === 'list');
    body.toggle('text-big', look.text === 'big');
    body.toggle('hand-left', look.hand === 'left');
    body.toggle('contrast', look.contrast === 'on');
    body.toggle('bar-icons', look.barText === 'icons');
    ['light', 'midnight', 'sunset', 'forest'].forEach(function (name) {
      body.toggle('theme-' + name, look.theme === name);
    });
    if (window.DECK_LANG) { window.DECK_LANG.use(look.lang); }
    var tint = {light: '#F2F2F7', midnight: '#080D1F', sunset: '#14081F', forest: '#0A120D'}[look.theme] || '#0E0E0F';
    var meta = document.querySelector('meta[name="theme-color"]');
    if (meta) { meta.setAttribute('content', tint); }
    var groups = document.querySelectorAll('[data-look]');
    for (var g = 0; g < groups.length; g++) {
      var name = groups[g].getAttribute('data-look');
      var options = groups[g].querySelectorAll('button');
      for (var o = 0; o < options.length; o++) {
        var on = options[o].getAttribute('data-value') === look[name];
        options[o].setAttribute('aria-checked', on ? 'true' : 'false');
      }
    }
  }

  function chooseLook(name, value) {
    look[name] = value;
    try {
      localStorage.setItem(LOOK_STORE, JSON.stringify(look));
    } catch (e) {
      /* private mode: the look lasts until the page closes */
    }
    applyLook();
    if (name === 'pictures') {
      if (value === 'on') { askPictures(); } else { sendQuiet({type: 'previews', on: false}); }
      drawPictures();
    }
    if (name === 'job' && deck) { // other pages: start at the first
      folder = null;
      page = 0;
    }
    if ((name === 'audio' || name === 'job') && deck) { // a page more or less
      buildPages();
      buildTrack();
      page = Math.min(page, pageCount() - 1);
      render();
    }
    goTo(page, false); // a new key size can change the page width
  }

  (function () {
    var groups = document.querySelectorAll('[data-look]');
    for (var g = 0; g < groups.length; g++) {
      (function (group) {
        var options = group.querySelectorAll('button');
        for (var o = 0; o < options.length; o++) {
          options[o].addEventListener('click', function (event) {
            chooseLook(group.getAttribute('data-look'), event.currentTarget.getAttribute('data-value'));
          });
        }
      }(groups[g]));
    }
  }());

  // Live chat, the last page to swipe to. The laptop reads Twitch and YouTube chat with
  // no account and sends each message as plain text; both show in one list. Stays at the
  // newest message unless the person scrolled up to read.
  var chat = {twitch: '', youtube: '', kick: '', status: 'off', youtubeStatus: 'off', kickStatus: 'off'};
  var chatOpen = false;
  var unread = 0;
  var MAX_CHAT = 200;

  function applyChat(message) {
    var before = chatHere();
    if ('twitch' in message) {
      chat.twitch = message.twitch;
      chat.youtube = message.youtube;
      chat.kick = message.kick || '';
    }
    if (message.status) { chat.status = message.status; }
    if (message.youtubeStatus) { chat.youtubeStatus = message.youtubeStatus; }
    if (message.kickStatus) { chat.kickStatus = message.kickStatus; }
    if (message.messages) {
      $('chatList').textContent = '';
      message.messages.forEach(addChatLine);
      unread = 0;
      stickToEnd(false);
    }
    var fresh = message.new || [];
    if (fresh.length) {
      // A raid comes as bundles: many lines at once go in still, and the list jumps.
      var burst = fresh.length > 5;
      var atEnd = nearEnd();
      $('chatList').classList.toggle('burst', burst);
      fresh.slice(-MAX_CHAT).forEach(addChatLine);
      if (!chatOpen) {
        unread += fresh.length;
      } else if (atEnd) {
        stickToEnd(!burst);
      } else {
        $('chatNew').hidden = false;
      }
    }
    if (deck && before !== chatHere()) { // chat came or went: one page more or less
      buildPages();
      buildTrack();
      goTo(Math.min(page, pageCount() - 1), false);
      render();
    }
    drawChat();
  }

  function addChatLine(line) {
    var list = $('chatList');
    var item = document.createElement('li');
    var from = line.platform === 'youtube' || line.platform === 'kick' ? line.platform : 'twitch';
    item.className = 'from-' + from;
    var tag = document.createElement('span');
    tag.className = 'chat-from ' + from;
    tag.textContent = {youtube: 'YT', kick: 'KK', twitch: 'TW'}[from];
    tag.title = {youtube: 'YouTube', kick: 'Kick', twitch: 'Twitch'}[from];
    var name = document.createElement('b');
    name.textContent = line.name;
    if (/^#[0-9A-Fa-f]{6}$/.test(line.color || '')) { name.style.color = line.color; }
    var words = document.createElement('span');
    words.textContent = ' ' + line.text; // plain text, never HTML
    item.appendChild(tag);
    item.appendChild(name);
    item.appendChild(words);
    list.appendChild(item);
    while (list.children.length > MAX_CHAT) { list.removeChild(list.firstChild); }
  }

  function nearEnd() {
    var list = $('chatList');
    return list.scrollHeight - list.scrollTop - list.clientHeight < 48;
  }

  function stickToEnd(smooth) {
    var list = $('chatList');
    if (smooth && !REDUCED && list.scrollTo) {
      list.scrollTo({top: list.scrollHeight, behavior: 'smooth'});
    } else {
      list.style.scrollBehavior = 'auto'; // a jump, not the CSS glide
      list.scrollTop = list.scrollHeight;
      list.style.scrollBehavior = '';
    }
    $('chatNew').hidden = true;
  }

  var TWITCH_SAYS = {connecting: 'Connecting to Twitch…', reconnecting: 'Twitch: reconnecting…'};
  var KICK_SAYS = {connecting: 'Connecting to Kick…', live: 'Kick: live', reconnecting: 'Kick: reconnecting…', blocked: "Kick: can't connect"};
  var YOUTUBE_SAYS = {
    waiting: 'YouTube: not live yet', connecting: 'Connecting to YouTube…',
    live: 'YouTube: live', reconnecting: 'YouTube: reconnecting…', ended: 'YouTube: stream ended'
  };

  function drawChat() {
    var both = (chat.twitch ? 1 : 0) + (chat.youtube ? 1 : 0) + (chat.kick ? 1 : 0) > 1;
    $('chatList').classList.toggle('both', both);
    var empty = !$('chatList').children.length;
    $('chatEmpty').hidden = !empty;
    $('chatEmpty').textContent = chat.youtube && !chat.twitch && !chat.kick && chat.youtubeStatus === 'waiting' ?
      "Your YouTube chat shows here while you're live. The laptop looks for your stream every minute." :
      'No messages yet. They show here as they come.';
    $('chatYoutube').hidden = !chat.youtube;
    var says = [];
    if (chat.twitch) { says.push(TWITCH_SAYS[chat.status] || 'Twitch: ' + chat.twitch); }
    if (chat.youtube && YOUTUBE_SAYS[chat.youtubeStatus]) { says.push(YOUTUBE_SAYS[chat.youtubeStatus]); }
    if (chat.kick && KICK_SAYS[chat.kickStatus]) { says.push(KICK_SAYS[chat.kickStatus]); }
    $('chatStatus').textContent = says.join(' · ');  // wraps to two lines on a narrow phone
    var badge = $('chatBadge');
    if (badge) {
      badge.hidden = chatOpen || !unread;
      badge.textContent = unread > 99 ? '99+' : String(unread);
    }
  }

  $('chatNew').addEventListener('click', function () { stickToEnd(true); });
  $('chatList').addEventListener('scroll', function () {
    if (nearEnd()) { $('chatNew').hidden = true; }
  });
  $('chatYoutube').addEventListener('click', function () {
    if (!chat.youtube) { return; }
    if (window.AppBridge && window.AppBridge.openLink) {
      window.AppBridge.openLink(chat.youtube); // the app opens YouTube or the browser
    } else {
      window.open(chat.youtube, '_blank', 'noopener');
    }
  });

  // The person: their name and colour, set on the laptop. The round button shows their
  // initial, and the sheet says hello.
  var ME_COLORS = {blue: '#0B63CE', green: '#30D158', purple: '#BF5AF2', orange: '#FF9F0A', pink: '#FF7AB8', teal: '#40C8E0'};

  function drawMe() {
    var me = deck && deck.me ? deck.me : {};
    var name = me.name || '';
    var words = name.trim().split(/\s+/).filter(Boolean);
    var letters = words.length ? (words[0].charAt(0) + (words[1] ? words[1].charAt(0) : '')).toUpperCase() : '';
    var button = $('lookBtn');
    button.classList.toggle('me-btn', !!name);
    var shown = button.querySelector('.me-letters');
    if (name) {
      if (!shown) {
        shown = document.createElement('span');
        shown.className = 'me-letters';
        button.appendChild(shown);
      }
      shown.textContent = letters;
      button.style.background = ME_COLORS[me.color] || '#3A3A3C';
      button.setAttribute('aria-label', 'You and this phone');
    } else {
      if (shown) { button.removeChild(shown); }
      button.style.background = '';
      button.setAttribute('aria-label', 'Look on this phone');
    }
    $('meHead').hidden = !name;
    if (name) {
      $('meAvatar').textContent = letters;
      $('meAvatar').style.background = ME_COLORS[me.color] || '#3A3A3C';
      $('meHello').textContent = 'Hi, ' + words[0];
    }
  }

  $('lookBtn').appendChild(icon('sliders'));
  $('lookBtn').addEventListener('click', function () {
    slideIn($('look'));
    var first = $('look').querySelector('[aria-checked="true"]');
    if (first) {
      first.focus();
    }
  });
  applyLook();

  $('deckChip').appendChild(icon('down'));
  $('deckChip').addEventListener('click', openSheet);
  var closers = document.querySelectorAll('[data-close]');
  for (var c = 0; c < closers.length; c++) {
    closers[c].addEventListener('click', closeSheet);
  }
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape') {
      closeSheet();
    }
  });

  // Drawing what OBS confirmed

  function render() {
    if (!joined || !deck) {
      return;
    }
    var connected = state.obs === 'connected';
    // A deck with no OBS key (Meetings, Work…) never talks about OBS, unless OBS is open.
    var usesObs = deck.usesObs !== false;
    var tally = $('tally');
    if (connected) {
      hideBanner();
      tally.className = 'tally' + (state.live ? ' live' : ' off');
      tally.textContent = streamWords();
      $('scene').textContent = state.scene || '';
    } else if (usesObs) {
      tally.className = 'tally off';
      tally.textContent = 'OBS is closed';
      $('scene').textContent = '';
      showBanner(state.text || 'OBS is closed', false);
    } else {
      hideBanner();
      tally.className = 'tally ready';
      tally.textContent = 'Connected';
      $('scene').textContent = '';
    }
    drawVertical(connected);
    $('rec').hidden = !(connected && state.recording);
    // The safety net: streaming with the replay buffer off means "Clip" saves nothing.
    $('replayWarn').hidden = !(connected && state.live && state.replay === false);
    $('practice').hidden = !state.practice;

    // The bottom bar: as the deck says (its editor), or else on decks that use OBS or pin
    // keys. A deck for Discord or work gets the whole screen for its keys.
    var bar = deck.showBar === true ? true : deck.showBar === false ? false :
      (usesObs || !!(deck.bar && deck.bar.length));
    $('bar').hidden = !bar;
    document.body.classList.toggle('no-bar', !bar);

    var buttons = document.querySelectorAll('#track .key, #bar .key');
    for (var i = 0; i < buttons.length; i++) {
      drawKey(buttons[i], connected);
    }

    var mic = $('mic');
    mic.disabled = !connected || state.mic === 'none';
    mic.classList.toggle('muted', state.mic === 'muted');
    setBar('mic', state.mic === 'muted' ? 'micOff' : 'mic',
      state.mic === 'muted' ? 'Mic muted' : (state.mic === 'on' ? 'Mic on' : 'No mic'));
    $('undo').disabled = !state.canUndo;
    $('panic').disabled = !connected || !deck.panic;
  }

  // The vertical stream (Aitum Vertical plugin), as the plugin reports it
  function drawVertical(connected) {
    var v = connected && deck.vertical ? state.vertical : null;
    var line = $('vtally');
    line.hidden = !v;
    if (v) {
      line.className = 'vtally' + (v.live ? ' live' : '');
      line.textContent = verticalWords(v);
    }
    $('subline').hidden = !$('scene').textContent && line.hidden;
  }

  function verticalWords(v) {
    var words = v.live && v.liveSince ?
      'Vertical live ' + clock(Date.now() / 1000 + clockOffset - v.liveSince) :
      (v.live ? 'Vertical live' : 'Vertical off air');
    return words + (v.recording ? ' · Rec' : '');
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
    if (!key) {
      return; // the Back key of a folder
    }
    var line = button.querySelector('.state');
    var needsObs = key.needsObs !== false; // from the laptop's action registry
    button.disabled = needsObs && !connected;
    button.classList.remove('on', 'muted');
    if (button.classList.contains('busy') || button.classList.contains('holding')) {
      return; // its line says what is happening now
    }
    if (key.second) {
      // Two-way: the key shows the job its next tap does, as the laptop counts turns.
      var onSecond = (state.second || []).indexOf(button.getAttribute('data-key')) >= 0;
      var next = onSecond ? key.second : key;
      button.querySelector('.label').textContent = next.label;
      var shown = button.querySelector('svg');
      var want = ICONS[next.icon] ? next.icon : 'app';
      if (shown && shown.getAttribute('data-icon') !== want) {
        var fresh = icon(want);
        fresh.setAttribute('data-icon', want);
        button.replaceChild(fresh, shown);
      }
      line.textContent = 'Then: ' + (onSecond ? key.label : key.second.label);
      return;
    }
    line.textContent = keyWords(key, button, connected, needsObs);
  }

  // A hold key says how to use it and a key with steps how many; others show what OBS
  // confirmed (lighting up while they're on).
  function keyWords(key, button, connected, needsObs) {
    if (key.hold || key.steps || key.pages) {
      return idleWords(key);
    }
    if (connected && key.scene && key.scene === state.scene) {
      button.classList.add('on');
      return 'On air';
    }
    if (connected && key.vscene && state.vertical && key.vscene === state.vertical.scene) {
      button.classList.add('on');
      return 'On air';
    }
    if (connected && key.source && key.source === state.micName) {
      button.classList.add(state.mic === 'muted' ? 'muted' : 'on');
      return state.mic === 'muted' ? 'Muted' : 'On';
    }
    return !connected && needsObs ? 'OBS is closed' : '';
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
      el.className = 'toast' + (bad ? ' bad' : '');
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
      socket.send(JSON.stringify({v: VERSION, type: 'pair', code: code, name: deviceName() || 'Phone'}));
    }
  });

  // The live clock ticks on the phone; nothing is sent every second.
  setInterval(function () {
    if (joined && state.stream === 'live') {
      $('tally').textContent = streamWords();
    }
    if (joined && state.vertical && state.vertical.live && !$('vtally').hidden) {
      $('vtally').textContent = verticalWords(state.vertical);
    }
  }, 1000);

  if (window.AppBridge && window.AppBridge.changeLaptop) {
    $('changeLaptop').hidden = false;
    $('changeLaptop').addEventListener('click', function () {
      window.AppBridge.changeLaptop();
    });
  }

  // Scanned with the phone's own camera, this page opens in the browser. On Android, offer
  // the app: Chrome opens it if it's installed, and comes back here (?web=1) if not.
  var APP_PACKAGE = 'dev.projectcontrol.deck';

  function offerApp() {
    var hash = location.hash.replace(/^#/, '');
    var fromQr = /(^|&)p=/.test(hash) && /(^|&)s=/.test(hash);
    if (!fromQr || window.AppBridge || !/Android/i.test(navigator.userAgent) ||
        /(^|[?&])web=1/.test(location.search)) {
      return false;
    }
    var browser = location.protocol + '//' + location.host + '/?web=1#' + hash;
    var app = 'intent://' + location.host + '/#Intent;scheme=deckpair;package=' + APP_PACKAGE +
      ';S.pairing=' + encodeURIComponent(hash) +
      ';S.browser_fallback_url=' + encodeURIComponent(browser) + ';end';
    $('openApp').href = app;
    $('useBrowser').href = browser;
    $('useBrowser').addEventListener('click', function (event) {
      event.preventDefault();
      location.replace(browser);
    });
    $('appOffer').hidden = false;
    $('tally').textContent = 'Opening…';
    return true;
  }

  setBar('undo', 'undo', 'Undo');
  setBar('panic', 'shield', 'Panic');
  if (!offerApp()) {
    connect();
  }
}());
